//! 2027-01-02 GL-11c/GL-08：`string_try_with_capacity(n) -> Option<String>`。
//!
//! `Some` = 空串且容量 n（n==0 不分配、cap=0）；malloc 失败 = `None`（不 panic）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!(
            "lanc-string-try-with-capacity-{}",
            std::process::id()
        ))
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
    let home = std::env::temp_dir().join(format!("lanc-string-try-with-capacity-home-{tag}"));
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
    let o: Option<String> = string_try_with_capacity(16usize)
    let ok: bool = match o {
        Option::Some(s) => string_len(s) == 0usize && string_capacity(s) >= 16usize,
        Option::None => false,
    }
    if !ok { return 1i64 }
    let o2: Option<String> = string_try_with_capacity(1usize)
    let ok2: bool = match o2 {
        Option::Some(s) => string_len(s) == 0usize && string_capacity(s) >= 1usize,
        Option::None => false,
    }
    if !ok2 { return 2i64 }
    let z: Option<String> = string_try_with_capacity(0usize)
    let zok: bool = match z {
        Option::Some(s) => string_len(s) == 0usize && string_capacity(s) == 0usize,
        Option::None => false,
    }
    if !zok { return 3i64 }
    return 0i64
}
"#;

#[test]
fn string_try_with_capacity_run() {
    let (c, out, err) = run_args("run", RUN_BODY, &["--run"]);
    assert_eq!(
        c,
        Some(0),
        "string_try_with_capacity 正例应 exit 0：{out}{err}"
    );
}

#[test]
fn string_try_with_capacity_ir_uses_helper() {
    let src = "fn main() i64 {\n    let o: Option<String> = string_try_with_capacity(8usize)\n    return match o {\n        Option::Some(s) => string_len(s) as i64,\n        Option::None => 1i64,\n    }\n}\n";
    let (c, out, err) = run_args("ir", src, &["--emit-ir"]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    assert!(
        out.contains("define { i1, ptr, i64, i64 } @__man_string_try_with_capacity(i64 %n)"),
        "IR 应含 string_try_with_capacity helper 定义：{out}"
    );
    assert!(
        out.contains("call { i1, ptr, i64, i64 } @__man_string_try_with_capacity(i64"),
        "IR 应调用 helper：{out}"
    );
}

#[test]
fn string_try_with_capacity_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity0",
            "fn f() {\n    let o: Option<String> = string_try_with_capacity()\n}\n",
            "E-CALL-ARITY",
            "string_try_with_capacity",
        ),
        (
            "bad_arg",
            "fn f() {\n    let o: Option<String> = string_try_with_capacity(8i64)\n}\n",
            "E-TYPE-MISMATCH",
            "string_try_with_capacity 的容量",
        ),
        (
            "bad_expected",
            "fn f() {\n    let n: i64 = string_try_with_capacity(8usize)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `i64`，却得到 `Option<String>`",
        ),
        (
            "no_alloc",
            "#[no_alloc]\nfn f() {\n    let o: Option<String> = string_try_with_capacity(8usize)\n}\n",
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
fn string_try_with_capacity_platform_gate() {
    let body = "fn main() i64 {\n    let o: Option<String> = string_try_with_capacity(8usize)\n    return 0i64\n}\n";
    let (c, _out, err) = run_args("platform", body, &["--check", "--freestanding"]);
    assert_eq!(c, Some(1), "freestanding 无分配器应拒绝：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC") && err.contains("string_try_with_capacity"),
        "应报 E-PLATFORM-NO-ALLOC 且点名 string_try_with_capacity：{err}"
    );
}
