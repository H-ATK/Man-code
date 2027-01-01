//! GL-11a 主线 R4（2026-12-19）：长度位置常量表达式（`[T; N + 1]`、`[v; LEN * 2]`）。
//!
//! 覆盖：
//! - 类型位置 `[T; 表达式]` 与重复 `[v; 表达式]`：`2 + 3`、`1 << 3`、`N + 1`、`N * 2 + 1`、`(N + 1) * 2`、
//!   `K + 2`（i64 const）、`1 + N`（无后缀按已知侧类型传播）、`(N as i64) + 1i64`、
//!   `(B as usize) + 2`（bool 常量→整数）、`(C as usize) - 60`（char 常量→整数）、`(!false) as usize + 1`；
//! - 局部/参数/返回/结构体字段/静态/嵌套数组；重复次数同样是表达式；
//! - 负例：bool/char/浮点结果、比较结果、算术混 bool、整数类型不一致、负值、除零、移位越界、溢出、
//!   未定义常量、函数调用、`as bool`、循环引用、重复次数 bool、数组长度不符；
//! - 2027-01-01 浮点常量（`const_len_exprs` 新 2 项）：`const F: f64 = 1.5 + 2.5; [u8; F as usize]`、
//!   `(3.7 as usize)`、f32/f64 宽度/舍入、浮点比较/NaN、整数↔浮点 `as`；整数与浮点混用/NaN/无穷/越界转换
//!   → 明确诊断（语义与 l-mir R2 共用 `l_types::const_eval`）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-len-expr-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-len-expr-home-{tag}"));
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

const EXPR_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const N: usize = 4
const K: i64 = 3
const B: bool = true
const C: char = 'A'

fn main() i64 {
    let a: [i64; 2 + 3] = [10i64, 20i64, 30i64, 40i64, 50i64]
    let b: [u8; 1 << 3] = [0u8; 1 << 3]
    let c: [u8; N + 1] = [0u8; N + 1]
    let d: [u8; N * 2 + 1] = [0u8; N * 2 + 1]
    let e: [u8; (N + 1) * 2] = [0u8; (N + 1) * 2]
    let f: [u8; K + 2] = [0u8; K + 2]
    let g: [u8; 1 + N] = [0u8; 1 + N]
    let h: [u8; (B as usize) + 2] = [0u8; (B as usize) + 2]
    let i: [u8; (C as usize) - 60] = [0u8; (C as usize) - 60]
    let j: [u8; (!false) as usize + 1] = [0u8; (!false) as usize + 1]
    let k: [u8; (N as i64) + 1i64] = [0u8; (N as i64) + 1i64]
    let n: [u8; N as usize] = [0u8; N as usize]
    let mut m: [[u8; 1 + 1]; 2 + 1] = [[0u8; 1 + 1], [0u8; 1 + 1], [0u8; 1 + 1]]
    if a[0] != 10i64 || a[4] != 50i64 { return 1i64 }
    if b[7] != 0u8 { return 1i64 }
    if c[4] != 0u8 { return 1i64 }
    if d[8] != 0u8 { return 1i64 }
    if e[9] != 0u8 { return 1i64 }
    if f[4] != 0u8 { return 1i64 }
    if g[4] != 0u8 { return 1i64 }
    if h[2] != 0u8 { return 1i64 }
    if i[4] != 0u8 { return 1i64 }
    if j[1] != 0u8 { return 1i64 }
    if k[4] != 0u8 { return 1i64 }
    if n[3] != 0u8 { return 1i64 }
    m[2][1] = 77u8
    if m[2][1] != 77u8 || m[0][0] != 0u8 { return 1i64 }
    return 0i64
}
"#;

const STRUCT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const N: usize = 4
const K: i64 = 3

struct Header {
    tag: [u8; 1 + 1],
    body: [u8; N + 2],
}

static mut TABLE: [i64; 2 + 3] = [1i64, 2i64, 3i64, 4i64, 5i64]
static mut BUF: [u8; N * 2] = [0u8; N * 2]
static mut HDR: Header = Header([7u8, 8u8], [9u8, 10u8, 11u8, 12u8, 13u8, 14u8])

fn first(xs: [i64; 1 + 2]) i64 {
    return xs[0]
}

fn make() [u8; K + 2] {
    return [1u8, 2u8, 3u8, 4u8, 5u8]
}

