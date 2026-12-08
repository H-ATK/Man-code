//! 指针 v0.2 第 1 步：类型、取地址、指针变量与传参。
//!
//! 这一步还不涉及解引用与 unsafe——所以这里只验证"能拿到地址、能存、能传"。

use man_frontend::parse_program;
use man_sema::analyze;

fn codes(src: &str) -> Vec<&'static str> {
    let (program, parse_diags) = parse_program(src);
    let mut all: Vec<&'static str> = parse_diags.iter().map(|d| d.code).collect();
    all.extend(analyze(&program).diags.iter().map(|d| d.code));
    all
}

fn ok(src: &str) {
    assert_eq!(codes(src), Vec::<&str>::new(), "source:\n{src}");
}

// ---------------------------------------------------------------- 类型语法

#[test]
fn pointer_type_in_parameter() {
    ok("fn probe p: *i64 -> i64 {\n    return 1\n}\n");
}

#[test]
fn pointer_type_in_let_annotation() {
    ok("let x = 1\nlet p: *i64 = &x\n");
}

#[test]
fn multi_level_pointer_is_e0407() {
    assert_eq!(
        codes("fn f p: **u8 -> i64 {\n    return 1\n}\n"),
        vec!["E0407"]
    );
}

// ---------------------------------------------------------------- 取地址

#[test]
fn address_of_a_variable_is_fine() {
    ok("let x = 1\nlet p = &x\n");
}

#[test]
fn address_of_a_pointer_is_e0407() {
    // `&p` 会得到 **T，v0.2 不支持
    assert_eq!(codes("let x = 1\nlet p = &x\nlet q = &p\n"), vec!["E0407"]);
}

#[test]
fn address_of_a_temporary_is_e0403() {
    assert_eq!(codes("let p = &(1 + 2)\n"), vec!["E0403"]);
}

#[test]
fn address_of_undefined_is_e0101() {
    assert_eq!(codes("let p = &nope\n"), vec!["E0101"]);
}

// ---------------------------------------------------------------- 类型规则

#[test]
fn assigning_pointer_to_i64_is_e0102() {
    assert_eq!(
        codes("let x = 1\nlet p = &x\nlet n: i64 = p\n"),
        vec!["E0102"]
    );
}

#[test]
fn assigning_wrong_pointer_type_is_e0102() {
    // `*i64` 不能当 `*u8` 用：没有隐式重解释
    assert_eq!(
        codes("fn f p: *u8 -> i64 {\n    return 1\n}\nlet x = 1\nlet p = &x\nlet r = f(p)\n"),
        vec!["E0102"]
    );
}

#[test]
fn pointer_flows_through_function_call() {
    ok("fn probe p: *i64 -> i64 {\n    return 7\n}\nlet x = 42\nlet p = &x\nprint probe(p)\n");
}

// ---------------------------------------------------------------- null 与比较

#[test]
fn null_lands_in_a_pointer_annotation() {
    ok("let p: *i64 = null\n");
}

#[test]
fn null_without_context_is_e0404() {
    assert_eq!(codes("let p = null\n"), vec!["E0404"]);
}

#[test]
fn null_cannot_be_an_integer_e0102() {
    assert_eq!(codes("let n: i64 = null\n"), vec!["E0102"]);
}

#[test]
fn pointer_can_be_compared_with_null() {
    ok("let p: *i64 = null\nif p == null {\n    print 1\n}\n");
    ok("let x = 1\nlet p = &x\nif p != null {\n    print 2\n}\n");
}

#[test]
fn comparing_two_nulls_is_e0404() {
    assert_eq!(codes("if null == null {\n    print 1\n}\n"), vec!["E0404"]);
}

#[test]
fn pointers_of_different_types_cannot_be_compared() {
    assert_eq!(
        codes("let x = 1\nlet p = &x\nlet s = \"hi\"\nif p == s {\n    print 1\n}\n"),
        vec!["E0102"]
    );
}

