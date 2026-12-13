# D61 acceptance for the Inno Setup installer (dist/windows/inno.iss).
#
# Usage:  powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-smoke.ps1
#
# What it does:
#   1. compiles inno.iss with ISCC (skips with a clear message if ISCC is not installed)
#   2. silently installs to a temp dir with the addtopath task; PATH changes are routed to
#      a scratch HKCU key via MAN_INNO_ENV_KEY, so the REAL user PATH is never modified
#   3. checks: files installed, install-manifest.json written by [Code] (files+sha256,
#      path_entries, created_root), Start Menu group, HKCU uninstall entry
#   4. silently uninstalls; checks: files/dirs/manifest gone, Start Menu + uninstall entry
#      gone, scratch PATH exactly restored, real PATH/env unchanged
#
# Requires the portable stage (dist\stage): the script builds it with
# dist\package.ps1 -KeepStage -SkipBuild when missing. A dynamic-CRT lanc.exe makes
# package.ps1 refuse (D53), so this only runs where a static-CRT release build exists.

$ErrorActionPreference = 'Stop'
$dist = $PSScriptRoot
$repoDist = Split-Path -Parent $dist
$setup = Join-Path $repoDist 'out\ManLang-Setup-0.1.0-x64.exe'
$testKey = 'HKCU:\Software\ManLangD61Inno\Environment'
$fail = 0

function Ok([string]$Message) { Write-Host "PASS: $Message" }
function Bad([string]$Message) { Write-Host "FAIL: $Message" -ForegroundColor Red; $script:fail = 1 }

function Find-Iscc {
    if ($env:INNO_ISCC -and (Test-Path -LiteralPath $env:INNO_ISCC)) { return $env:INNO_ISCC }
    foreach ($p in @(
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
        (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'))) {
        if ($p -and (Test-Path -LiteralPath $p)) { return $p }
    }
    return $null
}

function Get-RealPathSnapshot {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
    if ($null -eq $key) { return 'KEY-MISSING' }
    $names = $key.GetValueNames()
    if ($names -contains 'Path') {
        $kind = $key.GetValueKind('Path').ToString()
        $value = $key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $key.Close()
        return "$kind|$value"
    }
    $key.Close()
    return 'NONE'
}

function Get-TestPath {
    $item = Get-ItemProperty -Path $testKey -Name Path -ErrorAction SilentlyContinue
    if ($null -eq $item -or $null -eq $item.Path) { return $null }
    return [string]$item.Path
}

function Get-UninstallEntry {
    $base = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
    if (-not (Test-Path $base)) { return $null }
    foreach ($k in Get-ChildItem $base -ErrorAction SilentlyContinue) {
        $dn = (Get-ItemProperty -Path $k.PSPath -Name DisplayName -ErrorAction SilentlyContinue).DisplayName
        if ($dn -like 'Man Language*') { return $dn }
    }
    return $null
}

function Invoke-Exe([string]$Path, [string]$Arguments) {
    $p = Start-Process -FilePath $Path -ArgumentList $Arguments -Wait -PassThru -NoNewWindow
    return $p.ExitCode
}

$iscc = Find-Iscc
if ($null -eq $iscc) {
    Write-Host "SKIP: Inno Setup (ISCC.exe) is not installed; cannot compile inno.iss"
    Write-Host "Install it with: winget install --id JRSoftware.InnoSetup -e"
    exit 0
}

$stage = Join-Path $repoDist 'stage'
if (-not (Test-Path -LiteralPath $stage)) {
    Write-Host "stage missing; running dist\package.ps1 -KeepStage -SkipBuild"
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $repoDist 'package.ps1') -KeepStage -SkipBuild | Out-Host
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $stage)) {
        Write-Host "SKIP: could not build dist\stage (needs a static-CRT release lanc.exe; see D53)"
        exit 0
    }
}

