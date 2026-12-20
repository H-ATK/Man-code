# 待修专项第 381 轮：`lanc test` 列表/过滤/无测试边界（`test_cmd` 24→25）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 381 轮 = 项目 **239/240**（窗口 40/40；goal 39/40）。
> 来源：待修 §3.2 `lanc test` 剩余——203/281 只覆盖**有匹配**的 `--list`/`--filter`；以下边界未覆盖：
> ① `--list --filter` 无匹配（exit 0 + `0 tests`，不报错）与运行态 `--filter` 无匹配（exit 1「没有匹配 `--filter …` 的测试」）语义不同；
> ② `--list` 不编译（语法错文件也能列）；③ 无 `#[test]` 文件/空目录的明确错误；④ `--list` 多文件合并计数。
> 范围：`crates/lanc/tests/test_cmd.rs`（+1 端到端，+93）；不改产品代码；提交 `72bc00f`（基于 `b59114c`）。

## 1. 新增端到端（`test_cmd` 24→**25**）

`lanc_test_list_and_filter_no_match_edges`：
1. `--list --filter zzz t.man` → **exit 0** + `0 tests`、stderr 为空（列表模式无匹配不报错）；
2. `--filter zzz t.man`（运行态）→ **exit 1** +「没有匹配 `--filter zzz` 的测试」；
3. `--list bad.man`（`return` 后缺表达式，语法错）→ **exit 0** + 列出 `broken` + `1 tests`、无 `error[`（`--list` 不编译）；
4. `notest.man`（无 `#[test]`）→ exit 1 +「没有…`#[test]`…函数」；
5. 空目录 → exit 1 +「没有含 `#[test]` 的 `.man`」+「跳过 …」目录提示；
6. `--list t.man bad.man` → exit 0 + 合并 `alpha`/`beta`/`broken` + `3 tests`。

## 2. 验证（快照 `C:\tmp\man-origin-381` = `b59114c`+1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（1.56s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**（既有行为正确；本轮锁边界契约）。
- 全量 `test_cmd` **24→25（7.51s）**；`cli` 36/36（4.39s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `72bc00f`（`tests/test_cmd.rs` +93；仅 own 1 文件；base=`b59114c`）。

## 3. 主线 / 发布（10:57 认证查询）

- **主线 R6 已落/收口**（`27ffe06`+`618f8ce`+`68b5866`；门 1559；最终 1566）；**R7 WIP 进行中（未提交、无锁）**：`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`docs/l2/diagnostics.md`、`设计文档/18-附录：诊断码、属性、关键字、CLI总表.md`、新 `crates/lanc/tests/replace_drop.rs`（**未触碰**；R7 可能新增诊断码 → 下轮核）。
- **dev-latest 中间态**（`02:57:21Z`：linux 已更新；`SHA256SUMS`/win 仍 `02:49:47/44`）= 某 release（`d665a32` 等）上传中；`4555144`（380）release `50572808774` **pending**；`4400075`（379）release cancelled；`d665a32` release `50572141831` **in_progress**；`843ca8d` release success；`b245b9a`/`17ed65a`/`b9a4158` cancelled；`0107cd8` success；362/363/364a failure（历史=359 回归）→ 下轮核终态。
- **计数**：**当前 1566**（R6 最终）；379 `checks` +1 + 380 `lsp` +1 + 381 `test_cmd` +1 → **下一门预期 1569**（=1566+3；R7 另计）；`dap` **102**、`cli` **36**、`lsp` **7**、`fmt` **7**、`checks` **372/1 ignored**、`test_cmd` **25**、`ref_container_borrow` **2**、`closure_owned_capture` **3**、bin 63、`enum_drop` **3**、audit_cap 2、`user_rw_checked` 2；**诊断码 101**（R7 可能新增）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；完成度约 60–65%（D90 主线口径）。
- **收尾**：381 = 窗口 40/40（项目 239/240）；**382 = goal 40/40 = 项目 240/240（额度用尽）** → 收口（索引更新至 342–382、待修/验收/计数/目标完成）。
