# F-02 (2026-12-22): Inno Setup installer upgrade / downgrade / rollback smoke.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-upgrade-smoke.ps1
#
# What it does (two fixture "releases" 0.1.0 = A, 0.1.1 = B built with ISCC from
# inno.iss; the real dist\stage is backed up and restored afterwards):
#   1. install A (silent, addtopath, isolated PATH via MAN_INNO_ENV_KEY)
#   2. upgrade A -> B (silent install of the newer setup over the old one): version/files
#      updated, old-only file cleaned, B-only installed, PATH not duplicated,
#      user data (file in install root + external project) kept, Start Menu + uninstall
#      entry updated to 0.1.1
#   3. downgrade / rollback B -> A (silent install of the old setup over the new one):
#      back to 0.1.0, B-only cleaned, A-only restored, data kept, PATH once
#   4. uninstall: files/manifest/start menu/uninstall entry gone, scratch PATH exactly
#      restored, real user PATH untouched
#   5. "dangling" rollback artifact: install-manifest.json version tracks 0.1.1 -> 0.1.0
#   6. D153/task-35 icon: fixture stages carry man.ico (canonical D153 icon); after
#      install/upgrade/rollback {app}\man.ico hash + install-manifest entry + Start Menu
#      Uninstall shortcut IconLocation stay correct; uninstall removes man.ico.
#
# TEMP layout: inno.iss is copied to $T\layout\windows together with manifest-helper.ps1,
# $T\LICENSE and $T\assets\brand\man-icon\man-icon.ico (so the script's relative
# LicenseFile / IconFile / StageDir paths resolve inside $T); real dist\stage / dist\out
# are never touched (real dist\out installer hash guarded at the end).
#
# NOT covered (still F-02 / F-04 / env): corrupt/truncated Inno installer, damaged
# uninstaller, install-manifest.json corruption, power-loss during upgrade, disk-full,
# clean Windows VM, offline. No claim of release readiness.

param([string]$InnoIss = '')

$ErrorActionPreference = 'Stop'
$dist = $PSScriptRoot
if (-not $InnoIss) { $InnoIss = Join-Path $dist 'inno.iss' }
$repoDist = Split-Path -Parent $dist
$repo = Split-Path -Parent $repoDist
$iconSrc = Join-Path $repo 'assets\brand\man-icon\man-icon.ico'
$testKey = 'HKCU:\Software\ManLangD61InnoUpgrade\Environment'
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

function Get-UninstallDisplayName {
    $base = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
    if (-not (Test-Path $base)) { return $null }
    foreach ($k in Get-ChildItem $base -ErrorAction SilentlyContinue) {
        $dn = (Get-ItemProperty -Path $k.PSPath -Name DisplayName -ErrorAction SilentlyContinue).DisplayName
        if ($dn -like 'Man Language*') { return [string]$dn }
    }
    return $null
}

function Invoke-Exe([string]$Path, [string]$Arguments) {
    $p = Start-Process -FilePath $Path -ArgumentList $Arguments -Wait -PassThru -NoNewWindow
    return $p.ExitCode
}

