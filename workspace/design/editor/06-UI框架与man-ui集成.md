# 06 UI 框架与 man-ui 集成
> **2026-12-19 编辑器 UI 合并（ED-52，用户决定）**：编辑器 UI 库合并入**应用开发 UI 库 `Man-ui-application`（本地 `Man应用ui库`）**；本文件 §3.5 的 **MU-REQ-01..22** 与 §3.8 编辑器专用控件需求已合并至 `Man应用ui库\docs\editor-ui-requirements.md`（**单一来源**）；本文件保留编辑器侧 UI 架构/集成/交互说明，若需求冲突以应用 UI 仓/规划清单为准；编辑器仓库不写 UI 库、不另立编辑器 UI 仓。
>
> **2026-12-19 UI 库拆分（用户决定；优先于本目录旧 UI 表述）**：编辑器消费**应用开发 UI 库** `Man-ui-application`（本地 `Man应用ui库`）；**系统 UI 库** `Man-ui-pure-system`（本地 `pure系统ui库`）归 Pure/系统侧，编辑器不消费、不写。旧文 `man-ui`、旧本地名 `Man语言ui库` 在编辑器语境均指应用+编辑器 UI 库；旧“Pure 系统 UI 复用同一 core”作废（系统 UI 另仓；是否共享底层 core 另定）。

> 本章定义**编辑器的 UI 骨架**：窗口怎么分区、控件树怎么搭、输入/IME/DPI/字体怎么接、应用+编辑器 UI 库（`Man-ui-application`，U1/U2）必须提供什么、Man-only 终态怎么验收。
> **路线收口（2026-12-14）**：B 期（Tauri/WebView/Rust 壳）已由 D72 取消，只作历史记录；**Gate-L 通过后 E0 起编辑器全部用 Man**，`bootstrap/` 只允许 mock/probe/夹具/benchmark；**不存在"E0–E4 引导壳与 E5 等价"设计**（旧版 §3.10 已删除）。
> **本章不写 `Man应用ui库\` 源码**（HC-03）；本章 §3.5 是**编辑器侧需求上下文**，规范副本已迁移到应用 UI 仓 `docs/editor-ui-requirements.md`，由 U1/U2 实现与评审。**应用 UI（`Man-ui-application`）core 必须 portable/no_std**；系统 UI 另仓 `Man-ui-pure-system`，旧“Pure 系统 UI 复用同一 core”作废；**host backend 依赖 GL-08（24 章）**。
> 一句话：**布局是数据、控件来自 man-ui、输入先归一到"键 + 修饰键"、渲染按帧预算算**。

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 2026-12-14 收口：纯目标设计；编辑器仓库无源码（`Man编辑器开发/` 只有 `AGENTS.md`） |
| 事实基线 | 状态以 `status/manifest.json` + 语言文档 14/17/18/21/22/23/24 章为准（校准日 2026-12-14）；本章不手写 HEAD/测试数/诊断码 |
| UI 库现状 | ⬜ **`man-ui` 尚无源码、U1/U2 未开工**：core 必须 portable/no_std；host backend 需 **GL-08**；最终 UI 必须 Man，Rust/TS 不进发布包 |
| UI 开发清单 | `C:\Users\20823\Desktop\Man应用ui库-开发规划清单.md`（**v1.1，2026-12-14**：U0–U5、MVP 控件、GL-08/GAP 校准；本章 §3.5 的 `MU-REQ` 已按其校准） |
| 重绘契约 | `Man应用ui库\docs\backend-contract.md` §3–4（**计划，U0 交付**）：编辑器只提交失效意图（文本行/矩形/节点），UI 负责伤害区合并；编辑器不直接调平台 API |
| 上游依赖 | 02（AS 风格与交互总纲）、07（AS 映射与 token 使用说明；**token API/默认值归 man-ui**）、08（文本编辑核心）、23（快捷键/命令/主题 token 速查） |
| 下游依赖 | 09（高亮与语义着色）、10（导航/补全/检查）、11（LSP 客户端）、13（CLI/构建/终端）、17（性能门）、18（测试策略） |
| 平台 | Windows x86_64 + Linux x86_64 优先（单平台优先，见 25 章）；arm64 后置；**macOS 不做** |

## 1. 本章范围

### 1.1 管什么

1. **窗口与分区**：根窗口分区、可拖拽分割、浮动窗口、dock、全屏/聚焦模式、多窗口。
2. **控件契约**：编辑器从 `man-ui` 需要哪些控件、每个控件的 API 形态/事件/性能要求（§3.5）。
3. **输入与文本**：键盘事件模型、IME/输入法组合、剪贴板、拖放、鼠标/触控板、焦点管理、Tab 导航、无障碍。
4. **渲染**：60fps 预算、脏矩形、字体回退、DPI 100%–300%、主题热更新、动画最小化。
5. **编辑器专用控件**：代码编辑面、gutter、折叠、选区/多光标、minimap、diff、搜索替换、问题列表、终端、大纲/面包屑、状态栏。
6. **交互模式**：键盘优先、命令面板、可配置快捷键、双击/拖拽、上下文菜单、拖文件打开。
7. **Man-only 终态**：E0 起无引导壳；E5 后无 WebView/Rust/TS 核心残留（§3.10）。

### 1.2 不管什么

| 不管 | 归谁 | 理由 |
|---|---|---|
| 具体颜色/字号/图标像素值 | 07 章（只做 AS 映射与使用说明；**token API/默认值归 man-ui**） | 本章只给"需要哪些 token 角色"，取值以 man-ui 发布物为准 |
| 文本数据结构（rope/piece table/undo） | 08 章 | UI 只消费"按行取文本 + 变更通知" |
| 协议报文（LSP/DAP/CLI 字段） | 11/12/13 章 | UI 只订阅"诊断/符号/任务状态"的模型化事件 |
| `man-ui` 内部实现 | U1/U2（`Man应用ui库\`） | HC-03；编辑器只提需求、只用发布物 |
| 高亮算法与语义 token 映射 | 09 章 | 本章只留"编辑面需要哪种装饰层"接口 |
| 安装器/更新 | 16 章 | — |

### 1.3 术语

| 术语 | 含义 |
|---|---|
| **zone（区）** | 根窗口的四个停靠区：`LEFT` / `RIGHT` / `BOTTOM` / `CENTER` |
| **panel（面板）** | 一个工具窗口实例（Project/Structure/Problems/…），有 id、标题、图标、zone、可见性 |
| **toolbar（工具条）** | 编辑器顶部/工具窗标题栏的一行按钮；只用图标 + tooltip |
| **编辑器面（editor surface）** | 承载文本的控件；一个 tab 一个实例（或共享池复用） |
| **命令（command）** | 有稳定 id 的可执行动作（例：`tool.format`，命令 ID 以 23 章表为准）；快捷键/菜单/命令面板都指向它 |
| **焦点 owner** | 当前唯一接收键盘事件的控件；`focus ring` 只画在 owner 上 |

## 2. 硬约束映射

| HC | 本章落点 | 违反样子 |
|---|---|---|
| HC-02 最终 Man 写核心+UI | §3.1 分层、§3.10 Man-only 终态；E0 起 UI 层就是 Man + man-ui，`bootstrap/` 只有 mock/probe/夹具/benchmark | 把 Tauri/WebView 壳当产品路径；E5 只换样式不换实现 |
| HC-03 UI 用 man-ui | §3.5 需求清单（只提需求）、§5 落点（`man-ide` 只依赖发布物） | 在编辑器里复制一份 `Man应用ui库\` 的控件源码 |
| HC-04 双平台 | §3.6 IME/剪贴板/拖放分平台、§3.7 DPI/字体、§3.8 终端 shell | 写死 `\` 分隔符、写死 Ctrl 快捷键、假设 `sh` |
| HC-05 AS 风格 | §3.2 分区（左 Project/Structure、中 Editor、右 Inspections/Notifications、底 Tool Windows） | 做成 VS Code 那种左侧活动栏 + 侧边栏 |
| HC-06 未使用灰→白 | §3.8 装饰层接口、§4.2 装饰事件；渲染规则在 07/09 章 | 编辑器在 UI 层做"变量没被用"的推断 |
| HC-07 不自建语言分析 | §3.8 大纲/面包屑/折叠全部标"LSP 优先，词法兜底且标注启发式" | 为了面包屑在编辑器里写一个类型解析器 |
| HC-12 不做 Electron 全家桶 | §3.10 无 WebView/Rust/TS 核心残留验收 | E5 之后仍留 Tauri 运行时 |
| HC-08 协议版本化 | §3.10 Man-only 判据、§4.3 状态栏 `lanc`/LSP 版本字段 | UI 直接读 LSP 私有字段 |
| **路线收口（决定书 §2）** | §3.10：E0 全 Man；Tauri 只历史；`bootstrap/` 仅 mock/probe/夹具/benchmark | 出现"E0 用 Tauri 演示壳"的许可 |

## 3. 规范正文

### 3.1 分层：谁画、谁算、谁管平台

```text
┌──────────────────────────────────────────────────────────────────────┐
│ man-ide（Man）                                                       │
│  ├ ui/shell/        窗口骨架、分区、布局持久化、菜单/命令路由         │
│  ├ ui/panels/       14 个工具窗 + 编辑器宿主（消费 man-ui 控件）      │
│  ├ ui/editor/       代码编辑面装配：gutter/minimap/装饰层/选区        │
│  ├ ui/input/        键位归一、快捷键表、IME 状态机、拖放路由          │
│  └ ui/theme/        AS 映射与 token 使用（token API/值来自 man-ui）   │
├──────────────────────────────────────────────────────────────────────┤
│ man-ui（U1/U2，发布包；编辑器只依赖，不实现）                        │
│  ├ U1 core（portable/no_std，Pure 复用）：几何/颜色/布局/事件/      │
│  │   display list/命中测试/headless backend；无 fs/thread/OS 句柄    │
│  ├ U1 控件：布局容器/树/标签页/表格/文本输入/菜单/对话框/toast/…      │
│  ├ U1 原语：绘制、字体、图标、滚动、命中测试、无障碍语义              │
│  └ U2 host backend（Man + C ABI，需 GL-08）：Win32/D3D 或 GDI、      │
│      X11/Wayland + FreeType；Rust/TS 只允许一次性 prototype           │
├──────────────────────────────────────────────────────────────────────┤
│ 平台：Windows Win32 + DirectWrite/Direct2D；Linux X11/Wayland + FreeType│
└──────────────────────────────────────────────────────────────────────┘
```

> **core 边界（P0）**：`core/layout/events/render/text/theme` **不得**使用 `fs`/`thread`/`time`/窗口句柄/文件描述符，只依赖语言 core 子集 + arena/allocator + 24 章 `PlatformSpec`（GAP-20）；host 依赖只允许出现在 `backend/`。同一场景在 headless/host/freestanding 的 display-list 语义必须一致（man-ui v1.1 §6.7）。

**铁律**：

| # | 规则 | 理由 |
|---|---|---|
| L-1 | 编辑器**不直接调平台 API 画像素**；一切绘制走 `man-ui` 的绘制原语 | 否则 E5 之后仍有"平台残留"，跨平台要写两遍 |
| L-2 | 编辑器**不自己实现控件**；缺控件就提 `MU-REQ`，等 U1/U2 | HC-03；复制控件=第二份 UI 真相 |
| L-3 | 布局是**数据**（`LayoutSpec`），不是硬编码坐标 | 支持拖动、持久化、多窗口、E0↔E5 一致 |
| L-4 | 输入先归一成**命令**，再分发；控件不直接解释按键 | 快捷键可配置 + 命令面板 + 测试可回放 |
| L-5 | 平台差异集中在 `ui/platform/` 一层的适配接口，不散落到面板代码 | HC-04 |

### 3.2 根窗口分区（AS 布局）

```text
┌────────────────────────────────────────────────────────────────────────────────┐
│ menu.bar  文件 编辑 视图 导航 构建 运行 调试 工具 帮助              h = 28px  │
├────────────────┬──────────────────────────────────────────┬────────────────────┤
│ LEFT zone      │ CENTER zone                              │ RIGHT zone         │
│  Project       │  ┌ tab: main.man ×  │ lib.mans ● │ +    │  Inspections       │
│  240–320px     │  ├──────────────────────────────────────┤  280–360px         │
│  (tree)        │  │ breadcrumb  src › main.man › main    │  (按规则分组)      │
│                │  ├──────────────────────────────────────┤                    │
│  ── splitter ──│  │ 1 │ fn main() i32 {                  │  Notifications     │
│  Structure     │  │ 2 │     let x = 1                    │  (历史 + 清空)     │
│  (outline)     │  │ 3 │ }                                │                    │
│                │  │           minimap 80–120px（可关）    │                    │
├────────────────┴──────────────────────────────────────────┴────────────────────┤
│ BOTTOM zone:  Build │ Run │ Debug │ Terminal │ Problems │ VCS⬜   200–300px   │
├────────────────────────────────────────────────────────────────────────────────┤
│ status.bar  行:列 │ 编码 │ 换行 │ Man │ lanc 0.x │ LSP ● │ ⚠ 2 ✖ 0 │ target  h=24│
└────────────────────────────────────────────────────────────────────────────────┘
```

**尺寸与约束**（精确像素值/颜色在 07 章；这里只给布局约束）：

| 区域 | 默认 | 最小 | 最大 | 可折叠 | 说明 |
|---|---:|---:|---:|---|---|
| 菜单栏 | 28px | 28 | 28 | 否 | 无最大化按钮（自绘窗口时） |
| 左区（Project/Structure 上下分） | 280px | 160 | 480 | 是 | 上下分割比例默认 55/45 |
| 中区编辑器 | 剩余 | 400 | — | 否 | 宽度 < 640 时自动收起 minimap |
| 右区（Inspections/Notifications 上下分） | 320px | 200 | 480 | 是 | 默认隐藏，有诊断时按策略弹出（见 §3.9） |
| 底区 | 240px | 120 | 600 | 是 | 默认隐藏；Build/Run 启动时自动展开 |
| 状态栏 | 24px | 24 | 24 | 否 | 常驻 |
| 分割条 | 4px | — | — | — | 命中区 8px（可拖拽），悬停变 `ui.border.focus` |
| 编辑器 tab 栏 | 32px | 32 | 32 | 否 | 超出滚动 + 下拉列表 |
| 面包屑 | 26px | 26 | 26 | 可关 | 关闭后编辑器上移 26px |
| 最小窗口 | 960×600 | — | — | — | 小于此值时左/右区强制折叠 |

**分割行为**：

| 行为 | 规则 |
|---|---|
| 拖动分割条 | 每次移动只重算受影响子树的布局（§3.7 预算 ≤2ms）；释放后写回 `LayoutSpec` |
| 双击分割条 | 折叠/还原该侧（AS 习惯：双击恢复到上次比例） |
| 最小尺寸冲突 | 窗口缩小时**从右到左、从底到上**依次让位：先缩编辑器到 400，再收右区，再收底区，最后收左区 |
| 折叠 ≠ 关闭 | 折叠保留 panel 状态（选中项/滚动位），还原后原样恢复 |
| 布局变更事件 | 每次变更发 `layout_changed{zone, sizes}`；面板不自行记尺寸 |

### 3.3 浮动、停靠、全屏、聚焦模式、多窗口

**停靠（dock）5 区**：拖 panel 标题到窗口边缘 → 出现 5 个投放目标（左/右/底/中央标签化/浮动），预览框 2px `ui.accent`；松手即生效；`Esc` 取消拖动。

| 交互 | 规则 |
|---|---|
| 拖到同 zone 内 | 变为该 zone 的**兄弟 panel**（上下或左右分割，按投放位置） |
| 拖到中央区 | 变成编辑器的**标签**（仅编辑器型 panel 允许；工具窗不允许进中央） |
| 拖出窗口 | 变成**浮动窗口**（有标题栏、可缩放、记住 rect） |
| 拖回窗口 | 还原为 dock；浮动窗口关闭前的位置保留"上次停靠点" |
| 浮动窗口 | 只允许一个 panel；多个 panel 合并浮动需先 tag 成组（⬜ 首版不做组） |
| 全屏 | `F11`（Windows/Linux 一致）；只隐藏菜单栏以外的 chrome？**不**——全屏保留状态栏，隐藏菜单栏，`Esc` 退出 |
| 聚焦模式（Focus Mode） | `Ctrl+Shift+F12` 隐藏左右底三区，只留编辑器 + 状态栏；`Shift+F12` 还原（AS 兼容） |
| 禅模式（Zen） | `Ctrl+Alt+Shift+F` 全屏 + 聚焦 + 隐藏 tab 栏；任意方向键/`Esc` 退出 |
| 多窗口 | `File → Open Project in New Window`：每个窗口一个 `WindowContext`（自己的布局/焦点/打开的 tab）；**共享**：设置、主题、keymap、`lanc` 进程池、索引、缓存目录 |

**多窗口的共享与隔离（必须写清，否则会出现双份 LSP 进程或跨窗口焦点串台）**：

| 资源 | 共享？ | 说明 |
|---|---|---|
| 主题/keymap/设置 | 共享 | 改一处全窗口热更新（§3.7） |
| 布局 | 隔离 | 每个窗口独立 `LayoutSpec`，按窗口 id 持久化 |
| 打开的文件缓冲 | 隔离（同一文件允许两窗口各一份，但**磁盘写冲突要检测**） | 保存时比对 mtime + size；冲突走"外部已修改"对话框 |
| `lanc lsp` 进程 | 按 workspace 根共享 | 同根多窗口共用一个 LSP 进程（省启动），诊断按 URI 路由到各窗口 |
| 索引/缓存 | 共享（按 workspace 根） | 只读并发；写走单一写者 |
| 焦点 | 隔离 | 窗口激活才收键盘事件；非激活窗口的 caret 不闪 |
| 模态对话框 | 窗口级模态 | 不允许应用级模态阻塞其他窗口（除"退出确认"） |

### 3.4 布局持久化与坏数据回退

```text
存储位置（目标）：
  Windows: %LOCALAPPDATA%\ManIDE\layout\<workspace-hash>\<window-id>.layout
  Linux:   $XDG_CONFIG_HOME/man-ide/layout/<workspace-hash>/<window-id>.layout
