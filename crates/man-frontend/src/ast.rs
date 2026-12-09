//! AST：表达式、语句、函数声明（任务 2.2）。
//!
//! - 每个节点都带 [`Span`]，**没有 span 的节点等于不存在**——诊断、LSP 跳转全指着它。
//! - [`ExprKind::Group`] 语义上透明（括号不改变值），保留它只为两类诊断：
//!   `print (x)` 的 W0302、以及「这里多余的括号」这类风格提示。降级到 HIR 时直接剥掉。
//! - [`ExprKind::Error`] 是错误恢复的占位：**已经报过错了**，后续阶段见到它直接跳过，
//!   不要重复报同一个错。

use std::fmt;

use crate::span::Span;
use crate::token::StrPart;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
}

impl UnaryOp {
    pub fn as_str(self) -> &'static str {
        match self {
            UnaryOp::Neg => "-",
            UnaryOp::Not => "!",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Shl,
    Shr,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    BitAnd,
    BitXor,
    BitOr,
    And,
    Or,
}

impl BinaryOp {
    pub fn as_str(self) -> &'static str {
        use BinaryOp::*;
        match self {
            Add => "+",
            Sub => "-",
            Mul => "*",
            Div => "/",
            Rem => "%",
            Shl => "<<",
            Shr => ">>",
            Lt => "<",
            Le => "<=",
            Gt => ">",
            Ge => ">=",
            Eq => "==",
            Ne => "!=",
            BitAnd => "&",
            BitXor => "^",
            BitOr => "|",
            And => "&&",
            Or => "||",
        }
    }
}

/// v0.2 的类型：标量，或**单层**指针。
///
/// 为什么只允许单层：`**u8` 需要递归类型，会打破这里「全部 `Copy`」的性质，
/// 进而牵动 sema / codegen / 内存分析的全部数据结构。等真有需要
/// （比如指针数组）再升级成带类型表的表示。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Scalar(TypeName),
    /// `*T`，`T` 是标量；`*void` 合法但不可解引用
    Ptr(TypeName),
    /// 具名结构体，`u32` 是解析阶段分配的编号
    Struct(u32),
    /// `*Point`：指向结构体的指针
    PtrStruct(u32),
}

impl Type {
    pub fn scalar(self) -> Option<TypeName> {
        match self {
            Type::Scalar(name) => Some(name),
            Type::Ptr(_) | Type::Struct(_) | Type::PtrStruct(_) => None,
        }
    }

    pub fn is_pointer(self) -> bool {
        matches!(self, Type::Ptr(_) | Type::PtrStruct(_))
    }

    /// 指针指向的类型（只有指针有）。
    pub fn pointee(self) -> Option<TypeName> {
        match self {
            Type::Ptr(name) => Some(name),
            Type::Scalar(_) | Type::Struct(_) | Type::PtrStruct(_) => None,
        }
    }
}

impl From<TypeName> for Type {
    fn from(name: TypeName) -> Self {
        Type::Scalar(name)
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Scalar(name) => write!(f, "{}", name.as_str()),
            Type::Ptr(name) => write!(f, "*{}", name.as_str()),
            Type::Struct(id) => write!(f, "<struct #{id}>"),
            Type::PtrStruct(id) => write!(f, "<*struct #{id}>"),
        }
    }
}

/// v0.1 的全部类型名（见语法规范 §2.1）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeName {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    F32,
    F64,
    Bool,
    Str,
    Void,
}

impl TypeName {
    /// 把类型关键字（`"i64"` 等）映射成类型。不是类型关键字就返回 `None`。
    pub fn from_keyword(s: &str) -> Option<Self> {
        use TypeName::*;
        Some(match s {
            "i8" => I8,
            "i16" => I16,
            "i32" => I32,
            "i64" => I64,
            "u8" => U8,
            "u16" => U16,
            "u32" => U32,
            "u64" => U64,
            "f32" => F32,
            "f64" => F64,
            "bool" => Bool,
            "str" => Str,
            "void" => Void,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        use TypeName::*;
        match self {
            I8 => "i8",
            I16 => "i16",
            I32 => "i32",
            I64 => "i64",
            U8 => "u8",
            U16 => "u16",
            U32 => "u32",
            U64 => "u64",
            F32 => "f32",
            F64 => "f64",
            Bool => "bool",
            Str => "str",
            Void => "void",
        }
    }
}

/// 两种调用形态：`f a, b`（裸）与 `f(a, b)`（括号，紧贴）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallStyle {
    Bare,
    Bracket,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    Int(i64),
    Float(f64),
    Bool(bool),
    /// v0.2：空指针字面量。没有自己的类型，落位到上下文里的 `*T`
    Null,
    /// 字符串字面量（插值段已经由词法器切好）
    Str(Vec<StrPart>),
    Ident(String),
    /// `&x`：取变量地址（v0.2 只允许变量，不允许临时值）
    AddrOf(String),
    /// `*p`：解引用（必须在 `unsafe` 块内）
    Deref(Box<Expr>),
    /// `p.x`：结构体字段访问
    Field {
        base: Box<Expr>,
        name: String,
    },
    /// `p[i]`：下标，等价于 `*(p + i)`
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Cast {
        operand: Box<Expr>,
        ty: Type,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
        style: CallStyle,
    },
    /// 括号（语义透明，仅用于诊断）
    Group(Box<Expr>),
    /// 已经报过错，占位
    Error,
}

/// 赋值目标（"位置"）：变量，或通过指针写入。
///
/// v0.2 只有这两种；以后有结构体字段、数组元素时在这里扩展。
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Var(String),
    /// `*p = v`
    Deref(Expr),
    /// `s.x = v`
    Field {
        base: Expr,
        name: String,
    },
    /// `p[i] = v`
    Index {
        base: Expr,
        index: Expr,
    },
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Place::Var(name) => write!(f, "{name}"),
            Place::Deref(inner) => write!(f, "*{inner}"),
            Place::Field { base, name } => write!(f, "{base}.{name}"),
            Place::Index { base, index } => write!(f, "{base}[{index}]"),
        }
    }
}

