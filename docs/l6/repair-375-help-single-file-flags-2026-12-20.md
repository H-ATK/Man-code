# 待修专项第 375 轮：顶层 `lanc --help` 补齐单文件编译选项（文档准确性）（`cli` 35→36）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 375 轮 = 项目 **233/240**（窗口 34/40）。
> 来源：待修 §3.2 CLI/help 准确性——顶层 `lanc --help` 只写 `--emit-ir|--emit-mir|--emit-asm`/`-o`/`--run`/`--loop-vec-width`/`--boot-image`/`--freestanding`/`--overflow-checks`；`main.rs` 实际支持的 **`--check`（LSP/CI 常用）**、`--diag-format json|human`、`-g`/`--debug-info`（DAP 前置）、`--target T`、`--hover --at`/`--hints`、`--image-base`、`--param-attrs`、`-O0..-O3|-Os` 均未列出（只能翻源码）。
> 范围：`crates/lanc/src/cli.rs`（`usage_text()` +6）、`crates/lanc/tests/cli.rs`（+1 端到端，+47）；提交 `b9a4158`（基于 `3a05710`）。

## 1. 修复（`cli::usage_text()`）

新增「单文件选项」块（`--help` 与无参数用法同源）：
- `-O0..-O3|-Os`（默认 -O0）；`--target T`（交叉出码）；`--check`（只诊断不产出；有诊断 exit 1）；
- `--diag-format json|human`（机器可读诊断）；`-g / --debug-info`（DWARF 行表，`lanc dap` 前置）；
- `--hover --at <字节偏移>` / `--hints`（LSP 后端，一般不直接调）；
- `--image-base 0x<地址>`（裸机加载地址）；`--param-attrs=on|off`（GAP-02 实验性借用参数属性，默认 off）。

## 2. 新增端到端（`cli` 35→**36**）

`lanc_help_documents_single_file_flags`：`--help` exit 0 且含「单文件选项」+ 9 个选项（`--check`/`--diag-format`/`--debug-info`/`--target`/`--hover`/`--hints`/`--image-base`/`--param-attrs`/`-O0..-O3|-Os`）+ `--check` 语义「只诊断不产出」「有诊断 exit 1」；无参数调用 exit 2 且 stderr 同源含单文件选项。

## 3. 验证（快照 `C:\tmp\man-origin-375` = `3a05710`+2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`顶层 help 应有「单文件选项」块`（0.99s）→ 新代码 **PASS**。
- 全量 `cli` **35→36（4.54s）**；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0。
- 落盘 `b9a4158`（`cli.rs` +6、`cli.rs` 测试 +47；仅 own 2 文件；base=`3a05710`）。

## 4. 主线 / 发布（10:38 认证查询）

- **dev-latest 一致**（`02:38:04Z`；`SHA256SUMS`/win/linux 02:38:03/02:37:58/02:33:23）= **`0107cd8`（370 修复）release `50570095595` completed `success`**（02:38:09）→ dev-latest 前进到 370 修复版（含 370/371/372 修复）。
- `843ca8d`（374 测试）release `50571171985` **queued**；`dfce917`（373 修复）release cancelled（新推送 supersede）；`b9a4158` 将触发；`31108e3` success；362/363/364a failure（历史=359 回归）。
- **主线 D90 已定**（`e878a7d`：1.0/Gate-L 全部功能必须实现、不后置/不省略；完成度约 60–65%）；**R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 进行中（未提交、无锁）**：`l-borrow/src/check.rs`、`l-hir/src/check.rs`、`KNOWN_PITFALLS.md`、`mainline-40-rounds`、`设计文档/10`、`17`、`21`、`22`、新 `crates/lanc/tests/ref_container_borrow.rs`（13.4KB）、新 `gap-03-ref-container-borrow` 证据（**未触碰**；无新提交）。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 + 369 `cli` +1 + 370 `checks` +1 + 371 `checks` +1 + 372 `checks` +2 + 373 `cli` +1 + 374 `lsp` +1 + 375 `cli` +1 → **下一门预期 1563**（=1554+9；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **36**、`lsp` **6**、`fmt` **7**、`closure_owned_capture` **3**、`checks` **369/1 ignored**、`enum_drop` **3**、`test_cmd` 24、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；完成度约 60–65%（D90 主线口径）。
- 下一步（376）：核 `843ca8d`/`b9a4158` release / dev-latest 终态与 R6 动向；取锁回填 375+376；继续待修；观察主线 R6/D90。