```

| 字段 | 类型 | 说明 |
|---|---|---|
| `layout` | int | 格式版本，当前 `1`；不匹配 → 迁移或丢弃 |
| `zones.left/right/bottom` | `{visible: bool, size_pm: u16, panels: [PanelId], split: [u16,u16]}` | **尺寸用千分比**（`size_pm` = 相对窗口宽/高的千分比），避免浮点解析（Man 侧 JSON 子集只做整数） |
| `float` | `[{panel, x, y, w, h}]` | 逻辑像素（DPI 无关） |
| `focus_mode` / `zen` | bool | 下次启动是否还原 |
| `editor.split` | `[{tab, ratio_pm}]` | 分屏比例 |
| `version_written_by` | string | 写盘者版本，便于排障 |

**回退规则**：解析失败/字段缺失/尺寸越界（如 `size_pm > 800`）→ 用默认布局 + toast「窗口布局已重置」，**不阻塞启动**；未知字段忽略（前向兼容）；写入用"临时文件 + rename"（原子），崩溃不产生半截文件。

### 3.5 应用+编辑器 UI 库依赖契约（编辑器侧需求清单；规范副本已合并至应用 UI 仓）

> 2026-12-19 ED-52：以下 §3.5/§3.8 已合并到 `Man应用ui库\docs\editor-ui-requirements.md`（单一来源）；本处保留编辑器集成上下文；冲突以应用 UI 仓/规划清单为准；编辑器仓库不写 UI 库。

> **这些 API 现在不存在**：应用 UI 仓 `Man-ui-application` 尚无源码、U1/U2 未开工。本节是给 U1/U2 的**接口需求**（规范副本在应用 UI 仓），不是"已有能力"。
> **校准依据（2026-12-14）**：`Man应用ui库-开发规划清单.md` **v1.1**（U0–U5、MVP 控件、GL-08/GAP 校准）。里程碑：U0 契约（Gate-L 后）、U1 core（L8 核心 + GL-04a）、U2 文本/主题/输入/控件 + Win/Linux host backend（**GL-08**）。
> **优先级（E0 全 Man 后重新锚定）**：**P0** = E0（M2 最小堡垒）前必须有；**P1** = E2 前；**P2** = E5 前（无障碍完整版在 U5）。**E0/U2 的前置是 GL-08（24 章）**——GL-08 未落地时 host backend 写不了，E0 不能开工。
> **签名是"需求形态"**（Man 目标语法）：L8/L9 核心已收口（`String`/`Vec`/`impl`/`trait`/`&dyn`/函数指针/捕获闭包可用，以 status 为准），但**没有 `Box`、没有用户泛型（GAP-05）**——所以控件与数据源之间统一用 **arena + 稳定 ID**（`NodeId`/`RowId`/`TabId`）+ **函数指针/`&dyn`** 回调，不假设 `Box<dyn Fn>`/闭包式 provider。U1/U2 可以改名字，但**语义与事件必须覆盖**。
> **token 单一源**：主题 token 的 API 与默认值归 man-ui（U2 `theme` 模块）；编辑器 07 章只做 AS 映射与使用说明，**不另建 loader**。

#### 3.5.1 控件需求（MU-REQ-01..14）

| 编号 | 控件 | 编辑器需要的 API 形态（建议） | 必须的事件 | 性能/约束 | 优先级 | 状态 |
|---|---|---|---|---|---|---|
| MU-REQ-01 | **布局容器** `ui::layout::DockLayout` | `new(spec: LayoutSpec)`；`apply(spec)`；`insert(zone, PanelId, pos)`；`remove(PanelId)`；`set_splitter(zone, pm: u16)`；`set_zone_size(zone, pm)`；`hover_target() -> Option<DropZone>` | `layout_changed{zone, size_pm}`、`splitter_drag_start/move/end`、`drop_preview{zone}` | 单次布局重算 ≤ **2ms**；拖动分割时每帧只重算受影响子树；100 个 panel 仍 ≤2ms | P0 | ⬜ |
| MU-REQ-02 | **分割面板** `ui::layout::Split` | `new(axis, ratio_pm, min_a, min_b)`；`ratio()`；`set_ratio(pm)`；子控件 slot 两个 | `ratio_changed(pm)` | 4px 视觉 + 8px 命中区；拖动 60fps | P0 | ⬜ |
| MU-REQ-03 | **标签页** `ui::tabs::TabStrip` | `add(TabId, title, icon, tooltip)`；`close(TabId)`；`set_modified(TabId, bool)`；`select(TabId)`；`reorder(from,to)`；`overflow_menu()`；支持拖出成浮动/分屏 | `tab_selected`、`tab_close_requested`（可否决：未保存）、`tab_reordered`、`tab_detached{pos}` | 200 个 tab 仍 ≤1ms 重排；tab 宽 80–240px 自适应，超出滚动 | P0 | ⬜ |
| MU-REQ-04 | **树** `ui::tree::Tree` | 虚拟化：`set_rows(row_source: RowSource)`（**arena + 稳定 `RowId`**，按需查询；不持有 `Box`/闭包），数据源用 `&dyn RowSource` 或函数指针表；`expand/collapse(NodeId)`；`select`/`multi_select`；`scroll_to(NodeId)`；`filter(text)`；行内图标 + 右侧徽标（错误数） | `node_expanded`、`node_selected`、`node_activated`（双击/Enter）、`context_menu{node, pos}`、`filter_changed` | 10 万节点可展开（虚拟化，只实例化视口 ±20 行）；展开一帧 ≤4ms；**不允许**一次性 materialize 全树 | P0 | ⬜ |
| MU-REQ-05 | **表格** `ui::table::Table` | 列定义（宽/对齐/排序）、行数据源（**arena + 稳定 `RowId`**，`&dyn TableSource`/函数指针）、单元格自定义绘制钩子（函数指针或命令 ID）、可编辑单元格、行选择、列宽拖动与持久化 | `sort_changed`、`cell_edited`、`row_activated`、`column_resized` | 1 万行 ≤1ms/帧；列宽拖动 60fps | P1 | ⬜ |
| MU-REQ-06 | **文本输入（单行/多行）** | `text()`/`set_text`；光标/选区 API；`placeholder`；输入过滤（路径/数字）；`history`（命令面板用） | `text_changed`、`submit`、`cancel`、`selection_changed` | 击键 ≤2ms（单行）；支持 IME 组合（§3.6.2） | P0 | ⬜ |
| MU-REQ-07 | **代码编辑面** `ui::code::Editor` | 见 §3.8.1（文本引擎由 08 章提供；控件只负责视口/绘制/命中/光标/装饰层；装饰数据用 arena + 稳定 ID + `&dyn` 查询，不用闭包存储） | `caret_moved`、`selection_changed`、`scroll`、`edit{range, text}`、`ime_*`、`context_menu` | 见 §3.7 帧预算；10 万行可滚动；**支持装饰层叠加**；**IME/60fps 依赖 GL-08 host backend** | P0 | ⬜ |
| MU-REQ-08 | **菜单** `ui::menu::Menu` | 声明式：`MenuBar`（顶层项 + 子菜单 + 快捷键文本 + 勾选/禁用）；`ContextMenu` 同构；支持图标与分组分隔线 | `item_invoked(CommandId)`、`menu_opened`、`menu_closed` | 打开 ≤8ms（含快捷键文本布局）；键盘导航完备（↑↓←→/Enter/Esc/字母跳转） | P0 | ⬜ |
| MU-REQ-09 | **对话框** `ui::dialog` | `message(kind, text, buttons) -> Choice`；`confirm`；`prompt`；`custom(node, size, modal)`；`progress{text, cancel}`；**非阻塞**（事件/Msg 返回；不持有闭包/`Box`） | `dialog_closed(choice)`、`dialog_cancelled` | 窗口级模态；`Esc` = 取消；焦点陷阱；打开 ≤16ms | P0 | ⬜ |
| MU-REQ-10 | **toast** `ui::toast` | `show(kind, text, actions, timeout_ms)`；可堆叠（最多 5 条，超出合并计数）；位置右下；可手动关闭 | `toast_action(action_id)`、`toast_dismissed` | 出现/消失 ≤150ms；**不夺焦点**；同 key 合并（如"保存成功"连发只留一条） | P0 | ⬜ |
| MU-REQ-11 | **tooltip** `ui::tooltip` | `set(node, text, shortcut)`；延迟 500ms；跟随键盘焦点；富文本（两行：说明 + 快捷键） | `tooltip_shown` | 显示 ≤8ms；不遮挡被指控件；屏幕边缘自动翻转 | P0 | ⬜ |
| MU-REQ-12 | **滚动条** `ui::scroll` | 垂直/水平；`set_range(content, viewport, offset)`；`scroll_to`；平滑滚动开关；细条 8px/悬停 12px | `scroll{dx,dy}`、`scroll_end` | 滚动 60fps；**必须支持"滚动锚定"**（编辑时内容不跳） | P0 | ⬜ |
| MU-REQ-13 | **状态栏** `ui::status::Bar` | `add_item(slot, widget)`；文本/图标/进度三种；点击触发命令；tooltip | `item_clicked(id)` | 更新 ≤1ms；**禁止**每帧重排（只在内容变化时） | P1 | ⬜ |
| MU-REQ-14 | **dock / 浮动窗口** | 见 §3.3；`float(panel, rect)`、`dock(panel, zone, pos)`、`drag_preview(zone)` | `panel_docked`、`panel_floated`、`panel_closed` | 拖动 60fps；无闪烁（双缓冲） | P1 | ⬜ |

#### 3.5.2 基础能力需求（MU-REQ-15..22）

| 编号 | 能力 | 编辑器需要什么 | 约束 | 优先级 | 状态 |
|---|---|---|---|---|---|
| MU-REQ-15 | **主题/样式** | token 表注入（`Theme` 对象）+ `theme_changed` 事件；按 token 取色/字号/间距；**不重启热切换** | 切换 ≤50ms；见 07 章 | P0 | ⬜ |
| MU-REQ-16 | **图标** | 按 `IconId` + 尺寸（16/20/24）+ 状态（normal/hover/selected/disabled）取图标；单色图标可染 `ui.icon.fg` | 无平台图标依赖（HC：不用 shell32/GTK theme icon）；见 07 §3.8 | P0 | ⬜ |
| MU-REQ-17 | **绘制原语** | 矩形/圆角/线/文本 run/图片/裁剪/透明度；**设备像素对齐**；离屏缓冲 | 一次 `paint` 回调内完成，别在绘制里分配 | P0 | ⬜ |
| MU-REQ-18 | **字体/文本布局** | 字体栈加载、按 run 断行、CJK 回退、字形缓存、`measure(text)`、`caret_rect` | 首帧字体加载 ≤50ms；见 §3.7.3 | P0 | ⬜ |
| MU-REQ-19 | **剪贴板** | 读/写 text/plain（UTF-8 与平台换行转换）；变更通知（外部复制影响 Paste 可用态） | 大文本 10MB 不阻塞 UI（异步） | P1 | ⬜ |
| MU-REQ-20 | **IME** | 组合事件 + preedit 文本 + caret 屏幕矩形 + 候选窗定位；平台后端封装（Windows IMM32/TSF、Linux fcitx/ibus）；**host backend 依赖 GL-08** | 见 §3.6.2；**必须**能取消组合（`Esc`）；**中文 IME 是 U2 P0 门**（man-ui v1.1） | P0 | ⬜ |
| MU-REQ-21 | **拖放** | 窗口级 drop target（文件/文本/内部 drag payload）；拖拽源（tab/panel/文本） | Windows OLE `IDropTarget`；X11 XDND；Wayland `wl_data_device` | P1 | ⬜ |
| MU-REQ-22 | **无障碍** | 角色/名字/状态/动作暴露（UIA / AT-SPI2）；焦点顺序；屏幕阅读器播报 API | 见 §3.6.8；**E5 前必须有**（HC-04 的"无障碍"）；最小集 U2、完整版 U5 | P1（最小）/P2（完整） | ⬜ |

#### 3.5.3 对 man-ui 的**非功能**要求

| # | 要求 | 判据 |
|---|---|---|
| N-1 | 控件**不得**直接读全局状态/单例 | 所有输入走参数或注入的 `Context`；否则多窗口/测试不可行 |
| N-2 | 控件**不得**在 `paint` 里分配堆内存 | code review + 分配计数断点（E5 后） |
| N-3 | 事件处理**不得**阻塞 >8ms | 超时日志 + 采样断言（§3.7 表） |
| N-4 | 所有尺寸用**逻辑像素**，绘制前统一乘 scale | DPI 测试（§6） |
| N-5 | API 版本化（semver），破坏性变更在 `man-ui` 变更日志标注；当前无 registry/semver 发布（GAP-09/11）→ 先 dev-latest/tarball + `mans.lock` | 编辑器 `mans.toml` 固定次版本范围（registry 就绪后） |
| N-6 | 每个控件有**最小可用测试宿主**（离屏绘制 + 事件注入） | 否则编辑器侧 UI 自动化无法写（18 章，外部 harness） |
| N-7 | **core portable/no_std**：`core/layout/events/render/text/theme` 不得出现 `fs`/`thread`/`time`/OS 句柄；只依赖语言 core 子集 + arena/allocator + `PlatformSpec`（GAP-20） | `--freestanding` 构建通过；应用 UI core 可移植（系统 UI 是否复用另定） |
| N-8 | **资源生命周期显式**：字体/纹理/窗口资源 `init → use → close/deinit` 成对；GL-04a 未收口前不依赖自动 Drop | 泄漏测试 + 评审；GAP-06 |
| N-9 | 控件与数据源**不拥有对方内存**：arena + 稳定 ID；无 `Box`、无用户泛型（GAP-05）、无 `Box<dyn Fn>` | API 评审 + 源码扫描 |

### 3.6 输入与文本

#### 3.6.1 键盘事件模型

**事件字段（归一化后的 `KeyEvent`，由 `man-ui` 后端产出）**：

| 字段 | 类型 | 语义 | 陷阱 |
|---|---|---|---|
| `key` | `KeyCode`（枚举） | **逻辑键**（受键盘布局影响：AZERTY 的 `A` 在 Q 位置） | 快捷键匹配用它，不用字符 |
| `scan` | `u32` | 物理扫描码/键码（布局无关） | 只用于"同键不同布局"的排障日志，不用于绑定 |
| `mods` | `{ctrl, alt, shift, meta, caps}` | 修饰键**按下态** | `caps` 不参与快捷键匹配（否则 CapsLock 打开后快捷键全失效） |
| `phase` | `down` / `up` / `repeat` | `repeat` 由 OS 自动重复产生 | **按住不放**只应触发一次"可重复命令"（如光标移动），不能重复触发"切换类命令"（如保存） |
| `text` | `Option<str>` | 本次按键产生的**可打印文本**（可能多字符、含 IME 结果） | 有 `ctrl`/`alt` 时通常为 `None`（AltGr 例外，见下） |
| `is_altgr` | bool | AltGr = `ctrl+alt` 的合成 | **禁止**在任何布局上绑定 `Ctrl+Alt+X`（会与 AltGr 冲突） |
| `composing` | bool | 当前处于 IME 组合中 | 组合中不触发快捷键（除 `Esc`） |

**匹配规则**：

| # | 规则 |
|---|---|
| K-1 | 快捷键 = `(key, mods 去掉 caps/shift 的规范化组合)`；`shift` 参与（因为 `Ctrl+Shift+F` ≠ `Ctrl+F`） |
| K-2 | 字符输入与命令分离：能产生 `text` 的按键**先**给 IME/文本输入，**再**给命令表；命令表命中则不插入字符 |
| K-3 | `key_up` 只用于"按住"类交互（多光标拖选、临时切换模式），默认不产生命令 |
| K-4 | 按键**不重复**触发非幂等命令；幂等命令（移动/删除）允许 `repeat` |
| K-5 | 快捷键表在**焦点链**上冒泡：编辑器 → 面板 → 窗口 → 全局；`Esc` 永远先给最内层（取消 IME/取消多选/关闭弹层） |
| K-6 | 未匹配的按键交给**字符输入**；不产生"哔"声（Linux 终端习惯不要带进 GUI） |

#### 3.6.2 IME / 输入法组合（Windows IME / Linux fcitx / ibus）

> **依赖 GL-08（24 章平台契约/host std/FFI/原生链接）**：IME 后端在 man-ui U2 host backend，需 `extern "C"` + `#[link]`/link flags/import lib（GAP-10/20）与 `PlatformSpec`。**GL-08 未落地前不承诺 IME**；E0 的中文门由 man-ui v1.1 U2 P0 验收。

