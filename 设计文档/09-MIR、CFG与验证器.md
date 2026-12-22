# 09 MIR、CFG 与验证器

> 性质：规范正文（含信息性实现现状）
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次大改：2026-12-14（对齐事实、去自评、去多真源、标 GAP）

> **本章位置**：typed HIR → **MIR（CFG / Place / checked op / layout）** → 借用 + 能力 + 域 → 单态化 → LLVM IR。
> 本章是中间层的**唯一权威规格**：第 08 章怎么产生 HIR 是它的事，第 12 章怎么翻成 LLVM IR 也是它的事，但"MIR 长什么样、什么算合法的 MIR"由本章定义。

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 第 1 轮（2026-12-11）形状 + 2026-12-14 校准：验证器已为 CFG must-live 数据流（P0-24），Drop/move 部分落地（GL-04a，GAP-06）；§4.2 指令表仍是第 1 轮口径，未全量重生成 |
| 事实基线 | 仓库 `Man语言开发`；`crates/l-mir/src/{mir.rs,lower.rs,print.rs,verify.rs,dce.rs}`、`crates/l-mir/tests/{lower,print,verify}.rs`；测试数不手写，当前值以 `status/manifest.json` 为准 |
| 上游 | 原文档 §4（值/地点/MIR/硬规则）、§8.1（管线）、§8.2b（DCE）、§8.4（目标） |
| 下游 | 第 10 章（借用/能力/域在 MIR 上跑）、第 12 章（MIR → LLVM IR）、第 11 章（失败块的运行期语义） |
| 依赖章 | 06（`TyId`/`layout_of`）、08（HIR 形状）、10（借用遍历顺序）、11（panic 契约） |

---

## 1. 范围与目标

### 1.1 本章管什么

1. **MIR 的数据形状**：`Mir` / `MirFn` / `BasicBlock` / `Statement` / `Terminator` / `Rvalue` / `Operand` / `Place` / `Projection` 的**完整**定义（§4.1，逐字段与源码对齐）。
2. **指令集语义**：每条指令的语法、操作数类型约束、语义、失败模式、验证规则、代码生成映射（§4.2 全表）。
3. **CFG 不变量**：每个基本块有且仅有一个终结符、没有 fallthrough、块编号无语义（§2、§3.2）。
4. **失败语义在 MIR 里的形状**：checked/wrapping 怎么表达、除零/移位越界/MIN÷-1 怎么变成"终结符 + 失败块"而不是块内断言（§4.3）。
5. **文本格式**（`--emit-mir`）：文法、示例、**字段稳定性契约**（§4.4；测试直接断言它）。
6. **MIR 验证器**：逐条检查项、CFG 数据流算法、诊断码、正/负例（§5.6、§6.2、§7）。
7. **`StorageLive`/`StorageDead` 语义**：词法作用域、专用返回槽、配对规则、reachable 检查（§5.3）。
8. **HIR → MIR 降级模式表**：每个 HIR 节点 → MIR 形状 + 笔记 + 已知反例（§4.5、§5.8）。
9. **MIR DCE**（原文档 §8.2b）：保留根/可删/不可删清单、算法、执行顺序、正负例（§5.7、§6.3）。
10. **实现落点与现状差距**：文件、类型、函数、测试名、✅/🟡/⬜ 清单（§6、§7、§8）。

### 1.2 本章不管什么

| 不管 | 归谁 | 理由 |
|---|---|---|
| `TyId` 的构造、`layout_of` 的字段偏移/大小/对齐算法 | 06 章 | MIR 只**消费**布局数字（`Field.offset` / `Index.stride` / `EnumPayload.offset`），不重算 |
| HIR 节点形状、类型推断、`Place` 在 HIR 里的表达 | 08 章 | 本章从"HIR 已经带 `TyId`"开始 |
| 借用登记/释放、冲突判定、`Cap`/域检查 | 10 章 | 借用检查**读** MIR；本章只规定"给借用检查留了哪些信息" |
| LLVM 指令选择、ABI、入口桩、链接 | 12 章 | 本章只给"每条 MIR 指令对应哪条 LLVM 指令"的一句话映射 |
| panic handler 的运行期行为（halt/fault/重启） | 11 章 | 本章只规定"失败块长什么样" |
| 优化（内联、向量化、LTO） | 12/15 章 | MIR 只做**语义保持**的 DCE |

### 1.3 为什么必须有 MIR（而不是 AST 直出 IR）

原文档 §4 与 `docs/l2/mir-design.md` 开篇给了理由，这里收敛成三句可验收的话：

| 问题 | AST 直出 IR 的后果（Man 的 7 个静默错值就是这么来的） | MIR 的对应约束 |
|---|---|---|
| LLVM IR 没有"这是不是一个可写 place"的概念 | `*(p+n)=v` 只能靠 codegen 现场猜，猜错就落到临时槽 | `Place` 是**一等公民**：`local + projections`，投影带类型/偏移/步长 |
| LLVM IR 没有名义类型，只有位宽 | 类型宽度/符号性靠"看指令"反推 → `u64` 用有符号指令 | 每条指令**显式带 `TyId`**：`Binary.ty`、`Cast.from`、`Aggregate.ty`、`Field.ty` |
| 失败语义要么在 codegen 里，要么不存在 | `Statement::Assert` 空实现 → 断言被静默丢弃（真实事故） | 检查是**控制流**：`branch_on(cond, trap_block)`，失败块里 `panic()` + `unreachable` |

---

## 2. 约束与不变量

### 2.1 继承的不变量（01 章 INV-01..INV-10）

| 不变量 | 本章怎么强制 |
|---|---|
| **INV-01 类型随值走** | `Local.ty` / `Place` 每层投影带 `ty` / `Rvalue` 的每个变体都带结果类型（`Binary.ty`、`Cast.ty+from`、`Call.ret`…）。验证器 §5.6 的检查 1/3/4 就是它的机器可检版本 |
| **INV-02 单一布局源** | `Field.offset`、`Index.stride`、`EnumPayload.offset` **全部由 `layout_of` 算出**后写进 MIR；codegen 只做字节 GEP，禁止重算（`emit.rs:352-389`） |
| **INV-03 检查=可降级** | `lanc --check` 跑到 MIR 之后才返回（`main.rs:761-765`），与 `--emit-mir`/正常编译共用同一份 MIR 与同一套验证器 |
| **INV-04 无隐藏成本** | 每条指令只做一件事：没有隐式分配、没有隐式格式化、没有隐式 drop glue。`Repeat` v1 只允许常量初值（§4.5 注 7） |
| **INV-09 静默错值是 P0** | 三条硬规矩写在 `lower.rs:5-8`：块必有终结符 / 不静默丢语句（不支持就 `E-UNSUPPORTED`）/ 中间值落临时局部 |

### 2.2 本章新增的不变量（MIR 级）

| 编号 | 不变量 | 违反后果 | 强制方式 |
|---|---|---|---|
| **M-1** | 每个 `BasicBlock` 有且仅有一个 `Terminator`；**不存在 fallthrough** | codegen 不知道块尾要不要补 `br` → 错值/llvm-as 失败 | 类型层：`BasicBlock.terminator` 不是 `Option`（`mir.rs:80-83`）；测试 `every_block_has_a_terminator` |
| **M-2** | 每条指令的操作数都**有类型**；**没有"默认 i64"** | 宽度/符号性漂移 = 错值 | 操作数只能是 `Operand::{Copy,Move,Constant}`，类型由 `Place`→`Local.ty` 链或 `ConstValue` 自带 `ty` 决定（§3.3） |
| **M-3** | 块编号**没有语义**：验证器与 codegen 不得依赖"某个块编号更大/更小/在最后" | 一改降级顺序就误报或漏报 | 规定见 §3.2；P0-24 后验证器已是 CFG 数据流、不依赖块编号（C-1 已修）；`lower.rs` 的顺序约定对正确性已非必需 |
| **M-4** | 失败路径必须**显式可达**：失败块有终结符 `Unreachable`，且块内有 `Statement::Panic` | 失败被折叠成"什么都不做" | `FnBuilder::finish` 统一填（`lower.rs:1727-1732`） |
| **M-5** | `StorageLive`/`StorageDead` 表达**词法作用域**，不是 liveness 的副产品 | 借用诊断随优化漂移 | §5.3；`lower.rs:227-239` 的配对规则 |
| **M-6** | MIR 必须是**可打印且稳定**的：`--emit-mir` 的输出被测试直接断言 | 格式一改测试全红（这是**特性**，不是负担） | §4.4 稳定性契约；`tests/print.rs`、`tests/lower.rs` |
| **M-7** | DCE 只能**减少**程序，不能改变可观察行为；不得删 `Drop`/`asm!`/调用/经指针的读写 | 删掉副作用 = P0 | §5.7 + `dce.rs:213-261` 的保守判定 |

### 2.3 ⚠️ 与原文档的冲突（必须评审，不得静默按旧说法实现）

| 编号 | 原文档要求 | 仓库实际 | 处置 |
|---|---|---|---|
| **C-1** | §4.2：「MIR 验证器必须用 CFG 数据流，不允许依赖块编号/按块序线性扫描判断 `StorageLive/Dead`」；§4.3-6：「验证器不得要求 join 块必须最后分配/返回块编号最大」；§17.10 第 1 项 | **已修（P0-24）**：`verify.rs:51-61,288-350` 现用 CFG must-live 数据流（`live_in[b] = ∩ live_out[pred]` 不动点，不可达块用全局并集打底），重复 Live 改为**块内**判定；`liveness_verdict_does_not_depend_on_block_numbering` 锁"换块编号结论不变" | **以原文档为准的规则保留**（§6.2 的目标算法即现行实现）；`lower.rs` 的 `emit_return` 新开 exit 块 / `lower_match` join 最后分配仍保留，但已不是正确性必需，可后续简化 |
| **C-2** | `docs/l2/mir-design.md` §4 列了 `Statement::Assert`、`Statement::Nop`、`Terminator::CallThen` | 三者**都不在** `mir.rs` 里；`Assert` 是被 `docs/l4/checked-arithmetic-design.md` §1 **有意删除**的（块内断言会破坏 M-1）；`Nop`/`CallThen` 从未实现 | `D19+（待评审）`：以 `mir.rs` 为准。本章 §4.2 只列**存在**的指令；`CallThen` 若将来要支持内联/Drop，作为新 OQ-09-1 |
| **C-3** | `docs/l2/mir-design.md` §5.5：「MIR 只记录普通加法，具体检查由 codegen 按 profile 决定」 | 仓库相反：检查在 **lowering** 决定（`lower.rs:1801-1812` 按 `overflow_checks` 选 `lower_checked_arith`；D70 下默认与 `-O` 无关），MIR 里能直接看到检查块 | 以仓库为准（更符合 §4.2「失败语义显式」）。文档侧把 `mir-design.md` §5.5 视为过期 |
| **C-4** | §9 测试 17 要求 verifier 负例覆盖「分支一边先 use、循环回边、unreachable、match join、参数」，并报 `E-MIR-NOT-LIVE`/`E-MIR-DEAD-NOT-LIVE` | **部分已补（P0-2 未完全关闭）**：`tests/verify.rs` 现 13 条，含 `double_live_in_one_block_is_still_rejected`、`storage_dead_without_any_live_is_still_rejected`、`liveness_verdict_does_not_depend_on_block_numbering` 与 Drop 负例；`E-MIR-LOCAL` 仍无负例，上述 5 类 CFG 场景仍缺 | P0-2（§8）；"应当有的测试名"见 §7.2（T-1/T-2/T-3/T-7 仍未补） |

---

## 3. 规范正文

### 3.1 定位与管线

```text
AST → 名字解析 → typed HIR（每表达式 TyId） → [本章] MIR(CFG/Place/失败块)
    → 借用+能力+域（10 章） → MIR DCE → LLVM IR（12 章）
```

**MUST**：MIR 不依赖 LLVM（`l-mir` 不引用任何 LLVM crate；`lib.rs:10` 写明"不依赖 LLVM"）。理由是借用/能力/域检查必须能在没有 LLVM 的机器上跑（LSP/CI）。

**MUST**：`l-mir` 不读写文件、不打印到 stderr；所有诊断以 `Vec<Diagnostic>` 返回，由 `lanc` 统一渲染（`lower.rs:18-21` 的 `LowerResult`、`verify.rs:13` 的返回值）。

### 3.2 CFG 规则

1. **入口块恒为 `bb0`**：`blocks[0]` 是入口（`dce.rs:85-87` 从 0 开始、`emit.rs:489-491` 按序发 `bb{bi}`）。这是**唯一**允许的块编号约定。
2. **每个块恰好一个终结符**，类型上强制（M-1）。
3. **没有 fallthrough**：`Goto` 必须显式写；`Return`/`Unreachable` 之后块结束。
4. **`Unreachable` 是合法终结符，不是错误**：穷尽 `match` 的 `otherwise` 就指向 `unreachable` 块（`lower.rs:1193-1196`；测试 `match_without_wildcard_has_unreachable`）。
5. **块可以被多个前驱指向**（join），也可以形成环（回边）。**验证器和 codegen 都必须能处理任意图**。
6. **不允许"隐式块"**：降级器想切块就 `new_block()`（`lower.rs:188-195`），不允许在 `Statement` 序列中间塞"半个终结符"。

### 3.3 每操作数都带类型的实现方式（禁止"默认 i64"）

MIR 没有"操作数类型"字段，类型从**值本身**推出来，且**只有两条路**：

| 操作数 | 类型来源 | 代码位置 |
|---|---|---|
| `Operand::Copy(place)` / `Move(place)` | `Local.ty` 沿 `projections` 逐层替换：`Field.ty` / `Index.elem` / `Deref.ty` | `verify.rs:208-218`（`place_ty`）、`emit.rs:402-412` |
| `Operand::Constant(Int{ty})` / `Float{ty}` | `ConstValue` 自带 `ty` | `mir.rs:268-282` |
| `Operand::Constant(Bool)` | `bool`（布局 1 字节） | `mir.rs:279`、`l-types` 的 `TyData::Bool` |
| `Operand::Constant(Char)` | `char`（布局 4 字节） | `mir.rs:280` |
| `Operand::Constant(Unit)` | `()`（零大小） | `mir.rs:281` |

**MUST NOT**：出现"这个操作数是 i64，因为默认是 i64"的推断。**硬规则**：`codegen` 里任何 `unwrap_or(i64)` / `infer_kind` 都是 P0（原文档 §4.3-1、`docs/l0/01-failure-model.md` 规则 5）。

**⚠️ 已知例外（P1-3）**：`lower.rs:434` 的 `let local_ty = init.as_ref().and_then(|e| e.ty).or(*ty).unwrap_or(self.ret);` —— 当 `let` 既无初值类型又无注解时，**退回函数的返回类型**而不是报错。check 阶段本应先报 `E-INFER-AMBIGUOUS`/`E-MISSING-TYPE` 把它拦住（`docs/l2/diagnostics.md`），所以正常路径不可达；但这属于"兜底猜类型"，应改成 `?` 提前返回（§8 P1-3）。同理 `lower.rs:1550-1553`、`1585-1598`、`1713-1715` 的 `expr.ty.or_else(|| self.rvalue_ty(&rv))` 是**从降级结果反推类型**——它比"猜 i64"精确（反推的是真实结果的 `TyId`），保留但在 §5.8 L-8/L-9 注明动机。

