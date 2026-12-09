//! Man → LLVM IR（文本形态，交给 clang 生成机器码）。
//!
//! 为什么产出文本而不是调 LLVM-C：见 `docs/arch/architecture-v0.1.md`。
//! 一句话——**同一个 LLVM，只是走文本接口**：依赖为零、`--emit=ir` 白送、IR 可读。
//!
//! 当前支持：
//! - `fn` 定义与调用、递归与前向引用（参数 / 返回值只支持 `i64`，`main` 另有 `i32`）
//! - `let` / `let mut`、整数算术与位运算、复合赋值
//! - `if` / `else if` / `else`、`while`、`for i in a..b`、`break` / `continue`
//! - 比较运算与 `&&` / `||` / `!`（产出 `i1`）
//! - `print` 字符串（含 `@` 插值）与整数
//!
//! **有意的取舍**：
//! 1. 所有 `alloca` 提到 `entry` 顶部；否则循环体里的 `let` 会每轮长一段栈。
//! 2. 每个基本块有且只有一条终结指令；发出终结指令后同块不再生成语句。
//! 3. `&&` / `||` **不短路**（用 `and i1` / `or i1`）。v0.1 的表达式没有副作用，
//!    所以语义等价；等有了副作用再改成短路求值的基本块。
//! 4. 参数落栈槽（clang -O0 的做法），将来交给 LLVM 的 mem2reg 提升回 SSA。
//! 5. **整数运算默认做检查**：溢出、除零、移位越界都会打印一行错误并 `abort()`。
//!    静默回绕与这门语言「内存预算严格」的承诺冲突；以后加 `--release` 再给绕过的口子。

use std::collections::HashMap;
use std::fmt::Write as _;

use man_frontend::{
    codes, AssignOp, BinaryOp, Block, Diagnostic, Expr, ExprKind, FnDecl, Item, Param, Place,
    Program, Span, Stmt, StmtKind, StrPart, Type, TypeName, UnaryOp,
};

#[cfg(windows)]
pub const HOST_TRIPLE: &str = "x86_64-pc-windows-msvc";
#[cfg(not(windows))]
pub const HOST_TRIPLE: &str = "x86_64-unknown-linux-gnu";

/// 把程序编译成一份 LLVM IR 文本。失败时返回诊断（每个都带 span）。
pub fn generate(program: &Program, module_name: &str) -> Result<String, Vec<Diagnostic>> {
    let mut gen = Gen::default();

    // 结构体先登记：函数体里要用到它们
    for item in &program.items {
        if let Item::Struct(decl) = item {
            gen.structs.insert(
                decl.id,
                StructLayout {
                    name: decl.name.clone(),
                    fields: decl
                        .fields
                        .iter()
                        .map(|field| (field.name.clone(), field.ty))
                        .collect(),
                },
            );
            gen.struct_names.insert(decl.name.clone(), decl.id);
        }
    }

    gen.emit_program(program);

    if !gen.diags.is_empty() {
        return Err(gen.diags);
    }

    if gen.needs_puts {
        gen.externals.push("declare i32 @puts(ptr)".to_string());
    }
    if gen.needs_printf {
        gen.externals
            .push("declare i32 @printf(ptr, ...)".to_string());
    }
    if gen.needs_exit {
        gen.externals.push("declare i32 @fflush(ptr)".to_string());
        gen.externals.push("declare void @exit(i32)".to_string());
    }

    let mut out = String::new();
    let _ = writeln!(out, "; ModuleID = '{}'", module_name.replace('\\', "/"));
    let _ = writeln!(
        out,
        "source_filename = \"{}\"",
        module_name.replace('\\', "\\\\")
    );
    let _ = writeln!(out, "target triple = \"{}\"", HOST_TRIPLE);
    out.push('\n');

    for layout in gen.structs.values() {
        let _ = writeln!(out, "{} = type {}", layout.ir_name(), layout.body());
    }
    if !gen.structs.is_empty() {
        out.push('\n');
    }

    for global in &gen.globals {
        let _ = writeln!(out, "{global}");
    }
    if !gen.globals.is_empty() {
        out.push('\n');
    }

    for external in &gen.externals {
        let _ = writeln!(out, "{external}");
    }
    for declared in &gen.declares {
        let _ = writeln!(out, "{declared}");
    }
    if !gen.externals.is_empty() || !gen.declares.is_empty() {
        out.push('\n');
    }

    for function in &gen.functions {
        out.push_str(function);
        out.push('\n');
    }

    Ok(out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    I64,
    Str,
    /// 指针值（LLVM 里是 `ptr`）
    Ptr,
    /// 结构体聚合值
    Struct,
    Other,
}

/// 一个结构体的代码生成信息。
#[derive(Clone)]
struct StructLayout {
    name: String,
    fields: Vec<(String, Type)>,
}

impl StructLayout {
    fn ir_name(&self) -> String {
        format!("%{}", self.name)
    }

    /// `{ i64, i64 }`：字段按声明顺序，布局规则交给 LLVM（与 C 一致）。
    fn body(&self) -> String {
        if self.fields.is_empty() {
            return "{ }".to_string();
        }
        let parts: Vec<&'static str> = self.fields.iter().map(|(_, ty)| llvm_type(*ty)).collect();
        format!("{{ {} }}", parts.join(", "))
    }
}

fn llvm_type(ty: Type) -> &'static str {
    match ty {
        Type::Scalar(name) => llvm_scalar(name),
        Type::Ptr(_) | Type::PtrStruct(_) => "ptr",
        // 结构体字段暂时只支持标量
        Type::Struct(_) => "ptr",
    }
}

#[derive(Clone)]
struct Slot {
    name: String,
    kind: Kind,
    /// 若这是指针，它指向的 LLVM 元素类型（GEP 步长用）
    pointee: &'static str,
    /// 若这是结构体，它的编号
    struct_id: Option<u32>,
    /// 若这是指向结构体的指针，指向那个结构体
    pointee_struct: Option<u32>,
    /// 若这是标量变量，它的类型（决定有符号/无符号指令）
    scalar: TypeName,
    /// 若这是标量指针，它指向的类型
    pointee_scalar: TypeName,
}

#[derive(Clone)]
struct FnInfo {
    ret: Option<Type>,
    /// 形参类型：调用点按它决定要不要 trunc
    params: Vec<Type>,
}

#[derive(Clone, Copy, Default)]
enum RetKind {
    #[default]
    Void,
    I32,
    I64,
    Bool,
    /// 返回结构体（带编号）
    Struct(u32),
    /// 返回窄标量（u8/u32 等）
    Narrow(TypeName),
}

#[derive(Default)]
struct Gen {
    globals: Vec<String>,
    interned: HashMap<String, String>,
    /// 外部函数声明（puts / printf / abort）
    externals: Vec<String>,
    /// 用到的 LLVM intrinsic 声明
    declares: Vec<String>,
    functions: Vec<String>,
    fns: HashMap<String, FnInfo>,
    structs: HashMap<u32, StructLayout>,
    struct_names: HashMap<String, u32>,

    // ---- 当前函数 ----
    allocas: Vec<String>,
    blocks: Vec<(String, Vec<String>)>,
    cur_label: String,
    cur_lines: Vec<String>,
    /// (continue 目标, break 目标)
    loops: Vec<(String, String)>,
    scopes: Vec<HashMap<String, Slot>>,

    diags: Vec<Diagnostic>,
    next_reg: usize,
    next_str: usize,
    next_slot: usize,
    next_block: usize,
    terminated: bool,
    ret_kind: RetKind,
    /// `volatile` 块嵌套深度；> 0 时指针读写加 volatile 标记
    volatile_depth: usize,
    needs_puts: bool,
    needs_printf: bool,
    needs_exit: bool,
}

impl Gen {
    // ------------------------------------------------------------------
    // 程序
    // ------------------------------------------------------------------

    fn emit_program(&mut self, program: &Program) {
        for item in &program.items {
            let Item::Fn(decl) = item else { continue };
            if self.check_signature(decl) {
                self.fns.insert(
                    decl.name.clone(),
                    FnInfo {
                        ret: decl.ret,
                        params: decl.params.iter().map(|p| p.ty).collect(),
                    },
                );
            }
        }

        // 文本 IR 的解析器自己处理前向引用，所以不发 declare：
        // 同一个函数既 declare 又 define 会报 invalid redefinition。
        for item in &program.items {
            if let Item::Fn(decl) = item {
                if self.fns.contains_key(&decl.name) {
                    self.emit_fn(decl);
                }
            }
        }

        if !self.fns.contains_key("main") {
            let stmts: Vec<&Stmt> = program
                .items
                .iter()
                .filter_map(|item| match item {
                    Item::Stmt(stmt) => Some(stmt),
                    _ => None,
                })
                .collect();

            self.emit_function("main", &[], Some(Type::Scalar(TypeName::I32)), &stmts);
        }
    }

    fn check_signature(&mut self, decl: &FnDecl) -> bool {
        let mut ok = true;

        for param in &decl.params {
            // 目前支持 i64 与指针参数
            // 标量参数不限宽度：入口 widen 到 i64，调用点按形参 trunc
            let supported = matches!(
                param.ty,
                Type::Scalar(_) | Type::Ptr(_) | Type::PtrStruct(_) | Type::Struct(_)
            );
            if !supported {
                self.unsupported(
                    param.span,
                    &format!(
                        "函数参数目前只支持 i64 与指针，`{}` 是 {}",
                        param.name, param.ty
                    ),
                );
                ok = false;
            }
        }

        match decl.ret {
            // 任意标量都能返回：窄的按形参/返回类型 trunc
            None | Some(Type::Scalar(_)) => {}
            Some(Type::Struct(_)) => {}
            Some(Type::Ptr(_)) | Some(Type::PtrStruct(_)) => {
                self.unsupported(decl.span, "函数返回指针的代码生成还没实现");
                ok = false;
            }
        }

        ok
    }

    // ------------------------------------------------------------------
    // 函数
    // ------------------------------------------------------------------

    fn emit_fn(&mut self, decl: &FnDecl) {
        let stmts: Vec<&Stmt> = decl.body.stmts.iter().collect();
        self.emit_function(&decl.name, &decl.params, decl.ret, &stmts);
    }

    fn emit_function(&mut self, name: &str, params: &[Param], ret: Option<Type>, stmts: &[&Stmt]) {
        self.allocas.clear();
        self.blocks.clear();
        self.cur_lines.clear();
        self.cur_label = "entry".to_string();
        self.loops.clear();
        self.scopes.clear();
        self.next_reg = 0;
        self.next_block = 0;
        self.terminated = false;
        self.ret_kind = match ret {
            None => RetKind::Void,
            Some(Type::Scalar(TypeName::I32)) => RetKind::I32,
            Some(Type::Scalar(TypeName::Bool)) => RetKind::Bool,
            Some(Type::Struct(id)) => RetKind::Struct(id),
            Some(Type::Scalar(t)) if t != TypeName::I64 => RetKind::Narrow(t),
            Some(_) => RetKind::I64,
        };

        self.push_scope();

        let param_text: Vec<String> = params
            .iter()
            .map(|param| {
                let slot = self.new_slot(&param.name);
                if let Type::Struct(id) = param.ty {
                    let Some(layout) = self.structs.get(&id).cloned() else {
                        self.unsupported(param.span, "结构体没有登记");
                        return "i64 0".to_string();
                    };
                    let ir = layout.ir_name();
                    self.allocas.push(format!("  %{slot} = alloca {ir}"));
                    self.push_line(format!("  store {ir} %{}.arg, ptr %{slot}", param.name));
                    self.define(&param.name, slot, Kind::Struct);
                    self.set_struct_id(&param.name, id);
                    return format!("{ir} %{}.arg", param.name);
                }
                if matches!(param.ty, Type::Ptr(_) | Type::PtrStruct(_)) {
                    self.allocas.push(format!("  %{slot} = alloca ptr"));
                    self.push_line(format!("  store ptr %{}.arg, ptr %{slot}", param.name));
                    self.define(&param.name, slot, Kind::Ptr);
                    match param.ty {
                        Type::Ptr(t) => {
                            let pointee = llvm_scalar(t);
                            self.set_pointee(&param.name, pointee);
                            self.set_pointee_scalar(&param.name, t);
                        }
                        // 结构体指针参数也要记住指向哪个结构体，
                        // 否则函数体里 `(*p).f` 会报"无法确定指向哪个结构体"
                        Type::PtrStruct(id) => self.set_pointee_struct(&param.name, id),
                        _ => {}
                    }
                    format!("ptr %{}.arg", param.name)
                } else if let Type::Scalar(scalar) = param.ty {
                    let wide = llvm_scalar(scalar);
                    self.allocas.push(format!("  %{slot} = alloca i64"));
                    if wide == "i64" {
                        self.push_line(format!("  store i64 %{}.arg, ptr %{slot}", param.name));
                    } else {
                        // 入口先扩展到 i64：我们的值模型只有 i64
                        let widened = self.reg();
                        let op = if matches!(scalar, TypeName::I8 | TypeName::I16 | TypeName::I32) {
                            "sext"
                        } else {
                            "zext"
                        };
                        self.push_line(format!(
                            "  %{widened} = {op} {wide} %{}.arg to i64",
                            param.name
                        ));
                        self.push_line(format!("  store i64 %{widened}, ptr %{slot}"));
                    }
                    self.define(&param.name, slot, Kind::I64);
                    self.set_scalar(&param.name, scalar);
                    format!("{wide} %{}.arg", param.name)
                } else {
                    self.allocas.push(format!("  %{slot} = alloca i64"));
                    self.push_line(format!("  store i64 0, ptr %{slot}"));
                    self.define(&param.name, slot, Kind::I64);
                    "i64 0".to_string()
                }
            })
            .collect();

        for stmt in stmts {
            if self.terminated {
                break;
            }
            self.emit_stmt(stmt);
        }

        if !self.terminated {
            self.push_default_ret();
        }

        self.finish_block();

        let mut text = format!(
            "define {} @{name}({}) {{\n",
            self.llvm_ret_text(ret),
            param_text.join(", ")
        );
        for (label, lines) in &self.blocks {
            let _ = writeln!(text, "{label}:");
            if label == "entry" {
                for alloca in &self.allocas {
                    let _ = writeln!(text, "{alloca}");
                }
            }
            for line in lines {
                let _ = writeln!(text, "{line}");
            }
        }
        text.push_str("}\n");
        self.functions.push(text);

        self.pop_scope();
    }

