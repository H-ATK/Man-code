# manual-index.ps1 -- GL-05 complete checklist generator (docs/manual/19-complete-list.md).
#
# Single-source chain (read-only):
#   18 section 3.0 (generated from codes::ALL), section 5 (attrs), section 6 (keywords),
#   section 7 (BI-INDEX generated from 03 section 5), section 8 (CLI)
#   00-零基础教程.md appendix A (keyword one-liners) + appendix D (concept index)
#   crates/l-frontend/src/token.rs::KEYWORDS, crates/l-hir/src/resolve.rs (KNOWN/UNSUPPORTED attrs),
#   crates/l-frontend/src/diag.rs (codes::ALL + const map)
#
# Modes:
#   default      : build + cross-check + print summary (no writes)
#   -Sync        : write docs/manual/19-complete-list.md + docs/l9.5/gl-05-manual-index-2027-01-01.json
#   -CheckOnly   : build + cross-check + compare with existing md (exit 1 on drift or count failure)
#
# Never edits 03/18/source/tutorial. Only -Sync writes the two GL-05 generated files.
# Counts enforced: 27 keywords; 30 attr rows (KNOWN_ATTRS 27 + UNSUPPORTED_ATTRS literal 11);
# 32 BI rows; 104 diagnostics with a bidirectional codes::ALL <-> 18 section 3.0 check.
# ASCII-safe? This file is saved as UTF-8 with BOM because it contains Chinese file names/text;
# it is tested with Windows PowerShell 5.1 (powershell -NoProfile -File ...).
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Template = "docs\manual\19-complete-list.template.md",
    [string]$OutFile = "docs\manual\19-complete-list.md",
    [string]$JsonOut = "docs\l9.5\gl-05-manual-index-2027-01-01.json",
    [switch]$Sync,
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Stop'

function Read-Utf8([string]$p) {
    if (-not (Test-Path -LiteralPath $p)) { throw "missing file: $p" }
    $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
    return $t.TrimStart([char]0xFEFF)
}

function Get-Section([string]$doc, [string]$from, [string]$to) {
    $i = $doc.IndexOf($from)
    if ($i -lt 0) { throw "cannot locate section start: $from" }
    $j = $doc.IndexOf($to, $i)
    if ($j -lt 0) { throw "cannot locate section end: $to" }
    return $doc.Substring($i, $j - $i)
}

function Get-TableLines([string]$sec) {
    $rows = @()
    foreach ($line in ($sec -split "`n")) {
        $l = $line.TrimEnd("`r")
        if ($l -match '^\|') { $rows += $l.TrimEnd() }
    }
    return ,$rows
}

function Get-DataRows([string[]]$tableLines) {
    $rows = @()
    $seenHeader = $false
    foreach ($l in $tableLines) {
        if ($l -match '^\|[\s:\-|]+\|$') { continue }
        if (-not $seenHeader) { $seenHeader = $true; continue }
        $rows += $l
    }
    return ,$rows
}

function Get-BacktickNames([string]$s) {
    $out = @()
    foreach ($m in [regex]::Matches($s, '`([^`]+)`')) { $out += $m.Groups[1].Value }
    return ,$out
}

function Get-RustStrArray([string]$src, [string]$name) {
    $m = [regex]::Match($src, "const\s+$name\s*:\s*&\[&str\]\s*=\s*&\[(.*?)\];", [Text.RegularExpressions.RegexOptions]::Singleline)
    if (-not $m.Success) { throw "cannot locate $name" }
    $out = @()
    foreach ($x in [regex]::Matches($m.Groups[1].Value, '"([^"]+)"')) { $out += $x.Groups[1].Value }
    return ,$out
}