### 3.4 失败语义在 MIR 里的表达（三选一，没有第四种）

| 表达 | 用在哪 | 为什么不用别的 |
|---|---|---|
| **终结符 + 失败块**（`SwitchInt`→`trap`） | 除零、取余零、移位越界（含负数移位缺口见 §4.2.8）、`MIN/-1`、整数 `+ - *` 溢出（**所有优化级别，D70**）、数组越界、`f as iN` 的 NaN/越界 | 块内断言会破坏 M-1（`docs/l4/checked-arithmetic-design.md` §1） |
| **指令自带的失败语义**（`Div`/`Rem`/`Shl` 等） | 已由上面的检查保护，指令本身不再检查 | 检查必须在 MIR 可见 |
| **显式 checked/wrapping 变体** | `BinOp::Checked*` / `Wrapping*`（**当前无生产者**，见 §8 P1-1） | 便于 `--emit-mir` 一眼看出语义 |

**陷阱块（trap block）规则**（`lower.rs:250-260`、`1727-1732`）：

```text
fn trap_block() -> BlockId      // 每个函数一个，懒建，复用
finish():
    trap.stmts.push(Statement::Panic)      // call @l.panic
    trap.terminator = Unreachable
```

**MUST**：同一函数的所有检查共用一个陷阱块（避免块爆炸）。**MUST**：陷阱块的终结符是 `Unreachable`，不是 `Return`。

---

## 4. 表格与文法

### 4.1 数据结构全表（逐字段对齐 `crates/l-mir/src/mir.rs`）

```rust
// mir.rs:17-22
pub struct Mir {
    pub fns: Vec<MirFn>,
    pub globals: Vec<MirGlobal>,      // 全局数据（static / static mut）
}

// mir.rs:24-43
pub enum GlobalInit { Zero, Int(u64), Bool(bool) }   // v1 只有这三种
pub struct MirGlobal {
    pub name: String,
    pub ty: TyId,
    pub init: GlobalInit,
    pub mutable: bool,
    pub used: bool,                   // #[used] → @llvm.used，防被优化掉
    pub align: Option<u64>,           // #[repr(align(N))]；None = 自然对齐
}

// mir.rs:54-70
pub struct MirFn {
    pub name: String,
    pub is_panic_handler: bool,       // LLVM 符号固定 l.panic
    pub is_entry: bool,               // 裸机入口：codegen 生成 _start 桩
    pub is_naked: bool,               // 不生成序言/尾声
    pub is_interrupt: Option<u32>,    // #[interrupt(N)] → 生成 <name>_isr 裸桩
    pub params: Vec<LocalId>,         // 必须是 locals[0..n]
    pub ret: TyId,
    pub locals: Vec<Local>,
    pub blocks: Vec<BasicBlock>,
    pub span: Span,
}

// mir.rs:72-77
pub struct Local { pub ty: TyId, pub name: String, pub mutable: bool }

// mir.rs:79-83 —— terminator 不是 Option：M-1 在类型层强制
pub struct BasicBlock { pub stmts: Vec<Statement>, pub terminator: Terminator }

// mir.rs:92-129
pub struct Place { pub local: LocalId, pub projections: Vec<Projection> }
pub enum Projection {
    Field { name: String, ty: TyId, offset: u64 },      // offset 来自 layout_of
    Index { elem: TyId, stride: u64, index: LocalId },  // stride 来自 layout_of
    Deref { ty: TyId },
}

// mir.rs:294-334
pub enum Statement {
    Assign { place: Place, value: Rvalue },
    StorageLive(LocalId),
    StorageDead(LocalId),
    Asm { template: String, args: Vec<(AsmReg, Operand)>,
          outputs: Vec<(AsmReg, Place)>, options: Vec<String> },
    Panic,                            // 只在失败块里；后接 Unreachable
    Drop { place: Place },            // GL-04a：跑 drop glue（needs_drop 类型）
}

pub enum Terminator {
    Goto { target: BlockId },
    SwitchInt { discriminant: Operand, targets: Vec<(u64, BlockId)>, otherwise: BlockId },
    Return { value: Option<Operand> },     // 返回值直接带在终结符上
    Unreachable,
}
```

| 关键设计点 | 值 | 理由 |
|---|---|---|
| `LocalId` 就是 `locals` 下标 | `LocalId(u32)` | 简单；`Local.ty` 是唯一类型源 |
| 参数位置 | `locals[0..params.len()]` | codegen 在入口块一次性写参数槽（`emit.rs:470-478`） |
| 专用返回槽 | 普通 `Local`，`live` 一次、永不 `dead` | 见 §5.3 |
| `Return` 带值 vs 返回槽 | **两者都有**：值先写返回槽，再 `Return(Some(Copy(ret_slot)))` | 保证"返回前释放局部"不违反"用之前必须 live"（`lower.rs:121-124`） |
| `Place` 是否带 `volatile`/`align` | **不带** | 原文档 §4.1 提到 place 带对齐/volatile；v1 的 volatile/原子访问走独立右值 `Rvalue::Volatile*` / `Rvalue::Atomic*`（`verify.rs:523-580`），不在地点里 |
| `Statement::Drop` | **已存在（GL-04a 部分落地）** | `Statement::Drop{place}`（`mir.rs:634-641`）+ codegen drop glue；Drop trait/pattern binding/泛型 move 未做（GAP-06），见 §5.4 |

### 4.2 指令集全表

> 每条给定：**语法**（Man 源码里长什么样）/ **操作数类型** / **语义** / **失败模式**（三分类：报错/有定义/错值；UB 只在 `unsafe`） / **验证规则**（§5.6 的编号） / **codegen 映射**（一句话，细节在 12 章）。

#### 4.2.1 `Statement`（6 条）

| 指令 | 语法来源 | 操作数类型 | 语义 | 失败模式 | 验证规则 | codegen |
|---|---|---|---|---|---|---|
| `Assign{place, value}` | 任何赋值 / `let` / 存活器插入 | `place` 的类型必须 `== value` 的结果类型 | 把右值写进地点 | 类型不等 = **报错** `E-MIR-MISMATCH`（验证器 4） | 3,4,5 | `place_addr` + `store`；聚合值整体 load/store（`emit.rs:660-698`） |
| `StorageLive(id)` | `let` 声明处 / 参数入口 / 临时变量创建 | `id` 必须是合法局部 | 局部进入活跃期（词法作用域开始） | 两次 Live = **报错** `E-MIR-DOUBLE-LIVE`（验证器 10） | 10 | **无**（`emit.rs:543`）——alloca 在函数入口一次发完 |
| `StorageDead(id)` | 作用域结束 / 返回前配平 | 同上 | 活跃期结束（借用在此释放，见 10 章） | 未 Live 就 Dead = **报错** `E-MIR-DEAD-NOT-LIVE`（验证器 11） | 11 | **无** |
| `Asm{...}` | `asm!("...", in(reg) a, out(reg) b)` 当**语句**用 | `args: (AsmReg, Operand)`；`outputs: (AsmReg, Place)`；`options ⊆ {nostack,preserves_flags,nomem,pure,readonly}` | 内联汇编；`$N` 按**全部操作数**（parser 侧计数）编号 | 未知 option = **报错** `E-ASM-OPTION`（parser 期）；未知约束 = **报错** `E-PARSE-ASM-CONSTRAINT`；`$N` 越界 = **报错** `E-PARSE-ASM-PLACEHOLDER`；`inout`/`lateout` 被**静默丢弃** = P0 候选（§8 P0-5） | **验证器不检查**（`verify.rs:62`）⚠️ | `call void asm [sideeffect] "..."`，约束 `r` / `{dx}` / `=r` / `={dx}`（`emit.rs:544-603`） |
| `Panic` | 失败块的唯一语句 | 无 | 调 `@l.panic`（`#[panic_handler]` 的符号） | 没有 handler = **报错** `E-NO-PANIC-HANDLER`（在 `lanc` 层，见 11 章） | 无（验证器跳过） | `call void @l.panic()` 后接 `unreachable`；handler **必须发散**：返回型报 `E-PANIC-HANDLER-RET`（第 133 轮 GAP-01 关闭，MIR 验证器检查 CFG 不可达 `Return`） |
| `Drop{place}` | 隐式析构（函数返回 / `unsafe`/`unchecked`/`if`/循环体词法块 / `match` arm 临时值）与显式 `drop(v)` | `place` 的类型必须 `needs_drop`（`String`/`Vec`/含它们的聚合）；基址/下标局部 Drop 前必须 live | 跑 drop glue（`String`→`free`、`Vec` 逐元素、聚合逆声明序） | 类型不需要析构 = **报错** `E-MIR-DROP`（验证器 12） | 12 | 按类型发 `free`/逐元素析构（GL-04a）；DCE **不删** Drop（`dce.rs:153,660-662`） |

#### 4.2.2 `Terminator`（4 条）

| 终结符 | 语法 | 操作数类型 | 语义 | 失败模式 | 验证规则 | codegen |
|---|---|---|---|---|---|---|
| `Goto{target}` | `if`/`while`/`loop`/`break`/`continue`/`match` 分支收尾 | `target < blocks.len()` | 无条件跳转 | 悬空块 = **报错** `E-MIR-BLOCK`（验证器 6） | 6 | `br label %bbN`（回边可挂 `llvm.loop.vectorize.width`，`emit.rs:1213-1244`） |
| `SwitchInt{discriminant,targets,otherwise}` | `if c {}`、`while c {}`、`match e {}`、每次失败检查 | 判别式必须是 `Int`/`Bool`（`Bool` 允许，IR 里是 i8） | 整数/布尔多路分支 | 判别式非整数 = **报错** `E-MIR-SWITCH-NOT-INT`（7）；重复值 = **报错** `E-MIR-DUP-TARGET`（8）；悬空块 = 6 | 6,7,8 | `bool` + 单臂 `0 -> X` ⇒ `icmp ne i8 v,0` + `br i1`（**不是** zext+switch，性能必需）；否则 `switch iN v, label %otherwise [ ... ]`（`emit.rs:1245-1288`） |
| `Return{value}` | `return e` / 函数尾 / 裸 `return` | `value` 的类型**应等于** `f.ret`（⚠️ 验证器**不查**，见 §5.6 缺口） | 返回值并结束函数 | `()`/`!` 函数必须 `None` | 5（只查操作数是否 live） | `ret void` / `ret iN v`（`emit.rs:1289-1300`） |
| `Unreachable` | 穷尽 `match` 的 `otherwise`、trap 块、降级收尾补全 | 无 | 不可达；LLVM 可据此优化 | 若真被执行 = UB（LLVM `unreachable`）→ 必须保证只在"逻辑上不可达"处 | 无 | `unreachable` |

#### 4.2.3 `Rvalue`（本章口径 15 条；当前实现变体更多，见 §8.2 说明）

| 变体 | 语法来源 | 操作数类型 | 语义 | 失败模式 | 验证规则 | codegen |
|---|---|---|---|---|---|---|
| `Use(place)` | `x`、`p.x`、`a[i]`、`*p` 的读 | place 类型 = 环境期望类型 | 读一个地点 | 未 live 读 = **报错** `E-MIR-NOT-LIVE`（5）；类型不等（在 `Assign` 里）= 4 | 4,5 | `place_addr` + `load` |
| `Const(v)` | 字面量 / 编译期常量 | `Int{value,ty}` / `Float{value,ty}` / `Bool` / `Char` / `Unit` | 常量 | 字面量超范围 = **报错** `E-LIT-RANGE`（在 check 期，不在 MIR） | 无 | 立即数；`int_const` 按宽度掩码、有符号按补码打印（`emit.rs:1321+`） |
| `Binary{op,lhs,rhs,ty}` | `a+b`、`a<b`、`&`、`<<`… | `lhs`/`rhs` 类型必须一致（check 保证）；`ty` 是**结果**类型（比较是 `bool`） | 二元运算 | 除零/移位越界等**不在这条指令里**：由外层检查块保护；指针算术不走这里（走 `PtrOffset`） | 5（操作数 live） | 整数 `add/sub/mul/sdiv/udiv/srem/urem/and/or/xor/shl/lshr/ashr` + `icmp`；浮点 `fadd/fsub/fmul/fdiv/frem` + `fcmp`；符号性查**操作数**类型（`emit.rs:830-877`） |
| `BinaryUnchecked{op,lhs,rhs,ty}` | `unchecked { a + b }`（D70：上下文关键字 `unchecked`，只有块内整数 `+ - *`） | 同 `Binary`；`ty` 是整数类型 | 二元运算，**假设不溢出** → codegen 发 `nsw`/`nuw` | 溢出 = **UB**（不是回绕，不是 panic；`unchecked` 是性能承诺） | 5（操作数 live；类型检查同 `Binary`） | `add/sub/mul nsw/nuw`（`mir.rs:255-262`、`lower.rs:3202-3224`） |
| `Unary{op,operand,ty}` | `-x`、`!b` | `Not` 只用于 `bool`（check 强制）；`Neg` 只用于数值 | 一元：取负 / 逻辑非 | **`-MIN` 没有任何检查**（见 §8 P0-3 / 11 章 C-11-1）：所有优化级别都静默回绕；D70 的二元 `+ - *` 不覆盖一元 `-` | 5 | `Neg` → `sub iN 0, v`；`Not` → `xor`（bool 用 `1`，非 bool 用 `-1`，`emit.rs:940-955`） |
| `Cast{operand,ty,from}` | `x as u8`、`p as usize`、`f as i64` | `from` 必须是操作数的真实类型（**不能省**：浮点转整数要 trap） | 显式转换 | 整数↔整数：截断/扩展 = **有定义**；浮点→整数：NaN/越界 = **panic**（检查在 lowering 插，`lower.rs:1228-1300`）；指针↔整数：unsafe 契约 | 5 | `trunc/zext/sext`、`fptrunc/fpext`、`sitofp/uitofp`、`fptosi/fptoui`、`ptrtoint/inttoptr`、同宽 `bitcast`（`emit.rs:957-1042`） |
| `PtrOffset{base,index,elem,negate}` | `p + n`、`p - n`（`*mut T`/`&T`） | `base` 是指针/引用；`index` 是整数；`elem` 是元素类型 | 按 `elem` 大小偏移（**不乘**步长：`getelementptr elem, ptr base, i64 n`） | 越界 = UB（指针算术本身只能通过 `unsafe` 生成） | 5 | `sext` 到 i64 →（`Sub` 时取负）→ `getelementptr elem, ptr base, i64 n`；**不加 `inbounds`**（`emit.rs:709-738`） |
| `GlobalAddr{name}` | 表达式里出现 `static` 名（= 取地址） | 结果类型由使用处决定（`*mut T`） | 全局符号地址 | 名字不在 `mir.globals` = 降级期 bug（`lower.rs:977-982` 用 `?` 返回 `None` → `E-UNSUPPORTED`） | ⚠️ 不查（`rvalue_ty` 返回 `None`，类型一致性检查被跳过） | `@name`（`emit.rs:740`） |
| `Repeat{value,count,ty}` | `[v; N]` | `value` 必须是常量（表达式位置只支持整数/`bool`；`static` 初值只支持 `0`） | 重复初始化 | 非常量初值 = **报错** `E-UNSUPPORTED`（`lower.rs:1005-1012`）；非零 `count > 1024` = **codegen panic**（`emit.rs:758-760`）⚠️ 违反硬规则 2 | ⚠️ 只查 4（类型一致） | 零值 → `alloca` + `store zeroinitializer`；非零 → 展开成常量数组 `store [N x T] [..]`（≤1024） |
| `Aggregate{ty,fields}` | `Point(1,2)`、`[1,2,3]`、`E::A`、`E::B(3)` | `fields` 顺序 = 布局顺序；**枚举约定：field 0 = tag**（u32 常量） | 构造聚合值 | 字段数/类型不对 = check 期 **报错**（`E-CALL-ARITY`/`E-TYPE-MISMATCH`） | 4 | `alloca i8, i64 size, align A` + 逐字段 `getelementptr i8` + `store`；返回**地址**（调用方整体 load/store）；枚举 payload 偏移问布局层（`emit.rs:1100-1139`） |
| `Ref{place,mutable,ty}` | `&x`、`&mut x` | 结果类型是 `&T`/`&mut T` | 取地址（安全引用） | 借用冲突 = **报错** `E-BORROW-CONFLICT`（10 章，不在验证器） | 5 | `place_addr`（指针值，**不 load**） |
| `OverflowFlag{op,lhs,rhs,ty}` | 内部构造（乘法溢出检查） | `op ∈ {Add,Sub,Mul}`；`ty` 是**参与运算的整数类型** | 返回 `bool`：`true` = 溢出 | 本身不失败 | ⚠️ 只查类型（`rvalue_ty` 固定返回 `bool`）与操作数 live | `llvm.{s,u}{add,sub,mul}.with.overflow.iN` → `extractvalue ... , 1` → `zext i1 to i8`（`emit.rs:779-803`） |
| `Call{callee,args,ret}` | `f(a,b)`、`lib::f(x)` | `args` 类型 = 形参类型（check 保证）；`ret` 是返回类型 | 函数调用 | 被调用者可能 panic（**不是**本条指令的失败模式，而是 11 章的链接契约） | 4,5（不查 arity/签名 ⚠️） | `call {ret} @name(args)`；`void` 返回时 `call void`；`Callee::Lib` → `lib.name`（`emit.rs:1049-1077`） |
| `Asm{template,args,outputs,options}` | `asm!` 出现在**需要值**的位置 | 同 `Statement::Asm`；单输出时整个 asm 是"有返回值"的 | 值位置的内联汇编 | 同 `Statement::Asm`；**值位置会丢 `outputs`**（`lower.rs:1046-1051` 显式 `outputs: Vec::new()`）⚠️ | 验证器不查；`rvalue_ty` 固定当 `()` | 委托给 `Statement::Asm` 发射，再返回占位 `("0","i32")`（`emit.rs:1082-1098`） |
| `EnumTag{place,enum_ty}` | `match e` 读判别式 | `place` 是枚举类型 | 读 tag | — | ⚠️ `rvalue_ty` 返回 `None` → 类型检查被跳过 | `load i32, ptr base`（tag 固定偏移 0、宽 i32，`emit.rs:1141-1147`） |
| `EnumPayload{place,enum_ty,variant,index,ty,offset}` | `match` 里绑定 `E::B(x)` 的 `x` | `offset` 由 `enum_payload_field_offset` 算 | 读变体第 `index` 个 payload 字段 | 变体/下标越界 = check 期 **报错** | ⚠️ 只查 4 | `getelementptr i8, base, offset` + `load ty`（`emit.rs:1149-1163`） |

