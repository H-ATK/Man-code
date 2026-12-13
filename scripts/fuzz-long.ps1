# Long-running deterministic fuzz smoke (L7e evidence).
#
# Not coverage-guided fuzzing: fixed seeds, larger case counts. The point is
# to catch panics that a 3000-case smoke might miss, and to make the count
# reproducible. Uses MAN_FUZZ_CASES consumed by the three fuzz_smoke tests.

param(
    [int]$Frontend = 50000,
    [int]$Hir = 20000,
    [int]$Mir = 10000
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
    # D66 H1：结构化语法 fuzz（长跑；默认 2000 例）
    $env:MAN_H1_CASES = '2000'
    Write-Host '== H1 structural fuzz (2000 cases) =='
    & cargo test -p lanc --test fuzz_h1 -- --ignored
    if ($LASTEXITCODE -ne 0) {
        throw 'H1 structural fuzz failed'
    }
    Remove-Item Env:\MAN_H1_CASES -ErrorAction SilentlyContinue
    Write-Host 'H1 FUZZ PASSED: 2000 cases'
    # D66 H2：差分正确性 fuzz（Man O0/O2 vs C clang O0/O2，抓静默错值）
    \ = '30'
    Write-Host '== H2 differential fuzz (30 cases) =='
    & cargo test -p lanc --test fuzz_h2 -- --ignored --test-threads=1
    if (\ -ne 0) {
        throw 'H2 differential fuzz failed'
    }
    Remove-Item Env:\MAN_H2_CASES -ErrorAction SilentlyContinue
    Write-Host 'H2 FUZZ PASSED: 30 cases'
}
finally {
    Pop-Location
    Remove-Item Env:\MAN_FUZZ_CASES -ErrorAction SilentlyContinue
}
