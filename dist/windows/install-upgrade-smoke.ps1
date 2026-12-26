# D180 (spec ch.14 s3.9.10; GAP-35) + F-02: Windows portable installer update smoke.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-upgrade-smoke.ps1
#   powershell ... -InstallSrc <other install.ps1>      # old installer for fail-before-fix (F2P) evidence
#   powershell ... -EvidenceDir <dir> [-KeepTemp]      # copy raw invocation/summary evidence
#
# D180 update = uninstall old version first -> verify old install items cleared -> install new;
# in-place overwrite / old+new coexistence forbidden; old-uninstall failure/residual -> abort,
# restore old, install no new; user files/projects kept; -ModifyPath preserved; single manifest.
#
# Covers (TEMP fixtures; never touches a real install or real user PATH):
#   1. fresh install A (v9.9.8) with -ModifyPath; user file + external project
#   2. D180 default update A->B (no -Force/-ModifyPath): backup -> old uninstall -> verified
#      cleared -> install B; log order markers; old-only removed; B-only installed; single
#      manifest; PATH once; previous -ModifyPath entry preserved; user file/project kept
#   3. D180 -Update downgrade B->A; 3b. -Force compatibility update A->B; 3c. default B->A
#   4. fail-closed preflight (corrupt hash / non-PE / invalid manifest / missing file /
#      escaping path) under the default D180 update: existing A untouched
#   4f. -Update on a fresh prefix refused; no-manifest existing refused (not a valid old version)
#   4g. corrupt installed install-manifest.json: uninstall + default update refuse; A intact
#   4h. old-uninstall failure injection (old manifest-listed file replaced by a directory):
#       update aborts, restores A, installs no B (no overwrite)
#   4i. mid-copy failure (B-only path blocked by a directory): old uninstalled first, new copy
#       fails -> rollback restores A; user file kept; PATH once
#   4j. rollback PATH hygiene: old install had no PATH entry; failed
#       update with -ModifyPath leaves PATH exactly as before (no bin entry leaked). Note: the
#       injected failure occurs before the new PATH entry is added; direct removal of a PATH
#       entry added by a failed attempt is code-reviewed, not separately fault-injected.
#   5. uninstall after rollback: product files gone; user file/external project kept; PATH
#      restored; residue = user file only; second uninstall no-op
#   6. recovery: reinstall A; uninstall; third uninstall no-op
#
# NOT covered: clean Windows VM, real full zip/installer, Inno/tar/deb/rpm, power-loss/disk-full,
# running lanc.exe, editor Gate-E. GAP-35 remains OPEN; no "supported/accepted" claim.
param(
    [string]$InstallSrc = '',
    [string]$EvidenceDir = '',
    [switch]$KeepTemp
)

$ErrorActionPreference = 'Stop'
if (-not $InstallSrc) { $InstallSrc = Join-Path $PSScriptRoot 'install.ps1' }
if (-not (Test-Path -LiteralPath $InstallSrc)) { throw "install.ps1 not found: $InstallSrc" }

