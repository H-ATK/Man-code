//! 2027-01-02 GL-11a/GL-04f：`const fn` 内 `match` 分支块体（`pat => { ... }`）常量求值。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(tag: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-match-block-{}", std::process::id()))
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
            std::env::temp_dir().join(format!("lanc-const-match-block-home-{tag}")),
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
fn const_fn_match_arm_blocks_evaluate() {
    let text = format!(
        "{HDR}const fn get(o: Option<usize>) usize {{
    match o {{
        Option::Some(x) => {{
            return x
        }}
        Option::None => {{
            return 0usize
        }}
    }}
}}
const fn side(o: Option<usize>) usize {{
    let mut r: usize = 7usize
    match o {{
        Option::Some(x) => {{
            r = x
        }}
        Option::None => {{
            r = 0usize
        }}
    }}
    return r
}}
const fn pick(x: usize) usize {{
    match x {{
        1usize if x > 0usize => {{
            return 10usize
        }}
        _ => {{
            return 20usize
        }}
    }}
}}
const fn block_tail(x: usize) usize {{
    {{
        return x
    }}
}}
const A: usize = get(Option::Some(9usize))
const B: usize = side(Option::Some(5usize))
const C: usize = side(Option::None)
const D: usize = pick(1usize)
const E: usize = pick(2usize)
const F: usize = block_tail(11usize)
fn main() i64 {{
    if A != 9usize {{ return 1i64 }}
    if B != 5usize {{ return 2i64 }}
    if C != 0usize {{ return 3i64 }}
    if D != 10usize {{ return 4i64 }}
    if E != 20usize {{ return 5i64 }}
    if F != 11usize {{ return 6i64 }}
    return 0i64
}}
"
    );
    let src = source("run", &text);
    let (c, out, err) = run("run", &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "const fn match 块体应运行成功：{out}{err}");
}
