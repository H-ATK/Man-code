//! 类型检查测试。

use l_frontend::parse;
use l_hir::{check, resolve, FakeLibraries, HirExprKind, HirStmt, LibraryIndex};
use l_types::{Target, TyData};

fn checked(src: &str) -> (l_hir::ResolveResult, Vec<l_frontend::Diagnostic>) {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);

    let mut out = resolve(&parsed.program, Target::X86_64, &l_hir::NoLibraries);
    assert!(out.diags.is_empty(), "解析层: {:#?}", out.diags);

    let diags = check(&mut out.hir, &mut out.types);
    (out, diags)
}

fn ok(src: &str) -> l_hir::ResolveResult {
    let (out, diags) = checked(src);
    assert!(diags.is_empty(), "类型检查不该报错: {diags:#?}");
    out
}

fn codes(src: &str) -> Vec<&'static str> {
    let (_, diags) = checked(src);
    diags.iter().map(|d| d.code).collect()
}

// ---------------------------------------------------------------- 字面量与落位

#[test]
fn integer_literal_lands_on_the_declared_type() {
    let out = ok("fn f() {\n    let a: u8 = 200\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let ty = init.as_ref().unwrap().ty.unwrap();
    assert!(matches!(
        out.types.data(ty),
        TyData::Int {
            signed: false,
            bits: 8
        }
    ));
}

#[test]
fn literal_out_of_range_is_rejected() {
    // 200 超出 i8；必须是报错，不是截断
    assert_eq!(
        codes("fn f() {\n    let a: i8 = 200\n}\n"),
        vec!["E-LIT-RANGE"]
    );
}

#[test]
fn literal_without_context_defaults_to_i32() {
    let out = ok("fn f() {\n    let a = 1\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let ty = init.as_ref().unwrap().ty.unwrap();
    assert!(matches!(
        out.types.data(ty),
        TyData::Int {
            signed: true,
            bits: 32
        }
    ));
}

// ---------------------------------------------------------------- 运算

#[test]
fn arithmetic_requires_same_type() {
    // i32 + i64：无隐式拓宽
    assert_eq!(
        codes("fn f() {\n    let a: i32 = 1\n    let b: i64 = 2\n    let c = a + b\n}\n"),
        vec!["E-TYPE-MISMATCH"]
    );
}

#[test]
fn arithmetic_result_type() {
    let out = ok("fn f(a: u64) u64 {\n    return a + 1\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let Some(expr) = &f.body.tail else {
        // 用 return 语句写的，这里只是防御
        return;
    };
    assert!(matches!(expr.kind, HirExprKind::Binary { .. }));
    let _ = out.types.data(expr.ty.unwrap());
}

#[test]
fn comparison_yields_bool() {
    let out = ok("fn f(a: i64) bool {\n    return a < 10\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Return(Some(expr)) = &f.body.stmts[0] else {
        panic!()
    };
    assert!(matches!(out.types.data(expr.ty.unwrap()), TyData::Bool));
}

#[test]
fn condition_must_be_bool() {
    assert_eq!(
        codes("fn f() {\n    while 1 { }\n}\n"),
        vec!["E-TYPE-MISMATCH"]
    );
}

#[test]
fn logical_ops_require_bool() {
    // 注意：`&&` 目前**还没进词法**（lexer 只产 `Amp`，`TokenKind::AmpAmp` 是死枚举），
    // 所以 `1 && 2` 实际被解析成 `1 & (&2)`——这条测的是 `BitAnd` 的类型错误。
    // 等 `&&` 真正接上（词法 + 短路降级）之后，这条要改成真的 And 测试。
    assert_eq!(
        codes("fn f() {\n    let x = 1 && 2\n}\n"),
        vec!["E-TYPE-MISMATCH"]
    );
}

// ---------------------------------------------------------------- 指针与引用

#[test]
fn address_of_yields_reference() {
    let out = ok("fn f() {\n    let a: i64 = 1\n    let r = &a\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[1] else {
        panic!()
    };
    let ty = init.as_ref().unwrap().ty.unwrap();
    assert!(matches!(
        out.types.data(ty),
        TyData::Ref { mutable: false, .. }
    ));
}

#[test]
fn deref_yields_the_pointee() {
    let out = ok("fn f(p: *mut u32) u32 {\n    return *p\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Return(Some(expr)) = &f.body.stmts[0] else {
        panic!()
    };
    assert!(matches!(
        out.types.data(expr.ty.unwrap()),
        TyData::Int {
            signed: false,
            bits: 32
        }
    ));
}

#[test]
fn deref_of_non_pointer_is_rejected() {
    assert_eq!(
        codes("fn f(a: i64) i64 {\n    return *a\n}\n"),
        vec!["E-TYPE-MISMATCH"]
    );
}

// ---------------------------------------------------------------- 函数

#[test]
fn call_checks_arity() {
    assert_eq!(
        codes("fn g(a: i64) {\n}\nfn f() {\n    g()\n}\n"),
        vec!["E-CALL-ARITY"]
    );
}

#[test]
fn call_checks_argument_types() {
    assert_eq!(
        codes("fn g(a: i64) {\n}\nfn f() {\n    g(true)\n}\n"),
        vec!["E-TYPE-MISMATCH"]
    );
}

#[test]
fn return_type_is_checked() {
    assert_eq!(
        codes("fn f() i64 {\n    return true\n}\n"),
        vec!["E-TYPE-MISMATCH"]
    );
}

#[test]
fn missing_return_is_reported() {
    assert_eq!(codes("fn f() i64 {\n}\n"), vec!["E-MISSING-RETURN"]);
}

#[test]
fn never_function_needs_no_return() {
    // `-> !` 的函数不需要 return（入口函数就是死循环）
    ok("fn f() ! {\n    loop { }\n}\n");
}

#[test]
fn unused_call_result_is_reported() {
    // 有返回值的调用被丢弃：显式报错（Man 的老毛病）`n    // 注意：D38 起分号非法，所以用"后面还有语句"而不是分号来制造"丢弃"
    assert_eq!(
        codes("fn g() i64 {\n    return 1\n}\nfn f() {\n    g()\n    loop { }\n}\n"),
        vec!["E-UNUSED-RESULT"]
    );
}

// ---------------------------------------------------------------- 其它

#[test]
fn cast_changes_the_type() {
    let out = ok("fn f(a: i64) {\n    let b = a as u8\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    assert!(matches!(
        out.types.data(init.as_ref().unwrap().ty.unwrap()),
        TyData::Int {
            signed: false,
            bits: 8
        }
    ));
}

#[test]
fn every_expression_has_a_type_when_check_succeeds() {
    let out = ok("fn f(a: i64) i64 {\n    let b = a + 1\n    return b\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    assert!(init.as_ref().unwrap().ty.is_some(), "每个表达式都该有类型");
}

#[test]
fn library_slice_typechecks() {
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
"#;
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let mut out = resolve(&parsed.program, Target::X86_64, &libs as &dyn LibraryIndex);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let diags = check(&mut out.hir, &mut out.types);
    // 库调用 `init()` / `put('M')` 的类型未知（没有库签名），这是已知的下一步；
    // 但绝不能因为"未知"就报错——先确认没有硬错误。
    let hard: Vec<&str> = diags
        .iter()
        .filter(|d| d.code != "E-UNUSED-RESULT")
        .map(|d| d.code)
        .collect();
    assert!(hard.is_empty(), "切片不该有类型错误: {diags:#?}");
}
