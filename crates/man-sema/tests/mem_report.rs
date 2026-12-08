//! 峰值内存测试（阶段三第三步的验收）。

use std::path::PathBuf;

use man_frontend::parse_program;
use man_sema::mem::{FnEntry, Verdict};
use man_sema::{analyze, Analysis};

fn run(src: &str) -> Analysis {
    let (program, parse_diags) = parse_program(src);
    assert!(
        parse_diags.is_empty(),
        "parse diagnostics: {:#?}",
        parse_diags
    );
    analyze(&program)
}

fn codes(analysis: &Analysis) -> Vec<&'static str> {
    analysis.diags.iter().map(|d| d.code).collect()
}

fn entry<'a>(analysis: &'a Analysis, name: &str) -> &'a FnEntry {
    analysis
        .mem
        .functions
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| {
            let names: Vec<_> = analysis.mem.functions.iter().map(|f| &f.name).collect();
            panic!("报告里没有 `{name}`，只有 {names:?}")
        })
}

// ---------------------------------------------------------------- 帧大小

#[test]
fn frame_counts_locals() {
    let a = run("fn f -> i64 {\n    let a = 1\n    return a\n}\n");
    assert_eq!(entry(&a, "f").frame, 8);
}

#[test]
fn frame_counts_params_and_aligns() {
    // 4 + 8 = 12，按 8 对齐成 16
    let a = run("fn g x: i32, y: i64 {\n}\n");
    assert_eq!(entry(&a, "g").frame, 16);
}

#[test]
fn frame_counts_loop_variables() {
    // for 的循环变量也占一个槽
    let a = run("for i in 0..3 {\n    print i\n}\n");
    assert_eq!(entry(&a, "main").frame, 8);
}

#[test]
fn string_locals_are_one_pointer() {
    // 代码生成里 str 变量就是一个 NUL 结尾的指针（alloca ptr），所以是 8 字节。
    // 早先这里按"指针 + 长度"记 16，与生成的代码不一致，已改正。
    let a = run("let s = \"hi\"\nprint s\n");
    assert_eq!(entry(&a, "main").frame, 8);
}

// ---------------------------------------------------------------- 调用链

#[test]
fn peak_follows_the_longest_call_chain() {
    let src = "\
fn leaf -> i64 {
    let a = 1
    return a
}
fn mid -> i64 {
    let b = 1
    return leaf()
}
fn main -> i32 {
    let c = 1
    print mid()
    return 0
}
";
    let a = run(src);
    assert_eq!(entry(&a, "leaf").frame, 8);
    assert_eq!(entry(&a, "mid").frame, 8);
    assert_eq!(entry(&a, "main").frame, 8);

    // 8 + 8 + 8
    assert_eq!(entry(&a, "main").peak, Some(24));
    assert_eq!(entry(&a, "main").depth, 3);
    assert_eq!(a.mem.peak, Some(24));
}

#[test]
fn peak_takes_the_worst_branch() {
    let src = "\
fn small -> i64 {
    return 0
}
fn big -> i64 {
    let a = 1
    let b = 2
    let c = 3
    let d = 4
    return a
}
fn main -> i32 {
    let x = 1
    print small() + big()
    return 0
}
";
    let a = run(src);
    // small: 0 字节帧；big: 32 字节；main: 8
    assert_eq!(entry(&a, "small").frame, 0);
    assert_eq!(entry(&a, "big").frame, 32);
    assert_eq!(a.mem.peak, Some(40)); // 8 + 32
}

// ---------------------------------------------------------------- 递归

#[test]
fn recursion_makes_the_peak_unbounded() {
    let src = "\
fn fib n: i64 -> i64 {
    if n < 2 {
        return n
    }
    return fib(n - 1) + fib(n - 2)
}
";
    let a = run(src);
    assert_eq!(entry(&a, "fib").peak, None);
    // 这个文件没有 main，所以没有全局峰值；但 fib 自己已经是无界的
    assert_eq!(codes(&a), vec!["W0203"]);
}

