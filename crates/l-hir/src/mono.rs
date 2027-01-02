//! GL-04b（用户泛型）：**AST 级单态化前置 pass**。
//!
//! 位置：`parse → mono（本模块）→ resolve_with_libs → check → lower → emit`。
//! 做法：在 resolve 之前把泛型函数/类型/impl 的模板按**显式实参**（turbofish
//! `f::<T>(...)`/`Name::<T>(...)`/`Enum::<T>::Variant`）实例化成具体 AST 声明，
//! 实参替换后走既有 resolve/check/MIR/codegen，不改 `TyData`/MIR 指令/codegen 主结构。
//!
//! v1 约束（S1 切片）：
//! - 泛型函数（`fn f<T>(x: T) T`）+ 显式 turbofish 调用；去重、预算 `E-MONO-BUDGET`、mangling `l.<f>$<args>`。
//! - 泛型 struct/enum/impl/trait 在 S2/S3/S4 切片实现；本切片遇到时给明确 `E-UNSUPPORTED`（struct/enum 留给 resolve 既有拒绝）。
//! - 约束 `T: Copy/Send/Sync`（内建谓词）或已声明的非泛型 trait（按 impl 匹配求解）：
//!   不满足报 `E-TRAIT-BOUND`；未知/泛型 trait 约束报 `E-UNSUPPORTED`。
//! - 预算（S5）：实例数 4096 / 单泛型 256 / 估算 IR 体量 8MiB（`E-MONO-BUDGET`；环境变量可覆盖）。

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};

use l_frontend::ast::{
    self, Block, Expr, FnDecl, ImplDecl, Item, MatchArm, MatchPat, Pat, Stmt, StructDecl,
    TraitDecl, Type,
};
use l_frontend::{codes, Diagnostic, Span};

/// 06 §3.4.3 / D26 建议默认：每 crate 单态化实例数上限。
pub const DEFAULT_MAX_INSTANCES: u32 = 4096;
/// 06 §3.4.3 / D26 建议默认：单个泛型声明的实例数上限。
pub const DEFAULT_MAX_PER_GENERIC: u32 = 256;

pub struct MonoResult {
    pub program: ast::Program,
    pub diags: Vec<Diagnostic>,
}

fn env_u32(key: &str, default: u32) -> u32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(default)
}

/// 2027-01-03 GL-11c R12：内置泛型类型的 type 参数形状（供 `impl<T> Trait for Vec<T>` 等
/// 泛型 trait impl 按具体实参实例化；此前 mono 只对用户泛型 struct/enum 调用
/// `instantiate_impls_for`，内置泛型的泛型 impl 永不实例化）。
fn builtin_generic_params(name: &str) -> Option<Vec<ast::TypeParam>> {
    let count = match name {
        "Vec" | "Box" | "Option" | "UserPtr" | "UserSlice" | "Volatile" | "Mmio" | "Shared"
        | "SpinLock" | "Once" | "AtomicPtr" => 1usize,
        "Result" | "HashMap" => 2usize,
        _ => return None,
    };
    let mut out = Vec::new();
    for i in 0..count {
        out.push(ast::TypeParam {
            name: if i == 0 {
                "T".to_string()
            } else {
                "U".to_string()
            },
            bounds: Vec::new(),
            is_const: false,
            const_ty: None,
            default_ty: None,
            default: None,
            span: Span::empty(0),
        });
    }
    Some(out)
}

/// 泛型实例的 mangling 后缀（D31：实参后缀 + 转义；`$` 不是 Man 标识符字符）。
fn escape_ident(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push_str(&format!("_u{:x}_", ch as u32));
        }
    }
    out
}

fn expr_key(e: &Expr) -> String {
    match e {
        // 2027-01-02 GL-11a：整数字面量的类型身份按数值归一（`N`/`N as usize` 与无后缀同值同键；
        // 后缀只影响类型检查，不改变 const 值的实例身份）。
        Expr::Int { value, .. } => value.to_string(),
        Expr::Bool(b, _) => b.to_string(),
        Expr::Char(c, _) => format!("c{}", *c as u32),
        // 2027-01-02 GL-11a：浮点 const 值的类型身份按位型 + 宽度后缀稳定编码（不含 Span）。
        Expr::Float { value, suffix, .. } => {
            format!(
                "fl{:016x}{}",
                value.to_bits(),
                suffix.as_deref().unwrap_or("")
            )
        }
        Expr::Path(n, _) => format!("p{}", escape_ident(n)),
        // 2027-01-02 GL-11a：有符号 const 值归一化后是 `-Ni*`（`Unary Neg`）；类型身份必须按值稳定，
        // 不能落入下面的 Debug 哈希（Debug 含 Span 偏移，同一值在不同调用点会得到不同实例名）。
        Expr::Paren(inner) => expr_key(inner),
        Expr::Unary {
            op: ast::UnOp::Neg,
            expr,
            ..
        } => format!("-{}", expr_key(expr)),
        Expr::Unary {
            op: ast::UnOp::Not,
            expr,
            ..
        } => format!("!{}", expr_key(expr)),
        // 2027-01-02 GL-11a：非标量 const 值（结构体/枚举/元组/数组构造）的稳定结构键（含 Span 排除）。
        Expr::Call { callee, args, .. } => format!(
            "call({},{})",
            expr_key(callee),
            args.iter().map(expr_key).collect::<Vec<_>>().join(",")
        ),
        Expr::Variant { path, .. } => {
            format!("var({})", path.join("::"))
        }
        Expr::Field { base, name, .. } => {
            format!("fld({}.{})", expr_key(base), escape_ident(name))
        }
        Expr::Index { base, index, .. } => {
            format!("idx({}[{}])", expr_key(base), expr_key(index))
        }
        Expr::Tuple { elems, .. } => format!(
            "tup({})",
            elems.iter().map(expr_key).collect::<Vec<_>>().join(",")
        ),
        Expr::ArrayLit { elems, .. } => format!(
            "arr({})",
            elems.iter().map(expr_key).collect::<Vec<_>>().join(",")
        ),
        Expr::Repeat { value, count, .. } => {
            format!("rep({};{})", expr_key(value), expr_key(count))
        }
        other => {
            // 非字面量常量表达式：稳定 FNV-1a over Debug 文本（只用于 mangling 区分）。
            let text = format!("{other:?}");
            let mut h: u64 = 0xcbf29ce484222325;
            for b in text.as_bytes() {
                h ^= *b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
            format!("x{h:016x}")
        }
    }
}

/// AST 类型 → mangling 片段（与单态化键同源；结构相同 → 串相同）。
pub fn mangle_type(t: &Type) -> String {
    match t {
        Type::Never => "never".to_string(),
        Type::Scalar(s) => s.as_str().to_string(),
        Type::Ref { mutable, inner } => {
            format!(
                "{}${}",
                if *mutable { "R" } else { "r" },
                mangle_type(inner)
            )
        }
        Type::Ptr { mutable, inner } => {
            format!(
                "{}${}",
                if *mutable { "P" } else { "p" },
                mangle_type(inner)
            )
        }
        Type::Named(n) => escape_ident(n),
        Type::Cap(inner) => format!("cap${}", mangle_type(inner)),
        Type::Array { elem, len } => format!("a${}${}", expr_key(len), mangle_type(elem)),
        Type::Slice { elem } => format!("s${}", mangle_type(elem)),
        Type::Atomic { bits } => format!("at{bits}"),
        Type::Str => "str".to_string(),
        Type::String => "String".to_string(),
        Type::Fn {
            params,
            ret,
            is_unsafe,
        } => format!(
            "{}${}${}",
            if *is_unsafe { "ufn" } else { "fn" },
            params.iter().map(mangle_type).collect::<Vec<_>>().join("$"),
            mangle_type(ret)
        ),
        Type::Generic { name, args } => format!(
            "g${}${}",
            escape_ident(name),
            args.iter().map(mangle_type).collect::<Vec<_>>().join("$")
        ),
        Type::Dyn { trait_name, .. } => format!("dyn${}", escape_ident(trait_name)),
        Type::DynFn { params, ret } => format!(
            "dfn${}${}",
            params.iter().map(mangle_type).collect::<Vec<_>>().join("$"),
            mangle_type(ret)
        ),
        Type::Tuple(items) => {
            if items.is_empty() {
                "t".to_string()
            } else {
                format!(
                    "t${}",
                    items.iter().map(mangle_type).collect::<Vec<_>>().join("$")
                )
            }
        }
        Type::Const(e) => format!("k{}", expr_key(e)),
        Type::Error => "err".to_string(),
    }
}

fn subst_type(t: &Type, map: &HashMap<String, Type>) -> Type {
    match t {
        Type::Named(n) => map.get(n).cloned().unwrap_or_else(|| t.clone()),
        Type::Ref { mutable, inner } => Type::Ref {
            mutable: *mutable,
            inner: Box::new(subst_type(inner, map)),
        },
        Type::Ptr { mutable, inner } => Type::Ptr {
            mutable: *mutable,
            inner: Box::new(subst_type(inner, map)),
        },
        Type::Cap(inner) => Type::Cap(Box::new(subst_type(inner, map))),
        Type::Array { elem, len } => Type::Array {
            elem: Box::new(subst_type(elem, map)),
            len: len.clone(),
        },
        Type::Slice { elem } => Type::Slice {
            elem: Box::new(subst_type(elem, map)),
        },
        Type::Fn {
            params,
            ret,
            is_unsafe,
        } => Type::Fn {
            params: params.iter().map(|p| subst_type(p, map)).collect(),
            ret: Box::new(subst_type(ret, map)),
            is_unsafe: *is_unsafe,
        },
        Type::Generic { name, args } => Type::Generic {
            name: name.clone(),
            args: args.iter().map(|a| subst_type(a, map)).collect(),
        },
        Type::DynFn { params, ret } => Type::DynFn {
            params: params.iter().map(|p| subst_type(p, map)).collect(),
            ret: Box::new(subst_type(ret, map)),
        },
        Type::Tuple(items) => Type::Tuple(items.iter().map(|i| subst_type(i, map)).collect()),
        // 其余（Never/Scalar/Atomic/Str/String/Dyn/Error）无类型参数
        other => other.clone(),
    }
}

/// GL-11a（2027-01-01）：类型参数默认值的前向引用检查——默认类型里是否出现 `name`（类型参数名）。
/// 只查类型位置（`Named`/`Generic` 实参/引用/指针/数组元素/元组/函数指针）；数组长度表达式不查。
fn type_expr_mentions(t: &Type, name: &str) -> bool {
    match t {
        Type::Named(n) => n == name,
        Type::Ref { inner, .. } | Type::Ptr { inner, .. } | Type::Cap(inner) => {
            type_expr_mentions(inner, name)
        }
        Type::Array { elem, .. } | Type::Slice { elem } => type_expr_mentions(elem, name),
        Type::Fn { params, ret, .. } | Type::DynFn { params, ret } => {
            params.iter().any(|p| type_expr_mentions(p, name)) || type_expr_mentions(ret, name)
        }
        Type::Generic { args, .. } => args.iter().any(|a| type_expr_mentions(a, name)),
        Type::Tuple(items) => items.iter().any(|i| type_expr_mentions(i, name)),
        _ => false,
    }
}

/// 2027-01-02 GL-04b/GL-11a：const 默认值表达式是否引用了给定标识符（前向引用检查用）。
fn expr_mentions_ident(e: &Expr, name: &str) -> bool {
    match e {
        Expr::Path(n, _) => n == name,
        Expr::GenericPath {
            name: n,
            rest,
            type_args,
            method_type_args,
            ..
        } => {
            n == name
                || rest.iter().any(|r| r == name)
                || type_args.iter().any(|t| type_expr_mentions(t, name))
                || method_type_args.iter().any(|t| type_expr_mentions(t, name))
        }
        Expr::Int { .. }
        | Expr::Float { .. }
        | Expr::Char(..)
        | Expr::Str(..)
        | Expr::Bool(..)
        | Expr::Variant { .. }
        | Expr::Block { .. }
        | Expr::Asm(_)
        | Expr::Error(..) => false,
        Expr::Layout { ty, .. } => type_expr_mentions(ty, name),
        Expr::Unary { expr, .. }
        | Expr::Field { base: expr, .. }
        | Expr::Try { expr, .. }
        | Expr::Paren(expr) => expr_mentions_ident(expr, name),
        Expr::Binary { lhs, rhs, .. } => {
            expr_mentions_ident(lhs, name) || expr_mentions_ident(rhs, name)
        }
        Expr::Cast { expr, ty, .. } => {
            expr_mentions_ident(expr, name) || type_expr_mentions(ty, name)
        }
        Expr::Call { callee, args, .. } => {
            expr_mentions_ident(callee, name) || args.iter().any(|a| expr_mentions_ident(a, name))
        }
        Expr::MethodCall {
            recv,
            type_args,
            args,
            ..
        } => {
            expr_mentions_ident(recv, name)
                || type_args.iter().any(|t| type_expr_mentions(t, name))
                || args.iter().any(|a| expr_mentions_ident(a, name))
        }
        Expr::Index { base, index, .. } => {
            expr_mentions_ident(base, name) || expr_mentions_ident(index, name)
        }
        Expr::Slice {
            base, start, end, ..
        } => {
            expr_mentions_ident(base, name)
                || start
                    .as_ref()
                    .map_or(false, |s| expr_mentions_ident(s, name))
                || end.as_ref().map_or(false, |e| expr_mentions_ident(e, name))
        }
        Expr::FormatStr { parts, .. } => parts.iter().any(|p| match p {
            ast::FormatPart::Interp { expr, .. } => expr_mentions_ident(expr, name),
            _ => false,
        }),
        Expr::Repeat { value, count, .. } => {
            expr_mentions_ident(value, name) || expr_mentions_ident(count, name)
        }
        Expr::ArrayLit { elems, .. } | Expr::Tuple { elems, .. } => {
            elems.iter().any(|x| expr_mentions_ident(x, name))
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            expr_mentions_ident(scrutinee, name)
                || arms.iter().any(|arm| {
                    arm.guard
                        .as_ref()
                        .map_or(false, |g| expr_mentions_ident(g, name))
                        || expr_mentions_ident(&arm.body, name)
                })
        }
        Expr::Closure { params, ret, .. } => {
            params.iter().any(|(_, t)| type_expr_mentions(t, name)) || type_expr_mentions(ret, name)
        }
    }
}

/// OQ-U-06（2027-01-01）：const 泛型表达式中间值——整数（usize 语义）或比较结果 bool。
/// 2027-01-01 GL-11a：`bool` const 参数绑定也存这里（`Int`/`Bool`）。
#[derive(Clone, Copy, PartialEq, Debug)]
enum ConstArgValue {
    Int(u64),
    /// 2027-01-02 GL-11a：有符号整数常量（`i8`/`i16`/`i32`/`i64` const 参数及其运算）。
    /// `raw` 为按 `bits` 截断的二补码位型，符号值用 `l_types::const_eval::int_sext` 还原。
    SInt {
        raw: u64,
        bits: u16,
        /// 2027-01-02 GL-11a：`isize` 参数/字面量（位宽随目标；代入后保留 `isize` 后缀）。
        isize: bool,
    },
    Bool(bool),
    /// 2027-01-01 GL-11a：字符常量（`'A'`；顶层 const 实参仍须 `as usize`，比较/`as` 可用）。
    Char(char),
    /// 2027-01-01 GL-11a：浮点常量（`v` 已按 `bits` 规整；比较/算术/`as` 可用；顶层仍须 `as usize`）。
    Float {
        v: f64,
        bits: u16,
    },
    /// 2027-01-02 GL-11a：非标量 const 参数（结构体/枚举常量）→ 聚合池 id。
    Agg(u32),
}

impl ConstArgValue {
    fn as_int(self) -> Option<u64> {
        match self {
            Self::Int(v) => Some(v),
            Self::SInt { .. } => None,
            Self::Bool(_) | Self::Char(_) | Self::Float { .. } | Self::Agg(_) => None,
        }
    }
}

/// 2027-01-02 GL-11a：前置 const fn 求值的控制流结果（`return`/尾表达式 = Value）。
enum ConstFnFlow {
    Normal,
    Value(ConstArgValue),
    Break,
    Continue,
}

/// 2027-01-02 GL-11a：前置 const fn 求值的词法作用域环境。
///
/// `undo` 记录每个块里 `let` 声明遮蔽的旧值，块退出时恢复；对已存在绑定（参数/外层局部）的
/// 赋值直接改 `values`，因此跨分支/循环持久，而分支内新声明与遮蔽不会外泄。
struct ConstFnEnv {
    values: HashMap<String, ConstArgValue>,
    undo: Vec<Vec<(String, Option<ConstArgValue>)>>,
}

impl ConstFnEnv {
    fn new() -> Self {
        Self {
            values: HashMap::new(),
            undo: Vec::new(),
        }
    }

    fn push_scope(&mut self) {
        self.undo.push(Vec::new());
    }

    fn pop_scope(&mut self) {
        if let Some(record) = self.undo.pop() {
            for (name, old) in record.into_iter().rev() {
                match old {
                    Some(v) => {
                        self.values.insert(name, v);
                    }
                    None => {
                        self.values.remove(&name);
                    }
                }
            }
        }
    }

    fn declare(&mut self, name: String, v: ConstArgValue) {
        let old = self.values.insert(name.clone(), v);
        if let Some(top) = self.undo.last_mut() {
            top.push((name, old));
        }
    }

    fn assign(&mut self, name: &str, v: ConstArgValue) -> bool {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), v);
            true
        } else {
            false
        }
    }
}

/// 2027-01-02 GL-11a：聚合返回 const fn 符号求值的控制流结果。
enum AggFlow {
    Normal,
    Value(Expr),
    Break,
    Continue,
}

/// 2027-01-02 GL-11a：聚合返回 const fn 符号求值的词法作用域环境（`let` 遮蔽可恢复、
/// 对既有局部的赋值持久）。
struct AggEnv {
    values: HashMap<String, Expr>,
    /// 2027-01-02 GL-11a：引用局部 → 其绑定的地方表达式（`let p = &mut a` → p ↦ `a`），
    /// 供 `*p = v`/`p.f = v`/`p[i] = v` 解引用赋值回写根地方。
    refs: HashMap<String, Expr>,
    /// 2027-01-02 GL-11a：局部绑定到的构造类型实参（`let b: B<4> = B::<4>(x)` → b ↦ [4]），
    /// 供含 const 形参的 impl 的方法调用绑定 `N`。
    tyargs: HashMap<String, Vec<ast::Type>>,
    undo: Vec<Vec<(String, Option<Expr>)>>,
    ref_undo: Vec<Vec<(String, Option<Expr>)>>,
    ty_undo: Vec<Vec<(String, Option<Vec<ast::Type>>)>>,
}

impl AggEnv {
    fn new() -> Self {
        Self {
            values: HashMap::new(),
            refs: HashMap::new(),
            tyargs: HashMap::new(),
            undo: Vec::new(),
            ref_undo: Vec::new(),
            ty_undo: Vec::new(),
        }
    }

    fn push_scope(&mut self) {
        self.undo.push(Vec::new());
        self.ref_undo.push(Vec::new());
        self.ty_undo.push(Vec::new());
    }

    fn pop_scope(&mut self) {
        if let Some(record) = self.undo.pop() {
            for (name, old) in record.into_iter().rev() {
                match old {
                    Some(v) => {
                        self.values.insert(name, v);
                    }
                    None => {
                        self.values.remove(&name);
                    }
                }
            }
        }
        if let Some(record) = self.ref_undo.pop() {
            for (name, old) in record.into_iter().rev() {
                match old {
                    Some(v) => {
                        self.refs.insert(name, v);
                    }
                    None => {
                        self.refs.remove(&name);
                    }
                }
            }
        }
        if let Some(record) = self.ty_undo.pop() {
            for (name, old) in record.into_iter().rev() {
                match old {
                    Some(v) => {
                        self.tyargs.insert(name, v);
                    }
                    None => {
                        self.tyargs.remove(&name);
                    }
                }
            }
        }
    }

    fn declare(&mut self, name: String, v: Expr) {
        let old_ty = self.tyargs.remove(&name);
        if let Some(top) = self.ty_undo.last_mut() {
            top.push((name.clone(), old_ty));
        }
        // 同名遮蔽：普通局部声明同时清掉旧引用别名（按作用域可恢复）。
        let old_ref = self.refs.remove(&name);
        if let Some(top) = self.ref_undo.last_mut() {
            top.push((name.clone(), old_ref));
        }
        let old = self.values.insert(name.clone(), v);
        if let Some(top) = self.undo.last_mut() {
            top.push((name, old));
        }
    }

    fn assign(&mut self, name: &str, v: Expr) -> bool {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), v);
            true
        } else {
            false
        }
    }

    fn declare_ref(&mut self, name: String, place: Expr) {
        let old = self.refs.insert(name.clone(), place);
        if let Some(top) = self.ref_undo.last_mut() {
            top.push((name, old));
        }
    }

    fn declare_tyargs(&mut self, name: String, tys: Vec<ast::Type>) {
        let old = self.tyargs.insert(name.clone(), tys);
        if let Some(top) = self.ty_undo.last_mut() {
            top.push((name, old));
        }
    }
}

/// 2027-01-01 GL-11a：const 参数声明的类型（`usize`/`bool`/`char`；2027-01-02 起含无符号
/// 整数 `u8`/`u16`/`u32`/`u64`、有符号整数 `i8`/`i16`/`i32`/`i64` 与浮点 `f32`/`f64`；
/// parser 拒其它）。
#[derive(Clone, Copy, PartialEq)]
enum ConstParamKind {
    Usize,
    U8,
    U16,
    U32,
    U64,
    I8,
    I16,
    I32,
    I64,
    Isize,
    F32,
    F64,
    Bool,
    Char,
    Agg,
}

fn const_param_kind(p: &ast::TypeParam) -> ConstParamKind {
    match p.const_ty {
        Some(Type::Scalar(ast::ScalarTy::Bool)) => ConstParamKind::Bool,
        Some(Type::Scalar(ast::ScalarTy::Char)) => ConstParamKind::Char,
        Some(Type::Scalar(ast::ScalarTy::U8)) => ConstParamKind::U8,
        Some(Type::Scalar(ast::ScalarTy::U16)) => ConstParamKind::U16,
        Some(Type::Scalar(ast::ScalarTy::U32)) => ConstParamKind::U32,
        Some(Type::Scalar(ast::ScalarTy::U64)) => ConstParamKind::U64,
        Some(Type::Scalar(ast::ScalarTy::I8)) => ConstParamKind::I8,
        Some(Type::Scalar(ast::ScalarTy::I16)) => ConstParamKind::I16,
        Some(Type::Scalar(ast::ScalarTy::I32)) => ConstParamKind::I32,
        Some(Type::Scalar(ast::ScalarTy::I64)) => ConstParamKind::I64,
        Some(Type::Scalar(ast::ScalarTy::Isize)) => ConstParamKind::Isize,
        Some(Type::Scalar(ast::ScalarTy::F32)) => ConstParamKind::F32,
        Some(Type::Scalar(ast::ScalarTy::F64)) => ConstParamKind::F64,
        Some(Type::Named(_)) => ConstParamKind::Agg,
        _ => ConstParamKind::Usize,
    }
}

fn const_kind_name(k: ConstParamKind) -> &'static str {
    match k {
        ConstParamKind::Usize => "usize",
        ConstParamKind::U8 => "u8",
        ConstParamKind::U16 => "u16",
        ConstParamKind::U32 => "u32",
        ConstParamKind::U64 => "u64",
        ConstParamKind::I8 => "i8",
        ConstParamKind::I16 => "i16",
        ConstParamKind::I32 => "i32",
        ConstParamKind::I64 => "i64",
        ConstParamKind::Isize => "isize",
        ConstParamKind::F32 => "f32",
        ConstParamKind::F64 => "f64",
        ConstParamKind::Bool => "bool",
        ConstParamKind::Char => "char",
        ConstParamKind::Agg => "结构体/枚举常量",
    }
}

/// 无符号整数 const 参数（含 `usize`/`u64`）。
fn const_kind_is_int(k: ConstParamKind) -> bool {
    matches!(
        k,
        ConstParamKind::Usize
            | ConstParamKind::U8
            | ConstParamKind::U16
            | ConstParamKind::U32
            | ConstParamKind::U64
    )
}

/// 无符号整数 const 参数的值上限（`usize`/`u64` 为 64 位全集）。
fn const_pointer_max(pointer_bits: u16) -> u64 {
    if pointer_bits >= 64 {
        u64::MAX
    } else {
        (1u64 << pointer_bits) - 1
    }
}

fn const_kind_uint_max(k: ConstParamKind, pointer_bits: u16) -> Option<u64> {
    match k {
        ConstParamKind::U8 => Some(u8::MAX as u64),
        ConstParamKind::U16 => Some(u16::MAX as u64),
        ConstParamKind::U32 => Some(u32::MAX as u64),
        ConstParamKind::Usize => Some(const_pointer_max(pointer_bits)),
        ConstParamKind::U64 => Some(u64::MAX),
        ConstParamKind::Bool
        | ConstParamKind::Char
        | ConstParamKind::I8
        | ConstParamKind::I16
        | ConstParamKind::I32
        | ConstParamKind::I64
        | ConstParamKind::Isize
        | ConstParamKind::F32
        | ConstParamKind::F64
        | ConstParamKind::Agg => None,
    }
}

fn const_uint_fits(k: ConstParamKind, v: u64, pointer_bits: u16) -> bool {
    match const_kind_uint_max(k, pointer_bits) {
        Some(max) => v <= max,
        None => false,
    }
}

/// 有符号整数 const 参数（`i8`/`i16`/`i32`/`i64`；`isize` 暂不支持）。
fn const_kind_sint_bits(k: ConstParamKind, pointer_bits: u16) -> Option<u16> {
    match k {
        ConstParamKind::I8 => Some(8),
        ConstParamKind::I16 => Some(16),
        ConstParamKind::I32 => Some(32),
        ConstParamKind::I64 => Some(64),
        ConstParamKind::Isize => Some(pointer_bits),
        _ => None,
    }
}

/// 浮点 const 参数（`f32`/`f64`）的位宽；`isize`/浮点之外的参数仍按原有种类处理。
fn const_kind_float_bits(k: ConstParamKind) -> Option<u16> {
    match k {
        ConstParamKind::F32 => Some(32),
        ConstParamKind::F64 => Some(64),
        _ => None,
    }
}

/// 浮点字面量 AST（`1.5f32`/`-2.5`/默认值规整结果）→ 按 `bits` 规整后的 `Float`。
/// 显式后缀与目标宽度不一致时返回 `None`（由调用方报“宽度不一致”）。
fn const_float_literal(e: &Expr, bits: u16) -> Option<ConstArgValue> {
    match e {
        Expr::Float { value, suffix, .. } => {
            let want = if bits == 32 { "f32" } else { "f64" };
            if let Some(s) = suffix.as_deref() {
                if s != want {
                    return None;
                }
            }
            Some(ConstArgValue::Float {
                v: l_types::const_eval::float_round(*value, bits),
                bits,
            })
        }
        Expr::Paren(inner) => const_float_literal(inner, bits),
        Expr::Unary {
            op: ast::UnOp::Neg,
            expr,
            ..
        } => match const_float_literal(expr, bits)? {
            ConstArgValue::Float { v, bits } => Some(ConstArgValue::Float { v: -v, bits }),
            _ => None,
        },
        _ => None,
    }
}

/// 把某个值规范化为 `kind` 对应的 `Float`；整数/布尔/字符不能用隐式转换。
fn const_float_normalize(kind: ConstParamKind, v: ConstArgValue) -> Result<ConstArgValue, String> {
    let bits = const_kind_float_bits(kind).unwrap_or(64);
    let name = const_kind_name(kind);
    match v {
        ConstArgValue::Float { v, bits: vb } => {
            if vb != bits {
                return Err(format!(
                    "浮点宽度不一致（需要 {name}，得到 f{vb}；请显式 `as {name}`）"
                ));
            }
            if !v.is_finite() {
                return Err(format!(
                    "浮点 const 参数不能是 NaN/无穷（{name} 需要有限浮点常量）"
                ));
            }
            Ok(ConstArgValue::Float { v, bits: vb })
        }
        other => Err(format!(
            "却得到{}（{name} 参数只接受浮点常量；整数/布尔/字符等请用 `as {name}` 转换）",
            const_value_cn(other)
        )),
    }
}

/// const 值相等性（浮点 const 参数按位型比较，`-0.0` 与 `0.0` 身份不同，与类型 mangling 一致）。
fn const_values_identical(kind: ConstParamKind, a: ConstArgValue, b: ConstArgValue) -> bool {
    if const_kind_float_bits(kind).is_some() {
        return match (a, b) {
            (ConstArgValue::Float { v: x, bits: bx }, ConstArgValue::Float { v: y, bits: by }) => {
                bx == by && x.to_bits() == y.to_bits()
            }
            _ => false,
        };
    }
    a == b
}

/// 有符号整数参数的类型名。
fn const_sint_name(bits: u16) -> &'static str {
    match bits {
        8 => "i8",
        16 => "i16",
        32 => "i32",
        _ => "i64",
    }
}

/// 有符号整数 `bits` 宽的取值范围（含端点）。
fn const_sint_range(bits: u16) -> (i128, i128) {
    let hi = if bits >= 64 {
        i64::MAX as i128
    } else {
        (1i128 << (bits - 1)) - 1
    };
    let lo = -hi - 1;
    (lo, hi)
}

/// 将二补码位型按 `bits` 截断。
fn const_sint_mask(bits: u16) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

/// 把有符号值（i128）规整为 `bits` 宽二补码位型。
fn const_sint_raw(v: i128, bits: u16) -> u64 {
    (v as u64) & const_sint_mask(bits)
}

/// 定宽有符号字面量/类型关键字的位宽（`isize` 由调用方按目标指针位宽单独处理）。
fn const_signed_suffix_bits(s: &str) -> Option<u16> {
    match s {
        "i8" => Some(8),
        "i16" => Some(16),
        "i32" => Some(32),
        "i64" => Some(64),
        _ => None,
    }
}

/// `as` 目标的有符号整数位宽（`i8`/`i16`/`i32`/`i64` 与目标相关的 `isize`）。
fn const_arg_sint_bits(ty: &Type, pointer_bits: u16) -> Option<u16> {
    match ty {
        Type::Scalar(ast::ScalarTy::I8) => Some(8),
        Type::Scalar(ast::ScalarTy::I16) => Some(16),
        Type::Scalar(ast::ScalarTy::I32) => Some(32),
        Type::Scalar(ast::ScalarTy::I64) => Some(64),
        Type::Scalar(ast::ScalarTy::Isize) => Some(pointer_bits),
        Type::Named(n) if n == "isize" => Some(pointer_bits),
        Type::Named(n) => const_signed_suffix_bits(n),
        _ => None,
    }
}

/// `as` 目标是否是 `isize`（结果保留 `isize` 后缀/身份）。
fn const_arg_is_isize(ty: &Type) -> bool {
    matches!(ty, Type::Scalar(ast::ScalarTy::Isize)) || matches!(ty, Type::Named(n) if n == "isize")
}

/// 把某个值规范化为 `kind` 对应的 `SInt`（正整数/无符号位型须在有符号范围内）。
fn const_sint_normalize(
    kind: ConstParamKind,
    v: ConstArgValue,
    pointer_bits: u16,
) -> Result<ConstArgValue, String> {
    let bits = const_kind_sint_bits(kind, pointer_bits).unwrap_or(64);
    let name = const_kind_name(kind);
    let (lo, hi) = const_sint_range(bits);
    let sv = match v {
        ConstArgValue::Int(x) => x as i128,
        ConstArgValue::SInt {
            raw, bits: from, ..
        } => l_types::const_eval::int_sext(raw, from) as i128,
        other => {
            return Err(format!(
                "却得到{}（{} 参数只接受整数常量；其它类型请用 `as` 转换）",
                const_value_cn(other),
                name
            ))
        }
    };
    if sv < lo || sv > hi {
        return Err(format!("值 {sv} 超出 {name} 范围（{lo}..={hi}）"));
    }
    Ok(ConstArgValue::SInt {
        raw: const_sint_raw(sv, bits),
        bits,
        isize: kind == ConstParamKind::Isize,
    })
}

/// 有符号字面量 AST（`5i8`/`-1i64`/默认值规整结果）→ `SInt`（`isize` 标记由参数种类决定）。
fn const_sint_literal(e: &Expr, bits: u16, isize: bool) -> Option<ConstArgValue> {
    let (lo, hi) = const_sint_range(bits);
    match e {
        Expr::Int { value, .. } => {
            let v = *value as i128;
            if v < lo || v > hi {
                return None;
            }
            Some(ConstArgValue::SInt {
                raw: const_sint_raw(v, bits),
                bits,
                isize,
            })
        }
        Expr::Paren(inner) => const_sint_literal(inner, bits, isize),
        Expr::Unary {
            op: ast::UnOp::Neg,
            expr: inner,
            ..
        } => {
            let v = const_int_literal(inner)? as i128;
            let sv = -v;
            if sv < lo || sv > hi {
                return None;
            }
            Some(ConstArgValue::SInt {
                raw: const_sint_raw(sv, bits),
                bits,
                isize,
            })
        }
        _ => None,
    }
}

/// 有符号常量值 → 规整字面量表达式（负数写成 `-Ni*`；`bits` 决定后缀）。
fn const_value_to_expr(v: ConstArgValue, span: Span) -> Expr {
    match v {
        ConstArgValue::Int(n) => Expr::Int {
            value: n,
            suffix: None,
            span,
        },
        ConstArgValue::SInt { raw, bits, isize } => {
            let sv = l_types::const_eval::int_sext(raw, bits) as i128;
            let name = if isize {
                "isize".to_string()
            } else {
                const_sint_name(bits).to_string()
            };
            if sv < 0 {
                Expr::Unary {
                    op: ast::UnOp::Neg,
                    expr: Box::new(Expr::Int {
                        value: (-sv) as u64,
                        suffix: Some(name),
                        span,
                    }),
                    span,
                }
            } else {
                Expr::Int {
                    value: sv as u64,
                    suffix: Some(name),
                    span,
                }
            }
        }
        ConstArgValue::Bool(b) => Expr::Bool(b, span),
        ConstArgValue::Char(c) => Expr::Char(c, span),
        ConstArgValue::Float { v, bits } => Expr::Float {
            value: v,
            suffix: Some(if bits == 32 {
                "f32".to_string()
            } else {
                "f64".to_string()
            }),
            span,
        },
        // 聚合常量值须经 Mono 的聚合池转换（本自由函数无池访问）。
        ConstArgValue::Agg(_) => Expr::Error(span),
    }
}

/// 若比较/算术任一侧是有符号整数，取出按共同位宽符号扩展后的两侧值。
fn const_sint_pair(
    a: ConstArgValue,
    b: ConstArgValue,
) -> Result<Option<(i128, i128, u16, bool)>, String> {
    let to_signed = |v: ConstArgValue, bits: u16| -> Result<i128, String> {
        match v {
            ConstArgValue::SInt {
                raw, bits: from, ..
            } => {
                if from != bits {
                    return Err(
                        "const 表达式有符号整数宽度不一致（需要显式 `as` 转换）".to_string()
                    );
                }
                Ok(l_types::const_eval::int_sext(raw, from) as i128)
            }
            ConstArgValue::Int(x) => {
                let (lo, hi) = const_sint_range(bits);
                if (x as i128) < lo || (x as i128) > hi {
                    return Err(format!(
                        "const 表达式整数 {x} 超出 {} 范围",
                        const_sint_name(bits)
                    ));
                }
                Ok(x as i128)
            }
            _ => Err("const 表达式有符号整数与其它类型混用（需要显式 `as` 转换）".to_string()),
        }
    };
    match (a, b) {
        (
            ConstArgValue::SInt {
                bits: ba,
                isize: ia,
                ..
            },
            ConstArgValue::SInt {
                bits: bb,
                isize: ib,
                ..
            },
        ) => {
            if ba != bb {
                return Err("const 表达式有符号整数宽度不一致（需要显式 `as` 转换）".to_string());
            }
            if ia != ib {
                return Err(
                    "const 表达式 isize 与定宽有符号整数混用（需要显式 `as` 转换）".to_string(),
                );
            }
            Ok(Some((to_signed(a, ba)?, to_signed(b, ba)?, ba, ia)))
        }
        (ConstArgValue::SInt { bits, isize, .. }, _) => Ok(Some((
            to_signed(a, bits)?,
            to_signed(b, bits)?,
            bits,
            isize,
        ))),
        (_, ConstArgValue::SInt { bits, isize, .. }) => Ok(Some((
            to_signed(a, bits)?,
            to_signed(b, bits)?,
            bits,
            isize,
        ))),
        _ => Ok(None),
    }
}

fn const_value_cn(v: ConstArgValue) -> &'static str {
    match v {
        ConstArgValue::Int(_) => "整数",
        ConstArgValue::SInt { .. } => "有符号整数",
        ConstArgValue::Bool(_) => "布尔值",
        ConstArgValue::Char(_) => "字符",
        ConstArgValue::Float { .. } => "浮点数",
        ConstArgValue::Agg(_) => "结构体/枚举常量",
    }
}

/// usize const 参数收到非整数值时的后缀提示（`named`：单名实参 vs 表达式实参）。
fn usize_const_reject(v: ConstArgValue, named: bool) -> String {
    match v {
        ConstArgValue::Bool(_) => {
            if named {
                "布尔值（可 `as usize` 转换）".to_string()
            } else {
                "布尔值（比较结果可写 `(…) as usize`）".to_string()
            }
        }
        ConstArgValue::Char(_) => {
            if named {
                "字符（可 `as usize` 转换）".to_string()
            } else {
                "字符（可 `'A' as usize` 转换）".to_string()
            }
        }
        ConstArgValue::Float { .. } => "浮点数（可 `as usize` 转换）".to_string(),
        ConstArgValue::Int(_) => "整数".to_string(),
        ConstArgValue::SInt { .. } => "有符号整数（可 `as usize` 转换）".to_string(),
        ConstArgValue::Agg(_) => "结构体/枚举常量（非标量 const 参数）".to_string(),
    }
}

/// 2027-01-01 OQ-U-06：const 泛型表达式 `as` 的目标无符号整数位宽（u8/u16/u32/u64/usize；usize 随目标指针位宽）。
fn const_arg_uint_bits(ty: &Type, pointer_bits: u16) -> Option<u16> {
    match ty {
        Type::Scalar(ast::ScalarTy::U8) => Some(8),
        Type::Scalar(ast::ScalarTy::U16) => Some(16),
        Type::Scalar(ast::ScalarTy::U32) => Some(32),
        Type::Scalar(ast::ScalarTy::U64) => Some(64),
        Type::Scalar(ast::ScalarTy::Usize) => Some(pointer_bits),
        Type::Named(n) => match n.as_str() {
            "u8" => Some(8),
            "u16" => Some(16),
            "u32" => Some(32),
            "u64" => Some(64),
            "usize" => Some(pointer_bits),
            _ => None,
        },
        _ => None,
    }
}

/// 2027-01-01 GL-11a：const 泛型表达式 `as` 的浮点目标位宽（f32→32、f64→64）。
fn const_arg_float_target(ty: &Type) -> Option<u16> {
    match ty {
        Type::Scalar(ast::ScalarTy::F32) => Some(32),
        Type::Scalar(ast::ScalarTy::F64) => Some(64),
        Type::Named(n) if n == "f32" => Some(32),
        Type::Named(n) if n == "f64" => Some(64),
        _ => None,
    }
}

/// GL-11a：顶层 const 声明类型 → 浮点位宽提示（声明为 `f32` 的 const 的无后缀浮点字面量按 f32 求值）。
fn const_float_decl_bits(ty: &Type) -> Option<u16> {
    const_arg_float_target(ty)
}

fn const_int_literal(e: &Expr) -> Option<u64> {
    match e {
        Expr::Int { value, .. } => Some(*value),
        Expr::Paren(inner) => const_int_literal(inner),
        _ => None,
    }
}

/// 2027-01-01 GL-11a：`bool` const 实参的字面量（`true`/`false`/括起来）。
fn const_bool_literal(e: &Expr) -> Option<bool> {
    match e {
        Expr::Bool(b, _) => Some(*b),
        Expr::Paren(inner) => const_bool_literal(inner),
        _ => None,
    }
}

/// 2027-01-01 GL-11a：`char` const 实参的字面量（`'A'`/括起来）。
fn const_char_literal(e: &Expr) -> Option<char> {
    match e {
        Expr::Char(c, _) => Some(*c),
        Expr::Paren(inner) => const_char_literal(inner),
        _ => None,
    }
}

#[allow(dead_code)]
fn subst_const_expr(e: &Expr, consts: &HashMap<String, ConstArgValue>) -> Expr {
    match e {
        Expr::Path(n, s) => match consts.get(n) {
            Some(v) => const_value_to_expr(*v, *s),
            _ => Expr::Path(n.clone(), *s),
        },
        Expr::Unary { op, expr, span } => Expr::Unary {
            op: *op,
            expr: Box::new(subst_const_expr(expr, consts)),
            span: *span,
        },
        Expr::Binary { op, lhs, rhs, span } => Expr::Binary {
            op: *op,
            lhs: Box::new(subst_const_expr(lhs, consts)),
            rhs: Box::new(subst_const_expr(rhs, consts)),
            span: *span,
        },
        Expr::Paren(inner) => Expr::Paren(Box::new(subst_const_expr(inner, consts))),
        // 2027-01-01 GL-11a：`B as usize`/`B.0`/`B[0]` 里的 const 参数也要替换（bool 参数常需 `as usize`）。
        Expr::Cast { expr, ty, span } => Expr::Cast {
            expr: Box::new(subst_const_expr(expr, consts)),
            ty: ty.clone(),
            span: *span,
        },
        Expr::Field { base, name, span } => Expr::Field {
            base: Box::new(subst_const_expr(base, consts)),
            name: name.clone(),
            span: *span,
        },
        Expr::Index { base, index, span } => Expr::Index {
            base: Box::new(subst_const_expr(base, consts)),
            index: Box::new(subst_const_expr(index, consts)),
            span: *span,
        },
        Expr::ArrayLit { elems, span } => Expr::ArrayLit {
            elems: elems.iter().map(|x| subst_const_expr(x, consts)).collect(),
            span: *span,
        },
        Expr::Tuple { elems, span } => Expr::Tuple {
            elems: elems.iter().map(|x| subst_const_expr(x, consts)).collect(),
            span: *span,
        },
        Expr::Repeat { value, count, span } => Expr::Repeat {
            value: Box::new(subst_const_expr(value, consts)),
            count: Box::new(subst_const_expr(count, consts)),
            span: *span,
        },
        // 2027-01-02 GL-11a：构造器实参里的 const 参数也要替换（泛型聚合返回 `P(N, N)` →
        // `P(4, 4)`；否则调用方求值剩余字段时会看到未绑定的 `N`）。
        Expr::Call { callee, args, span } => Expr::Call {
            callee: callee.clone(),
            args: args.iter().map(|x| subst_const_expr(x, consts)).collect(),
            span: *span,
        },
        other => other.clone(),
    }
}

/// 2027-01-02 GL-11a：把局部/参数名替换成表达式（聚合返回 const fn 的符号求值用）。
fn subst_expr_map(e: &Expr, locals: &HashMap<String, Expr>) -> Expr {
    match e {
        Expr::Path(n, _) => match locals.get(n) {
            Some(v) => {
                // 2027-01-02 GL-11a：递归展开（引用局部的值里仍含被引用地方的名字，
                // 例如 p ↦ `&mut a`，需继续代入 a 的最新值）。移除已展开名避免自引用环。
                let mut sub_locals = locals.clone();
                sub_locals.remove(n);
                subst_expr_map(v, &sub_locals)
            }
            None => e.clone(),
        },
        Expr::Paren(inner) => Expr::Paren(Box::new(subst_expr_map(inner, locals))),
        Expr::Unary { op, expr, span } => Expr::Unary {
            op: *op,
            expr: Box::new(subst_expr_map(expr, locals)),
            span: *span,
        },
        Expr::Binary { op, lhs, rhs, span } => Expr::Binary {
            op: *op,
            lhs: Box::new(subst_expr_map(lhs, locals)),
            rhs: Box::new(subst_expr_map(rhs, locals)),
            span: *span,
        },
        Expr::Cast { expr, ty, span } => Expr::Cast {
            expr: Box::new(subst_expr_map(expr, locals)),
            ty: ty.clone(),
            span: *span,
        },
        Expr::Call { callee, args, span } => Expr::Call {
            callee: callee.clone(),
            args: args.iter().map(|a| subst_expr_map(a, locals)).collect(),
            span: *span,
        },
        Expr::Field { base, name, span } => Expr::Field {
            base: Box::new(subst_expr_map(base, locals)),
            name: name.clone(),
            span: *span,
        },
        Expr::Index { base, index, span } => Expr::Index {
            base: Box::new(subst_expr_map(base, locals)),
            index: Box::new(subst_expr_map(index, locals)),
            span: *span,
        },
        Expr::Match {
            scrutinee,
            arms,
            span,
        } => Expr::Match {
            scrutinee: Box::new(subst_expr_map(scrutinee, locals)),
            arms: arms
                .iter()
                .map(|a| MatchArm {
                    pat: a.pat.clone(),
                    guard: a.guard.as_ref().map(|g| subst_expr_map(g, locals)),
                    body: subst_expr_map(&a.body, locals),
                    span: a.span,
                })
                .collect(),
            span: *span,
        },
        Expr::ArrayLit { elems, span } => Expr::ArrayLit {
            elems: elems.iter().map(|x| subst_expr_map(x, locals)).collect(),
            span: *span,
        },
        Expr::Tuple { elems, span } => Expr::Tuple {
            elems: elems.iter().map(|x| subst_expr_map(x, locals)).collect(),
            span: *span,
        },
        Expr::Repeat { value, count, span } => Expr::Repeat {
            value: Box::new(subst_expr_map(value, locals)),
            count: Box::new(subst_expr_map(count, locals)),
            span: *span,
        },
        Expr::Slice {
            base,
            start,
            end,
            span,
        } => Expr::Slice {
            base: Box::new(subst_expr_map(base, locals)),
            start: start.as_ref().map(|x| Box::new(subst_expr_map(x, locals))),
            end: end.as_ref().map(|x| Box::new(subst_expr_map(x, locals))),
            span: *span,
        },
        other => other.clone(),
    }
}

/// 2027-01-02 GL-11a：符号求值的枚举构造识别（含 mono 前的 `GenericPath` 形态）。
fn agg_enum_ctor(e: &Expr) -> Option<(Vec<String>, Vec<Expr>)> {
    match e {
        Expr::Variant { path, .. } => Some((path.clone(), Vec::new())),
        Expr::GenericPath { name, rest, .. } if rest.len() == 1 => {
            Some((vec![name.clone(), rest[0].clone()], Vec::new()))
        }
        Expr::Call { callee, args, .. } => match callee.as_ref() {
            Expr::Variant { path, .. } => Some((path.clone(), args.clone())),
            Expr::GenericPath { name, rest, .. } if rest.len() == 1 => {
                Some((vec![name.clone(), rest[0].clone()], args.clone()))
            }
            _ => None,
        },
        _ => None,
    }
}

fn agg_enum_bindings(
    bindings: &[Option<String>],
    args: &[Expr],
) -> Result<HashMap<String, Expr>, String> {
    if bindings.len() != args.len() {
        return Err(format!(
            "枚举变体模式有 {} 个载荷绑定，却匹配 {} 个实参",
            bindings.len(),
            args.len()
        ));
    }
    let mut map = HashMap::new();
    for (b, a) in bindings.iter().zip(args.iter()) {
        if let Some(name) = b {
            map.insert(name.clone(), a.clone());
        }
    }
    Ok(map)
}

#[derive(Clone)]
struct InstType {
    is_enum: bool,
    fields: Vec<Type>,
}

struct Mono<'a> {
    generics: HashMap<String, &'a FnDecl>,
    /// 非泛型顶层函数（隐式泛型实参推断其返回类型用）。
    plain_fns: HashMap<String, &'a FnDecl>,
    /// 2027-01-02 GL-11a：非泛型 `const fn`（const 泛型实参里的简单调用求值用）。
    const_fns: HashMap<String, &'a FnDecl>,
    /// 2027-01-02 GL-11a：非泛型 inherent impl 的 `const fn` 方法（`const` 方法调用求值用）。
    const_methods: HashMap<(String, String), &'a FnDecl>,
    /// 2027-01-02 GL-11a：const 方法/关联函数所属 impl（取 impl 的 const 形参名与顺序，供
    /// `B::<4>::make(x)` 这类含 const 形参的泛型 impl 关联函数绑定实参）。
    const_method_impls: HashMap<(String, String), &'a ImplDecl>,
    generic_structs: HashMap<String, &'a StructDecl>,
    generic_enums: HashMap<String, &'a ast::EnumDecl>,
    diags: Vec<Diagnostic>,
    /// (base fn, 实参 mangling 串) → 实例函数名
    dedup: HashMap<(String, String), String>,
    /// (base 类型, 实参 mangling 串) → 实例类型名
    ty_dedup: HashMap<(String, String), String>,
    queue: VecDeque<(String, String, Vec<Type>, Span)>,
    ty_queue: VecDeque<(String, String, Vec<Type>, Span)>,
    enum_queue: VecDeque<(String, String, Vec<Type>, Span)>,
    generic_impls: Vec<&'a ImplDecl>,
    /// 非泛型 trait 名（可作为用户 trait bound 约束；泛型 trait 声明仍 E-UNSUPPORTED）。
    trait_names: HashSet<String>,
    /// 声明了类型参数的 trait 名（仅用于 bound 诊断，不参与求解）。
    generic_trait_names: HashSet<String>,
    /// 泛型 trait 模板（按实参实例化为 `Trait$args` 具体 trait）。
    generic_traits: HashMap<String, &'a TraitDecl>,
    /// (泛型 trait 基名, 实参 mangling 串) → 具体 trait 名
    trait_dedup: HashMap<(String, String), String>,
    /// 全部 trait impl 模板（`impl Trait for Type`；用户 trait bound 求解用）。
    trait_impls: Vec<&'a ImplDecl>,
    /// inherent impl 上带方法级类型参数的模板（`(impl, method)`）；调用点按接收者/实参实例化。
    method_templates: Vec<(&'a ImplDecl, &'a FnDecl)>,
    /// 非泛型 trait + 非泛型 impl 的方法级泛型方法模板（trait 声明, impl, 方法）。
    trait_method_templates: Vec<(&'a TraitDecl, &'a ImplDecl, &'a FnDecl)>,
    /// 已生成的具体 trait 方法签名（按 trait 名；finalize 时追加到 trait 声明）。
    generated_trait_method_sigs: HashMap<String, Vec<ast::MethodSig>>,
    /// 已生成的具体 trait impl 方法（trait 名, self 类型, 方法）；finalize 时追加到 impl。
    generated_trait_impl_methods: Vec<(String, Type, FnDecl)>,
    /// 已实例化的泛型 impl 模板（按 `&ImplDecl` 地址身份；未实例化模板做轻量检查用）。
    instantiated_generic_impls: HashSet<usize>,
    /// 2027-01-03 GL-11c R12：内置泛型类型（Vec/Box/Option/Result/HashMap 等）的泛型 trait impl
    /// 实例去重：(impl 模板地址, `基名$实参...`)。
    instantiated_builtin_impls: HashSet<(usize, String)>,
    /// 全部 inherent impl（返回类型轻量推断用；含泛型/非泛型 impl）。
    all_inherent_impls: Vec<&'a ImplDecl>,
    /// 已生成的方法实例：(self 类型实例名, 方法名, 方法类型实参 suffix)。
    method_dedup: HashSet<(String, String, String)>,
    /// 2027-01-02 GL-04a（D68-R8）：有 `impl Drop` 的用户类型名（AST 级 Copy 判定用：
    /// Drop 类型一律非 Copy，即使字段全可复制）。
    drop_types: std::collections::HashSet<String>,
    inst_types: HashMap<String, InstType>,
    /// 单态化类型实例名 → (泛型基名, 实参类型)；用户 trait bound 求解时还原 `Wrap$Leaf` → `Wrap<Leaf>`。
    inst_type_sources: HashMap<String, (String, Vec<Type>)>,
    /// 单态化函数实例名 → (泛型基名, 实参类型)；实参期望传播时还原实例签名用。
    inst_fn_sources: HashMap<String, (String, Vec<Type>)>,
    all_structs: HashMap<String, &'a StructDecl>,
    all_enums: HashMap<String, &'a ast::EnumDecl>,
    /// 2027-01-02 GL-04b：全部 trait 声明（未实例化泛型 impl 的 trait 方法与 trait 名轻量检查用）。
    all_traits: HashMap<String, &'a TraitDecl>,
    generated: Vec<Item>,
    generated_types: Vec<Item>,
    generated_impls: Vec<Item>,
    /// 按需生成的泛型 trait 具体实例（append 在 impl 之前）。
    generated_traits: Vec<Item>,
    per_generic: HashMap<String, u32>,
    total: u32,
    max_total: u32,
    max_per_generic: u32,
    budget_reported: bool,
    ctx_span: Span,
    /// 重写函数体期间的轻量局部类型环境（隐式泛型实参推断用；仅含参数与可确定类型的局部）。
    infer_locals: HashMap<String, Type>,
    /// 当前正在重写的 impl 方法的具体 self 类型（供 `self` 接收者推断；顶层函数为 None）。
    current_self_ty: Option<Type>,
    /// 当前表达式位置的期望类型（仅带类型注解的 `let` 初始化顶层消费一次）。
    expected_ty: Option<Type>,
    /// 当前正在重写的函数/方法声明的返回类型（`return` 的期望类型；`!` 不参与）。
    current_ret_ty: Option<Type>,
    max_bytes: usize,
    total_bytes: usize,
    /// 当前实例化上下文的 const 参数值（`N` → 4、`B` → true；2027-01-01 起含 bool）。
    cur_consts: HashMap<String, ConstArgValue>,
    /// 与 `cur_consts` 平行的无符号 const 参数声明类型后缀（`usize`/`u8`/…）：
    /// 代入表达式时保留字面量类型，避免 `N + 1usize` 中 `N` 被默认推断为 i32。
    cur_const_suffixes: HashMap<String, &'static str>,
    /// 顶层 `const NAME: usize = ...` 的值表达式（const 实参求值用）。
    const_defs: HashMap<String, &'a Expr>,
    /// 顶层 `const` 的声明类型（2027-01-01 GL-11a：浮点 const 求值按声明宽度提示，如 `const F: f32 = 0.1`）。
    const_types: HashMap<String, &'a ast::Type>,
    /// 目标指针位宽（32/64）：`usize`/`isize` const 参数的范围、字面量后缀与 `as` 转换按此求值。
    pointer_bits: u16,
    /// 2027-01-02 GL-11a：非标量 const 值池（结构体/枚举构造的规范化表达式）。
    /// `ConstArgValue::Agg(id)` 引用此处；id 按 `类型名#结构键` 互斥驻留、可比较。
    agg_pool: RefCell<Vec<(String, Expr)>>,
}

impl<'a> Mono<'a> {
    fn new(
        program: &'a ast::Program,
        max_total: u32,
        max_per_generic: u32,
        max_bytes: usize,
        pointer_bits: u16,
    ) -> Self {
        let mut generics = HashMap::new();
        let mut const_fns = HashMap::new();
        let mut const_methods: HashMap<(String, String), &'a FnDecl> = HashMap::new();
        let mut const_method_impls: HashMap<(String, String), &'a ImplDecl> = HashMap::new();
        let mut generic_structs = HashMap::new();
        let mut generic_enums = HashMap::new();
        let mut generic_impls = Vec::new();
        let mut all_structs = HashMap::new();
        let mut all_enums = HashMap::new();
        let mut const_defs: HashMap<String, &'a Expr> = HashMap::new();
        let mut const_types: HashMap<String, &'a ast::Type> = HashMap::new();
        for item in &program.items {
            match item {
                Item::Const(c) if c.name != "_" => {
                    const_defs.insert(c.name.clone(), &c.value);
                    const_types.insert(c.name.clone(), &c.ty);
                }
                Item::Fn(f) if !f.type_params.is_empty() => {
                    generics.insert(f.name.clone(), f);
                }
                Item::Fn(f)
                    if f.is_const
                        && !f.is_decl
                        && f.type_params.is_empty()
                        && f.receiver.is_none() =>
                {
                    const_fns.insert(f.name.clone(), f);
                }
                Item::Struct(s) => {
                    if !s.type_params.is_empty() {
                        generic_structs.insert(s.name.clone(), s);
                    }
                    all_structs.insert(s.name.clone(), s);
                }
                Item::Enum(e) => {
                    if !e.type_params.is_empty() {
                        generic_enums.insert(e.name.clone(), e);
                    }
                    all_enums.insert(e.name.clone(), e);
                }
                Item::Impl(imp) if !imp.type_params.is_empty() => {
                    // 2027-01-02 GL-11a：泛型 impl（仅类型形参）的 const 方法也注册给 const 求值；
                    // 含 const 形参的 impl 不在此列（函数体引用的 const 形参尚无绑定）。
                    if imp.type_params.iter().all(|p| !p.is_const)
                        || imp.methods.iter().any(|m| m.is_const)
                    {
                        let self_name = match &imp.self_ty {
                            ast::Type::Named(n) => Some(n.clone()),
                            ast::Type::Generic { name, .. } => Some(name.clone()),
                            _ => None,
                        };
                        if let Some(self_name) = self_name {
                            for m in &imp.methods {
                                // 含 const 形参的泛型 impl 只注册无接收者的 const 关联函数
                                // （关联函数实参由调用处 `B::<4>::make` 的 turbofish 提供）。
                                let allow = true;
                                if m.is_const && !m.is_decl && m.type_params.is_empty() && allow {
                                    let key = (self_name.clone(), m.name.clone());
                                    // trait impl 方法仅在无同名 inherent 方法时注册。
                                    if imp.trait_name.is_some() && const_methods.contains_key(&key)
                                    {
                                        continue;
                                    }
                                    let key2 = key.clone();
                                    const_methods.insert(key, m);
                                    const_method_impls.insert(key2, imp);
                                }
                            }
                        }
                    }
                    generic_impls.push(imp);
                }
                Item::Impl(imp) => {
                    let self_name = match &imp.self_ty {
                        ast::Type::Named(n) => Some(n.clone()),
                        ast::Type::Generic { name, .. } => Some(name.clone()),
                        _ => None,
                    };
                    if let Some(self_name) = self_name {
                        for m in &imp.methods {
                            if m.is_const && !m.is_decl && m.type_params.is_empty() {
                                let key = (self_name.clone(), m.name.clone());
                                // trait impl 方法仅在无同名 inherent 方法时注册（inherent 优先）。
                                if imp.trait_name.is_some() && const_methods.contains_key(&key) {
                                    continue;
                                }
                                let key2 = key.clone();
                                const_methods.insert(key, m);
                                const_method_impls.insert(key2, imp);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let mut drop_types: std::collections::HashSet<String> = std::collections::HashSet::new();
        for item in &program.items {
            if let Item::Impl(imp) = item {
                if imp.trait_name.as_deref() == Some("Drop") {
                    match &imp.self_ty {
                        Type::Named(n) => {
                            drop_types.insert(n.clone());
                        }
                        Type::Generic { name, .. } => {
                            drop_types.insert(name.clone());
                        }
                        _ => {}
                    }
                }
            }
        }
        let mut trait_names = HashSet::new();
        let mut generic_trait_names = HashSet::new();
        let mut generic_traits = HashMap::new();
        let mut trait_impls = Vec::new();
        for item in &program.items {
            match item {
                Item::Trait(t) => {
                    if t.type_params.is_empty() {
                        trait_names.insert(t.name.clone());
                    } else {
                        generic_trait_names.insert(t.name.clone());
                        generic_traits.insert(t.name.clone(), t);
                    }
                }
                Item::Impl(imp) if imp.trait_name.is_some() => trait_impls.push(imp),
                _ => {}
            }
        }
        let mut plain_fns = HashMap::new();
        for item in &program.items {
            if let Item::Fn(f) = item {
                if f.type_params.is_empty() {
                    plain_fns.insert(f.name.clone(), f);
                }
            }
        }
        let mut method_templates = Vec::new();
        let mut all_inherent_impls = Vec::new();
        for item in &program.items {
            if let Item::Impl(imp) = item {
                if imp.trait_name.is_none() {
                    all_inherent_impls.push(imp);
                    for m in &imp.methods {
                        if !m.type_params.is_empty() {
                            method_templates.push((imp, m));
                        }
                    }
                }
            }
        }
        let mut trait_decls: HashMap<String, &'a TraitDecl> = HashMap::new();
        for item in &program.items {
            if let Item::Trait(t) = item {
                trait_decls.insert(t.name.clone(), t);
            }
        }
        let mut trait_method_templates = Vec::new();
        for item in &program.items {
            if let Item::Impl(imp) = item {
                if imp.trait_name.is_some() {
                    let Some(t) = imp
                        .trait_name
                        .as_ref()
                        .and_then(|n| trait_decls.get(n))
                        .copied()
                    else {
                        continue;
                    };
                    for m in &imp.methods {
                        if !m.type_params.is_empty() && m.receiver.is_some() {
                            trait_method_templates.push((t, imp, m));
                        }
                    }
                }
            }
        }
        Mono {
            generics,
            plain_fns,
            const_fns,
            const_methods,
            const_method_impls,
            generic_structs,
            generic_enums,
            generic_impls,
            trait_names,
            generic_trait_names,
            generic_traits,
            trait_dedup: HashMap::new(),
            trait_impls,
            method_templates,
            trait_method_templates,
            generated_trait_method_sigs: HashMap::new(),
            generated_trait_impl_methods: Vec::new(),
            instantiated_generic_impls: HashSet::new(),
            instantiated_builtin_impls: HashSet::new(),
            all_inherent_impls,
            method_dedup: HashSet::new(),
            drop_types,
            inst_types: HashMap::new(),
            inst_type_sources: HashMap::new(),
            inst_fn_sources: HashMap::new(),
            all_structs,
            all_enums,
            all_traits: trait_decls,
            diags: Vec::new(),
            dedup: HashMap::new(),
            ty_dedup: HashMap::new(),
            queue: VecDeque::new(),
            ty_queue: VecDeque::new(),
            enum_queue: VecDeque::new(),
            generated: Vec::new(),
            generated_types: Vec::new(),
            generated_impls: Vec::new(),
            generated_traits: Vec::new(),
            per_generic: HashMap::new(),
            total: 0,
            max_total,
            max_per_generic,
            budget_reported: false,
            ctx_span: Span::empty(0),
            infer_locals: HashMap::new(),
            current_self_ty: None,
            expected_ty: None,
            current_ret_ty: None,
            max_bytes,
            total_bytes: 0,
            cur_consts: HashMap::new(),
            cur_const_suffixes: HashMap::new(),
            const_defs,
            const_types,
            pointer_bits: if pointer_bits == 0 { 64 } else { pointer_bits },
            agg_pool: RefCell::new(Vec::new()),
        }
    }

    fn err(&mut self, code: &'static str, span: Span, msg: String, help: &str) {
        self.diags
            .push(Diagnostic::error(code, span, msg).with_help(help.to_string()));
    }

    /// 2027-01-02 GL-11a：聚合常量值是否匹配声明的结构体/枚举类型名。
    fn agg_value_is_type(&self, e: &Expr, ty_name: &str) -> bool {
        let mut cur = e;
        while let Expr::Paren(inner) = cur {
            cur = inner;
        }
        match cur {
            Expr::Call { callee, .. } => match callee.as_ref() {
                Expr::Path(n, _) => n == ty_name && self.all_structs.contains_key(n),
                Expr::Variant { path, .. } => {
                    path.len() == 2 && path[0] == ty_name && self.all_enums.contains_key(ty_name)
                }
                _ => false,
            },
            Expr::Variant { path, .. } => {
                path.len() >= 2 && path[0] == ty_name && self.all_enums.contains_key(ty_name)
            }
            Expr::Unary {
                op: ast::UnOp::Ref | ast::UnOp::RefMut | ast::UnOp::Deref,
                expr,
                ..
            } => self.agg_value_is_type(expr, ty_name),
            _ => false,
        }
    }

    /// 2027-01-02 GL-11a：把规范化聚合表达式驻留进池（按 `类型名#结构键` 互斥），返回 id。
    fn intern_agg(&self, ty_name: &str, expr: Expr) -> u32 {
        let key = format!("{}#{}", ty_name, expr_key(&expr));
        let mut pool = self.agg_pool.borrow_mut();
        if let Some(i) = pool.iter().position(|(k, _)| *k == key) {
            return i as u32;
        }
        pool.push((key, expr));
        (pool.len() - 1) as u32
    }

    fn agg_expr(&self, id: u32) -> Option<Expr> {
        self.agg_pool
            .borrow()
            .get(id as usize)
            .map(|(_, e)| e.clone())
    }

    /// const 值 → 表达式（含聚合池；标量走 `const_value_to_expr`）。
    fn const_value_to_expr_pool(&self, v: ConstArgValue, span: Span) -> Expr {
        match v {
            ConstArgValue::Agg(id) => self.agg_expr(id).unwrap_or(Expr::Error(span)),
            other => const_value_to_expr(other, span),
        }
    }

    /// 用 const 绑定表（含聚合池值）替换表达式中的 const 参数名（等价 `subst_const_expr` 但支持 Agg）。
    fn subst_const_expr_pool(&self, e: &Expr, consts: &HashMap<String, ConstArgValue>) -> Expr {
        if consts.is_empty() {
            return e.clone();
        }
        let mut map: HashMap<String, Expr> = HashMap::new();
        for (n, v) in consts {
            map.insert(n.clone(), self.const_value_to_expr_pool(*v, e.span()));
        }
        subst_expr_map(e, &map)
    }

    /// 从模板参数与已规范化的实参建立类型替换表与 const 绑定表。
    fn type_consts(
        &self,
        tparams: &[ast::TypeParam],
        args: &[Type],
    ) -> (
        HashMap<String, Type>,
        HashMap<String, ConstArgValue>,
        HashMap<String, &'static str>,
    ) {
        let mut map = HashMap::new();
        let mut consts = HashMap::new();
        let mut suffixes = HashMap::new();
        for (p, a) in tparams.iter().zip(args.iter()) {
            if p.is_const {
                if let Type::Const(e) = a {
                    match const_param_kind(p) {
                        ConstParamKind::Bool => {
                            if let Some(b) = const_bool_literal(e) {
                                consts.insert(p.name.clone(), ConstArgValue::Bool(b));
                            }
                        }
                        ConstParamKind::Char => {
                            if let Some(c) = const_char_literal(e) {
                                consts.insert(p.name.clone(), ConstArgValue::Char(c));
                            }
                        }
                        ConstParamKind::Usize
                        | ConstParamKind::U8
                        | ConstParamKind::U16
                        | ConstParamKind::U32
                        | ConstParamKind::U64 => {
                            if let Some(v) = const_int_literal(e) {
                                if const_uint_fits(const_param_kind(p), v, self.pointer_bits) {
                                    consts.insert(p.name.clone(), ConstArgValue::Int(v));
                                    suffixes.insert(
                                        p.name.clone(),
                                        const_kind_name(const_param_kind(p)),
                                    );
                                }
                            }
                        }
                        ConstParamKind::I8
                        | ConstParamKind::I16
                        | ConstParamKind::I32
                        | ConstParamKind::I64
                        | ConstParamKind::Isize => {
                            let kind = const_param_kind(p);
                            let bits = const_kind_sint_bits(kind, self.pointer_bits).unwrap_or(64);
                            if let Some(v) =
                                const_sint_literal(e, bits, kind == ConstParamKind::Isize)
                            {
                                consts.insert(p.name.clone(), v);
                            }
                        }
                        ConstParamKind::F32 | ConstParamKind::F64 => {
                            let bits = const_kind_float_bits(const_param_kind(p)).unwrap_or(64);
                            if let Some(v) = const_float_literal(e, bits) {
                                consts.insert(p.name.clone(), v);
                            }
                        }
                        ConstParamKind::Agg => {
                            // 2027-01-02 GL-11a：聚合 const 参数——规范化构造并入池。
                            if let Some(Type::Named(tn)) = &p.const_ty {
                                let bound = self.cur_consts.clone();
                                if let Ok(init) = self.const_aggregate_init(e.as_ref(), &bound, 0) {
                                    if let Ok(exp) = self.expand_const_aggregate_init(init, &bound)
                                    {
                                        let id = self.intern_agg(tn, exp);
                                        consts.insert(p.name.clone(), ConstArgValue::Agg(id));
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                map.insert(p.name.clone(), a.clone());
            }
        }
        (map, consts, suffixes)
    }

    /// OQ-U-06（2027-01-01）：常量表达式求值（`+ - * / % & | ^ << >>`、比较 `== != < <= > >=`、`&&`/`||` 短路、`!`、
    /// `as` 无符号整数/浮点转换、括号、整数/bool/字符/浮点、const 名/当前 `N`、顶层 `const` 元组/结构体聚合字段 `T.1`/`S.x`/嵌套/别名）。
    /// 返回整数/布尔/字符/浮点中间值；顶层 const 实参须为整数（浮点/字符等须 `as usize`）。
    /// 2027-01-02 GL-11a：const 泛型实参/默认值里的布局内建（mono 阶段在 `TypeTable` 之前）。
    /// 仅支持目标无关的内建标量（不含 isize/usize）、元组与固定数组；规则与 `l_types::layout_of`
    /// 同（元组按字段对齐/尾部补齐；数组元素连续）。用户类型/引用/指针/字符串/泛型类型显式报错。
    fn round_up_const(v: u64, align: u64) -> Result<u64, String> {
        if align <= 1 {
            return Ok(v);
        }
        v.checked_add(align - 1)
            .map(|x| x & !(align - 1))
            .ok_or_else(|| "const 泛型布局计算溢出".to_string())
    }

    /// 2027-01-02 GL-11a：泛型 struct/enum 具体实例的类型参数/const 参数绑定（含默认值）。
    fn const_arg_bind_generic_params(
        &self,
        tpl_kind: &str,
        name: &str,
        params: &[ast::TypeParam],
        args: &[Type],
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<(HashMap<String, Type>, HashMap<String, ConstArgValue>), String> {
        if depth > 32 {
            return Err("const 泛型布局表达式嵌套过深/存在循环".to_string());
        }
        if args.len() > params.len() {
            return Err(format!(
                "泛型 {tpl_kind} `{name}` 实参过多：需要 {} 个，给了 {} 个",
                params.len(),
                args.len()
            ));
        }
        let mut map: HashMap<String, Type> = HashMap::new();
        let mut local_bound = bound.clone();
        for (i, tp) in params.iter().enumerate() {
            if tp.is_const {
                if matches!(const_param_kind(tp), ConstParamKind::Agg) {
                    let ty_name = match &tp.const_ty {
                        Some(Type::Named(n)) => n.clone(),
                        _ => {
                            return Err(format!(
                                "泛型 {tpl_kind} `{name}` 的 const 参数 `{}` 需要结构体/枚举类型",
                                tp.name
                            ))
                        }
                    };
                    let arg_expr = if let Some(a) = args.get(i) {
                        match a {
                            Type::Const(e) => (**e).clone(),
                            Type::Named(n) => Expr::Path(n.clone(), tp.span),
                            _ => {
                                return Err(format!(
                                    "泛型 {tpl_kind} `{name}` 的 const 参数 `{}` 需要编译期常量",
                                    tp.name
                                ))
                            }
                        }
                    } else if let Some(def) = &tp.default {
                        def.clone()
                    } else {
                        return Err(format!(
                            "泛型 {tpl_kind} `{name}` 缺少 const 实参 `{}`",
                            tp.name
                        ));
                    };
                    let init = self.const_aggregate_init(&arg_expr, &local_bound, depth + 1)?;
                    let expanded = self.expand_const_aggregate_init(init, &local_bound)?;
                    if !self.agg_value_is_type(&expanded, &ty_name) {
                        return Err(format!(
                            "泛型 {tpl_kind} `{name}` 的 const 参数 `{}` 需要 {ty_name} 常量（结构体/枚举值）",
                            tp.name
                        ));
                    }
                    let id = self.intern_agg(&ty_name, expanded);
                    local_bound.insert(tp.name.clone(), ConstArgValue::Agg(id));
                    continue;
                }
                let kind = const_param_kind(tp);
                let hint = const_kind_float_bits(kind);
                let value = if let Some(a) = args.get(i) {
                    match a {
                        Type::Const(e) => {
                            self.eval_const_expr_hint(e, &local_bound, depth + 1, hint)?
                        }
                        Type::Named(n) => self.eval_const_expr_hint(
                            &Expr::Path(n.clone(), tp.span),
                            &local_bound,
                            depth + 1,
                            hint,
                        )?,
                        _ => {
                            return Err(format!(
                                "泛型 {tpl_kind} `{name}` 的 const 参数 `{}` 需要编译期常量",
                                tp.name
                            ));
                        }
                    }
                } else if let Some(def) = &tp.default {
                    self.eval_const_expr_hint(def, &local_bound, depth + 1, hint)?
                } else {
                    return Err(format!(
                        "泛型 {tpl_kind} `{name}` 缺少 const 实参 `{}`",
                        tp.name
                    ));
                };
                let value = if const_kind_sint_bits(kind, self.pointer_bits).is_some() {
                    const_sint_normalize(kind, value, self.pointer_bits).map_err(|why| {
                        format!(
                            "泛型 {tpl_kind} `{name}` 的 const 参数 `{}` 需要 {} 常量：{why}",
                            tp.name,
                            const_kind_name(kind)
                        )
                    })?
                } else if const_kind_float_bits(kind).is_some() {
                    const_float_normalize(kind, value).map_err(|why| {
                        format!(
                            "泛型 {tpl_kind} `{name}` 的 const 参数 `{}` 需要 {} 常量：{why}",
                            tp.name,
                            const_kind_name(kind)
                        )
                    })?
                } else {
                    value
                };
                let ok = match (kind, value) {
                    (ConstParamKind::Bool, ConstArgValue::Bool(_))
                    | (ConstParamKind::Char, ConstArgValue::Char(_)) => true,
                    (k, ConstArgValue::Int(v)) if const_kind_is_int(k) => {
                        const_uint_fits(k, v, self.pointer_bits)
                    }
                    (k, ConstArgValue::SInt { .. })
                        if const_kind_sint_bits(k, self.pointer_bits).is_some() =>
                    {
                        true
                    }
                    (k, ConstArgValue::Float { .. }) if const_kind_float_bits(k).is_some() => true,
                    _ => false,
                };
                if !ok {
                    if let ConstArgValue::Int(v) = value {
                        if const_kind_is_int(kind) {
                            return Err(format!(
                                "泛型 {tpl_kind} `{name}` 的 const 参数 `{}` 的值 {v} 超出 {} 范围（0..={}）",
                                tp.name,
                                const_kind_name(kind),
                                const_kind_uint_max(kind, self.pointer_bits).unwrap_or(0)
                            ));
                        }
                    }
                    return Err(format!(
                        "泛型 {tpl_kind} `{name}` 的 const 参数 `{}` 类型不匹配（需要 {}，得到 {}）",
                        tp.name,
                        const_kind_name(kind),
                        const_value_cn(value)
                    ));
                }
                local_bound.insert(tp.name.clone(), value);
            } else {
                let arg = if let Some(a) = args.get(i) {
                    a.clone()
                } else if let Some(dt) = &tp.default_ty {
                    subst_type(dt, &map)
                } else {
                    return Err(format!(
                        "泛型 {tpl_kind} `{name}` 缺少类型实参 `{}`",
                        tp.name
                    ));
                };
                if matches!(arg, Type::Const(_))
                    || matches!(&arg, Type::Named(n) if local_bound.contains_key(n))
                {
                    return Err(format!(
                        "泛型 {tpl_kind} `{name}` 的布局实参 `{}` 不是类型",
                        tp.name
                    ));
                }
                map.insert(tp.name.clone(), arg);
            }
        }
        Ok((map, local_bound))
    }

    /// 2027-01-02 GL-11a：用户泛型 struct 具体实例的字段替换（类型参数/默认值 + const 参数/
    /// 默认值；repr、位域显式拒绝）。返回替换后的字段与局部 const 绑定；供 `size_of`/`align_of`
    /// 与 `offset_of` 共用。
    fn const_arg_generic_struct_fields(
        &self,
        name: &str,
        args: &[Type],
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<(Vec<(String, Type)>, HashMap<String, ConstArgValue>), String> {
        if depth > 32 {
            return Err("const 泛型布局表达式嵌套过深/存在循环".to_string());
        }
        let Some(tpl) = self.generic_structs.get(name) else {
            return Err(format!(
                "const 泛型实参布局暂不支持泛型类型 `{name}`（仅用户泛型 struct 的具体实例）"
            ));
        };
        if tpl.attrs.iter().any(|a| a.name == "repr") {
            return Err(format!(
                "const 泛型实参布局暂不支持 `#[repr(...)]` struct `{name}`"
            ));
        }
        if tpl.fields.iter().any(|f| f.bit_width.is_some()) {
            return Err(format!("const 泛型实参布局暂不支持位域 struct `{name}`"));
        }
        let (map, local_bound) = self.const_arg_bind_generic_params(
            "struct",
            name,
            &tpl.type_params,
            args,
            bound,
            depth,
        )?;
        let fields = tpl
            .fields
            .iter()
            .map(|f| (f.name.clone(), subst_type(&f.ty, &map)))
            .collect();
        Ok((fields, local_bound))
    }

    /// 2027-01-02 GL-11a：用户泛型 enum 具体实例的 variant 载荷类型替换（类型/const 参数与默认值；
    /// repr 显式拒绝；enum 仅用于 size/align，offset_of 不开放）。
    fn const_arg_generic_enum_variants(
        &self,
        name: &str,
        args: &[Type],
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<(Vec<Vec<Type>>, HashMap<String, ConstArgValue>), String> {
        if depth > 32 {
            return Err("const 泛型布局表达式嵌套过深/存在循环".to_string());
        }
        let Some(tpl) = self.generic_enums.get(name) else {
            return Err(format!(
                "const 泛型实参布局暂不支持泛型类型 `{name}`（仅用户泛型 struct/enum 的具体实例）"
            ));
        };
        if tpl.attrs.iter().any(|a| a.name == "repr") {
            return Err(format!(
                "const 泛型实参布局暂不支持 `#[repr(...)]` enum `{name}`"
            ));
        }
        let (map, local_bound) =
            self.const_arg_bind_generic_params("enum", name, &tpl.type_params, args, bound, depth)?;
        let variants = tpl
            .variants
            .iter()
            .map(|v| v.fields.iter().map(|fty| subst_type(fty, &map)).collect())
            .collect();
        Ok((variants, local_bound))
    }

    /// 2027-01-02 GL-11a：默认枚举布局（与 l_types::define_enum 同规）：variant 载荷顺序对齐取最大；
    /// tag 固定 4B、payload 起始 round_up(4, payload_align)，整体对齐 max(4, payload_align)。
    fn const_arg_enum_layout(
        &self,
        variants: &[Vec<Type>],
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<(u64, u64), String> {
        let mut max_payload = 0u64;
        let mut payload_align = 1u64;
        for variant in variants {
            let mut size = 0u64;
            for fty in variant {
                let (s, a) = self.const_arg_type_layout(fty, bound, depth + 1)?;
                size = Self::round_up_const(size, a)?
                    .checked_add(s)
                    .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                payload_align = payload_align.max(a);
            }
            max_payload = max_payload.max(size);
        }
        let payload_offset = Self::round_up_const(4, payload_align)?;
        let align = 4u64.max(payload_align);
        let total = payload_offset
            .checked_add(max_payload)
            .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
        Ok((Self::round_up_const(total, align)?, align))
    }

    fn const_arg_type_layout(
        &self,
        ty: &Type,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<(u64, u64), String> {
        if depth > 32 {
            return Err("const 泛型布局表达式嵌套过深/存在循环".to_string());
        }
        match ty {
            Type::Scalar(s) => {
                use ast::ScalarTy::*;
                Ok(match s {
                    I8 | U8 | Bool => (1, 1),
                    I16 | U16 => (2, 2),
                    I32 | U32 | F32 | Char => (4, 4),
                    I64 | U64 | F64 => (8, 8),
                    Isize | Usize => {
                        return Err(
                            "const 泛型实参布局暂不支持 `isize`/`usize`（依赖目标位宽）"
                                .to_string(),
                        );
                    }
                })
            }
            Type::Tuple(items) => {
                let mut size = 0u64;
                let mut align = 1u64;
                for item in items {
                    let (s, a) = self.const_arg_type_layout(item, bound, depth + 1)?;
                    size = Self::round_up_const(size, a)?
                        .checked_add(s)
                        .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                    align = align.max(a);
                }
                Ok((Self::round_up_const(size, align)?, align))
            }
            Type::Array { elem, len } => {
                let (es, ea) = self.const_arg_type_layout(elem, bound, depth + 1)?;
                let lv = self.eval_const_expr_hint(len, bound, depth + 1, None)?;
                let ConstArgValue::Int(n) = lv else {
                    return Err("const 泛型布局里的数组长度必须是整数常量".to_string());
                };
                let total = es
                    .checked_mul(n)
                    .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                Ok((Self::round_up_const(total, ea)?, ea))
            }
            // 2027-01-02 GL-11a：String/Vec/HashMap 在 l_types 中固定 24B/8 对齐（目标无关）。
            Type::String => Ok((24, 8)),
            // 2027-01-02 GL-11a：非泛型普通 struct/enum（默认布局与 l_types 同规；
            // repr/位域/泛型 enum 等布局变体显式拒绝；enum 仅 size/align，offset_of 另拒）。
            Type::Named(name) => {
                if let Some(en) = self.all_enums.get(name) {
                    if !en.type_params.is_empty() {
                        return Err(format!(
                            "const 泛型实参布局暂不支持泛型 enum `{name}`（需具体实例）"
                        ));
                    }
                    if en.attrs.iter().any(|a| a.name == "repr") {
                        return Err(format!(
                            "const 泛型实参布局暂不支持 `#[repr(...)]` enum `{name}`"
                        ));
                    }
                    let variants: Vec<Vec<Type>> =
                        en.variants.iter().map(|v| v.fields.clone()).collect();
                    return self.const_arg_enum_layout(&variants, bound, depth);
                }
                let Some(decl) = self.all_structs.get(name) else {
                    return Err(format!(
                        "const 泛型实参布局未知类型 `{name}`（仅内建标量/普通 struct/元组/固定数组）"
                    ));
                };
                if !decl.type_params.is_empty() {
                    return Err(format!(
                        "const 泛型实参布局暂不支持泛型 struct `{name}`（需具体实例）"
                    ));
                }
                if decl.attrs.iter().any(|a| a.name == "repr") {
                    return Err(format!(
                        "const 泛型实参布局暂不支持 `#[repr(...)]` struct `{name}`"
                    ));
                }
                if decl.fields.iter().any(|f| f.bit_width.is_some()) {
                    return Err(format!(
                        "const 泛型实参布局暂不支持位域 struct `{name}`"
                    ));
                }
                let mut size = 0u64;
                let mut align = 1u64;
                for f in &decl.fields {
                    let (s, a) = self.const_arg_type_layout(&f.ty, bound, depth + 1)?;
                    size = Self::round_up_const(size, a)?
                        .checked_add(s)
                        .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                    align = align.max(a);
                }
                Ok((Self::round_up_const(size, align)?, align))
            }
            // 2027-01-02 GL-11a：用户泛型 struct/enum 具体实例、内建 Option/Result（默认布局）。
            Type::Generic { name, args } => {
                if name == "Vec" && args.len() == 1 {
                    return Ok((24, 8));
                }
                if name == "HashMap" && args.len() == 2 {
                    return Ok((24, 8));
                }
                if name == "Option" && args.len() == 1 {
                    let variants = vec![vec![args[0].clone()], Vec::new()];
                    return self.const_arg_enum_layout(&variants, bound, depth);
                }
                if name == "Result" && args.len() == 2 {
                    let variants = vec![vec![args[0].clone()], vec![args[1].clone()]];
                    return self.const_arg_enum_layout(&variants, bound, depth);
                }
                if self.generic_enums.contains_key(name) {
                    let (variants, local_bound) =
                        self.const_arg_generic_enum_variants(name, args, bound, depth)?;
                    return self.const_arg_enum_layout(&variants, &local_bound, depth);
                }
                let (fields, local_bound) =
                    self.const_arg_generic_struct_fields(name, args, bound, depth)?;
                let mut size = 0u64;
                let mut align = 1u64;
                for (_, fty) in &fields {
                    let (s, a) = self.const_arg_type_layout(fty, &local_bound, depth + 1)?;
                    size = Self::round_up_const(size, a)?
                        .checked_add(s)
                        .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                    align = align.max(a);
                }
                Ok((Self::round_up_const(size, align)?, align))
            }
            _ => Err(
                "const 泛型实参布局暂只支持内建标量（不含 isize/usize）、元组、固定数组、String/Vec/HashMap、普通 struct/enum、用户泛型 struct/enum 具体实例与内建 Option/Result；Box/引用/指针/str/切片等后续"
                    .to_string(),
            ),
        }
    }

    fn const_arg_offset(
        &self,
        ty: &Type,
        fname: &str,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<u64, String> {
        let mut cur = ty;
        let mut total = 0u64;
        let segs: Vec<&str> = fname.split('.').collect();
        for (si, seg) in segs.iter().enumerate() {
            let seg = *seg;
            match cur {
                Type::Tuple(items) => {
                    let idx: usize = seg.parse().map_err(|_| {
                        format!("const 泛型 `offset_of` 的元组字段需要数字下标，却得到 `{seg}`")
                    })?;
                    if idx >= items.len() {
                        return Err(format!(
                            "元组没有字段 `{seg}`（const 泛型 `offset_of`；下标须小于 {}）",
                            items.len()
                        ));
                    }
                    let mut off = 0u64;
                    let mut found = false;
                    for (i, item) in items.iter().enumerate() {
                        let (s, a) = self.const_arg_type_layout(item, bound, depth + 1)?;
                        off = Self::round_up_const(off, a)?;
                        if i == idx {
                            total = total
                                .checked_add(off)
                                .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                            cur = item;
                            found = true;
                            break;
                        }
                        off = off
                            .checked_add(s)
                            .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                    }
                    if !found {
                        return Err(format!("元组没有字段 `{seg}`（const 泛型 `offset_of`）"));
                    }
                }
                Type::Array { elem, len } => {
                    let idx: usize = seg.parse().map_err(|_| {
                        format!("const 泛型 `offset_of` 的数组字段需要数字下标，却得到 `{seg}`")
                    })?;
                    let lv = self.eval_const_expr_hint(len, bound, depth + 1, None)?;
                    let ConstArgValue::Int(n) = lv else {
                        return Err("const 泛型布局里的数组长度必须是整数常量".to_string());
                    };
                    if (idx as u64) >= n {
                        return Err(format!(
                            "数组没有下标 `{seg}`（const 泛型 `offset_of`；下标须小于 {n}）"
                        ));
                    }
                    let (es, _) = self.const_arg_type_layout(elem, bound, depth + 1)?;
                    let add = (idx as u64)
                        .checked_mul(es)
                        .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                    total = total
                        .checked_add(add)
                        .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                    cur = elem;
                }
                Type::Named(name) => {
                    if self.all_enums.contains_key(name) {
                        return Err(format!(
                            "const 泛型 `offset_of` 暂不支持 enum `{name}`（仅普通 struct/元组/固定数组）"
                        ));
                    }
                    let Some(decl) = self.all_structs.get(name) else {
                        return Err(format!(
                            "const 泛型 `offset_of` 未知类型 `{name}`（仅普通 struct/元组/固定数组）"
                        ));
                    };
                    if !decl.type_params.is_empty()
                        || decl.attrs.iter().any(|a| a.name == "repr")
                        || decl.fields.iter().any(|f| f.bit_width.is_some())
                    {
                        return Err(format!(
                            "const 泛型 `offset_of` 暂不支持泛型/repr/位域 struct `{name}`"
                        ));
                    }
                    let Some(idx) = decl.fields.iter().position(|f| f.name == *seg) else {
                        return Err(format!(
                            "结构体 `{name}` 没有字段 `{seg}`（const 泛型 `offset_of`）"
                        ));
                    };
                    let mut off = 0u64;
                    let mut found = false;
                    for (i, f) in decl.fields.iter().enumerate() {
                        let (s, a) = self.const_arg_type_layout(&f.ty, bound, depth + 1)?;
                        off = Self::round_up_const(off, a)?;
                        if i == idx {
                            total = total
                                .checked_add(off)
                                .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                            cur = &f.ty;
                            found = true;
                            break;
                        }
                        off = off
                            .checked_add(s)
                            .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                    }
                    if !found {
                        return Err(format!(
                            "结构体 `{name}` 没有字段 `{seg}`（const 泛型 `offset_of`）"
                        ));
                    }
                }
                Type::Generic { name, args } => {
                    let (fields, local_bound) =
                        self.const_arg_generic_struct_fields(name, args, bound, depth)?;
                    let Some(idx) = fields.iter().position(|(n, _)| n == seg) else {
                        return Err(format!(
                            "泛型 struct `{name}` 没有字段 `{seg}`（const 泛型 `offset_of`）"
                        ));
                    };
                    let mut off = 0u64;
                    for (i, (_, fty)) in fields.iter().enumerate() {
                        let (s, a) = self.const_arg_type_layout(fty, &local_bound, depth + 1)?;
                        off = Self::round_up_const(off, a)?;
                        if i == idx {
                            total = total
                                .checked_add(off)
                                .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                            let rest = segs[si + 1..].join(".");
                            if rest.is_empty() {
                                return Ok(total);
                            }
                            return self
                                .const_arg_offset(fty, &rest, &local_bound, depth + 1)
                                .map(|x| total + x);
                        }
                        off = off
                            .checked_add(s)
                            .ok_or_else(|| "const 泛型布局计算溢出".to_string())?;
                    }
                    return Err(format!(
                        "泛型 struct `{name}` 没有字段 `{seg}`（const 泛型 `offset_of`）"
                    ));
                }
                _ => {
                    return Err(format!(
                        "const 泛型 `offset_of` 字段路径 `{fname}` 的 `.{seg}` 基类型不是普通 struct/元组/固定数组（暂不支持 enum/泛型/引用）"
                    ));
                }
            }
        }
        Ok(total)
    }

    /// 判断 const fn 调用实参是否是聚合构造（枚举变体/结构体/元组/数组字面量），且其内部标量
    /// 表达式都能通过标量求值。`Ok(false)`=不是聚合构造；`Err`=聚合构造内部标量表达式出错
    /// （如除零/越界，必须报告真实错误，不能被聚合回退吞掉）。
    fn const_agg_arg_check(
        &self,
        e: &Expr,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<bool, String> {
        if depth > 32 {
            return Ok(false);
        }
        let eval_ok = |x: &Expr| -> Result<bool, String> {
            match self.eval_const_expr_hint(x, bound, depth + 1, None) {
                Ok(_) => Ok(true),
                Err(err) => {
                    if err.contains("仅支持整数/bool/字符/浮点") {
                        Ok(true)
                    } else if self.const_agg_arg_check(x, bound, depth + 1)? {
                        Ok(true)
                    } else {
                        Err(err)
                    }
                }
            }
        };
        let enum_name_known = |path: &[String]| -> bool {
            path.first().is_some_and(|n| {
                self.all_enums.contains_key(n) || self.generic_enums.contains_key(n)
            })
        };
        match e {
            Expr::Paren(inner) => self.const_agg_arg_check(inner, bound, depth),
            Expr::Variant { path, .. } => Ok(enum_name_known(path)),
            Expr::Tuple { elems, .. } | Expr::ArrayLit { elems, .. } => {
                for elem in elems {
                    if !eval_ok(elem)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Expr::Repeat { value, count, .. } => {
                if self
                    .eval_const_expr_hint(count, bound, depth + 1, None)
                    .is_err()
                {
                    return Ok(false);
                }
                eval_ok(value)
            }
            Expr::Call { callee, args, .. } => {
                let is_ctor = match callee.as_ref() {
                    Expr::Path(n, _) => self.all_structs.contains_key(n),
                    Expr::Variant { path, .. } => enum_name_known(path),
                    Expr::GenericPath { name, rest, .. } => {
                        if rest.is_empty() {
                            self.generic_structs.contains_key(name)
                        } else {
                            self.generic_enums.contains_key(name)
                                || self.generic_structs.contains_key(name)
                        }
                    }
                    _ => false,
                };
                if !is_ctor {
                    return Ok(false);
                }
                for arg in args {
                    if !eval_ok(arg)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// 2027-01-02 GL-11a：绑定泛型 const fn 模板的 const 泛型参数（供 const 求值用；缺省尾部按默认值求值）。
    /// 非 const 类型参数不参与纯 const 值计算，只校验实参/默认类型存在且不是 const 值。返回 (参数名, 规范值) 列表。
    fn bind_const_fn_generic_args(
        &self,
        name: &str,
        tpl: &FnDecl,
        type_args: &[Type],
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
        span: Span,
    ) -> Result<Vec<(String, ConstArgValue)>, String> {
        if type_args.len() > tpl.type_params.len() {
            return Err(format!(
                "泛型 const fn `{name}` 需要 {} 个泛型实参，给了 {} 个",
                tpl.type_params.len(),
                type_args.len()
            ));
        }
        let mut local_bound = bound.clone();
        let mut binds = Vec::new();
        for (i, p) in tpl.type_params.iter().enumerate() {
            if !p.is_const {
                match type_args.get(i) {
                    Some(Type::Const(_)) => {
                        return Err(format!(
                            "泛型 const fn `{name}` 的类型参数 `{}` 需要类型实参，不是 const 值",
                            p.name
                        ))
                    }
                    Some(_) => {}
                    None if p.default_ty.is_some() => {}
                    None => {
                        return Err(format!("泛型 const fn `{name}` 缺少类型实参 `{}`", p.name))
                    }
                }
                continue;
            }
            if matches!(const_param_kind(p), ConstParamKind::Agg) {
                let ty_name = match &p.const_ty {
                    Some(Type::Named(n)) => n.clone(),
                    _ => {
                        return Err(format!(
                            "泛型 const fn `{name}` 的 const 参数 `{}` 需要结构体/枚举类型",
                            p.name
                        ))
                    }
                };
                let arg_expr = if let Some(a) = type_args.get(i) {
                    match a {
                        Type::Const(e) => (**e).clone(),
                        Type::Named(n) => Expr::Path(n.clone(), span),
                        _ => {
                            return Err(format!(
                                "泛型 const fn `{name}` 的 const 参数 `{}` 需要编译期常量",
                                p.name
                            ))
                        }
                    }
                } else if let Some(def) = &p.default {
                    def.clone()
                } else {
                    return Err(format!(
                        "泛型 const fn `{name}` 缺少 const 实参 `{}`",
                        p.name
                    ));
                };
                let init = self.const_aggregate_init(&arg_expr, &local_bound, depth + 1)?;
                let expanded = self.expand_const_aggregate_init(init, &local_bound)?;
                if !self.agg_value_is_type(&expanded, &ty_name) {
                    return Err(format!(
                        "泛型 const fn `{name}` 的 const 参数 `{}` 需要 {ty_name} 常量（结构体/枚举值）",
                        p.name
                    ));
                }
                let id = self.intern_agg(&ty_name, expanded);
                let v = ConstArgValue::Agg(id);
                local_bound.insert(p.name.clone(), v);
                binds.push((p.name.clone(), v));
                continue;
            }
            let kind = const_param_kind(p);
            let hint = const_kind_float_bits(kind);
            let raw = if let Some(a) = type_args.get(i) {
                match a {
                    Type::Const(e) => {
                        self.eval_const_expr_hint(e, &local_bound, depth + 1, hint)?
                    }
                    Type::Named(n) => self.eval_const_expr_hint(
                        &Expr::Path(n.clone(), span),
                        &local_bound,
                        depth + 1,
                        hint,
                    )?,
                    _ => {
                        return Err(format!(
                            "泛型 const fn `{name}` 的 const 参数 `{}` 需要编译期常量",
                            p.name
                        ))
                    }
                }
            } else if let Some(def) = &p.default {
                self.eval_const_expr_hint(def, &local_bound, depth + 1, hint)?
            } else {
                return Err(format!(
                    "泛型 const fn `{name}` 缺少 const 实参 `{}`",
                    p.name
                ));
            };
            let v = if const_kind_sint_bits(kind, self.pointer_bits).is_some() {
                const_sint_normalize(kind, raw, self.pointer_bits)?
            } else if const_kind_float_bits(kind).is_some() {
                const_float_normalize(kind, raw)?
            } else if const_kind_is_int(kind) {
                match raw {
                    ConstArgValue::Int(x) => {
                        if !const_uint_fits(kind, x, self.pointer_bits) {
                            return Err(format!(
                                "泛型 const fn `{name}` 的 const 参数 `{}` 值 {x} 超出 {} 范围",
                                p.name,
                                const_kind_name(kind)
                            ));
                        }
                        ConstArgValue::Int(x)
                    }
                    other => {
                        return Err(format!(
                            "泛型 const fn `{name}` 的 const 参数 `{}` 需要 {} 常量，却得到{}",
                            p.name,
                            const_kind_name(kind),
                            const_value_cn(other)
                        ))
                    }
                }
            } else {
                match (kind, raw) {
                    (ConstParamKind::Bool, ConstArgValue::Bool(_))
                    | (ConstParamKind::Char, ConstArgValue::Char(_)) => raw,
                    (_, other) => {
                        return Err(format!(
                            "泛型 const fn `{name}` 的 const 参数 `{}` 需要 {} 常量，却得到{}",
                            p.name,
                            const_kind_name(kind),
                            const_value_cn(other)
                        ))
                    }
                }
            };
            local_bound.insert(p.name.clone(), v);
            binds.push((p.name.clone(), v));
        }
        Ok(binds)
    }

    /// 2027-01-02 GL-11a：const 泛型实参/默认值里调用非泛型 `const fn`（参数绑定、简单 `let`、
    /// 简单 `if`/`else`、`while`/`loop`/`for 整数范围`、局部赋值/复合赋值、`break`/`continue`、
    /// `return`/尾表达式；递归有界、循环迭代预算 4096；函数作用域隔离，分支局部不外泄）。
    fn eval_const_fn_call(
        &self,
        callee: &Expr,
        args: &[Expr],
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<ConstArgValue, String> {
        if depth > 32 {
            return Err("const 泛型 const fn 调用嵌套过深/存在循环".to_string());
        }
        // 2027-01-02 GL-11a：`tw::<3>(x)` 形式的泛型 const fn 调用——用原模板体 + 本求值器按实参绑定
        // const 泛型参数（不生成 MIR 实例），因此 const 泛型实参/默认值里也能调用泛型 const fn。
        let (name, f, generic_binds): (&str, &FnDecl, Vec<(String, ConstArgValue)>) = match callee {
            Expr::Path(name, sp) => {
                if let Some(f) = self.const_fns.get(name).copied() {
                    (name.as_str(), f, Vec::new())
                } else if let Some(tpl) = self.generics.get(name).copied() {
                    // 裸调用泛型 const fn：按尾部默认值绑定（与运行时单态化裸调用一致）。
                    if !tpl.is_const {
                        return Err(format!("`{name}` 不是 const fn，不能用于编译期常量"));
                    }
                    if tpl.receiver.is_some() {
                        return Err(format!(
                            "const 求值里的方法调用 `{name}` 暂不支持（需要 `&self` 接收者）"
                        ));
                    }
                    let binds =
                        self.bind_const_fn_generic_args(name, tpl, &[], bound, depth + 1, *sp)?;
                    (name.as_str(), tpl, binds)
                } else {
                    return Err(format!(
                        "const 泛型实参里的 `{name}` 不是本文件可调用的非泛型 const fn（struct 构造/普通函数/泛型函数/方法调用暂不支持）"
                    ));
                }
            }
            Expr::GenericPath {
                name,
                type_args,
                rest,
                span,
                ..
            } => {
                if !rest.is_empty() {
                    return Err(format!(
                        "`{name}::<...>::{}`：泛型 const fn 没有变体/成员",
                        rest.join("::")
                    ));
                }
                let Some(tpl) = self.generics.get(name).copied() else {
                    return Err(format!(
                        "const 泛型实参里的泛型调用 `{name}::<...>` 不是本文件的泛型 const fn"
                    ));
                };
                if !tpl.is_const {
                    return Err(format!("`{name}` 不是 const fn，不能用于编译期常量"));
                }
                if tpl.receiver.is_some() {
                    return Err(format!(
                        "const 求值里的方法调用 `{name}::<...>` 暂不支持（需要 `&self` 接收者）"
                    ));
                }
                let binds =
                    self.bind_const_fn_generic_args(name, tpl, type_args, bound, depth + 1, *span)?;
                (name.as_str(), tpl, binds)
            }
            _ => return Err("const 泛型实参里的函数调用只支持直接写 const fn 名".to_string()),
        };
        if args.len() != f.params.len() {
            return Err(format!(
                "const fn `{name}` 需要 {} 个实参，给了 {} 个",
                f.params.len(),
                args.len()
            ));
        }
        let mut env = ConstFnEnv::new();
        env.push_scope();
        for (n, v) in &generic_binds {
            env.declare(n.clone(), *v);
        }
        for (p, a) in f.params.iter().zip(args.iter()) {
            let v = self.eval_const_expr_hint(a, bound, depth + 1, const_float_decl_bits(&p.ty))?;
            env.declare(p.name.clone(), v);
        }
        let ret_hint = f.ret.as_ref().and_then(const_float_decl_bits);
        let mut fuel = 4096u32;
        let flow = self.eval_const_fn_block(&f.body, &mut env, depth + 1, ret_hint, &mut fuel)?;
        env.pop_scope();
        match flow {
            ConstFnFlow::Value(v) => Ok(v),
            ConstFnFlow::Normal => Err(format!(
                "const 泛型实参里的 const fn `{name}` 没有返回值（仅支持 `return ...` 或尾表达式）"
            )),
            ConstFnFlow::Break | ConstFnFlow::Continue => {
                Err("const fn 的 `break`/`continue` 只能出现在循环里".to_string())
            }
        }
    }

    /// 2027-01-02 GL-11a：const fn 函数体（`if`/`else`、`while`/`loop`/`for`；分支局部不外泄）。
    fn eval_const_fn_block(
        &self,
        block: &Block,
        env: &mut ConstFnEnv,
        depth: u8,
        ret_hint: Option<u16>,
        fuel: &mut u32,
    ) -> Result<ConstFnFlow, String> {
        if depth > 32 {
            return Err("const fn 常量表达式嵌套过深/存在循环".to_string());
        }
        env.push_scope();
        let result = (|| {
            for stmt in &block.stmts {
                let flow = self.eval_const_fn_stmt(stmt, env, depth, ret_hint, fuel)?;
                if !matches!(flow, ConstFnFlow::Normal) {
                    return Ok(flow);
                }
            }
            match &block.tail {
                Some(tail) => self
                    .eval_const_expr_hint(tail, &env.values, depth + 1, ret_hint)
                    .map(ConstFnFlow::Value),
                None => Ok(ConstFnFlow::Normal),
            }
        })();
        env.pop_scope();
        result
    }

    fn eval_const_fn_stmt(
        &self,
        stmt: &Stmt,
        env: &mut ConstFnEnv,
        depth: u8,
        ret_hint: Option<u16>,
        fuel: &mut u32,
    ) -> Result<ConstFnFlow, String> {
        if depth > 32 {
            return Err("const fn 常量表达式嵌套过深/存在循环".to_string());
        }
        match stmt {
            Stmt::Let {
                pat,
                ty,
                init: Some(init),
                ..
            } => {
                match pat {
                    Pat::Ident { name, .. } => {
                        let h = ty.as_ref().and_then(const_float_decl_bits);
                        let v = self.eval_const_expr_hint(init, &env.values, depth + 1, h)?;
                        env.declare(name.clone(), v);
                    }
                    _ => {
                        // 2027-01-02 GL-11a：标量符号求值的元组/结构体 let 解构（元素须为标量常量）。
                        let init_e = self.subst_const_expr_pool(init, &env.values);
                        let init_e =
                            self.expand_const_aggregate_init(init_e, &env.values)?;
                        self.const_bind_pat(pat, init_e, env, depth)?;
                    }
                }
                Ok(ConstFnFlow::Normal)
            }
            Stmt::Return {
                value: Some(e), ..
            } => self
                .eval_const_expr_hint(e, &env.values, depth + 1, ret_hint)
                .map(ConstFnFlow::Value),
            Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                let c = self.eval_const_expr_hint(cond, &env.values, depth + 1, None)?;
                let ConstArgValue::Bool(b) = c else {
                    return Err("const fn 的 `if` 条件必须是 bool 常量".to_string());
                };
                if b {
                    self.eval_const_fn_block(then, env, depth + 1, ret_hint, fuel)
                } else if let Some(other) = otherwise {
                    self.eval_const_fn_stmt(other, env, depth + 1, ret_hint, fuel)
                } else {
                    Ok(ConstFnFlow::Normal)
                }
            }
            Stmt::While { cond, body, .. } => {
                loop {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    let c = self.eval_const_expr_hint(cond, &env.values, depth + 1, None)?;
                    let ConstArgValue::Bool(b) = c else {
                        return Err("const fn 的 `while` 条件必须是 bool 常量".to_string());
                    };
                    if !b {
                        break;
                    }
                    match self.eval_const_fn_block(body, env, depth + 1, ret_hint, fuel)? {
                        ConstFnFlow::Normal => {}
                        ConstFnFlow::Continue => continue,
                        ConstFnFlow::Break => break,
                        ConstFnFlow::Value(v) => return Ok(ConstFnFlow::Value(v)),
                    }
                }
                Ok(ConstFnFlow::Normal)
            }
            Stmt::Loop { body, .. } => {
                loop {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    match self.eval_const_fn_block(body, env, depth + 1, ret_hint, fuel)? {
                        ConstFnFlow::Normal => {}
                        ConstFnFlow::Continue => continue,
                        ConstFnFlow::Break => break,
                        ConstFnFlow::Value(v) => return Ok(ConstFnFlow::Value(v)),
                    }
                }
                Ok(ConstFnFlow::Normal)
            }
            Stmt::For {
                var, start, end, body, ..
            } => {
                let s = self.eval_const_expr_hint(start, &env.values, depth + 1, None)?;
                let e = self.eval_const_expr_hint(end, &env.values, depth + 1, None)?;
                let (ConstArgValue::Int(s), ConstArgValue::Int(e)) = (s, e) else {
                    return Err("const fn 的 `for` 范围两端必须是整数常量".to_string());
                };
                let mut i = s;
                while i < e {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    env.push_scope();
                    env.declare(var.clone(), ConstArgValue::Int(i));
                    let flow = self.eval_const_fn_block(body, env, depth + 1, ret_hint, fuel);
                    env.pop_scope();
                    match flow? {
                        ConstFnFlow::Normal | ConstFnFlow::Continue => {}
                        ConstFnFlow::Break => break,
                        ConstFnFlow::Value(v) => return Ok(ConstFnFlow::Value(v)),
                    }
                    i = match i.checked_add(1) {
                        Some(n) => n,
                        None => break,
                    };
                }
                Ok(ConstFnFlow::Normal)
            }
            Stmt::ForEach {
                var, iter, body, ..
            } => {
                let elems = self.agg_array_elems(iter, &env.values)?;
                for elem in elems {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    let v = self.eval_const_expr_hint(&elem, &env.values, depth + 1, None)?;
                    env.push_scope();
                    env.declare(var.clone(), v);
                    let flow = self.eval_const_fn_block(body, env, depth + 1, ret_hint, fuel);
                    env.pop_scope();
                    match flow? {
                        ConstFnFlow::Normal | ConstFnFlow::Continue => {}
                        ConstFnFlow::Break => break,
                        ConstFnFlow::Value(v) => return Ok(ConstFnFlow::Value(v)),
                    }
                }
                Ok(ConstFnFlow::Normal)
            }
            Stmt::Break(_) => Ok(ConstFnFlow::Break),
            Stmt::Continue(_) => Ok(ConstFnFlow::Continue),
            Stmt::Assign { place, value, .. } => {
                let Expr::Path(name, _) = place else {
                    return Err(
                        "const fn 里暂只支持给局部变量赋值（不支持字段/下标/解引用赋值）"
                            .to_string(),
                    );
                };
                let hint = match env.values.get(name) {
                    Some(ConstArgValue::Float { bits, .. }) => Some(*bits),
                    _ => None,
                };
                let v = self.eval_const_expr_hint(value, &env.values, depth + 1, hint)?;
                if !env.assign(name, v) {
                    return Err(format!(
                        "const fn 里不能给 `{name}` 赋值（只支持局部变量/参数）"
                    ));
                }
                Ok(ConstFnFlow::Normal)
            }
            Stmt::AssignOp {
                place,
                op,
                value,
                span,
            } => {
                let Expr::Path(name, _) = place else {
                    return Err(
                        "const fn 里暂只支持给局部变量复合赋值（不支持字段/下标/解引用）"
                            .to_string(),
                    );
                };
                if !env.values.contains_key(name) {
                    return Err(format!(
                        "const fn 里不能给 `{name}` 赋值（只支持局部变量/参数）"
                    ));
                }
                let hint = match env.values.get(name) {
                    Some(ConstArgValue::Float { bits, .. }) => Some(*bits),
                    _ => None,
                };
                let bin = Expr::Binary {
                    op: *op,
                    lhs: Box::new(Expr::Path(name.clone(), *span)),
                    rhs: Box::new(value.clone()),
                    span: *span,
                };
                let v = self.eval_const_expr_hint(&bin, &env.values, depth + 1, hint)?;
                env.assign(name, v);
                Ok(ConstFnFlow::Normal)
            }
            Stmt::IfLet {
                pat,
                scrutinee,
                guard,
                then,
                otherwise,
                ..
            } => {
                let matched = self.scalar_match_pat(pat, scrutinee, &env.values, depth)?;
                let mut take_then = matched;
                if take_then {
                    if let Some(g) = guard {
                        let gv = self.eval_const_expr_hint(g, &env.values, depth + 1, None)?;
                        let ConstArgValue::Bool(b) = gv else {
                            return Err(
                                "const fn 的 if let 守卫条件必须是 bool 常量".to_string()
                            );
                        };
                        take_then = b;
                    }
                }
                if take_then {
                    self.eval_const_fn_block(then, env, depth + 1, ret_hint, fuel)
                } else if let Some(other) = otherwise {
                    self.eval_const_fn_stmt(other, env, depth + 1, ret_hint, fuel)
                } else {
                    Ok(ConstFnFlow::Normal)
                }
            }
            Stmt::LetElse {
                pat,
                init,
                guard,
                else_block,
                ..
            } => {
                let mut matched = self.scalar_match_pat(pat, init, &env.values, depth)?;
                if matched {
                    if let Some(g) = guard {
                        let gv = self.eval_const_expr_hint(g, &env.values, depth + 1, None)?;
                        let ConstArgValue::Bool(b) = gv else {
                            return Err(
                                "const fn 的 let ... else 守卫条件必须是 bool 常量".to_string()
                            );
                        };
                        matched = b;
                    }
                }
                if matched {
                    Ok(ConstFnFlow::Normal)
                } else {
                    let flow =
                        self.eval_const_fn_block(else_block, env, depth + 1, ret_hint, fuel)?;
                    match flow {
                        ConstFnFlow::Normal => Err(
                            "const fn 的 `let ... else` 的 else 块没有发散（需要 return/break/continue）"
                                .to_string(),
                        ),
                        other => Ok(other),
                    }
                }
            }
            Stmt::Unsafe { body, .. } | Stmt::Unchecked { body, .. } => {
                self.eval_const_fn_block(body, env, depth + 1, ret_hint, fuel)
            }
            Stmt::Expr(e) | Stmt::Semi(e) => {
                self.eval_const_fn_assert(e, &env.values, depth + 1)?;
                Ok(ConstFnFlow::Normal)
            }
            _ => Err(
                "const 泛型实参里的 const fn 暂只支持 `let`、局部赋值、`if`/`else`、`if let`/`while let`/`let ... else`、`while`/`loop`/`for 整数范围`、`break`/`continue`、`return` 与尾表达式；其它构造后续"
                    .to_string(),
            ),
        }
    }

    /// 2027-01-02 GL-11a：const fn 符号求值里的 `assert(cond[, msg])` 语句（条件须为 bool 常量）。
    fn eval_const_fn_assert(
        &self,
        e: &Expr,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<(), String> {
        let Expr::Call { callee, args, .. } = e else {
            return Err(
                "const fn 里暂只支持 `assert(cond)`、`assert_eq(a, b)`、`assert_ne(a, b)` 表达式语句"
                    .to_string(),
            );
        };
        let Expr::Path(name, _) = callee.as_ref() else {
            return Err(
                "const fn 里暂只支持 `assert(cond)`、`assert_eq(a, b)`、`assert_ne(a, b)` 表达式语句"
                    .to_string(),
            );
        };
        if name == "assert_eq" || name == "assert_ne" {
            if args.len() < 2 || args.len() > 3 {
                return Err(format!(
                    "const fn 里的 `{name}` 需要 2 或 3 个参数：`{name}(a, b)` 或 `{name}(a, b, msg)`"
                ));
            }
            let l = self.eval_const_expr_hint(&args[0], bound, depth + 1, None)?;
            let r = self.eval_const_expr_hint(&args[1], bound, depth + 1, None)?;
            let eq = l == r;
            let ok = if name == "assert_eq" { eq } else { !eq };
            if ok {
                return Ok(());
            }
            let detail = if args.len() == 3 {
                match &args[2] {
                    Expr::Str(s, _) => format!("；消息：{s}"),
                    _ => "；消息不是字符串字面量（v1 仅支持字面量消息）".to_string(),
                }
            } else {
                String::new()
            };
            let rel = if name == "assert_eq" {
                "两侧不相等"
            } else {
                "两侧相等"
            };
            return Err(format!(
                "编译期断言失败：`{name}` {rel}（left = {l:?}, right = {r:?}）{detail}"
            ));
        }
        if name != "assert" {
            return Err(format!(
                "const fn 里暂只支持 `assert(cond)`、`assert_eq(a, b)`、`assert_ne(a, b)` 表达式语句（不支持 `{name}(...)`）"
            ));
        }
        if args.is_empty() || args.len() > 2 {
            return Err(
                "const fn 里的 `assert` 需要 1 或 2 个参数：`assert(cond)` 或 `assert(cond, msg)`"
                    .to_string(),
            );
        }
        let c = self.eval_const_expr_hint(&args[0], bound, depth + 1, None)?;
        let ConstArgValue::Bool(b) = c else {
            return Err("const fn 的 `assert` 条件必须是 bool 常量".to_string());
        };
        if b {
            return Ok(());
        }
        let detail = if args.len() == 2 {
            match &args[1] {
                Expr::Str(s, _) => format!("；消息：{s}"),
                _ => "；消息不是字符串字面量（v1 仅支持字面量消息）".to_string(),
            }
        } else {
            String::new()
        };
        Err(format!(
            "编译期断言失败：`assert(条件)` 的条件求值为 false{detail}"
        ))
    }

    /// 2027-01-02 GL-11a：标量 const fn 符号求值的单层标量模式匹配（`if let`/`let ... else`/
    /// `while let`）。枚举变体/载荷绑定在标量环境不可表示，显式报错。
    fn scalar_match_pat(
        &self,
        pat: &MatchPat,
        value: &Expr,
        env: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<bool, String> {
        match pat {
            MatchPat::Wild => Ok(true),
            MatchPat::Bool { value: want, .. } => {
                let v = self.eval_const_expr_hint(value, env, depth + 1, None)?;
                Ok(matches!(v, ConstArgValue::Bool(b) if b == *want))
            }
            MatchPat::Char { value: want, .. } => {
                let v = self.eval_const_expr_hint(value, env, depth + 1, None)?;
                Ok(matches!(v, ConstArgValue::Char(c) if c == *want))
            }
            MatchPat::Int {
                value: want,
                negative,
                ..
            } => {
                let v = self.eval_const_expr_hint(value, env, depth + 1, None)?;
                let p = if *negative {
                    want.wrapping_neg()
                } else {
                    *want
                };
                Ok(matches!(v, ConstArgValue::Int(x) if x == p))
            }
            MatchPat::Variant { .. } | MatchPat::GenericVariant { .. } => Err(
                "const fn 的标量符号求值暂不支持 `if let`/`let ... else` 的枚举变体模式（标量环境只能表示标量值）"
                    .to_string(),
            ),
            MatchPat::Destructure { .. } => Err(
                "const fn 的标量符号求值暂不支持元组/结构体/Box 解构模式（标量环境只能表示标量值）"
                    .to_string(),
            ),
            MatchPat::Error => Err("match 模式有语法错误，无法求值".to_string()),
        }
    }

    /// 2027-01-02 GL-11a：标量 const fn 符号求值的解构绑定（元组/结构体；元素求值为标量常量）。
    fn const_bind_pat(
        &self,
        pat: &Pat,
        value: Expr,
        env: &mut ConstFnEnv,
        depth: u8,
    ) -> Result<(), String> {
        match pat {
            Pat::Ident { name, .. } => {
                let v = self.eval_const_expr_hint(&value, &env.values, depth + 1, None)?;
                env.declare(name.clone(), v);
                Ok(())
            }
            Pat::Wild => Ok(()),
            Pat::Tuple { elems, .. } => {
                let Expr::Tuple { elems: vals, .. } = value else {
                    return Err(
                        "const fn 里元组解构的初值不是元组（暂只支持元组字面量/返回元组的 const fn）"
                            .to_string(),
                    );
                };
                if elems.len() != vals.len() {
                    return Err(format!(
                        "元组模式有 {} 项，却匹配 {} 项",
                        elems.len(),
                        vals.len()
                    ));
                }
                for (p, v) in elems.iter().zip(vals.into_iter()) {
                    self.const_bind_pat(p, v, env, depth)?;
                }
                Ok(())
            }
            Pat::Struct {
                name, tuple, elems, ..
            } => {
                let Expr::Call { callee, args, .. } = &value else {
                    return Err(format!(
                        "const fn 里结构体解构的初值不是 `{name}(...)` 构造（暂只支持结构体构造/返回结构体的 const fn）"
                    ));
                };
                let Expr::Path(sname, _) = callee.as_ref() else {
                    return Err(format!(
                        "const fn 里结构体解构的初值不是 `{name}(...)` 构造（暂只支持结构体构造/返回结构体的 const fn）"
                    ));
                };
                if sname != name {
                    return Err(format!(
                        "结构体解构模式 `{name}` 与初值构造 `{sname}` 不一致"
                    ));
                }
                if *tuple {
                    if elems.len() != args.len() {
                        return Err(format!(
                            "元组结构体模式有 {} 项，却匹配 {} 项",
                            elems.len(),
                            args.len()
                        ));
                    }
                    for (p, v) in elems.iter().zip(args.clone().into_iter()) {
                        self.const_bind_pat(p, v, env, depth)?;
                    }
                } else {
                    let Some(decl) = self.all_structs.get(name) else {
                        return Err(format!("`{name}` 不是结构体，不能解构"));
                    };
                    let fields: Vec<String> = decl.fields.iter().map(|f| f.name.clone()).collect();
                    for elem in elems {
                        match elem {
                            Pat::Ident { .. } | Pat::Field { .. } | Pat::Wild => {}
                            _ => return Err(
                                "const fn 里具名结构体解构的元素暂只支持字段名/`字段: 模式`/`_`"
                                    .to_string(),
                            ),
                        }
                        let (field, p) = match elem {
                            Pat::Ident { name, .. } => (name.as_str(), elem),
                            Pat::Field { name, pat, .. } => (name.as_str(), pat.as_ref()),
                            Pat::Wild => continue,
                            _ => unreachable!(),
                        };
                        let Some(idx) = fields.iter().position(|f| f == field) else {
                            return Err(format!("结构体 `{name}` 没有字段 `{field}`"));
                        };
                        self.const_bind_pat(p, args[idx].clone(), env, depth)?;
                    }
                }
                Ok(())
            }
            _ => Err("const fn 里 let 解构暂只支持标识符/`_`/嵌套元组/结构体".to_string()),
        }
    }

    fn const_arg_layout(
        &self,
        kind: ast::LayoutKind,
        ty: &Type,
        field: Option<&str>,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<u64, String> {
        match kind {
            ast::LayoutKind::SizeOf | ast::LayoutKind::AlignOf => {
                let (size, align) = self.const_arg_type_layout(ty, bound, depth)?;
                Ok(if matches!(kind, ast::LayoutKind::SizeOf) {
                    size
                } else {
                    align
                })
            }
            ast::LayoutKind::OffsetOf => {
                let Some(fname) = field else {
                    return Err("`offset_of` 缺少字段名".to_string());
                };
                self.const_arg_offset(ty, fname, bound, depth)
            }
        }
    }

    fn eval_const_expr(
        &self,
        e: &Expr,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<ConstArgValue, String> {
        self.eval_const_expr_hint(e, bound, depth, None)
    }

    /// 带浮点位宽提示的求值实现（2027-01-01 GL-11a：声明为 f32 的 const/默认值里的无后缀浮点字面量按 f32 求值）。
    fn eval_const_expr_hint(
        &self,
        e: &Expr,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
        hint: Option<u16>,
    ) -> Result<ConstArgValue, String> {
        if depth > 32 {
            return Err("常量表达式嵌套过深/存在循环引用".to_string());
        }
        match e {
            Expr::Int { value, suffix, .. } => {
                if let Some(s) = suffix.as_deref() {
                    if s == "isize" {
                        let bits = self.pointer_bits;
                        let (_, hi) = const_sint_range(bits);
                        if (*value as i128) > hi {
                            return Err(format!(
                                "const 表达式整数字面量 `{value}{s}` 超出 isize 范围"
                            ));
                        }
                        return Ok(ConstArgValue::SInt {
                            raw: (*value) & const_sint_mask(bits),
                            bits,
                            isize: true,
                        });
                    }
                    if let Some(bits) = const_signed_suffix_bits(s) {
                        let (_, hi) = const_sint_range(bits);
                        if (*value as i128) > hi {
                            return Err(format!(
                                "const 表达式整数字面量 `{value}{s}` 超出 {} 范围",
                                const_sint_name(bits)
                            ));
                        }
                        return Ok(ConstArgValue::SInt {
                            raw: (*value) & const_sint_mask(bits),
                            bits,
                            isize: false,
                        });
                    }
                }
                Ok(ConstArgValue::Int(*value))
            }
            Expr::Bool(b, _) => Ok(ConstArgValue::Bool(*b)),
            // 2027-01-01 GL-11a：字符常量（比较/`as usize` 可用；顶层交给 const_arg_value 报需要 usize）。
            Expr::Char(c, _) => Ok(ConstArgValue::Char(*c)),
            // 2027-01-01 GL-11a：浮点字面量（后缀优先；无后缀取外层位宽提示，否则 f64）。
            Expr::Float { value, suffix, .. } => {
                let bits = match suffix.as_deref() {
                    Some("f32") => 32u16,
                    Some("f64") => 64,
                    None => hint.unwrap_or(64),
                    Some(s) => return Err(format!("未知浮点后缀 `{s}`")),
                };
                Ok(ConstArgValue::Float {
                    v: l_types::const_eval::float_round(*value, bits),
                    bits,
                })
            }
            // 2027-01-02 GL-11a：布局内建作 const 泛型实参/默认值——仅内建标量（不含
            // isize/usize 等目标相关宽度）、元组与固定数组；用户 struct/enum/引用/指针/切片
            // 显式报错（mono 阶段尚未有 TypeTable）。
            Expr::Layout {
                kind,
                ty,
                field,
                span: _,
            } => self
                .const_arg_layout(*kind, ty, field.as_deref(), bound, depth + 1)
                .map(ConstArgValue::Int),
            // 2027-01-02 GL-11a：const 泛型实参/默认值里的 const fn 调用（let/if/else/循环/局部赋值/返回）。
            Expr::Call { callee, args, .. } => {
                match self.eval_const_fn_call(callee, args, bound, depth + 1) {
                    Ok(v) => Ok(v),
                    Err(scalar_err) => {
                        // 2027-01-02 GL-11a：标量值模型装不下聚合（局部数组/枚举/结构体等）时，
                        // 回退到聚合返回同源的符号体求值器：把实参代入函数体得到返回表达式，
                        // 再按标量表达式求值；仍受深度/迭代预算约束。
                        let agg_target: Option<(String, &FnDecl, Vec<(String, ConstArgValue)>)> =
                            match callee.as_ref() {
                                Expr::Path(name, _) => {
                                    self.const_fns.get(name).copied().map(|f| {
                                        (name.clone(), f, Vec::new())
                                    })
                                }
                                Expr::GenericPath {
                                    name,
                                    type_args,
                                    rest,
                                    span,
                                    ..
                                } if rest.is_empty() => {
                                    match self.generics.get(name).copied() {
                                        Some(tpl)
                                            if tpl.is_const && tpl.receiver.is_none() =>
                                        {
                                            self.bind_const_fn_generic_args(
                                                name,
                                                tpl,
                                                type_args,
                                                bound,
                                                depth + 1,
                                                *span,
                                            )
                                            .ok()
                                            .map(|b| (name.clone(), tpl, b))
                                        }
                                        _ => None,
                                    }
                                }
                                _ => None,
                            };
                        if let Some((name, f, binds)) = agg_target {
                            // 实参必须先按标量求值通过（含未使用参数：除零/越界等错误不能被回退绕过）；
                            // 仅当实参是标量值模型装不下的聚合字面量时才允许继续回退。
                            let mut args_ok = true;
                            let mut arg_err: Option<String> = None;
                            for a in args {
                                match self.eval_const_expr_hint(a, bound, depth + 1, None) {
                                    Ok(_) => {}
                                    Err(e) => {
                                        if e.contains("仅支持整数/bool/字符/浮点") {
                                            continue;
                                        }
                                        match self.const_agg_arg_check(a, bound, depth + 1) {
                                            Ok(true) => {}
                                            Ok(false) => {
                                                args_ok = false;
                                                arg_err = Some(e);
                                                break;
                                            }
                                            Err(inner) => {
                                                args_ok = false;
                                                arg_err = Some(inner);
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                            if !args_ok {
                                return Err(arg_err.unwrap_or(scalar_err));
                            }
                            if let Ok(expr) = self.const_fn_aggregate_return_with_binds(
                                &name, f, args, bound, &binds,
                            ) {
                                if let Ok(expr) = self.expand_const_aggregate_init(expr, bound) {
                                    if let Ok(v) =
                                        self.eval_const_expr_hint(&expr, bound, depth + 1, hint)
                                    {
                                        return Ok(v);
                                    }
                                }
                            }
                        }
                        Err(scalar_err)
                    }
                }
            }
            Expr::Paren(inner) => self.eval_const_expr_hint(inner, bound, depth, hint),
            // 2027-01-02 GL-11a：const 泛型实参/默认值里的 `match` 表达式——标量字面量/`_` 模式与
            // 可选守卫；枚举变体/载荷绑定（值模型暂不含枚举）显式报错。
            Expr::Match {
                scrutinee, arms, ..
            } => {
                let sv = self.eval_const_expr_hint(scrutinee, bound, depth + 1, None)?;
                for arm in arms {
                    let matched = match (&arm.pat, sv) {
                        (MatchPat::Wild, _) => true,
                        (MatchPat::Bool { value, .. }, ConstArgValue::Bool(b)) => *value == b,
                        (MatchPat::Char { value, .. }, ConstArgValue::Char(c)) => *value == c,
                        (MatchPat::Int {
                            value, negative, ..
                        }, ConstArgValue::Int(v)) => {
                            let p = if *negative {
                                value.wrapping_neg()
                            } else {
                                *value
                            };
                            p == v
                        }
                        (MatchPat::Int { .. }, _)
                        | (MatchPat::Bool { .. }, _)
                        | (MatchPat::Char { .. }, _) => false,
                        (MatchPat::Variant { .. } | MatchPat::GenericVariant { .. }, _) => {
                            return Err(
                                "const 泛型实参里的 match 仅支持标量字面量与 `_` 模式（枚举变体/载荷绑定暂不支持）"
                                    .to_string(),
                            )
                        }
                        (MatchPat::Destructure { .. }, _) => {
                            return Err(
                                "const 泛型实参里的 match 仅支持标量字面量与 `_` 模式（元组/结构体/Box 解构模式暂不支持）"
                                    .to_string(),
                            )
                        }
                        (MatchPat::Error, _) => {
                            return Err("match 模式有语法错误，无法求值".to_string())
                        }
                    };
                    if !matched {
                        continue;
                    }
                    if let Some(guard) = &arm.guard {
                        let g = self.eval_const_expr_hint(guard, bound, depth + 1, None)?;
                        let ConstArgValue::Bool(gb) = g else {
                            return Err("const fn 的 match 守卫条件必须是 bool 常量".to_string());
                        };
                        if !gb {
                            continue;
                        }
                    }
                    return self.eval_const_expr_hint(&arm.body, bound, depth + 1, hint);
                }
                Err(
                    "const 泛型实参里的 match 没有匹配的分支（需要 `_` 兜底）".to_string(),
                )
            }
            // GL-11a（2027-01-01）：const 泛型实参里的聚合字段 `T.1`/`S.x`/嵌套 `T.0.1`/别名链。
            // 取字段初值后继续按常量表达式求值（结果仍须 integer/bool；顶层须 usize）。
            Expr::Field { base, name, .. } => {
                let elem = self.const_field_expr(base, name, bound, depth)?;
                self.eval_const_expr_hint(&elem, bound, depth + 1, hint)
            }
            // GL-11a（2027-01-01）：const 泛型实参里的数组下标 `A[1]`/`A[I]`/嵌套 `NEST[1][0]`/字段后标。
            // 取元素初值后继续按常量表达式求值（结果仍须 integer/bool；顶层须 usize）。
            Expr::Index { base, index, .. } => {
                let elem = self.const_index_expr(base, index, bound, depth)?;
                self.eval_const_expr_hint(&elem, bound, depth + 1, hint)
            }
            Expr::Path(n, _) => {
                if let Some(v) = bound.get(n) {
                    return Ok(*v);
                }
                if let Some(v) = self.cur_consts.get(n) {
                    return Ok(*v);
                }
                if let Some(def) = self.const_defs.get(n) {
                    // 2027-01-01 GL-11a：按顶层 const 声明类型提示浮点位宽（`const F: f32 = 0.1` → f32）。
                    let h = self
                        .const_types
                        .get(n)
                        .and_then(|ty| const_float_decl_bits(ty));
                    return self.eval_const_expr_hint(def, bound, depth + 1, h);
                }
                Err(format!("`{n}` 不是 const 参数或顶层 `const` 名"))
            }
            Expr::Unary {
                op: ast::UnOp::Not,
                expr,
                ..
            } => {
                let v = self.eval_const_expr_hint(expr, bound, depth, None)?;
                match v {
                    ConstArgValue::Bool(b) => Ok(ConstArgValue::Bool(!b)),
                    ConstArgValue::Int(_) => Err(
                        "const 表达式 `!` 只能作用于布尔操作数（得到整数）".to_string(),
                    ),
                    ConstArgValue::SInt { .. } => Err(
                        "const 表达式 `!` 只能作用于布尔操作数（得到有符号整数）".to_string(),
                    ),
                    ConstArgValue::Char(_) => Err(
                        "const 表达式 `!` 只能作用于布尔操作数（得到字符）".to_string(),
                    ),
                    ConstArgValue::Float { .. } => Err(
                        "const 表达式 `!` 只能作用于布尔操作数（得到浮点数）".to_string(),
                    ),
                    ConstArgValue::Agg(_) => Err(
                        "const 表达式 `!` 只能作用于布尔操作数（得到结构体/枚举常量）".to_string(),
                    ),
                }
            }
            // 2027-01-02 GL-11a：解引用读取——引用局部/参数在聚合回退代入后成 `*(&expr)`；
            // 直接剥掉一层引用按表达式求值（指针解引用/解引用赋值仍不支持）。
            Expr::Unary {
                op: ast::UnOp::Deref,
                expr,
                ..
            } => {
                let mut inner = expr.as_ref();
                while let Expr::Paren(p) = inner {
                    inner = p.as_ref();
                }
                // 连续 `*` 与 `&` 成对抵消（`*q` 剥一层、`**q` 剥两层）。
                let mut derefs = 1usize;
                while let Expr::Unary {
                    op: ast::UnOp::Deref,
                    expr: inner_expr,
                    ..
                } = inner
                {
                    derefs += 1;
                    inner = inner_expr.as_ref();
                    while let Expr::Paren(p) = inner {
                        inner = p.as_ref();
                    }
                }
                let mut stripped = 0usize;
                while stripped < derefs {
                    if let Expr::Unary {
                        op: ast::UnOp::Ref | ast::UnOp::RefMut,
                        expr: inner_expr,
                        ..
                    } = inner
                    {
                        stripped += 1;
                        inner = inner_expr.as_ref();
                        while let Expr::Paren(p) = inner {
                            inner = p.as_ref();
                        }
                    } else {
                        break;
                    }
                }
                if stripped == derefs {
                    self.eval_const_expr_hint(inner, bound, depth + 1, hint)
                } else {
                    Err(
                        "const 表达式解引用只支持对 `&`/`&mut` 引用表达式（指针解引用暂不支持）"
                            .to_string(),
                    )
                }
            }
            Expr::Unary {
                op: ast::UnOp::Neg,
                expr,
                ..
            } => {
                // 有符号最小值的字面量写法（`-128i8`/`-32768i16`/`-2147483648i32`/`-9223372036854775808i64`）：
                // 正的部分本身超出有符号上限，先在此按二补码接受，避免 `128i8` 先被范围检查拒掉。
                let mut inner = expr.as_ref();
                while let Expr::Paren(p) = inner {
                    inner = p.as_ref();
                }
                if let Expr::Int {
                    value,
                    suffix: Some(s),
                    ..
                } = inner
                {
                    if let Some(bits) = const_signed_suffix_bits(s) {
                        let (lo, _) = const_sint_range(bits);
                        if (*value as i128) == -lo {
                            return Ok(ConstArgValue::SInt {
                                raw: const_sint_raw(lo, bits),
                                bits,
                                isize: false,
                            });
                        }
                    }
                    if s == "isize" {
                        let bits = self.pointer_bits;
                        let (lo, _) = const_sint_range(bits);
                        if (*value as i128) == -lo {
                            return Ok(ConstArgValue::SInt {
                                raw: const_sint_raw(lo, bits),
                                bits,
                                isize: true,
                            });
                        }
                    }
                }
                let v0 = self.eval_const_expr_hint(expr, bound, depth, hint)?;
                match v0 {
                    ConstArgValue::SInt { raw, bits, isize } => Ok(ConstArgValue::SInt {
                        raw: raw.wrapping_neg() & const_sint_mask(bits),
                        bits,
                        isize,
                    }),
                    ConstArgValue::Int(v) => {
                        if v == 0 {
                            Ok(ConstArgValue::Int(0))
                        } else {
                            if v > (1u64 << 63) {
                                return Err(format!(
                                    "const 表达式整数字面量 `-{v}` 超出 i64 范围"
                                ));
                            }
                            Ok(ConstArgValue::SInt {
                                raw: 0u64.wrapping_sub(v),
                                bits: 64,
                                isize: false,
                            })
                        }
                    }
                    ConstArgValue::Bool(_) => {
                        Err("const 表达式 `-` 需要整数操作数（得到 bool）".to_string())
                    }
                    ConstArgValue::Char(_) => {
                        Err("const 表达式 `-` 需要整数操作数（得到字符）".to_string())
                    }
                    ConstArgValue::Float { v, bits } => Ok(ConstArgValue::Float {
                        v: -l_types::const_eval::float_round(v, bits),
                        bits,
                    }),
                    ConstArgValue::Agg(_) => Err(
                        "const 表达式 `-` 需要整数操作数（得到结构体/枚举常量）".to_string(),
                    ),
                }
            }
            // 2027-01-01 GL-11a：`as` 支持无符号整数（截断；usize/u64 恒等；bool/char/浮点→整数）
            // 与浮点目标（整数→浮点 f32 一次舍入、浮点↔浮点按宽度规整）；NaN/无穷/越界报错（同 l-mir R2）。
            Expr::Cast { expr, ty, .. } => {
                let v = self.eval_const_expr(expr, bound, depth)?;
                if let Some(to_bits) = const_arg_float_target(ty) {
                    return match v {
                        ConstArgValue::Int(x) => Ok(ConstArgValue::Float {
                            v: l_types::const_eval::int_to_float(x, 64, false, to_bits),
                            bits: to_bits,
                        }),
                        ConstArgValue::SInt { raw, bits, .. } => Ok(ConstArgValue::Float {
                            v: l_types::const_eval::int_to_float(raw, bits, true, to_bits),
                            bits: to_bits,
                        }),
                        ConstArgValue::Float { v: x, bits: from } => {
                            let x = l_types::const_eval::float_round(x, from);
                            Ok(ConstArgValue::Float {
                                v: l_types::const_eval::float_round(x, to_bits),
                                bits: to_bits,
                            })
                        }
                        ConstArgValue::Bool(_) => Err(
                            "const 泛型表达式的 `as` 不支持 bool→浮点（先转整数再转浮点）".to_string(),
                        ),
                        ConstArgValue::Char(_) => Err(
                            "const 泛型表达式的 `as` 不支持 字符→浮点（先转整数再转浮点）".to_string(),
                        ),
                        ConstArgValue::Agg(_) => Err(
                            "const 泛型表达式的 `as` 不支持 结构体/枚举常量→浮点".to_string(),
                        ),
                    };
                }
                // 2027-01-02 GL-11a：`as` 到有符号整数（i8/i16/i32/i64/isize；截断/符号扩展）。
                if let Some(to_bits) = const_arg_sint_bits(ty, self.pointer_bits) {
                    let mask = const_sint_mask(to_bits);
                    let raw = match v {
                        ConstArgValue::Int(x) => x & mask,
                        ConstArgValue::SInt { raw, bits, .. } => {
                            const_sint_raw(l_types::const_eval::int_sext(raw, bits) as i128, to_bits)
                        }
                        ConstArgValue::Bool(b) => (b as u64) & mask,
                        ConstArgValue::Char(c) => (c as u32 as u64) & mask,
                        ConstArgValue::Float { v: x, bits } => l_types::const_eval::float_to_int(
                            l_types::const_eval::float_round(x, bits),
                            to_bits,
                            true,
                        )?,
                        ConstArgValue::Agg(_) => {
                            return Err(
                                "const 泛型表达式的 `as` 不支持 结构体/枚举常量→有符号整数"
                                    .to_string(),
                            )
                        }
                    };
                    return Ok(ConstArgValue::SInt {
                        raw,
                        bits: to_bits,
                        isize: const_arg_is_isize(ty),
                    });
                }
                let Some(to_bits) = const_arg_uint_bits(ty, self.pointer_bits) else {
                    return Err(
                        "const 泛型表达式的 `as` 只支持整数类型（u8/u16/u32/u64/usize、i8/i16/i32/i64/isize）或浮点类型（f32/f64）"
                            .to_string(),
                    );
                };
                let mask = if to_bits >= 64 {
                    u64::MAX
                } else {
                    (1u64 << to_bits) - 1
                };
                Ok(ConstArgValue::Int(match v {
                    ConstArgValue::Int(x) => x & mask,
                    ConstArgValue::SInt { raw, bits, .. } => {
                        (l_types::const_eval::int_sext(raw, bits) as u64) & mask
                    }
                    ConstArgValue::Bool(b) => (b as u64) & mask,
                    ConstArgValue::Char(c) => (c as u32 as u64) & mask,
                    ConstArgValue::Float { v: x, bits } => l_types::const_eval::float_to_int(
                        l_types::const_eval::float_round(x, bits),
                        to_bits,
                        false,
                    )?,
                    ConstArgValue::Agg(_) => {
                        return Err(
                            "const 泛型表达式的 `as` 不支持 结构体/枚举常量→整数".to_string(),
                        )
                    }
                }))
            }
            Expr::Binary { op, lhs, rhs, .. } => {
                // 2027-01-01 OQ-U-06：逻辑 `&&`/`||` 短路（右侧除法/溢出不应被求值，与运行期/普通常量一致）。
                if matches!(op, ast::BinOp::And | ast::BinOp::Or) {
                    let a = self.eval_const_expr_hint(lhs, bound, depth, None)?;
                    let lb = match a {
                        ConstArgValue::Bool(b) => b,
                        _ => {
                            return Err(
                                "const 泛型实参的 `&&`/`||` 只能作用于布尔常量".to_string()
                            )
                        }
                    };
                    if matches!(op, ast::BinOp::And) && !lb {
                        return Ok(ConstArgValue::Bool(false));
                    }
                    if matches!(op, ast::BinOp::Or) && lb {
                        return Ok(ConstArgValue::Bool(true));
                    }
                    let b = self.eval_const_expr_hint(rhs, bound, depth, None)?;
                    return match b {
                        ConstArgValue::Bool(rb) => Ok(ConstArgValue::Bool(rb)),
                        _ => Err(
                            "const 泛型实参的 `&&`/`||` 只能作用于布尔常量".to_string(),
                        ),
                    };
                }
                let a = self.eval_const_expr_hint(lhs, bound, depth, hint)?;
                let b = self.eval_const_expr_hint(rhs, bound, depth, hint)?;
                // 2027-01-01 OQ-U-06：比较 → bool 中间值（整数按 usize 无符号比较；bool 支持 ==/!=）。
                match op {
                    ast::BinOp::Eq | ast::BinOp::Ne => {
                        let eq = if let (ConstArgValue::Bool(x), ConstArgValue::Bool(y)) = (a, b) {
                            x == y
                        } else if let (ConstArgValue::Char(x), ConstArgValue::Char(y)) = (a, b) {
                            x == y
                        } else if let (
                            ConstArgValue::Float { v: x, bits: bx },
                            ConstArgValue::Float { v: y, bits: by },
                        ) = (a, b)
                        {
                            if bx != by {
                                return Err(
                                    "const 表达式比较两侧浮点宽度不一致（需要显式 `as` 转换）"
                                        .to_string(),
                                );
                            }
                            l_types::const_eval::float_compare(
                                l_types::const_eval::CompareOp::Eq,
                                x,
                                y,
                                bx,
                            )
                        } else if let Some((x, y, _, _)) = const_sint_pair(a, b)? {
                            x == y
                        } else {
                            let x = a.as_int().ok_or_else(|| {
                                "const 表达式比较需要同为整数或同为 bool（或同为字符/浮点；得到混用）"
                                    .to_string()
                            })?;
                            let y = b.as_int().ok_or_else(|| {
                                "const 表达式比较需要同为整数或同为 bool（或同为字符/浮点；得到混用）"
                                    .to_string()
                            })?;
                            x == y
                        };
                        let r = if matches!(op, ast::BinOp::Eq) { eq } else { !eq };
                        return Ok(ConstArgValue::Bool(r));
                    }
                    ast::BinOp::Lt | ast::BinOp::Le | ast::BinOp::Gt | ast::BinOp::Ge => {
                        let r = if let (
                            ConstArgValue::Float { v: x, bits: bx },
                            ConstArgValue::Float { v: y, bits: by },
                        ) = (a, b)
                        {
                            if bx != by {
                                return Err(
                                    "const 表达式比较两侧浮点宽度不一致（需要显式 `as` 转换）"
                                        .to_string(),
                                );
                            }
                            use l_types::const_eval::CompareOp as C;
                            let cop = match op {
                                ast::BinOp::Lt => C::Lt,
                                ast::BinOp::Le => C::Le,
                                ast::BinOp::Gt => C::Gt,
                                _ => C::Ge,
                            };
                            l_types::const_eval::float_compare(cop, x, y, bx)
                        } else if let (ConstArgValue::Char(x), ConstArgValue::Char(y)) = (a, b) {
                            match op {
                                ast::BinOp::Lt => x < y,
                                ast::BinOp::Le => x <= y,
                                ast::BinOp::Gt => x > y,
                                _ => x >= y,
                            }
                        } else if let Some((x, y, _, _)) = const_sint_pair(a, b)? {
                            match op {
                                ast::BinOp::Lt => x < y,
                                ast::BinOp::Le => x <= y,
                                ast::BinOp::Gt => x > y,
                                _ => x >= y,
                            }
                        } else {
                            let x = match a {
                                ConstArgValue::Int(v) => v,
                                ConstArgValue::Bool(_) => {
                                    return Err(
                                        "const 表达式大小比较需要整数操作数（得到 bool）"
                                            .to_string(),
                                    )
                                }
                                ConstArgValue::Char(_) => {
                                    return Err(
                                        "const 表达式大小比较需要同为整数或同为字符（得到混用）"
                                            .to_string(),
                                    )
                                }
                                ConstArgValue::Float { .. } => {
                                    return Err(
                                        "const 表达式大小比较需要同为整数、同为字符或同为浮点（得到混用）"
                                            .to_string(),
                                    )
                                }
                                ConstArgValue::SInt { .. } => {
                                    return Err(
                                        "const 表达式大小比较需要同为整数、同为字符或同为浮点（得到混用）"
                                            .to_string(),
                                    )
                                }
                                ConstArgValue::Agg(_) => {
                                    return Err(
                                        "const 表达式大小比较需要整数操作数（得到结构体/枚举常量）"
                                            .to_string(),
                                    )
                                }
                            };
                            let y = match b {
                                ConstArgValue::Int(v) => v,
                                ConstArgValue::Bool(_) => {
                                    return Err(
                                        "const 表达式大小比较需要整数操作数（得到 bool）"
                                            .to_string(),
                                    )
                                }
                                ConstArgValue::Char(_) => {
                                    return Err(
                                        "const 表达式大小比较需要同为整数或同为字符（得到混用）"
                                            .to_string(),
                                    )
                                }
                                ConstArgValue::Float { .. } => {
                                    return Err(
                                        "const 表达式大小比较需要同为整数、同为字符或同为浮点（得到混用）"
                                            .to_string(),
                                    )
                                }
                                ConstArgValue::SInt { .. } => {
                                    return Err(
                                        "const 表达式大小比较需要同为整数、同为字符或同为浮点（得到混用）"
                                            .to_string(),
                                    )
                                }
                                ConstArgValue::Agg(_) => {
                                    return Err(
                                        "const 表达式大小比较需要整数操作数（得到结构体/枚举常量）"
                                            .to_string(),
                                    )
                                }
                            };
                            match op {
                                ast::BinOp::Lt => x < y,
                                ast::BinOp::Le => x <= y,
                                ast::BinOp::Gt => x > y,
                                _ => x >= y,
                            }
                        };
                        return Ok(ConstArgValue::Bool(r));
                    }
                    _ => {}
                }
                // 2027-01-01 GL-11a：浮点二元运算（宽度须一致；与整数/字符/bool 混用需显式 `as`）。
                if let (
                    ConstArgValue::Float { v: x, bits: bx },
                    ConstArgValue::Float { v: y, bits: by },
                ) = (a, b)
                {
                    if bx != by {
                        return Err(
                            "const 表达式浮点运算两侧宽度不一致（需要显式 `as` 转换）".to_string(),
                        );
                    }
                    use l_types::const_eval::FloatOp as F;
                    let fop = match op {
                        ast::BinOp::Add => F::Add,
                        ast::BinOp::Sub => F::Sub,
                        ast::BinOp::Mul => F::Mul,
                        ast::BinOp::Div => F::Div,
                        ast::BinOp::Rem => F::Rem,
                        _ => {
                            return Err(
                                "const 表达式浮点只支持 `+ - * / %`（位运算/移位需整数）".to_string(),
                            )
                        }
                    };
                    return l_types::const_eval::float_binop(fop, x, y, bx)
                        .map(|v| ConstArgValue::Float { v, bits: bx });
                }
                if matches!(a, ConstArgValue::Float { .. })
                    || matches!(b, ConstArgValue::Float { .. })
                {
                    return Err("整数与浮点不能直接混用（需要显式 `as` 转换）".to_string());
                }
                if let Some((x, y, bits, isize_ty)) = const_sint_pair(a, b)? {
                    let (lo, hi) = const_sint_range(bits);
                    let name = if isize_ty {
                        "isize"
                    } else {
                        const_sint_name(bits)
                    };
                    let checked = |r: i128, what: &str| -> Result<u64, String> {
                        if r < lo || r > hi {
                            return Err(format!(
                                "const 表达式有符号溢出（{what} 超出 {name} 范围）"
                            ));
                        }
                        Ok(const_sint_raw(r, bits))
                    };
                    let mask = const_sint_mask(bits);
                    let raw = match op {
                        ast::BinOp::Add => checked(x + y, "加法")?,
                        ast::BinOp::Sub => checked(x - y, "减法")?,
                        ast::BinOp::Mul => checked(x * y, "乘法")?,
                        ast::BinOp::Div => {
                            if y == 0 {
                                return Err("const 表达式除零".to_string());
                            }
                            checked(x / y, "除法")?
                        }
                        ast::BinOp::Rem => {
                            if y == 0 {
                                return Err("const 表达式除零".to_string());
                            }
                            checked(x % y, "取余")?
                        }
                        ast::BinOp::BitAnd => (x as u64 & y as u64) & mask,
                        ast::BinOp::BitOr => (x as u64 | y as u64) & mask,
                        ast::BinOp::BitXor => (x as u64 ^ y as u64) & mask,
                        ast::BinOp::Shl => {
                            if y < 0 || y >= bits as i128 {
                                return Err(format!(
                                    "const 表达式移位位数 `{y}` 超出 {name} 范围"
                                ));
                            }
                            ((x as u64) << (y as u32)) & mask
                        }
                        ast::BinOp::Shr => {
                            if y < 0 || y >= bits as i128 {
                                return Err(format!(
                                    "const 表达式移位位数 `{y}` 超出 {name} 范围"
                                ));
                            }
                            ((x >> (y as u32)) as u64) & mask
                        }
                        _ => {
                            return Err(
                                "const 表达式不支持的二元运算符（有符号整数）".to_string()
                            )
                        }
                    };
                    return Ok(ConstArgValue::SInt {
                        raw,
                        bits,
                        isize: isize_ty,
                    });
                }
                let a = match a {
                    ConstArgValue::Int(v) => v,
                    ConstArgValue::Bool(_) => {
                        return Err(
                            "const 表达式算术/位运算需要整数操作数（得到 bool）".to_string()
                        )
                    }
                    ConstArgValue::Char(_) => {
                        return Err(
                            "const 表达式算术/位运算需要整数操作数（得到字符）".to_string()
                        )
                    }
                    ConstArgValue::Float { .. } => {
                        return Err("整数与浮点不能直接混用（需要显式 `as` 转换）".to_string())
                    }
                    ConstArgValue::SInt { .. } => {
                        return Err("const 表达式有符号整数与其它类型混用（需要显式 `as` 转换）".to_string())
                    }
                    ConstArgValue::Agg(_) => {
                        return Err("const 表达式算术/位运算不支持结构体/枚举常量".to_string())
                    }
                };
                let b = match b {
                    ConstArgValue::Int(v) => v,
                    ConstArgValue::Bool(_) => {
                        return Err(
                            "const 表达式算术/位运算需要整数操作数（得到 bool）".to_string()
                        )
                    }
                    ConstArgValue::Char(_) => {
                        return Err(
                            "const 表达式算术/位运算需要整数操作数（得到字符）".to_string()
                        )
                    }
                    ConstArgValue::Float { .. } => {
                        return Err("整数与浮点不能直接混用（需要显式 `as` 转换）".to_string())
                    }
                    ConstArgValue::SInt { .. } => {
                        return Err("const 表达式有符号整数与其它类型混用（需要显式 `as` 转换）".to_string())
                    }
                    ConstArgValue::Agg(_) => {
                        return Err("const 表达式算术/位运算不支持结构体/枚举常量".to_string())
                    }
                };
                let v = match op {
                    ast::BinOp::Add => a
                        .checked_add(b)
                        .ok_or_else(|| format!("const 表达式溢出：{a} + {b}"))?,
                    ast::BinOp::Sub => {
                        if a >= b {
                            a - b
                        } else {
                            return Err(format!(
                                "const 表达式得到负数 `{a} - {b}`（需要 usize 常量）"
                            ));
                        }
                    }
                    ast::BinOp::Mul => a
                        .checked_mul(b)
                        .ok_or_else(|| format!("const 表达式溢出：{a} * {b}"))?,
                    ast::BinOp::Div => {
                        if b == 0 {
                            return Err("const 表达式除以 0".to_string());
                        }
                        a / b
                    }
                    ast::BinOp::Rem => {
                        if b == 0 {
                            return Err("const 表达式对 0 取余".to_string());
                        }
                        a % b
                    }
                    ast::BinOp::BitAnd => a & b,
                    ast::BinOp::BitOr => a | b,
                    ast::BinOp::BitXor => a ^ b,
                    ast::BinOp::Shl | ast::BinOp::Shr => {
                        if b >= 64 {
                            return Err(format!("const 表达式移位位数越界：{b}（应为 0..63）"));
                        }
                        if matches!(op, ast::BinOp::Shl) {
                            a << b
                        } else {
                            a >> b
                        }
                    }
                    _ => {
                        return Err(
                            "const 泛型实参只支持 `+ - * / % & | ^ << >>`、比较、`as` 无符号整数/浮点转换"
                                .to_string(),
                        )
                    }
                };
                Ok(ConstArgValue::Int(v))
            }
            _ => Err(
                "仅支持整数/bool/字符/浮点/const 名/`N`/`+ - * / % & | ^ <<`、`>>`/比较/逻辑（顶层可用；右操作数带括号时整体加括号）、`!`、`as` 无符号整数/浮点转换的常量表达式"
                    .to_string(),
            ),
        }
    }

    /// GL-11a（2027-01-01）：const 实参里的聚合字段访问——把 base 解析成聚合初值 AST 后取字段。
    /// 支持顶层 `const` 元组/结构体、嵌套字段与别名链；const 参数（整数）取字段明确报错。
    /// 2027-01-02 GL-11a：聚合返回的 const fn（`let`/局部赋值/`if`/循环/`break`/`continue`/
    /// `return`/尾表达式）——把实参代入返回表达式；字段/下标赋值等暂拒。
    fn const_fn_aggregate_return(
        &self,
        name: &str,
        args: &[Expr],
        bound: &HashMap<String, ConstArgValue>,
    ) -> Result<Expr, String> {
        let Some(f) = self.const_fns.get(name) else {
            return Err(format!("`{name}` 不是本文件可调用的非泛型 const fn"));
        };
        if args.len() != f.params.len() {
            return Err(format!(
                "const fn `{name}` 需要 {} 个实参，给了 {} 个",
                f.params.len(),
                args.len()
            ));
        }
        let mut env = AggEnv::new();
        env.push_scope();
        for (p, a) in f.params.iter().zip(args.iter()) {
            env.declare(p.name.clone(), a.clone());
        }
        let mut fuel = 4096u32;
        match self.aggregate_block(name, &f.body, &mut env, bound, 0, &mut fuel)? {
            AggFlow::Value(expr) => Ok(expr),
            AggFlow::Normal => Err(format!("const fn `{name}` 没有返回值")),
            AggFlow::Break | AggFlow::Continue => {
                Err("const fn 的 `break`/`continue` 只能出现在循环里".to_string())
            }
        }
    }

    /// 2027-01-02 GL-11a：泛型 const fn 模板的聚合返回符号求值（const 泛型参数绑定进 bound）。
    fn const_fn_aggregate_return_with_binds(
        &self,
        name: &str,
        f: &FnDecl,
        args: &[Expr],
        bound: &HashMap<String, ConstArgValue>,
        binds: &[(String, ConstArgValue)],
    ) -> Result<Expr, String> {
        if args.len() != f.params.len() {
            return Err(format!(
                "const fn `{name}` 需要 {} 个实参，给了 {} 个",
                f.params.len(),
                args.len()
            ));
        }
        let mut local_bound = bound.clone();
        for (n, v) in binds {
            local_bound.insert(n.clone(), *v);
        }
        let mut env = AggEnv::new();
        env.push_scope();
        for (p, a) in f.params.iter().zip(args.iter()) {
            env.declare(p.name.clone(), a.clone());
        }
        let mut fuel = 4096u32;
        let binds_map: HashMap<String, ConstArgValue> = binds.iter().cloned().collect();
        match self.aggregate_block(name, &f.body, &mut env, &local_bound, 0, &mut fuel)? {
            AggFlow::Value(expr) => Ok(self.subst_const_expr_pool(&expr, &binds_map)),
            AggFlow::Normal => Err(format!("const fn `{name}` 没有返回值")),
            AggFlow::Break | AggFlow::Continue => {
                Err("const fn 的 `break`/`continue` 只能出现在循环里".to_string())
            }
        }
    }

    /// 2027-01-02 GL-11a：聚合返回 const fn 的聚合地点读取（局部/字段链/常量下标）。
    fn agg_get_place(
        &self,
        place: &Expr,
        env: &AggEnv,
        bound: &HashMap<String, ConstArgValue>,
    ) -> Result<Expr, String> {
        match place {
            Expr::Paren(inner) => self.agg_get_place(inner, env, bound),
            Expr::Path(local, _) => env
                .values
                .get(local)
                .cloned()
                .ok_or_else(|| format!("const fn 聚合返回时找不到局部 `{local}`")),
            Expr::Field { base, name, span } => {
                if let Expr::Path(n, _) = base.as_ref() {
                    if let Some(place) = env.refs.get(n).cloned() {
                        let new_place = Expr::Field {
                            base: Box::new(place),
                            name: name.clone(),
                            span: *span,
                        };
                        return self.agg_get_place(&new_place, env, bound);
                    }
                }
                let b = self.agg_get_place(base, env, bound)?;
                self.agg_get_field(&b, name)
            }
            Expr::Index { base, index, span } => {
                if let Expr::Path(n, _) = base.as_ref() {
                    if let Some(place) = env.refs.get(n).cloned() {
                        let new_place = Expr::Index {
                            base: Box::new(place),
                            index: index.clone(),
                            span: *span,
                        };
                        return self.agg_get_place(&new_place, env, bound);
                    }
                }
                let b = self.agg_get_place(base, env, bound)?;
                let ix = subst_expr_map(index, &env.values);
                let idx = match self.eval_const_expr_hint(&ix, bound, 0, None)? {
                    ConstArgValue::Int(v) => v,
                    _ => return Err("const fn 聚合返回时的数组下标必须是整数常量".to_string()),
                };
                self.agg_get_index(&b, idx)
            }
            // 2027-01-02 GL-11a：引用局部解引用读取 `*p`（复合赋值/读取）——经地方别名解析。
            Expr::Unary {
                op: ast::UnOp::Deref,
                expr,
                ..
            } => {
                let mut inner = expr.as_ref();
                while let Expr::Paren(p) = inner {
                    inner = p.as_ref();
                }
                if let Expr::Path(n, _) = inner {
                    if let Some(place) = env.refs.get(n).cloned() {
                        return self.agg_get_place(&place, env, bound);
                    }
                }
                if let Expr::Unary {
                    op: ast::UnOp::Ref | ast::UnOp::RefMut,
                    expr: inner,
                    ..
                } = inner
                {
                    return self.agg_get_place(inner, env, bound);
                }
                Err(
                    "const fn 聚合返回时的解引用读取只支持引用局部（指针解引用仍不支持）"
                        .to_string(),
                )
            }
            _ => Err(
                "const fn 聚合返回时暂只支持局部变量/字段/常量下标/引用解引用的读取".to_string(),
            ),
        }
    }

    fn agg_get_field(&self, agg: &Expr, field: &str) -> Result<Expr, String> {
        match agg {
            Expr::Call { callee, args, .. } => {
                let Expr::Path(sname, _) = callee.as_ref() else {
                    return Err("const fn 聚合返回时的字段基不是结构体构造".to_string());
                };
                let Some(decl) = self.all_structs.get(sname) else {
                    return Err(format!("`{sname}` 不是结构体，不能取字段 `{field}`"));
                };
                let Some(idx) = decl.fields.iter().position(|f| f.name == field) else {
                    return Err(format!("结构体 `{sname}` 没有字段 `{field}`"));
                };
                args.get(idx)
                    .cloned()
                    .ok_or_else(|| format!("结构体 `{sname}` 构造缺少字段 `{field}` 的实参"))
            }
            Expr::Tuple { elems, .. } => {
                let idx: usize = field
                    .parse()
                    .map_err(|_| format!("元组字段必须是 0 基下标（如 `.0`），这里是 `{field}`"))?;
                elems
                    .get(idx)
                    .cloned()
                    .ok_or_else(|| format!("元组没有字段 `.{idx}`（元数 {}）", elems.len()))
            }
            _ => Err(format!(
                "const fn 聚合返回时字段 `{field}` 的基不是结构体/元组构造（暂不支持）"
            )),
        }
    }

    fn agg_get_index(&self, agg: &Expr, idx: u64) -> Result<Expr, String> {
        match agg {
            Expr::ArrayLit { elems, .. } => elems
                .get(idx as usize)
                .cloned()
                .ok_or_else(|| format!("数组下标 {idx} 越界（长度 {}）", elems.len())),
            Expr::Repeat { value, count, .. } => {
                let len = match &**count {
                    Expr::Int { value, .. } => *value,
                    _ => return Err("const fn 聚合返回时的数组重复次数不是整数常量".to_string()),
                };
                if idx >= len {
                    return Err(format!("数组下标 {idx} 越界（长度 {len}）"));
                }
                Ok((**value).clone())
            }
            _ => Err("const fn 聚合返回时下标基不是数组字面量/重复（暂不支持）".to_string()),
        }
    }

    fn agg_set_field(&self, agg: &Expr, field: &str, new_expr: Expr) -> Result<Expr, String> {
        match agg {
            Expr::Call { callee, args, span } => {
                let Expr::Path(sname, _) = callee.as_ref() else {
                    return Err("const fn 聚合返回时字段赋值的基不是结构体构造".to_string());
                };
                let Some(decl) = self.all_structs.get(sname) else {
                    return Err(format!("`{sname}` 不是结构体，不能给字段 `{field}` 赋值"));
                };
                let Some(idx) = decl.fields.iter().position(|f| f.name == field) else {
                    return Err(format!("结构体 `{sname}` 没有字段 `{field}`"));
                };
                let mut args2 = args.clone();
                if idx >= args2.len() {
                    return Err(format!("结构体 `{sname}` 构造缺少字段 `{field}` 的实参"));
                }
                args2[idx] = new_expr;
                Ok(Expr::Call {
                    callee: callee.clone(),
                    args: args2,
                    span: *span,
                })
            }
            Expr::Tuple { elems, span } => {
                let idx: usize = field
                    .parse()
                    .map_err(|_| format!("元组字段必须是 0 基下标（如 `.0`），这里是 `{field}`"))?;
                if idx >= elems.len() {
                    return Err(format!("元组没有字段 `.{idx}`（元数 {}）", elems.len()));
                }
                let mut elems2 = elems.clone();
                elems2[idx] = new_expr;
                Ok(Expr::Tuple {
                    elems: elems2,
                    span: *span,
                })
            }
            _ => Err(format!(
                "const fn 聚合返回时字段 `{field}` 赋值的基不是结构体/元组构造（暂不支持）"
            )),
        }
    }

    fn agg_set_index(&self, agg: &Expr, idx: u64, new_expr: Expr) -> Result<Expr, String> {
        match agg {
            Expr::ArrayLit { elems, span } => {
                if idx >= elems.len() as u64 {
                    return Err(format!("数组下标 {idx} 越界（长度 {}）", elems.len()));
                }
                let mut elems2 = elems.clone();
                elems2[idx as usize] = new_expr;
                Ok(Expr::ArrayLit {
                    elems: elems2,
                    span: *span,
                })
            }
            Expr::Repeat { value, count, span } => {
                let len = match &**count {
                    Expr::Int { value, .. } => *value,
                    _ => return Err("const fn 聚合返回时的数组重复次数不是整数常量".to_string()),
                };
                if idx >= len {
                    return Err(format!("数组下标 {idx} 越界（长度 {len}）"));
                }
                let mut elems2 = vec![(**value).clone(); len as usize];
                elems2[idx as usize] = new_expr;
                Ok(Expr::ArrayLit {
                    elems: elems2,
                    span: *span,
                })
            }
            _ => Err("const fn 聚合返回时下标基不是数组字面量/重复数组（暂不支持）".to_string()),
        }
    }

    fn agg_set_place(
        &self,
        place: &Expr,
        new_expr: Expr,
        env: &mut AggEnv,
        bound: &HashMap<String, ConstArgValue>,
    ) -> Result<(), String> {
        match place {
            Expr::Paren(inner) => self.agg_set_place(inner, new_expr, env, bound),
            Expr::Path(local, _) => {
                if env.assign(local, new_expr) {
                    Ok(())
                } else {
                    Err(format!(
                        "const fn 聚合返回时不能给 `{local}` 赋值（只支持局部变量/参数）"
                    ))
                }
            }
            Expr::Field { base, name, span } => {
                if let Expr::Path(n, _) = base.as_ref() {
                    if let Some(place) = env.refs.get(n).cloned() {
                        let new_place = Expr::Field {
                            base: Box::new(place),
                            name: name.clone(),
                            span: *span,
                        };
                        return self.agg_set_place(&new_place, new_expr, env, bound);
                    }
                }
                let b = self.agg_get_place(base, env, bound)?;
                let updated = self.agg_set_field(&b, name, new_expr)?;
                self.agg_set_place(base, updated, env, bound)
            }
            Expr::Index { base, index, span } => {
                if let Expr::Path(n, _) = base.as_ref() {
                    if let Some(place) = env.refs.get(n).cloned() {
                        let new_place = Expr::Index {
                            base: Box::new(place),
                            index: index.clone(),
                            span: *span,
                        };
                        return self.agg_set_place(&new_place, new_expr, env, bound);
                    }
                }
                let b = self.agg_get_place(base, env, bound)?;
                let ix = subst_expr_map(index, &env.values);
                let idx = match self.eval_const_expr_hint(&ix, bound, 0, None)? {
                    ConstArgValue::Int(v) => v,
                    _ => return Err("const fn 聚合返回时的数组下标必须是整数常量".to_string()),
                };
                let updated = self.agg_set_index(&b, idx, new_expr)?;
                self.agg_set_place(base, updated, env, bound)
            }
            // 2027-01-02 GL-11a：解引用赋值 `*p = v`——p 是引用局部时经别名回写其地方；
            // 直接写 `*(&mut x) = v` 同样剥一层引用。只支持引用（指针解引用仍拒）。
            Expr::Unary {
                op: ast::UnOp::Deref,
                expr,
                ..
            } => {
                let mut inner = expr.as_ref();
                while let Expr::Paren(p) = inner {
                    inner = p.as_ref();
                }
                if let Expr::Path(n, _) = inner {
                    if let Some(place) = env.refs.get(n).cloned() {
                        return self.agg_set_place(&place, new_expr, env, bound);
                    }
                }
                if let Expr::Unary {
                    op: ast::UnOp::Ref | ast::UnOp::RefMut,
                    expr: inner,
                    ..
                } = inner
                {
                    return self.agg_set_place(inner, new_expr, env, bound);
                }
                Err(
                    "const fn 聚合返回时的解引用赋值只支持引用局部（`let p = &mut a; *p = …`）；指针解引用仍不支持"
                        .to_string(),
                )
            }
            _ => {
                Err("const fn 聚合返回时暂只支持局部变量/字段/常量下标/引用解引用赋值".to_string())
            }
        }
    }

    fn agg_normalize(&self, e: &Expr, bound: &HashMap<String, ConstArgValue>, span: Span) -> Expr {
        match self.eval_const_expr_hint(e, bound, 0, None) {
            Ok(v) => const_value_to_expr(v, span),
            Err(_) => e.clone(),
        }
    }

    /// 2027-01-02 GL-11a：聚合返回 const fn 的 `let` 初值（代入局部并展开返回聚合的 const fn）。
    fn agg_value_expr(
        &self,
        init: &Expr,
        env: &AggEnv,
        bound: &HashMap<String, ConstArgValue>,
    ) -> Result<Expr, String> {
        let e = subst_expr_map(init, &env.values);
        self.expand_const_aggregate_init(e, bound)
    }

    /// 2027-01-02 GL-11a：把模式绑定到聚合表达式（标识符/`_`/嵌套元组）。
    fn agg_bind_pat(
        &self,
        pat: &Pat,
        value: Expr,
        env: &mut AggEnv,
        bound: &HashMap<String, ConstArgValue>,
    ) -> Result<(), String> {
        match pat {
            Pat::Ident { name, .. } => {
                env.declare(name.clone(), value);
                Ok(())
            }
            Pat::Wild => Ok(()),
            Pat::Tuple { elems, .. } => {
                let Expr::Tuple { elems: vals, .. } = value else {
                    return Err(
                        "const fn 聚合返回时元组解构的初值不是元组（暂只支持元组字面量/返回元组的 const fn）"
                            .to_string(),
                    );
                };
                if elems.len() != vals.len() {
                    return Err(format!(
                        "元组模式有 {} 项，却匹配 {} 项",
                        elems.len(),
                        vals.len()
                    ));
                }
                for (p, v) in elems.iter().zip(vals.into_iter()) {
                    self.agg_bind_pat(p, v, env, bound)?;
                }
                Ok(())
            }
            // 2027-01-02 GL-11a：结构体解构 `let Pair { a, b } = p` / `let Wrap(x, _) = w`
            // （含 `字段: 模式` 重命名/嵌套）。
            Pat::Struct {
                name, tuple, elems, ..
            } => {
                let value = self.const_aggregate_init(&value, bound, 0)?;
                let value = self.expand_const_aggregate_init(value, bound)?;
                let Expr::Call { callee, args, .. } = &value else {
                    return Err(format!(
                        "const fn 聚合返回时结构体解构的初值不是 `{name}(...)` 构造（暂只支持结构体构造/返回结构体的 const fn）"
                    ));
                };
                let Expr::Path(sname, _) = callee.as_ref() else {
                    return Err(format!(
                        "const fn 聚合返回时结构体解构的初值不是 `{name}(...)` 构造（暂只支持结构体构造/返回结构体的 const fn）"
                    ));
                };
                if sname != name {
                    return Err(format!(
                        "结构体解构模式 `{name}` 与初值构造 `{sname}` 不一致"
                    ));
                }
                if *tuple {
                    if elems.len() != args.len() {
                        return Err(format!(
                            "元组结构体模式有 {} 项，却匹配 {} 项",
                            elems.len(),
                            args.len()
                        ));
                    }
                    for (p, v) in elems.iter().zip(args.clone().into_iter()) {
                        self.agg_bind_pat(p, v, env, bound)?;
                    }
                } else {
                    let Some(decl) = self.all_structs.get(name) else {
                        return Err(format!("`{name}` 不是结构体，不能解构"));
                    };
                    let fields: Vec<String> = decl.fields.iter().map(|f| f.name.clone()).collect();
                    for elem in elems {
                        match elem {
                            Pat::Ident { .. } => {}
                            Pat::Field { .. } | Pat::Wild => {}
                            _ => {
                                return Err(
                                    "const fn 聚合返回时具名结构体解构的元素暂只支持字段名/`字段: 模式`/`_`"
                                        .to_string(),
                                )
                            }
                        }
                        let (field, pat) = match elem {
                            Pat::Ident { name, .. } => (name.as_str(), elem),
                            Pat::Field { name, pat, .. } => (name.as_str(), pat.as_ref()),
                            Pat::Wild => continue,
                            _ => unreachable!(),
                        };
                        let Some(idx) = fields.iter().position(|f| f == field) else {
                            return Err(format!("结构体 `{name}` 没有字段 `{field}`"));
                        };
                        self.agg_bind_pat(pat, args[idx].clone(), env, bound)?;
                    }
                }
                Ok(())
            }
            _ => Err("const fn 聚合返回时的解构模式暂只支持标识符/`_`/嵌套元组/结构体".to_string()),
        }
    }

    /// 2027-01-02 GL-11a：聚合返回符号求值的单层模式匹配（`match`/`if let`/`while let`/
    /// `let ... else`）。返回 `Some(bindings)` 表示匹配（载荷绑定为表达式）；`None` 表示不匹配。
    fn agg_match_pattern(
        &self,
        pat: &MatchPat,
        value: &Expr,
        bound: &HashMap<String, ConstArgValue>,
    ) -> Result<Option<HashMap<String, Expr>>, String> {
        match pat {
            MatchPat::Wild => Ok(Some(HashMap::new())),
            MatchPat::Variant { path, bindings, .. } => {
                let Some((vpath, vargs)) = agg_enum_ctor(value) else {
                    return Ok(None);
                };
                if *path != vpath {
                    return Ok(None);
                }
                Ok(Some(agg_enum_bindings(bindings, &vargs)?))
            }
            MatchPat::GenericVariant {
                name,
                variant,
                bindings,
                ..
            } => {
                let Some((vpath, vargs)) = agg_enum_ctor(value) else {
                    return Ok(None);
                };
                if vpath.len() != 2 || vpath[0] != *name || vpath[1] != *variant {
                    return Ok(None);
                }
                Ok(Some(agg_enum_bindings(bindings, &vargs)?))
            }
            MatchPat::Bool { value: want, .. } => {
                let v = self.eval_const_expr_hint(value, bound, 0, None)?;
                Ok(match v {
                    ConstArgValue::Bool(b) if b == *want => Some(HashMap::new()),
                    _ => None,
                })
            }
            MatchPat::Char { value: want, .. } => {
                let v = self.eval_const_expr_hint(value, bound, 0, None)?;
                Ok(match v {
                    ConstArgValue::Char(c) if c == *want => Some(HashMap::new()),
                    _ => None,
                })
            }
            MatchPat::Int {
                value: want,
                negative,
                ..
            } => {
                let v = self.eval_const_expr_hint(value, bound, 0, None)?;
                let p = if *negative {
                    want.wrapping_neg()
                } else {
                    *want
                };
                Ok(match v {
                    ConstArgValue::Int(x) if x == p => Some(HashMap::new()),
                    _ => None,
                })
            }
            // GL-04f（2027-01-02）：解构模式——按聚合构造绑定（元组/结构体/元组结构体/嵌套）。
            MatchPat::Destructure { pat, .. } => {
                let value = self.const_aggregate_init(value, bound, 0)?;
                let mut env = AggEnv::new();
                self.agg_bind_pat(pat, value, &mut env, bound)?;
                Ok(Some(env.values))
            }
            MatchPat::Error => Err("match 模式有语法错误，无法求值".to_string()),
        }
    }

    /// 2027-01-02 GL-11a：`for v in <数组>` 的迭代数组元素（数组字面量/重复数组/顶层 const 数组）。
    fn agg_array_elems(
        &self,
        e: &Expr,
        bound: &HashMap<String, ConstArgValue>,
    ) -> Result<Vec<Expr>, String> {
        // 2027-01-02 GL-11a：for-each 的 `&arr`/`&mut arr`（Copy 元素按值遍历，与常规求值一致）
        // 先剥掉括号/引用外壳，再解析 const 数组/字面量/重复。
        let mut e = e.clone();
        loop {
            match &e {
                Expr::Paren(inner) => e = (**inner).clone(),
                Expr::Unary {
                    op: ast::UnOp::Ref | ast::UnOp::RefMut,
                    expr,
                    ..
                } => e = (**expr).clone(),
                _ => break,
            }
        }
        // 2027-01-02 GL-11a：数组切片 `arr[a..b]`/`arr[..]`/`&arr[a..]`——先取基数组元素再按范围截取。
        if let Expr::Slice {
            base, start, end, ..
        } = &e
        {
            let elems = self.agg_array_elems(base, bound)?;
            let len = elems.len() as u64;
            let s = match start {
                Some(x) => match self.eval_const_expr_hint(x, bound, 0, None)? {
                    ConstArgValue::Int(v) => v,
                    _ => return Err("const fn 的 for-each 切片起点不是整数常量".to_string()),
                },
                None => 0,
            };
            let t = match end {
                Some(x) => match self.eval_const_expr_hint(x, bound, 0, None)? {
                    ConstArgValue::Int(v) => v,
                    _ => return Err("const fn 的 for-each 切片终点不是整数常量".to_string()),
                },
                None => len,
            };
            if s > t || t > len {
                return Err(format!(
                    "const fn 的 for-each 切片范围 {s}..{t} 越界（数组长度 {len}）"
                ));
            }
            return Ok(elems[s as usize..t as usize].to_vec());
        }
        let e = self.const_aggregate_init(&e, bound, 0)?;
        let e = self.expand_const_aggregate_init(e, bound)?;
        match &e {
            Expr::ArrayLit { elems, .. } => Ok(elems.clone()),
            Expr::Repeat { value, count, .. } => {
                let n = match self.eval_const_expr_hint(count, bound, 0, None)? {
                    ConstArgValue::Int(v) => v,
                    _ => return Err("const fn 的 for-each 重复次数不是整数常量".to_string()),
                };
                if n > 4096 {
                    return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                }
                Ok(vec![(**value).clone(); n as usize])
            }
            _ => Err(
                "const fn 的 for-each 暂只支持数组字面量/重复/顶层 const 数组（含 `&`/`&mut` 引用与数组切片；Vec 仍不支持）"
                    .to_string(),
            ),
        }
    }

    /// 2027-01-02 GL-11a：聚合返回 const fn 的符号块执行（`let`/赋值/`if`/循环/`break`/
    /// `continue`/`return`/尾表达式）。
    /// 2027-01-02 GL-11a：const fn 引用实参调用内联（`setref(&mut a)`/`inc(&mut s.f)`/
    /// `let r = inc(&mut a)`/`return inc(r)`）。引用实参的地方值先复制到临时局部，引用参数
    /// 经别名指向临时局部；函数体在调用方聚合环境中执行，结束后把临时局部最新值回写调用方
    /// 地方（局部/字段链/下标/解引用别名）。返回 `Ok(None)` 表示不是带引用实参的 const fn 调用。
    fn inline_const_fn_ref_call(
        &self,
        e: &Expr,
        env: &mut AggEnv,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<Option<Expr>, String> {
        let mut call = e;
        while let Expr::Paren(inner) = call {
            call = inner;
        }
        let Expr::Call { callee, args, span } = call else {
            return Ok(None);
        };
        // 引用实参（`&mut place`/`&place` 或调用方引用局部）→ 调用方地方表达式。
        let mut arg_places: Vec<Option<Expr>> = Vec::with_capacity(args.len());
        for a in args {
            let mut ar = a;
            while let Expr::Paren(inner) = ar {
                ar = inner;
            }
            let place = match ar {
                Expr::Unary {
                    op: ast::UnOp::Ref | ast::UnOp::RefMut,
                    expr,
                    ..
                } => Some((**expr).clone()),
                Expr::Path(n, _) => env.refs.get(n).cloned(),
                _ => None,
            };
            arg_places.push(place);
        }
        if arg_places.iter().all(|p| p.is_none())
            && !matches!(callee.as_ref(), Expr::Variant { .. })
            && !matches!(
                callee.as_ref(),
                Expr::GenericPath { rest, .. } if !rest.is_empty()
            )
        {
            return Ok(None);
        }
        // 解析被调 const fn：普通路径（已单态化的 const fn）或 turbofish（仅 const 泛型参数，
        // 不涉及类型参数实例化/布局替换；带类型参数的泛型 const fn 仍走既有路径）。
        let (fname, f, binds) = match callee.as_ref() {
            Expr::Path(name, _) => {
                let Some(f) = self.const_fns.get(name).copied() else {
                    return Ok(None);
                };
                (name.clone(), f, Vec::new())
            }
            Expr::GenericPath {
                name,
                type_args,
                rest,
                span: gspan,
                ..
            } if rest.is_empty() => {
                let Some(tpl) = self.generics.get(name).copied() else {
                    return Ok(None);
                };
                if !tpl.is_const || tpl.receiver.is_some() {
                    return Ok(None);
                }
                if tpl.type_params.iter().any(|p| !p.is_const) {
                    return Ok(None);
                }
                let binds = self.bind_const_fn_generic_args(
                    name,
                    tpl,
                    type_args,
                    bound,
                    depth.saturating_add(1),
                    *gspan,
                )?;
                (name.clone(), tpl, binds)
            }
            // 2027-01-02 GL-11a：关联函数 `P::new(x)`（无接收者的 const fn）。
            Expr::Variant { path, .. } if path.len() == 2 => {
                let Some(m) = self
                    .const_methods
                    .get(&(path[0].clone(), path[1].clone()))
                    .copied()
                else {
                    return Ok(None);
                };
                if m.receiver.is_some() {
                    return Ok(None);
                }
                (path[1].clone(), m, Vec::new())
            }
            // 2027-01-02 GL-11a：显式 turbofish 关联函数 `W::<usize>::new(x)`。
            Expr::GenericPath {
                name,
                type_args,
                rest,
                span: gspan,
                ..
            } if rest.len() == 1 => {
                let Some(m) = self
                    .const_methods
                    .get(&(name.clone(), rest[0].clone()))
                    .copied()
                else {
                    return Ok(None);
                };
                if m.receiver.is_some() {
                    return Ok(None);
                }
                // 含 const 形参的泛型 impl：把 `B::<4>::make` 的 const 实参绑定到 impl 形参名。
                let mut binds = Vec::new();
                if let Some(imp) = self
                    .const_method_impls
                    .get(&(name.clone(), rest[0].clone()))
                    .copied()
                {
                    for (i, p) in imp.type_params.iter().enumerate() {
                        if !p.is_const {
                            continue;
                        }
                        let Some(a) = type_args.get(i) else {
                            continue;
                        };
                        let v = match a {
                            ast::Type::Const(e) => {
                                self.eval_const_expr_hint(e, bound, depth.saturating_add(1), None)?
                            }
                            ast::Type::Named(n) => self.eval_const_expr_hint(
                                &Expr::Path(n.clone(), *gspan),
                                bound,
                                depth.saturating_add(1),
                                None,
                            )?,
                            _ => continue,
                        };
                        binds.push((p.name.clone(), v));
                    }
                }
                (rest[0].clone(), m, binds)
            }
            _ => return Ok(None),
        };
        if args.len() != f.params.len() {
            return Ok(None);
        }
        // 泛型 const 实参绑定并入 bound，供函数体求值与返回表达式使用。
        let mut local_bound = bound.clone();
        for (n, v) in &binds {
            local_bound.insert(n.clone(), *v);
        }
        let bound = &local_bound;
        let binds_map: HashMap<String, ConstArgValue> = binds.iter().cloned().collect();
        // 非引用实参先内联其中的 const 引用/方法调用，再按调用方当前值代入。
        let mut arg_values: Vec<Expr> = Vec::with_capacity(args.len());
        for a in args {
            let a2 = self.inline_ref_calls_in_expr(a, env, bound, depth, fuel)?;
            arg_values.push(subst_expr_map(&a2, &env.values));
        }
        let mut ref_indices: Vec<usize> = Vec::new();
        let mut ref_places: Vec<Expr> = Vec::new();
        let mut ref_init: Vec<Expr> = Vec::new();
        let mut ref_fresh: Vec<String> = Vec::new();
        for (i, place) in arg_places.iter().enumerate() {
            if let Some(place) = place {
                ref_indices.push(i);
                ref_places.push(place.clone());
                ref_init.push(self.agg_get_place(place, env, bound)?);
                let mut fresh = format!("__const_ref_arg_{depth}_{i}");
                while env.values.contains_key(&fresh) || env.refs.contains_key(&fresh) {
                    fresh.push('_');
                }
                ref_fresh.push(fresh);
            }
        }
        if *fuel == 0 {
            return Err(format!("const fn 引用实参调用预算耗尽：`{fname}`"));
        }
        *fuel -= 1;
        let call_span = *span;
        env.push_scope();
        for (i, fresh) in ref_fresh.iter().enumerate() {
            env.declare(fresh.clone(), ref_init[i].clone());
        }
        for (i, p) in f.params.iter().enumerate() {
            if let Some(idx) = ref_indices.iter().position(|&k| k == i) {
                let fresh = &ref_fresh[idx];
                // 参数值写成 `&fresh`/`&mut fresh`：`*p`/`p.f` 经代入解析到最新临时值。
                let op = match &p.ty {
                    ast::Type::Ref { mutable: false, .. } => ast::UnOp::Ref,
                    _ => ast::UnOp::RefMut,
                };
                let value = Expr::Unary {
                    op,
                    expr: Box::new(Expr::Path(fresh.clone(), call_span)),
                    span: call_span,
                };
                env.declare(p.name.clone(), value);
                env.declare_ref(p.name.clone(), Expr::Path(fresh.clone(), call_span));
            } else {
                env.declare(p.name.clone(), arg_values[i].clone());
            }
        }
        let flow = self.aggregate_block(&fname, &f.body, env, bound, depth, fuel);
        // 函数体结束后先取临时局部的最新值（返回值表达式在 Return 处已代入，不再含临时名）。
        let mut ref_updated: Vec<Expr> = Vec::with_capacity(ref_fresh.len());
        for fresh in &ref_fresh {
            ref_updated.push(
                env.values
                    .get(fresh)
                    .cloned()
                    .ok_or_else(|| format!("内部错误：常量引用临时局部 `{fresh}` 丢失"))?,
            );
        }
        env.pop_scope();
        let flow = flow?;
        for (place, new_expr) in ref_places.into_iter().zip(ref_updated.into_iter()) {
            self.agg_set_place(&place, new_expr, env, bound)?;
        }
        match flow {
            AggFlow::Normal => Ok(Some(Expr::Tuple {
                elems: Vec::new(),
                span: call_span,
            })),
            AggFlow::Value(v) => {
                // 2027-01-02 GL-11a：返回值里的聚合 match（枚举变体/载荷绑定）提前展开；
                // 泛型 const 形参（impl<const N> 关联函数的 N 等）代入返回值表达式。
                let v = self.subst_const_expr_pool(&v, &binds_map);
                let v = self.expand_const_aggregate_init(v, bound)?;
                Ok(Some(v))
            }
            AggFlow::Break | AggFlow::Continue => {
                Err("const fn 的 `break`/`continue` 只能出现在循环里".to_string())
            }
        }
    }

    /// 2027-01-02 GL-11a：const 方法接收者的类型名（从聚合求值表达式结构推断：结构体构造
    /// `P(..)`，剥括号/`&`/`&mut`/`*`；局部经当前环境值代入）。找不到返回 None。
    fn const_receiver_tyargs(&self, recv: &Expr, env: &AggEnv) -> Option<Vec<ast::Type>> {
        let mut r = recv;
        while let Expr::Paren(inner) = r {
            r = inner;
        }
        match r {
            Expr::Call { callee, .. } => {
                if let Expr::GenericPath { type_args, .. } = callee.as_ref() {
                    if !type_args.is_empty() {
                        return Some(type_args.clone());
                    }
                }
                None
            }
            Expr::Path(n, _) => {
                if let Some(t) = env.tyargs.get(n) {
                    return Some(t.clone());
                }
                if let Some(Expr::Path(m, _)) = env.refs.get(n) {
                    if let Some(t) = env.tyargs.get(m) {
                        return Some(t.clone());
                    }
                }
                None
            }
            Expr::Unary {
                op: ast::UnOp::Deref,
                expr,
                ..
            } => self.const_receiver_tyargs(expr, env),
            _ => None,
        }
    }

    fn const_receiver_type_name(&self, recv: &Expr, env: &AggEnv) -> Option<String> {
        let mut cur = subst_expr_map(recv, &env.values);
        for _ in 0..64 {
            match cur {
                Expr::Paren(inner) => cur = *inner,
                Expr::Unary {
                    op: ast::UnOp::Ref | ast::UnOp::RefMut | ast::UnOp::Deref,
                    expr,
                    ..
                } => cur = *expr,
                Expr::Call { callee, .. } => {
                    match callee.as_ref() {
                        Expr::Path(name, _) => {
                            if self.all_structs.contains_key(name) {
                                return Some(name.clone());
                            }
                            // const fn 返回结构体（`make(x).get()`/`let p = make(x); p.get()`）。
                            if let Some(f) = self.const_fns.get(name).copied() {
                                if let Some(rt) = &f.ret {
                                    let rn = match rt {
                                        ast::Type::Named(n) => Some(n.clone()),
                                        ast::Type::Generic { name: n, .. } => Some(n.clone()),
                                        _ => None,
                                    };
                                    if let Some(rn) = rn {
                                        if self.all_structs.contains_key(&rn) {
                                            return Some(rn);
                                        }
                                    }
                                }
                            }
                            // 2027-01-02 GL-11a：泛型枚举构造 `Opt::<usize>::Some(x)` → 类型 Opt。
                            if self.all_enums.contains_key(name) {
                                return Some(name.clone());
                            }
                        }
                        Expr::GenericPath { name, rest, .. } if rest.is_empty() => {
                            // 2027-01-02 GL-11a：泛型结构体构造 `W::<usize>(x)`——按结构体名推断。
                            if self.generic_structs.contains_key(name) {
                                return Some(name.clone());
                            }
                            if let Some(tpl) = self.generics.get(name).copied() {
                                if tpl.is_const && tpl.receiver.is_none() {
                                    if let Some(rt) = &tpl.ret {
                                        let rn = match rt {
                                            ast::Type::Named(n) => Some(n.clone()),
                                            ast::Type::Generic { name: n, .. } => Some(n.clone()),
                                            _ => None,
                                        };
                                        if let Some(rn) = rn {
                                            if self.all_structs.contains_key(&rn) {
                                                return Some(rn);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        // 2027-01-02 GL-11a：显式 turbofish 关联函数 `W::<usize>::new(x)` 返回结构体。
                        Expr::GenericPath { name, rest, .. } if rest.len() == 1 => {
                            if let Some(m) = self
                                .const_methods
                                .get(&(name.clone(), rest[0].clone()))
                                .copied()
                            {
                                if m.receiver.is_none() {
                                    let rn = match &m.ret {
                                        Some(ast::Type::Named(n)) => Some(n.clone()),
                                        Some(ast::Type::Generic { name: n, .. }) => Some(n.clone()),
                                        _ => None,
                                    };
                                    if let Some(rn) = rn {
                                        if self.all_structs.contains_key(&rn) {
                                            return Some(rn);
                                        }
                                    }
                                }
                            }
                        }
                        // 2027-01-02 GL-11a：关联函数构造 `P::new(x).get()`——仅当该 const
                        // 关联函数声明的返回类型就是 `P` 时按 `P` 推断接收者类型。
                        Expr::Variant { path, .. } if path.len() == 2 => {
                            if let Some(m) = self
                                .const_methods
                                .get(&(path[0].clone(), path[1].clone()))
                                .copied()
                            {
                                let ret_ok = match &m.ret {
                                    Some(ast::Type::Named(n)) => n == &path[0],
                                    Some(ast::Type::Generic { name, .. }) => name == &path[0],
                                    _ => false,
                                };
                                if ret_ok && self.all_structs.contains_key(&path[0]) {
                                    return Some(path[0].clone());
                                }
                            }
                            // 2027-01-02 GL-11a：枚举变体构造 `K::B(v)` → 接收者类型 `K`。
                            if self.all_enums.contains_key(&path[0]) {
                                return Some(path[0].clone());
                            }
                        }
                        _ => {}
                    }
                    return None;
                }
                // 2027-01-02 GL-11a：单元枚举变体 `K::A`（无括号构造）。
                Expr::Variant { path, .. } if !path.is_empty() => {
                    if self.all_enums.contains_key(&path[0]) {
                        return Some(path[0].clone());
                    }
                    return None;
                }
                _ => return None,
            }
        }
        None
    }

    /// 2027-01-02 GL-11a：把普通/const-泛型 const fn 调用求值为聚合表达式（结构体构造等），
    /// 供 const 方法接收者等需要值的位置使用。`Ok(None)` 表示不是可处理的 const fn 调用。
    fn eval_const_fn_to_aggregate_expr(
        &self,
        e: &Expr,
        env: &AggEnv,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<Option<Expr>, String> {
        let mut call = e;
        while let Expr::Paren(inner) = call {
            call = inner;
        }
        let Expr::Call { callee, args, .. } = call else {
            return Ok(None);
        };
        let (name, f, binds) = match callee.as_ref() {
            Expr::Path(name, _) => {
                let Some(f) = self.const_fns.get(name).copied() else {
                    return Ok(None);
                };
                (name.clone(), f, Vec::new())
            }
            Expr::GenericPath {
                name,
                type_args,
                rest,
                span: gspan,
                ..
            } if rest.is_empty() => {
                let Some(tpl) = self.generics.get(name).copied() else {
                    return Ok(None);
                };
                if !tpl.is_const
                    || tpl.receiver.is_some()
                    || tpl.type_params.iter().any(|p| !p.is_const)
                {
                    return Ok(None);
                }
                let binds = self.bind_const_fn_generic_args(
                    name,
                    tpl,
                    type_args,
                    bound,
                    depth.saturating_add(1),
                    *gspan,
                )?;
                (name.clone(), tpl, binds)
            }
            _ => return Ok(None),
        };
        if args.len() != f.params.len() {
            return Ok(None);
        }
        if *fuel == 0 {
            return Err(format!("const fn 聚合求值预算耗尽：`{name}`"));
        }
        *fuel -= 1;
        let mut args2: Vec<Expr> = Vec::with_capacity(args.len());
        for a in args {
            args2.push(subst_expr_map(a, &env.values));
        }
        let expr = self.const_fn_aggregate_return_with_binds(&name, f, &args2, bound, &binds)?;
        let expr = self.expand_const_aggregate_init(expr, bound)?;
        Ok(Some(expr))
    }

    /// 2027-01-02 GL-11a：const 方法调用内联（`impl P { const fn get(&self) ... }`/`set(&mut self)`）。
    /// 接收者与引用实参经临时局部+别名在调用方聚合环境中执行方法体并回写；
    /// 仅非泛型 inherent impl 的 const 方法（按接收者构造名 `(类型, 方法名)` 查表）。
    fn inline_const_method_call(
        &self,
        e: &Expr,
        env: &mut AggEnv,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<Option<Expr>, String> {
        let mut call = e;
        while let Expr::Paren(inner) = call {
            call = inner;
        }
        let Expr::MethodCall {
            recv,
            method,
            args,
            span,
            ..
        } = call
        else {
            return Ok(None);
        };
        let Some(struct_name) = self.const_receiver_type_name(recv, env) else {
            return Ok(None);
        };
        let Some(f) = self
            .const_methods
            .get(&(struct_name.clone(), method.clone()))
            .copied()
        else {
            return Ok(None);
        };
        let Some(receiver) = f.receiver else {
            return Ok(None);
        };
        if args.len() != f.params.len() {
            return Ok(None);
        }
        // 2027-01-02 GL-11a：含 const 形参 impl 的方法——从接收者类型实参绑定 impl 的 const 形参。
        let mut local_bound = bound.clone();
        let mut binds_map: HashMap<String, ConstArgValue> = HashMap::new();
        if let Some(imp) = self
            .const_method_impls
            .get(&(struct_name.clone(), method.clone()))
            .copied()
        {
            if let Some(tys) = self.const_receiver_tyargs(recv, env) {
                for (i, p) in imp.type_params.iter().enumerate() {
                    if !p.is_const {
                        continue;
                    }
                    let Some(a) = tys.get(i) else {
                        continue;
                    };
                    let v = match a {
                        ast::Type::Const(e) => {
                            self.eval_const_expr_hint(e, bound, depth.saturating_add(1), None)?
                        }
                        ast::Type::Named(n) => self.eval_const_expr_hint(
                            &Expr::Path(n.clone(), *span),
                            bound,
                            depth.saturating_add(1),
                            None,
                        )?,
                        _ => continue,
                    };
                    local_bound.insert(p.name.clone(), v);
                    binds_map.insert(p.name.clone(), v);
                }
            }
        }
        let bound = &local_bound;
        // 引用实参（`&mut place`/`&place` 或引用局部）→ 调用方地方。
        let mut arg_places: Vec<Option<Expr>> = Vec::with_capacity(args.len());
        for a in args {
            let mut ar = a;
            while let Expr::Paren(inner) = ar {
                ar = inner;
            }
            let place = match ar {
                Expr::Unary {
                    op: ast::UnOp::Ref | ast::UnOp::RefMut,
                    expr,
                    ..
                } => Some((**expr).clone()),
                Expr::Path(n, _) => env.refs.get(n).cloned(),
                _ => None,
            };
            arg_places.push(place);
        }
        let mut arg_values: Vec<Expr> = Vec::with_capacity(args.len());
        for a in args {
            let a2 = self.inline_ref_calls_in_expr(a, env, bound, depth, fuel)?;
            arg_values.push(subst_expr_map(&a2, &env.values));
        }
        let call_span = *span;
        // 接收者绑定（Value：值拷贝；Ref/RefMut：地方→临时局部别名）。
        let mut fresh_places: Vec<(String, Expr, Expr, bool)> = Vec::new();
        let self_binding: Expr;
        let mut self_ref: Option<String> = None;
        match receiver {
            ast::Receiver::Value => {
                self_binding = subst_expr_map(recv, &env.values);
            }
            ast::Receiver::Ref | ast::Receiver::RefMut => {
                let mut r = recv.as_ref();
                while let Expr::Paren(inner) = r {
                    r = inner;
                }
                // 临时值接收者（如 `P::new(x).get()`）：先内联求值为聚合构造表达式，按值绑定 self。
                let is_place = matches!(
                    r,
                    Expr::Path(..)
                        | Expr::Field { .. }
                        | Expr::Index { .. }
                        | Expr::Unary {
                            op: ast::UnOp::Deref,
                            ..
                        }
                );
                if !is_place {
                    let v = self.inline_ref_calls_in_expr(recv, env, bound, depth, fuel)?;
                    let ev = self.eval_const_fn_to_aggregate_expr(&v, env, bound, depth, fuel)?;
                    self_binding = ev.unwrap_or(v);
                } else {
                    let place = match r {
                        Expr::Path(n, _) => env.refs.get(n).cloned().unwrap_or_else(|| r.clone()),
                        _ => r.clone(),
                    };
                    let init = self.agg_get_place(&place, env, bound)?;
                    let init_ev =
                        self.eval_const_fn_to_aggregate_expr(&init, env, bound, depth, fuel)?;
                    let init = init_ev.unwrap_or(init);
                    let mut fresh = format!("__const_self_{depth}");
                    while env.values.contains_key(&fresh) || env.refs.contains_key(&fresh) {
                        fresh.push('_');
                    }
                    let (op, wb) = if matches!(receiver, ast::Receiver::RefMut) {
                        (ast::UnOp::RefMut, true)
                    } else {
                        (ast::UnOp::Ref, false)
                    };
                    self_binding = Expr::Unary {
                        op,
                        expr: Box::new(Expr::Path(fresh.clone(), call_span)),
                        span: call_span,
                    };
                    fresh_places.push((fresh.clone(), place, init, wb));
                    self_ref = Some(fresh);
                }
            }
        }
        // 方法参数绑定：引用参数用临时局部别名，非引用按当前值代入。
        let mut param_bindings: Vec<(String, Expr, Option<String>)> = Vec::new();
        for (i, p) in f.params.iter().enumerate() {
            if let Some(place) = arg_places[i].clone() {
                let init = self.agg_get_place(&place, env, bound)?;
                let mut fresh = format!("__const_marg_{depth}_{i}");
                while env.values.contains_key(&fresh) || env.refs.contains_key(&fresh) {
                    fresh.push('_');
                }
                let op = match &p.ty {
                    ast::Type::Ref { mutable: false, .. } => ast::UnOp::Ref,
                    _ => ast::UnOp::RefMut,
                };
                let value = Expr::Unary {
                    op,
                    expr: Box::new(Expr::Path(fresh.clone(), call_span)),
                    span: call_span,
                };
                fresh_places.push((fresh.clone(), place, init, true));
                param_bindings.push((p.name.clone(), value, Some(fresh)));
            } else {
                param_bindings.push((p.name.clone(), arg_values[i].clone(), None));
            }
        }
        if *fuel == 0 {
            return Err(format!(
                "const fn 方法引用调用预算耗尽：`{struct_name}::{method}`"
            ));
        }
        *fuel -= 1;
        env.push_scope();
        for (fresh, _, init, _) in &fresh_places {
            env.declare(fresh.clone(), init.clone());
        }
        env.declare("self".to_string(), self_binding);
        if let Some(fresh) = &self_ref {
            env.declare_ref("self".to_string(), Expr::Path(fresh.clone(), call_span));
        }
        for (name, value, rfresh) in param_bindings {
            env.declare(name.clone(), value);
            if let Some(fresh) = rfresh {
                env.declare_ref(name, Expr::Path(fresh, call_span));
            }
        }
        let flow = self.aggregate_block(method, &f.body, env, bound, depth, fuel);
        let mut updates: Vec<(Expr, Expr, bool)> = Vec::with_capacity(fresh_places.len());
        for (fresh, place, _, wb) in &fresh_places {
            let v = env
                .values
                .get(fresh)
                .cloned()
                .ok_or_else(|| format!("内部错误：常量方法临时局部 `{fresh}` 丢失"))?;
            updates.push((place.clone(), v, *wb));
        }
        env.pop_scope();
        let flow = flow?;
        for (place, v, wb) in updates {
            if wb {
                self.agg_set_place(&place, v, env, bound)?;
            }
        }
        match flow {
            AggFlow::Normal => Ok(Some(Expr::Tuple {
                elems: Vec::new(),
                span: call_span,
            })),
            AggFlow::Value(v) => {
                // 2027-01-02 GL-11a：返回值里的聚合 match（枚举变体/载荷绑定）提前展开，
                // 使方法/函数结果可参与外层二元/条件等表达式。
                let v = self.subst_const_expr_pool(&v, &binds_map);
                let v = self.expand_const_aggregate_init(v, bound)?;
                Ok(Some(v))
            }
            AggFlow::Break | AggFlow::Continue => {
                Err("const fn 的 `break`/`continue` 只能出现在循环里".to_string())
            }
        }
    }

    /// 2027-01-02 GL-11a：递归重写表达式中的 const fn 引用实参调用（`inc(&mut a, 2) + a`、
    /// `assert_eq(inc(&mut a, 2), 3)` 等），按左到右顺序内联执行并写回，返回替换后的表达式。
    fn inline_ref_calls_in_expr(
        &self,
        e: &Expr,
        env: &mut AggEnv,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<Expr, String> {
        if let Some(v) = self.inline_const_fn_ref_call(e, env, bound, depth, fuel)? {
            return Ok(v);
        }
        if let Some(v) = self.inline_const_method_call(e, env, bound, depth, fuel)? {
            return Ok(v);
        }
        match e {
            Expr::Paren(inner) => Ok(Expr::Paren(Box::new(
                self.inline_ref_calls_in_expr(inner, env, bound, depth, fuel)?,
            ))),
            Expr::Unary { op, expr, span } => Ok(Expr::Unary {
                op: *op,
                expr: Box::new(self.inline_ref_calls_in_expr(expr, env, bound, depth, fuel)?),
                span: *span,
            }),
            Expr::Binary { op, lhs, rhs, span } => {
                let l = self.inline_ref_calls_in_expr(lhs, env, bound, depth, fuel)?;
                let r = self.inline_ref_calls_in_expr(rhs, env, bound, depth, fuel)?;
                Ok(Expr::Binary {
                    op: *op,
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                    span: *span,
                })
            }
            Expr::Cast { expr, ty, span } => Ok(Expr::Cast {
                expr: Box::new(self.inline_ref_calls_in_expr(expr, env, bound, depth, fuel)?),
                ty: ty.clone(),
                span: *span,
            }),
            Expr::Call { callee, args, span } => {
                let mut new_args = Vec::with_capacity(args.len());
                for a in args {
                    new_args.push(self.inline_ref_calls_in_expr(a, env, bound, depth, fuel)?);
                }
                // 2027-01-02 GL-11a：泛型结构体构造 `W::<usize>(x)` → `W(x)`（const 求值只需
                // 结构体名与字段实参；类型实参在单态化/检查阶段处理）。
                let new_callee = match callee.as_ref() {
                    Expr::GenericPath {
                        name, rest, span, ..
                    } if rest.is_empty() && self.generic_structs.contains_key(name) => {
                        Expr::Path(name.clone(), *span)
                    }
                    // 2027-01-02 GL-11a：泛型枚举构造 `Opt::<usize>::Some(x)` → 变体构造。
                    Expr::GenericPath {
                        name, rest, span, ..
                    } if rest.len() == 1 && self.all_enums.contains_key(name) => Expr::Variant {
                        path: vec![name.clone(), rest[0].clone()],
                        span: *span,
                    },
                    other => other.clone(),
                };
                Ok(Expr::Call {
                    callee: Box::new(new_callee),
                    args: new_args,
                    span: *span,
                })
            }
            Expr::Field { base, name, span } => Ok(Expr::Field {
                base: Box::new(self.inline_ref_calls_in_expr(base, env, bound, depth, fuel)?),
                name: name.clone(),
                span: *span,
            }),
            Expr::MethodCall {
                recv,
                method,
                type_args,
                args,
                span,
            } => {
                let r = self.inline_ref_calls_in_expr(recv, env, bound, depth, fuel)?;
                let mut new_args = Vec::with_capacity(args.len());
                for a in args {
                    new_args.push(self.inline_ref_calls_in_expr(a, env, bound, depth, fuel)?);
                }
                Ok(Expr::MethodCall {
                    recv: Box::new(r),
                    method: method.clone(),
                    type_args: type_args.clone(),
                    args: new_args,
                    span: *span,
                })
            }
            Expr::Index { base, index, span } => {
                let b = self.inline_ref_calls_in_expr(base, env, bound, depth, fuel)?;
                let i = self.inline_ref_calls_in_expr(index, env, bound, depth, fuel)?;
                Ok(Expr::Index {
                    base: Box::new(b),
                    index: Box::new(i),
                    span: *span,
                })
            }
            Expr::Slice {
                base,
                start,
                end,
                span,
            } => {
                let b = self.inline_ref_calls_in_expr(base, env, bound, depth, fuel)?;
                let s = match start {
                    Some(x) => Some(Box::new(
                        self.inline_ref_calls_in_expr(x, env, bound, depth, fuel)?,
                    )),
                    None => None,
                };
                let en = match end {
                    Some(x) => Some(Box::new(
                        self.inline_ref_calls_in_expr(x, env, bound, depth, fuel)?,
                    )),
                    None => None,
                };
                Ok(Expr::Slice {
                    base: Box::new(b),
                    start: s,
                    end: en,
                    span: *span,
                })
            }
            Expr::Repeat { value, count, span } => {
                let v = self.inline_ref_calls_in_expr(value, env, bound, depth, fuel)?;
                let c = self.inline_ref_calls_in_expr(count, env, bound, depth, fuel)?;
                Ok(Expr::Repeat {
                    value: Box::new(v),
                    count: Box::new(c),
                    span: *span,
                })
            }
            Expr::ArrayLit { elems, span } | Expr::Tuple { elems, span } => {
                let mut new_elems = Vec::with_capacity(elems.len());
                for x in elems {
                    new_elems.push(self.inline_ref_calls_in_expr(x, env, bound, depth, fuel)?);
                }
                if matches!(e, Expr::ArrayLit { .. }) {
                    Ok(Expr::ArrayLit {
                        elems: new_elems,
                        span: *span,
                    })
                } else {
                    Ok(Expr::Tuple {
                        elems: new_elems,
                        span: *span,
                    })
                }
            }
            Expr::Try { expr, span } => Ok(Expr::Try {
                expr: Box::new(self.inline_ref_calls_in_expr(expr, env, bound, depth, fuel)?),
                span: *span,
            }),
            // 2027-01-02 GL-11a：泛型枚举单元变体 `Opt::<usize>::None` → 变体值。
            Expr::GenericPath {
                name, rest, span, ..
            } if rest.len() == 1 && self.all_enums.contains_key(name) => Ok(Expr::Variant {
                path: vec![name.clone(), rest[0].clone()],
                span: *span,
            }),
            // 2027-01-02 GL-11a：`match` scrutinee 先内联引用实参调用（scrutinee 总会求值；
            // 分支体保持不提前求值，避免未选中分支的副作用被提前执行）。
            Expr::Match {
                scrutinee,
                arms,
                span,
            } => {
                let sc = self.inline_ref_calls_in_expr(scrutinee, env, bound, depth, fuel)?;
                // 2027-01-02 GL-11a：模式含枚举变体且 scrutinee 求值为枚举构造时，按构造成熟
                // 折叠仅选中分支（未选中分支不执行）；使枚举 match 可嵌套在算术/调用表达式里。
                let has_variant_pat = arms.iter().any(|a| {
                    matches!(
                        a.pat,
                        MatchPat::Variant { .. } | MatchPat::GenericVariant { .. }
                    )
                });
                if has_variant_pat {
                    let scrut_val = subst_expr_map(&sc, &env.values);
                    if let Ok(init) = self.const_aggregate_init(&scrut_val, bound, 0) {
                        if let Ok(expanded) = self.expand_const_aggregate_init(init, bound) {
                            if let Some((vpath, vargs)) = agg_enum_ctor(&expanded) {
                                for arm in arms {
                                    let (matched, bindings): (bool, HashMap<String, Expr>) =
                                        match &arm.pat {
                                            MatchPat::Wild => (true, HashMap::new()),
                                            MatchPat::Variant { path, bindings, .. } => {
                                                if *path != vpath {
                                                    (false, HashMap::new())
                                                } else {
                                                    (true, agg_enum_bindings(bindings, &vargs)?)
                                                }
                                            }
                                            MatchPat::GenericVariant {
                                                name,
                                                variant,
                                                bindings,
                                                ..
                                            } => {
                                                if vpath.len() != 2
                                                    || vpath[0] != *name
                                                    || vpath[1] != *variant
                                                {
                                                    (false, HashMap::new())
                                                } else {
                                                    (true, agg_enum_bindings(bindings, &vargs)?)
                                                }
                                            }
                                            MatchPat::Int { .. }
                                            | MatchPat::Bool { .. }
                                            | MatchPat::Char { .. } => (false, HashMap::new()),
                                            MatchPat::Destructure { .. } => {
                                                return Err(
                                                    "const 聚合的 match 暂不支持元组/结构体/Box 解构模式"
                                                        .to_string(),
                                                )
                                            }
                                            MatchPat::Error => {
                                                return Err(
                                                    "match 模式有语法错误，无法求值".to_string()
                                                )
                                            }
                                        };
                                    if !matched {
                                        continue;
                                    }
                                    if let Some(g) = &arm.guard {
                                        let g = subst_expr_map(g, &bindings);
                                        let g = subst_expr_map(&g, &env.values);
                                        let gv = self.eval_const_expr_hint(&g, bound, 0, None)?;
                                        match gv {
                                            ConstArgValue::Bool(true) => {}
                                            ConstArgValue::Bool(false) => continue,
                                            _ => {
                                                return Err(
                                                    "const fn 的 match 守卫条件必须是 bool 常量"
                                                        .to_string(),
                                                )
                                            }
                                        }
                                    }
                                    let chosen = subst_expr_map(&arm.body, &bindings);
                                    return self.inline_ref_calls_in_expr(
                                        &chosen,
                                        env,
                                        bound,
                                        depth.saturating_add(1),
                                        fuel,
                                    );
                                }
                                return Err("const fn 的 match 没有匹配的分支".to_string());
                            }
                        }
                    }
                }
                Ok(Expr::Match {
                    scrutinee: Box::new(sc),
                    arms: arms.clone(),
                    span: *span,
                })
            }
            other => Ok(other.clone()),
        }
    }

    fn aggregate_block(
        &self,
        name: &str,
        block: &Block,
        env: &mut AggEnv,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<AggFlow, String> {
        if depth > 16 {
            return Err(format!("const fn `{name}` 返回聚合的分支嵌套过深"));
        }
        env.push_scope();
        let mut flow = AggFlow::Normal;
        for stmt in &block.stmts {
            match self.aggregate_stmt(name, stmt, env, bound, depth, fuel) {
                Ok(f) => {
                    if !matches!(f, AggFlow::Normal) {
                        flow = f;
                        break;
                    }
                }
                Err(e) => {
                    env.pop_scope();
                    return Err(e);
                }
            }
        }
        if matches!(flow, AggFlow::Normal) {
            if let Some(tail) = &block.tail {
                // 2027-01-02 GL-11a：块尾的引用实参 const fn 调用（`{ setu(&mut a) }`/
                // 无返回类型函数尾 `{ inner(p) }`/`{ inc(&mut a, 2) + a }`）同样内联执行并写回。
                match self.inline_ref_calls_in_expr(tail, env, bound, depth + 1, fuel) {
                    Ok(v) => flow = AggFlow::Value(subst_expr_map(&v, &env.values)),
                    Err(e) => {
                        env.pop_scope();
                        return Err(e);
                    }
                }
            }
        }
        env.pop_scope();
        Ok(flow)
    }

    fn aggregate_stmt(
        &self,
        name: &str,
        stmt: &Stmt,
        env: &mut AggEnv,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<AggFlow, String> {
        match stmt {
            Stmt::Let {
                pat,
                init: Some(init),
                ..
            } => {
                match pat {
                    Pat::Ident { name: local, .. } => {
                        // 2027-01-02 GL-11a：记录引用局部的地方别名（`let p = &mut a`/`let q = p`），
                        // 供解引用赋值回写根地方。
                        let mut alias: Option<Expr> = None;
                        let mut init_ref = init;
                        while let Expr::Paren(inner) = init_ref {
                            init_ref = inner;
                        }
                        match init_ref {
                            Expr::Unary {
                                op: ast::UnOp::Ref | ast::UnOp::RefMut,
                                expr,
                                ..
                            } => alias = Some((**expr).clone()),
                            Expr::Path(n, _) => {
                                if let Some(p) = env.refs.get(n) {
                                    alias = Some(p.clone());
                                }
                            }
                            _ => {}
                        }
                        // 2027-01-02 GL-11a：`let r = inc(&mut a)`/`let r = inc(&mut a, 2) + a`
                        // 引用实参调用内联（表达式级；写回后取返回值）。
                        let inlined = if alias.is_none() && !matches!(init_ref, Expr::Path(..)) {
                            Some(self.inline_ref_calls_in_expr(
                                init_ref,
                                env,
                                bound,
                                depth + 1,
                                fuel,
                            )?)
                        } else {
                            None
                        };
                        let e = if let Some(v) = inlined {
                            subst_expr_map(&v, &env.values)
                        } else {
                            match init_ref {
                                Expr::Unary {
                                    op: ast::UnOp::Ref | ast::UnOp::RefMut,
                                    ..
                                } if alias.is_some() => init_ref.clone(),
                                Expr::Path(n, _) if alias.is_some() => env
                                    .values
                                    .get(n)
                                    .cloned()
                                    .unwrap_or_else(|| subst_expr_map(init, &env.values)),
                                _ => subst_expr_map(init, &env.values),
                            }
                        };
                        let mut ty_args: Option<Vec<ast::Type>> = None;
                        match init_ref {
                            Expr::Call { callee, .. } => {
                                if let Expr::GenericPath { type_args, .. } = callee.as_ref() {
                                    if !type_args.is_empty() {
                                        ty_args = Some(type_args.clone());
                                    }
                                }
                            }
                            // 2027-01-02 GL-11a：单元变体 `E::<4>::A`（GenericPath 值）记录类型实参。
                            Expr::GenericPath { type_args, .. } => {
                                if !type_args.is_empty() {
                                    ty_args = Some(type_args.clone());
                                }
                            }
                            Expr::Path(n, _) => {
                                if let Some(t) = env.tyargs.get(n) {
                                    ty_args = Some(t.clone());
                                }
                            }
                            _ => {}
                        }
                        env.declare(local.clone(), e);
                        if let Some(place) = alias {
                            env.declare_ref(local.clone(), place);
                        }
                        if let Some(t) = ty_args {
                            env.declare_tyargs(local.clone(), t);
                        }
                    }
                    _ => {
                        let v = self.agg_value_expr(init, env, bound)?;
                        self.agg_bind_pat(pat, v, env, bound)?;
                    }
                }
                Ok(AggFlow::Normal)
            }
            Stmt::Return { value: Some(e), .. } => {
                // 2027-01-02 GL-11a：`return inc(&mut a)`/`return inc(&mut a,2) + a`
                // 引用实参调用内联（表达式级；写回后取返回值）。
                let e = self.inline_ref_calls_in_expr(e, env, bound, depth + 1, fuel)?;
                Ok(AggFlow::Value(subst_expr_map(&e, &env.values)))
            }
            Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                let ce = self.inline_ref_calls_in_expr(cond, env, bound, depth + 1, fuel)?;
                let ce = subst_expr_map(&ce, &env.values);
                let cv = self.eval_const_expr_hint(&ce, bound, depth.saturating_add(1), None)?;
                let ConstArgValue::Bool(b) = cv else {
                    return Err(format!("const fn `{name}` 的 `if` 条件必须是 bool 常量"));
                };
                if b {
                    self.aggregate_block(name, then, env, bound, depth + 1, fuel)
                } else if let Some(other) = otherwise {
                    self.aggregate_stmt(name, other, env, bound, depth + 1, fuel)
                } else {
                    Ok(AggFlow::Normal)
                }
            }
            Stmt::While { cond, body, .. } => {
                loop {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    let ce = self.inline_ref_calls_in_expr(cond, env, bound, depth + 1, fuel)?;
                    let ce = subst_expr_map(&ce, &env.values);
                    let cv = self.eval_const_expr_hint(
                        &ce,
                        bound,
                        depth.saturating_add(1),
                        None,
                    )?;
                    let ConstArgValue::Bool(b) = cv else {
                        return Err("const fn 的 `while` 条件必须是 bool 常量".to_string());
                    };
                    if !b {
                        break;
                    }
                    match self.aggregate_block(name, body, env, bound, depth + 1, fuel)? {
                        AggFlow::Normal => {}
                        AggFlow::Continue => continue,
                        AggFlow::Break => break,
                        AggFlow::Value(v) => return Ok(AggFlow::Value(v)),
                    }
                }
                Ok(AggFlow::Normal)
            }
            Stmt::Loop { body, .. } => {
                loop {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    match self.aggregate_block(name, body, env, bound, depth + 1, fuel)? {
                        AggFlow::Normal => {}
                        AggFlow::Continue => continue,
                        AggFlow::Break => break,
                        AggFlow::Value(v) => return Ok(AggFlow::Value(v)),
                    }
                }
                Ok(AggFlow::Normal)
            }
            Stmt::For {
                var, start, end, body, ..
            } => {
                let se = subst_expr_map(start, &env.values);
                let ee = subst_expr_map(end, &env.values);
                let s = self.eval_const_expr_hint(&se, bound, 0, None)?;
                let e = self.eval_const_expr_hint(&ee, bound, 0, None)?;
                let (ConstArgValue::Int(s), ConstArgValue::Int(e)) = (s, e) else {
                    return Err("const fn 的 `for` 范围两端必须是整数常量".to_string());
                };
                let span = start.span();
                let mut i = s;
                while i < e {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    env.push_scope();
                    env.declare(
                        var.clone(),
                        Expr::Int {
                            value: i,
                            suffix: None,
                            span,
                        },
                    );
                    let flow = self.aggregate_block(name, body, env, bound, depth + 1, fuel);
                    env.pop_scope();
                    match flow? {
                        AggFlow::Normal | AggFlow::Continue => {}
                        AggFlow::Break => break,
                        AggFlow::Value(v) => return Ok(AggFlow::Value(v)),
                    }
                    i = match i.checked_add(1) {
                        Some(n) => n,
                        None => break,
                    };
                }
                Ok(AggFlow::Normal)
            }
            Stmt::ForEach {
                var, iter, body, ..
            } => {
                let e = self.inline_ref_calls_in_expr(iter, env, bound, depth + 1, fuel)?;
                let e = subst_expr_map(&e, &env.values);
                let elems = self.agg_array_elems(&e, bound)?;
                for elem in elems {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    env.push_scope();
                    env.declare(var.clone(), elem);
                    let flow = self.aggregate_block(name, body, env, bound, depth + 1, fuel);
                    env.pop_scope();
                    match flow? {
                        AggFlow::Normal | AggFlow::Continue => {}
                        AggFlow::Break => break,
                        AggFlow::Value(v) => return Ok(AggFlow::Value(v)),
                    }
                }
                Ok(AggFlow::Normal)
            }
            Stmt::Break(_) => Ok(AggFlow::Break),
            Stmt::Continue(_) => Ok(AggFlow::Continue),
            Stmt::Assign { place, value, .. } => {
                let e = self.inline_ref_calls_in_expr(value, env, bound, depth + 1, fuel)?;
                let e = subst_expr_map(&e, &env.values);
                if let Expr::Path(local, _) = place {
                    if !env.assign(local, e) {
                        return Err(format!(
                            "const fn 聚合返回时不能给 `{local}` 赋值（只支持局部变量/参数）"
                        ));
                    }
                } else {
                    let span = value.span();
                    let v = self.agg_normalize(&e, bound, span);
                    self.agg_set_place(place, v, env, bound)?;
                }
                Ok(AggFlow::Normal)
            }
            Stmt::AssignOp {
                place,
                op,
                value,
                span,
            } => {
                let rv = self.inline_ref_calls_in_expr(value, env, bound, depth + 1, fuel)?;
                if let Expr::Path(local, _) = place {
                    if !env.values.contains_key(local) {
                        return Err(format!(
                            "const fn 聚合返回时不能给 `{local}` 赋值（只支持局部变量/参数）"
                        ));
                    }
                    let bin = Expr::Binary {
                        op: *op,
                        lhs: Box::new(Expr::Path(local.clone(), *span)),
                        rhs: Box::new(rv),
                        span: *span,
                    };
                    let e = subst_expr_map(&bin, &env.values);
                    env.assign(local, e);
                } else {
                    let old = self.agg_get_place(place, env, bound)?;
                    let val = subst_expr_map(&rv, &env.values);
                    let bin = Expr::Binary {
                        op: *op,
                        lhs: Box::new(old),
                        rhs: Box::new(val),
                        span: *span,
                    };
                    let v = self.eval_const_expr_hint(&bin, bound, 0, None)?;
                    let lit = const_value_to_expr(v, *span);
                    self.agg_set_place(place, lit, env, bound)?;
                }
                Ok(AggFlow::Normal)
            }
            Stmt::Unsafe { body, .. } | Stmt::Unchecked { body, .. } => {
                self.aggregate_block(name, body, env, bound, depth + 1, fuel)
            }
            Stmt::Expr(e) | Stmt::Semi(e) => {
                // 2027-01-02 GL-11a：const fn 引用参数语句调用（`setref(&mut a)`/`inc(&mut s.f)`）
                // 内联执行并写回调用方地方；普通表达式语句仍走 assert 检查。
                if self
                    .inline_const_fn_ref_call(e, env, bound, depth + 1, fuel)?
                    .is_some()
                {
                    return Ok(AggFlow::Normal);
                }
                // 2027-01-02 GL-11a：const 方法调用语句（`s.set(3)`）内联执行并写回。
                if self
                    .inline_const_method_call(e, env, bound, depth + 1, fuel)?
                    .is_some()
                {
                    return Ok(AggFlow::Normal);
                }
                let e = self.inline_ref_calls_in_expr(e, env, bound, depth + 1, fuel)?;
                let e = subst_expr_map(&e, &env.values);
                // 2027-01-02 GL-11a：match 语句折叠/内联后得到 unit（`()`）表达式语句，直接完成。
                if let Expr::Tuple { elems, .. } = &e {
                    if elems.is_empty() {
                        return Ok(AggFlow::Normal);
                    }
                }
                self.eval_const_fn_assert(&e, bound, depth)?;
                Ok(AggFlow::Normal)
            }
            Stmt::IfLet {
                pat,
                scrutinee,
                guard,
                then,
                otherwise,
                ..
            } => {
                let e = self.inline_ref_calls_in_expr(scrutinee, env, bound, depth + 1, fuel)?;
                let mut e = subst_expr_map(&e, &env.values);
                if let Expr::Path(n, _) = &e {
                    if !bound.contains_key(n) && !self.cur_consts.contains_key(n) {
                        e = self.const_aggregate_init(&e, bound, 0)?;
                    }
                } else {
                    e = self.const_aggregate_init(&e, bound, 0)?;
                }
                let e = self.expand_const_aggregate_init(e, bound)?;
                let matched = self.agg_match_pattern(pat, &e, bound)?;
                if let Some(bindings) = matched {
                    let guard_ok = match guard {
                        Some(g) => {
                            let g = self.inline_ref_calls_in_expr(g, env, bound, depth + 1, fuel)?;
                            let g = subst_expr_map(&g, &env.values);
                            let g = subst_expr_map(&g, &bindings);
                            let gv = self.eval_const_expr_hint(&g, bound, 0, None)?;
                            match gv {
                                ConstArgValue::Bool(b) => b,
                                _ => {
                                    return Err(
                                        "const fn 的 if let 守卫条件必须是 bool 常量".to_string(),
                                    )
                                }
                            }
                        }
                        None => true,
                    };
                    if guard_ok {
                        env.push_scope();
                        for (bind_name, v) in bindings {
                            env.declare(bind_name, v);
                        }
                        let flow = self.aggregate_block(name, then, env, bound, depth + 1, fuel);
                        env.pop_scope();
                        return flow;
                    }
                }
                if let Some(other) = otherwise {
                    self.aggregate_stmt(name, other, env, bound, depth + 1, fuel)
                } else {
                    Ok(AggFlow::Normal)
                }
            }
            Stmt::LetElse {
                pat,
                init,
                guard,
                else_block,
                ..
            } => {
                let e = self.inline_ref_calls_in_expr(init, env, bound, depth + 1, fuel)?;
                let mut e = subst_expr_map(&e, &env.values);
                if let Expr::Path(n, _) = &e {
                    if !bound.contains_key(n) && !self.cur_consts.contains_key(n) {
                        e = self.const_aggregate_init(&e, bound, 0)?;
                    }
                } else {
                    e = self.const_aggregate_init(&e, bound, 0)?;
                }
                let e = self.expand_const_aggregate_init(e, bound)?;
                let mut matched = self.agg_match_pattern(pat, &e, bound)?;
                if let (Some(bindings), Some(g)) = (&matched, guard) {
                    let g = self.inline_ref_calls_in_expr(g, env, bound, depth + 1, fuel)?;
                    let g = subst_expr_map(&g, &env.values);
                    let g = subst_expr_map(&g, bindings);
                    let gv = self.eval_const_expr_hint(&g, bound, 0, None)?;
                    match gv {
                        ConstArgValue::Bool(true) => {}
                        ConstArgValue::Bool(false) => matched = None,
                        _ => {
                            return Err(
                                "const fn 的 let ... else 守卫条件必须是 bool 常量".to_string(),
                            )
                        }
                    }
                }
                if let Some(bindings) = matched {
                    for (bind_name, v) in bindings {
                        env.declare(bind_name, v);
                    }
                    Ok(AggFlow::Normal)
                } else {
                    let flow =
                        self.aggregate_block(name, else_block, env, bound, depth + 1, fuel)?;
                    match flow {
                        AggFlow::Normal => Err(
                            "const fn 的 `let ... else` 的 else 块没有发散（需要 return/break/continue）"
                                .to_string(),
                        ),
                        other => Ok(other),
                    }
                }
            }
            _ => Err(format!(
                "const fn `{name}` 返回聚合时暂只支持 `let`、局部变量/字段/常量下标赋值、`if`/`else`、`if let`/`while let`/`let ... else`、`while`/`loop`/`for`、`break`/`continue`、`return`/尾表达式；其它语句暂不支持"
            )),
        }
    }

    /// 若聚合初值是返回聚合的 const fn 调用，展开为返回表达式（最多 16 层；直接结构体构造保持）。
    fn expand_const_aggregate_init(
        &self,
        init: Expr,
        bound: &HashMap<String, ConstArgValue>,
    ) -> Result<Expr, String> {
        let mut init = init;
        for _ in 0..16 {
            if let Expr::Call { callee, args, .. } = &init {
                match callee.as_ref() {
                    Expr::Path(fname, _) => {
                        if self.all_structs.contains_key(fname)
                            || !self.const_fns.contains_key(fname)
                        {
                            break;
                        }
                        init = self.const_fn_aggregate_return(fname, args, bound)?;
                        continue;
                    }
                    Expr::GenericPath {
                        name,
                        type_args,
                        rest,
                        span,
                        ..
                    } => {
                        if !rest.is_empty() {
                            break;
                        }
                        let Some(tpl) = self.generics.get(name).copied() else {
                            break;
                        };
                        if self.all_structs.contains_key(name)
                            || !tpl.is_const
                            || tpl.receiver.is_some()
                        {
                            break;
                        }
                        let binds =
                            self.bind_const_fn_generic_args(name, tpl, type_args, bound, 0, *span)?;
                        init = self
                            .const_fn_aggregate_return_with_binds(name, tpl, args, bound, &binds)?;
                        continue;
                    }
                    _ => break,
                }
            }
            if let Expr::Match {
                scrutinee, arms, ..
            } = &init
            {
                // 2027-01-02 GL-11a：枚举构造的 match（`Enum::Variant` / `Enum::Variant(payload)`）——
                // 先解开 const 别名并展开返回枚举的 const fn，再按变体匹配并绑定载荷；
                // 标量 scrutinee 仍走下方标量字面量匹配。
                let mut scrut = (**scrutinee).clone();
                if let Expr::Path(n, _) = &scrut {
                    if !bound.contains_key(n) && !self.cur_consts.contains_key(n) {
                        scrut = self.const_aggregate_init(&scrut, bound, 0)?;
                    }
                } else {
                    scrut = self.const_aggregate_init(&scrut, bound, 0)?;
                }
                let scrut = self.expand_const_aggregate_init(scrut, bound)?;
                let enum_variant = agg_enum_ctor(&scrut);
                let mut chosen: Option<Expr> = None;
                if let Some((vpath, vargs)) = enum_variant {
                    for arm in arms {
                        let (matched, bindings): (bool, HashMap<String, Expr>) = match &arm.pat {
                            MatchPat::Wild => (true, HashMap::new()),
                            MatchPat::Variant { path, bindings, .. } => {
                                if *path != vpath {
                                    (false, HashMap::new())
                                } else {
                                    (true, agg_enum_bindings(bindings, &vargs)?)
                                }
                            }
                            MatchPat::GenericVariant {
                                name,
                                variant,
                                bindings,
                                ..
                            } => {
                                if vpath.len() != 2 || vpath[0] != *name || vpath[1] != *variant {
                                    (false, HashMap::new())
                                } else {
                                    (true, agg_enum_bindings(bindings, &vargs)?)
                                }
                            }
                            MatchPat::Int { .. }
                            | MatchPat::Bool { .. }
                            | MatchPat::Char { .. } => (false, HashMap::new()),
                            MatchPat::Destructure { .. } => {
                                return Err("const 聚合的 match 暂不支持元组/结构体/Box 解构模式"
                                    .to_string())
                            }
                            MatchPat::Error => {
                                return Err("match 模式有语法错误，无法求值".to_string())
                            }
                        };
                        if !matched {
                            continue;
                        }
                        if let Some(guard) = &arm.guard {
                            let g = subst_expr_map(guard, &bindings);
                            let gv = self.eval_const_expr_hint(&g, bound, 0, None)?;
                            let ConstArgValue::Bool(gb) = gv else {
                                return Err(
                                    "const fn 的 match 守卫条件必须是 bool 常量".to_string()
                                );
                            };
                            if !gb {
                                continue;
                            }
                        }
                        chosen = Some(subst_expr_map(&arm.body, &bindings));
                        break;
                    }
                } else {
                    let sv = self.eval_const_expr_hint(&scrut, bound, 0, None)?;
                    for arm in arms {
                        let matched = match (&arm.pat, sv) {
                            (MatchPat::Wild, _) => true,
                            (MatchPat::Bool { value, .. }, ConstArgValue::Bool(b)) => *value == b,
                            (MatchPat::Char { value, .. }, ConstArgValue::Char(c)) => *value == c,
                            (MatchPat::Int {
                                value, negative, ..
                            }, ConstArgValue::Int(v)) => {
                                let p = if *negative {
                                    value.wrapping_neg()
                                } else {
                                    *value
                                };
                                p == v
                            }
                            (MatchPat::Int { .. }, _)
                            | (MatchPat::Bool { .. }, _)
                            | (MatchPat::Char { .. }, _) => false,
                            (MatchPat::Variant { .. } | MatchPat::GenericVariant { .. }, _) => {
                                return Err(
                                    "const 聚合的 match：模式是枚举变体，但被匹配值不是枚举构造（暂不支持）"
                                        .to_string(),
                                )
                            }
                            (MatchPat::Destructure { .. }, _) => {
                                return Err(
                                    "const 聚合的 match 暂不支持元组/结构体/Box 解构模式"
                                        .to_string(),
                                )
                            }
                            (MatchPat::Error, _) => {
                                return Err("match 模式有语法错误，无法求值".to_string())
                            }
                        };
                        if !matched {
                            continue;
                        }
                        if let Some(guard) = &arm.guard {
                            let gv = self.eval_const_expr_hint(guard, bound, 0, None)?;
                            let ConstArgValue::Bool(gb) = gv else {
                                return Err(
                                    "const fn 的 match 守卫条件必须是 bool 常量".to_string()
                                );
                            };
                            if !gb {
                                continue;
                            }
                        }
                        chosen = Some(arm.body.clone());
                        break;
                    }
                }
                let Some(body) = chosen else {
                    return Err("const 聚合的 match 没有匹配的分支（需要 `_` 兜底）".to_string());
                };
                init = body;
                continue;
            }
            break;
        }
        Ok(init)
    }

    fn const_field_expr(
        &self,
        base: &Expr,
        field: &str,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<Expr, String> {
        if depth > 32 {
            return Err("常量表达式嵌套过深/存在循环引用".to_string());
        }
        let agg = self.const_aggregate_init(base, bound, depth + 1)?;
        let agg = self.expand_const_aggregate_init(agg, bound)?;
        match agg {
            Expr::Tuple { elems, .. } => {
                let idx: usize = field.parse().map_err(|_| {
                    format!("const 字段 `{field}`：元组字段必须是 0 基下标（如 `.0`）")
                })?;
                let Some(elem) = elems.get(idx) else {
                    return Err(format!(
                        "const 元组没有字段 `.{idx}`（长度 {}）",
                        elems.len()
                    ));
                };
                Ok(elem.clone())
            }
            Expr::Call { callee, args, .. } => {
                let Expr::Path(struct_name, _) = callee.as_ref() else {
                    return Err(format!(
                        "const 字段 `{field}` 的基不是结构体构造（`S(..)` 形式才可解析字段）"
                    ));
                };
                let Some(decl) = self.all_structs.get(struct_name) else {
                    return Err(format!(
                        "`{struct_name}` 不是结构体，不能取字段 `{field}`"
                    ));
                };
                let Some(idx) = decl.fields.iter().position(|f| f.name == field) else {
                    return Err(format!("结构体 `{struct_name}` 没有字段 `{field}`"));
                };
                let Some(arg) = args.get(idx) else {
                    return Err(format!(
                        "结构体 `{struct_name}` 构造缺少字段 `{field}` 的实参（实参 {} 个）",
                        args.len()
                    ));
                };
                Ok(arg.clone())
            }
            _ => Err(format!(
                "const 字段 `{field}` 的基必须是元组/结构体聚合常量（顶层 `const` 元组或结构体构造）"
            )),
        }
    }

    /// GL-11a（2027-01-01）：const 实参里的数组下标 `A[1]`/`A[I]`/嵌套 `NEST[1][0]`/字段后标 `S.arr[1]`/别名。
    /// 基解析为数组初值（`[a, b]`/`[v; N]`/别名/字段），下标求值为非负整数并检查越界；返回元素初值 AST。
    fn const_index_expr(
        &self,
        base: &Expr,
        index: &Expr,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<Expr, String> {
        if depth > 32 {
            return Err("常量表达式嵌套过深/存在循环引用".to_string());
        }
        let init = self.const_aggregate_init(base, bound, depth + 1)?;
        let init = self.expand_const_aggregate_init(init, bound)?;
        let idx = match self.eval_const_expr(index, bound, depth + 1)? {
            ConstArgValue::Int(v) => v,
            ConstArgValue::Bool(_) => {
                return Err("const 数组下标必须是整数常量（得到 bool）".to_string())
            }
            ConstArgValue::Agg(_) => {
                return Err("const 数组下标必须是整数常量（得到结构体/枚举常量）".to_string())
            }
            ConstArgValue::Char(_) => {
                return Err("const 数组下标必须是整数常量（得到字符）".to_string())
            }
            ConstArgValue::Float { .. } => {
                return Err("const 数组下标必须是整数常量（得到浮点数）".to_string())
            }
            ConstArgValue::SInt { raw, bits, .. } => {
                let sv = l_types::const_eval::int_sext(raw, bits);
                if sv < 0 {
                    return Err(format!("const 表达式得到负数 `{sv}`（需要 usize 常量）"));
                }
                return Err(format!("const 数组下标必须是 usize（得到有符号整数 {sv}）"));
            }
        };
        match init {
            Expr::ArrayLit { elems, .. } => {
                let len = elems.len() as u64;
                if idx >= len {
                    return Err(format!("const 数组下标 {idx} 越界（数组长度 {len}）"));
                }
                Ok(elems[idx as usize].clone())
            }
            Expr::Repeat { value, count, .. } => {
                let alen = self
                    .eval_const_expr(&count, bound, depth + 1)?
                    .as_int()
                    .ok_or_else(|| "const 数组重复次数不是整数常量".to_string())?;
                if idx >= alen {
                    return Err(format!("const 数组下标 {idx} 越界（数组长度 {alen}）"));
                }
                Ok((*value).clone())
            }
            _ => Err(
                "const 数组下标的基必须是顶层 `const` 数组（直接数组字面量 `[a, b]`/`[v; N]`/别名/字段）"
                    .to_string(),
            ),
        }
    }

    /// GL-11a：把 const 实参里的聚合表达式解析成聚合初值 AST（解开 const 名/别名/括号/字段/下标）。
    fn const_aggregate_init(
        &self,
        e: &Expr,
        bound: &HashMap<String, ConstArgValue>,
        depth: u8,
    ) -> Result<Expr, String> {
        if depth > 32 {
            return Err("常量表达式嵌套过深/存在循环引用".to_string());
        }
        match e {
            Expr::Paren(inner) => self.const_aggregate_init(inner, bound, depth + 1),
            // 2027-01-02 GL-11a：引用读取的自动解引用（`q.a`/`q[0]` 中 q 是 `&x`/`&mut x`；
            // 聚合回退代入引用局部后形成 `Field{base: &expr}`/`Index{base: &expr}`）。
            Expr::Unary {
                op: ast::UnOp::Ref | ast::UnOp::RefMut | ast::UnOp::Deref,
                expr,
                ..
            } => self.const_aggregate_init(expr, bound, depth + 1),
            Expr::Path(n, _) => {
                if bound.contains_key(n) || self.cur_consts.contains_key(n) {
                    // 2027-01-02 GL-11a：非标量 const 参数——返回池中的规范化聚合构造。
                    if let Some(ConstArgValue::Agg(id)) =
                        bound.get(n).or_else(|| self.cur_consts.get(n)).copied()
                    {
                        if let Some(expr) = self.agg_expr(id) {
                            return self.const_aggregate_init(&expr, bound, depth + 1);
                        }
                    }
                    // 2027-01-01 GL-11a：按绑定值类型报「整数」/「布尔」（旧 usize 文案不变）。
                    let kind = match bound.get(n).or_else(|| self.cur_consts.get(n)) {
                        Some(ConstArgValue::Bool(_)) => "布尔",
                        Some(ConstArgValue::Char(_)) => "字符",
                        _ => "整数",
                    };
                    return Err(format!("`{n}` 是 const 参数（{kind}），不能取字段或下标"));
                }
                let Some(def) = self.const_defs.get(n) else {
                    return Err(format!("`{n}` 不是 const 参数或顶层 `const` 名"));
                };
                self.const_aggregate_init(def, bound, depth + 1)
            }
            Expr::Field { base, name, .. } => self.const_field_expr(base, name, bound, depth + 1),
            // GL-11a（2027-01-01）：数组下标也可作为聚合字段/下标链的一环（`S.arr[0]`/`NEST[1][0]`/`A[0].x`）。
            Expr::Index { base, index, .. } => self.const_index_expr(base, index, bound, depth + 1),
            _ => Ok(e.clone()),
        }
    }

    /// 求值一个 const 实参（`Type::Const(expr)` 或单名 `Type::Named`）；失败报 E-TYPE-MISMATCH。
    /// 2027-01-01 GL-11a：按参数声明的类型（`usize`/`bool`/`char`）校验并返回绑定值。
    fn const_arg_value(
        &mut self,
        base: &str,
        pname: &str,
        a: &Type,
        bound: &HashMap<String, ConstArgValue>,
        span: Span,
        kind: ConstParamKind,
    ) -> Option<ConstArgValue> {
        let help = match kind {
            ConstParamKind::Bool => "bool const 实参写 `true`/`false`、比较/逻辑（如 `N > 2`、`B && true`）或顶层 bool const 名；整数参数用 `const N: usize`（没有 `as bool`）",
            ConstParamKind::Char => "char const 实参写 `'A'`、字符常量名或字符比较（如 `C < 'Z'`）；整数参数用 `const N: usize`（字符转整数用 `'A' as usize`）",
            ConstParamKind::Usize => "const 实参写整数、字符转换（`'A' as usize`）、浮点转换（如 `(3.7 as usize)`/`F as usize`）、顶层 const 名、`N`、聚合字段 `T.1`/`S.x`、数组下标 `A[1]`（顶层 const 元组/结构体/数组；可嵌套/别名/字段后标）、`+ - * / % & | ^ <<`、`>>`/比较/逻辑（顶层可用；右操作数带括号时整体加括号）（如 `(N > 2) as usize`、`(a && b) as usize`）、`as` 无符号整数转换表达式；不得用运行时值/类型",
            ConstParamKind::U8 | ConstParamKind::U16 | ConstParamKind::U32 | ConstParamKind::U64 => "const 实参写非负整数/当前参数/顶层 const 名/聚合字段/数组下标，以及 `+ - * / % & | ^ <<`、`>>`/比较/逻辑（顶层可用；右操作数带括号时整体加括号）与 `as` 无符号整数转换；值须在参数类型范围内；不得用运行时值/类型",
            ConstParamKind::I8
            | ConstParamKind::I16
            | ConstParamKind::I32
            | ConstParamKind::I64
            | ConstParamKind::Isize => "const 实参写有符号整数（负数如 `-1i64`、`(-5i8 + 2i8)`，`isize` 随目标字节宽度如 `-1isize`）、当前参数/顶层 const 名/聚合字段/数组下标，以及 `+ - * / % & | ^ <<`、`>>`/比较/逻辑（顶层可用；右操作数带括号时整体加括号）与 `as` 转换；值须在参数类型范围内；有无符号混用须显式 `as`；不得用运行时值/类型",
            ConstParamKind::F32 | ConstParamKind::F64 => "const 实参写浮点字面量（如 `1.5f32`/`-2.5`，无后缀按参数宽度）、浮点算术/比较/`as` 转换、当前参数/顶层 const 名/聚合字段/数组下标；整数/布尔/字符须显式 `as f32`/`as f64`，f32/f64 宽度混用须显式 `as`",
            ConstParamKind::Agg => "const 实参写该结构体/枚举类型的常量构造（如 `P(1, 2)`、`K::A`、`K::B(3)`）或该类型的顶层 `const` 名；非标量 const 参数值参与类型身份与单态化",
        };
        let want = const_kind_name(kind);
        let hint = const_kind_float_bits(kind);
        let (v, via_name) = match a {
            Type::Const(e) => {
                match self.eval_const_expr_hint(e, bound, 0, hint) {
                    Ok(v) => (v, None),
                    Err(msg) => {
                        self.err(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("泛型 `{base}` 的 const 参数 `{pname}` 需要编译期常量（{want}）：{msg}"),
                        help,
                    );
                        return None;
                    }
                }
            }
            Type::Named(n) => {
                match self.eval_const_expr_hint(&Expr::Path(n.clone(), span), bound, 0, hint) {
                    Ok(v) => (v, Some(n.as_str())),
                    Err(msg) => {
                        self.err(
                        codes::TYPE_MISMATCH,
                        span,
                        format!(
                            "泛型 `{base}` 的 const 参数 `{pname}` 需要编译期常量：实参 `{n}` 不是常量（{msg}）"
                        ),
                        help,
                    );
                        return None;
                    }
                }
            }
            other => {
                self.err(
                    codes::TYPE_MISMATCH,
                    span,
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要编译期常量（{want}），得到非 const 实参 `{}`",
                        self.show_type(other)
                    ),
                    "const 实参写 `4`/`N`/`N + 1`/`LEN`/`true`/`'A'` 等常量表达式；类型实参位置才写类型",
                );
                return None;
            }
        };
        let (v, ok) = if const_kind_sint_bits(kind, self.pointer_bits).is_some() {
            match const_sint_normalize(kind, v, self.pointer_bits) {
                Ok(nv) => (nv, true),
                Err(why) => {
                    self.err(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量：{why}"),
                        help,
                    );
                    return None;
                }
            }
        } else if const_kind_float_bits(kind).is_some() {
            match const_float_normalize(kind, v) {
                Ok(nv) => (nv, true),
                Err(why) => {
                    self.err(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量：{why}"),
                        help,
                    );
                    return None;
                }
            }
        } else {
            let ok = match (kind, v) {
                (ConstParamKind::Bool, ConstArgValue::Bool(_))
                | (ConstParamKind::Char, ConstArgValue::Char(_)) => true,
                (k, ConstArgValue::Int(x)) if const_kind_is_int(k) => {
                    const_uint_fits(k, x, self.pointer_bits)
                }
                _ => false,
            };
            (v, ok)
        };
        if ok {
            return Some(v);
        }
        if const_kind_is_int(kind) {
            if let ConstArgValue::Int(x) = v {
                self.err(
                    codes::TYPE_MISMATCH,
                    span,
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量，值 {x} 超出 {} 范围（0..={}）",
                        const_kind_name(kind),
                        const_kind_uint_max(kind, self.pointer_bits).unwrap_or(0)
                    ),
                    help,
                );
                return None;
            }
        }
        match kind {
            ConstParamKind::Usize => {
                if let Some(n) = via_name {
                    self.err(
                        codes::TYPE_MISMATCH,
                        span,
                        format!(
                            "泛型 `{base}` 的 const 参数 `{pname}` 需要 usize 常量：实参 `{n}` 是{}",
                            usize_const_reject(v, true)
                        ),
                        help,
                    );
                } else {
                    self.err(
                        codes::TYPE_MISMATCH,
                        span,
                        format!(
                            "泛型 `{base}` 的 const 参数 `{pname}` 需要 usize 常量，却得到{}",
                            usize_const_reject(v, false)
                        ),
                        help,
                    );
                }
            }
            ConstParamKind::Bool | ConstParamKind::Char => {
                let is_bool = kind == ConstParamKind::Bool;
                let (what, sym, cn) = if is_bool {
                    ("bool", "B", "布尔")
                } else {
                    ("char", "C", "字符")
                };
                let msg = if let Some(n) = via_name {
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {what} 常量：实参 `{n}` 是{}（`const {sym}: {what}` 只接受{cn}常量）",
                        const_value_cn(v)
                    )
                } else {
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {what} 常量，却得到{}（`const {sym}: {what}` 只接受{cn}常量；整数参数用 `const N: usize`）",
                        const_value_cn(v)
                    )
                };
                self.err(codes::TYPE_MISMATCH, span, msg, help);
            }
            ConstParamKind::U8
            | ConstParamKind::U16
            | ConstParamKind::U32
            | ConstParamKind::U64 => {
                let msg = if let Some(n) = via_name {
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量：实参 `{n}` 是{}（`const U: {want}` 只接受无符号整数常量）",
                        const_value_cn(v)
                    )
                } else {
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量，却得到{}（`const U: {want}` 只接受无符号整数常量）",
                        const_value_cn(v)
                    )
                };
                self.err(codes::TYPE_MISMATCH, span, msg, help);
            }
            ConstParamKind::I8
            | ConstParamKind::I16
            | ConstParamKind::I32
            | ConstParamKind::I64
            | ConstParamKind::Isize => {
                let msg = if let Some(n) = via_name {
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量：实参 `{n}` 是{}（`const I: {want}` 只接受有符号整数常量）",
                        const_value_cn(v)
                    )
                } else {
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量，却得到{}（`const I: {want}` 只接受有符号整数常量）",
                        const_value_cn(v)
                    )
                };
                self.err(codes::TYPE_MISMATCH, span, msg, help);
            }
            ConstParamKind::F32 | ConstParamKind::F64 => {
                let msg = if let Some(n) = via_name {
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量：实参 `{n}` 是{}（`const F: {want}` 只接受浮点常量）",
                        const_value_cn(v)
                    )
                } else {
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要 {want} 常量，却得到{}（`const F: {want}` 只接受浮点常量）",
                        const_value_cn(v)
                    )
                };
                self.err(codes::TYPE_MISMATCH, span, msg, help);
            }
            ConstParamKind::Agg => {
                self.err(
                    codes::TYPE_MISMATCH,
                    span,
                    format!(
                        "泛型 `{base}` 的 const 参数 `{pname}` 需要结构体/枚举常量，却得到{}（非标量 const 参数）",
                        const_value_cn(v)
                    ),
                    help,
                );
            }
        }
        None
    }

    /// 按模板参数种类规范化实参：const 参数求值为 `Type::Const(Int)`；类型参数保留类型。
    fn bind_args(
        &mut self,
        base: &str,
        tparams: &[ast::TypeParam],
        raw: &[Type],
        span: Span,
    ) -> Option<Vec<Type>> {
        let n_type = tparams.iter().filter(|p| !p.is_const).count();
        let n_const = tparams.iter().filter(|p| p.is_const).count();
        // GL-11a（2027-01-01）：默认值——尾部连续带默认值的参数可缺省（const 默认 `const N: usize = 4`；
        // 类型默认 `T = i64`）；前面参数可被默认值引用（const 默认看 bound，类型默认看 tmap）。
        let mut required = tparams.len();
        while required > 0 {
            let p = &tparams[required - 1];
            let defaulted = if p.is_const {
                p.default.is_some()
            } else {
                p.default_ty.is_some()
            };
            if defaulted {
                required -= 1;
            } else {
                break;
            }
        }
        if raw.len() < required || raw.len() > tparams.len() {
            self.err(
                codes::TYPE_MISMATCH,
                span,
                format!(
                    "泛型 `{base}` 需要 {} 个泛型实参（{} 类型 + {} const），这里给了 {}",
                    tparams.len(),
                    n_type,
                    n_const,
                    raw.len()
                ),
                "按声明顺序写实参：类型写类型（如 `i64`），const 参数写编译期常量（如 `4`/`N`）",
            );
            return None;
        }
        let mut out = Vec::with_capacity(tparams.len());
        let mut bound: HashMap<String, ConstArgValue> = HashMap::new();
        let mut tmap: HashMap<String, Type> = HashMap::new();
        for (idx, p) in tparams.iter().enumerate() {
            if p.is_const {
                if matches!(const_param_kind(p), ConstParamKind::Agg) {
                    let ty_name = match &p.const_ty {
                        Some(Type::Named(n)) => n.clone(),
                        _ => {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 需要结构体/枚举类型",
                                    p.name
                                ),
                                "非标量 const 参数类型写结构体或枚举名（如 `const E: K`）",
                            );
                            return None;
                        }
                    };
                    let arg_expr = if let Some(a) = raw.get(idx) {
                        match a {
                            Type::Const(e) => (**e).clone(),
                            Type::Named(n) => Expr::Path(n.clone(), span),
                            _ => {
                                self.err(
                                    codes::TYPE_MISMATCH,
                                    span,
                                    format!(
                                        "泛型 `{base}` 的 const 参数 `{}` 需要编译期常量（{ty_name}）",
                                        p.name
                                    ),
                                    "const 实参写该类型的构造（如 `P(1, 2)`/`K::B(3)`）",
                                );
                                return None;
                            }
                        }
                    } else if let Some(def) = &p.default {
                        def.clone()
                    } else {
                        self.err(
                            codes::TYPE_MISMATCH,
                            span,
                            format!(
                                "泛型 `{base}` 的 const 参数 `{}` 缺少实参：非标量 const 参数默认值暂不支持",
                                p.name
                            ),
                            "显式给出结构体/枚举常量实参",
                        );
                        return None;
                    };
                    let init = match self.const_aggregate_init(&arg_expr, &bound, 0) {
                        Ok(v) => v,
                        Err(msg) => {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 需要编译期常量（{ty_name}）：{msg}",
                                    p.name
                                ),
                                "const 实参写该类型的构造（如 `P(1, 2)`/`K::B(3)`）",
                            );
                            return None;
                        }
                    };
                    let expanded = match self.expand_const_aggregate_init(init, &bound) {
                        Ok(v) => v,
                        Err(msg) => {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 需要编译期常量（{ty_name}）：{msg}",
                                    p.name
                                ),
                                "const 实参写该类型的构造（如 `P(1, 2)`/`K::B(3)`）",
                            );
                            return None;
                        }
                    };
                    if !self.agg_value_is_type(&expanded, &ty_name) {
                        self.err(
                            codes::TYPE_MISMATCH,
                            span,
                            format!(
                                "泛型 `{base}` 的 const 参数 `{}` 需要 {ty_name} 常量（结构体/枚举值）",
                                p.name
                            ),
                            "const 实参写该类型的构造（如 `P(1, 2)`/`K::B(3)`）或该类型的顶层 const 名",
                        );
                        return None;
                    }
                    let id = self.intern_agg(&ty_name, expanded.clone());
                    bound.insert(p.name.clone(), ConstArgValue::Agg(id));
                    out.push(Type::Const(Box::new(expanded)));
                    continue;
                }
                let kind = const_param_kind(p);
                let a: Type = if let Some(a) = raw.get(idx) {
                    a.clone()
                } else if let Some(def) = &p.default {
                    match (
                        kind,
                        self.eval_const_expr_hint(def, &bound, 0, const_kind_float_bits(kind)),
                    ) {
                        (ConstParamKind::Bool, Ok(ConstArgValue::Bool(b))) => {
                            Type::Const(Box::new(Expr::Bool(b, span)))
                        }
                        (ConstParamKind::Char, Ok(ConstArgValue::Char(c))) => {
                            Type::Const(Box::new(Expr::Char(c, span)))
                        }
                        (
                            ConstParamKind::Usize
                            | ConstParamKind::U8
                            | ConstParamKind::U16
                            | ConstParamKind::U32
                            | ConstParamKind::U64,
                            Ok(ConstArgValue::Int(v)),
                        ) => {
                            if !const_uint_fits(kind, v, self.pointer_bits) {
                                self.err(
                                    codes::TYPE_MISMATCH,
                                    span,
                                    format!(
                                        "泛型 `{base}` 的 const 参数 `{}` 的默认值 {v} 超出 {} 范围（0..={}）",
                                        p.name,
                                        const_kind_name(kind),
                                        const_kind_uint_max(kind, self.pointer_bits).unwrap_or(0)
                                    ),
                                    "默认值须在参数类型范围内（无符号整数）",
                                );
                                return None;
                            }
                            Type::Const(Box::new(Expr::Int {
                                value: v,
                                suffix: None,
                                span,
                            }))
                        }
                        (ConstParamKind::Usize, Ok(ConstArgValue::Bool(_))) => {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 的默认值需要 usize 常量，却得到布尔值",
                                    p.name
                                ),
                                "默认值写整数或 `(…) as usize`；比较结果须显式转换",
                            );
                            return None;
                        }
                        (ConstParamKind::Usize, Ok(ConstArgValue::Char(_))) => {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 的默认值需要 usize 常量，却得到字符（可 `'A' as usize` 转换）",
                                    p.name
                                ),
                                "默认值写 `'A' as usize` 或整数常量；比较结果须显式转换",
                            );
                            return None;
                        }
                        (ConstParamKind::Usize, Ok(ConstArgValue::Float { .. })) => {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 的默认值需要 usize 常量，却得到浮点数（可 `as usize` 转换）",
                                    p.name
                                ),
                                "默认值写 `(3.7 as usize)` 或 `F as usize`；浮点结果须显式转换",
                            );
                            return None;
                        }
                        (ConstParamKind::Usize, Ok(v)) => {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 的默认值需要 usize 常量，却得到{}",
                                    p.name,
                                    const_value_cn(v)
                                ),
                                "默认值写整数或 `(…) as usize`；有符号整数/比较结果须显式转换",
                            );
                            return None;
                        }
                        (
                            ConstParamKind::U8
                            | ConstParamKind::U16
                            | ConstParamKind::U32
                            | ConstParamKind::U64,
                            Ok(v),
                        ) => {
                            let what = const_kind_name(kind);
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 的默认值需要 {what} 常量，却得到{}（无符号整数 const 参数）",
                                    p.name,
                                    const_value_cn(v)
                                ),
                                "默认值写非负整数或 `(…) as ...` 转换；字符/浮点/比较结果须显式转换",
                            );
                            return None;
                        }
                        (k @ (ConstParamKind::Bool | ConstParamKind::Char), Ok(v)) => {
                            let is_bool = k == ConstParamKind::Bool;
                            let (what, sym, cn, help) = if is_bool {
                                (
                                    "bool",
                                    "B",
                                    "布尔",
                                    "默认值写 `true`/`false` 或布尔常量表达式",
                                )
                            } else {
                                ("char", "C", "字符", "默认值写 `'A'` 或字符常量表达式")
                            };
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 的默认值需要 {what} 常量，却得到{}（`const {sym}: {what}` 只接受{cn}常量；整数参数用 `const N: usize`）",
                                    p.name,
                                    const_value_cn(v)
                                ),
                                help,
                            );
                            return None;
                        }
                        (
                            k @ (ConstParamKind::I8
                            | ConstParamKind::I16
                            | ConstParamKind::I32
                            | ConstParamKind::I64
                            | ConstParamKind::Isize),
                            Ok(v),
                        ) => match const_sint_normalize(k, v, self.pointer_bits) {
                            Ok(nv) => Type::Const(Box::new(const_value_to_expr(nv, span))),
                            Err(why) => {
                                self.err(
                                    codes::TYPE_MISMATCH,
                                    span,
                                    format!(
                                        "泛型 `{base}` 的 const 参数 `{}` 的默认值需要 {} 常量：{why}",
                                        p.name,
                                        const_kind_name(k)
                                    ),
                                    "默认值须在参数类型范围内（有符号整数）",
                                );
                                return None;
                            }
                        },
                        (k @ (ConstParamKind::F32 | ConstParamKind::F64), Ok(v)) => {
                            match const_float_normalize(k, v) {
                                Ok(nv) => Type::Const(Box::new(const_value_to_expr(nv, span))),
                                Err(why) => {
                                    self.err(
                                        codes::TYPE_MISMATCH,
                                        span,
                                        format!(
                                            "泛型 `{base}` 的 const 参数 `{}` 的默认值需要 {} 常量：{why}",
                                            p.name,
                                            const_kind_name(k)
                                        ),
                                        "默认值须为参数宽度（f32/f64）的浮点常量；整数/布尔等请显式 `as`",
                                    );
                                    return None;
                                }
                            }
                        }
                        (ConstParamKind::Agg, _) => {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 的默认值：非标量 const 默认值暂不支持（须显式给出结构体/枚举常量实参）",
                                    p.name
                                ),
                                "默认值写编译期标量常量；非标量 const 参数默认值暂不支持",
                            );
                            return None;
                        }
                        (_, Err(msg)) => {
                            let want = const_kind_name(kind);
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的 const 参数 `{}` 的默认值不是编译期常量（{want}）：{msg}",
                                    p.name
                                ),
                                "默认值写整数/const 名/当前参数/算术表达式；不得用运行时值",
                            );
                            return None;
                        }
                    }
                } else {
                    // 预检查已保证不会走到（缺省但无默认值）。
                    return None;
                };
                let v = self.const_arg_value(base, &p.name, &a, &bound, span, kind)?;
                bound.insert(p.name.clone(), v);
                out.push(Type::Const(Box::new(const_value_to_expr(v, span))));
            } else {
                // GL-11a（2027-01-01）：类型参数默认值——缺省实参时用默认类型（可引用前面已绑定的类型参数
                // `U = T`；数组长度里的前面 const 参数经临时 cur_consts 替换）。函数/impl 的类型参数默认值
                // 已由 `rewrite_item` 明确拒绝（v1 调用须显式 turbofish）。
                let a: Type = if let Some(a) = raw.get(idx) {
                    a.clone()
                } else if let Some(def_ty) = &p.default_ty {
                    // 默认值只能引用前面的参数；引用后面的类型参数给明确诊断（不静默留未知类型）。
                    for q in tparams.iter().skip(idx + 1) {
                        if !q.is_const && type_expr_mentions(def_ty, &q.name) {
                            self.err(
                                codes::TYPE_MISMATCH,
                                span,
                                format!(
                                    "泛型 `{base}` 的类型参数 `{}` 的默认值引用了后面的类型参数 `{}`（默认值只能引用前面已绑定的参数）",
                                    p.name, q.name
                                ),
                                "默认值只能引用前面的类型参数/const 参数（如 `struct Pair<T, U = T>`）",
                            );
                            return None;
                        }
                    }
                    let s = subst_type(def_ty, &tmap);
                    let prev_consts = self.cur_consts.clone();
                    let prev_suffixes = self.cur_const_suffixes.clone();
                    for (k, v) in &bound {
                        self.cur_consts.insert(k.clone(), *v);
                    }
                    for p in tparams {
                        if p.is_const && bound.contains_key(&p.name) {
                            let kind = const_param_kind(p);
                            if const_kind_is_int(kind) {
                                self.cur_const_suffixes
                                    .insert(p.name.clone(), const_kind_name(kind));
                            }
                        }
                    }
                    let r = self.fix_type(&s, &tmap);
                    self.cur_consts = prev_consts;
                    self.cur_const_suffixes = prev_suffixes;
                    r
                } else {
                    // 预检查已保证不会走到（缺省但无默认值）。
                    return None;
                };
                if matches!(&a, Type::Const(_)) {
                    self.err(
                        codes::TYPE_MISMATCH,
                        span,
                        format!(
                            "泛型 `{base}` 的类型参数 `{}` 需要类型实参，却给了常量表达式",
                            p.name
                        ),
                        "类型实参写类型（如 `i64`/`Pair<i64,u8>`）；const 实参写编译期常量",
                    );
                    return None;
                }
                if let Type::Named(n) = &a {
                    if tparams.iter().any(|q| q.is_const && &q.name == n) {
                        self.err(
                            codes::TYPE_MISMATCH,
                            span,
                            format!(
                                "const 参数 `{n}` 不能当类型实参（`{base}` 的 `{}` 需要类型）",
                                p.name
                            ),
                            "类型参数写类型实参；const 参数写在 const 位置",
                        );
                        return None;
                    }
                }
                tmap.insert(p.name.clone(), a.clone());
                out.push(a);
            }
        }
        Some(out)
    }

    /// 记一次实例化请求：去重 → 预算 → 入队；返回实例名（预算/arity 失败返回 None）。
    fn request_instance(&mut self, base: &str, args: &[Type], span: Span) -> Option<String> {
        let tpl = self.generics.get(base).copied()?;
        let args = self.bind_args(base, &tpl.type_params, args, span)?;
        let args: Vec<Type> = args
            .iter()
            .map(|a| self.normalize_instance_type(a, 0))
            .collect();
        if tpl.type_params.iter().any(|p| !p.bounds.is_empty()) {
            let mut bmap: HashMap<String, Type> = HashMap::new();
            for (p, a) in tpl.type_params.iter().zip(args.iter()) {
                if !p.is_const {
                    bmap.insert(p.name.clone(), a.clone());
                }
            }
            if !self.check_bounds_map(base, &tpl.type_params, &bmap, span) {
                return None;
            }
        }
        let suffix = args.iter().map(mangle_type).collect::<Vec<_>>().join("$");
        let key = (base.to_string(), suffix.clone());
        if let Some(spec) = self.dedup.get(&key) {
            return Some(spec.clone());
        }
        let base_count = *self.per_generic.get(base).unwrap_or(&0);
        if self.total >= self.max_total || base_count >= self.max_per_generic {
            if !self.budget_reported {
                self.budget_reported = true;
                self.err(
                    codes::MONO_BUDGET,
                    span,
                    format!(
                        "单态化预算超限：实例总数 {} / 上限 {}；泛型 `{base}` 实例数 {} / 上限 {}（06 §3.4.3 / D26）",
                        self.total, self.max_total, base_count, self.max_per_generic
                    ),
                    &format!(
                        "减少泛型组合/复用具体类型；可用环境变量 MAN_MONO_MAX_INSTANCES / MAN_MONO_MAX_PER_FN 调整（默认 {DEFAULT_MAX_INSTANCES}/{DEFAULT_MAX_PER_GENERIC}）"
                    ),
                );
            }
            return None;
        }
        let spec = if suffix.is_empty() {
            base.to_string()
        } else {
            format!("{base}${suffix}")
        };
        self.dedup.insert(key, spec.clone());
        self.inst_fn_sources
            .insert(spec.clone(), (base.to_string(), args.clone()));
        self.per_generic.insert(base.to_string(), base_count + 1);
        self.total += 1;
        self.queue
            .push_back((base.to_string(), spec.clone(), args.to_vec(), span));
        Some(spec)
    }

    /// GL-04b S2：用户泛型 struct 的类型位置实例化（`Pair<T,U>` → `Pair$i64$u8`）。
    fn request_type_instance(&mut self, base: &str, args: &[Type], span: Span) -> Option<String> {
        let (tparams, is_enum) = if let Some(t) = self.generic_structs.get(base).copied() {
            (t.type_params.clone(), false)
        } else {
            let e = self.generic_enums.get(base).copied()?;
            (e.type_params.clone(), true)
        };
        let args = self.bind_args(base, &tparams, args, span)?;
        let args: Vec<Type> = args
            .iter()
            .map(|a| self.normalize_instance_type(a, 0))
            .collect();
        if tparams.iter().any(|p| !p.bounds.is_empty()) {
            let mut bmap: HashMap<String, Type> = HashMap::new();
            for (p, a) in tparams.iter().zip(args.iter()) {
                if !p.is_const {
                    bmap.insert(p.name.clone(), a.clone());
                }
            }
            if !self.check_bounds_map(base, &tparams, &bmap, span) {
                return None;
            }
        }
        let suffix = args.iter().map(mangle_type).collect::<Vec<_>>().join("$");
        let key = (base.to_string(), suffix.clone());
        if let Some(spec) = self.ty_dedup.get(&key) {
            return Some(spec.clone());
        }
        let gkey = format!("ty:{base}");
        let base_count = *self.per_generic.get(&gkey).unwrap_or(&0);
        if self.total >= self.max_total || base_count >= self.max_per_generic {
            if !self.budget_reported {
                self.budget_reported = true;
                self.err(
                    codes::MONO_BUDGET,
                    span,
                    format!(
                        "单态化预算超限：实例总数 {} / 上限 {}；泛型 `{base}` 实例数 {} / 上限 {}（06 §3.4.3 / D26）",
                        self.total, self.max_total, base_count, self.max_per_generic
                    ),
                    &format!(
                        "减少泛型组合/复用具体类型；可用环境变量 MAN_MONO_MAX_INSTANCES / MAN_MONO_MAX_PER_FN 调整（默认 {DEFAULT_MAX_INSTANCES}/{DEFAULT_MAX_PER_GENERIC}）"
                    ),
                );
            }
            return None;
        }
        let spec = if suffix.is_empty() {
            base.to_string()
        } else {
            format!("{base}${suffix}")
        };
        self.ty_dedup.insert(key, spec.clone());
        self.inst_type_sources
            .insert(spec.clone(), (base.to_string(), args.clone()));
        self.per_generic.insert(gkey, base_count + 1);
        self.total += 1;
        // S5：立即记录实例的字段/载荷（供约束谓词 Copy/Send/Sync 判定，早于队列生成）
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        if is_enum {
            if let Some(e) = self.generic_enums.get(base).copied() {
                let (map, consts, suffixes) = self.type_consts(&e.type_params, &args);
                self.cur_consts = consts;
                self.cur_const_suffixes = suffixes;
                let mut fields = Vec::new();
                for v in &e.variants {
                    for f in &v.fields {
                        fields.push(self.ty(f, &map));
                    }
                }
                self.inst_types.insert(
                    spec.clone(),
                    InstType {
                        is_enum: true,
                        fields,
                    },
                );
            }
            self.cur_consts = prev_consts;
            self.cur_const_suffixes = prev_suffixes;
            self.enum_queue
                .push_back((base.to_string(), spec.clone(), args.clone(), span));
        } else {
            if let Some(st) = self.generic_structs.get(base).copied() {
                let (map, consts, suffixes) = self.type_consts(&st.type_params, &args);
                self.cur_consts = consts;
                self.cur_const_suffixes = suffixes;
                let fields: Vec<Type> = st.fields.iter().map(|f| self.ty(&f.ty, &map)).collect();
                self.inst_types.insert(
                    spec.clone(),
                    InstType {
                        is_enum: false,
                        fields,
                    },
                );
            }
            self.cur_consts = prev_consts;
            self.cur_const_suffixes = prev_suffixes;
            self.ty_queue
                .push_back((base.to_string(), spec.clone(), args.clone(), span));
        }
        Some(spec)
    }

    /// GL-04b：泛型 trait 具体实例化（`trait Show<T>` + 实参 `i64` → `trait Show$i64`）。
    /// 方法签名按实参代入后生成具体 trait 声明；方法分派继续走 HIR 既有 trait/impl 路径。
    fn request_trait_instance(&mut self, base: &str, args: &[Type], span: Span) -> Option<String> {
        let tpl = self.generic_traits.get(base).copied()?;
        let tparams = tpl.type_params.clone();
        let args = self.bind_args(base, &tparams, args, span)?;
        let args: Vec<Type> = args
            .iter()
            .map(|a| self.normalize_instance_type(a, 0))
            .collect();
        if tparams.iter().any(|p| !p.bounds.is_empty()) {
            let mut bmap: HashMap<String, Type> = HashMap::new();
            for (p, a) in tparams.iter().zip(args.iter()) {
                if !p.is_const {
                    bmap.insert(p.name.clone(), a.clone());
                }
            }
            if !self.check_bounds_map(base, &tparams, &bmap, span) {
                return None;
            }
        }
        let suffix = args.iter().map(mangle_type).collect::<Vec<_>>().join("$");
        if suffix.is_empty() {
            return Some(base.to_string());
        }
        let key = (base.to_string(), suffix.clone());
        if let Some(spec) = self.trait_dedup.get(&key) {
            return Some(spec.clone());
        }
        let gkey = format!("trait:{base}");
        let base_count = *self.per_generic.get(&gkey).unwrap_or(&0);
        if self.total >= self.max_total || base_count >= self.max_per_generic {
            if !self.budget_reported {
                self.budget_reported = true;
                self.err(
                    codes::MONO_BUDGET,
                    span,
                    format!(
                        "单态化预算超限：实例总数 {} / 上限 {}；泛型 trait `{base}` 实例数 {} / 上限 {}",
                        self.total, self.max_total, base_count, self.max_per_generic
                    ),
                    "减少泛型 trait 组合/复用具体类型；可用环境变量 MAN_MONO_MAX_INSTANCES / MAN_MONO_MAX_PER_FN 调整",
                );
            }
            return None;
        }
        let spec = format!("{base}${suffix}");
        self.trait_dedup.insert(key, spec.clone());
        self.per_generic.insert(gkey, base_count + 1);
        self.total += 1;
        let (map, consts, suffixes) = self.type_consts(&tparams, &args);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = suffixes;
        let methods: Vec<ast::MethodSig> = tpl
            .methods
            .iter()
            .filter(|m| m.type_params.is_empty())
            .map(|m| ast::MethodSig {
                name: m.name.clone(),
                is_unsafe: m.is_unsafe,
                body: None,
                type_params: Vec::new(),
                receiver: m.receiver,
                params: m
                    .params
                    .iter()
                    .map(|p| ast::Param {
                        name: p.name.clone(),
                        ty: self.ty(&p.ty, &map),
                        span: p.span,
                    })
                    .collect(),
                ret: m.ret.as_ref().map(|r| self.ty(r, &map)),
                span: m.span,
            })
            .collect();
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        self.trait_names.insert(spec.clone());
        self.generated_traits.push(Item::Trait(TraitDecl {
            attrs: tpl.attrs.clone(),
            name: spec.clone(),
            type_params: Vec::new(),
            methods,
            span: tpl.span,
        }));
        Some(spec)
    }

    /// 把 impl 的 trait 名/实参按当前类型 map 落到具体 trait 名；非泛型 trait 接受空实参。
    fn concrete_trait_name(
        &mut self,
        base: &str,
        args: &[Type],
        map: &HashMap<String, Type>,
        span: Span,
    ) -> Option<String> {
        if self.generic_traits.contains_key(base) {
            let sub_args: Vec<Type> = if args.is_empty() {
                match self.trait_default_args(base, map) {
                    Some(args) => args,
                    None => {
                        self.err(
                            codes::UNSUPPORTED,
                            span,
                            format!(
                                "泛型 trait `{base}` 省略实参但无可用默认值（缺省或常量求值失败）"
                            ),
                            "写成 `impl Trait<i64> for Type`，或为 trait 形参补有效默认值",
                        );
                        return None;
                    }
                }
            } else {
                args.iter().map(|a| subst_type(a, map)).collect()
            };
            return self.request_trait_instance(base, &sub_args, span);
        }
        if args.is_empty() {
            return Some(base.to_string());
        }
        self.err(
            codes::UNSUPPORTED,
            span,
            format!("trait `{base}` 不是泛型 trait，不能带泛型实参"),
            "非泛型 trait 写成 `impl Trait for Type`；泛型 trait 需先声明 `trait Trait<T>`",
        );
        None
    }

    /// 类型替换 + 用户泛型 struct 应用实例化（在 `subst_type` 替换类型参数之后调用）。
    fn ty(&mut self, t: &Type, map: &HashMap<String, Type>) -> Type {
        let s = subst_type(t, map);
        self.fix_type(&s, map)
    }

    fn fix_type(&mut self, t: &Type, _map: &HashMap<String, Type>) -> Type {
        match t {
            // 2027-01-02 GL-11c R12：host std 句柄别名与 Path 在 HIR 中展开为 i64/str；
            // mono 阶段也必须先规范化，否则 `Stdout`/`Stderr` 作为泛型实参时仍是 Named，
            // trait 约束（如 `W: Write`）无法匹配到 `i64` 的实现。
            Type::Named(n) => match n.as_str() {
                "Stdout" | "Stderr" | "Stdin" | "IoError" | "Thread" | "Mutex" | "Condvar"
                | "EventLoop" => Type::Scalar(ast::ScalarTy::I64),
                "Path" => Type::Str,
                _ => {
                    // GL-11a（2027-01-01）：裸泛型类型用 const 默认值实例化（`Buf` → `Buf$k4`）；
                    // 无默认值的缺省仍由 bind_args 报 arity 错（不静默猜）。
                    // 2027-01-03 GL-11c R13：`Pool` 兼有两义——裸 `Pool` 是旧无类型固定池
                    // （resolve 内建），`Pool<T, N>` 是注入的泛型固定池；裸名不按 0 实参实例化。
                    if n != "Pool"
                        && (self.generic_structs.contains_key(n)
                            || self.generic_enums.contains_key(n))
                    {
                        match self.request_type_instance(n, &[], self.ctx_span) {
                            Some(spec) => Type::Named(spec),
                            None => Type::Error,
                        }
                    } else {
                        Type::Named(n.clone())
                    }
                }
            },
            Type::Generic { name, args } => {
                let args2: Vec<Type> = args.iter().map(|a| self.fix_type(a, _map)).collect();
                if self.generic_structs.contains_key(name) || self.generic_enums.contains_key(name)
                {
                    match self.request_type_instance(name, &args2, self.ctx_span) {
                        Some(spec) => Type::Named(spec),
                        None => Type::Error,
                    }
                } else {
                    // 2027-01-03 GL-11c R12：内置泛型（Vec/Box/Option/Result/HashMap 等）的泛型 trait impl
                    // 也按具体实参实例化（此前仅用户泛型 struct/enum 会触发，`impl<T: Clone> Clone for Vec<T>`
                    // 永不实例化）。
                    if builtin_generic_params(name).is_some() {
                        self.instantiate_impls_for(name, name, &args2);
                    }
                    Type::Generic {
                        name: name.clone(),
                        args: args2,
                    }
                }
            }
            Type::Ref { mutable, inner } => Type::Ref {
                mutable: *mutable,
                inner: Box::new(self.fix_type(inner, _map)),
            },
            Type::Ptr { mutable, inner } => Type::Ptr {
                mutable: *mutable,
                inner: Box::new(self.fix_type(inner, _map)),
            },
            Type::Cap(inner) => Type::Cap(Box::new(self.fix_type(inner, _map))),
            Type::Array { elem, len } => Type::Array {
                elem: Box::new(self.fix_type(elem, _map)),
                // 2027-01-02 GL-11a：长度表达式同时做 const 参数替换与泛型 const fn 调用单态化
                // （`[u8; tw::<2usize>(5usize)]` → `tw$k2(5usize)`）。
                len: Box::new(self.rewrite_expr(len, _map)),
            },
            Type::Slice { elem } => Type::Slice {
                elem: Box::new(self.fix_type(elem, _map)),
            },
            Type::Fn {
                params,
                ret,
                is_unsafe,
            } => Type::Fn {
                params: params.iter().map(|p| self.fix_type(p, _map)).collect(),
                ret: Box::new(self.fix_type(ret, _map)),
                is_unsafe: *is_unsafe,
            },
            Type::DynFn { params, ret } => Type::DynFn {
                params: params.iter().map(|p| self.fix_type(p, _map)).collect(),
                ret: Box::new(self.fix_type(ret, _map)),
            },
            Type::Dyn {
                trait_name,
                trait_args,
            } => {
                let args2: Vec<Type> = trait_args.iter().map(|a| self.fix_type(a, _map)).collect();
                if self.generic_traits.contains_key(trait_name) {
                    let use_args = if args2.is_empty() {
                        match self.trait_default_args(trait_name, _map) {
                            Some(args) => args,
                            None => {
                                self.err(
                                    codes::UNSUPPORTED,
                                    self.ctx_span,
                                    format!(
                                        "泛型 trait `{trait_name}` 作为 trait 对象省略实参但无可用默认值（缺省或常量求值失败）"
                                    ),
                                    "写成 `dyn Trait<i64>`，或为 trait 形参补有效默认值",
                                );
                                return Type::Error;
                            }
                        }
                    } else {
                        args2
                    };
                    match self.request_trait_instance(trait_name, &use_args, self.ctx_span) {
                        Some(spec) => Type::Dyn {
                            trait_name: spec,
                            trait_args: Vec::new(),
                        },
                        None => Type::Error,
                    }
                } else if self.trait_names.contains(trait_name) {
                    if !args2.is_empty() {
                        self.err(
                            codes::UNSUPPORTED,
                            self.ctx_span,
                            format!(
                                "trait `{trait_name}` 不是泛型 trait，`dyn` 对象不能带泛型实参"
                            ),
                            "非泛型 trait 写成 `dyn Trait`",
                        );
                        Type::Error
                    } else {
                        Type::Dyn {
                            trait_name: trait_name.clone(),
                            trait_args: Vec::new(),
                        }
                    }
                } else {
                    Type::Dyn {
                        trait_name: trait_name.clone(),
                        trait_args: args2,
                    }
                }
            }
            Type::Tuple(items) => {
                Type::Tuple(items.iter().map(|i| self.fix_type(i, _map)).collect())
            }
            other => other.clone(),
        }
    }

    fn generic_path(
        &mut self,
        name: &str,
        type_args: &[Type],
        rest: &[String],
        span: Span,
        map: &HashMap<String, Type>,
    ) -> Expr {
        let args: Vec<Type> = type_args.iter().map(|a| self.ty(a, map)).collect();
        if self.generics.contains_key(name) {
            if !rest.is_empty() {
                self.err(
                    codes::UNSUPPORTED,
                    span,
                    format!(
                        "`{name}::<...>::{}`：泛型函数没有变体/成员",
                        rest.join("::")
                    ),
                    "泛型函数调用写法：`f::<T>(args)`",
                );
                return Expr::Error(span);
            }
            match self.request_instance(name, &args, span) {
                Some(spec) => Expr::Path(spec, span),
                None => Expr::Error(span),
            }
        } else if self.generic_structs.contains_key(name) {
            match self.request_type_instance(name, &args, span) {
                Some(spec) => {
                    if rest.is_empty() {
                        Expr::Path(spec, span)
                    } else {
                        // GL-04b S3：关联函数/关联项路径 `Pair$<args>::method`（checker 查 assoc_fns 表）
                        let mut path = vec![spec];
                        path.extend(rest.iter().cloned());
                        Expr::Variant { path, span }
                    }
                }
                None => Expr::Error(span),
            }
        } else if self.generic_enums.contains_key(name) {
            match self.request_type_instance(name, &args, span) {
                Some(spec) => {
                    if rest.is_empty() {
                        self.err(
                            codes::UNSUPPORTED,
                            span,
                            format!("泛型枚举 `{name}::<...>` 不能单独作值；要写 `{name}::<...>::Variant`"),
                            "枚举值必须指定变体（如 `Maybe::<i64>::Some(5)`）",
                        );
                        Expr::Error(span)
                    } else {
                        let mut path = vec![spec];
                        path.extend(rest.iter().cloned());
                        Expr::Variant { path, span }
                    }
                }
                None => Expr::Error(span),
            }
        } else {
            self.err(
                codes::UNSUPPORTED,
                span,
                format!(
                    "`{name}::<...>`：`{name}` 不是泛型函数/泛型类型（显式泛型实参只用于用户泛型）"
                ),
                "去掉 `::<...>`；内建泛型类型由类型位置 `Name<T>` 表达",
            );
            Expr::Error(span)
        }
    }

    // ------------------------------------------------------------ S5 约束谓词（Copy/Send/Sync）
    /// 预算 help：占用最多的泛型实例（最多 3 个）。
    fn top_usage(&self) -> String {
        let mut v: Vec<(&String, &u32)> = self.per_generic.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        v.iter()
            .take(3)
            .map(|(k, c)| format!("{k}×{c}"))
            .collect::<Vec<_>>()
            .join("、")
    }

    fn charge_bytes(&mut self, est: usize, span: Span) -> bool {
        if self.total_bytes + est > self.max_bytes {
            if !self.budget_reported {
                self.budget_reported = true;
                self.err(
                    codes::MONO_BUDGET,
                    span,
                    format!(
                        "单态化预算超限：估算 IR 体量 {} + {} > 上限 {} 字节（06 §3.4.3 / D26；当前占用最多：{}）",
                        self.total_bytes,
                        est,
                        self.max_bytes,
                        self.top_usage()
                    ),
                    "减少泛型组合/复用具体类型；可用环境变量 MAN_MONO_MAX_BYTES 调整（默认 8388608）",
                );
            }
            return false;
        }
        self.total_bytes += est;
        true
    }

    fn show_type(&self, t: &Type) -> String {
        match t {
            Type::Never => "!".to_string(),
            Type::Scalar(s) => s.as_str().to_string(),
            Type::Ref { mutable, inner } => {
                format!(
                    "&{}{}",
                    if *mutable { "mut " } else { "" },
                    self.show_type(inner)
                )
            }
            Type::Ptr { mutable, inner } => {
                format!(
                    "*{}{}",
                    if *mutable { "mut " } else { "const " },
                    self.show_type(inner)
                )
            }
            Type::Named(n) => n.clone(),
            Type::Cap(inner) => format!("Cap<{}>", self.show_type(inner)),
            Type::Array { elem, .. } => format!("[{}; _]", self.show_type(elem)),
            Type::Slice { elem } => format!("[{}]", self.show_type(elem)),
            Type::Atomic { bits } => format!("AtomicU{bits}"),
            Type::Str => "str".to_string(),
            Type::String => "String".to_string(),
            Type::Fn {
                params,
                ret,
                is_unsafe,
            } => format!(
                "{}fn({}) -> {}",
                if *is_unsafe { "unsafe " } else { "" },
                params
                    .iter()
                    .map(|p| self.show_type(p))
                    .collect::<Vec<_>>()
                    .join(", "),
                self.show_type(ret)
            ),
            Type::Generic { name, args } => format!(
                "{name}<{}>",
                args.iter()
                    .map(|a| self.show_type(a))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Type::Dyn {
                trait_name,
                trait_args,
            } => {
                if trait_args.is_empty() {
                    format!("dyn {trait_name}")
                } else {
                    format!(
                        "dyn {}<{}>",
                        trait_name,
                        trait_args
                            .iter()
                            .map(|a| self.show_type(a))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                }
            }
            Type::DynFn { .. } => "dyn Fn".to_string(),
            Type::Tuple(items) => format!(
                "({})",
                items
                    .iter()
                    .map(|i| self.show_type(i))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Type::Const(e) => expr_key(e),
            Type::Error => "<error>".to_string(),
        }
    }

    /// 与 l-types `is_copy` 对齐的 AST 级判定（用户 struct/enum 递归；未知/未支持 → fail-closed false）。
    fn type_is_copy(&self, t: &Type) -> bool {
        match t {
            Type::Never | Type::Scalar(_) | Type::Str => true,
            Type::Ref { .. } | Type::Ptr { .. } | Type::Slice { .. } | Type::Fn { .. } => true,
            Type::DynFn { .. } | Type::Dyn { .. } => true,
            Type::Tuple(items) => items.iter().all(|i| self.type_is_copy(i)),
            Type::Array { elem, .. } => self.type_is_copy(elem),
            Type::Cap(_) | Type::Atomic { .. } | Type::String => false,
            Type::Generic { name, args } => match name.as_str() {
                _ if self.drop_types.contains(name) => false,
                "Volatile" | "Mmio" => args.first().map(|a| self.type_is_copy(a)).unwrap_or(false),
                "Result" | "Option" => false,
                "Vec" | "Box" | "HashMap" | "Shared" | "SpinLock" | "Once" | "Cap" => false,
                _ => {
                    if self.generic_enums.contains_key(name) {
                        return false;
                    }
                    let Some(st) = self.generic_structs.get(name).copied() else {
                        return false;
                    };
                    let mut map: HashMap<String, Type> = HashMap::new();
                    for (p, a) in st.type_params.iter().zip(args.iter()) {
                        if !p.is_const {
                            map.insert(p.name.clone(), a.clone());
                        }
                    }
                    st.fields
                        .iter()
                        .all(|f| self.type_is_copy(&subst_type(&f.ty, &map)))
                }
            },
            Type::Named(n) => {
                if self.drop_types.contains(n) {
                    return false;
                }
                if let Some(it) = self.inst_types.get(n) {
                    return !it.is_enum && it.fields.iter().all(|f| self.type_is_copy(f));
                }
                if let Some(en) = self.all_enums.get(n) {
                    let _ = en;
                    return false; // 枚举整体非 Copy（l-types TyData::Enum => false）
                }
                if let Some(st) = self.all_structs.get(n) {
                    return n != "CriticalSection"
                        && st.fields.iter().all(|f| self.type_is_copy(&f.ty));
                }
                false
            }
            Type::Const(_) => false,
            Type::Error => false,
        }
    }

    /// 与 l-types `is_send`/`is_sync` 对齐的 AST 级判定（递归；未知/闭包/dyn → fail-closed false）。
    fn type_is_send_sync(&self, t: &Type, want_send: bool) -> bool {
        match t {
            Type::Never | Type::Scalar(_) | Type::Str | Type::String | Type::Fn { .. } => true,
            Type::Ptr { .. } | Type::Cap(_) => false,
            Type::Dyn { .. } | Type::DynFn { .. } => false,
            Type::Atomic { .. } => true,
            Type::Ref { mutable, inner } => self.type_is_send_sync(inner, *mutable && want_send),
            Type::Array { elem, .. } | Type::Slice { elem } => {
                self.type_is_send_sync(elem, want_send)
            }
            Type::Tuple(items) => items.iter().all(|i| self.type_is_send_sync(i, want_send)),
            Type::Generic { name, args } => match name.as_str() {
                "Vec" | "Box" => args
                    .first()
                    .map(|a| self.type_is_send_sync(a, want_send))
                    .unwrap_or(false),
                "HashMap" => args.iter().all(|a| self.type_is_send_sync(a, want_send)),
                "Shared" | "SpinLock" | "Once" => args
                    .first()
                    .map(|a| self.type_is_send_sync(a, true))
                    .unwrap_or(false),
                "Result" | "Option" => args.iter().all(|a| self.type_is_send_sync(a, want_send)),
                "Mmio" => want_send,
                "Volatile" => {
                    want_send
                        && args
                            .first()
                            .map(|a| self.type_is_send_sync(a, true))
                            .unwrap_or(false)
                }
                _ => {
                    if let Some(en) = self.generic_enums.get(name).copied() {
                        let mut map: HashMap<String, Type> = HashMap::new();
                        for (p, a) in en.type_params.iter().zip(args.iter()) {
                            if !p.is_const {
                                map.insert(p.name.clone(), a.clone());
                            }
                        }
                        return en.variants.iter().all(|v| {
                            v.fields
                                .iter()
                                .all(|f| self.type_is_send_sync(&subst_type(f, &map), want_send))
                        });
                    }
                    let Some(st) = self.generic_structs.get(name).copied() else {
                        return false;
                    };
                    let mut map: HashMap<String, Type> = HashMap::new();
                    for (p, a) in st.type_params.iter().zip(args.iter()) {
                        if !p.is_const {
                            map.insert(p.name.clone(), a.clone());
                        }
                    }
                    st.fields
                        .iter()
                        .all(|f| self.type_is_send_sync(&subst_type(&f.ty, &map), want_send))
                }
            },
            Type::Named(n) => {
                if let Some(it) = self.inst_types.get(n) {
                    return it
                        .fields
                        .iter()
                        .all(|f| self.type_is_send_sync(f, want_send));
                }
                if let Some(st) = self.all_structs.get(n) {
                    return n != "CriticalSection"
                        && st
                            .fields
                            .iter()
                            .all(|f| self.type_is_send_sync(&f.ty, want_send));
                }
                if let Some(en) = self.all_enums.get(n) {
                    return en.variants.iter().all(|v| {
                        v.fields
                            .iter()
                            .all(|f| self.type_is_send_sync(f, want_send))
                    });
                }
                false
            }
            Type::Const(_) => false,
            Type::Error => false,
        }
    }

    /// 已知 trait 名：普通 trait 或泛型 trait 的具体实例名（`Show$i64`）。
    fn trait_name_known(&self, trait_name: &str) -> bool {
        self.trait_names.contains(trait_name)
            || trait_name
                .split_once('$')
                .is_some_and(|(base, _)| self.generic_traits.contains_key(base))
    }

    /// 泛型 trait 具体实例名（实参先按当前 map 代入；与 `request_trait_instance` 同一 mangling）。
    fn trait_instance_spec(
        &self,
        base: &str,
        args: &[Type],
        map: &HashMap<String, Type>,
    ) -> String {
        if args.is_empty() {
            return base.to_string();
        }
        let suffix = args
            .iter()
            .map(|a| mangle_type(&subst_type(a, map)))
            .collect::<Vec<_>>()
            .join("$");
        format!("{base}${suffix}")
    }

    /// 泛型 trait 省略实参时按声明默认值补全（类型形参直接代入；const 默认值经求值后
    /// 以 `Type::Const` 参与；缺省、求值失败或聚合 const 默认 fail-closed）。
    fn trait_default_args(&self, base: &str, map: &HashMap<String, Type>) -> Option<Vec<Type>> {
        let tpl = self.generic_traits.get(base)?;
        let mut args = Vec::new();
        let mut tmap = map.clone();
        let mut cvals: HashMap<String, ConstArgValue> = HashMap::new();
        for p in &tpl.type_params {
            if p.is_const {
                let def = p.default.as_ref()?;
                let kind = const_param_kind(p);
                let v = self
                    .eval_const_expr_hint(def, &cvals, 0, const_kind_float_bits(kind))
                    .ok()?;
                if matches!(v, ConstArgValue::Agg(_)) {
                    return None;
                }
                let e = const_value_to_expr(v, Span::empty(0));
                args.push(Type::Const(Box::new(e)));
                cvals.insert(p.name.clone(), v);
                continue;
            }
            let Some(def) = &p.default_ty else {
                return None;
            };
            let t = subst_type(def, &tmap);
            args.push(t.clone());
            tmap.insert(p.name.clone(), t);
        }
        Some(args)
    }

    /// 泛型 trait 省略实参时的具体实例名（全部形参均可用有效默认值补全时 `Some`）。
    fn trait_default_spec(&self, base: &str, map: &HashMap<String, Type>) -> Option<String> {
        let args = self.trait_default_args(base, map)?;
        Some(self.trait_instance_spec(base, &args, map))
    }

    /// 诊断中的 bound 文本（泛型 trait 显示源码实参，不暴露 mangling）。
    fn bound_display(&self, b: &ast::TraitBound, map: &HashMap<String, Type>) -> String {
        if b.args.is_empty() {
            b.name.clone()
        } else {
            format!(
                "{}<{}>",
                b.name,
                b.args
                    .iter()
                    .map(|a| self.show_type(&subst_type(a, map)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    }

    /// 校验类型参数约束（内建 `Copy`/`Send`/`Sync`、普通 trait 或泛型 trait 实例）；不满足 → `E-TRAIT-BOUND`；
    /// 未知 trait 约束 → `E-UNSUPPORTED`。
    fn check_bounds_map(
        &mut self,
        base: &str,
        tparams: &[ast::TypeParam],
        map: &HashMap<String, Type>,
        span: Span,
    ) -> bool {
        for p in tparams {
            let Some(arg) = map.get(&p.name).cloned() else {
                continue;
            };
            for bound in &p.bounds {
                let bname = bound.name.as_str();
                let ok = match bname {
                    "Copy" if bound.args.is_empty() => self.type_is_copy(&arg),
                    "Send" if bound.args.is_empty() => self.type_is_send_sync(&arg, true),
                    "Sync" if bound.args.is_empty() => self.type_is_send_sync(&arg, false),
                    _ if self.trait_names.contains(bname) && bound.args.is_empty() => {
                        self.type_implements_trait(&arg, bname, 0)
                    }
                    _ if self.generic_traits.contains_key(bname) => {
                        let sub_args: Vec<Type> = if bound.args.is_empty() {
                            match self.trait_default_args(bname, map) {
                                Some(args) => args,
                                None => {
                                    self.err(
                                        codes::UNSUPPORTED,
                                        span,
                                        format!(
                                            "泛型 trait 约束 `{}: {}` 省略实参但无可用默认值（缺省或常量求值失败）",
                                            p.name, bname
                                        ),
                                        "写成 `T: Trait<i64>`，或为 trait 形参补有效默认值",
                                    );
                                    return false;
                                }
                            }
                        } else {
                            bound.args.iter().map(|a| subst_type(a, map)).collect()
                        };
                        match self.request_trait_instance(bname, &sub_args, span) {
                            Some(spec) => self.type_implements_trait(&arg, &spec, 0),
                            None => false,
                        }
                    }
                    other => {
                        self.err(
                            codes::UNSUPPORTED,
                            span,
                            format!(
                                "泛型约束 `{}: {}` 尚未支持（未知 trait、参数个数不匹配或该 trait 不是泛型 trait）",
                                p.name, other
                            ),
                            "使用已声明 trait（泛型 trait 按声明实参）或内建 Copy/Send/Sync",
                        );
                        return false;
                    }
                };
                if !ok {
                    let disp = self.bound_display(bound, map);
                    self.err(
                        codes::TRAIT_BOUND,
                        span,
                        format!(
                            "类型实参 `{}` 不满足约束 `{}: {}`（{base}）",
                            self.show_type(&arg),
                            p.name,
                            disp
                        ),
                        "换一个满足约束的类型实参；内建 Copy/Send/Sync 由类型自动判定，用户 trait 需有对应 impl",
                    );
                    return false;
                }
            }
        }
        true
    }

    /// 2027-01-02 GL-11a：静默判断类型实参是否满足内建约束（用于泛型 impl 候选匹配：
    /// 不满足约束的 impl 只是不适用——跳过，不报 `E-TRAIT-BOUND`；显式实例化泛型 fn/类型
    /// 时仍由 `check_bounds_map` 报错）。
    fn bounds_satisfied(&self, tparams: &[ast::TypeParam], map: &HashMap<String, Type>) -> bool {
        for p in tparams {
            let Some(arg) = map.get(&p.name) else {
                continue;
            };
            for bound in &p.bounds {
                let bname = bound.name.as_str();
                let ok = match bname {
                    "Copy" if bound.args.is_empty() => self.type_is_copy(arg),
                    "Send" if bound.args.is_empty() => self.type_is_send_sync(arg, true),
                    "Sync" if bound.args.is_empty() => self.type_is_send_sync(arg, false),
                    _ => {
                        let spec =
                            if self.generic_traits.contains_key(bname) && bound.args.is_empty() {
                                self.trait_default_spec(bname, map).unwrap_or_default()
                            } else {
                                self.trait_instance_spec(bname, &bound.args, map)
                            };
                        !spec.is_empty()
                            && self.trait_name_known(&spec)
                            && self.type_implements_trait(arg, &spec, 0)
                    }
                };
                if !ok {
                    return false;
                }
            }
        }
        true
    }

    /// 把单态化类型实例名还原成逻辑泛型类型（`Wrap$Leaf` → `Wrap<Leaf>`），供用户 trait bound
    /// 与 impl Self 模式统一匹配；递归处理嵌套实例类型。
    fn normalize_instance_type(&self, ty: &Type, depth: u8) -> Type {
        if depth > 32 {
            return ty.clone();
        }
        match ty {
            Type::Named(n) => {
                if let Some((base, args)) = self.inst_type_sources.get(n) {
                    Type::Generic {
                        name: base.clone(),
                        args: args
                            .iter()
                            .map(|a| self.normalize_instance_type(a, depth + 1))
                            .collect(),
                    }
                } else {
                    ty.clone()
                }
            }
            Type::Generic { name, args } => Type::Generic {
                name: name.clone(),
                args: args
                    .iter()
                    .map(|a| self.normalize_instance_type(a, depth + 1))
                    .collect(),
            },
            Type::Ref { mutable, inner } => Type::Ref {
                mutable: *mutable,
                inner: Box::new(self.normalize_instance_type(inner, depth + 1)),
            },
            Type::Ptr { mutable, inner } => Type::Ptr {
                mutable: *mutable,
                inner: Box::new(self.normalize_instance_type(inner, depth + 1)),
            },
            Type::Cap(inner) => Type::Cap(Box::new(self.normalize_instance_type(inner, depth + 1))),
            Type::Array { elem, len } => Type::Array {
                elem: Box::new(self.normalize_instance_type(elem, depth + 1)),
                len: len.clone(),
            },
            Type::Slice { elem } => Type::Slice {
                elem: Box::new(self.normalize_instance_type(elem, depth + 1)),
            },
            Type::Fn {
                params,
                ret,
                is_unsafe,
            } => Type::Fn {
                params: params
                    .iter()
                    .map(|p| self.normalize_instance_type(p, depth + 1))
                    .collect(),
                ret: Box::new(self.normalize_instance_type(ret, depth + 1)),
                is_unsafe: *is_unsafe,
            },
            Type::DynFn { params, ret } => Type::DynFn {
                params: params
                    .iter()
                    .map(|p| self.normalize_instance_type(p, depth + 1))
                    .collect(),
                ret: Box::new(self.normalize_instance_type(ret, depth + 1)),
            },
            Type::Tuple(items) => Type::Tuple(
                items
                    .iter()
                    .map(|i| self.normalize_instance_type(i, depth + 1))
                    .collect(),
            ),
            _ => ty.clone(),
        }
    }

    /// GL-04b：判断具体类型是否实现某个已声明的非泛型 trait（声明期 AST 求解，fail-closed）。
    ///
    /// 复用 coherence 的 `CoTerm` 统一匹配 impl Self 模式，再递归检查 impl 自身的内建/用户
    /// trait bound；深度上限避免循环 impl 递归。泛型 trait 声明仍不支持。
    fn type_implements_trait(&self, ty: &Type, trait_name: &str, depth: u8) -> bool {
        if depth > 16 || !self.trait_name_known(trait_name) {
            return false;
        }
        let ty = self.normalize_instance_type(ty, 0);
        for imp in &self.trait_impls {
            let Some(base_name) = imp.trait_name.as_deref() else {
                continue;
            };
            let pat = self.co_term(&imp.self_ty, 0, &imp.type_params);
            let actual = self.co_term(&ty, 1, &[]);
            let mut subst: HashMap<(u8, String), CoTerm> = HashMap::new();
            if !self.co_unify(&pat, &actual, &imp.type_params, &[], &mut subst) {
                continue;
            }
            let mut tmap: HashMap<String, Type> = HashMap::new();
            for p in &imp.type_params {
                if p.is_const {
                    continue;
                }
                if let Some(term) = subst.get(&(0, p.name.clone())) {
                    if let Some(t) = self.co_term_to_type(term) {
                        tmap.insert(p.name.clone(), t);
                    }
                }
            }
            let imp_trait =
                if self.generic_traits.contains_key(base_name) && imp.trait_args.is_empty() {
                    match self.trait_default_spec(base_name, &tmap) {
                        Some(spec) => spec,
                        None => continue,
                    }
                } else {
                    self.trait_instance_spec(base_name, &imp.trait_args, &tmap)
                };
            if imp_trait != trait_name {
                continue;
            }
            if self.impl_bounds_hold(&imp.type_params, &subst, depth + 1) {
                return true;
            }
        }
        false
    }

    /// impl 模式变量绑定到具体类型后，检查 impl 声明的全部类型参数约束（const 参数无 bounds）。
    fn impl_bounds_hold(
        &self,
        tparams: &[ast::TypeParam],
        subst: &HashMap<(u8, String), CoTerm>,
        depth: u8,
    ) -> bool {
        let mut tmap: HashMap<String, Type> = HashMap::new();
        for p in tparams {
            if p.is_const {
                continue;
            }
            if let Some(term) = subst.get(&(0, p.name.clone())) {
                if let Some(t) = self.co_term_to_type(term) {
                    tmap.insert(p.name.clone(), t);
                }
            }
        }
        for p in tparams {
            let Some(term) = subst.get(&(0, p.name.clone())) else {
                return false;
            };
            if p.is_const {
                continue;
            }
            let Some(ty) = self.co_term_to_type(term) else {
                return false;
            };
            for b in &p.bounds {
                let bname = b.name.as_str();
                let ok = match bname {
                    "Copy" if b.args.is_empty() => self.type_is_copy(&ty),
                    "Send" if b.args.is_empty() => self.type_is_send_sync(&ty, true),
                    "Sync" if b.args.is_empty() => self.type_is_send_sync(&ty, false),
                    _ => {
                        let spec = if self.generic_traits.contains_key(bname) && b.args.is_empty() {
                            self.trait_default_spec(bname, &tmap).unwrap_or_default()
                        } else {
                            self.trait_instance_spec(bname, &b.args, &tmap)
                        };
                        !spec.is_empty()
                            && self.trait_name_known(&spec)
                            && self.type_implements_trait(&ty, &spec, depth)
                    }
                };
                if !ok {
                    return false;
                }
            }
        }
        true
    }

    // ------------------------------------------------------------ rewrite（类型替换 + GenericPath 改写）
    fn rewrite_fn(&mut self, f: &FnDecl, map: &HashMap<String, Type>, rename: &str) -> FnDecl {
        self.ctx_span = f.span;
        let params: Vec<ast::Param> = f
            .params
            .iter()
            .map(|p| ast::Param {
                name: p.name.clone(),
                ty: self.ty(&p.ty, map),
                span: p.span,
            })
            .collect();
        let ret = f.ret.as_ref().map(|t| self.ty(t, map));
        let saved_locals = std::mem::take(&mut self.infer_locals);
        for p in &params {
            self.infer_locals.insert(p.name.clone(), p.ty.clone());
        }
        if f.receiver.is_some() {
            if let Some(st) = &self.current_self_ty {
                self.infer_locals.insert("self".to_string(), st.clone());
            }
        }
        let saved_ret = self.current_ret_ty.take();
        self.current_ret_ty = ret
            .as_ref()
            .filter(|t| !matches!(t, ast::Type::Never))
            .cloned();
        let body = self.rewrite_block(&f.body, map);
        self.current_ret_ty = saved_ret;
        self.infer_locals = saved_locals;
        FnDecl {
            attrs: f.attrs.clone(),
            type_params: Vec::new(),
            is_const: f.is_const,
            is_unsafe: f.is_unsafe,
            abi: f.abi.clone(),
            name: rename.to_string(),
            receiver: f.receiver,
            params,
            ret,
            body,
            is_decl: f.is_decl,
            span: f.span,
        }
    }

    fn rewrite_block(&mut self, b: &Block, map: &HashMap<String, Type>) -> Block {
        let saved_locals = self.infer_locals.clone();
        let mut stmts = Vec::with_capacity(b.stmts.len());
        for s in &b.stmts {
            let ns = self.rewrite_stmt(s, map);
            self.record_local_type(&ns);
            stmts.push(ns);
        }
        let tail = b.tail.as_ref().map(|e| self.rewrite_expr(e, map));
        self.infer_locals = saved_locals;
        Block {
            stmts,
            tail,
            span: b.span,
        }
    }

    /// 记录局部 `let` 的类型：显式注解优先；否则用轻量表达式推断（无法确定则不记录，fail-closed）。
    fn record_local_type(&mut self, st: &Stmt) {
        let Stmt::Let {
            pat: Pat::Ident { name, .. },
            ty,
            init,
            ..
        } = st
        else {
            return;
        };
        let inferred = ty.clone().or_else(|| {
            init.as_ref()
                .and_then(|e| self.infer_expr_type(e, &HashMap::new()))
        });
        if let Some(t) = inferred {
            // 2027-01-02 GL-11c R12：从构造器推断出的泛型 struct 还是 `Type::Generic`，
            // 必须像显式注解路径一样经 `fix_type` 实例化为 `Named`，否则后续泛型函数调用
            // 无法匹配 trait 约束（如 `BufWriter::new(f)` 不带类型标注传给 `W: Write`）。
            let t = self.fix_type(&t, &HashMap::new());
            self.infer_locals.insert(name.clone(), t);
        } else {
            // 同名遮蔽但新绑定类型未知：清掉旧类型，避免用被遮蔽绑定的类型做推断。
            self.infer_locals.remove(name);
        }
    }

    fn rewrite_stmt(&mut self, st: &Stmt, map: &HashMap<String, Type>) -> Stmt {
        match st {
            Stmt::Let {
                pat,
                ty,
                init,
                span,
            } => {
                let rpat = self.rewrite_pat(pat, map);
                let rty = ty.as_ref().map(|t| self.ty(t, map));
                let saved_expected = self.expected_ty.take();
                if let Some(t) = &rty {
                    self.expected_ty = Some(t.clone());
                }
                let rinit = init.as_ref().map(|e| self.rewrite_expr(e, map));
                self.expected_ty = saved_expected;
                Stmt::Let {
                    pat: rpat,
                    ty: rty,
                    init: rinit,
                    span: *span,
                }
            }
            Stmt::Expr(e) => Stmt::Expr(self.rewrite_expr(e, map)),
            Stmt::Semi(e) => Stmt::Semi(self.rewrite_expr(e, map)),
            Stmt::Assign { place, value, span } => {
                let place_ty = self.infer_expr_type(place, map);
                let rplace = self.rewrite_expr(place, map);
                let rvalue = self.rewrite_expr_expected(value, map, place_ty);
                Stmt::Assign {
                    place: rplace,
                    value: rvalue,
                    span: *span,
                }
            }
            Stmt::AssignOp {
                place,
                op,
                value,
                span,
            } => {
                let place_ty = self.infer_expr_type(place, map);
                let rplace = self.rewrite_expr(place, map);
                let rvalue = self.rewrite_expr_expected(value, map, place_ty);
                Stmt::AssignOp {
                    place: rplace,
                    op: *op,
                    value: rvalue,
                    span: *span,
                }
            }
            Stmt::While { cond, body, span } => Stmt::While {
                cond: self.rewrite_expr(cond, map),
                body: self.rewrite_block(body, map),
                span: *span,
            },
            Stmt::For {
                var,
                start,
                end,
                body,
                span,
            } => Stmt::For {
                var: var.clone(),
                start: self.rewrite_expr(start, map),
                end: self.rewrite_expr(end, map),
                body: self.rewrite_block(body, map),
                span: *span,
            },
            Stmt::ForEach {
                var,
                iter,
                body,
                span,
            } => Stmt::ForEach {
                var: var.clone(),
                iter: self.rewrite_expr(iter, map),
                body: self.rewrite_block(body, map),
                span: *span,
            },
            Stmt::Unsafe { body, span } => Stmt::Unsafe {
                body: self.rewrite_block(body, map),
                span: *span,
            },
            Stmt::Unchecked { body, span } => Stmt::Unchecked {
                body: self.rewrite_block(body, map),
                span: *span,
            },
            Stmt::If {
                cond,
                then,
                otherwise,
                span,
            } => Stmt::If {
                cond: self.rewrite_expr(cond, map),
                then: self.rewrite_block(then, map),
                otherwise: otherwise
                    .as_ref()
                    .map(|s| Box::new(self.rewrite_stmt(s, map))),
                span: *span,
            },
            Stmt::IfLet {
                pat,
                scrutinee,
                guard,
                then,
                otherwise,
                span,
            } => {
                let scrut_ty = self.infer_expr_type(scrutinee, map);
                let pat = self.rewrite_match_pat(pat, map, scrut_ty.as_ref());
                Stmt::IfLet {
                    pat,
                    scrutinee: self.rewrite_expr(scrutinee, map),
                    guard: guard.as_ref().map(|g| self.rewrite_expr(g, map)),
                    then: self.rewrite_block(then, map),
                    otherwise: otherwise
                        .as_ref()
                        .map(|s| Box::new(self.rewrite_stmt(s, map))),
                    span: *span,
                }
            }
            Stmt::LetElse {
                pat,
                init,
                guard,
                else_block,
                span,
            } => {
                let init_ty = self.infer_expr_type(init, map);
                let pat = self.rewrite_match_pat(pat, map, init_ty.as_ref());
                Stmt::LetElse {
                    pat,
                    init: self.rewrite_expr(init, map),
                    guard: guard.as_ref().map(|g| self.rewrite_expr(g, map)),
                    else_block: self.rewrite_block(else_block, map),
                    span: *span,
                }
            }
            Stmt::Loop { body, span } => Stmt::Loop {
                body: self.rewrite_block(body, map),
                span: *span,
            },
            Stmt::Break(s) => Stmt::Break(*s),
            Stmt::Continue(s) => Stmt::Continue(*s),
            Stmt::Return { value, span } => {
                let ret = self.current_ret_ty.clone();
                let rvalue = value
                    .as_ref()
                    .map(|e| self.rewrite_expr_expected(e, map, ret));
                Stmt::Return {
                    value: rvalue,
                    span: *span,
                }
            }
            Stmt::Error => Stmt::Error,
        }
    }

    fn rewrite_pat(&mut self, p: &Pat, _map: &HashMap<String, Type>) -> Pat {
        match p {
            Pat::Ident { name, mutable } => Pat::Ident {
                name: name.clone(),
                mutable: *mutable,
            },
            Pat::Wild => Pat::Wild,
            Pat::Tuple { elems, span } => Pat::Tuple {
                elems: elems.iter().map(|e| self.rewrite_pat(e, _map)).collect(),
                span: *span,
            },
            Pat::Box { inner, span } => Pat::Box {
                inner: Box::new(self.rewrite_pat(inner, _map)),
                span: *span,
            },
            Pat::Struct {
                name,
                tuple,
                elems,
                span,
            } => Pat::Struct {
                name: name.clone(),
                tuple: *tuple,
                elems: elems.iter().map(|e| self.rewrite_pat(e, _map)).collect(),
                span: *span,
            },
            Pat::Field { name, pat, span } => Pat::Field {
                name: name.clone(),
                pat: Box::new(self.rewrite_pat(pat, _map)),
                span: *span,
            },
            Pat::Error => Pat::Error,
        }
    }

    fn rewrite_match_pat(
        &mut self,
        p: &MatchPat,
        map: &HashMap<String, Type>,
        scrut_ty: Option<&Type>,
    ) -> MatchPat {
        match p {
            MatchPat::GenericVariant {
                name,
                type_args,
                variant,
                bindings,
                span,
            } => {
                let args: Vec<Type> = type_args.iter().map(|a| self.ty(a, map)).collect();
                if !self.generic_enums.contains_key(name) {
                    self.err(
                        codes::UNSUPPORTED,
                        *span,
                        format!("`{name}::<...>::{variant}`：`{name}` 不是泛型枚举"),
                        "显式泛型实参用于泛型枚举变体：`Enum::<T>::Variant`",
                    );
                    return MatchPat::Error;
                }
                match self.request_type_instance(name, &args, *span) {
                    Some(spec) => MatchPat::Variant {
                        path: vec![spec, variant.clone()],
                        bindings: bindings.clone(),
                        span: *span,
                    },
                    None => MatchPat::Error,
                }
            }
            // GL-11a（2027-01-01）：裸泛型枚举/结构体路径用默认值实例化（`Opt::Some(x)` → `Opt$i64::Some(x)`；
            // `Arr::Data(d)` → `Arr$k2::Data(d)`）；无默认值时给明确缺实参诊断（不落到未知类型）。
            MatchPat::Variant {
                path,
                bindings,
                span,
            } => {
                // 2027-01-02 GL-04b：裸泛型枚举变体模式可由 scrutinee 的具体实例类型反推泛型实参
                // （`match a { Arr::Data(d) => .. }`，`a: Arr<3>`）；无法反推才走默认值/缺实参诊断。
                if path.len() == 2 && self.generic_enums.contains_key(&path[0]) {
                    if let Some(ty) = scrut_ty {
                        let mut eff = self.normalize_instance_type(ty, 0);
                        while let Type::Ref { inner, .. } = eff {
                            eff = *inner;
                        }
                        let derived = match &eff {
                            Type::Named(n) => self.inst_type_sources.get(n).cloned(),
                            Type::Generic { name, args } => Some((name.clone(), args.clone())),
                            _ => None,
                        };
                        if let Some((base, args)) = derived {
                            if base == path[0] {
                                if let Some(spec) =
                                    self.request_type_instance(&path[0], &args, *span)
                                {
                                    return MatchPat::Variant {
                                        path: vec![spec, path[1].clone()],
                                        bindings: bindings.clone(),
                                        span: *span,
                                    };
                                }
                            }
                        }
                    }
                }
                MatchPat::Variant {
                    path: self.rewrite_bare_generic_path(path, *span),
                    bindings: bindings.clone(),
                    span: *span,
                }
            }
            other => other.clone(),
        }
    }

    /// 在类型 AST 中替换 const 形参（数组长度/Const 实参等），供轻量结果推断使用
    /// （不实例化类型、不改 cur_consts）。
    fn subst_type_consts(&self, t: &Type, consts: &HashMap<String, ConstArgValue>) -> Type {
        match t {
            Type::Array { elem, len } => Type::Array {
                elem: Box::new(self.subst_type_consts(elem, consts)),
                len: Box::new(subst_const_expr(len, consts)),
            },
            Type::Const(e) => Type::Const(Box::new(subst_const_expr(e, consts))),
            // const 形参写在泛型实参位置（`Trait<N>`/`Buf<N>`）时 parser 按类型名记为 Named；
            // 已知 const 绑定时还原为具体常量实参（供泛型 trait/impl 实参代入）。
            Type::Named(n) => match consts.get(n) {
                Some(v) => Type::Const(Box::new(const_value_to_expr(*v, Span::empty(0)))),
                None => t.clone(),
            },
            Type::Generic { name, args } => Type::Generic {
                name: name.clone(),
                args: args
                    .iter()
                    .map(|a| self.subst_type_consts(a, consts))
                    .collect(),
            },
            Type::Ref { mutable, inner } => Type::Ref {
                mutable: *mutable,
                inner: Box::new(self.subst_type_consts(inner, consts)),
            },
            Type::Ptr { mutable, inner } => Type::Ptr {
                mutable: *mutable,
                inner: Box::new(self.subst_type_consts(inner, consts)),
            },
            Type::Cap(inner) => Type::Cap(Box::new(self.subst_type_consts(inner, consts))),
            Type::Slice { elem } => Type::Slice {
                elem: Box::new(self.subst_type_consts(elem, consts)),
            },
            Type::Fn {
                params,
                ret,
                is_unsafe,
            } => Type::Fn {
                params: params
                    .iter()
                    .map(|p| self.subst_type_consts(p, consts))
                    .collect(),
                ret: Box::new(self.subst_type_consts(ret, consts)),
                is_unsafe: *is_unsafe,
            },
            Type::DynFn { params, ret } => Type::DynFn {
                params: params
                    .iter()
                    .map(|p| self.subst_type_consts(p, consts))
                    .collect(),
                ret: Box::new(self.subst_type_consts(ret, consts)),
            },
            Type::Dyn {
                trait_name,
                trait_args,
            } => Type::Dyn {
                trait_name: trait_name.clone(),
                trait_args: trait_args
                    .iter()
                    .map(|a| self.subst_type_consts(a, consts))
                    .collect(),
            },
            Type::Tuple(items) => Type::Tuple(
                items
                    .iter()
                    .map(|i| self.subst_type_consts(i, consts))
                    .collect(),
            ),
            _ => t.clone(),
        }
    }

    /// 关联函数调用显式/推断实参下的返回类型（供链式接收者推断；`&self`，不产生诊断）。
    /// 支持显式 impl 类型/const 实参与方法级显式或按实参推断的方法类型实参。
    fn infer_generic_assoc_fn_result(
        &self,
        name: &str,
        type_args: &[Type],
        method: &str,
        method_type_args: &[Type],
        args: &[Expr],
        map: &HashMap<String, Type>,
    ) -> Option<Type> {
        for imp in &self.all_inherent_impls {
            if imp.trait_name.is_some() {
                continue;
            }
            let root_matches = match &imp.self_ty {
                Type::Generic { name: n, .. } => n == name && !imp.type_params.is_empty(),
                Type::Named(n) => n == name && imp.type_params.is_empty(),
                _ => false,
            };
            if !root_matches {
                continue;
            }
            let Some(m) = imp
                .methods
                .iter()
                .find(|m| m.name == method && m.receiver.is_none() && !m.type_params.is_empty())
            else {
                continue;
            };
            if imp.type_params.len() != type_args.len() {
                continue;
            }
            let conv_impl: Vec<Type> = type_args
                .iter()
                .map(|a| {
                    let t = subst_type(a, map);
                    self.subst_type_consts(&t, &self.cur_consts)
                })
                .collect();
            let mut impl_map: HashMap<String, Type> = HashMap::new();
            for (p, a) in imp.type_params.iter().zip(conv_impl.iter()) {
                if !p.is_const {
                    impl_map.insert(p.name.clone(), a.clone());
                }
            }
            let (_, impl_consts, _) = self.type_consts(&imp.type_params, &conv_impl);
            if imp
                .type_params
                .iter()
                .any(|p| p.is_const && !impl_consts.contains_key(&p.name))
            {
                continue;
            }
            let patterns: Vec<Type> = m
                .params
                .iter()
                .map(|p| self.subst_type_consts(&subst_type(&p.ty, &impl_map), &impl_consts))
                .collect();
            let conv_method: Vec<Type> = if !method_type_args.is_empty() {
                if method_type_args.len() != m.type_params.len() {
                    continue;
                }
                method_type_args
                    .iter()
                    .map(|a| {
                        let t = subst_type(a, map);
                        self.subst_type_consts(&t, &self.cur_consts)
                    })
                    .collect()
            } else {
                if m.type_params.iter().any(|p| p.is_const) {
                    continue;
                }
                let mut inferred =
                    self.infer_type_args_from_field_values(&m.type_params, &patterns, args, map);
                self.fill_inferred_type_defaults(&m.type_params, &mut inferred);
                self.inferred_prefix_args(&m.type_params, &inferred)?
            };
            let (_, method_consts, _) = self.type_consts(&m.type_params, &conv_method);
            if m.type_params
                .iter()
                .any(|p| p.is_const && !method_consts.contains_key(&p.name))
            {
                continue;
            }
            let mut full_map = impl_map;
            for (p, a) in m.type_params.iter().zip(conv_method.iter()) {
                if !p.is_const {
                    full_map.insert(p.name.clone(), a.clone());
                }
            }
            let mut cvals = impl_consts;
            cvals.extend(method_consts);
            return Some(match &m.ret {
                Some(t) => {
                    let t = subst_type(&subst_type(t, &full_map), map);
                    self.subst_type_consts(&t, &cvals)
                }
                None => Type::Tuple(Vec::new()),
            });
        }
        None
    }

    /// 轻量表达式类型推断（仅用于隐式泛型实参推断）：字面量后缀、已注解/已推断局部、
    /// 强制转换、引用/解引用、非泛型 struct/enum 构造、元组与布局内建。
    fn infer_expr_type(&self, e: &Expr, map: &HashMap<String, Type>) -> Option<Type> {
        match e {
            Expr::Paren(inner) => self.infer_expr_type(inner, map),
            Expr::Int { suffix, .. } => {
                let s = suffix.as_deref()?;
                Some(Type::Scalar(ast::ScalarTy::from_keyword(s)?))
            }
            Expr::Float { suffix, .. } => {
                let s = suffix.as_deref().unwrap_or("f64");
                Some(Type::Scalar(ast::ScalarTy::from_keyword(s)?))
            }
            Expr::Bool(..) => Some(Type::Scalar(ast::ScalarTy::Bool)),
            Expr::Char(..) => Some(Type::Scalar(ast::ScalarTy::Char)),
            Expr::Path(n, _) => self
                .infer_locals
                .get(n)
                .cloned()
                .or_else(|| self.const_types.get(n).map(|t| subst_type(t, map))),
            Expr::Cast { ty, .. } => Some(subst_type(ty, map)),
            Expr::Unary {
                op: ast::UnOp::Ref,
                expr,
                ..
            } => Some(Type::Ref {
                mutable: false,
                inner: Box::new(self.infer_expr_type(expr, map)?),
            }),
            Expr::Unary {
                op: ast::UnOp::RefMut,
                expr,
                ..
            } => Some(Type::Ref {
                mutable: true,
                inner: Box::new(self.infer_expr_type(expr, map)?),
            }),
            Expr::Unary {
                op: ast::UnOp::Deref,
                expr,
                ..
            } => match self.infer_expr_type(expr, map)? {
                Type::Ref { inner, .. } | Type::Ptr { inner, .. } => Some(*inner),
                _ => None,
            },
            Expr::Call { callee, args, .. } => match callee.as_ref() {
                Expr::Path(n, _) => {
                    if let Some(st) = self.all_structs.get(n) {
                        if st.type_params.is_empty() {
                            return Some(Type::Named(n.clone()));
                        }
                    }
                    if let Some(f) = self.plain_fns.get(n) {
                        if f.type_params.is_empty() {
                            return Some(match &f.ret {
                                Some(t) => subst_type(t, map),
                                None => Type::Tuple(Vec::new()),
                            });
                        }
                    }
                    if let Some(tpl) = self.generics.get(n).copied() {
                        let fields: Vec<Type> = tpl.params.iter().map(|p| p.ty.clone()).collect();
                        let mut inferred = self.infer_type_args_from_field_values(
                            &tpl.type_params,
                            &fields,
                            args,
                            map,
                        );
                        self.fill_inferred_type_defaults(&tpl.type_params, &mut inferred);
                        let tmap = self.inferred_type_args_map(&tpl.type_params, &inferred)?;
                        return Some(match &tpl.ret {
                            Some(t) => subst_type(&subst_type(t, &tmap), map),
                            None => Type::Tuple(Vec::new()),
                        });
                    }
                    if let Some(st) = self.generic_structs.get(n).copied() {
                        let fields: Vec<Type> = st.fields.iter().map(|f| f.ty.clone()).collect();
                        let mut inferred = self.infer_type_args_from_field_values(
                            &st.type_params,
                            &fields,
                            args,
                            map,
                        );
                        self.fill_inferred_type_defaults(&st.type_params, &mut inferred);
                        let tmap = self.inferred_type_args_map(&st.type_params, &inferred)?;
                        let tys: Vec<Type> = st
                            .type_params
                            .iter()
                            .map(|p| tmap.get(&p.name).cloned())
                            .collect::<Option<Vec<_>>>()?;
                        return Some(Type::Generic {
                            name: n.clone(),
                            args: tys,
                        });
                    }
                    // 2027-01-02 GL-11c R12：内置 Region 构造器的返回类型（mono 不含
                    // 标准库 builtin 签名表；泛型 `A: Allocator` 需要从 `&mut Region` 推断 A）。
                    if n == "region_new" {
                        return Some(Type::Named("Region".to_string()));
                    }
                    if n == "stdout" || n == "stderr" || n == "stdin" {
                        return Some(Type::Scalar(ast::ScalarTy::I64));
                    }
                    if n == "layout_new" {
                        return Some(Type::Named("Layout".to_string()));
                    }
                    if n == "layout_try_new" {
                        return Some(Type::Generic {
                            name: "Result".to_string(),
                            args: vec![
                                Type::Named("Layout".to_string()),
                                Type::Named("AllocError".to_string()),
                            ],
                        });
                    }
                    None
                }
                Expr::Variant { path, .. } if path.len() == 2 => {
                    if let Some(en) = self.all_enums.get(&path[0]) {
                        if en.type_params.is_empty() {
                            return Some(Type::Named(path[0].clone()));
                        }
                        if let Some(gen) = self.generic_enums.get(&path[0]).copied() {
                            if let Some(v) = gen.variants.iter().find(|v| v.name == path[1]) {
                                let mut inferred = self.infer_type_args_from_field_values(
                                    &gen.type_params,
                                    &v.fields,
                                    args,
                                    map,
                                );
                                self.fill_inferred_type_defaults(&gen.type_params, &mut inferred);
                                let tmap =
                                    self.inferred_type_args_map(&gen.type_params, &inferred)?;
                                let tys: Vec<Type> = gen
                                    .type_params
                                    .iter()
                                    .map(|p| tmap.get(&p.name).cloned())
                                    .collect::<Option<Vec<_>>>()?;
                                return Some(Type::Generic {
                                    name: path[0].clone(),
                                    args: tys,
                                });
                            }
                        }
                        return None;
                    }
                    if let Some((tparams, params, ret)) =
                        self.generic_assoc_signature(&path[0], &path[1])
                    {
                        let mut inferred =
                            self.infer_type_args_from_field_values(&tparams, &params, args, map);
                        self.fill_inferred_type_defaults(&tparams, &mut inferred);
                        let tmap = self.inferred_type_args_map(&tparams, &inferred)?;
                        return Some(match ret {
                            Some(t) => subst_type(&subst_type(&t, &tmap), map),
                            None => Type::Tuple(Vec::new()),
                        });
                    }
                    // 2027-01-02 GL-11c R12：`rewrite_expr` 已把 `BufWriter::new` 改写为
                    // `BufWriter$<实参>::new`；实例化名不在 generic_impls 里，需经
                    // inst_type_sources 还原基础泛型并代入返回类型（否则局部变量类型丢失，
                    // 后续泛型函数无法从构造器返回值推断 W）。
                    if let Some((base, impl_args)) = self.inst_type_sources.get(&path[0]) {
                        if let Some((tparams, _params, ret)) =
                            self.generic_assoc_signature(base, &path[1])
                        {
                            if tparams.len() == impl_args.len()
                                && tparams.iter().all(|p| !p.is_const)
                            {
                                let mut tmap: HashMap<String, Type> = HashMap::new();
                                for (p, a) in tparams.iter().zip(impl_args.iter()) {
                                    tmap.insert(p.name.clone(), a.clone());
                                }
                                return Some(match ret {
                                    Some(t) => subst_type(&subst_type(&t, &tmap), map),
                                    None => Type::Tuple(Vec::new()),
                                });
                            }
                        }
                    }
                    None
                }
                Expr::GenericPath {
                    name,
                    type_args,
                    rest,
                    method_type_args,
                    ..
                } => {
                    if rest.is_empty() && self.generic_structs.contains_key(name) {
                        return Some(Type::Generic {
                            name: name.clone(),
                            args: type_args
                                .iter()
                                .map(|a| {
                                    let t = subst_type(a, map);
                                    self.subst_type_consts(&t, &self.cur_consts)
                                })
                                .collect(),
                        });
                    }
                    if rest.len() == 1 && self.generic_enums.contains_key(name) {
                        return Some(Type::Generic {
                            name: name.clone(),
                            args: type_args
                                .iter()
                                .map(|a| {
                                    let t = subst_type(a, map);
                                    self.subst_type_consts(&t, &self.cur_consts)
                                })
                                .collect(),
                        });
                    }
                    if rest.len() == 1 {
                        if let Some(t) = self.infer_generic_assoc_fn_result(
                            name,
                            type_args,
                            &rest[0],
                            method_type_args,
                            args,
                            map,
                        ) {
                            return Some(t);
                        }
                    }
                    if rest.is_empty() {
                        if let Some(tpl) = self.generics.get(name).copied() {
                            if tpl.type_params.len() != type_args.len() {
                                return None;
                            }
                            let conv: Vec<Type> = type_args
                                .iter()
                                .map(|a| {
                                    let t = subst_type(a, map);
                                    self.subst_type_consts(&t, &self.cur_consts)
                                })
                                .collect();
                            let mut tmap: HashMap<String, Type> = HashMap::new();
                            for (p, a) in tpl.type_params.iter().zip(conv.iter()) {
                                if !p.is_const {
                                    tmap.insert(p.name.clone(), a.clone());
                                }
                            }
                            let (_, cvals, _) = self.type_consts(&tpl.type_params, &conv);
                            if tpl
                                .type_params
                                .iter()
                                .any(|p| p.is_const && !cvals.contains_key(&p.name))
                            {
                                return None;
                            }
                            return Some(match &tpl.ret {
                                Some(t) => {
                                    let t = subst_type(&subst_type(t, &tmap), map);
                                    self.subst_type_consts(&t, &cvals)
                                }
                                None => Type::Tuple(Vec::new()),
                            });
                        }
                    }
                    if rest.len() == 1 {
                        if let Some((tparams, _params, ret)) =
                            self.generic_assoc_signature(name, &rest[0])
                        {
                            if tparams.len() != type_args.len() {
                                return None;
                            }
                            let conv: Vec<Type> = type_args
                                .iter()
                                .map(|a| {
                                    let t = subst_type(a, map);
                                    self.subst_type_consts(&t, &self.cur_consts)
                                })
                                .collect();
                            let mut tmap: HashMap<String, Type> = HashMap::new();
                            for (p, a) in tparams.iter().zip(conv.iter()) {
                                if !p.is_const {
                                    tmap.insert(p.name.clone(), a.clone());
                                }
                            }
                            let (_, cvals, _) = self.type_consts(&tparams, &conv);
                            if tparams
                                .iter()
                                .any(|p| p.is_const && !cvals.contains_key(&p.name))
                            {
                                return None;
                            }
                            return Some(match ret {
                                Some(t) => {
                                    let t = subst_type(&subst_type(&t, &tmap), map);
                                    self.subst_type_consts(&t, &cvals)
                                }
                                None => Type::Tuple(Vec::new()),
                            });
                        }
                    }
                    None
                }
                Expr::Variant { path, .. } if path.len() == 3 && path[0] == "std" => {
                    match (path[1].as_str(), path[2].as_str()) {
                        ("alloc", "region_new") => Some(Type::Named("Region".to_string())),
                        ("alloc", "layout_new") => Some(Type::Named("Layout".to_string())),
                        ("alloc", "layout_try_new") => Some(Type::Generic {
                            name: "Result".to_string(),
                            args: vec![
                                Type::Named("Layout".to_string()),
                                Type::Named("AllocError".to_string()),
                            ],
                        }),
                        ("io", "stdout") | ("io", "stderr") | ("io", "stdin") => {
                            Some(Type::Scalar(ast::ScalarTy::I64))
                        }
                        _ => None,
                    }
                }
                _ => None,
            },
            Expr::Variant { path, .. } if path.len() >= 2 => {
                let en = self.all_enums.get(&path[0])?;
                if en.type_params.is_empty() {
                    Some(Type::Named(path[0].clone()))
                } else {
                    None
                }
            }
            Expr::MethodCall {
                recv,
                method,
                type_args,
                args,
                ..
            } => {
                let recv_ty = self.infer_expr_type(recv, map)?;
                let mut eff = self.normalize_instance_type(&recv_ty, 0);
                while let Type::Ref { inner, .. } = eff {
                    eff = *inner;
                }
                let (root, recv_args) = match &eff {
                    Type::Named(n) => (n.clone(), None),
                    Type::Generic { name, args } => (name.clone(), Some(args.clone())),
                    _ => return None,
                };
                for &imp in &self.all_inherent_impls {
                    let impl_map: HashMap<String, Type> = if imp.type_params.is_empty() {
                        if !matches!(&imp.self_ty, Type::Named(n) if *n == root) {
                            continue;
                        }
                        HashMap::new()
                    } else {
                        let Some(rargs) = &recv_args else {
                            continue;
                        };
                        let Type::Generic { name, .. } = &imp.self_ty else {
                            continue;
                        };
                        if *name != root {
                            continue;
                        }
                        let base_tparams = if let Some(st) = self.generic_structs.get(&root) {
                            st.type_params.clone()
                        } else if let Some(en) = self.generic_enums.get(&root) {
                            en.type_params.clone()
                        } else {
                            continue;
                        };
                        let Some((imap, _)) = self.match_impl_pattern(imp, &base_tparams, rargs)
                        else {
                            continue;
                        };
                        imap
                    };
                    if !self.bounds_satisfied(&imp.type_params, &impl_map) {
                        continue;
                    }
                    let Some(m) = imp
                        .methods
                        .iter()
                        .find(|m| m.name == *method && m.receiver.is_some())
                    else {
                        continue;
                    };
                    if m.type_params.is_empty() {
                        return Some(match &m.ret {
                            Some(t) => subst_type(&subst_type(t, &impl_map), map),
                            None => Type::Tuple(Vec::new()),
                        });
                    }
                    let mtparams = &m.type_params;
                    if !type_args.is_empty() && type_args.len() != mtparams.len() {
                        return None;
                    }
                    let mut type_map = impl_map.clone();
                    let mut cvals: HashMap<String, ConstArgValue> = HashMap::new();
                    let inferred: Option<Vec<Option<Type>>> = if type_args.is_empty() {
                        let mut inf: Vec<Option<Type>> = vec![None; mtparams.len()];
                        for (i, p) in m.params.iter().enumerate() {
                            if i >= args.len() {
                                break;
                            }
                            if let Some(aty) = self.infer_expr_type(&args[i], map) {
                                let aty = subst_type(&aty, map);
                                let pty = subst_type(&p.ty, &impl_map);
                                self.infer_type_params_from_type(&pty, &aty, mtparams, &mut inf);
                            }
                        }
                        self.fill_inferred_type_defaults(mtparams, &mut inf);
                        Some(inf)
                    } else {
                        None
                    };
                    for (idx, p) in mtparams.iter().enumerate() {
                        if p.is_const {
                            let expr = if let Some(ta) = type_args.get(idx) {
                                match ta {
                                    Type::Const(e) => Some((**e).clone()),
                                    Type::Named(n) => Some(Expr::Path(n.clone(), Span::empty(0))),
                                    _ => None,
                                }
                            } else {
                                p.default.clone()
                            };
                            let expr = expr?;
                            let hint = const_kind_float_bits(const_param_kind(p));
                            let v = self.eval_const_expr_hint(&expr, &cvals, 0, hint).ok()?;
                            cvals.insert(p.name.clone(), v);
                        } else if let Some(ta) = type_args.get(idx) {
                            type_map.insert(p.name.clone(), subst_type(ta, map));
                        } else {
                            let a = inferred.as_ref()?.get(idx)?.clone()?;
                            type_map.insert(p.name.clone(), a);
                        }
                    }
                    let ret = match &m.ret {
                        Some(t) => subst_type(t, &type_map),
                        None => Type::Tuple(Vec::new()),
                    };
                    return Some(self.subst_type_consts(&ret, &cvals));
                }
                None
            }
            Expr::Field { base, name, .. } => {
                let base_ty = self.infer_expr_type(base, map)?;
                let mut ty = self.normalize_instance_type(&base_ty, 0);
                while let Type::Ref { inner, .. } = ty {
                    ty = *inner;
                }
                match ty {
                    Type::Named(n) => {
                        let st = self.all_structs.get(&n)?;
                        let f = st.fields.iter().find(|f| f.name == *name)?;
                        Some(subst_type(&f.ty, map))
                    }
                    Type::Generic { name: gname, args } => {
                        if gname == "Box" {
                            return args.first().cloned();
                        }
                        let st = self.generic_structs.get(&gname)?;
                        let tmap: HashMap<String, Type> = st
                            .type_params
                            .iter()
                            .zip(args.iter())
                            .filter(|(p, _)| !p.is_const)
                            .map(|(p, a)| (p.name.clone(), subst_type(a, map)))
                            .collect();
                        let f = st.fields.iter().find(|f| f.name == *name)?;
                        Some(subst_type(&f.ty, &tmap))
                    }
                    Type::Tuple(items) => name
                        .parse::<usize>()
                        .ok()
                        .and_then(|idx| items.get(idx).cloned()),
                    _ => None,
                }
            }
            Expr::Index { base, .. } => {
                let base_ty = self.infer_expr_type(base, map)?;
                let mut ty = self.normalize_instance_type(&base_ty, 0);
                while let Type::Ref { inner, .. } = ty {
                    ty = *inner;
                }
                match ty {
                    Type::Array { elem, .. } => Some(*elem),
                    Type::Slice { elem } => Some(*elem),
                    Type::Generic { name, args } if name == "Vec" => args.first().cloned(),
                    _ => None,
                }
            }
            Expr::Tuple { elems, .. } => {
                let mut tys = Vec::with_capacity(elems.len());
                for e in elems {
                    tys.push(self.infer_expr_type(e, map)?);
                }
                Some(Type::Tuple(tys))
            }
            Expr::Layout { .. } => Some(Type::Scalar(ast::ScalarTy::Usize)),
            _ => None,
        }
    }

    /// GL-04b：裸泛型函数调用 `f(...)` 的类型实参推断（v1 顶层类型形参位置）。
    ///
    /// 从参数表达式的轻量类型（字面量后缀、已注解局部、构造/转换等）解出对应类型形参；
    /// const 参数仍需默认值或显式 turbofish。无法确定/非连续缺省时明确报错，不猜测。
    fn implicit_generic_fn_call(
        &mut self,
        name: &str,
        span: Span,
        args: &[Expr],
        map: &HashMap<String, Type>,
        expected: Option<&Type>,
    ) -> Option<String> {
        let tpl = self.generics.get(name).copied()?;
        let tparams = tpl.type_params.clone();
        let mut inferred: Vec<Option<Type>> = vec![None; tparams.len()];
        for (i, param) in tpl.params.iter().enumerate() {
            if i >= args.len() {
                break;
            }
            if let Some(ty) = self.infer_expr_type(&args[i], map) {
                let ty = subst_type(&ty, map);
                self.infer_type_params_from_type(&param.ty, &ty, &tparams, &mut inferred);
            }
        }
        if let (Some(exp), Some(ret)) = (expected, &tpl.ret) {
            self.infer_type_params_from_type(ret, exp, &tparams, &mut inferred);
        }
        self.fill_inferred_type_defaults(&tparams, &mut inferred);
        let explicit = self.infer_type_args_prefix("函数", name, span, &tparams, &inferred)?;
        self.request_instance(name, &explicit, span)
    }

    /// 把已推断出的类型形参集合整理成可交给 `bind_args` 的显式前缀：
    /// 只允许连续前缀已推断/剩余参数全有默认值；const 参数不参与表达式推断。
    fn infer_type_args_prefix(
        &mut self,
        kind: &str,
        name: &str,
        span: Span,
        tparams: &[ast::TypeParam],
        inferred: &[Option<Type>],
    ) -> Option<Vec<Type>> {
        let mut explicit: Vec<Type> = Vec::new();
        let mut missing: Vec<String> = Vec::new();
        let mut unresolved: Option<String> = None;
        for (idx, p) in tparams.iter().enumerate() {
            if let Some(t) = &inferred[idx] {
                if let Some(prev) = unresolved.take() {
                    self.err(
                        codes::TYPE_MISMATCH,
                        span,
                        format!(
                            "泛型{kind} `{name}` 的隐式实参推断不完整：`{prev}` 无法从实参类型确定，但后续参数 `{}` 已推断",
                            p.name
                        ),
                        "给对应实参标注明确类型，或写显式泛型实参（turbofish）",
                    );
                    return None;
                }
                explicit.push(t.clone());
            } else {
                let has_default = if p.is_const {
                    p.default.is_some()
                } else {
                    p.default_ty.is_some()
                };
                if !has_default {
                    missing.push(p.name.clone());
                }
                if unresolved.is_none() {
                    unresolved = Some(p.name.clone());
                }
            }
        }
        if !missing.is_empty() {
            self.err(
                codes::TYPE_MISMATCH,
                span,
                format!(
                    "无法推断泛型{kind} `{name}` 的泛型实参（`{}` 无法由实参类型确定）；请写显式泛型实参（turbofish）或给实参标注类型",
                    missing.join("`/`")
                ),
                "给实参标注明确类型，或写显式泛型实参（turbofish）",
            );
            return None;
        }
        Some(explicit)
    }

    /// 从构造器/变体载荷实参的轻量类型推断顶层类型形参（只看字段类型恰为 `T` 的位置）。
    fn infer_type_args_from_field_values(
        &self,
        tparams: &[ast::TypeParam],
        fields: &[Type],
        args: &[Expr],
        map: &HashMap<String, Type>,
    ) -> Vec<Option<Type>> {
        let mut inferred: Vec<Option<Type>> = vec![None; tparams.len()];
        for (i, fty) in fields.iter().enumerate() {
            if i >= args.len() {
                break;
            }
            if let Some(ty) = self.infer_expr_type(&args[i], map) {
                let ty = subst_type(&ty, map);
                self.infer_type_params_from_type(fty, &ty, tparams, &mut inferred);
            }
        }
        inferred
    }

    /// 从 `let` 注解等期望类型补全泛型构造/变体的类型与 const 形参：
    /// 仅当期望类型归一化后正好是 `root<...>` 且实参个数与声明一致时生效，不做猜测。
    fn infer_type_args_from_expected(
        &self,
        expected: Option<&Type>,
        root: &str,
        tparams: &[ast::TypeParam],
        inferred: &mut [Option<Type>],
    ) {
        let Some(exp) = expected else {
            return;
        };
        let norm = self.normalize_instance_type(exp, 0);
        let Type::Generic { name, args } = norm else {
            return;
        };
        if name != root || args.len() != tparams.len() {
            return;
        }
        for (i, _) in tparams.iter().enumerate() {
            if inferred[i].is_none() {
                inferred[i] = Some(args[i].clone());
            }
        }
    }

    /// 轻量推断结果 → 类型实参表；任一形参（含 const）未解出时 fail-closed 返回 None。
    fn inferred_type_args_map(
        &self,
        tparams: &[ast::TypeParam],
        inferred: &[Option<Type>],
    ) -> Option<HashMap<String, Type>> {
        let mut map: HashMap<String, Type> = HashMap::new();
        for (p, a) in tparams.iter().zip(inferred.iter()) {
            let a = a.clone()?;
            if p.is_const {
                return None;
            }
            map.insert(p.name.clone(), a);
        }
        Some(map)
    }

    /// 轻量推断结果 → 可交给 `bind_args` 的显式前缀（尾部缺失形参须有默认值；
    /// 缺失后若再出现已推断形参则为位置缺口，返回 None）。
    fn inferred_prefix_args(
        &self,
        tparams: &[ast::TypeParam],
        inferred: &[Option<Type>],
    ) -> Option<Vec<Type>> {
        let mut out = Vec::new();
        let mut missing = false;
        for (idx, p) in tparams.iter().enumerate() {
            match inferred.get(idx).and_then(|x| x.as_ref()) {
                Some(t) => {
                    if missing {
                        return None;
                    }
                    out.push(t.clone());
                }
                None => {
                    let has_default = if p.is_const {
                        p.default.is_some()
                    } else {
                        p.default_ty.is_some()
                    };
                    if !has_default {
                        return None;
                    }
                    missing = true;
                }
            }
        }
        Some(out)
    }

    /// 把声明类型模式（`&mut Vec<T>`、`(T, U)`、`[T; N]`、`Pair<T, u8>` 等）与实际
    /// 推断出的类型统一，绑定仍未知的顶层类型形参；已绑定的形参保留首次结果，冲突交给
    /// 后续既有类型检查拒绝。
    fn infer_type_params_from_type(
        &self,
        pattern: &Type,
        actual: &Type,
        tparams: &[ast::TypeParam],
        inferred: &mut [Option<Type>],
    ) {
        let actual = self.normalize_instance_type(actual, 0);
        match pattern {
            Type::Named(n) => {
                if let Some(idx) = tparams.iter().position(|p| !p.is_const && p.name == *n) {
                    if inferred[idx].is_none() {
                        inferred[idx] = Some(actual);
                    }
                }
            }
            Type::Ref { mutable, inner } => {
                if let Type::Ref {
                    mutable: actual_mut,
                    inner: actual_inner,
                } = &actual
                {
                    if mutable == actual_mut {
                        self.infer_type_params_from_type(inner, actual_inner, tparams, inferred);
                    }
                }
            }
            Type::Ptr { mutable, inner } => {
                if let Type::Ptr {
                    mutable: actual_mut,
                    inner: actual_inner,
                } = &actual
                {
                    if mutable == actual_mut {
                        self.infer_type_params_from_type(inner, actual_inner, tparams, inferred);
                    }
                }
            }
            Type::Cap(inner) => {
                if let Type::Cap(actual_inner) = &actual {
                    self.infer_type_params_from_type(inner, actual_inner, tparams, inferred);
                }
            }
            Type::Array { elem, .. } => {
                if let Type::Array {
                    elem: actual_elem, ..
                } = &actual
                {
                    self.infer_type_params_from_type(elem, actual_elem, tparams, inferred);
                }
            }
            Type::Slice { elem } => {
                if let Type::Slice { elem: actual_elem } = &actual {
                    self.infer_type_params_from_type(elem, actual_elem, tparams, inferred);
                }
            }
            Type::Generic { name, args } => {
                if let Type::Generic {
                    name: actual_name,
                    args: actual_args,
                } = &actual
                {
                    if name == actual_name && args.len() == actual_args.len() {
                        for (p, a) in args.iter().zip(actual_args.iter()) {
                            self.infer_type_params_from_type(p, a, tparams, inferred);
                        }
                    }
                }
            }
            Type::Tuple(items) => {
                if let Type::Tuple(actual_items) = &actual {
                    if items.len() == actual_items.len() {
                        for (p, a) in items.iter().zip(actual_items.iter()) {
                            self.infer_type_params_from_type(p, a, tparams, inferred);
                        }
                    }
                }
            }
            Type::Fn {
                params,
                ret,
                is_unsafe,
            } => {
                if let Type::Fn {
                    params: actual_params,
                    ret: actual_ret,
                    is_unsafe: actual_unsafe,
                } = &actual
                {
                    if is_unsafe == actual_unsafe && params.len() == actual_params.len() {
                        for (p, a) in params.iter().zip(actual_params.iter()) {
                            self.infer_type_params_from_type(p, a, tparams, inferred);
                        }
                        self.infer_type_params_from_type(ret, actual_ret, tparams, inferred);
                    }
                }
            }
            _ => {}
        }
    }

    /// 推断未命中的类型形参可用其默认类型补齐（默认值只能引用前面已绑定类型；前面的
    /// 类型形参若仍未知则保守不补，交给后续无法推断诊断；const 默认值仍由 `bind_args` 处理）。
    fn fill_inferred_type_defaults(
        &self,
        tparams: &[ast::TypeParam],
        inferred: &mut [Option<Type>],
    ) {
        let mut tmap: HashMap<String, Type> = HashMap::new();
        let mut blocked = false;
        for (idx, p) in tparams.iter().enumerate() {
            if p.is_const {
                // const 实参不参与表达式推断；在它之后的类型默认值若被填出，会形成
                // “前面 const 未知、后面类型已有值”的位置缺口。留给 bind_args 统一按默认值补齐。
                blocked = true;
                continue;
            }
            if let Some(t) = inferred[idx].clone() {
                tmap.insert(p.name.clone(), t);
                continue;
            }
            if blocked {
                continue;
            }
            // 前面的类型形参无默认且未知时，后面的默认值不能绕过位置缺口单独补齐。
            let Some(def) = &p.default_ty else {
                blocked = true;
                continue;
            };
            let ready = tparams.iter().take(idx).all(|q| {
                q.is_const || tmap.contains_key(&q.name) || !type_expr_mentions(def, &q.name)
            });
            if ready {
                let t = subst_type(def, &tmap);
                inferred[idx] = Some(t.clone());
                tmap.insert(p.name.clone(), t);
            } else {
                blocked = true;
            }
        }
    }

    /// 裸泛型 struct 构造器 `Pair(1i64, 2u8)`：从字段值轻量类型推断缺失类型实参。
    /// 查找泛型 inherent impl 上的关联函数签名（`impl<T,U> Pair<T,U> { fn new(a:T,b:U) ... }`）。
    fn generic_assoc_signature(
        &self,
        root: &str,
        method: &str,
    ) -> Option<(Vec<ast::TypeParam>, Vec<Type>, Option<Type>)> {
        for imp in &self.generic_impls {
            if imp.trait_name.is_some() {
                continue;
            }
            let Type::Generic { name, .. } = &imp.self_ty else {
                continue;
            };
            if name != root {
                continue;
            }
            let Some(m) = imp
                .methods
                .iter()
                .find(|m| m.name == method && m.receiver.is_none() && m.type_params.is_empty())
            else {
                continue;
            };
            return Some((
                imp.type_params.clone(),
                m.params.iter().map(|p| p.ty.clone()).collect(),
                m.ret.clone(),
            ));
        }
        None
    }

    /// 裸泛型 struct 构造器 `Pair(1i64, 2u8)`：从字段值轻量类型推断缺失类型实参。
    fn implicit_generic_struct_call(
        &mut self,
        name: &str,
        span: Span,
        args: &[Expr],
        map: &HashMap<String, Type>,
        expected: Option<&Type>,
    ) -> Option<String> {
        let st = self.generic_structs.get(name).copied()?;
        let tparams = st.type_params.clone();
        let fields: Vec<Type> = st.fields.iter().map(|f| f.ty.clone()).collect();
        let mut inferred = self.infer_type_args_from_field_values(&tparams, &fields, args, map);
        self.infer_type_args_from_expected(expected, name, &tparams, &mut inferred);
        self.fill_inferred_type_defaults(&tparams, &mut inferred);
        let explicit = self.infer_type_args_prefix("类型", name, span, &tparams, &inferred)?;
        self.request_type_instance(name, &explicit, span)
    }

    /// 裸泛型 enum 变体构造 `Maybe::Some(5i64)`：从载荷值轻量类型推断缺失类型实参。
    fn implicit_generic_enum_variant_call(
        &mut self,
        enum_name: &str,
        variant: &str,
        span: Span,
        args: &[Expr],
        map: &HashMap<String, Type>,
        expected: Option<&Type>,
    ) -> Option<String> {
        let en = self.generic_enums.get(enum_name).copied()?;
        let variant_decl = en.variants.iter().find(|v| v.name == variant)?;
        let tparams = en.type_params.clone();
        let mut inferred =
            self.infer_type_args_from_field_values(&tparams, &variant_decl.fields, args, map);
        self.infer_type_args_from_expected(expected, enum_name, &tparams, &mut inferred);
        self.fill_inferred_type_defaults(&tparams, &mut inferred);
        let explicit = self.infer_type_args_prefix("枚举", enum_name, span, &tparams, &inferred)?;
        self.request_type_instance(enum_name, &explicit, span)
    }

    /// 非泛型 trait + 非泛型 impl 的方法级泛型方法调用：按接收者匹配 trait impl，推断/校验
    /// 方法类型实参，生成 `m$<args>` 具体方法并登记 trait 方法签名实例（finalize 追加）。
    fn try_generic_trait_method_call(
        &mut self,
        recv: &Expr,
        method: &str,
        explicit: &[Type],
        args: &[Expr],
        map: &HashMap<String, Type>,
        span: Span,
        expected: Option<&Type>,
    ) -> Result<Option<(String, Vec<Type>)>, ()> {
        if self.trait_method_templates.is_empty() {
            return Ok(None);
        }
        let Some(raw_ty) = self.infer_expr_type(recv, map) else {
            return Ok(None);
        };
        let mut eff = self.normalize_instance_type(&raw_ty, 0);
        while let Type::Ref { inner, .. } = eff {
            eff = *inner;
        }
        let (root, recv_args, named_spec) = match &eff {
            Type::Named(n) => (n.clone(), None, Some(n.clone())),
            Type::Generic { name, args } => (name.clone(), Some(args.clone()), None),
            _ => return Ok(None),
        };
        // inherent 优先：同名 inherent 方法存在时不走 trait 泛型方法。
        for &imp in &self.all_inherent_impls {
            if let Some((imap, _)) = self.match_impl_receiver(imp, &root, recv_args.as_deref()) {
                if self.bounds_satisfied(&imp.type_params, &imap)
                    && imp
                        .methods
                        .iter()
                        .any(|m| m.name == method && m.receiver.is_some())
                {
                    return Ok(None);
                }
            }
        }
        let templates = self.trait_method_templates.clone();
        let mut chosen: Option<(
            &'a TraitDecl,
            &'a ImplDecl,
            &'a FnDecl,
            HashMap<String, Type>,
            HashMap<String, ConstArgValue>,
        )> = None;
        for &(tdecl, imp, m) in &templates {
            if m.name != method {
                continue;
            }
            let Some((imap, iconsts)) = self.match_impl_receiver(imp, &root, recv_args.as_deref())
            else {
                continue;
            };
            if !self.bounds_satisfied(&imp.type_params, &imap) {
                continue;
            }
            chosen = Some((tdecl, imp, m, imap, iconsts));
            break;
        }
        let Some((tdecl, imp, m, impl_map, impl_consts)) = chosen else {
            return Ok(None);
        };
        let mtparams = m.type_params.clone();
        let method_args = if explicit.is_empty() {
            let patterns: Vec<Type> = m
                .params
                .iter()
                .map(|p| subst_type(&p.ty, &impl_map))
                .collect();
            let mut inferred =
                self.infer_type_args_from_field_values(&mtparams, &patterns, args, map);
            if let (Some(exp), Some(ret)) = (expected, &m.ret) {
                let ret_ty = subst_type(ret, &impl_map);
                self.infer_type_params_from_type(&ret_ty, exp, &mtparams, &mut inferred);
            }
            self.fill_inferred_type_defaults(&mtparams, &mut inferred);
            let raw = match self.infer_type_args_prefix("方法", &m.name, span, &mtparams, &inferred)
            {
                Some(v) => v,
                None => return Err(()),
            };
            match self.bind_args(&m.name, &mtparams, &raw, span) {
                Some(v) => v,
                None => return Err(()),
            }
        } else {
            let sub_args: Vec<Type> = explicit.iter().map(|a| subst_type(a, map)).collect();
            match self.bind_args(&m.name, &mtparams, &sub_args, span) {
                Some(v) => v,
                None => return Err(()),
            }
        };
        let mut full_map = impl_map.clone();
        for (p, a) in mtparams.iter().zip(method_args.iter()) {
            if !p.is_const {
                full_map.insert(p.name.clone(), a.clone());
            }
        }
        if !self.check_bounds_map(&m.name, &mtparams, &full_map, span) {
            return Err(());
        }
        let suffix = method_args
            .iter()
            .map(mangle_type)
            .collect::<Vec<_>>()
            .join("$");
        let mangled = format!("{}${suffix}", m.name);
        let trait_base = tdecl.name.clone();
        let trait_args_mapped: Vec<Type> = imp
            .trait_args
            .iter()
            .map(|a| self.subst_type_consts(&subst_type(a, &impl_map), &impl_consts))
            .collect();
        let trait_spec =
            match self.concrete_trait_name(&trait_base, &trait_args_mapped, &impl_map, span) {
                Some(s) => s,
                None => return Err(()),
            };
        let trait_args_for_consts: Vec<Type> = if imp.trait_args.is_empty() {
            self.trait_default_args(&trait_base, &impl_map)
                .unwrap_or_default()
        } else {
            trait_args_mapped
        };
        let trait_args_for_map = trait_args_for_consts.clone();
        let (_, trait_consts, trait_suffixes) =
            self.type_consts(&tdecl.type_params, &trait_args_for_consts);
        let (_, method_consts, method_suffixes) = self.type_consts(&mtparams, &method_args);
        let mut consts = impl_consts;
        let mut const_suffixes: HashMap<String, &'static str> = HashMap::new();
        for p in &imp.type_params {
            if p.is_const && consts.contains_key(&p.name) {
                let kind = const_param_kind(p);
                if const_kind_is_int(kind) {
                    const_suffixes.insert(p.name.clone(), const_kind_name(kind));
                }
            }
        }
        consts.extend(trait_consts);
        const_suffixes.extend(trait_suffixes);
        consts.extend(method_consts);
        const_suffixes.extend(method_suffixes);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = const_suffixes;
        let params: Vec<Type> = m
            .params
            .iter()
            .map(|p| subst_type(&self.ty(&p.ty, &full_map), map))
            .collect();
        let key = (
            format!("{root}::trait::{trait_spec}"),
            m.name.clone(),
            suffix,
        );
        if self.method_dedup.contains(&key) {
            self.cur_consts = prev_consts;
            self.cur_const_suffixes = prev_suffixes;
            return Ok(Some((mangled, params)));
        }
        self.method_dedup.insert(key);
        let self_ty_spec = if let Some(spec) = named_spec {
            spec
        } else {
            let Some(rargs) = &recv_args else {
                self.cur_consts = prev_consts;
                self.cur_const_suffixes = prev_suffixes;
                return Ok(None);
            };
            match self.request_type_instance(&root, rargs, span) {
                Some(spec) => spec,
                None => {
                    self.cur_consts = prev_consts;
                    self.cur_const_suffixes = prev_suffixes;
                    return Err(());
                }
            }
        };
        // trait 声明侧的具体方法签名（trait 方法形参名与方法形参名可不同，按位置绑定）。
        if let Some(sig) = tdecl.methods.iter().find(|s| s.name == m.name) {
            let mut trait_map: HashMap<String, Type> = HashMap::new();
            if !tdecl.type_params.is_empty() {
                for (p, a) in tdecl.type_params.iter().zip(trait_args_for_map.iter()) {
                    if !p.is_const {
                        trait_map.insert(p.name.clone(), a.clone());
                    }
                }
            }
            for (p, a) in sig.type_params.iter().zip(method_args.iter()) {
                if !p.is_const {
                    trait_map.insert(p.name.clone(), a.clone());
                }
            }
            let concrete = ast::MethodSig {
                name: mangled.clone(),
                is_unsafe: sig.is_unsafe,
                body: None,
                type_params: Vec::new(),
                receiver: sig.receiver,
                params: sig
                    .params
                    .iter()
                    .map(|p| ast::Param {
                        name: p.name.clone(),
                        ty: self.ty(&p.ty, &trait_map),
                        span: p.span,
                    })
                    .collect(),
                ret: sig.ret.as_ref().map(|r| self.ty(r, &trait_map)),
                span: sig.span,
            };
            self.generated_trait_method_sigs
                .entry(trait_spec.clone())
                .or_default()
                .push(concrete);
        }
        let saved_self = self
            .current_self_ty
            .replace(Type::Named(self_ty_spec.clone()));
        let nf = self.rewrite_fn(m, &full_map, &mangled);
        self.current_self_ty = saved_self;
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        self.generated_trait_impl_methods
            .push((trait_spec, Type::Named(self_ty_spec), nf));
        Ok(Some((mangled, params)))
    }

    /// 方法级泛型 inherent 关联函数（无接收者，`Pair::make(..)` / `Pair::<T,U>::make(..)`）：
    /// 推断 impl 类型实参与方法类型实参，生成 `make$<args>` 实例并返回 (类型实例名, 方法名, 参数类型)。
    /// 含 const 形参或任一类型形参无法确定时返回 None（由调用点既有路径诊断）。
    fn try_generic_assoc_fn_call(
        &mut self,
        root: &str,
        method: &str,
        explicit_impl_args: Option<&[Type]>,
        explicit_method_args: Option<&[Type]>,
        args: &[Expr],
        map: &HashMap<String, Type>,
        expected: Option<&Type>,
        span: Span,
    ) -> Option<(String, String, Vec<Type>)> {
        let mut found: Option<(&'a ImplDecl, &'a FnDecl)> = None;
        for &imp in &self.all_inherent_impls {
            if imp.trait_name.is_some() {
                continue;
            }
            let root_matches = match &imp.self_ty {
                Type::Generic { name, .. } => name == root && !imp.type_params.is_empty(),
                Type::Named(n) => n == root && imp.type_params.is_empty(),
                _ => false,
            };
            if !root_matches {
                continue;
            }
            if let Some(m) = imp
                .methods
                .iter()
                .find(|m| m.name == method && m.receiver.is_none() && !m.type_params.is_empty())
            {
                found = Some((imp, m));
                break;
            }
        }
        let (imp, m) = found?;
        if matches!(&imp.self_ty, Type::Named(_)) && explicit_impl_args.is_some() {
            return None;
        }
        let has_explicit_method = explicit_method_args.is_some();
        if m.type_params
            .iter()
            .any(|p| p.is_const && p.default.is_none())
            && !has_explicit_method
        {
            return None;
        }
        let (impl_args, method_args) = if let Some(explicit) = explicit_impl_args {
            if explicit.len() != imp.type_params.len() {
                return None;
            }
            let cur = self.cur_consts.clone();
            let converted: Vec<Type> = explicit
                .iter()
                .map(|a| {
                    let t = self.ty(a, map);
                    self.subst_type_consts(&t, &cur)
                })
                .collect();
            let impl_args = self.bind_args(root, &imp.type_params, &converted, span)?;
            let mut impl_map: HashMap<String, Type> = HashMap::new();
            for (p, a) in imp.type_params.iter().zip(impl_args.iter()) {
                if !p.is_const {
                    impl_map.insert(p.name.clone(), a.clone());
                }
            }
            let (_, impl_consts_infer, _) = self.type_consts(&imp.type_params, &impl_args);
            let method_args = if let Some(explicit_m) = explicit_method_args {
                let current = self.cur_consts.clone();
                let converted_m: Vec<Type> = explicit_m
                    .iter()
                    .map(|a| {
                        let t = self.ty(a, map);
                        self.subst_type_consts(&t, &current)
                    })
                    .collect();
                self.bind_args(&m.name, &m.type_params, &converted_m, span)?
            } else {
                let patterns: Vec<Type> = m
                    .params
                    .iter()
                    .map(|p| {
                        self.subst_type_consts(&subst_type(&p.ty, &impl_map), &impl_consts_infer)
                    })
                    .collect();
                let mut inferred =
                    self.infer_type_args_from_field_values(&m.type_params, &patterns, args, map);
                if let (Some(exp), Some(ret)) = (expected, &m.ret) {
                    let ret_ty =
                        self.subst_type_consts(&subst_type(ret, &impl_map), &impl_consts_infer);
                    self.infer_type_params_from_type(&ret_ty, exp, &m.type_params, &mut inferred);
                }
                self.fill_inferred_type_defaults(&m.type_params, &mut inferred);
                let raw = self.inferred_prefix_args(&m.type_params, &inferred)?;
                self.bind_args(&m.name, &m.type_params, &raw, span)?
            };
            (impl_args, method_args)
        } else {
            let explicit_m_args = if let Some(explicit_m) = explicit_method_args {
                let current = self.cur_consts.clone();
                let converted_m: Vec<Type> = explicit_m
                    .iter()
                    .map(|a| {
                        let t = self.ty(a, map);
                        self.subst_type_consts(&t, &current)
                    })
                    .collect();
                Some(self.bind_args(&m.name, &m.type_params, &converted_m, span)?)
            } else {
                None
            };
            let method_map: HashMap<String, Type> = match &explicit_m_args {
                Some(margs) => m
                    .type_params
                    .iter()
                    .zip(margs.iter())
                    .filter(|(p, _)| !p.is_const)
                    .map(|(p, a)| (p.name.clone(), a.clone()))
                    .collect(),
                None => HashMap::new(),
            };
            let mut all_tparams = imp.type_params.clone();
            all_tparams.extend(m.type_params.clone());
            let patterns: Vec<Type> = m
                .params
                .iter()
                .map(|p| subst_type(&p.ty, &method_map))
                .collect();
            let mut inferred =
                self.infer_type_args_from_field_values(&all_tparams, &patterns, args, map);
            if let (Some(exp), Some(ret)) = (expected, &m.ret) {
                let ret_ty = subst_type(ret, &method_map);
                self.infer_type_params_from_type(&ret_ty, exp, &all_tparams, &mut inferred);
            }
            if let Some(method_args) = explicit_m_args {
                let mut impl_inferred: Vec<Option<Type>> = inferred
                    .iter()
                    .take(imp.type_params.len())
                    .cloned()
                    .collect();
                self.fill_inferred_type_defaults(&imp.type_params, &mut impl_inferred);
                let impl_raw = self.inferred_prefix_args(&imp.type_params, &impl_inferred)?;
                let impl_args = if imp.type_params.is_empty() {
                    Vec::new()
                } else {
                    self.bind_args(root, &imp.type_params, &impl_raw, span)?
                };
                (impl_args, method_args)
            } else {
                self.fill_inferred_type_defaults(&all_tparams, &mut inferred);
                let raw = self.inferred_prefix_args(&all_tparams, &inferred)?;
                if raw.len() < imp.type_params.len() {
                    return None;
                }
                let (impl_raw, method_raw) = raw.split_at(imp.type_params.len());
                let impl_args = if imp.type_params.is_empty() {
                    Vec::new()
                } else {
                    self.bind_args(root, &imp.type_params, impl_raw, span)?
                };
                let method_args = self.bind_args(&m.name, &m.type_params, method_raw, span)?;
                (impl_args, method_args)
            }
        };
        let spec =
            if self.generic_structs.contains_key(root) || self.generic_enums.contains_key(root) {
                self.request_type_instance(root, &impl_args, span)?
            } else {
                root.to_string()
            };
        let mut full_map: HashMap<String, Type> = HashMap::new();
        for (p, a) in imp.type_params.iter().zip(impl_args.iter()) {
            if !p.is_const {
                full_map.insert(p.name.clone(), a.clone());
            }
        }
        for (p, a) in m.type_params.iter().zip(method_args.iter()) {
            if !p.is_const {
                full_map.insert(p.name.clone(), a.clone());
            }
        }
        let suffix = method_args
            .iter()
            .map(mangle_type)
            .collect::<Vec<_>>()
            .join("$");
        let mangled = format!("{}${suffix}", m.name);
        let (_, impl_consts, impl_suffixes) = self.type_consts(&imp.type_params, &impl_args);
        let (_, method_consts, method_suffixes) = self.type_consts(&m.type_params, &method_args);
        let mut consts = impl_consts;
        let mut const_suffixes = impl_suffixes;
        consts.extend(method_consts);
        const_suffixes.extend(method_suffixes);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = const_suffixes;
        let key = (spec.clone(), m.name.clone(), suffix);
        if self.method_dedup.contains(&key) {
            let params = m
                .params
                .iter()
                .map(|p| subst_type(&self.ty(&p.ty, &full_map), map))
                .collect();
            self.cur_consts = prev_consts;
            self.cur_const_suffixes = prev_suffixes;
            return Some((spec, mangled, params));
        }
        self.method_dedup.insert(key);
        let saved_self = self.current_self_ty.replace(Type::Named(spec.clone()));
        let nf = self.rewrite_fn(m, &full_map, &mangled);
        self.current_self_ty = saved_self;
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        let params: Vec<Type> = nf.params.iter().map(|p| p.ty.clone()).collect();
        self.generated_impls.push(Item::Impl(ImplDecl {
            attrs: imp.attrs.clone(),
            type_params: Vec::new(),
            trait_name: None,
            trait_args: Vec::new(),
            self_ty: Type::Named(spec.clone()),
            methods: vec![nf],
            span: m.span,
        }));
        Some((spec, mangled, params))
    }

    /// GL-04b：方法级泛型参数的调用点推断（inherent 方法）。接收者类型可从局部/参数注解
    /// 轻量确定时，按 impl 模式匹配出 impl 实参、从方法实参推断方法级类型实参，并返回
    /// 具体实例方法名（如 `id$i64`）；找不到非泛型方法模板时返回 `Ok(None)` 走旧路径。
    fn try_generic_method_call(
        &mut self,
        recv: &Expr,
        method: &str,
        explicit: &[Type],
        args: &[Expr],
        map: &HashMap<String, Type>,
        span: Span,
        expected: Option<&Type>,
    ) -> Result<Option<(String, Vec<Type>)>, ()> {
        if self.method_templates.is_empty() {
            return Ok(None);
        }
        let Some(raw_ty) = self.infer_expr_type(recv, map) else {
            if !explicit.is_empty() {
                self.err(
                    codes::TYPE_MISMATCH,
                    span,
                    format!("无法从接收者表达式确定类型以实例化泛型方法 `{method}`"),
                    "给接收者使用带类型注解的局部/参数，或改用具体类型",
                );
                return Err(());
            }
            return Ok(None);
        };
        let norm_ty = self.normalize_instance_type(&raw_ty, 0);
        let mut eff_ty = norm_ty.clone();
        while let Type::Ref { inner, .. } = eff_ty {
            eff_ty = *inner;
        }
        if !matches!(&eff_ty, Type::Named(_) | Type::Generic { .. }) {
            if !explicit.is_empty() {
                self.err(
                    codes::TYPE_MISMATCH,
                    span,
                    format!("无法从接收者表达式确定类型以实例化泛型方法 `{method}`"),
                    "给接收者使用带类型注解的局部/参数，或改用具体类型",
                );
                return Err(());
            }
            return Ok(None);
        }
        let (root, recv_args, named_spec) = match &eff_ty {
            Type::Named(n) => (n.clone(), None, Some(n.clone())),
            Type::Generic { name, args } => (name.clone(), Some(args.clone()), None),
            _ => return Ok(None),
        };
        let mut chosen: Option<(
            &'a ImplDecl,
            &'a FnDecl,
            HashMap<String, Type>,
            HashMap<String, ConstArgValue>,
        )> = None;
        let templates = self.method_templates.clone();
        for &(imp, m) in &templates {
            if m.name != method {
                continue;
            }
            let self_name = match &imp.self_ty {
                Type::Named(n) => n.as_str(),
                Type::Generic { name, .. } => name.as_str(),
                _ => continue,
            };
            if self_name != root {
                continue;
            }
            let (impl_map, impl_consts) = if imp.type_params.is_empty() {
                if matches!(imp.self_ty, Type::Generic { .. }) {
                    continue;
                }
                (HashMap::new(), HashMap::new())
            } else {
                let Some(rargs) = &recv_args else {
                    continue;
                };
                let base_tparams = if let Some(st) = self.generic_structs.get(&root) {
                    st.type_params.clone()
                } else if let Some(en) = self.generic_enums.get(&root) {
                    en.type_params.clone()
                } else {
                    continue;
                };
                let Some((imap, iconsts)) = self.match_impl_pattern(imp, &base_tparams, rargs)
                else {
                    continue;
                };
                (imap, iconsts)
            };
            if !self.bounds_satisfied(&imp.type_params, &impl_map) {
                continue;
            }
            chosen = Some((imp, m, impl_map, impl_consts));
            break;
        }
        let Some((imp, m, impl_map, impl_consts)) = chosen else {
            return Ok(None);
        };
        let self_ty_spec = if let Some(spec) = named_spec {
            spec
        } else {
            let Some(rargs) = &recv_args else {
                return Ok(None);
            };
            match self.request_type_instance(&root, rargs, span) {
                Some(spec) => spec,
                None => return Err(()),
            }
        };
        let mtparams = m.type_params.clone();
        let method_args = if explicit.is_empty() {
            let param_tys: Vec<Type> = m
                .params
                .iter()
                .map(|p| subst_type(&p.ty, &impl_map))
                .collect();
            let mut inferred =
                self.infer_type_args_from_field_values(&mtparams, &param_tys, args, map);
            if let (Some(exp), Some(ret)) = (expected, &m.ret) {
                let ret_ty = subst_type(ret, &impl_map);
                self.infer_type_params_from_type(&ret_ty, exp, &mtparams, &mut inferred);
            }
            self.fill_inferred_type_defaults(&mtparams, &mut inferred);
            let method_args =
                match self.infer_type_args_prefix("方法", &m.name, span, &mtparams, &inferred) {
                    Some(v) => v,
                    None => return Err(()),
                };
            match self.bind_args(&m.name, &mtparams, &method_args, span) {
                Some(v) => v,
                None => return Err(()),
            }
        } else {
            if mtparams.is_empty() {
                self.err(
                    codes::UNSUPPORTED,
                    span,
                    format!("方法 `{}` 没有方法级泛型参数，不能写显式泛型实参", m.name),
                    "去掉方法后的 `::<...>`",
                );
                return Err(());
            }
            let sub_args: Vec<Type> = explicit.iter().map(|a| subst_type(a, map)).collect();
            match self.bind_args(&m.name, &mtparams, &sub_args, span) {
                Some(v) => v,
                None => return Err(()),
            }
        };
        let mut full_map = impl_map.clone();
        for (p, a) in mtparams.iter().zip(method_args.iter()) {
            if !p.is_const {
                full_map.insert(p.name.clone(), a.clone());
            }
        }
        if !self.check_bounds_map(&m.name, &mtparams, &full_map, span) {
            return Err(());
        }
        let suffix = method_args
            .iter()
            .map(mangle_type)
            .collect::<Vec<_>>()
            .join("$");
        let mangled = if suffix.is_empty() {
            m.name.clone()
        } else {
            format!("{}${suffix}", m.name)
        };
        let mut consts = impl_consts;
        let mut const_suffixes: HashMap<String, &'static str> = HashMap::new();
        for p in &imp.type_params {
            if p.is_const && consts.contains_key(&p.name) {
                let kind = const_param_kind(p);
                if const_kind_is_int(kind) {
                    const_suffixes.insert(p.name.clone(), const_kind_name(kind));
                }
            }
        }
        let (_, method_consts, method_suffixes) = self.type_consts(&mtparams, &method_args);
        consts.extend(method_consts);
        const_suffixes.extend(method_suffixes);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = const_suffixes;
        let param_tys: Vec<Type> = m
            .params
            .iter()
            .map(|p| subst_type(&self.ty(&p.ty, &full_map), map))
            .collect();
        let key = (self_ty_spec.clone(), m.name.clone(), suffix.clone());
        if self.method_dedup.contains(&key) {
            self.cur_consts = prev_consts;
            self.cur_const_suffixes = prev_suffixes;
            return Ok(Some((mangled, param_tys)));
        }
        self.method_dedup.insert(key);
        let saved_self = self
            .current_self_ty
            .replace(Type::Named(self_ty_spec.clone()));
        let nf = self.rewrite_fn(m, &full_map, &mangled);
        self.current_self_ty = saved_self;
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        self.generated_impls.push(Item::Impl(ImplDecl {
            attrs: imp.attrs.clone(),
            type_params: Vec::new(),
            trait_name: None,
            trait_args: Vec::new(),
            self_ty: Type::Named(self_ty_spec),
            methods: vec![nf],
            span: m.span,
        }));
        Ok(Some((mangled, param_tys)))
    }

    /// GL-11a（2027-01-01）：裸 `Enum::Variant`/`Type::assoc` 路径——根名是用户泛型类型且**全部**参数
    /// 都有默认值时按默认值实例化（`Opt::Some(..)`/`Arr::Data(..)`/`Pair::new(..)`）；含无默认值参数时
    /// 报缺泛型实参（提示 turbofish）；非泛型类型/已实例化路径原样返回。
    fn rewrite_bare_generic_path(&mut self, path: &[String], span: Span) -> Vec<String> {
        let Some(root) = path.first() else {
            return path.to_vec();
        };
        let tparams = if let Some(st) = self.generic_structs.get(root).copied() {
            st.type_params.clone()
        } else if let Some(en) = self.generic_enums.get(root).copied() {
            en.type_params.clone()
        } else {
            return path.to_vec();
        };
        let missing: Vec<&str> = tparams
            .iter()
            .filter(|p| {
                if p.is_const {
                    p.default.is_none()
                } else {
                    p.default_ty.is_none()
                }
            })
            .map(|p| p.name.as_str())
            .collect();
        if !missing.is_empty() {
            self.err(
                codes::TYPE_MISMATCH,
                span,
                format!(
                    "泛型 `{root}` 的裸路径 `{}` 缺少泛型实参（`{}` 没有默认值）",
                    path.join("::"),
                    missing.join("`/`")
                ),
                "写显式泛型实参（`Enum::<T>::Variant`/`Type::<T>::assoc(...)`），或给尾部连续参数补默认值",
            );
            return path.to_vec();
        }
        match self.request_type_instance(root, &[], span) {
            Some(spec) => {
                let mut p = vec![spec];
                p.extend(path[1..].iter().cloned());
                p
            }
            None => path.to_vec(),
        }
    }

    fn rewrite_arm(
        &mut self,
        a: &MatchArm,
        map: &HashMap<String, Type>,
        scrut_ty: Option<&Type>,
    ) -> MatchArm {
        MatchArm {
            pat: self.rewrite_match_pat(&a.pat, map, scrut_ty),
            guard: a.guard.as_ref().map(|g| self.rewrite_expr(g, map)),
            body: self.rewrite_expr(&a.body, map),
            span: a.span,
        }
    }

    /// 在给定期望类型下重写一个表达式（保存/恢复外层期望；只影响该表达式顶层的推断消费）。
    fn rewrite_expr_expected(
        &mut self,
        e: &Expr,
        map: &HashMap<String, Type>,
        expected: Option<Type>,
    ) -> Expr {
        let saved = self.expected_ty.take();
        self.expected_ty = expected;
        let r = self.rewrite_expr(e, map);
        self.expected_ty = saved;
        r
    }

    /// 非泛型被调（顶层函数、非泛型 struct/enum 构造器）的实参期望类型：按参数/字段声明
    /// 补全实参里的泛型调用（如 `consume(make_vec())`）。泛型被调暂不走此路径。
    fn call_arg_expected_types(
        &mut self,
        callee: &Expr,
        map: &HashMap<String, Type>,
    ) -> Option<Vec<Type>> {
        match callee {
            Expr::Path(n, _) => {
                if let Some(f) = self.plain_fns.get(n).copied() {
                    return Some(f.params.iter().map(|p| self.ty(&p.ty, map)).collect());
                }
                let st = self.all_structs.get(n).copied()?;
                if !st.type_params.is_empty() {
                    return None;
                }
                Some(st.fields.iter().map(|f| self.ty(&f.ty, map)).collect())
            }
            Expr::Variant { path, .. } if path.len() == 2 => {
                let en = self.all_enums.get(&path[0]).copied()?;
                if !en.type_params.is_empty() {
                    return None;
                }
                let v = en.variants.iter().find(|v| v.name == path[1])?;
                Some(v.fields.iter().map(|t| self.ty(t, map)).collect())
            }
            _ => None,
        }
    }

    /// 用已实例化的函数模板/struct 字段/enum 变体载荷计算实参期望类型
    /// （代入类型与 const 形参，并套用外层泛型 map）。
    fn substituted_fn_params(
        &mut self,
        base: &str,
        args: &[Type],
        map: &HashMap<String, Type>,
    ) -> Option<Vec<Type>> {
        let tpl = self.generics.get(base).copied()?;
        let (tmap, consts, suffixes) = self.type_consts(&tpl.type_params, args);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = suffixes;
        let params = tpl
            .params
            .iter()
            .map(|p| subst_type(&self.ty(&p.ty, &tmap), map))
            .collect();
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        Some(params)
    }

    fn substituted_struct_fields(
        &mut self,
        base: &str,
        args: &[Type],
        map: &HashMap<String, Type>,
    ) -> Option<Vec<Type>> {
        let st = self.generic_structs.get(base).copied()?;
        let (tmap, consts, suffixes) = self.type_consts(&st.type_params, args);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = suffixes;
        let fields = st
            .fields
            .iter()
            .map(|f| subst_type(&self.ty(&f.ty, &tmap), map))
            .collect();
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        Some(fields)
    }

    fn substituted_variant_fields(
        &mut self,
        base: &str,
        args: &[Type],
        variant: &str,
        map: &HashMap<String, Type>,
    ) -> Option<Vec<Type>> {
        let en = self.generic_enums.get(base).copied()?;
        let v = en.variants.iter().find(|v| v.name == variant)?;
        let (tmap, consts, suffixes) = self.type_consts(&en.type_params, args);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = suffixes;
        let fields = v
            .fields
            .iter()
            .map(|t| subst_type(&self.ty(t, &tmap), map))
            .collect();
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        Some(fields)
    }

    /// 泛型 inherent 关联函数（`Pair::new(..)` 等，无接收者）的参数类型（代入 impl 形参）。
    fn substituted_assoc_params(
        &mut self,
        base: &str,
        method: &str,
        args: &[Type],
        map: &HashMap<String, Type>,
    ) -> Option<Vec<Type>> {
        let (tparams, params, _) = self.generic_assoc_signature(base, method)?;
        let (tmap, consts, suffixes) = self.type_consts(&tparams, args);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = suffixes;
        let out = params
            .iter()
            .map(|t| subst_type(&self.ty(t, &tmap), map))
            .collect();
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        Some(out)
    }

    /// 已改写被调（Path/Variant）的实例签名 → 实参期望类型。
    fn instance_arg_types(
        &mut self,
        callee: &Expr,
        map: &HashMap<String, Type>,
    ) -> Option<Vec<Type>> {
        match callee {
            Expr::Path(spec, _) => {
                if let Some((base, args)) = self.inst_fn_sources.get(spec).cloned() {
                    if self.generics.contains_key(&base) {
                        return self.substituted_fn_params(&base, &args, map);
                    }
                }
                let (base, args) = self.inst_type_sources.get(spec).cloned()?;
                self.substituted_struct_fields(&base, &args, map)
            }
            Expr::Variant { path, .. } if path.len() == 2 => {
                let (base, args) = self.inst_type_sources.get(&path[0]).cloned()?;
                if self.generic_enums.contains_key(&base) {
                    return self.substituted_variant_fields(&base, &args, &path[1], map);
                }
                self.substituted_assoc_params(&base, &path[1], &args, map)
            }
            _ => None,
        }
    }

    /// 按接收者根类型与实参匹配一个 impl 模板（inherent 或 trait impl）。
    fn match_impl_receiver(
        &self,
        imp: &ImplDecl,
        root: &str,
        recv_args: Option<&[Type]>,
    ) -> Option<(HashMap<String, Type>, HashMap<String, ConstArgValue>)> {
        if imp.type_params.is_empty() {
            if !matches!(&imp.self_ty, Type::Named(n) if n == root) {
                return None;
            }
            return Some((HashMap::new(), HashMap::new()));
        }
        let rargs = recv_args?;
        let base_tparams = if let Some(st) = self.generic_structs.get(root) {
            st.type_params.clone()
        } else if let Some(en) = self.generic_enums.get(root) {
            en.type_params.clone()
        } else {
            return None;
        };
        self.match_impl_pattern(imp, &base_tparams, rargs)
    }

    /// impl 上非泛型方法的参数类型（代入 impl 类型与 const 形参）。
    fn substituted_method_params(
        &mut self,
        imp: &'a ImplDecl,
        impl_map: &HashMap<String, Type>,
        impl_consts: HashMap<String, ConstArgValue>,
        method: &str,
        map: &HashMap<String, Type>,
    ) -> Option<Vec<Type>> {
        let m = imp
            .methods
            .iter()
            .find(|m| m.name == method && m.receiver.is_some() && m.type_params.is_empty())?;
        let mut consts = impl_consts;
        let mut suffixes: HashMap<String, &'static str> = HashMap::new();
        for p in &imp.type_params {
            if p.is_const && consts.contains_key(&p.name) {
                let kind = const_param_kind(p);
                if const_kind_is_int(kind) {
                    suffixes.insert(p.name.clone(), const_kind_name(kind));
                }
            }
        }
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = std::mem::take(&mut consts);
        self.cur_const_suffixes = suffixes;
        let params = m
            .params
            .iter()
            .map(|p| subst_type(&self.ty(&p.ty, impl_map), map))
            .collect();
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        Some(params)
    }

    /// 非泛型方法（inherent 优先，其次 trait impl）的实参期望类型：接收者轻量可推断时按 impl
    /// 模式匹配绑定 impl 类型/const 形参，代入方法参数。trait impl 同名候选签名不一致时 fail-closed。
    fn method_arg_expected_types(
        &mut self,
        recv: &Expr,
        method: &str,
        map: &HashMap<String, Type>,
    ) -> Option<Vec<Type>> {
        let raw_ty = self.infer_expr_type(recv, map)?;
        let mut eff = self.normalize_instance_type(&raw_ty, 0);
        while let Type::Ref { inner, .. } = eff {
            eff = *inner;
        }
        let (root, recv_args) = match &eff {
            Type::Named(n) => (n.clone(), None),
            Type::Generic { name, args } => (name.clone(), Some(args.clone())),
            _ => return None,
        };
        let impls = self.all_inherent_impls.clone();
        for imp in impls {
            let Some((impl_map, impl_consts)) =
                self.match_impl_receiver(imp, &root, recv_args.as_deref())
            else {
                continue;
            };
            if !self.bounds_satisfied(&imp.type_params, &impl_map) {
                continue;
            }
            if let Some(params) =
                self.substituted_method_params(imp, &impl_map, impl_consts, method, map)
            {
                return Some(params);
            }
        }
        let mut chosen: Option<Vec<Type>> = None;
        let impls = self.trait_impls.clone();
        for imp in impls {
            let Some((impl_map, impl_consts)) =
                self.match_impl_receiver(imp, &root, recv_args.as_deref())
            else {
                continue;
            };
            if !self.bounds_satisfied(&imp.type_params, &impl_map) {
                continue;
            }
            let Some(params) =
                self.substituted_method_params(imp, &impl_map, impl_consts, method, map)
            else {
                continue;
            };
            match &chosen {
                None => chosen = Some(params),
                Some(prev) if *prev == params => {}
                Some(_) => return None,
            }
        }
        chosen
    }

    fn rewrite_expr(&mut self, e: &Expr, map: &HashMap<String, Type>) -> Expr {
        let expected = self.expected_ty.take();
        match e {
            Expr::Int {
                value,
                suffix,
                span,
            } => Expr::Int {
                value: *value,
                suffix: suffix.clone(),
                span: *span,
            },
            Expr::Float {
                value,
                suffix,
                span,
            } => Expr::Float {
                value: *value,
                suffix: suffix.clone(),
                span: *span,
            },
            Expr::Char(c, s) => Expr::Char(*c, *s),
            Expr::Str(s, sp) => Expr::Str(s.clone(), *sp),
            Expr::Bool(b, s) => Expr::Bool(*b, *s),
            Expr::Path(n, s) => match self.cur_consts.get(n) {
                Some(ConstArgValue::Agg(id)) => self.agg_expr(*id).unwrap_or(Expr::Error(*s)),
                Some(ConstArgValue::Int(x)) => match self.cur_const_suffixes.get(n) {
                    Some(sfx) => Expr::Int {
                        value: *x,
                        suffix: Some((*sfx).to_string()),
                        span: *s,
                    },
                    None => const_value_to_expr(ConstArgValue::Int(*x), *s),
                },
                Some(v) => const_value_to_expr(*v, *s),
                _ => Expr::Path(n.clone(), *s),
            },
            Expr::GenericPath {
                name,
                type_args,
                rest,
                method_type_args,
                span,
            } => {
                if !method_type_args.is_empty() {
                    self.err(
                        codes::UNSUPPORTED,
                        *span,
                        "方法级泛型 turbofish 只能用于关联函数调用（`Type::method::<T>(..)`）"
                            .to_string(),
                        "在调用点写 `Type::method::<T>(..)`，或去掉方法级类型实参由实参推断",
                    );
                    Expr::Error(*span)
                } else {
                    self.generic_path(name, type_args, rest, *span, map)
                }
            }
            Expr::Layout {
                kind,
                ty,
                field,
                span,
            } => Expr::Layout {
                kind: *kind,
                ty: self.ty(ty, map),
                field: field.clone(),
                span: *span,
            },
            Expr::Unary { op, expr, span } => Expr::Unary {
                op: *op,
                expr: Box::new(self.rewrite_expr(expr, map)),
                span: *span,
            },
            Expr::Binary { op, lhs, rhs, span } => Expr::Binary {
                op: *op,
                lhs: Box::new(self.rewrite_expr(lhs, map)),
                rhs: Box::new(self.rewrite_expr(rhs, map)),
                span: *span,
            },
            Expr::Cast { expr, ty, span } => Expr::Cast {
                expr: Box::new(self.rewrite_expr(expr, map)),
                ty: self.ty(ty, map),
                span: *span,
            },
            Expr::Call { callee, args, span } => {
                let mut arg_expected = self.call_arg_expected_types(callee, map);
                // GL-04b：裸泛型 struct 构造器先从字段值轻量推断类型实参，再套用尾部默认值。
                let callee = if let Expr::Path(n, sp) = callee.as_ref() {
                    if self.generics.contains_key(n) {
                        // GL-04b：裸泛型函数调用先从实参轻量推断类型实参，再套用尾部默认值；
                        // 无法推断且无默认值时报明确诊断（不猜测）。
                        match self.implicit_generic_fn_call(n, *sp, args, map, expected.as_ref()) {
                            Some(spec) => Expr::Path(spec, *sp),
                            None => Expr::Error(*sp),
                        }
                    } else if self.generic_structs.contains_key(n) {
                        match self.implicit_generic_struct_call(
                            n,
                            *sp,
                            args,
                            map,
                            expected.as_ref(),
                        ) {
                            Some(spec) => Expr::Path(spec, *sp),
                            None => Expr::Error(*sp),
                        }
                    } else {
                        self.rewrite_expr(callee, map)
                    }
                } else if let Expr::Variant { path, span: vspan } = callee.as_ref() {
                    if path.len() == 2 && self.generic_enums.contains_key(&path[0]) {
                        match self.implicit_generic_enum_variant_call(
                            &path[0],
                            &path[1],
                            *vspan,
                            args,
                            map,
                            expected.as_ref(),
                        ) {
                            Some(spec) => Expr::Variant {
                                path: vec![spec, path[1].clone()],
                                span: *vspan,
                            },
                            None => Expr::Error(*vspan),
                        }
                    } else if path.len() == 2 && self.generic_structs.contains_key(&path[0]) {
                        if let Some((tparams, fields, ret)) =
                            self.generic_assoc_signature(&path[0], &path[1])
                        {
                            let mut inferred = self
                                .infer_type_args_from_field_values(&tparams, &fields, args, map);
                            if let (Some(exp), Some(ret_ty)) = (expected.as_ref(), &ret) {
                                self.infer_type_params_from_type(
                                    ret_ty,
                                    exp,
                                    &tparams,
                                    &mut inferred,
                                );
                            }
                            self.fill_inferred_type_defaults(&tparams, &mut inferred);
                            let spec = match self.infer_type_args_prefix(
                                "类型", &path[0], *vspan, &tparams, &inferred,
                            ) {
                                Some(explicit) => {
                                    self.request_type_instance(&path[0], &explicit, *vspan)
                                }
                                None => None,
                            };
                            match spec {
                                Some(spec) => Expr::Variant {
                                    path: vec![spec, path[1].clone()],
                                    span: *vspan,
                                },
                                None => Expr::Error(*vspan),
                            }
                        } else if let Some((spec, mangled, params)) = self
                            .try_generic_assoc_fn_call(
                                &path[0],
                                &path[1],
                                None,
                                None,
                                args,
                                map,
                                expected.as_ref(),
                                *vspan,
                            )
                        {
                            arg_expected = Some(params);
                            Expr::Variant {
                                path: vec![spec, mangled],
                                span: *vspan,
                            }
                        } else {
                            self.rewrite_expr(callee, map)
                        }
                    } else if path.len() == 2
                        && (self.all_structs.contains_key(&path[0])
                            || self.all_enums.contains_key(&path[0]))
                    {
                        if let Some((spec, mangled, params)) = self.try_generic_assoc_fn_call(
                            &path[0],
                            &path[1],
                            None,
                            None,
                            args,
                            map,
                            expected.as_ref(),
                            *vspan,
                        ) {
                            arg_expected = Some(params);
                            Expr::Variant {
                                path: vec![spec, mangled],
                                span: *vspan,
                            }
                        } else {
                            self.rewrite_expr(callee, map)
                        }
                    } else {
                        self.rewrite_expr(callee, map)
                    }
                } else if let Expr::GenericPath {
                    name,
                    type_args,
                    rest,
                    method_type_args,
                    span: gspan,
                } = callee.as_ref()
                {
                    let explicit_impl = if type_args.is_empty() {
                        None
                    } else {
                        Some(type_args.as_slice())
                    };
                    let explicit_method = if method_type_args.is_empty() {
                        None
                    } else {
                        Some(method_type_args.as_slice())
                    };
                    let supported = self.generic_structs.contains_key(name)
                        || (explicit_method.is_some()
                            && (self.all_structs.contains_key(name)
                                || self.all_enums.contains_key(name)));
                    let handled = if rest.len() == 1 && supported {
                        self.try_generic_assoc_fn_call(
                            name,
                            &rest[0],
                            explicit_impl,
                            explicit_method,
                            args,
                            map,
                            expected.as_ref(),
                            *gspan,
                        )
                    } else {
                        None
                    };
                    if let Some((spec, mangled, params)) = handled {
                        arg_expected = Some(params);
                        Expr::Variant {
                            path: vec![spec, mangled],
                            span: *gspan,
                        }
                    } else {
                        self.rewrite_expr(callee, map)
                    }
                } else {
                    self.rewrite_expr(callee, map)
                };
                if arg_expected.is_none() {
                    arg_expected = self.instance_arg_types(&callee, map);
                }
                Expr::Call {
                    callee: Box::new(callee),
                    args: args
                        .iter()
                        .enumerate()
                        .map(|(i, a)| {
                            let exp = arg_expected.as_ref().and_then(|v| v.get(i).cloned());
                            self.rewrite_expr_expected(a, map, exp)
                        })
                        .collect(),
                    span: *span,
                }
            }
            Expr::Field { base, name, span } => Expr::Field {
                base: Box::new(self.rewrite_expr(base, map)),
                name: name.clone(),
                span: *span,
            },
            Expr::MethodCall {
                recv,
                method,
                type_args,
                args,
                span,
            } => {
                let (method_name, generic_expected) = match self.try_generic_method_call(
                    recv,
                    method,
                    type_args,
                    args,
                    map,
                    *span,
                    expected.as_ref(),
                ) {
                    Ok(Some((name, params))) => (name, Some(params)),
                    Err(()) => return Expr::Error(*span),
                    Ok(None) => match self.try_generic_trait_method_call(
                        recv,
                        method,
                        type_args,
                        args,
                        map,
                        *span,
                        expected.as_ref(),
                    ) {
                        Ok(Some((name, params))) => (name, Some(params)),
                        Err(()) => return Expr::Error(*span),
                        Ok(None) => {
                            if !type_args.is_empty() {
                                self.err(
                                    codes::METHOD_NOT_FOUND,
                                    *span,
                                    format!(
                                        "找不到可实例化的泛型方法 `{method}`（显式方法泛型实参只用于 inherent/trait 方法级泛型）"
                                    ),
                                    "去掉方法后的 `::<...>`，或为 inherent impl / trait 方法声明方法级类型参数",
                                );
                                return Expr::Error(*span);
                            }
                            (method.clone(), None)
                        }
                    },
                };
                let marg_expected =
                    generic_expected.or_else(|| self.method_arg_expected_types(recv, method, map));
                Expr::MethodCall {
                    recv: Box::new(self.rewrite_expr(recv, map)),
                    method: method_name,
                    type_args: Vec::new(),
                    args: args
                        .iter()
                        .enumerate()
                        .map(|(i, a)| {
                            let exp = marg_expected.as_ref().and_then(|v| v.get(i).cloned());
                            self.rewrite_expr_expected(a, map, exp)
                        })
                        .collect(),
                    span: *span,
                }
            }
            Expr::Index { base, index, span } => Expr::Index {
                base: Box::new(self.rewrite_expr(base, map)),
                index: Box::new(self.rewrite_expr(index, map)),
                span: *span,
            },
            Expr::Slice {
                base,
                start,
                end,
                span,
            } => Expr::Slice {
                base: Box::new(self.rewrite_expr(base, map)),
                start: start.as_ref().map(|s| Box::new(self.rewrite_expr(s, map))),
                end: end.as_ref().map(|e| Box::new(self.rewrite_expr(e, map))),
                span: *span,
            },
            Expr::Paren(inner) => Expr::Paren(Box::new(self.rewrite_expr(inner, map))),
            Expr::FormatStr { parts, span } => Expr::FormatStr {
                parts: parts
                    .iter()
                    .map(|p| match p {
                        ast::FormatPart::Lit(s) => ast::FormatPart::Lit(s.clone()),
                        ast::FormatPart::Named(n) => ast::FormatPart::Named(n.clone()),
                        ast::FormatPart::Interp { expr, spec } => ast::FormatPart::Interp {
                            expr: Box::new(self.rewrite_expr(expr, map)),
                            spec: *spec,
                        },
                    })
                    .collect(),
                span: *span,
            },
            Expr::Repeat { value, count, span } => Expr::Repeat {
                value: Box::new(self.rewrite_expr(value, map)),
                count: Box::new(self.rewrite_expr(count, map)),
                span: *span,
            },
            Expr::ArrayLit { elems, span } => Expr::ArrayLit {
                elems: elems.iter().map(|x| self.rewrite_expr(x, map)).collect(),
                span: *span,
            },
            Expr::Tuple { elems, span } => Expr::Tuple {
                elems: elems.iter().map(|x| self.rewrite_expr(x, map)).collect(),
                span: *span,
            },
            // GL-11a（2027-01-01）：裸 `Enum::Variant`/`Type::assoc` 路径按类型默认值实例化。
            Expr::Variant { path, span } => {
                if let Some(root) = path.first() {
                    if let Some(en) = self.generic_enums.get(root).copied() {
                        if let Some(Type::Generic { name, args }) = expected
                            .as_ref()
                            .map(|t| self.normalize_instance_type(t, 0))
                        {
                            if name.as_str() == root.as_str() && args.len() == en.type_params.len()
                            {
                                if let Some(spec) = self.request_type_instance(root, &args, *span) {
                                    let mut p = vec![spec];
                                    p.extend(path[1..].iter().cloned());
                                    return Expr::Variant {
                                        path: p,
                                        span: *span,
                                    };
                                }
                            }
                        }
                    }
                }
                Expr::Variant {
                    path: self.rewrite_bare_generic_path(path, *span),
                    span: *span,
                }
            }
            Expr::Match {
                scrutinee,
                arms,
                span,
            } => {
                let scrut_ty = self.infer_expr_type(scrutinee, map);
                let scrutinee = self.rewrite_expr(scrutinee, map);
                let arms = arms
                    .iter()
                    .map(|a| self.rewrite_arm(a, map, scrut_ty.as_ref()))
                    .collect();
                Expr::Match {
                    scrutinee: Box::new(scrutinee),
                    arms,
                    span: *span,
                }
            }
            Expr::Try { expr, span } => Expr::Try {
                expr: Box::new(self.rewrite_expr(expr, map)),
                span: *span,
            },
            Expr::Closure {
                params,
                ret,
                body,
                span,
            } => Expr::Closure {
                params: params
                    .iter()
                    .map(|(n, t)| (n.clone(), self.ty(t, map)))
                    .collect(),
                ret: Box::new(self.ty(ret, map)),
                body: Box::new(self.rewrite_block(body, map)),
                span: *span,
            },
            Expr::Block { block, span } => Expr::Block {
                block: Box::new(self.rewrite_block(block, map)),
                span: *span,
            },
            Expr::Asm(asm) => {
                let mut a2 = asm.clone();
                for op in &mut a2.operands {
                    match op {
                        ast::AsmOperand::In { expr, .. } => {
                            *expr = self.rewrite_expr(expr, map);
                        }
                        ast::AsmOperand::Out { place, .. } => {
                            *place = self.rewrite_expr(place, map);
                        }
                        ast::AsmOperand::InOut { place, expr, .. } => {
                            *place = self.rewrite_expr(place, map);
                            *expr = self.rewrite_expr(expr, map);
                        }
                        ast::AsmOperand::LateOut { place, .. } => {
                            *place = self.rewrite_expr(place, map);
                        }
                        ast::AsmOperand::Clobber(_) => {}
                    }
                }
                Expr::Asm(a2)
            }
            Expr::Error(s) => Expr::Error(*s),
        }
    }

    /// 2027-01-03 GL-11c R12：泛型 trait 默认方法——在单态化时按 trait 形参→实参替换后，
    /// 为缺少同名方法的 impl 补齐默认方法。仅处理方法级非泛型默认方法；显式 impl 方法
    /// 优先；const 形参值进入 `cur_consts` 供 body 内路径替换。
    fn injected_trait_defaults(
        &mut self,
        base: &str,
        raw_trait_args: &[Type],
        existing: &[FnDecl],
        map: &HashMap<String, Type>,
    ) -> Vec<FnDecl> {
        let Some(tpl) = self.generic_traits.get(base).copied() else {
            return Vec::new();
        };
        let outer_consts = self.cur_consts.clone();
        let args: Vec<Type> = if raw_trait_args.is_empty() {
            match self.trait_default_args(base, map) {
                Some(a) => a,
                None => return Vec::new(),
            }
        } else {
            raw_trait_args
                .iter()
                .map(|a| self.subst_type_consts(&subst_type(a, map), &outer_consts))
                .collect()
        };
        if tpl.type_params.len() != args.len() {
            return Vec::new();
        }
        let mut tmap = map.clone();
        for (p, a) in tpl.type_params.iter().zip(args.iter()) {
            if !p.is_const {
                tmap.insert(p.name.clone(), a.clone());
            }
        }
        let (_, consts, suffixes) = self.type_consts(&tpl.type_params, &args);
        let prev_consts = std::mem::take(&mut self.cur_consts);
        let prev_suffixes = std::mem::take(&mut self.cur_const_suffixes);
        self.cur_consts = consts;
        self.cur_const_suffixes = suffixes;
        let mut out = Vec::new();
        for m in &tpl.methods {
            if !m.type_params.is_empty() || existing.iter().any(|x| x.name == m.name) {
                continue;
            }
            let Some(body) = m.body.clone() else {
                continue;
            };
            let fd = FnDecl {
                attrs: Vec::new(),
                type_params: Vec::new(),
                is_const: false,
                is_unsafe: m.is_unsafe,
                abi: None,
                name: m.name.clone(),
                receiver: m.receiver,
                params: m.params.clone(),
                ret: m.ret.clone(),
                body,
                is_decl: false,
                span: m.span,
            };
            out.push(self.rewrite_fn(&fd, &tmap, &m.name));
        }
        self.cur_consts = prev_consts;
        self.cur_const_suffixes = prev_suffixes;
        out
    }

    fn rewrite_impl(&mut self, imp: &ImplDecl, map: &HashMap<String, Type>) -> Option<ImplDecl> {
        self.ctx_span = imp.span;
        let trait_base = imp.trait_name.clone();
        let trait_name = match &imp.trait_name {
            Some(base) => Some(self.concrete_trait_name(base, &imp.trait_args, map, imp.span)?),
            None => None,
        };
        let self_ty = self.ty(&imp.self_ty, map);
        let saved_self = self.current_self_ty.replace(self_ty.clone());
        let mut methods: Vec<FnDecl> = imp
            .methods
            .iter()
            .filter(|m| m.type_params.is_empty())
            .map(|m| self.rewrite_fn(m, map, &m.name))
            .collect();
        if let Some(base) = &trait_base {
            if self.generic_traits.contains_key(base.as_str()) {
                let defaults = self.injected_trait_defaults(base, &imp.trait_args, &methods, map);
                methods.extend(defaults);
            }
        }
        self.current_self_ty = saved_self;
        Some(ImplDecl {
            attrs: imp.attrs.clone(),
            type_params: Vec::new(),
            trait_name,
            trait_args: Vec::new(),
            self_ty,
            methods,
            span: imp.span,
        })
    }

    fn rewrite_trait(&mut self, t: &TraitDecl, map: &HashMap<String, Type>) -> TraitDecl {
        TraitDecl {
            attrs: t.attrs.clone(),
            name: t.name.clone(),
            type_params: Vec::new(),
            methods: t
                .methods
                .iter()
                .filter(|m| m.type_params.is_empty())
                .map(|m| ast::MethodSig {
                    name: m.name.clone(),
                    is_unsafe: m.is_unsafe,
                    body: m.body.clone(),
                    type_params: Vec::new(),
                    receiver: m.receiver,
                    params: m
                        .params
                        .iter()
                        .map(|p| ast::Param {
                            name: p.name.clone(),
                            ty: self.ty(&p.ty, map),
                            span: p.span,
                        })
                        .collect(),
                    ret: m.ret.as_ref().map(|x| self.ty(x, map)),
                    span: m.span,
                })
                .collect(),
            span: t.span,
        }
    }

    /// 把按需生成的方法级泛型 trait 方法实例合并进已输出的 trait 声明与 trait impl：
    /// trait 侧补具体 `MethodSig`（`m$<args>`），impl 侧补对应具体方法体。
    fn finalize_trait_method_instances(&mut self, items: &mut Vec<Item>) {
        if self.generated_trait_method_sigs.is_empty()
            && self.generated_trait_impl_methods.is_empty()
        {
            return;
        }
        let sigs = std::mem::take(&mut self.generated_trait_method_sigs);
        let impl_methods = std::mem::take(&mut self.generated_trait_impl_methods);
        for item in items.iter_mut().chain(self.generated_traits.iter_mut()) {
            if let Item::Trait(t) = item {
                if let Some(list) = sigs.get(&t.name) {
                    for sig in list {
                        if !t.methods.iter().any(|m| m.name == sig.name) {
                            t.methods.push(sig.clone());
                        }
                    }
                }
            }
        }
        for item in items.iter_mut().chain(self.generated_impls.iter_mut()) {
            if let Item::Impl(imp) = item {
                if let Some(trait_name) = &imp.trait_name {
                    for (tn, self_ty, method) in &impl_methods {
                        if tn == trait_name
                            && *self_ty == imp.self_ty
                            && !imp.methods.iter().any(|m| m.name == method.name)
                        {
                            imp.methods.push(method.clone());
                        }
                    }
                }
            }
        }
    }

    fn rewrite_struct(&mut self, st: &StructDecl, map: &HashMap<String, Type>) -> StructDecl {
        self.ctx_span = st.span;
        StructDecl {
            attrs: st.attrs.clone(),
            name: st.name.clone(),
            type_params: st.type_params.clone(),
            fields: st
                .fields
                .iter()
                .map(|f| ast::FieldDecl {
                    name: f.name.clone(),
                    ty: self.ty(&f.ty, map),
                    // OQ-U-05：位宽表达式里的 const 泛型参数（`struct S<const N: usize> { f: u8 : N }`）
                    // 与数组长度同源替换（`self.cur_consts`；`N + 1`/`8 - N` 等表达式递归替换）。
                    bit_width: f.bit_width.clone().map(|w| self.rewrite_expr(&w, map)),
                    span: f.span,
                })
                .collect(),
            span: st.span,
        }
    }

    fn rewrite_enum(&mut self, en: &ast::EnumDecl, map: &HashMap<String, Type>) -> ast::EnumDecl {
        ast::EnumDecl {
            attrs: en.attrs.clone(),
            name: en.name.clone(),
            type_params: en.type_params.clone(),
            variants: en
                .variants
                .iter()
                .map(|v| ast::VariantDecl {
                    name: v.name.clone(),
                    fields: v.fields.iter().map(|t| self.ty(t, map)).collect(),
                    span: v.span,
                })
                .collect(),
            span: en.span,
        }
    }

    /// 处理一个非泛型项（重写体/类型；GenericPath 触发实例化）。泛型模板返回 None。
    fn rewrite_item(&mut self, item: &Item, map: &HashMap<String, Type>) -> Option<Item> {
        let empty = HashMap::new();
        let m = if map.is_empty() { &empty } else { map };
        match item {
            Item::Use(u) => Some(Item::Use(u.clone())),
            Item::Fn(f) => {
                if !f.type_params.is_empty() {
                    // GL-11a（2027-01-01）：函数类型参数默认值已支持——显式 turbofish 覆盖；裸调用 `f(...)`
                    // 裸调用先按实参轻量推断类型实参、再套用尾部默认值（见 `implicit_generic_fn_call`）。
                    return None;
                }
                Some(Item::Fn(self.rewrite_fn(f, m, &f.name)))
            }
            Item::Const(c) => Some(Item::Const(ast::ConstDecl {
                attrs: c.attrs.clone(),
                name: c.name.clone(),
                ty: self.ty(&c.ty, m),
                value: self.rewrite_expr(&c.value, m),
                span: c.span,
            })),
            Item::Static {
                name,
                ty,
                init,
                mutable,
                attrs,
                span,
            } => Some(Item::Static {
                name: name.clone(),
                ty: self.ty(ty, m),
                init: self.rewrite_expr(init, m),
                mutable: *mutable,
                attrs: attrs.clone(),
                span: *span,
            }),
            Item::Struct(s) => {
                if !s.type_params.is_empty() {
                    // GL-04b S2/S5：泛型 struct 模板不进入输出（按需实例化）；约束在实例化时校验。
                    return None;
                }
                Some(Item::Struct(self.rewrite_struct(s, m)))
            }
            Item::Enum(e) => {
                if !e.type_params.is_empty() {
                    // GL-04b S4/S5：泛型 enum 模板不进入输出（按需实例化）；约束在实例化时校验。
                    return None;
                }
                Some(Item::Enum(self.rewrite_enum(e, m)))
            }
            Item::Trait(t) => {
                if !t.type_params.is_empty() {
                    // 泛型 trait 模板不直接进入输出；按 impl/bound 需要实例化为 Trait$args。
                    return None;
                }
                Some(Item::Trait(self.rewrite_trait(t, m)))
            }
            Item::Impl(imp) => {
                if !imp.type_params.is_empty() {
                    // GL-11a：impl 类型参数默认值没有可绑定的缺省位置（由 self 类型反推），明确拒绝。
                    if let Some(p) = imp.type_params.iter().find(|p| p.default_ty.is_some()) {
                        self.err(
                            codes::UNSUPPORTED,
                            p.span,
                            format!("impl 的类型参数 `{}` 带默认值：impl 类型参数默认值暂不支持", p.name),
                            "去掉 impl 类型参数默认值；默认值用于泛型 struct/enum 类型位置（`W`/`W(..)`）",
                        );
                        return Some(Item::Error);
                    }
                    // GL-04b S3/S5：泛型 impl 模板（按泛型类型实例化；约束在实例化时校验）
                    if !matches!(imp.self_ty, Type::Generic { .. }) {
                        self.err(
                            codes::UNSUPPORTED,
                            imp.span,
                            "泛型 impl 的类型参数必须出现在 self 类型上（`impl<T> Pair<T> { ... }` / `impl<T> Trait for Pair<T>`）".to_string(),
                            "写成 `impl<T> Pair<T>`；无泛型参数的类型用普通 impl",
                        );
                        return Some(Item::Error);
                    }
                    return None;
                }
                Some(Item::Impl(self.rewrite_impl(imp, m)?))
            }
            Item::Error => Some(Item::Error),
        }
    }

    fn instantiate_queue(&mut self) {
        loop {
            let mut progressed = false;
            while let Some((base, spec, args, _span)) = self.queue.pop_front() {
                let Some(tpl) = self.generics.get(base.as_str()).copied() else {
                    continue;
                };
                // 属性限制：入口/中断/no_mangle 的符号名不能带实例后缀
                if let Some(a) = tpl
                    .attrs
                    .iter()
                    .find(|a| matches!(a.name.as_str(), "entry" | "interrupt" | "no_mangle"))
                {
                    self.diags.push(
                        Diagnostic::error(
                            codes::ATTR_UNSUPPORTED,
                            a.span,
                            format!(
                                "泛型函数不能带 `#[{}]`（实例符号名需带类型实参后缀）",
                                a.name
                            ),
                        )
                        .with_help("去掉该属性；入口/中断/no_mangle 只能是具体函数"),
                    );
                    continue;
                }
                let (map, consts, suffixes) = self.type_consts(&tpl.type_params, &args);
                self.cur_consts = consts;
                self.cur_const_suffixes = suffixes;
                let nf = self.rewrite_fn(tpl, &map, &spec);
                // S5：IR 体量预算（估算：Debug 文本长度 ×2 + 64；可用 MAN_MONO_MAX_BYTES 覆盖，默认 8MiB）
                let est = format!("{nf:?}").len() * 2 + 64;
                if !self.charge_bytes(est, _span) {
                    progressed = true;
                    continue;
                }
                self.generated.push(Item::Fn(nf));
                progressed = true;
            }
            // S2/S3：泛型 struct 实例（按需；字段里的嵌套泛型 struct 会继续入队）
            while let Some((base, spec, args, _span)) = self.ty_queue.pop_front() {
                let Some(tpl) = self.generic_structs.get(base.as_str()).copied() else {
                    continue;
                };
                let (map, consts, suffixes) = self.type_consts(&tpl.type_params, &args);
                self.cur_consts = consts;
                self.cur_const_suffixes = suffixes;
                self.ctx_span = tpl.span;
                let fields: Vec<ast::FieldDecl> = tpl
                    .fields
                    .iter()
                    .map(|f| ast::FieldDecl {
                        name: f.name.clone(),
                        ty: self.ty(&f.ty, &map),
                        // OQ-U-05：泛型 struct 实例化时替换位宽里的 const 泛型参数（与上同源）。
                        bit_width: f.bit_width.clone().map(|w| self.rewrite_expr(&w, &map)),
                        span: f.span,
                    })
                    .collect();
                self.inst_types.insert(
                    spec.clone(),
                    InstType {
                        is_enum: false,
                        fields: fields.iter().map(|f| f.ty.clone()).collect(),
                    },
                );
                self.generated_types.push(Item::Struct(StructDecl {
                    attrs: tpl.attrs.clone(),
                    name: spec.clone(),
                    type_params: Vec::new(),
                    fields,
                    span: tpl.span,
                }));
                // S3：为这个具体类型实例生成匹配的泛型 impl（固有/trait）
                self.instantiate_impls_for(&base, &spec, &args);
                progressed = true;
            }
            // S4：泛型 enum 实例（按需；变体 payload 里的嵌套泛型继续入队）
            while let Some((base, spec, args, _span)) = self.enum_queue.pop_front() {
                let Some(tpl) = self.generic_enums.get(base.as_str()).copied() else {
                    continue;
                };
                let (map, consts, suffixes) = self.type_consts(&tpl.type_params, &args);
                self.cur_consts = consts;
                self.cur_const_suffixes = suffixes;
                self.ctx_span = tpl.span;
                let variants: Vec<ast::VariantDecl> = tpl
                    .variants
                    .iter()
                    .map(|v| ast::VariantDecl {
                        name: v.name.clone(),
                        fields: v.fields.iter().map(|t| self.ty(t, &map)).collect(),
                        span: v.span,
                    })
                    .collect();
                self.inst_types.insert(
                    spec.clone(),
                    InstType {
                        is_enum: true,
                        fields: variants
                            .iter()
                            .flat_map(|v| v.fields.iter().cloned())
                            .collect(),
                    },
                );
                self.generated_types.push(Item::Enum(ast::EnumDecl {
                    attrs: tpl.attrs.clone(),
                    name: spec.clone(),
                    type_params: Vec::new(),
                    variants,
                    span: tpl.span,
                }));
                self.instantiate_impls_for(&base, &spec, &args);
                progressed = true;
            }
            if !progressed {
                break;
            }
        }
    }

    /// self 类型模式匹配：`impl<T> Pair<T, T>` / `impl<T> Pair<T, i64>` / `impl<const N: usize> Buffer<N>`
    /// 对一个具体实例（类型实参 + const 实参）求绑定；不匹配返回 None。
    fn match_impl_pattern(
        &self,
        tpl: &ImplDecl,
        base_tparams: &[ast::TypeParam],
        args: &[Type],
    ) -> Option<(HashMap<String, Type>, HashMap<String, ConstArgValue>)> {
        let Type::Generic { args: pats, .. } = &tpl.self_ty else {
            return None;
        };
        if pats.len() != args.len() {
            return None;
        }
        let mut map: HashMap<String, Type> = HashMap::new();
        let mut consts: HashMap<String, ConstArgValue> = HashMap::new();
        for ((pat, actual), btp) in pats.iter().zip(args.iter()).zip(base_tparams.iter()) {
            if btp.is_const {
                let kind = const_param_kind(btp);
                let actual_v = match actual {
                    Type::Const(e) => match kind {
                        ConstParamKind::Bool => ConstArgValue::Bool(const_bool_literal(e)?),
                        ConstParamKind::Char => ConstArgValue::Char(const_char_literal(e)?),
                        ConstParamKind::Usize
                        | ConstParamKind::U8
                        | ConstParamKind::U16
                        | ConstParamKind::U32
                        | ConstParamKind::U64 => {
                            let v = const_int_literal(e)?;
                            if !const_uint_fits(kind, v, self.pointer_bits) {
                                return None;
                            }
                            ConstArgValue::Int(v)
                        }
                        ConstParamKind::I8
                        | ConstParamKind::I16
                        | ConstParamKind::I32
                        | ConstParamKind::I64
                        | ConstParamKind::Isize => {
                            let bits = const_kind_sint_bits(kind, self.pointer_bits).unwrap_or(64);
                            const_sint_normalize(
                                kind,
                                const_sint_literal(e, bits, kind == ConstParamKind::Isize)?,
                                self.pointer_bits,
                            )
                            .ok()?
                        }
                        ConstParamKind::F32 | ConstParamKind::F64 => {
                            let bits = const_kind_float_bits(kind).unwrap_or(64);
                            const_float_normalize(kind, const_float_literal(e, bits)?).ok()?
                        }
                        ConstParamKind::Agg => return None,
                    },
                    _ => return None,
                };
                match pat {
                    Type::Named(n)
                        if tpl.type_params.iter().any(|p| p.is_const && &p.name == n) =>
                    {
                        if let Some(prev) = consts.get(n) {
                            if !const_values_identical(kind, *prev, actual_v) {
                                return None;
                            }
                        } else {
                            consts.insert(n.clone(), actual_v);
                        }
                    }
                    Type::Const(expr) => {
                        let v = self
                            .eval_const_expr_hint(expr, &consts, 0, const_kind_float_bits(kind))
                            .ok()?;
                        let v = if const_kind_sint_bits(kind, self.pointer_bits).is_some() {
                            const_sint_normalize(kind, v, self.pointer_bits).ok()?
                        } else if const_kind_float_bits(kind).is_some() {
                            const_float_normalize(kind, v).ok()?
                        } else {
                            v
                        };
                        if !const_values_identical(kind, v, actual_v) {
                            return None;
                        }
                    }
                    Type::Named(n) => {
                        let v = self
                            .eval_const_expr_hint(
                                &Expr::Path(n.clone(), tpl.span),
                                &consts,
                                0,
                                const_kind_float_bits(kind),
                            )
                            .ok()?;
                        let v = if const_kind_sint_bits(kind, self.pointer_bits).is_some() {
                            const_sint_normalize(kind, v, self.pointer_bits).ok()?
                        } else if const_kind_float_bits(kind).is_some() {
                            const_float_normalize(kind, v).ok()?
                        } else {
                            v
                        };
                        if !const_values_identical(kind, v, actual_v) {
                            return None;
                        }
                    }
                    _ => return None,
                }
            } else {
                match pat {
                    Type::Named(n)
                        if tpl.type_params.iter().any(|p| !p.is_const && &p.name == n) =>
                    {
                        if let Some(prev) = map.get(n) {
                            if mangle_type(prev) != mangle_type(actual) {
                                return None;
                            }
                        } else {
                            map.insert(n.clone(), actual.clone());
                        }
                    }
                    Type::Const(_) => return None,
                    other => {
                        if mangle_type(other) != mangle_type(actual) {
                            return None;
                        }
                    }
                }
            }
        }
        for p in &tpl.type_params {
            if p.is_const {
                if !consts.contains_key(&p.name) {
                    return None;
                }
            } else if !map.contains_key(&p.name) {
                return None;
            }
        }
        Some((map, consts))
    }

    /// GL-04b S3：为具体类型实例 `ty_base$args` 生成匹配的泛型 impl 具体版本。
    fn instantiate_impls_for(&mut self, ty_base: &str, ty_spec: &str, ty_args: &[Type]) {
        let (base_tparams, is_builtin) =
            if let Some(st) = self.generic_structs.get(ty_base).copied() {
                (st.type_params.clone(), false)
            } else if let Some(en) = self.generic_enums.get(ty_base).copied() {
                (en.type_params.clone(), false)
            } else if let Some(ps) = builtin_generic_params(ty_base) {
                (ps, true)
            } else {
                return;
            };
        let templates: Vec<&'a ImplDecl> = self.generic_impls.clone();
        for tpl in templates {
            let Type::Generic { name, .. } = &tpl.self_ty else {
                continue;
            };
            if name != ty_base {
                continue;
            }
            let Some((map, consts)) = self.match_impl_pattern(tpl, &base_tparams, ty_args) else {
                continue;
            };
            // 2027-01-02 GL-11a：约束不满足的泛型 impl 模板只是不适用 → 静默跳过
            // （覆盖 T 由另一个不重叠的具体 impl 提供时，不再误报 E-TRAIT-BOUND）。
            if tpl.type_params.iter().any(|p| !p.bounds.is_empty())
                && !self.bounds_satisfied(&tpl.type_params, &map)
            {
                continue;
            }
            let trait_name = match &tpl.trait_name {
                Some(base) => {
                    let trait_args: Vec<Type> = tpl
                        .trait_args
                        .iter()
                        .map(|a| self.subst_type_consts(&subst_type(a, &map), &consts))
                        .collect();
                    let Some(spec) = self.concrete_trait_name(base, &trait_args, &map, tpl.span)
                    else {
                        continue;
                    };
                    Some(spec)
                }
                None => None,
            };
            if is_builtin {
                let key = (
                    tpl as *const ImplDecl as usize,
                    format!(
                        "{}${}",
                        ty_base,
                        ty_args
                            .iter()
                            .map(mangle_type)
                            .collect::<Vec<_>>()
                            .join("$")
                    ),
                );
                if !self.instantiated_builtin_impls.insert(key) {
                    continue;
                }
            }
            self.instantiated_generic_impls
                .insert(tpl as *const ImplDecl as usize);
            let savemap = std::mem::take(&mut self.cur_consts);
            let savesuffixes = std::mem::take(&mut self.cur_const_suffixes);
            self.cur_consts = consts;
            for p in &tpl.type_params {
                if p.is_const && self.cur_consts.contains_key(&p.name) {
                    let kind = const_param_kind(p);
                    if const_kind_is_int(kind) {
                        self.cur_const_suffixes
                            .insert(p.name.clone(), const_kind_name(kind));
                    }
                }
            }
            let impl_self_ty = if is_builtin {
                Type::Generic {
                    name: ty_base.to_string(),
                    args: ty_args.to_vec(),
                }
            } else {
                Type::Named(ty_spec.to_string())
            };
            let saved_self = self.current_self_ty.replace(impl_self_ty.clone());
            let mut methods = Vec::new();
            for m in &tpl.methods {
                if !m.type_params.is_empty() {
                    continue;
                }
                let nf = self.rewrite_fn(m, &map, &m.name);
                methods.push(nf);
            }
            if let Some(base) = tpl.trait_name.as_deref() {
                if self.generic_traits.contains_key(base) {
                    let defaults =
                        self.injected_trait_defaults(base, &tpl.trait_args, &methods, &map);
                    methods.extend(defaults);
                }
            }
            self.current_self_ty = saved_self;
            self.cur_consts = savemap;
            self.cur_const_suffixes = savesuffixes;
            self.generated_impls.push(Item::Impl(ImplDecl {
                attrs: tpl.attrs.clone(),
                type_params: Vec::new(),
                trait_name,
                trait_args: Vec::new(),
                self_ty: impl_self_ty,
                methods,
                span: tpl.span,
            }));
        }
    }
}

// ============================================================================
// 2027-01-02 GL-11a：trait impl coherence（声明期检查）＋ 泛型约束声明期校验。
//
// coherence：同 trait 的两个 impl，其 Self 模式若能统一（存在类型/const 实参替换使
// 二者覆盖同一具体类型）→ 重叠（`E-RESOLVE-DUPLICATE`）。覆盖泛型类型参数、const
// 泛型参数与 const 表达式变元、嵌套泛型、引用/指针/数组/元组/函数类型；impl 类型
// 形参的内建约束（Copy/Send/Sync）用于排除实际不相交的绑定（例如
// `impl<T: Copy> Trait for Wrap<T>` 与 `impl Trait for Wrap<String>` 不重叠）。
// 用户 trait bound 支持已声明的非泛型 trait（`type_implements_trait` 求解）；泛型 trait 声明/约束仍拒绝。
// ============================================================================

#[derive(Clone)]
enum CoTerm {
    /// 类型形参变元（side, 参数名）。
    TyVar(u8, String),
    /// const 形参变元（side, 参数名, 声明种类）。
    ConstVar(u8, String, ConstParamKind),
    /// 闭合 const 表达式的求值结果。
    ConstVal(ConstArgValue),
    /// 闭合但无法求值 / 含 const 变元的表达式（保守：与任意 const 值可重叠）。
    ConstOpen,
    Never,
    Scalar(ast::ScalarTy),
    Ref(bool, Box<CoTerm>),
    Ptr(bool, Box<CoTerm>),
    Named(String),
    Cap(Box<CoTerm>),
    Array(Box<CoTerm>, Box<CoTerm>),
    Slice(Box<CoTerm>),
    Atomic(u16),
    Str,
    String,
    Fn(Vec<CoTerm>, Box<CoTerm>, bool),
    Generic(String, Vec<CoTerm>),
    Dyn(String),
    DynFn(Vec<CoTerm>, Box<CoTerm>),
    Tuple(Vec<CoTerm>),
    Error,
}

impl<'a> Mono<'a> {
    /// 2027-01-02 GL-11a：泛型声明的约束列表允许内建 Copy/Send/Sync 或已声明的非泛型 trait；
    /// 未知 trait / 泛型 trait 约束在声明期即报 `E-UNSUPPORTED`（未实例化也不静默）。
    fn check_decl_bounds(&mut self, items: &[Item]) {
        let trait_names = self.trait_names.clone();
        let generic_trait_names = self.generic_trait_names.clone();
        let generic_trait_defaults: HashSet<String> = generic_trait_names
            .iter()
            .filter(|name| self.trait_default_args(name, &HashMap::new()).is_some())
            .cloned()
            .collect();
        let mut bad: Vec<(Span, String, ast::TraitBound, &'static str)> = Vec::new();
        let mut scan = |tps: &[ast::TypeParam]| {
            for p in tps {
                for b in &p.bounds {
                    let bname = b.name.as_str();
                    if matches!(bname, "Copy" | "Send" | "Sync") {
                        if !b.args.is_empty() {
                            bad.push((
                                p.span,
                                p.name.clone(),
                                b.clone(),
                                "内建约束 Copy/Send/Sync 不接受泛型实参",
                            ));
                        }
                    } else if trait_names.contains(bname) {
                        if !b.args.is_empty() {
                            bad.push((
                                p.span,
                                p.name.clone(),
                                b.clone(),
                                "非泛型 trait 不接受泛型实参",
                            ));
                        }
                    } else if generic_trait_names.contains(bname)
                        && b.args.is_empty()
                        && !generic_trait_defaults.contains(bname)
                    {
                        bad.push((
                            p.span,
                            p.name.clone(),
                            b.clone(),
                            "泛型 trait bound 缺少实参且无可用默认值（缺省或常量求值失败）",
                        ));
                    } else if !generic_trait_names.contains(bname) {
                        bad.push((p.span, p.name.clone(), b.clone(), "trait 未声明"));
                    }
                }
            }
        };
        for item in items {
            match item {
                Item::Fn(f) => scan(&f.type_params),
                Item::Struct(s) => scan(&s.type_params),
                Item::Enum(e) => scan(&e.type_params),
                Item::Impl(imp) => {
                    scan(&imp.type_params);
                    for m in &imp.methods {
                        scan(&m.type_params);
                    }
                }
                Item::Trait(t) => {
                    scan(&t.type_params);
                    for m in &t.methods {
                        scan(&m.type_params);
                    }
                }
                _ => {}
            }
        }
        for (span, name, bound, why) in bad {
            let btext = self.bound_display(&bound, &HashMap::new());
            self.err(
                codes::UNSUPPORTED,
                span,
                format!("泛型约束 `{name}: {btext}` 尚未支持：{why}"),
                "可用内建 Copy/Send/Sync，或引用已声明 trait 并按声明写实参；未知 trait/实参数不匹配仍拒绝",
            );
        }
    }

    /// 泛型声明（函数/struct/enum/impl）的类型参数默认值只能引用前面已绑定的类型参数。
    /// 声明期检查，避免隐式实参推断覆盖掉默认值后让非法前向引用漏检
    /// 2027-01-01 GL-04b：同一泛型参数列表内类型/const 形参名必须唯一（未实例化也报）。
    fn check_decl_type_param_dups(&mut self, items: &[Item]) {
        let mut bad: Vec<(Span, String, String)> = Vec::new();
        let mut scan = |owner: &str, tps: &[ast::TypeParam]| {
            for (i, p) in tps.iter().enumerate() {
                if tps[..i].iter().any(|q| q.name == p.name) {
                    bad.push((p.span, owner.to_string(), p.name.clone()));
                }
            }
        };
        for item in items {
            match item {
                Item::Fn(f) => scan(&f.name, &f.type_params),
                Item::Struct(s) => scan(&s.name, &s.type_params),
                Item::Enum(e) => scan(&e.name, &e.type_params),
                Item::Impl(imp) => {
                    scan("impl", &imp.type_params);
                    for m in &imp.methods {
                        scan(&m.name, &m.type_params);
                    }
                }
                Item::Trait(t) => {
                    scan(&t.name, &t.type_params);
                    for m in &t.methods {
                        scan(&m.name, &m.type_params);
                    }
                }
                _ => {}
            }
        }
        for (span, owner, name) in bad {
            self.err(
                codes::DUPLICATE_ITEM,
                span,
                format!("泛型 `{owner}` 的类型参数 `{name}` 重复定义"),
                "同一泛型参数列表里名字必须唯一；改掉重复的形参名",
            );
        }
    }

    /// 2027-01-02 GL-04b：trait 方法的接收者标签（轻量签名检查诊断用）。
    fn trait_recv_label(r: Option<ast::Receiver>) -> &'static str {
        match r {
            None => "无接收者",
            Some(ast::Receiver::Value) => "`self`",
            Some(ast::Receiver::Ref) => "`&self`",
            Some(ast::Receiver::RefMut) => "`&mut self`",
        }
    }

    /// 2027-01-02 GL-04b：把 `None`/`()` 返回统一成 `()` 类型，普通返回值原样。
    fn unit_ret_type(r: &Option<Type>) -> Type {
        match r {
            None => Type::Tuple(Vec::new()),
            Some(Type::Tuple(v)) if v.is_empty() => Type::Tuple(Vec::new()),
            Some(t) => t.clone(),
        }
    }

    /// 2027-01-02 GL-04b：轻量签名比较的安全门槛——含 const 表达式/数组长度/`dyn Trait` 实参的
    /// 类型不做结构性比较（const 表达式替换或 `dyn` trait 实参替换不在本轻量路径内，保守跳过）。
    fn type_compare_safe(t: &Type) -> bool {
        match t {
            Type::Array { .. } | Type::Const(_) | Type::Dyn { .. } => false,
            Type::Ref { inner, .. }
            | Type::Ptr { inner, .. }
            | Type::Cap(inner)
            | Type::Slice { elem: inner } => Self::type_compare_safe(inner),
            Type::Fn { params, ret, .. } | Type::DynFn { params, ret } => {
                params.iter().all(Self::type_compare_safe) && Self::type_compare_safe(ret)
            }
            Type::Generic { args, .. } => args.iter().all(Self::type_compare_safe),
            Type::Tuple(items) => items.iter().all(Self::type_compare_safe),
            _ => true,
        }
    }

    /// 2027-01-01 GL-04b：未实例化泛型模板的轻量检查（不生成实例；补做与具体实参无关的结构检查）。
    /// 已实例化模板由生成实例走既有 resolve/check，避免重复诊断。检查项：未实例化泛型 fn 与
    /// inherent impl 方法的重复参数名/循环外 break·continue；未实例化泛型 struct/enum 的重复
    /// 字段/变体；未实例化泛型 impl 的重复方法名。完整类型/借用检查仍需实例化。
    fn check_uninstantiated_generic_templates(&mut self, items: &[Item]) {
        let instantiated_fns: HashSet<String> = self
            .inst_fn_sources
            .values()
            .map(|(b, _)| b.clone())
            .chain(self.dedup.keys().map(|(b, _)| b.clone()))
            .collect();
        let instantiated_types: HashSet<String> = self
            .inst_type_sources
            .values()
            .map(|(b, _)| b.clone())
            .chain(self.ty_dedup.keys().map(|(b, _)| b.clone()))
            .collect();
        // 2027-01-02 GL-04b：未实例化泛型模板的未知类型名轻量检查（内建/已声明类型 + 类型形参）。
        let mut known_named: HashSet<String> = self
            .all_structs
            .keys()
            .chain(self.all_enums.keys())
            .cloned()
            .collect();
        for n in [
            "CriticalSection",
            "File",
            "Path",
            "Stdout",
            "Stderr",
            "Stdin",
            "IoError",
            "AtomicUsize",
        ] {
            known_named.insert(n.to_string());
        }
        let mut known_generic: HashSet<String> = known_named.clone();
        for n in [
            "Result",
            "Option",
            "Vec",
            "Box",
            "HashMap",
            "UserPtr",
            "UserSlice",
            "Volatile",
            "Mmio",
            "Shared",
            "SpinLock",
            "Once",
            "AtomicPtr",
            "Rc",
            "Arc",
            "RcWeak",
            "ArcWeak",
        ] {
            known_generic.insert(n.to_string());
        }
        let mut known_traits: HashSet<String> = self
            .trait_names
            .iter()
            .chain(self.generic_trait_names.iter())
            .cloned()
            .collect();
        known_traits.insert("Drop".to_string());
        // 2027-01-02 GL-04b：未实例化泛型模板里对已声明 struct 字段/元组结构体元数与
        // 已声明 enum 变体名的轻量检查数据（与具体泛型实参无关；泛型 struct 的字段名/元数同样已知）。
        let struct_fields: HashMap<String, Vec<String>> = self
            .all_structs
            .iter()
            .map(|(n, s)| {
                (
                    n.clone(),
                    s.fields.iter().map(|f| f.name.clone()).collect::<Vec<_>>(),
                )
            })
            .collect();
        let enum_variants: HashMap<String, Vec<String>> = self
            .all_enums
            .iter()
            .map(|(n, e)| {
                (
                    n.clone(),
                    e.variants
                        .iter()
                        .map(|v| v.name.clone())
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        // 2027-01-02 GL-04b：已知类型可用的关联函数（无接收者方法；inherent 与 trait impl 均算）。
        let mut assoc_fns: HashMap<String, Vec<String>> = HashMap::new();
        for imp in self
            .all_inherent_impls
            .iter()
            .chain(self.trait_impls.iter())
        {
            let root = match &imp.self_ty {
                Type::Named(n) => Some(n.clone()),
                Type::Generic { name, .. } => Some(name.clone()),
                _ => None,
            };
            let Some(root) = root else {
                continue;
            };
            for m in &imp.methods {
                if m.receiver.is_none() {
                    let entry = assoc_fns.entry(root.clone()).or_default();
                    if !entry.contains(&m.name) {
                        entry.push(m.name.clone());
                    }
                }
            }
        }
        let mut diags: Vec<(Span, &'static str, String, &'static str)> = Vec::new();
        // 2027-01-02 GL-04b：trait 方法名重复检查（含非泛型 trait；与是否实例化无关）。
        for t in self.all_traits.values() {
            for (i, m) in t.methods.iter().enumerate() {
                if t.methods[..i].iter().any(|q| q.name == m.name) {
                    diags.push((
                        m.span,
                        codes::DUPLICATE_ITEM,
                        format!("trait `{}` 的方法 `{}` 重复定义", t.name, m.name),
                        "trait 方法名必须唯一；删除或改名重复方法",
                    ));
                }
            }
        }
        for item in items {
            match item {
                Item::Fn(f) => {
                    if !f.type_params.is_empty()
                        && !instantiated_fns.contains(&f.name)
                        && !f.is_decl
                    {
                        collect_dup_params(&f.name, &f.params, &mut diags);
                        collect_uninstantiated_body(&f.name, &f.body, &mut diags);
                        let scope = type_param_scope(&f.type_params);
                        check_type_param_decl_types(
                            &f.type_params,
                            &f.name,
                            &scope,
                            &known_named,
                            &known_generic,
                            &known_traits,
                            &mut diags,
                        );
                        for p in &f.params {
                            push_unknown_type_diag(
                                &p.ty,
                                p.span,
                                &f.name,
                                &scope,
                                &known_named,
                                &known_generic,
                                &known_traits,
                                &mut diags,
                            );
                        }
                        if let Some(ret) = &f.ret {
                            push_unknown_type_diag(
                                ret,
                                f.span,
                                &f.name,
                                &scope,
                                &known_named,
                                &known_generic,
                                &known_traits,
                                &mut diags,
                            );
                        }
                        collect_unknown_body_types(
                            &f.body,
                            &f.name,
                            &scope,
                            &known_named,
                            &known_generic,
                            &known_traits,
                            &struct_fields,
                            &enum_variants,
                            &assoc_fns,
                            &mut diags,
                        );
                    }
                }
                Item::Struct(s) => {
                    if !s.type_params.is_empty() && !instantiated_types.contains(&s.name) {
                        let scope = type_param_scope(&s.type_params);
                        check_type_param_decl_types(
                            &s.type_params,
                            &s.name,
                            &scope,
                            &known_named,
                            &known_generic,
                            &known_traits,
                            &mut diags,
                        );
                        for fld in &s.fields {
                            push_unknown_type_diag(
                                &fld.ty,
                                fld.span,
                                &s.name,
                                &scope,
                                &known_named,
                                &known_generic,
                                &known_traits,
                                &mut diags,
                            );
                            if let Some(w) = &fld.bit_width {
                                if let Some(u) = first_unknown_expr_type_name(
                                    w,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                ) {
                                    diags.push((
                                        fld.span,
                                        codes::UNKNOWN_TYPE,
                                        format!(
                                            "未知类型 `{u}`（泛型 `{}` 的未实例化模板）",
                                            s.name
                                        ),
                                        "检查位宽表达式中的类型名拼写",
                                    ));
                                }
                            }
                        }
                        for (i, fld) in s.fields.iter().enumerate() {
                            if s.fields[..i].iter().any(|q| q.name == fld.name) {
                                diags.push((
                                    fld.span,
                                    codes::DUPLICATE_ITEM,
                                    format!(
                                        "结构体 `{}` 的字段 `{}` 重复定义（未实例化泛型模板）",
                                        s.name, fld.name
                                    ),
                                    "字段名必须唯一；删除或改名重复字段",
                                ));
                            }
                        }
                    }
                }
                Item::Enum(e) => {
                    if !e.type_params.is_empty() && !instantiated_types.contains(&e.name) {
                        let scope = type_param_scope(&e.type_params);
                        check_type_param_decl_types(
                            &e.type_params,
                            &e.name,
                            &scope,
                            &known_named,
                            &known_generic,
                            &known_traits,
                            &mut diags,
                        );
                        for v in &e.variants {
                            for t in &v.fields {
                                push_unknown_type_diag(
                                    t,
                                    v.span,
                                    &e.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &mut diags,
                                );
                            }
                        }
                        for (i, v) in e.variants.iter().enumerate() {
                            if e.variants[..i].iter().any(|q| q.name == v.name) {
                                diags.push((
                                    v.span,
                                    codes::DUPLICATE_ITEM,
                                    format!(
                                        "枚举 `{}` 的变体 `{}` 重复定义（未实例化泛型模板）",
                                        e.name, v.name
                                    ),
                                    "变体名必须唯一；删除或改名重复变体",
                                ));
                            }
                        }
                    }
                }
                Item::Impl(imp) => {
                    let impl_ptr = imp as *const ImplDecl as usize;
                    let impl_uninstantiated = if imp.type_params.is_empty() {
                        false
                    } else {
                        !self.instantiated_generic_impls.contains(&impl_ptr)
                    };
                    if impl_uninstantiated {
                        let impl_scope = type_param_scope(&imp.type_params);
                        check_type_param_decl_types(
                            &imp.type_params,
                            "impl",
                            &impl_scope,
                            &known_named,
                            &known_generic,
                            &known_traits,
                            &mut diags,
                        );
                        push_unknown_type_diag(
                            &imp.self_ty,
                            imp.span,
                            "impl",
                            &impl_scope,
                            &known_named,
                            &known_generic,
                            &known_traits,
                            &mut diags,
                        );
                        for a in &imp.trait_args {
                            push_unknown_type_diag(
                                a,
                                imp.span,
                                "impl",
                                &impl_scope,
                                &known_named,
                                &known_generic,
                                &known_traits,
                                &mut diags,
                            );
                        }
                        // 2027-01-02 GL-04b：未实例化泛型 trait impl 的 trait 名与实现方法集合轻量检查。
                        if let Some(tr) = &imp.trait_name {
                            if tr != "Drop" && !known_traits.contains(tr) {
                                diags.push((
                                    imp.span,
                                    codes::UNDEFINED_NAME,
                                    format!("找不到 trait `{tr}`（泛型 impl 的未实例化模板）"),
                                    "先声明 trait，或检查 trait 名拼写",
                                ));
                            } else if let Some(decl) = self.all_traits.get(tr) {
                                // 2027-01-02 GL-04b：trait 实参个数轻量检查（缺省无默认值/超出声明）。
                                let want_args = decl.type_params.len();
                                let got_args = imp.trait_args.len();
                                if got_args > want_args {
                                    let n_ty =
                                        decl.type_params.iter().filter(|p| !p.is_const).count();
                                    let n_const =
                                        decl.type_params.iter().filter(|p| p.is_const).count();
                                    diags.push((
                                        imp.span,
                                        codes::TYPE_MISMATCH,
                                        format!(
                                            "泛型 `{tr}` 需要 {want_args} 个泛型实参（{n_ty} 类型 + {n_const} const），这里给了 {got_args}"
                                        ),
                                        "按声明顺序写实参：类型写类型（如 `i64`），const 参数写编译期常量（如 `4`/`N`）",
                                    ));
                                } else if got_args < want_args
                                    && decl.type_params[got_args..].iter().any(|p| {
                                        if p.is_const {
                                            p.default.is_none()
                                        } else {
                                            p.default_ty.is_none()
                                        }
                                    })
                                {
                                    diags.push((
                                        imp.span,
                                        codes::UNSUPPORTED,
                                        format!(
                                            "泛型 trait `{tr}` 省略实参但无可用默认值（缺省或常量求值失败）"
                                        ),
                                        "写成 `impl Trait<i64> for Type`，或为 trait 形参补有效默认值",
                                    ));
                                }
                                for m in &imp.methods {
                                    if !decl.methods.iter().any(|tm| tm.name == m.name) {
                                        diags.push((
                                            m.span,
                                            codes::METHOD_NOT_FOUND,
                                            format!("trait `{tr}` 没有方法 `{}`", m.name),
                                            "只实现 trait 里声明过的方法；拼写/名字要一致",
                                        ));
                                    }
                                }
                                for tm in &decl.methods {
                                    if tm.body.is_some() {
                                        continue;
                                    }
                                    if !imp.methods.iter().any(|m| m.name == tm.name) {
                                        diags.push((
                                            imp.span,
                                            codes::TRAIT_METHOD_MISSING,
                                            format!(
                                                "trait `{tr}` 要求的方法 `{}` 没有实现",
                                                tm.name
                                            ),
                                            "impl 里必须实现 trait 的所有无默认实现方法",
                                        ));
                                    }
                                }
                                // 2027-01-02 GL-04b：已实现的 trait 方法做签名轻量检查（接收者、
                                // 方法级泛型参数个数、参数/返回类型按 trait 类型实参代入后比较）。
                                for m in &imp.methods {
                                    let Some(tm) = decl.methods.iter().find(|tm| tm.name == m.name)
                                    else {
                                        continue;
                                    };
                                    if m.receiver != tm.receiver {
                                        diags.push((
                                            m.span,
                                            codes::TYPE_MISMATCH,
                                            format!(
                                                "方法 `{}` 的接收者与 trait 不一致（trait 写的是 {}）",
                                                m.name,
                                                Self::trait_recv_label(tm.receiver)
                                            ),
                                            "impl 方法的接收者必须与 trait 声明一致",
                                        ));
                                    }
                                    if m.type_params.len() != tm.type_params.len() {
                                        diags.push((
                                            m.span,
                                            codes::TYPE_MISMATCH,
                                            format!(
                                                "方法 `{}` 的泛型参数个数与 trait 不一致（trait 写的是 {} 个，impl 给了 {} 个）",
                                                m.name,
                                                tm.type_params.len(),
                                                m.type_params.len()
                                            ),
                                            "impl 方法必须与 trait 声明逐参数、逐返回类型完全一致",
                                        ));
                                    }
                                    let mut tmap: HashMap<String, Type> = HashMap::new();
                                    // `Self` 在 trait 期望侧与 impl 实际侧都代表 impl 的 self 类型。
                                    tmap.insert("Self".to_string(), imp.self_ty.clone());
                                    let mut self_map: HashMap<String, Type> = HashMap::new();
                                    self_map.insert("Self".to_string(), imp.self_ty.clone());
                                    let map_ok = imp.trait_args.len() == decl.type_params.len();
                                    if map_ok {
                                        for (p, a) in
                                            decl.type_params.iter().zip(imp.trait_args.iter())
                                        {
                                            if !p.is_const {
                                                tmap.insert(p.name.clone(), a.clone());
                                            }
                                        }
                                    }
                                    let method_ok = m.type_params.len() == tm.type_params.len();
                                    if method_ok {
                                        for (tp, mp) in
                                            tm.type_params.iter().zip(m.type_params.iter())
                                        {
                                            if !tp.is_const && !mp.is_const {
                                                tmap.insert(
                                                    tp.name.clone(),
                                                    Type::Named(mp.name.clone()),
                                                );
                                            }
                                        }
                                    }
                                    let mut sig_bad = m.params.len() != tm.params.len();
                                    if !sig_bad && map_ok && method_ok {
                                        for (mp, tp) in m.params.iter().zip(tm.params.iter()) {
                                            if Self::type_compare_safe(&tp.ty)
                                                && Self::type_compare_safe(&mp.ty)
                                                && subst_type(&tp.ty, &tmap)
                                                    != subst_type(&mp.ty, &self_map)
                                            {
                                                sig_bad = true;
                                                break;
                                            }
                                        }
                                        if !sig_bad {
                                            let want_ret = Self::unit_ret_type(&tm.ret);
                                            let got_ret = Self::unit_ret_type(&m.ret);
                                            if Self::type_compare_safe(&want_ret)
                                                && Self::type_compare_safe(&got_ret)
                                                && subst_type(&want_ret, &tmap)
                                                    != subst_type(&got_ret, &self_map)
                                            {
                                                sig_bad = true;
                                            }
                                        }
                                    }
                                    if sig_bad {
                                        diags.push((
                                            m.span,
                                            codes::TYPE_MISMATCH,
                                            format!(
                                                "方法 `{}` 的签名与 trait 不一致（参数个数/类型或返回类型不同）",
                                                m.name
                                            ),
                                            "impl 方法必须和 trait 声明逐参数、逐返回类型完全一致",
                                        ));
                                    }
                                }
                            }
                        }
                        for (i, m) in imp.methods.iter().enumerate() {
                            if imp.methods[..i].iter().any(|q| q.name == m.name) {
                                diags.push((
                                    m.span,
                                    codes::DUPLICATE_ITEM,
                                    format!("泛型 impl 里 `{}` 重复定义（未实例化模板）", m.name),
                                    "同一 impl 里方法/关联函数名必须唯一；删除或改名重复方法",
                                ));
                            }
                            collect_dup_params(&m.name, &m.params, &mut diags);
                            if !m.is_decl {
                                collect_uninstantiated_body(&m.name, &m.body, &mut diags);
                            }
                            let mut scope = type_param_scope(&imp.type_params);
                            scope.extend(type_param_scope(&m.type_params));
                            check_type_param_decl_types(
                                &m.type_params,
                                &m.name,
                                &scope,
                                &known_named,
                                &known_generic,
                                &known_traits,
                                &mut diags,
                            );
                            for p in &m.params {
                                push_unknown_type_diag(
                                    &p.ty,
                                    p.span,
                                    &m.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &mut diags,
                                );
                            }
                            if let Some(ret) = &m.ret {
                                push_unknown_type_diag(
                                    ret,
                                    m.span,
                                    &m.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &mut diags,
                                );
                            }
                            if !m.is_decl {
                                collect_unknown_body_types(
                                    &m.body,
                                    &m.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &struct_fields,
                                    &enum_variants,
                                    &assoc_fns,
                                    &mut diags,
                                );
                            }
                        }
                    }
                    if !impl_uninstantiated {
                        let root = match &imp.self_ty {
                            Type::Named(n) => Some(n.clone()),
                            Type::Generic { name, .. } => Some(name.clone()),
                            _ => None,
                        };
                        for m in &imp.methods {
                            if m.type_params.is_empty() {
                                continue;
                            }
                            let instantiated = root.as_ref().map_or(false, |r| {
                                if imp.trait_name.is_some() {
                                    self.method_dedup.iter().any(|(spec, name, _)| {
                                        name == &m.name
                                            && spec.starts_with(&format!("{r}::trait::"))
                                    })
                                } else {
                                    self.method_dedup.iter().any(|(spec, name, _)| {
                                        name == &m.name
                                            && (spec == r || spec.starts_with(&format!("{r}$")))
                                    })
                                }
                            });
                            if instantiated {
                                continue;
                            }
                            collect_dup_params(&m.name, &m.params, &mut diags);
                            if !m.is_decl {
                                collect_uninstantiated_body(&m.name, &m.body, &mut diags);
                            }
                            let mut scope = type_param_scope(&imp.type_params);
                            scope.extend(type_param_scope(&m.type_params));
                            check_type_param_decl_types(
                                &m.type_params,
                                &m.name,
                                &scope,
                                &known_named,
                                &known_generic,
                                &known_traits,
                                &mut diags,
                            );
                            for p in &m.params {
                                push_unknown_type_diag(
                                    &p.ty,
                                    p.span,
                                    &m.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &mut diags,
                                );
                            }
                            if let Some(ret) = &m.ret {
                                push_unknown_type_diag(
                                    ret,
                                    m.span,
                                    &m.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &mut diags,
                                );
                            }
                            if !m.is_decl {
                                collect_unknown_body_types(
                                    &m.body,
                                    &m.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &struct_fields,
                                    &enum_variants,
                                    &assoc_fns,
                                    &mut diags,
                                );
                            }
                        }
                    }
                }
                Item::Trait(t) => {
                    if !t.type_params.is_empty()
                        || t.methods.iter().any(|m| !m.type_params.is_empty())
                    {
                        let trait_scope = type_param_scope(&t.type_params);
                        check_type_param_decl_types(
                            &t.type_params,
                            &t.name,
                            &trait_scope,
                            &known_named,
                            &known_generic,
                            &known_traits,
                            &mut diags,
                        );
                        let trait_inst = !t.type_params.is_empty()
                            && self.trait_dedup.keys().any(|(base, _)| base == &t.name);
                        for m in &t.methods {
                            if t.type_params.is_empty() && m.type_params.is_empty() {
                                continue;
                            }
                            if trait_inst && m.type_params.is_empty() {
                                continue;
                            }
                            let method_inst = !m.type_params.is_empty()
                                && self.method_dedup.iter().any(|(_, name, _)| name == &m.name);
                            if method_inst {
                                continue;
                            }
                            collect_dup_params(&m.name, &m.params, &mut diags);
                            let mut scope = type_param_scope(&t.type_params);
                            scope.extend(type_param_scope(&m.type_params));
                            check_type_param_decl_types(
                                &m.type_params,
                                &m.name,
                                &scope,
                                &known_named,
                                &known_generic,
                                &known_traits,
                                &mut diags,
                            );
                            for p in &m.params {
                                push_unknown_type_diag(
                                    &p.ty,
                                    p.span,
                                    &m.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &mut diags,
                                );
                            }
                            if let Some(ret) = &m.ret {
                                push_unknown_type_diag(
                                    ret,
                                    m.span,
                                    &m.name,
                                    &scope,
                                    &known_named,
                                    &known_generic,
                                    &known_traits,
                                    &mut diags,
                                );
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        for (span, code, msg, help) in diags {
            self.err(code, span, msg, help);
        }
    }

    /// 泛型声明（函数/struct/enum/impl）的类型参数默认值只能引用前面已绑定的类型参数。
    /// 声明期检查，避免隐式实参推断覆盖掉默认值后让非法前向引用漏检
    /// （如 `fn f<T = U, U = i64>` 或 `struct P<T = U, U = i64>` 被构造/裸调用推断出 T/U）。
    fn check_decl_type_default_order(&mut self, items: &[Item]) {
        let mut bad: Vec<(Span, String, String, String)> = Vec::new();
        let mut bad_const: Vec<(Span, String, String, String)> = Vec::new();
        let mut scan = |owner: &str, tps: &[ast::TypeParam]| {
            for (i, p) in tps.iter().enumerate() {
                if let Some(def) = &p.default_ty {
                    for q in tps.iter().skip(i + 1) {
                        if !q.is_const && type_expr_mentions(def, &q.name) {
                            bad.push((p.span, owner.to_string(), p.name.clone(), q.name.clone()));
                        }
                    }
                }
                // 2027-01-02 GL-04b/GL-11a：const 默认值引用了后面的参数（const 或类型；前向引用）。
                if p.is_const {
                    if let Some(def) = &p.default {
                        for q in tps.iter().skip(i + 1) {
                            if expr_mentions_ident(def, &q.name) {
                                bad_const.push((
                                    p.span,
                                    owner.to_string(),
                                    p.name.clone(),
                                    q.name.clone(),
                                ));
                            }
                        }
                    }
                }
            }
        };
        for item in items {
            match item {
                Item::Fn(f) => scan(&f.name, &f.type_params),
                Item::Struct(s) => scan(&s.name, &s.type_params),
                Item::Enum(e) => scan(&e.name, &e.type_params),
                Item::Impl(imp) => {
                    scan("impl", &imp.type_params);
                    for m in &imp.methods {
                        scan(&m.name, &m.type_params);
                    }
                }
                Item::Trait(t) => {
                    scan(&t.name, &t.type_params);
                    for m in &t.methods {
                        scan(&m.name, &m.type_params);
                    }
                }
                _ => {}
            }
        }
        for (span, owner, p, q) in bad {
            self.err(
                codes::TYPE_MISMATCH,
                span,
                format!(
                    "泛型 `{owner}` 的类型参数 `{p}` 的默认值引用了后面的类型参数 `{q}`（默认值只能引用前面已绑定的参数）"
                ),
                "默认值只能引用前面的类型参数/const 参数（如 `fn f<T, U = T>`/`struct P<T, U = T>`），或删掉该默认值",
            );
        }
        for (span, owner, p, q) in bad_const {
            self.err(
                codes::TYPE_MISMATCH,
                span,
                format!(
                    "泛型 `{owner}` 的 const 参数 `{p}` 的默认值引用了后面的参数 `{q}`（默认值只能引用前面已绑定的参数）"
                ),
                "const 默认值只能引用前面的 const/类型参数与顶层 const；调整参数顺序或删掉该前向引用",
            );
        }
    }

    /// 2027-01-02 GL-11a：声明期 trait impl coherence——两两比较同 trait 的 impl Self 模式。
    fn check_impl_coherence(&mut self, items: &[Item]) {
        struct Pat {
            trait_name: String,
            trait_args: Vec<Type>,
            self_ty: Type,
            params: Vec<ast::TypeParam>,
            span: Span,
        }
        let mut pats: Vec<Pat> = Vec::new();
        for item in items {
            if let Item::Impl(imp) = item {
                let Some(tn) = &imp.trait_name else { continue };
                // 泛型 impl 的形参必须出现在 self 类型上；不满足的留给 rewrite_item 的 E-UNSUPPORTED。
                if !imp.type_params.is_empty() && !matches!(imp.self_ty, Type::Generic { .. }) {
                    continue;
                }
                // 2027-01-02 GL-04b：coherence 同时比较 trait 泛型实参（含声明默认实参/const 实参）：
                // 同 trait 不同实参的 impl（如 `Show<i64>` 与 `Show<u8>`）互不重叠。
                let mut trait_args = imp.trait_args.clone();
                if let Some(tpl) = self.generic_traits.get(tn).copied() {
                    if trait_args.is_empty() {
                        if let Some(full) = self.trait_default_args(tn, &HashMap::new()) {
                            trait_args = full;
                        }
                    } else if trait_args.len() < tpl.type_params.len() {
                        // 补尾部连续的类型/const 默认值（const 默认按已给实参求值；缺值则保守停止）。
                        let provided = &trait_args;
                        let (mut tmap, mut cvals, _) =
                            self.type_consts(&tpl.type_params[..provided.len()], provided);
                        let mut idx = trait_args.len();
                        while idx < tpl.type_params.len() {
                            let p = &tpl.type_params[idx];
                            if p.is_const {
                                let Some(def) = &p.default else {
                                    break;
                                };
                                let kind = const_param_kind(p);
                                let Ok(v) = self.eval_const_expr_hint(
                                    def,
                                    &cvals,
                                    0,
                                    const_kind_float_bits(kind),
                                ) else {
                                    break;
                                };
                                if matches!(v, ConstArgValue::Agg(_)) {
                                    break;
                                }
                                cvals.insert(p.name.clone(), v);
                                let expr = const_value_to_expr(v, Span::empty(0));
                                trait_args.push(Type::Const(Box::new(expr)));
                            } else {
                                let Some(def) = &p.default_ty else {
                                    break;
                                };
                                let t = subst_type(def, &tmap);
                                tmap.insert(p.name.clone(), t.clone());
                                trait_args.push(t);
                            }
                            idx += 1;
                        }
                    }
                }
                pats.push(Pat {
                    trait_name: tn.clone(),
                    trait_args,
                    self_ty: imp.self_ty.clone(),
                    params: imp.type_params.clone(),
                    span: imp.span,
                });
            }
        }
        for j in 0..pats.len() {
            let mut conflict: Option<usize> = None;
            for i in 0..j {
                if pats[i].trait_name != pats[j].trait_name {
                    continue;
                }
                if !self.co_trait_args_overlap(
                    &pats[i].trait_name,
                    &pats[i].trait_args,
                    &pats[i].params,
                    &pats[j].trait_args,
                    &pats[j].params,
                ) {
                    continue;
                }
                let ta = self.co_term(&pats[i].self_ty, 0, &pats[i].params);
                let tb = self.co_term(&pats[j].self_ty, 1, &pats[j].params);
                let mut subst: HashMap<(u8, String), CoTerm> = HashMap::new();
                if self.co_unify(&ta, &tb, &pats[i].params, &pats[j].params, &mut subst) {
                    conflict = Some(i);
                    break;
                }
            }
            if let Some(i) = conflict {
                let trait_disp = if pats[j].trait_args.is_empty() {
                    pats[j].trait_name.clone()
                } else {
                    format!(
                        "{}<{}>",
                        pats[j].trait_name,
                        pats[j]
                            .trait_args
                            .iter()
                            .map(|a| self.show_type(a))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                };
                let msg = format!(
                    "trait `{trait_disp}` 对重叠类型重复 impl：`{}` 与 `{}` 可能覆盖同一具体类型（coherence）",
                    self.show_type(&pats[i].self_ty),
                    self.show_type(&pats[j].self_ty)
                );
                let span = pats[j].span;
                self.err(
                    codes::DUPLICATE_ITEM,
                    span,
                    msg,
                    "同 trait 的两个 impl，其 Self 模式（含泛型/const 实参）不得能覆盖同一个具体类型；让两个 impl 的类型互不相交，或合并为一个 impl",
                );
            }
        }
    }

    /// 2027-01-02 GL-04b：泛型固有 impl 跨块同名方法/关联函数的声明期重叠检查。
    /// 与 coherence 同路：用 Self 类型模式统一（含泛型/const 实参）判断可能覆盖同一具体类型；
    /// 非泛型 impl 之间的重复仍由既有 resolve（实例化后）报告，避免重复诊断。
    fn check_inherent_impl_overlap(&mut self, items: &[Item]) {
        struct Pat {
            self_ty: Type,
            params: Vec<ast::TypeParam>,
            methods: Vec<(String, Span)>,
            generic: bool,
        }
        let mut pats: Vec<Pat> = Vec::new();
        for item in items {
            if let Item::Impl(imp) = item {
                if imp.trait_name.is_some() {
                    continue;
                }
                let generic = !imp.type_params.is_empty();
                // 泛型 impl 的类型形参必须出现在 Self 类型上（否则由 rewrite 报 E-UNSUPPORTED）。
                if generic && !matches!(imp.self_ty, Type::Generic { .. }) {
                    continue;
                }
                pats.push(Pat {
                    self_ty: imp.self_ty.clone(),
                    params: imp.type_params.clone(),
                    methods: imp
                        .methods
                        .iter()
                        .map(|m| (m.name.clone(), m.span))
                        .collect(),
                    generic,
                });
            }
        }
        let mut reports: Vec<(Span, String, String)> = Vec::new();
        for j in 0..pats.len() {
            for i in 0..j {
                if !pats[i].generic && !pats[j].generic {
                    continue;
                }
                let ta = self.co_term(&pats[i].self_ty, 0, &pats[i].params);
                let tb = self.co_term(&pats[j].self_ty, 1, &pats[j].params);
                let mut subst: HashMap<(u8, String), CoTerm> = HashMap::new();
                if !self.co_unify(&ta, &tb, &pats[i].params, &pats[j].params, &mut subst) {
                    continue;
                }
                for (name, mspan) in &pats[j].methods {
                    if pats[i].methods.iter().any(|(n, _)| n == name) {
                        reports.push((
                            *mspan,
                            format!(
                                "固有 impl 里 `{name}` 重复定义（泛型 impl 重叠：`{}` 与 `{}` 可能覆盖同一具体类型）",
                                self.show_type(&pats[i].self_ty),
                                self.show_type(&pats[j].self_ty)
                            ),
                            "同一 Self 类型的两个固有 impl 不能定义同名方法/关联函数；让 Self 类型互不相交，或合并 impl"
                                .to_string(),
                        ));
                    }
                }
            }
        }
        for (span, msg, help) in reports {
            self.err(codes::DUPLICATE_ITEM, span, msg, &help);
        }
    }

    /// 两个同 trait 的 impl 的 trait 泛型实参是否可能统一（可能重叠）；非泛型 trait/无法展开时保守视为可能重叠。
    fn co_trait_args_overlap(
        &self,
        trait_name: &str,
        a_args: &[Type],
        a_params: &[ast::TypeParam],
        b_args: &[Type],
        b_params: &[ast::TypeParam],
    ) -> bool {
        let Some(tpl) = self.generic_traits.get(trait_name).copied() else {
            return true;
        };
        if a_args.is_empty() || b_args.is_empty() || a_args.len() != b_args.len() {
            return true;
        }
        let mut subst: HashMap<(u8, String), CoTerm> = HashMap::new();
        for (idx, (ta, tb)) in a_args.iter().zip(b_args.iter()).enumerate() {
            let is_const = tpl
                .type_params
                .get(idx)
                .map(|p| p.is_const)
                .unwrap_or(false);
            let ca = if is_const {
                self.co_arg_term(ta, 0, a_params)
            } else {
                self.co_term(ta, 0, a_params)
            };
            let cb = if is_const {
                self.co_arg_term(tb, 1, b_params)
            } else {
                self.co_term(tb, 1, b_params)
            };
            if !self.co_unify(&ca, &cb, a_params, b_params, &mut subst) {
                return false;
            }
        }
        true
    }

    fn co_arg_looks_const(&self, a: &Type, params: &[ast::TypeParam]) -> bool {
        match a {
            Type::Const(_) => true,
            Type::Named(n) => params.iter().any(|p| p.is_const && p.name == *n),
            _ => false,
        }
    }

    fn co_arg_term(&self, a: &Type, side: u8, params: &[ast::TypeParam]) -> CoTerm {
        match a {
            Type::Const(e) => self.co_const_expr_term(e, side, params),
            Type::Named(n) => {
                if let Some(p) = params.iter().find(|p| p.is_const && p.name == *n) {
                    return CoTerm::ConstVar(side, n.clone(), const_param_kind(p));
                }
                self.co_const_expr_term(&Expr::Path(n.clone(), Span::empty(0)), side, params)
            }
            _ => CoTerm::ConstOpen,
        }
    }

    fn co_const_expr_term(&self, e: &Expr, side: u8, params: &[ast::TypeParam]) -> CoTerm {
        if let Expr::Path(n, _) = e {
            if let Some(p) = params.iter().find(|p| p.is_const && p.name == *n) {
                return CoTerm::ConstVar(side, n.clone(), const_param_kind(p));
            }
        }
        match self.eval_const_expr(e, &HashMap::new(), 0) {
            Ok(v) => CoTerm::ConstVal(v),
            Err(_) => CoTerm::ConstOpen,
        }
    }

    fn co_term(&self, t: &Type, side: u8, params: &[ast::TypeParam]) -> CoTerm {
        match t {
            Type::Never => CoTerm::Never,
            Type::Scalar(s) => CoTerm::Scalar(*s),
            Type::Ref { mutable, inner } => {
                CoTerm::Ref(*mutable, Box::new(self.co_term(inner, side, params)))
            }
            Type::Ptr { mutable, inner } => {
                CoTerm::Ptr(*mutable, Box::new(self.co_term(inner, side, params)))
            }
            Type::Named(n) => {
                if params.iter().any(|p| !p.is_const && p.name == *n) {
                    CoTerm::TyVar(side, n.clone())
                } else {
                    CoTerm::Named(n.clone())
                }
            }
            Type::Cap(inner) => CoTerm::Cap(Box::new(self.co_term(inner, side, params))),
            Type::Array { elem, len } => CoTerm::Array(
                Box::new(self.co_term(elem, side, params)),
                Box::new(self.co_const_expr_term(len, side, params)),
            ),
            Type::Slice { elem } => CoTerm::Slice(Box::new(self.co_term(elem, side, params))),
            Type::Atomic { bits } => CoTerm::Atomic(*bits),
            Type::Str => CoTerm::Str,
            Type::String => CoTerm::String,
            Type::Fn {
                params: ps,
                ret,
                is_unsafe,
            } => CoTerm::Fn(
                ps.iter().map(|p| self.co_term(p, side, params)).collect(),
                Box::new(self.co_term(ret, side, params)),
                *is_unsafe,
            ),
            Type::Generic { name, args } => {
                let kinds: Option<Vec<bool>> = self
                    .generic_structs
                    .get(name)
                    .map(|s| s.type_params.iter().map(|p| p.is_const).collect())
                    .or_else(|| {
                        self.generic_enums
                            .get(name)
                            .map(|e| e.type_params.iter().map(|p| p.is_const).collect())
                    });
                let terms = args
                    .iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let is_const_slot = kinds
                            .as_ref()
                            .and_then(|k| k.get(i).copied())
                            .unwrap_or_else(|| self.co_arg_looks_const(a, params));
                        if is_const_slot {
                            self.co_arg_term(a, side, params)
                        } else {
                            self.co_term(a, side, params)
                        }
                    })
                    .collect();
                CoTerm::Generic(name.clone(), terms)
            }
            Type::Dyn { trait_name, .. } => CoTerm::Dyn(trait_name.clone()),
            Type::DynFn { params: ps, ret } => CoTerm::DynFn(
                ps.iter().map(|p| self.co_term(p, side, params)).collect(),
                Box::new(self.co_term(ret, side, params)),
            ),
            Type::Tuple(items) => CoTerm::Tuple(
                items
                    .iter()
                    .map(|i| self.co_term(i, side, params))
                    .collect(),
            ),
            Type::Const(e) => self.co_const_expr_term(e, side, params),
            Type::Error => CoTerm::Error,
        }
    }

    fn co_resolve(&self, t: &CoTerm, subst: &HashMap<(u8, String), CoTerm>) -> CoTerm {
        match t {
            CoTerm::TyVar(side, name) => match subst.get(&(*side, name.clone())) {
                Some(v) => self.co_resolve(v, subst),
                None => t.clone(),
            },
            CoTerm::ConstVar(side, name, _) => match subst.get(&(*side, name.clone())) {
                Some(v) => self.co_resolve(v, subst),
                None => t.clone(),
            },
            _ => t.clone(),
        }
    }

    fn co_occurs(
        &self,
        side: u8,
        name: &str,
        t: &CoTerm,
        subst: &HashMap<(u8, String), CoTerm>,
    ) -> bool {
        match t {
            CoTerm::TyVar(s, n) | CoTerm::ConstVar(s, n, _) => {
                if *s == side && n == name {
                    return true;
                }
                if let Some(v) = subst.get(&(*s, n.clone())) {
                    return self.co_occurs(side, name, v, subst);
                }
                false
            }
            CoTerm::Ref(_, i) | CoTerm::Ptr(_, i) | CoTerm::Cap(i) | CoTerm::Slice(i) => {
                self.co_occurs(side, name, i, subst)
            }
            CoTerm::Array(e, l) => {
                self.co_occurs(side, name, e, subst) || self.co_occurs(side, name, l, subst)
            }
            CoTerm::Fn(ps, r, _) | CoTerm::DynFn(ps, r) => {
                ps.iter().any(|p| self.co_occurs(side, name, p, subst))
                    || self.co_occurs(side, name, r, subst)
            }
            CoTerm::Generic(_, args) => args.iter().any(|a| self.co_occurs(side, name, a, subst)),
            CoTerm::Tuple(items) => items.iter().any(|i| self.co_occurs(side, name, i, subst)),
            _ => false,
        }
    }

    fn co_bound_ok(
        &self,
        side: u8,
        name: &str,
        term: &CoTerm,
        pa: &[ast::TypeParam],
        pb: &[ast::TypeParam],
    ) -> bool {
        let params = if side == 0 { pa } else { pb };
        let Some(p) = params.iter().find(|p| !p.is_const && p.name == name) else {
            return true;
        };
        if p.bounds.is_empty() {
            return true;
        }
        // 含其它变元/无法求值的 const：保守视为可满足。
        let Some(ty) = self.co_term_to_type(term) else {
            return true;
        };
        for bound in &p.bounds {
            let bname = bound.name.as_str();
            let ok = match bname {
                "Copy" if bound.args.is_empty() => self.type_is_copy(&ty),
                "Send" if bound.args.is_empty() => self.type_is_send_sync(&ty, true),
                "Sync" if bound.args.is_empty() => self.type_is_send_sync(&ty, false),
                // 用户 trait bound：coherence 保守视为可满足；具体实例化由 type_implements_trait 校验。
                _ => true,
            };
            if !ok {
                return false;
            }
        }
        true
    }

    fn co_term_to_type(&self, t: &CoTerm) -> Option<Type> {
        Some(match t {
            CoTerm::Never => Type::Never,
            CoTerm::Scalar(s) => Type::Scalar(*s),
            CoTerm::Ref(m, i) => Type::Ref {
                mutable: *m,
                inner: Box::new(self.co_term_to_type(i)?),
            },
            CoTerm::Ptr(m, i) => Type::Ptr {
                mutable: *m,
                inner: Box::new(self.co_term_to_type(i)?),
            },
            CoTerm::Named(n) => Type::Named(n.clone()),
            CoTerm::Cap(i) => Type::Cap(Box::new(self.co_term_to_type(i)?)),
            CoTerm::Array(e, l) => Type::Array {
                elem: Box::new(self.co_term_to_type(e)?),
                len: Box::new(match l.as_ref() {
                    CoTerm::ConstVal(v) => const_value_to_expr(*v, Span::empty(0)),
                    _ => return None,
                }),
            },
            CoTerm::Slice(e) => Type::Slice {
                elem: Box::new(self.co_term_to_type(e)?),
            },
            CoTerm::Atomic(bits) => Type::Atomic { bits: *bits },
            CoTerm::Str => Type::Str,
            CoTerm::String => Type::String,
            CoTerm::Fn(ps, r, is_unsafe) => Type::Fn {
                params: ps
                    .iter()
                    .map(|p| self.co_term_to_type(p))
                    .collect::<Option<Vec<_>>>()?,
                ret: Box::new(self.co_term_to_type(r)?),
                is_unsafe: *is_unsafe,
            },
            CoTerm::Generic(n, args) => Type::Generic {
                name: n.clone(),
                args: args
                    .iter()
                    .map(|a| self.co_term_to_type(a))
                    .collect::<Option<Vec<_>>>()?,
            },
            CoTerm::Dyn(n) => Type::Dyn {
                trait_name: n.clone(),
                trait_args: Vec::new(),
            },
            CoTerm::DynFn(ps, r) => Type::DynFn {
                params: ps
                    .iter()
                    .map(|p| self.co_term_to_type(p))
                    .collect::<Option<Vec<_>>>()?,
                ret: Box::new(self.co_term_to_type(r)?),
            },
            CoTerm::Tuple(items) => Type::Tuple(
                items
                    .iter()
                    .map(|i| self.co_term_to_type(i))
                    .collect::<Option<Vec<_>>>()?,
            ),
            CoTerm::ConstVal(v) => Type::Const(Box::new(const_value_to_expr(*v, Span::empty(0)))),
            CoTerm::TyVar(..) | CoTerm::ConstVar(..) | CoTerm::ConstOpen | CoTerm::Error => {
                return None
            }
        })
    }

    fn co_unify(
        &self,
        a: &CoTerm,
        b: &CoTerm,
        pa: &[ast::TypeParam],
        pb: &[ast::TypeParam],
        subst: &mut HashMap<(u8, String), CoTerm>,
    ) -> bool {
        let a = self.co_resolve(a, subst);
        let b = self.co_resolve(b, subst);
        if let (CoTerm::TyVar(s1, n1), CoTerm::TyVar(s2, n2)) = (&a, &b) {
            if s1 == s2 && n1 == n2 {
                return true;
            }
        }
        if let (CoTerm::ConstVar(s1, n1, _), CoTerm::ConstVar(s2, n2, _)) = (&a, &b) {
            if s1 == s2 && n1 == n2 {
                return true;
            }
        }
        if let CoTerm::TyVar(s, n) = &a {
            if matches!(
                &b,
                CoTerm::ConstVar(..) | CoTerm::ConstVal(_) | CoTerm::ConstOpen
            ) {
                return false;
            }
            if self.co_occurs(*s, n, &b, subst) || !self.co_bound_ok(*s, n, &b, pa, pb) {
                return false;
            }
            subst.insert((*s, n.clone()), b.clone());
            return true;
        }
        if let CoTerm::ConstVar(s, n, kind) = &a {
            match &b {
                CoTerm::TyVar(..) => return false,
                CoTerm::ConstVal(v) => {
                    if !co_const_kind_ok(*kind, *v, self.pointer_bits) {
                        return false;
                    }
                }
                _ => {}
            }
            if self.co_occurs(*s, n, &b, subst) {
                return false;
            }
            subst.insert((*s, n.clone()), b.clone());
            return true;
        }
        if let CoTerm::TyVar(s, n) = &b {
            if matches!(
                &a,
                CoTerm::ConstVar(..) | CoTerm::ConstVal(_) | CoTerm::ConstOpen
            ) {
                return false;
            }
            if self.co_occurs(*s, n, &a, subst) || !self.co_bound_ok(*s, n, &a, pa, pb) {
                return false;
            }
            subst.insert((*s, n.clone()), a.clone());
            return true;
        }
        if let CoTerm::ConstVar(s, n, kind) = &b {
            match &a {
                CoTerm::TyVar(..) => return false,
                CoTerm::ConstVal(v) => {
                    if !co_const_kind_ok(*kind, *v, self.pointer_bits) {
                        return false;
                    }
                }
                _ => {}
            }
            if self.co_occurs(*s, n, &a, subst) {
                return false;
            }
            subst.insert((*s, n.clone()), a.clone());
            return true;
        }
        match (&a, &b) {
            (CoTerm::ConstVal(x), CoTerm::ConstVal(y)) => co_const_value_eq(*x, *y),
            (CoTerm::ConstOpen, _) | (_, CoTerm::ConstOpen) => true,
            (CoTerm::Error, _) | (_, CoTerm::Error) => false,
            (CoTerm::Never, CoTerm::Never) => true,
            (CoTerm::Scalar(x), CoTerm::Scalar(y)) => x == y,
            (CoTerm::Ref(m1, i1), CoTerm::Ref(m2, i2))
            | (CoTerm::Ptr(m1, i1), CoTerm::Ptr(m2, i2)) => {
                m1 == m2 && self.co_unify(i1, i2, pa, pb, subst)
            }
            (CoTerm::Named(x), CoTerm::Named(y)) => x == y,
            (CoTerm::Cap(i1), CoTerm::Cap(i2)) => self.co_unify(i1, i2, pa, pb, subst),
            (CoTerm::Array(e1, l1), CoTerm::Array(e2, l2)) => {
                self.co_unify(e1, e2, pa, pb, subst) && self.co_unify(l1, l2, pa, pb, subst)
            }
            (CoTerm::Slice(e1), CoTerm::Slice(e2)) => self.co_unify(e1, e2, pa, pb, subst),
            (CoTerm::Atomic(x), CoTerm::Atomic(y)) => x == y,
            (CoTerm::Str, CoTerm::Str) | (CoTerm::String, CoTerm::String) => true,
            (CoTerm::Fn(p1, r1, u1), CoTerm::Fn(p2, r2, u2)) => {
                u1 == u2
                    && p1.len() == p2.len()
                    && p1
                        .iter()
                        .zip(p2.iter())
                        .all(|(x, y)| self.co_unify(x, y, pa, pb, subst))
                    && self.co_unify(r1, r2, pa, pb, subst)
            }
            (CoTerm::DynFn(p1, r1), CoTerm::DynFn(p2, r2)) => {
                p1.len() == p2.len()
                    && p1
                        .iter()
                        .zip(p2.iter())
                        .all(|(x, y)| self.co_unify(x, y, pa, pb, subst))
                    && self.co_unify(r1, r2, pa, pb, subst)
            }
            (CoTerm::Generic(n1, a1), CoTerm::Generic(n2, a2)) => {
                n1 == n2
                    && a1.len() == a2.len()
                    && a1
                        .iter()
                        .zip(a2.iter())
                        .all(|(x, y)| self.co_unify(x, y, pa, pb, subst))
            }
            (CoTerm::Dyn(x), CoTerm::Dyn(y)) => x == y,
            (CoTerm::Tuple(x), CoTerm::Tuple(y)) => {
                x.len() == y.len()
                    && x.iter()
                        .zip(y.iter())
                        .all(|(p, q)| self.co_unify(p, q, pa, pb, subst))
            }
            _ => false,
        }
    }
}

fn co_const_kind_ok(kind: ConstParamKind, v: ConstArgValue, pointer_bits: u16) -> bool {
    match (kind, v) {
        (ConstParamKind::Bool, ConstArgValue::Bool(_)) => true,
        (ConstParamKind::Char, ConstArgValue::Char(_)) => true,
        (k, ConstArgValue::Int(x)) if const_kind_is_int(k) => const_uint_fits(k, x, pointer_bits),
        (k, ConstArgValue::SInt { .. }) if const_kind_sint_bits(k, pointer_bits).is_some() => true,
        (k, ConstArgValue::Float { .. }) if const_kind_float_bits(k).is_some() => true,
        (ConstParamKind::Agg, ConstArgValue::Agg(_)) => true,
        _ => false,
    }
}

fn co_const_value_eq(a: ConstArgValue, b: ConstArgValue) -> bool {
    if a == b {
        return true;
    }
    let as_int = |v: ConstArgValue| match v {
        ConstArgValue::Int(x) => Some(x as i128),
        ConstArgValue::SInt { raw, bits, .. } => {
            Some(l_types::const_eval::int_sext(raw, bits) as i128)
        }
        _ => None,
    };
    match (as_int(a), as_int(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// 2027-01-01 GL-04b：未实例化泛型模板的重复参数名检查。
fn collect_dup_params(
    owner: &str,
    params: &[ast::Param],
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    for (i, p) in params.iter().enumerate() {
        if params[..i].iter().any(|q| q.name == p.name) {
            diags.push((
                p.span,
                codes::DUPLICATE_ITEM,
                format!(
                    "函数 `{owner}` 的参数 `{}` 重复定义（未实例化泛型模板）",
                    p.name
                ),
                "参数名必须唯一；改掉重复的参数名",
            ));
        }
    }
}

/// 2027-01-01 GL-04b：未实例化泛型模板函数的轻量体检查（与具体类型实参无关的控制流规则）。
fn collect_uninstantiated_body(
    owner: &str,
    body: &Block,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    let mut bad: Vec<(Span, &'static str)> = Vec::new();
    collect_block_cf(body, 0, &mut bad);
    collect_dup_let_blocks(body, owner, diags);
    for (span, kw) in bad {
        diags.push((
            span,
            codes::UNSUPPORTED,
            format!("`{kw}` 不在循环里（泛型 `{owner}` 的未实例化模板）"),
            "把 `break`/`continue` 放进 `while`/`for`/`loop` 循环体；未实例化泛型体只做与具体实参无关的轻量检查",
        ));
    }
}

/// 2027-01-02 GL-04b：未实例化泛型体内部类型位置的未知类型名轻量检查
/// （`let` 注解、`as`、闭包签名、布局内建、显式泛型实参等）。
fn collect_unknown_body_types(
    block: &Block,
    owner: &str,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
    struct_fields: &HashMap<String, Vec<String>>,
    enum_variants: &HashMap<String, Vec<String>>,
    assoc_fns: &HashMap<String, Vec<String>>,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    for stmt in &block.stmts {
        match stmt {
            Stmt::Let {
                pat,
                ty,
                init,
                span,
            } => {
                check_pat_type_names(
                    pat,
                    *span,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                if let Some(t) = ty {
                    push_unknown_type_diag(
                        t,
                        *span,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        diags,
                    );
                }
                if let Some(e) = init {
                    collect_unknown_expr_types(
                        e,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
            }
            Stmt::Expr(e) | Stmt::Semi(e) => collect_unknown_expr_types(
                e,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            ),
            Stmt::Assign { place, value, .. } | Stmt::AssignOp { place, value, .. } => {
                collect_unknown_expr_types(
                    place,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                collect_unknown_expr_types(
                    value,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
            Stmt::While { cond, body, .. } => {
                collect_unknown_expr_types(
                    cond,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                collect_unknown_body_types(
                    body,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
            Stmt::For {
                start, end, body, ..
            } => {
                for e in [start, end] {
                    collect_unknown_expr_types(
                        e,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
                collect_unknown_body_types(
                    body,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
            Stmt::ForEach { iter, body, .. } => {
                collect_unknown_expr_types(
                    iter,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                collect_unknown_body_types(
                    body,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
            Stmt::Unsafe { body, .. } | Stmt::Unchecked { body, .. } => {
                collect_unknown_body_types(
                    body,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
            Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                collect_unknown_expr_types(
                    cond,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                collect_unknown_body_types(
                    then,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                if let Some(o) = otherwise {
                    collect_unknown_else_stmt(
                        o,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
            }
            Stmt::IfLet {
                pat,
                scrutinee,
                guard,
                then,
                otherwise,
                ..
            } => {
                check_match_pat_type_names(
                    pat,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                collect_unknown_expr_types(
                    scrutinee,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                if let Some(g) = guard {
                    collect_unknown_expr_types(
                        g,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
                collect_unknown_body_types(
                    then,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                if let Some(o) = otherwise {
                    collect_unknown_else_stmt(
                        o,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
            }
            Stmt::LetElse {
                pat,
                init,
                guard,
                else_block,
                ..
            } => {
                check_match_pat_type_names(
                    pat,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                collect_unknown_expr_types(
                    init,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                if let Some(g) = guard {
                    collect_unknown_expr_types(
                        g,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
                collect_unknown_body_types(
                    else_block,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
            Stmt::Loop { body, .. } => collect_unknown_body_types(
                body,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            ),
            Stmt::Return { value, .. } => {
                if let Some(e) = value {
                    collect_unknown_expr_types(
                        e,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
            }
            Stmt::Break(_) | Stmt::Continue(_) | Stmt::Error => {}
        }
    }
    if let Some(tail) = &block.tail {
        collect_unknown_expr_types(
            tail,
            owner,
            type_scope,
            known_named,
            known_generic,
            known_traits,
            struct_fields,
            enum_variants,
            assoc_fns,
            diags,
        );
    }
}

fn collect_unknown_else_stmt(
    stmt: &Stmt,
    owner: &str,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
    struct_fields: &HashMap<String, Vec<String>>,
    enum_variants: &HashMap<String, Vec<String>>,
    assoc_fns: &HashMap<String, Vec<String>>,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    match stmt {
        Stmt::If {
            cond,
            then,
            otherwise,
            ..
        } => {
            collect_unknown_expr_types(
                cond,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            collect_unknown_body_types(
                then,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            if let Some(o) = otherwise {
                collect_unknown_else_stmt(
                    o,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Stmt::IfLet {
            pat,
            scrutinee,
            guard,
            then,
            otherwise,
            ..
        } => {
            check_match_pat_type_names(
                pat,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            collect_unknown_expr_types(
                scrutinee,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            if let Some(g) = guard {
                collect_unknown_expr_types(
                    g,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
            collect_unknown_body_types(
                then,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            if let Some(o) = otherwise {
                collect_unknown_else_stmt(
                    o,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Stmt::LetElse {
            pat,
            init,
            guard,
            else_block,
            ..
        } => {
            check_match_pat_type_names(
                pat,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            collect_unknown_expr_types(
                init,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            if let Some(g) = guard {
                collect_unknown_expr_types(
                    g,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
            collect_unknown_body_types(
                else_block,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
        }
        _ => {}
    }
}

fn collect_unknown_expr_types(
    e: &Expr,
    owner: &str,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
    struct_fields: &HashMap<String, Vec<String>>,
    enum_variants: &HashMap<String, Vec<String>>,
    assoc_fns: &HashMap<String, Vec<String>>,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    let span = e.span();
    match e {
        Expr::Int { .. }
        | Expr::Float { .. }
        | Expr::Char(..)
        | Expr::Str(..)
        | Expr::Bool(..)
        | Expr::Path(..)
        | Expr::Error(..) => {}
        Expr::Variant { path, span } => {
            if path.len() >= 2 {
                let root = &path[0];
                if !type_scope.contains(root) {
                    if let Some(vs) = enum_variants.get(root) {
                        if !vs.iter().any(|v| v == &path[1]) {
                            let is_assoc = assoc_fns
                                .get(root)
                                .map_or(false, |fs| fs.iter().any(|f| f == &path[1]));
                            if !is_assoc {
                                diags.push((
                                    *span,
                                    codes::VARIANT_UNKNOWN,
                                    format!("枚举 `{root}` 没有变体 `{}`", path[1]),
                                    "检查枚举变体名拼写，或查看枚举声明",
                                ));
                            }
                        }
                    } else if struct_fields.contains_key(root) {
                        let is_assoc = assoc_fns
                            .get(root)
                            .map_or(false, |fs| fs.iter().any(|f| f == &path[1]));
                        if !is_assoc {
                            diags.push((
                                *span,
                                codes::METHOD_NOT_FOUND,
                                format!("类型 `{root}` 没有关联函数 `{}`", path[1]),
                                "检查关联函数名拼写，或查看该类型的 impl",
                            ));
                        }
                    }
                }
            }
        }
        Expr::GenericPath {
            name,
            type_args,
            rest,
            method_type_args,
            span: gspan,
        } => {
            // 2027-01-02 GL-04b：显式泛型路径的变体部分（`Maybe::<i64>::Bogus`）也做变体存在性检查。
            if let Some(v) = rest.first() {
                if let Some(vs) = enum_variants.get(name) {
                    if !vs.iter().any(|x| x == v) {
                        let is_assoc = assoc_fns
                            .get(name)
                            .map_or(false, |fs| fs.iter().any(|f| f == v));
                        if !is_assoc {
                            diags.push((
                                *gspan,
                                codes::VARIANT_UNKNOWN,
                                format!("枚举 `{name}` 没有变体 `{v}`"),
                                "检查枚举变体名拼写，或查看枚举声明",
                            ));
                        }
                    }
                } else if struct_fields.contains_key(name) && !type_scope.contains(name) {
                    let is_assoc = assoc_fns
                        .get(name)
                        .map_or(false, |fs| fs.iter().any(|f| f == v));
                    if !is_assoc {
                        diags.push((
                            *gspan,
                            codes::METHOD_NOT_FOUND,
                            format!("类型 `{name}` 没有关联函数 `{v}`"),
                            "检查关联函数名拼写，或查看该类型的 impl",
                        ));
                    }
                }
            }
            for t in type_args.iter().chain(method_type_args.iter()) {
                push_unknown_type_diag(
                    t,
                    span,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    diags,
                );
            }
        }
        Expr::Layout { ty, .. } => push_unknown_type_diag(
            ty,
            span,
            owner,
            type_scope,
            known_named,
            known_generic,
            known_traits,
            diags,
        ),
        Expr::Unary { expr, .. } | Expr::Field { base: expr, .. } | Expr::Try { expr, .. } => {
            collect_unknown_expr_types(
                expr,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            )
        }
        Expr::Binary { lhs, rhs, .. } => {
            for x in [lhs, rhs] {
                collect_unknown_expr_types(
                    x,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Expr::Cast { expr, ty, .. } => {
            collect_unknown_expr_types(
                expr,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            push_unknown_type_diag(
                ty,
                span,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                diags,
            );
        }
        Expr::Call { callee, args, .. } => {
            // 2027-01-02 GL-04b：已知非泛型 struct 构造的实参个数轻量检查
            //（`Point(1i64)` 少了字段；泛型构造走实例化后的完整检查）。
            if let Expr::Path(n, _) = callee.as_ref() {
                if !type_scope.contains(n) {
                    if let Some(fs) = struct_fields.get(n) {
                        if args.len() != fs.len() {
                            diags.push((
                                span,
                                codes::WRONG_ARITY,
                                format!(
                                    "结构体构造需要 {} 个字段，这里给了 {} 个",
                                    fs.len(),
                                    args.len()
                                ),
                                "按声明顺序传全部字段",
                            ));
                        }
                    }
                }
            }
            collect_unknown_expr_types(
                callee,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            for a in args {
                collect_unknown_expr_types(
                    a,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Expr::MethodCall {
            recv,
            type_args,
            args,
            ..
        } => {
            collect_unknown_expr_types(
                recv,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            for t in type_args {
                push_unknown_type_diag(
                    t,
                    span,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    diags,
                );
            }
            for a in args {
                collect_unknown_expr_types(
                    a,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Expr::Index { base, index, .. } => {
            for x in [base, index] {
                collect_unknown_expr_types(
                    x,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Expr::Slice {
            base, start, end, ..
        } => {
            collect_unknown_expr_types(
                base,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            for x in [start, end].into_iter().flatten() {
                collect_unknown_expr_types(
                    x,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Expr::Paren(inner) => collect_unknown_expr_types(
            inner,
            owner,
            type_scope,
            known_named,
            known_generic,
            known_traits,
            struct_fields,
            enum_variants,
            assoc_fns,
            diags,
        ),
        Expr::FormatStr { parts, .. } => {
            for part in parts {
                if let ast::FormatPart::Interp { expr, .. } = part {
                    collect_unknown_expr_types(
                        expr,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
            }
        }
        Expr::Repeat { value, count, .. } => {
            for x in [value, count] {
                collect_unknown_expr_types(
                    x,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Expr::ArrayLit { elems, .. } | Expr::Tuple { elems, .. } => {
            for x in elems {
                collect_unknown_expr_types(
                    x,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            collect_unknown_expr_types(
                scrutinee,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
            for arm in arms {
                check_match_pat_type_names(
                    &arm.pat,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
                if let Some(g) = &arm.guard {
                    collect_unknown_expr_types(
                        g,
                        owner,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                        struct_fields,
                        enum_variants,
                        assoc_fns,
                        diags,
                    );
                }
                collect_unknown_expr_types(
                    &arm.body,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Expr::Closure {
            params, ret, body, ..
        } => {
            for (_, t) in params {
                push_unknown_type_diag(
                    t,
                    span,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    diags,
                );
            }
            push_unknown_type_diag(
                ret,
                span,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                diags,
            );
            collect_unknown_body_types(
                body,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                struct_fields,
                enum_variants,
                assoc_fns,
                diags,
            );
        }
        Expr::Block { block, .. } => collect_unknown_body_types(
            block,
            owner,
            type_scope,
            known_named,
            known_generic,
            known_traits,
            struct_fields,
            enum_variants,
            assoc_fns,
            diags,
        ),
        Expr::Asm(_) => {}
    }
}

/// 2027-01-01 GL-04b：未实例化泛型模板的同一块内重复 `let` 绑定检查
/// （resolve 的“同一个作用域里重复定义”在模板未实例化时不运行）。
fn collect_dup_let_blocks(
    block: &Block,
    owner: &str,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    let mut seen: HashSet<String> = HashSet::new();
    for stmt in &block.stmts {
        if let Stmt::Let { pat, span, .. } = stmt {
            let mut names = Vec::new();
            collect_pat_names(pat, &mut names);
            for name in names {
                if !seen.insert(name.clone()) {
                    diags.push((
                        *span,
                        codes::DUPLICATE_ITEM,
                        format!("同一个作用域里重复定义 `{name}`（泛型 `{owner}` 的未实例化模板）"),
                        "换个名字，或者用 `{}` 开新作用域；未实例化泛型体只做轻量检查",
                    ));
                }
            }
        }
        match stmt {
            Stmt::Let { init, .. } => {
                if let Some(e) = init {
                    collect_dup_let_expr(e, owner, diags);
                }
            }
            Stmt::Expr(e) | Stmt::Semi(e) => collect_dup_let_expr(e, owner, diags),
            Stmt::Assign { place, value, .. } | Stmt::AssignOp { place, value, .. } => {
                collect_dup_let_expr(place, owner, diags);
                collect_dup_let_expr(value, owner, diags);
            }
            Stmt::While { cond, body, .. } => {
                collect_dup_let_expr(cond, owner, diags);
                collect_dup_let_blocks(body, owner, diags);
            }
            Stmt::For {
                start, end, body, ..
            } => {
                collect_dup_let_expr(start, owner, diags);
                collect_dup_let_expr(end, owner, diags);
                collect_dup_let_blocks(body, owner, diags);
            }
            Stmt::ForEach { iter, body, .. } => {
                collect_dup_let_expr(iter, owner, diags);
                collect_dup_let_blocks(body, owner, diags);
            }
            Stmt::Unsafe { body, .. } | Stmt::Unchecked { body, .. } => {
                collect_dup_let_blocks(body, owner, diags)
            }
            Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                collect_dup_let_expr(cond, owner, diags);
                collect_dup_let_blocks(then, owner, diags);
                if let Some(o) = otherwise {
                    collect_dup_let_else_stmt(o, owner, diags);
                }
            }
            Stmt::IfLet {
                scrutinee,
                guard,
                then,
                otherwise,
                ..
            } => {
                collect_dup_let_expr(scrutinee, owner, diags);
                if let Some(g) = guard {
                    collect_dup_let_expr(g, owner, diags);
                }
                collect_dup_let_blocks(then, owner, diags);
                if let Some(o) = otherwise {
                    collect_dup_let_else_stmt(o, owner, diags);
                }
            }
            Stmt::LetElse {
                init,
                guard,
                else_block,
                ..
            } => {
                collect_dup_let_expr(init, owner, diags);
                if let Some(g) = guard {
                    collect_dup_let_expr(g, owner, diags);
                }
                collect_dup_let_blocks(else_block, owner, diags);
            }
            Stmt::Loop { body, .. } => collect_dup_let_blocks(body, owner, diags),
            Stmt::Return { value, .. } => {
                if let Some(e) = value {
                    collect_dup_let_expr(e, owner, diags);
                }
            }
            Stmt::Break(_) | Stmt::Continue(_) | Stmt::Error => {}
        }
    }
    if let Some(tail) = &block.tail {
        collect_dup_let_expr(tail, owner, diags);
    }
}

fn collect_dup_let_else_stmt(
    stmt: &Stmt,
    owner: &str,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    match stmt {
        Stmt::If {
            cond,
            then,
            otherwise,
            ..
        } => {
            collect_dup_let_expr(cond, owner, diags);
            collect_dup_let_blocks(then, owner, diags);
            if let Some(o) = otherwise {
                collect_dup_let_else_stmt(o, owner, diags);
            }
        }
        Stmt::IfLet {
            scrutinee,
            guard,
            then,
            otherwise,
            ..
        } => {
            collect_dup_let_expr(scrutinee, owner, diags);
            if let Some(g) = guard {
                collect_dup_let_expr(g, owner, diags);
            }
            collect_dup_let_blocks(then, owner, diags);
            if let Some(o) = otherwise {
                collect_dup_let_else_stmt(o, owner, diags);
            }
        }
        Stmt::LetElse {
            init,
            guard,
            else_block,
            ..
        } => {
            collect_dup_let_expr(init, owner, diags);
            if let Some(g) = guard {
                collect_dup_let_expr(g, owner, diags);
            }
            collect_dup_let_blocks(else_block, owner, diags);
        }
        _ => {}
    }
}

fn collect_pat_names(pat: &Pat, out: &mut Vec<String>) {
    match pat {
        Pat::Ident { name, .. } => out.push(name.clone()),
        Pat::Wild | Pat::Error => {}
        Pat::Tuple { elems, .. } => {
            for e in elems {
                collect_pat_names(e, out);
            }
        }
        Pat::Box { inner, .. } => collect_pat_names(inner, out),
        Pat::Struct { elems, .. } => {
            for e in elems {
                collect_pat_names(e, out);
            }
        }
        Pat::Field { pat, .. } => collect_pat_names(pat, out),
    }
}

/// 2027-01-02 GL-04b：类型形参作用域（含 const 形参名，用于类型名轻量检查）。
fn type_param_scope(tps: &[ast::TypeParam]) -> HashSet<String> {
    tps.iter().map(|p| p.name.clone()).collect()
}

fn first_unknown_type_name(
    t: &Type,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
) -> Option<String> {
    match t {
        Type::Named(n) => {
            if type_scope.contains(n) || known_named.contains(n) || n == "Self" {
                None
            } else {
                Some(n.clone())
            }
        }
        Type::Generic { name, args } => {
            if !known_generic.contains(name) && !type_scope.contains(name) {
                return Some(name.clone());
            }
            for a in args {
                if let Some(u) =
                    first_unknown_type_name(a, type_scope, known_named, known_generic, known_traits)
                {
                    return Some(u);
                }
            }
            None
        }
        Type::Ref { inner, .. } | Type::Ptr { inner, .. } | Type::Cap(inner) => {
            first_unknown_type_name(inner, type_scope, known_named, known_generic, known_traits)
        }
        Type::Slice { elem } => {
            first_unknown_type_name(elem, type_scope, known_named, known_generic, known_traits)
        }
        Type::Array { elem, len } => {
            first_unknown_type_name(elem, type_scope, known_named, known_generic, known_traits)
                .or_else(|| {
                    first_unknown_expr_type_name(
                        len,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                    )
                })
        }
        Type::Const(e) => {
            first_unknown_expr_type_name(e, type_scope, known_named, known_generic, known_traits)
        }
        Type::Fn { params, ret, .. } | Type::DynFn { params, ret } => {
            for p in params {
                if let Some(u) =
                    first_unknown_type_name(p, type_scope, known_named, known_generic, known_traits)
                {
                    return Some(u);
                }
            }
            first_unknown_type_name(ret, type_scope, known_named, known_generic, known_traits)
        }
        Type::Tuple(items) => {
            for i in items {
                if let Some(u) =
                    first_unknown_type_name(i, type_scope, known_named, known_generic, known_traits)
                {
                    return Some(u);
                }
            }
            None
        }
        Type::Dyn {
            trait_name,
            trait_args,
        } => {
            if !known_traits.contains(trait_name) && !type_scope.contains(trait_name) {
                return Some(trait_name.clone());
            }
            for a in trait_args {
                if let Some(u) =
                    first_unknown_type_name(a, type_scope, known_named, known_generic, known_traits)
                {
                    return Some(u);
                }
            }
            None
        }
        _ => None,
    }
}

/// 2027-01-02 GL-04b：const 表达式（数组长度/const 默认值/位宽等）中类型位置的未知类型名。
fn first_unknown_expr_type_name(
    e: &Expr,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
) -> Option<String> {
    match e {
        Expr::Cast { expr, ty, .. } => {
            first_unknown_expr_type_name(expr, type_scope, known_named, known_generic, known_traits)
                .or_else(|| {
                    first_unknown_type_name(
                        ty,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                    )
                })
        }
        Expr::Layout { ty, .. } => {
            first_unknown_type_name(ty, type_scope, known_named, known_generic, known_traits)
        }
        Expr::GenericPath {
            type_args,
            method_type_args,
            ..
        } => {
            for t in type_args.iter().chain(method_type_args.iter()) {
                if let Some(u) =
                    first_unknown_type_name(t, type_scope, known_named, known_generic, known_traits)
                {
                    return Some(u);
                }
            }
            None
        }
        Expr::MethodCall {
            recv,
            type_args,
            args,
            ..
        } => {
            first_unknown_expr_type_name(recv, type_scope, known_named, known_generic, known_traits)
                .or_else(|| {
                    type_args.iter().find_map(|t| {
                        first_unknown_type_name(
                            t,
                            type_scope,
                            known_named,
                            known_generic,
                            known_traits,
                        )
                    })
                })
                .or_else(|| {
                    args.iter().find_map(|a| {
                        first_unknown_expr_type_name(
                            a,
                            type_scope,
                            known_named,
                            known_generic,
                            known_traits,
                        )
                    })
                })
        }
        Expr::Call { callee, args, .. } => first_unknown_expr_type_name(
            callee,
            type_scope,
            known_named,
            known_generic,
            known_traits,
        )
        .or_else(|| {
            args.iter().find_map(|a| {
                first_unknown_expr_type_name(
                    a,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                )
            })
        }),
        Expr::Unary { expr, .. } | Expr::Field { base: expr, .. } | Expr::Try { expr, .. } => {
            first_unknown_expr_type_name(expr, type_scope, known_named, known_generic, known_traits)
        }
        Expr::Paren(inner) => first_unknown_expr_type_name(
            inner,
            type_scope,
            known_named,
            known_generic,
            known_traits,
        ),
        Expr::Binary { lhs, rhs, .. } => {
            first_unknown_expr_type_name(lhs, type_scope, known_named, known_generic, known_traits)
                .or_else(|| {
                    first_unknown_expr_type_name(
                        rhs,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                    )
                })
        }
        Expr::Index { base, index, .. } => {
            first_unknown_expr_type_name(base, type_scope, known_named, known_generic, known_traits)
                .or_else(|| {
                    first_unknown_expr_type_name(
                        index,
                        type_scope,
                        known_named,
                        known_generic,
                        known_traits,
                    )
                })
        }
        Expr::Slice {
            base, start, end, ..
        } => {
            first_unknown_expr_type_name(base, type_scope, known_named, known_generic, known_traits)
                .or_else(|| {
                    start.as_ref().and_then(|s| {
                        first_unknown_expr_type_name(
                            s,
                            type_scope,
                            known_named,
                            known_generic,
                            known_traits,
                        )
                    })
                })
                .or_else(|| {
                    end.as_ref().and_then(|s| {
                        first_unknown_expr_type_name(
                            s,
                            type_scope,
                            known_named,
                            known_generic,
                            known_traits,
                        )
                    })
                })
        }
        Expr::FormatStr { parts, .. } => parts.iter().find_map(|p| {
            if let ast::FormatPart::Interp { expr, .. } = p {
                first_unknown_expr_type_name(
                    expr,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                )
            } else {
                None
            }
        }),
        Expr::Repeat { value, count, .. } => first_unknown_expr_type_name(
            value,
            type_scope,
            known_named,
            known_generic,
            known_traits,
        )
        .or_else(|| {
            first_unknown_expr_type_name(
                count,
                type_scope,
                known_named,
                known_generic,
                known_traits,
            )
        }),
        Expr::ArrayLit { elems, .. } | Expr::Tuple { elems, .. } => elems.iter().find_map(|x| {
            first_unknown_expr_type_name(x, type_scope, known_named, known_generic, known_traits)
        }),
        Expr::Match {
            scrutinee, arms, ..
        } => first_unknown_expr_type_name(
            scrutinee,
            type_scope,
            known_named,
            known_generic,
            known_traits,
        )
        .or_else(|| {
            arms.iter().find_map(|arm| {
                arm.guard
                    .as_ref()
                    .and_then(|g| {
                        first_unknown_expr_type_name(
                            g,
                            type_scope,
                            known_named,
                            known_generic,
                            known_traits,
                        )
                    })
                    .or_else(|| {
                        first_unknown_expr_type_name(
                            &arm.body,
                            type_scope,
                            known_named,
                            known_generic,
                            known_traits,
                        )
                    })
            })
        }),
        Expr::Closure { params, ret, .. } => params
            .iter()
            .find_map(|(_, t)| {
                first_unknown_type_name(t, type_scope, known_named, known_generic, known_traits)
            })
            .or_else(|| {
                first_unknown_type_name(ret, type_scope, known_named, known_generic, known_traits)
            }),
        _ => None,
    }
}

fn push_unknown_type_diag(
    t: &Type,
    span: Span,
    owner: &str,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    if let Some(u) =
        first_unknown_type_name(t, type_scope, known_named, known_generic, known_traits)
    {
        diags.push((
            span,
            codes::UNKNOWN_TYPE,
            format!("未知类型 `{u}`（泛型 `{owner}` 的未实例化模板）"),
            "先定义 struct/enum，或检查类型名拼写；实例化后会做完整类型检查",
        ));
    }
}

/// 2027-01-02 GL-04b：类型形参默认值与约束实参中的未知类型名检查（未实例化泛型声明）。
fn check_type_param_decl_types(
    tps: &[ast::TypeParam],
    owner: &str,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    for p in tps {
        if p.is_const {
            if let Some(ct) = &p.const_ty {
                push_unknown_type_diag(
                    ct,
                    p.span,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    diags,
                );
            }
        }
        if let Some(def) = &p.default_ty {
            push_unknown_type_diag(
                def,
                p.span,
                owner,
                type_scope,
                known_named,
                known_generic,
                known_traits,
                diags,
            );
        }
        if let Some(def) = &p.default {
            if let Some(u) = first_unknown_expr_type_name(
                def,
                type_scope,
                known_named,
                known_generic,
                known_traits,
            ) {
                diags.push((
                    p.span,
                    codes::UNKNOWN_TYPE,
                    format!("未知类型 `{u}`（泛型 `{owner}` 的未实例化模板）"),
                    "检查 const 默认值中的类型名拼写",
                ));
            }
        }
        for b in &p.bounds {
            for a in &b.args {
                push_unknown_type_diag(
                    a,
                    p.span,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    diags,
                );
            }
        }
    }
}

/// 2027-01-02 GL-04b：未实例化泛型体内模式引用的未知类型名检查。
fn check_pat_type_names(
    pat: &Pat,
    pat_span: Span,
    owner: &str,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
    struct_fields: &HashMap<String, Vec<String>>,
    enum_variants: &HashMap<String, Vec<String>>,
    assoc_fns: &HashMap<String, Vec<String>>,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    match pat {
        Pat::Struct {
            name,
            span,
            elems,
            tuple,
            ..
        } => {
            if !known_named.contains(name)
                && !known_generic.contains(name)
                && !type_scope.contains(name)
            {
                diags.push((
                    *span,
                    codes::UNKNOWN_TYPE,
                    format!("未知类型 `{name}`（泛型 `{owner}` 的未实例化模板）"),
                    "先定义 struct/enum，或检查模式中的类型名拼写",
                ));
            }
            // 2027-01-02 GL-04b：已知非泛型 struct 的字段名/完整列出/元组结构体形态轻量检查。
            if !type_scope.contains(name) {
                if let Some(fs) = struct_fields.get(name) {
                    let is_tup =
                        !fs.is_empty() && fs.iter().enumerate().all(|(i, f)| f == &i.to_string());
                    if *tuple {
                        if !is_tup {
                            diags.push((
                                *span,
                                codes::TYPE_MISMATCH,
                                format!(
                                    "`{name}` 不是元组结构体（不能写 `{name}(...)` 位置模式；具名结构体写 `{name} {{ 字段... }}`）"
                                ),
                                "按声明写具名结构体模式 `名字 { 字段... }`",
                            ));
                        } else if fs.len() != elems.len() {
                            diags.push((
                                *span,
                                codes::TYPE_MISMATCH,
                                format!(
                                    "元组结构体 `{name}` 有 {} 个字段，模式给了 {} 个（v1 不支持 `..` 省略）",
                                    fs.len(),
                                    elems.len()
                                ),
                                "按字段顺序完整列出模式元素",
                            ));
                        }
                    } else if is_tup {
                        diags.push((
                            *span,
                            codes::TYPE_MISMATCH,
                            format!(
                                "`{name}` 是元组结构体（写 `{name}(a, b)` 位置模式；具名结构体写 `{name} {{ 字段... }}`）"
                            ),
                            "元组结构体用位置模式",
                        ));
                    } else {
                        let mut seen: Vec<&str> = Vec::new();
                        let mut ok = true;
                        for e in elems {
                            let f = match e {
                                Pat::Ident { name: f, .. } => Some(f.as_str()),
                                Pat::Field { name: f, .. } => Some(f.as_str()),
                                _ => None,
                            };
                            let Some(f) = f else {
                                ok = false;
                                continue;
                            };
                            if !fs.iter().any(|x| x.as_str() == f) {
                                ok = false;
                                diags.push((
                                    *span,
                                    codes::FIELD_UNKNOWN,
                                    format!("结构体 `{name}` 没有字段 `{f}`"),
                                    "检查字段名拼写，或查看结构体声明",
                                ));
                            } else if seen.iter().any(|x| *x == f) {
                                ok = false;
                                diags.push((
                                    *span,
                                    codes::DUPLICATE_ITEM,
                                    format!("结构体模式 `{name}` 重复绑定字段 `{f}`"),
                                    "每个字段只能出现一次",
                                ));
                            } else {
                                seen.push(f);
                            }
                        }
                        if ok && seen.len() != fs.len() {
                            diags.push((
                                *span,
                                codes::TYPE_MISMATCH,
                                format!(
                                    "结构体 `{name}` 有 {} 个字段，模式完整列出需 {} 个（v1 不支持 `..` 省略）",
                                    fs.len(),
                                    fs.len()
                                ),
                                "按声明完整列出全部字段",
                            ));
                        }
                    }
                }
            }
            for e in elems {
                check_pat_type_names(
                    e,
                    pat_span,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Pat::Tuple { elems, .. } => {
            for e in elems {
                check_pat_type_names(
                    e,
                    pat_span,
                    owner,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                    struct_fields,
                    enum_variants,
                    assoc_fns,
                    diags,
                );
            }
        }
        Pat::Box { inner, .. } => check_pat_type_names(
            inner,
            pat_span,
            owner,
            type_scope,
            known_named,
            known_generic,
            known_traits,
            struct_fields,
            enum_variants,
            assoc_fns,
            diags,
        ),
        Pat::Field { pat, .. } => check_pat_type_names(
            pat,
            pat_span,
            owner,
            type_scope,
            known_named,
            known_generic,
            known_traits,
            struct_fields,
            enum_variants,
            assoc_fns,
            diags,
        ),
        Pat::Ident { .. } | Pat::Wild | Pat::Error => {}
    }
}

fn check_match_pat_type_names(
    pat: &MatchPat,
    owner: &str,
    type_scope: &HashSet<String>,
    known_named: &HashSet<String>,
    known_generic: &HashSet<String>,
    known_traits: &HashSet<String>,
    struct_fields: &HashMap<String, Vec<String>>,
    enum_variants: &HashMap<String, Vec<String>>,
    assoc_fns: &HashMap<String, Vec<String>>,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    match pat {
        MatchPat::Variant { path, span, .. } if path.len() >= 2 => {
            let root = &path[0];
            if !known_named.contains(root)
                && !known_generic.contains(root)
                && !type_scope.contains(root)
            {
                diags.push((
                    *span,
                    codes::UNKNOWN_TYPE,
                    format!("未知类型 `{root}`（泛型 `{owner}` 的未实例化模板）"),
                    "先定义 enum，或检查模式中的枚举类型名拼写",
                ));
            }
            if let Some(vs) = enum_variants.get(root) {
                if !vs.iter().any(|v| v == &path[1]) {
                    diags.push((
                        *span,
                        codes::VARIANT_UNKNOWN,
                        format!("枚举 `{root}` 没有变体 `{}`", path[1]),
                        "检查枚举变体名拼写，或查看枚举声明",
                    ));
                }
            }
        }
        MatchPat::GenericVariant {
            name,
            type_args,
            variant,
            span,
            ..
        } => {
            if !known_named.contains(name) && !known_generic.contains(name) {
                diags.push((
                    *span,
                    codes::UNKNOWN_TYPE,
                    format!("未知类型 `{name}`（泛型 `{owner}` 的未实例化模板）"),
                    "先定义 enum，或检查模式中的枚举类型名拼写",
                ));
            }
            for ta in type_args {
                if let Some(u) = first_unknown_type_name(
                    ta,
                    type_scope,
                    known_named,
                    known_generic,
                    known_traits,
                ) {
                    diags.push((
                        *span,
                        codes::UNKNOWN_TYPE,
                        format!("未知类型 `{u}`（泛型 `{owner}` 的未实例化模板）"),
                        "检查泛型枚举模式类型实参中的类型名拼写",
                    ));
                }
            }
            if let Some(vs) = enum_variants.get(name) {
                if !vs.iter().any(|v| v == variant) {
                    diags.push((
                        *span,
                        codes::VARIANT_UNKNOWN,
                        format!("枚举 `{name}` 没有变体 `{variant}`"),
                        "检查枚举变体名拼写，或查看枚举声明",
                    ));
                }
            }
        }
        MatchPat::Destructure { pat, span } => check_pat_type_names(
            pat,
            *span,
            owner,
            type_scope,
            known_named,
            known_generic,
            known_traits,
            struct_fields,
            enum_variants,
            assoc_fns,
            diags,
        ),
        _ => {}
    }
}

fn collect_dup_let_expr(
    e: &Expr,
    owner: &str,
    diags: &mut Vec<(Span, &'static str, String, &'static str)>,
) {
    match e {
        Expr::Int { .. }
        | Expr::Float { .. }
        | Expr::Char(..)
        | Expr::Str(..)
        | Expr::Bool(..)
        | Expr::Path(..)
        | Expr::GenericPath { .. }
        | Expr::Layout { .. }
        | Expr::Variant { .. }
        | Expr::Error(..) => {}
        Expr::Unary { expr, .. } | Expr::Field { base: expr, .. } | Expr::Try { expr, .. } => {
            collect_dup_let_expr(expr, owner, diags)
        }
        Expr::Binary { lhs, rhs, .. } => {
            collect_dup_let_expr(lhs, owner, diags);
            collect_dup_let_expr(rhs, owner, diags);
        }
        Expr::Cast { expr, .. } => collect_dup_let_expr(expr, owner, diags),
        Expr::Call { callee, args, .. } => {
            collect_dup_let_expr(callee, owner, diags);
            for a in args {
                collect_dup_let_expr(a, owner, diags);
            }
        }
        Expr::MethodCall { recv, args, .. } => {
            collect_dup_let_expr(recv, owner, diags);
            for a in args {
                collect_dup_let_expr(a, owner, diags);
            }
        }
        Expr::Index { base, index, .. } => {
            collect_dup_let_expr(base, owner, diags);
            collect_dup_let_expr(index, owner, diags);
        }
        Expr::Slice {
            base, start, end, ..
        } => {
            collect_dup_let_expr(base, owner, diags);
            if let Some(s) = start {
                collect_dup_let_expr(s, owner, diags);
            }
            if let Some(s) = end {
                collect_dup_let_expr(s, owner, diags);
            }
        }
        Expr::Paren(inner) => collect_dup_let_expr(inner, owner, diags),
        Expr::FormatStr { parts, .. } => {
            for part in parts {
                if let ast::FormatPart::Interp { expr, .. } = part {
                    collect_dup_let_expr(expr, owner, diags);
                }
            }
        }
        Expr::Repeat { value, count, .. } => {
            collect_dup_let_expr(value, owner, diags);
            collect_dup_let_expr(count, owner, diags);
        }
        Expr::ArrayLit { elems, .. } | Expr::Tuple { elems, .. } => {
            for e in elems {
                collect_dup_let_expr(e, owner, diags);
            }
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            collect_dup_let_expr(scrutinee, owner, diags);
            for arm in arms {
                if let Some(g) = &arm.guard {
                    collect_dup_let_expr(g, owner, diags);
                }
                collect_dup_let_expr(&arm.body, owner, diags);
            }
        }
        Expr::Closure { body, .. } => collect_dup_let_blocks(body, owner, diags),
        Expr::Block { block, .. } => collect_dup_let_blocks(block, owner, diags),
        Expr::Asm(_) => {}
    }
}

fn collect_block_cf(block: &Block, loop_depth: usize, out: &mut Vec<(Span, &'static str)>) {
    for stmt in &block.stmts {
        collect_stmt_cf(stmt, loop_depth, out);
    }
    if let Some(tail) = &block.tail {
        collect_expr_cf(tail, loop_depth, out);
    }
}

fn collect_stmt_cf(stmt: &Stmt, loop_depth: usize, out: &mut Vec<(Span, &'static str)>) {
    match stmt {
        Stmt::Let { init, .. } => {
            if let Some(e) = init {
                collect_expr_cf(e, loop_depth, out);
            }
        }
        Stmt::Expr(e) | Stmt::Semi(e) => collect_expr_cf(e, loop_depth, out),
        Stmt::Assign { place, value, .. } | Stmt::AssignOp { place, value, .. } => {
            collect_expr_cf(place, loop_depth, out);
            collect_expr_cf(value, loop_depth, out);
        }
        Stmt::While { cond, body, .. } => {
            collect_expr_cf(cond, loop_depth, out);
            collect_block_cf(body, loop_depth + 1, out);
        }
        Stmt::For {
            start, end, body, ..
        } => {
            collect_expr_cf(start, loop_depth, out);
            collect_expr_cf(end, loop_depth, out);
            collect_block_cf(body, loop_depth + 1, out);
        }
        Stmt::ForEach { iter, body, .. } => {
            collect_expr_cf(iter, loop_depth, out);
            collect_block_cf(body, loop_depth + 1, out);
        }
        Stmt::Unsafe { body, .. } | Stmt::Unchecked { body, .. } => {
            collect_block_cf(body, loop_depth, out)
        }
        Stmt::If {
            cond,
            then,
            otherwise,
            ..
        } => {
            collect_expr_cf(cond, loop_depth, out);
            collect_block_cf(then, loop_depth, out);
            if let Some(o) = otherwise {
                collect_stmt_cf(o, loop_depth, out);
            }
        }
        Stmt::IfLet {
            scrutinee,
            guard,
            then,
            otherwise,
            ..
        } => {
            collect_expr_cf(scrutinee, loop_depth, out);
            if let Some(g) = guard {
                collect_expr_cf(g, loop_depth, out);
            }
            collect_block_cf(then, loop_depth, out);
            if let Some(o) = otherwise {
                collect_stmt_cf(o, loop_depth, out);
            }
        }
        Stmt::LetElse {
            init,
            guard,
            else_block,
            ..
        } => {
            collect_expr_cf(init, loop_depth, out);
            if let Some(g) = guard {
                collect_expr_cf(g, loop_depth, out);
            }
            collect_block_cf(else_block, loop_depth, out);
        }
        Stmt::Loop { body, .. } => collect_block_cf(body, loop_depth + 1, out),
        Stmt::Break(span) => {
            if loop_depth == 0 {
                out.push((*span, "break"));
            }
        }
        Stmt::Continue(span) => {
            if loop_depth == 0 {
                out.push((*span, "continue"));
            }
        }
        Stmt::Return { value, .. } => {
            if let Some(e) = value {
                collect_expr_cf(e, loop_depth, out);
            }
        }
        Stmt::Error => {}
    }
}

fn collect_expr_cf(e: &Expr, loop_depth: usize, out: &mut Vec<(Span, &'static str)>) {
    match e {
        Expr::Int { .. }
        | Expr::Float { .. }
        | Expr::Char(..)
        | Expr::Str(..)
        | Expr::Bool(..)
        | Expr::Path(..)
        | Expr::GenericPath { .. }
        | Expr::Layout { .. }
        | Expr::Variant { .. }
        | Expr::Error(..) => {}
        Expr::Unary { expr, .. } | Expr::Field { base: expr, .. } | Expr::Try { expr, .. } => {
            collect_expr_cf(expr, loop_depth, out)
        }
        Expr::Binary { lhs, rhs, .. } => {
            collect_expr_cf(lhs, loop_depth, out);
            collect_expr_cf(rhs, loop_depth, out);
        }
        Expr::Cast { expr, .. } => collect_expr_cf(expr, loop_depth, out),
        Expr::Call { callee, args, .. } => {
            collect_expr_cf(callee, loop_depth, out);
            for a in args {
                collect_expr_cf(a, loop_depth, out);
            }
        }
        Expr::MethodCall { recv, args, .. } => {
            collect_expr_cf(recv, loop_depth, out);
            for a in args {
                collect_expr_cf(a, loop_depth, out);
            }
        }
        Expr::Index { base, index, .. } => {
            collect_expr_cf(base, loop_depth, out);
            collect_expr_cf(index, loop_depth, out);
        }
        Expr::Slice {
            base, start, end, ..
        } => {
            collect_expr_cf(base, loop_depth, out);
            if let Some(s) = start {
                collect_expr_cf(s, loop_depth, out);
            }
            if let Some(s) = end {
                collect_expr_cf(s, loop_depth, out);
            }
        }
        Expr::Paren(inner) => collect_expr_cf(inner, loop_depth, out),
        Expr::FormatStr { parts, .. } => {
            for part in parts {
                if let ast::FormatPart::Interp { expr, .. } = part {
                    collect_expr_cf(expr, loop_depth, out);
                }
            }
        }
        Expr::Repeat { value, count, .. } => {
            collect_expr_cf(value, loop_depth, out);
            collect_expr_cf(count, loop_depth, out);
        }
        Expr::ArrayLit { elems, .. } | Expr::Tuple { elems, .. } => {
            for e in elems {
                collect_expr_cf(e, loop_depth, out);
            }
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            collect_expr_cf(scrutinee, loop_depth, out);
            for arm in arms {
                if let Some(g) = &arm.guard {
                    collect_expr_cf(g, loop_depth, out);
                }
                collect_expr_cf(&arm.body, loop_depth, out);
            }
        }
        Expr::Closure { body, .. } => collect_block_cf(body, 0, out),
        Expr::Block { block, .. } => collect_block_cf(block, loop_depth, out),
        Expr::Asm(_) => {}
    }
}

/// GL-04b：单态化入口。返回改写后的程序 + 诊断；预算默认值可用环境变量覆盖。
pub fn monomorphize(program: &ast::Program, pointer_bits: u16) -> MonoResult {
    let max_total = env_u32("MAN_MONO_MAX_INSTANCES", DEFAULT_MAX_INSTANCES);
    let max_per = env_u32("MAN_MONO_MAX_PER_FN", DEFAULT_MAX_PER_GENERIC);
    let max_bytes = env_u32("MAN_MONO_MAX_BYTES", 8 * 1024 * 1024) as usize;
    let mut m = Mono::new(program, max_total, max_per, max_bytes, pointer_bits);
    // 2027-01-02 GL-11a：声明期约束校验与 trait impl coherence（先于实例化/改写）。
    m.check_decl_type_param_dups(&program.items);
    m.check_decl_bounds(&program.items);
    m.check_decl_type_default_order(&program.items);
    m.check_impl_coherence(&program.items);
    m.check_inherent_impl_overlap(&program.items);
    let mut items: Vec<Item> = Vec::new();
    let empty: HashMap<String, Type> = HashMap::new();
    for item in &program.items {
        if let Some(new_item) = m.rewrite_item(item, &empty) {
            items.push(new_item);
        }
    }
    m.instantiate_queue();
    m.finalize_trait_method_instances(&mut items);
    m.check_uninstantiated_generic_templates(&program.items);
    items.extend(m.generated_traits);
    items.extend(m.generated_types);
    items.extend(m.generated_impls);
    items.extend(m.generated);
    MonoResult {
        program: ast::Program { items },
        diags: m.diags,
    }
}