**状态机（编辑器侧，控件只提供 preedit 绘制位）**：

```text
        ime_start(text="")                ime_update(preedit)
  Idle ───────────────────► Composing ───────────────────► Composing
    ▲                          │                                 │
    │  ime_cancel / blur       │ ime_commit(text)                │ Esc
    └──────────────────────────┴─────────────────────────────────┘
```

| 事件 | 编辑器动作 |
|---|---|
| `ime_start` | 记住组合起点（caret 位置）；**冻结**该行的高亮增量（组合中不重词法）；暂停补全/inlay hint；多光标暂时只保留主光标 |
| `ime_update(preedit, caret_in_preedit)` | 在 caret 处**内联绘制** preedit（下划线 + `ui.editor.ime.preedit.fg`）；**不写入文档**；`caret_rect` 供候选窗定位 |
| `ime_commit(text)` | 以一次事务插入 `text`（一个 undo 单元）；恢复高亮/补全；重新发 `didChange` |
| `ime_cancel` | 丢弃 preedit，文档不变 |
| `blur` | 等同 `ime_cancel`（否则切窗口后 preedit 泄漏到文档） |

| 平台 | 后端 | 已知坑 |
|---|---|---|
| Windows | IMM32 默认；TSF 可选（P2） | 候选窗位置要用**屏幕坐标**；`WM_IME_COMPOSITION` 的 `GCS_RESULTSTR` 可能一次给多字符；全屏/独占模式下候选窗漂移 |
| Linux X11 | fcitx/ibus 的 XIM 或 ibus IM module | XIM 的 `XNSpotLocation` 必须随光标移动更新，否则候选窗停在旧位置 |
| Linux Wayland | `text-input-v3`（fcitx5/ibus 都支持） | 无 `text-input` 时**退化**为无组合（用户只能切 X11 或换输入法）；必须检测并提示（`doctor`，16 章） |

