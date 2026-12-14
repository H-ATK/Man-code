# 05 Man 实现策略与 bootstrap 迁移

> 范围：把 HC-02（最终用 Man 写核心+UI）与 HC-10（缺能力就停）落成**可执行策略**：E0 起编辑器全部用 Man、`bootstrap/` 仅允许 mock/probe/夹具/benchmark、E0–E5 各阶段的语言落点、Man 版本依赖矩阵、编辑器项目内的 Man 编码规范、事件循环/UI 回调形态、平台适配层、`bootstrap/` 迁移与 E5 删除检查、FFI 边界。
> **路线收口（2026-12-14）**：B 期（Tauri/WebView/Rust 壳）已由 D72 取消，只作历史记录；**Gate-L 通过后 E0 起编辑器全部用 Man**；`bootstrap/` 只允许 mock server（LSP/DAP/CLI）、协议探针、测试夹具、一次性 benchmark，**不允许 UI/文本/索引/协议客户端等产品路径**；E5 终态 `bootstrap/` 为空。**本文件 2026-12-14 收口。**
> **事实基线**：编辑器仓库 `Man编辑器开发` 只有 `AGENTS.md`（无源码、无 `bootstrap/`）；`man-ui` 尚无源码（U1/U2 未开工，core 必须 portable/no_std，host backend 需 GL-08）。语言侧 Gate-L **未过**、1.0 **未发布**，能力状态**以 `status/manifest.json` + 语言文档 14/17/18/21/22 章为准（校准日 2026-12-14）**；本章不手写 HEAD/测试数/诊断码。
> 本章所有"目标形态"代码为**设计形态，不是现状**；Man 侧编辑器实现全部 ⬜。语言能力逐段标注并只在引用处写状态。
> 语言侧事实只引用、不复制：13 章 §13.3.5（RAII/无 GC/Drop 现状）、§13.3.9（L8/L9 契约）、§13.4.1（core/alloc/std 分层）、§13.3.10/§13.4.6（C ABI）；12 章 §12.3.4（ABI 与符号）；10 章 §3.7/§3.8（域/unsafe 审计）；**22 章 GAP-01..20（缺口唯一出口）**；**23 章（并发/内存模型）、24 章（平台契约/host std）**；18 章 §5（属性表）；19 章 §2.3（D33/D34 定案）。
> 标记：`✅` 已实现且有证据（仅语言侧）/ `🟡` 部分 / `⬜` 未实现 / `⚠️` 未核实或冲突；能力状态不手写，随校准日引用 status。
> 编号：决策引用 22 章 `ED-##`（本章新增建议标"建议值，待 22 章登记"）；本章自有条目用 `EOQ-05-*`/`ET-05-*`（章前缀，18/22 章合并去重）。

## 1. 本章范围

### 1.1 本章管什么

1. **实现语言契约的逐层落地**：每层最终是 Man、允许的临时实现、依据（源文档 §0.1 的展开）。
2. **顺序**：E0 起全部 Man；`bootstrap/` 仅 mock/probe/夹具/benchmark；`E5` 的硬前置是什么；明确"不允许只换 UI、核心仍 Rust/TS"，也**不允许 E0–E4 先用 Tauri/Rust 做产品壳**。
3. **Man 版本依赖矩阵**：编辑器用到的每项语言能力 → 语言阶段（L8/L9/L5-format/U1/U2）→ **语言侧现状** → 缺它时停在哪、登记到 21 章。
4. **Man 编码规范**（编辑器项目内，可评审、可扫描）：无 GC/RAII、错误处理、命名与文件布局、unsafe 规则、热路径无隐式分配、`#[no_alloc]`（语言侧已实现，可直接用）。
5. **事件循环/UI 回调**：`Msg` 枚举/命令表（主形态，可测试）；闭包/函数指针/`&dyn`（L9 核心已收口）只用于 UI 边界；插件调用**跨进程**、不在 UI 线程阻塞。
6. **平台适配层**：`platform/`（窗口/输入/文件/终端/进程）抽象（trait 已可用；无用户泛型 GAP-05，用具体类型 + `&dyn`）、Windows/Linux 两套 backend、UI 走 man-ui host backend（需 GL-08）。
7. **bootstrap 迁移清单**：允许范围、`bootstrap/` 隔离、接口契约、E5 删除检查（交付说明要求）、迁移步骤与验收。
8. **FFI 边界**（若必须）：C ABI、`unsafe` 理由、所有权规则、**不可跨越边界传 Man 内部类型**。
9. **验收脚本**：依赖扫描（仓库内不得出现编译器 crate）、`bootstrap/` 文件清单、E5 后"无 Rust/TS 核心残留、无 WebView 残留"。

### 1.2 本章不管什么

| 不管的事 | 归属 |
|---|---|
| 分层/进程模型/线程模型本身 | 03 章 |
| LSP/DAP/CLI 帧、版本协商、超时/重启 | 04 章 |
| UI 控件/布局/主题细节 | 06/07 章 |
| 文本引擎算法（rope/undo/多光标） | 08 章 |
| 安装包内容与 `man-ide doctor` 检查项 | 16 章 |
| 语言语义/类型系统/借用规则 | 语言文档 01–19 章 |
| man-ui 的内部实现 | `Man语言ui库\`（U1/U2，编辑器只依赖发布物） |

### 1.3 读者与前置

- 读者：接手写 `man-ide` 的第一位实现者、评审、语言侧契约对接人、交付说明审阅者。
- 前置：03 章（架构）、04 章（IPC）；语言文档 17 章 §3.4.3（E0–E5）、13 章 §13.4.1、05 章 §3.7/§3.12；源文档 §0.1/§0.2/§14。

### 1.4 成功判据

| # | 判据 | 验证 |
|---:|---|---|
| 1 | 交付说明能逐文件回答"这是 Man / 这是 `bootstrap/` / 这是脚本" | 评审 + §4.1 清单 |
| 2 | E5 后 `bootstrap/` 为空（测试夹具在 `tests/`/`scripts/`）、发布包无 Rust/TS/WebView 核心 | ET-05-04/05 + `scripts\check-bootstrap.ps1` |
| 3 | 仓库（任何阶段）都不出现编译器 crate 依赖 | ET-05-01/02 |
| 4 | 每个语言能力缺口都有一条登记（21 章）而不是"绕过" | §3.4 矩阵 + 21 章核对 |
| 5 | 编辑器 Man 核心零 `unsafe`（FFI 例外需理由 + 审计） | `lanc audit unsafe`（14 章 §3.8.3）+ ET-05-06 |

## 2. 硬约束映射

| 约束 | 本章落点 | 检查方式 |
|---|---|---|
| **HC-02** 最终 Man 写核心+UI | §3.1（逐层契约）、§3.2（顺序）、§3.3（E0–E5）、§3.8（迁移/E5 删除） | ET-05-04：文件清单 + 源码扫描 |
| **HC-10** 缺能力就停 | §3.4（依赖矩阵）、§3.8.6（停下流程） | 矩阵每行必须有"缺它时停在哪" |
| **HC-03** UI 用 man-ui | §3.7（平台/UI 边界：编辑器不写 `ui/`） | 仓库扫描：无 `ui/` 源码副本（ET-05-03） |
| **HC-01** 编译器不绑定 | §3.8.2（bootstrap 也不许引编译器 crate）、§4.1 | ET-05-01/02（与 04 章 C1–C6 共用） |
| **HC-09** 源码边界 | §3.5.3（仓库布局）、§3.8.1（`bootstrap/` 只在 man-ide 内） | 依赖路径扫描 |
| **HC-12** 不做 Electron | §3.3（E0 起无 Tauri/WebView 产品路径）、§3.8.4（E5 检查含 WebView/Man-only） | ET-05-05 |
| **HC-11** 无遥测 | §3.5（编码规范：日志本地） | 04 章 §3.4.5 |
| **HC-06/07** 不做编辑器侧分析 | §3.5.2（错误处理不背语言语义）、§3.4（能力矩阵不含类型推断） | 代码评审 |

**本章硬规则**：

- **MP-1（P0）**：E0 起编辑器**产品路径全部 Man**（文本引擎/项目模型/索引/LSP/DAP/CLI 客户端/命令系统/插件宿主/UI）；只换 UI 不满足（源文档 §0.1/§6）。
- **MP-2（P0）**：`bootstrap/` **只允许** mock server（LSP/DAP/CLI）、协议探针、测试夹具、一次性 benchmark；**出现 UI/文本/索引/协议客户端等产品代码 = Gate-E 失败**。B 期（Tauri/WebView/Rust 壳）已取消，只作历史记录。
- **MP-3（P1）**：编辑器 Man 核心零 `unsafe`；FFI 例外必须带 `#[unsafe(reason = "...")]` 并通过 `lanc audit unsafe`。
- **MP-4（P1）**：不许为了绕过语言缺口换语言、换实现、内嵌脚本引擎（HC-10；源文档 §0.1）。
- **MP-5（P1）**：不许跨越 FFI/IPC 边界传 Man 内部类型（§3.9）。
- **MP-6（P0，路线收口）**：24 章、05/06/20/README/01 章**只允许一种路线说法**：E0 全 Man、bootstrap 仅 mock/probe/夹具/benchmark、Tauri 只历史；任何"E0 用 Tauri/WebView"的许可都不存在。

