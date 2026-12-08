# Man 语言 · 解耦架构 v0.1

> 一图流 + 组件职责 + 依赖红线 + 仓库布局 + 技术选型。
> 与 `docs/spec/syntax-v0.1.md`（语言契约）、`docs/arch/cli-v0.1.md`（CLI 契约）配套。

---

## 1. 总览

```
                          ┌───────────────────────────────┐
                          │          ManStudio            │  ← 独立仓库/独立 workspace
                          │   Tauri 2 壳 + Web 前端       │     (Rust 后端 + TS 前端)
                          └───────┬───────────────┬───────┘
                    LSP/stdio     │               │  子进程 + 文件
                    (JSON-RPC)    │               │  (spawn, 不链接)
                                  ▼               ▼
    ┌─────────────────────────────────┐   ┌──────────────────────┐
    │           man-lsp               │   │        manc          │
    │  (Rust bin，仅依赖前端+sema)    │   │  (Rust bin，CLI 驱动)│
    └──────────────┬──────────────────┘   └──────────┬───────────┘
                   │                                 │
                   │        ┌────────────────────────┴─────────────────┐
                   │        │                                            │
                   ▼        ▼                                            ▼
        ┌──────────────────────────┐                        ┌────────────────────┐
        │      man-frontend        │  lexer / parser / AST   │  man-codegen-llvm  │
        │  (lib crate，零后端依赖) │                         │  (lib，inkwell)    │
        └────────────┬─────────────┘                         └─────────┬──────────┘
                     ▼                                                  ▼
        ┌──────────────────────────┐                        ┌────────────────────┐
        │        man-sema          │  符号表 / 类型 / 内存分析 / 诊断  │   LLVM 18/19      │
        │  (lib crate)             │                         │  (外部依赖)        │
        └──────────────────────────┘                         └─────────┬──────────┘
                                                                        ▼
                                                              object / asm / LLVM IR
                                                                        ▼
                                                        ┌──────────────────────────┐
                                                        │  链接器 (lld / link.exe)  │
                                                        │  + libman_runtime.a      │
                                                        └────────────┬─────────────┘
                                                                     ▼
                                                              ./app(.exe)
```

**一句话**：编译器是一根直线管道（前端 → sema → 后端 → 链接），编辑器是**进程外的旁观者**，语言服务是**只读的体检医生**。三者只通过「命令行 + stdio + 文件」耦合。

---

## 2. 组件职责表

| 组件 | 形态 | 职责 | 明确不做 |
|---|---|---|---|
| `man-frontend` | lib crate | 词法、语法、AST、源码位置（span）、语法诊断 | 不做类型、不碰 LLVM |
| `man-sema` | lib crate | 符号表、类型检查、内存峰值分析、语义诊断 | 不产码 |
| `man-codegen-llvm` | lib crate | AST/HIR → LLVM IR，优化 pass | 不做语义错误恢复 |
| `man-runtime` | 静态库（Rust `#![no_std]` 起步 / C ABI） | arena、checkpoint、内存防火墙、print、panic | 不含语言逻辑 |
| `manc` | bin crate | CLI 解析、驱动流水线、链接、输出产物 | 不含任何语言规则代码 |
| `man-lsp` | bin crate | LSP over stdio，依赖 `man-frontend` + `man-sema` | **绝不依赖 codegen / LLVM** |
| `ManStudio` | 独立 app | 编辑器 UI、Tauri 命令、进程管理 | **绝不 import 编译器 crate** |

---

## 3. 依赖红线（硬约束，CI 用 `cargo tree` 检查）

### 3.1 允许的依赖方向

```
manc          → man-frontend, man-sema, man-codegen-llvm
man-lsp       → man-frontend, man-sema
man-sema      → man-frontend
man-codegen   → man-frontend, man-sema
ManStudio     → (仅进程边界) manc / man-lsp
```

### 3.2 明令禁止

| 禁止边 | 为什么要禁 |
|---|---|
| `man-lsp → man-codegen-llvm` | 语言服务不该拖进 LLVM 动态库（几百 MB、启动慢） |
| `man-sema → man-codegen-llvm` | 语义层必须能脱离后端单测 |
| `ManStudio → 任意编译器 crate` | 编辑器与编译器必须能独立发版；用户可能只想换个编辑器 |
| `man-frontend → 任何 I/O` | 前端必须是纯函数：`&str → AST`，这样 LSP 才能高频增量调用 |
| `manc → ManStudio` | 反向依赖，禁止 |

> CI 落地：给每个 crate 写一个 `scripts/check-deps.ps1`（或 CI job），解析 `cargo tree -p <crate>` 输出，命中禁止边就 fail。

### 3.3 为什么坚持这条红线

- **ManStudio 崩了不能影响 manc**：编辑器是用户可替换的，编译器是标准。
- **man-lsp 要能秒开**：不带 LLVM，二进制可压到几 MB，VSCode 打开 `.man` 文件时不卡。
- **自举的前置条件**：阶段五要用 Man 重写前端时，前端必须已经是「无依赖纯函数」形态，否则自举等于重写整个宇宙。

---

## 4. 编译流水线（manc 内部）

```
main.man
   │ ① read + 编码检查
   ▼
[lexer] ──tokens(spans)──► [parser] ──AST──► [sema]
                                              │
                                    ┌─────────┴──────────┐
                                    ▼                    ▼
                             typed HIR + 符号表      诊断集合（error/warn）
                                    │                    │
                                    ▼                    └──► ② 文本/JSON 输出
                          [codegen-llvm] ──LLVM IR──► [优化 pass] ──► object
                                                                      │
                                                          ③ link + libman_runtime
                                                                      ▼
                                                                   可执行文件
```