**硬规则**：

| # | 规则 |
|---|---|
| I-1 | 组合中的 preedit **绝不**进入文档/undo 栈；只在绘制层显示 |
| I-2 | 组合中不触发补全、不触发自动缩进、不触发保存快捷键（`Ctrl+S` 除外：先 commit 再保存） |
| I-3 | 组合中收到 `didChange` 之外的编辑命令（如粘贴）→ 先 cancel 组合再执行 |
| I-4 | 中文/日文输入时 `Tab`/`Enter` 交给 IME（候选选择），**不**当作编辑器快捷键 |
| I-5 | 输入法候选窗位置误差 ≤ 1 行高；光标在窗口底部时翻转向上（由后端处理） |

#### 3.6.3 剪贴板

| 场景 | 规则 |
|---|---|
| 复制 | 有选区复制选区；无选区复制**整行**（含换行，AS 习惯）；多光标 → 每个光标一行，按行序拼接 |
| 剪切 | 同复制；多光标按"从后往前"删除，避免偏移失效 |
| 粘贴 | 单光标：原样插入（内部换行按文档换行符归一）；多光标：**仅当**剪贴板行数 == 光标数时按行分发，否则全文粘到每个光标（VS Code 规则，避免"错位分发"） |
| 大粘贴 | >1MB 或 >5 万行 → 先确认（"粘贴 8.2MB / 12 万行？"），插入分片（每片 ≤64KB，帧间让出），显示进度 toast，可取消 |
| 格式 | 只写 `text/plain`（UTF-8）。**不做**富文本复制（v1）；读剪贴板时忽略 HTML/RTF 变体 |
| 换行 | 复制按文档换行（CRLF/LF）写平台习惯；粘贴统一归一成文档换行（08 章） |
| 外部修改通知 | 剪贴板内容变化 → 更新 Paste 菜单项可用态（不轮询：用平台通知） |

#### 3.6.4 拖放（DnD）

| 源 → 目标 | 行为 | 修饰键 |
|---|---|---|
| 资源管理器/文件管理器 → 编辑器 | 打开文件（当前窗口新 tab）；多文件 → 全部打开 | `Shift` = 新窗口；`Alt` = 插入路径文本 |
| 文件 → Project 树 | 复制/移动到项目（**先确认**，见 19 章工作区信任） | `Ctrl` = 复制，默认移动 |
| 编辑器内选中文本 → 编辑器 | 移动文本 | `Ctrl` = 复制；`Esc` = 取消 |
| tab → 编辑器区 | 分屏（左右/上下按投放位置） | — |
| tab → 窗口外 | 新窗口（同进程） | — |
| panel 标题 → 边缘 | dock（§3.3） | — |
| 拖放中的视觉 | 目标区高亮 + 插入 caret 预览；非法目标显示"禁止"光标 | — |

**规则**：拖放**全程**不得阻塞事件循环；拖放中的自动滚动（拖到视口边缘）速度与距离成比例（4–20 行/秒）；拖放结束才写文档（一个 undo 单元）。

#### 3.6.5 鼠标与触控板

