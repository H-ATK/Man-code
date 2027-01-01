//! GL-11a（GAP-28）：`const fn` 常量求值的 for-each 迭代源——数组值、`&数组`、`&mut 数组`
//! （Copy 元素按值迭代，与运行期 `for x in &arr` 对 Copy 元素语义一致）；切片/Vec 仍显式拒绝。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-cfe-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_prog(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-cfe-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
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

/// 三种迭代源（`arr` / `&arr` / `&mut arr`）都得到 1+2+3=6。
#[test]
fn const_fn_for_each_array_by_value_and_by_ref() {
    let body = "const fn sum_val() i64 {\n    let arr: [i64; 3] = [1i64, 2i64, 3i64]\n    let mut s: i64 = 0i64\n    for x in arr {\n        s = s + x\n    }\n    return s\n}\n\nconst fn sum_ref() i64 {\n    let arr: [i64; 3] = [1i64, 2i64, 3i64]\n    let mut s: i64 = 0i64\n    for x in &arr {\n        s = s + x\n    }\n    return s\n}\n\nconst fn sum_mut() i64 {\n    let mut arr: [i64; 3] = [1i64, 2i64, 3i64]\n    let mut s: i64 = 0i64\n    for x in &mut arr {\n        s = s + x\n    }\n    return s\n}\n\nconst A: i64 = sum_val()\nconst B: i64 = sum_ref()\nconst C: i64 = sum_mut()\n\nfn main() i64 {\n    if A != 6i64 {\n        return 1i64\n    }\n    if B != 6i64 {\n        return 2i64\n    }\n    if C != 6i64 {\n        return 3i64\n    }\n    return 0i64\n}\n";
    let (c, out, err) = run_prog("three", body);
    assert_eq!(c, Some(0), "三种迭代源都应求值为 6：{out}{err}");
}

/// `for x in &arr` 里 `continue`/`break` 生效：arr=[1,2,3,4] → x=1 累加、x=2 continue、x=3 break → s=1。
#[test]
fn const_fn_for_each_ref_honors_break_and_continue() {
    let body = "const fn f() i64 {\n    let arr: [i64; 4] = [1i64, 2i64, 3i64, 4i64]\n    let mut s: i64 = 0i64\n    for x in &arr {\n        if x == 2i64 {\n            continue\n        }\n        if x == 3i64 {\n            break\n        }\n        s = s + x\n    }\n    return s\n}\n\nconst S: i64 = f()\n\nfn main() i64 {\n    if S != 1i64 {\n        return 1i64\n    }\n    return 0i64\n}\n";
    let (c, out, err) = run_prog("bc", body);
    assert_eq!(
        c,
        Some(0),
        "for x in &arr 的 break/continue 应生效：{out}{err}"
    );
}
