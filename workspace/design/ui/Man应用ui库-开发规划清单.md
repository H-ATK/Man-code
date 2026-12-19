# Man-ui-application（应用 + 编辑器 UI 库，原 man-ui）开发规划清单

> 位置：`C:\Users\20823\Desktop\Man应用ui库-开发规划清单.md`  
> 版本：v1.3（2026-12-19 编辑器 UI 合并；v1.2 为 2026-12-14 动画/2D 画布/启动动画边界；v1.1 为语言文档大改校准；v1.0 为 2026-12-13）  
> 适用仓库：`C:\Users\20823\Desktop\Man应用ui库`（GitHub `H-ATK/Man-ui-application`；应用 + 编辑器 UI 库）  
> 适用对象：应用+编辑器 UI 库 AI、语言 AI（在开发 UI 库所需语言能力时）、编辑器 AI（消费/集成）、应用 AI；系统 UI 归 `Man-ui-pure-system` 仓库；嵌入式 UI 归 `Man-ui-embedded`  
>
> **2026-12-19 编辑器 UI 合并（ED-52，用户决定）**：**编辑器 UI 库并入本仓库（应用 + 编辑器 UI 库）**；编辑器 UI 需求与专用控件见 `Man应用ui库\docs\editor-ui-requirements.md`（原编辑器 06 §3.5/§3.8；单一来源）；编辑器仓库只保留编辑器产品/工作台集成，不写 UI 库、不另立编辑器 UI 仓；三 UI 仓不变（app/system/embedded）；本地目录已改名为 `Man应用ui库`（原 `Man语言ui库``；本清单/仓库为 UI 需求/实现单一来源，编辑器 06 保留集成/架构并指向本仓。
>
> **2026-12-19 用户决定（UI 库拆分；优先于本清单旧表述）**：本仓库/本清单 = **应用 + 编辑器 UI 库**（GitHub `H-ATK/Man-ui-application`，本地 `Man应用ui库`）；**系统 UI 库另开仓库：`H-ATK/Man-ui-pure-system`**（本地 `pure系统ui库`（已初始化）；系统 UI/桌面壳/合成器/U3/U4/Pure 系统 UI 等归系统 UI 仓库）；**嵌入式 UI 库另开仓库：`H-ATK/Man-ui-embedded`**（本地 `embedded系统ui库`，2026-12-19 建；嵌入式显示/HMI 归嵌入式 UI 仓库；应用/系统/嵌入式三仓不混用）。因此本清单只规划**应用 UI**（U0–U2 等，应用/编辑器用）；旧文中“Pure/系统与编辑器共用同一套 man-ui core”“系统 AI 消费 man-ui 发布包”“U3/U4 交接”等按拆分决定理解：**系统 UI 不再由本仓库承接**；共享边界待系统 UI 仓库建立后另定。
> 权威顺序：本清单 + `Man应用ui库\AGENTS.md` + `Man语言设计文档\17` 的 U 轨道；语言能力/缺口以 `Man语言设计文档\01 §4.3 / 17 §3.2.16 / 22 GAP-01..27 / 23 章（并发）/ 24 章（平台契约）` 为准；Gate-L 的 **GL-08/GL-09/GL-10** 是 UI 库/编辑器/Pure 的共同前置。  
> 本清单（拆分后，2026-12-19 编辑器 UI 合并后）规划**应用 + 编辑器 UI** 的 U1/U2（编辑器 UI 需求见 `docs/editor-ui-requirements.md`）；U3/U4 系统桌面集成归系统 UI 另仓；嵌入式 UI 归 `Man-ui-embedded` 另仓；U5 无障碍/商店增强按三仓后续分配。
> **动画/画布/启动动画边界（2026-12-14 新增）**：U1 提供**动画原语 + 2D Canvas 核心**；U3 合成器负责系统级动画（窗口/任务栏/切换）；**开机动画由 Pure 启动阶段负责**，UI 库只提供可复用的 `no_std` Canvas/DisplayList 核心，不实现 bootloader/开机流程。详见 §5.4.2–§5.4.3。  
> **用户要求（2026-12-14）**：编辑器 UI 与 Pure 系统 UI **都必须用 Man 写**；Rust/TS 只能存在于一次性 prototype，**不得进入最终 UI 核心或发布包**。  
> **开放与商业**（2026-12-14 澄清）：man-ui 全部开源（许可证与语言一致，最终 MIT）；**不圈钱、不做闭源收费墙/账号遥测锁定**；护城河来自 Man 语言根基 + 垂直整合 + 开源可自持，不来自封闭生态。Pure/编辑器面向实际使用，先自用、再让其他用户用，给市场多一个选择。

---

## 0. 一句话目标

做一个**独立、可移植、Man 语言实现**的 UI 核心库 `man-ui`：

- 先跑 host backend（Windows/Linux），不等待 Pure 系统的合成器；
- 编辑器 E5 与应用只依赖它的**发布包**；系统 UI 消费系统 UI 另仓发布包；
- 不把 UI 源码塞进语言仓库、编辑器仓库或系统仓库；
- 不靠 Rust/TypeScript 当最终 UI 核心。

> **编辑器 UI 合并后的 U1/U2 范围（ED-52）**：本清单的 U1/U2 同时覆盖**应用 + 编辑器 UI**。编辑器 UI 需求/专用控件（Dock/Split/TabStrip/Tree/Table/CodeEditor/Menu/Dialog/Toast/Tooltip/Scrollbar/StatusBar/Theme/Icon/Text/IME/Clipboard/DnD/A11y 等，MU-REQ-01..22）以 `Man应用ui库\docs\editor-ui-requirements.md` 为单一来源；U1 提供 Canvas/DisplayList/布局/主题/文本/图标/基础控件，U2 提供编辑器专用控件/工作台能力/host backend（按 MU-REQ 与用户目标）；编辑器仓库只做产品/工作台集成，不写 UI 库；U3/U4 系统桌面仍归系统 UI 另仓。

---

## 1. 边界与所有权

| 角色 | 负责 | 不负责 |
|---|---|---|
| UI 库 AI | `Man应用ui库` 的 U1/U2 源码、测试、发布包（**含编辑器 UI**） | 编译器、编辑器功能、系统内核；不写编辑器产品功能 |
| 语言 AI | 在 `Man语言开发` 补 UI 需要的语言能力（L8/L9） | 不写 `Man应用ui库` 的控件/布局/渲染源码 |
| 编辑器 AI | E0–E5 编辑器、工作台集成；消费应用+编辑器 UI 库发布包 | 不复制控件、不写 UI 库/不另立编辑器 UI 仓；MU-REQ 需求归本仓 |
| 系统 UI AI | U3 桌面壳 / U4 GPU 集成；消费系统 UI 仓库发布包 | 不把应用 UI 源码搬进系统树 |
| 所有 AI | 读本清单、登记缺口、保持边界 | 不用路径依赖/submodule/源码复制绕过 |

**硬规则：**

- U1/U2 源码（含编辑器 UI）只在 `Man应用ui库`。
- 编辑器 UI 需求/专用控件在 `docs/editor-ui-requirements.md`；编辑器 06 只保留集成/架构上下文；不另建编辑器 UI 仓。
- 编辑器/系统只依赖 semver 发布包；不复制源码、不用 `../` 路径依赖。
- 语言仓库不为 UI 加“专用语法”；缺能力登记到语言 OQ。
- UI 库不 import 编译器 crate、不读 AST、不依赖编辑器内部结构。
- 最终核心必须是 Man；Rust/平台 shim 只允许 `prototype/` 或 `backend/` 薄封装，且必须可替换。

---

## 2. 当前前置（2026-12-14 校准，失效数字不看这里，看 `status/manifest.json`）

| 前置 | 状态 | 对 UI 的影响 |
|---|---|---|
| 语言 1.0 语义 | 🟡 冻结（带 waiver），**但 Gate-L 未过、1.0 未发布** | 语法基本可依赖；不要写“已发布/生产可用” |
| L8 核心（切片/`str`/`String`/`Vec`/`Result`/`Option`/`?`/原子/分配器/`#[no_alloc]`） | 🟡 核心 v1 已落地（整阶段未收口） | U1/U2 可用的容器基础已在；`HashMap`/`Box`/完整 std 未做 |
| L9 核心（函数指针/`dyn Trait`/`dyn Fn`/捕获闭包） | 🟡 核心已收口 | 回调可用 `fn` 指针/`&dyn Fn`；**仍没有 `Box<dyn>`、没有用户泛型** |
| RAII/Drop 全语义（GL-04a） | 🟡 部分（`drop(v)`/move/部分隐式 Drop；Drop trait/泛型 move/panic=abort 未做） | UI 资源（字体/纹理/窗口）目前需**显式 close/deinit**；不得依赖自动 Drop |
| 并发/内存模型（GL-04c，23 章） | ⬜ 规范已写、实现全 ⬜ | U1/U2 先做**单线程**；不得隐藏线程/隐藏锁 |
| 平台契约/host std（GL-08，24 章） | ⬜ 规范已写、实现全 ⬜（文件/线程/时间/分配器/`PlatformSpec`） | host backend 的窗口/字体/IME/文件都要等它落地；Pure 侧靠 freestanding 契约 |
| 测试运行器 `lanc test` | ❌ **CLI 不存在**（只有 `build/run/check` 等 14 子命令） | U 的“`lanc test` 全绿”无法执行；见 §9，语言侧需补测试运行器或改用外部 harness |
| 包/发布（semver 发布包） | 🟡 `mans.toml`/`lanc pkg` 有；**无 registry**、依赖主要是 path | “编辑器/系统 pin semver 发布包”当前不可实现；先走 dev-latest/tarball + path+lock |
| UI 仓库源码 | ⬜ 无（只有 `AGENTS.md`/`README.md`） | U0 从零开始 |
| host backend | ⬜ 无 | 先 headless/测试 backend；Win/Linux 要等 FFI/链接/字体库方案 |
| 编辑器 E5 | ⬜ 未开始 | 不阻塞 U1/U2；编辑器只提 `MU-REQ` |

