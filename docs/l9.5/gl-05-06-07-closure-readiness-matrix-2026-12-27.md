# GL-05/06/07 关闭就绪证据矩阵（task-123；B6；D357–D368；2026-12-27；只读汇总；不宣称关闭/Gate-L/1.0）

> 角色：并行 AI-1 `docs-delivery`（task-123；只写 docs 范围；≤3 文件）。输入：B2 `ebd1f6fc`、B3 `e8d4dd6f`、B4 `40f16c61`（均已验收：D359/D362/D368）；D355 clean 复核（P36a/P36c clean、P36b/P36 不 clean；B9 40/40、clean 36/40）；D364（B10 R10+ 顺序：GAP-03→GAP-07/GL-04d→GL-04c→GL-11j）；D365/D367（docs/state-only 用 `[skip ci]`；任何可能计费动作先报批）。
> **结论先行**：**GL-05/GL-06/GL-07 均未达关闭；0/3 可签核；Gate-L NOT_PASSED；1.0 未完成**。本文件只做“判据↔证据↔缺口↔阻塞↔顺序”对照；**不关闭/不代签/不重写教程/不改 HTML/不改语言/CI/18 其他**；**不预判 v57**；P0 不 waiver；L2；无发布；不写 B10 R10+ 结果。

## 0. 总览（关闭就绪度）

| 项 | 结论 | 已有证据（最新） | 主要缺口/阻塞 | 关闭顺序 |
|---|---|---|---|---|
| **GL-05 手册+清单+教程** | **未达关闭**（手册/教程/示例资产齐全；但“只读能写代码”未证、教程冻结未含 B9、clean VM/真机/跨端未做、P0 GAP 未闭） | 教程 v0.3.2 `76e09be5`；HTML **254,082/`6f814e0a…`**@16:32:30；归档 27/27；示例 **34/34**、完整块 **11/11**、片段 39（28/28）；14–17 手册 B9 R21–R40 同步（B2）；QEMU x86_64 TCG 8/8；`gl-05-qemu-verify-2026-12-22.json`；不变量 15 章（15.6 B9） | 教程冻结（v0.3.2 未含 B9 语义；HTML B5 未授权）；“只读文档能写代码”无独立验证；clean VM 教程实跑/arm64/真机 ENV_BLOCKED；GAP-03/07/25 P0 未闭；GL-08/GL-11 依赖 | 依赖 GL-04/08/11 + P0 GAP → 教程解冻/HTML 授权 → clean VM/真机 → 独立复核/verify → Lead 签核 |
| **GL-06 Dogfood** | **未达关闭**（D0–D0.8 5,355 行/91 tests PASS；D1–D4 未做） | D0–D0.8：**18 模块/91 tests/5,355 行**（测试 2,667；代码+注释 ≈2,359；空行 329）；2026-12-27 18:42–18:43 刷新 PASS（`lanc test` 41.94s；`gl-06-dogfood-d0-2026-12-27.json`）；阶段报告 `docs/l7/dogfood-report.md` | **D1–D4 等 GL-08**（文件/进程/线程/时间）；文件 I/O、LSP stdio、Win/Linux 双端闭环、性能/内存未做；B9 借用规则未在 dogfood 系统覆盖；≥5k≠完成 | 需 GL-08（G8-0/G8-3 → D1–D4）+ GL-11 借用正确性（B9/B10）→ 补 D1–D4/双端/性能 → 报告 → 独立复核/verify → Lead 签核 |
| **GL-07 契约生成化** | **部分就绪，未达关闭**（contract-all/-bi PASS、CI 已接 contract-all；生成化/单一源/BI CI/R-03 待） | `contract-all -CheckOnly`：**PASS fail=0 warn=1 info=5**（diagnostics 102 codes/28 extras/0 missing；attrs/keywords/cli PASS）；`contract-bi -CheckOnly`：**PASS 0 fail/0 warn/2 info**（03 32 行/85 名；18 §7 85 名；覆盖 76/85；9 source-missing planned）；R-11/BI-30 已处理；归档 `gl-07-*-2026-12-27.*`；CI：contract-all/manual-verify/manual-tutorial-check/QEMU 已接 `check.ps1`+`ci.yml` | WARN=CLI `termcheck` 未写 `--help` usage（R-03；需 CLI 代码或 Lead 接受文档化缺口）；**contract-bi 未进 CI/check.ps1**；BI 单一源仍人工（R-04）；生成式对照/`git diff --exit-code` 自动回写未做（18 Lead-owned）；9 names planned/未实现；GL-07 未关闭 | R-03（CLI）与 contract-bi CI/单一源（Lead/主线决定）→ 生成化/证据复跑 → 独立复核/verify → Lead 签核 |

