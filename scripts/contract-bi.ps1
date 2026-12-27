# contract-bi.ps1 -- R-04: BI (builtin name) single-source + contract: 03 §5 BI table -> generated 18 §7 index block + JSON; source tables used for planned/source-missing classification.
#
# Sources:
#   03   : 设计文档/03-关键词、属性、内建名与语法总表.md   section 5 (BI-01..BI-32 table)
#   18   : 设计文档/18-附录：诊断码、属性、关键字、CLI总表.md section 7 (内建名索引) + section 1 (内建名索引（N）claim)
#   src  : crates/l-hir/src/resolve.rs      builtin function match (L8b-3..L9a), generic builtin types (lower_generic_type),
#                                           CriticalSection, Box::new alias
#          crates/l-frontend/src/parser.rs   scalar/builtin type names (str/String/AtomicU32/AtomicU64/Cap), layout builtins
#          crates/l-frontend/src/ast.rs      ScalarTy::from_keyword, Type::Never
#          crates/l-types/src/lib.rs         TyData::Format
# R-04 (2026-12-27): authoritative single source = 03 §5 BI table.
#   -Sync        : regenerate 18 §7 generated block (between BI-INDEX markers) + docs/l9.5/gl-07-bi-index-2026-12-27.json
#   -CheckOnly   : read-only verify (CI): 03 §5 -> generated block/JSON drift = FAIL; plus existing checks
#   -VerifyDrift : run the read-only checks and `git diff --exit-code` on the generated files (anti-drift proof)
# Never edits 03/source; with -Sync writes ONLY the 18 §7 generated block + the index JSON; default/-CheckOnly stay read-only.
# NOTE: BI-01..32 is a concept index (types + functions + forms), not an exhaustive function list; source has 117+ builtin
#       function names. Source sets are used only to classify 9 source-missing names as planned/not implemented.
#       Severity: FAIL = objective count/BI-id/claim/single-source drift; WARN = 03<->18 name/index differences;
#                 INFO = source coverage / source-only functions.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1
#   ... -OutDir docs\l9.5 -Label gl-07-bi-contract-2026-12-22
#   ... -CheckOnly     # exit 1 on any FAIL-severity finding (CI; includes single-source drift)
#   ... -Sync          # regenerate 18 §7 BI-INDEX block + index JSON from 03 §5; then git add/commit
#   ... -VerifyDrift   # read-only checks + git diff --exit-code on 18 + index JSON (0 = no drift)
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$OutDir = "",
    [string]$Label = "gl-07-bi-contract-2026-12-22",
    [switch]$CheckOnly,
    [string]$IndexJson = "docs\l9.5\gl-07-bi-index-2026-12-27.json",
    [switch]$Sync,
    [switch]$VerifyDrift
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

function Get-FileSection([string]$path, [string]$from, [string]$to) {
    $d = Read-Utf8 $path
    return Get-Section $d $from $to
}

function Get-UniqueOrdinal([string[]]$arr) {
    $seen = New-Object 'System.Collections.Generic.HashSet[string]'
    $r = @()
    foreach ($x in $arr) {
        if ($null -eq $x) { continue }
        if ($seen.Add([string]$x)) { $r += [string]$x }
    }
    return @($r | Sort-Object)
}

# Normalize a documentation cell/section into builtin-name tokens.
# Handles abbreviated slash lists (e.g. 18: `hashmap_new/insert/get/...` -> hashmap_* ; `format/format_into`).
function Get-Names([string]$text) {
    $out = @()
    foreach ($m in [regex]::Matches($text, '`([^`]+)`')) {
        $raw = $m.Groups[1].Value.Trim()
        # c"..." literal -> c-str
        if ($raw -match '^c"') { $out += 'c-str'; continue }
        # @ forms -> @
        if ($raw.StartsWith('@')) { $out += '@'; continue }
        $segments = $raw -split '/'
        $prefix = ''
        $segIdx = 0
        foreach ($seg in $segments) {
            $s = $seg.Trim()
            if ($segIdx -eq 0 -and $s -match '^([a-z][a-z0-9_]*_)' ) { $prefix = $Matches[1] }
            elseif ($segIdx -gt 0 -and $prefix -ne '' -and $s -match '^[a-z][a-z0-9_]*$' -and -not $s.StartsWith($prefix)) {
                $s = $prefix + $s
            }
            $segIdx += 1
            # strip generics and argument lists
            $s = $s -replace '::<[^>]*>', ''
            $s = $s -replace '<[^>]*>', ''
            $s = $s -replace '\([^)]*\)', ''
            $s = $s -replace '^&', ''
            foreach ($w in ($s -split '[\s,]+')) {
                $w = $w.Trim()
                if ($w -eq '') { continue }
                if ($w -cmatch '^(BI|GAP|OQ|KP|AT|P)-\d') { continue }
                if ($w -cmatch '^(E|W|D|R)-\d') { continue }
                if ($w -eq '...' -or $w -eq '…') { continue }
                if ($w -eq 'c-str') { $out += 'c-str'; continue }
                if ($w -eq '!') { $out += '!'; continue }
                if ($w -eq '?') { $out += '?'; continue }
                if ($w -eq '@') { $out += '@'; continue }
                if ($w -cmatch '^[A-Z]$') { continue }
                if ($w -cmatch '^[A-Z][0-9]+$') { continue }
                if ($w -match '^[A-Za-z_][A-Za-z0-9_:]*$') {
                    if ($w -eq 'AtomicU32' -or $w -eq 'AtomicU64') { $w = 'Atomic' }
                    if ($w -eq '&str') { $w = 'str' }
                    $out += $w
                }
            }
        }
    }
    return Get-UniqueOrdinal $out
}