**结论（D72 严格串行）**：**Gate-L 通过后才开 U0 代码**；语言未过 Gate-L 前，UI 只读文档/写契约草案，不写实现。U1 需要 Gate-L 内的 L8 容器；U2 的 host backend 需要 **GL-08（24 章）** 的 host std/FFI/原生链接能力；**应用 UI core 必须 host 可跑、保持可移植；是否供系统 UI 复用另定（2026-12-19 拆分：系统 UI 另仓）**；不能把文件/线程/OS 依赖写进 core。

> **中文刚需（P0）**：U2 必须把“中文字体回退 + 中文 IME 基础对接”做成门，不是后置项。复杂 shaping（阿拉伯文/印度文连字）可以延后；CJK 显示和输入法光标跟随不能延后。

---

## 3. 里程碑总览

| 里程碑 | 内容 | 前置 | 出口 |
|---|---|---|---|
| **U0** | 契约、仓库骨架、API 草案、测试 harness、backend trait | **Gate-L**（Gate-L 前只读文档/写草案） | 评审通过，能编译空库/跑空 harness |
| **U1** | 核心原语：几何、颜色、事件、焦点、布局、绘制列表、命中测试、headless backend；**core 无 OS/文件/线程依赖（Pure 可复用）** | U0 + L8 容器 + GL-04a（RAII 部分） | 一个 headless demo 能布局/命中/绘制命令 |
| **U2** | 文本/字体/主题/输入法/剪贴板/拖放/基础控件 + Win/Linux host backend | U1 + **GL-08（24 章 host std/FFI/原生链接）** + 字体/IME 方案 | 编辑器 mock 壳能跑；IME/DPI/主题测试过 |
| **U3** | 桌面壳：窗口/合成器集成（系统侧） | U2 + S4 | 系统窗口里能显示 man-ui 场景 |
| **U4** | GPU/加速后端（系统侧） | U3 | 同一场景 CPU/GPU 结果一致 |
| **U5** | 无障碍/商店增强 | U2 + U3 | 语义树、键盘导航、商店要求 |

