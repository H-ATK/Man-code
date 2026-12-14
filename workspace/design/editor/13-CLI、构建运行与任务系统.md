# 13 CLI、构建运行与任务系统

> 本章规定 man-ide 如何**调 `lanc`**：可执行文件解析、参数构造、Build/Run 配置模型、输出解析、退出码→Problems、Terminal、任务系统、格式化、包管理 UI、Android `.so`、版本协商与缺失提示。
> **编辑器侧全部 ⬜**（`Man编辑器开发` 只有 `AGENTS.md`）；**语言侧 CLI 已有相当一部分 ✅**，本章逐项标注并给命令依据（语言文档 14 章、18 章 §8）。
> 事实基线（校准日 2026-12-14）：以 `status/manifest.json` + 语言文档 14 章 §3、18 章 §8 为准；`lanc` 源码 `crates/lanc/src/{main,cli,build}.rs`。**14 个子命令已实现**：`lsp`/`termcheck`/`audit`/`edit`/`pkg`/`fmt`/`env`/`doctor`/`new`/`target`/`build`/`run`/`doc`/`dap`；`--version`/`-V`/`--help`/`help` 已实现；**没有 `test`**；`--emit-ir`/`--emit-mir`/`--emit-asm`（**无 `--emit`**）；`-g`；`--overflow-checks` 按 **D70**；`--loop-vec-width` **默认 4**；未知 flag 静默忽略/`--target bogus` 被接受 = 语言侧 **GAP-16**。
> 关键现实：`lanc` 同时有**单文件驱动**与**包级 `build/run`**（向上找 `mans.toml`，源固定 `src/main.man`，产物 `target/<name>`；**无增量** = GAP-11）；没有 `lanc test`（测试走外部 harness）。本章不手写 HEAD/测试数（本文件 2026-12-14 收口）。

| 项 | 值 |
|---|---|
| 本章编号 | 13 |
| 状态 | 🟡 第 1 轮：CLI 事实已核对（✅/⬜ 逐项），编辑器侧 ⬜ |
| 上游 | 源文档 §4（CLI 契约）、§2/§3（构建/目标/Android）、§7（性能）、§11.4（与 `lanc` 的关系） |
| 硬约束 | HC-01（不绑编译器）、HC-02（Man）、HC-04（双平台/路径/终端）、HC-08（版本化）、HC-11（无遥测）、HC-12（无 Electron 终端替代） |
| 语言侧依据 | 14 章 §3.1–§3.3（CLI 逐参数）、§3.6（fmt）、§3.7（pkg）、§3.9（安装/env）、18 章 §8（CLI 总表）、21 章 §2.5（诊断格式实测） |
| 编辑器内依赖 | 04 章（子进程）、10 章（Problems）、14 章（项目模型/manifest）、15 章（平台差异）、16 章（`lanc` 检测/安装提示）、17 章（性能）、18 章（测试）、19 章（信任）、23 章（命令 ID/快捷键） |

---

## 1. 本章范围

### 1.1 本章管什么

1. **`lanc` 调用契约**：可执行文件解析（PATH/`MAN_HOME`/`.exe`）、参数数组、工作目录、环境变量、退出码、stdout/stderr 通道。
2. **Build/Run 配置模型**：目标形态、profile、路径、字段/默认值/UI 呈现。
3. **构建执行**：命令构造（不拼 shell）、并发、取消、退出码→Problems、输出解析（JSON 优先）。
4. **工具窗口联动**：Build/Problems/Console/Run。
5. **构建/增量现状**：单文件 ✅、包级 `lanc build` ✅、**无增量/缓存**（语言侧 GAP-11）。
6. **Terminal**：PTY、shell 选择、ANSI、cwd 跟随、多 tab。
7. **任务系统**：模板 + 自定义任务 + 输出/退出码。
8. **格式化**：`lanc fmt` 兜底 vs LSP formatting（⬜）。
9. **包管理 UI**：`mans.toml`/`mans.lock` 只读展示 + `lanc pkg` 调用。
10. **Android `.so`**：只做 target 形态构建，不生成任何 Android 工程。
11. **版本协商与缺失提示**；`lanc env --json` 契约（✅ 已实现，10 字段）。
12. 测试（CLI mock / 真实 `lanc` / 退出码矩阵 / 缺失场景）。

### 1.2 本章不管什么

| 不管 | 归谁 | 理由 |
|---|---|---|
| LSP 协议本身 | 11 章 | 本章只在"保存/格式化"处引用 |
| DAP / 调试器 | 12 章 | 本章只提供产物形态 |
| 项目模型/文件监听/索引 | 14 章 | 本章只用它给的源文件列表与 manifest |
| 安装包/doctor/升级 | 16 章 | 本章只写"检测到缺失时怎么提示" |
| 终端控件/ANSI 渲染细节 | 06/07 章 | 本章只写进程/PTY 与行为 |
| 语言语义/诊断码含义 | 语言文档 03/18 章 | 编辑器只显示 |

### 1.3 一条总规则（贯穿全章）

```text
编辑器永远不"猜" lanc 的行为：
  ├─ 只用 14 章列出的参数（未列出的 = 不支持，不试）
  ├─ 永远显式 -o（默认产物落在临时目录，14 章 §3.3.1）
  ├─ 永远只传一个源文件（多输入后者覆盖前者且不报错，14 章 §3.1.4）
  ├─ 永不拼 shell（参数数组 + 直接 CreateProcess/execvp）
  └─ 诊断优先 --diag-format json（文本诊断无行列，21 章 M-05）
```

---

## 2. 硬约束映射