    fn push_default_ret(&mut self) {
        let line = match self.ret_kind {
            RetKind::Void => "  ret void".to_string(),
            RetKind::I32 => "  ret i32 0".to_string(),
            RetKind::I64 => "  ret i64 0".to_string(),
            RetKind::Bool => "  ret i1 false".to_string(),
            RetKind::Narrow(t) => format!("  ret {} 0", llvm_scalar(t)),
            RetKind::Struct(id) => {
                let ir = self
                    .structs
                    .get(&id)
                    .map(|l| l.ir_name())
                    .unwrap_or("%P".into());
                format!("  ret {ir} zeroinitializer")
            }
        };
        self.push_line(line);
        self.terminated = true;
    }

    // ------------------------------------------------------------------
    // 语句
    // ------------------------------------------------------------------

    fn emit_stmt(&mut self, stmt: &Stmt) {
        if self.terminated {
            return;
        }

        match &stmt.kind {
            StmtKind::Let { name, ty, init, .. } => self.emit_let(stmt.span, name, ty, init),
            StmtKind::Assign { target, op, value } => {
                self.emit_assign(stmt.span, target, *op, value)
            }
            StmtKind::Print(expr) => self.emit_print(expr, stmt.span),
            StmtKind::Return(value) => self.emit_return(value),
            StmtKind::If {
                cond,
                then,
                else_branch,
            } => self.emit_if(cond, then, else_branch.as_deref()),
            StmtKind::While { cond, body } => self.emit_while(cond, body),
            StmtKind::For {
                var,
                from,
                to,
                body,
            } => self.emit_for(var, from, to, body),
            StmtKind::Break => match self.loops.last().cloned() {
                Some((_, break_to)) => {
                    self.push_line(format!("  br label %{break_to}"));
                    self.terminated = true;
                }
                None => self.unsupported(stmt.span, "`break` 不在循环里"),
            },
            StmtKind::Continue => match self.loops.last().cloned() {
                Some((continue_to, _)) => {
                    self.push_line(format!("  br label %{continue_to}"));
                    self.terminated = true;
                }
                None => self.unsupported(stmt.span, "`continue` 不在循环里"),
            },
            // `poke(p, 7)`：发一个 void 调用，结果丢弃
            StmtKind::ExprStmt(expr) => {
                if let ExprKind::Call { callee, args, .. } = &expr.kind {
                    self.emit_call_void(callee, args, expr.span);
                }
            }

            // `volatile { }`：块内的指针访问要带 volatile 标记
            StmtKind::Volatile(block) => {
                self.volatile_depth += 1;
                self.push_scope();
                for inner in &block.stmts {
                    if self.terminated {
                        break;
                    }
                    self.emit_stmt(inner);
                }
                self.pop_scope();
                self.volatile_depth -= 1;
            }

            // `unsafe` 在代码生成上就是一个普通块：它不改变生成的指令，
            // 只影响语义层允许做什么
            StmtKind::Block(block) | StmtKind::Unsafe(block) => {
                self.push_scope();
                for inner in &block.stmts {
                    if self.terminated {
                        break;
                    }
                    self.emit_stmt(inner);
                }
                self.pop_scope();
            }
            StmtKind::Error => {}
        }
    }

    fn emit_return(&mut self, value: &Option<Expr>) {
        match (self.ret_kind, value) {
            (RetKind::Void, _) => {
                self.push_line("  ret void".to_string());
                self.terminated = true;
            }
            (RetKind::Narrow(t), Some(expr)) => {
                let Some(value) = self.emit_i64(expr) else {
                    return;
                };
                let narrow = llvm_scalar(t);
                let reg = self.reg();
                self.push_line(format!("  %{reg} = trunc i64 {value} to {narrow}"));
                self.push_line(format!("  ret {narrow} %{reg}"));
                self.terminated = true;
            }
            (RetKind::Struct(id), Some(expr)) => {
                let Some((value, _)) = self.emit_struct_value(expr) else {
                    return;
                };
                let ir = self
                    .structs
                    .get(&id)
                    .map(|l| l.ir_name())
                    .unwrap_or_else(|| "%P".to_string());
                self.push_line(format!("  ret {ir} {value}"));
                self.terminated = true;
            }
            (RetKind::Struct(_), None) => {
                self.push_default_ret();
            }
            (RetKind::Bool, Some(expr)) => {
                let Some(value) = self.emit_bool(expr) else {
                    return;
                };
                self.push_line(format!("  ret i1 {value}"));
                self.terminated = true;
            }
            (RetKind::Bool, None) => {
                self.push_line("  ret i1 false".to_string());
                self.terminated = true;
            }
            (kind, Some(expr)) => {
                let Some(value) = self.emit_i64(expr) else {
                    return;
                };
                let ty = if matches!(kind, RetKind::I32) {
                    "i32"
                } else {
                    "i64"
                };
                self.push_line(format!("  ret {ty} {value}"));
                self.terminated = true;
            }
            (kind, None) => {
                let ty = if matches!(kind, RetKind::I32) {
                    "i32"
                } else {
                    "i64"
                };
                self.push_line(format!("  ret {ty} 0"));
                self.terminated = true;
            }
        }
    }

    fn emit_if(&mut self, cond: &Expr, then: &Block, else_branch: Option<&Stmt>) {
        let Some(cond_value) = self.emit_bool(cond) else {
            return;
        };

        let id = self.next_block_id();
        let then_label = format!("if.then.{id}");
        let else_label = format!("if.else.{id}");
        let end_label = format!("if.end.{id}");

        let false_target = if else_branch.is_some() {
            else_label.clone()
        } else {
            end_label.clone()
        };

        self.push_line(format!(
            "  br i1 {cond_value}, label %{then_label}, label %{false_target}"
        ));
        self.terminated = true;

        self.start_block(then_label);
        self.push_scope();
        for stmt in &then.stmts {
            if self.terminated {
                break;
            }
            self.emit_stmt(stmt);
        }
        self.pop_scope();
        if !self.terminated {
            self.push_line(format!("  br label %{end_label}"));
            self.terminated = true;
        }

        if let Some(branch) = else_branch {
            self.start_block(else_label);
            self.emit_stmt(branch);
            if !self.terminated {
                self.push_line(format!("  br label %{end_label}"));
                self.terminated = true;
            }
        }

        self.start_block(end_label);
    }

    fn emit_while(&mut self, cond: &Expr, body: &Block) {
        let id = self.next_block_id();
        let loop_label = format!("while.loop.{id}");
        let body_label = format!("while.body.{id}");
        let end_label = format!("while.end.{id}");

        self.push_line(format!("  br label %{loop_label}"));
        self.terminated = true;

        self.start_block(loop_label.clone());
        let Some(cond_value) = self.emit_bool(cond) else {
            return;
        };
        self.push_line(format!(
            "  br i1 {cond_value}, label %{body_label}, label %{end_label}"
        ));
        self.terminated = true;

        self.start_block(body_label);
        self.push_scope();
        self.loops.push((loop_label.clone(), end_label.clone()));
        for stmt in &body.stmts {
            if self.terminated {
                break;
            }
            self.emit_stmt(stmt);
        }
        self.loops.pop();
        self.pop_scope();
        if !self.terminated {
            self.push_line(format!("  br label %{loop_label}"));
            self.terminated = true;
        }

        self.start_block(end_label);
    }

    fn emit_for(&mut self, var: &str, from: &Expr, to: &Expr, body: &Block) {
        let Some(start) = self.emit_i64(from) else {
            return;
        };
        let Some(limit) = self.emit_i64(to) else {
            return;
        };

        let slot = self.new_slot(var);
        self.allocas.push(format!("  %{slot} = alloca i64"));
        self.push_line(format!("  store i64 {start}, ptr %{slot}"));

        let id = self.next_block_id();
        let loop_label = format!("for.loop.{id}");
        let body_label = format!("for.body.{id}");
        let step_label = format!("for.step.{id}");
        let end_label = format!("for.end.{id}");

        self.push_line(format!("  br label %{loop_label}"));
        self.terminated = true;

        self.start_block(loop_label.clone());
        let current = self.reg();
        self.push_line(format!("  %{current} = load i64, ptr %{slot}"));
        let cmp = self.reg();
        self.push_line(format!("  %{cmp} = icmp slt i64 %{current}, {limit}"));
        self.push_line(format!(
            "  br i1 %{cmp}, label %{body_label}, label %{end_label}"
        ));
        self.terminated = true;

        self.start_block(body_label);
        self.push_scope();
        self.define(var, slot.clone(), Kind::I64);
        self.loops.push((step_label.clone(), end_label.clone()));
        for stmt in &body.stmts {
            if self.terminated {
                break;
            }
            self.emit_stmt(stmt);
        }
        self.loops.pop();
        self.pop_scope();
        if !self.terminated {
            self.push_line(format!("  br label %{step_label}"));
            self.terminated = true;
        }

        self.start_block(step_label);
        let current = self.reg();
        self.push_line(format!("  %{current} = load i64, ptr %{slot}"));
        let next = self.reg();
        self.push_line(format!("  %{next} = add i64 %{current}, 1"));
        self.push_line(format!("  store i64 %{next}, ptr %{slot}"));
        self.push_line(format!("  br label %{loop_label}"));
        self.terminated = true;

        self.start_block(end_label);
    }

    // ------------------------------------------------------------------
    // 变量
    // ------------------------------------------------------------------

    fn emit_let(&mut self, span: Span, name: &str, ty: &Option<Type>, init: &Expr) {
        // 结构体：整体分配、整体存
        let struct_id = match ty {
            Some(Type::Struct(id)) => Some(*id),
            _ => self.infer_struct_id(init),
        };
        if let Some(id) = struct_id {
            let Some(layout) = self.structs.get(&id).cloned() else {
                self.unsupported(span, "结构体没有登记");
                return;
            };
            let Some((value, _)) = self.emit_struct_value(init) else {
                return;
            };
            let ir = layout.ir_name();
            let slot = self.new_slot(name);
            self.allocas.push(format!("  %{slot} = alloca {ir}"));
            self.push_line(format!("  store {ir} {value}, ptr %{slot}"));
            self.define(name, slot, Kind::Struct);
            self.set_struct_id(name, id);
            return;
        }

        let mut pointee = None;
        let mut pointee_struct = None;
        let mut pointee_scalar = None;
        let kind = match ty {
            Some(Type::Scalar(TypeName::I64)) => Kind::I64,
            Some(Type::Scalar(TypeName::Str)) => Kind::Str,
            Some(Type::Ptr(_)) => Kind::Ptr,
            Some(other) => {
                self.unsupported(
                    span,
                    &format!("目前只支持 i64 / str 变量，`{name}` 声明成了 {}", other),
                );
                return;
            }
            None => match self.infer_kind(init) {
                Kind::I64 => Kind::I64,
                Kind::Str => Kind::Str,
                Kind::Ptr => Kind::Ptr,
                _ => {
                    self.unsupported(span, "这个变量的类型目前还不支持（只支持 i64 / str）");
                    return;
                }
            },
        };

        let slot = self.new_slot(name);

        match kind {
            Kind::Ptr => {
                let Some(value) = self.emit_ptr(init) else {
                    return;
                };
                self.allocas.push(format!("  %{slot} = alloca ptr"));
                self.push_line(format!("  store ptr {value}, ptr %{slot}"));
                // 指向类型要等 define 之后才能记（槽位还不存在）
                pointee = Some(match ty {
                    Some(Type::Ptr(t)) => llvm_scalar(*t),
                    Some(Type::PtrStruct(_)) => "ptr",
                    _ => self.infer_pointee(init),
                });
                pointee_scalar = match ty {
                    Some(Type::Ptr(t)) => Some(*t),
                    _ => self.infer_pointee_scalar_expr(init),
                };
                if let Some(Type::PtrStruct(id)) = ty {
                    pointee_struct = Some(*id);
                } else {
                    pointee_struct = self.infer_pointee_struct(init);
                }
            }
            Kind::I64 => {
                let Some(value) = self.emit_i64(init) else {
                    return;
                };
                self.allocas.push(format!("  %{slot} = alloca i64"));
                self.push_line(format!("  store i64 {value}, ptr %{slot}"));
            }
            Kind::Str => {
                let Some(pointer) = self.emit_str(init) else {
                    return;
                };
                self.allocas.push(format!("  %{slot} = alloca ptr"));
                self.push_line(format!("  store ptr {pointer}, ptr %{slot}"));
            }
            Kind::Struct | Kind::Other => return,
        }

        self.define(name, slot, kind);
        if let Some(Type::Scalar(scalar)) = ty {
            self.set_scalar(name, *scalar);
        }
        if let Some(pointee) = pointee {
            self.set_pointee(name, pointee);
        }
        if let Some(id) = pointee_struct {
            self.set_pointee_struct(name, id);
        }
        if let Some(t) = pointee_scalar {
            self.set_pointee_scalar(name, t);
        }
    }