> U1/U2 是**本清单重点**；U3/U4 只定义交接契约，不在 UI 库仓库实现。

---

## 4. U0：契约与骨架（Gate-L 后开始；Gate-L 前只读文档/写契约草案）

### 4.1 文档与契约

- [ ] `README.md`：项目定位、U1/U2 范围、非目标、依赖版本。
- [ ] `docs/architecture.md`：分层（core/layout/widgets/text/theme/input/render/backend/a11y）。
- [ ] `docs/api-principles.md`：semver、错误处理、线程模型、分配策略、DPI 单位。
- [ ] `docs/backend-contract.md`：窗口/输入/绘制/字体/剪贴板/IME 的 backend trait 边界。
- [ ] `docs/widget-matrix.md`：MVP 控件、状态、事件、可访问性角色。
- [ ] `docs/test-plan.md`：headless、golden、跨平台、性能、IME/DPI。
- [ ] `docs/ownership.md`：UI/语言/编辑器/系统四方职责与 `MU-REQ` 流程。
- [ ] `docs/release.md`：版本、发布包、`dev-latest`、兼容策略。

### 4.2 仓库骨架

```text
Man应用ui库/
├─ src/
│  ├─ core/          # 几何/颜色/ID/单位
│  ├─ layout/        # 约束/尺寸/布局树
│  ├─ widgets/       # 控件
│  ├─ text/          # UTF-8/字体/行布局
│  ├─ theme/         # token/样式
│  ├─ input/         # 键鼠/IME/焦点/命令
│  ├─ render/        # display list/伤害区/裁剪
│  ├─ backend/       # headless + win/linux host
│  └─ a11y/          # 语义树（U2 最小，U5 完整）
├─ tests/            # 单元/集成/场景
├─ examples/         # 最小 demo（正式示例）
├─ docs/
├─ mans.toml
└─ AGENTS.md
```

- [ ] `mans.toml`：包名 `man-ui`、版本 `0.1.0`、edition 1、依赖 `lanc` 最低版本。
- [ ] 空库能 `lanc build`，无警告；**测试走外部 harness**（`lanc test` 当前不存在，语言侧需求见 §9）。
- [ ] 不引入 Rust/Node 构建；如必须平台 shim，放 `backend/platform/` 并写清替换计划。
- [ ] `.gitignore`/`.gitattributes` 与四仓一致（LF、产物外置、D54）。

### 4.3 U0 验收

- [ ] API 草案评审通过（至少语言/编辑器/系统各一名 AI 看边界）。
- [ ] `docs/widget-matrix.md` 覆盖编辑器 06 章 §3.5 的 MVP 控件需求。
- [ ] `docs/backend-contract.md` 能让 Win/Linux 两套 backend 不污染 core。
- [ ] 空库在 Windows/Linux 都能构建（Linux 可先用 QEMU/Alpine）。
- [ ] 本清单与 `Man应用ui库\AGENTS.md` 一致，无冲突。

---

## 5. U1：核心原语（L8 基础容器可用后）

### 5.1 核心类型

- [ ] `Point`/`Size`/`Rect`/`Insets`/`Constraints`（逻辑像素，整数或定点，禁止隐式 float 布局）。
- [ ] `Color`（sRGB + alpha）、`CornerRadius`、`Stroke`。
- [ ] `WidgetId`/`NodeId`（稳定、可持久化、可测试）。
- [ ] `Unit`/`Dpi` 换算：逻辑像素 ↔ 物理像素，缩放 100%–300%。
- [ ] 错误类型：布局/后端/无效参数；不使用 panic 代替可恢复错误。
- [ ] **内存/所有权（v1 约束）**：没有 `Box`、没有用户泛型、没有完整 Drop trait → 节点/文本/字体/纹理用 **arena/槽位 + 稳定 ID**；禁止把堆对象裸指针当所有权；资源显式 `close/deinit`（GAP-06），热路径 `#[no_alloc]`（已实现）。
- [ ] **平台隔离**：core/layout/render 不出现窗口/文件/线程/OS 类型和句柄；backend 只经 trait + C ABI 注入。
- [ ] **线程模型**：UI 库不创建线程、不隐藏锁；事件循环由调用方（编辑器/系统）驱动；多线程渲染后置。见 23 章。
- [ ] **portable**：core 保持无 OS 依赖、可编到 freestanding；host 依赖只允许出现在 backend。**是否供系统 UI 复用另定（2026-12-19：系统 UI 另仓）**。

