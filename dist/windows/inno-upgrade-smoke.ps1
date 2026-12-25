# D180 (spec ch.14 s3.9.10): Inno Setup update smoke -- uninstall the old version first,
# then install the new one (no in-place overwrite, no mixed/coexisting versions).
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-upgrade-smoke.ps1
#   powershell ... -File dist\windows\inno-upgrade-smoke.ps1 -InnoIss <old inno.iss>   # old-code contrast (expected FAIL)
#   powershell ... -File dist\windows\inno-upgrade-smoke.ps1 -EvidenceDir <dir>
#
# What it does (two fixture "releases" 0.1.0 = A, 0.1.1 = B built with ISCC from
# inno.iss in a TEMP layout; real dist\stage / dist\out are never touched):
#   1. install A; user file in the install root + external project; stale unins999.* pair
#   2. update A -> B: the B setup must first run A's Inno uninstaller silently, verify the
#      old install items are cleared, then install B.  Asserts: D180 helper log markers;
#      A-only file gone, B-only installed, single unins000.exe/.dat (stale pair cleaned),
#      A manifest replaced, PATH bin once, user data/external project kept, icon/shortcuts/
#      uninstall entry now 0.1.1
#   3. downgrade B -> A: same uninstall-first flow; B-only cleaned, A-only restored
#   4. failure injection: (a) old unins000.exe truncated to 0 bytes -> B setup must abort
#      (exit != 0), no B installed, A intact; (b) old unins000.exe replaced by a non-Inno
#      exe (non-zero exit / no uninstall) -> abort, no B installed, A intact
#   5. uninstall A: product files/manifest/Start Menu/uninstall entry gone, scratch PATH
#      exactly restored, real user PATH untouched, user file + external project kept,
#      residue=0 after removing the user file
#
# NOT covered: clean Windows VM, real full installer, disk-full/power-loss during update,
# user files placed inside product dirs, portable-zip install.ps1 (out of D180 scope here).
# No claim of release readiness; GAP-35 stays OPEN.

param([string]$InnoIss = '', [string]$EvidenceDir = '', [switch]$KeepTemp, [string]$DebugDir = '')

$ErrorActionPreference = 'Stop'
$dist = $PSScriptRoot
if (-not $InnoIss) { $InnoIss = Join-Path $dist 'inno.iss' }
$repoDist = Split-Path -Parent $dist
$repo = Split-Path -Parent $repoDist
$iconSrc = Join-Path $repo 'assets\brand\man-icon\man-icon.ico'
$testKey = 'HKCU:\Software\ManLangD61InnoUpgrade\Environment'
$helperLog = Join-Path $env:TEMP 'man-lang-update.log'
$fail = 0
$evidence = [ordered]@{
    schema = 'man-inno-d180-update-smoke/v1'
    tool = 'dist/windows/inno-upgrade-smoke.ps1'
    started = (Get-Date).ToString('o')
    steps = @()
    failures = 0
}

function Ok([string]$Message) { Write-Host "PASS: $Message" }
function Bad([string]$Message) { Write-Host "FAIL: $Message" -ForegroundColor Red; $script:fail = 1 }
function Step([string]$Name, [string]$Detail) { $script:evidence.steps += [ordered]@{ step = $Name; detail = $Detail }; Write-Host ("== " + $Name + " ==") }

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