#### 4.2.4 `Operand` / `ConstValue` / `Callee` / `AsmReg`

| 类型 | 变体 | 说明 |
|---|---|---|
| `Operand` | `Copy(Place)` | 读并复制（v1 **唯一**由降级产生的形式） |
| | `Move(Place)` | 语义上转移所有权；**降级器从不产生**（`lower.rs` 里只有两处消费、无生产）→ 见 §8 P1-1 |
| | `Constant(ConstValue)` | 立即数；`asm_arg` 显式**拒绝**常量操作数（`lower.rs:1567-1582`） |
| `ConstValue` | `Int{value:u64,ty}` | 用 `u64` 存补码；`-1` 就是 `u64::MAX`（`lower.rs:1444`） |
| | `Float{value:f64,ty}` | 按 `f64` 存；`ty` 是 f32/f64；f32 在 codegen 侧按 f32 舍入（`emit.rs:510-514`） |
| | `Bool` / `Char` / `Unit` | 无独立类型字段（类型由内建 `TyId` 查，`verify.rs:245-259`） |
| `Callee` | `Fn(FnId)` | 同 TU 函数；名字表 `fn_names` |
| | `Lib{lib,name}` | `.mans` 库函数；符号 `lib.name` |
| `AsmReg` | `Any` | `in(reg)` → LLVM `"r"` |
| | `Fixed(String)` | `in("dx")` → LLVM `"{dx}"`；**不做寄存器名合法性校验** ⚠️（§8 P1-5） |

#### 4.2.5 `Projection`（3 条）

| 投影 | 语义 | 数字从哪来 | codegen |
|---|---|---|---|
| `Field{name,ty,offset}` | `p.f` | `layout_of` + `field_by_name`（`lower.rs:934-944`、`1649-1659`） | `getelementptr i8, ptr base, i64 offset`（**字节** GEP，不按结构体类型） |
| `Index{elem,stride,index}` | `a[i]` | `stride = layout_of(elem).size`（`lower.rs:952`、`1668`） | 读下标 → 扩到 i64 → `mul stride` → 字节 GEP（`emit.rs:359-390`） |
| `Deref{ty}` | `*p` | `ty` = 解引用后的类型 | `load ptr, ptr base` 得到新地址 |

**注意**：`Index` 里存的是**下标的 `LocalId`**，不是值——所以下标表达式必须先落进一个局部（`lower.rs:954-960`）。这也是 `Place` 不能直接表达 `a[i+1]` 的原因：下标先算成临时，再作为投影的一部分。

#### 4.2.6 `BinOp` / `UnOp` 全枚举（23 + 2）

| 类别 | 变体 | 谁产生 | codegen |
|---|---|---|---|
| 算术 | `Add Sub Mul Div Rem` | `lower_binop`（`lower.rs:1778-1800`） | `add/sub/mul`、`sdiv/udiv`、`srem/urem` |
| 位 | `BitAnd BitOr BitXor Shl Shr` | 同上（AST 的 `And`/`Or`/`BitAnd`/`BitOr` 都映射到 `BitAnd`/`BitOr`） | `and/or/xor`、`shl`、`lshr/ashr`（看符号性） |
| 比较 | `Eq Ne Lt Le Gt Ge` | 同上 | `icmp eq/ne/slt…` + `zext i1 to i8` |
| **checked** | `CheckedAdd CheckedSub CheckedMul` | **无生产者** ⚠️（只有 print/codegen 认识） | 与普通 `add/sub/mul` **完全相同**（`emit.rs:908-910`）——检查早就在 CFG 里 |
| **wrapping** | `WrappingAdd WrappingSub WrappingMul` | **无生产者** ⚠️ | 同上 |

| `UnOp` | 语义 | codegen |
|---|---|---|
| `Not` | `!b`（只用于 `bool`） | `xor i8 v, 1`（非 bool 用 `-1`） |
| `Neg` | `-x`（数值） | `sub iN 0, v` |

#### 4.2.7 显式 checked / wrapping 的现状与目标

| 层 | 现状 | 证据 |
|---|---|---|
| 语言表面 API `a.checked_add(b)` / `wrapping_*` / `overflowing_*` / `saturating_*` | ⬜ **不存在**（没有这些内建名；方法调用语法已存在，但 `checked_*` 未接进语言层） | 无 `checked_add` 内建名；`docs/l0/01-failure-model.md` §2.2 只是**目标**；`Wrapping<T>`/`wrapping_*` 属 1.0 内（D103）|
| MIR 的 `BinOp::Checked*` / `Wrapping*` | 🟡 枚举在、**无生产者**、codegen 当普通运算 | `mir.rs:153-160`、`print.rs:277-282`、`emit.rs:908-910` |
| 实际做检查的通道 | ✅ `OverflowFlag`（乘法）+ 位技巧（加减，`lower_checked_arith`）+ 比较块（除零/移位/MIN÷-1/数组越界/`f as iN`）；**D70：默认所有 `-O` 级别都开** | `lower.rs:1801-1812` 选路 |
| `Rvalue::OverflowFlag` | ✅ 已实现，用于**乘法溢出检查**（加法/减法用位技巧）；检查开关是 `overflow_checks`（默认 `true`，与 `-O` 无关），`--overflow-checks=off` 才不生成 | `lower.rs:3193-3255`；回归 `overflow_checks_follow_opt_level_and_can_be_overridden`、`overflow_traps_in_release_builds` |

**规范（目标形态，`D19+（待评审）`）**：一旦语言层支持 `checked_add`，**MUST** 降级成 `BinOp::CheckedAdd` + 失败块（而不是 `OverflowFlag` + 手写比较），这样 `--emit-mir` 能直接读出用户意图；`Wrapping*`（对应 1.0 内的 `Wrapping<T>`/`wrapping_*`）则**不生成任何检查**，是有定义的显式回绕，不得受 `debug`/`-O` 影响。注意 `unchecked {}` **不是** wrap API：它是"假设不溢出"的性能承诺（溢出=UB，发 `nsw`/`nuw`），要 wrap 写 `Wrapping<T>`。

#### 4.2.8 失败检查通道对照表（哪条运算走哪条路）

| 运算 | 检查时机 | MIR 形状 | 检查发生在 | 证据 |
|---|---|---|---|---|
| `a / b`、`a % b`（整数） | **永远**（除数是非零常量时省；`--overflow-checks=off` 也**不**关） | `Binary::Ne` + `branch_on(ne, trap)` | lowering | `check_nonzero`（`lower.rs:3095+`） |
| 有符号 `a / -1`、`a % -1`（`a==MIN`） | **永远**（有符号；除数常量非 -1 时省） | `Eq(b,-1) & Eq(a,MIN)` → `Not` → `branch_on` | lowering | `check_min_div`（`lower.rs:3351+`） |
| `a << b`、`a >> b` | 默认**永远**（移位量是范围内常量时省）；**`--overflow-checks=off` 时整条检查不生成**（`lower.rs:3423`）；越界/负移位均 trap（第 133 轮 GAP-01 关闭；`check_shift_range` 先查 `amount >= 0`） | `Lt(b, bits)` + 负值检查 → `branch_on` | lowering | `check_shift_range`（`lower.rs:3422-3447`） |
| `a + b`、`a - b`（整数） | **所有优化级别（D70 / P0-26）**；`--overflow-checks=off` 才回绕 | 位技巧：有符号 `((a^t)&(b^t))<0`（加法）/ `((a^t)&(a^b))<0`（减法）；无符号 `t<a` / `a<b` → `Not` → `branch_on`；值由独立 `Binary` 算 | lowering | `lower_checked_arith`；减法公式 P0-23 已修（`subtraction_does_not_false_positive_overflow`、`subtraction_still_detects_real_overflow`） |
| `a * b`（整数） | **所有优化级别（D70）**；`--overflow-checks=off` 才回绕 | `OverflowFlag(Mul)` → `Not` → `branch_on`；值由独立 `Binary` 算 | lowering | `lower_checked_arith`（`lower.rs:3232-3255`）；`overflow_traps_in_release_builds` / `overflow_wraps_with_explicit_off_in_release` |
| `unchecked { a + b }`（整数） | 不生成检查；`Rvalue::BinaryUnchecked` → `nsw`/`nuw`；**溢出 = UB** | 无失败块 | lowering | `lower.rs:1807,3202-3224`；`overflow_checks_follow_opt_level_and_can_be_overridden` |
| `-a`（一元负） | **无检查**（D70 只覆盖二元 `+ - *`） | 无 | — | ⚠️ §8 P0-3 / 11 章 C-11-1 |
| 浮点四则 | **无检查**（IEEE：`x/0.0` = inf/NaN，不是失败） | 无 | lowering | `AGENTS.md` L2.5 条目 |
| `f as iN`（浮点→整数） | **永远** | `Eq(x,x)`（非 NaN）→ `Ge(x,lo)` → `Lt(x,hi)` 三次 `branch_on` | lowering | `check_float_to_int`（`lower.rs:3119+`） |
| 数组下标 | **默认检查**：常量下标 check 期报 `E-INDEX-OOB`；非常量下标插 `index < len` → trap（P0-14 已修） | `Lt(index, len)` → `branch_on` | lowering | `check_array_bounds`（`lower.rs:2588-2593,3060-3093`）；`constant_index_out_of_bounds_is_rejected`、`runtime_index_out_of_bounds_panics` |
| 解引用裸指针 | 无（UB 只在 `unsafe` 契约内；安全 `&T ± int`/返回引用已由 `E-REF-ARITH`/`E-BORROW-ESCAPE` 拒绝，第 133 轮 GAP-01 关闭） | 无 | — | 11 章 §5 |

**D70 开关语义（MUST）**：`--overflow-checks=off` 是**显式 C-like 构建逃逸**，同时关闭整数 `+ - *` 溢出检查与移位范围检查（`main.rs:696` 注释、`lower.rs:3227`/`3423`）；除零、`MIN÷-1`、`f as iN`、数组越界检查不受影响。默认 `overflow_checks = true`（`main.rs:1004`），**不跟随 `-O`**。`unchecked { }` 与 `--overflow-checks=off` 不是一回事：前者让 LLVM 假设不溢出（溢出=UB），后者是显式回绕（有定义）。

### 4.3 陷阱块与"检查即控制流"的形状（可照抄的模板）

源码：

```man
fn div(a: i64, b: i64) i64 {
    return a / b
}
```

`--emit-mir` 的**逐块骨架**（块号/临时编号由 `new_live_temp` 的调用顺序决定，标 `…` 处是省略的语句）：

```text
fn div(_0: i64, _1: i64) -> i64 {
    let _2: i64;      // 专用返回槽（永不 StorageDead）
    let _3: i64;      // 零常量
    let _4: bool;     // b != 0
    let _5: i64;      // -1
    let _6: i64;      // MIN
    let _7: bool;     // b == -1
    let _8: bool;     // a == MIN
    let _9: bool;     // both
    let _10: bool;    // !both
    let _11: i64;     // 商

    bb0: {
        storage_live(_0)
        storage_live(_1)
        storage_live(_2)
        storage_live(_3)
        _3 = const 0i64
        storage_live(_4)
        _4 = ne(copy _1, copy _3) -> bool
        switch copy _4 { 1 -> bb2, otherwise -> bb1 }
    }

    bb1: {
        panic()  // 调用 #[panic_handler]
        unreachable
    }

    bb2: {
        storage_live(_5)
        _5 = const 18446744073709551615i64     // -1 的补码
        storage_live(_6)
        _6 = const 9223372036854775808i64      // i64::MIN
        storage_live(_7)
        _7 = eq(copy _1, copy _5) -> bool
        storage_live(_8)
        _8 = eq(copy _0, copy _6) -> bool
        storage_live(_9)
        _9 = bitand(copy _7, copy _8) -> bool
        storage_live(_10)
        _10 = not(copy _9) -> bool
        switch copy _10 { 1 -> bb3, otherwise -> bb1 }
    }

    bb3: {
        storage_live(_11)
        _11 = div(copy _0, copy _1) -> i64
        _2 = _11
        goto bb4
    }

    bb4: {
        storage_dead(_3)
        …                                     // 依次 _4 … _11
        return copy _2
    }
}
```

