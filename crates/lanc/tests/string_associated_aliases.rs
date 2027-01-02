//! 2027-01-02 GL-11c/GL-08：`String` 构造器路径别名。
//!
//! `String::new` / `String::from` / `String::with_capacity` / `String::try_with_capacity`
//! 分别等价于 `string_new` / `string_from` / `string_with_capacity` / `string_try_with_capacity`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-string-aliases-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-string-aliases-home-{tag}"));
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
    let a: String = String::new()
    if string_len(a) != 0usize { return 1i64 }
    let b: String = String::from("hi")
    if !string_eq_str(b, "hi") { return 2i64 }
    let mut c: String = String::with_capacity(8usize)
    if string_len(c) != 0usize { return 3i64 }
    if string_capacity(c) < 8usize { return 4i64 }
    if !string_try_push_str(c, "ok") { return 5i64 }
    if !string_eq_str(c, "ok") { return 6i64 }
    let o: Option<String> = String::try_with_capacity(4usize)
    let ok: bool = match o {
        Option::Some(s) => string_len(s) == 0usize && string_capacity(s) >= 4usize,
        Option::None => false,
    }
    if !ok { return 7i64 }
    let z: Option<String> = String::try_with_capacity(0usize)
    let zok: bool = match z {
        Option::Some(s) => string_len(s) == 0usize && string_capacity(s) == 0usize,
        Option::None => false,
    }
    if !zok { return 8i64 }
    return 0i64
}
"#;

#[test]
fn string_associated_aliases_run() {
    let (c, out, err) = run("run", BODY, "--run");
    assert_eq!(c, Some(0), "String 构造器别名正例应 exit 0：{out}{err}");
}
