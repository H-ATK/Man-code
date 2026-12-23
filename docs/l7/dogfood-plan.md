# Gate-L Dogfood 预演计划（GL-06）

> 状态：🟡 **D0–D0.8 已落地（2026-12-22 二/四/五/六/七期：`dogfood/editor-core/` 纯内存 18 模块 / 91 测试；5,355 行；行数数值已过 5k）；文件 I/O、LSP stdio、Win/Linux 闭环、性能内存未做；阶段收口报告已落盘（`docs/l7/dogfood-report.md`；明确 GL-06 未完成）→ GL-06 未完成**；不再为行数加模块；这是语言出口验收，不是编辑器产品开发。
> **2026-12-23 17:35 恢复同步**：HOLD 解除/清单冻结；**D112/D113 为 Pure 1.0 设计稿（未实现），不属 GL-06/GL-08**；QEMU CI Stage 2 已接（B5-R1）；F-04 带限制关闭（真机/arm64/物理仍 ENV_BLOCKED）；**GL-06 仍未完成、D1/D4 仍等 GL-08**；本轮未重跑 dogfood（D0–D0.8 结果保留）。
> D0 证据：`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` / `.json`；验证：`dogfood\editor-core\verify.ps1`。
> Gate 清单：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man三环Gate清单.md` GL-06。
> 纪律：dogfood 程序只用于验证语言/工具链；不把编辑器产品源码提前写进 `Man编辑器开发`（D72）。

## 0. 2026-12-22 现状、依赖与切片（并行 AI-1 `docs-delivery` 复核）

- **现状（2026-12-23 修订；原“未开始/无代码/无报告”为 2026-12-22 早期记录，已过时）**：D0–D0.8 已落地（`dogfood/editor-core/` 18 模块/91 测试/5,355 行；`lanc test` 91/0；借用误报 0）；**阶段收口报告已落盘 `docs/l7/dogfood-report.md`（明确 GL-06 未完成）**；文件 I/O、LSP stdio、Win/Linux 双端、性能内存未做（D1/D4 等 GL-08）；**GL-06 未完成，不得把 D0–D0.8 当作 GL-06 完成**；不再为行数加模块。
- **关键依赖（实测/文档）**：
  - **GL-08 host std**（文件/进程/环境/线程/时间/Unicode/stdio）**全 ⬜**（`docs/l9.5/gl-08-platform-contract-plan.md`：G8-1 文件/进程/环境/文本才排第一批；`File`/`Thread` 关闭语义还依赖 GL-04a/GL-11i）。**没有文件 I/O，D1 的“打开/保存”与 D4 的“LSP stdio 客户端”无法闭环**——这是 GL-06 的硬前置，不能假装绕开。
  - **GL-11c 完整 std/async/TLS/threads** 🟡；`String`/`Vec`/`HashMap<i64,i64>`/`Box` 当前是子集；`Vec<String>` 非 Copy 元素/下标、`for` owned 元素等仍有限制（GAP-03 余项）。
  - **用户泛型（GL-04b）**未实现；D0 数据结构需用具体类型/内建容器，不能依赖泛型抽象。
  - 可用的：`lanc test`（`#[test]` + `assert*`；示例 `docs/manual/examples/16-tests.man` 实测 2 passed）、`lanc --check/--run`、`lanc audit unsafe`、`fmt`/`doc`/`pkg lock|verify` 等宿主工具链。
