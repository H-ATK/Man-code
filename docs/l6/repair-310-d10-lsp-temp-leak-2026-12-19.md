# 待修专项第 310 轮：`lanc doctor` D10 优雅收尾——修 `man_lsp-<pid>` 泄漏（304 引入）+ DAP 测试 TempDir 重试 + 死 PID 清理（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 310 轮 = 项目 **168/200**（窗口 11/40）。
> 来源：临时目录卫生复查——发现 `%TEMP%\man_lsp-<pid>` 达 **194 个**（全部空目录，22:33–23:19 持续增长）；定位到 **304 轮**引入按 pid 目录后，`lanc doctor` D10（LSP 握手）仍用 `child.kill()` → LSP 被强杀、来不及回收目录 → **每次 `lanc doctor` 漏 1 个**（我的 doctor 并发探针 10×6×2、旧代码测试、各轮门/自检累计）；另有 `man-dap-*` 残留 12 个（`TempDir::drop` 单次删除遇 exe 短暂占用静默失败）。
> 范围：`crates/lanc/src/cli.rs`（D10）、`crates/lanc/tests/cli.rs`（+2）、`crates/lanc/tests/dap.rs`（TempDir Drop 重试）；提交 `99a1117`（基于 `6b44e0d`；R36 WIP 未触碰）。

## 1. 证据（修前）

- `%TEMP%\man_lsp-<pid>`：**194 个**（空目录），按时间成簇：22:47 ×59、22:48 ×79、22:49 ×10（我的 doctor 并发探针 10×6×2 轮 + 旧代码测试）、23:04/23:10/23:18/23:19 等（各轮门/自检/探针）；PID 均死。
- 根因：`cli.rs::check_lsp` 读完 initialize 回包后 `let _ = child.kill(); let _ = child.wait();` —— 304 起 `lsp::serve()` 建 `man_lsp-<pid>` 并在 `exit`/stdin EOF 时回收；被 kill 则回收不执行。**304 之前**是固定 `man_lsp`（1 个目录、4 个文件），所以 304 的 per-pid 化把「kill 不回收」放大成每 doctor 一个目录。
- `man-dap-*`：12 个（`bit`/`cast`/`chain`/`char`/`enumarr`/`float`/`pause`/`pause2`/`reg`/`strvec` 等，22:09–23:04），均 pid 已死；`TempDir::drop` 只 `remove_dir_all` 一次且忽略错误 → 调试目标 exe 短暂占用即静默失败。
- 旧 `lanc-<pid>`/`lanc-boot-image-<pid>`/`lanc-dap-<pid>`：232+120+2 个（>2h 或死 PID；此前 300 修复后不再增长，仅历史/PID 复用残留）。

## 2. 修复

- **D10 `check_lsp`（`cli.rs`）**：读完回包后不再 `kill`，改为：
  1. `drop(child.stdin.take())` 关 stdin → LSP `read_message` EOF → `serve()` 退出 → 回收 `man_lsp-<pid>`；
  2. `try_wait` 轮询最多 **2s**；仍未退出才 `kill` + `wait`（兜底）。
  握手成功/失败/超时三路都先走优雅收尾（超时路径关 stdin 后 LSP 同样退出）。
- **DAP 测试 `TempDir::drop`（`tests/dap.rs`）**：重试 `remove_dir_all` 至多 40×50ms（~2s），`!exists()` 即停；与 299 `Adapter::drop` 同策略。
- 未改 `lsp.rs` 回收逻辑（304 已实现 exit/EOF 回收）。

## 3. 新增回归测试（`tests/cli.rs`，`cli` 17→**19**）

1. **`doctor_handshake_cleans_lsp_temp_dir`**：记录运行前后 `man_lsp-*` 集合 → 跑 `lanc doctor`（exit 0、`0 errors`、含 D10）→ 新增目录里凡 **PID 已死** 的即泄漏（活 PID 容忍并发 LSP 测试）；断言为空。
   - **旧代码实测 FAILED**：`D10 应优雅收尾，不应留下已死进程的 man_lsp-<pid> 目录：["man_lsp-4260"]`；
   - 修复后通过。
