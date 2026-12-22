# contract-attrs.ps1 -- GL-07 read-only attribute contract diff (source vs design doc 18).
#
# Source of truth : crates/l-hir/src/resolve.rs  (KNOWN_ATTRS / UNSUPPORTED_ATTRS)
# Doc under check : 设计文档/18-附录：诊断码、属性、关键字、CLI总表.md  section 5
# This script NEVER edits the design doc (Lead-owned). It only reports drift.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-attrs.ps1
#       print a human summary, exit 0 even when drift is found
#   ... -JsonOut docs\l9.5\gl-07-contract-attrs-2026-12-22.json
#       also write machine-readable result (UTF-8, no BOM)
#   ... -CheckOnly
#       exit 1 when any FAIL-severity drift exists (for CI once 18 is fixed)
#
# ASCII-only on purpose (Windows PowerShell 5.1 mis-decodes BOM-less UTF-8):
# all Chinese text is read from the repo files and written with explicit UTF-8.
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$DesignDoc = "",
    [string]$JsonOut = "",
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Stop'

function Read-Utf8([string]$p) {
    $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
    return $t.TrimStart([char]0xFEFF)
}

function Get-RustStrArray([string]$src, [string]$name) {
    $m = [regex]::Match($src, "const\s+$name\s*:\s*&\[&str\]\s*=\s*&\[(.*?)\];", [Text.RegularExpressions.RegexOptions]::Singleline)
    if (-not $m.Success) { return $null }
    $out = @()
    foreach ($x in [regex]::Matches($m.Groups[1].Value, '"([^"]+)"')) { $out += $x.Groups[1].Value }
    return ,$out
}

function Get-Section([string]$doc, [string]$from, [string]$to) {
    $i = $doc.IndexOf($from)
    if ($i -lt 0) { return $null }
    $j = $doc.IndexOf($to, $i)
    if ($j -lt 0) { return $doc.Substring($i) }
    return $doc.Substring($i, $j - $i)
}

# First backticked attribute token on a table row -> plain attribute name.
# "`#[repr(C)]`" -> repr ; "`#![no_std]`" -> no_std ; "`#[interrupt(N)]`" -> interrupt
function Get-AttrName([string]$cell) {
    $m = [regex]::Match($cell, '`([^`]+)`')
    if (-not $m.Success) { return $null }
    $tok = $m.Groups[1].Value.Trim()
    $tok = $tok -replace '^#!?', ''
    $tok = $tok -replace '^\[', ''
    $n = [regex]::Match($tok, '^[A-Za-z_][A-Za-z0-9_]*')
    if ($n.Success) { return $n.Value } else { return $null }
}

if (-not $DesignDoc) { $DesignDoc = Join-Path $Root '设计文档\18-附录：诊断码、属性、关键字、CLI总表.md' }
$resolvePath = Join-Path $Root 'crates\l-hir\src\resolve.rs'
if (-not (Test-Path $resolvePath)) { Write-Error "missing $resolvePath"; exit 2 }
if (-not (Test-Path $DesignDoc)) { Write-Error "missing $DesignDoc"; exit 2 }

$src = Read-Utf8 $resolvePath
$known = Get-RustStrArray $src 'KNOWN_ATTRS'
$unsupported = Get-RustStrArray $src 'UNSUPPORTED_ATTRS'
if ($null -eq $known) { Write-Error 'cannot locate KNOWN_ATTRS in resolve.rs'; exit 2 }
if ($null -eq $unsupported) { Write-Error 'cannot locate UNSUPPORTED_ATTRS in resolve.rs'; exit 2 }

$doc = Read-Utf8 $DesignDoc
$sec5 = Get-Section $doc '## 5. ' '## 6. '
if ($null -eq $sec5) { Write-Error 'cannot locate section 5 in design doc 18'; exit 2 }

$rows = @()
foreach ($m in [regex]::Matches($sec5, '(?m)^\|\s*(AT-\d+)\s*\|\s*([^|]+?)\s*\|\s*([^|]+?)\s*\|')) {
    $name = Get-AttrName $m.Groups[2].Value
    $rows += [pscustomobject]@{ Id = $m.Groups[1].Value; Attr = $name; Status = $m.Groups[3].Value.Trim(); Raw = $m.Groups[2].Value.Trim() }
}
$docNames = @($rows | ForEach-Object { $_.Attr } | Where-Object { $_ } | Sort-Object -Unique)

