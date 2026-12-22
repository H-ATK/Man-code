# 待修专项第 466 轮（修复 AI 新窗口 463–502 第 4 轮）：DAP 测试偶发超时 flake —— 消息等待超时 20s→60s + 环境变量可调（2026-12-22）

> 修复 AI 新窗口（463–502）第 4 轮；项目 **466**；goal 轮次头 4/40。
> 来源：待修 **DAP 测试偶发超时 flake**：`dap_exception_step_in_then_continue_ends_process`（`recv_timeout(20s)`）与 `dap_pause_during_step_in_into_long_call_then_continue` 在高负载下偶发超时；建议提高等待/预热或重试；不阻塞主线。
> 范围：`crates/lanc/tests/dap.rs`（仅测试 harness 的超时读取；**无产品代码改动、无新测试** → `dap` 107 不变）；不碰核心/CI/主线 WIP。

## 1. 根因分析

- 两个测试（以及全部 107 个 DAP 集成测试）经同一 `Dap::recv()` 等 DAP 消息：旧实现固定 `recv_timeout(Duration::from_secs(20))`，失败消息仅「等 DAP 消息超时」。
- 适配器侧（`crates/lanc/src/dap.rs`）**没有 20s 级等待**：唯一超时是 `wait_raw(20)`（20ms 轮询；`from_secs` 仅出现在无关的字面量扫描/测试夹具）；`pause`/`stepIn`/异常路径本身没有固定 20s 上限。→ 超时来自**客户端测试等待阈值**，不是产品死锁。
- 满载门（`scripts\check.cmd`：1749 项 + QEMU + 其它 crate 并行）下 CPU/IO 争用会把「单条 DAP 消息到达延迟」偶发推过 20s（尤其 exception 测试要编译+启动崩溃调试目标，pause 测试要等 200M 次循环的目标停下）；空闲时二者仅 ~5.0s / ~2.2s。
- 因此修法：**放宽默认等待 + 允许环境变量调节 + 失败消息带实际秒数**（不改变任何产品语义/断言/时序假设）。

## 2. 修（`crates/lanc/tests/dap.rs`；+20/−2）

- 新 `fn recv_timeout_secs() -> u64`：读 `MAN_DAP_RECV_TIMEOUT_SECS`（正整数）→ 覆盖；否则默认 **60**（旧 20）；非法/0 忽略回落 60。
- `Dap::recv()`：用 `recv_timeout_secs()`；超时 `unwrap_or_else(|_| panic!("等 DAP 消息超时（{secs}s；可用 MAN_DAP_RECV_TIMEOUT_SECS 覆盖）"))`——失败日志直接显示阈值，区分「门负载慢」与「真卡死」。
- 注释记录背景（第 466 轮、两个 flaky 测试、适配器侧无 20s 等待）。
- 不改其余断言/`wait_for`/`wait_exit`；无新测试（`dap` 仍 107）。

## 3. 验证（本机；`target` 增量构建；`cargo fmt --check` 0）

- 两个目标测试单跑：`dap_exception_step_in_then_continue_ends_process` **PASS 5.03s**；`dap_pause_during_step_in_into_long_call_then_continue` **PASS 2.21s**。
- **全量 `dap`：107/107 通过（29.1s）**——无回归。
- **环境变量生效实证**：`MAN_DAP_RECV_TIMEOUT_SECS=1` 跑 exception 测试 → `exit 101`，失败消息为 `等 DAP 消息超时（1s；可用 MAN_DAP_RECV_TIMEOUT_SECS 覆盖）`（证明读取 env + 消息显示实际秒数；该次为故意压阈值，不是产品失败）。
- **并行负载压测**：16 个进程同时跑（8×exception + 8×pause；每进程各自编译+启动调试目标）：旧阈值 `MAN_DAP_RECV_TIMEOUT_SECS=20` → **16/16 通过**（8.3s）；默认 60 → **16/16 通过**（8.2s）。
  - **如实**：本机即使 16 路并行也未能复现门满载下的 20s 超时（门负载含 QEMU/全 workspace/更多并行，本机不足模拟）→ 无「旧 FAILED→新 PASS」的本地 F2P 复现；本修复是依据主线/verify 门负载观测的**阈值稳健化**（放宽 + 可调 + 可诊断），并已验证不破坏任何通过路径。
- 未跑：无人为制造 >20s 真实停顿的旧阈值 FAILED 复现（会拖慢本轮且非必要）；门满载复验由下轮官方门自然覆盖。

## 4. 待修清单同步

- 删除 **DAP 测试偶发超时 flake** 行（已修并验证：阈值放宽/可调 + 全量 dap 107 + 16 路压测 + env 实证；不阻塞主线）。
- 余：F-02、F-03、F-04、F-05（余项 CI 挂接）、临时目录卫生巡检、§18.8、DAP 长期（主线）；本轮不加新条目。

## 5. 主线 / 发布 / 计数（2026-12-22 18:0x）

- 主线 B4-R5 进行中（以 HANDOFF/台账为准）；`6b40e066`（Lead/评审状态：IR-13/14 关闭、IR-07 待 F-03、F-01/F-07 已提交待复评、F-05/F-06 WIP）；**Gate-L 未过、无发布、1.0 未完成**。
- 计数：本轮只改测试 harness（无新测试）→ `dap` 107、总测试数不变（以 `manifest` 为准）。
- 锁：本轮 `cargo` 为定向测试构建/运行（非全量门；跑前确认无主线门/无锁）；提交按 owner 校验取/放自己的锁。
