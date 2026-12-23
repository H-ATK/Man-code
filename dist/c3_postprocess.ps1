# C+3 post-process (D114, 2026-12-23): 9 release assets -> 10-item candidate set + archive.
#
# D114: C+3 = C+2 E2 (be292d70) + repair-485 (28cecbb6); install.sh becomes the 10th asset.
# The 10-item set = 8 assets (full/portable/Inno/tar/deb/rpm/SHA256SUMS/SHA256SUMS-linux)
#                 + install.sh + release-provenance.json.
# The tar stays unchanged (installer is NOT embedded in the tar); users/clean-VM take tar + install.sh.
#
# LOCAL only (no network, no gh; write only under -ArtifactsDir / -ArchiveDir / %TEMP%\c3-postprocess-*):
#   1. verify install.sh sha256 == expected (default 38645def...; if it changed -> re-freeze + rerun FI 19/19)
#   2. copy install.sh into the artifacts dir; rebuild SHA256SUMS = existing rows + install.sh (6 rows, sorted)
#   3. scripts/install-verify-artifacts.ps1 -ArtifactsDir <dir> -ExpectCommit <E3> -Strict -Json <audit>
#   4. dist/provenance.ps1 -ArtifactsDir <dir> -Commit <E3> -RunId <run> -Ref candidate-c3 -Workflow release
#        -AuditJson <audit> -Out <dir>\release-provenance.json -Strict   (assets=9; provenance itself excluded)
#   5. archive: copy the 10 items to -ArchiveDir + ARCHIVE-SHA256.json + ARCHIVE-README.md (+ audit logs)
#   6. print the GitHub-side commands for the token holder (upload install.sh / SHA256SUMS / provenance)
#
# Usage (after the candidate-c3 release run has produced its 9 assets, downloaded to a dir):
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\c3_postprocess.ps1 `
#       -ArtifactsDir C:\tmp\c3-assets -InstallSh dist\linux\install.sh `
#       -Commit f989ef49... -RunId <release run id> -ArchiveDir "C:\Users\20823\Desktop\Man大文件\candidate-c3-f989ef49"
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
    [switch]$SkipAudit,
    [switch]$SkipProvenance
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
if (-not $ArchiveDir) { $ArchiveDir = Join-Path $root ("dist\\out\\candidate-c3-" + $Commit.Substring(0, [Math]::Min(8, $Commit.Length))) }
$arch = Resolve-PathArg $ArchiveDir
$installSrc = Resolve-PathArg $InstallSh
if (-not (Test-Path -LiteralPath $installSrc)) { Write-Host "ERROR: install.sh not found: $installSrc"; exit 2 }
# step logs / audit JSON live OUTSIDE the artifacts dir so they never become set "assets"
$logDir = Join-Path $env:TEMP ('c3-postprocess-' + $Commit.Substring(0, 8))
if (-not (Test-Path -LiteralPath $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }

Write-Host ("C+3 post-process: artifacts=" + $art)
Write-Host ("                   install=" + $installSrc)
Write-Host ("                   commit=" + $Commit + " run=" + $RunId + " archive=" + $arch)

# ---- 1. install.sh hash + copy ----
$ish = Sha $installSrc
$ishBytes = (Get-Item -LiteralPath $installSrc).Length
if ($ish -eq $ExpectInstallSha.ToLower()) { Ok ("install.sh sha256 matches expected (" + $ish.Substring(0, 12) + "..., " + $ishBytes + " bytes)") }
else { Bad ("install.sh sha256 " + $ish + " != expected " + $ExpectInstallSha + " (installer changed -> re-freeze + rerun FI-FIND 19/19 + clean VM per D114)") }
Copy-Item -LiteralPath $installSrc -Destination (Join-Path $art 'install.sh') -Force

# ---- 2. rebuild SHA256SUMS (existing rows + install.sh; sorted; drop rows whose file is absent) ----
$sumsPath = Join-Path $art 'SHA256SUMS'
$rows = [ordered]@{}
if (Test-Path -LiteralPath $sumsPath) {
    foreach ($line in ((Get-Content -LiteralPath $sumsPath -Raw -Encoding UTF8) -split "`r?`n")) {
        if ($line -match '^\s*([0-9a-fA-F]{64})\s+\*?(.+?)\s*$') { $rows[$Matches[2]] = $Matches[1].ToLower() }
    }
}
$rows['install.sh'] = $ish
$kept = [ordered]@{}
foreach ($k in @($rows.Keys | Sort-Object)) {
    if (Test-Path -LiteralPath (Join-Path $art $k)) { $kept[$k] = $rows[$k] }
    else { Write-Host ("note: dropping SHA256SUMS row with missing file: " + $k) }
}
$lines = @($kept.Keys | ForEach-Object { "$($kept[$_])  $_" })
[IO.File]::WriteAllLines($sumsPath, [string[]]$lines, (New-Object System.Text.ASCIIEncoding))
Write-Host ("SHA256SUMS rows (" + $lines.Count + "):")
Get-Content -LiteralPath $sumsPath | ForEach-Object { Write-Host ("  " + $_) }

# ---- 3. audit (Strict) ----
if (-not $AuditJson) { $AuditJson = Join-Path $logDir 'install-verify-artifacts.json' }
if (-not $SkipAudit) {
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'scripts\install-verify-artifacts.ps1') -ArtifactsDir $art -ExpectCommit $Commit -Strict -Json $AuditJson *> (Join-Path $logDir 'audit-step.log')
    $ac = $LASTEXITCODE
    if ($ac -eq 0) { Ok ("install-verify-artifacts -Strict -ExpectCommit " + $Commit.Substring(0, 8) + ": exit 0") }
    else { Bad ("audit failed (exit " + $ac + "); see " + (Join-Path $logDir 'audit-step.log')) }
} else { Write-Host 'skip audit (-SkipAudit)' }

