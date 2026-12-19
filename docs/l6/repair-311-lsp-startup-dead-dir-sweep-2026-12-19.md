# 待修专项第 311 轮：`lanc lsp` 启动时清扫死进程 `man_lsp-<pid>` 目录（补 310 边界）（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 311 轮 = 项目 **169/200**（窗口 12/40）。
> 来源：待修 §3.2「临时目录卫生」边界——310 修了 `lanc doctor` D10 强杀 LSP 的泄漏源（不再制造残留），但**被强杀的 `lanc lsp`**（编辑器关进程/崩溃/旧版）仍会留下 `man_lsp-<pid>` 空目录；本轮在 LSP 启动时清扫**死 PID** 的旧目录。
> 范围：`crates/lanc/src/lsp.rs`（`sweep_dead_man_lsp_dirs` + `pid_alive` + serve 调用）、`crates/lanc/tests/cli.rs`（+1）；提交 `5f6819e`（基于 `6d4d4ce`；R37 WIP 未触碰）。

## 1. 实现（`lsp.rs`）

- **`pid_alive(pid)`**（只读探测）：
  - Windows：`OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid)` 非空 → 存活（立即 `CloseHandle`）；空且 `GetLastError() == 5`（拒绝访问）→ 保守视为存活；否则死；
  - Linux：`/proc/<pid>` 存在 → 存活；
  - 其它 Unix：无 `/proc` → 保守视为存活（不删）。
- **`sweep_dead_man_lsp_dirs(my_pid)`**：读 `%TEMP%`，只处理名字**严格** `man_lsp-<数字>`；跳过自己与存活 PID；其余 `remove_dir_all`（错误忽略）。活进程目录（可能有别的 LSP 实例/编辑器会话）一律不碰。
- **`serve()`**：在建自己的 `man_lsp-<pid>` 之前先调用清扫；随后照旧建目录、exit/EOF 回收（304 逻辑）。
- 与 310 的分工：310 让 `lanc doctor` D10 不再制造残留；311 让**旧残留/强杀残留**在下次 LSP 启动时自愈。

## 2. 新增回归测试（`tests/cli.rs`，`cli` 19→**20**）

`lsp_sweeps_dead_man_lsp_dirs_on_start`：
- 用刚退出的 `lanc --version` 子进程 PID 造**死 PID 目录** `%TEMP%\man_lsp-<dead_pid>\stale.man`；
- 用测试进程自身 PID 造**活 PID 目录** `%TEMP%\man_lsp-<my_pid>`（须保留）；
- 起 `lanc lsp` → `initialize` → **关 stdin**（EOF）→ 等退出 0；
- 断言：死目录**已删**、活目录**保留**、LSP 自己的 `man_lsp-<lsp_pid>` 已回收；清理活目录。
- **旧代码实测 FAILED**：`启动清扫应删除死进程的 man_lsp-<pid>：…\man_lsp-26292`（1.68s）；
- **修复后**：1 passed（1.44s）。

## 3. 验证汇总（快照 `C:\tmp\man-origin-311` = `6d4d4ce` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- `cargo test -p lanc --test cli` → **20 passed / 0 failed（2.95s）**；
- `cargo test -p lanc --test checks lsp` → **3 passed**（LSP 端到端：didOpen 诊断/inlay/hover）；
- `cargo test -p lanc --bin lanc` → **63 passed**；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- 旧代码测试失败 -> 修复后通过（见 §2）；清理旧测试遗留 `man_lsp-26292`/`man_lsp-9568`。
- 落盘 `5f6819e`（`lsp.rs` +64、`tests/cli.rs` +67；2 文件 **+131/−0**）；提交前 2 文件在 repo clean；base=`6d4d4ce`（期间 R37 已落 `1a562ca` 于其上，我的提交在其后）；只 `git add` 自己的 2 文件；R37 WIP（`l-hir`/`l-mir`/`l-codegen-llvm`/`lanc/src/audit.rs` 等）未触碰。

## 4. 计数 / CI / 发布

- **计数**：当前 **1493**（R36 收口 P-51 最终：1491 门 + 310 cli 2）；311 新增 cli 1 → **下一门预期 1494**（R37 若加测试另计）；`dap` 74、`cli` **20**、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **CI/发布（23:41，token 认证查询）**：**dev-latest 一致**（updated 15:37:31：`SHA256SUMS` 5/5 OK、`SHA256SUMS-linux` 3/3 OK；= `1b7ee4e`（310）release）；`99a1117`/`1b7ee4e` CI success；`5af7b17`（R36 收口）release `50506176154` in_progress、CI in_progress；`1a562ca` CI in_progress；`6d4d4ce` CI in_progress；`5f6819e` CI 触发。R36 收口记录：R35 `3ca50ca` CI success / release **cancelled**（并发取消，非失败；`1a562ca` 更正）；R34 `8b3e472` CI/release success。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- 清扫只在 **LSP 启动**时发生；若长期不再启动 LSP，强杀残留需 dead-PID 清（或 `lanc doctor` 也可顺手清——后续可选）。
- Windows `OpenProcess` 失败但非 ACCESS_DENIED 的瞬态错误会被当死进程（极少数；目录为空/可删，最坏删掉刚死实例的目录）。
- 其它 Unix（非 Linux）不清扫（保守）；`lanc-tests`/`lanc-checks` 静态目录未清；`lanc-doctor-smoke-<pid>`/`man-dap-*` 强杀残留仍需 dead-PID 清。
- **待修 311 回填**：R37 持锁（23:41:17 起）→ 若本轮拿不到锁，311 回填与 312 合并下轮处理。
- R37 WIP（GAP-07 第五刀/HashMap 第二刀/Box；`l-hir`/`l-mir`/`l-codegen-llvm`/`audit.rs` 等）未触碰；其余 DAP/`lanc test`/§18.8 边界不变。
