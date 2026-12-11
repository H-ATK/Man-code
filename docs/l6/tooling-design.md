# L6 工具链设计

> 规划 §5.6「L6 工具链」：LSP/formatter/doc、包管理 `mans.toml`/`mans.lock`、
> TUI 编辑器骨架、诊断/补全。
>
> **验收**：LSP 可用；包可复现；TUI 可编辑。

## 0. 先认清一件事

L6 的四块交付**不是并列的**，有硬依赖：

```text
结构化诊断（JSON）
   ├── LSP 服务端（要 JSON-RPC + 文档同步 + 诊断推送）
   ├── formatter（要保留注释的 CST，独立于诊断）
   └── TUI 编辑器（要 LSP 客户端 + 缓冲 + 高亮）

包管理（mans.toml / mans.lock）—— 相对独立，依赖「可复现」的确定性
```

所以顺序：**诊断 → 包管理 → LSP → TUI**。

理由：诊断是所有编辑体验的地基；包管理能独立验收（「包可复现」）；
LSP 要等诊断和包都稳；TUI 最后（它只是客户端）。

### 0.1 ⚠️ 规划 §0.9 新增了一项交付：`lanc dap`

规划 2026-12-10 20:41 的更新把语言侧交付写成了
**`lanc` / `lanc lsp` / `lanc dap` / 标准库包 / 工具链 manifest**，
并规定编辑器「`PATH` 调 `lanc`/`lanc lsp`/`lanc dap`；不读编译器源码」。

`lanc dap`（Debug Adapter Protocol）**v1 已完成（2026-12-11）**：

- 它属于**语言侧**交付（同 LSP），不是编辑器里的一部分
- 实现：`lanc dap`（stdio DAP 帧）；断点地址来自 DWARF 行表解析，ASLR 用
  `实际基址 - PE 优先基址` 修正；Windows x64 用 Win32 调试 API
- 支持：`initialize` / `launch` / `setBreakpoints` / `configurationDone` /
  `threads` / `stackTrace`（单帧）/ `scopes` / `variables`（**寄存器**）/
  `continue` / `next` / `stepIn` / `stepOut` / `disconnect`
- **明确没做**（不假装支持）：局部变量/参数（没有 DWARF 变量位置）、运行中 `pause`
  （同步等调试事件）、多帧栈回溯（没有 CFI/unwind）
- **不阻塞** 1.0 冻结的其余项

## 1. L6a：结构化诊断（✅ 已完成 2026-12-10）

### 1.1 契约

```powershell
lanc --check --diag-format json <file>
```

- **stdout** 只放 JSON；人读信息一律走 **stderr**（互不污染）
- 正常文件 → **零输出**，退出码 0
- 有错 → 单个 JSON 对象，退出码非 0

```json
{"diagnostics":[{
  "severity":"error",
  "code":"E-TYPE-MISMATCH",
  "message":"`x` 的初始值需要 `i64`，却得到 `str`",
  "help":"Man 不做隐式转换；需要时用 `as` 显式转换",
  "start":{"line":6,"character":17},
  "end":{"line":6,"character":23},
  "startByte":81,"endByte":87
}]}
```

### 1.2 为什么行列是这个口径

| 字段 | 口径 | 理由 |
|---|---|---|
| `line` | **0 基** | LSP `Position.line` 就是 0 基，编辑器拿到直接用 |
| `character` | **0 基、UTF-16 码元** | LSP 默认编码；不换算会错位 |
| `startByte`/`endByte` | 字节偏移 | 供 formatter/替换用，避免二次反推 |

`span.rs` 早就写了「用字节偏移，换算成 UTF-16 由 LSP 层负责（规划 §8.5）」——
本阶段就是把这句话兑现成 `line_col_utf16()`。

### 1.3 `--check` 停在哪

停在**借用检查之后、代码生成之前**：

```text
parse → resolve → check → lower(MIR) → verify → borrow ──┐
                                                        └─ 到这儿返回
   codegen / llvm-as / ld.lld 全不跑
```

理由：语义层的诊断都报完了，后端跑了只会让 CI 慢、让 LSP 卡。

### 1.4 已知限制

- 一次编译若**多级都有诊断**，会输出多个 JSON 对象（每级一个）。
  实际上编译在第一个出错的级别就返回，所以常见路径只有一个。
  **聚合留给 LSP 服务层**（它本来就要按文档缓存诊断）。
- 还没有「级别过滤」（`--diag-level=warning`），等 LSP 要再说。