### 5.2 事件与焦点

- [ ] 归一化事件：`PointerMove/Down/Up/Wheel`、`KeyDown/Up`、`TextInput`、`Ime*`、`FocusIn/Out`、`Scroll`。
- [ ] 键位只传“逻辑键 + 修饰键 + 文本”，不把 OS 扫描码泄漏给控件。
- [ ] 焦点树：唯一 owner、Tab 顺序、焦点环、禁用态。
- [ ] 事件路由：捕获/目标/冒泡三阶段；命中测试只走可见+可交互节点。
- [ ] 命令 ID：控件不硬编码快捷键；快捷键→命令→处理器（为 E5 命令面板做准备）。
- [ ] **不依赖 `Box<dyn Fn>`**：v1 用命令 ID/事件队列/函数指针注册；`&dyn Fn` 可用但只在借用期有效；需要存储回调时用 arena 槽位/函数指针；L9 后再加闭包适配。

### 5.3 布局

- [ ] 布局模型：`Row`/`Column`/`Stack`/`Grid`/`Scroll`/`Splitter` 的最小集。
- [ ] 约束：min/max、固定/权重、padding/margin、gap、对齐。
- [ ] 固有尺寸（intrinsic size）与文本测量接口。
- [ ] 布局只做数据计算，不绘制、不读系统 API。
- [ ] 溢出/裁剪/滚动范围语义；越界不静默错值。
- [ ] 布局快照可序列化（测试/调试/持久化）。

### 5.4 渲染命令与命中

- [ ] `DisplayList`：矩形/圆角/边框/文本/图标/图片/裁剪/变换（最小集）。
- [ ] 伤害区（damage）与重绘；禁止每帧全量重绘作为默认。
- [ ] 绘制顺序/z-order/裁剪栈。
- [ ] 命中测试与 pointer capture。
- [ ] headless backend：把 display list 输出为可比较的场景 JSON/哈希（不把大图入库）。
- [ ] 性能预算：1000 节点布局 ≤ 2ms、命中 ≤ 0.5ms（参考机，U1 记录基线）。
- [ ] **资源生命周期**：字体/纹理/backend 资源必须 `init → use → close/deinit` 成对；无自动 Drop 前用测试钩子查泄漏；跨帧缓存有上限与释放路径。

#### 5.4.1 编辑器脏区重绘契约（U1 必做）

> 对应 `docs/backend-contract.md` 第 4 节。编辑器负责输入/文本模型，UI 库负责布局/绘制；**编辑器绝不直接调平台 API 重绘**。

- [ ] `invalidate_rect(rect, reason)`：已知区域的保守伤害区（可多画，不能少画）。
- [ ] `invalidate_node(node_id)`：控件状态变化，由 UI 展开到实际矩形。
- [ ] `invalidate_text_range(surface_id, start_line, end_line, reason)`：文本编辑/装饰变化，由 UI 展开到行、光标、选区、gutter、minimap。
- [ ] `request_layout()` / `request_paint()`：只标脏，不立即绘制；同一帧内合并。
- [ ] 帧生命周期：`begin_frame → apply_input → layout → paint → present`；编辑器只提交意图，backend 负责呈现。
- [ ] 合并规则：同一节点/区域多次失效只保留并集；滚动/选择/光标移动单独失效。
- [ ] 强制全量的场景：窗口 resize、DPI/字体/主题变化、布局不确定、后端恢复。
- [ ] 测试：输入一个中文字符（IME 提交）只伤害当前行/光标区域；滚动一行只伤害可视区；选择变化只伤害选区；不得默认全量重绘。
- [ ] 性能记录：编辑面 60fps 下，单字符输入伤害面积/帧时间有基线。

### 5.4.2 动画（U1；系统组件动画的基础）

> 目标：系统组件动画（开始菜单/通知/窗口过渡/切换）在 U3 合成器层使用；UI 库提供时间线/属性动画/缓动，**不创建线程、不读系统时钟、不隐藏分配**。

- [ ] 帧时钟接口：调用方传 `now`/`dt`（单调时间由 backend/系统提供）；UI 库只推进时间线。
- [ ] 属性动画最小集：`opacity`/`transform`/`color`/`size`/`scroll`；可中断、可组合。
- [ ] 时间线/关键帧/缓动（linear/ease-in/out/in-out）；时长/延迟/重复/反向；减少动画倍率。
- [ ] 与布局/绘制协作：动画只标脏/请求重绘，**不直接调 backend/不每帧全量重绘**。
- [ ] 内存：动画对象走 arena/槽位/稳定 ID；热路径 `#[no_alloc]`；无每帧堆分配（测试断言）。
- [ ] 无障碍：系统“减少动画”开关；动画不阻塞输入/焦点；不隐藏关键状态变化。
- [ ] 测试：确定性帧快照、时间线边界（0/结束/中断）、无分配热路径、CPU/GPU 后端结果一致（U4）。

### 5.4.3 2D Canvas（U1/U2；可被 Pure 启动动画复用）

> 目标：给系统组件、图表、开机动画提供统一 2D 绘制核心；**Canvas 不依赖窗口/文件/线程/字体/IME**，`no_std` 可编。

