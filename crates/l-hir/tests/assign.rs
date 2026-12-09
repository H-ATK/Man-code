//! 赋值与 `let mut`。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_types::Target;

fn checked(src: &str) -> (l_hir::ResolveResult, Vec<l_frontend::Diagnostic>) {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let mut out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "解析层: {:#?}", out.diags);
    let diags = check(&mut out.hir, &mut out.types);
    (out, diags)
}

fn ok(src: &str) {
    let (_, diags) = checked(src);
    assert!(diags.is_empty(), "不该有类型错误: {diags:#?}");
}

fn codes(src: &str) -> Vec<&'static str> {
    let (_, diags) = checked(src);
    diags.iter().map(|d| d.code).collect()
}

// ---------------------------------------------------------------- 局部变量

#[test]
fn assign_to_mut_local() {
    ok("fn f() {\n    let mut x = 1\n    x = 2\n}\n");
}

#[test]
fn assign_to_immutable_local_is_rejected() {
    assert_eq!(
        codes("fn f() {\n    let x = 1\n    x = 2\n}\n"),
        vec!["E-ASSIGN-IMMUTABLE"]
    );
}

#[test]
fn assign_checks_type() {
    assert_eq!(
        codes("fn f() {\n    let mut x: i64 = 1\n    x = true\n}\n"),
        vec!["E-TYPE-MISMATCH"]
    );
}

#[test]
fn right_hand_literal_lands_on_left_type() {
    let (out, diags) = checked("fn f() {\n    let mut x: u8 = 0\n    x = 200\n}\n");
    assert!(diags.is_empty(), "{diags:#?}");
    let f = out.hir.fn_by_name("f").unwrap();
    use l_hir::HirStmt;
    let HirStmt::Assign { value, .. } = &f.body.stmts[1] else {
        panic!("第二条应该是赋值: {:#?}", f.body.stmts)
    };
    assert_eq!(
        out.types.layout_of(value.ty.unwrap()).size,
        1,
        "200 应该落位成 u8"
    );
}

// ---------------------------------------------------------------- 指针与字段

#[test]
fn assign_through_mut_pointer() {
    ok("fn f(p: *mut u32) {\n    *p = 7\n}\n");
}

#[test]
fn assign_through_const_pointer_is_rejected() {
    assert_eq!(
        codes("fn f(p: *const u32) {\n    *p = 7\n}\n"),
        vec!["E-ASSIGN-IMMUTABLE"]
    );
}

#[test]
fn assign_to_struct_field_through_pointer() {
    let src = "\
struct Registers {\n    control: u32,\n    status: u32,\n}\n\
fn poke(base: *mut Registers) {\n    (*base).control = 7\n}\n";
    ok(src);
}

#[test]
fn assign_to_field_of_immutable_value_is_rejected() {
    let src = "\
struct Point {\n    x: i64,\n}\n\
fn f(p: Point) {\n    p.x = 1\n}\n";
    assert_eq!(codes(src), vec!["E-ASSIGN-IMMUTABLE"]);
}

#[test]
fn assign_to_field_of_mut_local() {
    let src = "\
struct Point {\n    x: i64,\n}\n\
fn f() {\n    let mut p = Point(1)\n    p.x = 2\n}\n";
    ok(src);
}

#[test]
fn assigning_to_a_call_is_not_a_place() {
    assert_eq!(
        codes("fn g() i64 {\n    return 1\n}\nfn f() {\n    g() = 2\n}\n"),
        vec!["E-NOT-A-PLACE"]
    );
}

// ---------------------------------------------------------------- 端到端

#[test]
fn mmio_write_sequence_typechecks() {
    let src = "\
struct Registers {\n    control: u32,\n    status: u32,\n}\n\
fn poke(base: *mut Registers, value: u32) {\n    (*base).control = value\n}\n\
fn f() {\n    let mut r = Registers(0, 42)\n    r.control = 7\n}\n";
    ok(src);
}
