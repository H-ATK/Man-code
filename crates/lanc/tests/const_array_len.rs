//! GL-11a 主线 R3（2026-12-19）：`const` 作数组长度 `[T; N]` 与重复次数 `[v; N]`。
//!
//! 覆盖：
//! - 类型位置 `[T; CONST]`：局部/参数/返回/结构体字段/嵌套数组/`static`；
//! - 重复次数 `[v; CONST]`：`let b: [u8; N] = [0u8; N]`、`static` 零初始化/聚合；
//! - const 初值支持：整数字面量、常量引用链（含前向引用）、一元 `-`、整数 `+ - * / % & | ^ << >>`、
//!   `as`（整数↔整数、bool/char→整数）；长度与布局用**同一套** l_types 整数语义（溢出/除零/移位越界报错）；
//! - 负例：未定义常量、非整数类型、负值、循环引用、溢出/除零/移位越界、不支持初值（R4）、
//!   `[T; 表达式]`（R4 边界）、数组字面量长度不符、`[v; M]` 长度不符、下标越界用已解析长度报错。

use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-array-len-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-array-len-home-{tag}"));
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

const LEN_SRC: &str = r#"
// 结构体字段先引用后面才声明的 const：R3 在 run() 开头收集 const，支持前向引用。
struct Buf {
    data: [u8; N],
    tag: i64,
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}

const N: usize = 4
const M: usize = N * 2
const SHIFTED: u64 = 1u64 << 5u64
const PLUS_ONE: usize = (N - 1) as usize
const AS_BOOL: usize = true as usize
const AS_CHAR: usize = 'A' as usize
const FORWARD: usize = BACK + 1
const BACK: usize = 2
const I64LEN: i64 = 5

static mut TABLE: [i64; M] = [1i64, 2i64, 3i64, 4i64, 5i64, 6i64, 7i64, 8i64]
static mut ZEROS: [u8; N] = [0u8; N]
static mut BUF: Buf = Buf([7u8, 8u8, 9u8, 10u8], -1i64)

fn main() i64 {
    let a: [i64; N] = [10i64, 20i64, 30i64, 40i64]
    let mut b: [u8; N] = [0u8; N]
    let c: [i64; M] = [1i64, 2i64, 3i64, 4i64, 5i64, 6i64, 7i64, 8i64]
    let d: [u8; SHIFTED] = [0u8; SHIFTED]
    let e: [i64; PLUS_ONE] = [1i64, 2i64, 3i64]
    let f: [u8; AS_BOOL] = [9u8; AS_BOOL]
    let g: [u8; AS_CHAR] = [0u8; AS_CHAR]
    let h: [u8; FORWARD] = [0u8; FORWARD]
    let i: [u8; I64LEN] = [0u8; I64LEN]
    let s: Buf = Buf([1u8, 2u8, 3u8, 4u8], 5i64)
    if a[0] != 10i64 || a[3] != 40i64 { return 1i64 }
    if b[0] != 0u8 { return 1i64 }
    b[2] = 55u8
    if b[2] != 55u8 { return 1i64 }
    if c[7] != 8i64 { return 1i64 }
    if d[31] != 0u8 { return 1i64 }
    if e[2] != 3i64 { return 1i64 }
    if f[0] != 9u8 { return 1i64 }
    if g[64] != 0u8 { return 1i64 }
    if h[2] != 0u8 { return 1i64 }
    if i[4] != 0u8 { return 1i64 }
    if s.data[3] != 4u8 || s.tag != 5i64 { return 1i64 }
    unsafe {
        let t: *mut i64 = TABLE as *mut i64
        if *t != 1i64 || *(t + 7i64) != 8i64 { return 1i64 }
        let z: *mut u8 = ZEROS as *mut u8
        if *z != 0u8 { return 1i64 }
        let bp: *mut u8 = BUF as *mut u8
        if *bp != 7u8 || *(bp + 3i64) != 10u8 { return 1i64 }
        let tp: *mut i64 = BUF as *mut i64
        if *(tp + 1i64) != -1i64 { return 1i64 }
    }
    return 0i64
}
"#;

const NESTED_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const ROWS: usize = 2
const COLS: usize = 3

struct Grid {
    cells: [[i64; COLS]; ROWS],
}