- [ ] Canvas 2D 最小集：矩形/圆角/线/路径（move/line/quad/cubic/close）/填充/描边/变换（translate/scale/rotate）/裁剪/透明度/图片/离屏 surface。
- [ ] 绘制列表与 Canvas 的关系：Canvas 生成/消费 `DisplayList`；backend 只提供 surface/纹理/提交。
- [ ] 资源：图片/纹理/字体用句柄 + arena；跨帧缓存上限/释放路径；无隐式分配。
- [ ] 文本：可选（U2 起）；Canvas 核心不依赖字体/IME；文本走 text/backend。
- [ ] **启动动画边界**：Pure bootloader/启动服务负责 framebuffer 初始化、资源加载、帧时序、从 boot 到 compositor 的交接；UI 库只提供 `no_std` Canvas/DisplayList 核心。**UI 库不实现 bootloader、不读磁盘、不管理启动流程。**
- [ ] 验收：headless Canvas 输出快照/哈希；CPU 与 U4 GPU 后端结果一致；Pure 启动阶段可复用同一 Canvas 核心（不依赖 host）。

### 5.5 U1 验收

- [ ] headless demo：嵌套 Row/Column/Scroll/Splitter + 命中/焦点/滚动。
- [ ] 单元测试覆盖：布局约束、溢出、命中、焦点、DPI、伤害区。
- [ ] 测试 harness 全绿（语言侧若补 `lanc test` 则改用之）；无 `unwrap()` 式静默失败。
- [ ] 同一场景在 headless 与未来 Win/Linux backend 的 display list 语义一致。
- [ ] 代码里没有编译器/编辑器/系统源码依赖。

---

## 6. U2：文本、主题、输入、控件、host backend

### 6.1 文本与字体

- [ ] UTF-8 文本模型；字节索引 ↔ 字符/字素边界明确（v1 至少字节/标量边界，复杂 shaping 后置）。
- [ ] **中文字体回退（U2 P0）**：默认字体 + CJK 回退链（如 Microsoft YaHei/Noto Sans CJK/Source Han Sans 的可用子集）；缺字不能静默画 tofu，必须有可见降级/诊断。
- [ ] 字体加载/回退：默认字体、CJK 回退、等宽字体；字体缺失可见降级。
- [ ] 行布局/换行/省略号/对齐；代码编辑面的等宽字体路径。
- [ ] 文本测量缓存；测量结果与 DPI 绑定。
- [ ] **中文 IME 基础（U2 P0）**：组合开始/更新/提交/取消；组合文本预览；光标跟随；候选窗定位由 backend 提供；提交作为一个 undo 组。
- [ ] IME 组合文本预览/提交/取消；候选窗定位由 backend 提供。
- [ ] 剪贴板/拖放最小集（文本优先）。

### 6.2 主题与视觉 token

- [ ] token 角色：背景/表面/文本/边框/强调/危险/警告/成功/禁用/焦点/选择/未使用灰。
- [ ] 颜色/间距/字号/行高/圆角/阴影/动画时长。
- [ ] AS 风格暗色主题一份（默认）。
- [ ] 主题热切换；控件不硬编码颜色。
- [ ] 高对比/减少动画开关（至少接口）。

### 6.3 基础控件（MVP）

> 只做编辑器 E5 和系统 U3 真正需要的；每加一个控件必须有状态/事件/可访问性/测试。

- [ ] 容器：Panel、Tabs、Splitter、ScrollView、Toolbar、StatusBar。
- [ ] 展示：Label、Icon、Image、Progress、Tooltip、Toast。
- [ ] 输入：Button、Checkbox、Radio、Toggle、TextInput、SearchBox、Dropdown、Slider。
- [ ] 集合：List、Table、Tree（最小展开/选择/虚拟滚动）。
- [ ] 浮层：Menu、ContextMenu、Dialog、Popup。
- [ ] 编辑器专用原语：文本绘制面、Gutter、Minimap 容器、装饰层接口（代码编辑逻辑仍归编辑器）。
- [ ] 每个控件：禁用/焦点/悬停/按下/键盘操作；不得只有鼠标路径。

### 6.4 host backend（**最终实现必须是 Man**）

- [ ] **Man-only 最终实现**：backend 用 Man 写，经 `extern "C"` 调 Win32/X11/Wayland/DirectWrite/FreeType 等 C ABI；Rust/TS shim 只允许一次性 prototype，**不得进入发布包**。
- [ ] **原生链接前置**（语言侧未做，GAP-10/20）：需要 `#[link]`/link flags/import lib 支持，才能链 `user32/gdi32/dwrite/freetype/x11`；当前只有最小 C ABI 符号，UI 侧先登记为语言需求。
- [ ] `Backend` trait：窗口创建/销毁、事件泵、DPI、字体、绘制提交、剪贴板、IME、光标。
- [ ] Windows：Win32 窗口 + DirectWrite/Direct2D 或 GDI（先选一条，写清取舍）。
- [ ] Linux：X11 或 Wayland（先选一条）+ FreeType；Wayland 后置可接受。
- [ ] backend 不泄漏句柄给 core/widgets；core 不出现 `windows`/`x11` 类型。
- [ ] 无窗口 headless backend 用于 CI。
- [ ] 崩溃/设备丢失/字体缺失的降级路径。

### 6.5 可访问性最小集

- [ ] 语义节点：role/name/value/state/actions。
- [ ] 键盘可达性：Tab/Shift+Tab、Enter/Space、Esc、方向键。
- [ ] 焦点可见；屏幕阅读器接口先留 backend hook（U5 完整）。
- [ ] 颜色不是唯一状态表达（禁用/错误/选中要另有文本/形状）。

