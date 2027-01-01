//! 2027-01-02 GL-08/GL-11c：`string_try_from(&str) -> Option<String>`（`String::try_from` 同义）。
//!
//! 覆盖：成功 `Some(String)` 内容/长度/空串、别名调用；IR helper 的 null/溢出分支不 panic；
//! 诊断边界（arity、参类型、错误期望类型、CS 内分配、`#[no_alloc]`）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-string-try-from-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-string-try-from-home-{tag}"));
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
fn string_try_from_some_and_alias_run() {
    let body = r#"
fn check_opt(o: Option<String>, want_len: usize, want: &str) i64 {
    let ok: bool = match o {
        Option::Some(s) => string_len(s) == want_len && string_eq_str(s, want),
        Option::None => false,
    }
    if ok { return 0i64 }
    return 100i64
}

fn main() i64 {
    let o: Option<String> = string_try_from("hello")
    let r: i64 = check_opt(o, 5usize, "hello")
    if r != 0i64 { return r }
    let a: Option<String> = String::try_from("abc")
    let ra: i64 = check_opt(a, 3usize, "abc")
    if ra != 0i64 { return 20i64 + ra }
    let z: Option<String> = string_try_from("")
    let rz: i64 = check_opt(z, 0usize, "")
    if rz != 0i64 { return 40i64 + rz }
    return 0i64
}
"#;
    let (c, out, err) = run("some", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "string_try_from/String::try_from 成功路径应 exit 0：{out}{err}"
    );
}

#[test]
fn string_try_from_helper_has_no_panic_branch() {
    let body = r#"
fn main() i64 {
    let o: Option<String> = string_try_from("hello")
    let n: i64 = match o {
        Option::Some(s) => string_len(s) as i64,
        Option::None => 0i64,
    }
    return n - 5i64
}
"#;
    let (c, ir, err) = run("ir", body, "--emit-ir");
    assert_eq!(c, Some(0), "--emit-ir 应通过：{err}");
    let start = ir
        .find("define { i1, ptr, i64, i64 } @__man_string_try_from(")
        .expect("应发射 @__man_string_try_from helper");
    let rest = &ir[start..];
    let end = rest.find("\n}\n").expect("helper 应有结尾");
    let helper = &rest[..end];
    assert!(
        helper.contains("icmp eq i64 %n, -1") && helper.contains("icmp eq ptr %buf, null"),
        "helper 应含溢出与 malloc null 检查：{helper}"
    );
    assert!(
        helper.contains("i1 false") && !helper.contains("@l.panic"),
        "分配失败路径应返回 None，不 panic：{helper}"
    );
}

#[test]
fn string_try_from_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity",
            "fn f() {\n    let o: Option<String> = string_try_from()\n}\n",
            "E-CALL-ARITY",
            "string_try_from",
        ),
        (
            "badarg",
            "fn f() {\n    let o: Option<String> = string_try_from(7i64)\n}\n",
            "E-TYPE-MISMATCH",
            "string_try_from 的参数",
        ),
        (
            "wrong_expected",
            "fn f() {\n    let s: String = string_try_from(\"a\")\n}\n",
            "E-TYPE-MISMATCH",
            "Option<String>",
        ),
        (
            "cs",
            "fn f() {\n    let cs = critical_section_enter()\n    let o: Option<String> = string_try_from(\"a\")\n    drop(cs)\n}\n",
            "E-CS-EFFECT",
            "string_try_from",
        ),
        (
            "noalloc",
            "#[no_alloc]\nfn g() {\n    let o: Option<String> = string_try_from(\"a\")\n}\n",
            "E-UNSUPPORTED",
            "no_alloc",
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
