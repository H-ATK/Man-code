# contract-cli.ps1 -- GL-07 read-only CLI contract diff (lanc --help / source dispatch vs 18 section 8).
#
# Sources:
#   target/debug/lanc(.exe) --help  and  lanc test --help   (user-facing contract)
#   crates/lanc/src/main.rs                                  (shipped subcommand dispatch)
#   crates/lanc/src/cli.rs                                   (subcommand_help table)
#   设计文档/18-附录...md                                    section 8 (8.1 commands, 8.2 flags)
# Read-only: never edits any file except optional -JsonOut.
# NOTE: needs a built lanc binary; pass -Lanc <path> or build target/debug/lanc first.
#       Long flags only (--xxx); short flags (-o/-g/-O*) are reported as not covered.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-cli.ps1
#   ... -Lanc target\debug\lanc.exe -JsonOut docs\l9.5\gl-07-contract-cli-2026-12-22.json
#   ... -CheckOnly     # exit 1 on FAIL-severity drift
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Lanc = "",
    [string]$DesignDoc = "",
    [string]$JsonOut = "",
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Continue'

function Read-Utf8([string]$p) {
    $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
    return $t.TrimStart([char]0xFEFF)
}

function Get-Section([string]$doc, [string]$from, [string]$to) {
    $i = $doc.IndexOf($from)
    if ($i -lt 0) { return $null }
    $j = $doc.IndexOf($to, $i)
    if ($j -lt 0) { return $doc.Substring($i) }
    return $doc.Substring($i, $j - $i)
}

function Get-LongFlags([string]$text) {
    $out = @()
    foreach ($m in [regex]::Matches($text, '--[a-z][a-z0-9-]*')) { $out += $m.Value }
    return @($out | Sort-Object -Unique)
}

if (-not $DesignDoc) { $DesignDoc = Join-Path $Root '设计文档\18-附录：诊断码、属性、关键字、CLI总表.md' }
$mainPath = Join-Path $Root 'crates\lanc\src\main.rs'
$cliPath = Join-Path $Root 'crates\lanc\src\cli.rs'
foreach ($p in @($mainPath, $cliPath, $DesignDoc)) { if (-not (Test-Path $p)) { Write-Error "missing $p"; exit 2 } }

# --- locate lanc binary -----------------------------------------------------
$cands = @()
if ($Lanc) {
    $cands += $(if ([IO.Path]::IsPathRooted($Lanc)) { $Lanc } else { Join-Path $Root $Lanc })
}
$cands += @(
    (Join-Path $Root 'target\debug\lanc.exe'), (Join-Path $Root 'target\debug\lanc'),
    (Join-Path $Root 'target\release\lanc.exe'), (Join-Path $Root 'target\release\lanc')
)
$bin = $null
foreach ($c in $cands) { if (Test-Path $c) { $bin = (Resolve-Path $c).Path; break } }
if (-not $bin) { Write-Error 'no lanc binary found (build it first, or pass -Lanc <path>)'; exit 2 }

$helpOut = (& $bin --help 2>$null | Out-String)
$helpExit = $LASTEXITCODE
$testHelpOut = (& $bin test --help 2>$null | Out-String)
$testHelpExit = $LASTEXITCODE

# --- subcommands from source dispatch --------------------------------------
$mainSrc = Read-Utf8 $mainPath
$dispatched = @()
foreach ($m in [regex]::Matches($mainSrc, 'if args\[0\] == "([a-z][a-z0-9-]*)"')) {
    if ($m.Groups[1].Value -ne 'help') { $dispatched += $m.Groups[1].Value }
}
$dispatched = @($dispatched | Sort-Object -Unique)

$cliSrc = Read-Utf8 $cliPath
$subHelp = @()
$m = [regex]::Match($cliSrc, 'pub\(crate\) fn subcommand_help\(cmd: &str\) -> Option<&''static str> \{(.*?)\n\}', [Text.RegularExpressions.RegexOptions]::Singleline)
if ($m.Success) {
    foreach ($x in [regex]::Matches($m.Groups[1].Value, '(?m)^\s*"([a-z][a-z0-9-]*)" =>')) { $subHelp += $x.Groups[1].Value }
}

# --- doc section 8 ----------------------------------------------------------
$doc = Read-Utf8 $DesignDoc
$sec8 = Get-Section $doc '## 8. ' '## 9. '
$sec81 = Get-Section $sec8 '### 8.1' '### 8.2'
if ($null -eq $sec81) { Write-Error 'cannot locate 8.1 in design doc 18'; exit 2 }

