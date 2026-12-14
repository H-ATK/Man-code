# 23 附录：快捷键、命令、主题 token、协议表

> 本章是**速查附录**：命令 ID、快捷键、主题 token、LSP/DAP 方法、CLI 参数、平台差异、AS 功能对照、目标目录树。
> **单一源约定**：命令 ID 与主题 token **名**以本章为索引；色值/命名与默认值以 07 章为准（token API/默认值归 man-ui，本章只做 AS 映射与索引）。LSP/CLI 的语义与现状以语言文档 14 章 + `status/manifest.json` 为准（**校准日 2026-12-14**），本章只做"编辑器用到子集"的速查；**不手写 HEAD/测试数**。
> **契约快照（ED-44）**：本章数字（**84 诊断码 / 77 `TokenKind` / 27 关键字 / 14 CLI 子命令 / 91 主题 token / 113 命令**）是**校准日 2026-12-14 的快照**，正式值由 `scripts/gen-editor-contracts.ps1` 从 status + `lanc env --json`/CLI/LSP/DAP 实测生成并 CI diff（计划）；**手写快照禁止**。
> 状态标记：✅ 已实现（仅指语言侧能力，编辑器当前无源码）/ 🟡 部分 / ⬜ 目标（编辑器未实现）/ ⛔ 不做。
> **编辑器本身全部 ⬜**：`Man编辑器开发` 目前只有 `AGENTS.md`/README/scripts/环境准备，无 `src/`（01 章 §9、22 章 §10）。

---

## 1. 本章约定

### 1.1 命令 ID 命名规则

```text
<域>.<动作>[.<对象>]      全小写、点分、无空格、无版本号
域：editor / file / edit / find / navigate / view / build / run / debug / tool / help
```

- ID **一经发布不得改名**（改名 = 破坏用户 keymap/脚本）；废弃用 `⛔` 标注并保留一个 minor。
- ID 与标题分离：标题可 i18n，ID 不变。
- 每条命令必须可 `when` 条件化（上下文），否则会在错误场景可执行（02 章命令体系）。
- **与 02/06 章对齐（第 2 轮已收口，ED-34）**：命令 ID 统一为 `<域>.<动作>`（如 `tool.format`）；06 章示例已改为 `tool.format`。本章表是命令 ID 权威表。

### 1.2 上下文（`when`）变量

| 变量 | 含义 |
|---|---|
| `editorFocus` | 焦点在编辑器 |
| `editorTextFocus` | 编辑器可编辑且获得焦点 |
| `hasSelection` | 有选区 |
| `readOnly` | 只读（如反编译视图/差异只读侧） |
| `projectOpen` | 打开了项目（有 `mans.toml`） |
| `singleFile` | 单文件模式（无项目） |
| `lancAvailable` | `lanc` 探测成功 |
| `lspReady` | LSP 初始化完成 |
| `dapSession` | 调试会话进行中 |
| `buildRunning` | 构建任务进行中 |
| `problemsVisible` | Problems 面板可见 |

### 1.3 状态列含义（本附录专用）

| 标记 | 含义 |
|---|---|
| ⬜ | 编辑器未实现（全部如此，除非另注） |
| 🟡 | 编辑器未实现，但**依赖的语言侧能力**已具备 |
| ⛔ | 明确不做（写理由） |
| ✅ | 仅用于"语言侧能力"列：已实现 |

---

## 2. 命令 ID 总表（113 条**目标**；E0–E2 只实现 20–40 条核心）

> **命令 ID 冻结（ED-35）**：E0 第一周必须把 **113 个 ID 全部注册**（背后可以是空函数/`not implemented` 提示），命令面板可只显示已实现子集；实现推进只填函数体，**不改 ID**。改 ID 必须带迁移表（旧 ID → 新 ID）并更新用户 keymap/脚本；已发布后不得改名。
> **实现范围（ED-45/25 章 §5）**：113 条是**目标清单**，**不是 E0–E2 的交付范围**；E0–E2 只实现 20–40 条核心命令（打开/保存/诊断/高亮/项目树/搜索/构建/运行/格式化），其余 ID 注册但置灰/提示未实现。
> **E0 首日实测清单**：`Ctrl+W`（扩展选区）与 `Ctrl+F4`（关闭标签）在 **Windows / Linux X11 / Wayland / 输入法（fcitx/ibus）/ 窗口管理器**下的拦截情况必须实测并记录；`Ctrl+W` 被 WM/IME 吃掉时，把"扩展选区"降级为可配置的第二键位（15/18 章验证项）。

> 默认键格式：`Win / Linux`。`Ctrl` 在 Linux 也用 `Ctrl`（不用 `Meta` 替代，除非显式标注 `Meta`）。
> "可配置"= 允许用户改键；`⛔` = 固定不可改（极少）。

