# 04 协议隔离与 IPC

> 范围：把 HC-01（编译器不绑定）与 HC-08（协议版本化）落成**可判定、可实现、可测试**的 IPC 规范：只子进程、三类通道（LSP/DAP/CLI）、帧与编码、进程管理、版本协商、并发/取消/超时、平台差异、安全、测试。
> **事实基线（2026-12-14 v2 收口）**：编辑器仓库无产品源码（只有脚手架/`AGENTS.md`）；语言侧已实现 `lanc lsp`（stdio JSON-RPC）、`lanc --check --diag-format json`、`lanc fmt/pkg/edit/audit`、**`lanc --version`/`lanc env --json`/`lanc doctor`/`build`/`run`/`dap`**；**DAP 仅 Windows x64**（行断点/继续/单步/寄存器/单帧；变量/多帧/pause/Linux 无）；`lanc test` **不存在**（测试走外部 harness）。本章据此把"已可依赖的契约"与"目标形态"分开写，**当前值一律以 `status/manifest.json` + 语言设计文档（25 文件）为准**（校准 2026-12-14），不手写数字。
> 语言侧事实只引用、不复制：语言文档 14 章（CLI/LSP/DAP 现状/帧/限制/`--version`/`env --json`）、§3.1.2（退出码）、§3.4.5（JSON 诊断 schema）、§4.2（退出码矩阵）；**22 章 GAP-01..20 + 建议 GAP-21（LSP 工程上下文与语言智能）**；**23 章（并发/GAP-03）**、**24 章（平台契约/host std/GAP-20）**。
> 标记：`✅` 已实现且有证据（仅语言侧工具）/ `🟡` 部分 / `⬜` 未实现（编辑器侧默认）/ `⚠️` 未核实或冲突。
> 编号：决策引用 22 章 `ED-##`（本章新增建议标"建议值，待 22 章登记"）；本章自有条目用 `EOQ-04-*`/`ET-04-*`（章前缀，18/22 章合并去重）。

## 1. 本章范围

### 1.1 本章管什么

1. **硬规则的可执行化**：什么叫"不 import 编译器 crate / 不读 AST / 不共享内存"，怎么检查、违规长什么样。
2. **三类通道**：LSP、DAP、CLI 的传输/编码/流/生命周期/取消/超时对比，以及"哪类需求走哪条通道"。
3. **帧规范**：stdio JSON-RPC 的 `Content-Length` 帧（含可复制的 JSON 示例）、CLI 的 JSON 输出与退出码、DAP 的帧（`lanc dap` 已存在，**仅 Windows x64**；变量/多帧/pause/Linux 无，见 12 章）。
4. **进程管理**：可执行文件定位、版本探测与协商、启动超时、崩溃重启（退避/熔断）、日志与诊断转储。
5. **并发与取消**：请求 id、代际号、同一文件串行化、超时矩阵、断线重连（重放什么、不重放什么）。
6. **平台差异**：Windows Job object/无窗口控制台/二进制管道；Linux 进程组/信号；UTF-8 与换行/BOM；子进程环境变量隔离。
7. **安全**：参数数组而非 shell 拼接、工作区信任、插件子进程权限、不可信输出的大小/深度限制。
8. **测试**：mock LSP/DAP、崩溃注入、超时/取消、版本不匹配、孤儿清理、注入 fuzz。

### 1.2 本章不管什么

| 不管的事 | 归属 |
|---|---|
| LSP 每个方法的能力矩阵、语义、编辑器侧行为细节 | 11 章 |
| DAP 每个请求的调试语义（断点/变量/调用栈/内存） | 12 章 |
| CLI 参数全量、输出解析规则、Run 配置、任务系统 | 13 章 |
| workspace/mans.toml/文件监听 | 14 章（版本探测会用到 `mans.toml` 的 `toolchain` 字段，⬜ 未实现） |
| 分层/进程模型/线程模型的整体论证 | 03 章（本章只写"跨进程那一段"） |
| Man 编码规范/E5 迁移/FFI 边界 | 05 章 |
| 语言语义与诊断码语义 | 语言文档 01–19 章 |

### 1.3 读者与前置

- 读者：`man-ide` 的 IPC/服务层实现者、评审、语言侧契约对接人。
- 前置：03 章 §3.2（进程模型）；语言文档 14 章 §3.5（LSP 现状）、§3.1.2（退出码）、§3.4.5（JSON 诊断）；本目录 11/12/13 章。

### 1.4 成功判据

| # | 判据 | 验证 |
|---:|---|---|
| 1 | 仓库任何依赖清单里都找不到编译器 crate | ET-04-01 扫描 |
| 2 | 任一子进程崩溃/挂死/乱发帧，IDE 不崩、不误报"无错误" | ET-04-05/06 |
| 3 | 每类请求都有明确超时，超时后 UI 不永久转圈 | ET-04-07 |
| 4 | `lanc` 不存在/版本未知/版本不匹配都有可行动提示 | ET-04-04 |
| 5 | 杀 IDE 后 5s 内无孤儿 `lanc` | ET-04-10（双平台） |
| 6 | 文件名/路径含 `;`、`$()`、空格、Unicode、`-` 前缀时不被解释为命令/参数 | ET-04-11 fuzz |

## 2. 硬约束映射

| 约束 | 本章落点 | 检查方式 |
|---|---|---|
| **HC-01** 编译器不绑定 | §3.1（硬规则）、§3.2（通道）、§3.4（定位/探测）、§4.6（不解析 `--emit-*` 调试输出） | ET-04-01/02：依赖扫描 + 符号扫描 + 不出现共享内存 API |
| **HC-08** 协议版本化 | §3.4.2（探测/协商）、§4.4（版本矩阵） | ET-04-04 |
| **HC-04** 双平台 | §3.6（Windows/Linux 进程与管道差异）、§4.5（错误码） | ET-04-09/10 |
| **HC-09** 源码边界 | §3.4.1（只调外部可执行文件，不复制源码/不用路径依赖） | 仓库扫描（无 `../`、无 submodule） |
| **HC-10** 缺能力就停 | §3.4.2（未知版本策略）、§4.4（能力缺失时的降级） | 评审 + 21 章登记 |
| **HC-11** 无遥测/离线 | §3.4.5（日志只落本地）、§3.6.4（环境变量白名单，不注入追踪变量） | ET-04-12 |
| **HC-12** 不做 Electron | §3.4（子进程模型与 UI 技术无关；换 UI 不改 IPC） | 源文档成功标准 5 评审 |

**本章的硬规则（违反 = P0/P1，见每条）**：

- **IP-1（P0）**：`lanc` 只能以**子进程 + 版本化协议**接入；不得静态/动态链接其产物，不得 `dlopen`/`LoadLibrary`。
- **IP-2（P0）**：不得读编译器中间产物作为 API：`--emit-ir`/`--emit-mir`/`--emit-asm` 是**调试输出**（语言侧 OQ-14-01 已裁决：保持 `--emit-*`、**不存在 `--emit`**，见语言 14 章与 22 章 GAP-16），编辑器**不解析**。
- **IP-3（P1）**：不依赖未文档化输出：只消费语言文档 14/18 章列出的字段；新增字段允许，字段缺失/口径变化按"协议违规"处理。
- **IP-4（P1）**：不向子进程发明私有 env/CLI 开关（除非 21 章登记并被语言侧实现）。
- **IP-5（P0）**：不通过 shell 启动任何子进程；一律 argv 数组。

## 3. 规范正文

### 3.1 硬规则：只子进程 + 版本化协议

