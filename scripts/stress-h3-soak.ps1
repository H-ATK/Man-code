# GAP-25 H3 连续/夜间 soak：重复跑 stress-h3.ps1（scale 1.0/2.0），汇总每轮各压测例耗时/峰值工作集，
# 检查漂移与失败；写 JSON 报告。真正过夜：-Hours 8（每轮约 5-6s；到时限后结束）。
#
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Iterations 5 -Scale 1.0
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Hours 8 -Scale 1.0 -OutJson docs\l9.5\h3-soak-night.json
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Iterations 3 -Scale 2.0 -OutJson docs\l9.5\h3-soak-report-scale2.json
# 退出码：0 = 全部轮通过；1 = 有轮失败（仍写报告）。报告默认 docs\l9.5\h3-soak-report.json。
param(
    [int]$Iterations = 5,
    [double]$Scale = 1.0,
    [double]$Hours = 0,
    [int]$MaxIterations = 0,
    [string]$OutJson = '',
    [string]$Label = '',
    [switch]$FailFast
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($OutJson)) { $OutJson = Join-Path $root 'docs\l9.5\h3-soak-report.json' }
elseif (-not [System.IO.Path]::IsPathRooted($OutJson)) { $OutJson = Join-Path $root $OutJson }
$stress = Join-Path $PSScriptRoot 'stress-h3.ps1'
if (-not (Test-Path $stress)) { throw "missing stress-h3.ps1: $stress" }
$started = Get-Date
$deadline = if ($Hours -gt 0) { $started.AddHours($Hours) } else { $started }
$iter = 0
$failed = 0
$details = New-Object System.Collections.ArrayList
$metricNames = @()
$metricTimes = @{}
$metricRss = @{}
$tmpLog = Join-Path $env:TEMP ("man-h3-soak-{0}.log" -f $PID)
$timeoutSec = [Math]::Max(120, [int](90 * [Math]::Max(1.0, $Scale) * 2))
while ($true) {
    if ($Hours -gt 0) {
        if ((Get-Date) -ge $deadline) { break }
    } elseif ($iter -ge $Iterations) { break }
    if ($MaxIterations -gt 0 -and $iter -ge $MaxIterations) { break }
    $iter++
    $t0 = Get-Date
    $code = 1
    $outHead = ''
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $out = & powershell -NoProfile -ExecutionPolicy Bypass -File $stress -Scale $Scale 2>&1 | Out-String
        $code = $LASTEXITCODE
        $outHead = $out
        Set-Content -Path $tmpLog -Value $out -Encoding UTF8
    } catch {
        $outHead = [string]$_
        try { $code = $LASTEXITCODE } catch { $code = 1 }
    } finally {
        $ErrorActionPreference = $prevEap
    }
    $t1 = Get-Date
    $ok = ($code -eq 0) -and ($outHead -match 'H3 STRESS PASSED')
    if (-not $ok) { $failed++ }
    $metrics = @{}
    $mm = [regex]::Matches($outHead, 'H3 (.+?): exit=Some\((\d+)\) elapsed=([\d.]+)s peak_ws=([\d.]+)MB src=(\d+)B')
    foreach ($m in $mm) {
        $name = $m.Groups[1].Value.Trim()
        $el = [double]$m.Groups[3].Value
        $rss = [double]$m.Groups[4].Value
        $metrics[$name] = @{ exit = [int]$m.Groups[2].Value; elapsed_s = $el; peak_ws_mb = $rss; src_bytes = [int]$m.Groups[5].Value }
        if (-not $metricTimes.ContainsKey($name)) { $metricTimes[$name] = New-Object System.Collections.ArrayList; $metricRss[$name] = New-Object System.Collections.ArrayList }
        [void]$metricTimes[$name].Add($el)
        [void]$metricRss[$name].Add($rss)
        if ($metricNames -notcontains $name) { $metricNames += $name }
    }
    $elapsed = [Math]::Round(($t1 - $t0).TotalSeconds, 2)
    [void]$details.Add([ordered]@{
        iter = $iter
        ok = $ok
        exit = $code
        elapsed_s = $elapsed
        metrics = $metrics
    })
    Write-Host ("soak iter {0}: ok={1} exit={2} wall={3}s metrics={4}" -f $iter, $ok, $code, $elapsed, $metrics.Count)
    if (-not $ok) {
        $tail = ($outHead -split "`n" | Select-Object -Last 6) -join ' | '
        Write-Host ("  FAIL iter {0}: {1}" -f $iter, $tail)
        if ($FailFast) { break }
    }
    if ($Hours -le 0 -and $MaxIterations -le 0 -and $iter -ge $Iterations) { break }
}
$ended = Get-Date
function Get-Stat([System.Collections.ArrayList]$arr) {
    if ($null -eq $arr -or $arr.Count -eq 0) { return $null }
    $sorted = @($arr | Sort-Object)
    $n = $sorted.Count
    $med = if ($n % 2 -eq 1) { [double]$sorted[[int](($n - 1) / 2)] } else { ([double]$sorted[$n / 2 - 1] + [double]$sorted[$n / 2]) / 2.0 }
    $min = [double]$sorted[0]; $max = [double]$sorted[$n - 1]
    [ordered]@{ min = [Math]::Round($min, 3); median = [Math]::Round($med, 3); max = [Math]::Round($max, 3); drift_last_minus_first = [Math]::Round(([double]$sorted[$n - 1] - [double]$sorted[0]), 3); values = @($arr | ForEach-Object { [Math]::Round([double]$_, 3) }) }
}
$agg = [ordered]@{}
foreach ($name in $metricNames) {
    $ts = Get-Stat $metricTimes[$name]
    $rs = Get-Stat $metricRss[$name]
    $agg[$name] = [ordered]@{ elapsed_s = $ts; peak_ws_mb = $rs }
}
$report = [ordered]@{
    schema = 'man-h3-soak/1'
    label = $Label
    generated_at = (Get-Date).ToString('o')
    host = $env:COMPUTERNAME
    os = [System.Environment]::OSVersion.VersionString
    scale = $Scale
    iterations_requested = $Iterations
    hours_requested = $Hours
    max_iterations = $MaxIterations
    iterations_run = $iter
    passed = ($iter - $failed)
    failed = $failed
    started_at = $started.ToString('o')
    ended_at = $ended.ToString('o')
    total_elapsed_s = [Math]::Round(($ended - $started).TotalSeconds, 2)
    environment = [ordered]@{
        rustc = (& rustc --version 2>$null | Out-String).Trim()
        cargo = (& cargo --version 2>$null | Out-String).Trim()
        llvm = (& clang --version 2>$null | Select-Object -First 1 | Out-String).Trim()
    }
    metrics = $agg
    iterations = @($details)
}
$dir = Split-Path -Parent $OutJson
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
$json = $report | ConvertTo-Json -Depth 8
[System.IO.File]::WriteAllText($OutJson, $json + "`n", (New-Object System.Text.UTF8Encoding($false)))
if (Test-Path $tmpLog) { Remove-Item -Force $tmpLog -ErrorAction SilentlyContinue }
Write-Host ("H3 SOAK: iterations={0} passed={1} failed={2} total={3}s report={4}" -f $iter, ($iter - $failed), $failed, [Math]::Round(($ended - $started).TotalSeconds, 1), $OutJson)
if ($failed -gt 0 -or $iter -eq 0) { Write-Host 'H3 SOAK FAILED'; exit 1 }
Write-Host 'H3 SOAK PASSED'