| 硬约束 | 本章落地 | 检查点 |
|---|---|---|
| HC-01 编译器不绑定 | 只 `PATH` 调 `lanc`（子进程）；不 import crate、不读编译器源码 | 依赖清单；CI 的 `lanc` 版本矩阵 |
| HC-02 最终 Man | `man-ide/src/build/`、`man-ide/src/terminal/`（目标路径，⬜） | E5 清单（05 章） |
| HC-04 双平台 | `.exe` 后缀、`\`/`/`、CRLF、`pwsh`/`bash`/`zsh`/`fish`、ConPTY/`openpty` | 15 章矩阵 |
| HC-08 版本化 | 能力探测（`lanc --version`/`env --json` ✅）+ 不做"版本号字符串比较"当唯一依据 | 启动日志 |
| HC-11 无遥测 | `lanc` 与任务不联网；不自动更新 | 网络审计 |
| HC-12 无 Electron | Terminal 用原生 PTY（06 章控件），不用 WebView 终端模拟 | 打包审计 |
| 源文档 §3 | **Android 只产 `.so`**：不生成 Gradle/CMake/JNI/jniLibs/AAR | 产物/源码审计 |

---

## 3. `lanc` 调用契约

### 3.1 可执行文件解析

| 步骤 | 规则 |
|---|---|
| 1 | 用户设置里的绝对路径（`toolchain.lancPath`）优先；存在且可执行 → 用它 |
| 2 | 否则查 `MAN_HOME`：`%MAN_HOME%\bin\lanc.exe` / `$MAN_HOME/bin/lanc` |
| 3 | 否则查 `PATH`：Windows 找 `lanc.exe`；Linux 找 `lanc`（不跟随 `.cmd`/`.bat`/shell 别名） |
| 4 | 否则查默认安装位置：Windows `%LOCALAPPDATA%\Man\bin\lanc.exe`；Linux `/usr/local/bin/lanc`、`/usr/bin/lanc` |
| 5 | 都没有 → **缺失态**（§12.1）：显示"未找到 lanc"+ 打开 16 章的安装引导；**不**自动下载 |

| 规则 | 说明 |
|---|---|
| 不硬编码路径 | 源文档 §11.2 明令；安装位置可被 `MAN_HOME` 覆盖 |
| 不跟随 PATH 里的 shell 别名/脚本 | Windows 上 `.cmd`/`.bat` 需要 shell → **拒绝**（会引入注入面）；只接受 `.exe` |
| 路径含空格/中文 | 参数数组天然安全；日志里原样打印 |
| 校验 | 解析后跑一次能力探测（§3.2），失败则进"检测到但不可用"状态 |
| 缓存 | 会话内缓存解析结果；设置变更时重解析 |

**环境变量（编辑器传给 `lanc`，不覆盖用户已有值）**：

| 变量 | 何时设置 | 说明 |
|---|---|---|
| `MAN_HOME` | 用户显式配置时 | 语言侧布局根（14 章 §4.3） |
| `MAN_STD` | 同上 | 标准库 `.mans` 路径 |
| `MAN_PKG_CACHE` | 同上 | 包缓存 |
| `MAN_LLVM` | 同上 | 私有 LLVM（✅ 语言侧查找顺序：`MAN_LLVM` → `MAN_HOME/lib/man/llvm/bin` → `PATH`，D53） |
| `MAN_TARGET` | 同上 | 默认 target（⬜ 语言侧未读取） |
| `PATH` | **不改** | 只读用户环境；不注入/不重排 |
| `RUST_BACKTRACE` | 不设 | 与编辑器无关 |
| 其它 | 透传用户设置里的 `env` 字段（任务级） | 逐键覆盖，不整段替换 |

### 3.2 能力探测（`--version` / `env --json` 已可用）

**现状（校准日 2026-12-14）**：`lanc --version`/`-V` 已实现（三行：版本 / LLVM / host；commit 未注入时为 `unknown`）；`lanc env --json` 已实现（10 字段：`schema`/`host`/`target`/`version`/`commit`/`llvm`/`home`/`std`/`pkgCache`/`targets`）。所以探测**优先用这两条**，冒烟源只作为旧版本兜底。

**探测方案（编辑器实现）**：

| 步骤 | 命令 | 判定 |
|---|---|---|
| 1 | `lanc --version` | 退出 0 + 可解析三行 → 版本可用（记 `version`/`commit`） |
| 2 | `lanc env --json` | 退出 0 + `schema == 1` 且含 10 字段 → 环境可用（`target`/`llvm`/`home`/`std`/`targets`） |
| 3 | 写一个最小冒烟源（形如 `fn main() i64 { return 0 }`；最终形态以语言侧 `examples/` 为准）到临时目录 → `lanc --check --diag-format json <tmp>.man` | 退出 0 + stdout 为空 → **具备 JSON 诊断契约**（14 章 §3.4.5 不变量） |
| 4 | 同上但加 `--target x86_64-unknown-none` | 退出 0 → `--target` 可用；**注意未知 triple 会被静默接受（GAP-16）** |
| 5 | 全部失败 | 进 **不可用态**：显示探测输出（stderr 末 20 行）+ 修复建议 |

| 规则 | 说明 |
|---|---|
| 探测成本 | 一次启动跑 ≤ 5 次，各 5 s 超时；结果缓存（按 exe 路径 + mtime） |
| 只用已实现命令 | **14 子命令都已实现**（§3.3B）；`lanc test` 不存在、不探测；`--component`/`migrate`/`toolchain` 不存在，不探测 |
| 未知 flag = 静默忽略（GAP-16） | 探测参数必须来自**白名单**；拼错参数可能被静默忽略而"看起来成功"，所以探测断言要看输出而不是只看退出码 |
| 上报 | 设置页"工具链"显示：路径 / 版本 / commit / LLVM / env 字段 / 探测结果 |
| 失败不阻断编辑 | 探测失败仍可编辑/看词法高亮；只禁用构建/调试 |

### 3.3 命令与参数清单（编辑器需要的子集，全给）

> 依据：语言文档 14 章 §3.2.1（已实现表）、§3.3（逐参数）、18 章 §8.1/§8.2。**未列出的参数编辑器不许拼**；`lanc test` 不存在。

**A. 编译驱动（`lanc [选项] <file.man>`）**

| 参数 | 值 | 编辑器用途 | 语言侧 |
|---|---|---|---|
| `<file.man>` | 单个源文件 | 必填；单文件构建**永远只传一个**（包级用 `lanc build`） | ✅ |
| `-o <path>` | 路径 | 必填（编辑器策略）；产物路径 | ✅ |
| `-O0`/`-O1`/`-O2`/`-O3`/`-Os` | 枚举 | profile；**D70：所有级别默认检查整数溢出**（`--overflow-checks=off` 才回绕） | ✅（14 章 §3.3.10） |
| `--target <triple>` | 三元组 | 交叉/裸机 | ✅（宽度靠前缀启发式；**未知 triple 不报错 = GAP-16**，编辑器侧校验白名单） |
| `--freestanding` | 标志 | 裸机；x86_64 默认产**可启动镜像** | ✅ |
| `--kernel-only` | 标志 | 只产内核 ELF（**必须**配 `--freestanding`，否则退 2） | ✅ |
| `--boot-image` | 标志 | 显式要可启动镜像（仅 x86_64；与 `--emit-*`/`--check`/`--run` 互斥） | ✅ |
| `--image-base 0xN` | 十六进制 | 仅 `--kernel-only` 生效 | ✅ |
| `--run` | 标志 | 编译后执行并转发退出码（截 u8） | ✅ |
| `--check` | 标志 | 只诊断，不产产物 | ✅ |
| `--diag-format human\|json` | 枚举 | 编辑器**默认 json** | ✅ |
| `--emit-ir` | 标志 | 调试用：看 LLVM IR | ✅ |
| `--emit-mir` | 标志 | 调试用：看 MIR | ✅ |
| `--emit-asm` | 标志 | 产汇编（性能调查） | ✅ |
| `-g` / `--debug-info` | 标志 | 产 DWARF 语句级行表 + 子程序名（DAP 行断点前置） | ✅ |
| `--overflow-checks on\|off` | 枚举 | 显式覆盖 D70 溢出检查（`off` = C-like 回绕，仅构建逃逸） | ✅ |
| `--loop-vec-width N\|auto` | 整数/`auto` | 性能实验；**默认 4**（`0` 显式关）；⚠️ 非整数退 **1** 不是 2 | ✅ |

**B. 子命令（只能出现在第一个位置，14 章 §3.1.1；全部 ✅ 已实现）**

| 子命令 | 形态 | 编辑器用途 | 语言侧 |
|---|---|---|---|
| `lanc fmt [--check] <file>` | 就地格式化/检查 | 保存时格式化、`--check` 做提示 | ✅ |
| `lanc pkg lock [dir]` | 写 `mans.lock` | 包面板"生成 lock" | ✅ |
| `lanc pkg verify [dir]` | 校验 lock | 包面板"校验"；CI | ✅（⚠️ 无集成测试） |
| `lanc lsp` | stdio JSON-RPC | 11 章 | ✅ |
| `lanc dap` | stdio DAP（Windows x64 v1） | 12 章 | ✅（v1） |
| `lanc audit unsafe <file>` | unsafe 理由审计 | 任务模板 | ✅ |
| `lanc edit <file> [--script\|--keys]` | TUI 骨架 | **编辑器不调用**（自己就是编辑器） | ✅ |
| `lanc termcheck` | 终端探针（内部） | 不调用 | ✅（未写 usage） |
| `lanc env --json` | 机器可读环境（10 字段） | 工具链探测/版本协商 | ✅ |
| `lanc doctor [--json] [--target T]` | 自检 D1–D16（D13–D15 如实 skip） | 设置页"诊断工具链"/错误提示 | ✅ |
| `lanc new <name>` | 生成 `mans.toml` + `src/main.man` | 新建项目 | ✅ |
| `lanc target list\|add\|remove [--file]` | 交叉目标登记/离线装目标包 | 目标选择器 | ✅ |
| `lanc build [--target T] [-O2] [--freestanding]` | **包级构建**：向上找 `mans.toml`，源固定 `src/main.man`，产物 `target/<name>` | Build 面板（包级） | ✅（无增量） |
| `lanc run [同上]` | 包级构建 + 执行（交叉/裸机拒绝） | Run 面板（包级） | ✅ |
| `lanc doc [--out 目录] [--format html\|md] <file>` | 从 `///` 生成文档 | 文档预览/任务 | ✅ |
| `lanc --version`/`-V`/`--help`/`help` | 版本/用法 | 工具链探测/帮助 | ✅ |

**C. 未实现/不存在的命令（编辑器不得调用）**

`lanc test`（**不存在**；测试走外部 harness）、`lanc component`/`migrate`/`toolchain`/`lancup`（不存在）、`--emit`（无此参数，只有 `--emit-ir/--emit-mir/--emit-asm`）、`--crate-type`/`cdylib`（未实现）。
**证据**：`main.rs` 的 14 子命令分支 + `cli::usage_text()`；语言文档 14 章 §3.2.2、18 章 §8.3。
> **纪律**：**已实现命令不得再列入"禁用清单"**；C 表只放真正不存在/未实现的东西，且必须与语言侧 status/14 章一致。

> **与 21 章台账的对应**：本章只剩这些真缺口——`lanc test` = 语言侧工具缺口（**GAP-20 邻项**；编辑器测试走外部 harness）、`--crate-type cdylib` = 语言侧工具链（GAP-10/GAP-20 邻项）、未知 flag/`--target bogus` = **GAP-16**、增量/常驻 = **GAP-11**。编辑器 21 章只做映射与降级。

### 3.4 退出码矩阵

| 码 | 含义 | 编辑器解读 |
|---:|---|---|
| 0 | 成功 | Build 成功；产物路径可点 |
| 1 | 编译/链接/运行/审计/IO 失败 | 有诊断（解析输出）；无诊断时显示原始 stderr |
| 2 | 用法错误、读不到输入、互斥参数、未知子命令动作 | **编辑器 bug 或配置错误**（不是用户代码错）→ 显示"内部参数错误"+ 命令摘要，进日志 |
| 程序退出码（`--run`） | 子进程退出码截 u8 | Run 面板显示"程序退出码 N"；⚠️ `exit 256` → 0（14 章 §3.1.2 已记录），编辑器**不要**用退出码判断"是否成功"以外的事 |
| 其它（信号/崩溃） | 平台相关 | Build 面板显示"进程异常结束（signal/0xC0000005）" |

| 规则 | 说明 |
|---|---|
| 2 不等于"代码有错" | UI 文案必须区分（否则用户以为源码错） |
| `--run` 的 0 | 可能是真 0，也可能是 256 截断 → Run 面板**同时**显示原始 stderr 与退出码，不给"测试通过"结论 |
| `fmt --check` | 0=已格式化，1=需要格式化（**不是错误**）→ 编辑器据此决定是否执行格式化 |
| `pkg verify` | 1 = lock 漂移（`E-PKG-LOCK`）→ 提示"重新 lock" |

### 3.5 输出通道（T-2 的直接后果）

| 模式 | stdout | stderr | 编辑器处理 |
|---|---|---|---|
| 默认编译 | 空（成功时静默） | 诊断（human） | stderr 当诊断文本 |
| `--diag-format json` | `{"diagnostics":[...]}`（**无诊断且无警告**时零输出） | 非 JSON 的致命错误（少数路径，见下） | 解析 stdout JSON；stderr 单独展示 |
| `--emit-ir`/`--emit-mir` | 产物文本 | 诊断 | 只在"查看 IR/MIR"时用，不在构建里用 |
| `--emit-asm` | `.s` 路径 | 诊断 | 同上 |
| `--run` | 程序 stdout（透传） | 编译诊断 + 程序 stderr | 分两条流展示 |

