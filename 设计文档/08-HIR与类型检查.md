# 08 HIR 与类型检查

> 性质：规范正文
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次大改：2026-12-14（对齐事实、去自评、去多真源、标 GAP）

| 项 | 值 |
|---|---|
| 章状态 | 🟡 规范主体（实现状态见各节标注与 22 章 GAP；不再手写"当前测试数/当前 HEAD"） |
| 事实基线 | `crates/l-hir/src/hir.rs`、`crates/l-hir/src/check.rs`、`crates/l-hir/src/resolve.rs`；行号为本校准日快照，定位以符号名为准 |
| 上游 | 05（语法/AST）、06（类型与布局）、07（名字解析） |
| 下游 | 09（MIR）、10（借用）、12（代码生成）、14（LSP） |
| 沿革映射（历史单文件） | §4.1（Place vs Value）、§4.3（硬规则）、§3.7（常量）、§3.8（推断）、§8.1（管线）、§8.2b（未使用/DCE）；仅作历史 |

> **一句话**：HIR 是「名字已解析、每个值都带 `TyId`」的中间表示。
> 本章定义它的**形状**、**每个结点的类型规则**、**失败诊断**，以及「哪些事 HIR 不做」。

---

## 1. 范围与目标

### 1.1 本章管什么

1. **typed HIR 的定位**（不变量 1/3）与节点清单（字段、`TyId` 存放位置、来源 AST、消费方）。
2. **`Place` 表示**（HIR 里的 place 形态 + MIR 的 `Place`/`Projection`）。
3. **`TyId` 的池化与生命周期**。
4. **类型检查规则表**：每个表达式/语句 → 规则 → 检查函数 → 失败诊断码。
5. **赋值与可变性**（`let mut`、place 可变性、`static mut` 要 `unsafe`、`E-NOT-A-PLACE`）。
6. **结构体/枚举/`match`** 的检查（构造完整性、穷尽性算法、不可达分支）。
7. **属性校验阶段**（parser/hir 各管什么；8 个真正未实现属性 + `repr` 家族的契约）。
8. **控制流检查**（`break`/`continue`、`loop`、块尾表达式、`return`）。
9. **警告通道**（`W-UNUSED-VARIABLE`）与 **const 求值**边界。
10. 现状/差距与测试清单。

### 1.2 本章不管什么

| 不管的事 | 归哪章 |
|---|---|
| 类型本身的宽度/对齐/`as` 语义 | 06 |
| 名字怎么解析出来的（作用域/库） | 07 |
| MIR 指令集/CFG/验证器 | 09 |
| 借用冲突、域检查（虽然也在 MIR 前后） | 10 |
| LLVM 类型映射 | 12 |

---

## 2. 约束与不变量

### 2.1 继承的硬约束（本章是主战场）

| # | 不变量 | 本章怎么落实 |
|---|---|---|
| 1 | **类型随值走** | `HirExpr.ty: Option<TyId>`；`check()` 结束时每个表达式必须 `Some`（除非它已报错） |
| 3 | **检查=可降级** | lowering 里 `expr.ty?` 一旦缺失就失败；所以「检查通过」必须蕴含「每个表达式都有类型」 |
| 9 | 静默错值是 P0 | 不猜类型（`E-INFER-AMBIGUOUS`）、不丢语句（`E-UNUSED-RESULT`）、不静默忽略属性 |
| §4.3-4 | 每个 `unsafe` 操作有契约与测试 | `unsafe` 只放开域限制，**不关类型检查**（`check_stmt::Unsafe` 只加 `unsafe_depth`） |

### 2.2 本章新增约束

| # | 约束 | 强制性 | 违反后果 |
|---|---|---|---|
| C8-1 | `HirExpr.ty` 为 `None` 只允许两种含义：「还没检查」或「已报错」 | 必须 | 第三种含义 = 静默错值 |
| C8-2 | 检查失败时**必须**给诊断码，不许「返回 `None` 就算了」 | 必须 | 现在是「返回 None 但不报错」的地方就有洞（§8.2 G-08-1） |
| C8-3 | 每个 `HirExprKind` 变体必须在 `infer_inner` 里有分支（`match` 穷尽） | 必须 | 加变体时编译失败（防漏） |
| C8-4 | `unsafe` 块只跳过**域**限制，不跳过类型/借用检查 | 必须 | 否则 `unsafe` 变成「关掉思考」 |
| C8-5 | 警告不改变退出码、不混进 `diags` | 必须 | LSP/CI 契约 |
| C8-6 | 常量求值必须在编译期完成且**无副作用** | 必须 | 否则「常量」可以在运行期变 |

---

## 3. 规范正文

### 3.1 typed HIR 的定位

```text
源码
 → lexer → parser → AST（名字是字符串，类型是语法）
 → 名字解析 + 类型 lower（07）→ HIR（名字是 id，类型是 TyId）
 → 类型检查（本章）→ 每个表达式带 TyId
 → MIR 降级（09）→ Place/CFG/失败路径
 → 借用/域（10）→ 能力/冲突
 → codegen（12）→ LLVM IR
```

| 维度 | AST | HIR |
|---|---|---|
| 名字 | `String` | `LocalId` / `FnId` / `ConstId` / `Callee::{Fn,Lib,Struct,Variant}` |
| 类型 | `ast::Type`（语法） | `TyId`（唯一布局源） |
| 作用域 | 无（`{}` 只是语法） | `LocalId` 唯一；作用域已消解 |
| 类型注解 | 可能缺失/未解析 | 每个值最终都有 `ty: Some(TyId)` |
| 错误恢复 | `Item::Error`/`Expr::Error` | `HirStmt::Error`/`HirExprKind::Error` |

**为什么必须有 HIR 而不是直接在 AST 上检查**：

1. **单一布局源**：AST 的 `Type` 无法回答「多大/怎么对齐」，必须变成 `TyId`。
2. **名字唯一**：AST 的 `x` 可能是局部、参数、全局、常量；HIR 里只有一种 id。
3. **可降级**：MIR 只需要 `TyId` + id，不需要再回头看字符串。

### 3.2 HIR 节点清单

#### 3.2.1 顶层

| 节点 | 字段 | `TyId` 在哪 | 来源 AST | 消费方 |
|---|---|---|---|---|
| `Hir` | `fns: Vec<HirFn>`, `consts: Vec<HirConst>`, `statics: Vec<HirStatic>` | — | `ast::Program` | 09/12/LSP |
| `HirFn` | `name`, `attrs: Vec<String>`, `internal: bool`, `is_user_domain: bool`, `interrupt: Option<u32>`, `is_unsafe: bool`, `abi: Option<String>`, `params: Vec<HirParam>`, `ret: TyId`, `body: HirBlock`, `span` | `params[].ty`, `ret` | `ast::FnDecl` | MIR `MirFn` |
| `HirStatic` | `name`, `ty: TyId`, `init: HirExpr`, `mutable: bool`, `used: bool`, `align: Option<u64>` | `ty`（`init` 的 `ty` 也应一致） | `ast::Item::Static` | MIR `MirGlobal` |
| `HirConst` | `name`, `ty: TyId`, `value: HirExpr`, `internal: bool` | `ty` | `ast::ConstDecl` | **无消费者**（§8.2 G-08-4） |
| `HirParam` | `name`, `ty: TyId`, `local: LocalId` | `ty` | `ast::Param` | MIR 参数 |
| `HirBlock` | `stmts: Vec<HirStmt>`, `tail: Option<HirExpr>` | 各 expr | `ast::Block` | MIR 块 |
| `HirFormatPart` | `Lit(String)` / `Named(LocalId)` / `Interp(HirExpr)` | `Interp` 的 expr | `ast::FormatPart` | 12（格式化 codegen，未实现） |

#### 3.2.2 语句（`HirStmt`，11 个变体：10 + `Error`）

| 变体 | 字段 | 来源 AST | 类型检查行为 | 降级行为（09） |
|---|---|---|---|---|
| `Let` | `local`, `name`, `mutable`, `ty: Option<TyId>`, `init: Option<HirExpr>` | `ast::Stmt::Let` | 落位 + 可变性登记 + `E-INFER-AMBIGUOUS`/`E-MISSING-TYPE`/`E-FORMAT-NEEDS-FORMAT`；**无初值 `let x: T` 被接受但不做 definite-assignment 分析**（读它得到未初始化值 = 22 章 GAP-04） | `StorageLive` + `Assign` |
| `Assign` | `place: HirExpr`, `value: HirExpr` | `ast::Stmt::Assign` | place 可变性 + 右值落位 | `place_addr` + `Assign` |
| `Semi` | `HirExpr` | `ast::Stmt::{Expr,Semi}` | 表达式语句：**只有「Call 且类型非 `()`/`!`」才报 `E-UNUSED-RESULT`**；非调用表达式丢弃不报 | `lower_tail_or_stmt` |
| `While` | `cond`, `body` | `ast::Stmt::While` | 条件必须 `bool` | CFG 循环 |
| `Unsafe` | `body` | `ast::Stmt::Unsafe` | `unsafe_depth += 1`（**只放开域**） | 同普通块 |
| `If` | `cond`, `then`, `otherwise: Option<Box<HirStmt>>` | `ast::Stmt::If` | 条件必须 `bool` | CFG 三分支 |
| `Loop` | `body` | `ast::Stmt::Loop` | 只检查 body | CFG 循环（无值） |
| `Return` | `Option<HirExpr>` | `ast::Stmt::Return` | 与 `current_ret` 比对 | 写返回槽 + return |
| `Break` / `Continue` | — | `ast::Stmt::{Break,Continue}` | 无检查（**不带标签、不带值**） | 循环外 → `E-UNSUPPORTED` |
| `Error` | — | 解析出错 | 无 | 无（占位） |

> **数字口径（2026-12-14 校正）**：本节表格列 **10 个变体 + `Error` = 11 个**。
> 本文校准日源码的 `HirStmt` 已继续增长（新增 `AssignOp`/`For`/`ForEach`/`Unchecked` 等），
> 完整清单以 `crates/l-hir/src/hir.rs` 为准；本章只列类型检查规则已稳定的变体。
>
> **`E-UNUSED-RESULT` 的精确规则（2026-12-14 实测）**：只对**表达式语句**（`HirStmt::Semi`）里的
> **调用**表达式、且类型不是 `()`/`!` 时报（help：「用 `let` 接住，或去掉分号让它成为块尾值」）。
> 非调用表达式语句（如 `x + 1` 单独一行）丢掉不报；**块尾表达式不检查**（见 §5.5 的块尾规则）。

#### 3.2.3 表达式（`HirExprKind`，23 个变体：22 + `Error`）

| 变体 | 字段 | 来源 AST | `ty` 怎么定 |
|---|---|---|---|
| `Int` | `value: u64`, `suffix: Option<String>` | `Expr::Int` | 后缀 > 期望 > 默认 `i32`；查范围 |
| `Float` | `value: f64`, `suffix` | `Expr::Float` | 后缀 > 期望（仅浮点）> `f64`；`f32` 查范围 |
| `Char` | `char` | `Expr::Char` | `char` |
| `Str` | `String` | —（**死变体**，见下） | `None` |
| `Bool` | `bool` | `Expr::Bool` | `bool` |
| `Local` | `LocalId` | `Expr::Path` | `locals[local]`（缺失 → `None`，应当已报错） |
| `Const` | `ConstId` | `Expr::Path` | **`None`**（⚠️ 未查常量表，§8.2 G-08-2/G-08-4） |
| `LibConst` | `{lib, name}` | `Expr::Path`（use 导入） | **`None`**（库签名没有类型信息） |
| `Call` | `callee: Callee`, `args` | `Expr::Call` | 按 callee：函数返回/构造类型/变体类型；`Callee::Lib` 为 `None`（真实驱动里 `.mans` 函数被拼接成本地函数，走 `Fn` 有类型） |
| `Unary` | `op: UnOp`, `expr` | `Expr::Unary` | `!`→`bool`；`-`→同型数值；`*`→内层；`&`→`Ref` |
| `Binary` | `op: BinOp`, `lhs`, `rhs` | `Expr::Binary` | 见 §3.5 表 |
| `Cast` | `expr`, `ty: TyId` | `Expr::Cast` | 目标类型；**合法性格由 `cast_allowed` 检查**（P0-20，§4.3） |
| `Field` | `base`, `name: String` | `Expr::Field` | struct 字段类型 |
| `Index` | `base`, `index` | `Expr::Index` | 数组元素类型 |
| `Asm` | `template`, `inputs: Vec<(String, HirExpr)>`, `outputs`, `options: Vec<String>` | `Expr::Asm` | `()` |
| `Variant` | `enum_ty`, `index` | `Expr::Variant` | 枚举类型 |
| `StrLit` | `value: String` | `Expr::Str` | `str`（L8b-5 起有 16 字节布局，可存值） |
| `Format` | `parts: Vec<HirFormatPart>` | `Expr::FormatStr` | `Format`（**无布局**） |
| `GlobalAddr` | `index: u32`, `ty: TyId` | `Expr::Path`（全局名） | `*mut T`/`*const T`（resolve 已定） |
| `Repeat` | `value`, `count: u64`, `ty: TyId` | `Expr::Repeat` | `Array{value.ty, count}` |
| `ArrayLit` | `elems`, `ty` | `Expr::ArrayLit` | `Array{首元素.ty, len}` |
| `Match` | `scrutinee`, `arms` | `Expr::Match` | 各分支合一（§5.5） |
| `Error` | — | 解析出错 | `None` |

