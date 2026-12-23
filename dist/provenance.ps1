# Man toolchain - release provenance generator (F-05; release line)
#
# Purpose:
#   Produce release-provenance.json for a candidate / dev-latest asset set:
#   commit, CI run id / ref / workflow, LLVM version, per-asset size+sha256,
#   SHA256SUMS / SHA256SUMS-linux verification, optional audit JSON digest.
#   Sources are re-checkable; this is NOT a release and NOT a signature.
#
# Honest boundaries:
#   - Provenance is NOT a signature and NOT a substitute for one (1.0 unsigned, D48).
#   - It only proves local self-consistency of the given asset directory.
#   - It does NOT prove the artifacts were built from the commit; that needs CI
#     run id + build logs / attestation (CI wiring pending: release.yml step).
#   - It does NOT mean "released / available / 1.0 complete".
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File dist\provenance.ps1 `
#       -ArtifactsDir dist\out -Commit <sha> -RunId <id> -AuditJson <audit.json> `
#       -Out dist\out\release-provenance.json -Strict
#   (Commit/RunId/Ref/Workflow default to git HEAD / GitHub Actions env when unset.)
#
# ASCII-only on purpose (Windows PowerShell 5.1 reads BOM-less .ps1 as ANSI).

param(
    [string]$ArtifactsDir = 'dist\out',
    [string]$Commit = '',
    [string]$RunId = '',
    [string]$Ref = '',
    [string]$Workflow = '',
    [string]$Out = '',
    [string]$AuditJson = '',
    # D116 (2026-12-23): local rebuild fallback (no GHA run): explicit local-build semantics;
    # run_id=local, no run_url, not a release; E4 CI green is recorded separately.
    [switch]$LocalBuild,
    [switch]$Strict
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Get-Sha256Lower([string]$path) {
    return (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLower()
}

function Short8([string]$sha) {
    if (-not $sha) { return '' }
    $s = $sha.Trim()
    if ($s.Length -le 8) { return $s }
    return $s.Substring(0, 8)
}

function Resolve-UnderRoot([string]$p) {
    if ([System.IO.Path]::IsPathRooted($p)) { return $p }
    return (Join-Path $root $p)
}

if (-not $Commit) {
    try { $Commit = ((& git rev-parse HEAD 2>$null) | Out-String).Trim() } catch { $Commit = '' }
}
if (-not $RunId -and $env:GITHUB_RUN_ID) { $RunId = [string]$env:GITHUB_RUN_ID }
if (-not $Ref -and $env:GITHUB_REF_NAME) { $Ref = [string]$env:GITHUB_REF_NAME }
if (-not $Workflow -and $env:GITHUB_WORKFLOW) { $Workflow = [string]$env:GITHUB_WORKFLOW }
if ($LocalBuild -and -not $RunId) { $RunId = 'local' }
$isLocal = [bool]($LocalBuild -or ($RunId -eq 'local'))

$artAbs = Resolve-UnderRoot $ArtifactsDir
if (-not (Test-Path -LiteralPath $artAbs)) {
    Write-Host "ERROR: artifacts dir not found: $artAbs"
    exit 2
}
if (-not $Out) { $Out = Join-Path $artAbs 'release-provenance.json' }
$outAbs = Resolve-UnderRoot $Out
$outDir = Split-Path -Parent $outAbs
if ($outDir -and -not (Test-Path -LiteralPath $outDir)) { New-Item -ItemType Directory -Path $outDir -Force | Out-Null }

$selfName = Split-Path -Leaf $outAbs

# ---- assets (all files except the output itself) ----
$assetItems = @()
$assetNames = @{}
foreach ($f in @(Get-ChildItem -LiteralPath $artAbs -File | Sort-Object Name)) {
    if ($f.Name -eq $selfName) { continue }
    $sha = Get-Sha256Lower $f.FullName
    $assetNames[$f.Name] = $sha
    $assetItems += [ordered]@{
        name   = $f.Name
        bytes  = [int64]$f.Length
        sha256 = $sha
    }
}

# ---- SHA256SUMS / SHA256SUMS-linux verification ----
$sumsResults = @()
$sumsOkAll = $true
$sumsListed = @{}
foreach ($sumsName in @('SHA256SUMS', 'SHA256SUMS-linux')) {
    $sf = Join-Path $artAbs $sumsName
    if (-not (Test-Path -LiteralPath $sf)) { continue }
    $entries = @()
    $mismatch = @()
    $missing = @()
    foreach ($line in ((Get-Content -LiteralPath $sf -Raw -Encoding UTF8) -split "`r?`n")) {
        if ($line -match '^\s*([0-9a-fA-F]{64})\s+\*?(.+?)\s*$') {
            $exp = $Matches[1].ToLower()
            $name = $Matches[2]
            $sumsListed[$name] = $true
            $full = Join-Path $artAbs $name
            $exists = Test-Path -LiteralPath $full
            $act = ''
            if ($exists) { $act = Get-Sha256Lower $full }
            $ok = ($exists -and ($act -eq $exp))
            if (-not $exists) { $missing += $name }
            elseif ($act -ne $exp) { $mismatch += $name }
            $entries += [ordered]@{
                name            = $name
                expected_sha256 = $exp
                actual_sha256   = $(if ($exists) { $act } else { $null })
                present         = $exists
                match           = $ok
            }
        }
    }
    $okSums = ($mismatch.Count -eq 0 -and $missing.Count -eq 0 -and $entries.Count -gt 0)
    if (-not $okSums) { $sumsOkAll = $false }
    $sumsResults += [ordered]@{
        file          = $sumsName
        sha256        = (Get-Sha256Lower $sf)
        bytes         = [int64](Get-Item -LiteralPath $sf).Length
        entries       = $entries
        mismatches    = @($mismatch)
        missing       = @($missing)
        ok            = $okSums
    }
}
$unlisted = @($assetItems | Where-Object { -not $sumsListed.ContainsKey($_.name) -and $_.name -ne 'SHA256SUMS' -and $_.name -ne 'SHA256SUMS-linux' } | ForEach-Object { $_.name })

# ---- optional audit JSON digest ----
$auditObj = $null
if ($AuditJson) {
    $aAbs = Resolve-UnderRoot $AuditJson
    if (Test-Path -LiteralPath $aAbs) {
        $auditObj = [ordered]@{
            path   = $AuditJson
            bytes  = [int64](Get-Item -LiteralPath $aAbs).Length
            sha256 = (Get-Sha256Lower $aAbs)
        }
        try {
            $aj = Get-Content -LiteralPath $aAbs -Raw -Encoding UTF8 | ConvertFrom-Json
            if ($null -ne $aj.findings) { $auditObj.findings = @($aj.findings).Count }
            if ($null -ne $aj.verdict) { $auditObj.verdict = [string]$aj.verdict }
            if ($null -ne $aj.mode) { $auditObj.mode = [string]$aj.mode }
            if ($null -ne $aj.expect_commit) { $auditObj.expect_commit = [string]$aj.expect_commit }
        } catch { $auditObj.parse_error = 'audit json not parseable' }
    } else {
        $auditObj = [ordered]@{ path = $AuditJson; present = $false }
    }
}

# ---- manifest hints (llvm/version/kind) if present ----
$manObj = $null
$manPath = Join-Path $artAbs 'manifest.json'
if (Test-Path -LiteralPath $manPath) {
    try {
        $mj = Get-Content -LiteralPath $manPath -Raw -Encoding UTF8 | ConvertFrom-Json
        $manObj = [ordered]@{
            version      = [string]$mj.version
            commit       = [string]$mj.commit
            llvm         = [string]$mj.llvm
            kind         = [string]$mj.kind
            host         = [string]$mj.host
            manifest_commit_matches = ([bool]($mj.commit -and $Commit -and ((Short8 ([string]$mj.commit)) -eq (Short8 $Commit))))
        }
    } catch { }
}

$runUrl = ''
if ($RunId -and -not $isLocal) {
    $srv = if ($env:GITHUB_SERVER_URL) { [string]$env:GITHUB_SERVER_URL } else { 'https://github.com' }
    $repo = if ($env:GITHUB_REPOSITORY) { [string]$env:GITHUB_REPOSITORY } else { 'H-ATK/Man-code' }
    $runUrl = "$srv/$repo/actions/runs/$RunId"
}

$limits = @(
    'local self-consistency only; does not prove build-from-commit (needs CI run id + logs/attestation)',
    'not a signature (D48); not a release; no claim of 1.0 completion',
    'candidate assets must still be rebuilt on the candidate commit (F-03) and audited (F-06) before clean-VM evidence'
)
if ($isLocal) {
    $limits += 'LOCAL REBUILD (D116): no GHA run id / no CI attestation; not built by CI; E4 CI green (run 51314533415) is separate evidence; declared local rebuild for C+3/E4; P11 must treat accordingly; does NOT impersonate a GHA run'
}

$doc = [ordered]@{
    schema       = 'man-release-provenance/v1'
    product      = 'man-lang'
    generated_at = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    tool         = 'dist/provenance.ps1'
    kind         = $(if ($isLocal) { 'local-rebuild-candidate' } else { 'rolling-dev-latest-candidate' })
    is_release   = $false
    is_signed    = $false
    local_build  = [bool]$isLocal
    note         = 'Provenance is NOT a signature and NOT a release. 1.0 is unsigned (D48); Gate-L not passed; no released version.' + $(if ($isLocal) { ' LOCAL REBUILD (D116): not built by CI; no GHA run id/run_url; declared local build; E4 CI green recorded separately.' } else { '' })
    commit       = [ordered]@{
        full  = $Commit
        short = (Short8 $Commit)
        source = $(if ($env:GITHUB_SHA -and $Commit -eq [string]$env:GITHUB_SHA) { 'GITHUB_SHA' } else { 'arg/git HEAD' })
    }
    ci           = [ordered]@{
        run_id   = $RunId
        run_url  = $runUrl
        ref      = $Ref
        workflow = $Workflow
        server   = [string]$env:GITHUB_SERVER_URL
        repository = [string]$env:GITHUB_REPOSITORY
        note     = $(if ($isLocal) { 'local rebuild (D116): no GHA run id/run_url; not a release; E4 CI green is separate evidence' } else { '' })
    }
    llvm         = [ordered]@{
        version = $(if ($manObj) { $manObj.llvm } else { '' })
        note    = $(if ($manObj) { 'from artifacts manifest.json' } else { 'no manifest.json in artifacts dir; LLVM version unknown here' })
    }
    artifacts_dir = $ArtifactsDir
    assets       = $assetItems
    sha256sums   = $sumsResults
    sums_ok      = $sumsOkAll
    unlisted_in_sums = $unlisted
    items_total  = ($assetItems.Count + 1)
    items_note   = 'assets (this list) + release-provenance.json = items_total; this file cannot include its own hash'
    installer    = $(if ($assetNames.ContainsKey('install.sh')) { [ordered]@{ asset = 'install.sh'; sha256 = $assetNames['install.sh']; role = '10th asset (D114/D116); the tar does not contain the installer' } } else { $null })
    audit        = $auditObj
    manifest     = $manObj
    limits       = $limits
}

$json = $doc | ConvertTo-Json -Depth 8
[System.IO.File]::WriteAllText($outAbs, $json, (New-Object System.Text.UTF8Encoding($false)))
Write-Host "PROVENANCE: $outAbs (assets=$($assetItems.Count), sums_ok=$sumsOkAll, unlisted=$($unlisted.Count))"

$bad = (-not $sumsOkAll) -or ($sumsResults.Count -eq 0)
if ($Strict -and $bad) {
    Write-Host 'STRICT: sums missing or mismatch -> exit 2'
    exit 2
}
exit 0
