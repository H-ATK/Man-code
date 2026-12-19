# 待修专项第 316 轮：doctor/LSP 临时目录测试改隔离 temp 根（修 `8e20dff` CI windows flaky）+ dev-latest 最终核对（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 316 轮 = 项目 **174/200**（窗口 17/40）。
> 来源：R40 收口留「315 `8e20dff` ci failure（windows Tests；同树 `b746ff0` ci success；疑 flaky 待复核）」。本轮取日志定位并根治。
> 范围：`crates/lanc/tests/cli.rs`（新增 `IsoTemp`；重写 3 个 doctor/LSP 临时目录测试为隔离 temp 根；不动产品代码）；提交 `7715955`（基于 `6ac80d4`）；`docs/l7/acceptance-18.8.md` §0.4 追加最终 dev-latest 核对。

## 1. 定位（CI 日志，认证 API）

- run `50512192186`（`8e20dff`，315 代码）：windows-latest job `155858729843` Tests 失败；ubuntu/arm success。
- 日志：`test doctor_handshake_cleans_lsp_temp_dir ... FAILED || thread ... panicked at crates\lanc\tests\cli.rs:581:5` → 即 310 轮测试里「doctor 前后 `man_lsp-*` 集合差，新增且 PID 已死即泄漏」的断言。
- 同测试树 `b746ff0`（315 证据 docs-only）CI `50512260727` **success**；`8e20dff` release `50512192302` **success** → 非产品/发布问题，是测试 flaky。

## 2. 根因（可稳定复现）

- `tests/cli.rs` 同一测试二进制内测试**并行**运行：
  - `doctor_handshake_cleans_lsp_temp_dir`（310）：对**全局** `%TEMP%\man_lsp-*` 做前后快照，要求新增目录里没有「PID 已死」的；
  - `lsp_sweeps_dead_man_lsp_dirs_on_start`（311）：**故意**在全局 `%TEMP%` 造一个死 PID 的 `man_lsp-<死pid>` 目录（供启动清扫测试），直到自己的 lsp 清扫它；
  - 两者并行 → doctor 测试的快照把并行测试的**假死目录**当成 doctor 泄漏 → 偶发失败。
- **本地复现**：旧版 `doctor_handshake_cleans_lsp_temp_dir` 运行期间用后台 job 在全局 `%TEMP%` 持续创建 `man_lsp-7000xx`（死 pid）目录 → 旧测试 **FAILED**：
  `D10 应优雅收尾，不应留下已死进程的 man_lsp-<pid> 目录：["man_lsp-700020", "man_lsp-700021", "man_lsp-700022", "man_lsp-700023"]（before={} after={...}）`（与 CI panic 行一致）。

## 3. 修复（`tests/cli.rs`，仅测试）

- 新增 **`IsoTemp`**：测试专用 temp 根（`%TEMP%\lanc-<tag>-<pid>`，Drop 清理）；`apply(&mut Command)` 给子进程设 **`TMP`/`TEMP`/`TMPDIR`** → 子进程的 `std::env::temp_dir()` 落到隔离根；`names()` 列出根内条目。
- 三个测试改为**完全在各自隔离 temp 根内**（不再读写全局 `%TEMP%`）：
  1. `doctor_handshake_cleans_lsp_temp_dir`：`lanc doctor` 用隔离 `TMP/TEMP`；断言 `0 errors`、含 D10，且**隔离根内无 `man_lsp-*` / `lanc-doctor-smoke*` 残留**（同时验证 D10 回收与 D11 清理，且不受并行/外部进程影响）；不再需要 `tasklist` PID 存活判断/全局快照。
  2. `lsp_cleans_temp_dir_on_stdin_eof`：lsp 子进程用隔离根；断言 EOF 后退出 0、`serverInfo`、`man_lsp-<pid>` 已删。
  3. `lsp_sweeps_dead_man_lsp_dirs_on_start`：在隔离根内造死 PID 目录（刚退出的 `lanc --version` PID）与活 PID 目录（测试进程自身）；lsp 子进程同根 → 断言死目录被删、活目录保留、lsp 自身 pid 目录回收。
- 旧语义仍可抓回归：**pre-310 `cli.rs`**（D10 直接 `kill`）跑新 doctor 测试 → **FAILED**：`残留：["man_lsp-21324"]`（0.90s）。

## 4. 验证汇总（快照 `C:\tmp\man-origin-316` = `6ac80d4` + 测试重写；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **churn 并发下**（后台持续在全局 `%TEMP%` 造死 PID `man_lsp-7100xx`）：新 `doctor_handshake_cleans_lsp_temp_dir` → **PASS（0.12s）**（旧版同场景 FAILED）；
- `cargo test -p lanc --test cli` → **5 连跑 21/21**（1.69/0.85/0.74/0.71/0.75s；并行无 flake）；
- `cargo test -p lanc --test checks lsp` → **3 passed**；`cargo test -p lanc --bin lanc` → **63 passed**；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- 首版编译错（`IsoTemp::apply` 生命周期缺 `'a`）已修；无产品代码改动；测试数不变（`cli` 21）。
- 落盘 `7715955`（`tests/cli.rs` +62/−54；仅 own 1 文件；base=`6ac80d4`；mainline R1–R40 已收口、无锁）。

## 5. dev-latest 最终核对（修复 AI 316，00:57）

- **一致**（updated `16:51:36Z`）：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；= **315 `8e20dff` release success**（`50512192302`）；资产：deb 172,601,854 B @16:46:39Z、windows full 153,196,367 B @16:51:32Z、sums @16:51:36Z/16:46:43Z。
- R40 收口 `50a938f`（稳定树门 `1497 / 0 failed / 6 ignored / 406.0s`；R1–R40 全部完成；Gate-L 未过、无发布）；R40 收口 CI 仍 in_progress（若其后 release 再更新 dev-latest → 下一轮复核）；`8e20dff` release success 前 R37 release 曾并发取消（非失败）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「00:57 最终核对（修复 AI 316）」；状态头五次复核行补「最终态见 §0.4 00:57 复核」。

## 6. 计数 / 主线 / 边界

- **计数**：**当前 1497**（R40 稳定树门；= R38 1496 + 314 cli 1；315/316 均不增测试）→ **下一门预期 1497**（若主线开新轮另计）；`dap` 74、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 窗口收口完成（`50a938f`）；当前**无新主线轮/无锁**（R40 后未启 R41）；修复 AI 窗口继续（316/40，剩 22 轮 317–339）。
- 边界：三测试现不再读写全局 `%TEMP%`（隔离根）；`lsp_sweeps...` 的 `pid_alive` 在隔离根内仍按 Windows `OpenProcess`/Linux `/proc`；并行/外部 `lanc lsp` 不再影响这三个测试。`lanc-tests`/`lanc-checks` 静态目录、dead-PID 收尾、§18.8 开放项不变。