> **数字口径（2026-12-14 校正）**：本节表格列 **22 个变体 + `Error` = 23 个**。
> 本文校准日源码已继续增长（`MethodCall`/`Closure`/`Try`/`FnRef`/`PreludeVariant`/`SliceFromArray`/`StrFromString` 等），
> 完整清单以 `crates/l-hir/src/hir.rs` 为准。

> ⚠️ **死变体**：`HirExprKind::Str` 与 `StrLit` 并存。`resolve_expr` 只产 `StrLit`，
> `Str` 没有任何生产者；check/lower 都返回 `None`（注释还停在「`&str` 还没进类型表」的旧状态）。
> 它是历史残留，应在清理时删除（`match` 会提醒，但两处都能编过，所以没被发现）。

#### 3.2.4 `Callee`（4 个变体；源码另有内建族）

| 变体 | 语义 | 来源 | 类型检查 |
|---|---|---|---|
| `Fn(FnId)` | 本文件函数（含拼接进来的 `.mans` 函数） | `resolve_callee` 第 1 步 | 实参逐个落位 + arity；返回 `ret` |
| `Lib { lib, name }` | 库函数（`use` 导入、非拼接路径） | 第 4 步 | 实参 `infer(None)`；返回 **`None`** |
| `Struct(TyId)` | 结构体构造 | 第 2 步 | 按字段顺序落位 + arity；返回 struct 类型 |
| `Variant { enum_ty, index }` | 枚举变体构造 | `Expr::Variant` | payload 落位 + arity；返回 enum 类型 |

> 源码另有 `Callee::Atomic`/`Alloc`/`Drop`/`Fence`/`Format`/`Print`/`FormatInto`/`Kprint`/`Volatile`/
> `CapMmio` 等内建族（L8/L9 落地），本章不逐条展开，见 09/13 章。

`FnId(u32::MAX)` 是「错误占位」：`resolve_callee` 在失败时返回它，`check` 查 `fn_sigs.get(idx)` 得到 `None` → 安静收手。

### 3.3 `Place` 表示

#### 3.3.1 HIR 里没有 `Place` 节点（重要）

`HirStmt::Assign { place: HirExpr, value: HirExpr }` 的 `place` **就是一个普通表达式**，
靠它的**形状**判定是不是 place（`place_mutability`）：

| 表达式形状 | 是 place？ | 可变性判定 |
|---|---|---|
| `Local(id)` | ✅ | `muts[id] == true` 才可写 |
| `*e`（`UnOp::Deref`） | ✅ | `e` 的类型必须是 `*mut T`/`&mut T` |
| `base.field` | ✅ | 继承 `base` 的可变性 |
| `base[i]` | ✅ | 继承 `base` 的可变性 |
| 其它（调用、字面量、二元…） | ❌ `E-NOT-A-PLACE` | — |

`place_mutability` 返回三值：`Yes` / `No(reason)` / `NotAPlace`（`check.rs:1153-1195`）。

**为什么 HIR 不建独立的 `Place` 结构**：HIR 阶段的 place 就是「一个能算地址的表达式」，
真正的 place 规范化（根 + 投影）留到 MIR——那里每条投影都要带 `offset`/`stride`（来自 `layout_of`）。

#### 3.3.2 MIR 的 `Place`（真正的 place 表示）

```rust
Place { local: LocalId, projections: Vec<Projection> }

Projection::Field  { name: String, ty: TyId, offset: u64 }      // offset 来自 layout_of
Projection::Index  { elem: TyId, stride: u64, index: LocalId }  // stride = size_of(elem)
Projection::Deref  { ty: TyId }                                  // *p
```

| 要求 | 实现 |
|---|---|
| 每个 place 带类型 | 根 `Local.ty` + 每层 `Projection` 的 `ty` |
| 偏移不重算 | `Field.offset` 由 `layout_of`/`field_offset` 算好（`lower.rs:1162` 用 `enum_payload_field_offset`） |
| `Index` 的下标先落到局部 | `index: LocalId`（不是表达式）→ 保证只求值一次 |
| `*(p+n) = v` 是 place | P0-03 修复：Deref 接受任意指针表达式，非 place 赋值报 `E-NOT-A-PLACE` |
| 对齐/volatile 标志 | ❌ **没有**（设计要「可变性/对齐/volatile 标志」，实现只有类型 + 偏移） |

> ⚠️ 与早期单文件 §4.1 的差距：`Place` 应带「对齐、是否 volatile」。
> 现在这两项都不存在（`volatile` 连类型都没有，见 06 §3.8；对齐靠 `layout_of` 隐式保证）。
> 记 G-08-6，不写进「已实现」。

### 3.4 `TyId` 的池化与生命周期

| 项 | 事实 |
|---|---|
| 表示 | `TyId(pub u32)`：`TypeTable.types` 的下标 |
| 池化（interning） | 同结构只存一份（`TypeTable::intern`）；`identical_types_are_interned` |
| 谁创建 | 只在 `resolve` 阶段（`lower_type`/`define_struct`/`define_enum`/`array`/`ptr`/…） |
| 谁持有 | `ResolveResult.types`（`TypeTable`）；HIR 的每个 `TyId` 都是它的下标 |
| 生命周期 | **单次编译**内有效；不能跨 crate/跨进程持久化（06 章 OQ-23） |
| 检查阶段能否新增类型 | 理论上可以（`check` 拿 `&mut TypeTable`，如 `array`/`reference` 在 `infer` 里 intern），但**布局已定的类型不应再变** |
| 失效风险 | 若把两个不同 `TypeTable` 的 `TyId` 混用 → 下标碰撞 = 静默错值。当前架构里只有一个 `TypeTable`，所以安全 |

**`TypeTable` 在 check 阶段被 `&mut` 借用的原因**：`infer` 需要为 `&T`、`[T;N]` 这类复合类型现造 `TyId`
（`types.reference(...)`、`types.array(...)`）。它们只是 intern，不改已有类型的布局。

### 3.5 类型检查规则表（expr → 类型规则 → 函数 → 诊断）

| 表达式 | 规则 | 检查函数/分支 | 失败诊断 |
|---|---|---|---|
| 整数字面量 | 后缀 > 期望（整数）> 默认 `i32`；落位后查范围 | `infer_inner::Int`（`check.rs:393-412`） | `E-LIT-RANGE`；落位失败 → 调用方 `E-TYPE-MISMATCH` |
| 浮点字面量 | 后缀 > 期望（浮点）> `f64`；`f32` 越界查范围 | `::Float`（`:362-392`） | `E-LIT-RANGE` |
| 字符/布尔 | 直接定型 | `::Char`/`::Bool`（`:414`/`:416`） | — |
| 字符串字面量 | 类型 `str`（无布局） | `::StrLit`（`:333-336`） | 后续 `E-UNSUPPORTED`（存/传） |
| 插值字符串 | `Format`；插值只允许 整数/`str`/`bool` | `::Format`（`:338-360`） | `E-FORMAT-TYPE` |
| 路径（局部） | 查 `locals` | `::Local`（`:419`） | 缺 → `None`（resolve 已报 `E-RESOLVE-UNDEFINED`） |
| 路径（常量/库常量） | **无类型** | `::Const`/`::LibConst`（`:421-424`） | ⚠️ 静默 `None` → 上层 `E-INFER-AMBIGUOUS`/`E-MISSING-TYPE` |
| 调用（函数） | 实参按形参落位；arity 相等；返回 `ret` | `Callee::Fn`（`:430-463`） | `E-CALL-ARITY`、`E-TYPE-MISMATCH` |
| 调用（struct 构造） | 按字段顺序落位；个数 = 字段数 | `Callee::Struct`（`:465-509`） | `E-CALL-ARITY`、`E-TYPE-MISMATCH` |
| 调用（变体构造） | payload 落位；个数 = payload 数 | `Callee::Variant`（`:511-546`） | `E-CALL-ARITY`、`E-TYPE-MISMATCH` |
| 调用（库函数） | 实参 `infer(None)`；返回 `None` | `Callee::Lib`（`:548-553`） | 无（⚠️ 库调用无类型） |
| 一元 `!` | 操作数必须 `bool` | `UnOp::Not`（`:557-562`） | `E-TYPE-MISMATCH` |
| 一元 `-` | 操作数必须数值；同型 | `UnOp::Neg`（`:563-570`） | `None`（⚠️ 不报错，G-08-1） |
| 一元 `*` | 操作数必须 `Ptr`/`Ref` → inner；user 域解裸指针要 `unsafe` | `UnOp::Deref`（`:571-601`） | `E-TYPE-MISMATCH`、`E-DOMAIN-VIOLATION` |
| 一元 `&`/`&mut` | `Ref{mut, ty(inner)}` | `UnOp::Ref/RefMut`（`:602-606`） | — |
| 二元 算术 | 两侧同型且数值 | `binary::Add..Rem`（`:950-957`） | `E-TYPE-MISMATCH` |
| 二元 位运算/移位 | 两侧同型且整数 | `binary::BitAnd..Shr`（`:959-966`） | `E-TYPE-MISMATCH` |
| 二元 相等 | 两侧同型（**不判可比较性**） | `binary::Eq/Ne`（`:968-975`） | `E-TYPE-MISMATCH` |
| 二元 有序 | 两侧同型且（整数/浮点） | `binary::Lt..Ge`（`:977-985`） | `E-TYPE-MISMATCH`（`char`/指针被拒） |
| 二元 逻辑 | 两侧 `bool` | `binary::And/Or` | ✅ 可达（P0-11 已修：`&&` / `\|\|` 单 token + MIR 短路；06 章 §8.4） |
| 指针算术 | `p ± n`，`n` 整数，结果 `p` 的类型 | `Binary` 分支（`:634-659`） | `E-TYPE-MISMATCH`（「指针只能加减整数」） |
| `as` | 目标类型；**不判合法性** | `::Cast`（`:667-671`） | 无（06 §3.6.5 P0） |
| 字段 | base 必须 struct；查 `field_by_name` | `::Field`（`:673-726`） | `E-FIELD-UNKNOWN`（列可用字段）、`E-TYPE-MISMATCH`（指针要显式解引用） |
| 下标 | base 必须数组；下标必须整数 | `::Index`（`:763-788`） | `E-TYPE-MISMATCH` |
| `asm!` | 操作数逐个 infer；user 域禁止；结果 `()` | `::Asm`（`:790-812`） | `E-DOMAIN-VIOLATION` |
| 变体（无括号） | payload 非空却当值用 → 报错 | `::Variant`（`:814-829`） | `E-CALL-ARITY`（「要写成 `枚举::变体(...)`」） |
| 数组字面量 | 首元素定型，其余落位；空数组无类型 | `::ArrayLit`（`:741-761`） | 空 → `E-INFER-AMBIGUOUS` |
| `[v; N]` | `Array{ty(v), N}` | `::Repeat`（`:730-740`） | — |
| `match` | 见 §5.5 | `::Match`（`:831-937`） | `E-MATCH-NON-EXHAUSTIVE`、`E-CALL-ARITY`、`E-VARIANT-UNKNOWN` |
| 全局名 | 取地址 `*mut T` | `::GlobalAddr`（`:729`） | resolve 阶段 `E-UNSAFE-REQUIRED`（`static mut`） |
| 错误占位 | `None` | `::Error`（`:939`） | 无 |

**语句级规则**：

| 语句 | 规则 | 诊断 |
|---|---|---|
| `let` | 落位；登记 `locals`/`muts`；**不猜** | `E-INFER-AMBIGUOUS`/`E-MISSING-TYPE`/`E-FORMAT-NEEDS-FORMAT`/`E-TYPE-MISMATCH` |
| 赋值 | 左 place 可变性 + 右值落位 | `E-ASSIGN-IMMUTABLE`/`E-NOT-A-PLACE`/`E-TYPE-MISMATCH` |
| 表达式语句 | 有返回值调用被丢弃要报 | `E-UNUSED-RESULT` |
| `if`/`while` 条件 | 必须 `bool` | `E-TYPE-MISMATCH` |
| `loop` | 只检查 body | — |
| `return` | 与 `current_ret` 比对；`return` 空但返回非 `()` | `E-TYPE-MISMATCH`/`E-MISSING-RETURN` |
| `unsafe` | 只加 `unsafe_depth` | — |
| `break`/`continue` | 无检查（循环外由 lower 报） | `E-UNSUPPORTED`（09 章） |
| 函数收尾 | 返回非 `()` 且**没有显式 `return`** → 报错 | `E-MISSING-RETURN` |
## 4. 表格与文法

### 4.1 HIR 的数据形状（Rust 定义摘要）

```rust
struct Hir { fns: Vec<HirFn>, consts: Vec<HirConst>, statics: Vec<HirStatic> }

struct HirFn {
    name: String, attrs: Vec<String>, internal: bool,
    is_user_domain: bool, interrupt: Option<u32>, is_unsafe: bool, abi: Option<String>,
    params: Vec<HirParam>, ret: TyId, body: HirBlock, span: Span,
}
struct HirParam { name: String, ty: TyId, local: LocalId }
struct HirStatic { name: String, ty: TyId, init: HirExpr, mutable: bool, used: bool, align: Option<u64> }
struct HirConst  { name: String, ty: TyId, value: HirExpr, internal: bool }

struct HirBlock { stmts: Vec<HirStmt>, tail: Option<HirExpr> }

struct HirExpr { kind: HirExprKind, ty: Option<TyId>, span: Span }
```

**`HirExpr.ty: Option<TyId>` 的语义（必须严格遵守）**：

