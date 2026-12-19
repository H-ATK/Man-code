//! GL-11a 主线 R1（2026-12-19）：常量表达式运算。
//!
//! 覆盖：
//! - 整数 `+ - * / % & | ^ << >>`、比较（有符号/无符号/各宽度 i8/u8/i64/u32/u64）、一元 `-`（按位宽回绕）；
//! - `bool` 的 `&&`/`||`（短路；右侧除零不被求值）、`!`、`==`/`!=`；
//! - `char` 的码点比较（`<`/`<=`/`>`/`>=`/`==`/`!=`）；
//! - `const` 算术参与 `const`/`static`/数组初值，并可被读取/与运行期结果对拍；
//! - 负例：溢出、无符号下溢、除零/取余零、`MIN / -1`、移位越界/负数、浮点常量运算（R2）、类型转换（R2）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join("lanc-const-eval-ops");
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-eval-home-{tag}"));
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

const OPS_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const A: i64 = -7i64 + 3i64 * 4i64
const B: i64 = (1i64 << 10i64) + (0xFFi64 & 0x0Fi64)
const C: i64 = -7i64 / 2i64
const D: i64 = -7i64 % 2i64
const E: bool = 1i64 < 2i64 && 3i64 != 4i64
const F: bool = !false || (1i64 / 0i64 == 7i64)
const G: bool = false && (1i64 / 0i64 == 7i64)
const H: bool = 'a' < 'b' && 'é' > 'z' && 'a' == 'a'
const I8V: i8 = 100i8 + 27i8
const U8V: u8 = 200u8 + 55u8
const SHR_S: i8 = -1i8 >> 7i8
const SHR_U: u8 = 0x80u8 >> 7u8
const BIT: u8 = (0xF0u8 & 0x3Cu8) | 0x01u8
const U32V: u32 = 0xFFFFFFF0u32 >> 4u32
const NEG_U: u64 = -1u64
const NEG: i64 = -5i64
const U_CMP: bool = 200u8 > 100u8
const S_CMP: bool = -1i8 < 1i8
const MINC: i64 = -9223372036854775807i64 - 1i64
const NEG_MIN: i64 = -MINC
const NESTED: i64 = -(A + B) * 2i64 + C - D

fn main() i64 {
    let a: i64 = -7i64 + 3i64 * 4i64
    let b: i64 = (1i64 << 10i64) + (0xFFi64 & 0x0Fi64)
    let c: i64 = -7i64 / 2i64
    let d: i64 = -7i64 % 2i64
    let e: bool = 1i64 < 2i64 && 3i64 != 4i64
    let f: bool = !false || (1i64 / 0i64 == 7i64)
    let g: bool = false && (1i64 / 0i64 == 7i64)
    let h: bool = 'a' < 'b' && 'é' > 'z' && 'a' == 'a'
    let i8v: i8 = 100i8 + 27i8
    let u8v: u8 = 200u8 + 55u8
    let shr_s: i8 = -1i8 >> 7i8
    let shr_u: u8 = 0x80u8 >> 7u8
    let bit: u8 = (0xF0u8 & 0x3Cu8) | 0x01u8
    let u32v: u32 = 0xFFFFFFF0u32 >> 4u32
    let neg_u: u64 = -1u64
    let neg: i64 = -5i64
    let u_cmp: bool = 200u8 > 100u8
    let s_cmp: bool = -1i8 < 1i8
    let minc: i64 = -9223372036854775807i64 - 1i64
    let neg_min: i64 = -minc
    let nested: i64 = -(a + b) * 2i64 + c - d
    if A != a { return 1i64 }
    if B != b { return 1i64 }
    if C != c { return 1i64 }
    if D != d { return 1i64 }
    if E != e { return 1i64 }
    if F != f { return 1i64 }
    if G != g { return 1i64 }
    if H != h { return 1i64 }
    if I8V != i8v { return 1i64 }
    if U8V != u8v { return 1i64 }
    if SHR_S != shr_s { return 1i64 }
    if SHR_U != shr_u { return 1i64 }
    if BIT != bit { return 1i64 }
    if U32V != u32v { return 1i64 }
    if NEG_U != neg_u { return 1i64 }
    if NEG != neg { return 1i64 }
    if U_CMP != u_cmp { return 1i64 }
    if S_CMP != s_cmp { return 1i64 }
    if MINC != minc { return 1i64 }
    if NEG_MIN != neg_min { return 1i64 }
    if NESTED != nested { return 1i64 }
    return 0i64
}
"#;

const STATIC_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const K: i64 = 2i64 + 3i64
const K2: i64 = K * 2i64 + 1i64
const ARR: [i64; 2] = [2i64 + 3i64, 1i64 << 3i64]

