# D61 zero-residue snapshot acceptance for the Windows portable installer.
#
# Usage:  powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-snapshot.ps1
#
# Takes a snapshot of the REAL user environment before install:
#   - HKCU\Environment\Path (raw value + value kind, DoNotExpand)
#   - HKCU\Environment MAN_* variables
#   - Start Menu / Desktop entries matching *Man*
#   - whether the install root exists
# then installs (with MAN_INSTALL_PATH_KEY pointing at a scratch key, so the real PATH
# is never touched), uninstalls, and requires every snapshotted item to be identical.
# Also checks: the scratch PATH is exactly restored, the created install root is gone,
# a second uninstall is a no-op, and a pre-existing prefix + user file are kept.

$ErrorActionPreference = 'Stop'
$InstallSrc = Join-Path $PSScriptRoot 'install.ps1'
if (-not (Test-Path -LiteralPath $InstallSrc)) { throw 'install.ps1 not found next to this script' }

$T = Join-Path $env:TEMP ("d61-snap-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$stage = Join-Path $T 'stage'
$prefix = Join-Path $T 'prefix'
$testKey = 'HKCU:\Software\ManLangD61Snap\Env'
$fail = 0

function Ok([string]$Message) { Write-Host "PASS: $Message" }
function Bad([string]$Message) { Write-Host "FAIL: $Message" -ForegroundColor Red; $script:fail = 1 }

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

function Get-RealManEnvSnapshot {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
    if ($null -eq $key) { return '' }
    $pairs = @()
    foreach ($name in $key.GetValueNames()) {
        if ($name -like 'MAN_*') { $pairs += "$name=$($key.GetValue($name))" }
    }
    $key.Close()
    return (($pairs | Sort-Object) -join ';')
}

function Get-ShortcutSnapshot {
    $names = @()
    foreach ($dir in @("$env:APPDATA\Microsoft\Windows\Start Menu\Programs", "$env:USERPROFILE\Desktop")) {
        if (Test-Path -LiteralPath $dir) {
            $names += @(Get-ChildItem -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue |
                Where-Object { $_.Name -like '*Man*' } | ForEach-Object { $_.FullName })
        }
    }
    return (($names | Sort-Object) -join ';')
}

function Get-TestPath {
    $item = Get-ItemProperty -Path $testKey -Name Path -ErrorAction SilentlyContinue
    if ($null -eq $item -or $null -eq $item.Path) { return $null }
    return [string]$item.Path
}

function Run-Installer([string[]]$CliArgs) {
    $outFile = Join-Path $T 'install.out'
    $errFile = Join-Path $T 'install.err'
    Remove-Item -LiteralPath $outFile, $errFile -Force -ErrorAction SilentlyContinue
    $cliArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $stage 'install.ps1'), '-Prefix', $prefix) + $CliArgs
    $p = Start-Process -FilePath 'powershell' -ArgumentList $cliArgs -Wait -PassThru -NoNewWindow `
        -RedirectStandardOutput $outFile -RedirectStandardError $errFile
    $text = ''
    if (Test-Path -LiteralPath $outFile) { $text += [IO.File]::ReadAllText($outFile) }
    if (Test-Path -LiteralPath $errFile) { $text += [IO.File]::ReadAllText($errFile) }
    return @{ code = $p.ExitCode; out = $text }
}

try {
    # ---- fake portable package ------------------------------------------------
    # F-02: valid manifest package (product/version/files+sha256/PE MZ) for install.ps1 preflight.
    New-Item -ItemType Directory -Path (Join-Path $stage 'bin') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $stage 'bin\lanc.exe') -Value 'MZfake exe' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $stage 'README.md') -Value 'readme' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $stage 'mans.toml') -Value 'name = "x"' -Encoding ASCII
    $fx = @()
    foreach ($rel in @('bin/lanc.exe', 'README.md', 'mans.toml')) {
        $full = Join-Path $stage ($rel -replace '/', '\')
        $fx += [ordered]@{ path = $rel; bytes = (Get-Item -LiteralPath $full).Length; sha256 = (Get-FileHash -LiteralPath $full -Algorithm SHA256).Hash.ToLower() }
    }
    $fxManifest = [ordered]@{ schema = 1; product = 'man-lang'; version = '9.9.9'; commit = 'fixture'; files = $fx } | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText((Join-Path $stage 'manifest.json'), $fxManifest, (New-Object System.Text.UTF8Encoding($false)))
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stage 'install.ps1')

    # ---- isolated user PATH ---------------------------------------------------
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force }
    New-Item -Path $testKey -Force | Out-Null
    Set-ItemProperty -Path $testKey -Name Path -Value 'C:\Existing'
    $env:MAN_INSTALL_PATH_KEY = $testKey
    $testPathBefore = Get-TestPath

    # ---- snapshot -------------------------------------------------------------
    $snap = [ordered]@{
        realPath = Get-RealPathSnapshot
        manEnv = Get-RealManEnvSnapshot
        shortcuts = Get-ShortcutSnapshot
        prefixExists = Test-Path -LiteralPath $prefix
    }
    if (-not $snap.prefixExists) { Ok 'snapshot: install root does not exist yet' }
    if ($snap.manEnv -eq '') { Ok 'snapshot: no MAN_* user env vars' } else { Write-Host "note: existing MAN_* env: $($snap.manEnv)" }

    Write-Host "== 1. install (isolated PATH) leaves the real environment untouched =="
    $r = Run-Installer @('-ModifyPath')
    if ($r.code -eq 0) { Ok 'install exit 0' } else { Bad "install failed: $($r.out)" }
    $testPath = Get-TestPath
    if ($testPath -like "*$prefix\bin*" -and $testPath -like '*C:\Existing*') { Ok 'scratch PATH gained our entry' } else { Bad "scratch PATH wrong: $testPath" }
    if ((Get-RealPathSnapshot) -eq $snap.realPath) { Ok 'REAL user PATH untouched' } else { Bad 'REAL user PATH changed!' }
    if ((Get-RealManEnvSnapshot) -eq $snap.manEnv) { Ok 'REAL MAN_* env untouched' } else { Bad 'REAL MAN_* env changed!' }
    if ((Get-ShortcutSnapshot) -eq $snap.shortcuts) { Ok 'no new Start Menu/Desktop entries' } else { Bad 'shortcuts changed' }

    Write-Host "== 2. uninstall restores the snapshot =="
    $r = Run-Installer @('-Uninstall')
    if ($r.code -eq 0) { Ok 'uninstall exit 0' } else { Bad "uninstall failed: $($r.out)" }
    if ((Get-TestPath) -eq $testPathBefore) { Ok 'scratch PATH exactly restored' } else { Bad "scratch PATH not restored: $(Get-TestPath)" }
    if ((Get-RealPathSnapshot) -eq $snap.realPath) { Ok 'REAL user PATH still untouched' } else { Bad 'REAL user PATH changed!' }
    if ((Get-RealManEnvSnapshot) -eq $snap.manEnv) { Ok 'REAL MAN_* env still untouched' } else { Bad 'REAL MAN_* env changed!' }
    if ((Get-ShortcutSnapshot) -eq $snap.shortcuts) { Ok 'shortcuts still identical' } else { Bad 'shortcuts changed' }
    if (-not (Test-Path -LiteralPath $prefix)) { Ok 'install root removed (created by installer)' } else { Bad "install root left: $prefix" }
    $r = Run-Installer @('-Uninstall')
    if ($r.code -eq 0 -and $r.out -match 'nothing to uninstall') { Ok 'second uninstall is a no-op' } else { Bad "second uninstall: $($r.out)" }

    Write-Host "== 3. a pre-existing prefix is kept =="
    New-Item -ItemType Directory -Path $prefix -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $prefix 'user.txt') -Value 'keep' -Encoding ASCII
    $r = Run-Installer @()
    if ($r.code -eq 0) { Ok 'install into existing prefix' } else { Bad "install failed: $($r.out)" }
    $r = Run-Installer @('-Uninstall')
    if ($r.code -eq 0) { Ok 'uninstall exit 0' } else { Bad "uninstall failed: $($r.out)" }
    if (Test-Path -LiteralPath $prefix) { Ok 'pre-existing prefix kept' } else { Bad 'pre-existing prefix deleted' }
    if (Test-Path -LiteralPath (Join-Path $prefix 'user.txt')) { Ok 'user file in prefix kept' } else { Bad 'user file deleted' }
    if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) { Bad 'install files left' } else { Ok 'install files gone' }
}
finally {
    Remove-Item Env:MAN_INSTALL_PATH_KEY -ErrorAction SilentlyContinue
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path 'HKCU:\Software\ManLangD61Snap') { Remove-Item -Path 'HKCU:\Software\ManLangD61Snap' -Recurse -Force -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host ""
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
