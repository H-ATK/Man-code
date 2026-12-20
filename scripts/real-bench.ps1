# 真实负载基准（GAP-13 / 主线新一批 R20）：bench\real\*.man vs 同算法 C 基线（clang -O2）
#
#   scripts\real-bench.ps1                          # 跑全部 6 个真实负载（1 次预热 + 5 次计时，取最小）
#   scripts\real-bench.ps1 -Only sort_heap          # 只跑一个
#   scripts\real-bench.ps1 -Reps 7                  # 计时次数
#   scripts\real-bench.ps1 -Json docs\l9.5\real-bench-report.json
#   scripts\real-bench.ps1 -SkipC                   # 只跑 Man（无 clang 环境）
#
# 规则（D73–D75 / GAP-13）：证据必须是**真实负载**（排序/HashMap/解析/文本构建/矩阵乘/分配 churn），
# 不许微基准充数。Man 与 C 用同算法、同数据、同确定性校验和（CHECKSUM=...），逐位一致才算数。
# 性能目标 = **与 C 同量级**（不承诺全面超越）；计时只作证据，不设门限（避免噪声假警报）。
# 正确性校验：输出必须等于 bench\real\workloads.json 的 expected_checksum；C 若可用也须一致。
param(
    [string]$Only = '',
    [int]$Reps = 5,
    [string]$Json = '',
    [switch]$SkipC
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$catalogPath = Join-Path $root 'bench\real\workloads.json'
if (-not (Test-Path $catalogPath)) { throw "缺 bench\real\workloads.json" }
$catalog = Get-Content $catalogPath -Raw -Encoding UTF8 | ConvertFrom-Json
$workloads = @($catalog.workloads)
if ($Only) { $workloads = @($workloads | Where-Object { $_.name -eq $Only }) }
if ($workloads.Count -eq 0) { throw "没有匹配的真实负载（-Only $Only）" }

$lanc = @(
    $env:MAN_LANC,
    (Join-Path $root 'target\release\lanc.exe'),
    (Join-Path $root 'target\debug\lanc.exe')
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $lanc) { throw "找不到 lanc（先 cargo build -p lanc 或设 MAN_LANC）" }

$clang = $null
if (-not $SkipC) {
    $cands = @()
    if ($env:MAN_LLVM) { $cands += (Join-Path $env:MAN_LLVM 'bin\clang.exe') }
    $cands += 'C:\Users\20823\llvm\bin\clang.exe'
    $cmd = Get-Command clang -ErrorAction SilentlyContinue
    if ($cmd) { $cands += $cmd.Source }
    $clang = $cands | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
    if (-not $clang) { Write-Host '  [warn] 未找到 clang：只跑 Man（无 C 对照）' -ForegroundColor Yellow }
}

$outDir = Join-Path $root 'target\real-bench'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

function Measure-Exe([string]$exe, [int]$n, [string]$expected) {
    # 1 次预热（避开首次加载/Defender 扫描），再测 n 次取最小 ms。
    $warm = (& $exe 2>&1 | Out-String).Trim()
    if ($warm -ne $expected) { throw "预热输出不符：期望 [$expected] 得到 [$warm]" }
    $times = @()
    for ($i = 0; $i -lt $n; $i++) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $out = (& $exe 2>&1 | Out-String).Trim()
        $sw.Stop()
        if ($out -ne $expected) { throw "运行输出不符：期望 [$expected] 得到 [$out]" }
        $times += [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
    }
    return ($times | Measure-Object -Minimum).Minimum
}

$rows = @()
$allOk = $true
foreach ($w in $workloads) {
    $name = $w.name
    $manSrc = Join-Path $root ($w.man -replace '/', '\')
    $cSrc = Join-Path $root ($w.c -replace '/', '\')
    $expected = $w.expected_checksum
    $mexe = Join-Path $outDir "$name.man.exe"
    $cexe = Join-Path $outDir "$name.c.exe"
    Remove-Item $mexe, $cexe -ErrorAction SilentlyContinue
    & $lanc -O2 -o $mexe $manSrc *> $null
    if (-not (Test-Path $mexe)) { Write-Host "  $name : Man 编译失败" -ForegroundColor Red; $allOk = $false; continue }
    $manMs = -1.0
    try { $manMs = Measure-Exe $mexe $Reps $expected }
    catch { Write-Host "  $name : $($_.Exception.Message)" -ForegroundColor Red; $allOk = $false; continue }
    $cMs = -1.0
    if ($clang) {
        & $clang -O2 -o $cexe $cSrc *> $null
        if (-not (Test-Path $cexe)) { Write-Host "  $name : C 编译失败" -ForegroundColor Red; $allOk = $false; continue }
        try { $cMs = Measure-Exe $cexe $Reps $expected }
        catch { Write-Host "  $name : C $($_.Exception.Message)" -ForegroundColor Red; $allOk = $false; continue }
    }
    $speed = if ($cMs -gt 0) { [math]::Round($cMs / $manMs, 3) } else { $null }
    $rows += [pscustomobject]@{
        name          = $name
        kind          = $w.kind
        scale         = $w.scale
        man_ms        = [math]::Round($manMs, 2)
        c_ms          = if ($cMs -gt 0) { [math]::Round($cMs, 2) } else { $null }
        speed_c_over_man = $speed
        checksum      = $expected
        checksum_match = $true
        reps          = $Reps
    }
    if ($cMs -gt 0) {
        Write-Host ("  {0,-12} {1,-8} man={2,8:N2}ms  c={3,8:N2}ms  c/man={4,5:N2}  {5}" -f $name, $w.kind, $manMs, $cMs, $speed, $expected)
    } else {
        Write-Host ("  {0,-12} {1,-8} man={2,8:N2}ms  (no C)  {3}" -f $name, $w.kind, $manMs, $expected)
    }
}

if ($rows.Count -eq 0) { throw '没有可用的真实负载结果' }
$speeds = @($rows | Where-Object { $_.speed_c_over_man -ne $null } | ForEach-Object { $_.speed_c_over_man } | Sort-Object)
$median = if ($speeds.Count -gt 0) { $speeds[[int][math]::Floor($speeds.Count / 2)] } else { $null }
Write-Host ''
Write-Host ("真实负载 {0} 项；C/Man 速度比中位 = {1}（>1 表示 Man 更快；目标=同量级，不承诺全面超越）" -f $rows.Count, $(if ($median -ne $null) { '{0:N2}' -f $median } else { 'n/a' }))
if ($Json) {
    $jp = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
    $doc = [ordered]@{
        schema    = 'man-real-bench-report/v1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        host      = "$env:COMPUTERNAME / $([System.Runtime.InteropServices.RuntimeInformation]::OSDescription)"
        lanc      = $lanc
        clang     = $clang
        reps      = $Reps
        workloads = $rows
        median_c_over_man = $median
        all_checksum_match = $allOk
        note      = 'GAP-13 真实负载基准（非微基准）：Man 与 C 同算法/同数据/同确定性 CHECKSUM；计时=1 次预热 + Reps 次取最小；目标=与 C 同量级，不承诺全面超越；未做统计显著性/多机多核；冷启动与后台负载会带来噪声。'
    }
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $jp) | Out-Null
    $doc | ConvertTo-Json -Depth 6 | Set-Content -Path $jp -Encoding UTF8
    Write-Host "  报告已写：$jp"
}
if (-not $allOk) { exit 1 }