$script:BiIndexBeginMarker = '<!-- BI-INDEX:BEGIN generated-by=scripts/contract-bi.ps1 authority=03-section5 do-not-edit -->'
$script:BiIndexEndMarker = '<!-- BI-INDEX:END -->'

function ConvertTo-Lf([string]$s) { return ($s -replace "`r`n", "`n" -replace "`r", "`n") }

function Get-TextSha256([string]$s) {
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $bytes = [Text.Encoding]::UTF8.GetBytes($s)
        return (($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString('x2') }) -join '')
    } finally { $sha.Dispose() }
}

function Read-TextWithBomInfo([string]$path) {
    $b = [IO.File]::ReadAllBytes($path)
    $bom = ($b.Length -ge 3 -and $b[0] -eq 0xEF -and $b[1] -eq 0xBB -and $b[2] -eq 0xBF)
    $text = [Text.Encoding]::UTF8.GetString($b)
    if ($bom -and $text.Length -gt 0 -and [int]$text[0] -eq 0xFEFF) { $text = $text.Substring(1) }
    $eol = if ($text -match "`r`n") { "`r`n" } else { "`n" }
    return [pscustomobject]@{ Text = $text; HadBom = $bom; Eol = $eol }
}

function Write-TextPreserve([string]$path, [string]$lfText, [bool]$hadBom, [string]$eol) {
    $out = if ($eol -eq "`r`n") { $lfText -replace "`n", "`r`n" } else { $lfText }
    $enc = New-Object Text.UTF8Encoding($hadBom)
    [IO.File]::WriteAllText($path, $out, $enc)
}

function Get-BiStatusMarker([string]$status) {
    if ($status -match '^\s*✅') { return '✅ 已实现' }
    if ($status -match '^\s*🟡') { return '🟡 部分可用/有缺口' }
    if ($status -match '^\s*⬜') { return '⬜ 规划/未实现' }
    return '见 03 §5'
}

function Get-Bi18Info([string]$path) {
    $doc = Read-Utf8 $path
    $s7 = Get-Section $doc '## 7. ' '## 8. '
    $s1 = Get-Section $doc '## 1. ' '## 2. '
    if ($null -eq $s7) { Write-Error 'cannot locate 18 section 7'; exit 2 }
    $names = @(Get-Names $s7)
    $head = $null; $max = $null
    $m = [regex]::Match($s7, '内建名索引（(\d+)\s*条：BI-01\.\.BI-(\d+)')
    if ($m.Success) { $head = [int]$m.Groups[1].Value; $max = [int]$m.Groups[2].Value }
    $sec1 = $null
    if ($null -ne $s1) { $m = [regex]::Match($s1, '内建名索引（(\d+)）'); if ($m.Success) { $sec1 = [int]$m.Groups[1].Value } }
    $ids = @()
    foreach ($m in [regex]::Matches($s7, 'BI-(\d+)\.\.(\d+)')) {
        for ($k = [int]$m.Groups[1].Value; $k -le [int]$m.Groups[2].Value; $k++) { $ids += $k }
    }
    foreach ($m in [regex]::Matches($s7, 'BI-(\d+)')) { $ids += [int]$m.Groups[1].Value }
    foreach ($m in [regex]::Matches($s7, '\((\d{2})\)')) { $ids += [int]$m.Groups[1].Value }
    $ids = @($ids | Sort-Object -Unique)
    return [pscustomobject]@{ Doc = $doc; Sec7 = $s7; Sec1 = $s1; Names = $names; Head = $head; Max = $max; Sec1Claim = $sec1; Ids = $ids }
}