$T = Join-Path $env:TEMP ("d61-inno-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$prefix = Join-Path $T 'ManTest'
$group = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'

try {
    Write-Host "== 0. compile inno.iss =="
    $code = Invoke-Exe $iscc "/DAppVersion=0.1.0 `"$(Join-Path $dist 'inno.iss')`""
    if ($code -eq 0 -and (Test-Path -LiteralPath $setup)) {
        Ok "ISCC compile exit 0 ($((Get-Item $setup).Length) bytes)"
    } else {
        Bad "ISCC compile failed (exit $code)"
        exit 1
    }

    # ---- isolated PATH --------------------------------------------------------
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force }
    New-Item -Path $testKey -Force | Out-Null
    Set-ItemProperty -Path $testKey -Name Path -Value 'C:\Existing'
    $env:MAN_INNO_ENV_KEY = 'Software\ManLangD61Inno\Environment'
    $realPathBefore = Get-RealPathSnapshot
    $groupBefore = Test-Path -LiteralPath $group
    $uninstBefore = Get-UninstallEntry

    Write-Host "== 1. silent install (addtopath, isolated PATH) =="
    $code = Invoke-Exe $setup "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=`"$prefix`" /MERGETASKS=addtopath"
    if ($code -eq 0) { Ok "installer exit 0" } else { Bad "installer exit $code" }
    if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) { Ok 'bin\lanc.exe installed' } else { Bad 'lanc.exe missing' }
    if (Test-Path -LiteralPath (Join-Path $prefix 'manifest-helper.ps1')) { Ok 'manifest helper installed' } else { Bad 'manifest helper missing' }
    $manifestPath = Join-Path $prefix 'install-manifest.json'
    if (Test-Path -LiteralPath $manifestPath) { Ok 'install-manifest.json written by [Code]' } else { Bad 'install-manifest.json missing' }
    $m = $null
    if (Test-Path -LiteralPath $manifestPath) {
        $m = [IO.File]::ReadAllText($manifestPath, [Text.Encoding]::UTF8) | ConvertFrom-Json
    }
    if ($null -ne $m -and $m.schema -eq 1 -and $m.product -eq 'man-lang') { Ok 'manifest schema/product' } else { Bad 'manifest schema/product wrong' }
    if ($null -ne $m -and [string]$m.install_root -ieq [IO.Path]::GetFullPath($prefix)) { Ok 'install_root matches' } else { Bad 'install_root mismatch' }
    if ($null -ne $m -and $m.created_root -eq $true) { Ok 'created_root=true (installer created the dir)' } else { Bad 'created_root not true' }
    $lancEntry = @($m.files) | Where-Object { $_.path -eq 'bin/lanc.exe' } | Select-Object -First 1
    if ($null -ne $lancEntry) { Ok 'manifest lists bin/lanc.exe' } else { Bad 'lanc not in manifest files' }
    if ($null -ne $lancEntry) {
        $real = (Get-FileHash -LiteralPath (Join-Path $prefix 'bin\lanc.exe') -Algorithm SHA256).Hash.ToLower()
        if ($lancEntry.sha256 -eq $real) { Ok 'manifest sha256 matches' } else { Bad 'manifest sha256 mismatch' }
    }
    $pe = @($m.path_entries) | Where-Object { $_.scope -eq 'user' } | Select-Object -First 1
    if ($null -ne $pe -and $pe.value -ieq (Join-Path $prefix 'bin')) { Ok 'manifest path_entries recorded' } else { Bad 'path_entries not recorded' }
    $testPath = Get-TestPath
    if ($testPath -like "*$prefix\bin*" -and $testPath -like '*C:\Existing*') { Ok 'scratch PATH gained our entry' } else { Bad "scratch PATH wrong: $testPath" }
    if ((Get-RealPathSnapshot) -eq $realPathBefore) { Ok 'REAL user PATH untouched' } else { Bad 'REAL user PATH changed!' }
    if (Test-Path -LiteralPath $group) { Ok 'Start Menu group created' } else { Bad 'Start Menu group missing' }
    $uninst = Get-UninstallEntry
    if ($null -ne $uninst -and $uninst -ne $uninstBefore) { Ok "HKCU uninstall entry created ($uninst)" } elseif ($null -ne $uninst) { Ok "HKCU uninstall entry present ($uninst)" } else { Bad 'HKCU uninstall entry missing' }

    Write-Host "== 2. silent uninstall =="
    $unins = Join-Path $prefix 'unins000.exe'
    if (-not (Test-Path -LiteralPath $unins)) { Bad 'unins000.exe missing' } else {
        $code = Invoke-Exe $unins '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
        if ($code -eq 0) { Ok "uninstaller exit 0" } else { Bad "uninstaller exit $code" }
    }
    Start-Sleep -Milliseconds 500
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe'))) { Ok 'files removed' } else { Bad 'lanc.exe left behind' }
    if (-not (Test-Path -LiteralPath $manifestPath)) { Ok 'install-manifest.json removed' } else { Bad 'install-manifest.json left behind' }
    if (-not (Test-Path -LiteralPath $prefix)) { Ok 'install root removed' } else { Bad "install root left: $prefix" }
    if ((Get-TestPath) -eq 'C:\Existing') { Ok 'scratch PATH exactly restored' } else { Bad "scratch PATH not restored: $(Get-TestPath)" }
    if ((Get-RealPathSnapshot) -eq $realPathBefore) { Ok 'REAL user PATH still untouched' } else { Bad 'REAL user PATH changed!' }
    if (-not (Test-Path -LiteralPath $group)) { Ok 'Start Menu group removed' } else { Bad 'Start Menu group left behind' }
    $uninstAfter = Get-UninstallEntry
    if ($null -eq $uninstAfter) { Ok 'HKCU uninstall entry removed' } else { Bad "uninstall entry left: $uninstAfter" }
}
finally {
    Remove-Item Env:MAN_INNO_ENV_KEY -ErrorAction SilentlyContinue
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path 'HKCU:\Software\ManLangD61Inno') { Remove-Item -Path 'HKCU:\Software\ManLangD61Inno' -Recurse -Force -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host ""
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
