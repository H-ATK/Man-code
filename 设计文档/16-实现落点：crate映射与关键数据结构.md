# 16 实现落点：crate 映射与关键数据结构

> 性质：信息性实现现状
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次大改：2026-12-14（对齐事实、去自评、去多真源、标 GAP）
>
> 本章回答"文档里的要求在代码里落在哪"：crate 依赖图、每层关键类型、不变量在代码中的落点、构建/测试入口、以及"新增一个类型变体要改哪些地方"的检查清单。
> **本章为信息性实现映射，不是规范**：crate 划分/文件名/类型会随代码变动，与源码冲突时以仓库源码（各 `crate` 的 `Cargo.toml`/`src/`）为准；语义以 01–15 章为准。

## 1. 范围与目标

- **管**：编译器 workspace 的 crate 划分、依赖方向、每 crate 职责/源文件/关键数据结构、不变量落点、构建与测试脚本、变更检查清单。
- **不管**：各层语义细节（见 04–13 章）、CLI 参数细节（14 章）。

## 2. 约束与不变量

| 约束 | 内容 | 检查 |
|---|---|---|
| C-16-01 | 依赖方向只能是"上层依赖下层"：**`l-frontend` 与 `l-types` 是叶子（无 l-* 依赖）** → `l-hir` → `l-mir` → `l-borrow`/`l-codegen-llvm` → `lanc`；**不许反向**（以各 crate `Cargo.toml` 为准） | `cargo tree`/人工评审 |
| C-16-02 | 两代 crate 并存：`man-*` 是 **v0.1–v0.5 原型（保留参照，不是主线）**；`l-*` 是 **当前主线实现**；新代码不得依赖 `man-*` | grep `man-` 依赖 |
| C-16-03 | 单一布局源：只有 `l-types` 计算布局；其他 crate 只消费 | grep `size_of`/layout 实现 |
| C-16-04 | 一次只动一层：类型层→语义层→代码生成，每层单独编译验证 | 提交评审 |
| C-16-05 | 新增 `Ty`/`HirExprKind`/`Rvalue`/`Terminator`/`Stmt` 等变体后，人工搜所有 `match` 点（`_` 兜底不报警） | 变更清单 §7 |

## 3. crate 清单（当前 workspace，12 个）

### 3.1 主线（l-*，当前实现）

| crate | package | 职责 | 依赖 | 源文件 | 状态 |
|---|---|---|---|---|---|
| `crates/l-frontend` | `l-frontend` | 词法/语法/AST/诊断/span/dump | — | `token.rs`、`lexer.rs`、`parser.rs`、`ast.rs`、`diag.rs`、`span.rs`、`dump.rs`、`lib.rs` | ✅ L1 |
| `crates/l-types` | `l-types` | `TyId`/`TyData`/`TypeTable`/`layout_of`/名义 struct 布局 | — | `lib.rs` | ✅ L2 |
| `crates/l-hir` | `l-hir` | 名字解析、类型检查、typed HIR、属性契约 | `l-frontend`、`l-types` | `hir.rs`、`resolve.rs`、`check.rs`、`lib.rs` | ✅ L2 |
| `crates/l-mir` | `l-mir` | MIR 数据结构、lowering、打印、验证器、DCE | `l-frontend`、`l-hir`、`l-types` | `mir.rs`、`lower.rs`、`print.rs`、`verify.rs`、`dce.rs`、`lib.rs` | ✅ L2 |
| `crates/l-borrow` | `l-borrow` | 借用检查（R23 起 NLL：MIR 后向活跃性，按持有者最后使用结束）、冲突判定、MIR 上登记/冲突/释放 | `l-frontend`、`l-hir`、`l-mir`、`l-types` | `lib.rs`、`check.rs` | ✅ L3 |
| `crates/l-codegen-llvm` | `l-codegen-llvm` | TyId→LLVM 类型、MIR→IR、入口/桩生成 | `l-frontend`、`l-hir`、`l-mir`、`l-types` | `ty.rs`、`emit.rs`、`lib.rs` | ✅ L4 |
| `crates/lanc` | `lanc` | 驱动 CLI：编译/检查/链接/镜像/LSP/DAP/fmt/pkg/edit/audit/doc/build/doctor | `l-frontend`、`l-types`、`l-hir`、`l-mir`、`l-borrow`、`l-codegen-llvm` | `main.rs`、`cli.rs`、`build.rs`、`image.rs`、`lsp.rs`、`dap.rs`、`hover.rs`、`doc.rs`、`fmt.rs`、`pkg.rs`、`targets.rs`、`edit.rs`、`audit.rs`、`term.rs`、`screen.rs`、`sha256.rs` | ✅ L4–L6/L7p |