# ---- 4. provenance (assets = 8 + install.sh = 9; provenance itself excluded) ----
$prov = Join-Path $art 'release-provenance.json'
if (-not $SkipProvenance) {
    $provArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $root 'dist\provenance.ps1'), '-ArtifactsDir', $art, '-Commit', $Commit, '-Ref', $Ref, '-Workflow', $Workflow, '-Out', $prov, '-Strict')
    if ($RunId) { $provArgs += @('-RunId', $RunId) }
    if (Test-Path -LiteralPath $AuditJson) { $provArgs += @('-AuditJson', $AuditJson) }
    & powershell @provArgs *> (Join-Path $logDir 'provenance-step.log')
    $pc = $LASTEXITCODE
    if ($pc -eq 0 -and (Test-Path -LiteralPath $prov)) {
        $pj = Get-Content -LiteralPath $prov -Raw -Encoding UTF8 | ConvertFrom-Json
        $unl = @($pj.unlisted_in_sums).Count
        $short = $Commit.Substring(0, [Math]::Min(8, $Commit.Length))
        if ($pj.sums_ok -and $unl -eq 0 -and $pj.commit.short -eq $short) {
            Ok ("provenance: assets=" + @($pj.assets).Count + " sums_ok=" + $pj.sums_ok + " unlisted=" + $unl + " commit=" + $pj.commit.short + " run=" + $pj.ci.run_id)
        } else {
            Bad ("provenance content unexpected: assets=" + @($pj.assets).Count + " sums_ok=" + $pj.sums_ok + " unlisted=" + $unl + " commit=" + $pj.commit.short)
        }
    } else { Bad ("provenance failed (exit " + $pc + "); see " + (Join-Path $logDir 'provenance-step.log')) }
} else { Write-Host 'skip provenance (-SkipProvenance)' }