/// 赋值运算符：`=` 与复合赋值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    Set,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl AssignOp {
    pub fn as_str(self) -> &'static str {
        match self {
            AssignOp::Set => "=",
            AssignOp::Add => "+=",
            AssignOp::Sub => "-=",
            AssignOp::Mul => "*=",
            AssignOp::Div => "/=",
            AssignOp::Rem => "%=",
        }
    }
}

/// 一个语句块 `{ ... }`，自带 span（用于作用域与诊断）。
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub span: Span,
}

impl Block {
    pub fn new(stmts: Vec<Stmt>, span: Span) -> Self {
        Self { stmts, span }
    }

    pub fn is_empty(&self) -> bool {
        self.stmts.is_empty()
    }
}

impl fmt::Display for Block {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{")?;
        for stmt in &self.stmts {
            write!(f, " {stmt}")?;
        }
        write!(f, " }}")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

impl Stmt {
    pub fn new(kind: StmtKind, span: Span) -> Self {
        Self { kind, span }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StmtKind {
    /// `let` / `let mut`，v0.1 **必须**带初始值
    Let {
        mutable: bool,
        name: String,
        ty: Option<Type>,
        init: Expr,
    },
    Assign {
        target: Place,
        op: AssignOp,
        value: Expr,
    },
    Print(Expr),
    If {
        cond: Expr,
        then: Block,
        /// `else` 分支：要么是块，要么是另一条 `if`（即 else-if 链）
        else_branch: Option<Box<Stmt>>,
    },
    While {
        cond: Expr,
        body: Block,
    },
    For {
        var: String,
        from: Expr,
        to: Expr,
        body: Block,
    },
    Return(Option<Expr>),
    Break,
    Continue,
    /// 独立的块语句 `{ ... }`，用于显式限定作用域
    Block(Block),
    /// `unsafe { ... }`：危险操作的声明性边界（v0.2 第 3 步只做作用域）
    Unsafe(Block),
    /// `volatile { ... }`：块内的指针访问是硬件 I/O，不许优化（v0.5）
    Volatile(Block),
    /// 函数调用作为语句（v0.5）：只用于无返回值的函数
    ExprStmt(Expr),
    /// 已经报过错，占位
    Error,
}

impl fmt::Display for Stmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            StmtKind::Let {
                mutable,
                name,
                ty,
                init,
            } => {
                write!(f, "(let ")?;
                if *mutable {
                    write!(f, "mut ")?;
                }
                write!(f, "{name}")?;
                if let Some(ty) = ty {
                    write!(f, ": {ty}")?;
                }
                write!(f, " = {init})")
            }
            StmtKind::Assign { target, op, value } => {
                write!(f, "({} {target} {value})", op.as_str())
            }
            StmtKind::Print(expr) => write!(f, "(print {expr})"),
            StmtKind::If {
                cond,
                then,
                else_branch,
            } => {
                write!(f, "(if {cond} {then}")?;
                if let Some(branch) = else_branch {
                    write!(f, " {branch}")?;
                }
                write!(f, ")")
            }
            StmtKind::While { cond, body } => write!(f, "(while {cond} {body})"),
            StmtKind::For {
                var,
                from,
                to,
                body,
            } => write!(f, "(for {var} {from} {to} {body})"),
            StmtKind::Return(None) => write!(f, "(return)"),
            StmtKind::Return(Some(expr)) => write!(f, "(return {expr})"),
            StmtKind::Break => write!(f, "(break)"),
            StmtKind::Continue => write!(f, "(continue)"),
            StmtKind::Block(block) => write!(f, "{block}"),
            StmtKind::Unsafe(block) => write!(f, "(unsafe {block})"),
            StmtKind::Volatile(block) => write!(f, "(volatile {block})"),
            StmtKind::ExprStmt(expr) => write!(f, "(call-stmt {expr})"),
            StmtKind::Error => write!(f, "<error>"),
        }
    }
}

/// `1 + 2 * 3` → `(+ 1 (* 2 3))`，`f(1, 2)` → `(call* f 1 2)`。
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ExprKind::Int(v) => write!(f, "{v}"),
            ExprKind::Float(v) => write!(f, "{v}"),
            ExprKind::Bool(v) => write!(f, "{v}"),
            ExprKind::Null => write!(f, "null"),
            ExprKind::Str(parts) => {
                write!(f, "\"")?;
                for part in parts {
                    match part {
                        StrPart::Text(t) => write!(f, "{t}")?,
                        StrPart::Interp(n) => write!(f, "@{n}")?,
                    }
                }
                write!(f, "\"")
            }
            ExprKind::Ident(name) => write!(f, "{name}"),
            ExprKind::AddrOf(name) => write!(f, "(addr {name})"),
            ExprKind::Deref(inner) => write!(f, "(deref {inner})"),
            ExprKind::Field { base, name } => write!(f, "(field {base} {name})"),
            ExprKind::Index { base, index } => write!(f, "(index {base} {index})"),
            ExprKind::Unary { op, operand } => write!(f, "({} {operand})", op.as_str()),
            ExprKind::Binary { op, lhs, rhs } => {
                write!(f, "({} {lhs} {rhs})", op.as_str())
            }
            ExprKind::Cast { operand, ty } => write!(f, "(as {operand} {ty})"),
            ExprKind::Call {
                callee,
                args,
                style,
            } => {
                let tag = match style {
                    CallStyle::Bare => "call",
                    CallStyle::Bracket => "call*",
                };
                write!(f, "({tag} {callee}")?;
                for arg in args {
                    write!(f, " {arg}")?;
                }
                write!(f, ")")
            }
            ExprKind::Group(inner) => write!(f, "(group {inner})"),
            ExprKind::Error => write!(f, "<error>"),
        }
    }
}