## 2. L6b：包管理（✅ 已完成 2026-12-10）

### 2.0 落地情况

```powershell
lanc pkg lock    [目录]   # 解析 mans.toml，写 mans.lock
lanc pkg verify  [目录]   # lock 与当前依赖树不一致 → 非零退出（CI 用）
```

实测：

| 检查 | 结果 |
|---|---|
| 同一棵树连跑两次 `lock` | SHA256 **逐字节相同** |
| `verify` 通过 | 退出码 0 |
| 改依赖版本后 `verify` | `E-PKG-LOCK`，退出码 1 |
| 依赖成环 | `E-PKG-CYCLE: a → b → a`，退出码 1 |
| 未知表 `[workspace]` | `E-PKG-TOML: 第 1 行：未知的表` |

代码：`crates/lanc/src/pkg.rs`（含 5 条单元测试）。

### 2.1 形状

```toml
# mans.toml
[package]
name = "uart-driver"
version = "0.1.0"
edition = "2026"

[dependencies]
core = { path = "../core" }
```

```toml
# mans.lock —— 机器生成，人别改
[[package]]
name = "core"
version = "0.1.0"
source = "path+../core"
checksum = "sha256:..."
```

### 2.2 关键决定

1. **不引入 serde**：手写 TOML 子集解析（表头、字符串、整数、`{ k = v }` 行内表）。
   只支持 `[package]`/`[dependencies]` 两种表，未知键报错。
2. **确定性**：`mans.lock` 里所有条目按 `name` 排序；路径一律存**相对**路径。
   同一份 `mans.toml` + 同棵树 → 逐字节相同的 lock。
3. **不做网络注册表**：v1 只支持 `path` 依赖（规划里 L6 没要求 registry）。
4. **依赖图无环**：加载时 DFS 检测，环 → `E-PKG-CYCLE`。

### 2.3 验收方式

```powershell
mans build          # 生成 mans.lock
mans build          # 再跑一次 → lock 不变（逐字节比对）
```

## 3. L6c：LSP（✅ 已完成 2026-12-10）

### 3.0 落地情况

```powershell
lanc lsp        # stdio + JSON-RPC 2.0，编辑器直接接
```

已实现方法：

| 方法 | 行为 |
|---|---|
| `initialize` | 回能力：`textDocumentSync: 1`（全量）、`serverInfo` |
| `initialized` | 忽略 |
| `textDocument/didOpen` | 写临时文件 → spawn 检查 → 推诊断 |
| `textDocument/didChange` | 同上（取 `contentChanges[0].text`） |
| `shutdown` / `exit` | 正常退出码 0；未 shutdown 就 exit → 1 |
| 其它带 id 的请求 | `-32601` 方法不存在 |

**实测往返**（测试 `lsp_publishes_diagnostics_on_did_open`）：

```text
→ initialize
← {"id":1,"result":{"capabilities":{"textDocumentSync":1,...},"serverInfo":{...}}}
→ textDocument/didOpen（源码里 `let x: i64 = "oops"`）
← {"method":"textDocument/publishDiagnostics",
   "params":{"uri":"file:///t.man","diagnostics":[{
     "range":{"start":{"line":5,"character":17},"end":{"line":5,"character":23}},
     "severity":1,"code":"E-TYPE-MISMATCH",
     "message":"...\n\n帮助：Man 不做隐式转换；需要时用 `as` 显式转换",
     "source":"lanc"}]}}
```

### 3.1 三个实现决定

1. **进程隔离**：LSP 不链接编译器，每次检查 `spawn current_exe() --check --diag-format json`。
   编译器 panic 只死一个子进程，编辑器不受影响。
2. **位置零换算**：L6a 的 `line`/`character` 就是 LSP 的 `Position`，直接搬。
3. **`help` 附到 `message` 末尾**：LSP 没有 help 字段；`source` 只放工具名（`lanc`），
   不夹带别的信息——`source` 是给编辑器做分类用的。

`crates/lanc/src/lsp.rs` 自带迷你 JSON 解析（无 serde）+ 4 条单元测试。

### 3.2 已知限制

- 只做**全量同步**（`textDocumentSync: 1`），不做增量。
- ✅ **`hover` 已实现（L6 余项第一件）**：`initialize` 声明 `hoverProvider: true`，
  `textDocument/hover` 把 `(line, character)`（UTF-16 码元）换成字节偏移，
  spawn `lanc --hover --at <字节> <文件>` 问一次编译器；查不到回 `null`。
  显示内容：参数/局部的类型（**含推断结果**）、`static` 的地址语义、函数的完整签名。
  仍然是**进程隔离**（不链接编译器）。
