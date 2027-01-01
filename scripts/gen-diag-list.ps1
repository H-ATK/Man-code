param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [switch]$CheckOnly
)

$diagPath = Join-Path $Root "crates\l-frontend\src\diag.rs"
$docPath = Join-Path $Root "..\Man语言开发\设计文档\18-附录：诊断码、属性、关键字、CLI总表.md"
if (-not (Test-Path $diagPath)) { Write-Error "missing $diagPath"; exit 2 }
if (-not (Test-Path $docPath)) { Write-Error "missing $docPath"; exit 2 }

$src = [IO.File]::ReadAllText($diagPath, [Text.Encoding]::UTF8)
$pairs = [regex]::Matches($src, 'pub const ([A-Z0-9_]+): &str = "([^"]+)";')
$rows = @()
foreach ($m in $pairs) {
    $rows += [pscustomobject]@{ Code = $m.Groups[2].Value; Const = $m.Groups[1].Value }
}
$codes = $rows | ForEach-Object { $_.Code }

$doc = [IO.File]::ReadAllText($docPath, [Text.Encoding]::UTF8)
$docCodes = [regex]::Matches($doc, '(?:E|W)-[A-Z0-9-]+') | ForEach-Object { $_.Value } | Sort-Object -Unique
$missing = $codes | Where-Object { $docCodes -notcontains $_ }
$extra = $docCodes | Where-Object { $codes -notcontains $_ }

if ($missing.Count -gt 0) {
    Write-Host "MISSING diagnostic codes in 18 ($($missing.Count)):"
    $missing | ForEach-Object { Write-Host "  $_" }
} else {
    Write-Host "OK: all $($codes.Count) codes present in 18"
}
if ($extra.Count -gt 0) {
    Write-Host "EXTRA codes in 18 not in codes::ALL ($($extra.Count)):"
    $extra | ForEach-Object { Write-Host "  $_" }
}

if ($CheckOnly) {
    if ($missing.Count -gt 0) { exit 1 }
    exit 0
}

$sb = [Text.StringBuilder]::new()
[void]$sb.AppendLine("### 3.0 全量生成清单（$($codes.Count)，源码 ``codes::ALL``）")
[void]$sb.AppendLine()
[void]$sb.AppendLine("> 由 ``scripts/gen-diag-list.ps1`` 从 ``crates/l-frontend/src/diag.rs`` 生成；不要手改本表。")
[void]$sb.AppendLine('> 旧表 58 条保留详细触发说明；本表只保证 **码/常量/数量** 与源码一致，新增 39 条（E-*，相对 58 条旧表）+ 3 个 `W-*` 的消息/触发待补。')
[void]$sb.AppendLine()
[void]$sb.AppendLine("| # | 码 | 常量 |")
[void]$sb.AppendLine("|---:|---|---|")
$i = 0
foreach ($r in ($rows | Sort-Object Code)) {
    $i++
    [void]$sb.AppendLine("| $i | ``$($r.Code)`` | ``$($r.Const)`` |")
}
[void]$sb.AppendLine()
$section = $sb.ToString()

$start = "### 3.0 全量生成清单"
$endCandidates = @("### 3.1 词法（7）", "## 4. 未注册 / 未发出的码（缺口登记）", "## 4. ")
$end = $endCandidates | Where-Object { $doc.Contains($_) } | Select-Object -First 1
if (-not $end) { Write-Error "cannot find section end"; exit 2 }
$startIdx = $doc.IndexOf($start)
if ($startIdx -ge 0) {
    $endIdx = $doc.IndexOf($end, $startIdx)
    if ($endIdx -lt 0) { Write-Error "cannot find section end"; exit 2 }
    $doc = $doc.Substring(0, $startIdx) + $section + $doc.Substring($endIdx)
} else {
    $idx = $doc.IndexOf($end)
    if ($idx -lt 0) { Write-Error "cannot find insertion point"; exit 2 }
    $doc = $doc.Substring(0, $idx) + $section + $doc.Substring($idx)
}
[IO.File]::WriteAllText($docPath, $doc, (New-Object Text.UTF8Encoding($false)))
Write-Host "WROTE $docPath"