$startedAt = (Get-Date).ToString('o')
$T = Join-Path $env:TEMP ("d180-portable-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$prefix = Join-Path $T 'prefix'
$testKey = 'HKCU:\Software\ManLangD180Portable\Env'
$testKey2 = 'HKCU:\Software\ManLangD180Portable\Env2'
$script:pass = 0
$script:fail = 0
$script:steps = @()
$script:InstallSrc = $InstallSrc

function Ok([string]$Message) { $script:pass++; Write-Host "PASS: $Message" }
function Bad([string]$Message) { $script:fail++; Write-Host "FAIL: $Message" -ForegroundColor Red }
function Step([string]$Name) { $script:steps += $Name; Write-Host "== $Name ==" }

function Get-PathValue([string]$Key = $testKey) {
    $item = Get-ItemProperty -Path $Key -Name Path -ErrorAction SilentlyContinue
    if ($null -eq $item -or $null -eq $item.Path) { return $null }
    return [string]$item.Path
}

function Get-TestPath { return (Get-PathValue $testKey) }

function Run-Installer([string[]]$CliArgs, [string]$UsePrefix = $prefix) {
    $outFile = Join-Path $T 'install.out'
    $errFile = Join-Path $T 'install.err'
    Remove-Item -LiteralPath $outFile, $errFile -Force -ErrorAction SilentlyContinue
    $cliArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script:InstallSrc, '-Prefix', $UsePrefix) + $CliArgs
    $p = Start-Process -FilePath 'powershell' -ArgumentList $cliArgs -Wait -PassThru -NoNewWindow `
        -RedirectStandardOutput $outFile -RedirectStandardError $errFile
    $text = ''
    if (Test-Path -LiteralPath $outFile) { $text += [IO.File]::ReadAllText($outFile) }
    if (Test-Path -LiteralPath $errFile) { $text += [IO.File]::ReadAllText($errFile) }
    $entry = "### $(Get-Date -Format 'HH:mm:ss') exit=$($p.ExitCode) prefix=$UsePrefix args=$($CliArgs -join ' ')`n$text`n"
    Add-Content -LiteralPath (Join-Path $T 'installer.log') -Value $entry -Encoding UTF8
    return @{ code = $p.ExitCode; out = $text }
}

function Run-Stage([string]$stage, [string[]]$CliArgs, [string]$UsePrefix = $prefix) {
    $prev = $script:InstallSrc
    $script:InstallSrc = Join-Path $stage 'install.ps1'
    $res = Run-Installer $CliArgs $UsePrefix
    $script:InstallSrc = $prev
    return $res
}

function Get-FileSha([string]$path) {
    return (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLower()
}

function New-Stage([string]$dir, [string]$version, [string]$lancText, [string]$readme, [hashtable]$extra) {
    if (Test-Path -LiteralPath $dir) { Remove-Item -LiteralPath $dir -Recurse -Force }
    New-Item -ItemType Directory -Path (Join-Path $dir 'bin') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $dir 'lib\man\llvm\bin') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $dir 'bin\lanc.exe') -Value $lancText -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dir 'README.md') -Value $readme -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dir 'mans.toml') -Value 'name = "x"' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dir 'LICENSE') -Value 'MITNC-1.0 fixture' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dir 'mans.lock') -Value '{"version":1}' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $dir 'lib\man\llvm\bin\fake-llvm.txt') -Value ("llvm-" + $version) -Encoding ASCII
    if ($extra) {
        foreach ($k in $extra.Keys) {
            $full = Join-Path $dir ($k -replace '/', '\')
            $parent = Split-Path -Parent $full
            if ($parent -and -not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Path $parent -Force | Out-Null }
            Set-Content -LiteralPath $full -Value $extra[$k] -Encoding ASCII
        }
    }
    $fx = @()
    foreach ($f in @(Get-ChildItem -LiteralPath $dir -Recurse -File | Sort-Object FullName)) {
        $rel = $f.FullName.Substring($dir.Length + 1).Replace('\', '/')
        if ($rel -eq 'manifest.json' -or $rel -eq 'install.ps1') { continue }
        $fx += [ordered]@{ path = $rel; bytes = $f.Length; sha256 = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLower() }
    }
    $man = [ordered]@{ schema = 1; product = 'man-lang'; version = $version; commit = 'fixture'; files = $fx } | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText((Join-Path $dir 'manifest.json'), $man, (New-Object System.Text.UTF8Encoding($false)))
}

function Add-ManifestEntry([string]$dir, [string]$path, [string]$sha) {
    $mp = Join-Path $dir 'manifest.json'
    $m = [IO.File]::ReadAllText($mp, [Text.Encoding]::UTF8) | ConvertFrom-Json
    $m.files = @($m.files) + [pscustomobject]@{ path = $path; bytes = 1; sha256 = $sha }
    $json = $m | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText($mp, $json, (New-Object System.Text.UTF8Encoding($false)))
}

function Get-InstalledManifest([string]$UsePrefix = $prefix) {
    $mp = Join-Path $UsePrefix 'install-manifest.json'
    if (-not (Test-Path -LiteralPath $mp)) { return $null }
    try { return ([IO.File]::ReadAllText($mp, [Text.Encoding]::UTF8) | ConvertFrom-Json) } catch { return $null }
}

function Get-InstalledVersion([string]$UsePrefix = $prefix) {
    $mp = Join-Path $UsePrefix 'manifest.json'
    if (-not (Test-Path -LiteralPath $mp)) { return '' }
    try { return [string](([IO.File]::ReadAllText($mp, [Text.Encoding]::UTF8) | ConvertFrom-Json).version) } catch { return '' }
}

function Get-Value([string]$rel, [string]$UsePrefix = $prefix) {
    $p = Join-Path $UsePrefix ($rel -replace '/', '\')
    if (-not (Test-Path -LiteralPath $p)) { return $null }
    return ([IO.File]::ReadAllText($p)).Trim()
}

function Get-InstalledManifestProblems([string]$UsePrefix = $prefix) {
    $m = Get-InstalledManifest $UsePrefix
    if ($null -eq $m) { return @('no-install-manifest') }
    $bad = @()
    foreach ($f in @($m.files)) {
        $p = Join-Path $UsePrefix (([string]$f.path) -replace '/', '\')
        if (-not (Test-Path -LiteralPath $p -PathType Leaf)) { $bad += "missing-or-not-file:$($f.path)"; continue }
        if ((Get-FileSha $p) -ne ([string]$f.sha256).ToLower()) { $bad += "hash:$($f.path)" }
    }
    return @($bad)
}

function Get-PathBinCount([string]$UsePrefix = $prefix, [string]$Key = $testKey) {
    $up = Get-PathValue $Key
    if ($null -eq $up) { return 0 }
    $entries = @($up -split ';' | Where-Object { $_ -ne '' })
    $want = Join-Path $UsePrefix 'bin'
    return @($entries | Where-Object { $_.TrimEnd('\') -ieq $want.TrimEnd('\') }).Count
}

function Test-PathOnce([string]$UsePrefix = $prefix, [string]$Key = $testKey) {
    return ((Get-PathBinCount $UsePrefix $Key) -eq 1)
}

function Get-ManifestCount([string]$UsePrefix = $prefix) {
    return @(Get-ChildItem -LiteralPath $UsePrefix -Recurse -Force -File -Filter 'install-manifest.json' -ErrorAction SilentlyContinue).Count
}

function Get-UpdateMarkers([string]$Out) {
    return @{
        backup = ($Out -match 'update: backed up previous install')
        old_cleared = ($Out -match 'update: old install uninstalled and verified cleared')
        preserved = ($Out -match 'update: preserved previous -ModifyPath entry')
        report = ($Out -match 'update: previous version uninstalled and verified cleared before installing this version \(D180\)')
        clear_before_report = ($Out -match '(?s)update: old install uninstalled and verified cleared.*update: previous version uninstalled and verified cleared before installing this version')
        report_before_installed = ($Out -match '(?s)update: previous version uninstalled and verified cleared before installing this version.*installed:')
    }
}

function Assert-A-Intact([string]$when, [string]$UsePrefix = $prefix, [string]$Key = $testKey) {
    $v = Get-InstalledVersion $UsePrefix
    if ($v -eq '9.9.8') { Ok "${when}: existing install still v9.9.8 (manifest untouched)" } else { Bad "${when}: existing version=$v (expected 9.9.8)" }
    if ((Get-Value 'README.md' $UsePrefix) -eq 'A readme') { Ok "${when}: README still A" } else { Bad "${when}: README changed" }
    if ((Get-Value 'bin\lanc.exe' $UsePrefix) -eq 'MZ A exe') { Ok "${when}: bin/lanc.exe still A" } else { Bad "${when}: bin/lanc.exe changed" }
    if ((Get-Value 'lib\man\llvm\bin\fake-llvm.txt' $UsePrefix) -eq 'llvm-9.9.8') { Ok "${when}: nested llvm payload still A" } else { Bad "${when}: nested payload changed" }
    if ((Get-Value 'A-only.txt' $UsePrefix) -eq 'onlyA') { Ok "${when}: A-only file kept" } else { Bad "${when}: A-only file lost" }
    if (-not (Test-Path -LiteralPath (Join-Path $UsePrefix 'B-only.txt'))) { Ok "${when}: no B-only file leaked" } else { Bad "${when}: B-only file leaked" }
    $probs = @(Get-InstalledManifestProblems $UsePrefix)
    if ($probs.Count -eq 0) { Ok "${when}: installed manifest files all hash-match" } else { Bad "${when}: manifest problems: $($probs -join ', ')" }
    if ((Get-PathBinCount $UsePrefix $Key) -eq 1) { Ok "${when}: PATH has bin exactly once" } else { Bad "${when}: PATH wrong: $(Get-PathValue $Key)" }
}

try {
    $stageA = Join-Path $T 'stageA'
    $stageB = Join-Path $T 'stageB'
    New-Stage $stageA '9.9.8' 'MZ A exe' 'A readme' @{ 'A-only.txt' = 'onlyA'; 'sub\data\nested.txt' = 'nested-A' }
    New-Stage $stageB '9.9.9' 'MZ B exe' 'B readme' @{ 'B-only.txt' = 'onlyB'; 'z-conflict.txt' = 'z'; 'sub\data\nested.txt' = 'nested-B' }
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageA 'install.ps1') -Force
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageB 'install.ps1') -Force

    foreach ($k in @($testKey, $testKey2)) {
        if (Test-Path $k) { Remove-Item -Path $k -Recurse -Force }
        New-Item -Path $k -Force | Out-Null
        Set-ItemProperty -Path $k -Name Path -Value 'C:\Existing'
    }
    $env:MAN_INSTALL_PATH_KEY = $testKey

    Step '1. fresh install A (v9.9.8) with -ModifyPath'
    $r = Run-Stage $stageA @('-ModifyPath')
    if ($r.code -eq 0) { Ok 'install A exit 0' } else { Bad "install A failed: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.8') { Ok 'manifest version 9.9.8' } else { Bad "version=$(Get-InstalledVersion)" }
    if ((Get-Value 'lib\man\llvm\bin\fake-llvm.txt') -eq 'llvm-9.9.8') { Ok 'nested payload copied (manifest-driven)' } else { Bad 'nested payload missing' }
    if ((Get-Value 'sub\data\nested.txt') -eq 'nested-A') { Ok 'deep nested payload copied' } else { Bad 'deep nested payload missing' }
    if ((Get-Value 'A-only.txt') -eq 'onlyA') { Ok 'A-only installed' } else { Bad 'A-only missing' }
    $probs = @(Get-InstalledManifestProblems)
    if ($probs.Count -eq 0) { Ok 'installed manifest files all hash-match' } else { Bad "manifest problems: $($probs -join ', ')" }
    if (Test-PathOnce) { Ok 'PATH has bin exactly once' } else { Bad "PATH: $(Get-TestPath)" }
    if ((Get-ManifestCount) -eq 1) { Ok 'single install-manifest.json' } else { Bad "manifest count=$(Get-ManifestCount)" }
    Set-Content -LiteralPath (Join-Path $prefix 'my-notes.txt') -Value 'user notes' -Encoding ASCII
    New-Item -ItemType Directory -Path (Join-Path $T 'proj') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $T 'proj\p.man') -Value 'fn main() i64 { return 7 }' -Encoding ASCII

    Step '2. D180 default update A->B (no -Force/-ModifyPath): old uninstall first, verify cleared, install B'
    $r = Run-Stage $stageB @()
    if ($r.code -eq 0) { Ok 'default update A->B exit 0' } else { Bad "default update failed: $($r.out)" }
    $mk = Get-UpdateMarkers $r.out
    foreach ($k in @('backup', 'old_cleared', 'preserved', 'report', 'clear_before_report', 'report_before_installed')) {
        if ($mk[$k]) { Ok "D180 marker/order: $k" } else { Bad "D180 marker/order missing: $k" }
    }
    if ((Get-InstalledVersion) -eq '9.9.9') { Ok 'version 9.9.9' } else { Bad "version=$(Get-InstalledVersion)" }
    if ((Get-Value 'README.md') -eq 'B readme') { Ok 'README=B' } else { Bad 'README not replaced' }
    if ((Get-Value 'lib\man\llvm\bin\fake-llvm.txt') -eq 'llvm-9.9.9') { Ok 'nested payload=B' } else { Bad 'nested payload not replaced' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'A-only.txt'))) { Ok 'A-only file removed on update' } else { Bad 'A-only file left' }
    if ((Get-Value 'B-only.txt') -eq 'onlyB') { Ok 'B-only file installed' } else { Bad 'B-only missing' }
    if ((Get-Value 'z-conflict.txt') -eq 'z') { Ok 'z-conflict.txt installed (B)' } else { Bad 'z-conflict.txt missing' }
    $probs = @(Get-InstalledManifestProblems)
    if ($probs.Count -eq 0) { Ok 'installed manifest files all hash-match' } else { Bad "manifest problems: $($probs -join ', ')" }
    if ((Get-ManifestCount) -eq 1) { Ok 'single install-manifest.json after update' } else { Bad "manifest count=$(Get-ManifestCount)" }
    $mB = Get-InstalledManifest
    if ($null -ne $mB -and @($mB.files | Where-Object { $_.path -eq 'A-only.txt' }).Count -eq 0) { Ok 'old manifest replaced (A-only not listed)' } else { Bad 'old manifest entry leaked' }
    if (Test-PathOnce) { Ok 'PATH once after update (previous -ModifyPath preserved)' } else { Bad "PATH after update: $(Get-TestPath)" }
    $peB = @($mB.path_entries) | Where-Object { $_.scope -eq 'user' } | Select-Object -First 1
    if ($null -ne $peB -and $peB.value -ieq (Join-Path $prefix 'bin')) { Ok 'new manifest records preserved PATH entry' } else { Bad 'PATH entry not recorded in new manifest' }
    if ((Get-Value 'my-notes.txt') -eq 'user notes') { Ok 'user file kept across update' } else { Bad 'user file lost' }
    if ((Get-Content -LiteralPath (Join-Path $T 'proj\p.man') -Raw).Trim() -eq 'fn main() i64 { return 7 }') { Ok 'external project untouched by update' } else { Bad 'external project changed' }

    Step '3. D180 -Update downgrade B->A (explicit entry; no -ModifyPath)'
    $r = Run-Stage $stageA @('-Update')
    if ($r.code -eq 0) { Ok '-Update B->A exit 0' } else { Bad "-Update failed: $($r.out)" }
    $mk = Get-UpdateMarkers $r.out
    if ($mk.old_cleared -and $mk.preserved -and $mk.report) { Ok '-Update: old B uninstalled/verified cleared + PATH preserved' } else { Bad "-Update markers missing: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.8') { Ok 'version back to 9.9.8' } else { Bad "version=$(Get-InstalledVersion)" }
    if ((Get-Value 'README.md') -eq 'A readme') { Ok 'README=A again' } else { Bad 'README not downgraded' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'B-only.txt'))) { Ok 'B-only removed on downgrade' } else { Bad 'B-only left' }
    if ((Get-Value 'A-only.txt') -eq 'onlyA') { Ok 'A-only restored on downgrade' } else { Bad 'A-only missing' }
    if (Test-PathOnce) { Ok 'PATH once after downgrade' } else { Bad "PATH: $(Get-TestPath)" }
    if ((Get-Value 'my-notes.txt') -eq 'user notes') { Ok 'user file kept across downgrade' } else { Bad 'user file lost' }

    Step '3b. D180 -Force compatibility update A->B'
    $r = Run-Stage $stageB @('-Force')
    if ($r.code -eq 0) { Ok '-Force A->B exit 0' } else { Bad "-Force update failed: $($r.out)" }
    $mk = Get-UpdateMarkers $r.out
    if ($mk.old_cleared -and $mk.report) { Ok '-Force uses same D180 uninstall-old-first flow' } else { Bad "-Force missing D180 markers: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.9' -and (Test-PathOnce)) { Ok '-Force update result: B + PATH once' } else { Bad '-Force update state wrong' }

    Step '3c. D180 default downgrade B->A (back to A for fault-injection steps)'
    $r = Run-Stage $stageA @()
    if ($r.code -eq 0) { Ok 'default B->A exit 0' } else { Bad "default downgrade failed: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.8' -and (Test-PathOnce)) { Ok 'default downgrade: A + PATH once' } else { Bad 'default downgrade state wrong' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'B-only.txt'))) { Ok 'B-only removed by default downgrade' } else { Bad 'B-only left after downgrade' }

    Step '4. fail-closed preflight under default D180 update: existing A untouched'
    $stageC = Join-Path $T 'stageC'
    New-Stage $stageC '9.9.7' 'MZ C exe' 'C readme' @{}
    Add-Content -LiteralPath (Join-Path $stageC 'bin\lanc.exe') -Value 'CORRUPTED' -Encoding ASCII
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageC 'install.ps1') -Force
    $r = Run-Stage $stageC @()
    if ($r.code -ne 0 -and $r.out -match 'corrupt|sha256') { Ok '4a corrupt payload refused (hash mismatch)' } else { Bad "4a corrupt payload accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after corrupt payload'

    $stageD = Join-Path $T 'stageD'
    New-Stage $stageD '9.9.7' 'not-a-pe' 'D readme' @{}
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageD 'install.ps1') -Force
    $r = Run-Stage $stageD @()
    if ($r.code -ne 0 -and $r.out -match 'PE executable|MZ') { Ok '4b non-PE lanc.exe refused' } else { Bad "4b non-PE accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after non-PE lanc'

    $stageE = Join-Path $T 'stageE'
    New-Stage $stageE '9.9.7' 'MZ E exe' 'E readme' @{}
    Set-Content -LiteralPath (Join-Path $stageE 'manifest.json') -Value '{not json' -Encoding ASCII
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageE 'install.ps1') -Force
    $r = Run-Stage $stageE @()
    if ($r.code -ne 0 -and $r.out -match 'JSON|corrupt') { Ok '4c invalid manifest refused' } else { Bad "4c invalid manifest accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after invalid manifest'

    $stageF = Join-Path $T 'stageF'
    New-Stage $stageF '9.9.7' 'MZ F exe' 'F readme' @{}
    Add-ManifestEntry $stageF 'sub/ghost.txt' ('0' * 64)
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageF 'install.ps1') -Force
    $r = Run-Stage $stageF @()
    if ($r.code -ne 0 -and $r.out -match 'missing') { Ok '4d missing listed file refused' } else { Bad "4d missing file accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after missing file'

    $stageG = Join-Path $T 'stageG'
    New-Stage $stageG '9.9.7' 'MZ G exe' 'G readme' @{}
    Add-ManifestEntry $stageG '../evil.txt' ('0' * 64)
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageG 'install.ps1') -Force
    $r = Run-Stage $stageG @()
    if ($r.code -ne 0 -and $r.out -match 'escape|absolute') { Ok '4e escaping manifest path refused' } else { Bad "4e escape accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after escaping path'

    Step '4f. -Update on fresh prefix refused; no-manifest existing refused'
    $freshPrefix = Join-Path $T 'fresh-update-prefix'
    $r = Run-Stage $stageB @('-Update') $freshPrefix
    if ($r.code -ne 0 -and $r.out -match 'no existing install') { Ok '-Update on fresh prefix refused' } else { Bad "-Update fresh: exit=$($r.code) $($r.out)" }
    if (-not (Test-Path -LiteralPath $freshPrefix)) { Ok '-Update fresh left no install' } else { Bad '-Update fresh created files' }

    $imPath = Join-Path $prefix 'install-manifest.json'
    $imBak = Join-Path $T 'install-manifest.nomanifest.bak'
    Copy-Item -LiteralPath $imPath -Destination $imBak -Force
    Remove-Item -LiteralPath $imPath -Force
    $r = Run-Stage $stageB @()
    if ($r.code -ne 0 -and $r.out -match 'no install-manifest\.json; refusing to guess') { Ok 'no-manifest existing refused (not treated as valid old version)' } else { Bad "no-manifest update: exit=$($r.code) $($r.out)" }
    if ((Get-Value 'bin\lanc.exe') -eq 'MZ A exe' -and -not (Test-Path -LiteralPath (Join-Path $prefix 'B-only.txt'))) { Ok 'no-manifest refusal left A untouched / no B' } else { Bad 'no-manifest refusal changed state' }
    Copy-Item -LiteralPath $imBak -Destination $imPath -Force
    Assert-A-Intact 'after no-manifest refusal'

    Step '4g. corrupt installed manifest: uninstall + default update refuse; A intact'
    Copy-Item -LiteralPath $imPath -Destination (Join-Path $T 'install-manifest.bak') -Force
    Set-Content -LiteralPath $imPath -Value '{broken json' -Encoding ASCII
    $r = Run-Stage $stageA @('-Uninstall')
    if ($r.code -ne 0 -and $r.out -match 'corrupt|not a Man install manifest|refusing') { Ok 'corrupt manifest: uninstall refused with clear message' } else { Bad "corrupt uninstall: exit=$($r.code) $($r.out)" }
    if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) { Ok 'corrupt manifest: product files untouched by refused uninstall' } else { Bad 'corrupt manifest: lanc.exe deleted' }
    if (Test-Path -LiteralPath $imPath) { Ok 'corrupt manifest file itself left in place' } else { Bad 'corrupt manifest was removed' }
    $r = Run-Stage $stageB @()
    if ($r.code -ne 0 -and $r.out -match 'corrupt|not a Man install manifest|refusing') { Ok 'corrupt manifest: default update refused with clear message' } else { Bad "corrupt update: exit=$($r.code) $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.8' -and (Get-Value 'README.md') -eq 'A readme' -and (Get-Value 'bin\lanc.exe') -eq 'MZ A exe' -and (Get-Value 'A-only.txt') -eq 'onlyA' -and -not (Test-Path -LiteralPath (Join-Path $prefix 'B-only.txt')) -and (Test-PathOnce)) { Ok 'corrupt manifest: A files untouched, no B, PATH once (refused update)' } else { Bad 'corrupt manifest: state changed by refused update' }
    Copy-Item -LiteralPath (Join-Path $T 'install-manifest.bak') -Destination $imPath -Force
    Assert-A-Intact 'after corrupt manifest restore'
    $bak = Get-InstalledManifest
    if ($null -ne $bak -and $bak.version -eq '9.9.8' -and (Get-Value 'bin\lanc.exe') -eq 'MZ A exe') { Ok 'restored manifest + A files intact after corrupt-manifest tests' } else { Bad 'restore after corrupt-manifest tests failed' }

    Step '4h. old-uninstall failure injection (old listed file is a non-empty dir): abort + restore A, no B'
    $conflictPath = Join-Path $prefix 'A-only.txt'
    Remove-Item -LiteralPath $conflictPath -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Path $conflictPath -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $conflictPath 'block.txt') -Value 'block' -Encoding ASCII
    $r = Run-Stage $stageB @()
    if ($r.code -ne 0 -and $r.out -match 'old install was not fully removed' -and $r.out -match 'A-only\.txt') { Ok 'old-uninstall failure: update exit!=0 and reported residual (A-only.txt)' } else { Bad "old-uninstall failure not reported: exit=$($r.code) $($r.out)" }
    if ($r.out -match 'previous install restored') { Ok 'old-uninstall failure: previous install A restored from backup' } else { Bad "old-uninstall failure: restore message missing: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.8' -and (Get-Value 'README.md') -eq 'A readme' -and (Get-Value 'bin\lanc.exe') -eq 'MZ A exe') { Ok 'old-uninstall failure: A files/manifest restored; B not installed' } else { Bad 'old-uninstall failure: A/B state wrong' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'B-only.txt')) -and -not (Test-Path -LiteralPath (Join-Path $prefix 'z-conflict.txt'))) { Ok 'old-uninstall failure: no B-only/z-conflict leaked' } else { Bad 'old-uninstall failure: B files leaked' }
    if ((Get-Value 'my-notes.txt') -eq 'user notes') { Ok 'old-uninstall failure: user file kept' } else { Bad 'old-uninstall failure: user file lost' }
    if (Test-PathOnce) { Ok 'old-uninstall failure: PATH once' } else { Bad "old-uninstall failure: PATH: $(Get-TestPath)" }
    Remove-Item -LiteralPath $conflictPath -Recurse -Force
    Set-Content -LiteralPath (Join-Path $prefix 'A-only.txt') -Value 'onlyA' -Encoding ASCII
    Assert-A-Intact 'after old-uninstall failure cleanup'

    Step '4i. mid-copy failure after old uninstall -> rollback restores A'
    $zpath = Join-Path $prefix 'z-conflict.txt'
    if (Test-Path -LiteralPath $zpath -PathType Leaf) { Remove-Item -LiteralPath $zpath -Force -ErrorAction SilentlyContinue }
    if (-not (Test-Path -LiteralPath $zpath)) { New-Item -ItemType Directory -Path $zpath -Force | Out-Null }
    Set-Content -LiteralPath (Join-Path $zpath 'block.txt') -Value 'block' -Encoding ASCII -ErrorAction SilentlyContinue
    $r = Run-Stage $stageB @()
    if ($r.code -ne 0 -and $r.out -match 'previous install restored') { Ok 'mid-copy failure: update exit!=0 and reported rollback' } else { Bad "mid-copy failure: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after failed update (restored)'
    if ((Get-Value 'my-notes.txt') -eq 'user notes') { Ok 'mid-copy failure: user file kept' } else { Bad 'mid-copy failure: user file lost' }
    Remove-Item -LiteralPath $zpath -Recurse -Force -ErrorAction SilentlyContinue
    if (-not (Test-Path -LiteralPath $zpath)) { Ok 'injected conflict dir cleaned' } else { Bad 'conflict dir left' }

    Step '4j. rollback PATH hygiene: old install without PATH; failed -ModifyPath update does not leak PATH'
    $prefix2 = Join-Path $T 'prefix2'
    $env:MAN_INSTALL_PATH_KEY = $testKey2
    $r = Run-Stage $stageA @() $prefix2
    if ($r.code -eq 0 -and (Get-PathBinCount $prefix2 $testKey2) -eq 0 -and (Get-PathValue $testKey2) -eq 'C:\Existing') { Ok '4j setup: A installed at prefix2 without PATH entry' } else { Bad "4j setup failed: exit=$($r.code) path=$(Get-PathValue $testKey2)" }
    $z2 = Join-Path $prefix2 'z-conflict.txt'
    if (Test-Path -LiteralPath $z2 -PathType Leaf) { Remove-Item -LiteralPath $z2 -Force -ErrorAction SilentlyContinue }
    if (-not (Test-Path -LiteralPath $z2)) { New-Item -ItemType Directory -Path $z2 -Force | Out-Null }
    Set-Content -LiteralPath (Join-Path $z2 'block.txt') -Value 'block' -Encoding ASCII -ErrorAction SilentlyContinue
    $r = Run-Stage $stageB @('-ModifyPath') $prefix2
    if ($r.code -ne 0 -and $r.out -match 'previous install restored') { Ok '4j: failed -ModifyPath update reported rollback' } else { Bad "4j failed update: exit=$($r.code) $($r.out)" }
    if ((Get-PathValue $testKey2) -eq 'C:\Existing') { Ok '4j: failed -ModifyPath update left PATH exactly as before (no leak)' } else { Bad "4j PATH leaked/restored wrong: $(Get-PathValue $testKey2)" }
    $m2 = Get-InstalledManifest $prefix2
    if ($null -ne $m2 -and $m2.version -eq '9.9.8' -and @($m2.path_entries).Count -eq 0) { Ok '4j: old A manifest/path_entries restored (no new PATH entry)' } else { Bad '4j: restored manifest wrong' }
    if ((Get-Value 'README.md' $prefix2) -eq 'A readme' -and (Get-Value 'bin\lanc.exe' $prefix2) -eq 'MZ A exe' -and -not (Test-Path -LiteralPath (Join-Path $prefix2 'B-only.txt'))) { Ok '4j: A files restored, no B leaked' } else { Bad '4j: A/B state wrong' }
    Remove-Item -LiteralPath $z2 -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $prefix2 -Recurse -Force -ErrorAction SilentlyContinue
    $env:MAN_INSTALL_PATH_KEY = $testKey
    $env:MAN_INSTALL_PATH_KEY = $testKey

    Step '5. uninstall after rollback (data kept, PATH restored)'
    $r = Run-Stage $stageA @('-Uninstall')
    if ($r.code -eq 0) { Ok 'uninstall exit 0' } else { Bad "uninstall failed: $($r.out)" }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe'))) { Ok 'bin/lanc.exe removed' } else { Bad 'lanc.exe left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'manifest.json'))) { Ok 'package manifest removed' } else { Bad 'package manifest left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'install-manifest.json'))) { Ok 'install-manifest removed last' } else { Bad 'install-manifest left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'lib\man\llvm\bin\fake-llvm.txt'))) { Ok 'nested payload removed' } else { Bad 'nested payload left' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'A-only.txt'))) { Ok 'A-only removed on uninstall' } else { Bad 'A-only left' }
    if ((Get-Value 'my-notes.txt') -eq 'user notes') { Ok 'user file kept by uninstall' } else { Bad 'user file deleted by uninstall' }
    if ((Get-Content -LiteralPath (Join-Path $T 'proj\p.man') -Raw).Trim() -eq 'fn main() i64 { return 7 }') { Ok 'external project kept by uninstall' } else { Bad 'external project touched' }
    $up = Get-TestPath
    if ($up -eq 'C:\Existing') { Ok 'PATH restored exactly' } else { Bad "PATH not restored: $up" }
    $leftProd = @(Get-ChildItem -LiteralPath $prefix -Recurse -Force -ErrorAction SilentlyContinue)
    if ($leftProd.Count -eq 1 -and $leftProd[0].Name -eq 'my-notes.txt') { Ok 'uninstall leaves only the user file (no empty product dirs)' } else { Bad "residue after uninstall: $(@($leftProd | ForEach-Object { $_.FullName.Substring($prefix.Length) }) -join ', ')" }

    Step '6. recovery: reinstall A, uninstall again, idempotent'
    $r = Run-Stage $stageA @('-ModifyPath')
    if ($r.code -eq 0) { Ok 'reinstall A after uninstall exit 0' } else { Bad "reinstall failed: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.8' -and (Test-PathOnce)) { Ok 'reinstall works (version+PATH)' } else { Bad 'reinstall state wrong' }
    $r = Run-Stage $stageA @('-Uninstall')
    if ($r.code -eq 0 -and (Get-TestPath) -eq 'C:\Existing') { Ok 'second uninstall restores PATH' } else { Bad "second uninstall: $($r.out)" }
    Remove-Item -LiteralPath (Join-Path $prefix 'my-notes.txt') -Force -ErrorAction SilentlyContinue
    $r = Run-Stage $stageA @('-Uninstall')
    if ($r.code -eq 0 -and $r.out -match 'nothing to uninstall') { Ok 'third uninstall is a no-op' } else { Bad "third uninstall: $($r.out)" }
}
finally {
    Remove-Item Env:MAN_INSTALL_PATH_KEY -ErrorAction SilentlyContinue
    foreach ($k in @($testKey, $testKey2)) {
        if (Test-Path $k) { Remove-Item -Path $k -Recurse -Force -ErrorAction SilentlyContinue }
    }
    foreach ($k in @('HKCU:\Software\ManLangD180Portable')) {
        if (Test-Path $k) { Remove-Item -Path $k -Recurse -Force -ErrorAction SilentlyContinue }
    }
    if ($EvidenceDir) {
        New-Item -ItemType Directory -Path $EvidenceDir -Force | Out-Null
        if (Test-Path -LiteralPath (Join-Path $T 'installer.log')) {
            Copy-Item -LiteralPath (Join-Path $T 'installer.log') -Destination (Join-Path $EvidenceDir 'installer-invocations.log.txt') -Force
        }
        $summary = [ordered]@{
            schema = 'man-portable-d180-update-smoke/v1'
            tool = 'dist/windows/install-upgrade-smoke.ps1'
            task = 'task-88 D180 portable zip'
            started = $startedAt
            install_src = $InstallSrc
            steps = @($script:steps)
            pass = $script:pass
            fail = $script:fail
            result = $(if ($script:fail -eq 0) { 'ALL PASS' } else { 'SOME FAILED' })
            notes = 'TEMP fixtures only; not a clean VM; GAP-35 OPEN; no supported/accepted claim'
        }
        $summary | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $EvidenceDir 'summary.json') -Encoding UTF8
    }
    if (-not $KeepTemp) { Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue }
    else { Write-Host "kept temp: $T" }
}

Write-Host ''
if ($script:fail -eq 0) { Write-Host "ALL PASS ($($script:pass) PASS / 0 FAIL)"; exit 0 } else { Write-Host "SOME FAILED ($($script:pass) PASS / $($script:fail) FAIL)"; exit 1 }