$tplPath = Join-Path $Root $Template
$outPath = Join-Path $Root $OutFile
$jsonPath = Join-Path $Root $JsonOut
$doc18Path = Join-Path $Root '设计文档\18-附录：诊断码、属性、关键字、CLI总表.md'
$tutorialPath = Join-Path $Root 'docs\manual\00-零基础教程.md'
$tokenPath = Join-Path $Root 'crates\l-frontend\src\token.rs'
$resolvePath = Join-Path $Root 'crates\l-hir\src\resolve.rs'
$diagPath = Join-Path $Root 'crates\l-frontend\src\diag.rs'

$doc18 = Read-Utf8 $doc18Path
$tutorial = Read-Utf8 $tutorialPath
$token = Read-Utf8 $tokenPath
$resolve = Read-Utf8 $resolvePath
$diag = Read-Utf8 $diagPath
$tpl = (Read-Utf8 $tplPath) -replace "`r`n", "`n"

$errors = @()
function Add-Error([string]$msg) { $script:errors += $msg }

# ---------- keywords ----------
$m = [regex]::Match($token, 'pub const KEYWORDS: &\[\(&str, TokenKind\)\] = &\[(.*?)\];', [Text.RegularExpressions.RegexOptions]::Singleline)
if (-not $m.Success) { throw 'cannot locate KEYWORDS in token.rs' }
$srcKeywords = @()
foreach ($x in [regex]::Matches($m.Groups[1].Value, '\("([^"]+)"')) { $srcKeywords += $x.Groups[1].Value }
if ($srcKeywords.Count -ne 27) { Add-Error "keywords: source count $($srcKeywords.Count) != 27" }

$secA = Get-Section $tutorial '## 附录 A' '## 附录 B'
$kwExplain = @{}
$kwIds = @{}
foreach ($line in ($secA -split "`n")) {
    $l = $line.TrimEnd("`r")
    $mm = [regex]::Match($l, '^\|\s*(\d+)\s*\|\s*`([^`]+)`\s*\|\s*(.*?)\s*\|\s*$')
    if ($mm.Success) { $kwExplain[$mm.Groups[2].Value] = $mm.Groups[3].Value; $kwIds[$mm.Groups[2].Value] = [int]$mm.Groups[1].Value }
}
if ($kwExplain.Count -ne 27) { Add-Error "keywords: tutorial appendix A count $($kwExplain.Count) != 27" }

$sec6 = Get-Section $doc18 '## 6. ' '## 7. '
$kwCat = @{}
foreach ($line in ($sec6 -split "`n")) {
    $l = $line.TrimEnd("`r")
    if ($l -notmatch '^\|') { continue }
    $cells = $l.Trim('|').Split('|')
    if ($cells.Count -lt 2) { continue }
    $cat = $cells[0].Trim()
    if ($cat -eq '类别' -or $cat -match '^-+$') { continue }
    foreach ($nm in (Get-BacktickNames $cells[1])) { $kwCat[$nm] = $cat }
}

$kwPos = @{
    'let' = '00 2.1; examples/02-vars-types.man'; 'mut' = '00 2.1; examples/02-vars-types.man'
    'fn' = '00 5.1; examples/04-functions-recursion.man'; 'return' = '00 5.2; examples/04-functions-recursion.man'
    'if' = '00 4.1; examples/03-control-flow.man'; 'else' = '00 4.1; examples/03-control-flow.man'
    'while' = '00 4.2; examples/03-control-flow.man'; 'for' = '00 4.3; examples/03-control-flow.man'
    'in' = '00 4.3; examples/03-control-flow.man'; 'loop' = '00 4.4; ref 02 (verified example)'
    'break' = '00 4.4; ref 02 (verified example)'; 'continue' = '00 4.3; ref 02 (verified example)'
    'struct' = '00 6.1; examples/05-struct-methods.man'; 'enum' = '00 6.4; examples/06-enum-match.man'
    'match' = '00 4.5, 6.4; examples/06-enum-match.man'; 'impl' = '00 6.2; examples/05-struct-methods.man'
    'trait' = '00 8.1; examples/11-trait-dyn-closure.man'; 'use' = '00 10.1 (限制见 ref 08)'
    'mod' = '00 10.1 (⬜ 未实现; 仅目标语法)'; 'const' = '00 2.7; examples/15-const-static.man'
    'static' = '00 2.7; examples/15-const-static.man'; 'unsafe' = '00 9.1; examples/17-unsafe-pointer.man'
    'extern' = '00 9.1, 12 (C ABI 子集; ref 06)'; 'asm' = '00 9.2, 11.1; examples/qemu/uart.man'
    'as' = '00 2.5; examples/02-vars-types.man'; 'true' = '00 2.1; examples/02-vars-types.man'
    'false' = '00 2.1; examples/02-vars-types.man'
}