| 操作 | 行为 |
|---|---|
| 单击 | 定位 caret；`Shift+单击` 扩展选区；`Alt+单击` 加光标 |
| 双击 | 选词（**按 Unicode 词边界 + 标识符规则**，见 08 章）；双击 gutter = 折叠/展开 |
| 三击 | 选整行 |
| `Ctrl+单击` | 跳转定义（有 LSP 时）；无 LSP 时无动作（**不做**本地猜测跳转） |
| 右键 | 上下文菜单（光标不在选区内则先移到点击处；在选区内保留多选） |
| 中键 | Linux 主选区粘贴（可关）；Windows 无 |
| `Ctrl+滚轮` | 字号缩放（可关）；`Ctrl+0` 复位 |
| 触控板双指 | 滚动（惯性由后端给，编辑器不做惯性）；捏合 = 缩放（可关） |
| 横向滚动 | `Shift+滚轮` 或触控板横滑；长行不换行时必须可用 |
| 悬停 | 500ms 后显示 hover（有 LSP 时）/ tooltip（无 LSP 时只显示命令名） |

#### 3.6.6 焦点管理

| 规则 | 说明 |
|---|---|
| F-1 | 全应用**唯一**焦点 owner；`focus ring` 只在键盘导航时显示（鼠标点击不显示环，避免噪声） |
| F-2 | 面板获得焦点时**保留**编辑器选区与 caret（灰化不闪）；`Esc` 回编辑器 |
| F-3 | 对话框打开 → 焦点进对话框；关闭 → 焦点**回到打开者**；若打开者已销毁 → 回编辑器 |
| F-4 | 工具窗被关闭时，其内部焦点转移到编辑器 |
| F-5 | 窗口失活（`deactivate`）→ 停止 caret 闪烁、取消 IME 组合、保存"未落盘"状态；激活 → 恢复 |
| F-6 | 焦点变化发 `focus_changed{owner, reason}`（键盘/鼠标/程序），供无障碍与测试断言 |

#### 3.6.7 Tab 导航与区域切换

| 键 | 行为（与 AS 对齐） |
|---|---|
| `Tab` / `Shift+Tab` | 控件内焦点前进/后退；**编辑器内** Tab = 插入缩进（4 空格），`Tab` 缩进选中块 |
| `F6` / `Shift+F6` | 在 **编辑器 → 左区 → 底区 → 右区 → 编辑器** 之间循环（zone 级） |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | 编辑器 tab 切换（按住 `Ctrl` 显示最近文件列表） |
| `Alt+数字` | 打开/聚焦对应工具窗（编号见 07 §3.12 的 AS 对照表） |
| `Esc` | 取消当前层：IME 组合 → 多光标 → 弹层 → 搜索框 → 面板焦点 → 编辑器 |

#### 3.6.8 无障碍（A11y）

| 目标 | 要求 | 验收 |
|---|---|---|
| 屏幕阅读器 | 每个控件/面板/树节点暴露 `role` + `name` + `state`（选中/展开/禁用/错误）；诊断变更播报"X 个错误 Y 个警告" | Windows UIA（`Inspect.exe` 可读）；Linux AT-SPI2（`accerciser` 可读） |
| 键盘可达 | **所有**功能可用键盘完成；每个仅图标按钮有 accessible name | 逐命令清单检查（23 章） |
| 高对比度 | 跟随系统 HC 主题（Windows 高对比度 / GNOME HC）；不自造固定色 | 系统开关切换后文字与边框对比度 ≥7:1 |
| 不依赖颜色 | 错误/警告除颜色外必须有**图标 + 波浪线 + 文本**；未使用灰另有 Problems 条目 | 灰度截图可辨 |
| 缩放 | 100%–300% 无内容截断；最小点击目标 24×24 | DPI 矩阵测试（§6） |
| 减少动画 | 跟随系统"减少动态效果"→ 所有动画时长归零 | 开关切换后无过渡帧 |
| 焦点可见 | 键盘焦点环 ≥2px、对比 ≥3:1 | 截图断言 |

### 3.7 渲染

#### 3.7.1 帧预算（60fps ⇒ 16.6ms/帧）

> **依赖 GL-08（24 章）**：60fps 的呈现/交换缓冲/字体后端都在 man-ui U2 host backend，host std/原生链接未落地前**不承诺帧预算达标**；本节是 E5 目标值，不是当前实测。

| 阶段 | 预算 | 说明 | 超支处置 |
|---|---:|---|---|
| 事件处理（键/鼠标/IME） | ≤1.0ms | 含快捷键匹配、命令分发 | 日志 + 降级（合并事件） |
| 布局 | ≤2.0ms | 只有脏子树重算 | 标记 `layout_slow` 采样 |
| 高亮/装饰合并 | ≤1.5ms | 只算视口 ±20 行（09 章） | 复用上一帧 + 后台补 |
| 绘制命令生成 | ≤6.0ms | 文本 run + 矩形 + 图标 | 跳帧策略：先画文本，装饰延后一帧 |
| 提交/呈现 | ≤2.0ms | 后端交换缓冲 | — |
| **合计** | **≤12.5ms** | 留 4ms 给系统/调度抖动 | 连续 3 帧超 16.6ms → 降级：关 minimap/关动画/关语义装饰 |

**降级顺序（先关最不重要的）**：① minimap → ② 语义着色（保词法）→ ③ inlay hints → ④ 缩进参考线/空白符 → ⑤ 平滑滚动。**永远不降**：错误波浪线、caret、选区。

#### 3.7.2 脏矩形与局部重绘

| 变更 | 重绘范围 |
|---|---|
| 插入/删除字符 | 变更行（含折行后的可视分段）+ caret 旧/新位置 |
| 换行/折叠变化 | 从变更行到视口底部（行号映射变了） |
| 垂直滚动 | 整视口（可用像素位移 blit + 只重绘新露出的行） |
| 光标闪烁 | caret 矩形（8×行高） |
| 选区变化 | 新旧选区包围的行的文本区 |
| 悬停/焦点 | 控件级（不做全窗口重绘） |
| 主题切换 | 全窗口（一次，允许 1 帧闪烁外的一切） |

**规则**：脏区是**行的并集**（不追踪字符级矩形，编辑器行内重绘成本可接受）；滚动时**禁止**逐行重新布局（用行高缓存）；合帧：同一帧内多个编辑合并成一个脏区（`request_repaint` 去抖）。

#### 3.7.3 字体与文本布局

| 项 | 规则 |
|---|---|
| 等宽字体栈 | 见 07 §3.9.1（Windows: Cascadia Mono/Consolas；Linux: JetBrains Mono/DejaVu Sans Mono） |
| 回退 | 主字体缺字形 → 按**字符簇**回退到 CJK 栈（Microsoft YaHei UI / Noto Sans Mono CJK SC）；回退**按 run 切分**，不要逐字符换字体（性能） |
| 字形缓存 | 缓存 `(font_id, size_px, glyph) -> bitmap/atlas 位置`，颜色在绘制时着色（alpha atlas），避免换主题重建 |
| 连字 | **默认关闭**（`liga=0, calt=0`）；用户可开（`editor.font.ligatures = true`） |
| Tab | 显示宽度 = 4 列（08 章），可配；Tab 不参与折行计算（按列宽算） |
| 折行 | 逻辑行 → 可视行缓存（折行宽度变化才失效）；长行（>10k 列）关闭折行 + 横向滚动 |
| 行高 | 由字号算：`line_height = round(font_px * 1.30)`（07 §3.9.2）；**所有行共用**，不因 CJK/emoji 变化 |

#### 3.7.4 DPI 缩放（100%–300%）

| 项 | 规则 |
|---|---|
| 支持档位 | 100 / 125 / 150 / 175 / 200 / 225 / 250 / 300%（含平台分数缩放） |
| 布局 | 全部按**逻辑像素**算，绘制前乘 scale；非整数结果四舍五入到**设备像素** |
| 1px 边框 | 永远是 **1 设备像素**（不是 1 逻辑像素），否则 150% 下变 2px 粗线 |
| 文本 | 字号 * scale 后 round 到 0.5px；行高按 round 后的字号重算 |
| 图标 | 取最接近的资产（16/20/24/32）+ 矢量优先；不做位图缩放模糊 |
| 运行期变化 | Windows `WM_DPICHANGED`、Linux `wp_fractional_scale_v1`/`wl_output.scale` → 重算布局 + 重建字形缓存（≤100ms，不重启） |
| 混合 DPI 多显示器 | 窗口跨屏时按**窗口所在屏**取 scale；拖动过屏瞬间允许 1 帧不一致（避免卡顿） |

#### 3.7.5 主题热更新与动画

| 项 | 规则 |
|---|---|
| 热更新 | 主题文件变化/用户切换 → `theme_changed` → 清空样式缓存 + 全窗口重绘；≤50ms；不重启、不丢选区/滚动位 |
| 动画白名单 | 工具窗滑出 120ms、toast 淡入淡出 150ms、hover 80ms、分割线拖动 0ms（跟手） |
| 动画黑名单 | 打字/滚动/光标移动/树展开（直接出现）/任何 >200ms 的动画 |
| 减少动画 | 系统开关或设置项 → 全部时长 0；`prefers-reduced-motion` 等价 |
| 光标闪烁 | 530ms 周期（跟随系统设置可关）；失活窗口不闪；动画降级时保持常亮 |

### 3.8 编辑器专用控件

#### 3.8.1 代码编辑面（装配清单）

> 文本引擎（rope/piece table/undo/多光标数据）在 **08 章**；本节只定义"面"上要挂什么。

| 挂载点 | 内容 | 数据来源 | 状态 |
|---|---|---|---|
| 文本绘制 | 可视行 + 装饰层（09 章） | 08 章文本模型 | ⬜ |
| caret | 主光标 + 多光标（最多 200 个，超出提示） | 08 章 | ⬜ |
| 选区 | 矩形选择（`Alt+拖动`）、多选区、列选择 | 08 章 | ⬜ |
| 行号 gutter | 行号（宽随位数自适应，最小 48px）、折叠标记、断点、诊断标记、VCS 标记⬜ | 08/09/12 章 | ⬜ |
| 折叠 | 折叠区间：**LSP `foldingRange` 优先**；无 LSP 时用**括号配对的词法启发式**，并在设置里标明"启发式" | LSP / 词法 | ⬜ |
| 高亮 | 见 09 章 | 09 章 | ⬜ |
| minimap | 80–120px，按 token 色画缩略；视口框可拖；>2 万行自动关 | 09 章 token | ⬜ |
| 缩进参考线 | 每 4 列一条，`ui.editor.indent-guide.fg` | 08 章 | ⬜ |
| 空白符 | 空格点/制表符箭头（默认关） | 08 章 | ⬜ |
| 拼写检查 | **关闭且不实现**（标识符不是自然语言；避免误报） | — | ✅ 不做（设计决定） |
| 悬停 | hover（LSP 有则显示，无则只显示"Ctrl+单击跳转定义"提示） | 11 章 | ⬜ |
| 上下文菜单 | 剪切/复制/粘贴/格式化/查找/跳转/重构（有的命令才显示） | 10 章 | ⬜ |
| 拖放 | 文本移动/复制（§3.6.4） | — | ⬜ |

