//! GL-11a 主线 R2（2026-12-19）：浮点常量运算 + 常量 `as` 转换。
//!
//! 覆盖：
//! - 浮点 `+ - * / %`、比较（`== != < <= > >=`，含 NaN/inf/`-0.0`）、一元 `-`（`fneg`）；
//!   f32 按 f32 运算（`0.1f32 + 0.2f32 == 0.3f32` 为 true），f64 按 f64 运算（`0.1 + 0.2 == 0.3` 为 false）；
//! - `as` 转换：int↔int（截断/符号扩展/零扩展）、int→float（sitofp/uitofp）、float↔float（fpext/fptrunc）、
//!   float→int（截断向零；边界 i64::MIN、u8 255.9、i32 -128.9）、bool/char→int、整数 0→指针（零初始化）；
//! - 负例：float→int 的 NaN/无穷/越界（运行期是 UB → 编译期报错）、非零整数→指针；
//! - 与运行期同一表达式逐项对拍（const 值 == 运行期值）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-eval-float-cast-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-eval-fc-home-{tag}"));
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

const FLOAT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const A: f64 = 1.5 + 2.25 * 2.0
const B: f64 = 10.0 / 4.0
const C: f64 = 10.0 % 3.0
const D: f64 = -1.5
const E: bool = 1.0 < 2.0 && 2.0 <= 2.0 && 3.0 > 2.0 && 3.0 != 2.0 && 1.0 == 1.0
const NAN: f64 = 0.0 / 0.0
const NAN_NE: bool = NAN != NAN
const NAN_EQ: bool = NAN == NAN
const NAN_LT: bool = NAN < 1.0
const INF: f64 = 1.0 / 0.0
const NEG_INF: f64 = -1.0 / 0.0
const INV_NEGZ: f64 = 1.0 / -0.0
const R: f64 = -10.0 % 3.0
const F32A: f32 = 0.1f32 + 0.2f32
const F32B: f32 = 0.3f32
const F32_EQ: bool = F32A == F32B
const F32_CMP: bool = 0.1f32 + 0.2f32 == 0.3f32
const F64_EQ: bool = 0.1 + 0.2 == 0.3
const F64_NE: bool = 0.1 + 0.2 != 0.3
const REM_ZERO_NE: bool = (1.0 % 0.0) != (1.0 % 0.0)
const INF_GT: bool = INF > 1.0
const NEG_INF_LT: bool = NEG_INF < 0.0

static mut FSTATIC: f64 = 1.5 * 2.0 + 0.25
static mut F32STATIC: f32 = 0.1f32 + 0.2f32
static mut INF_STATIC: f64 = 1.0 / 0.0
static mut NEG_INF_STATIC: f64 = -1.0 / 0.0

