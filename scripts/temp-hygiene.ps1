# temp-hygiene.ps1 - repeatable sweep of stale Man/lanc test artifacts under %TEMP% (repair AI, round 472).
#
# Why: integration tests, CLI probes and manual runs create fixed-name dirs/files directly under
# %TEMP% (lanc-<name>, man-<name>, man_lsp-*, man-test-*, d61-*, ...). The binary's own sweep
# (main.rs sweep_stale_temp_dirs) only knows PID-suffixed patterns (lanc-<pid>, man-test-<pid>,
# ...); the fixed-name test dirs stay behind and accumulate. This script is an explicit, guarded
# cleanup pass to run when no build/test is active (or with -Force for entries older than the age
# threshold; entries >= MinAgeHours old cannot belong to a running test that started after them).
#
# Safety:
#   - Only top-level entries directly under $env:TEMP matching the known test patterns.
#   - Never touches entries younger than -MinAgeHours (default 24h), reparse points, or excluded
#     patterns (upgrade backups, stage backups).
#   - Refuses to run (exit 2) while cargo/lanc/rustc/qemu-system/iscc are running, unless -Force.
#   - Log-like files (*.log/*.txt/*.json/*.md) are kept unless -IncludeLogs (they may be evidence).
#   - -WhatIf lists what would be removed (no deletion). -Json writes a machine-readable summary.
#   - ASCII-only on purpose (Windows PowerShell 5.1 reads BOM-less .ps1 as ANSI).
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\temp-hygiene.ps1 [-MinAgeHours 24] [-WhatIf] [-Json out.json]
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\temp-hygiene.ps1 -MinAgeHours 1 -DirsOnly
#
param(
    [double]$MinAgeHours = 24,
    [switch]$DirsOnly,
    [switch]$IncludeLogs,
    [switch]$Force,
    [switch]$WhatIf,
    [string]$Json = '',
    [string[]]$Patterns = @('lanc-*', 'man-*', 'manlock-*', 'manbomb-*', 'man_lsp-*', 'd61-*'),
    [string[]]$Exclude = @('man-upgrade-backup-*', 'man-stage-backup-*')
)

$ErrorActionPreference = 'Stop'
$temp = $env:TEMP
$now = Get-Date
$cutoff = $now.AddHours(-$MinAgeHours)