#[test]
fn unboundedness_propagates_to_callers() {
    let src = "\
fn fib n: i64 -> i64 {
    if n < 2 {
        return n
    }
    return fib(n - 1)
}
fn main -> i32 {
    print fib(5)
    return 0
}
";
    let a = run(src);
    assert_eq!(entry(&a, "main").peak, None);
    assert_eq!(a.mem.unbounded(), vec!["fib", "main"]);
}

// ---------------------------------------------------------------- 预算

#[test]
fn over_budget_is_w0202() {
    let mut src = String::from("budget 1KB\nfn main -> i32 {\n");
    for i in 0..200 {
        src.push_str(&format!("    let v{i} = 1\n"));
    }
    src.push_str("    return 0\n}\n");

    let a = run(&src);
    assert_eq!(a.mem.verdict, Verdict::OverBudget);
    assert_eq!(a.mem.peak, Some(1600));
    assert_eq!(codes(&a), vec!["W0202"]);
}

#[test]
fn near_budget_is_w0201() {
    let mut src = String::from("budget 2KB\nfn main -> i32 {\n");
    for i in 0..200 {
        src.push_str(&format!("    let v{i} = 1\n"));
    }
    src.push_str("    return 0\n}\n");

    let a = run(&src);
    assert_eq!(a.mem.verdict, Verdict::NearBudget);
    assert_eq!(codes(&a), vec!["W0201"]);
}

#[test]
fn comfortable_budget_is_silent() {
    let a = run("budget 8KB\nfn f -> i64 {\n    let a = 1\n    return a\n}\n");
    assert_eq!(a.mem.verdict, Verdict::Ok);
    assert!(a.diags.is_empty());
}

#[test]
fn no_budget_means_no_verdict() {
    let a = run("fn f -> i64 {\n    return 0\n}\n");
    assert_eq!(a.mem.verdict, Verdict::NoBudget);
    assert_eq!(a.mem.budget, None);
}

#[test]
fn budget_accepts_unit_variants() {
    let a = run("budget 8KiB\nfn f -> i64 {\n    return 0\n}\n");
    assert_eq!(a.mem.budget, Some(8192));
}

// ---------------------------------------------------------------- 静态数据

#[test]
fn static_bytes_count_string_literals() {
    let a = run("print \"abc\"\n");
    assert_eq!(a.mem.static_bytes, 3);

    // 插值只算固定文本部分
    let a = run("let name = 1\nprint \"hi @name\"\n");
    assert_eq!(a.mem.static_bytes, 3);
}

// ---------------------------------------------------------------- 真实文件

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

#[test]
fn fn_example_report_is_exact() {
    let src = std::fs::read_to_string(examples_dir().join("fn.man")).unwrap();
    let (program, parse_diags) = parse_program(&src);
    assert!(parse_diags.is_empty());
    let a = analyze(&program);

    assert_eq!(entry(&a, "add").frame, 16);
    assert_eq!(entry(&a, "sum_to").frame, 24);
    assert_eq!(entry(&a, "main").frame, 16);

    // main 16 + max(add 16, sum_to 24) = 40
    assert_eq!(a.mem.peak, Some(40));
    assert_eq!(a.mem.budget, Some(8000));
    // "x = " (4) + "sum(1..100) = " (14)
    assert_eq!(a.mem.static_bytes, 18);
    assert_eq!(a.mem.verdict, Verdict::Ok);
    assert!(a.diags.is_empty());
}

#[test]
fn budget_example_is_unbounded() {
    let src = std::fs::read_to_string(examples_dir().join("budget.man")).unwrap();
    let (program, parse_diags) = parse_program(&src);
    assert!(parse_diags.is_empty());
    let a = analyze(&program);

    assert_eq!(a.mem.peak, None);
    assert_eq!(a.mem.verdict, Verdict::Unknown);
    assert_eq!(codes(&a), vec!["W0203"]);
}