$knownNotInDoc = @($known | Where-Object { $docNames -notcontains $_ })
$docNotInKnown = @($docNames | Where-Object { $known -notcontains $_ })
$intersection = @($known | Where-Object { $unsupported -contains $_ })
$specialCased = @('repr')
$effectiveUnsupported = @($intersection | Where-Object { $specialCased -notcontains $_ })
$unsupportedNotKnown = @($unsupported | Where-Object { $known -notcontains $_ })

$drift = @()
function Add-Drift([string]$id, [string]$severity, [string]$detail) {
    $script:drift += [pscustomobject]@{ id = $id; severity = $severity; detail = $detail }
}

# --- 1. Set comparison: source vs doc table --------------------------------
if ($knownNotInDoc.Count -gt 0) {
    Add-Drift 'known_attrs_missing_in_doc' 'fail' ("KNOWN_ATTRS not in 18 section 5 table: " + ($knownNotInDoc -join ', '))
}
$plannedDocOnly = @($docNotInKnown | Where-Object { $_ -eq 'no_std' })
$unexpectedDocOnly = @($docNotInKnown | Where-Object { $_ -ne 'no_std' })
if ($plannedDocOnly.Count -gt 0) {
    Add-Drift 'planned_attr_in_doc_only' 'info' ("doc-only planned attr (expected, not in KNOWN_ATTRS): " + ($plannedDocOnly -join ', '))
}
if ($unexpectedDocOnly.Count -gt 0) {
    Add-Drift 'doc_attr_not_in_known' 'fail' ("18 section 5 table names not in KNOWN_ATTRS and not marked planned: " + ($unexpectedDocOnly -join ', '))
}

# --- 2. Effective unsupported set: each must be marked not-implemented ------
foreach ($name in $effectiveUnsupported) {
    $r = @($rows | Where-Object { $_.Attr -eq $name })
    if ($r.Count -eq 0) {
        Add-Drift "unsupported_$name" 'fail' "effective unsupported attr '$name' has no row in 18 section 5"
    } elseif (-not ($r | Where-Object { $_.Status -match '⬜|未实现|不做' })) {
        Add-Drift "unsupported_status_$name" 'fail' "attr '$name' is in KNOWN_ATTRS and UNSUPPORTED_ATTRS (emits E-ATTR-UNSUPPORTED) but 18 section 5 row does not mark it not-implemented"
    }
}
if ($unsupportedNotKnown.Count -gt 0) {
    Add-Drift 'unsupported_dead_entries' 'info' ("UNSUPPORTED_ATTRS entries not in KNOWN_ATTRS (rejected earlier as E-ATTR-UNKNOWN; clarify contract): " + ($unsupportedNotKnown -join ', '))
}
foreach ($name in $specialCased) {
    if ($unsupported -contains $name) {
        Add-Drift 'special_cased_attr_in_unsupported' 'info' "attr '$name' is in UNSUPPORTED_ATTRS but handled before that check (repr(C)/packed/align); effective-unsupported excludes it"
    }
}

# --- 3. Doc status vs tool support for #[test] ------------------------------
$testRows = @($rows | Where-Object { $_.Attr -eq 'test' })
if ($testRows.Count -gt 0) {
    if (($testRows | Where-Object { $_.Status -match '不做|未实现|⬜' }) -and ($known -contains 'test')) {
        Add-Drift 'test_attr_status_conflict' 'fail' "18 section 5 marks #[test] as not-done, but 'test' is in KNOWN_ATTRS, accepted on fns, and used by 'lanc test' (crates/lanc/src/test_runner.rs:86); status text is stale"
    }
}

