//! 2027-01-02 GL-11c/GL-08：`str_is_char_boundary(s, i) -> bool`。
//!
//! 语义：i<=len 且（i==len 或第 i 字节不是 UTF-8 续字节 `0b10xxxxxx`）；i>len 为 false；
//! 不分配；支持 `&str`/`&String` 隐式转与 `&mut str` 只读重借。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-str-char-boundary-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-str-char-boundary-home-{tag}"));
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

#[test]
fn str_is_char_boundary_run() {
    let body = r#"
fn main() i64 {
    let s = "aé中😀"
    if !str_is_char_boundary(s, 0usize) { return 1i64 }
    if !str_is_char_boundary(s, 1usize) { return 2i64 }
    if str_is_char_boundary(s, 2usize) { return 3i64 }
    if !str_is_char_boundary(s, 3usize) { return 4i64 }
    if str_is_char_boundary(s, 4usize) { return 5i64 }
    if str_is_char_boundary(s, 5usize) { return 6i64 }
    if !str_is_char_boundary(s, 6usize) { return 7i64 }
    if str_is_char_boundary(s, 7usize) { return 8i64 }
    if str_is_char_boundary(s, 8usize) { return 9i64 }
    if str_is_char_boundary(s, 9usize) { return 10i64 }
    if !str_is_char_boundary(s, 10usize) { return 11i64 }
    if str_is_char_boundary(s, 11usize) { return 12i64 }
    if !str_is_char_boundary("", 0usize) { return 13i64 }
    if str_is_char_boundary("", 1usize) { return 14i64 }

    let st: String = string_from("é")
    if !str_is_char_boundary(&st, 0usize) { return 15i64 }
    if str_is_char_boundary(&st, 1usize) { return 16i64 }
    if !str_is_char_boundary(&st, 2usize) { return 17i64 }

    let mut ms: String = string_from("é")
    let mstr: &mut str = (&mut ms) as &mut str
    if !str_is_char_boundary(mstr, 0usize) { return 18i64 }
    if str_is_char_boundary(mstr, 1usize) { return 19i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", body, "--run");
    assert_eq!(c, Some(0), "str_is_char_boundary 正例应 exit 0：{out}{err}");
}

#[test]
fn str_is_char_boundary_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity",
            "fn f() {\n    let b: bool = str_is_char_boundary(\"a\")\n}\n",
            "E-CALL-ARITY",
            "str_is_char_boundary",
        ),
        (
            "bad_str",
            "fn f() {\n    let b: bool = str_is_char_boundary(7i64, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "str_is_char_boundary 的字符串参数",
        ),
        (
            "bad_index",
            "fn f() {\n    let b: bool = str_is_char_boundary(\"a\", 0i64)\n}\n",
            "E-TYPE-MISMATCH",
            "str_is_char_boundary 的字节下标",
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
