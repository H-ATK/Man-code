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
    # 1 次预热（避开首次加载/Defender 扫描），再测 n 次取最小 ms；同时保留全部原始样本（R21 评审：可复核）。
    # B2-R7（GAP-25 第九刀）：**同时采峰值工作集（RSS）**——Start-Process 起子进程、轮询 + 退出后读 PeakWorkingSet64
    # （短运行也能抓到；Windows 进程对象在退出后仍可读 PeakWorkingSet64）；取 n 次的最大值作为该 exe 的峰值 RSS。
    $warm = (& $exe 2>&1 | Out-String).Trim()
    if ($warm -ne $expected) { throw "预热输出不符：期望 [$expected] 得到 [$warm]" }
    $times = @()
    $rssKb = @()
    $outFile = Join-Path $outDir ("rss-" + [System.IO.Path]::GetFileName($exe) + ".out")
    $errFile = Join-Path $outDir ("rss-" + [System.IO.Path]::GetFileName($exe) + ".err")
    for ($i = 0; $i -lt $n; $i++) {
        Remove-Item $outFile, $errFile -ErrorAction SilentlyContinue
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $p = Start-Process -FilePath $exe -PassThru -NoNewWindow -RedirectStandardOutput $outFile -RedirectStandardError $errFile
        $peak = 0
        while (-not $p.HasExited) {
            try {
                $w = $p.PeakWorkingSet64
                if ($w -gt $peak) { $peak = $w }
            } catch { }
            Start-Sleep -Milliseconds 1
        }
        $p.WaitForExit()
        try {
            $w = $p.PeakWorkingSet64
            if ($w -gt $peak) { $peak = $w }
        } catch { }
        $sw.Stop()
        $out = ''
        if (Test-Path $outFile) { $out = ((Get-Content $outFile -Raw -ErrorAction SilentlyContinue) + '').Trim() }
        if ($out -ne $expected) { throw "运行输出不符：期望 [$expected] 得到 [$out]" }
        $times += [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
        $rssKb += [math]::Round($peak / 1024.0, 1)
    }
    return [pscustomobject]@{
        Min        = ($times | Measure-Object -Minimum).Minimum
        Samples    = $times
        RssMaxKb   = ($rssKb | Measure-Object -Maximum).Maximum
        RssSamples = $rssKb
    }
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
    $manSamples = @()
    $manRssKb = $null
    $manRssSamples = @()
    try {
        $m = Measure-Exe $mexe $Reps $expected
        $manMs = $m.Min
        $manSamples = @($m.Samples)
        $manRssKb = $m.RssMaxKb
        $manRssSamples = @($m.RssSamples)
    }
    catch { Write-Host "  $name : $($_.Exception.Message)" -ForegroundColor Red; $allOk = $false; continue }
    $cMs = -1.0
    $cSamples = @()
    $cRssKb = $null
    $cRssSamples = @()
    if ($clang) {
        & $clang -O2 -o $cexe $cSrc *> $null
        if (-not (Test-Path $cexe)) { Write-Host "  $name : C 编译失败" -ForegroundColor Red; $allOk = $false; continue }
        try {
            $m2 = Measure-Exe $cexe $Reps $expected
            $cMs = $m2.Min
            $cSamples = @($m2.Samples)
            $cRssKb = $m2.RssMaxKb
            $cRssSamples = @($m2.RssSamples)
        }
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
        man_samples_ms = $manSamples
        c_samples_ms  = $cSamples
        man_rss_kb    = $manRssKb
        c_rss_kb      = if ($cRssKb -ne $null) { $cRssKb } else { $null }
        man_rss_samples_kb = $manRssSamples
        c_rss_samples_kb = $cRssSamples
        checksum      = $expected
        checksum_match = $true
        reps          = $Reps
    }
    if ($cMs -gt 0) {
        Write-Host ("  {0,-12} {1,-8} man={2,8:N2}ms  c={3,8:N2}ms  c/man={4,5:N2}  manRSS={5,7:N0}KB cRSS={6,7:N0}KB  {7}" -f $name, $w.kind, $manMs, $cMs, $speed, $manRssKb, $cRssKb, $expected)
    } else {
        Write-Host ("  {0,-12} {1,-8} man={2,8:N2}ms  manRSS={3,7:N0}KB  (no C)  {4}" -f $name, $w.kind, $manMs, $manRssKb, $expected)
    }
}

