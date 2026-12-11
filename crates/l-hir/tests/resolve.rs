//! 名字解析与类型降级测试。

use l_frontend::parse;
use l_hir::{resolve, Callee, FakeLibraries, HirExprKind, HirStmt, LibraryIndex, NoLibraries};
use l_types::{Target, TyData};

fn run(src: &str) -> l_hir::ResolveResult {
    let parsed = parse(src);
    assert!(
        parsed.diags.is_empty(),
        "语法层不该有诊断: {:#?}",
        parsed.diags
    );
    resolve(&parsed.program, Target::X86_64, &NoLibraries)
}

fn run_with_libs(src: &str, libs: &dyn LibraryIndex) -> l_hir::ResolveResult {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    resolve(&parsed.program, Target::X86_64, libs)
}

fn codes(src: &str) -> Vec<&'static str> {
    let out = run(src);
    out.diags.iter().map(|d| d.code).collect()
}

fn ok(src: &str) -> l_hir::ResolveResult {
    let out = run(src);
    assert!(out.diags.is_empty(), "不该有诊断: {:#?}", out.diags);
    out
}

// ---------------------------------------------------------------- 类型降级

#[test]
fn scalar_types_lower() {
    let out = ok("fn f(a: u32, b: i64, c: bool) {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();

    assert!(matches!(
        out.types.data(f.params[0].ty),
        TyData::Int {
            signed: false,
            bits: 32
        }
    ));
    assert!(matches!(
        out.types.data(f.params[1].ty),
        TyData::Int {
            signed: true,
            bits: 64
        }
    ));
    assert!(matches!(out.types.data(f.params[2].ty), TyData::Bool));
}

#[test]
fn pointer_and_reference_types_lower() {
    let out = ok("fn f(p: *mut u32, r: &u8) {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();

    let TyData::Ptr { mutable, inner } = out.types.data(f.params[0].ty) else {
        panic!("应该是指针: {:?}", out.types.data(f.params[0].ty));
    };
    assert!(*mutable);
    assert!(matches!(
        out.types.data(*inner),
        TyData::Int { bits: 32, .. }
    ));

    assert!(matches!(out.types.data(f.params[1].ty), TyData::Ref { .. }));
}

#[test]
fn never_return_type() {
    let out = ok("fn f() ! {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    assert!(matches!(out.types.data(f.ret), TyData::Never));
}

#[test]
fn no_return_type_is_unit() {
    let out = ok("fn f() {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    assert!(matches!(out.types.data(f.ret), TyData::Unit));
}

#[test]
fn named_type_is_rejected_for_now() {
    // struct/enum 还没进类型表：必须明确报错，不能静默当别的类型
    assert_eq!(codes("fn f(x: PanicInfo) {\n}\n"), vec!["E-TYPE-UNKNOWN"]);
}

// ---------------------------------------------------------------- 局部变量

#[test]
fn locals_resolve_in_order() {
    let out = ok("fn f() {\n    let a = 1\n    let b = a\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();

    let HirStmt::Let { local: a, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let HirStmt::Let { init, .. } = &f.body.stmts[1] else {
        panic!()
    };
    let Some(init) = init else { panic!() };
    assert!(matches!(init.kind, HirExprKind::Local(l) if l == *a));
}

#[test]
fn undefined_name_is_reported() {
    assert_eq!(
        codes("fn f() {\n    let a = nope\n}\n"),
        vec!["E-RESOLVE-UNDEFINED"]
    );
}

#[test]
fn use_before_let_is_undefined() {
    // `let b = a` 在 `a` 之前：名字还不存在
    assert_eq!(
        codes("fn f() {\n    let b = a\n    let a = 1\n}\n"),
        vec!["E-RESOLVE-UNDEFINED"]
    );
}

#[test]
fn duplicate_local_is_reported() {
    assert_eq!(
        codes("fn f() {\n    let a = 1\n    let a = 2\n}\n"),
        vec!["E-RESOLVE-DUPLICATE"]
    );
}

#[test]
fn inner_scope_may_shadow() {
    // 内层块可以遮蔽外层（不是重复定义）
    ok("fn f() {\n    let a = 1\n    loop {\n        let a = 2\n    }\n}\n");
}

#[test]
fn parameters_are_in_scope() {
    let out = ok("fn f(a: i64) {\n    let b = a\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let Some(init) = init else { panic!() };
    assert!(matches!(init.kind, HirExprKind::Local(_)));
}

// ---------------------------------------------------------------- 函数与常量

#[test]
fn same_file_call_resolves() {
    let out = ok("fn g() {\n}\nfn f() {\n    g()\n    g()\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Semi(expr) = &f.body.stmts[0] else {
        panic!()
    };
    let HirExprKind::Call { callee, .. } = &expr.kind else {
        panic!()
    };
    assert!(matches!(callee, Callee::Fn(_)));
}

#[test]
fn forward_reference_to_function_works() {
    // 先调用后定义
    ok("fn f() {\n    g()\n}\nfn g() {\n}\n");
}

#[test]
fn undefined_function_is_reported() {
    assert_eq!(
        codes("fn f() {\n    nope()\n}\n"),
        vec!["E-RESOLVE-UNDEFINED"]
    );
}

#[test]
fn duplicate_function_is_reported() {
    assert_eq!(
        codes("fn f() {\n}\nfn f() {\n}\n"),
        vec!["E-RESOLVE-DUPLICATE"]
    );
}

#[test]
fn const_is_usable() {
    let out = ok("const N: i64 = 1\nfn f() {\n    let a = N\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let Some(init) = init else { panic!() };
    assert!(matches!(init.kind, HirExprKind::Const(_)));
}

// ---------------------------------------------------------------- 库

#[test]
fn use_imports_a_library_constant() {
    let libs = FakeLibraries::new(&[("math", &["PI"])]);
    let out = run_with_libs(
        "use math::PI\nconst M: i64 = PI\nfn f() {\n    let a = PI\n}\n",
        &libs,
    );
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let Some(init) = init else { panic!() };
    assert!(matches!(
        &init.kind,
        HirExprKind::LibConst { lib, name } if lib == "math" && name == "PI"
    ));
}

#[test]
fn unknown_library_is_reported() {
    let libs = FakeLibraries::new(&[("math", &["PI"])]);
    let out = run_with_libs("use nope::X\n", &libs);
    let got: Vec<&str> = out.diags.iter().map(|d| d.code).collect();
    assert_eq!(got, vec!["E-LIB-NOT-FOUND"]);
    assert!(
        out.diags[0].help.as_deref().unwrap_or("").contains("math"),
        "报错要列出已知的库"
    );
}

#[test]
fn use_requires_two_segments() {
    assert_eq!(codes("use math\n"), vec!["E-RESOLVE-USE"]);
}

// ---------------------------------------------------------------- 切片

#[test]
fn the_slice_resolves_with_a_library() {
    let libs = FakeLibraries::new(&[("uart", &["init", "put"])]);
    let src = r#"
use uart::init
use uart::put

#[entry]
fn _start() ! {
    init()
    put('M')
    loop {}
}

#[naked]
fn context_switch(old: *mut u32, new: *const u32) {
}
"#;
    let out = run_with_libs(src, &libs);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let f = out.hir.fn_by_name("_start").unwrap();
    assert_eq!(f.attrs, vec!["entry".to_string()]);
    assert!(matches!(out.types.data(f.ret), TyData::Never));
}
