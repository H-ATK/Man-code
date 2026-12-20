# 待修专项第 368 轮：消除全量 dap 后的 `man-dap-*` 临时目录泄漏（测试稳健）+ dev-latest 364 修复版一致（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 368 轮 = 项目 **226/240**（窗口 27/40）。
> 来源：待修 §3.2 测试稳健/临时目录——367 轮发现全量 `dap`（102 测试并行）后 `%TEMP%` 残留 **16 个 `man-dap-*-<pid>`**（~19MB；无孤儿进程）；单跑 `bit`/`keep` 均无残留 → 并行高负载下删除失败超过 `TempDir::drop` 的 2s 重试。
> 范围：`crates/lanc/tests/dap.rs`（测试稳健，+27/−1）；提交 `cc327db`（基于 `2afb33d`）；不改产品代码。

## 1. 修复（`tests/dap.rs`）

- `TempDir::drop`：重试 **40→100 次（2s→5s）**（并行全量 dap 下文件锁/Defender 释放更慢）。
- 新增 `sweep_stale_man_dap_dirs()`：`TempDir::new` 首次调用（`OnceLock`）清扫 `%TEMP%/man-dap-*` 中 **mtime > 10 分钟**的陈旧目录（不碰当前/并发 run 的新鲜目录；跨轮兜底，防累积）。
- 说明：单跑 2 个代表性测试（`dap_evaluates_bitwise_operators` / `dap_disconnect_keep_debuggee_runs_free`）均无残留 → 定位为并行竞争而非单个测试漏删。

## 2. 验证（快照 `C:\tmp\man-origin-368` = `2afb33d` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 快照内**全量 `dap` 连续 2 次**：**102/102**（21.79s / 24.89s）；两次跑完 `%TEMP%` 残留 **均为 0**（修前同场景 16 个）→ 泄漏消除。
- `cli` 33/33；`bin` 63/63；fmt/clippy 0；`cargo check --target x86_64-unknown-linux-musl -p lanc` 0。
- 落盘 `cc327db`（`tests/dap.rs` +27/−1；仅 own 1 文件；base=`2afb33d`）；`dap` 测试数不变（**102**）。

## 3. 主线 / CI / 发布（10:18 认证查询）

- **主线 R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 未开始/无锁**；无新主线提交；未触碰其 WIP/共享文件。
- **dev-latest 一致（364 P0 修复版）**：updated `02:14:49Z`；**5/5=True**（`SHA256SUMS` 02:14:49）；**3/3=True**（`SHA256SUMS-linux` 02:09:44）；linux 02:09:44、windows 02:14:45。对应 **`6ad8b2c` release `50568203442` completed `success`**（updated 02:14:55）→ 358→364 修复版（含 359 Linux cfg 修复 + 359/360/361/362/363/364a 测试；dev-latest 从 358 前进到 `6ad8b2c` 构建）。
- 后续 release：`31108e3`（367 测试）release `50569240336` **in_progress**（created 02:15:01）→ 将再次进入中间态；`4b4515d`/`91c4ae2`/`bb0e099` release cancelled；362/363/364a release failure（历史：359 回归）。
- **计数**：**当前 1554**（R5 最终；R5 门 1552 `6dcdf6f` + 365 lsp 1 + 366 cli 1）；367 `dap` +1 → **下一门预期 1555**（=1554+1；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **33**、`lsp` **5**、`fmt` **7**、`closure_owned_capture` **3**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。
- 下一步（369）：核 `31108e3` release / dev-latest 终态与 R6 动向；取锁回填 368+369；继续待修；观察主线 R6。