#### 3.1.1 允许 / 禁止清单

| 允许 | 禁止 |
|---|---|
| `spawn` 可执行文件 `lanc` / `lanc lsp` / `lanc dap`（目标） | 在依赖清单里加 `l-frontend`/`l-hir`/`l-mir`/`l-types`/`l-borrow`/`l-codegen-llvm`/`lanc` 的库依赖 |
| 通过 stdio 帧交换 JSON-RPC；通过 exit code 判成败 | 复用编译器内部类型（`TyId`/`Mir`/`Hir`）或复制其源码 |
| 读 `lanc --check --diag-format json` 的 **stdout JSON** | 读 `--emit-ir`/`--emit-mir` 文本并从中抽信息 |
| 调 `lanc fmt` 改文件（编辑器只当"格式化命令"） | 把编译器 crate 编成 cdylib 再 FFI 进来 |
| 用进程退出码/信号判断崩溃 | 共享内存（`mmap`/`CreateFileMapping`/`shm_open`）传编译器结果 |
| 与插件进程用自定协议 | 把编译器放进插件进程里"顺便"调用（同样是绑定） |

#### 3.1.2 违规示例（长什么样）与后果

```toml
# ❌ 违规 1：依赖清单直接引用编译器 crate
[dependencies]
l-hir = { path = "../Man语言开发/crates/l-hir" }   # HC-01 + HC-09 双违反
```

```rust
// ❌ 违规 2：bootstrap 里把编译器当库用
use l_hir::check;                       // 编译期耦合，版本锁定，崩溃同进程
let mir = l_mir::lower(&hir);           // 读 AST/内部结构的等价物
```

```text
❌ 违规 3：从调试输出抽信息
lanc --emit-mir x.man | grep "bb0"      # MIR 文本格式不是契约（09 章；语言 14 章 OQ-14-01）
❌ 违规 4：共享内存
CreateFileMapping("man-mir-<pid>") + 编译器写入 → 编辑器读取
❌ 违规 5：把 lanc 的 stdout 当"无错误"的唯一判据
exit=1 且 stdout 为空 → 判定"没有诊断"        # 实际是工具链失败（§3.3.3）
```

**后果**：① 被违反时 IDE 会与编译器版本死锁（用户升级工具链即全崩）；② 崩溃隔离失效（一次编译器 panic = 丢全部编辑）；③ 源文档成功标准 5"换实现不需要改协议"不成立。

#### 3.1.3 检查方法（必须落地成脚本，不能靠自觉）

| # | 检查 | 命令/方法 | 失败条件 |
|---:|---|---|---|
| C1 | 依赖清单 | 扫 `mans.toml`/`mans.lock`/任何 `Cargo.toml`/`package.json`/lock 文件的依赖名 | 与编译器 crate 名集合有交集 |
| C2 | 源码符号 | `grep -rn "l_hir\|l_mir\|l-types\|l_codegen\|l-frontend\|Man语言开发" src/` | 任何命中 |
| C3 | 路径越界 | 扫依赖里的 `path = "../"`、submodule、junction | 任何命中（HC-09） |
| C4 | 二进制检查 | 对 IDE 产物列符号/依赖（`llvm-nm`/`dumpbin`/`ldd`），查是否含编译器符号或 `lanc` 静态代码 | 命中 `l.<...>` 编译器的 MIR 符号或编译器 crate 符号 |
| C5 | 共享内存 | `grep -rn "mmap\|shm_open\|CreateFileMapping\|MapViewOfFile" src/` | 任何命中（除非是平台层文档化的、与编译器无关的用途，需白名单注释） |
| C6 | 调试输出 | `grep -rn "emit-ir\|emit-mir\|emit-asm" src/` | 除"用户手动查看/保存到文件"外任何解析用途 |

> C1/C2 的名单与语言文档 16 章（crate 地图）对齐；新增 crate 时先更新名单再实现。

### 3.2 三类通道对比

