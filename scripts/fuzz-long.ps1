# Long-running deterministic fuzz smoke (L7e evidence).
#
# Not coverage-guided fuzzing: fixed base seeds, larger case counts. The point is
# to catch panics that a 3000-case smoke might miss, and to make the count
# reproducible. Uses MAN_FUZZ_CASES / MAN_H1_CASES / MAN_H2_CASES consumed by the
# fuzz tests.
#
# R11（2026-12-20）：
# - 修 H2 段脚本损坏：旧 `$h2 = '30'` 被写成 `\ = '30'`（PowerShell 解析错误 → H2 夜间段在此前
#   版本中从未真正执行过；H2 只靠 check.cmd 的 10 例 smoke 覆盖）。
# - H1/H2 例数参数化（-H1/-H2）；H2 种子基（-H2SeedBase）默认随机（Unix 秒模 1e6）→ 夜间每次覆盖新参数形状；
#   复现传 `-H2SeedBase N`（对应 fuzz_h2 的 MAN_H2_SEED_BASE）。
# - 快速自检：`-Frontend 50 -Hir 20 -Mir 10 -H1 20 -H2 2`（约 20–40s）。
param(
    [int]$Frontend = 50000,
    [int]$Hir = 20000,
    [int]$Mir = 10000,
    [int]$H1 = 2000,
    [int]$H2 = 30,
    [long]$H2SeedBase = -1
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"

function Run-One([string]$crate, [string]$label, [int]$count) {
    $env:MAN_FUZZ_CASES = "$count"
    Write-Host "== $label ($count cases) =="
    & cargo test -p $crate --test fuzz_smoke -- --nocapture
    if ($LASTEXITCODE -ne 0) {
        throw "$label fuzz smoke failed"
    }
}

Push-Location $root
try {
    Run-One 'l-frontend' 'lex/parse' $Frontend
    Run-One 'l-hir' 'resolve/check' $Hir
    Run-One 'l-mir' 'lower/verify' $Mir
    Write-Host "FUZZ SMOKE PASSED: $Frontend + $Hir + $Mir cases"
    # D66 H1：结构化语法 fuzz（长跑；默认 2000 例；R11 起 -H1 可调）
    $env:MAN_H1_CASES = "$H1"
    Write-Host "== H1 structural fuzz ($H1 cases) =="
    & cargo test -p lanc --test fuzz_h1 -- --ignored
    if ($LASTEXITCODE -ne 0) {
        throw 'H1 structural fuzz failed'
    }
    Remove-Item Env:\MAN_H1_CASES -ErrorAction SilentlyContinue
    Write-Host "H1 FUZZ PASSED: $H1 cases"
    # D66 H2：差分正确性 fuzz（Man O0/O2 vs C clang O0/O2，抓静默错值；R11 起种子基随机可复现）
    if ($H2SeedBase -lt 0) {
        $H2SeedBase = [long]([DateTimeOffset]::UtcNow.ToUnixTimeSeconds() % 1000000)
    }
    $env:MAN_H2_CASES = "$H2"
    $env:MAN_H2_SEED_BASE = "$H2SeedBase"
    Write-Host "== H2 differential fuzz ($H2 cases, seed base $H2SeedBase) =="
    & cargo test -p lanc --test fuzz_h2 -- --ignored --test-threads=1
    if ($LASTEXITCODE -ne 0) {
        throw 'H2 differential fuzz failed'
    }
    Remove-Item Env:\MAN_H2_CASES -ErrorAction SilentlyContinue
    Remove-Item Env:\MAN_H2_SEED_BASE -ErrorAction SilentlyContinue
    Write-Host "H2 FUZZ PASSED: $H2 cases (seed base $H2SeedBase)"
}
finally {
    Pop-Location
    Remove-Item Env:\MAN_FUZZ_CASES -ErrorAction SilentlyContinue
    Remove-Item Env:\MAN_H1_CASES -ErrorAction SilentlyContinue
    Remove-Item Env:\MAN_H2_CASES -ErrorAction SilentlyContinue
    Remove-Item Env:\MAN_H2_SEED_BASE -ErrorAction SilentlyContinue
}