### 6.6 U2 验收

- [ ] 编辑器 mock 壳：左/中/右/底四区 + Tabs + 文本输入 + 菜单 + 状态栏。
- [ ] **中文门（P0）**：Windows 微软拼音 + Linux fcitx/ibus 各跑一遍：中文注释显示、组合预览、提交、取消、光标跟随、候选窗定位；缺字有诊断。
- [ ] **脏区门（P0）**：IME 提交一个中文/英文字符只伤害当前行/光标区；滚动/选择/主题切换的伤害区符合契约。
- [ ] Windows 与 Linux 各跑一遍：输入、IME、DPI 125%/150%/200%、主题切换。
- [ ] 测试 harness（或 `lanc test`，若语言侧补齐）+ headless golden 全绿；视觉差异有阈值/人工确认记录。
- [ ] 性能：60fps 场景（编辑面滚动/面板拖动）在参考机达标；记录基线。
- [ ] 应用 UI 发布包可被应用/编辑器消费（**当前先走 dev-latest/tarball + `mans.lock`；registry/semver 发布尚未实现，见 §9/GAP-09/11**），不需要源码。系统 UI 另仓发布包不在此列。

---

### 6.7 可移植性 / 旧“Pure/无 OS 复用同一 core”说明（2026-12-19 拆分：系统 UI 另仓）

> 2026-12-14 原要求：编辑器 UI 与 Pure 电脑系统 UI **都用 Man 写**，且共用同一套 `man-ui` core。**2026-12-19 用户拆分：本仓库 = 应用 UI 库；系统 UI 库另开仓库**。因此下面“core 无 OS 依赖”仍作为应用 UI 的可移植性要求保留；**系统 UI 是否复用同一 core、及 freestanding/系统 UI 验收归属，由系统 UI 仓库后续确定**；本仓库不替系统 UI 承诺。

- [ ] **core 无 OS 依赖**：`core/layout/events/render/text/theme` 不得使用 `fs`/`thread`/`time`/窗口句柄/文件描述符；只依赖语言 core 子集 + arena/allocator + 24 章 `PlatformSpec`。
- [ ] **backend 可替换**：host（Win/Linux）与 freestanding（framebuffer/input，U3/系统侧实现）同一 `Backend` trait；core 不出现 `windows`/`x11`/`fd` 类型。
- [ ] **事件循环由调用方驱动**：UI 库不创建线程、不隐藏锁；帧循环/输入由调用方 backend 提供（系统 UI 另仓自行决定）。
- [ ] **语义一致**：同一场景在 headless / host / freestanding 的 display list 语义一致（测试）。
- [ ] **语言前置**：core/alloc 目标（24 章）、`PlatformSpec`、`#[cfg]`/package feature **当前未实现**（GAP-09/20）→ 先用“目标能力 + backend trait”分离，不依赖 feature 开关；等语言补 feature/no_std 后再升级。
- [ ] **验收**：U1 core 能在 `--freestanding` 下 `lanc build` 通过（无 OS 符号），至少一个 headless/freestanding 场景测试；U2 host backend 不得成为 core 的编译依赖。

---

## 7. U3/U4 交接（2026-12-19 起：系统 UI 另仓；本仓库不实现）

- [ ] U3 桌面壳：窗口管理、合成器集成、输入焦点、剪贴板/拖放、系统菜单。
- [ ] U3 系统动画：窗口打开/关闭/最小化/切换、任务栏/开始菜单/通知动画；帧时钟/VSync/deadline；**系统动画策略在 shell/compositor，不在 UI 库 core**；启动动画到合成器的交接由 Pure 启动服务负责。
- [ ] U4 GPU：纹理/图集/渲染目标/VSync；与 CPU backend 输出一致；动画图层合成结果与 CPU 一致。
- [ ] U4 动画性能：帧预算/掉帧可观测；GPU 后端不得改变动画语义（同一时间线同一画面）。
- [ ] 系统 UI 另仓消费自己的发布包；不得把应用 UI（本仓库）源码放进系统树。
- [ ] U3/U4 的契约由系统 UI AI 维护（系统 UI 另仓）；应用 UI 库只提供自己的 backend/render 接口。
- [ ] U3/U4 不反向要求 U1/U2 加系统专用 API；需要时走 `MU-REQ`。

---

## 8. U5：无障碍/商店增强（后置）

- [ ] 完整语义树/屏幕阅读器桥。
- [ ] 键盘导航全覆盖、焦点陷阱、快捷键冲突检测。
- [ ] 高对比/大字体/减少动画/色盲安全。
- [ ] 商店/打包要求（如未来需要）。

---

## 9. 语言能力请求（语言 AI 必须跟着做）

UI 库缺语言能力时，**不要在 UI 库里用 Rust/脚本绕过**；登记到语言路径。