| 值 | 含义 | 允许出现在 |
|---|---|---|
| `None` | ① 还没检查；② 已经报过错 | resolve 阶段输出；check 阶段遇到错误分支 |
| `Some(t)` | 这个值/表达式的类型是 `t` | check 之后**所有**未报错的表达式 |

`infer` 包装层的职责（`check.rs:322-328`）：

```text
infer(expr, expected):
  t = infer_inner(expr, expected)
  if expr.ty.is_none(): expr.ty = t      # 保证写回
  return t
```

**为什么必须写回**：`infer_inner` 里有若干提前 `return`（如指针算术分支），会跳过函数末尾的
`expr.ty = ty`。不补这一层，嵌套表达式（`(p + i) + j`）的内层就没有类型注解，降级阶段直接失败
（测试 I-16 的回归）。这是「不变量 1」在实现上的具体补丁。

### 4.2 类型检查的「形状 × 规则」矩阵（速查）

| 形状 | 需要先检查什么 | 结果类型 | 可能诊断 |
|---|---|---|---|
| 字面量 | 期望类型 | 落位后的类型 | `E-LIT-RANGE` |
| 名字 | 查表 | 表里的类型 | `E-RESOLVE-UNDEFINED`（resolve） |
| 调用 | callee + 实数个数 | callee 的返回/构造类型 | `E-CALL-ARITY`、`E-TYPE-MISMATCH` |
| 一元 | 操作数 | 操作数或 `bool` | `E-TYPE-MISMATCH` |
| 二元 | 两侧 + 同型；`==`/`!=` 另须可比较（标量/裸指针/薄引用/函数指针；`&str`/`&mut str` 第 239 轮起按内容；其它胖引用 `&[T]`/`&dyn` 拒绝；第 208 轮聚合/字符串/枚举/切片拒绝，避免非法 `icmp`）；`<`/`<=`/`>`/`>=` 限整数/浮点、第 246 轮起 `&str`/`&mut str` 按内容字典序、第 248 轮起 `char` 按码点无符号（`String`/`&[T]`/结构体/`bool` 等拒绝） | 两侧（或 `bool`） | `E-TYPE-MISMATCH` |
| 字段 | base 是 struct | 字段类型 | `E-FIELD-UNKNOWN` |
| 下标 | base 是数组、下标是整数 | 元素类型 | `E-TYPE-MISMATCH` |
| `as` | 内层 | 目标类型（合法性格由 `cast_allowed` 检查，P0-20）；显式 unsizing 由 checker 插入 `SliceFromArray`（`&[T;N] as &[T]`）或 `StrFromString`（`&String`/`&mut String as &str`，读 ptr/len、不分配；第 202/207 轮）；**实参/构造器字段/内建 `&str` 形参/数组字面量元素/`Vec` 元素位置**同样插入（`&[T;N]`→`&[T]` 与第 210/212/213/214/215 轮 `&String`/`&mut String`→`&str`，函数/关联函数/方法实参、结构体/枚举/prelude 变体构造器、`string_from`/`string_push_str`/`string_eq_str`/`str_eq`、有期望 `[T;N]` 的数组字面量、`vec_push`/`vec_set` 元素；第 232 轮起 `&mut String`→`&mut str` 同路径、`&mut str` 形参实参） | `E-CAST-INVALID` |
| `match` | 判别式是 enum、分支穷尽、分支同型 | 分支合一类型 | `E-MATCH-NON-EXHAUSTIVE` |
| 块尾 | 表达式本身 | 表达式类型（**规范：块尾必须是 `()`/`!`**；当前不比对、不检查，见 §5.5） | —（遗留缺口，22 章 GAP-04/08） |

### 4.3 诊断码全量（HIR/类型检查发出）

| 码 | 触发 | 例子 | help |
|---|---|---|---|
| `E-TYPE-MISMATCH` | 任何「两边/期望与实际不一致」 | `let x: i64 = 1i32` | 「Man 不做隐式转换；需要时用 `as`」 |
| `E-LIT-RANGE` | 字面量超范围 | `let x: u8 = 300` | 有注解→换宽；无注解→写注解 |
| `E-INFER-AMBIGUOUS` | `let` 推断不出 | `let a = []` | 给类型上下文 |
| `E-MISSING-TYPE` | 无注解无初值 | `let x` | `let x: T = …` |
| `E-CALL-ARITY` | 实参/字段/payload 个数不符 | `Point(1)` | 按声明顺序给全 |
| `E-MISSING-RETURN` | 有返回类型但无 `return` / `return` 空 | `fn f() i64 { }` | 补 `return` 或改 `()` |
| `E-UNUSED-RESULT` | 表达式语句里的**调用**有返回值被丢弃 | `g();` / `g()` 单独一行 | 「用 `let` 接住，或去掉分号让它成为块尾值」 |
| `E-FIELD-UNKNOWN` | struct 没这个字段 | `p.z` | 列可用字段 |
| `E-VARIANT-UNKNOWN` | enum 没这个变体（也用于 `lib::f` 误用） | `E::Nope` | 列可用变体 |
| `E-MATCH-NON-EXHAUSTIVE` | `match` 漏变体 | 少一个分支 | 补分支或 `_` |
| `E-NOT-A-PLACE` | 赋值左边不是 place | `f() = 1` | 用变量/字段/下标/解引用 |
| `E-ASSIGN-IMMUTABLE` | 写不可变 place | `let x = 1; x = 2` | `let mut` / `*mut T` |
| `E-UNSUPPORTED` | 语义/降级不支持 | 用户泛型 `Foo<T>`、`let x: i64 = Q`（`const` 不可降级） | 见具体文案 |
| `E-FORMAT-TYPE` | 插值类型不是 整数/`str`/`bool` | `"x=@{1.5}"` | 先转字符串 |
| `E-FORMAT-NEEDS-FORMAT` | 把 `Format` 存进变量 | `let s = "x=@x"` | 写 `format(...)` |
| `E-FORMAT-MISUSE` | `Format` 被当普通值（降级阶段） | 传 `Format` 参数 | 只能给 print/log/format |
| `E-DOMAIN-VIOLATION` | user 域解裸指针/`asm!` | `#[domain(user)]` 里 `*p` | 用 `&T` / 移出 user 域 |
| `E-CAP-FORGE` | `Cap(...)` | `Cap(1)` | 能力只能由内核授予 |
| `E-CAP-COPY` | 从 place 复制 `Cap`（`let`/赋值/返回/闭包捕获） | `let d = c` | 用 `&cap` 借用或让工厂再造一个 |
| `W-UNUSED-VARIABLE` | 声明未读（含只写不读、参数） | `let x = 1` 未用 | 删掉或 `_` 开头 |

**由 resolve 发出但属本章语义**：`E-RESOLVE-DUPLICATE`/`E-RESOLVE-UNDEFINED`/`E-RESOLVE-NOT-CALLABLE`/
`E-LIB-NOT-FOUND`/`E-TYPE-UNKNOWN`/`E-UNSAFE-REQUIRED`/`E-ATTR-*`（07 章 §4.4）。

**Drop / move 诊断（2026-12-14 现状；不在 HIR checker 内）**：

| 码 | 是否有发射点 | 说明 |
|---|---|---|
| `E-DROP-COPY` | ✅ `check.rs`（`drop(1i64)`/`drop(&v)`） | `drop(v)` 内建检查 |
| `E-DROP-REF` | ✅ `check.rs`（`drop(临时值)`） | 同上 |
| `E-DROP-CAP` | ✅ `check.rs`（`drop(Cap/Mmio/Volatile)`） | 同上 |
| `E-USE-AFTER-MOVE` | ✅ `l-borrow/src/move_check.rs` | move 后使用（含按值传参后使用） |
| `E-DOUBLE-DROP` | ✅ `l-borrow/src/move_check.rs` | 连续 `drop(v)` |
| `E-MIR-DROP` | ✅ `l-mir/src/verify.rs` | MIR 验证器 |
| `E-BORROW-ESCAPE` | ✅ **已实现**（第 133 轮；18 章码表；保守拒绝所有返回引用） | 安全代码返回悬垂引用已关闭（22 章 GAP-01 关闭记录） |
| `E-MOVE-OUT-OF-REF` | ✅ **已实现**（新批 R4，2026-12-20；从引用/解引用后移出 owned 值 = Rust E0507；诊断码 101） | 其余 `E-MOVE-*` 计划码（泛型 move/Drop trait）仍不存在 = 22 章 GAP-06 |
| `E-NO-ALLOC` | ❌ 不存在 | `#[no_alloc]` 违规走 `E-UNSUPPORTED` |

> **不得把 `E-BORROW-ESCAPE`/`E-MOVE-*` 写成"已有"**（`E-MOVE-OUT-OF-REF` 已落地除外）：其余 `E-MOVE-*` 只存在于计划文本里（canonical-facts §8）。

### 4.4 属性校验的分工（parser vs resolve vs 消费方）

| 阶段 | 做什么 | 证据 |
|---|---|---|
| **parser** | 只解析属性**语法**（名字 + 参数），**不判语义**；参数形式支持裸标识符/整数/位置字符串/`key = "值"`/逗号多参数 | `parse_attrs`/`attr_value` |
| **resolve** | 判**名字**（`KNOWN_ATTRS` 25）、判**是否实现**（`UNSUPPORTED_ATTRS`）、校验 `repr(...)` 参数（`C`/`packed`/`align(N)`） | `check_attrs`/`repr_align` |
| **MIR/lower** | 读 `attrs` 里的名字做代码生成（`entry`/`naked`/`panic_handler`） | `lower.rs` |
| **codegen** | 用 MIR 上已定型的标志（不再看 attrs） | `emit.rs` |
| **CLI** | `#[unsafe(reason)]` 审计 | `lanc audit unsafe` |

**真正「认得出但未实现」的 8 项**（`UNSUPPORTED_ATTRS` 字面量 11 项 − `repr`/`packed`/`align` 走
`repr` 专用分支；canonical-facts §7）：

```text
alloc  opaque  global_allocator  derive  cfg  driver  task  fault_handler
```

> ⚠️ 精度：`packed`/`align` 不是独立属性名（它们是 `repr(...)` 的参数）。单独写 `#[packed]`/`#[align(16)]`
> 会先命中 `E-ATTR-UNKNOWN`；`repr`/`link_section`/… 这些「名字本身认得」的才可能报 `E-ATTR-UNSUPPORTED`。

**已接受/已实现的属性（2026-12-14 实测）**：`repr(C)`（struct/enum）、`repr(packed)`（struct）、
`repr(align(N))`（static/struct/enum）、`entry`、`interrupt`、`naked`、`domain`、`internal`、`override`、
`unsafe`、`panic_handler`、`used`、`no_mangle`、`link_section`、`no_alloc`、`inline`、`cold`、`must_use`、
`deprecated` 等；其中 `#[internal]` 只记录不强制（07 章 §3.2），`#[opaque]` 仍被拒。

> `repr(C)` 在 struct/enum 上**已允许**（P0-16/D24 修复），`packed` 仅 struct、`align` 三处；
> 多参数 `#[repr(C, align(16))]` 不支持。详见 06 章 §3.3.3。

---

## 5. 语义细则与边界

### 5.1 赋值与可变性

#### 5.1.1 规则

| 对象 | 可写条件 | 诊断 |
|---|---|---|
| 局部 `x` | 声明为 `let mut x` | `E-ASSIGN-IMMUTABLE`（「这个变量没有用 `let mut` 声明」） |
| `*p` | `p: *mut T` 或 `&mut T` | `E-ASSIGN-IMMUTABLE`（「不能通过 `*const T` / `&T` 写」） |
| `s.f` | 继承 `s` 的可变性 | 同上（reason 来自根） |
| `a[i]` | 继承 `a` 的可变性 | 同上 |
| 参数 | **永远不可变**（v1 没有 `mut p: T`） | `E-ASSIGN-IMMUTABLE` |
| `static` | 只读全局；写要 `*static_mut_ptr` 且在 `unsafe` 里 | `E-UNSAFE-REQUIRED`（resolve 阶段）+ `E-NOT-A-PLACE`/`E-TYPE-MISMATCH` |
| 其它表达式 | ❌ | `E-NOT-A-PLACE` |

```man
fn f() {
    let x = 1
    x = 2                      // ❌ E-ASSIGN-IMMUTABLE
}

fn g(p: Point) {
    p.x = 1                    // ❌ 继承 p 的不可变性
}

fn h(a: *const u32, b: *mut u32) {
    *a = 1                     // ❌ 不能通过 *const 写
    *b = 1                     // ✅
}

fn i() {
    f() = 1                    // ❌ E-NOT-A-PLACE
}
```

#### 5.1.2 `static mut` 与 `unsafe`（跨 resolve/check 的规则）

`static mut` 的名字出现在表达式里 = **取它的地址**（类型 `*mut T`），不是取值：

```man
static mut COUNTER: u64 = 0

fn bump() {
    unsafe {
        *COUNTER = *COUNTER + 1     // ✅
    }
}

fn bad() {
    COUNTER = 1                     // ❌ E-UNSAFE-REQUIRED + 之后还会有 place/类型错误
}
```

| 规则 | 实现阶段 | 证据 |
|---|---|---|
| 访问 `static mut` 必须在 `unsafe` 里 | **resolve**（`unsafe_depth == 0` → `E-UNSAFE-REQUIRED`） | `resolve.rs:1049-1058` |
| `static` 名字的类型是 `*mut T`/`*const T` | resolve（`GlobalAddr`） | `resolve.rs:1059-1060` |
| 取地址写 `IDT as usize` | 用户侧写法 | AGENTS L5c-2b 记录 |

