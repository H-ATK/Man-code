//! 名字解析测试（阶段三第一步的验收）。
//!
//! 这一层只回答「这个名字存在吗、能不能改、调用元数对不对」，
//! 类型是否匹配留给下一步。

use std::path::PathBuf;

use man_frontend::parse_program;
use man_sema::analyze;

fn analysis(src: &str) -> man_sema::Analysis {
    let (program, parse_diags) = parse_program(src);
    assert!(
        parse_diags.is_empty(),
        "parse diagnostics: {:#?}",
        parse_diags
    );
    analyze(&program)
}

fn codes(src: &str) -> Vec<&'static str> {
    analysis(src).diags.iter().map(|d| d.code).collect()
}

fn ok(src: &str) {
    assert_eq!(codes(src), Vec::<&str>::new(), "source:\n{src}");
}

// ---------------------------------------------------------------- 基本解析

#[test]
fn defined_variable_is_fine() {
    ok("let x = 1\nprint x\n");
}

#[test]
fn undefined_variable_is_e0101() {
    assert_eq!(codes("print y\n"), vec!["E0101"]);
}

#[test]
fn undefined_function_is_e0101() {
    // 注意：裸表达式不能单独成句，所以放在 `let` 里
    assert_eq!(codes("let x = f 1\n"), vec!["E0101"]);
}

#[test]
fn variable_is_not_a_function() {
    // 变量不能当函数调用
    assert_eq!(codes("let f = 1\nlet x = f 2\n"), vec!["E0101"]);
}

// ---------------------------------------------------------------- 作用域

#[test]
fn duplicate_in_same_scope_is_e0105() {
    assert_eq!(codes("let x = 1\nlet x = 2\n"), vec!["E0105"]);
}

#[test]
fn shadowing_in_inner_scope_is_allowed() {
    ok("let x = 1\n{\n    let x = 2\n    print x\n}\nprint x\n");
}

#[test]
fn shadowing_inside_if_is_allowed() {
    ok("let x = 1\nif true {\n    let x = 2\n    print x\n}\n");
}

#[test]
fn block_variable_does_not_escape() {
    assert_eq!(codes("{\n    let x = 1\n}\nprint x\n"), vec!["E0101"]);
}

#[test]
fn let_sees_the_outer_binding() {
    // 先算初始值再登记名字，所以内层 `let x = x` 引用的是外层 x
    ok("let x = 1\n{\n    let x = x\n    print x\n}\n");
}

// ---------------------------------------------------------------- 可变性

#[test]
fn assigning_to_immutable_is_e0103() {
    assert_eq!(codes("let x = 1\nx = 2\n"), vec!["E0103"]);
}

#[test]
fn assigning_to_mutable_is_fine() {
    ok("let mut x = 1\nx = 2\nx += 3\n");
}

#[test]
fn parameters_are_immutable() {
    assert_eq!(
        codes("fn f a: i64 -> i64 {\n    a = 1\n    return a\n}\n"),
        vec!["E0103"]
    );
}

// ---------------------------------------------------------------- 调用

#[test]
fn arity_mismatch_is_e0104() {
    assert_eq!(
        codes("fn add a: i64, b: i64 -> i64 {\n    return a\n}\nlet x = add 1\n"),
        vec!["E0104"]
    );
}

#[test]
fn correct_arity_is_fine() {
    ok("fn add a: i64, b: i64 -> i64 {\n    return a\n}\nlet x = add 1, 2\n");
    ok("fn add a: i64, b: i64 -> i64 {\n    return a\n}\nlet x = add(1, 2)\n");
}

#[test]
fn recursion_works() {
    // 两遍扫描：先收签名，所以函数体里能调用自己
    let result = analysis(
        "fn fib n: i64 -> i64 {\n    if n < 2 {\n        return n\n    }\n    return fib(n - 1) + fib(n - 2)\n}\n",
    );
    assert!(!result.has_errors(), "不该有错误：{:#?}", result.diags);
    // 递归会带来 W0203（峰值无界），这是内存分析的正常提示，不是错误
    assert_eq!(
        result.diags.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec!["W0203"]
    );
}

#[test]
fn forward_reference_works() {
    // 也能调用在后面才定义的函数
    ok("fn a -> i64 {\n    return b(1)\n}\nfn b x: i64 -> i64 {\n    return x\n}\n");
}

#[test]
fn duplicate_function_is_e0105() {
    assert_eq!(codes("fn f {\n}\nfn f {\n}\n"), vec!["E0105"]);
}

// ---------------------------------------------------------------- for 循环

#[test]
fn loop_variable_is_scoped_to_the_body() {
    ok("for i in 0..3 {\n    print i\n}\n");
    assert_eq!(
        codes("for i in 0..3 {\n    print i\n}\nprint i\n"),
        vec!["E0101"]
    );
}

#[test]
fn loop_variable_is_immutable() {
    assert_eq!(codes("for i in 0..3 {\n    i = 5\n}\n"), vec!["E0103"]);
}

// ---------------------------------------------------------------- 插值

#[test]
fn interpolation_resolves_variables() {
    ok("let a = 1\nprint \"x = @a\"\n");
    assert_eq!(codes("let a = 1\nprint \"x = @b\"\n"), vec!["E0107"]);
}

// ---------------------------------------------------------------- 真实文件

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

#[test]
fn all_examples_are_semantically_clean() {
    let names = [
        "hello.man",
        "interp.man",
        "fn.man",
        "loop.man",
        "budget.man",
    ];

    for name in names {
        let path = examples_dir().join(name);
        let src = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
        let (program, parse_diags) = parse_program(&src);
        assert!(parse_diags.is_empty(), "{} 解析失败", path.display());

        let result = analyze(&program);
        assert!(
            !result.has_errors(),
            "{} 不该有错误，实际：{:#?}",
            path.display(),
            result.diags
        );
    }
}

#[test]
fn signatures_are_collected() {
    let src = "fn add a: i64, b: i64 -> i64 {\n    return a\n}\n";
    let result = analysis(src);
    let sig = result.fn_sig("add").expect("add 的签名应该被收集");
    assert_eq!(sig.params.len(), 2);
    assert_eq!(sig.params[0].name, "a");
    assert_eq!(
        sig.ret,
        Some(man_frontend::Type::Scalar(man_frontend::TypeName::I64))
    );
}