function New-BiIndexArtifacts {
    param($BiRows, $SrcMissing, $SrcOnlyFuncs, $SrcCovered, $Bi03Names)
    $plannedAll = @()
    $lines = New-Object System.Collections.Generic.List[string]
    $lines.Add($script:BiIndexBeginMarker)
    $lines.Add('> 生成索引（**单一源** = 03 §5 BI 表，即 设计文档/03-关键词、属性、内建名与语法总表.md；由 scripts/contract-bi.ps1 -Sync 生成、-CheckOnly 校验；**勿手改本块**）：**32** 条（BI-01..BI-32）；9 个 source-missing 名保持 **planned/未实现**，不写成已支持。')
    $lines.Add('')
    $lines.Add('| BI | 形式/名称（全部；含 planned） | 类别 | 状态/说明（据 03 §5） |')
    $lines.Add('|---|---|---|---|')
    $jsonRows = @()
    foreach ($r in ($BiRows | Sort-Object Id)) {
        $names = @($r.Names | Sort-Object)
        $planned = @($names | Where-Object { $SrcMissing -ccontains $_ })
        if ($planned.Count -gt 0) { $plannedAll += $planned }
        $nameCell = (@($names | ForEach-Object { '`' + $_ + '`' }) -join ' ')
        if (@($names).Count -eq 0) { $nameCell = (($r.NameCell -replace '`', '') + '（形式名见 03 §5；未计入 85 个可解析名称）') }
        $st = Get-BiStatusMarker $r.Status
        $note = $st + '（详见 03 §5）'
        if ($planned.Count -gt 0) {
            $note += '；**planned/未实现（source-missing）**：' + (@($planned | ForEach-Object { '`' + $_ + '`' }) -join ' ')
        }
        $lines.Add(('| BI-{0:D2} | {1} | {2} | {3} |' -f $r.Id, $nameCell, $r.Category, $note))
        $jsonRows += [ordered]@{
            id = ('BI-{0:D2}' -f $r.Id)
            category = $r.Category
            names = $names
            status_marker = $st
            planned_source_missing = $planned
        }
    }
    $plannedAll = @($plannedAll | Sort-Object -Unique)
    $lines.Add('')
    $lines.Add('> **planned/未实现（source-missing；保持 9 名、不补 BI、不写成已支持）**：' + (@($plannedAll | ForEach-Object { '`' + $_ + '`' }) -join ' ') + '。BI 是 32 项概念索引；源码有 ' + @($SrcOnlyFuncs).Count + ' 个内建函数名不在 BI 表（概念索引 vs 全量函数清单口径差；不因此扩 BI）。')
    $lines.Add('')
    $lines.Add($script:BiIndexEndMarker)
    $block = ($lines -join "`n")
    $blockSha = Get-TextSha256 $block
    $jsonObj = [ordered]@{
        kind = 'man-bi-index/1'
        authority = [ordered]@{
            file = '设计文档/03-关键词、属性、内建名与语法总表.md'
            section = '5'
            rows = $BiRows.Count
            ids = @($BiRows | ForEach-Object { 'BI-{0:D2}' -f $_.Id } | Sort-Object)
            names = @($Bi03Names | Sort-Object)
            count_claim = 32
        }
        target = [ordered]@{
            file = '设计文档/18-附录：诊断码、属性、关键字、CLI总表.md'
            section = '7'
            markers = @($script:BiIndexBeginMarker, $script:BiIndexEndMarker)
            generated_block_sha256 = $blockSha
        }
        counts = [ordered]@{
            bi_ids = $BiRows.Count
            bi_names = @($Bi03Names).Count
            source_covered = @($SrcCovered).Count
            source_missing = @($SrcMissing).Count
            planned_source_missing = @($plannedAll).Count
            source_only_functions = @($SrcOnlyFuncs).Count
        }
        source_missing = [ordered]@{
            names = @($SrcMissing | Sort-Object)
            classification = 'planned/not implemented (source-missing); not supported; not added to BI'
        }
        bi_rows = $jsonRows
        policy = 'Single source = 03 section 5 BI table. 18 section 7 index block and this JSON are generated by scripts/contract-bi.ps1 -Sync; source sets are used only to classify source-missing names as planned/not implemented. BI is a 32-item concept index, not an exhaustive builtin function list.'
        verify = 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\\contract-bi.ps1 -CheckOnly (CI; read-only); -Sync regenerates 18 block + this JSON; -VerifyDrift runs git diff --exit-code on generated files'
    }
    $jsonText = ((($jsonObj | ConvertTo-Json -Depth 12) -replace "`r`n", "`n") + "`n")
    return [pscustomobject]@{ Block = $block; BlockSha = $blockSha; JsonObj = $jsonObj; JsonText = $jsonText; PlannedAll = @($plannedAll) }
}

$biDocPath = Join-Path $Root '设计文档\03-关键词、属性、内建名与语法总表.md'
$appPath = Join-Path $Root '设计文档\18-附录：诊断码、属性、关键字、CLI总表.md'
$resolvePath = Join-Path $Root 'crates\l-hir\src\resolve.rs'
$parserPath = Join-Path $Root 'crates\l-frontend\src\parser.rs'
$astPath = Join-Path $Root 'crates\l-frontend\src\ast.rs'
$typesPath = Join-Path $Root 'crates\l-types\src\lib.rs'
foreach ($p in @($biDocPath, $appPath, $resolvePath, $parserPath, $astPath, $typesPath)) {
    if (-not (Test-Path $p)) { Write-Error "missing $p"; exit 2 }
}

$biDoc = Read-Utf8 $biDocPath
$appDoc = Read-Utf8 $appPath
$resolveSrc = Read-Utf8 $resolvePath
$parserSrc = Read-Utf8 $parserPath
$astSrc = Read-Utf8 $astPath
$typesSrc = Read-Utf8 $typesPath

# ---------------- 03 table ----------------
$sec5 = Get-Section $biDoc '## 5. ' '## 6. '
if ($null -eq $sec5) { Write-Error 'cannot locate 03 section 5'; exit 2 }
$biRows = @()
foreach ($line in ($sec5 -split "`n")) {
    if ($line -notmatch '^\|\s*BI-(\d+)\s*\|') { continue }
    # Split cells on '|' (BI rows do not contain escaped pipes; BI-30 has only 4 cells: no status column).
    $cells = @($line.Trim().Trim('|') -split '\|' | ForEach-Object { $_.Trim() })
    if ($cells.Count -lt 4) { continue }
    $id = [int]($cells[0] -replace '^BI-', '')
    $nameCell = $cells[1]
    $category = $cells[2]
    $ruleCell = $cells[3]
    $statusCell = if ($cells.Count -ge 5) { $cells[4] } else { '' }
    $names = @(Get-Names $nameCell)
    if ($id -eq 11) {
        # BI-11 lists the library type names in the rule column ("`Option`/`Result`/...")
        $firstSentence = ($ruleCell -split '；')[0]
        $names = Get-UniqueOrdinal @(@($names) + @(Get-Names $firstSentence))
    }
    $biRows += [pscustomobject]@{ Id = $id; NameCell = $nameCell; Category = $category; RuleCell = $ruleCell; Status = $statusCell; Names = $names; Cells = $cells.Count }
}
$biIds = @($biRows | ForEach-Object { $_.Id } | Sort-Object -Unique)
$bi03Names = Get-UniqueOrdinal @($biRows | ForEach-Object { $_.Names })

