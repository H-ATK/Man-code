//! GL-11h（阶段 16）补强：C ABI 互操作回归（GAP-10）。
//!
//! 覆盖：
//! - `extern "C"` 函数声明 + Man `extern "C" fn` 作为 C 回调传入 libc `qsort`（函数指针 C ABI）；
//! - `#[repr(C)]` 结构体按 C ABI 由 libc `div` 按值返回（`div_t` = `{i32 quot, i32 rem}`）。
//!
//! 仍缺（如实）：ABI 版本化/版本化结构体、通用回调 ABI、可变参数 C 函数、errno 约定文档化、
//! C 库显式链接（`#[link]`/`-l`）、Man↔C 双向互测与独立复核；GAP-10 不关闭。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-ffi-c-abi-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-ffi-c-abi-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_prog(tag: &str, src: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("main.man");
    std::fs::write(&p, src).expect("写源码");
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", target_home(tag))
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// C 回调：Man `extern "C" fn` 作为比较器传给 libc `qsort`，排序结果正确。
#[test]
fn c_callback_qsort_via_extern_c_fn() {
    let src = r#"#[panic_handler]
fn on_panic() ! { loop { } }
fn load_i64(p: *const u8) i64 {
    unsafe { return *(p as *const i64) }
}
extern "C" {
    fn qsort(base: *mut u8, nmemb: usize, size: usize, compar: fn(*const u8, *const u8) -> i32)
}
extern "C" fn cmp(a: *const u8, b: *const u8) i32 {
    let x: i64 = load_i64(a)
    let y: i64 = load_i64(b)
    if x < y { return -1i32 }
    if x > y { return 1i32 }
    return 0i32
}
fn main() i64 {
    let mut arr: [i64; 5] = [5i64, 2i64, 4i64, 1i64, 3i64]
    qsort(&mut arr as *mut i64 as *mut u8, 5usize, 8usize, cmp)
    if arr[0] != 1i64 { return 1i64 }
    if arr[1] != 2i64 { return 2i64 }
    if arr[2] != 3i64 { return 3i64 }
    if arr[3] != 4i64 { return 4i64 }
    if arr[4] != 5i64 { return 5i64 }
    return 0i64
}
"#;
    let (c, out, err) = run_prog("qsort", src);
    assert_eq!(c, Some(0), "qsort C 回调程序应 exit 0：{out}{err}");
}

/// C ABI 结构体按值返回：`#[repr(C)]` 的 `Div { quot: i32, rem: i32 }` 接 libc `div`。
#[test]
fn c_repr_c_struct_return_via_div() {
    let src = r#"#[panic_handler]
fn on_panic() ! { loop { } }
#[repr(C)]
struct Div {
    quot: i32,
    rem: i32
}
extern "C" {
    fn div(a: i32, b: i32) Div
}
fn main() i64 {
    let r: Div = div(17i32, 5i32)
    if r.quot != 3i32 { return 1i64 }
    if r.rem != 2i32 { return 2i64 }
    let q: Div = div(-17i32, 5i32)
    if q.quot != -3i32 { return 3i64 }
    return 0i64
}
"#;
    let (c, out, err) = run_prog("div", src);
    assert_eq!(c, Some(0), "div 结构体返回程序应 exit 0：{out}{err}");
}
