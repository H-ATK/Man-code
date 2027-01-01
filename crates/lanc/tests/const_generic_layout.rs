//! 2027-01-02 GL-11a：布局内建作 const 泛型实参/默认值（`f::<size_of::<u64>()>`）。
//!
//! mono 阶段（`TypeTable` 之前）支持目标无关的内建标量（不含 isize/usize）、元组与固定数组；
//! `size_of`/`align_of`/`offset_of`（元组/数组数字路径）与 `l_types::layout_of` 同规则。
//! 用户 struct/enum/引用/指针/字符串/泛型类型、isize/usize 显式 `E-TYPE-MISMATCH`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-generic-layout-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run(tag: &str, body: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-const-generic-layout-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let mut all: Vec<&str> = args.to_vec();
    all.push(p.to_str().expect("utf8"));
    let out = Command::new(lanc())
        .args(&all)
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

#[test]
fn const_generic_layout_builtins_run() {
    const SRC: &str = r#"
fn f<const N: usize>(x: [u8; N]) i64 {
    return N as i64
}
fn g<const N: usize = size_of::<u64>()>(x: [u8; N]) i64 {
    return N as i64
}
fn main() i64 {
    if f::<size_of::<u64>()>([0u8; 8]) != 8i64 { return 1i64 }
    if f::<align_of::<u32>()>([0u8; 4]) != 4i64 { return 2i64 }
    if f::<size_of::<(u64, u64)>()>([0u8; 16]) != 16i64 { return 3i64 }
    if f::<offset_of((u64, u16), 1)>([0u8; 8]) != 8i64 { return 4i64 }
    if f::<offset_of(([u16; 4], u8), 0.2)>([0u8; 4]) != 4i64 { return 5i64 }
    if f::<offset_of([u16; 4], 3)>([0u8; 6]) != 6i64 { return 6i64 }
    if f::<size_of::<[[u8; 2]; 3]>()>([0u8; 6]) != 6i64 { return 7i64 }
    if f::<align_of::<(u8, u64)>()>([0u8; 8]) != 8i64 { return 8i64 }
    if f::<offset_of(((u8, i64), u16), 0.1)>([0u8; 8]) != 8i64 { return 9i64 }
    if g([0u8; 8]) != 8i64 { return 10i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", SRC, &["--run"]);
    assert_eq!(
        c,
        Some(0),
        "布局内建作 const 泛型实参/默认值应运行 exit 0：{out}{err}"
    );
}

#[test]
fn const_generic_layout_boundaries_are_explicit() {
    let cases: [(&str, &str, &str, &str); 4] = [
        (
            "user_struct",
            "struct S { a: u8, b: u64 }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<S>()>() }\n",
            "E-TYPE-MISMATCH",
            "const 泛型实参布局",
        ),
        (
            "usize",
            "fn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<usize>()>() }\n",
            "E-TYPE-MISMATCH",
            "目标位宽",
        ),
        (
            "tuple_oob",
            "fn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<offset_of((u64, u16), 2)>() }\n",
            "E-TYPE-MISMATCH",
            "元组没有字段 `2`",
        ),
        (
            "ref_unsupported",
            "fn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<&u8>()>() }\n",
            "E-TYPE-MISMATCH",
            "const 泛型实参布局",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run(tag, body, &["--check"]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}
