# GL-06 D1–D4 前置条件与验收清单（docs-only 准备；2026-12-27；task-144；**D1–D4 未做；等 GL-08；不宣称 GL-06 完成**）

> 角色：并行 AI-1 `docs-delivery`（task-144；夜间窗口；**只 docs；不写 code/dogfood、不堆行、不抢 B13 门、无付费**）。依据：`docs/l7/dogfood-plan.md` §3、`docs/l7/dogfood-report.md`、`docs/l9.5/gl-06-dogfood-d0-2026-12-27.json`、`docs/l9.5/gl-08-platform-contract-plan.md`（只读）。**GL-06 仍未关闭；D1–D4 为阻塞；本文件仅前置/验收清单，不能当作已完成。**

## 0. 当前基线（D0–D0.8；已收口）

- **18 模块 / 91 tests / 5,355 行**（含测试 2,667；代码+注释 ≈2,359；空行 329）；2026-12-27 18:42–18:43 刷新（B10-R9 树 `7d14524a`；lanc 18:33:31；`lanc test` 41.94s；PASS）；纯内存；**不覆盖 B9/B10/B11/B12/B13 语义**；`≥5k` **不等于** GL-06 完成；不再为行数加模块。
- **D0 证据**：`docs/l9.5/gl-06-dogfood-d0-2026-12-27.json`、`gl-06-dogfood-d0-2026-12-22.md`、`docs/l7/dogfood-report.md`。
- **D1–D4 当前状态**：**未做**（文件 I/O、LSP stdio、Win/Linux 双端、性能/内存均未做）；**硬前置 = GL-08**（当前仅 G8-0/G8-3）。

## 1. D1–D4 前置条件与验收（逐项）

| 阶段 | 内容（dogfood-plan） | 前置（硬） | 验收（建议；证据须实测） | 现状/阻塞 | 顺序 |
|---|---|---|---|---|---|
| **D1 骨架** | 文本缓冲 + 文件打开/保存 + 测试 | **GL-08 G8-1 文件 I/O**（`File`/关闭语义；另依赖 GL-04a/GL-11i 的部分边界）；D0 基线 | `lanc build`/`run` 成功；真实 `.man` 打开/保存/重开一致；≥~1k 行（不堆行）；错误路径（不存在/权限/读写失败）有记录；`lanc test` 通过；借用误报/kloc 记录 | **未做**；等 GL-08 G8-1 | GL-08 → D1 |
| **D2 编辑** | 插入/删除/undo/redo + 光标 / 搜索替换/渲染交互（D0.6 已有内存 undo/redo/选区/范围） | D1；GL-08 文件 I/O | 交互 smoke：打开→编辑→undo/redo→保存→重开；搜索替换；≥~2.5k 行；测试通过；错误/边界记录 | **未做**；等 D1 | D1 → D2 |
| **D3 语法** | 词法高亮 + 文件树 + 命令 | D0 + D1；GL-08 文件 I/O | 打开真实 `.man` 文件：高亮/文件树/命令；≥~4k 行；测试；借用误报/kloc | **未做**；等 D1 | D2/D3（依赖 D1） |
| **D4 LSP** | LSP 客户端 + 诊断显示；真实 `lanc lsp` 闭环 | **GL-08 G8-2/G8-3 进程/stdio**；D1/D2/D3 | 真实 `lanc lsp` 启动/initialize/didOpen/diagnostics 显示/关闭；stdio 闭环；Windows **与** Linux 双端；≥~5k 行；测试；性能/内存记录 | **未做**；等 GL-08 G8-2/G8-3 | D1–D3 → D4 |
| **D5 报告** | 指标 + 缺口 + 结论 | D1–D4 | `docs/l7/dogfood-report.md` 最终版；借用误报/kloc、缺库、工具链卡点、性能/内存瓶颈；独立/verify；Lead 签核 | **未做**（当前仅 D0–D0.8 阶段报告） | D4 → D5 → 独立/verify → Lead |

## 2. 可立即准备（docs-only；无需用户；本任务仅清单，不改 code）

1. **D1 前置核查清单**：GL-08 G8-1 落地后需核对的 API/边界（`File` open/read/write/close、错误路径、路径/Unicode、关闭语义）；不假设未实现 API。
2. **D1–D4 验收证据模板**：每阶段 `lanc build/run/test` 结果、真实文件/LSP 交互记录、双端（Win/Linux）结果、借用误报/kloc、缺库/工具链卡点、性能/内存指标、未做项。
3. **双端矩阵**：Windows x64 / Linux x64 环境、构建产物名、路径/换行/编码/进程 stdio 差异；clean VM/真机边界如实标 ENV_BLOCKED。
4. **性能/内存采集口径**：测什么（启动/打开大文件/编辑/搜索/高亮/LSP 往返/常驻内存）、样本规模、重复次数、记录项；**未测前不写通过**。
5. **借用误报/kloc 口径**：B9/B10–B13 规则（当前 D0 仅纯内存、未系统覆盖）；D1–D4 后按 kloc 记录 FP/FN-DIFF/GAP；不混入 B13 轮次结果。
6. **不做的**：不在 GL-08 前写 D1–D4 代码/假接口；不为行数堆模块；不把 D0 写成 GL-06 完成；不改教程/HTML/语言/CI/18 其他。

## 3. 顺序与阻塞

- **硬阻塞**：**GL-08**（G8-0/G8-3 已有；G8-1 文件 I/O → D1；G8-2/G8-3 进程/stdio → D4）；GL-08 未完成 → D1/D4 无法闭环（不能假装绕开）。
- **依赖**：GL-04a/GL-11i（`File`/`Thread` 关闭语义等）；GAP-03 余项（`Vec<String>` 等边界）；不因 D0 已过 5k 而降级。
- **顺序**：GL-08 → D1 → D2/D3 → D4 → D5 报告 → 独立/verify → Lead；双端/性能与 D4 并行准备、实测后记录；**当前 D1–D4 未做、GL-06 未关闭**。
- **不宣称**：D1–D4 完成/GL-06 关闭/Gate-L/1.0；未测不写通过；不抢 B13 门；不代签；不预判 v57；P0 不 waiver；L2；无付费。

## 4. 证据索引

- `docs/l7/dogfood-plan.md`（D1–D4 定义/依赖）；`docs/l7/dogfood-report.md`（D0 阶段收口）；`docs/l9.5/gl-06-dogfood-d0-2026-12-27.json`；`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md`；`docs/l9.5/gl-08-platform-contract-plan.md`；`docs/l9.5/gl-05-06-common-01-night-prep-2026-12-27.md`（§3 GL-06 就绪）；`docs/l9.5/gl-05-06-07-closure-readiness-matrix-2026-12-27.md`（§14）。
