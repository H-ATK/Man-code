#!/usr/bin/env bash
# linux-verify-skip-audit.sh - Linux full 测试日志的"跳过/覆盖"审计（草案；未在 Linux 实跑验证）
#
# 用途：cargo test 的"通过"可能掩盖两类缺失：① 缺 QEMU/LLVM 工具时测试 eprintln!("跳过：…") 后 return；
# ② cfg(windows) 排除（DAP 107 测试）与 #[ignore]（fuzz/stress）。本脚本只读解析测试日志，输出：
#   - 汇总 passed/failed/ignored；若 failed>0 → exit 1；
#   - `跳过` 行（若日志含；见下）计数与去重原因；
#   - 与 evidence-counts 快照的覆盖差额提示（DAP 107 为预期 cfg 排除；其余差额需人工核对）；
#   - 预期 skip 清单提示。
#
# 重要限制：libtest 默认 capture 会吞掉通过测试的 eprintln!("跳过：…")，**只有 `--nocapture` 日志**才能看到
# skip 行。GHA 草案建议主跑带 `-- --nocapture`（见 ci-linux-full-job-draft-2026-12-22.yml）；若日志无 `跳过` 行，
# 本脚本会明确提示"默认 capture，early-return skip 不可见"，此时依赖 preflight（工具存在）+ 预期 skip 清单。
#
# 用法：
#   bash scripts/linux-verify-skip-audit.sh --log linux-full-test.log
#   bash scripts/linux-verify-skip-audit.sh --log linux-full-test.log --max-skip 5 --strict
#   bash scripts/linux-verify-skip-audit.sh --log linux-full-test.log --counts docs/l9.5/evidence-counts.json
#
# 退出码：0 = 审计完成且无失败（可带 warning）；1 = 有 failed 行，或 --strict 下覆盖差额/超 max-skip。
set -u

LOG="linux-full-test.log"
COUNTS="docs/l9.5/evidence-counts.json"
MAX_SKIP=""
STRICT=0
while [ $# -gt 0 ]; do
  case "$1" in
    --log) LOG="${2:-}"; shift 2 ;;
    --counts) COUNTS="${2:-}"; shift 2 ;;
    --max-skip) MAX_SKIP="${2:-}"; shift 2 ;;
    --strict) STRICT=1; shift ;;
    *) echo "unknown arg: $1" >&2; exit 2 ;;
  esac
done

if [ ! -f "$LOG" ]; then echo "ERROR: log not found: $LOG" >&2; exit 2; fi

passed=$(grep -oE 'test result: (ok|FAILED)\. [0-9]+ passed' "$LOG" | grep -oE '[0-9]+' | awk '{s+=$1} END {print s+0}')
failed=$(grep -oE '[0-9]+ failed' "$LOG" | grep -oE '[0-9]+' | awk '{s+=$1} END {print s+0}')
ignored=$(grep -oE '[0-9]+ ignored' "$LOG" | grep -oE '[0-9]+' | awk '{s+=$1} END {print s+0}')
rows=$(grep -cE 'test result: (ok|FAILED)\.' "$LOG" || true)
failed_rows=$(grep -cE 'test result: FAILED\.' "$LOG" || true)
bins=$(grep -cE '^\s*Running ' "$LOG" || true)

echo "== linux-verify-skip-audit =="
echo "log=$LOG rows=$rows bins_running=$bins passed=$passed failed=$failed ignored=$ignored failed_rows=$failed_rows"

# ---- skip lines (only visible with --nocapture; or test names mentioning skip) ----
skip_lines=$(grep -c '跳过' "$LOG" || true)
echo "skip_lines(跳过)=$skip_lines"
if [ "$skip_lines" -gt 0 ]; then
  echo "-- unique skip reasons (top 20) --"
  grep '跳过' "$LOG" | sed -E 's/^[[:space:]]+//' | sort | uniq -c | sort -rn | head -n 20
else
  echo "[note] 日志无 '跳过' 行：若主跑未带 -- --nocapture，则 early-return skip 不可见（libtest 默认 capture）。"
  echo "       依赖：preflight（工具齐全）+ 预期 skip 清单；如需可见跳过，请用 --nocapture 主跑或加一次 nocapture 审计跑。"
fi

# ---- coverage delta vs evidence-counts snapshot ----
if [ -f "$COUNTS" ] && command -v python3 >/dev/null 2>&1; then
  read -r snap_total snap_ign dap_tests <<EOF
$(python3 - "$COUNTS" <<'PY'
import json,sys
try:
    d=json.load(open(sys.argv[1],encoding='utf-8'))
    t=d.get('totals',{})
    bins=d.get('bins',{})
    dap=bins.get('lanc/dap',{}).get('tests',0)
    print(t.get('tests',0), t.get('ignored',0), dap)
except Exception:
    print(0,0,0)
PY
)
EOF
  actual=$((passed + ignored))
  expected_min=$((snap_total - dap_tests - 20))
  echo "-- coverage vs evidence snapshot: snapshot_tests=$snap_total dap_cfg_excluded=$dap_tests expected_min_linux=$expected_min actual(passed+ignored)=$actual delta_vs_snapshot=$((actual - snap_total)) --"
  if [ "$actual" -lt "$expected_min" ]; then
    echo "[WARN] actual < expected_min：可能有超出预期（DAP 107 + cfg-windows 少量）的测试未运行/未编译；请核对日志与 preflight。"
    if [ "$STRICT" = "1" ]; then echo "FAIL(strict): coverage below expected_min"; exit 1; fi
  else
    echo "[ok] 覆盖在预期范围内（差额通常 = DAP 107 cfg 排除 + Windows-only cfg 测试 + 快照与当前树测试数差异）。"
  fi
else
  echo "[note] 跳过覆盖差额比较（缺 $COUNTS 或 python3）。"
fi

if [ -n "$MAX_SKIP" ] && [ "$skip_lines" -gt "$MAX_SKIP" ]; then
  echo "FAIL: skip_lines=$skip_lines > max_skip=$MAX_SKIP"
  exit 1
fi

echo "-- expected skip（Linux full v1；需在首跑后由主线/Lead 核定并回填）--"
echo "  * tests/dap.rs：107 tests 被 #![cfg(windows)] 排除（Linux 上 dap 集成=0；属预期，不是 skip 行）"
echo "  * conformance host_debug_executable_build_is_reproducible：非 Windows 显式跳过（1；预期）"
echo "  * checks link_section_survives_host_pe：A-04 门控后 Linux 不编译（预期）"
echo "  * checks tier2_uefi_pe_link：缺 lld-link 时跳过；tier2_uefi_boots_in_ovmf：缺 OVMF 时跳过（preflight 会打印）"
echo "  * fuzz_h1(2)/fuzz_h2(2)/stress_h3(1)：#[ignore]，不进默认测试；由 CI 的 H1/H2/H3 步骤显式跑"
echo "  * 其他 '跳过：没有 <工具>' 行：preflight 通过后应接近 0；出现即需核对工具/PATH（不要当通过）"

if [ "$failed" -gt 0 ] || [ "$failed_rows" -gt 0 ]; then
  echo "FAIL: failed=$failed failed_rows=$failed_rows"
  echo "-- failed lines (first 30) --"
  grep -E 'FAILED|panicked at|^failures:' "$LOG" | head -n 30
  exit 1
fi
echo "PASS(audit only): 无 failed；本审计不替代 cargo 退出码与独立评审；Linux full 是否通过以 job 全绿 + 跳过/覆盖核对 + Lead 验收为准。"
exit 0
