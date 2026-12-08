//! 审计补充：入口规则、循环控制、缺失返回（规范 §4.3 / §3.5 / §4.1）。
//!
//! 这些检查在自举前必须存在——它们漏掉时不会报错，只会**静默地**生成错误行为
//! （比如函数返回垃圾值、`break` 跳出到不该去的地方）。

use man_frontend::parse_program;
use man_sema::analyze;

fn codes(src: &str) -> Vec<&'static str> {
    let (program, parse_diags) = parse_program(src);
    assert!(parse_diags.is_empty(), "解析诊断: {:#?}", parse_diags);
    analyze(&program).diags.iter().map(|d| d.code).collect()
}

fn ok(src: &str) {
    assert_eq!(codes(src), Vec::<&str>::new(), "source:\n{src}");
}

// ---------------------------------------------------------------- E0106

#[test]
fn missing_return_is_e0106() {
    assert_eq!(codes("fn f -> i64 {\n    print 1\n}\n"), vec!["E0106"]);
}

#[test]
fn if_without_else_does_not_count_as_return() {
    assert_eq!(
        codes("fn f -> i64 {\n    if 1 < 2 {\n        return 1\n    }\n}\n"),
        vec!["E0106"]
    );
}

#[test]
fn if_else_with_both_branches_returning_is_fine() {
    ok("fn f -> i64 {\n    if 1 < 2 {\n        return 1\n    } else {\n        return 2\n    }\n}\n");
}

#[test]
fn void_function_needs_no_return() {
    ok("fn f {\n    print 1\n}\n");
}

// ---------------------------------------------------------------- E0113

#[test]
fn break_outside_loop_is_e0113() {
    assert_eq!(codes("break\n"), vec!["E0113"]);
    assert_eq!(codes("continue\n"), vec!["E0113"]);
}

#[test]
fn break_inside_loops_is_fine() {
    ok("while true {\n    break\n}\n");
    ok("for i in 0..3 {\n    continue\n}\n");
}

#[test]
fn nested_loops_keep_the_depth() {
    ok("while true {\n    for i in 0..3 {\n        break\n    }\n    continue\n}\n");
    // 出了循环就不再合法
    assert_eq!(codes("while true {\n    break\n}\nbreak\n"), vec!["E0113"]);
}

// ---------------------------------------------------------------- E0110 / E0114

#[test]
fn main_with_parameters_is_e0114() {
    assert_eq!(
        codes("fn main a: i64 -> i32 {\n    return 0\n}\n"),
        vec!["E0114"]
    );
}

#[test]
fn main_returning_i64_is_e0114() {
    assert_eq!(codes("fn main -> i64 {\n    return 0\n}\n"), vec!["E0114"]);
}

#[test]
fn main_void_or_i32_is_fine() {
    ok("fn main -> i32 {\n    return 0\n}\n");
    ok("fn main {\n}\n");
}

#[test]
fn top_level_statements_after_main_is_e0110() {
    assert_eq!(
        codes("fn main -> i32 {\n    return 0\n}\nprint 1\n"),
        vec!["E0110"]
    );
}

#[test]
fn implicit_main_is_still_fine() {
    ok("print 1\n");
    ok("let a = 1\nprint a\n");
}