### 2.1 编辑器窗口（editor.*，8 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `editor.focus` | 聚焦编辑器 | `Esc` / `Esc` | 任意 | ✅ | ⬜ |
| `editor.splitRight` | 向右分屏 | `Ctrl+\` / `Ctrl+\` | `editorFocus` | ✅ | ⬜ |
| `editor.splitDown` | 向下分屏 | `Ctrl+Shift+\` / `Ctrl+Shift+\` | `editorFocus` | ✅ | ⬜ |
| `editor.closeTab` | 关闭标签 | `Ctrl+F4` / `Ctrl+F4` | 任意 | ✅ | ⬜ |
| `editor.closeAllTabs` | 关闭全部标签 | `Ctrl+Shift+F4` / `Ctrl+Shift+F4` | 任意 | ✅ | ⬜ |
| `editor.reopenClosedTab` | 重新打开关闭的标签 | `Ctrl+Shift+T` / `Ctrl+Shift+T` | 任意 | ✅ | ⬜ |
| `editor.nextTab` | 下一个标签 | `Ctrl+Tab` / `Ctrl+Tab` | 任意 | ✅ | ⬜ |
| `editor.prevTab` | 上一个标签 | `Ctrl+Shift+Tab` / `Ctrl+Shift+Tab` | 任意 | ✅ | ⬜ |

### 2.2 文件与项目（file.*，14 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `file.new` | 新建文件 | `Alt+Insert` / `Alt+Insert` | 任意 | ✅ | ⬜ |
| `file.open` | 打开文件… | `Ctrl+O` / `Ctrl+O` | 任意 | ✅ | ⬜ |
| `file.openRecent` | 打开最近文件 | `Ctrl+E` / `Ctrl+E` | 任意 | ✅ | ⬜ |
| `file.save` | 保存 | `Ctrl+S` / `Ctrl+S` | `editorTextFocus` | ✅ | ⬜ |
| `file.saveAs` | 另存为… | `Ctrl+Shift+S` / `Ctrl+Shift+S` | `editorTextFocus` | ✅ | ⬜ |
| `file.saveAll` | 全部保存 | `Ctrl+Alt+S` / `Ctrl+Alt+S` | 任意 | ✅ | ⬜ |
| `file.close` | 关闭文件 | `Ctrl+Alt+F4` / `Ctrl+Alt+F4` | `editorFocus` | ✅ | ⬜ |
| `file.closeAll` | 关闭全部文件 | `Ctrl+Shift+W` / `Ctrl+Shift+W` | 任意 | ✅ | ⬜ |
| `file.revealInExplorer` | 在文件管理器中显示 | `Alt+F5` / `Alt+F5` | 任意 | ✅ | ⬜ |
| `file.copyPath` | 复制路径 | `Ctrl+Alt+C` / `Ctrl+Alt+C` | 任意 | ✅ | ⬜ |
| `file.copyRelativePath` | 复制相对路径 | `Ctrl+Shift+Alt+C` / `Ctrl+Shift+Alt+C` | `projectOpen` | ✅ | ⬜ |
| `file.newProject` | 新建项目… | 无 / 无 | 任意 | ✅ | ⬜（`lanc new` ✅，以 status 为准） |
| `file.openProject` | 打开项目… | `Ctrl+Shift+O` / `Ctrl+Shift+O` | 任意 | ✅ | ⬜ |
| `file.reloadFromDisk` | 从磁盘重新加载 | `Ctrl+Alt+R` / `Ctrl+Alt+R` | `editorFocus` | ✅ | ⬜ |

### 2.3 编辑（edit.*，16 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `edit.undo` | 撤销 | `Ctrl+Z` / `Ctrl+Z` | `editorTextFocus` | ✅ | ⬜ |
| `edit.redo` | 重做 | `Ctrl+Y` / `Ctrl+Shift+Z` | `editorTextFocus` | ✅ | ⬜ |
| `edit.cut` | 剪切 | `Ctrl+X` / `Ctrl+X` | `hasSelection` | ✅ | ⬜ |
| `edit.copy` | 复制 | `Ctrl+C` / `Ctrl+C` | `hasSelection` | ✅ | ⬜ |
| `edit.paste` | 粘贴 | `Ctrl+V` / `Ctrl+V` | `editorTextFocus` | ✅ | ⬜ |
| `edit.pastePlain` | 粘贴为纯文本 | `Ctrl+Shift+V` / `Ctrl+Shift+V` | `editorTextFocus` | ✅ | ⬜ |
| `edit.selectAll` | 全选 | `Ctrl+A` / `Ctrl+A` | `editorFocus` | ✅ | ⬜ |
| `edit.selectLine` | 选中当前行 | `Ctrl+L` / `Ctrl+L` | `editorFocus` | ✅ | ⬜ |
| `edit.expandSelection` | 扩大选区 | `Ctrl+W` / `Ctrl+W` | `editorFocus` | ✅ | ⬜（`Ctrl+W` 独占；关闭标签改用 `Ctrl+F4`，ED-20 修订） |
| `edit.shrinkSelection` | 缩小选区 | `Ctrl+Shift+W` / `Ctrl+Shift+W` | `editorFocus` | ✅ | ⬜ |
| `edit.toggleComment` | 切换行注释 | `Ctrl+/` / `Ctrl+/` | `editorTextFocus` | ✅ | ⬜ |
| `edit.duplicateLine` | 复制当前行 | `Ctrl+D` / `Ctrl+D` | `editorTextFocus` | ✅ | ⬜ |
| `edit.moveLineUp` | 上移行 | `Alt+Up` / `Alt+Up` | `editorTextFocus` | ✅ | ⬜ |
| `edit.moveLineDown` | 下移行 | `Alt+Down` / `Alt+Down` | `editorTextFocus` | ✅ | ⬜ |
| `edit.deleteLine` | 删除当前行 | `Ctrl+Shift+K` / `Ctrl+Shift+K` | `editorTextFocus` | ✅ | ⬜ |
| `edit.joinLines` | 合并行 | `Ctrl+J` / `Ctrl+J` | `hasSelection` | ✅ | ⬜ |

> **注意**：Man 用换行分隔语句（语言文档 04/05 章），`edit.joinLines` 会改变语义 → 默认**不绑定**到常用键（这里给的是可配置建议），执行前需确认。

### 2.4 查找与替换（find.*，10 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `find.find` | 文件内查找 | `Ctrl+F` / `Ctrl+F` | `editorFocus` | ✅ | ⬜ |
| `find.replace` | 文件内替换 | `Ctrl+H` / `Ctrl+H` | `editorFocus` | ✅ | ⬜ |
| `find.findNext` | 查找下一个 | `F3` / `F3` | `editorFocus` | ✅ | ⬜ |
| `find.findPrev` | 查找上一个 | `Shift+F3` / `Shift+F3` | `editorFocus` | ✅ | ⬜ |
| `find.findInFiles` | 全局搜索 | `Ctrl+Shift+F` / `Ctrl+Shift+F` | 任意 | ✅ | ⬜ |
| `find.replaceInFiles` | 全局替换 | `Ctrl+Shift+R` / `Ctrl+Shift+R` | 任意 | ✅ | ⬜ |
| `find.gotoLine` | 跳到行… | `Ctrl+G` / `Ctrl+G` | `editorFocus` | ✅ | ⬜ |
| `find.gotoFile` | 快速打开文件 | `Ctrl+Shift+N` / `Ctrl+Shift+N` | 任意 | ✅ | ⬜ |
| `find.gotoSymbol` | 跳到符号… | `Ctrl+Alt+Shift+N` / `Ctrl+Alt+Shift+N` | `projectOpen` | ✅ | ⬜（符号源见 10 章：LSP documentSymbol ⬜（GAP-21）时降级文本 outline） |
| `find.gotoClass` | 跳到类型/结构… | `Ctrl+N` / `Ctrl+N` | `projectOpen` | ✅ | ⬜（同上） |

### 2.5 导航（navigate.*，10 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `navigate.definition` | 跳转定义 | `Ctrl+B` / `Ctrl+B` | `editorFocus` | ✅ | ⬜（LSP `definition` ⬜，GAP-21） |
| `navigate.references` | 查找引用 | `Alt+F7` / `Alt+F7` | `editorFocus` | ✅ | ⬜（LSP `references` ⬜，GAP-21） |
| `navigate.back` | 后退 | `Ctrl+Alt+Left` / `Ctrl+Alt+Left` | 任意 | ✅ | ⬜ |
| `navigate.forward` | 前进 | `Ctrl+Alt+Right` / `Ctrl+Alt+Right` | 任意 | ✅ | ⬜ |
| `navigate.lastEdit` | 上次编辑位置 | `Ctrl+Shift+Backspace` / `Ctrl+Shift+Backspace` | 任意 | ✅ | ⬜ |
| `navigate.nextProblem` | 下一个问题 | `F2` / `F2` | 任意 | ✅ | ⬜ |
| `navigate.prevProblem` | 上一个问题 | `Shift+F2` / `Shift+F2` | 任意 | ✅ | ⬜ |
| `navigate.breadcrumb` | 聚焦面包屑 | `Alt+Shift+B` / `Alt+Shift+B` | `editorFocus` | ✅ | ⬜ |
| `navigate.structure` | 转到结构视图项 | `Alt+7` / `Alt+7` | `projectOpen` | ✅ | ⬜ |
| `navigate.callHierarchy` | 调用层级 | `Ctrl+Alt+H` / `Ctrl+Alt+H` | `editorFocus` | ✅ | ⬜（依赖索引+LSP，⬜） |

### 2.6 视图与工具窗口（view.*，14 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `view.toggleProject` | 项目工具窗口 | `Alt+1` / `Alt+1` | 任意 | ✅ | ⬜ |
| `view.toggleStructure` | 结构工具窗口 | `Alt+7` / `Alt+7` | 任意 | ✅ | ⬜ |
| `view.toggleProblems` | Problems 面板 | `Alt+6` / `Alt+6` | 任意 | ✅ | ⬜ |
| `view.toggleBuild` | Build 面板 | `Alt+4` / `Alt+4` | 任意 | ✅ | ⬜ |
| `view.toggleRun` | Run 面板 | `Alt+5` / `Alt+5` | 任意 | ✅ | ⬜ |
| `view.toggleDebug` | Debug 面板 | `Alt+8` / `Alt+8` | 任意 | ✅ | ⬜ |
| `view.toggleTerminal` | Terminal 面板 | `Alt+F12` / `Alt+F12` | 任意 | ✅ | ⬜ |
| `view.toggleNotifications` | Notifications | `Alt+0` / `Alt+0` | 任意 | ✅ | ⬜ |
| `view.toggleMinimap` | 显示/隐藏 minimap | 无 / 无 | `editorFocus` | ✅ | ⬜（minimap 延后，22 章 EOQ-22-12） |
| `view.toggleWordWrap` | 自动换行 | `Ctrl+Alt+W` / `Ctrl+Alt+W` | `editorFocus` | ✅ | ⬜ |
| `view.toggleZenMode` | 专注模式 | `Ctrl+Shift+F11` / `Ctrl+Shift+F11` | 任意 | ✅ | ⬜ |
| `view.zoomIn` | 放大字号 | `Ctrl+=` / `Ctrl+=` | 任意 | ✅ | ⬜ |
| `view.zoomOut` | 缩小字号 | `Ctrl+-` / `Ctrl+-` | 任意 | ✅ | ⬜ |
| `view.themeMenu` | 切换主题 | 无 / 无 | 任意 | ✅ | ⬜ |

### 2.7 构建（build.*，6 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `build.make` | 构建 | `Ctrl+F9` / `Ctrl+F9` | `lancAvailable` | ✅ | ⬜ |
| `build.rebuild` | 重新构建 | `Ctrl+Shift+F9` / `Ctrl+Shift+F9` | `lancAvailable` | ✅ | ⬜ |
| `build.cancel` | 取消构建 | `Ctrl+F2` / `Ctrl+F2` | `buildRunning` | ✅ | ⬜ |
| `build.clean` | 清理产物 | 无 / 无 | `projectOpen` | ✅ | ⬜ |
| `build.selectTarget` | 选择目标… | 无 / 无 | `lancAvailable` | ✅ | ⬜（`lanc target list/add/remove` ✅，以 status 为准；GAP-16 风险） |
| `build.showOutput` | 显示构建输出 | `Ctrl+Shift+F10` / `Ctrl+Shift+F10` | 任意 | ✅ | ⬜ |

### 2.8 运行（run.*，5 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `run.start` | 运行 | `Shift+F10` / `Shift+F10` | `lancAvailable` | ✅ | ⬜ |
| `run.stop` | 停止 | `Ctrl+F2` / `Ctrl+F2` | `buildRunning` | ✅ | ⬜ |
| `run.rerun` | 重新运行 | `Ctrl+F11` / `Ctrl+F11` | 任意 | ✅ | ⬜ |
| `run.editConfigurations` | 编辑运行配置… | 无 / 无 | 任意 | ✅ | ⬜ |
| `run.runInQemu` | 在 QEMU 中运行镜像 | 无 / 无 | `projectOpen` | ✅ | ⬜（依赖 `--boot-image` ✅ 与 QEMU 外部安装） |

### 2.9 调试（debug.*，14 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `debug.start` | 调试 | `Shift+F9` / `Shift+F9` | `lancAvailable` | ✅ | ⬜（依赖 `lanc dap` 🟡 v1：Windows x64 行断点/单帧；变量/多帧/pause/Linux 无） |
| `debug.stop` | 停止调试 | `Ctrl+F2` / `Ctrl+F2` | `dapSession` | ✅ | ⬜ |
| `debug.restart` | 重启调试 | `Ctrl+Shift+F5` / `Ctrl+Shift+F5` | `dapSession` | ✅ | ⬜ |
| `debug.pause` | 暂停 | `Alt+F8` / `Alt+F8` | `dapSession` | ✅ | ⬜ |
| `debug.resume` | 继续 | `F9` / `F9` | `dapSession` | ✅ | ⬜ |
| `debug.stepOver` | 单步跳过 | `F8` / `F8` | `dapSession` | ✅ | ⬜ |
| `debug.stepInto` | 单步进入 | `F7` / `F7` | `dapSession` | ✅ | ⬜ |
| `debug.stepOut` | 单步跳出 | `Shift+F8` / `Shift+F8` | `dapSession` | ✅ | ⬜ |
| `debug.toggleBreakpoint` | 切换断点 | `Ctrl+F8` / `Ctrl+F8` | `editorFocus` | ✅ | ⬜ |
| `debug.toggleBreakpointEnabled` | 启用/禁用断点 | `Ctrl+Shift+F8` / `Ctrl+Shift+F8` | `editorFocus` | ✅ | ⬜ |
| `debug.removeAllBreakpoints` | 删除全部断点 | 无 / 无 | `projectOpen` | ✅ | ⬜ |
| `debug.editBreakpoints` | 编辑断点… | `Ctrl+Shift+F8`（冲突见 §5.3）/ `Ctrl+Shift+F8` | `projectOpen` | ✅ | ⬜ |
| `debug.showMemory` | 内存视图 | 无 / 无 | `dapSession` | ✅ | ⬜ |
| `debug.showDisassembly` | 反汇编视图 | 无 / 无 | `dapSession` | ✅ | ⬜ |

### 2.10 工具（tool.*，9 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `tool.format` | 格式化文件 | `Ctrl+Alt+L` / `Ctrl+Alt+L` | `editorTextFocus` | ✅ | ⬜（`lanc fmt` ✅，14 章 §3.6） |
| `tool.formatOnSaveToggle` | 保存时格式化开关 | 无 / 无 | 任意 | ✅ | ⬜ |
| `tool.rename` | 重命名符号 | `Shift+F6` / `Shift+F6` | `editorFocus` | ✅ | ⬜（依赖 LSP `rename` ⬜，GAP-21） |
| `tool.quickFix` | 快速修复 | `Alt+Enter` / `Alt+Enter` | `editorFocus` | ✅ | ⬜（依赖 LSP `codeAction` ⬜，GAP-21） |
| `tool.auditUnsafe` | 审计 unsafe | 无 / 无 | `projectOpen` | ✅ | ⬜（`lanc audit unsafe` ✅） |
| `tool.settings` | 设置 | `Ctrl+Alt+S`（冲突见 §5.3）/ `Ctrl+Alt+S` | 任意 | ✅ | ⬜ |
| `tool.plugins` | 插件 | 无 / 无 | 任意 | ✅ | ⬜ |
| `tool.lancDoctor` | 工具链自检 | 无 / 无 | 任意 | ✅ | ⬜（`lanc doctor` ✅，以 status 为准；D1–D16，GAP-16 风险） |
| `tool.openInTerminal` | 在此处打开终端 | `Alt+F12`（同 `view.toggleTerminal`）/ `Alt+F12` | 任意 | ✅ | ⬜ |

### 2.11 帮助（help.*，7 条）

| ID | 标题 | 默认键（Win / Linux） | 上下文 | 可配置 | 状态 |
|---|---|---|---|---|---|
| `help.commandPalette` | 命令面板 | `Ctrl+Shift+A` / `Ctrl+Shift+A` | 任意 | ✅ | ⬜ |
| `help.keymap` | 快捷键参考 | `Ctrl+Alt+K` / `Ctrl+Alt+K` | 任意 | ✅ | ⬜ |
| `help.keymapEdit` | 编辑快捷键… | 无 / 无 | 任意 | ✅ | ⬜ |
| `help.docs` | Man 文档 | `F1` / `F1` | 任意 | ✅ | ⬜（随包本地文档，22 章 ED-18） |
| `help.diagnosticDoc` | 当前诊断的文档 | `Ctrl+F1` / `Ctrl+F1` | `editorFocus` | ✅ | ⬜（诊断码→18 章锚点） |
| `help.about` | 关于 | 无 / 无 | 任意 | ✅ | ⬜ |
| `help.checkUpdates` | 检查更新 | 无 / 无 | 任意 | ✅ | ⬜（默认不自动下载，22 章 EOQ-22-26） |

**命令总数**：8 + 14 + 16 + 10 + 10 + 14 + 6 + 5 + 14 + 9 + 7 = **113 条**（≥60 要求，且覆盖 AS 常用面）。

---

## 3. 主题 token 全表

> **命名与色值的唯一权威是 07 章**（07 章 §3.5/§3.6/§3.13 明确"本章是 token 命名的权威"，并规定 `ui.editor.unused.fg` 不是合法别名）；**token API/默认值归 man-ui**，本章只做 AS 映射与索引。
> **数量目标**：约 **91** 个主题 token（校准日 2026-12-14 快照，07 章合计 ≈91）——标**目标/待 man-ui 校准**，E0–E2 不要求全量实现（25 章 §5）；旧"全量冻结"说法作废。
> 本章 §3 是**索引/对照表**，不是第二套定义：
> 1. 代码与主题文件**只允许**使用 07 章名（`syntax.*` / `ui.*`）。
> 2. 下表"本章草名"列只用于**检索历史文档**，不得出现在代码/主题/测试里。
> 3. 两处数值不一致 → 以 07 章为准（ED-21）；发现差异登记 EOQ-23-03。

**草名 → 07 章名 对照（关键项）**：

| 本章草名（废弃） | 07 章正式名 | 备注 |
|---|---|---|
| `token.keyword` | `syntax.keyword.fg` / `syntax.keyword.control.fg` | 07 章区分声明/控制两类 |
| `token.type` | `syntax.type.fg`（+ `.builtin`/`.capability`/`.format`） | `Cap<T>`/`Format` 单列 |
| `token.function` | `syntax.function.fg`（库函数 `.lib`） | — |
| `token.property` | `syntax.field.fg` | 字段访问 |
| `token.attribute` | `syntax.attribute.fg`（+ `.argument`） | 属性名/参数分色 |
| `token.asm` | `syntax.keyword.fg` + `syntax.asm.placeholder.fg` | `asm` 是关键字；占位符单列 |
| `token.format` | `syntax.literal.string.interp.fg` + `syntax.type.format.fg` | 插值片段 / `Format` 类型 |
| `unused.fg` | `syntax.unused.fg` | **HC-06 唯一入口** |
| `deprecated.fg` | `syntax.deprecated.fg` | 继承原色 + 删除线 |
| `diag.error` / `diag.warning` | `ui.state.error.fg` / `ui.state.warning.fg`；波浪线 `ui.state.squiggle.*` | — |
| `diag.error.bg` / `diag.warning.bg` | `ui.state.error.bg` / `ui.state.warning.bg` | 只用于选中/当前行/悬停（07 章 S-3） |
| `diag.info` / `diag.success` | `ui.state.info.fg` / `ui.state.success.fg` | — |
| `bg.editor` / `bg.panel` / `bg.popup` | `ui.editor.bg` / `ui.panel.bg` / `ui.popup.bg` | 07 章 §3.2 |
| `fg.default` / `fg.muted` | `syntax.text.fg` / `ui.text.muted` | — |
| `selection.bg` / `caret` | `ui.editor.selection.bg` / `ui.editor.caret` | — |
| `current.line` | `ui.editor.current-line.bg` | — |
| `bracket.match.*` | `ui.editor.bracket-match.*` | — |
| `debug.breakpoint*` | `ui.debug.breakpoint*` | 断点/命中/禁用 |
| `search.*` | `ui.search.*` | 结果/命中/当前 |
| `bookmark.fg` | `ui.bookmark.fg` | — |
| `inlay.*` | `ui.inlay.*` | — |

> 下表的**色值仅作"设计示意"**，供 07 章未覆盖的 token 兜底；07 章已给的 token **以 07 章为准**。若发现下表与 07 章不一致，直接按 07 章改，不需要改本章。
> 来源层：`UI` = 框架/面板；`词法` = 编辑器词法分类（非语义）；`LSP` = 语义 token/诊断；`状态` = 编辑器运行状态（断点/搜索/当前行）。

### 3.1 界面与文本基础

| token | 暗色 | 亮色 | 用途 | 来源层 |
|---|---|---|---|---|
| `bg.app` | `#1E1F22` | `#F7F8FA` | 窗口底色 | UI |
| `bg.editor` | `#2B2B2B` | `#FFFFFF` | 编辑区背景 | UI |
| `bg.panel` | `#3C3F41` | `#F2F3F5` | 工具窗口/面板 | UI |
| `bg.popup` | `#45494A` | `#FFFFFF` | 弹出层/补全列表 | UI |
| `bg.gutter` | `#313335` | `#F7F8FA` | 行号槽 | UI |
| `fg.default` | `#A9B7C6` | `#1F1F1F` | 正文 | 词法 |
| `fg.muted` | `#808080` | `#6E6E6E` | 次要文本（状态栏/提示） | UI |
| `fg.disabled` | `#5A5A5A` | `#A0A0A0` | 禁用文本 | UI |
| `border.default` | `#4E5254` | `#D1D3D9` | 分隔线/边框 | UI |
| `border.focus` | `#4A88C7` | `#3574F0` | 焦点边框 | UI |
| `selection.bg` | `#214283` | `#BBDDFF` | 选区背景 | 状态 |
| `selection.fg` | `#FFFFFF` | `#000000` | 选区文本 | 状态 |
| `selection.inactive.bg` | `#3A3F45` | `#D9E7F8` | 失焦选区 | 状态 |
| `caret` | `#A9B7C6` | `#000000` | 光标 | 状态 |
| `current.line` | `#323232` | `#F2F7FF` | 当前行背景 | 状态 |
| `current.line.gutter` | `#3A3A3A` | `#E8EEF7` | 当前行行号槽 | 状态 |
| `gutter.fg` | `#606366` | `#A0A0A0` | 行号文本 | UI |
| `indent.guide` | `#404040` | `#E0E0E0` | 缩进参考线 | UI |
| `bracket.match.bg` | `#2E4B3F` | `#D6E9D5` | 括号匹配背景 | 状态 |
| `bracket.match.border` | `#4E9A6A` | `#59A869` | 括号匹配边框 | 状态 |
| `minimap.bg` | `#2B2B2B` | `#FFFFFF` | minimap 背景 | UI |
| `minimap.viewport` | `#4B4B4B` | `#E0E0E0` | minimap 视窗 | UI |
| `scrollbar.thumb` | `#4B4B4B` | `#C4C4C4` | 滚动条滑块 | UI |

