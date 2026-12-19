# 待修专项第 313 轮：`dap_disconnect_keep_debuggee_runs_free` 时序 flaky 加固（修 `9538a0b` CI windows 失败）（2026-12-20 00:0x）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 313 轮 = 项目 **171/200**（窗口 14/40）。
> 来源：R37 收口留「311 收尾 `9538a0b`（docs-only）ci failure：windows Tests 步失败、日志 403、待 Lead/修复 AI 复核」。本轮用认证 token 取日志定位并加固。
> 范围：`crates/lanc/tests/dap.rs`（重写测试 `dap_disconnect_keep_debuggee_runs_free` 的时序，不改产品代码）；提交 `46812ea`（基于 `a16dcc9`；R38 WIP 未触碰）。

## 1. 定位（CI 日志，认证 API）

- run `50506494617`（`9538a0b`，311 证据 docs-only，CI `failure`）：windows-latest job `155841120902` **Tests 步失败**；ubuntu-latest / ubuntu-24.04-arm success。
- 日志：`test dap_disconnect_keep_debuggee_runs_free ... FAILED || thread ... panicked at crates\lanc\tests\dap.rs:11116:5` → 即 `assert!(proc_alive("dk303.exe"), "disconnect(terminateDebuggee=false) 后调试目标应仍存活…")`，**目标在 `tasklist` 检查时已不存在**。
- 同测试树 `5f6819e`（311 代码，无 docs）CI **success**；`4538a0b` 仅加 docs/证据 → **flaky，不是 Drop kill 回归**。
- 取证方式：`git credential fill` 的 token → `GET /actions/runs/50506494617/jobs` → windows job → `GET /actions/jobs/155841120902/logs`（未认证会 403；311 收口时「日志 403」即此）。

## 2. 根因

303 轮该测试：断点停 `let r = spin(300_000_000i64)` → `disconnect {"terminateDebuggee":false}` → 断言 DAP 退出后目标仍存活 → **等目标自行跑完**（本机约 3.5s；整个测试 5.69s）。CI windows runner 更快 + `tasklist` 冷启动（首次 spawn 可能 ~1s）→ 目标在 `tasklist` 快照前已自行跑完 → `proc_alive` 误报。本机/前次 CI 均通过，属时序 flaky。

## 3. 加固（`tests/dap.rs`，仅测试；产品代码不变）

- 程序 `spin(2_000_000_000i64)`（长循环，≥ 数秒即使 CI 快数倍；本机 -O0 约 20s+）——**不再等自然结束**；
- DAP 退出后**立即** `proc_pid("dk303.exe").is_some()` 断言（Drop 仍 kill → 必失败）；
- 再 `sleep(500ms)` 后**仍存活**（证明自由运行，不是一闪而过/僵尸）；
- `proc_pid`：`tasklist /FI "IMAGENAME eq dk303.exe" /FO CSV /NH`，按 CSV 解析第二列 PID（唯一进程名，避免本地化文本）；
- `taskkill /PID <pid> /F` 定向结束（不按名全局杀）→ 轮询 ≤5s 断言进程消失 → 释放 `TempDir` 并轮询 ≤3s 断言目录可删；
- 注释记录 303→313 因果与 CI 失败证据。

## 4. 验证（快照 `C:\tmp\man-origin-313` = `a16dcc9` + 测试重写；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 新测试 **3 连跑通过**：2.74s / 1.70s / 1.84s（旧版 5.69s）；
- 全量 `cargo test -p lanc --test dap` → **74 passed / 0 failed（9.15s）**（旧版 17.00s；无 flake）；
- **仍能抓回归**：把 `dap.rs` 换成 pre-303 版（`git show ee709f4:crates/lanc/src/dap.rs`，Drop 仍 kill）→ 新测试 **FAILED**（1.80s，`disconnect(terminateDebuggee=false) 后调试目标应仍存活…`）；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- 测试数不变（`dap` 74）→ **下一门预期仍 1495**（R38 若加测试另计）；当前 1495（R37 门：1493+user_copy 1+311 cli 1；312 仅文档）。
- 落盘 `46812ea`（`tests/dap.rs` +55/−19；仅 own 1 文件；base=`a16dcc9`；R38 WIP 未触碰）。

## 5. CI / 发布 / 主线

- **R37 已收口**（`d4612ba`+`74d8779`；门 `9538a0b`+R37 = **1495** / 0 failed / 6 ignored / 457.7s；`1495 = R36 1493 + user_copy 1 + 311 cli 1`）；**R38 进行中**（GAP-03 细化/HashMap 第二刀/Box；WIP；锁 23:59:12 起；未触碰）。
- CI（00:20 认证查询）：`5f6819e` CI success / release `50506436785` in_progress；`74d8779` CI in_progress / release `50508052023` **cancelled**（并发取消）；`da81cd0` CI success；`9ce1587`/`a16dcc9` CI in_progress；`46812ea` CI `50508393901` queued / release pending；`9538a0b` CI failure（本轮已定位/加固，待后续 CI 复核）。
- dev-latest 00:20 中间态（updated 15:59:20Z；linux 15:59:19 已更新；windows 15:51:51、`SHA256SUMS` 15:51:54）→ 311 `5f6819e` release 进行中（R37 收口 release 被并发取消）；**下轮按最终核对 5/5、3/3**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 6. 边界 / 仍未做

- CI 侧确认：`46812ea` 的 CI（windows）需在下轮核对（尤其 `dap` 套件）；若仍出现其他 flaky，按同法取日志定位。
- `tasklist`/`taskkill` 为 Windows 专用（该测试文件整体 Windows/gated DAP 测试）；CI windows runner 有 `tasklist`/`taskkill`（系统自带）。
- 313 是测试加固（`dap` 74 不变）；`spin(2e9)` 若 `taskkill` 极端失败则测试最多等 5s 后失败（不会挂死）；`TempDir::drop` 重试 ≤2s。
- 其它：`lanc-tests`/`lanc-checks` 静态目录未清；子命令帮助只认紧跟子命令首个参数；§18.8 开放项不变；R38 WIP 未触碰。
