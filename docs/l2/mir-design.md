# L2 MIR 设计

> 规划 §4：**AST 直出 IR 被否定**。中间必须有 typed MIR。
>
> 为什么：LLVM IR 没有类型级信息，也没有"这是不是一个可写的 place"。
> 把类型检查、布局、checked 运算放到 IR 后面，等于让 codegen 猜——
> Man 的七个静默 bug 全是这么来的。

---

## 1. 三个目标

1. **每个 place 带 `TyId`**：codegen 只查表，不推断。
2. **控制流显式**：CFG + 基本块 + 终结符；`match` 降成比较 + 跳转。
3. **失败语义显式**：算术带 `Checked`/`Wrapping` 标记，trap 在哪一眼看得见。

---

## 2. 数据形状

```rust
pub struct Mir {
    pub fns: Vec<MirFn>,
}

pub struct MirFn {
    pub name: String,
    pub params: Vec<LocalId>,
    pub ret: TyId,
    pub locals: Vec<Local>,        // 0..params.len() 是参数
    pub blocks: Vec<BasicBlock>,
    pub span: Span,
}

pub struct Local {
    pub ty: TyId,
    pub name: String,              // 只为 --emit=mir 可读
    pub mutable: bool,
}

pub struct BasicBlock {
    pub stmts: Vec<Statement>,
    pub terminator: Terminator,
}
```

**每个块必须有终结符**，没有 fallthrough——这是 CFG 的基本要求，
也让 codegen 不用猜"块末尾要不要补 `br`"。

---

## 3. Place 与 Rvalue

```rust
pub struct Place {
    pub local: LocalId,
    pub projections: Vec<Projection>,
}

pub enum Projection {
    /// `p.field`；偏移由 layout_of 算出，这里只记字段名 + 类型
    Field { name: String, ty: TyId, offset: u64 },
    /// `p[i]`；元素类型 + 大小
    Index { elem: TyId, stride: u64, index: LocalId },
    /// `*p`；解引用后的类型
    Deref { ty: TyId },
}
```

**关键**：`Field` 里带 `offset`，`Index` 里带 `stride`——
**都是类型表算出来的**。codegen 拿现成数字，绝不自己乘。

```rust
pub enum Rvalue {
    /// 读一个 place
    Use(Place),
    /// 取常量
    Const(ConstValue),
    /// 二元/一元运算：显式带 checked 语义
    Binary { op: BinOp, lhs: Operand, rhs: Operand },
    Unary { op: UnOp, operand: Operand },
    /// 类型转换
    Cast { operand: Operand, ty: TyId },
    /// 构造聚合：struct / enum 变体 / 元组 / 数组
    Aggregate { ty: TyId, fields: Vec<Operand> },
    /// 取地址
    Ref { place: Place, mutable: bool },
    /// 调用
    Call {
        callee: Callee,
        args: Vec<Operand>,
    },
    /// 内联汇编
    Asm { template: String },
}

pub enum Operand {
    Copy(Place),
    Move(Place),
    Constant(ConstValue),
}

pub enum Callee {
    Fn(FnId),
    /// 库函数：等 L4 链接时解析
    Lib { lib: String, name: String },
}
```

---

## 4. 语句与终结符

```rust
pub enum Statement {
    Assign { place: Place, value: Rvalue },
    /// 声明一个局部变量进入活跃期（Drop 分析用）
    StorageLive(LocalId),
    StorageDead(LocalId),
    /// 需要 trap 的检查（除零/移位越界/对齐）
    Assert { cond: Operand, message: &'static str },
    /// 无副作用的占位（调试信息）
    Nop,
}

pub enum Terminator {
    Goto { target: BlockId },
    /// 按整数比较跳转——`match` 就降成这个
    SwitchInt {
        discriminant: Operand,
        targets: Vec<(u64, BlockId)>,
        otherwise: BlockId,
    },
    Return,
    /// 永不返回（`-> !` 的块尾，或 trap 之后）
    Unreachable,
    /// 调用后跳转（把 call 当终结符，便于以后做内联/Drop）
    CallThen {
        callee: Callee,
        args: Vec<Operand>,
        destination: Place,
        target: BlockId,
    },
}
```

---

## 5. 降级规则（HIR → MIR）

### 5.1 局部变量

| HIR | MIR |
|---|---|
| 参数 | `locals[0..n]`，`StorageLive` 在入口块 |
| `let x = e` | 新 `Local`，`StorageLive`，`Assign(x, e)` |
| `let mut` | `Local { mutable: true }` |

### 5.2 表达式 → 临时局部 + Assign

每个中间值都落到临时局部：

```text
a + b          →  t1 = a;  t2 = b;  t3 = CheckedAdd(t1, t2)
fetch->x      →  t1 = Ref(*p);  t2 = (*t1).x          // 不自动解引用
Point(1,2)    →  t1 = Aggregate{Point, [1, 2]}
E::Busy(3)    →  t1 = Aggregate{E, [tag=1, 3]}
```

**为什么每个中间值都落临时**：这样 MIR 里的每个值都有类型、
都有明确的生命周期，以后加借用检查或 Drop 都不用改形状。

### 5.3 控制流

```text
while c { body }
    bb0: goto bb1
    bb1: t = c; SwitchInt(t, [0 -> bb3], otherwise -> bb2)
    bb2: body; goto bb1
    bb3: 后续

if c { a } else { b }
    bb1: SwitchInt(c, [0 -> bb_else], otherwise -> bb_then)
    两个分支末尾都 goto bb_join

match e { E::A => x, E::B(c) => y, _ => z }
    bb1: t = tag_of(e)             // 读 tag 字段
         SwitchInt(t, [A -> bb_a, B -> bb_b], otherwise -> bb_wild)
    bb_a: ... goto bb_join
    bb_b: c = payload_of(e, 1); ... goto bb_join
    bb_wild: ... goto bb_join
```