> **为什么这条放在 resolve 而不是 check**：解析每个表达式**恰好一次**，不会重复报错；
> 类型检查会因为落位/重试而多次进入同一表达式（`infer` 可能被调用两次），容易重复诊断。

#### 5.1.3 `*(p + n) = v` 的 place 回归（P0-03）

| 项 | 事实 |
|---|---|
| 曾经的 bug | `*((p as usize) as *mut T) = v` 的写入**静默落到临时槽**，IDT 全 0 → 三重故障 |
| 根因 | 赋值左边只接受「局部/字段/下标」形状；`*(复杂表达式)` 被当成非 place，退回「先落临时」的兜底 |
| 修法 | `place_mutability` 对 `Deref` 只看**指针类型是否 mut**，不看内层表达式形状；非 place 显式 `E-NOT-A-PLACE` |
| 回归测试 | `assign_through_mut_pointer`、`assign_through_const_pointer_is_rejected`、`assign_to_struct_field_through_pointer`、`assigning_to_a_call_is_not_a_place`、`mmio_write_sequence_typechecks` |

**硬规则**：「先落一个临时变量」**不是**语言限制。任何「能算地址的表达式」解引用后都是 place。

### 5.2 结构体与枚举

#### 5.2.1 构造

| 规则 | 行为 | 诊断 |
|---|---|---|
| 构造必须按**声明顺序**给全部字段（位置参数，无字段名） | `Point(1, 2)` | 个数不符 → `E-CALL-ARITY`（「结构体构造需要 N 个字段」） |
| 字段类型 | 逐实参落位 | `E-TYPE-MISMATCH`（「字段 `x` 需要 …」） |
| 「重复字段」 | ❌ 语法上不存在（位置参数） | — |
| 「初始化完整性」 | 个数必须等于字段数（没有默认值、没有 `..`） | `E-CALL-ARITY` |
| `#[opaque]` 外部不可构造 | 设计 | ⬜ 属性被拒（07 §3.2） |
| 空 struct `struct Z {}` | `Z()` 构造？⚠️ 未测 | — |

#### 5.2.2 字段访问

| 情形 | 结果 | 证据 |
|---|---|---|
| `s.f`（`s: S`） | 字段类型 | `field_access_yields_field_type` |
| `(*p).f`（`p: *mut S`） | 字段类型 | `deref_then_field_works` |
| `p.f`（`p` 是指针） | ❌ `E-TYPE-MISMATCH`「不能直接透过指针访问字段」 | `field_through_pointer_needs_explicit_deref` |
| `x.f`（`x` 不是 struct） | ❌ `E-TYPE-MISMATCH`「这个类型没有字段」 | `field_on_non_struct_is_rejected` |
| 未知字段 | ❌ `E-FIELD-UNKNOWN` + 可用字段列表 | `unknown_field_lists_available_fields` |
| 嵌套 `o.inner.v` | ✅ | `nested_field_access` |

#### 5.2.3 枚举变体

| 情形 | 结果 | 证据 |
|---|---|---|
| `E::Unit`（无 payload） | ✅ 值 | `unit_variant_expression` |
| `E::Unit(1)` | ❌ `E-CALL-ARITY`「这个变体有字段，要写成…」/ 单元变体带括号被拒 | `unit_variant_used_with_parens_is_rejected` |
| `E::Busy(3)` | ✅ 构造 | `payload_variant_construction` |
| payload 类型/个数不符 | ❌ `E-TYPE-MISMATCH`/`E-CALL-ARITY` | `payload_variant_checks_field_type`/`_arity` |
| 未知变体 | ❌ `E-VARIANT-UNKNOWN` + 可用变体 | `unknown_variant_lists_available` |
| `E::A::B`（多于两段） | `resolve_variant` 只看前两段，多余段被忽略 | ⚠️ 未报错（OQ-33） |

### 5.3 `match` 的穷尽性算法（已实现，朴素版）

```text
check_match(scrutinee, arms):
  (1) 判别式须为 enum 或标量（整数/bool/char）；否则 E-TYPE-MISMATCH + 返回 None
  (2) enum 路径：variants = enum_def(scrutinee).variants；covered/has_wild 同下
      标量路径（第 256 轮）：无 variants；字面量模式必须带 `_`
      result_ty = expected（外部期望类型，让首分支字面量落位）
  (3) for arm in arms:
        Wild            -> has_wild = true; payload = []
        Variant{e,i,b}  -> 非枚举 scrutinee → E-TYPE-MISMATCH（枚举变体模式只能用于枚举）
                           若 e != scrutinee 类型 → mismatch（模式里的枚举）
                           covered[i] = true
                           绑定个数 != payload 个数 → E-CALL-ARITY
                           每个绑定 local 登记为 payload 字段类型（不可变）
        Lit{k,t,v}      -> 枚举 scrutinee → E-TYPE-MISMATCH（枚举里不能用字面量模式）
                           Int：无后缀落位 scrutinee 整数类型；有后缀须等于 scrutinee 类型
                                范围检查（负数：有符号下限 / 无符号报 E-LIT-RANGE）
                                位模式 v = value & mask（负数补码）
                           Bool：scrutinee 须 bool，v = 0/1
                           Char：scrutinee 须 char，v = 码位
        分支体 infer(body, result_ty or expected)
          result_ty 为 None → 采用本分支类型
          否则 → expect(本分支, result_ty, "match 分支的返回值")
  (4) if !has_wild:
        enum：missing 非空 → E-MATCH-NON-EXHAUSTIVE「没有覆盖：…」
        标量：E-MATCH-NON-EXHAUSTIVE「字面量模式必须带 `_ => ...` 兜底」
  (5) 返回 result_ty（可能 None）
```

实现：`check.rs:831-937`。

| 能力 | 状态 |
|---|---|
| 单元变体 / payload 变体模式 | ✅ |
| 通配 `_` | ✅ |
| payload 里再写 `_`（`E::A(_)`） | ✅（`bindings: Vec<Option<LocalId>>`） |
| 绑定类型检查 | ✅ `binding_has_the_payload_type` / `binding_type_is_checked_in_body` |
| 分支类型必须一致 | ✅ `arm_types_must_agree` |
| 穷尽性（缺变体报错） | ✅ `missing_variant_is_reported` |
| 通配使穷尽 | ✅ `match_with_wildcard_is_exhaustive` |
| **不可达分支警告** | ⬜ 没有（`W-UNREACHABLE-*` 不存在） |
| 字面量模式（整数/`bool`/`char`；第 256 轮） | ✅ `1i64`/`-1i64`/无后缀、`true`/`false`、`'a'`；必须 `_` 兜底；重复字面量不可达不报错（`match_literal_patterns_run_and_check`） |
| 嵌套模式（`E::A(E::B)`） | ⬜ 语法没有（`MatchPat` 只有 `Wild`/`Variant`+绑定/字面量） |
| 范围/元组/字符串/浮点模式、守卫、择一 | ⬜ 语法没有 |
| `match` 作语句（分支为 `()`） | ✅（`error_handling_style_works` 是表达式用法；语句用法靠 `()` 合一） |
| 判别式是整数/`bool`/`char` | ✅ 字面量模式（第 256 轮）；其它类型（`&str`/结构体/数组等）❌ `E-TYPE-MISMATCH` |

**为什么穷尽性是「覆盖数组」而不是决策树**：枚举模式只有「变体 + 绑定/通配」，每个模式恰好覆盖**一个**变体，所以穷尽性 = 「每个变体是否被某个模式覆盖」。第 256 轮的字面量模式**统一要求 `_` 兜底**（不尝试整数/char 穷尽；`bool` 也先要求 `_`），因此仍不需要决策树/有用性算法；重复字面量按不可达处理、不报错。一旦引入嵌套/区间/字符串模式或做可达性警告，必须换成**有用性（usefulness）算法**（Rust 的矩阵算法），否则会误判。

### 5.4 属性校验阶段（谁在什么时候拒）

```text
parser:  #[repr(C)]  → ast::Attr { name: "repr", args: [AttrArg{name:"C"}] }
                     → 只保证语法；参数形式支持 裸标识符/整数/位置字符串/key="值"/逗号多参数
resolve: check_attrs → 名字不在 KNOWN_ATTRS          → E-ATTR-UNKNOWN
                      → 名字在 UNSUPPORTED_ATTRS     → E-ATTR-UNSUPPORTED
                      → 返回 internal 标记
         repr_align  → static/struct/enum 上的 repr：
                        [align] 且 N 是 2 的幂且 1..=4096 → 接受
                        否则（N 非法）                     → E-ATTR-VALUE
                        非单参数 / 其它不合法位置          → E-ATTR-UNSUPPORTED
```

| 属性 | 校验点 | 诊断 |
|---|---|---|
| `entry`/`naked`/`panic_handler`/`used`/`no_mangle`/`link_section`/`no_alloc` | resolve 名字表 | 无（接受） |
| `interrupt(N)` | resolve 解析 `N`（**非数字则静默 `None`**） | ⚠️ 无诊断（OQ-34） |
| `domain(user)` / `domain(kernel)` | resolve 读 args 里有没有 `user` | 无（未知域值静默当 kernel）⚠️ |
| `unsafe(reason="…")` | resolve 接受名字；字符串参数**已支持** | 无（审计用） |
| `internal` | resolve 记录 | 无（跨包不强制，07 章 §3.2） |
| `override` | resolve 查库索引 | `E-OVERRIDE-NO-BASE`/`E-SHADOW-WITHOUT-OVERRIDE` |
| `repr(C)`（struct/enum）/`repr(packed)`（struct）/`repr(align(N))`（三处） | `check_attrs` + `repr_align` | `E-ATTR-VALUE`/`E-ATTR-UNSUPPORTED` |
| 其余 8 个真正未实现项 | resolve | `E-ATTR-UNSUPPORTED` |
| 拼错 | resolve | `E-ATTR-UNKNOWN` |

**契约（未实现属性的处理方式）**：**接受即静默错值**（P0）。所以统一报
`E-ATTR-UNSUPPORTED`，help 写「接受但不生效等于静默错值；实现前请去掉它」。
新增属性必须先加进 `KNOWN_ATTRS`，**并且**要么实现、要么进 `UNSUPPORTED_ATTRS`；
两处都不进 → `E-ATTR-UNKNOWN`（拼错保护）。

### 5.5 控制流检查

| 构造 | 规则 | 诊断 |
|---|---|---|
| `break` / `continue` | v1 **无标签、无 break 值**；循环外使用由降级报 | `E-UNSUPPORTED`「`break` 不在循环里」（lower） |
| `loop {}` 的类型 | **`()`**（作为语句）；不是表达式，不能作值 | 语法上 `loop` 只在语句位置 |
| `loop` 的返回值（`break v`） | ⬜ 不支持（D22 要求标签，19 章 OQ-09） | — |
| 块尾表达式 | `HirBlock.tail`；类型检查**只 infer，不与返回类型比对、不检查是否被丢弃** | 无（缺口，见下） |
| `fn f() i64 { 1 }` | ❌ `E-MISSING-RETURN`（**块尾值不算返回值**） | `missing_return_is_reported` |
| `fn f() { g() }`（`g` 有返回值） | ⚠️ **静默丢弃、不报 `E-UNUSED-RESULT`**（同一调用作语句会报；作块尾不报） | 遗留缺口（22 章 GAP-04/08） |
| `fn f() ! { loop {} }` | ✅ 不需要 return | `never_function_needs_no_return` |
| `fn f() { }`（返回 `()`） | ✅ | — |
| `return` 在 `while`/`loop`/`unsafe` 里 | ✅ 都算「有 return」（`block_returns` 递归这三种） | 测试 I-02 |
| `return` 在 `if` 里 | ⚠️ **不算**：`block_returns` **不递归 `If`** → `fn f() i64 { if c { return 1 } }` 会报 `E-MISSING-RETURN` | ⚠️ G-08-5 |
| `if` 作为表达式（`let x = if …`） | ❌ 语法上 `if` 只在语句位置 | — |
| `else if` 链 | ✅（`otherwise: Option<Box<HirStmt>>`） | — |

**块尾值规则（写清，2026-12-14 实测）**：

1. **规范**：块尾表达式的类型必须是 `()` 或 `!`；否则它被丢弃 = 应报 `E-UNUSED-RESULT`。
2. **现状**：`check_block` 只 `infer` 块尾，不比对、不报；`fn f() { g() }`（`g: fn() i64`）
   `--check` **退出码 0**（静默丢值）。
3. 只有 `HirStmt::Semi` 里的**调用**会报 `E-UNUSED-RESULT`；非调用表达式语句不报。
4. 结论：**"有返回值必须被使用"这条规则只覆盖语句位置，块尾是已知缺口**——
   见 22 章 GAP-04/08（失败模型一致性/遗留项）与 GAP-06（被丢弃值的析构语义）。

> **`block_returns` 的保守性**是**已知取舍**：它只看「顶层语句里有没有 `Return`」，
> 加上 while/loop/unsafe 的递归。所以「所有分支都 return」的写法仍会报 `E-MISSING-RETURN`，
> 用户必须写 `return` 或改成 `()`。这不算错值，但**体验问题**（OQ-35）。

### 5.6 警告通道（`W-UNUSED-VARIABLE`）