fn first(xs: [i64; COLS]) i64 {
    return xs[0]
}

fn make() [i64; COLS] {
    return [4i64, 5i64, 6i64]
}

fn total(g: Grid) i64 {
    return g.cells[0][0] + g.cells[1][2]
}

fn main() i64 {
    let g: Grid = Grid([[1i64, 2i64, 3i64], [4i64, 5i64, 6i64]])
    let a: [[i64; COLS]; ROWS] = [[1i64, 2i64, 3i64], [4i64, 5i64, 6i64]]
    if g.cells[1][2] != 6i64 { return 1i64 }
    if a[0][1] != 2i64 { return 1i64 }
    if first([7i64, 8i64, 9i64]) != 7i64 { return 1i64 }
    let r: [i64; COLS] = make()
    if r[2] != 6i64 { return 1i64 }
    if total(g) != 7i64 { return 1i64 }
    return 0i64
}
"#;

/// GL-11a（2027-01-01）：`const` 元组字段进长度位置——`[u8; T.1]` / `[0u8; T.1]` / `[u8; T.0 + 1]`、
/// 结构体字段/前向引用/`size_of::<[u8; T.1]>()`；嵌套元组/结构体字段/别名见 `NESTED_FIELD_LEN_SRC`。
const TUPLE_LEN_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

// 结构体字段先用后声明的 `const T` 元组字段：const 在 run() 开头收集（前向引用可用）。
struct Buf {
    data: [u8; T.1],
    tag: i64,
}

const T: (usize, usize) = (2usize, 4usize)
const PLUS: usize = T.0 + 1usize

fn main() i64 {
    let a: [u8; T.1] = [0u8; T.1]
    let b: [u8; PLUS] = [7u8; PLUS]
    let c: Buf = Buf([1u8, 2u8, 3u8, 4u8], 9i64)
    let d: [u8; T.0] = [5u8; T.0]
    let e: [u8; T.0 + 1usize] = [0u8; T.0 + 1usize]
    if size_of::<[u8; T.1]>() != 4usize { return 1i64 }
    if size_of::<[u8; T.0 + 1usize]>() != 3usize { return 2i64 }
    if size_of::<Buf>() != 16usize { return 3i64 }
    if a[3] != 0u8 { return 4i64 }
    if b[2] != 7u8 { return 5i64 }
    if c.data[3] != 4u8 || c.tag != 9i64 { return 6i64 }
    if d[1] != 5u8 { return 7i64 }
    if e[2] != 0u8 { return 8i64 }
    return 0i64
}
"#;

/// GL-11a（2027-01-01）：`const` 聚合字段进长度位置——别名链 `U.1`、嵌套元组 `U2.0.1`、
/// 结构体字段 `S2.y`、嵌套结构体 `O.i.n`（只支持直接字面量/构造与别名；`const fn`/局部仍拒）。
const NESTED_FIELD_LEN_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair {
    x: usize,
    y: usize,
}
struct Inner {
    n: usize,
}
struct Outer {
    i: Inner,
    k: usize,
}
const T: (usize, usize) = (2usize, 4usize)
const U: (usize, usize) = T
const U2: ((usize, usize), usize) = ((2usize, 4usize), 8usize)
const S: Pair = Pair(3usize, 4usize)
const S2: Pair = S
const O: Outer = Outer(Inner(3usize), 5usize)
fn main() i64 {
    let a: [u8; U.1] = [0u8; U.1]
    let b: [u8; U2.0.1] = [2u8; U2.0.1]
    let c: [u8; S2.y] = [5u8; S2.y]
    let d: [u8; O.i.n] = [1u8; O.i.n]
    if size_of::<[u8; U.1]>() != 4usize { return 1i64 }
    if size_of::<[u8; U2.0.1]>() != 4usize { return 2i64 }
    if size_of::<[u8; S2.y]>() != 4usize { return 3i64 }
    if size_of::<[u8; O.i.n]>() != 3usize { return 4i64 }
    if a[3] != 0u8 { return 5i64 }
    if b[3] != 2u8 { return 6i64 }
    if c[3] != 5u8 { return 7i64 }
    if d[2] != 1u8 { return 8i64 }
    return 0i64
}
"#;

