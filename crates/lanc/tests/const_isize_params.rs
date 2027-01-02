//! 2027-01-02 GL-11a/OQ-U-06：`isize` const 泛型参数（位宽随目标指针；`usize` 范围亦随目标）。
//!
//! 覆盖：类型身份与布局、`impl<const N: isize>` 方法、泛型函数、负数/默认值、`as` 有无符号转换、
//! const fn 调用、嵌套泛型实参、目标 32 位的 isize/usize 范围。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-isize-params-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-const-isize-params-home-{tag}"));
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
struct Buf<const N: isize> {
    data: [u8; N]
}
impl<const N: isize> Buf<N> {
    fn get(&self) isize {
        return N
    }
}
struct Def<const N: isize = -5> {
    v: i64
}
impl<const N: isize> Def<N> {
    fn val(&self) isize {
        return N
    }
}
struct Tag<const N: isize> {
    v: i64
}
impl<const N: isize> Tag<N> {
    fn get(&self) isize {
        return N
    }
}
fn iv<const N: isize>() isize {
    return N
}
fn u8v<const N: u8>() u8 {
    return N
}
fn i64v<const N: i64>() i64 {
    return N
}
fn usizev<const N: usize>() isize {
    return N as isize
}
fn mix<const A: isize, const B: isize = (A + 1isize)>() isize {
    return B
}
fn inner<const N: isize>() isize {
    return N
}
fn outer<const N: isize>() isize {
    return inner::<(N * 2isize)>()
}
const fn dbl(x: isize) isize {
    return x * 2isize
}
fn main() i64 {
    if iv::<-5isize>() != -5isize { return 1i64 }
    if iv::<-5>() != -5isize { return 2i64 }
    if iv::<(5isize - 2isize)>() != 3isize { return 3i64 }
    if iv::<((5isize < 0isize) as i64 as isize)>() != 0isize { return 4i64 }
    if iv::<(5i64 as isize)>() != 5isize { return 5i64 }
    if i64v::<(5isize as i64)>() != 5i64 { return 6i64 }
    if u8v::<(-1isize as u8)>() != 255u8 { return 7i64 }
    if usizev::<(7isize as usize)>() != 7isize { return 8i64 }
    if iv::<(7usize as isize)>() != 7isize { return 9i64 }
    if iv::<dbl(5isize)>() != 10isize { return 10i64 }
    if mix::<1isize>() != 2isize { return 11i64 }
    if outer::<-3isize>() != -6isize { return 12i64 }
    let b: Buf<5isize> = Buf::<5isize>([0u8; 5])
    if b.get() != 5isize { return 13i64 }
    let d: Def = Def(1i64)
    if d.val() != -5isize { return 14i64 }
    let t: Tag<-5isize> = Tag::<-5isize>(1i64)
    if t.get() != -5isize { return 15i64 }
    if size_of::<Buf<5isize>>() != 5usize { return 16i64 }
    if size_of::<Tag<-5isize>>() != 8usize { return 17i64 }
    if iv::<(0isize)>() != 0isize { return 18i64 }
    return 0i64
}
"#;

#[test]
fn const_isize_params_run() {
    let (c, out, err) = run_args("run", SRC, &["--run"]);
    assert_eq!(c, Some(0), "isize const 参数应运行 exit 0：{out}{err}");
}

#[test]
fn const_isize_params_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "isize_overflow",
            "struct S<const N: isize> { x: i64 }\nfn main() i64 { let s: S<9223372036854775808> = S::<9223372036854775808>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 isize 范围",
        ),
        (
            "isize_overflow_neg",
            "struct S<const N: isize> { x: i64 }\nfn main() i64 { let s: S<-9223372036854775809> = S::<-9223372036854775809>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 i64 范围",
        ),
        (
            "isize_default_overflow",
            "struct D<const N: isize = 9223372036854775808> { x: i64 }\nfn main() i64 { let d: D = D(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "超出 isize 范围",
        ),
        (
            "isize_got_bool",
            "struct S<const N: isize> { x: i64 }\nfn main() i64 { let s: S<true> = S::<true>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "需要 isize 常量",
        ),
        (
            "isize_got_float",
            "struct S<const N: isize> { x: i64 }\nfn main() i64 { let s: S<1.5> = S::<1.5>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "浮点数",
        ),
        (
            "isize_mix_i64",
            "fn iv<const N: isize>() isize { return N }\nfn main() i64 { let x: isize = iv::<(1isize + 1i64)>()\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "混用",
        ),
        (
            "usize_from_isize",
            "struct S<const N: usize> { x: i64 }\nfn main() i64 { let s: S<5isize> = S::<5isize>(1i64)\n return 0i64 }\n",
            "E-TYPE-MISMATCH",
            "有符号整数",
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
fn const_isize_params_target_pointer_width() {
    let target = "riscv32-unknown-none-elf";
    let small = "fn iv<const N: isize>() isize { return N }\nfn main() i64 { if iv::<-5isize>() != -5isize { return 1i64 }\n return 0i64 }\n";
    let (c, out, err) = run_args("rv32-small", small, &["--target", target, "--check"]);
    assert_eq!(
        c,
        Some(0),
        "32 位目标上 isize const 参数小值应通过：{out}{err}"
    );
    let big_isize = "struct S<const N: isize> { x: i64 }\nfn main() i64 { let s: S<3000000000> = S::<3000000000>(1i64)\n return 0i64 }\n";
    let (c2, _out2, err2) = run_args(
        "rv32-big-isize",
        big_isize,
        &["--target", target, "--check"],
    );
    assert_eq!(c2, Some(1), "32 位目标上超大 isize 应失败：{err2}");
    assert!(
        err2.contains("E-TYPE-MISMATCH")
            && err2.contains("超出 isize 范围（-2147483648..=2147483647）"),
        "应报 32 位 isize 范围：{err2}"
    );
    let big_usize = "struct S<const N: usize> { x: i64 }\nfn main() i64 { let s: S<5000000000> = S::<5000000000>(1i64)\n return 0i64 }\n";
    let (c3, _out3, err3) = run_args(
        "rv32-big-usize",
        big_usize,
        &["--target", target, "--check"],
    );
    assert_eq!(c3, Some(1), "32 位目标上超大 usize 应失败：{err3}");
    assert!(
        err3.contains("E-TYPE-MISMATCH") && err3.contains("超出 usize 范围（0..=4294967295）"),
        "应报 32 位 usize 范围：{err3}"
    );
}
