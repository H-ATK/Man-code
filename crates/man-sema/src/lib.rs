//! Man 语言语义分析（阶段三）。
//!
//! 红线（见 `docs/arch/architecture-v0.1.md` §3）：本 crate **不依赖** codegen / LLVM，
//! 这样 `man-lsp` 才能只拖前端 + sema 就完成全部诊断。
//!
//! 当前进度：
//! - 两遍扫描：先收所有 `fn` 签名，再查函数体 —— 递归和前向引用都能工作
//! - 作用域栈：块级作用域、内层遮蔽、同作用域重复定义报 E0105
//! - 名字解析：未定义变量/函数 E0101、`@` 插值变量未定义 E0107
//! - 可变性：给不可变变量赋值报 E0103
//! - 调用元数：E0104（解析阶段「吃满」规则的兜底）
//! - **类型检查**：E0102
//!
//! 尚未实现：峰值内存计算（下一步）。

use std::collections::HashMap;

use man_frontend::{
    codes, AssignOp, BinaryOp, Block, Diagnostic, Expr, ExprKind, Field, Item, Param, Place,
    Program, Span, Stmt, StmtKind, StrPart, Type, TypeName, UnaryOp,
};

/// 一个结构体的定义（字段顺序即布局顺序）。
#[derive(Clone)]
struct StructInfo {
    name: String,
    fields: Vec<Field>,
}

pub mod mem;

use mem::{MemFn, MemReport, Verdict};

/// 一个函数的签名（不含函数体）。
#[derive(Clone, Debug, PartialEq)]
pub struct FnSig {
    pub name: String,
    pub params: Vec<Param>,
    /// `None` 表示 `-> void`
    pub ret: Option<Type>,
    pub span: Span,
}

/// 语义分析的产物。
pub struct Analysis {
    pub fns: HashMap<String, FnSig>,
    pub diags: Vec<Diagnostic>,
    /// 峰值内存报告（`--mem-report` 的数据源）
    pub mem: MemReport,
}

impl Analysis {
    pub fn has_errors(&self) -> bool {
        self.diags.iter().any(Diagnostic::is_error)
    }

    pub fn fn_sig(&self, name: &str) -> Option<&FnSig> {
        self.fns.get(name)
    }
}

/// 分析一个已解析的文件。永远返回结果，不 panic。
pub fn analyze(program: &Program) -> Analysis {
    let mut analyzer = Analyzer {
        fns: HashMap::new(),
        structs: HashMap::new(),
        struct_ids: HashMap::new(),
        layouts: HashMap::new(),
        scopes: Vec::new(),
        diags: Vec::new(),
        current_ret: None,
        unsafe_depth: 0,
        volatile_depth: 0,
        loop_depth: 0,
        frames: HashMap::new(),
        current_fn: None,
        current_frame: 0,
        current_calls: Vec::new(),
        top_frame: 0,
        top_calls: Vec::new(),
        has_top_level_stmts: false,
        budget: None,
        static_bytes: 0,
    };
    analyzer.collect_signatures(program);
    analyzer.check_structs(program);
    analyzer.layout_structs(program);
    analyzer.check_entry(program);
    analyzer.walk_program(program);

    let mem = analyzer.finish();

    Analysis {
        fns: analyzer.fns,
        diags: analyzer.diags,
        mem,
    }
}

// ----------------------------------------------------------------------
// 内部类型表示
// ----------------------------------------------------------------------

/// 检查期的类型。
///
/// 关键点是 `IntLit` / `FloatLit`：字面量在**没有上下文**时不急着定成 `i64` / `f64`，
/// 这样 `let x: i32 = 1` 和 `f 1`（`f` 要 `i32`）都不需要隐式转换就能通过。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ty {
    Concrete(TypeName),
    /// `*T`（v0.2 只有单层）
    Pointer(TypeName),
    /// `null` 字面量：没有自己的类型，只向指针靠拢
    Null,
    /// 具名结构体
    Struct(u32),
    /// `*Point`：指向结构体的指针
    StructPtr(u32),
    /// 整数字面量，等待上下文决定具体位宽
    IntLit,
    /// 浮点字面量，等待上下文决定 f32 / f64
    FloatLit,
    /// 已经报过错，后续检查一律跳过，避免错误雪崩
    Error,
}

impl Ty {
    fn concrete(t: TypeName) -> Ty {
        Ty::Concrete(t)
    }

    fn from_type(t: Type) -> Ty {
        match t {
            Type::Scalar(name) => Ty::Concrete(name),
            Type::Ptr(name) => Ty::Pointer(name),
            Type::Struct(id) => Ty::Struct(id),
            Type::PtrStruct(id) => Ty::StructPtr(id),
        }
    }

    fn is_integer(self) -> bool {
        match self {
            Ty::IntLit => true,
            Ty::Concrete(t) => is_integer(t),
            _ => false,
        }
    }

    fn is_float(self) -> bool {
        match self {
            Ty::FloatLit => true,
            Ty::Concrete(t) => is_float(t),
            _ => false,
        }
    }

    fn is_numeric(self) -> bool {
        self.is_integer() || self.is_float()
    }

    /// 收尾：没被上下文定型的字面量，按规范默认成 `i64` / `f64`。
    fn as_type(self) -> Type {
        match self {
            Ty::Concrete(t) => Type::Scalar(t),
            Ty::Pointer(t) => Type::Ptr(t),
            Ty::IntLit => Type::Scalar(TypeName::I64),
            Ty::FloatLit => Type::Scalar(TypeName::F64),
            // `null` 没有指针上下文就没有类型；调用方应先检查并报 E0404
            Ty::Null => Type::Scalar(TypeName::I64),
            Ty::Struct(id) => Type::Struct(id),
            Ty::StructPtr(id) => Type::PtrStruct(id),
            Ty::Error => Type::Scalar(TypeName::I64),
        }
    }
}

fn is_integer(t: TypeName) -> bool {
    matches!(
        t,
        TypeName::I8
            | TypeName::I16
            | TypeName::I32
            | TypeName::I64
            | TypeName::U8
            | TypeName::U16
            | TypeName::U32
            | TypeName::U64
    )
}

fn is_float(t: TypeName) -> bool {
    matches!(t, TypeName::F32 | TypeName::F64)
}

fn is_error(t: Ty) -> bool {
    matches!(t, Ty::Error)
}

/// 两个类型能否统一。字面量会向具体类型靠拢，具体类型之间**只认完全相等**。
fn unify(a: Ty, b: Ty) -> Option<Ty> {
    use Ty::*;
    Some(match (a, b) {
        (Error, _) | (_, Error) => Error,
        (IntLit, IntLit) => IntLit,
        (FloatLit, FloatLit) => FloatLit,
        (IntLit, t) if t.is_integer() => t,
        (t, IntLit) if t.is_integer() => t,
        (FloatLit, t) if t.is_float() => t,
        (t, FloatLit) if t.is_float() => t,
        (Concrete(x), Concrete(y)) if x == y => Concrete(x),
        // 指针只在「指向同一类型」时相等；整数与指针之间没有隐式转换
        (Pointer(x), Pointer(y)) if x == y => Pointer(x),
        // `null` 向指针靠拢；`null == null` 是类型不明的（留空让调用方报 E0404）
        (Null, Null) => Null,
        (Null, Pointer(t)) | (Pointer(t), Null) => Pointer(t),
        (StructPtr(x), StructPtr(y)) if x == y => StructPtr(x),
        _ => return None,
    })
}

fn describe(t: Ty) -> String {
    match t {
        Ty::Concrete(x) => x.as_str().to_string(),
        Ty::Pointer(x) => format!("*{}", x.as_str()),
        Ty::Null => "null".to_string(),
        Ty::Struct(id) => format!("结构体 #{id}"),
        Ty::StructPtr(id) => format!("指向结构体 #{id} 的指针"),
        Ty::IntLit => "整数字面量".to_string(),
        Ty::FloatLit => "浮点字面量".to_string(),
        Ty::Error => "<错误>".to_string(),
    }
}

// ----------------------------------------------------------------------
// 分析器
// ----------------------------------------------------------------------

