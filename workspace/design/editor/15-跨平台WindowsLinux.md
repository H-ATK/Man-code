# 15 跨平台 Windows/Linux

> 本章定义 Man IDE 在 **Windows x86_64 / arm64** 与 **Linux x86_64 / aarch64** 上的支持边界、双平台强制项、
> 逐项差异（路径/换行/进程/终端/监听/DPI/字体/IME/键盘/剪贴板/权限/单实例/时区/无障碍）以及**平台适配层**设计。
> 上游依据：源文档 `编辑器设计路径.md` §11.1/§11.2/§11.5/§11.6；本目录 `README.md` 的 **HC-04**（双平台）与 **HC-01**（编译器不绑定）。
>
> **事实基线（先读，别把目标当现状）**：编辑器仓库 `C:\Users\20823\Desktop\Man编辑器开发` 当前**只有 `AGENTS.md`，
> 没有任何源码**。因此本章出现的每一个模块、文件名、接口、行号都是**目标形态（⬜）**，不是"已实现"。
> 语言侧现状只在 §2.2 的证据表里按 ✅/🟡/⬜ 引用，不代替编辑器实现。

---

## 1. 本章范围

### 1.1 管什么

| # | 内容 | 落点 |
|---|---|---|
| 1 | Host 矩阵：哪些 OS/架构是支持面、哪些是"后续"、哪些明确不做 | §3.1 |
| 2 | 双平台**强制项清单**（做不到就算未交付的硬条） | §3.2 |
| 3 | 逐项差异：每项给 Windows 行为 / Linux 行为 / 检测 / 适配 / 测试 | §3.3（`PD-01..PD-22`） |
| 4 | 平台适配层：抽象接口、两套 backend、E0 起全 Man 与 `bootstrap/` 仅 mock/probe 的边界 | §3.4 |
| 5 | "不写死 OS"的代码规则与可自动检查的禁用清单 | §3.5 |
| 6 | 双平台验收矩阵（安装→打开 `.man`→`lanc` 检测→LSP 诊断→编辑→构建→卸载） | §5 |
| 7 | CI 目标（Windows runner / Linux runner / 容器），含"当前无 CI"的事实 | §5.3 |
| 8 | 已知限制与降级（无 `lanc`、无 WebView、字体缺失…） | §6 |

### 1.2 不管什么

