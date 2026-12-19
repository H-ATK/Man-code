//! GL-11a 主线 R8（2026-12-19）：布局内建 `size_of::<T>()` / `align_of::<T>()` / `offset_of(T, field)`（BI-12/13/14）。
//!
//! 覆盖：
//! - 编译期常量：`const`/`static` 初值、`const _: () = assert(...)`（R7 目标形态 `assert(size_of::<S>() == 24)`）、
//!   运行期表达式/函数内使用、与 `usize`/无后缀字面量比较/算术；
//! - 布局来源唯一：`l-types::layout_of` / `field_by_name`——普通结构体、`#[repr(packed)]`、`#[repr(align(16))]`、
//!   数组/指针/枚举/`Option<i64>`/`()`；
//! - 边界：未知字段 → `E-FIELD-UNKNOWN`；非结构体/枚举 → `E-TYPE-MISMATCH`；`Format` 无布局 → `E-UNSUPPORTED`；
//!   未知类型 → `E-TYPE-UNKNOWN`；类型错 → `E-TYPE-MISMATCH`；布局断言假 → `E-ASSERT-FAILED`；
//!   布局内建**暂不能用于数组长度/长度上下文** → `E-UNSUPPORTED`（R9 再做）；缺 `()`/`,` → parser 报错。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join("lanc-layout-builtins");
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-layout-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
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

const CONST_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

struct Mixed {
    a: u8,
    b: u64,
    c: u32,
    d: u8,
}

#[repr(packed)]
struct Packed {
    a: u8,
    b: u64,
}

#[repr(align(16))]
struct Aligned {
    a: i64,
}

enum Color {
    Red,
    Green,
}

const SZ: usize = size_of::<Point>()
const AL: usize = align_of::<Point>()
const OFF: usize = offset_of(Point, y)
const CHECK: usize = size_of::<Point>() * 2usize
const MIX_SZ: usize = size_of::<Mixed>()
const MIX_B: usize = offset_of(Mixed, b)
const MIX_C: usize = offset_of(Mixed, c)
const MIX_D: usize = offset_of(Mixed, d)
const PK_SZ: usize = size_of::<Packed>()
const PK_AL: usize = align_of::<Packed>()
const PK_B: usize = offset_of(Packed, b)
const AL_SZ: usize = size_of::<Aligned>()
const AL_AL: usize = align_of::<Aligned>()
const ARR_SZ: usize = size_of::<[u64; 3]>()
const PTR_SZ: usize = size_of::<*mut u8>()
const OPT_SZ: usize = size_of::<Option<i64>>()
const ENUM_SZ: usize = size_of::<Color>()
const UNIT_SZ: usize = size_of::<()>()

const _: () = assert(size_of::<Point>() == 16)
const _: () = assert(align_of::<Point>() == 8)
const _: () = assert(offset_of(Point, x) == 0)
const _: () = assert(offset_of(Point, y) == 8)
const _: () = assert(size_of::<Mixed>() == 24)
const _: () = assert(align_of::<Mixed>() == 8)
const _: () = assert(offset_of(Mixed, a) == 0)
const _: () = assert(offset_of(Mixed, b) == 8)
const _: () = assert(offset_of(Mixed, c) == 16)
const _: () = assert(offset_of(Mixed, d) == 20)
const _: () = assert(size_of::<Packed>() == 9)
const _: () = assert(align_of::<Packed>() == 1)
const _: () = assert(offset_of(Packed, b) == 1)
const _: () = assert(size_of::<Aligned>() == 16)
const _: () = assert(align_of::<Aligned>() == 16)
const _: () = assert(size_of::<[u64; 3]>() == 24)
const _: () = assert(align_of::<[u8; 3]>() == 1)
const _: () = assert(size_of::<*mut u8>() == 8)
const _: () = assert(size_of::<Option<i64>>() == 16)
const _: () = assert(align_of::<Option<i64>>() == 8)
const _: () = assert(size_of::<Color>() == 4)
const _: () = assert(align_of::<Color>() == 4)
const _: () = assert(size_of::<()>() == 0)
const _: () = assert(CHECK == 32)