#[derive(Clone, Copy)]
struct VarInfo {
    ty: Type,
    mutable: bool,
    /// 这个变量的初始值已经出过错，后续引用一律当 `Error` 处理，避免连锁报错
    poisoned: bool,
}

struct Analyzer {
    fns: HashMap<String, FnSig>,
    /// 结构体编号 → 定义
    structs: HashMap<u32, StructInfo>,
    /// 结构体名 → 编号
    struct_ids: HashMap<String, u32>,
    /// 结构体布局（大小、对齐、字段偏移）
    layouts: mem::LayoutTable,
    scopes: Vec<HashMap<String, VarInfo>>,
    diags: Vec<Diagnostic>,
    /// 当前函数的返回类型；`None` 表示 `void`（顶层语句也按 void 处理）
    current_ret: Option<Type>,
    /// 循环嵌套深度：`break` / `continue` 只能出现在 > 0 的地方
    loop_depth: usize,
    /// `unsafe` 块嵌套深度；0 表示当前不在危险区域
    unsafe_depth: usize,
    /// `volatile` 块嵌套深度；> 0 时指针访问按硬件 I/O 处理
    volatile_depth: usize,

    // ---- 峰值内存所需的累积器 ----
    /// 调用图节点：函数名 → (帧大小, 直接调用)
    frames: HashMap<String, MemFn>,
    /// 当前正在分析的函数；`None` 表示在顶层
    current_fn: Option<String>,
    current_frame: u64,
    current_calls: Vec<String>,
    /// 顶层语句的累积量（它们构成隐式 main）
    top_frame: u64,
    top_calls: Vec<String>,
    has_top_level_stmts: bool,
    budget: Option<(u64, Span)>,
    static_bytes: u64,
}

impl Analyzer {
    // ------------------------------------------------------------------
    // 第一遍：收集签名
    // ------------------------------------------------------------------

    fn collect_signatures(&mut self, program: &Program) {
        for item in &program.items {
            let Item::Fn(decl) = item else { continue };

            if self.fns.contains_key(&decl.name) {
                self.diags.push(
                    Diagnostic::error(
                        codes::DUPLICATE_DEF,
                        decl.span,
                        format!("函数 `{}` 重复定义", decl.name),
                    )
                    .with_help("v0.1 不支持函数重载，换个名字"),
                );
                continue;
            }

            self.fns.insert(
                decl.name.clone(),
                FnSig {
                    name: decl.name.clone(),
                    params: decl.params.clone(),
                    ret: decl.ret,
                    span: decl.span,
                },
            );
        }
    }

    // ------------------------------------------------------------------
    // 第二遍：走函数体与顶层语句
    // ------------------------------------------------------------------

    /// 入口规则（规范 §4.3）：
    /// 有 `fn main` 时，签名必须合法，且顶层不能再有可执行语句。
    fn check_entry(&mut self, program: &Program) {
        let Some((params_empty, ret, span)) = self
            .fns
            .get("main")
            .map(|sig| (sig.params.is_empty(), sig.ret, sig.span))
        else {
            return;
        };

        if !params_empty {
            self.diags.push(
                Diagnostic::error(codes::BAD_MAIN, span, "`fn main` 不能带参数")
                    .with_help("把参数挪到别的函数里，由 `main` 去调用"),
            );
        }

        match ret {
            None | Some(Type::Scalar(TypeName::I32)) => {}
            Some(other) => self.diags.push(
                Diagnostic::error(
                    codes::BAD_MAIN,
                    span,
                    format!("`fn main` 只能返回 i32 或 void，这里写的是 {}", other),
                )
                .with_help("进程退出码是 i32；不需要返回码就写成 `fn main {`"),
            ),
        }

        if let Some(stmt) = program.items.iter().find_map(|item| match item {
            Item::Stmt(stmt) => Some(stmt),
            _ => None,
        }) {
            self.diags.push(
                Diagnostic::error(
                    codes::TOP_LEVEL_STMT,
                    stmt.span,
                    "有了 `fn main` 就不能再有顶层语句",
                )
                .with_help("把顶层语句移进 `main`，或者删掉 `fn main` 改用隐式 main"),
            );
        }
    }

    fn walk_program(&mut self, program: &Program) {
        self.push_scope();

        for item in &program.items {
            match item {
                // 结构体声明本身不产生代码，检查在 `check_structs` 里做
                Item::Struct(_) => {}
                Item::Fn(decl) => {
                    self.current_fn = Some(decl.name.clone());
                    self.current_frame = 0;
                    self.current_calls.clear();

                    self.push_scope();
                    for param in &decl.params {
                        self.declare(&param.name, false, param.ty, param.span);
                    }
                    let saved = self.current_ret;
                    self.current_ret = decl.ret;
                    for stmt in &decl.body.stmts {
                        self.walk_stmt(stmt);
                    }
                    self.current_ret = saved;

                    // 声明了返回值却可能没写 return —— 这类错误在自举时会静默返回 0，
                    // 必须现在拦住
                    if decl.ret.is_some() && !block_always_returns(&decl.body.stmts) {
                        self.diags.push(
                            Diagnostic::error(
                                codes::MISSING_RETURN,
                                decl.span,
                                format!("函数 `{}` 声明了返回值，但可能没有 `return`", decl.name),
                            )
                            .with_help("在函数末尾补 `return ...`，或者把返回类型改成 `-> void`"),
                        );
                    }

                    self.pop_scope();

                    let frame = mem::align8(self.current_frame);
                    let callees = std::mem::take(&mut self.current_calls);
                    self.frames.insert(
                        decl.name.clone(),
                        MemFn {
                            name: decl.name.clone(),
                            frame,
                            callees,
                        },
                    );
                    self.current_fn = None;
                }
                Item::Stmt(stmt) => {
                    self.has_top_level_stmts = true;
                    self.walk_stmt(stmt);
                }
                Item::Budget(decl) => {
                    self.budget = Some((decl.bytes, decl.span));
                }
                Item::Error => {}
            }
        }

        self.pop_scope();

        // 顶层语句就是隐式 main，单独算一个帧
        if self.has_top_level_stmts {
            let frame = mem::align8(self.top_frame);
            let callees = std::mem::take(&mut self.top_calls);
            self.frames.insert(
                "main".to_string(),
                MemFn {
                    name: "main".to_string(),
                    frame,
                    callees,
                },
            );
        }
    }

    /// 汇总内存报告，并发出预算相关警告。
    fn finish(&mut self) -> MemReport {
        let entry = if self.frames.contains_key("main") {
            Some("main".to_string())
        } else {
            None
        };

        let budget_bytes = self.budget.map(|(bytes, _)| bytes);
        let report = mem::build(
            std::mem::take(&mut self.frames),
            entry,
            self.static_bytes,
            budget_bytes,
        );

        self.emit_mem_warnings(&report);
        report
    }

    fn emit_mem_warnings(&mut self, report: &MemReport) {
        let span = self.budget.map(|(_, span)| span).unwrap_or_default();

        match (report.verdict, report.peak, report.budget) {
            (Verdict::OverBudget, Some(peak), Some(limit)) => {
                self.diags.push(
                    Diagnostic::warning(
                        codes::MEM_OVER_BUDGET,
                        span,
                        format!("峰值栈 {peak} 字节，超出预算 {limit} 字节"),
                    )
                    .with_help("减少局部变量、压平调用链，或者把 `budget` 调大"),
                );
            }
            (Verdict::NearBudget, Some(peak), Some(limit)) => {
                let percent = peak * 100 / limit.max(1);
                self.diags.push(
                    Diagnostic::warning(
                        codes::MEM_NEAR_BUDGET,
                        span,
                        format!("峰值栈 {peak} 字节，已达预算 {limit} 的 {percent}%"),
                    )
                    .with_help("余量不多了，改代码前先想想还加不加得进去"),
                );
            }
            _ => {}
        }

        let unbounded = report.unbounded();
        if !unbounded.is_empty() {
            let names = unbounded.join("、");
            // 指到第一个递归函数身上，而不是 budget 那一行——
            // 否则 caret 会画在预算声明下面，看着像预算本身有问题
            let culprit = self
                .fns
                .get(unbounded[0])
                .map(|sig| sig.span)
                .unwrap_or(span);

            self.diags.push(
                Diagnostic::warning(
                    codes::MEM_UNBOUNDED,
                    culprit,
                    format!("递归让峰值内存无法静态界定：{names}"),
                )
                .with_help("运行时会有栈上限兜底（阶段五的运行时防火墙）"),
            );
        }
    }