**契约**：① 检查出现在 `switch`；② 失败块以 `panic()` + `unreachable` 收尾；③ 陷阱块全函数**只有一个**（这里是 `bb1`，两条检查都跳它）；④ `return` 在**新开的** exit 块里，`StorageDead` 全在它前面。
测试 `mir_shows_the_division_check` 按 ①②③ 断言（`crates/lanc/tests/checks.rs`）；④ 由 `storage_dead_is_emitted_before_return` 在 `crates/l-mir/tests/lower.rs` 钉住。

**MUST**：`switch` 的 `targets` 用 `(1, 成功块)` 表示"条件成立"，`otherwise` 是失败块——这是 `branch_on` 的固定约定（`lower.rs:266-275`）。codegen 对 `bool` + 单臂 `0 -> X` 的形状有专门优化（§4.2.2），**降级必须保持这个形状**，否则会退化成 `zext + switch i8` 并挡住后续优化（`emit.rs:1250-1275` 记录了两条基准的实测损失）。

### 4.4 文本格式（`--emit-mir`）文法与稳定性契约

**EBNF**（按 `print.rs` 的实际输出反向写成；终端符号就是产物里的字面文本）：

```ebnf
program      = { fn } ;
fn           = "fn " name "(" [ param { ", " param } ] ") -> " ty " {" newline
               { local_decl newline } [ newline ]
               { block newline } "}" newline ;
param        = "_" index ": " ty ;
local_decl   = "    let _" index ": " ty ";" [ "  // mut" ] ;
block        = "    bb" index ": {" newline
               { stmt newline } term newline
               "    }" [ newline ] ;
stmt         = assign | storage | asm_stmt | panic ;
assign       = place " = " rvalue ;
storage      = "storage_live(_" index ")" | "storage_dead(_" index ")" ;
asm_stmt     = "asm!(\"" template "\", [" [ operand { ", " operand } ] "]"
               ", outs [" [ place { ", " place } ] "])" ;
panic        = "panic()  // 调用 #[panic_handler]" ;
place        = "_" index { projection } ;
projection   = "." field | "[_" index " x " stride "]" | ".*" ;
operand      = "copy " place | "move " place | const ;
const        = "const " value ty | "const " ( "true" | "false" ) | "const '" ch "'" | "const ()" ;
rvalue       = place                                  (* Use *)
             | const
             | binop "(" operand ", " operand ") -> " ty
             | unop "(" operand ") -> " ty
             | "cast(" operand " as " ty ") -> " ty     (* as 后是目标，-> 后是源 *)
             | "&" name                                 (* GlobalAddr *)
             | "ptr_offset(" ( "+" | "-" ) ")"          (* ⚠️ 不打 base/index *)
             | "[_; " count "]"
             | "aggregate " ty " { " [ operand { ", " operand } ] " }"
             | "ref " [ "mut " ] place
             | "overflow_flag(" operand " " op " " operand ")"
             | "call " callee "(" [ operand { ", " operand } ] ") -> " ty
             | "asm!(\"" template "\", " n " args)"
             | "tag(" place ")"
             | "payload(" place ", v" n ", f" n ") +" offset " -> " ty ;
binop        = "add" | "sub" | "mul" | "div" | "rem" | "bitand" | "bitor" | "bitxor"
             | "shl" | "shr" | "eq" | "ne" | "lt" | "le" | "gt" | "ge"
             | "checked_add" | "checked_sub" | "checked_mul"
             | "wrapping_add" | "wrapping_sub" | "wrapping_mul" ;
unop         = "not" | "neg" ;
term         = "goto bb" index
             | "switch " operand " { " [ value " -> bb" index { ", " } ] ", otherwise -> bb" index " }"
             | "return" [ " " operand ]
             | "unreachable" ;
```

**稳定性契约**（测试直接依赖，改格式 = 改测试 = 需要评审）：

| 契约 | 具体文本 | 依赖它的测试 |
|---|---|---|
| 函数头 | `fn <name>(_0: T, _1: T) -> R {` | `prints_a_simple_function`、`straight_line_function` |
| 局部声明 | `    let _2: i64;`（`mut` 时追加 `  // mut`） | `let_becomes_a_local_and_an_assign` |
| 块头 | `    bb0: {` | `every_block_has_a_terminator`、`every_function_has_exactly_one_block_terminated_by_return` |
| 二元 | `_2 = add(copy _0, copy _1) -> i64` | `prints_a_simple_function` |
| 存储 | `storage_live(_1)` / `storage_dead(_1)` | `storage_dead_is_emitted_before_return`、`parameters_are_not_released` |
| `switch` | `switch copy _0 { 0 -> bb1, 1 -> bb2, otherwise -> bb3 }` | `switch_int_renders_targets` |
| 陷阱 | `panic()  // 调用 #[panic_handler]` | 人读；`checks.rs` 只按 `panic` 子串断言 |
| 字段 | `_0.b`（**不带 offset**） | `field_read_shows_offset_in_place`、`struct_field_offset_is_visible_in_place` |
| 解引用 | `.*` | `deref_shows_as_projection` |
| 转换 | `cast(copy _0 as u8) -> i64`（`->` 后是**源**类型） | `cast_keeps_source_type` |
| 调用 | `call fn#0()`（`FnId` 打印成 `fn#N`） | `call_to_another_function` |
| 聚合 | `aggregate Point { ... }` | `struct_construction_becomes_aggregate` |
| tag | `tag(_0)` | `match_lowers_to_tag_switch` |

**已知打印缺陷**（不阻塞，但影响可读性；改它会动测试，故记 OQ-09-2）：

| 缺陷 | 现象 | 位置 |
|---|---|---|
| `PtrOffset` 丢操作数 | 只打 `ptr_offset(+)`，看不到 `base`/`index` | `print.rs:198-200` |
| `GlobalAddr` 打 `&name` | 与 `Ref`（`ref mut _0`）风格不一致 | `print.rs:197` |
| `Repeat` 丢初值 | 只打 `[_; 4]` | `print.rs:201` |
| `Cast` 的 `->` 是**源**类型 | `cast(copy _0 as u8) -> i64` 读起来像"结果是 i64" | `print.rs:191-196` |
| `OverflowFlag` 用 `{:?}` | 打 `Mul` 而不是 `mul` | `print.rs:215-220` |
| `Asm` 不打 options/输出 | 看不出 `pure`/`nomem` | `print.rs:234-239` |
| `SwitchInt` 分隔符脆弱 | `{ 0 -> bb1, 1 -> bb2, otherwise -> bb3 }` | `print.rs:111-126` |

### 4.5 HIR → MIR 降级模式表

> 左列是 HIR 节点（`l-hir` 的 `HirStmt`/`HirExprKind`），右列是 MIR 形状。**所有"临时"都是新 `Local` + `StorageLive`**（`new_live_temp`，`lower.rs:309-313`）。

#### 4.5.1 函数与局部

| HIR | MIR 形状 | 笔记 |
|---|---|---|
| 函数参数 `f(a: i64)` | `locals[0..n]` + 入口块 `StorageLive`；`params` 记录下标 | 参数**永不** `StorageDead`（`lower.rs:227-239`，测试 `parameters_are_not_released`） |
| 非 `()`/`!` 返回类型 | 专用返回槽 `_ret`（`new_local(f.ret, "_ret")`）+ 入口 `StorageLive`，**永不 Dead** | `lower.rs:344-350`；`returns_void` 判 `Unit`/`Never`（`289-291`） |
| `let x: T = e` | 新 `Local{ty:T}` + `StorageLive` + `Assign(x, lower_expr(e))` | `lower.rs:427-454`；`lower_expr` 返 `None` = **报错** `E-UNSUPPORTED`（不静默留空） |
| `let mut x` | `Local{mutable:true}` | 可变性在 check 期已判，MIR 只留标记 |
| `x = e` | `Assign(try_place(x), lower_expr(e))` | 目标**必须**是真 place；否则 `E-NOT-A-PLACE`（`lower.rs:456-475`） |
| `e;`（语句） | `lower_tail_or_stmt(e)`：asm → `Statement::Asm`；否则 `lower_operand` 落临时 | 「`lower_expr` 只算不发」，所以必须落临时，否则整段消失（`lower.rs:477-481`） |
| `unsafe { ... }` | **内联展开**（不生成块） | 只影响检查阶段（`lower.rs:505-513`） |
| `return e` | 写返回值槽 → `Goto(新 exit 块)` → 配平 Dead → `Return(Some(Copy(ret_slot)))` | `lower.rs:483-503`、`emit_return`（`209-224`） |

#### 4.5.2 表达式

| HIR 表达式 | MIR 形状 | 笔记 |
|---|---|---|
| 整数字面量 | `Const(Int{value,ty})`；作为操作数时**直接当常量**，不物化 | `lower_operand` 快路径（`1525-1546`）：省掉一次 store/load，是 L7 的性能修复 |
| 浮点字面量 | `Const(Float{value,ty})` | `ty` 由后缀/上下文定 |
| `bool` / `char` | `Const(Bool/Char)` | |
| 局部变量 `x` | `Use(Place::local(_n))` | |
| `a + b`（整数） | `Binary{Add, …, ty}`；**溢出检查开启时**外包 `lower_checked_arith`（D70：默认所有 `-O` 级别开启；`--overflow-checks=off` 才回绕；`unchecked{}` 发 `BinaryUnchecked` = `nsw/nuw`） | `lower.rs:1801-1812` |
| `p + n`（`*mut T`/`&T`） | `PtrOffset{base,index,elem,negate}` | 靠 `lhs` 的类型判定（`lower.rs:750-770`）；嵌套写法从**操作数**取类型，不看 `lhs.ty` |
| `a / b`、`a % b` | 先插检查块，再 `Binary{Div/Rem}` | §4.2.8 |
| `a << b` | 先插范围检查，再 `Binary{Shl}` | 同上 |
| `-x` | `Unary{Neg}` | 无检查（§8 P0-3） |
| `!b` | `Unary{Not}` | |
| `&x` / `&mut x` | `Ref{place, mutable, ty}` | 借用登记在 10 章 |
| `*p` | `Use(place + Deref{ty})` | `*expr` 是 place，**不要求** `expr` 本身是 place（`lower.rs:1678-1704`，踩过 P0） |
| `x as T` | `Cast{operand, ty:T, from}`；浮点→整数时先插检查 | `from = inner.ty.or(operand_ty)`（`lower.rs:869-887`） |
| `Point(1,2)` | `Aggregate{ty:Point, fields}` | `HirCallee::Struct` |
| `E::B(3)` | `Aggregate{ty:E, fields:[Const(tag=1,u32), 3]}` | **field 0 = tag**（`lower.rs:916-930`） |
| `E::A`（单元变体） | `Aggregate{ty:E, fields:[Const(tag)]}` | `lower.rs:964-971` |
| `[1,2,3]` | `Aggregate{ty:[i32;3], fields}` | `lower.rs:1015-1024` |
| `[0; 4]` | `Repeat{value,count,ty}` | 非常量初值报 `E-UNSUPPORTED` |
| `a[i]`（读） | `Use(place + Index{elem,stride,index})` | 下标必须落成一个局部 |
| `m.f`（读） | `Use(place + Field{name,ty,offset})` | offset 来自 `field_by_name` |
| `match e { ... }` | 见 4.5.3 | |
| `static` 名 | `GlobalAddr{name}` | 索引 → `hir.statics` 同序（`lower.rs:977-982`） |
| `asm!` 值位置 | `Rvalue::Asm`（`outputs` 被丢弃 ⚠️） | `lower.rs:1026-1052` |
| `"str"` / `Format` | **报错**：`E-UNSUPPORTED`（str 无布局）/ `E-FORMAT-MISUSE` | `lower.rs:711-726`、`1629-1644` |
| `f(a,b)` | `Call{Callee::Fn, args, ret}` | 实参降级失败时塞 `Const(Unit)` 占位（`lower.rs:890-896`）⚠️ 会掩盖错误（P1-4） |
| `lib::f(x)` | `Call{Callee::Lib{lib,name}}` | |

#### 4.5.3 控制流

| HIR | MIR 形状（块序即 `new_block()` 顺序） | 笔记 |
|---|---|---|
| `if c { A } else { B }` | `then`/`else`/`join` 三块；`SwitchInt(c, [(0,else)], otherwise:then)`；两支都 `Goto(join)`；无 else 时 else 块直接 `Goto(join)` | `lower.rs:554-591`；条件降级失败时退化成 `Goto(then)` ⚠️（`566`） |
| `while c { B }` | `head`/`body`/`end`；入口 `Goto(head)`；`head` 算条件 + `SwitchInt(c, [(0,end)], otherwise:body)`；`body` 尾 `Goto(head)`；循环栈压 `(head,end)` | `lower.rs:641-678`；**体尾表达式必须 `lower_tail_or_stmt`**（否则 `uart_putc` 整条消失，P0） |
| `loop { B }` | `head`/`end`；入口 `Goto(head)`；`head` 直接是体；尾 `Goto(head)` | `lower.rs:680-701` |
| `break` | `Goto(loops.last().1)`，并**终结当前块** | `lower.rs:525-535` |
| `continue` | `Goto(loops.last().0)` | `lower.rs:537-547` |
| `match e { V => a, _ => b }` | 读 tag 到临时 → `SwitchInt(tag, [(variant_idx, arm_block)]…, otherwise: wildcard_block)`；每个 arm 体写 `result_local` 后 `Goto(join)`；无 `_` 时 wildcard 块是 `Unreachable` | `lower.rs:1078-1201`；**join 最后分配**是 P0-24 前线性扫描验证器时代的顺序约定（现已非必需，但仍保留） |
| `match` 绑定 `E::B(x)` | 每个绑定一个新 `Local` + `StorageLive` + `EnumPayload{offset}` 赋值 | `lower.rs:1148-1176`；offset 问 `enum_payload_field_offset` |
| 块尾表达式 | 求值到临时 → 写返回槽 → `emit_return` | `lower.rs:397-423`；块尾是 **无输出 asm** 时特判成语句（`356-395`，否则给 `#[naked]` 凭空加 alloca） |

#### 4.5.4 收尾

| 步骤 | 代码 | 说明 |
|---|---|---|
| 填陷阱块 | `finish()` 给 `trap` 块补 `Panic` + `Unreachable` | `lower.rs:1727-1732` |
| 补未终结块 | 全部 `term = None` 的块 → `Unreachable` | `lower.rs:1734-1739`；真正的死代码由验证器/DCE 发现 |
| 空函数 | `blocks.is_empty()` → 返回 `None` → `E-UNSUPPORTED`「无法降级」 | `lower.rs:1750-1752`、`49-56` |
| 全局 | `Zero` / `Int` / `Bool` 三种初始化器；`[0; N]` → `Zero`；其他报 `E-UNSUPPORTED` | `lower.rs:60-94` |

### 4.6 与源码不一致的"设计文档残留"（清理清单）

| 残留 | 出处 | 现状 |
|---|---|---|
| `Statement::Assert` / `Nop` | `docs/l2/mir-design.md` §4 | 已删（有意）/ 未实现 |
| `Terminator::CallThen` | 同上 | 未实现 |
| `Statement::Drop` | 原文档 §4.2「显式 Drop」 | **已实现**（GL-04a：`mir.rs:634-641`、`E-MIR-DROP`）；Drop trait/pattern binding/泛型 move 未做（GAP-06） |
| `Place` 带 align/volatile | 原文档 §4.1 | 未实现 |
| `Rvalue::Binary` 不带 `ty` | `mir-design.md` §3 | **仓库已带 `ty`**（更正确） |
| `Cast` 不带 `from` | 同上 | **仓库已带 `from`** |
| 「检查由 codegen 按 profile 决定」 | `mir-design.md` §5.5 | 仓库在 lowering 决定（C-3） |

