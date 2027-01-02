//! 2027-01-02 GL-11a/OQ-U-06：无符号整数 const 泛型参数（`u8`/`u16`/`u32`/`u64`，`usize` 已有）。
//!
//! 覆盖：类型身份与布局、`impl<const N: u8>` 方法、泛型函数、默认值/引用前面 const 参数、
//! 表达式实参、`as u8` 转换、范围越界与类型不符负例；无符号范围随目标（usize 32 位），i128 等仍 E-UNSUPPORTED（有符号整数见 `const_signed_params.rs`，浮点见 `const_float_params.rs`，isize 见 `const_isize_params.rs`）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-uint-params-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_args(tag: &str, body: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-const-uint-params-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(args)
        .arg(p.to_str().expect("utf8"))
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

const SRC: &str = r#"
struct Buf<const N: u8> {
    data: [u8; N]
}
impl<const N: u8> Buf<N> {
    fn len_bytes(&self) u8 {
        return N
    }
}
fn take3(b: Buf<3>) i64 {
    return b.data[2] as i64
}
struct Dflt<const N: u8 = 3> {
    data: [u8; N]
}
fn zeros<const N: u8>() [u8; N] {
    return [0u8; N]
}
fn addone<const N: u8>() u8 {
    return (N as u8) + 1u8
}
fn sel<const A: u8, const B: u8 = A>() u8 {
    return B
}
struct W16<const N: u16> { data: [u8; N] }
struct W32<const N: u32> { data: [u8; N] }
struct W64<const N: u64> { data: [u8; N] }
fn main() i64 {
    let b: Buf<3> = Buf::<3>([1u8, 2u8, 3u8])
    if b.len_bytes() != 3u8 { return 1i64 }
    if take3(b) != 3i64 { return 2i64 }
    let b2: Buf<3> = Buf::<3>([1u8, 2u8, 3u8])
    if b2.data[1] != 2u8 { return 3i64 }
    let d: Dflt = Dflt([0u8; 3])
    if size_of::<Dflt>() != 3usize { return 4i64 }
    if size_of::<Buf<3>>() != 3usize { return 5i64 }
    let z: [u8; 4] = zeros::<4u8>()
    if z[3] != 0u8 { return 6i64 }
    if addone::<4u8>() != 5u8 { return 7i64 }
    if sel::<4u8>() != 4u8 { return 8i64 }
    if sel::<4u8, 9u8>() != 9u8 { return 9i64 }
    let w: W16<300> = W16::<300>([0u8; 300])
    if size_of::<W16<300>>() != 300usize { return 10i64 }
    if w.data[299] != 0u8 { return 11i64 }
    let w32: W32<600> = W32::<600>([0u8; 600])
    if size_of::<W32<600>>() != 600usize { return 12i64 }
    if w32.data[599] != 0u8 { return 13i64 }
    let w64: W64<2> = W64::<2>([0u8; 2])
    if size_of::<W64<2>>() != 2usize { return 14i64 }
    if w64.data[1] != 0u8 { return 15i64 }
    let c: Buf<2> = Buf::<1 + 1>([0u8, 0u8])
    if c.data[1] != 0u8 { return 16i64 }
    let cast: Buf<1> = Buf::<1 as u8>([0u8])
    if cast.data[0] != 0u8 { return 17i64 }
    if d.data[2] != 0u8 { return 18i64 }
    return 0i64
}
"#;

#[test]
fn const_uint_params_run() {
    let (c, out, err) = run_args("run", SRC, &["--run"]);
    assert_eq!(c, Some(0), "无符号整数 const 参数应运行 exit 0：{out}{err}");
}

