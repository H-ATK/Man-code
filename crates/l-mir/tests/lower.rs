//! MIR 降级测试：从真实源码一路到 MIR 文本。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_mir::{lower, print_program};
use l_types::Target;

/// 源码 → HIR → MIR 文本。
fn mir_of(src: &str) -> String {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);

    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层: {:#?}", hir.diags);

    let diags = check(&mut hir.hir, &mut hir.types);
    assert!(diags.is_empty(), "类型检查: {diags:#?}");

    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级: {:#?}", out.diags);

    print_program(&out.mir, &hir.types)
}

fn lower_codes(src: &str) -> Vec<&'static str> {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "{:#?}", hir.diags);
    let diags = check(&mut hir.hir, &mut hir.types);
    assert!(diags.is_empty(), "{diags:#?}");
    let out = lower(&hir.hir, &mut hir.types);
    out.diags.iter().map(|d| d.code).collect()
}

#[test]
fn straight_line_function() {
    let text = mir_of("fn add(a: i64, b: i64) i64 {\n    return a + b\n}\n");
    assert!(text.contains("fn add(_0: i64, _1: i64) -> i64"), "{text}");
    assert!(text.contains("add(copy _0, copy _1)"), "{text}");
    assert!(text.contains("return"), "{text}");
}

#[test]
fn let_becomes_a_local_and_an_assign() {
    let text = mir_of("fn f() i64 {\n    let x: i64 = 7\n    return x\n}\n");
    assert!(
        text.contains("let _0: i64;"),
        "参数以外的局部要声明:\n{text}"
    );
    assert!(text.contains("const 7"), "{text}");
}

#[test]
fn assignment_shows_in_mir() {
    let text = mir_of("fn f() {\n    let mut x: i64 = 1\n    x = 2\n}\n");
    assert_eq!(text.matches("const 2").count(), 1, "{text}");
}

#[test]
fn struct_construction_becomes_aggregate() {
    let src = "\
struct Point {\n    x: i64,\n    y: i64,\n}\n\
fn f() Point {\n    return Point(1, 2)\n}\n";
    let text = mir_of(src);
    assert!(text.contains("aggregate Point"), "{text}");
}

#[test]
fn field_read_shows_offset_in_place() {
    let src = "\
struct Mixed {\n    a: u8,\n    b: u64,\n}\n\
fn f(m: Mixed) u64 {\n    return m.b\n}\n";
    let text = mir_of(src);
    assert!(text.contains("_0.b"), "{text}");
}

#[test]
fn deref_shows_as_projection() {
    let src = "fn f(p: *mut i64) i64 {\n    return *p\n}\n";
    let text = mir_of(src);
    assert!(text.contains(".*"), "解引用要在 place 里可见:\n{text}");
}

#[test]
fn cast_keeps_source_type() {
    let src = "fn f(x: i64) u8 {\n    return x as u8\n}\n";
    let text = mir_of(src);
    assert!(text.contains("cast(copy _0 as u8)"), "{text}");
}

#[test]
fn call_to_another_function() {
    let src = "fn g() i64 {\n    return 1\n}\nfn f() i64 {\n    return g()\n}\n";
    let text = mir_of(src);
    assert!(text.contains("call fn#0()"), "{text}");
}

#[test]
fn every_function_has_exactly_one_block_terminated_by_return() {
    let text = mir_of("fn f() i64 {\n    return 1\n}\n");
    assert_eq!(text.matches("bb0:").count(), 1, "{text}");
    assert!(text.contains("return"), "{text}");
}

// ---------------------------------------------------------------- 不支持的要说出来

#[test]
fn loop_lowers_to_a_back_edge() {
    let text = mir_of("fn f() {\n    loop {\n        let x: i64 = 1\n    }\n}\n");
    // 头块末尾必须有一条跳回自己的 goto —— 这就是回边
    assert_eq!(
        text.matches("goto bb1").count(),
        2,
        "入口跳头块 + 头块跳回自己 = 回边:\n{text}"
    );
    assert!(text.matches("bb").count() >= 2, "{text}");
}