## 3. 规范正文

### 3.1 实现语言契约（逐层展开源文档 §0.1）

> **路线收口（2026-12-14）**：E0 起每一行都是 **Man 产品实现**；`bootstrap/` 列只允许 **mock server / 协议探针 / 测试夹具 / 一次性 benchmark**，不允许出现该行的产品实现（UI、文本引擎、索引、协议客户端都不行）。Tauri/WebView/Rust 壳**不是产品路径**，B 期已取消。
> "状态"列指**编辑器仓库实现状态**（全部 ⬜，无源码）；语言能力依赖见 §3.4，不在此手写语言现状。

| 部分 | 最终实现 | `bootstrap/` 允许的临时物（仅测试/协议验证） | 状态 | 依据 |
|---|---|---|---|---|
| 文本引擎（rope/piece table/undo/多光标） | **Man** | 无（只用黄金样例/mock 夹具做对拍，不写第二份文本引擎） | ⬜ | 源文档 §0.1、§3 |
| 项目模型（`mans.toml`/workspace/targets/run configs） | **Man** | 测试夹具（只读样例工程，不成产品路径） | ⬜ | 同上 |
| 索引（符号/引用/`.mans` 签名/调用图） | **Man** | 无（夹具可提供输入数据） | ⬜ | 同上 |
| LSP 客户端 | **Man** | mock LSP server + 一次性协议探针（验证帧/握手）；**不写 Rust 客户端** | ⬜ | 同上 + 04 章 |
| DAP 客户端 | **Man** | mock DAP server + 一次性协议探针 | ⬜ | 同上 |
| CLI 客户端（build/run/fmt/pkg/doc…，以语言侧 CLI 为准） | **Man** | 一次性协议探针（退出码/JSON/输出解析） | ⬜ | 同上 |
| 命令/快捷键/设置/会话 | **Man** | 无 | ⬜ | 同上 |
| 插件宿主 + 插件 API | **Man** | 无（早期不做插件市场） | ⬜ | 源文档 §8 |
| UI（窗口/布局/控件/文本渲染） | **Man + man-ui** | 无（**不允许 Tauri/WebView 引导壳**） | ⬜ | HC-03、源文档 §5 |
| TUI 编辑器（可选交付形态） | **Man** | 一次性 benchmark | ⬜ | 源文档 §0.1 |
| 构建/测试/发布脚本 | 宿主语言可（PowerShell/Python/Shell） | — | ⬜ | 源文档 §0.1 明确允许 |
| 编译器/LSP/DAP | 独立进程，语言不限 | — | ✅ `lanc lsp`（以 status 为准） | 但**不链接进编辑器**（HC-01） |

**三条判据（评审可直接问）**：

1. 这个文件删掉 `bootstrap/` 目录还能不能构建？不能 → 它是核心，必须在 Man 侧。
2. 这个功能有没有"只有 bootstrap 版本"的用户路径？有 → 违反 MP-2。
3. 这个依赖是不是编译器/系统的源码或 crate？是 → 违反 HC-01/HC-09。

### 3.2 实现顺序与 bootstrap 的允许范围

> **E0 起没有"先 bootstrap 再 Man"的阶段**：所有产品路径直接写 Man；`bootstrap/` 只用于**协议验证与测试**（mock server、协议探针、夹具、一次性 benchmark）。

**先 Man 化（按依赖顺序，从"最不依赖 UI 与未落地语言能力"开始）**：

| 顺序 | 层/模块 | 为什么先 | 语言前置（以 status + 语言 14/17/21/22 章为准） |
|---:|---|---|---|
| 1 | 协议客户端骨架（`ipc`/`procman`/`lsp`/`cli`） | 只依赖进程/IO/JSON；mock server 可独立于语言侧先写 | L8 核心（`String`/`Vec`/`Result`/`?`）🟡 已落地；**进程/文件 host std = GAP-20** |
| 2 | 文本引擎 + 编辑事务 | 纯内存算法，可用黄金样例与属性测试验证 | L8 核心（`Vec`/`String`/切片/`Result`/`?`）🟡 已落地；allocator/`Region` = GAP-20 |
| 3 | 项目模型 + 索引 | 依赖文件系统与切片/arena | L8 核心 + 文件 API/`PlatformSpec` = GAP-20；`HashMap` 未做（用 arena/有序表） |
| 4 | 命令/设置/会话 | 依赖 1–3 | L8 核心 + 用户泛型 GAP-05（可用具体类型规避） |
| 5 | UI（man-ui host backend） | 依赖 U1/U2 + host backend；**最后**做（UI 最贵、最易返工） | U1/U2 + **GL-08**（24 章 host std/FFI/原生链接） |
| 6 | 插件宿主 | 依赖协议与权限模型，最后 | L8/L9 核心 + 插件协议冻结 |

**`bootstrap/` 允许的事（仅用于协议验证/测试，不是产品路径）**：

| 允许的事 | 目的 | 结束条件 |
|---|---|---|
| mock LSP/DAP/CLI server | 给 Man 客户端做协议对拍、黄金帧 | 可保留到 E5 后放 `tests/`/`scripts/`（测试基础设施不算核心） |
| 一次性协议探针 | 实测 `lanc` 的 CLI/LSP/DAP 行为，生成**契约快照**（21 章机制） | 用完即删；结论进 `docs/` 与契约快照 |
| 崩溃/异常注入夹具 | 测试基础设施 | 可保留在 `tests/`/`scripts/` |
| 一次性 benchmark | 对照语言侧/UI 性能基线 | 结果进 `docs/`，代码不留 |

**不允许的"bootstrap 化"**：

- 任何 UI/文本引擎/索引/项目模型/协议客户端（LSP/DAP/CLI）的 bootstrap 产品实现（MP-2）。
- Tauri/WebView/Rust 壳（B 期已取消；只作历史记录，见 22 章）。
- 把 Rust 核心包一层 Man 壳（"Man 只是 UI，核心还是 Rust"）——直接违反 MP-1。
- 用 Node/TS 写编辑器业务逻辑（Electron 全家桶，HC-12）。
- 用脚本语言（Python 等）实现文本引擎/索引/协议客户端（同样是"换语言绕缺口"，MP-4）。
- 在 `bootstrap/` 里"顺便"加产品功能（E5 终态 `bootstrap/` 必须为空，CI 门见 §3.8.4）。

### 3.3 阶段策略 E0–E5（E0 起全 Man）

> **路线唯一答案（决定书 §2）**：Gate-L 通过后，E0 起编辑器**全部用 Man**；`bootstrap/` 只允许 mock server/协议探针/测试夹具/一次性 benchmark；E5 终态 `bootstrap/` 为空（夹具留在 `tests/`/`scripts/`，不得在 `src/`）。**不存在"E0–E4 半 Man 半 bootstrap"**。

| 阶段 | Man 落点 | `bootstrap/` 残留（允许） | 语言/UI 前置 | 出口验收 |
|---|---|---|---|---|
| **E0** 壳/文件/编辑/高亮/`--check`/Problems | **全部**（shell/文件/编辑/高亮/诊断面板） | 仅测试用 mock LSP server、夹具（不入产品路径） | `lanc lsp` ✅、`--check --diag-format json` ✅（以 status 为准）；man-ui P0 + GL-08 | 打开 `.man` 看到**定位**诊断 |
| **E1** 项目树/标签/搜索/LSP 客户端/`.mans` 索引 | **全部** | 仅 mock/夹具 | L8 核心 🟡 已落地；真索引 D34 ⬜；LSP 工程上下文 **GAP-21** | 编辑/补全/跳转可用（补全可先词法降级） |
| **E2** 构建/运行/格式化/输出/工具窗口 | **全部**（CLI 客户端 Man） | 仅一次性协议探针 | L8 核心 + host std/进程 GAP-20 | 一键构建/运行；`lanc fmt` 接入 |
| **E3** DAP 调试 | **全部** | 仅 mock DAP server/夹具 | DAP 现状：Windows x64 行断点/单帧（12 章）；DWARF ✅；GL-08 | 断点/单步可用；变量/多帧按 12 章现状不承诺 |
| **E4** 重构/语义高亮/inlay hints/code actions/插件协议 | **全部** | 仅 mock/夹具 | hover/inlay ✅；completion/definition/rename/semanticTokens/codeAction/documentSymbol = **GAP-21** | 日常开发闭环（以 GAP-21 落地为准） |
| **E5** **Man 核心 + UI** | **全部核心 + UI** | **为空**（夹具在 `tests/`/`scripts/`） | **Gate-L 通过 + L8/L9 核心 + U1/U2 + GL-08**（硬前置） | §3.8.4 的 7 条删除检查全过 |

