//! 2027-01-02 GL-11a/OQ-U-06：有符号整数 const 泛型参数（`i8`/`i16`/`i32`/`i64`；`isize` 见 `const_isize_params.rs`）。
//!
//! 覆盖：类型身份与布局、`impl<const N: i64>` 方法、泛型函数、负数实参与默认值、有符号算术/位运算/移位/比较、
//! `as` 有无符号转换、负数/范围溢出与类型不符负例。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-signed-params-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-const-signed-params-home-{tag}"));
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
struct Buf<const N: i64> {
    data: [u8; N]
}
impl<const N: i64> Buf<N> {
    fn get(&self) i64 {
        return N
    }
}
fn take5(b: Buf<5>) i64 {
    return b.data[4] as i64
}
struct Dflt<const N: i64 = 3> {
    data: [u8; N]
}
struct DNeg<const N: i64 = -5> {
    v: i64
}
impl<const N: i64> DNeg<N> {
    fn val(&self) i64 {
        return N
    }
}
fn zeros<const N: i64>() [u8; N] {
    return [0u8; N]
}
fn val<const N: i64>() i64 {
    return N
}
fn add10<const N: i64>() i64 {
    return N + 10i64
}
fn pick<const N: i64>() i64 {
    if N < 0i64 { return -1i64 }
    return 1i64
}
fn inner<const N: i64>() i64 {
    return N
}
fn outer<const N: i64>() i64 {
    return inner::<(N * 2i64)>()
}
fn s8<const N: i8>() i8 { return N }
fn s16<const N: i16>() i16 { return N }
fn s32<const N: i32>() i32 { return N }
fn s64<const N: i64>() i64 { return N }
fn u64v<const N: u64>() u64 { return N }
fn usizev<const N: usize>() usize { return N }
fn arr<const N: i64>() i64 {
    let a: [u8; N] = [0u8; N]
    return a[0] as i64
}
struct Tag<const N: i8> { v: i64 }
struct Tag16<const N: i16> { v: i16 }
fn main() i64 {
    if val::<-5i64>() != -5i64 { return 1i64 }
    if val::<(5i64 - 2i64)>() != 3i64 { return 2i64 }
    if val::<(-5i64 * 2i64)>() != -10i64 { return 3i64 }
    if val::<(-9i64 / 2i64)>() != -4i64 { return 4i64 }
    if val::<(-9i64 % 4i64)>() != -1i64 { return 5i64 }
    if val::<(-1i64 & 3i64)>() != 3i64 { return 6i64 }
    if val::<(-1i64 | 2i64)>() != -1i64 { return 7i64 }
    if val::<(-1i64 ^ 3i64)>() != -4i64 { return 8i64 }
    if val::<(-8i64 >> 1i64)>() != -4i64 { return 9i64 }
    if val::<(1i64 << 3i64)>() != 8i64 { return 10i64 }
    if val::<((5i64 < 0i64) as i64)>() != 0i64 { return 11i64 }
    if val::<((5i64 == 5i64) as i64)>() != 1i64 { return 12i64 }
    if add10::<5i64>() != 15i64 { return 13i64 }
    if pick::<-1i64>() != -1i64 { return 14i64 }
    if pick::<1i64>() != 1i64 { return 15i64 }
    if inner::<(2i64 - 9i64)>() != -7i64 { return 16i64 }
    if outer::<-3i64>() != -6i64 { return 17i64 }
    if s8::<-127i8>() != -127i8 { return 18i64 }
    if s16::<(30000i16 + 1i16)>() != 30001i16 { return 19i64 }
    if s32::<(-30000i32 - 1i32)>() != -30001i32 { return 20i64 }
    if s64::<(6000000000i64 - 1i64)>() != 5999999999i64 { return 21i64 }
    if val::<((5i64 as i8) as i64)>() != 5i64 { return 22i64 }
    if val::<((255u16) as i64)>() != 255i64 { return 23i64 }
    if val::<(((-1i64) as u8) as i64)>() != 255i64 { return 24i64 }
    if u64v::<((5i64) as u64)>() != 5u64 { return 25i64 }
    if usizev::<((7i64) as usize)>() != 7usize { return 26i64 }
    if s8::<5>() != 5i8 { return 27i64 }
    if s8::<5i8>() != 5i8 { return 28i64 }
    let b: Buf<5> = Buf::<5>([0u8; 5])
    if b.get() != 5i64 { return 30i64 }
    if take5(b) != 0i64 { return 31i64 }
    let d: Dflt = Dflt([0u8; 3])
    if size_of::<Dflt>() != 3usize { return 32i64 }
    let dn: DNeg = DNeg(7i64)
    if dn.val() != -5i64 { return 33i64 }
    let z: [u8; 4] = zeros::<4i64>()
    if z[3] != 0u8 { return 34i64 }
    let a7: [u8; 7] = zeros::<7i64>()
    if a7[6] != 0u8 { return 35i64 }
    if arr::<3i64>() != 0i64 { return 36i64 }
    let tg: Tag<5i8> = Tag::<5i8>(1i64)
    if tg.v != 1i64 { return 37i64 }
    let tg16: Tag16<5i16> = Tag16::<5i16>(2i16)
    if tg16.v != 2i16 { return 38i64 }
    if size_of::<Buf<5>>() != 5usize { return 39i64 }
    return 0i64
}
"#;