// ---------------------------------------------------------------- unsafe 块

#[test]
fn unsafe_is_a_keyword_not_a_reserved_word() {
    // v0.2 起 `unsafe` 是真关键字；不该再报 E0004（保留字）
    let found = codes("unsafe {\n    print 1\n}");
    assert!(!found.contains(&"E0004"), "实际: {found:?}");
    assert!(found.is_empty(), "实际: {found:?}");
}

#[test]
fn unsafe_is_a_scope() {
    // 块里定义的变量不会泄漏出来
    assert_eq!(
        codes("unsafe {\n    let inner = 1\n}\nprint inner\n"),
        vec!["E0101"]
    );
}

#[test]
fn unsafe_blocks_can_nest() {
    ok("unsafe {\n    unsafe {\n        print 1\n    }\n}\n");
}

#[test]
fn unsafe_does_not_change_types() {
    // 块内照常做类型检查
    assert_eq!(
        codes("unsafe {\n    let x: i64 = \"hi\"\n}\n"),
        vec!["E0102"]
    );
}

#[test]
fn unsafe_can_be_used_inside_a_function() {
    ok("fn f {\n    unsafe {\n        print 1\n    }\n}\n");
}

// ---------------------------------------------------------------- 解引用

#[test]
fn deref_outside_unsafe_is_e0401() {
    assert_eq!(codes("let x = 1\nlet p = &x\nlet v = *p\n"), vec!["E0401"]);
}

#[test]
fn deref_inside_unsafe_is_fine() {
    ok("let x = 1\nlet p = &x\nunsafe {\n    let v = *p\n    print v\n}\n");
}

#[test]
fn deref_yields_the_pointee_type() {
    ok("let x = 1\nlet p = &x\nunsafe {\n    let v: i64 = *p\n}\n");
    assert_eq!(
        codes("let x = 1\nlet p = &x\nunsafe {\n    let v: bool = *p\n}\n"),
        vec!["E0102"]
    );
}

#[test]
fn deref_of_non_pointer_is_e0102() {
    assert_eq!(
        codes("let x = 1\nunsafe {\n    let v = *x\n}\n"),
        vec!["E0102"]
    );
}

#[test]
fn deref_of_void_pointer_is_e0405() {
    assert_eq!(
        codes("fn f p: *void {\n    unsafe {\n        let v = *p\n    }\n}\n"),
        vec!["E0405"]
    );
}

#[test]
fn deref_of_null_without_type_is_e0404() {
    assert_eq!(codes("unsafe {\n    let v = *null\n}\n"), vec!["E0404"]);
}

// ---------------------------------------------------------------- 通过指针写

#[test]
fn write_through_pointer_outside_unsafe_is_e0401() {
    assert_eq!(codes("let mut x = 1\nlet p = &x\n*p = 2\n"), vec!["E0401"]);
}

#[test]
fn write_through_pointer_inside_unsafe_is_fine() {
    ok("let mut x = 1\nlet p = &x\nunsafe {\n    *p = 2\n}\nprint x\n");
}

#[test]
fn compound_write_through_pointer_is_fine() {
    ok("let mut x = 1\nlet p = &x\nunsafe {\n    *p += 2\n}\nprint x\n");
}

#[test]
fn write_through_non_pointer_is_e0102() {
    assert_eq!(
        codes("let mut x = 1\nunsafe {\n    *x = 2\n}\n"),
        vec!["E0102"]
    );
}

#[test]
fn write_wrong_value_type_is_e0102() {
    assert_eq!(
        codes("let mut x = 1\nlet p = &x\nunsafe {\n    *p = \"hi\"\n}\n"),
        vec!["E0102"]
    );
}

#[test]
fn writing_through_pointer_does_not_need_mutable_variable() {
    // 指针变量本身没被重新赋值，所以 let p 就够了
    ok("let x = 1\nlet p = &x\nunsafe {\n    *p = 2\n}\n");
}

