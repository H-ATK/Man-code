> **2026-12-09 起主线已切换到 L 规划**（《新语言设计路径.md》，L0–L11）。
>
> **本文档描述的是 Man v0.1–v0.5 原型**（`man-frontend` / `man-sema` /
> `manc` / `man-lsp`），保留作参照，**不再是主线**。
> 它的架构（AST 直出 IR、codegen 猜类型、`print` 是语句、依赖 libc）
> 已被规划明确否定。
>
> **当前主线**是 `lanc` + `l-*` crate 的 L 重写（裸机可跑，713+ 条测试）。
> 查最新状态请读 `AGENTS.md` 与 `docs/l0` – `docs/l5`。

---
# Man（MAN）— 一门为硬件调度而生的系统级语言

```
print "Hello Man"
```

> 硬核，极致，去括号。
> 别人问你用什么写底层，你可以说：**「我用 man 写的。」**

---

## 名字这件事，先说清楚

`man` 在 Unix 世界里是「查手册」的命令。所以：

- 语言叫 **Man**
- 源文件是 **`hello.man`**
- 编译器是 **`manc`** —— 不叫 `man`，否则 `man hello.man` 会被 shell 送去查手册
- 语言服务是 **`man-lsp`**，编辑器是 **ManStudio**，包管理器是 **`man-pm`**

记住这句就行：**`man` 是手册，`manc` 才是编译器。**

---

## 这是什么

一门**语法极简、性能极致、自带内存预算机制**的系统级编程语言，专为底层硬件调度场景设计。

五条不可妥协的设计不变量：

1. 语句以换行结束，**不用分号**
2. `@` 只做字符串插值（`print "我在@a家里"`），**永不参与调用**
3. `print` 是语句，不是函数：`print "Hello"`，不加括号
4. 括号只用于分组和精确实参边界，**不给函数调用当装饰**
5. 硬核即直白：无隐式全局状态、无 GC、无异常

再加一条 Man 专属的：**内存是编译期就要算清楚的账**（`budget 8KB` → 编译期算峰值 → 运行期防火墙兜底）。

---

## 架构：一根直线 + 两个旁观者

```
ManStudio ──(LSP/stdio)──► man-lsp ──┐
    │                                ├─► man-frontend ─► man-sema ─► man-codegen-llvm ─► LLVM
    └──(spawn)──► manc ──────────────┘                                       │
                                                                             ▼
                                                                    libman_runtime.a
```

三条红线（CI 会查）：

- `man-lsp` **不依赖** LLVM —— 语言服务必须秒开
- `man-sema` **不依赖** codegen —— 语义层必须能脱离后端单测
- **ManStudio 不 import 任何编译器 crate** —— 编辑器崩了不影响编译器

细节见 [`docs/arch/architecture-v0.1.md`](docs/arch/architecture-v0.1.md)。

---

## 目录

```
Man语言开发/
├─ docs/
│  ├─ spec/syntax-v0.1.md          语言规范（任务 1.1 交付）
│  ├─ spec/pointers-v0.2-draft.md  指针语义草案（待评审）
│  └─ arch/
│     ├─ architecture-v0.1.md      解耦架构 + 依赖红线（任务 1.2 交付）
│     ├─ cli-v0.1.md               manc / man-lsp 命令行契约
│     └─ pre-bootstrap-audit.md    自举前体检清单与结果
├─ crates/
│  ├─ man-frontend/                 词法 + 语法 + AST（纯函数，不碰 I/O）
│  ├─ man-sema/                     符号表 + 类型检查 + 峰值内存
│  ├─ man-codegen-llvm/             Man → LLVM IR 文本
│  ├─ manc/                         命令行：诊断渲染 + 内存报告 + 调 clang
│  └─ man-lsp/                      语言服务（LSP over stdio，诊断）
├─ examples/                       语法示例（同时也是测试输入）
│  ├─ hello.man                    最小程序
│  ├─ interp.man                   @ 插值的全部规则
│  ├─ fn.man                       函数 / 两种调用语法 / budget
│  ├─ loop.man                     while / for / if / break / continue
│  └─ budget.man                   递归 + 内存预算告警
```

---

## 开发环境（Windows，已验证）

本机实测：`rustc 1.100.1` + VS Build Tools `17.14`（MSVC 14.44 / Windows SDK 10.0.26100）。

```powershell
# 1) Rust：直连 static.rust-lang.org 会慢到 4KB/s，走清华镜像
winget install Rustlang.Rustup -e
$env:RUSTUP_DIST_SERVER = 'https://mirrors.tuna.tsinghua.edu.cn/rustup'
$env:RUSTUP_UPDATE_ROOT = 'https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup'
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal
rustup component add rustfmt clippy

# 2) 链接器：msvc 目标必须有 link.exe，rustc 不会替你装
winget install Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

# 3) 验收
cargo test                                  # 31 passed
cargo clippy --all-targets -- -D warnings   # 零警告
cargo fmt --all -- --check                  # 零 diff
```

> 三样缺一不可：**rustup 提供 rustc，Build Tools 提供 link.exe，Windows SDK 提供 kernel32.lib**。
> 只有 rustup 时 `cargo check` 能过（不链接），`cargo test` 会报 `linker link.exe not found`。

### LLVM（代码生成用，便携版）

GitHub Releases 直连会超时（winget 也一样），走清华镜像；`.tar.zst` 是长窗口压缩，
Windows 自带的 bsdtar 内存不够，**要用 `.tar.xz`**：