#[test]
fn const_uint_params_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "i128_rejected",
            "struct S<const N: i128> { x: i64 }\nfn main() i64 { return 0i64 }\n",
            "E-UNSUPPORTED",
            "只支持 `usize`/`isize`/`u8`/`u16`/`u32`/`u64`/`i8`/`i16`/`i32`/`i64`/`f32`/`f64`/`bool`/`char`",
        ),
        (
            "u8_overflow",
            "struct S<const N: u8> { data: [u8; N] }\nfn main() i64 { let s: S<256> = S::<256>([0u8; 256])\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 u8 范围",
        ),
        (
            "u16_overflow",
            "struct S<const N: u16> { data: [u8; N] }\nfn main() i64 { let s: S<70000> = S::<70000>([0u8; 1])\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 u16 范围",
        ),
        (
            "u32_overflow",
            "struct S<const N: u32> { data: [u8; N] }\nfn main() i64 { let s: S<5000000000> = S::<5000000000>([0u8; 1])\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 u32 范围",
        ),
        (
            "u8_default_overflow",
            "struct D<const N: u8 = 256> { data: [u8; N] }\nfn main() i64 { let d: D = D([0u8; 1])\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 u8 范围",
        ),
        (
            "u8_got_bool",
            "struct S<const N: u8> { data: [u8; N] }\nfn main() i64 { let s: S<true> = S::<true>([0u8; 1])\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "需要 u8 常量，却得到布尔值",
        ),
        (
            "u8_got_char",
            "struct S<const N: u8> { data: [u8; N] }\nfn main() i64 { let s: S<'A'> = S::<'A'>([0u8; 1])\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "需要 u8 常量，却得到字符",
        ),
        (
            "u8_identity",
            "struct Buf<const N: u8> { data: [u8; N] }\nfn take3(b: Buf<3>) i64 { return b.data[2] as i64 }\nfn main() i64 { let b4: Buf<4> = Buf::<4>([1u8, 1u8, 1u8, 1u8])\n return take3(b4) }\n",
            "E-TYPE-MISMATCH",
            "却得到",
        ),
        (
            "u8_arith_overflow",
            "struct S<const N: u8> { data: [u8; N] }\nfn main() i64 { let s: S<255 + 1> = S::<255 + 1>([0u8; 1])\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 u8 范围",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run_args(tag, body, &["--check"]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}

#[test]
fn const_uint_params_generic_fn_ir_names() {
    let body = r#"
struct Buf<const N: u8> { data: [u8; N] }
fn zeros<const N: u8>() [u8; N] { return [0u8; N] }
fn main() i64 {
    let b: Buf<3> = Buf::<3>([0u8, 0u8, 0u8])
    let z: [u8; 4] = zeros::<4u8>()
    return (b.data[2] as i64) + (z[3] as i64)
}
"#;
    let (c, out, err) = run_args("ir", body, &["--emit-ir"]);
    assert_eq!(c, Some(0), "应生成 IR：{out}{err}");
    assert!(
        out.contains("Buf$k3") || out.contains("zeros$k4"),
        "IR 应体现 const 实参 mangling：{out}{err}"
    );
}

#[test]
fn const_uint_params_substitution_keeps_type_suffix_run() {
    let body = r#"
struct P {
    a: usize,
    b: usize
}
const fn mkpair<const N: usize>() P { return P(N, N + 1usize) }
fn addn<const N: usize>() usize { return N + 1usize }
fn add8<const N: u8>() u8 { return N + 1u8 }
fn add16<const N: u16>() u16 { return N + 1u16 }
fn add32<const N: u32>() u32 { return N + 1u32 }
fn add64<const N: u64>() u64 { return N + 1u64 }
struct Buf<const N: usize> {
    data: [u8; N]
}
impl<const N: usize> Buf<N> {
    fn plus(&self) usize { return N + 2usize }
    fn arr(&self) [u8; N + 1usize] { return [0u8; N + 1usize] }
}
fn main() i64 {
    if addn::<5usize>() != 6usize { return 1i64 }
    if add8::<5u8>() != 6u8 { return 2i64 }
    if add16::<5u16>() != 6u16 { return 3i64 }
    if add32::<5u32>() != 6u32 { return 4i64 }
    if add64::<5u64>() != 6u64 { return 5i64 }
    let b: Buf<5usize> = Buf::<5usize>([0u8; 5])
    if b.plus() != 7usize { return 6i64 }
    let a: [u8; 6usize] = b.arr()
    if a[5] != 0u8 { return 7i64 }
    let p: P = mkpair::<4usize>()
    if p.a != 4usize || p.b != 5usize { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run_args("suffix", body, &["--run"]);
    assert_eq!(
        c,
        Some(0),
        "无符号 const 参数代入后应保留字面量类型（N + 1u8/u16/u32/u64/usize、impl 方法/数组长度）exit 0：{out}{err}"
    );
}
