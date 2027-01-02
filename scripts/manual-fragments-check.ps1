# manual-fragments-check.ps1 -- GL-05: inventory + invariant check for tutorial code fences (NOT a per-fragment type-check).
#
# Why not "check every fragment": most blocks in 00-零基础教程.md are partial snippets (missing fn main / imports /
# context), shell/QEMU commands, or expected output. They cannot be type-checked standalone without synthesizing a
# context; that remains open (documented in docs/l9.5/gl-05-fragments-2026-12-22.md). This script instead:
#   - inventories every fenced block (line span, lang, first line, category);
#   - checks invariants: fences balanced; complete `fn main` blocks count == tutorial-blocks JSON and all pass;
#     no old `print "..."` / `#` comment / `@@`-only in complete blocks; planned (⬜/❌) blocks are not counted as complete;
#   - lists remaining fragments so "top-level fragments per-example" stays visible (not silently claimed).
# Read-only; does not run lanc/cargo/QEMU/network.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-fragments-check.ps1 -JsonOut docs\l9.5\gl-05-fragments-2026-12-22.json
# Exit: 0 invariants OK; 1 invariant failed; 2 setup error. ASCII-only (PS 5.1 BOM-less safe).
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Doc = "",
    [string]$TutorialJson = "docs\l9.5\gl-05-tutorial-blocks-2027-01-01-v036.json",
    [string]$JsonOut = "docs\l9.5\gl-05-fragments-2026-12-22.json"
)

$ErrorActionPreference = "Continue"
# ASCII-only script: default doc is auto-detected (00-*.md) so no non-ASCII literal is needed here.
if (-not $Doc) {
    $cand = Get-ChildItem (Join-Path $Root "docs\manual") -Filter "00-*.md" -File -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cand) { $Doc = $cand.FullName }
}
$docPath = if ([IO.Path]::IsPathRooted($Doc)) { $Doc } else { Join-Path $Root $Doc }
$tutPath = if ([IO.Path]::IsPathRooted($TutorialJson)) { $TutorialJson } else { Join-Path $Root $TutorialJson }
if (-not $Doc -or -not (Test-Path $docPath)) { Write-Host "[FAIL] doc not found: $docPath"; exit 2 }
$lines = Get-Content $docPath -Encoding UTF8
$gitHead = ""
try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = "" }

$blocks = @()
$inFence = $false
$fenceStart = 0
$fenceLang = ""
$lang = ""
$body = @()
for ($i = 0; $i -lt $lines.Count; $i++) {
    $ln = $lines[$i]
    if ($ln -match '^```(.*)$') {
        if (-not $inFence) {
            $inFence = $true
            $fenceStart = $i + 1
            $fenceLang = $Matches[1].Trim()
            $body = @()
        } else {
            $inFence = $false
            $text = ($body -join "`n")
            $before = ""
            if ($fenceStart -ge 3) { $before = (($lines[($fenceStart - 3)..($fenceStart - 2)]) -join " ") }
            $markerWindow = $before + "`n" + $text
            $planned = ($markerWindow -match [string][char]0x2B1C) -or ($markerWindow -match [string][char]0x274C)
            $hasMain = ($text -match '(?m)^\s*fn\s+main\s*\(')
            $hasEntry = ($text -match '#\[entry\]')
            $hasFn = ($text -match '(?m)^\s*(unsafe\s+)?fn\s')
            $hasCmd = ($text -match '(?m)^\s*(lanc\s|qemu-system|cd\s|python\s|powershell\s)')
            $cat = "fragment-other"
            if ($hasMain -and $planned) { $cat = "planned-main" }
            elseif ($hasMain) { $cat = "complete-main" }
            elseif ($hasEntry) { $cat = "entry-qemu" }
            elseif ($hasCmd) { $cat = "command" }
            elseif ($planned) { $cat = "planned-fragment" }
            elseif ($hasFn) { $cat = "fragment-fn" }
            $first = ""
            if ($body.Count -gt 0) { $first = ([string]$body[0]).Trim() }
            $blocks += [pscustomobject]@{
                index = $blocks.Count + 1
                start_line = $fenceStart
                end_line = $i + 1
                lang = $fenceLang
                category = $cat
                lines = $body.Count
                planned = $planned
                has_fn_main = $hasMain
                has_entry = $hasEntry
                first_line = $first
                text = $text
            }
        }
        continue
    }
    if ($inFence) { $body += $ln }
}

$fences = @($lines | Where-Object { $_ -match '^```' }).Count
$cats = [ordered]@{}
foreach ($b in $blocks) {
    if (-not $cats.Contains($b.category)) { $cats[$b.category] = 0 }
    $cats[$b.category] = [int]$cats[$b.category] + 1
}
$complete = @($blocks | Where-Object { $_.category -eq 'complete-main' })
$plannedMain = @($blocks | Where-Object { $_.category -eq 'planned-main' })

