//! 语法测试：以垂直切片为准（`docs/l1/slice-design.md` §1）。

use l_frontend::ast::*;
use l_frontend::parse;

const SLICE: &str = r#"
use uart::init
use uart::put

#[entry]
fn _start() ! {
    init()
    put('M')
    loop {}
}

#[panic_handler]
fn on_panic(info: &PanicInfo) ! {
    let _ = info
    loop {}
}

#[naked]
fn context_switch(old: *mut u32, new: *const u32) {
    unsafe { asm!("nop") }
}
"#;

const UART: &str = r#"
const COM1: u16 = 0x3F8

fn init() {
    unsafe { asm!("outb $0, $1", in(reg) 0x3F9u16, in(reg) 0u8) }
}

fn put(ch: char) {
    while !tx_ready() { }
    unsafe { asm!("outb $0, $1", in(reg) COM1, in(reg) ch as u8) }
}

fn tx_ready() bool {
    status & 0x20 != 0
}
"#;

fn parse_ok(src: &str) -> Program {
    let out = parse(src);
    assert!(out.diags.is_empty(), "不该有诊断:\n{:#?}", out.diags);
    out.program
}

fn codes(src: &str) -> Vec<&'static str> {
    parse(src).diags.iter().map(|d| d.code).collect()
}

fn program_items(p: &Program) -> &[Item] {
    &p.items
}

// ---------------------------------------------------------------- 切片

#[test]
fn slice_parses_without_diagnostics() {
    let p = parse_ok(SLICE);
    assert_eq!(program_items(&p).len(), 5, "2 use + 3 fn");
}

#[test]
fn uart_library_parses() {
    let p = parse_ok(UART);
    assert_eq!(program_items(&p).len(), 4, "1 const + 3 fn");
}

#[test]
fn entry_attribute_is_attached() {
    let p = parse_ok(SLICE);
    let Item::Fn(f) = &program_items(&p)[2] else {
        panic!("第 3 项应该是函数");
    };
    assert_eq!(f.name, "_start");
    assert_eq!(f.attrs.len(), 1);
    assert_eq!(f.attrs[0].name, "entry");
}

#[test]
fn never_return_type() {
    let p = parse_ok(SLICE);
    let Item::Fn(f) = &program_items(&p)[2] else {
        panic!()
    };
    assert_eq!(f.ret, Some(Type::Never));
}

#[test]
fn no_return_type_means_unit() {
    let p = parse_ok(SLICE);
    let Item::Fn(f) = &program_items(&p)[4] else {
        panic!()
    };
    assert_eq!(f.name, "context_switch");
    assert_eq!(f.ret, None);
}

#[test]
fn raw_pointer_params() {
    let p = parse_ok(SLICE);
    let Item::Fn(f) = &program_items(&p)[4] else {
        panic!()
    };
    assert_eq!(
        f.params[0].ty,
        Type::Ptr {
            mutable: true,
            inner: Box::new(Type::Scalar(ScalarTy::U32))
        }
    );
    assert_eq!(
        f.params[1].ty,
        Type::Ptr {
            mutable: false,
            inner: Box::new(Type::Scalar(ScalarTy::U32))
        }
    );
}

#[test]
fn reference_parameter() {
    let p = parse_ok(SLICE);
    let Item::Fn(f) = &program_items(&p)[3] else {
        panic!()
    };
    assert_eq!(
        f.params[0].ty,
        Type::Ref {
            mutable: false,
            inner: Box::new(Type::Named("PanicInfo".into()))
        }
    );
}

#[test]
fn use_paths() {
    let p = parse_ok(SLICE);
    let Item::Use(u) = &program_items(&p)[0] else {
        panic!()
    };
    assert_eq!(u.path, vec!["uart".to_string(), "init".to_string()]);
}