> ⚠️ **JSON 模式的漏洞（语言侧 CLI 诊断契约，GAP-16 邻项）**：`E-NO-PANIC-HANDLER` 与"`--boot-image` 缺 `#[entry]`"走 `eprintln!` 直出，**不是** JSON。编辑器必须处理"exit=1 但 stdout 没有 JSON"的情况：把 stderr 原文当一条 `E-?` 级诊断显示，别当成成功。

### 3.6 已知粗糙处的规避（必须写进代码；语言侧 GAP-16）

| 语言侧行为 | 风险 | 编辑器规避 |
|---|---|---|
| 未知选项被当源文件（`other => source = Some(...)`；GAP-16） | 拼错参数 → "读不到 `--foo`" 且退出 2 | **只用白名单参数**；构造前断言参数在表里 |
| 多输入后者覆盖前者、不报错 | 以为编了 A 实际编了 B | 每次只传 1 个源文件；多文件项目逐个/包级构建（§5.6） |
| 未知 `--xxx` 被静默忽略（只要还有源文件；GAP-16） | 拼错 `--targett` 会静默用默认 target | 白名单 + 探测（§3.2） |
| `--target bogus` 被接受（无 triple 白名单/Tier 表；GAP-16） | 拼错 target 静默按默认 datalayout 编 | 编辑器侧 target 白名单校验，不当"可用" |
| `--emit-asm` + `--check` 静默忽略 | 用户以为出了 `.s` | 编辑器不让这两个共存（配置校验） |
| `--emit-ir` + `--emit-mir` 后者生效 | 产物不符预期 | 同上 |
| 默认产物落临时目录 | 找不到产物 | **永远显式 `-o`**；输出路径由配置算（§4.4） |
| `--loop-vec-width` 非整数退 1 | 配置错误被当编译失败 | 编辑器侧先校验整数 |
| `--check` 跳过 DCE 与复验 | 极少数"`--check` 过、真编不过" | Build 用真实编译（不是 `--check`），`--check` 只用于 LSP/快速诊断 |

---

## 4. Build/Run 配置模型

### 4.1 配置字段（一个字一个字定，别让实现者猜）

| 字段 | 类型 | 默认 | UI 呈现 | 校验 |
|---|---|---|---|---|
| `name` | string | `"Debug"` | 文本框 | 非空；同项目唯一 |
| `kind` | enum | `host-executable` | 下拉（见 §4.2，含包级 kind） | 与 `target` 组合合法性 |
| `source` | path | 空（必填） | 文件选择（限项目内 `.man`） | 存在、后缀 `.man`、在 workspace 内 |
| `output` | path | `out/<stem><ext>` | 文本框 + "用默认"按钮 | 目录可写；扩展名按 kind |
| `profile` | enum | `-O0`（调试）/`-O2`（发布） | 下拉 `-O0/-O1/-O2/-O3/-Os` | 枚举 |
| `target` | string? | `null`（=宿主） | 文本框 + 预设（`x86_64-unknown-none` 等） | 非空时只允许"已知/自定义"二选一 |
| `freestanding` | bool | `false` | 开关 | `kernelOnly`/`bootImage` 为 true 时必须为 true |
| `kernelOnly` | bool | `false` | 开关（高级） | 需 `freestanding=true`；与 `bootImage` 互斥 |
| `bootImage` | bool | `false` | 开关（高级） | 仅 `x86_64`；与 `emit*`/`check`/`run` 互斥 |
| `imageBase` | string? | `null` | 文本框（`0x` 十六进制） | 仅 `kernelOnly` 时允许 |
| `debugInfo` | bool | `false`（Debug 默认 `true`） | 开关（高级） | 与 DAP 行断点配套，传 `-g` |
| `crateType` | enum? | `null` | 下拉（`null`/`cdylib`） | ⬜ 语言侧未实现 → 置灰（§11） |
| `runAfter` | bool | `false`（Debug）/`true`（Run 配置） | 开关 | 裸机/`cdylib` 不可 true |
| `runArgs` | string[] | `[]` | 列表编辑 | 每项不含换行；不拼 shell |
| `runStdin` | enum | `inherit`/`null`（不连） | 下拉 | — |
| `cwd` | path | 项目根 | 目录选择 | 存在 |
| `env` | map | `{}` | 键值表格 | 键名非空；不覆盖 `PATH`（显式警告） |
| `extraArgs` | string[] | `[]` | 高级（默认折叠） | **只允许空**（见下） |
| `diagFormat` | enum | `json` | 高级 | `json`/`human`（human 仅排障用） |
| `timeoutMs` | int | `120000` | 数字 | 1000–3600000 |

> **`extraArgs` 为什么默认禁止**：`lanc` 对未知 flag **静默忽略**（有源文件时）/当源文件（无源文件时）——语言侧 **GAP-16**；透传用户参数极容易变成"静默改了输入文件/静默用了默认 target"。v1 只允许"高级模式 + 每次确认"；或者完全不给这个字段（更安全）。**建议 v1 不提供**。

### 4.2 目标形态（kind）与命令映射

| kind | 产物 | 命令（参数数组） | 语言侧 |
|---|---|---|---|
| `host-executable` | 宿主可执行文件 | `lanc <src> -o <out> -O0 [-g]` | ✅ |
| `freestanding-image` | 可启动镜像（x86_64 默认） | `lanc <src> -o <out>.elf --freestanding -O0` | ✅ |
| `kernel-elf` | 裸内核 ELF | `lanc <src> -o <out>.elf --freestanding --kernel-only [--image-base 0x…] -O0` | ✅ |
| `boot-image` | 显式可启动镜像 | `lanc <src> -o <out>.elf --boot-image -O0` | ✅ |
| `cross-executable` | 交叉 ELF | `lanc <src> -o <out> --target <triple> -O2` | ✅（宽度启发式；未知 triple 被静默接受 = GAP-16） |
| `package-build` | 包产物 `target/<name><ext>` | `lanc build [--target T] [-O2] [--freestanding]` | ✅（向上找 `mans.toml`，源固定 `src/main.man`） |
| `package-run` | 运行包产物 | `lanc run ...`（host only；交叉/裸机拒绝） | ✅ |
| `android-cdylib` | `libman_<name>.so` | `lanc build --target aarch64-linux-android --crate-type cdylib …` | ⬜ **`--crate-type cdylib` 未实现**（`lanc build` 本身已存在） |

**产物扩展名**：Windows host → `.exe`；Linux host → 无后缀；`*.elf`（镜像/内核）；`.so`（`cdylib`）。**注意** `--run` 不能用于镜像（裸机镜像宿主跑不了，14 章 §3.3.5）——配置校验里必须拦。包级 `lanc run` 对交叉 target/`--freestanding` 也直接拒绝。

### 4.3 profile 与溢出语义（D70；F-4 已撤销）

| profile | 传给 `lanc` | 语义（14 章 §3.3.10 + D70） | UI 默认用于 |
|---|---|---|---|
| Debug | `-O0` | 整数 `+ - *` 溢出 → panic（**所有优化级别默认即如此**）；行号更准 | 调试/Run（开发） |
| Release | `-O2` | **同样默认检查溢出**（D70，不再回绕）；要 C-like 回绕必须显式 `--overflow-checks=off` | 发布构建 |
| 自定义 | `-O1/-O3/-Os` | 同上按级别 | 高级 |

> ⚠️ **D70 硬规则（旧 F-4 已撤销，禁止再写"release 会回绕"）**：`-O0..-O3/-Os` 的整数 `+ - *` 溢出**默认全部 panic**；`--overflow-checks=off` 是**显式 C-like 构建逃逸**；`unchecked {}` 是**性能承诺**（假设不溢出，溢出=UB；**不是 wrap API**）；要 wrap 用 `Wrapping<T>`/`wrapping_*`（1.x）。任何可达 panic 的构建都要求 `#[panic_handler]`（`E-NO-PANIC-HANDLER`），不再是 `-O0` 专属——编辑器 Build 失败时要按 D70 解释。

### 4.4 输出路径规则

```text
默认：<项目根>/out/<源文件 stem><扩展名>
      host:   out/main.exe（Win） / out/main（Linux）
      image:  out/main.elf
      so:     out/libman_<stem>.so
自定义：用户填的路径（相对项目根解析；绝对路径允许，但必须在信任工作区内警告）
冲突：两个配置同一输出 → 构建时串行 + 提示"输出路径相同"
清理：`out/` 可被"清理"按钮整目录删除（需确认；不进版本控制）
```

| 规则 | 说明 |
|---|---|
| 不覆盖源文件 | 输出路径 == 源文件路径 → 拒绝 |
| 不写到 `%TEMP%` | 默认落项目 `out/`（避免"编译成功找不到产物"）。语言侧默认是临时目录，所以**必须**显式 `-o` |
| 相对路径基准 | 配置里的相对路径以**项目根**为基准（不是编辑器 cwd） |
| 重定向后的路径 | 显示时用项目相对路径；日志用绝对路径 |

### 4.5 配置 JSON（持久化形态）

```json
{
  "schema": 1,
  "configs": [
    {
      "name": "Debug",
      "kind": "host-executable",
      "source": "src/main.man",
      "output": "out/main.exe",
      "profile": "-O0",
      "target": null,
      "freestanding": false,
      "kernelOnly": false,
      "bootImage": false,
      "imageBase": null,
      "debugInfo": false,
      "runAfter": false,
      "runArgs": [],
      "cwd": ".",
      "env": {},
      "diagFormat": "json",
      "timeoutMs": 120000
    },
    {
      "name": "Kernel (QEMU)",
      "kind": "freestanding-image",
      "source": "src/kernel.man",
      "output": "out/kernel.elf",
      "profile": "-O0",
      "freestanding": true,
      "runAfter": false,
      "runArgs": []
    }
  ],
  "active": "Debug"
}
```