#### 3.8.2 diff 视图

| 项 | 规则 |
|---|---|
| 模式 | 并排（side-by-side）默认；统一（unified）可切 |
| 数据源 | 两个文本（v1：工作区文件 vs 另一文件/粘贴内容）；VCS diff ⬜（等 14 章索引与 VCS 支持） |
| 行对齐 | 基于行 diff（LCS/Myers），空白差异可选忽略 |
| 颜色 | 见 07 §3.4.1（`ui.diff.*`）；**新增行**仅背景色，不改进前景 |
| 交互 | 同步滚动（可关）、跳转上/下一处差异（`F7`/`Shift+F7`）、从 diff 复制 |
| 性能 | 1 万行 diff 计算 ≤300ms（后台线程），>5 万行走"仅统计 + 按需展开" |

#### 3.8.3 搜索与替换

| 项 | 规则 |
|---|---|
| 范围 | 当前文件（默认）、选区、整个工作区（⬜ 需索引/ripgrep 等价物） |
| 选项 | 区分大小写、全词、正则（**RE2 子集**，避免回溯爆炸）、保留大小写替换 |
| 交互 | `Ctrl+F` / `Ctrl+H` / `F3` / `Shift+F3`；`Enter` 下一个、`Shift+Enter` 上一个；`Esc` 关闭并回编辑器 |
| 显示 | 命中数 "3/17"；无命中红框 + 状态；正则非法 → 输入框下方错误（不弹窗） |
| 性能 | 1 万行文件首次搜索 ≤20ms；输入防抖 120ms；后台可取消（换关键词即取消） |
| 全项目替换 | **必须**先预览（diff 列表）+ 确认；不允许无声批量替换（19 章） |

#### 3.8.4 问题列表（Problems）

| 列 | 内容 |
|---|---|
| 级别图标 | error/warning（info 只有 LSP 有时） |
| 文件:行:列 | 可点击跳转 |
| 消息 | 单行截断 + tooltip 全文 + help |
| 来源 | `lanc`（LSP）/ 构建输出解析（13 章）/ 索引 |
| 分组 | 按文件（默认）/ 按严重级 / 按规则码 |
| 过滤 | 文本过滤 + 级别过滤；"只显示当前文件"开关 |
| 性能 | 5000 条诊断列表虚拟化，滚动 60fps；批量更新合并为一次重排 |

#### 3.8.5 终端面板

| 项 | 规则 |
|---|---|
| 实现 | 终端仿真在编辑器侧（Man），**PTY 由 host backend 提供**（ConPTY / `posix_openpt`） |
| Shell | Windows：PowerShell 7 → Windows PowerShell → `cmd`（探测顺序，可配）；Linux：`$SHELL` → `/bin/bash` → `/bin/sh`；**不假设 `sh`**（HC-04） |
| 能力 | ANSI 颜色（16/256/truecolor）、光标控制、滚动缓冲 1 万行、复制粘贴、清屏、重启 |
| 不是 | 不是 IDE 的构建通道（构建走 CLI 任务，13 章）；终端崩溃不影响编辑器 |
| 性能 | 输出 1MB/s 不卡（批量刷新，16ms 合帧）；滚动 60fps |

#### 3.8.6 大纲与面包屑

| 项 | 规则 |
|---|---|
| 大纲（Structure） | **LSP `documentSymbol` 优先**（⬜ 语言侧未实现）；无 LSP 时用**词法级**顶层声明列表（`fn`/`struct`/`enum`/`const`/`static`/`mod` + 属性），UI 标注"（词法）"，点击跳到声明行 |
| 面包屑 | 同上数据源；显示 `文件 › 类型 › 函数`；点击弹同层兄弟列表 |
| 刷新 | 编辑防抖 300ms + LSP 结果到达时覆盖；不阻塞输入 |
| 禁止 | 为了大纲/面包屑在编辑器里解析类型/作用域（HC-07） |

#### 3.8.7 状态栏字段（顺序固定）

`行:列` │ `选区 (n 行/字符)` │ `编码 UTF-8` │ `换行 CRLF/LF` │ `Man` │ `lanc 版本` │ `LSP ●/◐/○` │ `⚠ n ✖ m` │ `target: host/freestanding` │ `索引 ◐`

| 字段 | 交互 | 数据源 |
|---|---|---|
| 行:列 | 点击 → 跳到行对话框 | 08 章 |
| 编码 | 点击 → 换编码菜单（重载/转换） | 08 章 |
| 换行 | 点击 → CRLF/LF/自动 | 08 章 |
| `lanc 版本` | 点击 → 显示版本/工具链/target（13 章） | CLI |
| `LSP ●` | 绿=就绪、黄=重启中、红=不可用；点击看日志/重启 | 11 章 |
| 诊断计数 | 点击 → 打开 Problems 并过滤该级别 | 11 章 |
| target | 点击 → 目标选择（host/freestanding/cdylib） | 13 章 |

### 3.9 交互模式

| 模式 | 规则 | 快捷键 |
|---|---|---|
| **键盘优先** | 所有命令有 id + 默认快捷键；无快捷键的功能必须能从命令面板到达 | — |
| **命令面板** | 模糊搜索命令 + 最近使用；显示快捷键；`>` 前缀=命令、无前缀=文件 | `Ctrl+Shift+A`（AS）/ `Ctrl+Shift+P` 同一命令的两个绑定 |
| **快速打开文件** | 文件名模糊匹配（索引未就绪时用目录遍历，标注"未索引"） | `Ctrl+Shift+N` |
| **随处搜索** | 文件 + 符号 + 命令 + 设置项 四类结果分组 | 双击 `Shift`（AS） |
| **快捷键可配置** | JSON keymap（见 23 章）；平台覆盖（`keymap.windows.json`/`keymap.linux.json`）；冲突检测（同一 `(key,mods)` 绑多个命令 → 列出并要求解决，**不静默后者胜**）；导入/导出；恢复默认 | — |
| **上下文菜单** | 与主菜单共用命令；无可用项的分组整组隐藏；键盘可达（`Shift+F10` / 菜单键） | `Shift+F10` |
| **双击/拖拽** | 见 §3.5（树/标签/文本） | — |
| **拖文件打开** | 拖到窗口任意位置 → 打开；拖到 Project 树 → 导入确认 | — |
| **诊断驱动** | 保存时格式化（可关）、保存时构建（可关，默认关）、诊断计数变化 toast（仅错误数增加时，可关） | — |
| **无鼠标可用** | 端到端键盘路径：打开项目→打开文件→编辑→构建→看问题→修复→运行 | 18 章键盘回归 |

### 3.10 Man-only 终态与无 WebView/Rust/TS 核心残留判据

> **路线收口（决定书 §2）**：B 期（Tauri/WebView/Rust 壳）已由 D72 取消，只作历史记录；**E0 起编辑器全部用 Man**，`bootstrap/` 只允许 mock/probe/夹具/benchmark；**不存在"E0–E4 引导壳与 E5 等价"设计**（旧版等价性表已删除）。本节只保留 **Man-only 终态验收判据**。

**Man-only 判据（E5 全部满足才通过）**：

| # | 判据 | 检查 |
|---|---|---|
| W-1 | 安装包内无 WebView 运行时依赖（`WebView2Loader.dll`/`libwebkit2gtk`/`libjavascriptcoregtk`） | 安装包文件清单 + `ldd`/`dumpbin` 依赖树 |
| W-2 | 进程树里没有 WebView 子进程 | 启动后进程快照 |
| W-3 | `bootstrap/` 在发布产物/仓库中为空（测试夹具只在 `tests/`/`scripts/`） | 打包清单 + `scripts\check-bootstrap.ps1` |
| W-4 | `mans.toml` 依赖里没有 `webview`/`tauri` 类包 | 依赖树检查 |
| W-5 | 离线安装可启动（无网络、无 WebView 运行时） | 干净 VM 断网安装（16 章） |
| W-6 | 发布包无 Rust/TS 核心：`src/` 全 Man、UI 来自 man-ui 发布包；无 `Cargo.toml`/`package.json` 产品清单 | 打包依赖树 + 源码扫描 |
| W-7 | 启动 <1s，且不随任何 WebView/浏览器版本波动 | 三次不同系统版本复测（17 章） |

**E5/Man-only 的额外要求**：

- **语言侧**：Gate-L 通过 + L8/L9 核心收口（已落地部分以 status 为准）；剩余硬前置 = **GL-04a（Drop/RAII 收口）**、**用户泛型 GAP-05**（可用具体类型规避）、**GAP-21**（LSP 语言智能）；缺口登记 21 章并映射语言 GAP。
- **UI 侧**：`man-ui` U1/U2 未达 `MU-REQ` P0 项时**不得开工 UI**，否则必然在编辑器里造控件（违反 HC-03）；host backend 依赖 **GL-08（24 章）**。
- **不在 `bootstrap/` 里找等价物**：任何"先用 Tauri 壳顶着"的做法都违反 MP-1/路线收口。

## 4. 接口与表格

### 4.1 编辑器内部 UI 事件契约（`ui/events.man`）

> 这些是**编辑器进程内**的事件（不是 LSP）；UI 层与核心层只通过它们对接，便于 mock 与回放（18 章）。