**`match` 的穷尽性已经在 HIR 检查过了**，所以 `otherwise` 一定存在
（要么指向 `_` 分支，要么指向 `Unreachable`，编译器自己决定）。

### 5.4 循环与 break/continue

`loop` 需要回边和出口块；`break` → `Goto(出口)`，`continue` → `Goto(头)`。
用栈维护 `(continue_target, break_target)`。

### 5.5 算术的失败语义（对齐 §5.9）

```rust
pub enum BinOp {
    Add, Sub, Mul, Div, Rem,
    BitAnd, BitOr, BitXor, Shl, Shr,
    Eq, Ne, Lt, Le, Gt, Ge,
    /// 显式 checked / wrapping，来自 `checked_add` 等
    CheckedAdd, WrappingAdd,
}
```

**降级时的默认选择**：
- debug 构建：`Add` → 生成 `Assert(!overflow)` + `Add` （在 codegen 阶段按 profile 决定）
- release：`Add` 走回绕
- 除零、移位越界：**任何构建都插 `Assert`**（§5.9 冻结项）

MIR 只记录"这是普通加法"，**具体的检查由 codegen 按 profile 决定**——
这样 profile 一变不用重做 MIR。

---

## 6. 文本格式（`--emit=mir`）

人要能读。格式：

```text
fn describe(_1: Error) -> u32 {
    let _1: Error;
    let _2: u32;

    bb0: {
        _3 = tag(_1);
        switch _3 { 0 -> bb1, 1 -> bb2, otherwise -> bb3 }
    }

    bb1: {
        _2 = const 1u32;
        goto bb4
    }

    bb2: {
        _4 = payload(_1, 1);
        _2 = _4;
        goto bb4
    }

    bb3: {
        unreachable
    }

    bb4: {
        return _2
    }
}
```

**这是 L2 的验收标志**（规划 §11：`--emit=mir` 可读）。

---

## 7. 验证器（必须写）

MIR 由一个 builder 产出，builder 会错，所以要有**独立验证器**：

| 检查 | 说明 |
|---|---|
| 每个 place 的 `TyId` 在类型表里存在 | 悬空 id |
| `Assign(p, v)` 的 `p.ty == v.ty` | 类型一致 |
| 每个块有终结符 | CFG 完整 |
| 跳转目标在范围内 | 悬空块 |
| `SwitchInt` 的 targets 不重复 | 分支清晰 |
| 局部变量在 `StorageLive` 之后才用 | 未初始化 |
| 终结符的 Operand 类型合法（switch 判别式是整数） | 类型正确 |

**验证器自己也要测**：故意构造坏 MIR，确认被拒绝。

---

## 7.5 MIR 死代码消除（DCE，L2.5 落地）

规划 §8.2b 的实现：**语义保持**的清理，跑在借用检查之后、代码生成之前
（`l_mir::dce`，`crates/l-mir/src/dce.rs`）。

**为什么在借用检查之后**：借用诊断应该针对"用户写的那份程序"，
不能因为删了死代码就悄悄少报一个冲突。

### 7.5.1 删什么

| 规则 | 说明 |
|---|---|
| 不可达块 | 从 `bb0` 按终结符走一遍；走不到的块清空语句、终结符换成 `unreachable` |
| 纯计算的死赋值 | 写入**裸局部**、该局部**从没被读过**、右值**纯** → 删掉这条 `Assign`（迭代到不动点） |

### 7.5.2 不删什么（都是"拿不准就留着"）

| 保留项 | 原因 |
|---|---|
| `Call` | 不能只看签名猜 pure；调用可能有副作用 |
| `asm!` | 同上 |
| 经 `*p` 的读 | 可能是 MMIO / volatile |
| 带投影的写（`p.x = v`、`p[i] = v`） | 会碰内存 |
| 局部本身、`StorageLive/Dead` | 重编号会牵动所有 place；那点 alloca 交给 LLVM 清 |

判定"读过"用了两条不同的规则，别混：
- 作为**操作数/右值**出现 → 裸局部就算读（`copy p` 就是读 `p`）；
- 作为**赋值目标**出现 → 裸局部只是写，不算读（§8.2b「只写不读也算未使用」）。

这一条写错过一次：把两者合用一个 `mark_place`，结果 `switch copy _10` 的
`_10 = ne(...)` 被当成死代码删了——除零检查整段消失。全量测试当场炸，故留记录。

### 7.5.3 验收（各一条）

| 测试 | 判据 |
|---|---|
| `dead_pure_computation_is_removed` | 死常量从 MIR 里消失 |
| `dead_computation_with_a_call_is_kept` | 调用留着 |
| `dead_computation_reading_through_a_pointer_is_kept` | `*p` 的读留着 |
| `code_after_return_is_dropped` | `return` 之后的块被清空 |

**注意**：MIR DCE ≠ LLVM DCE；这里只做语义保持的清理，不追求把 IR 压到最小。

---

## 8. v1 不含什么

| 不含 | 原因 |
|---|---|
| 借用检查 | L3 |
| Drop 的精确插入 | L2 只放 `StorageLive/Dead` 占位 |
| 内联/优化 | 交给 LLVM |
| 泛型单态化 | L9（现在没有泛型） |
| 异常/展开 | 不做 |

---

## 9. 验收

| 项 | 判据 |
|---|---|
| `--emit=mir` | 切片与 struct/enum 例子输出稳定可读 |
| 验证器 | 7 条检查各有负例 |
| match 降级 | tag 比较 + 分支，穷尽性来自 HIR |
| 每个值有类型 | 遍历 MIR 断言所有 `TyId` 可查 |
| 块终结 | 无 fallthrough |