存储位置：项目内 `.manide/run.json`（可进版本控制）或用户级（不进）。**不写进 `mans.toml`**（那是语言的 manifest，14 章 §3.7.1 明确只认 `[package]`/`[dependencies]`）。

---

## 5. 构建执行

### 5.1 命令构造（参数数组，绝不拼 shell）

```text
// 目标形态（Man 伪代码）
let argv: [String] = [
    lanc_path,              // 绝对路径
    src_abs,                // 源文件（单个）
    "-o", out_abs,          // 永远显式
    profile,                // "-O0"
]
if target != null      { argv.push("--target"); argv.push(target) }
if freestanding        { argv.push("--freestanding") }
if kernelOnly          { argv.push("--kernel-only") }
if bootImage           { argv.push("--boot-image") }
if imageBase != null   { argv.push("--image-base"); argv.push(imageBase) }
if debugInfo           { argv.push("-g") }                     // DAP 行断点前置
if overflowChecks != null { argv.push("--overflow-checks"); argv.push(overflowChecks) }  // D70 显式逃逸
if diagFormat == json  { argv.push("--diag-format"); argv.push("json") }
spawn(argv, cwd: cfg.cwd, env: merged_env, stdout: PIPE, stderr: PIPE)
```

> **包级路径**：当项目根有 `mans.toml` 且构建配置是"包级"时，改用 `[lanc_path, "build", profile?, "--target", t?]`（或 `"run"`）；包级命令不接受源文件参数（源固定 `src/main.man`），编辑器不得混用两套参数。

| 规则 | 为什么 |
|---|---|
| `argv[0]` 是解析出的绝对路径 | 防止 PATH 劫持/工作目录变化 |
| 不经过 shell | `&`/`\|`/`>`/引号/中文路径全部免疫注入；源文档 §9"不把项目代码当可信输入" |
| 不用 `sh -c`/`cmd /c`/`pwsh -Command` | 同上；**Terminal 里用户自己敲的除外**（那是用户命令，§9） |
| 参数顺序固定 | 便于日志比对；`lanc` 的解析对顺序基本不敏感（除子命令必须在首位） |
| 不传 `--emit-*` | 构建不需要；"查看 IR/MIR"是独立动作 |
| 不传 `--check` | Build 要真实产物；`--check` 用于诊断（§3.6） |
| `-g` 只在需要调试信息时加 | DAP 行断点需要；Release 产物默认不加（体积/行号精度） |
| `--run` 只在 `runAfter=true` 且 kind 可跑时加 | 镜像/`cdylib` 不能 `--run` |
| 参数里出现换行/NUL | 直接拒绝并报"参数非法" |
| **未知参数一律不传** | 语言侧未知 flag **静默忽略**（GAP-16）→ 编辑器白名单外的东西会被静默吞掉 |

**反例（禁止出现在代码里）**：

```text
✗ cmd /c "lanc {src} -o {out}"          // 注入 + 空格路径断裂
✗ lanc {src} -o {out} > log.txt         // 用 shell 重定向（自己拿管道）
✗ lanc --target {t} {src} -o {out} --emit-ir   // 构建里混观察模式
✗ lanc {src1} {src2} -o {out}           // 多输入（后者覆盖，14 章 §3.1.4）
```

### 5.2 工作目录与环境

| 项 | 规则 |
|---|---|
| `cwd` | 默认项目根；配置可覆盖；**必须存在**（不存在 → 配置错误，退 2 类比） |
| 环境 | 继承父进程环境 + 配置 `env` 覆盖 + `MAN_*`（若用户设置）；不删除父环境变量 |
| `PATH` | 不改（编辑器已用绝对路径调 `lanc`；`lanc` 自己找 `clang`/`llvm-as`/`ld.lld`） |
| 标准输入 | 构建时 `null`（不连）；`--run` 时可配 `inherit` 或管道（Terminal） |
| 超时 | 默认 120 s；超时 → kill 进程树 → Build 面板"构建超时" |

### 5.3 并发、取消、进程树

| 规则 | 说明 |
|---|---|
| 同一配置 | **串行**（同一输出路径不能并发写） |
| 不同配置 | 最多 2 个并发（防 CPU 打满，17 章） |
| 取消 | 用户点"停止"→ 先礼后兵：Windows 用 Job Object 整树终止；Linux 用进程组 `SIGTERM` → 2 s 后 `SIGKILL` |
| 取消语义 | 取消后**不**保留半成品产物（删 `-o` 目标；只删本次构建创建的文件，不删旧产物——除非新产物已覆盖） |
| 崩溃 | `lanc` 被杀/异常退出 → Build 面板显示"编译器异常结束"；不影响编辑器（HC-01 的隔离目标） |
| 队列 | Build 面板显示排队/运行/完成状态；同一时刻只有一个"活动构建"驱动 Problems |

### 5.4 退出码 → Problems

```text
exit == 0  → 成功：Problems 清空该配置相关的诊断；Build 面板显示产物路径（可点击/可"在文件管理器中显示"）
exit == 1  → 解析输出：
              ├─ stdout 有 JSON → 逐条转 Diagnostic（§5.5）
              ├─ stdout 无 JSON 但有 stderr 文本 → 原文进 Console + Problems 一条"编译失败（见输出）"
              └─ 两处都空 → Problems 一条"编译失败（无诊断输出）"（= 语言侧静默失败，记 bug 链接）
exit == 2  → "内部参数错误"（编辑器/配置 bug），**不**写进用户代码的 Problems（避免误导）
其它       → "编译器异常结束" + 退出码/signal
```

| 规则 | 说明 |
|---|---|
| 诊断归属 | 只替换"本次构建涉及的源文件"的诊断；不清空其它文件的 LSP 诊断 |
| 与 LSP 诊断合并 | 同一文件同一位置同一 code → 去重；code 不同 → 都显示（构建诊断标 `[build]` 前缀，10 章） |
| 计数 | 状态栏 `N errors, M warnings`（构建 + LSP 合并去重后） |
| 点击 | 跳文件:行:列（0 基 → 显示 1 基） |
| 保留 | 构建诊断保留到下一次构建或文件保存（可配） |

### 5.5 输出解析（JSON 优先）

**JSON 诊断（`--diag-format json`，✅ 稳定契约）**：

```json
{"diagnostics":[{
  "severity":"error",
  "code":"E-TYPE-MISMATCH",
  "message":"`x` 的初始值需要 `i64`，却得到 `str`",
  "help":"Man 不做隐式转换；需要时用 `as` 显式转换",
  "start":{"line":5,"character":17},
  "end":{"line":5,"character":23},
  "startByte":81,"endByte":87
}]}
```

| 字段 | 编辑器用法 | 注意 |
|---|---|---|
| `severity` | error/warning | 只有两档（14 章 §3.4.5） |
| `code` | 显示 + 文档链接（11 章 §7.5） | 工具级码也可能出现（`E-PKG-*` 等未注册码） |
| `message` | 主体 | — |
| `help` | 独立帮助行 | JSON 里是**独立字段**（不像 LSP 拼进 message） |
| `start/end` | 0 基行列，`character` 是 **UTF-16**（21 章 §2.5 实测） | 显示时 +1；内部转字节用 08 章换算 |
| `startByte/endByte` | UTF-8 字节偏移（半开） | **可用于精确替换**（格式化/快速修复），跨行也准 |

**解析规则**：

| 情形 | 处理 |
|---|---|
| stdout 只有一个 JSON 对象 | 正常 |
| stdout 有多个 JSON 对象（理论上不会，14 章说不变量"一次编译只产出一个对象"） | 只取第一个；多余字节记 `warn` |
| stdout 有 JSON 但也有前后杂字节 | 用"花括号配平"扫描第一个完整对象；不要假设从第 0 字节开始 |
| 空 stdout + exit 0 | 成功**且无警告**（JSON 模式静默） |
| 有 JSON + exit 0 | 成功但有**警告**（`W-UNUSED-VARIABLE` 等）：一个对象里全是 `severity:"warning"`。⚠️ 语言侧只在**全部语义检查通过后**才打警告，所以"有错"时不会同时出现警告对象 |
| 空 stdout + exit 1 | 见 §5.4 分支：读 stderr |
| JSON 不合法 | 记 `E-CLI-JSON`（编辑器侧日志）+ 回退 stderr 原文 |

**文本诊断（`human`，⚠️ 无行列）**：

| 现状（21 章 M-05） | 后果 | 编辑器策略 |
|---|---|---|
| 只有 `error[CODE]: message` + `  = help: ...`，**无 `文件:行:列`、无 caret** | 无法定位到行 | ① **默认永远用 json**；② human 只在"用户显式排障"时用，且只做"整行匹配"：`error[` 或 `warning[` 前缀 → 一条**无位置**诊断，挂在文件顶部并在 Console 保留原文；③ 提示"升级到 JSON 诊断" |
| 目标格式（14 章 §3.4.4，⬜） | 有 `path:line:col` + caret | 未来可按正则解析；**现在不要写这个正则当主路径** |

> **不许做**：把 human 输出的 message 拿去"猜是哪一行"（那是编辑器在编造位置）。

### 5.6 构建粒度与增量现状（无增量 = GAP-11）

| 粒度 | 语言侧现状 | 编辑器能做什么 |
|---|---|---|
| 单文件编译 | ✅ `lanc <file> -o out` | 按文件构建；产物缓存键 = (exe mtime, 源文件 hash, 参数串) |
| 单文件诊断 | ✅ `--check --diag-format json` | 保存时快速诊断（不产产物） |
| 包 manifest | ✅ `lanc pkg lock\|verify`（只解析 manifest） | 展示/校验；**不做依赖图增量** |
| **包级构建** | ✅ **`lanc build` 已实现**（向上找 `mans.toml`、源固定 `src/main.man`、产物 `target/<name>`）；**无增量/缓存**（GAP-11） | Build 面板可调包级命令；**多源文件工程仍不支持**（v1 包约定单入口） |
| 跨包构建 | 🟡 有包入口，但无"包作为编译单元"的依赖图（14 章 §3.7.5；GAP-11） | 多包项目 = 多个包分别 `lanc build`；语义完整性与增量都**必须提示** |
| 增量/缓存 | ⬜ 编译器无增量（GAP-11） | 编辑器只做"无变化就跳过"（文件 hash + 参数 + 产物存在且比源新）；**不叫增量编译** |
| 测试运行器 | ⬜ `lanc test` **不存在** | 测试走外部 harness（18 章）；任务模板里不得出现 `lanc test` |