- ✅ **`inlay hint` 已实现（同一项的后半）**：`initialize` 声明 `inlayHintProvider: true`；
  `textDocument/inlayHint` spawn `lanc --hints <文件>`，只报**推断**出来的 `let`
  （有注解的不报）。类型判断与 hover 共用同一份查表（`hover.rs`），两者不会说法不一致。
- ⬜ **`completion` 没做**：需要"按前缀枚举可见符号"，比 hover 重一档，等 L8 的集合类型。
- 临时文件名按 uri 哈希，进程重启后复用同一路径（无害）。

## 4. L6d：TUI 编辑器骨架（✅ 已接入全屏前端）

### 4.0 落地情况

```powershell
lanc edit <文件.man>                    # 真交互：raw-mode + 全屏 ANSI 重绘
lanc edit <文件.man> --script <脚本>    # 行命令驱动（回归用）
lanc edit <文件.man> --keys <按键文件>  # 字节流驱动（**交互路径本身**可测）
```

分层：

| 层 | 文件 | 可测性 |
|---|---|---|
| 编辑语义（`Buffer` + `Msg`） | `edit.rs` | ✅ 单元测试 |
| 按键解析（字节 → `Msg`） | `screen.rs` | ✅ 单元测试 |
| ANSI 渲染（`Buffer` → 帧） | `screen.rs` | ✅ 单元测试 |
| 终端壳（raw-mode / VT） | `term.rs` | ⚠️ 只能编，交互要人工验 |

**关键设计**：`--keys` 和真交互走的是**同一套** `parse_keys → apply → render`，
只是字节来源不同。所以 CI 覆盖的是真实交互路径，不是另一条简化路径。

### 4.1 按键表

| 按键 | 消息 |
|---|---|
| 可打印字符（含 UTF-8） | `Insert` |
| `ESC [ A/B/C/D` | 上/下/右/左 |
| `ESC [ H` / `ESC [ F` | Home / End |
| `\r` / `\n` | `Enter` |
| `\x7f` / `\x08` | `Backspace` |
| `Ctrl-S`（`0x13`） | `Save` |
| `Ctrl-Q`（`0x11`）/ 孤立 `ESC` | `Quit` |

### 4.2 终端壳（`term.rs`）

只在这一层碰 Win32（`extern "system"` 直调 `kernel32`，不引 crate）：

- 输入：关 `LINE_INPUT`/`ECHO_INPUT`/`PROCESSED_INPUT`，开 `VIRTUAL_TERMINAL_INPUT`
  （方向键变成 ESC 序列，而不是扫描码）
- 输出：开 `VIRTUAL_TERMINAL_PROCESSING`（ANSI 才生效）
- `RawMode` 是 RAII 守卫，`Drop` 恢复原模式——**panic 也能恢复**

`stdin` 不是控制台时（被重定向）**明确报错**，不假装进了 raw-mode。

### 4.3 诚实说明：哪部分没被自动化验证

`term.rs` 的两处 `SetConsoleMode` 调用**没法在无人值守环境里验证**——
它需要真控制台。已验证的是：能编译、逻辑层全测、`--keys` 路径端到端通过。

真交互首次使用时请留意：如果方向键乱码或 ANSI 转义没生效，
说明 `VIRTUAL_TERMINAL_*` 没打开，那就是这一层的问题（不是编辑语义）。

### 4.4 已知限制

- 无语法高亮（要先有保留注释的 CST）
- 无撤销栈（`Msg` 可重放，栈留到需要时加）
- 无多文件/标签页
- 终端尺寸靠 `COLUMNS`/`LINES`，拿不到就用 80×24

## 5. L6e：formatter（✅ `lanc fmt`）

```powershell
lanc fmt <文件.man>            # 就地重写
lanc fmt --check <文件.man>    # 只检查：0 = 已格式化，1 = 需要格式化
```

### 5.1 为什么 v1 只动空白

Man 用**换行**分隔语句（不是 `;`）。所以"重排 token 间距"天生带语义风险：
把两行合成一行、或把一行拆开，都可能改变程序结构 —— 一个 formatter 悄悄改语义，
比不格式化糟糕得多。

所以 v1 只做**可证明不改语义**的四件事：

