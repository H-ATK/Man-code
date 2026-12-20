# 待修专项第 373 轮：单文件命令不再静默「后者赢」（多输入文件一律 exit 2）（`cli` 34→35）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 373 轮 = 项目 **231/240**（窗口 32/40）。
> 来源：待修 §3.2 CLI 吞参数（357/358 同类）——`lanc --check a.man b.man` 旧 **exit 1 且只报 `b.man` 的诊断**（`a.man` 被吞）；`lanc a.man b.man` / `--run` / `--emit-ir` / `--hover` / `--hints`、`doc`、`fmt`、`edit`、`audit unsafe` 同属 last-positional-wins（解析用 `other => source = Some(...)` 静默覆盖）。
> 范围：`crates/lanc/src/main.rs`（+46/−4）、`crates/lanc/tests/cli.rs`（+1 端到端，+84）；提交 `dfce917`（基于 `15e6ea6`）。

## 1. 修复（`main.rs`）

- compile 模式、`doc`、`fmt`、`edit` 的 `other =>` 分支：已有输入再遇 positional →「错误：`<cmd>` 只接受一个输入文件（多给了 `X`；已有 `Y`）」**exit 2**；`audit unsafe` 在 `args.get(2)` 时同类错误 → exit 2。
- 均在**任何读/编译/写之前**拒绝：不产生诊断、不改文件、不生成 `target/doc`；单文件路径不变。

## 2. 新增端到端（`cli` 34→**35**）

`single_file_commands_reject_multiple_inputs`：
- 9 组多输入：`--check a b`、`a b`、`--emit-ir a b`、`--run a b`、`doc a b`、`fmt a b`、`fmt --check a b`、`edit a b`、`audit unsafe a b` → 均 **exit 2** + 「只接受一个输入文件」+ 点名 `b.man` + **无 `error[` 诊断**；`a.man` 内容未改；无 `target/doc`；
- 单文件对照：`--check a.man` → exit 1 + `E-TYPE-MISMATCH`；`--check ok.man` → 0；`audit unsafe ok.man` → 0。

## 3. 验证（快照 `C:\tmp\man-origin-373` = `15e6ea6`+2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`[lanc] ["--check","a.man","b.man"] 多输入应 exit 2：error[E-RESOLVE-UNDEFINED]: 找不到名字 nope`（旧 exit 1，只报 b）；新代码 **PASS（1.15s）**。
- 全量 `cargo test -p lanc --test cli` → **34→35（5.82s）**；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试 cwd。
- 落盘 `dfce917`（`main.rs` +46/−4、`cli.rs` +84；仅 own 2 文件；base=`15e6ea6`）。

## 4. 主线 / 发布（10:32 认证查询）

- **主线 D90 已定**（`e878a7d`：1.0/Gate-L 全部功能必须实现、不后置/不省略；完成度约 60–65%）；**R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 进行中（未提交、无锁）**：`crates/l-borrow/src/check.rs`、`crates/l-hir/src/check.rs`、`KNOWN_PITFALLS.md`、`mainline-40-rounds`、`设计文档/10`、`17`、`21`、`22`、新 `crates/lanc/tests/ref_container_borrow.rs`（13.4KB）、新 `docs/l9.5/gap-03-ref-container-borrow-2026-12-20.md`（**未触碰**；无新提交）。
- **dev-latest 一致**（`02:25:53Z`；5/5+3/3=True）= `31108e3` release `50569240336` success（R5 代码+367 测试构建）；`0107cd8`（370）release `50570095595` **in_progress**（windows 段积压中）；`a2164f8`（371）release **cancelled**（新推送 supersede）；`09dda89`（372）release `50570631586` **pending**；`dfce917` 将触发；362/363/364a failure（历史=359 回归）。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 + 369 `cli` +1 + 370 `checks` +1 + 371 `checks` +1 + 372 `checks` +2 + 373 `cli` +1 → **下一门预期 1561**（=1554+7；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **35**、`lsp` **5**、`fmt` **7**、`closure_owned_capture` **3**、`checks` **369/1 ignored**、`enum_drop` **3**、`test_cmd` 24、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；完成度约 60–65%（D90 主线口径）。
- 下一步（374）：核 `0107cd8`/`09dda89` release / dev-latest 终态与 R6 动向；取锁回填 373+374；继续待修；观察主线 R6/D90。
