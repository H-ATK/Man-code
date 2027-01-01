//! GL-11a（GAP-28）：`const fn` 常量求值内的 `let ... else`（GL-04f 新语法进常量上下文）。
//!
//! 覆盖：`Option::Some(x)` 载荷绑定 + `None` 走发散 else；字面量模式 + `else { continue }` 循环；
//! 自定义枚举双载荷绑定 + 无载荷变体走 else。模式口径与 `match` 一致（单层：`_`/变体/字面量）。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-constle-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_prog(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-constle-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn run_ok(tag: &str, body: &str) {
    let (c, out, err) = run_prog(tag, body);
    assert_eq!(c, Some(0), "[{tag}] 常量求值结果应为 0：{out}{err}");
}

/// `Option::Some(x)` 绑定 + `None` 走发散 else（42 / 7）。
#[test]
fn const_fn_let_else_binds_option_payload() {
    let body = "const fn f(o: Option<i64>) i64 {\n    let Option::Some(x) = o else {\n        return 7i64\n    }\n    return x + 1i64\n}\n\nconst A: i64 = f(Option::Some(41i64))\nconst B: i64 = f(Option::None)\n\nfn main() i64 {\n    if A != 42i64 {\n        return 1i64\n    }\n    if B != 7i64 {\n        return 2i64\n    }\n    return 0i64\n}\n";
    run_ok("opt", body);
}

/// 字面量模式 + `else { continue }`：循环到 i==3 命中，s=10。
#[test]
fn const_fn_let_else_literal_and_continue_in_loop() {
    let body = "const fn sum_until() i64 {\n    let mut i: i64 = 0i64\n    let mut s: i64 = 0i64\n    loop {\n        let 3i64 = i else {\n            i = i + 1i64\n            continue\n        }\n        s = s + 10i64\n        break\n    }\n    return s\n}\n\nconst S: i64 = sum_until()\n\nfn main() i64 {\n    if S != 10i64 {\n        return 1i64\n    }\n    return 0i64\n}\n";
    run_ok("loop", body);
}

/// 自定义枚举双载荷绑定 + 无载荷变体走 else（20+22=42 / 0）。
#[test]
fn const_fn_let_else_custom_enum_two_payloads() {
    let body = "enum E {\n    A(i64, i64),\n    B,\n}\n\nconst fn f(e: E) i64 {\n    let E::A(a, b) = e else {\n        return 0i64\n    }\n    return a + b\n}\n\nconst R1: i64 = f(E::A(20i64, 22i64))\nconst R2: i64 = f(E::B)\n\nfn main() i64 {\n    if R1 != 42i64 {\n        return 1i64\n    }\n    if R2 != 0i64 {\n        return 2i64\n    }\n    return 0i64\n}\n";
    run_ok("enum", body);
}
