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
    // L8c G1：parser 现在认 `Name<...>`（Generic 节点）；语义层必须**显式拒绝**，
    // 不能静默当 Named（否则就是"语义层接受、codegen 忽略"的 P0 面）。
    let src = "fn f(x: HashMap<u32>) {\n}\n";
    let parsed = parse(src);
    assert!(
        parsed.diags.is_empty(),
        "语法层应接受泛型写法: {:#?}",
        parsed.diags
    );
    let out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    let got: Vec<&str> = out.diags.iter().map(|d| d.code).collect();
    assert!(
        got.contains(&"E-UNSUPPORTED"),
        "语义层应显式报未实现: {got:?}"
    );
    assert!(
        out.diags.iter().any(|d| d.message.contains("泛型")),
        "错误信息要说是泛型未实现: {:#?}",
        out.diags
    );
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
