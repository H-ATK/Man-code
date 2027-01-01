//! GL-11a（GAP-28）：`const fn` / 常量表达式里的 `unsafe { }` 与 `unchecked { }`。
//!
//! - `unsafe { }`：域/unsafe 检查由前端完成；常量求值按普通块求值（块内无额外权限）；
//! - `unchecked { }`：块内整数 `+ - *` 按回绕（与运行期 `unchecked` 同语义），其余溢出仍编译错误；
//! - `unchecked` 是词法作用域：不泄漏进被调 `const fn`（被调函数照常检查）。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-constunsafe-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_env(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-constunsafe-home-{tag}"));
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

fn check_env(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-constunsafe-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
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

/// 正例：const fn 内 `unsafe { return 1+2 }` 求值为 3；`unchecked { x + 1 }`（x=i64::MAX）回绕为负数。
#[test]
fn const_fn_unsafe_block_and_unchecked_wrap() {
    let body = "const fn f() i64 {\n    unsafe {\n        return 1i64 + 2i64\n    }\n}\n\nconst fn g() i64 {\n    let x: i64 = 9223372036854775807i64\n    unchecked {\n        return x + 1i64\n    }\n}\n\nconst Y: i64 = f()\nconst Z: i64 = g()\n\nfn main() i64 {\n    if Y != 3i64 {\n        return 1i64\n    }\n    if Z < 0i64 {\n        return 0i64\n    }\n    return 2i64\n}\n";
    let (c, out, err) = run_env("unsafe_ok", body);
    assert_eq!(
        c,
        Some(0),
        "const fn unsafe/unchecked 应求值正确：{out}{err}"
    );
}

/// 负例：块外（checked）整数溢出仍是编译错误（`常量表达式溢出`）。
#[test]
fn const_fn_checked_overflow_still_rejected() {
    let body = "const fn h() i64 {\n    let x: i64 = 9223372036854775807i64\n    return x + 1i64\n}\n\nconst Q: i64 = h()\n\nfn main() i64 {\n    return Q\n}\n";
    let (c, _, err) = check_env("checked_ovf", body);
    assert_eq!(c, Some(1), "checked 溢出应编译失败：{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("溢出"),
        "应报常量表达式溢出：{err}"
    );
}

/// 负例：调用方 `unchecked` 不泄漏进被调 `const fn`（被调函数内 `x + 1` 仍按 checked → 溢出错误）。
#[test]
fn unchecked_does_not_leak_into_called_const_fn() {
    let body = "const fn add1(x: i64) i64 {\n    return x + 1i64\n}\n\nconst fn outer() i64 {\n    let m: i64 = 9223372036854775807i64\n    unchecked {\n        return add1(m)\n    }\n}\n\nconst R: i64 = outer()\n\nfn main() i64 {\n    return R\n}\n";
    let (c, _, err) = check_env("no_leak", body);
    assert_eq!(c, Some(1), "`unchecked` 不应泄漏进被调 const fn：{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("溢出"),
        "应报被调函数内的常量溢出：{err}"
    );
}