### 3.2 Man 语言 token（词法级）

| token | 暗色 | 亮色 | 用途 | 来源层 |
|---|---|---|---|---|
| `token.comment` | `#808080` | `#8C8C8C` | 行/块注释、文档注释 | 词法 |
| `token.string` | `#6A8759` | `#067D17` | 字符串字面量 | 词法 |
| `token.number` | `#6897BB` | `#1750EB` | 整数/浮点字面量 | 词法 |
| `token.char` | `#6A8759` | `#067D17` | 字符字面量 | 词法 |
| `token.keyword` | `#CC7832` | `#0033B3` | 27 关键字（校准日 2026-12-14；语言文档 03/14 章，以 status 为准） | 词法 |
| `token.type` | `#4EC9B0` | `#267F99` | 类型/枚举/结构名 | 词法 |
| `token.function` | `#FFC66D` | `#00627A` | 函数名/调用 | 词法 |
| `token.property` | `#9876AA` | `#871094` | 字段/属性访问 | 词法 |
| `token.macro` | `#BBB529` | `#9E880D` | `asm!` 等宏/内建名 | 词法 |
| `token.attribute` | `#C8A464` | `#7A5E00` | `#[...]` 属性（`#[entry]`/`#[interrupt]`/`#[domain]`…） | 词法 |
| `token.operator` | `#A9B7C6` | `#1F1F1F` | 运算符/标点 | 词法 |
| `token.format` | `#FFC66D` | `#B35C00` | `@` 插值与 `Format` 类型（语言文档 03/13 章） | 词法 |
| `token.asm` | `#A5C261` | `#2E7D32` | `asm!` 内部字符串/操作数 | 词法 |
| `token.escape` | `#CC7832` | `#0033B3` | 转义序列 | 词法 |
| `token.parameter` | `#A9B7C6` | `#1F1F1F` | 参数名 | LSP |
| `token.namespace` | `#A9B7C6` | `#1F1F1F` | `.mans`/包名 | LSP |
| `unused.fg` | `#6E6E6E` | `#A8A8A8` | **未使用灰**（HC-06） | LSP |
| `deprecated.fg` | `#808080`（删除线） | `#8C8C8C`（删除线） | 弃用项 | LSP |
| `inlay.fg` | `#787878` | `#7A7A7A` | inlay hint 文本 | LSP |
| `inlay.bg` | `#2B2B2B` | `#F2F2F2` | inlay hint 背景 | LSP |

