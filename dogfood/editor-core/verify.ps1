# dogfood/editor-core/verify.ps1 -- GL-06 D0 verification: run the in-memory editor-core tests + line stats.
#
# Scope: ONLY D0 (pure in-memory modules; no GL-08 file/process I/O, no QEMU, no cargo).
# It runs: `lanc test dogfood\editor-core\src` (directory discovery) using an existing lanc binary,
#          parses "test result: ok. N passed; M failed", and counts lines / tests per module.
# Does NOT claim GL-06 complete: the >=5k-line program, file I/O, LSP stdio, Windows/Linux e2e are NOT covered.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File dogfood\editor-core\verify.ps1
#   ... -JsonOut docs\l9.5\gl-06-dogfood-d0-2026-12-22.json
#   ... -CheckOnly     # exit 1 if tests fail or a module is missing
# ASCII-only on purpose (PS 5.1 safe without BOM).
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path,
    [string]$Lanc = "",
    [string]$JsonOut = "",
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Continue'

$src = Join-Path $Root 'dogfood\editor-core\src'
if (-not (Test-Path $src)) { Write-Error "missing $src"; exit 2 }

$cands = @()
if ($Lanc) { $cands += $(if ([IO.Path]::IsPathRooted($Lanc)) { $Lanc } else { Join-Path $Root $Lanc }) }
$cands += @(
    (Join-Path $Root 'target\debug\lanc.exe'), (Join-Path $Root 'target\debug\lanc'),
    (Join-Path $Root 'target\release\lanc.exe'), (Join-Path $Root 'target\release\lanc')
)
$bin = $null
foreach ($c in $cands) { if (Test-Path $c) { $bin = (Resolve-Path $c).Path; break } }
if (-not $bin) { Write-Error 'no lanc binary found (pass -Lanc <path> or build target/debug/lanc)'; exit 2 }

function Run-Native([string]$exe, [string[]]$argv, [string]$cwd) {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $exe
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.CreateNoWindow = $true
    $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
    $psi.StandardErrorEncoding = [Text.Encoding]::UTF8
    if ($cwd) { $psi.WorkingDirectory = $cwd }
    $quoted = @()
    foreach ($a in $argv) {
        if ($a -match '[\s"]') { $quoted += '"' + ($a -replace '"', '\"') + '"' } else { $quoted += $a }
    }
    $psi.Arguments = ($quoted -join ' ')
    $p = New-Object System.Diagnostics.Process
    $p.StartInfo = $psi
    [void]$p.Start()
    $soTask = $p.StandardOutput.ReadToEndAsync()
    $seTask = $p.StandardError.ReadToEndAsync()
    $p.WaitForExit()
    return [pscustomobject]@{ exit = $p.ExitCode; stdout = $soTask.Result; stderr = $seTask.Result }
}

$sw = [System.Diagnostics.Stopwatch]::StartNew()
$res = Run-Native $bin @('test', $src) $Root
$sw.Stop()
$combined = $res.stdout + "`n" + $res.stderr
$m = [regex]::Match($combined, 'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed')
$passed = -1; $failed = -1
if ($m.Success) { $passed = [int]$m.Groups[2].Value; $failed = [int]$m.Groups[3].Value }
$okLines = @([regex]::Matches($combined, '(?m)^test [^\r\n]+ \.\.\. ok\s*$')).Count
$failLines = @([regex]::Matches($combined, '(?m)^test [^\r\n]+ \.\.\. FAILED')).Count

# Module stats: lines, blank, tests, test-section lines, approx code lines.
$modules = @()
$totLines = 0; $totBlank = 0; $totTests = 0; $totTestLines = 0
foreach ($f in (Get-ChildItem $src -Filter '*.man' -File | Sort-Object Name)) {
    $l = @(Get-Content $f.FullName -Encoding UTF8)
    $total = $l.Count
    $blank = @($l | Where-Object { $_.Trim() -eq '' }).Count
    $tests = @($l | Where-Object { $_ -match '^#\[test\]' }).Count
    $testSection = 0
    for ($i = 0; $i -lt $l.Count; $i++) {
        if ($l[$i] -match '^//\s*-+\s*tests') { $testSection = $i + 1; break }
    }
    $testLines = 0
    if ($testSection -gt 0) { $testLines = $total - $testSection + 1 }
    $codeLines = $total - $blank - $testLines
    $modules += [ordered]@{ file = $f.Name; lines = $total; blank = $blank; tests = $tests; test_lines = $testLines; code_lines_approx = $codeLines }
    $totLines += $total; $totBlank += $blank; $totTests += $tests; $totTestLines += $testLines
}

$testOk = ($res.exit -eq 0 -and $failed -eq 0 -and $passed -gt 0)
Write-Host '== dogfood D0 verify (GL-06) =='
Write-Host ("lanc={0}" -f $bin)
Write-Host ("lanc test dogfood\editor-core\src -> exit={0}  passed={1}  failed={2}  ok_lines={3}  failed_lines={4}  elapsed={5}s" -f $res.exit, $passed, $failed, $okLines, $failLines, [math]::Round($sw.Elapsed.TotalSeconds, 2))
foreach ($mod in $modules) { Write-Host ("  {0,-18} lines={1,4}  tests={2}  test_lines={3,4}  code_lines~={4,4}" -f $mod.file, $mod.lines, $mod.tests, $mod.test_lines, $mod.code_lines_approx) }
Write-Host ("TOTAL: modules={0} lines={1} (test_lines={2}, code_lines~={3}, blank={4}) tests={5}  ->  {6}" -f $modules.Count, $totLines, $totTestLines, ($totLines - $totBlank - $totTestLines), $totBlank, $totTests, $(if ($testOk) { 'PASS' } else { 'FAIL' }))
if (-not $testOk) { Write-Host '--- captured output (tail) ---'; ($combined -split "`r?`n" | Select-Object -Last 20) | ForEach-Object { Write-Host $_ } }

if ($JsonOut) {
    $outPath = if ([IO.Path]::IsPathRooted($JsonOut)) { $JsonOut } else { Join-Path $Root $JsonOut }
    $dir = Split-Path -Parent $outPath
    if ($dir -and -not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $gitHead = ''
    try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = '' }
    $obj = [ordered]@{
        kind = 'man-dogfood-d0/1'
        generated_at = (Get-Date).ToString('o')
        git_head = $gitHead
        root = $Root
        scope = 'GL-06 D0 only: pure in-memory modules under dogfood/editor-core/src; lanc test directory discovery; no GL-08 file/process I/O, no QEMU, no cargo'
        lanc = [ordered]@{ path = $bin; mtime = (Get-Item $bin).LastWriteTime.ToString('o') }
        test_run = [ordered]@{ exit = $res.exit; passed = $passed; failed = $failed; ok_lines = $okLines; failed_lines = $failLines; elapsed_seconds = [math]::Round($sw.Elapsed.TotalSeconds, 2); output_tail = @($combined -split "`r?`n" | Where-Object { $_.Trim() -ne '' } | Select-Object -Last 12) }
        modules = $modules
        totals = [ordered]@{ modules = $modules.Count; lines = $totLines; blank = $totBlank; test_lines = $totTestLines; code_lines_approx = ($totLines - $totBlank - $totTestLines); tests = $totTests }
        ok = $testOk
    }
    [IO.File]::WriteAllText($outPath, ($obj | ConvertTo-Json -Depth 8), (New-Object Text.UTF8Encoding($false)))
    Write-Host "WROTE $outPath"
}

if (-not $testOk) { exit 1 }
exit 0
