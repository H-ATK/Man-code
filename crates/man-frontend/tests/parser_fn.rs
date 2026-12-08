//! 函数声明与整文件解析测试（任务 2.2 第三步的验收）。

use std::path::PathBuf;

use man_frontend::parse_program;

fn program(src: &str) -> String {
    let (p, diags) = parse_program(src);
    assert!(diags.is_empty(), "unexpected diagnostics: {:#?}", diags);
    p.to_string()
}

fn codes(src: &str) -> Vec<&'static str> {
    parse_program(src).1.iter().map(|d| d.code).collect()
}

// ---------------------------------------------------------------- 参数表

#[test]
fn no_params() {
    assert_eq!(program("fn ping {\n}\n"), "(fn ping () { })");
}

#[test]
fn bare_params() {
    assert_eq!(
        program("fn greet name: str {\n    print \"hi\"\n}\n"),
        "(fn greet (name: str) { (print \"hi\") })"
    );
    assert_eq!(
        program("fn add a: i64, b: i64 -> i64 {\n    return a + b\n}\n"),
        "(fn add (a: i64, b: i64) -> i64 { (return (+ a b)) })"
    );
}

#[test]
fn paren_params_are_equivalent() {
    assert_eq!(
        program("fn add(a: i64, b: i64) -> i64 {\n    return a + b\n}\n"),
        "(fn add (a: i64, b: i64) -> i64 { (return (+ a b)) })"
    );
    assert_eq!(
        program("fn f() -> i32 {\n    return 0\n}\n"),
        "(fn f () -> i32 { (return 0) })"
    );
}

#[test]
fn return_type_is_optional() {
    // 省略 `-> 类型` 等价于 `-> void`
    assert_eq!(
        program("fn hi {\n    print 1\n}\n"),
        "(fn hi () { (print 1) })"
    );
}

// ---------------------------------------------------------------- 函数体

#[test]
fn body_can_hold_any_statement() {
    let src = "\
fn sum_to n: i64 -> i64 {
    let mut acc = 0
    let mut i = 1
    while i <= n {
        acc += i
        i += 1
    }
    return acc
}
";
    assert_eq!(
        program(src),
        "(fn sum_to (n: i64) -> i64 { (let mut acc = 0) (let mut i = 1) \
         (while (<= i n) { (+= acc i) (+= i 1) }) (return acc) })"
    );
}

#[test]
fn nested_calls_in_body() {
    assert_eq!(
        program("fn f -> i64 {\n    return fib(n - 1) + fib(n - 2)\n}\n"),
        "(fn f () -> i64 { (return (+ (call* fib (- n 1)) (call* fib (- n 2)))) })"
    );
}

// ---------------------------------------------------------------- 顶层混合

#[test]
fn functions_and_top_level_statements_mix() {
    assert_eq!(
        program("fn f -> i32 {\n    return 1\n}\n\nlet x = 1\n"),
        "(fn f () -> i32 { (return 1) }) (let x = 1)"
    );
}

#[test]
fn empty_file_is_an_empty_program() {
    assert_eq!(program(""), "");
    assert_eq!(program("\n\n"), "");
}

// ---------------------------------------------------------------- 错误

#[test]
fn missing_function_name() {
    assert_eq!(codes("fn {\n}\n"), vec!["E0010"]);
}

#[test]
fn param_needs_a_type() {
    assert_eq!(codes("fn f a i64 {\n}\n"), vec!["E0010"]);
}

#[test]
fn unknown_param_type() {
    assert_eq!(codes("fn f a: nope {\n}\n"), vec!["E0109"]);
}

#[test]
fn missing_paren_in_param_list() {
    assert_eq!(codes("fn f(a: i64 {\n}\n"), vec!["E0011"]);
}

#[test]
fn missing_body() {
    // 函数体缺失：报缺 `{`
    assert!(codes("fn f -> i32\n").contains(&"E0011"));
}

// ---------------------------------------------------------------- 真实文件

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

#[test]
fn real_examples_parse_cleanly() {
    // fn.man / budget.man 还有 `budget` 声明没支持，等下一步
    for name in ["hello.man", "interp.man", "loop.man"] {
        let path = examples_dir().join(name);
        let src = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
        let (_, diags) = parse_program(&src);
        assert!(
            diags.is_empty(),
            "{} 应该零诊断，实际：{:#?}",
            path.display(),
            diags
        );
    }
}