# ---- 5. archive: 10 items (+ audit logs) ----
$items = @('install.sh', 'man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip', 'man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip', 'ManLang-Setup-0.1.0-x64.exe', 'man-lang-0.1.0-linux-x86_64-full.tar.gz', 'man-lang_0.1.0_amd64.deb', 'man-lang-0.1.0-1.x86_64.rpm', 'SHA256SUMS', 'SHA256SUMS-linux', 'release-provenance.json')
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
        release_identifier = $Commit.Substring(0, [Math]::Min(8, $Commit.Length))
        commit = $Commit
        base_candidate_c2 = 'be292d70'
        repair_485 = '28cecbb6'
        install_sh_sha256 = $ish
        release_run = $(if ($RunId) { $RunId } else { $null })
        note = 'C+3 = C+2 E2 + repair-485 (no B5/crates/CI); install.sh is the 10th asset (tar unchanged, no installer inside); non-release-ready/not released; C/C+1/C+2 archives kept'
        files = $files
    }
    [IO.File]::WriteAllText((Join-Path $arch 'ARCHIVE-SHA256.json'), ($archObj | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding($false)))
    # audit extras (not part of the 10-item set)
    foreach ($lf in @('audit-step.log', 'provenance-step.log')) { if (Test-Path -LiteralPath (Join-Path $logDir $lf)) { Copy-Item -LiteralPath (Join-Path $logDir $lf) -Destination (Join-Path $arch $lf) -Force } }
    if (Test-Path -LiteralPath $AuditJson) { Copy-Item -LiteralPath $AuditJson -Destination (Join-Path $arch 'install-verify-artifacts.json') -Force }
    $short = $Commit.Substring(0, [Math]::Min(8, $Commit.Length))
    $readme = @(
        "# Candidate C+3 archive (release id " + $short + "; base C+2 E2 be292d70 + repair-485 28cecbb6)",
        "",
        "C+3 = C+2 E2 + repair-485 (dist/linux/install.sh, install-smoke.sh, install-upgrade-smoke.sh, docs; no crates/CI/B5). C/C+1/C+2 archives kept. NOT release-ready / NOT released.",
        "",
        "## 10 items (9 assets + release-provenance.json; full sha256 in ARCHIVE-SHA256.json)",
        "",
        "- man-lang_0.1.0_amd64.deb",
        "- man-lang-0.1.0-1.x86_64.rpm",
        "- man-lang-0.1.0-linux-x86_64-full.tar.gz  (tar layout unchanged; does NOT contain install.sh)",
        "- man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip",
        "- man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip",
        "- ManLang-Setup-0.1.0-x64.exe",
        "- install.sh  (10th asset; sha256 " + $ish + "; same hash as repair-485 delivery and verify clean-VM retest)",
        "- SHA256SUMS  (6 rows: full/portable/Inno/deb/rpm/install.sh)",
        "- SHA256SUMS-linux  (3 rows: rpm/tar/deb)",
        "- release-provenance.json  (commit=" + $Commit + "; run=" + $RunId + "; assets=9; sums_ok=true; unlisted=[]; is_signed=false; is_release=false)",
        "",
        "## How to get/verify (tar + install.sh as the 10th asset)",
        "",
        "- Linux install: take man-lang-0.1.0-linux-x86_64-full.tar.gz AND install.sh (same candidate archive/Release); unpack the tar and put install.sh in the unpacked dir (or executable on PATH), then: sh install.sh --prefix <dir>; verify SHA256SUMS rows for install.sh and the tar first.",
        "- The tar does NOT embed the installer (D114 option b); omitting install.sh would let users run an old installer -- always use the archive/Release install.sh asset.",
        "- clean VM retest: use THIS archive's install.sh + tar (delivery surface, not a repo worktree); see docs/l9.5/verify-c3-*, docs/l9.5/candidate-c3-*.",
        "",
        "## Status (no pass claims)",
        "",
        "C+3 not frozen / not released; P11 pending independent; F-03/F-02 remain OPEN; IR-31/IR-32 closure opinions pending independent P11; C+2 kept as defect/evidence candidate (old install.sh; not release-ready)."
    ) -join "`n"
    [IO.File]::WriteAllText((Join-Path $arch 'ARCHIVE-README.md'), $readme + "`n", (New-Object System.Text.UTF8Encoding($false)))
    $archCount = @(Get-ChildItem -LiteralPath $arch -File | Where-Object { $items -contains $_.Name }).Count
    if ($archCount -eq 10) { Ok ("archive: 10 items + ARCHIVE-SHA256.json + ARCHIVE-README.md + audit extras -> " + $arch) }
    else { Bad ("archive item count " + $archCount + " != 10") }
} else { Write-Host 'archive skipped (previous failures)' }

# ---- 6. GitHub-side commands (token holder only) ----
Write-Host ''
Write-Host 'GitHub-side steps (token holder only; repair has no gh/token):'
Write-Host ("  gh release upload dev-latest `"" + (Join-Path $art 'install.sh') + "`" --clobber")
Write-Host ("  gh release upload dev-latest `"" + (Join-Path $art 'SHA256SUMS') + "`" --clobber")
Write-Host ("  gh release upload dev-latest `"" + (Join-Path $art 'release-provenance.json') + "`" --clobber")
Write-Host '  then: gh release download dev-latest --dir <fresh-dir>; verify 10 assets + SHA256SUMS (6 rows) + provenance (assets=9, run=<run id>)'
Write-Host ("step logs: " + $logDir)
Write-Host ''
if ($fail -eq 0) { Write-Host 'C+3 POST-PROCESS PASS'; exit 0 } else { Write-Host ("C+3 POST-PROCESS FAILED (" + $fail + ")"); exit 1 }