> 依赖列按各 crate 的 `Cargo.toml` 核对（2026-12-14）：`l-frontend`、`l-types` 无 l-* 依赖；`l-hir` = `l-frontend` + `l-types`；`l-mir` = 再加 `l-hir`；`l-borrow`/`l-codegen-llvm` = `l-frontend` + `l-types` + `l-hir` + `l-mir`；`lanc` = 以上六个。
>
> **计划中、当前不存在**（不得当成已实现）：`l-core`/`l-alloc`/`l-std`（24 章平台契约：host std 最小 API、allocator/`Region`、`PlatformSpec`）；`l-borrow` 需补 ISR 借用（context 维，23 章；`Send`/`Sync` 自动推导已落地 `l-types`，第 147 轮）；`l-codegen-llvm` 需补平台符号/ABI 版本化。对应 22 章 GAP-03/20。

### 3.2 原型（man-*，v0.1–v0.5，保留作对照，不是主线）

| crate | package | 职责 | 依赖 | 说明 |
|---|---|---|---|---|
| `crates/man-frontend` | `man_frontend` | 老前端（AST/lexer/parser/source） | — | 历史原型，架构被 §2 否定（AST 直出 IR 的起点） |
| `crates/man-sema` | `man-sema` | 老语义/内存模型 | `man-frontend` | 参照 |
| `crates/man-codegen-llvm` | `man-codegen-llvm` | 老 codegen（`infer_kind` 猜类型） | `man-frontend` | **反面教材**，不许复用 |
| `crates/manc` | `manc` | 老编译器驱动 | 老三层 | 参照 |
| `crates/man-lsp` | `man-lsp` | 老 LSP | `man-frontend`、`man-sema` | 参照；新 LSP 在 `lanc lsp` |

> 纪律：`l-*` 不得依赖 `man-*`；`man-*` 不再加功能；删/留由 L7 收尾时决定（**当前保留**）。

## 4. 依赖图（主线）

```text
                     lanc（驱动/CLI/镜像/工具）
                       │  依赖 l-frontend / l-types / l-hir / l-mir / l-borrow / l-codegen-llvm
        ┌──────────────┴──────────────┐
        ▼                             ▼
  l-codegen-llvm                  l-borrow
        │                             │
        └──────────────┬──────────────┘
                       ▼
                     l-mir
                       │
                       ▼
                     l-hir
                    ╱     ╲
                   ▼       ▼
           l-frontend    l-types     ← 两者无 l-* 依赖（叶子）
```

**规则**（按 `Cargo.toml`，2026-12-14）：
- `l-frontend`、`l-types` 不依赖任何 l-* crate（叶子；`l-types` 不依赖 `l-frontend`）。
- `l-types` 被 `l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm`/`lanc` 使用；它不依赖它们。
- `l-mir` 不依赖 `l-borrow`/`l-codegen-llvm`（检查/生成都在下游）；`l-hir` 不依赖 `l-mir`。
- `lanc` 能直接依赖全部六个库 crate，是唯一做链接/镜像/文件 IO 的 crate；库 crate 不写文件、不起进程（可测试性）。

## 5. 关键数据结构（按层）

| 层 | 类型（文件） | 说明 |
|---|---|---|
| 前端 | `Program`/`Item`/`Type`/`Stmt`/`Expr`/`Attr`/`AttrArg`（`l-frontend/src/ast.rs`）；`TokenKind`（`token.rs`）；`Diagnostic`（`diag.rs`）；`Span`（`span.rs`） | AST 是语法树，无类型；属性参数是 `AttrArg` |
| 类型 | `TyId(pub u32)`、`TyData`（枚举）、`TypeTable`（`l-types/src/lib.rs`） | `TyId` 是索引；`TyData` 是类型描述；`TypeTable` 是池 + 布局 |
| HIR | `Hir`、`HirFn`、`HirParam`、`HirStatic`、`HirConst`、`HirBlock`、`HirStmt`、`HirExpr`/`HirExprKind`、`HirArm`/`HirArmPat`（`l-hir/src/hir.rs`）；`LocalId`、`ConstId` | 每个 `HirExpr` 带 `TyId`；`Place` 语义在此层表达 |
| MIR | `Mir`、`MirFn`、`MirGlobal`、`Local`、`BasicBlock`、`Place`、`Rvalue`、`ConstValue`、`Terminator`（`l-mir/src/mir.rs`） | CFG：`BasicBlock` 列表 + 终结符；`Place` 带投影 |
| 借用 | `BorrowKind`、`Borrow`、`BorrowSet`（`l-borrow/src/lib.rs`） | 作用域栈式借用登记 |
| 代码生成 | `ty.rs`（TyId→LLVM 类型）、`emit.rs`（逐指令发射）、`lib.rs`（驱动接口） | 禁 `match` 兜底 |

