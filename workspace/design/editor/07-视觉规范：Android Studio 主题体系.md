# 07 视觉规范：Android Studio 主题体系

> 本章是**可照着画**的视觉规格：区域尺寸、AS（Android Studio）映射、颜色/字体/间距建议值。
> **token 单一源（2026-12-14 收口）**：**token API 与默认值归 `man-ui`**（U2 theme 模块）；本章只做 **AS 映射与使用说明**（编辑器怎么用 token、尺寸/对比度/未使用灰的视觉口径），**不另建 loader/theme 引擎**。本章给出的 hex/尺寸是**建议默认值（目标/待 man-ui 校准）**，最终以 man-ui 发布物为准。
> **只参照 AS（Darcula/IntelliJ 新 UI）的布局与密度**，**不复制任何 Android Studio 素材/图标/字体文件**（§3.8.5）；所有色值与图标都是 Man 自定。
> 颜色以**表格给精确 hex**，并附 WCAG 对比度（按 WCAG 2.1 相对亮度公式计算，四舍五入到 0.1）。本章的 token 名是**跨章稳定契约**（§3.3、§3.13），09 章与 23 章必须用同一套名字；**值由 man-ui 校准**。
> **本文件 2026-12-14 收口。**

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 2026-12-14 收口：纯规范，**无任何实现**；token API/默认值归 man-ui（U2，未开工） |
| 事实基线 | 状态以 `status/manifest.json` + 语言文档 14/18/21/22 章为准（校准日 2026-12-14）；本章不手写 HEAD/测试数/诊断码 |
| 取值性质 | **建议默认值/目标**（待 man-ui 校准）；观感参照 AS Darcula/New UI；不取样 AS 资源文件，不使用 AS 图标 |
| 依赖 | 06 章（布局约束、控件清单；token 消费方）、09 章（未使用灰的数据来源与层叠）、23 章（token 全量速查）；**man-ui v1.1（token API/默认值所有者）** |
| 平台 | Windows（Segoe UI/Cascadia）、Linux（Noto/DejaVu/JetBrains Mono）；**不做 macOS** |

## 1. 本章范围

### 1.1 管什么

1. **区域布局尺寸**（左树 240–320px、底 panel 200–300px、状态栏 24px、行高/字号 12–14pt 等）与 ASCII 图。
2. **AS 映射与 token 使用说明**：背景/前景/边框/分隔线/选中/悬停/焦点/禁用/错误/警告/信息/成功；暗/亮两套建议值；对比度目标；**token API/默认值由 man-ui 提供，本章只给映射与建议默认**。
3. **语法/语义文本色**：普通/注释/字符串/数字/关键字/类型/函数/未使用/弃用。
4. **未使用变量灰色规则**（与 09 章协同）：token 名、颜色范围、优先级、层叠顺序、恢复规则；由 LSP/语义 token 驱动，**编辑器不做分析**。
5. **图标体系**：文件类型/工具窗口/gutter/断点/错误/警告/书签；尺寸/网格/单色+彩色规则；**不依赖平台图标**。
6. **字体/排版**：等宽字体栈、字号/行距/字距、CJK 回退、连字可关闭。
7. **间距/圆角/阴影/动画时长**（AS 风格：紧凑、少动画）。
8. **主题切换、高 DPI、系统暗色跟随、AS 功能区域对照**；**主题扩展的跨产品约定**（loader/校验归 man-ui，本章只写使用口径）；验收以 display-list/场景哈希为主、少量人工基线。

### 1.2 不管什么

| 不管 | 归谁 |
|---|---|
| 控件行为/事件/API | 06 章 §3.5 |
| 布局分区结构与停靠逻辑 | 06 章 §3.2/§3.3；本章只给像素与颜色 |
| 高亮分层与语义 token 映射规则 | 09 章；本章给"AS 类别 → token"的映射与建议值 |
| **主题 token API / 默认值 / `.mantheme` loader / 校验 / 热切换实现** | **man-ui v1.1（U2 theme 模块）**；本章只做 AS 映射与使用说明，**不另建 loader** |
| AS 素材、图标源文件、字体授权 | 不使用（§3.8.5） |
| 安装器/DPI 探测实现 | 16 章（doctor） |

## 2. 硬约束映射

| HC / 要求 | 本章落点 | 违反样子 |
|---|---|---|
| HC-05 AS 风格 | §3.2 区域尺寸、§3.12 功能对照、§3.10 紧凑间距 | 做成"大圆角卡片 + 大量留白"的现代 Web 风 |
| HC-06 未使用灰→白 | §3.6 完整规则、§3.5 token `syntax.unused.fg` | 编辑器自己算"有没有被读" |
| HC-03 UI 来自 man-ui | §3.3 AS 映射与 token 使用说明；**token API/默认值归 man-ui**，本章不建 loader（§3.13） | 把颜色硬编码在面板代码里（无 token 名）；在编辑器里另造一套 token 表/loader |
| HC-04 双平台 | §3.9 字体栈（Win/Linux 各一套）、§3.11 DPI | 只在 Windows 上量过 125% 就交付 |
| HC-11 无遥测 | 主题不联网、不下载"主题市场" | 首次启动拉取在线主题 |
| 无障碍（06 §3.6.8） | §3.7 对比度目标、§3.7.3 颜色非唯一信息通道 | 只用红色区分错误 |

## 3. 规范正文

### 3.1 视觉原则（AS 观感的 6 条）

| # | 原则 | 具体含义 | 反例 |
|---|---|---|---|
| V-1 | **紧凑** | 行高 22px、工具窗标题 28px、控件间距 4/8px 两档；一屏信息密度优先 | 32px 行高、16px 卡片间距 |
| V-2 | **无边框化分区** | 区与区之间用 1px 分隔线 + 背景明度差，不用粗边框/阴影 | 每个面板 1px 亮色描边 + 投影 |
| V-3 | **单色图标 + 少量语义色** | 工具窗口/工具栏图标单色（继承前景）；只有文件类型图标、状态图标带颜色 | 每个菜单项一个彩色 emoji 图标 |
| V-4 | **颜色只表达状态** | 彩色的职责：错误/警告/信息/成功、语法分类、选中/焦点；**不做装饰性彩色** | 用品牌色给按钮上渐变 |
| V-5 | **少动画** | 默认 0ms；只有工具窗滑出/toast 允许 120–150ms（06 §3.7.5） | 面板淡入 400ms、悬停放大 |
| V-6 | **不依赖素材** | 图标自绘（矢量或位图集）、字体用系统/开源栈；不复制 AS 资源 | 从 AS 安装目录拷 `icons.jar` |

