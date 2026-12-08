# Quality gate: format / lint / tests must all pass.
#
# Usage:  scripts\check.cmd
# Needs:  cargo and clang on PATH (see README "development environment").
#
# NOTE: this file is intentionally ASCII-only. Windows PowerShell 5.1 reads
# .ps1 files as ANSI unless they carry a UTF-8 BOM, so non-ASCII text here
# would be mis-decoded and break parsing.

$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$script:failed = $false

function Step($name, $script) {
    Write-Host ""
    Write-Host "== $name =="
    & $script
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: $name" -ForegroundColor Red
        $script:failed = $true
    }
}

Step 'cargo fmt --check' { cargo fmt --all -- --check }
Step 'cargo clippy' { cargo clippy --all-targets -- -D warnings }
Step 'cargo test' { cargo test --quiet }

Write-Host ""
Write-Host "== tools =="
foreach ($tool in @('clang', 'llvm-as')) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        Write-Host "WARNING: $tool not found - codegen tests will be skipped" -ForegroundColor Yellow
    }
}
$global:LASTEXITCODE = 0

if ($script:failed) {
    Write-Host ""
    Write-Host "QUALITY GATE FAILED" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "QUALITY GATE PASSED" -ForegroundColor Green
exit 0