# --- 4. Count claims in section 5 vs computed facts -------------------------
$claims = @()
function Add-Claim([string]$id, [int]$claimed, [int]$actual, [string]$what) {
    $ok = ($claimed -eq $actual)
    $script:claims += [pscustomobject]@{ id = $id; what = $what; claimed = $claimed; actual = $actual; ok = $ok }
    if (-not $ok) { Add-Drift $id 'fail' ("count claim in 18 section 5: $what says $claimed, computed $actual") }
}
$m = [regex]::Match($sec5, '属性总表索引（(\d+)\s*条')
if ($m.Success) { Add-Claim 'attr_table_total_rows' ([int]$m.Groups[1].Value) $rows.Count 'heading "属性总表索引（N 条）" vs AT rows' }
$m = [regex]::Match($sec5, '已登记\s*(\d+)\s*项')
if ($m.Success) { Add-Claim 'attr_registered_count' ([int]$m.Groups[1].Value) $known.Count 'heading "已登记 N 项" vs KNOWN_ATTRS count (definition ambiguous; Lead to confirm)' }
$m = [regex]::Match($sec5, 'KNOWN_ATTRS`?\s*\*\*(\d+)\*\*\s*项')
if ($m.Success) { Add-Claim 'known_attrs_claim' ([int]$m.Groups[1].Value) $known.Count 'hard-rule sentence "KNOWN_ATTRS **N** 项" vs source' }
$m = [regex]::Match($sec5, '覆盖\s*`?KNOWN_ATTRS`?\s*(\d+)\s*个名字')
if ($m.Success) { Add-Claim 'known_attrs_coverage_claim' ([int]$m.Groups[1].Value) $known.Count 'counting note "覆盖 KNOWN_ATTRS N 个名字" vs source' }
$m = [regex]::Match($sec5, 'UNSUPPORTED_ATTRS`?\s*\*\*字面量\s*(\d+)\s*项（有效未实现\s*(\d+)\s*项）')
if ($m.Success) {
    Add-Claim 'unsupported_literal_claim' ([int]$m.Groups[1].Value) $unsupported.Count 'UNSUPPORTED_ATTRS literal count vs source'
    Add-Claim 'unsupported_effective_claim' ([int]$m.Groups[2].Value) $effectiveUnsupported.Count 'effective unsupported count (literal minus repr/packed/align) vs computed'
}

# --- 5. Output --------------------------------------------------------------
$failCount = @($drift | Where-Object { $_.severity -eq 'fail' }).Count
$infoCount = @($drift | Where-Object { $_.severity -eq 'info' }).Count

Write-Host "== contract-attrs (GL-07) =="
Write-Host ("KNOWN_ATTRS={0}  UNSUPPORTED_ATTRS(literal)={1}  effective-unsupported={2}  doc rows={3}  unique doc names={4}" -f $known.Count, $unsupported.Count, $effectiveUnsupported.Count, $rows.Count, $docNames.Count)
Write-Host ("source-only: [{0}]  doc-only: [{1}]" -f ($knownNotInDoc -join ', '), ($docNotInKnown -join ', '))
foreach ($c in $claims) {
    $tag = if ($c.ok) { 'OK  ' } else { 'DRIFT' }
    Write-Host ("  [{0}] {1}: claimed {2}, actual {3}" -f $tag, $c.what, $c.claimed, $c.actual)
}
foreach ($d in $drift) { Write-Host ("  [{0}] {1}: {2}" -f $d.severity.ToUpper(), $d.id, $d.detail) }
Write-Host ("RESULT: {0} fail, {1} info  ->  {2}" -f $failCount, $infoCount, $(if ($failCount -eq 0) { 'PASS' } else { 'DRIFT' }))

if ($JsonOut) {
    $outPath = if ([IO.Path]::IsPathRooted($JsonOut)) { $JsonOut } else { Join-Path $Root $JsonOut }
    $dir = Split-Path -Parent $outPath
    if ($dir -and -not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $obj = [ordered]@{
        kind = 'man-contract-attrs/1'
        generated_at = (Get-Date).ToString('o')
        root = $Root
        source = [ordered]@{ file = 'crates/l-hir/src/resolve.rs'; known_attrs = $known; known_count = $known.Count; unsupported_attrs = $unsupported; unsupported_literal_count = $unsupported.Count; effective_unsupported = $effectiveUnsupported; effective_unsupported_count = $effectiveUnsupported.Count; special_cased = $specialCased; unsupported_not_known = $unsupportedNotKnown }
        doc = [ordered]@{ file = '设计文档/18-附录：诊断码、属性、关键字、CLI总表.md'; section = 5; rows = $rows.Count; unique_names = $docNames; known_not_in_doc = $knownNotInDoc; doc_not_in_known = $docNotInKnown; at_rows = @($rows | ForEach-Object { [ordered]@{ id = $_.Id; attr = $_.Attr; status = $_.Status } }) }
        claims = @($claims | ForEach-Object { [ordered]@{ id = $_.id; what = $_.what; claimed = $_.claimed; actual = $_.actual; ok = $_.ok } })
        drift = @($drift | ForEach-Object { [ordered]@{ id = $_.id; severity = $_.severity; detail = $_.detail } })
        ok = ($failCount -eq 0)
        fail_count = $failCount
        info_count = $infoCount
    }
    [IO.File]::WriteAllText($outPath, ($obj | ConvertTo-Json -Depth 8), (New-Object Text.UTF8Encoding($false)))
    Write-Host "WROTE $outPath"
}

if ($CheckOnly -and $failCount -gt 0) { exit 1 }
exit 0
