//! `Cap<T>`：能力不可伪造（编译期保证）。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_types::{Target, TyData};

fn lower(src: &str) -> l_hir::ResolveResult {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    resolve(&parsed.program, Target::X86_64, &NoLibraries)
}

fn codes(src: &str) -> Vec<&'static str> {
    lower(src).diags.iter().map(|d| d.code).collect()
}

#[test]
fn cap_type_is_recognized() {
    let out = lower("fn f(c: Cap<u32>) {\n}\n");
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    let f = out.hir.fn_by_name("f").unwrap();
    assert!(matches!(out.types.data(f.params[0].ty), TyData::Cap(_)));
}

#[test]
fn cap_is_not_copy() {
    let out = lower("fn f(c: Cap<u32>) {\n}\n");
    let f = out.hir.fn_by_name("f").unwrap();
    let cap = f.params[0].ty;
    assert!(!out.types.data(cap).is_copy(&out.types));
}

#[test]
fn constructing_a_cap_is_rejected() {
    // 用户代码不能凭空造能力
    let src = "fn f() {\n    let c = Cap(1)\n}\n";
    assert_eq!(codes(src), vec!["E-CAP-FORGE"]);
}

#[test]
fn cap_forge_help_explains_where_they_come_from() {
    let out = lower("fn f() {\n    let c = Cap(1)\n}\n");
    let help = out.diags[0].help.as_deref().unwrap_or("");
    assert!(help.contains("内核"), "help 要说明能力从哪来: {help}");
}

#[test]
fn other_generics_are_rejected_for_now() {
    // v1 只有 Cap<T>；别的泛型必须明确拒绝，不能静默当 Named
    let src = "fn f(x: Vec<u32>) {\n}\n";
    let parsed = parse(src);
    let got: Vec<&str> = parsed.diags.iter().map(|d| d.code).collect();
    assert!(got.contains(&"E-PARSE-TYPE"), "应该报类型不支持: {got:?}");
}

#[test]
fn cap_works_in_signature_end_to_end() {
    let src = "fn take(c: Cap<u32>) u32 {\n    return 1\n}\n";
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let mut out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    let diags = check(&mut out.hir, &mut out.types);
    assert!(diags.is_empty(), "{diags:#?}");
}
