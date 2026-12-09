//! 字段访问与 struct 构造。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_types::{Target, TyData};

fn checked(src: &str) -> (l_hir::ResolveResult, Vec<l_frontend::Diagnostic>) {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let mut out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "解析层: {:#?}", out.diags);
    let diags = check(&mut out.hir, &mut out.types);
    (out, diags)
}

fn ok(src: &str) -> l_hir::ResolveResult {
    let (out, diags) = checked(src);
    assert!(diags.is_empty(), "不该有类型错误: {diags:#?}");
    out
}

fn codes(src: &str) -> Vec<&'static str> {
    let (_, diags) = checked(src);
    diags.iter().map(|d| d.code).collect()
}

const POINT: &str = "struct Point {\n    x: i64,\n    y: i64,\n}\n";

// ---------------------------------------------------------------- 构造

#[test]
fn struct_construction_typechecks() {
    let src = format!("{POINT}fn f() {{\n    let p = Point(1, 2)\n}}\n");
    let out = ok(&src);
    let f = out.hir.fn_by_name("f").unwrap();
    use l_hir::HirStmt;
    let HirStmt::Let { init, .. } = &f.body.stmts[0] else {
        panic!()
    };
    let ty = init.as_ref().unwrap().ty.unwrap();
    assert!(matches!(out.types.data(ty), TyData::Struct(_)));
}

#[test]
fn struct_construction_checks_arity() {
    let src = format!("{POINT}fn f() {{\n    let p = Point(1)\n}}\n");
    assert_eq!(codes(&src), vec!["E-CALL-ARITY"]);
}

#[test]
fn struct_construction_checks_field_types() {
    let src = format!("{POINT}fn f() {{\n    let p = Point(1, true)\n}}\n");
    assert_eq!(codes(&src), vec!["E-TYPE-MISMATCH"]);
}

// ---------------------------------------------------------------- 字段读

#[test]
fn field_access_yields_field_type() {
    let src = format!("{POINT}fn f(p: Point) i64 {{\n    return p.x\n}}\n");
    let out = ok(&src);
    let f = out.hir.fn_by_name("f").unwrap();
    use l_hir::HirStmt;
    let HirStmt::Return(Some(expr)) = &f.body.stmts[0] else {
        panic!()
    };
    assert!(matches!(
        out.types.data(expr.ty.unwrap()),
        TyData::Int {
            signed: true,
            bits: 64
        }
    ));
}

#[test]
fn unknown_field_lists_available_fields() {
    let src = format!("{POINT}fn f(p: Point) i64 {{\n    return p.z\n}}\n");
    let (_, diags) = checked(&src);
    let got: Vec<&str> = diags.iter().map(|d| d.code).collect();
    assert_eq!(got, vec!["E-FIELD-UNKNOWN"]);
    let help = diags[0].help.as_deref().unwrap_or("");
    assert!(
        help.contains('x') && help.contains('y'),
        "help 要列出字段: {help}"
    );
}

#[test]
fn field_through_pointer_needs_explicit_deref() {
    // `p.x`（p 是 *Point）必须报错，要求写 `(*p).x`
    let src = format!("{POINT}fn f(p: *mut Point) i64 {{\n    return p.x\n}}\n");
    assert_eq!(codes(&src), vec!["E-TYPE-MISMATCH"]);
}

#[test]
fn deref_then_field_works() {
    let src = format!("{POINT}fn f(p: *mut Point) i64 {{\n    return (*p).x\n}}\n");
    ok(&src);
}

#[test]
fn field_on_non_struct_is_rejected() {
    assert_eq!(
        codes("fn f(a: i64) i64 {\n    return a.x\n}\n"),
        vec!["E-TYPE-MISMATCH"]
    );
}

#[test]
fn nested_field_access() {
    let src = "\
struct Inner {\n    v: i64,\n}\n\
struct Outer {\n    tag: u8,\n    inner: Inner,\n}\n\
fn f(o: Outer) i64 {\n    return o.inner.v\n}\n";
    ok(src);
}

// ---------------------------------------------------------------- 端到端

#[test]
fn mmio_style_struct_works() {
    let src = "\
struct Registers {\n    control: u32,\n    status: u32,\n}\n\
fn peek(base: *mut Registers) u32 {\n    return (*base).status\n}\n\
fn poke(base: *mut Registers, value: u32) {\n    let _ = base\n    let _ = value\n}\n";
    let (out, diags) = checked(src);
    assert!(diags.is_empty(), "{diags:#?}");

    let f = out.hir.fn_by_name("peek").unwrap();
    assert!(matches!(
        out.types.data(f.ret),
        TyData::Int {
            signed: false,
            bits: 32
        }
    ));
}
