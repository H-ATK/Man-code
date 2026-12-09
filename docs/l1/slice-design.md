# L1 前置：垂直切片设计

> 目的：在写 lexer/parser 之前，**先把这条切片的语法与 AST 形状定死**。
>
> 不写实现。只回答："parser 要长出什么样子，才能解析这段代码？"
>
> 依据：规划 §0.3「第一刀：垂直切片」。

---

## 1. 切片程序

**目标**：QEMU 启动，串口输出 `M`，然后死循环。

### `slice.man`

```text
use uart::init
use uart::put

#[entry]
fn _start() ! {
    init();
    put('M');
    loop {}
}

#[panic_handler]
fn on_panic(info: &PanicInfo) ! {
    let _ = info;
    loop {}
}

#[naked]
fn context_switch(old: *mut u32, new: *const u32) {
    asm!("nop")
}
```

### `uart.mans`

```text
const COM1: u16 = 0x3F8

fn init() {
    asm!("outb $0, $1", in(reg) 0x3F9u16, in(reg) 0u8)
}

fn put(ch: char) {
    while !tx_ready() { }
    asm!("outb $0, $1", in(reg) COM1, in(reg) ch as u8)
}

fn tx_ready() bool {
    let status: u8 = asm!("inb $0", out(reg) status)
    status & 0x20 != 0
}
```

---

## 2. 这段代码用到哪些语法（清单）

| # | 构造 | 出现在 |
|---|---|---|
| 1 | 属性 `#[entry]` / `#[panic_handler]` / `#[naked]` | 三个函数 |
| 2 | `fn name(params) Ret { }`，Ret 可省略 | 全部 |
| 3 | **返回类型 `!`**（never） | `_start` / `on_panic` |
| 4 | 参数 `name: Type` | `on_panic` / `context_switch` |
| 5 | 引用 `&T` | `&PanicInfo` |
| 6 | 裸指针 `*mut T` / `*const T` | `context_switch` |
| 7 | 调用语句 `f();`（无返回值） | `init();` / `put('M');` |
| 8 | `let` 绑定 + `_` 占位符 | `let _ = info;` |
| 9 | 字符字面量 `'M'` | `put('M')` |
| 10 | 后缀 `as` | `ch as u8` |
| 11 | `loop { }` | `_start` / `on_panic` |
| 12 | `while` + `!` 取反 | `tx_ready` |
| 13 | `asm!(...)` + 约束 + `$0` 占位 | 全部 asm |
| 14 | `use lib::item` | 两行 |
| 15 | 常量 `const NAME: Type = expr` | `COM1` |
| 16 | `u16` / `u8` / `u32` / `char` / `bool` | 多处 |
| 17 | 整数后缀字面量 `0x3F9u16` / `0u8` | uart |
| 18 | `return` 省略（尾表达式） | `tx_ready` |
| 19 | 位运算 `&` 与比较 `!=` | `tx_ready` |
| 20 | 库路径 `uart::init` | use |

---

## 3. 逐条：语法与 AST 形状

### 3.1 属性

```text
#[entry]
#[panic_handler]
#[naked]
#[repr(C)]
#[link_section(".text.boot")]
#[unsafe(reason = "...")]
```

**形状**：

```rust
struct Attr {
    /// `entry`、`repr`、`unsafe` 等
    path: String,
    /// `repr(C)` 的参数；`unsafe(reason = "...")` 的键值
    args: Vec<AttrArg>,
    span: Span,
}
enum AttrArg {
    Word(String),                  // C / packed
    KeyValue { key: String, value: Lit },
    Call(String, Vec<AttrArg>),    // align(16)
}
```

- 属性只允许出现在**项、函数、字段、块**之前。
- 未知属性的处理：**报错**（不许静默忽略——静默忽略会让 `#[repr(C)]` 拼错变成灾难）。

### 3.2 函数声明

```text
fn name(a: T, b: U) Ret { ... }
fn name() { ... }
unsafe fn f() { ... }
extern "C" fn f() { ... }
```

**形状**：

```rust
struct FnDecl {
    attrs: Vec<Attr>,
    is_unsafe: bool,
    abi: Option<String>,      // extern "C"
    name: Ident,
    params: Vec<Param>,       // { name, ty, span }
    ret: Option<Type>,        // None = ()
    body: Block,
    span: Span,
}
```

**返回类型位置**：参数表之后，**不用 `->`**（规划 §7.3）。

### 3.3 `!` 类型（never）

