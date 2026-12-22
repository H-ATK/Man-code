# contract-all.ps1 -- GL-07 read-only contract diff runner (diagnostics + attributes + keywords + CLI).
#
# Runs, read-only:
#   scripts/gen-diag-list.ps1 -CheckOnly        (codes::ALL vs design doc 18 section 3)
#   scripts/contract-attrs.ps1 -CheckOnly       (KNOWN_ATTRS/UNSUPPORTED_ATTRS vs 18 section 5)
#   scripts/contract-keywords.ps1 -CheckOnly    (KEYWORDS vs 18 section 6 + contract.rs)
#   scripts/contract-cli.ps1 -CheckOnly         (lanc --help / main.rs dispatch vs 18 section 8)
# Never edits design doc 18 (Lead-owned); only reports drift. Writes optional -OutDir report files.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1
#   ... -OutDir docs\l9.5 -Label gl-07-contract-diff-2026-12-22
#   ... -CheckOnly     # exit 1 when any FAIL-severity drift exists (CI-ready once 18 is fixed)
#   ... -Lanc target\debug\lanc.exe
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Lanc = "",
    [string]$OutDir = "",
    [string]$Label = "gl-07-contract-diff-2026-12-22",
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Continue'

function Read-Utf8([string]$p) {
    $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
    return $t.TrimStart([char]0xFEFF)
}

$psExe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
if (-not (Test-Path $psExe)) { $psExe = 'powershell' }

function Invoke-Child([string]$script, [string[]]$extra) {
    if ($null -eq $extra) { $extra = @() }
    $tmp = [IO.Path]::GetTempFileName()
    try {
        $all = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $script, '-Root', $Root, '-CheckOnly', '-JsonOut', $tmp) + $extra
        $out = & $psExe @all 2>&1 | Out-String
        $code = $LASTEXITCODE
        $json = $null
        if (Test-Path $tmp) {
            $raw = Read-Utf8 $tmp
            if ($raw.Trim().Length -gt 0) { try { $json = $raw | ConvertFrom-Json } catch { $json = $null } }
        }
        return [pscustomobject]@{ script = $script; exit = $code; output = $out.Trim(); json = $json }
    } finally {
        Remove-Item -Force $tmp -ErrorAction SilentlyContinue
    }
}

$areas = [ordered]@{}
$allDrift = @()
function Add-AreaDrift([string]$area, [string]$id, [string]$severity, [string]$detail) {
    $script:allDrift += [pscustomobject]@{ area = $area; id = $id; severity = $severity; detail = $detail }
}

# --- 1. diagnostics ---------------------------------------------------------
$genDiag = Join-Path $PSScriptRoot 'gen-diag-list.ps1'
$diagOut = & $psExe -NoProfile -ExecutionPolicy Bypass -File $genDiag -CheckOnly 2>&1 | Out-String
$diagExit = $LASTEXITCODE
$diagMissing = @()
$diagExtras = @()
$diagAll = $null
$m = [regex]::Match($diagOut, 'OK: all (\d+) codes present in 18')
if ($m.Success) { $diagAll = [int]$m.Groups[1].Value }
$m = [regex]::Match($diagOut, 'EXTRA codes in 18 not in codes::ALL \((\d+)\):\r?\n((?:  [^\r\n]+\r?\n?)+)')
if ($m.Success) {
    foreach ($x in [regex]::Matches($m.Groups[2].Value, '(?m)^\s+(\S.*?)\s*$')) { $diagExtras += $x.Groups[1].Value }
}
$m = [regex]::Match($diagOut, 'MISSING diagnostic codes in 18 \((\d+)\):\r?\n((?:  [^\r\n]+\r?\n?)+)')
if ($m.Success) {
    foreach ($x in [regex]::Matches($m.Groups[2].Value, '(?m)^\s+(\S.*?)\s*$')) { $diagMissing += $x.Groups[1].Value }
}
$diagOk = ($diagExit -eq 0 -and $diagMissing.Count -eq 0)
if ($diagMissing.Count -gt 0) { Add-AreaDrift 'diagnostics' 'diag_missing_in_doc' 'fail' ("codes::ALL missing from 18: " + ($diagMissing -join ', ')) }
if ($diagExtras.Count -gt 0) { Add-AreaDrift 'diagnostics' 'diag_extra_in_doc' 'info' ("18 mentions {0} code-like tokens not in codes::ALL (prefix artifacts / tool-level / planned; needs triage): {1}" -f $diagExtras.Count, ($diagExtras -join ', ')) }
$areas['diagnostics'] = [ordered]@{ ok = $diagOk; exit = $diagExit; codes_in_all = $diagAll; missing = $diagMissing; extras = $diagExtras; extra_count = $diagExtras.Count; raw = @($diagOut -split "\r?\n" | Where-Object { $_.Trim() }) }