### 3.3 诊断与状态

| token | 暗色 | 亮色 | 用途 | 来源层 |
|---|---|---|---|---|
| `diag.error` | `#FF6B68` | `#D50000` | 错误波浪线/图标 | LSP |
| `diag.error.bg` | `#5A1D1D` | `#FDE7E9` | 错误行背景/Problems 高亮 | LSP |
| `diag.warning` | `#E8BF6A` | `#A66A00` | 警告 | LSP |
| `diag.warning.bg` | `#4B3B1F` | `#FFF4D6` | 警告行背景 | LSP |
| `diag.info` | `#6A9FB5` | `#00627A` | 信息（v1 无 info 级，预留） | LSP |
| `diag.success` | `#6A8759` | `#067D17` | 成功状态/构建通过 | 状态 |
| `diag.weak` | `#808080` | `#8C8C8C` | 弱警告（预留） | LSP |
| `debug.breakpoint` | `#E51400` | `#E51400` | 断点（未命中） | 状态 |
| `debug.breakpoint.hit` | `#FFCC00` | `#FFCC00` | **断点命中** | 状态 |
| `debug.breakpoint.disabled` | `#808080` | `#A0A0A0` | 禁用断点 | 状态 |
| `debug.frame.current` | `#2D3B41` | `#E8F1F5` | 当前栈帧 | 状态 |
| `bookmark.fg` | `#4B6EAF` | `#2E5CB8` | **书签**标记 | 状态 |
| `search.result.bg` | `#4B5133` | `#FFF2A8` | **搜索结果**行 | 状态 |
| `search.match.bg` | `#4B5133` | `#FFE082` | 匹配高亮 | 状态 |
| `search.match.current` | `#7A6A1F` | `#FFC107` | 当前匹配 | 状态 |
| `search.inFiles.header` | `#3C3F41` | `#E8E8E8` | 全局搜索分组头 | UI |

### 3.4 与语义 token modifier 的映射（按 07 章命名）

| modifier（LSP） | 07 章 token | 效果 | 现状 |
|---|---|---|---|
| `unused`（自定义） | `syntax.unused.fg` | 前景变灰（**唯一降低对比度的 modifier**，07 章 SR-3） | ⬜ 服务端未提供（GAP-21） |
| `deprecated`（标准） | `syntax.deprecated.fg` | 删除线（不换色，07 章 C-7） | ⬜ |
| `declaration` | 对应 `syntax.*.fg` + 加粗 | 声明处加粗 | ⬜ |
| `readonly` | 继承原色（默认不换色，07 章 §3.5.1） | 可选装饰 | ⬜ |
| `static` | `syntax.constant.fg`（const/static 名） | 常量色 | ⬜ |
| `defaultLibrary` | `syntax.function.lib.fg`（斜体） | 库函数 | ⬜ |
| `mutable`（Man） | `syntax.mutable.fg`（默认继承） | 可选虚线下划线 | ⬜ |
| `internal`（Man） | `ui.opacity.internal` = 0.70 | 前景 alpha，不改色相 | ⬜ |
| `domainKernel`/`domainUser`（Man） | `syntax.domain.kernel.fg` / `syntax.domain.user.fg` | 函数名后徽标色 | ⬜ |
| `format`（Man） | `syntax.literal.string.interp.fg` | 插值片段换色 | ⬜ |

> **规则**：modifier 只允许"换色或装饰"，**不允许改背景**（07 章 SR-2）；`unused` 与 `deprecated` 可叠加 = 灰前景 + 删除线。

---

## 4. LSP 方法矩阵（编辑器用到的全部方法）

> 状态列：✅ 语言侧已实现 / 🟡 部分 / ⬜ 未实现。**编辑器侧全部 ⬜**（无源码）。语义与证据见 21 章 §5 与语言 14 章，此处只速查。
> **现状限制（2026-12-14 校准）**：`textDocumentSync=1`（全量 didChange）；`publishDiagnostics` **无 `tags`/`version`**；`uri` 是 `%TEMP%\man_lsp\*.man` **临时文件**（工程 `.mans` 对 LSP 不可见，编辑器需反查真实路径）→ 语言侧 **GAP-21**；编辑器侧只做反查/降级，**不得自造语言智能**。

