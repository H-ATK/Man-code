# 待修专项第 303 轮：DAP `disconnect {"terminateDebuggee":false}` 真正保活（修复 Drop 无条件 kill）（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 303 轮 = 项目 **161/200**（窗口 4/40）。
> 来源：待修 §3.2 `lanc dap` 仍未做——302 留下的「`disconnect {"terminateDebuggee":false}` 未测」；写测试时发现该选项**实际被忽略**。
> 范围：`crates/lanc/src/dap.rs`（`Adapter.keep_debuggee` + disconnect 分支 + Drop + `Debugger::detach` + 文档头）、`crates/lanc/tests/dap.rs`（+1 端到端）；提交 `27dd2f1`（基于 `ee709f4`；R32 GAP-25 WIP 未触碰）。

## 1. 问题（修复前实测复现）

- `disconnect` 处理器：`terminateDebuggee=false` 时**只跳过** `dbg.kill()`，但随后 `quit=true` → `serve_windows` 退出 → **`Adapter::drop`（299 轮加入）无条件 `dbg.kill()`** → 调试目标仍被 `TerminateProcess` 杀死。
- 复现（新测试 `dap_disconnect_keep_debuggee_runs_free` 跑在**未修**代码上）：FAILED——
  `disconnect(terminateDebuggee=false) 后调试目标应仍存活（被保活运行；若立即消失说明 Drop 仍 kill）`。
- 坑中坑（P-48）：首次用 `Copy-Item` 换回未修 `dap.rs` 后 `cargo` 没重建（mtime 旧于产物，0.05s "Finished"）→ 测试“假通过”；`touch` 强制重建后才复现 FAILED。

## 2. 修复（`dap.rs`）

- `Adapter` 增 `keep_debuggee: bool`（初始 false）；`disconnect`：`terminate=true` → `kill`（不变）；`terminate=false` → `keep_debuggee = true`（不 kill）。
- `Adapter::drop`：`keep_debuggee` 时 → `Debugger::detach()`，并**跳过** `temp_program_dir` 回收（源码启动场景该目录里是仍在运行的目标 exe，删不掉也不该删；留给目标退出后清理）；否则走原路径（kill + 重试回收临时目录，299 行为不变）。
- 新增 `Debugger::detach()`：
  1. `release_paused()`——放行 pause 冻结的目标线程；
  2. 若 `hold_event.is_some()` → `continue_event(DBG_CONTINUE)`——放行最后挂起的调试事件（断点/单步/暂停时目标线程被系统挂起，不放行则脱离后仍停在断点）；
  3. `DebugActiveProcessStop(pid)`——**脱离调试而非 TerminateProcess**；`hold_event=None; exited=true`（幂等）。
- 模块文档头补 303。

## 3. 新增端到端（`crates/lanc/tests/dap.rs`，`dap` 67→**68**）

`dap_disconnect_keep_debuggee_runs_free`：
- 程序：`spin(n)` 有限长循环（`300_000_000`，`-g` 实测约 3.5s）；`main { let r = spin(300000000i64); return r & 255i64 }`；编译为 `dk303.exe`（唯一进程名）；
- 断点设在调用行 → `disconnect {"terminateDebuggee":false}` → `success=true`、DAP 3s 内退出；
- **DAP 退出后立即** `tasklist` 查 `dk303.exe` → 必须**仍存活**（证明保活，而非 Drop kill）；
- 随后目标应自行跑完长循环退出（≤12s 轮询）；目标退出后测试目录可删（exe 不被占用）。
- **验证**（快照 `C:\tmp\man-origin-303` = `ee709f4` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）：
  - 未修（touch 强制重建）：**FAILED（1.89s）**——目标立即消失；
  - 修复后：单测 **1 passed（5.69s）**；全量 `dap` **68 passed / 0 failed（10.40s）**；`cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0。
- 落盘 `27dd2f1`（`dap.rs` +46/−?、`tests/dap.rs` +127；+171/−2）；提交前两文件在 repo clean；base=HEAD=`ee709f4`；只 `git add` 自己的 2 文件；R32 的 GAP-25 WIP（`tests/conformance.rs`、`conformance-report.json`、`scripts/conformance-report.ps1`、`docs/l9.5/mainline-40-rounds-2026-12-19.md` 等）未触碰。

## 4. 计数 / CI / 发布

- **计数**：`dap` 67→**68**；`cli` 15、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2；下一门预期 **1475**（1467 + 299 dap 1 + 300 cli 4 + 302 dap 2 + 303 dap 1；301 不增）。
- **CI/发布（22:02 观察）**：300 `a39c73c` release `50495200181` **in_progress 已约 10 分钟**（linux 资产/`SHA256SUMS-linux` 13:58:27 已更新；windows/`SHA256SUMS` 仍 13:51:57）→ dev-latest 处于**发布中间态**；原因判断为 **runner 排队**（同时有 `a39c73c`、`6d47254`、`6cffdb1`、`606a862`、`ee709f4`、`f7f5034`、`398e3c6` 的 CI windows job 在排队/进行中）；不是流水线逻辑故障（R32 run 完成态已核对一致 5/5、3/3）。301 `6d47254` release **cancelled**（被后续发布取代）；302 `606a862` release pending；303 `27dd2f1` CI 触发。恢复后按最终 run 核对 dev-latest。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- **源码启动（`program` 为 `.man`）+ `disconnect(terminateDebuggee=false)`**：`%TEMP%\lanc-dap-<pid>` 保留（目标 exe 在其中且仍在运行，DAP 退出后无法等它结束再删）——边界；建议用预编译 exe 或 `terminateDebuggee=true`；后续可考虑 detached 时把 exe 复制到独立位置或让目标自行清理。
- `disconnect(false)` 在**运行中**（resume 期间）未测（请求在 289 机制下排队到停下后才处理）；调试目标自行退出后 DAP 侧无 `exited` 事件（已脱离）属预期。
- `disconnect(terminateDebuggee=true)`/默认 302 已测（目标终止+目录可删）；`terminate` 289/298 已测。
- 其余 DAP 边界（`stepIn` 进入长调用期间 pause 竞态、多线程暂不可测/无线程原语、`pending_reinsert` 竞态、CFI/内联、跨平台/裸机、行表回跳、`jmp`/尾调、词法块启发式、`evaluate` 调用限制、CRT 帧等）不变。
