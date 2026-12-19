# 待修专项第 319 轮：`stepOut` 越过长调用期间 `pause` 后再 `disconnect(false)` 端到端 + 主帮助 `lanc test` 行同步（`dap` 76→77）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 319 轮 = 项目 **177/200**（窗口 20/40）。
> 来源：待修 §3.2 DAP 边界——318 覆盖 `next` 越过调用期间 pause 后 detach；`stepOut` 越过长调用期间 pause（298 另一路径：stepOut 的返回地址 `temp_break` 清理）后 detach 未端到端；另主帮助 `lanc test` 行仍写「返回 i64，0=通过」，未同步 296/297/315（`()` 返回、A1/A2 断言、失败 exit 9）。
> 范围：`crates/lanc/tests/dap.rs`（+1 测试）、`crates/lanc/src/cli.rs`（主帮助 test 行）、`crates/lanc/tests/cli.rs`（主帮助断言）；提交 `b99d067`（基于 `3d8a26a`；mainline 无新轮/无 WIP）。

## 1. DAP 新端到端（`dap` 76→**77**）

`dap_disconnect_keep_debuggee_after_pause_during_step_out_runs_free`：
- 程序 `slow(800_000_000)` + `k < 8_000_000_000` 第二长循环；bp 在 `let r = slow(800000000i64)` 调用行；
- `stepIn` 进入 slow（断言 2 帧 `l.slow`←`main`）→ `stepOut`（返回地址 `temp_break`、TF 关；目标在 slow 循环里继续跑）→ 150ms 后 `pause`（**298 清理**:恢复 temp_break 原字节、清 step/TF）→ `reason=pause` 在 slow 循环（`i = i + 1i64`/`while i < n {`）→ `disconnect {"terminateDebuggee":false}` → DAP ≤3s 退出；
- **立即**存活 → 2.4s 后仍存活 → 采样 CPU 1s 增量 **>0.2s**（证明解冻并越过 slow 返回点进入 k 循环；残 0xCC 崩溃→WER/消失、挂起→CPU 冻结）→ `taskkill /PID` → 目录可删。
- **回归灵敏度**：临时让 pause 的 `temp_break` 不恢复原字节（残 0xCC）→ 新测试 **FAILED**（`目标应在解冻后越过 slow 返回点继续运行（2.4s 后仍存活…）`，5.51s）；恢复后 PASS。

## 2. 主帮助同步（`cli.rs` + `tests/cli.rs`）

- `usage_text()` 的 `lanc test …` 行由「跑 `#[test]` 函数（返回 i64，0=通过）」更新为：
  「跑 `#[test]` 函数（返回 **i64 或 ()**；i64 0 / () = 通过）；断言 `assert`/`assert_eq`/`assert_ne`（标量、`&str`/`String` 值、标量元素数组/切片/`Vec`；**失败 exit 9**；详见 `lanc test --help`）；目录递归…」——与 296/297/315 的 `lanc test --help` 一致。
- `tests/cli.rs` 的 `subcommand_help_flags_print_usage_without_side_effects` 增主帮助断言：`返回 i64 或 ()`、`exit 9`、`lanc test --help`。
- **旧帮助实测 FAILED**：`主帮助的 lanc test 行应含 返回 i64 或 ()、exit 9、lanc test --help`（旧文本仍是「返回 i64，0=通过」）；修复后通过。

## 3. 验证（快照 `C:\tmp\man-origin-319` = `3d8a26a` + 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- `cargo test -p lanc --test cli` → **21 passed / 0 failed（1.59s）**；
- `cargo test -p lanc --test dap` → **77 passed / 0 failed（10.17s）**（新 stepOut 测试单跑 7.72s）；
- `cargo test -p lanc --bin lanc` → **63 passed**；fmt/clippy 0；
- 回归实验（已恢复）：残 0xCC → 新 DAP 测试 FAILED；旧主帮助 → cli 测试 FAILED；清理实验遗留 `dk319`/`man-dap-keep-pause-stepout-*`。
- 落盘 `b99d067`（`cli.rs` +1/−1、`tests/cli.rs` +5、`tests/dap.rs` +226；3 文件 **+232/−1**；base=`3d8a26a`；仅 own 3 文件）。

## 4. CI / 发布（01:22 认证查询）

- **dev-latest 一致**（updated `17:22:35Z`）：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；= **317 `0261d34` release success**（deb 172,601,748 B @17:17:03Z；linux sums @17:17:05Z；windows/`SHA256SUMS` @17:22:32/35Z）。
- `e96c0b6`/`720dc01`/`d04c6ba`/`0261d34`/`65aa006`/`6af6f15`/`7715955` CI success；318 `68a793a` CI in_progress / release in_progress（`50516449117`）；`9e87a87`/`3d8a26a` CI in_progress；319 `b99d067` CI 触发 → **下轮核 318/319 CI 与 release 后 dev-latest**；`docs/l7/acceptance-18.8.md` §0.4 追加「01:22 最终核对」。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：**当前 1497**（R40 稳定树门）；317/318/319 各 `dap` +1 → **下一门预期 1500**（=1497+3；主线新轮另计）；`dap` **77**、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`stepIn` 进入长调用期间 pause 竞态仍未单测（`stepIn` 停在 callee entry 很快；"长调用期间" 更接近 `next`/`stepOut` 越过调用，已由 298/318/319 覆盖）；多线程（无线程原语）、CFI/内联、`pending_reinsert`、间接返回行 `stepIn` 等不变；`lanc-tests`/`lanc-checks` 静态目录未清；§18.8 开放项不变。
