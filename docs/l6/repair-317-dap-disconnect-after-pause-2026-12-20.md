# 待修专项第 317 轮：`pause` 停住后 `disconnect(terminateDebuggee=false)`——保活 + 解冻端到端（`dap` 74→75）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 317 轮 = 项目 **175/200**（窗口 18/40）。
> 来源：待修 §3.2 DAP 边界——303 的保活测试只覆盖「**断点停住**」路径；`Debugger::detach` 里的 `release_paused()`（解开运行中 `pause` 冻结的线程）与 pause 的 `hold_event` 放行此前无端到端。
> 范围：`crates/lanc/tests/dap.rs`（+1 测试；不改产品代码）；提交 `0261d34`（基于 `65aa006`；R40 已收口无 WIP）。

## 1. 新增端到端（`dap` 74→**75**）

`dap_disconnect_keep_debuggee_after_pause_runs_free`：
- 程序 `spin(1_500_000_000)` 长循环（保活窗口足够长，避免 313 式「CI 更快先跑完」）；无断点 launch → `configurationDone` → 等 `process` 事件 → sleep 250ms → `pause` → `stopped` `reason=pause`；
- `disconnect {"terminateDebuggee":false}` → `success=true`、DAP 3s 内退出；`drop(dap)`；
- **立即**断言 `dk317.exe` 仍存活（Drop 仍 kill 的旧代码在此失败）；
- **等目标自行跑完退出（≤20s）**：若 `detach` 的 `release_paused()`/`ContinueDebugEvent` 缺失 → 目标留在暂停态永不退出 → 失败（验证「解冻并自由运行」）；
- 目标退出后 exe 可删、测试目录可删；`proc_pid` 用 `tasklist /FI … /FO CSV /NH` 解析唯一 `dk317.exe` PID（不按名全局杀；本轮无需 kill，目标自然退出）。

## 2. 验证（快照 `C:\tmp\man-origin-317` = `65aa006` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 新测试：**PASS（4.37s）**（1.5e9 循环在 20s 预算内自然跑完）；
- 全量 `cargo test -p lanc --test dap` → **75 passed / 0 failed（8.69s）**；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- **回归灵敏度验证**：临时注释 `Debugger::detach` 的 `self.release_paused();` → 重跑新测试 **FAILED**：`pause 后保活的目标应被解冻并自行跑完退出（不应留在暂停态/永久残留）`（60.77s：400 次 `tasklist` 轮询 + 遗留目录清理；失败后清理了遗留 `man-dap-keep-pause-35616` 目录、无残留 `dk317.exe` 进程）→ 已恢复 `dap.rs`（产品代码未改，仅测试新增）。
- 落盘 `0261d34`（`tests/dap.rs` +144；仅 own 1 文件；base=`65aa006`）。

## 3. 死 PID 清理（本轮）

- 死 PID 目录：`lanc-*` 16 + `lanc-cli-help-*` 1 = **17 目录 / 1.44 MB**；`man-dap-*`/`man_lsp-*`/`lanc-doctor*`/`lanc-boot-image-*` 均 **0**。
- 静态目录未动：`lanc-tests` 22 文件、`lanc-checks` 874 文件（共享复用；边界）。
- 无我的孤儿（`dk317`/`dk303`/`a.out`/`lanc` 测试进程均无）。

## 4. 计数 / 主线 / CI / 发布

- **计数**：**当前 1497**（R40 稳定树门；= R38 1496 + 314 cli 1；315/316 不增）；317 `dap` +1 → **下一门预期 1498**（= 1497 + 317 dap 1；主线若加测试另计）；`dap` **75**、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 全部收口（`50a938f`：稳定树门 1497/0 failed/6 ignored/406.0s；Gate-L 未过、无发布）；当前**无新主线轮/无锁**（R40 后未启 R41）。
- **CI/发布（01:02 认证查询）**：dev-latest 仍 **16:51:36Z 一致**（`SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3；= 315 `8e20dff` release success）；R40/316 的 CI 在 windows runner 排队/进行中（`50a938f`、`6ac80d4`、`7715955`（CI+release）、`6af6f15`、`65aa006`、`0261d34`（queued/release queued））→ 下轮（318）核 316 CI（尤其 windows `cli` 隔离 temp 修复）与 R40/316 release 最终 dev-latest；`8e20dff` CI failure 已由 316 定位修复、release success；`9538a0b` failure 已由 313 修复；`b746ff0`/`a16dcc9`/`e7a2495`/`26ff805` CI success。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- `pause` 状态下的 `disconnect(false)` 现端到端（保活+解冻）；`disconnect(false)` 在 **next/stepOut 越过调用/单步期间**（298 的暂停清理路径）仍未单测；`pause` 后 `terminate`（kill）已有 289 测试（非保活）。
- `stepIn` 进入长调用期间 pause 竞态、多线程（无线程原语）、CFI/内联、`pending_reinsert` 竞态、间接返回行 `stepIn` 等既有边界不变。
- `lanc-tests`/`lanc-checks` 静态目录未清；§18.8 开放项不变；317 不改产品代码，无需 `acceptance-18.8` 更新（dev-latest 仍 315 release；若 R40/316 release 更新 → 318 追加）。
