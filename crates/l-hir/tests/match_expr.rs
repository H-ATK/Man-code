//! `match` 与变体构造。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_types::{Target, TyData};

fn checked(src: &str) -> (l_hir::ResolveResult, Vec<l_frontend::Diagnostic>) {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let mut out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    let resolve_diags = out.diags.clone();
    let diags = check(&mut out.hir, &mut out.types);
    let mut all = resolve_diags;
    all.extend(diags);
    (out, all)
}

fn ok(src: &str) {
    let (_, diags) = checked(src);
    assert!(diags.is_empty(), "不该有错误: {diags:#?}");
}

fn codes(src: &str) -> Vec<&'static str> {
    let (_, diags) = checked(src);
    diags.iter().map(|d| d.code).collect()
}

const ERROR: &str = "enum Error {\n    Timeout,\n    Busy(u32),\n}\n";

// ---------------------------------------------------------------- 构造

#[test]
fn unit_variant_expression() {
    let src = format!("{ERROR}fn f() Error {{\n    return Error::Timeout\n}}\n");
    ok(&src);
}

#[test]
fn payload_variant_construction() {
    let src = format!("{ERROR}fn f() Error {{\n    return Error::Busy(3)\n}}\n");
    ok(&src);
}

#[test]
fn payload_variant_checks_field_type() {
    let src = format!("{ERROR}fn f() Error {{\n    return Error::Busy(true)\n}}\n");
    assert_eq!(codes(&src), vec!["E-TYPE-MISMATCH"]);
}

#[test]
fn payload_variant_checks_arity() {
    let src = format!("{ERROR}fn f() Error {{\n    return Error::Busy(1, 2)\n}}\n");
    assert_eq!(codes(&src), vec!["E-CALL-ARITY"]);
}

#[test]
fn unit_variant_used_with_parens_is_rejected() {
    let src = format!("{ERROR}fn f() Error {{\n    return Error::Timeout(1)\n}}\n");
    assert!(codes(&src).contains(&"E-CALL-ARITY"));
}

#[test]
fn unknown_variant_lists_available() {
    let src = format!("{ERROR}fn f() Error {{\n    return Error::Nope\n}}\n");
    let (_, diags) = checked(&src);
    let got: Vec<&str> = diags.iter().map(|d| d.code).collect();
    assert_eq!(got, vec!["E-VARIANT-UNKNOWN"]);
    let help = diags[0].help.as_deref().unwrap_or("");
    assert!(help.contains("Timeout") && help.contains("Busy"), "{help}");
}

// ---------------------------------------------------------------- match

#[test]
fn match_covers_all_variants() {
    let src = format!(
        "{ERROR}fn f(e: Error) i64 {{\n    return match e {{\n        Error::Timeout => 0,\n        Error::Busy(c) => c as i64,\n    }}\n}}\n"
    );
    ok(&src);
}

#[test]
fn match_with_wildcard_is_exhaustive() {
    let src = format!(
        "{ERROR}fn f(e: Error) i64 {{\n    return match e {{\n        Error::Timeout => 0,\n        _ => 1,\n    }}\n}}\n"
    );
    ok(&src);
}

#[test]
fn missing_variant_is_reported() {
    let src = format!(
        "{ERROR}fn f(e: Error) i64 {{\n    return match e {{\n        Error::Timeout => 0,\n    }}\n}}\n"
    );
    let (_, diags) = checked(&src);
    let got: Vec<&str> = diags.iter().map(|d| d.code).collect();
    assert_eq!(got, vec!["E-MATCH-NON-EXHAUSTIVE"]);
    assert!(
        diags[0].message.contains("Busy"),
        "报错要指出缺哪个变体: {}",
        diags[0].message
    );
}

#[test]
fn binding_has_the_payload_type() {
    let src = format!(
        "{ERROR}fn f(e: Error) u32 {{\n    return match e {{\n        Error::Busy(c) => c,\n        _ => 0,\n    }}\n}}\n"
    );
    let (out, diags) = checked(&src);
    assert!(diags.is_empty(), "{diags:#?}");
    // 分支结果的类型链应该没问题：函数返回 u32
    let _ = out;
}

#[test]
fn binding_type_is_checked_in_body() {
    // c 是 u32；c + true 应该报错
    let src = format!(
        "{ERROR}fn f(e: Error) u32 {{\n    return match e {{\n        Error::Busy(c) => c + true,\n        _ => 0,\n    }}\n}}\n"
    );
    assert_eq!(codes(&src), vec!["E-TYPE-MISMATCH"]);
}

#[test]
fn arm_types_must_agree() {
    let src = format!(
        "{ERROR}fn f(e: Error) i64 {{\n    return match e {{\n        Error::Timeout => 0,\n        Error::Busy(c) => true,\n    }}\n}}\n"
    );
    let got = codes(&src);
    assert!(got.contains(&"E-TYPE-MISMATCH"), "{got:?}");
}

#[test]
fn matching_a_non_enum_is_rejected() {
    // 第 256 轮：标量（整数/bool/char）字面量模式已支持；非枚举且非标量（&str 等）仍拒绝。
    let ok_src = "fn f(x: i64) i64 {\n    return match x {\n        1i64 => 10,\n        _ => 0,\n    }\n}\n";
    ok(ok_src);
    let src = "fn f(x: &str) i64 {\n    return match x {\n        _ => 0,\n    }\n}\n";
    assert_eq!(codes(src), vec!["E-TYPE-MISMATCH"]);
}

#[test]
fn binding_arity_must_match_payload() {
    let src = format!(
        "{ERROR}fn f(e: Error) i64 {{\n    return match e {{\n        Error::Busy(a, b) => 0,\n        _ => 1,\n    }}\n}}\n"
    );
    assert_eq!(codes(&src), vec!["E-CALL-ARITY"]);
}

#[test]
fn wildcard_binding_in_pattern() {
    let src = format!(
        "{ERROR}fn f(e: Error) i64 {{\n    return match e {{\n        Error::Busy(_) => 0,\n        _ => 1,\n    }}\n}}\n"
    );
    ok(&src);
}

// ---------------------------------------------------------------- 端到端

#[test]
fn error_handling_style_works() {
    let src = "\
enum Error {\n    Timeout,\n    Busy(u32),\n    Io(i32),\n}\n\
fn describe(e: Error) u32 {\n    return match e {\n        Error::Timeout => 1,\n        Error::Busy(code) => code,\n        Error::Io(n) => n as u32,\n    }\n}\n";
    let (out, diags) = checked(src);
    assert!(diags.is_empty(), "{diags:#?}");
    let f = out.hir.fn_by_name("describe").unwrap();
    assert!(matches!(
        out.types.data(f.ret),
        TyData::Int {
            signed: false,
            bits: 32
        }
    ));
}