$inv = @()
function Add-Inv([string]$id, [bool]$ok, [string]$detail) {
    $script:inv += [pscustomobject]@{ id = $id; ok = $ok; detail = $detail }
}
Add-Inv 'fences_even' (($fences % 2) -eq 0 -and -not $inFence) ("fence markers=$fences; inFence=$inFence")
$tut = $null
if (Test-Path $tutPath) { try { $tut = Get-Content $tutPath -Raw -Encoding UTF8 | ConvertFrom-Json } catch { $tut = $null } }
$tutBlocks = -1; $tutPassed = -1
if ($null -ne $tut) {
    if ($null -ne $tut.totals) { $tutBlocks = [int]$tut.totals.blocks; $tutPassed = [int]$tut.totals.passed }
}
Add-Inv 'complete_main_count_equals_tutorial_json' (($tutBlocks -eq $complete.Count) -and ($complete.Count -eq $tutPassed)) ("complete-main=$($complete.Count); tutorial-json blocks=$tutBlocks passed=$tutPassed")
$allPassed = $false
if ($null -ne $tut -and $null -ne $tut.totals) { $allPassed = ([int]$tut.totals.failed -eq 0) -and ($tutBlocks -gt 0) }
Add-Inv 'tutorial_json_all_passed' $allPassed ("tutorial-json failed=" + $(if ($null -ne $tut -and $null -ne $tut.totals) { $tut.totals.failed } else { "n/a" }))
$oldPrint = @($blocks | Where-Object { $_.text -match '(?m)^\s*print\s+"' }).Count
Add-Inv 'no_old_print_in_fences' ($oldPrint -eq 0) ("old print in fences=$oldPrint")
$hashCmt = @($blocks | Where-Object { $_.category -ne 'command' -and $_.text -match '(?m)^\s*#\s' }).Count
Add-Inv 'no_hash_comments_in_code_fences' ($hashCmt -eq 0) ("hash comment lines in non-command fences=$hashCmt (shell `#` comments in command blocks are allowed)")
Add-Inv 'planned_main_not_counted' ($plannedMain.Count -eq 0) ("planned-main blocks=$($plannedMain.Count) (must be 0 or excluded from complete)")

$fail = @($inv | Where-Object { -not $_.ok }).Count
Write-Host ("== manual-fragments: blocks={0} fences={1} complete-main={2} entry-qemu={3} command={4} planned={5} fragments={6} ==" -f $blocks.Count, $fences, $complete.Count, [int]$cats['entry-qemu'], [int]$cats['command'], (@($blocks | Where-Object { $_.planned })).Count, (@($blocks | Where-Object { $_.category -match 'fragment' -and -not $_.planned })).Count)
foreach ($c in $cats.Keys) { Write-Host ("  {0,-18} {1}" -f $c, $cats[$c]) }
foreach ($x in $inv) { Write-Host ("  [{0}] {1}: {2}" -f $(if ($x.ok) { 'OK' } else { 'FAIL' }), $x.id, $x.detail) }
Write-Host ("RESULT: {0} failed invariant(s) -> {1}" -f $fail, $(if ($fail -eq 0) { 'PASS' } else { 'FAIL' }))

if ($JsonOut) {
    $outPath = if ([IO.Path]::IsPathRooted($JsonOut)) { $JsonOut } else { Join-Path $Root $JsonOut }
    $dir = Split-Path -Parent $outPath
    if (-not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $obj = [ordered]@{
        kind = 'man-manual-fragments/1'
        generated_at = (Get-Date).ToString('o')
        git_head = $gitHead
        doc = (Split-Path -Leaf $docPath)
        scope = 'inventory + invariant check of tutorial code fences; NOT a per-fragment type-check (partial snippets/commands/output cannot be checked standalone); complete fn main blocks are checked by manual-tutorial-check.ps1'
        totals = [ordered]@{ blocks = $blocks.Count; fence_markers = $fences; categories = $cats; complete_main = $complete.Count; entry_qemu = [int]$cats['entry-qemu']; command = [int]$cats['command']; planned = (@($blocks | Where-Object { $_.planned })).Count; fragments = (@($blocks | Where-Object { $_.category -match 'fragment' -and -not $_.planned })).Count; old_print = $oldPrint; hash_comments = $hashCmt }
        invariants = $inv
        ok = ($fail -eq 0)
        failed = $fail
        blocks = @($blocks | ForEach-Object { [ordered]@{ index = $_.index; start_line = $_.start_line; end_line = $_.end_line; lang = $_.lang; category = $_.category; lines = $_.lines; planned = $_.planned; has_fn_main = $_.has_fn_main; has_entry = $_.has_entry; first_line = $_.first_line } })
        open_items = @('top-level fragments per-example type-check (needs context/templates; not done)', 'clean Windows VM / Linux / real hardware verification (ENV_BLOCKED)', 'QEMU examples are checked separately by manual-qemu-verify.ps1 (QEMU target only)')
    }
    [IO.File]::WriteAllText($outPath, ($obj | ConvertTo-Json -Depth 8), (New-Object Text.UTF8Encoding($false)))
    Write-Host ("WROTE " + $outPath)
}

if ($fail -gt 0) { exit 1 }
exit 0