$docCommands = @()
foreach ($rm in [regex]::Matches($sec81, '(?m)^\|\s*`([^`]+)`[^|]*\|')) {
    $cell = $rm.Groups[1].Value
    $cm = [regex]::Match($cell, '^lanc\s+([a-z][a-z0-9-]*)')
    if ($cm.Success) { $docCommands += $cm.Groups[1].Value }
}
$docCommands = @($docCommands | Sort-Object -Unique)
$docCountList = @()
$docCountClaim = $null
$m = [regex]::Match($sec81, '子命令共 \*\*(\d+)\s*个\*\*：([^。\n]*)')
if ($m.Success) {
    $docCountClaim = [int]$m.Groups[1].Value
    foreach ($x in [regex]::Matches($m.Groups[2].Value, '`([^`]+)`')) {
        $w = ($x.Groups[1].Value -split '\s+')[0]
        if ($w -match '^[a-z][a-z0-9-]*$') { $docCountList += $w }
    }
    $docCountList = @($docCountList | Sort-Object -Unique)
}

$docFlags = @(Get-LongFlags $sec8 | Where-Object { $_ -ne '--emit' -and $_ -ne '--bogus' })
$helpFlagsMain = @(Get-LongFlags $helpOut)
$helpFlagsTest = if ($testHelpExit -eq 0) { @(Get-LongFlags $testHelpOut) } else { @() }
$helpFlags = @(@($helpFlagsMain + $helpFlagsTest) | Sort-Object -Unique)

$drift = @()
function Add-Drift([string]$id, [string]$severity, [string]$detail) {
    $script:drift += [pscustomobject]@{ id = $id; severity = $severity; detail = $detail }
}

# --- checks -----------------------------------------------------------------
if ($helpExit -ne 0) { Add-Drift 'help_exit' 'fail' ("lanc --help exit = {0} (expected 0)" -f $helpExit) }
if ($testHelpExit -ne 0) { Add-Drift 'test_help_exit' 'fail' ("lanc test --help exit = {0} (expected 0)" -f $testHelpExit) }

$missingInDoc = @($dispatched | Where-Object { $docCommands -notcontains $_ })
$extraInDoc = @($docCommands | Where-Object { $dispatched -notcontains $_ })
if ($missingInDoc.Count -gt 0) { Add-Drift 'subcommands_missing_in_doc' 'fail' ("shipped subcommands absent from 18 section 8.1 table: " + ($missingInDoc -join ', ')) }
if ($extraInDoc.Count -gt 0) { Add-Drift 'doc_subcommands_not_shipped' 'fail' ("18 section 8.1 table lists commands not dispatched by main.rs: " + ($extraInDoc -join ', ')) }
if ($null -ne $docCountClaim) {
    if ($docCountClaim -ne $dispatched.Count) {
        Add-Drift 'subcommand_count_claim' 'fail' ("18 says '子命令共 {0} 个', main.rs dispatches {1}: {2}" -f $docCountClaim, $dispatched.Count, ($dispatched -join ', '))
    }
    $listMissing = @($dispatched | Where-Object { $docCountList -notcontains $_ })
    if ($listMissing.Count -gt 0) {
        Add-Drift 'subcommand_count_list_missing' 'fail' ("18 count sentence omits shipped subcommands: " + ($listMissing -join ', '))
    }
} else {
    Add-Drift 'subcommand_count_claim_missing' 'info' '18 section 8.1 has no "子命令共 N 个" sentence (cannot cross-check count)'
}

foreach ($c in $dispatched) {
    if ($helpOut -notmatch ('(?<![A-Za-z0-9_-])' + [regex]::Escape($c) + '(?![A-Za-z0-9_-])')) {
        if ($c -eq 'termcheck') {
            Add-Drift 'shipped_not_in_help_termcheck' 'warn' 'termcheck is shipped (main.rs) but absent from --help; 18 section 8.1 already marks it "未写 usage" -- either add to help or keep documented gap'
        } else {
            Add-Drift "shipped_not_in_help_$c" 'fail' ("shipped subcommand '$c' is absent from --help")
        }
    }
}

$helpOnly = @($helpFlags | Where-Object { $docFlags -notcontains $_ })
$docOnly = @($docFlags | Where-Object { $helpFlags -notcontains $_ })
if ($helpOnly.Count -gt 0) { Add-Drift 'flags_missing_in_doc' 'fail' ("long flags in --help but not in 18 section 8: " + ($helpOnly -join ', ')) }
if ($docOnly.Count -gt 0) { Add-Drift 'doc_flags_not_in_help' 'fail' ("long flags in 18 section 8 but not in --help: " + ($docOnly -join ', ')) }