| 项 | 规则 | 证据 |
|---|---|---|
| 范围 | `let` 绑定 + **函数参数** | `resolve.rs:524-527` 参数也进 `declared` |
| 判定 | 从未被**读取**（只写不读也算未使用） | `read_locals` 只在 `resolve_path`（读）与… 只读路径插入 |
| 豁免 | `let _ = …`（`Pat::Wild` 不进 `declared`）；`_x` 开头（约定「故意不用」） | `_`/`_unused` 测试 |
| 通道 | `ResolveResult.warnings`（**独立于 `diags`**） | `resolve.rs:87` |
| 打印时机 | **所有语义检查都通过之后**（有错时不打警告） | `main.rs:748-754` |
| 退出码 | **不影响** | 同上 |
| JSON 模式 | 一次编译只输出**一个**对象（警告与错误不混） | `report` 的 `!diags.is_empty()` |
| 提升为错误 | ❌ 没有 `-D warnings` | — |

**为什么单独一条通道**：把警告塞进 `diags` 会让 `has_errors()`、退出码、JSON 对象数全部被污染。
这是 L2.5 明确修的坑（AGENTS「警告单独一条通道，不塞进 `diags`、不影响退出码」）。

### 5.7 常量求值（const eval）

#### 5.7.1 设计原则（**无规范求值器；缺口 = 22 章 GAP-05**）

| 规则 | 设计 |
|---|---|
| 语法 | `const NAME: Type = expr` |
| 求值时机 | **编译期**（MIR 上/之前），有 fuel 限制（防死循环） |
| 类型范围 | 整数/浮点/布尔/字符/字符串/数组/结构体/枚举等**值类型** |
| 禁止 | 函数值、闭包、裸指针、堆对象 |
| 用途 | 数组长度、位布局、页表常量 |
| `const fn` | 受限：无 I/O、无分配、无 `panic` 之外的副作用 |
| 可变性 | 不可变、不可赋值、不可取可变地址 |

#### 5.7.2 现状

| 项 | 状态 | 证据 |
|---|---|---|
| `const` 声明 | ✅ 解析 + 进 HIR（`HirConst{ty, value}`） | `const_declaration`（parser）、`const_is_usable`（resolve 只验证变成 `Const(id)`） |
| const 初值类型检查 | ✅ `check()` 末尾 `infer(value, Some(ty))` + `expect` | `check.rs` |
| **在表达式里读 const** | ✅ **R5/R6（2026-12-19）**：标量（整数/浮点/`bool`/`char`）、数组/结构体**任意嵌套**与**枚举**（unit/带载荷/嵌套枚举/Option·Result；`Rvalue::Aggregate([tag, payload…])`，与直接构造同 MIR）；内层聚合/枚举降成临时局部再组装外层 `Aggregate`；直接索引/字段/传参/返回/`static` 初值/`match` 常量·静态均可用；指针/含指针聚合/元组读仍 `E-UNSUPPORTED`；库常量 `LibConst` 仍无类型（等库签名） | `check.rs` `Checker::const_tys` + `infer_inner` 的 `Const` 分支；`lower.rs` `lower_const`/`const_value_rvalue`/`const_field_operand`/`eval_const_enum_variant`；`crates/lanc/tests/const_static.rs`、`const_nested_read.rs`、`const_enum.rs` |
| 降级 const | ✅ 同上：标量 → `Rvalue::Const`；单层聚合 → `Rvalue::Aggregate`（字段为常量操作数） | 同上 |
| `static`/`static mut` 初值 | ✅ **聚合初始化 + 类型检查**：数组字面量、`[v; N]`、结构体构造 `S(..)`、嵌套、`const` 引用、零值；`check()` 现按声明类型检查 `static` 初值（此前 `static X: i64 = true` 能过 `--check`） | `check.rs`；`l-mir/mir.rs` `GlobalInit`（`Zero/Int/Bool/Char/Float/Aggregate`）；`lower.rs::eval_const_expr`；`l-codegen-llvm/emit.rs::global_init_text` |
| 编译期求值/fuel | 🟡 有限求值器：字面量、`const` 引用、数组字面量、`[v; N]`、结构体构造（可嵌套）；**R1（2026-12-19）**：整数 `+ - * / % & | ^ << >>` 与比较、`bool` 短路 `&&`/`||`/`!`/`==`、`char` 比较、整数一元 `-`（按位宽回绕）；溢出/除零/`MIN÷-1`/移位越界报 `E-UNSUPPORTED`；**R2（2026-12-19）**：浮点 `+ - * / %`/比较（f32 按 f32、f64 按 f64；NaN/±inf/`-0.0` IEEE）与一元负号、`as` 转换（int↔int、int→float、float↔float、float→int 截断；NaN/无穷/越界报错；bool/char→int；0→指针）；**R5（2026-12-19）**：嵌套聚合 `const` 读（标量/数组/结构体递归降级）；**R6（2026-12-19）**：枚举值初值（unit/带载荷/嵌套枚举/Option·Result；`GlobalInit::Aggregate([Int(tag), payload…])`；含枚举数组/结构体；枚举 LLVM 类型与布局对齐修复）；**R7（2026-12-19）**：编译期断言 `const _: () = assert(cond)`（`const _` 匿名可重复、不进名字表；`assert` 在常量求值里判定，假 → `E-ASSERT-FAILED`）；**R8（2026-12-19）**：布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`（BI-12/13/14；只走 `layout_of`/`field_by_name`；`const`/`static`/`assert`/表达式可用）；**R9（2026-12-19）**：布局内建进**数组长度/长度上下文**（`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]`、`[u8; N+1]`；resolve 按需填目标/刷新布局，前向引用可用；自引用/循环 → `E-UNSUPPORTED`「无法确定」；寄存器布局偏移断言）；**R10（2026-12-19）**：内建泛型实例（`Option`/`Result`/`Vec`）布局进长度上下文（`Option<After>` 前向、`Option<[After;2]>`、`Option<Vec<u8>>`、`Option<Option<i64>>`）、枚举载荷长度、重复次数、`const` 前向均可用（内建泛型实例纳入 refresh；GAP-28 审计见 R10 证据；位域 OQ-U-05、const 泛型 OQ-U-06 待设计）；**R11/R12（2026-12-19）**：`const fn` 最小可用 + 循环/赋值（`let`/`let mut`/局部赋值/`return`/`if`/`while`/`for 整数范围`/`loop`/`break`/`continue`/`assert` + 嵌套/多级调用 + 读 const；非 const 调用/递归/for-each/字段·下标赋值显式报错；调用 fuel=1024、循环迭代 fuel=4096、嵌套≤32；运行期仍普通函数；数组长度位置未接）；**仍无**：字符串/非零指针初值、`const fn` 进数组长度/递归/for-each、位域/const 泛型 | 上述；`docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`、`gl-11a-const-nested-read-2026-12-19.md`、`gl-11a-const-enum-2026-12-19.md`、`gl-11a-const-assert-2026-12-19.md`、`gl-11a-layout-builtins-2026-12-19.md`、`gl-11a-layout-in-length-2026-12-19.md`、`gl-11a-const-fn-2026-12-19.md`、`gl-11a-const-fn-loops-2026-12-19.md` |
| const 作数组长度 | ✅ 部分（R3/R4，2026-12-19）：`[T; N]` 与 `[v; N]` 的 N 为**常量表达式**（R3：整数字面量/顶层 `const` 名；R4：任意常量表达式 `N+1`/`1<<4`/`(N+1)*2`/`(B as usize)+2`/`(N as i64)+1i64`）；resolve 阶段先类型推断再按共享整数语义求值并写 `u64` → 布局/MIR/codegen 零改动；无后缀整数在长度上下文默认 i64、二元从已知整数侧传播；未定义→`E-RESOLVE-UNDEFINED`、非整数/负值/混合类型→`E-TYPE-MISMATCH`、溢出/除零/移位/循环/比较·逻辑·浮点·调用→`E-UNSUPPORTED`；**比较/逻辑/浮点常量求值暂不支持**；const 泛型未做 | `parser.rs`（`Box<Expr>`）、`resolve.rs::resolve_const_len_expr`/`infer_len_expr_ty`/`eval_len_value`、`l-types/const_eval.rs`、`tests/const_array_len.rs`、`tests/const_len_expr.rs` |
| `const fn` | 🟡 **R11/R12（2026-12-19）** | `const fn` 语法（`const` 后紧跟 `fn`）；常量求值器展开：`let`/`let mut` + **局部赋值**（`=`/`+=` 等；字段/下标/解引用赋值拒绝）+ `return` + `if`/`else` + **`while`/`for 整数范围`/`loop`** + **`break`/`continue`** + `assert(cond)` 语句 + 嵌套/多级调用 + 读 `const`；`const`/`static` 初值、`const _: () = assert(...)` 可用；运行期仍是普通函数；**边界**：非 `const fn` 调用 → `E-UNSUPPORTED`「函数调用不是常量」；递归显式拒绝；`for-each`/`unsafe`/`unchecked` 常量求值显式 `E-UNSUPPORTED`（运行期不受限）；调用 fuel=1024、**循环迭代 fuel=4096**、嵌套≤32；**`const fn` 结果暂不能用于数组长度/重复次数**（resolve 层未接）；证据 `docs/l9.5/gl-11a-const-fn-2026-12-19.md`、`gl-11a-const-fn-loops-2026-12-19.md` |
| 常量折叠 | ❌ 无（聚合常量读由常量求值器展开；非聚合 `ConstValue` 仍来自字面量） | — |

**结论（GL-11a 首刀 + R1 + R2 + R3 + R4 + R5 + R6 + R7 + R8 + R9 + R10 + R11 + R12，2026-12-19）**：`const` 已可在表达式里读取（标量/数组/结构体/**枚举**，R5 起任意嵌套），`static` 初值支持数组/结构体/嵌套聚合与 `const` 引用并有类型检查；**R1 起整数/bool/char 的算术/位运算/移位/比较/逻辑/一元 `-` 常量运算可用**（`docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`）；**R2 起浮点常量运算/比较/一元负号与 `as` 常量转换可用**（`docs/l9.5/gl-11a-const-eval-float-cast-2026-12-19.md`）；**R3 起 `const` 可作数组长度 `[T; N]` 与重复次数 `[v; N]`**（顶层 const 名；`docs/l9.5/gl-11a-const-array-len-2026-12-19.md`）；**R4 起长度/次数位置接受任意常量表达式**（`docs/l9.5/gl-11a-const-len-expr-2026-12-19.md`）；**R5 起嵌套聚合 `const` 读可用**（`docs/l9.5/gl-11a-const-nested-read-2026-12-19.md`）；**R6 起枚举值 `const`/`static` 初值与读取可用**（`docs/l9.5/gl-11a-const-enum-2026-12-19.md`）；**R7 起编译期断言 `const _: () = assert(cond)` 可用**（`docs/l9.5/gl-11a-const-assert-2026-12-19.md`；条件为假报 `E-ASSERT-FAILED`，诊断码 100）；**R8 起布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)` 可用**（`docs/l9.5/gl-11a-layout-builtins-2026-12-19.md`；BI-12/13/14；`assert(size_of::<S>() == 16)` 目标形态可用）；**R9 起布局内建进数组长度/长度上下文**（`docs/l9.5/gl-11a-layout-in-length-2026-12-19.md`；`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]`；resolve 按需填目标/刷新布局，前向引用可用，自引用/循环报 `E-UNSUPPORTED`「无法确定」；寄存器布局偏移断言）；**R10 起内建泛型实例（`Option`/`Result`/`Vec`）/枚举载荷/重复次数/`const` 前向也进长度上下文**（`docs/l9.5/gl-11a-layout-generic-2026-12-19.md`；内建泛型实例与用户名义类型一起 refresh）。**R11 起 `const fn` 最小可用**（`docs/l9.5/gl-11a-const-fn-2026-12-19.md`：`let`/`return`/`if`/`assert` + 嵌套调用 + 读 const；非 const 调用/递归/循环/赋值显式报错；fuel=1024、嵌套≤32；运行期仍普通函数；数组长度位置未接）。**R12 起 `const fn` 循环/赋值可用**（`docs/l9.5/gl-11a-const-fn-loops-2026-12-19.md`：`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`、循环内 `assert`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝）。仍缺：位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 的长度位置/for-each/递归/unsafe、长度位置的比较/逻辑/浮点常量求值、字符串/非零指针静态初值；`LibConst` 等库签名（GAP-05）。**主线继续项见 evidence §6.2，不写待修清单**；GAP-28 未关闭。**本章的 const 求值器范围/诊断以本表和 evidence 为准**。

#### 5.7.3 要补的最小实现（照这个顺序）

> **2026-12-19 GL-11a 首刀 + R1 + R2 + R3 + R4**：第 1 步（`check` 查 `hir.consts[id].ty`）已落地；第 2 步已落地为**标量 + 数组/结构体任意嵌套 + 枚举**（`Rvalue::Const`/`Rvalue::Aggregate`，配合 `static` 聚合/枚举初始化；R5 起嵌套聚合读递归降级；R6 起枚举 `Aggregate([tag, payload…])` 与枚举全局初值）+ **R1 常量运算**（整数/bool/char；`gl-11a-const-eval-ops-2026-12-19.md`）+ **R2 浮点常量运算/`as` 转换**（`gl-11a-const-eval-float-cast-2026-12-19.md`）；第 3 步（数组长度用 `const`）**R3/R4 已落地**为顶层 const 名 + 任意常量表达式（`gl-11a-const-array-len-2026-12-19.md`、`gl-11a-const-len-expr-2026-12-19.md`；比较/逻辑/浮点常量求值未做）；第 4 步（`const fn`/fuel/常量折叠）未做；**R7 起** `const _: () = assert(cond)` 编译期断言可用（`const _` 匿名常量 + `assert` 在常量求值里判定，假 → `E-ASSERT-FAILED`）；**R8 起**布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)` 可用（BI-12/13/14；`assert(size_of::<S>() == 16)` 目标形态可写）；**R9 起**布局内建进**数组长度/长度上下文**（`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]`；resolve 按需填目标/刷新布局，前向引用可用；自引用/循环报 `E-UNSUPPORTED`「无法确定」；寄存器布局偏移断言）；**R10 起**内建泛型实例（`Option`/`Result`/`Vec`）/枚举载荷/重复次数/`const` 前向也进长度上下文（内建泛型实例纳入 refresh）；**R11 起** `const fn` 最小可用（`let`/`return`/`if`/`assert` + 嵌套/多级调用 + 读 const；非 const 调用/递归显式报错；fuel=1024、嵌套≤32；运行期仍普通函数）；**R12 起** `const fn` 循环/赋值（`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`、循环内 `assert`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝；数组长度位置未接）。

```text
1. check：Const(id) -> hir.consts[id].ty（一行）；LibConst 仍 None（要库签名）
2. lower：Const(id) -> 内联它的值（ConstValue），或先降到临时局部
   - 只允许「标量字面量初值」起步（与 static 的 GlobalInit 对齐：Zero/Int/Bool）
