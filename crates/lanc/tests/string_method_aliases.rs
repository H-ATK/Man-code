//! 2027-01-02 GL-11c/GL-08：`String::...` 操作路径别名。
//!
//! 覆盖 `String::push_str`/`push_char`/`try_push_char`/`len`/`capacity`/`truncate`/`pop`/
//! `remove`/`insert`/`clear`/`reverse`/`replace`/`try_truncate` 等（与 `string_*` 内建对应）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-string-method-aliases-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-string-method-aliases-home-{tag}"));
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
    let mut s: String = String::new()
    String::push_str(s, "ab")
    if String::len(s) != 2usize { return 1i64 }
    if String::capacity(s) < 2usize { return 2i64 }
    String::push_char(s, 'é')
    if !String::eq_str(s, "abé") { return 3i64 }
    let ok: bool = String::try_push_char(s, '中')
    if !ok { return 4i64 }
    if String::len(s) != 7usize { return 5i64 }
    String::truncate(s, 2usize)
    if !String::eq_str(s, "ab") { return 6i64 }
    let p: char = String::pop(s)
    if p != 'b' { return 7i64 }
    if String::len(s) != 1usize { return 8i64 }
    String::insert(s, 1usize, 'c')
    if !String::eq_str(s, "ac") { return 9i64 }
    let r: char = String::remove(s, 1usize)
    if r != 'c' { return 10i64 }
    if !String::eq_str(s, "a") { return 11i64 }
    String::clear(s)
    if String::len(s) != 0usize { return 12i64 }
    let tok: bool = String::try_truncate(s, 0usize)
    if !tok { return 13i64 }
    let rev: String = String::reverse("abc")
    if !String::eq_str(rev, "cba") { return 14i64 }
    let rep: String = String::replace("aba", "a", "x")
    if !String::eq_str(rep, "xbx") { return 15i64 }
    return 0i64
}
"#;

#[test]
fn string_method_aliases_run() {
    let (c, out, err) = run("run", BODY, "--run");
    assert_eq!(c, Some(0), "String 操作路径别名正例应 exit 0：{out}{err}");
}
