//! 2027-01-02 GL-11c/GL-08：`string_try_truncate(s, new_len) -> bool`。
//!
//! 越界或非 UTF-8 字符边界返回 false 且 String 不变；成功改 len 返回 true；不分配、不 panic。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-string-try-truncate-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-string-try-truncate-home-{tag}"));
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
    let mut s: String = string_from("hé中")
    if !string_try_truncate(s, 3usize) { return 1i64 }
    if !string_eq_str(s, "hé") { return 2i64 }
    if string_len(s) != 3usize { return 3i64 }
    if !string_try_truncate(s, 1usize) { return 4i64 }
    if !string_eq_str(s, "h") { return 5i64 }
    if string_try_truncate(s, 2usize) { return 6i64 }
    if !string_eq_str(s, "h") { return 7i64 }
    let mut t: String = string_from("é")
    if string_try_truncate(t, 1usize) { return 8i64 }
    if !string_eq_str(t, "é") { return 9i64 }
    if !string_try_truncate(t, 2usize) { return 10i64 }
    if !string_eq_str(t, "é") { return 11i64 }
    let mut e: String = string_new()
    if !string_try_truncate(e, 0usize) { return 12i64 }
    if !string_eq_str(e, "") { return 13i64 }
    return 0i64
}
"#;

#[test]
fn string_try_truncate_run() {
    let (c, out, err) = run("run", BODY, "--run");
    assert_eq!(c, Some(0), "string_try_truncate 正例应 exit 0：{out}{err}");
}

#[test]
fn string_try_truncate_ir_uses_helper() {
    let src = "fn main() i64 {\n    let mut s: String = string_from(\"abc\")\n    if !string_try_truncate(s, 1usize) { return 1i64 }\n    return string_len(s) as i64\n}\n";
    let (c, out, err) = run("ir", src, "--emit-ir");
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    assert!(
        out.contains("define i1 @__man_string_try_truncate(ptr %s, i64 %n)"),
        "IR 应含 try_truncate helper 定义：{out}"
    );
    assert!(
        out.contains("call i1 @__man_string_try_truncate(ptr"),
        "IR 应调用 helper：{out}"
    );
}

#[test]
fn string_try_truncate_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity1",
            "fn f() {\n    let mut s: String = string_new()\n    let ok = string_try_truncate(s)\n}\n",
            "E-CALL-ARITY",
            "string_try_truncate",
        ),
        (
            "bad_first",
            "fn f() {\n    let n: i64 = 1i64\n    let ok = string_try_truncate(n, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "第一参必须是 `String`",
        ),
        (
            "immutable_receiver",
            "fn f() {\n    let s: String = string_new()\n    let ok = string_try_truncate(s, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "必须是可变地点（`let mut s`）",
        ),
        (
            "bad_new_len",
            "fn f() {\n    let mut s: String = string_new()\n    let ok = string_try_truncate(s, 0i64)\n}\n",
            "E-TYPE-MISMATCH",
            "string_try_truncate 的新长度",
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
