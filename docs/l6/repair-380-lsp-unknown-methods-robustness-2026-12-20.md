# 待修专项第 380 轮：LSP 未知方法/畸形帧健壮性（`lsp` 6→7）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 380 轮 = 项目 **238/240**（窗口 39/40；goal 38/40）。
> 来源：待修 §3.2 LSP 协议健壮性——LSP 未实现 `definition`/`completion`/`documentSymbol` 等；编辑器发来**未实现请求**时服务不能崩、也不能静默（客户端会一直等响应）；未知**通知**应忽略；畸形 JSON 帧应被忽略而非破坏会话。此前只有正常路径/功能测试，协议健壮性未覆盖。
> 范围：`crates/lanc/tests/lsp.rs`（+1 端到端，+78）；不改产品代码；提交 `4555144`（基于 `4aa8c12`）。

## 1. 新增端到端（`lsp` 6→**7**）

`lsp_unknown_methods_and_malformed_frames_are_robust`：
1. 未实现请求 `textDocument/definition`（id=2）→ **error `-32601`** + 原 `id` + 点名「不支持的方法」；不回 `result`；
2. 未知通知 `workspace/didChangeConfiguration`（无 id）→ **不回帧**；紧随 `hover`（id=3）仍回 `i64`（服务存活）；
3. **畸形 JSON 帧**（`{this is not json!!`，Content-Length 合法）→ 忽略、不回帧；后续 `inlayHint`（id=4）正常；
4. **缺 `method`** 的请求（带 id=5）→ 同样回 `-32601`（不静默）；
5. `shutdown` 正常。

## 2. 验证（快照 `C:\tmp\man-origin-380` = `4aa8c12`+1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 当前代码 **PASS（1.77s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**（既有协议处理正确：未知请求 `-32601`、通知忽略、坏帧忽略、缺 method 也回错；本轮锁契约）。
- 全量 `lsp` **6→7（0.22s）**；`cli` 36/36（4.43s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；无残留。
- 落盘 `4555144`（`tests/lsp.rs` +78；仅 own 1 文件；base=`4aa8c12`）。

## 3. 主线 / 发布（10:55 认证查询）

- **主线 R6 已落/收口**（`27ffe06`+`618f8ce`+`68b5866`；门 1559；最终 1566）；**R7 WIP 进行中（未提交、无锁）**：`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`docs/l2/diagnostics.md`（**未触碰**；可能新增诊断码 → 下轮核）。
- **dev-latest 一致**（`02:49:47Z`；`SHA256SUMS` 02:49:47、win 02:49:44、linux 02:45:48）= `843ca8d`（374 测试）release success；`d665a32`（378 docs）release `50572141831` **in_progress**；`4400075`（379）release `50572619688` **pending**；`4555144` 将触发；`b245b9a`/`17ed65a`/`b9a4158` release cancelled；`0107cd8` success；362/363/364a failure（历史=359 回归）→ 下轮核终态。
- **计数**：**当前 1566**（R6 最终）；379 `checks` +1 + 380 `lsp` +1 → **下一门预期 1568**（=1566+2；R7 另计）；`dap` **102**、`cli` **36**、`lsp` **7**、`fmt` **7**、`checks` **372/1 ignored**、`ref_container_borrow` **2**、`closure_owned_capture` **3**、`test_cmd` 24、bin 63、`enum_drop` **3**、audit_cap 2、`user_rw_checked` 2；**诊断码 101**（R7 可能新增）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；完成度约 60–65%（D90 主线口径）。
- **收尾计划**：按 goal 轮次头（379=37/40），剩 **380–382 共 3 轮**；goal 40/40 = 项目 **240/240（额度用尽）**；381 为 39/40、382 收口并标记目标完成（诚实说明窗口 342–381 于 381 为 239/240、第 382 轮补满 240）。
- 下一步（381）：核 `d665a32`/`4400075`/`4555144` release 与 dev-latest 终态、R7 动向；取锁回填 380+381；继续待修；382 做窗口/目标收口。
