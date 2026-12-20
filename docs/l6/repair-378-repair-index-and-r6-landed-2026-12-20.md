# 待修专项第 378 轮：修复 AI 证据索引（`docs/l6/repair-index-342-381.md`）+ 引用一致性自检 + R6 收口对齐（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 378 轮 = 项目 **236/240**（窗口 37/40）；**纯文档/清单清理**（不改源码/测试，不扰动主线 R6 门）。
> 范围：`docs/l6/repair-index-342-381.md`（新建，36 行索引）、`docs/l7/acceptance-18.8.md` §0.4；提交 `d665a32`（基于 R6 代码 `27ffe06`；R6 收口 `618f8ce`/`68b5866` 已线性接上）。

## 1. 交付：`docs/l6/repair-index-342-381.md`

- 342–377 逐轮索引（36 份证据：轮次 → 文件链接 → 一句话内容；标题取自各文件 H1，自动生成后人工校正摘要）。
- 读法（「旧代码 FAILED → 新 PASS」= 真 bug；「纯补覆盖」= 只加测试、诚实标注）、本窗口成果摘要（真 bug 修复 18 项 / 纯补覆盖+测试稳健 12 项）、窗口计数轨迹、历史缺口说明。
- **引用一致性自检**：待修清单引用 **108** 个 `repair-*.md`、acceptance 引用 **8** 个 → **全部存在、0 断链**；342–377 连续无缺；272/294 为历史窗口未单独建文件（272 已在 `repair-final-audit-2026-12-19.md` 说明）。

## 2. R6 收口（主线；本轮见闻）

- **代码 `27ffe06`**（GAP-03 第四刀：引用装进聚合/容器/字段后的借用跟踪（瘦引用/`&mut`/`&str`/`&dyn`）+ 返回含引用聚合拒绝；9 文件 +624/−66；新 `crates/lanc/tests/ref_container_borrow.rs` **2 测试**）。
- **收口 `618f8ce` + 交接占位回填 `68b5866`**：R6 precheck 241.8s；**官方门 10:28:44–10:38:00：exit 0 / 1559 passed / 0 failed / 6 ignored / 127 行 / 555.2s / QUALITY GATE PASSED / 门后孤儿 0**（conformance 14/14）；P-51（17ed65a：先 `cargo build -p lanc` → bin 63/63、checks 370/1 ignored、cli 36/36、lsp 6/6；377 新测试单跑 1 passed）；**最终 1566** = 门 1559 + 372 checks 2 + 373 cli 1 + 374 lsp 1 + 375 cli 1 + 376 checks 1 + 377 checks 1；**1559 = 门快照基线 1557 + R6 2**。
- **坑（P-63）**：P-51 首轮 `lanc_help_documents_single_file_flags` 假失败——门构建的 `target/debug/lanc.exe` 早于 375 落盘，`cargo test --bin` 未刷新独立 bin；**P-51 前先 `cargo build -p lanc`**（已写入 P-63/HANDOFF/交接）。
- R6 收口明确记录：修复 AI **367–377 已落**（dap 102、cli 36、lsp 6、checks 371/1 ignored、fmt 7；含 370/371/372/377 路径安全/诊断/回归）；新窗口 342–381 进行中（378+ 不碰）。**下一轮 R7**（GAP-03 Box 非 Copy `*b=`/按 arm Drop/FnMut·FnOnce/`*r` replace/下标移出/for 借用；GAP-07 第七刀；GL-11c 剩余；GL-04b 用户泛型；D90 全部进 1.0）尚未开始/无锁。
- **计数对齐**：**当前 1566**（R6 最终；R6 门 1559 + 372–377 的 7 个新测试 = 1566）；378 无新测试 → **下一门预期 1566**（R7 另计）；`dap` **102**、`cli` **36**、`lsp` **6**、`fmt` **7**、`checks` **371/1 ignored**、`ref_container_borrow` **2**、`closure_owned_capture` **3**、`test_cmd` 24、bin 63、`enum_drop` **3**、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**D90**（全部功能必须实现、不后置；完成度约 60–65%）；**Gate-L 未过、无发布**。

## 3. 发布（10:50 认证查询）

- **dev-latest 一致**（`02:49:47Z`；`SHA256SUMS` 02:49:47、win 02:49:44、linux 02:45:48）= **`843ca8d`（374 测试）release `50571171985` completed `success`**（02:49:53）；`b245b9a`/`17ed65a`/`b9a4158` release cancelled（新推送 supersede）；`0107cd8` success；`d665a32`（378 docs）release `50572141831` **queued**；362/363/364a failure（历史=359 回归）。
- 下一步（379）：核 `d665a32`/R6 推送后 release 与 dev-latest 终态、R7 动向；取锁回填 378+379；继续待修（剩 3 轮：379–381；为窗口/目标收尾做准备）。