| 方法 | 能力字段 | 语言侧状态 | 编辑器用途 | 无能力时降级 |
|---|---|---|---|---|
| `initialize` | — | ✅ | 建连/协商 | — |
| `initialized` | — | ✅ | 通知 | — |
| `shutdown` / `exit` | — | ✅ | 退出 | — |
| `textDocument/didOpen` | `textDocumentSync:1` | ✅ | 打开→诊断 | 无 LSP 时用 CLI 诊断 |
| `textDocument/didChange` | `textDocumentSync:1` | ✅（全量） | 编辑→诊断 | 防抖 |
| `textDocument/didClose` | `textDocumentSync` | ⬜（未处理） | 关文件清诊断 | 本地清 |
| `textDocument/didSave` | `textDocumentSync` | ⬜（未处理） | 保存后重查 | 用 `didChange` |
| `textDocument/publishDiagnostics` | — | ✅（无 tags/version） | Problems/波浪线 | — |
| `textDocument/hover` | `hoverProvider` | ✅ | 悬停类型/文档 | 不显示（不猜） |
| `textDocument/inlayHint` | `inlayHintProvider` | ✅ | 类型提示 | 不显示 |
| `textDocument/completion` | `completionProvider` | ⬜（GAP-21） | 补全 | 不提供 |
| `textDocument/signatureHelp` | `signatureHelpProvider` | ⬜ | 参数提示 | 不提供 |
| `textDocument/definition` | `definitionProvider` | ⬜（GAP-21） | 跳转定义 | 搜索同名（文本级） |
| `textDocument/references` | `referencesProvider` | ⬜（GAP-21） | 查引用 | 文件内文本查找 |
| `textDocument/rename` / `prepareRename` | `renameProvider` | ⬜（GAP-21） | 重命名 | 不提供（禁止文本替换） |
| `textDocument/documentSymbol` | `documentSymbolProvider` | ⬜（GAP-21） | 大纲/面包屑 | 文本 outline（ED-17） |
| `workspace/symbol` | `workspaceSymbolProvider` | ⬜ | 全局符号 | 文件名/文本搜索 |
| `textDocument/semanticTokens/full` | `semanticTokensProvider` | ⬜（GAP-21） | 语义着色 | 词法高亮 |
| `textDocument/codeAction` / `resolve` | `codeActionProvider` | ⬜（GAP-21） | 快速修复 | 不提供 |
| `workspace/applyEdit` | `workspace.workspaceEdit` | ⬜ | 应用编辑 | 不适用 |
| `textDocument/formatting` | `documentFormattingProvider` | ⛔（显式 `false`） | 编辑器内格式化 | **走 CLI `lanc fmt`** |
| `window/showMessage` / `logMessage` | — | ⬜ | 工具链故障可见 | 编辑器检测退出码 |
| `$/cancelRequest` | — | ⬜ | 取消请求 | 丢弃过期响应 |
| `workspace/didChangeWatchedFiles` | — | ⬜ | 外部改动重查 | 编辑器自建监听 |

### 4.1 语义 token 类型/修饰符清单（编辑器侧需求）

> 语言侧词法 `TokenKind` = **77** 个变体（校准日 2026-12-14；语言 04 章 §4.2 以 `token.rs` 实 enum 为准；旧 38 是历史）。LSP 标准 type 集少于它，编辑器**不做 1:1 映射**，只按下表归并；关键字 **27** 个（语言 04/18 章）。

| 类别 | 清单 |
|---|---|
| 标准 type（编辑器至少要支持解析） | `namespace`、`type`、`struct`、`enum`、`typeParameter`、`parameter`、`variable`、`property`、`function`、`method`、`macro`、`keyword`、`comment`、`string`、`number`、`operator`、`decorator` |
| 标准 modifier | `declaration`、`definition`、`readonly`、`static`、`deprecated`、`defaultLibrary` |
| **自定义 modifier（Man 专用）** | `unused`（灰显）、`format`（`@` 插值；兼容旧名 `manFormat`）、`asm`、`attr`、`domainKernel`/`domainUser`（**命名以 09 章为准，第 2 轮收口 ED-33**） |
| 编码 | `deltaLine`/`deltaStartChar`/`length`/`tokenType`/`tokenModifiers`（位图）；客户端按规范累加 |

### 4.2 诊断码 → 文档链接示例

> 诊断码总数以语言文档 18 章 `codes::ALL` 为准（**校准日 2026-12-14：84 条**；旧 58 条是历史）。编辑器不硬编码全表，未知码必须有兜底页；链接表构建期从语言 18 章生成（ED-44，不手抄）。

| 诊断码（来源） | 链接目标 | 说明 |
|---|---|---|
| `E-TYPE-MISMATCH`（编译器） | `manide://doc/diag/E-TYPE-MISMATCH` → 语言文档 18 章该行 | 本地随包文档（ED-18） |
| `E-PARSE-TOKEN`（编译器） | 同上 | — |
| `W-UNUSED-VARIABLE`（编译器警告） | 同上 | 与 HC-06 关联（但不等于灰显） |
| `E-MIR-NOT-LIVE`（验证器） | 同上 | 内部错误，提示"编译器 bug，请报 issue" |
| `E-UNSAFE-REASON`（工具级，未注册） | 同上 + `lanc audit unsafe` 用法 | 工具级码表不完整（D37） |
| `E-PKG-TOML`（工具级） | 同上 | 同上 |
| 未知码 | 兜底页：显示原 code/message + "跳语言文档 18 章索引" | 不假设码表完整 |

**规则**：链接表由构建期从语言文档 18 章生成（不手抄）；未知码必须有兜底页；不允许联网取文档（HC-11）。


## 5. 快捷键表

> 默认键位原则：**对齐 AS**（ED-20）；Windows/Linux 同一套 Ctrl 组合，差异见 §5.2；**不用 Meta**（桌面环境抢占）。所有键位可改，用户覆盖存 `keymap.json`。

### 5.1 Windows / Linux 双列对照（编辑器核心键位）

| 动作 | Windows | Linux | AS 参照 | 备注 |
|---|---|---|---|---|
| 命令面板 | `Ctrl+Shift+A` | `Ctrl+Shift+A` | `Ctrl+Shift+A` | 一致 |
| 快速打开文件 | `Ctrl+Shift+N` | `Ctrl+Shift+N` | `Ctrl+Shift+N` | 一致 |
| 全局搜索 | `Ctrl+Shift+F` | `Ctrl+Shift+F` | `Ctrl+Shift+F` | 一致 |
| 跳转定义 | `Ctrl+B` | `Ctrl+B` | `Ctrl+B` | 依赖 LSP ⬜ |
| 查找引用 | `Alt+F7` | `Alt+F7` | `Alt+F7` | 依赖 LSP ⬜ |
| 重命名 | `Shift+F6` | `Shift+F6` | `Shift+F6` | 依赖 LSP ⬜ |
| 格式化 | `Ctrl+Alt+L` | `Ctrl+Alt+L` | `Ctrl+Alt+L` | 走 `lanc fmt` |
| 构建 | `Ctrl+F9` | `Ctrl+F9` | `Ctrl+F9` | — |
| 运行 | `Shift+F10` | `Shift+F10` | `Shift+F10` | — |
| 调试 | `Shift+F9` | `Shift+F9` | `Shift+F9` | 依赖 `lanc dap` 🟡（Windows x64 行断点/单帧） |
| 单步跳过/进入/跳出 | `F8` / `F7` / `Shift+F8` | 同 | 同 | — |
| 切换断点 | `Ctrl+F8` | `Ctrl+F8` | `Ctrl+F8` | — |
| 终端 | `Alt+F12` | `Alt+F12` | `Alt+F12` | — |
| 问题窗口 | `Alt+6` | `Alt+6` | `Alt+6` | — |
| 设置 | `Ctrl+Alt+S` | `Ctrl+Alt+S` | `Ctrl+Alt+S` | 与保存全部冲突，见 §5.3 |
| 保存 | `Ctrl+S` | `Ctrl+S` | `Ctrl+S` | — |
| 撤销/重做 | `Ctrl+Z` / `Ctrl+Y` | `Ctrl+Z` / `Ctrl+Shift+Z` | 同左（Linux 重做 `Ctrl+Shift+Z`） | **平台差异** |
| 关闭标签 | `Ctrl+F4` | `Ctrl+F4` | `Ctrl+F4` | — |
| 扩展选区 | `Ctrl+W` | `Ctrl+W` | `Ctrl+W` | **`Ctrl+W` 不再绑"关闭标签"**（ED-20 修订）；关闭 = `Ctrl+F4` |
| 删除行 | `Ctrl+Shift+K` | `Ctrl+Shift+K` | `Ctrl+Y`（AS） | **差异**：Linux 重做占用 `Ctrl+Shift+Z`，故删除行用 `Ctrl+Shift+K` |
| 复制行 | `Ctrl+D` | `Ctrl+D` | `Ctrl+D` | — |
| 上下移动行 | `Alt+Up` / `Alt+Down` | 同 | 同 | — |
| 跳行 | `Ctrl+G` | `Ctrl+G` | `Ctrl+G` | — |
| 文件内查找 | `Ctrl+F` | `Ctrl+F` | `Ctrl+F` | — |
| 替换 | `Ctrl+H` | `Ctrl+H` | `Ctrl+H` | — |

### 5.2 平台差异（键位层面的显式差异）

| 项 | Windows | Linux | 处理 |
|---|---|---|---|
| `Meta`/`Super` 键 | 无（用 `Ctrl`/`Alt`） | 可被桌面环境占用（如 GNOME 的 Super） | 默认键位**不用 Meta**；`Alt` 组合要先检测窗口管理器是否抢占 |
| 重做 | `Ctrl+Y` | `Ctrl+Shift+Z` | 两套默认值；用户可改（ED-20） |
| 终端快捷键 | `Ctrl+Shift+T` 新标签 | 同 | 与编辑器命令不冲突（终端有独立上下文） |
| IME 组合键 | 输入法可能吃 `Shift`/`Ctrl+Space` | 同 | 输入法激活时不触发单键命令；`Ctrl+Space` 不绑补全（避免与 IME 冲突） |
| 键盘布局（非 US） | `[`/`]`/`/` 位置不同 | 同 | 快捷键按**物理键位**还是**字符**要定（ED-20 建议按物理键 + 可改） |