- **可先行的切片 D0（纯内存，不依赖 GL-08）**：文本/行模型（插入/删除/undo 的内存表示）、词法级高亮（关键字/注释/字符串/数字）、文件树模型（内存树，不扫盘）、命令表/快捷键、LSP 消息的纯内存协议模型（**不接 stdio**）；每个模块用 `lanc test` 验证。
  - **D0 已落地（二期 2026-12-22）**：`text_buffer`（5 测试）、`highlight`（6）、`file_tree`（4）、`command`（3）、`lsp_msg`（5）= **23 测试，`lanc test` 23 passed / 0 failed**；1,114 行；证据 `docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` / `.json`；`dogfood/editor-core/README.md`。
  - **D0.5 已落地（四期 2026-12-22，17:2x 实测）**：新增 `selection`（选区/光标，5 测试）、`search`（行搜索，5）、`command_history`（命令历史/前缀匹配，5）；`file_tree` +2（可见行/expand_all）、`lsp_msg` +2（Content-Type 帧/body 查询）= **8 模块 / 42 测试，`lanc test` 42 passed / 0 failed**（53.76s）；**2,287 行**（测试 1,197 / 代码+注释 ~935 / 空行 155）；证据同文件（已更新；`git_head=d965d547`）。**仍远未达 ≥5k 行/GL-06**。
  - **D0.6 已落地（五期 2026-12-22，18:0x 实测）**：新增 `undo_redo`（多级 undo/redo，5 测试）、`range_edit`（整行范围编辑，5）、`json_scan`（JSON 子集校验/根类型，5）、`dispatch`（LSP/消息分派，4）= **12 模块 / 61 测试，`lanc test` 61 passed / 0 failed**（28.42s）；**3,464 行**（测试 1,757 / 代码+注释 ~1,484 / 空行 223）；证据同文件（已更新；`git_head=6b40e066`）。**仍远未达 ≥5k 行/GL-06**。
  - **D0.7 已落地（六期 2026-12-22，18:1x 实测）**：新增 `search_replace`（单行查找替换，5 测试）、`command_palette`（命令面板过滤/排序，5）、`lsp_session`（LSP 会话状态机+pending 表，5）、`outline`（顶层符号大纲，5）= **16 模块 / 81 测试，`lanc test` 81 passed / 0 failed**（20.42s）；**4,631 行**（测试 2,364 / 代码+注释 ~1,973 / 空行 294）；证据同文件（已更新；`git_head=c79e4db3`）。**仍差约 369 行达 5k 且缺文件/LSP/双端闭环——不为凑行数继续堆模块**；新增 F8（开区间切片 `s[i..]` 解析报错，需显式终点）。
  - **D0.8 已落地（七期 2026-12-22，18:5x 实测）**：新增 `multi_cursor`（多光标，5 测试）、`path_util`（纯字符串路径，5）= **18 模块 / 91 测试，`lanc test` 91 passed / 0 failed**（21.38s）；**5,355 行**（测试 2,667 / 代码+注释 ~2,359 / 空行 329）；**行数数值已过 5k 但 GL-06 未完成**（缺文件/LSP/双端/报告）；证据同文件（`git_head=3879f705`）；D0.8 无新语言边界；不为凑数加模块。
  - D0/D0.5/D0.6/D0.7/D0.8 发现 F1–F5/F8（`&str` 字段结构体不能返回、`Vec<String>` 非 Copy 不可读、Vec 内建 place 写法、开区间切片解析等）+ F6/F7 正面证据（纯值结构体可返回、`Vec<i64>` 可返回、`Vec<&str>` 可 get、自递归/`&str` 字段可变结构体可用）见 evidence §4、requests R-10 与 `gl-06-d0-findings-routing-2026-12-22.md`；未改核心/测试。F9/F10 为 GL-05 教程片段检查的文档发现（已修教程）。
- **重排阶段**（以依赖为准；不写工期）：

| 阶段 | 内容 | 前置 | 出口 |
|---|---|---|---|
| **D0**（新） | 纯内存核心：行缓冲/undo、词法高亮、文件树模型、命令表、LSP 消息模型；**D0.5**：选区/光标、行搜索、命令历史/前缀、可见行、typed 帧/body 查询；**D0.6**：多级 undo/redo、整行范围编辑、JSON 子集校验、消息分派表；**D0.7**：单行查找替换、命令面板过滤/排序、LSP 会话状态机+pending 表、顶层符号大纲；**D0.8**：多光标、纯字符串路径工具 | 无（只依赖当前语言子集；`lanc test`） | `dogfood/editor-core/` 可跑测试；D0–D0.8 18 模块/91 测试/5,355 行；行数/借用误报/缺库记录；**行数过 5k 但 GL-06 未完成** |
| D1 骨架 | 文本缓冲 + 文件打开/保存 + 测试 | **GL-08 G8-1 文件 I/O** | 1k 行；`lanc build`/`run` |
| D2 编辑 | 字符级编辑/搜索替换 + 真实渲染/光标交互（D0.6 已有内存多级 undo/redo、选区/范围/JSON/分派切片） | D1 | 2.5k 行；交互 smoke |
| D3 语法 | 词法高亮 + 文件树 + 命令 | D0 + D1 | 4k 行；打开真实 `.man` 文件 |
| D4 LSP | LSP 客户端 + 诊断显示 | **GL-08 G8-2/3 进程/stdio** | 5k 行；真实 `lanc lsp` 闭环 |
| D5 报告 | 指标 + 缺口 + 结论 | D1–D4 | Gate-L 证据 `docs/l7/dogfood-report.md`；**阶段收口已落盘（D0–D0.8；明确未完成）；最终版待 D1–D4** |