/// GL-11a（2027-01-01）：比较/逻辑（bool 结果）进长度位置——`(N > 2) as usize`、`const B: bool = N > 2`、
/// `&&`/`||` 短路（除零右侧不求值）、bool `==`/`!=`、`!`、char/整数字面量比较。
const BOOL_LEN_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
const N: usize = 4usize
const Z: usize = 0usize
const B: bool = N > 2
const C: bool = N == 4 && N < 8
const D: bool = N < 2 || N == 4
const ANDZ: bool = (Z != 0) && (10usize / Z > 1)
const ORZ: bool = (Z == 0) || (10usize / Z > 1)
const E: bool = N != 4
fn main() i64 {
    let a: [u8; (N > 2) as usize + 2usize] = [0u8; (N > 2) as usize + 2usize]
    let b: [u8; (N == 4) as usize * 5usize] = [0u8; (N == 4) as usize * 5usize]
    let c: [u8; B as usize + 1usize] = [0u8; B as usize + 1usize]
    let d: [u8; C as usize + 2usize] = [0u8; C as usize + 2usize]
    let e: [u8; D as usize + 3usize] = [0u8; D as usize + 3usize]
    let f: [u8; ANDZ as usize + 2usize] = [0u8; ANDZ as usize + 2usize]
    let g: [u8; ORZ as usize + 3usize] = [0u8; ORZ as usize + 3usize]
    let h: [u8; E as usize + 4usize] = [0u8; E as usize + 4usize]
    let i: [u8; (!E) as usize + 5usize] = [0u8; (!E) as usize + 5usize]
    let j: [u8; (1 < 2) as usize + 1usize] = [0u8; (1 < 2) as usize + 1usize]
    let k: [u8; ('A' < 'B') as usize + 1usize] = [0u8; ('A' < 'B') as usize + 1usize]
    if size_of::<[u8; (N > 2) as usize + 2usize]>() != 3usize { return 1i64 }
    if size_of::<[u8; (N == 4) as usize * 5usize]>() != 5usize { return 2i64 }
    if size_of::<[u8; B as usize + 1usize]>() != 2usize { return 3i64 }
    if size_of::<[u8; C as usize + 2usize]>() != 3usize { return 4i64 }
    if size_of::<[u8; D as usize + 3usize]>() != 4usize { return 5i64 }
    if size_of::<[u8; ANDZ as usize + 2usize]>() != 2usize { return 6i64 }
    if size_of::<[u8; ORZ as usize + 3usize]>() != 4usize { return 7i64 }
    if size_of::<[u8; E as usize + 4usize]>() != 4usize { return 8i64 }
    if size_of::<[u8; (!E) as usize + 5usize]>() != 6usize { return 9i64 }
    if size_of::<[u8; (1 < 2) as usize + 1usize]>() != 2usize { return 10i64 }
    if size_of::<[u8; ('A' < 'B') as usize + 1usize]>() != 2usize { return 11i64 }
    if a[2] != 0u8 || b[4] != 0u8 { return 12i64 }
    if c[1] != 0u8 || d[2] != 0u8 || e[3] != 0u8 { return 13i64 }
    if f[1] != 0u8 || g[3] != 0u8 || h[3] != 0u8 || i[5] != 0u8 { return 14i64 }
    if j[1] != 0u8 || k[1] != 0u8 { return 15i64 }
    return 0i64
}
"#;

