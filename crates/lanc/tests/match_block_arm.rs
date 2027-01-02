//! 2027-01-02 GL-04f：`match` 分支体允许块体 `pat => { ... }`（块尾仍须 `()`/`!`）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(tag: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-match-block-{}", std::process::id()))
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
            std::env::temp_dir().join(format!("lanc-match-block-home-{tag}")),
        )
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

#[test]
fn match_arm_block_bodies_run() {
    let text = format!(
        "{HDR}fn classify(x: i64) i64 {{
    let mut acc: i64 = 0i64
    match x {{
        0 => {{
            acc = 10i64
            return acc
        }}
        1 => {{
            acc = 20i64
            return acc
        }}
        _ => {{
            return 30i64
        }}
    }}
}}
fn side(x: i64) i64 {{
    let mut r: i64 = 0i64
    match x {{
        0 => {{
            r = 5i64
        }}
        _ => {{
            r = 7i64
        }}
    }}
    return r
}}
fn main() i64 {{
    if classify(0i64) != 10i64 {{ return 1i64 }}
    if classify(1i64) != 20i64 {{ return 2i64 }}
    if classify(9i64) != 30i64 {{ return 3i64 }}
    if side(0i64) != 5i64 {{ return 4i64 }}
    if side(9i64) != 7i64 {{ return 5i64 }}
    return 0i64
}}
"
    );
    let src = source("run", &text);
    let (c, out, err) = run("run", &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "块体 match 分支应运行成功：{out}{err}");
}

#[test]
fn match_arm_block_tail_must_be_unit_or_never() {
    let text = format!(
        "{HDR}fn bad(x: i64) i64 {{
    match x {{
        0 => {{
            5i64
        }}
        _ => {{
            return 1i64
        }}
    }}
    return 0i64
}}
fn main() i64 {{ return bad(0i64) }}
"
    );
    let src = source("tail", &text);
    let (c, out, err) = run("tail", &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "非 ()/! 的块尾应被拒绝：{out}{err}");
    assert!(err.contains("E-BLOCK-TAIL"), "应报 E-BLOCK-TAIL：{err}");
}
