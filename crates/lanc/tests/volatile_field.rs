//! 回归（2027-01-01，OQ-U-05 S5 顺带发现并修复）：`Volatile<T>`/`Mmio<T>` 在 LLVM 里必须是 `T` 本身。
//!
//! 既有缺陷：`ty.rs` 把 `Volatile<T>`/`Mmio<T>` 并进 `SpinLock/Once` 的 `{ i64, T }` 隐藏布局分支，
//! 导致**结构体字段**的 LLVM 类型大小/对齐与 `layout_of` 不符（字段偏移按 layout 算 → 读出错值）。
//! 修复后：结构体里的 volatile/mmio 字段布局、整字 volatile 读写、嵌套/数组元素均正确。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-volatile-field-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-volatile-field-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-volatile-field-home-{tag}"));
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

/// 结构体里的 `Volatile<u32>`/`Mmio<u16>` 字段：布局按 layout_of（T 本身），字段偏移正确；
/// volatile/mmio load/store 读写的正是该字段（邻居字段不被踩）；`size_of`/`offset_of` 一致。
#[test]
fn volatile_and_mmio_struct_fields_keep_layout_and_runtime() {
    prepare("basic");
    let home = target_home("basic");
    let text = prog(
        &[r#"struct Mix {
    a: u8,
    v: Volatile<u32>,
    m: Mmio<u16>,
    b: u8,
}"#],
        r#"    // 布局：a@0(1) v@4(4) m@8(2) b@10(1) → 尾部对齐 4 → 12/4
    if size_of::<Mix>() != 12usize { return 1i64 }
    if align_of::<Mix>() != 4usize { return 2i64 }
    if offset_of(Mix, a) != 0usize { return 3i64 }
    if offset_of(Mix, v) != 4usize { return 4i64 }
    if offset_of(Mix, m) != 8usize { return 5i64 }
    if offset_of(Mix, b) != 10usize { return 6i64 }
    let mut x: Mix = Mix(3u8, volatile_new(7u32), mmio_new(300u16), 9u8)
    if x.a != 3u8 { return 7i64 }
    if x.b != 9u8 { return 8i64 }
    let mut vr: u32 = 0u32
    unsafe { vr = volatile_read(x.v) }
    if vr != 7u32 { return 9i64 }
    unsafe { volatile_write(x.v, 11u32) }
    let mut vr2: u32 = 0u32
    unsafe { vr2 = volatile_read(x.v) }
    if vr2 != 11u32 { return 10i64 }
    let mut mr: u16 = 0u16
    unsafe { mr = mmio_read(x.m) }
    if mr != 300u16 { return 11i64 }
    unsafe { mmio_write(x.m, 400u16) }
    let mut mr2: u16 = 0u16
    unsafe { mr2 = mmio_read(x.m) }
    if mr2 != 400u16 { return 12i64 }
    // 邻居字段不受 volatile 写影响
    if x.a != 3u8 { return 13i64 }
    if x.b != 9u8 { return 14i64 }
    return 0i64"#,
    );
    let src = source("basic", "volatile_field_basic.man", &text);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "结构体 volatile/mmio 字段布局与读写应正确：{err}"
    );
}

/// 嵌套结构体 / 数组元素里的 volatile 字段（偏移累计 + 步长）同样正确。
#[test]
fn volatile_fields_in_nested_struct_and_array_elements() {
    prepare("nested");
    let home = target_home("nested");
    let text = prog(
        &[r#"struct Inner {
    tag: u8,
    reg: Volatile<u32>,
}

struct Outer {
    head: u8,
    inner: Inner,
    tail: u8,
}"#],
        r#"    // Inner: tag@0(1) reg@4(4) → 8/4；Outer: head@0(1) inner@4(8) tail@12(1) → 16/4
    if size_of::<Inner>() != 8usize { return 1i64 }
    if offset_of(Inner, reg) != 4usize { return 2i64 }
    if size_of::<Outer>() != 16usize { return 3i64 }
    if offset_of(Outer, inner) != 4usize { return 4i64 }
    if offset_of(Outer, tail) != 12usize { return 5i64 }
    let mut o: Outer = Outer(1u8, Inner(2u8, volatile_new(77u32)), 3u8)
    let mut r: u32 = 0u32
    unsafe { r = volatile_read(o.inner.reg) }
    if r != 77u32 { return 6i64 }
    unsafe { volatile_write(o.inner.reg, 99u32) }
    let mut r2: u32 = 0u32
    unsafe { r2 = volatile_read(o.inner.reg) }
    if r2 != 99u32 { return 7i64 }
    if o.inner.tag != 2u8 { return 8i64 }
    if o.tail != 3u8 { return 9i64 }

    let mut arr: [Inner; 2] = [Inner(10u8, volatile_new(500u32)), Inner(20u8, volatile_new(600u32))]
    let mut a0: u32 = 0u32
    let mut a1: u32 = 0u32
    unsafe { a0 = volatile_read(arr[0].reg) }
    unsafe { a1 = volatile_read(arr[1].reg) }
    if a0 != 500u32 { return 10i64 }
    if a1 != 600u32 { return 11i64 }
    unsafe { volatile_write(arr[1].reg, 700u32) }
    let mut a1b: u32 = 0u32
    unsafe { a1b = volatile_read(arr[1].reg) }
    if a1b != 700u32 { return 12i64 }
    if arr[0].tag != 10u8 { return 13i64 }
    if arr[1].tag != 20u8 { return 14i64 }
    return 0i64"#,
    );
    let src = source("nested", "volatile_field_nested.man", &text);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "嵌套/数组里的 volatile 字段应正确：{err}");
}