#[test]
fn const_array_lengths_and_repeats_run() {
    let src = source("const_array_len.man", LEN_SRC);
    let home = target_home("run");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const 数组长度/重复次数程序应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_array_lengths_in_nested_and_fn_types_run() {
    let src = source("const_array_len_nested.man", NESTED_SRC);
    let home = target_home("nested");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "嵌套数组/参数/返回/结构体字段用 const 长度应可运行：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11a：`const` 元组字段 `T.N` 进数组长度/重复次数（局部/结构体字段/前向引用/`T.0 + 1`）。
#[test]
fn const_tuple_fields_in_array_lengths_run() {
    let src = source("const_tuple_len.man", TUPLE_LEN_SRC);
    let home = target_home("tuple_len");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const 元组字段作数组长度/重复次数应可运行：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11a：`const` 聚合字段进长度位置（别名/嵌套元组/结构体/嵌套结构体）。
#[test]
fn const_tuple_struct_alias_fields_in_array_lengths_run() {
    let src = source("const_tuple_len_nested.man", NESTED_FIELD_LEN_SRC);
    let home = target_home("tuple_len_nested");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const 聚合字段（别名/嵌套/结构体）作长度应可运行：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11a：比较/逻辑（bool 结果）进长度位置（`as usize`/const bool/短路/char 比较）。
#[test]
fn const_bool_comparisons_in_array_lengths_run() {
    let src = source("const_bool_len.man", BOOL_LEN_SRC);
    let home = target_home("bool_len");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "长度位置比较/逻辑（bool→usize/短路/char）应可运行：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11a：长度位置比较/逻辑负例——bool 直接当长度/无序 bool 比较/混合类型/逻辑非 bool 操作数。
#[test]
fn const_bool_len_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "bool_nocast.man",
            "const N: usize = 4usize\nfn main() i64 {\n    let a: [u8; N > 2] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "结果必须是整数（实际是 bool）",
        ),
        (
            "bool_order.man",
            "const N: usize = 4usize\nconst B: bool = (N > 2) < (N == 4)\nfn main() i64 {\n    let a: [u8; B as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "bool 只支持 `==`/`!=` 比较",
        ),
        (
            "bool_mixed.man",
            "const N: usize = 4usize\nconst B: bool = N > true\nfn main() i64 {\n    let a: [u8; B as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "比较两侧类型不一致",
        ),
        (
            "logic_int.man",
            "const N: usize = 4usize\nfn main() i64 {\n    let a: [u8; (N && true) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`&&`/`||` 的操作数必须是 bool",
        ),
        (
            "logic_int_rhs.man",
            "const N: usize = 4usize\nfn main() i64 {\n    let a: [u8; (N == 4 && N) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`&&`/`||` 的操作数必须是 bool",
        ),
        (
            "cmp_int_mismatch.man",
            "const A: usize = 4usize\nconst B: i64 = 2i64\nfn main() i64 {\n    let a: [u8; (A > B) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "比较两侧类型不一致",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("bool_neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "{name} 应报 {code} +「{needle}」：{err}"
        );
    }
}

/// GL-11a：`const` 元组字段在长度位置的负例——越界/非数字/非元组/嵌套/别名/循环。
#[test]
fn const_tuple_field_len_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "tuple_oob.man",
            "const T: (usize, usize) = (2usize, 4usize)\nfn main() i64 {\n    let a: [u8; T.2] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "元组没有字段 `.2`（长度 2）",
        ),
        (
            "tuple_nonnum.man",
            "const T: (usize, usize) = (2usize, 4usize)\nfn main() i64 {\n    let a: [u8; T.x] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "元组字段必须是 0 基下标",
        ),
        (
            "tuple_nontuple.man",
            "const N: usize = 4usize\nfn main() i64 {\n    let a: [u8; N.0] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "不是元组",
        ),
        (
            "struct_missing_field.man",
            "struct Pair { x: usize, y: usize }\nconst S: Pair = Pair(3usize, 4usize)\nfn main() i64 {\n    let a: [u8; S.z] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "结构体 `Pair` 没有字段 `z`",
        ),
        (
            "alias_cycle.man",
            "const A: (usize, usize) = B\nconst B: (usize, usize) = A\nfn main() i64 {\n    let a: [u8; A.0] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "常量别名/字段链过深或存在循环",
        ),
        (
            "tuple_cycle.man",
            "const X: (usize, usize) = (X.0, 2usize)\nfn main() i64 {\n    let a: [u8; X.0] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "循环引用",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("tuple_neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "{name} 应报 {code} +「{needle}」：{err}"
        );
    }
}