if ($rows.Count -eq 0) { throw '没有可用的真实负载结果' }
$speeds = @($rows | Where-Object { $_.speed_c_over_man -ne $null } | ForEach-Object { $_.speed_c_over_man } | Sort-Object)
# R21（独立评审 P2）：**真中位**（偶数个时取中间两值平均）；旧代码取 floor(n/2) 是上中位，6 项时偏大（0.88 vs 真中位 0.79）。
if ($speeds.Count -eq 0) {
    $median = $null
} elseif ($speeds.Count % 2 -eq 1) {
    $median = [math]::Round($speeds[[int][math]::Floor($speeds.Count / 2)], 3)
} else {
    $hi = [int]($speeds.Count / 2)
    $median = [math]::Round(($speeds[$hi - 1] + $speeds[$hi]) / 2.0, 3)
}
$lancVer = ''
try { $lancVer = ((& $lanc --version 2>&1 | Out-String).Trim() -split "`r?`n")[0] } catch { }
$clangVer = ''
if ($clang) { try { $clangVer = ((& $clang --version 2>&1 | Out-String).Trim() -split "`r?`n")[0] } catch { } }
$gitHead = ''
try { $gitHead = (& git -C $root rev-parse HEAD 2>&1 | Out-String).Trim() } catch { }
Write-Host ''
Write-Host ("真实负载 {0} 项；C/Man 速度比**真中位** = {1}（>1 表示 Man 更快；目标=同量级，不承诺全面超越）" -f $rows.Count, $(if ($median -ne $null) { '{0:N2}' -f $median } else { 'n/a' }))
if ($Json) {
    $jp = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
    $doc = [ordered]@{
        schema    = 'man-real-bench-report/v1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK')
        host      = "$env:COMPUTERNAME / $([System.Runtime.InteropServices.RuntimeInformation]::OSDescription)"
        lanc      = $lanc
        lanc_version = $lancVer
        clang     = $clang
        clang_version = $clangVer
        git_head  = $gitHead
        reps      = $Reps
        workloads = $rows
        median_c_over_man = $median
        median_definition = 'true median of per-workload speed_c_over_man (C/Man); even n = average of the two middle values (R21 修正：旧为 upper median)'
        rss_definition = 'peak working set (KB) per run via Start-Process + PeakWorkingSet64 (Windows); per-workload = max over Reps runs; samples kept; includes runtime heap/stack mapped pages; Man/C measured identically'
        all_checksum_match = $allOk
        note      = 'GAP-13 真实负载基准（非微基准）：Man 与 C 为语义等价实现（同逻辑/同数据/同确定性 CHECKSUM；内存策略：C 多预分配缓冲/数组，Man 用 Vec/String 增长，哈希表内部实现不同，alloc_churn 按 Man 倍增策略 realloc）。计时=1 次预热 + Reps 次取最小；保留全部原始样本 man_samples_ms/c_samples_ms；目标=与 C 同量级，不承诺全面超越；单机、未做统计显著性/多机多核；冷启动与后台负载会带来噪声；Man -O2 默认整数溢出检查开启、C 未开（对 Man 偏保守）。B2-R7：新增峰值 RSS（man_rss_kb/c_rss_kb，Start-Process+PeakWorkingSet64；短运行轮询捕获），每项取 Reps 次最大值并保留样本；仍为单机单核、无多机/多核扩展性证据。'
    }
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $jp) | Out-Null
    $doc | ConvertTo-Json -Depth 6 | Set-Content -Path $jp -Encoding UTF8
    Write-Host "  报告已写：$jp"
}
if (-not $allOk) { exit 1 }