**共同阻塞**：Gate-L **NOT_PASSED**（GL-11 a–k 未完成；GL-04a 部分/GL-04b–f 未做；GL-08 仅 G8-0/G8-3；GL-09 未过、GL-10 未过；GL-05/06/07、GL-01、COMMON-01 未完成；spec_gaps 31/3；P0 GAP-03/07/25 未关闭；GAP-28–31 待做）；IR-83 **[P0] OPEN**（Lead 决定暂不关，留到 Gate-L/GAP-03 收口阶段并须列明残留）；GAP-35 OPEN；B10 主线进行中（非 B9；GAP-03/GL-11j 顺序）；CI 成本纪律（D365/D367）；教程/HTML 冻结（B5 未授权）。

## 1. GL-05 逐项（对照 Gate 清单判据；判据原文见 `规划清单/Man三环Gate清单.md`）

| # | 判据 | 现状 | 证据位置 | 未完成/阻塞 | 顺序 |
|---|---|---|---|---|---|
| 1 | 只读文档能写代码：语法/类型/布局/失败语义/unsafe/能力/工具链 | **未证**：手册/教程覆盖广，但无“只读文档→可写代码”独立验证；B9 R21–R40 借用语义仅在参考手册 14/15（B2），教程冻结未含 | `docs/manual/README.md` §44；14–18；15 §15.6；`docs/l7/dogfood-report.md`（仅 D0） | 无独立用户试验/教程实跑；clean VM/真机未做；P0 GAP 未闭；教程冻结 | 低（待 GL-04/08/11 + 教程解冻后） |
| 2 | 完整清单：27 关键字、属性、BI-01..32、概念/术语、CLI、诊断码；与源码单一源 | **部分**：27 关键字/属性/CLI/诊断码 **PASS**（102 codes/28 extras/0 missing）；BI 32 条、03/18 §7 names 85；R-11 `hashmap_entries` 已补、BI-30 5 格；**9 names planned/未实现**（Arc/Rc/RefCell/Cell/MaybeUninit/CStr/c-str/fmt::write/log）；BI 单一源人工 | `gl-07-contract-all-2026-12-27.*`；`gl-07-bi-contract-2026-12-27.*`；`gl-07-b4-r11-bi30-classification-2026-12-27.md`；03/18；`docs/l9.5/gl-05-06-07-evidence-gaps-next-batch-2026-12-27.md` | 9 names 后续阶段（BI-11/16/18/19）；R-04 单一源；R-03 termcheck help；生成化回写 | 中（依赖 R-03/BI 单一源决定） |
| 3 | 零基础教程 + 可校验例子 + ✅/⬜ 标注 + HTML | **资产齐、冻结**：v0.3.2 `76e09be5`；HTML 254,082/`6f814e0a…`；归档 27/27；示例 34/34、完整块 11/11、片段 39（28/28）；`-v032` 校验通过 | `docs/manual/00-零基础教程.md`；HTML/归档；教程证据 | **冻结**（B5 HTML 未授权）；B9 语义未进教程；clean VM 教程实跑未做 | 低（待 Lead 授权 B5/解冻） |
| 4 | 教程覆盖：变量…所有权/借用/unsafe/asm/Cap/MMIO/中断/包/工具链/UART | **覆盖但版本冻结**：v0.3.2 覆盖主线语言/工具链；B9 新边界在参考手册（14/15）而非教程 | 教程 v0.3.2；14 §14.9；15 §15.6 | 教程 B9 章节缺失（冻结）；arm64/真机/clean VM ENV_BLOCKED | 低–中（解冻后补 B9 教程章） |
| 5 | 每关键词/内建/概念至少解释+例子 | **部分**：27 关键字/BI 32/诊断码 102 有索引与对照；9 个 planned 名称不写成已实现；user_* 6 名、hashmap_entries 已索引；contract 校验通过 | 03/18 §6/§7；contract 报告；教程/附录 | planned 项（BI-11/16/18/19）；单一源人工；无“全部已实现”声明 | 中（随 9 names 计划） |
| 6 | 第一个 UART 驱动教程（x86 freestanding/QEMU） | **QEMU x86_64 已有并进 CI**；真机/arm64/干净 VM/Linux 仍 ENV_BLOCKED | `gl-05-qemu-verify-2026-12-22.json`；`scripts/manual-qemu-verify.ps1`；`check.ps1`/`ci.yml`；14 示例 | 真机/跨端/clean VM；QEMU≠真机 | 中（GL-08/真机窗口） |
| 7 | 不变量清单 | **已有**：15 章 + 15.6 B9 边界；权威 01/22；GAP-03/07/25 仍 OPEN | `docs/manual/15-不变量清单.md`；01/22 | GAP-03/07/25 未关闭；不变量≠已证明 | 低（随 P0 GAP 收口） |