---

## 5. 语义细则与边界

### 5.1 每个 MIR 构造的三分类判定（汇总）

| 构造 | 出错时 | 类别 | 检查点 |
|---|---|---|---|
| `Assign` 两边类型不等 | 编译期 `E-MIR-MISMATCH` | **报错** | 验证器 4 |
| `Use` 一个未 `StorageLive` 的局部 | 编译期 `E-MIR-NOT-LIVE` | **报错** | 验证器 5（+ `Return` 操作数） |
| 跳转到悬空块 / 空函数 | 编译期 `E-MIR-BLOCK` | **报错** | 验证器 6, 9 |
| `switch` 判别式不是整数 | 编译期 `E-MIR-SWITCH-NOT-INT` | **报错** | 验证器 7 |
| `switch` 同值重复 | 编译期 `E-MIR-DUP-TARGET` | **报错** | 验证器 8 |
| 重复 `StorageLive` / 未 Live 就 Dead | 编译期 `E-MIR-DOUBLE-LIVE` / `E-MIR-DEAD-NOT-LIVE` | **报错** | 验证器 10, 11 |
| 整数除零、`MIN/-1`、移位越界 | 运行期 `panic`（陷阱块） | **有定义**（B） | 降级期插检查（§4.2.8） |
| 整数加/减/乘溢出（**所有优化级别，D70**） | 运行期 `panic` | **有定义**（B） | 降级期插检查（`overflow_checks` 默认开） |
| 同上 + `--overflow-checks=off`（显式 C-like 构建） | 回绕（模运算） | **有定义**（仅显式逃逸；默认语义是 panic） | 降级期不生成检查 |
| 同上 + `unchecked { }` | 溢出 = **UB**（`nsw`/`nuw`，假设不溢出） | **UB**（用户显式性能承诺） | 降级期发 `BinaryUnchecked` |
| `-MIN` | **静默回绕**（所有优化级别） | ⚠️ **规范缺口**（§8 P0-3；D70 未覆盖一元 `-`，见 11 章 C-11-1） | 无 |
| `f as iN` 的 NaN/越界 | 运行期 `panic` | **有定义**（B） | `check_float_to_int` |
| `x / 0.0`（浮点） | `inf`/`NaN`（IEEE） | **有定义**（不 panic） | 不检查 |
| 数组下标越界 | 常量越界 = 编译期 `E-INDEX-OOB`；运行期越界 = `panic` | **报错 / 有定义**（B；P0-14 已修） | check 期 + 降级期 `check_array_bounds`（§4.2.8） |
| 裸指针解引用悬垂 | UB | **UB**（仅 `unsafe` 契约） | 不检查（11 章） |
| 安全代码里的 `&T` 算术越界读 / 返回悬垂引用 | **已关闭（第 133 轮 GAP-01）**：`E-REF-ARITH`/`E-BORROW-ESCAPE` 编译期拒绝 | 已修 | 回归负例见 22 章 §5 |
| 未知属性/未知 asm option | 编译期报错 | **报错** | parser/resolve |
| `inout(...)`/`lateout(...)` 操作数 | **被静默丢弃** | ⚠️ **P0 候选**（§8 P0-5） | 无 |
| `[v; N]` 且 `v != 0` 且 `N > 1024` | codegen `panic!`（编译器自己崩） | ⚠️ **P0**（违反硬规则 2） | `emit.rs:758-760` |

### 5.2 Place 与投影的语义

1. **`Place` 是"地址 + 类型"**，不是值。读一个 place = `load`；写 = `store`；取地址 = 直接用地址。
2. **投影的顺序就是求值顺序**：`s.a.b[i]` → `Field(a) → Field(b) → Index(i)`；codegen 逐层做字节 GEP（`emit.rs:348-399`）。
3. **`Index` 的下标是局部**：`a[i]` 里 `i` 是 `LocalId`。这意味着 `a[i+1]` 必须先算 `i+1` 到临时——**这是形状，不是限制**（原文档 §4.2 明确说"不能靠先落临时变量的写法当语言限制"）。
4. **`Deref` 之后还能继续投影**：`(*p).x`、`(*p)[i]` 都合法，投影链 `Deref → Field/Index`。
5. **`*expr` 是 place，即使 `expr` 不是 place**：`*((p as usize) as *mut T) = v` 必须可写。实现方式：`inner` 不是 place 就先算成临时指针，再用 `Deref`（`lower.rs:1678-1704`）。
   - 反例（真实 P0，L5b-3）：曾经要求 `inner` 也是 place，于是上面那行掉进 `lower_place` 的兜底"算进临时变量"，**写入静默丢失**。
   - 防护：`try_place` 必须覆盖 `Unary{Deref}`；`HirStmt::Assign` 的目标**禁止**走 `lower_place`（会兜底成临时），必须走 `try_place` 否则报 `E-NOT-A-PLACE`（`lower.rs:456-467`）。回归测试：`write_through_a_deref_of_a_cast_is_a_real_store`、`write_through_a_cast_place_roundtrips_at_runtime`、`pointer_write_emits_a_store`。
6. **可变性不在 MIR 强制**：`Local.mutable` 只是记录，`E-ASSIGN-IMMUTABLE` 在 check 期报；MIR 允许写任意 place（借用检查在 10 章另外管冲突）。

### 5.3 `StorageLive` / `StorageDead` 语义

**定义**：`StorageLive(x)` 标记 `x` 的存储期开始，`StorageDead(x)` 标记结束。它们是**词法作用域**的表达（M-5），不是 liveness 分析的产物。

| 位置 | 谁发 | 规则 |
|---|---|---|
| 参数 | 入口块 | 每个参数一条 `StorageLive`；**永不 `StorageDead`**（由调用者管） |
| 返回槽 | 入口块 | 一条 `StorageLive`；**永不 `StorageDead`**（`release_all_locals` 显式跳过，`lower.rs:228-233`） |
| `let` 绑定 | 声明处 | `StorageLive` 紧跟声明 |
| 临时变量 | 创建处 | `new_live_temp` = 建局部 + 立刻 `StorageLive` |
| 作用域结束 | 返回前（本实现） | **所有**活着的非参数、非返回槽局部按**下标顺序** `StorageDead`（`lower.rs:227-239`） |
| 块中途离开（`break`/`return`） | **不发** | v1 没有 per-scope 精确 Dead；只在函数出口统一配平 |

**"专用返回槽"规则**（`lower.rs:121-124`、`344-350`）：

```text
为什么需要：
  return x  →  先释放所有局部（含 x）  →  Return(x)   ← 违反"用之前必须 live"
解法：
  返回值先写进 _ret（入口 Live、永不 Dead）→ 释放其它局部 → Return(Copy(_ret))
```

**为什么仍在"新开的 exit 块"里发 `StorageDead`**（`lower.rs:209-224`）：这是 P0-24 之前"验证器按块序线性扫描"时代的遗留技巧。改成 CFG must-live 数据流后它已**不是正确性必需**（放在 join 块里也不会再假报），但当前 `lower.rs` 仍保留；"释放位置逐词法作用域"（OQ-09-6）与简化一起做。

```text
emit_return(value):
    exit = new_block()          // 编号必然最大
    terminate(Goto(exit))
    switch_to(exit)
    release_all_locals()
    terminate(Return(value))
```

**目标形态**：`StorageDead` 放在**词法作用域**对应的块里；验证器已用 CFG 数据流（§6.2，P0-24 已落地），因此 `emit_return` 的"新开块"技巧可以简化，但当前实现尚未删（见 OQ-09-6）。

**配对规则（MIR 契约）**：

| 规则 | 检查 | 诊断 |
|---|---|---|
| 同一局部不能连续 Live 两次 | 验证器 10（**只在同一块内判**；循环第二轮 / 跨块重复 Live 不报 = 已知限制，见 §5.6） | `E-MIR-DOUBLE-LIVE` |
| 不能未 Live 就 Dead | 验证器 11 | `E-MIR-DEAD-NOT-LIVE` |
| 读了未 Live 的局部 | 验证器 5 | `E-MIR-NOT-LIVE` |
| 写未 Live 的局部 | **不查**（v1 允许"先写后 Live"的怪形状）⚠️ | — |
| Live/Dead 必须**成对**出现 | ⚠️ 不查（函数末尾的 Dead 省略也算合法） | — |
| 参数不得 Dead | ⚠️ 不查（`lower.rs` 不发，但验证器不禁止） | — |

**reachable 检查**：`StorageLive/Dead` 在**不可达块**里也参与形状检查；`liveness` 对不可达块用全局并集打底（`verify.rs:309-345`），验证器**不**做可达性过滤。这意味着：不可达块里的"未 Live 先读"仍可能在 DCE 之前被报错——这是**保守**（宁可多报），但和"验证器只管形状"的定位一致。

### 5.4 `Drop` 与作用域（现状：GL-04a 部分落地；整体见 GAP-06）

| 项 | 现状（2026-12-14） | 目标 |
|---|---|---|
| `Statement::Drop` | ✅ **已落地**（`mir.rs:634-641`）：codegen drop glue（`String`→`free`、`Vec` 逐元素、聚合逆声明序）；隐式 Drop 覆盖函数返回前 + `unsafe`/`unchecked`/`if`/循环体词法块 + `match` arm 临时值（逆序） | Drop trait、pattern binding、泛型 move（GAP-06） |
| `Drop` 的配对规则 | ✅ `E-MIR-DROP`（`verify.rs:149-188`）：目标必须 `needs_drop`，基址/下标局部 Drop 前必须 live | "`Drop` 在 `StorageDead` 之前、同一 block 或支配块内"的顺序由降级器保证，验证器暂不单独检查 |
| `panic = abort` 不保证 Drop | ⬜ 尚无 panic 策略参数；`#[panic_handler]` 也不要求发散（见 11 章 §3.5.1） | 文档写明（11 章 §3.5.4）；abort 路径不生成 unwind 清理 |
| `Drop` 与 DCE | ✅ DCE **不删** `Drop`（`dce.rs:153,660-662`）；`#[no_alloc]` 里堆类型 Drop 视为 alloc 效果 | — |

**MUST**：在 Drop **完全**落地（Drop trait / 泛型 move / `panic=abort` 规则）之前，**任何**"用户自定义析构会跑"的假设都不得写进优化或借用检查；当前只有编译器内建的 drop glue 是可依赖的。

**D68（GL-04a；已落地，1.0）`drop(v)`**：形态是内建函数，**不是关键字**；语义是移动 + 跑析构 + drop 后变量不可用；有借用时拒绝、`Copy` 标量拒绝；只对拥有堆/资源的值有实际释放。**已落地**：`drop(v)` + `E-DROP-*` + `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` + 函数返回 / 词法块 / `match` arm 临时值隐式 Drop（`String`/`Vec`）。**未落地**：Drop trait、pattern binding、泛型 move、`panic=abort`（GAP-06）。另有作用域、`clear`、`shrink_to_fit`、`Option::take`、`unsafe free` 可用。

**D68 编译器强制规则（部分可执行；整体见 GAP-06）：**

| 编号 | 规则 | 诊断/落点 |
|---|---|---|
| **D68-R1** | `drop(v)` 只接受**拥有所有权的值**；`&T`/`&mut T` 拒绝 | `E-DROP-REF`；类型检查 |
| **D68-R2** | drop 后变量进入 moved/uninitialized；再使用报错 | `E-USE-AFTER-MOVE`；move/借用检查 |
| **D68-R3** | 仍有 `&T`/`&mut T`/切片等安全借用时，禁止 drop | `E-BORROW-*`；借用检查 |
| **D68-R4** | `Copy` 标量拒绝（不提供 no-op 的假释放） | `E-DROP-COPY`；类型检查 |
| **D68-R5** | `Cap<T>`/`Mmio<T>` 等能力/设备资源不能当普通堆对象 drop | `E-DROP-CAP`；类型/域检查 |
| **D68-R6** | 重复 drop、未初始化、部分移动后整体 drop 全部报错 | `E-MOVE-*`/`E-USE-AFTER-MOVE`；move 检查；新批 R4 起引用/解引用后移出 owned = `E-MOVE-OUT-OF-REF` |
| **D68-R7** | 析构顺序：字段逆声明序 → 局部变量逆初始化序；`Drop` 在 `StorageDead` 之前；DCE 不删 `Drop` | MIR 验证器/§5.4、§5.7 |
| **D68-R8** | `Drop` 是特殊 trait：`fn drop(&mut self)`；`Drop` 类型不能 `Copy`；不做 `dyn Drop`；不能直接调 `Drop::drop`，只能经 `drop`/作用域 | 类型/对象安全规则 |
| **D68-R9** | `#[no_alloc]` 把 drop glue 当效果：会分配的自定义 `Drop` 不得用于 `no_alloc`；标准 `Vec`/`String` 的“只释放不分配”析构除外 | 调用图/审计；`E-NO-ALLOC` |
| **D68-R10** | `panic = abort` 不保证 Drop；abort 路径不生成 unwind 清理；文档必须写明 | 11/13 章；MIR/codegen |

**非规范（用户指南，不写进编译器）**：`drop` 只用于大对象/峰值内存；热路径优先复用/`clear`/arena；drop 不保证内存立刻还给 OS；自定义 `Drop` 应短、不 panic、不做重活。这些放用户手册/示例/lint，不做硬错误。

> 上述 R1–R10 是 **D68 完整语义契约**；GL-04a 已覆盖 R1（`E-DROP-REF`）、R2（`E-USE-AFTER-MOVE`）、R4（`E-DROP-COPY`）、R5（`E-DROP-CAP`）、R7（`Statement::Drop` + DCE 不删）的可执行子集；R3（借用拒绝）、R6（未初始化/部分移动）、R8（Drop trait）、R9（`E-NO-ALLOC` 码**不存在**，`#[no_alloc]` 违规走 `E-UNSUPPORTED`）、R10（`panic=abort`）**尚不可执行**。**部分可执行、整体 GAP-06**。

### 5.5 各指令的边界细节（易错点）