| UI 文案要求 | 说明 |
|---|---|
| "构建"（单文件/包级） | 不说"增量" |
| "全部重建" | 逐文件/逐包跑，显示进度 N/M |
| 失败后 | 不自动重试（避免雪崩） |

---

## 6. 工具窗口联动

### 6.1 Build 窗口

| 内容 | 来源 |
|---|---|
| 构建配置选择（下拉） | §4 配置 |
| 命令摘要（可展开看 argv） | §5.1；**默认折叠**，避免噪音 |
| 开始时间/耗时/退出码 | 计时 |
| 产物路径（点击打开目录） | `-o` |
| 失败摘要（前 3 条诊断 + "查看全部"） | §5.5 |
| 取消/重建按钮 | §5.3 |

### 6.2 Problems 窗口

| 列 | 内容 |
|---|---|
| 文件 | 诊断文件名（构建/ LSP 合并） |
| 行:列 | 1 基显示 |
| 类型 | error/warning |
| 描述 | message（构建诊断带 `[build]` 前缀便于区分） |
| 来源 | `lanc build` / `lanc lsp` / `lanc fmt` |

| 行为 | 规则 |
|---|---|
| 双击 | 打开文件并定位 |
| 过滤 | 按来源/严重度/文件 |
| 自动切换 | 构建失败自动把 Problems 提到前台（可关） |
| 清空 | 成功构建后清"本次构建文件"的诊断；"清空全部"按钮 |

### 6.3 Console（Build/任务输出）

| 规则 | 说明 |
|---|---|
| 双流 | stdout/stderr 分色（07 章）；不合并成一条流（否则顺序不可信） |
| 编码 | 按 UTF-8 解码；非法字节用替换符（不崩） |
| 上限 | 单次构建保留 4 MiB，超出截断并提示"查看完整日志"（写临时文件） |
| 时间戳 | 可开关（默认关，构建输出本身短） |
| 复制 | 支持选中复制；"复制全部" |
| ANSI | 构建输出一般无 ANSI；有则按 07 章 ANSI 色板解析（不显示原始转义） |

### 6.4 Run 窗口

| 内容 | 说明 |
|---|---|
| 程序 stdout/stderr | 分色；`--run` 时透传 |
| 程序退出码 | 显示"退出码 N"（带 §3.4 的截断说明） |
| 运行时长 | — |
| 停止按钮 | kill 进程树 |
| 与调试的关系 | Run 与 Debug 是两条路径（Debug 走 DAP，12 章）；同一配置不许同时跑 |

---

## 7. Terminal

### 7.1 定位（先划清边界）

| 项 | 决定 | 依据 |
|---|---|---|
| 是否替换系统 shell | **否** | 源文档 §11.2："不假设 `sh`"；HC-12 不做全家桶 |
| 是否内置完整终端模拟器 | 是（PTY + ANSI/VT 子集） | 需要跑 `lanc`/git/脚本 |
| 是否用 WebView 终端 | **否** | HC-12；用 06 章原生文本面 |
| 默认 shell | Windows：PowerShell 7（`pwsh`）→ 回退 Windows PowerShell 5.1（`powershell.exe`）；Linux：`$SHELL` → `bash` → `zsh` → `fish` → `sh` | 15 章 |
| 工作目录 | 跟随"当前项目根"；可切到当前文件所在目录（按钮） | — |
| 多 tab | 是（上限 8，防资源） | — |

### 7.2 进程与 PTY

| 平台 | 机制 | 注意 |
|---|---|---|
| Windows | **ConPTY**（`CreatePseudoConsole`，Win10 1809+） | 不用 `pipe + cmd`（会丢 ANSI/交互）；Win7 不支持（源文档要求 Win10+ 隐含） |
| Linux | `posix_openpt`/`openpty` + `fork`/`execvp` | 设 `TERM=xterm-256color`（或主题配置）；`SIGWINCH` 传窗口大小 |
| 尺寸 | 行列变化时通知 PTY（`resize`） | 每次 dock 改变只发一次（防抖 100 ms） |
| 关闭 | 关闭 tab → `SIGHUP` → 2 s 后 `SIGKILL`；编辑器退出 → 全部结束 | 不留孤儿（同 12 章 §7.1） |
| 编码 | UTF-8（Windows 上如检测到 CP936 输出，按 15 章做"尽力解码"并提示） | — |

### 7.3 ANSI / VT 子集

| 支持 | 说明 |
|---|---|
| SGR 颜色/粗体/斜体/下划线/反显 | 映射 07 章 ANSI 色板（16 色 + 256 色） |
| 光标移动/清屏/清行 | `\x1b[K`/`\x1b[2J`/`\x1b[H` 等 |
| 制表/换行/回车 | 标准 |
| 备用屏（`?1049h`） | 支持（`lanc edit` 之类全屏程序）；退出恢复 |
| 鼠标上报 | **不支持**（v1）；收到忽略 |
| 超链接（OSC 8） | 可选支持（点击需信任确认） |
| 未知序列 | 丢弃（不显示原始转义） |
| 性能 | 屏幕缓冲增量更新；大量输出时节流重绘（最长 16 ms 一帧，17 章） |

### 7.4 交互

| 功能 | 规则 |
|---|---|
| 复制/粘贴 | `Ctrl+Shift+C`/`Ctrl+Shift+V`（避免与 shell 的 `Ctrl+C` 冲突；23 章 keymap） |
| 选择 | 鼠标拖选；双击选词；`Ctrl+Shift+A` 全选 |
| 查找 | `Ctrl+Shift+F`（在滚动缓冲里找） |
| 历史滚动 | 上限 10 万行（内存预算 17 章） |
| 命令跳转 | 输出里的 `path:line:col` 可点击（与 Problems 同规则） |
| 安全 | 终端里**不自动执行**任何东西（新 tab 只起 shell）；工作区未信任时禁用终端（19 章） |

---

## 8. 任务系统

### 8.1 内置任务模板

| 模板 | 命令（参数数组） | 语言侧 | 默认快捷键/入口 |
|---|---|---|---|
| Build | 当前 Build 配置（§5.1） | ✅ | `Ctrl+F9` |
| Package Build | `lanc build [--target T] [-O2]`（包级） | ✅ | — |
| Run | Build + `--run`（或起进程） | ✅ | `Shift+F10` |
| Package Run | `lanc run`（host） | ✅ | — |
| Check（诊断） | `lanc <src> --check --diag-format json` | ✅ | 保存时自动 |
| Format | `lanc fmt <file>` | ✅ | `Ctrl+Alt+L` |
| Format Check | `lanc fmt --check <file>` | ✅ | — |
| Pkg Lock | `lanc pkg lock <dir>` | ✅ | — |
| Pkg Verify | `lanc pkg verify <dir>` | ✅ | — |
| Audit Unsafe | `lanc audit unsafe <file>` | ✅ | — |
| Doc | `lanc doc [--out 目录] [--format html\|md] <file>` | ✅ | — |
| Toolchain Doctor | `lanc doctor [--json]` | ✅ | 设置页/任务 |
| View IR | `lanc <src> --emit-ir`（输出到只读视图） | ✅ | — |
| View MIR | `lanc <src> --emit-mir` | ✅ | — |
| Clean | 删除 `out/`（编辑器自己实现，不调 `lanc`） | — | — |

> **模板准入**：14 子命令已实现（§3.3B），**可以进模板**；模板里**不许**出现的是 `lanc test`（不存在）与 `component`/`migrate`/`toolchain`/`lancup`（不存在）。

### 8.2 自定义任务

```json
{
  "schema": 1,
  "tasks": [
    {
      "name": "生成内核并检查",
      "command": "${lanc}",
      "args": ["${source}", "-o", "${out}/kernel.elf", "--freestanding", "-O2", "--diag-format", "json"],
      "cwd": "${projectRoot}",
      "env": { "MAN_STD": "C:\\Man\\lib\\man\\std" },
      "group": "build",
      "problemMatcher": "lanc-json",
      "timeoutMs": 120000,
      "dependsOn": ["Build"]
    }
  ]
}
```

| 变量 | 含义 |
|---|---|
| `${lanc}` | 解析出的 `lanc` 绝对路径（**不允许**用户在此填 shell 片段） |
| `${source}` | 当前文件或配置的源文件 |
| `${projectRoot}` | 项目根 |
| `${out}` | 配置的输出目录 |
| `${file}`/`${fileDirname}` | 当前编辑器文件/目录 |
| `${env:NAME}` | 环境变量（只读） |

| 规则 | 说明 |
|---|---|
| `command` 只允许两类 | `${lanc}` 或**项目内**的可执行文件（需信任）；不许任意系统命令（避免任务变成后门） |
| `args` 是数组 | 不支持一个字符串里带空格分隔（那会诱使人拼 shell） |
| `group` | `build`/`test`/`none`；`build` 组的任务可被 `Ctrl+F9` 触发 |
| `problemMatcher` | `lanc-json`（解析 stdout JSON）/`none`（不解析） |
| `dependsOn` | 串行依赖；成环 → 拒绝保存 |
| 超时 | 默认同构建（120 s） |
| 输出 | 进 Console（任务名作前缀） |
| 退出码 | 非 0 → 任务失败标记（Tasks 面板红点）；不写代码 Problems（除非 matcher 解析出诊断） |