**GL-05 结论**：资产/索引/对照齐，**关闭需**：教程解冻/HTML 授权（B5）+ B9 教程覆盖 + clean VM/真机窗口 + P0 GAP-03/07/25 收口 + GL-08/GL-11 依赖清除 + 独立复核/verify；**当前不关闭**。

## 2. GL-06 逐项

| # | 判据 | 现状 | 证据位置 | 未完成/阻塞 | 顺序 |
|---|---|---|---|---|---|
| 1 | Man 写 ≥5k 行非平凡程序（编辑器核心：文本缓冲+高亮+文件树+LSP 客户端） | **行数达标但仅 D0–D0.8（纯内存）**：18 模块/91 tests/5,355 行 PASS（2026-12-27 刷新 41.94s）；LSP 仅消息模型（`lsp_msg`/`lsp_session`），无 stdio/闭环 | `dogfood/editor-core/`；`gl-06-dogfood-d0-2026-12-27.json`；`docs/l7/dogfood-report.md`；`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` | D1–D4 等 GL-08；文件 I/O/LSP stdio/双端/性能未做；**≥5k≠完成** | 高（D0 已完成；D1–D4 待 GL-08） |
| 2 | Windows/Linux 上跑通 `lanc` + LSP/DAP + fmt + pkg | **未做**：仅 D0 纯内存 `lanc test`；无文件/进程/线程/时间（GL-08 范围） | `docs/l7/dogfood-plan.md`（D1–D4）；GL-08 现状（仅 G8-0/G8-3） | **GL-08 G8-0/G8-3 → D1–D4**；Windows/Linux 双端；LSP stdio/DAP/fmt/pkg 集成；性能/内存 | 高（依赖 GL-08；GL-08 落后） |
| 3 | 记录借用误报/千行、缺库、工具链卡点、性能瓶颈 | **部分**：D0 F1–F10 路由/报告；D0 借用误报 0（纯内存切片）；工具链卡点已记录；**性能/千行指标/B9 借用规则未覆盖** | `docs/l9.5/gl-06-d0-findings-routing-2026-12-22.md`；`docs/l7/dogfood-report.md` | 性能/内存未测；B9 R21–R40 借用语义未在 dogfood 系统验证；D1–D4 后需重测 | 中（GL-08 后） |

