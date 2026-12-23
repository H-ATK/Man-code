# clean-SDK link smoke (IR-27 / F-04 / repair 482, 2026-12-23)
#
# Purpose: reproduce the F-04 clean-Win11 link conditions on a normal dev machine (where a system
# Visual Studio / Windows SDK is installed and would otherwise mask a missing bundled lib), and
# assert that a FULL package can link `lanc build hello` using ONLY its own bundled MSVC/UCRT/SDK
# libs. This is the regression test for the `uuid.lib` defect: `dist/package.ps1` used to filter
# SDK libs with a case-insensitive `-notmatch 'd\.lib$'`, which dropped Uuid.Lib (and 27 other
# legitimate SDK release libs); clean Win11 then failed with
#   lld-link: error: could not open 'uuid.lib': no such file or directory
#
# How the clean-SDK environment is simulated:
#   * PATH is reduced to C:\Windows\System32;C:\Windows plus the package's own bin\
#   * MAN_HOME / MAN_LLVM / MAN_COMMIT / LIB / LIBPATH / INCLUDE are cleared
#   * VCToolsInstallDir, VCINSTALLDIR, VSINSTALLDIR, WindowsSdkDir, WindowsSdkVersion,
#     UniversalCRTSdkDir, UCRTVersion, VCToolsVersion are pointed at a non-existent dir
#     (clang/lld-link on Windows consult these for the system SDK)
#   The bundled libs under <pkg>\lib\man\msvc\lib\x64\{msvc,ucrt,um,clang} are the only ones left.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\clean-sdk-link-smoke.ps1
#       [-FullZip <path>] [-Installer <path>] [-WithInstaller] [-ExpectCommit <short|full>]
#       [-MinUmLibs 440] [-RequireAll28] [-KeepTemp] [-Json <path>]
#
#   Default FullZip: newest dist\out\*-full.zip. With -WithInstaller, also installs the Inno
#   installer (default: newest dist\out\ManLang-Setup-*.exe), re-runs the clean-SDK link test on
#   the installed tree, uninstalls, and asserts zero residue. PATH writes are isolated through
#   MAN_INNO_ENV_KEY so the real user PATH is never touched.
#
# Exit code 0 = ALL PASS, 1 = failures. The old C+1 package (missing Uuid.Lib) FAILS this smoke
# with `could not open 'uuid.lib'`; the fixed package PASSES.
param(
    [string]$FullZip = '',
    [string]$Installer = '',
    [switch]$WithInstaller,
    [string]$ExpectCommit = '',
    [int]$MinUmLibs = 440,
    [switch]$RequireAll28,
    [switch]$KeepTemp,
    [string]$Json = ''
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$repoDist = Join-Path $repoRoot 'dist'
$fail = 0
$results = New-Object System.Collections.Generic.List[object]
function Ok([string]$m) { Write-Host ("PASS: " + $m); $script:results.Add([ordered]@{ ok = $true; msg = $m }) | Out-Null }
function Bad([string]$m) { Write-Host ("FAIL: " + $m); $script:fail++; $script:results.Add([ordered]@{ ok = $false; msg = $m }) | Out-Null }
function Invoke-Exe([string]$Path, [string]$Arguments, [string]$OutFile) {
    $sp = @{ FilePath = $Path; Wait = $true; PassThru = $true; NoNewWindow = $true }
    if ($Arguments) { $sp.ArgumentList = $Arguments }
    if ($OutFile) { $sp.RedirectStandardOutput = $OutFile; $sp.RedirectStandardError = ($OutFile + '.err') }
    $p = Start-Process @sp
    if ($OutFile -and (Test-Path ($OutFile + '.err'))) { Add-Content -LiteralPath $OutFile -Value (Get-Content -LiteralPath ($OutFile + '.err') -Raw -ErrorAction SilentlyContinue) -ErrorAction SilentlyContinue }
    return $p.ExitCode
}
function Read-Log([string]$p) { if (Test-Path -LiteralPath $p) { return (Get-Content -LiteralPath $p -Raw -ErrorAction SilentlyContinue) } else { return '' } }

if (-not $FullZip) {
    $cand = @(Get-ChildItem (Join-Path $repoDist 'out') -Filter '*-full.zip' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1)
    if ($cand.Count -gt 0) { $FullZip = $cand[0].FullName }
}
if (-not $FullZip -or -not (Test-Path -LiteralPath $FullZip)) { Write-Host "FAIL: no full package zip (pass -FullZip; default dist\\out\\*-full.zip)"; exit 1 }
if ($WithInstaller -and -not $Installer) {
    $candI = @(Get-ChildItem (Split-Path -Parent $FullZip) -Filter 'ManLang-Setup-*.exe' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1)
    if ($candI.Count -eq 0) { $candI = @(Get-ChildItem (Join-Path $repoDist 'out') -Filter 'ManLang-Setup-*.exe' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1) }
    if ($candI.Count -gt 0) { $Installer = $candI[0].FullName }
}
if ($WithInstaller -and (-not $Installer -or -not (Test-Path -LiteralPath $Installer))) { Write-Host "FAIL: -WithInstaller but no installer found (pass -Installer)"; exit 1 }

$T = Join-Path $env:TEMP ('clean-sdk-smoke-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Path $T -Force | Out-Null
$installKeyRel = 'Software\ManLangCleanSdk\Environment'
$installKeyPs = 'HKCU:\Software\ManLangCleanSdk\Environment'
$startMenuBefore = Test-Path -LiteralPath (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language')

function Test-Bundle([string]$Pkg, [string]$Label) {
    $umDir = Join-Path $Pkg 'lib\man\msvc\lib\x64\um'
    $um = @(Get-ChildItem -LiteralPath $umDir -File -ErrorAction SilentlyContinue)
    $names = @($um | ForEach-Object { $_.Name.ToLowerInvariant() })
    $core = @('uuid.lib', 'dxguid.lib', 'dsound.lib', 'mfuuid.lib', 'wbemuuid.lib', 'wcmguid.lib', 'winscard.lib', 'hid.lib', 'gpmuuid.lib', 'vss_uuid.lib', 'taskschd.lib', 'amstrmid.lib')
    foreach ($c in $core) { if ($names -contains $c) { Ok ("$Label bundle: $c present") } else { Bad ("$Label bundle: $c MISSING (SDK release lib filter regression)") } }
    if ($RequireAll28) {
        # The 28 release libs wrongly excluded by the old `-notmatch 'd\.lib$'` filter (SDK 10.0.26100.0).
        $all28 = @('ADSIid.Lib', 'amstrmid.lib', 'd3dcsxd.lib', 'dmprocessxmlfiltered.lib', 'dsound.lib', 'dxguid.lib', 'fileextd.lib', 'FrameDyd.Lib', 'gpmuuid.lib', 'hid.lib', 'mbnapi_uuid.lib', 'mfuuid.lib', 'muiload.lib', 'PhotoAcquireUID.lib', 'Svcguid.Lib', 't2embed.lib', 'taskschd.lib', 'TranscodeImageUID.lib', 'Uuid.Lib', 'vds_uuid.lib', 'vss_uuid.lib', 'wbemuuid.lib', 'wcmguid.lib', 'WiaGuid.Lib', 'winscard.lib', 'wmcodecdspuuid.lib', 'wsbapp_uuid.Lib', 'wuguid.lib')
        $missing28 = @($all28 | Where-Object { $names -notcontains $_.ToLowerInvariant() })
        if ($missing28.Count -eq 0) { Ok ("$Label bundle: all 28 previously-excluded release libs present") } else { Bad ("$Label bundle: $($missing28.Count)/28 previously-excluded release libs MISSING: " + ($missing28 -join ', ')) }
    }
    if ($um.Count -ge $MinUmLibs) { Ok ("$Label bundle: um import libs=$($um.Count) (>= $MinUmLibs)") } else { Bad ("$Label bundle: um import libs=$($um.Count) (< $MinUmLibs; likely filtered)") }
    foreach ($rel in @('lib\man\msvc\lib\x64\msvc\libcmt.lib', 'lib\man\msvc\lib\x64\msvc\libvcruntime.lib', 'lib\man\msvc\lib\x64\ucrt\ucrt.lib', 'lib\man\msvc\lib\x64\ucrt\libucrt.lib', 'lib\man\msvc\lib\x64\clang\clang_rt.builtins-x86_64.lib')) {
        if (Test-Path -LiteralPath (Join-Path $Pkg $rel)) { Ok ("$Label bundle: $rel present") } else { Bad ("$Label bundle: $rel MISSING") }
    }
    if (Test-Path -LiteralPath (Join-Path $Pkg 'lib\man\llvm\bin\clang.exe')) { Ok ("$Label bundle: private LLVM present") } else { Bad ("$Label bundle: private LLVM missing (not a full package)") }
}

function Test-CleanSdk([string]$Pkg, [string]$Label, [string]$WorkRoot) {
    $lanc = Join-Path $Pkg 'bin\lanc.exe'
    if (-not (Test-Path -LiteralPath $lanc)) { Bad ("${Label}: bin\lanc.exe missing"); return }
    if (Test-Path -LiteralPath $WorkRoot) { Remove-Item -LiteralPath $WorkRoot -Recurse -Force }
    New-Item -ItemType Directory -Path $WorkRoot -Force | Out-Null

    $saved = @{}
    $names = @('PATH', 'MAN_HOME', 'MAN_LLVM', 'MAN_COMMIT', 'LIB', 'LIBPATH', 'INCLUDE', 'VCToolsInstallDir', 'VCINSTALLDIR', 'VSINSTALLDIR', 'WindowsSdkDir', 'WindowsSdkVersion', 'UniversalCRTSdkDir', 'UCRTVersion', 'VCToolsVersion')
    foreach ($n in $names) { $saved[$n] = [Environment]::GetEnvironmentVariable($n) }
    try {
        $env:PATH = 'C:\Windows\System32;C:\Windows;' + (Join-Path $Pkg 'bin')
        foreach ($n in @('MAN_HOME', 'MAN_LLVM', 'MAN_COMMIT', 'LIB', 'LIBPATH', 'INCLUDE')) { Remove-Item ('Env:' + $n) -ErrorAction SilentlyContinue }
        foreach ($n in @('VCToolsInstallDir', 'VCINSTALLDIR', 'VSINSTALLDIR', 'WindowsSdkDir', 'WindowsSdkVersion', 'UniversalCRTSdkDir', 'UCRTVersion', 'VCToolsVersion')) { Set-Item -Path ('Env:' + $n) -Value 'C:\nonexistent-sdk' -ErrorAction SilentlyContinue }
        $env:LIB = 'C:\nonexistent-lib'
        $env:INCLUDE = 'C:\nonexistent-inc'

        $verLog = Join-Path $WorkRoot 'version.log'
        $vc = Invoke-Exe $lanc '--version' $verLog
        $verText = (Read-Log $verLog).Trim()
        if ($vc -eq 0 -and $verText -match 'lanc 0\.1\.0') { Ok ("$Label clean-SDK: lanc --version OK [" + (($verText -split "`n" | Select-Object -First 1).Trim()) + "]") } else { Bad ("$Label clean-SDK: lanc --version failed (exit=$vc): " + $verText.Substring(0, [Math]::Min(160, $verText.Length))) }
        if ($ExpectCommit) {
            $exp = $ExpectCommit.ToLowerInvariant()
            if ($verText.ToLowerInvariant().Contains($exp)) { Ok ("$Label clean-SDK: --version carries expected commit $exp") } else { Bad ("$Label clean-SDK: --version does not carry expected commit $exp") }
        }

        $docLog = Join-Path $WorkRoot 'doctor.log'
        $dc = Invoke-Exe $lanc 'doctor' $docLog
        $docText = Read-Log $docLog
        if ($dc -eq 0 -and $docText -match '0 errors, 0 warnings') { Ok ("$Label clean-SDK: doctor 0 errors, 0 warnings (bundled LLVM)") } else { Bad ("$Label clean-SDK: doctor failed (exit=$dc): " + (($docText -split "`n" | Select-Object -Last 2) -join ' | ')) }

        Push-Location $WorkRoot
        $nl = Join-Path $WorkRoot 'new.log'
        $nc = Invoke-Exe $lanc 'new hello' $nl
        if ($nc -eq 0 -and (Test-Path -LiteralPath (Join-Path $WorkRoot 'hello\src\main.man'))) { Ok ("$Label clean-SDK: lanc new hello OK") } else { Bad ("$Label clean-SDK: lanc new hello failed (exit=$nc): " + (Read-Log $nl).Substring(0, [Math]::Min(160, (Read-Log $nl).Length))) }
        if (Test-Path -LiteralPath (Join-Path $WorkRoot 'hello')) {
            Push-Location (Join-Path $WorkRoot 'hello')
            $bl = Join-Path $WorkRoot 'build.log'
            $bc = Invoke-Exe $lanc 'build' $bl
            $exe = Join-Path (Get-Location) 'target\hello.exe'
            $bText = Read-Log $bl
            if ($bc -eq 0 -and (Test-Path -LiteralPath $exe)) { Ok ("$Label clean-SDK: lanc build hello OK (linked with bundled libs only)") }
            else {
                $hint = if ($bText -match "could not open 'uuid\.lib'") { " [REPRODUCED F-04 defect: lld-link could not open uuid.lib]" } else { '' }
                Bad ("$Label clean-SDK: lanc build hello FAILED (exit=$bc)${hint}: " + (($bText -split "`n" | Where-Object { $_ -match 'error|失败|warning: argument' } | Select-Object -First 3) -join ' | '))
            }
            if (Test-Path -LiteralPath $exe) {
                $rl = Join-Path $WorkRoot 'run.log'
                $rc = Invoke-Exe $exe '' $rl
                if ($rc -eq 0) { Ok ("$Label clean-SDK: hello.exe runs (exit 0)") } else { Bad ("$Label clean-SDK: hello.exe exit $rc") }
            }
            Pop-Location
        }
        Pop-Location
    } finally {
        foreach ($n in $names) {
            if ($null -ne $saved[$n]) { Set-Item -Path ('Env:' + $n) -Value $saved[$n] } else { Remove-Item ('Env:' + $n) -ErrorAction SilentlyContinue }
        }
    }
}

$startedAt = (Get-Date).ToString('o')
try {
    Write-Host ("clean-SDK link smoke: full=" + $FullZip)
    $fullDir = Join-Path $T 'full'
    Expand-Archive -LiteralPath $FullZip -DestinationPath $fullDir -Force
    $fullCount = @(Get-ChildItem -LiteralPath $fullDir -Recurse -File | Where-Object { $_.FullName -notmatch '\\work\\' -and $_.Name -notmatch '^(new|build|run|version|doctor)\.log' }).Count
    Write-Host ("extracted full package: " + $fullCount + " files")
    Test-Bundle $fullDir 'full'
    Test-CleanSdk $fullDir 'full' (Join-Path $T 'work-full')

    if ($WithInstaller) {
        $prefix = Join-Path $T 'ManTest'
        $env:MAN_INNO_ENV_KEY = $installKeyRel
        if (Test-Path $installKeyPs) { Remove-Item $installKeyPs -Recurse -Force }
        New-Item -Path $installKeyPs -Force | Out-Null
        Set-ItemProperty -Path $installKeyPs -Name Path -Value 'C:\Existing'
        $instLog = Join-Path $T 'install.log'
        $args = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR="' + $prefix + '" /MERGETASKS=addtopath /LOG=' + $instLog
        $ic = Invoke-Exe $Installer $args ''
        Start-Sleep -Milliseconds 500
        if ($ic -eq 0 -and (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe'))) { Ok ("installer: silent install OK (exit 0; prefix=" + $prefix + ")") } else { Bad ("installer: silent install failed (exit=$ic); log=" + (Read-Log $instLog).Substring(0, [Math]::Min(200, (Read-Log $instLog).Length))) }
        if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) {
            Test-Bundle $prefix 'installed'
            Test-CleanSdk $prefix 'installed' (Join-Path $T 'work-installed')
            # user file created AFTER doctor: D16 flags extra files inside a package/manifest tree
            Set-Content -LiteralPath (Join-Path $prefix 'my-notes.txt') -Value 'user notes' -Encoding ASCII
            $unins = Join-Path $prefix 'unins000.exe'
            if (Test-Path -LiteralPath $unins) {
                $uc = Invoke-Exe $unins '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' ''
                Start-Sleep -Milliseconds 900
                $left = @(Get-ChildItem -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue)
                $pathNow = (Get-ItemProperty -Path $installKeyPs -Name Path -ErrorAction SilentlyContinue).Path
                if ($uc -eq 0 -and -not (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) -and -not (Test-Path -LiteralPath (Join-Path $prefix 'install-manifest.json'))) { Ok ("uninstall: exit 0; lanc/manifest removed") } else { Bad ("uninstall: failed or residue product files (exit=$uc)") }
                if ((Test-Path -LiteralPath (Join-Path $prefix 'my-notes.txt')) -and @($left | Where-Object { $_.Name -ne 'my-notes.txt' }).Count -eq 0) { Ok ("uninstall: only user file remains (zero product residue)") } else { Bad ("uninstall: residue after uninstall: " + (@($left | ForEach-Object { $_.FullName.Substring($prefix.Length) }) -join ', ')) }
                if ($pathNow -eq 'C:\Existing') { Ok ("uninstall: PATH restored (test key = C:\Existing)") } else { Bad ("uninstall: PATH not restored (test key=$pathNow)") }
            } else { Bad ("installer: unins000.exe missing after install") }
        }
    }
} catch {
    Bad ('exception: ' + $_.Exception.Message.Substring(0, [Math]::Min(200, $_.Exception.Message.Length)))
} finally {
    Remove-Item Env:MAN_INNO_ENV_KEY -ErrorAction SilentlyContinue
    # clean test uninstall entries pointing into this temp dir + start menu group we created
    foreach ($k in @(Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue)) {
        $loc = (Get-ItemProperty -Path $k.PSPath -Name InstallLocation -ErrorAction SilentlyContinue).InstallLocation
        $dn = (Get-ItemProperty -Path $k.PSPath -Name DisplayName -ErrorAction SilentlyContinue).DisplayName
        if ($dn -like 'Man Language*' -and $loc -and ($loc -like "$T*")) { Remove-Item -Path $k.PSPath -Recurse -Force -ErrorAction SilentlyContinue }
    }
    $sm = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'
    if ((-not $startMenuBefore) -and (Test-Path -LiteralPath $sm)) { Remove-Item -LiteralPath $sm -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path 'HKCU:\Software\ManLangCleanSdk') { Remove-Item 'HKCU:\Software\ManLangCleanSdk' -Recurse -Force -ErrorAction SilentlyContinue }
    if (-not $KeepTemp) { Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue } else { Write-Host ("kept temp: " + $T) }
}

if ($Json) {
    $outObj = [pscustomobject]@{
        schema = 'man-clean-sdk-link-smoke/v1'
        started = $startedAt
        finished = (Get-Date).ToString('o')
        full_zip = $FullZip
        installer = $Installer
        expect_commit = $ExpectCommit
        verdict = $(if ($fail -eq 0) { 'PASS' } else { 'FAIL' })
        fail = $fail
        results = @($results.ToArray())
    }
    [IO.File]::WriteAllText($Json, ($outObj | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding($false)))
    Write-Host ("json: " + $Json)
}
Write-Host ''
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host ("SOME FAILED (" + $fail + ")"); exit 1 }