    fn walk_stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Let {
                mutable,
                name,
                ty,
                init,
            } => {
                // 先算初始值再登记名字：`let x = x` 里的 x 指的是外层那个
                let actual = self.check_expr(init, *ty);

                let stored = match ty {
                    Some(annotated) => {
                        self.expect_type(actual, *annotated, init.span, "类型标注");
                        *annotated
                    }
                    None => {
                        // `let p = null` 没有指针上下文，无法推断
                        if actual == Ty::Null {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::NULL_CONTEXT,
                                    init.span,
                                    "`null` 需要指针上下文才能确定类型",
                                )
                                .with_help("写成 `let p: *i64 = null`"),
                            );
                            Type::Ptr(TypeName::I64)
                        } else {
                            let resolved = actual.as_type();
                            if resolved == Type::Scalar(TypeName::Void) && !is_error(actual) {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        init.span,
                                        "不能把 `void` 存进变量",
                                    )
                                    .with_help("这个表达式没有返回值；去掉 `let`，直接调用它"),
                                );
                                Type::Scalar(TypeName::I64)
                            } else {
                                resolved
                            }
                        }
                    }
                };

                self.declare_poisoned(name, *mutable, stored, is_error(actual), stmt.span);
            }

            StmtKind::Assign { target, op, value } => {
                self.check_assign(target, *op, value, stmt.span)
            }

            StmtKind::Print(expr) => {
                let ty = self.check_expr(expr, None);
                if ty == Ty::concrete(TypeName::Void) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            expr.span,
                            "`print` 不能打印 `void`",
                        )
                        .with_help("这个表达式没有返回值"),
                    );
                }
            }

            StmtKind::If {
                cond,
                then,
                else_branch,
            } => {
                self.require_bool(cond, "`if` 的条件");
                self.walk_block(then);
                if let Some(branch) = else_branch {
                    self.walk_stmt(branch);
                }
            }

            StmtKind::While { cond, body } => {
                self.require_bool(cond, "`while` 的条件");
                self.loop_depth += 1;
                self.walk_block(body);
                self.loop_depth -= 1;
            }

            StmtKind::For {
                var,
                from,
                to,
                body,
            } => {
                let from_ty = self.check_expr(from, None);
                let to_ty = self.check_expr(to, None);

                let bound = match unify(from_ty, to_ty) {
                    Some(t) if t.is_integer() => t.as_type(),
                    Some(t) => {
                        self.diags.push(Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            to.span,
                            format!("区间必须是整型，却得到 {}", describe(t)),
                        ));
                        Type::Scalar(TypeName::I64)
                    }
                    None => {
                        self.diags.push(Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            to.span,
                            format!(
                                "区间两端类型不一致：{} 和 {}",
                                describe(from_ty),
                                describe(to_ty)
                            ),
                        ));
                        Type::Scalar(TypeName::I64)
                    }
                };

                self.push_scope();
                // 循环变量是只读的：想改就自己 `let mut`
                self.declare(var, false, bound, stmt.span);
                self.loop_depth += 1;
                for s in &body.stmts {
                    self.walk_stmt(s);
                }
                self.loop_depth -= 1;
                self.pop_scope();
            }

            StmtKind::Return(value) => self.check_return(value, stmt.span),

            StmtKind::Block(block) => self.walk_block(block),

            // v0.2 第 3 步：`unsafe` 只做作用域，不授予任何新能力。
            // 第 4 步起，解引用等操作会检查 unsafe_depth > 0。
            StmtKind::Unsafe(block) => {
                self.unsafe_depth += 1;
                self.walk_block(block);
                self.unsafe_depth -= 1;
            }

            // `poke(p, 7)`：只有副作用的调用
            StmtKind::ExprStmt(expr) => {
                if let ExprKind::Call { callee, args, .. } = &expr.kind {
                    match self.fns.get(callee) {
                        Some(sig) if sig.ret.is_none() => {
                            let _ = self.check_call(callee, args, expr.span);
                        }
                        Some(sig) => {
                            let ret = sig.ret.map(|t| t.to_string()).unwrap_or_default();
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNEXPECTED_TOKEN,
                                    expr.span,
                                    format!("`{callee}` 返回 {ret}，必须使用它的返回值"),
                                )
                                .with_help("只有 `-> void` 的函数才能单独成句；否则用 `let` 接住"),
                            );
                            let _ = self.check_call(callee, args, expr.span);
                        }
                        None => {
                            let _ = self.check_call(callee, args, expr.span);
                        }
                    }
                } else {
                    let _ = self.check_expr(expr, None);
                }
            }

            // `volatile { }`：里面的指针访问是硬件 I/O。
            // 它不隐含 unsafe——两层含义分开：unsafe 是"我负责"，volatile 是"别优化"。
            StmtKind::Volatile(block) => {
                if self.unsafe_depth == 0 {
                    self.diags.push(
                        Diagnostic::error(
                            codes::VOLATILE_NOT_SAFE,
                            stmt.span,
                            "`volatile` 块必须写在 `unsafe` 块内",
                        )
                        .with_help("硬件访问既是危险操作，也是不许优化的事——两层都要声明"),
                    );
                }
                self.volatile_depth += 1;
                self.walk_block(block);
                self.volatile_depth -= 1;
            }
            StmtKind::Break => self.check_loop_control("break", stmt.span),
            StmtKind::Continue => self.check_loop_control("continue", stmt.span),
            StmtKind::Error => {}
        }
    }

    fn check_loop_control(&mut self, keyword: &str, span: Span) {
        if self.loop_depth > 0 {
            return;
        }
        self.diags.push(
            Diagnostic::error(
                codes::LOOP_CONTROL_OUTSIDE,
                span,
                format!("`{keyword}` 只能写在循环里"),
            )
            .with_help("放进 `while` 或 `for` 的块里"),
        );
    }

    fn check_return(&mut self, value: &Option<Expr>, span: Span) {
        match (self.current_ret, value) {
            (Some(ret), Some(expr)) => {
                let actual = self.check_expr(expr, Some(ret));
                self.expect_type(actual, ret, expr.span, "返回值");
            }
            (Some(ret), None) => self.diags.push(
                Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    span,
                    format!("这个函数声明了返回 {}，`return` 后面不能空着", ret),
                )
                .with_help("补上返回值，或者把签名改成 `-> void`"),
            ),
            (None, Some(expr)) => {
                let _ = self.check_expr(expr, None);
                self.diags.push(
                    Diagnostic::error(codes::TYPE_MISMATCH, span, "这里不应该有返回值")
                        .with_help("只有签名里写了 `-> 类型` 的函数才能 `return 值`"),
                );
            }
            (None, None) => {}
        }
    }

    fn walk_block(&mut self, block: &Block) {
        self.push_scope();
        for stmt in &block.stmts {
            self.walk_stmt(stmt);
        }
        self.pop_scope();
    }

    // ------------------------------------------------------------------
    // 类型检查：表达式
    // ------------------------------------------------------------------

    fn check_expr(&mut self, expr: &Expr, expected: Option<Type>) -> Ty {
        match &expr.kind {
            ExprKind::Int(_) => match expected {
                Some(Type::Scalar(t)) if is_integer(t) => Ty::concrete(t),
                _ => Ty::IntLit,
            },
            ExprKind::Float(_) => match expected {
                Some(Type::Scalar(t)) if is_float(t) => Ty::concrete(t),
                _ => Ty::FloatLit,
            },
            ExprKind::Bool(_) => Ty::concrete(TypeName::Bool),

            ExprKind::Null => Ty::Null,

            ExprKind::AddrOf(name) => self.check_addr_of(name, expr.span),

            ExprKind::Deref(inner) => self.check_deref(inner, expr.span),

            ExprKind::Field { base, name } => self.check_field(base, name, expr.span),

            ExprKind::Index { base, index } => self.check_index(base, index, expr.span),

            ExprKind::Str(parts) => {
                self.check_interp(parts, expr.span);
                // rodata 的粗略占用（重复字面量没有合并，是上界）
                for part in parts {
                    if let StrPart::Text(text) = part {
                        self.static_bytes += text.len() as u64;
                    }
                }
                Ty::concrete(TypeName::Str)
            }

            ExprKind::Ident(name) => match self.lookup(name) {
                Some((_, _, true)) => Ty::Error,
                Some((ty, _, false)) => Ty::from_type(ty),
                None => {
                    self.undefined(name, expr.span);
                    Ty::Error
                }
            },

            ExprKind::Unary { op, operand } => {
                let inner = self.check_expr(operand, expected);
                if is_error(inner) {
                    return Ty::Error;
                }
                match op {
                    UnaryOp::Neg if inner.is_numeric() => inner,
                    UnaryOp::Not if inner == Ty::concrete(TypeName::Bool) => inner,
                    _ => {
                        self.diags.push(Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            expr.span,
                            format!("`{}` 不能用在 {} 上", op.as_str(), describe(inner)),
                        ));
                        Ty::Error
                    }
                }
            }

            ExprKind::Binary { op, lhs, rhs } => {
                self.check_binary(*op, lhs, rhs, expected, expr.span)
            }

            ExprKind::Cast { operand, ty } => self.check_cast(operand, *ty, expr.span),

            ExprKind::Call { callee, args, .. } => self.check_call(callee, args, expr.span),

            ExprKind::Group(inner) => self.check_expr(inner, expected),

            ExprKind::Error => Ty::Error,
        }
    }

    /// 类型转换：数值之间（v0.1）、以及指针相关的三种（v0.2）。
    fn check_cast(&mut self, operand: &Expr, ty: Type, span: Span) -> Ty {
        let inner = self.check_expr(operand, None);
        if is_error(inner) {
            return Ty::from_type(ty);
        }

        let pointer_involved = ty.is_pointer() || matches!(inner, Ty::Pointer(_) | Ty::Null);

        if !pointer_involved {
            if !(inner.is_numeric() || inner == Ty::concrete(TypeName::Bool)) {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("不能把 {} 转成 {}", describe(inner), ty),
                    )
                    .with_help("只允许在数值类型之间转换；指针转换要用 `as *T` / `as i64`"),
                );
            }
            return Ty::from_type(ty);
        }

        // ---- 指针相关的三种转换，都必须在 unsafe 内 ----
        if self.unsafe_depth == 0 {
            self.diags.push(
                Diagnostic::error(
                    codes::POINTER_NOT_SAFE,
                    span,
                    "指针与整数之间的转换必须在 `unsafe` 块内",
                )
                .with_help("包一层 `unsafe { ... }`：这一步会造出任意地址"),
            );
        }

        let ok = match (&ty, inner) {
            // 整数 → 指针
            (Type::Ptr(_), t) if t.is_integer() || t == Ty::IntLit => true,
            // 指针 → 指针（重新解释）
            (Type::Ptr(_), Ty::Pointer(_)) => true,
            // 结构体指针 ↔ 标量指针：两个方向都要，否则"把一段内存解释成结构体"
            // 这个最常用的场景会走不通
            (Type::Ptr(_), Ty::StructPtr(_)) => true,
            (Type::PtrStruct(_), Ty::Pointer(_)) => true,
            (Type::PtrStruct(_), Ty::StructPtr(_)) => true,
            // 指针 → 整数
            (Type::Scalar(TypeName::I64), Ty::Pointer(_)) => true,
            (Type::Ptr(_), Ty::Null) => true,
            (Type::Ptr(_), other) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("不能把 {} 转成指针", describe(other)),
                    )
                    .with_help("只有整数或另一个指针能转成指针"),
                );
                false
            }
            (_, other) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("指针只能转成 `i64` 或另一个指针，不能转成 {}", ty),
                    )
                    .with_help(format!("这里的源类型是 {}", describe(other))),
                );
                false
            }
        };
        let _ = ok;

        Ty::from_type(ty)
    }

    fn check_binary(
        &mut self,
        op: BinaryOp,
        lhs: &Expr,
        rhs: &Expr,
        expected: Option<Type>,
        span: Span,
    ) -> Ty {
        // 期望类型只往下传给「结果类型与操作数相同」的运算符
        let operand_expected = match op {
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => None,
            BinaryOp::Eq | BinaryOp::Ne => None,
            BinaryOp::And | BinaryOp::Or => Some(Type::Scalar(TypeName::Bool)),
            _ => expected.filter(
                |t| matches!(t, Type::Scalar(name) if is_integer(*name) || is_float(*name)),
            ),
        };

        let left = self.check_expr(lhs, operand_expected);
        let right = self.check_expr(rhs, operand_expected);

        if is_error(left) || is_error(right) {
            return Ty::Error;
        }

        self.binary_result(op, left, right, span)
    }

    fn binary_result(&mut self, op: BinaryOp, left: Ty, right: Ty, span: Span) -> Ty {
        use BinaryOp as B;

        // 指针参与的**算术**先拦：只有 `p + n` / `p - n` 合法。
        // 比较（== / != / < ...）不走这里，交给下面的 unify 逻辑。
        let pointer_involved = matches!(left, Ty::Pointer(_)) || matches!(right, Ty::Pointer(_));
        if pointer_involved && !matches!(op, B::Eq | B::Ne) {
            return self.pointer_arithmetic(op, left, right, span);
        }

        let unified = unify(left, right);

        match op {
            B::Add | B::Sub | B::Mul | B::Div => match unified {
                Some(t) if t.is_numeric() => t,
                _ => self.binary_type_error(op, left, right, span),
            },

            // v0.1 的 `%` 只给整型
            B::Rem => match unified {
                Some(t) if t.is_integer() => t,
                _ => self.binary_type_error(op, left, right, span),
            },

            B::Shl | B::Shr => match unified {
                Some(t) if t.is_integer() => t,
                _ => self.binary_type_error(op, left, right, span),
            },

            B::BitAnd | B::BitXor | B::BitOr => match unified {
                Some(t) if t.is_integer() => t,
                _ => self.binary_type_error(op, left, right, span),
            },

            B::Lt | B::Le | B::Gt | B::Ge => match unified {
                Some(t) if t.is_numeric() => Ty::concrete(TypeName::Bool),
                _ => self.binary_type_error(op, left, right, span),
            },

            // `==` / `!=` 认任何能统一的类型，包括 bool、str 和指针
            B::Eq | B::Ne => match unified {
                // `null == null` 两边都没有类型，无法判断在比较什么
                Some(Ty::Null) => {
                    self.diags.push(
                        Diagnostic::error(
                            codes::NULL_CONTEXT,
                            span,
                            "两个 `null` 比较没有意义：无法推断指针类型",
                        )
                        .with_help("至少有一边要是具体的指针变量"),
                    );
                    Ty::Error
                }
                Some(_) => Ty::concrete(TypeName::Bool),
                None => self.binary_type_error(op, left, right, span),
            },

            B::And | B::Or => {
                if left == Ty::concrete(TypeName::Bool) && right == Ty::concrete(TypeName::Bool) {
                    Ty::concrete(TypeName::Bool)
                } else {
                    self.binary_type_error(op, left, right, span)
                }
            }
        }
    }

    /// 指针算术：只允许 `指针 ± 整数`。
    ///
    /// 按 §3.4 的分级，这属于**高危**操作：
    /// 必须在 `unsafe` 内，且不能在嵌套的 `unsafe` 里（E0402）。
    fn pointer_arithmetic(&mut self, op: BinaryOp, left: Ty, right: Ty, span: Span) -> Ty {
        use BinaryOp as B;

        let result = match (op, left, right) {
            (B::Add | B::Sub, Ty::Pointer(t), r) if r.is_integer() || r == Ty::IntLit => {
                Ty::Pointer(t)
            }
            (B::Add | B::Sub, l, Ty::Pointer(_)) if l.is_integer() || l == Ty::IntLit => {
                // `1 + p` 也能算，但顺序反了容易看错；v0.2 只允许指针在左边
                self.diags.push(
                    Diagnostic::error(codes::BAD_PTR_ARITH, span, "指针算术里指针必须写在左边")
                        .with_help("写成 `p + 1`，不要写 `1 + p`"),
                );
                return Ty::Error;
            }
            (_, Ty::Pointer(_), Ty::Pointer(_)) => {
                self.diags.push(
                    Diagnostic::error(codes::BAD_PTR_ARITH, span, "两个指针不能相加减")
                        .with_help("v0.2 不支持 `p - q` 求距离；要算距离先 `as i64` 再相减"),
                );
                return Ty::Error;
            }
            (B::Add | B::Sub, Ty::Pointer(_), other) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::BAD_PTR_ARITH,
                        span,
                        format!("指针只能加减整数，这里是 {}", describe(other)),
                    )
                    .with_help("步长是整数，单位是元素个数"),
                );
                return Ty::Error;
            }
            _ => {
                self.diags.push(
                    Diagnostic::error(
                        codes::BAD_PTR_ARITH,
                        span,
                        format!("指针不支持 `{}`", op.as_str()),
                    )
                    .with_help("v0.2 只支持 `p + n` 和 `p - n`"),
                );
                return Ty::Error;
            }
        };

        // 门禁：必须在 unsafe 里，且必须在最外层
        if self.unsafe_depth == 0 {
            self.diags.push(
                Diagnostic::error(
                    codes::POINTER_NOT_SAFE,
                    span,
                    "指针算术必须在 `unsafe` 块内",
                )
                .with_help("包一层 `unsafe { ... }`"),
            );
        } else if self.unsafe_depth > 1 {
            self.diags.push(
                Diagnostic::error(
                    codes::HIGH_RISK_OUTER,
                    span,
                    "指针算术必须写在**最外层**的 `unsafe` 里",
                )
                .with_help("嵌套的 `unsafe` 里只允许解引用；把这段挪到外层"),
            );
        }

        result
    }

    fn binary_type_error(&mut self, op: BinaryOp, left: Ty, right: Ty, span: Span) -> Ty {
        self.diags.push(
            Diagnostic::error(
                codes::TYPE_MISMATCH,
                span,
                format!(
                    "`{}` 两边的类型不匹配：{} 和 {}",
                    op.as_str(),
                    describe(left),
                    describe(right)
                ),
            )
            .with_help("Man 不做隐式类型转换，需要的话用 `as` 显式转换"),
        );
        Ty::Error
    }

    /// `&x`：只能取变量的地址（规范 §2.2）。
    /// 按 C 规则算出所有结构体的布局。
    ///
    /// 递归包含自己的结构体没有有限大小（E0502），这里用"正在计算"的标记拦住，
    /// 避免无限递归。
    fn layout_structs(&mut self, program: &Program) {
        let mut in_progress: Vec<u32> = Vec::new();

        let ids: Vec<u32> = program
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Struct(decl) => Some(decl.id),
                _ => None,
            })
            .collect();

        for id in ids {
            self.compute_layout(id, &mut in_progress);
        }
    }

    fn compute_layout(&mut self, id: u32, in_progress: &mut Vec<u32>) -> Option<mem::StructLayout> {
        if let Some(done) = self.layouts.get(&id) {
            return Some(done.clone());
        }
        if in_progress.contains(&id) {
            return None;
        }

        let info = self.structs.get(&id).cloned()?;

        in_progress.push(id);

        // 先把字段里出现的结构体算出来
        let field_types: Vec<Type> = info.fields.iter().map(|field| field.ty).collect();
        for field_ty in &field_types {
            if let Type::Struct(inner) = field_ty {
                if self.compute_layout(*inner, in_progress).is_none() {
                    let span = info
                        .fields
                        .iter()
                        .find(|f| f.ty == *field_ty)
                        .map(|f| f.span)
                        .unwrap_or(
                            info.fields
                                .first()
                                .map(|f| f.span)
                                .unwrap_or(Span { start: 0, end: 0 }),
                        );
                    self.diags.push(
                        Diagnostic::error(
                            codes::RECURSIVE_STRUCT,
                            span,
                            format!("结构体 `{}` 直接或间接包含了自己", info.name),
                        )
                        .with_help("结构体不能按值包含自身（大小会是无限的）；用 `*自己` 代替"),
                    );
                    in_progress.pop();
                    return None;
                }
            }
        }

        let layout = mem::layout_struct(&field_types, &self.layouts);
        self.layouts.insert(id, layout.clone());
        in_progress.pop();
        Some(layout)
    }

    /// 结构化检查：字段重名、结构体重名。
    ///
    /// 布局与递归包含留到能构造结构体时再做（现在还没有表达式能产生结构体值）。
    fn check_structs(&mut self, program: &Program) {
        let mut seen_names: HashMap<String, Span> = HashMap::new();

        for item in &program.items {
            let Item::Struct(decl) = item else { continue };

            self.structs.insert(
                decl.id,
                StructInfo {
                    name: decl.name.clone(),
                    fields: decl.fields.clone(),
                },
            );
            self.struct_ids.insert(decl.name.clone(), decl.id);

            if let Some(_previous) = seen_names.get(&decl.name) {
                self.diags.push(
                    Diagnostic::error(
                        codes::DUPLICATE_STRUCT,
                        decl.span,
                        format!("结构体 `{}` 重复定义", decl.name),
                    )
                    .with_help("换个名字"),
                );
            } else {
                seen_names.insert(decl.name.clone(), decl.span);
            }

            let mut seen_fields: HashMap<&str, Span> = HashMap::new();
            for field in &decl.fields {
                if seen_fields.contains_key(field.name.as_str()) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::DUPLICATE_FIELD,
                            field.span,
                            format!("字段 `{}` 在 `{}` 里重复定义", field.name, decl.name),
                        )
                        .with_help("同名字段会让内存布局无法确定"),
                    );
                } else {
                    seen_fields.insert(field.name.as_str(), field.span);
                }

                // 嵌套结构体字段：代码生成还没接（聚合里套聚合），
                // 明确报出来，别让它走到后面变成"找不到函数 Inner"这种误导信息
                if matches!(field.ty, Type::Struct(_)) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::CODEGEN_UNSUPPORTED,
                            field.span,
                            format!(
                                "结构体字段暂时只支持标量和指针，`{}` 是嵌套结构体",
                                field.name
                            ),
                        )
                        .with_help("把嵌套的部分拆成独立的字段，或者用 `*结构体` 指针"),
                    );
                }
            }
        }
    }

    fn check_addr_of(&mut self, name: &str, span: Span) -> Ty {
        match self.lookup(name) {
            None => {
                self.undefined(name, span);
                Ty::Error
            }
            Some((_, _, true)) => Ty::Error,
            Some((Type::Ptr(_), _, false)) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::MULTI_LEVEL_PTR,
                        span,
                        "v0.2 只支持单层指针：不能取指针变量的地址",
                    )
                    .with_help("`&p` 会得到 `**T`，留到后续版本"),
                );
                Ty::Error
            }
            Some((Type::Scalar(t), _, false)) => Ty::Pointer(t),
            Some((Type::Struct(id), _, false)) => Ty::StructPtr(id),
            Some((Type::PtrStruct(_), _, false)) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::MULTI_LEVEL_PTR,
                        span,
                        "不能取指针变量的地址（会得到多级指针）",
                    )
                    .with_help("`&p` 里的 p 已经是 `*T`"),
                );
                Ty::Error
            }
        }
    }

    /// `size_of(T)` / `offset_of(T, field)`：编译期常量，T 写结构体名。
    fn check_type_query(&mut self, callee: &str, args: &[Expr], span: Span) -> Ty {
        let expected_args = if callee == "size_of" { 1 } else { 2 };
        if args.len() != expected_args {
            self.diags.push(
                Diagnostic::error(
                    codes::STRUCT_ARITY,
                    span,
                    format!(
                        "`{callee}` 需要 {expected_args} 个参数，这里给了 {} 个",
                        args.len()
                    ),
                )
                .with_help("`size_of(结构体名)`、`offset_of(结构体名, 字段名)`"),
            );
            return Ty::Error;
        }

        let Some(Expr {
            kind: ExprKind::Ident(type_name),
            ..
        }) = args.first()
        else {
            self.diags.push(
                Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    span,
                    format!("`{callee}` 的第一个参数必须是结构体名"),
                )
                .with_help("写成 `size_of(Point)`，不要写变量"),
            );
            return Ty::Error;
        };

        let Some(&id) = self.struct_ids.get(type_name) else {
            self.diags.push(
                Diagnostic::error(
                    codes::UNKNOWN_TYPE,
                    args[0].span,
                    format!("`{type_name}` 不是已声明的结构体"),
                )
                .with_help("类型名区分大小写"),
            );
            return Ty::Error;
        };

        if callee == "offset_of" {
            let Some(Expr {
                kind: ExprKind::Ident(field_name),
                ..
            }) = args.get(1)
            else {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        "`offset_of` 的第二个参数必须是字段名",
                    )
                    .with_help("写成 `offset_of(Point, y)`"),
                );
                return Ty::Error;
            };

            if let Some(info) = self.structs.get(&id).cloned() {
                if !info.fields.iter().any(|f| f.name == *field_name) {
                    let available: Vec<&str> =
                        info.fields.iter().map(|f| f.name.as_str()).collect();
                    self.diags.push(
                        Diagnostic::error(
                            codes::NO_SUCH_FIELD,
                            args[1].span,
                            format!(
                                "结构体 `{}` 没有字段 `{field_name}`，可用字段：{}",
                                info.name,
                                available.join("、")
                            ),
                        )
                        .with_help("字段名区分大小写"),
                    );
                    return Ty::Error;
                }
            }
        }

        Ty::concrete(TypeName::I64)
    }

    /// `p[i]`：等价于 `*(p + i)`。v0.3 只支持 `*i64` 的下标。
    fn check_index(&mut self, base: &Expr, index: &Expr, span: Span) -> Ty {
        let base_ty = self.check_expr(base, None);
        let index_ty = self.check_expr(index, None);

        if !is_error(index_ty) && !(index_ty.is_integer() || index_ty == Ty::IntLit) {
            self.diags.push(
                Diagnostic::error(
                    codes::BAD_PTR_ARITH,
                    span,
                    format!("下标必须是整数，这里是 {}", describe(index_ty)),
                )
                .with_help("`p[i]` 里的 i 是元素个数"),
            );
        }

        if is_error(base_ty) {
            return Ty::Error;
        }

        match base_ty {
            Ty::Pointer(TypeName::I64) => {
                if self.unsafe_depth == 0 {
                    self.diags.push(
                        Diagnostic::error(
                            codes::POINTER_NOT_SAFE,
                            span,
                            "下标访问必须在 `unsafe` 块内",
                        )
                        .with_help("包一层 `unsafe { ... }`"),
                    );
                }
                Ty::concrete(TypeName::I64)
            }
            other => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("不能对 {} 取下标（只支持 `*i64`）", describe(other)),
                    )
                    .with_help("先用 `as *i64` 转成整数指针"),
                );
                Ty::Error
            }
        }
    }

    /// `p.x`：只能对结构体取字段。
    /// `(*p).x = v`：通过结构体指针写字段。
    fn assign_struct_field_through(
        &mut self,
        pointer_expr: &Expr,
        name: &str,
        value: &Expr,
        span: Span,
    ) {
        let pointer_ty = self.check_expr(pointer_expr, None);
        if is_error(pointer_ty) {
            let _ = self.check_expr(value, None);
            return;
        }

        let Ty::StructPtr(id) = pointer_ty else {
            self.diags.push(
                Diagnostic::error(
                    codes::NOT_A_STRUCT,
                    span,
                    format!("不能对 {} 取字段", describe(pointer_ty)),
                )
                .with_help("先解引用一个 `*结构体` 指针"),
            );
            let _ = self.check_expr(value, None);
            return;
        };

        if self.unsafe_depth == 0 {
            self.diags.push(
                Diagnostic::error(
                    codes::POINTER_NOT_SAFE,
                    span,
                    "通过指针写字段必须在 `unsafe` 块内",
                )
                .with_help("包一层 `unsafe { ... }`"),
            );
        }

        let Some(info) = self.structs.get(&id).cloned() else {
            return;
        };
        let Some(field) = info.fields.iter().find(|f| f.name == *name) else {
            let available: Vec<&str> = info.fields.iter().map(|f| f.name.as_str()).collect();
            self.diags.push(
                Diagnostic::error(
                    codes::NO_SUCH_FIELD,
                    span,
                    format!(
                        "结构体 `{}` 没有字段 `{name}`，可用字段：{}",
                        info.name,
                        available.join("、")
                    ),
                )
                .with_help("字段名区分大小写"),
            );
            let _ = self.check_expr(value, None);
            return;
        };

        let field_ty = field.ty;
        let actual = self.check_expr(value, Some(field_ty));
        self.expect_type(actual, field_ty, value.span, "字段赋值");
    }

    fn check_field(&mut self, base: &Expr, name: &str, span: Span) -> Ty {
        let base_ty = self.check_expr(base, None);
        if is_error(base_ty) {
            return Ty::Error;
        }

        let Ty::Struct(id) = base_ty else {
            self.diags.push(
                Diagnostic::error(
                    codes::NOT_A_STRUCT,
                    span,
                    format!("不能对 {} 取字段", describe(base_ty)),
                )
                .with_help("左值必须是结构体"),
            );
            return Ty::Error;
        };

        let Some(info) = self.structs.get(&id) else {
            return Ty::Error;
        };

        match info.fields.iter().find(|field| field.name == name) {
            Some(field) => Ty::from_type(field.ty),
            None => {
                let available: Vec<&str> = info
                    .fields
                    .iter()
                    .map(|field| field.name.as_str())
                    .collect();
                self.diags.push(
                    Diagnostic::error(
                        codes::NO_SUCH_FIELD,
                        span,
                        format!(
                            "结构体 `{}` 没有字段 `{name}`，可用字段：{}",
                            info.name,
                            available.join("、")
                        ),
                    )
                    .with_help("字段名区分大小写"),
                );
                Ty::Error
            }
        }
    }

    /// `*p`：解引用。必须在 `unsafe` 内，且 v0.2 只支持 `*i64`。
    /// 赋值：目标是变量（要检查可变性）或指针解引用（要检查 unsafe）。
    fn check_assign(&mut self, target: &Place, op: AssignOp, value: &Expr, span: Span) {
        match target {
            Place::Var(name) => {
                let Some((target_ty, mutable, poisoned)) = self.lookup(name) else {
                    self.undefined(name, span);
                    let _ = self.check_expr(value, None);
                    return;
                };

                let actual = self.check_expr(value, if poisoned { None } else { Some(target_ty) });
                if !poisoned {
                    self.expect_type(actual, target_ty, value.span, "赋值");
                }

                if !mutable {
                    self.diags.push(
                        Diagnostic::error(codes::NOT_MUTABLE, span, format!("`{name}` 是不可变的"))
                            .with_help("声明的时候写成 `let mut`"),
                    );
                }

                // 复合赋值还要确认这个运算对该类型合法：`%=` 不能用在 f64 上
                if !poisoned {
                    if let Some(bin) = assign_to_binary(op) {
                        let _ = self.binary_result(
                            bin,
                            Ty::from_type(target_ty),
                            Ty::from_type(target_ty),
                            span,
                        );
                    }
                }
            }

            // `p.x = v`：结构体字段写入，要求变量本身可变
            Place::Field { base, name } => {
                // `(*p).x = v`：通过结构体指针写
                let mut unwrapped = base;
                while let ExprKind::Group(inner) = &unwrapped.kind {
                    unwrapped = inner;
                }
                if let ExprKind::Deref(pointer_expr) = &unwrapped.kind {
                    self.assign_struct_field_through(pointer_expr, name, value, span);
                    return;
                }

                let ExprKind::Ident(var) = &base.kind else {
                    self.diags.push(
                        Diagnostic::error(codes::NOT_A_STRUCT, span, "只能给结构体变量的字段赋值")
                            .with_help("先把结构体存进一个变量"),
                    );
                    return;
                };

                let Some((ty, mutable, poisoned)) = self.lookup(var) else {
                    self.undefined(var, span);
                    let _ = self.check_expr(value, None);
                    return;
                };

                let Type::Struct(id) = ty else {
                    self.diags.push(
                        Diagnostic::error(
                            codes::NOT_A_STRUCT,
                            span,
                            format!("`{var}` 不是结构体，不能取字段 `{name}`"),
                        )
                        .with_help("字段访问只对结构体有效"),
                    );
                    let _ = self.check_expr(value, None);
                    return;
                };

                let Some(info) = self.structs.get(&id).cloned() else {
                    return;
                };
                let Some(field) = info.fields.iter().find(|f| f.name == *name) else {
                    let available: Vec<&str> =
                        info.fields.iter().map(|f| f.name.as_str()).collect();
                    self.diags.push(
                        Diagnostic::error(
                            codes::NO_SUCH_FIELD,
                            span,
                            format!(
                                "结构体 `{}` 没有字段 `{name}`，可用字段：{}",
                                info.name,
                                available.join("、")
                            ),
                        )
                        .with_help("字段名区分大小写"),
                    );
                    let _ = self.check_expr(value, None);
                    return;
                };

                let field_ty = field.ty;
                let actual = self.check_expr(value, if poisoned { None } else { Some(field_ty) });
                if !poisoned {
                    self.expect_type(actual, field_ty, value.span, "字段赋值");
                }

                if !mutable {
                    self.diags.push(
                        Diagnostic::error(
                            codes::NOT_MUTABLE,
                            span,
                            format!("`{var}` 是不可变的，不能改它的字段"),
                        )
                        .with_help("声明的时候写成 `let mut`"),
                    );
                }
            }

            // `p[i] = v`：等价于 `*(p + i) = v`
            Place::Index { base, index } => {
                let base_ty = self.check_expr(base, None);
                let index_ty = self.check_expr(index, None);

                if !is_error(index_ty) && !(index_ty.is_integer() || index_ty == Ty::IntLit) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::BAD_PTR_ARITH,
                            span,
                            format!("下标必须是整数，这里是 {}", describe(index_ty)),
                        )
                        .with_help("`p[i] = v` 里的 i 是元素个数"),
                    );
                }

                let ok = matches!(base_ty, Ty::Pointer(TypeName::I64));
                if !ok && !is_error(base_ty) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            span,
                            format!("不能对 {} 取下标（只支持 `*i64`）", describe(base_ty)),
                        )
                        .with_help("先用 `as *i64` 转成整数指针"),
                    );
                }

                if self.unsafe_depth == 0 {
                    self.diags.push(
                        Diagnostic::error(
                            codes::POINTER_NOT_SAFE,
                            span,
                            "下标写入必须在 `unsafe` 块内",
                        )
                        .with_help("包一层 `unsafe { ... }`"),
                    );
                }

                let actual = self.check_expr(
                    value,
                    if ok {
                        Some(Type::Scalar(TypeName::I64))
                    } else {
                        None
                    },
                );
                if ok {
                    self.expect_type(actual, Type::Scalar(TypeName::I64), value.span, "下标写入");
                }
            }

            // `*p = v`：v0.2 只支持写 `*i64`
            Place::Deref(inner) => {
                let pointer_ty = self.check_expr(inner, None);

                if self.unsafe_depth == 0 {
                    self.diags.push(
                        Diagnostic::error(
                            codes::POINTER_NOT_SAFE,
                            span,
                            "通过指针写入必须在 `unsafe` 块内",
                        )
                        .with_help("包一层 `unsafe { ... }`"),
                    );
                }

                let ok = match pointer_ty {
                    Ty::Pointer(TypeName::I64) => true,
                    Ty::Pointer(TypeName::Void) => {
                        self.diags.push(
                            Diagnostic::error(codes::VOID_DEREF, span, "不能给 `*void` 写值")
                                .with_help("先转成具体类型的指针"),
                        );
                        false
                    }
                    Ty::Pointer(other) => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                span,
                                format!("目前只支持写 `*i64`，这里是 `*{}`", other.as_str()),
                            )
                            .with_help("`*u8` 等指针的写入留到后续版本"),
                        );
                        false
                    }
                    Ty::Null => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::NULL_CONTEXT,
                                span,
                                "`null` 没有类型，不能作为写入目标",
                            )
                            .with_help("先赋给一个带类型标注的指针变量"),
                        );
                        false
                    }
                    other => {
                        if !is_error(other) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    span,
                                    format!("不能对 {} 写入：它不是指针", describe(other)),
                                )
                                .with_help("`*p = v` 里的 p 必须是指针"),
                            );
                        }
                        false
                    }
                };

                let actual = self.check_expr(
                    value,
                    if ok {
                        Some(Type::Scalar(TypeName::I64))
                    } else {
                        None
                    },
                );
                if ok {
                    self.expect_type(actual, Type::Scalar(TypeName::I64), value.span, "写入");
                    if let Some(bin) = assign_to_binary(op) {
                        let _ = self.binary_result(
                            bin,
                            Ty::concrete(TypeName::I64),
                            Ty::concrete(TypeName::I64),
                            span,
                        );
                    }
                }
            }
        }
    }

    fn check_deref(&mut self, inner: &Expr, span: Span) -> Ty {
        let ty = self.check_expr(inner, None);
        if is_error(ty) {
            return Ty::Error;
        }

        match ty {
            Ty::Pointer(TypeName::Void) => {
                self.diags.push(
                    Diagnostic::error(codes::VOID_DEREF, span, "不能解引用 `*void`")
                        .with_help("先把 `*void` 转成具体类型的指针"),
                );
                Ty::Error
            }
            Ty::StructPtr(id) => {
                if self.unsafe_depth == 0 {
                    self.diags.push(
                        Diagnostic::error(
                            codes::POINTER_NOT_SAFE,
                            span,
                            "解引用必须在 `unsafe` 块内",
                        )
                        .with_help("包一层 `unsafe { ... }`，明确表示这块由你负责"),
                    );
                }
                Ty::Struct(id)
            }
            Ty::Pointer(TypeName::I64) => {
                if self.unsafe_depth == 0 {
                    self.diags.push(
                        Diagnostic::error(
                            codes::POINTER_NOT_SAFE,
                            span,
                            "解引用必须在 `unsafe` 块内",
                        )
                        .with_help("包一层 `unsafe { ... }`，明确表示这块由你负责"),
                    );
                }
                Ty::concrete(TypeName::I64)
            }
            // 任何标量指针都能解引用，结果是对应标量类型
            Ty::Pointer(scalar) => {
                if self.unsafe_depth == 0 {
                    self.diags.push(
                        Diagnostic::error(
                            codes::POINTER_NOT_SAFE,
                            span,
                            "解引用必须在 `unsafe` 块内",
                        )
                        .with_help("包一层 `unsafe { ... }`，明确表示这块由你负责"),
                    );
                }
                Ty::concrete(scalar)
            }
            Ty::Null => {
                self.diags.push(
                    Diagnostic::error(
                        codes::NULL_CONTEXT,
                        span,
                        "`null` 本身没有类型，解引用前要先确定指针类型",
                    )
                    .with_help("先赋给一个带类型标注的变量"),
                );
                Ty::Error
            }
            other => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        format!("不能解引用 {}：它不是指针", describe(other)),
                    )
                    .with_help("`*` 只能用在指针上；取地址用 `&x`"),
                );
                Ty::Error
            }
        }
    }

    fn check_call(&mut self, callee: &str, args: &[Expr], span: Span) -> Ty {
        // 内置类型查询：`size_of(Point)` / `offset_of(Point, y)`
        if callee == "size_of" || callee == "offset_of" {
            return self.check_type_query(callee, args, span);
        }

        // 结构体构造：`Point(1, 2)`，按位置对应字段
        if let Some(&id) = self.struct_ids.get(callee) {
            let Some(info) = self.structs.get(&id).cloned() else {
                return Ty::Error;
            };

            if args.len() != info.fields.len() {
                self.diags.push(
                    Diagnostic::error(
                        codes::STRUCT_ARITY,
                        span,
                        format!(
                            "`{}` 需要 {} 个字段，这里给了 {} 个",
                            info.name,
                            info.fields.len(),
                            args.len()
                        ),
                    )
                    .with_help("构造时按字段声明顺序传参"),
                );
            }

            for (index, arg) in args.iter().enumerate() {
                match info.fields.get(index) {
                    Some(field) => {
                        let actual = self.check_expr(arg, Some(field.ty));
                        self.expect_type(
                            actual,
                            field.ty,
                            arg.span,
                            &format!("`{}` 的第 {} 个字段", info.name, index + 1),
                        );
                    }
                    None => {
                        let _ = self.check_expr(arg, None);
                    }
                }
            }

            return Ty::Struct(id);
        }

        let Some(sig) = self.fns.get(callee).cloned() else {
            self.diags.push(
                Diagnostic::error(codes::UNDEFINED, span, format!("未定义的函数 `{callee}`"))
                    .with_help("先用 `fn` 定义它，或者检查拼写"),
            );
            for arg in args {
                let _ = self.check_expr(arg, None);
            }
            return Ty::Error;
        };

        self.add_call(callee);

        if sig.params.len() != args.len() {
            self.diags.push(
                Diagnostic::error(
                    codes::ARITY,
                    span,
                    format!(
                        "函数 `{callee}` 需要 {} 个实参，却给了 {} 个",
                        sig.params.len(),
                        args.len()
                    ),
                )
                .with_help("裸调用会吃满一行；实参多的时候用 `f(a, b)` 更稳"),
            );
            for arg in args {
                let _ = self.check_expr(arg, None);
            }
            return Ty::Error;
        }

        let mut all_ok = true;
        for (index, (arg, param)) in args.iter().zip(&sig.params).enumerate() {
            let actual = self.check_expr(arg, Some(param.ty));
            let what = format!("`{callee}` 的第 {} 个实参", index + 1);
            if !self.expect_type(actual, param.ty, arg.span, &what) {
                all_ok = false;
            }
        }

        // 实参出错就返回 Error，别让调用点再报一次「void 不能存进变量」
        if !all_ok {
            return Ty::Error;
        }

        match sig.ret {
            Some(ret) => Ty::from_type(ret),
            None => Ty::concrete(TypeName::Void),
        }
    }

    /// 要求一个表达式是 `bool`（`if` / `while` 的条件）。
    fn require_bool(&mut self, expr: &Expr, what: &str) {
        let ty = self.check_expr(expr, Some(Type::Scalar(TypeName::Bool)));
        if is_error(ty) || ty == Ty::concrete(TypeName::Bool) {
            return;
        }
        self.diags.push(
            Diagnostic::error(
                codes::TYPE_MISMATCH,
                expr.span,
                format!("{what}必须是 bool，却得到 {}", describe(ty)),
            )
            .with_help("Man 不做隐式真值转换：`if 1 {{` 是错的，要写 `if x != 0 {{`"),
        );
    }

    /// 检查 `actual` 能不能当作 `expected`（字面量可以落位到更具体的整型/浮点型）。
    fn expect_type(&mut self, actual: Ty, expected: Type, span: Span, what: &str) -> bool {
        if is_error(actual) {
            return true;
        }

        let ok = match actual {
            Ty::IntLit => matches!(expected, Type::Scalar(t) if is_integer(t)),
            Ty::FloatLit => matches!(expected, Type::Scalar(t) if is_float(t)),
            Ty::Null => matches!(expected, Type::Ptr(_)),
            Ty::Concrete(t) => expected == Type::Scalar(t),
            Ty::Pointer(t) => expected == Type::Ptr(t),
            Ty::Struct(id) => expected == Type::Struct(id),
            Ty::StructPtr(id) => expected == Type::PtrStruct(id),
            Ty::Error => true,
        };

        if !ok {
            self.diags.push(
                Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    span,
                    format!("{what}需要 {}，却得到 {}", expected, describe(actual)),
                )
                .with_help("Man 不做隐式类型转换，需要的话用 `as` 显式转换"),
            );
        }
        ok
    }

    fn check_interp(&mut self, parts: &[StrPart], span: Span) {
        for part in parts {
            let StrPart::Interp(name) = part else {
                continue;
            };
            if self.lookup(name).is_none() {
                self.diags.push(
                    Diagnostic::error(
                        codes::INTERP_UNDEFINED,
                        span,
                        format!("字符串插值引用了未定义的变量 `{name}`"),
                    )
                    .with_help("先把变量 `let` 出来，或者检查拼写"),
                );
            }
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

    /// 查变量：返回 `(类型, 是否可变, 是否已被污染)`。
    fn lookup(&self, name: &str) -> Option<(Type, bool, bool)> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).map(|v| (v.ty, v.mutable, v.poisoned)))
    }

    fn declare(&mut self, name: &str, mutable: bool, ty: Type, span: Span) {
        self.declare_poisoned(name, mutable, ty, false, span);
    }

    fn declare_poisoned(
        &mut self,
        name: &str,
        mutable: bool,
        ty: Type,
        poisoned: bool,
        span: Span,
    ) {
        let already = self
            .scopes
            .last()
            .is_some_and(|scope| scope.contains_key(name));

        if already {
            self.diags.push(
                Diagnostic::error(
                    codes::DUPLICATE_DEF,
                    span,
                    format!("同一个作用域里重复定义 `{name}`"),
                )
                .with_help("换个名字，或者用 `{ }` 开一个新作用域来遮蔽"),
            );
            return;
        }

        // `map` 把可变借用的作用域限制在这一行内，后面才能改别的字段
        let slot_taken = self.scopes.last_mut().map(|scope| {
            scope.insert(
                name.to_string(),
                VarInfo {
                    ty,
                    mutable,
                    poisoned,
                },
            )
        });

        if slot_taken.is_some() {
            self.add_frame(mem::size_of(ty, &self.layouts));
        }
    }

    /// 记一笔栈帧占用：函数内累加到当前函数，顶层累加到隐式 main。
    fn add_frame(&mut self, bytes: u64) {
        if self.current_fn.is_some() {
            self.current_frame += bytes;
        } else {
            self.top_frame += bytes;
        }
    }

    /// 记一条调用边。
    fn add_call(&mut self, callee: &str) {
        if self.current_fn.is_some() {
            self.current_calls.push(callee.to_string());
        } else {
            self.top_calls.push(callee.to_string());
        }
    }

    fn undefined(&mut self, name: &str, span: Span) {
        self.diags.push(
            Diagnostic::error(codes::UNDEFINED, span, format!("未定义的标识符 `{name}`"))
                .with_help("Man 不做隐式声明：变量要先 `let`，函数要先 `fn`"),
        );
    }
}