#[test]
fn const_declaration() {
    let p = parse_ok(UART);
    let Item::Const(c) = &program_items(&p)[0] else {
        panic!()
    };
    assert_eq!(c.name, "COM1");
    assert_eq!(c.ty, Type::Scalar(ScalarTy::U16));
    assert!(matches!(c.value, Expr::Int { value: 0x3F8, .. }));
}

#[test]
fn asm_with_operands() {
    let p = parse_ok(UART);
    let Item::Fn(f) = &program_items(&p)[1] else {
        panic!()
    };
    // `unsafe { asm!(...) }` 是函数最后一条语句；asm 是那个 unsafe 块的尾表达式
    let Some(Stmt::Unsafe { body, .. }) = f.body.stmts.last() else {
        panic!("应该是 unsafe 尾语句: {:#?}", f.body);
    };
    let Some(Expr::Asm(asm)) = &body.tail else {
        panic!("应该是 asm 尾表达式: {:#?}", body);
    };
    assert_eq!(asm.template, "outb $0, $1");
    assert_eq!(asm.operands.len(), 2);
    assert!(matches!(asm.operands[0], AsmOperand::In { .. }));
}

#[test]
fn call_and_loop_statements() {
    let p = parse_ok(SLICE);
    let Item::Fn(f) = &program_items(&p)[2] else {
        panic!()
    };
    // 带分号的调用是 `Semi`（值被丢弃，语义层会检查"是否该用返回值"）
    assert!(matches!(f.body.stmts[0], Stmt::Semi(Expr::Call { .. })));
    assert!(matches!(f.body.stmts[2], Stmt::Loop { .. }));
}

#[test]
fn let_wild_pattern() {
    let p = parse_ok(SLICE);
    let Item::Fn(f) = &program_items(&p)[3] else {
        panic!()
    };
    let Stmt::Let { pat, .. } = &f.body.stmts[0] else {
        panic!()
    };
    assert_eq!(*pat, Pat::Wild);
}

#[test]
fn while_with_negation() {
    let p = parse_ok(UART);
    let Item::Fn(f) = &program_items(&p)[2] else {
        panic!()
    };
    let Stmt::While { cond, .. } = &f.body.stmts[0] else {
        panic!("应该是 while: {:#?}", f.body.stmts);
    };
    assert!(matches!(cond, Expr::Unary { op: UnOp::Not, .. }));
}

#[test]
fn cast_expression() {
    let p = parse_ok(UART);
    let Item::Fn(f) = &program_items(&p)[2] else {
        panic!()
    };
    // asm!(..., in(reg) ch as u8) 里的 cast（unsafe 块尾 → asm 尾）
    let Some(Stmt::Unsafe { body, .. }) = f.body.stmts.last() else {
        panic!("{:#?}", f.body)
    };
    let Some(Expr::Asm(asm)) = &body.tail else {
        panic!("{:#?}", body)
    };
    let AsmOperand::In { expr, .. } = &asm.operands[1] else {
        panic!()
    };
    assert!(matches!(
        expr,
        Expr::Cast {
            ty: Type::Scalar(ScalarTy::U8),
            ..
        }
    ));
}

// ---------------------------------------------------------------- 错误

#[test]
fn stray_top_level_token_is_reported() {
    assert_eq!(codes("12345\n"), vec!["E-PARSE-ITEM"]);
}

#[test]
fn unknown_asm_constraint_is_reported() {
    let src = r#"fn f() { asm!("nop", weird(reg) x) }"#;
    assert_eq!(codes(src), vec!["E-PARSE-ASM-CONSTRAINT"]);
}

#[test]
fn asm_placeholder_out_of_range_is_reported() {
    let src = r#"fn f() { asm!("outb $0, $1") }"#;
    assert_eq!(codes(src), vec!["E-PARSE-ASM-PLACEHOLDER"]);
}

#[test]
fn missing_paren_recovers_with_one_diagnostic() {
    // 一个手误只报一条，不雪崩
    let src = "fn f( {\n}\n";
    let got = codes(src);
    assert!(!got.is_empty());
    assert!(got.len() <= 2, "诊断雪崩了: {got:?}");
}

