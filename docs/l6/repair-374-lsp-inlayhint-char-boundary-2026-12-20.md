# 待修专项第 374 轮：LSP `inlayHint` 字符级 range 边界（start 含 / end 排他）（`lsp` 5→6）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 374 轮 = 项目 **232/240**（窗口 33/40）。
> 来源：待修 §3.2 LSP——355 轮只测了**整行边界**（`2..3`、`2..4`）的 inlayHint range 过滤；355 的字符比较逻辑（`start` 含 / `end` 排他、字符 9/10 边界）没有专门断言。
> 范围：`crates/lanc/tests/lsp.rs`（+1 端到端，+83）；不改产品代码；提交 `843ca8d`（基于 `5f4e7e1`）。

## 1. 新增端到端（`lsp` 5→**6**）

`lsp_inlay_hint_character_boundaries`（源同 355：行 2 `let y` 提示在 **(2,9)**、行 3 `let z` 提示在 **(3,9)**）：
1. 无 range → 2 条，且位置精确 `{"line":2,"character":9}` / `{"line":3,"character":9}`；
2. `start (2,10)`（提示之后）→ 行 2 排除；`end (3,0)` → 行 3 排除 → **空**；
3. `end (2,9)` 排他 → (2,9) 在 end 外 → **空**（字符级排他，非整行）；
4. `start (2,9)` 含 → 命中行 2 **恰 1 条**；
5. `(2,10)..(3,10)` → 只命中行 3 的 (3,9)；
6. `(2,9)..(3,10)` → 两条；
7. `(3,0)..(3,9)` → 空（(3,9) 在 end 排他外）。

## 2. 验证（快照 `C:\tmp\man-origin-374` = `5f4e7e1`+1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（1.33s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**（355 已落字符比较；本轮锁边界语义防回归）。
- 全量 `lsp` **5→6（0.49s）**；`cli` 35/35（8.16s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0。
- 落盘 `843ca8d`（`tests/lsp.rs` +83；仅 own 1 文件；base=`5f4e7e1`）。

## 3. 主线 / 发布（10:35 认证查询）

- **主线 D90 已定**（`e878a7d`：1.0/Gate-L 全部功能必须实现、不后置/不省略；完成度约 60–65%）；**R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 进行中（未提交、无锁）**：`crates/l-borrow/src/check.rs`、`crates/l-hir/src/check.rs`、`KNOWN_PITFALLS.md`、`mainline-40-rounds`、`设计文档/10`、`17`、`21`、`22`、新 `crates/lanc/tests/ref_container_borrow.rs`（13.4KB）、新 `gap-03-ref-container-borrow` 证据（**未触碰**；无新提交）。
- **dev-latest 中间态**（`02:33:23Z`：linux/`SHA256SUMS-linux` 已换 `0107cd8` 构建；windows/`SHA256SUMS` 仍 `02:25:53/49`=31108e3）；`0107cd8` release `50570095595` **in_progress**；`dfce917`（373）release `50570925751` **pending**；`09dda89`/`a2164f8` release cancelled；`31108e3` success；362/363/364a failure（历史=359 回归）→ 下轮核终态。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 + 369 `cli` +1 + 370 `checks` +1 + 371 `checks` +1 + 372 `checks` +2 + 373 `cli` +1 + 374 `lsp` +1 → **下一门预期 1562**（=1554+8；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **35**、`lsp` **6**、`fmt` **7**、`closure_owned_capture` **3**、`checks` **369/1 ignored**、`enum_drop` **3**、`test_cmd` 24、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；完成度约 60–65%（D90 主线口径）。
- 下一步（375）：核 `0107cd8`/`dfce917` release / dev-latest 终态与 R6 动向；取锁回填 374+375；继续待修；观察主线 R6/D90。