$kwRows = @()
for ($i = 0; $i -lt $srcKeywords.Count; $i++) {
    $k = $srcKeywords[$i]
    $ex = $kwExplain[$k]
    $cat = $kwCat[$k]
    $pos = $kwPos[$k]
    if (-not $ex) { Add-Error "keywords: no appendix A explanation for '$k'" }
    if (-not $cat) { Add-Error "keywords: no 18 section 6 category for '$k'" }
    if (-not $pos) { Add-Error "keywords: no position map for '$k'" }
    if ($kwIds.ContainsKey($k) -and $kwIds[$k] -ne ($i + 1)) { Add-Error "keywords: appendix A id mismatch for '$k' ($($kwIds[$k]) vs $($i + 1))" }
    $kwRows += "| $($i + 1) | ``$k`` | $cat | $ex | $pos |"
}
$kwTable = (@('| # | 关键字 | 类别（18 §6） | 解释（教程附录 A） | 教程/示例位置 |', '|---:|---|---|---|---|') + $kwRows) -join "`n"

# ---------- attributes ----------
$known = Get-RustStrArray $resolve 'KNOWN_ATTRS'
$unsupported = Get-RustStrArray $resolve 'UNSUPPORTED_ATTRS'
if ($known.Count -ne 27) { Add-Error "attrs: KNOWN_ATTRS count $($known.Count) != 27" }
if ($unsupported.Count -ne 11) { Add-Error "attrs: UNSUPPORTED_ATTRS count $($unsupported.Count) != 11 (literal)" }
$sec5 = Get-Section $doc18 '## 5. ' '## 6. '
$attrLines = Get-TableLines $sec5
$attrData = Get-DataRows $attrLines
if ($attrData.Count -ne 30) { Add-Error "attrs: 18 section 5 table rows $($attrData.Count) != 30" }
foreach ($k in $known) {
    if ($sec5 -notmatch ("(?<![A-Za-z0-9_])" + [regex]::Escape($k) + "(?![A-Za-z0-9_])")) { Add-Error "attrs: KNOWN_ATTRS '$k' not found in 18 section 5" }
}
$attrTable = $attrLines -join "`n"

# ---------- BI ----------
$biBegin = '<!-- BI-INDEX:BEGIN'
$biEnd = '<!-- BI-INDEX:END -->'
$i0 = $doc18.IndexOf($biBegin)
if ($i0 -lt 0) { throw 'cannot locate BI-INDEX begin' }
$i1 = $doc18.IndexOf($biEnd, $i0)
if ($i1 -lt 0) { throw 'cannot locate BI-INDEX end' }
$biBlock = $doc18.Substring($i0, $i1 - $i0)
$biLines = Get-TableLines $biBlock
$biData = Get-DataRows $biLines
if ($biData.Count -ne 32) { Add-Error "BI: 18 section 7 table rows $($biData.Count) != 32" }
$biTable = $biLines -join "`n"
$biPlanned = @()
foreach ($line in ($biBlock -split "`n")) {
    $l = $line.TrimEnd("`r")
    if ($l -match '^>\s*\*\*planned') { $biPlanned += $l }
}
if ($biPlanned.Count -eq 0) { Add-Error 'BI: planned note not found in BI-INDEX block' }
$biPlannedNote = ($biPlanned -join "`n")