```text
fn _start() !
```

- `!` 是**独立类型**，不代表任何值，只能出现在返回位置。
- 语义：函数永不返回；`return` 在其中报错（或标记不可达）。
- 布局：`size_of(!)` 无定义（不可作为字段/参数/局部变量类型）。

**为什么需要它**：入口函数和 panic handler 都是"永远不返回"，
不用 `!` 就只能写 `-> ()`，然后靠约定——那是静默语义。

### 3.4 引用与裸指针

```text
&PanicInfo          // 共享引用
&mut PanicInfo      // 可变引用
*const u32          // 只读裸指针
*mut u32            // 可写裸指针
```

**类型形状**（接[类型系统](../l0/03-type-system.md) §2）：

```rust
enum Type {
    // ... 标量
    Ref  { mutable: bool, inner: Box<Type> },
    Ptr  { mutable: bool, inner: Box<Type> },
    // ...
}
```

**parser 注意**：`*` 在类型位置的歧义——
`*const T` / `*mut T` 里 `const`/`mut` 是**关键字**，不是标识符。
所以 `TypeName` 里 `const`/`mut` 必须可识别（虽然它们不是完整关键字，
但在这个位置有特殊含义）。

### 3.5 调用语句

```text
init();
put('M');
```

- 调用表达式可以单独成句（Man 后期补的这个，L 保留）。
- 语义层判定：只有返回 `()` 的调用能单独成句；
  有返回值的必须用 `let`/`return`/作为表达式使用，否则报 `E-UNUSED-RESULT`。

**AST**：`Stmt::Expr(Expr)`。

### 3.6 `asm!` 内联汇编

```text
asm!("nop")
asm!("outb $0, $1", in(reg) 0x3F9u16, in(reg) 0u8)
asm!("inb $0", out(reg) status)
```

**形状**：

```rust
struct AsmExpr {
    /// 汇编模板（字符串字面量，`$N` 是占位符）
    template: String,
    operands: Vec<AsmOperand>,
    options: Vec<AsmOption>,     // nostack / preserves_flags / ...
    span: Span,
}
enum AsmOperand {
    In     { reg: String, expr: Expr },
    Out    { reg: String, place: Place },
    InOut  { reg: String, place: Place, expr: Expr },
    LateOut{ reg: String, place: Place },
    Clobber(String),             // "memory"
}
```

- `asm!` 是**编译器内建形式**，不是宏系统（规划 §7.6）。
- 只在 `unsafe` / `#[naked]` / `#[interrupt]` 里允许。
- 模板在**编译期**校验：占位符数量与操作数一致，否则报 `E-ASM-PLACEHOLDER`。

**parser 注意**：`asm!` 长得像宏调用，但 parser 应该把它当**关键字 + 特殊形式**处理，
不引入通用宏语法（v1 不做宏）。

### 3.7 其它

| 构造 | AST |
|---|---|
| `let x = e` / `let _ = e` | `Stmt::Let { pat: Pat, ty: Option<Type>, init: Expr }`；`_` 是 `Pat::Wild` |
| `loop { }` | `Stmt::Loop(Block)`（或 `Expr::Loop`，见下） |
| `while c { }` | `Stmt::While { cond, body }` |
| `use uart::init` | `Item::Use { path: Vec<Ident> }` |
| `const N: T = e` | `Item::Const { name, ty, value }` |
| `ch as u8` | `Expr::Cast { expr, ty }` |
| `'M'` | `Expr::Lit(Lit::Char)` |
| `0x3F9u16` | `Expr::Lit(Lit::Int { value, suffix })` |
| 尾表达式 | `Block { stmts, tail: Option<Expr> }` |

**`loop` 是语句还是表达式？**
v1 定为**表达式**（类型是 `!`），这样 `let x = loop { }` 在类型上成立。
但切片里只当语句用，所以两种都能过。**建议按表达式实现**，少一条特例。

---

## 4. AST 总形状（草案）