**关键规则**：

1. **E0 起不存在"半 Man 半 bootstrap"**：所有产品路径必须 Man；`bootstrap/` 只允许 mock/探针/夹具/一次性 benchmark，且不承载用户路径。
2. **E5 不允许渐进**：`bootstrap/` 目录必须**清空**（不是"保留但不用"）；测试夹具迁到 `tests/`/`scripts/`。保留 = 未完成。
3. **E5 的语言前置是一条硬线**：Gate-L 未过、L8/L9 核心未收口、U1/U2 未就绪、GL-08 未落地 → E5 不能宣布完成，也不许"先用 Rust 顶上再说"（HC-10/MP-4）。
4. **E5 不等 S/U3**（源文档 §6）：Man UI 用 `man-ui` 的 host backend，不依赖系统合成器。
5. **CI 门**：`bootstrap/` 中出现产品代码（UI/文本/索引/协议客户端）→ Gate-E 失败；mock/夹具例外允许（§3.8.4）。

### 3.4 Man 版本依赖矩阵（每行都必须能回答"缺它时停在哪"）

> **校准日 2026-12-14**：现状列只引用 `status/manifest.json` + 语言文档 14/17/18/21/22/23/24 章，**不手写 HEAD/测试数/诊断码**；缺口统一挂语言侧 **GAP-01..20 / GL-04a/04c/08**。

| 能力 | 编辑器用途 | 语言阶段/缺口 | 语言侧现状（证据，校准日 2026-12-14） | 缺它时的处理（不是换语言） |
|---|---|---|---|---|
| `String`/`Vec` | 文本、日志、JSON、索引 | L8 | 🟡 **核心 v1 已落地**（整阶段未收口；`HashMap`/`Box`/完整 std 未做）；以 status + 语言 14/17 章为准 | 直接用；`Box`/`HashMap` 不用（arena/稳定 ID） |
| `&str`/`&[T]` 切片 | 视图、解析、缓冲 | L8 | 🟡 核心 v1 已落地（同 L8） | 直接用 |
| `Option` | 设置、缓存 | L8 | 🟡 核心 v1 已落地 | 直接用 |
| `HashMap` | 符号表、缓存 | L8 余项 | ⬜ 未做 | arena/有序表 + 显式失败；不引第三方容器 |
| `Result`/`?` | 全项目错误处理 | L8 | 🟡 核心 v1 已落地 | 直接用；错误码 `E-IDE-*` |
| 文件 IO | 读写、监听、保存 | **host std GAP-20**（24 章） | ⬜ 规范已写、实现全 ⬜ | `plat_fs` 等 host std；E5 前不承诺文件监听 |
| 进程 API | spawn `lanc`/管道/等待 | **host std GAP-20** | ⬜ | `plat_proc` 等 host std；E5 前不承诺 |
| 时间/定时器 | 超时、去抖、退避 | **host std GAP-20** | ⬜ | `plat_time` 等 host std |
| 线程/通道/`Mutex`/`Send`/`Sync` | 协议读线程、索引、消息队列 | 原子 L8 🟡；**线程/内存模型 GAP-03（23 章）** | ⬜ 规范已写、实现全 ⬜（原子已可用） | 先**单线程** + 消息队列设计；跨线程能力等 GAP-03；不隐藏线程/锁 |
| `impl`/`trait`/方法 | 端口抽象、平台 backend | L9 | 🟡 **已收口**（trait/impl 静态分派、方法调用、自动解引用） | 直接用；**无用户泛型 GAP-05** → 具体类型 + `&dyn`/函数指针 |
| 闭包 | UI 回调、事件处理器 | L9 | 🟡 捕获闭包已落地；**无 `Box<dyn Fn>`** | `Msg` 枚举 + `match`（先例 `lanc edit`）+ 函数指针/`&dyn Fn` 借用期回调 |
| `dyn Trait` | 插件/可替换 backend | L9 | 🟡 **已落地**（`&dyn Trait`/`&mut dyn Trait`） | 直接用；不假设 `Box<dyn>` |
| 函数指针 | 事件表、C 回调、插件入口 | L9 | 🟡 **已落地** | 可用；跨 FFI 边界仍受 §3.9 限制 |
| `@`/`print`/`format` | 日志、状态栏、输出面板 | L8 后 | 以 status + 语言 14/21 章为准（本章不手写阶段状态） | 以实测为准；不可用时只写固定字符串 |
| `Drop`/RAII 真实析构 | 文件/进程/句柄释放 | **GL-04a（GAP-06）** | 🟡 **部分**：`drop(v)`/move/部分隐式 Drop 已落地；`Drop` trait/pattern binding/泛型 move/`panic=abort` 未做 | 显式 `close` + 句柄清单审计；E5 前按 GL-04a 收口判定 |
| `#[no_alloc]` 检查 | 热路径无分配 | L8 | ✅ **已实现**（以 status + 语言 18 章属性表为准） | 可直接用于热路径标注 |
| `#[unsafe(reason)]` | FFI 账本 | ✅ | ✅ `lanc audit unsafe` 可用（14 章 §3.8.3 语义） | 可用 |
| `#[domain(user)]` | 核心域限制 | 函数级 | 以 status + 语言 10 章 §4.6 为准（crate 级 ⬜） | 逐函数标注 + 扫描漏标（`EOQ-05-06`） |
| `#[cfg]` | 双平台条件编译 | ⬜（feature/`no_std` 开关也未做） | ⬜ 未实现（GAP-20 邻项） | 不做条件编译；backend 由构建/运行期选择（03 章 `EOQ-03-02`） |
| `#[no_mangle]`/`#[link_section]`/`#[link]` | 导出符号/链接段/原生链接 | 部分 | `#[no_mangle]` 已实现；`#[link_section]` 以属性表为准；**`#[link]`/link flags/import lib 未做（GAP-10/20）** | 不导出符号；FFI 只在"被调用"方向（§3.9）；OS 调用由 man-ui host backend 承担 |
| JSON 解析/序列化 | LSP/DAP/CLI 全通道 | 语言侧无契约（以 status + 14/21 章为准） | ⚠️ 语言侧无 JSON 契约 | 编辑器自带 `.mans` JSON 实现；`EOQ-05-01` |
| 用户泛型 | 容器、协议类型 | **GAP-05** | ⬜ 未做 | 具体类型 + 少量重复；arena/稳定 ID |
| man-ui U1/U2 | 全部 UI | U1/U2 | ⬜ **无源码、未开工**；**core 必须 portable/no_std**；host backend 需 **GL-08** | 停（E0 起即阻塞）；只提 `MU-REQ`，不自造控件 |
| host std/allocator/`Region`/`PlatformSpec` | 平台层、内存、OOM 语义 | **GL-08 + GAP-20（24 章）；OOM = GAP-17** | ⬜ 规范已写、实现全 ⬜ | 停；目标形态标 ⬜；不自己造分配器 |
| 增量编译 | 项目级诊断/索引 | **GAP-11** | ⬜ | 手动全量；不承诺 200ms 诊断（17 章可 waiver） |
| `lanc test` | 编辑器测试 | 语言工具缺口 | ❌ **CLI 不存在**（以 status 的 CLI 为准） | **外部 harness**：脚本驱动可执行 `.man` 测试程序 + CI 断言 |

**矩阵使用规则**：① "缺它时的处理"只能是"停 / 降级到仍可测的形态 / 登记 21→语言 GAP"，**不许**写"换个语言先做"（MP-4）；② 标 ⚠️/⬜ 的行必须进 OQ 或 GAP；③ 阶段列只写语言阶段，不写日期（时间估算只在 17/20 章，且不是承诺）；④ **现状列不手写数字**，随校准日引用 status。