# ---------- CLI ----------
$sec81 = Get-Section $doc18 '### 8.1 ' '### 8.2 '
$cliLines = Get-TableLines $sec81
$cliData = Get-DataRows $cliLines
if ($cliData.Count -lt 15) { Add-Error "CLI: 18 section 8.1 table rows $($cliData.Count) < 15" }
$cliTable = $cliLines -join "`n"
$sec82 = Get-Section $doc18 '### 8.2 ' '### 8.3 '
$optLines = @()
foreach ($line in ($sec82 -split "`n")) {
    $l = $line.TrimEnd("`r").Trim()
    if ($l.Length -eq 0) { continue }
    if ($l.StartsWith('#')) { continue }
    if ($l.StartsWith('>')) { continue }
    $optLines += $l
}
$cliOptions = ($optLines -join "`n`n")

# ---------- diagnostics ----------
$sec30 = Get-Section $doc18 '### 3.0 ' '## 4. '
$diagLines = Get-TableLines $sec30
$diagData = Get-DataRows $diagLines
if ($diagData.Count -ne 104) { Add-Error "diag: 18 section 3.0 table rows $($diagData.Count) != 104" }

$diagMap = @{}
foreach ($x in [regex]::Matches($diag, 'pub const ([A-Z][A-Z0-9_]*): &str = "([^"]+)";')) {
    $diagMap[$x.Groups[1].Value] = $x.Groups[2].Value
}
$allM = [regex]::Match($diag, 'pub const ALL: &\[&str\] = &\[(.*?)\];', [Text.RegularExpressions.RegexOptions]::Singleline)
if (-not $allM.Success) { throw 'cannot locate codes::ALL in diag.rs' }
$allIds = @()
foreach ($x in [regex]::Matches($allM.Groups[1].Value, '\b([A-Z][A-Z0-9_]+)\b')) { $allIds += $x.Groups[1].Value }
if ($allIds.Count -ne 104) { Add-Error "diag: codes::ALL count $($allIds.Count) != 104" }
$srcCodes = @()
foreach ($id in $allIds) {
    if (-not $diagMap.ContainsKey($id)) { Add-Error "diag: codes::ALL identifier '$id' has no const string"; continue }
    $srcCodes += $diagMap[$id]
}
$docCodes = @()
foreach ($row in $diagData) {
    $cells = $row.Trim('|').Split('|')
    if ($cells.Count -lt 2) { continue }
    $code = $cells[1].Trim().Trim('`')
    $docCodes += $code
}
$missingInDoc = @($srcCodes | Where-Object { $docCodes -notcontains $_ })
$extraInDoc = @($docCodes | Where-Object { $srcCodes -notcontains $_ })
if ($missingInDoc.Count -gt 0) { Add-Error ("diag: codes::ALL not in 18 section 3.0: " + ($missingInDoc -join ', ')) }
if ($extraInDoc.Count -gt 0) { Add-Error ("diag: 18 section 3.0 codes not in codes::ALL: " + ($extraInDoc -join ', ')) }
if (($srcCodes | Select-Object -Unique).Count -ne $srcCodes.Count) { Add-Error 'diag: duplicate code strings in codes::ALL' }

