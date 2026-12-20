# 待修专项第 364 轮：`fmt` CRLF 覆盖（`fmt` 6→7）+ **P0 回归修复：359 漏 `#[cfg(windows)]` 致 Linux 构建失败**（release linux-full 失败；`dap.rs` 修复）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 364 轮 = 项目 **222/240**（窗口 23/40）。
> 两部分：① 364 原计划——`lanc fmt` 的 CRLF 输入行为端到端（`tests/fmt.rs` +1）；② **发布失败排查 → 发现并修复 359 自己引入的 Linux 构建破坏**（P0；362/363/364a release 全失败）。

## A. `fmt` CRLF 端到端（`fmt` 6→7；提交 `22d8696`）

- 新测试 `fmt_normalizes_crlf_and_check_reports_it`（`crates/lanc/tests/fmt.rs` +65）：带中文注释 + 乱缩进 + CRLF 文件：
  1. `fmt --check` → exit 1 + stderr「需要格式化」（CRLF 不算已格式化）；
  2. `fmt` → exit 0；字节**无 `\r`**（统一 LF）；中文注释保留；token 序列不变；
  3. 再 `--check` → exit 0；二次 `fmt` 字节不变（幂等）。
- 此前 fmt.rs 只测 LF 输入（含 BOM/续行/词法错），**Windows 编辑器常见 CRLF 未覆盖**；当前代码通过（1.08s，**纯补覆盖、无产品改动**）。
- 验证：`fmt` **7/7**（0.19s）、`cli` 32/32（4.21s）、`bin` 63/63、fmt/clippy 0；无残留；落盘 `22d8696`（`tests/fmt.rs` +65）。

## B. P0 回归：359 漏 `#[cfg(windows)]` → Linux 构建失败（提交 `6ad8b2c`）

### 发现
- 364 轮查 release：362 `d211c84` release `50567626406` → **failure**；363 `706d965` release `50567788129` → **failure**；364a `22d8696` release `50568026741` → **failure**。均 `linux-full (ubuntu)` 失败在 **Build lanc (linux host)**；windows job 被 skip。
- 拉 job 日志：`crates/lanc/src/dap.rs:3561/3576/3602/3606` `error[E0425]/[E0433]: cannot find type PathBuf in this scope`。

### 根因
- **359 轮**（`ba8314e`）为 DAP 断点主源校验新增的 4 个辅助函数 `load_compiled_source` / `parse_compiled_source` / `unescape_dwarf` / `same_source` 只被 Windows `Adapter` 使用，但**漏了 `#[cfg(windows)]`**；`dap.rs` 的 `PathBuf` 只在 `cfg(windows)` 导入 → **Linux 构建失败**（`grep` 定位：`PathBuf` import 在 cfg(windows) 块内）。
- 359–363 的本机验证全在 Windows（`cargo test -p lanc --test dap/cli/...`），**release 的 linux job 是最先暴露处**；358 release（`4d604d8`，早于 359）在 01:57 成功 → 之后 359 起所有 release 的 Linux 构建均失败（360/361 被并发取消、362/363/364a 失败）。

### 修复（`crates/lanc/src/dap.rs`，+8）
- 4 个函数各加 `#[cfg(windows)]`（Linux 上无需存在；Windows 行为不变）。

### 复现与验证
- **本机跨目标复现**（`x86_64-unknown-linux-musl` 目标已装）：`CARGO_TARGET_DIR=C:\tmp\target-linux-check cargo check --target x86_64-unknown-linux-musl -p lanc`
  - 修前：**4 errors**（dap.rs 3561/3576/3602/3606 `PathBuf`；exit 101，与 release 日志逐条一致）；
  - 修后：**Finished，exit 0**。
- Windows 全量：`dap` **101/101**（20.60s）、`cli` **32/32**（3.85s）、`lsp` **4/4**、`fmt` **7/7**、`bin` 63/63、fmt/clippy 0。
- 落盘 `6ad8b2c`（`dap.rs` +8；base `22d8696`；仅 own 1 文件）。
- **CI 复核**：`6ad8b2c` release `50568203442`（created 02:03:27）linux-full 的 **Build lanc (linux host) / Build full package / Sanity（doctor 0 errors + LLVM 23.1.7）全部 success**（此前 362/363/364a 同一 job 失败）→ 修复生效；上传/ windows 段仍在途 → 下轮核 dev-latest 终态。

### 纪律（写入待修/后续轮）
- **改到 `#[cfg(windows)]`/平台相关代码后，必须额外跑 `cargo check --target x86_64-unknown-linux-musl -p lanc`（或改动 crate）** 再加 release 相关验证；Windows 单机全绿 ≠ Linux 可构建。

## C. 主线 / CI / 发布 / 计数

- **主线 R4 已落**（`122c1c6`+`c747555`；R4 门 1540 @`9f91f29`；最终 1542；诊断码 101）；**R5 WIP 进行中（未提交、无锁）**：`KNOWN_PITFALLS.md`、`l-borrow/src/check.rs`、`l-codegen-llvm/src/emit.rs`、`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`l-types/src/lib.rs`、`mainline-40-rounds`、`三环`、新 `closure_owned_capture.rs`（**未触碰**；无新提交）。
- **dev-latest**：`01:57:27Z` 一致（5/5+3/3）= **358 `4d604d8` release success**；362/363/364a release 因上述 Linux 构建破坏 **failure**（dev-latest 未被它们改坏——失败发生在 publish 前）；**`6ad8b2c` release `50568203442` 在途**（Linux 段 success；windows/上传待完）→ 下轮核。
- CI：windows runner 严重积压（多轮 queued/in_progress）；Linux job 快（~90s）→ 后续可用 release linux 段快速验证构建。
- **计数**：**当前 1542**（R4 最终）；358 `cli` 1 + 359 `dap` 1 + 360 `cli` 1 + 361 `cli` 1 + 362 `lsp` 1 + 363 `cli` 1 + 364 `fmt` 1 → **下一门预期 1549**；`dap` **101**、`cli` **32**、`lsp` **4**、`fmt` **7**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布；当前一致态=358）。
- 下一步（365）：核 `6ad8b2c` release / dev-latest 终态（应变为 364 修复版）；取锁回填 364+365；继续待修；观察 R5。