### 3.2 区域尺寸（精确值）

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ 菜单栏 28                                                                     │
├───────────────┬────────────────────────────────────────────┬─────────────────┤
│ 左区 280      │ 编辑器 tab 栏 32                            │ 右区 320        │
│  ├ Project    │ ┌────────────────────────────────────────┐ │  ├ Inspections  │
│  │  240–320   │ │ 面包屑 26                               │ │  │  280–360     │
│  │            │ ├────────────────────────────────────────┤ │  │              │
│  ├ Structure  │ │ 代码区：行高 22 / 字号 13pt              │ │  ├ Notifications│
│  │  (55/45)   │ │ gutter: 行号 48–72 + 折叠 14 + 标记 16   │ │  │              │
│  │            │ │ minimap 100（可关）                      │ │  │              │
├───────────────┴────────────────────────────────────────────┴─────────────────┤
│ 底区 240（Build/Run/Debug/Terminal/Problems）200–300                          │
├──────────────────────────────────────────────────────────────────────────────┤
│ 状态栏 24                                                                     │
└──────────────────────────────────────────────────────────────────────────────┘
```

| 元素 | 值 | 说明 |
|---|---:|---|
| 菜单栏高 | 28px | 字号 12pt / `ui.text.menu.fg` |
| 菜单项水平内边距 | 10px | 项高 24px，下拉项高 24px |
| 左区默认 / 范围 | 280px / 240–320px | 06 章约束 160–480，**设计默认 280** |
| 右区默认 / 范围 | 320px / 280–360px | 默认隐藏 |
| 底区默认 / 范围 | 240px / 200–300px | 默认隐藏 |
| 工具窗标题栏 | 28px | 标题 12pt + 右侧 2 个图标按钮（16px） |
| 工具窗内边距 | 8px | 树/表贴边（列表自带 4px 缩进） |
| tab 栏 | 32px | tab 宽 80–240px；关闭按钮 16px；溢出下拉 |
| 面包屑 | 26px | 字号 12pt，分隔符 `›` |
| 代码行高 | 22px | `round(font_px × 1.30)`，13pt@96dpi = 17.3px → 22px |
| 编辑器默认字号 | 13pt（12–14pt 可选） | 等宽；见 §3.9 |
| gutter 宽 | 48–72px 自适应 | = 位数 × 字符宽 + 8（行号右对齐）+ 折叠 14 + 标记 16 |
| 折叠标记 | 14×22px | 悬停显示，默认半透明 |
| gutter 标记 | 16×16px 居中 | 断点/错误/警告/书签（§3.8.4） |
| minimap | 100px（80–120） | 右侧；可关；>2 万行自动关 |
| 状态栏 | 24px | 字号 11pt；项左右内边距 8px；分隔 1px |
| 分割条 | 4px（命中 8px） | 悬停变 `ui.border.focus` |
| 滚动条 | 8px（悬停 12px） | 圆角 4px；轨道透明 |
| 输入框高 | 24px（单行）/ 自适应（多行） | 内边距 4/6px |
| 按钮高 | 24px（工具条）/ 28px（对话框主按钮） | 圆角 4px |
| 树行高 | 22px | 缩进 16px/层；展开箭头 12px |
| 表头高 | 24px | 行高 22px |
| 弹层（菜单/补全）项高 | 24px | 最小宽 160px，最大 640px |
| 对话框最小宽 | 360px | 按钮区高 48px |
| toast | 宽 320–420px，右下 16px 边距 | 最多 5 条堆叠，间隔 8px |
| 最小窗口 | 960×600 | 06 §3.2 |

### 3.3 token 体系与命名（AS 映射口径）

> **归属（2026-12-14）**：token 的 **API 与默认值由 man-ui 拥有**（U2 `theme`，未开工）；本章定义的是**跨章命名契约 + AS 映射建议 + 建议默认值**，供 man-ui 校准时采用。**本章值标"目标/待 man-ui 校准"**；编辑器不另建 token 表或 loader。

**命名规则**（跨章稳定契约，改名=破坏性变更）：

```text
ui.<表面>.<角色>[.<状态>]        例如 ui.editor.selection.bg / ui.tab.active.fg
syntax.<类别>[.<子类>]           例如 syntax.keyword.control / syntax.literal.number
icon.<用途>[.<状态>]            例如 icon.tool.project / icon.gutter.breakpoint
```

- 状态后缀只允许：`hover` / `active` / `selected` / `focus` / `disabled` / `error`。
- 颜色值只写 **sRGB hex**（`#RRGGBB` 或 `#AARRGGBB` 带透明度）；不写 `rgb()`/颜色名。
- 语义 token（`syntax.*`）**只由高亮层使用**；面板/控件不得引用 `syntax.*`（反之亦然）。
- 所有 token 必须**两套主题都有值**；缺失 → 主题加载失败并回退内置主题（校验/加载归 man-ui，§3.13 只写使用口径）。

### 3.4 基础色板：表面 / 文本 / 状态（**建议默认值，目标/待 man-ui 校准**）

> 对比度 = 与**同级背景**的比值（文本 token 对 `ui.editor.bg` 或 `ui.panel.bg`；边框对背景）。深色背景基准 `ui.window.bg` = `#1E1F22`。**下列 hex 是 AS 映射建议，最终以 man-ui token API 的默认值为准。**

#### 3.4.1 表面（surface）

| token | 暗色 | 亮色 | 用途 |
|---|---|---|---|
| `ui.window.bg` | `#1E1F22` | `#FFFFFF` | 窗口底色/编辑器底色 |
| `ui.panel.bg` | `#2B2D30` | `#F7F8FA` | 工具窗、侧栏 |
| `ui.panel.header.bg` | `#2B2D30` | `#F0F2F5` | 工具窗标题栏 |
| `ui.elevated.bg` | `#313438` | `#FFFFFF` | 菜单/弹层/对话框/补全 |
| `ui.hover.bg` | `#393B40` | `#EDF1F7` | 行/项悬停 |
| `ui.pressed.bg` | `#43464D` | `#DDE4EE` | 按下 |
| `ui.selected.bg` | `#2E436E` | `#D4E2FF` | 选中行（树/表/列表） |
| `ui.selected.inactive.bg` | `#343A45` | `#E7ECF5` | 失焦时的选中行 |
| `ui.editor.bg` | `#1E1F22` | `#FFFFFF` | 代码区 |
| `ui.editor.gutter.bg` | `#1E1F22` | `#FFFFFF` | gutter（与代码同色，靠分隔线区分） |
| `ui.editor.current-line.bg` | `#26282C` | `#F5F7FA` | 当前行 |
| `ui.editor.selection.bg` | `#214283` | `#B9D3F5` | 选区 |
| `ui.editor.selection.inactive.bg` | `#2B3A55` | `#DCE7F5` | 失焦选区 |
| `ui.editor.find-match.bg` | `#4E5D2B` | `#FFF2A8` | 搜索命中 |
| `ui.editor.find-current.bg` | `#6B7F35` | `#FFD54F` | 当前命中 |
| `ui.editor.ime.preedit.fg` | `#DFE1E5` | `#1F2328` | IME 组合文本（带下划线） |
| `ui.editor.whitespace.fg` | `#4A4E55` | `#C9CDD3` | 空白符点（默认关） |
| `ui.editor.indent-guide.fg` | `#34373B` | `#E3E6EA` | 缩进参考线 |
| `ui.scrim.bg` | `#00000066` | `#00000040` | 模态遮罩 |
| `ui.tooltip.bg` | `#3A3D42` | `#FFFFFF` | tooltip（亮色带 1px 边框） |
| `ui.statusbar.bg` | `#2B2D30` | `#F0F2F5` | 状态栏 |
| `ui.menu.bg` | `#313438` | `#FFFFFF` | 菜单/上下文菜单 |
| `ui.input.bg` | `#1E1F22` | `#FFFFFF` | 输入框（亮色带边框） |
| `ui.toast.bg` | `#313438` | `#FFFFFF` | toast |
| `ui.diff.inserted.bg` | `#274A2B` | `#DDF5DD` | diff 新增行 |
| `ui.diff.deleted.bg` | `#4A2626` | `#FFE0E0` | diff 删除行 |
| `ui.diff.modified.bg` | `#2E3A52` | `#E3ECFF` | diff 修改行 |
| `ui.minimap.bg` | `#26282C` | `#F5F7FA` | minimap 底 |
| `ui.minimap.viewport.bg` | `#FFFFFF14` | `#00000010` | minimap 视口框 |

#### 3.4.2 文本与边框

| token | 暗色 | 亮色 | 暗色对比 | 亮色对比 | 用途 |
|---|---|---|---|---:|---:|
| `ui.text.fg` | `#DFE1E5` | `#1F2328` | 12.6 | 15.8 | 正文 |
| `ui.text.secondary.fg` | `#B4B8BF` | `#5A6067` | 8.3 | 6.4 | 次要信息（路径、计数） |
| `ui.text.tertiary.fg` | `#8A8F98` | `#6E737B` | 5.1 | 4.8 | 提示文字 |
| `ui.text.disabled.fg` | `#6F737A` | `#8A8F96` | 3.5 | 3.3 | 禁用（≥3:1 即可） |
| `ui.text.link.fg` | `#6BA1FF` | `#1F5FBF` | 6.4 | 6.1 | 链接/可点击 |
| `ui.text.inverse.fg` | `#1E1F22` | `#FFFFFF` | — | — | 反白（主按钮文字） |
| `ui.border.default` | `#393B40` | `#D3D6DB` | — | — | 控件边框/分隔 |
| `ui.divider.fg` | `#34373B` | `#E3E6EA` | — | — | 1px 分隔线 |
| `ui.border.focus` | `#3574F0` | `#3574F0` | 3.9 | 4.3 | 焦点环/分割条悬停（非文本，≥3:1 达标） |
| `ui.accent.bg` | `#3574F0` | `#3574F0` | — | — | 主按钮/进度/停放预览 |
| `ui.accent.hover.bg` | `#4A82F2` | `#2A64D8` | — | — | 主按钮悬停 |
| `ui.scrollbar.thumb.bg` | `#4A4E55` | `#C6CAD1` | — | — | 滚动条滑块 |
| `ui.scrollbar.thumb.hover.bg` | `#5C616A` | `#ADB2BA` | — | — | 滑块悬停 |

> ⚠️ `ui.accent.bg` 作为**文字**色在暗色下只有 3.9:1（不达 AA）→ **只用于填充/边框/进度**，链接文字一律用 `ui.text.link.fg`。

**图标前景色 token（供 §3.8 使用）**：

| token | 暗色 | 亮色 | 用途 |
|---|---|---|---|
| `icon.fg` | `#B4B8BF` | `#5A6067` | 单色图标默认 |
| `icon.fg.hover` | `#DFE1E5` | `#1F2328` | 悬停 |
| `icon.fg.selected` | `#DFE1E5` | `#1F2328` | 选中 |
| `icon.fg.disabled` | `#6F737A` | `#8A8F96` | 禁用 |
| `icon.accent.fg` | `#6BA1FF` | `#1F5FBF` | 强调图标（运行/链接） |

#### 3.4.3 状态色