#[test]
fn slice_type_parses_to_slice_node() {
    // L8：`[T]` 是切片类型（`[T; N]` 才是数组）；HIR 层会显式拒绝（E-UNSUPPORTED），
    // 但 parser 必须认出来，否则用户只会看到莫名其妙的语法错。
    let p = parse_ok("fn f(xs: &[i64]) i64 {\n    return 0\n}\n");
    let Item::Fn(f) = &program_items(&p)[0] else {
        panic!("expected fn");
    };
    let Type::Ref { inner, .. } = &f.params[0].ty else {
        panic!("expected &[i64], got {:?}", f.params[0].ty);
    };
    let Type::Slice { elem } = inner.as_ref() else {
        panic!("expected slice inner, got {:?}", inner);
    };
    assert_eq!(**elem, Type::Scalar(ScalarTy::I64));
}

#[test]
fn generic_type_application_parses_to_generic_node() {
    // L8c G1：`Result<i64, i64>` 先解析成 Generic 节点（语义留给 HIR，会显式报未实现）
    let p = parse_ok("fn f(r: Result<i64, i64>) i64 {\n    return 0\n}\n");
    let Item::Fn(f) = &program_items(&p)[0] else {
        panic!("expected fn");
    };
    let Type::Generic { name, args } = &f.params[0].ty else {
        panic!("expected generic type, got {:?}", f.params[0].ty);
    };
    assert_eq!(name, "Result");
    assert_eq!(args.len(), 2);
    assert_eq!(args[0], Type::Scalar(ScalarTy::I64));
    assert_eq!(args[1], Type::Scalar(ScalarTy::I64));
}

#[test]
fn struct_type_params_are_recorded_in_ast() {
    // 语法先认 `<T>`；resolver 负责显式报"用户自定义泛型未实现"（不静默）
    let p = parse_ok("struct Foo<T> {\n    x: i64,\n}\n");
    let Item::Struct(s) = &program_items(&p)[0] else {
        panic!("expected struct");
    };
    // GL-04b：TypeParam { name, bounds, span }；无约束 `<T>` → bounds 空
    assert_eq!(s.type_params.len(), 1);
    assert_eq!(s.type_params[0].name, "T");
    assert!(s.type_params[0].bounds.is_empty());
}

#[test]
fn trait_decl_parses_method_signatures_with_receivers() {
    // D65 语法先落地：trait 只有方法签名，接收者三形态 self / &self / &mut self。
    let p = parse_ok(
        "trait Shape {\n    fn area(&self) i64\n    fn bump(&mut self, d: i64)\n    fn take(self) i64\n}\n",
    );
    let Item::Trait(t) = &program_items(&p)[0] else {
        panic!("expected trait");
    };
    assert_eq!(t.name, "Shape");
    assert_eq!(t.methods.len(), 3);
    assert_eq!(t.methods[0].name, "area");
    assert_eq!(t.methods[0].receiver, Some(Receiver::Ref));
    assert_eq!(t.methods[0].ret, Some(Type::Scalar(ScalarTy::I64)));
    assert_eq!(t.methods[1].receiver, Some(Receiver::RefMut));
    assert_eq!(t.methods[1].params.len(), 1);
    assert_eq!(t.methods[2].receiver, Some(Receiver::Value));
}

#[test]
fn impl_block_parses_trait_and_inherent_forms() {
    // D65：`impl Trait for T` 与 `impl T`（固有）都先解析成 AST。
    let p = parse_ok(
        "struct Circle {\n    r: i64,\n}\nimpl Shape for Circle {\n    fn area(&self) i64 {\n        return self.r\n    }\n}\nimpl Circle {\n    fn new(r: i64) Circle {\n        return Circle(r)\n    }\n}\n",
    );
    let items = program_items(&p);
    let Item::Impl(i) = &items[1] else {
        panic!("expected impl, got {:?}", items[1]);
    };
    assert_eq!(i.trait_name.as_deref(), Some("Shape"));
    assert_eq!(i.self_ty, Type::Named("Circle".to_string()));
    assert_eq!(i.methods.len(), 1);
    assert_eq!(i.methods[0].name, "area");
    assert_eq!(i.methods[0].receiver, Some(Receiver::Ref));

    let Item::Impl(inherent) = &items[2] else {
        panic!("expected inherent impl");
    };
    assert!(inherent.trait_name.is_none());
    assert_eq!(inherent.methods[0].name, "new");
    assert_eq!(inherent.methods[0].receiver, None);
}