$groups = [ordered]@{
    'E-LEX-*' = '词法'; 'E-PARSE-*' = '语法'; 'E-MIR-*' = 'MIR 验证'; 'E-ISR-*' = '中断/ISR'
    'E-DOCTOR-*' = '工具自检（doctor）'; 'W-*' = '警告'; 'E-*（其余）' = '类型/解析/借用/能力/格式/其他语义'
}
$grpCount = @{}
foreach ($g in $groups.Keys) { $grpCount[$g] = 0 }
foreach ($c in $srcCodes) {
    if ($c.StartsWith('E-LEX-')) { $grpCount['E-LEX-*']++ }
    elseif ($c.StartsWith('E-PARSE-')) { $grpCount['E-PARSE-*']++ }
    elseif ($c.StartsWith('E-MIR-')) { $grpCount['E-MIR-*']++ }
    elseif ($c.StartsWith('E-ISR-')) { $grpCount['E-ISR-*']++ }
    elseif ($c.StartsWith('E-DOCTOR-')) { $grpCount['E-DOCTOR-*']++ }
    elseif ($c.StartsWith('W-')) { $grpCount['W-*']++ }
    else { $grpCount['E-*（其余）']++ }
}
$sumRows = @('| 分类（码前缀） | 说明 | 数量 |', '|---|---|---:|')
foreach ($g in $groups.Keys) { $sumRows += "| ``$g`` | $($groups[$g]) | $($grpCount[$g]) |" }
$sumRows += "| **合计** | `codes::ALL` | **$($srcCodes.Count)** |"
$diagSummary = $sumRows -join "`n"
$diagTable = $diagLines -join "`n"

# ---------- concepts (tutorial appendix D) ----------
$secD = Get-Section $tutorial '## 附录 D' '## 附录 E'
$conceptLines = Get-TableLines $secD
$conceptData = Get-DataRows $conceptLines
if ($conceptData.Count -lt 10) { Add-Error "concepts: tutorial appendix D rows $($conceptData.Count) < 10" }
$conceptsTable = $conceptLines -join "`n"

# ---------- fill template ----------
$counts = "$($srcKeywords.Count) 关键字；$($attrData.Count) 属性行（`KNOWN_ATTRS` $($known.Count) + `UNSUPPORTED_ATTRS` 字面量 $($unsupported.Count)）；$($biData.Count) BI；$($srcCodes.Count) 诊断码；18 §8.1 表 $($cliData.Count) 行；教程附录 D $($conceptData.Count) 行"
$out = $tpl
$out = $out.Replace('{{COUNTS}}', $counts)
$out = $out.Replace('{{KEYWORDS_TABLE}}', $kwTable)
$out = $out.Replace('{{ATTR_TABLE}}', $attrTable)
$out = $out.Replace('{{BI_TABLE}}', $biTable)
$out = $out.Replace('{{BI_PLANNED_NOTE}}', $biPlannedNote)
$out = $out.Replace('{{CLI_TABLE}}', $cliTable)
$out = $out.Replace('{{CLI_OPTIONS}}', $cliOptions)
$out = $out.Replace('{{DIAG_SUMMARY}}', $diagSummary)
$out = $out.Replace('{{DIAG_TABLE}}', $diagTable)
$out = $out.Replace('{{CONCEPTS_TABLE}}', $conceptsTable)
foreach ($ph in @('{{COUNTS}}','{{KEYWORDS_TABLE}}','{{ATTR_TABLE}}','{{BI_TABLE}}','{{BI_PLANNED_NOTE}}','{{CLI_TABLE}}','{{CLI_OPTIONS}}','{{DIAG_SUMMARY}}','{{DIAG_TABLE}}','{{CONCEPTS_TABLE}}')) {
    if ($out.Contains($ph)) { Add-Error "template placeholder not replaced: $ph" }
}
if (-not $out.EndsWith("`n")) { $out += "`n" }

# ---------- report / write / compare ----------
Write-Host "== manual-index (GL-05 complete checklist) =="
Write-Host "keywords=$($srcKeywords.Count) attrs_table=$($attrData.Count) known=$($known.Count) unsupported_literal=$($unsupported.Count) bi=$($biData.Count) diag=$($srcCodes.Count) cli_rows=$($cliData.Count) concepts=$($conceptData.Count)"
Write-Host ("diag groups: " + (($groups.Keys | ForEach-Object { "$_=$($grpCount[$_])" }) -join ' '))
if ($errors.Count -gt 0) {
    foreach ($e in $errors) { Write-Host "FAIL: $e" }
    Write-Host "RESULT: FAIL ($($errors.Count) error(s))"
    exit 1
}