### 3.5 Man 编码规范（编辑器项目内，强制）

#### 3.5.1 内存与所有权

| # | 规则 | 依据/现状 |
|---:|---|---|
| 1 | **无 GC**：不许依赖任何自动内存回收 | 13 章 §13.3.5-h ⛔ |
| 2 | **默认 RAII + 所有权**：值离开作用域即结束；堆值在构造点分配 | 13 章 §13.3.5-a |
| 3 | 赋值/传参是 **move**；`Copy` 只用于标量/指针/引用；struct/enum 默认不 Copy | 同上（`is_copy`） |
| 4 | 深拷贝必须显式 `.clone()`（L8 核心已落地，以 status 为准）；不许"看起来像拷贝其实是共享" | 同上 |
| 5 | 每个外部句柄（文件/进程/管道/定时器）有**唯一所有者**，并显式 `close`/`terminate`；`Drop`/RAII 收口（GL-04a）后改为 RAII + 显式 close 兜底 | 13 章 §13.3.5-a；GL-04a 🟡 部分 |
| 6 | **禁止**用 `static mut` 当状态容器；状态放 `AppState`，跨线程只走消息 | 10 章 DOM-3（`static mut` 必须 `unsafe`） |
| 7 | 禁止循环引用；`Rc`/`Arc` 的循环是**逻辑泄漏**，必须在评审里点名 | 13 章 §13.3.5-h |
| 8 | 借用优先于拷贝：API 默认收 `&T`/`&str`/`&[T]`，返回借用需明确生命周期（1.x 显式生命周期） | 10 章 §3.x |

#### 3.5.2 错误处理

| # | 规则 | 反例 |
|---:|---|---|
| 1 | 一律 `Result<T, E>` + `?`（L8 核心已落地）；每个模块一个 `Error` 枚举 | 返回 `-1`/`null`/空串表示失败 |
| 2 | 错误必须带上下文：`what + where + hint`；用户可见文案与内部 code 分离 | `Err(Io)`（不知道哪个文件） |
| 3 | 底层错误必须**包装**成语义错误再冒泡（`IoError{path,op}` → `ProjectError::ManifestUnreadable`） | 把 OS 错误码直接弹给用户 |
| 4 | 禁止静默吞错；`let _ = ...` 只允许用于"确定无副作用"的清理，并加注释 | `let _ = fs_remove(tmp)` |
| 5 | **核心路径禁止 panic**：`panic = abort`（13 章 §13.3.6-b），一次 panic 直接杀 IDE | 用 panic 做"不可能发生"分支 |
| 6 | "不可能"用显式检查返回错误（`check(cond) -> Result<(), Error>`），不用断言 | `assert(x)` |
| 7 | 只有**启动期**不可恢复错误允许打印后退出（`lanc` 找不到/配置损坏） | 运行期崩溃式退出 |
| 8 | 错误码命名 `E-IDE-*`（04 章 §4.3），与编译器诊断码命名空间分开 | 混用 `E-TYPE-MISMATCH` |

#### 3.5.3 命名与文件布局

| 项 | 规范 | 理由 |
|---|---|---|
| 目录 | `src/`（Man 源码）、`bootstrap/`（临时壳）、`tests/`、`scripts/`、`docs/` | 源文档 §0.2 + HC-09 |
| 源码形态 | **`src/` 平铺** `.man`/`.mans`；不建子目录当模块 | `.mans` 只从主文件同目录加载、不递归（07 章 §4.2） |
| 入口 | 只有 `src/main.man` 有入口；`.mans` 里不许有入口 | `.mans` 是库 |
| 顶层命名 | **必须带模块前缀**：`ipc_*`/`lsp_*`/`cli_*`/`text_*`/`plat_*`/`idx_*`/`cmd_*`/`ui_*` | `.mans` 拼接成同一全局作用域，重名即 `E-RESOLVE-DUPLICATE`（07 章 §3.1.2） |
| 类型 | `PascalCase`（`AppState`、`Msg`、`LspClient`） | 与语言侧风格一致 |
| 函数/变量 | `snake_case`，动词开头（`apply_edit`、`spawn_lsp`） | — |
| 常量 | `UPPER_SNAKE`（`MAX_FRAME`、`DEBOUNCE_MS`） | — |
| 枚举变体 | `PascalCase`（`Msg::Key`、`Error::FrameTooLarge`） | — |
| 文件大小 | 单 `.mans` ≤ 800 行；超出按职责拆（文件名加后缀，前缀不变） | 可读性 + 编译单元小 |
| 注释 | 文件头写"设计引用（章 §节）+ 职责 + 不做什么"；**文档注释 `///` 语法未定**（语言文档 04 章 OQ-04-09），暂用 `//` | 可追溯 |
| 测试 | `#[test]` 在 v1 ⛔（18 章 AT-30）；**`lanc test` 不存在** → 测试走**外部 harness**：测试是**可执行 `.man` 程序**，由脚本/CI 用 `lanc --run tests/x.man` 断言退出码/stdout（语言侧测试运行器缺口挂 GAP-20 邻项/21 章） | 语言侧现实 |

> **目录形态 vs 当前语言约束（跨章对齐，重要）**：13 章 §实现落点、21 章 §13 用 `src/build/probe.rs`、`src/proto/cli/diag_json.man` 这类**目录路径**，那是 **D33（workspace）+ D34（真库索引）落地后的目标形态**；在两者实现之前，Man 只能"主文件同目录 + 不递归"（语言文档 07 章 §4.2），所以过渡期用 §5 的**平铺映射**（一个 `.mans` 承载一个目录的职责）。
> 另：13 章落点表里的 `.rs` 后缀属**历史 bootstrap 形态**（B 期已由 D72 取消，只作历史记录）；按 HC-02/路线收口，E5 的落点必须是 `.man/.mans`，`.rs` 不得出现在产品路径（`bootstrap/` 也只允许 mock/probe/夹具/benchmark）。建议 22/23 章统一这两处的写法，避免读者以为 E5 还是 Rust。

#### 3.5.4 `unsafe` 规则（目标：核心零 unsafe）

| # | 规则 |
|---:|---|
| 1 | 编辑器核心（`src/` 除 `*_ffi.mans`）**零 `unsafe`**；评审看到即打回 |
| 2 | 唯一允许位置：`src/platform/ffi` 前缀文件（当前形态 `plat_ffi.mans`），且每个含 `unsafe` 的函数必须 `#[unsafe(reason = "...")]`（10 章 U-1） |
| 3 | 理由必须写清**前置条件 + 谁保证 + 撤销条件**；"需要"/"unsafe 操作"/"TODO" 视为没有理由（10 章 §3.8.2） |
| 4 | CI 必须跑 `lanc audit unsafe src/...`（14 章 §3.8.3），退出码 1 即失败 |
| 5 | 禁止用 `unsafe` 绕过借用检查（语言侧 BR-4：`unsafe` 不豁免借用检查） |
| 6 | 禁止在 `unsafe` 里"顺手"做类型转换/日志/分配；一块 `unsafe` 只做理由覆盖的那件事（10 章 §3.8.4 MUST NOT） |
| 7 | 核心函数标 `#[domain(user)]`；FFI shim **不标** domain（默认 kernel 域才允许 unsafe）。⚠️ 该组合依赖 D39 的语义（19 章 §2.3 定案；实现状态见 `EOQ-05-06`） |
| 8 | 交付说明必须列 `unsafe` 清单：文件/函数/理由/能否消除/消除计划 |

#### 3.5.5 热路径与分配

**热路径定义**（这些函数里出现分配 = 评审不通过）：输入处理、每帧渲染、诊断合并/过滤、协议帧解析、搜索遍历、索引查询命中路径。

| # | 规则 | 当前可用的检查 |
|---:|---|---|
| 1 | 无隐式分配：不用会分配的 `format`/`String::new`/`Vec::new`/`push`/`clone` | `#[no_alloc]`（✅ 已实现）+ 静态扫描 + 评审 |
| 2 | 缓冲预分配并复用（环形缓冲/`Region`；**region 池内存来源待 GAP-20**） | 设计评审 |
| 3 | 传视图不传拷贝（`&str`/`&[T]`） | 评审 |
| 4 | 大对象（文档全文/诊断集）只移动所有权，不复制 | 评审 |
| 5 | 交付说明附"分配点清单"：每处分配的理由与频率（每帧/每请求/每编辑） | 交付检查 |

