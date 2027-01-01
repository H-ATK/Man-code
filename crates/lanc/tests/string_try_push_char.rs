//! 2027-01-02 GL-11c/GL-08：`string_try_push_char(s, ch) -> bool`。
//!
//! 可失败追加一个 UTF-8 字符（1..4 字节）；溢出/malloc 失败返回 false 且 String 不变、
//! 不 panic；成功更新长度/内容并返回 true；实参 s 须可变 String 地点。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-string-try-push-char-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_args(tag: &str, body: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-string-try-push-char-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let mut cmd = Command::new(lanc());
    cmd.args(args)
        .arg(p.to_str().expect("utf8"))
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null());
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const RUN_BODY: &str = r#"
fn main() i64 {
    let mut s: String = string_new()
    if !string_try_push_char(s, 'a') { return 1i64 }
    if !string_try_push_char(s, 'é') { return 2i64 }
    if !string_try_push_char(s, '中') { return 3i64 }
    if !string_try_push_char(s, '😀') { return 4i64 }
    if !string_eq_str(s, "aé中😀") { return 5i64 }
    if string_len(s) != 10usize { return 6i64 }
    let mut t: String = string_from("x")
    if !string_try_push_char(t, 'y') { return 7i64 }
    if !string_eq_str(t, "xy") { return 8i64 }
    let mut e: String = string_new()
    if !string_try_push_char(e, 'z') { return 9i64 }
    if string_capacity(e) < 1usize { return 10i64 }
    return 0i64
}
"#;

#[test]
fn string_try_push_char_run() {
    let (c, out, err) = run_args("run", RUN_BODY, &["--run"]);
    assert_eq!(c, Some(0), "string_try_push_char 正例应 exit 0：{out}{err}");
}

#[test]
fn string_try_push_char_ir_uses_helpers() {
    let src = "fn main() i64 {\n    let mut s: String = string_new()\n    let ok: bool = string_try_push_char(s, 'a')\n    if ok { return string_len(s) as i64 }\n    return 1i64\n}\n";
    let (c, out, err) = run_args("ir", src, &["--emit-ir"]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    assert!(
        out.contains("define i1 @__man_string_try_push_char(ptr %s, i32 %cp)"),
        "IR 应含 try_push_char helper 定义：{out}"
    );
    assert!(
        out.contains("define i1 @__man_string_try_reserve(ptr %s, i64 %add)"),
        "IR 应含依赖的 try_reserve helper 定义：{out}"
    );
}

#[test]
fn string_try_push_char_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity1",
            "fn f() {\n    let mut s: String = string_new()\n    let ok = string_try_push_char(s)\n}\n",
            "E-CALL-ARITY",
            "string_try_push_char",
        ),
        (
            "bad_first",
            "fn f() {\n    let n: i64 = 1i64\n    let ok = string_try_push_char(n, 'a')\n}\n",
            "E-TYPE-MISMATCH",
            "第一参必须是 `String`",
        ),
        (
            "immutable_receiver",
            "fn f() {\n    let s: String = string_new()\n    let ok = string_try_push_char(s, 'a')\n}\n",
            "E-TYPE-MISMATCH",
            "必须是可变地点（`let mut s`）",
        ),
        (
            "bad_char",
            "fn f() {\n    let mut s: String = string_new()\n    let ok = string_try_push_char(s, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "string_try_push_char 的字符",
        ),
        (
            "no_alloc",
            "#[no_alloc]\nfn f() {\n    let mut s: String = string_new()\n    let ok = string_try_push_char(s, 'a')\n    if !ok { }\n}\n",
            "E-UNSUPPORTED",
            "不能用分配器",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run_args(tag, body, &["--check"]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}

#[test]
fn string_try_push_char_platform_gate() {
    let body = "fn main() i64 {\n    let mut s: String = string_new()\n    let ok = string_try_push_char(s, 'a')\n    if ok { return 0i64 }\n    return 1i64\n}\n";
    let (c, _out, err) = run_args("platform", body, &["--check", "--freestanding"]);
    assert_eq!(c, Some(1), "freestanding 无分配器应拒绝：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC") && err.contains("string_try_push_char"),
        "应报 E-PLATFORM-NO-ALLOC 且点名 string_try_push_char：{err}"
    );
}
