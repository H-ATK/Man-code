//! GL-04b：inherent 关联函数的方法级 const 形参（默认值实例化）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-assoc-fn-const-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-assoc-fn-const-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-assoc-fn-const-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_env(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

#[test]
fn assoc_fn_method_const_default_run() {
    prepare("assoc_const");
    let home = target_home("assoc_const");
    let text = prog(
        &[r#"struct Pair<T, U> {
    a: T,
    b: U,
}
impl<T, U> Pair<T, U> {
    fn make<const N: usize = 2>(a: T, b: U) Pair<T, U> {
        let _ = N
        return Pair::<T, U>(a, b)
    }
    fn arr<const N: usize = 3>(a: T, b: U) [u8; N] {
        let _ = a
        let _ = b
        return [0u8; N]
    }
}"#],
        r#"    let p: Pair<i64, u8> = Pair::make(1, 2)
    if p.a != 1i64 || p.b != 2u8 { return 1i64 }
    let q: Pair<i64, u8> = Pair::<i64, u8>::make(3, 4)
    if q.a != 3i64 || q.b != 4u8 { return 2i64 }
    let arr: [u8; 3] = Pair::arr(5i64, 6u8)
    if arr[0] != 0u8 { return 3i64 }
    return 0i64"#,
    );
    let src = source("assoc_const", "assoc_fn_const.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "关联函数方法级 const 默认值正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["make$k2", "arr$k3"] {
        assert!(
            mir.contains(inst),
            "MIR 应含方法 const 实例 {inst}：\n{mir}"
        );
    }
}

#[test]
fn assoc_fn_method_const_default_negative() {
    prepare("assoc_const_neg");
    let home = target_home("assoc_const_neg");
    let src = source(
        "assoc_const_neg",
        "no_default.man",
        "struct Pair<T, U> { a: T, b: U }\nimpl<T, U> Pair<T, U> {\n    fn make<const N: usize>(a: T, b: U) Pair<T, U> {\n        let _ = N\n        return Pair::<T, U>(a, b)\n    }\n}\n#[panic_handler]\nfn on_panic() ! { loop { } }\nfn main() i64 {\n    let p: Pair<i64, u8> = Pair::make(1, 2)\n    return 0i64\n}\n",
    );
    let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "无默认 const 方法形参应被拒绝：{out}{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应报 E-TYPE-MISMATCH：{err}"
    );
}