```powershell
$url = 'https://mirrors.tuna.tsinghua.edu.cn/github-release/llvm/llvm-project/LatestRelease/clang%2Bllvm-23.1.7-x86_64-pc-windows-msvc.tar.xz'
curl.exe -L -o "$env:USERPROFILE\llvm.tar.xz" $url
tar -xf "$env:USERPROFILE\llvm.tar.xz" -C $env:USERPROFILE
Rename-Item "$env:USERPROFILE\clang+llvm-23.1.7-x86_64-pc-windows-msvc" "$env:USERPROFILE\llvm"

$userPath = [Environment]::GetEnvironmentVariable('Path','User')
[Environment]::SetEnvironmentVariable('Path', "$userPath;$env:USERPROFILE\llvm\bin", 'User')
```

装完 `clang --version` 应该输出 `23.1.7`。**不需要管理员权限**，也不装进 Program Files。

### Git（版本控制）

```powershell
# MinGit 便携版：50MB，不装进 Program Files，不要管理员
$url = 'https://mirrors.tuna.tsinghua.edu.cn/github-release/git-for-windows/git/LatestRelease/MinGit-2.56.1.2-64-bit.zip'
curl.exe -L -o "$env:USERPROFILE\mingit.zip" $url
Expand-Archive "$env:USERPROFILE\mingit.zip" -DestinationPath "$env:USERPROFILE\git" -Force
$userPath = [Environment]::GetEnvironmentVariable('Path','User')
[Environment]::SetEnvironmentVariable('Path', "$userPath;$env:USERPROFILE\git\cmd", 'User')
```

> 踩过的坑：Windows PowerShell 5.1 按 **ANSI** 读 `.ps1`，除非文件带 UTF-8 BOM。
> 所以 `scripts/check.ps1` 故意只用 ASCII——否则中文会被解码成乱码、直接语法错误。

---

## 快速开始

**当前状态：`examples/` 下五个文件全部能编译、能运行，输出逐字节符合预期。**

```powershell
cargo run -p manc -- examples/loop.man -o loop.exe
.\loop.exe
```

```
奇数: 1
奇数: 3
奇数: 5
奇数: 7
奇数: 9
k = 0
k = 1
k = 2
B
```

```powershell
cargo run -p manc -- examples/hello.man -o hello.exe
cargo run -p manc -- --emit=ir examples/hello.man     # 只看生成的 LLVM IR
cargo run -p manc -- --check --mem-report examples/fn.man
```

生成的 IR：

```llvm
target triple = "x86_64-pc-windows-msvc"

@.str.0 = private unnamed_addr constant [10 x i8] c"Hello Man\00"

declare i32 @puts(ptr)

define i32 @main() {
entry:
  %0 = getelementptr inbounds [10 x i8], ptr @.str.0, i64 0, i64 0
  %1 = call i32 @puts(ptr %0)
  ret i32 0
}
```

有错时给的是带 caret 的定位：

```
examples/x.man:4:17: error[E0102]: `+` 两边的类型不匹配：i32 和 i64
   |
 4 |     let total = a + b
   |                 ^^^^^
   = help: Man 不做隐式类型转换，需要的话用 `as` 显式转换
```

`--check --mem-report` 的内存报告：

```
function  frame  depth  peak  calls
add         16B      1   16B  -
main        16B      2   40B  add, sum_to
sum_to      24B      1   24B  -
─────────────────────────────────────────
peak stack   40B  /  budget 8KB  (0.5%)
static data  18B  (rodata)
recursive    none
verdict      OK
```

---

## 实现档案

桌面上有一份 [`Man语言关键词与实现档案.md`](../Man语言关键词与实现档案.md)：
每个关键词的语法、语义、实现位置、生成的 IR、诊断码、测试位置和已知限制。

**它是活文档**：每次代码变动都要同步更新，作为上下文丢失时的记忆锚点和
大审查的依据（含"加一个关键词要动哪些文件"的清单）。

---

## 版本边界

当前冻结版本：**v0.1.0**（完整清单见 [`CHANGELOG.md`](CHANGELOG.md)）。

一句话概括：**能写单文件、纯计算、会打印的程序**。
没有指针、结构体、数组、内联汇编，也没有运行时内存防火墙——
离「写操作系统」还差若干阶段，详见 CHANGELOG 的「明确不包含」。

质量门（格式 + lint + 测试一次跑完）：

```powershell
scripts\check.cmd
```

---

## 路线图

| 阶段 | 内容 | 状态 |
|---|---|---|
| 一 | 语法规范 + 架构 + CLI 契约 | ✅ 完成 |
| 二 | Lexer + Parser（`man-frontend`） | ✅ 完成：词法 / 表达式 / 语句 / `fn` / `budget`（93 条测试全绿） |
| 三 | 语义分析 + 峰值内存 + LLVM 后端（`manc` 打通） | ✅ 完成：符号表 / 类型 / 峰值内存 / 代码生成，五个示例全部跑通（195 条测试） |
| 四 | `man-lsp` + ManStudio | 🚧 `man-lsp` ✅（诊断、UTF-16 位置换算、208 条测试）；ManStudio ⬜ |
| 五 | 运行时内存防火墙 + 自举 | ⬜ |

> **自举前必须先做全量体检**：清单在 [`docs/arch/pre-bootstrap-audit.md`](docs/arch/pre-bootstrap-audit.md)。
> 原因很直接——自举会把上游实现的 bug 原封不动搬进新实现，而且搬完更难查。

阶段二的验收标准（提前写死，防止无休止打磨）：

> `examples/` 下 5 个文件全部零诊断解析。

✅ 已达成 —— 见 `crates/man-frontend/tests/parser_budget.rs` 的 `all_five_examples_parse_cleanly`。

---

## 为什么叫 Man

因为硬核，因为强大，因为你写它的时候只想喊一句：

> **What a man!**