| # | 规则 | 为什么 | 证据/测试 |
|---|---|---|---|
| B-1 | `Aggregate` 的**枚举约定：field 0 是 tag**（u32 常量），其后才是 payload | 让 codegen 只看字段下标就能定位 tag/payload，不用再查变体表 | `lower.rs:916-930`、`emit.rs:1109-1130`；`match_lowers_to_tag_switch` |
| B-2 | `EnumTag` 固定从**偏移 0** 读、宽 **i32** | 与 `define_enum` 的布局一致（tag 是 u32） | `mir.rs:246-249`、`emit.rs:1144-1146`、`l-types` 的 `enum_layout_is_tag_plus_largest_variant` |
| B-3 | `EnumPayload.offset` **必须**逐字段问布局层，不能都用同一个 `payload_offset` | 多字段变体（`E::B(a, b)`）的第二字段偏移不是 4 | `lower.rs:1159-1163`、`emit.rs:1126-1128` |
| B-4 | 聚合赋值**整体 load/store**，不用 `llvm.memcpy` | freestanding 下 `memcpy` 是未定义符号 | `emit.rs:662-693` |
| B-5 | `Repeat` 与 `Aggregate` **同一条搬运路径** | 漏掉 `Repeat` 会掉进 `store ptr` 兜底，把指针写进数组槽（真实 P0，2026-12-11 修） | `emit.rs:664-681`；`repeat_array_literal_is_copied_not_pointer_stored`（AGENTS 记录）、`zero_repeat_uses_zeroinitializer_not_n_allocas`、`repeat_array_is_indexable_at_runtime` |
| B-6 | `Repeat` 非零初值 `count > 1024` → 编译器 `panic!` | 不该发生（语言层没有这个限制），但**编译器崩**违反硬规则 2 | `emit.rs:758-760` → 应改成 `E-UNSUPPORTED`（§8 P1-6） |
| B-7 | 无输出的 `asm!` 是**语句**，不是右值 | 当右值会把 `out(...)` 输出静默丢掉（L5c 进 ring3 时的 P0） | `lower_tail_or_stmt` / `lower_asm_stmt`（`lower.rs:593-639`）、`lower_body` 的块尾特判（`356-395`）；`asm_with_output_in_a_block_tail_keeps_its_output_operand` |
| B-8 | 值位置的 `asm!` 丢 `outputs`（`outputs: Vec::new()`） | 因为 check 把 `asm!` 的类型定为 `()`，所以它只能出现在 Unit 赋值里，而那条路径 codegen 会改走 `Statement::Asm`（保留 outputs） | `lower.rs:1046-1051`、`check.rs:790-812`、`emit.rs:607-631` ⚠️ 依赖"asm 类型恒为 ()"这个不变量，脆弱 |
| B-9 | `Move` 与 `Copy` 在 codegen 里**完全一样**（都是 `load`） | move 语义由借用/move 检查层强制（`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`，`crates/l-borrow/src/move_check.rs`），MIR 里 `Operand::Move` **仍无生产者**（降级器只用 `Copy`） | `emit.rs:1185-1195`；§8 P1-1 |
| B-10 | `switch` 的判别式**允许 `bool`** | `bool` 在 IR 里是 i8，可直接当判别式；且 codegen 有 `br i1` 专门优化 | `verify.rs:152-163`、`emit.rs:1257-1276` |
| B-11 | `GlobalAddr` / `EnumTag` / `PtrOffset` / `FnAddr` 的 `rvalue_ty` 返回 `None` | 它们的类型"由使用处决定"，验证器的类型一致性检查被**跳过**——这是**已知算法限制**（不是已支持）；见 §5.6 | `verify.rs:407-408,441,464`；§5.6 |
| B-12 | `Unreachable` 若真被执行是 UB | 只能放在"逻辑上不可达"处：穷尽 match 的 otherwise、trap 块、降级收尾 | §3.2-4、`lower.rs:1193-1196`、`1734-1739` |

### 5.6 MIR 验证器：逐条检查项（`crates/l-mir/src/verify.rs`）

> 原文档说"9 项检查"；当前实现是 **10 个诊断码 / 12 条规则**（第 1 轮 9 码 11 规则 + GL-04a 的 `E-MIR-DROP`）。P0-24 后活跃性是 **CFG must-live 数据流**（不是块序线性扫描），重复 Live 只在**同一块内**判定。下表"规则"列是 `verify.rs` 的注释编号。

| 规则 | 检查什么 | 算法（当前实现） | 诊断码 | 正/负例测试 |
|---|---|---|---|---|
| 1 | 每个 `Local.ty` 的 `TyId` 在类型表里 | 遍历 `locals`，`local.ty.0 >= types.len()` | `E-MIR-TYPE` | 正例 `a_well_formed_function_passes`；**负例缺** ⚠️ |
| 2 | `params` 的每个 id 是合法局部下标 | 遍历 `params` | `E-MIR-LOCAL` | **负例缺** ⚠️ |
| 3 | `Assign` 左边的 place 类型可查 | `place_ty`：`locals[local]` 沿投影替换 | `E-MIR-TYPE` | **负例缺**（只有正例覆盖） |
| 4 | `Assign` 两边类型一致 | `rvalue_ty(value) != place_ty(place)` → 报错；`rvalue_ty` 返回 `None` 时**跳过**（`GlobalAddr`/`PtrOffset`/`EnumTag`/`FnAddr` 等）——**已知算法限制**，不是"已支持" | `E-MIR-MISMATCH` | 负例 `assign_type_mismatch_is_rejected` |
| 5 | 右值/`Return` 操作数用到的局部必须 live | 从 `live_in[b]`（CFG must-live 数据流，`verify.rs:51-61,288-350`）出发做块内转移 | `E-MIR-NOT-LIVE` | 负例 `use_before_storage_live_is_rejected`、`drop_before_storage_live_is_rejected` |
| 6 | 跳转目标在范围内 | `target.0 >= blocks.len()` | `E-MIR-BLOCK` | 负例 `jump_to_missing_block_is_rejected` |
| 7 | `switch` 判别式是整数或 `bool` | 只检查 `Operand::Copy` 的 place 类型（`Constant` 判别式**不检查**） | `E-MIR-SWITCH-NOT-INT` | 负例 `switch_on_non_integer_is_rejected` |
| 8 | `switch` 的 `targets` 值不重复 | 线性 `seen.contains` | `E-MIR-DUP-TARGET` | 负例 `switch_with_duplicate_values_is_rejected` |
| 9 | 函数至少有一个块 | `blocks.is_empty()` | `E-MIR-BLOCK` | 负例 `function_with_no_blocks_is_rejected` |
| 10 | 不得重复 `StorageLive` | **只在同一块内**判重复（`block_live`）；循环回边把"已活跃"带回是正常形状，**循环第二轮 / 跨块重复 Live 不报** = **已知算法限制** | `E-MIR-DOUBLE-LIVE` | 负例 `double_live_in_one_block_is_still_rejected` |
| 11 | 不得未 Live 就 `StorageDead` | `live_in[b]` 里不为 true → 报错 | `E-MIR-DEAD-NOT-LIVE` | 负例 `storage_dead_without_any_live_is_still_rejected` |
| 12 | `Drop{place}` 的目标必须可析构且操作数 live | `place_ty` + `needs_drop`；基址/`Index` 下标局部必须 live | `E-MIR-DROP`（类型不对） / `E-MIR-NOT-LIVE` | 负例 `drop_of_copy_type_is_rejected`、`drop_before_storage_live_is_rejected`；正例 `drop_of_owned_string_is_accepted` |

**当前实现明确不检查的（都是漏洞面，按"缺检查"记 P1，不是"已支持"）**：

| 未检查 | 后果 | 目标 |
|---|---|---|
| `Return.value` 类型 vs `f.ret` | 返回错类型可由降级器 bug 溜到 codegen | 加检查（复用 `E-MIR-MISMATCH`） |
| `Call` 实参个数/类型 vs 被调签名 | 同上 | 加检查，或证明 check 期已绝对保证 |
| `Asm` 的 `outputs` 里的 place 是否合法/是否 live | 输出写到未 live 的局部不报错（`verify.rs:73` 整条跳过） | 加检查（T-9） |
| `rvalue_ty` 返回 `None` 的右值（`GlobalAddr`/`PtrOffset`/`EnumTag`/`FnAddr`…） | 类型一致性检查被跳过，降级器 bug 可溜过 | **已知算法限制**；补 `rvalue_ty` 后收紧（P1-2） |
| 重复 Live 只查**同一块内**（规则 10） | 循环第二轮 / 跨块重复 Live 不报 | **已知算法限制**（`block_live` 的刻意放宽）；改路径敏感后收紧 |
| 块 0 必须是入口 | 若降级器把入口放别处，验证器不报 | 加检查（或写进不变量 M-3） |
| `switch` 的 `otherwise` 与某个 `target` 相同 | **规范性允许**：语义是"先匹配 target，其余走 otherwise" | 保持不检查，写进规范 |

### 5.7 MIR DCE（原文档 §8.2b）

**位置**：`crates/l-mir/src/dce.rs`，入口 `l_mir::dce(&mut Mir) -> DceStats`。

**执行顺序（MUST）**：`lower → verify → borrow check → DCE → verify(再一遍) → codegen`。证据 `main.rs:706-725`：DCE 在 `l_borrow::check` **之后**、删完**再验一遍**。

> 为什么在借用检查之后：借用诊断应该针对"用户写的那份程序"，不能因为删了死代码就悄悄少报一个冲突（`main.rs:716-718` 注释）。

**保留根清单（不可删）**：

| 根 | 理由 |
|---|---|
| `Terminator::Return` 的返回值 | 可观察 |
| `SwitchInt` 的判别式 | 控制流依赖 |
| `Statement::Panic` | 失败路径 = 可观察（"程序会停"） |
| `Statement::Drop` | 析构是**副作用**（GL-04a；`dce.rs:153,660-662`） |
| `Statement::Asm`（含 `pure`/`nomem`） | 保守：不知道汇编做什么 |
| `Rvalue::Call` | 不能只看签名猜 pure |
| 经 `Deref` 的读写 | 可能是 MMIO/volatile |
| 带投影的写（`p.x = v`、`p[i] = v`） | 会碰内存 |
| `Rvalue::Ref`（取地址） | 地址可能逃逸；但"只取地址不读"算纯（`dce.rs:238`） |
| 局部本身、`StorageLive/Dead` | 重编号会牵动所有 place；alloca 交给 LLVM |

**可删清单**：

| 可删 | 条件 |
|---|---|
| 不可达块 | 从 `bb0` 按终结符走不到（`reachable_blocks`，`dce.rs:85-106`）；清空语句、终结符改 `Unreachable` |
| 死赋值 | ① 目标是**裸局部**（无投影）② 该局部**从没被读** ③ 右值是**纯计算**；迭代到不动点 |

**纯计算判定（保守，拿不准就 false）**：`Call`/`Asm` → 不纯；`Use`/`EnumTag`/`EnumPayload` → 看 place 是否含 `Deref`；`Ref`/`Const`/`GlobalAddr`/`Repeat` → 纯；`Binary`/`Unary`/`Cast`/`PtrOffset`/`Aggregate` → 递归看操作数（`dce.rs:229-261`）。

**"读"与"写"必须分开记**（`dce.rs:146-167`）：作为操作数出现 → 算读；作为赋值目标 → 裸局部**不算读**，但带投影的写要读基址；`Index` 的下标算读。

> 这条写错过一次：合用一个 `mark_place` 导致 `switch copy _10` 的 `_10 = ne(...)` 被当死代码删掉，**除零检查整段消失**（`docs/l2/mir-design.md` §7.5.2 有记录）。防护：`dce.rs` 保留两个函数 `mark_place_read` / `mark_place_write`，且 `read_locals` 跳过不可达块。

**算法（伪代码，与实现一致）**：

```text
dce(Mir) -> stats:
  for each fn:
    reachable = DFS from bb0 over terminators
    for each block not in reachable:
        block.stmts.clear(); block.terminator = Unreachable

    loop until fixed point:
        read = 所有可达块里"被读"的局部集合        // 见上表
        removed = 0
        for each block, for each stmt:
            if stmt is Assign{place: 裸局部, value: 纯} and place.local ∉ read:
                drop stmt; removed += 1
        if removed == 0: break
```

**统计**：`DceStats { removed_assigns, removed_blocks }`（`dce.rs:25-29`）；`lanc` 目前**不打印**统计（⬜ 可作为 `--stats` 的输入，OQ-09-3）。

### 5.8 降级器的反例与防护（P0 教训清单）

| # | 反例（真实踩过） | 症状 | 防护（现在怎么防） |
|---|---|---|---|
| L-1 | **块尾调用被丢**：`while c { uart_putc(b) }` 的体尾表达式没有发射 | 循环体整条消失，串口无输出 | `lower_while`/`lower_loop` 的体尾必须走 `lower_tail_or_stmt`（`lower.rs:666-671`、`691-694`）；测试 `call_in_loop_tail_is_emitted`、`call_in_loop_tail_runs_at_runtime` |
| L-2 | **`*(p+n)=v` 落临时槽**：`Assign` 目标走 `lower_place`，`*((p as usize) as *mut T)` 的 inner 不是 place → 兜底成临时 | 写入静默丢失（内存没变） | `Assign` 目标必须 `try_place`，否则 `E-NOT-A-PLACE`（`lower.rs:456-467`）；`try_place` 覆盖 `Unary{Deref}` 且 inner 可先降成临时（`1678-1704`） |
| L-3 | **`asm!` 被当右值**：块尾 `asm!("...", out(reg) p)` | `$0` 悬空、`p` 拿不到地址，到 llvm-as 才炸 | `lower_body` 块尾特判 + `lower_tail_or_stmt` + `lower_asm_stmt`（`lower.rs:356-395`、`593-639`） |
| L-4 | **`[v; N]` 只写指针**：`Repeat` 漏了整体搬运分支 | 通过引用读拿到垃圾值 | `emit.rs:664-681` 把 `Repeat` 与 `Aggregate` 同路；AGENTS 记录 P0 |
| L-5 | **`match` join 块先于 arm 块分配** | 函数末尾 `StorageDead` 排到 arm 的 `StorageLive` 前 → 假报 `E-MIR-DEAD-NOT-LIVE` | join **最后**分配（`lower.rs:1112-1115`），`emit_return` 新开 exit 块（`209-224`） |
| L-6 | **payload 偏移都用 4** | 多字段变体第二字段读错 | 逐字段 `enum_payload_field_offset`（`lower.rs:1159-1163`） |
| L-7 | **`let` 初值降级失败被静默跳过** | 未初始化局部 → 读出来是垃圾 | `lower.rs:445-452` 报 `E-UNSUPPORTED`；源码注释引用的 `I-16` 台账**不在本仓库**（⚠️ 见 §7.4） |
| L-8 | **嵌套指针算术丢类型**：`(p + i) + j` 只看 `lhs.ty` | 静默降级失败 | 先降左值再从 **Operand** 取类型（`lower.rs:743-770`） |
| L-9 | **`Cast` 的 `from` 靠注解**：asm 操作数里的子表达式没有 `ty` | `in(reg) (p as u32)` 降级失败 | `from = inner.ty.or(operand_ty)`（`lower.rs:875-876`） |
| L-10 | **字面量物化成局部** | 循环头多出 `store/load`，LLVM 代价模型把向量化宽度降一半（`call_heavy` 慢 70%） | `lower_operand` 快路径把字面量当常量（`lower.rs:1525-1546`） |
| L-11 | **位技巧的第二个操作数抄错**：`Sub` 用了 `l` 而不是 `l^r`，判定退化成 `(a^t)<0` | `-O0` 下正常减法被 panic（`5 - 6` → `BLP`，QEMU 实测；控制组 `6 - 5` → `BLT`） | **已修（P0-23，批 ①）**：`lower.rs:3268-3279` 改用 `l ^ r`；回归 `subtraction_does_not_false_positive_overflow`、`subtraction_still_detects_real_overflow`。教训保留：**位技巧类检查必须逐运算给正例** |

### 5.9 边界正例/反例（可直接当测试草稿）