| token | 暗色 | 亮色 | 暗色对比 | 亮色对比 | 用途 |
|---|---|---|---|---:|---:|
| `ui.state.error.fg` | `#F75464` | `#C7222D` | 5.0 | 5.7 | 错误文字/计数 |
| `ui.state.error.bg` | `#3A1D1F` | `#FDECEC` | — | — | 错误行背景（Problems 选中） |
| `ui.state.warning.fg` | `#E8A33D` | `#8A6100` | 7.6 | 5.6 | 警告 |
| `ui.state.warning.bg` | `#3A2E17` | `#FFF6E0` | — | — | 警告行背景 |
| `ui.state.info.fg` | `#56A8F5` | `#0B5FBF` | 6.5 | 6.2 | 信息 |
| `ui.state.info.bg` | `#1B2C3F` | `#E8F2FF` | — | — | 信息条 |
| `ui.state.success.fg` | `#62B543` | `#1F7A1F` | 6.4 | 5.4 | 成功 |
| `ui.state.success.bg` | `#1F331A` | `#E9F7E9` | — | — | 成功条 |
| `ui.state.squiggle.error` | `#F75464` | `#C7222D` | — | — | 波浪线（2px） |
| `ui.state.squiggle.warning` | `#E8A33D` | `#B07A00` | — | — | 波浪线 |
| `ui.gutter.error.fg` | `#F75464` | `#C7222D` | — | — | gutter 错误标记 |
| `ui.gutter.warning.fg` | `#E8A33D` | `#B07A00` | — | — | gutter 警告标记 |

**状态色使用规则**：

| # | 规则 |
|---|---|
| S-1 | error/warning 必须**同时**出现在：文字色（或图标）+ gutter 标记 + Problems 列表；不允许只靠颜色 |
| S-2 | 同一行同时有 error 与 warning → gutter 只显示 error（取最高级），Problems 两条都列 |
| S-3 | 行背景色（`*.bg`）只用于**选中/当前行/悬停**，不整行铺红（整行红会压掉语法色） |
| S-4 | 状态色不参与语法着色；语法色不表示错误（错误永远走诊断通道，见 09 §3.5） |

### 3.5 语法与语义着色 token（**建议默认值，目标/待 man-ui 校准**）

> 这些 token **只给高亮层用**（09 章）。分类由 09 章决定，颜色只在这里；**hex 为 AS 映射建议，最终以 man-ui token API 默认值为准**。暗/亮对比度均对 `ui.editor.bg`。

| token | 暗色 | 亮色 | 暗对比 | 亮对比 | 09 章用途 |
|---|---|---|---:|---:|---|
| `syntax.text.fg` | `#DFE1E5` | `#1F2328` | 12.6 | 15.8 | 普通标识符/标点默认 |
| `syntax.keyword.fg` | `#CF8E6D` | `#A54E1A` | 6.1 | 5.7 | `let/fn/struct/enum/const/static/mod/use/unsafe/extern/as` |
| `syntax.keyword.control.fg` | `#C77DBB` | `#7A2F6E` | 5.6 | 8.5 | `if/else/while/for/in/loop/match/break/continue/return` |
| `syntax.type.fg` | `#4EC9B0` | `#1F6F8B` | 8.1 | 5.7 | 用户类型（`Point`/`Error`） |
| `syntax.type.builtin.fg` | `#4EC9B0` + 常规字重 | 同 | 8.1 | 5.7 | `i32/u8/f64/bool/char/str` |
| `syntax.type.capability.fg` | `#E0B04A` | `#8A6D00` | 8.2 | 4.9 | `Cap<T>`（能力：金色=钥匙） |
| `syntax.type.format.fg` | `#C2A0F5` | `#5B3FA8` | 7.6 | 7.7 | `Format`（插值结果类型） |
| `syntax.function.fg` | `#FFC66D` | `#795E26` | 10.6 | 6.1 | 函数名（定义与调用） |
| `syntax.function.lib.fg` | 同 `syntax.function.fg` + **斜体** | 同 | — | — | 库函数（`print`/`size_of` 等 BI 内建） |
| `syntax.variable.fg` | `#DFE1E5` | `#1F2328` | 12.6 | 15.8 | 局部变量 |
| `syntax.variable.parameter.fg` | `#D6DCE4` | `#2A3036` | 11.9 | 13.3 | 参数（微亮/微暗，避免与局部混看） |
| `syntax.field.fg` | `#9CC7E8` | `#2A5D8F` | 9.2 | 6.9 | 字段 `p.x` |
| `syntax.enum.variant.fg` | `#B5CEA8` | `#3A6B1E` | 9.7 | 6.4 | `Error::Busy` 的变体名 |
| `syntax.constant.fg` | `#D7BA7D` | `#6A4B00` | 9.1 | 8.0 | `const`/`static` 名 |
| `syntax.namespace.fg` | `#C8CDD6` | `#4A5057` | 10.5 | 8.2 | `.mans` 库名/模块名 |
| `syntax.literal.string.fg` | `#6AAB73` | `#2E7D32` | 6.0 | 5.1 | 字符串 |
| `syntax.literal.string.interp.fg` | `#7FD1C8` | `#00695F` | 9.3 | 6.6 | `@name`/`@{expr}` 的**插值片段** |
| `syntax.literal.number.fg` | `#2AACB8` | `#00697A` | 6.0 | 6.4 | 整数/浮点/后缀 |
| `syntax.literal.char.fg` | `#6AAB73` | `#2E7D32` | 6.0 | 5.1 | 字符字面量 |
| `syntax.operator.fg` | `#A9B7C6` | `#4A5057` | 8.1 | 8.2 | 运算符/`=>`/`::`/`&`/`*` |
| `syntax.comment.fg` | `#828C7C` | `#5F6B58` | 4.7 | 5.6 | `//` 与 `/* */` |
| `syntax.comment.doc.fg` | `#A0AA98` | `#4E5A48` | 6.8 | 7.3 | 文档注释（目标形态；04 章 §3.3.3） |
| `syntax.attribute.fg` | `#B0A0E8` | `#5B3FA8` | 7.1 | 7.7 | `#[...]` 的属性名与括号 |
| `syntax.attribute.argument.fg` | `#C8BCF0` | `#4A3585` | 9.3 | 9.8 | 属性参数（`C`/`user`/`16`） |
| `syntax.asm.placeholder.fg` | `#E0B04A` + **粗体** | `#8A6D00` + 粗体 | 8.2 | 4.9 | `asm!` 模板里的 `$0`/`$1`/`$$` |
| `syntax.unsafe.fg` | `#E8747F` | `#B0313C` | 5.7 | 6.3 | `unsafe` 关键字/块标记 |
| `syntax.deprecated.fg` | 继承原色 + **删除线** | 同 | — | — | 弃用（`#[deprecated]` 目标形态） |
| **`syntax.unused.fg`** | **`#858A92`** | **`#6E737B`** | **4.8** | **4.8** | 未使用变量/参数（§3.6） |

**着色决策记录**：

| # | 决策 | 理由 |
|---|---|---|
| C-1 | 关键字与关键字.控制**两色**（橙/品红） | AS 里控制流与声明关键字可区分，降低扫读成本；用户可在主题里把两值设成同一色 |
| C-2 | `Cap<T>` **金色**、`Format` **紫色** | 这两个是 Man 特有且常被误用的内建（03 章 BI-07/BI-08），必须一眼认出 |
| C-3 | `unsafe` 给**红系但不等同错误红** | 语义是"契约标记"不是错误；错误红只用于波浪线/gutter |
| C-4 | 注释**偏绿灰**而非纯灰 | 与未使用灰（`#858A92`）拉开色相，避免"注释 vs 未使用"混淆（§3.6） |
| C-5 | 参数只做**微调明度**，不加新色相 | 参数与局部同族，色相多了会失去层次 |
| C-6 | `true/false` 用关键字色 | 语言侧把它们计入关键字（03 章 KP-26/27） |
| C-7 | `deprecated` 用**删除线**而不是换色 | 换色会与 unused 灰冲突（两者可同时存在） |

#### 3.5.1 语义修饰符与 Man 特有标记的视觉落点（与 09/11 章对齐）

> 09 章产出"样式类别 + 修饰符"，11 章 §8.6 给了一个**候选**映射（`syntax.parameter`/`syntax.property`/`syntax.macro` 等名字）。
> **本章是 token 命名的权威**：以本表为准；11 章 §8.6 里的等价名走别名表（§3.13.2），差异登记在 09 §4.3。