function Get-FileSha([string]$path) {
    return (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLower()
}

function Get-ShortcutInfo([string]$Path) {
    $sh = New-Object -ComObject WScript.Shell
    $sc = $sh.CreateShortcut($Path)
    return @{ target = [string]$sc.TargetPath; icon = [string]$sc.IconLocation }
}

# fixture stage with all files inno.iss [Files] expects
function New-FixtureStage([string]$dst, [string]$ver, [string]$lancText, [string]$readme, [string]$onlyName) {
    if (Test-Path -LiteralPath $dst) { Remove-Item -LiteralPath $dst -Recurse -Force }
    New-Item -ItemType Directory -Path (Join-Path $dst 'bin') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $dst 'bin\lanc.exe') -Value $lancText -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dst 'README.md') -Value $readme -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dst 'mans.toml') -Value 'name = "x"' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dst 'mans.lock') -Value '{"version":1}' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dst 'LICENSE') -Value 'MITNC-1.0 fixture' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dst 'sbom.spdx.json') -Value '{}' -Encoding ASCII
    # D153/task-35: inno.iss now installs {app}\man.ico (required Source); fixtures carry
    # the canonical D153 icon so upgrade/rollback/uninstall can assert it too.
    Copy-Item -LiteralPath $iconSrc -Destination (Join-Path $dst 'man.ico') -Force
    New-Item -ItemType Directory -Path (Join-Path $dst 'targets') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $dst 'lib\man\llvm\bin') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $dst ('targets\' + $onlyName)) -Value ('only-' + $ver) -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dst 'lib\man\llvm\bin\fake-llvm.txt') -Value ('llvm-' + $ver) -Encoding ASCII
    $fx = @()
    foreach ($rel in @('README.md', 'mans.toml', 'mans.lock', 'LICENSE', 'sbom.spdx.json', 'man.ico', ('targets/' + $onlyName), 'lib/man/llvm/bin/fake-llvm.txt')) {
        $f = Join-Path $dst $rel
        $fx += [ordered]@{ path = $rel; bytes = (Get-Item -LiteralPath $f).Length; sha256 = (Get-FileSha $f) }
    }
    $f = Join-Path $dst 'bin\lanc.exe'
    $fx += [ordered]@{ path = 'bin/lanc.exe'; bytes = (Get-Item -LiteralPath $f).Length; sha256 = (Get-FileSha $f) }
    $man = [ordered]@{ schema = 1; product = 'man-lang'; version = $ver; commit = 'fixture'; files = $fx } | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText((Join-Path $dst 'manifest.json'), $man, (New-Object System.Text.UTF8Encoding($false)))
}