> `#[no_alloc]` **语言侧已实现（以 status + 语言 18 章属性表为准）**，可直接标热路径函数；它只覆盖"是否调用分配"的调用图检查，不替代评审——分配点清单仍要写（§3.5.5 第 5 条）。

#### 3.5.6 并发规则

- **消息传递**，不共享可变状态（03 章 §3.3.1）；跨线程只允许"只读快照"（依赖 `Send`/`Sync`/线程模型 = **GAP-03 / 23 章**；未落地前先单线程）。
- 锁只在平台/协议层内部；**不许跨 IO 等待持锁**。
- 每个线程有名字（日志可辨识：`lsp-read-<pid>`、`index`、`io`）。
- 定时器统一走 `TimerId`，不许散落 `sleep`（UI 线程禁止 sleep）。

### 3.6 事件循环 / UI 回调

**目标形态（三段式，可测试）**：

```man
// 设计形态；L8/L9 核心已落地（Vec/String/Result/?/impl/trait/&dyn 可用，以 status 为准）
// 未落地依赖：用户泛型 GAP-05（此处以具体类型规避）；host std GAP-20
struct AppState {
    docs: Vec<Document>,
    problems: Problems,
    running: RunningTasks,
}

fn app_update(state: &mut AppState, msg: Msg) Result<(), Error> {
    match msg {
        Msg::Key(k)             => edit_apply_key(state, k)?,
        Msg::Command(c)         => cmd_run(state, c)?,
        Msg::DiagReady(id, gen) => diag_apply(state, id, gen)?,
        Msg::ProcEvent(p, e)    => proc_on_event(state, p, e)?,
        Msg::Timer(t)           => timer_on_fire(state, t)?,
    }
    Ok(())
}

fn app_view(state: &AppState, out: &mut ViewModel) {
    // 只读快照：可见行 + 装饰 + 工具窗口数据；不做任何 IO
    ui_build_view(state, out)
}
```

| 问题 | 无闭包期（历史设计） | 现状（L9 核心已收口，校准日 2026-12-14） |
|---|---|---|
| 事件分派 | `Msg` 枚举 + `match`（**先例**：`lanc edit`，14 章 §3.8.3） | **仍保留 `Msg`**（可测试）；闭包/函数指针只用于 UI 边界的事件处理器 |
| 命令表 | `CommandId` 枚举 + 静态 `[(name, CommandId)]` 表 + `match` | 可保持（命令表本来就该是数据） |
| UI 回调 | man-ui 把输入变成 `Msg` 投邮箱，编辑器不注册函数指针 | 可用函数指针/`&dyn Fn`（借用期）；**无 `Box<dyn Fn>`**，需要存储回调时用 arena 槽位/函数指针 |
| 插件调用 | **跨进程协议**；调用即"发请求 + 未来收 `Msg::PluginEvent`"，**绝不在 UI 线程等待** | 同左（跨进程不变） |
| 定时器 | `TimerId` + 到期消息 | 同左（定时器实现依赖 host std GAP-20） |

**重入规则**：`app_update` 允许投递新消息，但同一帧最多处理 `K=8` 轮派生消息；超出则记录并留到下帧（防止一次输入引发无限内循环）。

### 3.7 平台适配层

```text
src/plat_proc.mans   ⬜ 进程/管道/等待/终止/进程容器      ← host std GAP-20
src/plat_fs.mans     ⬜ 文件/目录/原子替换/路径规范化/符号链接 ← host std GAP-20
src/plat_time.mans   ⬜ 单调时钟/定时器                  ← host std GAP-20
src/plat_thread.mans ⬜ 线程/邮箱/唤醒                    ← GAP-03（23 章）+ GAP-20
src/plat_term.mans   ⬜ 终端原语（pty/ConPTY），供 13 章终端面板 ← GAP-20
src/plat_ui.mans     ⬜ 窗口/输入/渲染的 man-ui host backend 绑定（**只做装配，不写控件**）← U2 + GL-08
src/plat_ffi.mans    ⬜ （仅当必须）FFI shim；唯一允许 unsafe 的位置（§3.9）← 原生链接 GAP-10/20
```

