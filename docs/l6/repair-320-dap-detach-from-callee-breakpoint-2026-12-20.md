# 待修专项第 320 轮：callee 内断点（多帧）停住后 `disconnect(terminateDebuggee=false)` 恢复运行端到端（`dap` 77→78）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 320 轮 = 项目 **178/200**（窗口 21/40）。
> 来源：待修 §3.2 DAP 边界——303 保活测试只覆盖「**main 调用行**断点（1 帧）」；320 补「**callee 内断点（2 帧 slow←main）**停住后 detach」——验证 `on_breakpoint` 恢复断点原字节 + detach 放行 `hold_event`（`ContinueDebugEvent`）+ 从 callee 断点恢复后能展开返回并继续。
> 范围：`crates/lanc/tests/dap.rs`（+1 测试；不改产品代码）；提交 `5341c94`（基于 `fbd9fba`；mainline 无新轮/无 WIP）。

## 1. 新增端到端（`dap` 77→**78**）

`dap_disconnect_keep_debuggee_from_breakpoint_in_callee_runs_free`：
- 程序 `slow(800_000_000)` + `k < 8_000_000_000` 第二长循环；断点在 **slow 循环行** `i = i + 1i64`（callee 内）；
- 命中：`reason=breakpoint`、行=slow 循环行、`stackTrace` **2 帧**（`l.slow`←`main`）；
- `disconnect {"terminateDebuggee":false}` → DAP ≤3s 退出 → **立即**断言 `dk320.exe` 仍存活 → 2.4s 后仍存活 → 采样 CPU 1s 增量 **>0.2s**（证明从断点恢复、越过 slow 返回点进入 k 循环）→ `taskkill /PID` → 目录可删。
- 与 303 的区别：303 断点在 main 调用行（1 帧、`stop_addr` 停住）；本测试断点在 callee 内（2 帧），脱离后目标从断点处继续并展开返回——若断点原字节未恢复（残 0xCC）或 `hold_event` 未放行，目标会崩/停在断点 → CPU 冻结或消失。

## 2. 验证（快照 `C:\tmp\man-origin-320` = `fbd9fba` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **干净代码**：新测试 **PASS（7.35s）**；全量 `cargo test -p lanc --test dap` → **78 passed / 0 failed（10.50s）**；fmt/clippy 0；`man-dap-*`/`dk320` 无残留。
- **回归灵敏度**：临时让 `on_breakpoint` 的断点分支**不恢复原字节**（模拟残 0xCC）→ 新测试 **FAILED**：`目标应从断点恢复并越过 slow 返回点继续运行（2.4s 后仍存活；若已消失说明断点处 0xCC 未恢复/未放行）`（5.26s：目标踩 0xCC 崩溃）→ 已恢复 `dap.rs`（产品代码未改）。
- 落盘 `5341c94`（`tests/dap.rs` +196；仅 own 1 文件；base=`fbd9fba`）。

## 3. 清理 / CI / 发布

- 清理陈旧测试 cwd 目录 `lanc-cli-help-12872`（此前旧代码实验遗留）；`man-dap-*`/`man_lsp-*`/`lanc-doctor*`/`lanc-*` 均 0。
- **CI/发布（01:25 认证查询）**：dev-latest 仍 **17:22:35Z 一致**（`SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3；= 317 `0261d34` release success）；**windows runner 仍在消化 backlog**：`68a793a`（318）CI in_progress / release `50516449117` in_progress；`9e87a87`/`3d8a26a`/`b99d067`（319）/`b1cc7d7`/`fbd9fba` CI in_progress；`5341c94`（320）CI 触发 → **下轮（321）核 318–320 CI 与 release 后 dev-latest**（若更新在 `acceptance-18.8` §0.4 追加）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 主线 / 边界

- **计数**：当前 **1497**（R40 稳定树门）；317/318/319/320 各 `dap` +1 → **下一门预期 1501**（=1497+4；主线新轮另计）；`dap` **78**、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`stepIn` 进入长调用期间 pause 竞态仍未单测；多线程（无线程原语）、CFI/内联、`pending_reinsert`、间接返回行 `stepIn` 等不变；`lanc-tests`/`lanc-checks` 静态目录未清；§18.8 开放项不变。
