//! `budget` 声明测试（任务 2.2 第四步，也是阶段二的最后一块）。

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

// ---------------------------------------------------------------- 单位换算

#[test]
fn units_are_converted_to_bytes() {
    assert_eq!(program("budget 512B\n"), "(budget 512)");
    assert_eq!(program("budget 8KB\n"), "(budget 8000)");
    assert_eq!(program("budget 8KiB\n"), "(budget 8192)");
    assert_eq!(program("budget 1MB\n"), "(budget 1000000)");
    assert_eq!(program("budget 1MiB\n"), "(budget 1048576)");
    assert_eq!(program("budget 1GiB\n"), "(budget 1073741824)");
}

#[test]
fn units_are_case_insensitive() {
    assert_eq!(program("budget 8kb\n"), "(budget 8000)");
    assert_eq!(program("budget 8kib\n"), "(budget 8192)");
}

#[test]
fn space_before_unit_is_allowed() {
    assert_eq!(program("budget 8 KB\n"), "(budget 8000)");
}

// ---------------------------------------------------------------- 位置与去重

#[test]
fn budget_may_precede_functions() {
    assert_eq!(
        program("budget 8KB\n\nfn main -> i32 {\n    return 0\n}\n"),
        "(budget 8000) (fn main () -> i32 { (return 0) })"
    );
}

#[test]
fn budget_is_optional() {
    assert_eq!(program("print 1\n"), "(print 1)");
}

#[test]
fn duplicate_budget_is_e0108() {
    assert_eq!(codes("budget 1KB\nbudget 2KB\n"), vec!["E0108"]);
}

#[test]
fn budget_must_be_first() {
    assert_eq!(codes("print 1\nbudget 1KB\n"), vec!["E0112"]);
}

// ---------------------------------------------------------------- 错误

#[test]
fn missing_unit_is_e0015() {
    assert_eq!(codes("budget 8\n"), vec!["E0015"]);
}

#[test]
fn unknown_unit_is_e0015() {
    assert_eq!(codes("budget 8XB\n"), vec!["E0015"]);
}

#[test]
fn missing_number_is_e0015() {
    assert_eq!(codes("budget KB\n"), vec!["E0015"]);
}

// ---------------------------------------------------------------- 阶段二验收

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

#[test]
fn all_five_examples_parse_cleanly() {
    // 阶段二的验收标准：examples/ 下每个文件都零诊断解析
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
        let (program, diags) = parse_program(&src);
        assert!(
            diags.is_empty(),
            "{} 应该零诊断，实际：{:#?}",
            path.display(),
            diags
        );
        assert!(
            !program.items.is_empty(),
            "{} 不该被解析成空文件",
            path.display()
        );
    }
}

#[test]
fn budget_value_reaches_the_ast() {
    let src = std::fs::read_to_string(examples_dir().join("fn.man")).unwrap();
    let (program, diags) = parse_program(&src);
    assert!(diags.is_empty());

    let budget = program
        .items
        .iter()
        .find_map(|item| match item {
            man_frontend::Item::Budget(decl) => Some(decl.bytes),
            _ => None,
        })
        .expect("fn.man 里应该有 budget 声明");

    assert_eq!(budget, 8 * 1000, "8KB 应该换算成 8000 字节");
}