#[test]
fn const_array_len_diagnostics() {
    // (文件名, 源码, 期望诊断码, 期望消息片段)
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "undef.man",
            "fn f(x: [u8; NOPE]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-RESOLVE-UNDEFINED",
            "找不到名字 `NOPE`",
        ),
        (
            "bool_len.man",
            "const B: bool = true\nfn f(x: [u8; B]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 bool）",
        ),
        (
            "float_len.man",
            "const F: f64 = 4.0\nfn f(x: [u8; F]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 f64）",
        ),
        (
            "neg_len.man",
            "const N: i64 = -3\nfn f(x: [u8; N]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度不能为负：表达式求值为 -3",
        ),
        (
            "cycle_len.man",
            "const A: usize = B\nconst B: usize = A\nfn f(x: [u8; A]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "循环引用",
        ),
        (
            "overflow_len.man",
            "const N: i64 = 9223372036854775807i64 + 1i64\nfn f(x: [u8; N]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量表达式溢出",
        ),
        (
            "divzero_len.man",
            "const N: usize = 1 / 0\nfn f(x: [u8; N]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量表达式除零",
        ),
        (
            "shift_len.man",
            "const N: u64 = 1u64 << 64u64\nfn f(x: [u8; N]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量表达式移位量越界",
        ),
        (
            "call_len.man",
            "fn foo() usize {\n    return 1usize\n}\nconst N: usize = foo()\nfn f(x: [u8; N]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "不是本文件可调用的非泛型 const fn",
        ),
        (
            "repeat_undef.man",
            "fn main() i64 {\n    let a: [u8; 2] = [0u8; NOPE]\n    return 0i64\n}\n",
            "E-RESOLVE-UNDEFINED",
            "找不到名字 `NOPE`",
        ),
        (
            "array_lit_mismatch.man",
            "const N: usize = 4\nfn main() i64 {\n    let a: [i64; N] = [1i64, 2i64]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`a` 的初始值需要 `[i64; 4]`，却得到 `[i64; 2]`",
        ),
        (
            "repeat_count_mismatch.man",
            "const N: usize = 4\nconst M: usize = 2\nfn main() i64 {\n    let a: [u8; N] = [0u8; M]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`a` 的初始值需要 `[u8; 4]`，却得到 `[u8; 2]`",
        ),
        (
            "index_oob_uses_resolved_len.man",
            "const N: usize = 4\nfn main() i64 {\n    let a: [i64; N] = [1i64, 2i64, 3i64, 4i64]\n    let x: i64 = a[4]\n    return x\n}\n",
            "E-INDEX-OOB",
            "下标 4 越界：数组长度是 4",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "{name} 应报 {code} +「{needle}」：{err}"
        );
    }
}

/// GL-11a（2027-01-01）：`const` 数组下标进长度位置——`A[1]`/`A[I]`/`A[IDX]`、嵌套 `NEST[1][0]`、
/// 重复数组 `REP[3]`、结构体数组字段 `H.arr[1]`、元组内数组 `T.0[1]`、别名 `U[2]`、表达式 `A[I - 1] + A[0]`、
/// 重复次数 `[7u8; A[0]]`（只支持直接数组初值/`[v; N]`/别名；`const fn` 调用/局部变量仍拒）。
const ARRAY_INDEX_LEN_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Holder {
    arr: [usize; 2],
    k: usize,
}
const A: [usize; 3] = [2usize, 4usize, 6usize]
const I: usize = 2usize
const IDX: usize = 1usize
const NEST: [[usize; 2]; 2] = [[1usize, 3usize], [5usize, 7usize]]
const REP: [usize; 4] = [3usize; 4]
const H: Holder = Holder([3usize, 6usize], 1usize)
const T: ([usize; 2], usize) = ([2usize, 4usize], 9usize)
const U: [usize; 3] = A
fn main() i64 {
    let a: [u8; A[1]] = [0u8; A[1]]
    let b: [u8; A[I]] = [0u8; A[I]]
    let c: [u8; A[IDX]] = [0u8; A[IDX]]
    let d: [u8; NEST[1][0]] = [0u8; NEST[1][0]]
    let e: [u8; REP[3]] = [0u8; REP[3]]
    let f: [u8; H.arr[1]] = [0u8; H.arr[1]]
    let g: [u8; U[2]] = [0u8; U[2]]
    let h: [u8; T.0[1]] = [0u8; T.0[1]]
    let i: [u8; A[I - 1] + A[0]] = [0u8; A[I - 1] + A[0]]
    let j: [u8; 2] = [7u8; A[0]]
    if size_of::<[u8; A[1]]>() != 4usize { return 1i64 }
    if size_of::<[u8; A[I]]>() != 6usize { return 2i64 }
    if size_of::<[u8; A[IDX]]>() != 4usize { return 3i64 }
    if size_of::<[u8; NEST[1][0]]>() != 5usize { return 4i64 }
    if size_of::<[u8; REP[3]]>() != 3usize { return 5i64 }
    if size_of::<[u8; H.arr[1]]>() != 6usize { return 6i64 }
    if size_of::<[u8; U[2]]>() != 6usize { return 7i64 }
    if size_of::<[u8; T.0[1]]>() != 4usize { return 8i64 }
    if size_of::<[u8; A[I - 1] + A[0]]>() != 6usize { return 9i64 }
    if a[3] != 0u8 || b[5] != 0u8 || c[3] != 0u8 || d[4] != 0u8 { return 10i64 }
    if e[2] != 0u8 || f[5] != 0u8 || g[5] != 0u8 || h[3] != 0u8 { return 11i64 }
    if i[5] != 0u8 || j[1] != 7u8 { return 12i64 }
    return 0i64
}
"#;

