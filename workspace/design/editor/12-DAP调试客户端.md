# 12 DAP 调试客户端

> 本章规定 man-ide 作为 **DAP（Debug Adapter Protocol）客户端**的契约与 UI：调试适配器进程、断点模型、会话、内存/反汇编、QEMU 裸机、崩溃隔离、mock 测试。
> **现状（校准日 2026-12-14）**：`lanc dap` **已存在**，但**仅 Windows x64**——行断点/继续/单步/寄存器/**单帧**；**局部变量/多帧/运行中 pause/Linux 无**；**capability 大部分 false**；非 Windows 直接打印错误并退 2；`-g` 只产**语句级 DWARF 行表** + 子程序名（无变量位置/无 CFI）。所以本章"变量/多帧/pause/Linux/QEMU"部分仍是**目标契约**，不是已完成功能。
> 事实基线（校准日 2026-12-14）：以 `status/manifest.json` + 语言文档 14/18/21 章为准；DAP 实现见 `crates/lanc/src/dap.rs`（范围声明：v1 Windows x64、`llvm-dwarfdump --debug-line/--debug-info` 读行表/函数范围）；语言文档 14 章 §3.8.2、12 章 §12.3.9（DWARF 路线）、22 章 GAP 台账。
> 本文件 2026-12-14 收口：不手写 HEAD/测试数；现状以 status + 语言文档为准。
> 源文档要求：`编辑器设计路径.md` §1（DAP 是独立进程）、§2（调试功能面）、§4（DAP 契约）、§6（E3 阶段）。

| 项 | 值 |
|---|---|
| 本章编号 | 12 |
| 状态 | 🟡 **语言侧 v1 可用（Windows x64：行断点/继续/单步/寄存器/单帧）；编辑器侧 ⬜ 无源码；变量/多帧/pause/Linux/QEMU 是目标** |
| 上游 | 源文档 §1/§2/§4/§6 |
| 硬约束 | HC-01（调试器不绑进编辑器）、HC-02（Man 实现）、HC-04（双平台）、HC-08（协议版本化）、HC-11（无遥测） |
| 语言侧依赖 | 14 章 §3.8.2、12 章 §12.3.9（DWARF）、14 章 §3.3.6（`--freestanding`/`--kernel-only`/`--boot-image` 产物）、11 章（失败语义：panic/陷阱的可诊断信息） |
| 编辑器内依赖 | 04 章（子进程 IPC）、06 章（UI 控件/dock）、07 章（主题）、08 章（源码定位）、13 章（`lanc build` 产物）、19 章（工作区信任）、23 章（快捷键/协议表） |

---

## 1. 本章范围

### 1.1 本章管什么

1. **`lanc dap` 契约**：stdio 帧、request/response/event、`seq` 语义、能力协商、请求/事件清单（含 JSON 示例）；**v1 已实现子集见 §3 状态声明**。
2. **编辑器 UI**：Debug 工具窗口（Frames/Variables/Watches/Console/Breakpoints/Memory/Disassembly）、gutter 断点、悬停求值、调试控制条、多会话。
3. **断点模型**：行/条件/命中次数/临时/日志点；验证状态；源码映射依赖；未映射提示。
4. **启动/附加**：与 `lanc build` 产物的关系、QEMU 启动参数与串口、gdb 互操作边界。
5. **会话隔离/崩溃/超时**；**安全**（工作区信任，非可信程序不自动运行）。
6. **调试信息依赖**：语句级行表 ✅ / 变量位置 ⬜ → 三级降级（无变量信息时只做行断点/寄存器/地址级）。
7. **Mock/测试**：DAP mock server、断点/单步/变量/崩溃用例（ET-12-*）。
8. 实现落点、验收、状态、OQ、交叉引用。

### 1.2 本章不管什么

| 不管 | 归谁 | 理由 |
|---|---|---|
| 调试信息的**生成**（DWARF/行表/变量位置） | 语言文档 12 章、语言仓库 | 编辑器只消费；不解析 `.debug_*` 段（那是编辑器在猜语言） |
| 调试器内核（ptrace/Win32 Debug API/断点注入） | 语言侧 `lanc dap` | HC-01：编辑器不做调试后端 |
| QEMU 的安装/分发 | 语言侧/用户环境 | 编辑器只传命令行 |
| 程序如何被构建（参数/产物路径） | 13 章 | 本章只引用"产物形态 → 用哪种 launch" |
| 崩溃转储/事后调试 | 20 章路线图 | v1 不做 |
| 反汇编器实现 | 语言侧适配器（或用 LLVM `llvm-objdump`） | 编辑器只渲染 `disassemble` 结果 |

### 1.3 为什么 DAP 比 LSP 重得多（先认清现实）

| 维度 | LSP（11 章） | DAP（本章） |
|---|---|---|
| 语言侧现状 | ✅ 有 `lanc lsp`（诊断 + hover/inlay hint） | 🟡 有 `lanc dap`（仅 Windows x64：行断点/继续/单步/寄存器/单帧） |
| 前置技术 | 前端 + 诊断 JSON（已有） | 语句级 DWARF 行表已落地（`-g`）；**变量位置映射/CFI 无** |
| 编辑器工作量 | 帧 + 诊断渲染 | 帧 + 会话状态机 + 断点映射 + 变量树 + 内存/反汇编视图 + 多会话 |
| 失败代价 | 诊断不准（可容忍） | 程序被意外暂停/继续、断点错位（**会毁掉调试信任**） |
| 语言侧估计 | 一轮（L6c ✅） | 已交付 v1（Windows x64；语言文档 14 章 §3.8.2）；变量/多帧/pause/Linux 属后续 |

> **结论**：**现在能做的** = Windows x64 行断点/继续/单步/寄存器/单帧（地址级与语句级之间）；**目标** = 变量/多帧/pause/Linux/QEMU 裸机调试（等语言侧适配器与 DWARF 变量位置）。编辑器与文档必须把两者分清，UI 上标"无源码映射/无变量"。

---

## 2. 硬约束映射

| 硬约束 | 本章落地 | 检查点 |
|---|---|---|
| HC-01 调试器不绑定 | 只 spawn `lanc dap`；编辑器无 ptrace/Win32 Debug API 调用 | 依赖/系统调用审计 |
| HC-02 最终 Man | `man-ide/src/proto/dap/` + `man-ide/src/debug/`（目标路径，⬜） | E5 清单（05 章） |
| HC-04 双平台 | Windows 用 Win32 调试 API（在 `lanc dap` 里，v1 ✅）；Linux 用 ptrace（⬜ 目标）；**编辑器侧代码完全平台无关** | 15 章矩阵 |
| HC-08 协议版本化 | `initialize` 带 `clientID`/`adapterID`/`linesStartAt1`/`pathFormat`；适配器回 `supports*` 能力；不匹配降级 | §3.5、§3.6 |
| HC-11 无遥测 | 不发任何网络；QEMU/程序输出只进 Console（目标；v1 程序 stdout 未接入 `output`） | 网络审计 |
| 安全（源文档 §9） | 未信任工作区**禁止**自动 launch；QEMU 参数白名单；不拼 shell | §8 |

---

## 3. `lanc dap` 契约（Windows x64 v1 已实现；其余目标）

> **状态声明（校准日 2026-12-14）**：`crates/lanc/src/dap.rs` 已实现 `lanc dap`，**仅 Windows x64**（Win32 调试 API；非 Windows 打印错误并退 2）。已实现命令：`initialize`/`launch`/`configurationDone`/`setBreakpoints`（**只读 `line`**）/`threads`/`stackTrace`（**单帧**，`totalFrames=1`）/`scopes`（只有 Registers）/`variables`（寄存器）/`continue`/`next`/`stepIn`/`stepOut`/`pause`（只回响应；运行中不读新请求）/`terminate`/`disconnect`；`evaluate` 明确报错；`attach`/`setExceptionBreakpoints`/`setFunctionBreakpoints`/`readMemory`/`disassemble`/`loadedSources`/`exceptionInfo`/`setVariable`/`source`/`restart` **未实现**。capability 大部分 `false`（§3.5）。本节其余请求/事件是**目标契约**，等语言侧补齐。
> **缺口归属（语言侧权威台账）**：DAP 覆盖面（Linux/变量/多帧/运行中 pause）与 DWARF 变量位置属语言侧工具链目标（语言文档 14 章 §3.8.2 + 12 章 §12.3.9）；QEMU/RSP backend、launch 参数 schema、串口归属同为语言侧适配器契约。编辑器 21 章只做映射与降级，不自造调试后端。

### 3.1 进程形态

```text
man-ide ──spawn──► lanc dap --stdio [--backend native|qemu|rsp] [--log <path>]
   │                     │
   │  DAP over stdio     ├─ native backend（v1 = Windows x64 Win32 Debug API，✅）
   │  (Content-Length)   ├─ qemu backend（⬜ 目标）：启动 QEMU（gdbstub）+ GDB Remote Serial Protocol
   └─────────────────────┴─ rsp backend（⬜ 目标）：连到已存在的 gdbstub（`--gdb tcp:host:port`）
```

| 参数 | 必需 | 说明 |
|---|---|---|
| `--stdio` | 是 | 唯一传输方式（v1 不支持 socket；编辑器只实现 stdio） |
| `--backend` | 否 | **v1 只有 native（Win32）**；`qemu`/`rsp` 是目标（⬜），编辑器不得按已实现调用 |
| `--log <path>` | 否 | 适配器自身日志（**不能**写 stdout，stdout 是协议通道） |
| `--version` | 否 | `lanc --version` ✅ 已实现（三行）；但 `lanc dap` v1 不接受参数（适配器版本经 DAP `initialize` 暴露） |

> **平台门**：v1 仅 Windows x64；Linux 需另写 ptrace 后端（非 Windows 直接报错退 2）。编辑器**不得**承诺跨平台 DAP。

**硬规则**：

- stdout **只能**放 DAP 帧；任何调试输出必须走 `--log` 或 stderr（对齐语言侧 T-2 "stdout 纯净"，14 章 §2.2）。
- 一个 `lanc dap` 进程只服务**一个调试会话**（编辑器要多会话就起多个进程）。
- 适配器不得读编辑器的临时文件/配置；一切参数来自 DAP 请求。

### 3.2 帧格式

与 LSP 相同（DAP 复用同一套帧）：

```text
Content-Length: <N>\r\n
\r\n
<UTF-8 JSON, N 字节>
```

**示例**（`initialize` 请求）：

```json
{"seq":1,"type":"request","command":"initialize",
 "arguments":{"clientID":"man-ide","clientName":"Man IDE","adapterID":"man",
              "locale":"zh-CN","linesStartAt1":true,"columnsStartAt1":true,
              "pathFormat":"path","supportsVariableType":true,
              "supportsVariablePaging":false,"supportsRunInTerminalRequest":false}}
```

| 与 LSP 的差异 | DAP 规则 |
|---|---|
| 消息标识 | 每条消息有 `seq`（发送方单调递增，从 1 开始）；响应**必须**回 `request_seq` |
| 类型 | `type` ∈ `request`/`response`/`event` —— 不看有没有 `id` |
| 请求 | `{seq, type:"request", command, arguments?}` |
| 响应 | `{seq, type:"response", request_seq, success:bool, command, body?, message?}` |
| 事件 | `{seq, type:"event", event, body?}` |
| `success:false` | 用 `message` 给人读错误 + `body.error`（可选 `{id, format, showUser, variables}`） |
| 无请求 id 复用 | `seq` 不复用；`request_seq` 必须匹配一个未响应的 `seq` |

**成功响应**：

```json
{"seq":3,"type":"response","request_seq":2,"success":true,"command":"setBreakpoints",
 "body":{"breakpoints":[{"id":1,"verified":true,"line":7,"source":{"path":"C:\\proj\\src\\main.man"}}]}}
```

**失败响应**：

```json
{"seq":9,"type":"response","request_seq":8,"success":false,"command":"evaluate",
 "message":"表达式求值需要 DWARF（当前适配器未启用）",
 "body":{"error":{"id":4001,"format":"evaluate 不可用：{reason}","variables":{"reason":"no-dwarf"},"showUser":true}}}
```

### 3.3 会话时序（正常路径）

```text
编辑器                                lanc dap
  │ initialize ───────────────────────►│
  │◄───────────── response(capabilities)│
  │◄───────────────────── event: initialized
  │ setBreakpoints ───────────────────►│
  │◄───────────── response(breakpoints) │
  │ setExceptionBreakpoints ───────────►│
  │◄───────────── response              │
  │ launch ───────────────────────────►│
  │ configurationDone ────────────────►│   ← 顺序：launch 后、configurationDone 才真正开始跑
  │◄───────────── response(launch)      │
  │◄───────────────────── event: stopped (reason=breakpoint)
  │ stackTrace / scopes / variables ──►│
  │◄───────────── 各自 response          │
  │ continue ─────────────────────────►│
  │◄───────────────────── event: continued
  │◄───────────────────── event: exited (exitCode=0)
  │◄───────────────────── event: terminated
  │ disconnect ───────────────────────►│
```

| 规则 | 说明 |
|---|---|
| `launch` 与 `configurationDone` 的顺序 | 适配器可要求"配置完成才跑"（`supportsConfigurationDoneRequest: true`）；编辑器**必须**在 launch 响应后发 `configurationDone` |
| 断点先于 launch | 断点用 `setBreakpoints` 在 launch **之前**发（源文件级断点不需要进程） |
| `initialized` 事件 | 适配器发它表示"可以发断点了"；编辑器收到后才发 `setBreakpoints`（不要在 initialize 响应后立刻发） |
| `stopped` 后 | 编辑器必须请求 `stackTrace`（至少 top frame）再更新 UI；**不阻塞**用户点继续 |
| `terminated` 后 | 会话结束；清理 UI，但保留 Console 输出（可回看） |

> **v1 差异（2026-12-14 校准）**：v1 不实现 `setExceptionBreakpoints`（收到未知请求回 `success:false`）；没有 `continued` 事件（`continue` 后只在停下/退出时发 `stopped`/`exited`）；上图为**目标路径**，编辑器必须按实际事件处理，不能假设 `continued` 一定到达。

### 3.4 请求清单（编辑器要发的）

| # | 命令 | 用途 | 关键参数 | 语言侧（v1，见下方状态注） |
|---:|---|---|---|---|
| 1 | `initialize` | 能力协商 | `clientID`/`adapterID`/`linesStartAt1`/`pathFormat` | ✅ |
| 2 | `launch` | 启新会话 | `program`/`args`/`stopOnEntry`（v1）；`target`/`cwd`/`qemu` 是目标 | ✅（子集） |
| 3 | `attach` | 附加到已运行目标 | `target`/`processId`/`gdbServer`/`kernelMode` | ⬜ |
| 4 | `setBreakpoints` | 行断点（含条件/命中/日志） | `source`/`breakpoints[]` | ✅（**只读 `line`**；条件/命中/日志被忽略） |
| 5 | `setFunctionBreakpoints` | 函数断点（`name`/`condition`） | `breakpoints[]` | ⬜ |
| 6 | `setExceptionBreakpoints` | 异常/陷阱断点（除零、`#PF`、panic） | `filters[]`/`filterOptions[]` | ⬜ |
| 7 | `configurationDone` | 配置结束（开始跑） | 无 | ✅ |
| 8 | `threads` | 线程/CPU 列表 | 无 | ✅ |
| 9 | `stackTrace` | 调用栈 | `threadId`/`startFrame`/`levels` | ✅（**单帧**） |
| 10 | `scopes` | 某帧的作用域 | `frameId` | ✅（只有 `Registers`） |
| 11 | `variables` | 变量树 | `variablesReference`/`start`/`count` | ✅（**寄存器**；无局部变量） |
| 12 | `evaluate` | 表达式求值（hover/watch/repl） | `expression`/`frameId`/`context` | ⬜（明确报错） |
| 13 | `continue` | 继续 | `threadId`/`singleThread` | ✅ |
| 14 | `next` | 单步跳过 | `threadId`/`granularity` | ✅ |
| 15 | `stepIn` | 单步进入 | `threadId`/`targetId` | ✅ |
| 16 | `stepOut` | 单步跳出 | `threadId` | ✅ |
| 17 | `pause` | 暂停 | `threadId` | 🟡（只回响应；**运行中不生效**） |
| 18 | `disconnect` | 结束会话（可选 `terminateDebuggee`） | `restart`/`terminateDebuggee` | ✅ |
| 19 | `terminate` | 终止被调试程序（保留适配器） | `restart` | ✅ |
| 20 | `readMemory` | 内存视图 | `memoryReference`/`offset`/`count` | ⬜ |
| 21 | `disassemble` | 反汇编 | `memoryReference`/`offset`/`instructionCount` | ⬜ |
| 22 | `loadedSources` | 已加载源文件（多包/库） | 无 | ⬜ |
| 23 | `exceptionInfo` | 异常详情（陷阱向量/地址） | `threadId` | ⬜ |
| 24 | `setVariable` | 改变量值（只对可写作用域） | `variablesReference`/`name`/`value` | ⬜ |
| 25 | `source` | 取源码（`sourceReference`） | `source`/`sourceReference` | ⬜ |
| 26 | `restart` | 重启会话（`supportsRestartRequest` 时） | `arguments` | ⬜ |

> **v1 已交付集（Windows x64，2026-12-14）**：1/2/4/7/8/9/10/11/13/14/15/16/18/19 + `pause` 仅回响应。**目标集**（等语言侧）：3 `attach`、5 函数断点、6 异常断点、12 `evaluate`、17 运行中 `pause`、20-21 内存/反汇编、22 `loadedSources`、23 `exceptionInfo`、24 `setVariable`、25 `source`、26 `restart`。

### 3.5 能力协商（适配器回报的 `body`）

```json
{"seq":2,"type":"response","request_seq":1,"success":true,"command":"initialize",
 "body":{
   "supportsConfigurationDoneRequest": true,
   "supportsFunctionBreakpoints": true,
   "supportsConditionalBreakpoints": true,
   "supportsHitConditionalBreakpoints": true,
   "supportsLogPoints": true,
   "supportsEvaluateForHovers": true,
   "supportsSetVariable": false,
   "supportsRestartRequest": true,
   "supportsTerminateRequest": true,
   "supportsReadMemoryRequest": true,
   "supportsDisassembleRequest": true,
   "supportsLoadedSourcesRequest": true,
   "supportsExceptionInfoRequest": true,
   "supportsDelayedStackTraceLoading": true,
   "exceptionBreakpointFilters": [
     {"filter":"panic","label":"panic / 失败检查","default":true},
     {"filter":"trap","label":"CPU 陷阱（#DE/#PF/#GP）","default":true},
     {"filter":"divzero","label":"除零","default":true}
   ]
 }}
```

> **v1 实际回报（`dap.rs`，校准日 2026-12-14）**：`supportsConfigurationDoneRequest:true`、`supportTerminateDebuggee:true`、`supportsTerminateRequest:true`，**其余 `supports*` 全 `false`**（函数断点/条件断点/命中/日志点/悬停求值/`setVariable`/`restart`/`exceptionInfo`/`readMemory`/`disassemble`/`loadedSources`/delayedStackTrace/steppingGranularity 等）。上文 JSON 是**目标形态**；编辑器**必须**按实际返回值门控 UI，不能把目标示例当已实现。

| 字段 | 编辑器行为 |
|---|---|
| `supportsConditionalBreakpoints=false` | 条件断点输入框置灰 + 提示"适配器不支持条件断点" |
| `supportsLogPoints=false` | 日志点按钮隐藏 |
| `supportsEvaluateForHovers=false` | 悬停求值不发送（别弹"暂不支持"的错误框） |
| `supportsReadMemoryRequest=false` | Memory 视图显示"不可用" |
| `supportsDisassembleRequest=false` | Disassembly 视图降级为"仅地址"（或调 `llvm-objdump`，见 §6.4） |
| `exceptionBreakpointFilters` | 直接生成 UI 勾选项（不许硬编码 filter 名） |
| 未知字段 | 忽略（前向兼容） |

### 3.6 事件清单

| 事件 | body 关键字段 | 编辑器动作 |
|---|---|---|
| `initialized` | 无 | 允许发断点（§3.3） |
| `stopped` | `reason`（`breakpoint`/`step`/`exception`/`pause`/`entry`/`data breakpoint`）、`threadId`、`allThreadsStopped`、`description`、`text` | 请求 `stackTrace` → 高亮当前行 → 更新 Frames/Variables |
| `continued` | `threadId`、`allThreadsContinued` | 清"暂停"状态；禁用单步按钮 |
| `exited` | `exitCode` | Console 显示"进程退出，代码 N" |
| `terminated` | `restart?` | 结束会话 UI |
| `output` | `category`（`stdout`/`stderr`/`console`/`telemetry`）、`output`、`source`/`line` | 进 Console；`telemetry` **丢弃**（HC-11） |
| `breakpoint` | `reason`（`changed`/`new`/`removed`）、`breakpoint` | 更新 gutter 状态（验证/失效） |
| `module` | `reason`、`module` | 模块视图（可选） |
| `loadedSource` | `reason`、`source` | 更新源码列表 |
| `process` | `name`/`systemProcessId`/`isLocalProcess` | 状态栏显示进程名/PID |
| `memory` | `memoryReference`/`offset`/`count` | 刷新内存视图（适配器主动报告变更时） |
| `invalidated` | `areas`/`threadId`/`stackFrameId` | 让变量树失效并重拉 |
| `capabilities` | 新的能力子集 | 更新能力缓存 |
| 未知事件 | — | 记 `debug` 日志，丢弃 |

> **v1 实际事件**：`initialized`、`process`、`stopped`、`exited`、`terminated`；出错时发 `output{category:"stderr"}`。`continued`/`breakpoint`/`module`/`loadedSource`/`memory`/`invalidated`/`capabilities` 是**目标**（v1 不发）。**程序 stdout 没有接入 `output` 事件**（v1 不转发程序输出）——Console 的程序输出是目标能力，文档/UI 不得当成已实现。

### 3.7 JSON 示例（三个高频）

**`setBreakpoints`（条件 + 日志点）**：

```json
{"seq":4,"type":"request","command":"setBreakpoints",
 "arguments":{
   "source":{"name":"main.man","path":"C:\\proj\\src\\main.man"},
   "breakpoints":[
     {"line":7},
     {"line":12,"condition":"i == 3"},
     {"line":15,"hitCondition":"5"},
     {"line":20,"logMessage":"i=@{i}, p=@{p}"}
   ],
   "sourceModified":false
 }}
```

**`stopped` + `stackTrace`**：

```json
{"seq":21,"type":"event","event":"stopped",
 "body":{"reason":"breakpoint","description":"断点命中","threadId":1,"allThreadsStopped":true}}

{"seq":22,"type":"request","command":"stackTrace","arguments":{"threadId":1,"startFrame":0,"levels":20}}

{"seq":23,"type":"response","request_seq":22,"success":true,"command":"stackTrace",
 "body":{"totalFrames":3,"stackFrames":[
   {"id":1000,"name":"add","source":{"name":"main.man","path":"C:\\proj\\src\\main.man"},
    "line":7,"column":5,"instructionPointerReference":"0x201234"},
   {"id":1001,"name":"main","source":{"name":"main.man","path":"C:\\proj\\src\\main.man"},
    "line":31,"column":1,"instructionPointerReference":"0x2010a0"}
 ]}}
```

**`evaluate`（hover）**：

```json
{"seq":30,"type":"request","command":"evaluate",
 "arguments":{"expression":"a + b","frameId":1000,"context":"hover"}}

{"seq":31,"type":"response","request_seq":30,"success":true,"command":"evaluate",
 "body":{"result":"42","type":"i32","variablesReference":0}}
```

---

## 4. 编辑器 UI（Debug 工具窗口）

> **现状约束（校准日 2026-12-14）**：v1 `lanc dap`（Windows x64）只提供行断点/继续/单步/寄存器/单帧；Variables 只有 Registers，Frames 只有 1 帧，无 pause/局部变量/多帧。下列 UI 是**目标形态**，必须按 §3.5 的**实际 capability** 门控：`false` 的能力置灰并提供原因，**不得**把目标示例当已实现。

### 4.1 整体布局（AS 风格，02 章）

```text
┌─ Debug（工具窗口，底部/右侧可停靠）───────────────────────────────┐
│ [▶ ⏸ ⏹]  [⤵ Step Over] [⤓ Step Into] [⤒ Step Out] [⟳ Restart]  │ ← 调试控制条
│ Session: [用户态 main.man ▾]   Thread: [CPU0 / main ▾]           │ ← 多会话/线程选择
├──────────────┬───────────────────────────────────────────────────┤
│ Frames       │ Variables                                         │
│  add  main.man:7   │  Locals                                       │
│  main main.man:31  │   a: i32 = 3                                  │
│                    │   b: i32 = 4                                  │
│                │  Registers (无 DWARF 时唯一可用)                  │
│                │   rax: 0x0000000000000003                     │
├──────────────┼───────────────────────┬───────────────────────────┤
│ Watches      │ Breakpoints           │ Console                    │
│  a + b = 42  │  ☑ main.man:7         │  [stdout] hello            │
│  *(p as u64) │  ☑ main.man:12 (i==3) │  [stderr] panic: div by 0  │
├──────────────┴───────────────────────┴───────────────────────────┤
│ [Memory] [Disassembly]  ← 只在"无 DWARF 降级"或用户手动打开时显示   │
└──────────────────────────────────────────────────────────────────┘
```

| 面板 | 内容 | 数据来源 | 无 DWARF 时 |
|---|---|---|---|
| Frames | 调用栈（函数名/文件:行/地址） | `stackTrace` | 只有地址（name 用 `??`） |
| Variables | Locals/Args/Globals/Registers | `scopes` + `variables` | 只有 Registers |
| Watches | 用户表达式 | `evaluate`（context=`watch`） | 置灰 + 提示"需要 DWARF" |
| Console | 程序 stdout/stderr + 适配器消息 | `output` 事件 | 可用（与源码映射无关） |
| Breakpoints | 全部断点（含条件/命中/日志） | 编辑器本地 + `setBreakpoints` 回执 | 只有地址断点 |
| Memory | 十六进制 + ASCII | `readMemory` | **主用** |
| Disassembly | 地址/机器码/汇编 | `disassemble` | **主用** |

**硬规则**：

- 每个面板都是 06 章的 dock widget（可拖动/关闭/最大化），**不许**自绘浮窗。
- 表格类（Frames/Variables/Breakpoints）用 06 章统一 table 控件；树（Variables）用 tree 控件。
- 表头/列宽/分隔条位置持久化到设置（05 章）。
- 等宽字体（地址/寄存器/反汇编）必须用主题的 `editor.fontFamily.mono`（07 章）。

### 4.2 gutter 断点

| 交互 | 行为 | 快捷键（AS 参照；最终以 23 章 keymap 为准） |
|---|---|---|
| 单击行号右侧空白 | 切换行断点 | — |
| `Ctrl+F8` | 切换光标行断点 | Android Studio 默认 |
| `Ctrl+Shift+F8` | 打开断点详情（条件/命中/日志） | — |
| 右键断点 | 菜单：条件/命中次数/日志点/禁用/删除 | — |
| 拖动断点 | 移动断点（先删旧再加新，**同一次** `setBreakpoints`） | — |

| 视觉状态 | 图标 | 含义 |
|---|---|---|
| 已验证 | 实心红圆 | 适配器 `verified: true` |
| 未验证 | 空心红圆 + 叹号 | `verified: false`（源码未映射/行不可执行） |
| 条件 | 红圆 + 问号角标 | 有 `condition` |
| 命中 | 红圆 + `×N` 角标 | 有 `hitCondition` |
| 日志点 | 红圆 + 日志角标 | 有 `logMessage` |
| 禁用 | 灰圆 | 编辑器侧禁用（不发该断点） |
| 当前暂停行 | 蓝色高亮整行 + 箭头 | `stopped` 后的 top frame |

**行号语义**：DAP 的 `line` 是 **1 基**（`linesStartAt1: true`）；编辑器内部 0 基（08 章）→ 发请求时 +1，收响应时 −1。**列**（`column`）语言侧可能不提供（无 DWARF 时无列信息）→ 编辑器不要假设列存在。

### 4.3 悬停求值

| 项 | 规则 |
|---|---|
| 触发 | `Alt+F8` 或鼠标悬停 500 ms（可配置；避免打字时乱弹） |
| 请求 | `evaluate` with `context:"hover"`、`frameId` = 当前选中帧 |
| 显示 | tooltip：`表达式 = 值 (类型)`；值来自适配器，编辑器**不解析/不格式化数值** |
| 无 DWARF | 适配器回 `success:false`（`no-dwarf`）→ 编辑器显示"需要调试信息（DWARF）"而不是"求值失败" |
| 副作用的表达式 | `supportsEvaluateForHovers` 只保证"只读求值"；编辑器**禁止**在 hover 里发含函数调用的表达式（用户可自己写，但要提示可能改变程序状态） |
| 多行/复杂 | 用 `variablesReference` 展开（若 `>0`）→ 复用变量树控件 |

### 4.4 调试控制条

| 动作 | DAP 命令 | 前置条件 | AS 键位 |
|---|---|---|---|
| 继续 | `continue` | 会话暂停 | `F9` |
| 暂停 | `pause` | 会话运行中 | `Ctrl+F2`（或控制条） |
| 单步跳过 | `next` | 暂停 | `F8` |
| 单步进入 | `stepIn` | 暂停 | `F7` |
| 单步跳出 | `stepOut` | 暂停 | `Shift+F8` |
| 重启 | `restart`（`supportsRestartRequest`） | 有会话 | `Ctrl+F5` |
| 停止 | `disconnect`（`terminateDebuggee:true`） | 有会话 | `Ctrl+F2` |
| 运行到光标 | `continue` + 临时断点 | 暂停 + 光标在可执行行 | `Alt+F9` |

| 规则 | 说明 |
|---|---|
| 按钮可用性由会话状态驱动 | 运行中：只留"暂停/停止"；暂停：只留"继续/单步/停止" |
| 连点防抖 | 单步命令 1 个在飞；未收到 `stopped` 前**禁用**其它单步（否则会跳过断点） |
| 失败提示 | `success:false` → Console 打错误 + 状态栏红点；**不**静默 |
| 焦点 | 调试时会话获得焦点时，F8/F7 走调试（不走编辑器快捷键），见 23 章冲突表 |

### 4.5 多会话（用户态 / 内核 / QEMU）

| 场景 | 会话数 | 说明 |
|---|---|---|
| 单用户态程序 | 1 | 最常见 |
| 内核 + 用户态 | 2 | 两个 `lanc dap` 进程；Frames 面板按会话分组 |
| QEMU 裸机 | 1（+QEMU 子进程） | 适配器负责起 QEMU；编辑器不直接管 QEMU 进程 |
| 多 target（host + 板子） | N | 每个 `launch` 一个会话；控制条顶部切换 |

| 规则 | 说明 |
|---|---|
| 会话标识 | `sessionId` = 编辑器生成（递增）；UI 显示 `label`（来自配置的 name） |
| 当前会话 | 同一时刻只有一个"活动会话"驱动控制条；后台会话继续跑，事件进各自 Console |
| 停止 | "停止全部"按钮；单个停止只影响该会话 |
| 端口冲突 | QEMU gdbstub 端口被占 → 适配器报错 → 编辑器提示"端口 1234 被占用"（不要让用户猜） |
| 会话上限 | 4（防内存/CPU）；超过提示 |

---

## 5. 断点模型

### 5.1 类型

| 类型 | 编辑器字段 | DAP 表达 | 语言侧支持（v1） |
|---|---|---|---|
| 行断点 | `file` + `line` | `breakpoints[{line}]` | ✅（Windows x64；需 `-g` 语句级行表） |
| 条件断点 | `+ condition` | `breakpoints[{line, condition}]` | ⬜（capability `false`；v1 忽略该字段） |
| 命中次数 | `+ hitCondition` | `breakpoints[{line, hitCondition}]`（如 `"5"`、`">=3"`、`"%2"`） | ⬜（v1 忽略） |
| 临时断点 | `temporary=true` | DAP 无标准字段 → 命中一次后编辑器**自己删**（再发一次 `setBreakpoints`） | ⬜ 目标（编辑器侧实现） |
| 日志点 | `logMessage` | `breakpoints[{line, logMessage}]`（不暂停） | ⬜（v1 忽略） |
| 函数断点 | `function` | `setFunctionBreakpoints` | ⬜ 目标 |
| 异常/陷阱断点 | `filter` | `setExceptionBreakpoints`（filters 来自 `exceptionBreakpointFilters`） | ⬜ 目标（v1 未实现该请求） |
| 地址断点（降级） | `address`（十六进制） | 标准 DAP 无 → 自定义命令 `man/setAddressBreakpoint`（目标契约） | ⬜ 目标 |

### 5.2 验证状态与生命周期

```text
用户点 gutter
  → 本地创建 Breakpoint{verified:未知}
  → 合并进该文件的 setBreakpoints 批量请求
  → 响应 breakpoints[i].verified
      true  → 实心
      false → 空心 + message（适配器给的原因）
  → 期间若文件被编辑 → 断点行号按编辑偏移（08 章的 marker 机制）跟着走
  → 保存后重发 setBreakpoints（源码变了）
```

| 规则 | 说明 |
|---|---|
| 批量 | 一个文件的全部断点**一次** `setBreakpoints` 发完（DAP 语义：该请求替换该 source 的所有断点） |
| 顺序 | 响应 `breakpoints[]` 与请求 `breakpoints[]` **按索引对应**（不能按行号匹配，可能有重复行） |
| 编辑中 | 断点用"锚点"（`line` + 该行内容哈希）跟随；文件关闭后保留在 Breakpoints 面板（灰色"文件未打开"） |
| 保存 | `textDocument/didSave` 后立刻重发该文件的 `setBreakpoints`（`sourceModified:true`） |
| 会话重启 | 重启后**必须**重发所有断点（先 `setBreakpoints`，再 `configurationDone`） |
| 持久化 | 断点存 workspace 状态（14 章），跨 IDE 重启保留 |
| 上限 | 单文件 500 个；全局 5000 个（超出提示） |

### 5.3 源码映射（语句级行表 ✅ / 变量位置 ⬜）

| 需要的映射 | 谁提供 | 现状（校准日 2026-12-14） |
|---|---|---|
| 源文件 + 行 → 机器地址（断点落点） | DWARF 行号表（`.debug_line`） | ✅ 语句级行表（`-g` + `llvm-dwarfdump --debug-line`；v1 Windows x64） |
| 地址 → 源文件 + 行（栈帧/暂停位置） | DWARF 行号表 + `DILocation` | 🟡 单帧（RIP 所在函数/行）；**多帧无 CFI/unwind** |
| 变量 → 位置（寄存器/栈偏移） | DWARF `.debug_info`（`DW_AT_location`） | ⬜ 无（v1 只有寄存器视图） |
| 函数名 → 地址 | 符号表（`.symtab`/`nm`）或 `.debug_info` 子程序范围 | ✅ `.debug_info` 子程序范围（`-g`）；⚠️ **host exe 没有符号表**（语言侧 `--emit-asm` 的存在理由就是"exe 无符号表，`llvm-nm` 定位不到 main"，14 章 §3.3.4） |
| 类型 → 布局（变量展开） | DWARF `.debug_info` + 语言侧 `layout_of`（语言文档 06 章） | ⬜ 无 |

**语言侧路线（引用，不复制）**：语言文档 12 章 §12.3.9 R-12.3.9-a —— "迁 LLVM-C → 生成 `DICompileUnit`/`DISubprogram`/`DILocation` → `llvm-dwarfdump` 验收 → QEMU + GDB 联调"。**现状**：`-g` 已实现语句级行表 + 子程序名（v1 DAP 依赖它）；**变量位置（`DW_AT_location`）与 CFI 仍 ⬜**——不要写成已支持变量/多帧。

### 5.4 未映射时的提示（必须明确，不能静默）

| 情形 | UI |
|---|---|
| 断点行无法映射到地址 | gutter 空心 + tooltip"该行没有可执行代码（或缺少调试信息）" |
| 整个文件无映射 | 第一次设断点时弹**一次性**通知："当前构建没有调试信息（未用 `-g` 编译/无行表），断点不可用；可用地址断点/反汇编调试" + "不再提示" |
| 映射到别的文件（内联/宏展开） | Frames 显示真实文件 + `[内联自 main.man:7]` |
| 库代码无源码 | Frames 显示"库：`lib/math.mans`（无源码）"，不尝试反编译 |
| 映射冲突（优化导致行号跳） | 状态栏提示"`-O2` 下行号可能不精确；用 `-O0` 调试" |

---

## 6. 启动 / 附加

### 6.1 与 `lanc build` 产物的关系（13 章）

| 产物形态 | 命令（13 章） | 调试方式 | 现在能做什么 |
|---|---|---|---|
| host 可执行文件 | `lanc -g -O0 -o app.exe src\main.man` | native backend（Windows x64）直接起进程 | ✅ v1：`-g` 有语句级行表 → 行断点/继续/单步/寄存器/单帧 |
| freestanding 可启动镜像 | `lanc --freestanding -o boot.elf k.man`（x86_64 默认产可启动镜像） | QEMU + gdbstub | ⬜ v1 **无 QEMU/RSP backend**（目标） |
| 内核 ELF | `lanc --freestanding --kernel-only -o kernel.elf k.man` | QEMU + gdbstub | ⬜ 同上（目标） |
| 显式镜像 | `lanc --boot-image -o boot.elf k.man` | 同上 | ⬜ 同上（目标） |
| `cdylib` `.so`（Android） | `lanc build --target ... --crate-type cdylib`（⬜ 未实现） | **不调试**（没有 host 进程可跑） | 只做构建/产物检查 |

| 规则 | 说明 |
|---|---|
| 调试构建默认 `-O0` | `-O0` 行号更准（14 章 §3.3.10）；**D70 后所有优化级别默认检查整数溢出**（`--overflow-checks=off` 才回绕），不再有"`-O2` 不检查"的差异；launch 配置里 `-O2` 仍要警告行号精度 |
| 产物路径来自 Build 配置 | 编辑器不猜路径；`program` 字段由 13 章的"输出路径规则"算出 |
| 镜像类产物 | `launch.qemu.kernel` 指向镜像；`launch.qemu.entry`（可选）来自 `--image-base`（**目标**：v1 无 qemu backend） |
| 不支持"构建即调试"隐式链 | 编辑器**显式**执行 build（Build 工具窗口）→ 成功后用户点 Debug；失败时 Debug 按钮禁用并显示原因 |
| **v1 平台限制** | 仅 Windows x64；Linux/跨平台调试是**目标**（需语言侧 ptrace 后端），编辑器不得承诺 |

### 6.2 QEMU 启动参数与串口

**目标契约**（适配器负责拼，编辑器只传结构化字段；**v1 未实现 qemu backend，本节全部是目标**）：

```json
{"seq":5,"type":"request","command":"launch",
 "arguments":{
   "target":"qemu",
   "program":"C:\\proj\\out\\kernel.elf",
   "cwd":"C:\\proj",
   "stopOnEntry":true,
   "qemu":{
     "machine":"q35",
     "cpu":"qemu64",
     "memory":"128M",
     "display":"none",
     "serial":"stdio",
     "noReboot":true,
     "extraArgs":["-d","int"]
   }
 }}
```

**适配器应生成的命令行（等价，编辑器不拼）**：

```text
qemu-system-x86_64 -machine q35 -cpu qemu64 -m 128M -display none
  -kernel C:\proj\out\kernel.elf -serial stdio -no-reboot
  -S -gdb tcp:127.0.0.1:1234
```

| 参数 | 为什么 | 编辑器注意 |
|---|---|---|
| `-S` | 启动即暂停，等适配器下断点 | 否则第一条指令已经跑掉 |
| `-gdb tcp:127.0.0.1:1234` | gdbstub（RSP） | 端口可配（默认 1234）；**必须**绑 127.0.0.1，不许 `0.0.0.0`（安全） |
| `-serial stdio` | 串口输出是 Man 裸机唯一的可观测通道（语言侧 boot 测试就这么做） | 适配器要把串口字节转成 `output` 事件（`category:"stdout"`）；**不能**让 QEMU 直接吃编辑器 stdin |
| `-display none` | 无 GUI（headless） | 用户要看图形输出时改 `-display gtk`（v1 不做） |
| `-no-reboot` | 三重故障时**不静默重启**（语言侧 QEMU 测试的硬要求，11 章 §4.6） | 否则"程序崩了但看起来在跑" |
| `-kernel <elf>` | multiboot/ELF 加载 | 语言侧 x86_64 用 32 位加载器接手（14 章 §3.3.6） |
| `extraArgs` | 逃生口 | **白名单**校验（§8.2），不许透传任意参数 |

**串口 vs 调试通道**：串口（`output`）与 DAP 协议是**两条独立流**；适配器必须把串口字节原样转 `output` 事件，不能混进 stdout 帧（§3.1 硬规则）。

### 6.3 gdb 互操作边界

| 问题 | 决定 | 理由 |
|---|---|---|
| 编辑器是否捆绑 gdb？ | **否** | 安装包体积/许可证/版本漂移；编辑器只依赖 `lanc dap` |
| `lanc dap` 是否依赖 gdb？ | **否**（目标） | 自己实现 RSP 客户端（`qSupported`/`vCont`/`m`/`g`/`Z0`/`z0`/`X`…）；这是语言侧工作量，OQ-12-04 |
| 用户能不能用 gdb 手调？ | **能** | 文档给出 gdb 命令（`target remote :1234`），作为"不支持 DAP 时的逃生口"；编辑器不调用 |
| gdb 存在时是否优先用？ | 否 | 两条路径行为不一致会让 bug 无法复现 |
| 符号/反汇编 | 用 `llvm-objdump`/`llvm-nm`（语言侧私有 LLVM，14 章 §3.9.5）或适配器自带 | 不依赖 binutils |

### 6.4 附加（attach）

> **v1 不支持 attach**（收到 `attach` 回不支持）；下表是目标形态。

| 场景 | 参数 | 说明 |
|---|---|---|
| 附加到已运行 host 进程 | `attach{target:"native", processId:1234}` | Windows：需要同位数 + 权限；Linux：`ptrace` 需 `CAP_SYS_PTRACE`/同用户 |
| 附加到已有 QEMU gdbstub | `attach{target:"rsp", gdbServer:"127.0.0.1:1234"}` | 用户自己起的 QEMU（`-s`）；编辑器不接管 QEMU 生命周期 |
| 附加到内核（已在跑） | 同上 | 只读优先：默认禁用"改变量"（`supportsSetVariable:false`） |
| 附加失败 | 错误码 + 可行动建议（"进程不存在/权限不足/端口不通"） | 不许"附加失败但 UI 显示已连接" |

---

## 7. 会话隔离、崩溃与超时

### 7.1 隔离

| 隔离项 | 规则 |
|---|---|
| 进程 | 每个会话一个 `lanc dap`；被调试程序是它的子进程（三层进程：编辑器 → 适配器 → 目标） |
| 崩溃域 | 被调试程序崩溃 ≠ 适配器崩溃 ≠ 编辑器崩溃；三者互不影响（源文档 §0 成功标准 4） |
| 资源 | 适配器被杀时，其子进程必须被回收（进程组/job object；Windows 用 Job、Linux 用 `PR_SET_PDEATHSIG` 或进程组 kill） |
| 文件 | 适配器不写工作区；日志写 `--log` 指定路径（默认临时目录） |
| 端口 | QEMU gdbstub 只绑 127.0.0.1；端口从 1234 起递增探测，最多 10 个 |

### 7.2 崩溃处理

| 事件 | 检测 | 编辑器动作 |
|---|---|---|
| 适配器进程退出（非 disconnect 后） | `waitpid` | 会话标"已断开"；控制条禁用；Console 追加"[适配器异常退出，代码 N]"；提示"重启会话" |
| 适配器无响应 | 请求超时（§7.3） | 先发 `pause`；仍无响应 → 提示"强制结束会话"（用户确认后 kill） |
| 被调试程序崩溃 | `exited` 事件 / `stopped{reason:"exception"}` | 若 `exception`：显示陷阱信息（向量/地址）+ 可继续单步；若 `exited`：显示退出码 |
| 三重故障/VM 挂死 | gdbstub 失联 | 提示"目标无响应（可能三重故障）"+ 建议加 `-no-reboot` 与检查 `#[panic_handler]`（语言文档 11 章 F-10） |
| 编辑器崩溃 | — | 适配器与应用进程必须随之退出（不残留孤儿；启动时清理上次的 PID 记录） |

### 7.3 超时

| 请求 | 超时 | 超时后 |
|---|---|---|
| `initialize` | 10 s | 会话失败，提示（同 11 章 §4.6） |
| `launch` | 30 s（含 QEMU 启动） | 提示"启动超时"；kill 适配器 |
| `attach` | 10 s | 提示"附加失败" |
| `setBreakpoints` | 5 s | 该文件断点标"未验证"（不阻塞用户继续） |
| `stackTrace` | 3 s | Frames 显示"加载失败"+ 重试按钮 |
| `scopes`/`variables` | 2 s | 变量树该节点显示"加载失败"（可重试） |
| `evaluate` | 3 s | hover tooltip 不显示（不弹错） |
| `continue`/`next`/`stepIn`/`stepOut` | 5 s（只等响应，不等 `stopped`） | 若响应成功但 30 s 无 `stopped`：状态栏"运行中"（正常，程序可能长跑），**不判超时** |
| `readMemory` | 3 s | Memory 视图该区域显示"不可读" |
| `disassemble` | 5 s | Disassembly 显示"不可用" |
| `disconnect` | 5 s | 强制 kill |

> **关键区分**：单步/继续的"响应"很快（适配器只是转发命令），真正的"停下来了"靠 `stopped` 事件。**不要**把"没收到 `stopped`"当请求超时——长循环程序会跑很久。

### 7.4 状态机

```text
Idle ──launch──► Starting ──launch resp──► Configuring ──configurationDone──► Running
                    │                          │                                  │
                    │失败                       │                                  ├─stopped──► Paused
                    ▼                          │                                  │             │
                 Failed ◄──────────────────────┘                                  │◄─continue───┘
                                                                                   │
Paused ──continue/next/stepIn/stepOut──► Running                                   │
Running ──exited/terminated──► Terminated ◄────────────────────────────────────────┘
任意 ──disconnect──► Terminated
```

| 状态 | 控制条可用 | 变量面板 |
|---|---|---|
| `Starting`/`Configuring` | 只有"停止" | 空 |
| `Running` | 暂停/停止 | 保留上次（标"运行中"） |
| `Paused` | 全部 | 可刷新 |
| `Terminated` | 只有"重启"（若支持） | 只读保留 |
| `Failed` | 只有"重启/关闭" | 空 + 错误原因 |

---

## 8. 安全（源文档 §9，19 章）

### 8.1 工作区信任

| 信任状态 | 允许 | 禁止 |
|---|---|---|
| 未信任（首次打开） | 编辑/浏览/诊断 | **禁止** launch/attach（调试会执行任意代码） |
| 已信任 | 全部 | — |
| 受限模式（用户选择） | 编辑 + 诊断 + 格式化 | 调试、任务、终端（19 章） |

| 规则 | 说明 |
|---|---|
| 信任提示 | 首次打开工作区弹"是否信任此工作区（可运行构建与调试）"；默认**不信任** |
| 信任存储 | 按 workspace 路径哈希存本地配置（含"信任此父目录"选项） |
| 退出信任 | 设置里可撤销；撤销后立即结束所有会话 |
| 不因"打开 .man 文件"就信任 | 明确：文件来源不明时用户自己点"调试"也要二次确认（源文档 §9"构建脚本显式确认"） |

### 8.2 命令与参数安全

| 风险 | 规则 |
|---|---|
| 注入 | 所有外部命令用**参数数组**（不拼 shell，13 章 §5.1）；QEMU 参数同样数组化 |
| QEMU `extraArgs` 白名单 | 只允许 `-d`/`-D`/`-accel`/`-smp`/`-cpu`/`-m`/`-machine` 等只读/资源类；`-drive`/`-fsdev`/`-netdev`/`-chardev` 等**拒绝**（可读写宿主文件/网络） |
| 端口绑定 | 只 `127.0.0.1`；拒绝用户填 `0.0.0.0` |
| 路径 | 校验在 workspace 内（允许用户显式添加外部路径并记住） |
| 符号链接 | 不跟随到 workspace 外的符号链接（15 章） |
| gdbstub 暴露 | 调试结束必须关闭端口；适配器退出时 kill QEMU |
| 日志 | 可能含内存内容 → 默认不落盘，用户显式开启 |

### 8.3 隐私（HC-11）

- 不发遥测；`output{category:"telemetry"}` 一律丢弃。
- 不上传源码/内存快照；崩溃上报是本地文件，用户手动附。
- AI 插件若读调试数据，必须显式开启（19 章）。

---

## 9. 调试信息依赖（DWARF ⬜）与降级

### 9.1 依赖链（画清楚谁卡谁）

```text
源码级调试
  ├─ 行断点/源码栈帧行号 ── 语句级 DWARF 行表（.debug_line）        ✅（v1，Windows x64）
  ├─ 变量/表达式        ── 需要 DWARF 类型+位置（.debug_info）      ⬜
  ├─ 多帧回溯           ── 需要 CFI/unwind 表                        ⬜
  └─ 符号（函数名）     ── .debug_info 子程序范围（host exe 无 symtab）✅（-g）
DWARF
  ├─ 已走通：LLVM IR `!DILocation`/`DISubprogram` + clang `-g` → `.debug_line`/`.debug_info` ✅
  ├─ 变量位置（`DW_AT_location`）/CFI                                 ⬜
  └─ 验收：llvm-dwarfdump 能看到行表 ✅；QEMU/GDB 联调 ⬜（需 qemu backend）
```

### 9.2 三级降级（编辑器的产品策略）

| 级别 | 名称 | 可用能力 | 触发条件 | 状态（校准日 2026-12-14） |
|---|---|---|---|---|
| L0 | **进程级** | launch/终止/退出码/Console | 有 native backend | 🟡 v1 Windows x64：launch/终止/退出码 ✅；程序 stdout **未接入** Console（⬜） |
| L1 | **地址级** | 上述 + 暂停/继续 + 地址断点 + 寄存器 + 内存 + 反汇编 + 线程/CPU | 有符号表或用户给地址；无需变量位置 | 🟡 v1：继续/单步/寄存器/单帧 ✅；地址断点/内存/反汇编/暂停运行中 ⬜ |
| L2 | **源码级** | 上述 + 行断点/条件/命中/日志点 + 源码栈帧 + 变量 + 悬停求值 | **需要行表 + 变量位置** | 🟡 行断点/源码行号 ✅（语句级行表）；条件/命中/日志/变量/悬停求值/多帧 ⬜ |

| 规则 | 说明 |
|---|---|
| 自动判定 | `initialize` 响应里适配器应给 `man.debugLevel`（目标字段：`0/1/2`）或由编辑器探测：`loadedSources` 为空 + `stackTrace` 无 `source` → 判 L1 |
| UI 差异 | L1 时 Variables 只显示 Registers；Breakpoints 只允许"地址断点"；gutter 断点点了给一次性提示（§5.4） |
| 不许假装 | **禁止**在 L1 下把地址显示成"某行"、把寄存器猜成变量名（那是编辑器在编造调试信息，比没有更糟） |
| 升级路径 | 语言侧 DWARF 变量位置/CFI 落地后自动进 L2，编辑器不需要改协议（只多消费字段） |

### 9.3 反汇编的两种来源

| 来源 | 何时用 | 优点/缺点 |
|---|---|---|
| 适配器 `disassemble` 请求 | `supportsDisassembleRequest: true` | 与运行时内存一致（能看到自修改代码/加载后的实际字节） |
| `llvm-objdump -d <elf>` | 无适配器支持 / 离线查看 | 依赖语言侧私有 LLVM（14 章 §3.9.5）；静态视图，与内存可能不同 |

| 规则 | 说明 |
|---|---|
| 优先适配器 | 运行时视图优先（尤其 JIT/自修改/重定位后） |
| 高亮当前指令 | 用 `instructionPointerReference`（如 `0x201234`）匹配 |
| 显示格式 | `地址  机器码  汇编  符号+偏移`；地址等宽、可点击下断点 |
| 反汇编范围 | 当前函数 ± 128 字节（有符号时）；无符号时从 PC 起 64 条指令 |
| 架构 | 必须按 target 选反汇编器（x86_64 vs aarch64）；**不许**用宿主架构反汇编 guest 内存 |

---

## 10. Mock / 测试

### 10.1 DAP mock server

| 注入点 | 用途 |
|---|---|
| `capabilities`（任意组合） | 测能力降级（§3.5） |
| `launch.delayMs` / `launch.fail` | 测启动超时/失败 |
| `breakpoints[].verified` 组合 | 测 gutter 状态/未验证提示 |
| `stopped.reason`（breakpoint/step/exception/pause/entry） | 测状态机（§7.4） |
| `stackTrace.frames`（含/不含 source） | 测 L1/L2 判定（§9.2） |
| `variables`（嵌套/大数组/`variablesReference:0`） | 测变量树与分页 |
| `evaluate`（成功/`no-dwarf`/超时） | 测 hover 降级（§4.3） |
| `readMemory`（部分不可读/越界） | 测内存视图错误处理 |
| `disassemble`（多架构字节） | 测反汇编渲染 |
| `output`（stdout/stderr/telemetry） | 测 Console + telemetry 丢弃（HC-11） |
| `crash.afterSeq` | 测适配器崩溃（§7.2） |
| `frame.corrupt` | 测帧健壮性（复用 11 章 §4.8 的规则） |
| `qemu.startFail`（`ENOENT`/端口占用） | 测 QEMU 启动失败提示 |

> **v1 真实能力形状必须覆盖**：mock 的 capability 组合要包含 v1 的"大部分 `false`"（见 §3.5），否则会写出"编辑器以为有变量/多帧"的测试。v1 目标（Windows x64）用真实 `lanc dap` 做冒烟：launch → 行断点 → stopped → 单帧 stackTrace → 寄存器 variables → continue/exited；**不得**在 v1 验收里要求变量/多帧/pause/Linux。

### 10.2 测试用例（ET-12-*）

| 编号 | 用例 | 期望 |
|---|---|---|
| ET-12-01 | initialize 握手 + 能力缓存 | 能力驱动 UI（条件断点输入框按能力显示） |
| ET-12-02 | launch → configurationDone 顺序 | 顺序固定；launch 失败不发 configurationDone |
| ET-12-03 | 断点设置与验证 | 4 个断点（普通/条件/命中/日志）→ 响应按索引对应 |
| ET-12-04 | 未验证断点 | `verified:false` → 空心 + tooltip 原因 |
| ET-12-05 | stopped → stackTrace → 高亮 | 当前行高亮；top frame 名字/文件正确 |
| ET-12-06 | 变量树展开 | 嵌套 3 层；`variablesReference:0` 不显示展开箭头 |
| ET-12-07 | hover 求值成功 | tooltip 显示 `42 (i32)` |
| ET-12-08 | hover 求值 `no-dwarf` | 显示"需要调试信息"，不显示"错误" |
| ET-12-09 | 单步连点防抖 | 第二次 next 在 `stopped` 前被忽略 |
| ET-12-10 | 长跑程序 | 30 s 无 `stopped` 不判超时；控制条显示"运行中" |
| ET-12-11 | 适配器崩溃 | Console 记录 + 会话标断开 + 重启入口可用 |
| ET-12-12 | telemetry 事件 | 丢弃，不写 Console |
| ET-12-13 | QEMU 启动失败（端口占用） | 错误提示含"端口 1234 被占用" |
| ET-12-14 | QEMU 串口输出 | 串口字节 → `output` 事件 → Console；不污染协议帧 |
| ET-12-15 | 内存视图 | 可读/不可读分区正确；越界请求有错误提示 |
| ET-12-16 | 反汇编 | 地址/机器码/汇编三列；当前 PC 高亮 |
| ET-12-17 | L1 判定 | `stackTrace` 无 source → 进 L1，Watches 置灰 |
| ET-12-18 | 多会话 | 2 个会话并行；事件不串台；停止一个不影响另一个 |
| ET-12-19 | 未信任工作区 | Debug 按钮禁用 + 提示信任（§8.1） |
| ET-12-20 | 命令注入 | `program` 含 `&`/`;`/`"` → 不执行、给参数错误 |
| ET-12-21 | 孤儿进程 | kill 适配器后 QEMU/目标进程被回收 |
| ET-12-22 | 帧坏 JSON/缺 Content-Length | 同 11 章：判致命 → 结束会话 + 提示 |

---

## 11. 实现落点（Man 目标模块，全部 ⬜）

| 模块（目标路径） | 职责 | 状态 |
|---|---|---|
| `man-ide/src/proto/dap/frame.rs` | 帧读写（复用 11 章 `proto/frame.rs`） | ⬜ |
| `man-ide/src/proto/dap/client.rs` | `seq`/`request_seq` 表、请求超时、事件分发 | ⬜ |
| `man-ide/src/proto/dap/capabilities.rs` | `supports*` 解析 + UI 门控 | ⬜ |
| `man-ide/src/proto/dap/session.rs` | 会话状态机（§7.4）、多会话管理 | ⬜ |
| `man-ide/src/proto/dap/breakpoints.rs` | 断点模型、批量 `setBreakpoints`、锚点跟随 | ⬜ |
| `man-ide/src/proto/dap/variables.rs` | `scopes`/`variables` 树、懒加载、失效 | ⬜ |
| `man-ide/src/proto/dap/memory.rs` | `readMemory` 分页 + 十六进制视图 | ⬜ |
| `man-ide/src/proto/dap/disasm.rs` | `disassemble` 渲染 + PC 匹配 | ⬜ |
| `man-ide/src/debug/ui/frames.rs` | Frames 面板 | ⬜ |
| `man-ide/src/debug/ui/console.rs` | Console（程序输出 + 适配器消息） | ⬜ |
| `man-ide/src/debug/ui/controls.rs` | 控制条 + 快捷键绑定 | ⬜ |
| `man-ide/src/debug/launch_config.rs` | launch/attach 配置模型（与 13 章 Run 配置共用结构） | ⬜ |
| `man-ide/tests/mock_dap.rs` | Mock server + ET-12-* | ⬜ |
| `man-ide/tests/dap_golden/*.json` | 帧级 golden | ⬜ |

**实现顺序建议**：

1. `frame.rs` + `client.rs` + mock（不依赖语言侧）。
2. `session.rs` + `controls.rs`（L0 可用：起停 + Console）。
3. `memory.rs` + `disasm.rs`（L1 可用）。
4. `breakpoints.rs` + `variables.rs`（等语言侧 DWARF → L2）。

---

## 12. 验收

| 编号 | 验收项 | 依赖 | 现状 |
|---|---|---|---|
| AC-12-01 | 编辑器能启动 `lanc dap` 并完成 initialize/launch/configurationDone | 语言侧 v1（Windows x64）✅ | ⬜（编辑器侧） |
| AC-12-02 | L0：跑 host 程序，看到退出码（stdout 未接 Console ⬜） | 同上 | ⬜ |
| AC-12-03 | L1：QEMU 内核，暂停/继续/单步（地址级）、寄存器、内存、反汇编可用 | qemu backend ⬜ | ⬜ |
| AC-12-04 | 行断点在 UI 与适配器间保持一致 | 语言侧 v1 行断点 ✅ | ⬜（编辑器侧；v1 仅行断点） |
| AC-12-05 | 无调试信息时明确提示，不假装有源码信息 | §5.4/§9.2 | ⬜ |
| AC-12-06 | L2：行断点命中 → 源码行高亮（变量/多帧 ⬜） | 行表 ✅ / 变量位置 ⬜ | 🟡 行断点/行号（Windows x64）✅；变量 ⬜ |
| AC-12-07 | 适配器崩溃/目标挂死不影响编辑器；可重启 | §7.2 | ⬜ |
| AC-12-08 | 未信任工作区不能调试 | §8.1 | ⬜ |
| AC-12-09 | 命令注入/非法 QEMU 参数被拒 | §8.2 | ⬜ |
| AC-12-10 | ET-12-* 22 条全绿（v1 目标形状见 §10.1 注） | — | ⬜ |
| AC-12-11 | 多会话并行不串台 | §4.5 | ⬜ |
| AC-12-12 | 非 Windows 平台明确报错、不假装可用 | 语言侧 v1 退 2 | ⬜（编辑器侧提示） |

---

## 13. 状态

| 部分 | 状态 | 说明 |
|---|---|---|
| `lanc dap` 契约（§3） | 🟡 | **语言侧 v1 已实现（Windows x64）：行断点/继续/单步/寄存器/单帧**；变量/多帧/pause/Linux/QEMU ⬜ 目标 |
| UI（§4） | ⬜ | 依赖 06 章 dock/table/tree 控件；按 capability 门控 |
| 断点（§5） | 🟡 | 行断点 v1 可用（`-g` 语句级行表，Windows x64）；条件/命中/日志/函数/异常断点 ⬜ |
| 启动/附加（§6） | 🟡 | v1 只有 native（Windows x64）launch；QEMU/RSP/attach ⬜ 目标 |
| 隔离/安全（§7/§8） | ⬜ | 设计与 04/19 章一致 |
| DWARF 降级（§9） | 🟡 | 语句级行表 + 子程序名 ✅；变量位置/CFI ⬜ |
| Mock/测试（§10） | ⬜ | 用例清单已写；v1 真实冒烟见 §10.1 注 |

---

## 14. 开放问题

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| EOQ-12-01 | 语言侧何时补齐变量/多帧/运行中 pause/Linux？ | E3 完整调试 | v1 已交付 Windows x64 行断点级；建议 1.x 补（不进 1.0 门） |
| EOQ-12-02 | DWARF 变量位置/CFI 的落地顺序 | L2 完整调试 | 行表已 ✅；按语言 12 章路线补 `DW_AT_location`/CFI；编辑器不催，但 E3 前必须有 |
| EOQ-12-03 | QEMU 集成方式：适配器起 QEMU（推荐）还是编辑器起？ | 多会话/崩溃隔离 | **适配器起**：编辑器只管 DAP，QEMU 是适配器子进程 |
| EOQ-12-04 | RSP 客户端自己实现还是依赖 gdb？ | 依赖/体积/一致性 | 自实现（`qSupported`/`vCont`/`Z0` 子集够用）；gdb 只作文档逃生口 |
| EOQ-12-05 | 地址断点的自定义命令名（`man/setAddressBreakpoint`）是否可接受？ | 协议扩展 | 需要语言侧同意；否则先用 `setBreakpoints` + `line` 伪造（不可靠，不推荐） |
| EOQ-12-06 | 临时断点用"编辑器命中后自删"是否够？ | 语义一致性 | 够（DAP 无标准字段）；但命中检测依赖 `stopped` 的 reason |
| EOQ-12-07 | 变量分页（`supportsVariablePaging`）是否必须？ | 大数组/大结构 | 先 false（一次取全）；> 1000 项时提示 |
| EOQ-12-08 | 是否需要"反向调试/记录重放"？ | 复杂度 | v1/v2 都不做（DAP `supportsStepBack` 保持 false） |
| EOQ-12-09 | 反汇编器：适配器内置还是调 `llvm-objdump`？ | 架构支持/体积 | 适配器内置（多架构）；`llvm-objdump` 只作离线兜底 |
| EOQ-12-10 | 内核调试是否需要硬件断点/多核暂停？ | 裸机体验 | v1 只 `allThreadsStopped`；多核后续 |

---

## 15. 交叉引用

| 章 | 关系 |
|---|---|
| 03 架构 | 三层进程（编辑器/适配器/目标）在架构图里的位置 |
| 04 协议隔离与 IPC | 子进程框架、超时/崩溃/日志（本章复用） |
| 05 Man 实现策略 | 模块布局、E5 重写清单 |
| 06 UI 框架 | dock/table/tree/tooltip 控件（Debug 窗口全靠它） |
| 07 主题 | 断点图标/gutter/反汇编写色 |
| 08 文本编辑 | 行号、marker 锚点、UTF-16 |
| 11 LSP | 共用帧层与超时规则；DAP 是第二个协议客户端 |
| 13 CLI/构建 | 产物形态、`-O0`、输出路径、QEMU 参数来源 |
| 14 项目模型 | 断点/launch 配置持久化、workspace 切换 |
| 15 跨平台 | Win32 Debug API vs ptrace 的差异（在适配器里） |
| 16 安装 | 不捆绑 gdb/QEMU 的说明 |
| 17 性能 | 变量树/内存视图的渲染预算 |
| 18 测试 | Mock 规范、golden |
| 19 安全 | 工作区信任、参数白名单 |
| 20 路线图 | E3 阶段与语言侧 DAP 后续（变量/多帧/pause/Linux/QEMU）的对接 |
| 21 契约 | §3 的请求清单 = 语言侧交付清单（v1 已交付子集见 §3.4 状态注） |
| 22 风险/OQ | EOQ-12-* |
| 23 附录 | DAP 方法/事件/快捷键速查 |

**语言文档**：14 章 §3.8.2（`lanc dap` 契约）、12 章 §12.3.9（DWARF 路线）、11 章（panic/陷阱的可诊断信息：RIP/CS/RFLAGS）、06 章（类型布局，变量展开需要）、22 章 GAP 台账（DAP 后续项按语言侧工具链缺口跟踪）。

---

> **本章一句话**：`lanc dap` v1 只在 **Windows x64** 上给了"行断点/继续/单步/寄存器/单帧"；编辑器必须按 capability 门控 UI、把**变量/多帧/pause/Linux/QEMU**明确标为目标——不许用寄存器猜变量、用地址猜行号、把非 Windows 说成可用。