**GL-06 结论**：**D0 阶段收口，GL-06 未完成**；没有任何“GL-06 关闭/≥5k=完成”依据；关闭须 GL-08 落地 + D1–D4 + 双端/性能 + 独立复核；**当前不关闭**。

## 3. GL-07 逐项

| # | 判据 | 现状 | 证据位置 | 未完成/阻塞 | 顺序 |
|---|---|---|---|---|---|
| 1 | `diag.rs::codes::ALL` → 18 章全量清单（脚本） | **PASS**：diagnostics 102 codes/28 extras/0 missing；只读对照 | `gl-07-contract-all-2026-12-27.*`；`scripts/contract-all.ps1` | 28 extras 已分诊（§4.5）；无自动回写（18 Lead-owned） | 低（已就绪） |
| 2 | `KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` → 属性表 | **PASS**（attrs） | 同上 | 无自动回写/生成化 | 低–中 |
| 3 | `--help` → CLI 表 | **PASS + WARN=1**：`termcheck` 已发布但 `--help` 无 usage（R-03；18 §8.1 已标“未写 usage”） | 同上；`docs/l9.5/gl-07-contract-all-2026-12-27.md` §2 | **R-03**：需 CLI 加 help（mainline/Lead）或明确接受文档化缺口；不改 18 其他 | 中（小改 CLI 或 Lead 决定） |
| 4 | CI `git diff --exit-code` | **部分**：`contract-all -CheckOnly`、manual-verify、manual-tutorial-check、QEMU 已接 `check.ps1`+`ci.yml`（R-06/QEMU CI）；**不是**“生成→git diff --exit-code”模式（18 Lead-owned；脚本只读）；**contract-bi 未进 CI**；生成式对照未自动化 | `scripts/check.ps1`；`.github/workflows/ci.yml`；`gl-07-*-2026-12-27.*` | contract-bi CI（mainline/Lead）；BI 单一源（R-04）；生成式对照；18 回写流程 | 中（Lead/主线决定） |
| 5 | 生成式对照/BI 对齐（B4-R3 补记） | **部分**：`contract-bi` **0 fail/0 warn/2 info**；R-11/BI-30 已处理；9 source-missing planned；BI 单一源人工；历史 `gl-07-*-c4/p21b` 证据保留 | `gl-07-bi-contract-2026-12-27.*`；`gl-07-b4-r11-bi30-classification-2026-12-27.md`；`parallel-docs-requests` §78 | 9 names planned/未实现（不写成已支持）；BI 单一源；生成式/CI artifact；GL-07 未关闭 | 中（随 P0/GL-11j） |

**GL-07 结论**：**契约只读对照与 R-11/BI-30 对齐已达成（contract-all/-bi PASS）**；**关闭需**：R-03（termcheck help/接受缺口）+ contract-bi CI/单一源/生成化决定 + 证据复跑 + 独立复核/verify；**当前不关闭**。

## 4. 依赖与顺序（并入 D364/B10 顺序；不写 B10 结果）

1. **P0 与语言核心（最高优先）**：GAP-03/07/25 收口 + GL-04c/04d + GL-11j；B10 主线按 D364（R10+：GAP-03 → GAP-07/GL-04d → GL-04c → GL-11j；B10 非 B9、不混入 B9 clean）。
2. **GL-08**：G8-0/G8-3 → G8-1/2/4/… → D1–D4（GL-06 前置）；GL-08 未完成是 GL-06 的硬阻塞。
3. **GL-11**：a–k 未完成（GL-11j 由 B10 core-first 推进；GAP-25 探针已见 B10-R5/R7）；GL-11 未过 → Gate-L 未过。
4. **GL-05**：教程/HTML 冻结（B5 未授权）→ 解冻后补 B9 教程章 + clean VM/真机窗口 → 独立复核。
5. **GL-06**：D0 已完成；D1–D4 待 GL-08；双端/性能/LSP stdio 待做。
6. **GL-07**：R-03（CLI help）与 contract-bi CI/BI 单一源/生成化由 Lead/主线决定；9 names planned 不阻塞但须如实。
7. **GL-09/10、GL-01、COMMON-01**：并行证据线（verify-release/Lead）；Gate-L 总体收口后统一签核。
8. **Gate-L/1.0**：以上全部 + GL-11/GL-04/GL-08/GL-09/GL-10/GL-01 等完成 + P0 GAP 关闭 + IR-83 关闭决策；**当前 NOT_PASSED；1.0 未完成；无发布**。

