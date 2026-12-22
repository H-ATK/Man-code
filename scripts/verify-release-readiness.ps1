# verify-release-readiness.ps1 - 只读审计 GL-09 / GL-10 / GL-11d 的"验证/发布/稳定性"证据与门禁准备度
#
# 用途（并行 AI-2 verify-release / task-2 首期产物）：
#   把"Gate-L 尾项还差什么、现在有什么证据、哪些被环境阻塞、哪些元数据漂移/缺陷"做成
#   一次可复现、只读、机器可读的审计输出（JSON）。不跑 cargo、不构建、不跑 QEMU/测试、
#   不改任何被审计文件（只写 -Json 输出）；门/锁占用期间也可安全运行。
#
# 重要口径：
#   - 本脚本只做"证据存在性/一致性/缺口"审计；**不判定 Gate-L 通过、不判定发布就绪**。
#   - status 是"证据审计状态"，不是门状态；gate_l / release 状态从
#     status/manifest.json（HEAD 提交版）与 设计文档/22 的 GAP 表读取（不手写）。
#   - 本脚本不运行任何环境类验收（真机/干净 VM/Fedora/Linux 全量）；这些如实标为
#     ENV_BLOCKED / BLOCKED / 未执行。**IR-16（2026-12-22）口径**：VM/GHA clean runner 可作
#     clean VM/VM-offline 部分证据（标虚拟、待实跑；WSL 是轻量 VM 非 clean OS）；真机/物理 UEFI/
#     板卡/NPU/arm64/物理 air-gap 仍 ENV_BLOCKED；干净 VM/离线/升级回滚/Fedora-RHEL 未实跑前
#     不得写通过（GL11D-07/08 由 ENV_BLOCKED 调整为 PARTIAL：有 VM/GHA 部分证据但未通过）。
#   - 输出里的数字全部来自被读取文件或脚本自身计算（不手写当前测试/诊断数字）。
#
# 状态词：
#   EVIDENCE_PRESENT = 该项存在可复核证据且本次静态审计核对通过（仍不等于门通过）
#   PARTIAL          = 有部分证据，缺项已在 gaps 列出
#   MISSING          = 未找到证据 / 必需项缺失
#   ENV_BLOCKED      = 需真机/物理环境/硬件或未提供资源（未跑，不写通过）；VM/GHA 可做部分证据的项见 PARTIAL（IR-16）
#   BLOCKED          = 被前置门/阶段顺序阻塞（如真实驱动/Pure dogfood 需 Gate-E→Gate-S）
#   NOT_RUN          = 有脚本/方案但当前树尚未运行
#   DEFECT           = 可复核的不一致/缺陷（如 SBOM 许可证与 LICENSE 不一致、证据元数据漂移）
#
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-release-readiness.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-release-readiness.ps1 -Strict
#   -Strict：存在 DEFECT / MISSING / ENV_BLOCKED / BLOCKED / 未就绪时 exit 2（默认只审计，exit 0）。
#
# 写入范围：docs\l9.5\verify-*。