| 规则 | 说明 |
|---|---|
| 抽象形态 | **trait + `&dyn`/函数指针**（L9 核心已收口）：`FsPort`/`ProcPort`/`TimePort`/`ThreadPort`；**无用户泛型 GAP-05** → 具体类型 + `&dyn` Trait 或函数指针，不做泛型抽象 |
| 两套 backend | `platform/windows` 与 `platform/linux` 各一套实现；**同一套接口**，行为差异写进 15 章的表 |
| 不靠 `#[cfg]` | `#[cfg]` ⬜ 未实现（GAP-20 邻项）→ backend 选择在构建/启动期完成（构建期选文件更省二进制；运行期分派更省构建，`EOQ-03-02` 需定） |
| 内存/分配 | allocator/`Region`/`PlatformSpec` 待 **GAP-20**（24 章）；平台层**不自己造分配器**；OOM 语义见 GAP-17 |
| UI 只经 man-ui | 编辑器**不写** `Man语言ui库\`，不复制其源码（HC-03）；窗口/输入/渲染全部走 man-ui host backend（需 **GL-08**） |
| 平台层不许有业务 | 平台层只做"能力"，不出现"文档/项目/诊断"等概念（03 章 D1/D3） |
| 可测试性 | 每个 port 有一个 fake 实现供测试（内存文件系统/假进程），否则测试要起真进程 |

### 3.8 bootstrap 迁移清单

#### 3.8.1 bootstrap 允许范围（写死：只有 mock/probe/夹具/benchmark）

> **路线收口（决定书 §2）**：`bootstrap/` **不允许** UI/文本引擎/索引/项目模型/协议客户端等产品代码，**不允许 Tauri/WebView/Rust 壳**（B 期已取消，只作历史）。E5 终态 `bootstrap/` 为空，测试夹具迁到 `tests/`/`scripts/`。

| 子目录（建议） | 语言 | 允许内容 | 禁止内容 | 生命周期 |
|---|---|---|---|---|
| `bootstrap/mock/` | 任一（Rust/Python 均可，最省事） | mock LSP/DAP/CLI server、崩溃/异常注入夹具 | 被 `src/` 依赖、进入发布产物 | 可保留到 E5 后（迁 `tests/`/`scripts/`，测试基础设施不算核心） |
| `bootstrap/probe/` | 任一 | **一次性**协议探针：实测 CLI 退出码/JSON、LSP 帧/握手、DAP 事件 | 长期维护的协议客户端；进入发布包 | 用完即删；结论进 `docs/` 与契约快照 |
| `bootstrap/bench/` | 任一 | **一次性** benchmark（对照语言侧/UI 基线） | 产品功能/长期基准设施（长期基准放 `scripts/`） | 结果入库即删 |
| `scripts/` | PowerShell/Python/Shell | 依赖扫描、E5 删除检查、`check-bootstrap` CI 门、打包、基准 | 业务逻辑 | 永久（源文档 §0.1 明确允许） |

**硬边界**：`bootstrap/` 与 `src/` **零代码共享**——不 import、不复制、不通过共享内存交换对象；它们之间只有 04 章的进程协议或测试数据文件。

**CI 门（P0）**：`scripts\check-bootstrap.ps1` 扫描 `bootstrap/`：
- 允许：`mock/`、`probe/`、`bench/`、`fixtures/` 及 `tests/`/`scripts/` 下的夹具；
- 禁止：任何 `src/` 产品实现副本、UI/文本/索引/协议客户端代码、`tauri`/`webview` 依赖 → **Gate-E 失败**。

#### 3.8.2 隔离规则（可扫描）

| # | 规则 | 检查 |
|---:|---|---|
| 1 | `src/`（Man）不得出现 `bootstrap` 字样 | grep |
| 2 | `bootstrap/` 不得被 `src/` 的构建引用（无路径依赖、无 include） | 依赖清单 + 构建脚本 |
| 3 | `bootstrap/` 各目录有**独立**构建入口/脚本，不参与 `src/` 构建 | 构建脚本 |
| 4 | `bootstrap/` 产物**不进任何发布包**（不存在"引导版"许可；E0 起发布包只含 Man + man-ui 发布物） | 打包清单 |
| 5 | `bootstrap/` 不得引编译器 crate（04 章 §3.1） | C1–C6 扫描 |
| 6 | `bootstrap/` 无产品代码（UI/文本/索引/协议客户端）；仅 mock/probe/夹具/一次性 benchmark | `scripts\check-bootstrap.ps1`（CI 门，失败 = Gate-E 失败） |

#### 3.8.3 接口契约（迁移的可判定性）

1. **契约基准是 04 章的帧/超时/错误码 + mock/黄金帧**（不是"bootstrap 产品实现"）：Man 客户端必须通过同一套 mock 与黄金帧测试（04 章 ET-04-03..08）。
2. **对拍基准**：同一场景（打开文件→编辑→诊断→构建）在 **Man 实现 vs mock/黄金记录** 下用户可见结果一致（允许性能差异）；`bootstrap/` 只提供 mock/记录，不提供产品实现。
3. 迁移完成的判定 = **对拍测试通过 + bootstrap 产品路径本就不存在（E0 起）**；E5 的判定 = `bootstrap/` 清空 + §3.8.4 全过。

#### 3.8.4 E5 删除检查（交付说明必须逐条回答）

| # | 检查 | 命令/方法 | 通过条件 |
|---:|---|---|---|
| 1 | 无 Rust 核心源码 | `glob **/*.rs`（排除 `scripts/`、`tests/`、`docs/`） | 0 个 |
| 2 | 无 TS/JS 核心源码 | `glob **/*.{ts,tsx,js,jsx}`（排除 `scripts/`、`docs/`） | 0 个 |
| 3 | `bootstrap/` **为空**（或仅剩测试夹具，且必须已迁到 `tests/`/`scripts/`） | `Get-ChildItem bootstrap` + `scripts\check-bootstrap.ps1` | 空；产品代码 0；mock 例外允许 |
| 4 | 无 Node/Rust 构建清单 | 无 `package.json`/`node_modules`/`Cargo.toml`（`scripts/`、`tests/` 夹具除外） | 0 个 |
| 5 | **Man-only / 无 WebView** | 发布包无 Rust/TS/WebView 核心；`src/` 全 Man；UI 来自 man-ui 发布包；无 WebView2/WebKitGTK 运行时依赖；`man-ide doctor` 报 `bootstrap: none` | 通过 |
| 6 | 全部 Man 源可编译+格式+审计 | `lanc --check src\main.man`、`lanc fmt --check src\*.man`、`lanc audit unsafe src\*.man` | 全 0 退出码 |
| 7 | 交付说明列全 Man 文件与例外 | 人工评审 | 无"未说明的例外" |

#### 3.8.5 迁移步骤（每步都有验收与回滚）

| 步 | 做什么 | 产物 | 验收 | 回滚 |
|---:|---|---|---|---|
| S1 | 冻结协议契约（04 章定稿）+ 建 mock 与黄金帧 | `bootstrap/mock/`、`tests/ipc/` | ET-04-03..08 全过 | 无（只加测试） |
| S2 | 建 Man 骨架：入口/事件循环/日志/错误类型 | `src/main.man`、`src/app.mans` | `lanc --check` 通过；启动打印一行日志 | 删文件 |
| S3 | 写 IPC/进程管理（`procman`/`ipc`/`lsp`/`cli`，全 Man） | `src/ipc.mans` 等 | 同一 mock/黄金帧下结果一致（**不与 bootstrap 产品实现对比**） | 删文件 |
| S4 | 写文本/项目/索引（全 Man） | `src/text.mans` 等 | 黄金样例（编辑/undo/多光标/大文件）与参考模型一致 | 同上 |
| S5 | 写 UI 到 man-ui host backend | `src/ui.mans` + `plat_ui` | 功能勾选表（02 章）全绿 | 同上 |
| S6 | 写插件宿主 | `src/plugin.mans` | 插件协议 mock 测试 | 同上 |
| S7 | 清空 `bootstrap/`（夹具迁 `tests/`/`scripts/`）+ 跑 §3.8.4 + CI 门 | 干净仓库 | 7 条全过；`check-bootstrap` 通过 | 从版本库恢复（S7 是"最后一刀"） |

**顺序不可颠倒的理由**：S3 最不依赖 UI，最容易对拍；S5 最贵、最喜欢变（先做 UI 会返工核心接口）。**S5 之前不许宣布"E5 快好了"**。

#### 3.8.6 缺能力时的"停下"流程（HC-10 的可执行版）

```text
1. 在 21 章登记：能力名 / 编辑器用途 / 语言阶段 / 证据（文档章 §节 或 仓库文件:行）
2. 在 21 章映射到语言侧 GAP-01..20 / GL-04a/04c/08（禁止编辑器自造语言缺口编号）
3. 在本章 §3.4 矩阵对应行标 ⬜/🟡，并写"缺它时停在哪"
4. 在 22 章登记 OQ（若要语言侧决策）或 D（若要改策略）
5. 停止该模块的 Man 实现；允许继续做"不依赖该能力"的部分（如接口/测试/文档）
6. 禁止：换语言、内嵌脚本引擎、手写替代实现（JSON 除外，见 EOQ-05-01）
```

### 3.9 FFI 边界（若必须）

#### 3.9.1 允许条件（三个都满足才允许）

1. man-ui host backend 与 `std` 都**没有**提供该能力（如 Windows Job object、ConPTY、Linux 进程组细节）；
2. 该能力**无法**用外部进程/命令行替代（否则优先子进程）；
3. 已过评审并登记（21/22 章），且写进交付说明的 `unsafe` 清单。

> **结论性建议（ED-32，建议值；待 22 章登记）**：E5 的 OS 调用应尽量由 **man-ui host backend** 承担，编辑器侧 FFI **目标为零**。理由：**原生链接仍缺**——`#[link]`/link flags/import lib 未做（**GAP-10/20**，24 章），`#[cfg]` 未实现，用户泛型未做（GAP-05）；函数指针/`&dyn` 已可用（L9 核心收口），但**链接宿主 C 库**仍需语言侧补齐。在这些补齐前，**编辑器写不出可链接的 FFI**。

#### 3.9.2 C ABI 规则（对齐语言文档 13 章 §13.3.10/§13.4.6、12 章 §12.3.4）

| 项 | 规则 |
|---|---|
| 调用约定 | 只用 C ABI（`extern "C"`）；不碰 C++ ABI/Itanium/MSVC |
| 结构体 | `#[repr(C)]`（D24 定案；实现状态以 status + 语言 18 章属性表为准）；字段顺序/对齐与 C 一致 |
| 标量 | `i8/i16/i32/i64/u8..u64/usize/f32/f64/bool`；C 侧类型用显式同宽类型 |
| 字符串 | 边界上是 `*const u8 + len` 或 `c"..."`→`&CStr`（以 status 为准）；**不是** `String`/`&str` |
| 缓冲 | `*mut u8 + usize`，长度显式 |
| 错误 | `#[repr(C)]` 枚举 → `int`；**不传** `Result<T,E>` |
| 回调 | `extern "C" fn` 指针（函数指针已实现，L9）；**链接宿主库的 `#[link]`/原生链接未做（GAP-10/20）→ 现阶段禁止回调式 FFI** |
| 所有权 | 谁分配谁释放；跨边界只传"所有权明确"的指针 + 长度；不许把栈上借用传出调用生命周期 |
| panic | 不许 panic 穿过 FFI 边界（13 章 §13.3.6-b；`panic=abort` 语义见 GL-04a） |
| 线程 | 只在调用线程使用；跨线程共享句柄需显式协议（线程/内存模型 = GAP-03） |

#### 3.9.3 不可跨越边界传的 Man 内部类型（MP-5）

| 类型 | 为什么不行 | 替代 |
|---|---|---|
| `Result<T,E>`/`Option<T>` | 布局/niche 不承诺（D32 删除 niche 承诺） | `#[repr(C)]` 枚举 + `int` 错误码 |
| `String`/`Vec<T>` | 三字段布局 + 分配器归属不明 | 指针 + 长度 + 容量，并明确谁释放 |
| `&str`/`&[T]` | 胖指针（ptr+len）不是 C 类型 | `*const u8` + `usize` |
| `trait` 对象/闭包 | 双指针 + 无稳定 C ABI（L9 已可用，但**不承诺跨 FFI**） | C 函数指针或改为进程协议 |
| 泛型实例 | mangling 未定（D31 定案；用户泛型 GAP-05 未做） | 具体类型的 `#[no_mangle]` 包装（实现状态以 status 为准） |
| 内部错误枚举/协议结构体 | 会随编辑器内部演进 | 版本化 JSON（跨进程）或 `#[repr(C)]` 稳定结构 |

#### 3.9.4 `unsafe` 的理由模板（评审直接照抄）

