# F-02 (2026-12-22): D61 Windows installer upgrade / downgrade / rollback + fault-injection smoke.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-upgrade-smoke.ps1
#   powershell ... -InstallSrc <other install.ps1>     # e.g. old installer for fail-before-fix evidence
#
# Covers (F-02 slice; see docs/l7/release-fault-injection-smoke-d61.md):
#   1. fresh install A (v9.9.8) writes manifest + PATH once + nested payload files (manifest-driven)
#   2. upgrade A->B (-Force): version/files replaced; old-only files removed; user file & external
#      project kept; PATH not duplicated
#   3. downgrade/rollback B->A (-Force): back to A; B-only files removed; data kept; PATH once
#   4. fail-closed preflight: corrupt hash / non-PE lanc / invalid manifest / missing listed file /
#      escaping path / no -Force => exit != 0 AND existing A install left untouched (still A)
#   5. uninstall after rollback: manifest-listed files gone, user file + project kept, PATH restored
#   6. recovery: reinstall A after uninstall succeeds; second uninstall is a no-op
#
# Isolation: prefix + HKCU scratch PATH key (MAN_INSTALL_PATH_KEY), both under a temp dir.
# NOT covered here (still F-02 / F-04 / env): Inno upgrade/rollback, offline, Linux deb/rpm/tar,
# power-loss / disk-full / permission faults, clean VM. No claim of release readiness.

param(
    [string]$InstallSrc = ''
)

$ErrorActionPreference = 'Stop'
if (-not $InstallSrc) { $InstallSrc = Join-Path $PSScriptRoot 'install.ps1' }
if (-not (Test-Path -LiteralPath $InstallSrc)) { throw "install.ps1 not found: $InstallSrc" }