### 8.3 任务输出与 Run 面板

| 项 | 规则 |
|---|---|
| 一个任务一次输出 | 不合并多次运行（历史保留最近 10 次） |
| 结构化 | 若 matcher 解析出诊断 → 进 Problems（来源 = 任务名） |
| 取消 | 与构建同一套进程树终止（§5.3） |
| Run 面板 | 只显示"可运行"任务/配置；构建类任务不进 Run 面板 |

---

## 9. 格式化

### 9.1 两条路径（现状差异很大）

| 路径 | 提供者 | 能力 | 状态 |
|---|---|---|---|
| A. `lanc fmt` | 语言 CLI | 只动空白：按 `{}`/`()`/`[]` 嵌套重缩进 4 空格、去行尾空白、tab→空格、空行压缩、保留 BOM；**token 序列不变**；幂等；词法错拒绝改文件；`--check` 只报不改 | ✅（14 章 §3.6，`fmt.rs` 6 条测试） |
| B. LSP `textDocument/formatting` | `lanc lsp` | **明确关闭**（`documentFormattingProvider: false`） | 🟡 不可用 |
| C. 编辑器自研格式化 | 编辑器 | — | ⛔ **禁止**（会与语言侧 token 规则不一致；且编辑器不该有语言知识） |

**规则**：格式化**只能**走 A；B 若未来打开则优先 B（能拿到 range/edits），A 作为 fallback。**永不**做 C。

### 9.2 fallback 规则

```text
保存时格式化（onSaveFormat=true）：
  1. 若有未保存冲突/文件只读 → 跳过并提示
  2. 调 `lanc fmt <file>`（就地对文件）→ 等退出码
  3. exit 0 → 重新从磁盘读文本（编辑器文档同步为磁盘内容）
     exit 1 → 词法错：**不改文件**；状态栏提示"格式化被拒绝：词法错误"（不弹错框，因为用户可能正在输入）
     exit 2 → 参数/IO 错误：提示（编辑器配置 bug）
  4. 未保存的编辑：先保存再格式化（`lanc fmt` 只认磁盘）
```

| 规则 | 说明 |
|---|---|
| 不许"格式化后静默改内容" | `lanc fmt` 的契约是"token 序列不变"，编辑器可信任；但格式化前仍要"文件无未保存改动" |
| 撤销 | 格式化结果作为**一次**撤销单元（08 章 undo group：`format`） |
| CRLF | ⚠️ `lanc fmt` 统一成 `\n`（14 章 §3.6.4），Windows 检出后首次格式化会**整文件变更**。编辑器必须提示："本操作会把换行统一为 LF（会产生整文件 diff）"，并尊重 `.gitattributes`（15 章） |
| 幂等 | 连续两次格式化第二次应无变化；若有变化 → 记 bug + 提示 |
| `--check` 用法 | "检查格式"任务用它（0/1 语义），不用于保存路径（多一次进程） |
| 大文件 | > 5 MiB 不自动格式化（提示手动） |
| 空文件/只有 BOM | `fmt` 输出空/仅 BOM，退 0（14 章 §5.2）；编辑器正常处理 |
| 与 LSP 冲突 | 若 LSP 未来也报 formatting，**只用一个**（配置项 `format.provider = cli\|lsp`），不许两个都跑 |

---

## 10. 包管理 UI

### 10.1 只读展示（编辑器不解析依赖树）

| 展示项 | 来源 | 规则 |
|---|---|---|
| 包名/版本 | `mans.toml` 的 `[package] name/version` | 只读展示；**编辑器不推断**缺失值（缺就显示"未声明"） |
| 依赖列表 | `[dependencies]` 的 `path`（`version` 原样显示但**不参与求解**） | 只读；`path` 显示为相对路径 |
| lock 状态 | `mans.lock` 是否存在、`lanc pkg verify` 结果 | "一致/漂移/缺失" |
| lock 内容 | `[[package]] name/version/source` | 只读表格；`source = "path+..."` 原样显示 |
| 校验动作 | 按钮"生成 lock"/"校验 lock" | 调 `lanc pkg lock\|verify`（§3.3B） |

| 明确不做 | 理由 |
|---|---|
| 编辑器自己解析依赖图/版本求解 | 语言侧 v1 只支持 `path` 依赖、不做版本求解（14 章 §3.7.3） |
| 编辑器生成/改写 `mans.toml` | 手写 TOML 子集，改坏会 `E-PKG-TOML`；v1 用模板 + 用户编辑 |
| 编辑器读写 `mans.lock` | lock 是 `lanc` 生成物（"请勿手改"）；漂移用 `verify` 判定 |
| 支持 `[workspace]` / `edition` | ⚠️ 当前**被显式拒绝**（`E-PKG-TOML`）。语言侧决策 D33 要求支持（待实现）——在那之前 UI **不许提供**工作区/edition 选项（14 章 §3.7.1 冲突已登记） |

### 10.2 `mans.toml` 支持子集（编辑器要提示的边界）

| 表/键 | 支持 | 编辑器提示 |
|---|---|---|
| `[package] name` | ✅ 必填 | 缺 → 显示"缺少 name（`lanc pkg` 会报 `E-PKG-TOML`）" |
| `[package] version` | ✅ 必填 | 同上 |
| `[package]` 其它键 | ❌ 报错 | "只支持 name/version" |
| `[dependencies] <name> = { path = "..." }` | ✅ `path` 必填 | 缺 path → 报错预览 |
| `[dependencies] <name>.version` | 🟡 接受但不参与求解 | 显示但标"未参与求解" |
| `[workspace]` / `edition` / `[profile]` / 数组 / 多行串 | ❌ 当前报错 | 编辑器在编辑时给"当前不支持"的黄条（来自 14 章 §3.7.1） |

### 10.3 错误呈现

| `lanc pkg` 输出 | UI |
|---|---|
| `E-PKG-TOML` | 行内预览（若是 JSON 无位置 → 只显示消息 + "打开 mans.toml"） |
| `E-PKG-MANIFEST` | "找不到 mans.toml" |
| `E-PKG-CYCLE` | 显示 `a → b → a` 链 |
| `E-PKG-NAME` | "依赖名与包名不一致" |
| `E-PKG-LOCK` | "lock 与依赖树不一致，请重新生成" |

> 工具级码 `E-PKG-*` **未注册进 `codes::ALL`**、无契约测试（语言文档 18 章 §4.2；D37 待评审）。编辑器按字符串匹配 + 兜底"未知包错误"。注：诊断码总数校准日 84 条（`codes::ALL`），编辑器不硬编码。

---

## 11. Android `.so`（只做 target 构建）

### 11.1 边界（源文档 §3 + 决策清单，必须原样守住）

| 做 | 不做 |
|---|---|
| 增加 target 选项（`aarch64-linux-android` 等） | ❌ 生成 Gradle 工程 |
| 调 `lanc build --target … --crate-type cdylib` | ❌ 生成 CMake |
| 显示 `.so` 产物与错误 | ❌ 生成 JNI glue/Kotlin/Java |
| 提示 ABI/导出符号检查方式 | ❌ 管理 `jniLibs`/`AAR` |
| — | ❌ 做 Android Studio 插件/集成 |
| — | ❌ 承诺 Android host（编辑器只跑 Windows/Linux） |

### 11.2 现状（`lanc build` 已有，`cdylib` 链仍不可达）

| 依赖 | 现状 | 证据 |
|---|---|---|
| `lanc build` 子命令 | ✅ **已实现**（包级；向上找 `mans.toml`、源固定 `src/main.man`） | 14 章 §3.2.2；`build.rs` |
| `--crate-type cdylib` | ⬜ 未实现（`lanc build` 不接受该参数） | 14 章 §3.9.7；18 章 §8 |
| `-shared`/PIC/soname | ⬜ | 同上 |
| `#[no_mangle]` | ✅ **已实现**（2026-12-12；符号名不加 `l.` 前缀） | 18 章 AT-09 |
| `#[jni(export="...")]` | ⬜ 未实现（属性未登记；字符串参数形式本身已支持） | 18 章 AT-28 |
| target 包（NDK sysroot） | 🟡 `lanc target add` 已实现（离线装目标包）；**交叉 target 包 / NDK sysroot 本身未交付** | 14 章 §3.8.5 |

**结论**：编辑器可以先有"Android `.so` 配置项"的 **UI 骨架**，但必须标 ⬜ 且点构建时提示"语言侧尚未实现 `--crate-type cdylib`"——不许假装能出 `.so`。

### 11.3 目标命令形态（语言侧实现后）

```text
lanc build --target aarch64-linux-android --crate-type cdylib -O2 -o out/libman_foo.so src/lib.man
```

| 产出校验（编辑器只显示，不解析 ELF） | 工具 |
|---|---|
| 是 ELF、aarch64、共享对象 | `file`/`readelf -h`（用户侧；编辑器可调但不内置） |
| 导出符号存在 | `llvm-nm -D`（语言侧私有 LLVM） |
| 不链 glibc | `readelf -d` |

---

## 12. 版本协商与缺失提示

### 12.1 缺失/不可用状态

| 状态 | 检测 | UI | 允许的操作 |
|---|---|---|---|
| `NotFound` | §3.1 五步都没找到 | 启动横幅 + 状态栏红点："未找到 `lanc`" → "如何安装"（16 章）+ "手动指定路径" | 编辑/浏览/词法高亮；禁用构建/调试/格式化/包面板 |
| `ProbeFailed` | 找到了但探测失败（§3.2） | "找到 `lanc` 但无法运行：<stderr 末 20 行>" + 复制诊断按钮 | 同上 + 打开日志 |
| `Outdated`（能力缺） | 探测发现 `--target`/`--diag-format json` 不可用 | "工具链版本过旧：缺少 X" | 用可用子集（例如无 json → 只 human，且提示定位不准） |
| `Okay` | 探测通过 | 状态栏显示路径（tooltip 含能力集） | 全部 |