function Get-HelperLogText {
    if (Test-Path -LiteralPath $helperLog) {
        try { return [IO.File]::ReadAllText($helperLog, [Text.Encoding]::UTF8) } catch { return '' }
    }
    return ''
}
function Get-LogDelta([string]$Before) {
    $now = Get-HelperLogText
    if ($now.Length -le $Before.Length) { return '' }
    return $now.Substring($Before.Length)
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

function Get-UninsExes { return @(Get-ChildItem -LiteralPath $prefix -Force -Filter 'unins*.exe' -ErrorAction SilentlyContinue) }
function Get-UninsDats { return @(Get-ChildItem -LiteralPath $prefix -Force -Filter 'unins*.dat' -ErrorAction SilentlyContinue) }

function Assert-SingleUnins([string]$when) {
    $exes = @(Get-UninsExes)
    $dats = @(Get-UninsDats)
    if ($exes.Count -eq 1 -and $dats.Count -eq 1 -and $exes[0].Name -eq 'unins000.exe') {
        Ok "${when}: single unins (unins000.exe/.dat)"
    } else {
        Bad "${when}: expected single unins000.exe/.dat; got exe=[$((@($exes | ForEach-Object { $_.Name })) -join ',')] dat=[$((@($dats | ForEach-Object { $_.Name })) -join ',')]"
    }
    if (Test-Path -LiteralPath (Join-Path $prefix 'unins999.exe')) { Bad "${when}: stale unins999.exe left" } else { Ok "${when}: stale unins999.exe gone" }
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
    if ($null -ne $llvmEntry -and $llvmEntry.sha256 -eq (Get-FileSha (Join-Path $prefix 'lib\man\llvm\bin\fake-llvm.txt'))) { Ok "${when}: manifest nested llvm hash matches" } else { Bad "${when}: manifest nested llvm hash mismatch" }
    if ((Get-ManifestVersion) -eq $wantVer) { Ok "${when}: install-manifest version=$wantVer" } else { Bad "${when}: install-manifest version=$(Get-ManifestVersion)" }
    $mi = Join-Path $prefix 'man.ico'
    if ((Test-Path -LiteralPath $mi) -and ((Get-FileSha $mi) -eq $iconHash)) { Ok "${when}: man.ico present (canonical D153 hash)" } else { Bad "${when}: man.ico missing/wrong" }
    $miEntry = @($man.files) | Where-Object { $_.path -eq 'man.ico' } | Select-Object -First 1
    if ($null -ne $miEntry -and $miEntry.sha256 -eq $iconHash) { Ok "${when}: install-manifest lists man.ico" } else { Bad "${when}: install-manifest man.ico mismatch" }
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
    Assert-SingleUnins $when
}

$iscc = Find-Iscc
if ($null -eq $iscc) {
    Write-Host 'SKIP: Inno Setup (ISCC.exe) is not installed; cannot compile inno.iss'
    exit 0
}

$T = Join-Path $env:TEMP ('d61-inno-d180-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
Write-Host ("TEMP=" + $T)
$layout = Join-Path $T 'layout'
$winDir = Join-Path $layout 'windows'
$outDir = Join-Path $layout 'out'
$stgCopy = Join-Path $layout 'stage'
New-Item -ItemType Directory -Path $winDir, $outDir -Force | Out-Null
Copy-Item -LiteralPath $InnoIss -Destination (Join-Path $winDir 'inno.iss') -Force
Copy-Item -LiteralPath (Join-Path $repoDist 'windows\manifest-helper.ps1') -Destination $winDir -Force
Copy-Item -LiteralPath (Join-Path $repoDist 'windows\update-helper.ps1') -Destination $winDir -Force
Copy-Item -LiteralPath (Join-Path (Split-Path -Parent $repoDist) 'LICENSE') -Destination (Join-Path $T 'LICENSE') -Force
if (-not (Test-Path -LiteralPath $iconSrc)) { throw "canonical Man icon missing: $iconSrc (D153)" }
$iconHash = Get-FileSha $iconSrc
New-Item -ItemType Directory -Path (Join-Path $T 'assets\brand\man-icon') -Force | Out-Null
Copy-Item -LiteralPath $iconSrc -Destination (Join-Path $T 'assets\brand\man-icon\man-icon.ico') -Force
$iss = Join-Path $winDir 'inno.iss'
$prefix = Join-Path $T 'ManTest'
$group = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Man Language'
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
    Step '0. compile two fixture installers (0.1.0=A, 0.1.1=B; TEMP layout)' "iss=$InnoIss"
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
    if (Test-Path -LiteralPath $helperLog) { Remove-Item -LiteralPath $helperLog -Force -ErrorAction SilentlyContinue }

    $commonArgs = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=`"$prefix`" /MERGETASKS=addtopath"

    Step '1. install A (0.1.0)' ''
    $code = Invoke-Exe $setupA "$commonArgs /LOG=$(Join-Path $T 'setupA.log')"
    if ($code -eq 0) { Ok 'installer A exit 0' } else { Bad "installer A exit $code" }
    if ((Get-Raw 'README.md') -eq 'A readme') { Ok 'README=A' } else { Bad 'README != A' }
    if ((Get-Raw 'bin\lanc.exe') -eq 'MZ A exe') { Ok 'bin/lanc.exe=A' } else { Bad 'lanc != A' }
    if ((Get-Raw 'targets\A-only.txt') -eq 'only-0.1.0') { Ok 'targets/A-only present' } else { Bad 'targets/A-only missing' }
    if ((Get-Raw 'lib\man\llvm\bin\fake-llvm.txt') -eq 'llvm-0.1.0') { Ok 'nested llvm payload=0.1.0' } else { Bad 'nested llvm payload missing' }
    if (Test-Path -LiteralPath (Join-Path $prefix 'man.ico')) { Ok 'man.ico installed' } else { Bad 'man.ico missing' }
    if ((Get-ManifestVersion) -eq '0.1.0') { Ok 'install-manifest version=0.1.0' } else { Bad "manifest version=$(Get-ManifestVersion)" }
    if ((Get-PathBinCount) -eq 1) { Ok 'PATH has bin once' } else { Bad "PATH bin count=$(Get-PathBinCount)" }
    if (Test-Path -LiteralPath $group) { Ok 'Start Menu group created' } else { Bad 'Start Menu group missing' }
    $dn = Get-UninstallDisplayName
    if ($null -ne $dn -and $dn -like '*0.1.0*' -and $dn -ne $uninstBefore) { Ok "uninstall entry created ($dn)" } else { Bad "uninstall entry wrong ($dn)" }
    Assert-SingleUnins 'after install A'
    Set-Content -LiteralPath (Join-Path $prefix 'my-notes.txt') -Value 'user notes' -Encoding ASCII
    New-Item -ItemType Directory -Path (Join-Path $T 'proj') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $T 'proj\p.man') -Value 'fn main() i64 { return 7 }' -Encoding ASCII
    # B04-style stale Inno uninstaller pair next to the valid A uninstaller.
    Set-Content -LiteralPath (Join-Path $prefix 'unins999.exe') -Value 'stale' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $prefix 'unins999.dat') -Value 'stale' -Encoding ASCII

    Step '2. update A -> B (uninstall old A first, then install B)' ''
    $logBefore = Get-HelperLogText
    $code = Invoke-Exe $setupB "$commonArgs /LOG=$(Join-Path $T 'setupB.log')"
    if ($code -eq 0) { Ok 'update installer exit 0' } else { Bad "update installer exit $code" }
    $delta = Get-LogDelta $logBefore
    if ($delta -match 'D180 uninstalling old version at') { Ok 'update log: old uninstaller was invoked' } else { Bad 'update log: no D180 old-uninstall marker' }
    if ($delta -match 'old uninstaller exit code: 0') { Ok 'update log: old uninstaller exit 0' } else { Bad 'update log: old uninstaller exit not 0' }
    if ($delta -match 'D180 old install cleared') { Ok 'update log: old install verified cleared' } else { Bad 'update log: old install cleared marker missing' }
    if ($delta -match 'D180 RESULT: OK') { Ok 'update log: D180 RESULT OK' } else { Bad 'update log: D180 RESULT OK missing' }
    $setupLogB = Join-Path $T 'setupB.log'
    if ((Test-Path -LiteralPath $setupLogB) -and ((Get-Content -LiteralPath $setupLogB -Raw) -match 'D180 update helper exit code 0')) { Ok 'setup log: helper exit code 0' } else { Bad 'setup log: helper exit code 0 missing' }
    Assert-Common 'after update A->B' '0.1.1' 'B readme' 'MZ B exe' 'B-only.txt' 'A-only.txt'

    Step '3. downgrade B -> A (uninstall old B first, then install A)' ''
    $logBefore = Get-HelperLogText
    $code = Invoke-Exe $setupA "$commonArgs /LOG=$(Join-Path $T 'rollback.log')"
    if ($code -eq 0) { Ok 'downgrade installer exit 0' } else { Bad "downgrade installer exit $code" }
    $delta = Get-LogDelta $logBefore
    if ($delta -match 'D180 uninstalling old version at') { Ok 'downgrade log: old uninstaller invoked' } else { Bad 'downgrade log: old uninstaller marker missing' }
    if ($delta -match 'D180 RESULT: OK') { Ok 'downgrade log: D180 RESULT OK' } else { Bad 'downgrade log: D180 RESULT OK missing' }
    Assert-Common 'after downgrade B->A' '0.1.0' 'A readme' 'MZ A exe' 'A-only.txt' 'B-only.txt'

    Step '4a. failure injection: old uninstaller unusable (0 bytes) -> update aborts' ''
    $uninsPath = Join-Path $prefix 'unins000.exe'
    $uninsBackup = Join-Path $T 'unins000.exe.bak'
    Copy-Item -LiteralPath $uninsPath -Destination $uninsBackup -Force
    [IO.File]::WriteAllBytes($uninsPath, [byte[]]@())
    $logBefore = Get-HelperLogText
    $code = Invoke-Exe $setupB "$commonArgs /LOG=$(Join-Path $T 'abort0.log')"
    if ($code -ne 0) { Ok "unusable old uninstaller: update aborted (exit $code)" } else { Bad 'unusable old uninstaller: update unexpectedly succeeded' }
    $delta = Get-LogDelta $logBefore
    if ($delta -match 'D180 RESULT: ABORT \(2\)') { Ok 'abort log: D180 ABORT (2)' } else { Bad 'abort log: D180 ABORT (2) missing' }
    if ($delta -match 'no usable Inno uninstaller|old uninstaller failed|not cleared') { Ok 'abort log: reason present' } else { Bad 'abort log: reason missing' }
    if ((Get-Raw 'README.md') -eq 'A readme' -and (Get-Raw 'bin\lanc.exe') -eq 'MZ A exe') { Ok 'abort: A product files intact' } else { Bad 'abort: A product files changed' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'targets\B-only.txt'))) { Ok 'abort: B-only not installed' } else { Bad 'abort: B-only leaked' }
    if ((Get-ManifestVersion) -eq '0.1.0') { Ok 'abort: manifest still A (0.1.0)' } else { Bad "abort: manifest changed ($(Get-ManifestVersion))" }
    if ((Get-Raw 'my-notes.txt') -eq 'user notes') { Ok 'abort: user file kept' } else { Bad 'abort: user file lost' }
    if ((Get-PathBinCount) -eq 1) { Ok 'abort: PATH bin still once' } else { Bad 'abort: PATH bin count changed' }
    if ((Get-Content -LiteralPath (Join-Path $T 'proj\p.man') -Raw).Trim() -eq 'fn main() i64 { return 7 }') { Ok 'abort: external project kept' } else { Bad 'abort: external project changed' }
    Copy-Item -LiteralPath $uninsBackup -Destination $uninsPath -Force

    Step '4b. failure injection: old uninstaller replaced by non-Inno exe -> update aborts' ''
    $whereExe = Join-Path $env:SystemRoot 'System32\where.exe'
    Copy-Item -LiteralPath $whereExe -Destination $uninsPath -Force
    $logBefore = Get-HelperLogText
    $code = Invoke-Exe $setupB "$commonArgs /LOG=$(Join-Path $T 'abort1.log')"
    if ($code -ne 0) { Ok "non-Inno old uninstaller: update aborted (exit $code)" } else { Bad 'non-Inno old uninstaller: update unexpectedly succeeded' }
    $delta = Get-LogDelta $logBefore
    if ($delta -match 'D180 RESULT: ABORT \(2\)') { Ok 'abort2 log: D180 ABORT (2)' } else { Bad 'abort2 log: D180 ABORT (2) missing' }
    if ((Get-Raw 'README.md') -eq 'A readme' -and (Get-Raw 'bin\lanc.exe') -eq 'MZ A exe') { Ok 'abort2: A product files intact' } else { Bad 'abort2: A product files changed' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'targets\B-only.txt'))) { Ok 'abort2: B-only not installed' } else { Bad 'abort2: B-only leaked' }
    if ((Get-ManifestVersion) -eq '0.1.0') { Ok 'abort2: manifest still A (0.1.0)' } else { Bad "abort2: manifest changed ($(Get-ManifestVersion))" }
    if ((Get-Raw 'my-notes.txt') -eq 'user notes') { Ok 'abort2: user file kept' } else { Bad 'abort2: user file lost' }
    Copy-Item -LiteralPath $uninsBackup -Destination $uninsPath -Force

    Step '5. uninstall A (data kept, PATH restored, no residue)' ''
    if (-not (Test-Path -LiteralPath $uninsPath)) { Bad 'unins000.exe missing' } else {
        $code = Invoke-Exe $uninsPath '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
        if ($code -eq 0) { Ok 'uninstaller exit 0' } else { Bad "uninstaller exit $code" }
    }
    Start-Sleep -Milliseconds 1000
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
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'unins000.dat'))) { Ok 'unins000.dat removed' } else { Bad 'unins000.dat left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'unins999.exe'))) { Ok 'unins999.exe removed' } else { Bad 'unins999.exe left' }
    $left = @(Get-ChildItem -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue)
    if ($left.Count -eq 1 -and $left[0].Name -eq 'my-notes.txt') { Ok 'only user file remains (residue=0 product files)' } else { Bad "residue after uninstall: $((@($left | ForEach-Object { $_.FullName.Substring($prefix.Length) }) -join ', '))" }
    Remove-Item -LiteralPath (Join-Path $prefix 'my-notes.txt') -Force -ErrorAction SilentlyContinue
    $left2 = @(Get-ChildItem -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue)
    if ($left2.Count -eq 0) { Ok 'prefix has zero files after user file removed' } else { Bad "prefix still has files: $($left2.Count)" }
    Step '6. update from a different old root (registry detection): A at alt dir -> B at target' ''
    $alt = Join-Path $T 'ManAlt'
    $code = Invoke-Exe $setupA "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=`"$alt`" /MERGETASKS=addtopath /LOG=$(Join-Path $T 'altA.log')"
    if ($code -eq 0 -and (Test-Path -LiteralPath (Join-Path $alt 'bin\lanc.exe')) -and (Test-Path -LiteralPath (Join-Path $alt 'install-manifest.json'))) { Ok 'cross-root: A installed at alt dir (0.1.0)' } else { Bad "cross-root: A alt install failed (exit $code)" }
    Set-Content -LiteralPath (Join-Path $alt 'my-notes-alt.txt') -Value 'alt notes' -Encoding ASCII
    # New target is the default smoke prefix; the old version is only discoverable via registry.
    $logBefore = Get-HelperLogText
    $code = Invoke-Exe $setupB "$commonArgs /LOG=$(Join-Path $T 'crossdir.log')"
    if ($code -eq 0) { Ok 'cross-root: update installer exit 0' } else { Bad "cross-root: update installer exit $code" }
    $delta = Get-LogDelta $logBefore
    if ($delta -match 'D180 valid old roots.*ManAlt') { Ok 'cross-root: registry old root (alt) detected' } else { Bad 'cross-root: old alt root not detected' }
    if ($delta -match 'D180 uninstalling old version at') { Ok 'cross-root: old uninstaller invoked' } else { Bad 'cross-root: old uninstaller not invoked' }
    if (-not (Test-Path -LiteralPath (Join-Path $alt 'bin\lanc.exe')) -and -not (Test-Path -LiteralPath (Join-Path $alt 'install-manifest.json')) -and -not (Test-Path -LiteralPath (Join-Path $alt 'targets\A-only.txt')) -and -not (Test-Path -LiteralPath (Join-Path $alt 'unins000.exe'))) { Ok 'cross-root: old alt product files/manifest/unins cleared' } else { Bad 'cross-root: old alt product residue remains' }
    if ((Test-Path -LiteralPath (Join-Path $alt 'my-notes-alt.txt')) -and ((Get-Content -LiteralPath (Join-Path $alt 'my-notes-alt.txt') -Raw).Trim() -eq 'alt notes')) { Ok 'cross-root: alt user file kept' } else { Bad 'cross-root: alt user file lost' }
    if ((Get-Raw 'README.md') -eq 'B readme' -and (Get-Raw 'bin\lanc.exe') -eq 'MZ B exe' -and (Get-ManifestVersion) -eq '0.1.1') { Ok 'cross-root: B installed at target' } else { Bad 'cross-root: B not installed at target' }
    Assert-SingleUnins 'cross-root after update'
    $tp = Get-TestPath
    $altBin = (Join-Path $alt 'bin').TrimEnd('\')
    $newBin = (Join-Path $prefix 'bin').TrimEnd('\')
    $altHits = @(($tp -split ';') | Where-Object { $_.Trim().TrimEnd('\') -ieq $altBin }).Count
    $newHits = @(($tp -split ';') | Where-Object { $_.Trim().TrimEnd('\') -ieq $newBin }).Count
    if ($altHits -eq 0 -and $newHits -eq 1) { Ok 'cross-root: PATH has only new bin (old alt bin removed)' } else { Bad "cross-root: PATH alt=$altHits new=$newHits ($tp)" }
    $dn = Get-UninstallDisplayName
    if ($null -ne $dn -and $dn -like '*0.1.1*') { Ok "cross-root: uninstall entry -> $dn" } else { Bad "cross-root: uninstall entry wrong ($dn)" }
    $unins = Join-Path $prefix 'unins000.exe'
    $code = Invoke-Exe $unins '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
    if ($code -eq 0) { Ok 'cross-root: final uninstall exit 0' } else { Bad "cross-root: final uninstall exit $code" }
    Start-Sleep -Milliseconds 1000
    if ((Get-TestPath) -eq 'C:\Existing' -and $null -eq (Get-UninstallDisplayName) -and -not (Test-Path -LiteralPath $group)) { Ok 'cross-root: uninstall left no PATH/registry/Start Menu residue' } else { Bad 'cross-root: uninstall residue remains' }
    Remove-Item -LiteralPath (Join-Path $alt 'my-notes-alt.txt') -Force -ErrorAction SilentlyContinue
    $altLeft = @(Get-ChildItem -LiteralPath $alt -Recurse -Force -ErrorAction SilentlyContinue)
    if ($altLeft.Count -eq 0) { Ok 'cross-root: alt prefix has no residue after user file removed' } else { Bad "cross-root: alt prefix residue: $((@($altLeft | ForEach-Object { $_.FullName.Substring($alt.Length) }) -join ', '))" }
    $evidence.helper_log = Join-Path $T 'helper.log'
    Copy-Item -LiteralPath $helperLog -Destination (Join-Path $T 'helper.log') -Force -ErrorAction SilentlyContinue
    foreach ($lf in @('setupA.log', 'setupB.log', 'rollback.log', 'abort0.log', 'abort1.log', 'helper.log')) {
        $srcLog = Join-Path $T $lf
        if ((Test-Path -LiteralPath $srcLog) -and $EvidenceDir) {
            New-Item -ItemType Directory -Path $EvidenceDir -Force | Out-Null
            Copy-Item -LiteralPath $srcLog -Destination (Join-Path $EvidenceDir ($lf + '.txt')) -Force -ErrorAction SilentlyContinue
        }
    }
}
finally {
    Remove-Item Env:MAN_INNO_ENV_KEY -ErrorAction SilentlyContinue
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path 'HKCU:\Software\ManLangD61InnoUpgrade') { Remove-Item -Path 'HKCU:\Software\ManLangD61InnoUpgrade' -Recurse -Force -ErrorAction SilentlyContinue }
    foreach ($k in @(Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue)) {
        $loc = (Get-ItemProperty -Path $k.PSPath -Name InstallLocation -ErrorAction SilentlyContinue).InstallLocation
        $dn = (Get-ItemProperty -Path $k.PSPath -Name DisplayName -ErrorAction SilentlyContinue).DisplayName
        if ($dn -like 'Man Language*' -and $loc -and ($loc -like "$T*")) { Remove-Item -Path $k.PSPath -Recurse -Force -ErrorAction SilentlyContinue }
    }
    if ((-not $groupBefore) -and (Test-Path -LiteralPath $group)) { Remove-Item -LiteralPath $group -Recurse -Force -ErrorAction SilentlyContinue }
    if ($DebugDir) {
        New-Item -ItemType Directory -Path $DebugDir -Force | Out-Null
        foreach ($f in @(Get-ChildItem -LiteralPath $T -Filter '*.log' -ErrorAction SilentlyContinue)) { Copy-Item -LiteralPath $f.FullName -Destination $DebugDir -Force -ErrorAction SilentlyContinue }
        if (Test-Path -LiteralPath $helperLog) { Copy-Item -LiteralPath $helperLog -Destination (Join-Path $DebugDir 'helper.log') -Force -ErrorAction SilentlyContinue }
    }
    if (-not $KeepTemp) { Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue }
}

Write-Host ''
if ($realInnoBefore) {
    $realInnoAfter = ''
    if (Test-Path -LiteralPath $realInno) { $realInnoAfter = (Get-FileHash -LiteralPath $realInno -Algorithm SHA256).Hash.ToLower() }
    if ($realInnoAfter -eq $realInnoBefore) { Ok 'real dist\out installer untouched (hash unchanged)' } else { Bad "real dist\out installer CHANGED by smoke ($realInnoBefore -> $realInnoAfter)" }
}
$evidence.finished = (Get-Date).ToString('o')
$evidence.failures = $fail
$evidence.result = if ($fail -eq 0) { 'ALL PASS' } else { 'SOME FAILED' }
if ($EvidenceDir) {
    New-Item -ItemType Directory -Path $EvidenceDir -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $EvidenceDir 'summary.json'), ($evidence | ConvertTo-Json -Depth 8), (New-Object System.Text.UTF8Encoding($false)))
}
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
