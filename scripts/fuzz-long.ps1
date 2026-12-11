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
}
finally {
    Pop-Location
    Remove-Item Env:\MAN_FUZZ_CASES -ErrorAction SilentlyContinue
}