| 语义类别/修饰符 | 本章 token | 暗色 | 亮色 | 表达方式 |
|---|---|---|---|---|
| `namespace` | `syntax.namespace.fg` | `#C8CDD6` | `#4A5057` | 只换色 |
| `macro`（`asm!` 的 `asm`） | `syntax.keyword.fg` | `#CF8E6D` | `#A54E1A` | 与关键字同色（`asm` 本就是关键字 KP-24） |
| modifier `mutable` | `syntax.mutable.fg` | **继承**原类别 | 继承 | 默认**不换色**；可选"可变=虚线下划线" |
| modifier `internal` | `ui.opacity.internal` = **0.70** | — | — | 前景 alpha ×0.70，不改色相 |
| modifier `domainKernel` | `syntax.domain.kernel.fg` | `#8FB8D8` | `#2A5D8F` | 函数名后徽标文字色 |
| modifier `domainUser` | `syntax.domain.user.fg` | `#C8A24A` | `#7A5A00` | 函数名后徽标文字色 |
| modifier `format` | `syntax.literal.string.interp.fg` | `#7FD1C8` | `#00695F` | 插值片段换色 |
| `Cap<T>` | `syntax.type.capability.fg` | `#E0B04A` | `#8A6D00` | 只换色 |
| `Format` | `syntax.type.format.fg` | `#C2A0F5` | `#5B3FA8` | 只换色 |
| `asm!` 模板占位 `$0` | `syntax.asm.placeholder.fg` | `#E0B04A` + 粗体 | `#8A6D00` + 粗体 | 换色 + 字重 |
| `unsafe` | `syntax.unsafe.fg` | `#E8747F` | `#B0313C` | 只换色（不做背景 tint） |
| modifier `deprecated` | `syntax.deprecated.fg` | 继承 + 删除线 | 同 | 只加装饰 |
| modifier `unused` | `syntax.unused.fg` | `#858A92` | `#6E737B` | 换色（§3.6） |

**规则**：

| # | 规则 |
|---|---|
| SR-1 | 一个语义类别**最多**映射到一个 token；token 可被多个类别共用（如 `macro`→`keyword`） |
| SR-2 | modifier 只允许两种表达：**换色**或**装饰**（下划线/删除线/alpha）；**不允许**改背景色（会与选中/搜索背景打架） |
| SR-3 | `unused` 是唯一允许**降低对比度**的 modifier；其余 modifier 的前景色必须 ≥4.5:1 |
| SR-4 | `internal` 的 0.70 alpha 会降到约 3.8:1——它是**降级提示**（信息在 Problems/tooltip 里有）；HC 模式下改为 **alpha 1.0 + 虚线**（保持可读） |

### 3.6 未使用变量灰色规则（与 09 章协同，本规范是唯一视觉口径）

> **数据来源**：LSP 诊断 `W-UNUSED-VARIABLE`（severity=2）与/或 semantic token modifier `unused`；**编辑器不做任何"是否被读"的分析**（HC-06/HC-07）。
> **语义契约、时间线、性能**在 09 章 §3.6；本节只定义**画成什么样、和谁叠、谁赢**。

#### 3.6.1 精确取值

| 项 | 值 | 说明 |
|---|---|---|
| token | `syntax.unused.fg` | 唯一入口；`ui.editor.unused.fg` **不是**合法别名（防止两处定义） |
| 暗色默认 | `#858A92` | 对比 4.8:1（≥AA）。观感参照 Darcula 的"灰字" |
| 亮色默认 | `#6E737B` | 对比 4.8:1 |
| 允许范围 | 暗色 **4.5:1–5.5:1**；亮色 **4.5:1–5.5:1** | 低于 4.5 不可读；高于 5.5 会失去"变灰"的语义 |
| 参照值（**不推荐作默认**） | 暗 `#7F848E`（≈4.4:1） | 常见 AS 灰观感值，但**不达 AA**；只允许用户主题显式选用并标注（§3.13） |
| 字重/字形 | **不变**（不加粗、不斜体、不加删除线） | 斜体留给 `function.lib`；删除线留给 `deprecated` |
| 装饰 | **无波浪线**（unused 的波浪线默认关，可开） | 避免与真正错误混淆 |
| 作用范围 | **声明处的标识符本身**（`let` 的名字、参数名）；其他出现处**不灰** | AS 同款；范围收窄算法在 09 §3.6.3 |

#### 3.6.2 层叠顺序（谁覆盖谁）

**前景色层叠（从低到高）**：

```text
P1 语法/词法基色（syntax.*）
      ↓ 被覆盖
P2 语义 token 覆盖（LSP semanticTokens，09 §3.4）
      ↓ 被覆盖
P3 诊断状态覆盖：unused（灰） / deprecated（删除线，只加装饰不改色）
      ↓ 被覆盖
P4 遮挡态专用前景：选中 / 搜索命中 / 当前行（§3.6.4）
```

**背景色层叠（从低到高）**：`diff 行背景 < 当前行 < 选区 < 搜索命中 < 当前命中`。

| 优先级 | 规则 |
|---|---|
| P3-1 | `unused` **覆盖**语义/词法前景色（未使用的变量不再是"变量色"，而是灰） |
| P3-2 | `unused` **不改变**背景、不改变字形；与 `deprecated` 同时存在时：**灰色前景 + 删除线** |
| P3-3 | `unused` 与 error/warning **同处一行**时：前景仍灰（诊断在波浪线/gutter 表达） |
| P4-1 | 选中态：不用 `syntax.unused.fg`，改用 `ui.editor.unused.selection.fg`（灰在选中蓝底上只有 2.8:1） |
| P4-2 | 搜索命中态：改用 `ui.editor.unused.search.fg` |
| P4-3 | 当前行（仅背景变化）：改用 `ui.editor.unused.current-line.fg` |
| P4-4 | **diff 视图中不叠加 unused 灰**：改用行尾"未使用"小灰点 + hover 文本 |
| P4-5 | 断点/书签是 **gutter** 通道，与前景无关；同处一行时 gutter 显示断点，行内文字仍灰 |

#### 3.6.3 范围收窄（从诊断 range 到"标识符"）

语言侧当前 `W-UNUSED-VARIABLE` 的 range 覆盖**整条 `let` 语句**（`Stmt::Let.span`：从 `let` 到初始化表达式末尾）或**参数的 `name: Type`**（语言文档 08 章 §5.6；仓库实测行为以 status 为准，行号不写死）。直接按 range 涂灰会把 `let x = 1` 整条涂灰。

**规则（纯词法，不做语义分析；算法与伪代码在 09 §3.6.3）**：

| 步骤 | 动作 |
|---|---|
| 1 | 取诊断 range 的起始行，从 range 起点向后找**第一个标识符 token**；若它前面紧邻 `let`/`mut`（跳过空白）→ 它就是声明名 |
| 2 | 若 range 内是 `name : Type`（参数形态）→ 取冒号前的标识符 |
| 3 | 都失败（range 非法/跨行/空）→ **降级为整段 range 涂灰**，并记一条 debug 日志（不弹窗） |
| 4 | 收窄后的区间长度必须 = 标识符长度；否则回退到步骤 3 |

> 向语言侧提需求：把 `W-UNUSED-VARIABLE` 的 span 收窄到标识符（登记 21 章）——收窄后编辑器这段逻辑自动退化为 no-op。

#### 3.6.4 与选中/搜索/断点叠加的精确取值

| 叠加场景 | 使用的前景色 token | 暗色值 | 对比度（对该场景背景） |
|---|---|---|---:|
| 普通（编辑器底） | `syntax.unused.fg` | `#858A92` | 4.8（对 `#1E1F22`） |
| 选中（`#214283`） | `ui.editor.unused.selection.fg` | `#B4BAC4` | 5.0 |
| 搜索命中（`#4E5D2B`） | `ui.editor.unused.search.fg` | `#C8CDD6` | 4.5 |
| 当前行（`#26282C`） | `ui.editor.unused.current-line.fg` | `#8D929A` | 4.7 |
| 断点行 | 不换 token（gutter 另有标记） | `#858A92` | 4.8 |
| diff 行 | **不灰**（行尾灰点 + tooltip「未使用，编译器警告 W-UNUSED-VARIABLE」） | `#858A92` 点 | — |
| 亮色 + 选中（`#B9D3F5`） | `ui.editor.unused.selection.fg`（亮） | `#4E535B` | 5.1 |

**叠加态 token 定义（只允许这 4 个，不许再加）**：

| token | 暗色 | 亮色 | 约束 |
|---|---|---|---|
| `ui.editor.unused.selection.fg` | `#B4BAC4` | `#4E535B` | 只用于"选中 + unused" |
| `ui.editor.unused.search.fg` | `#C8CDD6` | `#4A4F57` | 只用于"搜索命中 + unused" |
| `ui.editor.unused.current-line.fg` | `#8D929A` | `#656A72` | 只用于"当前行 + unused" |
| `ui.editor.unused.gutter-dot.fg` | `#858A92` | `#6E737B` | diff 视图里的"未使用"行尾点 |

**为什么不在选中态硬顶灰**：`#858A92` 在 `#214283` 上只有 **2.8:1**，选中后"未使用"的变量会看不清——而选中恰恰是用户要读它的时候。所有 P4 覆盖值都必须 ≥4.5:1。

#### 3.6.5 恢复（灰 → 白）

