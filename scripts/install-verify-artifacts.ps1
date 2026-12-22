# install-verify-artifacts.ps1 - 安装/发布产物只读完整性审计（干净 VM / 升级回滚 / §18.8 前置检查）
#
# 用途（并行 AI-2 verify-release / task-2 首期产物）：
#   在任何"干净 VM / 离线 / 升级回滚"安装验收之前，先对**下载到的发布资产集**或**解包后的包目录**
#   做可复现的只读校验：SHA256SUMS 逐行校验、zip 内 manifest/SBOM 校验（commit/llvm/crt/llvm_bundled/
#   文件数/禁用内容）、包目录 manifest 逐文件 sha256、许可证/SBOM 一致性、产物魔数与新鲜度。
#   不运行安装器、不联网、不构建、不改文件（只写 -Json）。
#
# 用法：
#   # 1) 校验发布资产集（如从 dev-latest 下载到某目录的全部资产 + SHA256SUMS / SHA256SUMS-linux）
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1 `
#       -ArtifactsDir C:\tmp\dev-latest-assets -ExpectCommit <8位候选 commit>
#   # 2) 校验本地 dist/out（历史产物；会报 stale/mismatch，属预期）
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1
#   # 3) 校验解包后的包目录（如 dist/stage 或解压的 full 包）
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1 `
#       -PackageDir dist\stage -Json docs\l9.5\verify-install-artifacts-stage-2026-12-22.json
#   -Strict：任何 finding（hash 不匹配/缺失/禁用内容/许可证不一致/commit 不符）→ exit 2。
#
# 说明：
#   - 已可校验：zip（manifest/sbom/条目/禁用内容/内嵌 LICENSE 文本）、包目录（manifest 逐文件 sha256）、
#     SHA256SUMS/SHA256SUMS-linux 逐行、PE/deb/rpm/tar.gz 魔数。
#   - 不校验（本轮不做，需外部工具）：deb/rpm 内部文件清单与依赖、Inno 安装器内部载荷、PE 签名
#     （D48：1.0 不做签名）、`lanc --version` 实际打印（需在干净 VM 中运行，见 playbook）。
#   - 干净 VM 验收必须记录资产来源（CI run id + commit + digest）；本脚本只证明"本地资产集自洽"。

