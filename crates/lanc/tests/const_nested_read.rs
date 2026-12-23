//! GL-11a 主线 R5（2026-12-19）：嵌套聚合 `const` 读取。
//!
//! 覆盖：
//! - `const` 读现在递归支持嵌套聚合：数组里数组/结构体、结构体里数组/结构体、数组里结构体里数组…
//!   （R1–R4：标量 + 单层聚合；`static` 初值早已支持嵌套）；
//! - `[[i64; 2]; 2]`、`[[u8; 2]; 2]`（零初始化）、`[Pair; 2]`、`[[Pair; 2]; 2]`、
//!   `Block { tag, xs: [i64; 2], pair: Pair }`、`Holder { items: [Pair; 2], nested: [[u8; 2]; 2] }`；
//! - 直接使用：`NESTED[1][0]`、`PAIR.y`、`PAIRS[1].x`、传给函数、函数返回、`static` 初值引用嵌套 const；
//! - 边界：指针/含指针聚合/枚举/元组等的 `const` 读仍报 `E-UNSUPPORTED`（不静默丢弃）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-nested-read-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-nested-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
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

const NESTED_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    x: i64,
    y: i64,
}

struct Block {
    tag: u8,
    xs: [i64; 2],
    pair: Pair,
}

struct Holder {
    items: [Pair; 2],
    nested: [[u8; 2]; 2],
}

const NESTED: [[i64; 2]; 2] = [[1i64, 2i64], [3i64, 4i64]]
const ZZ: [[u8; 2]; 2] = [[0u8; 2]; 2]
const PAIRS: [Pair; 2] = [Pair(5i64, 6i64), Pair(7i64, 8i64)]
const GRID: [[Pair; 2]; 2] = [[Pair(1i64, 2i64), Pair(3i64, 4i64)], [Pair(5i64, 6i64), Pair(7i64, 8i64)]]
const BLOCK: Block = Block(9u8, [10i64, 11i64], Pair(12i64, 13i64))
const HOLDER: Holder = Holder([Pair(21i64, 22i64), Pair(23i64, 24i64)], [[1u8, 2u8], [3u8, 4u8]])
const COPY: [[i64; 2]; 2] = NESTED

fn main() i64 {
    let n: [[i64; 2]; 2] = NESTED
    let z: [[u8; 2]; 2] = ZZ
    let ps: [Pair; 2] = PAIRS
    let g: [[Pair; 2]; 2] = GRID
    let b: Block = BLOCK
    let h: Holder = HOLDER
    let c: [[i64; 2]; 2] = COPY
    if n[0][0] != 1i64 || n[1][1] != 4i64 { return 1i64 }
    if z[1][1] != 0u8 { return 1i64 }
    if ps[1].y != 8i64 || ps[0].x != 5i64 { return 1i64 }
    if g[1][1].x != 7i64 || g[0][1].y != 4i64 { return 1i64 }
    if b.tag != 9u8 || b.xs[1] != 11i64 || b.pair.y != 13i64 { return 1i64 }
    if h.items[1].y != 24i64 || h.nested[1][0] != 3u8 { return 1i64 }
    if c[1][0] != 3i64 { return 1i64 }
    return 0i64
}
"#;

const DIRECT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    x: i64,
    y: i64,
}

const PAIR: Pair = Pair(5i64, 6i64)
const NESTED: [[i64; 2]; 2] = [[1i64, 2i64], [3i64, 4i64]]
const PAIRS: [Pair; 2] = [Pair(1i64, 2i64), Pair(3i64, 4i64)]

static mut S_NESTED: [[i64; 2]; 2] = NESTED
static mut S_PAIRS: [Pair; 2] = PAIRS
static mut S_PAIR: Pair = PAIR

fn sum(m: [[i64; 2]; 2]) i64 {
    return m[0][0] + m[0][1] + m[1][0] + m[1][1]
}

fn make() [[i64; 2]; 2] {
    return NESTED
}

fn main() i64 {
    let direct: i64 = NESTED[1][0]
    let field: i64 = PAIR.y
    let elem_field: i64 = PAIRS[1].x
    let sum1: i64 = sum(NESTED)
    let mk: [[i64; 2]; 2] = make()
    if direct != 3i64 || field != 6i64 || elem_field != 3i64 { return 1i64 }
    if sum1 != 10i64 { return 1i64 }
    if mk[1][1] != 4i64 { return 1i64 }
    if NESTED[0][1] != 2i64 { return 1i64 }
    if PAIRS[0].y != 2i64 { return 1i64 }
    unsafe {
        let sp: *mut i64 = S_NESTED as *mut i64
        if *sp != 1i64 || *(sp + 3i64) != 4i64 { return 1i64 }
        let pp: *mut i64 = S_PAIRS as *mut i64
        if *pp != 1i64 || *(pp + 3i64) != 4i64 { return 1i64 }
        let qp: *mut i64 = S_PAIR as *mut i64
        if *qp != 5i64 || *(qp + 1i64) != 6i64 { return 1i64 }
    }
    return 0i64
}
"#;

#[test]
fn nested_const_reads_run() {
    let src = source("nested_const.man", NESTED_SRC);
    let home = target_home("nested");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "嵌套聚合 const 读取应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn nested_const_direct_and_static_run() {
    let src = source("nested_const_direct.man", DIRECT_SRC);
    let home = target_home("direct");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "嵌套 const 直接索引/字段/传参/返回/static 初值应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn nested_const_read_boundaries_are_diagnostics() {
    let cases: &[(&str, &str)] = &[
        (
            "pointer_read.man",
            "const P: *mut u8 = 0i64 as *mut u8\nfn main() i64 {\n    let p: *mut u8 = P\n    return 0i64\n}\n",
        ),
        (
            "ptr_array_read.man",
            "const PS: [*mut u8; 2] = [0i64 as *mut u8, 0i64 as *mut u8]\nfn main() i64 {\n    let x: [*mut u8; 2] = PS\n    return 0i64\n}\n",
        ),
        (
            "struct_with_ptr_read.man",
            "struct Holder {\n    p: *mut u8,\n    n: i64,\n}\nconst V: Holder = Holder(0i64 as *mut u8, 3i64)\nfn main() i64 {\n    let h: Holder = V\n    return 0i64\n}\n",
        ),
    ];
    for (name, text) in cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(
            err.contains("E-UNSUPPORTED") && err.contains("目前不能在函数体里读取"),
            "{name} 应报 E-UNSUPPORTED +「目前不能在函数体里读取」：{err}"
        );
    }
}