### 5.3 冲突与自定义规则

| 规则 | 内容 |
|---|---|
| 唯一性 | 同一 `when` 上下文内，一个键位只能绑定一个命令；冲突在设置页高亮 |
| 上下文优先 | 更具体的 `when` 优先（`editorTextFocus` > `editorFocus` > 全局） |
| 冲突处理 | `Ctrl+F2`（build.cancel/run.stop）、`Ctrl+Shift+F8`（断点开关/编辑断点）、`Ctrl+Alt+S`（保存全部/设置）、`Alt+F12`（终端开关/在此打开终端）→ **靠 `when` 区分**，或改默认键（当前保留冲突并在设置页提示） |
| 用户覆盖 | 用户 keymap 存 `keymap.json`（工作区/用户两级，工作区优先）；升级不覆盖用户自定义 |
| 重置 | 提供"恢复默认"和"按 AS 预设"两个入口（ED-20） |
| 不可改 | 无（`⛔` 保留给未来的系统级快捷键） |
| 禁用 | 允许把命令解绑（`null`），例如用户不用 VCS/终端 |
| 校验 | 23 章命令表 vs 命令面板导出 diff（ET-20-41） |

---

## 6. DAP 请求/事件清单（目标契约；v1 现状如实标注）

> **现状（2026-12-14 校准；以语言 12 章 §3 状态声明 + status 为准）**：`lanc dap` **v1 已存在，仅 Windows x64**（Win32 调试 API；非 Windows 打印错误并退 2）：
> **v1 已实现请求**：`initialize`/`launch`/`configurationDone`/`setBreakpoints`（**只读 `line`**）/`threads`/`stackTrace`（**单帧**，`totalFrames=1`）/`scopes`（**只有 Registers**）/`variables`（**寄存器**）/`continue`/`next`/`stepIn`/`stepOut`/`pause`（**只回响应，运行中不读新请求**）/`terminate`/`disconnect`；`evaluate` 明确报错；其余 ⬜。
> **v1 实际事件**：`initialized`/`process`/`stopped`/`exited`/`terminated`，出错时发 `output{category:"stderr"}`；`continued`/`breakpoint`/`module`/`loadedSource`/`output(stdout)`/`capabilities` 是**目标**（v1 不发）；**程序 stdout 未接入 `output`**。
> **capability 大部分 `false`**；下表是编辑器要消费的**目标最小集**，"现状"列只标 v1 实际，**不许把目标当已实现**。
> 传输：stdio JSON-RPC（`Content-Length` 帧，与 LSP 同构）；会话：`initialize` → `launch`/`attach` → 配置 → `configurationDone` → 运行。

### 6.1 请求（客户端 → adapter）

| 请求 | 用途 | 最小字段 | 现状（v1 = Windows x64） |
|---|---|---|---|
| `initialize` | 能力协商 | `clientID`、`adapterID`、`linesStartAt1`、`pathFormat` | ✅ v1（capability 大部分 `false`） |
| `launch` | 启动 host 程序 | `program`、`args`、`cwd`、`env`、`stopOnEntry` | ✅ v1（host；参数 schema 见 21 章 **G-15 调试启动契约**） |
| `attach` | 附加到 QEMU/进程 | `host`/`port` 或 QEMU 参数 | ⬜（21 章 G-15；QEMU 调试入口未做） |
| `setBreakpoints` | 行/条件断点 | `source`、`breakpoints[{line,condition,hitCondition}]` | 🟡 v1：**只读 `line`**（条件/hitCondition 未实现） |
| `setFunctionBreakpoints` | 函数断点 | `breakpoints[{name}]` | ⬜ |
| `setInstructionBreakpoints` | 指令断点（**裸机唯一可用**） | `breakpoints[{instructionReference,offset}]` | ⬜（无变量/CFI 时的主路径；行表已有，裸机未做） |
| `setExceptionBreakpoints` | 异常/panic 断点 | `filters`（如 `panic`/`#DE`） | ⬜（v1 收到未知请求回 `success:false`） |
| `configurationDone` | 配置完成，放行 | — | ✅ v1 |
| `threads` | 线程/核列表 | 返回 `threads[{id,name}]` | 🟡 v1（单线程；以语言 12 章为准） |
| `stackTrace` | 调用栈 | `threadId`、`startFrame`、`levels` | 🟡 v1：**单帧**（`totalFrames=1`；多帧未做） |
| `scopes` | 作用域 | `frameId` | 🟡 v1：**只有 `Registers`**（局部变量作用域未做） |
| `variables` | 变量树 | `variablesReference`、`filter`、`start`、`count` | 🟡 v1：**只返回寄存器**（局部变量/参数未做） |
| `evaluate` | 监视/求值 | `expression`、`frameId`、`context` | ⛔ v1 **明确报错**（求值未做） |
| `continue` | 继续 | `threadId` | ✅ v1 |
| `next` / `stepIn` / `stepOut` | 单步 | `threadId`、`granularity` | 🟡 v1：可用；`next` 只识别常见 `E8`/`FF /2`，间接调用可能退化为 stepIn |
| `pause` | 暂停 | `threadId` | 🟡 v1：**只回响应；运行中不读新请求**（实际暂停能力未做） |
| `terminate` | 终止调试 | `restart` | ✅ v1 |
| `disconnect` | 结束 | `terminateDebuggee`、`restart` | ✅ v1 |
| `readMemory` | 内存视图 | `memoryReference`、`offset`、`count` | ⬜ |
| `disassemble` | 反汇编 | `memoryReference`、`instructionCount` | ⬜ |
| `source` | 取源码 | `sourceReference` | ⬜ |
| `loadedSources` | 已加载源 | — | ⬜ |
| `modules` | 模块列表 | — | ⬜ |
| `exceptionInfo` | 异常详情 | `threadId` | ⬜ |
| `restart` | 重启会话 | `arguments` | ⬜ |

### 6.2 事件（adapter → 客户端）

| 事件 | 用途 | 编辑器状态机 | 现状（v1 = Windows x64） |
|---|---|---|---|
| `initialized` | 可以下发断点了 | `initializing` → `configuring` | ✅ v1 |
| `stopped` | 暂停（`reason`: breakpoint/step/exception/pause；`threadId`；`allThreadsStopped`） | `running` → `stopped` | ✅ v1（行断点/单步） |
| `continued` | 继续 | `stopped` → `running` | ⬜（**v1 不发**；编辑器不得假设它一定到达） |
| `exited` | 进程退出（`exitCode`） | → `terminated` | ✅ v1 |
| `terminated` | 会话结束 | → `idle` | ✅ v1 |
| `output` | stdout/stderr/串口（`category`) | 追加到 Console/Run | 🟡 v1 只在出错时发 `stderr`；**程序 stdout 未接入** |
| `breakpoint` | 断点校验结果（`verified`/`line`） | 更新断点图标 | ⬜（v1 不发；目标） |
| `module` | 模块加载/卸载 | Modules 视图 | ⬜ |
| `loadedSource` | 源加载/卸载 | Sources 视图 | ⬜ |
| `process` | 进程信息 | 状态栏 | ✅ v1 |
| `thread` | 线程启动/退出 | Threads 视图 | ⬜ |
| `capabilities` | 能力变更 | 更新可用动作 | ⬜ |

### 6.3 编辑器侧状态机（DAP）

```text
idle ──debug.start──► initializing ──initialize resp──► launching
  ▲                                                        │
  │                                                   launch/attach
  │                                                        ▼
  └── terminated/exited ◄── running ◄── configurationDone ── configuring
                              │  ▲                              │
                        stopped│  │continued                initialized
                              ▼  │                              │
                           paused ──step/next/continue──────────┘
```

**规则**：任何请求失败都不得让 UI 卡在"运行中"；`terminated` 必须收敛到 `idle`；断点在 `configurationDone` 之前允许下发（标准允许）。**v1 不发 `continued` 事件**——`continue` 后只能按后续 `stopped`/`exited` 收敛，UI 不得假设"继续后必然收到 continued"。

---

## 7. CLI 参数速查（编辑器用到的子集）

> 语义/退出码以语言文档 14 章为准（**校准日 2026-12-14**）；本表只列"编辑器会拼的命令"与现状。
> **总览**：`lanc` 有 **14 个子命令**（`lsp`/`termcheck`/`audit`/`edit`/`pkg`/`fmt`/`env`/`doctor`/`new`/`target`/`build`/`run`/`doc`/`dap`）+ `--version/-V`/`--help/-h/help`；**没有 `test` 子命令**。`--emit-ir/--emit-mir/--emit-asm` 是三个独立 flag，**没有 `--emit`**；未知 flag 与 `--target bogus` **静默接受 = GAP-16**（编辑器必须自身校验/提示，不依赖 CLI 报错）。