// ---------------------------------------------------------------- 转换（第 7 步）

#[test]
fn integer_to_pointer_requires_unsafe() {
    assert_eq!(codes("let p = 4096 as *i64\n"), vec!["E0401"]);
}

#[test]
fn integer_to_pointer_inside_unsafe_is_fine() {
    ok("unsafe {\n    let p = 4096 as *i64\n}\n");
}

#[test]
fn pointer_to_integer_requires_unsafe() {
    assert_eq!(codes("let x = 1\nlet addr = &x as i64\n"), vec!["E0401"]);
    ok("let x = 1\nunsafe {\n    let addr = &x as i64\n}\n");
}

#[test]
fn pointer_to_pointer_is_a_reinterpret() {
    ok("let x = 1\nunsafe {\n    let casted = &x as *u8\n}\n");
}

#[test]
fn casting_a_string_to_pointer_is_e0102() {
    assert_eq!(
        codes("unsafe {\n    let p = \"hi\" as *i64\n}\n"),
        vec!["E0102"]
    );
}

#[test]
fn casting_a_pointer_to_bool_is_e0102() {
    assert_eq!(
        codes("let x = 1\nunsafe {\n    let b = &x as bool\n}\n"),
        vec!["E0102"]
    );
}

#[test]
fn numeric_casts_still_work_outside_unsafe() {
    // 纯数值转换不需要 unsafe
    ok("let a = 1 as i64\nlet b = 2.5 as f64\n");
}

// ---------------------------------------------------------------- 指针算术（第 8 步）

#[test]
fn pointer_arithmetic_requires_unsafe() {
    assert_eq!(
        codes("let x = 1\nlet p = &x\nlet q = p + 1\n"),
        vec!["E0401"]
    );
}

#[test]
fn pointer_arithmetic_inside_unsafe_is_fine() {
    ok("let x = 1\nlet p = &x\nunsafe {\n    let q = p + 1\n}\n");
    ok("let x = 1\nlet p = &x\nunsafe {\n    let q = p - 1\n}\n");
}

#[test]
fn pointer_arithmetic_in_nested_unsafe_is_e0402() {
    assert_eq!(
        codes("let x = 1\nlet p = &x\nunsafe {\n    unsafe {\n        let q = p + 1\n    }\n}\n"),
        vec!["E0402"]
    );
}

#[test]
fn pointer_plus_pointer_is_e0406() {
    assert_eq!(
        codes("let x = 1\nlet p = &x\nunsafe {\n    let q = p + p\n}\n"),
        vec!["E0406"]
    );
}

#[test]
fn pointer_minus_pointer_is_e0406() {
    assert_eq!(
        codes("let x = 1\nlet p = &x\nunsafe {\n    let q = p - p\n}\n"),
        vec!["E0406"]
    );
}

#[test]
fn integer_on_the_left_is_e0406() {
    assert_eq!(
        codes("let x = 1\nlet p = &x\nunsafe {\n    let q = 1 + p\n}\n"),
        vec!["E0406"]
    );
}

#[test]
fn pointer_multiplication_is_e0406() {
    assert_eq!(
        codes("let x = 1\nlet p = &x\nunsafe {\n    let q = p * 2\n}\n"),
        vec!["E0406"]
    );
}

#[test]
fn deref_of_computed_pointer_is_fine() {
    ok("let x = 1\nlet p = &x\nunsafe {\n    let v = *(p + 0)\n}\n");
}

// ---------------------------------------------------------------- 内存报告

#[test]
fn pointer_variable_takes_eight_bytes() {
    let (program, _) = parse_program("let x = 1\nlet p = &x\n");
    let analysis = analyze(&program);
    assert!(!analysis.has_errors());

    let main = analysis
        .mem
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("应该有隐式 main");

    // i64 局部 8 字节 + 指针 8 字节
    assert_eq!(main.frame, 16, "实际报告: {main:?}");
}
