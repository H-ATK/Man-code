# B13-R10（B13 第十轮；task-153 DAP 测试加固；非 P0；非产品语义）——`dap_disconnect_keep_debuggee_*_runs_free`（318/319/320）去固定 `sleep(2400ms)`+`sleep(1000ms)`：`proc_cpu` Err 细节 + 轮询/超时；3 测试本机 PASS；B13 10/40——2026-12-27

> **状态（B13-R10，2026-12-27 22:5x）**：B13 第十轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**GL-04c 🟡 未完成（M1 spec v2 `eefb0cbb`；task-147 待排期；不关闭）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量：task-153 DAP 测试加固（mainline；非 P0；不改变产品语义；不称 clean）
- **背景（task-148 triage）**：`241cd7dd` run `52107148295` att1 Windows 3 个 `dap_disconnect_keep_debuggee_*_runs_free` 测试失败（`dap.rs:12237/12463/12659`，固定 2.4s sleep 后 `proc_cpu(...).expect` 无采样/进程）；同 head 免费 rerun 一次 att2 success → 历史 flaky 候选、根因未完全证实（task-148 accepted `537e62f0`；**att1 failure 保留**）。**task-153（mainline；非 P0；不阻塞 B13）**：把固定 sleep 改为轮询/超时 + `proc_cpu` Err 细节。
- **改（`crates/lanc/tests/dap.rs`；test-only，无产品代码改动）**：
  1. 新增 `proc_cpu_detail(name) -> Result<f64, String>`：Err 分因——powershell 启动失败 / 非零退出（+stderr）/ 进程不存在或 Get-Process 无 CPU（stdout 空）/ 输出无法解析（stdout）；替代原 `Option<f64>`（原因全丢）。
  2. 新增 `wait_proc_cpu_alive(name, min_wait, timeout)`：每 100ms 轮询；目标在 ≥`min_wait` 内持续可采样即返回 CPU（替代固定 `sleep(2400ms)`）；超时/持续失败 → Err 带名字/最后原因/采样历史。
  3. 新增 `wait_proc_cpu_growth(name, base, min_delta, timeout)`：每 100ms 轮询 CPU 相对 base 增长 >`min_delta`（替代固定 `sleep(1000ms)` + 断言）；超时 → Err 带 base/最后原因/采样历史。
  4. 三个测试（`dap_disconnect_keep_debuggee_after_pause_during_next_runs_free` 318、`..._during_step_out_runs_free` 319、`..._from_breakpoint_in_callee_runs_free` 320）改用：`wait_proc_cpu_alive(name, 2400ms, 20s)` + `wait_proc_cpu_growth(name, cpu1, 0.2s, 10s)`；**语义断言不变**（越过 slow 返回点后仍存活 + CPU 增量 >0.2s → 证明解冻并在 k 循环运行；残 0xCC/未放行仍会失败），保留 `assert!(cpu2 - cpu1 > 0.2)`。
- **效果**：3 个加固测试**本机实跑全 PASS**——`..._during_next_runs_free` 5.93s、`..._during_step_out_runs_free` 6.73s、`..._from_breakpoint_in_callee_runs_free` 5.84s（fail 时 Err 可读：名字/最后原因/采样历史）；不再固定空等 3.4s/测试。

## 2. 验证（B13-R10；binary sha 不变 `AADCC60594F1B8FA`——无产品代码改动）
- `cargo test -p lanc --test dap --no-run` 通过（107 tests）；3 个加固测试 `--exact` 实跑 PASS；`clippy --all-targets -- -D warnings` 0。
- tests **1943 / ignored 6 / cargo-passed 1937 / gate-expected 1939** 不变（无新测试）；evidence 重生成：`commit=92cc604b…`（当前 HEAD；`generated_at=2026-12-27T22:41:30+08:00`）；声明 31 处 OK。
- 矩阵 **129 行不变**（DAP 测试加固非差分矩阵行）；`summary.r85`；无探针新增。

## 3. CI / B13
- **CI 回填（本轮前查询）**：B13-R5/R6 4/4；B13-R8 `ff669477` in_progress（上一轮查询）；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4 4/4；R1–R19、R21 4/4；R20/R3/R7 docs-only skip；R22–R27 4/4。本轮 push（含 `crates/lanc/tests/dap.rs` 测试改动）触发 CI → 下轮回填本 head 的 DAP 结果（**不预判**）。
- **DAP 说明**：`241cd7dd` att1 failure 保留；att2 success；根因未完全证实（历史 flaky 候选）；**不称 clean**；**B13 仍无 clean**（B13-R8/R9 CI 待、全量门未跑）。
- **B13 10/40；非 B12/B11/B10/B9**；B12 停 1/40、B11 停 6/40、B10 停 28/40 保留；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 🟡；GL-07 CLOSED（F1 限定）；Gate-L NOT PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。

## 4. 边界（诚实）
- **B13-R10**：test-only 加固；不改产品语义/不关闭 flake issue（仅候选）；**不写成 clean/稳定性保证**（3 次本机 PASS + 1 次 CI 为准；不做多次稳定性复测）；`task-153` 完成（mainline）。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试改动；public 免费；无计费动作）。
- **后续（B13-R11+）**：GL-11j/GL-04a 收尾 → GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；B13-R8/R9/R10 CI 回填。
