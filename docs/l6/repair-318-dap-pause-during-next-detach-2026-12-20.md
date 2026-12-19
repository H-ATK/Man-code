# 待修专项第 318 轮：`next` 越过调用期间 `pause` 后再 `disconnect(terminateDebuggee=false)`——保活+解冻+无残断点端到端（`dap` 75→76）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 318 轮 = 项目 **176/200**（窗口 19/40）。
> 来源：待修 §3.2 DAP 边界——317 覆盖了「运行中 pause → disconnect(false)」；`next` 越过调用期间的 `pause`（298 清理：恢复 `temp_break` 原字节、清 `StepState`/TF、`pending_reinsert` 补回 0xCC）后再 detach 的**组合路径**未端到端。
> 范围：`crates/lanc/tests/dap.rs`（+1 测试；不改产品代码）；提交 `68a793a`（基于 `e96c0b6`；mainline 无新轮/无 WIP）。

## 1. 新增端到端（`dap` 75→**76**）

`dap_disconnect_keep_debuggee_after_pause_during_next_runs_free`：
- 程序：`slow(800_000_000)` 后进入 `k < 8_000_000_000` 第二长循环（返回 `(r + k) & 255`）；断点在 `let r = slow(800000000i64)` 调用行；
- 命中调用行 → `next` 越过调用（返回地址临时断点、TF 关）→ 150ms 后 `pause` → `reason=pause` 且停在 slow 循环行（**298 清理**：恢复 `temp_break` 原字节、清 `StepState`/TF）→ `disconnect {"terminateDebuggee":false}` → DAP 3s 内退出；
- DAP 退出后**立即**断言 `dk318.exe` 仍存活（Drop kill 会失败）；
- 等 **2.4s**（足够 slow 跑完并返回 main）→ 采样目标 **CPU 时间**（PowerShell `(Get-Process -Name dk318).CPU`）→ 再等 1s 采样：**CPU 必须增长 >0.2s**（证明确实解冻并在 k 循环里运行；若返回地址残 0xCC 崩溃 → 进程消失/WER CPU 冻结；若仍被 pause 挂起 → CPU 冻结；若被杀 → 已消失）→ `taskkill /PID` 定向结束 → 目录可删。
- 为什么加 CPU 采样：仅 `tasklist` 存活判定分不出「崩溃后仍在 WER 的进程」——首版（2.0s 后只查存活）在「残 0xCC」实验里**误通过**（5.19s）；改 CPU 增长断言后可稳定抓出。

## 2. 验证（快照 `C:\tmp\man-origin-318` = `e96c0b6` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **干净代码**：新测试 **PASS（8.49s）**；全量 `cargo test -p lanc --test dap` → **76 passed / 0 failed（9.01s）**；fmt/clippy 0；`man-dap-*` 0、无 `dk318` 残留。
- **回归灵敏度（两次临时产品代码实验，均已恢复）**：
  1. 临时让 pause 的 `temp_break` **不恢复原字节**（模拟 298 清理缺失 → 返回地址残 0xCC）：新测试 **FAILED**——`目标应在解冻后越过 slow 返回点继续运行（2.4s 后仍存活；若已消失说明返回地址残 0xCC 崩溃/未解冻）`（5.40s：目标已崩/WER 消失）；
  2. 临时注释 `Debugger::detach` 的 `self.release_paused();`（目标留暂停态）：新测试 **FAILED**——`暂停后保活的目标应真正恢复运行（CPU 时间 1s 内应增长；cpu1=0.19s cpu2=0.19s → 差 0.00s…）`（9.33s）。
  - 实验后已从备份恢复 `dap.rs`（`release_paused` 与 `temp_break` 恢复均在）；清理失败实验遗留 `dk318` 进程/`man-dap-keep-pause-next-*` 目录。
- 落盘 `68a793a`（`tests/dap.rs` +213；仅 own 1 文件；base=`e96c0b6`）。

## 3. CI / 发布（01:19 认证查询）

- **R40 收口 CI `50513824217` success**（3 job + 工件 1601 B；`e96c0b6` 回填）；`6ac80d4`/`6af6f15`/`65aa006`/`0261d34`/`d04c6ba`/`720dc01`/`e96c0b6` CI **success**。
- **316 `7715955` CI `50514156065` success**（windows 通过 → 隔离 temp 修复经 CI 验证）/ release `50514156029` **success**。
- 317 `0261d34` CI success / release `50514612174` **in_progress**；318 `68a793a` CI in_progress / release pending。
- **dev-latest（01:19）**：发布中间态——316 release success 后 317 release 进行中（linux/`SHA256SUMS-linux` 17:17:03/05 已更新；windows 17:09:59、`SHA256SUMS` 17:10:02）→ **下轮（319）核最终 5/5、3/3**；`docs/l7/acceptance-18.8.md` §0.4 已追加 01:19 复核记录（316 CI/release、317 release 进行中、R40 CI success；§1 结论/开放项不变）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 主线 / 边界

- **计数**：R40 稳定树门 1497；317 `dap` +1 → 1498；318 `dap` +1 → **下一门预期 1499**（主线新轮另计）；`dap` **76**、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 全部收口（`50a938f`）；`e96c0b6` 为 R40 收口回填（R40 CI success、316 根因修复说明、317 支线记录）；**当前无新主线轮/无锁**。
- 边界：`stepIn` 进入长调用期间 pause 竞态、多线程（无线程原语）、CFI/内联、`pending_reinsert` 竞态、间接返回行 `stepIn` 等既有边界不变；`disconnect(false)` 在 `stepOut` 越过调用/`stepIn` 单步期间 pause 后未单测（同一 298 清理 + detach 路径，已由 next 路径覆盖主要组合）；`lanc-tests`/`lanc-checks` 静态目录未清；§18.8 开放项不变。