| 事件 | 载荷 | 产生者 | 消费者 |
|---|---|---|---|
| `layout_changed` | `{zone, size_pm}` | DockLayout | 布局持久化、状态栏（可选） |
| `panel_visibility_changed` | `{panel, visible}` | shell | 菜单勾选、命令面板 |
| `tab_selected` | `{group, tab}` | TabStrip | 编辑器宿主、面包屑、大纲 |
| `tab_close_requested` | `{tab}` | TabStrip | 文件缓冲（未保存则弹确认） |
| `buffer_changed` | `{uri, edits[]}` | 文本引擎（08） | 高亮（09）、LSP `didChange`、面包屑 |
| `caret_moved` | `{uri, line, col, selections}` | 编辑面 | 状态栏、上下文菜单可用态 |
| `focus_changed` | `{owner, reason}` | shell | 无障碍播报、快捷键作用域 |
| `command_invoked` | `{id, args?}` | 菜单/快捷键/面板/命令面板 | 命令注册表 |
| `diagnostics_updated` | `{uri, by_severity}` | LSP 客户端（11） | Problems、状态栏、gutter、09 章装饰 |
| `theme_changed` | `{theme_id}` | 设置 | 全部控件（重绘） |
| `dpi_changed` | `{scale, monitor}` | host backend | shell（重排 + 重建字形缓存） |
| `task_state_changed` | `{task, state}` | 任务系统（13） | 底区 panel、状态栏 |
| `lsp_state_changed` | `{state}` | LSP 客户端 | 状态栏 `LSP ●`、提示条 |

**规则**：事件载荷只带**标识 + 最小数据**（如 `uri` 而非全文），订阅者按需查询；事件队列**同帧合并**（同一 `uri` 的 `diagnostics_updated` 只处理最后一次）。

### 4.2 默认快捷键（节选；全量在 23 章）

| 命令 | Windows/Linux | 说明 |
|---|---|---|
| 命令面板 | `Ctrl+Shift+A` | AS「Find Action」 |
| 快速打开文件 | `Ctrl+Shift+N` | AS「Go to File」 |
| 随处搜索 | 双击 `Shift` | AS「Search Everywhere」 |
| 查找/替换 | `Ctrl+F` / `Ctrl+H` | — |
| 下一个/上一个命中 | `F3` / `Shift+F3` | — |
| 跳转定义 | `Ctrl+B`（`Ctrl+单击` 同） | AS 习惯 |
| 查找引用 | `Alt+F7` | AS |
| 重命名 | `Shift+F6` | AS |
| 格式化 | `Ctrl+Alt+L` | AS |
| 构建 / 运行 | `Ctrl+F9` / `Shift+F10` | AS |
| 调试 | `Shift+F9` | AS |
| 切换断点 | `Ctrl+F8` | AS |
| 单步跳过/进入/跳出 | `F8` / `F7` / `Shift+F8` | AS |
| 隐藏所有工具窗 | `Ctrl+Shift+F12` | AS |
| 恢复工具窗 | `Shift+F12` | AS |
| 终端 | `Alt+F12` | AS |
| Project / Structure | `Alt+1` / `Alt+7` | AS |
| Problems | `Alt+6` | AS |
| 运行 / 调试 / 构建 面板 | `Alt+4` / `Alt+5` / `Alt+0` | **与 AS 不同**（AS 的 Alt+0 是 Commit）；见 07 §3.12 |
| Inspections | `Alt+3` | **与 AS 不同**（AS 的 Alt+3 是 Find）；本编辑器无 Find 面板 |
| 下一个错误 | `F2` / `Shift+F2` | 同 AS |
| 折叠/展开 | `Ctrl+-` / `Ctrl+=`（数字键盘）；`Ctrl+.` 折叠全部 | AS 近似 |
| 多光标加行 | `Ctrl+Shift+↑/↓` | — |
| 列选择 | `Alt+拖动`；`Alt+Shift+Insert` 切换列模式 | — |

> ⚠️ **规则**：`Ctrl+Alt+*` 组合在 Linux（AltGr 布局）与部分 Windows 键盘上不可靠 → 只有 `Ctrl+Alt+L`（格式化，AS 惯性）保留，其余一律不用。

### 4.3 `MU-REQ` 与里程碑映射（按 E0 全 Man 重新锚定）

| 里程碑 | 必须到位的 `MU-REQ` | 理由 |
|---|---|---|
| E0（M2 最小堡垒：壳/文件/编辑/高亮/`--check`/Problems，单平台 30 命令） | P0 全集：01/02/03/04/06/07/08/09/10/11/12/15/16/17/18/20 | 没有布局/编辑面/菜单/对话框/theme/字体/IME 就没有 E0；**E0 前置 U0/U1/U2 + GL-08** |
| E1（项目树/标签/LSP/补全） | +05/13/14/21（P1：表格/状态栏/dock 浮动/拖放） | 树/表/状态栏/dock 在 E1 到位即可 |
| E3（DAP） | +19（剪贴板；调试粘贴） | 调试面板要输入与粘贴 |
| E5（Man GUI） | +22（无障碍完整版，U5 交付；U2 只做最小集） | 产品要求，不是加分项 |

## 5. 实现落点（Man 目标模块，全部 ⬜）

> 仓库现状：`Man编辑器开发\` **只有 `AGENTS.md`**，没有 `src/`、没有 `mans.toml`。下表是**目标形态**，不是现状。

| 模块（目标路径） | 职责 | 依赖 | 状态 |
|---|---|---|---|
| `src/ui/shell/window.man` | 根窗口、分区树、`LayoutSpec` 应用 | `man-ui` DockLayout | ⬜ |
| `src/ui/shell/commands.man` | 命令注册表、id、可用态、分发 | — | ⬜ |
| `src/ui/shell/menu.man` | 菜单声明（数据）→ MenuBar/ContextMenu | `man-ui` Menu | ⬜ |
| `src/ui/shell/layout_store.man` | 布局持久化（整数千分比 JSON 子集）、坏数据回退 | 14 章文件系统 | ⬜ |
| `src/ui/shell/windows.man` | 多窗口 `WindowContext`、共享资源句柄 | shell | ⬜ |
| `src/ui/panels/project.man` | Project 树（文件 + `.mans` 库 + workspace） | Tree、14 章 | ⬜ |
| `src/ui/panels/structure.man` | 大纲（LSP documentSymbol 优先 / 词法兜底） | Tree、11 章 | ⬜ |
| `src/ui/panels/problems.man` | 问题列表、过滤、跳转 | Table、11 章 | ⬜ |
| `src/ui/panels/inspections.man` | 检查结果（`#[override]`/unsafe/`no_alloc` 提示，见 10 章） | Tree/Table | ⬜ |
| `src/ui/panels/notifications.man` | 通知历史 + toast 队列 | Toast | ⬜ |
| `src/ui/panels/build_run.man` | 构建/运行输出、错误定位 | 13 章 | ⬜ |
| `src/ui/panels/debug.man` | 断点/变量/调用栈/内存/反汇编 | 12 章、Table/Tree | ⬜ |
| `src/ui/panels/terminal.man` | 终端仿真 + PTY 适配 | host backend | ⬜ |
| `src/ui/editor/surface.man` | 编辑面装配：gutter/minimap/装饰/命中 | `man-ui` Editor | ⬜ |
| `src/ui/editor/gutter.man` | 行号/折叠/断点/诊断标记 | 08/09/12 | ⬜ |
| `src/ui/editor/minimap.man` | 缩略图（token 色） | 09 | ⬜ |
| `src/ui/editor/diff.man` | 并排/统一 diff | 08 | ⬜ |
| `src/ui/editor/find.man` | 查找替换（RE2 子集） | 08 | ⬜ |
| `src/ui/input/keymap.man` | 快捷键表、冲突检测、平台覆盖 | 设置 | ⬜ |
| `src/ui/input/dispatch.man` | 键事件 → 命令（冒泡 + 焦点作用域） | 命令表 | ⬜ |
| `src/ui/input/ime.man` | IME 状态机（§3.6.2） | `man-ui` IME | ⬜ |
| `src/ui/input/dnd.man` | 拖放路由（文件/文本/tab/panel） | `man-ui` DnD | ⬜ |
| `src/ui/input/a11y.man` | 语义树、播报、焦点顺序 | `man-ui` a11y | ⬜ |
| `src/ui/theme/style.man` | **AS 映射与 token 使用**：消费 man-ui 主题 API（token 默认值/热切换由 man-ui 提供），**不实现 loader** | man-ui theme（U2） | ⬜ |
| `src/ui/platform/host.man` | 平台适配接口（PTY/剪贴板/DPR/字体路径/IME 后端） | U2 backend（需 GL-08） | ⬜ |

**依赖与顺序**：

```text
man-ui P0（MU-REQ 01/02/03/04/06/07/08/09/10/11/12/15/16/17/18/20；U1 core + U2 host backend = GL-08）
   └─► ui/shell（窗口/布局/命令/菜单）
          └─► ui/editor/surface + ui/panels/problems
                 └─► ui/input（keymap/dispatch/ime）+ ui/theme（AS 映射，token 来自 man-ui）
                        └─► 其余 panels（project/structure/build/debug/terminal）
```

**E5 阻塞条件（必须先在 21 章登记并映射语言 GAP）**：

| 阻塞 | 依赖 | 现状（校准日 2026-12-14，以 status 为准） |
|---|---|---|
| L8/L9 核心容器与回调 | L8/L9 | 🟡 核心已落地/收口；`HashMap`/`Box`/用户泛型（GAP-05）未做 |
| 用户泛型（约束避开） | GAP-05 | ⬜ 未做；v1 用具体类型 + arena/稳定 ID |
| RAII/Drop 收口 | GL-04a（GAP-06） | 🟡 部分（`drop(v)`/move/部分隐式 Drop）；Drop trait/泛型 move/`panic=abort` 未做 |
| `man-ui` U1/U2（core portable/no_std） | U1/U2 | ⬜ 无源码、未开工 |
| host backend（窗口/字体/IME/交换缓冲） | **GL-08（24 章）+ GAP-20** | ⬜ 规范已写、实现全 ⬜ |
| `lanc lsp` semantic tokens / LSP 语言智能（09 章装饰需要） | **GAP-21** | ⬜ 只有诊断 + hover/inlay ✅（以 14/21 章为准） |
| 线程/多窗口共享（如需并发后端） | GAP-03（23 章） | ⬜ 规范已写、实现全 ⬜；v1 单线程 |