| 规则 | 说明 |
|---|---|
| 不自动下载 | 源文档 §11.4："可选打开语言安装器，但不把编译器塞进编辑器安装包" |
| 不静默降级 | 每一条"能力不可用"都要在对应功能入口可见（按钮置灰 + tooltip 原因），不许只在日志里 |
| 重试 | 设置页/横幅有"重新检测"按钮（重新跑 §3.2） |
| 路径变更 | 用户改 `toolchain.lancPath` → 立即重探测 + 若在运行中则提示重启 LSP（11 章） |

### 12.2 `lanc env --json`（✅ 已实现；10 字段）

**实际输出（`cli::env_json`；字段只增不改，schema=1）**：

```json
{
  "schema": 1,
  "host": "x86_64-pc-windows-msvc",
  "target": "x86_64-unknown-none",
  "version": "0.1.0",
  "commit": "<构建期注入；未注入时 unknown>",
  "llvm": "23.1.7",
  "home": "C:\\Users\\<u>\\AppData\\Local\\Man",
  "std": "C:\\Users\\<u>\\AppData\\Local\\Man\\lib\\man\\std",
  "pkgCache": "C:\\Users\\<u>\\AppData\\Local\\Man\\cache",
  "targets": ["x86_64-pc-windows-msvc"]
}
```

| 用途 | 字段 |
|---|---|
| 设置页"工具链" | `version`/`commit`/`host`/`llvm` |
| 默认 target | `target`/`targets` |
| 环境检查 | `home`/`std`/`pkgCache`（存在性/可写） |
| 版本协商（HC-08） | `version`（semver）+ `schema`（1） |

| 规则 | 说明 |
|---|---|
| 现状 | ✅ **已实现**（`lanc env --json`，10 字段；`--version`/`doctor` 也已实现，14 章 §3.8.4） |
| 用法 | 启动时调一次（2 s 超时）；字段只增不改；解析失败 → 回退 §3.2 探测 |
| 注意 | `targets` 数组在 host-only 时只有 host triple；交叉 target 包未交付（GAP-12 邻项） |
| 不做 | 编辑器不自己读 `MAN_HOME` 下文件推断版本（语言侧 `doctor` 的活） |

### 12.3 版本不匹配

| 情形 | 行为 |
|---|---|
| `env.version` 主版本与编辑器期望不符 | 警告横幅（可关闭）；**不**阻止构建（CLI 契约只承诺"落后/超前一个版本"，源文档 §1） |
| 能力探测发现缺参数 | 该功能置灰 + 原因（§12.1 `Outdated`） |
| LSP 侧 `serverInfo.man` 不匹配 | 见 11 章 §10.2（独立协商） |
| 构建因版本失败 | 错误信息里附"当前 lanc 版本/路径"（用户报 bug 时需要） |

---

## 13. 测试

### 13.1 CLI mock（不依赖真实编译器）

| 注入 | 用途 |
|---|---|
| `exitCode` | 退出码矩阵（0/1/2/信号） |
| `stdout` / `stderr` 脚本 | JSON 诊断 / human 诊断 / 空输出 / 垃圾字节 |
| `delayMs` | 超时与取消 |
| `hangForever` | 取消时必须能杀进程树 |
| `spawnChild` | 验证"杀进程树"（子进程也死） |
| `argvLog` | 断言编辑器传的参数**逐字**正确（§5.1） |
| `envLog` | 断言环境变量合并规则（§5.2） |
| `writeOutputFile` | 模拟产物生成（含"没生成"的失败） |

**Mock 形态**：一个可执行文件，读自己的 argv + 一个 JSON 脚本（`MOCK_LANC_SCRIPT`）决定行为。编辑器测试把 `toolchain.lancPath` 指向它。

### 13.2 真实 `lanc` 集成（CI 有编译器时）

| 用例 | 命令 | 断言 |
|---|---|---|
| 正常构建 | `lanc <hello> -o out -O0` | exit 0；产物存在 |
| 类型错误 | 故意 `let x: i32 = true` | exit 1；JSON 有 `E-TYPE-MISMATCH`；行列 0 基 |
| UTF-16 列 | 源码含中文标识符 | character 按 UTF-16（对齐 `check_json_reports_utf16_positions`） |
| 成功静默 | 正确源码 `--diag-format json` | stdout 为空（对齐 `check_json_is_silent_on_success`） |
| 裸机镜像 | `--freestanding` | exit 0；产物为非空 ELF |
| `fmt` | 未格式化文件 | exit 0 且内容变化；再跑一次无变化（幂等） |
| `fmt --check` | 未格式化 | exit 1 且文件未变 |
| `fmt` 词法错 | 未闭合字符串 | exit 1 且文件**未变** |
| `pkg verify` 漂移 | 改版本后 verify | exit 1 + `E-PKG-LOCK` |
| 缺 `--freestanding` 的 `--kernel-only` | — | exit 2（编辑器应拦在配置校验） |
| 版本探测 | `lanc --version` | exit 0；三行可解析（版本/LLVM/host） |
| 环境探测 | `lanc env --json` | exit 0；`schema=1`、10 字段可解析 |
| 包级构建 | 含 `mans.toml` 的包内 `lanc build` | exit 0；产物在 `target/<name>` |
| 包级运行 | `lanc run` | exit 0；退出码透传 |
| `-g` 调试信息 | `lanc -g -o app.exe src\main.man` | exit 0；产物含 `.debug_line`（`llvm-dwarfdump` 可读） |

### 13.3 退出码矩阵 / 解析 / 取消 / 缺失

| 编号 | 用例 | 期望 |
|---|---|---|
| ET-13-01 | exit 0 + 空 stdout | Build 成功，Problems 该文件清空 |
| ET-13-02 | exit 1 + JSON 2 条 | Problems 2 条，位置正确（+1 显示） |
| ET-13-03 | exit 1 + 空 stdout + stderr 文本 | Console 原文 + Problems 一条"见输出" |
| ET-13-04 | exit 2 | "内部参数错误"，**不**进用户代码 Problems |
| ET-13-05 | 进程被 kill（信号） | "编译器异常结束"，编辑器不崩 |
| ET-13-06 | JSON 前后有杂字节 | 花括号配平取出对象，解析成功 |
| ET-13-07 | JSON 非法 | 记 `E-CLI-JSON`，回退 stderr |
| ET-13-08 | stdout 两个 JSON | 只取第一个 + warn |
| ET-13-09 | 取消构建 | 进程树全死；产物被清理；UI 回到"未运行" |
| ET-13-10 | 超时 | 同取消 + "构建超时" |
| ET-13-11 | 未找到 `lanc` | `NotFound` 态；构建按钮禁用 + 安装引导 |
| ET-13-12 | 探测失败 | `ProbeFailed` + stderr 展示 |
| ET-13-13 | 参数白名单 | 构造非法配置（如 `kernelOnly` 无 `freestanding`）→ 在**发命令前**报错 |
| ET-13-14 | 路径注入 | `output` 含 `& ; " \|` → 参数数组原样传，命令仍正确执行（mock 断言 argv） |
| ET-13-15 | 并发 | 同配置两次构建 → 串行；不同配置 → 最多 2 并行 |
| ET-13-16 | 输出超限 | 5 MiB 输出 → 截断 + "查看完整日志" |
| ET-13-17 | `runAfter` | 产物执行；退出码显示；`exit 256` → 显示 0 + 提示截断 |
| ET-13-18 | 镜像 + `runAfter` | 配置校验拒绝 |
| ET-13-19 | 任务 `dependsOn` 成环 | 拒绝保存 |
| ET-13-20 | 任务命令非白名单 | 拒绝（只允许 `${lanc}`/项目内可执行） |
| ET-13-21 | 格式化词法错 | 文件未变 + 状态栏提示 |
| ET-13-22 | 格式化 CRLF | 提示"会统一为 LF"；确认后执行 |
| ET-13-23 | 包面板缺 name | 显示"缺少 name"（不猜） |
| ET-13-24 | `[workspace]` | 黄条"当前不支持" + 不提供编辑入口 |
| ET-13-25 | `lanc env --json` 解析 | 走通：`schema=1`、10 字段进设置页；未知字段忽略 |
| ET-13-26 | 只有警告（unused） | exit 0 + 一个 `severity:"warning"` 对象 → Problems 显示警告、Build 标成功（**不是**"无输出=没问题"） |
| ET-13-27 | 构建诊断 vs LSP 诊断同位置不同 code | 两条都显示（构建带 `[build]` 前缀），计数去重正确 |
| ET-13-28 | `--version` 探测失败回退 | mock 让 `--version` 退 2 → 回退冒烟探测（§3.2） |
| ET-13-29 | 包级 build/run | 含 `mans.toml` 的目录成功；无 `mans.toml` → 退 1 + 明确提示 |
| ET-13-30 | `-g` 入 argv | mock 断言 `debugInfo=true` 时 argv 含 `-g`；false 时不含 |
| ET-13-31 | 未知 flag 不透传（GAP-16） | 用户填 `extraArgs` 含未知 flag → 编辑器白名单拦截，**不**发给 `lanc` |

---

## 14. 实现落点（Man 目标模块，全部 ⬜）