| 事件 | 视觉变化 |
|---|---|
| 新一次 `publishDiagnostics` 里该声明**不再**有 `W-UNUSED-VARIABLE` | 同一帧内恢复 `syntax.variable.fg`/`syntax.variable.parameter.fg`（无过渡动画） |
| 用户读取变量（新增一处使用） | 编辑器发 `didChange` → 语言侧重分析 → 诊断消失 → 恢复；**编辑器不预判、不乐观恢复** |
| 文件出现编译错误（语言侧有错时不发警告） | 灰消失（诊断集合被替换）；状态栏显示错误数；**不**保留旧的灰 |
| LSP 不可用/超时 | 所有 unused 灰清除（不显示），Problems 条目标"上次结果（已过期）" |
| 关闭文件 | 清除该文件所有装饰（释放 range 索引） |
| 撤销回到"未读" | 等下一次诊断返回才变灰，不做本地回滚 |

### 3.7 对比度与 WCAG 目标

| 类别 | 目标 | 判据 | 例外 |
|---|---|---|---|
| 正文/标识符 | ≥ **4.5:1** | WCAG 2.1 AA（1.4.3） | 禁用态（3:1）、`unused` 的参照值（需主题显式声明） |
| 大字号（≥18pt 或 ≥14pt 粗体） | ≥ 3:1 | 1.4.3 | — |
| 非文本 UI（边框/图标/焦点环/滚动条） | ≥ **3:1** | 1.4.11 | 纯装饰分隔线 |
| 禁用控件 | ≥ 3:1（不强制 AA） | 1.4.3 豁免 | 仍需可辨认 |
| 焦点指示 | ≥ 3:1 且对比相邻色 | 2.4.11（目标） | — |
| 颜色不唯一 | 状态必须另有图标/文字/形状 | 1.4.1 | — |
| 文本缩放 | 100%–300% 不截断 | 1.4.4 | 见 06 §3.7.4 |

**检查方式**：

1. **token 对表检查（CI 可跑，归 man-ui + 编辑器消费方）**：脚本遍历 `token × 背景` 配对，任一 < 阈值 → 构建失败（本章已给全部对比度建议值）。
2. **display-list/场景哈希为主**：同一布局/主题/DPI 导出 **display-list JSON 或场景哈希** 做 diff（主判据，稳定、可入库、不依赖抗锯齿）；**少量人工基线**只用于观感抽查（不逐像素、不把大图入库）。
3. **token 采样（辅助）**：在 12 个固定坐标校验"取到的 token 名 → 值"映射正确（不是像素截图比对）。
4. **人工评审**：暗/亮/高对比度三套各看一遍 8 个典型界面（编辑器/树/Problems/对话框/菜单/终端/diff/toast）——**少量、抽样**。

**已知不达标项（登记，不隐藏）**：

| 项 | 实测 | 处置 |
|---|---|---|
| 暗色 `ui.accent.bg` 作文字 | 3.9:1 | 禁止作文字（§3.4.2 注） |
| 暗色 `#7F848E`（参照灰） | ≈4.4:1 | 仅用户主题显式选择；默认不用（§3.6.1） |
| 亮色 `ui.text.disabled.fg` | 3.3:1 | 禁用态豁免，仍 ≥3:1 |

### 3.8 图标体系

#### 3.8.1 网格与尺寸

| 尺寸 | 用途 | 网格 | 内容安全区 | 线宽（单色） |
|---|---|---|---|---|
| 16×16 | 树、菜单、工具窗标题、gutter（部分）、状态栏 | 16 网格 | 14×14（留 1px） | 1px（设备像素对齐） |
| 20×20 | 工具栏按钮、tab 关闭 | 20 网格 | 18×18 | 1.5px |
| 24×24 | 对话框按钮、大工具栏 | 24 网格 | 20×20 | 1.5px |
| 32×32 | 欢迎页/空状态 | 32 网格 | 28×28 | 2px |

- 交付形态：**矢量优先**（路径 + 填充规则），另出 @1x/@1.5x/@2x/@3x 位图兜底（06 §3.7.4）。
- 所有图标在**逻辑像素**网格上设计，绘制时按 scale 对齐设备像素；**不允许**半像素描边。

#### 3.8.2 单色图标（工具窗/动作）

| 规则 | 说明 |
|---|---|
| 颜色 | 不写死颜色；由 `icon.fg`、`icon.fg.hover`、`icon.fg.selected`、`icon.fg.disabled` 染色 |
| 状态 | 选中/悬停只换前景色，**不换形状、不缩放** |
| 语义 | 形状必须自解释（Project=文件夹树、Structure=层级线、Problems=感叹号圆、Terminal=`>_`、Debug=虫子/暂停、Build=锤子、Run=三角、Notifications=铃铛、Inspections=放大镜+对勾） |
| 命名 | `icon.tool.<panel>`、`icon.action.<verb>`（`icon.action.save`/`run`/`debug`） |

#### 3.8.3 文件类型图标（少量彩色）

| 类型 | 图标 | 颜色 | 说明 |
|---|---|---|---|
| `.man` | 文档 + 折角 + `M` 字形 | 主色 `#4EC9B0`（底 `#1F3B36`） | 语言主文件 |
| `.mans` | 文档 + 库标记（三条横线） | 主色 `#E0B04A` | 库/签名文件 |
| `mans.toml` / `mans.lock` | 齿轮/锁 | `#B4B8BF`（锁用 `#D7BA7D`） | 项目文件 |
| `.md` | 文档 | `#9CC7E8` | 文档 |
| 目录 | 文件夹 | `#C8A24A`（打开态变亮） | — |
| 未知类型 | 通用文档 | `#8A8F98` | **必须有兜底**，不允许空白 |

**规则**：文件类型图标最多 **2 色**；不使用 emoji；不按扩展名猜"语言"（`.man` 之外不承诺语法高亮，09 §3.2）。

#### 3.8.4 gutter 图标（16×16，居中于 22px 行高）

| 标记 | 形状 | 颜色 | 状态 |
|---|---|---|---|
| 断点（启用） | 实心圆 r=5 | `#E05555`（暗）/`#C0392B`（亮） | 点击切换 |
| 断点（禁用） | 空心圆 r=4，1.5px 描边 | 同上 | 右键菜单 |
| 断点（条件） | 实心圆 + 右上角小菱形 | 同上 | — |
| 错误 | 圆形 + `!` | `ui.gutter.error.fg` | 点击跳 Problems |
| 警告 | 三角 + `!` | `ui.gutter.warning.fg` | 同上 |
| 书签 | 书签形状（下方切角） | `#6BA1FF` | 点击切换 |
| 折叠标记 | `▸`/`▾`（14×14） | `ui.text.secondary.fg` | 悬停才显形 |
| 当前执行行（调试） | 右向箭头 + 行底色 | `ui.state.info.fg` | DAP 提供 |

**规则**：同一行 gutter 只放**一个**标记，优先级：执行行 > 断点 > 错误 > 警告 > 书签 > 折叠标记；多个诊断取最高级（error > warning），Problems 里全列。

#### 3.8.5 不依赖平台图标（硬规则）

| # | 规则 |
|---|---|
| IC-1 | **禁止**调用系统图标主题（GTK icon theme / Windows shell 图标）作为 UI 图标；只有"在文件管理器里打开所在目录"这类**外部动作**可让 OS 显示图标 |
| IC-2 | 图标随安装包分发（`assets/icons/`），不联网下载 |
| IC-3 | 图标文件带版本（`iconset-1`），主题可整体替换图标集（§3.13），但**尺寸/网格契约不变** |
| IC-4 | 不复制 Android Studio 的 `icons.jar`/SVG；需要相似概念时**自绘**（形状可相似，路径数据必须原创） |

### 3.9 字体与排版

#### 3.9.1 字体栈

| 用途 | Windows（优先序） | Linux（优先序） | 说明 |
|---|---|---|---|
| 编辑器等宽 | `Cascadia Mono` → `Cascadia Code` → `Consolas` → `DejaVu Sans Mono` | `JetBrains Mono` → `Cascadia Mono` → `DejaVu Sans Mono` → `Liberation Mono` | 只列**随系统/开源**字体，不打包商用字体 |
| 编辑器 CJK 回退 | `Microsoft YaHei UI` → `Noto Sans Mono CJK SC` → `Sarasa Mono SC` | `Noto Sans Mono CJK SC` → `Source Han Mono SC` → `WenQuanYi Zen Hei Mono` | 按**字符簇**回退（06 §3.7.3） |
| UI 界面 | `Segoe UI Variable Text` → `Segoe UI` → `Tahoma` | `Inter` → `Noto Sans` → `Source Han Sans SC` → `Noto Sans CJK SC` | 中文走回退 |
| UI CJK 回退 | `Microsoft YaHei UI` | `Noto Sans CJK SC` | — |
| 终端 | 同编辑器等宽 | 同编辑器等宽 | 终端**必须**等宽，否则对齐崩 |

**规则**：