## 6. 验收与测试（ET-06-xx）

| 编号 | 测试 | 方法 | 通过判据 |
|---|---|---|---|
| ET-06-01 | 布局/场景 display-list 哈希（主）+ 少量人工基线 | 固定窗口 1440×900、DPI 100%、默认主题；四区可见 + 工具窗各一；导出 display-list JSON/场景哈希 | **场景哈希一致**（主判据）；人工基线只用于观感抽查（少量、不逐像素）；不把大图入库 |
| ET-06-02 | 分区尺寸约束 | 脚本拖动分割条到极限、缩放窗口到 960×600 | 各 zone 不低于 §3.2 最小值；无重叠/无负宽 |
| ET-06-03 | 布局持久化 | 改布局 → 退出 → 重启；再写坏 JSON/越界值 | 正常恢复；坏数据回退默认 + toast，不崩 |
| ET-06-04 | dock/浮动 | 拖 panel 到 5 个投放目标、拖出成浮窗、拖回 | 停靠位置正确；浮窗位置恢复；无闪烁 |
| ET-06-05 | 多窗口 | 打开两个窗口，同文件各改一行，交替保存 | 第二窗口收到"外部已修改"；LSP 只有 1 个进程 |
| ET-06-06 | IME 中文输入（**依赖 GL-08**） | Windows 微软拼音 + Linux fcitx5（X11/Wayland 各一次）：输入"编辑器"、取消、候选翻页 | 无重复字/无丢字；候选窗跟随 caret（误差 ≤1 行高）；`Esc` 取消不留痕 |
| ET-06-07 | IME × 快捷键 | 组合中按 `Enter`/`Tab`/`Ctrl+S` | Enter/Tab 给 IME；`Ctrl+S` 先 commit 再保存 |
| ET-06-08 | DPI 矩阵 | 100/125/150/200/300% 各导出场景哈希；跨屏拖动 | 无 1px 边框变粗；文字不裁切；图标清晰（非放大模糊） |
| ET-06-09 | 60fps（**依赖 GL-08**） | 10 万行文件：滚动 10 秒、连续输入 10 秒、拖动分割条 5 秒 | P95 帧时间 ≤16.6ms；无 >50ms 长帧 |
| ET-06-10 | 输入延迟 | 键按下到字符上屏（含高亮） | P95 ≤16ms（17 章 EP 表） |
| ET-06-11 | 快捷键冲突 | 导入一份含重复绑定的 keymap | 启动时列出冲突并要求解决，不静默覆盖 |
| ET-06-12 | 无障碍 | UIA/AT-SPI2 读树；Tab 走完一圈；HC 主题切换 | 每个控件有 name/role；焦点不漏；HC 下不丢内容 |
| ET-06-13 | 键盘全流程 | 无鼠标完成：打开项目→改文件→构建→看问题→运行 | 全程可达（18 章回归） |
| ET-06-14 | 剪贴板大文本 | 粘贴 8MB / 12 万行 | 先确认、分片插入、UI 不冻结（可取消） |
| ET-06-15 | 拖放 | 文件拖入、tab 拖出、文本拖动、panel 拖动 | 行为符合 §3.6.4/§3.5；非法目标有反馈 |
| ET-06-16 | 主题热切换 | 运行中切暗/亮/HC | ≤50ms；选区/滚动/焦点不变；无重启 |
| ET-06-17 | **Man-only 终态** | 发布包依赖树 + 源码扫描 + `scripts\check-bootstrap.ps1` | 无引导壳/Tauri/WebView/Rust/TS 核心；`src/` 全 Man；UI 来自 man-ui 发布包 |
| ET-06-18 | 无 WebView 残留 | E5 产物依赖树 + 进程快照 + 断网安装 | W-1..W-7 全过（§3.10） |

## 7. 状态

| 能力 | 状态 | 依据 |
|---|---|---|
| 布局分区/尺寸/回退 | ⬜ 目标 | 无源码；本章为规范 |
| dock/浮动/全屏/聚焦/多窗口 | ⬜ 目标 | 同上 |
| `man-ui` 控件（MU-REQ-01..22） | ⬜ **未实现/未开工** | `Man应用ui库\` 尚无源码；core 必须 portable/no_std |
| 键盘模型/快捷键表 | ⬜ 目标 | — |
| IME 状态机 | ⬜ 目标；**依赖 GL-08** | 平台后端由 U2 提供 |
| 剪贴板/拖放/鼠标 | ⬜ 目标 | — |
| 焦点/Tab 导航/无障碍 | ⬜ 目标（完整版 U5） | — |
| 渲染预算/脏矩形/字体回退/DPI/主题热更新 | ⬜ 目标；**60fps 依赖 GL-08** | — |
| 编辑面/gutter/minimap/diff/搜索/问题/终端/大纲 | ⬜ 目标 | — |
| 命令面板/可配置 keymap | ⬜ 目标 | — |
| `bootstrap/` | ⬜ 不存在；只允许 mock/probe/夹具/benchmark（路线收口） | 非产品路径；CI 门见 05 章 §3.8 |
| E5 Man GUI | ⬜ 阻塞（U1/U2 + GL-08；L8/L9 核心已落地以 status 为准） | HC-10；GAP-20 |
| 拼写检查 | ✅ **设计决定不做** | 标识符非自然语言；避免误报（§3.8.1） |
| 富文本复制 | ✅ **设计决定不做（v1）** | §3.6.3 |

## 8. 开放问题（EOQ）

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| EOQ-06-01 | `man-ui` 组件粒度：编辑器要"代码编辑面"，U1 只想给"绘制原语 + 文本布局"，谁负责视口/命中/光标？ | 决定 MU-REQ-07 的边界与工作量 | 建议 U1 提供 `code::Editor` 骨架（视口/命中/caret），编辑器的文本引擎与装饰层通过 **arena + 稳定 ID + `&dyn`** 注入（不用闭包式 provider/`Box`） |
| EOQ-06-02 | 多窗口共享 LSP 进程 vs 每窗口一个 | 内存/诊断路由/崩溃影响面 | 建议按 workspace 根共享；同根多窗口路由诊断 |
| EOQ-06-03 | 布局持久化用"千分比"还是像素 | 跨 DPI 一致性 vs 实现简单 | 建议千分比（像素在 DPI 变化后失真） |
| EOQ-06-04 | 命令/菜单/对话框声明文件的**单一源**与跨章一致（23 章表 vs 代码注册表） | Man-only 终态下的契约漂移 | 建议声明数据文件归编辑器仓库 `ui/decl/`，由契约快照脚本（21 章机制）生成/校验，**不再有两套实现** |
| EOQ-06-05 | 无障碍在 E0–E2（Man + man-ui U2 最小集）做到什么程度 | 是否要等 U5 完整语义树 | 建议 E0–E2 只做 U2 最小集（role/name/键盘可达/焦点可见），完整语义树推 U5/E5；在 18 章登记差异 |
| EOQ-06-06 | 编辑器是否允许 30fps 降级模式（超大文件） | UX 与"60fps"承诺冲突 | 建议允许，但必须在状态栏显示"性能模式"并在 17 章写清触发条件 |
| EOQ-06-07 | 浮动窗口能否跨进程/独立顶层窗口（Wayland 限制） | Linux Wayland 下多窗口行为 | 建议先做同进程多顶层窗口；Wayland 只允许 `xdg_toplevel`，不允许自由定位浮窗 → 浮动退化为"独立窗口" |
| EOQ-06-08 | `Ctrl+Alt+*` 在 AltGr 布局的可用性 | 快捷键冲突 | 已在 §4.2 禁止；需 23 章 keymap 校验器实现该规则 |
| EOQ-06-09 | **host backend 开工门**：GL-08 未落地时 U2/IME/60fps 全部阻塞 | E0/E2 排期 | 按 man-ui v1.1：U2 host backend 等 **GL-08（24 章）**；U1 core 可先 headless（Gate-L 后），**不得用 Rust/TS 临时控件顶上** |
| EOQ-06-10 | **token 单一源**：man-ui theme 模块拥有 token API/默认值，07 章只做 AS 映射 | 两处定义会漂移 | 建议 07 章删除 loader 设计，只保留 AS 映射/使用说明；编辑器 `ui/theme/style.man` 只消费 man-ui API |

## 9. 交叉引用

- **本章上游**：`Man编辑器开发\AGENTS.md`；`Man应用ui库\AGENTS.md`；`Man应用ui库\docs\editor-ui-requirements.md`（编辑器 UI 需求单一来源）；`Man应用ui库-开发规划清单.md` **v1.3（2026-12-19 编辑器 UI 合并）**；README §1 HC-02/03/04/05/12；25 章（护城河/最小堡垒）。
- **本章下游**：02（AS 风格总纲，布局与本章一致）、07（AS 映射与 token 使用；token 单源在 man-ui）、08（文本引擎，编辑面数据源）、09（装饰层接口）、10（导航/检查）、11（LSP 客户端，`diagnostics_updated`）、12（DAP 面板）、13（CLI/构建/终端）、17（EP 性能指标）、18（ET/UI 自动化）、23（快捷键与命令全表）。
- **契约/缺口登记**：21 章（LSP 语言智能 = **GAP-21**；E5 阻塞条件）、22 章（EOQ-06-01..10）、19 章（工作区信任影响拖放导入）。
- **语言侧**（校准日 2026-12-14，以 status 为准）：语言文档 14 章 §3.5（LSP：`textDocumentSync=1` 全量、临时 uri、无 tags/version；**hover/inlay hint ✅**、completion/definition/rename/semanticTokens/codeAction/documentSymbol 无 → **GAP-21**）；17 章（L8/L9 现状见 status）；**23 章（并发/内存模型 GAP-03）、24 章（平台契约/host std GAP-20/GL-08）**。
