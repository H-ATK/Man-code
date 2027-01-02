//! GL-04f（GAP-19 条件 2）：块尾值规则——v1 所有块都是语句位（函数/闭包用显式 `return`；
//! `if` 只能作语句、不是表达式），块尾表达式的值不会成为返回值 → 块尾必须是 `()` 或 `!`；
//! 非 `()`/`!` 的块尾 → `E-BLOCK-TAIL`（err on discard，不静默丢弃）。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-blocktail-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-blocktail-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_env(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn check_src(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    run_env(&home, &["--check", p.to_str().expect("utf8")])
}

/// 负例：`if` 分支块尾是非 `()`（i64）→ 值被丢弃 → `E-BLOCK-TAIL`。
#[test]
fn non_unit_block_tail_in_if_is_rejected() {
    let (c, _, err) = check_src(
        "if_tail",
        "fn main() i64 {\n    let c: bool = true\n    if c {\n        1i64\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "非单位块尾应报错：{err}");
    assert!(err.contains("E-BLOCK-TAIL"), "应报 E-BLOCK-TAIL：{err}");
}

/// 负例：`while` 循环体块尾非 `()` → `E-BLOCK-TAIL`。
#[test]
fn non_unit_block_tail_in_while_is_rejected() {
    let (c, _, err) = check_src(
        "while_tail",
        "fn main() i64 {\n    let mut i: i64 = 0i64\n    while i < 3i64 {\n        i = i + 1i64\n        2i64\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "while 体非单位块尾应报错：{err}");
    assert!(err.contains("E-BLOCK-TAIL"), "应报 E-BLOCK-TAIL：{err}");
}

/// 负例：函数体块尾非 `()`（函数用显式 `return`；块尾值被丢弃）→ `E-BLOCK-TAIL`。
#[test]
fn non_unit_function_tail_is_rejected() {
    let (c, _, err) = check_src(
        "fn_tail",
        "fn f() i64 {\n    return 1i64\n}\n\nfn g() {\n    1i64 + 2i64\n}\n\nfn main() i64 {\n    g()\n    return f()\n}\n",
    );
    assert_eq!(c, Some(1), "函数体非单位块尾应报错：{err}");
    assert!(err.contains("E-BLOCK-TAIL"), "应报 E-BLOCK-TAIL：{err}");
}

/// 负例：`match` 作块尾且臂值非单位 → `E-BLOCK-TAIL`（match 是表达式、块尾值被丢弃）。
#[test]
fn non_unit_match_tail_is_rejected() {
    let (c, _, err) = check_src(
        "match_tail",
        "enum E {\n    A,\n    B,\n}\n\nfn g() {\n    let e: E = E::A\n    match e {\n        E::A => 1i64,\n        E::B => 2i64,\n    }\n}\n\nfn main() i64 {\n    g()\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "match 作块尾且非单位应报错：{err}");
    assert!(err.contains("E-BLOCK-TAIL"), "应报 E-BLOCK-TAIL：{err}");
}

/// 正例：块尾为 `()`（unit 调用）或 `!`（发散调用）→ 允许；`let _ = expr` 显式丢弃也允许。
#[test]
fn unit_and_never_tails_and_explicit_discard_are_allowed() {
    let (c, _, err) = check_src(
        "ok",
        "fn dive() ! {\n    loop { }\n}\n\nfn unit_fn() {\n    return\n}\n\nfn main() i64 {\n    let c: bool = true\n    if c {\n        unit_fn()\n    } else {\n        dive()\n    }\n    let x: i64 = unit_fn2()\n    let _ = x\n    return 0i64\n}\n\nfn unit_fn2() i64 {\n    return 1i64\n}\n",
    );
    assert_eq!(c, Some(0), "`()`/`!` 块尾与显式丢弃应允许：{err}");
}

/// 负例 + 正例对照：显式 `let _ = call()` 丢弃值后，块尾变成 `()`，不再报错。
#[test]
fn explicit_let_wildcard_discard_is_the_remedy() {
    let (c, _, err) = check_src(
        "remedy",
        "fn value() i64 {\n    return 7i64\n}\n\nfn main() i64 {\n    let c: bool = true\n    if c {\n        let _ = value()\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(0), "`let _ = value()` 后块尾为 ()，应通过：{err}");
}

/// 正例（2027-01-02 GL-11a）：块表达式作为 `let` 初值时，块内 `return` 的发散路径
/// （类型 `!`）也能降级；const fn 与运行期函数都运行成功，后续不可达语句不再触发 MIR 校验错误。
/// 另含 `()` 块初值（`let y = { unit() }`）。
#[test]
fn diverging_block_initializer_lowers_and_runs() {
    let body = "const fn pick() usize {\n    let x = { return 7usize }\n    return x\n}\nconst A: usize = pick()\nfn unit() {}\nfn finish() i64 {\n    let x = { return 0i64 }\n    let _ = x\n    return 1i64\n}\nfn main() i64 {\n    if A != 7usize { return 1i64 }\n    let y = { unit() }\n    let _ = y\n    return finish()\n}\n";
    let dir = prepare("block_init");
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home("block_init");
    let (c, out, err) = run_env(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "发散块/unit 块初值应运行成功：stdout={out} stderr={err}"
    );
}