#[test]
fn const_signed_params_run() {
    let (c, out, err) = run_args("run", SRC, &["--run"]);
    assert_eq!(c, Some(0), "有符号整数 const 参数应运行 exit 0：{out}{err}");
}

#[test]
fn const_signed_params_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "i8_overflow_pos",
            "struct S<const N: i8> { x: i64 }\nfn main() i64 { let s: S<200> = S::<200>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 i8 范围",
        ),
        (
            "i8_overflow_128",
            "struct S<const N: i8> { x: i64 }\nfn main() i64 { let s: S<128> = S::<128>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 i8 范围",
        ),
        (
            "i8_overflow_neg",
            "struct S<const N: i8> { x: i64 }\nfn main() i64 { let s: S<-129> = S::<-129>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 i8 范围",
        ),
        (
            "i8_got_bool",
            "struct S<const N: i8> { x: i64 }\nfn main() i64 { let s: S<true> = S::<true>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "需要 i8 常量",
        ),
        (
            "i64_got_float",
            "struct S<const N: i64> { x: i64 }\nfn main() i64 { let s: S<1.5> = S::<1.5>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "浮点数",
        ),
        (
            "usize_from_signed",
            "struct S<const N: usize> { x: i64 }\nfn main() i64 { let s: S<5i64> = S::<5i64>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "有符号整数",
        ),
        (
            "i8_default_overflow",
            "struct D<const N: i8 = 200> { x: i64 }\nfn main() i64 { let d: D = D(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 i8 范围",
        ),
        (
            "i8_default_bool",
            "struct D<const N: i8 = true> { x: i64 }\nfn main() i64 { let d: D = D(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "布尔值",
        ),
        (
            "i8_add_overflow",
            "struct S<const N: i8> { x: i64 }\nfn main() i64 { let s: S<(100i8 + 100i8)> = S::<(100i8 + 100i8)>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "有符号溢出",
        ),
        (
            "i64_div_zero",
            "struct S<const N: i64> { x: i64 }\nfn main() i64 { let s: S<(1i64 / 0i64)> = S::<(1i64 / 0i64)>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "除零",
        ),
        (
            "i8_shift_out_of_range",
            "struct S<const N: i8> { x: i64 }\nfn main() i64 { let s: S<(1i8 << 8i8)> = S::<(1i8 << 8i8)>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "移位位数",
        ),
        (
            "signed_width_mismatch",
            "struct S<const N: i64> { x: i64 }\nfn main() i64 { let s: S<(-1i8 + 1i16)> = S::<(-1i8 + 1i16)>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "宽度不一致",
        ),
        (
            "negative_array_len",
            "struct S<const N: i64> { data: [u8; N] }\nfn main() i64 { let s: S<-1> = S::<-1>([0u8; 1])\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "不能为负",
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
