#!/usr/bin/env bash
# linux-verify-preflight.sh - Linux full (GAP-25/L-01) 工具 preflight（草案；未在 Linux 执行验证）
#
# 用途：在 Linux full job 跑 `cargo test --workspace` 之前，断言本仓库测试实际会用到的外部工具存在，
# 避免"缺工具 → 测试 eprintln 跳过 → cargo 仍绿"的假绿（spike A-14）。只读检查，不跑 cargo/测试/QEMU。
#
# 用法：
#   bash scripts/linux-verify-preflight.sh                # 检查并打印；缺 required 工具 → exit 1
#   bash scripts/linux-verify-preflight.sh --github-env   # 额外把发现的 OVMF 路径写入 $GITHUB_ENV
#
# 说明：
#   - 由 verify-release 在 2026-12-22 静态整理（对应 docs/l9.5/linux-test-portability-spike-2026-12-22.md
#     A-05/A-06/A-14）；**本脚本尚未在 Linux/GHA 实跑**，落地前请主线/Lead 在 GHA 首跑核对工具名/包名。
#   - required 清单对应 tests 中无条件下需要/或大量使用的工具；optional 缺省不算失败但必须显式打印
#     （UEFI PE 链接/UEFI 真启动会因缺 `lld-link`/OVMF 而跳过——属 expected skip，需在 skip audit 中可见）。
#   - QEMU 包建议（Ubuntu 24.04）：qemu-system-x86 qemu-system-arm qemu-system-misc **qemu-system-riscv**；
#     OVMF：ovmf。注：B4-R4 Linux full 首跑（d78d3c94）实测只装 qemu-system-misc 时缺 qemu-system-riscv64/32，
#     需单独装 qemu-system-riscv；本脚本 required 清单已含 riscv64/32。
#   - LLVM 建议：LLVM 23.1.7 Linux 官方 tar.xz（与 Windows/release 同版；含 clang/ld.lld/llvm-*）；
#     若用 apt clang/lld/llvm，请确认 unversioned 工具名（llvm-as/llvm-readobj…）与版本。
#
set -u

GITHUB_ENV_MODE=0
if [ "${1:-}" = "--github-env" ]; then GITHUB_ENV_MODE=1; fi

MISSING=()
WARN=()

have() { command -v "$1" >/dev/null 2>&1; }

echo "== linux-verify-preflight: required tools =="
REQUIRED="clang ld.lld llvm-as llvm-dwarfdump llvm-readobj llvm-readelf llvm-nm llvm-objcopy llvm-objdump qemu-system-x86_64 qemu-system-aarch64 qemu-system-riscv64 qemu-system-riscv32"
for t in $REQUIRED; do
  if have "$t"; then
    echo "  [ok] $t -> $(command -v "$t")"
  else
    echo "  [MISS] $t"
    MISSING+=("$t")
  fi
done

echo "== linux-verify-preflight: optional tools (缺省 = 对应 UEFI 测试 expected skip) =="
for t in lld-link; do
  if have "$t"; then echo "  [ok] $t -> $(command -v "$t")"; else echo "  [warn] $t 缺失：tier2_uefi_pe_link / tier2_uefi_boots_in_ovmf 将跳过"; WARN+=("$t"); fi
done

echo "== linux-verify-preflight: versions =="
for t in clang ld.lld llvm-as qemu-system-x86_64 rustc cargo; do
  if have "$t"; then
    v=$("$t" --version 2>&1 | head -n1)
    echo "  $t: $v"
  fi
done
echo "  uname: $(uname -a)"
echo "  MAN_LLVM=${MAN_LLVM:-<unset>}"
echo "  PATH=$PATH"

# OVMF detection: env -> common Linux paths -> (qemu share edk2 files)
OVMF_CODE=""
OVMF_VARS=""
try_ovmf() {
  if [ -z "$OVMF_CODE" ] && [ -f "$1" ] && [ -f "$2" ]; then OVMF_CODE="$1"; OVMF_VARS="$2"; fi
}
try_ovmf "/usr/share/OVMF/OVMF_CODE_4M.fd" "/usr/share/OVMF/OVMF_VARS_4M.fd"
try_ovmf "/usr/share/OVMF/OVMF_CODE.fd" "/usr/share/OVMF/OVMF_VARS.fd"
try_ovmf "/usr/share/qemu/edk2-x86_64-code.fd" "/usr/share/qemu/edk2-i386-vars.fd"
try_ovmf "/usr/share/edk2/x64/OVMF_CODE.4m.fd" "/usr/share/edk2/x64/OVMF_VARS.4m.fd"
if [ -n "${MAN_OVMF_CODE:-}" ] && [ -n "${MAN_OVMF_VARS:-}" ] && [ -f "${MAN_OVMF_CODE}" ] && [ -f "${MAN_OVMF_VARS}" ]; then
  OVMF_CODE="$MAN_OVMF_CODE"; OVMF_VARS="$MAN_OVMF_VARS"
fi
if [ -n "$OVMF_CODE" ]; then
  echo "  [ok] OVMF: $OVMF_CODE / $OVMF_VARS"
  if [ "$GITHUB_ENV_MODE" = "1" ] && [ -n "${GITHUB_ENV:-}" ]; then
    {
      echo "MAN_OVMF_CODE=$OVMF_CODE"
      echo "MAN_OVMF_VARS=$OVMF_VARS"
    } >> "$GITHUB_ENV"
    echo "  exported MAN_OVMF_CODE/MAN_OVMF_VARS to GITHUB_ENV (A-06 适配后 tests 可用；未适配则忽略)"
  fi
else
  echo "  [warn] OVMF 未找到：tier2_uefi_boots_in_ovmf 将跳过（expected skip；可 apt install ovmf）"
  WARN+=("ovmf")
fi

echo "== linux-verify-preflight: summary =="
echo "  required_missing=${#MISSING[@]} optional_warn=${#WARN[@]}"
if [ "${#MISSING[@]}" -gt 0 ]; then
  echo "  MISSING required: ${MISSING[*]}"
  echo "  FAIL: 先安装缺失工具（LLVM 23.1.7 Linux 包 + qemu-system-* 包），再跑 Linux full；不要靠测试跳过蒙混。"
  exit 1
fi
echo "  PASS (tools present; 注意：本脚本不证明测试通过；测试结果以 cargo test 实跑为准)"
exit 0