| 模块（目标路径） | 职责 |
|---|---|
| `man-ide/src/build/lanc_path.rs` | 五步解析 + 路径校验（§3.1） |
| `man-ide/src/build/probe.rs` | 能力探测（§3.2）+ 缓存 |
| `man-ide/src/build/argv.rs` | 参数白名单 + 命令构造（§5.1） |
| `man-ide/src/build/runner.rs` | spawn/PTY 无关的管道、并发、取消、进程树（§5.3） |
| `man-ide/src/build/parse_json.rs` | JSON 诊断解析（花括号配平、字段校验） |
| `man-ide/src/build/parse_human.rs` | human 兜底（只做整行匹配，§5.5） |
| `man-ide/src/build/config.rs` | Build/Run 配置模型 + 校验（§4） |
| `man-ide/src/build/output_path.rs` | 输出路径规则（§4.4） |
| `man-ide/src/build/problems.rs` | 诊断合并/去重/归属（§5.4、§6.2） |
| `man-ide/src/terminal/pty_win.rs` | ConPTY 封装（15 章） |
| `man-ide/src/terminal/pty_unix.rs` | `openpty`+`fork` 封装 |
| `man-ide/src/terminal/vt.rs` | ANSI/VT 子集状态机（§7.3） |
| `man-ide/src/terminal/session.rs` | tab/尺寸/生命周期 |
| `man-ide/src/tasks/` | 模板 + 自定义任务 + matcher（§8） |
| `man-ide/src/format/` | `lanc fmt` 调用 + undo group（§9） |
| `man-ide/src/pkg/` | manifest/lock 只读展示 + `pkg` 调用（§10） |
| `man-ide/src/toolchain/` | `NotFound/ProbeFailed/Outdated/Okay` 状态机（§12） |
| `man-ide/tests/mock_lanc.rs` | Mock CLI + ET-13-* |
| `man-ide/tests/real_lanc.rs` | 真实 `lanc` 集成（CI 有编译器时跑） |

**实现顺序建议**：

1. `lanc_path` + `probe` + `argv` + `runner`（能跑 `--check`）。
2. `parse_json` + `problems` + Build/Problems 窗口（E0 的"看到定位诊断"）。
3. `config` + `output_path`（E2 的构建/运行）。
4. `format` + `pkg` + `tasks`（E2）。
5. `terminal`（E2/E3；可与 2 并行）。
6. `toolchain` 状态机（贯穿；先做 `NotFound`）。

---

## 15. 验收

| 编号 | 验收项 | 依据 | 现状 |
|---|---|---|---|
| AC-13-01 | 五个解析位置都能找到 `lanc`（含 `MAN_HOME`/`.exe`） | §3.1 | ⬜ |
| AC-13-02 | 参数逐字正确（mock argv 断言）；无 shell 拼接 | §5.1、ET-13-13/14 | ⬜ |
| AC-13-03 | 构建成功/失败/超时/取消四态正确 | §5.3/§5.4 | ⬜ |
| AC-13-04 | JSON 诊断定位准确（含中文源码 UTF-16 列） | §5.5、ET-13-02 | ⬜ |
| AC-13-05 | 成功时 Problems 清空、Build 显示产物 | §6 | ⬜ |
| AC-13-06 | 裸机镜像/内核 ELF 配置可用（不含 QEMU） | §4.2 | ⬜ |
| AC-13-07 | 未找到 `lanc` 时功能置灰且提示可行动 | §12.1 | ⬜ |
| AC-13-08 | Terminal 在 Windows(ConPTY)/Linux 都能跑 `lanc --check` 与 `git status` | §7 | ⬜ |
| AC-13-09 | 格式化：幂等、词法错拒绝、CRLF 提示、撤销一次 | §9 | ⬜ |
| AC-13-10 | 包面板只读展示正确；`pkg lock/verify` 可调用 | §10 | ⬜ |
| AC-13-11 | Android `.so` 配置存在但标注不可用（不产出假 `.so`） | §11 | ⬜ |
| AC-13-12 | ET-13-* 全部全绿（不再手写条数） | §13 | ⬜ |
| AC-13-13 | 不承诺增量编译（语言侧 GAP-11）；包级构建可用 | §5.6 | ⬜ |
| AC-13-14 | `lanc --version` / `env --json` / `doctor` 可用时正确解析并上报 | §3.2/§12.2 | ⬜ |
| AC-13-15 | `-g` 只在需要调试信息时传给编译器（DAP 行断点前置） | §4.2/§5.1 | ⬜ |
| AC-13-16 | 未知 flag 不透传（GAP-16 白名单） | §3.6/ET-13-31 | ⬜ |

---

## 16. 状态

| 部分 | 状态 | 说明 |
|---|---|---|
| CLI 契约（§3） | 🟡 | **语言侧 14 子命令已实现**（含 `build/run/env/doctor/new/target/doc/dap`）；编辑器侧 ⬜ |
| Build/Run 配置（§4） | ⬜ | 字段表可直接实现；D70 profile 语义已对齐 |
| 构建执行/解析（§5） | ⬜ | JSON 诊断契约 ✅ 可用；human 无位置 |
| 构建粒度/增量（§5.6） | 🟡 | 单文件 + 包级 `lanc build` ✅；**无增量**（语言侧 GAP-11）；`lanc test` 不存在 |
| Terminal（§7） | ⬜ | 依赖 06 章控件 |
| 任务（§8） | ⬜ | 14 子命令可进模板；`lanc test` 不可 |
| 格式化（§9） | 🟡 | `lanc fmt` ✅；LSP formatting ⬜（明确关闭） |
| 包 UI（§10） | 🟡 | `pkg lock\|verify` ✅；工作区/edition ⬜ |
| Android `.so`（§11） | ⬜ | `lanc build` 有、`--crate-type cdylib` 无（整链仍不可达） |
| 版本协商（§12） | 🟡 | `--version`/`env --json`/`doctor` ✅ 已实现；编辑器侧 ⬜ |

---

## 17. 开放问题

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| EOQ-13-01 | 包级 `lanc build` 已实现；何时支持多源文件/多入口？ | 多文件项目体验 | v1 包约定源固定 `src/main.man`；多入口是语言侧后续（GAP-11 邻项） |
| EOQ-13-02 | `lanc --version`/`env --json` 字段冻结时间（已实现 schema=1） | 版本协商 | 与 1.0 冻结一起（14 章 §3.10.4）；字段只增不改 |
| EOQ-13-03 | 输出路径默认 `out/` 是否要可配？ | 用户习惯 | 可配；默认 `out/` |
| EOQ-13-04 | 构建诊断与 LSP 诊断的合并去重规则（同位置不同 code 怎么办） | Problems 噪音 | 都显示；构建诊断带 `[build]` 前缀（§5.4） |
| EOQ-13-05 | 是否为 `lanc` 实现"官方 mock"（语言侧仓库提供） | 测试一致性 | 建议编辑器自建（语言侧 mock 会随实现漂移） |
| EOQ-13-06 | Terminal 是否支持分屏/多窗格？ | 复杂度 | v1 只多 tab |
| EOQ-13-07 | 任务系统是否允许非 `lanc` 命令（如 `git`）？ | 灵活性 vs 安全 | v1 只允许 `${lanc}` + 项目内可执行；`git` 走 Terminal |
| EOQ-13-08 | `extraArgs` 是否彻底移除？ | 逃生口 vs 安全 | 建议 v1 移除（§4.1） |
| EOQ-13-09 | 格式化是否在保存时默认开启？ | 用户体验/性能 | 默认**关**，用户显式开（避免每次保存多一次进程） |
| EOQ-13-10 | 包面板是否要"新建包"向导（写 `mans.toml`）？ | 易用性 | v1 给模板 + 预览；`lanc new` 已实现，可复用其输出 |
| EOQ-13-11 | `lanc edit` 是否要在编辑器里作为"降级编辑器"暴露？ | 冗余 | **不暴露**（编辑器自己就是编辑器） |

---

## 18. 交叉引用

| 章 | 关系 |
|---|---|
| 03 架构 | CLI 客户端在进程模型里的位置 |
| 04 协议隔离与 IPC | 子进程框架/超时/取消/日志（本章复用） |
| 05 Man 实现策略 | 模块布局、E5 清单 |
| 06 UI 框架 | Build/Problems/Console/Terminal 控件 |
| 07 主题 | Console 双流配色、ANSI 色板 |
| 08 文本编辑 | 保存、undo group、UTF-16/CRLF |
| 10 导航与 Problems | 诊断合并、跳转、快速修复 |
| 11 LSP | 保存时诊断、LSP 格式化（⬜） |
| 12 DAP | 产物形态 → launch 方式 |
| 14 项目模型 | 源文件列表、manifest、文件监听 |
| 15 跨平台 | 路径/换行/PTY/shell 差异 |
| 16 安装 | `lanc` 检测、安装引导、doctor |
| 17 性能 | 构建并发/输出上限/启动时间 |
| 18 测试 | mock 规范、CI 矩阵 |
| 19 安全 | 工作区信任、命令确认、终端 |
| 20 路线图 | E0/E2 阶段与语言侧 L6b/L6e/L7p |
| 21 契约 | 本章 §3 的 CLI 清单 = 语言侧稳定契约（14 子命令已实现；缺口见 GAP-11/16/20 邻项） |
| 22 风险/OQ | EOQ-13-* |
| 23 附录 | 命令 ID、快捷键、CLI 参数速查 |

**语言文档**：14 章（CLI 逐参数/退出码/输出通道/fmt/pkg/env/安装）、18 章 §8（CLI 总表；14 子命令）、21 章 §2.5（诊断格式实测）、22 章 GAP 台账（GAP-11/16/20）、11 章（`--run` 退出码与 panic 语义）。

---

> **本章一句话**：`lanc` 已有 **14 子命令**（含包级 `build/run`、`-g`、`env/doctor/version`、`dap`），但边界很硬——单入口 `src/main.man`、**无增量**（GAP-11）、未知 flag 静默接受（GAP-16）、**没有 `lanc test`**；编辑器的价值在于**把这些边界一条条变成用户看得见的按钮状态与提示**，而不是替编译器补一套构建系统。

