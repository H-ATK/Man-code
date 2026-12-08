# manc / man-lsp 命令行契约 v0.1

> 谁调用这些命令：终端用户、CI、ManStudio（子进程）、VSCode/Neovim（经 man-lsp）。
> **契约优先**：实现可以后补，但参数名、退出码、JSON 字段一旦写进这里就不能随意改。

---

## 0. 命名矩阵（品牌一致性）

| 东西 | 名字 | 备注 |
|---|---|---|
| 语言 | Man（口语 `man`） | README 全大写 MAN 亦可 |
| 源文件 | `*.man` | |
| 编译器 | `manc`（Man Compiler） | 避让 Unix 的 `man` 命令，这是硬性理由 |
| 语言服务 | `man-lsp` | |
| 运行时库 | `libman_runtime.a` / `man_runtime.lib` | |
| 编辑器 | ManStudio | |
| 包管理器 | `man-pm` | 阶段五之后再实现 |

> 为什么不用 `man` 当编译器：`man main.man` 会被 shell 送到 `/usr/bin/man` 查手册。
> 这个冲突不是缺陷，是**品牌记忆点**——所有宣传语都可以围绕「man 是手册，manc 才是编译器」来写。

---

## 1. 命令总览

```
manc [OPTIONS] <INPUT.man>        # 编译
manc run [OPTIONS] <INPUT.man> [-- ARGS...]   # 编译到临时目录并立即运行
manc check <INPUT.man>            # 只做词法/语法/语义 + 内存分析，不产码
manc --version
manc --help

man-lsp [--stdio] [--log <path>]  # LSP，默认 stdio 传输
```

---

## 2. `manc` 选项表

| 选项 | 取值 | 默认 | 说明 |
|---|---|---|---|
| `-o, --output <path>` | 路径 | 输入名去 `.man` 后缀 | 产物路径 |
| `--emit <kind>` | `exe` \| `obj` \| `asm` \| `ir` \| `ast` \| `tokens` | `exe` | `ast`/`tokens` 是调试用 JSON 转储，不承诺稳定 |
| `-O <n>` | `0..3` | `2` | `-O0` 便于调试，`-O2` 默认（Man 的卖点是性能） |
| `--target <triple>` | 如 `x86_64-pc-windows-msvc` | 宿主 | v0.1 只保证宿主 |
| `--check` | flag | — | 等价于只跑到 sema，退出码按诊断结果 |
| `--mem-report` | flag | — | 编译成功后往 **stderr** 打峰值内存表（见 §4） |
| `--budget <size>` | `8KB` / `1MiB` | 取源码里的 `budget` | 命令行覆盖源码声明，便于压测 |
| `--strict-budget` | flag | 关 | 峰值超预算从 W0202 升级为 E0201（CI 用，编译中止） |
| `--json` | flag | 关 | 诊断以 NDJSON 写 **stdout**（见 §5.2） |
| `--color <when>` | `auto` \| `always` \| `never` | `auto` | 管道时自动关色 |
| `--no-unused` | flag | 关 | 关闭 W0301 |
| `-Werror` | flag | 关 | 所有 warning 视作 error |
| `-g` | flag | 关 | 生成调试信息 |
| `--rt <path>` | 路径 | 内置 | 指定 `libman_runtime` 位置 |
| `-v, --verbose` | flag | 关 | 打印各阶段耗时到 stderr |
| `-h, --help` / `-V, --version` | | | |

### 2.1 尺寸字面量
`B`（字节）/ `KB`=1000 / `KiB`=1024 / `MB`=1e6 / `MiB` / `GB` / `GiB`。
大小写不敏感，允许空格（`8 KiB`）。

### 2.2 参数校验（必须实现，别让用户猜）

| 情况 | 结果 |
|---|---|
| 没有输入文件 | 退出码 2 + 用法提示 |
| 输入后缀不是 `.man` | 警告 W0010，仍然编译 |
| 文件不存在 | 退出码 2，`E0013: 找不到源文件` |
| `--emit=ir` 且 `-o` 指向目录 | 退出码 2 |
| 未知选项 | 退出码 2 + `试试 manc --help` |

---

## 3. 产物与 `--emit`

| `--emit` | 产物 | 后续处理 |
|---|---|---|
| `exe`（默认） | 可执行文件 | 自动链接，无需用户干预 |
| `obj` | 目标文件 `.o` / `.obj` | 用户自己链接 `man_runtime` |
| `asm` | 汇编文本 `.s` | 给想看代码的人 |
| `ir` | LLVM IR `.ll` | 教学、调试、看优化效果 |
| `ast` | JSON（stdout，忽略 `-o`） | 前端测试 |
| `tokens` | JSON（stdout） | 词法测试 |

产物默认落在**当前工作目录**，不是源文件所在目录（与 clang 一致，避免 surprise）。

---

## 4. `--mem-report` 输出（stderr）

```
$ manc examples/fn.man --mem-report -o fn
function      frame   depth   peak    calls
main            32B      3    168B    add, sum_to
sum_to          48B      2    104B    -
add             16B      1     16B    -
──────────────────────────────────────────────
peak stack    168B  /  budget 8KiB      (2.1%)
static data    64B  (rodata)
recursive     none
verdict       OK
```

- `depth` 是从该函数出发的最长调用链长度。
- 出现递归时：`recursive  fib(SCC#1) -> peak 不可静态界定`，`peak` 列显示 `unbounded`，并附 W0203。
- `verdict` 取值：`OK` / `NEAR BUDGET`（≥80%）/ `OVER BUDGET`。
- 该表只写 stderr，**绝不污染 stdout**（stdout 是程序产物或 JSON 的专用通道）。