### 5.1 不变量在代码中的落点

| 不变量 | 落点 | 机制 |
|---|---|---|
| INV-01 类型随值 | `HirExpr.ty`、`Mir` 指令操作数类型、`l-codegen-llvm` 查表 | 类型缺失无法构造 |
| INV-02 单一布局 | `l-types::layout_of`（唯一）；`l-hir`/`l-mir`/codegen 只消费 | clang/LLVM 交叉验证测试 |
| INV-03 检查=可降级 | `lanc` 驱动：`--check` 跑到 MIR/借用检查后停 | 同一套 `l-hir`/`l-mir`/`l-borrow` |
| INV-04 无隐藏成本 | `#[no_alloc]`：`lanc` 对 MIR 调用图做不动点检查（2026-12-12 已实现） | 直接/间接 alloc/free 被拒 |
| INV-05/06 安全分层 | **借用**：`l-borrow`；**`Cap`/域**：`l-hir`（`resolve.rs`/`check.rs`） | `E-BORROW-*`（l-borrow）、`E-CAP-*`/`E-DOMAIN-*`（l-hir） |
| INV-07 运行时不是语言 | `lanc` 镜像/链接；core/std 尚未成 crate | freestanding 无 libc |
| INV-08 目标/入口一等 | `lanc::image`、链接脚本（`boot/loader.ld`） | 入口/基址链接期 ASSERT |
| INV-09 静默错值 P0 | 所有层 | 矩阵测试 + 回归测试命名 |
| INV-10 文档从代码生成 | `l-frontend/src/diag.rs` 常量、契约测试 | 文档 ↔ 代码 diff |

## 6. 构建、驱动与测试入口

| 入口 | 命令/文件 | 用途 |
|---|---|---|
| 质量门 | `scripts\check.cmd`（包装 `check.ps1`） | fmt/clippy/test 全绿 |
| 基准 | `scripts\bench.ps1`、`measure.ps1`、`vf_exp*.ps1` | 性能对比/向量化实验 |
| 引导冒烟 | `scripts\boot-m3.ps1` | QEMU 启动 `BLM` |
| 编译器二进制 | `cargo build -p lanc` → `target/debug/lanc.exe` | CLI |
| 集成测试 | `crates/lanc/tests/*`（`cli.rs`、`checks.rs`、`fmt.rs`、`boot.rs`、`interrupts.rs`、`usermode.rs`、`qemu.rs`、`dap.rs`、`drop_frontend.rs`、`mans_lib.rs`、`fuzz_h1.rs`、`fuzz_h2.rs`、`stress_h3.rs`） | 端到端 / fuzz / 压测 |
| 单元测试 | 各 crate `#[cfg(test)]` 模块 | 层内 |

> `tests/lsp.rs`、`tests/pkg.rs`、`tests/diag.rs` **不存在**；LSP/pkg 覆盖在 `checks.rs` 与 `src/*.rs` 单元测试里。D66 的 H0 冒烟在 `l-frontend`/`l-hir`/`l-mir` 的 `tests/fuzz_smoke.rs`。

**测试命名约定**：回归测试名写成"行为 + 条件"，例如 `repeat_array_literal_is_copied_not_pointer_stored`；P0 修复的测试名必须能对应 19 章 P0 编号（文档里写测试名）。

## 7. 变更检查清单（硬规则 8 的落地）

### 7.1 新增/修改 `TyData` 变体