| 维度 | **LSP**（`lanc lsp`） | **DAP**（`lanc dap` 🟡 仅 Windows x64） | **CLI**（`lanc build/run/fmt/pkg/env/doctor`） |
|---|---|---|---|
| 传输 | stdio（stdin/stdout） | stdio（目标形态，同 LSP 帧） | stdout/stderr + 退出码 |
| 编码 | UTF-8 JSON + `Content-Length` 帧 | 同 LSP 帧（DAP base protocol） | stdout：`--diag-format json` 时纯 JSON；否则人读文本 |
| 流 | 长驻、双向、异步、有 `id` 请求/通知 | 长驻、双向、`seq`/`request`/`response`/`event` | 短命、单向输出、结束即退出 |
| 生命周期 | initialize → initialized → … → shutdown → exit | launch/attach → … → disconnect/terminate | 每次任务一个进程 |
| 取消 | `$/cancelRequest`（⚠️ 语言侧未实现，§3.5.4） | `cancel` 请求（目标） | 杀进程树（SIGTERM→SIGKILL） |
| 超时 | 每请求（§4.3） | 启动/断点/求值（§4.3） | 由用户取消；无硬超时 |
| 编辑器用途 | 诊断/**hover/inlay hint**/格式化的**结构化**来源（completion/definition 等 ⬜ → **GAP-21**） | 断点/单步/寄存器/单帧（12 章现状；变量/调用栈/反汇编为后续） | 构建/运行/格式化/包校验/环境探测/**批量检查**（**无 `lanc test`**） |
| 现状 | ✅ 已实现（14 章；能力面见 GAP-21） | 🟡 已存在但**仅 Windows x64**（12 章） | ✅ 已实现（14 章；14 子命令，无 `test`） |

**选路规则**：

1. 需要**位置**的结构化信息 → LSP（唯一）。
2. 需要**运行/产物/退出码** → CLI。
3. 需要**运行时状态**（断点/变量） → DAP。
4. 一件事能用两条通道做时：**编辑期用 LSP，构建期用 CLI**；两者结果冲突时以"离用户更近的那次操作"为准，并在 UI 标注来源。

### 3.3 帧与编码

#### 3.3.1 LSP 帧格式（✅ 已实现，编辑器必须严格对齐）

```text
Content-Length: 123\r\n
\r\n
{...123 字节的 UTF-8 JSON...}
```

- **`Content-Length` 是字节数**（不是字符数），与 body 的 UTF-8 字节长度**逐字节相等**；示例见下。
- 头结束标志是**空行**（`\r\n\r\n`）；其它头字段被忽略（语言侧只读 `Content-Length`，`crates/lanc/src/lsp.rs:276-295`）。
- **缺 `Content-Length` = 丢帧**；当前语言侧实现读到 EOF 就结束循环并**退 0**（⚠️ 编辑器必须把"子进程提前退出"当崩溃，不能当正常结束）。
- body 必须**合法 UTF-8**：`String::from_utf8` 失败 → 帧被丢弃 → 循环结束（⚠️ 等价于崩溃）。
- 数字序列化：整数值输出为整数（`1` 不是 `1.0`），编辑器解析时不得依赖浮点；语言侧单元测试 `roundtrip_numbers_stay_integers` 锁定这条。

**完整示例（请求 → 响应 → 通知）**：

```jsonc
// 编辑器 → lanc lsp（请求；注意 Content-Length 是下面这一行的 UTF-8 字节数）
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":12345,"rootUri":"file:///C:/work/demo","capabilities":{}}}
```

```jsonc
// lanc lsp → 编辑器（响应；以下为真实能力的近似，见 lsp.rs:333-351）
{"jsonrpc":"2.0","id":1,"result":{"capabilities":{"textDocumentSync":1,"documentFormattingProvider":false},"serverInfo":{"name":"lanc-lsp","version":"0.1.0"}}}
```

```jsonc
// lanc lsp → 编辑器（通知；诊断来自 spawn 的 `lanc --check --diag-format json`）
{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///C:/work/demo/src/main.man","diagnostics":[
  {"range":{"start":{"line":5,"character":17},"end":{"line":5,"character":23}},
   "severity":1,"code":"E-TYPE-MISMATCH","source":"lanc","message":"`x` 的初始值需要 `i64`，却得到 `str`\n\n帮助：Man 不做隐式转换；需要时用 `as` 显式转换"}]}}
```

**位置口径（必须写死）**：`line`/`character` 都是 **0 基**，`character` 是 **UTF-16 码元**（语言文档 14 章 §3.4.5；中文 1 码元、emoji 2 码元）。编辑器文本模型必须能同时给 `(line, utf16_col)` 与 UTF-8 字节偏移；**LSP 路径只用 `line/character`，不用 `startByte/endByte`**（字节偏移仅用于 CLI 直读文件的场景，见 §3.3.3）。

#### 3.3.2 消息类型与错误

| 类型 | 有 `id` | 期望回应 | 编辑器处理 |
|---|---|---|---|
| 请求 | 是 | 响应（result 或 error） | 登记到在飞表；超时/取消见 §3.5 |
| 通知 | 否 | 无 | 不登记；`publishDiagnostics` 是通知 |
| 响应 | 是（回填） | — | 按 `id` 配对；`id` 不匹配 = 协议违规 |
| 错误响应 | 是 | — | `code`/`message` 记录；`-32601` 表示"该方法不支持"，必须**降级**而不是报错给用户 |

- 语言侧对**带 `id` 的未知方法**返回 `{"error":{"code":-32601,"message":"不支持的方法：<method>"}}`（14 章 §3.5.2）→ 编辑器**启动时用能力探测决定发不发**，不要靠报错试探。
- 语言侧对**未知通知**静默忽略（同上）→ 编辑器不得依赖"通知被处理"来推进状态。
- 坏 JSON：语言侧当前 `continue` 丢帧、不回 `-32700`（14 章 §5.2 第 7 条）→ 编辑器侧必须给自己的解析器严格模式，**不**依赖服务端报错。

#### 3.3.3 CLI 通道（✅ 已实现）

```powershell
lanc --check --diag-format json src\main.man     # stdout: {"diagnostics":[...]}；成功时零输出；退出码 0/1/2
lanc --version                                   # ✅ 已实现：三行（版本/LLVM/host；commit 可能为 unknown，GAP-16）
lanc env --json                                  # ✅ 已实现：10 字段（schema/host/target/version/commit/llvm/home/std/pkgCache/targets）
lanc build / run / fmt / pkg / doctor            # ✅ 已实现（14 子命令；**没有 `test`**；参数矩阵见 13 章）
```

> **探测单一源**：版本/环境以 `lanc env --json` 为主（✅），`--version` 为备（✅）；**不得**用 `lanc lsp` 的 `serverInfo.version` 当工具链版本（语言侧硬编码 `0.1.0`，与 `--version` 不同源；语言 14 章 G-12 / GAP-16）。

| 项 | 规范 | 依据 |
|---|---|---|
| stdout 纯净 | JSON 模式下 stdout **只有** JSON；人读信息走 stderr | 语言文档 14 章 T-2 |
| 成功 = 零输出 | `--check --diag-format json` 成功时**不打印空对象** | 14 章 §3.4.5（`check_json_is_silent_on_success`） |
| 退出码 | 0 成功 / 1 编译失败 / 2 用法或 IO | 14 章 §3.1.2 |
| 位置 | 0 基行、UTF-16 列 + `startByte/endByte`（UTF-8 半开） | 14 章 §3.4.5 |
| 顶层键 | 只有 `diagnostics`（不是 JSON-RPC 包封） | 同上 |

**编辑器判定表（防"把工具链故障当没错误"）**：

| 退出码 | stdout | 判定 | UI |
|---:|---|---|---|
| 0 | 空 | 无诊断 | Problems 清空该文件，标 `Fresh` |
| 0 | 有 JSON（`diagnostics: []`） | 无诊断（冗余但合法） | 同上 |
| 1 | 有 JSON | 有诊断 | 按严重度展示 |
| 1 | 空 | **工具链失败**（不是"无诊断"） | 显示 `E-IDE-CLI-001` + stderr 摘要 + "查看日志" |
| 2 | 任意 | 用法/IO 错误（含"未知选项被当文件名"） | 显示退出码 + stderr；不重试 |
| 被信号杀 | 任意 | 崩溃/被取消 | 区分"用户取消"与"崩溃"（§3.4.4） |

> ⚠️ 语言侧已知粗糙点（语言 14 章 §3.1.4 / **22 章 GAP-16**）：**未知全局 flag 被静默忽略**（`--emit=ir`/`--bogus` 退出码 0，不报错）；多输入文件静默覆盖；`--target bogus-none` 无白名单；`--version` 的 commit 可能为 `unknown`。**`lanc --version`/`env --json`/`doctor` 已实现，不要再把"被当文件名"当现状**（以 status 为准）。编辑器必须：① 只传**已实现**的选项（14 子命令/参数表见语言 14 章）；② 探测以 `env --json` 为准并容忍 GAP-16（不能靠退出码判断"选项是否支持"）；③ 目标/版本未知时显示 `(未知)` 而不是猜。

#### 3.3.4 DAP 帧（目标形态；`lanc dap` 已存在但仅 Windows x64）

- 帧格式**与 LSP 相同**（`Content-Length` 头 + JSON body）；消息形状是 DAP base protocol：

```jsonc
{"seq":1,"type":"request","command":"initialize","arguments":{"adapterID":"man-dap","linesStartAt1":false,"columnsStartAt1":false,"pathFormat":"path"}}
{"seq":1,"type":"response","request_seq":1,"success":true,"command":"initialize","body":{}}
{"seq":2,"type":"event","event":"stopped","body":{"reason":"breakpoint","threadId":1}}
```

- **位置口径**：DAP 允许 `linesStartAt1`/`columnsStartAt1` 协商；为与 LSP 一致，编辑器请求 **0 基/0 基**（`linesStartAt1=false`、`columnsStartAt1=false`），并**在握手后校验**适配器是否遵守；不遵守 = 协议违规，不自行换算。
- 现状（以 status 为准）：`lanc dap` **已存在但仅 Windows x64**——行断点/继续/单步/寄存器/单帧；**变量/多帧/pause/Linux 无**，capability 大部分 false，非 Windows 直接报错（12 章现状）。编辑器不得承诺跨平台/变量/多帧，也不写"假 DAP"。

### 3.4 进程管理

#### 3.4.1 可执行文件定位（顺序固定，不许"猜"）

| 优先级 | 来源 | 例子 | 校验 |
|---:|---|---|---|
| 1 | 用户显式设置（设置项 **`toolchain.lancPath`**） | `C:\Users\u\AppData\Local\Man\bin\lanc.exe` | 路径存在 + 可执行 + 冒烟（§3.4.2） |
| 2 | `MAN_HOME` | `%MAN_HOME%\bin\lanc.exe` / `$MAN_HOME/bin/lanc` | 同上 |
| 3 | `PATH` | Windows 按 `PATH`+`PATHEXT`（只接受 `.exe`）；Linux 按 `PATH`+可执行位 | 同上 |
| 4 | 平台默认安装位置 | Windows `%LOCALAPPDATA%\Man\bin\lanc.exe`；Linux `/usr/local/bin/lanc`、`/usr/bin/lanc` | 同上 |

**规则**：

- **不搜索当前工作目录**（Windows 上 `CreateProcess` 的搜索顺序会命中工作区里的同名 exe → 代码执行风险）。
- **不搜索编辑器安装目录（含 `../bin`）**：编辑器安装包不带编译器（源文档 §11.4），在该目录找到的 `lanc` 一定是错的。
- **工作区里出现的 `lanc` 默认不可执行**：只有用户显式信任工作区并在设置里指定才允许（19 章工作区信任）。
- Windows 后缀 `.exe` 显式补全；Linux 校验 exec 位（否则报 `E-IDE-PROC-002` 而不是"找不到"）。
- **解析符号链接后必须仍在"允许的安装根"内**（`MAN_HOME`/PATH 目录），否则拒绝并提示。
- **LLVM 属于语言安装**（D53）：编辑器**不安装、不捆绑** LLVM/LLD/std；找不到 `lanc` 时引导用户安装 **Man 语言 full 包**，不要求用户单独装 LLVM。

#### 3.4.2 版本探测与协商（已实现，但受 GAP-16 约束）

| 探测手段 | 命令/来源 | 语言侧现状（2026-12-14 校准） | 可信度 |
|---|---|---|---|
| 结构化环境 | `lanc env --json` | **✅ 已实现**（10 字段；14 章 §3.8.4）；注意 `std`/`targets` 只是环境描述，**不等于 std 已存在**（24 章 GAP-20） | **唯一权威**（`schema/host/target/version/commit/llvm/home/std/pkgCache/targets`）；`schema` 不认识时降级 |
| 版本串 | `lanc --version` | **✅ 已实现**（三行：版本/LLVM/host；`commit` 可能为 `unknown` —— **GAP-16**） | 人读备选；机器读优先 `env --json`（`--version --json` 未实现） |
| LSP 服务端信息 | `initialize` 响应的 `serverInfo.version` | ✅ 有，但**硬编码 `"0.1.0"`**（14 章 §3.5.1/G-12；**GAP-16**：与 `--version` 不同源） | **不可作为工具链版本**，只记日志 |
| 可用性冒烟 | `lanc --check --diag-format json <内置片段>` | ✅ 可用 | 证明"可执行且能工作"，不证明版本 |

**探测流程（现状）**：

```text
1. 定位到可执行文件（§3.4.1）
2. 试 `env --json`（✅）→ 成功则得全字段，结束；`schema` 不认识 → 部分已知
3. 否则试 `--version`（✅）→ 得版本串（无 host/target 细节、commit 可能 unknown）
4. 否则 `lanc lsp` 握手（initialize，5s 超时）→ 拿到 capabilities + serverInfo（版本不可信）
5. 冒烟 `--check`（1 次，<2s）→ 证明不是坏二进制
6. 结论：已知 / 部分已知 / Unknown；UI 显示 `lanc (版本未知)` 并允许继续
```

> **GAP-16 风险**：语言侧**未知全局 flag 被静默忽略**（`--emit=ir`/`--bogus` 退出码 0）→ 编辑器**不得**用"试一个 flag 看是否报错"来探测能力；只按语言 14 章列出的已实现命令/参数调用（`env --json` 为唯一结构化源）。

**协商原则（ED-31 建议，待 22 章登记；"三级退化探测"本身是 ED-23）**：**能力优先、版本为辅**。

- 以服务端返回的 `capabilities` 决定发不发某个请求（缺某能力就不发，不靠 `-32601` 试探）；当前 **completion/definition/references/rename/semanticTokens/codeAction/documentSymbol 缺 → 语言 GAP-21**。
- 版本号只用于：提示"IDE 期望 Y、实际 X"、决定是否启用"新字段"解析（新字段可忽略）。
- **拒绝的唯一条件**是"协议层不兼容"：帧格式/位置口径/必需方法缺失。版本串不同**不拒绝**（源文档 §1：IDE 可落后/超前一个版本）。

#### 3.4.3 启动超时与握手

| 阶段 | 超时 | 超时后 |
|---|---|---|
| `spawn`（到进程存在） | 5s（首启 + 杀软扫描可放宽到 15s，仅首次） | `E-IDE-PROC-001`，提示"启动失败/被拦截" |
| `initialize` 往返 | 5s | `E-IDE-IPC-002`，杀进程，状态 `Failed` |
| `initialized` 后首个 `didOpen` 的诊断 | 不阻塞启动（异步） | 不报错，UI 显示"分析中" |
| `shutdown` | 2s | 强杀，记日志 |

#### 3.4.4 崩溃识别与重启策略

**崩溃分类**（必须先分类，再决定重不重启）：

| 现象 | 分类 | 证据 |
|---|---|---|
| spawn 失败 | 不可用 | 错误码 + 路径 |
| 握手前 EOF / 立即退出 | 启动崩溃 | 退出码 + stderr 尾 |
| 握手中返回错误对象 | 协议不兼容 | `error.code` |
| `initialize` 超时 | 挂死 | 无响应 |
| 运行期 EOF | 崩溃 | 退出码/信号 + stderr 尾 |
| 收到非法帧/`id` 不匹配 | 协议违规（P0 级 bug，可能是 IDE 侧） | 帧摘要 |
| 请求超时但连接仍活 | 挂死/慢 | 超时统计 |

**重启策略（= ED-24，22 章 §3.4）**：

```text
退避序列：0.5s → 1s → 2s → 4s → 8s（上限 8s）
窗口：60s 内最多 5 次
熔断：同一崩溃签名（退出码 + stderr 最后一行归一化）连续 3 次 → Disabled（不自动重启）
恢复：用户点"重启语言服务"或改设置/换工具链后清零计数
不自动重启：用户主动关闭项目、协议不兼容、熔断后
```

- 重启后**不重放旧请求**（旧请求统一以 `E-IDE-IPC-006` 失败）；重新 `initialize` + 对每个打开文档重发 `didOpen`（带当前文本）。
- 重启**不清空** Problems，而是把旧诊断标 `Stale`（03 章 §3.4.1）。

#### 3.4.5 日志与诊断转储（本地、无遥测）

| 平台 | 日志根 |
|---|---|
| Windows | `%LOCALAPPDATA%\ManIDE\logs\` |
| Linux | `$XDG_STATE_HOME/man-ide/logs/`，回退 `~/.local/state/man-ide/logs/` |

| 文件 | 内容 | 轮转 |
|---|---|---|
| `ipc.log` | 每次 spawn 的 argv/cwd/env 差异、状态迁移、超时、取消、崩溃分类 | 10MB × 5 |
| `lanc-lsp.log` | 子进程 stderr 原样（不丢行） | 10MB × 3 |
| `crash-<ts>\` | 崩溃现场：最后 200 条消息摘要（方向/方法/id/字节数，**正文截断**）、子进程 stderr 尾 500 行、工具链探测结果 | 保留 5 份 |

**日志规则**：① 不记录文档全文（可记录长度/哈希/前 200 字节）；② 不记录环境变量值（只记录键名与长度）；③ "导出诊断包"由用户显式触发，导出 zip 只含上述文件 + 版本信息，**不联网**（HC-11）。

### 3.5 并发与取消

#### 3.5.1 请求 id 与代际号

- **每个连接一个单调递增 `u64` id**（从 1 开始，不复用、不回收）；重连 = 新连接 = 新 id 空间（避免错配）。
- 每条请求登记 `Pending { method, deadline, doc_id, gen }`；响应必须能按 `id` 精确配对，否则按协议违规处理。
- **代际号** `gen` 按文档自增：每次编辑 `gen += 1`；诊断/符号结果带回 `gen`，落后即丢弃（03 章 §3.3.3）。

#### 3.5.2 同一文件的串行化

| 规则 | 说明 |
|---|---|
| 单通道单写者 | 每个子进程一个写线程/队列，保证 `didOpen → didChange* → didClose` 的**发送顺序**与调用顺序一致 |
| 每文档最多 1 个在飞 `didChange` | 新编辑只更新"最新文本 + gen"；在飞返回后再发下一批（§3.3.3 合并） |
| `didOpen` 必须先于任何 `didChange`/请求 | 未 open 的文档不发请求 |
| `didClose` 后不再发该文档任何消息 | 迟到的在飞响应按 `gen` 丢弃 |
| 跨文档可并行 | 不同文档的请求互不阻塞（服务端若单线程则自然排队，编辑器不做全局锁） |

#### 3.5.3 超时矩阵

| 请求类 | 软预算（UI 提示"分析中"） | 硬超时（判失败） | 超时后 |
|---|---:|---:|---|
| 诊断（`didChange`→`publishDiagnostics`） | 200ms（EP-02） | 5s | 旧诊断标 `Stale`，记一次超时 |
| 补全（目标） | — | 500ms | 关闭补全弹窗（不报错） |
| hover/签名/定义（目标） | — | 1s | 不显示，状态栏无提示 |
| 文档符号/工作区符号（目标） | — | 5s | 提示"符号索引不可用" |
| 格式化（`textDocument/formatting`；当前 `documentFormattingProvider=false`） | — | 3s | 提示"用 `lanc fmt`"（走 CLI） |
| 索引（后台） | — | 无硬超时 | 可取消，进度可见 |
| CLI 构建/运行 | — | 无硬超时 | 用户可取消（杀进程树） |
| DAP 启动/断点（目标） | — | 10s | 调试会话失败并提示 |

#### 3.5.4 取消

- **第一层（必须）**：客户端丢弃——`gen` 过期即忽略结果；在飞表按超时清理。
- **第二层（可选）**：协议取消——LSP `$/cancelRequest`。⚠️ 语言侧对未知通知**静默忽略**（14 章 §3.5.2），所以现在发出去没有效果；**能力探测到支持后才发**，否则不发（避免制造噪声日志）。
- **第三层（兜底）**：进程级——同一服务连续超时 ≥3 次，允许重启服务（走 §3.4.4 的退避）。

#### 3.5.5 断线重连（重放什么、不重放什么）

| 重放 | 不重放 |
|---|---|
| `initialize`/`initialized` | 已发出的旧请求（一律失败） |
| 每个打开文档的 `didOpen`（当前文本 + 当前 gen） | 历史 `didChange`（无意义，且会制造过期诊断） |
| 用户设置的配置通知（若语言侧支持，⬜） | 旧的 `$/cancelRequest` |

### 3.6 平台差异

#### 3.6.1 Windows

| 项 | 规范 |
|---|---|
| 进程容器 | Job object + `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`；主进程崩溃时句柄关闭 → 子树被杀 |
| 控制台窗口 | 一律 `CREATE_NO_WINDOW`（编译器子进程不需要控制台）；终端面板另走 ConPTY |
| 管道模式 | **二进制**（不做 CRLF 翻译）；帧正确性的前提；用含 `\r\n` 的正文做回归 |
| 路径 | 支持 UNC 与长路径；传给 `lanc` 前用绝对路径；`\\?\` 前缀的兼容性需实测（⚠️ 语言侧未测） |
| 搜索 | 不依赖 `cmd`/`where`；`PATH` 由进程环境显式给出 |
| 杀软 | 首次 spawn 可能 >1s；只放宽"首次"超时，不放宽常态 |

#### 3.6.2 Linux

| 项 | 规范 |
|---|---|
| 进程组 | 子进程 `setpgid(0,0)`；终止 `kill(-pgid, SIGTERM)` → 宽限 2s → `kill(-pgid, SIGKILL)` |
| 父死子亡 | `prctl(PR_SET_PDEATHSIG, SIGTERM)` 兜底（父被 `SIGKILL` 时仍生效） |
| SIGPIPE | **必须忽略**：写已死子进程应得到 `EPIPE` 错误，而不是让 IDE 被信号杀死 |
| 可执行位 | 找不到 exec 位 → `E-IDE-PROC-002`（"存在但不可执行"），不报"找不到" |
| shell | 不假设 `bash`；终端面板才探测 shell（13 章） |

#### 3.6.3 编码与换行（必须显式，不许依赖默认）

| 项 | 规范 | 依据/风险 |
|---|---|---|
| 协议编码 | 强制 UTF-8，严格模式；非法 UTF-8 → 协议违规 | 语言侧 `from_utf8` 失败即丢帧（`lsp.rs:294`），等价崩溃 |
| 文本模型 | 编辑器内部统一 **LF** + 记录原文件换行风格 | 保存时按原风格写回（08 章） |
| 发给 LSP 的文本 | 编辑器内存文本（LF），**不含 BOM** | 位置以发出的文本为准；`didOpen` 后所有位置都相对它 |
| 磁盘文件 BOM | 读入时剥离、保存时按原文件是否带 BOM 决定 | 语言侧词法支持 BOM（AGENTS 实测记录） |
| `startByte/endByte` | 只在"直接对磁盘文件跑 CLI"时使用；LSP 路径不用 | BOM/换行差异会让字节偏移错位 |
| Windows 控制台输出 | 子进程 stderr 按 UTF-8 解码（失败则替换字符） | 不因乱码中断日志 |

#### 3.6.4 子进程环境变量隔离

| 类别 | 变量 | 处理 |
|---|---|---|
| 必传 | `PATH`、`HOME`/`USERPROFILE`、`TEMP`/`TMPDIR`、`LANG`/`LC_ALL`、`SYSTEMROOT`/`WINDIR` | 原样传（缺 `SYSTEMROOT` 会让 Windows 进程起不来） |
| 工具链 | `MAN_HOME`、`MAN_STD`、`MAN_PKG_CACHE`、`MAN_TARGET` | 若编辑器探测到则显式传（14 章 §4.3） |
| **清除** | `LD_PRELOAD`、`LD_LIBRARY_PATH`、`DYLD_*`、`NODE_OPTIONS`、`PYTHONPATH`、`RUSTC_WRAPPER`、`*_PROXY` | 不许进入编译器子进程（依赖/代理污染，且默认离线） |
| 禁止新增 | 任何编辑器私有 `MAN_IDE_*` | 除非 21 章登记且语言侧实现（IP-4） |

- **cwd**：workspace 根；单文件模式用文件所在目录。
- **关键事实**：`lanc` 从**主文件所在目录**加载同目录 `.mans`（07 章 §3.1.2），所以 cwd 不决定库可见性，**主文件路径**才决定。LSP 当前把文档写到 `%TEMP%\man_lsp\<hash>.man` 再 `--check`（`lsp.rs`）→ **工程目录的 `.mans` 对 LSP 不可见**、诊断归属也不是工程真实路径。**2026-12-14 起统一登记为语言侧 GAP-21（LSP 工程上下文与语言智能；含临时 uri、`didChange` 全量、诊断无 `tags`/`version`、无 completion/definition/rename/semanticTokens/codeAction/documentSymbol）**；编辑器侧只做反查/降级（`EOQ-04-03`），不得自造。

### 3.7 安全

#### 3.7.1 命令注入防护（P0）

| 规则 | 反例 | 正例 |
|---|---|---|
| 用 argv 数组，绝不拼 shell 字符串 | `spawn("cmd /c lanc " + path)` | `spawn(absolute_lanc, ["--check", "--diag-format", "json", abs_path])` |
| 不通过 `bash -c`/`sh -c`/`cmd /c` | `sh -c "lanc fmt $file"` | 直接 exec |
| 路径先绝对化并校验存在 | 拼接相对路径 | `canonicalize` 后检查仍在 workspace 内（保存类操作） |
| 拒绝被解释成选项的参数 | 相对路径 `-rf.man` | 绝对路径（Win `C:\...`、Linux `/...`）永不以 `-` 开头 |
| 不经 shell 展开通配符/变量 | `lanc fmt *.man` | 编辑器自己枚举文件再逐个传 |

#### 3.7.2 工作区信任（19 章）

- 未信任工作区：**不自动执行**构建任务、不加载插件、不采用工作区内配置的 `lanc` 路径、不自动跑 formatter。
- 信任是一次性显式动作，按**路径 + 内容指纹**记录；路径复用但内容变化需重新确认（19 章定细则）。

#### 3.7.3 插件子进程权限

- 独立进程 + 独立 Job/进程组（插件崩溃不得带走 IDE 或编译器）。
- manifest 声明权限（文件/进程/网络/命令）；**默认无网络**（HC-11）。
- 插件**不得**直接 `spawn lanc`（必须经编辑器代理），否则插件绕过权限与版本协商。

#### 3.7.4 不可信输出（编译器/插件都是不可信输入）

| 限制 | 值 | 超限行为 |
|---|---:|---|
| 单帧最大字节 | 64 MiB | 丢弃连接 + `E-IDE-IPC-007`（记日志，不弹窗轰炸） |
| JSON 嵌套深度 | 128 | 解析失败，按协议违规 |
| 单字符串最大 | 16 MiB | 同上 |
| 单文件诊断条数 | 10,000 | 截断 + UI 提示"诊断过多已截断" |
| 单行输出长度 | 1 MiB | 截断并标记 |

## 4. 表格与接口

### 4.1 编辑器 ↔ `lanc lsp` 方法矩阵（能力优先）

> **完整方法矩阵、优先级与阻塞阶段以 21 章 §5.2（`LSP-01`…`LSP-27`）为准**；本表只列"IPC 层必须知道的差异"，避免两处漂移。**2026-12-14 起**：LSP 语言智能缺口统一映射语言侧 **GAP-21（LSP 工程上下文与语言智能；见语言 22 章/17 章）**；编辑器只反查/降级，不自造分析器。

| 方法 | 方向 | 语言侧现状（2026-12-14 校准；以 status 为准） | 编辑器行为 |
|---|---|---|---|
| `initialize` | 请求 | ✅ 回 `capabilities`+`serverInfo`（`textDocumentSync:1` 全量、`documentFormattingProvider:false`；**hover/inlay hint 能力已提供**；`serverInfo.version` 硬编码 `0.1.0`） | 记录能力指纹；据此决定后续发什么 |
| `initialized` | 通知 | ✅ 忽略 | 发一次 |
| `shutdown` | 请求 | ✅ 记状态回 `null` | 退出流程第一步 |
| `exit` | 通知 | ✅ 未 shutdown 就 exit → 退 1 | 必须在 `shutdown` 之后发 |
| `textDocument/didOpen` | 通知 | ✅ 写临时文件→spawn `--check`→推诊断；**uri 为 `%TEMP%\man_lsp\*.man`（GAP-21）** | 每次打开必发；携带全文（LF、无 BOM）；本地维护 真实路径↔临时 uri 反查 |
| `textDocument/didChange` | 通知 | ✅ **全量**（取 `contentChanges[0].text`；`textDocumentSync=1`） | 只发全文；不尝试增量（服务端不支持；**GAP-21**） |
| `textDocument/didClose` | 通知 | ⬜ 未处理（语言 14 章方法表未列；GAP-21） | 仍然发（服务端忽略无害），本地清在飞表 |
| `textDocument/publishDiagnostics` | 通知（服务端） | ✅ 推送；**无 `tags`、无 `version`（GAP-21）** | 按 `gen` 过滤；标 `Fresh/Stale`；未使用灰按 `code` 兜底 |
| `textDocument/hover` | 请求 | ✅ **已实现**（以 status 为准） | 能力可用则显示；结果按 `gen` 丢弃过期 |
| `textDocument/inlayHint` | 请求 | ✅ **已实现**（以 status 为准） | 同 hover；语言侧关闭时按能力探测 |
| `textDocument/completion` | 请求 | ⬜ 无 `completionProvider` → **GAP-21** | 能力缺失 → 不发请求（补全先由词法候选降级，见 10 章） |
| `textDocument/definition` / `references` / `rename` / `codeAction` | 请求 | ⬜ 无 → **GAP-21** | 同上；跳转先由本地索引/文本搜索降级 |
| `textDocument/documentSymbol` / `workspace/symbol` | 请求 | ⬜ 无 → **GAP-21** | 结构视图先用本地索引；索引未就绪显示"索引中" |
| `textDocument/semanticTokens/full` | 请求 | ⬜ 无 → **GAP-21** | 只用词法高亮（09 章） |
| `textDocument/formatting` | 请求 | ✅ 明确返回 `false`（不提供） | 格式化走 CLI `lanc fmt`（13 章） |
| `$/cancelRequest` | 通知 | ⬜ 未处理（静默忽略） | 能力探测到才发（§3.5.4） |
| `workspace/didChangeWatchedFiles` / `didChangeConfiguration` | 通知 | ⬜ 未实现 | 不发（等语言侧支持，21 章登记/GAP-21） |

> 矩阵维护规则：**语言侧每加一个能力，只改这张表 + 11 章行为，不改 IPC 层**（这正是"协议隔离"的价值）。

### 4.2 版本协商矩阵

| 场景 | 判定 | 允许继续 | UI | 失败码 |
|---|---|---|---|---|
| `env --json` 成功，`schema` 认识 | 已知版本 | ✅ | 状态栏 `lanc <ver>` | — |
| `--version` 成功（无 host/target；commit 可能 `unknown`） | 部分已知 | ✅ | 状态栏版本；构建目标未知时提示 | — |
| 只能握手（`serverInfo` 硬编码 0.1.0） | `Unknown` | ✅ | `lanc (版本未知)` + 一次性提示 | `E-IDE-IPC-004`（warning） |
| 主版本不同（`1.x` vs `2.x`） | 版本漂移 | ✅ | 提示"IDE 期望 Y、实际 X" | 记日志 |
| `initialize` 超时/报错 | 协议不兼容 | ❌ 语言功能 | "语言服务不兼容/无法启动" | `E-IDE-IPC-002` |
| `capabilities` 缺 `textDocumentSync` | 不可用 | ❌ | 同上 | `E-IDE-IPC-003` |
| 能力逐项缺失（completion/definition/…；hover/inlay 已落地） | 部分可用 | ✅ | 对应功能隐藏/降级，不弹错 | — |
| 未知 flag 被静默接受（**GAP-16**） | 探测不可信 | ✅ | 只用 `env --json`/已文档化命令，**不试 flag** | 记日志 |
| 返回位置为 1 基（口径不符） | 协议违规 | ❌ | 报"协议不兼容"并禁用诊断 | `E-IDE-IPC-003` |
| 帧无法解析 | 协议违规/崩溃 | 重启 → 熔断 | 通知 + 日志 | `E-IDE-IPC-001` |

### 4.3 编辑器侧错误码（**不是**编译器诊断码）

> 这些码只出现在 IDE 通知/日志/`doctor` 输出里，**不得**混进 Problems 的源码诊断（否则用户会以为代码有问题）。语言侧诊断码见语言文档 18 章，两者命名空间不同。

| 码 | 场景 | 用户可见文案（要点） | 严重度 |
|---|---|---|---|
| `E-IDE-PROC-001` | spawn 失败（路径/权限/被杀软拦） | "无法启动 lanc：<路径>（<系统错误>）" | error |
| `E-IDE-PROC-002` | 找到但不可执行 | "lanc 存在但不可执行（缺 exec 位/被策略禁止）" | error |
| `E-IDE-PROC-003` | 路径不安全（工作区内/符号链接越界） | "拒绝执行不受信任位置的 lanc" | error |
| `E-IDE-IPC-001` | 帧解析失败/缺 `Content-Length` | "语言服务输出不符合协议" | error |
| `E-IDE-IPC-002` | 握手超时/握手失败 | "语言服务启动超时" | error |
| `E-IDE-IPC-003` | 协议违规（`id` 不匹配/位置口径/非法 UTF-8） | "语言服务协议不兼容" | error |
| `E-IDE-IPC-004` | 版本未知（`env --json` 失败/`serverInfo` 不可信） | "无法确定 lanc 版本（工具链版本未知）" | warning |
| `E-IDE-IPC-005` | 请求超时 | "请求超时：<method>" | warning |
| `E-IDE-IPC-006` | 服务重启导致在飞请求作废 | 静默（内部码，只记日志） | info |
| `E-IDE-IPC-007` | 帧/字符串超限 | "语言服务输出过大已断开" | error |
| `E-IDE-CLI-001` | CLI 退出码 1 且 stdout 无 JSON | "工具链执行失败（不是没有错误）" + stderr 摘要 | error |
| `E-IDE-CLI-002` | CLI 退出码 2 | "命令用法/IO 错误：<stderr 首行>" | error |
| `E-IDE-CLI-003` | 诊断 JSON 无法解析 | "诊断输出格式不认识" | error |

### 4.4 与 11/12/13 章的分工（避免重复写）

| 内容 | 本章 | 11 章 | 12 章 | 13 章 |
|---|---|---|---|---|
| 帧/编码/进程/超时/重启 | ✅ 全写 | 引用 | 引用 | 引用 |
| LSP 方法语义、编辑器行为、能力探测细节 | 只给矩阵 | ✅ 全写 | — | — |
| DAP 请求/事件语义、断点/变量/调用栈 | 只给通道与帧 | — | ✅ 全写 | — |
| CLI 参数、输出解析、Run 配置、任务系统 | 只给通道与退出码判定 | — | — | ✅ 全写 |
| 性能门（EP-xx） | 给超时预算 | — | — | 17 章收口 |
| mock/崩溃注入/孤儿测试 | 给用例清单 | — | — | 18 章收口 |

### 4.5 明确"不消费"的输出（IP-2 的落地）

| 输出 | 为什么不用 | 合法用途 |
|---|---|---|
| `--emit-ir` | LLVM IR 是后端细节，非契约（12 章） | 用户手动查看/另存 |
| `--emit-mir` | MIR 文本格式未冻结（语言 14 章 OQ-14-01 已裁决保持 `--emit-*`；09 章） | 同上 |
| `--emit-asm` | 汇编是性能调查工具（14 章 §3.3.4） | 同上 |
| 文本诊断（无位置） | 无 `文件:行:列`（14 章 §3.4.3），无法定位 | 展示原文到输出窗口 |
| 未文档化的 JSON 字段 | 可能改名/删除 | 忽略未知字段（前向兼容），不推测语义 |

## 5. 实现落点（目标形态，全部 ⬜）

```text
Man编辑器开发/
  src/               ⬜ 只允许 Man `.man`/`.mans`
    procman.mans     ⬜ 定位/版本探测/启动超时/重启退避/熔断/日志与转储（策略层，坐在 03 章 plat_proc 之上）
    ipc.mans         ⬜ 帧编解码（Content-Length/UTF-8 严格）、请求表、id/代际、超时、错误码
    lsp.mans         ⬜ LSP 客户端：能力探测、didOpen/didChange 串行化、诊断归属、真实路径↔临时 uri 反查（GAP-21）
    dap.mans         ⬜ DAP 客户端（`lanc dap` 已存在但仅 Windows x64；不写假实现、不承诺变量/多帧）
    cli.mans         ⬜ CLI 调用：argv 构造、退出码判定表（§3.3.3）、JSON 解析、输出解析
  bootstrap/         ⬜ **只允许** mock server/协议探针/夹具/一次性 benchmark（不是产品路径，E5 后为空）
    mock-lsp/        ⬜ 假 LSP 服务（仅测试/协议探针用；夹具可留在 tests/scripts；见 24 章 Man-only 检查）
  tests/             ⬜
    ipc/frames/      ⬜ 黄金帧：正常/超长/非法 UTF-8/缺长度/id 乱序
    ipc/crash/       ⬜ 崩溃注入脚本与期望
  scripts/
    check-ipc.ps1    ⬜ C1–C6 检查（§3.1.3）+ 孤儿检查
```

**Man 侧形态提示**（目标语法；L8/L9 核心已具备，**仍不可编译的是 24 章 host std 的管道/线程部分（GAP-20）**）：

```man
// 目标语法；依赖 L8 核心（Result/?/String/Vec ✅）与 24 章 host std（Pipe/线程 ⬜，GAP-20）。
struct Pending {
    method: String,
    gen: u64,
    deadline_ms: u64,
}

fn ipc_write_frame(out: &mut Pipe, body: &str) Result<(), IpcError> {
    // Content-Length 必须是字节数；UTF-8 已在调用方保证
    let head = format("Content-Length: @{body.len()}\r\n\r\n");
    out.write_all(head.as_str())?;
    out.write_all(body)?;
    out.flush()
}

fn ipc_parse_frame(head_line: &str) Result<usize, IpcError> {
    if !head_line.starts_with("Content-Length:") {
        return Err(IpcError::MissingLength);
    }
    let n = head_line[15..].trim().parse::<usize>()?;   // L8 核心 `parse` 已具备
    if n > MAX_FRAME { return Err(IpcError::TooLarge(n)); }
    Ok(n)
}
```

## 6. 验收与测试

| 编号 | 测试 | 方法 | 期望 |
|---|---|---|---|
| ET-04-01 | 编译器隔离扫描 | C1/C2/C5（§3.1.3） | 0 命中 |
| ET-04-02 | 产物符号检查 | 对 IDE 二进制查编译器符号 | 0 命中 |
| ET-04-03 | 帧往返 | 黄金帧：正常/中文/emoji/64KB | 字节级一致；`Content-Length` 正确 |
| ET-04-04 | 版本不匹配 | 假服务返回不同 `serverInfo`/缺能力 | 按 §4.2 矩阵行为；不崩、不误禁用 |
| ET-04-05 | 崩溃注入 | 假服务：立即退出 / 握手中退出 / 响应一半退出 / 发 `id` 乱序 / 发非法 UTF-8 / 发超长 `Content-Length` | IDE 存活；分类正确；退避重启；熔断 |
| ET-04-06 | 挂死注入 | 假服务收到请求不回应 | 超时→标 `Stale`→计数→重启 |
| ET-04-07 | 取消与代际 | 连续编辑 50 次，服务慢 1s | 只有最新诊断生效；无泄漏在飞表 |
| ET-04-08 | 退出清理 | 关闭项目/退出 IDE | 按 03 章 §3.2.6 顺序；`shutdown` 在 `exit` 前；无残留 |
| ET-04-09 | Linux 信号 | 杀子进程组/SIGPIPE 场景 | IDE 不被 SIGPIPE 杀死；子进程组全灭 |
| ET-04-10 | 孤儿进程 | 强杀 IDE 主进程 | 5s 内 `lanc` 残留 0（Win Job / Linux pgrp） |
| ET-04-11 | 注入 fuzz | 文件名/参数含 `;`、`$()`、空格、引号、Unicode、`-` 前缀 | 全部按字面处理；无命令执行 |
| ET-04-12 | 离线/无遥测 | 断网跑全流程 + 检查日志无外连 | 全功能（除语言侧自身上网）；无外连 |

> ET 编号为章前缀制（与 18 章 `ET-18-*` 同风格）；**18 章 §4.3 是测试 ID 权威表**（22 章 EOQ-22-19），本章编号在合并时按 18 章去重；每条都必须标 `mode: mock|real`（ED-30）。用例设计见 18 章 §3.2.3（LSP mock 必测场景）与 §3.5（fuzz/崩溃恢复）。

**验收命令（目标形态）**：

```powershell
scripts\check-ipc.ps1                     # ET-04-01/02/11 静态检查
man-ide-test ipc --mock=bootstrap\mock-lsp --scenario=all   # ET-04-03..08
man-ide-test ipc --scenario=orphan        # ET-04-10（Win/Linux 各跑一次）
```

## 7. 状态

| 项 | 状态 | 证据 |
|---|---|---|
| 本章设计（IPC/进程/超时/安全） | 🟡 v2 收口（2026-12-14） | 待评审；无实现 |
| 编辑器 IPC 代码 | ⬜ | 无产品源码（仅脚手架；实测 2026-12-14） |
| `lanc lsp` 通道 | ✅ 可用 | 语言 14 章（以 status 为准）；能力/工程上下文缺口 → **GAP-21** |
| `lanc --check --diag-format json` | ✅ 可用 | 语言 14 章 §3.4.5 |
| `lanc env --json` / `--version` | ✅ 已实现 | 语言 14 章 §3.8.4/§3.10.4（`env --json` 10 字段；`--version` 三行，commit 可能 unknown = GAP-16） |
| `lanc dap` | 🟡 | 已存在但**仅 Windows x64**（行断点/继续/单步/寄存器/单帧；变量/多帧/pause/Linux 无；12 章） |
| `lanc test` | ⬜ **不存在** | 测试走外部 harness（语言 14 章；编辑器 18 章） |
| LSP 临时 uri / 全量同步 / 诊断无 tags/version | ⚠️ | 已写明并**统一映射语言 GAP-21**；编辑器只反查/兜底 |
| `$/cancelRequest` 等取消 | ⬜ | 语言 14 章 §3.5.2（未知方法 `-32601`）；GAP-21 邻项 |
| mock server / 崩溃注入 | ⬜ | 未建（本章规划；`bootstrap/` 只作 mock/probe，不是产品路径） |

## 8. 开放问题（OQ，章前缀；由 22 章收口，语言侧缺口登记 21 章）

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| `EOQ-04-01` | `--version`/`env --json` **已实现**，但 `--version` 的 commit 可能 `unknown`、`serverInfo.version` 仍硬编码（GAP-16）；版本判断仍不能只看 LSP | 版本 UI/兼容判断 | 以 `env --json` 为唯一权威；`Unknown` 时显示并允许继续；把"版本串单一源"登记为语言侧 GAP-16 关闭条件 |
| `EOQ-04-02` | 全量同步 + 每次 `didChange` spawn 一个 `--check` 进程：编辑期延迟不可控 | EP-06 | 编辑器去抖+合并；**语言侧 GAP-11（增量/常驻）+ GAP-21（工程上下文）**；ED-15 已定"先接受全量" |
| `EOQ-04-03` | LSP 把文档写到 `%TEMP%\man_lsp\<hash>.man` 再检查 → **工程目录 `.mans` 不可见** | 库项目诊断不完整 | **升级为语言侧 GAP-21**：按真实路径/工作区检查、诊断归属真实文件；在此之前 UI 提示"库诊断可能缺失"，编辑器只做反查 |
| `EOQ-04-04` | 诊断 JSON **没有文件路径字段**（语言 14 章 §3.4.5） | 项目级批量检查无法归属文件 | LSP 路径按"当前文档"归属；CLI 批量检查逐个文件调用；**并入语言 GAP-21** 要求 `file` 字段/真实 uri |
| `EOQ-04-05` | 未实现 `$/cancelRequest`：取消只能客户端丢弃 | 大文件并发编辑浪费算力 | 短期可行（客户端代际丢弃）；中期**并入 GAP-21** 要求协议取消 |
| `EOQ-04-06` | 工具级码（`E-PKG-*`/`E-UNSAFE-REASON`）不在 `codes::ALL`（D37 定案通过、实现 ⬜） | 编辑器遇到未知 code | 未知 code 原样展示 + 不按严重度过滤掉 |
| `EOQ-04-07` | DAP 位置口径（0 基 vs 1 基）未实测（`lanc dap` 仅 Windows x64） | E3 | 握手后校验，不自行换算（§3.3.4）；不承诺跨平台/变量/多帧（12 章） |
| `EOQ-04-08` | Windows 长路径/`\\?\` 前缀传给 `lanc` 的兼容性未实测 | 深目录项目 | 传普通绝对路径；超 260 字符时提示（15 章） |
| `EOQ-04-09` | 语言侧对坏 JSON 不回 `-32700`（丢帧）；子进程失败静默返回空诊断 | IDE 侧无法区分"服务端坏"与"自己发坏" | 编辑器严格生成帧 + 发送侧校验 + 用"空诊断 + 退出码"判故障（**21 章 G-14 / L-3**） |

## 9. 交叉引用

**源文档**：§0.1（语言契约）、§0.2（源码边界）、§1（硬规则：编译器只走协议）、§4（LSP/DAP/CLI 契约与禁止项）、§7（崩溃隔离指标）、§9（安全/隐私）、§11.4（`lanc` 检测不捆绑）、§14（自检：没有 import crate/读 AST）。

**本目录**：03（进程/线程模型）、05（Man 实现与 bootstrap）、11（LSP 客户端契约）、12（DAP）、13（CLI/任务）、15（平台差异）、16（安装/doctor）、17（性能门）、18（测试）、19（安全/信任）、21（语言契约）、22（决策/OQ）、**24（Gate-E 可判定/Man-only）**、**25（护城河/最小堡垒）**。

**语言设计文档**：14 章（退出码/JSON 诊断 schema/LSP 能力与帧/DAP 现状/`env --json`/`--version`）、18 章（诊断码/CLI 总表）、07 章 §3.1.2（`.mans` 从主文件目录加载）、**22 章（GAP-01..20 + 建议 GAP-21；GAP-16 CLI/target 契约）**、**23 章（并发/GAP-03）**、**24 章（平台契约/host std/GAP-20）**。编辑器侧缺口编号统一以 **21 章映射表**为准（2026-12-14 起重挂到语言 GAP，不再自造 G-01..G-18）；当前值以 `status/manifest.json` 为准（校准 2026-12-14）。

<!-- END -->

