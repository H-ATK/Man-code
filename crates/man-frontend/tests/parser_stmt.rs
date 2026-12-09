//! 语句解析测试（任务 2.2 第二步的验收）。
//!
//! 同样用 S 表达式比对：多条语句之间用空格连接，块用 `{ ... }` 包起来。

use man_frontend::parse_statements;

fn stmts(src: &str) -> String {
    let (list, diags) = parse_statements(src);
    assert!(diags.is_empty(), "unexpected diagnostics: {:#?}", diags);
    list.iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn codes(src: &str) -> Vec<&'static str> {
    parse_statements(src).1.iter().map(|d| d.code).collect()
}

// ---------------------------------------------------------------- 变量与赋值

#[test]
fn let_bindings() {
    assert_eq!(stmts("let x = 1\n"), "(let x = 1)");
    assert_eq!(stmts("let mut x: i32 = 1\n"), "(let mut x: i32 = 1)");
    assert_eq!(stmts("let s = \"hi\"\n"), "(let s = \"hi\")");
}

#[test]
fn assignments() {
    assert_eq!(
        stmts("x = 1\nx += 2\ny -= 3\nz *= 4\n"),
        "(= x 1) (+= x 2) (-= y 3) (*= z 4)"
    );
}

#[test]
fn print_takes_one_expression() {
    assert_eq!(stmts("print 1\n"), "(print 1)");
    assert_eq!(stmts("print \"hi\"\n"), "(print \"hi\")");
    assert_eq!(stmts("print a + 1\n"), "(print (+ a 1))");
    assert_eq!(stmts("print f(1, 2)\n"), "(print (call* f 1 2))");
}

// ---------------------------------------------------------------- 控制流

#[test]
fn if_without_else() {
    assert_eq!(
        stmts("if x > 0 {\n    print 1\n}\n"),
        "(if (> x 0) { (print 1) })"
    );
    assert_eq!(stmts("if x {\n}\n"), "(if x { })");
}

#[test]
fn if_else_chain() {
    assert_eq!(
        stmts("if x {\n    print 1\n} else {\n    print 2\n}\n"),
        "(if x { (print 1) } { (print 2) })"
    );
    assert_eq!(
        stmts("if a {\n    print 1\n} else if b {\n    print 2\n} else {\n    print 3\n}\n"),
        "(if a { (print 1) } (if b { (print 2) } { (print 3) }))"
    );
}

#[test]
fn else_may_start_on_the_next_line() {
    assert_eq!(
        stmts("if x {\n    print 1\n}\nelse {\n    print 2\n}\n"),
        "(if x { (print 1) } { (print 2) })"
    );
}

#[test]
fn while_loop() {
    assert_eq!(
        stmts("while i < 10 {\n    i += 1\n}\n"),
        "(while (< i 10) { (+= i 1) })"
    );
}

#[test]
fn for_loop() {
    assert_eq!(
        stmts("for i in 0..10 {\n    print i\n}\n"),
        "(for i 0 10 { (print i) })"
    );
}

#[test]
fn break_continue_return() {
    assert_eq!(
        stmts("while true {\n    break\n}\n"),
        "(while true { (break) })"
    );
    assert_eq!(
        stmts("while true {\n    continue\n}\n"),
        "(while true { (continue) })"
    );
    assert_eq!(stmts("return 0\n"), "(return 0)");
    assert_eq!(stmts("return\n"), "(return)");
}

#[test]
fn bare_block_is_a_statement() {
    assert_eq!(stmts("{\n    let x = 1\n}\n"), "{ (let x = 1) }");
}

// ---------------------------------------------------------------- 换行规则

#[test]
fn blank_lines_are_collapsed() {
    assert_eq!(stmts("print 1\n\n\nprint 2\n"), "(print 1) (print 2)");
}

#[test]
fn trailing_comment_is_fine() {
    assert_eq!(stmts("# 开头注释\nprint 1 # 行尾注释\n"), "(print 1)");
}

#[test]
fn empty_source_is_an_empty_program() {
    assert_eq!(stmts(""), "");
    assert_eq!(stmts("\n\n\n"), "");
}

#[test]
fn statements_must_be_separated_by_a_newline() {
    // 少了换行，Man 不会猜你的意思
    assert_eq!(codes("let a = 1 let b = 2\n"), vec!["E0012"]);
}

// ---------------------------------------------------------------- 错误

#[test]
fn bare_expression_is_not_a_statement() {
    // 函数调用可以单独成句（v0.5：void 函数要能被调用）；
    // 是否有返回值由语义层判断，解析层不管。
    assert_eq!(codes("f(1)\n"), Vec::<&str>::new());
    // 其他表达式仍然不行
    assert_eq!(codes("1 + 2\n"), vec!["E0010"]);
}

#[test]
fn let_requires_initializer() {
    assert_eq!(codes("let x\n"), vec!["E0010"]);
}

#[test]
fn let_requires_a_name() {
    assert_eq!(codes("let = 1\n"), vec!["E0010"]);
}

#[test]
fn for_requires_dotdot() {
    assert_eq!(codes("for i in 0 {\n}\n"), vec!["E0010"]);
}

#[test]
fn assign_target_must_be_a_name() {
    assert_eq!(codes("f(1) = 2\n"), vec!["E0010"]);
}

#[test]
fn missing_brace_is_e0011() {
    assert_eq!(codes("if x {\n    print 1\n"), vec!["E0011"]);
}