**失败即停**：任一阶段产生 error 级诊断，后续阶段不执行（`--emit=ir` 时到 codegen 为止）。
**单文件优先**：v0.1 一次编译一个 `.man`，不做模块解析，流水线因此可以是纯函数式的。

### 4.1 增量与缓存（LSP 用，非 v0.1 必需）
- `man-frontend` 暴露 `parse(file_id, text) -> (AST, Diags)`，无全局状态。
- `man-lsp` 在内存里维护 `file_id → (version, AST, symbols)`，文本变更只重解析受影响的文件（v0.1 单文件 = 全量重解析，够快）。

---

## 5. 诊断通道（一个源头，三种出口）

诊断结构（唯一真源，定义在 `man-frontend` / `man-diag`）：

```rust
struct Diagnostic {
    code: &'static str,      // "E0101"
    severity: Severity,      // Error | Warning | Note | Help
    message: String,         // 已本地化的用户文案
    span: Span,              // file_id + byte range → (line, col) 在渲染时算
    labels: Vec<Label>,      // 次级位置 + 文案
    fixes: Vec<Fix>,         // 机器可应用的替换（LSP code action 用）
}
```

| 出口 | 谁消费 | 格式 |
|---|---|---|
| `manc` 文本 | 终端 / CI | 带 caret 的彩色片段（`docs/arch/cli-v0.1.md` §5.1） |
| `manc --json` | ManStudio、测试 | NDJSON，一行一条 |
| `man-lsp` | VSCode / Neovim | LSP `textDocument/publishDiagnostics` |

三条通道共用同一份 `Diagnostic`，**不允许任何一条通道自己拼字符串**。

---

## 6. 仓库布局（阶段二开始建 Rust 骨架）

```
Man语言开发/                        ← 当前工作目录 = 源代码根
├─ README.md
├─ Cargo.toml                      # [workspace] members = crates/*
├─ crates/
│  ├─ man-frontend/                # 词法 + 语法 + AST + span
│  ├─ man-sema/                    # 符号表 + 类型 + 峰值内存分析
│  ├─ man-codegen-llvm/            # inkwell 后端
│  ├─ man-runtime/                 # arena + 防火墙（静态库）
│  ├─ manc/                        # CLI 可执行文件
│  └─ man-lsp/                     # LSP 可执行文件
├─ docs/
│  ├─ spec/syntax-v0.1.md
│  └─ arch/{architecture-v0.1.md, cli-v0.1.md}
├─ examples/                       # hello.man / interp.man / fn.man / loop.man / budget.man
├─ tests/                          # 黄金测试：.man 输入 → 期望 stdout / 期望诊断码
└─ scripts/check-deps.ps1

manstudio/                         ← 另一个目录/仓库（阶段四再建，独立 workspace）
├─ src-tauri/                      # Rust：进程管理、文件树、LSP 客户端
└─ src/                            # 前端：Monaco + xterm 风格的极简壳
```

> **ManStudio 放在独立目录而不是 `crates/`**：它不是 cargo workspace 的成员，物理上就杜绝了 `use man_frontend::...`。

---

## 7. 技术选型

| 关注点 | 选择 | 理由 |
|---|---|---|
| 编译器语言 | Rust（edition 2021） | 内存安全 + 生态（inkwell、tower-lsp） |
| 后端 | LLVM 18/19 + `inkwell` | 阶段三要求；先用 `-O0` 跑通，再逐级开优化 |
| 链接 | `lld`（Win 上用 `link.exe` 或 `lld-link`） | 快，且能配 `--emit=obj` 手工链接 |
| LSP | `tower-lsp`（tokio） | 标准实现，省掉协议层 |
| 编辑器 | Tauri 2 + 前端自选 | 体积小、Rust 后端方便管进程 |
| 测试 | `insta`（快照诊断）+ 黄金文件 | 诊断文案改动可控 |
| 平台 | Windows x64 优先 → Linux x64 → arm64 | 当前开发机是 Windows |

环境前置（阶段三才需要）：`rustup`、`LLVM_DIR` 环境变量、`clang`/`lld`。
**v0.1 阶段二不装 LLVM 也能开发**：前端与 sema 全是纯 Rust，`cargo test` 即可验证。

---

## 8. 里程碑映射（与工作清单对齐）

| 阶段 | 任务 | 交付物 | 验证方式 |
|---|---|---|---|
| 一 | 1.1 / 1.2 | 本目录三份文档 + 5 个示例 | 人工评审 |
| 二 | 2.1 / 2.2 | `man-frontend`：lexer + parser | 单测：token 流、AST 快照、10 个错误样例 |
| 三 | 3.1 / 3.2 | `man-sema` + `man-codegen-llvm` + `manc` | `manc examples/hello.man -o hello && ./hello` 打出 `Hello Man` |
| 四 | 4.1 / 4.2 | `man-lsp` + ManStudio | VSCode 里改一个错字看到红色波浪线 |
| 五 | 5.1 / 5.2 | `man-runtime` 防火墙 + 自举 | 超预算程序退出码 3；Man 写的 lexer 通过同一套测试 |

**阶段二的验收标准（提前写死，防止无休止打磨）**：
> `manc --check examples/*.man` 全部零诊断退出 0；`examples/` 里 5 个文件全部能生成 AST 的 JSON 转储（`--emit=ast`，调试用，不对外承诺）。