| 命令/参数 | 用途 | 现状 | 证据/备注 |
|---|---|---|---|
| `lanc --check <file>` | 单文件诊断 | ✅ | 14 章 §3.3.7；编辑器 E0 的核心 |
| `lanc --check --diag-format json <file>` | 结构化诊断 | ✅ | 0 基/UTF-16/`startByte`（14 章 §3.4.5） |
| `lanc [-o out] <file>` | 构建（host） | ✅ | 默认产物在临时目录 → 必须传 `-o` |
| `lanc --run <file>` | 构建并运行 | ✅ | 退出码截 u8（14 章 §3.1.2） |
| `lanc -g/--debug-info` | 产物带 DWARF **行表** | ✅（语句级行表） | 变量位置/CFI 未做；DAP 行断点用 |
| `lanc --freestanding -o <elf> <file>` | 裸机镜像（x86_64 默认可启动） | ✅ | 14 章 §3.3.6 |
| `lanc --freestanding --kernel-only -o <elf> <file>` | 只要内核 ELF | ✅ | 需配 `--freestanding` |
| `lanc --boot-image -o <img> <file>` | 显式可启动镜像 | ✅ | 需 `#[entry]`；与 `--emit-*`/`--run` 互斥 |
| `lanc -O0/-O1/-O2/-O3/-Os` | 优化级别 | ✅ | **D70：默认所有 `-O` 级别检查溢出**；`--overflow-checks=off` 仅显式回绕 |
| `lanc --overflow-checks on\|off` | 溢出检查显式覆盖 | ✅ | D70；默认 on |
| `lanc --loop-vec-width <N\|auto>` | 简单循环向量化宽度 | ✅ | 默认 4；`0` 关；`auto` 按 target |
| `lanc --target <triple>` | 目标三元组 | ✅ | 未知 triple 不报错（**GAP-16**，14 章 §3.3.9）；编辑器不得传未校验 target |
| `lanc --emit-ir/--emit-mir/--emit-asm` | 看产物（调试面板） | ✅ | 不解析，只展示原文；**没有 `--emit`** |
| `lanc --hover --at <字节偏移>` / `--hints` | LSP hover / inlay 后端 | ✅ | 编辑器 E1 可先用它们做真实回归 |
| `lanc fmt <file>` | 格式化（就地） | ✅ | 只动空白；幂等；BOM 保留 |
| `lanc fmt --check <file>` | 只检查是否需格式化 | ✅ | 退 0/1；不改文件 |
| `lanc pkg lock [dir]` | 生成 `mans.lock` | ✅ | 确定性排序 |
| `lanc pkg verify [dir]` | 校验 lock 一致 | ✅ | 不一致 → `E-PKG-LOCK` 退 1 |
| `lanc audit unsafe <file>` | unsafe 理由审计 | ✅ | 缺理由 → `E-UNSAFE-REASON` |
| `lanc lsp` | LSP（stdio） | ✅（基础；hover/inlay 已接） | 能力见 §4；限制见 GAP-21 |
| `lanc termcheck` | 终端能力探针（内部） | ✅ | 14 子命令之一；未写进 usage |
| `lanc edit <file> [--script\|--keys]` | 编辑器骨架/可测驱动 | ✅（语言侧资产） | 编辑器不接管（20 章 EOQ-20-02） |
| `lanc dap` | 调试适配器 | 🟡 **v1（仅 Windows x64）** | 行断点/继续/单步/寄存器/单帧；局部变量/多帧/运行中 pause/Linux 无 |
| `lanc --version` / `-V` | 版本三行（版本/LLVM/host） | ✅ | 14 章 §3.10.4；编辑器探测首选 |
| `lanc --help` / `-h` / `help` | 用法（stdout） | ✅ | 空参数退 2 也打印用法 |
| `lanc doctor [--json]` | 环境自检 D1–D16 | ✅ | 缺依赖项如实 skip；D16 按 manifest sha256 自校验 |
| `lanc env --json` | 环境 JSON（10 字段） | ✅ | 编辑器应优先读它，而不是猜路径 |
| `lanc new <name>` | 新建项目 | ✅ | 14 章 §3.2.1 |
| `lanc build [--target T]` | 包级构建到 `target/` | ✅ | **交叉 target/std 包未做**（GAP-16）；不是"`lanc test`" |
| `lanc run`（子命令） | 读 `mans.toml` 构建并运行 | ✅ | 14 章 §3.2.1；无独立测试名 |
| `lanc target list/add/remove [--file]` | 本地 target 登记 | ✅ | `list` 只有 host；交叉 target 包未做 |
| `lanc doc [--out 目录] [--format html\|md]` | 单文件文档生成 | ✅（包级未做） | 编辑器诊断文档链接的本地来源（ED-18） |
| `lanc --crate-type cdylib` | Android `.so` | ⬜ **选项不存在** | 14 章 §3.9.7 目标形态 |
| `lanc test` / `#[test]` | 跑测试 | ⛔ **不存在**（无 `test` 子命令） | 编辑器测试走外部 harness（18 章）；**不得在 UI 里承诺测试运行器** |

**退出码速查**：`0` 成功 / `1` 编译·链接·运行·审计·IO 失败 / `2` 用法·读不到输入·互斥参数（14 章 §4.2）；`--run` 转发程序退出码（截 u8）。

---

## 8. 平台差异速查（Windows / Linux）

