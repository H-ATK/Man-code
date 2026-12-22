# contract-keywords.ps1 -- GL-07 read-only keyword contract diff (source vs 18 vs Rust contract test).
#
# Sources:
#   crates/l-frontend/src/token.rs        KEYWORDS (single source, 27 entries)
#   crates/l-frontend/tests/contract.rs   implemented_keywords_match_kp01_to_kp27 (expected order)
#   设计文档/18-附录...md                 section 6 (KP-01..27, KP-28/29 planned self/Self)
# Read-only: never edits any file except optional -JsonOut.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-keywords.ps1
#   ... -JsonOut docs\l9.5\gl-07-contract-keywords-2026-12-22.json
#   ... -CheckOnly     # exit 1 on FAIL-severity drift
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

function Get-Section([string]$doc, [string]$from, [string]$to) {
    $i = $doc.IndexOf($from)
    if ($i -lt 0) { return $null }
    $j = $doc.IndexOf($to, $i)
    if ($j -lt 0) { return $doc.Substring($i) }
    return $doc.Substring($i, $j - $i)
}

if (-not $DesignDoc) { $DesignDoc = Join-Path $Root '设计文档\18-附录：诊断码、属性、关键字、CLI总表.md' }
$tokenPath = Join-Path $Root 'crates\l-frontend\src\token.rs'
$contractPath = Join-Path $Root 'crates\l-frontend\tests\contract.rs'
foreach ($p in @($tokenPath, $contractPath, $DesignDoc)) { if (-not (Test-Path $p)) { Write-Error "missing $p"; exit 2 } }

$token = Read-Utf8 $tokenPath
$m = [regex]::Match($token, 'pub const KEYWORDS: &\[\(&str, TokenKind\)\] = &\[(.*?)\];', [Text.RegularExpressions.RegexOptions]::Singleline)
if (-not $m.Success) { Write-Error 'cannot locate KEYWORDS in token.rs'; exit 2 }
$srcKeywords = @()
foreach ($x in [regex]::Matches($m.Groups[1].Value, '\("([^"]+)"')) { $srcKeywords += $x.Groups[1].Value }

$contract = Read-Utf8 $contractPath
$m = [regex]::Match($contract, 'fn implemented_keywords_match_kp01_to_kp27\(\)(.*?)\n\}', [Text.RegularExpressions.RegexOptions]::Singleline)
if (-not $m.Success) { Write-Error 'cannot locate implemented_keywords_match_kp01_to_kp27 in contract.rs'; exit 2 }
$m2 = [regex]::Match($m.Groups[1].Value, 'let expected = \[(.*?)\];', [Text.RegularExpressions.RegexOptions]::Singleline)
if (-not $m2.Success) { Write-Error 'cannot locate expected keyword array in contract.rs'; exit 2 }
$testKeywords = @()
foreach ($x in [regex]::Matches($m2.Groups[1].Value, '"([^"]+)"')) { $testKeywords += $x.Groups[1].Value }

$doc = Read-Utf8 $DesignDoc
$sec6 = Get-Section $doc '## 6. ' '## 7. '
if ($null -eq $sec6) { Write-Error 'cannot locate section 6 in design doc 18'; exit 2 }

# All `name`(KP-NN) / `name`(NN) pairs in section 6 (only the first table row spells "KP-").
$kp = @{}
foreach ($x in [regex]::Matches($sec6, '`([A-Za-z_][A-Za-z0-9_]*)`\((?:KP-)?(\d+)\)')) {
    $kp[[int]$x.Groups[2].Value] = $x.Groups[1].Value
}
$docKp1to27 = @()
$docKpMissing = @()
for ($i = 1; $i -le 27; $i++) {
    if ($kp.ContainsKey($i)) { $docKp1to27 += $kp[$i] } else { $docKpMissing += $i }
}
$plannedKp = @()
foreach ($k in ($kp.Keys | Sort-Object)) { if ($k -gt 27) { $plannedKp += ("KP-{0:D2}={1}" -f $k, $kp[$k]) } }

$drift = @()
function Add-Drift([string]$id, [string]$severity, [string]$detail) {
    $script:drift += [pscustomobject]@{ id = $id; severity = $severity; detail = $detail }
}

if ($srcKeywords.Count -ne 27) { Add-Drift 'keyword_count' 'fail' ("token.rs KEYWORDS count = {0}, expected 1.0 = 27" -f $srcKeywords.Count) }
if ($docKpMissing.Count -gt 0) { Add-Drift 'kp_missing_in_doc' 'fail' ("18 section 6 missing KP numbers: " + ($docKpMissing -join ', ')) }
if (($srcKeywords -join ',') -ne ($docKp1to27 -join ',')) {
    Add-Drift 'doc_kp_order_mismatch' 'fail' ("18 section 6 KP-01..27 order differs from token.rs KEYWORDS: doc=[" + ($docKp1to27 -join ' ') + "] src=[" + ($srcKeywords -join ' ') + "]")
}
if (($testKeywords -join ',') -ne ($srcKeywords -join ',')) {
    Add-Drift 'contract_test_order_mismatch' 'fail' ("contract.rs expected array differs from token.rs KEYWORDS: test=[" + ($testKeywords -join ' ') + "] src=[" + ($srcKeywords -join ' ') + "]")
}
if ($srcKeywords -contains 'self' -or $srcKeywords -contains 'Self') {
    Add-Drift 'planned_self_in_lexer' 'fail' 'self/Self are planned (KP-28/29, D46) but present in KEYWORDS'
}
if ($srcKeywords -contains 'dyn') { Add-Drift 'dyn_in_keywords' 'fail' "'dyn' must be context-recognised, not in KEYWORDS" }
if ($srcKeywords -contains 'unchecked') { Add-Drift 'unchecked_in_keywords' 'fail' "'unchecked' must be context keyword, not in KEYWORDS" }