# --- 2. attributes ----------------------------------------------------------
$attrsRun = Invoke-Child (Join-Path $PSScriptRoot 'contract-attrs.ps1') @()
$attrsJson = $attrsRun.json
$attrsOk = ($null -ne $attrsJson -and $attrsJson.ok)
if ($null -ne $attrsJson) {
    foreach ($d in $attrsJson.drift) { Add-AreaDrift 'attrs' $d.id $d.severity $d.detail }
}
$areas['attrs'] = $attrsJson

# --- 3. keywords ------------------------------------------------------------
$kwRun = Invoke-Child (Join-Path $PSScriptRoot 'contract-keywords.ps1') @()
$kwJson = $kwRun.json
$kwOk = ($null -ne $kwJson -and $kwJson.ok)
if ($null -ne $kwJson) {
    foreach ($d in $kwJson.drift) { Add-AreaDrift 'keywords' $d.id $d.severity $d.detail }
}
$areas['keywords'] = $kwJson

# --- 4. CLI -----------------------------------------------------------------
$cliRun = Invoke-Child (Join-Path $PSScriptRoot 'contract-cli.ps1') $(if ($Lanc) { @('-Lanc', $Lanc) } else { @() })
$cliJson = $cliRun.json
$cliOk = ($null -ne $cliJson -and $cliJson.ok)
if ($null -ne $cliJson) {
    foreach ($d in $cliJson.drift) { Add-AreaDrift 'cli' $d.id $d.severity $d.detail }
}
$areas['cli'] = $cliJson

# --- summary ----------------------------------------------------------------
$failCount = @($allDrift | Where-Object { $_.severity -eq 'fail' }).Count
$warnCount = @($allDrift | Where-Object { $_.severity -eq 'warn' }).Count
$infoCount = @($allDrift | Where-Object { $_.severity -eq 'info' }).Count
$overallOk = ($failCount -eq 0)

Write-Host '== contract-all (GL-07) =='
Write-Host ("diagnostics: {0} ({1} codes, {2} extras, {3} missing)" -f $(if ($diagOk) { 'PASS' } else { 'DRIFT' }), $diagAll, $diagExtras.Count, $diagMissing.Count)
Write-Host ("attrs:       {0}" -f $(if ($attrsOk) { 'PASS' } else { 'DRIFT' }))
Write-Host ("keywords:    {0}" -f $(if ($kwOk) { 'PASS' } else { 'DRIFT' }))
Write-Host ("cli:         {0}" -f $(if ($cliOk) { 'PASS' } else { 'DRIFT' }))
Write-Host ("TOTAL: fail={0} warn={1} info={2}  ->  {3}" -f $failCount, $warnCount, $infoCount, $(if ($overallOk) { 'PASS' } else { 'DRIFT' }))

$gitHead = ''
try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = '' }

$combined = [ordered]@{
    kind = 'man-contract-all/1'
    generated_at = (Get-Date).ToString('o')
    git_head = $gitHead
    root = $Root
    areas = $areas
    drift = @($allDrift | ForEach-Object { [ordered]@{ area = $_.area; id = $_.id; severity = $_.severity; detail = $_.detail } })
    summary = [ordered]@{ fail = $failCount; warn = $warnCount; info = $infoCount; ok = $overallOk }
}

