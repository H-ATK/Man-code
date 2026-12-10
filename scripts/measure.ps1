# 1.0 门的另两项：二进制体积 与 编译时间
#
# 规划 §17.7：
#   - [ ] 二进制 ≤110%
#   - [ ] 编译 ≤2× rustc
#
# 口径（写清楚，别让人猜）：
#   体积 = `.text` 段大小（**不是整个 exe**：exe 被 CRT/导入表主导，
#          两个编译器编出来的总大小能一模一样，量了等于没量）
#   时间 = `lanc -O2` 端到端（含 clang）vs `rustc -O` vs `clang -O2`，取 Runs 次最小值
#
# 用法：scripts\measure.ps1 [-Runs 3]
param([int]$Runs = 3)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"

$lanc = Join-Path $root 'target\debug\lanc.exe'
if (-not (Test-Path $lanc)) { throw "找不到 lanc：$lanc" }
$outDir = Join-Path $root 'target\measure'
New-Item -ItemType Directory -Path $outDir -Force | Out-Null

# 夹具必须无 BOM：Man 现在容忍 BOM，但基线程序不该依赖这个
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)

function Text-Size([string]$exe) {
    $line = (& llvm-size $exe 2>&1) | Select-Object -Last 1
    if (-not $line) { return 0 }
    # 形如：  1234  456  78  1768  6e8  file.exe
    $parts = ($line -split '\s+') | Where-Object { $_ -ne '' }
    if ($parts.Count -lt 1) { return 0 }
    return [int64]$parts[0]
}

function Best-Time([scriptblock]$action, [int]$times) {
    $best = [double]::MaxValue
    for ($i = 0; $i -lt $times; $i++) {
        $sw = [Diagnostics.Stopwatch]::StartNew()
        & $action *> $null
        $sw.Stop()
        if ($sw.Elapsed.TotalMilliseconds -lt $best) { $best = $sw.Elapsed.TotalMilliseconds }
    }
    return $best
}

# 基线：两边各编一个"什么都不做"的程序，取其 .text 大小。
# 因为 .text 里 CRT 占绝对大头（~61KB），不扣基线的话所有基准的比值恒为 1.000，
# 等于没量。扣掉基线剩下的才是"我们生成的那点代码"。
$baseManSrc = Join-Path $outDir 'empty.man'
[IO.File]::WriteAllText($baseManSrc, "#[panic_handler]`nfn p() ! { loop { } }`nfn main() i64 { return 0 }`n", $utf8NoBom)
$baseManExe = Join-Path $outDir 'empty.man.exe'
& $lanc -O2 -o $baseManExe $baseManSrc *> $null

$baseCSrc = Join-Path $outDir 'empty.c'
[IO.File]::WriteAllText($baseCSrc, "int main(void) { return 0; }`n", $utf8NoBom)
$baseCExe = Join-Path $outDir 'empty.c.exe'
& clang -O2 -o $baseCExe $baseCSrc *> $null

$baseMan = Text-Size $baseManExe
$baseC = Text-Size $baseCExe
Write-Host ("基线 .text：man={0}  c={1}（这部分是 CRT，两边共享）" -f $baseMan, $baseC)
Write-Host ""
Write-Host "=== 二进制体积：.text 段（同一算法，-O2）==="
Write-Host ("{0,-10} {1,10} {2,10} {3,7}" -f 'bench', 'man_inc', 'c_inc', 'ratio')
$rows = @()
$names = Get-ChildItem (Join-Path $root 'bench') -Filter '*.man' | ForEach-Object { $_.BaseName } | Sort-Object
foreach ($b in $names) {
    $manExe = Join-Path $outDir "$b.man.exe"
    $cExe = Join-Path $outDir "$b.c.exe"
    & $lanc -O2 -o $manExe (Join-Path $root "bench\$b.man") *> $null
    & clang -O2 -o $cExe (Join-Path $root "bench\$b.c") *> $null
    if (-not (Test-Path $manExe) -or -not (Test-Path $cExe)) { continue }
    $mt = Text-Size $manExe
    $ct = Text-Size $cExe
    $md = $mt - $baseMan; if ($md -lt 0) { $md = 0 }
    $cd = $ct - $baseC; if ($cd -lt 0) { $cd = 0 }
    $r = if ($cd -gt 0) { [math]::Round($md / $cd, 3) } else { 0 }
    $rows += [pscustomobject]@{ bench = $b; man = $mt - $baseMan; c = $ct - $baseC; ratio = $r }
    Write-Host ("{0,-10} {1,10} {2,10} {3,7}" -f $b, ($mt - $baseMan), ($ct - $baseC), $r)
}
if ($rows.Count -gt 0) {
    $worst = ($rows | Measure-Object -Property ratio -Maximum).Maximum
    Write-Host ("最差比值: {0:N3}   门限: 1.10  -> {1}" -f $worst, $(if ($worst -le 1.10) { '通过' } else { '未达标' }))
}

Write-Host ""
Write-Host "=== 编译时间（取 $Runs 次最小值）==="

$rs = Join-Path $outDir 'base.rs'
[IO.File]::WriteAllText($rs, @'
fn main() {
    let mut s: i64 = 0;
    let mut i: i64 = 0;
    while i < 1000 { s += i; i += 1; }
    std::process::exit((s & 0xff) as i32);
}
'@, $utf8NoBom)
$rsExe = Join-Path $outDir 'base.rs.exe'
$rsMs = Best-Time { & rustc -O -o $rsExe $rs } $Runs

$cSrc = Join-Path $outDir 'base.c'
[IO.File]::WriteAllText($cSrc, @'
#include <stdint.h>
int main(void) {
    int64_t s = 0;
    for (int64_t i = 0; i < 1000; i++) s += i;
    return (int)(s & 0xff);
}
'@, $utf8NoBom)
$cExe = Join-Path $outDir 'base.c.exe'
$cMs = Best-Time { & clang -O2 -o $cExe $cSrc } $Runs

$mSrc = Join-Path $outDir 'base.man'
[IO.File]::WriteAllText($mSrc, @'
#[panic_handler]
fn p() ! { loop { } }
fn main() i64 {
    let mut s: i64 = 0
    let mut i: i64 = 0
    while i < 1000i64 {
        s = s + i
        i = i + 1i64
    }
    return s & 255i64
}
'@, $utf8NoBom)
$mExe = Join-Path $outDir 'base.man.exe'
$mMs = Best-Time { & $lanc -O2 -o $mExe $mSrc } $Runs

Write-Host ("rustc -O      : {0,8:N1} ms" -f $rsMs)
Write-Host ("clang -O2     : {0,8:N1} ms" -f $cMs)
Write-Host ("lanc -O2      : {0,8:N1} ms" -f $mMs)
if ($rsMs -gt 0) {
    $ratio = $mMs / $rsMs
    Write-Host ("lanc / rustc  : {0,8:N2}   门限: 2.00  -> {1}" -f $ratio, $(if ($ratio -le 2.0) { '通过' } else { '未达标' }))
}
