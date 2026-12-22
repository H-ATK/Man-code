# D61 acceptance for the Windows portable installer (dist/windows/install.ps1).
#
# Usage:  powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-smoke.ps1
#
# Proves (spec ch.14 s3.9.4.1 / D61):
#   1. install writes install-manifest.json (install_root/files/sha256/dirs/path_entries)
#   2. -Uninstall deletes only manifest-listed entries; user files under the root survive;
#      manifest deleted last; user PATH entry removed exactly, other entries kept
#   3. uninstall is repeatable (second run: "nothing to uninstall")
#   4. manifest entries that escape the root (../) are refused
#   5. -Force upgrade removes files only the old manifest listed
#   6. a pre-D61 install (no manifest) is refused with manual steps, not guessed
#
# PATH isolation: the test points MAN_INSTALL_PATH_KEY at a scratch HKCU key, so the
# real user PATH is never touched.

$ErrorActionPreference = 'Stop'
$InstallSrc = Join-Path $PSScriptRoot 'install.ps1'
if (-not (Test-Path -LiteralPath $InstallSrc)) { throw "install.ps1 not found next to this script" }

$T = Join-Path $env:TEMP ("d61-win-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$stage = Join-Path $T 'stage'
$prefix = Join-Path $T 'prefix'
$testKey = 'HKCU:\Software\ManLangD61Test\Env'
$fail = 0

function Ok([string]$Message) { Write-Host "PASS: $Message" }
function Bad([string]$Message) { Write-Host "FAIL: $Message" -ForegroundColor Red; $script:fail = 1 }

function Get-TestPath {
    $item = Get-ItemProperty -Path $testKey -Name Path -ErrorAction SilentlyContinue
    if ($null -eq $item -or $null -eq $item.Path) { return $null }
    return [string]$item.Path
}

function Run-Installer([string[]]$CliArgs) {
    $args2 = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $stage 'install.ps1'), '-Prefix', $prefix) + $CliArgs
    $outFile = Join-Path $T 'install.out'
    $errFile = Join-Path $T 'install.err'
    Remove-Item -LiteralPath $outFile, $errFile -Force -ErrorAction SilentlyContinue
    $p = Start-Process -FilePath 'powershell' -ArgumentList $args2 -Wait -PassThru -NoNewWindow `
        -RedirectStandardOutput $outFile -RedirectStandardError $errFile
    $text = ''
    if (Test-Path -LiteralPath $outFile) { $text += [IO.File]::ReadAllText($outFile) }
    if (Test-Path -LiteralPath $errFile) { $text += [IO.File]::ReadAllText($errFile) }
    return @{ code = $p.ExitCode; out = $text }
}

try {
    # ---- fake portable package ------------------------------------------------
    # F-02: install.ps1 now validates the package manifest (product/version/files+sha256/PE MZ)
    # before touching any install; the fixture must therefore be a *valid* manifest package.
    New-Item -ItemType Directory -Path (Join-Path $stage 'bin') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $stage 'targets\x86_64') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $stage 'bin\lanc.exe') -Value 'MZfake exe' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $stage 'README.md') -Value 'readme' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $stage 'mans.toml') -Value 'name = "x"' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $stage 'LICENSE') -Value 'MITNC-1.0 fixture' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $stage 'sbom.spdx.json') -Value '{}' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $stage 'targets\x86_64\y.txt') -Value 'target' -Encoding ASCII
    $fx = @()
    foreach ($rel in @('bin/lanc.exe', 'README.md', 'mans.toml', 'LICENSE', 'sbom.spdx.json')) {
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

    Write-Host "== 1. install =="
    $r = Run-Installer @('-ModifyPath')
    if ($r.code -eq 0) { Ok 'install exit 0' } else { Bad "install failed ($($r.code)): $($r.out)" }
    $manifestPath = Join-Path $prefix 'install-manifest.json'
    if (Test-Path -LiteralPath $manifestPath) { Ok 'manifest written' } else { Bad 'manifest missing' }
    $m = $null
    if (Test-Path -LiteralPath $manifestPath) {
        $m = [IO.File]::ReadAllText($manifestPath, [Text.Encoding]::UTF8) | ConvertFrom-Json
    }
    if ($null -ne $m -and $m.schema -eq 1 -and $m.product -eq 'man-lang') { Ok 'manifest schema/product' } else { Bad 'schema/product wrong' }
    if ($null -ne $m -and [string]$m.install_root -ieq [IO.Path]::GetFullPath($prefix)) { Ok 'install_root matches' } else { Bad 'install_root mismatch' }
    $lancEntry = @($m.files) | Where-Object { $_.path -eq 'bin/lanc.exe' } | Select-Object -First 1
    if ($null -ne $lancEntry) { Ok 'manifest lists bin/lanc.exe' } else { Bad 'lanc not listed' }
    $targetEntry = @($m.files) | Where-Object { $_.path -eq 'targets/x86_64/y.txt' } | Select-Object -First 1
    if ($null -ne $targetEntry) { Ok 'manifest lists targets file' } else { Bad 'targets file not listed' }
    if ($null -ne $lancEntry) {
        $real = (Get-FileHash -LiteralPath (Join-Path $prefix 'bin\lanc.exe') -Algorithm SHA256).Hash.ToLower()
        if ($lancEntry.sha256 -eq $real) { Ok 'sha256 matches' } else { Bad "sha256 mismatch ($($lancEntry.sha256) vs $real)" }
    }
    $pe = @($m.path_entries) | Where-Object { $_.scope -eq 'user' } | Select-Object -First 1
    if ($null -ne $pe -and $pe.value -ieq (Join-Path $prefix 'bin')) { Ok 'manifest records user PATH entry' } else { Bad 'PATH entry not recorded' }
    $userPath = Get-TestPath
    if ($userPath -like "*$prefix\bin*" -and $userPath -like '*C:\Existing*') { Ok 'user PATH added (other entries kept)' } else { Bad "user PATH wrong: $userPath" }
    $raw = Get-Content -LiteralPath $manifestPath -Raw
    if ($raw -match '\.\./') { Bad 'manifest contains ../' } else { Ok 'manifest paths clean' }

    Write-Host "== 2. uninstall keeps user files, removes only our PATH entry =="
    Set-Content -LiteralPath (Join-Path $prefix 'notes.txt') -Value 'keep me' -Encoding ASCII
    $r = Run-Installer @('-Uninstall')
    if ($r.code -eq 0) { Ok 'uninstall exit 0' } else { Bad "uninstall failed: $($r.out)" }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe'))) { Ok 'lanc.exe removed' } else { Bad 'lanc.exe left' }
    if (Test-Path -LiteralPath (Join-Path $prefix 'notes.txt')) { Ok 'user file kept' } else { Bad 'user file deleted' }
    if (-not (Test-Path -LiteralPath $manifestPath)) { Ok 'manifest removed last' } else { Bad 'manifest left' }
    $userPath = Get-TestPath
    if ($userPath -eq 'C:\Existing') { Ok 'user PATH restored (exact entry removed)' } else { Bad "user PATH not restored: $userPath" }
    $r = Run-Installer @('-Uninstall')
    if ($r.code -eq 0 -and $r.out -match 'nothing to uninstall') { Ok 'second uninstall is a no-op' } else { Bad "second uninstall: $($r.out)" }
    Remove-Item -LiteralPath (Join-Path $prefix 'notes.txt') -Force

    Write-Host "== 3. refuses ../ escape =="
    $r = Run-Installer @()
    if ($r.code -eq 0) { Ok 'install for escape test exit 0' } else { Bad "install failed: $($r.out)" }
    Set-Content -LiteralPath (Join-Path $T 'evil.txt') -Value 'evil' -Encoding ASCII
    $m = [IO.File]::ReadAllText($manifestPath, [Text.Encoding]::UTF8) | ConvertFrom-Json
    foreach ($f in @($m.files)) { if ($f.path -eq 'bin/lanc.exe') { $f.path = '../evil.txt' } }
    $m | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $manifestPath -Encoding UTF8
    $r = Run-Installer @('-Uninstall')
    if (Test-Path -LiteralPath (Join-Path $T 'evil.txt')) { Ok 'escape target kept' } else { Bad 'escape target deleted' }
    if ($r.out -match 'refusing unsafe manifest path') { Ok 'escape warned' } else { Bad 'no escape warning' }
    Remove-Item -LiteralPath (Join-Path $T 'evil.txt') -Force
    Remove-Item -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue

    Write-Host "== 4. upgrade (-Force) cleans files only the old manifest listed =="
    $r = Run-Installer @()
    if ($r.code -eq 0) { Ok 'install v1 exit 0' } else { Bad "install v1 failed: $($r.out)" }
    Set-Content -LiteralPath (Join-Path $prefix 'old-only.txt') -Value 'old' -Encoding ASCII
    $m = [IO.File]::ReadAllText($manifestPath, [Text.Encoding]::UTF8) | ConvertFrom-Json
    $m.files = @($m.files) + [pscustomobject]@{ path = 'old-only.txt'; sha256 = ''; kind = 'file' }
    $m | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $manifestPath -Encoding UTF8
    $r = Run-Installer @('-Force')
    if ($r.code -eq 0) { Ok 'upgrade exit 0' } else { Bad "upgrade failed: $($r.out)" }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'old-only.txt'))) { Ok 'old-only file cleaned' } else { Bad 'old-only file left' }
    if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) { Ok 'new install present' } else { Bad 'new install missing' }

    Write-Host "== 5. pre-D61 install (no manifest) is refused =="
    $r = Run-Installer @('-Uninstall')
    if ($r.code -eq 0) { Ok 'clean uninstall before legacy test' } else { Bad "uninstall failed: $($r.out)" }
    New-Item -ItemType Directory -Path (Join-Path $prefix 'bin') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $prefix 'bin\lanc.exe') -Value 'legacy' -Encoding ASCII
    $r = Run-Installer @('-Uninstall')
    if ($r.code -ne 0 -and $r.out -match 'pre-D61') { Ok 'legacy install refused with manual steps' } else { Bad "legacy install not refused: $($r.out)" }
}
finally {
    Remove-Item Env:MAN_INSTALL_PATH_KEY -ErrorAction SilentlyContinue
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path 'HKCU:\Software\ManLangD61Test') { Remove-Item -Path 'HKCU:\Software\ManLangD61Test' -Recurse -Force -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host ""
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