/// 这个块是否「必然返回」（用来检测 E0106）。
///
/// 刻意保守：只要有一条语句必然返回，整个块就必然返回；
/// `if` 必须两个分支都必然返回才算。宁可漏报，也不误报——
/// 误报会让用户被迫写不可达的 `return`。
fn block_always_returns(stmts: &[Stmt]) -> bool {
    stmts.iter().any(stmt_always_returns)
}

fn stmt_always_returns(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Return(_) => true,
        StmtKind::Block(block) => block_always_returns(&block.stmts),
        // `unsafe { ... }` / `volatile { ... }` 和普通块一样参与
        // "总能返回"的判断，否则整个函数体包在里面就会误报 E0106
        StmtKind::Unsafe(block) => block_always_returns(&block.stmts),
        StmtKind::Volatile(block) => block_always_returns(&block.stmts),
        StmtKind::If {
            then,
            else_branch: Some(branch),
            ..
        } => block_always_returns(&then.stmts) && stmt_always_returns(branch),
        _ => false,
    }
}

fn assign_to_binary(op: AssignOp) -> Option<BinaryOp> {
    Some(match op {
        AssignOp::Set => return None,
        AssignOp::Add => BinaryOp::Add,
        AssignOp::Sub => BinaryOp::Sub,
        AssignOp::Mul => BinaryOp::Mul,
        AssignOp::Div => BinaryOp::Div,
        AssignOp::Rem => BinaryOp::Rem,
    })
}