| 不管 | 归属 |
|---|---|
| 安装包格式、签名、doctor 全表、升级策略 | **16 章**（本章只规定"安装后在两平台各自要做到什么"） |
| 性能数字与质量门阈值 | **17 章**（本章只规定跨平台**可比性**：同一指标在两平台必须用同一口径测） |
| LSP/DAP/CLI 协议字段 | **04 / 11 / 13 章**；语言侧 14 章 |
| UI 控件、主题 token、编辑器视觉 | **06 / 07 / 09 章** |
| `man-ui` 的 host backend 内部实现 | `Man语言ui库\`（HC-03：编辑器**不写**该目录，只依赖发布包） |
| 语言侧在 Windows/Linux 的 host 支持面 | 语言文档 14 章 §3.9.1（本章只引结论） |

### 1.3 与源文档的对应

§11.1 Host 平台 → §3.1（支持面 + 交付批次 + 设计约束）；§11.2 的 6 条差异 → §3.3 的 22 项 `PD-*`（每项强制 5 字段）；
§11.5 CI/验收 → §6 的 `ET-15-*`；§11.6 不做 → §7 与 §3.1 的"不做清单"（含 macOS/FreeBSD、Android/iOS 编辑器）。

---

## 2. 硬约束映射

### 2.1 本章承接的硬约束

| 硬约束 | 本章怎么落地 | 违反长什么样 |
|---|---|---|
| **HC-04 双平台** | `PD-01..PD-22` 每项都有适配点 + 测试项；§6.1 验收矩阵两平台各跑一遍 | 代码里出现 `if cfg!(windows)` 分支但 Linux 分支未实现/未测 |
| **HC-01 编译器不绑定** | 平台层只负责**找到并启动** `lanc` 进程；不得为跨平台而链接编译器或读其内部 | 为解决"找不到 LLVM"而链 `l-*` crate |
| **HC-02 最终 Man 实现** | 平台适配层**只由 Man 实现**（E0 起）；`bootstrap/` 只允许 mock/probe/夹具/一次性 benchmark，**不提供 PAL 产品实现** | 用 `bootstrap/` 的 Rust PAL 顶替产品路径（Gate-E 失败） |
| **HC-03 UI 用 man-ui** | 窗口/输入/渲染/DPI 的**平台差异归 `man-ui` host backend**；编辑器只在"适配层接口"里消费 | 编辑器自己写 Win32/wlroots 调用 |
| **HC-09 源码边界** | 平台层不复制 `Man语言ui库\` 或编译器源码；不做 `../` 路径依赖 | `use ../ui/...`、junction |
| **HC-11 无遥测/默认离线** | 平台探测**纯本地**；不联网探版本 | 启动时请求检查更新 |
| **HC-12 无 WebView 核心** | 任何阶段都不依赖 WebView2/WebKitGTK（Tauri/WebView 路线已由 D72 取消，只作历史记录）；`bootstrap/` 仅 mock/probe | 发布/交付里有 `webview2.dll`/WebKitGTK 依赖 |

### 2.2 事实基线（语言侧 + 编辑器侧，别混用）

| 项 | 现状 | 证据 | 等级 |
|---|---|---|---|
| 编辑器源码 | **无**（目录只有 `AGENTS.md`） | `Get-ChildItem Man编辑器开发` 仅 1 文件 | L2 ✅ 已核实 |
| 编辑器 CI | **无**（无 `.github`，无 CI 配置；仓库连源码都没有） | 目录列举 | L2 ✅ |
| `lanc` 编译驱动/`--check`/`--emit-ir`/`--diag-format json` | ✅ 有 | 语言 14 章 §3.1–§3.4；`crates/lanc/tests/{cli,checks}.rs` | L1（21 章有实测） |
| `lanc lsp`（stdio JSON-RPC、publishDiagnostics） | ✅ 有（能力子集，见 11 章对齐） | 语言 14 章 §3.6；`checks.rs::lsp_publishes_diagnostics_on_did_open` | L1 |
| `lanc edit` / `lanc fmt` / `lanc pkg lock\|verify` / `lanc audit unsafe` | ✅ 有 | AGENTS §进度（L6b/L6d/L6e） | L1 |
| `lanc --version` / `lanc doctor` / `lanc env --json` / `lanc target` / `lanc dap` / `lanc doc` | ✅ 已实现（以 `status/manifest.json` + 语言 14/21 章为准，校准日 2026-12-14；`dap` 仅 Windows x64） | 语言 14 章 §3.8/§3.9/§3.10；21 章实测 | L1 |
| CLI 校验 | ⚠️ **GAP-16**：未知 flag/`--target bogus` 被**静默接受**；无 triple 白名单/Tier 表 | 语言 22 章 GAP-16（2026-12-14 实测） | L1 |
| 语言仓库 `dist/` | 🟡 **有安装/打包骨架**：Linux `install.sh`（D61 manifest/`--uninstall`）、Windows `install.ps1`/Inno、deb 产物、安装快照 smoke；**full 自包含包未完成、干净 Windows VM 未做** | `status/manifest.json` `gates.install`；语言 14 章 §3.9 | L2 ✅（校准 2026-12-14；不手写当前值） |
| 语言仓库 `.github` | 🟡 workflows 文本存在（CI 矩阵），**未在 GitHub 实跑** | `status/manifest.json` `gates.ci` | L2 ✅ |
| 语言侧测试组织 | `crates/lanc/tests/{boot,checks,cli,fmt,interrupts,qemu,usermode}.rs` + `fixtures/` | 目录列举 | L2 ✅ |
| 语言侧脚本 | `scripts/{check.cmd,check.ps1,bench.ps1,measure.ps1,boot-m3.ps1,vf_exp.ps1,vf_exp2.ps1}` | 目录列举 | L2 ✅ |
| 语言侧基准 | 22 对 `bench/*.man`+`*.c`，基线 `bench/baseline/windows-amd64.json` | 目录列举；语言 15 章 §4.5 | L2 ✅ |
| Windows arm64 / Linux aarch64 上的 `lanc` 实测 | ⬜ 无证据 | 无对应基线 JSON、无 CI | L3 ⚠️ |

> **口径纪律**：上表 ✅/🟡 只按 `status/manifest.json` + 语言 14/21 章（校准日 2026-12-14），⬜ 项不得写成"已有"。
> 检测通道 `lanc --version --json` / `lanc env --json` 已存在，但 **GAP-16：CLI 对未知 flag/target 无校验**——检测设计
> **不得**用"退出码 0"证明参数/版本合法，必须按输出字段自校验，并与编辑器内置 target 白名单对账（§4.2）。

---

## 3. 规范正文

### 3.1 Host 矩阵与支持边界

| Host | 支持级别 | 交付批次 | 设计约束（对代码的硬要求） |
|---|---|---|---|
| **Windows x86_64** | ✅ 主平台 | E0 起（全 Man；Gate-L 后） | 主验收平台；per-user 安装；`.exe` 后缀；`\` 与 `/` 都要吃 |
| **Linux x86_64** | ✅ 主平台 | E0 起（全 Man） | X11 与 Wayland **各至少一套**验收；FHS 布局 |
| **Windows arm64** | 🟡 后续（第二批） | E5 之后（目标） | 从 day1 起**不得有 x64-only 假设**：无指针宽度硬编码、无 `%ProgramFiles(x86)%`、无 x64 专用汇编 |
| **Linux aarch64** | 🟡 后续（第二批） | E5 之后（目标） | 同上；另加 musl/glibc、页大小（4K/16K/64K）假设检查 |
| **macOS** | ⛔ 不做 | — | 不写 `.dmg`/`.pkg`，不写 `/Applications`；源码里不出现 `target_os = "macos"` 分支 |
| **FreeBSD / 其他 Unix** | ⛔ 不做 | — | 不承诺；不为它做条件编译（避免"假可移植"） |
| **Android / iOS 编辑器** | ⛔ 不做 | — | 只做 Android `.so` **target 构建**（调 `lanc`），不做 Android host（源文档 §3、§11.6） |

**边界规则**：

1. **Host ≠ Target**。编辑器只跑 Windows/Linux host；riscv/thumb/wasm/Android 是**编译目标**，由 `lanc` 负责，编辑器只传 `--target`。
2. **"后续"不等于"可以写死"**。arm64 批次晚，但从第一个 commit 起就用统一的"指针宽度/路径/行尾"抽象；
   禁止出现"先在 x64 写死，以后再说"的临时代码（这类代码在 E5 重写时 100% 会漏）。
3. **不做平台 = 不做条件编译**。macOS/FreeBSD 不写 `cfg` 分支、不写占位实现；需要时再立项。
4. **无 WebView / 无 Tauri 产品路径**：Tauri/WebView 壳（B 期）已由 D72 取消，**只作历史记录**；
   E0 起全部用 Man + `man-ui`，发布包内不出现 WebView2/WebKitGTK 依赖。`bootstrap/` 只做 mock/probe/夹具，
   E5 终态为空；不要保留"兼容 WebView 的平台层接口"。

### 3.2 双平台强制项清单（`XP-01..XP-12`）

> 编号说明：`XP-##` = 跨平台强制项（Cross-Platform mandatory），`PD-##` = 差异项（Platform Difference），
> 均为**本章局部编号**，不占用 README §3 的全局号段（`ET-*` 例外，见 §7.1 的验收映射）。
> 判定规则：**任何一条 `XP-*` 不满足，该版本不得声称"支持双平台"**；`XP` 项没有"部分通过"。

| # | 强制项 | 判定（可自动/可复现） | 违反后果 |
|---|---|---|---|
| **XP-01** | 两平台都能**启动到可编辑状态**（无控制台窗口泄漏、无缺 DLL/`.so`） | 干净机双击/`./man-ide` 起来，5 秒内出窗口 | 安装包等于废 |
| **XP-02** | 两平台都能**打开 `.man` 文件**（命令行参数、文件关联、拖放三条路径至少两条） | 三条路径逐条试 | 用户第一动作失败 |
| **XP-03** | 两平台都能**发现 `lanc`**（PATH / `MAN_HOME` / 同目录）并显示版本 | 见 §3.3 `PD-09`；三种布局各测一次 | 编辑器变纯文本编辑器 |
| **XP-04** | 两平台都能**跑通 LSP 闭环**（initialize → didOpen → publishDiagnostics → 定位到行） | 打开带 `E-TYPE-MISMATCH` 的样例，Problems 出现并可跳转 | 核心价值不成立 |
| **XP-05** | 两平台都能**编辑并保存**：换行、BOM、行尾空白**不被静默改写** | 保存后 `git diff` 为空（对已提交样例） | 数据损坏（P0） |
| **XP-06** | 两平台都能**构建**（调 `lanc` 子进程；参数数组传递，不经 shell） | 一键 Build 出产物；路径含空格/中文/Unicode 仍成功 | 构建不可用 |
| **XP-07** | 两平台都能**卸载干净**：安装目录、PATH/环境变量、文件关联、缓存（可选保留）都清理 | 卸载后重装=全新状态；见 16 章验收（**D61 目标；GAP-12 未关闭 → 零残留按 waiver，见 16 章 §3.3.5**） | 脏升级 |
| **XP-08** | **无硬编码路径/快捷键/换行**：源码级可检查（§3.5 禁用清单） | `cargo xtask lint-platform` / `man-ide lint` 零命中 | 移植债 |
| **XP-09** | **无平台专用 UI 分支**：差异只在适配层接口之内；UI 层不出现 `cfg`/`os` 判断 | 代码审查 + lint | HC-03 破坏 |
| **XP-10** | **文件监听可用**（Win: `ReadDirectoryChangesW` 封装；Linux: inotify），事件去抖后可刷新项目树/索引 | 外部创建/改名/删除文件，1s 内刷新（**⬜ 依赖 GAP-20 + `MU-REQ-WATCH`：`fs.watch` 不在 24 章最小 API；线程依赖 GAP-03**） | 索引陈旧 |
| **XP-11** | **单实例 + 文件关联**：第二次打开文件复用已有实例；`.man` 双击直达 | 连开 3 个文件只 1 进程 | 多实例抢锁 |
| **XP-12** | **无障碍基础项**：键盘可完成全部核心操作；高对比/大字号不破版；屏幕阅读器能读到焦点控件名 | §3.3 `PD-19` | 不可用（合规） |

> **两平台"同等"的定义**：同一功能在两平台**都能做到**，且**验收脚本同源**（同一份 `ET-*` 在两平台各跑一遍）。
> 允许**实现方式**不同（`ReadDirectoryChangesW` vs inotify），**不允许行为**不同（一个能刷新、一个不刷新）。

### 3.3 逐项差异（`PD-01..PD-22`）

> 每一项**必须**填满五个字段：**Windows 行为 / Linux 行为 / 检测 / 适配 / 测试**。
> 缺任一字段 = 该项未设计。所有"适配"最终落到 §3.4 的接口方法上；所有"测试"落到 §7.1 的 `ET-15-*`。

#### 3.3.1 路径与文件系统（`PD-01..PD-06`）

| # | 差异点 | Windows 行为 | Linux 行为 |
|---|---|---|---|
| **PD-01** | 路径形状 | 盘符 `C:\`、`\` 分隔、可含空格/中文；驱动器相对路径 `C:foo`（**危险**：相对当前目录） | 绝对路径单根 `/`、`/` 分隔；无盘符 |
| **PD-02** | UNC / 网络路径 | `\\server\share\x`；`\\?\C:\very\long` 长路径前缀；`\\?\UNC\...` | 无 UNC；网络路径就是挂载点（`/mnt/share`）；`//server/share` 也可能出现（SMB 挂载） |
| **PD-03** | 大小写 | **不敏感**（默认），但保留大小写；`A.man` 与 `a.man` 视为同一文件 | **敏感**；`A.man` 与 `a.man` 是两个文件 |
| **PD-04** | 路径长度 | 传统 260（`MAX_PATH`）；`\\?\` 前缀可到 32767；需 manifest 声明 `longPathAware` | 单段 255 字节、整路径 4096（`PATH_MAX`） |
| **PD-05** | 符号链接 / 联接点 | 符号链接需开发者模式/管理员；`mklink /J` 是 junction（不需权限） | 普通权限即可 `ln -s`；`/proc` 下有魔法链接 |
| **PD-06** | 路径分隔与保留名 | `\` 与 `/` 都被接受（多数 API）；保留名 `CON/PRN/AUX/NUL/COM1…` 及结尾 `.`/空格 被静默裁剪 | 只认 `/`；`\` 是**合法文件名字符**；无保留名 |

| # | 检测 | 适配 | 测试 |
|---|---|---|---|
| **PD-01** | 不检测"是什么平台"，检测**路径能力**：是否有根、分隔符是什么 | 平台层只暴露 `Path` 值类型 + `join/normalize/display` 方法；**业务代码不拼字符串**；显示用"本地可读形式"，比较/存储用规范化形式 | `ET-15-01`：同一工程在 `C:\a b\项目` 与 `/home/u/项目` 下打开、构建、定位诊断；`ET-15-02`：路径含空格/中文/emoji |
| **PD-02** | `path.kind` 返回 `Local \| Unc \| Network` | UNC 一律当 `Network`：**默认不自动索引、不自动构建**（网络路径慢且不可信，见 19 章）；`\\?\` 前缀在传给 `lanc` 前**去掉并转成普通绝对路径**（子进程不认前缀） | `ET-15-03`：`\\localhost\share\p` 打开只读模式提示；`ET-15-04`：超长路径（>260）打开并保存 |
| **PD-03** | 不假设；打开文件时向平台层问"这两个路径是否同一文件"（`same_file` = dev+ino / file id+volume） | 索引/去重/最近文件**一律用 `same_file` 或文件 ID**，不用字符串比较；大小写不敏感平台额外存"原始大小写"用于显示 | `ET-15-05`：Linux 上同时打开 `A.man`/`a.man` 得到 2 个 tab；Windows 上得到 1 个（合并） |
| **PD-04** | 无检测（不能提前知道用户会打开多长） | Windows manifest `longPathAware=true`；所有路径 API 走 `\\?\` 变体（内部），仅在**展示**时去掉；Linux 不截断、不假设 260 | `ET-15-04`：嵌套 40 层目录下的 `.man` 可打开/保存/构建 |
| **PD-05** | 打开时 `lstat`/`GetFileAttributes` 判断链接 | 默认**不跟随**目录符号链接进索引（可配置）；跟随文件符号链接但**记住真实路径**（保存写真实路径，见 19 章逃逸防护） | `ET-15-06`：项目内 `ln -s /etc` 不被索引；`ET-15-07`：`mklink /J` 指向的源目录可编辑 |
| **PD-06** | 保存前做"合法性校验"（保留名/结尾点/空格） | 保存到非法名**必须明确报错**（`E-FS-BAD-NAME`），不许静默裁剪；`\` 在 Linux 上按普通字符处理 | `ET-15-08`：`CON.man` / `x. ` 保存被拒并提示 |

**统一规则（路径）**：

1. **内部只有一种路径表示**：平台层 `Path`（规范化绝对路径 + 平台标识），业务层不出现字符串拼接、不出现 `\\` 字面量、不出现 `C:` 字面量。
2. **写给子进程的路径必须是宿主可执行的绝对路径**，且**不经过 shell**（`Command` 参数数组，见 `PD-10`）。
3. **显示路径可以用"用户友好"形式**（`~\proj`、盘符大写），但**日志/缓存/索引的键一律用规范化形式**（否则同一文件两套键）。
4. **不做"最长前缀猜测"**：`starts_with` 判断必须按路径组件比较（`C:\ab` 不是 `C:\a\b` 的前缀）。

#### 3.3.2 文本、换行与编码（`PD-07..PD-09`）

| # | 差异点 | Windows 行为 | Linux 行为 |
|---|---|---|---|
| **PD-07** | 换行 | 传统 CRLF；VS/记事本可写 BOM+CRLF；`git` 默认 `core.autocrlf` 可能来回改 | LF；CRLF 文件能存在（编辑器要保留） |
| **PD-08** | 编码/BOM | 系统 ANSI 代码页（中文机器常 936/GBK）**不是 UTF-8**；UTF-8 BOM 常见 | 一般 UTF-8，无 BOM；`LANG`/`LC_ALL` 决定终端与文件名编码 |
| **PD-09** | Unicode 宽度/列 | 平台文本框按 UTF-16 计列 | 终端/工具按**字节**或**显示宽度**计列；CJK 双宽 |

| # | 检测 | 适配 | 测试 |
|---|---|---|---|
| **PD-07** | 打开时统计前 N 行（建议 64KB 内）：纯 CRLF / 纯 LF / 混合 | **保留原文件的换行**（不动）；新建文件用**平台默认**（Win CRLF，Linux LF）但在设置里可覆盖；混合文件**不自动统一**，状态栏显示"混合"并提供显式"统一为…"命令 | `ET-15-09`：CRLF 文件保存后逐字节不变；`ET-15-10`：LF 文件在 Windows 保存后仍 LF；`ET-15-11`：混合文件状态栏提示且保存不改变 |
| **PD-08** | 字节级嗅探：BOM（UTF-8/UTF-16LE/BE）、UTF-8 合法性、回退到"平台默认编码需用户确认" | **默认输出 UTF-8（不带 BOM）**；打开带 BOM 的文件**保留 BOM**（语言侧已支持 BOM，见语言 04 章）；非 UTF-8 文件**明确提示**"该编码可能被改写"并要求确认，禁止静默按 GBK 解码后存成 UTF-8 | `ET-15-12`：BOM+CRLF 文件往返一致；`ET-15-13`：GBK 文件打开时弹编码确认（默认不改写） |
| **PD-09** | 不检测；由"显示宽度"计算器统一提供 | 文本引擎内部用 **UTF-8 字节 + 字符簇**双视图；**对外列号一律 UTF-16**（对齐 LSP 契约：语言侧 JSON 诊断是 0 基行 + UTF-16 列，见语言 21 章 §2.5），终端面板另算显示宽度 | `ET-15-14`：含 emoji/组合字符/CJK 的文档，Problems 跳转列号与 LSP 一致；`ET-15-15`：终端里 CJK 不错位 |

**统一规则（文本）**：

1. **默认编码** = UTF-8（无 BOM），这是唯一"新文件"写法；**既有文件永不静默改编码/换行/BOM**（这是 P0，见 19 章威胁表）。
2. **列号**：编辑器对外（LSP/DAP/Problems/跳转）用 **0 基行 + UTF-16 列**；对内（渲染、光标）用字符簇；**两种列号的转换只允许在一个模块里**（避免"差一列"满天飞）。
3. **不做"系统编码"假设**：Windows 也不假设 ANSI；检测不到就 UTF-8 + 明确提示。

#### 3.3.3 进程、环境与终端（`PD-10..PD-13`）

| # | 差异点 | Windows 行为 | Linux 行为 |
|---|---|---|---|
| **PD-10** | 可执行文件查找 | 只认 `.exe`（`PATHEXT`）；PATH 用 `;` 分隔；`CreateProcess` 也搜**当前目录**（危险）；`where lanc` | 只认可执行位；PATH 用 `:` 分隔；**不搜当前目录**（除非显式 `./`）；`command -v lanc` |
| **PD-11** | 子进程终止与退出码 | 无 POSIX 信号：`TerminateProcess` 是硬杀；控制台进程组靠 `CREATE_NEW_PROCESS_GROUP` + `GenerateConsoleCtrlEvent`；退出码是 32 位（可为负/大数） | `SIGTERM` 可捕获，`SIGKILL` 不可；进程组 `kill(-pgid)`；退出码 8 位（0–255），被信号杀死时 `128+sig` |
| **PD-12** | 终端/Shell | 默认 `cmd.exe` 或 `PowerShell`（`ComSpec`/`pwsh`）；无 PTY → 用 **ConPTY**（Win10 1809+）；ANSI 需 VT 启用 | 默认 shell 由 `$SHELL` 决定（bash/zsh/fish，**不假设 `sh`**）；PTY 是 `openpty`/`posix_openpt`；ANSI 天然支持 |
| **PD-13** | 环境变量 | 名**大小写不敏感**（`Path` == `PATH`，但显示可能不是 `PATH`）；`%VAR%` 展开；PATH 修改后需广播 `WM_SETTINGCHANGE` 才影响新进程 | 名**大小写敏感**；`$VAR`；PATH 由登录 shell 决定，GUI 启动可能**拿不到** shell 的 PATH（.desktop 启动常见坑） |

| # | 检测 | 适配 | 测试 |
|---|---|---|---|
| **PD-10** | 不检测平台名；按**候选列表 + 可执行性**探测（§4.2 的 `resolve_lanc`） | 候选顺序固定：① 设置里显式路径 ② `MAN_HOME\bin` ③ PATH（按分隔符切，逐项 `join(name + ext)`）④ 编辑器同目录。**Windows 明确不搜当前目录**（安全）；命中后做一次**可用性探测**（`--version --json`/`env --json` **已存在**，见 §4.2；`--check` 冒烟源作兜底）；**GAP-16：CLI 无参数校验，退出码 0 不能证明参数合法**，必须自校验输出字段 | `ET-15-16`：PATH 里放两个 `lanc` → 取第一个；`ET-15-17`：`MAN_HOME` 指向便携版 → 优先于 PATH；`ET-15-18`：都找不到 → 可行动错误（见 16 章 §4） |
| **PD-11** | 记录子进程 PID + 平台句柄（job object / pgid） | 启动即**入组**：Windows 用 Job Object（`KILL_ON_JOB_CLOSE`），Linux 用 `setsid` + pgid；停止流程 = **优雅请求**（LSP `shutdown` → 等 2s → 硬杀）；编辑器退出时**必须**杀掉所有子进程组（防孤儿 `lanc lsp`） | `ET-15-19`：强杀 LSP 后无残留进程（`Get-Process`/`ps` 断言）；`ET-15-20`：`lanc` 卡死 2s 后被硬杀且 UI 不冻结 |
| **PD-12** | 用户在设置里选 shell 类型；探测可用性（`pwsh`/`powershell`/`bash`/`zsh`/`fish`/`cmd`） | 内置终端 = **PTY 客户端**（ConPTY / `openpty`），不自己模拟终端；默认 shell 取**平台默认**但可配置；启动参数用"登录 shell"模式拿完整 PATH（Linux: `-l`）；**IME/复制粘贴/超链接**走 06 章终端组件 | `ET-15-21`：Windows 开 pwsh、Linux 开 zsh/fish，`lanc` 在终端里可执行；`ET-15-22`：终端里 `exit 300` → 显示截断后的退出码（与 `lanc --run` 口径一致，见语言 14 章 §3.1.2 ⚠️） |
| **PD-13** | 不读"全部环境变量"做推断；只读白名单（`PATH`/`MAN_HOME`/`MAN_STD`/`MAN_PKG_CACHE`/`HOME`/`USERPROFILE`/`LANG`/`LC_ALL`） | 传子进程时**显式构造环境**（白名单 + 继承必要项），不整包透传（防止把用户密钥传给插件/子进程，见 19 章）；PATH 追加而非覆盖；修改用户 PATH 只在安装器里做（16 章） | `ET-15-23`：启动 `lanc` 时环境里无 `AWS_*`/`TOKEN` 类变量；`ET-15-24`：GUI 启动（.desktop）也能找到 `lanc` |

**统一规则（进程）**：

1. **参数数组，不做 shell 字符串拼接**（防注入，见 19 章 `S-05`）。命令行展示可以拼字符串，执行必须走数组。
2. **无 `sh -c` 假设**：需要跑用户命令时，命令解释器**由配置决定**（默认平台 shell），并把"用户命令"作为一个参数传，不拼进命令行。
3. **退出码语义统一**：编辑器内部用 `i32` 保存；对外显示时 Windows 原样、Linux 用 `128+sig` 说明"被信号终止"；**不把两者混成一个数**。
4. **子进程必须可杀**：没有"后台跑着不管"的子进程；每个子进程都有归属（LSP/DAP/CLI/终端/插件），编辑器退出时按序关闭。

#### 3.3.4 显示、输入与 IME（`PD-14..PD-17`）

| # | 差异点 | Windows 行为 | Linux 行为 |
|---|---|---|---|
| **PD-14** | DPI / 缩放 | per-monitor DPI（96/120/144/192…），需 manifest 声明 `PerMonitorV2`；缩放改变时窗口收到 `WM_DPICHANGED` | X11：`Xft.dpi` / `Xft.dpi` 可为任意值，无统一事件；Wayland：`wl_output.scale`（整数）+ `fractional-scale-v1`（协议较新）；混排可 1.25/1.5 |
| **PD-15** | 字体与回退 | 系统字体 `Segoe UI`、等宽 `Consolas`/`Cascadia Mono`；CJK 回退 `Microsoft YaHei`；缺字回退链由 DirectWrite 管 | 无保证字体：`DejaVu Sans`/`Noto Sans`/`Source Code Pro`/`文泉驿`；CJK 可能**完全没装**；回退链要自己写（fontconfig 可帮忙但要容错） |
| **PD-16** | IME | IMM32/TSF；组合期在窗口内绘制候选；`WM_IME_*` 消息；TSF 可提供"组合中"状态 | fcitx5 / ibus；通过 `text-input-v3`（Wayland）或 `XIM`/`ibus`（X11）；候选窗可能在独立窗口；**无统一"组合中"回调**，要靠 `preedit` 事件 |
| **PD-17** | 键盘布局/修饰键 | `Ctrl`；`AltGr` = `Ctrl+Alt`（**会与快捷键冲突**）；无 `Super` 作为主修饰；布局影响字符键（AZERTY/QWERTZ） | `Ctrl`/`Alt`/`Super`；`AltGr` 是独立 keysym（`ISO_Level3_Shift`）；布局由 `setxkbmap`/Wayland 决定 |

| # | 检测 | 适配 | 测试 |
|---|---|---|---|
| **PD-14** | 运行期读平台缩放因子 + 监听变化事件 | **所有尺寸用逻辑单位（dp）计算，渲染时乘缩放**；不缓存像素值；窗口跨屏 DPI 变化时重排（不做位图拉伸）；最小命中区 ≥ 24dp；行高与字号**分别**可配 | `ET-15-25`：100%/150%/200% 下布局不重叠、点击命中正确；`ET-15-26`：窗口拖到另一缩放屏后重绘正确 |
| **PD-15** | 启动时枚举可用字体；找不到配置字体时**降级并告知**（状态栏/设置页提示，不弹模态） | 字体族写成**候选链**（如 `"Cascadia Mono", "Consolas", "DejaVu Sans Mono", "Noto Sans Mono", monospace`）；CJK 单独一根回退链；**等宽保证**：编辑器正文测量用"最大字符宽度"判定，测不到等宽就退回 `monospace` 并提示 | `ET-15-27`：最小 Linux 容器（无 CJK 字体）里打开中文文件不崩、有提示；`ET-15-28`：字体缺失时行号列不错位 |
| **PD-16** | 平台层上报 `ime_active`、`preedit` 文本、候选区矩形 | **组合期（preedit 非空）不触发任何快捷键/补全/自动缩进**；候选窗跟随光标矩形（由平台层给坐标）；提交后一次性插入并记为**一个 undo 单元**；`Esc` 取消组合不插入 | `ET-15-29`：中文输入法组合期按 `Ctrl+S` 不保存、按 `Enter` 不断行；`ET-15-30`：提交后一次 `Ctrl+Z` 撤销整段 |
| **PD-17** | 平台层给"物理键 + 修饰键集合 + 是否 AltGr" | 快捷键匹配**优先用逻辑键 + 修饰集合**，并在设置里区分"物理位置"与"字符"；`AltGr` 组合**不作为快捷键**（避免吃掉 `@`/`{`）；Windows 上 `Ctrl+Alt+X` 与 `AltGr+X` 视为同一事件并**要求用户确认**；不提供 `Cmd` | `ET-15-31`：AZERTY 布局下 `Ctrl+S` 仍保存；`ET-15-32`：`AltGr+E`（€）能输入且不触发命令 |

#### 3.3.5 系统集成：剪贴板、权限、单实例、locale、无障碍（`PD-18..PD-22`）

| # | 差异点 | Windows 行为 | Linux 行为 |
|---|---|---|---|
| **PD-18** | 剪贴板/拖放 | `CF_UNICODETEXT`（无 `\n` 保证，常见 CRLF）；`CF_HTML` 富文本；拖放走 OLE `IDropTarget`/`DoDragDrop`，路径用 `CF_HDROP` | `text/plain;charset=utf-8`（通常 LF）；`text/html`；拖放走 XDND（X11）/ `wl_data_device`（Wayland），路径用 `text/uri-list`；**Wayland 下跨应用读剪贴板需焦点/授权** |
| **PD-19** | 权限与可执行 | UAC/ACL；`Program Files` 下写文件需提权；**SmartScreen** 拦未签名安装包；Zone.Identifier（"来自网络"标记）可能触发拦截 | POSIX 权限位；可执行位是"能不能跑"；`noexec` 挂载（如 `/tmp`）；AppArmor/SELinux 可能拦；`chmod` 语义 |
| **PD-20** | 单实例与文件关联 | 命名 Mutex + 本地 socket/named pipe 转发；注册表 `HKCU\Software\Classes`（per-user，免管理员）；`SHChangeNotify` 刷新 | `flock` + Unix domain socket（`$XDG_RUNTIME_DIR`）；`.desktop` + `MimeType=` + `update-mime-database`/`update-desktop-database`；per-user `~/.local/share/applications` |
| **PD-21** | 时区/locale | 时区 ID 是 Windows 名（`China Standard Time`）；`LANG` 可能不存在；数字/日期格式随区域设置 | IANA 名（`Asia/Shanghai`）；`LANG`/`LC_*`；`C.UTF-8` 与 `en_US.UTF-8` 都可能 |
| **PD-22** | 无障碍 API | UI Automation（UIA）/MSAA；高对比模式 `SystemParametersInfo`；屏幕阅读器 Narwhal/NVDA | AT-SPI2（`org.a11y.atspi`）；需 `GTK_MODULES`/`at-spi-bus`；Wayland 下依赖桌面环境 |

| # | 检测 | 适配 | 测试 |
|---|---|---|---|
| **PD-18** | 平台层统一 MIME 化：`clipboard.read() -> {text, html?, files?}` | **粘贴时换行归一化到文档换行**（但不改文档其他部分）；复制时给"文档换行"的纯文本 + 可选 HTML；**拖放只在"文件/文件夹"上做打开/导入**，不做"拖文本进编辑器"以外的花活；Wayland 剪贴板失败（无焦点）**静默降级并提示一次** | `ET-15-33`：从记事本/gedit 粘贴多行文本，行尾与文档一致；`ET-15-34`：拖 3 个文件进窗口 → 开 3 个 tab |
| **PD-19** | 安装/首次运行时读安装路径可写性、可执行位、是否被标记 | **per-user 安装**（16 章）；配置/缓存写用户目录（`%LOCALAPPDATA%` / `$XDG_*`），**永不写安装目录**；**1.0 不签名（D48）→ 完整性校验（SHA256/manifest）+ 未签名提示**（16 章 §3.5.1）；Linux 提供 `chmod +x` 后的 tar 包与包管理器两条路 | `ET-15-35`：非管理员账户安装/运行/卸载全通；`ET-15-36`：`noexec` 挂载的 `/tmp` 里解压 tar 包会给出明确提示 |
| **PD-20** | 启动时尝试获取"单实例锁"；拿到=主实例，拿不到=把参数转发给主实例 | 锁 + IPC 都封装在平台层；**转发失败要降级**为"新开实例"而不是直接退出（否则用户点不开文件）；文件关联注册只写 per-user；`--new-instance` 强制多开 | `ET-15-37`：连续双击 3 个 `.man` 只有 1 进程 3 tab；`ET-15-38`：主实例已退出时锁残留 → 自动清理 |
| **PD-21** | 不检测"时区名"，只用**绝对时间 + 本地格式化** | 内部时间一律 UTC 时间戳；显示用系统本地化；**排序/日志用 ISO-8601 带偏移**；数字/日期格式走 `man-ui` 的 locale 表；不假设 12/24 小时制 | `ET-15-39`：`TZ=Asia/Shanghai` 与 `TZ=UTC` 下日志时间戳可对齐；`ET-15-40`：改为 `de_DE` 后日期显示变化但功能不变 |
| **PD-22** | 平台层暴露 `a11y.available` + 控件角色/名字注入点 | 控件树在 `man-ui` 里带 `role`/`name`/`value`；编辑器只**填语义**（"编辑器正文"、"第 3 行"、"问题列表"）；高对比模式下不覆盖系统色（主题降级为"系统色"）；键盘可达性见 `XP-12` | `ET-15-41`：NVDA/Orca 能读出焦点控件名；`ET-15-42`：高对比模式下正文与选中态仍可辨 |

**统一规则（系统集成）**：

1. **集成点全部在平台层**：剪贴板/拖放/单实例/文件关联/无障碍都只有一个接口，业务层不知道 OS。
2. **权限最小化**：不请求管理员/root；不写系统目录；不注册全局钩子（键盘钩子一律不做，见 19 章）。
3. **降级可见**：任何平台能力缺失（无 Wayland 剪贴板、无 AT-SPI、无字体）都必须**在 UI 里说一次**，不静默。

### 3.4 平台适配层设计

#### 3.4.1 分层与边界

```text
编辑器核心（Man，E0 起全部）：文本 / 索引 / 项目 / LSP·DAP·CLI 客户端 / UI
        │ 只依赖 PAL 接口（业务层无 OS 判断）
PAL（Platform Abstraction Layer）
        接口层：man-ide/pal/api/*（纯 Man，无实现）
        实现层：pal/win/*  pal/linux/*（各一套，Man）
        │ 系统调用 / man-ui host backend
OS：Win32 / Linux（X11、Wayland）
```

**铁律**：

1. **接口层不含实现**（只有签名/类型/错误码）；**实现层不写业务逻辑**（只做系统调用与数据转换）。
2. 业务层**不允许** `if is_windows()`：需要的差异必须**先抽象成接口方法**，否则说明抽象没设计好。
3. `man-ui` 的 host backend 负责窗口/输入/渲染/DPI/字体/IME 的**底层**部分；PAL 负责**编辑器特有的**系统集成
   （找 `lanc`、进程、文件监听、剪贴板文本、单实例、文件关联、通知、回收站）。两者边界写在 06 章，本章只给 PAL。

#### 3.4.2 PAL 接口（目标形态，⬜）

> 语言无关伪签名，用于固定**语义**；E0 起用 Man 实现；`bootstrap/` 只做 mock/probe，**不实现 PAL 产品路径**。错误一律用 `Result`，不抛异常。**依赖锚点**：host std 六类最小 API 全部 ⬜（GAP-20，语言 24 章 §4.3）。

```text
interface Pal {
  // 路径与文件
  fn cwd() -> Path
  fn home() -> Path
  fn temp_dir() -> Path
  fn path_join(base: Path, child: str) -> Path
  fn path_normalize(p: Path) -> Path          // 绝对化 + 去 . / .. + 统一分隔符
  fn path_display(p: Path) -> str             // 用户可读（可含 ~ / 盘符）
  fn path_kind(p: Path) -> Local | Unc | Network
  fn same_file(a: Path, b: Path) -> bool
  fn file_stat(p: Path) -> { size, mtime, is_dir, is_symlink, executable }
  fn read_file(p: Path) -> bytes              // 只读、无 BOM 处理（BOM 归文本层）
  fn write_file_atomic(p: Path, b: bytes) -> Result<(), FsError>   // 临时文件 + rename
  fn create_dir_all(p: Path) -> Result<(), FsError>
  fn remove_file(p: Path) -> Result<(), FsError>
  fn watch(paths: [Path], cb: (WatchEvent) -> ()) -> Watcher   // ⬜ 24 章最小 API 不含（MU-REQ-WATCH，GAP-20 邻项）；见 PD-* 监听项

  // 进程
  fn resolve_lanc(hint: Option<Path>) -> Result<LancPath, NotFound>
  fn spawn(argv: [str], opts: SpawnOpts) -> Result<Child, SpawnError>
  fn kill_tree(child: Child, grace_ms: u32) -> ()
  fn exec_capture(argv: [str], timeout_ms: u32) -> Result<{ code, stdout, stderr }, SpawnError>

  // 环境
  fn env_get(name: str) -> Option<str>        // Windows 大小写不敏感
  fn env_set_user(name: str, value: str) -> Result<(), PermError>  // 仅安装器
  fn locale() -> { lang, region, tz_utc_offset_min }
  fn now_utc() -> Timestamp

  // 系统集成
  fn clipboard_read() -> Clipboard
  fn clipboard_write(c: Clipboard) -> Result<(), ClipError>
  fn single_instance_acquire(id: str) -> Acquired | Existing(ipc)
  fn register_file_association(ext: [str], app: Path) -> Result<(), AssocError>
  fn notify(title: str, body: str) -> Result<(), NotifyError>
  fn trash(p: Path) -> Result<(), FsError>    // 回收站，不直接删

  // 能力探测（不返回 OS 名，返回能力）
  fn caps() -> { long_path, symlink, watch_native, ime, a11y, wayland, fractional_scale }
}
```

**为什么用 `caps()` 而不是 `os()`**：业务层要判断的是"能不能长路径/有没有原生监听"，不是"是不是 Windows"。
拿 OS 名做判断会让 arm64/未来平台全部返工（`XP-08`）。

#### 3.4.3 两套 backend 的差异点清单

| 接口/能力 | Windows backend | Linux backend | 一致性要求 |
|---|---|---|---|
| `write_file_atomic` | 临时文件 + `MoveFileEx(REPLACE_EXISTING)`；注意杀软锁文件 | 临时文件 + `rename(2)`（同目录内原子）；保留权限位/属主 | **都返回"要么旧文件、要么新文件"**，不许半截文件 |
| `watch` | `ReadDirectoryChangesW` 递归 + 溢出处理（缓冲区满会丢事件） | inotify：每目录一个 wd，**不递归**，需自己 walk 并处理 `IN_MOVED_FROM/TO` 配对 | 对外都是"路径 + 变更类型 + 去抖 100–300ms"，**保序、可合并、可丢（丢时全量重扫）** |
| `resolve_lanc` | 加 `.exe`；PATH 用 `;`；不搜 cwd | 查可执行位；PATH 用 `:`；不搜 cwd（除非 `./`） | 同一候选顺序（§4.2） |
| `kill_tree` | Job Object | `setsid` + `kill(-pgid)` | 优雅窗口 2s 一致 |
| `clipboard_*` | `CF_UNICODETEXT`/`CF_HDROP` | `text/plain;charset=utf-8`/`text/uri-list` | 对外统一 MIME 结构 |
| `single_instance_*` | named mutex + named pipe | `flock` + UDS（`$XDG_RUNTIME_DIR`） | 语义：**第二个实例转发参数后退出**，转发失败则独立启动 |
| `register_file_association` | HKCU 注册表 | `.desktop` + MIME XML + 两个 `update-*` 命令 | 只写 per-user；卸载可完全回滚（16 章） |
| `notify` | `ToastNotification`/托盘气泡 | `org.freedesktop.Notifications`（可能不存在） | 不存在时降级为应用内通知中心 |
| `trash` | `IFileOperation`/`SHFileOperation` | `gio trash` / `XDG_DATA_HOME/Trash` 规范 | 删除默认进回收站，`Shift+Delete` 才真删（且要确认） |

#### 3.4.4 阶段边界（E0 起全 Man；`bootstrap/` 仅 mock/probe）

| 项 | `bootstrap/`（仅 mock/probe；Gate-E 检查） | E0 起（Man + `man-ui`） | 规则 |
|---|---|---|---|
| PAL 实现 | **不允许**（产品路径不得有 Rust） | `man-ide/pal/win/*.man`、`pal/linux/*.man` | 路线决定（D72/E0 全 Man）；`bootstrap/` 出现产品代码 = Gate-E 失败（24 章） |
| 窗口/输入/渲染 | 不提供 | `man-ui` host backend（依赖 GL-08/GAP-20） | 无 WebView/Tauri（B 期取消，仅历史） |
| 文件监听 | 仅 mock 事件夹具 | Man 封装 inotify/RDCW（⬜ 依赖 GAP-20 + `MU-REQ-WATCH` + GAP-03） | 事件模型（§3.4.3）先冻结 |
| 路径 | 仅 mock | Man 的 Path 类型 | 语义以 §3.3.1 规则为准，**不许**把 `std::path` 的 Windows 语义当规范（无 Rust 产品实现） |
| 进程 | 仅 fake `lanc`（18 章） | Man 子进程 API + Job/pgid | 参数数组、无 shell 的规则一致 |
| 二进制名 | 不产发布二进制 | `man-ide` / `man-ide.exe` | 安装器按最终名（16 章）；发布包无 Rust/TS/WebView 核心 |

> **历史**：Tauri/WebView 壳（B 期）已由 D72 取消，只作历史记录；**不得**再作为 E0–E4 的允许路径，也不再有"半 Man 半 bootstrap"阶段。
> **交付说明必须写清**：`src/` 全 Man、`bootstrap/` 仅 mock/probe/夹具/benchmark、发布包 Man-only；"哪些文件是 Man / 哪些是测试设施"以 05 章与 24 章为准。

> **文件监听细则（两平台共用，归入 `PD-10` 与 §3.4.3 的 `watch` 行）**：事件只是提示，收到后**再 stat 一次**；缓冲区/队列溢出（Win 缓冲满、inotify `IN_Q_OVERFLOW`）必须**丢弃增量、全量重扫**；
> 同一路径 300ms 内变更合并；编辑器自身写入带 origin 标记忽略回环；忽略 `.git/`/构建输出/缓存目录；不跟随根外链接；inotify wd 用尽降级"轮询 + 手动刷新"并提示。

### 3.5 "不写死 OS"的代码规则

#### 3.5.1 十条规则

| # | 规则 | 反例（禁止） | 正例 |
|---|---|---|---|
| R1 | **不出现路径字面量** | `"C:\\Users"`、`"/usr/lib"`、`"bin/lanc"` | `pal.path_join(pal.home(), "bin")` |
| R2 | **不出现分隔符判断** | `if p.contains("\\")`、`split('/')` | `pal.path_components(p)` |
| R3 | **不出现行尾字面量** | `"\r\n"` 硬编码 | `doc.default_eol`（来自检测/配置） |
| R4 | **不出现可执行名硬编码** | `"lanc.exe"` | `pal.resolve_lanc(...)`（内部按平台加扩展名） |
| R5 | **不出现 shell 字符串** | `"cmd /c " + cmd`、`"sh -c " + cmd` | `pal.spawn(argv_array)` |
| R6 | **不出现 OS 名判断** | `if os == "windows"`、`if cfg!(windows)`（业务层） | `if pal.caps().long_path`（能力判断，且只在 PAL 实现里） |
| R7 | **不出现修饰键字面量** | `"Ctrl+S"` 硬编码键名 | `keymap.command("file.save")`（映射表按平台生成） |
| R8 | **不出现编码假设** | `String::from_utf8_lossy` 后直接存 | 显式编码检测 + 用户确认（`PD-08`） |
| R9 | **不出现"默认字体名"** | `"Consolas"` | 字体候选链（`PD-15`） |
| R10 | **不出现平台分支的性能假设** | "Windows 上 60fps 就行" | 两平台同一 `EP-*` 指标与阈值（17 章） |

#### 3.5.2 可自动检查的禁用清单（`man-ide lint-platform`，⬜）

| 检查 | 匹配模式（示意） | 严重度 |
|---|---|---|
| `L-PATH-SEP` | 字符串里出现 `"\\\\"` 或 `"/"` 且不是 URL/正则/日志模板 | error |
| `L-DRIVE` | `[A-Za-z]:\\` 形态的字符串字面量 | error |
| `L-EXE` | `".exe"` 字面量（安装器/测试/文档除外） | error |
| `L-EOL` | `"\\r\\n"` / `"\\n"` 作为行尾写入 | error（读入判断允许） |
| `L-SHELL` | `sh -c`、`cmd /c`、`powershell -Command` 拼接 | error |
| `L-OSNAME` | `windows` / `linux` 作为**分支条件**（仅 PAL 实现目录白名单除外） | error |
| `L-FONT` | 字体族名单个值 | warn |
| `L-ADMIN` | `requireAdministrator`、`sudo` | error |

> 落地方式：E0 起用 Man 写的小工具；`bootstrap/` 仅允许一次性探针（不进产品）。两处都在 CI 里作为**必过步骤**（§6.3）。
> 白名单目录：`pal/win/`、`pal/linux/`、`tests/`、`docs/`。

---

## 4. 表格与接口

### 4.1 两平台差异速查（运维/QA 用）

| 场景 | Windows 命令 | Linux 命令 | 期望一致的结果 |
|---|---|---|---|
| 找 `lanc` | `where lanc` | `command -v lanc` | 编辑器里 `lanc: <path> <ver>` 一致 |
| 看进程 | `Get-Process man-ide,lanc` | `ps -ef \| grep -E 'man-ide\|lanc'` | 无孤儿进程 |
| 配置文件 | `%LOCALAPPDATA%\ManIDE\` | `$XDG_CONFIG_HOME/man-ide/`（默认 `~/.config/man-ide/`） | 同 schema |
| 日志 | `%LOCALAPPDATA%\ManIDE\logs\` | `$XDG_STATE_HOME/man-ide/logs/` | 同格式、可脱敏（19 章） |

**双写法（本章所有命令给两种）**：

```powershell
# PowerShell（Windows）
$lanc = (Get-Command lanc -ErrorAction SilentlyContinue).Source
if (-not $lanc) { $lanc = Join-Path $env:MAN_HOME 'bin\lanc.exe' }
& $lanc --check .\samples\broken.man; "EXIT=$LASTEXITCODE"
```

```bash
# bash（Linux）
lanc=$(command -v lanc || echo "${MAN_HOME:-$HOME/.local/share/man}/bin/lanc")
"$lanc" --check ./samples/broken.man; echo "EXIT=$?"
```

### 4.2 `resolve_lanc` 算法（两平台同源，⬜）

```text
resolve_lanc(hint):
  1. hint（用户显式设置）非空：
       a. 若是文件 → 可执行性检查 → 通过则返回；不通过 → E-LANC-NOT-EXEC + 不继续猜
  2. 环境变量 MAN_HOME：
       join(MAN_HOME, "bin", exe_name)    // exe_name = "lanc.exe" | "lanc"
  3. PATH 逐项：split(PATH, sep) → join(dir, exe_name) → 第一个可执行的
  4. 编辑器自身目录旁：dir_of(self) / "lanc(.exe)"、dir_of(self)/../bin/lanc(.exe)
  5. 都失败 → E-LANC-NOT-FOUND（可行动：给安装指引，见 16 章 §3.4.4）
  6. 命中后**探测**：优先 `--version --json`（✅ 已实现，字段以语言 14 章为准）→ `env --json` → 退化 `--check <内置冒烟源>`
       - 探测成功但版本不匹配 → 记 warning，**不静默换**（源文档 §11.4）
       - **GAP-16**：CLI 对未知 flag/`--target bogus` 静默接受；**不得**用退出码 0 证明参数/版本合法，必须按输出字段自校验
       - 探测超时（>5s）→ E-LANC-TIMEOUT，仍允许"仅编辑模式"启动
```

**禁止**：搜当前工作目录（Windows 的 `CreateProcess` 默认行为）、搜注册表 `App Paths`（无版本信息、不可控）、
从 `mans.toml` 猜编译器路径（那是语言侧 `lanc env` 的活）。

### 4.3 平台层错误码（编辑器自定义；全表进 18 章错误码清单）

`E-LANC-NOT-FOUND`（五步都找不到，给安装指引）/ `E-LANC-NOT-EXEC`（无 +x、权限）/ `E-LANC-TIMEOUT`（探测 >5s，仍可仅编辑）/
`E-FS-BAD-NAME`（保留名/结尾点）/ `E-FS-ENCODING`（非 UTF-8 未确认）/ `E-IME-UNAVAILABLE` / `E-WATCH-OVERFLOW`（改手动刷新）/ `E-CLIP-UNAVAILABLE`（Wayland 无焦点）。
每条都要"说缺什么 + 怎么补"，禁止只打印一行红字。

### 4.4 平台相关配置键（`settings.platform.*`，⬜）

`defaultEol`（`auto|lf|crlf`，只影响新文件；既有文件永按实际值）、`defaultEncoding`（`utf-8|utf-8-bom`）、`toolchain.lancPath`（覆盖 `resolve_lanc` 第 1 步）、
`shell`、`fontFamily`（候选链，`PD-15`）、`scale`（`auto`/显式）、`followSymlinks`（目录默认 false）、`watchIgnore`（默认 `.git/**`、`target/**`）。

### 4.5 目标目录结构（编辑器仓库，⬜）

```text
Man编辑器开发/
  AGENTS.md                 # 已存在（唯一现有文件）
  man-ide/                  # Man 源码（E0 起；全 Man）
    pal/api/*.man           # PAL 接口（无实现）
    pal/win/*.man           # Windows backend
    pal/linux/*.man         # Linux backend
    core/{text,index,project,protocol}/*.man
    ui/*.man
    main.man
  bootstrap/                # 仅 mock/probe/夹具/一次性 benchmark（无产品实现；E5 终态为空）
  tests/{unit,protocol,ui,e2e,mocks,fixtures}/
  docs/                     # 实现档案（非本设计目录）
  dist/                     # 安装器/打包脚本（16 章）
```

> 目录名以本章为准；01–14 章若给出不同布局，以"不破坏 `pal/api` 与 mock/probe 的分离、`src/` 全 Man"为裁决原则。

---

## 5. 实现落点（Man 目标模块，全部 ⬜）

> 编辑器仓库当前**无源码**，下表是"实现者应该新建什么"的清单，不是现状。每个模块给出**职责 / 依赖 / 对应差异项 / 验收项**。

| 模块（Man 目标路径） | 职责 | 对应差异项 | 验收 |
|---|---|---|---|
| `man-ide/pal/api/path.man` | Path 值类型、join/normalize/display/kind、`same_file` | `PD-01..PD-06` | `ET-15-01..08` |
| `man-ide/pal/api/fs.man` | stat/read/atomic write/mkdir/remove/trash | `PD-04`、`PD-06`、`PD-19` | `ET-15-04/08/35` |
| `man-ide/pal/api/text_io.man` | 编码/BOM/换行嗅探（**只嗅探不决策**，决策在文本层） | `PD-07`、`PD-08` | `ET-15-09..13` |
| `man-ide/pal/api/watch.man` | 监听接口、事件模型（保序/合并/丢则全扫）、去抖 | `PD-10`、`XP-10` | `ET-15-19`、`ET-15-43` |
| `man-ide/pal/api/process.man` | `resolve_lanc`、spawn（数组）、kill_tree、exec_capture、退出码映射 | `PD-10`、`PD-11` | `ET-15-16..20` |
| `man-ide/pal/api/env.man` | 白名单环境、PATH 解析、locale、time | `PD-13`、`PD-21` | `ET-15-23..24/39` |
| `man-ide/pal/api/integration.man` | 剪贴板、单实例、文件关联、通知、无障碍注入点 | `PD-18`、`PD-20`、`PD-22` | `ET-15-33..38/41` |
| `man-ide/pal/win/*.man` | Win32 实现（RDCW、Job Object、named pipe、HKCU、CF_*、IMM/TSF 由 man-ui 提供） | 全部 Win 列 | 两平台矩阵 |
| `man-ide/pal/linux/*.man` | Linux 实现（inotify、setsid、UDS/flock、.desktop、XDG、fcitx/ibus 由 man-ui 提供） | 全部 Linux 列 | 两平台矩阵 |
| `man-ide/core/text/encoding.man` | BOM/编码/换行的**决策**与"保存不改写"不变量 | `PD-07`、`PD-08` | `ET-15-09..13` |
| `man-ide/core/text/column.man` | UTF-16 列 ↔ 字符簇 ↔ 显示宽度（唯一转换点） | `PD-09` | `ET-15-14/15` |
| `man-ide/core/project/watch_service.man` | 监听 → 索引/项目树失效 → 重扫策略 | `XP-10` | `ET-15-43` |
| `man-ide/ui/terminal.man` | PTY 客户端、shell 探测、CJK 宽度 | `PD-12` | `ET-15-21/22` |
| `man-ide/tools/lint_platform.man` | §3.5.2 禁用清单检查 | `XP-08`、`XP-09` | CI 必过 |
| `tests/mocks/` + `bootstrap/`（仅 mock/probe） | 协议 mock、探针、夹具、一次性 benchmark；**无 PAL 产品实现** | — | Gate-E 检查：bootstrap 出现产品代码 = 失败 |

> 落地顺序（对应 20 章）：E0 `path`/`fs`/`process`/`text_io`/`lint_platform`（先把"不写死"钉住）→ E1 `watch`/`column`/`env`
> → E2 `kill_tree`/退出码/`terminal` → E3 `integration`（随安装包验收）→ E4 `a11y`/`caps()` 全量。

---

## 6. 验收

### 6.1 双平台验收矩阵（每格都要有记录，不允许"应该没问题"）

| # | 步骤 | 判定 | Windows x64 | Win arm64 | Linux x64 (X11) | Linux x64 (Wayland) | Linux aarch64 |
|---|---|---|---|---|---|---|---|
| 1 | **安装** | 免管理员/免 root；装完有开始菜单/desktop entry | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 2 | **启动** | <1s 到可编辑（冷启动口径见 17 章） | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 3 | **打开 `.man`** | 命令参数 / 文件关联 / 拖放三条路径 | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 4 | **`lanc` 检测** | 显示路径+版本；缺失时给可行动错误 | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 5 | **LSP 诊断** | `E-TYPE-MISMATCH` 出现、可跳转、列号正确（UTF-16） | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 6 | **编辑+保存** | 换行/BOM/编码不变；大文件不卡（17 章） | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 7 | **构建** | 调 `lanc` 出产物；路径含空格/中文成功 | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 8 | **终端** | 开 pwsh / bash / zsh / fish 各一次 | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 9 | **IME** | 中文输入组合期不触发命令 | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |
| 10 | **卸载** | 干净；重装=全新；配置按选项保留 | ⬜ | ⬜ | ⬜ | ⬜ | ⬜ |

**X11 + Wayland 规则**：两者**至少各一**通过第 1–8 步。Wayland 允许剪贴板/全局快捷键降级，但必须在应用内提示（`E-CLIP-UNAVAILABLE`）。
**arm64 规则**：第二批交付；第一版先把 x64 打绿，但 §3.5 的 lint 从第一个 commit 起生效（`XP-08`）。

### 6.2 验收项清单（`ET-15-*`，可执行）

| # | 测试 | 类型 | 断言 |
|---|---|---|---|
| `ET-15-01` | 空格/中文/emoji 路径打开+保存+构建 | 集成 | 无错误；内容逐字节一致 |
| `ET-15-02` | 同一工程从两个不同 cwd 打开 | 集成 | 显示路径不同、内部键相同（不重复索引） |
| `ET-15-03` | UNC 路径打开 | 集成 | 只读/受限模式提示，不自动构建 |
| `ET-15-04` | 超长路径（>260）打开保存 | 集成 | 成功；不截断 |
| `ET-15-05` | Linux 大小写两文件 / Windows 同名 | 集成 | tab 数分别为 2 / 1 |
| `ET-15-06` | 项目内符号链接指向 `/etc` | 单元 | 不被索引、不被监听 |
| `ET-15-07` | junction 指向源目录 | 集成 | 可编辑，保存写真实目录 |
| `ET-15-08` | 保留名/结尾点保存 | 单元 | `E-FS-BAD-NAME` |
| `ET-15-09` | CRLF 往返 | 单元 | 保存后逐字节一致 |
| `ET-15-10` | LF 在 Windows 保存 | 单元 | 仍 LF |
| `ET-15-11` | 混合换行 | 单元 | 状态栏"混合"，保存不改 |
| `ET-15-12` | BOM+CRLF 往返 | 单元 | 一致（语言侧支持 BOM，语言 04 章） |
| `ET-15-13` | GBK 文件打开 | 单元 | 编码确认；默认不改写 |
| `ET-15-14` | emoji/CJK/组合字符跳转列号 | 集成 | 与 LSP 一致（UTF-16） |
| `ET-15-15` | 终端 CJK 对齐 | UI | 不错位 |
| `ET-15-16` | PATH 两个 `lanc` | 单元 | 取第一个 |
| `ET-15-17` | `MAN_HOME` 优先 | 单元 | 优先于 PATH |
| `ET-15-18` | 无 `lanc` | 集成 | `E-LANC-NOT-FOUND` + 安装指引 |
| `ET-15-19` | 强杀 LSP | 集成 | 无残留进程；自动重启（04 章） |
| `ET-15-20` | `lanc` 卡死 2s | 集成 | 被硬杀，UI 不冻结 |
| `ET-15-21` | 四种 shell | 集成 | 都能启动并可执行 `lanc` |
| `ET-15-22` | 终止码显示 | 单元 | Windows 原样 / Linux `128+sig` |
| `ET-15-23` | 子进程环境白名单 | 单元 | 无密钥类变量 |
| `ET-15-24` | `.desktop` 启动 | 集成 | 能找到 `lanc` |
| `ET-15-25/26` | 缩放：100/150/200%、跨屏 DPI 变化 | UI | 无重叠、命中正确、正确重排 |
| `ET-15-27/28` | 字体：无 CJK 字体容器、缺字体 | UI | 不崩、有提示、行号对齐 |
| `ET-15-29/30` | IME：组合期按 `Ctrl+S`/`Enter`、提交后一次 undo | UI | 不保存/不断行/整段撤销 |
| `ET-15-31/32` | 键盘：AZERTY `Ctrl+S`、`AltGr+E`（€） | UI | 保存；输入 € 不触发命令 |
| `ET-15-33/34` | 剪贴板/拖放：跨应用粘贴多行、拖 3 个文件 | 集成/UI | 行尾与文档一致；3 个 tab |
| `ET-15-35` | 非管理员安装/运行/卸载 | E2E | 全通 |
| `ET-15-36` | `noexec` 挂载解压 | E2E | 明确提示 |
| `ET-15-37` | 连开 3 文件 | 集成 | 1 进程 3 tab |
| `ET-15-38` | 锁残留 | 集成 | 自动清理 |
| `ET-15-39/40` | 时区/locale：两时区日志、`de_DE` | 单元/UI | 可对齐；显示变、功能不变 |
| `ET-15-41/42` | 无障碍：NVDA/Orca 读控件名、高对比模式 | 手工/UI | 可读；正文/选中可辨 |
| `ET-15-43` | 监听溢出 | 集成 | 全量重扫 + 一次提示 |

### 6.3 CI 目标（⬜ 当前无 CI；编辑器仓库无源码、无 `.github`）

| Job | 环境 | 跑什么 | 阻断 |
|---|---|---|---|
| `win-x64` | `windows-latest` | 构建 → 单元/协议/UI 黄金 → `ET-15-01..43`（可在无安装步骤下跑） → `check` 包 | 必过 |
| `win-install` | Windows 干净 VM（16 章） | 安装→冒烟→卸载→升级 | 发布前必过 |
| `linux-x64-x11` | `ubuntu-latest` + `Xvfb` | 同上（X11） | 必过 |
| `linux-x64-wayland` | `ubuntu-latest` + `weston --headless`（或 `wlheadless`） | 同上（Wayland，允许剪贴板降级） | 必过（降级项需登记） |
| `linux-deb` | Debian 12 / Ubuntu 24.04 容器 | `dpkg -i` → 冒烟 → `dpkg -r` | 必过 |
| `linux-rpm` | Fedora 容器 | `rpm -i` → 冒烟 → 卸载 | 必过 |
| `linux-tar` | 任意容器 | 解压 → `install.sh --prefix` → 冒烟 → 卸载 | 必过 |
| `arm64`（第二批） | Windows arm64 runner / Linux arm64 runner | 构建 + 冒烟 | 批次门 |
| `lint-platform` | 所有 | §3.5.2 禁用清单 | 必过 |

> **诚实标注**：语言仓库有 `.github` workflows 文本但**未在 GitHub 实跑**（`status/manifest.json` `gates.ci`）；编辑器 CI 从零建；
> **不允许**把"本地跑过"写成"CI 绿"。

---

## 7. 已知限制与降级

| 限制 | 触发场景 | 降级行为 | 用户可见提示 |
|---|---|---|---|
| **无 `lanc`** | 未装工具链 / PATH 不对 | 仅编辑模式：语法高亮（静态词法）+ 文本编辑 + 文件树；**无诊断/构建/补全** | 状态栏红点 + 首次提示 + "安装指引"按钮 |
| **`lanc` 版本过旧/过新** | 版本不匹配 | 允许连接，标 warning；不可用的能力隐藏（能力探测，11 章） | "检测到 `lanc` x.y，编辑器期望 a.b（不会自动替换）" |
| **`lanc` 探测超时** | 网络盘上的 exe、杀软扫描 | 仅编辑模式，后台重试 | 一次 toast |
| **无 WebView（任何阶段正常）** | 老安装残留 | E0 起不依赖 WebView；Tauri 壳已取消（B 期历史）；安装器给"全新安装"路径 | 16 章升级说明 |
| **历史演示壳升级** | 从 E0–E4 Tauri 演示版升级（历史项） | 不再提供兼容层；安装器走全新安装 | 明确错误 |
| **字体缺失** | 最小 Linux 容器 | 回退 `monospace`，测量退化；行号仍对齐 | 设置页提示 |
| **无 CJK 字体** | 同上 | 中文显示豆腐块；不崩 | 提示装 `Noto Sans CJK` |
| **IME 不可用** | 无 fcitx/ibus；Wayland 无 text-input | 直接输入 ASCII，提示"输入法不可用" | 一次提示 |
| **剪贴板不可用** | Wayland 无焦点 | 粘贴为空并提示 | `E-CLIP-UNAVAILABLE` |
| **权限不足** | 只读目录/无 +x | 保存前检测，报错不丢内容（另存为） | 权限提示 |

**降级的通用规则**：

1. **降级必须可见**（提示一次 + 状态栏常驻标记），不许"悄悄少功能"。
2. **降级不损数据**：任何降级路径都不得改写用户文件（编码/换行/BOM 三不变量优先）。
3. **降级可恢复**：条件恢复后（装上 `lanc`、聚焦窗口）自动回到全功能，不需重启。

---

## 8. 状态

| 部分 | 状态 | 说明 |
|---|---|---|
| Host 矩阵与边界（§3.1） | 🟡 设计已定 | 目标；第二批 arm64 无实测 |
| 双平台强制项（§3.2） | 🟡 设计已定 | `XP-01..XP-12` 全部待实现 |
| 逐项差异（§3.3） | 🟡 设计已定 | 22 项五字段填满；无一项有实现 |
| PAL 接口（§3.4.2） | ⬜ 目标 | 只有伪签名；Man 版不存在（**不设 Rust 产品版**；bootstrap 仅 mock/probe） |
| 不写死规则 + lint（§3.5） | ⬜ 目标 | lint 工具未建 |
| 实现落点（§5） | ⬜ 目标 | 仓库无源码 |
| 双平台验收（§6.1/6.2） | ⬜ 目标 | 43 项全部未跑 |
| CI（§6.3） | ⬜ 无 | 编辑器无 CI；语言侧 workflows 文本存在但未实跑（status/manifest `gates.ci`） |
| 已知限制/降级（§7） | 🟡 设计已定 | 依赖 `lanc` 现状（`--version`/`env` 已实现；**GAP-16 无校验**，探测需自校验） |

**本章完成度结论**：设计层面可照着实现（接口/差异/验收都给全）；**实现层面 0%**，因为仓库还没有一行源码。
任何"双平台已支持"的说法在 Gate-E/E5 之前都不成立。

---

## 9. 开放问题（`EOQ-15-*`）

| # | 问题 | 影响 | 暂定处理 |
|---|---|---|---|
| `EOQ-15-01` | `resolve_lanc` 第 6 步用哪个版本通道？ | 检测可靠性 | 首选 `--version --json`（✅ 已实现，校准 2026-12-14），`env --json` 次之、`--check` 兜底；**GAP-16 未关闭前不得把退出码当合法性证据**（登记 21 章） |
| `EOQ-15-02` | Windows arm64 / Linux aarch64 何时进验收矩阵？ | 交付承诺 | 第二批；但 lint 与抽象从 day1 生效 |
| `EOQ-15-03` | Wayland 全局快捷键（若无 portal）是否算必需？ | 交互完整性 | 不算必需；降级并提示，登记 22 章 |
| `EOQ-15-04` | 是否支持 WSL 里的 `lanc`（Windows 编辑器 + Linux 工具链）？ | 开发体验 | 暂不支持；跨 OS 子进程会破坏路径/进程语义，明确写"不做" |
| `EOQ-15-05` | 网络盘（UNC/挂载）默认只读是否过严？ | 企业用户 | 默认只读 + 可显式信任（19 章工作区信任） |
| `EOQ-15-06` | 混合换行文件是否提供"一键统一"？ | 数据安全 | 提供命令但**默认不改**，且预览 diff |
| `EOQ-15-07` | `same_file` 在网络盘/子系统上不可靠时怎么办？ | 去重正确性 | 退化为"规范化路径字符串 + 大小写规则"，并提示 |
| `EOQ-15-08` | 终端是否要支持"远程 shell"（SSH）？ | 范围 | E4 后再议；与"远程开发"（19 章显式开启）绑定 |

---

## 10. 交叉引用

| 章 | 关系 |
|---|---|
| 01 定位/原则 | 平台边界与"不做 macOS"的产品口径 |
| 03 架构与进程模型 | PAL 在分层中的位置；子进程归属 |
| 04 协议隔离与 IPC | 子进程生命周期与 `kill_tree` 的调用方 |
| 05 Man 实现策略 | PAL 的 Man 编码规范、`bootstrap/` 仅 mock/probe 的边界 |
| 06 UI 与 man-ui | 窗口/输入/渲染/DPI/IME/字体由 `man-ui` host backend 提供，本章只给边界 |
| 08 文本编辑核心 | 编码/BOM/CRLF/UTF-16 列的**所有权**在文本层，本章只给平台事实 |
| 11 LSP 客户端 | 列号口径、诊断跳转、`lanc lsp` 启动 |
| 13 CLI/构建运行 | 子进程、退出码、终端 |
| 14 项目模型/文件系统/索引 | 监听、忽略规则、网络盘、符号链接 |
| **16 安装/发布/升级** | 本章 §6 的安装/卸载步骤由 16 章的产物与 doctor 落实 |
| **17 性能/质量门** | 两平台同一 `EP-*` 指标与阈值；跨平台可比性 |
| **18 测试策略** | `ET-15-*` 归入 18 章的四层测试；黄金截图的字体/DPI 稳定性 |
| **19 安全/隐私** | 路径逃逸、符号链接、UNC 信任、环境变量脱敏、无全局钩子 |
| 20 路线图 | E0–E5 与"第二批 arm64"的排期；E0 起全 Man |
| 21 语言契约 | GAP-16（CLI 无校验）登记；`lanc --version`/`env --json` 已实现 |
| 22 风险/OQ | `EOQ-15-*` 汇总裁决；GAP-03/12/20 映射 |
| 23 附录 | 平台差异速查、命令双写法、配置键 |
| 语言 24 章 host std | 文件/目录/进程/线程/时间最小 API（GAP-20/GL-08；`fs.watch` 不在其中 → `MU-REQ-WATCH`，见 14 章） |
| 语言 23 章并发 | 监听/索引后台线程依赖 GAP-03（⬜） |
| 语言 22 章 GAP-16 | CLI/target 无校验，检测必须自校验（§4.2） |

> 语言侧引用：`Man语言设计文档/14-工具链与发布安装.md` §3.9.1（host/target 边界）、§3.9.9（doctor 全表，已实现）、
> §3.10.2（CI 矩阵文本，未实跑）、§3.8.4（`env --json`，已实现；GAP-16 无校验）；`21-实测记录` §2.5（UTF-16 列/0 基行列）。

