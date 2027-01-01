//! 2027-01-02 GL-11c/GL-08：`str_get(s, start, end) -> Option<&str>`。
//!
//! 字节范围 `start<=end<=len` 且两端均为字符边界 -> Some(子视图)；否则 None（不 panic、不分配）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-str-get-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-str-get-home-{tag}"));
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

const GET_BODY: &str = r#"
fn main() i64 {
    let s = "aé中😀"
    let a: bool = match str_get(s, 0usize, 1usize) {
        Option::Some(t) => str_eq(t, "a"),
        Option::None => false,
    }
    if !a { return 1i64 }
    let b: bool = match str_get(s, 1usize, 3usize) {
        Option::Some(t) => str_eq(t, "é"),
        Option::None => false,
    }
    if !b { return 2i64 }
    let c: bool = match str_get(s, 3usize, 6usize) {
        Option::Some(t) => str_eq(t, "中"),
        Option::None => false,
    }
    if !c { return 3i64 }
    let d: bool = match str_get(s, 6usize, 10usize) {
        Option::Some(t) => str_eq(t, "😀"),
        Option::None => false,
    }
    if !d { return 4i64 }
    let e: bool = match str_get(s, 0usize, 10usize) {
        Option::Some(t) => str_eq(t, s),
        Option::None => false,
    }
    if !e { return 5i64 }
    let f: bool = match str_get(s, 1usize, 1usize) {
        Option::Some(t) => str_eq(t, ""),
        Option::None => false,
    }
    if !f { return 6i64 }
    let g: bool = match str_get(s, 10usize, 10usize) {
        Option::Some(t) => str_eq(t, ""),
        Option::None => false,
    }
    if !g { return 7i64 }
    let h: bool = match str_get(s, 0usize, 2usize) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !h { return 8i64 }
    let i: bool = match str_get(s, 2usize, 3usize) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !i { return 9i64 }
    let j: bool = match str_get(s, 3usize, 2usize) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !j { return 10i64 }
    let k: bool = match str_get(s, 0usize, 11usize) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !k { return 11i64 }
    let st: String = string_from("abc")
    let l: bool = match str_get(&st, 1usize, 2usize) {
        Option::Some(t) => str_eq(t, "b"),
        Option::None => false,
    }
    if !l { return 12i64 }
    return 0i64
}
"#;

#[test]
fn str_get_run() {
    let (c, out, err) = run("run", GET_BODY, "--run");
    assert_eq!(c, Some(0), "str_get 正例应 exit 0：{out}{err}");
}

#[test]
fn str_get_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity",
            "fn f() {\n    let o: Option<&str> = str_get(\"a\", 0usize)\n}\n",
            "E-CALL-ARITY",
            "str_get",
        ),
        (
            "bad_str",
            "fn f() {\n    let o: Option<&str> = str_get(7i64, 0usize, 1usize)\n}\n",
            "E-TYPE-MISMATCH",
            "str_get 的字符串参数",
        ),
        (
            "bad_start",
            "fn f() {\n    let o: Option<&str> = str_get(\"a\", 0i64, 1usize)\n}\n",
            "E-TYPE-MISMATCH",
            "str_get 的起点",
        ),
        (
            "bad_end",
            "fn f() {\n    let o: Option<&str> = str_get(\"a\", 0usize, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "str_get 的终点",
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