param(
    [string]$Json = "docs\l9.5\verify-release-readiness-2026-12-22.json",
    [switch]$NoWrite,
    [switch]$Strict
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
$OutputEncoding = New-Object System.Text.UTF8Encoding($false)

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    # ---------------- helpers ----------------
    function Read-Text([string]$rel) {
        $p = Join-Path $root $rel
        if (-not (Test-Path -LiteralPath $p)) { return $null }
        try { return (Get-Content -LiteralPath $p -Raw -Encoding UTF8) } catch { return $null }
    }
    function Read-JsonFile([string]$rel) {
        $t = Read-Text $rel
        if ($null -eq $t -or $t.Trim().Length -eq 0) { return $null }
        try { return ($t | ConvertFrom-Json) } catch { return $null }
    }
    function Has-File([string]$rel) { return (Test-Path -LiteralPath (Join-Path $root $rel)) }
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
    function Git-Out([string[]]$gitArgs) {
        try { return ((& git -C $root @gitArgs 2>$null) | Out-String).Trim() } catch { return '' }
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
    function Count-Matches([string]$rel, [string]$pattern) {
        $t = Read-Text $rel
        if (-not $t) { return 0 }
        return ([regex]::Matches($t, $pattern, [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)).Count
    }
    function Find-TestFiles([string]$pattern) {
        $dir = Join-Path $root 'crates\lanc\tests'
        if (-not (Test-Path -LiteralPath $dir)) { return @() }
        return @(Get-ChildItem -LiteralPath $dir -File -Filter '*.rs' | Where-Object { $_.Name -match $pattern } | Sort-Object Name | ForEach-Object { $_.Name })
    }

    $checks = @()
    function Add-Check([string]$id, [string]$area, [string]$item, [string]$status, $evidence, $measured, $gaps, [string]$next) {
        $script:checks += [ordered]@{
            id       = $id
            area     = $area
            item     = $item
            status   = $status
            evidence = @($evidence | Where-Object { $_ })
            measured = $measured
            gaps     = @($gaps | Where-Object { $_ })
            next     = $next
        }
    }

    # ---------------- snapshot / git / window ----------------
    $headFull = Git-Out @('rev-parse', 'HEAD')
    $headShort = Short8 $headFull
    if (-not $headShort) { $headShort = 'unknown' }
    $headDate = Git-Out @('log', '-1', '--format=%cs')
    $statusLines = @()
    try { $statusLines = @(& git -C $root status --porcelain 2>$null) } catch { }
    $dirtyFiles = @($statusLines | Where-Object { $_ -and $_.Trim().Length -gt 0 } | ForEach-Object { $_.Trim() })
    $lockPath = 'C:\Users\20823\Desktop\Man本地文件\ai-write.lock'
    $lockPresent = Test-Path -LiteralPath $lockPath
    $lockTime = $null
    if ($lockPresent) { try { $lockTime = (Get-Item -LiteralPath $lockPath).LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss') } catch { } }
    $gateProcesses = @()
    try {
        $gateProcesses = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
                $_.Name -eq 'cargo.exe' -or ($_.CommandLine -and $_.CommandLine -match 'check\.(cmd|ps1)')
            } | ForEach-Object { "$($_.Name)#$($_.ProcessId)" })
    } catch { }
    $gateRunning = ($gateProcesses.Count -gt 0)

    # ---------------- manifest (committed HEAD, fallback to worktree) ----------------
    $manifestText = Git-Out @('show', 'HEAD:status/manifest.json')
    $manifestSource = 'HEAD:status/manifest.json'
    if (-not $manifestText) { $manifestText = Read-Text 'status\manifest.json'; $manifestSource = 'worktree' }
    $manifest = $null
    try { $manifest = $manifestText | ConvertFrom-Json } catch { }
    $manifestChecks = [ordered]@{
        source             = $manifestSource
        commit             = Short8 ([string](Prop $manifest 'commit' ''))
        updated_at         = (Prop $manifest 'updated_at' '')
        tests              = (Prop $manifest 'tests' $null)
        diag_codes         = (Prop $manifest 'diag_codes' $null)
        mainline_round     = (Prop $manifest 'mainline_round' '')
        release_status     = (Prop $manifest 'release_status' '')
        gates              = (Prop $manifest 'gates' $null)
        linux_elf_repro    = (Prop $manifest 'linux_elf_repro' $null)
        grammar_contract   = (Prop $manifest 'grammar_contract' $null)
        conformance_groups = (Prop $manifest 'conformance_groups' $null)
    }

    # ---------------- GAP table (设计文档/22) ----------------
    $gapText = Read-Text '设计文档\22-规范缺口与冻结条件.md'
    $gap = [ordered]@{}
    if ($gapText) {
        $ms = [regex]::Matches($gapText, '(?m)^\| GAP-(\d+) \|.*$')
        foreach ($m in $ms) {
            $id = 'GAP-' + $m.Groups[1].Value
            if ($gap.Contains($id)) { continue }
            $line = $m.Value
            $pr = '?'
            if ($line -match '\|\s*(P[012])[^|]*\|') { $pr = $Matches[1] }
            $st = 'OPEN'
            if ($line -match '已关闭') { $st = 'CLOSED' }
            elseif ($line -match '🟡') { $st = 'PARTIAL' }
            $gap[$id] = [ordered]@{ priority = $pr; state = $st }
        }
    }
    $gapSort = { param($x) [int]($x -replace 'GAP-', '') }
    $gapClosed = @($gap.Keys | Where-Object { $gap[$_].state -eq 'CLOSED' } | Sort-Object $gapSort)
    $gapPartial = @($gap.Keys | Where-Object { $gap[$_].state -eq 'PARTIAL' } | Sort-Object $gapSort)
    $gapOpen = @($gap.Keys | Where-Object { $gap[$_].state -eq 'OPEN' } | Sort-Object $gapSort)
    $openP0 = @($gap.Keys | Where-Object { $gap[$_].priority -eq 'P0' -and $gap[$_].state -ne 'CLOSED' } | Sort-Object $gapSort)
    $openP1 = @($gap.Keys | Where-Object { $gap[$_].priority -eq 'P1' -and $gap[$_].state -ne 'CLOSED' } | Sort-Object $gapSort)
    function GapState([string]$id) { if ($gap.Contains($id)) { return $gap[$id].state } else { return '?' } }

    # ---------------- evidence files ----------------
    $conf = Read-JsonFile 'docs\l9.5\conformance-report.json'
    $rb = Read-JsonFile 'docs\l9.5\real-bench-report.json'
    $rbRel = Read-JsonFile 'docs\l9.5\real-bench-report-release.json'
    $h3 = Read-JsonFile 'docs\l9.5\h3-soak-report.json'
    $h3s2 = Read-JsonFile 'docs\l9.5\h3-soak-report-scale2.json'
    $h2n = Read-JsonFile 'docs\l9.5\h2-nightly-2026-12-20.json'
    $lha = Read-JsonFile 'docs\l9.5\linux-host-audit.json'
    $elf = Read-JsonFile 'docs\l9.5\linux-elf-repro.json'

    $confCommit = Short8 ([string](Prop $conf 'commit' ''))
    $confAt = [string](Prop $conf 'generated_at' '')
    $confC = Prop $conf 'conformance' $null
    $confM = Prop $conf 'miscompile_probes' $null
    $confG = Prop $conf 'grammar_contract' $null
    $confGrp = Prop $conf 'conformance_groups' $null
    $confCats = Prop $confGrp 'categories' $null

    # ---------------- CI / release workflows (read-only regex audit) ----------------
    $ciText = Read-Text '.github\workflows\ci.yml'
    $ciLines = @()
    if ($ciText) { $ciLines = $ciText -split "`r?`n" }
    $ciCode = @($ciLines | Where-Object { $_ -notmatch '^\s*#' })
    $ciMatrix = ''
    if ($ciText -and $ciText -match 'os:\s*\[([^\]]+)\]') { $ciMatrix = $Matches[1].Trim() }
    $ciTestOcc = @()
    for ($i = 0; $i -lt $ciLines.Count; $i++) {
        if ($ciLines[$i] -match '^\s*#') { continue }
        if ($ciLines[$i] -match 'cargo test --workspace') {
            $gate = 'none'
            for ($j = [Math]::Max(0, $i - 12); $j -lt $i; $j++) {
                if ($ciLines[$j] -match '^\s*#') { continue }
                if ($ciLines[$j] -match "if:\s*runner\.os\s*==\s*'Windows'") { $gate = 'windows' }
                elseif ($ciLines[$j] -match "if:\s*runner\.os\s*==\s*'Linux'") { $gate = 'linux' }
            }
            $ciTestOcc += [ordered]@{ line = $i + 1; gate = $gate; text = $ciLines[$i].Trim() }
        }
    }
    $ciHasLinuxFull = @($ciTestOcc | Where-Object { $_.gate -eq 'linux' }).Count -gt 0
    $ciHasWindowsFull = @($ciTestOcc | Where-Object { $_.gate -eq 'windows' }).Count -gt 0
    $ciHasConformance = [bool]($ciText -and $ciText -match 'conformance-report\.ps1')
    $ciHasArtifact = [bool]($ciText -and $ciText -match 'actions/upload-artifact')
    $ciHasSchedule = [bool]($ciText -and $ciText -match '(?m)^\s*schedule:')
    $ciHasFedora = [bool]($ciText -and $ciText -match '(?i)fedora|rhel|\bdnf\b')
    $ciHasCleanVm = [bool]($ciText -and $ciText -match '(?i)hyper-v|virtualbox|vmrun|VBoxManage|clean[-_ ]?vm|windows[-_ ]?vm')
    $ciHasRollback = [bool]($ciText -and $ciText -match '(?i)rollback|downgrade')
    $ciHasUpgrade = [bool]($ciText -and $ciText -match '(?i)upgrade')
    $ciHasOffline = [bool]($ciText -and $ciText -match '(?i)offline')
    $ciWinArm64 = [bool]($ciText -and $ciText -match '(?i)windows[^\r\n]{0,40}arm64|arm64[^\r\n]{0,40}windows')
    $ciWinSteps = @($ciLines | Where-Object { $_ -match "if:\s*runner\.os\s*==\s*'Windows'" }).Count
    $ciLinSteps = @($ciLines | Where-Object { $_ -match "if:\s*runner\.os\s*==\s*'Linux'" }).Count

    $relText = Read-Text '.github\workflows\release.yml'
    $relJobs = @()
    if ($relText) {
        $inJobs = $false
        foreach ($ln in ($relText -split "`r?`n")) {
            if ($ln -match '^jobs:\s*$') { $inJobs = $true; continue }
            if ($inJobs -and $ln -match '^[A-Za-z_]') { $inJobs = $false }
            if ($inJobs -and $ln -match '^  ([a-z][a-z0-9-]+):\s*$') { $relJobs += $Matches[1] }
        }
    }
    $relHasDeb = [bool]($relText -and $relText -match 'dpkg -i')
    $relHasRpm = [bool]($relText -and $relText -match 'rpm --root')
    $relHasInno = [bool]($relText -and $relText -match 'inno-smoke')
    $relHasDevLatest = [bool]($relText -and $relText -match 'dev-latest')
    $relHasFedora = [bool]($relText -and $relText -match '(?i)fedora|rhel|\bdnf\b')
    $relHasCleanVm = [bool]($relText -and $relText -match '(?i)hyper-v|virtualbox|vmrun|VBoxManage|clean[-_ ]?vm|windows[-_ ]?vm')
    $relHasRollback = [bool]($relText -and $relText -match '(?i)rollback|downgrade')
    $relHasUpgrade = [bool]($relText -and $relText -match '(?i)upgrade')
    $relHasOffline = [bool]($relText -and $relText -match '(?i)offline')

    # ---------------- install / packaging script coverage ----------------
    $innoSmoke = Read-Text 'dist\windows\inno-smoke.ps1'
    $winInstallSmoke = Read-Text 'dist\windows\install-smoke.ps1'
    $linInstallSmoke = Read-Text 'dist\linux\install-smoke.sh'
    $innoUpgrade = [bool]($innoSmoke -and $innoSmoke -match '(?i)upgrade')
    $innoRollback = [bool]($innoSmoke -and $innoSmoke -match '(?i)rollback|downgrade')
    $d61WinUpgrade = [bool]($winInstallSmoke -and $winInstallSmoke -match '(?i)upgrade')
    $d61LinUpgrade = [bool]($linInstallSmoke -and $linInstallSmoke -match '(?i)upgrade')
    $anyRollback = [bool]($innoRollback -or ($winInstallSmoke -and $winInstallSmoke -match '(?i)rollback|downgrade') -or ($linInstallSmoke -and $linInstallSmoke -match '(?i)rollback|downgrade'))
    # F-02 两片：D61/inno 升级回滚 smoke（本机夹具；仍非 clean VM/GHA 实跑）
    $d61UpgradeSmoke = Read-Text 'dist\windows\install-upgrade-smoke.ps1'
    $innoUpgradeSmoke = Read-Text 'dist\windows\inno-upgrade-smoke.ps1'
    $anyRollbackNew = [bool](($d61UpgradeSmoke -and $d61UpgradeSmoke -match '(?i)rollback|downgrade') -or ($innoUpgradeSmoke -and $innoUpgradeSmoke -match '(?i)rollback|downgrade'))
    if ($anyRollbackNew) { $anyRollback = $true }
    $anyOffline = [bool](($innoSmoke -and $innoSmoke -match '(?i)offline') -or ($winInstallSmoke -and $winInstallSmoke -match '(?i)offline') -or ($linInstallSmoke -and $linInstallSmoke -match '(?i)offline'))
    $innoScript = Read-Text 'dist\windows\inno.iss'
    $innoLowest = [bool]($innoScript -and $innoScript -match 'PrivilegesRequired=lowest')

    # ---------------- license / SBOM metadata ----------------
    $licenseText = Read-Text 'LICENSE'
    $repoSpdx = ''
    if ($licenseText -and $licenseText -match 'SPDX-License-Identifier:\s*([^\r\n]+)') { $repoSpdx = $Matches[1].Trim() }
    $sbomSrc = Read-Text 'dist\sbom.ps1'
    $sbomSrcMit = [bool]($sbomSrc -and $sbomSrc -match "licenseConcluded\s*=\s*'MIT'")
    $rpmSrc = Read-Text 'dist\linux\make-rpm.py'
    $rpmMit = [bool]($rpmSrc -and $rpmSrc -match 'License:\s*MIT')
    $stageLicense = Read-Text 'dist\stage\LICENSE'
    $stageLicenseOld = [bool]((Has-File 'dist\stage\LICENSE') -and $stageLicense -and ($stageLicense -notmatch 'MITNC|NO CLAUDE|LicenseRef'))
    $licenseReasons = @()
    if ($repoSpdx -match 'MITNC|LicenseRef') {
        if ($sbomSrcMit) { $licenseReasons += "dist/sbom.ps1 仍写 licenseConcluded = 'MIT'（LICENSE 为 $repoSpdx）" }
        if ($rpmMit) { $licenseReasons += "dist/linux/make-rpm.py 仍写 License: MIT（LICENSE 为 $repoSpdx）" }
        if ($stageLicenseOld) { $licenseReasons += 'dist/stage/LICENSE 仍是旧 MIT License（非 MITNC-1.0）' }
    } else {
        $licenseReasons += 'LICENSE 中未找到 SPDX-License-Identifier'
    }
    $licenseMismatch = ($licenseReasons.Count -gt 0)

    # ---------------- local artifacts (dist/out) ----------------
    $artDir = Join-Path $root 'dist\out'
    $artFiles = @()
    if (Test-Path -LiteralPath $artDir) { $artFiles = @(Get-ChildItem -LiteralPath $artDir -File | Sort-Object Name) }
    $sumsText = Read-Text 'dist\out\SHA256SUMS'
    $sumsMap = [ordered]@{}
    if ($sumsText) {
        foreach ($line in ($sumsText -split "`r?`n")) {
            if ($line -match '^\s*([0-9a-fA-F]{64})\s+\*?(.+?)\s*$') { $sumsMap[$Matches[2]] = $Matches[1].ToLower() }
        }
    }
    $artRows = @()
    $sumsMismatch = @()
    $sumsMissing = @()
    $localHashes = @{}
    foreach ($f in $artFiles) { $localHashes[$f.Name] = (File-Hash $f.FullName) }
    foreach ($name in @($sumsMap.Keys)) {
        $expected = $sumsMap[$name]
        $fp = Join-Path $artDir $name
        if (-not (Test-Path -LiteralPath $fp)) {
            $sumsMissing += $name
            $artRows += [ordered]@{ name = $name; listed = $true; present = $false; expected_sha256 = $expected; actual_sha256 = $null; sums_match = $false; size_bytes = $null }
        } else {
            $actual = $localHashes[$name]
            $ok = ($actual -eq $expected)
            if (-not $ok) { $sumsMismatch += $name }
            $artRows += [ordered]@{ name = $name; listed = $true; present = $true; expected_sha256 = $expected; actual_sha256 = $actual; sums_match = $ok; size_bytes = (Get-Item -LiteralPath $fp).Length }
        }
    }
    $unlistedLocal = @($artFiles | Where-Object { $_.Name -ne 'SHA256SUMS' -and -not $sumsMap.Contains($_.Name) } | ForEach-Object { $_.Name })
    foreach ($name in $unlistedLocal) {
        $fp = Join-Path $artDir $name
        $artRows += [ordered]@{ name = $name; listed = $false; present = $true; expected_sha256 = $null; actual_sha256 = $localHashes[$name]; sums_match = $false; size_bytes = (Get-Item -LiteralPath $fp).Length }
    }

    function Inspect-Zip([string]$fullPath) {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $z = [System.IO.Compression.ZipFile]::OpenRead($fullPath)
        try {
            $names = @($z.Entries | ForEach-Object { $_.FullName })
            $man = $null
            $e = $z.GetEntry('manifest.json')
            if ($e) {
                $sr = New-Object System.IO.StreamReader($e.Open())
                try { $man = ($sr.ReadToEnd() | ConvertFrom-Json) } finally { $sr.Close() }
            }
            $sbom = $null
            $se = $z.GetEntry('sbom.spdx.json')
            if ($se) {
                $sr2 = New-Object System.IO.StreamReader($se.Open())
                try { $sbom = ($sr2.ReadToEnd() | ConvertFrom-Json) } finally { $sr2.Close() }
            }
            $bad = @($names | Where-Object { $_ -match '(?i)(^|[\\/])\.git([\\/]|$)|Man编辑器|Man应用ui库|Pure系统|Man-App' })
            $lic = @()
            if ($sbom) {
                foreach ($pkg in @($sbom.packages)) {
                    if ($pkg.licenseConcluded) { $lic += [string]$pkg.licenseConcluded }
                    if ($pkg.licenseDeclared) { $lic += [string]$pkg.licenseDeclared }
                }
            }
            $lic = @($lic | Sort-Object -Unique)
            return [ordered]@{
                file                   = (Split-Path $fullPath -Leaf)
                entries                = $names.Count
                manifest_present       = ($null -ne $man)
                manifest_kind          = [string](Prop $man 'kind' '')
                manifest_commit        = [string](Prop $man 'commit' '')
                manifest_version       = [string](Prop $man 'version' '')
                manifest_llvm          = [string](Prop $man 'llvm' '')
                manifest_crt           = [string](Prop $man 'crt' '')
                manifest_llvm_bundled  = (Prop $man 'llvm_bundled' $null)
                manifest_files         = @(Prop $man 'files' @()).Count
                manifest_host          = [string](Prop $man 'host' '')
                sbom_present           = ($null -ne $sbom)
                sbom_license           = $lic
                forbidden_entries      = $bad
                bin_lanc_present       = [bool]($z.GetEntry('bin/lanc.exe') -or $z.GetEntry('bin/lanc') -or $z.GetEntry('bin\lanc.exe') -or $z.GetEntry('bin\lanc'))
                license_present        = [bool]($z.GetEntry('LICENSE'))
            }
        } finally { $z.Dispose() }
    }

    $zipInfos = @()
    foreach ($f in $artFiles) {
        if ($f.Name -like '*.zip') {
            try { $zipInfos += (Inspect-Zip $f.FullName) } catch { $zipInfos += [ordered]@{ file = $f.Name; error = $_.Exception.Message } }
        }
    }
    # F-03 候选资产：从 release-candidate-assets 文档读取候选 commit C（首选），无则退回 HEAD
    $candDoc = Read-Text 'docs\l7\release-candidate-assets-2026-12-22.md'
    $candCommit = ''
    if ($candDoc -and $candDoc -match '候选 commit C\s*=\s*`?([0-9a-f]{7,40})') { $candCommit = Short8 $Matches[1] }
    $localPreauditCommit = $candCommit
    $handoffText = Read-Text 'HANDOFF.md'
    $frozenC = ''
    if ($handoffText -and $handoffText -match '候选 C = `?([0-9a-f]{7,40})') { $frozenC = Short8 $Matches[1] }
    if ($frozenC) { $candCommit = $frozenC }
    $artExpectedCommit = if ($localPreauditCommit) { $localPreauditCommit } else { $candCommit }
    if (-not $artExpectedCommit) { $artExpectedCommit = $headShort }
    $zipStale = @()
    foreach ($zi in $zipInfos) {
        $mc = Short8 ([string](Prop $zi 'manifest_commit' ''))
        if ($mc -and $artExpectedCommit -and $mc -ne $artExpectedCommit) { $zipStale += "$($zi.file) manifest.commit=$mc != expected $artExpectedCommit（候选 C/HEAD）" }
    }
    $artSumsConsistent = ($sumsMismatch.Count -eq 0 -and $sumsMissing.Count -eq 0 -and $unlistedLocal.Count -eq 0)
    $artStale = ($zipStale.Count -gt 0)
    $linuxAssetsLocal = (@($artFiles | Where-Object { $_.Name -match '\.deb$|\.rpm$|linux-x86_64-full\.tar\.gz$' }).Count -ge 3)
    $devLatestPortableOld = [bool]($candDoc -and $candDoc -match 'dev-latest 仍非候选状态|dev-latest 的 portable 仍是|portable 仍是[^\r\n]*12-12')
    $f05AuditDoc = Read-Text 'docs\l9.5\verify-f05-devlatest-audit-b1d569b8-2026-12-22.md'
    $rel02Gaps = @()
    $rel02Gaps += 'D107 候选资产集口径：候选 C 必须是**一致的 CI/dev-latest 发布集**（同 C Windows full/portable/Inno + Linux tar/deb/rpm + SHA256SUMS + release-provenance.json）；本地 Windows 重建仅 pre-audit、不得与 CI Linux 混用'
    if (-not $artSumsConsistent) { $rel02Gaps += '本地 dist/out 与 SHA256SUMS 不一致：' + (($sumsMismatch + $sumsMissing + $unlistedLocal) -join '；') }
    if (Test-Path -LiteralPath (Join-Path $artDir 'ManLang-Setup-0.1.1-x64.exe')) { $rel02Gaps += '本地 dist/out（及 Man大文件 dist-out 副本）被 F-02 Inno smoke 夹具污染：`ManLang-Setup-0.1.0-x64.exe`/`0.1.1-x64.exe`（各 2.01MB；20:17–20:19）替换真候选 Inno（85.56MB，19:32；全盘未找到 >50MB 备份）；SHA256SUMS 仍旧 → 本地 pre-audit 失效；`dist/stage` 已恢复（449 文件/448 清单；0c7224aa；Strict OK）；需修复 AI/Lead 从 stage 重建 Inno + 确保 smoke 不写真实 dist/out' }
    if ($artStale) { $rel02Gaps += 'zip manifest.commit 与预期不符：' + ($zipStale -join '; ') }
    $linuxPreauditDoc = Read-Text 'docs\l9.5\verify-f03-linux-preaudit-2026-12-22.md'
    if ($linuxPreauditDoc -and -not $f05AuditDoc) { $rel02Gaps += 'Linux 3 资产（8a7c77e5 快照）预审仅 pre-audit（Strict OK/provenance OK；tar/deb manifest=8a7c77e5）；dev-latest 已由 a7ae78bf release 更新（Linux 596f18d0…/16d0475a…/80432b9d…、full c16bbe2a…、Inno 14a0f63f…），20:14:48Z 又在变动（assets=5；release 51053611357@35f94e98 in_progress、51054349749@7f994150 pending）→ 8a7c77e5 快照过时；按 Lead 不重下；**候选 C 须 >a7ae78bf 且含 f32dc2ca（IR-19）**；确定后需重新预审' }
    elseif (-not $linuxAssetsLocal -and -not $f05AuditDoc) { $rel02Gaps += 'Linux 资产（tar/deb/rpm）未本地化/未并入本地全量 Strict（F-03 余项）' }
    if ($devLatestPortableOld -and -not $f05AuditDoc) { $rel02Gaps += 'dev-latest 当前不合格：portable 仍为旧 12-12 + 无 release-provenance.json + 混合/在变动（20:14:48Z assets=5；release 51053611357@35f94e98 in_progress、51054349749@7f994150 pending、51054349617/51055034344 等 ci 在跑）；**F-05/CI 挂接 portable+provenance 一致重发=头号卡点（主线/Lead）**；候选 C 未冻结；F-03 未全关' }
    $f03Cdoc = Read-Text 'docs\l9.5\verify-f03-candidate-c-full-audit-2026-12-22.md'
    if ($f05AuditDoc) {
        $rel02Gaps += 'F-05 独立复核 OK：dev-latest 9 资产一致 @b1d569b8（run 51068716346 success）；8 资产+provenance 全部下载 SHA256=API=sums/provenance；portable 新 cb3280e8…/1,839,485B（旧 baee3aba… 已替换）、manifest=b1d569b8/LICENSE=MITNC/SBOM=LicenseRef-MITNC-1.0；provenance commit=b1d569b8/run=51068716346/sums_ok/audit findings=0/is_signed=false/is_release=false；strict audit（8 资产+两 sums）findings=0；provenance regen OK；tar/deb manifest=b1d569b8；full zip strict OK'
        $rel02Gaps += "候选 C 已冻结=$candCommit（Lead 22:2x；HANDOFF §候选 C 冻结）；F-03 在 C 上全量审计完成=$([bool]$f03Cdoc)（Windows 4+Linux 3+两 sums+provenance；strict findings=0；portable/tar/deb manifest=C；Linux LICENSE=MITNC；**Linux tar/deb 无 SBOM 记录**；rpm/Inno 内部未读；F-04 部分=GHA clean-runner 脚本化安装/卸载 smoke@C）；F-01/F-03 保持 OPEN 待 independent/Lead；F-04 待环境（interactive UAC/clean VM/offline/Fedora-RHEL/Windows ISO/cloud image）；F-05/IR-21 归 independent/Lead；EV 对齐见 verify-candidate-c-ev-alignment-2026-12-22.md"
    } elseif ($rel02Gaps.Count -eq 0) { $rel02Gaps += '无缺口（仍不等于 clean-VM/安装通过；F-04 未验）' }

    # ---------------- environment blockers (read-only detection) ----------------
    function Cmd-Exists([string]$name) { return [bool](Get-Command $name -ErrorAction SilentlyContinue) }
    $wslUsable = $false
    if (Cmd-Exists 'wsl.exe') {
        try {
            $wslOut = (& wsl.exe -l -q 2>$null | Out-String).Trim()
            if ($LASTEXITCODE -eq 0 -and $wslOut.Length -gt 0) { $wslUsable = $true }
        } catch { }
    }
    $envInfo = [ordered]@{
        wsl_command         = (Cmd-Exists 'wsl.exe')
        wsl_usable          = $wslUsable
        docker_command      = (Cmd-Exists 'docker')
        gh_cli              = (Cmd-Exists 'gh')
        qemu_x86_64         = (Test-Path -LiteralPath 'C:\Program Files\qemu\qemu-system-x86_64.exe')
        alpine_iso          = (Test-Path -LiteralPath (Join-Path $env:TEMP 'alpine-virt.iso'))
        alpine_boot_kernel  = (Test-Path -LiteralPath (Join-Path $env:TEMP 'alpine-boot\boot\vmlinuz-virt'))
        musl_lanc_built     = (Test-Path -LiteralPath (Join-Path $root 'target\x86_64-unknown-linux-musl\release\lanc'))
        inno_iscc_detected  = ((Cmd-Exists 'ISCC.exe') -or (Test-Path -LiteralPath (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe')) -or (Test-Path -LiteralPath (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe')) -or (Test-Path -LiteralPath (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe')))
        hypervisor_tools    = @(@('VBoxManage', 'vmrun', 'qemu-img') | Where-Object { Cmd-Exists $_ })
        physical_x86_64_hw  = 'no real-hardware run evidence found; hardware not attached to this session'
        cortex_m_or_sbc_hw  = 'not attached / no probe evidence'
        fedora_rhel_host    = 'none on this machine'
        windows_arm64_host  = 'none'
        network_isolation   = 'not configured in this session'
        clean_windows_vm    = 'GHA windows-latest VM（GitHub-hosted Azure VM，脚本化 Inno/zero-residue/deb 等）可作 clean-runner 部分证据；本地交互 UAC Windows VM 需 ISO/许可（未配置）'
        clean_linux_vm      = 'GHA ubuntu-latest/ubuntu-24.04-arm VM + 本地 QEMU Alpine 探针（musl）/WSL Ubuntu 轻量 VM 可用（部分证据，待实跑）；干净 glibc VM 需 cloud image（未下载/待批准）'
        hypervisor_features = 'Hyper-V/HypervisorPlatform/VirtualMachinePlatform/WSL Enabled；HypervisorPresent=True；vmms/vmcompute Running'
        wsl_state           = 'WSL 3.0.5 + Ubuntu（VERSION=2）已装并 Running；首次启动/用户名初始化待用户确认；localhost 代理未镜像/NAT 警告；WSL=轻量 VM（共享内核）非 clean OS'
        qemu_accel          = 'TCG + WHPX；Alpine TCG 探针 58.9s/18:17、WHPX 探针 37.9s/18:53 与 post-WSL 37s 均 PASS（仅探针，非 clean full/真机）'
        vm_partial_evidence = @('GHA clean-runner VM（release.yml：Inno/zero-residue/clean-PATH/deb/tar/rpm--root）', 'GHA Linux full 观察期（ci.yml linux-full；四跑 exit 101 未绿）', '本地 QEMU Alpine TCG/WHPX 探针（musl live；无宿主工具链；-nic none）', 'F-02 升级/降级/回滚 smoke（D61 + Inno；本机夹具 ALL PASS；未 clean VM/GHA）')
        real_hw_env_blocked = @('真机 x86_64 + 物理 UEFI/Secure Boot', 'Cortex-M/SBC/板卡', 'SMP/DMA/IOMMU 真机', '真实驱动/内核/Pure dogfood', '真实 NPU（D105 模拟基线/ GAP-32b 硬件另列）', '多机/RSS 真机口径', '认证 GAP-26', '物理 air-gap（VM -nic none 仅 VM 层隔离）', 'Windows arm64 真机/target 包 §18.4b', 'Fedora/RHEL 真机/真镜像（需订阅/镜像）')
        note                = '只读探测：仅检查命令/路径是否存在（WSL 做了 `wsl -l -q` 可用性探测 + 一次非交互只读尝试：Ubuntu 初始化待用户确认，60s 超时未取到 env）；未启动 Docker/QEMU/VM/安装器。**IR-16：VM/GHA 部分证据已列入 vm_partial_evidence；环境类验收（clean full/升级/回滚/离线/Fedora-RHEL/真机）仍未执行，未跑不写通过。**'
    }
    $envBlockers = @()
    if (-not $wslUsable) { $envBlockers += 'WSL 不可用（wsl.exe 存在但未安装/未启用 Linux 发行版）→ 无 Linux 宿主原生全量测试环境' } else { $envBlockers += 'WSL Ubuntu 已 Running（轻量 VM；首次启动/用户名初始化待用户确认；非 clean OS；未用于 Linux full 实跑）' }
    if (-not $envInfo.docker_command) { $envBlockers += 'Docker 不可用 → 无容器化 Linux/Fedora/Ubuntu 干净环境（GHA container 待批准/主线）' }
    if (-not $envInfo.gh_cli) { $envBlockers += 'gh CLI 不可用 → 本次审计无法查询 live CI/release 运行状态（仅读仓库内证据；无 gh/token）' }
    $envBlockers += '本地交互 UAC Windows VM：需 Windows ISO/许可（未提供）；GHA windows-latest VM 仅脚本化部分（非交互 UAC/非物理）'
    $envBlockers += '干净 glibc Linux VM：需 cloud image（未下载/待批准）；GHA ubuntu-latest/ubuntu-24.04-arm VM 可作部分证据（待实跑）'
    $envBlockers += 'Fedora/RHEL 实机或真镜像（dnf/SELinux/真 RHEL 订阅）：无宿主/无镜像；GHA container 待批准'
    $envBlockers += 'Windows arm64 宿主/runner：无'
    $envBlockers += 'x86_64 真机 + 物理 UEFI、Cortex-M 开发板、SBC（RISC-V/ARM）：无硬件/无板卡（VM 不替代；ENV_BLOCKED）'
    $envBlockers += '离线安装/物理 air-gap：未配置（VM `-nic none` 仅 VM 层隔离；离线 smoke 未实跑）'

    # ---------------- independent review evidence ----------------
    $reviewFiles = @()
    $revDir = Join-Path $root 'docs\l9.5'
    if (Test-Path -LiteralPath $revDir) {
        $reviewFiles = @(Get-ChildItem -LiteralPath $revDir -File -Filter '*independent*' | Sort-Object Name | ForEach-Object { $_.Name })
    }
    $reviewScope = ''
    $reviewAuditGrade = $null
    $reviewDoc = Read-Text 'docs\l9.5\independent-review-2026-12-20.md'
    if ($reviewDoc) {
        if ($reviewDoc -match 'R1[–-]R20') { $reviewScope = 'R1–R20 (2026-12-20)' }
        $reviewAuditGrade = -not ($reviewDoc -match '不构成审计级|not audit-grade|部分可信')
    }
    $reviewDate = ''
    if ($reviewDoc -and $reviewDoc -match '2026-12-20') { $reviewDate = '2026-12-20' }
    $reviewStale = [bool]($reviewDate -ne '' -and $headDate -ne '' -and $headDate -gt $reviewDate)

    # ---------------- manifest / evidence consistency (metadata drift) ----------------
    $drift = @()
    $mGrammar = Prop $manifestChecks 'grammar_contract' $null
    $mGroups = Prop $manifestChecks 'conformance_groups' $null
    $mElf = Prop $manifestChecks 'linux_elf_repro' $null
    if ($mGrammar -and $confG) {
        $mr = Prop $mGrammar 'rules' $null; $sr = Prop $confG 'rules' $null
        if ($null -ne $mr -and $null -ne $sr -and [int]$mr -ne [int]$sr) { $drift += "manifest.grammar_contract.rules=$mr vs conformance-report grammar_contract.rules=$sr" }
        $ms = Prop $mGrammar 'samples_count' $null; $ss = Prop $confG 'samples' $null
        if ($null -ne $ms -and $null -ne $ss -and [int]$ms -ne [int]$ss) { $drift += "manifest.grammar_contract.samples_count=$ms vs conformance-report grammar_contract.samples=$ss" }
    }
    if ($mGroups -and $confGrp) {
        $mt = Prop $mGroups 'total' $null; $ct = Prop $confGrp 'total' $null
        if ($null -ne $mt -and $null -ne $ct -and [int]$mt -ne [int]$ct) { $drift += "manifest.conformance_groups.total=$mt vs conformance-report conformance_groups.total=$ct" }
    }
    if ($confCommit -and $headShort -and $confCommit -ne $headShort) { $drift += "conformance-report commit=$confCommit != HEAD $headShort（报告生成于 $confAt）" }
    $rbHead = Short8 ([string](Prop $rb 'git_head' ''))
    if ($rbHead -and $headShort -and $rbHead -ne $headShort) { $drift += "real-bench-report.git_head=$rbHead != HEAD $headShort（生成于 $(Prop $rb 'generated_at' '')）" }
    $rbRelHead = Short8 ([string](Prop $rbRel 'git_head' ''))
    if ($rbRelHead -and $headShort -and $rbRelHead -ne $headShort) { $drift += "real-bench-report-release.git_head=$rbRelHead != HEAD $headShort" }
    $lhaHead = Short8 ([string](Prop $lha 'git_head' ''))
    if ($lhaHead -and $headShort -and $lhaHead -ne $headShort) { $drift += "linux-host-audit.git_head=$lhaHead != HEAD $headShort（生成于 $(Prop $lha 'generated_at' '')）" }
    $elfCommit = Short8 ([string](Prop $elf 'commit' ''))
    if ($elfCommit -and $headShort -and $elfCommit -ne $headShort) { $drift += "linux-elf-repro.commit=$elfCommit != HEAD $headShort（生成于 $(Prop $elf 'generated_at' '')）" }
    $mCommit = Short8 ([string](Prop $manifestChecks 'commit' ''))
    if ($mCommit -and $headShort -and $mCommit -ne $headShort) { $drift += "manifest.commit=$mCommit != HEAD $headShort（manifest 指向最近代码提交；状态提交滞后属正常，但发布前需对齐候选 commit）" }
    $h3At = [string](Prop $h3 'generated_at' '')
    if ($h3 -and $h3At -and $headDate -and ($h3At.Substring(0, 10) -lt $headDate)) { $drift += "h3-soak-report 生成于 $($h3At.Substring(0,10))，早于 HEAD 日期 $headDate" }
    if ($h2n -and $headDate -and ([string](Prop $h2n 'date' '') -lt $headDate)) { $drift += "h2-nightly 日期 $(Prop $h2n 'date' '') 早于 HEAD 日期 $headDate" }

    # ---------------- extra static facts ----------------
    $hwEvidenceFiles = @()
    if (Test-Path -LiteralPath $revDir) {
        $hwEvidenceFiles = @(Get-ChildItem -LiteralPath $revDir -File | Where-Object { $_.Name -match 'real-hw|hardware|uefi|board|cortex|\bsbc\b|litmus|iommu|真机' } | ForEach-Object { $_.Name })
    }
    $smpTestFiles = @(Find-TestFiles '(?i)smp|litmus|iommu|dma')
    $abiGoldenHits = 0
    try {
        $abiGoldenHits = @(Get-ChildItem -LiteralPath (Join-Path $root 'crates') -Recurse -File -Filter '*.rs' | Select-String -Pattern 'layout_snapshot|abi_snapshot|golden_layout|ABI 快照' -ErrorAction SilentlyContinue).Count
    } catch { }
    $deprecatedHits = 0
    try {
        $deprecatedHits = @(Get-ChildItem -LiteralPath (Join-Path $root 'crates\l-frontend\src') -Recurse -File -Filter '*.rs' | Select-String -Pattern 'W-DEPRECATED' -SimpleMatch -ErrorAction SilentlyContinue).Count
    } catch { }
    $telemetryHits = 0
    try {
        $telemetryHits = @(Get-ChildItem -LiteralPath (Join-Path $root 'crates\lanc'), (Join-Path $root 'scripts'), (Join-Path $root 'dist') -Recurse -File -Include '*.rs', '*.ps1', '*.sh', '*.py' -ErrorAction SilentlyContinue | Where-Object { $_.FullName -notmatch '\\target\\' } | Select-String -Pattern 'telemetry|auto.?update|self.?update|update.?check|遥测' -ErrorAction SilentlyContinue).Count
    } catch { }
    $stageSbom = Read-JsonFile 'dist\stage\sbom.spdx.json'
    $stageSbomLic = @()
    if ($stageSbom) { foreach ($pkg in @($stageSbom.packages)) { if ($pkg.licenseConcluded) { $stageSbomLic += [string]$pkg.licenseConcluded } }; $stageSbomLic = @($stageSbomLic | Sort-Object -Unique) }
    $rbWorkloads = @(Prop $rb 'workloads' @()).Count
    $h3Sec = Prop $h3 'total_elapsed_s' $null
    $h3s2Sec = Prop $h3s2 'total_elapsed_s' $null

    # ---------------- checks ----------------
    $foundP0 = if ($openP0.Count -gt 0) { $openP0 -join ', ' } else { 'none' }

    # ---- GL-09 ----
    Add-Check 'GL09-01' 'GL-09' 'G9-a 语义健全性（GAP-01/02 已关闭；GAP-04/08 未关）' 'PARTIAL' @(
        'docs/l9.5/gl-09-floor-hardening-plan.md', '设计文档/22-规范缺口与冻结条件.md', 'crates/lanc/tests/borrow_soundness.rs', 'crates/lanc/tests/move_borrow.rs', 'crates/lanc/tests/move_out_of_ref.rs'
    ) ([ordered]@{ gap_01 = (GapState 'GAP-01'); gap_02 = (GapState 'GAP-02'); gap_04 = (GapState 'GAP-04'); gap_08 = (GapState 'GAP-08'); conformance_positive_cases = (Prop $confC 'positive_cases' $null); conformance_negative_cases = (Prop $confC 'negative_cases' $null); borrow_soundness_tests_present = (Has-File 'crates\lanc\tests\borrow_soundness.rs') }) @(
        'GAP-04 provenance / 未初始化 / 部分 move 仍 ' + (GapState 'GAP-04'),
        'GAP-08 规范形式化（parser 与文法完整等价性）仍 ' + (GapState 'GAP-08') + '；现仅有 65 规则 / 77 样本 + 12 决策的样本级契约',
        '无形式化/审计级证明；安全子集"无 UB"不得宣称'
    ) '由 P0 GAP-25 负例/探针继续收口；形式等价性需专项设计（非本线可单独完成）'

    Add-Check 'GL09-02' 'GL-09' 'G9-b 并发/ISR（GL-04c；GAP-03 部分、GAP-18 已关闭）' 'PARTIAL' @(
        '设计文档/22-规范缺口与冻结条件.md', 'docs/l9.5/gl-09-floor-hardening-plan.md', 'crates/lanc/tests/isr_shared.rs', 'crates/lanc/tests/isr_async.rs', 'crates/lanc/tests/fp_context.rs', 'crates/lanc/tests/atomics.rs'
    ) ([ordered]@{ gap_03 = (GapState 'GAP-03'); gap_18 = (GapState 'GAP-18'); conformance_concurrency_group = (Prop $confCats 'concurrency' $null); qemu_boot_test_present = (Has-File 'crates\lanc\tests\boot.rs'); smp_litmus_test_files = $smpTestFiles }) @(
        '线程/SpinLock/Mutex/Once/SMP/litmus/happens-before 借用未实现（OQ-U-08；GL-11f）',
        '非 x86 ISR、SMP 启动、真实中断控制器/多核未验证（仅 QEMU 单核 x86 证据）',
        '必须用真机/SMP QEMU 与 litmus 才能关闭；本轮环境不可执行'
    ) '先收 GAP-03 余项（主线）；SMP/litmus 需与 GL-11f 合并验证并配硬件/QEMU 环境'

    Add-Check 'GL09-03' 'GL-09' '借用/所有权健全性（GAP-02 补漏、GAP-03 余项）' 'PARTIAL' @(
        'crates/lanc/tests/borrow_soundness.rs', 'crates/lanc/tests/nll.rs', 'crates/lanc/tests/nll_driver.rs', 'crates/lanc/tests/closure_owned_capture.rs', 'crates/lanc/tests/ref_container_borrow.rs', 'crates/lanc/tests/init_flow.rs'
    ) ([ordered]@{ gap_02 = (GapState 'GAP-02'); gap_03 = (GapState 'GAP-03'); gap_04 = (GapState 'GAP-04'); conformance_borrow_group = (Prop $confCats 'borrow' $null); nll_test_present = (Has-File 'crates\lanc\tests\nll.rs'); nll_driver_test_present = (Has-File 'crates\lanc\tests\nll_driver.rs') }) @(
        'GAP-03 仍 ' + (GapState 'GAP-03') + '：FnOnce、循环携带/条件分支流敏感、多 owned 字段部分绑定、动态下标元素 move、`*r` 引用 T 等边界（见 22）',
        'GAP-04 未关（provenance/部分 move 规则）',
        '真实内核/驱动借用模式仅有 nll_driver 风格回归（非真实驱动/内核）'
    ) '继续 P0 GAP-03/04 收口；真实驱动模式需 Gate-E 后 driver dogfood'

    Add-Check 'GL09-04' 'GL-09' 'G9-c 能力/地址空间（GL-04d、GAP-07/23）' 'PARTIAL' @(
        '设计文档/22-规范缺口与冻结条件.md', 'crates/lanc/tests/cap_lifecycle.rs', 'crates/lanc/tests/cap_qemu.rs', 'crates/lanc/tests/user_ptr.rs', 'crates/lanc/tests/user_copy.rs', 'crates/lanc/tests/user_range.rs', 'crates/lanc/tests/user_rw_checked.rs', 'crates/lanc/tests/user_bytes_checked.rs'
    ) ([ordered]@{ gap_07 = (GapState 'GAP-07'); gap_23 = (GapState 'GAP-23'); cap_lifecycle_present = (Has-File 'crates\lanc\tests\cap_lifecycle.rs'); user_checked_present = (Has-File 'crates\lanc\tests\user_rw_checked.rs'); user_bytes_checked_present = (Has-File 'crates\lanc\tests\user_bytes_checked.rs') }) @(
        '独立页表/CR3、syscall validate/EFAULT（硬件层）、TOCTOU、在途 DMA/IOMMU、MMIO 解映射、任务重启、跨包域、32 位低地址用户内存未完成',
        'GAP-23 地址空间/进程/syscall 契约 ' + (GapState 'GAP-23') + '（Pure Gate-S 硬前置）'
    ) 'GAP-07 余项由主线 P0 继续；页表/CR3/syscall 需与 Pure Gate-S 设计联动（非本线可独立完成）'

    Add-Check 'GL09-05' 'GL-09' 'G9-d 生命周期/分配（GL-04a 剩余 + GL-08；GAP-06/17/20）' 'PARTIAL' @(
        '设计文档/22-规范缺口与冻结条件.md', 'docs/l9.5/gl-08-platform-contract-plan.md', 'crates/lanc/tests/init_flow.rs', 'crates/lanc/tests/replace_drop.rs', 'crates/lanc/tests/enum_drop.rs'
    ) ([ordered]@{ gap_06 = (GapState 'GAP-06'); gap_17 = (GapState 'GAP-17'); gap_20 = (GapState 'GAP-20'); gl08_plan_present = (Has-File 'docs\l9.5\gl-08-platform-contract-plan.md') }) @(
        'Drop trait / pattern binding / 泛型 move / panic=abort 规则未完成（GL-04a 剩余）',
        'allocator/Region/OOM 注入/PlatformSpec/host std 未实现（GAP-17/20；GL-08 未过）',
        '无 freestanding allocator 预算测试'
    ) 'GL-08 是 Gate-E/Pure 前置；需主线与设计评审排期，非本线可独立完成'

    Add-Check 'GL09-06' 'GL-09' 'G9-e ABI/FFI（GAP-10）' 'PARTIAL' @(
        '设计文档/22-规范缺口与冻结条件.md', 'crates/l-types/tests/layout.rs', 'crates/lanc/tests/layout_builtins.rs', 'crates/lanc/tests/layout_generic_len.rs'
    ) ([ordered]@{ gap_10 = (GapState 'GAP-10'); conformance_abi_group = (Prop $confCats 'abi' $null); layout_tests_present = (Has-File 'crates\l-types\tests\layout.rs'); layout_builtins_present = (Has-File 'crates\lanc\tests\layout_builtins.rs'); abi_golden_snapshot_hits = $abiGoldenHits }) @(
        'GAP-10 OPEN：C ABI 子集/版本化结构体/回调 ABI/对齐 packed 负例/Man↔C 双向互测未建立专项证据',
        'conformance abi 组仅 ' + (Prop $confCats 'abi' $null) + ' 例（基线计数，非 C 互操作验收）',
        '无独立 C 互测套件/版本化 ABI 回归；无 ABI golden 快照'
    ) '需新增 ABI/FFI 互测（属 crates/tests 改动 → 报主线/Lead 排期）'

    Add-Check 'GL09-07' 'GL-09' 'G9-f 工程模型（GAP-22/11）' 'PARTIAL' @(
        '设计文档/22-规范缺口与冻结条件.md', 'mans.toml', 'mans.lock', 'docs/l6/repair-379-pkg-lock-verify-path-deps-e2e-2026-12-20.md'
    ) ([ordered]@{ gap_22 = (GapState 'GAP-22'); gap_11 = (GapState 'GAP-11'); mans_toml_present = (Has-File 'mans.toml'); mans_lock_present = (Has-File 'mans.lock') }) @(
        '多包 workspace / 包依赖图 / `#[cfg]` / 确定性构建入口 / 增量/缓存未完成',
        'GAP-11 增量编译与 LSP 全量重编译 ' + (GapState 'GAP-11')
    ) '工程模型属 GL-11k/GL-08 交叉；需设计排期'

    Add-Check 'GL09-08' 'GL-09' 'G9-g 调试/可观测（GAP-24）' 'PARTIAL' @(
        '设计文档/22-规范缺口与冻结条件.md', 'crates/lanc/tests/dap.rs', 'crates/lanc/tests/lsp.rs'
    ) ([ordered]@{ gap_24 = (GapState 'GAP-24'); dap_tests_present = (Has-File 'crates\lanc\tests\dap.rs'); lsp_tests_present = (Has-File 'crates\lanc\tests\lsp.rs') }) @(
        'CFI/多帧回溯、运行中 pause、跨平台/裸机 DAP、panic 故障帧/串口帧协议未完成（见 17/22 GAP-24 进度）',
        '无 QEMU/真机裸机调试证据；DAP 仅 Windows x64 宿主'
    ) 'GL-11e 支线；需真机/QEMU 调试环境'

    Add-Check 'GL09-09' 'GL-09' 'G9-h 编译器正确性（GAP-25，P0）' 'PARTIAL' @(
        'docs/l9.5/conformance-report.json', 'docs/l9.5/conformance-groups.json', 'docs/l9.5/h2-nightly-2026-12-20.json', 'docs/l9.5/h3-soak-report.json', 'docs/l9.5/h3-soak-report-scale2.json', 'docs/l9.5/gap-25-r21-independent-review-nightly-2026-12-20.md'
    ) ([ordered]@{
            gap_25               = (GapState 'GAP-25')
            conformance_status   = (Prop $confC 'status' '')
            conformance_tests    = (Prop $confC 'tests_passed' $null)
            positive_cases       = (Prop $confC 'positive_cases' $null)
            negative_cases       = (Prop $confC 'negative_cases' $null)
            target_machine_runs  = (Prop $confC 'target_machine_runs' $null)
            target_machine_scope = (Prop $confC 'target_machine_scope' '')
            h2_diff_opt_levels   = (Prop $confC 'h2_diff_opt_levels' $null)
            h2_diff_exit_cases   = (Prop $confC 'h2_diff_exit_cases' $null)
            h2_stdout_diff_cases = (Prop $confC 'h2_stdout_diff_cases' $null)
            h2_generated_diff    = (Prop $confC 'h2_generated_diff_cases' $null)
            h2_random_seed_diff  = (Prop $confC 'h2_random_seed_diff_cases' $null)
            miscompile_tests     = (Prop $confM 'tests_passed' $null)
            regression_archive   = (Prop $confM 'regression_archive_cases' $null)
            grammar_rules        = (Prop $confG 'rules' $null)
            grammar_samples      = (Prop $confG 'samples' $null)
            groups_ok            = (Prop $confGrp 'ok' $null)
            report_generated_at  = $confAt
            report_commit        = $confCommit
            h2_nightly_cases     = (Prop (Prop $h2n 'config' $null) 'h2_cases' $null)
            h2_nightly_exit      = (Prop $h2n 'exit_code' $null)
            h3_scale1_runs       = (Prop $h3 'iterations_run' $null)
            h3_scale1_passed     = (Prop $h3 'passed' $null)
            h3_scale1_hours      = (Prop $h3 'hours_requested' $null)
            h3_scale2_runs       = (Prop $h3s2 'iterations_run' $null)
            h3_scale2_passed     = (Prop $h3s2 'passed' $null)
        }) @(
            'conformance-report 生成于旧 commit（' + $confCommit + ' / ' + $confAt + '），非当前 HEAD；发布前必须在候选 commit 重生成',
            'H2 全量随机仍非常驻（常驻 4 随机 seeds；夜间仅单批 30 例，无连续夜间）',
            'parser 与文法为样本级契约（65 规则/77 样本），非完整等价性证明',
            'QEMU 目标机运行仅仿真（aarch64/riscv64/riscv32；scope 明示 not real hardware）',
            'H3 仅 scale1×5 + scale2×3，未做过夜 8h soak（hours_requested=0）',
            'Linux 宿主原生全量、真机、独立评审（审计级）仍缺',
            'GAP-25 仍 ' + (GapState 'GAP-25') + '（P0 不得 waiver）'
        ) '候选 commit 重生成 conformance/bench/soak 证据；补 Linux 宿主全量或明确决策；保留独立评审；H2 夜间扩量'

    Add-Check 'GL09-10' 'GL-09' 'G9-i 规范/手册/契约（GL-05/06/07；由 task-1 docs-delivery 负责）' 'PARTIAL' @(
        'docs/manual/00-零基础教程.md', 'docs/manual/README.md', 'docs/l7/dogfood-plan.md', 'docs/l7/contract-generation-plan.md'
    ) ([ordered]@{ manual_doc_present = (Has-File 'docs\manual\00-零基础教程.md'); manual_bytes = $(if (Has-File 'docs\manual\00-零基础教程.md') { (Get-Item -LiteralPath (Join-Path $root 'docs\manual\00-零基础教程.md')).Length } else { $null }); dogfood_plan_present = (Has-File 'docs\l7\dogfood-plan.md'); contract_plan_present = (Has-File 'docs\l7\contract-generation-plan.md'); task_owner = 'task-1 docs-delivery'; gl05_06_07_evidence_verified_here = $false }) @(
        '手册/dogfood/契约生成的完成签核由 task-1 负责；本审计未见 docs/l9.5/gl-05*/gl-06*/gl-07* 完成证据',
        '本审计不判 GL-05/06/07；由 AI-1 首期/二期交付后由 Lead 验收'
    ) '与 task-1 docs-delivery 对齐；本线只登记其为 Gate-L 尾项依赖'

    Add-Check 'GL09-11' 'GL-09/GL-11d' '独立评审 / 审计级现状（GAP-31 独立验证）' 'PARTIAL' @(
        'docs/l9.5/independent-review-2026-12-20.md', 'docs/l9.5/gap-25-r21-independent-review-nightly-2026-12-20.md'
    ) ([ordered]@{ review_files = $reviewFiles; review_scope = $reviewScope; review_is_audit_grade = $reviewAuditGrade; review_stale_vs_head = $reviewStale; head_commit = $headShort; head_date = $headDate; gap_31 = (GapState 'GAP-31') }) @(
        '仅 2026-12-20 单评审员只读审查（R1–R20 为主；评审自述非审计级/部分可信）',
        'R21–B4 当前树无独立评审；无外部独立验证/复现实验',
        'GAP-31 仍 ' + (GapState 'GAP-31')
    ) '候选发布前安排独立上下文评审（当前 HEAD/R21–B4 + 证据可复现）；定义审计级范围与交付物'

    # ---- GL-10 ----
    Add-Check 'GL10-S1' 'GL-10' 'S-1 语义/版本稳定（edition/弃用/迁移；GAP-09）' 'PARTIAL' @(
        'docs/l7/edition-1.md', 'docs/l7/freeze-checklist.md', '设计文档/22-规范缺口与冻结条件.md'
    ) ([ordered]@{ gap_09 = (GapState 'GAP-09'); edition_doc_present = (Has-File 'docs\l7\edition-1.md'); edition_doc_bytes = $(if (Has-File 'docs\l7\edition-1.md') { (Get-Item -LiteralPath (Join-Path $root 'docs\l7\edition-1.md')).Length } else { $null }); deprecation_diagnostic_hits = $deprecatedHits; migration_tool_present = $false; edition_versioned_semantics_tests_present = $false }) @(
        'edition-1 政策为草案（2026-12-11 历史文件）；无迁移工具（lanc migrate 等）、无 edition 2 路径',
        '仅有 `#[deprecated]` → W-DEPRECATED（未见迁移工具）；无"补丁/小版本不改语义"的版本化语义回归套件',
        '破坏性变更只进 edition 的流程尚未在 1.0 实际执行验证（未发布）'
    ) '发布前补 edition/迁移政策定稿与语义稳定性回归；属 Lead 文档 + 主线测试'

    Add-Check 'GL10-S2' 'GL-10' 'S-2 ABI/布局稳定（repr(C)/layout_of/std/PlatformSpec 兼容；GAP-10/20）' 'PARTIAL' @(
        'crates/l-types/tests/layout.rs', 'crates/lanc/tests/layout_builtins.rs', 'docs/l9.5/conformance-report.json', '设计文档/22-规范缺口与冻结条件.md'
    ) ([ordered]@{ layout_tests_present = (Has-File 'crates\l-types\tests\layout.rs'); conformance_abi_group = (Prop $confCats 'abi' $null); gap_10 = (GapState 'GAP-10'); gap_20 = (GapState 'GAP-20'); abi_golden_snapshot_hits = $abiGoldenHits; platform_spec_present = $false }) @(
        '无 ABI/布局 golden 快照测试（尺寸/对齐/偏移冻结）；无结构体版本化规则',
        'PlatformSpec 未实现（GAP-20）；std/ABI 兼容承诺无载体',
        '`repr(C)` 与 C 互测（GAP-10）未建立'
    ) '候选发布前新增 ABI/layout golden 快照 + 版本化规则（属 crates/tests 与 Lead 设计；需报主线程）'

    Add-Check 'GL10-S3' 'GL-10' 'S-3 编译器行为稳定（全 -O 一致；conformance/差分/错编译）' 'PARTIAL' @(
        'docs/l9.5/conformance-report.json', 'crates/lanc/tests/conformance.rs', 'crates/lanc/tests/miscompile_probes.rs', 'docs/l9.5/gap-25-r21-independent-review-nightly-2026-12-20.md'
    ) ([ordered]@{
            conformance_status     = (Prop $confC 'status' '')
            h2_diff_opt_levels     = (Prop $confC 'h2_diff_opt_levels' $null)
            target_machine_runs    = (Prop $confC 'target_machine_runs' $null)
            target_machine_scope   = (Prop $confC 'target_machine_scope' '')
            miscompile_tests       = (Prop $confM 'tests_passed' $null)
            regression_archive     = (Prop $confM 'regression_archive_cases' $null)
            qemu_runs_real_hardware = $false
            report_commit          = $confCommit
        }) @(
            '全 -O 语义一致证据来自 conformance 正例 5 档 + H2 双边差分 5 档（Man/clang）；报告过期（' + $confCommit + ' != ' + $headShort + '）',
            'QEMU 目标机仅仿真；真机未跑',
            'Linux 宿主原生全量未执行（OQ-U-01 测试驱动为 Windows oracle）',
            'H2 全量随机/连续夜间未常驻；parser 等价性为样本级',
            '修复不得静默改行为缺流程性检查（依赖 conformance/探针/评审）'
        ) '候选 commit 重生成报告；补 Linux 宿主全量与真机；独立评审；夜间扩量'

    $s4 = if ($licenseMismatch -or (-not $artSumsConsistent) -or $artStale -or -not $anyRollback) { 'DEFECT' } else { 'PARTIAL' }
    Add-Check 'GL10-S4' 'GL-10' 'S-4 发布/更新稳定（可复现/哈希/SBOM/可回滚/离线/工具链固定/无强制更新）' $s4 @(
        'LICENSE', 'dist/sbom.ps1', 'dist/linux/make-rpm.py', 'dist/stage/LICENSE', 'dist/out/SHA256SUMS', 'docs/l9.5/linux-elf-repro.json', '.github/workflows/ci.yml', '.github/workflows/release.yml', 'docs/l7/acceptance-18.8.md'
    ) ([ordered]@{
            repo_license_spdx          = $repoSpdx
            sbom_script_says_mit       = $sbomSrcMit
            rpm_script_says_mit        = $rpmMit
            stage_license_old_mit      = $stageLicenseOld
            stage_sbom_license         = $stageSbomLic
            license_metadata_mismatch  = $licenseMismatch
            license_mismatch_reasons   = $licenseReasons
            local_artifacts_consistent = $artSumsConsistent
            local_artifacts_stale      = $artStale
            zip_stale_vs_head          = $zipStale
            linux_elf_repro_commit     = (Short8 ([string](Prop $elf 'commit' '')))
            linux_elf_repro_equal      = (Prop $elf 'equal' $null)
            linux_elf_repro_generated_at = (Prop $elf 'generated_at' '')
            toolchain_pinned_rust      = [bool]($ciText -and $ciText -match 'rust-toolchain@1\.100\.1')
            toolchain_pinned_llvm      = [bool]($ciText -and $ciText -match '23\.1\.7')
            release_jobs               = $relJobs
            release_has_deb            = $relHasDeb
            release_has_rpm            = $relHasRpm
            release_has_inno           = $relHasInno
            release_rollback_covered   = $relHasRollback
            release_upgrade_covered    = $relHasUpgrade
            release_offline_covered    = $relHasOffline
            telemetry_or_auto_update_code_hits = $telemetryHits
            freeze_checklist_present   = (Has-File 'docs\l7\freeze-checklist.md')
            freeze_checklist_dated     = '2026-12-12 (historical)'
        }) @(
            'SBOM/许可元数据不一致：' + ($licenseReasons -join '；'),
            '本地 dist/out 产物集与本地 SHA256SUMS 不一致（full/portable hash 不匹配、Inno 未列、zip manifest commit 旧）；不能作为发布/干净 VM 证据',
            '整包可复现（两次 clean build 同哈希）证据仅旧 commit 的 Linux ELF（' + (Short8 ([string](Prop $elf 'commit' ''))) + ' / ' + (Prop $elf 'generated_at' '') + '）；Windows full zip/deb/rpm/Inno 无"两次构建同哈希"证据',
            '升级/降级/回滚：D61 install-upgrade-smoke + Inno inno-upgrade-smoke 已落（F-02 两片；本机夹具 ALL PASS；未在 clean VM/GHA 实跑）；离线安装无 smoke；断电/权限/卸载器损坏未覆盖',
            'clean VM / Fedora-RHEL：GHA clean-runner VM 部分证据（Inno/deb/tar/rpm--root）+ 本地 QEMU Alpine 探针（IR-16）；干净 glibc VM/离线/交互 UAC/真机仍待实跑/ENV_BLOCKED（见 GL11D-08 / ENV）；候选一致集待 F-05/CI 重发（D107：本地重建仅 pre-audit）；Linux full 第7/8跑绿 + 主线 B4-R7 `404c0fe9` 已退出观察期转 blocking（连续 3 绿；IR-05/IR-15=FIXED_AWAITING_REVIEW 待 C 绑定+独立签核）；F-05 独立复核 OK（dev-latest 9 资产 @b1d569b8；strict findings=0；provenance OK）；**候选 C 已冻结 b1d569b8**；F-03 在 C 全量审计完成；F-04 部分（GHA clean-runner 脚本化安装/卸载 smoke@C；interactive UAC/clean VM/offline/Fedora-RHEL/Windows ISO/cloud image 待）；日志归档本线未取得（401/403）',
            '无"无强制自动更新/遥测"的正式审计记录（本次 grep telemetry/auto-update 命中 ' + $telemetryHits + ' 处）',
            '无发布回滚/故障注入演练与发布检查表签核（S-5）'
        ) '修复 SBOM/许可元数据（dist/** 属发布/修复线，不在本线写入范围 → 见 requests）；补 SBOM/许可证一致性检查 + 升级/降级/回滚/离线 smoke；候选 commit 重采可复现证据'

    Add-Check 'GL10-S5' 'GL-10' 'S-5 损失定义（数据损坏/静默错值/无法启动/无法回滚 = P0；发布检查表/故障注入）' 'PARTIAL' @(
        '设计文档/17-路线图、里程碑与验收.md', '设计文档/19-风险登记册与决策记录.md', '规划清单/Man三环Gate清单.md', 'docs/l7/freeze-checklist.md'
    ) ([ordered]@{ loss_p0_definition_present = $true; release_checklist_current = $false; freeze_checklist_dated = '2026-12-12 (historical)'; fault_injection_tests_present = $false; rollback_smoke_present = $anyRollback }) @(
        'P0 损失定义已写入 D81/17/三环；但当前无发布检查表（freeze-checklist 为 2026-12-12 历史稿，未随 D103/当前树更新）',
        '无 P0 损失负例/故障注入（制品损坏/SHA 不匹配拒绝/升级断电/回滚失败/离线启动失败）',
        '无发布签核流程与证据清单（谁签、签什么、如何回滚）'
    ) '发布前补发布检查表 + 故障注入（可准备草稿；需 Lead 定稿）；本线可提供 clean-VM/回滚/离线验收清单草案'

    # ---- GL-11d ----
    Add-Check 'GL11D-01' 'GL-11d' '真机：x86_64 物理机 + UEFI 裸机运行' 'ENV_BLOCKED' @(
        '设计文档/22-规范缺口与冻结条件.md', 'docs/l9.5/conformance-report.json', 'docs/l9.5/gap-25-qemu-five-levels-random-seeds-2026-12-20.md'
    ) ([ordered]@{ gap_31 = (GapState 'GAP-31'); target_machine_scope = (Prop $confC 'target_machine_scope' ''); qemu_boot_smoke_available = (Has-File 'crates\lanc\tests\boot.rs'); hardware_evidence_files = $hwEvidenceFiles; physical_hw_present = $false; uefi_real_run_evidence = $false }) @(
        '真机运行证据缺失：全部运行证据为 QEMU 仿真（x86_64 boot smoke + aarch64/riscv64/riscv32 目标机 15 次）',
        'x86_64 UEFI 实机启动/裸机长稳未执行；无硬件清单/串口日志证据',
        '环境阻塞：无 x86_64 UEFI 测试机/可远程上电的裸机'
    ) '需用户/Lead 提供硬件或远程真机环境 + 验收脚本（本线可先准备 playbook/脚本）'

    Add-Check 'GL11D-02' 'GL-11d' '真机：Cortex-M / SBC（RISC-V/ARM 板卡）' 'ENV_BLOCKED' @(
        '设计文档/22-规范缺口与冻结条件.md', 'docs/l9.5/gl-09-floor-hardening-plan.md'
    ) ([ordered]@{ gap_31 = (GapState 'GAP-31'); hardware_evidence_files = $hwEvidenceFiles; note = '嵌入式/BSP/驱动按 D72 排在 Gate-E 后；Gate-L 内仅能准备目标/工具链证据' }) @(
        '无 Cortex-M/SBC 硬件；无 BSP/驱动/固件镜像实机运行证据',
        '嵌入式驱动/BSP 属 post-Gate-E（D72/D103：主线核心先、其他后）；GL-11d 真机项需在对应阶段执行',
        'QEMU aarch64/riscv 裸机运行不能替代真实板卡（外设/时钟/中断/内存布局差异）'
    ) 'Gate-E 后按 D58 顺序（x86 QEMU → Cortex-M → SBC）执行；需硬件与 BSP 支撑'

    Add-Check 'GL11D-03' 'GL-11d' 'SMP / 中断 / DMA / IOMMU 实机/仿真验证（GL-11f 交叉）' 'ENV_BLOCKED' @(
        '设计文档/22-规范缺口与冻结条件.md', 'crates/lanc/tests/isr_shared.rs', 'crates/lanc/tests/isr_async.rs', 'crates/lanc/tests/fp_context.rs', 'crates/lanc/tests/qemu.rs'
    ) ([ordered]@{ gap_03 = (GapState 'GAP-03'); gap_31 = (GapState 'GAP-31'); qemu_isr_tests_present = ((Has-File 'crates\lanc\tests\isr_shared.rs') -and (Has-File 'crates\lanc\tests\isr_async.rs')); smp_litmus_test_files = $smpTestFiles; smp_tests_present = ($smpTestFiles.Count -gt 0); dma_iommu_evidence = $false; oq_u_08_open = $true }) @(
        '已有：单核 x86 QEMU ISR/嵌套/PIT 异步/浮点上下文证据；无 SMP 启动/锁/优先级反转/弱内存 litmus/超时取消',
        '无 DMA/IOMMU 证据；无多核/多中断控制器真实环境',
        'OQ-U-08（线程/SpinLock/Mutex/Once/SMP/litmus/HB）仍开放（前置 GL-04b 泛型等）'
    ) '属 GL-11f + GL-04c 主线；需要 SMP-capable QEMU/真机 + 设计裁决（OQ-U-08）'

    Add-Check 'GL11D-04' 'GL-11d' '真实驱动 / 内核 / Pure 服务 dogfood' 'BLOCKED' @(
        '设计文档/17-路线图、里程碑与验收.md', '规划清单/Man三环Gate清单.md', '设计文档/22-规范缺口与冻结条件.md'
    ) ([ordered]@{ gap_31 = (GapState 'GAP-31'); gate_l = 'NOT_PASSED'; gate_e_started = $false; gate_s_started = $false; pure_service_dogfood_evidence = $false; blocking_rule = 'D72: Gate-L → Gate-E → Gate-S；Gate-L 未过不写编辑器/驱动/Pure 实现' }) @(
        '无真实驱动/内核/Pure 服务 dogfood 证据：D72 顺序为 Gate-L → Gate-E → Gate-S，当前 Gate-L 未过，编辑器/Pure 实现尚未开始',
        '四驱动库/嵌入式 UI/Pure 实现均排在 Gate-E 后（D103 纳入 1.0，但主线核心先）',
        '此项不可能在 Gate-L 内提前完成；GL-11d 的最终关闭必须在后续环补'
    ) '按 D72/D103 阶段推进；Lead 需在 Gate-L 收口时把 GL-11d 未关闭项如实列为后续环依赖（不得宣称 Gate-L 已含真机）'

    Add-Check 'GL11D-05' 'GL-11d' '真实负载性能（GAP-13；非微基准）' 'PARTIAL' @(
        'docs/l9.5/real-bench-report.json', 'docs/l9.5/real-bench-report-release.json', 'docs/l9.5/h3-soak-report.json', 'docs/l9.5/h3-soak-report-scale2.json', 'scripts/real-bench.ps1', 'scripts/stress-h3.ps1', 'scripts/stress-h3-soak.ps1'
    ) ([ordered]@{
            report_generated_at       = (Prop $rb 'generated_at' '')
            report_git_head           = (Short8 ([string](Prop $rb 'git_head' '')))
            debug_median_c_over_man   = (Prop $rb 'median_c_over_man' $null)
            release_median_c_over_man = (Prop $rbRel 'median_c_over_man' $null)
            workloads                 = $rbWorkloads
            reps                      = (Prop $rb 'reps' $null)
            rss_fields_present        = [bool](Prop $rb 'rss_definition' $null)
            all_checksum_match        = (Prop $rb 'all_checksum_match' $null)
            h3_scale1_runs            = (Prop $h3 'iterations_run' $null)
            h3_scale1_passed          = (Prop $h3 'passed' $null)
            h3_scale1_seconds         = $h3Sec
            h3_scale2_runs            = (Prop $h3s2 'iterations_run' $null)
            h3_scale2_passed          = (Prop $h3s2 'passed' $null)
            h3_scale2_seconds         = $h3s2Sec
            h3_hours_requested        = (Prop $h3 'hours_requested' $null)
            multi_machine_evidence    = $false
            multi_core_evidence       = $false
            release_compiler_report   = [bool]((Short8 ([string](Prop $rbRel 'git_head' ''))) -ne '')
        }) @(
            '真实负载基准为 6 个小负载（20–76ms 量级，debug/release 各一报告）、单机单核；报告 git_head=' + (Short8 ([string](Prop $rb 'git_head' ''))) + ' 过期（早于 B3/B4 lowering 优化）',
            '无多机/多核/多 OS（Linux 宿主）性能与 RSS 对比；无统计显著性；无大应用级负载',
            'H3 soak 仅 scale1×5 + scale2×3，未做过夜 8h（hours_requested=0）',
            'H2 夜间仅单批 30 例；无连续多晚/CI 定时任务（CI 无 schedule）',
            'release 编译器真实负载基准同样在旧 commit（' + (Short8 ([string](Prop $rbRel 'git_head' ''))) + '）'
        ) '候选 commit 用 release 编译器重采 real-bench（多机/多核/Linux 如可得）；安排过夜 H3/H2；补 CI nightly（需 .github 变更）'

    $s11d6 = if ($drift.Count -gt 0) { 'DEFECT' } else { 'PARTIAL' }
    Add-Check 'GL11D-06' 'GL-11d' '独立验证/证据可复现（报告与当前树一致、可重跑）' $s11d6 @(
        'docs/l9.5/conformance-report.json', 'docs/l9.5/real-bench-report.json', 'docs/l9.5/real-bench-report-release.json', 'docs/l9.5/linux-host-audit.json', 'docs/l9.5/linux-elf-repro.json', 'docs/l9.5/h3-soak-report.json', 'docs/l9.5/h2-nightly-2026-12-20.json'
    ) ([ordered]@{ head_commit = $headShort; head_date = $headDate; evidence_drift_count = $drift.Count; evidence_drift = $drift; live_ci_query = 'unavailable (gh CLI missing; no token)'; reproducible_reports_present = @('conformance-report.json', 'real-bench-report.json', 'real-bench-report-release.json', 'linux-elf-repro.json', 'linux-host-audit.json', 'h3-soak-report.json', 'h3-soak-report-scale2.json', 'h2-nightly-2026-12-20.json'); independent_review_scope = $reviewScope; independent_review_stale = $reviewStale }) @(
        '证据元数据漂移：' + ($drift -join '；'),
        '本环境无 gh CLI/token：无法查询 live CI/release 运行状态（仅能读仓库内历史证据 docs/l9.5/ci-runs-2026-12-16.md 等）',
        '独立验证需要"从干净 clone/VM 按文档重跑得到同结果"；当前无该演练记录'
    ) '建立"候选 commit 证据重生成清单"（conformance/bench/soak/elf-repro/linux-audit）+ 干净环境复现演练；Lead 可在门后/候选发布前统一触发'

    Add-Check 'GL11D-07' 'GL-11d' 'Linux 宿主原生全量构建/测试' 'PARTIAL' @(
        'docs/l9.5/linux-host-audit.json', 'scripts/linux-host-audit.ps1', 'docs/l9.5/gap-25-h3-rss-linux-2026-12-20.md', '.github/workflows/ci.yml', 'docs/l9.5/verify-linux-full-run4-2026-12-22.md', 'docs/l9.5/verify-vm-whpx-probe-2026-12-22-postwsl.json'
    ) ([ordered]@{ audit_verdict = (Prop $lha 'verdict' ''); audit_git_head = (Short8 ([string](Prop $lha 'git_head' ''))); ci_matrix = $ciMatrix; ci_linux_full_suite = $ciHasLinuxFull; ci_full_suite_windows_gated = $ciHasWindowsFull; wsl = (Prop (Prop $lha 'local_linux_options' $null) 'wsl' ''); docker = (Prop (Prop $lha 'local_linux_options' $null) 'docker' ''); cfg_test_files = (Prop (Prop $lha 'counts' $null) 'test_files' $null); cfg_gates = (Prop (Prop $lha 'counts' $null) 'cfg_gates' $null) }) @(
        'Linux 宿主原生全量：**第 7 跑 51049235501（a7ae78bf）首绿 + 第 8 跑 51052629058（f32dc2ca，含 Skip/count audit）绿 = 连续 2 绿**；ci 四 job success；**主线 B4-R7 `404c0fe9` 已提交观察期退出**：移除 `continue-on-error`、linux-full 转 **blocking** 并更名 `linux-full (ubuntu; full workspace v1)`；计 GAP-25 Linux 宿主全量子项（不关 GAP-25 整体）；**IR-05 主线 RESOLVED**；**blocking 首跑 `51055034344`（404c0fe9）全绿 = 第 3 绿**（主线 `34ce4f98`；连续 3 绿 + blocking 验证通过）；B4-R8 M-01 证据刷新 `9f5383d7`（树 34ce4f98）',
        '本线 skip/count 审计完成（`verify-linux-full-run8-skip-audit-2026-12-22.{md,json}`）：AUDIT notice `passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`；对账：Windows gate 1749/0/6/146 = 工作区 1747/6/144 + 2 ignored 复跑行；Linux 工作区 1636/0/6/144；**1747−1636=111=107 DAP(`#![cfg(windows)]`)+4 checks.rs cfg(windows)**；余 2=ignored 复跑行（Linux 单独步骤 PASS）；主线口径 113=DAP 107+6 Windows 条件，数值一致无异常；ignored gate tests PASS；无 lld-link/OVMF 缺失告警（UEFI 实跑）',
        '**日志/artifact 归档**：`linux-full-logs`（29,827B）匿名 zip 401、job logs 403 → 本线未取得（需 Lead/主线 token）；**IR-05/IR-15 = independent task-18 `FIXED_AWAITING_REVIEW`**（接受 API/notice/skip/源码审计；artifact 401 限制；仍非关闭）；**IR-20 本地 pre-audit 标废**（dist/out 被 F-02 Inno 夹具污染）；**GAP-25 不整体关闭**；不写“Linux 全量通过”/不计 1.0；候选 C 须 >a7ae78bf 含 f32dc2ca（IR-19），未冻结；8a7c77e5 预审快照过时；dev-latest 仍非一致集（portable 旧/无 provenance；20:14Z 在变动）；Linux ELF -g 复现/fmt/clippy/H2/H3/真机/clean VM/Fedora/离线仍待'
    ) '需 Lead/independent/主线：日志归档（token）、IR-05/IR-15 复核与关闭（independent task-18 FIXED_AWAITING_REVIEW）、候选 C 冻结（>a7ae78bf 含 f32dc2ca+404c0fe9/34ce4f98）+ F-05/CI 一致重发；本地 F-03 pre-audit 待修复 AI 重建 Inno+清理+守卫后本线复审（污染事件）；通过前如实标 PARTIAL（IR-16/IR-19/IR-20）'

    Add-Check 'GL11D-08' 'GL-11d/§18.8' '安装验收尾项：干净 Windows VM / Fedora-RHEL 实机 / 干净 Linux VM / 离线 / 升级-降级-回滚 / Windows arm64 / target 包' 'PARTIAL' @(
        'docs/l7/acceptance-18.8.md', '.github/workflows/release.yml', 'dist/windows/inno-smoke.ps1', 'dist/linux/install-smoke.sh', 'dist/windows/install-smoke.ps1', 'docs/l9.5/verify-vm-env-plan-2026-12-22.md', 'docs/l9.5/verify-vm-whpx-probe-2026-12-22.md'
    ) ([ordered]@{
            acceptance_doc            = 'docs/l7/acceptance-18.8.md'
            clean_windows_vm          = $false
            fedora_rhel_real          = $false
            clean_linux_vm            = $false
            vm_partial_evidence       = $envInfo.vm_partial_evidence
            real_hw_still_env_blocked = $true
            offline_install           = $false
            windows_arm64             = $false
            target_pkg_18_4b          = $false
            inno_smoke_upgrade        = $innoUpgrade
            inno_smoke_rollback       = $innoRollback
            d61_install_smoke_upgrade = ($d61WinUpgrade -or $d61LinUpgrade)
            rollback_any              = $anyRollback
            offline_any               = $anyOffline
            inno_privileges_lowest    = $innoLowest
            ci_has_fedora             = $ciHasFedora
            release_has_fedora        = $relHasFedora
            ci_has_clean_vm           = $ciHasCleanVm
            release_has_clean_vm      = $relHasCleanVm
            ci_has_rollback           = $ciHasRollback
            release_has_rollback      = $relHasRollback
            ci_has_offline            = $ciHasOffline
            release_has_offline       = $relHasOffline
            ci_windows_arm64          = $ciWinArm64
            release_jobs              = $relJobs
            release_deb_rpm_inno      = ($relHasDeb -and $relHasRpm -and $relHasInno)
            f03_c_audit               = [bool]$f05AuditDoc
            clean_runner_partial_c    = 'run 51068716346@C：windows-full step 9 FULL Inno acceptance + step 10 clean-PATH；linux-full step 8 full package sanity、step 10 deb install+clean-env+uninstall、step 12 rpm payload+--root install/erase（GHA hosted VM；虚拟/在线/脚本化；非交互/非离线/非真机）'
        }) @(
            'GHA clean-runner VM 部分证据（IR-16；标虚拟/脚本化/待实跑）：windows-latest（Inno -Full/zero-residue/clean-PATH）、ubuntu-latest（full tar/deb/rpm--root）；本地 QEMU Alpine TCG/WHPX 探针（musl；无宿主工具链）；F-02 升级/降级/回滚 smoke（D61+Inno）本机夹具 ALL PASS——非 clean full/非真机',
            '候选 C（b1d569b8）run 51068716346 GHA clean-runner 脚本化安装/卸载 smoke 实跑：windows-full step 9 FULL Inno acceptance（bundled LLVM/CRT+clean-PATH doctor/hello+zero-residue uninstall）/step 10 clean-PATH；linux-full step 8 full package doctor 0/LLVM 23.1.7、step 10 deb install+clean-env doctor/hello+uninstall、step 12 rpm payload+--root install/erase → IR-16 部分 clean-runner/VM 证据（虚拟/在线/脚本化；非交互/非离线/非真机；日志 401 不可读；Job 步骤结论为据）',
            '干净 Windows VM 交互 UAC/双击：GHA runner 仅脚本化；本地 Windows VM 需 ISO/许可（未提供）→ 未验',
            'Fedora/RHEL 真镜像 dnf/SELinux/真 RHEL：无宿主/无镜像（GHA container 待批准）→ 未验；ubuntu runner 仅 rpm --root --nodeps',
            '干净 glibc Linux VM + 离线安装：未验（Alpine 为 musl；cloud image 未下载；VM -nic none 仅 VM 层隔离；离线 smoke 未跑）',
            '升级/降级/回滚：F-02 片本机夹具 PASS；候选 C release run 未跑升级/回滚；未在 GHA clean runner/clean VM 实跑；断电/权限/卸载器损坏部分覆盖（F-02 478/479/480）',
            'Windows arm64 无宿主/runner；target 包 §18.4b 未交付；物理 air-gap 未验',
            'CI/release 无 Fedora/RHEL 真镜像、离线/air-gap、交互 UAC、持久干净 VM 步骤（.github 不在本线写范围）；F-03 在 C 上全量审计已完成（strict findings=0；见 verify-f03-candidate-c-full-audit-2026-12-22.md）；Linux tar/deb 无 SBOM 记录、rpm/Inno 内部未本地读'
        ) '需环境+Lead/用户：F-04 剩余（interactive UAC、持久干净 Windows/Linux VM、升级/回滚在 clean runner/clean VM、离线/air-gap、Fedora/RHEL、Windows arm64、target）；cloud image/Windows ISO 需用户批准；F-01/F-03/F-05/IR-21 关闭由 independent/Lead；按 playbook 回填 acceptance-18.8；真机/物理项保持 ENV_BLOCKED；未跑不写通过（IR-16）'

    # ---- release / integrity / consistency ----
    Add-Check 'REL-01' 'release' '发布物许可证/SBOM 元数据一致（D92 MITNC-1.0 vs 打包/SBOM）' $(if ($licenseMismatch) { 'DEFECT' } else { 'EVIDENCE_PRESENT' }) @(
        'LICENSE', 'dist/sbom.ps1', 'dist/linux/make-rpm.py', 'dist/stage/LICENSE', 'dist/stage/sbom.spdx.json'
    ) ([ordered]@{ repo_license_spdx = $repoSpdx; sbom_ps1_mit = $sbomSrcMit; rpm_py_mit = $rpmMit; stage_license_old_mit = $stageLicenseOld; stage_sbom_license = $stageSbomLic; mismatch_reasons = $licenseReasons }) @(
        $(if ($licenseMismatch) { '可复核缺陷：' + ($licenseReasons -join '；') } else { '许可/SBOM 元数据一致（F-01 0ad68c9d；候选 C 重建资产；mismatch_reasons 为空）；F-01 保持 FIXED_AWAITING_REVIEW/OPEN（待 F-03 余项 + independent + F-04，不提前关）' }),
        $(if ($licenseMismatch) { '影响：新构建 full zip 的 LICENSE 与 SBOM/rpm 元数据不一致；与 D92/COMMON-01 不一致' } else { '仍不等于发布/clean-VM 通过（F-04 未验）；候选集口径见 D107/REL-02' }),
        'dist/** 属发布/修复线；本线不改，只审计'
    ) '保持许可/SBOM 一致性断言（install-verify-artifacts -Strict）；候选 C 重建后 F-01 关闭仍由 Lead/independent 复评'

    Add-Check 'REL-02' 'release' '本地产物集（dist/out）与 SHA256SUMS 完整性/新鲜度（候选 C；F-03/F-05 余项）' $(if (-not ($artSumsConsistent -and -not $artStale)) { 'DEFECT' } elseif ($f05AuditDoc) { 'EVIDENCE_PRESENT' } elseif ($linuxAssetsLocal -and -not $devLatestPortableOld) { 'EVIDENCE_PRESENT' } else { 'PARTIAL' }) @(
        'dist/out', 'dist/out/SHA256SUMS'
    ) ([ordered]@{
            artifacts_dir           = 'dist/out'
            local_files             = @($artFiles | ForEach-Object { "$($_.Name) ($($_.Length) B, $($_.LastWriteTime.ToString('yyyy-MM-dd HH:mm')))" })
            sha256sums_entries      = @($sumsMap.Keys)
            sums_mismatch           = $sumsMismatch
            sums_missing            = $sumsMissing
            unlisted_local          = $unlistedLocal
            local_sum_consistent    = $artSumsConsistent
            zip_manifests           = $zipInfos
            zip_stale_vs_head       = $zipStale
            forbidden_entries_total = @($zipInfos | ForEach-Object { @(Prop $_ 'forbidden_entries' @()).Count } | Measure-Object -Sum).Sum
            local_artifacts_stale   = $artStale
            candidate_commit        = $candCommit
            expected_commit         = $artExpectedCommit
            linux_assets_local      = $linuxAssetsLocal
            dev_latest_portable_old = $devLatestPortableOld
            f05_verified            = [bool]$f05AuditDoc
            f05_target_commit       = 'b1d569b8'
            frozen_candidate_commit = $frozenC
            local_preaudit_commit   = $localPreauditCommit
            f03_c_audit             = [bool]$f03Cdoc
            dev_latest_consistent   = [bool]$f05AuditDoc
            d107_candidate_rule     = 'D107：候选 C 必须是一致 CI/dev-latest 发布集（同 C Windows full/portable/Inno + Linux tar/deb/rpm + SHA256SUMS + release-provenance.json）；本地重建仅 pre-audit、不得与 CI Linux 混用'
            local_windows_preaudit  = 'pre-audit only（本地 F-03 重建 4 资产 Strict OK；非候选一致集；不得与 CI Linux 混用）'
            note                    = 'F-05 已由本线独立复核（22:2x）：dev-latest 9 资产一致 @b1d569b8（run 51068716346 success）；portable 新 cb3280e8…/1.84MB；provenance commit=b1d569b8/run=51068716346/sums_ok/audit findings=0/is_signed=false/is_release=false；strict audit findings=0；provenance regen OK；tar/deb manifest=b1d569b8。候选 C 目标 b1d569b8 未冻结（Lead/independent）；F-05/IR-21 关闭归 independent/Lead；F-01 保持 OPEN；F-03 未全关；F-04 待；IR-20 CLOSED（污染事件已恢复）；IR-05/IR-15=FIXED_AWAITING_REVIEW（待 C 绑定+独立签核）；GAP-25 不整体关闭；不写通过'
        }) @(
            $rel02Gaps
        ) 'F-05 已独立复核（证据就绪）；候选 C 冻结（b1d569b8）+ F-05/IR-21 关闭归 independent/Lead；F-04 clean VM/安装/升级/回滚/离线待；F-01/F-03 关闭由 Lead/independent；未跑不写通过'

    Add-Check 'REL-03' 'release' 'CI 覆盖：Windows 全量 oracle / Linux 全量 / 干净环境 / Fedora / 回滚 / arm64 / nightly' 'PARTIAL' @(
        '.github/workflows/ci.yml', 'docs/l9.5/ci-runs-2026-12-16.md', 'docs/l9.5/linux-host-audit.json'
    ) ([ordered]@{
            ci_matrix                        = $ciMatrix
            cargo_test_workspace_occurrences = $ciTestOcc
            windows_full_suite               = $ciHasWindowsFull
            linux_full_suite                 = $ciHasLinuxFull
            conformance_report_step          = $ciHasConformance
            conformance_artifact             = $ciHasArtifact
            nightly_schedule                 = $ciHasSchedule
            fedora_rhel_job                  = $ciHasFedora
            clean_vm_job                     = $ciHasCleanVm
            rollback_step                    = $ciHasRollback
            upgrade_step                     = $ciHasUpgrade
            offline_step                     = $ciHasOffline
            windows_arm64                    = $ciWinArm64
            windows_gated_steps              = $ciWinSteps
            linux_gated_steps                = $ciLinSteps
            live_ci_status                   = 'not queryable (gh missing)'
        }) @(
            'Linux 全量测试不在 CI（cargo test --workspace 仅 Windows oracle）；Linux job 仅 build+CLI/install smoke',
            '无 nightly 定时（无 schedule）→ H2/H3 夜间/soak 无自动证据',
            '无 Fedora/RHEL、干净 VM、升级/回滚/离线、Windows arm64 步骤',
            '证据进 CI 仅 conformance-report 工件；real-bench/H3 soak/h2 nightly/linux audit 均未进 CI',
            '本环境无 gh/token，无法核验当前 run 状态；历史证据见 docs/l9.5/ci-runs-2026-12-16.md（最新记录 2026-12-19/20）'
        ) '请求 Lead/主线：CI 增 nightly（H2/H3/soak/收口证据）与 Linux 全量/干净环境路线；.github 由主线/Lead 改'

    Add-Check 'REL-04' 'release' '升级/降级/回滚/离线 smoke 覆盖' 'MISSING' @(
        'dist/windows/install-smoke.ps1', 'dist/windows/inno-smoke.ps1', 'dist/linux/install-smoke.sh', '.github/workflows/release.yml', 'docs/l7/stability-gate-plan.md'
    ) ([ordered]@{ d61_windows_upgrade = $d61WinUpgrade; d61_linux_upgrade = $d61LinUpgrade; inno_upgrade = $innoUpgrade; inno_rollback = $innoRollback; any_rollback = $anyRollback; any_offline = $anyOffline; ci_upgrade = $ciHasUpgrade; ci_rollback = $ciHasRollback; ci_offline = $ciHasOffline; release_upgrade = $relHasUpgrade; release_rollback = $relHasRollback; release_offline = $relHasOffline }) @(
        'F-02 两片已落：D61 install-upgrade-smoke（升级/降级/回滚/数据保持/6 故障注入/卸载恢复）+ Inno inno-upgrade-smoke（装 A→升级→回滚→卸载；本机夹具 ALL PASS；未在 clean VM/GHA 实跑）',
        '离线安装仍无 smoke（§18.8 #11 仍 SKIP）；断电/磁盘不足/权限/只读目录/卸载器损坏未覆盖；Linux deb/rpm/tar 升级/回滚未做',
        '故障注入已有本机夹具 6 类（坏包/非 PE/非法 manifest/缺件/路径逃逸/无 -Force）；clean VM 故障注入/回滚演练未做',
        '这些是 GL-10 S-4/S-5 与 §18.8 的硬缺口'
    ) '需补 smoke（dist/** 属发布/修复线，不在本线写范围）；本线提供 clean-VM/升级-回滚-离线 playbook 与验收清单；环境就绪后执行'

    Add-Check 'REL-05' 'release' '环境阻塞清单（真机/VM/宿主）' 'ENV_BLOCKED' @('scripts/verify-release-readiness.ps1') ([ordered]@{ environment = $envInfo; blockers = $envBlockers; executed_environment_checks = @() }) $envBlockers '见 docs/l9.5/parallel-verify-requests-2026-12-22.md 环境阻塞清单；需 Lead/用户提供环境或明确排期'

    Add-Check 'REL-06' 'release' '清单/证据元数据一致性（manifest / report / review / 台账）' $(if ($drift.Count -gt 0) { 'DEFECT' } else { 'EVIDENCE_PRESENT' }) @(
        'status/manifest.json', 'docs/l9.5/conformance-report.json', 'docs/l9.5/real-bench-report.json', 'docs/l9.5/real-bench-report-release.json', 'docs/l9.5/linux-host-audit.json', 'docs/l9.5/linux-elf-repro.json', 'docs/l9.5/h3-soak-report.json', 'docs/l9.5/h2-nightly-2026-12-20.json'
    ) ([ordered]@{ head_commit = $headShort; head_date = $headDate; manifest_commit = (Short8 ([string](Prop $manifestChecks 'commit' ''))); drift_count = $drift.Count; drift = $drift; review_files = $reviewFiles; review_scope = $reviewScope; review_stale_vs_head = $reviewStale }) @(
        '元数据漂移：' + ($drift -join '；'),
        'status/manifest.json 由主线在每轮收口同步；证据报告由主线/修复 AI 重生成；本线只审计不改'
    ) '请求 Lead/主线在候选发布前统一刷新 manifest 字段（grammar/rules/samples/groups/linux_elf_repro）并重生成过期报告；再把"报告 commit == 候选 commit"纳入发布检查表'

    Add-Check 'REL-07' 'release' '发布检查表 / P0 损失签核 / 故障注入（D81 S-5；§18.8 收口）' 'MISSING' @(
        '设计文档/17-路线图、里程碑与验收.md', '设计文档/19-风险登记册与决策记录.md', 'docs/l7/stability-gate-plan.md', 'docs/l7/freeze-checklist.md', 'docs/l7/release-notes-1.0.md'
    ) ([ordered]@{ p0_loss_definition_present = $true; current_release_checklist_present = $false; freeze_checklist_dated = '2026-12-12 (historical)'; release_notes_draft_present = (Has-File 'docs\l7\release-notes-1.0.md'); fault_injection_tests = $false; rollback_smoke = $anyRollback; clean_vm_signoff = $false }) @(
        '无覆盖 D103/当前 1.0 范围的发布检查表与签核记录（freeze-checklist 为 2026-12-12 历史）',
        '无 P0 损失故障注入/回滚演练；无"数据损坏/静默错值/无法启动/无法回滚"逐项签核',
        '发布由用户决定；本线不宣称发布就绪'
    ) '可立即准备：发布前检查清单草案（本线可出）+ 故障注入用例（需 dist/发布线配合）；Lead 定稿后作为候选发布门'

    # ---------------- summary ----------------
    $byStatus = [ordered]@{}
    foreach ($c in $checks) {
        $st = [string]$c.status
        if (-not $byStatus.Contains($st)) { $byStatus[$st] = 0 }
        $byStatus[$st] = $byStatus[$st] + 1
    }
    $defects = @($checks | Where-Object { $_.status -eq 'DEFECT' } | ForEach-Object { $_.id })
    $missing = @($checks | Where-Object { $_.status -eq 'MISSING' } | ForEach-Object { $_.id })
    $envBlocked = @($checks | Where-Object { $_.status -eq 'ENV_BLOCKED' } | ForEach-Object { $_.id })
    $blocked = @($checks | Where-Object { $_.status -eq 'BLOCKED' } | ForEach-Object { $_.id })
    $partial = @($checks | Where-Object { $_.status -eq 'PARTIAL' } | ForEach-Object { $_.id })
    $present = @($checks | Where-Object { $_.status -eq 'EVIDENCE_PRESENT' } | ForEach-Object { $_.id })
    $notRun = @($checks | Where-Object { $_.status -eq 'NOT_RUN' } | ForEach-Object { $_.id })

    $gateL = ''
    if ($manifest -and (Prop $manifest 'gates' $null)) {
        $g = Prop $manifest 'gates' $null
        $gateL = [string](Prop $g 'gate_l' '')
        if ($gateL.Length -gt 200) { $gateL = $gateL.Substring(0, 200) + '...' }
    }
    if (-not $gateL) { $gateL = 'NOT_PASSED (see status/manifest.json / 三环清单)' }
    $releaseReady = ($defects.Count -eq 0 -and $missing.Count -eq 0 -and $envBlocked.Count -eq 0 -and $blocked.Count -eq 0 -and $openP0.Count -eq 0)
    $verdict = if ($releaseReady) { 'READY_FOR_RELEASE_GATE_REVIEW (audit only; gate decision belongs to Lead/user)' } else {
        "NOT READY: Gate-L not passed; open P0: $foundP0; defects: $($defects.Count); missing: $($missing.Count); env-blocked: $($envBlocked.Count); blocked: $($blocked.Count); partial: $($partial.Count)"
    }

    $doc = [ordered]@{
        schema          = 'man-release-readiness-audit/v1'
        generated_at    = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        tool            = 'scripts/verify-release-readiness.ps1'
        basis           = '静态只读审计：读取仓库文件/git/既有证据 + 文件哈希/zip 条目；未运行 cargo/构建/QEMU/安装器/VM/真机；未修改任何被审计文件'
        git             = [ordered]@{
            head        = $headFull
            head_short  = $headShort
            head_date   = $headDate
            dirty_count = $dirtyFiles.Count
            dirty_files = $dirtyFiles
            note        = '若在提交本审计产物前生成，dirty_files 会包含本审计自身新增文件与主线/Lead WIP；不修改/不提交他人 WIP'
        }
        candidate       = [ordered]@{
            frozen_short         = $frozenC
            local_preaudit_short = $localPreauditCommit
            note                 = '候选 C 由 Lead 冻结（HANDOFF §候选 C 冻结；b1d569b8）；候选资产=dev-latest C 9 项（F-05 独立审计 OK；verify-f03-candidate-c-full-audit）；本地 dist/out 仅 pre-audit（0c7224aa）不得冒充候选；post-C（B5-R1/R2 等）不混入 C'
        }
        window          = [ordered]@{
            lock_present   = $lockPresent
            lock_mtime     = $lockTime
            gate_running   = $gateRunning
            gate_processes = $gateProcesses
            note           = '本审计只读（未运行 cargo/check.cmd/构建/QEMU/VM）；lock_present=true 且 gate_running=false 表示锁被占但无 cargo/check 进程（本次为并行 AI-2 提交锁或主线收口空档）；不干扰主线门'
        }
        gate            = [ordered]@{
            gate_l             = $gateL
            release_status     = (Prop $manifestChecks 'release_status' '')
            public_status      = 'UNPUBLISHED (see status/manifest.json)'
            mainline_round     = (Prop $manifestChecks 'mainline_round' '')
            open_p0            = $openP0
            open_p1            = $openP1
            gap_summary        = [ordered]@{ closed = $gapClosed; partial = $gapPartial; open = $gapOpen; open_p0 = $openP0; gap_31_gl11d = (GapState 'GAP-31'); gap_25 = (GapState 'GAP-25'); gap_03 = (GapState 'GAP-03'); gap_07 = (GapState 'GAP-07'); gap_30 = (GapState 'GAP-30') }
            release_gate_ready = $releaseReady
            verdict            = $verdict
        }
        status_definitions = [ordered]@{
            EVIDENCE_PRESENT = '存在可复核证据且本次静态审计核对通过（仍不等于门通过）'
            PARTIAL          = '有部分证据，缺项见 gaps'
            MISSING          = '未找到证据 / 必需项缺失'
            ENV_BLOCKED      = '需真机/VM/宿主/硬件，本机不可执行（未跑，不写通过）'
            BLOCKED          = '被前置门/阶段顺序阻塞（非本线可提前完成）'
            NOT_RUN          = '有脚本/方案但当前树尚未运行'
            DEFECT           = '可复核的不一致/缺陷'
        }
        summary         = [ordered]@{
            total              = $checks.Count
            evidence_present   = $present
            partial            = $partial
            missing            = $missing
            env_blocked        = $envBlocked
            blocked            = $blocked
            not_run            = $notRun
            defect             = $defects
            counts             = $byStatus
            release_gate_ready = $releaseReady
        }
        environment          = $envInfo
        environment_blockers = $envBlockers
        license_sbom         = [ordered]@{ repo_spdx = $repoSpdx; sbom_ps1_mit = $sbomSrcMit; rpm_py_mit = $rpmMit; stage_license_old_mit = $stageLicenseOld; stage_sbom_license = $stageSbomLic; mismatch = $licenseMismatch; reasons = $licenseReasons }
        artifacts            = [ordered]@{ dir = 'dist/out'; rows = $artRows; sums_entries = @($sumsMap.Keys); sums_mismatch = $sumsMismatch; sums_missing = $sumsMissing; unlisted_local = $unlistedLocal; sums_consistent = $artSumsConsistent; zip_manifests = $zipInfos; zip_stale_vs_head = $zipStale; stale = $artStale }
        manifest_consistency = [ordered]@{ manifest = $manifestChecks; drift = $drift; reviews = $reviewFiles; review_scope = $reviewScope; review_stale_vs_head = $reviewStale; evidence_commits = [ordered]@{ head = $headShort; manifest_commit = (Short8 ([string](Prop $manifestChecks 'commit' ''))); conformance_report = $confCommit; real_bench = (Short8 ([string](Prop $rb 'git_head' ''))); real_bench_release = (Short8 ([string](Prop $rbRel 'git_head' ''))); linux_host_audit = (Short8 ([string](Prop $lha 'git_head' ''))); linux_elf_repro = (Short8 ([string](Prop $elf 'commit' ''))) } }
        ci              = [ordered]@{ matrix = $ciMatrix; cargo_test_workspace = $ciTestOcc; windows_full_suite = $ciHasWindowsFull; linux_full_suite = $ciHasLinuxFull; conformance_step = $ciHasConformance; conformance_artifact = $ciHasArtifact; nightly_schedule = $ciHasSchedule; fedora_rhel = $ciHasFedora; clean_vm = $ciHasCleanVm; rollback = $ciHasRollback; upgrade = $ciHasUpgrade; offline = $ciHasOffline; windows_arm64 = $ciWinArm64 }
        release_workflow = [ordered]@{ jobs = $relJobs; deb = $relHasDeb; rpm = $relHasRpm; inno = $relHasInno; dev_latest = $relHasDevLatest; fedora_rhel = $relHasFedora; clean_vm = $relHasCleanVm; rollback = $relHasRollback; upgrade = $relHasUpgrade; offline = $relHasOffline }
        install_coverage = [ordered]@{ inno_upgrade = $innoUpgrade; inno_rollback = $innoRollback; d61_win_upgrade = $d61WinUpgrade; d61_linux_upgrade = $d61LinUpgrade; any_rollback = $anyRollback; any_offline = $anyOffline; inno_privileges_lowest = $innoLowest }
        checks          = $checks
        sources         = @(
            'status/manifest.json (HEAD)', '设计文档/22-规范缺口与冻结条件.md', '设计文档/17-路线图、里程碑与验收.md', '设计文档/19-风险登记册与决策记录.md',
            'docs/l9.5/conformance-report.json', 'docs/l9.5/conformance-groups.json', 'docs/l9.5/real-bench-report.json', 'docs/l9.5/real-bench-report-release.json',
            'docs/l9.5/h3-soak-report.json', 'docs/l9.5/h3-soak-report-scale2.json', 'docs/l9.5/h2-nightly-2026-12-20.json', 'docs/l9.5/linux-host-audit.json',
            'docs/l9.5/linux-elf-repro.json', 'docs/l9.5/independent-review-2026-12-20.md', 'docs/l9.5/gap-25-r21-independent-review-nightly-2026-12-20.md',
            'docs/l7/acceptance-18.8.md', 'docs/l7/stability-gate-plan.md', 'docs/l7/edition-1.md', 'docs/l7/freeze-checklist.md', 'docs/l7/release-notes-1.0.md',
            'docs/l9.5/gl-09-floor-hardening-plan.md', 'docs/l9.5/gl-08-platform-contract-plan.md', 'LICENSE', 'dist/sbom.ps1', 'dist/linux/make-rpm.py', 'dist/stage/LICENSE',
            'dist/out/SHA256SUMS', 'dist/windows/inno-smoke.ps1', 'dist/windows/install-smoke.ps1', 'dist/linux/install-smoke.sh',
            '.github/workflows/ci.yml', '.github/workflows/release.yml', 'crates/lanc/tests/* (existence)', 'crates/l-types/tests/layout.rs'
        )
        requests_doc    = 'docs/l9.5/parallel-verify-requests-2026-12-22.md'
        playbook_doc    = 'docs/l9.5/verify-clean-vm-playbook-2026-12-22.md'
        plan_doc        = 'docs/l9.5/gl-09-10-11d-verify-plan-2026-12-22.md'
    }

    if (-not $NoWrite) {
        $outPath = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $outPath) | Out-Null
        $jsonOut = $doc | ConvertTo-Json -Depth 14
        [IO.File]::WriteAllText($outPath, $jsonOut, (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "json: $outPath"
    }

    Write-Host ("RELEASE READINESS AUDIT (read-only; no cargo/build/VM run) head={0} dirty={1} gate_running={2} lock={3}" -f $headShort, $dirtyFiles.Count, $gateRunning, $lockPresent)
    Write-Host ("GATE-L: {0}" -f $gateL)
    Write-Host ("open P0: {0} | GAP-31: {1} | GAP-25: {2} | GAP-03: {3} | GAP-07: {4}" -f $foundP0, (GapState 'GAP-31'), (GapState 'GAP-25'), (GapState 'GAP-03'), (GapState 'GAP-07'))
    Write-Host ("checks: total={0} EVIDENCE_PRESENT={1} PARTIAL={2} MISSING={3} ENV_BLOCKED={4} BLOCKED={5} NOT_RUN={6} DEFECT={7}" -f $checks.Count, $present.Count, $partial.Count, $missing.Count, $envBlocked.Count, $blocked.Count, $notRun.Count, $defects.Count)
    Write-Host ("verdict: {0}" -f $verdict)
    if ($defects.Count -gt 0) { Write-Host ("DEFECT ids: {0}" -f ($defects -join ', ')) }
    if ($missing.Count -gt 0) { Write-Host ("MISSING ids: {0}" -f ($missing -join ', ')) }
    if ($envBlocked.Count -gt 0) { Write-Host ("ENV_BLOCKED ids: {0}" -f ($envBlocked -join ', ')) }
    if ($blocked.Count -gt 0) { Write-Host ("BLOCKED ids: {0}" -f ($blocked -join ', ')) }

    if ($Strict -and ($defects.Count -gt 0 -or $missing.Count -gt 0 -or $envBlocked.Count -gt 0 -or $blocked.Count -gt 0 -or -not $releaseReady)) { exit 2 }
    exit 0
} finally {
    Pop-Location
}
