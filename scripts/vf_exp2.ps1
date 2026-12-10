# VF 实验（受控版）：只给**结构简单**的循环注入 vectorize.width
#
# 上一轮结论：全局 -force-vector-width=4 是错的——
#   call_heavy 0.58→0.81（受益）、matvec 0.86→1.01、sieve 0.92→1.04
#   但 nested_if 1.28→0.39（崩）、branches 1.05→0.69
# 规律：受益的是**单块/两块**循环（纯计算），崩的是多块分支循环。
#
# 本轮：解析 IR，只给「回边跨度 <= 2 个基本块」的循环注入 width，
# 其余保持 LLVM 自己的判断。
param(
    [int]$Width = 4,
    [ValidateSet("width","interleave")][string]$Mode = "width",
    [int]$Runs = 7,
    [string]$Only = ""
)

$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"
$lanc = Join-Path $root 'target\debug\lanc.exe'
$outDir = Join-Path $root 'target\vfexp2'
New-Item -ItemType Directory -Path $outDir -Force | Out-Null

# 给「简单循环」的回边加 !llvm.loop !N 元数据；返回 (新 IR, 注入个数)
function Inject-Width([string]$ir, [int]$width) {
    $lines = $ir -split "`n"
    $metaDefs = @()
    $counter = 0
    $labelIndex = @{}
    $out = New-Object System.Collections.Generic.List[string]
    $fnStart = $false
    foreach ($line in $lines) {
        if ($line -match '^define ') { $labelIndex = @{}; $fnStart = $true }
        if ($line -match '^(\w[\w.]*):') { $labelIndex[$matches[1]] = $labelIndex.Count }
        $injected = $false
        if ($line -match '^\s+br\s' -and $line -match 'label %([\w.]+)') {
            $target = $matches[1]
            if ($labelIndex.ContainsKey($target) -and $labelIndex[$target] -lt $labelIndex.Count) {
                # 回边：跨度 = 当前索引 - 头部索引（0 表示自环）
                $span = $labelIndex.Count - $labelIndex[$target]
                if ($span -le 2) {
                    $counter++
                    # 每个循环占两个编号（自身 + width 节点），否则会和下一个循环的 id 撞号
                    $id = 900000 + $counter * 2
                    $defined = $line -replace '\s*$', ''
                    if ($defined -match '!llvm\.loop') { $defined = $defined -replace ',?\s*!llvm\.loop !\d+', '' }
                    $out.Add("$defined, !llvm.loop !$id")
                    $metaDefs += "!$id = distinct !{!$id, !$($id + 1)}"
                    if ($script:Mode -eq "width") {
                        $metaDefs += "!$($id + 1) = !{!`"llvm.loop.vectorize.width`", i32 $width}"
                    } else {
                        $metaDefs += "!$($id + 1) = !{!`"llvm.loop.interleave.count`", i32 1}"
                    }
                    $injected = $true
                }
            }
        }
        if (-not $injected) { $out.Add($line) }
    }
    $text = ($out -join "`n")
    if ($metaDefs.Count -gt 0) { $text = $text.TrimEnd() + "`n" + ($metaDefs -join "`n") + "`n" }
    return [pscustomobject]@{ Ir = $text; Count = $counter }
}

function Time-Exe([string]$exe, [int]$times) {
    $best = [double]::MaxValue; $code = 0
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
$noBom = New-Object Text.UTF8Encoding($false)

$rows = @()
foreach ($b in $names) {
    $manSrc = Join-Path $root "bench\$b.man"
    $cSrc = Join-Path $root "bench\$b.c"
    if (-not (Test-Path $cSrc)) { continue }
    $ir = ((& $lanc -O2 --emit-ir $manSrc 2>&1) -join "`n")
    if (-not $ir) { continue }
    $baseIr = Join-Path $outDir "$b.ll"
    [IO.File]::WriteAllText($baseIr, $ir, $noBom)
    $inj = Inject-Width $ir $Width
    $injIr = Join-Path $outDir "$b.inj.ll"
    [IO.File]::WriteAllText($injIr, $inj.Ir, $noBom)

    $baseExe = Join-Path $outDir "$b.base.exe"
    $injExe = Join-Path $outDir "$b.inj.exe"
    $cExe = Join-Path $outDir "$b.c.exe"
    Remove-Item $baseExe, $injExe, $cExe -ErrorAction SilentlyContinue
    & clang -O2 $baseIr -o $baseExe 2>&1 | Out-Null
    & clang -O2 $injIr -o $injExe 2>&1 | Out-Null
    & clang -O2 $cSrc -o $cExe 2>&1 | Out-Null
    if (-not (Test-Path $baseExe) -or -not (Test-Path $injExe) -or -not (Test-Path $cExe)) {
        Write-Host "  $b : 编译失败" -ForegroundColor Red; continue
    }

    $bb = [double]::MaxValue; $bi = [double]::MaxValue; $bc = [double]::MaxValue
    $cb = 0; $ci = 0; $cc = 0
    for ($i = 0; $i -lt $Runs; $i++) {
        $t = Time-Exe $baseExe 1; if ($t.Ms -lt $bb) { $bb = $t.Ms }; $cb = $t.Code
        $t = Time-Exe $injExe 1;  if ($t.Ms -lt $bi) { $bi = $t.Ms }; $ci = $t.Code
        $t = Time-Exe $cExe 1;    if ($t.Ms -lt $bc) { $bc = $t.Ms }; $cc = $t.Code
    }

    $rows += [pscustomobject]@{
        bench   = $b
        loops   = $inj.Count
        base    = [math]::Round($bc / $bb, 3)
        inj     = [math]::Round($bc / $bi, 3)
        exit_ok = ($cb -eq $cc -and $ci -eq $cc)
    }
    Write-Host ("  {0,-12} 注入 {1,2} 个循环   base={2:N2}  注入后={3:N2}" -f $b, $inj.Count, $rows[-1].base, $rows[-1].inj)
}

if ($rows.Count -eq 0) { throw "没有结果" }
Write-Host ""
$rows | Format-Table -AutoSize | Out-String | Write-Host
$medBase = ($rows | ForEach-Object { $_.base } | Sort-Object)[[int][math]::Floor($rows.Count / 2)]
$medInj = ($rows | ForEach-Object { $_.inj } | Sort-Object)[[int][math]::Floor($rows.Count / 2)]
Write-Host ("中位: base={0:N2}  注入后={1:N2}" -f $medBase, $medInj)
Write-Host ("注入后 比 base 好(>2%): {0} 项   差(>2%): {1} 项" -f `
    @($rows | Where-Object { $_.inj -gt $_.base + 0.02 }).Count, `
    @($rows | Where-Object { $_.inj -lt $_.base - 0.02 }).Count)
Write-Host ("达标项(>=1.00): base {0} -> 注入后 {1}" -f `
    @($rows | Where-Object { $_.base -ge 1.00 }).Count, `
    @($rows | Where-Object { $_.inj -ge 1.00 }).Count)
Write-Host ("低于0.95: base {0} -> 注入后 {1}" -f `
    @($rows | Where-Object { $_.base -lt 0.95 }).Count, `
    @($rows | Where-Object { $_.inj -lt 0.95 }).Count)
Write-Host ("退出码不一致: " + @($rows | Where-Object { -not $_.exit_ok }).Count)
