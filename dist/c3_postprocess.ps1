# C+3 post-process (D114/D116/D117, 2026-12-23): 9 assets -> 10-item candidate set + archive.
#
# D114: C+3 = C+2 E2 (be292d70) + repair-485 (28cecbb6); install.sh is the 10th asset.
# D115: E3 (f989ef49) CI red -> void; C+3 head = E4 = 9b504a93 (E3 + checks.rs test-only fixture).
# D116: local rebuild fallback authorised (no gh/token; E4 CI green prerequisite): repair builds
#       6 packages + install.sh; local-build provenance; archive candidate-c3-9b504a93.
# D117: E4 head fixed 9b504a93, no E5; E4 identity/counts covered by E4 CI + archive/README/logs
#       + local-build provenance + main D115-D117; not impersonating GHA.
#
# 10-item set = 6 packages (Windows full/portable/Inno; Linux tar/deb/rpm)
#             + SHA256SUMS (6 rows, incl install.sh) + SHA256SUMS-linux (4 rows, incl install.sh)
#             + install.sh + release-provenance.json.
# provenance.assets = 9 (the 9 assets above; provenance cannot hash itself); items_total = 10.
#
# LOCAL only (no network/gh; writes only under -ArtifactsDir / -ArchiveDir / %TEMP%\c3-postprocess-*):
#   1. verify install.sh sha256 == expected (default 38645def...; change -> re-freeze + rerun FI 19/19)
#   2. copy install.sh into artifacts dir; rebuild SHA256SUMS (6 rows) + SHA256SUMS-linux (4 rows)
#   3. scripts/install-verify-artifacts.ps1 -ArtifactsDir <dir> -ExpectCommit <E4> -Strict -Json <audit>
#   4. dist/provenance.ps1 -ArtifactsDir <dir> -Commit <E4> [-LocalBuild | -RunId <run>] -Ref candidate-c3
#        -Workflow <release|local-rebuild> -AuditJson <audit> -Out <dir>\release-provenance.json -Strict
#   5. archive: 10 items + ARCHIVE-SHA256.json + ARCHIVE-README.md + audit extras (+ -ExtraFiles, e.g. LOCAL-BUILD.md)
#   6. print GitHub-side commands (token holder only; not used for the D116 local path)
#
# Usage (D116 local rebuild; after E4 CI green):
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\c3_postprocess.ps1 `
#       -ArtifactsDir C:\tmp\c3-out -InstallSh dist\linux\install.sh -LocalBuild `
#       -Commit 9b504a935b7b12dfb8260f0bba82ce7a59e1523e8d29595639352f2fa1a4263c2 `
#       -ArchiveDir "C:\Users\20823\Desktop\Man大文件\candidate-c3-9b504a93"
param(
    [Parameter(Mandatory = $true)][string]$ArtifactsDir,
    [string]$InstallSh = 'dist\linux\install.sh',
    [Parameter(Mandatory = $true)][string]$Commit,
    [string]$RunId = '',
    [string]$Ref = 'candidate-c3',
    [string]$Workflow = 'release',
    [string]$ArchiveDir = '',
    [string]$ExpectInstallSha = '38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1',
    [string]$AuditJson = '',
    [switch]$LocalBuild,
    [switch]$SkipAudit,
    [switch]$SkipProvenance,
    [string[]]$ExtraFiles = @(),
    [string]$ExtraDir = '',
    [string]$E4CiRunId = '51314533415'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$fail = 0
function Ok([string]$m) { Write-Host ("PASS: " + $m) }
function Bad([string]$m) { Write-Host ("FAIL: " + $m); $script:fail++ }
function Sha([string]$p) { return (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLower() }
function Resolve-PathArg([string]$p) { if ([System.IO.Path]::IsPathRooted($p)) { return $p } else { return (Join-Path $root $p) } }

$art = Resolve-PathArg $ArtifactsDir
if (-not (Test-Path -LiteralPath $art)) { Write-Host "ERROR: artifacts dir not found: $art"; exit 2 }
$short = $Commit.Substring(0, [Math]::Min(8, $Commit.Length))
if (-not $ArchiveDir) { $ArchiveDir = Join-Path $root ("dist\\out\\candidate-c3-" + $short) }
$arch = Resolve-PathArg $ArchiveDir
$installSrc = Resolve-PathArg $InstallSh
if (-not (Test-Path -LiteralPath $installSrc)) { Write-Host "ERROR: install.sh not found: $installSrc"; exit 2 }
$logDir = Join-Path $env:TEMP ('c3-postprocess-' + $short)
if (-not (Test-Path -LiteralPath $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }

Write-Host ("C+3 post-process: artifacts=" + $art)
Write-Host ("                   install=" + $installSrc)
Write-Host ("                   commit=" + $Commit + " local=" + [bool]$LocalBuild + " run=" + $RunId + " archive=" + $arch)

# ---- 1. install.sh hash + copy ----
$ish = Sha $installSrc
$ishBytes = (Get-Item -LiteralPath $installSrc).Length
if ($ish -eq $ExpectInstallSha.ToLower()) { Ok ("install.sh sha256 matches expected (" + $ish.Substring(0, 12) + "..., " + $ishBytes + " bytes)") }
else { Bad ("install.sh sha256 " + $ish + " != expected " + $ExpectInstallSha + " (installer changed -> re-freeze + rerun FI-FIND 19/19 + clean VM per D114/D116)") }
Copy-Item -LiteralPath $installSrc -Destination (Join-Path $art 'install.sh') -Force

# ---- 2. rebuild SHA256SUMS (6 rows) + SHA256SUMS-linux (4 rows) ----
$winFull = 'man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip'
$winPort = 'man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip'
$winInno = 'ManLang-Setup-0.1.0-x64.exe'
$linTar = 'man-lang-0.1.0-linux-x86_64-full.tar.gz'
$linDeb = 'man-lang_0.1.0_amd64.deb'
$linRpm = 'man-lang-0.1.0-1.x86_64.rpm'
$requiredAll = @($winFull, $winPort, $winInno, $linTar, $linDeb, $linRpm, 'install.sh')
$missingReq = @($requiredAll | Where-Object { -not (Test-Path -LiteralPath (Join-Path $art $_)) })
if ($missingReq.Count -gt 0) { Bad ("missing required files in artifacts dir: " + ($missingReq -join ', ')) }

function Write-Sums([string]$name, [string[]]$files) {
    $rows = @()
    foreach ($f in ($files | Sort-Object)) {
        $p = Join-Path $art $f
        if (Test-Path -LiteralPath $p) { $rows += ((Sha $p) + "  " + $f) }
    }
    [IO.File]::WriteAllLines((Join-Path $art $name), [string[]]$rows, (New-Object System.Text.ASCIIEncoding))
    Write-Host ($name + " rows (" + $rows.Count + "):")
    $rows | ForEach-Object { Write-Host ("  " + $_) }
}
Write-Sums 'SHA256SUMS' @($winFull, $winPort, $winInno, $linDeb, $linRpm, 'install.sh')
Write-Sums 'SHA256SUMS-linux' @($linTar, $linDeb, $linRpm, 'install.sh')

# ---- 3. audit (Strict) ----
if (-not $AuditJson) { $AuditJson = Join-Path $logDir 'install-verify-artifacts.json' }
if (-not $SkipAudit) {
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'scripts\install-verify-artifacts.ps1') -ArtifactsDir $art -ExpectCommit $Commit -Strict -Json $AuditJson *> (Join-Path $logDir 'audit-step.log')
    $ac = $LASTEXITCODE
    if ($ac -eq 0) { Ok ("install-verify-artifacts -Strict -ExpectCommit " + $short + ": exit 0") }
    else { Bad ("audit failed (exit " + $ac + "); see " + (Join-Path $logDir 'audit-step.log')) }
} else { Write-Host 'skip audit (-SkipAudit)' }

# ---- 4. provenance (assets = 9: 6 packages + 2 sums + install.sh; items_total = 10) ----
$prov = Join-Path $art 'release-provenance.json'
if (-not $SkipProvenance) {
    $wf = $Workflow
    if ($LocalBuild -and $Workflow -eq 'release') { $wf = 'local-rebuild (D116)' }
    $provArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $root 'dist\provenance.ps1'), '-ArtifactsDir', $art, '-Commit', $Commit, '-Ref', $Ref, '-Workflow', $wf, '-Out', $prov, '-Strict')
    if ($LocalBuild) { $provArgs += '-LocalBuild' }
    elseif ($RunId) { $provArgs += @('-RunId', $RunId) }
    if (Test-Path -LiteralPath $AuditJson) { $provArgs += @('-AuditJson', $AuditJson) }
    & powershell @provArgs *> (Join-Path $logDir 'provenance-step.log')
    $pc = $LASTEXITCODE
    if ($pc -eq 0 -and (Test-Path -LiteralPath $prov)) {
        $pj = Get-Content -LiteralPath $prov -Raw -Encoding UTF8 | ConvertFrom-Json
        $unl = @($pj.unlisted_in_sums).Count
        $assetN = @($pj.assets).Count
        $okLocal = ((-not $LocalBuild) -or ($pj.local_build -eq $true -and $pj.ci.run_id -eq 'local' -and -not $pj.ci.run_url))
        if ($pj.sums_ok -and $unl -eq 0 -and $pj.commit.short -eq $short -and $assetN -eq 9 -and $pj.items_total -eq 10 -and $okLocal) {
            Ok ("provenance: assets=" + $assetN + " items_total=" + $pj.items_total + " sums_ok=" + $pj.sums_ok + " unlisted=" + $unl + " commit=" + $pj.commit.short + " run=" + $pj.ci.run_id + " local=" + $pj.local_build)
        } else {
            Bad ("provenance content unexpected: assets=" + $assetN + " items_total=" + $pj.items_total + " sums_ok=" + $pj.sums_ok + " unlisted=" + $unl + " commit=" + $pj.commit.short + " run=" + $pj.ci.run_id + " local=" + $pj.local_build)
        }
    } else { Bad ("provenance failed (exit " + $pc + "); see " + (Join-Path $logDir 'provenance-step.log')) }
} else { Write-Host 'skip provenance (-SkipProvenance)' }