# 03 count claims
$c03 = $null
$m = [regex]::Match($biDoc, '内建名 \*\*(\d+)\*\* 个')
if ($m.Success) { $c03 = [int]$m.Groups[1].Value }
$bi03HeadMax = $null
$m = [regex]::Match($biDoc, 'BI-01\.\.BI-(\d+)')
if ($m.Success) { $bi03HeadMax = [int]$m.Groups[1].Value }

# ---------------- 18 section 7 + section 1 ----------------
$sec7 = Get-Section $appDoc '## 7. ' '## 8. '
$sec1 = Get-Section $appDoc '## 1. ' '## 2. '
if ($null -eq $sec7) { Write-Error 'cannot locate 18 section 7'; exit 2 }
$bi18Names = @(Get-Names $sec7)
$c18 = $null
$m = [regex]::Match($sec7, '内建名索引（(\d+)\s*条：BI-01\.\.BI-(\d+)')
$c18Head = $null; $c18Max = $null
if ($m.Success) { $c18Head = [int]$m.Groups[1].Value; $c18Max = [int]$m.Groups[2].Value }
$c18Sec1 = $null
if ($null -ne $sec1) { $m = [regex]::Match($sec1, '内建名索引（(\d+)）'); if ($m.Success) { $c18Sec1 = [int]$m.Groups[1].Value } }

# BI ids referenced by 18 section 7: BI-NN, BI-NN..NN, and (NN) markers.
$bi18Ids = @()
foreach ($m in [regex]::Matches($sec7, 'BI-(\d+)\.\.(\d+)')) {
    for ($k = [int]$m.Groups[1].Value; $k -le [int]$m.Groups[2].Value; $k++) { $bi18Ids += $k }
}
foreach ($m in [regex]::Matches($sec7, 'BI-(\d+)')) { $bi18Ids += [int]$m.Groups[1].Value }
foreach ($m in [regex]::Matches($sec7, '\((\d{2})\)')) { $bi18Ids += [int]$m.Groups[1].Value }
$bi18Ids = @($bi18Ids | Sort-Object -Unique)

# ---------------- source: builtin functions ----------------
$rl = $resolveSrc -split "`n"
$fnStart = -1; $fnEnd = -1
for ($i = 0; $i -lt $rl.Count; $i++) {
    if ($fnStart -lt 0 -and $rl[$i] -match 'L8b-3') { $fnStart = $i }
    if ($fnStart -ge 0 -and $fnEnd -lt 0 -and $rl[$i] -match '// L9a') { $fnEnd = $i }
}
$srcFuncs = @()
if ($fnStart -ge 0 -and $fnEnd -gt $fnStart) {
    for ($i = $fnStart; $i -lt $fnEnd; $i++) {
        $m = [regex]::Match($rl[$i], '^\s+"([a-z_][a-z0-9_]*)"\s*=>')
        if ($m.Success) { $srcFuncs += $m.Groups[1].Value }
    }
}
# special call forms: Box::new alias; layout builtins (parser)
$srcFuncs += 'Box::new'
foreach ($n in @('size_of', 'align_of', 'offset_of')) {
    if ($parserSrc -match ('"' + $n + '"')) { $srcFuncs += $n }
}
$srcFuncs = Get-UniqueOrdinal $srcFuncs

# ---------------- source: builtin types ----------------
$srcTypes = @()
# scalars: ScalarTy::from_keyword
$m = [regex]::Match($astSrc, 'impl ScalarTy \{(.*?)pub fn as_str', [Text.RegularExpressions.RegexOptions]::Singleline)
if ($m.Success) {
    foreach ($x in [regex]::Matches($m.Groups[1].Value, '"([a-z0-9]+)"\s*=>')) { $srcTypes += $x.Groups[1].Value }
}
# generic builtin types: lower_generic_type match arms
$m = [regex]::Match($resolveSrc, 'fn lower_generic_type\([^\n]*\n(.*?)\n\s*\};', [Text.RegularExpressions.RegexOptions]::Singleline)
if ($m.Success) {
    foreach ($x in [regex]::Matches($m.Groups[1].Value, '(?m)^\s+"([A-Za-z_][A-Za-z0-9_]*)"\s*=>')) { $srcTypes += $x.Groups[1].Value }
}
# parser special type names
foreach ($x in [regex]::Matches($parserSrc, '"(str|String|AtomicU32|AtomicU64)"\s*=>\s*Type::')) { $srcTypes += $x.Groups[1].Value }
if ($parserSrc -match 'name == "Cap"') { $srcTypes += 'Cap' }
if ($resolveSrc -match 'name == "CriticalSection"') { $srcTypes += 'CriticalSection' }
if ($typesSrc -match 'TyData::Format') { $srcTypes += 'Format' }
if ($astSrc -match 'Never') { $srcTypes += '!' }
$srcTypes = Get-UniqueOrdinal @($srcTypes | ForEach-Object { if ($_ -eq 'AtomicU32' -or $_ -eq 'AtomicU64') { 'Atomic' } else { $_ } })

