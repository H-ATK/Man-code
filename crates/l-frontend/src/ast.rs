//! AST 形状。
//!
//! 依据 `docs/l1/slice-design.md` §4。**只覆盖垂直切片需要的子集**：
//! 切片不用的（struct/enum/match/泛型/trait）先不放进来，避免 parser 一上来就背全部语法。

use crate::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Use(UseDecl),
    Fn(FnDecl),
    Const(ConstDecl),
    /// `static mut NAME: T = init`
    Static {
        name: String,
        ty: Type,
        init: Expr,
        mutable: bool,
        /// 属性（`#[used]` 等）。之前解析了却直接丢掉，见测试 I-05。
        attrs: Vec<Attr>,
        span: Span,
    },
    Struct(StructDecl),
    Enum(EnumDecl),
    /// `trait Name { fn ... }`（D65：语法先落地，语义分阶段）
    Trait(TraitDecl),
    /// `impl Trait for Type { fn ... }`（D65：语法先落地，语义分阶段）
    Impl(ImplDecl),
    /// 已经报过错，占位（避免雪崩）
    Error,
}

// ---------------------------------------------------------------- 属性

#[derive(Clone, Debug, PartialEq)]
pub struct Attr {
    pub name: String,
    pub args: Vec<AttrArg>,
    pub span: Span,
}

/// 属性参数：`C`、`align(16)`、`reason = "..."`。
///
/// 值只存字面量/标识符的文本——属性不需要完整表达式求值。
#[derive(Clone, Debug, PartialEq)]
pub struct AttrArg {
    pub name: String,
    pub value: Option<String>,
    pub span: Span,
}

// ---------------------------------------------------------------- 项

#[derive(Clone, Debug, PartialEq)]
pub struct UseDecl {
    /// `use a::b::c` → `["a", "b", "c"]`
    pub path: Vec<String>,
    pub span: Span,
}