fn main() i64 {
    let sz: usize = SZ
    let al: usize = AL
    let off: usize = OFF
    if sz != 16usize || al != 8usize || off != 8usize { return 1i64 }
    if MIX_SZ != 24usize || MIX_B != 8usize || MIX_C != 16usize || MIX_D != 20usize { return 2i64 }
    if PK_SZ != 9usize || PK_AL != 1usize || PK_B != 1usize { return 3i64 }
    if AL_SZ != 16usize || AL_AL != 16usize { return 4i64 }
    if ARR_SZ != 24usize || PTR_SZ != 8usize || OPT_SZ != 16usize || ENUM_SZ != 4usize || UNIT_SZ != 0usize { return 5i64 }
    if size_of::<Point>() != 16 { return 6i64 }
    if align_of::<Point>() != 8 { return 7i64 }
    if offset_of(Point, y) != 8 { return 8i64 }
    if offset_of(Mixed, c) + offset_of(Mixed, d) != 36 { return 9i64 }
    return 0i64
}
"#;

const RUNTIME_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

struct Mixed {
    a: u8,
    b: u64,
    c: u32,
    d: u8,
}

static mut G_SZ: usize = size_of::<Mixed>()
static mut G_OFF: usize = offset_of(Mixed, c)
static mut G_AL: usize = align_of::<Point>()

fn total() usize {
    return size_of::<Mixed>() + offset_of(Mixed, c)
}

fn main() i64 {
    let n: usize = size_of::<Mixed>()
    if n != 24 { return 1i64 }
    if size_of::<[u16; 5]>() != 10 { return 2i64 }
    if align_of::<u64>() != 8 { return 3i64 }
    if offset_of(Point, y) != 8 { return 4i64 }
    if total() != 40 { return 5i64 }
    let x: usize = offset_of(Mixed, d)
    if x + 4usize != 24usize { return 6i64 }
    unsafe {
        if *G_SZ != 24usize || *G_OFF != 16usize || *G_AL != 8usize { return 7i64 }
    }
    return 0i64
}
"#;

#[test]
fn layout_builtins_const_and_asserts_run() {
    let src = source("layout_const.man", CONST_SRC);
    let home = target_home("const");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "布局内建常量/断言应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn layout_builtins_runtime_and_static_run() {
    let src = source("layout_runtime.man", RUNTIME_SRC);
    let home = target_home("runtime");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "布局内建运行期/static 使用应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn layout_builtin_boundaries_are_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "unknown_field.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let o: usize = offset_of(Point, z)\n    return 0i64\n}\n",
            "E-FIELD-UNKNOWN",
            "结构体没有字段 `z`",
        ),
        (
            "offset_on_enum.man",
            "enum Color {\n    Red,\n    Green,\n}\nfn main() i64 {\n    let o: usize = offset_of(Color, Red)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "必须是结构体",
        ),
        (
            "offset_on_int.man",
            "fn main() i64 {\n    let o: usize = offset_of(i64, x)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "必须是结构体",
        ),
        (
            "size_of_format.man",
            "fn main() i64 {\n    let n: usize = size_of::<Format>()\n    return 0i64\n}\n",
            "E-TYPE-UNKNOWN",
            "Format",
        ),
        (
            "size_of_unknown_type.man",
            "fn main() i64 {\n    let n: usize = size_of::<Missing>()\n    return 0i64\n}\n",
            "E-TYPE-UNKNOWN",
            "Missing",
        ),
        (
            "wrong_const_type.man",
            "const BAD: i64 = size_of::<i64>()\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "常量初值",
        ),
        (
            "assert_false_layout.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nconst _: () = assert(size_of::<Point>() == 15)\nfn main() i64 {\n    return 0i64\n}\n",
            "E-ASSERT-FAILED",
            "编译期断言失败",
        ),
        (
            "array_len_size_of.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let a: [u8; size_of::<Point>()] = [0u8; 16]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "布局内建",
        ),
        (
            "const_len_size_of.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nconst N: usize = size_of::<Point>()\nstruct Buf {\n    d: [u8; N],\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "布局内建",
        ),
        (
            "missing_call_parens.man",
            "fn main() i64 {\n    let n: usize = size_of::<i64>\n    return 0i64\n}\n",
            "E-PARSE-TOKEN",
            "这里需要`(`",
        ),
        (
            "missing_offset_comma.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let o: usize = offset_of(Point)\n    return 0i64\n}\n",
            "E-PARSE-TOKEN",
            "这里需要`,`",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}
