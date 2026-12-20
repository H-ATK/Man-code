# B2-R7 (GAP-25 第九刀): Linux 宿主测试可移植性审计（只读；写 docs\l9.5\linux-host-audit.json）
#
# 背景：CI 全量套件是 Windows oracle（OQ-U-01）——cargo test --workspace 需 Windows PE + QEMU x86_64；
# Linux job 只跑 fmt + build + CLI/build/install smoke。本脚本把"哪些测试被平台门控 / CI 在 Linux 跑什么 /
# 本机是否有 WSL/Docker 做 Linux 原生全量"变成可复核证据（不改 CI、不假装 Linux 全量）。
# 用法：powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-host-audit.ps1 [-Json docs\l9.5\linux-host-audit.json]
param([string]$Json = "docs\l9.5\linux-host-audit.json")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $rsFiles = @(Get-ChildItem -Path "crates" -Recurse -Filter "*.rs" -File | Where-Object { $_.FullName -notmatch "\\target\\" })
    $testFiles = @($rsFiles | Where-Object { $_.FullName -match "\\tests\\" })
    $allText = ($rsFiles | ForEach-Object { Get-Content -Raw -Encoding UTF8 $_.FullName }) -join "`n"
    function Cnt([string]$pat) { return ([regex]::Matches($allText, $pat)).Count }
    $gates = [ordered]@{
        cfg_windows = Cnt "cfg\(\s*windows\s*\)"
        cfg_unix = Cnt "cfg\(\s*unix\s*\)"
        cfg_not_windows = Cnt "cfg\(\s*not\(\s*windows\s*\)\s*\)"
        cfg_not_unix = Cnt "cfg\(\s*not\(\s*unix\s*\)\s*\)"
        cfg_target_linux = Cnt 'cfg\(\s*target_os\s*=\s*"linux"\s*\)'
        cfg_target_windows = Cnt 'cfg\(\s*target_os\s*=\s*"windows"\s*\)'
        cfg_target_os_any = Cnt "cfg\(\s*target_os"
        test_attrs = Cnt "#\[test\]"
        ignore_attrs = Cnt "#\[ignore\]"
    }
    $ciPath = Join-Path $root ".github\workflows\ci.yml"
    $ci = if (Test-Path $ciPath) { Get-Content -Raw -Encoding UTF8 $ciPath } else { "" }
    $runsOn = @([regex]::Matches($ci, "runs-on:\s*([^\r\n]+)") | ForEach-Object { $_.Groups[1].Value.Trim() })
    $winOnly = @([regex]::Matches($ci, "if:\s*runner\.os\s*==\s*Windows")).Count
    $linOnly = @([regex]::Matches($ci, "if:\s*runner\.os\s*==\s*Linux")).Count
    $wsl = "unknown"
    try { $w = (& wsl.exe --status 2>&1 | Out-String).Trim(); if ($LASTEXITCODE -eq 0) { $wsl = "available" } else { $wsl = "unavailable (exit=$LASTEXITCODE)" } } catch { $wsl = "unavailable (wsl.exe missing)" }
    $docker = "unknown"
    try { $d = (& docker --version 2>&1 | Out-String).Trim(); if ($LASTEXITCODE -eq 0) { $docker = $d } else { $docker = "unavailable (exit=$LASTEXITCODE)" } } catch { $docker = "unavailable (docker missing)" }
    $qemu = @(Get-ChildItem "C:\Program Files\qemu\qemu-system-*.exe" -ErrorAction SilentlyContinue | ForEach-Object { $_.Name })
    $doc = [ordered]@{
        schema = "man-linux-audit/v1"
        generated_at = (Get-Date).ToString("yyyy-MM-ddTHH:mm:ssK")
        host = "$env:COMPUTERNAME / $([System.Runtime.InteropServices.RuntimeInformation]::OSDescription)"
        git_head = ((& git -C $root rev-parse HEAD 2>&1 | Out-String).Trim())
        counts = [ordered]@{ rs_files = $rsFiles.Count; test_files = $testFiles.Count; cfg_gates = $gates }
        ci = [ordered]@{
            workflow = ".github/workflows/ci.yml"
            matrix = @("windows-latest", "ubuntu-latest", "ubuntu-24.04-arm")
            runs_on = $runsOn
            full_suite = "cargo test --workspace = Windows oracle only (if: runner.os == Windows; OQ-U-01). Linux job = fmt + build + CLI/build/install smoke; arm64 job = fmt + build + CLI/check/emit-ir/fmt smoke (no lanc build artifacts)."
            windows_only_steps = $winOnly
            linux_only_steps = $linOnly
            cargo_test_workspace_occurrences = ([regex]::Matches($ci, "cargo test --workspace")).Count
        }
        local_linux_options = [ordered]@{ wsl = $wsl; docker = $docker; qemu = $qemu }
        verdict = "Linux host full test suite: NOT executed (CI Linux job = build + smoke only; local WSL/Docker unavailable; full suite is the Windows oracle per OQ-U-01). Audit records portability risk only; no CI change, no Linux-full-green claim."
        risk_notes = @(
            "cargo test --workspace not run on Linux: tests assume Windows PE via clang, QEMU x86_64 boot, DAP breakpoints, lanc test etc.; porting the test driver = 1.x / OQ-U-01."
            "Cross-target / target-machine tests (riscv32 QEMU, aarch64/riscv64) are covered on Windows via QEMU emulation and do not depend on a Linux host."
            "Linux CI validates only: fmt, build, CLI (--version/doctor/new/--check/--emit-ir/fmt --check etc.) and Linux install smoke (dist/linux)."
            "Follow-up (GL-11d / real-machine + independent verification): parameterize the test driver (host triple / PE vs ELF), then run native cargo test on Linux; add macOS host matrix; multi-host/multi-core benchmarks."
        )
    }
    $jp = if ([System.IO.Path]::IsPathRooted($Json)) { $Json } else { Join-Path $root $Json }
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $jp) | Out-Null
    $doc | ConvertTo-Json -Depth 8 | Set-Content -Path $jp -Encoding UTF8
    Write-Host ("LINUX AUDIT: rs={0} test_files={1} cfg(windows)={2} cfg(unix)={3} cfg(target_os=linux)={4} cfg(target_os=windows)={5} #[test]={6} #[ignore]={7} wsl={8} docker={9}" -f $rsFiles.Count, $testFiles.Count, $gates.cfg_windows, $gates.cfg_unix, $gates.cfg_target_linux, $gates.cfg_target_windows, $gates.test_attrs, $gates.ignore_attrs, ($wsl -replace "`n", " "), ($docker -replace "`n", " "))
    Write-Host "  json: $jp"
} finally {
    Pop-Location
}
