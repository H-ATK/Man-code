# 待修专项第 357 轮：`target` / `pkg` 多余参数校验（`cli` 27→28）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 357 轮 = 项目 **215/240**（窗口 16/40）。
> 来源：待修 §3.2 CLI/文档——逐子命令探多余参数时发现：
> ① `lanc target add x y` 旧「最后一个赢」→ **静默登记 `y`**（`x` 被丢；用户多写/拼错会把错目标装进去）；
> ② `lanc target add --file <路径> x` 静默忽略 `x`（或 `--file` 优先，不报互斥）；
> ③ `lanc target list x` 静默忽略 `x` 照列；
> ④ `lanc pkg lock a b` / `pkg verify a b` 静默忽略 `b`（先读 `a/mans.toml` 才报错）。
> 范围：`crates/lanc/src/main.rs`（`run_pkg` 多余参数、`run_target` list 参数，+13/−1）、`crates/lanc/src/targets.rs`（add 多 triple/`--file` 互斥，+14/−1）、`crates/lanc/tests/cli.rs`（+1 端到端）；提交 `cbbe128`（基于 `54edb4b`）。

## 1. 修复

- `targets::add`：第二个 positional triple → 「错误：`target add` 一次只登记一个 triple（多给了 `y`）」exit 2（**不登记**）；`--file` 与 `<triple>` 同时给 → 「错误：`target add` 的 `--file <路径>` 与 <triple> 只能给一个」exit 2。
- `run_target` `list`：多余参数 → 「错误：`target list` 不接受参数（多给了 `x`）」exit 2（不打印列表）。
- `run_pkg`：`pkg lock/verify` 多于一个目录 → 「错误：`lanc pkg lock` 只接受一个目录（多给了 `b`）」exit 2（不再先去读目录）。
- 其余行为不变：`target add <triple>`、`target add --file <路径>`、`target remove`（已有单参校验）、`pkg lock/verify [目录]`。

## 2. 新增端到端（`cli` 27→**28**）

`lanc_target_and_pkg_reject_extra_args`（临时 cwd + 临时 `MAN_HOME` 隔离，避免污染真实 targets）：
- `target add x y` → exit 2 + stderr「一次只登记一个 triple」+ 随后 `target list` **不含 `y`**；
- `target add --file missing.tar x` → exit 2 + stderr「只能给一个」；
- `target list x` → exit 2 + stderr「`target list` 不接受参数」+ stdout 空；
- `pkg lock a b`、`pkg verify a b` → exit 2 + stderr「只接受一个目录」且指名 `b`、stdout 空；
- 正常 `target list` → exit 0 + 打印 host。

## 3. 验证（快照 `C:\tmp\man-origin-357` = `54edb4b` + 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`target add x y` 应 exit 2，旧 exit 0 且输出「已登记 target `y`（64 位）」（0.73s）→ 新代码 **PASS（1.05s）**。
- 全量 `cargo test -p lanc --test cli` → **27→28（2.71s）**；`bin` 63/63；fmt/clippy 0；清探针遗留 `lanc-extraargs-*` 与真实 `target y`（探针时误登记的，已 `target remove y`）。
- 落盘 `cbbe128`（`main.rs` +13/−1、`targets.rs` +14/−1、`tests/cli.rs` +76；3 文件 +103/−2；仅 own 3 文件；base=`54edb4b`）。

## 4. 主线 / CI / 发布（09:39 认证查询）

- **主线 R4 进行中**：mainline 09:16:59 取锁（至今 ≥22min，未释放；R1–R3 约 15–16min）；WIP：`KNOWN_PITFALLS.md`、`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、`docs/l2/diagnostics.md`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`规划清单/Man三环Gate清单.md`、`设计文档/08,09,10,17,18`、新 `crates/lanc/tests/move_out_of_ref.rs`（**未触碰**；与我的 3 文件无重叠）；无新提交。
- **dev-latest 一致**（updated `01:33:53Z`：windows 01:33:49、`SHA256SUMS` 01:33:53、linux 01:29:33）= **353 `5d5ded1` release success**（终核）。
- CI：355 `a1f93bf` release in_progress；356 `1153631` release pending；354 `0ce0f58` release cancelled；CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:39 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1533**（R3 最终；R3 门 1531 @`2b04894` + 349 `cli` 1 + 350 `lsp` 1）；351/352/353 各 `cli` +1 + 354 `dap` +1 + 355/356 `lsp` 各 +1 + 357 `cli` +1 → **下一门预期 1540**（=1533+7；主线 R4 另计）；`dap` **100**、`cli` **28**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2、`lsp` **3**。
- 边界：`target add` 仍接受未知 triple 字符串（宽松登记；`target_of` 口径）；`--file a --file b` 仍后者赢（未校验重复选项）；`--version extra`/`--help extra` 仍宽松（顶层请求标志，不收紧）；`new` 仍允许数字开头/大写；LSP 未做 definition/completion/documentSymbol/rename/formatting；§18.8 外部开放项不变。
- 下一步（358）：核 CI/release 与 dev-latest；**取锁**：回填 353+354+355+356+357+358（若 R4 仍持锁顺延并如实记录）；继续待修；观察主线 R4 提交/新待修项。