1. 按 `{}` / `()` / `[]` 的嵌套重新缩进（每层 4 空格）；
2. 去掉行尾空白；
3. 行首 tab 换成空格；
4. 连续空行压成一行、文件末尾补一个换行；保留 UTF-8 BOM（Windows 编辑器默认写 BOM）。

token 的内容一个字节都不碰 —— 所以"语义不变"可以直接测：**格式化前后 token 序列必须完全一样**。

### 5.2 为什么先词法

缩进要按**真实**的括号嵌套算，不能数字符：字符串里的 `{`、注释里的 `[` 都不算。
所以先用 `l_frontend::lex` 拿到 token 流，再按 token 所在行统计开/闭括号。
词法有错就**拒绝格式化**（退出码 1），文件一个字节都不动 —— 半懂不懂地改一个已经坏掉的文件最糟。

### 5.3 验收（`tests/fmt.rs`，6 条）

| 测试 | 保证 |
|---|---|
| `fmt_indents_by_nesting_and_strips_trailing_space` | 缩进/行尾空白/tab 都对 |
| `fmt_is_idempotent_and_keeps_the_token_stream` | **对两个真 fixture**：token 序列不变 + 幂等 + 格式化后仍过 `--check` |
| `fmt_check_reports_unformatted_files` | `--check` 退 1 且**不改文件** |
| `fmt_refuses_files_with_lex_errors` | 词法错误时拒绝且不动文件 |
| `fmt_keeps_the_bom` | BOM 不被吃掉 |
| `fmt_indents_continuation_lines_inside_parens` | 跨行参数按括号缩进 |

### 5.4 已知限制（诚实说明）

- **不会折行/合并行**，也不调整 token 之间的空格（`a+b` 保持 `a+b`）。想改这些必须先给出
  "换行在哪里不改变语义"的规则 —— 那是 L6e-2，等 `;` 变成合法语句分隔符之后再说。
- 注释的缩进跟着所在行；行尾注释保持原样。
- `\r\n` 会被规范成 `\n`（Windows 检出后第一次 fmt 会显示为整文件改动）。
## 5.5 L6 余项：`lanc doc`（✅ v1）

从 `///` 文档注释生成文档（14 章 §3.8.1）。

```powershell
lanc doc <文件.man>                 # → target/doc/<包>/index.html + search-index.json
lanc doc --out <目录> <文件.man>     # 换输出根
lanc doc --format md <文件.man>      # 打到 stdout（CI/审查用，不落盘）
```

### 5.5.1 文档注释语法（这就是定义）

- 每行以 `///` 开头（允许前置缩进）；`////` 及以上按普通注释处理（分隔线不当文档）；
- 去掉 `///` 后**最多去掉一个**前导空格；
- 连续的 `///` 行合成**一段**（行间 `\n`），空行终止；
- 文档注释只对**顶层 item** 生效：函数体里的 `///` 被词法层当噪声丢掉；
- 普通 `//` 与 `/* */` 仍然丢弃。

词法层出 `TokenKind::DocComment(String)`（一段一个 token），语法层把它收进
`ParseResult.docs`——**与 `program.items` 一一对应**的 `Vec<Option<String>>`，
所以 AST 结构没被污染（`Item` 不加字段）。

### 5.5.2 生成的取舍

- **只看 AST，不跑类型检查**：文档生成不该被「这个文件还没写完」卡住；
  语法错照报（stderr），但条目照出。
- **只列公开项**：`#[internal]` 不列（14 章 §3.8.1）；`#[opaque]` 的字段过滤
  等该属性真正实现后再接。
- HTML 自带内联样式（离线可看，不依赖外部资源）；`search-index.json` 是
  `[{kind, name, signature, doc}]` 数组，给编辑器/IDE 做检索入口。
- **没做**：包级输入（要 `lanc build` 的包图）、跨文件链接、搜索 UI。

## 6. 不做的事

- 不做 GUI（U 轨道）
- 不做 registry / 版本求解（L6 只要 `path` 依赖）
- 不做增量编译（等性能门需要时再说）
- formatter 不做「风格可配置」（一种风格，减少争论）

## 7. 与规划的关系

| 规划条目 | 本设计 |
|---|---|
| §5.6 L6 工具链 | §1–§4 对应四块交付 |
| §8.5 UTF-16 换算 | §1.2 已落地 |
| §0.7 顺序：语言 1.0 → L8/L9 → UI → 编辑器 | TUI 只做骨架，完整编辑器在 E0–E5 |