## 5. 请求/待 Lead 决策（B6 只列不代做）

- **R-03**：`termcheck` 加 `--help` usage（CLI 代码改动，需主线/Lead）或明确“保持文档化缺口”（18 §8.1 已注）；影响 contract-all WARN=1。
- **contract-bi 进 CI/check.ps1** 与 **BI 单一源（R-04）**：需 Lead/主线决定（docs 不改 CI/脚本）。
- **B5 HTML 重建授权**：当前不授权；授权后重建需记录大小/SHA/27 MATCH。
- **教程解冻/补 B9 章**：当前冻结；是否在 Gate-L 收口前补 B9 借用章需 Lead 决定。
- **clean VM/真机/跨端**：GL-05 UART/教程实跑、GL-06 双端仍受环境/GL-08 限制（QEMU≠真机；ENV_BLOCKED 如实）。
- **Gate 清单旧文**：GL-05 条“v0.2.1/BI-01..25/13 章骨架”为历史文本；本矩阵以当前实测为准；Gate 清单更新归 Lead（本线不改）。
- **IR-83 关闭时机**：Lead 决定留到 Gate-L/GAP-03 收口阶段（须列明残留）；本矩阵不代关。

## 6. 证据索引（只读；2026-12-27 快照）

- GL-05：`docs/manual/README.md` §44/§44.9；`14 §14.9`/`15 §15.6`/`16 §16.6`/`17 §17.12`；教程 v0.3.2；HTML 254,082/`6f814e0a…`；归档 27/27；`gl-05-qemu-verify-2026-12-22.json`；`scripts/manual-verify.ps1`/`manual-tutorial-check.ps1`/`manual-qemu-verify.ps1`；`check.ps1`/`ci.yml`。
- GL-06：`dogfood/editor-core/`；`gl-06-dogfood-d0-2026-12-27.json`；`gl-06-dogfood-d0-2026-12-22.md`（刷新注）；`docs/l7/dogfood-report.md`；`docs/l7/dogfood-plan.md`；`gl-06-d0-findings-routing-2026-12-22.md`。
- GL-07：`gl-07-contract-all-2026-12-27.{json,md}`；`gl-07-bi-contract-2026-12-27.{json,md}`；`gl-07-b4-r11-bi30-classification-2026-12-27.md`；`gl-07-contract-review-2026-12-22.md`；`gl-07-*-2026-12-24-c4/p21b.*`；`parallel-docs-requests` §78；03/18；`scripts/contract-*`。
- 通用：`规划清单/Man三环Gate清单.md`；`status/manifest.json`（当前值）；`docs/l9.5/gate-l-other-key-blocks-fast-order-2026-12-27.md`；`docs/l9.5/gl-05-06-07-evidence-gaps-next-batch-2026-12-27.md`；`docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md` §78/§79。

## 7. 明确不宣称

- **不宣称** GL-05/GL-06/GL-07 关闭；**不宣称** Gate-L 通过/1.0 完成/已发布；**不宣称** clean 40/40、P36 clean、IR-83 关闭；**不宣称** B10 结果/混入 B9 clean；**不宣称** ≥5k=GL-06 完成；**不宣称** 9 source-missing 已支持；**不宣称** 教程/HTML 已更新（冻结）；不代签/不预判 v57；P0 不 waiver；L2。