#[test]
fn while_lowers_to_switch_and_branch() {
    let src = "fn f() {\n    let mut i: i64 = 0\n    while i < 3 {\n        i = i + 1\n    }\n}\n";
    let text = mir_of(src);
    assert!(text.contains("switch"), "while 条件应降成 switch:\n{text}");
    assert!(text.contains("0 -> "), "0 跳出口:\n{text}");
    assert!(text.contains("goto bb"), "体内应跳回头块:\n{text}");
}

#[test]
fn match_lowers_to_tag_switch() {
    let src = "\
enum E {\n    A,\n    B,\n}\n\
fn f(e: E) i64 {\n    return match e {\n        E::A => 0,\n        E::B => 1,\n    }\n}\n";
    let text = mir_of(src);
    assert!(text.contains("tag(_0)"), "应读 tag:\n{text}");
    assert!(text.contains("switch"), "应降成 switch:\n{text}");
}

#[test]
fn match_without_wildcard_has_unreachable() {
    let src = "\
enum E {\n    A,\n    B,\n}\n\
fn f(e: E) i64 {\n    return match e {\n        E::A => 0,\n        E::B => 1,\n    }\n}\n";
    let text = mir_of(src);
    assert!(
        text.contains("unreachable"),
        "穷尽 match 的 otherwise 应该是 unreachable:\n{text}"
    );
}

#[test]
fn unsupported_index_is_reported_not_dropped() {
    // 数组下标还没进类型系统；这里确认报错路径仍是 E-UNSUPPORTED 系
    let parsed = parse("fn f(a: i64) i64 {\n    return a[0]\n}\n");
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    let diags = check(&mut hir.hir, &mut hir.types);
    let codes: Vec<&str> = diags.iter().map(|d| d.code).collect();
    assert!(
        codes.contains(&"E-UNSUPPORTED"),
        "下标应报不支持: {codes:?}"
    );
    assert!(lower_codes("fn g() {\n}\n").is_empty());
}

#[test]
fn break_jumps_out_of_the_loop() {
    let text = mir_of("fn f() {\n    loop {\n        break\n    }\n}\n");
    assert!(text.contains("goto bb"), "{text}");
    assert!(text.matches("bb").count() >= 2, "{text}");
}

#[test]
fn storage_dead_is_emitted_before_return() {
    // 借用检查要靠 StorageDead 划作用域边界，所以它必须成对出现
    let text = mir_of("fn f() i64 {\n    let x: i64 = 1\n    return x\n}\n");
    // _0 是返回槽，_1 是 x
    assert!(text.contains("storage_live(_1)"), "{text}");
    assert!(
        text.contains("storage_dead(_1)"),
        "非参数局部要有 StorageDead:\\n{text}"
    );
    let dead = text.find("storage_dead(_1)").unwrap();
    let ret = text.find("return").unwrap();
    assert!(dead < ret, "StorageDead 要在 return 之前:\\n{text}");
}

#[test]
fn parameters_are_not_released() {
    // 参数由调用者管理，不在函数末尾 StorageDead
    let text = mir_of("fn f(a: i64) i64 {\n    return a\n}\n");
    // _0 是参数，_1 是返回槽；两者都不该被 StorageDead
    assert!(
        !text.contains("storage_dead(_0)"),
        "参数不该被 StorageDead:\\n{text}"
    );
}

#[test]
fn lowering_produces_verified_mir() {
    // 真实降级出来的 MIR 必须能通过验证器
    let src = "fn f(a: i64) i64 {\n    let b: i64 = a + 1\n    return b\n}\n";
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    let diags = check(&mut hir.hir, &mut hir.types);
    assert!(diags.is_empty(), "{diags:#?}");

    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let vdiags = l_mir::verify(&out.mir, &hir.types);
    assert!(vdiags.is_empty(), "降级产物必须通过验证:\\n{vdiags:#?}");
}
