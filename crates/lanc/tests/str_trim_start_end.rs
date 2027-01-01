//! 2027-01-02 GL-11c/GL-08：`str_trim_start(s) -> &str` / `str_trim_end(s) -> &str`。
//!
//! 只去掉一端 ASCII 空白（空格/TAB/LF/CR），返回原串借用子视图，不分配；`&String` 隐式转、
//! `&mut str` 只读重借；空串/全空白/无空白保持不变。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-str-trim-ends-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run(tag: &str, body: &str, mode: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-str-trim-ends-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args([mode, p.to_str().expect("utf8")])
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

const BODY: &str = r#"
fn main() i64 {
    if !str_eq(str_trim_start("  \t\n hi  "), "hi  ") { return 1i64 }
    if !str_eq(str_trim_end("  hi \t\r\n"), "  hi") { return 2i64 }
    if !str_eq(str_trim("  hi \t\n"), "hi") { return 3i64 }
    if !str_eq(str_trim_start("   "), "") { return 4i64 }
    if !str_eq(str_trim_end("   "), "") { return 5i64 }
    if !str_eq(str_trim_start(""), "") { return 6i64 }
    if !str_eq(str_trim_end(""), "") { return 7i64 }
    if !str_eq(str_trim_start("abc"), "abc") { return 8i64 }
    if !str_eq(str_trim_end("abc"), "abc") { return 9i64 }
    let s: String = string_from("  héllo  ")
    let a: &str = str_trim_start(&s)
    if !str_eq(a, "héllo  ") { return 10i64 }
    let b: &str = str_trim_end(&s)
    if !str_eq(b, "  héllo") { return 11i64 }
    let mut ms: String = string_from("  hi  ")
    let m: &mut str = &mut ms as &mut str
    let c: &str = str_trim_start(m)
    if !str_eq(c, "hi  ") { return 12i64 }
    let mut ms2: String = string_from("  hi  ")
    let m2: &mut str = &mut ms2 as &mut str
    let d: &str = str_trim_end(m2)
    if !str_eq(d, "  hi") { return 13i64 }
    return 0i64
}
"#;

#[test]
fn str_trim_start_end_run() {
    let (c, out, err) = run("run", BODY, "--run");
    assert_eq!(
        c,
        Some(0),
        "str_trim_start/str_trim_end 正例应 exit 0：{out}{err}"
    );
}

#[test]
fn str_trim_start_end_ir_uses_helpers() {
    let src = "fn main() i64 {\n    let a: &str = str_trim_start(\" x \")\n    if !str_eq(a, \"x\") { return 1i64 }\n    let b: &str = str_trim_end(\" y \")\n    if !str_eq(b, \"y\") { return 2i64 }\n    return 0i64\n}\n";
    let (c, out, err) = run("ir", src, "--emit-ir");
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    assert!(
        out.contains("define { i8*, i64 } @__man_str_trim_start(ptr %d, i64 %len)"),
        "IR 应含 trim_start helper 定义：{out}"
    );
    assert!(
        out.contains("define { i8*, i64 } @__man_str_trim_end(ptr %d, i64 %len)"),
        "IR 应含 trim_end helper 定义：{out}"
    );
}

#[test]
fn str_trim_start_end_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "start_arity0",
            "fn f() {\n    let t = str_trim_start()\n}\n",
            "E-CALL-ARITY",
            "str_trim_start",
        ),
        (
            "start_arity2",
            "fn f() {\n    let t = str_trim_start(\"a\", \"b\")\n}\n",
            "E-CALL-ARITY",
            "str_trim_start",
        ),
        (
            "start_i64",
            "fn f() {\n    let t = str_trim_start(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "str_trim_start 的参数需要 `&str`，却得到 `i64`",
        ),
        (
            "start_string_val",
            "fn f() {\n    let s = string_from(\" x \")\n    let t = str_trim_start(s)\n}\n",
            "E-TYPE-MISMATCH",
            "str_trim_start 的参数需要 `&str`，却得到 `String`",
        ),
        (
            "start_ret_i64",
            "fn f() {\n    let n: i64 = str_trim_start(\" x \")\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `i64`，却得到 `&str`",
        ),
        (
            "start_ret_mutstr",
            "fn f() {\n    let t: &mut str = str_trim_start(\" x \")\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `&mut str`，却得到 `&str`",
        ),
        (
            "end_arity0",
            "fn f() {\n    let t = str_trim_end()\n}\n",
            "E-CALL-ARITY",
            "str_trim_end",
        ),
        (
            "end_arity2",
            "fn f() {\n    let t = str_trim_end(\"a\", \"b\")\n}\n",
            "E-CALL-ARITY",
            "str_trim_end",
        ),
        (
            "end_i64",
            "fn f() {\n    let t = str_trim_end(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "str_trim_end 的参数需要 `&str`，却得到 `i64`",
        ),
        (
            "end_string_val",
            "fn f() {\n    let s = string_from(\" x \")\n    let t = str_trim_end(s)\n}\n",
            "E-TYPE-MISMATCH",
            "str_trim_end 的参数需要 `&str`，却得到 `String`",
        ),
        (
            "end_ret_i64",
            "fn f() {\n    let n: i64 = str_trim_end(\" x \")\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `i64`，却得到 `&str`",
        ),
        (
            "end_ret_mutstr",
            "fn f() {\n    let t: &mut str = str_trim_end(\" x \")\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `&mut str`，却得到 `&str`",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run(tag, body, "--check");
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}