# ---------------- source: forms (syntax-level) ----------------
$srcForms = @()
if ($parserSrc -match 'asm') { $srcForms += 'asm' }
if ($parserSrc -match 'TokenKind::Question|Question') { $srcForms += '?' }
if ($parserSrc -match 'interpolat|At\b|TokenKind::At|@name|@\{') { $srcForms += '@' }
$srcForms = Get-UniqueOrdinal $srcForms

$allSrc = Get-UniqueOrdinal @(@($srcTypes) + @($srcFuncs) + @($srcForms))

# ---------------- single source (R-04): 03 §5 -> 18 §7 generated block + index JSON ----------------
$srcMissing = @($bi03Names | Where-Object { $allSrc -cnotcontains $_ })
$srcCovered = @($bi03Names | Where-Object { $allSrc -ccontains $_ })
$srcOnlyFuncs = @($srcFuncs | Where-Object { $bi03Names -cnotcontains $_ })
$srcTypeNames = @($srcTypes | Where-Object { $_ -ne '!' })
$srcOnlyTypes = @($srcTypeNames | Where-Object { $bi03Names -cnotcontains $_ -and $_ -cne 'Atomic' })
$plannedExpected = @('Arc', 'Cell', 'CStr', 'c-str', 'fmt::write', 'log', 'MaybeUninit', 'Rc', 'RefCell')
$biIndex = New-BiIndexArtifacts -BiRows $biRows -SrcMissing $srcMissing -SrcOnlyFuncs $srcOnlyFuncs -SrcCovered $srcCovered -Bi03Names $bi03Names
$indexJsonPath = if ([IO.Path]::IsPathRooted($IndexJson)) { $IndexJson } else { Join-Path $Root $IndexJson }
if ($Sync) {
    $bd = Read-TextWithBomInfo $appPath
    $lf = ConvertTo-Lf $bd.Text
    $mBlock = [regex]::Match($lf, '(?s)' + [regex]::Escape($script:BiIndexBeginMarker) + '.*?' + [regex]::Escape($script:BiIndexEndMarker))
    if (-not $mBlock.Success) { Write-Error 'cannot locate BI-INDEX markers in 18 §7 (add markers first)'; exit 2 }
    $newLf = $lf.Substring(0, $mBlock.Index) + $biIndex.Block + $lf.Substring($mBlock.Index + $mBlock.Length)
    Write-TextPreserve $appPath $newLf $bd.HadBom $bd.Eol
    $jdir = Split-Path -Parent $indexJsonPath
    if ($jdir -and -not (Test-Path $jdir)) { [void](New-Item -ItemType Directory -Force -Path $jdir) }
    [IO.File]::WriteAllText($indexJsonPath, $biIndex.JsonText, (New-Object Text.UTF8Encoding($false)))
    Write-Host ("SYNC: wrote 18 §7 BI-INDEX block (sha256=" + $biIndex.BlockSha + ") + " + $IndexJson)
    $st18 = Get-Bi18Info $appPath
    $appDoc = $st18.Doc; $sec7 = $st18.Sec7; $sec1 = $st18.Sec1
    $bi18Names = @($st18.Names); $c18Head = $st18.Head; $c18Max = $st18.Max; $c18Sec1 = $st18.Sec1Claim; $bi18Ids = @($st18.Ids)
}

# ---------------- comparison ----------------
$drift = @()
function Add-Drift([string]$id, [string]$severity, [string]$detail) {
    $script:drift += [pscustomobject]@{ id = $id; severity = $severity; detail = $detail }
}

# 1. BI id integrity (03)
$expectedIds = 1..32
$missingIds = @($expectedIds | Where-Object { $biIds -notcontains $_ })
$extraIds = @($biIds | Where-Object { $_ -lt 1 -or $_ -gt 32 })
if ($missingIds.Count -gt 0) { Add-Drift 'bi03_missing_ids' 'fail' ("03 BI table missing BI ids: " + ($missingIds -join ', ')) }
if ($extraIds.Count -gt 0) { Add-Drift 'bi03_extra_ids' 'fail' ("03 BI table has out-of-range BI ids: " + ($extraIds -join ', ')) }
if ($biRows.Count -ne $biIds.Count) { Add-Drift 'bi03_duplicate_ids' 'fail' ("03 BI table has duplicate BI ids (rows=$($biRows.Count), unique=$($biIds.Count))") }
$badShape = @($biRows | Where-Object { $_.Cells -ne 5 })
if ($badShape.Count -gt 0) {
    Add-Drift 'bi03_row_cells' 'info' ("03 BI rows without 5 cells (编号|名称|类别|规则|状态): " + (($badShape | ForEach-Object { "BI-$($_.Id)($($_.Cells) cells)" }) -join ', '))
}