| # | 规则 |
|---|---|
| F-1 | 字体缺失不报错，按栈回退；**全部缺失**时用内置位图等宽字体（兜底，保证能显示） |
| F-2 | 不从网络下载字体；安装包只带兜底位图字体（≤200KB） |
| F-3 | 设置里必须列出"实际生效字体"（doctor 也报，16 章） |
| F-4 | 字体宽度变化（CJK 回退度量不同）**不能**改变列宽计算——列宽以主字体 advance 为准 |

#### 3.9.2 字号与行距

| 元素 | 字号 | 行高 | 字距 |
|---|---|---|---|
| 编辑器默认 | 13pt（`17.3px@96dpi`） | 22px（`round(px×1.30)`） | 0 |
| 编辑器可选范围 | 10–24pt | 同比 | 0 |
| UI 正文（树/表/列表） | 12pt | 22px | 0 |
| 菜单/下拉项 | 12pt | 24px | 0 |
| 工具窗标题 | 12pt（半粗 600） | 28px | 0 |
| tab 标题 | 12pt | 32px | 0 |
| 状态栏 | 11pt | 24px | 0 |
| 面包屑 | 12pt | 26px | 0 |
| 行号 | 11pt（`tnum` 等宽数字） | 22px | 0 |
| 提示/tooltip | 12pt | 18px | 0 |
| 代码内联提示（inlay hint） | 11pt | 22px | 0 |

- 中文行高 = 西文行高的 1.0 倍（不额外加高）；CJK 全角字符宽度 = 2 × 西文 advance（等宽对齐的前提）。
- 行号、列号、计数用 **tabular figures**（`tnum`），避免跳动。
- 字重只用 400 / 600 两档（无 300/700），减少字体文件需求。

#### 3.9.3 连字与特性

| 特性 | 默认 | 说明 |
|---|---|---|
| 编程连字（`->`→箭头、`=>`→双箭头） | **关** | Man **不用 `->`**（03 章 ⛔），开连字会制造不存在的语法；用户可开 |
| `liga` / `calt` | 关 | 与上一行同开关 |
| `tnum`（等宽数字） | 开（行号/gutter/状态栏） | — |
| `ss01`+ 风格集 | 关 | 不依赖特定字体的风格集 |
| 抗锯齿 | Windows：灰度 AA（不做次像素，CJK 会彩边）；Linux：FreeType `hintstyle=slight` | 由 host backend 设 |

### 3.10 间距、圆角、阴影、动画

#### 3.10.1 间距（4px 基准，只允许 2/4/8/12/16/24）

| 场景 | 值 |
|---|---|
| 图标与文字之间 | 4px |
| 按钮内水平内边距 | 8px（紧凑）/ 12px（对话框） |
| 列表项左内边距 | 8px（树每层再 +16px） |
| 工具窗内容边距 | 8px |
| 对话框内容边距 | 16px；标题到内容 12px；内容到按钮 16px |
| 分组之间 | 12px；分组内 4px |
| 状态栏项 | 左右 8px |
| toast 之间 | 8px；距窗口边 16px |
| 弹层与触发控件 | 2px（下拉）/ 4px（上下文菜单） |

#### 3.10.2 圆角与阴影

| 元素 | 圆角 | 阴影 |
|---|---|---|
| 面板/编辑器/工具窗 | 0 | 无 |
| 输入框/按钮/tab/菜单项 | 4px | 无 |
| 下拉菜单/上下文菜单/补全弹层 | 6px | 暗 `0 4px 12px #00000066`；亮 `0 4px 12px #00000026` |
| 对话框 | 6px | 暗 `0 8px 24px #00000080`；亮 `0 8px 24px #00000033` |
| toast | 6px | 同菜单 |
| 徽标/计数 | 999px（胶囊） | 无 |
| 焦点环 | 跟随控件圆角 + 1px 偏移 | 无（`ui.border.focus` 2px 描边） |

**规则**：阴影只用于**浮在内容之上**的层（菜单/对话框/toast）；工具窗、面板、分割线**没有阴影**（靠 1px 分隔线与背景明度差）。

#### 3.10.3 动画时长与曲线

| 交互 | 时长 | 曲线 | 备注 |
|---|---:|---|---|
| 悬停变色 | 80ms | `cubic-bezier(0.2,0,0,1)` | 只变颜色，不变尺寸 |
| 工具窗滑出/收起 | 120ms | 同上 | 减少动画时 0ms |
| toast 进入 / 退出 | 150ms / 120ms | 同上 | 退出可被新 toast 打断 |
| 菜单/弹层出现 | 0ms | — | AS 也是瞬时 |
| 对话框出现 | 0ms | — | 不做缩放淡入 |
| tab 切换 | 0ms | — | — |
| 滚动 | 0ms（跟手） | — | 惯性由触控板/后端给 |
| 光标闪烁 | 530ms 周期 | 方波 | 跟随系统设置 |
| 进度条不确定态 | 1200ms/循环 | linear | 唯一允许的循环动画 |

**减少动画模式**（系统开关或设置项）：上表所有非 0 时长 → 0；进度条改为静态条纹。

#### 3.10.4 透明度指标

| 指标 | 值 | 用途 |
|---|---|---|
| `ui.opacity.internal` | 0.70 | `#[internal]` 前景 alpha（§3.5.1） |
| `ui.opacity.minimap` | 0.85 | minimap 默认整体透明度 |
| `ui.opacity.disabled` | 0.55 | 禁用图标整体透明度（禁用色之外的第二重表达） |

### 3.11 主题切换、高 DPI、系统暗色跟随

| 项 | 规则 |
|---|---|
| 默认模式 | **跟随系统**：Windows（应用主题 Light/Dark）、Linux（`org.freedesktop.appearance color-scheme`；无则按 GTK 主题名猜，猜不到用亮色） |
| 手动模式 | 三选一：跟随系统 / 亮 / 暗；另可选**具体主题文件**（§3.13） |
| 切换 | 运行中即时生效（≤50ms，06 §3.7.5）；不重启、不丢状态；切换时**禁止**白闪（先离屏画一帧再交换） |
| 系统主题变化 | 收到系统事件 → 若当前是"跟随系统"则切换；否则忽略 |
| 高对比度 | 系统 HC 开关 → 叠加 `hc` 派生主题：背景纯黑/纯白、前景纯白/纯黑、边框 2px、语法色保留色相但强制 ≥4.5:1；`internal` 改用虚线而非 alpha |
| 高 DPI | 见 06 §3.7.4；本章负责"值怎么取"：尺寸/字号乘 scale 后 round；1px 线 = 1 设备像素 |
| 字体缩放 | 编辑器有独立"字号 +/−"（`Ctrl+滚轮`），与 DPI 缩放**相乘**；最大 24pt×300% 仍不得截断 |
| 主题与 DPI 组合 | 4 套主题 × 8 档 DPI 的 **display-list/场景哈希**（§6 ET-07-01）；人工基线只抽查少量组合 |

### 3.12 AS 功能区域对照

> 目标：**功能面对得上，交互习惯对得上，命名不必一样**。下表是评审"像不像 AS"的依据。

| AS 区域/功能 | Man 编辑器区域 | 差异（必须知道） |
|---|---|---|
| Project 工具窗（Alt+1） | 左区 `Project`（Alt+1） | 无 Gradle/module/Android 视图；树根是 workspace（`mans.toml`）+ `.mans` 库 |
| Structure（Alt+7） | 左区 `Structure`（Alt+7） | 数据来自 LSP `documentSymbol`（⬜ 语言侧未实现）→ 当前只有词法级大纲 |
| Problems / Build 输出（Alt+6） | 底区 `Problems`（Alt+6） | 诊断来自 LSP；构建输出解析也进同一列表（13 章），按来源分组 |
| Inspections（AS 在底部 + 右侧灯泡） | 右区 `Inspections`（Alt+3） | **位置不同**：编译诊断在底部 Problems、语义检查/建议在右侧 Inspections |
| Build（AS 的 Alt+0 是 Commit） | 底区 `Build`（Alt+0） | **编号不同**（AS 无独立 Build 工具窗）；见 06 §4.2 |
| Run（Alt+4） | 底区 `Run`（Alt+4） | 无 Android 设备选择；Run 配置由 `mans.toml` + 环境决定 |
| Debug（Alt+5） | 底区 `Debug`（Alt+5） | 无 adb/Logcat；走 `lanc dap`（⬜ 语言侧未实现） |
| Terminal（Alt+F12） | 底区 `Terminal`（Alt+F12） | 无 Gradle 任务补全；shell 探测见 06 §3.8.5 |
| Notifications / Event Log | 右区 `Notifications` + toast | AS 用右下气泡 + Event Log；Man 用右侧面板（可关）+ toast（不夺焦点） |
| Keymap（设置里） | 设置 › Keymap | AS 有 keymap 插件/预设；Man 只支持 JSON 导入导出 + 平台覆盖，无插件市场 |
| Settings/Preferences（Ctrl+Alt+S） | 设置对话框（同快捷键） | AS 是独立设置窗口；Man 用大对话框（≤1200×800），树形分类同构 |
| VCS 工具窗（Alt+9） | 底区 `VCS`（Alt+9） | **⬜ 首版不做**；仅预留位置，避免以后布局挪动 |
| Favorites（Alt+2） | 无 | 用"最近文件"（`Ctrl+E`）与书签替代 |
| Services / Database / Profiler | 无 | 不在产品范围（01 章非目标） |
| Gradle Sync / AVD / Layout Editor / Compose Preview | 无 | 编辑器只调 `lanc`；不生成 Android 工程 |