/// GL-04b：类型参数（`<T>` / `<T: Copy + Send>` / `<T: Show<i64>>`）。
#[derive(Clone, Debug, PartialEq)]
pub struct TraitBound {
    pub name: String,
    /// 泛型 trait 实参（非泛型 trait / 内建约束为空）。
    pub args: Vec<Type>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypeParam {
    pub name: String,
    pub bounds: Vec<TraitBound>,
    /// GL-11a/OQ-U-06：`const N: usize` 值参数（与类型参数同列声明；bounds 仅类型参数用）。
    pub is_const: bool,
    /// 2027-01-01 GL-11a：const 参数的类型（`usize` 或 `bool`；parser 拒其它）；类型参数恒 None。
    pub const_ty: Option<Type>,
    /// GL-11a：类型参数默认值（`T = i64`、`U = T`；缺省实参时由 mono 以默认类型绑定；
    /// 可引用前面已绑定的类型参数/const 参数）。const 参数恒 None。
    pub default_ty: Option<Type>,
    /// GL-11a：const 参数默认值（`const N: usize = 4`）；类型参数默认值见 `default_ty`（const 参数恒 None）。
    pub default: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FnDecl {
    pub attrs: Vec<Attr>,
    /// GL-04b：函数类型参数（空 = 普通函数）；`mono` 前置 pass 负责实例化。
    pub type_params: Vec<TypeParam>,
    /// GL-11a 主线 R11（2026-12-19）：`const fn`（受限常量函数；05/08 §5.7）。
    pub is_const: bool,
    pub is_unsafe: bool,
    /// `extern "C"`
    pub abi: Option<String>,
    pub name: String,
    /// 方法接收者（`self` / `&self` / `&mut self`）；`impl` 内的方法才有（D65）。
    pub receiver: Option<Receiver>,
    pub params: Vec<Param>,
    /// `None` 表示返回 `()`；`Some(Type::Never)` 表示 `!`
    pub ret: Option<Type>,
    pub body: Block,
    /// `extern "C" fn f(...) Ret` 只声明、没有函数体
    pub is_decl: bool,
    pub span: Span,
}

/// 方法接收者（D19 关键字 `self` 的三种形态；D65 先在语法层落地）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receiver {
    /// `self`
    Value,
    /// `&self`
    Ref,
    /// `&mut self`
    RefMut,
}

/// `trait Name { fn m(&self, ...) -> R ... }`（D65）
///
/// v1 语法先落地：只有方法签名（没有默认实现、没有关联类型/常量、没有泛型）。
#[derive(Clone, Debug, PartialEq)]
pub struct TraitDecl {
    pub attrs: Vec<Attr>,
    pub name: String,
    /// GL-04b：trait 类型参数（v1 解析后由 mono 报 E-UNSUPPORTED；用户 trait bound 后续片）。
    pub type_params: Vec<TypeParam>,
    pub methods: Vec<MethodSig>,
    pub span: Span,
}

/// trait 里的一条方法签名（v1 没有默认实现）。
#[derive(Clone, Debug, PartialEq)]
pub struct MethodSig {
    pub name: String,
    /// 2027-01-03 GL-11c R12：trait 方法是否声明为 `unsafe fn`。
    pub is_unsafe: bool,
    /// 2027-01-03 GL-11c R12：trait 默认方法体；None = 仅签名。
    pub body: Option<Block>,
    /// GL-04b：trait 方法的方法级类型参数（`fn m<T>(&self, x: T) T`）。
    pub type_params: Vec<TypeParam>,
    pub receiver: Option<Receiver>,
    pub params: Vec<Param>,
    pub ret: Option<Type>,
    pub span: Span,
}

/// `impl Trait for Type { ... }` 或 `impl Type { ... }`（D65 语法先落地）。
#[derive(Clone, Debug, PartialEq)]
pub struct ImplDecl {
    pub attrs: Vec<Attr>,
    /// GL-04b：`impl<T> ...` 的类型参数（空 = 普通 impl）。
    pub type_params: Vec<TypeParam>,
    /// `impl Trait for T` → `Some("Trait")`；`impl T`（固有 impl）→ `None`
    pub trait_name: Option<String>,
    /// 泛型 trait 实参（`impl Show<i64> for Leaf` → `[i64]`；非泛型 trait 为空）。
    pub trait_args: Vec<Type>,
    pub self_ty: Type,
    pub methods: Vec<FnDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructDecl {
    pub attrs: Vec<Attr>,
    pub name: String,
    /// GL-04b 类型参数（`<T, U>`；mono 前置 pass 实例化；旧 resolve 仍保留未实现拒绝）
    pub type_params: Vec<TypeParam>,
    pub fields: Vec<FieldDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnumDecl {
    pub attrs: Vec<Attr>,
    pub name: String,
    /// GL-04b 类型参数（`<T, U>`；mono 前置 pass 实例化；旧 resolve 仍保留未实现拒绝）
    pub type_params: Vec<TypeParam>,
    pub variants: Vec<VariantDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VariantDecl {
    pub name: String,
    /// 单元变体为空；`Busy(u32)` 有一个字段
    pub fields: Vec<Type>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldDecl {
    pub name: String,
    pub ty: Type,
    /// OQ-U-05：位域宽度（`field: u8 : 3`）；`None` = 普通字段。v1 语法/校验先落，语义见 06/19。
    pub bit_width: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConstDecl {
    pub attrs: Vec<Attr>,
    pub name: String,
    pub ty: Type,
    pub value: Expr,
    pub span: Span,
}

// ---------------------------------------------------------------- 类型

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarTy {
    I8,
    I16,
    I32,
    I64,
    Isize,
    U8,
    U16,
    U32,
    U64,
    Usize,
    F32,
    F64,
    Bool,
    Char,
}

impl ScalarTy {
    pub fn from_keyword(s: &str) -> Option<Self> {
        use ScalarTy::*;
        Some(match s {
            "i8" => I8,
            "i16" => I16,
            "i32" => I32,
            "i64" => I64,
            "isize" => Isize,
            "u8" => U8,
            "u16" => U16,
            "u32" => U32,
            "u64" => U64,
            "usize" => Usize,
            "f32" => F32,
            "f64" => F64,
            "bool" => Bool,
            "char" => Char,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        use ScalarTy::*;
        match self {
            I8 => "i8",
            I16 => "i16",
            I32 => "i32",
            I64 => "i64",
            Isize => "isize",
            U8 => "u8",
            U16 => "u16",
            U32 => "u32",
            U64 => "u64",
            Usize => "usize",
            F32 => "f32",
            F64 => "f64",
            Bool => "bool",
            Char => "char",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    /// `!`（never）：函数永不返回
    Never,
    Scalar(ScalarTy),
    Ref {
        mutable: bool,
        inner: Box<Type>,
    },
    Ptr {
        mutable: bool,
        inner: Box<Type>,
    },
    Named(String),
    /// `Cap<T>`：能力句柄，不可复制、不可构造
    Cap(Box<Type>),
    /// `[T; N]`（N = 常量表达式；GL-11a R3 起支持顶层 `const` 名，R4 起支持任意常量表达式）
    Array {
        elem: Box<Type>,
        len: Box<Expr>,
    },
    /// `[T]`（L8 切片类型；v1 只经 `&[T]` 使用，语义在 C3 落地）
    Slice {
        elem: Box<Type>,
    },
    /// `AtomicU32` / `AtomicU64`（L8b 原子整数；v1 只有无符号名）
    Atomic {
        bits: u16,
    },
    /// `str`（L8b-5：字符串切片，胖指针 {ptr, len}）
    Str,
    /// `String`（L8b-6：堆上字符串 {ptr, len, cap}）
    String,
    /// `fn(A, B) -> R` 函数指针类型（L9a）
    Fn {
        params: Vec<Type>,
        ret: Box<Type>,
        /// 2027-01-03 GL-11c R12：函数指针是否指向 `unsafe fn`（调用需 unsafe 上下文）。
        is_unsafe: bool,
    },
    /// 泛型类型应用：`Result<i64, i64>`、`Option<u8>`（L8c；实参留给 HIR 实例化）
    Generic {
        name: String,
        args: Vec<Type>,
    },
    /// `dyn Trait`（D67：trait object 类型；语法先落地，语义 S2 待做）
    Dyn {
        trait_name: String,
        trait_args: Vec<Type>,
    },
    /// `dyn Fn(A) -> R`（D67 S3：可调用的 trait object；语法先落地，语义待做）
    DynFn {
        params: Vec<Type>,
        ret: Box<Type>,
    },
    /// `()` 是空元组
    Tuple(Vec<Type>),
    /// GL-11a/OQ-U-06：泛型实参位置的常量表达式（`Buffer<4>`、`f::<N + 1>`）；只在泛型实参里合法，
    /// 由 mono 按模板参数种类求值（const 参数）或报错（类型实参位置）。
    Const(Box<Expr>),
    Error,
}

// ---------------------------------------------------------------- 语句

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Pat {
    Ident {
        name: String,
        mutable: bool,
    },
    /// `_`
    Wild,
    /// B2-R6：元组解构模式 `(a, b)`（≥2 项；元素 = Ident（可 `mut`）/ `_` / 嵌套 Tuple）。
    Tuple {
        elems: Vec<Pat>,
        span: Span,
    },
    /// GL-11c（2027-01-01）：`Box(pat)` 模式——移动盒内值并释放外壳（`box_take`）；
    /// `pat` 可为 `[mut] x` / `_` / 元组模式 / 嵌套 `Box(...)`。
    Box {
        inner: Box<Pat>,
        span: Span,
    },
    /// 2027-01-01 GL-04f：`let S { x, y } = s`（具名结构体字段简写）/ `let P(a, b) = p`（元组结构体位置字段）
    /// 的 `let` 解构模式。`tuple` 区分两种语法；`elems` 元素仅 `[mut] ident` / `_`（`_` 仅元组结构体）。
    Struct {
        name: String,
        tuple: bool,
        elems: Vec<Pat>,
        span: Span,
    },
    /// 2027-01-02 GL-04f：具名结构体字段 `字段: 模式`（重命名/嵌套/`字段: _`）。
    /// 仅出现在 `Pat::Struct { tuple: false, .. }` 的 `elems` 中。
    Field {
        name: String,
        pat: Box<Pat>,
        span: Span,
    },
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Let {
        pat: Pat,
        ty: Option<Type>,
        init: Option<Expr>,
        span: Span,
    },
    /// 调用语句（无分号）
    Expr(Expr),
    /// 带分号的表达式语句
    Semi(Expr),
    /// `place = value`
    Assign {
        place: Expr,
        value: Expr,
        span: Span,
    },
    /// `place += value` 等：place **只求值一次**
    AssignOp {
        place: Expr,
        op: BinOp,
        value: Expr,
        span: Span,
    },
    While {
        cond: Expr,
        body: Block,
        span: Span,
    },
    /// `for <var> in <start>..<end> { ... }`（D21：v1 只支持整数范围，不做自定义迭代器）
    For {
        var: String,
        start: Expr,
        end: Expr,
        body: Block,
        span: Span,
    },
    /// `for <var> in <slice> { ... }`（D63：v1 只支持 `&[T]` 切片遍历）
    ForEach {
        var: String,
        iter: Expr,
        body: Block,
        span: Span,
    },
    /// `unsafe { ... }`：只放开"域限制"，不关借用/类型检查
    Unsafe {
        body: Block,
        span: Span,
    },
    /// `unchecked { ... }`：块内整数 +/-/* 假设不溢出（溢出 = UB）。
    /// 是**上下文关键字**（不是关键字表成员），`unchecked` 仍可作普通标识符。
    Unchecked {
        body: Block,
        span: Span,
    },
    If {
        cond: Expr,
        then: Block,
        /// `else` 分支；`else if` 会解析成嵌套的 `If`
        otherwise: Option<Box<Stmt>>,
        span: Span,
    },
    /// GL-04f（GAP-19 条件 3）：`if let <pat> = <scrutinee> { then } [else ...]`。
    /// `pat` 复用 `match` 的单层模式（`_`/变体/字面量）；`else` 分支与 `If` 同形（`else if` 嵌套）。
    IfLet {
        pat: MatchPat,
        scrutinee: Expr,
        /// GL-04f（2027-01-02）：可选守卫 `if let P = e if cond { ... }`；`while let` 同形。
        guard: Option<Expr>,
        then: Block,
        otherwise: Option<Box<Stmt>>,
        span: Span,
    },
    /// GL-04f（GAP-19 条件 3）：`let <pat> = <init> else { <发散块> }`。
    /// `pat` 为 `match` 单层可反驳模式（`E::V(...)` / 字面量 / `_`）；成功时绑定进入**当前**作用域，
    /// 失败时执行 `else_block`（必须发散）。
    LetElse {
        pat: MatchPat,
        init: Expr,
        /// GL-04f（2027-01-02）：可选守卫 `let P = e if cond else { ... }`；守卫可读模式绑定，
        /// 为 false 时执行 `else_block`（与 `if let`/`while let`/`match` 守卫同语义）。
        guard: Option<Expr>,
        else_block: Block,
        span: Span,
    },
    Loop {
        body: Block,
        span: Span,
    },
    Break(Span),
    Continue(Span),
    Return {
        value: Option<Expr>,
        span: Span,
    },
    Error,
}

// ---------------------------------------------------------------- 表达式

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Not,
    Neg,
    Deref,
    Ref,
    RefMut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// `match` 的模式。
#[derive(Clone, Debug, PartialEq)]
pub enum MatchPat {
    /// `_`
    Wild,
    /// `Error::Busy(code)`；`bindings` 里 `None` 表示 `_`
    Variant {
        path: Vec<String>,
        bindings: Vec<Option<String>>,
        span: Span,
    },
    /// GL-04b S4：显式泛型枚举模式 `Maybe::<i64>::Some(v)`（mono 实例化后改写为 Variant）。
    GenericVariant {
        name: String,
        type_args: Vec<Type>,
        variant: String,
        bindings: Vec<Option<String>>,
        span: Span,
    },
    /// 第 256 轮：整数字面量模式（`1i64` / `-1i64` / `5`；`negative` 表示前导 `-`）
    Int {
        value: u64,
        suffix: Option<String>,
        negative: bool,
        span: Span,
    },
    /// 第 256 轮：`bool` 字面量模式（`true` / `false`）
    Bool {
        value: bool,
        span: Span,
    },
    /// 第 256 轮：`char` 字面量模式（`'a'`）
    Char {
        value: char,
        span: Span,
    },
    /// GL-04f（2027-01-02）：`match` 的不可反驳解构模式——元组 `(a, b)` / 元组结构体 `P(a, b)` /
    /// 结构体 `S { x, y }` / `Box(pat)`，复用 `let` 解构的 `Pat`（支持嵌套/`mut`/`_`/`字段: 模式`）。
    /// resolve 去糖为合成临时 + 逐字段绑定；只可与 `_`/解构模式同用。
    Destructure {
        pat: Pat,
        span: Span,
    },
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchArm {
    pub pat: MatchPat,
    /// GL-04f（2027-01-02）：分支守卫 `pat if cond => body`（v1 仅标量字面量/`_` 分支）。
    pub guard: Option<Expr>,
    pub body: Expr,
    pub span: Span,
}

/// GL-11a 主线 R8（2026-12-19）：布局内建（BI-12/13/14；06 §3.3.6）。
///
/// - `size_of::<T>()` / `align_of::<T>()`：编译期常量，走 `layout_of`；
/// - `offset_of(T, field)`：结构体字段偏移（`field_by_name` 的同一来源）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutKind {
    SizeOf,
    AlignOf,
    OffsetOf,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Int {
        value: u64,
        suffix: Option<String>,
        span: Span,
    },
    /// 浮点字面量（规划 §3.8：默认 `f64`，后缀 `f32`/`f64` 覆盖）
    Float {
        value: f64,
        suffix: Option<String>,
        span: Span,
    },
    Char(char, Span),
    Str(String, Span),
    Bool(bool, Span),
    Path(String, Span),
    /// GL-04b：显式泛型路径/turbofish——`f::<T>`（rest 空）或 `Enum::<T>::Variant`（rest=[Variant]）。
    /// `method_type_args` 非空表示关联函数的方法级 turbofish（`Type::method::<T>(..)` 或
    /// `Type::<A>::method::<T>(..)`）。
    /// mono 前置 pass 负责实例化并改写为普通 `Path`/`Variant`；resolve 不应直接看到它。
    GenericPath {
        name: String,
        type_args: Vec<Type>,
        rest: Vec<String>,
        method_type_args: Vec<Type>,
        span: Span,
    },
    /// GL-11a R8：布局内建（`size_of::<T>()` / `align_of::<T>()` / `offset_of(T, field)`）。
    Layout {
        kind: LayoutKind,
        ty: Type,
        field: Option<String>,
        span: Span,
    },
    Unary {
        op: UnOp,
        expr: Box<Expr>,
        span: Span,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    Cast {
        expr: Box<Expr>,
        ty: Type,
        span: Span,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
        span: Span,
    },
    Field {
        base: Box<Expr>,
        name: String,
        span: Span,
    },
    /// `recv.method(args)`（D65：静态分派方法调用；callee 由 checker 按接收者类型解析）
    MethodCall {
        recv: Box<Expr>,
        method: String,
        /// 方法级泛型实参（`recv.method::<T>(...)`）；空表示省略（由 mono 推断）。
        type_args: Vec<Type>,
        args: Vec<Expr>,
        span: Span,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },
    /// 第 237 轮：`v[a..b]` —— `Vec<T>` 切片（`&[T]` 视图；`a <= b <= len`，越界 trap）。
    /// 2027-01-01 GL-04f（GAP-33 F8）：开区间 `v[a..]`/`v[..b]`/`v[..]`——缺省 start/end 为 None。
    Slice {
        base: Box<Expr>,
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
        span: Span,
    },
    Paren(Box<Expr>),
    /// 2027-01-02 GL-04f：块表达式（`match` 分支体 `pat => { ... }` 等）。
    /// v1 块尾值规则照常：块尾必须是 `()`/`!`（不隐式返回值）。
    Block {
        block: Box<Block>,
        span: Span,
    },
    /// 含 `@` 插值的字符串字面量 → 类型 `Format`（规划 §7.7）
    FormatStr {
        parts: Vec<FormatPart>,
        span: Span,
    },
    /// `[v; N]`：重复 N 次（**不**展开成 N 个元素，避免 IR 爆炸；N = 常量表达式，R4 起任意常量表达式）
    Repeat {
        value: Box<Expr>,
        count: Box<Expr>,
        span: Span,
    },
    /// `[a, b, c]`
    ArrayLit {
        elems: Vec<Expr>,
        span: Span,
    },
    /// B2-R5：元组字面量 `(a, b, ...)`（≥2 项；`(e)` 仍是括号）。
    Tuple {
        elems: Vec<Expr>,
        span: Span,
    },
    /// `Error::Busy`——不带括号的变体引用
    Variant {
        path: Vec<String>,
        span: Span,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<MatchArm>,
        span: Span,
    },
    /// `expr?`（L8c G3：错误提前返回；v1 只支持 `Result`）
    Try {
        expr: Box<Expr>,
        span: Span,
    },
    /// `|x: i64| -> i64 { ... }`（L9b：v1 只支持**不捕获环境**的闭包）
    Closure {
        params: Vec<(String, Type)>,
        ret: Box<Type>,
        body: Box<Block>,
        span: Span,
    },
    Asm(AsmExpr),
    Error(Span),
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Int { span, .. }
            | Expr::Float { span, .. }
            | Expr::Char(_, span)
            | Expr::Str(_, span)
            | Expr::Bool(_, span)
            | Expr::Path(_, span)
            | Expr::GenericPath { span, .. }
            | Expr::Layout { span, .. }
            | Expr::Unary { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Cast { span, .. }
            | Expr::Call { span, .. }
            | Expr::Field { span, .. }
            | Expr::MethodCall { span, .. }
            | Expr::Index { span, .. }
            | Expr::Slice { span, .. }
            | Expr::Variant { span, .. }
            | Expr::ArrayLit { span, .. }
            | Expr::FormatStr { span, .. }
            | Expr::Repeat { span, .. }
            | Expr::Match { span, .. }
            | Expr::Tuple { span, .. }
            | Expr::Try { span, .. }
            | Expr::Closure { span, .. }
            | Expr::Block { span, .. }
            | Expr::Error(span) => *span,
            Expr::Paren(inner) => inner.span(),
            Expr::Asm(asm) => asm.span,
        }
    }
}

// ---------------------------------------------------------------- 内联汇编

/// `"x=@x"` 被切成若干段
/// 2027-01-01 GL-04f（GAP-19 条件 1）：`@{}` 整数格式说明符的进制。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatRadix {
    /// 无说明符：十进制（带负号）
    Dec,
    /// `:x` 小写十六进制（按整数类型位宽输出无符号位模式，负数为其补码）
    HexLower,
    /// `:X` 大写十六进制
    HexUpper,
    /// `:b` 二进制
    Bin,
}

/// 格式说明符对齐（v1 仅左/右，空格填充；居中/零填充/自定义填充未做）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatAlign {
    /// 默认：右对齐（`:<W` 可改左对齐）
    Right,
    /// `:<W` 左对齐
    Left,
    /// `:^W` 居中（左 pad = floor(pad/2)，其余在右）
    Center,
}

/// 2027-01-01 GL-04f：`@{}` 格式说明符（`[填充][<|>|^][0][宽度][.精度][x|X|b]`；
/// 整数 v1 支持进制/宽度/对齐/零填充/自定义填充；浮点 v1 支持宽度/对齐/零填充/居中/自定义填充
/// 与精度 `.N`（0..=9），不支持进制；`bool`/`str` v1 支持宽度/对齐/居中/自定义填充（`str` 宽度
/// 按 UTF-8 字节计）；`Display`/用户类型未做）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatSpec {
    pub radix: FormatRadix,
    pub width: Option<u32>,
    pub align: FormatAlign,
    pub zero: bool,
    /// 填充字符（单 ASCII 字节，默认空格 `0x20`；显式填充须配合对齐说明符）。
    pub fill: u8,
    /// 精度（`.N`，0..=9；v1 仅浮点：固定 N 位小数并按 half-up 舍入，保留尾随零）。
    pub precision: Option<u32>,
}

impl FormatSpec {
    /// 无说明符（十进制、无宽度、右对齐）。
    pub const fn plain() -> Self {
        Self {
            radix: FormatRadix::Dec,
            width: None,
            align: FormatAlign::Right,
            zero: false,
            fill: b' ',
            precision: None,
        }
    }
    /// 是否完全无说明符（`@{}` 默认格式）。
    pub fn is_plain(&self) -> bool {
        self.radix == FormatRadix::Dec
            && self.width.is_none()
            && self.align == FormatAlign::Right
            && !self.zero
            && self.fill == b' '
            && self.precision.is_none()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FormatPart {
    /// 原样输出的文本
    Lit(String),
    /// `@name`
    Named(String),
    /// `@{expr}` / `@{expr:spec}`
    Interp { expr: Box<Expr>, spec: FormatSpec },
}

#[derive(Clone, Debug, PartialEq)]
pub struct AsmExpr {
    pub template: String,
    pub operands: Vec<AsmOperand>,
    /// `options(nostack, preserves_flags)`：v1 接受这些提示，
    /// 其中 `pure`/`nomem` 有真实效果（去掉 `sideeffect`），其余是"承诺"。
    pub options: Vec<String>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AsmOperand {
    In {
        reg: String,
        expr: Expr,
    },
    Out {
        reg: String,
        place: Expr,
    },
    InOut {
        reg: String,
        place: Expr,
        expr: Expr,
    },
    LateOut {
        reg: String,
        place: Expr,
    },
    Clobber(String),
}