$subHelpMissing = @($dispatched | Where-Object { $subHelp -notcontains $_ })
if ($subHelpMissing.Count -gt 0) {
    Add-Drift 'subcommand_help_table_gaps' 'info' ("no cli::subcommand_help entry (may print help elsewhere): " + ($subHelpMissing -join ', '))
}

# Binary freshness: newest source under crates/lanc/src vs binary.
$binMtime = (Get-Item $bin).LastWriteTime
$srcMtime = (Get-ChildItem (Join-Path $Root 'crates\lanc\src') -Filter '*.rs' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).LastWriteTime
$srcCratesMtime = (Get-ChildItem (Join-Path $Root 'crates') -Recurse -Filter '*.rs' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).LastWriteTime
$stale = ($binMtime -lt $srcCratesMtime)
if ($stale) {
    Add-Drift 'binary_stale' 'warn' ("lanc binary ({0}) is older than newest crate source ({1}); rebuild for an authoritative CLI contract" -f $binMtime.ToString('yyyy-MM-dd HH:mm:ss'), $srcCratesMtime.ToString('yyyy-MM-dd HH:mm:ss'))
}

$failCount = @($drift | Where-Object { $_.severity -eq 'fail' }).Count
$warnCount = @($drift | Where-Object { $_.severity -eq 'warn' }).Count
$infoCount = @($drift | Where-Object { $_.severity -eq 'info' }).Count

Write-Host '== contract-cli (GL-07) =='
Write-Host ("lanc={0} (mtime {1})  help_exit={2}  test_help_exit={3}" -f $bin, $binMtime.ToString('yyyy-MM-dd HH:mm:ss'), $helpExit, $testHelpExit)
Write-Host ("dispatched={0}: {1}" -f $dispatched.Count, ($dispatched -join ', '))
Write-Host ("doc 8.1 subcommands={0}: {1}" -f $docCommands.Count, ($docCommands -join ', '))
Write-Host ("help long flags={0}  doc long flags={1}" -f $helpFlags.Count, $docFlags.Count)
foreach ($d in $drift) { Write-Host ("  [{0}] {1}: {2}" -f $d.severity.ToUpper(), $d.id, $d.detail) }
Write-Host ("RESULT: {0} fail, {1} warn, {2} info  ->  {3}" -f $failCount, $warnCount, $infoCount, $(if ($failCount -eq 0) { 'PASS' } else { 'DRIFT' }))

if ($JsonOut) {
    $outPath = if ([IO.Path]::IsPathRooted($JsonOut)) { $JsonOut } else { Join-Path $Root $JsonOut }
    $dir = Split-Path -Parent $outPath
    if ($dir -and -not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $obj = [ordered]@{
        kind = 'man-contract-cli/1'
        generated_at = (Get-Date).ToString('o')
        root = $Root
        lanc = [ordered]@{ path = $bin; mtime = $binMtime.ToString('o'); help_exit = $helpExit; test_help_exit = $testHelpExit; binary_stale = $stale; newest_crate_rs = $srcCratesMtime.ToString('o') }
        source = [ordered]@{ main_rs = 'crates/lanc/src/main.rs'; dispatched_subcommands = $dispatched; subcommand_help_entries = @($subHelp | Sort-Object -Unique) }
        doc = [ordered]@{ file = '设计文档/18-附录：诊断码、属性、关键字、CLI总表.md'; section = 8; commands_8_1 = $docCommands; count_claim = $docCountClaim; count_list = $docCountList; long_flags = $docFlags }
        help = [ordered]@{ long_flags_main = $helpFlagsMain; long_flags_test = $helpFlagsTest; long_flags_union = $helpFlags }
        diff = [ordered]@{ subcommands_missing_in_doc = $missingInDoc; doc_subcommands_not_shipped = $extraInDoc; flags_help_only = $helpOnly; flags_doc_only = $docOnly; subcommand_help_gaps = $subHelpMissing }
        drift = @($drift | ForEach-Object { [ordered]@{ id = $_.id; severity = $_.severity; detail = $_.detail } })
        ok = ($failCount -eq 0)
        fail_count = $failCount
        warn_count = $warnCount
        info_count = $infoCount
    }
    [IO.File]::WriteAllText($outPath, ($obj | ConvertTo-Json -Depth 8), (New-Object Text.UTF8Encoding($false)))
    Write-Host "WROTE $outPath"
}

if ($CheckOnly -and $failCount -gt 0) { exit 1 }
exit 0