**"像 AS"的 5 个可判定特征**（评审用）：

1. 左树/中编辑/底工具窗/右检查的四区结构 + 顶部菜单栏（无活动栏/无侧边图标条）。
2. 工具窗用 `Alt+数字` 打开，且**标题栏 28px + 右上角两个图标按钮**。
3. 紧凑行高（22px）+ 12–13pt 字号；无大留白。
4. 单色工具图标 + 极少数语义色；无装饰性彩色/渐变。
5. 分割条 4px、状态栏 24px、tab 32px；无圆角大卡片。

### 3.13 主题使用说明与跨产品约定（**token API/loader 归 man-ui**）

> **归属（2026-12-14）**：`.mantheme` **文件格式、加载、校验、继承、热切换的实现归 man-ui**（U2 `theme` 模块，未开工）；**编辑器不另建 loader/theme 引擎**。本节内容 = **跨产品约定草案 + 编辑器使用口径（目标/待 man-ui 校准）**，供 man-ui 校准时采用。
> 主题是**数据**，不是代码：加载主题**不执行**任何脚本（19 章：插件沙箱）。

#### 3.13.1 文件格式草案（`.mantheme`，严格 JSON 子集；**目标/待 man-ui 校准**）

```json
{
  "schema": 1,
  "id": "acme.darcula-blue",
  "name": "Acme Darcula Blue",
  "author": "acme",
  "base": "dark",
  "tokens": {
    "ui.window.bg": "#1E1F22",
    "ui.text.fg": "#DFE1E5",
    "syntax.unused.fg": "#858A92"
  },
  "metrics": { "ui.opacity.internal": 0.7 },
  "icons": { "set": "acme-icons-1" }
}
```

| 字段 | 必填 | 约束 |
|---|---|---|
| `schema` | ✅ | 当前只接受 `1`；不识别 → 拒绝加载并提示 |
| `id` | ✅ | `^[a-z0-9][a-z0-9._-]{2,63}$`，全局唯一 |
| `name` | ✅ | ≤64 字符，显示在主题列表 |
| `base` | ✅ | `dark` / `light`；缺失 token 从 base 继承 |
| `tokens` | ✅（≥8 个） | key 必须是**已声明 token**；值必须是 `#RRGGBB` / `#AARRGGBB` |
| `metrics` | ❌ | 只允许数字型指标（当前只有 `ui.opacity.*`，范围 0.3–1.0） |
| `icons.set` | ❌ | 引用已安装图标集 id；不允许内联路径/URL |
| 其他字段 | ❌ | 未知字段**忽略**（前向兼容），但顶层未知键记 warn |

#### 3.13.2 token 命名稳定性（跨章契约，man-ui 执行）

| 变更类型 | 兼容性 | 处理 |
|---|---|---|
| **新增** token | 兼容 | 旧主题缺它 → 从 base 继承；发布说明标注 |
| **改值**（默认主题） | 兼容 | 记入变更日志；display-list/场景哈希基线同步更新（不再以截图基线为主） |
| **改名** | **破坏性** | 需 major 版本 + 别名表（旧名保留 1 个 minor，加载时映射并 warn） |
| **删除** | **破坏性** | 同改名；删除前至少 1 个 minor 的 deprecation |
| **改语义**（同名不同含义） | **禁止** | 宁可新增 token |

**必须保留的别名（跨章对齐用）**：`syntax.parameter → syntax.variable.parameter`、`syntax.property → syntax.field`、`syntax.enumMember → syntax.enum.variant`、`syntax.number → syntax.literal.number`、`syntax.string → syntax.literal.string`、`syntax.macro → syntax.keyword`、`syntax.format.placeholder → syntax.literal.string.interp`。

#### 3.13.3 加载、校验与冲突（**实现归 man-ui；编辑器只使用**）

| 步骤 | 规则 |
|---|---|
| 位置 | 由 man-ui 决定（内置 + 用户主题目录）；**不联网** |
| 体积 | ≤1MB；token 数 ≤2000 |
| 校验 | ① JSON 子集可解析 ② `schema`/`id` 合法 ③ 未知 token 前缀（非 `ui./syntax./icon.`）→ **拒绝** ④ 未知叶子 token → warn 忽略 ⑤ 对比度自检：`ui.text.fg`/`syntax.*` 关键 6 项 <4.5:1 → warn（允许艺术主题），`syntax.unused.fg` >5.5:1 → **拒绝**（灰得不够=功能失效） |
| 生效 | 原子替换（离屏先画一帧）；失败 → 保留旧主题 + toast（**由 man-ui 实现**） |
| 卸载 | 删除文件即可；正在使用时回退到 base 主题 |
| 与插件的关系 | 插件**可以**打包主题文件，但主题仍走本节校验；插件不得在运行时改 token（无 API） |
| 编辑器侧 | 只消费 man-ui 的 `Theme`/`theme_changed` API；`ui/panels/*`、`ui/editor/*` 不出现 hex 字面量；**不实现 loader/校验** |

## 4. 表格汇总与接口

### 4.1 token 分类与数量（本章口径；**目标/待 man-ui 校准**）

> **≈91 token 是本章定义的"目标下限/建议集合"，不是 man-ui 当前值**；最终数量与默认值以 man-ui token API 为准。

| 类别 | 前缀 | 数量（本章定义，目标） | 谁消费 |
|---|---|---:|---|
| 表面 | `ui.*.bg` | 26 | 面板/控件绘制 |
| 文本/边框 | `ui.text.*` / `ui.border.*` / `ui.divider.*` / `ui.accent.*` / `ui.scrollbar.*` | 13 | 面板/控件 |
| 状态 | `ui.state.*` / `ui.gutter.*` | 12 | Problems/gutter/toast |
| 语法/语义 | `syntax.*` | 31 | **只有高亮层**（09 章） |
| 未使用叠加 | `ui.editor.unused.*` | 4 | 高亮层装饰 |
| 图标 | `icon.*` | 5 + 图标形状 | 图标渲染 |
| 合计 | — | **≈91（目标/待 man-ui 校准）** | 全量速查表放 23 章附录 |

> 数量是"本章定义的下限"，允许新增；但**新增必须走 §3.13.2 的兼容规则**，并由 man-ui token API 落地。

### 4.2 外观接口（**man-ui 必须提供；编辑器只消费**）

| 接口 | 形态（需求，⬜；**归 man-ui U2 theme**） | 说明 |
|---|---|---|
| `Theme` 对象 | `token: string -> Color`、`metric: string -> f32` | 控件只问 token，不写死值；**默认值由 man-ui 拥有** |
| `theme_changed(theme_id)` | 事件 | 控件收到后自绘，不重启 |
| `IconSet` | `get(icon_id, size, state) -> Image` | 内置默认集 + 主题覆盖集；**图标资产由 man-ui 提供**，编辑器只消费 |
| `Style` 解析 | `syntax.<class>` → `{fg, bg?, italic?, bold?, underline?, strikethrough?, alpha}` | 09 章输出的"样式描述"由它物化 |
| 指标查询 | `ui.metric.line_height` / `.tab_height` / `.gutter_width(digits)` / `.statusbar_height` | 06 章布局用它，不硬编码 |
| 字体解析 | `resolve_mono(family_hint) -> FontHandle` + `fallback_chain` | §3.9.1；host 依赖 GL-08 |

**硬规则**：`ui/panels/*` 与 `ui/editor/*` **不得出现十六进制颜色字面量**（CI 用正则查 `#[0-9A-Fa-f]{6}` 在 `src/ui/**` 的出现次数 = 0，theme 包除外）；编辑器**不定义 token 常量表/loader**，只使用 man-ui 提供的 API。

## 5. 实现落点（AS 映射/使用说明；token/loader 归 man-ui）

> **归属（2026-12-14）**：token API、`.mantheme` loader/校验、主题/图标资产、对比度 CI 归 **man-ui（U1/U2）**；编辑器侧**只保留 AS 映射与使用**。下表"归属"列写清，避免在编辑器里另造一套 token 体系。

