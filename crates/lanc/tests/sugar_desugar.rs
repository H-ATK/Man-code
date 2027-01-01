//! GL-04f（GAP-19 条件 ⑤）：《语法糖清单与去糖规则》的**去糖对照**测试。
//!
//! 每个糖与它对应的显式形态各写一份程序，运行结果（退出码）必须一致且等于期望值：
//! - `if let` ↔ `match` 表达式；
//! - `while let` ↔ `loop` + `let ... else { break }`；
//! - `let ... else` ↔ `match` 表达式；
//! - `for i in a..b` ↔ `while` + 下标自增；
//! - `for (a, b) in arr` 元组解构遍历 ↔ `while` + 下标 + 元组字段 `.0/.1`。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-sugar-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-sugar-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_prog(tag: &str, body: &str) -> (Option<i32>, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 一对（糖版, 显式版）程序运行结果一致且等于 `expected`。
fn pair(tag: &str, sugar: &str, manual: &str, expected: i32) {
    let (cs, os) = run_prog(&format!("{tag}_sugar"), sugar);
    let (cm, om) = run_prog(&format!("{tag}_manual"), manual);
    assert_eq!(
        cs,
        Some(expected),
        "[{tag}] 糖版退出码应为 {expected}：{os}"
    );
    assert_eq!(
        cm,
        Some(expected),
        "[{tag}] 显式版退出码应为 {expected}：{om}"
    );
    assert_eq!(cs, cm, "[{tag}] 去糖前后结果应一致");
}

/// `if let` ↔ `match` 表达式（Some 命中 / None 走 else）。
#[test]
fn if_let_matches_equivalent_match_expression() {
    let sugar_some = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    if let Option::Some(x) = o {\n        return x + 2i64\n    } else {\n        return 0i64\n    }\n}\n";
    let manual_some = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let r: i64 = match o {\n        Option::Some(x) => x + 2i64,\n        Option::None => 0i64,\n    }\n    return r\n}\n";
    pair("iflet_some", sugar_some, manual_some, 42);

    let sugar_none = "fn main() i64 {\n    let o: Option<i64> = Option::None\n    if let Option::Some(x) = o {\n        return x\n    } else {\n        return 7i64\n    }\n}\n";
    let manual_none = "fn main() i64 {\n    let o: Option<i64> = Option::None\n    let r: i64 = match o {\n        Option::Some(x) => x,\n        Option::None => 7i64,\n    }\n    return r\n}\n";
    pair("iflet_none", sugar_none, manual_none, 7);
}

/// `let ... else` ↔ `match` 表达式。
#[test]
fn let_else_matches_equivalent_match_expression() {
    let sugar_some = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let Option::Some(x) = o else {\n        return 0i64\n    }\n    return x + 2i64\n}\n";
    let manual_some = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let r: i64 = match o {\n        Option::Some(x) => x + 2i64,\n        Option::None => 0i64,\n    }\n    return r\n}\n";
    pair("letelse_some", sugar_some, manual_some, 42);

    let sugar_none = "fn main() i64 {\n    let o: Option<i64> = Option::None\n    let Option::Some(x) = o else {\n        return 7i64\n    }\n    return x + 2i64\n}\n";
    let manual_none = "fn main() i64 {\n    let o: Option<i64> = Option::None\n    let r: i64 = match o {\n        Option::Some(x) => x + 2i64,\n        Option::None => 7i64,\n    }\n    return r\n}\n";
    pair("letelse_none", sugar_none, manual_none, 7);
}

/// `while let` ↔ `loop` + `let ... else { break }`（3+2+1+0=6）。
#[test]
fn while_let_matches_loop_with_let_else_break() {
    let sugar = "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(3i64)\n    let mut sum: i64 = 0i64\n    while let Option::Some(v) = x {\n        sum = sum + v\n        if v > 0i64 {\n            x = Option::Some(v - 1i64)\n        } else {\n            x = Option::None\n        }\n    }\n    return sum\n}\n";
    let manual = "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(3i64)\n    let mut sum: i64 = 0i64\n    loop {\n        let Option::Some(v) = x else { break }\n        sum = sum + v\n        if v > 0i64 {\n            x = Option::Some(v - 1i64)\n        } else {\n            x = Option::None\n        }\n    }\n    return sum\n}\n";
    pair("whilelet", sugar, manual, 6);
}

/// `for i in a..b` ↔ `while` + 下标自增（0..10 求和 = 45）。
#[test]
fn for_range_matches_while_index_loop() {
    let sugar = "fn main() i64 {\n    let mut s: i64 = 0i64\n    for i in 0i64..10i64 {\n        s = s + i\n    }\n    return s\n}\n";
    let manual = "fn main() i64 {\n    let mut s: i64 = 0i64\n    let mut i: i64 = 0i64\n    while i < 10i64 {\n        s = s + i\n        i = i + 1i64\n    }\n    return s\n}\n";
    pair("forrange", sugar, manual, 45);
}

/// `for (a, b) in arr` 元组解构遍历 ↔ `while` + 下标 + `.0/.1`（(1+2)+(3+4)+(5+6)=21）。
#[test]
fn for_tuple_destructuring_matches_index_loop() {
    let sugar = "fn main() i64 {\n    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]\n    let mut s: i64 = 0i64\n    for (a, b) in arr {\n        s += a + b\n    }\n    return s\n}\n";
    let manual = "fn main() i64 {\n    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]\n    let mut s: i64 = 0i64\n    let mut i: usize = 0usize\n    while i < 3usize {\n        let t: (i64, i64) = arr[i]\n        s += t.0 + t.1\n        i = i + 1usize\n    }\n    return s\n}\n";
    pair("fortuple", sugar, manual, 21);
}