# Count claims in section 6.
$claims = @()
function Add-Claim([string]$id, [string]$what, [string]$claimed, [string]$actual) {
    $ok = ($claimed -eq $actual)
    $script:claims += [pscustomobject]@{ id = $id; what = $what; claimed = $claimed; actual = $actual; ok = $ok }
    if (-not $ok) { Add-Drift $id 'fail' ("count claim in 18 section 6: $what says $claimed, computed $actual") }
}
$m = [regex]::Match($sec6, '1\.0 = \*\*(\d+)\*\*')
if ($m.Success) { Add-Claim 'keywords_1_0_count' 'yes 1.0 = **N**' $m.Groups[1].Value ([string]$srcKeywords.Count) }
$m = [regex]::Match($sec6, 'L9 目标 = (\d+)')
if ($m.Success) {
    $target = [int]$m.Groups[1].Value
    Add-Claim 'keywords_l9_target' 'L9 target = N' $m.Groups[1].Value ([string]([int]$srcKeywords.Count + @($plannedKp).Count))
    Add-Claim 'keywords_l9_delta' 'L9 target - 1.0 = 2 (self/Self)' ([string]($target - $srcKeywords.Count)) ([string]@($plannedKp).Count)
}
$m = [regex]::Match($sec6, '前五行：(\d+)\+(\d+)\+(\d+)\+(\d+)\+(\d+)')
if ($m.Success) {
    $sum = 0; $parts = @()
    for ($i = 1; $i -le 5; $i++) { $v = [int]$m.Groups[$i].Value; $sum += $v; $parts += [string]$v }
    Add-Claim 'keywords_row_sum' 'sum of five category rows' ([string]$sum) ([string]$srcKeywords.Count)
    # Per-category counts from the five table rows of section 6.
    $rowCounts = @()
    foreach ($rm in [regex]::Matches($sec6, '(?m)^\|\s*(?:声明|控制流|模块/声明|安全/ABI|运算/字面量)\s*\|\s*([^|]+)\|')) {
        $rowCounts += ([regex]::Matches($rm.Groups[1].Value, '\((?:KP-)?\d+\)')).Count
    }
    if ($rowCounts.Count -eq 5) {
        Add-Claim 'keywords_category_split' 'per-row KP counts (decl/control/module/safety/ops)' ($parts -join '+') ($rowCounts -join '+')
    }
}
# Line references mentioned in section 6 (informational).
$tokLines = (Get-Content $tokenPath -Encoding UTF8)
$kwStart = 0; $kwEnd = 0
for ($i = 0; $i -lt $tokLines.Count; $i++) {
    if ($tokLines[$i] -match 'pub const KEYWORDS') { $kwStart = $i + 1 }
    elseif ($kwStart -gt 0 -and $kwEnd -eq 0 -and $tokLines[$i] -match '^\];') { $kwEnd = $i + 1 }
}
if ($kwStart -gt 0 -and $kwEnd -gt 0) {
    $m = [regex]::Match($sec6, 'token\.rs:(\d+)-(\d+)')
    if ($m.Success) {
        $d1 = [int]$m.Groups[1].Value; $d2 = [int]$m.Groups[2].Value
        if ($d1 -gt $kwStart -or $d2 -lt $kwEnd) {
            Add-Drift 'token_line_ref' 'info' ("18 cites token.rs:{0}-{1}, actual KEYWORDS block is lines {2}-{3}" -f $d1, $d2, $kwStart, $kwEnd)
        }
    }
}

$failCount = @($drift | Where-Object { $_.severity -eq 'fail' }).Count
$infoCount = @($drift | Where-Object { $_.severity -eq 'info' }).Count

Write-Host '== contract-keywords (GL-07) =='
Write-Host ("KEYWORDS={0}  contract-test-expected={1}  18 KP-01..27={2}  planned={3}" -f $srcKeywords.Count, $testKeywords.Count, $docKp1to27.Count, ($plannedKp -join ', '))
foreach ($c in $claims) { $tag = if ($c.ok) { 'OK  ' } else { 'DRIFT' }; Write-Host ("  [{0}] {1}: claimed {2}, actual {3}" -f $tag, $c.what, $c.claimed, $c.actual) }
foreach ($d in $drift) { Write-Host ("  [{0}] {1}: {2}" -f $d.severity.ToUpper(), $d.id, $d.detail) }
Write-Host ("RESULT: {0} fail, {1} info  ->  {2}" -f $failCount, $infoCount, $(if ($failCount -eq 0) { 'PASS' } else { 'DRIFT' }))

if ($JsonOut) {
    $outPath = if ([IO.Path]::IsPathRooted($JsonOut)) { $JsonOut } else { Join-Path $Root $JsonOut }
    $dir = Split-Path -Parent $outPath
    if ($dir -and -not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $obj = [ordered]@{
        kind = 'man-contract-keywords/1'
        generated_at = (Get-Date).ToString('o')
        root = $Root
        source = [ordered]@{ file = 'crates/l-frontend/src/token.rs'; keywords = $srcKeywords; count = $srcKeywords.Count; block_lines = @($kwStart, $kwEnd) }
        contract_test = [ordered]@{ file = 'crates/l-frontend/tests/contract.rs'; expected = $testKeywords; count = $testKeywords.Count; matches_source = (($testKeywords -join ',') -eq ($srcKeywords -join ',')) }
        doc = [ordered]@{ file = '设计文档/18-附录：诊断码、属性、关键字、CLI总表.md'; section = 6; kp01_to_27 = $docKp1to27; planned = $plannedKp; matches_source_order = (($docKp1to27 -join ',') -eq ($srcKeywords -join ',')) }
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
