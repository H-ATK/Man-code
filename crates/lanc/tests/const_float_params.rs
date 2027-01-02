//! 2027-01-02 GL-11a/OQ-U-06：浮点 const 泛型参数（`f32`/`f64`，`isize` 仍拒）。
//!
//! 覆盖：类型身份与布局、`impl<const F: f64>` 方法、泛型函数、负数/默认值、浮点算术/比较/`as` 转换、
//! 真假浮点宽度（无后缀按参数宽度）、f32 舍入、NaN/无穷/整数与宽度混用负例。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-float-params-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-const-float-params-home-{tag}"));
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
struct Buf<const F: f32> {
    x: i64
}
impl<const F: f32> Buf<F> {
    fn get(&self) f32 {
        return F
    }
}
struct Def<const F: f64 = 2.5> {
    x: i64
}
impl<const F: f64> Def<F> {
    fn get(&self) f64 {
        return F
    }
}
struct Len<const F: f64> {
    data: [u8; F as usize]
}
struct TagF<const F: f64> {
    v: i64
}
fn f32v<const F: f32>() f32 {
    return F
}
fn f64v<const F: f64>() f64 {
    return F
}
fn df<const F: f32 = 1.5>() f32 {
    return F
}
fn mix<const A: f64, const B: f64 = (A + 1.0f64)>() f64 {
    return B
}
fn innerf<const F: f64>() f64 {
    return F
}
fn outerf<const F: f64>() f64 {
    return innerf::<(F * 2.0f64)>()
}
const fn half(x: f64) f64 {
    return x / 2.0f64
}
fn main() i64 {
    if f32v::<1.5f32>() != 1.5f32 { return 1i64 }
    if f32v::<1.5>() != 1.5f32 { return 2i64 }
    if f64v::<-2.5f64>() != -2.5f64 { return 3i64 }
    if f64v::<(1.5f64 + 2.25f64)>() != 3.75f64 { return 4i64 }
    if f32v::<(1.5f32 * 2.0f32)>() != 3.0f32 { return 5i64 }
    if f64v::<(7.5f64 / 2.5f64)>() != 3.0f64 { return 6i64 }
    if f64v::<(7.5f64 % 2.0f64)>() != 1.5f64 { return 7i64 }
    if f64v::<((2.5f64 < 3.5f64) as i64 as f64)>() != 1.0f64 { return 8i64 }
    if f32v::<(2.5f64 as f32)>() != 2.5f32 { return 9i64 }
    if f64v::<(2.5f32 as f64)>() != 2.5f64 { return 10i64 }
    if f64v::<(3i64 as f64)>() != 3.0f64 { return 11i64 }
    if f64v::<((7.9f64 as i64) as f64)>() != 7.0f64 { return 12i64 }
    let d: Def = Def(1i64)
    if d.get() != 2.5f64 { return 13i64 }
    if df() != 1.5f32 { return 14i64 }
    if mix::<1.5f64>() != 2.5f64 { return 15i64 }
    if outerf::<-1.25f64>() != -2.5f64 { return 16i64 }
    if f64v::<half(5.0f64)>() != 2.5f64 { return 17i64 }
    let l: Len<3.9f64> = Len::<3.9f64>([0u8; 3])
    if l.data[2] != 0u8 { return 18i64 }
    let b: Buf<1.25f32> = Buf::<1.25f32>(7i64)
    if b.get() != 1.25f32 { return 19i64 }
    if f32v::<0.5>() != 0.5f32 { return 20i64 }
    if f64v::<(10.0f64 / 4.0f64)>() != 2.5f64 { return 21i64 }
    if f32v::<0.1>() != 0.1f32 { return 22i64 }
    let z: TagF<0.0> = TagF::<0.0>(1i64)
    let nz: TagF<-0.0> = TagF::<-0.0>(2i64)
    if z.v != 1i64 || nz.v != 2i64 { return 23i64 }
    if size_of::<Buf<1.25f32>>() != 8usize { return 24i64 }
    if size_of::<Def>() != 8usize { return 25i64 }
    return 0i64
}
"#;

#[test]
fn const_float_params_run() {
    let (c, out, err) = run_args("run", SRC, &["--run"]);
    assert_eq!(c, Some(0), "浮点 const 参数应运行 exit 0：{out}{err}");
}

#[test]
fn const_float_params_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "f32_got_int",
            "struct S<const F: f32> { x: i64 }\nfn main() i64 { let s: S<5> = S::<5>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "需要 f32 常量",
        ),
        (
            "f32_got_bool",
            "struct S<const F: f32> { x: i64 }\nfn main() i64 { let s: S<true> = S::<true>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "布尔值",
        ),
        (
            "f64_got_char",
            "struct S<const F: f64> { x: i64 }\nfn main() i64 { let s: S<'A'> = S::<'A'>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "字符",
        ),
        (
            "f32_width_mismatch",
            "struct S<const F: f32> { x: i64 }\nfn main() i64 { let s: S<1.5f64> = S::<1.5f64>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "浮点宽度不一致",
        ),
        (
            "f64_width_mismatch_expr",
            "struct S<const F: f64> { x: i64 }\nfn main() i64 { let s: S<(1.5f32 + 2.5f32)> = S::<(1.5f32 + 2.5f32)>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "浮点宽度不一致",
        ),
        (
            "f64_default_int",
            "struct D<const F: f64 = 3> { x: i64 }\nfn main() i64 { let d: D = D(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "需要 f64 常量",
        ),
        (
            "f32_default_width",
            "struct D<const F: f32 = 1.5f64> { x: i64 }\nfn main() i64 { let d: D = D(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "浮点宽度不一致",
        ),
        (
            "float_nan",
            "fn f<const F: f64>() f64 { return F }\nfn main() i64 { let x: f64 = f::<(0.0f64 / 0.0f64)>()\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "NaN/无穷",
        ),
        (
            "float_inf",
            "fn f<const F: f64>() f64 { return F }\nfn main() i64 { let x: f64 = f::<(1.0f64 / 0.0f64)>()\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "NaN/无穷",
        ),
        (
            "float_int_mix",
            "fn f<const F: f64>() f64 { return F }\nfn main() i64 { let x: f64 = f::<(1i64 + 1.5f64)>()\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "整数与浮点不能直接混用",
        ),
        (
            "neg_zero_identity",
            "struct S<const F: f64> { x: i64 }\nfn take0(s: S<0.0>) i64 { return s.x }\nfn main() i64 { let s: S<-0.0> = S::<-0.0>(1i64)\n return take0(s) }\n",
            "E-TYPE-MISMATCH",
            "却得到",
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