- **否决**：不写 Rust/TS/Python 运行时替代 Man；不复制编辑器产品代码；不把“能跑内存测试”写成“文件/LSP 已通”；不把计划/行数估算写成已完成。
- **请求**：GL-08 host std 排期（文件/进程/stdio）是 GL-06 的解锁条件；见 `docs/l9.5/parallel-docs-requests-2026-12-22.md` R-09。
- **2026-12-23 17:35 同步**：HOLD 解除/清单冻结；**D112/D113（Pure 默认应用/桌面外壳）为 1.0 设计稿、未实现，不属 GL-06/GL-08**，不改变本计划；QEMU CI Stage 2 已接（B5-R1；与 GL-06 无关）；F-04 带限制关闭（clean Win11/Linux VM/Fedora 43/Rocky 10；真机/arm64/物理仍 ENV_BLOCKED）；**GL-06 仍按 D0–D0.8 阶段收口，D1–D4 等 GL-08，未完成**；未重跑 dogfood。

## 1. 目标

在 Gate-L 前，用 Man 写一个 **≥5,000 行非平凡程序**，证明语言能支撑编辑器级工作负载，而不是只跑玩具例子。

建议题目：**Man 编辑器核心原型**，只做语言验证所需的最小集：

- 文本缓冲（按行/rope 均可，必须支持插入/删除/undo）；
- 语法高亮（词法级，至少关键字/注释/字符串）；
- 文件树（目录扫描 + 打开/保存）；
- LSP 客户端（stdio JSON-RPC，initialize/didOpen/didChange/publishDiagnostics）；
- 命令面板/快捷键；
- 用 `lanc` 构建，用 `lanc fmt`/`pkg`/`lsp`/`dap` 工具链。

## 2. 代码位置

```text
Man语言开发/dogfood/editor-core/   # 仅语言验证，不是产品
```

规则：

- 不复制 `Man编辑器开发` 代码；不把 dogfood 当编辑器交付；
- 不依赖 Rust/TS/Python 运行时（构建脚本可用宿主语言）；
- 每个模块有测试；总量 ≥5k 行（可用 `cloc`/`tokei` 统计，排除生成代码）。

## 3. 阶段

| 阶段 | 内容 | 出口 |
|---|---|---|
| D1 骨架 | 文本缓冲 + 文件打开/保存 + 测试 | 1k 行；`lanc build`/`run` |
| D2 编辑 | 插入/删除/undo/redo + 光标 | 2.5k 行；交互 smoke |
| D3 语法 | 词法高亮 + 文件树 + 命令 | 4k 行；打开真实 `.man` 文件 |
| D4 LSP | LSP 客户端 + 诊断显示 | 5k 行；真实 `lanc lsp` 闭环 |
| D5 报告 | 指标 + 缺口 + 结论 | Gate-L 证据 |

## 4. 必须记录的指标

- 代码行数（总/测试/非生成）；
- 借用检查误报：每千行次数 + 最小复现；
- 缺失标准库/语言能力：按 GL-04 分类登记；
- 编译时间（冷/热）、产物大小；
- 运行时性能：打开 1 万行文件、输入延迟、内存；
- 工具链卡点：fmt/pkg/LSP/DAP/doctor；
- 崩溃/错值/UB：必须为 0；有则 P0。

## 5. Gate-L 判定

> **当前判定（2026-12-22，D0–D0.8 阶段收口）：GL-06 未完成 / Gate-L 不能标过。** 详见 `docs/l7/dogfood-report.md`（阶段收口报告；明确未完成）。
> 行数数值 5,355 已过 5k，但**行数过 5k ≠ GL-06 完成**：缺文件 I/O、LSP stdio、Win/Linux 双端、性能内存、DAP/fmt/pkg、最终报告。

- [ ] ≥5,000 行，非玩具；——**行数数值已达（5,355）；整项未达**（仅纯内存切片，无可运行编辑器/文件/LSP）
- [ ] Windows + Linux 至少各跑通一次；——本阶段仅 Windows `lanc test`；Linux 未跑
- [ ] 真实打开/编辑/保存 `.man` 文件；——未做（GL-08 G8-1 阻塞）
- [ ] LSP 诊断闭环；DAP 至少行断点（Windows x64 可）；——未做（GL-08 G8-2/3 阻塞；DAP 未做）
- [ ] 借用误报有量化，不是“感觉还行”；——**已量化：0/5,355 行**（未发现；边界见 F1–F10）
- [ ] 缺口清单回流到 GL-04/GL-05；——**已回流**：F1/F2/F4/F8/F10→GAP-33（22 L74）、F3→GL-04f、F5→文档化、F6/F7 正面、F9/F10 教程已修
- [x] 报告落盘 `docs/l7/dogfood-report.md`。——**D0–D0.8 阶段收口报告已落盘**（明确 GL-06 未完成）；**最终版待 D1–D4**；不得据此标 Gate-L 通过

## 6. 失败处理

- 语言缺能力 → 回 GL-04/GL-05，不硬写 workaround；
- 工具链坏 → 修工具链，不绕过；
- 性能不达标 → 记录基准，不阻塞 Gate-L 除非触发 1.0 门；
- dogfood 失败不等于项目失败，但 **Gate-L 不能标过**。