#[test]
fn impl_const_fn_parses_is_const() {
    // 2027-01-02 GL-11a：`impl` 内 `const fn` 方法（接收者方法）。
    let p = parse_ok(
        "struct P {\n    a: i64,\n}\nimpl P {\n    const fn get(&self) i64 {\n        return self.a\n    }\n    fn plain(&self) i64 {\n        return 0\n    }\n}\n",
    );
    let items = program_items(&p);
    let Item::Impl(imp) = &items[1] else {
        panic!("expected impl, got {:?}", items[1]);
    };
    assert!(imp.methods[0].is_const, "`const fn` 方法应标记 is_const");
    assert_eq!(imp.methods[0].receiver, Some(Receiver::Ref));
    assert!(!imp.methods[1].is_const, "普通方法不应标记 is_const");
}

#[test]
fn top_level_receiver_is_parsed_but_hir_rejects_it() {
    // parser 只负责认出来；顶层 `fn f(&self)` 的误用由 HIR 报错。
    let p = parse_ok("fn f(&self) i64 {\n    return 0\n}\n");
    let Item::Fn(f) = &program_items(&p)[0] else {
        panic!("expected fn");
    };
    assert_eq!(f.receiver, Some(Receiver::Ref));
}

#[test]
fn self_type_in_method_signature_parses_as_named() {
    // v1 只在 impl 里把 `Self` 当类型名；语法层先解析成 Named("Self")。
    let p = parse_ok(
        "struct Circle {\n    r: i64,\n}\nimpl Shape for Circle {\n    fn dup(&self) Self {\n        return Circle(self.r)\n    }\n}\n",
    );
    let items = program_items(&p);
    let Item::Impl(i) = &items[1] else {
        panic!("expected impl");
    };
    assert_eq!(i.methods[0].ret, Some(Type::Named("Self".to_string())));
}

#[test]
fn method_call_postfix_parses_as_method_call_not_field() {
    // D65 S2a：`recv.m(args)` 是方法调用；`recv.m`（不带括号）仍是字段。
    let p =
        parse_ok("fn f(x: i64) i64 {\n    g(1)\n    h.k(2)\n    let z = h.g\n    return x\n}\n");
    let Item::Fn(f) = &program_items(&p)[0] else {
        panic!("expected fn");
    };
    assert!(
        matches!(
            &f.body.stmts[1],
            Stmt::Semi(Expr::MethodCall { method, args, .. })
                if method == "k" && args.len() == 1
        ),
        "应该是方法调用: {:#?}",
        f.body.stmts[1]
    );
    let Stmt::Let {
        init: Some(init), ..
    } = &f.body.stmts[2]
    else {
        panic!("expected let: {:#?}", f.body.stmts[2]);
    };
    assert!(
        matches!(init, Expr::Field { name, .. } if name == "g"),
        "不带括号的 `.g` 必须是字段: {init:?}"
    );
}

#[test]
fn dyn_trait_type_parses_to_dyn_node() {
    // D67 S1：`dyn Trait` 类型语法先落地（语义 S2 接通）。
    let p = parse_ok("fn f(x: &dyn Shape) i64 {\n    return 0\n}\n");
    let Item::Fn(f) = &program_items(&p)[0] else {
        panic!("expected fn");
    };
    let Type::Ref { inner, .. } = &f.params[0].ty else {
        panic!("expected &dyn Shape, got {:?}", f.params[0].ty);
    };
    assert_eq!(
        **inner,
        Type::Dyn {
            trait_name: "Shape".to_string(),
            trait_args: Vec::new(),
        }
    );
}