# ---- 5. archive: 10 items (+ audit extras, + ExtraFiles) ----
$items = @($winFull, $winPort, $winInno, $linTar, $linDeb, $linRpm, 'SHA256SUMS', 'SHA256SUMS-linux', 'install.sh', 'release-provenance.json')
$missingItems = @($items | Where-Object { -not (Test-Path -LiteralPath (Join-Path $art $_)) })
if ($missingItems.Count -gt 0) { Bad ("archive: missing items: " + ($missingItems -join ', ')) }
if ($fail -eq 0) {
    if (-not (Test-Path -LiteralPath $arch)) { New-Item -ItemType Directory -Path $arch -Force | Out-Null }
    $files = @()
    foreach ($n in $items) {
        Copy-Item -LiteralPath (Join-Path $art $n) -Destination (Join-Path $arch $n) -Force
        $files += [ordered]@{ name = $n; bytes = [int64](Get-Item -LiteralPath (Join-Path $arch $n)).Length; sha256 = (Sha (Join-Path $arch $n)) }
    }
    $archObj = [ordered]@{
        schema = 'man-candidate-c3-archive/v1'
        generated_at = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
        candidate = 'C+3'
        release_identifier = $short
        commit = $Commit
        e3_void = 'f989ef49'
        base_candidate_c2 = 'be292d70'
        repair_485 = '28cecbb6'
        install_sh_sha256 = $ish
        local_build = [bool]$LocalBuild
        release_run = $(if ($LocalBuild) { 'local' } elseif ($RunId) { $RunId } else { $null })
        e4_ci_run = $(if ($E4CiRunId) { $E4CiRunId } else { $null })
        note = 'C+3 = C+2 E2 + repair-485 + E4 checks.rs test-only fixture (no B5 product/other crates/CI); install.sh is the 10th asset (tar unchanged, no installer inside); E3 void (CI red); E4 CI green (separate evidence); D116 local rebuild declared; 10 items = 9 assets + release-provenance.json; non-release-ready/not released; C/C+1/C+2 archives kept'
        files = $files
    }
    [IO.File]::WriteAllText((Join-Path $arch 'ARCHIVE-SHA256.json'), ($archObj | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding($false)))
    foreach ($lf in @('audit-step.log', 'provenance-step.log')) { if (Test-Path -LiteralPath (Join-Path $logDir $lf)) { Copy-Item -LiteralPath (Join-Path $logDir $lf) -Destination (Join-Path $arch $lf) -Force } }
    if (Test-Path -LiteralPath $AuditJson) { Copy-Item -LiteralPath $AuditJson -Destination (Join-Path $arch 'install-verify-artifacts.json') -Force }
    foreach ($ef in $ExtraFiles) { if ($ef -and (Test-Path -LiteralPath $ef)) { Copy-Item -LiteralPath $ef -Destination (Join-Path $arch (Split-Path -Leaf $ef)) -Force } }
    if ($ExtraDir -and (Test-Path -LiteralPath $ExtraDir)) { Get-ChildItem -LiteralPath $ExtraDir -File | ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $arch $_.Name) -Force } }
    $modeTxt = $(if ($LocalBuild) { 'LOCAL REBUILD (D116): built locally by repair (no GHA run; not built by CI; run_id=local, no run_url). E4 CI run ' + $E4CiRunId + ' is separate evidence of E4 green. Not a release.' } else { 'GHA release run ' + $RunId + ' (assets) + post-process 10th asset.' })
    $readme = @(
        "# Candidate C+3 archive (release id " + $short + "; E4 = base C+2 E2 be292d70 + repair-485 28cecbb6 + checks.rs test-only fixture)",
        "",
        "C+3 head = E4 9b504a93. E3 f989ef49 is VOID (CI red; old install fixture). No B5 product/other crates/CI. C/C+1/C+2 archives kept. NOT release-ready / NOT released.",
        "",
        "## 10 items = 9 assets + release-provenance.json (full sha256 in ARCHIVE-SHA256.json)",
        "",
        "- man-lang_0.1.0_amd64.deb",
        "- man-lang-0.1.0-1.x86_64.rpm",
        "- man-lang-0.1.0-linux-x86_64-full.tar.gz  (manifest.commit = E4; tar layout unchanged; does NOT contain install.sh)",
        "- man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip  (manifest.commit = E4)",
        "- man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip  (manifest.commit = E4)",
        "- ManLang-Setup-0.1.0-x64.exe  (full Inno installer; built from E4 full stage)",
        "- install.sh  (10th asset; sha256 " + $ish + "; same hash as repair-485 delivery and verify clean-VM retest)",
        "- SHA256SUMS  (6 rows: full/portable/Inno/deb/rpm/install.sh)",
        "- SHA256SUMS-linux  (4 rows: tar/deb/rpm/install.sh)",
        "- release-provenance.json  (commit=E4; local_build=" + [bool]$LocalBuild + "; ci.run_id=" + $(if ($LocalBuild) { 'local' } else { $RunId }) + "; assets=9; items_total=10; sums_ok=true; unlisted=[]; is_signed=false; is_release=false)",
        "",
        "## Build / identity / evidence (D115-D117)",
        "",
        "- " + $modeTxt,
        "- E4 CI run: " + $E4CiRunId + " (must be green; recorded separately in main/verify docs; not embedded here as a GHA provenance).",
        "- E4 identity/counts: branch manifest/gate under candidate-c3 were written at E3 time; per D117, E4 identity/counts are covered by E4 CI + this archive/README/logs + local-build provenance + main D115-D117 + verify E4 gate/P11 IR-34. Do NOT use E3 for delivery.",
        "- Local build log: see LOCAL-BUILD.md and build logs in this archive (host/commands/time/installer hash/6 package hashes).",
        "- install.sh is NOT in the tar (D114 option b); take tar + install.sh (10th asset) from this archive.",
        "",
        "## How to get/verify",
        "",
        "- Linux install: take man-lang-0.1.0-linux-x86_64-full.tar.gz AND install.sh; unpack tar, place install.sh (or executable on PATH), then: sh install.sh --prefix <dir>; verify SHA256SUMS/SHA256SUMS-linux rows first.",
        "- clean VM retest: use THIS archive's tar + install.sh (delivery surface, not a repo worktree); see docs/l9.5/verify-c3-*.",
        "",
        "## Status (no pass claims)",
        "",
        "C+3 not frozen / not released; P11 pending independent; F-03/F-02 remain OPEN; IR-31/IR-32 closure opinions pending independent P11; C+2 kept as defect/evidence candidate (old install.sh; not release-ready)."
    ) -join "`n"
    [IO.File]::WriteAllText((Join-Path $arch 'ARCHIVE-README.md'), $readme + "`n", (New-Object System.Text.UTF8Encoding($false)))
    $archCount = @(Get-ChildItem -LiteralPath $arch -File | Where-Object { $items -contains $_.Name }).Count
    if ($archCount -eq 10) { Ok ("archive: 10 items + ARCHIVE-SHA256.json + ARCHIVE-README.md + audit/build extras -> " + $arch) }
    else { Bad ("archive item count " + $archCount + " != 10") }
} else { Write-Host 'archive skipped (previous failures)' }

# ---- 6. GitHub-side commands (token holder only; not used for D116 local path) ----
Write-Host ''
Write-Host 'GitHub-side steps (token holder only; NOT used for the D116 local-build path):'
Write-Host ("  gh release upload dev-latest `"" + (Join-Path $art 'install.sh') + "`" --clobber")
Write-Host ("  gh release upload dev-latest `"" + (Join-Path $art 'SHA256SUMS') + "`" --clobber")
Write-Host ("  gh release upload dev-latest `"" + (Join-Path $art 'SHA256SUMS-linux') + "`" --clobber")
Write-Host ("  gh release upload dev-latest `"" + (Join-Path $art 'release-provenance.json') + "`" --clobber")
Write-Host ("step logs: " + $logDir)
Write-Host ''
if ($fail -eq 0) { Write-Host 'C+3 POST-PROCESS PASS'; exit 0 } else { Write-Host ("C+3 POST-PROCESS FAILED (" + $fail + ")"); exit 1 }