/// 函数参数：`name: ty`。参数一律不可变（见语法规范 §2.3）。
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

impl fmt::Display for Param {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.name, self.ty)
    }
}

/// 函数声明：
/// ```man
/// fn add a: i64, b: i64 -> i64 { return a + b }
/// fn add(a: i64, b: i64) -> i64 { return a + b }   # 括号写法等价
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct FnDecl {
    pub name: String,
    pub params: Vec<Param>,
    /// 省略即为 `-> void`
    pub ret: Option<Type>,
    pub body: Block,
    pub span: Span,
}

impl fmt::Display for FnDecl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(fn {} (", self.name)?;
        for (i, p) in self.params.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{p}")?;
        }
        write!(f, ")")?;
        if let Some(ret) = self.ret {
            write!(f, " -> {ret}")?;
        }
        write!(f, " {})", self.body)
    }
}

/// 内存预算声明：`budget 8KB`。
///
/// 解析阶段就把单位换算成字节，后面 sema 的峰值内存分析只需要比大小。
#[derive(Clone, Debug, PartialEq)]
pub struct BudgetDecl {
    /// 已换算成字节
    pub bytes: u64,
    pub span: Span,
}

impl fmt::Display for BudgetDecl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(budget {})", self.bytes)
    }
}

/// 顶层项：函数声明、内存预算，或一条可执行语句（没有 `fn main` 时就是隐式 main 的语句）。
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Fn(FnDecl),
    Budget(BudgetDecl),
    Stmt(Stmt),
    /// v0.3：`struct Name { field: Type, ... }`
    Struct(StructDecl),
    /// 已经报过错，占位
    Error,
}

/// 结构体字段：`name: Type`。
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

/// 结构体声明。字段顺序即内存布局顺序（见 structs-v0.3-draft §5）。
#[derive(Clone, Debug, PartialEq)]
pub struct StructDecl {
    pub name: String,
    /// 解析阶段分配的编号
    pub id: u32,
    pub fields: Vec<Field>,
    pub span: Span,
}

impl fmt::Display for StructDecl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(struct {} (", self.name)?;
        for (i, field) in self.fields.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}: {}", field.name, field.ty)?;
        }
        write!(f, "))")
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Item::Fn(decl) => write!(f, "{decl}"),
            Item::Budget(decl) => write!(f, "{decl}"),
            Item::Stmt(stmt) => write!(f, "{stmt}"),
            Item::Struct(decl) => write!(f, "{decl}"),
            Item::Error => write!(f, "<error>"),
        }
    }
}

/// 一个完整的 `.man` 文件。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Program {
    pub items: Vec<Item>,
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, item) in self.items.iter().enumerate() {
            if i > 0 {
                write!(f, " ")?;
            }
            write!(f, "{item}")?;
        }
        Ok(())
    }
}