#[test]
fn dyn_fn_type_parses_to_dyn_fn_node() {
    // D67 S3a：`dyn Fn(A) -> R` 类型语法先落地（语义 S3b/S3c 接通）。
    let p = parse_ok("fn use_cb(cb: &dyn Fn(i64) -> i64) i64 {\n    return 0\n}\n");
    let Item::Fn(f) = &program_items(&p)[0] else {
        panic!("expected fn");
    };
    let Type::Ref { inner, .. } = &f.params[0].ty else {
        panic!("expected &dyn Fn, got {:?}", f.params[0].ty);
    };
    let Type::DynFn { params, ret } = &**inner else {
        panic!("expected DynFn, got {:?}", inner);
    };
    assert_eq!(params, &vec![Type::Scalar(ScalarTy::I64)]);
    assert_eq!(**ret, Type::Scalar(ScalarTy::I64));
}

#[test]
fn stacked_attributes_on_a_function_parse() {
    // 第 148 轮（ISR-9）：handler 需要同时写 `#[unsafe(reason = "...")]` 与 `#[interrupt(0)]`。
    // 属性可以叠写（每行一个）；旧 parser 在第一个属性后不跳换行 → 第二个 `#` 报 E-PARSE-ITEM。
    let p = parse_ok(
        "#[unsafe(reason = \"单核：只用原子\")]\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n}\n",
    );
    let Item::Fn(f) = &program_items(&p)[0] else {
        panic!("expected fn");
    };
    let names: Vec<&str> = f.attrs.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["unsafe", "interrupt"],
        "两个属性都要保留：{names:?}"
    );
    let interrupt = f
        .attrs
        .iter()
        .find(|a| a.name == "interrupt")
        .expect("interrupt 属性");
    assert_eq!(interrupt.args.len(), 1, "interrupt 的向量号参数要保留");
    assert_eq!(interrupt.args[0].name, "0");
}

#[test]
fn expr_only_requires_exactly_one_complete_expression() {
    // 回归：旧 parse_expr_only 不检查尾随 token，`@{a += b}` 会被解析成 `a`，
    // `+= b` 被静默丢弃（输出 a 原值），是 P0 静默错误。
    use l_frontend::parser::parse_expr_only;

    assert!(parse_expr_only("a + b").is_some(), "普通表达式应通过");
    assert!(parse_expr_only("fact(6)").is_some(), "函数调用表达式应通过");
    assert!(parse_expr_only("(-7i64)").is_some(), "括号表达式应通过");
    assert!(
        parse_expr_only(" \n a + b \n ").is_some(),
        "首尾空白/换行应允许"
    );

    assert!(
        parse_expr_only("a += b").is_none(),
        "赋值是语句，不能当 @{{}} 表达式"
    );
    assert!(
        parse_expr_only("a = a + b").is_none(),
        "赋值是语句，不能当 @{{}} 表达式"
    );
    assert!(
        parse_expr_only("a b").is_none(),
        "尾随 token 不能被静默忽略"
    );
    assert!(parse_expr_only("let x = 1").is_none(), "let 是语句");
    assert!(
        parse_expr_only("if true { 1 } else { 2 }").is_none(),
        "if 目前是语句，不是 @{{}} 可用的表达式"
    );
}

#[test]
fn interpolation_rejects_assignment_and_trailing_tokens() {
    for bad in ["@{a += b}", "@{a = a + b}", "@{a b}"] {
        let src =
            format!("fn f() {{\n    let mut a = 1\n    let b = 2\n    print(\"{bad}\")\n}}\n");
        let diags = codes(&src);
        assert!(
            diags.contains(&"E-PARSE-EXPR"),
            "`{bad}` 必须报 E-PARSE-EXPR，实际诊断：{diags:?}"
        );
    }
}