```rust
struct Program { items: Vec<Item> }

enum Item {
    Fn(FnDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    Const(ConstDecl),
    Use(UseDecl),
    Mod(ModDecl),          // inline only
}

enum Type {
    Never,
    Scalar(ScalarTy),
    Ref  { mutable: bool, inner: Box<Type> },
    Ptr  { mutable: bool, inner: Box<Type> },
    Array { elem: Box<Type>, len: ConstExpr },
    Slice { mutable: bool, elem: Box<Type> },
    Str  { mutable: bool },
    Named(Path),           // 结构体/枚举/泛型实例
    FnPtr { abi: Option<String>, params: Vec<Type>, ret: Option<Box<Type>> },
    Tuple(Vec<Type>),
    Cap(Box<Type>),
}

struct Block { stmts: Vec<Stmt>, tail: Option<Expr>, span: Span }

enum Stmt {
    Let { pat: Pat, ty: Option<Type>, init: Option<Expr> },
    Expr(Expr),                        // 调用语句
    Semi(Expr),                        // 带分号的表达式语句
    While { cond: Expr, body: Block },
    Loop(Block),
    For { pat: Pat, iter: Expr, body: Block },
    Break(Option<Label>),
    Continue(Option<Label>),
    Return(Option<Expr>),
    Item(Item),                        // 块内函数/常量
}

enum Expr {
    Lit(Lit),
    Path(Path),
    Unary { op: UnOp, expr: Box<Expr> },
    Binary { op: BinOp, lhs: Box<Expr>, rhs: Box<Expr> },
    Cast { expr: Box<Expr>, ty: Type },
    Call { callee: Box<Expr>, args: Vec<Expr> },
    Field { base: Box<Expr>, name: Ident },
    Index { base: Box<Expr>, index: Box<Expr> },
    Deref(Box<Expr>),
    Ref { mutable: bool, place: Box<Expr> },
    If { cond, then, else_ },
    Match { scrutinee, arms },
    Block(Block),
    Asm(AsmExpr),
    Str { parts: Vec<StrPart> },       // @ 插值
}
```

---

## 5. 这个切片**不包含**什么

明确划出去，避免 parser 一开始就背全部语法：

| 不包含 | 留给 |
|---|---|
| `struct` / `enum` / `match` | L2（切片只用 `PanicInfo` 这种库类型） |
| 泛型 / trait / `impl` | L2–L3 |
| `Result` / `?` | L2 |
| `for` 循环 | L2（切片用 `while`） |
| 数组 / 切片 / 元组 | L2 |
| `@` 插值 | 切片先不用（`print` 也没进切片） |
| 模块文件（`mod foo;`） | 永远不支持（只 inline） |
| 宏 | v1 不做 |

**切片只验证"能启动、能输出、能内联汇编"。**
语言的全部语法在 L2/L3 补齐，切片不承担这个责任。

---

## 6. parser 必须具备的 token

据 §2 清单反推，lexer 至少要产出：

```text
标识符  关键字(fn let mut while loop return as use const unsafe extern asm
        true false if else match struct enum impl trait mod static
        break continue in for)
字面量  整数(含 0x/后缀)  字符 'M'  字符串 "..."  布尔
标点    ( ) { } [ ] , : ; :: -> => . .. & | ^ + - * / % ! = < > @ #
        #[ ](# 紧跟 [)
特殊    EOF  NEWLINE
```

**注意**：

- `#[` 要能识别为属性起始（`#` 只在属性位置合法，`@` 只在字符串内合法）。
- 换行是语句分隔（规划 §7.1），lexer 要产出 `NEWLINE`。
- `::` 不能拆成两个 `:`（库路径用）。
- `!` 既是 never 类型，也是 `!=` 的一部分和逻辑非；**位置决定含义**。

---

## 7. 验收（L1 完成的判定）

| 项 | 判据 |
|---|---|
| 切片源码能解析 | `slice.man` + `uart.mans` 全过，零诊断 |
| AST 可打印 | `--emit=ast` 输出稳定、可读 |
| 属性识别 | 三个属性的 path/args 正确；未知属性报错 |
| `!` 类型 | 解析为 `Type::Never`，不是"未知类型" |
| `asm!` | 占位符数量校验；约束解析正确 |
| 裸指针 | `*const T` / `*mut T` 与 `*` 乘法的歧义能正确区分 |
| 错误恢复 | 故意写错时只报一条错，不雪崩 |
| 诊断 | 每条错有 span、有 code、有可行动 help |

**不验收**：语义/代码生成（那是 L2/L3/L4）。

---

## 8. 对 L1 的两条约束（从 L0 继承）

1. **诊断码单一源**：parser 报的每个码必须先在 `docs/` 的表里存在，
   否则契约测试失败。
2. **不留 `_ =>` 兜底**：`match` 在 parser 里也必须穷尽；
   未知 token 走显式 `E-UNEXPECTED-TOKEN`，不是 `_ => skip()`。
