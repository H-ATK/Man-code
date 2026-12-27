# task-148：DAP failure triage（`241cd7dd` run `52107148295`；Windows 3 DAP tests）— 公开免费重跑 failed job 一次 → **att2 success；历史 flaky 候选；不称 clean；原 failure 保留**

> 角色：verify-release（task-148；Lead）。**无付费**（公开仓标准 runner；$0）；**不称 clean**、不掩盖原 failure；不关 Gate/不代签；不因非主线 docs 提交改 B13/B9 clean；无代码/CI 改动。
> **结论**：run `52107148295`（head `241cd7dd`，非主线 docs 提交）att1 Windows `Tests` 中 **3 个 `dap_disconnect_keep_debuggee_*_runs_free` 测试失败**（`dap.rs:12237/12463/12659`，均在固定 2.4s sleep 后 `proc_cpu("dkNNN.exe").expect(...)` 拿不到采样/进程）；**att2 仅重跑 failed job 一次（公开免费）→ success**（Windows job `161168591337` success 13m46s；run att2 success）。**判定：历史 flaky 候选（时序/CPU 采样敏感）；根因未完全证实；保留 att1 failure；不称 clean；建议测试加固（轮询/超时+错误原因）由主线/Lead 决定；与 B13/B9 clean 无关。**

## 1. 运行与失败（att1，保留）

- run `52107148295`，head `241cd7ddd376eff858304c8846e9472b526d53e8a3d98623fe76cda165bf8d5e`（`241cd7dd`；**非主线 docs 提交**；created 12:16:27Z；event push）。
- att1：`test (windows-latest)` job `161121450950` **failure**（12:16:30–12:27:54Z；**step 10 Tests failure**）；ubuntu / linux-full / arm 3 job success。
- **失败测试（3）**：
  1. `dap_disconnect_keep_debuggee_from_breakpoint_in_callee_runs_free` — panicked at `crates\lanc\tests\dap.rs:12659:38`
  2. `dap_disconnect_keep_debuggee_after_pause_during_step_out_runs_free` — `dap.rs:12463:38`
  3. `dap_disconnect_keep_debuggee_after_pause_during_next_runs_free` — `dap.rs:12237:38`
  - `test result: FAILED. 104 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 62.55s`。
- **断言上下文（读 `241cd7dd` 的 `crates/lanc/tests/dap.rs`）**：三处均为
  `let cpu1 = proc_cpu("dk318/319/320.exe").expect("目标应…2.4s 后仍存活…")`，之前是 `std::thread::sleep(2400ms)`。
  → `proc_cpu` 返回 None（进程不存活/采样不可用）触发 `expect` panic；**不是语义/编译断言**，是 `runs_free` 家族的**固定 sleep + CPU 采样/进程存活**时序断言。
- **判读**：同一 head、同一 job 重跑即通过 + 失败点集中在固定延时后的 CPU 采样 → **时序/负载敏感 flaky 候选**（independent task-145 亦列 DAP 家族 flaky 候选）；根因未完全证实（日志无 `proc_cpu` 内部 Err 细节）；无产品语义缺陷证据。**保留失败记录；不称 clean。**

## 2. 重跑（一次；公开免费；$0）

- `POST /repos/H-ATK/Man-code/actions/runs/52107148295/rerun-failed-jobs` → **HTTP 201**；run 同 id **att2**（started 14:21:04Z）。
- att2 结果：**completed / success**；`test (windows-latest)` `161168591337` **success** 14:21:04Z→14:34:50Z（13m46s）；ubuntu / linux-full / arm 3 job success；updated 14:34:50Z。
- 成本（D367）：公开仓标准 runner 免费；本次仅重跑 failed job，**无付费动作、$0**；未改 CI/代码；只重跑一次（未做多次稳定性复测）。
- 原 att1 failure 保留（run_attempt=1 failure；日志归档）；**不写 clean**；不因该非主线 docs 提交改 B13/B9 clean。

## 3. 残余 / 建议

1. **仅重跑一次**：att2 pass 支持 flaky 候选，但非多次重复稳定性证据；**不称 clean**、不关闭任何 flake/issue（如 Lead 需要可另立 flake 跟踪）。
2. **根因未完全证实**：失败在 `proc_cpu(...).expect(...)`（固定 2.4s sleep 后采样失败）；建议主线/Lead 决定是否加固测试：改为轮询/超时等待 CPU 采样或进程状态、并在失败时输出 `proc_cpu` Err 细节；本轮未改代码。
3. att2 的 API 日志未含逐测试行（run/job conclusion=success 为权威）；att1 日志与完整 failure annotation 已归档。
4. 非主线 docs 提交；不影响 B13/B9 clean；无付费；不关 Gate；不代签；不预判 v57。

## 4. 证据

- 本报告 + `verify-task-148-dap-failure-triage-2026-12-27.json`。
- 归档 `Man大文件\task-148-dap-failure-triage-2026-12-27\`：`att1-windows-fail.log`（`C:\tmp\t148-win-fail-attempt1.log`）、`att2-windows-rerun-success.log`、`dap-failure-excerpt.txt`（失败 annotation + dap.rs 上下文）、`run-jobs-snapshot.txt`、`SHA256SUMS`。
- 关联：`verify-task-149-batch-a59-a66-2026-12-27.*`（批次核验）；independent task-145（13 轮 CI）。
