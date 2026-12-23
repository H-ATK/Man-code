# verify-clean-sdk-link-smoke.ps1 - clean-SDK link smoke & full-zip SDK lib inventory assertion (verify-release)
#
# 背景（IR-26/IR-27；F-04 Windows clean Win11；2026-12-23）：
#   C/C+1 full/Inno 缺 uuid.lib：dist/package.ps1 对 SDK ucrt+um 统一套用 `-notmatch 'd\.lib$'`（PowerShell 大小写不敏感），
#   误排 28 个以 d.lib 结尾的合法 SDK 导入库（Uuid.Lib/dxguid.lib/mfuuid.lib/...）；C+1 full zip um 426（SDK 454−28）、uuid=0。
#   CI `Smoke (Windows)` 用 workspace lanc+系统 clang（不是 full zip）；release windows-full 的 "clean PATH" 仍在带 VS/SDK 的
#   windows-latest runner 上（未屏蔽 VS/SDK 自动发现）→ 均被掩盖；clean Win11（无 VS/SDK）才暴露。
#
# 用途（C+2/后续候选复审；本脚本只读输入 zip，不改仓库/资产；不要求管理员/UAC）：
#   1) 断言 full zip 的 SDK lib 清单：必需库（含 uuid.lib/dxguid.lib/mfuuid.lib 等）+ um 计数下限（默认 454 = SDK 10.0.26100.0 实测；
#      修复后应 454；C/C+1 当前 426 → 失败并列出缺失）。
#   2) 可选（-RunHello）：解包到临时目录，在 **clean-SDK 环境**（清 LIB/INCLUDE/LIBPATH/VC*/WindowsSdk*/UniversalCRTSdk*；
#      PATH 仅 System32/Windows；MAN_LLVM/MAN_HOME 移除）跑 --version/doctor/new/--check/build/run hello。
#      注意：在装有 VS/SDK 的机器上，bundled clang 仍可能经注册表/vswhere 自动发现系统 SDK → 只能证明 inventory；
#      **真正 clean 链接证明必须在无 VS/SDK 的 clean Windows VM/runner 上跑本脚本（-RequireCleanSdk 会在发现 VS/SDK 时报 warning）。**
#   3) -InventoryOnly：仅断言清单（可在任意宿主/CI 快速跑；用于拦截此类过滤器误排）。
#
# 用法：
#   # 仅清单（任意宿主；CI/打包后可加；C+2 应通过，C/C+1 应失败）：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-clean-sdk-link-smoke.ps1 `
#     -FullZip Man大文件\candidate-c1-6881e9a3\man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip -InventoryOnly
#   # clean VM 内 full 验收（解包+清 SDK env+hello；C+2）：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-clean-sdk-link-smoke.ps1 `
#     -FullZip C:\c2\man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip -ExpectCommit <C2 commit> -RunHello -RequireCleanSdk
#
# 退出码：0 = 通过；1 = 清单/链接/hello 断言失败；2 = 参数/环境错误。
param(
    [Parameter(Mandatory = $true)][string]$FullZip,
    [string]$ExpectCommit = '',
    [string]$WorkDir = '',
    [string]$Json = '',
    [switch]$RunHello,
    [switch]$InventoryOnly,
    [switch]$RequireCleanSdk,
    [switch]$RequireAll28,
    [int]$MinUmLibs = 454,
    [string[]]$RequiredLibs = @(
        'uuid.lib', 'dxguid.lib', 'mfuuid.lib', 'ADSIid.Lib', 'amstrmid.lib', 'dsound.lib', 'hid.lib', 'taskschd.lib',
        'kernel32.lib', 'user32.lib', 'advapi32.lib', 'gdi32.lib', 'shell32.lib', 'ole32.lib', 'ws2_32.lib', 'bcrypt.lib',
        'libcmt.lib', 'libvcruntime.lib', 'oldnames.lib', 'libucrt.lib', 'ucrt.lib', 'clang_rt.builtins-x86_64.lib'
    )
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch { }
function Fail([string]$m) { Write-Host ("FAIL: " + $m); if ($script:jsonOut) { $script:jsonOut['failures'] += $m }; }
try {
    if (-not (Test-Path -LiteralPath $FullZip)) { Write-Host "ERROR: FullZip not found: $FullZip"; exit 2 }
    $zipPath = (Resolve-Path -LiteralPath $FullZip).Path
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::OpenRead($zipPath)
    try {
        # 归一化 zip 条目分隔符：.NET Framework 读取某些 zip 时 FullName 可能返回 '\'（即使原始条目为 '/'）；
        # 统一成 '/' 后再做 um/ucrt/msvc/clang/required 匹配（C+1 发布 zip 与 repair-482 本地重建 zip 均覆盖）。
        $names = @($zip.Entries | ForEach-Object { ($_.FullName -replace '\\', '/') })
        $manifestEntry = $zip.Entries | Where-Object { $_.FullName -eq 'manifest.json' } | Select-Object -First 1
        $manifest = $null
        if ($manifestEntry) {
            $sr = New-Object System.IO.StreamReader($manifestEntry.Open())
            try { $manifest = $sr.ReadToEnd() | ConvertFrom-Json } finally { $sr.Dispose() }
        }
    } finally { $zip.Dispose() }
    $libs = @($names | Where-Object { $_ -match '(?i)\.lib$' -and $_ -notmatch '/$' })
    $um = @($libs | Where-Object { $_ -match '(?i)^lib/man/msvc/lib/x64/um/' })
    $ucrt = @($libs | Where-Object { $_ -match '(?i)^lib/man/msvc/lib/x64/ucrt/' })
    $msvc = @($libs | Where-Object { $_ -match '(?i)^lib/man/msvc/lib/x64/msvc/' })
    $clang = @($libs | Where-Object { $_ -match '(?i)^lib/man/msvc/lib/x64/clang/' })
    $uuids = @($libs | Where-Object { $_ -match '(?i)uuid' } | ForEach-Object { Split-Path -Leaf $_ })
    $leaf = @($libs | ForEach-Object { Split-Path -Leaf $_ })
    $missing = @($RequiredLibs | Where-Object { $leaf -notcontains $_ })
    # 28 个 d.lib 结尾合法 SDK release lib（IR-26；SDK 10.0.26100.0 um\x64 实测）；-RequireAll28 时逐项断言
    $all28 = @('ADSIid.Lib', 'amstrmid.lib', 'd3dcsxd.lib', 'dmprocessxmlfiltered.lib', 'dsound.lib', 'dxguid.lib', 'fileextd.lib', 'FrameDyd.Lib', 'gpmuuid.lib', 'hid.lib', 'mbnapi_uuid.lib', 'mfuuid.lib', 'muiload.lib', 'PhotoAcquireUID.lib', 'Svcguid.Lib', 't2embed.lib', 'taskschd.lib', 'TranscodeImageUID.lib', 'Uuid.Lib', 'vds_uuid.lib', 'vss_uuid.lib', 'wbemuuid.lib', 'wcmguid.lib', 'WiaGuid.Lib', 'winscard.lib', 'wmcodecdspuuid.lib', 'wsbapp_uuid.Lib', 'wuguid.lib')
    $missing28 = @()
    if ($RequireAll28) { $missing28 = @($all28 | Where-Object { $leaf -notcontains $_ }) }
    $script:jsonOut = [ordered]@{
        schema = 'man-clean-sdk-link-smoke/v1'; generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK'); tool = 'scripts/verify-clean-sdk-link-smoke.ps1'
        full_zip = $zipPath; full_zip_bytes = (Get-Item -LiteralPath $zipPath).Length; mode = if ($InventoryOnly -or -not $RunHello) { 'inventory' } else { 'inventory+hello' }
        manifest = if ($manifest) { [ordered]@{ kind = $manifest.kind; commit = $manifest.commit; llvm = $manifest.llvm; crt = $manifest.crt; files = @($manifest.files).Count } } else { $null }
        inventory = [ordered]@{ entries = $names.Count; libs = $libs.Count; um = $um.Count; ucrt = $ucrt.Count; msvc = $msvc.Count; clang = $clang.Count; uuid_lib_leafs = $uuids; min_um_libs = $MinUmLibs; um_ok = ($um.Count -ge $MinUmLibs); required_missing = $missing; required_ok = ($missing.Count -eq 0); all28_required = [bool]$RequireAll28; all28_missing = $missing28; all28_ok = ($missing28.Count -eq 0) }
        failures = @()
    }
    Write-Host ("CLEAN-SDK LINK SMOKE: zip={0} entries={1} libs={2} um={3} (min {4}) ucrt={5} msvc={6} clang={7} uuid={8}" -f (Split-Path -Leaf $zipPath), $names.Count, $libs.Count, $um.Count, $MinUmLibs, $ucrt.Count, $msvc.Count, $clang.Count, $uuids.Count)
    if ($manifest) { Write-Host ("manifest: kind={0} commit={1} llvm={2} crt={3}" -f $manifest.kind, $manifest.commit, $manifest.llvm, $manifest.crt) }
    if (-not ($um.Count -ge $MinUmLibs)) { Fail ("um libs {0} < expected min {1} (C/C+1 bug: 28 d.lib-ending SDK libs excluded; SDK 10.0.26100.0 has 454)" -f $um.Count, $MinUmLibs) }
    if ($missing.Count -gt 0) { Fail ("required libs missing: " + ($missing -join ', ')) }
    if ($missing28.Count -gt 0) { Fail ("28 required d.lib-ending SDK libs missing: " + ($missing28 -join ', ')) }
    if ($ExpectCommit -and $manifest -and ([string]$manifest.commit -ne $ExpectCommit)) { Fail ("manifest.commit={0} != ExpectCommit {1}" -f $manifest.commit, $ExpectCommit) }
    if ($InventoryOnly -or -not $RunHello) {
        Write-Host ("mode=inventory; failures={0}" -f @($script:jsonOut['failures']).Count)
    } else {
        # ---- clean-SDK hello link/run ----
        $vsHints = @()
        foreach ($k in @('VCINSTALLDIR', 'VCToolsInstallDir', 'WindowsSdkDir', 'WindowsSdkVerBinPath', 'UniversalCRTSdkDir', 'LIB', 'INCLUDE', 'LIBPATH')) { if (Test-Path "Env:$k") { $vsHints += $k } }
        $vsInstalled = [bool]((Test-Path (Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe')) -or (Test-Path (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Lib')))
        $script:jsonOut['clean_env'] = [ordered]@{ host_vs_or_sdk_detected = $vsInstalled; cleared_env = @('LIB', 'INCLUDE', 'LIBPATH', 'VCINSTALLDIR', 'VCToolsInstallDir', 'WindowsSdkDir', 'WindowsSdkVerBinPath', 'UniversalCRTSdkDir', 'MAN_LLVM', 'MAN_HOME'); neutralized_to = 'C:\__no_sdk__'; note = 'SDK env vars 置为不存在目录（抑制 clang 经 env 发现 VS/SDK；与 repair-482 clean-sdk smoke 同法）→ 仅用包内 bundled libs；clean Win11 真机/无 VS-SDK 才是最终 clean 证明；本机验证为 env 代理' }
        if ($RequireCleanSdk -and $vsInstalled) { Write-Host 'WARNING: host has VS/Windows SDK installed; env neutralization is an env-proxy (not a no-VS/SDK VM); use clean Win11 for final proof' }
        if (-not $WorkDir) { $WorkDir = Join-Path $env:TEMP ("man-clean-sdk-" + (Get-Date -Format 'HHmmss')) }
        if (Test-Path -LiteralPath $WorkDir) { Remove-Item -LiteralPath $WorkDir -Recurse -Force }
        New-Item -ItemType Directory -Path $WorkDir | Out-Null
        Expand-Archive -LiteralPath $zipPath -DestinationPath $WorkDir -Force
        $oldPath = $env:PATH; $oldVals = @{}
        $noSdk = 'C:\__no_sdk__'
        foreach ($k in @('LIB', 'INCLUDE', 'LIBPATH', 'VCINSTALLDIR', 'VCToolsInstallDir', 'WindowsSdkDir', 'WindowsSdkVerBinPath', 'UniversalCRTSdkDir')) { $oldVals[$k] = [Environment]::GetEnvironmentVariable($k, 'Process'); [Environment]::SetEnvironmentVariable($k, $noSdk, 'Process') }
        foreach ($k in @('MAN_LLVM', 'MAN_HOME')) { $oldVals[$k] = [Environment]::GetEnvironmentVariable($k, 'Process'); [Environment]::SetEnvironmentVariable($k, $null, 'Process') }
        $env:PATH = 'C:\Windows\System32;C:\Windows'
        $lanc = Join-Path $WorkDir 'bin\lanc.exe'
        $results = [ordered]@{}
        try {
            if (-not (Test-Path -LiteralPath $lanc)) { throw "lanc.exe not found in zip: $lanc" }
            $ver = (& $lanc --version 2>&1 | Out-String); $results['version'] = $ver.Trim()
            Write-Host $ver
            if ($ver -notmatch 'LLVM 23\.1\.7') { Fail "version lacks LLVM 23.1.7" }
            if ($ExpectCommit -and ($ver -notmatch [regex]::Escape($ExpectCommit))) { Fail "version lacks commit $ExpectCommit" }
            $doc = (& $lanc doctor 2>&1 | Out-String); $results['doctor'] = $doc.Trim(); $drc = $LASTEXITCODE
            Write-Host $doc
            if ($drc -ne 0) { Fail "doctor exit $drc" }
            if ($doc -notmatch '0 errors, 0 warnings') { Fail "doctor not 0/0" }
            $proj = Join-Path $WorkDir 'hello'
            if (Test-Path -LiteralPath $proj) { Remove-Item -LiteralPath $proj -Recurse -Force }
            New-Item -ItemType Directory -Path $proj | Out-Null
            Push-Location $proj
            try {
                & $lanc new hello 2>&1 | Out-String | Write-Host; if ($LASTEXITCODE -ne 0) { Fail "lanc new hello exit $LASTEXITCODE" }
                Set-Location (Join-Path $proj 'hello')
                & $lanc --check src/main.man 2>&1 | Out-String | Write-Host; if ($LASTEXITCODE -ne 0) { Fail "lanc --check exit $LASTEXITCODE" }
                $buildOut = (& $lanc build 2>&1 | Out-String); $results['build'] = $buildOut.Trim(); Write-Host $buildOut
                if ($LASTEXITCODE -ne 0) { Fail "lanc build exit $LASTEXITCODE (missing bundled SDK libs?)" }
                $exe = Join-Path (Get-Location) 'target\hello.exe'
                if (-not (Test-Path -LiteralPath $exe)) { Fail "hello.exe missing at $exe" } else {
                    $runOut = (& $exe 2>&1 | Out-String); $results['run'] = $runOut.Trim(); Write-Host $runOut
                    if ($LASTEXITCODE -ne 0) { Fail "hello.exe exit $LASTEXITCODE" }
                }
            } finally { Pop-Location }
        } catch { Fail ("exception: " + $_.Exception.Message) } finally {
            $env:PATH = $oldPath
            foreach ($k in $oldVals.Keys) { [Environment]::SetEnvironmentVariable($k, $oldVals[$k], 'Process') }
        }
        $script:jsonOut['hello'] = $results
    }
    $fails = @($script:jsonOut['failures'])
    $script:jsonOut['verdict'] = if ($fails.Count -eq 0) { 'PASS' } else { 'FAIL' }
    Write-Host ("VERDICT: {0} (failures={1})" -f $script:jsonOut['verdict'], $fails.Count)
    if ($Json) { [IO.File]::WriteAllText($Json, ($script:jsonOut | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding($false))); Write-Host "json: $Json" }
    if ($fails.Count -gt 0) { exit 1 } else { exit 0 }
} catch {
    Write-Host ("ERROR: " + $_.Exception.Message)
    exit 2
}
