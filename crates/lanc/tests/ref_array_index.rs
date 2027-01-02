//! 2027-01-02 GL-11a/GL-04f：引用到固定数组的下标自动解引用（`&[T; N]`/`&mut [T; N]`/`&&[T; N]`）。
//!
//! 覆盖：只读下标、`&mut` 写、复合赋值、函数参数、数组边界保持不变。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-ref-array-index-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-ref-array-index-home-{tag}"));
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
fn ref_array_index_run() {
    let body = r#"
fn sum(q: &[i64; 3]) i64 { return q[0] + q[2] }
fn ssum(q: &&[i64]) i64 { return q[0] + q[1] }
fn fill(q: &mut [i64; 3]) {
    q[0] = 2i64
    q[1] = 9i64
}
fn inc(q: &mut [i64; 3]) {
    q[0] += 1i64
}
fn bump(q: &mut [i64; 3]) {
    q[2] = q[0] + q[1]
}
fn main() i64 {
    let a: [i64; 3] = [4i64, 5i64, 6i64]
    if sum(&a) != 10i64 { return 1i64 }
    let mut b: [i64; 3] = [1i64, 2i64, 3i64]
    fill(&mut b)
    if b[0] != 2i64 { return 2i64 }
    if b[1] != 9i64 { return 2i64 }
    inc(&mut b)
    if b[0] != 3i64 { return 3i64 }
    let r = &a
    let s = &r
    if s[2] != 6i64 { return 4i64 }
    let sl: &[i64] = &a[..]
    let rs = &sl
    if rs[0] != 4i64 { return 6i64 }
    if ssum(&sl) != 9i64 { return 7i64 }
    let rrs: &&&[i64] = &rs
    if rrs[2] != 6i64 { return 8i64 }
    let mut c: [i64; 3] = [1i64, 2i64, 3i64]
    bump(&mut c)
    if c[2] != 3i64 { return 5i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "引用数组下标（读/写/复合赋值/引用链/参数）应运行 exit 0：{out}{err}"
    );
}

#[test]
fn ref_array_index_bounds_checked() {
    let body = r#"
fn main() i64 {
    let a: [i64; 2] = [1i64, 2i64]
    let q = &a
    return q[2]
}
"#;
    let (c, out, err) = run("bounds", body, "--check");
    assert_eq!(c, Some(1), "引用数组的常量越界下标应报错：{out}{err}");
    assert!(err.contains("越界"), "应报下标越界：{out}{err}");
}