    /// 指针表达式 → `ptr` 操作数（v0.2：取地址，或读指针变量）。
    fn emit_ptr(&mut self, expr: &Expr) -> Option<String> {
        match &expr.kind {
            ExprKind::AddrOf(name) => {
                let Some(slot) = self.lookup(name).cloned() else {
                    self.unsupported(expr.span, &format!("找不到变量 `{name}` 的存储位置"));
                    return None;
                };
                Some(format!("%{}", slot.name))
            }
            ExprKind::Ident(name) => {
                let Some(slot) = self.lookup(name).cloned() else {
                    self.unsupported(expr.span, &format!("找不到变量 `{name}` 的存储位置"));
                    return None;
                };
                if slot.kind != Kind::Ptr {
                    self.unsupported(expr.span, &format!("`{name}` 不是指针"));
                    return None;
                }
                let reg = self.reg();
                self.push_line(format!("  %{reg} = load ptr, ptr %{}", slot.name));
                Some(format!("%{reg}"))
            }
            ExprKind::Group(inner) => self.emit_ptr(inner),

            // `p + n` / `p - n`：按元素大小缩放。
            //
            // **绝不能用 `getelementptr inbounds`**：inbounds 声明结果仍落在同一个
            // 已分配对象内，而 MMIO 地址不属于任何对象，用了就是未定义行为。
            ExprKind::Binary { op, lhs, rhs } => {
                if !matches!(op, BinaryOp::Add | BinaryOp::Sub) {
                    self.unsupported(expr.span, "指针只支持 `+` 和 `-`");
                    return None;
                }

                let base = self.emit_ptr(lhs)?;
                let count = self.emit_i64(rhs)?;

                let index = if *op == BinaryOp::Sub {
                    // 下标取负：GEP 的索引本来就是模 2^64 的
                    let neg = self.reg();
                    self.push_line(format!("  %{neg} = sub i64 0, {count}"));
                    format!("%{neg}")
                } else {
                    count
                };

                let element = self.infer_pointee(lhs);
                let reg = self.reg();
                self.push_line(format!(
                    "  %{reg} = getelementptr {element}, ptr {base}, i64 {index}"
                ));
                Some(format!("%{reg}"))
            }

            // LLVM 的空指针常量就是 `null`
            ExprKind::Null => Some("null".to_string()),

            // `n as *T`：整数 → 指针；`*T as *U`：指针重解释（不产生指令）
            ExprKind::Cast { operand, ty } if ty.is_pointer() => match self.infer_kind(operand) {
                Kind::Ptr => self.emit_ptr(operand),
                Kind::I64 => {
                    let value = self.emit_i64(operand)?;
                    let reg = self.reg();
                    self.push_line(format!("  %{reg} = inttoptr i64 {value} to ptr"));
                    Some(format!("%{reg}"))
                }
                _ => {
                    self.unsupported(operand.span, "只有整数或指针能转成指针");
                    None
                }
            },

            _ => {
                self.unsupported(expr.span, "这个表达式还不是指针");
                None
            }
        }
    }

    fn emit_assign(&mut self, span: Span, target: &Place, op: AssignOp, value: &Expr) {
        match target {
            Place::Var(name) => self.emit_assign_var(span, name, op, value),
            Place::Deref(inner) => self.emit_assign_through(span, inner, op, value),
            Place::Index { base, index } => {
                let Some(address) = self.emit_index_addr(base, index, span) else {
                    return;
                };
                self.emit_pointer_guard(&address, 8);
                let Some(rhs) = self.emit_i64(value) else {
                    return;
                };
                let stored = if op == AssignOp::Set {
                    rhs
                } else {
                    let current = self.reg();
                    self.push_line(format!("  %{current} = load i64, ptr {address}"));
                    let bin = match op {
                        AssignOp::Add => BinaryOp::Add,
                        AssignOp::Sub => BinaryOp::Sub,
                        AssignOp::Mul => BinaryOp::Mul,
                        AssignOp::Div => BinaryOp::Div,
                        AssignOp::Rem => BinaryOp::Rem,
                        AssignOp::Set => unreachable!(),
                    };
                    let Some(result) =
                        self.emit_binary_i64(bin, format!("%{current}"), rhs, false, span)
                    else {
                        return;
                    };
                    result
                };
                let vol = self.volatile_kw();
                self.push_line(format!("  store {vol}i64 {stored}, ptr {address}"));
            }
            Place::Field { base, name } => {
                let Some((address, field_ty)) = self.emit_field_addr(base, name, span) else {
                    return;
                };
                let field_ir = llvm_type(field_ty);
                let Some(rhs) = self.emit_i64(value) else {
                    return;
                };
                let stored = if op == AssignOp::Set {
                    rhs
                } else {
                    // 复合赋值：先按字段宽度读，再算
                    let vol = self.volatile_kw();
                    let raw = self.reg();
                    self.push_line(format!("  %{raw} = load {vol}{field_ir}, ptr {address}"));
                    let current = self.widen_to_i64(&format!("%{raw}"), field_ty);
                    let bin = match op {
                        AssignOp::Add => BinaryOp::Add,
                        AssignOp::Sub => BinaryOp::Sub,
                        AssignOp::Mul => BinaryOp::Mul,
                        AssignOp::Div => BinaryOp::Div,
                        AssignOp::Rem => BinaryOp::Rem,
                        AssignOp::Set => unreachable!(),
                    };
                    let Some(result) = self.emit_binary_i64(bin, current, rhs, false, span) else {
                        return;
                    };
                    result
                };
                // **按字段宽度写**：硬写 8 字节会踩坏相邻字段
                let (store_ir, value) = self.narrow_to_field(&stored, field_ty);
                let vol = self.volatile_kw();
                self.push_line(format!("  store {vol}{store_ir} {value}, ptr {address}"));
            }
        }
    }

    /// `size_of(T)` / `offset_of(T, field)`：交给 LLVM 折成常量。
    fn emit_type_query(&mut self, callee: &str, args: &[Expr], span: Span) -> Option<String> {
        let Some(Expr {
            kind: ExprKind::Ident(type_name),
            ..
        }) = args.first()
        else {
            self.unsupported(span, "第一个参数必须是结构体名");
            return None;
        };
        let Some(id) = self.struct_names.get(type_name).copied() else {
            self.unsupported(span, &format!("`{type_name}` 不是已声明的结构体"));
            return None;
        };
        let Some(layout) = self.structs.get(&id).cloned() else {
            self.unsupported(span, "结构体没有登记");
            return None;
        };
        let ir = layout.ir_name();

        let pointer = self.reg();
        if callee == "size_of" {
            self.push_line(format!(
                "  %{pointer} = getelementptr {ir}, ptr null, i32 1"
            ));
        } else {
            let Some(Expr {
                kind: ExprKind::Ident(field_name),
                ..
            }) = args.get(1)
            else {
                self.unsupported(span, "第二个参数必须是字段名");
                return None;
            };
            let Some(index) = layout.fields.iter().position(|(f, _)| f == field_name) else {
                self.unsupported(span, &format!("结构体没有字段 `{field_name}`"));
                return None;
            };
            self.push_line(format!(
                "  %{pointer} = getelementptr {ir}, ptr null, i32 0, i32 {index}"
            ));
        }

        let reg = self.reg();
        self.push_line(format!("  %{reg} = ptrtoint ptr %{pointer} to i64"));
        Some(format!("%{reg}"))
    }

    /// `p[i]` 的地址：`getelementptr i64, ptr p, i64 i`（不带 inbounds）。
    fn emit_index_addr(&mut self, base: &Expr, index: &Expr, span: Span) -> Option<String> {
        let pointer = self.emit_ptr(base)?;
        let offset = self.emit_i64(index)?;
        let element = self.infer_pointee(base);
        let reg = self.reg();
        let _ = span;
        self.push_line(format!(
            "  %{reg} = getelementptr {element}, ptr {pointer}, i64 {offset}"
        ));
        Some(format!("%{reg}"))
    }

    /// 结构体字段的地址（读和写共用）。
    ///
    /// 两种形式：`v.x`（结构体变量）与 `(*p).x`（结构体指针）。
    fn emit_field_addr(&mut self, base: &Expr, name: &str, span: Span) -> Option<(String, Type)> {
        // `(*p).x`：指针本身就是结构体地址
        let mut unwrapped = base;
        while let ExprKind::Group(inner) = &unwrapped.kind {
            unwrapped = inner;
        }
        if let ExprKind::Deref(pointer_expr) = &unwrapped.kind {
            let pointer = self.emit_ptr(pointer_expr)?;

            let Some(pointer_id) = self.infer_pointee_struct(pointer_expr) else {
                self.unsupported(span, "无法确定这个指针指向哪个结构体");
                return None;
            };
            // 对齐要求来自**被指向的结构体**，不是固定的 8 字节：
            // 全是 u8 字段的结构体对齐是 1，任何地址都合法
            let align = self.struct_align(pointer_id);
            self.emit_pointer_guard(&pointer, align);

            let id = pointer_id;
            let Some(layout) = self.structs.get(&id).cloned() else {
                self.unsupported(span, "结构体没有登记");
                return None;
            };
            let Some(index) = layout.fields.iter().position(|(field, _)| field == name) else {
                self.unsupported(span, &format!("结构体没有字段 `{name}`"));
                return None;
            };
            let ir = layout.ir_name();
            let addr = self.reg();
            self.push_line(format!(
                "  %{addr} = getelementptr {ir}, ptr {pointer}, i32 0, i32 {index}"
            ));
            let field_ty = layout.fields[index].1;
            return Some((format!("%{addr}"), field_ty));
        }

        let ExprKind::Ident(var) = &base.kind else {
            self.unsupported(span, "目前只支持对结构体变量取字段");
            return None;
        };
        let Some(slot) = self.lookup(var).cloned() else {
            self.unsupported(span, &format!("找不到变量 `{var}`"));
            return None;
        };
        let Some(id) = slot.struct_id else {
            self.unsupported(span, &format!("`{var}` 不是结构体"));
            return None;
        };
        let Some(layout) = self.structs.get(&id).cloned() else {
            self.unsupported(span, "结构体没有登记");
            return None;
        };
        let Some(index) = layout.fields.iter().position(|(field, _)| field == name) else {
            self.unsupported(span, &format!("结构体没有字段 `{name}`"));
            return None;
        };

        let ir = layout.ir_name();
        let addr = self.reg();
        self.push_line(format!(
            "  %{addr} = getelementptr {ir}, ptr %{}, i32 0, i32 {index}",
            slot.name
        ));
        let field_ty = layout.fields[index].1;
        Some((format!("%{addr}"), field_ty))
    }

    /// `*p = v`：先做空指针检查，再写。
    fn emit_assign_through(&mut self, span: Span, inner: &Expr, op: AssignOp, value: &Expr) {
        let Some(pointer) = self.emit_ptr(inner) else {
            return;
        };
        self.emit_pointer_guard(&pointer, 8);

        let Some(rhs) = self.emit_i64(value) else {
            return;
        };

        let stored = if op == AssignOp::Set {
            rhs
        } else {
            let current = self.reg();
            self.push_line(format!("  %{current} = load i64, ptr {pointer}"));
            let bin = match op {
                AssignOp::Add => BinaryOp::Add,
                AssignOp::Sub => BinaryOp::Sub,
                AssignOp::Mul => BinaryOp::Mul,
                AssignOp::Div => BinaryOp::Div,
                AssignOp::Rem => BinaryOp::Rem,
                AssignOp::Set => unreachable!(),
            };
            let Some(result) = self.emit_binary_i64(bin, format!("%{current}"), rhs, false, span)
            else {
                return;
            };
            result
        };

        let vol = self.volatile_kw();
        self.push_line(format!("  store {vol}i64 {stored}, ptr {pointer}"));
    }

    fn emit_assign_var(&mut self, span: Span, target: &str, op: AssignOp, value: &Expr) {
        let Some(slot) = self.lookup(target).cloned() else {
            self.unsupported(span, &format!("找不到变量 `{target}` 的存储位置"));
            return;
        };
        if slot.kind != Kind::I64 {
            self.unsupported(span, "目前只支持给 i64 变量赋值");
            return;
        }

        let Some(rhs) = self.emit_i64(value) else {
            return;
        };

        let stored = if op == AssignOp::Set {
            rhs
        } else {
            let current = self.reg();
            self.push_line(format!("  %{current} = load i64, ptr %{}", slot.name));

            let bin = match op {
                AssignOp::Add => BinaryOp::Add,
                AssignOp::Sub => BinaryOp::Sub,
                AssignOp::Mul => BinaryOp::Mul,
                AssignOp::Div => BinaryOp::Div,
                AssignOp::Rem => BinaryOp::Rem,
                AssignOp::Set => unreachable!(),
            };
            let Some(result) = self.emit_binary_i64(bin, format!("%{current}"), rhs, false, span)
            else {
                return;
            };
            result
        };

        self.push_line(format!("  store i64 {stored}, ptr %{}", slot.name));
    }

    // ------------------------------------------------------------------
    // 表达式（i64）
    // ------------------------------------------------------------------

    fn emit_i64(&mut self, expr: &Expr) -> Option<String> {
        match &expr.kind {
            ExprKind::Int(value) => Some(value.to_string()),

            ExprKind::Ident(name) => {
                let Some(slot) = self.lookup(name).cloned() else {
                    self.unsupported(expr.span, &format!("找不到变量 `{name}` 的存储位置"));
                    return None;
                };
                if slot.kind != Kind::I64 {
                    self.unsupported(expr.span, &format!("`{name}` 不是 i64"));
                    return None;
                }
                let reg = self.reg();
                self.push_line(format!("  %{reg} = load i64, ptr %{}", slot.name));
                Some(format!("%{reg}"))
            }

            ExprKind::Group(inner) => self.emit_i64(inner),

            ExprKind::Unary { op, operand } => {
                let value = self.emit_i64(operand)?;
                match op {
                    UnaryOp::Neg => {
                        // 取负也是减法，同样会溢出（i64::MIN）
                        Some(self.checked_arith("ssub", "0".to_string(), value, "整数取负溢出"))
                    }
                    UnaryOp::Not => {
                        self.unsupported(expr.span, "`!` 只支持用在条件里");
                        None
                    }
                }
            }

            ExprKind::Binary { op, lhs, rhs } => {
                let left = self.emit_i64(lhs)?;
                let right = self.emit_i64(rhs)?;
                let unsigned = self.operands_are_unsigned(lhs, rhs);
                self.emit_binary_i64(*op, left, right, unsigned, expr.span)
            }

            // `p as i64`：指针 → 整数的位模式
            ExprKind::Cast {
                operand,
                ty: Type::Scalar(TypeName::I64),
            } if self.infer_kind(operand) == Kind::Ptr => {
                let pointer = self.emit_ptr(operand)?;
                let reg = self.reg();
                self.push_line(format!("  %{reg} = ptrtoint ptr {pointer} to i64"));
                Some(format!("%{reg}"))
            }

            ExprKind::Cast { operand, ty } => {
                if *ty == Type::Scalar(TypeName::I64) {
                    self.emit_i64(operand)
                } else {
                    self.unsupported(expr.span, "目前只支持 `as i64`");
                    None
                }
            }

            // `size_of(T)`：`getelementptr T, ptr null, i32 1` 再取地址，
            // LLVM 会把它折成常量。**不复刻布局规则**，避免两套实现不一致。
            ExprKind::Call { callee, args, .. } if callee == "size_of" || callee == "offset_of" => {
                self.emit_type_query(callee, args, expr.span)
            }

            ExprKind::Field { base, name } => self.emit_field(base, name, expr.span),

            // `p[i]` = `*(p + i)`：GEP 出地址，守卫后读
            ExprKind::Index { base, index } => {
                let address = self.emit_index_addr(base, index, expr.span)?;
                self.emit_pointer_guard(&address, 8);
                let reg = self.reg();
                self.push_line(format!("  %{reg} = load i64, ptr {address}"));
                Some(format!("%{reg}"))
            }

            // `*p`：先做空指针检查，再读。检查失败会打印原因并退出。
            ExprKind::Deref(inner) => {
                let pointer = self.emit_ptr(inner)?;

                // 按**指向类型**决定对齐、load 宽度和扩展方式
                let pointee = self.pointee_scalar_of(inner);
                let align = scalar_size(pointee);
                self.emit_pointer_guard(&pointer, align);

                let ir = llvm_scalar(pointee);
                let loaded = self.reg();
                let vol = self.volatile_kw();
                self.push_line(format!("  %{loaded} = load {vol}{ir}, ptr {pointer}"));
                Some(self.widen_to_i64(&format!("%{loaded}"), Type::Scalar(pointee)))
            }

            ExprKind::Call { callee, args, .. } => self.emit_call(callee, args, expr.span),

            _ => {
                self.unsupported(expr.span, "这个表达式还不是 i64");
                None
            }
        }
    }

