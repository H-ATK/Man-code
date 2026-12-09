//! 借用检查（在 MIR 上跑）。

use l_borrow::check;
use l_frontend::parse;
use l_hir::{check as type_check, resolve, NoLibraries};
use l_mir::lower;
use l_types::Target;

/// 源码 → HIR → MIR → 借用检查，返回诊断码。
fn borrow_codes(src: &str) -> Vec<&'static str> {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);

    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层: {:#?}", hir.diags);

    let tdiags = type_check(&mut hir.hir, &mut hir.types);
    assert!(tdiags.is_empty(), "类型层: {tdiags:#?}");

    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级层: {:#?}", out.diags);

    check(&out.mir, &hir.types).iter().map(|d| d.code).collect()
}

#[test]
fn shared_borrow_alone_is_fine() {
    assert!(
        borrow_codes("fn f() {\n    let a: i64 = 1\n    let r = &a\n    let _ = r\n}\n").is_empty()
    );
}

#[test]
fn write_while_shared_borrowed_is_rejected() {
    // let r = &a; a = 2;
    let codes = borrow_codes(
        "fn f() {\n    let mut a: i64 = 1\n    let r = &a\n    a = 2\n    let _ = r\n}\n",
    );
    assert!(
        codes.contains(&"E-BORROW-CONFLICT"),
        "写被共享借用的变量应报冲突: {codes:?}"
    );
}

#[test]
fn mut_borrow_then_second_mut_borrow_is_rejected() {
    let codes = borrow_codes(
        "fn f() {\n    let mut a: i64 = 1\n    let r = &mut a\n    let s = &mut a\n    let _ = r\n    let _ = s\n}\n",
    );
    assert!(
        codes.contains(&"E-BORROW-CONFLICT"),
        "两个 &mut 应冲突: {codes:?}"
    );
}

#[test]
fn write_to_unrelated_variable_is_fine() {
    assert!(borrow_codes(
        "fn f() {\n    let mut a: i64 = 1\n    let mut b: i64 = 2\n    let r = &a\n    b = 3\n    let _ = r\n}\n"
    )
    .is_empty());
}

#[test]
fn borrowing_a_field_and_writing_another_field_is_fine() {
    // 字段级拆分：这是 L3 的核心用例
    let src = "\
struct P {\n    x: i64,\n    y: i64,\n}\n\
fn f() {\n    let mut p = P(1, 2)\n    let r = &mut p.x\n    p.y = 3\n    let _ = r\n}\n";
    let codes = borrow_codes(src);
    assert!(
        codes.is_empty(),
        "&mut p.x 与 p.y = 3 必须能共存: {codes:?}"
    );
}

#[test]
fn the_diagnostic_explains_no_nll() {
    let src = "fn f() {\n    let mut a: i64 = 1\n    let r = &a\n    a = 2\n    let _ = r\n}\n";
    let parsed = parse(src);
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    let _ = type_check(&mut hir.hir, &mut hir.types);
    let out = lower(&hir.hir, &mut hir.types);
    let diags = check(&out.mir, &hir.types);

    assert!(!diags.is_empty());
    let help = diags[0].help.as_deref().unwrap_or("");
    assert!(help.contains("NLL"), "help 必须解释 v1 不做 NLL: {help}");
}