| UI 需要 | 语言能力 | 当前状态（2026-12-14 校准，细节以 `status/manifest.json` 与语言文档为准） | 处理 / GAP |
|---|---|---|---|
| 字符串/容器 | L8 `String`/`Vec`/切片/`Option`/`Result`/`?` | 🟡 核心 v1 已落地、整阶段未收口；`HashMap`/`Box` 未做 | 直接用；UI v1 不用 `Box`/`HashMap`，节点用 arena/索引；L8 余项 |
| 错误传播 | `Result`/`?` | ✅ 已实现 | 直接用；错误类型自定义；OOM 语义见 GAP-17 |
| 回调/事件 | `fn` 指针/`&dyn Fn`/捕获闭包 | 🟡 可用；**无 `Box<dyn Fn>`、无用户泛型** | 函数指针/命令 ID/arena 槽位；GAP-05 |
| 内存代管 | RAII/Drop | 🟡 GL-04a 部分（Drop trait/泛型 move/panic=abort 未做） | 资源显式 `close/deinit`；GAP-06 |
| 分配 | 分配器/`Region`/`#[no_alloc]` | 🟡 `#[no_alloc]` 已实现；allocator/`Region` 全 ⬜（24 章目标） | 热路径 `#[no_alloc]`；GAP-17/20 |
| 线程模型 | 单线程事件循环 | ✅ 设计约束（UI 不创建线程） | U1/U2 单线程；23 章 |
| 多线程/同步 | `Send`/`Sync`/线程/锁 | ⬜ GL-04c（23 章规范已写、实现 ⬜） | 后置；GAP-03 |
| host std | 文件/线程/时间/进程 | ⬜ GL-08（24 章目标） | U2 backend/编辑器前置；GAP-20 |
| 原生链接/FFI | `extern "C"` + `#[link]`/link flags/import lib | ✅ 最小 C ABI；**`#[link]`/link flags/import lib 未做** | backend 前置；GAP-10/20 |
| Unicode/字体 | `char`/`str` 基础；文本 API/字体加载 | ✅ 基础；Unicode 文本 API/字体加载 ⬜ | 24 章文本契约；字体经 C ABI；GAP-20 |
| 测试运行器 | `lanc test` | ❌ CLI 不存在 | 外部 harness；语言侧补（GAP-20/新需求） |
| 包/发布/feature | `mans.toml`/`lanc pkg`/semver/feature/`no_std` 开关 | 🟡 `mans.toml`/pkg 有；**registry/feature/`#[cfg]` 未做** | 先 path+`mans.lock`+tarball；GAP-09/11/20 |
| 用户泛型 | 泛型 | ⬜ GAP-05 | v1 非泛型 API + arena；不提前引入 |
| unsafe/像素缓冲 | 裸指针/`unsafe`/`repr(C)`/对齐 | ✅ 已有（freestanding/MMIO 基础） | CPU rasterizer 可用；遵守边界检查成本 |

**语言 AI 规则：**

- 开发 UI 库所需语言特性时，先读本清单 §9、`Man应用ui库\AGENTS.md`、语言 `01 §4.3`、`17 §3.2.16`、`22 GAP`、`23/24 章`；
- 只在 `Man语言开发` 改语言/编译器，不写 UI 控件；
- 每补一个能力，更新本清单状态、语言 17/19 章与 `status/manifest.json`；
- 不做“UI 专用语法”；不为 UI 提前引入不稳定的泛型/trait；
- **U1 开工门** = Gate-L；**U2 host backend 开工门** = GL-08（host std/FFI/原生链接）落地；未过门不写代码。

---

## 10. 测试矩阵

| 层 | 测试 | 工具/方式 |
|---|---|---|
| core | 几何/单位/DPI/颜色 | 单元测试 |
| layout | 约束、min/max、溢出、滚动、嵌套 | 单元 + 快照 |
| event | 命中、焦点、Tab、pointer capture | 单元 + 事件序列 |
| render | display list、裁剪、z-order、伤害区 | headless JSON/哈希 |
| text | UTF-8 边界、换行、省略、字体回退 | 单元 + 样张 |
| IME | 组合/提交/取消/候选定位 | 手工 + backend mock |
| platform | Win/Linux 输入/DPI/字体 | 集成 |
| a11y | role/state/键盘 | 语义树快照 |
| perf | 60fps、1000 节点布局、滚动 | 基准脚本 |
| fuzz | 事件/文本/布局输入 | 固定种子 + 崩溃检查 |

**规则：**

- 测试产物（截图/大图/日志）不进 Git；放 `Man大文件`/`Man本地文件`。
- 小型 golden scene JSON/哈希可入库；大 PNG 用生成脚本 + 哈希。
- 每个 `Ty`/控件新增必须有回归测试；无测试不算完成。

---

## 11. 性能预算（U1 基线，U2 收紧）

| 项 | 目标 | 备注 |
|---|---|---|
| 帧时间 | 60fps（16.6ms），目标 120Hz 可选 | 编辑面滚动/面板拖动 |
| 布局 | 1000 节点 ≤2ms | 参考机，记录 CPU |
| 命中 | ≤0.5ms | 同一场景 |
| 分配 | 热路径尽量 0 分配 | 用 `#[no_alloc]` 标可标函数 |
| 启动 | UI 库初始化 ≤50ms | 不含字体首次加载 |
| 内存 | 场景基线可解释 | 记录节点/纹理/字体缓存 |

---

## 12. 发布与兼容

- [ ] `man-ui` semver；U1/U2 API 破坏性变更升主版本。
- [ ] 发布包含：源码包/编译产物（按 D52 走 Release，不入库）、`mans.toml`、LICENSE、CHANGELOG。
- [ ] 编辑器/系统 pin `man-ui` 版本；不跟随 main 浮动。
- [ ] `docs/compat.md`：最低 `lanc`/std 版本、平台矩阵。
- [ ] CI：Windows/Linux headless 测试；U2 后加 GUI smoke；不依赖系统 LLVM（用 Man full 包）。