# 2. count claims
if ($null -eq $c03) { Add-Drift 'bi03_count_claim_missing' 'warn' '03 has no "内建名 **N** 个" claim' }
elseif ($c03 -ne $biRows.Count) { Add-Drift 'bi03_count_claim' 'fail' ("03 says 内建名 **$c03** 个, table rows = $($biRows.Count)") }
if ($null -eq $c18Head) { Add-Drift 'bi18_count_claim_missing' 'warn' '18 section 7 has no "内建名索引（N 条：BI-01..BI-M）" heading' }
else {
    if ($c18Head -ne $biRows.Count) { Add-Drift 'bi18_header_count' 'fail' ("18 §7 says $c18Head 条, 03 rows = $($biRows.Count)") }
    if ($c18Max -ne 32) { Add-Drift 'bi18_header_max' 'fail' ("18 §7 says BI-01..BI-$c18Max, expected BI-01..BI-32") }
}
if ($null -ne $c18Sec1) {
    if ($c18Sec1 -ne $c18Head) { Add-Drift 'bi18_sec1_vs_sec7' 'fail' ("18 §1 says 内建名索引（$c18Sec1） but §7 says $c18Head 条（BI-01..BI-$c18Max）") }
} else {
    Add-Drift 'bi18_sec1_claim_missing' 'warn' '18 §1 has no "内建名索引（N）" claim to cross-check'
}

# 3. 18 referenced BI ids
$bi18Missing = @($expectedIds | Where-Object { $bi18Ids -notcontains $_ })
$bi18Unknown = @($bi18Ids | Where-Object { $_ -lt 1 -or $_ -gt 32 })
if ($bi18Missing.Count -gt 0) { Add-Drift 'bi18_unreferenced_ids' 'warn' ("18 §7 does not reference BI ids: " + ($bi18Missing -join ', ')) }
if ($bi18Unknown.Count -gt 0) { Add-Drift 'bi18_unknown_ids' 'fail' ("18 §7 references unknown BI ids: " + ($bi18Unknown -join ', ')) }

# 4. name sets 03 vs 18
$only03 = @($bi03Names | Where-Object { $bi18Names -cnotcontains $_ })
$only18 = @($bi18Names | Where-Object { $bi03Names -cnotcontains $_ })
if ($only03.Count -gt 0) { Add-Drift 'names_only_in_03' 'warn' ("names in 03 BI table but not in 18 §7: " + ($only03 -join ', ')) }
if ($only18.Count -gt 0) { Add-Drift 'names_only_in_18' 'warn' ("names in 18 §7 but not in 03 BI table: " + ($only18 -join ', ')) }

# 5. source coverage of 03 names
$srcMissing = @($bi03Names | Where-Object { $allSrc -cnotcontains $_ })
$srcCovered = @($bi03Names | Where-Object { $allSrc -ccontains $_ })
if ($srcMissing.Count -gt 0) {
    Add-Drift 'names_not_found_in_source' 'info' ("03 BI names not found by the parsed source sets (planned / not implemented / or extraction gap): " + ($srcMissing -join ', '))
}
$srcOnlyFuncs = @($srcFuncs | Where-Object { $bi03Names -cnotcontains $_ })
if ($srcOnlyFuncs.Count -gt 0) {
    Add-Drift 'source_only_functions' 'info' ("builtin function names in resolve.rs/parser not listed in 03 BI table (BI is a 32-item concept index, not a full function list): " + ($srcOnlyFuncs -join ', '))
}
$srcTypeNames = @($srcTypes | Where-Object { $_ -ne '!' })
# AtomicU32/U64 map to Atomic; str/String etc. are in BI; only report unexpected extras
$srcOnlyTypes = @($srcTypeNames | Where-Object { $bi03Names -cnotcontains $_ -and $_ -cne 'Atomic' })
if ($srcOnlyTypes.Count -gt 0) { Add-Drift 'source_only_types' 'warn' ("source builtin types not in 03 BI table: " + ($srcOnlyTypes -join ', ')) }

# 6. single source: 03 §5 -> 18 §7 generated block + index JSON (R-04; fail = drift)
$sec7Now = Get-Section (Read-Utf8 $appPath) '## 7. ' '## 8. '
$mBlockNow = if ($null -ne $sec7Now) { [regex]::Match($sec7Now, '(?s)' + [regex]::Escape($script:BiIndexBeginMarker) + '.*?' + [regex]::Escape($script:BiIndexEndMarker)) } else { $null }
if ($null -eq $mBlockNow -or -not $mBlockNow.Success) {
    Add-Drift 'bi_single_source_block_missing' 'fail' '18 §7 lacks BI-INDEX markers (required for generated single source; run -Sync after adding markers)'
} else {
    $curBlock = (ConvertTo-Lf $mBlockNow.Value).TrimEnd()
    $expBlock = (ConvertTo-Lf $biIndex.Block).TrimEnd()
    if ($curBlock -cne $expBlock) {
        Add-Drift 'bi_single_source_block_drift' 'fail' ("18 §7 generated block differs from 03 §5-derived block (current sha256=" + (Get-TextSha256 $curBlock) + "; expected=" + $biIndex.BlockSha + "); run scripts\\contract-bi.ps1 -Sync then commit")
    }
}
if (-not (Test-Path $indexJsonPath)) {
    Add-Drift 'bi_single_source_json_missing' 'fail' ("missing generated BI index JSON: " + $IndexJson + "; run -Sync")
} else {
    $curJson = (ConvertTo-Lf (Read-Utf8 $indexJsonPath)).TrimEnd()
    $expJson = (ConvertTo-Lf $biIndex.JsonText).TrimEnd()
    if ($curJson -cne $expJson) {
        Add-Drift 'bi_single_source_json_drift' 'fail' ("BI index JSON differs from 03 §5-derived JSON: " + $IndexJson + "; run -Sync")
    }
}
$plannedAll = @($biIndex.PlannedAll)
$plannedMissing = @($plannedExpected | Where-Object { $plannedAll -cnotcontains $_ })
if (@($plannedAll).Count -ne 9 -or $plannedMissing.Count -gt 0) {
    Add-Drift 'bi_single_source_planned_set' 'warn' ("source-missing planned set != known 9 (planned=" + @($plannedAll).Count + "; missing=" + ($plannedMissing -join ', ') + "); re-review planned list; do not claim supported")
}
$ssFail = @($drift | Where-Object { $_.id -like 'bi_single_source_*' -and $_.severity -eq 'fail' }).Count

