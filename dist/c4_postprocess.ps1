# C+4 post-process (D167, 2026-12-24): 9 assets -> 10-item internal candidate archive.
#
# Scope (D167): B6 R1-R22 (R21 IR-42 hotfix + R22 attribution closure; GAP-03/GL-11c OPEN)
#   + D153 Man icon (SetupIconFile / shortcuts / UninstallDisplayIcon / man.ico / SBOM)
#   + B04 installer fix (89e7dfbe: [InstallDelete] + [UninstallDelete] unins??? cleanup)
#   + R20 HOLD (not backfilled); NO R23+; R-03/R-11 recorded/deferred; lanc.exe PE icon is
#   a known limitation (not embedded); C+3 E4 9b504a93 stays frozen; C+2 kept.
#
# Pinned head (Lead D168): 7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866
#   = D167 state commit (contains R22 a62031e6 + icon/B04 fixes + P21b closure/docs + C+4
#   decision); D168 status commit 9b99b395 is NOT part of the source tree. Build/archive
#   must use this pinned commit and must not mix R23+.
#   R22 CI run 51517506048 was pending/unconfirmed at pin (backfill is docs-only, may land
#   post-pin; record it if it lands). Do NOT claim CI success here. If R22 CI fails or the
#   post-pin backfill is red, ABORT C+4 and report to Lead.
#
# LOCAL ONLY (D167; no network/gh; no GitHub Release / dev-latest; release.yml kept stopped):
#   1. verify/copy install.sh as the 10th asset; rebuild SHA256SUMS (6 rows) + SHA256SUMS-linux (4 rows)
#   2. audit artifacts via scripts/install-verify-artifacts.ps1 -Strict -ExpectCommit <head>
#   3. provenance via dist/provenance.ps1 -LocalBuild -Ref candidate-c4
#   4. archive: 10 items + ARCHIVE-SHA256.json + ARCHIVE-README.md + audit/build extras
#   5. archive audit via install-verify-artifacts.ps1 -Strict -ExpectCommit <head>
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\c4_postprocess.ps1 `
#       -ArtifactsDir C:\tmp\c4-out -InstallSh dist\linux\install.sh -LocalBuild `
#       -Commit <pinned 40-char head> `
#       -ArchiveDir "C:\Users\20823\Desktop\Man大文件\candidate-c4-<short>" `
#       -ExtraDir C:\tmp\c4-evidence
param(
    [Parameter(Mandatory = $true)][string]$ArtifactsDir,
    [string]$InstallSh = 'dist\linux\install.sh',
    [Parameter(Mandatory = $true)][string]$Commit,
    [string]$ArchiveDir = '',
    [string]$ExpectInstallSha = '38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1',
    [string]$AuditJson = '',
    [string]$Ref = 'candidate-c4',
    [string]$Workflow = 'local-rebuild (D167)',
    [switch]$LocalBuild,
    [switch]$SkipAudit,
    [switch]$SkipProvenance,
    [switch]$SkipArchiveAudit,
    [string[]]$ExtraFiles = @(),
    [string]$ExtraDir = '',
    [string]$BaseR22 = 'a62031e6bb402d11b0beaefc5f48e7b04fbea637d744409a9ce7790cb220415c',
    [string]$PinnedHead = '7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866',
    [string]$R22CiRunId = '51517506048',
    [string]$R22CiAtPin = 'pending/unconfirmed at pin (backfill docs-only, may land post-pin; NOT claimed success; if CI fails/red -> abort/rebuild)',
    [string]$R22BackfillCommit = '',
    [string]$B04Fix = '89e7dfbe',
    [string]$D153Icon = '7b72b2282ad85a7a892fb6094382adbdc003e17e3aa0bd58a114cedf8e43709a'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$fail = 0
function Ok([string]$m) { Write-Host ("PASS: " + $m) }
function Bad([string]$m) { Write-Host ("FAIL: " + $m); $script:fail++ }
function Sha([string]$p) { return (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLower() }
function Resolve-PathArg([string]$p) { if ([System.IO.Path]::IsPathRooted($p)) { return $p } else { return (Join-Path $root $p) } }

$art = Resolve-PathArg $ArtifactsDir
$short = $Commit.Substring(0, 8)
if (-not $ArchiveDir) { $ArchiveDir = Join-Path (Split-Path -Parent $root) ("Man大文件\candidate-c4-" + $short) }
$arch = Resolve-PathArg $ArchiveDir
$installSrc = Resolve-PathArg $InstallSh
if (-not (Test-Path -LiteralPath $art)) { Write-Host ("ERROR: artifacts dir not found: " + $art); exit 2 }
if (-not (Test-Path -LiteralPath $installSrc)) { Write-Host ("ERROR: install.sh not found: " + $installSrc); exit 2 }
$logDir = Join-Path $env:TEMP ('c4-postprocess-' + $short)
if (-not (Test-Path -LiteralPath $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }

Write-Host ("C+4 post-process: artifacts=" + $art)
Write-Host ("                  install=" + $installSrc)
Write-Host ("                  commit=" + $Commit + " local=" + [bool]$LocalBuild + " archive=" + $arch)

# ---- 1. install.sh hash + copy --------------------------------------------------
$ish = Sha $installSrc
$ishBytes = (Get-Item -LiteralPath $installSrc).Length
if ($ish -eq $ExpectInstallSha.ToLower()) { Ok ("install.sh sha256 matches expected (" + $ish.Substring(0, 12) + "..., " + $ishBytes + " bytes)") }
else { Bad ("install.sh sha256 " + $ish + " != expected " + $ExpectInstallSha + " (installer changed -> investigate before shipping)") }
Copy-Item -LiteralPath $installSrc -Destination (Join-Path $art 'install.sh') -Force

# ---- 2. rebuild SHA256SUMS (6 rows) + SHA256SUMS-linux (4 rows) ------------------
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

# ---- 3. audit artifacts (Strict) -------------------------------------------------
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
    $provArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $root 'dist\provenance.ps1'), '-ArtifactsDir', $art, '-Commit', $Commit, '-Ref', $Ref, '-Workflow', $Workflow, '-Out', $prov, '-Strict')
    if ($LocalBuild) { $provArgs += '-LocalBuild' }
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

# ---- 5. archive: 10 items (+ audit extras, + ExtraFiles/ExtraDir) ----------------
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
        schema = 'man-candidate-c4-archive/v1'
        generated_at = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
        candidate = 'C+4'
        release_identifier = $short
        commit = $Commit
        pinned_head = $PinnedHead
        pinned_base = 'Lead D168 pinned head ' + $PinnedHead + ' (D167 state; contains R22 ' + $BaseR22 + ' + icon/B04 fixes + P21b closure/docs + C+4 decision; D168 status 9b99b395 not in source)'
        base_r22 = $BaseR22
        r22_ci_run = $R22CiRunId
        r22_ci_at_pin = $R22CiAtPin
        r22_backfill_commit = $(if ($R22BackfillCommit) { $R22BackfillCommit } else { 'not observed at archive time (docs-only; record separately when landed)' })
        scope = 'B6 R1-R22 (R21 IR-42 hotfix + R22 attribution closure; GAP-03/GL-11c OPEN) + D153 icon (installer/shortcuts/packaging; lanc.exe PE icon not embedded=known limitation) + B04 installer fix; R20 HOLD; excludes R23+; R-03/R-11 deferred'
        d153_icon_sha256 = $D153Icon
        b04_fix = $B04Fix
        install_sh_sha256 = $ish
        local_build = [bool]$LocalBuild
        release_run = $(if ($LocalBuild) { 'local' } else { $null })
        is_release = $false
        is_signed = $false
        note = 'C+4 = internal candidate (D167): pinned head ' + $PinnedHead + ' (D167 state; contains R22 + D153 icon + B04 installer fix + P21b closure/docs); R20 HOLD/not backfilled; R23+ excluded; R-03/R-11 not included; local rebuild declared (not built by CI; run_id=local; no GHA run id/run_url); R22 CI run ' + $R22CiRunId + ': ' + $R22CiAtPin + '; 10 items = 9 assets + release-provenance.json; install.sh is the 10th asset (tar unchanged, no installer inside); C+3 E4 9b504a93 frozen/not rebuilt; C+2 kept; non-release-ready/not released; no GitHub Release/dev-latest; clean VM verification/independent review pending'
        files = $files
    }
    [IO.File]::WriteAllText((Join-Path $arch 'ARCHIVE-SHA256.json'), ($archObj | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding($false)))
    foreach ($lf in @('audit-step.log', 'provenance-step.log')) { if (Test-Path -LiteralPath (Join-Path $logDir $lf)) { Copy-Item -LiteralPath (Join-Path $logDir $lf) -Destination (Join-Path $arch $lf) -Force } }
    if (Test-Path -LiteralPath $AuditJson) { Copy-Item -LiteralPath $AuditJson -Destination (Join-Path $arch 'install-verify-artifacts.json') -Force }
    foreach ($ef in $ExtraFiles) { if ($ef -and (Test-Path -LiteralPath $ef)) { Copy-Item -LiteralPath $ef -Destination (Join-Path $arch (Split-Path -Leaf $ef)) -Force } }
    if ($ExtraDir -and (Test-Path -LiteralPath $ExtraDir)) { Get-ChildItem -LiteralPath $ExtraDir -File | ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $arch $_.Name) -Force } }
    $modeTxt = $(if ($LocalBuild) { 'LOCAL REBUILD (D167): built locally by repair (no GHA run; not built by CI; run_id=local, no run_url). R22 CI run ' + $R22CiRunId + ': ' + $R22CiAtPin + '. Not a release / not release-ready.' } else { 'CI run ' + $R22CiRunId + ' + post-process 10th asset.' })
    $backfillTxt = $(if ($R22BackfillCommit) { $R22BackfillCommit } else { 'not observed at archive time (docs-only; post-pin; record separately when landed)' })
    $readmeLines = @(
        "# Candidate C+4 archive (internal candidate; release id $short; pinned head $($PinnedHead.Substring(0, 8)) = D167 state with R22 $($BaseR22.Substring(0, 8)) + icon/B04 + P21b; R22 CI pending/unconfirmed at pin)",
        "",
        "**C+4 is an INTERNAL CANDIDATE (D167; user 13:3x approved), NOT release-ready and NOT released.** C+3 E4 9b504a93 stays FROZEN (not rebuilt); C+2 kept. No GitHub Release / dev-latest / pre-release / Assets; release.yml stays stopped. P0 not waived; Gate-L not passed; 1.0 incomplete; L2.",
        "",
        "## Scope",
        "",
        "- B6 R1-R22 (incl. R21 IR-42 hotfix 4c6c80c2 + R22 attribution closure a62031e6; GAP-03/GL-11c OPEN; R20 HOLD/not backfilled).",
        "- D153 Man icon: SetupIconFile, Start Menu/Uninstall shortcut IconFilename, UninstallDisplayIcon, man.ico packaged/SBOM/D16 (ico sha256 $D153Icon).",
        "- B04 installer fix 89e7dfbe: [InstallDelete] + [UninstallDelete] clean stale unins???.*; Legacy old-C3 interrupted install -> C+4 reinstall -> single unins000.",
        "- NOT included: R23+; R20 backfill; R-03/R-11 (recorded/deferred); E03-Windows; other Gate-L items.",
        "- Known limitation: lanc.exe PE resource icon is still NOT embedded (installer/shortcut icons are wired); do not claim the exe itself carries the icon.",
        "",
        "## 10 items = 9 assets + release-provenance.json (full sha256 in ARCHIVE-SHA256.json)",
        "",
        "- man-lang_0.1.0_amd64.deb",
        "- man-lang-0.1.0-1.x86_64.rpm",
        "- man-lang-0.1.0-linux-x86_64-full.tar.gz  (manifest.commit = pinned head; does NOT contain install.sh)",
        "- man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip  (manifest.commit = pinned head; includes man.ico)",
        "- man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip",
        "- ManLang-Setup-0.1.0-x64.exe  (real full Inno installer; built from pinned-head real full stage; D153 icon + B04 unins fix)",
        "- install.sh  (10th asset; sha256 $ish)",
        "- SHA256SUMS  (6 rows: full/portable/Inno/deb/rpm/install.sh)",
        "- SHA256SUMS-linux  (4 rows: tar/deb/rpm/install.sh)",
        "- release-provenance.json  (commit=$short; local_build=$($LocalBuild); ci.run_id=$(if ($LocalBuild) { 'local' } else { 'null' }); assets=9; items_total=10; sums_ok=true; unlisted=[]; is_signed=false; is_release=false)",
        "",
        "## Build / identity / evidence (D167/D168)",
        "",
        "- Pinned head (Lead D168): $PinnedHead (D167 state; contains R22 $BaseR22 + D153 icon/B04 fixes + P21b closure/docs + C+4 decision; D168 status commit 9b99b395 is NOT in the source tree; no R23+).",
        "- R22 CI run $($R22CiRunId): **$R22CiAtPin**. R22 CI backfill is docs-only and may land post-pin (record separately; backfill commit: $backfillTxt). This archive does NOT claim R22 CI success; if R22 CI fails or the backfill is red, C+4 must abort/rebuild per D168.",
        "- $modeTxt",
        "- Build logs + LOCAL-BUILD.md + smoke logs + audit/provenance logs + icon evidence are in this archive as extras (not part of the 10 items).",
        "- Windows full installer smoke: dist/windows/inno-smoke.ps1 -Full (D153 icon assertions + D61 zero residue + clean-PATH doctor/hello) -> see smoke-win-inno-full.log; upgrade/rollback/corrupt-uninstaller recovery -> smoke-win-inno-upgrade.log; B04 interrupt->reinstall->uninstall -> smoke-win-inno-interrupt-recovery.log.",
        "- Linux delivery smoke: tar + delivered install.sh (install -> doctor -> corrupt --force reject -> uninstall -> hello build/run with bundled LLVM -> final uninstall) -> see smoke-wsl-linux-tar-installer.log.",
        "- install.sh is NOT in the tar; take tar + install.sh from this archive. Verify SHA256SUMS/SHA256SUMS-linux rows first.",
        "",
        "## Verification status (do not overclaim)",
        "",
        "- repair local build/smoke + archive audit/provenance: see logs/JSON in this archive (self-consistency only; NOT a clean-VM/clean-install pass).",
        "- R22 CI run $($R22CiRunId): $R22CiAtPin (see above; no success claim).",
        "- Clean Win11 VM: B04 P20b (Fresh/A/B/L; single unins000; reg/menu target=unins000.exe; exit0; zero residue; Legacy old-C3 interrupted -> C+4 reinstall) + icon visual/man.ico checks -> verify task-48 (pending; C+4 official full installer = this archive's ManLang-Setup-0.1.0-x64.exe).",
        "- Linux clean VM: C+4 tar/deb/install.sh install/uninstall/zero-residue/SBOM/package checks -> verify task-48 (pending).",
        "- independent P21c/P22 review, 29FI/readiness C+4 recalculation, and C+3 old-build B04 PARTIAL retention are separate (Lead/verify/independent).",
        "- B04 fixed-build evidence (P20b on TEMP full-fix) is NOT a C+3 result and does not by itself close Clean-VM C+4; C+3/E4 old build B04 stays PARTIAL.",
        "",
        "## Status",
        "",
        "C+4 = internal candidate only; not release-ready / not released; C+3 frozen; C+2 kept; C+3/C+2 archives unchanged; no Release/dev-latest; P0 not waived; L2. Final acceptance/closure decisions belong to verify/independent/Lead."
    )
    [IO.File]::WriteAllLines((Join-Path $arch 'ARCHIVE-README.md'), [string[]]$readmeLines, (New-Object System.Text.UTF8Encoding($false)))
    $archCount = @(Get-ChildItem -LiteralPath $arch -File | Where-Object { $items -contains $_.Name }).Count
    if ($archCount -eq 10) { Ok ("archive: 10 items + ARCHIVE-SHA256.json + ARCHIVE-README.md + audit/build extras -> " + $arch) }
    else { Bad ("archive item count " + $archCount + " != 10") }
} else { Write-Host 'archive skipped (previous failures)' }