| 场景 | 期望 | 现状 |
|---|---|---|
| 空函数 `fn f() {}` | 一块 + `return`（`()` 函数不给返回槽） | ✅ `every_function_has_exactly_one_block_terminated_by_return` |
| `fn f() !`（never） | 不给返回槽（`returns_void` 判 `Never`） | ✅ |
| 只有参数没有局部 | 无 `let` 行 | ✅ `parameters_are_not_released` |
| 穷尽 `match` | `otherwise` → `unreachable` 块 | ✅ `match_without_wildcard_has_unreachable` |
| `loop` 回边 | 头部自跳 | ✅ `loop_lowers_to_a_back_edge` |
| `break` | 跳出口块 | ✅ `break_jumps_out_of_the_loop` |
| 降级产物必须过验证器 | `verify` 无诊断 | ✅ `lowering_produces_verified_mir` |
| 分支一边先 `use` | 应报 `E-MIR-NOT-LIVE`（路径敏感） | 🟡 算法已改为 CFG must-live 数据流（P0-24），**缺测试**（T-1） |
| 循环回边里的 live/dead | 同上 | ⬜ |
| `match` join 处的 live/dead | 同上 | ⬜ |
| 参数在 `StorageLive` 前被读 | 应报 `E-MIR-NOT-LIVE` | ⬜（参数 Live 在入口第一句，构造不出） |

---

## 6. 实现落点

### 6.1 文件与关键类型（`crates/l-mir/`）

| 文件 | 行数 | 关键类型/函数 | 状态 |
|---|---|---|---|
| `src/mir.rs` | 334 | `Mir` `MirFn` `BasicBlock` `Local` `MirGlobal` `GlobalInit` `Place` `Projection` `Rvalue` `Operand` `ConstValue` `Callee` `AsmReg` `Statement` `Terminator` `BinOp` `UnOp` `BlockId`；`Place::last_ty` | ✅ |
| `src/lower.rs` | 1800 | `lower` / `lower_with` / `LowerResult`；`FnBuilder`（字段见下）；`lower_body` `lower_stmt` `lower_expr` `lower_match` `lower_if` `lower_while` `lower_loop` `emit_return` `release_all_locals` `trap_block` `branch_on` `new_live_temp` `check_nonzero` `check_min_div` `check_shift_range` `check_float_to_int` `lower_checked_arith` `try_place` `lower_place` `lower_operand` `asm_arg` `finish` | ✅ |
| `src/print.rs` | 325 | `print_fn` `print_program` `ty_name`；内部 `print_stmt` `print_term` `print_place` `print_operand` `print_const` `print_rvalue` `bin_name` | ✅ |
| `src/verify.rs` | 703 | `verify` `verify_fn` `verify_ok`；辅助 `liveness` `place_ty` `rvalue_ty` `used_locals` `collect_operand` `find_ty` | ✅（CFG must-live 数据流，P0-24；残留限制见 §5.6） |
| `src/dce.rs` | 262 | `dce` `dce_fn` `DceStats` `reachable_blocks` `read_locals` `mark_place_read` `mark_place_write` `mark_index_locals` `is_dead_assign` `is_pure` `operand_is_pure` `place_is_pure` | ✅ |
| `src/lib.rs` | 28 | 重导出 `dce` `lower` `lower_with` `LowerResult` `verify` `print_*` `ty_name` 与全部 MIR 类型 | ✅ |
| `tests/lower.rs` | 188 | 17 条降级测试（源码 → MIR 文本） | ✅ |
| `tests/print.rs` | 211 | 5 条格式测试（手搭 MIR） | ✅ |
| `tests/verify.rs` | — | 13 条验证器测试（含 block-order 无关性、块内重复 Live、未 Live 就 Dead、Drop 负例） | ✅ |

**`FnBuilder` 的关键字段**（`lower.rs:105-156`）——理解降级必须看这几个：

| 字段 | 作用 |
|---|---|
| `locals` / `local_map` / `params` | HIR `LocalId` → MIR `LocalId` 映射；`u32::MAX` 是 `_` 占位，不能当下标（`lower.rs:315-325`） |
| `blocks: Vec<BlockDraft>` | 构造期终结符是 `Option`，`finish()` 时补 `Unreachable` |
| `current: Option<usize>` | `None` = 当前块已终结，后续 `emit` 被忽略（`lower.rs:241-248`） |
| `loops: Vec<(BlockId, BlockId)>` | `(continue, break)` 栈 |
| `ret_slot: Option<LocalId>` | 专用返回槽 |
| `live: Vec<bool>` | 与 `StorageLive/Dead` 同步的镜像，用来配平 |
| `trap: Option<BlockId>` | 函数级陷阱块（懒建、复用） |
| `tag_ty` / `bool_ty` | 预先登记的 `TyId`（`lower_with` 里 `types.u32()`/`types.bool()`），避免"按特征找类型"（`lower.rs:28-32`） |
| `global_names` | 全局下标 → 名字 |
| `debug` | 历史开关：`LowerOptions.debug` 仍由 `-O0/-O1` 传入，但**不再决定溢出检查**；溢出/移位检查由 `overflow_checks` 决定（默认 `true`，D70，`main.rs:1004`） |

### 6.2 验证器：规范算法（CFG must-live 数据流）——P0-24 已落地

**必须**在**每个块的入口**算出"从这条路径进来时，哪些局部已经 Live 且还没 Dead"。`StorageLive/Dead` 是**状态转移**，`Use` 是**检查**。下面的 worklist 伪代码是**规范目标**；当前实现（`verify.rs:288-350`）已用 `live_in[b] = ∩ live_out[pred]` 不动点 + 不可达块全局并集打底，但**重复 Live 只查块内**、不维护跨块 `dead_set`（与伪代码不完全等价，见 §5.6）。

```text
// 状态 = (live_set, dead_set)；dead 表示"曾经 Live 过且已 Dead"（用于 use-after-dead）
// 汇合时 live 取**交集**（must-live）：只在一个分支上 Live 的局部，在 join 处视为未 Live，
// 于是"join 之后读它"会被正确报错（这正是 C-4 要的那类负例）。

verify_fn(f):
    n = f.blocks.len()
    in_states: Map<BlockId, State>
    worklist: Queue<BlockId> = [bb0]
    in_states[bb0] = (params ∪ {ret_slot}, ∅)      // 入口：参数与返回槽已 Live
    reported: Set<(BlockId, LocalId, Kind)>         // 去重

    while let Some(b) = worklist.pop():
        (live, dead) = in_states[b]
        for stmt in f.blocks[b].stmts:
            match stmt:
                StorageLive(x):
                    if x ∈ live or x ∈ dead: report(E-MIR-DOUBLE-LIVE, x)
                    live.insert(x); dead.remove(x)
                StorageDead(x):
                    if x ∉ live: report(E-MIR-DEAD-NOT-LIVE, x)
                    live.remove(x); dead.insert(x)
                Assign{place, value}:
                    check_types(place, value)                     // 规则 3/4
                    for y in reads(value):
                        if y ∉ live: report(E-MIR-NOT-LIVE, y)     // 规则 5
                Asm{args, outputs}:
                    for (_, op) in args:    if op.local ∉ live: report(E-MIR-NOT-LIVE)
                    for (_, p)  in outputs: if p.local  ∉ live: report(E-MIR-NOT-LIVE)
                Panic: {}
        match terminator:
            Return{Some(op)}: if op.local ∉ live: report(E-MIR-NOT-LIVE)
            Goto{t}:                       propagate(t, (live, dead))
            SwitchInt{targets, otherwise}: propagate each
            Return{None} / Unreachable:    {}
    // 收尾：不可达块只做**形状检查**（类型/跳转目标），**不**做 live 检查
    for b in 0..n: if b ∉ in_states: verify_shapes_only(b)

propagate(t, state):
    if t ∉ in_states: in_states[t] = state; worklist.push(t)
    else if in_states[t] != state:
        merged = (in_states[t].live ∩ state.live,
                  in_states[t].dead ∪ state.dead
                  ∪ (in_states[t].live \ state.live)      // 本路径上它已 Dead
                  ∪ (state.live \ in_states[t].live))
        if merged != in_states[t]: in_states[t] = merged; worklist.push(t)
```

**关键性质（可验收；P-1 已有测试，其余仍需补）**：

| # | 性质 | 怎么测 | 现状 |
|---|---|---|---|
| P-1 | 不依赖块编号：块顺序改变后验证结果不变 | `liveness_verdict_does_not_depend_on_block_numbering`（已落地，覆盖"换块编号结论不变"） | ✅ |
| P-2 | 分支一边 live、另一支未 live 时，在 join 之后读 → **报 `E-MIR-NOT-LIVE`** | `read_after_join_where_only_one_branch_lives_is_rejected` | ⬜ 待补 |
| P-3 | 循环回边：第二次到达头块时状态收敛（不动点） | `loop_back_edge_reaches_a_fixed_point` | ⬜ 待补 |
| P-4 | 不可达块里未 Live 就读 → **不报** live 错（形状错照报） | `unreachable_block_is_not_liveness_checked` | ⬜ 待补 |
| P-5 | 参数与返回槽从一开始就 live | `parameters_and_return_slot_are_live_at_entry` | ⬜ 待补 |
| P-6 | 改成路径敏感后，`lower.rs` 的顺序依赖可以删掉，且**所有**降级测试仍绿 | 删掉技巧后跑 `tests/lower.rs` + `tests/verify.rs` 全绿 | ⬜ 未做（技巧仍保留） |

**迁移步骤（一次一层；P0-24 已完成第 1 步，其余未完成）**：
1. ✅ 先把 `verify.rs` 改成 CFG 数据流（**不加**新检查）——P0-24 已落地，`liveness_verdict_does_not_depend_on_block_numbering` 钉住"换块编号结论不变"；
2. 🟡 再补 C-4 要求的 5 类 CFG 负例（分支/回边/unreachable/match join/参数）——目前只补了"块内重复 Live / 未 Live 就 Dead"两类；
3. ⬜ 最后删掉 `lower.rs` 的两处顺序依赖（`emit_return` 的"新开块"、`lower_match` 的"join 最后分配"），跑全量；
4. ⬜ 收紧：`Return.value` 类型、`Call` 签名、`Asm` outputs 三处补检查（§5.6 缺口表）。

### 6.3 降级器的实现要点（照这个顺序读源码）

| 步骤 | 函数 | 关键点 |
|---|---|---|
| 入口 | `lower_with` | 先 `types.u32()`/`types.bool()` 登记；逐函数建 `FnBuilder`；全局初始化器只认 `Zero/Int/Bool` |
| 建块 | `new_block` / `switch_to` / `terminate` | `terminate` 对已终结块是 **no-op**（`lower.rs:277-284`），所以"在终结后的块里发语句"会静默丢弃——`emit` 也是 no-op（`241-248`）。**这是刻意的**：`break` 之后的语句属于死代码，由验证器/DCE 处理 |
| 切块（唯一入口） | `branch_on(cond, fail)` | 新块 + `SwitchInt{[(1,next)], otherwise:fail}` |
| 失败块 | `trap_block()` | 懒建、函数级复用 |
| 返回 | `emit_return` | 新 exit 块 + 配平 Dead + `Return` |
| 表达式 | `lower_expr` 返 `Option<Rvalue>` | **只算不发**；返回 `None` 表示"无法降级"，调用方必须报错，不许静默丢 |
| 值 → 操作数 | `lower_operand` | 字面量直通；place 直通 `Copy`；否则 `lower_expr` + 落临时 |
| 写目标 | `try_place` | **只认真 place**；`*expr` 特判；其余返 `None` → 调用方报 `E-NOT-A-PLACE` |
| 收尾 | `finish` | 填陷阱块、补 `Unreachable`、空函数返 `None` |

**性能注意（L7 已固化，别改回去）**：`lower_operand` 的字面量快路径（`1525-1546`）与"`bool` 条件直接进 `switch`"是两个实测有 10–70% 影响的形状（`emit.rs:1250-1276`、`lower.rs:1526-1531` 注释）。改降级形状前先看 `docs/l7/release-design.md` §2.6/§2.13d。

---

## 7. 测试与验收

### 7.1 已有测试（全部 ✅）

| 文件 | 测试 | 钉住什么 |
|---|---|---|
| `crates/l-mir/tests/lower.rs` | `straight_line_function` | 函数头/`add`/`return` |
| | `let_becomes_a_local_and_an_assign` | `let _0: i64;` + `const 7` |
| | `assignment_shows_in_mir` | 赋值可见（`const 2` 只出现一次） |
| | `struct_construction_becomes_aggregate` | `aggregate Point` |
| | `field_read_shows_offset_in_place` | `_0.b` |
| | `deref_shows_as_projection` | `.*` |
| | `cast_keeps_source_type` | `cast(copy _0 as u8)` |
| | `call_to_another_function` | `call fn#0()` |
| | `every_function_has_exactly_one_block_terminated_by_return` | 单块 + `return` |
| | `loop_lowers_to_a_back_edge` | 回边 |
| | `while_lowers_to_switch_and_branch` | `switch` + `0 ->` + `goto` |
| | `match_lowers_to_tag_switch` | `tag(_0)` + `switch` |
| | `match_without_wildcard_has_unreachable` | 穷尽 match → `unreachable` |
| | `break_jumps_out_of_the_loop` | `goto` + ≥2 块 |
| | `storage_dead_is_emitted_before_return` | `storage_live(_1)`/`storage_dead(_1)`，且 Dead 在 `return` 前 |
| | `parameters_are_not_released` | 参数不 Dead |
| | `lowering_produces_verified_mir` | 降级产物过验证器 |
| `crates/l-mir/tests/print.rs` | `prints_a_simple_function` | 格式契约（§4.4） |
| | `every_block_has_a_terminator` | M-1 |
| | `switch_int_renders_targets` | `switch ... otherwise -> bb3` |
| | `type_names_come_from_the_table` | `ty_name` 覆盖 u8/ptr/ref/array/struct/enum |
| | `struct_field_offset_is_visible_in_place` | `_0.b` |
| `crates/l-mir/tests/verify.rs` | `a_well_formed_function_passes` | 正例 |
| | `jump_to_missing_block_is_rejected` | `E-MIR-BLOCK` |
| | `switch_with_duplicate_values_is_rejected` | `E-MIR-DUP-TARGET` |
| | `switch_on_non_integer_is_rejected` | `E-MIR-SWITCH-NOT-INT` |
| | `assign_type_mismatch_is_rejected` | `E-MIR-MISMATCH` |
| | `use_before_storage_live_is_rejected` | `E-MIR-NOT-LIVE` |
| | `function_with_no_blocks_is_rejected` | `E-MIR-BLOCK` |
| | `liveness_verdict_does_not_depend_on_block_numbering` | P-1：换块编号结论不变（P0-24 回归） |
| | `double_live_in_one_block_is_still_rejected` | 规则 10：块内重复 Live |
| | `storage_dead_without_any_live_is_still_rejected` | 规则 11：未 Live 就 Dead |
| | `drop_of_copy_type_is_rejected` / `drop_before_storage_live_is_rejected` / `drop_of_owned_string_is_accepted` | 规则 12：Drop 的类型/live（GL-04a） |
| `crates/lanc/tests/checks.rs` | `mir_shows_the_division_check` | 除零检查在 MIR 里可见 |
| | `shift_range_check_appears_in_ir` | 移位检查穿到 IR |
| | `division_without_panic_handler_is_rejected` | `E-NO-PANIC-HANDLER`（跨到 11 章） |
| `crates/lanc/tests/checks.rs`（DCE 组） | `dead_pure_computation_is_removed` | 纯死计算删掉 |
| | `dead_computation_with_a_call_is_kept` | 调用保留 |
| | `dead_computation_reading_through_a_pointer_is_kept` | `*p` 读保留 |
| | `code_after_return_is_dropped` | `return` 之后的块清空 |