$failCount = @($drift | Where-Object { $_.severity -eq 'fail' }).Count
$warnCount = @($drift | Where-Object { $_.severity -eq 'warn' }).Count
$infoCount = @($drift | Where-Object { $_.severity -eq 'info' }).Count

Write-Host '== contract-bi (R-04 / GL-07) =='
Write-Host ("03 rows={0} ids={1}..{2} names={3} | 18 §7 ids={4} names={5} | source funcs={6} types={7} forms={8}" -f $biRows.Count, ($biIds | Measure-Object -Minimum).Minimum, ($biIds | Measure-Object -Maximum).Maximum, $bi03Names.Count, $bi18Ids.Count, $bi18Names.Count, $srcFuncs.Count, $srcTypes.Count, $srcForms.Count)
Write-Host ("claims: 03=内建名 {0} 个 | 18 §7={1} 条/BI-01..{2} | 18 §1=内建名索引({3})" -f $c03, $c18Head, $c18Max, $c18Sec1)
Write-Host ("03 names covered by source: {0}/{1}; source-missing: [{2}]" -f $srcCovered.Count, $bi03Names.Count, ($srcMissing -join ', '))
foreach ($d in $drift) { Write-Host ("  [{0}] {1}: {2}" -f $d.severity.ToUpper(), $d.id, $d.detail) }
Write-Host ("single-source: 03 §5 -> 18 §7 block + JSON: {0} (block_sha256={1}; planned={2})" -f $(if ($ssFail -eq 0) { 'PASS' } else { 'DRIFT' }), $biIndex.BlockSha, @($plannedAll).Count)
Write-Host ("RESULT: {0} fail, {1} warn, {2} info  ->  {3}" -f $failCount, $warnCount, $infoCount, $(if ($failCount -eq 0) { 'PASS' } else { 'DRIFT' }))