    /// 条件表达式：产出 `i1` 的值（比较、`&&`、`||`、`!`、布尔字面量、返回 bool 的调用）。
    fn emit_bool(&mut self, expr: &Expr) -> Option<String> {
        match &expr.kind {
            ExprKind::Bool(value) => Some(if *value { "true" } else { "false" }.to_string()),

            ExprKind::Group(inner) => self.emit_bool(inner),

            ExprKind::Unary {
                op: UnaryOp::Not,
                operand,
            } => {
                let value = self.emit_bool(operand)?;
                let reg = self.reg();
                self.push_line(format!("  %{reg} = xor i1 {value}, true"));
                Some(format!("%{reg}"))
            }

            ExprKind::Binary { op, lhs, rhs } => match op {
                BinaryOp::Eq | BinaryOp::Ne => {
                    // 两边只要有一边是字符串，就走逐字节比较
                    let left_kind = self.infer_kind(lhs);
                    let right_kind = self.infer_kind(rhs);

                    // 指针比较：`icmp eq ptr`，null 由 LLVM 的 null 常量表示
                    if left_kind == Kind::Ptr || right_kind == Kind::Ptr {
                        let left = self.emit_ptr(lhs)?;
                        let right = self.emit_ptr(rhs)?;
                        let predicate = if *op == BinaryOp::Eq { "eq" } else { "ne" };
                        let reg = self.reg();
                        self.push_line(format!("  %{reg} = icmp {predicate} ptr {left}, {right}"));
                        return Some(format!("%{reg}"));
                    }

                    if left_kind == Kind::Str || right_kind == Kind::Str {
                        let left = self.emit_str(lhs)?;
                        let right = self.emit_str(rhs)?;
                        let equal = self.emit_str_eq(left, right);
                        if *op == BinaryOp::Ne {
                            let reg = self.reg();
                            self.push_line(format!("  %{reg} = xor i1 {equal}, true"));
                            return Some(format!("%{reg}"));
                        }
                        return Some(equal);
                    }

                    self.emit_icmp(*op, lhs, rhs)
                }
                BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                    self.emit_icmp(*op, lhs, rhs)
                }
                // `&&` / `||` **短路求值**：右边只在必要时才算。
                //
                // 这不是性能优化，是正确性：`p != null && *p == 1` 是最常见的
                // 判空写法，如果右边无条件求值，p 为空时会直接踩空指针陷阱。
                //
                // 用 alloca 携带结果，避免引入 phi（与本生成器其余部分同风格）。
                BinaryOp::And | BinaryOp::Or => {
                    let is_and = *op == BinaryOp::And;
                    let tag = if is_and { "and" } else { "or" };
                    let id = self.next_block_id();
                    let rhs_label = format!("{tag}.rhs.{id}");
                    let end_label = format!("{tag}.end.{id}");
                    let slot = format!("{tag}.result.{id}");

                    self.allocas.push(format!("  %{slot} = alloca i1"));
                    // 短路时保留的初始值：and 为 false，or 为 true
                    let short = if is_and { "false" } else { "true" };
                    self.push_line(format!("  store i1 {short}, ptr %{slot}"));

                    let left = self.emit_bool(lhs)?;

                    // and：左真才算右；or：左假才算右
                    let (taken, skipped) = if is_and {
                        (rhs_label.clone(), end_label.clone())
                    } else {
                        (end_label.clone(), rhs_label.clone())
                    };
                    self.push_line(format!("  br i1 {left}, label %{taken}, label %{skipped}"));
                    self.terminated = true;

                    self.start_block(rhs_label);
                    let right = self.emit_bool(rhs)?;
                    self.push_line(format!("  store i1 {right}, ptr %{slot}"));
                    self.push_line(format!("  br label %{end_label}"));
                    self.terminated = true;

                    self.start_block(end_label);
                    let reg = self.reg();
                    self.push_line(format!("  %{reg} = load i1, ptr %{slot}"));
                    Some(format!("%{reg}"))
                }
                _ => {
                    self.unsupported(expr.span, "这个条件目前只能是比较或布尔运算");
                    None
                }
            },

            ExprKind::Call { callee, args, .. } => {
                self.emit_call_typed(callee, args, expr.span, Type::Scalar(TypeName::Bool))
            }

            _ => {
                self.unsupported(expr.span, "这个条件目前只能是比较或布尔运算");
                None
            }
        }
    }

    // ------------------------------------------------------------------
    // 有检查的整数运算
    // ------------------------------------------------------------------

    /// 整数二元运算：**溢出、除零、移位越界都会报错退出，不做静默回绕**。
    fn emit_binary_i64(
        &mut self,
        op: BinaryOp,
        left: String,
        right: String,
        unsigned: bool,
        span: Span,
    ) -> Option<String> {
        use BinaryOp::*;

        match op {
            Add => Some(self.checked_arith("sadd", left, right, "整数加法溢出")),
            Sub => Some(self.checked_arith("ssub", left, right, "整数减法溢出")),
            Mul => Some(self.checked_arith("smul", left, right, "整数乘法溢出")),

            Div | Rem => {
                let zero = self.reg();
                self.push_line(format!("  %{zero} = icmp eq i64 {right}, 0"));
                self.emit_guard(format!("%{zero}"), "除数为零");

                let reg = self.reg();
                let inst = match (op, unsigned) {
                    (Div, false) => "sdiv",
                    (_, false) => "srem",
                    (Div, true) => "udiv",
                    (_, true) => "urem",
                };
                self.push_line(format!("  %{reg} = {inst} i64 {left}, {right}"));
                Some(format!("%{reg}"))
            }

            Shl | Shr => {
                // x86 上移位位数会按 64 取模，静默给出错误结果
                let too_big = self.reg();
                self.push_line(format!("  %{too_big} = icmp uge i64 {right}, 64"));
                self.emit_guard(format!("%{too_big}"), "移位位数越界（必须小于 64）");

                let reg = self.reg();
                let inst = match (op, unsigned) {
                    (Shl, _) => "shl",
                    (_, false) => "ashr",
                    (_, true) => "lshr",
                };
                self.push_line(format!("  %{reg} = {inst} i64 {left}, {right}"));
                Some(format!("%{reg}"))
            }

            BitAnd | BitXor | BitOr => {
                let inst = match op {
                    BitAnd => "and",
                    BitXor => "xor",
                    _ => "or",
                };
                let reg = self.reg();
                self.push_line(format!("  %{reg} = {inst} i64 {left}, {right}"));
                Some(format!("%{reg}"))
            }

            _ => {
                self.unsupported(span, &format!("`{}` 只能在条件里用", op.as_str()));
                None
            }
        }
    }

    /// 整数比较（`< <= > >=` 以及非字符串的 `== !=`）。
    fn emit_icmp(&mut self, op: BinaryOp, lhs: &Expr, rhs: &Expr) -> Option<String> {
        let left = self.emit_i64(lhs)?;
        let right = self.emit_i64(rhs)?;

        // 无符号类型必须用 `u*` 谓词：`u64` 的大值当有符号比会整片算错
        let unsigned = self.operands_are_unsigned(lhs, rhs);
        let predicate = match (op, unsigned) {
            (BinaryOp::Lt, false) => "slt",
            (BinaryOp::Le, false) => "sle",
            (BinaryOp::Gt, false) => "sgt",
            (BinaryOp::Ge, false) => "sge",
            (BinaryOp::Lt, true) => "ult",
            (BinaryOp::Le, true) => "ule",
            (BinaryOp::Gt, true) => "ugt",
            (BinaryOp::Ge, true) => "uge",
            (BinaryOp::Eq, _) => "eq",
            (BinaryOp::Ne, _) => "ne",
            _ => return None,
        };

        let reg = self.reg();
        self.push_line(format!("  %{reg} = icmp {predicate} i64 {left}, {right}"));
        Some(format!("%{reg}"))
    }

    /// 字符串相等：**逐字节自己展开**，不调用 `strcmp`。
    ///
    /// 这样 v0.1 的外部依赖只有 `puts` / `printf` / `fflush` / `exit` 四个，
    /// 将来换到裸机或别的 libc 时，不用指望有 `strcmp` 可用。
    ///
    /// 用 alloca 携带游标与结果，避免引入 `phi`——和本生成器其余部分保持同一风格，
    /// 优化阶段 `mem2reg` 会把它们消掉。
    fn emit_str_eq(&mut self, left: String, right: String) -> String {
        let id = self.next_block_id();
        let loop_label = format!("streq.loop.{id}");
        let check_label = format!("streq.check.{id}");
        let next_label = format!("streq.next.{id}");
        let equal_label = format!("streq.equal.{id}");
        let unequal_label = format!("streq.unequal.{id}");
        let done_label = format!("streq.done.{id}");

        let left_slot = format!("streq.left.{id}");
        let right_slot = format!("streq.right.{id}");
        let result_slot = format!("streq.result.{id}");

        self.allocas.push(format!("  %{left_slot} = alloca ptr"));
        self.allocas.push(format!("  %{right_slot} = alloca ptr"));
        self.allocas.push(format!("  %{result_slot} = alloca i1"));

        self.push_line(format!("  store ptr {left}, ptr %{left_slot}"));
        self.push_line(format!("  store ptr {right}, ptr %{right_slot}"));
        self.push_line(format!("  store i1 false, ptr %{result_slot}"));
        self.push_line(format!("  br label %{loop_label}"));
        self.terminated = true;

        // 循环头：取当前两个字符
        self.start_block(loop_label.clone());
        let pa = self.reg();
        self.push_line(format!("  %{pa} = load ptr, ptr %{left_slot}"));
        let pb = self.reg();
        self.push_line(format!("  %{pb} = load ptr, ptr %{right_slot}"));
        let ca = self.reg();
        self.push_line(format!("  %{ca} = load i8, ptr %{pa}"));
        let cb = self.reg();
        self.push_line(format!("  %{cb} = load i8, ptr %{pb}"));
        let differ = self.reg();
        self.push_line(format!("  %{differ} = icmp ne i8 %{ca}, %{cb}"));
        self.push_line(format!(
            "  br i1 %{differ}, label %{unequal_label}, label %{check_label}"
        ));
        self.terminated = true;

        // 相同：到结尾了吗？到了就是「全等」
        self.start_block(check_label);
        let at_end = self.reg();
        self.push_line(format!("  %{at_end} = icmp eq i8 %{ca}, 0"));
        self.push_line(format!(
            "  br i1 %{at_end}, label %{equal_label}, label %{next_label}"
        ));
        self.terminated = true;

        self.start_block(equal_label);
        self.push_line(format!("  store i1 true, ptr %{result_slot}"));
        self.push_line(format!("  br label %{done_label}"));
        self.terminated = true;

        // 未完：两个游标各前进一字节
        self.start_block(next_label);
        let next_a = self.reg();
        self.push_line(format!(
            "  %{next_a} = getelementptr inbounds i8, ptr %{pa}, i64 1"
        ));
        let next_b = self.reg();
        self.push_line(format!(
            "  %{next_b} = getelementptr inbounds i8, ptr %{pb}, i64 1"
        ));
        self.push_line(format!("  store ptr %{next_a}, ptr %{left_slot}"));
        self.push_line(format!("  store ptr %{next_b}, ptr %{right_slot}"));
        self.push_line(format!("  br label %{loop_label}"));
        self.terminated = true;

        // 不相等：结果保持 false
        self.start_block(unequal_label);
        self.push_line(format!("  br label %{done_label}"));
        self.terminated = true;

        // 汇合点：从 check 的「到结尾」边和 unequal 边都到这里。
        // 但「到结尾」需要先写 true —— 用一个中间块处理。
        self.start_block(done_label);
        let result = self.reg();
        self.push_line(format!("  %{result} = load i1, ptr %{result_slot}"));
        format!("%{result}")
    }

    /// 从一个指针表达式推断它的指向类型（没有类型标注时用）。
    fn infer_pointee(&self, expr: &Expr) -> &'static str {
        match &expr.kind {
            ExprKind::AddrOf(name) | ExprKind::Ident(name) => {
                self.lookup(name).map(|slot| slot.pointee).unwrap_or("i64")
            }
            ExprKind::Group(inner) => self.infer_pointee(inner),
            ExprKind::Cast {
                ty: Type::Ptr(t), ..
            } => llvm_scalar(*t),
            ExprKind::Binary { lhs, .. } => self.infer_pointee(lhs),
            _ => "i64",
        }
    }

    /// 解引用前的两道检查：**空指针**与**对齐**（`*i64` 要求 8 字节对齐）。
    ///
    /// 对齐检查的代价是每次读写多 4 条指令。收益：x86 能容忍错位访问，
    /// ARM 不能——同一份代码换个架构就会静默出错，这里先把它变成明确失败。
    fn emit_pointer_guard(&mut self, pointer: &str, align: u64) {
        let is_null = self.reg();
        self.push_line(format!("  %{is_null} = icmp eq ptr {pointer}, null"));
        self.emit_guard(format!("%{is_null}"), "空指针解引用");

        // 对齐 1 的类型（u8 字段之类的结构体）没有"错位"可言，不必检查
        if align <= 1 {
            return;
        }

        let addr = self.reg();
        self.push_line(format!("  %{addr} = ptrtoint ptr {pointer} to i64"));
        let low = self.reg();
        self.push_line(format!("  %{low} = and i64 %{addr}, {}", align - 1));
        let bad = self.reg();
        self.push_line(format!("  %{bad} = icmp ne i64 %{low}, 0"));
        self.emit_guard(
            format!("%{bad}"),
            &format!("指针对齐错误（需要 {align} 字节对齐）"),
        );
    }

    /// 结构体的对齐：最大字段的对齐（递归）。与 LLVM / C 的规则一致。
    fn struct_align(&self, id: u32) -> u64 {
        let Some(layout) = self.structs.get(&id) else {
            return 1;
        };
        layout
            .fields
            .iter()
            .map(|(_, ty)| self.type_align(*ty))
            .max()
            .unwrap_or(1)
    }

    fn type_align(&self, ty: Type) -> u64 {
        match ty {
            Type::Scalar(name) => scalar_size(name),
            Type::Ptr(_) | Type::PtrStruct(_) => 8,
            Type::Struct(id) => self.struct_align(id),
        }
    }

    /// 用 LLVM 的 `*.with.overflow` 内建函数做检查。
    fn checked_arith(&mut self, kind: &str, left: String, right: String, message: &str) -> String {
        self.need_declare(&format!(
            "declare {{ i64, i1 }} @llvm.{kind}.with.overflow.i64(i64, i64)"
        ));

        let pair = self.reg();
        self.push_line(format!(
            "  %{pair} = call {{ i64, i1 }} @llvm.{kind}.with.overflow.i64(i64 {left}, i64 {right})"
        ));
        let value = self.reg();
        self.push_line(format!(
            "  %{value} = extractvalue {{ i64, i1 }} %{pair}, 0"
        ));
        let overflow = self.reg();
        self.push_line(format!(
            "  %{overflow} = extractvalue {{ i64, i1 }} %{pair}, 1"
        ));
        self.emit_guard(format!("%{overflow}"), message);
        format!("%{value}")
    }

    /// 条件成立就打印一行错误并退出；返回后处于「没出错」的继续块。
    ///
    /// **为什么不是 `abort()`**：MSVC 的 abort 走 fast-fail，stdio 缓冲不会刷新，
    /// 用户看不到任何提示，只看到一个崩溃退出码。改成 `fflush` + `exit(1)`
    /// 才能保证「先看到原因，再退出」。
    fn emit_guard(&mut self, bad: String, message: &str) {
        let id = self.next_block_id();
        let trap_label = format!("trap.{id}");
        let cont_label = format!("cont.{id}");

        self.push_line(format!(
            "  br i1 {bad}, label %{trap_label}, label %{cont_label}"
        ));
        self.terminated = true;

        self.start_block(trap_label);
        let format = self.intern_string(&format!("man: {message}\n"));
        let call = self.reg();
        self.push_line(format!(
            "  %{call} = call i32 (ptr, ...) @printf(ptr @{format})"
        ));
        // fflush 返回值是 i32：必须显式接住，否则 LLVM 会自动给它一个编号，
        // 后面所有显式编号就全错位了（表现为 "expected to be numbered"）
        let flushed = self.reg();
        self.push_line(format!("  %{flushed} = call i32 @fflush(ptr null)"));
        self.push_line("  call void @exit(i32 1)".to_string());
        self.push_line("  unreachable".to_string());
        self.terminated = true;

        self.start_block(cont_label);
        self.needs_printf = true;
        self.needs_exit = true;
    }

    fn need_declare(&mut self, text: &str) {
        if !self.declares.iter().any(|declared| declared == text) {
            self.declares.push(text.to_string());
        }
    }

    // ------------------------------------------------------------------
    // 调用
    // ------------------------------------------------------------------

    /// 只发调用、不管返回值（`-> void` 的函数单独成句时用）。
    fn emit_call_void(&mut self, callee: &str, args: &[Expr], span: Span) {
        let Some(info) = self.fns.get(callee).cloned() else {
            self.unsupported(span, &format!("找不到函数 `{callee}`"));
            return;
        };
        let param_types = info.params.clone();
        let mut operands = Vec::new();
        for (index, arg) in args.iter().enumerate() {
            let param_ty = param_types.get(index).copied();
            if self.infer_kind(arg) == Kind::Struct {
                let Some((value, id)) = self.emit_struct_value(arg) else {
                    return;
                };
                let Some(layout) = self.structs.get(&id) else {
                    return;
                };
                let ir = layout.ir_name();
                operands.push(format!("{ir} {value}"));
            } else if self.infer_kind(arg) == Kind::Ptr {
                let Some(value) = self.emit_ptr(arg) else {
                    return;
                };
                operands.push(format!("ptr {value}"));
            } else {
                let Some(value) = self.emit_i64(arg) else {
                    return;
                };
                match param_ty {
                    Some(Type::Scalar(t)) if t != TypeName::I64 => {
                        let narrow = llvm_scalar(t);
                        let reg = self.reg();
                        self.push_line(format!("  %{reg} = trunc i64 {value} to {narrow}"));
                        operands.push(format!("{narrow} %{reg}"));
                    }
                    _ => operands.push(format!("i64 {value}")),
                }
            }
        }
        self.push_line(format!("  call void @{callee}({})", operands.join(", ")));
    }

    fn emit_call(&mut self, callee: &str, args: &[Expr], span: Span) -> Option<String> {
        self.emit_call_typed(callee, args, span, Type::Scalar(TypeName::I64))
    }

    fn emit_call_typed(
        &mut self,
        callee: &str,
        args: &[Expr],
        span: Span,
        want: Type,
    ) -> Option<String> {
        let Some(info) = self.fns.get(callee).cloned() else {
            self.unsupported(span, &format!("找不到函数 `{callee}`"));
            return None;
        };

        // 窄标量返回值可以直接当 i64 用（调用后扩展），其余必须精确匹配
        let narrow_ret = match (info.ret, want) {
            (Some(Type::Scalar(t)), Type::Scalar(TypeName::I64)) if t != TypeName::I64 => Some(t),
            _ => None,
        };
        if info.ret != Some(want) && narrow_ret.is_none() {
            self.unsupported(
                span,
                &format!(
                    "`{callee}` 的返回类型是 {}，这里需要 {}",
                    info.ret
                        .map(|t| t.to_string())
                        .unwrap_or_else(|| "void".to_string()),
                    want
                ),
            );
            return None;
        }

        let param_types = info.params.clone();
        let mut operands = Vec::new();
        for (index, arg) in args.iter().enumerate() {
            let param_ty = param_types.get(index).copied();
            if self.infer_kind(arg) == Kind::Struct {
                let (value, id) = self.emit_struct_value(arg)?;
                let ir = self.structs.get(&id)?.ir_name();
                operands.push(format!("{ir} {value}"));
            } else if self.infer_kind(arg) == Kind::Ptr {
                let value = self.emit_ptr(arg)?;
                operands.push(format!("ptr {value}"));
            } else {
                let value = self.emit_i64(arg)?;
                // 形参更窄：显式截断，和结构体字段同一套规则
                match param_ty {
                    Some(Type::Scalar(t)) if t != TypeName::I64 => {
                        let narrow = llvm_scalar(t);
                        let reg = self.reg();
                        self.push_line(format!("  %{reg} = trunc i64 {value} to {narrow}"));
                        operands.push(format!("{narrow} %{reg}"));
                    }
                    _ => operands.push(format!("i64 {value}")),
                }
            }
        }

        let llvm_ty = if want == Type::Scalar(TypeName::Bool) {
            "i1"
        } else {
            "i64"
        };
        let reg = self.reg();
        self.push_line(format!(
            "  %{reg} = call {llvm_ty} @{callee}({})",
            operands.join(", ")
        ));
        Some(format!("%{reg}"))
    }

    // ------------------------------------------------------------------
    // 字符串与打印
    // ------------------------------------------------------------------

    /// 字符串表达式 → `ptr` 操作数（全局常量指针，或栈槽里读出来的指针）。
    fn emit_str(&mut self, expr: &Expr) -> Option<String> {
        match &expr.kind {
            ExprKind::Str(parts) => {
                if parts.iter().any(|part| matches!(part, StrPart::Interp(_))) {
                    self.unsupported(expr.span, "带插值的字符串只能直接 print，不能当值用");
                    return None;
                }
                let text: String = parts
                    .iter()
                    .filter_map(|part| match part {
                        StrPart::Text(t) => Some(t.as_str()),
                        StrPart::Interp(_) => None,
                    })
                    .collect();
                let name = self.intern_string(&text);
                Some(format!("@{name}"))
            }

            ExprKind::Ident(name) => {
                let Some(slot) = self.lookup(name).cloned() else {
                    self.unsupported(expr.span, &format!("找不到变量 `{name}` 的存储位置"));
                    return None;
                };
                if slot.kind != Kind::Str {
                    self.unsupported(expr.span, &format!("`{name}` 不是字符串"));
                    return None;
                }
                let reg = self.reg();
                self.push_line(format!("  %{reg} = load ptr, ptr %{}", slot.name));
                Some(format!("%{reg}"))
            }

            ExprKind::Group(inner) => self.emit_str(inner),

            _ => {
                self.unsupported(expr.span, "这个表达式还不是字符串");
                None
            }
        }
    }

    fn emit_print(&mut self, expr: &Expr, span: Span) {
        let ExprKind::Str(parts) = &expr.kind else {
            if self.infer_kind(expr) == Kind::Str {
                let Some(pointer) = self.emit_str(expr) else {
                    return;
                };
                let reg = self.reg();
                self.push_line(format!("  %{reg} = call i32 @puts(ptr {pointer})"));
                self.needs_puts = true;
                return;
            }

            let Some(value) = self.emit_i64(expr) else {
                return;
            };
            let format = self.intern_string("%lld\n");
            let reg = self.reg();
            self.push_line(format!(
                "  %{reg} = call i32 (ptr, ...) @printf(ptr @{format}, i64 {value})"
            ));
            self.needs_printf = true;
            return;
        };

        let has_interp = parts.iter().any(|part| matches!(part, StrPart::Interp(_)));

        if !has_interp {
            let text: String = parts
                .iter()
                .filter_map(|part| match part {
                    StrPart::Text(t) => Some(t.as_str()),
                    StrPart::Interp(_) => None,
                })
                .collect();

            let name = self.intern_string(&text);
            let call = self.reg();
            self.push_line(format!("  %{call} = call i32 @puts(ptr @{name})"));
            self.needs_puts = true;
            return;
        }

        let mut format = String::new();
        let mut values = Vec::new();

        for part in parts {
            match part {
                StrPart::Text(text) => {
                    for ch in text.chars() {
                        if ch == '%' {
                            format.push_str("%%");
                        } else {
                            format.push(ch);
                        }
                    }
                }
                StrPart::Interp(name) => {
                    let kind = self.lookup(name).map(|slot| slot.kind).unwrap_or(Kind::I64);
                    let ident = Expr::new(ExprKind::Ident(name.clone()), span);
                    if kind == Kind::Str {
                        format.push_str("%s");
                        let Some(pointer) = self.emit_str(&ident) else {
                            return;
                        };
                        values.push(format!("ptr {pointer}"));
                    } else {
                        format.push_str("%lld");
                        let Some(value) = self.emit_i64(&ident) else {
                            return;
                        };
                        values.push(format!("i64 {value}"));
                    }
                }
            }
        }
        format.push('\n');

        let fmt_name = self.intern_string(&format);
        let reg = self.reg();
        let extra = if values.is_empty() {
            String::new()
        } else {
            format!(", {}", values.join(", "))
        };
        self.push_line(format!(
            "  %{reg} = call i32 (ptr, ...) @printf(ptr @{fmt_name}{extra})"
        ));
        self.needs_printf = true;
    }

    // ------------------------------------------------------------------
    // 基本块与作用域
    // ------------------------------------------------------------------

    /// 当前是否在 `volatile` 块里（决定 load/store 要不要加 volatile）。
    fn volatile_kw(&self) -> &'static str {
        if self.volatile_depth > 0 {
            "volatile "
        } else {
            ""
        }
    }

    fn push_line(&mut self, line: String) {
        self.cur_lines.push(line);
    }

    fn start_block(&mut self, label: String) {
        self.finish_block();
        self.cur_label = label;
        self.cur_lines.clear();
        self.terminated = false;
    }

    fn finish_block(&mut self) {
        if self.cur_label.is_empty() {
            return;
        }
        let label = std::mem::take(&mut self.cur_label);
        let lines = std::mem::take(&mut self.cur_lines);
        self.blocks.push((label, lines));
    }

    fn next_block_id(&mut self) -> usize {
        let id = self.next_block;
        self.next_block += 1;
        id
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn define(&mut self, name: &str, slot: String, kind: Kind) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(
                name.to_string(),
                Slot {
                    name: slot,
                    kind,
                    pointee: "i64",
                    struct_id: None,
                    pointee_struct: None,
                    scalar: TypeName::I64,
                    pointee_scalar: TypeName::I64,
                },
            );
        }
    }

    /// 记下指针指向的标量类型。
    fn set_pointee_scalar(&mut self, name: &str, ty: TypeName) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                slot.pointee_scalar = ty;
                return;
            }
        }
    }

    /// 从初始化表达式推断指针的指向标量类型（没有类型标注时用）。
    fn infer_pointee_scalar_expr(&self, expr: &Expr) -> Option<TypeName> {
        match &expr.kind {
            ExprKind::Ident(name) => self.lookup(name).map(|slot| slot.pointee_scalar),
            ExprKind::Group(inner) => self.infer_pointee_scalar_expr(inner),
            ExprKind::Cast {
                ty: Type::Ptr(t), ..
            } => Some(*t),
            // 指针算术保持指向类型
            ExprKind::Binary { lhs, .. } => self.infer_pointee_scalar_expr(lhs),
            _ => None,
        }
    }

    /// 推断一个指针表达式的指向标量类型。
    fn pointee_scalar_of(&self, expr: &Expr) -> TypeName {
        match &expr.kind {
            ExprKind::Ident(name) => self
                .lookup(name)
                .map(|slot| slot.pointee_scalar)
                .unwrap_or(TypeName::I64),
            ExprKind::Group(inner) => self.pointee_scalar_of(inner),
            ExprKind::Cast {
                ty: Type::Ptr(t), ..
            } => *t,
            ExprKind::Binary { lhs, .. } => self.pointee_scalar_of(lhs),
            _ => TypeName::I64,
        }
    }

    /// 记下变量的标量类型（决定用不用无符号指令）。
    fn set_scalar(&mut self, name: &str, scalar: TypeName) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                slot.scalar = scalar;
                return;
            }
        }
    }

    /// 推断一个表达式里的标量类型（拿不到就返回 None）。
    ///
    /// 无符号类型必须走 `icmp u*` / `udiv` / `lshr`，否则 `u64` 的大值
    /// 会被当成负数——**不报错，只是算错**。
    fn scalar_type_of(&self, expr: &Expr) -> Option<TypeName> {
        match &expr.kind {
            ExprKind::Ident(name) => self.lookup(name).map(|slot| slot.scalar),
            ExprKind::Cast {
                ty: Type::Scalar(t),
                ..
            } => Some(*t),
            ExprKind::Group(inner) => self.scalar_type_of(inner),
            ExprKind::Field { base, name } => {
                let id = self.infer_pointee_struct(base).or_else(|| {
                    self.lookup(match &base.kind {
                        ExprKind::Ident(v) => v,
                        _ => return None,
                    })
                    .and_then(|slot| slot.struct_id)
                })?;
                let layout = self.structs.get(&id)?;
                let (_, ty) = layout.fields.iter().find(|(f, _)| f == name)?;
                ty.scalar()
            }
            _ => None,
        }
    }

    fn operands_are_unsigned(&self, lhs: &Expr, rhs: &Expr) -> bool {
        let unsigned = |t: Option<TypeName>| {
            matches!(
                t,
                Some(TypeName::U8)
                    | Some(TypeName::U16)
                    | Some(TypeName::U32)
                    | Some(TypeName::U64)
            )
        };
        unsigned(self.scalar_type_of(lhs)) || unsigned(self.scalar_type_of(rhs))
    }

    /// 记下这个指针指向哪个结构体。
    fn set_pointee_struct(&mut self, name: &str, id: u32) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                slot.pointee_struct = Some(id);
                return;
            }
        }
    }

    /// 从表达式推断它指向哪个结构体。
    fn infer_pointee_struct(&self, expr: &Expr) -> Option<u32> {
        match &expr.kind {
            // `&s` 得到的是结构体变量的地址
            ExprKind::AddrOf(name) => self.lookup(name).and_then(|slot| slot.struct_id),
            // `p` 若是指针，看它指向哪个结构体；若是结构体变量，看它自己是哪个
            ExprKind::Ident(name) => self
                .lookup(name)
                .and_then(|slot| slot.pointee_struct.or(slot.struct_id)),
            ExprKind::Group(inner) => self.infer_pointee_struct(inner),
            // `x as *Header` 明确写了指向哪个结构体
            ExprKind::Cast {
                ty: Type::PtrStruct(id),
                ..
            } => Some(*id),
            _ => None,
        }
    }

    /// 记下变量是哪个结构体。
    fn set_struct_id(&mut self, name: &str, id: u32) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                slot.struct_id = Some(id);
                return;
            }
        }
    }

    /// 从表达式推断它属于哪个结构体（构造调用，或读一个结构体变量）。
    fn infer_struct_id(&self, expr: &Expr) -> Option<u32> {
        match &expr.kind {
            ExprKind::Call { callee, .. } => self.struct_names.get(callee).copied().or_else(|| {
                match self.fns.get(callee).map(|f| f.ret) {
                    Some(Some(Type::Struct(id))) => Some(id),
                    _ => None,
                }
            }),
            ExprKind::Ident(name) => self.lookup(name).and_then(|slot| slot.struct_id),
            ExprKind::Group(inner) => self.infer_struct_id(inner),
            _ => None,
        }
    }

    /// 结构体值 → SSA 聚合值（`insertvalue` 逐个字段填进去）。
    fn emit_struct_value(&mut self, expr: &Expr) -> Option<(String, u32)> {
        match &expr.kind {
            // 函数调用返回结构体：`call %Point @make()`
            ExprKind::Call { callee, args, .. }
                if !self.struct_names.contains_key(callee)
                    && self
                        .fns
                        .get(callee)
                        .map(|f| matches!(f.ret, Some(Type::Struct(_))))
                        .unwrap_or(false) =>
            {
                let info = self.fns.get(callee).cloned()?;
                let Some(Type::Struct(id)) = info.ret else {
                    return None;
                };
                let ir = self.structs.get(&id)?.ir_name();

                let mut operands = Vec::new();
                for arg in args {
                    if self.infer_kind(arg) == Kind::Struct {
                        let (value, arg_id) = self.emit_struct_value(arg)?;
                        let arg_ir = self.structs.get(&arg_id)?.ir_name();
                        operands.push(format!("{arg_ir} {value}"));
                    } else if self.infer_kind(arg) == Kind::Ptr {
                        let value = self.emit_ptr(arg)?;
                        operands.push(format!("ptr {value}"));
                    } else {
                        let value = self.emit_i64(arg)?;
                        operands.push(format!("i64 {value}"));
                    }
                }

                let reg = self.reg();
                self.push_line(format!(
                    "  %{reg} = call {ir} @{callee}({})",
                    operands.join(", ")
                ));
                Some((format!("%{reg}"), id))
            }

            ExprKind::Call { callee, args, .. } => {
                let id = *self.struct_names.get(callee)?;
                let layout = self.structs.get(&id)?.clone();
                let ir = layout.ir_name();

                let mut current = "undef".to_string();
                for (index, (_, field_ty)) in layout.fields.iter().enumerate() {
                    let arg = args.get(index)?;
                    let value = self.emit_i64(arg)?;
                    let (field_ir, value) = self.narrow_to_field(&value, *field_ty);
                    let reg = self.reg();
                    self.push_line(format!(
                        "  %{reg} = insertvalue {ir} {current}, {field_ir} {value}, {index}"
                    ));
                    current = format!("%{reg}");
                }

                Some((current, id))
            }
            ExprKind::Ident(name) => {
                let slot = self.lookup(name)?.clone();
                let id = slot.struct_id?;
                let ir = self.structs.get(&id)?.ir_name();
                let reg = self.reg();
                self.push_line(format!("  %{reg} = load {ir}, ptr %{}", slot.name));
                Some((format!("%{reg}"), id))
            }
            ExprKind::Group(inner) => self.emit_struct_value(inner),
            _ => {
                self.unsupported(expr.span, "这个表达式还不是结构体值");
                None
            }
        }
    }

    /// 结构体字段读：取地址后 `load`。
    fn emit_field(&mut self, base: &Expr, name: &str, span: Span) -> Option<String> {
        let (address, field_ty) = self.emit_field_addr(base, name, span)?;
        let field_ir = llvm_type(field_ty);
        let loaded = self.reg();
        let vol = self.volatile_kw();
        self.push_line(format!("  %{loaded} = load {vol}{field_ir}, ptr {address}"));
        Some(self.widen_to_i64(&format!("%{loaded}"), field_ty))
    }

    /// 把 i64 值收窄到字段的实际类型（写进结构体用）。
    fn narrow_to_field(&mut self, value: &str, ty: Type) -> (&'static str, String) {
        let ir = llvm_type(ty);
        if ir == "i64" {
            return ("i64", value.to_string());
        }
        let reg = self.reg();
        self.push_line(format!("  %{reg} = trunc i64 {value} to {ir}"));
        (ir, format!("%{reg}"))
    }

    /// 把窄字段扩展到 i64（读出来用）：有符号符号扩展，无符号零扩展。
    fn widen_to_i64(&mut self, value: &str, ty: Type) -> String {
        let ir = llvm_type(ty);
        if ir == "i64" {
            return value.to_string();
        }
        let signed = matches!(
            ty,
            Type::Scalar(TypeName::I8) | Type::Scalar(TypeName::I16) | Type::Scalar(TypeName::I32)
        );
        let op = if signed { "sext" } else { "zext" };
        let reg = self.reg();
        self.push_line(format!("  %{reg} = {op} {ir} {value} to i64"));
        format!("%{reg}")
    }

    /// 记下指针的指向类型，供指针算术决定步长。
    fn set_pointee(&mut self, name: &str, pointee: &'static str) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                slot.pointee = pointee;
                return;
            }
        }
    }

    fn lookup(&self, name: &str) -> Option<&Slot> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn new_slot(&mut self, name: &str) -> String {
        let slot = format!("{name}.addr.{}", self.next_slot);
        self.next_slot += 1;
        slot
    }

    fn infer_kind(&self, expr: &Expr) -> Kind {
        match &expr.kind {
            ExprKind::Int(_) => Kind::I64,
            ExprKind::Str(_) => Kind::Str,
            ExprKind::Ident(name) => self
                .lookup(name)
                .map(|slot| slot.kind)
                .unwrap_or(Kind::Other),
            ExprKind::AddrOf(_) => Kind::Ptr,
            ExprKind::Null => Kind::Ptr,
            // v0.2 只支持解引用 *i64
            ExprKind::Deref(_) => Kind::I64,
            ExprKind::Field { .. } => Kind::I64,
            ExprKind::Call { callee, .. } if self.struct_names.contains_key(callee) => Kind::Struct,
            ExprKind::Group(inner) => self.infer_kind(inner),
            ExprKind::Unary { operand, .. } => self.infer_kind(operand),
            ExprKind::Binary { lhs, .. } => self.infer_kind(lhs),
            ExprKind::Cast { ty, .. } => {
                if ty.is_pointer() {
                    Kind::Ptr
                } else if *ty == Type::Scalar(TypeName::I64) {
                    Kind::I64
                } else {
                    Kind::Other
                }
            }
            ExprKind::Call { callee, .. } => match self.fns.get(callee) {
                Some(info) if info.ret == Some(Type::Scalar(TypeName::I64)) => Kind::I64,
                _ => Kind::Other,
            },
            _ => Kind::Other,
        }
    }

    fn reg(&mut self) -> usize {
        let reg = self.next_reg;
        self.next_reg += 1;
        reg
    }

    fn intern_string(&mut self, text: &str) -> String {
        if let Some(name) = self.interned.get(text) {
            return name.clone();
        }

        let name = format!(".str.{}", self.next_str);
        self.next_str += 1;

        let bytes = text.as_bytes();
        let len = bytes.len() + 1;
        let literal = ir_string_literal(bytes);
        self.globals.push(format!(
            "@{name} = private unnamed_addr constant [{len} x i8] {literal}"
        ));
        self.interned.insert(text.to_string(), name.clone());
        name
    }

    fn unsupported(&mut self, span: Span, what: &str) {
        self.diags.push(
            Diagnostic::error(codes::CODEGEN_UNSUPPORTED, span, what.to_string())
                .with_help("代码生成正在逐步接入：i64、函数、控制流、print 字符串/整数"),
        );
    }

    /// 函数的 LLVM 返回类型文本（结构体要发 `%Name`）。
    fn llvm_ret_text(&self, ret: Option<Type>) -> String {
        match ret {
            Some(Type::Struct(id)) => self
                .structs
                .get(&id)
                .map(|l| l.ir_name())
                .unwrap_or_else(|| "i64".to_string()),
            Some(Type::PtrStruct(_)) => "ptr".to_string(),
            Some(Type::Scalar(t)) => llvm_scalar(t).to_string(),
            other => llvm_type_of_ret(other).to_string(),
        }
    }
}