# ---- 6. archive audit (Strict; extras = unlisted-local allowed) -------------------
if ($fail -eq 0 -and -not $SkipArchiveAudit) {
    $archAudit = Join-Path $arch 'install-verify-artifacts-archive.json'
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'scripts\install-verify-artifacts.ps1') -ArtifactsDir $arch -ExpectCommit $Commit -Strict -Json $archAudit *> (Join-Path $arch 'archive-audit-step.log')
    $aac = $LASTEXITCODE
    if ($aac -eq 0) { Ok ("archive audit -Strict -ExpectCommit " + $short + ": exit 0 (extras unlisted-local) -> " + $archAudit) }
    else { Bad ("archive audit failed (exit " + $aac + "); see " + (Join-Path $arch 'archive-audit-step.log')) }
} elseif ($SkipArchiveAudit) { Write-Host 'skip archive audit (-SkipArchiveAudit)' }

Write-Host ''
Write-Host 'NO GitHub upload / NO Release / NO dev-latest (D121/D124/D125/D167): local internal archive only.'
Write-Host ("step logs: " + $logDir)
Write-Host ''
if ($fail -eq 0) { Write-Host 'C+4 POST-PROCESS PASS'; exit 0 } else { Write-Host ("C+4 POST-PROCESS FAILED (" + $fail + ")"); exit 1 }