$sha = [System.Security.Cryptography.SHA256]::Create()
$mdBytes = [Text.Encoding]::UTF8.GetBytes($out)
$mdHash = ([BitConverter]::ToString($sha.ComputeHash($mdBytes)) -replace '-', '').ToLowerInvariant()
$sha.Dispose()

$drift = $false
if (Test-Path -LiteralPath $outPath) {
    $old = (Read-Utf8 $outPath) -replace "`r`n", "`n"
    if ($old -ne $out) {
        $drift = $true
        Write-Host "DRIFT: existing $OutFile differs from regenerated content (old_len=$($old.Length) new_len=$($out.Length))"
    } else {
        Write-Host "MATCH: existing $OutFile matches regenerated content (len=$($out.Length) sha256=$mdHash)"
    }
} else {
    Write-Host "MISSING: $OutFile does not exist yet"
}

if ($Sync) {
    [IO.File]::WriteAllText($outPath, $out, (New-Object System.Text.UTF8Encoding($false)))
    $commit = ''
    try { $commit = (& git -C $Root rev-parse --short HEAD 2>$null | Select-Object -First 1) } catch { }
    $ev = [ordered]@{
        kind = 'man-complete-list-evidence/1'
        generated_at = (Get-Date).ToString('yyyy-MM-dd HH:mm:ss zzz')
        generator = 'scripts/manual-index.ps1 -Sync'
        source_commit = "$commit"
        output = $OutFile
        md_len = $out.Length
        md_sha256 = $mdHash
        counts = [ordered]@{
            keywords = $srcKeywords.Count
            attr_rows = $attrData.Count
            known_attrs = $known.Count
            unsupported_attrs_literal = $unsupported.Count
            bi_rows = $biData.Count
            diagnostics = $srcCodes.Count
            cli_rows = $cliData.Count
            concepts = $conceptData.Count
        }
        diag_groups = $grpCount
        checks = [ordered]@{
            keywords_appendix_a = ($kwExplain.Count -eq 27)
            keywords_categories = ($kwCat.Count -ge 27)
            diag_codes_bidirectional = (($missingInDoc.Count -eq 0) -and ($extraInDoc.Count -eq 0))
            attrs_table_rows_30 = ($attrData.Count -eq 30)
            bi_rows_32 = ($biData.Count -eq 32)
        }
        upstream = [ordered]@{
            diagnostics_doc = '设计文档/18 §3.0 (generated by scripts/gen-diag-list.ps1)'
            attrs_doc = '设计文档/18 §5'
            keywords_doc = '设计文档/18 §6'
            bi_doc = '设计文档/18 §7 (generated from 设计文档/03 §5 by scripts/contract-bi.ps1)'
            cli_doc = '设计文档/18 §8'
            tutorial = 'docs/manual/00-零基础教程.md 附录 A/D'
        }
        result = 'PASS'
    }
    $json = $ev | ConvertTo-Json -Depth 8
    if (-not $json.EndsWith("`n")) { $json += "`n" }
    [IO.File]::WriteAllText($jsonPath, $json, (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "WROTE $OutFile ($($out.Length) chars)"
    Write-Host "WROTE $JsonOut"
}

if ($CheckOnly) {
    if ($drift -or -not (Test-Path -LiteralPath $outPath)) {
        Write-Host "RESULT: FAIL (drift/missing; run -Sync to regenerate)"
        exit 1
    }
    Write-Host "RESULT: PASS (no drift; counts OK)"
    exit 0
}

if (-not $Sync) {
    Write-Host "RESULT: PASS (dry run; counts/cross-check OK; use -Sync to write or -CheckOnly to verify)"
}
exit 0