fn main() i64 {
    let a: f64 = 1.5 + 2.25 * 2.0
    let b: f64 = 10.0 / 4.0
    let c: f64 = 10.0 % 3.0
    let d: f64 = -1.5
    let e: bool = 1.0 < 2.0 && 2.0 <= 2.0 && 3.0 > 2.0 && 3.0 != 2.0 && 1.0 == 1.0
    let nan: f64 = 0.0 / 0.0
    let nan_ne: bool = nan != nan
    let nan_eq: bool = nan == nan
    let nan_lt: bool = nan < 1.0
    let inf: f64 = 1.0 / 0.0
    let neg_inf: f64 = -1.0 / 0.0
    let inv_negz: f64 = 1.0 / -0.0
    let r: f64 = -10.0 % 3.0
    let f32a: f32 = 0.1f32 + 0.2f32
    let f32b: f32 = 0.3f32
    let f32_eq: bool = f32a == f32b
    let f32_cmp: bool = 0.1f32 + 0.2f32 == 0.3f32
    let f64_eq: bool = 0.1 + 0.2 == 0.3
    let f64_ne: bool = 0.1 + 0.2 != 0.3
    let rem_zero_ne: bool = (1.0 % 0.0) != (1.0 % 0.0)
    let inf_gt: bool = inf > 1.0
    let neg_inf_lt: bool = neg_inf < 0.0
    if A != a { return 1i64 }
    if B != b { return 1i64 }
    if C != c { return 1i64 }
    if D != d { return 1i64 }
    if E != e { return 1i64 }
    if NAN_NE != nan_ne { return 1i64 }
    if NAN_EQ != nan_eq { return 1i64 }
    if NAN_LT != nan_lt { return 1i64 }
    if INF != inf { return 1i64 }
    if NEG_INF != neg_inf { return 1i64 }
    if INV_NEGZ != inv_negz { return 1i64 }
    if INV_NEGZ != NEG_INF { return 1i64 }
    if R != r { return 1i64 }
    if F32A != f32a { return 1i64 }
    if F32B != f32b { return 1i64 }
    if F32_EQ != f32_eq { return 1i64 }
    if F32_CMP != f32_cmp { return 1i64 }
    if F64_EQ != f64_eq { return 1i64 }
    if F64_NE != f64_ne { return 1i64 }
    if REM_ZERO_NE != rem_zero_ne { return 1i64 }
    if INF_GT != inf_gt { return 1i64 }
    if NEG_INF_LT != neg_inf_lt { return 1i64 }
    let mut ok: bool = true
    unsafe {
        let fs: *mut f64 = FSTATIC as *mut f64
        ok = ok && *fs == (1.5 * 2.0 + 0.25)
        let f32s: *mut f32 = F32STATIC as *mut f32
        ok = ok && *f32s == (0.1f32 + 0.2f32)
        let is: *mut f64 = INF_STATIC as *mut f64
        ok = ok && *is == (1.0 / 0.0)
        let nis: *mut f64 = NEG_INF_STATIC as *mut f64
        ok = ok && *nis == (-1.0 / 0.0)
    }
    if ok { return 0i64 }
    return 1i64
}
"#;

const CAST_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const A: u8 = 300i32 as u8
const B: i8 = 255u8 as i8
const C: u64 = (-1i8) as u64
const D: i64 = 255u8 as i64
const E: i32 = (-1i64) as i32
const F: u16 = 0x12345i32 as u16
const G: u32 = 0xFFFFFFFFu64 as u32
const H: f64 = 7i64 as f64
const I: f32 = (-7i8) as f32
const J: f64 = 18446744073709551615u64 as f64
const K: i64 = 1.9 as i64
const L: i64 = (-1.9) as i64
const M: u8 = 255.9 as u8
const N: i32 = (-128.9) as i32
const O: i64 = 3.0 as i64
const P: f64 = 1.5f32 as f64
const Q: f32 = 0.1 as f32
const R: f32 = 0.1f64 as f32
const S: f32 = 10000000000000000000000000000000000000000.0 as f32
const T: i64 = 1.9f32 as i64
const U: bool = (true as i64) == 1i64
const V: i64 = 'a' as i64
const W: i32 = 'é' as i32
const X: u32 = '😀' as u32
const Y: i8 = 'é' as i8
const KB: i64 = (-9223372036854775808.0) as i64
static mut PTR: *mut u8 = 0i64 as *mut u8

