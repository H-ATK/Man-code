# GL-05/06/07 证据与缺口清单 + 下一批可交付（task-116；D355 后；2026-12-27；只读/文档批次）

> 角色：并行 AI-1 `docs-delivery`（task-116；只写 docs 范围）。触发：D355（B9 40/40 收口、clean 36/40；P36a/P36c clean、P36b/P36 不 clean；B10 1/40 非 B9；IR-83 OPEN；用户选 C 转 Gate-L 其他关键块；`docs/l9.5/gate-l-other-key-blocks-fast-order-2026-12-27.md`；tasks 113–116）。
> **边界**：本文件是**证据/缺口清单与可交付批次**，不是关闭声明；**不重写教程（v0.3.2/HTML 254,082 冻结）**、不改语言实现/CI、不写 R41+/B10 R2+ 结果；**不宣称 GL-05/06/07 关闭、Gate-L 通过、1.0 完成**；不代签/不预判 v57；P0 不 waiver；L2；无发布。
> 本轮只读复核（2026-12-27；`contract-all.ps1 -CheckOnly` / `contract-bi.ps1 -CheckOnly`；未跑 cargo/CI）与现有证据核对；不重跑 dogfood/HTML。

## 0. 当前状态（D355；只读快照）

- **B9**：40/40 收口；**clean 36/40（R1–R32、R37–R40）**；未 clean 4/40（R33–R36）；P36a clean、P36b 不 clean（R36 树 FN-2 OPEN；R37 修复不追溯）、P36c clean、P36 不 clean；**clean 40/40 不成立**（D355；independent `fded4637` + verify `cfebe195`）。
- **B10**：1/40（R1 `d1ba3023`/回填 `72248415`；A40 族 FIXED；A47 FP；borrow 169/测试 1901/矩阵 110 行）；**B10 非 B9、不入 B9 clean**；B10 R2+ 本文件不写。
- **IR-83 [P0]**：OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83）；Lead 决定暂不关，关闭留到 Gate-L/GAP-03 收口阶段；不新开 IR、不 waiver。
- **Gate-L**：**NOT_PASSED**——GL-04a 部分/GL-04b–f 未做；GL-08 仅 G8-0/G8-3；GL-09 未过；GL-10 未过；**GL-11 a–k 未完成；GL-05/06/07、GL-01、COMMON-01 未完成**；spec_gaps 31/3；P0 GAP-03/07/25 未关闭；GAP-28–31 待做。
- **本阶段顺序（用户 C）**：B9→Gate-L 其他关键块；B10 主线优先 P0 GAP-03/07/25 + GL-04c/04d + GL-11；并行 GL-05/06/07、GL-01/CI/Linux、COMMON-01、GL-09/10/11d 证据。

## 1. GL-05（语言参考手册 + 完整清单 + 零基础教程）：证据/缺口

**已有证据（冻结/复用）**：
- 教程 **v0.3.2**（`76e09be5`）；HTML **254,082 / `6f814e0a…`** @16:32:30；本地归档 27 文件 / 27 MATCH；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- `scripts/manual-verify.ps1`、`scripts/manual-tutorial-check.ps1`、`scripts/manual-qemu-verify.ps1 -FailOnBlocked` 已接入 `scripts/check.ps1` 与 `.github/workflows/ci.yml`（Windows step；QEMU 已接入；R-06/QEMU CI Stage 2 已落）。
- QEMU 证据：`docs/l9.5/gl-05-qemu-verify-2026-12-22.json`（x86_64 TCG；真机/arm64/干净 VM/Linux 仍 ENV_BLOCKED）。
- 手册：`docs/manual/README.md`、14/15/16/17/18；当前状态以 README/18 为准（D355 已同步）。

**缺口（→下一批）**：
1. **参考手册滞后**：B9 R21–R40 借用语义（`&mut` 嵌套聚合按值复制/字段/元素/元组部分移动、路径敏感 may-moved、闭包 env 精确捕获/捕获路径重叠、FnOnce 消费/线性化、`vec_get`/`vec_extend`、`VecExtend` 值传递保守、A40/A47 保守 FP、C23 等）主要只在 README §44 与 18 当前状态；**14/15/16/17 章自 D281/D288 后未随 B9 更新**（14 示例/15 不变量/16 Pure/17 C+3）。需一批参考手册同步（**不改教程/HTML**；`README`/`18` 保持来源）。
2. **教程冻结**：v0.3.2/HTML 254,082 按 Lead 指令冻结；**任何手册改动后 HTML 重建须另行授权**（重建/校验/归档/大小/SHA/27 MATCH）。
3. **真机/跨端**：QEMU 仅 x86_64 TCG；arm64/真机/干净 VM/Linux 仍 ENV_BLOCKED（非文档可解）。
4. **GL-05 关闭条件未满足**：Gate 清单 GL-05 项与 GL-08/GL-11 等联动；本文件不关闭 GL-05。

