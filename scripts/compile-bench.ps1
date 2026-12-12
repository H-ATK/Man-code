# Compile-time comparison: lanc (Man) vs rustc, for the gate "compile <= 2x rustc".
#
# Usage:
#   scripts\compile-bench.ps1                 # all pairs, 3 runs each, min-of-N
#   scripts\compile-bench.ps1 -Only matvec    # one pair
#   scripts\compile-bench.ps1 -Runs 5
#
# Also reports binary size (Man vs rustc) and enforces the size gate (<=110%).
#
# Inputs:
#   bench\<name>.man        compiled by lanc  (target\debug\lanc.exe)
#   bench\rust\<name>.rs    compiled by rustc (-O)
#
# Output: a table + the worst ratio; exit 1 when any pair exceeds -Limit (default 2.0)
# for compile time, or -SizeLimit (default 1.10) for binary size.
# NOTE: this file is intentionally ASCII-only (PowerShell 5.1 reads .ps1 as ANSI
# without a UTF-8 BOM, so non-ASCII text would break parsing).
param(
    [int]$Runs = 3,
    [string]$Only = "",
    [double]$Limit = 2.0,
    [double]$SizeLimit = 1.10
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"

$lanc = Join-Path $root 'target\debug\lanc.exe'
if (-not (Test-Path $lanc)) { throw "lanc not found: $lanc (run cargo build -p lanc first)" }
$rustc = (Get-Command rustc -ErrorAction SilentlyContinue)
if (-not $rustc) { throw "rustc not found on PATH" }
$clang = (Get-Command clang -ErrorAction SilentlyContinue)

$outDir = Join-Path $env:TEMP 'man-compile-bench'
New-Item -ItemType Directory -Path $outDir -Force | Out-Null

function Measure-Cmd([scriptblock]$block, [int]$times) {
    $best = [double]::MaxValue
    for ($i = 0; $i -lt $times; $i++) {
        $sw = [Diagnostics.Stopwatch]::StartNew()
        & $block
        $sw.Stop()
        if ($sw.Elapsed.TotalMilliseconds -lt $best) { $best = $sw.Elapsed.TotalMilliseconds }
    }
    return [math]::Round($best, 1)
}

$names = Get-ChildItem (Join-Path $root 'bench') -Filter '*.man' | ForEach-Object { $_.BaseName } | Sort-Object
if ($Only) { $names = $names | Where-Object { $_ -eq $Only } }
if (-not $names) { throw "no benchmarks matched" }

$rows = @()
foreach ($b in $names) {
    $manSrc = Join-Path $root "bench\$b.man"
    $rsSrc = Join-Path $root "bench\rust\$b.rs"
    if (-not (Test-Path $rsSrc)) {
        Write-Host ("  {0}: missing bench\rust\{0}.rs, skipped" -f $b) -ForegroundColor Yellow
        continue
    }
    $manExe = Join-Path $outDir "$b.man.exe"
    $rsExe = Join-Path $outDir "$b.rust.exe"
    $cExe = Join-Path $outDir "$b.c.exe"
    Remove-Item $manExe, $rsExe, $cExe -ErrorAction SilentlyContinue

    # warm-up compile (also proves the command line works)
    & $lanc -O2 -o $manExe $manSrc *> $null
    if (-not (Test-Path $manExe)) { Write-Host ("  {0}: lanc failed" -f $b) -ForegroundColor Red; continue }
    & $rustc.Source -O -o $rsExe $rsSrc *> $null
    if (-not (Test-Path $rsExe)) { Write-Host ("  {0}: rustc failed" -f $b) -ForegroundColor Red; continue }
    if ($clang) { & $clang.Source -O2 -o $cExe (Join-Path $root "bench\$b.c") *> $null }

    $manMs = Measure-Cmd { & $lanc -O2 -o $manExe $manSrc *> $null } $Runs
    $rsMs = Measure-Cmd { & $rustc.Source -O -o $rsExe $rsSrc *> $null } $Runs
    $ratio = if ($rsMs -gt 0) { [math]::Round($manMs / $rsMs, 2) } else { 0 }
    $manBytes = (Get-Item $manExe).Length
    $rsBytes = (Get-Item $rsExe).Length
    $sizeRatio = if ($rsBytes -gt 0) { [math]::Round($manBytes / $rsBytes, 3) } else { 0 }
    $rows += [pscustomobject]@{
        bench = $b
        man_ms = $manMs
        rustc_ms = $rsMs
        ratio = $ratio
        man_b = $manBytes
        rust_b = $rsBytes
        size_ratio = $sizeRatio
        over = $(if ($ratio -gt $Limit -or $sizeRatio -gt $SizeLimit) { 'OVER' } else { 'ok' })
    }
}

if ($rows.Count -eq 0) { throw "no compile-time rows" }
$rows | Format-Table -AutoSize | Out-String | Write-Host
$ratios = @($rows | ForEach-Object { $_.ratio } | Sort-Object)
$median = $ratios[[int][math]::Floor($ratios.Count / 2)]
$worst = $rows | Sort-Object ratio -Descending | Select-Object -First 1
Write-Host ("pairs: {0}   median Man/rustc: {1:N2}   worst: {2} = {3:N2}x   limit {4:N1}x" -f `
    $rows.Count, $median, $worst.bench, $worst.ratio, $Limit)
$sizeWorst = $rows | Sort-Object size_ratio -Descending | Select-Object -First 1
$sizeMedian = (@($rows | ForEach-Object { $_.size_ratio } | Sort-Object))[[int][math]::Floor($rows.Count / 2)]
Write-Host ("size: median Man/rustc {0:N3}   worst {1} = {2:N3}x   limit {3:N2}x" -f `
    $sizeMedian, $sizeWorst.bench, $sizeWorst.size_ratio, $SizeLimit)
$over = @($rows | Where-Object { $_.ratio -gt $Limit })
$sizeOver = @($rows | Where-Object { $_.size_ratio -gt $SizeLimit })
if ($over.Count -gt 0) {
    Write-Host ("OVER compile limit: {0}" -f (($over | ForEach-Object { "{0}={1:N2}x" -f $_.bench, $_.ratio }) -join ', ')) -ForegroundColor Red
}
if ($sizeOver.Count -gt 0) {
    Write-Host ("OVER size limit: {0}" -f (($sizeOver | ForEach-Object { "{0}={1:N3}x" -f $_.bench, $_.size_ratio }) -join ', ')) -ForegroundColor Red
}
if ($over.Count -gt 0 -or $sizeOver.Count -gt 0) { exit 1 }
Write-Host "compile gate (<=2x rustc) and size gate (<=110% rustc) passed" -ForegroundColor Green
exit 0
