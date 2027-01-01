# manual-reference-check.ps1 -- GL-05 reference manual (docs/manual/01..13) runnable-example check.
#
# Scans chapters 01-13 (ASCII filename prefix 01-..13-) for fenced blocks tagged ```man
# (complete host programs; planned/negative/QEMU/fragment examples must use ```text and are not run).
# For each ```man block: writes a temp .man file, runs `lanc --run`, requires exit 0, records stdout.
# Read-only for the repo except -JsonOut (evidence JSON). No cargo/gate/QEMU/network.
# ASCII-only script (PS 5.1 safe).
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-reference-check.ps1 -JsonOut docs\l9.5\gl-05-reference-check-2027-01-01.json
# Exit: 0 all man blocks run OK; 1 any failed / no blocks; 2 setup error.
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Lanc = "",
    [string]$JsonOut = "",
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Continue'

function Read-Utf8([string]$p) {
    $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
    return $t.TrimStart([char]0xFEFF)
}

if (-not $Lanc) {
    foreach ($c in @((Join-Path $Root 'target\debug\lanc.exe'), (Join-Path $Root 'target\debug\lanc'), (Join-Path $Root 'target\release\lanc.exe'), (Join-Path $Root 'target\release\lanc'))) {
        if (Test-Path $c) { $Lanc = (Resolve-Path $c).Path; break }
    }
}
if (-not $Lanc -or -not (Test-Path $Lanc)) { Write-Host '[FAIL] lanc not found (build it first, or pass -Lanc <path>)'; exit 2 }

$manualDir = Join-Path $Root 'docs\manual'
$chapters = @(Get-ChildItem -LiteralPath $manualDir -Filter '*.md' -File | Where-Object { $_.Name -match '^(0[1-9]|1[0-3])-' } | Sort-Object Name)
if ($chapters.Count -eq 0) { Write-Host '[FAIL] no reference chapters 01-..13- found'; exit 2 }

$gitHead = ''
try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = '' }

$work = Join-Path ([IO.Path]::GetTempPath()) ('man-refcheck-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $work | Out-Null

$results = @()
$failed = 0
$manTotal = 0
$chapterCount = 0
foreach ($f in $chapters) {
    $chapterCount += 1
    $lines = @(Get-Content -LiteralPath $f.FullName -Encoding UTF8)
    $inFence = $false
    $lang = ''
    $start = 0
    $body = New-Object System.Collections.Generic.List[string]
    for ($i = 0; $i -lt $lines.Count; $i++) {
        $ln = $lines[$i]
        if ($ln -match '^```(.*)$') {
            if (-not $inFence) {
                $inFence = $true; $lang = $Matches[1].Trim(); $start = $i + 1; $body.Clear()
            } else {
                $inFence = $false
                if ($lang -eq 'man') {
                    $manTotal += 1
                    $text = ($body -join "`n")
                    $first = ''
                    foreach ($b in $body) { if ($b.Trim().Length -gt 0) { $first = $b.Trim(); break } }
                    $tmp = Join-Path $work ("ch-{0}-l{1}.man" -f $f.BaseName.Substring(0, 2), $start)
                    [IO.File]::WriteAllText($tmp, $text + "`n", (New-Object System.Text.UTF8Encoding($false)))
                    $out = ''
                    $code = -1
                    try {
                        $out = (& $Lanc --run $tmp 2>&1 | Out-String)
                        $code = $LASTEXITCODE
                    } catch {
                        $out = [string]$_.Exception.Message
                        $code = -1
                    }
                    $ok = ($code -eq 0)
                    if (-not $ok) { $failed += 1 }
                    $tag = if ($ok) { 'PASS' } else { 'FAIL' }
                    $outOne = (($out -replace "`r", '') -replace "`n", ' | ').Trim()
                    if ($outOne.Length -gt 300) { $outOne = $outOne.Substring(0, 300) + '...' }
                    Write-Host ("[{0}] {1} L{2}-{3} exit={4} out={5}" -f $tag, $f.Name, $start, ($i + 1), $code, $outOne)
                    $results += [ordered]@{
                        chapter = $f.Name; start_line = $start; end_line = ($i + 1); first_line = $first
                        exit = $code; passed = $ok; stdout = $outOne
                    }
                }
            }
            continue
        }
        if ($inFence) { $body.Add($ln) }
    }
    if ($inFence) { Write-Host ("[FAIL] {0}: unbalanced fence" -f $f.Name); $failed += 1 }
}

try { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue } catch { }

$total = $manTotal
$passed = $total - $failed
$resultWord = if ($failed -eq 0 -and $total -gt 0) { 'PASS' } else { 'FAIL' }
Write-Host ("== manual-reference-check: chapters={0} man_blocks={1} passed={2} failed={3} -> {4} ==" -f $chapterCount, $total, $passed, $failed, $resultWord)

if ($JsonOut) {
    $jsonPath = if ([IO.Path]::IsPathRooted($JsonOut)) { $JsonOut } else { Join-Path $Root $JsonOut }
    $ev = [ordered]@{
        kind = 'man-reference-check/1'
        generated_at = (Get-Date).ToString('yyyy-MM-dd HH:mm:ss zzz')
        git_head = $gitHead
        lanc = $Lanc
        scope = 'docs/manual/01..13: every ```man fenced block is a complete host program and was run with lanc --run (exit 0 required). text fences (planned/negative/QEMU/fragments) are NOT run.'
        totals = [ordered]@{ chapters = $chapterCount; man_blocks = $total; passed = $passed; failed = $failed }
        results = $results
        result = $resultWord
    }
    $json = $ev | ConvertTo-Json -Depth 8
    if (-not $json.EndsWith("`n")) { $json += "`n" }
    [IO.File]::WriteAllText($jsonPath, $json, (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "WROTE $JsonOut"
}

if ($failed -gt 0 -or $total -eq 0) {
    Write-Host "RESULT: FAIL"
    exit 1
}
Write-Host "RESULT: PASS"
exit 0