fn main() i64 {
    if first([7i64, 8i64, 9i64]) != 7i64 { return 1i64 }
    let r: [u8; K + 2] = make()
    if r[4] != 5u8 { return 1i64 }
    let h: Header = Header([1u8, 2u8], [3u8, 4u8, 5u8, 6u8, 7u8, 8u8])
    if h.tag[1] != 2u8 || h.body[5] != 8u8 { return 1i64 }
    unsafe {
        let t: *mut i64 = TABLE as *mut i64
        if *t != 1i64 || *(t + 4i64) != 5i64 { return 1i64 }
        let bp: *mut u8 = BUF as *mut u8
        if *(bp + 7i64) != 0u8 { return 1i64 }
        let hp: *mut u8 = HDR as *mut u8
        if *hp != 7u8 || *(hp + 1i64) != 8u8 { return 1i64 }
        if *(hp + 2i64) != 9u8 || *(hp + 7i64) != 14u8 { return 1i64 }
    }
    return 0i64
}
"#;

#[test]
fn const_len_exprs_run() {
    let src = source("const_len_expr.man", EXPR_SRC);
    let home = target_home("expr");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "长度位置常量表达式程序应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_len_exprs_struct_static_fn_run() {
    let src = source("const_len_expr_struct.man", STRUCT_SRC);
    let home = target_home("struct");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "结构体字段/静态/参数/返回用长度表达式应可运行：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_len_expr_diagnostics() {
    // (文件名, 源码, 期望诊断码, 期望消息片段)
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "bool_lit.man",
            "fn main() i64 {\n    let a: [u8; true] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 bool）",
        ),
        (
            "cmp_result.man",
            "fn main() i64 {\n    let a: [u8; 1 == 1] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 bool）",
        ),
        (
            "char_lit.man",
            "fn main() i64 {\n    let a: [u8; 'A'] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 char）",
        ),
        (
            "float_lit.man",
            "fn main() i64 {\n    let a: [u8; 1.5] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 f64）",
        ),
        (
            "float_arith.man",
            "fn main() i64 {\n    let a: [u8; 1 + 1.5] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 f64）",
        ),
        (
            "arith_bool.man",
            "fn main() i64 {\n    let a: [u8; 1 + true] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "算术/位运算的操作数必须是整数（实际是 bool）",
        ),
        (
            "mixed_int.man",
            "const N: usize = 4\nfn f(x: [u8; N + 1i64]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "整数运算两侧类型不一致（需要显式 `as` 转换）",
        ),
        (
            "neg_expr.man",
            "fn main() i64 {\n    let a: [u8; 2 - 5] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度不能为负：表达式求值为 -3",
        ),
        (
            "neg_const_expr.man",
            "const K: i64 = 4\nfn main() i64 {\n    let a: [u8; K - 10] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度不能为负：表达式求值为 -6",
        ),
        (
            "div_zero.man",
            "fn main() i64 {\n    let a: [u8; 1 / 0] = [0u8; 1]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量表达式除零",
        ),
        (
            "shift_oob.man",
            "fn main() i64 {\n    let a: [u8; 1u64 << 64u64] = [0u8; 1]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量表达式移位量越界",
        ),
        (
            "shift_neg.man",
            "fn main() i64 {\n    let a: [u8; 1 << -1] = [0u8; 1]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量表达式移位量越界",
        ),
        (
            "overflow.man",
            "fn main() i64 {\n    let a: [u8; 9223372036854775807 + 1] = [0u8; 1]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量表达式溢出",
        ),
        (
            "undef_expr.man",
            "fn main() i64 {\n    let a: [u8; NOPE + 1] = [0u8; 1]\n    return 0i64\n}\n",
            "E-RESOLVE-UNDEFINED",
            "找不到名字 `NOPE`",
        ),
        (
            "undef_repeat.man",
            "fn main() i64 {\n    let a: [u8; 2] = [0u8; NOPE + 1]\n    return 0i64\n}\n",
            "E-RESOLVE-UNDEFINED",
            "找不到名字 `NOPE`",
        ),
        (
            "call_expr.man",
            "fn foo() usize {\n    return 2usize\n}\nfn main() i64 {\n    let a: [u8; foo()] = [0u8; 1]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "不是本文件可调用的非泛型 const fn",
        ),
        (
            "cast_bool.man",
            "fn main() i64 {\n    let a: [u8; 1 as bool] = [0u8; 1]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 bool）",
        ),
        (
            "cycle_expr.man",
            "const A: usize = B + 1\nconst B: usize = A\nfn main() i64 {\n    let a: [u8; A] = [0u8; 1]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "循环引用",
        ),
        (
            "repeat_bool.man",
            "fn main() i64 {\n    let a: [u8; 2] = [0u8; true]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "重复次数表达式的结果必须是整数（实际是 bool）",
        ),
        (
            "repeat_mismatch_expr.man",
            "fn main() i64 {\n    let a: [u8; 2 + 2] = [0u8; 3]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`a` 的初始值需要 `[u8; 4]`，却得到 `[u8; 3]`",
        ),
        (
            "index_oob_expr.man",
            "fn main() i64 {\n    let a: [u8; 2 + 2] = [1u8, 2u8, 3u8, 4u8]\n    let x: u8 = a[4]\n    return x as i64\n}\n",
            "E-INDEX-OOB",
            "下标 4 越界：数组长度是 4",
        ),
        (
            "parse_incomplete.man",
            "fn f(x: [u8; 2 +]) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-PARSE-EXPR",
            "这里需要表达式",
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

/// GL-11a（2027-01-01）：浮点常量求值进长度位置——`const F: f64 = 1.5 + 2.5; [u8; F as usize]`、
/// `(3.7 as usize)`、f32/f64 宽度与舍入、`-0.5 as i64 as usize`、浮点比较/NaN IEEE 语义、
/// 整数↔浮点 `as`、重复次数；语义与 l-mir R2 常量（l_types::const_eval）共用。
#[test]
fn float_const_len_exprs_run() {
    const FLOAT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
const F: f64 = 1.5 + 2.5
const FOK: f32 = 1.5
const F32V: f32 = 0.1f32 + 0.2f32
const N1: usize = 3.7 as usize
const N2: usize = F as usize
const N3: usize = (2.5 * 4.0) as usize
const N4: usize = (7.9 % 2.0) as usize
const N5: usize = (10.5 / 2.0) as usize
const N6: usize = (-0.5) as i64 as usize
const N7: usize = (3.0 - 1.0) as usize
const N8: usize = (2 as f64) as usize
const N9: usize = (F32V * 10.0f32) as usize
const N10: usize = (9.9 as f32) as usize
const NF: usize = FOK as usize
const N11: usize = (7.9 as i64) as usize
const N12: usize = (2.0 as f32 as f64) as usize
const B1: bool = 1.5 < 2.5
const B2: bool = 2.5 <= 2.5
const B3: bool = 2.5 == 2.5
const B4: bool = 1.5 != 2.5
const B5: bool = 3.5 > 2.5
const B6: bool = 3.5 >= 2.5
const B7: bool = 1.0 / 0.0 > 100.0
const B8: bool = (0.0 / 0.0) != (0.0 / 0.0)
const B9: bool = ((0.0 / 0.0) == 0.0 / 0.0) == false
fn main() i64 {
    let a: [u8; N1] = [0u8; N1]
    let b: [u8; N2] = [0u8; N2]
    let c: [u8; N3] = [0u8; N3]
    let d: [u8; N4] = [0u8; N4]
    let e: [u8; N5] = [0u8; N5]
    let f: [u8; N6] = [0u8; N6]
    let g: [u8; N7] = [0u8; N7]
    let h: [u8; N8] = [0u8; N8]
    let i: [u8; N9] = [0u8; N9]
    let j: [u8; N10] = [0u8; N10]
    let k: [u8; B1 as usize] = [0u8; B1 as usize]
    let l: [u8; B2 as usize] = [0u8; B2 as usize]
    let m: [u8; B3 as usize] = [0u8; B3 as usize]
    let n: [u8; B4 as usize] = [0u8; B4 as usize]
    let o: [u8; B5 as usize] = [0u8; B5 as usize]
    let p: [u8; B6 as usize] = [0u8; B6 as usize]
    let q: [u8; B7 as usize] = [0u8; B7 as usize]
    let r: [u8; 4] = [7u8; (2.5 + 1.5) as usize]
    let s: [u8; NF] = [0u8; NF]
    let t: [u8; N11] = [0u8; N11]
    let u: [u8; N12] = [0u8; N12]
    if size_of::<[u8; N1]>() != 3usize { return 1i64 }
    if size_of::<[u8; N2]>() != 4usize { return 2i64 }
    if size_of::<[u8; N3]>() != 10usize { return 3i64 }
    if size_of::<[u8; N4]>() != 1usize { return 4i64 }
    if size_of::<[u8; N5]>() != 5usize { return 5i64 }
    if size_of::<[u8; N6]>() != 0usize { return 6i64 }
    if size_of::<[u8; N7]>() != 2usize { return 7i64 }
    if size_of::<[u8; N8]>() != 2usize { return 8i64 }
    if size_of::<[u8; N9]>() != 3usize { return 9i64 }
    if size_of::<[u8; N10]>() != 9usize { return 10i64 }
    if size_of::<[u8; B1 as usize]>() != 1usize { return 11i64 }
    if size_of::<[u8; B2 as usize]>() != 1usize { return 12i64 }
    if size_of::<[u8; B3 as usize]>() != 1usize { return 13i64 }
    if size_of::<[u8; B4 as usize]>() != 1usize { return 14i64 }
    if size_of::<[u8; B5 as usize]>() != 1usize { return 15i64 }
    if size_of::<[u8; B6 as usize]>() != 1usize { return 16i64 }
    if size_of::<[u8; B7 as usize]>() != 1usize { return 17i64 }
    if size_of::<[u8; B9 as usize]>() != 1usize { return 18i64 }
    if size_of::<[u8; (3.7 as usize)]>() != 3usize { return 19i64 }
    if size_of::<[u8; (1.5 < 2.5) as usize]>() != 1usize { return 20i64 }
    if size_of::<[u8; NF]>() != 1usize || size_of::<[u8; N11]>() != 7usize { return 21i64 }
    if size_of::<[u8; N12]>() != 2usize { return 22i64 }
    if a[2] != 0u8 || b[3] != 0u8 || c[9] != 0u8 || e[4] != 0u8 || h[1] != 0u8 { return 23i64 }
    if i[2] != 0u8 || j[8] != 0u8 || r[3] != 7u8 || q[0] != 0u8 || s[0] != 0u8 { return 24i64 }
    if t[6] != 0u8 || u[1] != 0u8 { return 25i64 }
    return 0i64
}
"#;
    let src = source("float_len.man", FLOAT_SRC);
    let home = target_home("float_len");
    let (exit, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        exit,
        Some(0),
        "浮点常量进长度位置应可运行：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11a：浮点长度负例——浮点结果、整数与浮点混用、NaN/无穷/负值/越界转换、bool 结果、f32/f64 宽度不一致、
/// f32 常量用 f64 字面量、浮点与 bool 混用。
#[test]
fn float_const_len_expr_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "float_result.man",
            "fn main() i64 {\n    let a: [u8; 1.5 + 2.5] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 f64）",
        ),
        (
            "mixed_int_float.man",
            "fn main() i64 {\n    let a: [u8; (1 + 1.5) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "整数与浮点不能直接混用（需要显式 `as` 转换）",
        ),
        (
            "nan_cast.man",
            "fn main() i64 {\n    let a: [u8; (0.0 / 0.0) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量转换：NaN/无穷大不能转成整数",
        ),
        (
            "inf_cast.man",
            "fn main() i64 {\n    let a: [u8; (1.0 / 0.0) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量转换：NaN/无穷大不能转成整数",
        ),
        (
            "neg_unsigned.man",
            "fn main() i64 {\n    let a: [u8; (-1.0) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量转换越界（浮点→无符号整数为负）",
        ),
        (
            "u8_oob.man",
            "fn main() i64 {\n    let a: [u8; (300.0) as u8 as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "常量转换越界（浮点→无符号整数）",
        ),
        (
            "bool_result.man",
            "fn main() i64 {\n    let a: [u8; (1.5 < 2.5)] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "数组长度表达式的结果必须是整数（实际是 bool）",
        ),
        (
            "mixed_widths.man",
            "fn main() i64 {\n    let a: [u8; (1.5 < 2.5f32) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "比较两侧类型不一致或不是整数/bool/char/浮点",
        ),
        (
            "const_f32_wrong_lit.man",
            "const F: f32 = 1.5f64\nfn main() i64 {\n    let a: [u8; F as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "浮点字面量与声明的常量类型不一致",
        ),
        (
            "float_and_bool.man",
            "fn main() i64 {\n    let a: [u8; (1.5 + true) as usize] = [0u8; 1usize]\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "浮点与 bool 不能直接做算术/位运算（需要显式 `as` 转换）",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("float_neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "{name} 应报 {code} +「{needle}」：{err}"
        );
    }
}
