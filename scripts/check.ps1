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

# NOTE (round 222): do NOT override TEMP/TMP to a non-ASCII path here -- QEMU boot tests
# read serial output via temp paths and break on Chinese/space paths (empty serial). The
# Windows Defender false positive on generated a.out was handled by allowing it in
# Defender (see KNOWN_PITFALLS P-16); default TEMP works again.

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
# Round 220: Linux target compile check. DAP backend code is cfg(windows)-gated, and
# `BTreeMap` is only imported under cfg(windows); a helper placed outside the gate
# compiled on Windows but broke the Linux build in CI. This step catches such
# non-Windows compile errors locally. Skipped when the musl target is not installed
# (rustup target add x86_64-unknown-linux-musl).
$linuxTarget = 'x86_64-unknown-linux-musl'
$linuxTargets = @(& rustup target list --installed 2>$null)
if ($linuxTargets -contains $linuxTarget) {
    Step 'cargo check (linux musl target)' { cargo check -p lanc --target $linuxTarget --quiet }
} else {
    Write-Host ""
    Write-Host "== cargo check (linux musl target) =="
    Write-Host "SKIP: $linuxTarget not installed (rustup target add $linuxTarget)"
}
# B2-R1（GAP-25 / R21 独立评审建议）：逐二进制测试计数声明 vs 快照核对（不跑 cargo；快照 docs\l9.5\evidence-counts.json）。
# 证据/台账只能引用与快照一致的逐二进制计数；改测试后跑 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\evidence-counts.ps1 -Update`。
Step 'evidence counts (claims vs snapshot)' { powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'evidence-counts.ps1') -CheckOnly }
Step 'cargo test' { cargo test --quiet }
# R-06 (GL-05/GL-07 docs gate; user-approved CI addition 2026-12-22; R-04 BI added task-124 / D369):
# read-only contract diff + BI builtin-index contract + manual examples + tutorial complete blocks.
# Blocking; no cargo/QEMU/network; contract-all/manual steps need the lanc built by cargo test above
# and clang on PATH; contract-bi is read-only (no lanc). contract-all/contract-bi are fail-only
# (warn/info do not fail); BI made blocking after R-11/BI-30 resolved (B4/task-118; B6 de8c5a45;
# baseline 0 fail/0 warn/2 info).
Step 'docs contracts + manual examples (GL-05/07)' {
    $code = 0
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'contract-all.ps1') -CheckOnly
    if ($LASTEXITCODE -ne 0) { $code = $LASTEXITCODE }
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'contract-bi.ps1') -CheckOnly
    if ($LASTEXITCODE -ne 0 -and $code -eq 0) { $code = $LASTEXITCODE }
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'manual-verify.ps1')
    if ($LASTEXITCODE -ne 0 -and $code -eq 0) { $code = $LASTEXITCODE }
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'manual-tutorial-check.ps1')
    if ($LASTEXITCODE -ne 0 -and $code -eq 0) { $code = $LASTEXITCODE }
    $global:LASTEXITCODE = $code
}
# GL-05 QEMU CI Stage 2（B5-R1；Lead 2026-12-22 原则批准；观察轮 #51066915785 绿后转 blocking）：
# docs/manual/examples/qemu 的 8 例（7 示例 + lanc new 流程）在 QEMU 目标机逐例运行；与 CI 同脚本/同参数；
# -FailOnBlocked：缺 QEMU/lanc 即失败（不静默跳过）；约 55–60s；失败即门失败。
Step 'manual QEMU examples + lanc new flow (GL-05)' {
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'manual-qemu-verify.ps1') -FailOnBlocked
}
# D66 H1：结构化 fuzz 必须**串行**跑（并发会和 QEMU/计时敏感测试抢资源，造成假失败）。
# 默认 120 例；长跑用 scripts/fuzz-long.ps1。
Step 'QEMU boot smoke (serial: global address)' {
    cargo test -p lanc --test checks global_address_is_valid_at_runtime -- --ignored --test-threads=1 --quiet
}
Step 'D66 H1 structural fuzz (120 cases, sequential)' {
    $env:MAN_H1_CASES = '120'
    cargo test -p lanc --test fuzz_h1 fuzz_h1_structural_smoke -- --ignored --test-threads=1 --quiet
    $code = $LASTEXITCODE
    Remove-Item Env:\MAN_H1_CASES -ErrorAction SilentlyContinue
    $global:LASTEXITCODE = $code
}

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