2. **`lsp_cleans_temp_dir_on_stdin_eof`**：spawn `lanc lsp` → 发 initialize → **关 stdin**（不 kill）→ `wait_with_output` 断言 exit 0、回 `serverInfo`、`man_lsp-<pid>` 已删（D10 走的就是这条 EOF 路径）。

## 4. 验证汇总（快照 `C:\tmp\man-origin-310` = `6b44e0d` + 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **D10 并发探针（修复后）**：6 并行 `lanc doctor` → **6/6 `0 errors`**、**0 个新 `man_lsp-*` 目录**（before=7 after=7；旧代码每次 doctor 1 个）。
- `cargo test -p lanc --test cli` → **19 passed / 0 failed（1.86s）**（含新 2 项）；
- `cargo test -p lanc --test checks lsp` → **3 passed**（`lsp_publishes_diagnostics_on_did_open`、`lsp_inlay_hint_returns_the_inferred_type`、`lsp_hover_shows_the_inferred_type`）；
- `cargo test -p lanc --test dap` → **74 passed / 0 failed（17.00s）**；运行前后 `man-dap-*` 均 **0**（TempDir 重试生效）；
- `cargo test -p lanc --bin lanc` → **63 passed**；`cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- **死 PID 清理**：`lanc-*` 232 + `lanc-boot-image-*` 120 + `lanc-dap-*` 2 + `man-dap-*` 12 + `man_lsp-*` 193 = **559 目录 / 46.6 MB**（另清 1 个 PID 复用残留 `man_lsp-11700`——其 PID 现为 `cmd`；保留 1 个活 LSP 目录）。
- 落盘 `99a1117`（`cli.rs` +15、`tests/cli.rs` +100、`tests/dap.rs` +9/−?；3 文件 **+123/−1**）；提交前 3 文件在 repo clean；base=`6b44e0d`；只 `git add` 自己的 3 文件；R36 WIP（l-borrow/l-codegen/l-hir/l-mir/l-types 等）未触碰。

## 5. 计数 / CI / 发布

- **计数**：当前 **1487**（R35 门 `aadb6d0`；含 308 cli 1 + R35 生成式 1）；309 新增 cli 1（`88dde87`）→ 1488；310 新增 cli 2（`99a1117`）→ **下一门预期 1490**（R36 若加测试另计）；`dap` 74、`cli` **19**、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **CI/发布（23:25 观察）**：`88dde87`（309）CI success / release `50503257568` in_progress；`6b44e0d` CI in_progress；`99a1117` CI 触发；`4cafc2e`/`07c472d`/`3ca50ca`/`aadb6d0` CI success；dev-latest 23:21 中间态（linux 15:21:32 已更新；windows 15:12:01）→ 下轮按最终核对 5/5、3/3。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 6. 边界 / 仍未做

- 被**强杀**的 `lanc lsp`（编辑器关进程/测试崩溃/旧 D10）仍可能留下 `man_lsp-<pid>` 空目录（无机会回收；可 dead-PID 清/后续在 `lanc lsp` 启动时清扫死 PID 目录——需跨平台 PID 存活判定，本轮未做）；D10 已不再制造这类残留。
- 静态共享目录 `lanc-tests`（22 文件/135KB）、`lanc-checks`（18MB，363 测试复用）未清（低收益/共享复用）；`man-dap-*` 现由 TempDir 重试回收，极端仍被占用时可能残留（后续 dead-PID 清）。
- 待修回填：**309+310 合并回填**（R36 持锁中）；若 R36 期间改写待修需按最新内容重对 anchors。
- R36 的 GL-11c HashMap/GAP-07 第五刀 WIP 未触碰；其余 DAP/`lanc test`/§18.8 边界不变。
