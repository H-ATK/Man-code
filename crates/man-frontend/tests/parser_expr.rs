//! 表达式解析测试（任务 2.2 第一步的验收）。
//!
//! 断言方式：把 AST 渲染成 S 表达式再比对字符串。
//! 好处是**优先级错误一眼能看出来**——`(+ 1 (* 2 3))` 和 `(* (+ 1 2) 3)` 不可能看错。

use man_frontend::parse_expression;

/// 解析表达式并断言零诊断，返回 S 表达式。
fn expr(src: &str) -> String {
    let (e, diags) = parse_expression(src);
    assert!(diags.is_empty(), "unexpected diagnostics: {:#?}", diags);
    e.to_string()
}

fn codes(src: &str) -> Vec<&'static str> {
    parse_expression(src).1.iter().map(|d| d.code).collect()
}

// ---------------------------------------------------------------- 优先级

#[test]
fn precedence() {
    assert_eq!(expr("1 + 2 * 3"), "(+ 1 (* 2 3))");
    assert_eq!(expr("1 * 2 + 3"), "(+ (* 1 2) 3)");
    assert_eq!(expr("a < b == c"), "(== (< a b) c)");
    assert_eq!(expr("a & b | c"), "(| (& a b) c)");
    assert_eq!(expr("a || b && c"), "(|| a (&& b c))");
    assert_eq!(expr("a << 1 + 2"), "(<< a (+ 1 2))");
}

#[test]
fn left_associative() {
    assert_eq!(expr("1 - 2 - 3"), "(- (- 1 2) 3)");
    assert_eq!(expr("1 / 2 / 3"), "(/ (/ 1 2) 3)");
}

#[test]
fn parentheses_are_preserved() {
    assert_eq!(expr("(1 + 2) * 3"), "(* (group (+ 1 2)) 3)");
    assert_eq!(expr("(1)"), "(group 1)");
}

#[test]
fn unary_operators() {
    assert_eq!(expr("-x * 2"), "(* (- x) 2)");
    assert_eq!(expr("!a && b"), "(&& (! a) b)");
    assert_eq!(expr("--x"), "(- (- x))");
}

// ---------------------------------------------------------------- 调用

#[test]
fn bracket_call() {
    assert_eq!(expr("f(1)"), "(call* f 1)");
    assert_eq!(expr("f(1, 2)"), "(call* f 1 2)");
    assert_eq!(expr("f()"), "(call* f)");
    // 括号调用边界精确，可以直接参与运算
    assert_eq!(expr("f(1, 2) + 3"), "(+ (call* f 1 2) 3)");
    assert_eq!(
        expr("fib(n - 1) + fib(n - 2)"),
        "(+ (call* fib (- n 1)) (call* fib (- n 2)))"
    );
}

#[test]
fn bare_call() {
    assert_eq!(expr("f 1"), "(call f 1)");
    assert_eq!(expr("f a, b"), "(call f a b)");
    assert_eq!(expr("sum_to 100"), "(call sum_to 100)");
}

#[test]
fn whitespace_decides_call_style() {
    // 紧贴 = 括号调用；有空格 = 裸调用 + 分组实参
    assert_eq!(expr("f(1)"), "(call* f 1)");
    assert_eq!(expr("f (1)"), "(call f (group 1))");
    assert_eq!(expr("f (a + 1), b"), "(call f (group (+ a 1)) b)");
}

#[test]
fn bare_call_eats_the_line() {
    // 文档里的「吃满」规则：实参吃完整表达式
    assert_eq!(expr("f a + 1"), "(call f (+ a 1))");
    assert_eq!(expr("f a + 1, b"), "(call f (+ a 1) b)");
    // 嵌套裸调用：贪婪，所以 f 只拿到 1 个实参（sema 会报 E0104）
    assert_eq!(expr("f g 1"), "(call f (call g 1))");
    // 嵌套想表达清楚就加括号
    assert_eq!(expr("f (g 1)"), "(call f (group (call g 1)))");
}

#[test]
fn minus_never_starts_a_call() {
    // `-` 不在裸调用的触发集合里，否则 x - 1 会被解析成 x(-1)
    assert_eq!(expr("x - 1"), "(- x 1)");
    assert_eq!(expr("f -1"), "(- f 1)");
}

// ---------------------------------------------------------------- 类型转换

#[test]
fn cast_binds_tighter_than_binary_operators() {
    assert_eq!(expr("1 as i64 + 2"), "(+ (as 1 i64) 2)");
    assert_eq!(expr("x as i64"), "(as x i64)");
    assert_eq!(expr("(1 + 2) as i64"), "(as (group (+ 1 2)) i64)");
    assert_eq!(expr("-x as i64"), "(- (as x i64))");
}

// ---------------------------------------------------------------- 字面量

#[test]
fn literals() {
    assert_eq!(expr("42"), "42");
    assert_eq!(expr("1.5"), "1.5");
    assert_eq!(expr("true"), "true");
    assert_eq!(expr("false"), "false");
    assert_eq!(expr("\"hi\""), "\"hi\"");
    assert_eq!(expr("\"a@b\""), "\"a@b\"");
}

// ---------------------------------------------------------------- 错误

#[test]
fn truncated_expression_is_e0010() {
    assert_eq!(codes("1 +"), vec!["E0010"]);
    assert_eq!(codes("x as"), vec!["E0010"]);
}

#[test]
fn missing_paren_is_e0011() {
    assert_eq!(codes("(1"), vec!["E0011"]);
    assert_eq!(codes("f(1"), vec!["E0011"]);
}

#[test]
fn unknown_type_is_e0109() {
    assert_eq!(codes("x as nope"), vec!["E0109"]);
}

#[test]
fn keyword_is_not_an_expression() {
    // print 是语句关键字，不能出现在表达式位置
    assert_eq!(codes("print"), vec!["E0010"]);
}

// ---------------------------------------------------------------- span

#[test]
fn spans_cover_the_whole_expression() {
    let src = "1 + 2 * 3";
    let (e, _) = parse_expression(src);
    assert_eq!(e.span.start, 0);
    assert_eq!(e.span.end as usize, src.len());
}