1. `l-types/src/lib.rs`：加变体 + `layout_of` 分支 + `size/align`。
2. `l-hir/src/check.rs`：所有 `match TyData` 点（搜索 `match` + `TyData::`）。
3. `l-mir/src/lower.rs`：MIR 形状（若有新 rvalue/place）。
4. 借用：`l-borrow/src/{check,move_check}.rs`；`Cap`/域：`l-hir/src/{resolve,check}.rs`——是否受影响。
5. `l-codegen-llvm/src/ty.rs`：`TyId → LLVM 类型` 必须穷尽。
6. `l-codegen-llvm/src/emit.rs`：指令/调用/ABI 分支。
7. 测试：类型覆盖矩阵（**已有 `Ty::ALL` = `TyData::ALL_KINDS`**，见 `l-types/tests/matrix.rs`；15 章 §3.3.3）。
8. 文档：本章 + 06/08/12 章同步。

### 7.2 新增/修改语法（关键字/语句/表达式）

1. `token.rs` → `lexer.rs` → `parser.rs` → `ast.rs`。
2. `resolve.rs`（名字/属性）→ `hir.rs`（节点）→ `check.rs`（类型规则）。
3. `lower.rs`（MIR 降级）→ `verify.rs`（不变量）→ `dce.rs`（若涉及副作用）。
4. `emit.rs`（代码生成）→ 测试（IR 形状 + `llvm-as` + 真跑）。
5. 文档：03/04/05/08/09/12 章。

**搜索点命令（实现者用）**：
```powershell
# 找所有可能被漏掉的 match 点（按变体名前缀）
rg "TyData::|HirExprKind::|Rvalue::|Terminator::|HirStmt::|Item::|Stmt::" crates/l-*
```

**规则**：任何 `_ =>`、`unwrap_or(...)`、`infer_kind` 出现在 `crates/l-*` 的语义/代码生成路径上，都是评审重点；`l-codegen-llvm` 禁止 `_ =>`。

## 8. 现状与差距

| 项 | 状态 | 说明 |
|---|---|---|
| 主线 crate 形状 | ✅ | 6 个 `l-*` crate + `lanc` 驱动（共 7 个主线 crate） |
| 原型 crate 隔离 | ✅ | `man-*` 不被 `l-*` 依赖（`Cargo.toml` 核对） |
| 关键类型映射 | ✅ | 本章表 5，按源码核对（2026-12-14）；随代码变动，以源码为准 |
| core/std crate | ⬜ | 尚未独立成 crate；`core` 设施散在 codegen/lanc（13 章给目标布局） |
| 分配效果检查 | ✅ | `#[no_alloc]`：`lanc` 对 MIR 调用图做直接/间接 alloc/free 检查（2026-12-12 已实现） |
| MIR 解释器 | ⬜ | 差分测试依赖，未实现（`l-mir/src/interpret.rs` 不存在） |
| LSP/DAP 拆 crate | 🟡 | LSP 在 `lanc/lsp.rs`、DAP 在 `lanc/dap.rs`、hover/hints 后端在 `lanc/hover.rs`；均未拆 crate |
| fuzz/压测入口 | ✅ | `crates/lanc/tests/fuzz_h1.rs`/`fuzz_h2.rs`/`stress_h3.rs`（D66 H1/H2/H3，见 15 章 §3.6）；非 `fuzz/` libFuzzer |
| 安装/CI | 🟡 | 见 14 章 §3.9/§3.10；`status/manifest.json` 的 `install`/`ci` 门；22 章 GAP-12 |
| 单文件可读性预算 | ⚠️ | 大文件（如 `parser.rs`/`emit.rs`）行长未统计；后续可加"单文件 ≤N 行"预算 |

## 9. 开放问题（OQ）

| 编号 | 问题 | 建议 |
|---|---|---|
| OQ-16-01 | `core`/`std` 是否独立 crate（`l-core`/`l-std`）？ | 建议 L8 前独立；`core` 不依赖 `lanc` |
| OQ-16-02 | 原型 `man-*` crate 何时删除？ | L7 收尾；删除前确认无参照需求 |
| OQ-16-03 | 单文件行数/模块数预算 | 建议单文件 ≤1500 行、crate 内模块按层拆；L7 前统计 |
| OQ-16-04 | `lanc` 是否继续"单二进制多子命令" | 是；LSP/DAP 共享前端，进程隔离 |

## 10. 交叉引用

- AGENTS.md 进度表 / 硬规则 7–10；原文档 §8.1 管线、§8.7–§8.11 实现语言分工（历史依据）。
- 本目录：02（总览）、04–13（各层语义）、14（工具链）、15（测试）、17（路线）、19（风险/决策）、22（GAP：安装/CI 见 GAP-12，Drop/泛型见 GAP-06）。
- **本章为信息性实现映射，不是规范**；`status/manifest.json` 是测试数/阶段/门禁的唯一状态源。
