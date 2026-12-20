# 待修专项第 365 轮：LSP 语法错误诊断映射与恢复（`lsp` 4→5）+ 消除 `lsp_sweeps_dead_man_lsp_dirs_on_start` 的 PID 复用 flake（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 365 轮 = 项目 **223/240**（窗口 24/40）。
> 来源：待修 §3.2 LSP + 测试稳健——① 350 只测类型错误（E-TYPE-*）、362 测警告（W-*）；**语法错误**（parser 诊断 E-PARSE-*）的 LSP `range`/`severity` 映射与「修好后恢复」未覆盖；② 365 轮全量 `cli` 首跑出现 `lsp_sweeps_dead_man_lsp_dirs_on_start` FAILED（单跑/重跑 32/32）——**PID 复用 flake**。
> 范围：`crates/lanc/tests/lsp.rs`（+1；提交 `bb0e099`）、`crates/lanc/tests/cli.rs`（测试稳定性修，+6/−12；提交 `91c4ae2`）；不改产品代码。

## A. LSP 语法错误诊断 + 恢复（`lsp` 4→5；`bb0e099`）

`lsp_syntax_error_diagnostic_and_recovery`：
1. `didOpen` 坏源码（`let x = ` 行尾缺表达式）→ 推 **`E-PARSE-EXPR` + `severity:1`**；`range` = `start {line:1,character:12}` → `end {line:2,character:0}`（parser 把「看到换行」记在换行处；**与 `--check --diag-format json` 的 start/end 完全一致**）；
2. `didChange` 修好（`let x: i64 = 1i64`）→ **空诊断**（旧语法错误不残留）；
3. 恢复后 `hover x` → `i64`（错误恢复后语言服务正常）。

**验证**：当前代码 **PASS（0.10s）** → 纯补覆盖、无产品改动、不声称 FAILED；`lsp` **4→5（0.18s）**；`cli` 32/32；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0。

## B. 测试稳定性：`lsp_sweeps_dead_man_lsp_dirs_on_start` PID 复用 flake（`91c4ae2`）

- **现象**：365 轮全量 `cli` 首跑 `31 passed / 1 failed`（`lsp_sweeps_dead_man_lsp_dirs_on_start`，3.77s）；单跑 3/3 通过、重跑全量 32/32 通过。
- **根因**：测试先起 `lanc --version` 拿它**已退出**的 PID 当「死 PID」造 `man_lsp-<pid>` 目录；并行 cli 测试不断新起 `lanc` 进程，**Windows 会立刻复用刚释放的 PID** → `sweep_dead_man_lsp_dirs` 的 `pid_alive` 判「存活」→ 不删 → `!dead_dir.exists()` 偶发失败。
- **修**：改用**高位空闲 PID `2_147_483_640`** 造死目录：Windows `OpenProcess` 失败且 `last_error≠5` → 死；Linux `/proc/<pid>` 不存在 → 死；现实中不会分配（macOS 走「保守视为存活」，本测试不适用 macOS；CI 跑 Windows/Linux）。测试也更快（0.05→0.02s）。
- **验证**：单测 **5/5** 通过；全量 `cli` 连续 **3 次 32/32**（3.69s / 3.80s / 3.68s）；`lsp` 5/5、`bin` 63/63、fmt/clippy 0；无残留。
- 落盘 `91c4ae2`（`tests/cli.rs` +6/−12；仅 own 1 文件；base `bb0e099`）。

## C. 主线 / CI / 发布（10:09 认证查询）

- **主线 R4 已落**（`122c1c6`+`c747555`；R4 门 1540 @`9f91f29`；最终 1542；诊断码 101）；**R5 WIP 进行中（未提交、无锁）**（`KNOWN_PITFALLS.md`、`l-borrow/src/check.rs`、`l-codegen-llvm/src/emit.rs`、`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`l-types/src/lib.rs`、`mainline-40-rounds`、`三环`、新 `closure_owned_capture.rs`；**未触碰**；无新提交）。
- **发布**：`6ad8b2c`（364 P0 修复）release `50568203442`：Linux 段 success 并已上传 → **dev-latest 中间态**（`02:09:44Z`：linux/`SHA256SUMS-linux` 已换 `6ad8b2c` 构建；windows/`SHA256SUMS` 仍 `01:57:27/23`=358）；`6ad8b2c` release 现 `queued`（windows 段排队）；`bb0e099` release `50568686704` pending；362/363/364a release failure（359 回归，364 已修）。
- dev-latest 当前：`updated 02:09:44Z`；3/3=True（linux 新集自洽）；5/5 将因旧 `SHA256SUMS` 仍列 358 linux 哈希而 False（与 362 轮同型中间态）→ 下轮核终态。
- **计数**：**当前 1542**（R4 最终）；358 `cli` 1 + 359 `dap` 1 + 360 `cli` 1 + 361 `cli` 1 + 362 `lsp` 1 + 363 `cli` 1 + 364 `fmt` 1 + 365 `lsp` 1 → **下一门预期 1550**；`dap` **101**、`cli` **32**、`lsp` **5**、`fmt` **7**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布；当前 linux 已换 364 修复版、windows 待换）。
- 下一步（366）：核 `6ad8b2c`/`bb0e099` release 与 dev-latest 终态；取锁回填 365+366；继续待修；观察 R5。