---

## 13. 协作流程（MU-REQ）

编辑器/系统需要新控件或行为时：

1. 提 `MU-REQ-<编号>`：场景、API 草案、事件、可访问性、性能预算、验收。
2. UI 库 AI 评估：是否 U1/U2、是否重复、是否需语言能力。
3. 进本清单/里程碑；不直接改编辑器/系统源码绕过。
4. 实现 + 测试 + 文档 + 发布包；编辑器/系统升级 pin。
5. 关闭请求，记录版本。

禁止：

- 编辑器复制控件源码；
- 系统把 UI 源码搬进系统树；
- UI 库依赖编辑器内部模型；
- 为了赶进度用 Rust/TS 写“临时控件”并留在最终产品。

---

## 14. 风险

| 风险 | 影响 | 缓解 |
|---|---|---|
| **语言 Gate-L/GL-08 未过** | U1/U2 无法开工或大量返工 | 严格 D72：Gate-L 前只写契约草案；U2 host backend 等 GL-08；不抢跑 |
| **host std/FFI/原生链接缺失** | backend 写不了（窗口/字体/IME 都是 C ABI） | 先 headless；语言侧按 24 章/GAP-20 补 host std 与 `#[link]`/link flags；UI 只登记需求 |
| **core 被 host 依赖污染** | Pure UI 无法复用 man-ui | §6.7 验收：core `--freestanding` 可编译、无 OS 符号；backend 只在边界 |
| **`lanc test` 不存在** | “测试全绿”无法执行 | 外部 harness 先行；语言侧补测试运行器（GAP-20/新需求） |
| **包/registry/feature 缺失** | 编辑器/系统无法用 semver 消费 | 先 dev-latest tarball + `mans.lock` + path；GAP-09/11/20 |
| **RAII/Drop 未完成** | 字体/纹理/窗口资源泄漏或 double close | 显式 `close/deinit` + 泄漏测试；GAP-06 |
| L8/L9 余项延迟 | U1/U2 无法开工 | U1 只依赖已落地的 L8 核心；不用 `Box`/泛型 |
| 文本/IME 复杂度被低估 | U2 延期 | CJK 回退 + IME 基础是 U2 P0；复杂 shaping 后置，但不能拿“后置”当借口不做中文 |
| 字体授权/体积 | 发布包风险 | 只用可再分发子集 + 许可清单；字体缺失可见降级 |
| 脏区接口没对齐 | 编辑器与 UI 互相甩锅/全量重绘 | U1 先定 `docs/backend-contract.md` 第 4 节；单字符/滚动/选择测试 |
| 平台 backend 分叉 | 两套行为 | backend trait + headless 一致性测试 |
| 控件范围膨胀 | 做不完 | MVP 控件表；`MU-REQ` 准入 |
| 性能不达标 | 编辑器卡顿 | 预算门 + 基准；伤害区/虚拟滚动 |
| 语言能力不足 | 用 Rust 绕过 | 登记语言 OQ；禁止最终核心 Rust |
| 四产品边界被破坏 | 源码漂移 | 只依赖发布包；CI 扫描 `../`/复制 |

---

## 15. 完成定义（U1/U2）

- [ ] U1/U2 源码只在 `Man应用ui库`，无编译器/编辑器/系统源码依赖。
- [ ] 测试 harness（或 `lanc test`，若语言侧补齐）+ headless + Win/Linux 集成测试全绿。
- [ ] 编辑器 mock 壳和系统 demo 能消费发布包（当前先 tarball+lock；registry 就绪后 semver）。
- [ ] 文本/IME/DPI/主题/键盘导航/可访问性最小集通过。
- [ ] 性能预算达标并有基线记录。
- [ ] **core 可 `--freestanding` 构建**（无 OS 符号）；同一场景 headless/host/freestanding 语义一致（§6.7）。
- [ ] **资源生命周期**：字体/纹理/窗口资源 `close/deinit` 成对、无泄漏测试通过（无 Drop 前）。
- [ ] 文档/API/CHANGELOG/发布包齐全。
- [ ] **发布包内 UI 核心与 backend 胶水全部是 Man**；C 库（FreeType/DirectWrite 等）只作外部依赖；Rust/TS 不进发布包。

---

## 16. 现在按什么顺序做

1. **语言环先关 Gate-L**（01/17/22/23/24；GL-04a 收尾、GL-04c、GL-08）。Gate-L 前 UI 只写契约草案，不建仓写代码。
2. **U0（Gate-L 后）**：写 `docs/architecture.md`、`backend-contract.md`、`widget-matrix.md`、`test-plan.md`；建空库（`lanc build` 绿）。
3. **U1**：core → layout → events/focus → display list/hit → headless demo；**core 保持无 OS 依赖**（§6.7）。
4. **U2 前置 GL-08**：先补 host std/FFI/原生链接（语言侧），再做 text/font → theme → 控件 → Win/Linux backend → 中文 IME/字体门 → 编辑器 mock 壳。
5. **U3/U4**：系统 UI 另仓接手；应用 UI 库只维护自己的 backend 契约；**原“Pure UI 用同一 core + freestanding backend”的共享方案按 2026-12-19 拆分决定作废/待系统 UI 仓库另定**。
6. **U5**：无障碍/商店增强。

> 任何一步不绿，不进入下一步；任何“先写控件再补类型/布局”的做法都是返工；**U 代码不先于语言 Gate-L，host backend 不先于 GL-08**。
