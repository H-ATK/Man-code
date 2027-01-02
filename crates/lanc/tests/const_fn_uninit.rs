//! 2027-01-02 GL-11a：`const fn` 未初始化 `let mut x; x = ...` 常量求值；读未初始化仍 E-UNINIT-USE。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(tag: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-uninit-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join("t.man");
    std::fs::write(&p, text).expect("写源码");
    p
}

fn run(tag: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env(
            "MAN_HOME",
            std::env::temp_dir().join(format!("lanc-const-uninit-home-{tag}")),
        )
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn const_fn_uninitialized_local_assigned_before_read() {
    let text = "#[panic_handler]\nfn on_panic() ! { loop { } }\nconst fn f() usize {\n    let mut x: usize\n    x = 5usize\n    return x\n}\nconst V: usize = f()\nfn main() i64 {\n    if V != 5usize { return 1i64 }\n    return 0i64\n}\n";
    let src = source("ok", text);
    let (c, out, err) = run("ok", &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "const fn 未初始化 let 赋值后读取应成功：{out}{err}"
    );
}

#[test]
fn const_fn_uninitialized_read_is_still_rejected() {
    let text = "#[panic_handler]\nfn on_panic() ! { loop { } }\nconst fn bad() usize {\n    let mut x: usize\n    return x\n}\nconst V: usize = bad()\nfn main() i64 {\n    return 0i64\n}\n";
    let src = source("bad", text);
    let (c, out, err) = run("bad", &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "读取未初始化局部应被拒绝：{out}{err}");
    assert!(err.contains("E-UNINIT-USE"), "应报 E-UNINIT-USE：{err}");
}
