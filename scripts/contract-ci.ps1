# contract-ci.ps1 -- R-06 proposal artifact: one command to run all read-only contract/manual checks for CI.
#
# It runs (in order; each via a child powershell process; ASCII-only wrapper, no repo writes):
#   1. scripts/contract-all.ps1 -CheckOnly        diagnostics + attributes + keywords + CLI (needs built lanc)
#   2. scripts/contract-bi.ps1 -CheckOnly         BI: 03 <-> 18 <-> source (read-only; no lanc) -- NON-BLOCKING by default
#   3. scripts/manual-verify.ps1                  examples: 17 positives (--run / lanc test) + 9 negatives (--check/audit)
#   4. scripts/manual-tutorial-check.ps1          tutorial complete `fn main` blocks: --check
# Exit: 0 all required steps passed; 1 a required step failed; 2 setup error.
# NOT modified: scripts/check.ps1 / .github/workflows (proposal only; see docs/l9.5/ci-integration-proposal-2026-12-22.md).
# Notes:
#   - needs a built lanc (target/debug/lanc or -Lanc) + clang (for --run) in the manual steps;
#   - BI is non-blocking until 18 section 1's BI index count (25) is fixed to 32 (R-04; Lead-owned 18);
#     pass -StrictBi to make it blocking (recommended after the 18 fix);
#   - does NOT run cargo, QEMU, VM, install or any full gate.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-ci.ps1
#   ... -OutDir docs\l9.5 -Label gl-07-ci-gate-2026-12-22
#   ... -SkipRun            # skip steps 3/4 (no lanc/clang needed for 1/2)
#   ... -StrictBi
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Lanc = "",
    [string]$OutDir = "",
    [string]$Label = "gl-07-ci-gate-2026-12-22",
    [switch]$SkipRun,
    [switch]$StrictBi
)

$ErrorActionPreference = 'Continue'
$psExe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
if (-not (Test-Path $psExe)) { $psExe = 'powershell' }

function Invoke-Child([string]$script, [string[]]$extra) {
    if ($null -eq $extra) { $extra = @() }
    $all = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script) + $extra
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $out = (& $psExe @all 2>&1 | Out-String)
    $sw.Stop()
    return [pscustomobject]@{ exit = $LASTEXITCODE; output = $out.Trim(); elapsed = [math]::Round($sw.Elapsed.TotalSeconds, 2) }
}

$steps = @()
function Add-Step([string]$name, [string]$script, [string[]]$extra, [bool]$required, [string]$parseRegex, [bool]$needsLanc = $false) {
    $path = Join-Path $PSScriptRoot $script
    if (-not (Test-Path $path)) {
        $script:steps += [pscustomobject]@{ name = $name; script = $script; required = $required; exit = 2; elapsed = 0; status = 'MISSING'; detail = "missing $script"; matched = $false }
        return
    }
    $childArgs = @($extra)
    if ($needsLanc -and $Lanc) { $childArgs += @('-Lanc', $Lanc) }
    $r = Invoke-Child $path $childArgs
    $matched = $true
    if ($parseRegex -and $r.output -notmatch $parseRegex) { $matched = $false }
    $ok = ($r.exit -eq 0)
    $status = if ($ok) { 'PASS' } elseif ($required) { 'FAIL' } else { 'WARN' }
    $tail = @($r.output -split "`r?`n" | Where-Object { $_.Trim() -ne '' } | Select-Object -Last 6) -join ' | '
    $script:steps += [pscustomobject]@{ name = $name; script = $script; required = $required; exit = $r.exit; elapsed = $r.elapsed; status = $status; detail = $tail; matched = $matched }
}

Add-Step 'contracts' 'contract-all.ps1' @('-Root', $Root, '-CheckOnly') $true 'TOTAL: fail=0' $true
Add-Step 'bi' 'contract-bi.ps1' @('-Root', $Root, '-CheckOnly') ([bool]$StrictBi) 'RESULT: 0 fail' $false
if (-not $SkipRun) {
    Add-Step 'manual-examples' 'manual-verify.ps1' @('-Root', $Root) $true 'TOTAL: \d+ passed, 0 failed\s+->\s+PASS' $true
    Add-Step 'tutorial-blocks' 'manual-tutorial-check.ps1' @('-Root', $Root) $true 'RESULT: PASS' $true
} else {
    $steps += [pscustomobject]@{ name = 'manual-examples'; script = 'manual-verify.ps1'; required = $true; exit = 0; elapsed = 0; status = 'SKIP'; detail = '-SkipRun'; matched = $true }
    $steps += [pscustomobject]@{ name = 'tutorial-blocks'; script = 'manual-tutorial-check.ps1'; required = $true; exit = 0; elapsed = 0; status = 'SKIP'; detail = '-SkipRun'; matched = $true }
}

$requiredFail = @($steps | Where-Object { $_.required -and $_.status -eq 'FAIL' }).Count
$warnCount = @($steps | Where-Object { $_.status -eq 'WARN' }).Count
$passCount = @($steps | Where-Object { $_.status -eq 'PASS' }).Count
$overallOk = ($requiredFail -eq 0)

Write-Host '== contract-ci (R-06 proposal runner) =='
foreach ($s in $steps) {
    Write-Host ("  [{0}] {1,-16} exit={2,-2} {3,5}s  {4}" -f $s.status, $s.name, $s.exit, $s.elapsed, $s.detail.Substring(0, [Math]::Min(110, $s.detail.Length)))
}
Write-Host ("TOTAL: passed={0} warn={1} required_fail={2}  ->  {3}  (BI: {4})" -f $passCount, $warnCount, $requiredFail, $(if ($overallOk) { 'PASS' } else { 'FAIL' }), $(if ($StrictBi) { 'blocking (-StrictBi)' } else { 'non-blocking (default; fix 18 section 1 then -StrictBi)' }))

if ($OutDir) {
    $dir = if ([IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $Root $OutDir }
    if (-not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $gitHead = ''
    try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = '' }
    $obj = [ordered]@{
        kind = 'man-contract-ci/1'
        generated_at = (Get-Date).ToString('o')
        git_head = $gitHead
        root = $Root
        scope = 'read-only contract/manual checks (no cargo/QEMU/VM/install/full gate); not a gate-pass or release declaration'
        skip_run = [bool]$SkipRun
        strict_bi = [bool]$StrictBi
        steps = $steps
        totals = [ordered]@{ passed = $passCount; warn = $warnCount; required_fail = $requiredFail; ok = $overallOk }
    }
    $jsonPath = Join-Path $dir ($Label + '.json')
    [IO.File]::WriteAllText($jsonPath, ($obj | ConvertTo-Json -Depth 8), (New-Object Text.UTF8Encoding($false)))
    Write-Host "WROTE $jsonPath"
}

if (-not $overallOk) { exit 1 }
exit 0