| 模块（目标路径） | 归属 | 职责 | 状态 |
|---|---|---|---|
| `src/ui/theme/style_map.man` | **编辑器** | 09 章样式类别 → man-ui `Style` 的 **AS 映射表**；不定义 token 值 | ⬜ |
| `src/ui/theme/usage.man`（或文档） | **编辑器** | token 使用说明/硬编码检查（面板只问 token） | ⬜ |
| token API / `Theme` 对象 | man-ui（U2） | token 名、默认值、`theme_changed` | ⬜ |
| `.mantheme` loader/校验/继承 | man-ui（U2） | §3.13 草案由 man-ui 落地；**编辑器不实现** | ⬜ |
| WCAG 对比度计算 + CI 门 | man-ui（U2） | §3.7 检查的 token 对表 | ⬜ |
| 高对比度派生（系统 HC → 主题） | man-ui（U2） | §3.11 | ⬜ |
| 图标集/注册表（`iconset.man`/`registry.man`） | man-ui（U2） | §3.8；图标资产随 man-ui 发布包 | ⬜ |
| 内置主题 `assets/themes/*.mantheme` | man-ui（U2） | 本章 §3.4/§3.5 建议值供校准 | ⬜ |
| 图标资产 `iconset-1/` | man-ui（U2） | 自绘 SVG + @1x..@3x | ⬜ |

**依赖与顺序**：

```text
man-ui：token API → theme → loader/校验 → man-dark/light.mantheme → iconset
编辑器：man-ui Theme API ──► style_map.man（AS 映射，等 09 章 class 表）──► ui/panels、ui/editor
CI：man-ui 对比度门 + 编辑器 hex 字面量扫描（src/ui/** = 0）
```

**与 09 章的接口（必须先对齐再写代码）**：09 章输出"样式类别"字符串（如 `keyword.control`、`unused`、`string.interp`），本章 `style_map.man` 把它映射到 `syntax.*` token。**任何一侧改名 = 破坏性变更**。

## 6. 验收与测试（ET-07-xx）

| 编号 | 测试 | 方法 | 判据 |
|---|---|---|---|
| ET-07-01 | 主题/场景 display-list 哈希（主）+ 少量人工基线 | 4 套（暗/亮/HC/用户主题）× 8 档 DPI × 3 个界面（编辑器/Problems/菜单），导出 display-list JSON/场景哈希 | **场景哈希一致**（主判据）；人工基线只抽查少量界面（不逐像素、不把大图入库）；token 采样点映射偏差 0 |
| ET-07-02 | 对比度 CI 门 | `check_contrast` 遍历 §3.4/§3.5 全部 token 对 | 正文/标识符 ≥4.5；非文本 ≥3；无违规（已知豁免项在允许清单里） |
| ET-07-03 | 未使用灰→白视觉 | 打开含未使用变量的文件 → 读取它 → 等诊断 | 灰出现 ≤1 帧；读取后**下一帧**恢复；选中态用 `unused.selection.fg`（≥4.5） |
| ET-07-04 | 未使用灰边界 | 未使用 + 选中 + 搜索命中 + 当前行 + 断点 + diff 六种叠加 | 取对应 token；diff 中不灰（有点 + tooltip） |
| ET-07-05 | 主题热切换 | 运行中切 4 套主题各一次 | ≤50ms；无白闪；选区/滚动/焦点不变 |
| ET-07-06 | 主题文件校验 | 坏 schema / 未知前缀 / 缺 `id` / 超 1MB / unused 灰过亮 | 分别拒绝或 warn，符合 §3.13.3；不崩 |
| ET-07-07 | token 改名兼容 | 加载用旧名（别名表内）的主题 | 映射成功 + warn；新名优先 |
| ET-07-08 | 图标网格 | 16/20/24/32 四档全部图标 | 内容不出安全区；1px 线在 125%/150% 下仍为 1 设备像素 |
| ET-07-09 | 不依赖平台图标 | 断网 + 空 GTK 图标主题 + Windows 无 shell 图标 | 界面图标完整（无空白/无系统图标混入） |
| ET-07-10 | 字体回退 | 删除 Cascadia/JetBrains Mono；只留 DejaVu；中英混排 | 正确回退且实际生效字体可见；列宽不变 |
| ET-07-11 | CJK 对齐 | 中英混排代码 + 中文注释 | 中文占 2 列；光标/选区不错位 |
| ET-07-12 | 连字开关 | 开关编程连字 | 默认关（`=>` 不变箭头）；打开后显示连字；Tab 宽度不变 |
| ET-07-13 | 紧凑度核对 | 逐项量取 §3.2 尺寸 | 允许 ±0 逻辑像素（本章值是契约） |
| ET-07-14 | 系统暗色跟随 | 切系统主题（Win 设置 / GNOME color-scheme） | "跟随"模式 ≤1s 内切换；手动模式不跟随 |
| ET-07-15 | 高对比度 | 开系统 HC | 前景/背景 ≥7:1；边框 2px；语法色灰度下层次不减 |
| ET-07-16 | 无硬编码色 | 全仓扫 `src/ui/**` 的 hex 字面量 | 0 处（theme 包与 `assets/` 除外） |

## 7. 状态

| 能力 | 状态 | 依据 |
|---|---|---|
| 区域尺寸/间距/字体/动画契约 | ⬜ 目标 | 无源码，本章为规范（建议默认值） |
| token 体系与两套取值 | ⬜ **目标/待 man-ui 校准** | token API/默认值归 man-ui；本章只给 AS 映射与建议值 |
| 未使用灰规则 | ⬜ 目标 | 数据源见 09 §3.6；语言侧只有诊断（无 tag / 无 semantic tokens；以 status 为准） |
| 图标体系 | ⬜ 目标 | 图标未绘制；**不用 AS 素材**；资产归 man-ui |
| 主题文件格式/校验/热切换 | ⬜ 目标（**实现归 man-ui**） | 本章只写跨产品约定草案；编辑器不建 loader |
| HC/系统暗色跟随/DPI | ⬜ 目标 | 实现归 man-ui（host backend 依赖 GL-08） |
| AS 功能对照 | ✅ **本文档已给出对照结论**（§3.12） | 评审可据此判断"像不像 AS" |
| 不复制 AS 素材 | ✅ **设计约束已生效** | §3.1 V-6、§3.8.5 IC-4 |

## 8. 开放问题（EOQ-07-xx）

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| EOQ-07-01 | 未使用灰默认值是否再亮/再暗一档？`#858A92`（4.8:1）在 4K 125% 下偏亮 | 可读性 vs 可辨识度 | 先按 4.8 交付；`#7F848E`（4.4）保留为显式低对比选项 |
| EOQ-07-02 | 注释灰（偏绿 `#828C7C`）偏离 AS 纯灰，是否坚持？ | "像 AS"的观感 | 建议坚持（与 unused 灰去混淆）；若否决，注释回纯灰 + unused 改"灰+斜体" |
| EOQ-07-03 | `Cap<T>` 金色是否与 warning 黄冲突？ | 语义混淆 | 通道不同（语法 vs gutter/波浪线）；若冲突，Cap 改 `#7FD1C8`，Format 改紫 |
| EOQ-07-04 | 参数色只微调明度够不够区分？ | 代码扫读 | 先这样；等 **GAP-21（semanticTokens）** 落地后再细分 |
| EOQ-07-05 | 主题是否允许打包字体文件 | 体积/授权/一致性 | 建议不允许（字体是系统级设置），只允许引用本机字体名 |
| EOQ-07-06 | 图标集替换粒度（全量 vs 单图标） | 主题作者工作量 | 建议全量替换（图标 id 集合固定） |
| EOQ-07-07 | HC 模式下是否干脆关掉语法高亮 | 可读性 vs 信息量 | 建议保留色相并强制 ≥4.5；提供"关语法色"设置 |
| EOQ-07-08 | **token 单一源落地方式**：man-ui `theme` 模块（U2）拥有 token API/默认值/loader，本章 91 token 与 hex 只是建议 | 两处定义会漂移 | 本章只保留 AS 映射/使用说明；**不在编辑器另建 loader**；待 man-ui U2 启动时按其 API 校准并回写 23 章速查表 |

## 9. 交叉引用

- **本章上游**：README HC-05/HC-06；02 章（AS 风格与交互，区域命名一致）；06 章 §3.2/§3.7（布局约束、帧预算、DPI）；**`Man应用ui库-开发规划清单.md` v1.1（token API/默认值所有者，2026-12-14）**。
- **本章下游**：09 章（`syntax.*` 的唯一消费者；未使用灰数据源）、10 章（Problems/Inspections 行色）、12 章（调试高亮/执行行）、13 章（终端 ANSI 色映射）、18 章（display-list/场景哈希、对比度测试）、23 章（token 与快捷键全量速查）。
- **与语言侧**（校准日 2026-12-14，以 status 为准）：语言文档 03 章（关键字/属性/内建名 → 着色分类依据）、08 章 §5.6（`W-UNUSED-VARIABLE` 的触发与 span）、14 章 §3.5（LSP：**无 semanticTokens / 无 DiagnosticTag**、全量同步、临时 uri；hover/inlay hint ✅ → **GAP-21**）。
- **契约登记**：21 章（DiagnosticTag.Unnecessary、semantic token modifier `unused` → **GAP-21**；E5 阻塞条件）、22 章（EOQ-07-01..08）、19 章（插件沙箱/主题不执行脚本）。