fn main() i64 {
    let a: u8 = 300i32 as u8
    let b: i8 = 255u8 as i8
    let c: u64 = (-1i8) as u64
    let d: i64 = 255u8 as i64
    let e: i32 = (-1i64) as i32
    let f: u16 = 0x12345i32 as u16
    let g: u32 = 0xFFFFFFFFu64 as u32
    let h: f64 = 7i64 as f64
    let i: f32 = (-7i8) as f32
    let j: f64 = 18446744073709551615u64 as f64
    let k: i64 = 1.9 as i64
    let l: i64 = (-1.9) as i64
    let m: u8 = 255.9 as u8
    let n: i32 = (-128.9) as i32
    let o: i64 = 3.0 as i64
    let p: f64 = 1.5f32 as f64
    let q: f32 = 0.1 as f32
    let r: f32 = 0.1f64 as f32
    let s: f32 = 10000000000000000000000000000000000000000.0 as f32
    let t: i64 = 1.9f32 as i64
    let u: bool = (true as i64) == 1i64
    let v: i64 = 'a' as i64
    let w: i32 = 'é' as i32
    let x: u32 = '😀' as u32
    let y: i8 = 'é' as i8
    let kb: i64 = (-9223372036854775808.0) as i64
    if A != a { return 1i64 }
    if B != b { return 1i64 }
    if C != c { return 1i64 }
    if D != d { return 1i64 }
    if E != e { return 1i64 }
    if F != f { return 1i64 }
    if G != g { return 1i64 }
    if H != h { return 1i64 }
    if I != i { return 1i64 }
    if J != j { return 1i64 }
    if K != k { return 1i64 }
    if L != l { return 1i64 }
    if M != m { return 1i64 }
    if N != n { return 1i64 }
    if O != o { return 1i64 }
    if P != p { return 1i64 }
    if Q != q { return 1i64 }
    if R != r { return 1i64 }
    if S != s { return 1i64 }
    if T != t { return 1i64 }
    if U != u { return 1i64 }
    if V != v { return 1i64 }
    if W != w { return 1i64 }
    if X != x { return 1i64 }
    if Y != y { return 1i64 }
    if KB != kb { return 1i64 }
    let mut ok: bool = true
    unsafe {
        let pv: *mut u8 = *PTR
        let ptr_val: usize = pv as usize
        ok = ok && ptr_val == 0usize
    }
    if ok { return 0i64 }
    return 1i64
}
"#;

#[test]
fn float_const_ops_match_runtime() {
    let src = source("float_const_ops.man", FLOAT_SRC);
    let home = target_home("float");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "浮点常量运算应与运行期一致（返回 0）：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn casts_const_match_runtime() {
    let src = source("casts_const.man", CAST_SRC);
    let home = target_home("cast");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "常量 as 转换应与运行期一致（返回 0）：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn float_cast_boundaries_are_diagnostics() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "cast_nan.man",
            "const X: i64 = (0.0 / 0.0) as i64\n",
            "NaN/无穷大",
        ),
        (
            "cast_inf.man",
            "const X: i64 = (1.0 / 0.0) as i64\n",
            "NaN/无穷大",
        ),
        (
            "cast_u8_over.man",
            "const X: u8 = 256.0 as u8\n",
            "浮点→无符号整数",
        ),
        (
            "cast_u8_neg.man",
            "const X: u8 = (-1.0) as u8\n",
            "浮点→无符号整数",
        ),
        (
            "cast_i8_over.man",
            "const X: i8 = 128.0 as i8\n",
            "浮点→有符号整数",
        ),
        (
            "cast_i32_over.man",
            "const X: i32 = 2147483648.0 as i32\n",
            "浮点→有符号整数",
        ),
        (
            "cast_i64_over.man",
            "const X: i64 = 9223372036854775808.0 as i64\n",
            "浮点→有符号整数",
        ),
        (
            "cast_i64_huge.man",
            "const X: i64 = 1000000000000000000000000000000.0 as i64\n",
            "浮点→有符号整数",
        ),
        (
            "cast_u64_over.man",
            "const X: u64 = 18446744073709551616.0 as u64\n",
            "浮点→无符号整数",
        ),
        (
            "cast_nonzero_ptr.man",
            "const P: *mut u8 = 1i64 as *mut u8\n",
            "非零整数→指针",
        ),
        (
            "cast_static_nan.man",
            "static X: i64 = (0.0 / 0.0) as i64\n",
            "NaN/无穷大",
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