static mut TABLE: [i64; 4] = [1i64 << 4i64, 3i64 * 5i64, -7i64 / 2i64, -7i64 % 2i64]
static mut S: i64 = K2 + 1i64
static mut FLAGS: [bool; 3] = [1i64 < 2i64, 2i64 == 2i64, 3i64 > 4i64]
static mut CMP: bool = 'a' < 'b'
static mut SHIFTED: [u8; 2] = [0x80u8 >> 7u8, (0xF0u8 & 0x3Cu8) | 0x01u8]

fn main() i64 {
    let k: i64 = K2
    let arr: [i64; 2] = ARR
    let mut ok: bool = k == 11i64 && arr[0] == 5i64 && arr[1] == 8i64
    unsafe {
        let t: *mut i64 = TABLE as *mut i64
        ok = ok && *t == 16i64 && *(t + 1i64) == 15i64 && *(t + 2i64) == -3i64 && *(t + 3i64) == -1i64
        let s: *mut i64 = S as *mut i64
        ok = ok && *s == 12i64
        let f: *mut bool = FLAGS as *mut bool
        ok = ok && *f && *(f + 1i64) && !(*(f + 2i64))
        let c: *mut bool = CMP as *mut bool
        ok = ok && *c
        let sh: *mut u8 = SHIFTED as *mut u8
        ok = ok && *sh == 1u8 && *(sh + 1i64) == 49u8
    }
    if ok {
        return 0i64
    }
    return 1i64
}
"#;

#[test]
fn const_ops_match_runtime() {
    let src = source("const_eval_ops_run.man", OPS_SRC);
    let home = target_home("ops");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "常量运算结果应与运行期一致（程序返回 0）：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_ops_in_static_aggregates_run() {
    let src = source("const_eval_ops_static.man", STATIC_SRC);
    let home = target_home("static");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const 算术参与 static/数组初值应可运行：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_ops_overflow_div_shift_are_diagnostics() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "const_add_overflow.man",
            "const X: i64 = 9223372036854775807i64 + 1i64\n",
            "常量表达式溢出",
        ),
        (
            "const_sub_overflow.man",
            "const X: i64 = (-9223372036854775807i64 - 1i64) - 1i64\n",
            "常量表达式溢出",
        ),
        (
            "const_mul_overflow.man",
            "const X: i64 = 9223372036854775807i64 * 2i64\n",
            "常量表达式溢出",
        ),
        (
            "const_unsigned_sub_underflow.man",
            "const X: u64 = 0u64 - 1u64\n",
            "常量表达式溢出",
        ),
        (
            "const_u8_add_overflow.man",
            "const X: u8 = 200u8 + 100u8\n",
            "常量表达式溢出",
        ),
        (
            "const_div_zero.man",
            "const X: i64 = 1i64 / 0i64\n",
            "常量表达式除零",
        ),
        (
            "const_rem_zero.man",
            "const X: i64 = 1i64 % 0i64\n",
            "常量表达式除零",
        ),
        (
            "const_min_div_neg1.man",
            "const M: i64 = -9223372036854775807i64 - 1i64\nconst X: i64 = M / -1i64\n",
            "常量表达式溢出",
        ),
        (
            "const_min_rem_neg1.man",
            "const M: i64 = -9223372036854775807i64 - 1i64\nconst X: i64 = M % -1i64\n",
            "常量表达式溢出",
        ),
        (
            "const_shl_oob.man",
            "const X: i64 = 1i64 << 64i64\n",
            "常量表达式移位量越界",
        ),
        (
            "const_shr_neg.man",
            "const X: i64 = 1i64 >> -1i64\n",
            "常量表达式移位量越界",
        ),
        (
            "const_short_circuit_not_skip.man",
            "const B: bool = true && (1i64 / 0i64 == 7i64)\n",
            "常量表达式除零",
        ),
        (
            "static_arith_div_zero.man",
            "static X: i64 = 1i64 / 0i64\n",
            "常量表达式除零",
        ),
        (
            "const_float_arith_r1.man",
            "const X: f64 = 1.5 + 2.5\n",
            "暂不支持浮点常量运算",
        ),
        (
            "const_cast_r1.man",
            "const X: u64 = 1i64 as u64\n",
            "暂不支持类型转换常量表达式",
        ),
    ];
    for (name, decls, needle) in cases {
        let src = source(
            name,
            &format!("{decls}fn main() i64 {{\n    return 0i64\n}}\n"),
        );
        let home = target_home("neg");
        let (code, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(code, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(
            err.contains("E-UNSUPPORTED") && err.contains(needle),
            "{name} 应报 E-UNSUPPORTED +「{needle}」：{err}"
        );
    }
}