param(
    [string]$ArtifactsDir = '',
    [string]$PackageDir = '',
    [string]$Sha256Sums = '',
    [string]$ExpectCommit = '',
    [string]$Json = '',
    [switch]$SkipFileHashes,
    [switch]$Strict,
    [switch]$NoWrite,
    # C+1（repair 481）起：调用 dist/linux/audit-packages.py 只读审计 Linux tar/deb/rpm 内部 SBOM/LICENSE/manifest/sums
    # （V-481-2；C 树无 audit-packages.py；C 仍按 verify-f03 记录 Linux 无 SBOM 限制；rpm 在无 rpm2cpio 的宿主上记 limitation）
    [switch]$AuditLinuxInternals,
    [string]$LinuxAuditJson = ''
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    function Read-Text([string]$p) {
        if (-not (Test-Path -LiteralPath $p)) { return $null }
        try { return (Get-Content -LiteralPath $p -Raw -Encoding UTF8) } catch { return $null }
    }
    function Read-JsonAny([string]$p) {
        $t = Read-Text $p
        if ($null -eq $t -or $t.Trim().Length -eq 0) { return $null }
        try { return ($t | ConvertFrom-Json) } catch { return $null }
    }
    function Prop($obj, [string]$name, $default = $null) {
        if ($null -eq $obj) { return $default }
        if ($obj -is [System.Collections.IDictionary]) {
            if ($obj.Contains($name)) { return $obj[$name] }
            return $default
        }
        $p = $obj.PSObject.Properties[$name]
        if ($null -eq $p) { return $default }
        return $p.Value
    }
    function Short8([string]$s) {
        if (-not $s) { return '' }
        $s = $s.Trim()
        if ($s.Length -le 8) { return $s }
        return $s.Substring(0, 8)
    }
    function File-Hash([string]$full) {
        try { return (Get-FileHash -LiteralPath $full -Algorithm SHA256).Hash.ToLower() } catch { return $null }
    }
    function Get-MagicInfo([string]$full) {
        try {
            $fs = [IO.File]::OpenRead($full)
            try {
                $buf = New-Object byte[] 4
                $n = $fs.Read($buf, 0, 4)
            } finally { $fs.Close() }
        } catch { return [ordered]@{ hex = ''; kind = 'unknown' } }
        $hex = ''
        for ($i = 0; $i -lt $n; $i++) { $hex += $buf[$i].ToString('X2') }
        $kind = 'unknown'
        if ($hex -eq '504B0304') { $kind = 'zip' }
        elseif ($hex.StartsWith('4D5A')) { $kind = 'pe' }
        elseif ($hex -eq '213C6172') { $kind = 'ar/deb' }
        elseif ($hex -eq 'EDABEEDB') { $kind = 'rpm' }
        elseif ($hex.StartsWith('1F8B')) { $kind = 'gzip' }
        return [ordered]@{ hex = $hex; kind = $kind }
    }

    $findings = @()
    $notes = @()
    function Add-Finding([string]$code, [string]$detail) { $script:findings += [ordered]@{ code = $code; detail = $detail } }

    # expected license / commit
    $licenseText = Read-Text (Join-Path $root 'LICENSE')
    $expectedSpdx = ''
    if ($licenseText -and $licenseText -match 'SPDX-License-Identifier:\s*([^\r\n]+)') { $expectedSpdx = $Matches[1].Trim() }
    $headFull = ''
    try { $headFull = ((& git -C $root rev-parse HEAD 2>$null) | Out-String).Trim() } catch { }
    $headShort = Short8 $headFull
    $expect = if ($ExpectCommit) { Short8 $ExpectCommit } else { $headShort }
    $expectSource = if ($ExpectCommit) { 'argument -ExpectCommit' } else { 'git HEAD' }

    $mode = 'artifacts'
    $artDirAbs = ''
    if ($PackageDir) {
        $mode = 'package'
        if ([System.IO.Path]::IsPathRooted($PackageDir)) { $artDirAbs = $PackageDir } else { $artDirAbs = Join-Path $root $PackageDir }
    } else {
        if (-not $ArtifactsDir) { $ArtifactsDir = 'dist\out' }
        if ([System.IO.Path]::IsPathRooted($ArtifactsDir)) { $artDirAbs = $ArtifactsDir } else { $artDirAbs = Join-Path $root $ArtifactsDir }
    }
    if ($mode -eq 'package' -and $PackageDir) {
        # In package mode ArtifactsDir stays empty unless given
        if ($ArtifactsDir) { $artDirAbs = if ([System.IO.Path]::IsPathRooted($ArtifactsDir)) { $ArtifactsDir } else { Join-Path $root $ArtifactsDir } }
    }
    if (-not (Test-Path -LiteralPath $artDirAbs)) { Write-Host "ERROR: directory not found: $artDirAbs"; exit 2 }

    $doc = [ordered]@{
        schema       = 'man-install-artifacts-audit/v1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        tool         = 'scripts/install-verify-artifacts.ps1'
        basis        = '只读：文件哈希/zip 条目/manifest/SBOM/魔数；未运行安装器/未联网/未构建'
        mode         = $mode
        target_dir   = $artDirAbs
        expect_commit = $expect
        expect_commit_source = $expectSource
        expected_license_spdx = $expectedSpdx
        git_head     = $headShort
    }

    if ($mode -eq 'package') {
        $manPath = Join-Path $artDirAbs 'manifest.json'
        $man = Read-JsonAny $manPath
        $pkg = [ordered]@{
            manifest_present = ($null -ne $man)
            manifest_kind    = [string](Prop $man 'kind' '')
            manifest_commit  = [string](Prop $man 'commit' '')
            manifest_version = [string](Prop $man 'version' '')
            manifest_llvm    = [string](Prop $man 'llvm' '')
            manifest_crt     = [string](Prop $man 'crt' '')
            manifest_llvm_bundled = (Prop $man 'llvm_bundled' $null)
            manifest_host    = [string](Prop $man 'host' '')
            files_manifest   = 0
            files_verified   = 0
            files_missing    = @()
            files_hash_mismatch = @()
            extra_files      = @()
            forbidden        = @()
            required_missing = @()
            license_old_mit  = $false
            license_matches_repo = $false
            sbom_present     = $false
            sbom_license     = @()
            sbom_license_matches = $false
            commit_matches_expect = $false
            total_bytes      = 0
        }
        if (-not $man) { Add-Finding 'manifest-missing' '包目录缺少 manifest.json 或无法解析' }
        if ($man) {
            $declared = @(Prop $man 'files' @())
            $pkg.files_manifest = $declared.Count
            $listed = @{}
            foreach ($f in $declared) {
                $rel = [string](Prop $f 'path' '')
                $sha = [string](Prop $f 'sha256' '')
                if (-not $rel) { continue }
                $listed[$rel] = $true
                $full = Join-Path $artDirAbs ($rel -replace '/', '\')
                if (-not (Test-Path -LiteralPath $full)) { $pkg.files_missing += $rel; continue }
                $pkg.files_verified += 1
                $pkg.total_bytes += (Get-Item -LiteralPath $full).Length
                if (-not $SkipFileHashes) {
                    $actual = File-Hash $full
                    if ($actual -ne $sha.ToLower()) { $pkg.files_hash_mismatch += $rel }
                }
            }
            $required = @('LICENSE', 'manifest.json', 'mans.toml', 'README.md', 'sbom.spdx.json')
            foreach ($r in $required) { if (-not (Test-Path -LiteralPath (Join-Path $artDirAbs $r))) { $pkg.required_missing += $r } }
            $hasLanc = (Test-Path -LiteralPath (Join-Path $artDirAbs 'bin\lanc.exe')) -or (Test-Path -LiteralPath (Join-Path $artDirAbs 'bin\lanc'))
            if (-not $hasLanc) { $pkg.required_missing += 'bin/lanc(.exe)' }
            foreach ($r in $pkg.files_missing) { Add-Finding 'file-missing' "manifest 声明的文件缺失: $r" }
            foreach ($r in $pkg.files_hash_mismatch) { Add-Finding 'file-hash-mismatch' "文件 sha256 与 manifest 不符: $r" }
            foreach ($r in $pkg.required_missing) { Add-Finding 'required-missing' "缺少必需文件: $r" }
            # extra files on disk not in manifest (ignore directories)
            $onDisk = @(Get-ChildItem -LiteralPath $artDirAbs -Recurse -File | ForEach-Object { $_.FullName.Substring($artDirAbs.Length).TrimStart('\') -replace '\\', '/' })
            $extra = @($onDisk | Where-Object { $_ -ne 'manifest.json' -and -not $listed.ContainsKey($_) })
            $pkg.extra_files = $extra
            if ($extra.Count -gt 0) { $notes += "包目录有 $($extra.Count) 个不在 manifest.files 中的文件（可能为构建残留）：$($extra -join ', ')" }
            # forbidden names
            $bad = @($onDisk | Where-Object { $_ -match '(?i)(^|/)\.git(/|$)|Man编辑器|Man应用ui库|Pure系统|Man-App' })
            $pkg.forbidden = $bad
            if ($bad.Count -gt 0) { Add-Finding 'forbidden-content' "包含禁用内容: $($bad -join ', ')" }
            # license + sbom
            $lic = Read-Text (Join-Path $artDirAbs 'LICENSE')
            $pkg.license_matches_repo = [bool]($lic -and ($lic -match 'MITNC|NO CLAUDE|LicenseRef'))
            $pkg.license_old_mit = [bool]($lic -and ($lic -notmatch 'MITNC|NO CLAUDE|LicenseRef') -and ($lic -match 'MIT'))
            if ($lic -and -not $pkg.license_matches_repo) { Add-Finding 'license-mismatch' "包内 LICENSE 与仓库 LICENSE（$expectedSpdx）不一致（旧 MIT / 非 MITNC）" }
            $sb = Read-JsonAny (Join-Path $artDirAbs 'sbom.spdx.json')
            if ($sb) {
                $pkg.sbom_present = $true
                $lics = @()
                foreach ($sp in @($sb.packages)) { if ($sp.licenseConcluded) { $lics += [string]$sp.licenseConcluded }; if ($sp.licenseDeclared) { $lics += [string]$sp.licenseDeclared } }
                $pkg.sbom_license = @($lics | Sort-Object -Unique)
                $pkg.sbom_license_matches = [bool](@($pkg.sbom_license | Where-Object { $_ -match 'MITNC|LicenseRef' }).Count -gt 0)
                if (-not $pkg.sbom_license_matches) { Add-Finding 'sbom-license-mismatch' "SBOM 声明 [$($pkg.sbom_license -join ', ')] 与仓库 LICENSE（$expectedSpdx）不一致" }
            } else { Add-Finding 'sbom-missing' '包目录缺少 sbom.spdx.json 或无法解析' }
            $pkg.commit_matches_expect = [bool]((Short8 $pkg.manifest_commit) -eq $expect)
            if (-not $pkg.commit_matches_expect) { Add-Finding 'commit-mismatch' "manifest.commit=$($pkg.manifest_commit) != expected $expect ($expectSource)；该包不是候选 commit 的产物（clean-VM 证据不可用）" }
        }
        $doc.package = $pkg
    } else {
        # ---- artifacts mode ----
        $files = @(Get-ChildItem -LiteralPath $artDirAbs -File | Sort-Object Name)
        $sumsFiles = @()
        if ($Sha256Sums) {
            $sf = if ([System.IO.Path]::IsPathRooted($Sha256Sums)) { $Sha256Sums } else { Join-Path $root $Sha256Sums }
            if (Test-Path -LiteralPath $sf) { $sumsFiles += $sf } else { Add-Finding 'sums-missing' "指定的 SHA256SUMS 不存在: $Sha256Sums" }
        } else {
            foreach ($n in @('SHA256SUMS', 'SHA256SUMS-linux')) {
                $cand = Join-Path $artDirAbs $n
                if (Test-Path -LiteralPath $cand) { $sumsFiles += $cand }
            }
        }
        $sumsResults = @()
        $allListed = @{}
        $allSumsOk = $true
        foreach ($sf in $sumsFiles) {
            $txt = Read-Text $sf
            $entries = @()
            $bad = @(); $missing = @()
            foreach ($line in ($txt -split "`r?`n")) {
                if ($line -match '^\s*([0-9a-fA-F]{64})\s+\*?(.+?)\s*$') {
                    $expected = $Matches[1].ToLower()
                    $name = $Matches[2]
                    $allListed[$name] = $true
                    $full = Join-Path $artDirAbs $name
                    if (-not (Test-Path -LiteralPath $full)) {
                        $missing += $name
                        $entries += [ordered]@{ name = $name; expected_sha256 = $expected; actual_sha256 = $null; present = $false; match = $false }
                    } else {
                        $actual = File-Hash $full
                        $ok = ($actual -eq $expected)
                        if (-not $ok) { $bad += $name }
                        $entries += [ordered]@{ name = $name; expected_sha256 = $expected; actual_sha256 = $actual; present = $true; match = $ok }
                    }
                }
            }
            $sumsResults += [ordered]@{ file = (Split-Path $sf -Leaf); entries = $entries; mismatches = $bad; missing = $missing; ok = ($bad.Count -eq 0 -and $missing.Count -eq 0 -and $entries.Count -gt 0) }
            foreach ($m in $missing) { Add-Finding 'file-missing' "$(Split-Path $sf -Leaf) 列出的文件缺失: $m" }
            foreach ($m in $bad) { Add-Finding 'sums-mismatch' "$(Split-Path $sf -Leaf) 校验失败: $m" }
            if ($bad.Count -gt 0 -or $missing.Count -gt 0 -or $entries.Count -eq 0) { $allSumsOk = $false }
        }
        if ($sumsFiles.Count -eq 0) { Add-Finding 'sums-missing' '目录内没有 SHA256SUMS / SHA256SUMS-linux' }

        $artItems = @()
        foreach ($f in $files) {
            $magic = Get-MagicInfo $f.FullName
            $item = [ordered]@{
                name = $f.Name; size_bytes = $f.Length; mtime = $f.LastWriteTime.ToString('yyyy-MM-dd HH:mm'); sha256 = (File-Hash $f.FullName); magic_hex = $magic.hex; magic_kind = $magic.kind; listed_in_sums = [bool]$allListed.ContainsKey($f.Name)
            }
            if ($f.Name -like '*.zip') {
                try {
                    Add-Type -AssemblyName System.IO.Compression.FileSystem
                    $z = [System.IO.Compression.ZipFile]::OpenRead($f.FullName)
                    try {
                        $names = @($z.Entries | ForEach-Object { $_.FullName })
                        $man = $null
                        $e = $z.GetEntry('manifest.json')
                        if ($e) { $sr = New-Object System.IO.StreamReader($e.Open()); try { $man = ($sr.ReadToEnd() | ConvertFrom-Json) } finally { $sr.Close() } }
                        $sb = $null
                        $se = $z.GetEntry('sbom.spdx.json')
                        if ($se) { $sr2 = New-Object System.IO.StreamReader($se.Open()); try { $sb = ($sr2.ReadToEnd() | ConvertFrom-Json) } finally { $sr2.Close() } }
                        $bad = @($names | Where-Object { $_ -match '(?i)(^|[\\/])\.git([\\/]|$)|Man编辑器|Man应用ui库|Pure系统|Man-App' })
                        $lics = @()
                        if ($sb) { foreach ($sp in @($sb.packages)) { if ($sp.licenseConcluded) { $lics += [string]$sp.licenseConcluded }; if ($sp.licenseDeclared) { $lics += [string]$sp.licenseDeclared } }; $lics = @($lics | Sort-Object -Unique) }
                        $mCommit = [string](Prop $man 'commit' '')
                        $licInZip = $z.GetEntry('LICENSE')
                        $licText = $null
                        if ($licInZip) { $sr3 = New-Object System.IO.StreamReader($licInZip.Open()); try { $licText = $sr3.ReadToEnd() } finally { $sr3.Close() } }
                        $item.zip = [ordered]@{
                            entries = $names.Count
                            manifest_present = ($null -ne $man)
                            manifest_kind = [string](Prop $man 'kind' '')
                            manifest_commit = $mCommit
                            manifest_version = [string](Prop $man 'version' '')
                            manifest_llvm = [string](Prop $man 'llvm' '')
                            manifest_crt = [string](Prop $man 'crt' '')
                            manifest_llvm_bundled = (Prop $man 'llvm_bundled' $null)
                            manifest_files = @(Prop $man 'files' @()).Count
                            bin_lanc_present = [bool]($z.GetEntry('bin/lanc.exe') -or $z.GetEntry('bin/lanc') -or $z.GetEntry('bin\lanc.exe') -or $z.GetEntry('bin\lanc'))
                            license_present = [bool]$licInZip
                            license_text_is_mitnc = [bool]($licText -and ($licText -match 'MITNC|NO CLAUDE|LicenseRef'))
                            sbom_present = ($null -ne $sb)
                            sbom_license = $lics
                            forbidden_entries = $bad
                            commit_matches_expect = [bool]((Short8 $mCommit) -eq $expect)
                        }
                        if (-not $man) { Add-Finding 'zip-manifest-missing' "$($f.Name) 缺少 manifest.json" }
                        if ($bad.Count -gt 0) { Add-Finding 'forbidden-content' "$($f.Name) 内含禁用条目: $($bad -join ', ')" }
                        if (-not $item.zip.commit_matches_expect) { Add-Finding 'commit-mismatch' "$($f.Name) manifest.commit=$mCommit != expected $expect ($expectSource)" }
                        if ($sb -and -not (@($lics | Where-Object { $_ -match 'MITNC|LicenseRef' }).Count -gt 0)) { Add-Finding 'sbom-license-mismatch' "$($f.Name) SBOM 声明 [$($lics -join ', ')] 与仓库 LICENSE（$expectedSpdx）不一致" }
                        if ($licInZip -and -not $item.zip.license_text_is_mitnc) { Add-Finding 'license-mismatch' "$($f.Name) 内 LICENSE 为旧 MIT（非 MITNC-1.0）" }
                    } finally { $z.Dispose() }
                } catch { Add-Finding 'zip-read-error' "$($f.Name) 读取失败: $($_.Exception.Message)" }
            }
            $artItems += $item
        }
        $unlisted = @($files | Where-Object { $_.Name -notmatch '^SHA256SUMS(-linux)?$' -and -not $allListed.ContainsKey($_.Name) } | ForEach-Object { $_.Name })
        if ($unlisted.Count -gt 0) { $notes += "未列入任何 SHA256SUMS 的本地文件：$($unlisted -join ', ')" }
        $doc.artifacts = [ordered]@{ dir = $artDirAbs; files = $artItems; sums = $sumsResults; all_sums_ok = $allSumsOk; unlisted_local = $unlisted }
    }

    if ($AuditLinuxInternals -and $mode -eq 'artifacts') {
        $ap = Join-Path $root 'dist\linux\audit-packages.py'
        if (-not (Test-Path -LiteralPath $ap)) {
            Add-Finding 'linux-internals-audit-unavailable' '未找到 dist/linux/audit-packages.py（C 树无此脚本；C+1 起可用；C 的 Linux tar/deb 无 SBOM 已由 verify-f03/verify-sbom-license 记录为限制）'
        } else {
            $tarF = @($files | Where-Object { $_.Name -match 'linux.*full.*\.tar\.gz$' } | Select-Object -First 1)
            $debF = @($files | Where-Object { $_.Name -match '\.deb$' } | Select-Object -First 1)
            $rpmF = @($files | Where-Object { $_.Name -match '\.rpm$' } | Select-Object -First 1)
            $sumsL = Join-Path $artDirAbs 'SHA256SUMS-linux'
            $outJson = if ($LinuxAuditJson) { if ([System.IO.Path]::IsPathRooted($LinuxAuditJson)) { $LinuxAuditJson } else { Join-Path $root $LinuxAuditJson } } else { Join-Path $env:TEMP ("verify-linux-internals-$expect-$(Get-Date -Format 'HHmmss').json") }
            $aargs = @($ap)
            if ($tarF.Count -gt 0) { $aargs += @('--tar', $tarF[0].FullName) }
            if ($debF.Count -gt 0) { $aargs += @('--deb', $debF[0].FullName) }
            if ($rpmF.Count -gt 0) { $aargs += @('--rpm', $rpmF[0].FullName) }
            if (Test-Path -LiteralPath $sumsL) { $aargs += @('--sums', $sumsL) }
            $aargs += @('--expect-commit', $expect, '--json', $outJson)
            $pyOut = @(); $pyCode = -1
            try { $pyOut = @(& python @aargs 2>&1 | ForEach-Object { "$_" }); $pyCode = $LASTEXITCODE } catch { $pyOut = @("$($_.Exception.Message)"); $pyCode = -1 }
            $aj = $null
            if (Test-Path -LiteralPath $outJson) { $aj = Read-JsonAny $outJson }
            $lfind = @(); $llim = @(); $lpks = @(); $lverdict = ''; $lexpect = ''
            if ($aj) {
                $lfind = @(Prop $aj 'findings' @()); $llim = @(Prop $aj 'limits' @()); $lpks = @(Prop $aj 'packages' @())
                $lverdict = [string](Prop $aj 'verdict' ''); $lexpect = [string](Prop $aj 'expect_commit' '')
            }
            $relJson = if ([System.IO.Path]::IsPathRooted($outJson) -and $outJson.StartsWith($root, [System.StringComparison]::OrdinalIgnoreCase)) { ($outJson.Substring($root.Length).TrimStart('\') -replace '\\', '/') } else { $outJson }
            $doc.linux_internals = [ordered]@{
                script = 'dist/linux/audit-packages.py'
                exit_code = $pyCode
                json = $relJson
                verdict = $lverdict
                expect_commit = $lexpect
                findings = $lfind
                limits = $llim
                packages = $lpks
                stdout_tail = @($pyOut | Select-Object -Last 12)
            }
            if ($null -eq $aj) { Add-Finding 'linux-internals-audit-error' "audit-packages.py 未产生可读 JSON（exit=$pyCode）" }
            elseif ($pyCode -ne 0 -or $lfind.Count -gt 0) { Add-Finding 'linux-internals-findings' "audit-packages.py exit=$pyCode；findings=$($lfind.Count)（tar/deb/rpm 内部 SBOM/LICENSE/manifest/sums；详见 linux_internals）" }
            foreach ($lim in $llim) { $notes += "linux internals limitation: $lim" }
        }
    }

    $doc.findings = $findings
    $doc.notes = $notes
    $doc.verdict = if ($findings.Count -eq 0) { 'OK (self-consistent for stated expect; not a clean-VM/install pass)' } else { "FINDINGS ($($findings.Count)): asset set is NOT a valid release/clean-VM evidence set" }

    if (-not $NoWrite) {
        if (-not $Json) {
            if ($mode -eq 'package') { $Json = 'docs\l9.5\verify-install-artifacts-package-2026-12-22.json' } else { $Json = 'docs\l9.5\verify-install-artifacts-2026-12-22.json' }
        }
        $outPath = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $outPath) | Out-Null
        [IO.File]::WriteAllText($outPath, ($doc | ConvertTo-Json -Depth 12), (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $outPath"
    }
    Write-Host ("INSTALL ARTIFACTS AUDIT mode={0} dir={1} expect_commit={2} ({3})" -f $mode, $artDirAbs, $expect, $expectSource)
    Write-Host ("verdict: {0}" -f $doc.verdict)
    foreach ($fd in $findings) { Write-Host ("  [{0}] {1}" -f $fd.code, $fd.detail) }
    if ($notes.Count -gt 0) { foreach ($n in $notes) { Write-Host ("  note: {0}" -f $n) } }
    if ($Strict -and $findings.Count -gt 0) { exit 2 }
    exit 0
} finally {
    Pop-Location
}
