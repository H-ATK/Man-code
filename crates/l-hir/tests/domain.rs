//! 域检查：`#[domain(user)]` 只能使用安全子集。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_types::Target;

fn codes(src: &str) -> Vec<&'static str> {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let mut out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "解析层: {:#?}", out.diags);
    let diags = check(&mut out.hir, &mut out.types);
    diags.iter().map(|d| d.code).collect()
}

#[test]
fn kernel_domain_may_deref_raw_pointers() {
    // 不写属性 = kernel 域，裸指针解引用合法
    assert!(codes("fn f(p: *mut i64) i64 {\n    return *p\n}\n").is_empty());
}

#[test]
fn kernel_domain_may_use_asm() {
    // P0-15 起 `asm!` 需要 unsafe 上下文；kernel 域 + unsafe 块是最常见写法\n    assert!(codes("fn f() {\n    unsafe {\n        asm!(\"nop\")\n    }\n}\n").is_empty());
}

#[test]
fn user_domain_cannot_deref_raw_pointers() {
    let src = "#[domain(user)]\nfn f(p: *mut i64) i64 {\n    return *p\n}\n";
    assert_eq!(codes(src), vec!["E-DOMAIN-VIOLATION"]);
}

#[test]
fn user_domain_cannot_use_asm() {
    // user 域里写 asm 会同时踩两条规则：域违规 + 缺 unsafe 上下文。
    // 这里只断言"域违规必须在"（P0-15 之后还会多一条 E-UNSAFE-REQUIRED）。
    let src = "#[domain(user)]\nfn f() {\n    asm!(\"nop\")\n}\n";
    let got = codes(src);
    assert!(
        got.contains(&"E-DOMAIN-VIOLATION"),
        "user 域的 asm 必须报域违规：{got:?}"
    );
}

#[test]
fn user_domain_may_use_references() {
    // `&T` 解引用是安全的，user 域允许
    let src = "#[domain(user)]\nfn f(r: &i64) i64 {\n    return *r\n}\n";
    assert!(codes(src).is_empty(), "共享引用解引用应该允许");
}

#[test]
fn kernel_attribute_is_explicit_and_allowed() {
    let src = "#[domain(kernel)]\nfn f(p: *mut i64) i64 {\n    return *p\n}\n";
    assert!(codes(src).is_empty(), "显式 kernel 域应允许裸指针");
}

#[test]
fn user_domain_violation_explains_alternatives() {
    let src = "#[domain(user)]\nfn f(p: *mut i64) i64 {\n    return *p\n}\n";
    let parsed = parse(src);
    let mut out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    let diags = check(&mut out.hir, &mut out.types);
    let help = diags[0].help.as_deref().unwrap_or("");
    assert!(help.contains("&T"), "help 要给出替代写法: {help}");
}