### 7.2 应当补的测试（⬜，按优先级）

| # | 测试名（建议） | 覆盖 | 优先级 |
|---|---|---|---|
| T-1 | `read_after_join_where_only_one_branch_lives_is_rejected` | C-1/C-4：分支一边先 use | P0 |
| T-2 | `loop_back_edge_reaches_a_fixed_point` | 循环回边 | P0 |
| T-3 | `unreachable_block_is_not_liveness_checked` | unreachable | P0 |
| T-4 | `verifier_is_independent_of_block_order` | 打乱块序结果不变（✅ 已落地，实测名 `liveness_verdict_does_not_depend_on_block_numbering`） | P0 |
| T-5 | `dead_local_without_live_is_rejected` | `E-MIR-DEAD-NOT-LIVE` 负例（✅ 已落地，实测名 `storage_dead_without_any_live_is_still_rejected`） | P1 |
| T-6 | `double_storage_live_is_rejected` | `E-MIR-DOUBLE-LIVE` 负例（✅ 已落地，实测名 `double_live_in_one_block_is_still_rejected`，块内口径） | P1 |
| T-7 | `param_index_out_of_range_is_rejected` | `E-MIR-LOCAL` 负例 | P1 |
| T-8 | `return_value_type_must_match_fn_ret` | `Return` 类型检查（现无） | P1 |
| T-9 | `asm_output_place_must_be_live` | `Asm` outputs live 检查（现无） | P1 |
| T-10 | `verifier_catches_lowering_bugs`（fuzz） | 随机坏 MIR 不 panic（原文档 §9-6） | P2 |
| T-11 | `mir_dce_preserves_panic_path` | DCE 后仍有 `panic` + 陷阱块可达 | P1 |
| T-12 | `emit_mir_is_stable_for_the_slice`（快照） | 整段文本快照，防格式漂移 | P2 |

### 7.3 验收门槛（本章"完成"的判据）

| 判据 | 现状 |
|---|---|
| `--emit-mir` 对切片 + struct/enum/loop/match 输出可读且被测试钉住 | ✅ |
| 每个验证器诊断码都有**至少一条负例** | 🟡 10 码中多数有负例（2026-12-14 `tests/verify.rs` 13 条）；`E-MIR-LOCAL` / `E-MIR-TYPE` 仍缺 |
| 验证器不依赖块编号（CFG 数据流） | 🟡 P0-24 已落地（`liveness_verdict_does_not_depend_on_block_numbering`）；残留"重复 Live 只查块内"的已知限制（§5.6） |
| 降级产物 100% 过验证器（含借用检查后、DCE 后各一遍） | ✅ `main.rs:706-725` |
| 所有"语义层接受、codegen 拒绝"的路径都改成显式诊断 | 🟡 有 3 处例外（§8 P0-5、P1-4、P1-6） |
| MIR 指令集与本章表格**一一对应**（无表外指令、无指令漏表） | 🟡 第 1 轮口径已过时：`mir.rs` 当前变体多于表内（原子/字符串/Vec/Cap/格式化等），本次大改**未**全量重生成 |

### 7.4 证据口径说明（⚠️）

`lower.rs` / `mir.rs` / `emit.rs` 的注释里引用了 `I-02`…`I-18` 这类"台账编号"（例：`lower.rs:446`「测试 I-16」、`mir.rs:39`「见测试 I-05」）。**该台账不在本仓库**（`docs/` 下无对应文件），所以本章一律用**可执行的测试名**作为证据，不用 `I-xx`。若台账存在，应补进 `docs/` 并在 18 章索引。

---

## 8. 现状与差距

### 8.1 ✅ 已实现（有测试证据）

| 项 | 证据 |
|---|---|
| MIR 数据结构（`Place`/`Rvalue`/`Operand`/`Statement`/`Terminator`/`Projection`，每层带 `TyId`） | `mir.rs`；`tests/print.rs::type_names_come_from_the_table` |
| `--emit-mir` 文本 | `print.rs`；`tests/print.rs` 5 条 + `tests/lower.rs` 17 条 |
| HIR → MIR 降级（直线/if/while/loop/break/continue/match/struct/enum/array/asm/global） | `lower.rs`；`tests/lower.rs` 17 条 |
| 失败块（除零/取余零/移位越界/`MIN÷-1`/溢出/`f as iN`） | `lower.rs`（`lower_checked_arith`/`check_*`）；`checks.rs` 的 QEMU 组 |
| 验证器 10 码 12 规则（CFG must-live 数据流，P0-24） | `verify.rs`；`tests/verify.rs` 13 条 |
| 数组越界检查（常量 `E-INDEX-OOB` + 运行期 `index < len` trap，P0-14） | `lower.rs:2588-2593,3060-3093`；`constant_index_out_of_bounds_is_rejected`、`runtime_index_out_of_bounds_panics` |
| 有符号减法溢出公式（P0-23 已修） | `lower.rs:3268-3279`；`subtraction_does_not_false_positive_overflow`、`subtraction_still_detects_real_overflow` |
| Drop / move 的 MIR 层（GL-04a 部分：`Statement::Drop` + `E-MIR-DROP` + move 检查） | `mir.rs:634-641`、`verify.rs:149-188`、`l-borrow/src/move_check.rs`；`crates/lanc/tests/drop_frontend.rs` |
| DCE（不可达块 + 纯死赋值，借用检查之后，删完再验） | `dce.rs`；`main.rs:719-725`；`checks.rs` DCE 组 4 条 |
| 全局 `static`/`static mut` + `#[used]` + `#[repr(align)]` | `mir.rs:24-43`；`lower.rs:60-94`；`static_mut_emits_a_global`、`repr_align_actually_aligns_the_global` |
| LLVM 映射（每条指令都有对应；`bool` 条件用 `br i1`） | `emit.rs`；`l-codegen-llvm/tests/emit.rs` 10 条 |

### 8.2 🟡 / ⬜ 差距（按优先级）

| # | 缺口 | 影响 | 处置 |
|---|---|---|---|
| **P0-1** | **已修（P0-24）**：验证器已是 CFG must-live 数据流，不再依赖块编号；`lower.rs` 的"join 最后 / exit 编号最大"仍保留但已非正确性必需 | 曾是"重排块就误报"；现由 `liveness_verdict_does_not_depend_on_block_numbering` 钉住 | C-1；残留限制见 §5.6（重复 Live 只查块内） |
| **P0-2** | 部分已补（P0-24 同批）：`E-MIR-DOUBLE-LIVE`/`E-MIR-DEAD-NOT-LIVE` 已有负例、块序无关性有测试；`E-MIR-LOCAL`/`E-MIR-TYPE` 仍缺负例，C-4 的 5 类 CFG 场景仍缺 | 验证器回归保护不完整 | §7.2 T-1…T-3、T-7 |
| **P0-3** | `-MIN` **无溢出检查**（所有优化级别都回绕） | D70 的二元 `+ - *` 检查不覆盖一元 `-`，属**规范缺口** | 11 章 C-11-1 / OQ-11-2：`Unary{Neg}` 应降成 `0 - x` + 溢出检查，或明确写"一元负静默回绕" |
| **P0-6** | **已修（P0-23，批 ①）**：`Sub` 的第二项改为 `l ^ r`（`lower.rs:3268-3279`） | 曾使 `-O0` 下正常减法被 panic（`BLP`） | 回归 `subtraction_does_not_false_positive_overflow`、`subtraction_still_detects_real_overflow`；历史教训见 §5.8 L-11 |
| **P0-4** | **已修（P0-14，批 ④-2）**：常量下标 check 期 `E-INDEX-OOB`，非常量下标插 `index < len` → trap | 安全代码越界读错值/UB 的历史缺口 | 11 章 §4.1/§4.5 同步；回归 `constant_index_out_of_bounds_is_rejected`、`runtime_index_out_of_bounds_panics` |
| **P0-5** | `inout`/`lateout` 被静默丢弃（`resolve.rs:919-923`），但 parser 已按"它们是操作数"校验 `$N`（`parser.rs:1573-1600`） | "语义层接受、codegen 拒绝" = 硬规则 2 的 P0；实际会在 llvm-as 炸 | 改成显式 `E-UNSUPPORTED`（"v1 只支持 in/out"） |
| P1-1 | `BinOp::Checked*`/`Wrapping*` 无生产者；`Operand::Move` 无生产者 | 死枚举；`--emit-mir` 永远看不到 checked 变体 | 要么接语言 API（11 章），要么删枚举（评审） |
| P1-2 | `GlobalAddr`/`EnumTag`/`PtrOffset`/`FnAddr` 的 `rvalue_ty` 返回 `None` → 类型一致性**被跳过**（**已知算法限制**，不是已支持） | 降级器 bug 可溜过验证 | 给 `rvalue_ty` 补实现（§5.6） |
| P1-3 | `let` 无类型时 `unwrap_or(self.ret)` 兜底 | "猜类型"的残留 | 改成提前返回 + `E-MISSING-TYPE` |
| P1-4 | `Call` 实参降级失败塞 `Const(Unit)` 占位（`lower.rs:890-896`） | 掩盖错误 | 改成 `?` + 诊断 |
| P1-5 | `AsmReg::Fixed` 不校验寄存器名（`in("nosuchreg")` 一路到底） | 错在 llvm-as，不在 Man 诊断里 | 加寄存器名白名单 + 新码 `E-ASM-REG`（需 18 章登记） |
| P1-6 | `Repeat` 非零 `count > 1024` → 编译器 `panic!` | 编译器崩 = 最差体验 | 改 `E-UNSUPPORTED` |
| P1-7 | `Statement::Asm` 完全不参与验证（`verify.rs:73`） | outputs 可写未 live 局部 | 加检查（T-9） |
| P1-8 | Drop 只完成 GL-04a 一层（`Statement::Drop` + 隐式析构 + `drop(v)`）；Drop trait、pattern binding、泛型 move、`panic=abort` 未做（GAP-06） | 原文档 §4.2「显式 Drop」只部分落地 | 按 GAP-06 跟踪；`volatile`/`Atomic` 的 MIR 表达已存在（`Rvalue::Volatile*`/`Atomic*`），本章 §4.2 表未全量重生成 |
| P1-9 | 打印格式有 7 处缺陷（§4.4 表） | 可读性；`ptr_offset` 丢操作数最严重 | OQ-09-2 |
| P2-1 | 无 MIR 解释器（差分测试做不了） | 原文档 §9-2「解释器差分」未落地 | 15 章/17 章规划 |

> **校准说明（2026-12-14）**：本章 §4–§6 的 `文件:行` 与行数多为第 1 轮（2026-12-11）口径，当前 checkout 已显著变化（如 `lower.rs` 约 3800 行、`verify.rs` 约 700 行）；本次大改只校正 D70 / 越界 / Drop / 验证器语义，**不逐行重标**。§4.2 指令表同理未全量重生成。

---

## 9. 开放问题（OQ）

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| **OQ-09-1** | `Terminator::CallThen`（把 call 当终结符）要不要做？ | 影响将来内联/Drop 插入的位置 | 倾向**不做**：`Rvalue::Call` + 后续 `Assign` 已够 |
| **OQ-09-2** | `--emit-mir` 的 7 处打印缺陷（§4.4）修不修？ | 修就要改 5 条测试；不修则 `ptr_offset`/`Repeat` 基本读不出信息 | 建议**一次修完**并把测试改成快照（T-12） |
| **OQ-09-3** | DCE 的 `DceStats` 要不要暴露成 `lanc --stats`？ | 可观测性；CI 可监控"删了多少" | 建议加（只打印，不影响语义） |
| **OQ-09-4** | `SwitchInt` 判别式允许 `Constant` 吗？现在验证器只检查 `Copy` 的 place 类型 | 常量判别式会跳过类型检查（`verify.rs:152-163`） | 要么补检查，要么在降级器里禁止 |
| **OQ-09-5** | `Unreachable` 放在 `SwitchInt` 的 `otherwise` 里安全吗？ | 若穷尽性在 HIR 检查有 bug，运行期就是 UB | debug 构建把 `Unreachable` 降成 `panic()`，release 保持 `unreachable` → `D19+（待评审）` |
| **OQ-09-6** | `StorageLive/Dead` 要不要"精确到词法作用域"（而不是函数出口统一配平）？ | 借用诊断精度（10 章）与 `Drop` 落点 | 验证器已 CFG 化（P0-24），可做；当前 `lower.rs` 仍在函数出口统一配平 + `emit_return` 新开 exit 块（已非必需） |
| **OQ-09-7** | MIR 要不要带 `!dbg` / 源码位置？ | 调试信息（12 章 DWARF）需要 | 现在只有 `MirFn.span`；语句级 `Span` 建议留到 L7 前 |

> **编号说明**：19 章已占用 `OQ-01..OQ-18`。本章新增的开放问题用**章前缀临时编号** `OQ-09-n`，等 19 章统一分配正式编号后替换（19 章 §5.1 要求 OQ 集中在 19 章）。

---

## 10. 交叉引用

| 方向 | 章/文档 | 关系 |
|---|---|---|
| 上游 | 原文档 §4（值/地点/MIR/硬规则） | 本章 §2/§3/§4 的来源；C-1 已修（P0-24） |
| 上游 | 原文档 §8.1（管线）、§8.2b（DCE）、§9（测试 16/17/18 条） | §3.1、§5.7、§7.2 |
| 上游 | `docs/l2/mir-design.md` | 初版形状；本章 §4.6 列出它与仓库的 7 处差异 |
| 上游 | `docs/l4/checked-arithmetic-design.md` | 失败块形状（§4.3）、"`Assert` 不能是块内语句"（C-2） |
| 同层 | 06 章（类型系统/`layout_of`） | `Projection.offset`/`stride`、`EnumPayload.offset` 的唯一来源 |
| 同层 | 08 章（HIR 与类型检查） | 降级输入；`E-LIT-RANGE`/`E-INFER-AMBIGUOUS` 在那侧 |
| 下游 | **10 章**（借用/能力/域） | 读本章 MIR：`Rvalue::Ref` 登记借用、`StorageDead` 释放、`Assign` 查冲突 |
| 下游 | **11 章**（失败语义） | 陷阱块 → `l.panic` → `#[panic_handler]` 的链接契约；整数矩阵 |
| 下游 | 12 章（代码生成/ABI） | 每条指令的 LLVM 映射、`bool` 的 `br i1` 优化、聚合整体搬运 |
| 下游 | 15 章（测试策略） | §7.2 的测试补全计划、fuzz、差分 |
| 决策 | 19 章 / 22 章 | C-1 已修（P0-24）；C-2/C-3 保留；P0-3（`-MIN`）见 11 章 C-11-1；**GAP-01/02 已关闭（第 133/138 轮）**，剩余 GAP-03/07 等；OQ-09-1…OQ-09-7 待登记 |

<!-- TODO-ROUND2（第 4 轮已收口至 20 章 §4.6，原清单保留）： ① 把 §6.2 的 worklist 算法与 §5.6 检查表合并成"验证器规范"独立小节；② 补 §4.2 每条指令的"降级成本"列（INV-04 要求每个构造能说清代价）；③ 补 `--emit-mir` 全量快照（T-12）作为本章附录；④ 与 10 章对齐"借用检查读哪些指令"的清单（`Asm`/`Call` 目前不登记借用，需交叉确认）。 -->
