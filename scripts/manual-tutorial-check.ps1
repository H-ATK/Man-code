# manual-tutorial-check.ps1 -- GL-05: check the tutorial's complete example blocks with the built lanc.
#
# What it checks:
#   docs/manual/00-零基础教程.md fenced code blocks that contain `fn main() i64`
#   and are not explicitly marked as planned/negative (skip blocks containing U+2B1C or U+274C).
#   Each selected block is written to a temp .man file and run through `lanc --check`.
#   NOTE: snippets without `fn main` (e.g. top-level `let`/`for` demos) are NOT checked by design;
#         they are teaching fragments. QEMU/asm/Cap blocks that need freestanding/QEMU are not run here.
#   This script only proves "the complete program blocks type-check"; it is NOT a run/output test
#   (run/output is covered by scripts/manual-verify.ps1 for docs/manual/examples/).
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-tutorial-check.ps1
#   ... -JsonOut docs\l9.5\gl-05-tutorial-blocks-2026-12-22.json
#   ... -CheckOnly     # exit 1 on any failed block
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Lanc = "",
    [string]$Doc = "docs\manual\00-零基础教程.md",
    [string]$JsonOut = "",
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Continue'

function Read-Utf8([string]$p) {
    $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
    return $t.TrimStart([char]0xFEFF)
}

$cands = @()
if ($Lanc) { $cands += $(if ([IO.Path]::IsPathRooted($Lanc)) { $Lanc } else { Join-Path $Root $Lanc }) }
$cands += @(
    (Join-Path $Root 'target\debug\lanc.exe'), (Join-Path $Root 'target\debug\lanc'),
    (Join-Path $Root 'target\release\lanc.exe'), (Join-Path $Root 'target\release\lanc')
)
$bin = $null
foreach ($c in $cands) { if (Test-Path $c) { $bin = (Resolve-Path $c).Path; break } }
if (-not $bin) { Write-Error 'no lanc binary found (build it first, or pass -Lanc <path>)'; exit 2 }

$docPath = if ([IO.Path]::IsPathRooted($Doc)) { $Doc } else { Join-Path $Root $Doc }
if (-not (Test-Path $docPath)) { Write-Error "missing $docPath"; exit 2 }
$lines = (Read-Utf8 $docPath) -split "`n"

# Split fenced blocks (``` fences). Track 1-based line numbers.
$blocks = @()
$inFence = $false
$start = 0
$cur = @()
for ($i = 0; $i -lt $lines.Count; $i++) {
    $l = $lines[$i]
    if ($l -match '^```') {
        if (-not $inFence) {
            $inFence = $true; $start = $i + 1; $cur = @()
        } else {
            $inFence = $false
            $blocks += [pscustomobject]@{ Start = $start; End = $i + 1; Lines = $cur }
        }
        continue
    }
    if ($inFence) { $cur += $l }
}

$tmpDir = Join-Path ([IO.Path]::GetTempPath()) ("manual-tutorial-check-" + [guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Force -Path $tmpDir)
$results = @()
try {
    foreach ($b in $blocks) {
        $text = ($b.Lines -join "`n")
        if ($text -notmatch 'fn main\(\) i64') { continue }
        if ($text.Contains([string][char]0x2B1C) -or $text.Contains([string][char]0x274C)) { continue }
        $file = Join-Path $tmpDir ("block-" + $b.Start + ".man")
        [IO.File]::WriteAllText($file, $text + "`n", (New-Object Text.UTF8Encoding($false)))
        $out = (& $bin --check $file 2>&1 | Out-String)
        $codes = @([regex]::Matches($out, '(?:E|W)-[A-Z0-9-]+') | ForEach-Object { $_.Value } | Sort-Object -Unique)
        $results += [pscustomobject]@{
            block = ("L{0}-L{1}" -f $b.Start, $b.End)
            first_line = (($b.Lines | Where-Object { $_.Trim() -ne '' } | Select-Object -First 1) + '').Trim()
            exit = $LASTEXITCODE
            ok = ($LASTEXITCODE -eq 0)
            codes = $codes
            detail = (($out -replace '\r?\n', ' | ').Trim())
        }
    }
} finally {
    Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
}

$passed = @($results | Where-Object { $_.ok }).Count
$failed = @($results | Where-Object { -not $_.ok }).Count

Write-Host '== manual-tutorial-check (GL-05) =='
Write-Host ("lanc={0}" -f $bin)
Write-Host ("complete `fn main() i64` blocks: {0}  passed={1}  failed={2}" -f $results.Count, $passed, $failed)
foreach ($r in $results) {
    $tag = if ($r.ok) { 'PASS' } else { 'FAIL' }
    $extra = if ($r.ok) { '' } else { ' | ' + (($r.codes | Select-Object -First 4) -join ',') }
    Write-Host ("  [{0}] {1}  {2}{3}" -f $tag, $r.block, $r.detail.Substring(0, [Math]::Min(70, $r.detail.Length)), $extra)
}
Write-Host ("RESULT: {0}  ->  {1}" -f $(if ($failed -eq 0) { 'PASS' } else { 'FAIL' }), $(if ($failed -eq 0) { 'all complete blocks type-check' } else { 'see FAIL blocks' }))

if ($JsonOut) {
    $outPath = if ([IO.Path]::IsPathRooted($JsonOut)) { $JsonOut } else { Join-Path $Root $JsonOut }
    $dir = Split-Path -Parent $outPath
    if ($dir -and -not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $gitHead = ''
    try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = '' }
    $obj = [ordered]@{
        kind = 'man-manual-tutorial-check/1'
        generated_at = (Get-Date).ToString('o')
        git_head = $gitHead
        root = $Root
        doc = 'docs/manual/00-零基础教程.md'
        lanc = [ordered]@{ path = $bin; mtime = (Get-Item $bin).LastWriteTime.ToString('o') }
        scope = 'fenced blocks containing fn main() i64, excluding blocks marked planned/negative (U+2B1C/U+274C); --check only (no run, no output compare)'
        totals = [ordered]@{ blocks = $results.Count; passed = $passed; failed = $failed }
        results = $results
    }
    [IO.File]::WriteAllText($outPath, ($obj | ConvertTo-Json -Depth 8), (New-Object Text.UTF8Encoding($false)))
    Write-Host "WROTE $outPath"
}

if ($failed -gt 0) { exit 1 }
if ($CheckOnly -and $failed -gt 0) { exit 1 }
exit 0