3. 数组长度：允许 `[T; CONST]`（R3 2026-12-19 顶层 const 名；R4 2026-12-19 任意常量表达式；比较/逻辑/浮点常量求值未做）
4. 再谈 const fn / fuel / 常量折叠
```

### 5.8 语义边界（三分类，HIR 视角）

| 构造 | 【报错】 | 【有定义】 | 【错值】风险 | 备注 |
|---|---|---|---|---|
| 落位 | 超范围 | 落位成功 | 截断（已修） | P0-10 |
| **`let` 无初值** | 规范要求必须有初值（03 章）；**实现接受 `let x: T` 且读它不报错** | — | **读出未初始化值（静默垃圾值）** | 22 章 GAP-04 |
| 赋值 | 不可变/非 place | 写入 | 写错 place（P0-03，已修） | |
| 调用 | arity/类型 | 调用 | 参数顺序错（位置参数，无法检测） | 设计取舍 |
| 字段 | 未知字段 | 读/写 | 偏移错（单一布局源） | |
| 下标 | 非数组/非整数 | 越界 panic（09/11） | — | |
| `match` | 不穷尽/未知变体 | 分派 | 漏分支（已拦） | |
| `as` | 非法格 → `E-CAST-INVALID`（P0-20 已修） | 各格语义 | — | 06 章 §3.6 |
| `const` 读取 | 无类型（`E-INFER-AMBIGUOUS`）/不可降级（`E-UNSUPPORTED`） | — | — | G-08-2/G-08-4；22 章 GAP-05 |
| 块尾值 | **不检查**：非 `()` 块尾值静默丢弃 | — | 返回值被丢 | 22 章 GAP-04/08（§5.5） |
| `static mut` | 未包 `unsafe` | 取地址 | 直接当值用（`COUNTER = 1`）→ 报错 | 显式报错而非错值 |
| 未使用变量 | — | — | — | 只有警告 |
| 属性 | 未知/未实现/参数非法 | 已实现属性 | 静默忽略（已拦） | P0-07 |
| `unsafe` 块 | 域限制仍在 | 类型/借用照常 | 以为 `unsafe` 关检查 | C8-4 |

---

## 6. 实现落点

### 6.1 `crates/l-hir/src/hir.rs`（数据结构；行号为本校准日快照，定位以符号名为准）

| 项 | 位置 | 说明 |
|---|---|---|
| `LocalId`/`FnId`/`ConstId` | — | `u32` newtype；`u32::MAX` 是错误占位 |
| `Hir` | — | `fns`/`consts`/`statics` |
| `HirStatic` | — | 含 `used`/`align` |
| `HirFormatPart` | — | `Lit`/`Named(LocalId)`/`Interp(HirExpr)` |
| `HirFn` | — | `attrs: Vec<String>`（名字列表）+ 派生的 bool |
| `HirParam` | — | `{name, ty, local}` |
| `HirConst` | — | `{name, ty, value, internal}` |
| `HirBlock` | — | `{stmts, tail}` |
| `HirStmt` | — | 本章细列 **10 个变体 + `Error`**；源码已新增 `AssignOp`/`For`/`ForEach`/`Unchecked` |
| `HirExpr` | — | `{kind, ty: Option<TyId>, span}` |
| `HirExprKind` | — | 本章细列 **22 个变体 + `Error`**；源码已新增 `MethodCall`/`FnRef`/`Closure`/`Try`/`PreludeVariant`/`SliceFromArray` 等 |
| `Callee` | — | 本章 4 个 + 内建族（`Atomic`/`Alloc`/`Drop`/`Fence`/`Format`/`Print`/`Volatile` 等） |
| `HirArm`/`HirArmPat` | — | `Wild`/`Variant{enum_ty,index,bindings}` |
| `LibraryIndex` trait / `MansLibraries` / `NoLibraries` / `FakeLibraries` | — | 库索引接口与实现（07 章） |

### 6.2 `crates/l-hir/src/check.rs`（类型检查；行号为本校准日快照）

| 项 | 位置 | 说明 |
|---|---|---|
| `check(hir, types)` | — | 先收函数签名，再检查函数体与常量 |
| `Checker` 状态 | — | `locals`/`muts`/`fn_sigs`/`current_ret`/`unsafe_depth`/`in_user_domain` |
| `check_fn` | — | 参数登记 → body → 缺 return 检查 |
| `check_block` | — | 语句 + 块尾 infer（**不检查块尾是否被丢弃**，§5.5） |
| `check_stmt` | — | `Let`/`Assign`/`Semi`/`Unsafe`/`If`/`While`/`Loop`/`Return`/`Break`/`Continue` |
| `infer` | — | 包装层：保证写回 `expr.ty` |
| `infer_inner` | — | 本章表列的 **22 个** `HirExprKind` 分支（源码更多） |
| `binary` | — | 5 组二元规则 |
| `cast_allowed` | — | P0-20：`as` 白名单 → `E-CAST-INVALID` |
| `forbid_cap_copy` | — | `E-CAP-COPY`：`let`/赋值/返回/闭包捕获 |
| `drop(v)` 内建检查 | — | `E-DROP-COPY`/`E-DROP-REF`/`E-DROP-CAP` |
| `expect`/`mismatch` | — | `!` 可当任何类型（`Never` 短路） |
| `variant_payload` | — | 变体 payload 字段类型 |
| `type_name` | — | 诊断用类型打印（`TyData` 全覆盖） |
| `check_literal_range` | — | 落位范围 + 两种 help |
| `default_int` | — | `i32` |
| `scalar_from_suffix` | — | 14 个后缀（未知 → `i64` ⚠️） |
| `float_from_suffix` | — | `f32`/其余 `f64` |
| `place_mutability` | — | 三值：`Yes`/`No(reason)`/`NotAPlace` |
| `block_returns` | — | 只看顶层 `return` + while/loop/unsafe 递归 |

> **move/借用检查不在本 crate**：`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` 在 `crates/l-borrow/src/move_check.rs`
> （MIR 之后、codegen 之前，见 09/10 章）；隐式 Drop 的 MIR `Statement::Drop` 由 `l-mir` 生成。

**`Checker` 的状态表（读源码前先看这张）**：

| 字段 | 类型 | 作用域 | 说明 |
|---|---|---|---|
| `types` | `&mut TypeTable` | 全局 | 造复合 `TyId`（intern） |
| `diags` | `Vec<Diagnostic>` | 全局 | 错误 |
| `locals` | `HashMap<LocalId, TyId>` | **每函数清空** | 局部/参数/模式绑定类型 |
| `muts` | `HashMap<LocalId, bool>` | 每函数清空 | 是否 `let mut` |
| `fn_sigs` | `Vec<(Vec<TyId>, TyId)>` | 全局 | 所有函数签名（按 `FnId` 索引） |
| `fn_rets` | `Vec<TyId>` | 全局 | 返回类型表（与 `fn_sigs` 平行；⚠️ 冗余） |
| `current_ret` | `TyId` | 每函数 | 当前返回类型 |
| `unsafe_depth` | `u32` | 每函数 | 只影响域检查 |
| `in_user_domain` | `bool` | 每函数 | `#[domain(user)]` |

> ⚠️ `fn_rets` 与 `fn_sigs` 信息重复（`fn_sigs[i].1 == fn_rets[i]`），且 `fn_rets` 似乎没有读者。
> 属可清理项（OQ-36）。

### 6.3 调用链（一次 `lanc` 里 HIR 相关的全部步骤）

```text
main.rs
  parse(&src)                        -> Program
  load_libraries(...)                -> .mans items + MansLibraries 索引（07 章）
  resolve_with_libs(...)             -> ResolveResult{hir,types,diags,warnings}（07 章）
  check(&mut hir.hir, &mut hir.types)-> Vec<Diagnostic>          ← 本章
  lower_with(&hir.hir, &mut hir.types, debug) -> Mir             （09 章）
  verify(mir) / borrow check / move check / dce / verify(mir)
  emit_module_opts(...)              -> LLVM IR                  （12 章）
```

**本章的缺口（以 22 章为准）**：GAP-04/08（未初始化/部分 move/块尾与规范一致性；原 GAP-01 的安全子集 5 类已关闭）、
GAP-04（未初始化/部分 move）、GAP-05（const/泛型/trait 规则）、GAP-06（Drop 全语义）。

**HIR 的读者清单**（加字段时要同步的地方）：

| 读者 | 读了什么 | 文件 |
|---|---|---|
| `l-mir::lower` | 几乎全部（`ty`/`kind`/`attrs`/`statics`） | `crates/l-mir/src/lower.rs` |
| `lanc::audit` | `HirStmt::Unsafe` 计数 + `attrs` 里的 `unsafe` | `crates/lanc/src/audit.rs` |
| `lanc::lsp` | 诊断（不读 HIR 结构，只用 spans） | `crates/lanc/src/lsp.rs` |
| 测试 | 结构断言（`HirStmt`/`HirExprKind` 匹配） | `crates/l-hir/tests/*` |

---

## 7. 测试与验收

### 7.1 `crates/l-hir/tests/type_check.rs`

| 测试 | 锁住什么 |
|---|---|
| `integer_literal_lands_on_the_declared_type` | 落位 |
| `literal_out_of_range_is_rejected` | `E-LIT-RANGE` |
| `literal_without_context_defaults_to_i32` | 默认 `i32` |
| `arithmetic_requires_same_type` / `arithmetic_result_type` | 二元类型 |
| `comparison_yields_bool` | 比较 → `bool` |
| `condition_must_be_bool` | `if`/`while` 条件 |
| `logical_ops_require_bool` | 历史测试名；`&&` / `\|\|` 已接通（P0-11，`binary::And/Or` 可达） |
| `address_of_yields_reference` / `deref_yields_the_pointee` / `deref_of_non_pointer_is_rejected` | 引用/解引用 |
| `call_checks_arity` / `call_checks_argument_types` | 调用 |
| `return_type_is_checked` / `missing_return_is_reported` / `never_function_needs_no_return` | 返回 |
| `unused_call_result_is_reported` | `E-UNUSED-RESULT` |
| `cast_changes_the_type` | `as` |
| `every_expression_has_a_type_when_check_succeeds` | **不变量 1** |
| `library_slice_typechecks` | 垂直切片 |

### 7.2 `crates/l-hir/tests/assign.rs`（10 条）

| 测试 | 锁住什么 |
|---|---|
| `assign_to_mut_local` / `assign_to_immutable_local_is_rejected` | `let mut` |
| `assign_checks_type` / `right_hand_literal_lands_on_left_type` | 赋值类型 |
| `assign_through_mut_pointer` / `assign_through_const_pointer_is_rejected` | `*mut`/`*const` |
| `assign_to_struct_field_through_pointer` | `(*p).f = v`（P0-03 回归） |
| `assign_to_field_of_immutable_value_is_rejected` / `assign_to_field_of_mut_local` | 字段继承可变性 |
| `assigning_to_a_call_is_not_a_place` | `E-NOT-A-PLACE` |
| `mmio_write_sequence_typechecks` | MMIO 写法端到端 |

### 7.3 `crates/l-hir/tests/fields.rs` / `structs.rs` / `enums.rs`

| 测试 | 锁住什么 |
|---|---|
| `struct_construction_typechecks` / `..._checks_arity` / `..._checks_field_types` | 构造 |
| `field_access_yields_field_type` / `unknown_field_lists_available_fields` | 字段访问 |
| `field_through_pointer_needs_explicit_deref` / `deref_then_field_works` | 无隐式解引用 |
| `field_on_non_struct_is_rejected` / `nested_field_access` / `mmio_style_struct_works` | 边界 |
| `struct_declaration_becomes_a_type` / `struct_can_be_used_as_parameter_type` / `..._as_return_type` | 名义类型 |
| `struct_layout_is_available` / `fields_have_offsets` / `nested_struct_field` | 布局可查 |
| `unknown_type_is_reported` / `duplicate_struct_is_reported` | 诊断 |
| `enum_declaration_becomes_a_type` / `enum_can_be_used_as_parameter_and_return_type` | enum 类型 |
| `enum_layout_is_computed` / `enum_with_wide_payload_aligns_up` / `enum_as_struct_field` | enum 布局 |
| `duplicate_enum_is_reported` / `enum_and_struct_share_the_type_namespace` / `unknown_enum_payload_type_is_reported` | 诊断 |