## 2. GL-06（Dogfood）：证据/缺口

**已有证据**：
- D0–D0.8：`dogfood/editor-core/` **18 模块 / 91 tests / 5,355 行**（测试 2,667；代码+注释 ≈2,359；空行 329）；验证脚本 `dogfood/editor-core/verify.ps1`；证据 `docs/l9.5/gl-06-dogfood-d0-2026-12-24.json`、`…-r16-r19.json`；阶段收口报告 `docs/l7/dogfood-report.md`；计划 `docs/l7/dogfood-plan.md`。
- 最近核对：2026-12-24（r16–r19）；**此后未重跑**（本轮只读核对，不重跑 dogfood）。
- 结论保持：**GL-06 未完成**——D1–D4 等 GL-08；文件 I/O、LSP stdio、Win/Linux 双端闭环、性能/内存未做；**行数过 5k ≠ 完成**。

**缺口（→下一批）**：
1. **证据时效**：D0 证据为 2026-12-24；可在空窗用现有 lanc 重跑 `verify.ps1` 刷新 JSON/行数/测试（只读验证，不改实现；不跑 cargo/check）；**未重跑前不写新数字**。
2. **依赖阻塞**：D1–D4 需 GL-08（文件/进程/线程/时间）；当前不做；不堆行、不新增模块。
3. **B9 借用特性未在 dogfood 覆盖**：D0 为纯内存/低借用代码；B9 R21–R40 规则未在 dogfood 中系统验证（属 GL-08/D1+ 范围）；如需可加最小探针，但不得称 GL-06 完成。
4. **GL-06 关闭条件未满足**：阶段收口报告仍是 D0–D0.8；不写 ≥5k 达标/完成。

## 3. GL-07（契约生成化/单一源）：证据/缺口

**本轮只读复核（2026-12-27；`contract-all.ps1 -CheckOnly`）**：
- `diagnostics: PASS (102 codes, 28 extras, 0 missing)`；`attrs: PASS`；`keywords: PASS`；`cli: PASS`；**`TOTAL: fail=0 warn=1 info=5 -> PASS`**。
- 脚本：`scripts/contract-all.ps1` / `contract-attrs.ps1` / `contract-keywords.ps1` / `contract-cli.ps1` / `contract-bi.ps1`；CI：`check.ps1` + `ci.yml` 已接 `contract-all -CheckOnly`、manual-verify、manual-tutorial-check、manual-qemu-verify（Windows step；R-06/QEMU CI Stage 2）。

**本轮只读复核（2026-12-27；`contract-bi.ps1 -CheckOnly`）**：
- `03 rows=32 ids=1..32 names=85 | 18 §7 ids=32 names=84 | source funcs=126 types=31 forms=3`；03 names covered by source **76/85**；source-missing 9：`Arc, Cell, CStr, c-str, fmt::write, log, MaybeUninit, Rc, RefCell`（planned/未实现/或提取缺口，不写成已实现）。
- `RESULT: 0 fail, 1 warn, 3 info -> PASS`；WARN `names_only_in_03: hashmap_entries`（03 BI 表有、18 §7 无）；INFO `BI-30` 4 cells（缺 1 格）；INFO `source_only_functions` 较长（BI 为 32 项概念索引，非完整函数清单）。
- 历史证据：`gl-07-contract-diff-2026-12-24-c4.*`、`gl-07-bi-contract-2026-12-24-c4.*`、`…-p21b.*`；GL-07 报告 `docs/l9.5/gl-07-contract-review-2026-12-22.md`（0 fail 起）。

**缺口（→下一批）**：
1. **R-11 / hashmap_entries**：03↔18 §7 唯一 WARN；需 Lead 决定补 18 §7 或 03 侧对齐（不改核心）；**本批不改 18**（18 属 Lead/仅特批）。
2. **BI-30 4 格**：03 BI-30 缺 1 格（编号/名称/类别/规则/状态）；需 Lead 授权或列请求。
3. **9 个 source-missing 名称**：`Arc/Cell/CStr/c-str/fmt::write/log/MaybeUninit/Rc/RefCell`——区分“规划/未实现/提取缺口”，不写成已支持；BI 单一源仍人工维护（R-04 只读对照）。
4. **契约证据时效**：C4/P21b 为 2026-12-24；本轮已刷新 `-CheckOnly` 结果（0 fail/1 warn）；如需归档 JSON 需在下一批写 `docs/l9.5/gl-07-*`（不改 CI/脚本）。
5. **生成式对照/CI artifact**：contract-diff/BI 生成式对照仍为批次证据；GL-07 关闭条件未满足。

## 4. 下一批可交付（建议顺序；每批只改必要文件）