function Get-EntryBytes([System.IO.FileSystemInfo]$e) {
    if ($e.PSIsContainer) {
        $sum = (Get-ChildItem -LiteralPath $e.FullName -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
        if ($null -eq $sum) { return [int64]0 }
        return [int64]$sum
    }
    return [int64]$e.Length
}

function Test-IsReparse([System.IO.FileSystemInfo]$e) {
    try { return [bool]($e.Attributes -band [IO.FileAttributes]::ReparsePoint) } catch { return $true }
}

function Test-IsLogLike([System.IO.FileSystemInfo]$e) {
    if ($e.PSIsContainer) { return $false }
    return ($e.Name -match '\.(log|txt|json|md)$')
}

# ---- guard: active build/test/emulator processes ----
$guard = @()
try {
    $guard = @(Get-CimInstance Win32_Process -ErrorAction Stop | Where-Object {
            $_.Name -match '^(cargo|lanc|rustc|qemu-system|iscc|ISCC)' -and $_.Name -notmatch 'DSH'
        } | ForEach-Object { "$($_.Name):$($_.ProcessId)" })
} catch { $guard = @() }

$summary = [ordered]@{
    tool       = 'scripts/temp-hygiene.ps1'
    generated_at = $now.ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    temp_dir   = $temp
    min_age_hours = $MinAgeHours
    dirs_only  = [bool]$DirsOnly
    include_logs = [bool]$IncludeLogs
    what_if    = [bool]$WhatIf
    guard_processes = @($guard)
    guard_refused = $false
    scanned    = 0
    matched    = 0
    targets    = 0
    deleted    = 0
    skipped    = 0
    freed_bytes = [int64]0
    deleted_top = @()
    skipped_list = @()
    remaining_matching = 0
}

if ($guard.Count -gt 0 -and -not $Force) {
    Write-Host ("REFUSE: active build/test/emulator process(es): " + ($guard -join ', '))
    Write-Host 'Re-run when idle, or pass -Force (only entries older than MinAgeHours are touched).'
    $summary.guard_refused = $true
    if ($Json) {
        $d = Split-Path -Parent $Json
        if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
        [IO.File]::WriteAllText($Json, ($summary | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding($false)))
    }
    exit 2
}

$all = @(Get-ChildItem -LiteralPath $temp -Force -ErrorAction SilentlyContinue)
$summary.scanned = $all.Count

$matched = @()
foreach ($e in $all) {
    $hit = $false
    foreach ($p in $Patterns) { if ($e.Name -like $p) { $hit = $true; break } }
    if (-not $hit) { continue }
    $ex = $false
    foreach ($x in $Exclude) { if ($e.Name -like $x) { $ex = $true; break } }
    if ($ex) { continue }
    $matched += $e
}
$summary.matched = $matched.Count

$targets = @()
foreach ($e in $matched) {
    if ($e.LastWriteTime -gt $cutoff) { continue }
    if ($DirsOnly -and -not $e.PSIsContainer) { continue }
    if (Test-IsReparse $e) { continue }
    if (-not $IncludeLogs -and (Test-IsLogLike $e)) { continue }
    $targets += $e
}
$summary.targets = $targets.Count

$deleted = @()
foreach ($e in $targets) {
    $bytes = Get-EntryBytes $e
    if ($WhatIf) {
        $deleted += [pscustomobject]@{ name = $e.Name; bytes = $bytes; kind = $(if ($e.PSIsContainer) { 'dir' } else { 'file' }) }
        continue
    }
    try {
        Remove-Item -LiteralPath $e.FullName -Recurse -Force -ErrorAction Stop
        $deleted += [pscustomobject]@{ name = $e.Name; bytes = $bytes; kind = $(if ($e.PSIsContainer) { 'dir' } else { 'file' }) }
        $summary.freed_bytes += $bytes
    } catch {
        $summary.skipped++
        $summary.skipped_list += ($e.Name + ': ' + $_.Exception.Message)
    }
}

$summary.deleted = $deleted.Count
$summary.deleted_top = @($deleted | Sort-Object bytes -Descending | Select-Object -First 20 | ForEach-Object { [ordered]@{ name = $_.name; mb = [math]::Round($_.bytes / 1MB, 2); kind = $_.kind } })
# Re-check on disk (FileSystemInfo.Exists is a cached snapshot from enumeration and would still
# report deleted entries as existing).
$remaining = @($matched | Where-Object { Test-Path -LiteralPath $_.FullName })
$summary.remaining_matching = $remaining.Count

if ($Json) {
    $d = Split-Path -Parent $Json
    if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
    [IO.File]::WriteAllText($Json, ($summary | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding($false)))
}

$verb = if ($WhatIf) { 'WOULD-DELETE' } else { 'DELETED' }
Write-Host ("temp-hygiene: scanned=$($summary.scanned) matched=$($summary.matched) targets=$($summary.targets) $verb=$($deleted.Count) skipped=$($summary.skipped) freed=$([math]::Round($summary.freed_bytes / 1MB, 1))MB remaining_matching=$($summary.remaining_matching) (minAge=${MinAgeHours}h)")
if ($deleted.Count -gt 0) {
    Write-Host 'top:'
    $summary.deleted_top | Select-Object -First 8 | ForEach-Object { Write-Host ("  {0} ({1}MB, {2})" -f $_.name, $_.mb, $_.kind) }
}
if ($summary.skipped -gt 0) {
    Write-Host 'skipped:'
    $summary.skipped_list | Select-Object -First 5 | ForEach-Object { Write-Host ("  " + $_) }
}
exit 0