fn llvm_type_of_ret(ret: Option<Type>) -> &'static str {
    match ret {
        None => "void",
        Some(Type::Ptr(_)) => "ptr",
        Some(Type::Scalar(TypeName::I32)) => "i32",
        Some(Type::Scalar(TypeName::Bool)) => "i1",
        _ => "i64",
    }
}

/// 标量的字节大小（也是它的自然对齐）。
fn scalar_size(ty: TypeName) -> u64 {
    match ty {
        TypeName::I8 | TypeName::U8 | TypeName::Bool => 1,
        TypeName::I16 | TypeName::U16 => 2,
        TypeName::I32 | TypeName::U32 | TypeName::F32 => 4,
        TypeName::I64 | TypeName::U64 | TypeName::F64 | TypeName::Str => 8,
        TypeName::Void => 0,
    }
}

/// 标量类型 → LLVM 类型名（GEP 的元素类型、参数与返回值的映射都用它）。
fn llvm_scalar(ty: TypeName) -> &'static str {
    match ty {
        TypeName::I8 | TypeName::U8 => "i8",
        TypeName::I16 | TypeName::U16 => "i16",
        TypeName::I32 | TypeName::U32 => "i32",
        TypeName::I64 | TypeName::U64 => "i64",
        TypeName::Bool => "i1",
        TypeName::F32 => "float",
        TypeName::F64 => "double",
        TypeName::Str => "ptr",
        TypeName::Void => "i8",
    }
}