---

## 5. 诊断输出

### 5.1 文本模式（默认）

```
examples/fn.man:12:11: error[E0102]: 类型不匹配：期望 i64，却发现 f64
   |
12 |     let x = add 1, 2.0
   |                        ^^^ 这里
   |
   = help: 试试 `add 1, 2 as i64`
```

结构：`文件:行:列: 级别[码]: 文案` → 源码片段（行号 + caret）→ `= help:` 建议。
摘要行：`error: 1 个错误，2 个警告（编译中止）`。

### 5.2 JSON 模式（`--json`）

NDJSON，一行一个对象，便于流式读取。**顺序保证**：所有 diagnostic 在前，summary 在最后一行。

```json
{"type":"diagnostic","file":"examples/fn.man","code":"E0102","severity":"error","message":"类型不匹配：期望 i64，却发现 f64","span":{"start":{"line":12,"col":11,"offset":213},"end":{"line":12,"col":15,"offset":217}},"labels":[{"span":{"start":{"line":12,"col":11,"offset":213},"end":{"line":12,"col":15,"offset":217}},"message":"这里"}],"help":"试试 `add 1, 2 as i64`","fix":null}
{"type":"summary","errors":1,"warnings":2,"peak_stack_bytes":168,"budget_bytes":8192,"verdict":"ok","output":null}
```

字段约定：
- `line` 从 **1** 开始，`col` 从 **1** 开始，`offset` 是 **UTF-8 字节偏移**（LSP 需要的是 UTF-16 code unit，转换由 `man-lsp` 负责，别在编译器里混着做）。
- `severity`：`error` / `warning` / `note` / `help`。
- `fix`：`{"title":"...","edits":[{"start":...,"end":...,"text":"..."}]}` 或 `null`。
- `output`：成功产物的绝对路径，失败为 `null`。

---

## 6. 退出码

| 码 | 含义 | 谁触发 |
|---|---|---|
| `0` | 成功 | 无 error 级诊断（有 warning 仍为 0，除非 `-Werror`） |
| `1` | 编译失败 | 任一 error |
| `2` | 用法错误 | 参数非法、文件不存在 |
| `3` | 运行时内存越界 | **仅 `manc run`**：被编译程序触发 `E_MEM_BUDGET` |
| `70` | 编译器内部错误（ICE） | 断言失败、后端异常；必须打印「这是个 bug，请附源码」 |

> CI 里只用 `0/1/2` 即可判断；`70` 一定要和 `1` 区分开，否则用户的语法错误会把 bug 掩盖掉。

---

## 7. `man-lsp` 契约

### 7.1 启动
```
man-lsp                    # 只用 stdio，无参数
```
- 只支持 stdio 传输（v0.1），不监听 TCP。
- 诊断来源：内部直接调用 `man-frontend` + `man-sema`（**不 spawn manc**，这样才快）。

**已实现（v0.1）**：

| 能力 | 状态 | 说明 |
|---|---|---|
| `initialize` | ✅ | 声明 `textDocumentSync: 1`（Full） |
| `textDocument/didOpen` | ✅ | 解析 + 语义分析 → 发布诊断 |
| `textDocument/didChange` | ✅ | Full 同步，取最后一次 change |
| `textDocument/didClose` | ✅ | 发一条空诊断清掉旧波浪线 |
| `shutdown` / `exit` | ✅ | |
| 未知请求 | ✅ | 回 `-32601 Method not found` |

**位置换算**（最容易错的地方）：Man 的 span 是 **UTF-8 字节偏移**，
LSP 的 `Position.character` 是 **UTF-16 code unit**。中文 1 字符 = 3 字节 = 1 单元，
emoji 1 字符 = 4 字节 = **2 单元**。转换在 `man-lsp/src/convert.rs`，有单测覆盖。

**还没做**：`hover`、`completion`、`definition`、rename、format、semantic tokens。
将来要补这些时，可以考虑换成 `tower-lsp`；目前手写是为了只依赖 `serde_json`，
构建保持在秒级。

### 7.2 VSCode 接入（编辑器无关，任何 LSP 客户端同理）

```jsonc
// .vscode/settings.json
{
  "man.server.path": "C:/path/to/man-lsp.exe",
  "man.server.args": ["--stdio"],
  "files.associations": { "*.man": "man" }
}
```

或装一个 50 行的 VSCode 扩展（`vscode-languageclient/node`），`documentSelector: [{ language: 'man', scheme: 'file' }]`。

---

## 8. 调用示例（验收用例）

```powershell
# 1) 编译并运行（阶段三的验收标准）
manc examples/hello.man -o hello
.\hello                              # 输出 Hello Man

# 2) 只看诊断，不产码
manc check examples/interp.man       # 退出码 0

# 3) 看内存报告
manc examples/fn.man --mem-report -o fn

# 4) 给 ManStudio 用的机器可读模式
manc check examples/budget.man --json --mem-report

# 5) 生成 LLVM IR 看看
manc examples/fn.man --emit=ir -o fn.ll

# 6) 一把梭
manc run examples/fn.man
```

---

## 9. 全局约定（三句话）

1. **stdout 只放两样东西**：编译产物（`--emit=ast/tokens` 的 JSON）或 `--json` 的诊断流。其余全部走 stderr。
2. **错误信息必须可行动**：每条 error 至少给一个 `help` 或一个明确的「这里缺什么」。
3. **退出码是 API**：脚本和 CI 依赖它，改它就是破坏性变更。