### 7.4 `crates/l-hir/tests/match_expr.rs`（16 条）

| 测试 | 锁住什么 |
|---|---|
| `unit_variant_expression` / `payload_variant_construction` | 变体构造 |
| `payload_variant_checks_field_type` / `payload_variant_checks_arity` / `unit_variant_used_with_parens_is_rejected` | 构造检查 |
| `unknown_variant_lists_available` | `E-VARIANT-UNKNOWN` |
| `match_covers_all_variants` / `match_with_wildcard_is_exhaustive` / `missing_variant_is_reported` | 穷尽性 |
| `binding_has_the_payload_type` / `binding_type_is_checked_in_body` / `wildcard_binding_in_pattern` | 绑定 |
| `arm_types_must_agree` / `matching_a_non_enum_is_rejected` / `binding_arity_must_match_payload` | 分支规则 |
| `error_handling_style_works` | 端到端风格（`describe(Error) u32`） |

### 7.5 `crates/l-hir/tests/capability.rs` / `domain.rs` / `visibility.rs`

见 07 章 §7.2（`#[internal]`/`#[override]`/属性契约）与本表：

| 测试 | 锁住什么 |
|---|---|
| `cap_type_is_recognized` / `cap_is_not_copy` / `constructing_a_cap_is_rejected` / `cap_forge_help_explains_where_they_come_from` / `cap_works_in_signature_end_to_end` | `Cap` |
| `other_generics_are_rejected_for_now` | `Vec<T>` 之类不可解析 |
| `kernel_domain_may_deref_raw_pointers` / `kernel_domain_may_use_asm` | kernel 域 |
| `user_domain_cannot_deref_raw_pointers` / `user_domain_cannot_use_asm` / `user_domain_may_use_references` | user 域 |
| `kernel_attribute_is_explicit_and_allowed` / `user_domain_violation_explains_alternatives` | 域属性 |

### 7.6 CLI 级（`crates/lanc/tests/checks.rs`，节选）

| 测试 | 锁住什么 |
|---|---|
| 浮点字面量/运算/转换一组 | `f64` 默认、`f32` 后缀、四则、比较、`as` 双向 |
| `float_to_int_nan_traps_instead_of_being_ub` | **QEMU 实跑**：NaN → panic（`IP`） |
| 未使用变量 4 条 | `unused_local_is_warned_but_not_fatal`（警告且退出码 0）、`underscore_pattern_suppresses_the_unused_warning`、`unused_parameter_is_warned`、`underscore_parameter_is_exempt`（**「只写不读」已实现但没有专门测试**，见 T-08-11） |
| `mans_library_is_visible_without_import` | `.mans` 裸名字调用（QEMU `C`） |
| `float_to_signed_integer_uses_fptosi` / `negative_float_casts_to_signed_integer` | P0-19：浮点→有符号整数用 `fptosi` |
| P0-20 组（`cast_allowed` 负例） | 非法 `as` 格 → `E-CAST-INVALID`（`struct as`/`Cap as`/`() as i8` 等） |
| `cap_copy_let/assign/return` 等 | `Cap` 复制 → `E-CAP-COPY`（P0-21 已修） |
| `crates/lanc/tests/drop_frontend.rs`（9 条） | `drop(v)`/`E-DROP-COPY`/`E-DROP-REF`/`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`/move 后可用新局部 |
| `l-borrow/src/move_check.rs` 单元测试 | move 状态机（`use_after_move`/`double_drop` 构造函数） |
| MIR DCE / 借用 / 域 / 属性一组 | 见 09/10 章 |

### 7.7 应当补的测试（⬜）

| # | 测试 | 期望 | 优先级/状态 |
|---|---|---|---|
| T-08-1 | `const_is_usable_in_expression` | `const N: i64 = 1` + `let a = N` / `N + 1` 通过（`+` 需 panic handler）；**2026-12-19 GL-11a 首刀 + R1 + R2 + R3 已落地**（常量读 `tests/const_static.rs`；整数/bool/char 常量运算 `tests/const_eval_ops.rs`；浮点常量运算/`as` 转换 `tests/const_eval_float_cast.rs`；数组长度/重复次数 `tests/const_array_len.rs`；长度表达式 `tests/const_len_expr.rs`；嵌套聚合读 `tests/const_nested_read.rs`；枚举常量/静态 `tests/const_enum.rs`；编译期断言 `tests/const_assert.rs`；布局内建 `tests/layout_builtins.rs`；布局内建进数组长度/前向引用/寄存器布局 `tests/layout_in_len.rs`；内建泛型/枚举载荷/重复/const 前向 `tests/layout_generic_len.rs`）；比较·逻辑常量求值仍缺 | P0（22 章 GAP-05，🟡 部分） |
| T-08-2 | `array_len_accepts_const` | `[u8; N]`（`N` 是 const） | P1 |
| T-08-3 | `return_inside_if_is_recognized` | `fn f(c: bool) i64 { if c { return 1 } return 2 }` 不报 `E-MISSING-RETURN` | P1 |
| T-08-4 | `library_call_has_a_type` | `use` 导入的函数调用有返回类型（`Callee::Lib` 路径现在 `None`） | P1 |
| T-08-5 | `unary_neg_on_bool_is_rejected` | `-true` 必须报错（现在 `None` 不报） | P1 |
| T-08-6 | `match_unreachable_arm_warns` | `_` 之后的分支 → 警告 | P2 |
| T-08-7 | `interrupt_bad_arg_is_rejected` | `#[interrupt(foo)]` 报错（现在静默忽略） | P2 |
| T-08-8 | `domain_bad_value_is_rejected` | `#[domain(foo)]` 报错 | P2 |
| T-08-9 | `format_misuse_has_type_check` | `Format` 当参数/返回值时的诊断 | P2（依赖 L8） |
| T-08-10 | `const_fuel_limit` | 常量求值死循环必须终止 | 🟡 **R11/R12**：`const fn` 调用预算 fuel=1024 + 嵌套≤32 + **循环迭代 fuel=4096**（`while`/`for`/`loop` 每轮扣 1；用尽显式报错）；递归显式拒绝；`for-each` 不支持（显式报错）；数组长度/重复次数尚未接 const fn；后续轮补长度位置与 for-each |
| T-08-11 | `write_only_binding_warns` | `let mut a = 1; a = 2` 未读 → `W-UNUSED-VARIABLE`（已实现但无测试） | P2 |
| T-08-12 | `block_tail_value_is_not_silently_dropped` | `fn f() { g() }`（`g` 有返回值）应报 `E-UNUSED-RESULT`/规则化 | P1（22 章 GAP-04/08） |
| T-08-13 | `let_without_init_is_rejected_or_tracked` | `let x: i64` 后读它必须报错或做 definite assignment | P0（22 章 GAP-04） |
| T-08-14 | `borrow_escape_is_rejected` | `fn f(a: &i64) &i64 { return a }` 报错（**`E-BORROW-ESCAPE` 已实现**，第 133 轮） | ✅ 已关闭（GAP-01 第 133 轮） |

### 7.8 验收门槛

1. `every_expression_has_a_type_when_check_succeeds` 必须对所有 **CLI 能编过的程序**成立
   （目前只对一个手写用例成立；应扩成「跑全部 fixtures」）。
2. 每个 `HirExprKind`/`HirStmt` 变体至少一条测试（`match` 穷尽 + 用例）。
3. `unsafe` 块内：类型/借用诊断**照旧**（至少一条负例）。
4. 警告通道：有错时不打警告、退出码不变、JSON 单对象（三条各有测试）。
5. 落位矩阵：每个整数类型 × `MIN`/`MAX`/越界 1（06 章 §7.3）。

---

## 8. 现状与差距

### 8.1 ✅ 已实现

| 项 | 证据 |
|---|---|
| typed HIR（名字 → id，类型 → `TyId`） | `hir.rs` 全表；`every_expression_has_a_type_when_check_succeeds` |
| 每个表达式带类型（写回机制） | `infer` 包装层（修 `(p+i)+j` 类嵌套） |
| 本章表列的 22 个 `HirExprKind` 变体类型规则（+ Error） | `infer_inner`（`match` 穷尽；源码已扩展更多变体） |
| 字面量落位 + 范围 | `integer_literal_lands_on_the_declared_type`、`literal_out_of_range_is_rejected` |
| 局部推断边界（默认 `i32`/`f64`、歧义 `E-INFER-AMBIGUOUS`） | 推断测试组 |
| 赋值可变性（`let mut`/`*mut`/字段继承） | `assign.rs` 10 条 |
| `E-NOT-A-PLACE` + `*(p+n)=v` 回归 | `assigning_to_a_call_is_not_a_place`、`assign_to_struct_field_through_pointer` |
| `static mut` 要 `unsafe` | `E-UNSAFE-REQUIRED`（resolve） |
| struct 构造/字段访问/未知字段列候选 | `fields.rs` 等 |
| enum 构造/变体/payload | `match_expr.rs` 16 条 |
| `match` 穷尽性 + 绑定类型 + 分支同型 | `missing_variant_is_reported`、`arm_types_must_agree` |
| user 域禁裸指针解引用/`asm!` | `domain.rs` 7 条 |
| `Cap` 不可构造 / `Cap` 不可复制（`E-CAP-COPY` 发射点） | `constructing_a_cap_is_rejected`、`forbid_cap_copy`、`cap_copy_let/assign/return` |
| `drop(v)` + `E-DROP-*`；move 后使用/重复 drop（`l-borrow`） | `drop_frontend.rs` 9 条、`move_check.rs` |
| 隐式 Drop 范围（函数返回 / `unsafe`/`unchecked`/`if` 词法块 / 循环体 / `match` arm 临时值逆序） | MIR `Statement::Drop` + codegen drop glue（GL-04a 第一层） |
| 属性契约（未知/未实现/参数；已实现项按 06 章 §3.3.3） | `visibility.rs` |
| `W-UNUSED-VARIABLE`（含参数、只写不读、`_` 豁免、独立通道） | CLI 6 条 + `resolve.rs` |
| `E-UNUSED-RESULT`（仅语句位置的调用） | `unused_call_result_is_reported` |

### 8.2 🟡/⬜ 差距（按优先级）

| # | 差距 | 类型 | 后果 | 修法/去向 |
|---|---|---|---|---|
| G-08-1 | `infer_inner` 仍有分支「返回 None 但不报错」（一元 `-` 非数值；`Call::Lib`；`Const`/`LibConst`） | 🟡→P1 | 后续报「缺类型/推断失败」，真实原因被吃掉 | 每个 `None` 前先 `diag`（C8-2/D35） |
| G-08-2 | `const` 读取无类型、不可降级 | 🟡 部分（2026-12-19：标量/单层聚合读 + R1 整数/bool/char 常量运算 + R2 浮点常量运算/`as` + R3/R4 数组长度/重复次数（顶层 const 名 + 任意常量表达式）+ R5 嵌套聚合读 + R6 枚举值初值/读取 + R7 编译期断言 `const _: () = assert(cond)` + R8 布局内建（`size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`）+ R9 布局内建进数组长度/长度上下文（`[u8; size_of::<S>()]`、`const N = size_of::<S>(); [u8; N]`；前向引用可用；自引用/循环报错；寄存器布局断言）+ R10 内建泛型/枚举载荷/重复/const 前向（`Option`/`Result`/`Vec` 实例纳入 refresh；GAP-28 审计）+ R11 `const fn` 最小可用（`let`/`return`/`if`/`assert` + 嵌套/多级调用 + 读 const；非 const 调用/递归显式报错；fuel=1024、嵌套≤32；运行期仍普通函数；数组长度位置未接）+ R12 `const fn` 循环/赋值（`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`、循环内 `assert`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝）已落地；位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置/for-each/递归、字符串/非零指针/长度里的比较·逻辑求值仍缺） | `const` 声明了不能正常使用 | §5.7.3 四步；22 章 GAP-05 |
| G-08-3 | `as` 不判合法性 | ✅ 已修（P0-20） | — | `cast_allowed` + `E-CAST-INVALID`（D29 已落地） |
| G-08-4 | `HirConst` 无消费者（MIR/codegen 不读） | 🟡 部分（2026-12-19：lower 已消费标量/聚合常量与 R1/R2 常量运算/转换；R3/R4 起 const 值在 resolve 提前求值供数组长度/重复次数；R5/R6 起 const 读支持嵌套聚合/枚举；`LibConst` 仍无类型） | 常量值被丢弃 | 与 G-08-2 同一修法；22 章 GAP-05 |
| G-08-5 | `block_returns` 不递归 `If` | 🟡 | 「分支 return」写法被误拒 | 递归 `If`（含 `otherwise`；OQ-35） |
| G-08-6 | `Place` 缺「对齐/volatile」标志 | ⬜ | MMIO 语义无处表达 | 13 章 `Volatile<T>` 已落地一部分；完整语义 10/13 章 + 22 章 GAP-07 |
| G-08-7 | `HirExprKind::Str` 是死变体 | 🟡 | 清理债务 | 删除或合并进 `StrLit` |
| G-08-8 | `Callee::Lib` 无类型、无签名 | 🟡 | 真实驱动里 `.mans` 函数被拼接成本地 `Fn` 有类型；纯 `Lib` 路径（FakeLibraries）仍 `None` | 稳定签名（07 章 OQ-32）+ 22 章 GAP-11 |
| G-08-9 | 一元 `-` 非数值不报错 | 🟡 | `-true` 通过类型检查 | 报 `E-TYPE-MISMATCH` |
| G-08-10 | `match` 无不可达分支警告 | ⬜ | 用户写了死分支不知道 | `W-UNREACHABLE-ARM`（需注册） |
| G-08-11 | `match` 不支持嵌套/区间/字符串模式与可达性分析 | 🟡 | 字面量模式（整数/`bool`/`char`）第 256 轮已支持；嵌套/区间/字符串/浮点/守卫/择一仍缺；无不可达分支警告 | 有用性算法（G-08-10/11 一并） |
| G-08-12 | 无标签 `break`/`continue`、无 `break value` | ⬜ | 嵌套循环只能靠标志位 | D22/19 章 OQ-09 |
| G-08-13 | `interrupt(N)`/`domain(x)` 参数非法不报错 | 🟡 | 静默当默认值 | 加 `E-ATTR-VALUE` 检查 |
| G-08-14 | `#[unsafe(reason="…")]` 字符串参数解析不了 | ✅ 已修 | — | 属性参数三形式已支持（2026-12-14 实测） |
| G-08-15 | `#[opaque]` 被拒、字段无可见性 | 🟡 | 见 07 G-07-8 | 属性 + 可见性 |
| G-08-16 | `fn_rets` 冗余字段无读者 | 🟡 | 维护噪声 | 删除 |
| G-08-17 | **`let x: T` 无初值可读**（无 definite assignment；读未初始化值） | 🟡→P0 | 静默垃圾值 | 22 章 GAP-04；规范要求必须有初值（T-08-13） |
| G-08-18 | **块尾值被静默丢弃**（`fn f() { g() }` 不报 `E-UNUSED-RESULT`） | 🟡→P1 | 「有返回值必须使用」规则有洞 | 22 章 GAP-04/08（T-08-12；§5.5） |
| G-08-19 | **借用逃逸无诊断**（安全代码可返回悬垂引用） | ✅ 已修（第 133 轮） | GAP-01 关闭；`E-BORROW-ESCAPE` 保守拒绝返回引用 | 22 章 GAP-01 关闭记录（T-08-14）；10 章 |
| G-08-20 | **move/Drop 只到 GL-04a 第一层**：`E-CAP-COPY`/`E-DROP-*`/`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` 已有发射点；`E-MOVE-*` 仅 `E-MOVE-OUT-OF-REF`（新批 R4：引用/解引用后移出 owned 拒绝；修 double-free/UAF）；闭包捕获 owned 仍 `E-CAP-COPY`；Drop trait/pattern binding/泛型 move/panic=abort 未做 | 🟡 | 资源语义不闭合 | 22 章 GAP-06（02/09/11/13 章） |

