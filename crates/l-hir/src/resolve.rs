//! AST → HIR：类型降级 + 名字解析。
//!
//! 只做两件事：
//! 1. **类型**：`ast::Type` → `TyId`（查 [`l_types::TypeTable`]）
//! 2. **名字**：字符串 → `LocalId` / `FnId` / `ConstId` / 库路径
//!
//! **不做类型检查**（那是下一步）。`as`、字面量后缀这些"类型必须现在定"的
//! 地方会登记 `TyId`；其余留给类型检查。

use std::collections::{HashMap, HashSet};

use l_frontend::ast::{self, Item, ScalarTy, Stmt};
use l_frontend::{codes, Diagnostic, Severity, Span};
use l_types::{Target, TyData, TyId, TypeTable};

use crate::hir::*;

pub struct ResolveResult {
    pub hir: Hir,
    pub types: TypeTable,
    pub diags: Vec<Diagnostic>,
    /// **警告单独一条通道**：不塞进 `diags`，否则所有"断言没有诊断"的测试
    /// 和调用方（借用/MIR/后续阶段）都会被一条 `W-` 打乱。
    pub warnings: Vec<Diagnostic>,
    /// GL-11h R11（2027-01-02）：`#[link(name = "...")]` 声明的显式 C 库（去重、保序）。
    /// 只允许出现在无函数体的 host `extern "C"` 声明上；由 lanc 的宿主链接阶段传给链接器。
    pub link_libs: Vec<String>,
}

pub fn resolve(program: &ast::Program, target: Target, libs: &dyn LibraryIndex) -> ResolveResult {
    resolve_with_libs(program, target, libs, &std::collections::HashSet::new())
}

/// 带「哪些项来自 `.mans` 库」的版本（P0-22）。
///
/// 库项会被拼进同一个程序，所以它们在 AST 上和用户项长得一样；
/// `lib_spans` 标出它们的位置，用来**跳过**「与库函数同名却没写 `#[override]`」
/// 这条检查——它们本来就是库函数，不该和自己冲突。
pub fn resolve_with_libs(
    program: &ast::Program,
    target: Target,
    libs: &dyn LibraryIndex,
    lib_spans: &std::collections::HashSet<Span>,
) -> ResolveResult {
    resolve_with_packages(program, target, libs, lib_spans, &PackageCtx::default())
}

/// GL-04e：编译期包可见性上下文（`#[internal]` 跨包强制）。
///
/// - **空上下文**（`pkg_names` 为空）= 未启用包检查：单文件 / 没有 `mans.toml` 的既有模式，
///   `#[internal]` 只记录不报错（同文件/同目录 `.mans` 视为同包）。
/// - 非空时：`pkg_names[0]` = 入口包（`mans.toml` 所在包），其余 = 依赖包（按依赖名排序）；
///   `file_pkg` 把 `Span.file` 映射到包下标（缺省按 0）。引用 `#[internal]` 顶层项的 span
///   与该项属包不同 → `E-ITEM-INTERNAL`。
#[derive(Clone, Debug, Default)]
pub struct PackageCtx {
    /// 源文件 id（`Span.file`）→ 包下标
    pub file_pkg: HashMap<u32, u32>,
    /// 包下标 → 包名（0 = 入口包；仅诊断用）
    pub pkg_names: Vec<String>,
}

impl PackageCtx {
    pub fn is_enabled(&self) -> bool {
        !self.pkg_names.is_empty()
    }
}

/// GL-04e：`#[internal]` 顶层项的命名空间（诊断用）。
#[derive(Clone, Copy)]
enum InternalKind {
    Fn,
    Const,
    Static,
    Type,
}

impl InternalKind {
    fn label(self) -> &'static str {
        match self {
            InternalKind::Fn => "函数",
            InternalKind::Const => "常量",
            InternalKind::Static => "静态量",
            InternalKind::Type => "类型",
        }
    }
}

/// GL-04e：带包可见性上下文的解析入口（`lanc` 编译入口用；`resolve_with_libs` 传空上下文）。
pub fn resolve_with_packages(
    program: &ast::Program,
    target: Target,
    libs: &dyn LibraryIndex,
    lib_spans: &std::collections::HashSet<Span>,
    packages: &PackageCtx,
) -> ResolveResult {
    resolve_with_platform(
        program,
        target,
        libs,
        lib_spans,
        packages,
        l_types::PlatformSpec::HOST,
    )
}

/// GL-08 G8-5a：带平台能力投影的解析入口（`lanc` 编译入口用）。
///
/// `platform` 由 `lanc` 按目标 triple + `--freestanding` 计算（`PlatformSpec::from_triple`）。
/// 用于 `use std` 能力门（`has_os=false` → `E-PLATFORM-STD-UNAVAILABLE`）与分配能力门
/// （`has_alloc=false` 且未注入用户分配器 → `E-PLATFORM-NO-ALLOC`；24 章 §4.7/§4.4-c）。
/// 传 [`PlatformSpec::HOST`](l_types::PlatformSpec::HOST) 时行为与 `resolve_with_packages` 相同。
/// v1 的注入形态：程序顶层定义 `#[no_mangle] extern "C" fn malloc/free`（与 codegen 的
/// `user_sym` 及 `target32_heap` 测试一致）；`Region` 与 `#[global_allocator]` v1
/// （lanc 合成 malloc/free 转发）也已落地。
pub fn resolve_with_platform(
    program: &ast::Program,
    target: Target,
    libs: &dyn LibraryIndex,
    lib_spans: &std::collections::HashSet<Span>,
    packages: &PackageCtx,
    platform: l_types::PlatformSpec,
) -> ResolveResult {
    let mut resolver = Resolver {
        types: TypeTable::new(target),
        libs,
        lib_spans: lib_spans.clone(),
        packages: packages.clone(),
        platform,
        user_allocator: user_provides_allocator(program),
        internal_fns: HashMap::new(),
        internal_consts: HashMap::new(),
        internal_statics: HashMap::new(),
        internal_types: HashMap::new(),
        scopes: Vec::new(),
        diags: Vec::new(),
        fns: HashMap::new(),
        deprecated_fns: HashMap::new(),
        must_use_fns: HashSet::new(),
        consts: HashMap::new(),
        const_asts: HashMap::new(),
        const_fn_asts: HashMap::new(),
        next_local: 0,
        hir: Hir::default(),
        imported: HashMap::new(),
        std_imports: HashMap::new(),
        type_names: HashMap::new(),
        trait_ids: HashMap::new(),
        generic_cache: HashMap::new(),
        type_spans: HashMap::new(),
        filled_types: HashSet::new(),
        struct_asts: HashMap::new(),
        enum_asts: HashMap::new(),
        filling_types: HashSet::new(),
        statics: HashMap::new(),
        unsafe_depth: 0,
        in_static_init: false,
        declared: Vec::new(),
        read_locals: HashSet::new(),
        warnings: Vec::new(),
        link_libs: Vec::new(),
        closure_fns: Vec::new(),
        closure_base: 0,
        closure_floor: Vec::new(),
        capture_stack: Vec::new(),
        capture_mut_stack: Vec::new(),
        mut_only_methods: collect_mut_only_methods(program),
        inherent_assoc_names: collect_inherent_assoc_names(program),
        local_hints: HashMap::new(),
        impl_fn_buf: Vec::new(),
    };
    resolver.run(program);

    let Resolver {
        hir,
        types,
        diags,
        warnings,
        link_libs,
        ..
    } = resolver;
    ResolveResult {
        hir,
        types,
        diags,
        warnings,
        link_libs,
    }
}

/// GL-08 G8-5b（GAP-20）：v1 分配器注入判定。
///
/// freestanding 等 `has_alloc=false` 目标默认没有分配器；用户可在源码顶层给出
/// `#[no_mangle] extern "C" fn malloc(...)` 与 `free(...)` 的**定义**（codegen 据此省略 CRT
/// `declare`，运行时分配走用户定义）。只有同时提供两者才算注入（只给一个是悬空符号）。
/// `Region`/`region_try_alloc` 与 `#[global_allocator]` v1 已落地（24 章 §4.2、§4.4-c）。
fn user_provides_allocator(program: &ast::Program) -> bool {
    let mut has_malloc = false;
    let mut has_free = false;
    for item in &program.items {
        let Item::Fn(f) = item else {
            continue;
        };
        if f.is_decl || f.abi.as_deref() != Some("C") {
            continue;
        }
        if !f.attrs.iter().any(|a| a.name == "no_mangle") {
            continue;
        }
        match f.name.as_str() {
            "malloc" => has_malloc = true,
            "free" => has_free = true,
            _ => {}
        }
    }
    has_malloc && has_free
}

/// D67 S3：一个捕获草稿——闭包 body 里的新局部 ← 创建处的源局部（按值复制）。
/// B3-R7/R8（GAP-03 FnMut）：`by_mut_ref = true` 时改为**按 `&mut` 引用捕获**（源局部须属于闭包的直接外层
/// 函数；Copy 标量与非 Copy owned 值均可；body 里的引用被改写成 `*new_local`）。
#[derive(Clone, Copy)]
struct CaptureDraft {
    new_local: LocalId,
    source_local: LocalId,
    by_mut_ref: bool,
}

/// B3-R13（GAP-03 FnMut 第三刀）：闭包预扫描用的**外层局部提示**——名字 →（是否 `let mut` 可写绑定、是否引用/指针）。
/// 只在 resolver 自己的 `let`/参数处理时登记（`let mut c = C(0)` → 可写 owned；`let r: &mut C = &mut c` /
/// `let r = &mut c` → 引用；参数 `c: &mut C` → 引用；owned 参数 → 不可写）。**仅用于方法调用自动判写**：
/// 对 `&mut` 引用局部（`r.inc()` 经快照 &mut 指针已能写穿）与不可写局部（留给 checker 报「要求接收者可写」）
/// **不**标记；未知提示（参数/复杂表达式根）也不标记，保持旧行为不回归。
#[derive(Clone, Copy)]
struct LocalHint {
    mutable: bool,
    is_ref: bool,
}

/// B3-R13：AST 类型是否引用/裸指针（`&T`/`&mut T`/`*const T`/`*mut T`）。
fn ast_type_is_ref(ty: &ast::Type) -> bool {
    matches!(ty, ast::Type::Ref { .. } | ast::Type::Ptr { .. })
}

/// B3-R13：AST 初值是否直接取引用/指针（`&x`/`&mut x`；用于无注解 `let r = &mut c`）。
fn ast_expr_is_ref(e: &ast::Expr) -> bool {
    matches!(
        e,
        ast::Expr::Unary {
            op: ast::UnOp::Ref | ast::UnOp::RefMut,
            ..
        } | ast::Expr::Cast { .. }
    )
}

/// B3-R13（GAP-03 FnMut 第三刀）：**方法名表**——哪些方法名在程序里**只**以 `&mut self` 声明
/// （`impl` 方法 + `trait` 方法签名；同名的 `&self`/`self`/关联函数一律算非可变）。
/// 用「名字全局唯一可变」做保守判据：**混名（既有 `&self` 又有 `&mut self`）不自动判写**（保持旧行为，
/// 由 checker 报「要求接收者可写」——避免把只读闭包误判成 FnMut 或误报不可写外层）。
fn collect_mut_only_methods(program: &ast::Program) -> HashSet<String> {
    let mut muts: HashSet<String> = HashSet::new();
    let mut others: HashSet<String> = HashSet::new();
    let mut note = |name: &str, recv: Option<ast::Receiver>| {
        if recv == Some(ast::Receiver::RefMut) {
            muts.insert(name.to_string());
        } else {
            others.insert(name.to_string());
        }
    };
    for item in &program.items {
        match item {
            ast::Item::Impl(imp) => {
                for m in &imp.methods {
                    note(&m.name, m.receiver);
                }
            }
            ast::Item::Trait(tr) => {
                for m in &tr.methods {
                    note(&m.name, m.receiver);
                }
            }
            _ => {}
        }
    }
    muts.retain(|n| !others.contains(n));
    muts
}

/// GL-04b：预扫描固有 impl 的关联函数名（`impl Ty { fn f(..) .. }`，无接收者）。
/// 用于 `Enum::f(..)` 在函数体解析阶段区分「关联函数调用」与「未知变体」。
fn collect_inherent_assoc_names(program: &ast::Program) -> HashSet<(String, String)> {
    let mut names = HashSet::new();
    for item in &program.items {
        let ast::Item::Impl(imp) = item else {
            continue;
        };
        if imp.trait_name.is_some() {
            continue;
        }
        let ty_label = impl_ty_label(&imp.self_ty);
        for m in &imp.methods {
            if m.receiver.is_none() {
                names.insert((ty_label.clone(), m.name.clone()));
            }
        }
    }
    names
}

/// B3-R7/R8/R13（GAP-03 FnMut）：预扫描闭包体，收集**直接在该闭包体内**被写的名字——
/// `n = …`/`n += …`（`Assign`/`AssignOp` 的 place 根路径）、`&mut n`（`RefMut` 的 Path 根）、
/// **可变内建的第一参**（`MUTATING_BUILTINS` 的根路径，如 `vec_push(v, x)`/`string_push_str(s, …)`），
/// 以及 **R13：`&mut self` 方法调用**（方法名在程序里只以 `&mut self` 声明，且接收者根是**可写 owned 局部**
/// ——`hints` 里 `mutable && !is_ref`；`c.inc()`、`c.add(5)`、`o.sub.inc()`）。
/// **不进入嵌套闭包体**（嵌套修改走旧路径，避免把栈上影子局部借给会逃逸的内层闭包）。
/// 只用于决定捕获方式（`&mut` 引用 vs 按值快照）；类型/可变性/借用仍由 checker/borrow 校验。
fn collect_mutated_names(
    block: &ast::Block,
    hints: &HashMap<String, LocalHint>,
    mut_only: &HashSet<String>,
) -> HashSet<String> {
    let mut out = HashSet::new();
    walk_block_muts(block, &mut out, hints, mut_only);
    out
}

/// B3-R8（FnMut 第二刀）：**第一参是可变地点的内建**——调用它们 = 写第一参的根局部
/// （与 checker 里「要修改 … 可变地点」的内建一致：Vec/String/Volatile/Shared 的写/改操作）。
/// resolver 没有类型/签名表，用这份静态名单判定「闭包体内是否写了这个局部」；只影响捕获方式，
/// 类型/可变性/借用仍由 checker/borrow 校验。方法调用（`&mut self`）不在名单（见边界说明）。
const MUTATING_BUILTINS: &[&str] = &[
    // Vec 改/写
    "vec_push",
    "vec_try_push",
    "vec_pop",
    "vec_set",
    "vec_clear",
    "vec_insert",
    "vec_remove",
    "vec_reserve",
    "vec_try_reserve",
    "vec_shrink_to_fit",
    "vec_reverse",
    "vec_drain",
    "vec_truncate",
    "vec_retain",
    "vec_swap_remove",
    "vec_sort",
    // String 改/写
    "string_push_str",
    "string_try_push_str",
    "string_push_char",
    "string_try_push_char",
    "string_clear",
    "string_reserve",
    "string_try_reserve",
    "string_truncate",
    "string_try_truncate",
    "string_shrink_to_fit",
    "string_pop",
    "string_remove",
    "string_insert",
    // 硬件/共享状态写
    "volatile_write",
    "mmio_write",
    "shared_write",
];

fn mutated_place_root(e: &ast::Expr) -> Option<String> {
    match e {
        ast::Expr::Path(n, _) => Some(n.clone()),
        ast::Expr::Field { base, .. } | ast::Expr::Index { base, .. } | ast::Expr::Paren(base) => {
            mutated_place_root(base)
        }
        _ => None,
    }
}

fn walk_block_muts(
    b: &ast::Block,
    out: &mut HashSet<String>,
    hints: &HashMap<String, LocalHint>,
    mut_only: &HashSet<String>,
) {
    for s in &b.stmts {
        walk_stmt_muts(s, out, hints, mut_only);
    }
    if let Some(t) = &b.tail {
        walk_expr_muts(t, out, hints, mut_only);
    }
}

fn walk_stmt_muts(
    s: &ast::Stmt,
    out: &mut HashSet<String>,
    hints: &HashMap<String, LocalHint>,
    mut_only: &HashSet<String>,
) {
    match s {
        ast::Stmt::Assign { place, value, .. } | ast::Stmt::AssignOp { place, value, .. } => {
            if let Some(n) = mutated_place_root(place) {
                out.insert(n);
            }
            walk_expr_muts(place, out, hints, mut_only);
            walk_expr_muts(value, out, hints, mut_only);
        }
        ast::Stmt::Let { init, .. } => {
            if let Some(e) = init {
                walk_expr_muts(e, out, hints, mut_only);
            }
        }
        ast::Stmt::Expr(e) | ast::Stmt::Semi(e) => walk_expr_muts(e, out, hints, mut_only),
        ast::Stmt::Return { value, .. } => {
            if let Some(e) = value {
                walk_expr_muts(e, out, hints, mut_only);
            }
        }
        ast::Stmt::If {
            cond,
            then,
            otherwise,
            ..
        } => {
            walk_expr_muts(cond, out, hints, mut_only);
            walk_block_muts(then, out, hints, mut_only);
            if let Some(o) = otherwise {
                walk_stmt_muts(o, out, hints, mut_only);
            }
        }
        ast::Stmt::IfLet {
            scrutinee,
            guard,
            then,
            otherwise,
            ..
        } => {
            walk_expr_muts(scrutinee, out, hints, mut_only);
            if let Some(g) = guard {
                walk_expr_muts(g, out, hints, mut_only);
            }
            walk_block_muts(then, out, hints, mut_only);
            if let Some(o) = otherwise {
                walk_stmt_muts(o, out, hints, mut_only);
            }
        }
        ast::Stmt::LetElse {
            init,
            guard,
            else_block,
            ..
        } => {
            walk_expr_muts(init, out, hints, mut_only);
            if let Some(guard) = guard {
                walk_expr_muts(guard, out, hints, mut_only);
            }
            walk_block_muts(else_block, out, hints, mut_only);
        }
        ast::Stmt::While { cond, body, .. } => {
            walk_expr_muts(cond, out, hints, mut_only);
            walk_block_muts(body, out, hints, mut_only);
        }
        ast::Stmt::For {
            start, end, body, ..
        } => {
            walk_expr_muts(start, out, hints, mut_only);
            walk_expr_muts(end, out, hints, mut_only);
            walk_block_muts(body, out, hints, mut_only);
        }
        ast::Stmt::ForEach { iter, body, .. } => {
            walk_expr_muts(iter, out, hints, mut_only);
            walk_block_muts(body, out, hints, mut_only);
        }
        ast::Stmt::Loop { body, .. }
        | ast::Stmt::Unsafe { body, .. }
        | ast::Stmt::Unchecked { body, .. } => walk_block_muts(body, out, hints, mut_only),
        ast::Stmt::Break(_) | ast::Stmt::Continue(_) | ast::Stmt::Error => {}
    }
}

fn walk_expr_muts(
    e: &ast::Expr,
    out: &mut HashSet<String>,
    hints: &HashMap<String, LocalHint>,
    mut_only: &HashSet<String>,
) {
    match e {
        // 嵌套闭包体不进入（见 collect_mutated_names 注释）。
        ast::Expr::Closure { .. } => {}
        ast::Expr::Unary {
            op: ast::UnOp::RefMut,
            expr,
            ..
        } => {
            if let Some(n) = mutated_place_root(expr) {
                out.insert(n);
            }
            walk_expr_muts(expr, out, hints, mut_only);
        }
        ast::Expr::Unary { expr, .. }
        | ast::Expr::Cast { expr, .. }
        | ast::Expr::Field { base: expr, .. }
        | ast::Expr::Try { expr, .. }
        | ast::Expr::Paren(expr) => walk_expr_muts(expr, out, hints, mut_only),
        ast::Expr::Binary { lhs, rhs, .. } => {
            walk_expr_muts(lhs, out, hints, mut_only);
            walk_expr_muts(rhs, out, hints, mut_only);
        }
        ast::Expr::Call { callee, args, .. } => {
            // 可变内建的第一参 = 写其根局部（`vec_push(v, x)`/`string_push_str(s, …)`/`volatile_write(p, v)`…）。
            if let ast::Expr::Path(name, _) = &**callee {
                if MUTATING_BUILTINS.contains(&name.as_str()) {
                    if let Some(first) = args.first() {
                        if let Some(n) = mutated_place_root(first) {
                            out.insert(n);
                        }
                    }
                }
            }
            walk_expr_muts(callee, out, hints, mut_only);
            for a in args {
                walk_expr_muts(a, out, hints, mut_only);
            }
        }
        ast::Expr::MethodCall {
            recv, method, args, ..
        } => {
            // B3-R13（GAP-03 FnMut 第三刀）：`&mut self` 方法调用自动判写——方法名在程序里**只**以
            // `&mut self` 声明（`mut_only`），且接收者根是可写 owned 外层局部（`let mut c = C(0)` /
            // 字段链 `o.sub`；引用局部 `let r: &mut C`/参数 `&mut C` 已能经快照写穿，**不**标记；
            // 不可写/未知提示也不标记——不可写局部留给 checker 报「要求接收者可写（let mut）」）。
            if mut_only.contains(method.as_str()) {
                if let Some(root) = mutated_place_root(recv) {
                    if let Some(h) = hints.get(&root) {
                        if h.mutable && !h.is_ref {
                            out.insert(root);
                        }
                    }
                }
            }
            walk_expr_muts(recv, out, hints, mut_only);
            for a in args {
                walk_expr_muts(a, out, hints, mut_only);
            }
        }
        ast::Expr::Index { base, index, .. } => {
            walk_expr_muts(base, out, hints, mut_only);
            walk_expr_muts(index, out, hints, mut_only);
        }
        ast::Expr::Slice {
            base, start, end, ..
        } => {
            walk_expr_muts(base, out, hints, mut_only);
            if let Some(start) = start {
                walk_expr_muts(start, out, hints, mut_only);
            }
            if let Some(end) = end {
                walk_expr_muts(end, out, hints, mut_only);
            }
        }
        ast::Expr::Repeat { value, count, .. } => {
            walk_expr_muts(value, out, hints, mut_only);
            walk_expr_muts(count, out, hints, mut_only);
        }
        ast::Expr::ArrayLit { elems, .. } | ast::Expr::Tuple { elems, .. } => {
            for x in elems {
                walk_expr_muts(x, out, hints, mut_only);
            }
        }
        ast::Expr::Match {
            scrutinee, arms, ..
        } => {
            walk_expr_muts(scrutinee, out, hints, mut_only);
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    walk_expr_muts(guard, out, hints, mut_only);
                }
                walk_expr_muts(&arm.body, out, hints, mut_only);
            }
        }
        ast::Expr::Block { block, .. } => walk_block_muts(block, out, hints, mut_only),
        ast::Expr::Int { .. }
        | ast::Expr::Float { .. }
        | ast::Expr::Char(..)
        | ast::Expr::Str(..)
        | ast::Expr::Bool(..)
        | ast::Expr::Path(..)
        | ast::Expr::GenericPath { .. }
        | ast::Expr::Layout { .. }
        | ast::Expr::FormatStr { .. }
        | ast::Expr::Variant { .. }
        | ast::Expr::Asm(..)
        | ast::Expr::Error(..) => {}
    }
}

/// B3-R3（GL-11a/GAP-28）：static 两遍解析的暂存项——第一遍登记名字/类型/属性（让初值能前向引用后面的
/// static），第二遍按源码顺序解析初值并 push 进 `hir.statics`（push 顺序 = 第一遍登记的 index）。
struct PendingStatic<'a> {
    name: String,
    ty: TyId,
    mutable: bool,
    used: bool,
    align: Option<u64>,
    section: Option<String>,
    is_global_allocator: bool,
    init: &'a ast::Expr,
    span: Span,
}

/// GL-11a R3/R4：数组长度/重复次数常量表达式求值用的「类型」。
#[derive(Clone, Debug, PartialEq, Eq)]
enum LenTy {
    Int {
        bits: u16,
        signed: bool,
    },
    Bool,
    Char,
    /// 浮点（2027-01-01 GL-11a 起进长度表达式/常量初值；最终长度仍须 `as` 成整数）。
    Float {
        bits: u16,
    },
    /// 其它类型（结构体等）——用于报「结果必须是整数（实际是 …）」。
    Other(String),
}

/// GL-11a R3/R4：数组长度/重复次数常量初值求值结果。
#[derive(Clone, Copy, Debug, PartialEq)]
enum LenVal {
    Int(u64),
    Bool(bool),
    Char(char),
    Float(f64),
}

/// 2027-01-02 GL-11a：长度位置 const fn 求值的控制流结果（`return`/尾表达式 = Value）。
enum LenFnFlow {
    Normal,
    Value(LenVal),
    Break,
    Continue,
}

/// 2027-01-02 GL-11a：聚合返回 const fn 符号求值的控制流结果。
enum AggFlow {
    Normal,
    Value(ast::Expr),
    Break,
    Continue,
}

/// 2027-01-02 GL-11a：长度位置 const fn 求值的词法作用域替换环境。
///
/// 局部以已闭合的表达式存储（参数/`let`/赋值都替换掉更内层局部）；`undo` 记录块内 `let`
/// 遮蔽的旧值并在块退出时恢复，因此分支内新声明/遮蔽不外泄，而对外层局部的赋值会持久。
struct LenLocals {
    values: HashMap<String, ast::Expr>,
    undo: Vec<Vec<(String, Option<ast::Expr>)>>,
}

impl LenLocals {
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

    fn declare(&mut self, name: String, v: ast::Expr) {
        let old = self.values.insert(name.clone(), v);
        if let Some(top) = self.undo.last_mut() {
            top.push((name, old));
        }
    }

    fn assign(&mut self, name: &str, v: ast::Expr) -> bool {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), v);
            true
        } else {
            false
        }
    }
}

/// GL-11a R4：长度表达式静态推断/求值错误（区分类型错误与暂不支持，便于映射诊断码）。
#[derive(Clone, Debug)]
enum LenExprErr {
    Type(String),
    Unsupported(String),
}

impl LenExprErr {
    fn msg(&self) -> String {
        match self {
            LenExprErr::Type(m) | LenExprErr::Unsupported(m) => m.clone(),
        }
    }
}

/// 诊断用：AST 类型的简短可读名。
fn ast_type_name(ty: &ast::Type) -> String {
    match ty {
        ast::Type::Scalar(s) => s.as_str().to_string(),
        ast::Type::Named(n) => n.clone(),
        ast::Type::Never => "!".to_string(),
        ast::Type::Ref { .. } | ast::Type::Ptr { .. } => "指针/引用".to_string(),
        ast::Type::Array { .. } => "数组".to_string(),
        ast::Type::Slice { .. } => "切片".to_string(),
        ast::Type::Tuple(items) if items.is_empty() => "()".to_string(),
        ast::Type::Tuple(_) => "元组".to_string(),
        ast::Type::Cap(_) => "Cap".to_string(),
        ast::Type::Atomic { .. } => "原子整数".to_string(),
        ast::Type::Str => "str".to_string(),
        ast::Type::String => "String".to_string(),
        ast::Type::Fn { .. } => "函数指针".to_string(),
        ast::Type::Dyn { .. } | ast::Type::DynFn { .. } => "trait object".to_string(),
        ast::Type::Generic { name, .. } => name.clone(),
        ast::Type::Const(_) => "const 实参".to_string(),
        ast::Type::Error => "错误类型".to_string(),
    }
}

/// 诊断用：长度表达式类型名（`i64`/`u32`/`bool`/`char`/`f64`…）。
fn len_ty_name(t: &LenTy) -> String {
    match t {
        LenTy::Int { bits, signed } => format!("{}{bits}", if *signed { "i" } else { "u" }),
        LenTy::Bool => "bool".to_string(),
        LenTy::Char => "char".to_string(),
        LenTy::Float { bits } => format!("f{bits}"),
        LenTy::Other(name) => name.clone(),
    }
}

struct Resolver<'a> {
    /// 全局：名字 → (索引, 类型, 是否 mut)
    statics: HashMap<String, (u32, TyId, bool)>,
    /// L8c G2：prelude 泛型实例缓存（(名字, 实参 TyId) → 实例 TyId），保证类型同一性
    generic_cache: HashMap<(String, Vec<TyId>), TyId>,
    /// `unsafe` 嵌套深度：解析表达式时用它判「`static mut` 有没有包在 unsafe 里」。
    /// 放在 resolve 而不是 check：解析**每个表达式恰好一次**，不会重复报错。
    unsafe_depth: u32,
    /// B2-R29：正在解析 **static 初值**——初值里取 `static mut` 的**地址**（`= X` / `&(*X)` /
    /// `&mut (*X)`）是编译期重定位，不是运行期访问，放行 `E-UNSAFE-REQUIRED`；读取其值仍由
    /// lower 的常量求值拒绝（`*X` 等）。
    in_static_init: bool,
    types: TypeTable,
    libs: &'a dyn LibraryIndex,
    /// 来自 `.mans` 库的项在 AST 里的位置（P0-22）：这些项**不算**"用户遮蔽库函数"。
    lib_spans: HashSet<Span>,
    /// GL-04e：包/可见性上下文（空 = 不启用跨包 `#[internal]` 检查）。
    packages: PackageCtx,
    /// GL-08 G8-5a：目标能力投影（`use std` 能力门；默认 host 六项全真）。
    platform: l_types::PlatformSpec,
    /// GL-08 G8-5b：用户是否注入分配器（顶层 `#[no_mangle] extern "C" fn malloc/free` 定义）。
    /// `has_alloc=false` 目标上只有注入后才放行分配 API（24 章 §4.4-c）。
    user_allocator: bool,
    /// GL-04e：`#[internal]` 顶层项的属包（名字 → 包下标；包检查未启用时只记录不判定）。
    internal_fns: HashMap<String, u32>,
    internal_consts: HashMap<String, u32>,
    internal_statics: HashMap<String, u32>,
    internal_types: HashMap<String, u32>,
    scopes: Vec<HashMap<String, LocalId>>,
    diags: Vec<Diagnostic>,
    /// 函数名 → FnId（本文件内）
    fns: HashMap<String, FnId>,
    /// 标了 `#[deprecated]` 的函数（调用点发 W-DEPRECATED）；值是可选的说明
    deprecated_fns: HashMap<FnId, Option<String>>,
    /// 标了 `#[must_use]` 的函数（`let _ =` 丢弃时发 W-MUST-USE）
    must_use_fns: HashSet<FnId>,
    /// 常量名 → ConstId
    consts: HashMap<String, ConstId>,
    /// GL-11a R3：顶层 `const` 声明（名字 → (声明类型, 初值 AST)）。
    /// 数组长度/重复次数的 `const` 名解析用；在 `run()` 最开头收集（早于 struct 字段布局/函数签名），
    /// 所以支持前向引用；值由 `eval_const_len_name` 按与 l-mir 相同的整数语义现算。
    const_asts: HashMap<String, (ast::Type, ast::Expr)>,
    /// 2027-01-02 GL-11a：非泛型 `const fn` AST（数组长度/重复次数里的 const fn 调用求值用）。
    const_fn_asts: HashMap<String, ast::FnDecl>,
    next_local: u32,
    hir: Hir,
    /// `use math::PI` 导入的名字 → (库, 原名)
    imported: HashMap<String, (String, String)>,
    /// GL-08（2027-01-02）：`use std::<module>::<name>` 导入的内建 std 导出 → (模块, 原名)。
    /// 当前只登记 core/alloc 面（str/String/Vec/HashMap/Box/mem）；调用点映射到既有内建别名。
    std_imports: HashMap<String, (String, String)>,
    /// 类型名（struct）→ TyId
    type_names: HashMap<String, TyId>,
    /// D67：trait 名 → `Hir.traits` 索引（`dyn Trait` 类型与对象安全检查用）
    trait_ids: HashMap<String, u32>,
    /// 类型名 → 声明位置（递归类型诊断用）
    type_spans: HashMap<String, Span>,
    /// 已经填过字段的类型（重复声明时只填第一份）
    filled_types: HashSet<String>,
    /// GL-11a 主线 R9（2026-12-19）：struct/enum 声明 AST（按需填充布局内建目标类型用）。
    struct_asts: HashMap<String, ast::StructDecl>,
    enum_asts: HashMap<String, ast::EnumDecl>,
    /// 正在填字段的类型名（长度里的布局内建不能依赖未填完/正在填/循环的类型）。
    filling_types: HashSet<String>,
    /// 当前函数里 `let` 声明的局部（用于 `W-UNUSED-VARIABLE`）
    declared: Vec<(LocalId, String, Span, bool)>,
    /// 当前函数里**被读取**过的局部
    read_locals: HashSet<LocalId>,
    /// 警告（与 `diags` 分开：警告不该让调用方当成"编译失败"）
    warnings: Vec<Diagnostic>,
    /// L9b：闭包生成的匿名函数（解析完所有顶层函数后追加到 `hir.fns`）
    closure_fns: Vec<HirFn>,
    /// L9b：闭包 FnId 的基址（= 顶层函数个数，第一遍登记时算好）
    closure_base: u32,
    /// L9b：当前闭包允许看见的作用域下界；更外层的作用域 = 捕获（v1 拒绝）
    closure_floor: Vec<usize>,
    /// D67 S3：并行栈——每个正在解析的闭包收集自己的捕获项
    capture_stack: Vec<Vec<CaptureDraft>>,
    /// B3-R7/R13（GAP-03 FnMut）：每个正在解析的闭包体里被写（赋值/复合赋值/`&mut`/可变内建第一参/
    /// `&mut self` 方法调用）的外层名字
    capture_mut_stack: Vec<HashSet<String>>,
    /// B3-R13：程序内**只**声明为 `&mut self` 的方法名（方法调用自动判写用；混名不在内）
    mut_only_methods: HashSet<String>,
    /// GL-04b：固有 impl 关联函数名 `(类型标签, 方法名)` 预扫描——函数体先于 impl 解析，
    /// `Enum::assoc(..)` 的判定需要提前知道名字（避免把未知变体误判为关联函数）。
    inherent_assoc_names: HashSet<(String, String)>,
    /// B3-R13：当前函数可见局部提示（名 → 可写/引用；闭包预扫描判方法调用用；函数入口清空、闭包体结束恢复）
    local_hints: HashMap<String, LocalHint>,
    /// D65：impl 方法先攒在这里；FnId 要等"闭包个数"确定后再分配（闭包排在前面）
    impl_fn_buf: Vec<HirFn>,
    /// GL-11h R11：`#[link]` 显式库名（去重、保序）。
    link_libs: Vec<String>,
}

/// 核心属性（规划 §7.4）。**未知属性必须报错**——
/// `#[repr(C)]` 拼错成 `#[repr(Cc)]` 若被静默忽略，就是静默错值。
const KNOWN_ATTRS: &[&str] = &[
    "repr",
    "abi_versioned",
    "entry",
    "interrupt",
    "naked",
    "domain",
    "link_section",
    "link",
    "no_mangle",
    "no_alloc",
    "alloc",
    "opaque",
    "internal",
    "override",
    "unsafe",
    "panic_handler",
    "global_allocator",
    "used",
    "inline",
    "cold",
    "blocking",
    "must_use",
    "deprecated",
    "cfg",
    "derive",
    "driver",
    "task",
    "fault_handler",
    "test",
];

/// **认得出但还没实现**的属性。
///
/// 这些名字在规划里存在，但 codegen / MIR 里没有对应语义。
/// 静默接受就是「语义层接受、代码生成忽略」——规划属 P0（静默错值），
/// 所以必须显式报 `E-ATTR-UNSUPPORTED`，等实现了再移出这个表。
const UNSUPPORTED_ATTRS: &[&str] = &[
    "repr",
    "packed",
    "align",
    "alloc",
    "opaque",
    "derive",
    "cfg",
    "driver",
    "task",
    "fault_handler",
];

/// 2027-01-02 GL-11a：长度位置 const fn 调用的局部参数/`let` 线性替换（返回表达式内联）。
fn subst_len_locals(e: &ast::Expr, locals: &HashMap<String, ast::Expr>) -> ast::Expr {
    use ast::Expr as E;
    match e {
        E::Path(n, _) => locals.get(n).cloned().unwrap_or_else(|| e.clone()),
        E::Paren(inner) => E::Paren(Box::new(subst_len_locals(inner, locals))),
        E::Unary { op, expr, span } => E::Unary {
            op: *op,
            expr: Box::new(subst_len_locals(expr, locals)),
            span: *span,
        },
        E::Cast { expr, ty, span } => E::Cast {
            expr: Box::new(subst_len_locals(expr, locals)),
            ty: ty.clone(),
            span: *span,
        },
        E::Binary { op, lhs, rhs, span } => E::Binary {
            op: *op,
            lhs: Box::new(subst_len_locals(lhs, locals)),
            rhs: Box::new(subst_len_locals(rhs, locals)),
            span: *span,
        },
        E::Call { callee, args, span } => E::Call {
            callee: callee.clone(),
            args: args.iter().map(|a| subst_len_locals(a, locals)).collect(),
            span: *span,
        },
        E::Field { base, name, span } => E::Field {
            base: Box::new(subst_len_locals(base, locals)),
            name: name.clone(),
            span: *span,
        },
        E::Index { base, index, span } => E::Index {
            base: Box::new(subst_len_locals(base, locals)),
            index: Box::new(subst_len_locals(index, locals)),
            span: *span,
        },
        E::Match {
            scrutinee,
            arms,
            span,
        } => E::Match {
            scrutinee: Box::new(subst_len_locals(scrutinee, locals)),
            arms: arms
                .iter()
                .map(|a| ast::MatchArm {
                    pat: a.pat.clone(),
                    guard: a.guard.as_ref().map(|g| subst_len_locals(g, locals)),
                    body: subst_len_locals(&a.body, locals),
                    span: a.span,
                })
                .collect(),
            span: *span,
        },
        E::ArrayLit { elems, span } => E::ArrayLit {
            elems: elems.iter().map(|x| subst_len_locals(x, locals)).collect(),
            span: *span,
        },
        E::Tuple { elems, span } => E::Tuple {
            elems: elems.iter().map(|x| subst_len_locals(x, locals)).collect(),
            span: *span,
        },
        E::Repeat { value, count, span } => E::Repeat {
            value: Box::new(subst_len_locals(value, locals)),
            count: Box::new(subst_len_locals(count, locals)),
            span: *span,
        },
        E::Slice {
            base,
            start,
            end,
            span,
        } => E::Slice {
            base: Box::new(subst_len_locals(base, locals)),
            start: start
                .as_ref()
                .map(|x| Box::new(subst_len_locals(x, locals))),
            end: end.as_ref().map(|x| Box::new(subst_len_locals(x, locals))),
            span: *span,
        },
        _ => e.clone(),
    }
}

impl Resolver<'_> {
    /// GL-04e：span 所属包下标（未登记的文件按 0 = 入口包；仅在包检查启用时用于跨包判定）。
    fn pkg_of(&self, span: Span) -> u32 {
        self.packages.file_pkg.get(&span.file).copied().unwrap_or(0)
    }

    /// GL-04e：包下标 → 诊断用包名（缺省 `#下标`）。
    fn pkg_name(&self, pkg: u32) -> String {
        self.packages
            .pkg_names
            .get(pkg as usize)
            .cloned()
            .unwrap_or_else(|| format!("#{pkg}"))
    }

    /// GL-04e：跨包 `#[internal]` 强制。`name` 是 `#[internal]` 顶层项且属包 ≠ 引用点所在包 →
    /// 在**引用点 span** 报 `E-ITEM-INTERNAL`。包检查未启用（空 `PackageCtx`）或同包 → 不报。
    fn check_internal(&mut self, name: &str, span: Span, kind: InternalKind) {
        if !self.packages.is_enabled() {
            return;
        }
        let owner_of = |this: &Self, key: &str| {
            match kind {
                InternalKind::Fn => this.internal_fns.get(key),
                InternalKind::Const => this.internal_consts.get(key),
                InternalKind::Static => this.internal_statics.get(key),
                InternalKind::Type => this.internal_types.get(key),
            }
            .copied()
        };
        // GL-04e S3：泛型实例名在解析期可能带单态化后缀（`liba_gen$i64` / `LibAGen$i64`）；按 `$` 前的
        // 源码项名回查 `#[internal]` 记录，诊断也点源码名（不把 mangling 后缀暴露给用户）。
        let mut owner = owner_of(self, name);
        if owner.is_none() {
            if let Some((base, _)) = name.split_once('$') {
                owner = owner_of(self, base);
            }
        }
        let Some(owner) = owner else {
            return;
        };
        // 诊断点名源码项名（去掉单态化 `$<实参>` 后缀，如 `liba_gen$i64` → `liba_gen`）。
        let display = match name.split_once('$') {
            Some((base, _)) => base,
            None => name,
        };
        let from = self.pkg_of(span);
        if owner == from {
            return;
        }
        let owner_name = self.pkg_name(owner);
        let from_name = self.pkg_name(from);
        self.diags.push(
            Diagnostic::error(
                codes::ITEM_INTERNAL,
                span,
                format!(
                    "`{display}` 是包 `{owner_name}` 的 `#[internal]` {}，不能从包 `{from_name}` 访问",
                    kind.label()
                ),
            )
            .with_help(
                "去掉 `#[internal]` 把它公开，或把使用者放进同一个包；`#[internal]` 只保证包内可见",
            ),
        );
    }

    /// GL-04e：`#[internal]` 不支持写在 impl 块 / impl 方法上 → 显式 `E-ATTR-UNSUPPORTED`
    /// （v1 只强制顶层项；不能让用户以为方法级 internal 生效）。
    fn reject_impl_internal(&mut self, imp: &ast::ImplDecl) {
        if let Some(a) = imp.attrs.iter().find(|a| a.name == "internal") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    a.span,
                    "`#[internal]` 只对顶层 `fn`/`const`/`static`/`struct`/`enum` 生效（v1）；impl 块级可见性未实现",
                )
                .with_help("去掉 `#[internal]`；impl 块/方法的跨包可见性不在 GL-04e v1 范围，不能静默当成生效"),
            );
        }
        for m in &imp.methods {
            if let Some(a) = m.attrs.iter().find(|a| a.name == "internal") {
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_UNSUPPORTED,
                        a.span,
                        format!(
                            "`#[internal]` 只对顶层项生效（v1）；方法 `{}` 的可见性未实现",
                            m.name
                        ),
                    )
                    .with_help(
                        "去掉 `#[internal]`；方法级/关联函数级可见性不在 GL-04e v1 范围，不能静默当成生效",
                    ),
                );
            }
        }
    }

    /// 校验属性名；返回是否存在 `#[internal]`。
    /// 属性校验。`allow_repr_c` 决定 `#[repr(C)]` 是否合法
    /// （规划 D24：struct/enum 上显式写 `repr(C)` 等于默认布局，应当允许）。
    fn check_attrs(&mut self, attrs: &[ast::Attr], allow_repr_c: bool, allow_align: bool) -> bool {
        let mut internal = false;
        for attr in attrs {
            if attr.name == "internal" {
                internal = true;
            }
            if !KNOWN_ATTRS.contains(&attr.name.as_str()) {
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_UNKNOWN,
                        attr.span,
                        format!("未知属性 `#[{}]`", attr.name),
                    )
                    .with_help("属性拼错会被静默忽略，所以这里必须报错；检查规划 §7.4 的属性表"),
                );
                continue;
            }

            // `#[repr(...)]` 单独处理（D24）：`repr(C)` 与默认布局一致 → 允许；
            // D57：`repr(packed)` 在 struct 上允许（字段无填充、对齐 1）。
            if attr.name == "repr" {
                let is_c = matches!(attr.args.as_slice(), [one] if one.name == "C");
                let is_packed = matches!(attr.args.as_slice(), [one] if one.name == "packed");
                if is_c && allow_repr_c {
                    continue;
                }
                if is_packed && allow_repr_c {
                    continue;
                }
                if allow_align && matches!(attr.args.as_slice(), [one] if one.name == "align") {
                    continue;
                }
                if is_c || is_packed {
                    self.diags.push(
                        Diagnostic::error(
                            codes::ATTR_UNSUPPORTED,
                            attr.span,
                            "`#[repr(C)]`/`#[repr(packed)]` 只能写在 struct/enum 上",
                        )
                        .with_help("static 请用 `#[repr(align(N))]`"),
                    );
                } else {
                    self.diags.push(
                        Diagnostic::error(
                            codes::ATTR_UNSUPPORTED,
                            attr.span,
                            "只支持 `#[repr(C)]` / `#[repr(packed)]` / `#[repr(align(N))]`",
                        )
                        .with_help("Man 的默认布局就是 C 布局；packed 用于寄存器/DMA 结构"),
                    );
                }
                continue;
            }

            if allow_repr_c
                && matches!(
                    attr.name.as_str(),
                    "inline"
                        | "cold"
                        | "blocking"
                        | "no_mangle"
                        | "entry"
                        | "naked"
                        | "panic_handler"
                        | "interrupt"
                        | "link_section"
                        | "link"
                        | "deprecated"
                        | "must_use"
                        | "test"
                )
            {
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_UNSUPPORTED,
                        attr.span,
                        format!("`#[{}]` 只能写在函数上", attr.name),
                    )
                    .with_help("把这行属性移到函数上，或删掉"),
                );
                continue;
            }

            if UNSUPPORTED_ATTRS.contains(&attr.name.as_str()) {
                // 认得出、但还没实现：**必须报错**，不能静默忽略
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_UNSUPPORTED,
                        attr.span,
                        format!("属性 `#[{}]` 还没实现", attr.name),
                    )
                    .with_help("接受但不生效等于静默错值；实现前请去掉它，或用别的写法等效实现"),
                );
            }
        }
        internal
    }

    /// `static` 上的 `#[repr(align(N))]` —— v1 只支持这一种 repr 形式。
    ///
    /// 为什么要这个：IDT 声明成 `[u8; 4096]`，它的**自然对齐只有 1**。
    /// 规划要求「IDT 至少 16 字节对齐」，没有显式对齐就只能碰运气
    /// （前面恰好没有小全局才对齐）。
    ///
    /// 参数不合法时已经报错并返回 None：继续按自然对齐走，
    /// 避免一个属性错误再引发一串链接/runtime 错误。
    fn repr_align(&mut self, attrs: &[ast::Attr], on: &str) -> Option<u64> {
        let mut best: Option<u64> = None;
        for attr in attrs.iter().filter(|a| a.name == "repr") {
            let one = match attr.args.as_slice() {
                [arg] => arg,
                _ => {
                    self.diags.push(
                        Diagnostic::error(
                            codes::ATTR_UNSUPPORTED,
                            attr.span,
                            format!("`{on}` 上只支持 `#[repr(align(N))]`"),
                        )
                        .with_help(
                            "`repr(C)`/`repr(packed)` 是给 struct 的；v1 的 static 只有对齐需求",
                        ),
                    );
                    continue;
                }
            };
            if one.name != "align" {
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_UNSUPPORTED,
                        attr.span,
                        format!("`{on}` 上只支持 `#[repr(align(N))]`"),
                    )
                    .with_help(
                        "`repr(C)`/`repr(packed)` 是给 struct 的；v1 的 static 只有对齐需求",
                    ),
                );
                continue;
            }
            let parsed = one.value.as_deref().and_then(|v| v.parse::<u64>().ok());
            let Some(n) = parsed else {
                self.diags.push(Diagnostic::error(
                    codes::ATTR_VALUE,
                    one.span,
                    "`repr(align(N))` 的 N 必须是整数",
                ));
                continue;
            };
            if n == 0 || n > 4096 || !n.is_power_of_two() {
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_VALUE,
                        one.span,
                        format!("对齐 `{n}` 不合法：必须是 1..=4096 之间的 2 的幂"),
                    )
                    .with_help("常用值：16（IDT / 页表项）、64（缓存行）"),
                );
                continue;
            }
            best = Some(best.map_or(n, |b: u64| b.max(n)));
        }
        best
    }

    /// GL-04e：在任何类型/字段填充前先登记顶层 `#[internal]` 项。
    ///
    /// 数组长度、重复次数与位域宽度在字段填充（第 0.5 遍）就会求值；若等到第一遍
    /// 登记 const/类型时才写 `internal_*`，这些常量表达式里的跨包引用会漏报
    /// `E-ITEM-INTERNAL`。这里只记录声明元数据，不代替后续的属性校验与重复声明检查。
    fn record_internal_decls(&mut self, items: &[ast::Item]) {
        for item in items {
            match item {
                Item::Fn(f) if f.attrs.iter().any(|a| a.name == "internal") => {
                    let pkg = self.pkg_of(f.span);
                    self.internal_fns.entry(f.name.clone()).or_insert(pkg);
                }
                Item::Const(c) if c.name != "_" && c.attrs.iter().any(|a| a.name == "internal") => {
                    let pkg = self.pkg_of(c.span);
                    self.internal_consts.entry(c.name.clone()).or_insert(pkg);
                }
                Item::Static {
                    name, attrs, span, ..
                } if attrs.iter().any(|a| a.name == "internal") => {
                    let pkg = self.pkg_of(*span);
                    self.internal_statics.entry(name.clone()).or_insert(pkg);
                }
                Item::Struct(s) if s.attrs.iter().any(|a| a.name == "internal") => {
                    let pkg = self.pkg_of(s.span);
                    self.internal_types.entry(s.name.clone()).or_insert(pkg);
                }
                Item::Enum(e) if e.attrs.iter().any(|a| a.name == "internal") => {
                    let pkg = self.pkg_of(e.span);
                    self.internal_types.entry(e.name.clone()).or_insert(pkg);
                }
                _ => {}
            }
        }
    }

    fn run(&mut self, program: &ast::Program) {
        self.record_internal_decls(&program.items);
        // GL-11a R3：**先收集顶层 const 声明**（名字 → 声明类型 + 初值 AST），供数组长度/重复次数解析。
        // 必须早于第 0 遍的 struct 字段布局（`struct S { a: [u8; LEN] }` 需要 LEN 的值）。
        for item in &program.items {
            if let Item::Const(c) = item {
                // GL-11a 主线 R7（2026-12-19）：`const _` 是匿名常量（编译期断言），不进入名字表。
                if c.name != "_" {
                    self.const_asts
                        .entry(c.name.clone())
                        .or_insert_with(|| (c.ty.clone(), c.value.clone()));
                }
            }
        }
        // 2027-01-02 GL-11a：收集非泛型 const fn（数组长度/重复次数里的 const fn 调用）。
        for item in &program.items {
            if let Item::Fn(f) = item {
                if f.is_const && !f.is_decl && f.type_params.is_empty() && f.receiver.is_none() {
                    self.const_fn_asts
                        .entry(f.name.clone())
                        .or_insert_with(|| f.clone());
                }
            }
        }
        // 第 0 遍：**只占名字**，不解析字段。这样 `struct Node { next: *mut Node }`
        // 和"函数签名引用后面才声明的类型"都能查到 TyId。
        for item in &program.items {
            match item {
                Item::Struct(s) => self.predeclare_struct_decl(s),
                Item::Enum(e) => self.predeclare_enum_decl(e),
                _ => {}
            }
        }
        // GL-11a 主线 R13（2026-12-19，修复 277 交主线缺口①）：trait 名要在**填字段/枚举 payload 之前**
        // 登记——`struct H { op: &dyn Op }`、`enum E { A(&dyn Op) }` 的字段/payload 类型解析
        // 需要查 `trait_ids` + 对象安全检查（lower_type 的 Dyn 分支）；此前 resolve_traits 在
        // 填字段之后才调用，导致字段/payload 里的 `&dyn Trait` 报 E-TYPE-UNKNOWN（形参/局部正常）。
        self.resolve_traits(&program.items);
        // 第 0.5 遍：填字段（此时所有类型名都已存在，可以自引用）。
        for item in &program.items {
            match item {
                Item::Struct(s) => self.fill_struct_decl(s),
                Item::Enum(e) => self.fill_enum_decl(e),
                _ => {}
            }
        }
        // 字段可能先引用"还没填"的类型（A 含 B，B 在 A 后面）；反复重算到稳定。
        self.recompute_nominal_layouts();
        // 按值递归（A 含 B、B 含 A，中间没有指针）必须拒绝：否则布局会静默为 0。
        self.detect_value_cycles();

        // 第一遍：登记函数与常量（支持前向引用）
        // 注意：id 必须用**遍历下标**，不能用 `hir.fns.len()`——
        // 这一遍只是登记，`hir.fns` 还是空的，取 len 会让所有函数都是 0 号。
        let mut fn_index: u32 = 0;
        let mut const_index: u32 = 0;
        for item in &program.items {
            match item {
                Item::Fn(f) => {
                    let id = FnId(fn_index);
                    fn_index += 1;
                    if self.fns.contains_key(&f.name) {
                        self.diags.push(
                            Diagnostic::error(
                                codes::DUPLICATE_ITEM,
                                f.span,
                                format!("函数 `{}` 重复定义", f.name),
                            )
                            .with_help("同一个文件里不能有两个同名函数"),
                        );
                    } else {
                        self.fns.insert(f.name.clone(), id);
                        // GL-04e：记录 `#[internal]` 顶层函数的属包（跨包引用时在引用点报 E-ITEM-INTERNAL）。
                        if f.attrs.iter().any(|a| a.name == "internal") {
                            self.internal_fns
                                .insert(f.name.clone(), self.pkg_of(f.span));
                        }
                        if let Some(attr) = f.attrs.iter().find(|a| a.name == "deprecated") {
                            let reason = attr.args.first().map(|a| a.name.clone());
                            self.deprecated_fns.insert(id, reason);
                        }
                        if f.attrs.iter().any(|a| a.name == "must_use") {
                            self.must_use_fns.insert(id);
                        }
                    }
                }
                Item::Const(c) => {
                    let id = ConstId(const_index);
                    const_index += 1;
                    if c.name == "_" {
                        // GL-11a 主线 R7（2026-12-19）：匿名常量（`const _: () = assert(cond)`）
                        // 不进名字表、允许重复；HirConst 仍保留，lower 会校验它的初值（断言）。
                    } else if self.consts.contains_key(&c.name) {
                        self.diags.push(Diagnostic::error(
                            codes::DUPLICATE_ITEM,
                            c.span,
                            format!("常量 `{}` 重复定义", c.name),
                        ));
                    } else {
                        self.consts.insert(c.name.clone(), id);
                        // GL-04e：记录 `#[internal]` 顶层常量的属包。
                        if c.attrs.iter().any(|a| a.name == "internal") {
                            self.internal_consts
                                .insert(c.name.clone(), self.pkg_of(c.span));
                        }
                    }
                }
                _ => {}
            }
        }

        // L9b：闭包匿名函数的 FnId 从"顶层函数个数"开始分配
        self.closure_base = fn_index;
        self.hir.closure_start = fn_index as usize;

        // D67：trait 签名已在解析函数体（以及填字段）之前登记（见 run 开头 R13 注释）。
        // （原位置在填字段之后 → 字段/payload 的 `&dyn Trait` 找不到 trait；R13 已前移。）

        // 第二遍：解析 use（库索引）+ 函数体 + 常量值
        for item in &program.items {
            if let Item::Use(u) = item {
                self.resolve_use(u);
            }
        }

        // static 先于函数处理：函数体里要能查到全局。
        // B3-R3（GL-11a/GAP-28）：两遍处理——先登记所有 static 的名字/类型（让初值能前向引用后面的
        // static：`static mut P: *mut i64 = B` / `static mut B: i64 = 7`），再按源码顺序解析初值。
        let mut pending_statics: Vec<PendingStatic> = Vec::new();
        let global_allocator_count = program
            .items
            .iter()
            .filter(|it| {
                matches!(
                    it,
                    Item::Static { attrs, .. }
                        if attrs.iter().any(|a| a.name == "global_allocator")
                )
            })
            .count();
        for item in &program.items {
            if let Item::Static {
                name,
                ty,
                init,
                mutable,
                attrs,
                span,
            } = item
            {
                // 属性校验 + `#[used]`（见测试 I-05：之前 attrs 解析完就被丢掉）
                // `#[repr(...)]` 在 static 上有独立含义（`repr(align(N))`），
                // 所以先摘出来单独校验，剩下的再走通用属性表。
                let align = self.repr_align(attrs, "static");
                let rest: Vec<ast::Attr> =
                    attrs.iter().filter(|a| a.name != "repr").cloned().collect();
                let internal = self.check_attrs(&rest, false, false);
                for attr in &rest {
                    if matches!(
                        attr.name.as_str(),
                        "inline" | "cold" | "deprecated" | "must_use" | "test" | "link"
                    ) {
                        self.diags.push(
                            Diagnostic::error(
                                codes::ATTR_UNSUPPORTED,
                                attr.span,
                                format!("`#[{}]` 只能写在函数上", attr.name),
                            )
                            .with_help("static 没有函数属性；删掉它"),
                        );
                    }
                    if attr.name == "abi_versioned" {
                        self.diags.push(
                            Diagnostic::error(
                                codes::ATTR_UNSUPPORTED,
                                attr.span,
                                "`#[abi_versioned]` 只能写在 struct 上",
                            )
                            .with_help("static 不是结构体；把属性移到 `#[repr(C)]` 的结构体定义上"),
                        );
                    }
                }
                let is_global_allocator = attrs.iter().any(|a| a.name == "global_allocator");
                if let Some(attr) = attrs.iter().find(|a| a.name == "global_allocator") {
                    if !attr.args.is_empty() {
                        self.diags.push(
                            Diagnostic::error(
                                codes::ATTR_VALUE,
                                attr.span,
                                "`#[global_allocator]` 不接受参数；写 `#[global_allocator]` 即可",
                            )
                            .with_help("把分配器对象放在 static 上，属性本身不传库名或模板参数"),
                        );
                    }
                    if *mutable {
                        self.diags.push(
                            Diagnostic::error(
                                codes::ATTR_VALUE,
                                attr.span,
                                "`#[global_allocator]` 只能标在不可变 `static` 上（分配器内部可变性须用原子/锁）",
                            )
                            .with_help("改成 `static A: MyAlloc = ...`；分配器状态用 `&self` + 原子或内部锁"),
                        );
                    }
                    if global_allocator_count > 1 {
                        self.diags.push(
                            Diagnostic::error(
                                codes::ATTR_VALUE,
                                attr.span,
                                "全程序至多一个 `#[global_allocator]` static",
                            )
                            .with_help("删掉多余的全局分配器；分配器实例应在全程序唯一"),
                        );
                    }
                    if self.types.target().pointer_bits != 64 {
                        self.diags.push(
                            Diagnostic::error(
                                codes::ATTR_VALUE,
                                attr.span,
                                "`#[global_allocator]` v1 只支持 64 位目标（shim 头部的 usize 尺寸固定 8 字节）",
                            )
                            .with_help("64 位 host/裸机可用；32 位目标继续用 `#[no_mangle] extern \"C\" fn malloc/free` 注入"),
                        );
                    }
                }
                let used = attrs.iter().any(|a| a.name == "used");
                let section = attrs
                    .iter()
                    .find(|a| a.name == "link_section")
                    .and_then(|a| a.args.first())
                    .map(|a| a.name.clone());
                if let Some(s) = &section {
                    if s.is_empty()
                        || s.contains('\0')
                        || s.contains('\n')
                        || s.contains('"')
                        || s.contains('\\')
                    {
                        self.diags.push(
                            Diagnostic::error(
                                codes::ATTR_VALUE,
                                attrs
                                    .iter()
                                    .find(|a| a.name == "link_section")
                                    .map(|a| a.span)
                                    .unwrap_or_else(|| Span::empty(0)),
                                "`#[link_section(...)]` 的 section 名不合法",
                            )
                            .with_help("传一个非空、无 NUL/换行的字符串，例如 `.data`"),
                        );
                    }
                }
                let t = self.lower_type(ty, init.span());
                // 23 章 SYN-2/SYN-3（第 153 轮）：令牌不能放在 `static`/`static mut` 里。
                // 令牌必须绑定函数作用域（`critical_section_enter()` 产生、离开作用域 Drop 恢复 IF）；
                // `static mut` 的零初始化/伪造令牌 = 永久关中断或绕过 `Shared<T>` 的令牌门控。
                if self.types.contains_critical_section(t) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            *span,
                            format!(
                                "`static {name}` 含 `CriticalSection` 令牌：令牌不能放在 static 里（必须是函数局部，由 `critical_section_enter()` 产生并在作用域结束时 Drop）"
                            ),
                        )
                        .with_help(
                            "把令牌留在使用它的函数作用域内；跨上下文共享状态用 `AtomicU32/U64` 或 `Shared<T>` + 局部令牌",
                        ),
                    );
                }
                // 22 章 GAP-07（第 157 轮）：能力不能放在 `static`/`static mut` 里。
                // 能力的构造点只有 `cap_from_mmio`（unsafe）与参数；static 初值无法构造能力，
                // `static mut C: Cap<Mmio<u32>> = 0` 就是零初始化伪造能力。
                if self.types.contains_cap(t) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            *span,
                            format!(
                                "`static {name}` 含 `Cap` 能力：能力不能放在 static 里（无法构造，零初始化 = 伪造能力）"
                            ),
                        )
                        .with_help(
                            "能力用函数参数传递，或在内核函数里 `unsafe { cap_from_mmio(addr) }` 铸出后留在局部；共享状态用 `AtomicU32/U64`/`Shared<T>`",
                        ),
                    );
                }
                // GAP-03 R-09 配套：`#[repr(align(N))]` 不能小于类型的自然对齐。
                // 否则 codegen 会发出弱对齐全局（例如 `AtomicU64` 标 `align 4`），
                // 原子访问/ABI 变成 UB——而 R-09 的"静态全局免运行时检查"正依赖它真的对齐。
                if let Some(a) = align {
                    let natural = self.types.layout_of(t).align;
                    if a < natural {
                        let span = attrs
                            .iter()
                            .find(|x| x.name == "repr")
                            .map(|x| x.span)
                            .unwrap_or_else(|| init.span());
                        self.diags.push(
                            Diagnostic::error(
                                codes::ATTR_VALUE,
                                span,
                                format!(
                                    "`#[repr(align({a}))]` 不能小于类型的自然对齐 {natural}；否则全局会被弱对齐（原子访问/ABI 会 UB）"
                                ),
                            )
                            .with_help(format!(
                                "删掉 `#[repr(align(..))]`，或写一个 ≥ {natural} 的 2 的幂"
                            )),
                        );
                    }
                }
                // B2-R29：static 初值里允许取 `static mut` 的地址（重定位），读取值仍拒。
                // B3-R3：初值解析移到第二遍（见本循环后），此处只登记。
                // 23 章 SS-1 / §5.2（GL-04c 第 1 步）：不可变 `static` 会被**所有上下文共享**
                // （等价 `&'static T`），所以它的类型必须 `Sync`；否则就是默认不安全的共享。
                // `static mut` 不在这里强制（访问本就要 `unsafe` + 理由，ISR-7 另行检查），与 Rust 一致。
                if !*mutable && !self.types.data(t).is_sync(&self.types) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::STATIC_NOT_SYNC,
                            *span,
                            format!(
                                "`static {name}` 的类型不是 `Sync`：不可变 static 会被所有上下文共享"
                            ),
                        )
                        .with_help(
                            "用 Sync 类型（标量 / `AtomicU32`/`AtomicU64` / 只读聚合，字段也须 Sync）；或改成 `static mut` + 显式同步（`unsafe` + 理由）",
                        ),
                    );
                }
                let index = self.statics.len() as u32;
                self.statics.insert(name.clone(), (index, t, *mutable));
                // GL-04e：记录 `#[internal]` 顶层静态量的属包。
                if internal {
                    self.internal_statics
                        .insert(name.clone(), self.pkg_of(*span));
                }
                pending_statics.push(PendingStatic {
                    name: name.clone(),
                    ty: t,
                    mutable: *mutable,
                    used,
                    align,
                    section,
                    is_global_allocator,
                    init,
                    span: *span,
                });
            }
        }
        // 第二遍：所有 static 已登记 → 初值里的前向引用能解析；按源码顺序 push（index 对应 push 顺序）。
        for p in pending_statics {
            self.in_static_init = true;
            let e = self.resolve_expr(p.init);
            self.in_static_init = false;
            self.hir.statics.push(HirStatic {
                name: p.name,
                ty: p.ty,
                init: e,
                mutable: p.mutable,
                used: p.used,
                align: p.align,
                section: p.section,
                is_global_allocator: p.is_global_allocator,
                span: p.span,
            });
        }

        for item in &program.items {
            match item {
                Item::Fn(f) => self.resolve_fn(f),
                Item::Const(c) => self.resolve_const(c),
                Item::Use(_) | Item::Struct(_) | Item::Enum(_) | Item::Error => {}
                Item::Static { .. } => {}
                // D65：trait/impl 在 `resolve_traits`/`resolve_impls` 里单独处理（方法体等）
                Item::Trait(_) | Item::Impl(_) => {}
            }
        }

        // D65：trait 签名已在解析函数体之前登记（D67）；这里只解析 impl 方法体。
        self.resolve_impls(&program.items);

        // L9b：闭包匿名函数按发现顺序追加；FnId = closure_base + 序号。
        // D65：impl 方法排在闭包**之后**，FnId = (顶层函数数 + 闭包数) + 序号。
        let closures = std::mem::take(&mut self.closure_fns);
        let impl_base = self.hir.fns.len() + closures.len();
        for imp in &mut self.hir.impls {
            for m in &mut imp.methods {
                m.fn_id = FnId(impl_base as u32 + m.fn_id.0);
            }
        }
        for imp in &mut self.hir.inherent_impls {
            for m in &mut imp.methods {
                m.fn_id = FnId(impl_base as u32 + m.fn_id.0);
            }
        }
        for a in &mut self.hir.assoc_fns {
            a.fn_id = FnId(impl_base as u32 + a.fn_id.0);
        }
        self.hir.fns.extend(closures);
        let impl_fns = std::mem::take(&mut self.impl_fn_buf);
        self.hir.fns.extend(impl_fns);
    }

    /// D65：解析 `trait Name { fn ... }` 的方法签名。
    ///
    /// v1 限制：方法签名里不能出现 `Self`（trait 里的 `Self` 是"任意实现类型"，
    /// 需要泛型/对象语义；impl 里可以用，会在 impl 上下文展开成具体类型）。
    fn resolve_traits(&mut self, items: &[Item]) {
        for item in items {
            let Item::Trait(t) = item else { continue };
            // GL-04e：`#[internal]` 不支持写在 trait 上 → 显式拒绝（不静默当成生效）。
            if let Some(a) = t.attrs.iter().find(|a| a.name == "internal") {
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_UNSUPPORTED,
                        a.span,
                        "`#[internal]` 只对顶层 `fn`/`const`/`static`/`struct`/`enum` 生效（v1）；trait 的跨包可见性未实现",
                    )
                    .with_help("去掉 `#[internal]`（默认公开）；trait 级可见性不在 GL-04e v1 范围，不能静默当成生效"),
                );
            }
            if self.hir.traits.iter().any(|x| x.name == t.name) {
                self.diags.push(Diagnostic::error(
                    codes::DUPLICATE_ITEM,
                    t.span,
                    format!("trait `{}` 重复定义", t.name),
                ));
                continue;
            }
            // 2027-01-03 GL-11c R12：trait 签名里的 `Self` —— 先登记 trait 占位（idx），
            // 用 `TraitObject{idx}` 作为 Self 占位类型并映射 `type_names["Self"]`；impl 校验时
            // 再递归替换为具体 self_ty（见 `subst_self_in_type`）。含 Self 的签名不许做 dyn。
            let idx = self.hir.traits.len() as u32;
            self.hir.traits.push(HirTrait {
                name: t.name.clone(),
                methods: Vec::new(),
            });
            self.trait_ids.insert(t.name.clone(), idx);
            self.types.set_trait_name(idx, &t.name);
            let self_placeholder = self.types.trait_object(idx, &t.name);
            let prev_self = self.type_names.insert("Self".to_string(), self_placeholder);
            let mut methods = Vec::new();
            for m in &t.methods {
                let receiver = m.receiver.map(map_receiver);
                let mut params = Vec::new();
                for p in &m.params {
                    let ty = self.lower_type(&p.ty, p.span);
                    params.push(ty);
                }
                let ret = match &m.ret {
                    None => self.types.unit(),
                    Some(ty) => self.lower_type(ty, t.span),
                };
                methods.push(HirTraitMethod {
                    name: m.name.clone(),
                    is_unsafe: m.is_unsafe,
                    receiver,
                    params,
                    ret,
                });
            }
            self.hir.traits[idx as usize].methods = methods;
            match prev_self {
                Some(old) => {
                    self.type_names.insert("Self".to_string(), old);
                }
                None => {
                    self.type_names.remove("Self");
                }
            }
        }
    }

    /// 2027-01-03 GL-11c R12：trait 签名里的 `Self` 占位检测（`TraitObject{idx}`）——用于 dyn
    /// 对象安全：签名含 Self 的方法要求具体实现类型，不能做 trait object。
    fn ty_mentions_trait_object(&self, ty: TyId, trait_idx: u32, depth: u32) -> bool {
        if depth > 32 {
            return false;
        }
        match self.types.data(ty) {
            TyData::TraitObject { trait_id } => *trait_id == trait_idx,
            TyData::Ref { inner, .. }
            | TyData::Ptr { inner, .. }
            | TyData::Array { elem: inner, .. }
            | TyData::Slice(inner)
            | TyData::Vec(inner)
            | TyData::Box(inner)
            | TyData::UserPtr(inner)
            | TyData::UserSlice(inner)
            | TyData::Volatile(inner)
            | TyData::Mmio(inner)
            | TyData::Shared(inner)
            | TyData::SpinLock(inner)
            | TyData::Once(inner)
            | TyData::SpinGuard(inner)
            | TyData::Cap(inner) => self.ty_mentions_trait_object(*inner, trait_idx, depth + 1),
            TyData::Tuple(items) => items
                .iter()
                .any(|t| self.ty_mentions_trait_object(*t, trait_idx, depth + 1)),
            TyData::Fn { params, ret, .. } | TyData::DynFnObject { params, ret } => {
                params
                    .iter()
                    .any(|t| self.ty_mentions_trait_object(*t, trait_idx, depth + 1))
                    || self.ty_mentions_trait_object(*ret, trait_idx, depth + 1)
            }
            TyData::Closure { params, ret, env } => {
                params
                    .iter()
                    .any(|t| self.ty_mentions_trait_object(*t, trait_idx, depth + 1))
                    || self.ty_mentions_trait_object(*ret, trait_idx, depth + 1)
                    || self.ty_mentions_trait_object(*env, trait_idx, depth + 1)
            }
            TyData::HashMap { key, value } => {
                self.ty_mentions_trait_object(*key, trait_idx, depth + 1)
                    || self.ty_mentions_trait_object(*value, trait_idx, depth + 1)
            }
            _ => false,
        }
    }

    /// 2027-01-03 GL-11c R12：把 trait 签名中的 Self 占位（`TraitObject{trait_idx}`）递归替换为
    /// 具体 Self 类型（impl 校验用）。支持 &/&mut/*mut/*const/[T;N]/[T]/元组/Vec/Box/HashMap/
    /// UserPtr/UserSlice/Volatile/Mmio/Shared/SpinLock/Once/SpinGuard/Cap/函数指针/闭包/dyn Fn
    /// 内的 Self；Option/Result/用户泛型实例内的 Self 暂不替换（v1 边界）。
    fn subst_self_in_type(&mut self, ty: TyId, trait_idx: u32, self_ty: TyId) -> TyId {
        match self.types.data(ty).clone() {
            TyData::TraitObject { trait_id } if trait_id == trait_idx => self_ty,
            TyData::Ref { mutable, inner } => {
                let n = self.subst_self_in_type(inner, trait_idx, self_ty);
                self.types.reference(mutable, n)
            }
            TyData::Ptr { mutable, inner } => {
                let n = self.subst_self_in_type(inner, trait_idx, self_ty);
                self.types.ptr(mutable, n)
            }
            TyData::Array { elem, len } => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.array(n, len)
            }
            TyData::Slice(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.slice(n)
            }
            TyData::Tuple(items) => {
                let ns: Vec<TyId> = items
                    .iter()
                    .map(|t| self.subst_self_in_type(*t, trait_idx, self_ty))
                    .collect();
                self.types.tuple(ns)
            }
            TyData::Vec(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.vec_ty(n)
            }
            TyData::Box(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.box_ty(n)
            }
            TyData::HashMap { key, value } => {
                let k = self.subst_self_in_type(key, trait_idx, self_ty);
                let v = self.subst_self_in_type(value, trait_idx, self_ty);
                self.types.hashmap_ty(k, v)
            }
            TyData::UserPtr(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.user_ptr_ty(n)
            }
            TyData::UserSlice(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.user_slice_ty(n)
            }
            TyData::Volatile(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.volatile_ty(n)
            }
            TyData::Mmio(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.mmio_ty(n)
            }
            TyData::Shared(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.shared_ty(n)
            }
            TyData::SpinLock(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.spinlock_ty(n)
            }
            TyData::Once(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.once_ty(n)
            }
            TyData::SpinGuard(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.spinguard_ty(n)
            }
            TyData::Cap(elem) => {
                let n = self.subst_self_in_type(elem, trait_idx, self_ty);
                self.types.cap(n)
            }
            TyData::Fn {
                params,
                ret,
                is_unsafe,
            } => {
                let ps: Vec<TyId> = params
                    .iter()
                    .map(|t| self.subst_self_in_type(*t, trait_idx, self_ty))
                    .collect();
                let r = self.subst_self_in_type(ret, trait_idx, self_ty);
                if is_unsafe {
                    self.types.unsafe_fn_ty(ps, r)
                } else {
                    self.types.fn_ty(ps, r)
                }
            }
            TyData::Closure { params, ret, env } => {
                let ps: Vec<TyId> = params
                    .iter()
                    .map(|t| self.subst_self_in_type(*t, trait_idx, self_ty))
                    .collect();
                let r = self.subst_self_in_type(ret, trait_idx, self_ty);
                let e = self.subst_self_in_type(env, trait_idx, self_ty);
                self.types.closure(ps, r, e)
            }
            TyData::DynFnObject { params, ret } => {
                let ps: Vec<TyId> = params
                    .iter()
                    .map(|t| self.subst_self_in_type(*t, trait_idx, self_ty))
                    .collect();
                let r = self.subst_self_in_type(ret, trait_idx, self_ty);
                self.types.dyn_fn_object(ps, r)
            }
            _ => ty,
        }
    }

    /// D65：解析 `impl Trait for Ty { ... }`：注入接收者、校验 trait 方法齐全/签名一致。
    fn resolve_impls(&mut self, items: &[Item]) {
        for item in items {
            let Item::Impl(imp) = item else { continue };
            // GL-04e：`#[internal]` 写在 impl 块/方法上 → 显式拒绝（v1 只强制顶层项）。
            self.reject_impl_internal(imp);
            let Some(trait_name) = &imp.trait_name else {
                self.resolve_inherent_impl(imp);
                continue;
            };
            // 2027-01-02 GL-04a（D68-R8）：`Drop` 是内建特殊 trait（不要求用户声明）。
            if trait_name == "Drop" && !self.hir.traits.iter().any(|t| t.name == "Drop") {
                let unit = self.types.unit();
                self.hir.traits.push(HirTrait {
                    name: "Drop".to_string(),
                    methods: vec![HirTraitMethod {
                        name: "drop".to_string(),
                        is_unsafe: false,
                        receiver: Some(HirReceiver::RefMut),
                        params: Vec::new(),
                        ret: unit,
                    }],
                });
            }
            let Some(trait_idx) = self.hir.traits.iter().position(|t| &t.name == trait_name) else {
                self.diags.push(Diagnostic::error(
                    codes::UNDEFINED_NAME,
                    imp.span,
                    format!("找不到 trait `{trait_name}`"),
                ));
                continue;
            };
            if trait_name == "Drop" {
                let unit = self.types.unit();
                let ok = self.hir.traits[trait_idx].methods.len() == 1
                    && self.hir.traits[trait_idx].methods[0].name == "drop"
                    && self.hir.traits[trait_idx].methods[0].receiver == Some(HirReceiver::RefMut)
                    && self.hir.traits[trait_idx].methods[0].params.is_empty()
                    && self.hir.traits[trait_idx].methods[0].ret == unit;
                if !ok {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            imp.span,
                            "`Drop` 是特殊 trait：只支持 `fn drop(&mut self)`（无参数、无返回值），不支持其它方法或其它接收者（D68-R8）",
                        )
                        .with_help(
                            "写 `impl Drop for 类型 { fn drop(&mut self) { ... } }`；不要声明其它 Drop 方法/泛型方法",
                        ),
                    );
                    continue;
                }
            }
            let self_ty = self.lower_type(&imp.self_ty, imp.span);
            if trait_name == "Drop" {
                let is_aggregate = matches!(
                    self.types.data(self_ty),
                    l_types::TyData::Struct(_) | l_types::TyData::Enum(_)
                );
                if !is_aggregate {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            imp.span,
                            "`Drop` 只能为用户定义的结构体/枚举实现（D68-R8）；内建类型/标量/引用不支持自定义析构",
                        )
                        .with_help("为 `struct`/`enum` 写 `impl Drop for 类型 { ... }`"),
                    );
                    continue;
                }
                self.types.mark_user_drop(self_ty);
            }
            if self
                .hir
                .impls
                .iter()
                .any(|i| i.trait_name == *trait_name && i.self_ty == self_ty)
            {
                self.diags.push(Diagnostic::error(
                    codes::DUPLICATE_ITEM,
                    imp.span,
                    format!("`{trait_name}` 对同一个类型重复 impl"),
                ));
                continue;
            }
            // 暴露给该方法体的 `Self`（只在 impl 上下文有效）
            let prev_self = self.type_names.insert("Self".to_string(), self_ty);
            let trait_methods = self.hir.traits[trait_idx].methods.clone();
            let mut methods: Vec<HirImplMethod> = Vec::new();
            for m in &imp.methods {
                let Some(tm) = trait_methods.iter().find(|x| x.name == m.name) else {
                    self.diags.push(
                        Diagnostic::error(
                            codes::METHOD_NOT_FOUND,
                            m.span,
                            format!("trait `{trait_name}` 没有方法 `{}`", m.name),
                        )
                        .with_help("只实现 trait 里声明过的方法；拼写/名字要一致"),
                    );
                    continue;
                };
                let hir_recv = m.receiver.map(map_receiver);
                if hir_recv != tm.receiver {
                    let want = match tm.receiver {
                        None => "无接收者".to_string(),
                        Some(HirReceiver::Value) => "`self`".to_string(),
                        Some(HirReceiver::Ref) => "`&self`".to_string(),
                        Some(HirReceiver::RefMut) => "`&mut self`".to_string(),
                    };
                    self.diags.push(Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        m.span,
                        format!(
                            "方法 `{}` 的接收者与 trait 不一致（trait 写的是 {want}）",
                            m.name
                        ),
                    ));
                }
                if m.is_unsafe != tm.is_unsafe {
                    self.diags.push(Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        m.span,
                        format!(
                            "方法 `{}` 的 unsafe 标记与 trait 不一致（trait 写的是 {}）",
                            m.name,
                            if tm.is_unsafe { "`unsafe fn`" } else { "`fn`" }
                        ),
                    ));
                }
                let idx = self.impl_fn_buf.len();
                let hf = self.build_fn(m, hir_recv.map(|r| (r, self_ty)));
                let mut hf = hf;
                // 符号必须唯一：两个类型实现同名 trait 方法时不能都叫 `l.area`
                hf.name = format!(
                    "impl_{}_{}_{}",
                    trait_name,
                    impl_ty_label(&imp.self_ty),
                    m.name
                );
                let recv_ty = hf.params.first().map(|p| p.ty).unwrap_or(self_ty);
                let param_tys: Vec<TyId> = hf.params.iter().skip(1).map(|p| p.ty).collect();
                let ret_ty = hf.ret;
                // 2027-01-03 GL-11c R12：trait 签名里的 `Self` 占位在 impl 校验时替换为具体 self_ty。
                let want_params: Vec<TyId> = tm
                    .params
                    .iter()
                    .map(|t| self.subst_self_in_type(*t, trait_idx as u32, self_ty))
                    .collect();
                let want_ret = self.subst_self_in_type(tm.ret, trait_idx as u32, self_ty);
                if param_tys != want_params || ret_ty != want_ret {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            m.span,
                            format!(
                                "方法 `{}` 的签名与 trait 不一致（参数个数/类型或返回类型不同）",
                                m.name
                            ),
                        )
                        .with_help("impl 方法必须和 trait 声明逐参数、逐返回类型完全一致"),
                    );
                }
                if methods.iter().any(|x| x.name == m.name) {
                    self.diags.push(Diagnostic::error(
                        codes::DUPLICATE_ITEM,
                        m.span,
                        format!("impl 里方法 `{}` 重复实现", m.name),
                    ));
                    continue;
                }
                self.impl_fn_buf.push(hf);
                methods.push(HirImplMethod {
                    name: m.name.clone(),
                    fn_id: FnId(idx as u32),
                    receiver: hir_recv,
                    recv_ty,
                    params: param_tys,
                    ret: ret_ty,
                });
            }
            for tm in &trait_methods {
                if !methods.iter().any(|m| m.name == tm.name) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TRAIT_METHOD_MISSING,
                            imp.span,
                            format!("trait `{trait_name}` 要求的方法 `{}` 没有实现", tm.name),
                        )
                        .with_help("impl 里必须实现 trait 的所有无默认实现方法"),
                    );
                }
            }
            match prev_self {
                Some(old) => {
                    self.type_names.insert("Self".to_string(), old);
                }
                None => {
                    self.type_names.remove("Self");
                }
            }
            self.hir.impls.push(HirImpl {
                trait_name: trait_name.clone(),
                self_ty,
                methods,
            });
        }
    }

    /// D65 S4：解析固有 impl（`impl Ty { fn ... }`）。
    ///
    /// v1 只支持**带接收者**的方法（关联函数 `Ty::new()` 还没有调用语法）；
    /// 方法符号 = `inherent_<Ty>_<method>`，方法调用优先于 trait impl。
    fn resolve_inherent_impl(&mut self, imp: &ast::ImplDecl) {
        let self_ty = self.lower_type(&imp.self_ty, imp.span);
        let ty_label = impl_ty_label(&imp.self_ty);
        let prev_self = self.type_names.insert("Self".to_string(), self_ty);
        let mut methods: Vec<HirImplMethod> = Vec::new();
        for m in &imp.methods {
            // 同名冲突：方法 / 关联函数都算（同一类型里不能有两份同名项）
            let dup =
                methods.iter().any(|x| x.name == m.name)
                    || self.hir.inherent_impls.iter().any(|i| {
                        i.self_ty == self_ty && i.methods.iter().any(|x| x.name == m.name)
                    })
                    || self
                        .hir
                        .assoc_fns
                        .iter()
                        .any(|a| a.ty_name == ty_label && a.method == m.name);
            if dup {
                self.diags.push(Diagnostic::error(
                    codes::DUPLICATE_ITEM,
                    m.span,
                    format!("固有 impl 里 `{}` 重复定义", m.name),
                ));
                continue;
            }
            let idx = self.impl_fn_buf.len();
            let Some(hir_recv) = m.receiver.map(map_receiver) else {
                // D65 S5：关联函数（`impl Ty { fn new(...) -> Ty }`，用 `Ty::new(...)` 调用）
                let mut hf = self.build_fn(m, None);
                hf.name = format!("assoc_{ty_label}_{}", m.name);
                let params: Vec<TyId> = hf.params.iter().map(|p| p.ty).collect();
                let ret_ty = hf.ret;
                let is_unsafe = hf.is_unsafe;
                self.impl_fn_buf.push(hf);
                self.hir.assoc_fns.push(HirAssocFn {
                    ty_name: ty_label.clone(),
                    method: m.name.clone(),
                    fn_id: FnId(idx as u32),
                    is_unsafe,
                    params,
                    ret: ret_ty,
                });
                continue;
            };
            let mut hf = self.build_fn(m, Some((hir_recv, self_ty)));
            hf.name = format!("inherent_{ty_label}_{}", m.name);
            let recv_ty = hf.params.first().map(|p| p.ty).unwrap_or(self_ty);
            let param_tys: Vec<TyId> = hf.params.iter().skip(1).map(|p| p.ty).collect();
            let ret_ty = hf.ret;
            self.impl_fn_buf.push(hf);
            methods.push(HirImplMethod {
                name: m.name.clone(),
                fn_id: FnId(idx as u32),
                receiver: Some(hir_recv),
                recv_ty,
                params: param_tys,
                ret: ret_ty,
            });
        }
        match prev_self {
            Some(old) => {
                self.type_names.insert("Self".to_string(), old);
            }
            None => {
                self.type_names.remove("Self");
            }
        }
        self.hir
            .inherent_impls
            .push(HirInherentImpl { self_ty, methods });
    }

    // ------------------------------------------------------------------
    // use / 库
    // ------------------------------------------------------------------

    fn resolve_use(&mut self, u: &ast::UseDecl) {
        // GL-08 G8-5a：`use std[::...]` 能力门——目标没有 OS（`has_os=false`：freestanding/裸机、
        // wasm32、thumbv8m、UEFI）时 `std` 不可用 → `E-PLATFORM-STD-UNAVAILABLE`（24 章 §4.7 R-24.7-d）。
        // host 目标不在此报错：`std` 尚未实现，仍走既有 `E-LIB-NOT-FOUND`（不假称 `std` 已可用）。
        let region_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "alloc").unwrap_or(false)
            && u.path.last().map(|s| is_region_member(s)).unwrap_or(false);
        let layout_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "alloc").unwrap_or(false)
            && u.path
                .last()
                .map(|s| {
                    matches!(
                        s.as_str(),
                        "Layout" | "GlobalAlloc" | "Allocator" | "AllocError"
                    ) || is_layout_runtime_member(s)
                })
                .unwrap_or(false);
        let unicode_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "str").unwrap_or(false)
            && u.path
                .last()
                .map(|s| is_unicode_runtime_member(s))
                .unwrap_or(false);
        let cell_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "cell").unwrap_or(false)
            && u.path
                .last()
                .map(|s| matches!(s.as_str(), "Cell" | "RefCell"))
                .unwrap_or(false);
        let mem_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "mem").unwrap_or(false)
            && u.path
                .last()
                .map(|s| {
                    matches!(
                        s.as_str(),
                        "ManuallyDrop" | "forget" | "MaybeUninit" | "zeroed"
                    )
                })
                .unwrap_or(false);
        let ordering_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "sync").unwrap_or(false)
            && u.path.last().map(|s| s == "Ordering").unwrap_or(false);
        let pool_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "alloc").unwrap_or(false)
            && u.path.last().map(|s| is_pool_member(s)).unwrap_or(false)
            && self.types.target().pointer_bits == 64;
        let ffi_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "ffi").unwrap_or(false)
            && u.path
                .last()
                .map(|s| is_ffi_runtime_member(s) || is_ffi_type_name(s))
                .unwrap_or(false);
        // 2027-01-03 GL-11c R13：`std::rc::Rc` 引用计数（v1 仅 64 位目标；计数常量按 64 位）。
        let rc_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "rc").unwrap_or(false)
            && u.path
                .last()
                .map(|s| matches!(s.as_str(), "Rc" | "RcWeak"))
                .unwrap_or(false)
            && self.types.target().pointer_bits == 64;
        // 2027-01-03 GL-11c R13：`std::sync::Arc` 跨线程引用计数（v1 仅 64 位目标）。
        let arc_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "sync").unwrap_or(false)
            && u.path
                .last()
                .map(|s| matches!(s.as_str(), "Arc" | "ArcWeak"))
                .unwrap_or(false)
            && self.types.target().pointer_bits == 64;
        // 2027-01-03 GL-11c R12：`std::clone::Clone` 显式深拷贝（v1 仅 host）。
        let clone_import = u.path.first().map(|s| s == "std").unwrap_or(false)
            && u.path.get(1).map(|s| s == "clone").unwrap_or(false)
            && u.path.last().map(|s| s == "Clone").unwrap_or(false)
            && self.platform.has_os;
        if u.path.first().map(|s| s == "std").unwrap_or(false)
            && !self.platform.std_available()
            && !region_import
            && !layout_import
            && !unicode_import
            && !pool_import
            && !ffi_import
            && !cell_import
            && !mem_import
            && !ordering_import
            && !rc_import
            && !arc_import
            && !clone_import
        {
            self.diags.push(
                Diagnostic::error(
                    codes::PLATFORM_STD_UNAVAILABLE,
                    u.span,
                    "`use std` 不可用：当前目标没有 OS（`has_os = false`；freestanding/裸机或固件目标）",
                )
                .with_help("去掉 `use std`；裸机/固件目标只用 core 层能力（24 章 §4.7/§5.2）"),
            );
            return;
        }
        // GL-08（2027-01-02）：host 上 `use std` 裸形式 = 启用内建 std 命名空间（无需额外登记；
        // `std::` 路径始终可写，是否可用由各 API 的能力门/未接入诊断决定）。
        if u.path.len() == 1 && u.path[0] == "std" {
            return;
        }
        // GL-08（2027-01-02）：`use std::<module>::<name>` —— 先匹配 core/alloc 内建 std 导出
        // （与 2 段路径别名同一映射表）；host std 成员再查 std_runtime_export（fs/process/env/
        // time/io 的部分 v1 API 已接入，thread 等仍按能力门/未接入诊断处理）。
        if u.path.first().map(|s| s == "std").unwrap_or(false) && u.path.len() >= 3 {
            let module = u.path[1].clone();
            let member = u.path.last().cloned().unwrap_or_default();
            let full = ["std".to_string(), module.clone(), member.clone()];
            if builtin_path_alias(&full).is_some() {
                self.std_imports
                    .insert(member, (module, u.path.last().cloned().unwrap_or_default()));
                return;
            }
            // GL-08（2027-01-02）v1 过渡：`File`/`Path` 是内建类型名（File = i64 句柄、
            // Path = str 别名）；允许 `use std::fs::File` / `use std::path::Path` 导入
            // （类型名本身在类型位置按内建解析，不受平台能力门约束）。
            if (module == "fs" && member == "File")
                || (module == "path" && member == "Path")
                || (module == "fs" && member == "Path")
                || (module == "fs" && member == "OpenMode")
                || (module == "alloc" && member == "Region")
                || (module == "alloc" && member == "AllocError")
                || (module == "alloc" && member == "Pool")
                || (module == "alloc" && member == "Slot")
                || (module == "alloc" && member == "Layout")
                || (module == "alloc" && member == "GlobalAlloc")
                || (module == "alloc" && member == "Allocator")
                || (module == "thread" && member == "Thread")
                || (module == "sync" && member == "Mutex")
                || (module == "sync" && member == "Condvar")
                || (module == "sync" && member == "MutexGuard")
                || (module == "sync" && member == "Ordering")
                || (module == "event" && member == "EventLoop")
                || (module == "ffi" && is_ffi_type_name(member.as_str()))
                || (module == "io" && (member == "Error" || member == "ErrorKind"))
                || (module == "io" && (member == "Stdout" || member == "Stderr"))
                || (module == "io" && (member == "Stdin" || member == "IoError"))
                || (module == "io" && member == "Write")
                || (module == "io" && member == "BufWriter")
                || (module == "cell" && matches!(member.as_str(), "Cell" | "RefCell"))
                || (module == "mem"
                    && matches!(
                        member.as_str(),
                        "ManuallyDrop" | "forget" | "MaybeUninit" | "zeroed"
                    ))
                || (module == "rc"
                    && matches!(member.as_str(), "Rc" | "RcWeak")
                    && self.types.target().pointer_bits == 64)
                || (module == "sync"
                    && matches!(member.as_str(), "Arc" | "ArcWeak")
                    && self.types.target().pointer_bits == 64)
                || (module == "clone" && member == "Clone" && self.platform.has_os)
            {
                return;
            }
            if let Some((code, reason)) = self.std_module_cap_gate(&module, &member) {
                self.diags.push(
                    Diagnostic::error(
                        code,
                        u.span,
                        format!("`use std::{module}::{member}` 不可用：{reason}（GL-08 平台能力门）"),
                    )
                    .with_help("按 24 章 §4.7/§5.2 的目标能力矩阵选择可用 API；或改用不依赖该能力的 core 层"),
                );
                return;
            }
            // GL-08（2027-01-02）：host std 运行时首切片（64 位有 OS 目标）——`use std::env::var` 等
            // 登记裸名导入；调用点映射到 `Callee::Lib{lib:"std", name:"模块.函数"}`（codegen libc helper）。
            if self.std_runtime_export_ok(&module, &member).is_some() {
                self.std_imports
                    .insert(member, (module, u.path.last().cloned().unwrap_or_default()));
                return;
            }
        }
        if u.path.len() < 2 {
            self.diags.push(
                Diagnostic::error(codes::BAD_USE_PATH, u.span, "`use` 需要 `库::名字`")
                    .with_help("例如 `use math::PI`"),
            );
            return;
        }

        let lib = &u.path[0];
        let name = &u.path[1];

        // P0-22：`use lib::name` 两件东西都可能是——**函数**或常量。
        // 以前这里只查 `has_const`，于是 `use uart::put`（函数）永远报
        // `E-LIB-NOT-FOUND`，`.mans` 的库调用实际不可用。
        if !self.libs.has_fn(lib, name) && !self.libs.has_const(lib, name) {
            let known = self.libs.libs();
            let hint = if known.is_empty() {
                "当前没有可用的库（根目录的 .mans 才会被索引）".to_string()
            } else {
                format!("已知的库：{}", known.join("、"))
            };
            self.diags.push(
                Diagnostic::error(
                    codes::LIB_NOT_FOUND,
                    u.span,
                    format!("找不到 `{lib}::{name}`"),
                )
                .with_help(hint),
            );
            return;
        }

        // GL-04e：`use dep::hidden` 导入的是跨包 `#[internal]` 项 → 导入点即报 E-ITEM-INTERNAL。
        self.check_internal(name, u.span, InternalKind::Fn);
        self.check_internal(name, u.span, InternalKind::Const);

        self.imported
            .insert(name.clone(), (lib.clone(), name.clone()));
    }

    // ------------------------------------------------------------------
    // 类型
    // ------------------------------------------------------------------

    /// `ast::Type` → `TyId`。
    /// L8c G2：prelude 泛型类型实例化。同一 `(名字, 实参)` → 同一 TyId（类型同一性）。
    fn lower_generic_type(&mut self, name: &str, args: &[ast::Type], span: Span) -> TyId {
        let want = match name {
            "Result" => 2usize,
            "Option" => 1,
            "Vec" => 1,
            "Box" => 1,
            "HashMap" => 2,
            "UserPtr" => 1,
            "UserSlice" => 1,
            "Volatile" => 1,
            "Mmio" => 1,
            "Shared" => 1,
            "SpinLock" => 1,
            "Once" => 1,
            "AtomicPtr" => 1,
            _ => {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        span,
                        format!("泛型类型 `{name}<...>` 还没实现（L8c 目前只有 Result/Option）"),
                    )
                    .with_help("用户自定义泛型尚未落地；先使用内建 `Result`/`Option`"),
                );
                return self.types.never();
            }
        };
        let lowered: Vec<TyId> = args.iter().map(|a| self.lower_type(a, span)).collect();
        if lowered.len() != want {
            self.diags.push(
                Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    span,
                    format!(
                        "`{name}` 需要 {want} 个类型实参，这里给了 {}",
                        lowered.len()
                    ),
                )
                .with_help("写法：`Result<T, E>` / `Option<T>`"),
            );
            return self.types.never();
        }
        if name == "Vec" {
            return self.types.vec_ty(lowered[0]);
        }
        // 2027-01-03 GL-11c R13：`AtomicPtr<T>` 按目标指针位宽映射到同宽原子存储
        // （类型层与 AtomicUsize/同宽 AtomicU* 同一；T 在指针原子操作调用点校验）。
        if name == "AtomicPtr" {
            let bits = self.types.target().pointer_bits;
            return self.types.atomic(bits);
        }
        // GL-11c R25：`Box<T>`（堆上单值）
        if name == "Box" {
            return self.types.box_ty(lowered[0]);
        }
        // GL-11c R36：`HashMap<K, V>`（第一刀仅 i64 键值；检查器对非 i64 报 E-UNSUPPORTED）
        if name == "HashMap" {
            return self.types.hashmap_ty(lowered[0], lowered[1]);
        }
        // GAP-07 R27：`UserPtr<T>` / `UserSlice<T>`（用户地址句柄；不可直接解引用/索引）
        if name == "UserPtr" {
            return self.types.user_ptr_ty(lowered[0]);
        }
        if name == "UserSlice" {
            return self.types.user_slice_ty(lowered[0]);
        }
        // D57：Volatile<T> / Mmio<T>（布局透明包装）；含位域 T 允许**整字** volatile 读/写
        // （OQ-U-05：不提供 volatile 位域级 RMW；RMW 由调用方显式 volatile_read → 改值 → volatile_write）。
        if name == "Volatile" || name == "Mmio" {
            return if name == "Volatile" {
                self.types.volatile_ty(lowered[0])
            } else {
                self.types.mmio_ty(lowered[0])
            };
        }
        // 23 章 SYN-3（第 152 轮）：`Shared<T>`（布局透明；只能凭 CS 令牌访问）
        if name == "Shared" {
            return self.types.shared_ty(lowered[0]);
        }
        // GL-04c M1（task-147）：`SpinLock<T>`/`Once<T>`（隐藏布局；T 白名单；Sync）
        if name == "SpinLock" || name == "Once" {
            // GL-04c M1 §4.1：T 必须 Shared R16 纯数据白名单 ∧ Copy ∧ Send（不得只看 Send+Copy）。
            let t_ty = lowered[0];
            let (is_copy, is_send) = {
                let d = self.types.data(t_ty);
                (d.is_copy(&self.types), d.is_send(&self.types))
            };
            if !(is_copy && is_send && crate::check::shared_value_ok(&self.types, t_ty, 0)) {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        span,
                        format!(
                            "`{name}<T>` 的 T 必须是 Shared R16 纯数据白名单 ∧ Copy ∧ Send；`{}` 不允许",
                            crate::check::display_type(&self.types, t_ty)
                        ),
                    )
                    .with_help("M1 仅允许标量/纯数据聚合/纯数据枚举；引用/String/Vec/Atomic/函数指针/裸指针等 → M2"),
                );
                return self.types.never();
            }
            return if name == "SpinLock" {
                self.types.spinlock_ty(t_ty)
            } else {
                self.types.once_ty(t_ty)
            };
        }
        let key = (name.to_string(), lowered.clone());
        if let Some(t) = self.generic_cache.get(&key) {
            return *t;
        }
        let shown = format!(
            "{}<{}>",
            name,
            lowered
                .iter()
                .map(|t| crate::check::display_type(&self.types, *t))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let ty = match name {
            "Result" => self.types.define_enum(
                shown,
                vec![
                    ("Ok".to_string(), vec![lowered[0]]),
                    ("Err".to_string(), vec![lowered[1]]),
                ],
            ),
            _ => self.types.define_enum(
                shown,
                vec![
                    ("Some".to_string(), vec![lowered[0]]),
                    ("None".to_string(), vec![]),
                ],
            ),
        };
        self.generic_cache.insert(key, ty);
        ty
    }
    /// L5-format D 阶段 B：`format_into` 的返回类型 `Result<usize, usize>`
    /// （`Err(需要字节数)`）。走 `generic_cache`，与用户写的 `Result<usize, usize>`
    /// 是**同一个 TyId**（类型同一性）；显示名与 `lower_generic_type` 一致（`usize` 显示成 `u64`）。
    fn prelude_result_usize_ty(&mut self) -> TyId {
        let usize_ty = self.types.usize();
        let key = ("Result".to_string(), vec![usize_ty, usize_ty]);
        if let Some(t) = self.generic_cache.get(&key) {
            return *t;
        }
        let ty = self.types.define_enum(
            "Result<u64, u64>".to_string(),
            vec![
                ("Ok".to_string(), vec![usize_ty]),
                ("Err".to_string(), vec![usize_ty]),
            ],
        );
        self.generic_cache.insert(key, ty);
        ty
    }
    fn lower_type(&mut self, ty: &ast::Type, span: Span) -> TyId {
        match ty {
            ast::Type::Never => self.types.never(),
            ast::Type::Scalar(s) => self.lower_scalar(*s),
            ast::Type::Ref { mutable, inner } => {
                // L8：`&[T]` 是切片的**唯一合法使用位置**（参数/借用）；
                // 裸 `[T]`（按值）仍由 `Slice` 分支报 E-UNSUPPORTED。
                if let ast::Type::Slice { elem } = inner.as_ref() {
                    let elem_ty = self.lower_type(elem, span);
                    let slice_ty = self.types.slice(elem_ty);
                    return self.types.reference(*mutable, slice_ty);
                }
                let inner = self.lower_type(inner, span);
                self.types.reference(*mutable, inner)
            }
            ast::Type::Ptr { mutable, inner } => {
                let inner = self.lower_type(inner, span);
                self.types.ptr(*mutable, inner)
            }
            ast::Type::Array { elem, len } => {
                let elem = self.lower_type(elem, span);
                // GL-11a R3/R4：`[T; N]` 的 N 是常量表达式（R3 顶层 const 名；R4 任意常量表达式）。
                let n = self
                    .resolve_const_len_expr(len, span, "数组长度")
                    .unwrap_or(0);
                self.types.array(elem, n)
            }
            ast::Type::Cap(inner) => {
                let inner = self.lower_type(inner, span);
                // OQ-U-05：`Cap<Mmio<T>>` 的 T 可含位域——按整字能力 volatile 读/写（不提供位域级 RMW）。
                self.types.cap(inner)
            }
            ast::Type::Tuple(items) => {
                if items.is_empty() {
                    self.types.unit()
                } else {
                    let lowered: Vec<TyId> =
                        items.iter().map(|t| self.lower_type(t, span)).collect();
                    self.types.tuple(lowered)
                }
            }
            // D67：`dyn Trait` —— 先查 trait + 对象安全，再显式拒绝语义（S2b 接通）。
            ast::Type::Dyn { trait_name, .. } => {
                if trait_name == "Drop" {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            span,
                            "`dyn Drop` 不支持：Drop 类型不能做 trait object（D68-R8）",
                        )
                        .with_help("Drop 只由 `drop(v)`/作用域末自动调用，不做动态分派"),
                    );
                    return self.types.never();
                }
                let Some(&idx) = self.trait_ids.get(trait_name) else {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNKNOWN_TYPE,
                            span,
                            format!("找不到 trait `{trait_name}`（`dyn Trait` 要先声明该 trait）"),
                        )
                        .with_help("先写 `trait TraitName { ... }`，再用 `&dyn TraitName`"),
                    );
                    return self.types.never();
                };
                // 对象安全：所有方法必须带 `&self`/`&mut self` 接收者；签名不再含 `Self`
                // （2027-01-03 GL-11c R12：Self 占位要求具体实现类型，不能进 vtable）。
                let methods = self.hir.traits[idx as usize].methods.clone();
                let bad: Vec<String> = methods
                    .iter()
                    .filter(|m| {
                        !matches!(
                            m.receiver,
                            Some(HirReceiver::Ref) | Some(HirReceiver::RefMut)
                        )
                    })
                    .map(|m| m.name.clone())
                    .collect();
                let bad_self: Vec<String> = methods
                    .iter()
                    .filter(|m| {
                        m.params
                            .iter()
                            .any(|t| self.ty_mentions_trait_object(*t, idx, 0))
                            || self.ty_mentions_trait_object(m.ret, idx, 0)
                    })
                    .map(|m| m.name.clone())
                    .collect();
                if !bad.is_empty() {
                    self.diags.push(
                        Diagnostic::error(
                            codes::DYN_NOT_OBJECT_SAFE,
                            span,
                            format!(
                                "trait `{trait_name}` 不是对象安全的：方法 {} 没有 `&self`/`&mut self` 接收者",
                                bad.join("、")
                            ),
                        )
                        .with_help(
                            "能被 `dyn` 用的 trait，所有方法都必须带 `&self`/`&mut self` 接收者\
                            （v1 不支持按值接收者/关联函数进 vtable）",
                        ),
                    );
                }
                if !bad_self.is_empty() {
                    self.diags.push(
                        Diagnostic::error(
                            codes::DYN_NOT_OBJECT_SAFE,
                            span,
                            format!(
                                "trait `{trait_name}` 不是对象安全的：方法 {} 的签名含 `Self`",
                                bad_self.join("、")
                            ),
                        )
                        .with_help(
                            "含 `Self` 的方法要求具体实现类型（结果大小/类型随实现变化），不能做 `dyn Trait`；改用泛型 `T: Trait`",
                        ),
                    );
                }
                if !bad.is_empty() || !bad_self.is_empty() {
                    return self.types.never();
                }
                self.types.trait_object(idx, trait_name)
            }
            // D67 S3c：`dyn Fn(A) -> R` 可调用 trait object（类型 + thunk/vtable 语义已接通）
            ast::Type::DynFn { params, ret } => {
                let param_tys: Vec<TyId> =
                    params.iter().map(|p| self.lower_type(p, span)).collect();
                let ret_ty = self.lower_type(ret, span);
                self.types.dyn_fn_object(param_tys, ret_ty)
            }
            ast::Type::Named(name) => {
                let known = self.type_names.get(name).copied();
                if known.is_some() {
                    // GL-04e：跨包显式引用 `#[internal]` 类型 → E-ITEM-INTERNAL。
                    self.check_internal(name, span, InternalKind::Type);
                }
                if let Some(id) = known {
                    id
                } else if name == "CriticalSection" {
                    // 23 章 SYN-2/SYN-3（第 153 轮）：令牌类型可命名（`&CriticalSection` 参数/返回、
                    // 结构体字段），但**只能由 `critical_section_enter()` 产生**；
                    // 未初始化的 `let cs: CriticalSection` 由 checker 拒绝（防伪造令牌）。
                    self.types.critical_section()
                } else if name == "c_char" {
                    // GL-11h R11（2027-01-02）：C ABI 基础类型别名。
                    self.types.i8()
                } else if name == "c_schar" {
                    self.types.i8()
                } else if name == "c_uchar" {
                    self.types.u8()
                } else if name == "c_int" {
                    self.types.i32()
                } else if name == "c_uint" {
                    self.types.u32()
                } else if name == "c_long" {
                    // Windows x64 (LLP64) = i32；LP64 = i64（Target.long_bits）。
                    if self.types.target().long_bits == 32 {
                        self.types.i32()
                    } else {
                        self.types.i64()
                    }
                } else if name == "c_ulong" {
                    if self.types.target().long_bits == 32 {
                        self.types.u32()
                    } else {
                        self.types.u64()
                    }
                } else if name == "c_longlong" {
                    self.types.i64()
                } else if name == "c_ulonglong" {
                    self.types.u64()
                } else if name == "c_float" {
                    self.types.f32()
                } else if name == "c_double" {
                    self.types.f64()
                } else if name == "c_void" {
                    self.types.unit()
                } else if name == "size_t" {
                    self.types.usize()
                } else if name == "ssize_t" {
                    self.types.isize()
                } else if name == "intptr_t" {
                    self.types.isize()
                } else if name == "uintptr_t" {
                    self.types.usize()
                } else if name == "AtomicUsize" {
                    // 2027-01-03 GL-11c R13：`AtomicUsize` 按目标指针位宽映射到同宽原子整数。
                    let bits = self.types.target().pointer_bits;
                    self.types.atomic(bits)
                } else if name == "File" {
                    // GL-08/GL-11i（2027-01-02）：`File` 是带 RAII 的文件句柄（内部 `{ handle: i64 }`，
                    // 0 = 已关闭；非 Copy，作用域退出自动关闭）。文件 API 以 `&mut File` 使用。
                    file_ty_for(&mut self.types)
                } else if name == "Path" {
                    // GL-08（2027-01-02）v1 过渡：`Path` 暂等于 `str`（`&Path` = `&str`），
                    // 平台原生 Path/OsStr 表示仍待续。
                    self.types.str_ty()
                } else if name == "Stdout" || name == "Stderr" {
                    // GL-08（2027-01-02）v1 过渡：stdout/stderr 句柄与 `File` 同为 i64
                    // （底层 C `FILE*`）；trait `io::Write` 与独立句柄类型仍待续。
                    self.types.i64()
                } else if name == "Stdin" {
                    // GL-11c（2027-01-02）v1 过渡：stdin 句柄同 i64 `FILE*`。
                    self.types.i64()
                } else if name == "IoError" {
                    // GL-11c（2027-01-02）v1 过渡：`IoError` 是 OS errno 码（i64）；完整
                    // `io::Error` 结构/`Result` 错误面仍待续。
                    self.types.i64()
                } else if name == "OpenMode" {
                    // GL-08（2027-01-02）：`std::fs::OpenMode` 最小集（Read/Write/Append/ReadWrite）；
                    // v1 供双参数 `std::fs::open(path, mode)` 使用。
                    open_mode_ty_for(&mut self.types)
                } else if name == "Region" {
                    // GL-08/GL-11c（2027-01-02）：`std::alloc::Region`（固定预算 bump 分配器）。
                    region_ty_for(&mut self.types)
                } else if name == "AllocError" {
                    // GL-11c R8（2027-01-02）：`std::alloc::AllocError`（零尺寸错误类型）。
                    alloc_error_ty_for(&mut self.types)
                } else if name == "Layout" {
                    // GL-11c R12（2027-01-02）：`std::alloc::Layout { size, align }`。
                    layout_ty_for(&mut self.types)
                } else if name == "Pool" {
                    // GL-11c R8（2027-01-02）：`std::alloc::Pool`（固定槽内存池，64 位）。
                    pool_ty_for(&mut self.types)
                } else if name == "Thread" {
                    // GL-11c R9（2027-01-02）：host 线程句柄 v1（i64 不透明句柄）。
                    self.types.i64()
                } else if name == "Mutex" {
                    // GL-11c R9（2027-01-02）：host 互斥量句柄 v1（i64 不透明句柄）。
                    self.types.i64()
                } else if name == "Condvar" {
                    // GL-11c R9（2027-01-02）：host 条件变量句柄 v1（i64 不透明句柄）。
                    self.types.i64()
                } else if name == "MutexGuard" {
                    // GL-11c R13（2027-01-02）：host 互斥量 RAII 守卫（{handle:i64}，drop 解锁）。
                    mutex_guard_ty_for(&mut self.types)
                } else if name == "EventLoop" {
                    // GL-11c R10（2027-01-02）：host 事件循环句柄 v1（i64 不透明句柄）。
                    self.types.i64()
                } else if name == "ErrorKind" {
                    // GL-08（2027-01-02）：`std::io::ErrorKind`（稳定无堆错误类别）。
                    error_kind_ty_for(&mut self.types)
                } else if name == "AbiError" {
                    // GL-11h R11（2027-01-02）：`std::ffi::AbiError`（版本化 ABI 接收错误）。
                    abi_error_ty_for(&mut self.types)
                } else if name == "Error" {
                    // GL-08（2027-01-02）：`std::io::Error = {kind, code}`（无堆、可比较）。
                    io_error_ty_for(&mut self.types)
                } else {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNKNOWN_TYPE,
                            span,
                            format!("还没有类型 `{name}`"),
                        )
                        .with_help(
                            if name == "Result" || name == "Option" {
                                "这是内建泛型类型，必须写实参：`Result<i64, i64>` / `Option<u8>`"
                            } else {
                                "先定义 `struct 名字 { ... }` 或 `enum 名字 { ... }`"
                            },
                        ),
                    );
                    self.types.never()
                }
            }
            // L8：`[T]` 语法已识别，但语义/codegen（C3）尚未落地。
            // **显式报错**，不是静默接受（否则会变成"语义接受、codegen 拒绝"的 P0）。
            // L8b：原子整数内建类型（parser 已把 `AtomicU32`/`AtomicU64` 认成这个节点）
            ast::Type::Atomic { bits } => self.types.atomic(*bits),
            ast::Type::Str => self.types.str_ty(),
            ast::Type::String => self.types.string_ty(),
            ast::Type::Fn {
                params,
                ret,
                is_unsafe,
            } => {
                let params: Vec<TyId> = params.iter().map(|t| self.lower_type(t, span)).collect();
                let ret = self.lower_type(ret, span);
                if *is_unsafe {
                    self.types.unsafe_fn_ty(params, ret)
                } else {
                    self.types.fn_ty(params, ret)
                }
            }
            // L8c G2：prelude 泛型实例化（Result/Option）；其它泛型仍显式拒绝
            ast::Type::Generic { name, args } => self.lower_generic_type(name, args, span),
            ast::Type::Slice { elem } => {
                let inner = self.lower_type(elem, span);
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        span,
                        "切片类型 `[T]` 暂不可用（L8 C3 落地）；现在请用数组 `[T; N]`",
                    )
                    .with_help("`&[T]` 参数切片要等 L8 C3；数组 `[T; N]` 已可用"),
                );
                self.types.slice(inner)
            }
            ast::Type::Const(_) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        span,
                        "const 实参只允许出现在泛型实参位置（`Name<...>` / `f::<...>`）",
                    )
                    .with_help("检查是否把整数/const 表达式写在了普通类型位置；const 泛型参数用 `const N: usize`"),
                );
                self.types.never()
            }
            ast::Type::Error => self.types.never(),
        }
    }

    // ======================================================================
    // GL-11a R3/R4：数组长度 / `[v; N]` 重复次数的常量表达式解析
    //
    // 设计约束（08 §5.7.3 第 3 步「先支持顶层 const 名，再做常量表达式」）：
    // - R3：长度位置接受「整数字面量」或「顶层 const 名」；R4：接受任意常量表达式（`[u8; N + 1]`、`[u8; 1 << 4]`）。
    // - const 初值按与 l-mir 常量求值器**同一套**整数语义求值（共享 `l_types::const_eval`）：
    //   整数字面量、常量引用链、一元 `-`/`!`、整数 `+ - * / % & | ^ << >>`、`as`（整数/bool/char→整数）。
    //   比较/逻辑/浮点/调用等留 R4；溢出/除零/移位越界/负长度都在编译期报错。
    // - 必须早于 struct 布局：`run()` 开头已收集 `const_asts`，支持前向引用与字段里的 `[u8; LEN]`。
    // ======================================================================

    /// 检查长度表达式里引用的 `const` 名是否都已声明（未定义 → `E-RESOLVE-UNDEFINED`）。
    /// 不进入函数调用/聚合等“非常量”表达式的内部（让后续推断报 `E-UNSUPPORTED`，不误报未定义）。
    fn check_len_names(&mut self, expr: &ast::Expr, span: Span, what: &str) -> bool {
        fn walk(
            e: &ast::Expr,
            const_asts: &HashMap<String, (ast::Type, ast::Expr)>,
            missing: &mut Vec<String>,
            found: &mut Vec<(String, Span)>,
        ) {
            use ast::Expr as E;
            match e {
                E::Paren(inner) | E::Unary { expr: inner, .. } | E::Cast { expr: inner, .. } => {
                    walk(inner, const_asts, missing, found)
                }
                E::Binary { lhs, rhs, .. } => {
                    walk(lhs, const_asts, missing, found);
                    walk(rhs, const_asts, missing, found);
                }
                E::Path(name, s) => {
                    if const_asts.contains_key(name) {
                        // GL-04e：记录常量引用（含跨包 `#[internal]` 判定）。
                        found.push((name.clone(), *s));
                    } else if !missing.iter().any(|m| m == name) {
                        missing.push(name.clone());
                    }
                }
                // GL-11a：长度表达式里的 `const` 元组字段 `T.N`——base 里的 `T` 仍按常量引用检查；
                // 字段存在性/类型由 `infer_len_expr_ty`/`eval_len_value` 报错。
                E::Field { base, .. } => walk(base, const_asts, missing, found),
                // GL-11a：`const` 数组下标 `A[1]`——base 的常量与下标表达式里的常量都要检查；
                // 下标类型/越界/负值由 `infer_len_expr_ty`/`eval_len_value` 报错。
                E::Index { base, index, .. } => {
                    walk(base, const_asts, missing, found);
                    walk(index, const_asts, missing, found);
                }
                // 2027-01-02 GL-11a：const fn 调用的实参里也检查 const 名；callee 由类型/值阶段查。
                E::Call { args, .. } => {
                    for a in args {
                        walk(a, const_asts, missing, found);
                    }
                }
                // 2027-01-02 GL-11a：`match` 表达式里的常量名同样检查（scrutinee/guard/arm body）。
                E::Match {
                    scrutinee, arms, ..
                } => {
                    walk(scrutinee, const_asts, missing, found);
                    for arm in arms {
                        if let Some(g) = &arm.guard {
                            walk(g, const_asts, missing, found);
                        }
                        walk(&arm.body, const_asts, missing, found);
                    }
                }
                _ => {}
            }
        }
        let mut missing = Vec::new();
        let mut found = Vec::new();
        walk(expr, &self.const_asts, &mut missing, &mut found);
        for (name, s) in &found {
            // GL-04e：数组长度/重复次数/位域宽度等常量表达式里跨包引用 `#[internal]` 常量 → E-ITEM-INTERNAL。
            self.check_internal(name, *s, InternalKind::Const);
        }
        let mut ok = true;
        for name in missing {
            ok = false;
            self.diags.push(
                Diagnostic::error(codes::UNDEFINED_NAME, span, format!("找不到名字 `{name}`"))
                    .with_help(format!(
                        "{what}只能引用顶层 `const` 名（R4 支持常量表达式，如 `N + 1`）；先声明 `const {name}: usize = ...`"
                    )),
            );
        }
        ok
    }

    /// GL-11a 主线 R9（2026-12-19）：长度上下文里的布局内建辅助。
    ///
    /// R3/R4 的长度在 resolve 期求值（早于 `recompute_nominal_layouts`）。这里按需先把目标
    /// （以及按值包含的 struct/enum）字段填好、刷新布局，再取值：
    /// - 前向引用可用（`struct Fwd { d: [u8; size_of::<After>()] }` 写在 `struct After` 之前）；
    /// - 自引用/互相依赖（正在填的类型出现在按其长度里）→ 报错，绝不返回错的 0 布局；
    /// - 值来源仍只走 `layout_of`/`field_by_name`（与 R8 一致）。
    fn nominal_name(&self, ty: TyId) -> Option<String> {
        self.type_names
            .iter()
            .find(|(_, &t)| t == ty)
            .map(|(name, _)| name.clone())
    }

    /// 确保 `ty` 及其按值包含的名义类型都已填字段、布局已刷新；循环/未填完返回 false。
    fn ensure_nominal_ready(&mut self, ty: TyId) -> bool {
        let mut stack = vec![ty];
        let mut seen: HashSet<TyId> = HashSet::new();
        // GL-11a R10：内建泛型实例（`Option<T>`/`Result<T,E>`）不在 `type_names` 里（不是用户名义类型），
        // 但它们的布局是实例化时缓存的——必须和用户名义类型一起 refresh，否则 `size_of::<Option<After>>()`
        // 在结构体字段长度里会读到 After 未填/未刷新时的旧布局。
        let mut refresh_ids: Vec<TyId> = Vec::new();
        while let Some(t) = stack.pop() {
            if !seen.insert(t) {
                continue;
            }
            match self.types.data(t).clone() {
                TyData::Array { elem, .. } => stack.push(elem),
                TyData::Tuple(items) => stack.extend(items),
                TyData::Volatile(inner) | TyData::Mmio(inner) | TyData::Shared(inner) => {
                    stack.push(inner)
                }
                TyData::Closure { env, .. } => stack.push(env),
                TyData::Struct(id) => {
                    match self.nominal_name(t) {
                        Some(name) => {
                            if self.filling_types.contains(&name) {
                                return false; // 自引用/环：布局尚未稳定
                            }
                            if !self.filled_types.contains(&name) {
                                let Some(ast) = self.struct_asts.get(&name).cloned() else {
                                    return false;
                                };
                                self.fill_struct_decl(&ast);
                            }
                        }
                        None => refresh_ids.push(t),
                    }
                    if let Some(def) = self.types.struct_def(id) {
                        for f in &def.fields {
                            stack.push(f.ty);
                        }
                    }
                }
                TyData::Enum(id) => {
                    match self.nominal_name(t) {
                        Some(name) => {
                            if self.filling_types.contains(&name) {
                                return false;
                            }
                            if !self.filled_types.contains(&name) {
                                let Some(ast) = self.enum_asts.get(&name).cloned() else {
                                    return false;
                                };
                                self.fill_enum_decl(&ast);
                            }
                        }
                        // 内建泛型枚举实例（Option/Result）：无用户声明 AST；字段即类型实参，重算实例布局即可。
                        None => refresh_ids.push(t),
                    }
                    if let Some(def) = self.types.enum_def(id) {
                        for v in &def.variants {
                            for f in &v.fields {
                                stack.push(*f);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // 已填完的名义类型 + 访问到的内建泛型实例，反复刷新布局到稳定（正在填的排除）。
        let ids: Vec<TyId> = self
            .type_names
            .iter()
            .filter(|(n, _)| self.filled_types.contains(*n) && !self.filling_types.contains(*n))
            .map(|(_, &t)| t)
            .collect();
        for _ in 0..=ids.len() + refresh_ids.len() + 1 {
            let mut changed = false;
            for id in &ids {
                changed |= self.types.refresh_nominal(*id);
            }
            for id in &refresh_ids {
                changed |= self.types.refresh_nominal(*id);
            }
            if !changed {
                break;
            }
        }
        true
    }

    /// 在长度上下文求值布局内建（R9）：`size_of::<T>()`/`align_of::<T>()`/`offset_of(T, field)`。
    fn layout_in_len_value(
        &mut self,
        kind: ast::LayoutKind,
        ty: &ast::Type,
        field: &Option<String>,
        span: Span,
    ) -> Result<u64, String> {
        use ast::LayoutKind as K;
        let target = self.lower_type(ty, span);
        if !self.ensure_nominal_ready(target) {
            return Err(
                "布局内建在数组长度/长度上下文中无法确定：目标（或按值包含的类型）正在填充或循环依赖；先声明目标结构体，或把布局内建放到函数/常量初值里".to_string(),
            );
        }
        match kind {
            K::SizeOf | K::AlignOf => {
                if matches!(self.types.data(target), TyData::Format) {
                    return Err("`Format` 没有布局，不能用于 `size_of`/`align_of`".to_string());
                }
                let lay = self.types.layout_of(target);
                Ok(if matches!(kind, K::SizeOf) {
                    lay.size
                } else {
                    lay.align
                })
            }
            K::OffsetOf => {
                let Some(fname) = field.as_deref() else {
                    return Err("`offset_of` 缺少字段名".to_string());
                };
                if !matches!(
                    self.types.data(target),
                    TyData::Struct(_) | TyData::Tuple(_) | TyData::Array { .. }
                ) {
                    return Err(
                        "`offset_of` 的第一个参数必须是结构体、元组或固定数组类型".to_string()
                    );
                }
                // 2027-01-01 GL-11a：嵌套结构体字段路径 `outer.inner.x`——逐段累加字段偏移；2027-01-01 首参扩到元组
                // （直接元组用数字下标 `offset_of((i64, u8), 1)`；结构体内元组字段 `offset_of(W, t.1)` 同源）。
                let direct = !fname.contains('.');
                let mut cur = target;
                let mut total = 0u64;
                for seg in fname.split('.') {
                    let cur_is_tuple = matches!(self.types.data(cur), TyData::Tuple(_));
                    let cur_is_array = matches!(self.types.data(cur), TyData::Array { .. });
                    if !matches!(
                        self.types.data(cur),
                        TyData::Struct(_) | TyData::Tuple(_) | TyData::Array { .. }
                    ) {
                        return Err(format!(
                            "`offset_of` 字段路径 `{fname}` 的 `.{}` 基类型不是结构体/元组/固定数组（字段链才可求偏移）",
                            seg
                        ));
                    }
                    // OQ-U-05：位域没有独立字节偏移 → 显式拒绝（`size_of`/`align_of` 仍可反映布局）。
                    if self.types.bit_field_named(cur, seg).is_some() {
                        return Err(format!(
                            "位域 `{seg}` 没有独立字节偏移，不能用于 `offset_of`（`size_of`/`align_of` 可正常反映布局）"
                        ));
                    }
                    match self.types.offset_field_by_name(cur, seg) {
                        Some((_, off, next)) => {
                            total += off;
                            cur = next;
                        }
                        None => {
                            if cur_is_tuple {
                                let n = match self.types.data(cur) {
                                    TyData::Tuple(items) => items.len(),
                                    _ => 0,
                                };
                                return Err(format!(
                                    "元组没有字段 `{seg}`（`offset_of`；数字下标须小于 {n}）"
                                ));
                            }
                            if cur_is_array {
                                let n = match self.types.data(cur) {
                                    TyData::Array { len, .. } => *len,
                                    _ => 0,
                                };
                                return Err(format!(
                                    "数组没有下标 `{seg}`（`offset_of`；下标须小于 {n}）"
                                ));
                            }
                            return Err(if direct {
                                format!("结构体没有字段 `{seg}`（`offset_of`）")
                            } else {
                                format!("结构体没有字段 `{seg}`（`offset_of` 路径 `{fname}`）")
                            });
                        }
                    }
                }
                Ok(total)
            }
        }
    }

    /// 推断长度/次数表达式的类型（`Ok(None)` = 纯无后缀整数，由调用方按默认 i64 处理）。
    /// 与 checker 的差异（R4 记录）：长度上下文里无后缀整数默认按 **i64**（不是 i32）；
    /// 二元算术从另一侧已知的整数类型传播（`[u8; 1 + N]` 中 `1` 按 `N` 的类型）；混合类型报错。
    fn infer_len_expr_ty(&self, expr: &ast::Expr) -> Result<Option<LenTy>, LenExprErr> {
        use ast::Expr as E;
        match expr {
            E::Paren(inner) => self.infer_len_expr_ty(inner),
            // GL-11a R9：布局内建结果恒为 `usize`（长度上下文按 usize 走；值在 eval 时求）。
            E::Layout { .. } => Ok(Some(LenTy::Int {
                bits: self.types.target().pointer_bits,
                signed: false,
            })),
            E::Int { suffix, .. } => match suffix.as_deref() {
                None => Ok(None),
                Some(s) => match ScalarTy::from_keyword(s) {
                    Some(sc) => Ok(self.const_len_ty_of_decl(&ast::Type::Scalar(sc))),
                    None => Err(LenExprErr::Type(format!("未知整数后缀 `{s}`"))),
                },
            },
            E::Float { suffix, .. } => match suffix.as_deref() {
                None | Some("f64") => Ok(Some(LenTy::Float { bits: 64 })),
                Some("f32") => Ok(Some(LenTy::Float { bits: 32 })),
                Some(s) => Err(LenExprErr::Type(format!("未知浮点后缀 `{s}`"))),
            },
            E::Bool(..) => Ok(Some(LenTy::Bool)),
            E::Char(..) => Ok(Some(LenTy::Char)),
            E::Path(name, _) => match self.const_asts.get(name) {
                None => Err(LenExprErr::Type(format!("找不到常量 `{name}`"))),
                Some((ty, _)) => match self.const_len_ty_of_decl(ty) {
                    Some(t) => Ok(Some(t)),
                    None => Ok(Some(LenTy::Other(ast_type_name(ty)))),
                },
            },
            // GL-11a：`const` 聚合字段进长度位置（`T.N`/`S.x`/嵌套 `T.0.1`/别名链 `U.1`）。
            // 只支持直接字面量/构造初值与别名（见 `len_const_field`）；`const fn` 调用等仍拒。
            E::Field { base, name, .. } => {
                let (_, field_ty, _) = self
                    .len_const_field(base, name)
                    .map_err(LenExprErr::Type)?;
                match self.const_len_ty_of_decl(&field_ty) {
                    Some(t) => Ok(Some(t)),
                    None => Ok(Some(LenTy::Other(ast_type_name(&field_ty)))),
                }
            }
            // GL-11a：`const` 数组下标进长度位置（`A[1]`/`A[I]`/嵌套 `A[0][1]`/字段后标 `S.arr[1]`）。
            // 这里只推断元素类型并检查下标类型；取值/越界/负下标留给求值阶段（E-UNSUPPORTED）。
            E::Index { index, .. } => {
                let ity = self.infer_len_expr_ty(index)?;
                if let Some(t) = &ity {
                    if !matches!(t, LenTy::Int { .. }) {
                        return Err(LenExprErr::Type(format!(
                            "数组下标必须是整数常量（实际是 {}）",
                            len_ty_name(t)
                        )));
                    }
                }
                let elem_ty = self.len_expr_const_type(expr).map_err(LenExprErr::Type)?;
                match self.const_len_ty_of_decl(&elem_ty) {
                    Some(t) => Ok(Some(t)),
                    None => Ok(Some(LenTy::Other(ast_type_name(&elem_ty)))),
                }
            }
            // 2027-01-02 GL-11a：数组长度/重复次数里的非泛型 const fn 调用（简单控制流 v1）。
            E::Call { callee, args, .. } => {
                let E::Path(name, _) = &**callee else {
                    return Err(LenExprErr::Unsupported(
                        "长度位置的函数调用只支持直接写 const fn 名（方法/函数指针/间接调用不支持）"
                            .to_string(),
                    ));
                };
                let Some(f) = self.const_fn_asts.get(name) else {
                    return Err(LenExprErr::Unsupported(format!(
                        "`{name}` 不是本文件可调用的非泛型 const fn（数组长度位置暂不支持普通/泛型函数/方法调用）"
                    )));
                };
                if args.len() != f.params.len() {
                    return Err(LenExprErr::Type(format!(
                        "const fn `{name}` 需要 {} 个实参，给了 {} 个",
                        f.params.len(),
                        args.len()
                    )));
                }
                for (a, p) in args.iter().zip(f.params.iter()) {
                    if let Some(want) = self.const_len_ty_of_decl(&p.ty) {
                        if let Some(at) = self.infer_len_expr_ty(a)? {
                            if at != want {
                                return Err(LenExprErr::Type(format!(
                                    "const fn `{name}` 的参数 `{}` 类型不一致（需要显式 `as` 转换）",
                                    p.name
                                )));
                            }
                        }
                    }
                }
                match f.ret.as_ref() {
                    None => Ok(Some(LenTy::Other("()".to_string()))),
                    Some(rt) => match self.const_len_ty_of_decl(rt) {
                        Some(t) => Ok(Some(t)),
                        None => Ok(Some(LenTy::Other(ast_type_name(rt)))),
                    },
                }
            }
            E::Unary { op, expr, .. } => match op {
                ast::UnOp::Not => Ok(Some(LenTy::Bool)),
                ast::UnOp::Neg => match self.infer_len_expr_ty(expr)? {
                    Some(t @ LenTy::Int { .. }) => Ok(Some(t)),
                    Some(t @ LenTy::Float { .. }) => Ok(Some(t)),
                    Some(t @ LenTy::Other(_)) => Ok(Some(t)),
                    Some(_) => Err(LenExprErr::Type("`-` 的操作数必须是整数".to_string())),
                    None => Ok(None),
                },
                _ => Err(LenExprErr::Unsupported("不支持该一元运算".to_string())),
            },
            E::Binary { op, lhs, rhs, .. } => {
                use ast::BinOp as B;
                // 2027-01-01 GL-11a：比较/逻辑（bool 结果）进长度表达式；操作数检查先于求值。
                if matches!(op, B::Eq | B::Ne | B::Lt | B::Le | B::Gt | B::Ge) {
                    let l = self.infer_len_expr_ty(lhs)?;
                    let r = self.infer_len_expr_ty(rhs)?;
                    let ok = match (&l, &r) {
                        (None, None) => true,
                        (Some(LenTy::Int { .. }), None) | (None, Some(LenTy::Int { .. })) => true,
                        (Some(a), Some(b)) => {
                            a == b
                                && matches!(
                                    a,
                                    LenTy::Int { .. }
                                        | LenTy::Bool
                                        | LenTy::Char
                                        | LenTy::Float { .. }
                                )
                        }
                        _ => false,
                    };
                    if !ok {
                        return Err(LenExprErr::Type(
                            "比较两侧类型不一致或不是整数/bool/char/浮点（需要显式 `as` 转换）"
                                .to_string(),
                        ));
                    }
                    if matches!(op, B::Lt | B::Le | B::Gt | B::Ge)
                        && (matches!(&l, Some(LenTy::Bool)) || matches!(&r, Some(LenTy::Bool)))
                    {
                        return Err(LenExprErr::Type(
                            "bool 只支持 `==`/`!=` 比较".to_string(),
                        ));
                    }
                    return Ok(Some(LenTy::Bool));
                }
                if matches!(op, B::And | B::Or) {
                    let l = self.infer_len_expr_ty(lhs)?;
                    let r = self.infer_len_expr_ty(rhs)?;
                    if matches!(&l, Some(t) if *t != LenTy::Bool)
                        || matches!(&r, Some(t) if *t != LenTy::Bool)
                    {
                        return Err(LenExprErr::Type(
                            "`&&`/`||` 的操作数必须是 bool".to_string(),
                        ));
                    }
                    return Ok(Some(LenTy::Bool));
                }
                let l = self.infer_len_expr_ty(lhs)?;
                let r = self.infer_len_expr_ty(rhs)?;
                match (l, r) {
                    // 2027-01-01 GL-11a：浮点算术（同宽度；无后缀字面量向浮点传播；与整数/bool/char 混用需显式 as）。
                    (Some(LenTy::Float { bits }), Some(LenTy::Float { bits: b2 }))
                        if bits == b2 =>
                    {
                        Ok(Some(LenTy::Float { bits }))
                    }
                    (Some(LenTy::Float { bits }), None) | (None, Some(LenTy::Float { bits })) => {
                        Ok(Some(LenTy::Float { bits }))
                    }
                    (Some(LenTy::Float { .. }), Some(other))
                    | (Some(other), Some(LenTy::Float { .. })) => Err(LenExprErr::Type(format!(
                        "浮点与 {} 不能直接做算术/位运算（需要显式 `as` 转换）",
                        len_ty_name(&other)
                    ))),
                    (Some(LenTy::Other(t)), _) | (_, Some(LenTy::Other(t))) => {
                        Ok(Some(LenTy::Other(t)))
                    }
                    (Some(t), _) if !matches!(t, LenTy::Int { .. }) => Err(LenExprErr::Type(
                        format!(
                            "算术/位运算的操作数必须是整数（实际是 {}）",
                            len_ty_name(&t)
                        ),
                    )),
                    (_, Some(t)) if !matches!(t, LenTy::Int { .. }) => Err(LenExprErr::Type(
                        format!(
                            "算术/位运算的操作数必须是整数（实际是 {}）",
                            len_ty_name(&t)
                        ),
                    )),
                    (Some(a), Some(b)) if a != b => Err(LenExprErr::Type(
                        "整数运算两侧类型不一致（需要显式 `as` 转换）".to_string(),
                    )),
                    (Some(a), _) => Ok(Some(a)),
                    (None, Some(b)) => Ok(Some(b)),
                    (None, None) => Ok(None),
                }
            }
            E::Cast { expr: inner, ty, .. } => {
                // 源表达式仍需可推断（用于求值）；目标类型决定整个表达式类型。
                let _ = self.infer_len_expr_ty(inner)?;
                match ty {
                    ast::Type::Scalar(_) => match self.const_len_ty_of_decl(ty) {
                        Some(t) => Ok(Some(t)),
                        None => Ok(Some(LenTy::Other(ast_type_name(ty)))),
                    },
                    _ => Err(LenExprErr::Unsupported(
                        "`as` 的目标类型只支持标量（整数/浮点/bool/char）".to_string(),
                    )),
                }
            }
            // 2027-01-02 GL-11a：`match` 表达式进长度位置——结果类型按各分支体推断（须一致）。
            E::Match { arms, .. } => {
                let mut ty: Option<LenTy> = None;
                for arm in arms {
                    if let Some(t) = self.infer_len_expr_ty(&arm.body)? {
                        match &ty {
                            None => ty = Some(t),
                            Some(prev) if *prev != t => {
                                return Err(LenExprErr::Type(
                                    "match 各分支的结果类型不一致（需要显式 `as` 转换）"
                                        .to_string(),
                                ))
                            }
                            _ => {}
                        }
                    }
                }
                Ok(ty)
            }
            E::Str(..) => Err(LenExprErr::Unsupported(
                "不支持字符串（长度表达式）".to_string(),
            )),
            E::MethodCall { .. } => Err(LenExprErr::Unsupported(
                "暂不支持的常量表达式（方法调用不是长度位置可用的常量；仅支持本文件非泛型 const fn 的 let/if/else/循环/局部赋值/返回）"
                    .to_string(),
            )),
            _ => Err(LenExprErr::Unsupported(
                "暂不支持的常量表达式（支持整数字面量/浮点、常量引用、一元 `-`/`!`、整数算术/位运算/移位与浮点算术、比较/逻辑、`as` 到整数/浮点、聚合字段/数组下标；函数调用/`const fn` 等暂不支持）"
                    .to_string(),
            )),
        }
    }

    /// GL-11a R4：解析数组长度/重复次数表达式 → 非负整数（失败已推诊断，返回 None；调用方用 0 占位）。
    fn resolve_const_len_expr(&mut self, expr: &ast::Expr, span: Span, what: &str) -> Option<u64> {
        if !self.check_len_names(expr, span, what) {
            return None;
        }
        let ty = match self.infer_len_expr_ty(expr) {
            Ok(t) => t.unwrap_or(LenTy::Int {
                bits: 64,
                signed: true,
            }),
            Err(LenExprErr::Type(msg)) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("{what}表达式不合法：{msg}"),
                    )
                    .with_help(
                        "数组长度/重复次数必须是整数常量表达式；bool/char/浮点结果请先 `as` 成整数",
                    ),
                );
                return None;
            }
            Err(LenExprErr::Unsupported(msg)) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        span,
                        format!("{what}表达式不合法：{msg}"),
                    )
                    .with_help(
                        "支持：整数/浮点字面量、常量引用、一元 `-`/`!`、整数算术/位运算/移位、浮点算术、比较/逻辑、`as` 到整数/浮点、`const` 聚合字段/数组下标；溢出/除零/移位越界/循环/浮点→整数 NaN·越界/函数调用会报错",
                    ),
                );
                return None;
            }
        };
        let LenTy::Int { bits, signed } = ty else {
            self.diags.push(
                Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    span,
                    format!(
                        "{what}表达式的结果必须是整数（实际是 {}）",
                        len_ty_name(&ty)
                    ),
                )
                .with_help("长度/次数必须是非负整数；bool/char/浮点结果请先 `as` 成整数"),
            );
            return None;
        };
        let mut visiting = Vec::new();
        match self.eval_len_value(expr, LenTy::Int { bits, signed }, &mut visiting) {
            Ok(LenVal::Int(raw)) => {
                if signed {
                    let sv = l_types::const_eval::int_sext(raw, bits);
                    if sv < 0 {
                        self.diags.push(
                            Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                span,
                                format!("{what}不能为负：表达式求值为 {sv}"),
                            )
                            .with_help("数组长度/重复次数必须是非负整数"),
                        );
                        return None;
                    }
                }
                Some(raw & l_types::const_eval::int_mask(bits))
            }
            Ok(_) => {
                self.diags.push(Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    span,
                    format!("{what}表达式必须求值为整数"),
                ));
                None
            }
            Err(msg) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        span,
                        format!("{what}表达式不合法：{msg}"),
                    )
                    .with_help(
                        "支持：整数/浮点字面量、常量引用、一元 `-`/`!`、整数算术/位运算/移位、浮点算术、比较/逻辑、`as` 到整数/浮点、`const` 聚合字段/数组下标；溢出/除零/移位越界/循环/NaN/越界转换/不可求值常量会报错",
                    ),
                );
                None
            }
        }
    }

    /// 顶层 `const` 声明类型 → 可参与常量长度求值的类型（整数/bool/char/浮点；结构体等其它类型不支持）。
    fn const_len_ty_of_decl(&self, ty: &ast::Type) -> Option<LenTy> {
        let ast::Type::Scalar(s) = ty else {
            return None;
        };
        let pbits = self.types.target().pointer_bits;
        match s {
            ScalarTy::I8 => Some(LenTy::Int {
                bits: 8,
                signed: true,
            }),
            ScalarTy::I16 => Some(LenTy::Int {
                bits: 16,
                signed: true,
            }),
            ScalarTy::I32 => Some(LenTy::Int {
                bits: 32,
                signed: true,
            }),
            ScalarTy::I64 => Some(LenTy::Int {
                bits: 64,
                signed: true,
            }),
            ScalarTy::Isize => Some(LenTy::Int {
                bits: pbits,
                signed: true,
            }),
            ScalarTy::U8 => Some(LenTy::Int {
                bits: 8,
                signed: false,
            }),
            ScalarTy::U16 => Some(LenTy::Int {
                bits: 16,
                signed: false,
            }),
            ScalarTy::U32 => Some(LenTy::Int {
                bits: 32,
                signed: false,
            }),
            ScalarTy::U64 => Some(LenTy::Int {
                bits: 64,
                signed: false,
            }),
            ScalarTy::Usize => Some(LenTy::Int {
                bits: pbits,
                signed: false,
            }),
            ScalarTy::Bool => Some(LenTy::Bool),
            ScalarTy::Char => Some(LenTy::Char),
            ScalarTy::F32 => Some(LenTy::Float { bits: 32 }),
            ScalarTy::F64 => Some(LenTy::Float { bits: 64 }),
        }
    }

    /// 求值一个顶层 `const`（按它自己声明的类型）。
    fn eval_const_len_name(
        &mut self,
        name: &str,
        visiting: &mut Vec<String>,
    ) -> Result<LenVal, String> {
        if visiting.iter().any(|n| n == name) {
            return Err(format!("存在循环引用（再次遇到常量 `{name}`）"));
        }
        let Some((ty, init)) = self.const_asts.get(name).cloned() else {
            return Err(format!("找不到常量 `{name}`"));
        };
        let Some(expected) = self.const_len_ty_of_decl(&ty) else {
            return Err(format!(
                "常量 `{name}` 的类型是 {}，不是整数/bool/char/浮点",
                ast_type_name(&ty)
            ));
        };
        visiting.push(name.to_string());
        let r = self.eval_len_value(&init, expected, visiting);
        visiting.pop();
        r
    }

    /// 求值 `const` 初值 / 长度表达式 AST（R3/R4 的整数/bool/char 子集）。
    /// 2027-01-02 GL-11a：数组长度/重复次数里的非泛型 const fn 调用（参数先求值、参数/简单 `let`
    /// 替换、`if`/`else`、`while`/`loop`/`for 整数范围`、局部赋值/复合赋值、`break`/`continue`、
    /// `return`/尾表达式求值；递归有界、循环迭代预算 4096）。
    fn eval_len_const_fn_call(
        &mut self,
        callee: &ast::Expr,
        args: &[ast::Expr],
        expected: LenTy,
        visiting: &mut Vec<String>,
    ) -> Result<LenVal, String> {
        let ast::Expr::Path(name, _) = callee else {
            return Err("长度位置的函数调用只支持直接写 const fn 名".to_string());
        };
        let Some(f) = self.const_fn_asts.get(name).cloned() else {
            return Err(format!(
                "`{name}` 不是本文件可调用的非泛型 const fn（数组长度位置暂不支持普通/泛型函数/方法调用）"
            ));
        };
        if args.len() != f.params.len() {
            return Err(format!(
                "const fn `{name}` 需要 {} 个实参，给了 {} 个",
                f.params.len(),
                args.len()
            ));
        }
        if visiting.len() > 32 {
            return Err(format!("const fn `{name}` 调用嵌套过深/存在循环"));
        }
        // 实参先按参数类型求值：未使用参数里的错误也必须发现（常量求值无短路副作用）。
        for (a, p) in args.iter().zip(f.params.iter()) {
            let Some(want) = self.const_len_ty_of_decl(&p.ty) else {
                return Err(format!(
                    "const fn `{name}` 的参数 `{}` 类型 {} 在长度位置暂不支持",
                    p.name,
                    ast_type_name(&p.ty)
                ));
            };
            self.eval_len_value(a, want, visiting)?;
        }
        let Some(rt) = f.ret.as_ref().and_then(|t| self.const_len_ty_of_decl(t)) else {
            return Err(format!(
                "const fn `{name}` 的返回类型不是长度可用的整数/bool/char/浮点"
            ));
        };
        if rt != expected {
            return Err(format!(
                "const fn `{name}` 的返回类型与上下文不一致（需要显式 `as` 转换）"
            ));
        }
        let mut env = LenLocals::new();
        env.push_scope();
        for (p, a) in f.params.iter().zip(args.iter()) {
            env.declare(p.name.clone(), a.clone());
        }
        visiting.push(format!("\0fn:{name}"));
        let mut fuel = 4096u32;
        let value =
            self.eval_len_const_fn_block(&f.body, &mut env, expected, visiting, 0, &mut fuel);
        visiting.pop();
        match value {
            Ok(LenFnFlow::Value(v)) => Ok(v),
            Ok(LenFnFlow::Normal) => Err(format!(
                "const fn `{name}` 没有返回值（仅支持 `return ...` 或尾表达式）"
            )),
            Ok(LenFnFlow::Break) | Ok(LenFnFlow::Continue) => {
                Err("const fn 的 `break`/`continue` 只能出现在循环里".to_string())
            }
            Err(e) => Err(e),
        }
    }

    /// 2027-01-02 GL-11a：const fn 在长度位置的函数体（`if`/`else`、`while`/`loop`/`for`；
    /// 分支局部不外泄）。
    fn eval_len_const_fn_block(
        &mut self,
        block: &ast::Block,
        env: &mut LenLocals,
        expected: LenTy,
        visiting: &mut Vec<String>,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<LenFnFlow, String> {
        if depth > 32 {
            return Err("const fn 分支嵌套过深".to_string());
        }
        env.push_scope();
        let result = (|| {
            for stmt in &block.stmts {
                let flow = self.eval_len_const_fn_stmt(
                    stmt,
                    env,
                    expected.clone(),
                    visiting,
                    depth,
                    fuel,
                )?;
                if !matches!(flow, LenFnFlow::Normal) {
                    return Ok(flow);
                }
            }
            match &block.tail {
                Some(tail) => {
                    let e = subst_len_locals(tail, &env.values);
                    self.eval_len_value(&e, expected.clone(), visiting)
                        .map(LenFnFlow::Value)
                }
                None => Ok(LenFnFlow::Normal),
            }
        })();
        env.pop_scope();
        result
    }

    /// 2027-01-02 GL-11a：长度标量符号求值的单层标量模式匹配（`if let`/`let ... else`/
    /// `while let`）。枚举变体/载荷绑定在标量环境不可表示，显式报错。
    fn len_scalar_match_pat(
        &mut self,
        pat: &ast::MatchPat,
        value: &ast::Expr,
        visiting: &mut Vec<String>,
    ) -> Result<bool, String> {
        use ast::MatchPat as P;
        match pat {
            P::Wild => Ok(true),
            P::Bool { value: want, .. } => {
                let v = self.eval_len_value(value, LenTy::Bool, visiting)?;
                Ok(matches!(v, LenVal::Bool(b) if b == *want))
            }
            P::Char { value: want, .. } => {
                let v = self.eval_len_value(value, LenTy::Char, visiting)?;
                Ok(matches!(v, LenVal::Char(c) if c == *want))
            }
            P::Int {
                value: want,
                negative,
                ..
            } => {
                let ty = match self.infer_len_expr_ty(value).map_err(|e| e.msg())? {
                    Some(t) => t,
                    None => LenTy::Int {
                        bits: self.types.target().pointer_bits,
                        signed: false,
                    },
                };
                let v = self.eval_len_value(value, ty, visiting)?;
                let p = if *negative {
                    want.wrapping_neg()
                } else {
                    *want
                };
                Ok(matches!(v, LenVal::Int(x) if x == p))
            }
            P::Variant { .. } | P::GenericVariant { .. } => Err(
                "const fn 在数组长度位置暂不支持 `if let`/`let ... else` 的枚举变体模式（标量符号求值只能表示标量值）"
                    .to_string(),
            ),
            P::Destructure { .. } => Err(
                "const fn 在数组长度位置暂不支持元组/结构体/Box 解构模式（标量符号求值只能表示标量值）"
                    .to_string(),
            ),
            P::Error => Err("match 模式有语法错误，无法求值".to_string()),
        }
    }

    fn eval_len_const_fn_stmt(
        &mut self,
        stmt: &ast::Stmt,
        env: &mut LenLocals,
        expected: LenTy,
        visiting: &mut Vec<String>,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<LenFnFlow, String> {
        if depth > 32 {
            return Err("const fn 分支嵌套过深".to_string());
        }
        match stmt {
            ast::Stmt::Let {
                pat,
                init: Some(init),
                ..
            } => {
                match pat {
                    ast::Pat::Ident { name, .. } => {
                        let e = subst_len_locals(init, &env.values);
                        env.declare(name.clone(), e);
                    }
                    _ => {
                        // 2027-01-02 GL-11a：长度位置 const fn 的元组/结构体解构（局部聚合按表达式替换）。
                        let e = subst_len_locals(init, &env.values);
                        let e = self.agg_reduce_expr(&e, 0)?;
                        self.agg_bind_pat(pat, e, env)?;
                    }
                }
                Ok(LenFnFlow::Normal)
            }
            ast::Stmt::Return {
                value: Some(e), ..
            } => {
                let e = subst_len_locals(e, &env.values);
                self.eval_len_value(&e, expected, visiting)
                    .map(LenFnFlow::Value)
            }
            ast::Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                let ce = subst_len_locals(cond, &env.values);
                let cv = self.eval_len_value(&ce, LenTy::Bool, visiting)?;
                let LenVal::Bool(b) = cv else {
                    return Err("const fn 的 `if` 条件必须是 bool 常量".to_string());
                };
                if b {
                    self.eval_len_const_fn_block(
                        then,
                        env,
                        expected,
                        visiting,
                        depth + 1,
                        fuel,
                    )
                } else if let Some(other) = otherwise {
                    self.eval_len_const_fn_stmt(
                        other,
                        env,
                        expected,
                        visiting,
                        depth + 1,
                        fuel,
                    )
                } else {
                    Ok(LenFnFlow::Normal)
                }
            }
            ast::Stmt::While { cond, body, .. } => {
                loop {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    let ce = subst_len_locals(cond, &env.values);
                    let cv = self.eval_len_value(&ce, LenTy::Bool, visiting)?;
                    let LenVal::Bool(b) = cv else {
                        return Err("const fn 的 `while` 条件必须是 bool 常量".to_string());
                    };
                    if !b {
                        break;
                    }
                    match self.eval_len_const_fn_block(
                        body,
                        env,
                        expected.clone(),
                        visiting,
                        depth + 1,
                        fuel,
                    )? {
                        LenFnFlow::Normal => {}
                        LenFnFlow::Continue => continue,
                        LenFnFlow::Break => break,
                        LenFnFlow::Value(v) => return Ok(LenFnFlow::Value(v)),
                    }
                }
                Ok(LenFnFlow::Normal)
            }
            ast::Stmt::Loop { body, .. } => {
                loop {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    match self.eval_len_const_fn_block(
                        body,
                        env,
                        expected.clone(),
                        visiting,
                        depth + 1,
                        fuel,
                    )? {
                        LenFnFlow::Normal => {}
                        LenFnFlow::Continue => continue,
                        LenFnFlow::Break => break,
                        LenFnFlow::Value(v) => return Ok(LenFnFlow::Value(v)),
                    }
                }
                Ok(LenFnFlow::Normal)
            }
            ast::Stmt::For {
                var, start, end, body, ..
            } => {
                let se = subst_len_locals(start, &env.values);
                let ee = subst_len_locals(end, &env.values);
                let st = self.infer_len_expr_ty(&se).map_err(|e| e.msg())?;
                let et = self.infer_len_expr_ty(&ee).map_err(|e| e.msg())?;
                let ty = match (st, et) {
                    (Some(a), Some(b)) if a != b => {
                        return Err(
                            "const fn 的 `for` 范围两端类型不一致（需要显式 `as` 转换）".to_string()
                        )
                    }
                    (Some(a), _) => a,
                    (None, Some(b)) => b,
                    (None, None) => LenTy::Int {
                        bits: self.types.target().pointer_bits,
                        signed: false,
                    },
                };
                let s = self.eval_len_value(&se, ty.clone(), visiting)?;
                let e = self.eval_len_value(&ee, ty, visiting)?;
                let (LenVal::Int(s), LenVal::Int(e)) = (s, e) else {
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
                        ast::Expr::Int {
                            value: i,
                            suffix: None,
                            span,
                        },
                    );
                    let flow = self.eval_len_const_fn_block(
                        body,
                        env,
                        expected.clone(),
                        visiting,
                        depth + 1,
                        fuel,
                    );
                    env.pop_scope();
                    match flow? {
                        LenFnFlow::Normal | LenFnFlow::Continue => {}
                        LenFnFlow::Break => break,
                        LenFnFlow::Value(v) => return Ok(LenFnFlow::Value(v)),
                    }
                    i = match i.checked_add(1) {
                        Some(n) => n,
                        None => break,
                    };
                }
                Ok(LenFnFlow::Normal)
            }
            ast::Stmt::ForEach {
                var, iter, body, ..
            } => {
                let ie = subst_len_locals(iter, &env.values);
                let elems = self.agg_array_elems(&ie)?;
                for elem in elems {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    env.push_scope();
                    env.declare(var.clone(), elem);
                    let flow = self.eval_len_const_fn_block(
                        body,
                        env,
                        expected.clone(),
                        visiting,
                        depth + 1,
                        fuel,
                    );
                    env.pop_scope();
                    match flow? {
                        LenFnFlow::Normal | LenFnFlow::Continue => {}
                        LenFnFlow::Break => break,
                        LenFnFlow::Value(v) => return Ok(LenFnFlow::Value(v)),
                    }
                }
                Ok(LenFnFlow::Normal)
            }
            ast::Stmt::IfLet {
                pat,
                scrutinee,
                guard,
                then,
                otherwise,
                ..
            } => {
                let se = subst_len_locals(scrutinee, &env.values);
                let mut take_then = self.len_scalar_match_pat(pat, &se, visiting)?;
                if take_then {
                    if let Some(g) = guard {
                        let ge = subst_len_locals(g, &env.values);
                        let gv = self.eval_len_value(&ge, LenTy::Bool, visiting)?;
                        let LenVal::Bool(b) = gv else {
                            return Err(
                                "const fn 的 if let 守卫条件必须是 bool 常量".to_string()
                            );
                        };
                        take_then = b;
                    }
                }
                if take_then {
                    self.eval_len_const_fn_block(
                        then,
                        env,
                        expected.clone(),
                        visiting,
                        depth + 1,
                        fuel,
                    )
                } else if let Some(other) = otherwise {
                    self.eval_len_const_fn_stmt(other, env, expected, visiting, depth + 1, fuel)
                } else {
                    Ok(LenFnFlow::Normal)
                }
            }
            ast::Stmt::LetElse {
                pat,
                init,
                guard,
                else_block,
                ..
            } => {
                let ie = subst_len_locals(init, &env.values);
                let mut matched = self.len_scalar_match_pat(pat, &ie, visiting)?;
                if matched {
                    if let Some(g) = guard {
                        let ge = subst_len_locals(g, &env.values);
                        let gv = self.eval_len_value(&ge, LenTy::Bool, visiting)?;
                        let LenVal::Bool(b) = gv else {
                            return Err(
                                "const fn 的 let ... else 守卫条件必须是 bool 常量".to_string()
                            );
                        };
                        matched = b;
                    }
                }
                if matched {
                    Ok(LenFnFlow::Normal)
                } else {
                    let flow = self.eval_len_const_fn_block(
                        else_block,
                        env,
                        expected,
                        visiting,
                        depth + 1,
                        fuel,
                    )?;
                    match flow {
                        LenFnFlow::Normal => Err(
                            "const fn 的 `let ... else` 的 else 块没有发散（需要 return/break/continue）"
                                .to_string(),
                        ),
                        other => Ok(other),
                    }
                }
            }
            ast::Stmt::Unsafe { body, .. } | ast::Stmt::Unchecked { body, .. } => {
                self.eval_len_const_fn_block(
                    body,
                    env,
                    expected.clone(),
                    visiting,
                    depth + 1,
                    fuel,
                )
            }
            ast::Stmt::Break(_) => Ok(LenFnFlow::Break),
            ast::Stmt::Continue(_) => Ok(LenFnFlow::Continue),
            ast::Stmt::Assign { place, value, .. } => {
                let ast::Expr::Path(name, _) = place else {
                    return Err(
                        "const fn 里暂只支持给局部变量赋值（不支持字段/下标/解引用赋值）"
                            .to_string(),
                    );
                };
                let e = subst_len_locals(value, &env.values);
                if !env.assign(name, e) {
                    return Err(format!(
                        "const fn 里不能给 `{name}` 赋值（只支持局部变量/参数）"
                    ));
                }
                Ok(LenFnFlow::Normal)
            }
            ast::Stmt::AssignOp {
                place,
                op,
                value,
                span,
            } => {
                let ast::Expr::Path(name, _) = place else {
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
                let bin = ast::Expr::Binary {
                    op: *op,
                    lhs: Box::new(ast::Expr::Path(name.clone(), *span)),
                    rhs: Box::new(value.clone()),
                    span: *span,
                };
                let e = subst_len_locals(&bin, &env.values);
                env.assign(name, e);
                Ok(LenFnFlow::Normal)
            }
            ast::Stmt::Expr(e) | ast::Stmt::Semi(e) => {
                let e = subst_len_locals(e, &env.values);
                self.eval_len_const_fn_assert(&e, visiting)?;
                Ok(LenFnFlow::Normal)
            }
            _ => Err(
                "const fn 在数组长度位置暂只支持 `let`、局部赋值、`if`/`else`、`while`/`loop`/`for 整数范围`、`break`/`continue`、`return` 与尾表达式；其它构造后续"
                    .to_string(),
            ),
        }
    }

    /// 2027-01-02 GL-11a：const fn 长度符号求值里的 `assert(cond[, msg])` 语句。
    fn eval_len_const_fn_assert(
        &mut self,
        e: &ast::Expr,
        visiting: &mut Vec<String>,
    ) -> Result<(), String> {
        use ast::Expr as E;
        let E::Call { callee, args, .. } = e else {
            return Err(
                "const fn 里暂只支持 `assert(cond)`、`assert_eq(a, b)`、`assert_ne(a, b)` 表达式语句"
                    .to_string(),
            );
        };
        let E::Path(name, _) = callee.as_ref() else {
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
            let lt = match self.infer_len_expr_ty(&args[0]) {
                Ok(Some(t)) => t,
                Ok(None) => LenTy::Int {
                    bits: 64,
                    signed: false,
                },
                Err(e) => {
                    return Err(format!(
                        "const fn 的 `{name}` 左侧参数类型无法推断：{}",
                        e.msg()
                    ))
                }
            };
            let rt = match self.infer_len_expr_ty(&args[1]) {
                Ok(Some(t)) => t,
                Ok(None) => LenTy::Int {
                    bits: 64,
                    signed: false,
                },
                Err(e) => {
                    return Err(format!(
                        "const fn 的 `{name}` 右侧参数类型无法推断：{}",
                        e.msg()
                    ))
                }
            };
            let l = self.eval_len_value(&args[0], lt, visiting)?;
            let r = self.eval_len_value(&args[1], rt, visiting)?;
            let eq = l == r;
            let ok = if name == "assert_eq" { eq } else { !eq };
            if ok {
                return Ok(());
            }
            let detail = if args.len() == 3 {
                match &args[2] {
                    E::Str(s, _) => format!("；消息：{s}"),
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
        let c = self.eval_len_value(&args[0], LenTy::Bool, visiting)?;
        let LenVal::Bool(b) = c else {
            return Err("const fn 的 `assert` 条件必须是 bool 常量".to_string());
        };
        if b {
            return Ok(());
        }
        let detail = if args.len() == 2 {
            match &args[1] {
                E::Str(s, _) => format!("；消息：{s}"),
                _ => "；消息不是字符串字面量（v1 仅支持字面量消息）".to_string(),
            }
        } else {
            String::new()
        };
        Err(format!(
            "编译期断言失败：`assert(条件)` 的条件求值为 false{detail}"
        ))
    }

    fn eval_len_value(
        &mut self,
        expr: &ast::Expr,
        expected: LenTy,
        visiting: &mut Vec<String>,
    ) -> Result<LenVal, String> {
        use ast::Expr as E;
        match expr {
            E::Paren(inner) => self.eval_len_value(inner, expected, visiting),
            // 2027-01-02 GL-11a：数组长度/重复次数里的 const fn 调用（简单控制流 v1）。
            E::Call { callee, args, .. } => {
                match self.eval_len_const_fn_call(callee, args, expected.clone(), visiting) {
                    Ok(v) => Ok(v),
                    Err(scalar_err) => {
                        // 2027-01-02 GL-11a：长度求值的标量值模型装不下聚合（局部数组/枚举/结构体等）时，
                        // 回退到聚合返回同源的符号体求值器：把实参代入函数体得到返回表达式，再按长度求值。
                        if let E::Path(name, _) = callee.as_ref() {
                            let marker = format!("\0fn:{name}");
                            if self.const_fn_asts.contains_key(name)
                                && visiting.len() <= 32
                                && !visiting.iter().any(|x| x == &marker)
                            {
                                // 实参必须先按标量求值通过：未使用参数里的除零/越界等错误不能被回退绕过。
                                let args_ok = self
                                    .const_fn_asts
                                    .get(name)
                                    .cloned()
                                    .map(|f| {
                                        if args.len() != f.params.len() {
                                            return false;
                                        }
                                        for (a, p) in args.iter().zip(f.params.iter()) {
                                            let Some(want) = self.const_len_ty_of_decl(&p.ty)
                                            else {
                                                return false;
                                            };
                                            if self.eval_len_value(a, want, visiting).is_err() {
                                                return false;
                                            }
                                        }
                                        true
                                    })
                                    .unwrap_or(false);
                                if args_ok {
                                    if let Ok((ret, expr)) =
                                        self.const_fn_aggregate_return(name, args)
                                    {
                                        if let Ok((_ty, expr)) =
                                            self.expand_const_aggregate_call(&ret, &expr)
                                        {
                                            visiting.push(marker);
                                            let r =
                                                self.eval_len_value(&expr, expected, visiting);
                                            visiting.pop();
                                            if let Ok(v) = r {
                                                return Ok(v);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Err(scalar_err)
                    }
                }
            }
            // GL-11a R9：长度上下文里的布局内建——按需填目标类型/刷新布局后求值。
            E::Layout {
                kind,
                ty,
                field,
                span,
            } => {
                let value = self.layout_in_len_value(*kind, ty, field, *span)?;
                match expected {
                    LenTy::Int { bits, .. } => {
                        Ok(LenVal::Int(value & l_types::const_eval::int_mask(bits)))
                    }
                    _ => Err("布局内建的结果是 usize，与声明的常量类型不一致".to_string()),
                }
            }
            E::Int { value, .. } => match expected {
                LenTy::Int { bits, .. } => Ok(LenVal::Int(
                    *value & l_types::const_eval::int_mask(bits),
                )),
                LenTy::Float { .. } => {
                    Err("整数与浮点不能直接混用（需要显式 `as` 转换）".to_string())
                }
                _ => Err("整数字面量与声明的常量类型不一致".to_string()),
            },
            E::Bool(b, _) => match expected {
                LenTy::Bool => Ok(LenVal::Bool(*b)),
                _ => Err("布尔字面量与声明的常量类型不一致".to_string()),
            },
            E::Char(c, _) => match expected {
                LenTy::Char => Ok(LenVal::Char(*c)),
                _ => Err("字符字面量与声明的常量类型不一致".to_string()),
            },
            // 2027-01-01 GL-11a：浮点字面量（无后缀向期望浮点类型传播；带后缀须与期望一致）。
            E::Float { value, suffix, .. } => {
                let want = match (suffix.as_deref(), &expected) {
                    (Some("f32"), _) => 32u16,
                    (Some("f64"), _) => 64,
                    (None, LenTy::Float { bits }) => *bits,
                    (None, _) => 64,
                    (Some(s), _) => return Err(format!("未知浮点后缀 `{s}`")),
                };
                match expected {
                    LenTy::Float { bits } if bits == want => Ok(LenVal::Float(
                        l_types::const_eval::float_round(*value, bits),
                    )),
                    _ => Err("浮点字面量与声明的常量类型不一致".to_string()),
                }
            }
            E::Unary {
                op,
                expr: inner,
                ..
            } => match (op, expected.clone()) {
                (ast::UnOp::Neg, LenTy::Int { bits, .. }) => {
                    let LenVal::Int(x) = self.eval_len_value(inner, expected, visiting)?
                    else {
                        return Err("`-` 的操作数不是整数常量".to_string());
                    };
                    Ok(LenVal::Int(
                        0u64.wrapping_sub(x) & l_types::const_eval::int_mask(bits),
                    ))
                }
                (ast::UnOp::Neg, LenTy::Float { bits }) => {
                    let LenVal::Float(x) = self.eval_len_value(inner, expected, visiting)?
                    else {
                        return Err("`-` 的操作数不是浮点常量".to_string());
                    };
                    Ok(LenVal::Float(-l_types::const_eval::float_round(x, bits)))
                }
                (ast::UnOp::Not, LenTy::Bool) => {
                    let LenVal::Bool(b) = self.eval_len_value(inner, expected, visiting)?
                    else {
                        return Err("`!` 的操作数不是布尔常量".to_string());
                    };
                    Ok(LenVal::Bool(!b))
                }
                _ => Err("不支持该一元运算（长度表达式只做整数/浮点/bool/char 常量）".to_string()),
            },
            E::Binary {
                op, lhs, rhs, ..
            } => {
                use ast::BinOp as B;
                // 2027-01-01 GL-11a：比较（整数同类型/bool/char）→ bool；`&&`/`||` 短路（bool）。
                // 长度位置需要 `as usize` 转成整数（或先存 `const B: bool`）。
                if matches!(op, B::Eq | B::Ne | B::Lt | B::Le | B::Gt | B::Ge) {
                    if expected != LenTy::Bool {
                        return Err(
                            "比较运算的结果是 bool；长度位置请用 `(…) as usize`".to_string()
                        );
                    }
                    let lty0 = self.infer_len_expr_ty(lhs).map_err(|e| e.msg())?;
                    let rty0 = self.infer_len_expr_ty(rhs).map_err(|e| e.msg())?;
                    let (lty, rty) = match (lty0, rty0) {
                        (Some(a), Some(b)) if a != b => {
                            return Err(
                                "比较两侧类型不一致（需要显式 `as` 转换）".to_string()
                            );
                        }
                        (Some(a), None) => (a.clone(), a),
                        (None, Some(b)) => (b.clone(), b),
                        (Some(a), Some(b)) => (a, b),
                        (None, None) => (
                            LenTy::Int {
                                bits: 64,
                                signed: true,
                            },
                            LenTy::Int {
                                bits: 64,
                                signed: true,
                            },
                        ),
                    };
                    let lv = self.eval_len_value(lhs, lty.clone(), visiting)?;
                    let rv = self.eval_len_value(rhs, rty.clone(), visiting)?;
                    let cmp = match (lty, rty, lv, rv) {
                        (
                            LenTy::Int { bits, signed },
                            LenTy::Int { .. },
                            LenVal::Int(a),
                            LenVal::Int(b),
                        ) => {
                            let mask = l_types::const_eval::int_mask(bits);
                            let (a, b) = if signed {
                                (
                                    l_types::const_eval::int_sext(a, bits),
                                    l_types::const_eval::int_sext(b, bits),
                                )
                            } else {
                                ((a & mask) as i64, (b & mask) as i64)
                            };
                            match op {
                                B::Eq => a == b,
                                B::Ne => a != b,
                                B::Lt => a < b,
                                B::Le => a <= b,
                                B::Gt => a > b,
                                B::Ge => a >= b,
                                _ => unreachable!(),
                            }
                        }
                        (LenTy::Bool, LenTy::Bool, LenVal::Bool(a), LenVal::Bool(b)) => match op {
                            B::Eq => a == b,
                            B::Ne => a != b,
                            _ => return Err("bool 只支持 `==`/`!=` 比较".to_string()),
                        },
                        (LenTy::Char, LenTy::Char, LenVal::Char(a), LenVal::Char(b)) => match op {
                            B::Eq => a == b,
                            B::Ne => a != b,
                            B::Lt => a < b,
                            B::Le => a <= b,
                            B::Gt => a > b,
                            B::Ge => a >= b,
                            _ => unreachable!(),
                        },
                        (
                            LenTy::Float { bits },
                            LenTy::Float { .. },
                            LenVal::Float(a),
                            LenVal::Float(b),
                        ) => {
                            use l_types::const_eval::CompareOp as C;
                            let cop = match op {
                                B::Eq => C::Eq,
                                B::Ne => C::Ne,
                                B::Lt => C::Lt,
                                B::Le => C::Le,
                                B::Gt => C::Gt,
                                B::Ge => C::Ge,
                                _ => unreachable!(),
                            };
                            l_types::const_eval::float_compare(cop, a, b, bits)
                        }
                        _ => {
                            return Err(
                                "比较操作数类型不一致或暂不支持（仅整数同类型、bool、char、浮点）"
                                    .to_string(),
                            )
                        }
                    };
                    return Ok(LenVal::Bool(cmp));
                }
                if matches!(op, B::And | B::Or) {
                    if expected != LenTy::Bool {
                        return Err(
                            "`&&`/`||` 的结果是 bool；长度位置请用 `(…) as usize`".to_string()
                        );
                    }
                    let lv = self.eval_len_value(lhs, LenTy::Bool, visiting)?;
                    let LenVal::Bool(lb) = lv else {
                        return Err("`&&`/`||` 的操作数必须是 bool".to_string());
                    };
                    if matches!(op, B::And) && !lb {
                        return Ok(LenVal::Bool(false));
                    }
                    if matches!(op, B::Or) && lb {
                        return Ok(LenVal::Bool(true));
                    }
                    let rv = self.eval_len_value(rhs, LenTy::Bool, visiting)?;
                    let LenVal::Bool(rb) = rv else {
                        return Err("`&&`/`||` 的操作数必须是 bool".to_string());
                    };
                    return Ok(LenVal::Bool(rb));
                }
                if let LenTy::Float { bits } = expected.clone() {
                    use l_types::const_eval::FloatOp as F;
                    let fop = match op {
                        B::Add => F::Add,
                        B::Sub => F::Sub,
                        B::Mul => F::Mul,
                        B::Div => F::Div,
                        B::Rem => F::Rem,
                        _ => {
                            return Err(
                                "不支持该二元运算（浮点只做 `+ - * / %`；位运算/移位需整数）"
                                    .to_string(),
                            )
                        }
                    };
                    let LenVal::Float(a) = self.eval_len_value(lhs, expected.clone(), visiting)?
                    else {
                        return Err("浮点运算的操作数不是浮点常量".to_string());
                    };
                    let LenVal::Float(b) = self.eval_len_value(rhs, expected, visiting)? else {
                        return Err("浮点运算的操作数不是浮点常量".to_string());
                    };
                    return l_types::const_eval::float_binop(fop, a, b, bits).map(LenVal::Float);
                }
                let LenTy::Int { bits, signed } = expected else {
                    return Err("不支持该二元运算（长度表达式只做整数/浮点算术、整数位运算/移位，比较/逻辑结果为 bool）".to_string());
                };
                use l_types::const_eval::IntOp as I;
                let iop = match op {
                    B::Add => I::Add,
                    B::Sub => I::Sub,
                    B::Mul => I::Mul,
                    B::Div => I::Div,
                    B::Rem => I::Rem,
                    B::BitAnd => I::BitAnd,
                    B::BitOr => I::BitOr,
                    B::BitXor => I::BitXor,
                    B::Shl => I::Shl,
                    B::Shr => I::Shr,
                    _ => {
                        return Err(
                            "不支持比较/逻辑运算（长度表达式暂不计算 bool 比较）".to_string()
                        )
                    }
                };
                let LenVal::Int(a) = self.eval_len_value(lhs, expected.clone(), visiting)? else {
                    return Err("整数运算的操作数不是整数常量".to_string());
                };
                let LenVal::Int(b) = self.eval_len_value(rhs, expected, visiting)? else {
                    return Err("整数运算的操作数不是整数常量".to_string());
                };
                l_types::const_eval::int_binop(iop, a, b, bits, signed).map(LenVal::Int)
            }
            // GL-11a：`const` 元组字段 `T.N` 的常量值（初值必须是直接元组字面量；元素按自身类型求值）。
            E::Field { base, name, .. } => {
                let (cname, field_ty, elem) = self.len_const_field(base, name)?;
                let Some(target) = self.const_len_ty_of_decl(&field_ty) else {
                    return Err(format!(
                        "常量 `{cname}` 的字段 `.{name}` 类型是 {}，不是整数/bool/char/浮点",
                        ast_type_name(&field_ty)
                    ));
                };
                if target != expected {
                    return Err(format!(
                        "常量 `{cname}.{name}` 的类型与上下文不一致（需要显式 `as` 转换）"
                    ));
                }
                if visiting.iter().any(|n| n == &cname) {
                    return Err(format!("存在循环引用（再次遇到常量 `{cname}`）"));
                }
                visiting.push(cname);
                let r = self.eval_len_value(&elem, expected, visiting);
                visiting.pop();
                r
            }
            // GL-11a：`const` 数组下标 `A[1]`（元素按自身类型求值；只支持直接数组初值/别名）。
            E::Index { .. } => {
                let (cname, elem_ty, elem) = self.len_const_aggregate(expr, 0)?;
                let Some(target) = self.const_len_ty_of_decl(&elem_ty) else {
                    return Err(format!(
                        "常量 `{cname}` 的数组元素类型是 {}，不是整数/bool/char/浮点",
                        ast_type_name(&elem_ty)
                    ));
                };
                if target != expected {
                    return Err(format!(
                        "常量 `{cname}[…]` 的类型与上下文不一致（需要显式 `as` 转换）"
                    ));
                }
                if visiting.iter().any(|n| n == &cname) {
                    return Err(format!("存在循环引用（再次遇到常量 `{cname}`）"));
                }
                visiting.push(cname);
                let r = self.eval_len_value(&elem, expected, visiting);
                visiting.pop();
                r
            }
            E::Path(name, _) => {
                let Some((ty, _)) = self.const_asts.get(name).cloned() else {
                    return Err(format!("找不到常量 `{name}`"));
                };
                let Some(target) = self.const_len_ty_of_decl(&ty) else {
                    return Err(format!(
                        "常量 `{name}` 的类型是 {}，不是整数/bool/char/浮点",
                        ast_type_name(&ty)
                    ));
                };
                if target != expected {
                    return Err(format!(
                        "常量 `{name}` 的类型与上下文不一致（需要显式 `as` 转换）"
                    ));
                }
                self.eval_const_len_name(name, visiting)
            }
            E::Cast {
                expr: inner, ty, ..
            } => {
                // 2027-01-01 GL-11a：`as` 支持 整数/浮点/bool/char→整数 与 整数/浮点→浮点（语义同 l-mir R2）。
                let Some(target) = self.const_len_ty_of_decl(ty) else {
                    return Err("长度表达式只支持 `as` 到整数或浮点类型".to_string());
                };
                let from = match self.infer_len_expr_ty(inner) {
                    Ok(Some(t)) => t,
                    Ok(None) => LenTy::Int {
                        bits: 64,
                        signed: true,
                    },
                    Err(e) => return Err(e.msg()),
                };
                let val = self.eval_len_value(inner, from.clone(), visiting)?;
                match (target, from, val) {
                    (
                        LenTy::Int {
                            bits: to_bits, ..
                        },
                        LenTy::Int {
                            bits: from_bits,
                            signed: from_signed,
                        },
                        LenVal::Int(raw),
                    ) => {
                        let mask_to = l_types::const_eval::int_mask(to_bits);
                        let ext: u64 = if from_signed {
                            l_types::const_eval::int_sext(raw, from_bits) as u64
                        } else {
                            raw & l_types::const_eval::int_mask(from_bits)
                        };
                        Ok(LenVal::Int(ext & mask_to))
                    }
                    (
                        LenTy::Int { bits: to_bits, signed },
                        LenTy::Float { bits: from_bits },
                        LenVal::Float(x),
                    ) => {
                        let x = l_types::const_eval::float_round(x, from_bits);
                        let out = l_types::const_eval::float_to_int(x, to_bits, signed)?;
                        Ok(LenVal::Int(out))
                    }
                    (
                        LenTy::Int {
                            bits: to_bits, ..
                        },
                        LenTy::Bool,
                        LenVal::Bool(b),
                    ) => Ok(LenVal::Int(
                        (if b { 1u64 } else { 0u64 }) & l_types::const_eval::int_mask(to_bits),
                    )),
                    (
                        LenTy::Int {
                            bits: to_bits, ..
                        },
                        LenTy::Char,
                        LenVal::Char(c),
                    ) => Ok(LenVal::Int(
                        (c as u32 as u64) & l_types::const_eval::int_mask(to_bits),
                    )),
                    (
                        LenTy::Float { bits: to_bits },
                        LenTy::Float { bits: from_bits },
                        LenVal::Float(x),
                    ) => {
                        let x = l_types::const_eval::float_round(x, from_bits);
                        Ok(LenVal::Float(l_types::const_eval::float_round(
                            x, to_bits,
                        )))
                    }
                    (
                        LenTy::Float { bits: to_bits },
                        LenTy::Int {
                            bits: from_bits,
                            signed,
                        },
                        LenVal::Int(raw),
                    ) => Ok(LenVal::Float(l_types::const_eval::int_to_float(
                        raw, from_bits, signed, to_bits,
                    ))),
                    _ => Err(
                        "暂不支持该 `as` 转换（长度表达式：整数/浮点/bool/char→整数，整数/浮点→浮点；bool/char→浮点需先转整数）"
                            .to_string(),
                    ),
                }
            }
            // 2027-01-02 GL-11a：const fn 里的 `match` 表达式——标量字面量/`_` 模式与可选守卫；
            // 枚举变体/载荷绑定显式报错。
            E::Match {
                scrutinee, arms, ..
            } => {
                let sty = self
                    .infer_len_expr_ty(scrutinee)
                    .map_err(|e| e.msg())?
                    .unwrap_or(LenTy::Int {
                        bits: self.types.target().pointer_bits,
                        signed: false,
                    });
                let sv = self.eval_len_value(scrutinee, sty.clone(), visiting)?;
                let mask_bits = match &sty {
                    LenTy::Int { bits, .. } => Some(*bits),
                    _ => None,
                };
                for arm in arms {
                    let matched = match (&arm.pat, sv) {
                        (ast::MatchPat::Wild, _) => true,
                        (ast::MatchPat::Bool { value, .. }, LenVal::Bool(b)) => *value == b,
                        (ast::MatchPat::Char { value, .. }, LenVal::Char(c)) => *value == c,
                        (ast::MatchPat::Int {
                            value, negative, ..
                        }, LenVal::Int(v)) => {
                            let p = if *negative {
                                value.wrapping_neg()
                            } else {
                                *value
                            };
                            let p = match mask_bits {
                                Some(bits) => p & l_types::const_eval::int_mask(bits),
                                None => p,
                            };
                            p == v
                        }
                        (ast::MatchPat::Int { .. }, _)
                        | (ast::MatchPat::Bool { .. }, _)
                        | (ast::MatchPat::Char { .. }, _) => false,
                        (
                            ast::MatchPat::Variant { .. } | ast::MatchPat::GenericVariant { .. },
                            _,
                        ) => {
                            return Err(
                                "const fn 的 match 仅支持标量字面量与 `_` 模式（枚举变体/载荷绑定暂不支持）"
                                    .to_string(),
                            )
                        }
                        (ast::MatchPat::Destructure { .. }, _) => {
                            return Err(
                                "const fn 的 match 仅支持标量字面量与 `_` 模式（元组/结构体/Box 解构模式暂不支持）"
                                    .to_string(),
                            )
                        }
                        (ast::MatchPat::Error, _) => {
                            return Err("match 模式有语法错误，无法求值".to_string())
                        }
                    };
                    if !matched {
                        continue;
                    }
                    if let Some(guard) = &arm.guard {
                        let gv = self.eval_len_value(guard, LenTy::Bool, visiting)?;
                        let LenVal::Bool(gb) = gv else {
                            return Err("const fn 的 match 守卫条件必须是 bool 常量".to_string());
                        };
                        if !gb {
                            continue;
                        }
                    }
                    return self.eval_len_value(&arm.body, expected, visiting);
                }
                Err("const fn 的 match 没有匹配的分支（需要 `_` 兜底）".to_string())
            }
            E::Str(..) => Err("不支持字符串（长度表达式）".to_string()),
            _ => Err(
                "暂不支持的常量表达式（支持整数字面量/浮点、常量引用、一元 `-`/`!`、整数算术/位运算/移位与浮点算术、比较/逻辑、`as` 到整数/浮点、聚合字段/数组下标；函数调用/`const fn` 等暂不支持）"
                    .to_string(),
            ),
        }
    }

    /// GL-11a：长度上下文里的 `const` 聚合字段（`T.N` / `S.x` / 嵌套 `T.0.1` / 别名）。
    ///
    /// 返回 `(根常量名, 字段类型, 字段初值 AST)`；`根常量名` 用于求值时的循环检测。
    /// 只支持顶层 `const` 聚合（元组/结构体）的直接字面量/构造初值与别名链；
    /// `const fn` 调用/局部变量/其它表达式字段仍报错（不静默猜值）。
    fn len_const_field(
        &self,
        base: &ast::Expr,
        field: &str,
    ) -> Result<(String, ast::Type, ast::Expr), String> {
        let (root, base_ty, base_init) = self.len_const_aggregate(base, 0)?;
        let (field_ty, elem) = self.len_const_field_of(&root, &base_ty, &base_init, field)?;
        Ok((root, field_ty, elem))
    }

    /// 把一个长度表达式里的常量聚合表达式解析成 `(根常量名, 类型, 初值 AST)`。
    /// 支持 `T`、`T.0`、`S.x`、`T.0.1`、括号与别名链（别名由 [`Self::len_deref_alias`] 解开）。
    fn len_const_aggregate(
        &self,
        expr: &ast::Expr,
        depth: usize,
    ) -> Result<(String, ast::Type, ast::Expr), String> {
        use ast::Expr as E;
        if depth > 16 {
            return Err("常量别名/字段链过深或存在循环".to_string());
        }
        match expr {
            E::Paren(inner) => self.len_const_aggregate(inner, depth + 1),
            E::Path(name, _) => {
                let (ty, init) = self.len_const_value(name, depth)?;
                Ok((name.clone(), ty, init))
            }
            E::Field { base, name, .. } => {
                let (root, bty, binit) = self.len_const_aggregate(base, depth + 1)?;
                let (fty, elem) = self.len_const_field_of(&root, &bty, &binit, name)?;
                Ok((root, fty, elem))
            }
            E::Index { base, index, .. } => {
                let (root, bty, binit) = self.len_const_aggregate(base, depth + 1)?;
                let (ety, elem) = self.len_const_index_of(&root, &bty, &binit, index, depth + 1)?;
                Ok((root, ety, elem))
            }
            // 2027-01-02 GL-11a：长度/重复次数表达式里直接对 const fn 调用取字段/下标。
            E::Call { callee, args, .. } => {
                let E::Path(name, _) = callee.as_ref() else {
                    return Err(
                        "长度表达式的聚合访问只支持直接调用 const fn（方法/函数指针调用不支持）"
                            .to_string(),
                    );
                };
                let Some(f) = self.const_fn_asts.get(name) else {
                    return Err(format!(
                        "`{name}` 不是本文件可调用的非泛型 const fn（长度表达式暂不支持普通/泛型函数/方法调用）"
                    ));
                };
                let Some(ret) = f.ret.clone() else {
                    return Err(format!(
                        "const fn `{name}` 没有返回类型，不能用于聚合字段/下标"
                    ));
                };
                if args.len() != f.params.len() {
                    return Err(format!(
                        "const fn `{name}` 需要 {} 个实参，给了 {}",
                        f.params.len(),
                        args.len()
                    ));
                }
                Ok((format!("\0fn:{name}"), ret, expr.clone()))
            }
            _ => Err(
                "长度表达式的聚合访问只支持 `const` 元组/结构体字段与数组下标（`T.1`/`S.x`/`A[1]`/嵌套/别名）"
                    .to_string(),
            ),
        }
    }

    /// 顶层 `const` 声明 → `(类型, 初值 AST)`；别名 `const U = T` 由 [`Self::len_deref_alias`] 继续解开。
    fn len_const_value(&self, name: &str, depth: usize) -> Result<(ast::Type, ast::Expr), String> {
        if depth > 16 {
            return Err("常量别名/字段链过深或存在循环".to_string());
        }
        let Some((ty, init)) = self.const_asts.get(name).cloned() else {
            return Err(format!("找不到常量 `{name}`"));
        };
        self.len_deref_alias(ty, init, depth)
    }

    /// 解开别名链（`const U: (usize, usize) = T`、括号）：返回被别名常量的类型/初值。
    fn len_deref_alias(
        &self,
        ty: ast::Type,
        init: ast::Expr,
        depth: usize,
    ) -> Result<(ast::Type, ast::Expr), String> {
        use ast::Expr as E;
        if depth > 16 {
            return Err("常量别名/字段链过深或存在循环".to_string());
        }
        match &init {
            E::Paren(inner) => self.len_deref_alias(ty, (**inner).clone(), depth + 1),
            E::Path(name, _) => self.len_const_value(name, depth + 1),
            _ => Ok((ty, init)),
        }
    }

    /// 从 `(根常量名, 基类型, 基初值)` 取一个字段（元组下标或结构体字段名）。
    /// 2027-01-02 GL-11a：聚合返回的 const fn（简单线性体：`let`/`return`/尾表达式）——
    /// 把实参代入返回表达式，返回 (返回类型, 返回表达式 AST)；分支/循环/赋值等暂拒。
    fn const_fn_aggregate_return(
        &self,
        name: &str,
        args: &[ast::Expr],
    ) -> Result<(ast::Type, ast::Expr), String> {
        let Some(f) = self.const_fn_asts.get(name).cloned() else {
            return Err(format!("`{name}` 不是本文件可调用的非泛型 const fn"));
        };
        if args.len() != f.params.len() {
            return Err(format!(
                "const fn `{name}` 需要 {} 个实参，给了 {} 个",
                f.params.len(),
                args.len()
            ));
        }
        let Some(ret) = f.ret.clone() else {
            return Err(format!(
                "const fn `{name}` 没有返回类型，不能用于聚合字段/下标"
            ));
        };
        let mut env = LenLocals::new();
        env.push_scope();
        for (p, a) in f.params.iter().zip(args.iter()) {
            env.declare(p.name.clone(), a.clone());
        }
        let mut fuel = 4096u32;
        match self.aggregate_block(name, &f.body, &mut env, 0, &mut fuel)? {
            AggFlow::Value(expr) => Ok((ret, expr)),
            AggFlow::Normal => Err(format!("const fn `{name}` 没有返回值")),
            AggFlow::Break | AggFlow::Continue => {
                Err("const fn 的 `break`/`continue` 只能出现在循环里".to_string())
            }
        }
    }

    /// 2027-01-02 GL-11a：归约聚合表达式里的字段/下标读取（基为结构体/元组/数组字面量）；
    /// 顶层 const 的字段/下标保持原样交给后续常量求值。
    fn agg_reduce_expr(&self, e: &ast::Expr, depth: u8) -> Result<ast::Expr, String> {
        use ast::Expr as E;
        if depth > 16 {
            return Err("const fn 聚合返回时的表达式嵌套过深".to_string());
        }
        match e {
            E::Paren(inner) => Ok(E::Paren(Box::new(self.agg_reduce_expr(inner, depth + 1)?))),
            E::Unary { op, expr, span } => Ok(E::Unary {
                op: *op,
                expr: Box::new(self.agg_reduce_expr(expr, depth + 1)?),
                span: *span,
            }),
            E::Binary { op, lhs, rhs, span } => Ok(E::Binary {
                op: *op,
                lhs: Box::new(self.agg_reduce_expr(lhs, depth + 1)?),
                rhs: Box::new(self.agg_reduce_expr(rhs, depth + 1)?),
                span: *span,
            }),
            E::Cast { expr, ty, span } => Ok(E::Cast {
                expr: Box::new(self.agg_reduce_expr(expr, depth + 1)?),
                ty: ty.clone(),
                span: *span,
            }),
            E::Call { callee, args, span } => Ok(E::Call {
                callee: callee.clone(),
                args: args
                    .iter()
                    .map(|a| self.agg_reduce_expr(a, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?,
                span: *span,
            }),
            E::Field { base, name, span } => {
                let b = self.agg_reduce_expr(base, depth + 1)?;
                match self.agg_get_field(&b, name) {
                    Ok(v) => Ok(v),
                    Err(err) => {
                        if matches!(&b, E::Path(..) | E::Field { .. } | E::Index { .. }) {
                            Ok(E::Field {
                                base: Box::new(b),
                                name: name.clone(),
                                span: *span,
                            })
                        } else {
                            Err(err)
                        }
                    }
                }
            }
            E::Index { base, index, span } => {
                let b = self.agg_reduce_expr(base, depth + 1)?;
                let ix = self.agg_reduce_expr(index, depth + 1)?;
                if matches!(&b, E::ArrayLit { .. } | E::Repeat { .. }) {
                    let idx = self.eval_len_index_int(&ix, &mut Vec::new(), 0)?;
                    self.agg_get_index(&b, idx)
                } else {
                    Ok(E::Index {
                        base: Box::new(b),
                        index: Box::new(ix),
                        span: *span,
                    })
                }
            }
            E::Tuple { elems, span } => {
                let mut out = Vec::with_capacity(elems.len());
                for x in elems {
                    out.push(self.agg_reduce_expr(x, depth + 1)?);
                }
                Ok(E::Tuple {
                    elems: out,
                    span: *span,
                })
            }
            E::ArrayLit { elems, span } => {
                let mut out = Vec::with_capacity(elems.len());
                for x in elems {
                    out.push(self.agg_reduce_expr(x, depth + 1)?);
                }
                Ok(E::ArrayLit {
                    elems: out,
                    span: *span,
                })
            }
            E::Repeat { value, count, span } => Ok(E::Repeat {
                value: Box::new(self.agg_reduce_expr(value, depth + 1)?),
                count: Box::new(self.agg_reduce_expr(count, depth + 1)?),
                span: *span,
            }),
            E::Match {
                scrutinee,
                arms,
                span,
            } => {
                let mut out_arms = Vec::with_capacity(arms.len());
                for a in arms {
                    out_arms.push(ast::MatchArm {
                        pat: a.pat.clone(),
                        guard: match &a.guard {
                            Some(g) => Some(self.agg_reduce_expr(g, depth + 1)?),
                            None => None,
                        },
                        body: self.agg_reduce_expr(&a.body, depth + 1)?,
                        span: a.span,
                    });
                }
                Ok(E::Match {
                    scrutinee: Box::new(self.agg_reduce_expr(scrutinee, depth + 1)?),
                    arms: out_arms,
                    span: *span,
                })
            }
            _ => Ok(e.clone()),
        }
    }

    /// 2027-01-02 GL-11a：解开聚合/枚举表达式的 const 别名链并展开返回聚合的 const fn 调用
    /// （供 match scrutinee 等需要拿到构造形态的地方使用）。
    fn agg_resolve_expr(&self, e: &ast::Expr) -> Result<ast::Expr, String> {
        use ast::Expr as E;
        let mut e = self.agg_reduce_expr(e, 0)?;
        for _ in 0..16 {
            if let E::Path(n, _) = &e {
                if let Some((_, init)) = self.const_asts.get(n) {
                    e = init.clone();
                    continue;
                }
            }
            break;
        }
        for _ in 0..16 {
            if let E::Call { callee, args, .. } = &e {
                let E::Path(fname, _) = callee.as_ref() else {
                    break;
                };
                if self.struct_asts.contains_key(fname) || !self.const_fn_asts.contains_key(fname) {
                    break;
                }
                let (_, rexpr) = self.const_fn_aggregate_return(fname, args)?;
                e = rexpr;
                continue;
            }
            break;
        }
        self.agg_reduce_expr(&e, 0)
    }

    fn agg_get_field(&self, agg: &ast::Expr, field: &str) -> Result<ast::Expr, String> {
        use ast::Expr as E;
        match agg {
            E::Call { callee, args, .. } => {
                let E::Path(sname, _) = callee.as_ref() else {
                    return Err("const fn 聚合返回时的字段基不是结构体构造".to_string());
                };
                let Some(decl) = self.struct_asts.get(sname).cloned() else {
                    return Err(format!("`{sname}` 不是结构体，不能取字段 `{field}`"));
                };
                let Some(idx) = decl.fields.iter().position(|f| f.name == field) else {
                    return Err(format!("结构体 `{sname}` 没有字段 `{field}`"));
                };
                args.get(idx)
                    .cloned()
                    .ok_or_else(|| format!("结构体 `{sname}` 构造缺少字段 `{field}` 的实参"))
            }
            E::Tuple { elems, .. } => {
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

    fn agg_get_index(&self, agg: &ast::Expr, idx: u64) -> Result<ast::Expr, String> {
        use ast::Expr as E;
        match agg {
            E::ArrayLit { elems, .. } => elems
                .get(idx as usize)
                .cloned()
                .ok_or_else(|| format!("数组下标 {idx} 越界（长度 {}）", elems.len())),
            E::Repeat { value, count, .. } => {
                let len = self.eval_len_index_int(count, &mut Vec::new(), 0)?;
                if idx >= len {
                    return Err(format!("数组下标 {idx} 越界（长度 {len}）"));
                }
                Ok((**value).clone())
            }
            _ => Err("const fn 聚合返回时下标基不是数组字面量/重复（暂不支持）".to_string()),
        }
    }

    fn agg_set_field(
        &self,
        agg: &ast::Expr,
        field: &str,
        new_expr: ast::Expr,
    ) -> Result<ast::Expr, String> {
        use ast::Expr as E;
        match agg {
            E::Call { callee, args, span } => {
                let E::Path(sname, _) = callee.as_ref() else {
                    return Err("const fn 聚合返回时字段赋值的基不是结构体构造".to_string());
                };
                let Some(decl) = self.struct_asts.get(sname).cloned() else {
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
                Ok(E::Call {
                    callee: callee.clone(),
                    args: args2,
                    span: *span,
                })
            }
            E::Tuple { elems, span } => {
                let idx: usize = field
                    .parse()
                    .map_err(|_| format!("元组字段必须是 0 基下标（如 `.0`），这里是 `{field}`"))?;
                if idx >= elems.len() {
                    return Err(format!("元组没有字段 `.{idx}`（元数 {}）", elems.len()));
                }
                let mut elems2 = elems.clone();
                elems2[idx] = new_expr;
                Ok(E::Tuple {
                    elems: elems2,
                    span: *span,
                })
            }
            _ => Err(format!(
                "const fn 聚合返回时字段 `{field}` 赋值的基不是结构体/元组构造（暂不支持）"
            )),
        }
    }

    fn agg_set_index(
        &self,
        agg: &ast::Expr,
        idx: u64,
        new_expr: ast::Expr,
    ) -> Result<ast::Expr, String> {
        use ast::Expr as E;
        match agg {
            E::ArrayLit { elems, span } => {
                if idx >= elems.len() as u64 {
                    return Err(format!("数组下标 {idx} 越界（长度 {}）", elems.len()));
                }
                let mut elems2 = elems.clone();
                elems2[idx as usize] = new_expr;
                Ok(E::ArrayLit {
                    elems: elems2,
                    span: *span,
                })
            }
            E::Repeat { value, count, span } => {
                let len = self.eval_len_index_int(count, &mut Vec::new(), 0)?;
                if idx >= len {
                    return Err(format!("数组下标 {idx} 越界（长度 {len}）"));
                }
                let mut elems2 = vec![(**value).clone(); len as usize];
                elems2[idx as usize] = new_expr;
                Ok(E::ArrayLit {
                    elems: elems2,
                    span: *span,
                })
            }
            _ => Err("const fn 聚合返回时下标基不是数组字面量/重复数组（暂不支持）".to_string()),
        }
    }

    fn agg_get_place(&self, place: &ast::Expr, env: &LenLocals) -> Result<ast::Expr, String> {
        use ast::Expr as E;
        match place {
            E::Paren(inner) => self.agg_get_place(inner, env),
            E::Path(local, _) => env
                .values
                .get(local)
                .cloned()
                .ok_or_else(|| format!("const fn 聚合返回时找不到局部 `{local}`")),
            E::Field { base, name, .. } => {
                let b = self.agg_get_place(base, env)?;
                self.agg_get_field(&b, name)
            }
            E::Index { base, index, .. } => {
                let b = self.agg_get_place(base, env)?;
                let ix = subst_len_locals(index, &env.values);
                let ix = self.agg_reduce_expr(&ix, 0)?;
                let idx = self.eval_len_index_int(&ix, &mut Vec::new(), 0)?;
                self.agg_get_index(&b, idx)
            }
            _ => Err(
                "const fn 聚合返回时暂只支持局部变量/字段/常量下标的读取（解引用等暂不支持）"
                    .to_string(),
            ),
        }
    }

    fn agg_set_place(
        &self,
        place: &ast::Expr,
        new_expr: ast::Expr,
        env: &mut LenLocals,
    ) -> Result<(), String> {
        use ast::Expr as E;
        match place {
            E::Paren(inner) => self.agg_set_place(inner, new_expr, env),
            E::Path(local, _) => {
                if env.assign(local, new_expr) {
                    Ok(())
                } else {
                    Err(format!(
                        "const fn 聚合返回时不能给 `{local}` 赋值（只支持局部变量/参数）"
                    ))
                }
            }
            E::Field { base, name, .. } => {
                let b = self.agg_get_place(base, env)?;
                let updated = self.agg_set_field(&b, name, new_expr)?;
                self.agg_set_place(base, updated, env)
            }
            E::Index { base, index, .. } => {
                let b = self.agg_get_place(base, env)?;
                let ix = subst_len_locals(index, &env.values);
                let ix = self.agg_reduce_expr(&ix, 0)?;
                let idx = self.eval_len_index_int(&ix, &mut Vec::new(), 0)?;
                let updated = self.agg_set_index(&b, idx, new_expr)?;
                self.agg_set_place(base, updated, env)
            }
            _ => Err(
                "const fn 聚合返回时暂只支持局部变量/字段/常量下标赋值（解引用等暂不支持）"
                    .to_string(),
            ),
        }
    }

    /// 2027-01-02 GL-11a：聚合返回 const fn 的 `let` 初值（代入局部、归约字段/下标，
    /// 并展开返回聚合的 const fn）。
    fn agg_value_expr(&self, init: &ast::Expr, env: &LenLocals) -> Result<ast::Expr, String> {
        use ast::Expr as E;
        let e = subst_len_locals(init, &env.values);
        let mut e = self.agg_reduce_expr(&e, 0)?;
        for _ in 0..16 {
            if let E::Call { callee, args, .. } = &e {
                let E::Path(fname, _) = callee.as_ref() else {
                    break;
                };
                if self.struct_asts.contains_key(fname) || !self.const_fn_asts.contains_key(fname) {
                    break;
                }
                let (_, rexpr) = self.const_fn_aggregate_return(fname, args)?;
                e = rexpr;
                continue;
            }
            break;
        }
        self.agg_reduce_expr(&e, 0)
    }

    /// 2027-01-02 GL-11a：把模式绑定到聚合表达式（标识符/`_`/嵌套元组）。
    fn agg_bind_pat(
        &self,
        pat: &ast::Pat,
        value: ast::Expr,
        env: &mut LenLocals,
    ) -> Result<(), String> {
        match pat {
            ast::Pat::Ident { name, .. } => {
                env.declare(name.clone(), value);
                Ok(())
            }
            ast::Pat::Wild => Ok(()),
            ast::Pat::Tuple { elems, .. } => {
                let value = self.agg_resolve_expr(&value)?;
                let ast::Expr::Tuple { elems: vals, .. } = value else {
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
                    self.agg_bind_pat(p, v, env)?;
                }
                Ok(())
            }
            // 2027-01-02 GL-11a：结构体解构 `let Pair { a, b } = p` / `let Wrap(x, _) = w`
            // （含 `字段: 模式` 重命名/嵌套）。
            ast::Pat::Struct {
                name, tuple, elems, ..
            } => {
                use ast::Expr as E;
                let value = self.agg_resolve_expr(&value)?;
                let E::Call { callee, args, .. } = &value else {
                    return Err(format!(
                        "const fn 聚合返回时结构体解构的初值不是 `{name}(...)` 构造（暂只支持结构体构造/返回结构体的 const fn）"
                    ));
                };
                let E::Path(sname, _) = callee.as_ref() else {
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
                        self.agg_bind_pat(p, v, env)?;
                    }
                } else {
                    let Some(decl) = self.struct_asts.get(name) else {
                        return Err(format!("`{name}` 不是结构体，不能解构"));
                    };
                    let fields: Vec<String> = decl.fields.iter().map(|f| f.name.clone()).collect();
                    for elem in elems {
                        match elem {
                            ast::Pat::Ident { .. } | ast::Pat::Field { .. } | ast::Pat::Wild => {}
                            _ => {
                                return Err(
                                    "const fn 聚合返回时具名结构体解构的元素暂只支持字段名/`字段: 模式`/`_`"
                                        .to_string(),
                                )
                            }
                        }
                        let (field, pat) = match elem {
                            ast::Pat::Ident { name, .. } => (name.as_str(), elem),
                            ast::Pat::Field { name, pat, .. } => (name.as_str(), pat.as_ref()),
                            ast::Pat::Wild => continue,
                            _ => unreachable!(),
                        };
                        let Some(idx) = fields.iter().position(|f| f == field) else {
                            return Err(format!("结构体 `{name}` 没有字段 `{field}`"));
                        };
                        self.agg_bind_pat(pat, args[idx].clone(), env)?;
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
        pat: &ast::MatchPat,
        value: &ast::Expr,
    ) -> Result<Option<HashMap<String, ast::Expr>>, String> {
        use ast::Expr as E;
        match pat {
            ast::MatchPat::Wild => Ok(Some(HashMap::new())),
            ast::MatchPat::Variant { path, bindings, .. } => {
                let enum_variant = match value {
                    E::Variant { path: vpath, .. } => Some((vpath, Vec::<ast::Expr>::new())),
                    E::Call { callee, args, .. } => match callee.as_ref() {
                        E::Variant { path: vpath, .. } => Some((vpath, args.clone())),
                        _ => None,
                    },
                    _ => None,
                };
                let Some((vpath, vargs)) = enum_variant else {
                    return Ok(None);
                };
                if path != vpath {
                    return Ok(None);
                }
                if bindings.len() != vargs.len() {
                    return Err(format!(
                        "枚举变体模式有 {} 个载荷绑定，却匹配 {} 个实参",
                        bindings.len(),
                        vargs.len()
                    ));
                }
                let mut map = HashMap::new();
                for (b, a) in bindings.iter().zip(vargs.iter()) {
                    if let Some(name) = b {
                        map.insert(name.clone(), a.clone());
                    }
                }
                Ok(Some(map))
            }
            ast::MatchPat::GenericVariant { .. } => Err(
                "const 聚合的 match/if let/let else 暂不支持泛型枚举模式（mono 之后应已实例化）"
                    .to_string(),
            ),
            ast::MatchPat::Bool { value: want, .. } => {
                let v = self.eval_agg_scalar(value, 0)?;
                Ok(match v {
                    LenVal::Bool(b) if b == *want => Some(HashMap::new()),
                    _ => None,
                })
            }
            ast::MatchPat::Char { value: want, .. } => {
                let v = self.eval_agg_scalar(value, 0)?;
                Ok(match v {
                    LenVal::Char(c) if c == *want => Some(HashMap::new()),
                    _ => None,
                })
            }
            ast::MatchPat::Int {
                value: want,
                negative,
                ..
            } => {
                let v = self.eval_agg_scalar(value, 0)?;
                let p = if *negative {
                    want.wrapping_neg()
                } else {
                    *want
                };
                Ok(match v {
                    LenVal::Int(x) if x == p => Some(HashMap::new()),
                    _ => None,
                })
            }
            // GL-04f（2027-01-02）：解构模式——按聚合构造绑定（元组/结构体/元组结构体/嵌套）。
            ast::MatchPat::Destructure { pat, .. } => {
                let resolved = self.agg_resolve_expr(value)?;
                let mut env = LenLocals::new();
                self.agg_bind_pat(pat, resolved, &mut env)?;
                Ok(Some(env.values))
            }
            ast::MatchPat::Error => Err("match 模式有语法错误，无法求值".to_string()),
        }
    }

    /// 2027-01-02 GL-11a：`for v in <数组>` 的迭代数组元素（数组字面量/重复数组/顶层 const 数组）。
    fn agg_array_elems(&self, e: &ast::Expr) -> Result<Vec<ast::Expr>, String> {
        use ast::Expr as E;
        let mut e = e.clone();
        // 2027-01-02 GL-11a：for-each 的 `&arr`/`&mut arr`（Copy 元素按值遍历，与常规求值一致）
        // 先剥掉括号/引用外壳，再解析 const 数组/字面量/重复。
        loop {
            match &e {
                E::Paren(inner) => e = (**inner).clone(),
                E::Unary {
                    op: ast::UnOp::Ref | ast::UnOp::RefMut,
                    expr,
                    ..
                } => e = (**expr).clone(),
                _ => break,
            }
        }
        // 2027-01-02 GL-11a：数组切片 `arr[a..b]`/`arr[..]`/`&arr[a..]`——先取基数组元素再按范围截取。
        if let E::Slice {
            base, start, end, ..
        } = &e
        {
            let elems = self.agg_array_elems(base)?;
            let len = elems.len() as u64;
            let s = match start {
                Some(x) => self.eval_len_index_int(x, &mut Vec::new(), 0)?,
                None => 0,
            };
            let t = match end {
                Some(x) => self.eval_len_index_int(x, &mut Vec::new(), 0)?,
                None => len,
            };
            if s > t || t > len {
                return Err(format!(
                    "const fn 的 for-each 切片范围 {s}..{t} 越界（数组长度 {len}）"
                ));
            }
            return Ok(elems[s as usize..t as usize].to_vec());
        }
        for _ in 0..16 {
            if let E::Path(n, _) = &e {
                if let Some((_, init)) = self.const_asts.get(n) {
                    e = init.clone();
                    continue;
                }
            }
            break;
        }
        for _ in 0..16 {
            if let E::Call { callee, args, .. } = &e {
                let E::Path(fname, _) = callee.as_ref() else {
                    break;
                };
                if self.struct_asts.contains_key(fname) || !self.const_fn_asts.contains_key(fname) {
                    break;
                }
                let (_, rexpr) = self.const_fn_aggregate_return(fname, args)?;
                e = rexpr;
                continue;
            }
            break;
        }
        match &e {
            E::ArrayLit { elems, .. } => Ok(elems.clone()),
            E::Repeat { value, count, .. } => {
                let n = self.eval_len_index_int(count, &mut Vec::new(), 0)?;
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
    fn aggregate_block(
        &self,
        name: &str,
        block: &ast::Block,
        env: &mut LenLocals,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<AggFlow, String> {
        if depth > 16 {
            return Err(format!("const fn `{name}` 返回聚合的分支嵌套过深"));
        }
        env.push_scope();
        let mut flow = AggFlow::Normal;
        for stmt in &block.stmts {
            match self.aggregate_stmt(name, stmt, env, depth, fuel) {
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
                let e = subst_len_locals(tail, &env.values);
                let e = self.agg_reduce_expr(&e, 0)?;
                flow = AggFlow::Value(e);
            }
        }
        env.pop_scope();
        Ok(flow)
    }

    fn aggregate_stmt(
        &self,
        name: &str,
        stmt: &ast::Stmt,
        env: &mut LenLocals,
        depth: u8,
        fuel: &mut u32,
    ) -> Result<AggFlow, String> {
        match stmt {
            ast::Stmt::Let {
                pat,
                init: Some(init),
                ..
            } => {
                match pat {
                    ast::Pat::Ident { name: local, .. } => {
                        let e = subst_len_locals(init, &env.values);
                        let e = self.agg_reduce_expr(&e, 0)?;
                        env.declare(local.clone(), e);
                    }
                    _ => {
                        let v = self.agg_value_expr(init, env)?;
                        self.agg_bind_pat(pat, v, env)?;
                    }
                }
                Ok(AggFlow::Normal)
            }
            ast::Stmt::Return { value: Some(e), .. } => {
                let e = subst_len_locals(e, &env.values);
                Ok(AggFlow::Value(self.agg_reduce_expr(&e, 0)?))
            }
            ast::Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                let ce = subst_len_locals(cond, &env.values);
                let ce = self.agg_reduce_expr(&ce, 0)?;
                let b = self.eval_agg_cond(&ce)?;
                if b {
                    self.aggregate_block(name, then, env, depth + 1, fuel)
                } else if let Some(other) = otherwise {
                    self.aggregate_stmt(name, other, env, depth + 1, fuel)
                } else {
                    Ok(AggFlow::Normal)
                }
            }
            ast::Stmt::While { cond, body, .. } => {
                loop {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    let ce = subst_len_locals(cond, &env.values);
                    let ce = self.agg_reduce_expr(&ce, 0)?;
                    if !self.eval_agg_cond(&ce)? {
                        break;
                    }
                    match self.aggregate_block(name, body, env, depth + 1, fuel)? {
                        AggFlow::Normal => {}
                        AggFlow::Continue => continue,
                        AggFlow::Break => break,
                        AggFlow::Value(v) => return Ok(AggFlow::Value(v)),
                    }
                }
                Ok(AggFlow::Normal)
            }
            ast::Stmt::Loop { body, .. } => {
                loop {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    match self.aggregate_block(name, body, env, depth + 1, fuel)? {
                        AggFlow::Normal => {}
                        AggFlow::Continue => continue,
                        AggFlow::Break => break,
                        AggFlow::Value(v) => return Ok(AggFlow::Value(v)),
                    }
                }
                Ok(AggFlow::Normal)
            }
            ast::Stmt::For {
                var, start, end, body, ..
            } => {
                let se = subst_len_locals(start, &env.values);
                let ee = subst_len_locals(end, &env.values);
                let se = self.agg_reduce_expr(&se, 0)?;
                let ee = self.agg_reduce_expr(&ee, 0)?;
                let mut i = self.eval_len_index_int(&se, &mut Vec::new(), 0)?;
                let e = self.eval_len_index_int(&ee, &mut Vec::new(), 0)?;
                let span = start.span();
                while i < e {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    env.push_scope();
                    env.declare(
                        var.clone(),
                        ast::Expr::Int {
                            value: i,
                            suffix: None,
                            span,
                        },
                    );
                    let flow = self.aggregate_block(name, body, env, depth + 1, fuel);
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
            ast::Stmt::ForEach {
                var, iter, body, ..
            } => {
                let e = subst_len_locals(iter, &env.values);
                let e = self.agg_reduce_expr(&e, 0)?;
                let elems = self.agg_array_elems(&e)?;
                for elem in elems {
                    if *fuel == 0 {
                        return Err("const fn 循环迭代次数超过预算（4096）".to_string());
                    }
                    *fuel -= 1;
                    env.push_scope();
                    env.declare(var.clone(), elem);
                    let flow = self.aggregate_block(name, body, env, depth + 1, fuel);
                    env.pop_scope();
                    match flow? {
                        AggFlow::Normal | AggFlow::Continue => {}
                        AggFlow::Break => break,
                        AggFlow::Value(v) => return Ok(AggFlow::Value(v)),
                    }
                }
                Ok(AggFlow::Normal)
            }
            ast::Stmt::Unsafe { body, .. } | ast::Stmt::Unchecked { body, .. } => {
                self.aggregate_block(name, body, env, depth + 1, fuel)
            }
            ast::Stmt::Break(_) => Ok(AggFlow::Break),
            ast::Stmt::Continue(_) => Ok(AggFlow::Continue),
            ast::Stmt::Assign { place, value, .. } => {
                let e = subst_len_locals(value, &env.values);
                let e = self.agg_reduce_expr(&e, 0)?;
                if let ast::Expr::Path(local, _) = place {
                    if !env.assign(local, e) {
                        return Err(format!(
                            "const fn 聚合返回时不能给 `{local}` 赋值（只支持局部变量/参数）"
                        ));
                    }
                } else {
                    self.agg_set_place(place, e, env)?;
                }
                Ok(AggFlow::Normal)
            }
            ast::Stmt::AssignOp {
                place,
                op,
                value,
                span,
            } => {
                if let ast::Expr::Path(local, _) = place {
                    if !env.values.contains_key(local) {
                        return Err(format!(
                            "const fn 聚合返回时不能给 `{local}` 赋值（只支持局部变量/参数）"
                        ));
                    }
                    let bin = ast::Expr::Binary {
                        op: *op,
                        lhs: Box::new(ast::Expr::Path(local.clone(), *span)),
                        rhs: Box::new(value.clone()),
                        span: *span,
                    };
                    let e = subst_len_locals(&bin, &env.values);
                    let e = self.agg_reduce_expr(&e, 0)?;
                    env.assign(local, e);
                } else {
                    let old = self.agg_get_place(place, env)?;
                    let val = subst_len_locals(value, &env.values);
                    let val = self.agg_reduce_expr(&val, 0)?;
                    let bin = ast::Expr::Binary {
                        op: *op,
                        lhs: Box::new(old),
                        rhs: Box::new(val),
                        span: *span,
                    };
                    let bin = self.agg_reduce_expr(&bin, 0)?;
                    let v = self.eval_len_index_int(&bin, &mut Vec::new(), 0)?;
                    let lit = ast::Expr::Int {
                        value: v,
                        suffix: None,
                        span: *span,
                    };
                    self.agg_set_place(place, lit, env)?;
                }
                Ok(AggFlow::Normal)
            }
            ast::Stmt::Expr(e) | ast::Stmt::Semi(e) => {
                self.eval_agg_assert(e, env)?;
                Ok(AggFlow::Normal)
            }
            ast::Stmt::IfLet {
                pat,
                scrutinee,
                guard,
                then,
                otherwise,
                ..
            } => {
                let e = subst_len_locals(scrutinee, &env.values);
                let e = self.agg_resolve_expr(&e)?;
                let matched = self.agg_match_pattern(pat, &e)?;
                if let Some(bindings) = matched {
                    let guard_ok = match guard {
                        Some(g) => {
                            let g = subst_len_locals(g, &env.values);
                            let g = subst_len_locals(&g, &bindings);
                            let g = self.agg_reduce_expr(&g, 0)?;
                            self.eval_agg_cond(&g)?
                        }
                        None => true,
                    };
                    if guard_ok {
                        env.push_scope();
                        for (bind_name, v) in bindings {
                            env.declare(bind_name, v);
                        }
                        let flow = self.aggregate_block(name, then, env, depth + 1, fuel);
                        env.pop_scope();
                        return flow;
                    }
                }
                if let Some(other) = otherwise {
                    self.aggregate_stmt(name, other, env, depth + 1, fuel)
                } else {
                    Ok(AggFlow::Normal)
                }
            }
            ast::Stmt::LetElse {
                pat,
                init,
                guard,
                else_block,
                ..
            } => {
                let e = subst_len_locals(init, &env.values);
                let e = self.agg_resolve_expr(&e)?;
                let mut matched = self.agg_match_pattern(pat, &e)?;
                if let (Some(bindings), Some(g)) = (&matched, guard) {
                    let g = subst_len_locals(g, &env.values);
                    let g = subst_len_locals(&g, bindings);
                    let g = self.agg_reduce_expr(&g, 0)?;
                    match self.eval_agg_cond(&g) {
                        Ok(true) => {}
                        Ok(false) => matched = None,
                        Err(why) => {
                            return Err(format!(
                                "const fn 的 let ... else 守卫条件无法求值：{why}"
                            ))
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
                        self.aggregate_block(name, else_block, env, depth + 1, fuel)?;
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

    /// 2027-01-02 GL-11a：聚合返回 const fn 的 `if` 条件（`&self`）——bool 字面量/常量、
    /// `!`、`&&`/`||` 与整数比较（两侧用既有整数常量求值）；其它条件形式明确报错。
    fn eval_agg_cond(&self, expr: &ast::Expr) -> Result<bool, String> {
        use ast::Expr as E;
        match expr {
            E::Bool(b, _) => Ok(*b),
            E::Paren(inner) => self.eval_agg_cond(inner),
            E::Path(n, _) => match self.const_asts.get(n) {
                Some((ty, init))
                    if matches!(ty, ast::Type::Scalar(ast::ScalarTy::Bool)) =>
                {
                    self.eval_agg_cond(init)
                }
                _ => Err(format!(
                    "const fn 聚合返回的 `if` 条件里 `{n}` 不是 bool 常量（暂只支持 bool 字面量/参数、`!`、`&&`/`||` 与整数比较）"
                )),
            },
            E::Unary {
                op: ast::UnOp::Not,
                expr,
                ..
            } => Ok(!self.eval_agg_cond(expr)?),
            E::Binary { op, lhs, rhs, .. } => match op {
                ast::BinOp::And => Ok(self.eval_agg_cond(lhs)? && self.eval_agg_cond(rhs)?),
                ast::BinOp::Or => Ok(self.eval_agg_cond(lhs)? || self.eval_agg_cond(rhs)?),
                ast::BinOp::Eq
                | ast::BinOp::Ne
                | ast::BinOp::Lt
                | ast::BinOp::Le
                | ast::BinOp::Gt
                | ast::BinOp::Ge => {
                    let l = self.eval_len_index_int(lhs, &mut Vec::new(), 0)?;
                    let r = self.eval_len_index_int(rhs, &mut Vec::new(), 0)?;
                    Ok(match op {
                        ast::BinOp::Eq => l == r,
                        ast::BinOp::Ne => l != r,
                        ast::BinOp::Lt => l < r,
                        ast::BinOp::Le => l <= r,
                        ast::BinOp::Gt => l > r,
                        _ => l >= r,
                    })
                }
                _ => Err(
                    "const fn 聚合返回的 `if` 条件暂只支持 bool 字面量/参数、`!`、`&&`/`||` 与整数比较"
                        .to_string(),
                ),
            },
            _ => Err(
                "const fn 聚合返回的 `if` 条件暂只支持 bool 字面量/参数、`!`、`&&`/`||` 与整数比较"
                    .to_string(),
            ),
        }
    }

    /// 2027-01-02 GL-11a：聚合返回 const fn 符号求值里的 `assert(cond[, msg])` 语句。
    fn eval_agg_assert(&self, e: &ast::Expr, env: &LenLocals) -> Result<(), String> {
        use ast::Expr as E;
        let e = subst_len_locals(e, &env.values);
        let e = self.agg_reduce_expr(&e, 0)?;
        let E::Call { callee, args, .. } = &e else {
            return Err(
                "const fn 里暂只支持 `assert(cond)`、`assert_eq(a, b)`、`assert_ne(a, b)` 表达式语句"
                    .to_string(),
            );
        };
        let E::Path(name, _) = callee.as_ref() else {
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
            let l = self.eval_agg_scalar(&args[0], 0)?;
            let r = self.eval_agg_scalar(&args[1], 0)?;
            let eq = l == r;
            let ok = if name == "assert_eq" { eq } else { !eq };
            if ok {
                return Ok(());
            }
            let detail = if args.len() == 3 {
                match &args[2] {
                    E::Str(s, _) => format!("；消息：{s}"),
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
        let cond = self
            .eval_agg_cond(&args[0])
            .map_err(|why| format!("const fn 的 `assert` 条件无法求值：{why}"))?;
        if cond {
            return Ok(());
        }
        let detail = if args.len() == 2 {
            match &args[1] {
                E::Str(s, _) => format!("；消息：{s}"),
                _ => "；消息不是字符串字面量（v1 仅支持字面量消息）".to_string(),
            }
        } else {
            String::new()
        };
        Err(format!(
            "编译期断言失败：`assert(条件)` 的条件求值为 false{detail}"
        ))
    }

    /// 若聚合初值是返回聚合的 const fn 调用，展开为返回表达式（最多 16 层；直接结构体构造保持）。
    fn expand_const_aggregate_call(
        &self,
        base_ty: &ast::Type,
        init: &ast::Expr,
    ) -> Result<(ast::Type, ast::Expr), String> {
        use ast::Expr as E;
        let mut ty = base_ty.clone();
        let mut init = init.clone();
        for _ in 0..16 {
            if let E::Call { callee, args, .. } = &init {
                let E::Path(fname, _) = callee.as_ref() else {
                    break;
                };
                let direct_ctor = matches!(&ty, ast::Type::Named(n) if n == fname);
                if direct_ctor || !self.const_fn_asts.contains_key(fname) {
                    break;
                }
                let (rty, rexpr) = self.const_fn_aggregate_return(fname, args)?;
                ty = rty;
                init = rexpr;
                continue;
            }
            if let E::Match {
                scrutinee, arms, ..
            } = &init
            {
                // 2027-01-02 GL-11a：枚举构造的 match（`Enum::Variant` / `Enum::Variant(payload)`）——
                // 先解开 const 别名并展开返回枚举的 const fn，再按变体匹配并绑定载荷；
                // 标量 scrutinee 仍走下方标量字面量匹配。
                let scrut = self.agg_resolve_expr(scrutinee)?;
                let enum_variant = match &scrut {
                    E::Variant { path, .. } => Some((path.clone(), Vec::<ast::Expr>::new())),
                    E::Call { callee, args, .. } => match callee.as_ref() {
                        E::Variant { path, .. } => Some((path.clone(), args.clone())),
                        _ => None,
                    },
                    _ => None,
                };
                let mut chosen: Option<ast::Expr> = None;
                if let Some((vpath, vargs)) = enum_variant {
                    for arm in arms {
                        let (matched, bindings): (bool, HashMap<String, ast::Expr>) = match &arm.pat
                        {
                            ast::MatchPat::Wild => (true, HashMap::new()),
                            ast::MatchPat::Variant { path, bindings, .. } => {
                                if *path != vpath {
                                    (false, HashMap::new())
                                } else if bindings.len() != vargs.len() {
                                    return Err(format!(
                                        "枚举变体模式有 {} 个载荷绑定，却匹配 {} 个实参",
                                        bindings.len(),
                                        vargs.len()
                                    ));
                                } else {
                                    let mut map = HashMap::new();
                                    for (b, a) in bindings.iter().zip(vargs.iter()) {
                                        if let Some(name) = b {
                                            map.insert(name.clone(), a.clone());
                                        }
                                    }
                                    (true, map)
                                }
                            }
                            ast::MatchPat::GenericVariant { .. } => return Err(
                                "const 聚合的 match 暂不支持泛型枚举模式（mono 之后应已实例化）"
                                    .to_string(),
                            ),
                            ast::MatchPat::Int { .. }
                            | ast::MatchPat::Bool { .. }
                            | ast::MatchPat::Char { .. } => (false, HashMap::new()),
                            ast::MatchPat::Destructure { .. } => {
                                return Err("const 聚合的 match 暂不支持元组/结构体/Box 解构模式"
                                    .to_string())
                            }
                            ast::MatchPat::Error => {
                                return Err("match 模式有语法错误，无法求值".to_string())
                            }
                        };
                        if !matched {
                            continue;
                        }
                        if let Some(guard) = &arm.guard {
                            let g = subst_len_locals(guard, &bindings);
                            if !self.eval_agg_cond(&g)? {
                                continue;
                            }
                        }
                        chosen = Some(subst_len_locals(&arm.body, &bindings));
                        break;
                    }
                } else {
                    let sv = self.eval_agg_scalar(&scrut, 0)?;
                    for arm in arms {
                        let matched = match (&arm.pat, &sv) {
                            (ast::MatchPat::Wild, _) => true,
                            (ast::MatchPat::Bool { value, .. }, LenVal::Bool(b)) => {
                                *value == *b
                            }
                            (ast::MatchPat::Char { value, .. }, LenVal::Char(c)) => *value == *c,
                            (ast::MatchPat::Int {
                                value, negative, ..
                            }, LenVal::Int(v)) => {
                                let p = if *negative {
                                    value.wrapping_neg()
                                } else {
                                    *value
                                };
                                p == *v
                            }
                            (ast::MatchPat::Int { .. }, _)
                            | (ast::MatchPat::Bool { .. }, _)
                            | (ast::MatchPat::Char { .. }, _) => false,
                            (
                                ast::MatchPat::Variant { .. }
                                | ast::MatchPat::GenericVariant { .. },
                                _,
                            ) => {
                                return Err(
                                    "const 聚合的 match：模式是枚举变体，但被匹配值不是枚举构造（暂不支持）"
                                        .to_string(),
                                )
                            }
                            (ast::MatchPat::Destructure { .. }, _) => {
                                return Err(
                                    "const 聚合的 match 暂不支持元组/结构体/Box 解构模式"
                                        .to_string(),
                                )
                            }
                            (ast::MatchPat::Error, _) => {
                                return Err("match 模式有语法错误，无法求值".to_string())
                            }
                        };
                        if !matched {
                            continue;
                        }
                        if let Some(guard) = &arm.guard {
                            if !self.eval_agg_cond(guard)? {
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
        Ok((ty, init))
    }

    /// 2027-01-02 GL-11a：聚合返回 const fn 的 `match` 标量 scrutinee 求值（`&self`）。
    fn eval_agg_scalar(&self, e: &ast::Expr, depth: u8) -> Result<LenVal, String> {
        use ast::Expr as E;
        if depth > 16 {
            return Err("const fn 聚合返回的 match 嵌套过深".to_string());
        }
        match e {
            E::Bool(b, _) => Ok(LenVal::Bool(*b)),
            E::Char(c, _) => Ok(LenVal::Char(*c)),
            E::Paren(inner) => self.eval_agg_scalar(inner, depth + 1),
            E::Path(n, s) => {
                if let Some((ty, init)) = self.const_asts.get(n) {
                    match ty {
                        ast::Type::Scalar(ast::ScalarTy::Bool) => {
                            Ok(LenVal::Bool(self.eval_agg_cond(init)?))
                        }
                        ast::Type::Scalar(ast::ScalarTy::Char) => {
                            self.eval_agg_scalar(init, depth + 1)
                        }
                        _ => Ok(LenVal::Int(self.eval_len_index_int(
                            &E::Path(n.clone(), *s),
                            &mut Vec::new(),
                            0,
                        )?)),
                    }
                } else {
                    Err(format!("const fn 聚合返回的 match 里找不到常量 `{n}`"))
                }
            }
            E::Int { .. } => Ok(LenVal::Int(self.eval_len_index_int(
                e,
                &mut Vec::new(),
                0,
            )?)),
            E::Unary { .. } | E::Binary { .. } | E::Cast { .. } => {
                let inferred = self.infer_len_expr_ty(e).map_err(|x| x.msg())?;
                match inferred {
                    Some(LenTy::Bool) => Ok(LenVal::Bool(self.eval_agg_cond(e)?)),
                    Some(LenTy::Int { .. }) | None => Ok(LenVal::Int(
                        self.eval_len_index_int(e, &mut Vec::new(), 0)?,
                    )),
                    Some(other) => Err(format!(
                        "const fn 聚合返回的 match 条件暂不支持 {} 类型",
                        len_ty_name(&other)
                    )),
                }
            }
            _ => Err(
                "const fn 聚合返回的 match 条件暂只支持标量字面量、常量名、括号与整数/比较/逻辑表达式"
                    .to_string(),
            ),
        }
    }

    /// 从 `(根常量名, 基类型, 基初值)` 取一个字段（元组下标或结构体字段名）。
    fn len_const_field_of(
        &self,
        root: &str,
        base_ty: &ast::Type,
        base_init: &ast::Expr,
        field: &str,
    ) -> Result<(ast::Type, ast::Expr), String> {
        use ast::Expr as E;
        let (expanded_ty, expanded_init) = self.expand_const_aggregate_call(base_ty, base_init)?;
        let base_ty = &expanded_ty;
        let base_init = &expanded_init;
        match base_ty {
            ast::Type::Tuple(items) => {
                let idx: usize = field.parse().map_err(|_| {
                    format!("`{root}.{field}`：元组字段必须是 0 基下标（如 `{root}.0`）")
                })?;
                let Some(item_ty) = items.get(idx).cloned() else {
                    return Err(format!(
                        "常量 `{root}` 的元组没有字段 `.{idx}`（长度 {}）",
                        items.len()
                    ));
                };
                let E::Tuple { elems, .. } = base_init else {
                    return Err(format!(
                        "常量 `{root}` 的初值不是直接元组字面量（长度上下文只支持直接元组 `(a, b, …)`）"
                    ));
                };
                let Some(elem) = elems.get(idx).cloned() else {
                    return Err(format!(
                        "常量 `{root}` 的初值元组缺少字段 `.{idx}`（初值元数 {}）",
                        elems.len()
                    ));
                };
                Ok((item_ty, elem))
            }
            ast::Type::Named(struct_name) => {
                let Some(decl) = self.struct_asts.get(struct_name).cloned() else {
                    return Err(format!(
                        "常量 `{root}` 的类型 `{struct_name}` 不是结构体；长度表达式只支持 `const` 元组/结构体字段"
                    ));
                };
                let Some(idx) = decl.fields.iter().position(|f| f.name == field) else {
                    return Err(format!("结构体 `{struct_name}` 没有字段 `{field}`"));
                };
                let field_ty = decl.fields[idx].ty.clone();
                let E::Call { callee, args, .. } = base_init else {
                    return Err(format!(
                        "常量 `{root}` 的初值不是结构体构造 `{struct_name}(..)`（长度上下文只支持直接构造）"
                    ));
                };
                if !matches!(callee.as_ref(), E::Path(cn, _) if cn == struct_name) {
                    return Err(format!(
                        "常量 `{root}` 的初值不是结构体构造 `{struct_name}(..)`（长度上下文只支持直接构造）"
                    ));
                }
                let Some(arg) = args.get(idx).cloned() else {
                    return Err(format!(
                        "常量 `{root}` 的结构体构造缺少字段 `{field}` 的实参（实参 {} 个）",
                        args.len()
                    ));
                };
                Ok((field_ty, arg))
            }
            other => Err(format!(
                "常量 `{root}` 的类型是 {}，不是元组/结构体；长度表达式只支持 `const` 聚合字段",
                ast_type_name(other)
            )),
        }
    }

    /// GL-11a：仅取常量聚合/下标表达式的类型（`&self`；不取值、不判越界——供 `infer_len_expr_ty`
    /// 在类型阶段确定 `A[i]` 的元素类型；取值/越界由求值阶段报）。
    fn len_expr_const_type(&self, expr: &ast::Expr) -> Result<ast::Type, String> {
        use ast::Expr as E;
        match expr {
            E::Paren(inner) => self.len_expr_const_type(inner),
            E::Path(name, _) => self.len_const_value(name, 0).map(|(ty, _)| ty),
            E::Field { base, name, .. } => {
                let bty = self.len_expr_const_type(base)?;
                match &bty {
                    ast::Type::Tuple(items) => {
                        let idx: usize = name.parse().map_err(|_| {
                            format!("`{name}`：元组字段必须是 0 基下标（如 `T.0`）")
                        })?;
                        items
                            .get(idx)
                            .cloned()
                            .ok_or_else(|| format!("元组没有字段 `.{idx}`（长度 {}）", items.len()))
                    }
                    ast::Type::Named(struct_name) => {
                        let Some(decl) = self.struct_asts.get(struct_name) else {
                            return Err(format!(
                                "常量 `{struct_name}` 的类型不是结构体；长度表达式只支持 `const` 元组/结构体字段与数组下标"
                            ));
                        };
                        decl.fields
                            .iter()
                            .find(|f| f.name == *name)
                            .map(|f| f.ty.clone())
                            .ok_or_else(|| format!("结构体 `{struct_name}` 没有字段 `{name}`"))
                    }
                    other => Err(format!(
                        "类型 {} 不是元组/结构体；长度表达式只支持 `const` 聚合字段",
                        ast_type_name(other)
                    )),
                }
            }
            E::Index { base, .. } => {
                let bty = self.len_expr_const_type(base)?;
                match bty {
                    ast::Type::Array { elem, .. } => Ok(*elem),
                    other => Err(format!(
                        "类型 {} 不是数组；长度表达式只支持对 `const` 数组下标",
                        ast_type_name(&other)
                    )),
                }
            }
            // 2027-01-02 GL-11a：const fn 调用结果的聚合字段/数组下标（`mk(..).a`/`mkarr(..)[i]`）。
            E::Call { callee, .. } => {
                let E::Path(name, _) = callee.as_ref() else {
                    return Err(
                        "长度表达式的类型只支持直接调用 const fn（方法/函数指针调用不支持）"
                            .to_string(),
                    );
                };
                let Some(f) = self.const_fn_asts.get(name) else {
                    return Err(format!(
                        "`{name}` 不是本文件可调用的非泛型 const fn（长度表达式暂不支持普通/泛型函数/方法调用）"
                    ));
                };
                f.ret.clone().ok_or_else(|| {
                    format!("const fn `{name}` 没有返回类型，不能用于聚合字段/下标")
                })
            }
            _ => Err(
                "长度表达式的字段/下标访问只支持 `const` 元组/结构体字段与数组下标（`T.1`/`S.x`/`A[1]`/嵌套/别名）"
                    .to_string(),
            ),
        }
    }

    /// GL-11a：从 `(根常量名, 基类型, 基初值)` 取一个数组下标（`A[1]`/`A[I]`/嵌套数组/别名）。
    /// 下标必须是整数常量且 `0 <= 下标 < 长度`；只支持直接数组初值 `[a, b]` / `[v; N]`。
    fn len_const_index_of(
        &self,
        root: &str,
        base_ty: &ast::Type,
        base_init: &ast::Expr,
        index: &ast::Expr,
        depth: usize,
    ) -> Result<(ast::Type, ast::Expr), String> {
        use ast::Expr as E;
        if depth > 32 {
            return Err("数组下标表达式过深或存在循环".to_string());
        }
        let (expanded_ty, expanded_init) = self.expand_const_aggregate_call(base_ty, base_init)?;
        let base_ty = &expanded_ty;
        let base_init = &expanded_init;
        let ast::Type::Array { elem, .. } = base_ty else {
            return Err(format!(
                "常量 `{root}` 的类型是 {}，不是数组；长度表达式只支持对 `const` 数组下标",
                ast_type_name(base_ty)
            ));
        };
        // 下标必须是整数常量（bool/char/浮点等给出明确类型错误）。
        if let Some(t) = self.infer_len_expr_ty(index).map_err(|e| e.msg())? {
            if !matches!(t, LenTy::Int { .. }) {
                return Err(format!(
                    "数组下标必须是整数常量（实际是 {}）",
                    len_ty_name(&t)
                ));
            }
        }
        let mut visiting = Vec::new();
        let idx = self.eval_len_index_int(index, &mut visiting, depth)?;
        let (alen, elem_ast): (u64, Option<ast::Expr>) = match base_init {
            E::ArrayLit { elems, .. } => (elems.len() as u64, elems.get(idx as usize).cloned()),
            E::Repeat { value, count, .. } => {
                let alen = self.eval_len_index_int(count, &mut Vec::new(), depth)?;
                let elem = if idx < alen {
                    Some((**value).clone())
                } else {
                    None
                };
                (alen, elem)
            }
            _ => {
                return Err(format!(
                    "常量 `{root}` 的初值不是直接数组字面量（长度上下文只支持 `[a, b]` / `[v; N]` 或别名）"
                ))
            }
        };
        if idx >= alen {
            return Err(format!(
                "常量 `{root}[{idx}]` 下标越界（数组长度 {alen}；长度表达式下标必须 < 长度）"
            ));
        }
        let Some(elem_init) = elem_ast else {
            return Err(format!(
                "常量 `{root}` 的初值数组缺少下标 {idx}（元素数 {alen}）"
            ));
        };
        Ok(((**elem).clone(), elem_init))
    }

    /// GL-11a：长度位置数组下标的整数常量求值（纯 `&self`；供 `len_const_aggregate` 在推断/求值共用）。
    /// 支持整数字面量、顶层 `const` 名、括号、一元 `-`、`+ - * / % & | ^ << >>`、整数 `as` 整数、
    /// 聚合字段/下标；bool/char/浮点/比较/逻辑/调用明确报错。返回非负 `u64`。
    fn eval_len_index_int(
        &self,
        expr: &ast::Expr,
        visiting: &mut Vec<String>,
        depth: usize,
    ) -> Result<u64, String> {
        if depth > 32 {
            return Err("数组下标表达式过深或存在循环".to_string());
        }
        let ty = match self.infer_len_expr_ty(expr) {
            Ok(Some(t)) => t,
            Ok(None) => LenTy::Int {
                bits: 64,
                signed: true,
            },
            Err(e) => return Err(e.msg()),
        };
        if !matches!(ty, LenTy::Int { .. }) {
            return Err(format!(
                "数组下标必须是整数常量（实际是 {}）",
                len_ty_name(&ty)
            ));
        }
        let val = self.eval_len_index_val(expr, ty.clone(), visiting, depth)?;
        let LenVal::Int(raw) = val else {
            return Err("数组下标必须是整数常量".to_string());
        };
        let LenTy::Int { bits, signed } = ty else {
            unreachable!()
        };
        if signed {
            let sv = l_types::const_eval::int_sext(raw, bits);
            if sv < 0 {
                return Err(format!("数组下标不能为负：{sv}"));
            }
            Ok(sv as u64)
        } else {
            Ok(raw & l_types::const_eval::int_mask(bits))
        }
    }

    /// `eval_len_index_int` 的纯求值核心（只接受整数表达式；`expected` 由整条表达式类型推断）。
    fn eval_len_index_val(
        &self,
        expr: &ast::Expr,
        expected: LenTy,
        visiting: &mut Vec<String>,
        depth: usize,
    ) -> Result<LenVal, String> {
        use ast::Expr as E;
        if depth > 32 {
            return Err("数组下标表达式过深或存在循环".to_string());
        }
        match expr {
            E::Paren(inner) => self.eval_len_index_val(inner, expected, visiting, depth + 1),
            E::Int { value, .. } => match expected {
                LenTy::Int { bits, .. } => Ok(LenVal::Int(
                    *value & l_types::const_eval::int_mask(bits),
                )),
                _ => Err("整数字面量与数组下标类型不一致".to_string()),
            },
            E::Path(name, _) => {
                let Some((ty, init)) = self.const_asts.get(name).cloned() else {
                    return Err(format!("找不到常量 `{name}`"));
                };
                let Some(target) = self.const_len_ty_of_decl(&ty) else {
                    return Err(format!(
                        "常量 `{name}` 的类型是 {}，不是整数",
                        ast_type_name(&ty)
                    ));
                };
                if target != expected {
                    return Err(format!(
                        "常量 `{name}` 的类型与数组下标上下文不一致（需要显式 `as` 转换）"
                    ));
                }
                if visiting.iter().any(|n| n == name) {
                    return Err(format!("存在循环引用（再次遇到常量 `{name}`）"));
                }
                visiting.push(name.clone());
                let r = self.eval_len_index_val(&init, target, visiting, depth + 1);
                visiting.pop();
                r
            }
            E::Unary {
                op,
                expr: inner,
                ..
            } => match (op, expected.clone()) {
                (ast::UnOp::Neg, LenTy::Int { bits, .. }) => {
                    let LenVal::Int(x) =
                        self.eval_len_index_val(inner, expected, visiting, depth + 1)?
                    else {
                        return Err("`-` 的操作数不是整数常量".to_string());
                    };
                    Ok(LenVal::Int(
                        0u64.wrapping_sub(x) & l_types::const_eval::int_mask(bits),
                    ))
                }
                _ => Err("数组下标只支持整数常量（一元 `-`）".to_string()),
            },
            E::Binary {
                op, lhs, rhs, ..
            } => {
                use ast::BinOp as B;
                let LenTy::Int { bits, signed } = expected else {
                    return Err("数组下标必须是整数常量".to_string());
                };
                use l_types::const_eval::IntOp as I;
                let iop = match op {
                    B::Add => I::Add,
                    B::Sub => I::Sub,
                    B::Mul => I::Mul,
                    B::Div => I::Div,
                    B::Rem => I::Rem,
                    B::BitAnd => I::BitAnd,
                    B::BitOr => I::BitOr,
                    B::BitXor => I::BitXor,
                    B::Shl => I::Shl,
                    B::Shr => I::Shr,
                    _ => {
                        return Err(
                            "数组下标只支持整数算术/位运算/移位（比较/逻辑结果为 bool）".to_string()
                        )
                    }
                };
                let LenVal::Int(a) =
                    self.eval_len_index_val(lhs, expected.clone(), visiting, depth + 1)?
                else {
                    return Err("整数运算的操作数不是整数常量".to_string());
                };
                let LenVal::Int(b) =
                    self.eval_len_index_val(rhs, expected, visiting, depth + 1)?
                else {
                    return Err("整数运算的操作数不是整数常量".to_string());
                };
                l_types::const_eval::int_binop(iop, a, b, bits, signed).map(LenVal::Int)
            }
            E::Cast {
                expr: inner, ty, ..
            } => {
                let Some(LenTy::Int {
                    bits: to_bits, ..
                }) = self.const_len_ty_of_decl(ty)
                else {
                    return Err("数组下标的 `as` 只支持转换到整数类型".to_string());
                };
                let from = match self.infer_len_expr_ty(inner) {
                    Ok(Some(t)) => t,
                    Ok(None) => LenTy::Int {
                        bits: 64,
                        signed: true,
                    },
                    Err(e) => return Err(e.msg()),
                };
                let (from_bits, from_signed) = match &from {
                    LenTy::Int { bits, signed } => (*bits, *signed),
                    _ => {
                        return Err(
                            "数组下标的 `as` 目前只支持整数到整数（bool/char 请先存成 `usize` 常量）"
                                .to_string(),
                        )
                    }
                };
                let LenVal::Int(raw) =
                    self.eval_len_index_val(inner, from, visiting, depth + 1)?
                else {
                    return Err("数组下标的 `as` 操作数不是整数常量".to_string());
                };
                let mask_to = l_types::const_eval::int_mask(to_bits);
                let ext: u64 = if from_signed {
                    l_types::const_eval::int_sext(raw, from_bits) as u64
                } else {
                    raw & l_types::const_eval::int_mask(from_bits)
                };
                Ok(LenVal::Int(ext & mask_to))
            }
            E::Field { .. } | E::Index { .. } => {
                // 聚合字段/下标作下标值（`A[P.i]`、`A[B[0]]`）；复用既有聚合解析（纯 `&self`）。
                let (root, ty, elem) = self.len_const_aggregate(expr, depth + 1)?;
                let Some(target) = self.const_len_ty_of_decl(&ty) else {
                    return Err(format!(
                        "常量 `{root}` 的字段/元素类型是 {}，不是整数",
                        ast_type_name(&ty)
                    ));
                };
                if target != expected {
                    return Err(format!(
                        "常量 `{root}` 的字段/元素类型与数组下标上下文不一致（需要显式 `as` 转换）"
                    ));
                }
                if visiting.iter().any(|n| n == &root) {
                    return Err(format!("存在循环引用（再次遇到常量 `{root}`）"));
                }
                visiting.push(root);
                let r = self.eval_len_index_val(&elem, expected, visiting, depth + 1);
                visiting.pop();
                r
            }
            _ => Err(
                "数组下标必须是整数常量（支持整数字面量/顶层 const/算术/位运算/移位/`as`/聚合字段）"
                    .to_string(),
            ),
        }
    }

    fn lower_scalar(&mut self, s: ScalarTy) -> TyId {
        match s {
            ScalarTy::I8 => self.types.i8(),
            ScalarTy::I16 => self.types.i16(),
            ScalarTy::I32 => self.types.i32(),
            ScalarTy::I64 => self.types.i64(),
            ScalarTy::Isize => self.types.isize(),
            ScalarTy::U8 => self.types.u8(),
            ScalarTy::U16 => self.types.intern(TyData::Int {
                signed: false,
                bits: 16,
            }),
            ScalarTy::U32 => self.types.u32(),
            ScalarTy::U64 => self.types.u64(),
            ScalarTy::Usize => self.types.usize(),
            ScalarTy::F32 => self.types.f32(),
            ScalarTy::F64 => self.types.f64(),
            ScalarTy::Bool => self.types.bool(),
            ScalarTy::Char => self.types.char(),
        }
    }

    // ------------------------------------------------------------------
    // 作用域
    // ------------------------------------------------------------------

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    /// D67 S3：让闭包 `k` 捕获一个来自外层函数的局部（多层闭包逐层穿透）。
    ///
    /// `owner` = 这个局部所属的函数层数（0 = 顶层函数，i+1 = 第 i 个闭包 fn）。
    /// 若局部属于 `k` 的直接外层函数（owner == k），直接进 `k` 的 env；
    /// 若更外层，先让 `k-1` 捕获，再把 `k-1` 的影子局部复制进 `k` 的 env。
    fn ensure_capture(
        &mut self,
        k: usize,
        name: &str,
        _span: Span,
        local: LocalId,
        depth: usize,
        by_mut_requested: bool,
    ) -> LocalId {
        if let Some(d) = self
            .capture_stack
            .get(k)
            .and_then(|caps| caps.iter().find(|d| d.source_local == local))
        {
            return d.new_local;
        }
        let owner = self.closure_floor.iter().filter(|f| **f <= depth).count();
        if owner == k + 1 {
            // 已经在本闭包 fn 里（不是捕获）
            return local;
        }
        let source = if owner == k || k == 0 {
            local
        } else {
            self.ensure_capture(k - 1, name, _span, local, depth, false)
        };
        // B3-R8（FnMut 第二刀）：只要「直接外层函数的局部」就按 `&mut` 引用捕获（Copy 标量与非 Copy
        // owned 值均可）；更外层（影子局部）仍按值快照——避免把栈上影子局部借给会逃逸的内层闭包。
        let by_mut_ref = by_mut_requested && owner == k;
        let id = LocalId(self.next_local);
        self.next_local += 1;
        if let Some(&scope_idx) = self.closure_floor.get(k) {
            if let Some(scope) = self.scopes.get_mut(scope_idx) {
                scope.insert(name.to_string(), id);
            }
        }
        if let Some(caps) = self.capture_stack.get_mut(k) {
            caps.push(CaptureDraft {
                new_local: id,
                source_local: source,
                by_mut_ref,
            });
        }
        self.read_locals.insert(source);
        id
    }

    fn declare(&mut self, name: &str, span: Span) -> LocalId {
        let id = LocalId(self.next_local);
        self.next_local += 1;

        // B4-R2（GAP-25 P0）：旧先 `contains_key` 再 `insert`（每 let 2 次 HashMap 查询/哈希）→
        // 合并成一次 `entry`：占用=重名（保留首个、报错），空位=插入；语义与旧一致（同作用域重复定义
        // 报 `E-DUPLICATE-ITEM` 且不覆盖；作用域为空时不登记）。
        let mut already = false;
        if let Some(scope) = self.scopes.last_mut() {
            match scope.entry(name.to_string()) {
                std::collections::hash_map::Entry::Occupied(_) => already = true,
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert(id);
                }
            }
        }

        if already {
            self.diags.push(
                Diagnostic::error(
                    codes::DUPLICATE_ITEM,
                    span,
                    format!("同一个作用域里重复定义 `{name}`"),
                )
                .with_help("换个名字，或者用 `{}` 开新作用域"),
            );
        }

        id
    }

    /// 带作用域下标的查找（闭包捕获检测用）。
    fn lookup_scoped(&self, name: &str) -> Option<(usize, LocalId)> {
        // B4-R2（GAP-25 P0）：名字查找最热（readall 40k：120k 次）——手写逆序循环，省 `enumerate().rev()`
        // + 闭包/`find_map` 的每层迭代开销；语义同旧（由内向外，首个命中）。
        let mut i = self.scopes.len();
        while i > 0 {
            i -= 1;
            if let Some(&id) = self.scopes[i].get(name) {
                return Some((i, id));
            }
        }
        None
    }

    fn lookup(&self, name: &str) -> Option<LocalId> {
        // B4-R2（GAP-25 P0）：同 `lookup_scoped`，手写逆序循环。
        let mut i = self.scopes.len();
        while i > 0 {
            i -= 1;
            if let Some(&id) = self.scopes[i].get(name) {
                return Some(id);
            }
        }
        None
    }

    // ------------------------------------------------------------------
    // 项
    // ------------------------------------------------------------------

    fn resolve_fn(&mut self, f: &ast::FnDecl) {
        // 接收者只属于 `impl` 方法（D65）；顶层 `fn f(&self)` 是误用，显式报错。
        if let Some(r) = f.receiver {
            let form = match r {
                ast::Receiver::Value => "self",
                ast::Receiver::Ref => "&self",
                ast::Receiver::RefMut => "&mut self",
            };
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    f.span,
                    format!("接收者 `{form}` 只能出现在 `impl` 方法里"),
                )
                .with_help("顶层函数不要写 `self`；方法按 D65 分阶段实现"),
            );
        }
        let hf = self.build_fn(f, None);
        self.hir.fns.push(hf);
    }

    /// 把 AST 函数解析成 `HirFn`（**不 push**）：顶层函数与 impl 方法共用。
    ///
    /// `recv = Some((形态, 接收者类型))` 时注入第一个参数 `self`（D65）。
    fn build_fn(&mut self, f: &ast::FnDecl, recv: Option<(HirReceiver, TyId)>) -> HirFn {
        if let Some(abi) = &f.abi {
            if abi != "C" {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        f.span,
                        format!("不支持 `extern \"{abi}\"`：v1 只实现 C ABI"),
                    )
                    .with_help("改成 `extern \"C\"`；其它 ABI 还没接进 codegen，不能静默当 C 用"),
                );
            }
        }
        let mut params = Vec::new();
        let mut param_types = Vec::new();
        self.declared.clear();
        self.read_locals.clear();
        // B3-R13：函数入口重置局部提示（参数在下面登记；`let` 在 resolve_stmt 登记；闭包体结束后恢复）。
        self.local_hints.clear();

        // D65：接收者 = 第一个隐式参数；`&self`/`&mut self` 在这里包成引用类型
        let mut recv_ty = None;
        if let Some((r, ty)) = recv {
            let t = match r {
                HirReceiver::Value => ty,
                HirReceiver::Ref => self.types.reference(false, ty),
                HirReceiver::RefMut => self.types.reference(true, ty),
            };
            recv_ty = Some(t);
            param_types.push(t);
        }
        for param in &f.params {
            let ty = self.lower_type(&param.ty, param.span);
            param_types.push(ty);
            // B3-R13：参数提示（owned 参数不可写、`&`/`*` 参数是引用 → 都不在方法调用时自动判写）。
            self.local_hints.insert(
                param.name.clone(),
                LocalHint {
                    mutable: false,
                    is_ref: ast_type_is_ref(&param.ty),
                },
            );
        }

        let ret = match &f.ret {
            None => self.types.unit(),
            Some(t) => self.lower_type(t, f.span),
        };

        self.push_scope();
        let mut ty_iter = param_types.into_iter();
        if let (Some(ty), Some(r)) = (recv_ty, recv) {
            // 第 163 轮（P0 修复）：`param_types` 的第 0 项是接收者类型；这里必须把它消费掉，
            // 否则下面 `for param in &f.params` 的 `ty_iter.next()` 会从接收者类型开始取 →
            // 方法参数被错当成 `&Self`（`fn add(&self, k: i64)` 里 `k` 变 `&P`，调用 `p.add(4)` 报
            // "方法实参需要 `&P`，却得到 `i64`"）。无参方法不受影响，所以此前测试没抓到。
            let _ = ty_iter.next();
            let local = self.declare("self", f.span);
            params.push(HirParam {
                name: "self".to_string(),
                ty,
                local,
            });
            // B3-R13：`self` 统一按引用处理（不在闭包方法调用时自动判写；`&mut self` 方法体里
            // `self.inc()` 走既有快照/借用语义）。
            self.local_hints.insert(
                "self".to_string(),
                LocalHint {
                    mutable: false,
                    is_ref: true,
                },
            );
            let _ = r;
        }
        for param in &f.params {
            let Some(ty) = ty_iter.next() else { break };
            let local = self.declare(&param.name, param.span);
            // 参数也算"绑定"：没读过就报 `W-UNUSED-VARIABLE`。
            // 习惯写法：`_x` 开头表示"故意不用"，不报（`_` 单独一个名字是通配，不是参数名）。
            if !param.name.starts_with('_') {
                self.declared
                    .push((local, param.name.clone(), param.span, true));
            }
            params.push(HirParam {
                name: param.name.clone(),
                ty,
                local,
            });
        }

        let body = self.resolve_block(&f.body);
        self.pop_scope();

        // 声明没有函数体，参数当然不会在 Man 代码里被读——不报未使用。
        if f.is_decl {
            self.declared.clear();
        }
        // 规划 §8.2b：未使用（含只写不读）的局部绑定 / 参数 → **警告**，不是错误。
        // `_` 模式不进 declared，所以 `let _ = f()` 不会被误报；
        // 参数里 `_x` 这种下划线开头的名字按约定"故意不用"，也不报。
        for (local, name, span, is_param) in std::mem::take(&mut self.declared) {
            if !self.read_locals.contains(&local) {
                let what = if is_param { "参数" } else { "局部变量" };
                let help = if is_param {
                    "删掉它，或改名成 `_` 开头（约定：故意不用的参数）"
                } else {
                    "删掉它，或改名成 `_` 或 `_` 开头（约定：故意不用，如 RAII 守卫）；只写不读也算未使用"
                };
                self.warnings.push(
                    Diagnostic::warning(
                        codes::UNUSED_VARIABLE,
                        span,
                        format!("{what} `{name}` 声明了但没被读取"),
                    )
                    .with_help(help),
                );
            }
        }
        self.read_locals.clear();

        let internal = self.check_attrs(&f.attrs, false, false);
        if let Some(attr) = f.attrs.iter().find(|a| a.name == "abi_versioned") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    attr.span,
                    "`#[abi_versioned]` 只能写在 struct 上",
                )
                .with_help(
                    "函数/方法不是 ABI 版本化结构体；把属性移到 `#[repr(C)]` 的结构体定义上",
                ),
            );
        }
        if let Some(attr) = f.attrs.iter().find(|a| a.name == "global_allocator") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    attr.span,
                    "`#[global_allocator]` 只能写在不可变 static 上",
                )
                .with_help("定义 `#[global_allocator] static A: MyAlloc = ...`，不要标在函数上"),
            );
        }
        let attrs: Vec<String> = f.attrs.iter().map(|a| a.name.clone()).collect();
        for attr in f.attrs.iter().filter(|a| a.name == "link") {
            // GL-11h R11：`#[link(name = "库名")]` 显式 C 库链接。
            // 只允许在无函数体的 extern "C" 声明上；否则语义层接受、链接层忽略就是静默错值。
            if !f.is_decl || f.abi.as_deref() != Some("C") {
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_UNSUPPORTED,
                        attr.span,
                        "`#[link]` 只能写在无函数体的 `extern \"C\"` 函数声明上",
                    )
                    .with_help(
                        "把 `#[link(name = \"...\")]` 移到 extern 声明上；有函数体的定义不能显式链接 C 库",
                    ),
                );
                continue;
            }
            if self.types.target().freestanding {
                self.diags.push(
                    Diagnostic::error(
                        codes::ATTR_UNSUPPORTED,
                        attr.span,
                        "`#[link]` 显式 C 库链接目前只接入了 host 链接路径；freestanding 不使用 C 运行库",
                    )
                    .with_help("裸机请用纯 Man 实现或固定池；去掉 `#[link]`，或改在 host 目标编译"),
                );
                continue;
            }
            match link_lib_name(attr) {
                Ok(name) => {
                    if !self.link_libs.contains(&name) {
                        self.link_libs.push(name);
                    }
                }
                Err(msg) => self
                    .diags
                    .push(Diagnostic::error(codes::ATTR_VALUE, attr.span, msg)),
            }
        }
        let no_mangle = attrs.iter().any(|a| a == "no_mangle");
        let no_alloc = attrs.iter().any(|a| a == "no_alloc");
        // 第 151 轮（23 章 ISR-4）：`#[blocking]` —— 可能阻塞/睡眠，ISR 调用图不得调它
        let blocking = attrs.iter().any(|a| a == "blocking");
        let inline = attrs.iter().any(|a| a == "inline");
        let cold = attrs.iter().any(|a| a == "cold");
        let deprecated = f
            .attrs
            .iter()
            .find(|a| a.name == "deprecated")
            .map(|a| a.args.first().map(|x| x.name.clone()))
            .unwrap_or(None);
        let must_use = attrs.iter().any(|a| a == "must_use");
        let section = f
            .attrs
            .iter()
            .find(|a| a.name == "link_section")
            .and_then(|a| a.args.first())
            .map(|a| a.name.clone());

        // `#[domain(user)]` → user 域；`#[domain(kernel)]` 或不写 → kernel 域
        let is_user_domain = f
            .attrs
            .iter()
            .any(|a| a.name == "domain" && a.args.iter().any(|arg| arg.name == "user"));
        // `#[interrupt(N)]`：第一个位置参数是向量号（设计文档 docs/l5b §3）
        let interrupt: Option<u32> = f
            .attrs
            .iter()
            .find(|a| a.name == "interrupt")
            .and_then(|a| a.args.first())
            .and_then(|arg| arg.name.parse::<u32>().ok());
        let has_override = attrs.iter().any(|a| a == "override");

        // 第 151 轮（23 章 ISR-4/ISR-8）：`#[blocking]` 与 `#[interrupt]` 互斥——
        // ISR 本身不许阻塞；这种组合不能靠调用图检查发现（handler 不会调自己）。
        if blocking && f.attrs.iter().any(|a| a.name == "interrupt") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_VALUE,
                    f.span,
                    format!(
                        "`#[blocking]` 不能和 `#[interrupt]` 同时用在 `{}` 上：ISR 不得阻塞/睡眠（ISR-4，23 章）",
                        f.name
                    ),
                )
                .with_help("把阻塞操作移到主上下文；ISR 里只做原子标志/队列投递，或把 `#[blocking]` 去掉"),
            );
        }

        // `#[override]`：必须真的覆盖到一个库函数
        if has_override {
            let covers_lib = self
                .libs
                .libs()
                .iter()
                .any(|lib| self.libs.has_fn(lib, &f.name));
            if !covers_lib {
                self.diags.push(
                    Diagnostic::error(
                        codes::OVERRIDE_WITHOUT_BASE,
                        f.span,
                        format!("`#[override]` 找不到同名库函数 `{}`", f.name),
                    )
                    .with_help("只有确实要覆盖库函数时才写 `#[override]`"),
                );
            }
        } else if self.lib_spans.contains(&f.span) {
            // 这一项**本身就是库函数**（`.mans` 的 items 被拼进了同一个程序），
            // 不算"用户遮蔽库函数"（P0-22）。
        } else {
            // 与库函数同名却没写 #[override]：不静默遮蔽
            for lib in self.libs.libs() {
                if self.libs.has_fn(&lib, &f.name) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::SHADOW_WITHOUT_OVERRIDE,
                            f.span,
                            format!("`{}` 与库 `{lib}` 的函数同名", f.name),
                        )
                        .with_help("要覆盖库函数请写 `#[override]`，否则改个名字"),
                    );
                    break;
                }
            }
        }

        HirFn {
            name: f.name.clone(),
            attrs,
            no_mangle,
            no_alloc,
            blocking,
            inline,
            cold,
            deprecated,
            must_use,
            section,
            internal,
            is_user_domain,
            interrupt,
            is_unsafe: f.is_unsafe,
            is_const: f.is_const,
            abi: f.abi.clone(),
            is_decl: f.is_decl,
            env_param: None,
            env_ty: None,
            captures: Vec::new(),
            params,
            ret,
            body,
            span: f.span,
        }
    }

    fn predeclare_struct_decl(&mut self, s: &ast::StructDecl) {
        // GL-11a R9：保留声明 AST，长度上下文里的布局内建可按需先填目标类型。
        self.struct_asts
            .entry(s.name.clone())
            .or_insert_with(|| s.clone());
        if !s.type_params.is_empty() {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    s.span,
                    format!(
                        "用户自定义泛型 `{}<{}>` 还没实现",
                        s.name,
                        s.type_params
                            .iter()
                            .map(|p| p.name.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                )
                .with_help("L8c 先只做内建 `Result<T,E>`/`Option<T>`；自定义泛型后续再加"),
            );
        }
        if self.type_names.contains_key(&s.name) {
            self.diags.push(Diagnostic::error(
                codes::DUPLICATE_ITEM,
                s.span,
                format!("类型 `{}` 重复定义", s.name),
            ));
            return;
        }
        let has_align = s
            .attrs
            .iter()
            .any(|a| a.name == "repr" && a.args.iter().any(|arg| arg.name == "align"));
        let align = if has_align {
            self.repr_align(&s.attrs, "struct")
        } else {
            None
        };
        // D57：`#[repr(packed)]` 用 packed 布局定义（字段无填充、对齐 1）
        let packed = s
            .attrs
            .iter()
            .any(|a| a.name == "repr" && a.args.iter().any(|arg| arg.name == "packed"));
        let id = if packed {
            self.types.define_struct_packed(s.name.clone(), Vec::new())
        } else {
            self.types
                .define_struct_aligned(s.name.clone(), Vec::new(), align)
        };
        self.type_names.insert(s.name.clone(), id);
        self.type_spans.insert(s.name.clone(), s.span);
    }

    fn predeclare_enum_decl(&mut self, e: &ast::EnumDecl) {
        // GL-11a R9：保留声明 AST（布局内建目标可能先于声明使用）。
        self.enum_asts
            .entry(e.name.clone())
            .or_insert_with(|| e.clone());
        if !e.type_params.is_empty() {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    e.span,
                    format!(
                        "用户自定义泛型 `{}<{}>` 还没实现",
                        e.name,
                        e.type_params
                            .iter()
                            .map(|p| p.name.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                )
                .with_help("L8c 先只做内建 `Result<T,E>`/`Option<T>`；自定义泛型后续再加"),
            );
        }
        if self.type_names.contains_key(&e.name) {
            self.diags.push(Diagnostic::error(
                codes::DUPLICATE_ITEM,
                e.span,
                format!("类型 `{}` 重复定义", e.name),
            ));
            return;
        }
        // D57：packed 只对 struct 有意义（枚举 tag+payload 布局固定）
        for attr in e.attrs.iter().filter(|a| a.name == "repr") {
            if attr.args.iter().any(|arg| arg.name == "packed") {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        attr.span,
                        "`#[repr(packed)]` 只能用在 struct 上（枚举布局固定为 tag+payload）",
                    )
                    .with_help("去掉 packed；需要精确布局请用 struct"),
                );
            }
        }
        let has_align = e
            .attrs
            .iter()
            .any(|a| a.name == "repr" && a.args.iter().any(|arg| arg.name == "align"));
        let align = if has_align {
            self.repr_align(&e.attrs, "enum")
        } else {
            None
        };
        let id = self
            .types
            .define_enum_aligned(e.name.clone(), Vec::new(), align);
        self.type_names.insert(e.name.clone(), id);
        self.type_spans.insert(e.name.clone(), e.span);
    }

    /// GL-11h R11（2027-01-02）：`#[abi_versioned]` 结构体的编译期规则。
    ///
    /// - 必须显式 `#[repr(C)]`，不能是 `#[repr(packed)]`；
    /// - 首字段必须是普通（非位域）字段 `abi_version: u32`；
    /// - 至少一个字段，且构造必须显式给 abi_version 赋值（结构体构造检查负责全字段初始化）。
    /// 新版本只能在末尾追加字段、改语义必须换接口/版本，属于跨版本协议约定，由 C 布局/接收端测试验证。
    fn validate_abi_versioned_struct(&mut self, s: &ast::StructDecl) {
        let Some(attr) = s.attrs.iter().find(|a| a.name == "abi_versioned") else {
            return;
        };
        let has_repr_c = s
            .attrs
            .iter()
            .any(|a| a.name == "repr" && a.args.iter().any(|arg| arg.name == "C"));
        let is_packed = s
            .attrs
            .iter()
            .any(|a| a.name == "repr" && a.args.iter().any(|arg| arg.name == "packed"));
        if !has_repr_c || is_packed {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_VALUE,
                    attr.span,
                    "`#[abi_versioned]` 结构体必须显式写 `#[repr(C)]`，且不能使用 `#[repr(packed)]`",
                )
                .with_help("C 接收方按同一布局读取：用 `#[repr(C)]`；需要特殊对齐/打包时不要用于版本化 ABI"),
            );
        }
        let Some(first) = s.fields.first() else {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_VALUE,
                    attr.span,
                    "`#[abi_versioned]` 结构体必须至少有一个字段，且首字段为 `abi_version: u32`",
                )
                .with_help(
                    "版本化结构体首字段固定为 `abi_version: u32`，接收方先读它再决定按哪个版本解释",
                ),
            );
            return;
        };
        let first_ok = first.name == "abi_version"
            && first.bit_width.is_none()
            && matches!(&first.ty, ast::Type::Scalar(ScalarTy::U32));
        if !first_ok {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_VALUE,
                    first.span,
                    "`#[abi_versioned]` 结构体的首字段必须是普通字段 `abi_version: u32`",
                )
                .with_help("第一字段固定为 32 位无符号版本号；不能改名、改类型或做成位域"),
            );
        }
    }

    fn fill_struct_decl(&mut self, s: &ast::StructDecl) {
        // OQ-U-05（位域 S2）：布局/存储单元在 l-types；这里做宽度常量求值 + 范围校验并填充元数据。
        let Some(&id) = self.type_names.get(&s.name) else {
            return;
        };
        if !self.filled_types.insert(s.name.clone()) {
            return; // 重复声明：只填第一份
        }
        // GL-11a R9：标记“正在填”，长度里的布局内建遇到自引用/环时宁可报错也不给错值。
        self.filling_types.insert(s.name.clone());
        let internal = self.check_attrs(&s.attrs, true, true);
        if let Some(attr) = s.attrs.iter().find(|a| a.name == "global_allocator") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    attr.span,
                    "`#[global_allocator]` 只能写在不可变 static 上",
                )
                .with_help("结构体类型本身不注册分配器；定义 `#[global_allocator] static A: MyAlloc = ...`"),
            );
        }
        self.validate_abi_versioned_struct(s);
        if internal {
            // GL-04e：记录 `#[internal]` 顶层类型的属包（跨包显式写出类型名 → E-ITEM-INTERNAL）。
            self.internal_types
                .insert(s.name.clone(), self.pkg_of(s.span));
        }
        let mut fields = Vec::new();
        let mut seen: HashSet<&str> = HashSet::new();
        for field in &s.fields {
            if !seen.insert(field.name.as_str()) {
                self.diags.push(Diagnostic::error(
                    codes::DUPLICATE_ITEM,
                    field.span,
                    format!("结构体 `{}` 的字段 `{}` 重复定义", s.name, field.name),
                ));
                continue;
            }
            let ty = self.lower_type(&field.ty, field.span);
            // 位域：仅 u8/u16/u32/u64 基类型参与布局（其余基类型 S1 已在 parser 报 E-UNSUPPORTED；
            // 这里按普通字段占位，编译已失败，不会产生错误布局的可用产物）。
            let base_bits = match &field.ty {
                ast::Type::Scalar(ScalarTy::U8) => Some(8u16),
                ast::Type::Scalar(ScalarTy::U16) => Some(16),
                ast::Type::Scalar(ScalarTy::U32) => Some(32),
                ast::Type::Scalar(ScalarTy::U64) => Some(64),
                _ => None,
            };
            let bit_width = match (&field.bit_width, base_bits) {
                (Some(w), Some(bits)) => {
                    // 常量表达式求值（顶层 const/算术/位运算…；与数组长度同一求值器与整数语义）。
                    // 字面量范围 S1 已在 parser 校验；这里统一复算（非常量/负值/溢出在这里诊断）。
                    let what = format!("位域 `{}` 的宽度", field.name);
                    match self.resolve_const_len_expr(w, field.span, &what) {
                        Some(v) => {
                            if v == 0 || v > u64::from(bits) {
                                // 字面量越界 parser 已报；非常量结果越界在这里报（同码同口径）。
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        field.span,
                                        format!(
                                            "位域 `{}` 的宽度 `{v}` 必须在 1..={bits}（基类型 `{}`）",
                                            field.name,
                                            match bits {
                                                8 => "u8",
                                                16 => "u16",
                                                32 => "u32",
                                                _ => "u64",
                                            }
                                        ),
                                    )
                                    .with_help("位域宽度必须是 1..=基类型位数的整数常量表达式；OQ-U-05 v1 只支持 u8/u16/u32/u64 基类型"),
                                );
                                None
                            } else {
                                Some(v as u32)
                            }
                        }
                        None => None, // 已报诊断（非常量/负值/溢出…）；按普通字段占位，编译失败
                    }
                }
                _ => None,
            };
            fields.push((field.name.clone(), ty, bit_width));
        }
        self.types.fill_struct_bits(id, fields);
        self.filling_types.remove(&s.name);
    }

    fn fill_enum_decl(&mut self, e: &ast::EnumDecl) {
        let Some(&id) = self.type_names.get(&e.name) else {
            return;
        };
        if !self.filled_types.insert(e.name.clone()) {
            return;
        }
        self.filling_types.insert(e.name.clone());
        let internal = self.check_attrs(&e.attrs, true, true);
        if let Some(attr) = e.attrs.iter().find(|a| a.name == "global_allocator") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    attr.span,
                    "`#[global_allocator]` 只能写在不可变 static 上",
                )
                .with_help(
                    "enum 类型本身不注册分配器；定义 `#[global_allocator] static A: MyAlloc = ...`",
                ),
            );
        }
        if let Some(attr) = e.attrs.iter().find(|a| a.name == "abi_versioned") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    attr.span,
                    "`#[abi_versioned]` 只能写在 struct 上（enum 布局不使用版本化首字段协议）",
                )
                .with_help("C ABI 版本化结构请用 `#[repr(C)] struct`，首字段 `abi_version: u32`"),
            );
        }
        if internal {
            // GL-04e：记录 `#[internal]` 顶层枚举的属包。
            self.internal_types
                .insert(e.name.clone(), self.pkg_of(e.span));
        }
        let mut variants = Vec::new();
        for variant in &e.variants {
            let mut fields = Vec::new();
            for field in &variant.fields {
                fields.push(self.lower_type(field, variant.span));
            }
            variants.push((variant.name.clone(), fields));
        }
        self.types.fill_enum(id, variants);
        self.filling_types.remove(&e.name);
    }

    /// 字段可能按值引用后面才填的类型；反复重算到没有变化。
    fn recompute_nominal_layouts(&mut self) {
        let ids: Vec<TyId> = self.type_names.values().copied().collect();
        for _ in 0..=ids.len() {
            let mut changed = false;
            for id in &ids {
                changed |= self.types.refresh_nominal(*id);
            }
            if !changed {
                return;
            }
        }
    }

    /// 按值包含的环（A 含 B、B 含 A）会让布局永远算不对；指针/引用则合法。
    fn detect_value_cycles(&mut self) {
        let mut graph: HashMap<String, Vec<String>> = HashMap::new();
        for (name, &ty) in &self.type_names {
            let mut deps = HashSet::new();
            match self.types.data(ty) {
                TyData::Struct(id) => {
                    if let Some(def) = self.types.struct_def(*id) {
                        for field in &def.fields {
                            self.collect_nominal_deps(field.ty, &mut deps);
                        }
                    }
                }
                TyData::Enum(id) => {
                    if let Some(def) = self.types.enum_def(*id) {
                        for variant in &def.variants {
                            for field in &variant.fields {
                                self.collect_nominal_deps(*field, &mut deps);
                            }
                        }
                    }
                }
                _ => {}
            }
            graph.insert(name.clone(), deps.into_iter().collect());
        }

        let mut state: HashMap<String, u8> = HashMap::new();
        let mut stack: Vec<String> = Vec::new();
        let mut cycles: Vec<Vec<String>> = Vec::new();
        for name in graph.keys() {
            if state.get(name).copied().unwrap_or(0) == 0 {
                dfs_cycle(name, &graph, &mut state, &mut stack, &mut cycles);
            }
        }
        for cycle in cycles {
            let Some(first) = cycle.first() else {
                continue;
            };
            let span = self
                .type_spans
                .get(first)
                .copied()
                .unwrap_or_else(|| Span::empty(0));
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    span,
                    format!("递归类型 `{first}` 必须通过指针/引用间接（不能按值包含自身）"),
                )
                .with_help("把字段改成 `*mut T` / `*const T` / `&T`，或改用 `enum` 间接"),
            );
        }
    }

    /// 按值可达的名义类型名；遇到指针/引用/能力就停（它们是指针宽度，不递归）。
    fn collect_nominal_deps(&self, ty: TyId, out: &mut HashSet<String>) {
        match self.types.data(ty) {
            TyData::Struct(id) => {
                if let Some(def) = self.types.struct_def(*id) {
                    out.insert(def.name.clone());
                }
            }
            TyData::Enum(id) => {
                if let Some(def) = self.types.enum_def(*id) {
                    out.insert(def.name.clone());
                }
            }
            TyData::Array { elem, .. } => self.collect_nominal_deps(*elem, out),
            TyData::Tuple(items) => {
                for item in items {
                    self.collect_nominal_deps(*item, out);
                }
            }
            _ => {}
        }
    }

    fn resolve_const(&mut self, c: &ast::ConstDecl) {
        let internal = self.check_attrs(&c.attrs, false, false);
        if let Some(attr) = c.attrs.iter().find(|a| a.name == "abi_versioned") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    attr.span,
                    "`#[abi_versioned]` 只能写在 struct 上",
                )
                .with_help("const 不是结构体；把属性移到 `#[repr(C)]` 的结构体定义上"),
            );
        }
        if let Some(attr) = c.attrs.iter().find(|a| a.name == "global_allocator") {
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    attr.span,
                    "`#[global_allocator]` 只能写在不可变 static 上",
                )
                .with_help(
                    "const 不是分配器实例；定义 `#[global_allocator] static A: MyAlloc = ...`",
                ),
            );
        }
        if let Some(attr) = c.attrs.iter().find(|a| a.name == "link") {
            // GL-11h R11：`#[link]` 只在无函数体 host `extern "C"` 声明上有意义。
            self.diags.push(
                Diagnostic::error(
                    codes::ATTR_UNSUPPORTED,
                    attr.span,
                    "`#[link]` 只能写在无函数体的 `extern \"C\"` 函数声明上",
                )
                .with_help(
                    "把 `#[link(name = \"...\")]` 移到 extern 声明上；const 不能显式链接 C 库",
                ),
            );
        }
        let ty = self.lower_type(&c.ty, c.span);
        // 23 章 SYN-2/SYN-3（第 153 轮）：令牌不能是 `const`。
        // const 不是运行期值；`const C: CriticalSection = critical_section_enter()` + `&C`
        // 能通过类型检查但不会真的执行 `cli`（IR 实测无 pushfq），会绕过 `Shared<T>` 的令牌门控。
        if self.types.contains_critical_section(ty) {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    c.span,
                    format!(
                        "`const {}` 含 `CriticalSection` 令牌：令牌不能是 const（const 不是运行期值，`&{}` 会绕过 `Shared<T>` 的令牌门控）",
                        c.name, c.name
                    ),
                )
                .with_help("把令牌放到函数局部：`let cs = critical_section_enter()`（离开作用域 Drop 恢复 IF）"),
            );
        }
        // 22 章 GAP-07（第 157 轮）：能力不能是 `const`（const 不是运行期值，`&C` 会凭空造出能力）。
        if self.types.contains_cap(ty) {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    c.span,
                    format!(
                        "`const {}` 含 `Cap` 能力：能力不能是 const（const 不是运行期值，`&{}` 会伪造能力）",
                        c.name, c.name
                    ),
                )
                .with_help("能力用函数参数传递，或在内核函数里 `unsafe { cap_from_mmio(addr) }` 铸出后留在局部"),
            );
        }
        let value = self.resolve_expr(&c.value);
        self.hir.consts.push(HirConst {
            name: c.name.clone(),
            ty,
            value,
            internal,
        });
    }

    // ------------------------------------------------------------------
    // 块与语句
    // ------------------------------------------------------------------

    fn resolve_block(&mut self, block: &ast::Block) -> HirBlock {
        self.push_scope();
        // B4-R2（GAP-25 P0）：按块语句数预留作用域 HashMap / read_locals / declared / HIR 语句表——
        // readall main 块 80k 语句：旧作用域 HashMap 逐次扩容 + 多处 rehash；HIR Vec 20+ 次扩容。
        if let Some(scope) = self.scopes.last_mut() {
            scope.reserve(block.stmts.len() + 4);
        }
        self.read_locals.reserve(block.stmts.len());
        self.declared.reserve(block.stmts.len());
        let mut stmts = Vec::with_capacity(block.stmts.len() + 4);

        for stmt in &block.stmts {
            // B2-R6：元组解构 `let (a, b) = e` → 单个 `let` 语句降级成多条 HIR Let（临时 + 逐字段绑定）。
            // GL-11c（2027-01-01）：`let Box(pat) = e` → `let __man_box$N = e; let outer = box_take(tmp); <绑定 pat>`。
            if let Stmt::Let {
                pat: ast::Pat::Box { .. },
                ..
            } = stmt
            {
                let Stmt::Let {
                    pat,
                    ty,
                    init,
                    span,
                } = stmt
                else {
                    unreachable!()
                };
                let ast::Pat::Box { inner, span: pspan } = pat else {
                    unreachable!()
                };
                self.resolve_box_let(inner, *pspan, ty, init, *span, &mut stmts);
                continue;
            }
            if let Stmt::Let {
                pat: ast::Pat::Tuple { .. },
                ..
            } = stmt
            {
                let Stmt::Let {
                    pat,
                    ty,
                    init,
                    span,
                } = stmt
                else {
                    unreachable!()
                };
                let ast::Pat::Tuple { elems, span: pspan } = pat else {
                    unreachable!()
                };
                self.resolve_tuple_let(elems, *pspan, ty, init, *span, &mut stmts);
                continue;
            }
            // 2027-01-01 GL-04f：`let S { x, y } = s` / `let P(a, b) = p` 结构体解构 → 临时 + 逐字段 let。
            if let Stmt::Let {
                pat: ast::Pat::Struct { .. },
                ..
            } = stmt
            {
                let Stmt::Let {
                    pat,
                    ty,
                    init,
                    span,
                } = stmt
                else {
                    unreachable!()
                };
                self.resolve_struct_let(pat, ty, init, *span, &mut stmts);
                continue;
            }
            stmts.push(self.resolve_stmt(stmt));
        }

        let tail = block.tail.as_ref().map(|e| self.resolve_expr(e));
        self.pop_scope();

        HirBlock { stmts, tail }
    }

    /// B2-R6：元组解构展开——`let (a, b): (T, U) = e` →
    /// `let __man_tup$N: (T, U) = e; let a = __man_tup$N.0; let b = __man_tup$N.1`。
    /// - 临时名含 `$`（用户标识符写不出 → 无冲突）、不以 `_`/`<` 开头（→ 自动 drop、不误入编译器临时豁免）；
    ///   不push `declared` → 不报未使用；临时字段被绑定 move 后剩余字段随临时作用域末析构。
    /// - 绑定顺序 = 模式顺序；释放逆序（绑定先、临时后）；`_` 元素不绑定 → 该字段留在临时里到作用域末析构。
    /// - 嵌套元组模式：为子元组再建临时（`let __man_tup$M = __man_tup$N.0`）后递归。
    fn resolve_tuple_let(
        &mut self,
        elems: &[ast::Pat],
        pat_span: Span,
        ty: &Option<ast::Type>,
        init: &Option<ast::Expr>,
        span: Span,
        out: &mut Vec<HirStmt>,
    ) {
        if init.is_none() {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                span,
                "元组解构 `let (a, b) = ...` 需要初始值 `= 表达式`",
            ));
        }
        // 名字带模式元数：`__man_tup$<id>_<arity>`——checker 用它在合成临时上校验「模式元数 == 元组元数」。
        let tmp_name = format!("__man_tup${}_{}", self.next_local, elems.len());
        let tmp = self.declare(&tmp_name, span);
        let declared = ty.as_ref().map(|t| self.lower_type(t, span));
        let init_h = init.as_ref().map(|e| self.resolve_expr(e));
        out.push(HirStmt::Let {
            local: tmp,
            name: tmp_name,
            mutable: false,
            ty: declared,
            init: init_h,
        });
        self.expand_tuple_bindings(tmp, elems, pat_span, out);
    }

    /// B2-R6：把元组模式的字段绑定展开成 `let name = root.p0.p1.i`（`root` = 临时局部；`path` = 嵌套字段链）。
    fn expand_tuple_bindings(
        &mut self,
        root: LocalId,
        elems: &[ast::Pat],
        pat_span: Span,
        out: &mut Vec<HirStmt>,
    ) {
        for (i, el) in elems.iter().enumerate() {
            let field_expr = tuple_field_expr(root, &[], i, pat_span);
            match el {
                ast::Pat::Ident { name, mutable } => {
                    let local = self.declare(name, pat_span);
                    if !name.starts_with('_') {
                        self.declared.push((local, name.clone(), pat_span, false));
                    }
                    out.push(HirStmt::Let {
                        local,
                        name: name.clone(),
                        mutable: *mutable,
                        ty: None,
                        init: Some(field_expr),
                    });
                }
                ast::Pat::Wild => {
                    // `_`：不绑定；字段留在当前临时里 → 作用域末随临时析构（不是立即析构；见边界）。
                }
                ast::Pat::Tuple { elems: sub, .. } => {
                    // 嵌套：把子元组整体移进子临时，再递归绑定其字段（未绑定字段随子临时作用域末析构）。
                    let sub_name = format!("__man_tup${}_{}", self.next_local, sub.len());
                    let sub_local = self.declare(&sub_name, pat_span);
                    out.push(HirStmt::Let {
                        local: sub_local,
                        name: sub_name,
                        mutable: false,
                        ty: None,
                        init: Some(field_expr),
                    });
                    self.expand_tuple_bindings(sub_local, sub, pat_span, out);
                }
                ast::Pat::Box { inner, span } => {
                    // 嵌套盒模式（`(Box(x), y)`）：字段整体移进子临时后再盒解构。
                    // 不能叫 `__man_tup$…_<n>`（checker 按该合成名把临时当 n 元组模式校验）；用独立的盒合成名。
                    let sub_name = format!("__man_box${}_el", self.next_local);
                    let sub_local = self.declare(&sub_name, *span);
                    out.push(HirStmt::Let {
                        local: sub_local,
                        name: sub_name,
                        mutable: false,
                        ty: None,
                        init: Some(field_expr),
                    });
                    self.expand_box_bindings(sub_local, inner, *span, out);
                }
                ast::Pat::Struct { span, .. } => {
                    // 2027-01-02 GL-04f：嵌套结构体/元组结构体模式——字段先整体移进子临时，再递归解构。
                    let sub_name = format!("__man_str${}", self.next_local);
                    let sub_local = self.declare(&sub_name, *span);
                    out.push(HirStmt::Let {
                        local: sub_local,
                        name: sub_name,
                        mutable: false,
                        ty: None,
                        init: Some(field_expr),
                    });
                    self.expand_struct_bindings(sub_local, el, out);
                }
                ast::Pat::Field { span, .. } => {
                    self.diags.push(Diagnostic::error(
                        codes::UNSUPPORTED,
                        *span,
                        "`字段: 模式` 只能出现在具名结构体模式内",
                    ));
                }
                ast::Pat::Error => {}
            }
        }
    }

    /// 2027-01-01 GL-04f：`let S { x, y } = s` / `let P(a, b) = p` 结构体解构展开——
    /// `let __man_str$N = e; let x = __man_str$N.x; let a = __man_str$N.0; ...`。
    /// v1：仅**非泛型具体 struct**（查 `struct_asts` 校验类型/字段/arity）；具名字段完整列出，支持
    /// `字段: 模式`（重命名/嵌套/`字段: _`）；元组结构体按位置 `0..n-1`；嵌套模式递归建子临时。
    /// 绑定顺序 = 模式顺序，未绑定/剩余字段随临时作用域末析构。
    fn resolve_struct_let(
        &mut self,
        pat: &ast::Pat,
        ty: &Option<ast::Type>,
        init: &Option<ast::Expr>,
        span: Span,
        out: &mut Vec<HirStmt>,
    ) {
        let ast::Pat::Struct { .. } = pat else {
            return;
        };
        if init.is_none() {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                span,
                "结构体解构需要初始值 `= 表达式`（如 `let S { x, y } = s`）",
            ));
        }
        let tmp_name = format!("__man_str${}", self.next_local);
        let tmp = self.declare(&tmp_name, span);
        let declared = ty.as_ref().map(|t| self.lower_type(t, span));
        let init_h = init.as_ref().map(|e| self.resolve_expr(e));
        out.push(HirStmt::Let {
            local: tmp,
            name: tmp_name,
            mutable: false,
            ty: declared,
            init: init_h,
        });
        self.expand_struct_bindings(tmp, pat, out);
    }

    fn struct_field_expr(&self, root: LocalId, name: String, span: Span) -> HirExpr {
        HirExpr {
            kind: HirExprKind::Field {
                base: Box::new(HirExpr {
                    kind: HirExprKind::Local(root),
                    ty: None,
                    span,
                }),
                name,
            },
            ty: None,
            span,
        }
    }

    /// 2027-01-02 GL-04f：结构体/元组结构体解构的校验与递归展开。`root` 已持有待解构值。
    /// - 具名：简写 `[mut] 字段` 或 `字段: 模式`；完整列出；未知/重复/缺失诊断同旧版；
    /// - 元组结构体：位置 `0..n-1`；元素可为任意嵌套模式；
    /// - 嵌套：字段移入子临时后递归（子临时含 `$`，用户不可拼写；未绑定字段随作用域末析构）。
    fn expand_struct_bindings(&mut self, root: LocalId, pat: &ast::Pat, out: &mut Vec<HirStmt>) {
        let ast::Pat::Struct {
            name,
            tuple,
            elems,
            span: pspan,
        } = pat
        else {
            return;
        };
        let name = name.clone();
        let tuple = *tuple;
        let pat_span = *pspan;
        let fs: Option<Vec<String>> = self
            .struct_asts
            .get(&name)
            .map(|s| s.fields.iter().map(|f| f.name.clone()).collect());
        let Some(fs) = fs else {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    pat_span,
                    format!(
                        "结构体模式 `{name}` 需要非泛型具体 struct 定义（未找到 `{name}`；泛型结构体/枚举变体/元组结构体 match 模式暂不支持）"
                    ),
                )
                .with_help(
                    "非泛型 `struct S { ... }` 可 `let S { x, y } = s`；元组结构体 `struct P(T, U)` 可 `let P(a, b) = p`；泛型可用 `let (a, b) = p` 位置解构",
                ),
            );
            return;
        };
        let is_tup = !fs.is_empty() && fs.iter().enumerate().all(|(i, f)| f == &i.to_string());
        if tuple {
            if !is_tup {
                self.diags.push(Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    pat_span,
                    format!(
                        "`{name}` 不是元组结构体（不能写 `{name}(...)` 位置模式；具名结构体写 `{name} {{ 字段... }}`）"
                    ),
                ));
                return;
            }
            if fs.len() != elems.len() {
                self.diags.push(Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    pat_span,
                    format!(
                        "元组结构体 `{name}` 有 {} 个字段，模式给了 {} 个（v1 不支持 `..` 省略）",
                        fs.len(),
                        elems.len()
                    ),
                ));
                return;
            }
            for (i, el) in elems.iter().enumerate() {
                let field_expr = self.struct_field_expr(root, i.to_string(), pat_span);
                self.expand_pattern_binding(field_expr, el, pat_span, out);
            }
            return;
        }
        if is_tup {
            self.diags.push(Diagnostic::error(
                codes::TYPE_MISMATCH,
                pat_span,
                format!(
                    "`{name}` 是元组结构体（写 `{name}(a, b)` 位置模式；具名结构体写 `{name} {{ 字段... }}`）"
                ),
            ));
            return;
        }
        let mut seen: Vec<String> = Vec::new();
        let mut ok = true;
        let mut binds: Vec<(String, &ast::Pat)> = Vec::new();
        for el in elems {
            let (f, sub) = match el {
                ast::Pat::Ident { name: f, .. } => (Some(f.as_str()), el),
                ast::Pat::Field {
                    name: f, pat: sub, ..
                } => (Some(f.as_str()), sub.as_ref()),
                _ => (None, el),
            };
            let Some(f) = f else {
                ok = false;
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    pat_span,
                    format!(
                        "具名结构体模式 `{name} {{ ... }}` 的裸 `_` 不指明字段；写 `字段: _`，或 `[mut] 字段名`/`字段: 模式`"
                    ),
                ));
                continue;
            };
            if !fs.iter().any(|x| x.as_str() == f) {
                ok = false;
                self.diags.push(Diagnostic::error(
                    codes::FIELD_UNKNOWN,
                    pat_span,
                    format!("结构体 `{name}` 没有字段 `{f}`"),
                ));
            } else if seen.iter().any(|x| x.as_str() == f) {
                ok = false;
                self.diags.push(Diagnostic::error(
                    codes::DUPLICATE_ITEM,
                    pat_span,
                    format!("结构体模式 `{name}` 重复绑定字段 `{f}`"),
                ));
            } else {
                seen.push(f.to_string());
                binds.push((f.to_string(), sub));
            }
        }
        if ok && seen.len() != fs.len() {
            ok = false;
            self.diags.push(Diagnostic::error(
                codes::TYPE_MISMATCH,
                pat_span,
                format!(
                    "结构体 `{name}` 有 {} 个字段，模式完整列出需 {} 个（v1 不支持 `..` 省略）",
                    fs.len(),
                    fs.len()
                ),
            ));
        }
        if !ok {
            return;
        }
        for (f, sub) in binds {
            let field_expr = self.struct_field_expr(root, f, pat_span);
            self.expand_pattern_binding(field_expr, sub, pat_span, out);
        }
    }

    /// 2027-01-02 GL-04f：把一个字段/元素值按嵌套模式解构（简单绑定、`_`、元组、结构体、Box）。
    fn expand_pattern_binding(
        &mut self,
        field_expr: HirExpr,
        sub: &ast::Pat,
        pat_span: Span,
        out: &mut Vec<HirStmt>,
    ) {
        match sub {
            ast::Pat::Ident { name, mutable } => {
                let local = self.declare(name, pat_span);
                if !name.starts_with('_') {
                    self.declared.push((local, name.clone(), pat_span, false));
                }
                out.push(HirStmt::Let {
                    local,
                    name: name.clone(),
                    mutable: *mutable,
                    ty: None,
                    init: Some(field_expr),
                });
            }
            ast::Pat::Wild => {}
            ast::Pat::Tuple { elems, span } => {
                let sub_name = format!("__man_tup${}_{}", self.next_local, elems.len());
                let sub_local = self.declare(&sub_name, *span);
                out.push(HirStmt::Let {
                    local: sub_local,
                    name: sub_name,
                    mutable: false,
                    ty: None,
                    init: Some(field_expr),
                });
                self.expand_tuple_bindings(sub_local, elems, *span, out);
            }
            ast::Pat::Struct { span, .. } => {
                let sub_name = format!("__man_str${}", self.next_local);
                let sub_local = self.declare(&sub_name, *span);
                out.push(HirStmt::Let {
                    local: sub_local,
                    name: sub_name,
                    mutable: false,
                    ty: None,
                    init: Some(field_expr),
                });
                self.expand_struct_bindings(sub_local, sub, out);
            }
            ast::Pat::Box { inner, span } => {
                let sub_name = format!("__man_box${}_el", self.next_local);
                let sub_local = self.declare(&sub_name, *span);
                out.push(HirStmt::Let {
                    local: sub_local,
                    name: sub_name,
                    mutable: false,
                    ty: None,
                    init: Some(field_expr),
                });
                self.expand_box_bindings(sub_local, inner, *span, out);
            }
            ast::Pat::Field { span, .. } => {
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    *span,
                    "`字段: 模式` 只能出现在具名结构体模式内",
                ));
            }
            ast::Pat::Error => {}
        }
    }

    /// GL-11c（2027-01-01）：`let Box(pat) = e` 解糖——
    /// `let __man_box$N = e; let __man_box$N$in = box_take(__man_box$N); <绑定 pat>`。
    /// 临时名含 `$`（用户写不出）、不以 `_`/`<` 开头（自动 drop、不报未使用）；`box_take` 取回值并 free 外壳；
    /// 绑定顺序 = 模式顺序；`_` 的值留在 `inner` 临时里到作用域末析构（非立即）；嵌套 `Box(Box(x))`/`Box((a,b))` 递归。
    fn resolve_box_let(
        &mut self,
        inner: &ast::Pat,
        pat_span: Span,
        ty: &Option<ast::Type>,
        init: &Option<ast::Expr>,
        span: Span,
        out: &mut Vec<HirStmt>,
    ) {
        if init.is_none() {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                span,
                "`let Box(...) = ...` 需要初始值 `= 表达式`",
            ));
        }
        let tmp_name = format!("__man_box${}", self.next_local);
        let tmp = self.declare(&tmp_name, span);
        let declared = ty.as_ref().map(|t| self.lower_type(t, span));
        let init_h = init.as_ref().map(|e| self.resolve_expr(e));
        out.push(HirStmt::Let {
            local: tmp,
            name: tmp_name,
            mutable: false,
            ty: declared,
            init: init_h,
        });
        self.expand_box_bindings(tmp, inner, pat_span, out);
    }

    /// 把盒内值（`box_take(box_local)`）绑定到模式：`[mut] x` / `_` / 元组模式 / 嵌套 `Box(...)`。
    fn expand_box_bindings(
        &mut self,
        box_local: LocalId,
        inner: &ast::Pat,
        pat_span: Span,
        out: &mut Vec<HirStmt>,
    ) {
        let in_name = format!("__man_box${}$in", self.next_local);
        let in_local = self.declare(&in_name, pat_span);
        let call = HirExpr {
            kind: HirExprKind::Call {
                callee: Callee::BoxTake,
                args: vec![HirExpr {
                    kind: HirExprKind::Local(box_local),
                    ty: None,
                    span: pat_span,
                }],
            },
            ty: None,
            span: pat_span,
        };
        out.push(HirStmt::Let {
            local: in_local,
            name: in_name,
            mutable: false,
            ty: None,
            init: Some(call),
        });
        match inner {
            ast::Pat::Ident { name, mutable } => {
                let local = self.declare(name, pat_span);
                if !name.starts_with('_') {
                    self.declared.push((local, name.clone(), pat_span, false));
                }
                if *mutable {
                    self.local_hints.insert(
                        name.clone(),
                        LocalHint {
                            mutable: true,
                            is_ref: false,
                        },
                    );
                }
                out.push(HirStmt::Let {
                    local,
                    name: name.clone(),
                    mutable: *mutable,
                    ty: None,
                    init: Some(HirExpr {
                        kind: HirExprKind::Local(in_local),
                        ty: None,
                        span: pat_span,
                    }),
                });
            }
            ast::Pat::Wild => {
                // `_`：不绑定；值留在 `in_local` 里到作用域末析构（同元组 `_` 字段边界）。
            }
            ast::Pat::Tuple { elems, span } => {
                self.expand_tuple_bindings(in_local, elems, *span, out);
            }
            ast::Pat::Box { inner, span } => {
                self.expand_box_bindings(in_local, inner, *span, out);
            }
            ast::Pat::Struct { span, .. } => {
                // 2027-01-02 GL-04f：盒内嵌套结构体——先整体移到子临时，再递归解构。
                let sub_name = format!("__man_str${}", self.next_local);
                let sub_local = self.declare(&sub_name, *span);
                out.push(HirStmt::Let {
                    local: sub_local,
                    name: sub_name,
                    mutable: false,
                    ty: None,
                    init: Some(HirExpr {
                        kind: HirExprKind::Local(in_local),
                        ty: None,
                        span: *span,
                    }),
                });
                self.expand_struct_bindings(sub_local, inner, out);
            }
            ast::Pat::Field { span, .. } => {
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    *span,
                    "`字段: 模式` 只能出现在具名结构体模式内",
                ));
            }
            ast::Pat::Error => {}
        }
    }

    // ------------------------------------------------------------------
    // GL-04f（2027-01-02）：`match`/`if let` 的不可反驳解构模式（元组/元组结构体/结构体/Box）
    // ------------------------------------------------------------------

    /// 从已求值的 `scrutinee` 建合成临时并按 `pat` 展开绑定（复用 `let` 解构的校验与嵌套展开）。
    /// 临时名按顶层模式形状：元组 `__man_tup$<id>_<arity>`（checker 校验元数/类型）、
    /// 结构体 `__man_str$<id>`、Box `__man_box$<id>`。`scrutinee` 只求值一次。
    fn expand_destructure_scrutinee(
        &mut self,
        pat: &ast::Pat,
        pat_span: Span,
        scrutinee: HirExpr,
        out: &mut Vec<HirStmt>,
    ) -> LocalId {
        let tmp_name = match pat {
            ast::Pat::Tuple { elems, .. } => {
                format!("__man_tup${}_{}", self.next_local, elems.len())
            }
            ast::Pat::Struct { .. } => format!("__man_str${}", self.next_local),
            ast::Pat::Box { .. } => format!("__man_box${}", self.next_local),
            _ => format!("__man_pat${}", self.next_local),
        };
        let tmp = self.declare(&tmp_name, pat_span);
        out.push(HirStmt::Let {
            local: tmp,
            name: tmp_name,
            mutable: false,
            ty: None,
            init: Some(scrutinee),
        });
        tmp
    }

    /// 把已绑定到 `root` 的值按不可反驳模式 `pat` 展开成绑定 `let`（临时/字段/嵌套/析构顺序同 `let`）。
    fn expand_destructure_bindings(
        &mut self,
        root: LocalId,
        pat: &ast::Pat,
        pat_span: Span,
        out: &mut Vec<HirStmt>,
    ) {
        match pat {
            ast::Pat::Tuple { elems, span } => {
                self.expand_tuple_bindings(root, elems, *span, out);
            }
            ast::Pat::Struct { .. } => {
                self.expand_struct_bindings(root, pat, out);
            }
            ast::Pat::Box { inner, span } => {
                self.expand_box_bindings(root, inner, *span, out);
            }
            ast::Pat::Wild => {}
            ast::Pat::Ident { name, mutable } => {
                let local = self.declare(name, pat_span);
                if !name.starts_with('_') {
                    self.declared.push((local, name.clone(), pat_span, false));
                }
                out.push(HirStmt::Let {
                    local,
                    name: name.clone(),
                    mutable: *mutable,
                    ty: None,
                    init: Some(HirExpr {
                        kind: HirExprKind::Local(root),
                        ty: None,
                        span: pat_span,
                    }),
                });
            }
            ast::Pat::Field { span, .. } => {
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    *span,
                    "`字段: 模式` 只能出现在具名结构体模式内",
                ));
            }
            ast::Pat::Error => {}
        }
    }

    /// GL-04f：`match` 的元组/元组结构体/结构体/Box 不可反驳解构模式语义（resolve 去糖）。
    ///
    /// - `scrutinee` 求值一次 → 合成临时（元组临时名带元数 → checker 校验元数/类型）；
    /// - 每个分支用 `let` 解构展开绑定字段（嵌套/`mut`/`_`/`字段: 模式`/Drop 边界复用 let 路径）；
    /// - 带守卫的分支：`match guard { true => body, _ => 后续分支 }`；守卫 false 继续后续分支
    ///   （后续分支重读同一临时 → 该分支绑定字段由 checker 要求 Copy/纯数据，`guard_retry`）；
    /// - 第一个无守卫的不可反驳分支总是命中（终止臂），其后的分支不可达（忽略）；
    /// - 所有分支都带守卫（无终止臂）→ `E-MATCH-NON-EXHAUSTIVE`；
    /// - 与变体/字面量模式混用 → `E-TYPE-MISMATCH`（不静默）。
    fn resolve_destructure_match(
        &mut self,
        scrutinee: &ast::Expr,
        arms: &[ast::MatchArm],
        span: Span,
    ) -> HirExpr {
        let scrutinee_hir = self.resolve_expr(scrutinee);
        let irrefutable = |p: &ast::MatchPat| {
            matches!(
                p,
                ast::MatchPat::Destructure { .. } | ast::MatchPat::Wild | ast::MatchPat::Error
            )
        };
        // 终止臂 = 第一个无守卫的不可反驳臂；同时诊断与可反驳模式的混用。
        let mut terminal: Option<usize> = None;
        for (i, arm) in arms.iter().enumerate() {
            if !irrefutable(&arm.pat) {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        arm.span,
                        "`match` 的元组/结构体/Box 解构模式只能与不可反驳模式（`_`/解构）放在同一 match；不能与变体/字面量模式混用",
                    )
                    .with_help(
                        "被匹配值是元组/结构体时，分支写 `_`/元组/结构体模式；枚举/标量请用变体/字面量模式",
                    ),
                );
            }
            if irrefutable(&arm.pat) && arm.guard.is_none() && terminal.is_none() {
                terminal = Some(i);
            }
        }
        let Some((temp_pat, temp_span)) = arms.iter().find_map(|a| match &a.pat {
            ast::MatchPat::Destructure { pat, span } => Some((pat, *span)),
            _ => None,
        }) else {
            return HirExpr::new(HirExprKind::Error, span);
        };
        let mut stmts: Vec<HirStmt> = Vec::new();
        let tmp = self.expand_destructure_scrutinee(temp_pat, temp_span, scrutinee_hir, &mut stmts);
        // 终止臂（无守卫的不可反驳分支）：绑定 + body 作为回落终点。
        let mut rest: Option<HirExpr> = if let Some(t) = terminal {
            let arm = &arms[t];
            self.push_scope();
            let mut binds = Vec::new();
            if let ast::MatchPat::Destructure { pat, span } = &arm.pat {
                self.expand_destructure_bindings(tmp, pat, *span, &mut binds);
            }
            let body = self.resolve_expr(&arm.body);
            self.pop_scope();
            Some(HirExpr::new(
                HirExprKind::LetBlock {
                    stmts: binds,
                    tail: Box::new(body),
                    guard_retry: false,
                },
                arm.span,
            ))
        } else {
            self.diags.push(
                Diagnostic::error(
                    codes::MATCH_NON_EXHAUSTIVE,
                    span,
                    "带守卫的解构 `match` 必须以一条无守卫的不可反驳分支兜底（如 `_ => ...`）",
                )
                .with_help("补一条 `_ => ...` 兜底分支（守卫失败后执行它）"),
            );
            None
        };
        // 终止臂之前的带守卫不可反驳臂（逆序构造嵌套的 let-block + bool-match）。
        let before = terminal.unwrap_or(arms.len());
        for i in (0..before).rev() {
            let arm = &arms[i];
            if !irrefutable(&arm.pat) {
                continue; // 已诊断为模式混用
            }
            let Some(guard_expr) = arm.guard.as_ref() else {
                continue;
            };
            self.push_scope();
            let mut binds = Vec::new();
            if let ast::MatchPat::Destructure { pat, span } = &arm.pat {
                self.expand_destructure_bindings(tmp, pat, *span, &mut binds);
            }
            let guard_hir = self.resolve_expr(guard_expr);
            let body = self.resolve_expr(&arm.body);
            self.pop_scope();
            let fallback = rest
                .take()
                .unwrap_or_else(|| HirExpr::new(HirExprKind::Error, arm.span));
            let bool_match = HirExpr::new(
                HirExprKind::Match {
                    scrutinee: Box::new(guard_hir),
                    arms: vec![
                        HirArm {
                            pat: HirArmPat::Lit {
                                kind: crate::hir::HirArmLit::Bool(true),
                                ty: TyId(u32::MAX),
                                value: 0,
                            },
                            guard: None,
                            body,
                            span: arm.span,
                        },
                        HirArm {
                            pat: HirArmPat::Wild,
                            guard: None,
                            body: fallback,
                            span: arm.span,
                        },
                    ],
                },
                arm.span,
            );
            rest = Some(HirExpr::new(
                HirExprKind::LetBlock {
                    stmts: binds,
                    tail: Box::new(bool_match),
                    guard_retry: true,
                },
                arm.span,
            ));
        }
        let tail = rest.unwrap_or_else(|| HirExpr::new(HirExprKind::Error, span));
        HirExpr::new(
            HirExprKind::LetBlock {
                stmts,
                tail: Box::new(tail),
                guard_retry: false,
            },
            span,
        )
    }

    /// GL-04f：`if let <元组/结构体/Box 解构模式> = e [if guard] { then } [else ...]` 去糖——
    /// 不可反驳模式 ⇒ `let tmp = e; <绑定>; match (guard) { true => then, _ => else }`；
    /// 无守卫时以 `true` 作条件（else 不可达但仍解析/检查）。守卫失败走 else。
    /// `while let ...` 由 parser 改写为 `loop { if let ... else { break } }`，守卫失败走 break。
    #[allow(clippy::too_many_arguments)]
    fn resolve_iflet_destructure(
        &mut self,
        pat: &ast::Pat,
        pat_span: Span,
        scrutinee: HirExpr,
        guard: Option<&ast::Expr>,
        then: &ast::Block,
        otherwise: Option<&Stmt>,
        span: Span,
    ) -> HirStmt {
        self.push_scope();
        let mut stmts: Vec<HirStmt> = Vec::new();
        let tmp = self.expand_destructure_scrutinee(pat, pat_span, scrutinee, &mut stmts);
        self.expand_destructure_bindings(tmp, pat, pat_span, &mut stmts);
        let guard_hir = match guard {
            Some(g) => self.resolve_expr(g),
            None => HirExpr {
                kind: HirExprKind::Bool(true),
                ty: None,
                span,
            },
        };
        let then_block = self.resolve_block(then);
        self.pop_scope();
        let else_block = match otherwise {
            None => HirBlock::empty(),
            Some(Stmt::If {
                cond: ast::Expr::Bool(true, _),
                then: b,
                otherwise: None,
                ..
            }) => self.resolve_block(b),
            Some(other) => HirBlock {
                stmts: vec![self.resolve_stmt(other)],
                tail: None,
            },
        };
        let block_expr = |b: HirBlock| HirExpr {
            kind: HirExprKind::Block(Box::new(b)),
            ty: None,
            span,
        };
        let cond_match = HirExpr {
            kind: HirExprKind::Match {
                scrutinee: Box::new(guard_hir),
                arms: vec![
                    HirArm {
                        pat: HirArmPat::Lit {
                            kind: crate::hir::HirArmLit::Bool(true),
                            ty: TyId(u32::MAX),
                            value: 0,
                        },
                        guard: None,
                        body: block_expr(then_block),
                        span,
                    },
                    HirArm {
                        pat: HirArmPat::Wild,
                        guard: None,
                        body: block_expr(else_block),
                        span,
                    },
                ],
            },
            ty: None,
            span,
        };
        stmts.push(HirStmt::Semi(cond_match));
        HirStmt::Semi(HirExpr {
            kind: HirExprKind::Block(Box::new(HirBlock { stmts, tail: None })),
            ty: None,
            span,
        })
    }

    fn resolve_stmt(&mut self, stmt: &Stmt) -> HirStmt {
        match stmt {
            Stmt::Let {
                pat,
                ty,
                init,
                span,
            } => {
                let declared = ty.as_ref().map(|t| self.lower_type(t, *span));
                if matches!(pat, ast::Pat::Wild) {
                    if let Some(ast::Expr::Call { callee, .. }) = init {
                        if let ast::Expr::Path(name, sp) = &**callee {
                            if self
                                .fns
                                .get(name)
                                .is_some_and(|id| self.must_use_fns.contains(id))
                            {
                                self.warnings.push(Diagnostic::warning(
                                    codes::MUST_USE,
                                    *sp,
                                    format!("`{name}` 标了 `#[must_use]`，返回值被丢弃了"),
                                ));
                            }
                        }
                    }
                }
                // B3-R13：登记局部提示（`let mut c = C(0)` → 可写 owned；`let r: &mut C = …` / `let r = &mut …`
                // → 引用）。`let` 的初始化/类型已在本轮解析；仅用于闭包方法调用自动判写。
                let hint_is_ref = ty.as_ref().is_some_and(ast_type_is_ref)
                    || init.as_ref().is_some_and(ast_expr_is_ref);
                let init = init.as_ref().map(|e| self.resolve_expr(e));

                let (local, name, mutable) = match pat {
                    ast::Pat::Ident { name, mutable } => {
                        (self.declare(name, *span), name.clone(), *mutable)
                    }
                    ast::Pat::Wild => (LocalId(u32::MAX), "_".to_string(), false),
                    // 元组/盒模式由 `resolve_block` 展开（一般不会走到这里）；保持穷尽。
                    ast::Pat::Tuple { .. } => (LocalId(u32::MAX), "<tuple>".to_string(), false),
                    ast::Pat::Box { .. } => (LocalId(u32::MAX), "<box>".to_string(), false),
                    ast::Pat::Struct { .. } => (LocalId(u32::MAX), "<struct>".to_string(), false),
                    ast::Pat::Field { .. } => (LocalId(u32::MAX), "<field>".to_string(), false),
                    ast::Pat::Error => (LocalId(u32::MAX), "<error>".to_string(), false),
                };
                // B4-R2（GAP-25 P0）：`local_hints` 只被闭包 `&mut self` 自动判写消费，且判定是
                // `h.mutable && !h.is_ref`——缺省（不存在）与 `{mutable:false,is_ref:false}` 完全等价。
                // 旧每次 `let` 都 String clone + HashMap insert（readall 40k：40k 分配 + 40k 项的表扩容）；
                // 现在只登记真正可能触发判写的 `let mut` / 引用类绑定。
                if local.0 != u32::MAX && (mutable || hint_is_ref) {
                    self.local_hints.insert(
                        name.clone(),
                        LocalHint {
                            mutable,
                            is_ref: hint_is_ref,
                        },
                    );
                }

                // 记下来，函数末尾判"有没有被读过"（`_` 不记，自然不报）。
                // `_x` 开头与参数/`for` 变量同一约定：故意不用，不报。
                // 典型场景是 RAII 守卫：`let _cs = critical_section_enter()` 的值由 Drop 使用。
                if local.0 != u32::MAX && !name.starts_with('_') {
                    self.declared.push((local, name.clone(), *span, false));
                }

                HirStmt::Let {
                    local,
                    name,
                    mutable,
                    ty: declared,
                    init,
                }
            }
            Stmt::Assign { place, value, .. } => HirStmt::Assign {
                // 裸局部作为赋值目标 = "写"，**不算读**：
                // 规划 §8.2b「只写不读也报未使用」（否则 `let mut x = 0; ... x = 1`
                // 会被当成用了，用户看不出这个变量白存了）。
                place: match place {
                    ast::Expr::Path(name, span) => HirExpr {
                        kind: self.resolve_path_ctx(name, *span, false),
                        ty: None,
                        span: *span,
                    },
                    other => self.resolve_expr(other),
                },
                value: self.resolve_expr(value),
            },
            Stmt::AssignOp {
                place, op, value, ..
            } => HirStmt::AssignOp {
                // 复合赋值既读又写，place 必须按 read 解析（`x += 1` 算用了 x）
                place: self.resolve_expr(place),
                op: *op,
                value: self.resolve_expr(value),
            },
            Stmt::Expr(e) => HirStmt::Semi(self.resolve_expr(e)),
            Stmt::Semi(e) => HirStmt::Semi(self.resolve_expr(e)),
            Stmt::Unsafe { body, .. } => {
                self.unsafe_depth += 1;
                let body = self.resolve_block(body);
                self.unsafe_depth -= 1;
                HirStmt::Unsafe { body }
            }
            Stmt::Unchecked { body, .. } => HirStmt::Unchecked {
                body: self.resolve_block(body),
            },
            Stmt::If {
                cond,
                then,
                otherwise,
                ..
            } => {
                let cond = self.resolve_expr(cond);
                let then = self.resolve_block(then);
                let otherwise = otherwise.as_ref().map(|s| Box::new(self.resolve_stmt(s)));
                HirStmt::If {
                    cond,
                    then,
                    otherwise,
                }
            }
            // GL-04f（GAP-19 条件 3）：`if let P = e { then } else { else }`
            // 去糖为 `match e { P => { then }, _ => { else } }`（语句位；`HirExprKind::Block` 承载分支体）。
            // `while let` 已由 parser 改写成 `loop { if let ... else { break } }`。
            Stmt::IfLet {
                pat,
                scrutinee,
                guard,
                then,
                otherwise,
                span,
            } => {
                // GL-04f（2027-01-02）：不可反驳解构模式（元组/元组结构体/结构体/Box）。
                if let ast::MatchPat::Destructure {
                    pat: dpat,
                    span: pspan,
                } = pat
                {
                    let scrutinee_hir = self.resolve_expr(scrutinee);
                    return self.resolve_iflet_destructure(
                        dpat,
                        *pspan,
                        scrutinee_hir,
                        guard.as_ref(),
                        then,
                        otherwise.as_deref(),
                        *span,
                    );
                }
                let scrutinee = self.resolve_expr(scrutinee);
                self.push_scope();
                let pat = self.resolve_arm_pat(pat);
                let guard = guard.as_ref().map(|g| self.resolve_expr(g));
                let then_block = self.resolve_block(then);
                self.pop_scope();
                let block_expr = |b: HirBlock| HirExpr {
                    kind: HirExprKind::Block(Box::new(b)),
                    ty: None,
                    span: *span,
                };
                // `_` 模式无条件匹配：不建 match（对任意类型 scrutinee 都合法；只求值一次并丢弃），
                // 等价于「`let _ = e` 后执行 then」；else 不可达、不降级。
                if matches!(pat, HirArmPat::Wild) && guard.is_none() {
                    let mut stmts = vec![HirStmt::Let {
                        local: LocalId(u32::MAX),
                        name: "_".to_string(),
                        mutable: false,
                        ty: None,
                        init: Some(scrutinee),
                    }];
                    stmts.extend(then_block.stmts);
                    return HirStmt::Semi(block_expr(HirBlock {
                        stmts,
                        tail: then_block.tail,
                    }));
                }
                // else：无 → 空块；普通 `else { ... }`（parser 包成 `If { cond: true, then: block }`）→ 该块；
                // 其余（`else if` / `else if let`）→ 单语句块（嵌套语句在其内执行）。
                let else_block = match otherwise.as_deref() {
                    None => HirBlock::empty(),
                    Some(Stmt::If {
                        cond: ast::Expr::Bool(true, _),
                        then: b,
                        otherwise: None,
                        ..
                    }) => self.resolve_block(b),
                    Some(other) => HirBlock {
                        stmts: vec![self.resolve_stmt(other)],
                        tail: None,
                    },
                };
                let arms = vec![
                    HirArm {
                        pat,
                        guard,
                        body: block_expr(then_block),
                        span: *span,
                    },
                    HirArm {
                        pat: HirArmPat::Wild,
                        guard: None,
                        body: block_expr(else_block),
                        span: *span,
                    },
                ];
                HirStmt::Semi(HirExpr {
                    kind: HirExprKind::Match {
                        scrutinee: Box::new(scrutinee),
                        arms,
                    },
                    ty: None,
                    span: *span,
                })
            }
            // GL-04f（GAP-19 条件 3）：`let P = e else { ... }`。绑定进入**当前**作用域（后续语句可见）；
            // else 块先解析（此时绑定尚未 declare → else 里看不到绑定，符合作用域规则）。
            Stmt::LetElse {
                pat,
                init,
                guard,
                else_block,
                ..
            } => {
                let scrutinee = self.resolve_expr(init);
                let else_block = self.resolve_block(else_block);
                let pat = self.resolve_arm_pat(pat);
                // 守卫在模式绑定已声明后解析（可读绑定）；else 已在绑定前解析（看不到绑定）。
                let guard = guard.as_ref().map(|g| self.resolve_expr(g));
                HirStmt::LetElse {
                    pat,
                    scrutinee,
                    guard,
                    else_block,
                }
            }
            Stmt::While { cond, body, .. } => {
                let cond = self.resolve_expr(cond);
                let body = self.resolve_block(body);
                HirStmt::While { cond, body }
            }
            Stmt::For {
                var,
                start,
                end,
                body,
                span,
            } => {
                // 范围两端在变量作用域**外**求值；循环变量只活在循环体里（不可变）。
                let start = self.resolve_expr(start);
                let end = self.resolve_expr(end);
                self.push_scope();
                let local = self.declare(var, *span);
                // 未使用的循环变量也报 `W-UNUSED-VARIABLE`（和 `let` 一致）；
                // `_` / `_x` 开头按约定表示"故意不用"。
                if !var.starts_with('_') {
                    self.declared.push((local, var.clone(), *span, false));
                }
                let body = self.resolve_block(body);
                self.pop_scope();
                HirStmt::For {
                    local,
                    start,
                    end,
                    body,
                }
            }
            Stmt::ForEach {
                var,
                iter,
                body,
                span,
            } => {
                // 切片表达式在循环变量作用域外求值；循环变量只活在循环体里（不可变）。
                let iter = self.resolve_expr(iter);
                self.push_scope();
                let local = self.declare(var, *span);
                if !var.starts_with('_') {
                    self.declared.push((local, var.clone(), *span, false));
                }
                let body = self.resolve_block(body);
                self.pop_scope();
                HirStmt::ForEach { local, iter, body }
            }
            Stmt::Loop { body, .. } => HirStmt::Loop {
                body: self.resolve_block(body),
            },
            Stmt::Break(_) => HirStmt::Break,
            Stmt::Continue(_) => HirStmt::Continue,
            Stmt::Return { value, .. } => {
                HirStmt::Return(value.as_ref().map(|e| self.resolve_expr(e)))
            }
            Stmt::Error => HirStmt::Error,
        }
    }

    // ------------------------------------------------------------------
    // 表达式
    // ------------------------------------------------------------------

    fn resolve_expr(&mut self, e: &ast::Expr) -> HirExpr {
        let span = e.span();
        let kind = match e {
            ast::Expr::Str(s, _) => HirExprKind::StrLit { value: s.clone() },
            ast::Expr::FormatStr { parts, span } => {
                let mut out = Vec::new();
                for p in parts {
                    match p {
                        ast::FormatPart::Lit(s) => out.push(HirFormatPart::Lit(s.clone())),
                        ast::FormatPart::Named(name) => {
                            if let Some(id) = self.lookup(name) {
                                // `@x` 也算读取 x（否则会误报 W-UNUSED-VARIABLE）
                                self.read_locals.insert(id);
                                out.push(HirFormatPart::Interp {
                                    expr: HirExpr {
                                        kind: HirExprKind::Local(id),
                                        ty: None,
                                        span: *span,
                                    },
                                    spec: ast::FormatSpec::plain(),
                                });
                            } else if let Some(id) = self.consts.get(name).copied() {
                                // 2027-01-01 GL-04f：`@name` 也取顶层 `const`（13 章规范表：取局部/常量）；
                                // 与 `@{name}` 走同一 Const 节点（前置登记，前向引用可用）。
                                self.check_internal(name, *span, InternalKind::Const);
                                out.push(HirFormatPart::Interp {
                                    expr: HirExpr {
                                        kind: HirExprKind::Const(id),
                                        ty: None,
                                        span: *span,
                                    },
                                    spec: ast::FormatSpec::plain(),
                                });
                            } else if let Some((lib, original)) = self.imported.get(name) {
                                // `use 库::常量` 绑定后的裸名也可 `@name`（与 `@{name}` 一致）。
                                out.push(HirFormatPart::Interp {
                                    expr: HirExpr {
                                        kind: HirExprKind::LibConst {
                                            lib: lib.clone(),
                                            name: original.clone(),
                                        },
                                        ty: None,
                                        span: *span,
                                    },
                                    spec: ast::FormatSpec::plain(),
                                });
                            } else {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNDEFINED_NAME,
                                        *span,
                                        format!("`@{name}` 里的 `{name}` 没有定义"),
                                    )
                                    .with_help(
                                        "`@name` 只接受局部变量/参数/顶层 `const`；字段/表达式用 `@{...}`",
                                    ),
                                );
                            }
                        }
                        ast::FormatPart::Interp { expr, spec } => {
                            out.push(HirFormatPart::Interp {
                                expr: self.resolve_expr(expr),
                                spec: *spec,
                            });
                        }
                    }
                }
                HirExprKind::Format { parts: out }
            }
            ast::Expr::Int { value, suffix, .. } => HirExprKind::Int {
                value: *value,
                suffix: suffix.clone(),
            },
            ast::Expr::Float { value, suffix, .. } => HirExprKind::Float {
                value: *value,
                suffix: suffix.clone(),
            },
            ast::Expr::Char(c, _) => HirExprKind::Char(*c),

            ast::Expr::Bool(b, _) => HirExprKind::Bool(*b),

            ast::Expr::Path(name, name_span) => self.resolve_path(name, *name_span),

            // GL-04b：显式泛型实参必须在 mono 前置 pass 被实例化改写；走到 resolve 说明缺失/未处理。
            ast::Expr::GenericPath {
                name, rest, span, ..
            } => {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        *span,
                        format!("泛型路径 `{name}::<...>` 未实例化（{}）", rest.join("::")),
                    )
                    .with_help("GL-04b：泛型调用/构造请用显式 turbofish（`f::<T>(...)`/`Enum::<T>::Variant`）；若仍报错请报 Lead/登记 open-issues"),
                );
                HirExprKind::Error
            }

            // GL-11a 主线 R8（2026-12-19）：布局内建（BI-12/13/14）——目标类型在这里定型。
            ast::Expr::Layout {
                kind,
                ty,
                field,
                span,
            } => HirExprKind::Layout {
                kind: *kind,
                ty: self.lower_type(ty, *span),
                field: field.clone(),
            },

            ast::Expr::Unary { op, expr, .. } => HirExprKind::Unary {
                op: lower_unop(*op),
                expr: Box::new(self.resolve_expr(expr)),
            },

            ast::Expr::Binary { op, lhs, rhs, .. } => HirExprKind::Binary {
                op: *op,
                lhs: Box::new(self.resolve_expr(lhs)),
                rhs: Box::new(self.resolve_expr(rhs)),
            },

            ast::Expr::Cast { expr, ty, span } => HirExprKind::Cast {
                expr: Box::new(self.resolve_expr(expr)),
                ty: self.lower_type(ty, *span),
            },

            ast::Expr::Call { callee, args, .. } => {
                let callee_span = callee.span();
                let callee = self.resolve_callee(callee);
                self.gate_platform_alloc(callee_span, &callee);
                let args = args.iter().map(|a| self.resolve_expr(a)).collect();
                HirExprKind::Call { callee, args }
            }

            ast::Expr::Field { base, name, .. } => HirExprKind::Field {
                base: Box::new(self.resolve_expr(base)),
                name: name.clone(),
            },

            // D65 S2a：方法调用语法先落地（`recv.m(args)`）；语义（静态分派）下一阶段，
            // 这里只做名字/实参的解析，**不静默当字段**。
            ast::Expr::MethodCall {
                recv, method, args, ..
            } => HirExprKind::MethodCall {
                recv: Box::new(self.resolve_expr(recv)),
                method: method.clone(),
                args: args.iter().map(|a| self.resolve_expr(a)).collect(),
                target: None,
            },

            ast::Expr::Index { base, index, .. } => HirExprKind::Index {
                base: Box::new(self.resolve_expr(base)),
                index: Box::new(self.resolve_expr(index)),
            },

            // 第 237 轮：`v[a..b]` —— Vec 切片（`&[T]` 视图）。
            // 2027-01-01 GL-04f（GAP-33 F8）：缺省 start 去糖为 usize 字面量 `0`；缺省 end 保留
            // None，由 lower 从基的 len 取（不引入隐藏调用/分配）。
            ast::Expr::Slice {
                base, start, end, ..
            } => {
                let start_hir = match start {
                    Some(start) => self.resolve_expr(start),
                    None => HirExpr {
                        kind: HirExprKind::Int {
                            value: 0,
                            suffix: None,
                        },
                        ty: None,
                        span,
                    },
                };
                HirExprKind::Slice {
                    base: Box::new(self.resolve_expr(base)),
                    start: Box::new(start_hir),
                    end: end.as_ref().map(|e| Box::new(self.resolve_expr(e))),
                }
            }

            // D67 S3：闭包 —— 允许捕获外层局部（按值复制进 env）。
            ast::Expr::Closure {
                params,
                ret,
                body,
                span,
            } => {
                let floor = self.scopes.len();
                self.closure_floor.push(floor);
                self.capture_stack.push(Vec::new());
                // B3-R7/R13：先预扫描闭包体里被写的名字（含 `&mut self` 方法调用），供捕获方式判定。
                let mut_names =
                    collect_mutated_names(body, &self.local_hints, &self.mut_only_methods);
                self.capture_mut_stack.push(mut_names);
                self.push_scope();
                // 第一个参数是隐藏的 env 指针（类型 checker 填）
                let env_local = self.declare("__env", *span);
                let mut hir_params = vec![HirParam {
                    name: "__env".to_string(),
                    ty: TyId(0),
                    local: env_local,
                }];
                let mut user_param_tys = Vec::new();
                for (name, ty) in params {
                    let ty = self.lower_type(ty, *span);
                    let local = self.declare(name, *span);
                    user_param_tys.push(ty);
                    hir_params.push(HirParam {
                        name: name.clone(),
                        ty,
                        local,
                    });
                }
                // **先占 FnId 再解析 body**：保证外层闭包 FnId 小于内层闭包，
                // checker 才能先给外层补 env/捕获类型、再检查内层。
                let id = FnId(self.closure_base + self.closure_fns.len() as u32);
                self.closure_fns.push(HirFn {
                    name: format!("__closure_{}", id.0),
                    attrs: Vec::new(),
                    no_mangle: false,
                    no_alloc: false,
                    blocking: false,
                    inline: false,
                    cold: false,
                    deprecated: None,
                    must_use: false,
                    section: None,
                    internal: false,
                    is_user_domain: false,
                    interrupt: None,
                    is_unsafe: false,
                    is_const: false,
                    abi: None,
                    is_decl: false,
                    env_param: Some(env_local),
                    env_ty: None,
                    captures: Vec::new(),
                    params: Vec::new(),
                    ret: TyId(0),
                    body: HirBlock::empty(),
                    span: *span,
                });
                // B3-R13：闭包体内的 `let` 提示只在本体期间有效（嵌套闭包可看见）；结束后恢复外层提示。
                let saved_hints = self.local_hints.clone();
                let body = self.resolve_block(body);
                self.local_hints = saved_hints;
                self.pop_scope();
                self.closure_floor.pop();
                let drafts = self.capture_stack.pop().unwrap_or_default();
                self.capture_mut_stack.pop();
                let ret_ty = self.lower_type(ret, *span);
                let slot = (id.0 - self.closure_base) as usize;
                if drafts.is_empty() {
                    // 非捕获闭包：仍然是一个普通函数指针（与旧行为一致，不用 env 参数）
                    self.closure_fns[slot].env_param = None;
                    self.closure_fns[slot].params = hir_params.split_off(1);
                    self.closure_fns[slot].ret = ret_ty;
                    self.closure_fns[slot].body = body;
                    return HirExpr {
                        kind: HirExprKind::FnRef(id),
                        ty: None,
                        span: *span,
                    };
                }
                self.closure_fns[slot].params = hir_params;
                self.closure_fns[slot].ret = ret_ty;
                self.closure_fns[slot].body = body;
                self.closure_fns[slot].captures = drafts
                    .iter()
                    .map(|d| HirCapture {
                        local: d.new_local,
                        ty: TyId(0),
                    })
                    .collect();
                // 创建表达式：env 值 = 每个捕获源局部（快照，按值复制）
                // B3-R7/R8：`by_mut_ref` 的捕获项 = `&mut source`（引用进 env；body 里读写作 `*nl`）；
                // 其余仍按值快照（`Local(source)`）。
                let env: Vec<HirExpr> = drafts
                    .iter()
                    .map(|d| {
                        let kind = if d.by_mut_ref {
                            HirExprKind::Unary {
                                op: UnOp::RefMut,
                                expr: Box::new(HirExpr {
                                    kind: HirExprKind::Local(d.source_local),
                                    ty: None,
                                    span: *span,
                                }),
                            }
                        } else {
                            HirExprKind::Local(d.source_local)
                        };
                        HirExpr {
                            kind,
                            ty: None,
                            span: *span,
                        }
                    })
                    .collect();
                HirExprKind::Closure {
                    fn_id: id,
                    env,
                    params: user_param_tys,
                    ret: ret_ty,
                }
            }

            ast::Expr::Variant { path, span } => self.resolve_variant(path, *span),

            // L8c G3：`expr?`（语义/降级在 checker + MIR）
            ast::Expr::Try { expr, .. } => HirExprKind::Try {
                expr: Box::new(self.resolve_expr(expr)),
            },

            ast::Expr::Tuple { elems, .. } => HirExprKind::Tuple {
                elems: elems.iter().map(|e| self.resolve_expr(e)).collect(),
            },
            ast::Expr::Match {
                scrutinee,
                arms,
                span,
            } => {
                // GL-04f（2027-01-02）：含元组/元组结构体/结构体/Box 解构模式 → 不可反驳解构去糖。
                if arms
                    .iter()
                    .any(|a| matches!(a.pat, ast::MatchPat::Destructure { .. }))
                {
                    return self.resolve_destructure_match(scrutinee, arms, *span);
                }
                let scrutinee = Box::new(self.resolve_expr(scrutinee));
                let mut resolved = Vec::with_capacity(arms.len());
                for arm in arms {
                    // 每个分支独立作用域：绑定只在该分支体内可见
                    self.push_scope();
                    let pat = self.resolve_arm_pat(&arm.pat);
                    let guard = arm.guard.as_ref().map(|g| self.resolve_expr(g));
                    let body = self.resolve_expr(&arm.body);
                    self.pop_scope();
                    resolved.push(HirArm {
                        pat,
                        guard,
                        body,
                        span: arm.span,
                    });
                }
                let arms = resolved;
                HirExprKind::Match { scrutinee, arms }
            }

            ast::Expr::Repeat { value, count, span } => {
                let v = self.resolve_expr(value);
                // GL-11a R3/R4：`[v; N]` 的次数是常量表达式（R3 顶层 const 名；R4 任意常量表达式）。
                let n = self
                    .resolve_const_len_expr(count, *span, "重复次数")
                    .unwrap_or(0);
                let never = self.types.never();
                let arr = self.types.array(never, n);
                HirExprKind::Repeat {
                    value: Box::new(v),
                    count: n,
                    ty: arr,
                }
            }
            ast::Expr::ArrayLit { elems, span } => {
                let resolved: Vec<HirExpr> = elems.iter().map(|e| self.resolve_expr(e)).collect();
                // 类型在检查阶段定型（元素类型可能靠字面量落位）
                let _ = span;
                let never = self.types.never();
                let arr = self.types.array(never, elems.len() as u64);
                HirExprKind::ArrayLit {
                    elems: resolved,
                    ty: arr,
                }
            }

            ast::Expr::Paren(inner) => return self.resolve_expr(inner),

            // 2027-01-02 GL-04f：块表达式（`match` 分支体 `pat => { ... }` 等）→ HIR 块。
            ast::Expr::Block { block, .. } => {
                let b = self.resolve_block(block);
                HirExprKind::Block(Box::new(b))
            }

            ast::Expr::Asm(asm) => {
                let mut inputs = Vec::new();
                for op in &asm.operands {
                    match op {
                        ast::AsmOperand::In { expr, reg } => {
                            inputs.push((reg.clone(), self.resolve_expr(expr)));
                        }
                        ast::AsmOperand::Out { .. } => {}
                        // P0-12：`inout`/`lateout`/`clobber` 以前被**静默丢弃**——
                        // 写了不生效比报错更危险（用户以为约束生效了）。v1 只支持
                        // `in(..)`/`out(..)`，其余显式报错。
                        ast::AsmOperand::InOut { reg, .. } => {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    asm.span,
                                    format!("`inout({reg})` 还没实现"),
                                )
                                .with_help("v1 只支持 `in(..)` 和 `out(..)`；需要读写同一个寄存器请拆成 out + in"),
                            );
                        }
                        ast::AsmOperand::LateOut { reg, .. } => {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    asm.span,
                                    format!("`lateout({reg})` 还没实现"),
                                )
                                .with_help("v1 只支持 `in(..)` 和 `out(..)`"),
                            );
                        }
                        ast::AsmOperand::Clobber(name) => {
                            // 第 146 轮（23 章 BAR-3）：普通 `asm!` 默认已带 `~{memory}`，
                            // 所以 `clobber("memory")` 接受（幂等）；但 `options(pure|nomem)`
                            // 承诺不读写内存，与它冲突。其它 clobber 仍未实现 → 显式报错。
                            if name != "memory" {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        asm.span,
                                        format!("`clobber({name})` 还没实现"),
                                    )
                                    .with_help(
                                        "v1 的 `asm!` 只支持 `clobber(\"memory\")`（普通 asm 默认已带 `~{memory}`）；其它寄存器请用 `out` 约束或写进模板",
                                    ),
                                );
                            } else if asm.options.iter().any(|o| o == "pure" || o == "nomem") {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::ASM_OPTION,
                                        asm.span,
                                        "`clobber(\"memory\")` 与 `options(pure)`/`options(nomem)` 冲突",
                                    )
                                    .with_help(
                                        "`pure`/`nomem` 承诺不读写内存；要么去掉 `clobber(\"memory\")`，要么去掉 `pure`/`nomem`",
                                    ),
                                );
                            }
                        }
                    }
                }
                let mut outputs = Vec::new();
                for op in &asm.operands {
                    if let ast::AsmOperand::Out { reg, place } = op {
                        outputs.push((reg.clone(), self.resolve_expr(place)));
                    }
                }
                HirExprKind::Asm {
                    template: asm.template.clone(),
                    inputs,
                    outputs,
                    options: asm.options.clone(),
                }
            }

            ast::Expr::Error(_) => HirExprKind::Error,
        };

        HirExpr::new(kind, span)
    }

    /// `E::Variant` → (枚举 TyId, 变体下标)
    fn resolve_variant(&mut self, path: &[String], span: Span) -> HirExprKind {
        if path.len() < 2 {
            self.diags.push(
                Diagnostic::error(codes::VARIANT_UNKNOWN, span, "变体要写成 `枚举::变体`")
                    .with_help("例如 `Error::Timeout`"),
            );
            return HirExprKind::Error;
        }

        let enum_name = &path[0];
        let variant_name = &path[1];

        // L8c G3：prelude 泛型变体（实例由 checker 按上下文填）
        if enum_name == "Result" || enum_name == "Option" {
            let allowed: &[&str] = if enum_name == "Result" {
                &["Ok", "Err"]
            } else {
                &["Some", "None"]
            };
            if !allowed.contains(&variant_name.as_str()) {
                self.diags.push(
                    Diagnostic::error(
                        codes::VARIANT_UNKNOWN,
                        span,
                        format!("`{enum_name}` 没有变体 `{variant_name}`"),
                    )
                    .with_help(format!("可用变体：{}", allowed.join("、"))),
                );
                return HirExprKind::Error;
            }
            return HirExprKind::PreludeVariant {
                enum_name: enum_name.clone(),
                variant: variant_name.clone(),
                enum_ty: TyId(u32::MAX),
                index: u32::MAX,
            };
        }

        // GL-08（2027-01-02）：`std::fs::OpenMode` 的无载荷变体（Read/Write/Append/ReadWrite）。
        if enum_name == "OpenMode" {
            let allowed: &[&str] = &["Read", "Write", "Append", "ReadWrite"];
            let enum_ty = open_mode_ty_for(&mut self.types);
            if !allowed.contains(&variant_name.as_str()) {
                self.diags.push(
                    Diagnostic::error(
                        codes::VARIANT_UNKNOWN,
                        span,
                        format!("`OpenMode` 没有变体 `{variant_name}`"),
                    )
                    .with_help(format!("可用变体：{}", allowed.join("、"))),
                );
                return HirExprKind::Error;
            }
            let index = self
                .types
                .variant_index(enum_ty, variant_name)
                .unwrap_or_default() as u32;
            return HirExprKind::Variant { enum_ty, index };
        }

        // GL-08（2027-01-02）：`std::io::ErrorKind` 的无载荷变体（稳定错误类别）。
        if enum_name == "ErrorKind" {
            let allowed: &[&str] = &[
                "NotFound",
                "PermissionDenied",
                "AlreadyExists",
                "InvalidInput",
                "InvalidData",
                "TimedOut",
                "Interrupted",
                "UnexpectedEof",
                "WriteZero",
                "Unsupported",
                "OutOfMemory",
                "Other",
            ];
            let enum_ty = error_kind_ty_for(&mut self.types);
            if !allowed.contains(&variant_name.as_str()) {
                self.diags.push(
                    Diagnostic::error(
                        codes::VARIANT_UNKNOWN,
                        span,
                        format!("`ErrorKind` 没有变体 `{variant_name}`"),
                    )
                    .with_help(format!("可用变体：{}", allowed.join("、"))),
                );
                return HirExprKind::Error;
            }
            let index = self
                .types
                .variant_index(enum_ty, variant_name)
                .unwrap_or_default() as u32;
            return HirExprKind::Variant { enum_ty, index };
        }

        // GL-11h R11（2027-01-02）：`std::ffi::AbiError` 的无载荷变体。
        if enum_name == "AbiError" {
            let allowed: &[&str] = &["UnsupportedVersion"];
            let enum_ty = abi_error_ty_for(&mut self.types);
            if !allowed.contains(&variant_name.as_str()) {
                self.diags.push(
                    Diagnostic::error(
                        codes::VARIANT_UNKNOWN,
                        span,
                        format!("`AbiError` 没有变体 `{variant_name}`"),
                    )
                    .with_help(format!("可用变体：{}", allowed.join("、"))),
                );
                return HirExprKind::Error;
            }
            let index = self
                .types
                .variant_index(enum_ty, variant_name)
                .unwrap_or_default() as u32;
            return HirExprKind::Variant { enum_ty, index };
        }

        // GL-11c R8/R12（2027-01-02）：`std::alloc::AllocError` 的无载荷变体。
        if enum_name == "AllocError" {
            let allowed: &[&str] = &["OutOfMemory", "InvalidLayout"];
            let enum_ty = alloc_error_ty_for(&mut self.types);
            if !allowed.contains(&variant_name.as_str()) {
                self.diags.push(
                    Diagnostic::error(
                        codes::VARIANT_UNKNOWN,
                        span,
                        format!("`AllocError` 没有变体 `{variant_name}`"),
                    )
                    .with_help(format!("可用变体：{}", allowed.join("、"))),
                );
                return HirExprKind::Error;
            }
            let index = self
                .types
                .variant_index(enum_ty, variant_name)
                .unwrap_or_default() as u32;
            return HirExprKind::Variant { enum_ty, index };
        }

        // GL-04e：跨包显式引用 `#[internal]` 枚举（构造/模式）→ E-ITEM-INTERNAL。
        if self.type_names.contains_key(enum_name) {
            self.check_internal(enum_name, span, InternalKind::Type);
        }
        let Some(&enum_ty) = self.type_names.get(enum_name) else {
            self.diags.push(
                Diagnostic::error(
                    codes::UNKNOWN_TYPE,
                    span,
                    format!("找不到枚举 `{enum_name}`"),
                )
                .with_help("先定义 `enum {enum_name} {{ ... }}`"),
            );
            return HirExprKind::Error;
        };

        match self.types.variant_index(enum_ty, variant_name) {
            Some(index) => HirExprKind::Variant {
                enum_ty,
                index: index as u32,
            },
            None => {
                let list = match self.types.data(enum_ty) {
                    l_types::TyData::Enum(id) => self
                        .types
                        .enum_def(*id)
                        .map(|def| {
                            def.variants
                                .iter()
                                .map(|v| v.name.clone())
                                .collect::<Vec<_>>()
                                .join("、")
                        })
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                self.diags.push(
                    Diagnostic::error(
                        codes::VARIANT_UNKNOWN,
                        span,
                        format!("枚举 `{enum_name}` 没有变体 `{variant_name}`"),
                    )
                    .with_help(format!("可用变体：{list}")),
                );
                HirExprKind::Error
            }
        }
    }

    fn resolve_arm_pat(&mut self, pat: &ast::MatchPat) -> HirArmPat {
        match pat {
            ast::MatchPat::Wild => HirArmPat::Wild,
            ast::MatchPat::Error => HirArmPat::Wild,
            ast::MatchPat::Int {
                value,
                suffix,
                negative,
                ..
            } => HirArmPat::Lit {
                kind: crate::hir::HirArmLit::Int {
                    value: *value,
                    suffix: suffix.clone(),
                    negative: *negative,
                },
                ty: TyId(u32::MAX),
                value: 0,
            },
            ast::MatchPat::Bool { value, .. } => HirArmPat::Lit {
                kind: crate::hir::HirArmLit::Bool(*value),
                ty: TyId(u32::MAX),
                value: 0,
            },
            ast::MatchPat::Char { value, .. } => HirArmPat::Lit {
                kind: crate::hir::HirArmLit::Char(*value),
                ty: TyId(u32::MAX),
                value: 0,
            },
            // GL-04b S4：显式泛型枚举模式应由 mono 改写为 Variant；此处兜底报错（不静默）。
            ast::MatchPat::GenericVariant {
                name,
                variant,
                span,
                ..
            } => {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        *span,
                        format!("泛型枚举模式 `{name}::<...>::{variant}` 未实例化"),
                    )
                    .with_help("请确认 mono 前置 pass 已处理；若仍报错请报 Lead/登记 open-issues"),
                );
                HirArmPat::Wild
            }
            ast::MatchPat::Variant {
                path,
                bindings,
                span,
            } => {
                let kind = self.resolve_variant(path, *span);
                let locals: Vec<Option<LocalId>> = bindings
                    .iter()
                    .map(|b| b.as_ref().map(|name| self.declare(name, *span)))
                    .collect();
                if let HirExprKind::PreludeVariant {
                    enum_name, variant, ..
                } = kind
                {
                    return HirArmPat::PreludeVariant {
                        enum_name,
                        variant,
                        bindings: locals,
                        enum_ty: TyId(u32::MAX),
                        index: u32::MAX,
                    };
                }
                let HirExprKind::Variant { enum_ty, index } = kind else {
                    return HirArmPat::Wild;
                };

                HirArmPat::Variant {
                    enum_ty,
                    index,
                    bindings: locals,
                }
            }
            // GL-04f：解构模式只在 `match`/`if let`/`while let` 的解糖路径处理；
            // 到了这里说明用于不支持的位置（如 `let ... else` 的可反驳模式），显式报错。
            ast::MatchPat::Destructure { span, .. } => {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        *span,
                        "该处的元组/结构体/Box 模式暂不支持（解构模式仅支持 `match`/`if let`/`while let`）",
                    )
                    .with_help("先用 `let` 解构，再使用普通可反驳模式"),
                );
                HirArmPat::Wild
            }
        }
    }

    fn resolve_path(&mut self, name: &str, span: Span) -> HirExprKind {
        self.resolve_path_ctx(name, span, true)
    }

    /// `counts_as_read = false` 只用于赋值目标（裸局部）：写不算读。
    fn resolve_path_ctx(&mut self, name: &str, span: Span, counts_as_read: bool) -> HirExprKind {
        if let Some((depth, local)) = self.lookup_scoped(name) {
            // B4-R2（GAP-25 P0）：无闭包（`capture_stack` 空）= 最常见（readall 40k 全部 120k 查找）——
            // 直接登记 read 并返回 `Local`，省 `closure_floor`/`capture_stack.get` 两次判断。
            if self.capture_stack.is_empty() {
                if counts_as_read {
                    self.read_locals.insert(local);
                }
                return HirExprKind::Local(local);
            }
            if let Some(floor) = self.closure_floor.last().copied() {
                if depth < floor {
                    // D67 S3：捕获——默认把值复制进 env（快照）；多层闭包时逐层穿透捕获。
                    // B3-R7/R8（FnMut）：若该名字在本闭包体内被写（预扫描）且源是直接外层函数的局部
                    // → 按 `&mut` 引用捕获，body 里的引用改写成 `*nl`。
                    let k = self.capture_stack.len().saturating_sub(1);
                    let by_mut_requested = self
                        .capture_mut_stack
                        .last()
                        .is_some_and(|s| s.contains(name));
                    let nl = self.ensure_capture(k, name, span, local, depth, by_mut_requested);
                    if counts_as_read {
                        self.read_locals.insert(local);
                    }
                    let by_mut = self
                        .capture_stack
                        .get(k)
                        .and_then(|c| c.iter().find(|d| d.new_local == nl))
                        .is_some_and(|d| d.by_mut_ref);
                    if by_mut {
                        return HirExprKind::Unary {
                            op: UnOp::Deref,
                            expr: Box::new(HirExpr {
                                kind: HirExprKind::Local(nl),
                                ty: None,
                                span,
                            }),
                        };
                    }
                    return HirExprKind::Local(nl);
                }
            }
            // B3-R7（FnMut 第一刀）：按 `&mut` 捕获的影子局部已插进本闭包作用域——之后每次读/写它
            // 都会走「非捕获」分支直接拿到 `Local(nl)`（类型 `&mut T`）；这里统一包一层 `*nl`。
            let k = self.capture_stack.len().saturating_sub(1);
            let by_mut_shadow = self
                .capture_stack
                .get(k)
                .is_some_and(|c| c.iter().any(|d| d.new_local == local && d.by_mut_ref));
            if by_mut_shadow {
                return HirExprKind::Unary {
                    op: UnOp::Deref,
                    expr: Box::new(HirExpr {
                        kind: HirExprKind::Local(local),
                        ty: None,
                        span,
                    }),
                };
            }
            if counts_as_read {
                self.read_locals.insert(local);
            }
            return HirExprKind::Local(local);
        }
        // 全局：名字出现在表达式里 = 取它的地址（类型 `*mut T`）
        if let Some((index, ty, mutable)) = self.statics.get(name).copied() {
            // GL-04e：跨包引用 `#[internal]` 静态量 → E-ITEM-INTERNAL。
            self.check_internal(name, span, InternalKind::Static);
            // 规划 §5.5「`static mut` 只在 `unsafe`」：可变全局的地址也不许在安全代码里取。
            // 之前这条没执行，`IDT as usize` 在 unsafe 外面照样通过——静默放行安全语义。
            if mutable && self.unsafe_depth == 0 && !self.in_static_init {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSAFE_REQUIRED,
                        span,
                        format!("`{name}` 是 `static mut`，访问它必须包在 `unsafe` 里"),
                    )
                    .with_help("写成 `unsafe { ... }` 并给出理由：`#[unsafe(reason = \"...\")]`"),
                );
            }
            let p = self.types.ptr(mutable, ty);
            return HirExprKind::GlobalAddr { index, ty: p };
        }
        if let Some(id) = self.consts.get(name).copied() {
            // GL-04e：跨包引用 `#[internal]` 常量 → E-ITEM-INTERNAL。
            self.check_internal(name, span, InternalKind::Const);
            return HirExprKind::Const(id);
        }
        if let Some((lib, original)) = self.imported.get(name) {
            return HirExprKind::LibConst {
                lib: lib.clone(),
                name: original.clone(),
            };
        }

        // L9a：函数名出现在表达式位置 = 取函数指针
        if let Some(id) = self.fns.get(name).copied() {
            // GL-04e：跨包取 `#[internal]` 函数地址/函数指针 → E-ITEM-INTERNAL。
            self.check_internal(name, span, InternalKind::Fn);
            return HirExprKind::FnRef(id);
        }

        let known = self.libs.libs();
        let hint = if known.is_empty() {
            "没有导入这个常量；用 `use 库::名字` 引入".to_string()
        } else {
            format!("已知的库：{}", known.join("、"))
        };

        self.diags.push(
            Diagnostic::error(codes::UNDEFINED_NAME, span, format!("找不到名字 `{name}`"))
                .with_help(hint),
        );
        HirExprKind::Error
    }

    /// GL-08 G8-5b（GAP-20）：`has_alloc=false` 且未注入用户分配器时，会分配的内建 API
    /// 在编译期报 `E-PLATFORM-NO-ALLOC`（24 章 §4.7 R-24.7-d、§4.4-c）。
    /// 不分配的内建（`string_new`/`vec_new`/`hashmap_new`/`format_into`/`print`/`kprint`/str 查询等）不拦；
    /// `alloc`/`free` 在各自分支单独报（说明更具体）。`free`/`string_free`/`vec_free`/`box_take` 是释放不是分配点。
    fn gate_platform_alloc(&mut self, span: Span, callee: &Callee) {
        if self.platform.has_alloc || self.user_allocator {
            return;
        }
        let what: Option<&str> = match callee {
            Callee::Format => Some("format"),
            Callee::BoxNew => Some("Box::new/box_new"),
            Callee::BoxTryNew => Some("Box::try_new/box_try_new"),
            Callee::String(kind) => match kind {
                crate::hir::StringBuiltin::From => Some("string_from"),
                crate::hir::StringBuiltin::TryFrom => Some("string_try_from"),
                crate::hir::StringBuiltin::FromUtf8 => Some("string_from_utf8"),
                crate::hir::StringBuiltin::PushStr => Some("string_push_str"),
                crate::hir::StringBuiltin::TryPushStr => Some("string_try_push_str"),
                crate::hir::StringBuiltin::TryWithCapacity => Some("string_try_with_capacity"),
                crate::hir::StringBuiltin::WithCapacity => Some("string_with_capacity"),
                crate::hir::StringBuiltin::Reserve => Some("string_reserve"),
                crate::hir::StringBuiltin::TryReserve => Some("string_try_reserve"),
                crate::hir::StringBuiltin::PushChar => Some("string_push_char"),
                crate::hir::StringBuiltin::TryPushChar => Some("string_try_push_char"),
                crate::hir::StringBuiltin::ShrinkToFit => Some("string_shrink_to_fit"),
                crate::hir::StringBuiltin::Insert => Some("string_insert"),
                crate::hir::StringBuiltin::Replace => Some("string_replace"),
                crate::hir::StringBuiltin::Reverse => Some("string_reverse"),
                _ => None,
            },
            Callee::Vec(kind) => match kind {
                crate::hir::VecBuiltin::Push => Some("vec_push"),
                crate::hir::VecBuiltin::TryPush => Some("vec_try_push"),
                crate::hir::VecBuiltin::Extend => Some("vec_extend"),
                crate::hir::VecBuiltin::Insert => Some("vec_insert"),
                crate::hir::VecBuiltin::Reserve => Some("vec_reserve"),
                crate::hir::VecBuiltin::TryReserve => Some("vec_try_reserve"),
                crate::hir::VecBuiltin::ShrinkToFit => Some("vec_shrink_to_fit"),
                crate::hir::VecBuiltin::WithCapacity => Some("vec_with_capacity"),
                crate::hir::VecBuiltin::TryWithCapacity => Some("vec_try_with_capacity"),
                _ => None,
            },
            Callee::HashMap(kind) => match kind {
                crate::hir::HashMapBuiltin::Insert => Some("hashmap_insert"),
                crate::hir::HashMapBuiltin::TryInsert => Some("hashmap_try_insert"),
                crate::hir::HashMapBuiltin::Reserve => Some("hashmap_reserve"),
                crate::hir::HashMapBuiltin::TryReserve => Some("hashmap_try_reserve"),
                crate::hir::HashMapBuiltin::ShrinkToFit => Some("hashmap_shrink_to_fit"),
                crate::hir::HashMapBuiltin::WithCapacity => Some("hashmap_with_capacity"),
                crate::hir::HashMapBuiltin::TryWithCapacity => Some("hashmap_try_with_capacity"),
                crate::hir::HashMapBuiltin::Keys => Some("hashmap_keys"),
                crate::hir::HashMapBuiltin::Values => Some("hashmap_values"),
                crate::hir::HashMapBuiltin::Entries => Some("hashmap_entries"),
                crate::hir::HashMapBuiltin::GetOrInsert => Some("hashmap_get_or_insert"),
                _ => None,
            },
            // GL-08（2027-01-02）：host std 运行时里会分配 String 的 API（env::var / fs::read_to_string）
            // 同样受 has_alloc 门约束（收窄 has_alloc=false 且未注入分配器 → NO-ALLOC）。
            Callee::Lib { lib, name } if lib == "std" => match name.as_str() {
                "env.var"
                | "fs.read_to_string"
                | "fs.read"
                | "env.current_dir"
                | "env.current_dir_result"
                | "str.chars"
                | "str.char_indices"
                | "str.bytes"
                | "alloc.try_alloc"
                | "alloc.try_alloc_zeroed"
                | "alloc.alloc"
                | "alloc.alloc_zeroed"
                | "alloc.realloc"
                | "ffi.cstr_to_string" => {
                    Some("std::env::var/std::fs::read_to_string/std::fs::read")
                }
                _ => None,
            },
            _ => None,
        };
        if let Some(what) = what {
            self.diags.push(
                Diagnostic::error(
                    codes::PLATFORM_NO_ALLOC,
                    span,
                    format!(
                        "`{what}` 不可用：当前目标没有分配器（`has_alloc = false`）且未注入用户分配器"
                    ),
                )
                .with_help(
                    "裸机请用 static/固定池；或注入 `#[no_mangle] extern \"C\" fn malloc/free`（v1 注入形态）；host 目标可直接分配",
                ),
            );
        }
    }

    /// GL-08（2027-01-02）：std 能力模块 → PlatformSpec 能力位门（模块能力位为假时的诊断码与原因）。
    /// `fs`→has_fs、`thread`→has_threads、`time`→has_time、`io`→has_stdio；`env`/`process` 依赖 OS
    /// → has_os（E-PLATFORM-STD-UNAVAILABLE）。能力位为真时返回 None（由调用点决定是否已接入）。
    fn std_module_cap_gate(
        &self,
        module: &str,
        member: &str,
    ) -> Option<(&'static str, &'static str)> {
        // GL-08/GL-11c：Region 是调用方提供的固定预算内存，不需要 OS/分配器能力；
        // 64 位目标（含 freestanding）可用；`try_alloc*` 仍走下面的 host 分配门。
        if module == "alloc"
            && (is_region_member(member)
                || is_layout_runtime_member(member)
                || (is_pool_member(member) && self.types.target().pointer_bits == 64))
        {
            return None;
        }
        match module {
            "fs" => {
                if !self.platform.has_fs {
                    Some((
                        codes::PLATFORM_NO_FS,
                        "当前目标没有文件系统（`has_fs = false`）",
                    ))
                } else if !self.platform.has_os {
                    Some((
                        codes::PLATFORM_STD_UNAVAILABLE,
                        "当前目标没有 OS（`has_os = false`）",
                    ))
                } else {
                    None
                }
            }
            "thread" | "threads" | "sync" | "event" => {
                if !self.platform.has_threads {
                    Some((
                        codes::PLATFORM_NO_THREADS,
                        "当前目标没有线程（`has_threads = false`）",
                    ))
                } else if !self.platform.has_os {
                    Some((
                        codes::PLATFORM_STD_UNAVAILABLE,
                        "当前目标没有 OS（`has_os = false`）",
                    ))
                } else {
                    None
                }
            }
            "time" => {
                if !self.platform.has_time {
                    Some((
                        codes::PLATFORM_NO_TIME,
                        "当前目标没有时间能力（`has_time = false`）",
                    ))
                } else if !self.platform.has_os {
                    Some((
                        codes::PLATFORM_STD_UNAVAILABLE,
                        "当前目标没有 OS（`has_os = false`）",
                    ))
                } else {
                    None
                }
            }
            "io" => {
                if !self.platform.has_stdio {
                    Some((
                        codes::PLATFORM_NO_STDIO,
                        "当前目标没有标准输出（`has_stdio = false`）",
                    ))
                } else {
                    None
                }
            }
            "env" | "process" => {
                if !self.platform.has_os {
                    Some((
                        codes::PLATFORM_STD_UNAVAILABLE,
                        "当前目标没有 OS（`has_os = false`）",
                    ))
                } else {
                    None
                }
            }
            // GL-11h R11：errno 是 C 运行库的线程局部错误码；纯 C 字符串/版本判定不受此门。
            "ffi" => {
                if is_ffi_host_runtime_member(member) && !self.platform.has_os {
                    Some((
                        codes::PLATFORM_STD_UNAVAILABLE,
                        "C errno 依赖 OS/C 运行库（`has_os = false`）",
                    ))
                } else {
                    None
                }
            }
            // GL-11c（2027-01-02）：`std::alloc::try_alloc*` 是 host std 运行时里的分配入口
            // （v1 仍要求 has_os；has_alloc 收窄为 false 的 host 目标 → NO-ALLOC）。
            "alloc" => {
                if !self.platform.has_os {
                    Some((
                        codes::PLATFORM_STD_UNAVAILABLE,
                        "当前目标没有 OS（`has_os = false`）",
                    ))
                } else if !self.platform.has_alloc {
                    Some((
                        codes::PLATFORM_NO_ALLOC,
                        "当前目标没有分配器（`has_alloc = false`）",
                    ))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// GL-08（2027-01-02）：host std 运行时首切片——仅 64 位且有 OS 目标；导出表由
    /// [`std_runtime_export`] 决定。返回内部名（`env.var` 等）→ `Callee::Lib{lib:"std", name}`。
    /// 例外：`Region` 家族不依赖 OS/分配器，32/64 位目标均放行（32 位用 i32 usize 字段）。
    fn std_runtime_export_ok(&self, module: &str, member: &str) -> Option<&'static str> {
        let portable = is_region_member(member)
            || is_unicode_runtime_member(member)
            || is_ffi_portable_member(member)
            || is_layout_runtime_member(member);
        let pool = is_pool_member(member) && self.types.target().pointer_bits == 64;
        if self.types.target().pointer_bits != 64 && !portable {
            return None;
        }
        if !self.platform.has_os && !portable && !pool {
            return None;
        }
        std_runtime_export(module, member)
    }

    /// GL-08（2027-01-02）：全限定 `std::<module>::<name>(...)` 未接入模块的诊断——
    /// 能力位为假 → 具体 `E-PLATFORM-*`；能力满足但运行时尚未接入 → 明确 `E-UNSUPPORTED`
    /// （不假称 std 运行时可用）；内建模块的未知成员 → `E-UNDEFINED-NAME`。
    fn resolve_std_unavailable_path(&mut self, path: &[String], span: Span) -> Callee {
        let what = path.join("::");
        let module = path.get(1).map(|s| s.as_str()).unwrap_or("");
        let member = path.last().map(|s| s.as_str()).unwrap_or("");
        if let Some((code, reason)) = self.std_module_cap_gate(module, member) {
            self.diags.push(
                Diagnostic::error(
                    code,
                    span,
                    format!("`{what}` 不可用：{reason}（GL-08 平台能力门）"),
                )
                .with_help(
                    "按 24 章 §4.7/§5.2 的目标能力矩阵选择可用 API；或改用不依赖该能力的 core 层",
                ),
            );
            return Callee::Fn(FnId(u32::MAX));
        }
        if let Some(runtime_name) = self.std_runtime_export_ok(module, member) {
            return Callee::Lib {
                lib: "std".to_string(),
                name: runtime_name.to_string(),
            };
        }
        if matches!(
            module,
            "String" | "Vec" | "HashMap" | "str" | "Box" | "mem" | "alloc"
        ) {
            self.diags.push(
                Diagnostic::error(
                    codes::UNDEFINED_NAME,
                    span,
                    format!("内建 std 模块没有 `{what}`"),
                )
                .with_help(
                    "内建 std（core/alloc 面）可用：std::str/String/Vec/HashMap/Box/mem/alloc（与 2 段路径别名同实现）",
                ),
            );
            return Callee::Fn(FnId(u32::MAX));
        }
        self.diags.push(
            Diagnostic::error(
                codes::UNSUPPORTED,
                span,
                format!("`{what}`：std 模块 `{module}` 的 host 运行时尚未接入编译器（GL-08 余项）"),
            )
            .with_help("内建 std 已接入部分 host API（env/fs/time/process/io 的 Option/bool v1 面，含 OpenMode 与显式 File 句柄）；threads、io::Error/Result、File RAII、平台原生 Path、io::Write trait、allocator/Region 等仍待续"),
        );
        Callee::Fn(FnId(u32::MAX))
    }

    fn resolve_callee(&mut self, callee: &ast::Expr) -> Callee {
        match callee {
            ast::Expr::Path(name, span) => {
                if let Some(id) = self.fns.get(name).copied() {
                    // GL-04e：跨包调用 `#[internal]` 函数 → E-ITEM-INTERNAL。
                    self.check_internal(name, *span, InternalKind::Fn);
                    if let Some(reason) = self.deprecated_fns.get(&id).cloned() {
                        let msg = match reason {
                            Some(r) => format!("函数 `{name}` 已弃用：{r}"),
                            None => format!("函数 `{name}` 已标记为 `#[deprecated]`"),
                        };
                        self.warnings
                            .push(Diagnostic::warning(codes::DEPRECATED, *span, msg));
                    }
                    return Callee::Fn(id);
                }

                // 结构体名后面跟括号 = 构造
                if let Some(ty) = self.type_names.get(name).copied() {
                    // GL-04e：跨包构造 `#[internal]` 结构体 → E-ITEM-INTERNAL。
                    self.check_internal(name, *span, InternalKind::Type);
                    return Callee::Struct(ty);
                }

                // `Cap(...)`：用户不能伪造能力
                if name == "Cap" {
                    self.diags.push(
                        Diagnostic::error(
                            codes::CAP_FORGE,
                            callee.span(),
                            "不能构造 `Cap<T>`：能力只能由内核/引导代码授予",
                        )
                        .with_help("能力只能由内核/引导代码授予，或从函数参数与 `#[entry]` 收到"),
                    );
                    return Callee::Fn(FnId(u32::MAX));
                }

                // `use uart::init` 导入的名字可以直接调用
                if let Some((lib, original)) = self.imported.get(name) {
                    if self.libs.has_fn(lib, original) {
                        return Callee::Lib {
                            lib: lib.clone(),
                            name: original.clone(),
                        };
                    }
                }
                // GL-08（2027-01-02）：`use std::<module>::<name>` 导入的内建 std 导出 → 既有内建别名。
                // 名称查找顺序：本文件函数/类型/结构体/`Cap`/`.mans` 导入之后，内置名之前。
                if let Some((module, member)) = self.std_imports.get(name).cloned() {
                    let full = ["std".to_string(), module.clone(), member.clone()];
                    if let Some(c) = builtin_path_alias(&full) {
                        return c;
                    }
                    if let Some(runtime_name) = self.std_runtime_export_ok(&module, &member) {
                        return Callee::Lib {
                            lib: "std".to_string(),
                            name: runtime_name.to_string(),
                        };
                    }
                }

                // `lib::func` 在 AST 里是 Path("lib") + 后续段——
                // 但 v0 的 parser 把 `a::b` 解析成 use 路径，表达式里还不支持。
                // 这里先按"本地函数名"报未定义，库调用的语法留到下一步。
                let _ = span;
                // L8b-3：原子操作内建函数还没实现——给**明确诊断**，而不是"找不到函数"。
                match name.as_str() {
                    "drop" => return Callee::Drop,
                    // GAP-03 新批 R10：不析构的替换/交换原语（GL-04a/GL-11c）
                    "mem_replace" => return Callee::MemReplace,
                    "mem_swap" => return Callee::MemSwap,
                    "zeroed" => return Callee::Zeroed,
                    "assert" => return Callee::Assert,
                    "assert_eq" => return Callee::AssertEq,
                    "assert_ne" => return Callee::AssertNe,
                    "vec_push" => return Callee::Vec(crate::hir::VecBuiltin::Push),
                    "vec_try_push" => return Callee::Vec(crate::hir::VecBuiltin::TryPush),
                    "vec_extend" => return Callee::Vec(crate::hir::VecBuiltin::Extend),
                    "vec_pop" => return Callee::Vec(crate::hir::VecBuiltin::Pop),
                    "vec_set" => return Callee::Vec(crate::hir::VecBuiltin::Set),
                    "vec_clear" => return Callee::Vec(crate::hir::VecBuiltin::Clear),
                    "vec_insert" => return Callee::Vec(crate::hir::VecBuiltin::Insert),
                    "vec_remove" => return Callee::Vec(crate::hir::VecBuiltin::Remove),
                    "vec_capacity" => return Callee::Vec(crate::hir::VecBuiltin::Capacity),
                    "vec_reserve" => return Callee::Vec(crate::hir::VecBuiltin::Reserve),
                    "vec_try_reserve" => return Callee::Vec(crate::hir::VecBuiltin::TryReserve),
                    "vec_shrink_to_fit" => return Callee::Vec(crate::hir::VecBuiltin::ShrinkToFit),
                    "vec_reverse" => return Callee::Vec(crate::hir::VecBuiltin::Reverse),
                    "vec_drain" => return Callee::Vec(crate::hir::VecBuiltin::Drain),
                    "vec_truncate" => return Callee::Vec(crate::hir::VecBuiltin::Truncate),
                    "vec_retain" => return Callee::Vec(crate::hir::VecBuiltin::Retain),
                    "vec_swap_remove" => return Callee::Vec(crate::hir::VecBuiltin::SwapRemove),
                    "vec_sort" => return Callee::Vec(crate::hir::VecBuiltin::Sort),
                    "vec_contains" => return Callee::Vec(crate::hir::VecBuiltin::Contains),
                    "vec_position" => return Callee::Vec(crate::hir::VecBuiltin::Position),
                    "vec_binary_search" => {
                        return Callee::Vec(crate::hir::VecBuiltin::BinarySearch)
                    }
                    "vec_with_capacity" => {
                        return Callee::Vec(crate::hir::VecBuiltin::WithCapacity)
                    }
                    "vec_try_with_capacity" => {
                        return Callee::Vec(crate::hir::VecBuiltin::TryWithCapacity)
                    }
                    "vec_get" => return Callee::Vec(crate::hir::VecBuiltin::Get),
                    "vec_new" => return Callee::Vec(crate::hir::VecBuiltin::New),
                    // GL-11c R25/R26：`box_new(x) -> Box<T>` / `box_take(b) -> T`
                    "box_new" => return Callee::BoxNew,
                    "box_try_new" => return Callee::BoxTryNew,
                    "box_take" => return Callee::BoxTake,
                    // GL-11c R36：`HashMap<i64, i64>` 第一刀
                    "hashmap_new" => return Callee::HashMap(crate::hir::HashMapBuiltin::New),
                    "hashmap_insert" => return Callee::HashMap(crate::hir::HashMapBuiltin::Insert),
                    "hashmap_try_insert" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::TryInsert)
                    }
                    "hashmap_get" => return Callee::HashMap(crate::hir::HashMapBuiltin::Get),
                    "hashmap_contains" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::Contains)
                    }
                    "hashmap_remove" => return Callee::HashMap(crate::hir::HashMapBuiltin::Remove),
                    "hashmap_len" => return Callee::HashMap(crate::hir::HashMapBuiltin::Len),
                    "hashmap_clear" => return Callee::HashMap(crate::hir::HashMapBuiltin::Clear),
                    // GL-11c R38：容量 API + keys/values 快照（迭代式消费）
                    "hashmap_with_capacity" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::WithCapacity)
                    }
                    "hashmap_try_with_capacity" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::TryWithCapacity)
                    }
                    "hashmap_capacity" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::Capacity)
                    }
                    "hashmap_reserve" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::Reserve)
                    }
                    "hashmap_keys" => return Callee::HashMap(crate::hir::HashMapBuiltin::Keys),
                    "hashmap_get_or_insert" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::GetOrInsert)
                    }
                    "hashmap_shrink_to_fit" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::ShrinkToFit)
                    }
                    "hashmap_try_reserve" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::TryReserve)
                    }
                    "hashmap_values" => return Callee::HashMap(crate::hir::HashMapBuiltin::Values),
                    "hashmap_entries" => {
                        return Callee::HashMap(crate::hir::HashMapBuiltin::Entries)
                    }
                    // GAP-07 R27：用户地址句柄构造/取地址（不能直接解引用/索引）
                    "user_ptr_from" => return Callee::UserPtrFrom,
                    "user_ptr_addr" => return Callee::UserPtrAddr,
                    // GAP-07 新一批 R13：切片基址（安全、纯地址读；不验证映射）
                    "user_slice_addr" => return Callee::UserSliceAddr,
                    "user_slice_from" => return Callee::UserSliceFrom,
                    // GAP-07 R28：显式用户内存拷贝边界（内核缓冲 ↔ 用户内存；必须 unsafe）
                    "user_copy_in" => return Callee::UserCopyIn,
                    "user_copy_out" => return Callee::UserCopyOut,
                    // GAP-07 R37：EFAULT 可区分的检查版（i64：-1=算术 EFAULT/0=空拷贝/>0=元素数）
                    "user_copy_in_checked" => return Callee::UserCopyInChecked,
                    "user_copy_out_checked" => return Callee::UserCopyOutChecked,
                    // GAP-07 新一批 R2：checked 单元素用户内存读/写（0=成功、-1=算术非法/越界）
                    "user_read_checked" => return Callee::UserReadChecked,
                    "user_write_checked" => return Callee::UserWriteChecked,
                    // GAP-07 新一批 R14：字节级严格批量 checked 读写（UserSlice<u8> + offset/len + 内核缓冲；0=成功、-1=非法）
                    "user_read_bytes_checked" => return Callee::UserReadBytesChecked,
                    "user_write_bytes_checked" => return Callee::UserWriteBytesChecked,
                    // GAP-07 R29：用户地址范围算术校验（纯计算，不需要 unsafe）
                    "user_ptr_in_range" => return Callee::UserPtrInRange,
                    "user_slice_in_range" => return Callee::UserSliceInRange,
                    "vec_len" => return Callee::Vec(crate::hir::VecBuiltin::Len),
                    "vec_free" => return Callee::Vec(crate::hir::VecBuiltin::Free),
                    "string_new" => return Callee::String(crate::hir::StringBuiltin::New),
                    "string_from" => return Callee::String(crate::hir::StringBuiltin::From),
                    "string_try_from" => return Callee::String(crate::hir::StringBuiltin::TryFrom),
                    "string_from_utf8" => {
                        return Callee::String(crate::hir::StringBuiltin::FromUtf8)
                    }
                    "string_len" => return Callee::String(crate::hir::StringBuiltin::Len),
                    "string_free" => return Callee::String(crate::hir::StringBuiltin::Free),
                    "string_push_str" => return Callee::String(crate::hir::StringBuiltin::PushStr),
                    "string_try_push_str" => {
                        return Callee::String(crate::hir::StringBuiltin::TryPushStr)
                    }
                    "str_from_utf8" => {
                        return Callee::String(crate::hir::StringBuiltin::StrFromUtf8)
                    }
                    "string_try_with_capacity" => {
                        return Callee::String(crate::hir::StringBuiltin::TryWithCapacity)
                    }
                    "string_with_capacity" => {
                        return Callee::String(crate::hir::StringBuiltin::WithCapacity)
                    }
                    // 第 252 轮：String 容量/清空内建
                    "string_reserve" => return Callee::String(crate::hir::StringBuiltin::Reserve),
                    "string_try_reserve" => {
                        return Callee::String(crate::hir::StringBuiltin::TryReserve)
                    }
                    "string_clear" => return Callee::String(crate::hir::StringBuiltin::Clear),
                    "string_capacity" => {
                        return Callee::String(crate::hir::StringBuiltin::Capacity)
                    }
                    "string_push_char" => {
                        return Callee::String(crate::hir::StringBuiltin::PushChar)
                    }
                    "string_try_push_char" => {
                        return Callee::String(crate::hir::StringBuiltin::TryPushChar)
                    }
                    "string_truncate" => {
                        return Callee::String(crate::hir::StringBuiltin::Truncate)
                    }
                    "string_try_truncate" => {
                        return Callee::String(crate::hir::StringBuiltin::TryTruncate)
                    }
                    "string_shrink_to_fit" => {
                        return Callee::String(crate::hir::StringBuiltin::ShrinkToFit)
                    }
                    "string_eq" => return Callee::String(crate::hir::StringBuiltin::Eq),
                    "string_eq_str" => return Callee::String(crate::hir::StringBuiltin::EqStr),
                    "str_eq" => return Callee::String(crate::hir::StringBuiltin::StrEq),
                    "str_contains" => {
                        return Callee::String(crate::hir::StringBuiltin::StrContains)
                    }
                    "str_starts_with" => {
                        return Callee::String(crate::hir::StringBuiltin::StrStartsWith)
                    }
                    "str_ends_with" => {
                        return Callee::String(crate::hir::StringBuiltin::StrEndsWith)
                    }
                    "str_find" => return Callee::String(crate::hir::StringBuiltin::StrFind),
                    "str_rfind" => return Callee::String(crate::hir::StringBuiltin::StrRfind),
                    "str_trim" => return Callee::String(crate::hir::StringBuiltin::StrTrim),
                    "str_trim_start" => {
                        return Callee::String(crate::hir::StringBuiltin::StrTrimStart)
                    }
                    "str_trim_end" => return Callee::String(crate::hir::StringBuiltin::StrTrimEnd),
                    "str_is_char_boundary" => {
                        return Callee::String(crate::hir::StringBuiltin::StrIsCharBoundary)
                    }
                    "str_get" => return Callee::String(crate::hir::StringBuiltin::StrGet),
                    "string_replace" => return Callee::String(crate::hir::StringBuiltin::Replace),
                    "string_reverse" => return Callee::String(crate::hir::StringBuiltin::Reverse),
                    "string_pop" => return Callee::String(crate::hir::StringBuiltin::Pop),
                    "string_remove" => return Callee::String(crate::hir::StringBuiltin::Remove),
                    "string_insert" => return Callee::String(crate::hir::StringBuiltin::Insert),
                    "alloc" => {
                        // GL-08 G8-0：目标没有分配器（`has_alloc=false`：freestanding/wasm32/thumbv8m）
                        // → 分配内建编译期报错（不等到链接期 undefined symbol；24 章 §4.7 R-24.7-d）。
                        // G8-5b：用户注入 `#[no_mangle] extern "C" fn malloc/free` 后放行（v1 注入形态）。
                        if !self.platform.has_alloc && !self.user_allocator {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::PLATFORM_NO_ALLOC,
                                    callee.span(),
                                    "`alloc` 不可用：当前目标没有分配器（`has_alloc = false`；freestanding/裸机无注入分配器）",
                                )
                                .with_help(
                                    "裸机不要分配堆内存（用 static/固定池）；或注入 `#[no_mangle] extern \"C\" fn malloc/free`；或改在 host 目标编译",
                                ),
                            );
                        }
                        return Callee::Alloc(crate::hir::AllocBuiltin::Alloc);
                    }
                    "alloc_zeroed" => {
                        if !self.platform.has_alloc && !self.user_allocator {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::PLATFORM_NO_ALLOC,
                                    callee.span(),
                                    "`alloc_zeroed` 不可用：当前目标没有分配器（`has_alloc = false`；freestanding/裸机无注入分配器）",
                                )
                                .with_help(
                                    "裸机不要分配堆内存（用 static/固定池）；或注入 `#[no_mangle] extern \"C\" fn malloc/free`；或改在 host 目标编译",
                                ),
                            );
                        }
                        return Callee::Alloc(crate::hir::AllocBuiltin::AllocZeroed);
                    }
                    "free" => {
                        if !self.platform.has_alloc && !self.user_allocator {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::PLATFORM_NO_ALLOC,
                                    callee.span(),
                                    "`free` 不可用：当前目标没有分配器（`has_alloc = false`；freestanding/裸机无注入分配器）",
                                )
                                .with_help(
                                    "裸机不要使用堆（用 static/固定池）；或注入 `#[no_mangle] extern \"C\" fn malloc/free`；host 目标可用 alloc/free",
                                ),
                            );
                        }
                        return Callee::Alloc(crate::hir::AllocBuiltin::Free);
                    }
                    "fence" => return Callee::Fence,
                    // 23 章 SYN-2（第 150 轮）：进入关中断临界区，返回 RAII 令牌
                    "critical_section_enter" => return Callee::CriticalSectionEnter,
                    // 23 章 SYN-3（第 152 轮）：`Shared<T>` —— 只能凭 CS 令牌访问
                    "shared_new" => return Callee::SharedNew,
                    // GL-04c M1（task-147）：SpinLock<T>/Once<T> 构造器
                    "spin_new" => return Callee::SpinNew,
                    "once_new" => return Callee::OnceNew,
                    // GL-04c M1：`spin_lock(&lock)`（仅 `&SpinLock<T>`；static 用 `&*LOCK`）
                    "spin_lock" => return Callee::SpinLock,
                    // GL-04c M1：`call_once(&once, init)`（init 须直接函数项；S1）
                    "call_once" => return Callee::CallOnce,
                    // GL-04c M1（B14-R33）：`once_get(&once) -> Option<T>`（非阻塞；ISR 允许）
                    "once_get" => return Callee::OnceGet,
                    "shared_read" => return Callee::SharedRead,
                    "shared_write" => return Callee::SharedWrite,
                    "format" => return Callee::Format,
                    "print" => {
                        // GL-08（2027-01-01）：`print` 需要 stdio；无 stdio 目标编译期拒绝（不等到链接期
                        // undefined `stdout`/`fwrite`）。host/UEFI（has_stdio=true）放行。
                        if !self.platform.has_stdio {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::PLATFORM_NO_STDIO,
                                    *span,
                                    "`print` 需要标准输出，当前目标没有 stdio（PlatformSpec.has_stdio=false：freestanding/裸机、wasm32、thumbv8m）",
                                )
                                .with_help(
                                    "改用 `kprint`（x86 freestanding UART）或自备输出；`format_into` 不依赖 stdio（`format` 需分配器）",
                                ),
                            );
                        }
                        return Callee::Print;
                    }
                    "format_into" => {
                        let result_ty = self.prelude_result_usize_ty();
                        return Callee::FormatInto { result_ty };
                    }
                    "kprint" => return Callee::Kprint,
                    "volatile_new" => {
                        return Callee::Volatile {
                            mmio: false,
                            op: crate::hir::VolatileOp::New,
                        }
                    }
                    "volatile_read" => {
                        return Callee::Volatile {
                            mmio: false,
                            op: crate::hir::VolatileOp::Read,
                        }
                    }
                    "volatile_write" => {
                        return Callee::Volatile {
                            mmio: false,
                            op: crate::hir::VolatileOp::Write,
                        }
                    }
                    "mmio_new" => {
                        return Callee::Volatile {
                            mmio: true,
                            op: crate::hir::VolatileOp::New,
                        }
                    }
                    "mmio_read" => {
                        return Callee::Volatile {
                            mmio: true,
                            op: crate::hir::VolatileOp::Read,
                        }
                    }
                    "cap_from_mmio" => {
                        return Callee::CapMmio {
                            op: crate::hir::CapMmioOp::FromRaw,
                        }
                    }
                    "cap_mmio_read" => {
                        return Callee::CapMmio {
                            op: crate::hir::CapMmioOp::Read,
                        }
                    }
                    "cap_mmio_write" => {
                        return Callee::CapMmio {
                            op: crate::hir::CapMmioOp::Write,
                        }
                    }
                    // OQ-U-10（R34）：Cap 生命周期——派生 / 显式撤销 / 有效性查询
                    "cap_derive" => {
                        return Callee::CapMmio {
                            op: crate::hir::CapMmioOp::Derive,
                        }
                    }
                    "cap_revoke" => {
                        return Callee::CapMmio {
                            op: crate::hir::CapMmioOp::Revoke,
                        }
                    }
                    "cap_valid" => {
                        return Callee::CapMmio {
                            op: crate::hir::CapMmioOp::Valid,
                        }
                    }
                    "mmio_write" => {
                        return Callee::Volatile {
                            mmio: true,
                            op: crate::hir::VolatileOp::Write,
                        }
                    }
                    "atomic_load_u8" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Load { bits: 8 })
                    }
                    "atomic_load_u16" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Load { bits: 16 })
                    }
                    "atomic_load_u32" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Load { bits: 32 })
                    }
                    "atomic_load_u64" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Load { bits: 64 })
                    }
                    "atomic_store_u8" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Store { bits: 8 })
                    }
                    "atomic_store_u16" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Store { bits: 16 })
                    }
                    "atomic_store_u32" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Store { bits: 32 })
                    }
                    "atomic_store_u64" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Store { bits: 64 })
                    }
                    "atomic_fetch_add_u8" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::FetchAdd { bits: 8 })
                    }
                    "atomic_fetch_add_u16" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::FetchAdd { bits: 16 })
                    }
                    "atomic_fetch_add_u32" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::FetchAdd { bits: 32 })
                    }
                    "atomic_fetch_add_u64" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::FetchAdd { bits: 64 })
                    }
                    "atomic_xchg_u8" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Xchg { bits: 8 })
                    }
                    "atomic_xchg_u16" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Xchg { bits: 16 })
                    }
                    "atomic_xchg_u32" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Xchg { bits: 32 })
                    }
                    "atomic_xchg_u64" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Xchg { bits: 64 })
                    }
                    "atomic_cmpxchg_u8" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Cmpxchg { bits: 8 })
                    }
                    "atomic_cmpxchg_u16" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Cmpxchg { bits: 16 })
                    }
                    "atomic_cmpxchg_u32" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Cmpxchg { bits: 32 })
                    }
                    "atomic_cmpxchg_u64" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Cmpxchg { bits: 64 })
                    }
                    "atomic_load_usize" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Load { bits: 0 })
                    }
                    "atomic_store_usize" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Store { bits: 0 })
                    }
                    "atomic_fetch_add_usize" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::FetchAdd { bits: 0 })
                    }
                    "atomic_xchg_usize" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Xchg { bits: 0 })
                    }
                    "atomic_cmpxchg_usize" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::Cmpxchg { bits: 0 })
                    }
                    "atomic_load_ptr" => return Callee::Atomic(crate::hir::AtomicBuiltin::LoadPtr),
                    "atomic_store_ptr" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::StorePtr)
                    }
                    "atomic_xchg_ptr" => return Callee::Atomic(crate::hir::AtomicBuiltin::XchgPtr),
                    "atomic_cmpxchg_ptr" => {
                        return Callee::Atomic(crate::hir::AtomicBuiltin::CmpxchgPtr)
                    }
                    _ if name.starts_with("atomic_") => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNSUPPORTED,
                                callee.span(),
                                format!("原子操作 `{name}` 尚未实现（当前支持 load/store/fetch_add/xchg/cmpxchg 的 u8/u16/u32/u64/usize）"),
                            )
                            .with_help("计划见 `docs/l8/atomics-plan.md`；其它原子操作后续加"),
                        );
                        return Callee::Fn(FnId(u32::MAX));
                    }
                    _ => {}
                }
                // L9a：局部变量/参数是函数指针 → 间接调用
                if self.lookup(name).is_some() {
                    return Callee::Indirect {
                        callee: Box::new(self.resolve_expr(callee)),
                    };
                }

                self.diags.push(
                    Diagnostic::error(
                        codes::UNDEFINED_NAME,
                        callee.span(),
                        format!("找不到函数 `{name}`"),
                    )
                    .with_help("只有本文件定义的函数能这样调用；库函数要写 `库::名字(...)`"),
                );
                Callee::Fn(FnId(u32::MAX))
            }
            ast::Expr::Variant { path, span } => {
                // GL-11c/GL-08（2027-01-02）：内建类型/模块路径别名——2 段（`String::from`/`str::get`/
                // `Vec::new`/`HashMap::with_capacity`/`Box::new`）与 `std::` 前缀 3 段
                // （`std::String::from`/`std::str::get`/`std::Vec::new`/`std::mem::drop`）共用同一映射。
                if let Some(c) = builtin_path_alias(path) {
                    return c;
                }
                // GL-08（2027-01-02）：全限定 `std::<module>::<name>(...)` 的未接入模块
                // （fs/thread/time/io/process/env）：能力位为假 → 具体 E-PLATFORM-*；
                // 能力满足但运行时尚未接入 → 明确 E-UNSUPPORTED（不假称可用）。
                if path.first().map(|s| s == "std").unwrap_or(false) {
                    return self.resolve_std_unavailable_path(path, *span);
                }
                // D65 S5：`结构体::关联函数(...)` 先认成 AssocName（checker 查 assoc_fns 表）。
                // 枚举类型仍按变体构造解析（`Shape::Circle(3)`）。
                if path.len() == 2 {
                    if let Some(ty) = self.type_names.get(&path[0]).copied() {
                        if matches!(self.types.data(ty), TyData::Struct(_)) {
                            // GL-04e：跨包调用 `#[internal]` 结构体的关联函数 → E-ITEM-INTERNAL。
                            self.check_internal(&path[0], *span, InternalKind::Type);
                            return Callee::AssocName {
                                ty_name: path[0].clone(),
                                method: path[1].clone(),
                            };
                        }
                        // GL-04b：枚举关联函数（`Flag::pick(...)`，含方法级泛型实例 `pick$char`）：
                        // 变体优先；不是变体且存在关联函数时按 `AssocName` 走；都不是才报变体未知。
                        if matches!(self.types.data(ty), TyData::Enum(_))
                            && self.types.variant_index(ty, &path[1]).is_none()
                            && self
                                .inherent_assoc_names
                                .contains(&(path[0].clone(), path[1].clone()))
                        {
                            // GL-04e：跨包调用 `#[internal]` 枚举的关联函数 → E-ITEM-INTERNAL。
                            self.check_internal(&path[0], *span, InternalKind::Type);
                            return Callee::AssocName {
                                ty_name: path[0].clone(),
                                method: path[1].clone(),
                            };
                        }
                    }
                }
                match self.resolve_variant(path, *span) {
                    HirExprKind::Variant { enum_ty, index } => Callee::Variant { enum_ty, index },
                    HirExprKind::PreludeVariant {
                        enum_name,
                        variant,
                        enum_ty,
                        index,
                    } => Callee::PreludeVariant {
                        enum_name,
                        variant,
                        enum_ty,
                        index,
                    },
                    _ => Callee::Fn(FnId(u32::MAX)),
                }
            }

            other => {
                self.diags.push(
                    Diagnostic::error(codes::NOT_CALLABLE, other.span(), "只能调用函数名")
                        .with_help("函数指针调用还没支持"),
                );
                Callee::Fn(FnId(u32::MAX))
            }
        }
    }
}

/// GL-08（2027-01-02）：内建 `std::fs::OpenMode`（复用同一 TyId；无载荷变体）。
fn open_mode_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::fs::OpenMode";
    if let Some(t) = types.enum_named(name) {
        return t;
    }
    types.define_enum(
        name,
        vec![
            ("Read".to_string(), vec![]),
            ("Write".to_string(), vec![]),
            ("Append".to_string(), vec![]),
            ("ReadWrite".to_string(), vec![]),
        ],
    )
}

/// GL-08/GL-11c（2027-01-02）：内建 `std::alloc::Region`（`{base, len, cursor}`；v1 固定预算）。
fn region_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::alloc::Region";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let u8_ty = types.u8();
    let base_ty = types.ptr(true, u8_ty);
    let usize_ty = types.usize();
    types.define_struct(
        name,
        vec![
            ("base".to_string(), base_ty),
            ("len".to_string(), usize_ty),
            ("cursor".to_string(), usize_ty),
        ],
    )
}

/// GL-11c R8/R12（2027-01-02）：`std::alloc::AllocError`（`OutOfMemory` / `InvalidLayout`）。
fn alloc_error_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::alloc::AllocError";
    if let Some(t) = types.enum_named(name) {
        return t;
    }
    types.define_enum(
        name,
        vec![
            ("OutOfMemory".to_string(), Vec::new()),
            ("InvalidLayout".to_string(), Vec::new()),
        ],
    )
}

/// GL-11c R12（2027-01-02）：`std::alloc::Layout { size: usize, align: usize }`。
fn layout_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::alloc::Layout";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let usize_ty = types.usize();
    types.define_struct(
        name,
        vec![
            ("size".to_string(), usize_ty),
            ("align".to_string(), usize_ty),
        ],
    )
}

/// GL-11c R8（2027-01-02）：`std::alloc::Pool`（固定槽 + 空闲链表；64 位，不依赖 OS/分配器）。
fn pool_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::alloc::Pool";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let u8_ty = types.u8();
    let base_ty = types.ptr(true, u8_ty);
    let usize_ty = types.usize();
    types.define_struct(
        name,
        vec![
            ("base".to_string(), base_ty),
            ("len".to_string(), usize_ty),
            ("slot_size".to_string(), usize_ty),
            ("free_head".to_string(), usize_ty),
        ],
    )
}

/// GL-11c R13（2027-01-02）：内建 `std::sync::MutexGuard { handle: i64 }`（非 Copy、!Send/!Sync，drop 解锁）。
fn mutex_guard_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::sync::MutexGuard";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let handle_ty = types.i64();
    types.define_struct(name, vec![("handle".to_string(), handle_ty)])
}

/// GL-08/GL-11i（2027-01-02）：内建 `std::fs::File { handle: i64 }`。
/// `needs_drop=true`、非 Copy；drop glue 在 handle 非 0 时 fclose。
fn file_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::fs::File";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let handle_ty = types.i64();
    types.define_struct(name, vec![("handle".to_string(), handle_ty)])
}

/// GL-08/GL-11c（2027-01-02）：不依赖 OS/分配器的 Region 家族成员（类型 + 三个纯计算入口）。
fn is_region_member(member: &str) -> bool {
    matches!(
        member,
        "Region" | "region_new" | "region_alloc" | "region_try_alloc" | "region_reset"
    )
}

/// GL-11c R12（2027-01-02）：Layout 纯聚合构造（不依赖 OS/分配器）。
fn is_layout_runtime_member(member: &str) -> bool {
    matches!(member, "layout_new" | "layout_try_new")
}

/// GL-11c R8（2027-01-02）：固定槽 Pool 家族（64 位；不分配/不依赖 OS）。
fn is_pool_member(member: &str) -> bool {
    matches!(
        member,
        "Pool" | "Slot" | "pool_new" | "pool_alloc" | "pool_free"
    )
}

/// GL-11c R8（2027-01-02）：Unicode 文本快照（`str::chars`/`char_indices`/`bytes`）。
/// 它们不依赖 OS，但返回 Vec 快照需要分配器；由 `gate_platform_alloc` 在无分配器
/// 且未注入时拒绝（32/64 位均可；codegen 按目标位宽构造元素/位图）。
fn is_unicode_runtime_member(member: &str) -> bool {
    matches!(member, "chars" | "char_indices" | "bytes")
}

/// GL-11h R11（2027-01-02）：FFI C 字符串与纯计算辅助（不依赖 OS/分配器；`cstr_to_string`
/// 需要分配器，受 has_alloc/注入门约束；`abi_check` 纯比较）。
fn is_ffi_runtime_member(member: &str) -> bool {
    is_ffi_portable_member(member) || is_ffi_host_runtime_member(member)
}

/// FFI 中不依赖 OS/线程局部存储的辅助。
fn is_ffi_portable_member(member: &str) -> bool {
    matches!(member, "cstr_len" | "cstr_to_string" | "abi_check")
}

/// FFI 中依赖 C 运行库/线程局部 errno 的 host 辅助。
fn is_ffi_host_runtime_member(member: &str) -> bool {
    matches!(member, "errno" | "set_errno")
}

/// GL-11h R11（2027-01-02）：C ABI 基础类型别名与内建 FFI 错误类型集合
/// （`c_long`/`c_ulong` 随 Target.long_bits；`AbiError` 是版本化 ABI 接收错误）。
fn is_ffi_type_name(name: &str) -> bool {
    matches!(
        name,
        "c_char"
            | "c_schar"
            | "c_uchar"
            | "c_int"
            | "c_uint"
            | "c_long"
            | "c_ulong"
            | "c_longlong"
            | "c_ulonglong"
            | "c_float"
            | "c_double"
            | "c_void"
            | "size_t"
            | "ssize_t"
            | "intptr_t"
            | "uintptr_t"
            | "AbiError"
    )
}

/// GL-11h R11（2027-01-02）：解析 `#[link(name = "库名")]`。
///
/// 只接受一个具名 `name` 参数与字符串值；库名限制为 ASCII 字母/数字/`_`/`-`/`.`，
/// 且不能以 `-` 开头（否则传给链接器时会变成另一个选项）。路径分隔符、空白、引号一律拒绝。
fn link_lib_name(attr: &ast::Attr) -> Result<String, String> {
    if attr.args.len() != 1 || attr.args[0].name != "name" || attr.args[0].value.is_none() {
        return Err("`#[link]` 需要且只需要一个具名参数：`#[link(name = \"库名\")]`".to_string());
    }
    let name = attr.args[0].value.as_deref().unwrap_or("");
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err("`#[link(name = \"...\")]` 的库名不能为空".to_string());
    };
    let first_ok = first.is_ascii_alphanumeric() || first == '_';
    let rest_ok = chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    if !first_ok || !rest_ok {
        return Err(format!(
            "`#[link]` 的库名 `{name}` 不合法：只允许 ASCII 字母/数字/`_`/`-`/`.`，且不能以 `-` 开头或含路径分隔符"
        ));
    }
    Ok(name.to_string())
}

/// GL-11h R11（2027-01-02）：内建 `std::ffi::AbiError`（版本化 ABI 接收错误）。
fn abi_error_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::ffi::AbiError";
    if let Some(t) = types.enum_named(name) {
        return t;
    }
    types.define_enum(name, vec![("UnsupportedVersion".to_string(), Vec::new())])
}

/// GL-08（2027-01-02）：内建 `std::io::ErrorKind`（与 std/ 参考一致的稳定子集）。
fn error_kind_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::io::ErrorKind";
    if let Some(t) = types.enum_named(name) {
        return t;
    }
    let variants = [
        "NotFound",
        "PermissionDenied",
        "AlreadyExists",
        "InvalidInput",
        "InvalidData",
        "TimedOut",
        "Interrupted",
        "UnexpectedEof",
        "WriteZero",
        "Unsupported",
        "OutOfMemory",
        "Other",
    ];
    types.define_enum(
        name,
        variants
            .iter()
            .map(|v| ((*v).to_string(), Vec::new()))
            .collect(),
    )
}

/// GL-08（2027-01-02）：内建 `std::io::Error = {kind: ErrorKind, code: u32}`（无堆）。
fn io_error_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::io::Error";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let kind_ty = error_kind_ty_for(types);
    let code_ty = types.u32();
    types.define_struct(
        name,
        vec![("kind".to_string(), kind_ty), ("code".to_string(), code_ty)],
    )
}

/// GL-08（2027-01-02）：host std 运行时首切片导出表（仅 64 位有 OS 目标；见 [`Resolver::std_runtime_export_ok`]）。
/// 这些名字反映射为 `Callee::Lib{lib:"std", name}`；codegen 发 libc helper（env::var →
/// getenv+UTF-8 校验；fs::read_to_string → fopen/fread 循环 + UTF-8 校验；fs::write_string →
/// fopen/fwrite/fclose；time::unix_seconds → time(null)；process::exit → exit(code)）。
fn std_runtime_export(module: &str, member: &str) -> Option<&'static str> {
    match (module, member) {
        ("env", "var") => Some("env.var"),
        ("env", "set_var") => Some("env.set_var"),
        ("env", "set_var_result") => Some("env.set_var_result"),
        ("env", "remove_var") => Some("env.remove_var"),
        ("env", "remove_var_result") => Some("env.remove_var_result"),
        ("env", "current_dir") => Some("env.current_dir"),
        ("env", "current_dir_result") => Some("env.current_dir_result"),
        ("env", "set_current_dir") => Some("env.set_current_dir"),
        ("env", "set_current_dir_result") => Some("env.set_current_dir_result"),
        ("env", "vars") => Some("env.vars"),
        ("fs", "read_to_string") => Some("fs.read_to_string"),
        ("fs", "read_to_string_result") => Some("fs.read_to_string_result"),
        ("fs", "read_dir") => Some("fs.read_dir"),
        ("fs", "read_dir_result") => Some("fs.read_dir_result"),
        ("fs", "read") => Some("fs.read"),
        ("fs", "read_result") => Some("fs.read_result"),
        ("fs", "write_string") => Some("fs.write_string"),
        ("fs", "write_string_result") => Some("fs.write_string_result"),
        ("fs", "write") => Some("fs.write"),
        ("fs", "write_result") => Some("fs.write_result"),
        ("fs", "append_string") => Some("fs.append_string"),
        ("fs", "append_string_result") => Some("fs.append_string_result"),
        ("fs", "exists") => Some("fs.exists"),
        ("fs", "create_dir") => Some("fs.create_dir"),
        ("fs", "remove_dir") => Some("fs.remove_dir"),
        ("fs", "create_dir_result") => Some("fs.create_dir_result"),
        ("fs", "remove_dir_result") => Some("fs.remove_dir_result"),
        ("fs", "remove") => Some("fs.remove"),
        ("fs", "remove_result") => Some("fs.remove_result"),
        ("fs", "rename") => Some("fs.rename"),
        ("fs", "rename_result") => Some("fs.rename_result"),
        ("fs", "copy") => Some("fs.copy"),
        ("fs", "copy_result") => Some("fs.copy_result"),
        ("fs", "open") => Some("fs.open"),
        ("fs", "open_result") => Some("fs.open_result"),
        ("fs", "create") => Some("fs.create"),
        ("fs", "read_some") => Some("fs.read_some"),
        ("fs", "read_some_result") => Some("fs.read_some_result"),
        ("fs", "write_some") => Some("fs.write_some"),
        ("fs", "write_some_result") => Some("fs.write_some_result"),
        ("fs", "flush_file") => Some("fs.flush_file"),
        ("fs", "flush_file_result") => Some("fs.flush_file_result"),
        ("fs", "close_file") => Some("fs.close_file"),
        ("fs", "close_file_result") => Some("fs.close_file_result"),
        ("fs", "file_size") => Some("fs.file_size"),
        ("fs", "file_size_result") => Some("fs.file_size_result"),
        ("fs", "metadata") => Some("fs.metadata"),
        ("fs", "metadata_result") => Some("fs.metadata_result"),
        ("fs", "is_dir") => Some("fs.is_dir"),
        ("fs", "is_file") => Some("fs.is_file"),
        ("fs", "is_symlink") => Some("fs.is_symlink"),
        ("time", "unix_seconds") => Some("time.unix_seconds"),
        ("time", "unix_millis") => Some("time.unix_millis"),
        ("time", "sleep_ms") => Some("time.sleep_ms"),
        ("process", "exit") => Some("process.exit"),
        ("process", "args") => Some("process.args"),
        ("env", "args") => Some("process.args"),
        ("thread", "spawn") => Some("thread.spawn"),
        ("thread", "join") => Some("thread.join"),
        ("thread", "spawn_value") => Some("thread.spawn_value"),
        ("thread", "join_value") => Some("thread.join_value"),
        ("thread", "detach") => Some("thread.detach"),
        ("thread", "tls_alloc") => Some("thread.tls_alloc"),
        ("thread", "tls_alloc_dtor") => Some("thread.tls_alloc_dtor"),
        ("thread", "tls_set") => Some("thread.tls_set"),
        ("thread", "tls_get") => Some("thread.tls_get"),
        ("thread", "tls_free") => Some("thread.tls_free"),
        ("sync", "mutex_new") => Some("sync.mutex_new"),
        ("sync", "mutex_lock") => Some("sync.mutex_lock"),
        ("sync", "mutex_unlock") => Some("sync.mutex_unlock"),
        ("sync", "mutex_free") => Some("sync.mutex_free"),
        ("sync", "mutex_lock_guard") => Some("sync.mutex_lock_guard"),
        ("sync", "condvar_new") => Some("sync.condvar_new"),
        ("sync", "condvar_wait") => Some("sync.condvar_wait"),
        ("sync", "condvar_signal") => Some("sync.condvar_signal"),
        ("sync", "condvar_broadcast") => Some("sync.condvar_broadcast"),
        ("sync", "condvar_free") => Some("sync.condvar_free"),
        ("event", "loop_new") => Some("event.loop_new"),
        ("event", "loop_post") => Some("event.loop_post"),
        ("event", "loop_poll") => Some("event.loop_poll"),
        ("event", "loop_try_poll") => Some("event.loop_try_poll"),
        ("event", "loop_close") => Some("event.loop_close"),
        ("event", "loop_free") => Some("event.loop_free"),
        ("ffi", "cstr_len") => Some("ffi.cstr_len"),
        ("ffi", "cstr_to_string") => Some("ffi.cstr_to_string"),
        ("ffi", "abi_check") => Some("ffi.abi_check"),
        ("ffi", "errno") => Some("ffi.errno"),
        ("ffi", "set_errno") => Some("ffi.set_errno"),
        ("str", "chars") => Some("str.chars"),
        ("str", "char_indices") => Some("str.char_indices"),
        ("str", "bytes") => Some("str.bytes"),
        ("io", "print") => Some("io.print"),
        ("io", "eprint") => Some("io.eprint"),
        ("io", "flush") => Some("io.flush"),
        ("io", "stdout") => Some("io.stdout"),
        ("io", "stderr") => Some("io.stderr"),
        ("io", "write_all") => Some("io.write_all"),
        ("io", "write_all_result") => Some("io.write_all_result"),
        ("io", "stdin") => Some("io.stdin"),
        // GL-11c（2027-01-02）：stdin/stdout/stderr 同为 FILE* (i64) 句柄 → `io::read_some`
        // 与 `fs::read_some` 共用同一 fread+ferror helper（对 stdin 或打开的 File 均可）。
        ("io", "read_some") => Some("fs.read_some"),
        ("io", "read_some_result") => Some("fs.read_some_result"),
        ("io", "last_error") => Some("io.last_error"),
        ("io", "error_from_last") => Some("io.error_from_last"),
        ("io", "error_message") => Some("io.error_message"),
        ("io", "error_from_code") => Some("io.error_from_code"),
        ("io", "read_line") => Some("io.read_line"),
        ("io", "flush_result") => Some("io.flush_result"),
        ("io", "ok_result") => Some("io.ok_result"),
        ("io", "print_result") => Some("io.print_result"),
        ("io", "eprint_result") => Some("io.eprint_result"),
        // GL-08（2027-01-02）：`io::flush_file` 与 `fs::flush_file` 共用同一 helper（把
        // FILE* 句柄交给 fflush；对 stdout/stderr 句柄同样适用）。
        ("io", "flush_file") => Some("fs.flush_file"),
        ("io", "flush_file_result") => Some("fs.flush_file_result"),
        ("alloc", "try_alloc") => Some("alloc.try_alloc"),
        ("alloc", "try_alloc_zeroed") => Some("alloc.try_alloc_zeroed"),
        ("alloc", "alloc") => Some("alloc.alloc"),
        ("alloc", "alloc_zeroed") => Some("alloc.alloc_zeroed"),
        ("alloc", "realloc") => Some("alloc.realloc"),
        ("alloc", "dealloc") => Some("alloc.dealloc"),
        ("alloc", "region_new") => Some("alloc.region_new"),
        ("alloc", "region_alloc") => Some("alloc.region_alloc"),
        ("alloc", "region_try_alloc") => Some("alloc.region_try_alloc"),
        ("alloc", "region_reset") => Some("alloc.region_reset"),
        ("alloc", "layout_new") => Some("alloc.layout_new"),
        ("alloc", "layout_try_new") => Some("alloc.layout_try_new"),
        ("alloc", "pool_new") => Some("alloc.pool_new"),
        ("alloc", "pool_alloc") => Some("alloc.pool_alloc"),
        ("alloc", "pool_free") => Some("alloc.pool_free"),
        _ => None,
    }
}

/// GL-11c/GL-08（2027-01-02）：内建类型/模块路径别名（`String::from`/`Vec::new`/`str::get`/
/// `HashMap::with_capacity`/`Box::new`…）。2 段（`String::from`）与 `std::` 前缀 3 段
/// （`std::String::from`/`std::str::get`/`std::mem::drop`）共用同一映射；`mem::drop/replace/swap`
/// 只在 `std::` 下暴露。此表只含 core/alloc 路径别名；host std 成员由 `std_runtime_export` 另表解析。
fn builtin_path_alias(path: &[String]) -> Option<Callee> {
    let is_std = path.first().map(|s| s == "std").unwrap_or(false);
    let p = if is_std { &path[1..] } else { path };
    if p.len() != 2 {
        return None;
    }
    let head = p[0].as_str();
    let tail = p[1].as_str();
    match head {
        "Box" => match tail {
            "new" => Some(Callee::BoxNew),
            "try_new" => Some(Callee::BoxTryNew),
            _ => None,
        },
        "String" => {
            let kind = match tail {
                "try_from" => crate::hir::StringBuiltin::TryFrom,
                "from_utf8" => crate::hir::StringBuiltin::FromUtf8,
                "new" => crate::hir::StringBuiltin::New,
                "from" => crate::hir::StringBuiltin::From,
                "with_capacity" => crate::hir::StringBuiltin::WithCapacity,
                "try_with_capacity" => crate::hir::StringBuiltin::TryWithCapacity,
                "push_str" => crate::hir::StringBuiltin::PushStr,
                "push_char" => crate::hir::StringBuiltin::PushChar,
                "try_push_char" => crate::hir::StringBuiltin::TryPushChar,
                "try_push_str" => crate::hir::StringBuiltin::TryPushStr,
                "try_truncate" => crate::hir::StringBuiltin::TryTruncate,
                "len" => crate::hir::StringBuiltin::Len,
                "capacity" => crate::hir::StringBuiltin::Capacity,
                "clear" => crate::hir::StringBuiltin::Clear,
                "reserve" => crate::hir::StringBuiltin::Reserve,
                "try_reserve" => crate::hir::StringBuiltin::TryReserve,
                "shrink_to_fit" => crate::hir::StringBuiltin::ShrinkToFit,
                "truncate" => crate::hir::StringBuiltin::Truncate,
                "pop" => crate::hir::StringBuiltin::Pop,
                "remove" => crate::hir::StringBuiltin::Remove,
                "insert" => crate::hir::StringBuiltin::Insert,
                "eq" => crate::hir::StringBuiltin::Eq,
                "eq_str" => crate::hir::StringBuiltin::EqStr,
                "replace" => crate::hir::StringBuiltin::Replace,
                "reverse" => crate::hir::StringBuiltin::Reverse,
                _ => return None,
            };
            Some(Callee::String(kind))
        }
        "Vec" => match tail {
            "new" => Some(Callee::Vec(crate::hir::VecBuiltin::New)),
            "with_capacity" => Some(Callee::Vec(crate::hir::VecBuiltin::WithCapacity)),
            "try_with_capacity" => Some(Callee::Vec(crate::hir::VecBuiltin::TryWithCapacity)),
            _ => None,
        },
        "HashMap" => match tail {
            "new" => Some(Callee::HashMap(crate::hir::HashMapBuiltin::New)),
            "with_capacity" => Some(Callee::HashMap(crate::hir::HashMapBuiltin::WithCapacity)),
            "try_with_capacity" => {
                Some(Callee::HashMap(crate::hir::HashMapBuiltin::TryWithCapacity))
            }
            _ => None,
        },
        "str" => {
            let kind = match tail {
                "is_char_boundary" => crate::hir::StringBuiltin::StrIsCharBoundary,
                "from_utf8" => crate::hir::StringBuiltin::StrFromUtf8,
                "get" => crate::hir::StringBuiltin::StrGet,
                "trim" => crate::hir::StringBuiltin::StrTrim,
                "trim_start" => crate::hir::StringBuiltin::StrTrimStart,
                "trim_end" => crate::hir::StringBuiltin::StrTrimEnd,
                "contains" => crate::hir::StringBuiltin::StrContains,
                "starts_with" => crate::hir::StringBuiltin::StrStartsWith,
                "ends_with" => crate::hir::StringBuiltin::StrEndsWith,
                "find" => crate::hir::StringBuiltin::StrFind,
                "rfind" => crate::hir::StringBuiltin::StrRfind,
                _ => return None,
            };
            Some(Callee::String(kind))
        }
        "mem" if is_std => match tail {
            "drop" => Some(Callee::Drop),
            "replace" => Some(Callee::MemReplace),
            "swap" => Some(Callee::MemSwap),
            "zeroed" => Some(Callee::Zeroed),
            _ => None,
        },
        _ => None,
    }
}

/// D65：impl 类型标签（拼方法符号名用；同一类型 + 同一 trait 的方法符号唯一）
fn impl_ty_label(ty: &ast::Type) -> String {
    match ty {
        ast::Type::Named(n) => n.clone(),
        // 2027-01-03 GL-11c R12：内置/用户泛型实参进符号名（`Vec<i64>` vs `Vec<String>`
        // 不能都退化成 `Vec_1`，否则同 trait 的具体 impl 会生成重复符号）。
        ast::Type::Generic { name, args } => {
            let mut s = name.clone();
            for a in args {
                s.push('_');
                s.push_str(&impl_ty_label(a));
            }
            s
        }
        // 2027-01-02 GL-11c R12：内建类型不再共用 `anon`，否则多个内建类型的同名 trait
        // 方法（如 `impl Write for String` 与 `impl Write for i64`）会生成重复符号。
        ast::Type::Scalar(s) => s.as_str().to_string(),
        ast::Type::String => "String".to_string(),
        ast::Type::Str => "str".to_string(),
        ast::Type::Never => "never".to_string(),
        ast::Type::Atomic { bits } => format!("AtomicU{bits}"),
        _ => "anon".to_string(),
    }
}

/// D65：AST 接收者形态 → HIR 接收者形态
fn map_receiver(r: ast::Receiver) -> HirReceiver {
    match r {
        ast::Receiver::Value => HirReceiver::Value,
        ast::Receiver::Ref => HirReceiver::Ref,
        ast::Receiver::RefMut => HirReceiver::RefMut,
    }
}

fn lower_unop(op: ast::UnOp) -> UnOp {
    match op {
        ast::UnOp::Not => UnOp::Not,
        ast::UnOp::Neg => UnOp::Neg,
        ast::UnOp::Deref => UnOp::Deref,
        ast::UnOp::Ref => UnOp::Ref,
        ast::UnOp::RefMut => UnOp::RefMut,
    }
}

/// 从 HIR 里找函数（测试用）。
impl Hir {
    pub fn fn_by_name(&self, name: &str) -> Option<&HirFn> {
        self.fns.iter().find(|f| f.name == name)
    }
}

/// 判断解析结果是否有错误（测试/驱动用）。
pub fn has_errors(diags: &[Diagnostic]) -> bool {
    diags.iter().any(|d| d.severity == Severity::Error)
}

/// 有向图 DFS：回边说明存在按值类型环，把环上的类型名记下来。
fn dfs_cycle(
    name: &str,
    graph: &HashMap<String, Vec<String>>,
    state: &mut HashMap<String, u8>,
    stack: &mut Vec<String>,
    cycles: &mut Vec<Vec<String>>,
) {
    state.insert(name.to_string(), 1);
    stack.push(name.to_string());
    if let Some(deps) = graph.get(name) {
        for dep in deps {
            match state.get(dep).copied().unwrap_or(0) {
                0 => dfs_cycle(dep, graph, state, stack, cycles),
                1 => {
                    if let Some(pos) = stack.iter().position(|n| n == dep) {
                        cycles.push(stack[pos..].to_vec());
                    }
                }
                _ => {}
            }
        }
    }
    stack.pop();
    state.insert(name.to_string(), 2);
}

/// B2-R6：元组解构的字段读表达式 `Local(root).p0.p1.idx`（`path` 目前恒空，保留给更深的嵌套/调试）。
fn tuple_field_expr(root: LocalId, path: &[String], idx: usize, span: Span) -> HirExpr {
    let mut e = HirExpr {
        kind: HirExprKind::Local(root),
        ty: None,
        span,
    };
    for seg in path {
        e = HirExpr {
            kind: HirExprKind::Field {
                base: Box::new(e),
                name: seg.clone(),
            },
            ty: None,
            span,
        };
    }
    HirExpr {
        kind: HirExprKind::Field {
            base: Box::new(e),
            name: idx.to_string(),
        },
        ty: None,
        span,
    }
}