| 批 | 内容 | 文件（最小） | 前置/边界 |
|---|---|---|---|
| **B1（本批）** | GL-05/06/07 证据/缺口清单 + 下一批计划 | 本文件 + `gl-05-06-07-common-01-plan-2026-12-22.md` 指针 | 只读复核；不改教程/HTML/核心/CI；不写 R41+ |
| B2 | **GL-05 参考手册同步**（14/15/16/17 章 B9 R21–R40 语义；README/18 为源） | `docs/manual/14/15/16/17` + README/18 小注 | 不改教程/HTML；需 Lead 确认手册范围；不得写未验证；HTML 重建另行授权 |
| B3 | **GL-06 证据刷新**（空窗重跑 `verify.ps1`；D0 行数/测试/耗时；不堆行） | `docs/l9.5/gl-06-*` + `docs/l7/dogfood-report.md` 小注 | 不改实现；依赖 D1–D4/GL-08 不解除；GL-06 仍未完成 |
| B4 | **GL-07 证据刷新/归档**（contract-all/-bi 结果 JSON + 报告；hashmap_entries/BI-30 请求） | `docs/l9.5/gl-07-*` + `parallel-docs-requests` | 不改 18/核心；hashmap_entries 仅列请求待 Lead |
| B5 | **HTML 重建**（仅 Lead 授权后；教程 v0.3.2 不动） | `docs/manual` HTML + 归档/校验 | 当前冻结；不改教程内容；记录大小/SHA/27 MATCH |
| B6 | **GL-05/06/07 关闭就绪证据矩阵**（对照 Gate 清单/GL-08/GL-11 依赖；交 Lead/independent） | 新报告 `docs/l9.5/gl-05-06-07-*` | 不代签；不宣称关闭/Gate-L |

## 5. 请求/待 Lead 决策

- **R-11/hashmap_entries**：18 §7 补 `hashmap_entries` 或 03 侧对齐（本线不改 18；需 Lead 决定/授权）。
- **BI-30 4 格**：03 表缺 1 格（需 Lead 授权/或列请求）。
- **9 source-missing 名称**：归类 planned/未实现/提取缺口（不写成已实现）。
- **B2 手册同步范围**：确认只改 14/15/16/17 + README/18 小注而**不改教程/HTML**；HTML 重建另批。
- **GL-06 重跑窗口**：确认可用现有 lanc 重跑 `verify.ps1`（不跑 cargo/check、不改实现）。
- **GL-07 JSON 归档**：是否将本轮 `-CheckOnly` 结果写入 `docs/l9.5/gl-07-*`（或只在本报告留痕）。

## 6. 证据来源（只读）

- `scripts/contract-all.ps1 -CheckOnly` / `scripts/contract-bi.ps1 -CheckOnly`（2026-12-27 运行；exit 0/PASS；未打印凭据/未改文件）。
- `scripts/check.ps1`、`.github/workflows/ci.yml`（contract-all/manual-verify/manual-tutorial-check/manual-qemu-verify 接入）。
- `docs/l9.5/gl-06-dogfood-d0-2026-12-24*.json`、`docs/l7/dogfood-report.md`、`docs/l7/dogfood-plan.md`、`dogfood/editor-core/verify.ps1`。
- `docs/l9.5/gl-07-contract-review-2026-12-22.md`、`gl-07-*-2026-12-24-c4.*`、`gl-07-*-p21b.*`。
- `docs/manual/README.md`、14–18 章、`docs/l9.5/gl-05-html-archive-2026-12-24.md`、`gl-05-qemu-verify-2026-12-22.json`。
- `规划清单/Man三环Gate清单.md`（GL-05/06/07 未完成；GL-05 参考手册/GL-06 dogfood/GL-07 契约生成）、`status/manifest.json`（D355 当前值）。

**不写/不宣称**：GL-05/06/07 关闭；Gate-L 通过；1.0 完成；≥5k=GL-06 完成；R41+/B10 R2+ 结果；B10 混入 B9 clean；IR-83 关闭；教程/HTML 改动；CI/核心改动；发布/P0 waiver。

## 7. 后续（B6 已交；2026-12-27）

- **B6 关闭就绪证据矩阵**：`docs/l9.5/gl-05-06-07-closure-readiness-matrix-2026-12-27.md`（task-123；逐项对照 Gate/GL-08/GL-11；GL-05/06/07 均未达关闭、0/3 可签核；不宣称关闭/Gate-L/1.0）。
- **B2/B3/B4 已交**：手册 14–17 同步（`ebd1f6fc`）；GL-06 刷新（`e8d4dd6f`；18/91/5,355 PASS 41.94s）；R-11/BI-30/9 names/contract 归档（`40f16c61`；contract-bi 0 fail/0 warn/2 info）。
- **仍未授权/未做**：B5 HTML 重建（暂不授权）；clean VM/真机/GL-08 D1–D4；R-03/contract-bi CI/BI 单一源待 Lead/主线；本报告不关闭 GL-05/06/07。
