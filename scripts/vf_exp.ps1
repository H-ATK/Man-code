# VF 实验：同一份 IR 编三个版本，看强制 vector width 对全部基准的影响
#
#   基线：clang -O2 <ir>
#   实验：clang -O2 -mllvm -force-vector-width=<N> <ir>
#   参照：clang -O2 bench\<name>.c
#
# 目的：`call_heavy` 单独强制 VF=4 能从 0.59 追到 0.81，
# 但**全局强制**会不会把别的基准搞坏——只有全量测才知道。
#
# 输出 speed = C 用时 / 版本用时（1.00 = 与 C 一样快）。
param(
    [int[]]$Widths = @(4),
    [int]$Runs = 7,
    [string]$Only = ""
)

$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"
$lanc = Join-Path $root 'target\debug\lanc.exe'
if (-not (Test-Path $lanc)) { throw "找不到 lanc" }
$outDir = Join-Path $root 'target\vfexp'
New-Item -ItemType Directory -Path $outDir -Force | Out-Null

function Time-Exe([string]$exe, [int]$times) {
    $best = [double]::MaxValue
    $code = 0
    for ($i = 0; $i -lt $times; $i++) {
        $sw = [Diagnostics.Stopwatch]::StartNew()
        & $exe 2>&1 | Out-Null
        $sw.Stop()
        $code = $LASTEXITCODE
        if ($sw.Elapsed.TotalMilliseconds -lt $best) { $best = $sw.Elapsed.TotalMilliseconds }
    }
    return [pscustomobject]@{ Ms = $best; Code = $code }
}

$names = Get-ChildItem (Join-Path $root 'bench') -Filter '*.man' | ForEach-Object { $_.BaseName } | Sort-Object
if ($Only) { $names = $names | Where-Object { $_ -eq $Only } }

$rows = @()
foreach ($b in $names) {
    $manSrc = Join-Path $root "bench\$b.man"
    $cSrc = Join-Path $root "bench\$b.c"
    if (-not (Test-Path $cSrc)) { continue }
    $irFile = Join-Path $outDir "$b.ll"
    $ir = ((& $lanc -O2 --emit-ir $manSrc 2>&1) -join "`n")
    if ($LASTEXITCODE -ne 0 -or -not $ir) { Write-Host "  $b : 生成 IR 失败" -ForegroundColor Red; continue }
    [IO.File]::WriteAllText($irFile, $ir, (New-Object Text.UTF8Encoding($false)))

    $baseExe = Join-Path $outDir "$b.base.exe"
    $cExe = Join-Path $outDir "$b.c.exe"
    Remove-Item $baseExe, $cExe -ErrorAction SilentlyContinue
    & clang -O2 $irFile -o $baseExe 2>&1 | Out-Null
    & clang -O2 $cSrc -o $cExe 2>&1 | Out-Null
    if (-not (Test-Path $baseExe) -or -not (Test-Path $cExe)) { Write-Host "  $b : 编译失败" -ForegroundColor Red; continue }

    $variants = @{ 'base' = $baseExe }
    foreach ($w in $Widths) {
        $exe = Join-Path $outDir "$b.vf$w.exe"
        Remove-Item $exe -ErrorAction SilentlyContinue
        & clang -O2 -mllvm "-force-vector-width=$w" $irFile -o $exe 2>&1 | Out-Null
        if (Test-Path $exe) { $variants["vf$w"] = $exe }
    }

    # 交错计时：每轮把 base / 各变体 / C 都跑一遍，抵消漂移
    $best = @{}
    $codes = @{}
    foreach ($k in $variants.Keys) { $best[$k] = [double]::MaxValue; $codes[$k] = 0 }
    $bestC = [double]::MaxValue
    $codeC = 0
    for ($i = 0; $i -lt $Runs; $i++) {
        foreach ($k in $variants.Keys) {
            $t = Time-Exe $variants[$k] 1
            if ($t.Ms -lt $best[$k]) { $best[$k] = $t.Ms }
            $codes[$k] = $t.Code
        }
        $t = Time-Exe $cExe 1
        if ($t.Ms -lt $bestC) { $bestC = $t.Ms }
        $codeC = $t.Code
    }

    $row = [pscustomobject]@{
        bench     = $b
        c_ms      = [math]::Round($bestC, 1)
        base_ms   = [math]::Round($best['base'], 1)
        base      = [math]::Round($bestC / $best['base'], 3)
        exit_ok   = ($codes['base'] -eq $codeC)
    }
    foreach ($w in $Widths) {
        $k = "vf$w"
        if ($variants.ContainsKey($k)) {
            $row | Add-Member -NotePropertyName "${k}_ms" -NotePropertyValue ([math]::Round($best[$k], 1))
            $row | Add-Member -NotePropertyName $k -NotePropertyValue ([math]::Round($bestC / $best[$k], 3))
            if ($codes[$k] -ne $codeC) { $row.exit_ok = $false }
        }
    }
    $rows += $row
    Write-Host ("  {0,-12} base={1:N2}" -f $b, $row.base) -NoNewline
    foreach ($w in $Widths) { if ($variants.ContainsKey("vf$w")) { Write-Host ("  vf$w={0:N2}" -f $row."vf$w") -NoNewline } }
    Write-Host ""
}

if ($rows.Count -eq 0) { throw "没有结果" }
Write-Host ""
$rows | Format-Table -AutoSize | Out-String | Write-Host

$medBase = ($rows | ForEach-Object { $_.base } | Sort-Object)[[int][math]::Floor($rows.Count / 2)]
Write-Host ("中位 base = {0:N2}   达标项(>=1.00) {1}   低于0.95 {2}   退出码不一致 {3}" -f $medBase,
    @($rows | Where-Object { $_.base -ge 1.00 }).Count,
    @($rows | Where-Object { $_.base -lt 0.95 }).Count,
    @($rows | Where-Object { -not $_.exit_ok }).Count)
foreach ($w in $Widths) {
    $k = "vf$w"
    if (-not ($rows[0].PSObject.Properties.Name -contains $k)) { continue }
    $vals = $rows | ForEach-Object { $_.$k }
    $med = ($vals | Sort-Object)[[int][math]::Floor($vals.Count / 2)]
    $better = @($rows | Where-Object { $_.$k -gt $_.base + 0.02 }).Count
    $worse = @($rows | Where-Object { $_.$k -lt $_.base - 0.02 }).Count
    Write-Host ("强制 vf{0}: 中位 {1:N2}   比 base 好(>2%) {2} 项   比 base 差(>2%) {3} 项   达标项 {4}   低于0.95 {5}" -f `
        $w, $med, $better, $worse, @($rows | Where-Object { $_.$k -ge 1.00 }).Count, @($rows | Where-Object { $_.$k -lt 0.95 }).Count)
}
