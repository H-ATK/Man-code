//! 2027-01-02 GL-11c/GL-08：`str::...` 文本查询路径别名。
//!
//! `str::is_char_boundary` / `str::get` / `str::trim` / `str::trim_start` / `str::trim_end` /
//! `str::contains` / `str::starts_with` / `str::ends_with` / `str::find` / `str::rfind`
//! 分别等价于对应 `str_*` 内建。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-str-aliases-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-str-aliases-home-{tag}"));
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
    let s = "  hello world  "
    if !str::starts_with(s, "  he") { return 1i64 }
    if !str::ends_with(s, "  ") { return 2i64 }
    if !str::contains(s, "lo wo") { return 3i64 }
    if str::find(s, "world") != 8i64 { return 4i64 }
    if str::rfind(s, "l") != 11i64 { return 5i64 }
    let t: &str = str::trim(s)
    if !str_eq(t, "hello world") { return 6i64 }
    let ts: &str = str::trim_start(s)
    if !str_eq(ts, "hello world  ") { return 7i64 }
    let te: &str = str::trim_end(s)
    if !str_eq(te, "  hello world") { return 8i64 }
    if !str::is_char_boundary(t, 1usize) { return 9i64 }
    let o: Option<&str> = str::get(s, 2usize, 7usize)
    let ok: bool = match o {
        Option::Some(x) => str_eq(x, "hello"),
        Option::None => false,
    }
    if !ok { return 10i64 }
    return 0i64
}
"#;

#[test]
fn str_associated_aliases_run() {
    let (c, out, err) = run("run", BODY, "--run");
    assert_eq!(c, Some(0), "str:: 路径别名正例应 exit 0：{out}{err}");
}