### 8.3 ⚠️ 文档与实现的冲突

| 冲突 | 早期文档说 | 实现是 | 处理 |
|---|---|---|---|
| C-08-1 | 早期单文件 §4.1「Place 带对齐、是否 volatile」 | HIR 无 Place 节点；MIR `Place` 只有类型+偏移 | 06/09 章标「目标形态」；`Volatile<T>` 已部分落地（13 章） |
| C-08-2 | 早期单文件 §3.7「`const` 编译期求值、可用于数组长度」 | 2026-12-19 起：`const` 读取（标量/单层聚合）、R1 整数/bool/char 常量运算、R2 浮点常量运算/`as` 转换可用；**R3 起 `[T; CONST]`/`[v; CONST]` 支持顶层 const 名；R4 起支持任意常量表达式**（`[T; N+1]`、`[v; LEN*2]`）；**R5 起嵌套聚合 `const` 读可用；R6 起枚举值 `const`/`static` 初值与读取可用；R7 起编译期断言 `const _: () = assert(cond)` 可用（`E-ASSERT-FAILED`）；R8 起布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)` 可用；R9 起布局内建进数组长度/长度上下文（前向引用/寄存器布局；自引用/循环报错）；R10 起内建泛型/枚举载荷/重复/const 前向（Option/Result 实例 refresh）；R11 起 `const fn` 最小可用（`let`/`return`/`if`/`assert` + 嵌套调用；非 const 调用/递归显式报错；fuel=1024、嵌套≤32）；R12 起 `const fn` 循环/赋值（`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝）**；长度位置里的 `const fn`、比较/逻辑/浮点常量求值未做；位域/const 泛型待设计（OQ-U-05/06） | GL-11a 首刀 + R1 + R2 + R3 + R4 + R5 + R6 + R7 + R8 + R9 + R10 + R11 + R12；本章标 🟡 + G-08-2/G-08-4；22 章 GAP-05 |
| C-08-3 | 早期单文件 §3.8「返回类型推断不做」 | ✅ 一致（**块尾值也不当返回值**，需写 `return`；块尾丢弃规则见 §5.5） | 文档已补「块尾值不构成返回」+ 缺口说明 |
| C-08-4 | D22「带标签 break/continue」 | 无标签语法 | 19 章 OQ-09 |
| C-08-5 | 早期单文件 §3.5「`Option<T>`/`Result<T,E>` 是普通枚举，`?` 只用于它们」 | **已实现（L8c）**：`Result`/`Option`/`Vec` 内建泛型；`?` 有 `HirExprKind::Try`；泛型嵌套有已知 bug（22 章 GAP-05） | 11 章边界；本文不再写「无 Result」 |
| C-08-6 | 早期 AGENTS「`&&`/`\|\|` 逻辑运算只能靠 `if`/`!` 拼」 | **已修（P0-11）**：`binary::And/Or` 可达，短路 CFG | 06 章 §8.4 已记录历史 |

---

## 9. 开放问题（OQ）

> 缺口编号统一以 22 章（GAP-01..33 + GAP-35；GAP-34 已撤销、GAP-27 已删除）为准（GAP-28..31 为 D88 当前 1.0/GL-11 系统语言补齐）；本章 G-08-x 只是便于本章内引用的历史编号。

| 编号 | 问题 | 建议 | 状态 |
|---|---|---|---|
| OQ-33 | `E::A::B` 多段变体路径：忽略多余段还是报错？ | 报错（`E-VARIANT-UNKNOWN` 或专用码） | 待登记 |
| OQ-34 | `#[interrupt(N)]` 的 N 非法 / `#[domain(x)]` 的 x 非法 | 必须报 `E-ATTR-VALUE`（现在是静默默认值） | 待登记 |
| OQ-35 | 「所有分支都 return」是否算有返回 | 建议做**最小控制流分析**（至少递归 `If`）；不做完整 CFG | 待登记 |
| OQ-36 | `fn_rets` 冗余字段 | 删除，只留 `fn_sigs` | 待登记 |
| OQ-37 | HIR 要不要引入真正的 `Place` 节点（带对齐/volatile） | 建议只在 MIR 加，HIR 保持「表达式即 place」，但**补 `volatile` 类型**（13 章） | 待登记 |
| OQ-38 | 库函数的类型从哪来（签名元数据格式） | 与 07 OQ-32 / 06 OQ-23 是同一问题：稳定类型签名 | 待登记 |
| OQ-39 | `E-UNUSED-RESULT` 会不会太严（`drop(x)`/`_ = f()` 写法） | v1 保持严格；若有 `_ = expr` 语法则豁免 | 待登记 |
| OQ-40 | 警告是否需要 `-D warnings`（CI 把警告当错） | 建议 L7 加（不影响默认行为） | 待登记 |
| OQ-41 | 块尾表达式是否应允许作返回值 / 是否必须报 `E-UNUSED-RESULT` | 规范先写「块尾必须是 `()`/`!`」；实现补检查（22 章 GAP-04/08） | 待登记 |

**决策状态（以 19 章 D 表为准）**：

| 编号 | 提案 | 影响章 | 状态 |
|---|---|---|---|
| D35 | HIR 检查的「不返回 None 而不报错」硬规则（C8-2 升级为不变量）：每个 `None` 必须有对应诊断 | 08/15 | ⬜ 未落地（G-08-1 仍在） |
| D36 | `const` 最小可用集：标量初值内联 + `[T; CONST]` 数组长度（其余留 L8） | 06/08/09 | 🟡 部分（2026-12-19 GL-11a 首刀 + R1 + R2 + R3：标量/单层聚合读 + `static` 聚合初始化 + 整数/bool/char 常量运算 + 浮点常量运算/`as` 转换 + **`[T; CONST]`/`[v; CONST]` 顶层 const 名（R3）与长度/次数常量表达式（R4）+ R5 嵌套聚合读 + R6 枚举值初值/读取 + R7 编译期断言 `const _: () = assert(cond)` + R8 布局内建（`size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`）+ R9 布局内建进数组长度/长度上下文 + R10 内建泛型/枚举载荷/重复/const 前向 + R11/R12 `const fn`（最小可用 + 循环/赋值；无递归/for-each；调用 fuel=1024、循环 fuel=4096、嵌套≤32）**；位域/const 泛型待设计（OQ-U-05/06）；`const fn` 长度位置/for-each/递归；比较/逻辑常量求值未做；22 章 GAP-05） |

---

## 10. 交叉引用

| 方向 | 章 | 关系 |
|---|---|---|
| 上游 | 05（语法） | `ast::Expr`/`Stmt` 的形状；块尾表达式 |
| 上游 | 06（类型/布局） | `TyId`、`layout_of`、`as` 矩阵、字面量落位规则 |
| 上游 | 07（名字解析） | `Hir` 的生产者；`LocalId`/`FnId`/`Callee::Lib`；属性校验在 resolve |
| 同层 | 09（MIR） | HIR 的消费者：`expr.ty?`、`place_addr`、`Place`/`Projection` |
| 下游 | 10（借用/能力/域） | `unsafe_depth` 的语义边界；`Cap` 检查；`&mut` 独占 |
| 下游 | 11（失败语义） | `E-UNUSED-RESULT`/`E-NOT-A-PLACE` 的运行期后果；`break` 在循环外 |
| 下游 | 12（代码生成） | `Callee` → 调用指令；`Format` 的消费（未实现） |
| 下游 | 14（工具链） | LSP 的诊断/ hover（⬜）；`--check` 的终点 |
| 汇总 | 15（测试策略） | 每个 `HirExprKind` 一条测试的矩阵门 |
| 汇总 | 18（诊断码总表） | §4.3 的全量索引 |
| 决策 | 19（风险/决策） | C-08-1…C-08-6、D35/D36、OQ-33…OQ-41；状态以 19 章 D 表为准 |
| 缺口 | 22（规范缺口） | GAP-04（未初始化/部分 move）、GAP-05（const/泛型/trait）、GAP-06（Drop 全语义）；原 GAP-01 已关闭 |

**历史沿革（旧单文件，仅供追溯；规范依据一律引 01–19 章）**：§4.1（Place vs Value）、§4.2（MIR 概述）、
§4.3（硬规则 1–6）、§3.7（常量）、§3.8（推断）、§8.1（管线）、§8.2b（未使用变量/DCE）。

## 决策回写（第 6 轮；2026-12-14 校正落地状态）

- **D35**：类型检查返回 `None` 必须**同时产生诊断**，禁止静默"无类型"。**未落地**（G-08-1）。
- **D36**：`const` 最小可用集——整数/布尔/字符/字符串/数组/结构体；禁止函数/闭包/裸指针/堆对象。
  **🟡 部分（2026-12-19 GL-11a 首刀 + R1 + R2 + R3 + R4 + R5 + R6 + R7 + R8 + R9 + R10）**：`const` 标量/数组/结构体/枚举读（R5 起任意嵌套；R6 枚举 unit/载荷/嵌套/Option·Result）、`static` 聚合/枚举初始化、整数/bool/char 常量运算、浮点常量运算/`as` 转换、`[T; CONST]`/`[v; CONST]`（顶层 const 名）与长度/次数常量表达式、编译期断言 `const _: () = assert(cond)`（R7；`E-ASSERT-FAILED`）、布局内建 `size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`（R8；`layout_of`/`field_by_name`）+ 布局内建进数组长度/长度上下文（R9；前向引用可用；自引用/循环报 `E-UNSUPPORTED`；寄存器布局断言）+ 内建泛型/枚举载荷/重复/const 前向（R10；`Option`/`Result` 实例 refresh）+ `const fn` 最小可用（R11；`let`/`return`/`if`/`assert` + 嵌套/多级调用；非 const 调用/递归显式报错；fuel=1024、嵌套≤32；运行期仍普通函数；数组长度位置未接）+ `const fn` 循环/赋值（R12；`let mut` + 局部赋值/`+=`、`while`/`for 整数范围`/`loop`、`break`/`continue`、循环内 `assert`；循环迭代 fuel=4096；`for-each`/字段·下标赋值/递归仍显式拒绝）已落地；位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置/for-each/递归、字符串/非零指针初值、长度里的比较/逻辑/浮点常量求值未做（G-08-2/4 部分；22 章 GAP-05 未关）。
- **D34**：`Callee::Lib` 类型规则随真库索引实现——真索引 `MansLibraries` 已接（P0-22，07 章）；
  仍缺稳定签名（07 OQ-32），纯 `Callee::Lib` 路径无类型。

<!-- TODO-ROUND2（第 4 轮已收口至 20 章 §4.5；2026-12-14 大改后仅余历史说明）：
① G-08-1/2 修完后把 §5.7 从「现状」改成「规范 + 实现」双列，并补 const 求值器的 fuel 契约；
② 补 §5.3 的有用性算法小节；
③ §4.2 矩阵扩成四列表（15 章矩阵门要求）；
④ 真库索引已接（P0-22），`Callee::Lib` 的签名元数据仍待（07 OQ-32/22 章 GAP-11）；
⑤ `Volatile<T>` 已部分落地，MMIO 赋值语义仍待 13 章/22 章 GAP-07。 -->