if ($OutDir) {
    $dir = if ([IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $Root $OutDir }
    if (-not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $jsonPath = Join-Path $dir ($Label + '.json')
    [IO.File]::WriteAllText($jsonPath, ($combined | ConvertTo-Json -Depth 12), (New-Object Text.UTF8Encoding($false)))

    # Human-readable generated summary.
    $sb = New-Object Text.StringBuilder
    function W([string]$s) { [void]$sb.AppendLine($s) }
    W ('# GL-07 契约差异报告（自动生成：' + $Label + '）')
    W ''
    W ('> 生成时间：' + $combined.generated_at + '；基线 git HEAD：`' + $gitHead + '`（工作树含并行 AI 文件；非发布/Gate 声明）。')
    W '> 由 `scripts/contract-all.ps1` 只读生成（脚本本身不写 18）；2026-12-22 二期 R-01 已由 Lead 特批对齐 18 §5/§8/§4.5/§9/§10/§11（见 `gl-07-contract-review-2026-12-22.md` §0.0）；后续差异需 Lead/主线修复或明确 waiver。'
    W '> 说明：这是**当前工作树**的快照（含 B4 WIP 构建的 `lanc`），不是 Gate 通过/发布声明；机器可读数据见同名 `.json`。'
    W ''
    W '## 1. 总览'
    W ''
    W '| 契约面 | 结果 | fail | warn | info |'
    W '|---|---|---:|---:|---:|'
    foreach ($a in @('diagnostics', 'attrs', 'keywords', 'cli')) {
        $sub = $areas[$a]
        $f = 0; $w = 0; $i = 0
        if ($null -ne $sub) {
            if ($null -ne $sub.fail_count) { $f = [int]$sub.fail_count }
            if ($null -ne $sub.warn_count) { $w = [int]$sub.warn_count }
            if ($null -ne $sub.info_count) { $i = [int]$sub.info_count }
        }
        if ($a -eq 'diagnostics') { $f = $diagMissing.Count; $i = @($diagExtras).Count; $i = if ($i -gt 0) { 1 } else { 0 } }
        $ok = $false
        if ($a -eq 'diagnostics') { $ok = $diagOk } elseif ($null -ne $sub) { $ok = [bool]$sub.ok }
        W ("| {0} | {1} | {2} | {3} | {4} |" -f $a, $(if ($ok) { 'PASS' } else { 'DRIFT' }), $f, $w, $i)
    }
    W ("| **合计** | **{0}** | **{1}** | **{2}** | **{3}** |" -f $(if ($overallOk) { 'PASS' } else { 'DRIFT' }), $failCount, $warnCount, $infoCount)
    W ''
    W '## 2. 差异明细'
    W ''
    if ($allDrift.Count -eq 0) { W '当前无差异。' }
    else {
        W '| 面 | 级别 | id | 说明 |'
        W '|---|---|---|---|'
        foreach ($d in $allDrift) {
            $detail = ([string]$d.detail) -replace '\|', '\|'
            W ('| {0} | {1} | `{2}` | {3} |' -f $d.area, $d.severity, $d.id, $detail)
        }
    }
    W ''
    W '## 3. 诊断码（codes::ALL ↔ 18 §3）'
    W ''
    W ('- 18 覆盖 codes::ALL：**{0}** 条（`gen-diag-list.ps1 -CheckOnly` exit={1}）。' -f $diagAll, $diagExit)
    W ('- `codes::ALL` 存在但 18 没有：{0}。' -f $(if ($diagMissing.Count -eq 0) { '无' } else { ($diagMissing -join '、') }))
    W ('- 18 出现但 `codes::ALL` 没有（{0} 个，需分诊：正则前缀/工具级/规划码）：{1}。' -f $diagExtras.Count, $(if ($diagExtras.Count -eq 0) { '无' } else { '`' + ($diagExtras -join '`、`') + '`' }))
    W ''
    W '## 4. 属性（KNOWN_ATTRS/UNSUPPORTED_ATTRS ↔ 18 §5）'
    W ''
    if ($null -ne $areas['attrs']) {
        $aj = $areas['attrs']
        W ('- 源码：`KNOWN_ATTRS` **{0}** 项；`UNSUPPORTED_ATTRS` 字面量 **{1}** 项；有效未实现 **{2}** 项（交集扣除特殊处理的 repr）；18 表 **{3}** 行 / **{4}** 个唯一名字。' -f $aj.source.known_count, $aj.source.unsupported_literal_count, $aj.source.effective_unsupported_count, $aj.doc.rows, $aj.doc.unique_names.Count)
        W ("- 源码有而 18 表无：{0}；18 表有而源码无：{1}。" -f $(if ($aj.doc.known_not_in_doc.Count -eq 0) { '无' } else { ($aj.doc.known_not_in_doc -join '、') }), $(if ($aj.doc.doc_not_in_known.Count -eq 0) { '无' } else { ($aj.doc.doc_not_in_known -join '、') }))
        W ''
        W '| 计数声明 | 18 写法 | 源码/表格实际 | 结果 |'
        W '|---|---:|---:|---|'
        foreach ($c in $aj.claims) { W ("| {0} | {1} | {2} | {3} |" -f $c.what, $c.claimed, $c.actual, $(if ($c.ok) { 'OK' } else { 'DRIFT' })) }
        W ''
        W '> 差异分析、候选修复、已应用改动与请求见 `docs/l9.5/gl-07-contract-review-2026-12-22.md`（§0.0=R-01 已应用；旧分析保留为历史）。'
    } else { W '（属性脚本未产生 JSON，见命令输出）' }
    W ''
    W '## 5. 关键字（KEYWORDS ↔ 18 §6 ↔ contract.rs）'
    W ''
    if ($null -ne $areas['keywords']) {
        $kj = $areas['keywords']
        W ('- `token.rs` KEYWORDS **{0}** 个；`contract.rs` 期望 **{1}** 个；18 §6 KP-01..27 **{2}** 个；顺序一致：{3}；规划 KP-28/KP-29 = {4}。' -f $kj.source.count, $kj.contract_test.count, $kj.doc.kp01_to_27.Count, $(if ($kj.doc.matches_source_order -and $kj.contract_test.matches_source) { '是' } else { '否' }), ($kj.doc.planned -join '、'))
        W ("- 结果：**{0}**（fail={1}, info={2}）。" -f $(if ($kj.ok) { 'PASS' } else { 'DRIFT' }), $kj.fail_count, $kj.info_count)
    } else { W '（关键字脚本未产生 JSON，见命令输出）' }
    W ''
    W '## 6. CLI（`lanc --help` / `main.rs` ↔ 18 §8）'
    W ''
    if ($null -ne $areas['cli']) {
        $cj = $areas['cli']
        W ('- `lanc`：`{0}`（mtime {1}；binary_stale={2}）；`--help` exit={3}，`test --help` exit={4}。' -f $cj.lanc.path, $cj.lanc.mtime, $cj.lanc.binary_stale, $cj.lanc.help_exit, $cj.lanc.test_help_exit)
        W ("- 源码派发子命令 **{0}** 个：{1}。" -f $cj.source.dispatched_subcommands.Count, ($cj.source.dispatched_subcommands -join '、'))
        W ("- 18 §8.1 表 **{0}** 个；18 声称「子命令共 {1} 个」。" -f $cj.doc.commands_8_1.Count, $cj.doc.count_claim)
        W ("- 18 缺：{0}；18 多：{1}。" -f $(if ($cj.diff.subcommands_missing_in_doc.Count -eq 0) { '无' } else { ($cj.diff.subcommands_missing_in_doc -join '、') }), $(if ($cj.diff.doc_subcommands_not_shipped.Count -eq 0) { '无' } else { ($cj.diff.doc_subcommands_not_shipped -join '、') }))
        W ('- `--help` 长选项 **{0}** 个 vs 18 长选项 **{1}** 个；help 有而 18 无：{2}；18 有而 help 无：{3}。' -f $cj.help.long_flags_union.Count, $cj.doc.long_flags.Count, $(if ($cj.diff.flags_help_only.Count -eq 0) { '无' } else { '`' + ($cj.diff.flags_help_only -join '`、`') + '`' }), $(if ($cj.diff.flags_doc_only.Count -eq 0) { '无' } else { '`' + ($cj.diff.flags_doc_only -join '`、`') + '`' }))
    } else { W '（CLI 脚本未产生 JSON，见命令输出）' }
    W ''
    W '## 7. 复现'
    W ''
    W '```powershell'
    W ('powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -OutDir docs\l9.5 -Label ' + $Label)
    W 'powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -CheckOnly'
    W '```'
    W ''
    W '> 限制（如实）：① 属性/关键字/CLI 差异是**只读对照**，脚本不写 `设计文档/18`；② CLI 需要已构建的 `lanc`（当前 `target/debug/lanc.exe`，B4 WIP 树），版本漂移时 `binary_stale` 告警；③ 短选项（`-o`/`-g`/`-O*`）与子命令级选项未逐项纳入；④ 诊断码「18 多出」28 项已在 18 §4.5 分诊（脚本仍按 info 列出；不改 `codes::ALL`）；⑤ 未接入 CI（`check.ps1`/workflow 未改，属请求 R-06）。'
    $mdPath = Join-Path $dir ($Label + '.md')
    [IO.File]::WriteAllText($mdPath, $sb.ToString(), (New-Object Text.UTF8Encoding($false)))
    [IO.File]::WriteAllText($jsonPath, ($combined | ConvertTo-Json -Depth 12), (New-Object Text.UTF8Encoding($false)))
    Write-Host "WROTE $mdPath"
    Write-Host "WROTE $jsonPath"
}

if ($CheckOnly -and -not $overallOk) { exit 1 }
exit 0