if ($OutDir) {
    $dir = if ([IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $Root $OutDir }
    if (-not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $gitHead = ''
    try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = '' }
    $obj = [ordered]@{
        kind = 'man-contract-bi/1'
        generated_at = (Get-Date).ToString('o')
        git_head = $gitHead
        root = $Root
        scope = 'BI single source (R-04): 03 §5 BI-01..32 authoritative -> generated 18 §7 block + index JSON; source sets used for planned/source-missing classification; BI is a concept index, source function list is larger'
        doc03 = [ordered]@{ file = '设计文档/03-关键词、属性、内建名与语法总表.md'; rows = $biRows.Count; ids = $biIds; count_claim = $c03; names = $bi03Names; rows_detail = @($biRows | ForEach-Object { [ordered]@{ id = $_.Id; category = $_.Category; status = $_.Status; names = $_.Names } }) }
        doc18 = [ordered]@{ file = '设计文档/18-附录：诊断码、属性、关键字、CLI总表.md'; section7_count_claim = $c18Head; section7_max_id = $c18Max; section1_claim = $c18Sec1; referenced_ids = $bi18Ids; names = $bi18Names }
        source = [ordered]@{ builtin_functions = $srcFuncs; builtin_types = $srcTypes; forms = $srcForms; source_only_functions = $srcOnlyFuncs; source_only_types = $srcOnlyTypes; names_not_found = $srcMissing; covered = $srcCovered.Count; total = $bi03Names.Count }
        diff = [ordered]@{ only_in_03 = $only03; only_in_18 = $only18; bi18_missing_ids = $bi18Missing; bi18_unknown_ids = $bi18Unknown }
        single_source = [ordered]@{ authority = '03 §5 BI table'; target_18_block_sha256 = $biIndex.BlockSha; index_json = $IndexJson; planned_source_missing = @($plannedAll); drift = ($ssFail -gt 0) }
        drift = @($drift | ForEach-Object { [ordered]@{ id = $_.id; severity = $_.severity; detail = $_.detail } })
        ok = ($failCount -eq 0)
        fail_count = $failCount; warn_count = $warnCount; info_count = $infoCount
    }
    $jsonPath = Join-Path $dir ($Label + '.json')
    [IO.File]::WriteAllText($jsonPath, ($obj | ConvertTo-Json -Depth 10), (New-Object Text.UTF8Encoding($false)))

    $sb = New-Object Text.StringBuilder
    function W([string]$s) { [void]$sb.AppendLine($s) }
    W ('# GL-07 / R-04 BI 内建名契约对照报告（自动生成：' + $Label + '）')
    W ''
    W ('> 生成时间：' + $obj.generated_at + '；基线 git HEAD：`' + $gitHead + '`（工作树含并行 AI 文件；非发布/Gate 声明）。')
    W '> 由 `scripts/contract-bi.ps1` **只读**生成（不写 03/18/源码）；是**对照/清单**，不是单一源生成器。'
    W ''
    W '## 1. 计数与 BI 编号'
    W ''
    W ('| 项 | 值 |'); W '|---|---|'
    W ('| 03 表 BI 行数 | ' + $biRows.Count + ' |')
    W ('| 03 标题计数声明 | ' + $(if ($null -eq $c03) { '无' } else { $c03 }) + ' |')
    W ('| 18 §7 标题计数 | ' + $(if ($null -eq $c18Head) { '无' } else { "$c18Head 条 / BI-01..BI-$c18Max" }) + ' |')
    W ('| 18 §1 计数声明 | ' + $(if ($null -eq $c18Sec1) { '无' } else { $c18Sec1 }) + ' |')
    W ('| 18 §7 引用 BI 编号 | ' + $bi18Ids.Count + ' 个 |')
    W ('| 源码内建函数（resolve match + Box::new + layout） | ' + $srcFuncs.Count + ' |')
    W ('| 源码内建类型（scalar/generic/parser/resolve/types） | ' + $srcTypes.Count + ' |')
    W ('| 源码内建形式（语法级） | ' + $(if ($srcForms.Count -eq 0) { '未解析到' } else { ($srcForms -join '、') }) + ' |')
    W ''
    W '## 2. 发现（fail / warn / info）'
    W ''
    if ($drift.Count -eq 0) { W '无。' } else {
        W '| 级别 | id | 说明 |'; W '|---|---|---|'
        foreach ($d in $drift) { W ('| ' + $d.severity + ' | `' + $d.id + '` | ' + (([string]$d.detail) -replace '\|', '\|') + ' |') }
        W ''
        W ('合计：**fail=' + $failCount + '，warn=' + $warnCount + '，info=' + $infoCount + '** → ' + $(if ($failCount -eq 0) { 'PASS' } else { 'DRIFT' }) + '。')
    }
    W ''
    W '## 3. 03 ↔ 18 名称差'
    W ''
    W ('- 仅 03 有：' + $(if ($only03.Count -eq 0) { '无' } else { '`' + ($only03 -join '`、`') + '`' }))
    W ('- 仅 18 有：' + $(if ($only18.Count -eq 0) { '无' } else { '`' + ($only18 -join '`、`') + '`' }))
    W ('- 18 §7 未引用 BI 编号：' + $(if ($bi18Missing.Count -eq 0) { '无' } else { ($bi18Missing -join '、') }))
    W ''
    W '## 4. 源码覆盖（03 的 32 条 BI 名称）'
    W ''
    W ('- 被源码集覆盖：**' + $srcCovered.Count + '/' + $bi03Names.Count + '**')
    W ('- 源码未找到（规划/未实现或抽取缺口）：' + $(if ($srcMissing.Count -eq 0) { '无' } else { '`' + ($srcMissing -join '`、`') + '`' }))
    W ('- 源码有而 03 BI 表未列的内建函数（BI 是概念索引，非全量函数清单）：' + $(if ($srcOnlyFuncs.Count -eq 0) { '无' } else { '`' + ($srcOnlyFuncs -join '`、`') + '`' }))
    W ''
    W '## 5. 口径/限制（如实）'
    W ''
    W '- **R-04 单一源/生成化**：权威源=03 §5 BI 表；18 §7 的 BI-INDEX 生成块与 `docs/l9.5/gl-07-bi-index-2026-12-27.json` 由 `-Sync` 生成；`-CheckOnly` 校验 drift（fail）；`-VerifyDrift` 追加 `git diff --exit-code`。BI 是“32 条概念索引”，源码 117+ 内建函数名并不都在 BI 表（`vec_*`/`string_*`/`str_*`/`user_*`/`atomic_*`/`volatile_*`/`mmio_*` 等）；源码集只用于把 9 个 source-missing 名标为 planned/未实现（不写成已支持、不补 BI）。'
    W '- **抽取是启发式**：源码函数名取自 `resolve.rs` 的 `L8b-3..L9a` match + `Box::new` 别名 + parser 布局内建；类型取自 `ScalarTy::from_keyword`、`lower_generic_type`、parser 特殊名、`CriticalSection`/`Format`/`!` 证据；形式（`asm`/`?`/`@`）按 parser 关键字探测。'
    W '- **fail 仅用于客观不一致**（计数/id/18 §1↔§7 等）；名称粒度差为 warn；源码覆盖为 info。'
    W '- **未修改** 03/18/源码；发现需 Lead/主线决定是否修（18 §1 的“内建名索引（N）”与 §7 不一致属 18 章；R-01 已收口，本轮未改 18）。'
    W ''
    W '## 6. 复现'
    W ''
    W '```powershell'
    W ('powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -OutDir docs\l9.5 -Label ' + $Label)
    W 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -CheckOnly'
    W '```'
    $mdPath = Join-Path $dir ($Label + '.md')
    [IO.File]::WriteAllText($mdPath, $sb.ToString(), (New-Object Text.UTF8Encoding($false)))
    Write-Host "WROTE $mdPath"
    Write-Host "WROTE $jsonPath"
}

$gitDiffCode = 0
if ($VerifyDrift) {
    $rel18 = '设计文档/18-附录：诊断码、属性、关键字、CLI总表.md'
    $relJson = ($IndexJson -replace '\\', '/')
    & git -C $Root diff --exit-code -- $rel18 $relJson | Out-Null
    $gitDiffCode = $LASTEXITCODE
    Write-Host ("DRIFT: git diff --exit-code -- 18 + index JSON -> exit={0}" -f $gitDiffCode)
}
if (($CheckOnly -or $VerifyDrift) -and ($failCount -gt 0 -or $gitDiffCode -ne 0)) { exit 1 }
exit 0