function Get-PathBinCount {
    $up = Get-TestPath
    if ($null -eq $up) { return 0 }
    $want = (Join-Path $prefix 'bin').TrimEnd('\')
    return @(($up -split ';') | Where-Object { $_.Trim().TrimEnd('\') -ieq $want }).Count
}

function Get-ManifestVersion {
    $mp = Join-Path $prefix 'install-manifest.json'
    if (-not (Test-Path -LiteralPath $mp)) { return '' }
    try { return [string](([IO.File]::ReadAllText($mp, [Text.Encoding]::UTF8) | ConvertFrom-Json).version) } catch { return '' }
}

function Get-Raw([string]$rel) {
    $p = Join-Path $prefix ($rel -replace '/', '\')
    if (-not (Test-Path -LiteralPath $p)) { return $null }
    return ([IO.File]::ReadAllText($p)).Trim()
}

function Assert-Common([string]$when, [string]$wantVer, [string]$readme, [string]$lanc, [string]$onlyName, [string]$otherOnly) {
    if ((Get-Raw 'README.md') -eq $readme) { Ok "${when}: README=$readme" } else { Bad "${when}: README=$(Get-Raw 'README.md')" }
    if ((Get-Raw 'bin\lanc.exe') -eq $lanc) { Ok "${when}: bin/lanc.exe=$lanc" } else { Bad "${when}: bin/lanc.exe wrong" }
    if ((Get-Raw ('targets\' + $onlyName)) -eq ('only-' + $wantVer)) { Ok "${when}: targets/$onlyName present ($wantVer)" } else { Bad "${when}: targets/$onlyName missing" }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix ('targets\' + $otherOnly)))) { Ok "${when}: stale targets/$otherOnly cleaned" } else { Bad "${when}: stale targets/$otherOnly left behind" }
    if ((Get-Raw 'lib\man\llvm\bin\fake-llvm.txt') -eq ('llvm-' + $wantVer)) { Ok "${when}: nested llvm payload=$wantVer" } else { Bad "${when}: nested llvm payload wrong" }
    $man = [IO.File]::ReadAllText((Join-Path $prefix 'install-manifest.json'), [Text.Encoding]::UTF8) | ConvertFrom-Json
    $staleEntry = @($man.files) | Where-Object { $_.path -eq ('targets/' + $otherOnly) }
    if ($staleEntry.Count -eq 0) { Ok "${when}: install-manifest has no stale targets/$otherOnly" } else { Bad "${when}: install-manifest still lists stale targets/$otherOnly" }
    $llvmEntry = @($man.files) | Where-Object { $_.path -eq 'lib/man/llvm/bin/fake-llvm.txt' } | Select-Object -First 1
    if ($null -ne $llvmEntry -and $llvmEntry.sha256 -eq (Get-FileSha (Join-Path $prefix 'lib\man\llvm\bin\fake-llvm.txt'))) { Ok "${when}: manifest nested llvm hash matches current" } else { Bad "${when}: manifest nested llvm hash stale" }
    if ((Get-ManifestVersion) -eq $wantVer) { Ok "${when}: install-manifest version=$wantVer" } else { Bad "${when}: install-manifest version=$(Get-ManifestVersion)" }
    # D153/task-35: icon survives install/upgrade/rollback; manifest + Uninstall shortcut track {app}\man.ico.
    $mi = Join-Path $prefix 'man.ico'
    if ((Test-Path -LiteralPath $mi) -and ((Get-FileSha $mi) -eq $iconHash)) { Ok "${when}: man.ico present (canonical D153 hash)" } else { Bad "${when}: man.ico missing/wrong hash" }
    $miEntry = @($man.files) | Where-Object { $_.path -eq 'man.ico' } | Select-Object -First 1
    if ($null -ne $miEntry -and $miEntry.sha256 -eq $iconHash) { Ok "${when}: install-manifest lists man.ico" } else { Bad "${when}: install-manifest man.ico missing/stale" }
    $ulnk = @(Get-ChildItem -LiteralPath $group -Filter 'Uninstall*.lnk' -ErrorAction SilentlyContinue) | Select-Object -First 1
    if ($null -ne $ulnk) {
        $si = Get-ShortcutInfo $ulnk.FullName
        if ($si.icon -ieq "$mi,0") { Ok "${when}: Uninstall shortcut icon -> man.ico,0" } else { Bad "${when}: Uninstall shortcut icon wrong [$($si.icon)]" }
    } else { Bad "${when}: Uninstall shortcut missing" }
    $dn = Get-UninstallDisplayName
    if ($null -ne $dn -and $dn -like "*$wantVer*") { Ok "${when}: uninstall entry -> $dn" } else { Bad "${when}: uninstall entry wrong ($dn)" }
    $n = Get-PathBinCount
    if ($n -eq 1) { Ok "${when}: PATH has bin exactly once" } else { Bad "${when}: PATH bin count=$n ($(Get-TestPath))" }
    if ((Get-Raw 'my-notes.txt') -eq 'user notes') { Ok "${when}: user file kept" } else { Bad "${when}: user file lost" }
    $proj = Join-Path $T 'proj\p.man'
    if ((Test-Path -LiteralPath $proj) -and ((Get-Content -LiteralPath $proj -Raw).Trim() -eq 'fn main() i64 { return 7 }')) { Ok "${when}: external project kept" } else { Bad "${when}: external project changed" }
}

$iscc = Find-Iscc
if ($null -eq $iscc) {
    Write-Host 'SKIP: Inno Setup (ISCC.exe) is not installed; cannot compile inno.iss'
    exit 0
}

# 2026-12-22 (round 475): compile the fixture installers in a TEMP layout
# ($T\layout\windows\inno.iss + $T\layout\stage) instead of moving the real dist\stage.
# The earlier approach moved dist\stage aside; a concurrent reader (clang.exe open) made the
# move fail half-way and could disturb other AIs' builds. The real stage is never touched now.
$T = Join-Path $env:TEMP ('d61-inno-upgrade-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$layout = Join-Path $T 'layout'
$winDir = Join-Path $layout 'windows'
$outDir = Join-Path $layout 'out'
$stgCopy = Join-Path $layout 'stage'
New-Item -ItemType Directory -Path $winDir, $outDir -Force | Out-Null
Copy-Item -LiteralPath $InnoIss -Destination (Join-Path $winDir 'inno.iss') -Force
Copy-Item -LiteralPath (Join-Path $repoDist 'windows\manifest-helper.ps1') -Destination $winDir -Force
# inno.iss: LicenseFile=..\..\LICENSE relative to $T\layout\windows -> $T\LICENSE (repo root LICENSE).
Copy-Item -LiteralPath (Join-Path (Split-Path -Parent $repoDist) 'LICENSE') -Destination (Join-Path $T 'LICENSE') -Force
# D153/task-35: SetupIconFile=..\..\assets\brand\man-icon\man-icon.ico relative to
# $T\layout\windows -> mirror the canonical icon into $T\assets\brand\man-icon\.
if (-not (Test-Path -LiteralPath $iconSrc)) { throw "canonical Man icon missing: $iconSrc (D153)" }
$iconHash = Get-FileSha $iconSrc
New-Item -ItemType Directory -Path (Join-Path $T 'assets\brand\man-icon') -Force | Out-Null
Copy-Item -LiteralPath $iconSrc -Destination (Join-Path $T 'assets\brand\man-icon\man-icon.ico') -Force
$iss = Join-Path $winDir 'inno.iss'
$prefix = Join-Path $T 'ManTest'
$group = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'
# Guard (round 476): this smoke must never write into the real dist\out or dist\stage. Record the
# real candidate installer digest (if present) and assert it is unchanged at the end.
$realInno = Join-Path $repoDist 'out\ManLang-Setup-0.1.0-x64.exe'
$realInnoBefore = ''
if (Test-Path -LiteralPath $realInno) { $realInnoBefore = (Get-FileHash -LiteralPath $realInno -Algorithm SHA256).Hash.ToLower() }

try {
    $stageA = Join-Path $T 'stageA'
    $stageB = Join-Path $T 'stageB'
    New-FixtureStage $stageA '0.1.0' 'MZ A exe' 'A readme' 'A-only.txt'
    New-FixtureStage $stageB '0.1.1' 'MZ B exe' 'B readme' 'B-only.txt'

    $setupA = Join-Path $outDir 'ManLang-Setup-0.1.0-x64.exe'
    $setupB = Join-Path $outDir 'ManLang-Setup-0.1.1-x64.exe'
    Write-Host '== 0. compile two fixture installers (0.1.0 = A, 0.1.1 = B; TEMP layout) =='
    foreach ($pair in @(@($stageA, '0.1.0', $setupA), @($stageB, '0.1.1', $setupB))) {
        if (Test-Path -LiteralPath $stgCopy) { Remove-Item -LiteralPath $stgCopy -Recurse -Force }
        Copy-Item -LiteralPath $pair[0] -Destination $stgCopy -Recurse -Force
        $code = Invoke-Exe $iscc "/DAppVersion=$($pair[1]) `"$iss`""
        if ($code -eq 0 -and (Test-Path -LiteralPath $pair[2])) { Ok "ISCC built $($pair[1]) ($((Get-Item $pair[2]).Length) bytes)" } else { Bad "ISCC failed for $($pair[1]) (exit $code)" }
    }
    if ($fail -ne 0) { throw 'fixture installers failed to build' }

    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force }
    New-Item -Path $testKey -Force | Out-Null
    Set-ItemProperty -Path $testKey -Name Path -Value 'C:\Existing'
    $env:MAN_INNO_ENV_KEY = 'Software\ManLangD61InnoUpgrade\Environment'
    $realPathBefore = Get-RealPathSnapshot
    $groupBefore = Test-Path -LiteralPath $group
    $uninstBefore = Get-UninstallDisplayName

    $commonArgs = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=`"$prefix`" /MERGETASKS=addtopath"

    Write-Host '== 1. install A (0.1.0) =='
    $code = Invoke-Exe $setupA "$commonArgs /LOG=$(Join-Path $T 'setupA.log')"
    if ($code -eq 0) { Ok 'installer A exit 0' } else { Bad "installer A exit $code" }
    if ((Get-Raw 'README.md') -eq 'A readme') { Ok 'README=A' } else { Bad 'README != A' }
    if ((Get-Raw 'bin\lanc.exe') -eq 'MZ A exe') { Ok 'bin/lanc.exe=A' } else { Bad 'lanc != A' }
    if ((Get-Raw 'targets\A-only.txt') -eq 'only-0.1.0') { Ok 'targets/A-only present' } else { Bad 'targets/A-only missing' }
    if ((Get-Raw 'lib\man\llvm\bin\fake-llvm.txt') -eq 'llvm-0.1.0') { Ok 'nested llvm payload=0.1.0' } else { Bad 'nested llvm payload missing' }
    if ((Test-Path -LiteralPath (Join-Path $prefix 'man.ico')) -and ((Get-FileSha (Join-Path $prefix 'man.ico')) -eq $iconHash)) { Ok 'man.ico installed (canonical D153 hash)' } else { Bad 'man.ico missing/wrong after install A' }
    if ((Get-ManifestVersion) -eq '0.1.0') { Ok 'install-manifest version=0.1.0' } else { Bad "manifest version=$(Get-ManifestVersion)" }
    if ((Get-PathBinCount) -eq 1) { Ok 'PATH has bin once' } else { Bad "PATH bin count=$(Get-PathBinCount)" }
    if (Test-Path -LiteralPath $group) { Ok 'Start Menu group created' } else { Bad 'Start Menu group missing' }
    $dn = Get-UninstallDisplayName
    if ($null -ne $dn -and $dn -like '*0.1.0*' -and $dn -ne $uninstBefore) { Ok "uninstall entry created ($dn)" } else { Bad "uninstall entry wrong ($dn)" }
    Set-Content -LiteralPath (Join-Path $prefix 'my-notes.txt') -Value 'user notes' -Encoding ASCII
    New-Item -ItemType Directory -Path (Join-Path $T 'proj') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $T 'proj\p.man') -Value 'fn main() i64 { return 7 }' -Encoding ASCII

    Write-Host '== 2. upgrade A -> B (0.1.1 over 0.1.0) =='
    $code = Invoke-Exe $setupB "$commonArgs /LOG=$(Join-Path $T 'setupB.log')"
    if ($code -eq 0) { Ok 'upgrade installer exit 0' } else { Bad "upgrade installer exit $code" }
    Assert-Common 'after upgrade' '0.1.1' 'B readme' 'MZ B exe' 'B-only.txt' 'A-only.txt'

    Write-Host '== 3. downgrade / rollback B -> A (0.1.0 over 0.1.1) =='
    $code = Invoke-Exe $setupA "$commonArgs /LOG=$(Join-Path $T 'rollback.log')"
    if ($code -eq 0) { Ok 'rollback installer exit 0' } else { Bad "rollback installer exit $code" }
    Assert-Common 'after rollback' '0.1.0' 'A readme' 'MZ A exe' 'A-only.txt' 'B-only.txt'

    Write-Host '== 4i. fault injection: corrupt unins000.exe -> uninstall fails -> reinstall recovers =='
    $unCorrupt = Join-Path $prefix 'unins000.exe'
    if (Test-Path -LiteralPath $unCorrupt) {
        Set-Content -LiteralPath $unCorrupt -Value 'corrupted uninstaller' -Encoding ASCII
        $c = 0
        try { $c = Invoke-Exe $unCorrupt '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' } catch { $c = 'RUN-ERR' }
        if ($c -eq 'RUN-ERR' -or $c -ne 0) { Ok "corrupt unins000.exe cannot uninstall (exit=$c)" } else { Bad "corrupt unins000.exe unexpectedly succeeded (exit=$c)" }
        if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) { Ok 'corrupt uninstaller: install files remain (cannot self-clean)' } else { Bad 'corrupt uninstaller: files gone' }
        $rc = Invoke-Exe $setupA "$commonArgs /LOG=$(Join-Path $T 'recover.log')"
        if ($rc -eq 0 -and (Test-Path -LiteralPath (Join-Path $prefix 'unins000.exe'))) { Ok 'reinstall over corrupt uninstaller recovers (exit 0, unins000.exe rebuilt)' } else { Bad "recovery reinstall: exit=$rc" }
        Assert-Common 'after corrupt-uninstaller recovery reinstall' '0.1.0' 'A readme' 'MZ A exe' 'A-only.txt' 'B-only.txt'
    } else { Bad 'unins000.exe missing before corrupt test' }

    Write-Host '== 4. uninstall (data kept, PATH restored, no residue) =='
    $unins = Join-Path $prefix 'unins000.exe'
    if (-not (Test-Path -LiteralPath $unins)) { Bad 'unins000.exe missing' } else {
        $code = Invoke-Exe $unins '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
        if ($code -eq 0) { Ok 'uninstaller exit 0' } else { Bad "uninstaller exit $code" }
    }
    Start-Sleep -Milliseconds 800
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe'))) { Ok 'bin/lanc.exe removed' } else { Bad 'lanc.exe left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'man.ico'))) { Ok 'man.ico removed' } else { Bad 'man.ico left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'install-manifest.json'))) { Ok 'install-manifest removed' } else { Bad 'install-manifest left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'targets\A-only.txt'))) { Ok 'targets/A-only removed' } else { Bad 'targets/A-only left' }
    if ((Get-Raw 'my-notes.txt') -eq 'user notes') { Ok 'user file kept by uninstall' } else { Bad 'user file deleted' }
    if ((Get-Content -LiteralPath (Join-Path $T 'proj\p.man') -Raw).Trim() -eq 'fn main() i64 { return 7 }') { Ok 'external project kept' } else { Bad 'external project changed' }
    if ((Get-TestPath) -eq 'C:\Existing') { Ok 'scratch PATH exactly restored' } else { Bad "scratch PATH: $(Get-TestPath)" }
    if ((Get-RealPathSnapshot) -eq $realPathBefore) { Ok 'REAL user PATH untouched' } else { Bad 'REAL user PATH changed' }
    if (-not (Test-Path -LiteralPath $group)) { Ok 'Start Menu group removed' } else { Bad 'Start Menu group left' }
    $dnAfter = Get-UninstallDisplayName
    if ($null -eq $dnAfter) { Ok 'HKCU uninstall entry removed' } else { Bad "uninstall entry left: $dnAfter" }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'targets\B-only.txt'))) { Ok 'stale targets/B-only removed by uninstall' } else { Bad 'stale targets/B-only remains after uninstall' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'lib\man\llvm\bin\fake-llvm.txt'))) { Ok 'nested llvm payload removed by uninstall' } else { Bad 'nested llvm payload left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'unins000.exe'))) { Ok 'unins000.exe removed' } else { Bad 'unins000.exe left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'install-manifest.json'))) { Ok 'install-manifest removed' } else { Bad 'install-manifest left' }
    $left = @(Get-ChildItem -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue)
    if ($left.Count -eq 1 -and $left[0].Name -eq 'my-notes.txt') { Ok 'only user file remains (residue=0 product files)' } else { Bad "residue after uninstall: $((@($left | ForEach-Object { $_.FullName.Substring($prefix.Length) }) -join ', '))" }
    Remove-Item -LiteralPath (Join-Path $prefix 'my-notes.txt') -Force -ErrorAction SilentlyContinue
    $left2 = @(Get-ChildItem -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue)
    if ($left2.Count -eq 0) { Ok 'prefix has zero files after user file removed' } else { Bad "prefix still has files: $($left2.Count)" }
}
finally {
    Remove-Item Env:MAN_INNO_ENV_KEY -ErrorAction SilentlyContinue
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path 'HKCU:\Software\ManLangD61InnoUpgrade') { Remove-Item -Path 'HKCU:\Software\ManLangD61InnoUpgrade' -Recurse -Force -ErrorAction SilentlyContinue }
    # Remove test residue if a run failed mid-way: uninstall entry pointing into this temp dir, and
    # a Start Menu group we created (only when it did not exist before the test).
    foreach ($k in @(Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue)) {
        $loc = (Get-ItemProperty -Path $k.PSPath -Name InstallLocation -ErrorAction SilentlyContinue).InstallLocation
        $dn = (Get-ItemProperty -Path $k.PSPath -Name DisplayName -ErrorAction SilentlyContinue).DisplayName
        if ($dn -like 'Man Language*' -and $loc -and ($loc -like "$T*")) { Remove-Item -Path $k.PSPath -Recurse -Force -ErrorAction SilentlyContinue }
    }
    if ((-not $groupBefore) -and (Test-Path -LiteralPath $group)) { Remove-Item -LiteralPath $group -Recurse -Force -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host ''
# Guard: the real candidate installer (dist\out) must be untouched by this fixture smoke.
if ($realInnoBefore) {
    $realInnoAfter = ''
    if (Test-Path -LiteralPath $realInno) { $realInnoAfter = (Get-FileHash -LiteralPath $realInno -Algorithm SHA256).Hash.ToLower() }
    if ($realInnoAfter -eq $realInnoBefore) { Ok 'real dist\out installer untouched (hash unchanged)' } else { Bad "real dist\out installer CHANGED by smoke ($realInnoBefore -> $realInnoAfter)" }
}
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