/// GL-11a：`const` 数组下标进长度位置的负例——越界/负下标/常量越界/bool/浮点/非数组/别名环/运行时下标/`const fn` 初值/元素自引用。
#[test]
fn const_array_index_len_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arr_oob.man",
            "const A: [usize; 3] = [1usize, 2usize, 3usize]\nfn main() i64 {\n    let a: [u8; A[3]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量 `A[3]` 下标越界（数组长度 3",
        ),
        (
            "arr_neg_idx.man",
            "const A: [usize; 3] = [1usize, 2usize, 3usize]\nfn main() i64 {\n    let a: [u8; A[-1]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "数组下标不能为负：-1",
        ),
        (
            "arr_const_oob.man",
            "const A: [usize; 3] = [1usize, 2usize, 3usize]\nconst J: usize = 5usize\nfn main() i64 {\n    let a: [u8; A[J]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量 `A[5]` 下标越界（数组长度 3",
        ),
        (
            "arr_bool_idx.man",
            "const A: [usize; 3] = [1usize, 2usize, 3usize]\nfn main() i64 {\n    let a: [u8; A[true]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组下标必须是整数常量（实际是 bool）",
        ),
        (
            "arr_float_idx.man",
            "const A: [usize; 3] = [1usize, 2usize, 3usize]\nfn main() i64 {\n    let a: [u8; A[1.0]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组下标必须是整数常量（实际是 f64）",
        ),
        (
            "arr_non_array.man",
            "const X: usize = 4usize\nfn main() i64 {\n    let a: [u8; X[0]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "不是数组；长度表达式只支持对 `const` 数组下标",
        ),
        (
            "arr_alias_cycle.man",
            "const A: [usize; 2] = [1usize, 2usize]\nconst B: [usize; 2] = C\nconst C: [usize; 2] = B\nfn main() i64 {\n    let a: [u8; B[0]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "常量别名/字段链过深或存在循环",
        ),
        (
            "arr_runtime_idx.man",
            "const A: [usize; 2] = [1usize, 2usize]\nfn main() i64 {\n    let n: usize = 1usize\n    let a: [u8; A[n]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-RESOLVE-UNDEFINED",
            "找不到名字 `n`",
        ),
        (
            "arr_constfn_init.man",
            "fn make() [usize; 2] {\n    return [1usize, 2usize]\n}\nconst A: [usize; 2] = make()\nfn main() i64 {\n    let a: [u8; A[0]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "初值不是直接数组字面量",
        ),
        (
            "arr_elem_cycle.man",
            "const A: [usize; 2] = [A[0], 2usize]\nfn main() i64 {\n    let a: [u8; A[0]] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "循环引用（再次遇到常量 `A`）",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("arr_idx_neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "{name} 应报 {code} +「{needle}」：{err}"
        );
    }
}

/// GL-11a：`const` 数组下标进长度位置（`A[1]`/`A[I]`/嵌套/字段后标/别名/表达式/重复次数）。
#[test]
fn const_array_index_in_array_lengths_run() {
    let src = source("const_arr_idx_len.man", ARRAY_INDEX_LEN_SRC);
    let home = target_home("arr_idx_len");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const 数组下标作数组长度/重复次数应可运行：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}