/// LLVM 的字符串常量：可打印 ASCII 原样保留，其余一律 `\XX` 十六进制转义。
fn ir_string_literal(bytes: &[u8]) -> String {
    let mut out = String::from("c\"");
    for byte in bytes {
        match *byte {
            b'"' => out.push_str("\\22"),
            b'\\' => out.push_str("\\5C"),
            0x20..=0x7E => out.push(*byte as char),
            _ => {
                let _ = write!(out, "\\{byte:02X}");
            }
        }
    }
    out.push_str("\\00\"");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use man_frontend::parse_program;

    fn ir(src: &str) -> String {
        let (program, diags) = parse_program(src);
        assert!(diags.is_empty(), "解析诊断: {diags:#?}");
        match generate(&program, "test.man") {
            Ok(text) => text,
            Err(diags) => panic!("代码生成失败: {diags:#?}"),
        }
    }

    fn err_codes(src: &str) -> Vec<&'static str> {
        let (program, _) = parse_program(src);
        match generate(&program, "test.man") {
            Ok(_) => Vec::new(),
            Err(diags) => diags.iter().map(|d| d.code).collect(),
        }
    }

    #[test]
    fn hello_world_ir() {
        let text = ir("print \"Hello Man\"\n");
        assert!(text.contains("define i32 @main()"));
        assert!(text.contains("call i32 @puts(ptr @.str.0)"), "{text}");
    }

    #[test]
    fn print_integer_uses_printf() {
        let text = ir("print 42\n");
        assert!(text.contains("declare i32 @printf(ptr, ...)"), "{text}");
        assert!(
            text.contains("call i32 (ptr, ...) @printf(ptr @.str.0, i64 42)"),
            "{text}"
        );
    }

    #[test]
    fn let_uses_alloca_and_store() {
        let text = ir("let x = 7\nprint x\n");
        assert!(text.contains("%x.addr.0 = alloca i64"), "{text}");
        assert!(text.contains("store i64 7, ptr %x.addr.0"), "{text}");
        assert!(text.contains("load i64, ptr %x.addr.0"), "{text}");
    }

    #[test]
    fn allocas_are_hoisted_to_entry() {
        let text = ir("let x = 1\nlet y = 2\nprint x + y\n");
        let entry = text.find("entry:").unwrap();
        let first_alloca = text.find("alloca").unwrap();
        let first_store = text.find("store").unwrap();
        assert!(entry < first_alloca);
        assert!(first_alloca < first_store);
    }

    // ---------------------------------------------------------------- 检查

    #[test]
    fn addition_is_checked() {
        let text = ir("print 1 + 2\n");
        assert!(
            text.contains("declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64)"),
            "{text}"
        );
        assert!(
            text.contains("call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 1, i64 2)"),
            "{text}"
        );
        assert!(text.contains("declare void @exit(i32)"), "{text}");
        assert!(text.contains("unreachable"), "{text}");
    }

    #[test]
    fn subtraction_and_multiplication_are_checked() {
        let text = ir("print 5 - 3\nprint 4 * 2\n");
        assert!(text.contains("llvm.ssub.with.overflow.i64"), "{text}");
        assert!(text.contains("llvm.smul.with.overflow.i64"), "{text}");
    }

    #[test]
    fn division_checks_for_zero() {
        let text = ir("print 6 / 3\n");
        assert!(text.contains("icmp eq i64 3, 0"), "{text}");
        assert!(text.contains("sdiv i64 6, 3"), "{text}");
    }

    #[test]
    fn shift_amount_is_checked() {
        let text = ir("print 1 << 3\n");
        assert!(text.contains("icmp uge i64 3, 64"), "{text}");
        assert!(text.contains("shl i64 1, 3"), "{text}");
    }

    #[test]
    fn bitwise_ops_are_not_checked() {
        // 位运算不会溢出，不需要守卫
        let text = ir("print 1 & 3\n");
        assert!(!text.contains("llvm.s"), "{text}");
        assert!(text.contains("and i64 1, 3"), "{text}");
    }

    // ---------------------------------------------------------------- 控制流

    #[test]
    fn if_generates_branch_and_merge() {
        let text = ir("if 1 < 2 {\n    print 1\n}\n");
        assert!(text.contains("icmp slt i64 1, 2"), "{text}");
        assert!(text.contains("br i1 %"), "{text}");
        assert!(text.contains("if.then."), "{text}");
        assert!(text.contains("if.end."), "{text}");
    }

    #[test]
    fn if_else_has_two_targets() {
        let text = ir("if 1 < 2 {\n    print 1\n} else {\n    print 2\n}\n");
        assert!(text.contains("if.else."), "{text}");
        assert!(text.contains("label %if.else."), "{text}");
    }

    #[test]
    fn while_loop_blocks() {
        let text = ir("let mut i = 0\nwhile i < 3 {\n    i += 1\n}\n");
        assert!(text.contains("while.loop."), "{text}");
        assert!(text.contains("while.body."), "{text}");
        assert!(text.contains("while.end."), "{text}");
        assert!(text.contains("br label %while.loop."), "{text}");
    }

    #[test]
    fn for_loop_desugars_to_counter() {
        let text = ir("for i in 0..5 {\n    print i\n}\n");
        assert!(text.contains("for.loop."), "{text}");
        assert!(text.contains("for.step."), "{text}");
        assert!(text.contains("br label %for.step."), "{text}");
    }

    #[test]
    fn break_jumps_to_end() {
        let text = ir("while true {\n    break\n}\n");
        assert!(text.contains("br label %while.end."), "{text}");
    }

    #[test]
    fn continue_jumps_to_step_in_for() {
        let text = ir("for i in 0..5 {\n    continue\n}\n");
        assert!(text.contains("br label %for.step."), "{text}");
    }

    #[test]
    fn every_block_has_a_terminator() {
        let text = ir("if 1 < 2 {\n    print 1\n}\nprint 2\n");

        let mut in_body = false;
        let mut current: Vec<&str> = Vec::new();

        for line in text.lines() {
            if line.starts_with("define ") {
                in_body = true;
                continue;
            }
            if !in_body {
                continue;
            }
            if line == "}" {
                if !current.is_empty() {
                    assert!(has_terminator(&current), "末尾块缺少终结指令: {current:#?}");
                }
                current.clear();
                in_body = false;
                continue;
            }
            if line.ends_with(':') {
                if !current.is_empty() {
                    assert!(has_terminator(&current), "块缺少终结指令: {current:#?}");
                }
                current.clear();
            } else if !line.trim().is_empty() {
                current.push(line);
            }
        }
    }

    fn has_terminator(lines: &[&str]) -> bool {
        lines.iter().any(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("ret ") || trimmed.starts_with("br ") || trimmed == "unreachable"
        })
    }

    #[test]
    fn block_scoping_prevents_leaks() {
        let text = ir("if 1 < 2 {\n    let x = 1\n    print x\n}\nlet x = 2\nprint x\n");
        assert!(text.contains("x.addr.0"), "{text}");
        assert!(text.contains("x.addr.1"), "{text}");
    }

    // ---------------------------------------------------------------- 函数

    #[test]
    fn function_definition() {
        let text = ir("fn add a: i64, b: i64 -> i64 {\n    return a + b\n}\n");
        assert!(
            text.contains("define i64 @add(i64 %a.arg, i64 %b.arg)"),
            "{text}"
        );
        assert!(text.contains("store i64 %a.arg, ptr %a.addr.0"), "{text}");
        assert!(!text.contains("declare i64 @add"), "{text}");
    }

    #[test]
    fn call_site() {
        let text = ir("fn add a: i64, b: i64 -> i64 {\n    return a + b\n}\nprint add 1, 2\n");
        assert!(text.contains("call i64 @add(i64 1, i64 2)"), "{text}");
    }

    #[test]
    fn recursion_needs_no_declare() {
        let text = ir("fn spin n: i64 -> i64 {\n    return spin(n)\n}\n");
        assert!(text.contains("define i64 @spin(i64 %n.arg)"), "{text}");
        assert!(text.contains("call i64 @spin(i64 %"), "{text}");
        assert!(!text.contains("declare i64 @spin"), "{text}");
    }

    #[test]
    fn mutual_recursion() {
        let text = ir(
            "fn a x: i64 -> i64 {\n    return b(x)\n}\nfn b x: i64 -> i64 {\n    return a(x)\n}\n",
        );
        assert!(text.contains("define i64 @a(i64 %x.arg)"), "{text}");
        assert!(text.contains("define i64 @b(i64 %x.arg)"), "{text}");
        let call_b = text.find("call i64 @b(i64 %").unwrap();
        let define_b = text.find("define i64 @b").unwrap();
        assert!(call_b < define_b, "对 b 的调用出现在 b 的定义之前:\n{text}");
    }

    #[test]
    fn void_function_returns_void() {
        let text = ir("fn ping {\n}\n");
        assert!(text.contains("define void @ping()"), "{text}");
        assert!(text.contains("ret void"), "{text}");
    }

    #[test]
    fn bool_function_returns_i1() {
        let text = ir("fn is_even n: i64 -> bool {\n    return n % 2 == 0\n}\n");
        assert!(text.contains("define i1 @is_even(i64 %n.arg)"), "{text}");
        assert!(text.contains("ret i1 %"), "{text}");
        assert!(text.contains("icmp eq i64"), "{text}");
    }

    #[test]
    fn bool_call_in_condition() {
        let text =
            ir("fn is_even n: i64 -> bool {\n    return n % 2 == 0\n}\nif is_even 4 {\n    print 1\n}\n");
        assert!(text.contains("call i1 @is_even(i64 4)"), "{text}");
        assert!(text.contains("br i1 %"), "{text}");
    }

    // ---------------------------------------------------------------- 打印

    #[test]
    fn interpolation_becomes_a_format_string() {
        let text = ir("let a = 1\nprint \"x = @a\"\n");
        assert!(text.contains("c\"x = %lld\\0A\\00\""), "{text}");
    }

    #[test]
    fn literal_percent_in_format_string_is_escaped() {
        let text = ir("let a = 1\nprint \"50% @a\"\n");
        assert!(text.contains("c\"50%% %lld\\0A\\00\""), "{text}");
    }

    #[test]
    fn multiple_interpolations_become_multiple_args() {
        let text = ir("let a = 1\nlet b = 2\nprint \"@a + @b\"\n");
        assert!(text.contains("c\"%lld + %lld\\0A\\00\""), "{text}");
    }

    #[test]
    fn string_variable_and_percent_s() {
        let text = ir("let who = \"Man\"\nprint \"hi @who\"\n");
        assert!(text.contains("alloca ptr"), "{text}");
        assert!(
            text.contains("store ptr @.str.0, ptr %who.addr.0"),
            "{text}"
        );
        assert!(text.contains("c\"hi %s\\0A\\00\""), "{text}");
    }

    #[test]
    fn print_string_variable_uses_puts() {
        let text = ir("let s = \"hi\"\nprint s\n");
        assert!(text.contains("call i32 @puts(ptr %"), "{text}");
    }

    #[test]
    fn non_ascii_is_hex_escaped() {
        let text = ir("print \"你好\"\n");
        assert!(
            text.contains("[7 x i8] c\"\\E4\\BD\\A0\\E5\\A5\\BD\\00\""),
            "{text}"
        );
    }

    #[test]
    fn same_string_is_interned_once() {
        let text = ir("print \"x\"\nprint \"x\"\n");
        assert_eq!(text.matches("@.str.0 =").count(), 1, "{text}");
        assert!(!text.contains("@.str.1"), "{text}");
    }

    #[test]
    fn statements_after_return_are_dropped() {
        let text = ir("fn main -> i32 {\n    return 1\n    print \"never\"\n}\n");
        assert!(text.contains("ret i32 1"));
        assert!(!text.contains("puts"), "return 之后的语句不该生成: {text}");
    }

    #[test]
    fn string_equality_is_byte_wise() {
        let text = ir("if \"abc\" == \"abc\" {\n    print 1\n}\n");
        assert!(text.contains("streq.loop."), "{text}");
        assert!(text.contains("load i8, ptr"), "{text}");
        assert!(!text.contains("strcmp"), "不该依赖 strcmp:\n{text}");
    }

    #[test]
    fn string_inequality_is_the_negation() {
        let text = ir("if \"a\" != \"b\" {\n    print 1\n}\n");
        assert!(text.contains("xor i1 %"), "{text}");
    }

    #[test]
    fn mixed_comparison_still_uses_icmp_for_integers() {
        let text = ir("if 1 == 2 {\n    print 1\n}\n");
        assert!(text.contains("icmp eq i64 1, 2"), "{text}");
        assert!(!text.contains("streq."), "{text}");
    }

    // ---------------------------------------------------------------- 指针（v0.2 第 1 步）

    #[test]
    fn address_of_uses_the_slot_pointer() {
        let text = ir("let x = 1\nlet p = &x\n");
        assert!(text.contains("%p.addr.1 = alloca ptr"), "{text}");
        assert!(
            text.contains("store ptr %x.addr.0, ptr %p.addr.1"),
            "{text}"
        );
    }

    #[test]
    fn pointer_parameter_is_ptr() {
        let text = ir("fn probe p: *i64 -> i64 {\n    return 1\n}\n");
        assert!(text.contains("define i64 @probe(ptr %p.arg)"), "{text}");
        assert!(text.contains("%p.addr.0 = alloca ptr"), "{text}");
        assert!(text.contains("store ptr %p.arg, ptr %p.addr.0"), "{text}");
    }

    #[test]
    fn pointer_is_passed_to_call() {
        let text = ir(
            "fn probe p: *i64 -> i64 {\n    return 1\n}\nlet x = 1\nlet p = &x\nprint probe(p)\n",
        );
        assert!(text.contains("call i64 @probe(ptr %"), "{text}");
    }

    #[test]
    fn null_is_the_llvm_null_constant() {
        let text = ir("let p: *i64 = null\n");
        assert!(text.contains("store ptr null, ptr %p.addr.0"), "{text}");
    }

    #[test]
    fn pointer_comparison_uses_icmp_on_ptr() {
        let text = ir("let p: *i64 = null\nif p == null {\n    print 1\n}\n");
        assert!(text.contains("icmp eq ptr"), "{text}");
        assert!(!text.contains("icmp eq i64"), "{text}");
    }

    #[test]
    fn pointer_inequality_uses_ne() {
        let text = ir("let x = 1\nlet p = &x\nif p != null {\n    print 1\n}\n");
        assert!(text.contains("icmp ne ptr"), "{text}");
    }

    #[test]
    fn unsafe_block_generates_the_same_code_as_a_plain_block() {
        // `unsafe` 只影响语义层允许做什么，不改变生成的指令
        let with_unsafe = ir("unsafe {\n    print 1\n}\n");
        let without = ir("{\n    print 1\n}\n");

        let extract = |text: &str| -> String {
            text.lines()
                .filter(|line| line.contains("call i32 (ptr, ...) @printf"))
                .collect::<Vec<_>>()
                .join("\n")
        };

        assert_eq!(extract(&with_unsafe), extract(&without), "{with_unsafe}");
        assert!(
            with_unsafe.contains("call i32 (ptr, ...) @printf"),
            "{with_unsafe}"
        );
    }

    #[test]
    fn deref_loads_through_the_pointer() {
        let text = ir("let x = 1\nlet p = &x\nunsafe {\n    let v = *p\n    print v\n}\n");
        assert!(text.contains("load i64, ptr %"), "{text}");
    }

    #[test]
    fn deref_checks_for_null_before_loading() {
        let text = ir("let x = 1\nlet p = &x\nunsafe {\n    let v = *p\n}\n");
        assert!(text.contains("icmp eq ptr %"), "{text}");
        assert!(text.contains("trap."), "{text}");
        assert!(text.contains("call void @exit(i32 1)"), "{text}");
    }

    #[test]
    fn null_deref_message_is_embedded() {
        let text = ir("let x = 1\nlet p = &x\nunsafe {\n    let v = *p\n}\n");
        // "空指针解引用\n" 的 UTF-8 十六进制转义
        assert!(
            text.contains(
                "\\E7\\A9\\BA\\E6\\8C\\87\\E9\\92\\88\\E8\\A7\\A3\\E5\\BC\\95\\E7\\94\\A8"
            ),
            "{text}"
        );
    }

    #[test]
    fn write_through_pointer_stores_through_it() {
        let text = ir("let mut x = 1\nlet p = &x\nunsafe {\n    *p = 9\n}\n");
        assert!(text.contains("store i64 9, ptr %"), "{text}");
    }

    #[test]
    fn write_through_pointer_checks_for_null() {
        let text = ir("let mut x = 1\nlet p = &x\nunsafe {\n    *p = 9\n}\n");
        assert!(text.contains("icmp eq ptr %"), "{text}");
        assert!(text.contains("call void @exit(i32 1)"), "{text}");
    }

    #[test]
    fn compound_write_loads_first() {
        let text = ir("let mut x = 1\nlet p = &x\nunsafe {\n    *p += 2\n}\n");
        assert!(text.contains("load i64, ptr %"), "{text}");
        assert!(text.contains("llvm.sadd.with.overflow.i64"), "{text}");
    }

    #[test]
    fn integer_to_pointer_uses_inttoptr() {
        let text = ir("unsafe {\n    let p = 4096 as *i64\n}\n");
        assert!(text.contains("inttoptr i64 4096 to ptr"), "{text}");
    }

    #[test]
    fn pointer_to_integer_uses_ptrtoint() {
        let text = ir("let x = 1\nunsafe {\n    let a = &x as i64\n}\n");
        assert!(text.contains("ptrtoint ptr %x.addr.0 to i64"), "{text}");
    }

    #[test]
    fn deref_checks_alignment_before_loading() {
        let text = ir("unsafe {\n    let p = 9 as *i64\n    let v = *p\n}\n");
        // 9 & 7 = 1 ≠ 0 → 对齐错误
        assert!(text.contains("and i64 %"), "{text}");
        assert!(text.contains("icmp ne i64"), "{text}");
        assert!(text.contains("load i64, ptr %"), "{text}");
    }

    #[test]
    fn pointer_arithmetic_has_no_inbounds() {
        let text = ir("let x = 1\nlet p = &x\nunsafe {\n    let q = p + 1\n}\n");
        assert!(text.contains("getelementptr i64, ptr %"), "{text}");
        // inbounds 对 MMIO 地址是未定义行为，绝不能出现
        assert!(!text.contains("getelementptr inbounds i64"), "{text}");
    }

    #[test]
    fn pointer_arithmetic_scales_by_element_type() {
        let b = ir("let x = 1\nlet p = &x\nunsafe {\n    let q = p as *u8 + 3\n}\n");
        assert!(b.contains("getelementptr i8, ptr %"), "{b}");
    }

    #[test]
    fn pointer_subtraction_negates_the_index() {
        let text = ir("let x = 1\nlet p = &x\nunsafe {\n    let q = p - 1\n}\n");
        assert!(text.contains("sub i64 0, 1"), "{text}");
        assert!(text.contains("getelementptr i64, ptr %"), "{text}");
    }

    // ---------------------------------------------------------------- 结构体（v0.3）

    #[test]
    fn struct_type_is_declared_in_the_module() {
        let text = ir("struct Point {\n    x: i64,\n    y: i64,\n}\nlet p = Point(1, 2)\n");
        assert!(text.contains("%Point = type { i64, i64 }"), "{text}");
    }

    #[test]
    fn construction_uses_insertvalue() {
        let text = ir("struct Point {\n    x: i64,\n    y: i64,\n}\nlet p = Point(1, 2)\n");
        assert!(
            text.contains("insertvalue %Point undef, i64 1, 0"),
            "{text}"
        );
        assert!(text.contains("insertvalue %Point %"), "{text}");
    }

    #[test]
    fn field_read_uses_gep_and_load() {
        let text =
            ir("struct Point {\n    x: i64,\n    y: i64,\n}\nlet p = Point(1, 2)\nprint p.y\n");
        assert!(
            text.contains("getelementptr %Point, ptr %p.addr.0, i32 0, i32 1"),
            "{text}"
        );
        assert!(text.contains("load i64, ptr %"), "{text}");
    }

    #[test]
    fn field_write_stores_through_the_field_address() {
        let text =
            ir("struct Box2 {\n    x: i64,\n    y: i64,\n}\nlet mut p = Box2(1, 2)\np.y = 9\n");
        assert!(
            text.contains("getelementptr %Box2, ptr %p.addr.0, i32 0, i32 1"),
            "{text}"
        );
        assert!(text.contains("store i64 9, ptr %"), "{text}");
    }

    #[test]
    fn struct_parameter_is_passed_as_an_aggregate() {
        let text = ir("struct Point {\n    x: i64,\n    y: i64,\n}\nfn sum_point p: Point -> i64 {\n    return p.x + p.y\n}\nlet a = Point(1, 2)\nprint sum_point(a)\n");
        assert!(
            text.contains("define i64 @sum_point(%Point %p.arg)"),
            "{text}"
        );
        assert!(text.contains("call i64 @sum_point(%Point %"), "{text}");
    }

    #[test]
    fn struct_can_be_constructed_at_the_call_site() {
        let text = ir("struct Point {\n    x: i64,\n}\nfn take p: Point -> i64 {\n    return p.x\n}\nprint take(Point(7))\n");
        assert!(
            text.contains("insertvalue %Point undef, i64 7, 0"),
            "{text}"
        );
    }

    #[test]
    fn index_uses_plain_gep() {
        let text = ir("let mut x = 1\nlet p = &x\nunsafe {\n    print p[1]\n}\n");
        assert!(text.contains("getelementptr i64, ptr %"), "{text}");
        assert!(!text.contains("getelementptr inbounds i64"), "{text}");
    }

    #[test]
    fn index_write_stores_through_gep() {
        let text = ir("let mut x = 1\nlet p = &x\nunsafe {\n    p[2] = 9\n}\n");
        assert!(text.contains("getelementptr i64, ptr %"), "{text}");
        assert!(text.contains("store i64 9, ptr %"), "{text}");
    }

    #[test]
    fn size_of_is_an_llvm_constant_expression() {
        let text = ir("struct P {\n    x: i64,\n    y: i64,\n}\nprint size_of(P)\n");
        assert!(text.contains("getelementptr %P, ptr null, i32 1"), "{text}");
        assert!(text.contains("ptrtoint ptr %"), "{text}");
    }

    #[test]
    fn offset_of_points_at_the_field() {
        let text = ir("struct P {\n    x: i64,\n    y: i64,\n}\nprint offset_of(P, y)\n");
        assert!(
            text.contains("getelementptr %P, ptr null, i32 0, i32 1"),
            "{text}"
        );
    }

    #[test]
    fn logical_and_short_circuits() {
        let text = ir("let p: *i64 = null\nunsafe {\n    if p != null && *p == 1 {\n        print 1\n    }\n}\n");
        // 必须在 && 处产生分支，而不是一条 and 指令
        assert!(text.contains("and.rhs."), "{text}");
        assert!(text.contains("and.end."), "{text}");
        assert!(!text.contains("= and i1"), "{text}");
    }

    #[test]
    fn logical_or_short_circuits() {
        let text = ir("let p: *i64 = null\nunsafe {\n    if p == null || *p == 1 {\n        print 1\n    }\n}\n");
        assert!(text.contains("or.rhs."), "{text}");
        assert!(!text.contains("= or i1"), "{text}");
    }

    #[test]
    fn unsigned_field_uses_unsigned_instructions() {
        let text = ir("struct F {\n    v: u64,\n}\nlet f = F(0)\nif f.v > 1 {\n    print 1\n}\nprint f.v / 2\nprint f.v >> 1\n");
        assert!(text.contains("icmp ugt i64"), "{text}");
        assert!(text.contains("udiv i64"), "{text}");
        assert!(text.contains("lshr i64"), "{text}");
        // 不能退化回有符号指令
        assert!(!text.contains("icmp sgt i64"), "{text}");
        assert!(!text.contains("sdiv i64"), "{text}");
    }

    #[test]
    fn signed_field_still_uses_signed_instructions() {
        let text = ir("struct F {\n    v: i64,\n}\nlet f = F(0)\nif f.v > 1 {\n    print 1\n}\nprint f.v / 2\n");
        assert!(text.contains("icmp sgt i64"), "{text}");
        assert!(text.contains("sdiv i64"), "{text}");
    }

    #[test]
    fn alignment_mask_follows_the_struct_alignment() {
        // u32 字段的结构体对齐 4 → 掩码 3
        let word = ir("struct Word {\n    v: u32,\n}\nfn f p: *Word -> i64 {\n    unsafe {\n        return (*p).v as i64\n    }\n}\n");
        assert!(word.contains("and i64 %"), "{word}");
        assert!(word.contains(", 3"), "u32 的掩码应该是 3:\n{word}");

        // 全是 u8 的结构体对齐 1 → 不做对齐检查（任何地址都合法）
        let bytes = ir("struct B {\n    a: u8,\n}\nfn f p: *B -> i64 {\n    unsafe {\n        return (*p).a as i64\n    }\n}\n");
        assert!(
            !bytes.contains("指针对齐"),
            "对齐 1 不该生成对齐守卫:\n{bytes}"
        );
    }

    #[test]
    fn deref_uses_the_pointee_width() {
        let text = ir("struct B {\n    x: i64,\n}\nlet b = B(1)\nunsafe {\n    let bytes = &b as *u8\n    print *bytes\n}\n");
        assert!(text.contains("load i8, ptr"), "{text}");
        assert!(text.contains("zext i8"), "{text}");
    }

    #[test]
    fn u8_deref_has_no_alignment_check() {
        // 指向 u8 的指针不受对齐约束
        let text = ir("struct B {\n    x: i64,\n}\nlet b = B(1)\nunsafe {\n    let p = &b as *u8\n    print *(p + 1)\n}\n");
        assert!(!text.contains("and i64 %"), "{text}");
    }

    #[test]
    fn struct_can_be_returned_and_stored() {
        let text = ir("struct P {\n    x: i64,\n}\nfn make -> P {\n    return P(7)\n}\nlet p = make()\nprint p.x\n");
        assert!(text.contains("define %P @make()"), "{text}");
        assert!(text.contains("call %P @make()"), "{text}");
        assert!(text.contains("ret %P %"), "{text}");
    }

    #[test]
    fn struct_return_works_through_a_parameter() {
        let text = ir("struct P {\n    x: i64,\n}\nfn bump v: P -> P {\n    return P(v.x + 1)\n}\nlet a = bump(P(1))\nprint a.x\n");
        assert!(text.contains("define %P @bump(%P %v.arg)"), "{text}");
        assert!(text.contains("call %P @bump(%P %"), "{text}");
    }

    #[test]
    fn narrow_scalar_parameters_are_widened_at_entry() {
        let text = ir("fn take v: u32 -> i64 {\n    return v\n}\nprint take(7)\n");
        assert!(text.contains("define i64 @take(i32 %v.arg)"), "{text}");
        assert!(text.contains("zext i32 %v.arg to i64"), "{text}");
        assert!(text.contains("trunc i64 7 to i32"), "{text}");
    }

    #[test]
    fn narrow_return_types_work() {
        let text = ir("fn mask v: u8 -> u8 {\n    return v\n}\nprint mask(200)\n");
        assert!(text.contains("define i8 @mask(i8 %v.arg)"), "{text}");
        assert!(text.contains("ret i8 %"), "{text}");
        assert!(text.contains("zext i8 %"), "{text}");
    }

    #[test]
    fn field_write_uses_the_field_width() {
        // 硬写 8 字节会踩坏相邻字段——这是内存破坏，不是小问题
        let text = ir("struct R {\n    a: u32,\n    b: u32,\n}\nlet mut r = R(0, 0)\nr.a = 7\n");
        assert!(text.contains("store i32"), "{text}");
        assert!(
            !text.contains("store i64"),
            "不该用 i64 覆盖 u32 字段:\n{text}"
        );
    }

    #[test]
    fn volatile_block_returns_count_as_returns() {
        let text = ir("fn f p: *i64 -> i64 {\n    unsafe {\n        volatile {\n            return *p\n        }\n    }\n}\n");
        assert!(text.contains("load volatile"), "{text}");
    }

    #[test]
    fn void_function_call_is_a_statement() {
        let text = ir("struct R {\n    x: i64,\n}\nfn poke p: *R, v: i64 {\n    unsafe {\n        (*p).x = v\n    }\n}\nlet mut r = R(0)\nlet q = &r\npoke(q, 7)\nprint r.x\n");
        assert!(text.contains("call void @poke("), "{text}");
        assert!(text.contains("define void @poke("), "{text}");
    }

    #[test]
    fn unsupported_constructs_report_e0300() {
        assert_eq!(err_codes("let x = 1.5\n"), vec!["E0300"]);
        assert_eq!(err_codes("let b = 1 < 2\n"), vec!["E0300"]);
        assert!(err_codes("let a = 1\nprint \"x = @a\"\n").is_empty());
        assert!(err_codes("let s = \"hi\"\nprint s\n").is_empty());
    }
}
