#!/usr/bin/env sh
# verify-wsl-linux-diag.sh - WSL Ubuntu 上复现 Linux full exit 101 的最小定向诊断（task-14；不跑全量门/check.cmd；不改仓库源码）
#
# 用法（WSL 内；由 Windows 侧经 stdin 传入；需 Lead 窗口 + 工具链就绪；与主线协调避免重复）：
#   sh verify-wsl-linux-diag.sh --no-run        # 阶段 A：只编译全部测试（cargo test --workspace --no-run），捕获编译错；最小定向
#   sh verify-wsl-linux-diag.sh --full          # 阶段 B：cargo test --workspace --no-fail-fast（复现 Linux full exit 101；日志落 WSL 家目录，不写仓库）
#   sh verify-wsl-linux-diag.sh --crate l-hir   # 阶段 C：只跑某 crate 的测试（定位）
# 约束：
#   - CARGO_TARGET_DIR 放 WSL 家目录（默认 $HOME/man-target-linux），不写 Windows target/（drvfs 慢/避免污染）；不改仓库源码。
#   - 不跑 scripts/check.cmd、不跑 fmt/clippy、不跑 conformance/H1/H2/H3；不碰 CI/核心。
#   - 日志写 $HOME/man-wsl-logs/（WSL ext4）；固定样本供 verify 归档核对；exit code 原样回传（cargo 101 保留）。
#   - 需要工具链：Rust 1.100.1/cargo + clang/ld.lld/llvm-*（LLVM 23.1.7 对齐 CI）；QEMU 至少 x86_64+OVMF（缺则相关测试自跳过）。
set -u

REPO=/mnt/c/Users/20823/Desktop/Man语言开发
if [ ! -d "$REPO/.git" ]; then
  for d in /mnt/c/Users/20823/Desktop/Man*/; do
    if [ -d "$d/.git" ] && [ -f "$d/Cargo.toml" ]; then REPO=${d%/}; break; fi
  done
fi
gitr() { git -c safe.directory="$REPO" -C "$REPO" "$@"; }

TARGET_HOME="${HOME:-/root}/man-target-linux"
LOG_DIR="${HOME:-/root}/man-wsl-logs"
mkdir -p "$LOG_DIR" "$TARGET_HOME"
RUN_ID="$(date -u +%Y%m%dT%H%M%SZ)"
export CARGO_TARGET_DIR="$TARGET_HOME"
export CARGO_TERM_COLOR=never
export RUST_BACKTRACE=1
MODE="${1:---no-run}"
ARG="${2:-}"

echo "== verify-wsl-linux-diag =="
echo "time_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "mode=$MODE arg=$ARG"
echo "repo=$REPO"
echo "repo_head=$(gitr rev-parse --short HEAD 2>&1 | head -n1)"
echo "cargo=$(command -v cargo || echo MISSING) rustc=$(command -v rustc || echo MISSING)"
echo "clang=$(command -v clang || echo MISSING) ld.lld=$(command -v ld.lld || echo MISSING) llvm-as=$(command -v llvm-as || echo MISSING)"
echo "qemu_x86=$(command -v qemu-system-x86_64 || echo MISSING) qemu_riscv64=$(command -v qemu-system-riscv64 || echo MISSING)"
echo "target_dir=$CARGO_TARGET_DIR"
echo "log_dir=$LOG_DIR"
for t in rustc cargo clang ld.lld llvm-as qemu-system-x86_64; do
  if command -v "$t" >/dev/null 2>&1; then echo "ver:$t=$("$t" --version 2>&1 | head -n1)"; fi
done

cd "$REPO" || { echo "FAIL: cannot cd $REPO"; exit 2; }
LOG="$LOG_DIR/linux-full-$RUN_ID-$MODE.txt"
CODE=0
case "$MODE" in
  --no-run)
    echo "RUN: cargo test --workspace --no-run --locked (log=$LOG)"
    cargo test --workspace --no-run --locked >"$LOG" 2>&1
    CODE=$?
    echo "EXIT=$CODE"
    ;;
  --full)
    echo "RUN: cargo test --workspace --no-fail-fast --locked (log=$LOG)"
    cargo test --workspace --no-fail-fast --locked >"$LOG" 2>&1
    CODE=$?
    echo "EXIT=$CODE"
    ;;
  --crate)
    echo "RUN: cargo test -p $ARG --locked (log=$LOG)"
    cargo test -p "$ARG" --locked >"$LOG" 2>&1
    CODE=$?
    echo "EXIT=$CODE"
    ;;
  *)
    echo "usage: sh verify-wsl-linux-diag.sh [--no-run|--full|--crate <name>]"; exit 2 ;;
esac
echo "---- failure lines (head 40) ----"
grep -nE 'error(\[|:)|error\[E[0-9]+\]|panicked at|FAILED|^failures:|^ *--> ' "$LOG" | head -n 40 || true
echo "---- tail 25 ----"
tail -n 25 "$LOG" || true
echo "LOG=$LOG"
echo "DIAG_DONE=1"
exit $CODE