```man
// 设计形态；`extern "C"` 定义/声明与 `#[no_mangle]` 已可用（以 status 为准）；
// `#[link]`/原生链接未做（GAP-10/20）→ 真实链接宿主库仍不可编译
#[unsafe(reason = "调用 Win32 SetInformationJobObject；前置：job 句柄由 plat_proc 创建且非 NULL；保证：结构体按 repr(C) 布局且长度由 size_of 给出；撤销：man-ui host backend 提供 job 容器后删除")]
fn plat_ffi_job_set_kill_on_close(job: *mut c_void, info: *const JobInfo) bool {
    unsafe { set_information_job_object(job, 9, info, size_of::<JobInfo>() as u32) }
}
```

**要求**：理由写清"前置条件 / 谁保证 / 撤销条件"；CI 跑 `lanc audit unsafe`；同一块 `unsafe` 只做理由覆盖的事。

## 4. 表格与接口

### 4.1 交付说明必填项（源文档 §0.1/§14 的可执行版）

| # | 必填内容 | 格式 | 为什么 |
|---:|---|---|---|
| 1 | Man 文件清单 | 每个 `src/**` 一行：文件 / 职责 / 行数 | 证明"核心是 Man" |
| 2 | `bootstrap/` 文件清单（应尽量为空） | 每个文件一行：语言 / 用途（mock/probe/夹具/benchmark）/ 迁出或删除计划 | 防止"临时变永久"；产品代码出现即 Gate-E 失败 |
| 3 | 例外清单 | 非 Man 且不在 `bootstrap/` 的文件（脚本/夹具/生成物）+ 理由 | 防止"悄悄用别的语言" |
| 4 | 依赖版本 | `lanc` 版本（或 `Unknown`）、`man-ui` 版本、目标平台 | 可复现 |
| 5 | 语言缺口清单 | 每条：能力 / 用途 / 阶段 / 证据 / **映射到的语言侧 GAP-01..20 / GL-04a/04c/08** | 证明"没有绕过" |
| 6 | `unsafe` 清单 | 文件/函数/理由/能否消除 | 审计 |
| 7 | E5 删除检查结果 | §3.8.4 的 7 条逐条 ✅/⬜ | 最终验收 |
| 8 | 分配点清单 | 热路径每处分配的频率与理由 | INV-04（无隐藏成本） |

### 4.2 语言缺口登记模板（21 章的填写格式）

```text
编号：21 章 `G-##`/`L8-##`/`LSP-##` 仅作索引；每条必须先映射到语言侧 **GAP-01..20 / GL-04a/04c/08 / 23-24 章**（或标"编辑器内部"）
能力：<String / thread / allocator / JSON / 原生链接 / ...>
编辑器用途：<模块 + 场景，一句>
语言阶段：L8 / L9 / GL-04a / GL-04c / GL-08 / U1-U2 / 未定
证据：<语言文档 章 §节> 或 <status/manifest.json> 或 <仓库 文件:行>
影响：<哪个 E 阶段/哪个模块被阻塞>
缺它时停在哪：<本文件 §3.4 对应行>
是否已用替代方案：<无 / 临时降级（写清）>
需要的语言侧动作：<新增契约 / 补实现 / 确认阶段>
```

### 4.3 E5 门禁命令（目标形态，⬜）

```powershell
# 1) Man 源必须可检查/可格式/可审计
lanc --check src\main.man
lanc fmt --check src\main.man
lanc audit unsafe src\main.man

# 2) 无编译器 crate（与 04 章 C1–C6 共用）
scripts\check-boundaries.ps1

# 3) 无 Rust/TS 核心残留 + 无 WebView 依赖 + Man-only
scripts\check-e5.ps1

# 4) bootstrap 非产品代码门（mock 例外允许）
scripts\check-bootstrap.ps1

# 5) 发行物自证：E0 起不存在"引导版"，只有 Man
man-ide --about        # 输出 "bootstrap: none"
```

## 5. 实现落点（目标形态，全部 ⬜）

```text
Man编辑器开发/
  AGENTS.md                      ✅ 唯一现状文件（实测）
  mans.toml                      ⬜ name = "man-ide"；无编译器/无编译器路径依赖
  src/                           ⬜ 全部 Man（平铺，理由见 §3.5.3）
    main.man                     ⬜ 入口：配置 → UI → 事件循环
    app.mans                     ⬜ 生命周期/会话/崩溃恢复提示
    plat_proc.mans               ⬜ 进程（含进程容器）
    plat_fs.mans                 ⬜ 文件/路径
    plat_time.mans               ⬜ 时钟/定时器
    plat_thread.mans             ⬜ 线程/邮箱
    plat_term.mans               ⬜ 终端原语
    plat_ui.mans                 ⬜ man-ui host backend 装配
    plat_ffi.mans                ⬜ （仅当必须）FFI shim；唯一允许 unsafe
    procman.mans                 ⬜ 定位/版本探测/启动超时/退避熔断（04 章 §3.4、§5）
    text.mans                    ⬜ 文本/undo/选区/高亮缓存
    project.mans                 ⬜ 项目/索引/设置/命令/搜索
    ipc.mans                     ⬜ 帧/请求表/超时（04 章）
    lsp.mans                     ⬜ LSP 客户端
    dap.mans                     ⬜ DAP 客户端
    cli.mans                     ⬜ CLI 客户端/任务
    term.mans                    ⬜ 终端会话
    plugin.mans                  ⬜ 插件宿主（协议）
    ui.mans                      ⬜ 窗口/工具窗口/Problems/设置装配
  bootstrap/                     ⬜ 仅 mock/probe/夹具/benchmark（§3.8.1）；E5 为空
    mock/ probe/ bench/（产品代码 0；无 shell/proto 客户端）
  tests/                         ⬜ 可执行 .man 测试程序 + 黄金样例 + 崩溃注入（外部 harness 驱动）
  scripts/                       ⬜ check-boundaries / check-e5 / check-bootstrap / 打包 / 基准
  docs/                          ⬜ 交付说明、迁移台账、实测记录、契约快照
```

**与 13/21 章目标路径的过渡映射**（D33/D34 落地后按目录；落地前按平铺）：

| 13/21 章的目标路径 | 过渡期平铺文件（本章 §5） | 备注 |
|---|---|---|
| `src/build/*`、`src/proto/cli/*` | `src/cli.mans` + `src/ipc.mans` | 13 章落点表的 `.rs` 后缀属历史 bootstrap 形态（B 期已取消；§3.5.3 注） |
| `src/toolchain/*` | `src/procman.mans` | 探测状态机 `NotFound/ProbeFailed/Outdated/Okay` |
| `src/terminal/*` | `src/term.mans` + `src/plat_term.mans` | pty/ConPTY 原语在平台层，VT 子集在服务层 |
| `src/tasks/`、`src/format/`、`src/pkg/` | `src/cli.mans` | 同一个任务系统，不拆三个文件 |
| `src/lsp/*`、`src/dap/*` | `src/lsp.mans`、`src/dap.mans` | — |

**为什么没有 `src/core/` 子目录**：Man v1 的 `.mans` 只从主文件同目录加载且不递归（07 章 §4.2），`mod` 未实现（05 章 §3.12）。目录化要等 **D33（workspace）+ D34（真库索引）**——两决策已定案通过（19 章 §2.3），实现 ⬜。在此之前，"模块"靠**文件+名字前缀**表达（§3.5.3）。

## 6. 验收与测试

| 编号 | 测试 | 方法 | 期望 |
|---|---|---|---|
| ET-05-01 | 编译器 crate 隔离 | 依赖清单 + 源码符号（04 章 C1/C2） | 0 命中（任何阶段都不许） |
| ET-05-02 | 路径/源码边界 | 无 `../` 依赖、无 submodule/junction、无 `Man语言开发`/`Man语言ui库`/`Pure系统开发` 路径 | 0 命中 |
| ET-05-03 | man-ui 只依赖不复制 | 仓库无 `ui/` 源码副本；依赖只有版本化包 | 0 命中 |
| ET-05-04 | E5 `bootstrap/` 为空且无核心残留 | `scripts\check-e5.ps1`（§3.8.4 第 1–4 条） | 全过 |
| ET-05-05 | E5 Man-only / 无 WebView 残留 | 安装包依赖 + `man-ide --about` + `doctor` | `bootstrap: none`；无 Rust/TS/WebView 核心 |
| ET-05-06 | unsafe 审计 | `lanc audit unsafe`（全部 `src/*.man*`） | 退出码 0；核心 0 个 unsafe |
| ET-05-07 | 热路径分配扫描 | `#[no_alloc]` 标注 + 扫热路径函数里的 `format`/`String::new`/`Vec::new`/`push`/`clone` | 0 命中（或有登记的理由） |
| ET-05-08 | 对照测试（迁移/对拍） | 同一 mock/黄金样例跑 Man 版与参考记录 | 结果一致 |
| ET-05-09 | 语法/格式门 | `lanc --check`、`lanc fmt --check` | 全绿 |
| ET-05-10 | 交付说明完整性 | 按 §4.1 八项核对 | 无缺项、无未说明例外 |
| ET-05-11 | bootstrap 非产品代码门 | `scripts\check-bootstrap.ps1`（CI 门，§3.8.1） | 产品代码 0；mock/夹具例外允许 |

> ET 编号为章前缀制（与 18 章 `ET-18-*` 同风格）；**18 章 §4.3 是测试 ID 权威表**（22 章 EOQ-22-19），合并时按 18 章去重；每条测试报告必须标 `mode: mock|real`（ED-30）。

**验收节奏**：ET-05-01/02/03/09/11 每阶段都跑（E0 起）；ET-05-08 在每次对拍时跑；ET-05-04/05/06/07/10 只在 E5 门禁跑。

## 7. 状态

> 本章的"能力状态"**不手写数字**：语言侧一律引用 `status/manifest.json` + 语言文档 14/17/18/21/22 章（校准日 **2026-12-14**）；表内只写"是否有对应缺口/是否已实现"的定性判断。

| 项 | 状态 | 证据 |
|---|---|---|
| 本章设计（策略/规范/迁移/FFI） | 🟡 2026-12-14 收口 | 待评审；无实现 |
| 编辑器源码（Man） | ⬜ | 仓库只有 `AGENTS.md`（以仓库实测为准） |
| `bootstrap/` | ⬜ | 不存在；只允许 mock/probe/夹具/benchmark |
| L8 核心（`String`/`Vec`/切片/`Result`/`?`/原子/分配器/`#[no_alloc]`） | 🟡 核心 v1 已落地（整阶段未收口） | 以 status + 语言 14/17 章为准 |
| L9 核心（函数指针/`dyn Trait`/`dyn Fn`/捕获闭包/trait/impl） | 🟡 核心已收口 | 以 status + 语言 14 章为准 |
| `#[no_alloc]` 检查 | ✅ 已实现 | 以 status + 语言 18 章属性表为准 |
| `#[cfg]` / feature / `no_std` 开关 | ⬜ 未实现 | GAP-20 邻项 |
| `#[no_mangle]` | ✅ 已实现 | 以 status + 语言 18 章为准 |
| `#[link]`/原生链接（`#[link_section]` 等） | ⬜ 未做 | GAP-10/20 |
| `#[unsafe(reason)]` + `lanc audit unsafe` | ✅ | 语言 14 章 §3.8.3 语义（以 status 为准） |
| `#[domain(user)]`（函数级） | 🟡 以 status + 语言 10 章 §4.6 为准 | — |
| 测试框架（`#[test]`） | ⛔ v1；**`lanc test` 不存在** | 外部 harness：可执行 `.man` 程序 + 脚本断言 |
| man-ui U1/U2 | ⬜ 无源码、未开工；core 必须 portable/no_std；host backend 需 GL-08 | man-ui v1.1 清单（2026-12-14） |
| host std/allocator/`Region`/`PlatformSpec` | ⬜ 规范已写、实现全 ⬜ | GAP-20（24 章） |
| 线程/Send/Sync/内存模型 | ⬜ 规范已写、实现全 ⬜ | GAP-03（23 章） |

## 8. 开放问题（OQ，章前缀；由 22 章收口，语言缺口登记 21 章）

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| `EOQ-05-01` | **JSON 库缺口**：LSP/DAP/CLI 全靠 JSON，语言侧当前无 JSON 契约 | 协议客户端全部阻塞 | ① 语言侧补 JSON 契约（映射到 GAP-20 / 21 章，推荐）；② 编辑器自带 `.mans` JSON 实现并评审"这不是绕缺口" |
| `EOQ-05-02` | ~~`impl`/`trait`/方法落在 L8 还是 L9~~ | 端口抽象/backend 形态 | **已关闭（2026-12-14）**：L9 核心已收口（trait/impl/方法/`dyn` 均可用，以 status 为准） |
| `EOQ-05-03` | 语言侧 FFI 契约仍不完整：`#[link]`/link flags/import lib 未做（GAP-10/20）、`#[cfg]` 未实现、用户泛型未做（GAP-05）；函数指针/`&dyn` 已可用 | 平台层能否自己碰 OS | 编辑器侧目标零 FFI（**ED-32 建议值**，§3.9.1），OS 调用由 man-ui host backend 承担；若必须 FFI，先要语言侧原生链接契约 |
| `EOQ-05-04` | `Drop`/RAII 仅部分（GL-04a：`drop(v)`/move/部分隐式 Drop 已落地；Drop trait/泛型 move/`panic=abort` 未做） | E5 稳定性（句柄/进程泄漏） | 列为 **E5 硬前置**：GL-04a 收口后验收；期间显式 `close` + 句柄清单审计 |
| `EOQ-05-05` | `.mans` 平铺 + 前缀命名在"编辑器规模"（预计 >30 个逻辑模块）是否撑得住？需要 D33/D34 的实现 | 代码组织 | 先按 6 个 `.mans` 聚合（§5）；到 E5 前若 D33/D34 未落地，接受"单包大文件"并登记 |
| `EOQ-05-06` | D39（user 域禁 unsafe）的**实现状态**需以 status + 语言 19 章为准（历史文档记录不一致） | §3.5.4 第 7 条的可行性 | 按"D39 定案、实现状态以 status 为准"设计；不依赖该差异（FFI shim 不标 domain）；21 章要求语言侧给准话 |
| `EOQ-05-07` | man-ui U1/U2 **尚未开工**（无源码），E0/E5 均无法排期 | E0/E5 | 登记到 21 章并映射 **GL-08**；编辑器不自己写控件（ED-28） |
| `EOQ-05-08` | 无测试框架（`#[test]` ⛔）且 **`lanc test` 不存在**：外部 harness 够不够？ | 回归成本 | 核心逻辑够用（可执行 `.man` + 脚本断言）；UI 走 display-list/场景哈希（07 章已改，不再以像素截图为主） |
| `EOQ-05-09` | "脚本允许"的边界：PowerShell/Python 打包脚本算不算"核心残留"？ | E5 检查口径 | 只允许 `scripts/` 下且不参与运行期核心；§3.8.4 第 1/2 条已排除 `scripts/`/`tests/` 夹具 |

## 9. 交叉引用

**源文档**：§0.1（实现语言契约）、§0.2（源码边界）、§6（E0–E5 与"E5 是最终交付"）、§8（插件模型）、§10（依赖与顺序）、§11.1/§11.4（host/`lanc` 关系）、§13（风险：LSP 性能/WebView/UI 库不成熟）、§14（接手自检 16 条）。

**本目录**：01（定位/成功标准）、02（AS 风格功能面）、03（架构/进程/线程）、04（IPC/协议）、06（man-ui 集成）、07（主题）、08（文本核心）、09（高亮）、10–13（导航/LSP/DAP/CLI）、14（项目/索引）、15（平台差异）、16（安装/doctor）、17（性能门）、18（测试）、19（安全/信任/插件）、20（路线图 E0–E5）、21（语言契约与缺口）、22（决策/OQ）、23（附录表）。

**语言设计文档**（状态一律以 `status/manifest.json` + 语言文档为准，校准日 2026-12-14）：17 章 §3.2.14/§3.2.15（L8/L9 契约，现状见 status）、§3.4.3（E0–E5）、§3.6.2（冻结前置）；13 章 §13.3.5（RAII/Drop/无 GC）、§13.3.6（panic=abort）、§13.3.7-e（L5-format A–E）、§13.3.9（L8/L9/L10 契约）、§13.3.10/§13.4.6（C ABI）、§13.4.1（core/alloc/std）、§13.4.5（L8 集合契约）；12 章 §12.3.4（ABI/`extern "C"`/符号）；10 章 §3.7（域）、§3.8（unsafe 审计）、§4.6（属性）；07 章 §3.1.2/§4.2（`.mans` 拼接/非递归）；18 章 §5（属性表，当前实现状态以 status 为准）；19 章 §2.3（D23/D33/D34 定案）；**22 章 GAP-01..20**；**23 章（并发/内存模型）**；**24 章（平台契约/host std）**；14 章 §3.8.3（`lanc audit unsafe`）。

<!-- END -->