| 项 | Windows | Linux | 处理规则 |
|---|---|---|---|
| 路径分隔符 | `\`（也接受 `/`） | `/` | 内部统一用 `/` 或平台 API；不字符串拼路径 |
| 盘符/UNC | `C:\`、`\\server\share` | 无 | 路径模型要能表达；不假设"根只有一个" |
| 大小写 | 不敏感 | 敏感 | 索引匹配"不敏感优先 + 精确二次"（22 章 EOQ-22-08） |
| 换行 | CRLF（默认） | LF | 保存保持原文件主风格；格式化后统一 LF（语言侧 `fmt` 行为） |
| BOM | 编辑器默认可能加 BOM | 通常无 | 读时记 BOM 状态，写回原样；语言侧支持 BOM |
| 编码 | UTF-8（推荐） | UTF-8 | 只支持 UTF-8/UTF-8 BOM；其它提示转换（EOQ-22-18） |
| `lanc` 发现 | `lanc.exe` 在 PATH | `lanc` 在 PATH | 用 PATH + `MAN_HOME`；不硬编码路径 |
| 进程 | CreateProcess/Job 对象 | fork/exec、进程组 | 统一"可杀进程树"；超时/取消要真杀 |
| 终端 | PowerShell / cmd | bash/zsh/fish | 不假设 `sh`；用用户默认 shell |
| 文件监听 | `ReadDirectoryChangesW` | inotify | 抽象为"变更事件流"；大小写/符号链接差异要测 |
| 符号链接 | junction/符号链接 | symlink | 索引要防环；不跟随出工作区 |
| 权限 | SmartScreen、UAC | 文件权限/目录属主 | per-user 安装（`%LOCALAPPDATA%`）；Linux 用户目录 |
| DPI | 100/125/150/200% | 同（X11/Wayland 不同） | 逻辑像素 + 运行时缩放；字体回退链 |
| 字体 | Consolas/Cascadia | DejaVu/Noto | 不假设某个字体存在；等宽回退 |
| IME | 微软拼音等 | fcitx/ibus（Wayland 差异大） | 组合输入不触发命令；`Ctrl+Space` 不绑补全 |
| 快捷键 | `Ctrl` | `Ctrl` | 不用 Meta；允许用户改（§5） |
| 高对比/无障碍 | 系统高对比 | 主题/缩放 | 主题提供高对比变体（后续） |
| 打包 | EXE（Inno）/MSI/ZIP | deb/rpm/tar.zst | 都做；离线可用 |
| 卸载 | 注册表/文件关联清理 | 包管理器 | 卸载干净（文件关联/配置可选保留） |
| 更新 | 签名 exe | 包管理器/签名包 | 手动检查 + 签名校验 |

---

## 9. AS 功能对照表

| AS 区域/功能 | AS 行为 | Man IDE 对应 | 差异/取舍 |
|---|---|---|---|
| Welcome screen | 新建/打开/最近/文档 | 同 | 简化（无账号/云） |
| Project 视图 | 模块/包/资源 | 项目树（`mans.toml` + `.mans` + 文件） | 无 Gradle 概念；`[workspace]` 暂不支持（⬜） |
| Project Structure | 模块/依赖/SDK | 项目设置（目标/依赖/格式化） | 无 SDK 概念，用 `lanc env --json`（✅，GAP-16 风险） |
| Editor | 多标签/分屏/多光标 | 同 | — |
| 语法/语义高亮 | 词法 + 语义 | 词法（E0）+ 语义 token（⬜ GAP-21） | 语义高亮未实现前只有词法 |
| 补全 | 智能补全/参数 | 同（⬜ GAP-21） | 未实现前不提供（不猜） |
| 跳转/引用 | 定义/引用/类型 | 同（⬜ GAP-21） | 降级：文本搜索 |
| 重构 | 重命名/提取/内联/移动 | 仅 rename（⬜ GAP-21）；结构性重构不做 | 明确取舍（22 章 EOQ-20-05） |
| Inspections | 大量检查 + 快速修复 | 诊断 + `lanc audit unsafe`；其余待 LSP | 少而准，不自造 |
| Problems | 分组/跳转/快速修复 | 同 | 数据只来自 JSON 诊断 |
| Build | Gradle 构建/变体 | `lanc` 任务/目标/profile | 无 Gradle；包级 `lanc build` ✅；交叉 target 包未做 |
| Run/Debug 配置 | 丰富（Android/Java…） | target/产物/参数/QEMU | 只服务 Man 的产物形态 |
| Debugger | Java/LLDB/JDWP | DAP 🟡（v1：Windows x64 行断点/单帧/寄存器）+ 机器级 | 局部变量/多帧/运行中 pause/Linux 无（A-10/A-11） |
| Logcat | Android 日志 | Run/Console（stdout/stderr/串口） | 无 logcat，用进程输出 |
| Terminal | 内置终端 | 系统 shell 面板 | 复用（ED/NG-10） |
| Version Control | Git 集成 | 暂不做（非目标） | v1 不做；后续可选 |
| TODO 工具窗口 | 注释扫描 | 文本级（可选） | 非语言语义 |
| 书签/收藏 | 有 | 有（`bookmark.fg`） | — |
| 结构/大纲 | 有 | documentSymbol（⬜）→ 文本 outline | 降级 |
| 数据库/设备/模拟器 | AS 专属 | 不做 | 非目标 |
| 插件市场 | 有 | 本地插件（无市场，ED-13 相关） | 不做市场/账号 |
| 设置同步 | 账号同步 | 本地/文件导出 | 无账号（HC-11） |
| 主题 | Darcula/高对比 | 暗/亮（§3） | 后续高对比 |
| Keymap | 完整可改 | 完整可改（§5） | 对齐 AS 默认 |
| 帮助 | 在线文档 | 随包本地文档（ED-18） | 离线可用 |

---

## 10. 命名与文件布局速查（man-ide 目标）

### 10.1 目录树（⬜ 目标形态；`src/` 全部待建）

```text
Man编辑器开发/                      # 仓库根（只放编辑器）
├─ AGENTS.md                        # 已有
├─ README.md                        # 已有（仅占位）
├─ src/                             # ⬜ Man 源码（E0 起，全 Man）
│  ├─ main.man                      # 入口：参数/单实例/日志
│  ├─ core/
│  │  ├─ text/{buffer,rope,edit,undo,selection}.man
│  │  ├─ project/{manifest,workspace,watch}.man
│  │  ├─ index/{symbol,search,cache}.man
│  │  ├─ command/{registry,keymap,context}.man
│  │  └─ settings/settings.man
│  ├─ proto/
│  │  ├─ frame/jsonrpc.man
│  │  ├─ lsp/{client,capabilities,diagnostics,semantic}.man
│  │  ├─ cli/{lanc,diag_json,task,probe}.man
│  │  └─ dap/{client,session,variables}.man
│  ├─ ui/                           # 只用 man-ui
│  │  ├─ shell/{window,menu,toolwindow}.man
│  │  ├─ editor/{view,gutter,highlight,inlay}.man
│  │  ├─ problems/{panel,model}.man
│  │  └─ theme/{tokens,loader}.man
│  └─ plugins/{host,sandbox,api}.man
├─ tests/                           # ⬜
│  ├─ unit/
│  ├─ contract/{fixtures,mocks}/
│  ├─ ui/                           # 黄金截图（行为断言优先）
│  └─ perf/
├─ dist/{pack.ps1,pack.sh,inno.iss,debian/}   # ⬜
├─ docs/                            # ⬜ 交付说明/替换计划
└─ bootstrap/                       # ⚠️ 仅 mock/probe/夹具/benchmark（ED-43）；E0 起无产品代码；E5 终态为空
```

### 10.2 命名规则

| 类别 | 规则 | 例 |
|---|---|---|
| Man 源文件 | 小写 + 下划线，`.man` | `diag_json.man` |
| 库文件 | `.mans`，根目录，模块名 = 文件名 | `text.mans` |
| 命令 ID | 点分小写 | `navigate.definition` |
| 主题 token | 点分小写，前缀表类别 | `token.keyword`、`diag.error` |
| 设置键 | 点分小写，与命令区分 | `editor.fontSize` |
| 测试 | `*_test.man` 或目录内 `tests/` | （待 18 章定） |
| 分支/提交 | 05 章约定 | — |
| 临时/实验 | 只在 `bootstrap/` 且仅 mock/probe/夹具/benchmark（ED-43），文件名不承诺 | — |

### 10.3 与语言仓库的边界（速查）

| 编辑器可以 | 编辑器不可以 |
|---|---|
| 调 `lanc`/`lanc lsp`/`lanc dap` | import/链接编译器 crate |
| 读 `mans.toml` 做显示 | 自己解析并推断工具链路径 |
| 存词法高亮 token 表 | 存语义规则/类型规则 |
| 依赖 `man-ui` 发布包 | 写 `Man语言ui库\` |
| 发布形式：Man 二进制 + man-ui 发布包 | 发布包内 Rust/TS/WebView 核心（ED-43） |

---

## 11. 状态与开放问题（本章）

| 项 | 状态 | 说明 |
|---|---|---|
| 命令 ID 表 | ⬜ 未实现 | **113 条目标**（ED-35 冻结 ID）；E0–E2 只实现 20–40 条核心（ED-45），其余注册/置灰 |
| 快捷键表 | ⬜ 未实现 | 冲突项待实现时用 `when` 区分 |
| 主题 token | ⬜ 未实现 | **命名/色值以 07 章为准、默认值归 man-ui**；≈**91** 为目标/待校准（ED-21/ED-44），本章为索引 + 草名对照 |
| LSP 矩阵 | 🟡 | 基础 ✅ + hover/inlay ✅；completion/definition/rename/semanticTokens 等 ⬜（GAP-21） |
| DAP 清单 | 🟡 | `lanc dap` **v1 已存在（仅 Windows x64）**：行断点/继续/单步/寄存器/单帧；局部变量/多帧/运行中 pause/Linux 无 |
| CLI 速查 | ✅ | **14 子命令 + `--version/-V/help` 已实现**（以 status/语言 14 章为准；GAP-16 风险）；**`lanc test` 不存在** |
| 平台差异 | ⬜ | 15 章设计；无实现可验 |
| AS 对照 | 🟡 | 参照口径已定；差异项随实现复核 |
| 目录树 | ⬜ | 目标形态 |
| 契约快照（ED-44） | 🟡 | 规则已定；`scripts/gen-editor-contracts.ps1`（计划）生成 + CI diff；本章数字为校准日快照 |

**EOQ（本章）**：

| 编号 | 问题 | 建议 |
|---|---|---|
| EOQ-23-01 | 命令 ID 是否需要在 1.0 前冻结？ | 建议 E1 前冻结（用户 keymap/脚本依赖）；此后只增不改 |
| EOQ-23-02 | `edit.deleteLine` 用 `Ctrl+Y`（AS）还是 `Ctrl+Shift+K`？ | 用 `Ctrl+Shift+K`（Linux 的 `Ctrl+Shift+Z` 重做已占 Z 组合）；差异在 §5.1 标注 |
| EOQ-23-03 | 主题色值以 07 章还是本章为准？ | **默认值/API 归 man-ui（07 章为映射层）**；本章只做索引（ED-21/ED-44） |
| EOQ-23-04 | 高对比/无障碍主题何时做？ | E2 后；先保证键盘可达与焦点可见 |
| EOQ-23-05 | 是否提供"AS 预设"之外的 keymap 预设（VS Code 风格）？ | v1 只做 AS 预设 + 自定义；其它预设进 EOQ |
| EOQ-23-06 | DAP 指令断点是否作为裸机默认入口？ | 是（无变量/CFI 时唯一可用；行表已有）；UI 明示"机器级/行级" |
| EOQ-23-07 | 命令表是否需要随插件扩展（插件注册命令）？ | 需要；插件命令 ID 用 `plugin.<id>.<cmd>` 前缀 |
| EOQ-23-08 | 06 章示例 `editor.action.format` 与本章 `tool.format` 命名不一致，如何收口？ | **已决（ED-34）：统一 `<域>.<动作>`；06 章已改 `tool.format`，本章表为权威** |

---

## 12. 交叉引用

- **本目录**：02（AS 交互/命令体系）、06（UI/输入/DPI）、07（主题色值/映射权威）、08（文本引擎/编辑操作）、09（高亮/灰显）、10（导航/补全/重构）、11（LSP 客户端）、12（DAP 客户端）、13（CLI/任务）、15（平台差异）、16（安装/文件关联）、17（性能）、18（测试）、20（里程碑/依赖锚点）、21（契约/缺口/契约快照）、22（ED/EOQ/ER）、**24（Gate-E）**、**25（护城河/最小堡垒）**、README、工程台账。
- **语言文档**：03 章（关键字/属性）、04/05（词法/文法）、13 章 §13.3.7（`Format`/`print` 阶段）、14 章（CLI/LSP/DAP 现状）、**17 章（Gate-L/GL-08）**、18 章（诊断码/CLI/关键字总表）、**21 章（实测记录）**、**22 章（GAP-01..21）**、**23 章（并发/内存模型）**、**24 章（平台契约/host std）**。
- **源文档**：§2（AS 功能地图）、§5（UI/UX）、§6（E0–E5，历史口径）。