$T = Join-Path $env:TEMP ("d61-upgrade-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$prefix = Join-Path $T 'prefix'
$testKey = 'HKCU:\Software\ManLangD61UpgradeTest\Env'
$fail = 0

function Ok([string]$Message) { Write-Host "PASS: $Message" }
function Bad([string]$Message) { Write-Host "FAIL: $Message" -ForegroundColor Red; $script:fail = 1 }

function Get-TestPath {
    $item = Get-ItemProperty -Path $testKey -Name Path -ErrorAction SilentlyContinue
    if ($null -eq $item -or $null -eq $item.Path) { return $null }
    return [string]$item.Path
}

function Run-Installer([string[]]$CliArgs) {
    $outFile = Join-Path $T 'install.out'
    $errFile = Join-Path $T 'install.err'
    Remove-Item -LiteralPath $outFile, $errFile -Force -ErrorAction SilentlyContinue
    $cliArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $InstallSrc, '-Prefix', $prefix) + $CliArgs
    $p = Start-Process -FilePath 'powershell' -ArgumentList $cliArgs -Wait -PassThru -NoNewWindow `
        -RedirectStandardOutput $outFile -RedirectStandardError $errFile
    $text = ''
    if (Test-Path -LiteralPath $outFile) { $text += [IO.File]::ReadAllText($outFile) }
    if (Test-Path -LiteralPath $errFile) { $text += [IO.File]::ReadAllText($errFile) }
    return @{ code = $p.ExitCode; out = $text }
}

function Get-FileSha([string]$path) {
    return (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLower()
}

# Build a valid fixture package: product=man-lang, version, nested payload, manifest with sha256.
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

function Get-InstalledVersion {
    $mp = Join-Path $prefix 'manifest.json'
    if (-not (Test-Path -LiteralPath $mp)) { return '' }
    try { return [string](([IO.File]::ReadAllText($mp, [Text.Encoding]::UTF8) | ConvertFrom-Json).version) } catch { return '' }
}

function Get-Value([string]$rel) {
    $p = Join-Path $prefix ($rel -replace '/', '\')
    if (-not (Test-Path -LiteralPath $p)) { return $null }
    return ([IO.File]::ReadAllText($p)).Trim()
}

function Get-InstalledManifestProblems {
    $mp = Join-Path $prefix 'manifest.json'
    $m = [IO.File]::ReadAllText($mp, [Text.Encoding]::UTF8) | ConvertFrom-Json
    $bad = @()
    foreach ($f in @($m.files)) {
        $p = Join-Path $prefix (([string]$f.path) -replace '/', '\')
        if (-not (Test-Path -LiteralPath $p)) { $bad += "missing:$($f.path)"; continue }
        if ((Get-FileSha $p) -ne ([string]$f.sha256).ToLower()) { $bad += "hash:$($f.path)" }
    }
    return @($bad)
}

function Test-PathOnce {
    $up = Get-TestPath
    if ($null -eq $up) { return $false }
    $entries = @($up -split ';' | Where-Object { $_ -ne '' })
    $want = (Join-Path $prefix 'bin')
    $n = @($entries | Where-Object { $_.TrimEnd('\') -ieq $want.TrimEnd('\') }).Count
    return ($n -eq 1)
}

# ---- expected state = A (v9.9.8), used after every failed upgrade attempt ----
function Assert-A-Intact([string]$when) {
    $v = Get-InstalledVersion
    if ($v -eq '9.9.8') { Ok "${when}: existing install still v9.9.8 (manifest untouched)" } else { Bad "${when}: existing version=$v (expected 9.9.8)" }
    if ((Get-Value 'README.md') -eq 'A readme') { Ok "${when}: README still A" } else { Bad "${when}: README changed" }
    if ((Get-Value 'bin\lanc.exe') -eq 'MZ A exe') { Ok "${when}: bin/lanc.exe still A" } else { Bad "${when}: bin/lanc.exe changed" }
    if ((Get-Value 'lib\man\llvm\bin\fake-llvm.txt') -eq 'llvm-9.9.8') { Ok "${when}: nested llvm payload still A" } else { Bad "${when}: nested payload changed" }
    if ((Get-Value 'A-only.txt') -eq 'onlyA') { Ok "${when}: A-only file kept" } else { Bad "${when}: A-only file lost" }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'B-only.txt'))) { Ok "${when}: no B-only file leaked" } else { Bad "${when}: B-only file leaked" }
    $probs = @(Get-InstalledManifestProblems)
    if ($probs.Count -eq 0) { Ok "${when}: installed manifest files all hash-match" } else { Bad "${when}: manifest problems: $($probs -join ', ')" }
    if (Test-PathOnce) { Ok "${when}: PATH has bin exactly once" } else { Bad "${when}: PATH duplicated/lost: $(Get-TestPath)" }
}

try {
    $stageA = Join-Path $T 'stageA'
    $stageB = Join-Path $T 'stageB'
    New-Stage $stageA '9.9.8' 'MZ A exe' 'A readme' @{ 'A-only.txt' = 'onlyA'; 'sub\data\nested.txt' = 'nested-A' }
    New-Stage $stageB '9.9.9' 'MZ B exe' 'B readme' @{ 'B-only.txt' = 'onlyB'; 'z-conflict.txt' = 'z'; 'sub\data\nested.txt' = 'nested-B' }

    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force }
    New-Item -Path $testKey -Force | Out-Null
    Set-ItemProperty -Path $testKey -Name Path -Value 'C:\Existing'
    $env:MAN_INSTALL_PATH_KEY = $testKey

    # install.ps1 must be run from inside the unpacked package (it uses $PSScriptRoot as stage),
    # so copy the installer into each stage dir and invoke that copy.
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageA 'install.ps1') -Force
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageB 'install.ps1') -Force
    $script:InstallSrc = Join-Path $stageA 'install.ps1'

    function Run-Stage([string]$stage, [string[]]$CliArgs) {
        $prev = $script:InstallSrc
        $script:InstallSrc = Join-Path $stage 'install.ps1'
        $res = Run-Installer $CliArgs
        $script:InstallSrc = $prev
        return $res
    }

    Write-Host '== 1. fresh install A (v9.9.8) =='
    $r = Run-Stage $stageA @('-ModifyPath')
    if ($r.code -eq 0) { Ok 'install A exit 0' } else { Bad "install A failed: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.8') { Ok 'manifest version 9.9.8' } else { Bad "version=$(Get-InstalledVersion)" }
    if ((Get-Value 'lib\man\llvm\bin\fake-llvm.txt') -eq 'llvm-9.9.8') { Ok 'nested payload copied (manifest-driven)' } else { Bad 'nested payload missing (hardcoded copy list?)' }
    if ((Get-Value 'sub\data\nested.txt') -eq 'nested-A') { Ok 'deep nested payload copied' } else { Bad 'deep nested payload missing' }
    if ((Get-Value 'mans.lock') -eq '{"version":1}') { Ok 'mans.lock installed' } else { Bad 'mans.lock missing' }
    $probs = @(Get-InstalledManifestProblems)
    if ($probs.Count -eq 0) { Ok 'installed manifest files all hash-match' } else { Bad "manifest problems: $($probs -join ', ')" }
    if (Test-PathOnce) { Ok 'PATH has bin exactly once' } else { Bad "PATH: $(Get-TestPath)" }
    Set-Content -LiteralPath (Join-Path $prefix 'my-notes.txt') -Value 'user notes' -Encoding ASCII
    New-Item -ItemType Directory -Path (Join-Path $T 'proj') -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $T 'proj\p.man') -Value 'fn main() i64 { return 7 }' -Encoding ASCII

    Write-Host '== 2. upgrade A->B (-Force) =='
    $r = Run-Stage $stageB @('-Force', '-ModifyPath')
    if ($r.code -eq 0) { Ok 'upgrade A->B exit 0' } else { Bad "upgrade failed: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.9') { Ok 'version 9.9.9' } else { Bad "version=$(Get-InstalledVersion)" }
    if ((Get-Value 'README.md') -eq 'B readme') { Ok 'README=B' } else { Bad 'README not replaced' }
    if ((Get-Value 'lib\man\llvm\bin\fake-llvm.txt') -eq 'llvm-9.9.9') { Ok 'nested payload=B' } else { Bad 'nested payload not replaced' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'A-only.txt'))) { Ok 'A-only file removed on upgrade' } else { Bad 'A-only file left' }
    if ((Get-Value 'B-only.txt') -eq 'onlyB') { Ok 'B-only file installed' } else { Bad 'B-only missing' }
    if ((Get-Value 'z-conflict.txt') -eq 'z') { Ok 'z-conflict.txt installed (B)' } else { Bad 'z-conflict.txt missing (B)' }
    $probs = @(Get-InstalledManifestProblems)
    if ($probs.Count -eq 0) { Ok 'installed manifest files all hash-match' } else { Bad "manifest problems: $($probs -join ', ')" }
    if (Test-PathOnce) { Ok 'PATH still once after upgrade' } else { Bad "PATH: $(Get-TestPath)" }
    if ((Get-Value 'my-notes.txt') -eq 'user notes') { Ok 'user file kept across upgrade' } else { Bad 'user file lost' }
    if ((Get-Content -LiteralPath (Join-Path $T 'proj\p.man') -Raw).Trim() -eq 'fn main() i64 { return 7 }') { Ok 'external project untouched by upgrade' } else { Bad 'external project changed' }

    Write-Host '== 3. downgrade / rollback B->A (-Force) =='
    $r = Run-Stage $stageA @('-Force', '-ModifyPath')
    if ($r.code -eq 0) { Ok 'rollback B->A exit 0' } else { Bad "rollback failed: $($r.out)" }
    if ((Get-InstalledVersion) -eq '9.9.8') { Ok 'version back to 9.9.8' } else { Bad "version=$(Get-InstalledVersion)" }
    if ((Get-Value 'README.md') -eq 'A readme') { Ok 'README=A again' } else { Bad 'README not rolled back' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'B-only.txt'))) { Ok 'B-only file removed on rollback' } else { Bad 'B-only file left' }
    if ((Get-Value 'A-only.txt') -eq 'onlyA') { Ok 'A-only file back' } else { Bad 'A-only missing after rollback' }
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'z-conflict.txt'))) { Ok 'z-conflict.txt removed on rollback (A)' } else { Bad 'z-conflict.txt left on rollback' }
    if ((Get-Value 'lib\man\llvm\bin\fake-llvm.txt') -eq 'llvm-9.9.8') { Ok 'nested payload back to A' } else { Bad 'nested payload not rolled back' }
    $probs = @(Get-InstalledManifestProblems)
    if ($probs.Count -eq 0) { Ok 'installed manifest files all hash-match' } else { Bad "manifest problems: $($probs -join ', ')" }
    if (Test-PathOnce) { Ok 'PATH still once after rollback' } else { Bad "PATH: $(Get-TestPath)" }
    if ((Get-Value 'my-notes.txt') -eq 'user notes') { Ok 'user file kept across rollback' } else { Bad 'user file lost' }
    if ((Get-Content -LiteralPath (Join-Path $T 'proj\p.man') -Raw).Trim() -eq 'fn main() i64 { return 7 }') { Ok 'external project untouched by rollback' } else { Bad 'external project changed' }

    Write-Host '== 4. fault injection: fail-closed preflight, existing install untouched =='
    # 4a corrupt payload (hash mismatch)
    $stageC = Join-Path $T 'stageC'
    New-Stage $stageC '9.9.7' 'MZ C exe' 'C readme' @{}
    Add-Content -LiteralPath (Join-Path $stageC 'bin\lanc.exe') -Value 'CORRUPTED' -Encoding ASCII
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageC 'install.ps1') -Force
    $r = Run-Stage $stageC @('-Force', '-ModifyPath')
    if ($r.code -ne 0 -and $r.out -match 'corrupt|sha256') { Ok 'corrupt payload refused (hash mismatch)' } else { Bad "corrupt payload accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after corrupt payload'

    # 4b non-PE lanc.exe (manifest hash matches, but no MZ header)
    $stageD = Join-Path $T 'stageD'
    New-Stage $stageD '9.9.7' 'not-a-pe' 'D readme' @{}
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageD 'install.ps1') -Force
    $r = Run-Stage $stageD @('-Force', '-ModifyPath')
    if ($r.code -ne 0 -and $r.out -match 'PE executable|MZ') { Ok 'non-PE lanc.exe refused' } else { Bad "non-PE accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after non-PE lanc'

    # 4c invalid manifest.json
    $stageE = Join-Path $T 'stageE'
    New-Stage $stageE '9.9.7' 'MZ E exe' 'E readme' @{}
    Set-Content -LiteralPath (Join-Path $stageE 'manifest.json') -Value '{not json' -Encoding ASCII
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageE 'install.ps1') -Force
    $r = Run-Stage $stageE @('-Force', '-ModifyPath')
    if ($r.code -ne 0 -and $r.out -match 'JSON|corrupt') { Ok 'invalid manifest refused' } else { Bad "invalid manifest accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after invalid manifest'

    # 4d manifest lists a missing file
    $stageF = Join-Path $T 'stageF'
    New-Stage $stageF '9.9.7' 'MZ F exe' 'F readme' @{}
    Add-ManifestEntry $stageF 'sub/ghost.txt' ('0' * 64)
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageF 'install.ps1') -Force
    $r = Run-Stage $stageF @('-Force', '-ModifyPath')
    if ($r.code -ne 0 -and $r.out -match 'missing') { Ok 'missing listed file refused' } else { Bad "missing file accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after missing file'

    # 4e manifest path escapes package dir
    $stageG = Join-Path $T 'stageG'
    New-Stage $stageG '9.9.7' 'MZ G exe' 'G readme' @{}
    Add-ManifestEntry $stageG '../evil.txt' ('0' * 64)
    Copy-Item -LiteralPath $InstallSrc -Destination (Join-Path $stageG 'install.ps1') -Force
    $r = Run-Stage $stageG @('-Force', '-ModifyPath')
    if ($r.code -ne 0 -and $r.out -match 'escape|absolute') { Ok 'escaping manifest path refused' } else { Bad "escape accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after escaping path'

    # 4f no -Force on an existing install
    $r = Run-Stage $stageB @()
    if ($r.code -ne 0 -and $r.out -match 'already exists') { Ok 'no -Force on existing install refused' } else { Bad "no-Force accepted: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after no-Force refusal'

    Write-Host '== 4h. fault injection: mid-copy failure -> old install restored (transactional upgrade) =='
    New-Item -ItemType Directory -Path (Join-Path $prefix 'z-conflict.txt') -Force | Out-Null
    $r = Run-Stage $stageB @('-Force', '-ModifyPath')
    if ($r.code -ne 0 -and $r.out -match 'previous install restored') { Ok 'mid-copy failure: upgrade exit!=0 and reported rollback' } else { Bad "mid-copy failure: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after failed upgrade (restored)'
    Remove-Item -LiteralPath (Join-Path $prefix 'z-conflict.txt') -Recurse -Force -ErrorAction SilentlyContinue
    if (-not (Test-Path -LiteralPath (Join-Path $prefix 'z-conflict.txt'))) { Ok 'injected conflict dir cleaned' } else { Bad 'conflict dir left' }

    Write-Host '== 4g. fault injection: corrupt install-manifest.json must fail closed =='
    $imPath = Join-Path $prefix 'install-manifest.json'
    Copy-Item -LiteralPath $imPath -Destination (Join-Path $T 'install-manifest.bak') -Force
    Set-Content -LiteralPath $imPath -Value '{broken json' -Encoding ASCII
    $r = Run-Stage $stageA @('-Uninstall')
    if ($r.code -ne 0 -and $r.out -match 'corrupt|not a Man install manifest|refusing') { Ok 'corrupt installed manifest: uninstall refused with clear message' } else { Bad "corrupt manifest uninstall: exit=$($r.code) $($r.out)" }
    if (Test-Path -LiteralPath (Join-Path $prefix 'bin\lanc.exe')) { Ok 'corrupt manifest: product files untouched by refused uninstall' } else { Bad 'corrupt manifest: lanc.exe deleted by refused uninstall' }
    if (Test-Path -LiteralPath (Join-Path $T 'install-manifest.bak')) { } # backup exists
    if (Test-Path -LiteralPath $imPath) { Ok 'corrupt manifest file itself left in place (not silently removed)' } else { Bad 'corrupt manifest was removed' }
    $r = Run-Stage $stageB @('-Force', '-ModifyPath')
    if ($r.code -ne 0 -and $r.out -match 'corrupt|not a Man install manifest|refusing') { Ok 'corrupt installed manifest: upgrade refused with clear message' } else { Bad "corrupt manifest upgrade: exit=$($r.code) $($r.out)" }
    Assert-A-Intact 'after corrupt installed manifest'
    Copy-Item -LiteralPath (Join-Path $T 'install-manifest.bak') -Destination $imPath -Force
    $bak = Get-Content -LiteralPath $imPath -Raw -Encoding UTF8 | ConvertFrom-Json
    if ($bak.version -eq '9.9.8' -and (Get-Value 'bin\lanc.exe') -eq 'MZ A exe') { Ok 'restored manifest + A files intact after corrupt-manifest tests' } else { Bad 'restore after corrupt-manifest tests failed' }

    Write-Host '== 5. uninstall after rollback (data kept, PATH restored) =='
    Remove-Item -LiteralPath (Join-Path $prefix 'targets\A-only.txt') -Force -ErrorAction SilentlyContinue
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

    Write-Host '== 6. recovery: reinstall A, uninstall again, idempotent =='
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
    if (Test-Path $testKey) { Remove-Item -Path $testKey -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path 'HKCU:\Software\ManLangD61UpgradeTest') { Remove-Item -Path 'HKCU:\Software\ManLangD61UpgradeTest' -Recurse -Force -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $T -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host ''
if ($fail -eq 0) { Write-Host 'ALL PASS'; exit 0 } else { Write-Host 'SOME FAILED'; exit 1 }
