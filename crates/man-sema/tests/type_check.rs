//! 类型检查测试（阶段三第二步的验收）。
//!
//! 重点验证规范里的那条硬规则：**无隐式拓宽**，`i32 + i64` 必须报错。
//! 唯一的例外是字面量落位（`let x: i32 = 1` 合法），这条也写成了测试。

use std::path::PathBuf;

use man_frontend::parse_program;
use man_sema::analyze;

fn codes(src: &str) -> Vec<&'static str> {
    let (program, parse_diags) = parse_program(src);
    assert!(
        parse_diags.is_empty(),
        "parse diagnostics: {:#?}",
        parse_diags
    );
    analyze(&program).diags.iter().map(|d| d.code).collect()
}

fn ok(src: &str) {
    assert_eq!(codes(src), Vec::<&str>::new(), "source:\n{src}");
}

// ---------------------------------------------------------------- 字面量落位

#[test]
fn integer_literals_adopt_the_annotation() {
    ok("let x: i32 = 1\n");
    ok("let x: u8 = 1\n");
    ok("let x: f64 = 1.5\n");
    ok("let x: f32 = 1.5\n");
}

#[test]
fn literal_defaults_are_i64_and_f64() {
    // `x` 推断成 i64，所以塞进 i32 会失败
    assert_eq!(codes("let x = 1\nlet y: i32 = x\n"), vec!["E0102"]);
    ok("let x = 1\nlet y: i64 = x\n");

    assert_eq!(codes("let x = 1.5\nlet y: f32 = x\n"), vec!["E0102"]);
    ok("let x = 1.5\nlet y: f64 = x\n");
}

#[test]
fn wrong_literal_kind_is_e0102() {
    assert_eq!(codes("let x: i32 = 1.5\n"), vec!["E0102"]);
    assert_eq!(codes("let x: f64 = 1\n"), vec!["E0102"]);
}

// ---------------------------------------------------------------- 无隐式拓宽

#[test]
fn no_implicit_widening() {
    // 规范 §2.2 的硬规则
    assert_eq!(
        codes("fn f a: i32, b: i64 -> i32 {\n    return a + b\n}\n"),
        vec!["E0102"]
    );
    // 显式转换就行了
    ok("fn f a: i32, b: i64 -> i32 {\n    return a + b as i32\n}\n");
}

#[test]
fn int_and_float_do_not_mix() {
    assert_eq!(codes("let x = 1 + 1.5\n"), vec!["E0102"]);
    ok("let x = 1 + 2\n");
}

#[test]
fn arithmetic_result_keeps_operand_type() {
    ok("let x: u8 = 1\nlet y: u8 = x + 2\n");
    assert_eq!(codes("let x: u8 = 1\nlet y: i32 = x + 2\n"), vec!["E0102"]);
}

// ---------------------------------------------------------------- 条件与布尔

#[test]
fn conditions_must_be_bool() {
    assert_eq!(codes("if 1 {\n}\n"), vec!["E0102"]);
    assert_eq!(codes("while 1 {\n}\n"), vec!["E0102"]);
    ok("if 1 < 2 {\n}\n");
    ok("while true {\n}\n");
}

#[test]
fn comparisons_produce_bool() {
    ok("let b: bool = 1 < 2\n");
    ok("let b: bool = 1 == 2\n");
    // str 也能比较
    ok("let b: bool = \"a\" == \"b\"\n");
    assert_eq!(codes("let b: bool = 1\n"), vec!["E0102"]);
}

#[test]
fn logical_operators_need_bool() {
    ok("let b: bool = true && false\n");
    assert_eq!(codes("let b: bool = 1 && 2\n"), vec!["E0102"]);
}

#[test]
fn bitwise_operators_need_integers() {
    ok("let x: u8 = 1 & 2\n");
    assert_eq!(codes("let x = 1.5 & 2.0\n"), vec!["E0102"]);
}

#[test]
fn modulo_is_integer_only() {
    ok("let x = 5 % 2\n");
    // 复合赋值也走同一条检查
    assert_eq!(codes("let mut x = 1.5\nx %= 2.0\n"), vec!["E0102"]);
}

#[test]
fn unary_operators_check_their_operand() {
    ok("let x = -1\n");
    assert_eq!(codes("let b: bool = -true\n"), vec!["E0102"]);
    assert_eq!(codes("let b = !1\n"), vec!["E0102"]);
}

// ---------------------------------------------------------------- 函数与返回

#[test]
fn call_arguments_are_checked() {
    ok("fn f a: i32 -> i32 {\n    return a\n}\nlet x = f 1\n");
    assert_eq!(
        codes("fn f a: i32 -> i32 {\n    return a\n}\nlet x = f 1.5\n"),
        vec!["E0102"]
    );
}

#[test]
fn return_type_must_match() {
    ok("fn f -> i32 {\n    return 1\n}\n");
    assert_eq!(codes("fn f -> i32 {\n    return 1.5\n}\n"), vec!["E0102"]);
    assert_eq!(codes("fn f -> i32 {\n    return\n}\n"), vec!["E0102"]);
    assert_eq!(codes("fn f {\n    return 1\n}\n"), vec!["E0102"]);
    ok("fn f {\n    return\n}\n");
}

#[test]
fn void_cannot_be_stored_or_printed() {
    assert_eq!(codes("fn f {\n}\nlet x = f()\n"), vec!["E0102"]);
    assert_eq!(codes("fn f {\n}\nprint f()\n"), vec!["E0102"]);
}

#[test]
fn void_call_as_a_statement_is_allowed() {
    // v0.5 起：无返回值函数可以直接调用（MMIO 写寄存器天然无返回值）。
    // 有返回值的函数单独成句仍然报错——由语义层判断。
    let (program, parse_diags) = parse_program("fn f {\n}\nf()\n");
    assert!(parse_diags.is_empty(), "解析层不该拦: {parse_diags:#?}");
    let analysis = analyze(&program);
    assert!(!analysis.has_errors(), "{:#?}", analysis.diags);
}

// ---------------------------------------------------------------- 转换

#[test]
fn casts_are_explicit() {
    ok("let x: f64 = 1 as f64\n");
    ok("let x: i32 = 1.5 as i32\n");
    assert_eq!(codes("let x = \"a\" as i64\n"), vec!["E0102"]);
}

// ---------------------------------------------------------------- for 区间

#[test]
fn for_bounds_must_agree() {
    ok("for i in 0..10 {\n    print i\n}\n");
    assert_eq!(codes("for i in 0..1.5 {\n}\n"), vec!["E0102"]);
}

#[test]
fn loop_variable_gets_the_bound_type() {
    ok("for i in 0..10 {\n    let x: i64 = i\n}\n");
    assert_eq!(
        codes("for i in 0..10 {\n    let x: i32 = i\n}\n"),
        vec!["E0102"]
    );
}

// ---------------------------------------------------------------- 真实文件

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

#[test]
fn all_examples_pass_type_checking() {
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
