//! 2027-01-02 GL-11a：布局内建作 const 泛型实参/默认值（`f::<size_of::<u64>()>`）。
//!
//! mono 阶段（`TypeTable` 之前）支持目标无关的内建标量（不含 isize/usize）、元组、固定数组、
//! 非泛型普通 struct/enum（无 repr/位域）、用户泛型 struct/enum 的具体实例（类型参数/默认值、
//! const 参数/默认值）、String/Vec/HashMap（固定 24B/8）与内建 Option/Result（默认枚举布局）；
//! `size_of`/`align_of`/`offset_of`（元组/数组/普通及泛型 struct 实例字段路径）与 `l_types::layout_of` 同规则。
//! `#[repr]`/位域/引用/指针/Box/str/切片/isize·usize/其它泛型类型显式 `E-TYPE-MISMATCH`。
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
struct S { a: u8, b: u64 }
struct P(i64, u8)
struct G<T> { a: u8, b: T }
struct H<T, U = u64> { x: T, y: U, z: u8 }
struct K { g: G<u64>, k: u8 }
struct Buf<const N: usize> { data: [u8; N] }
struct Buf2<T, const N: usize> { x: T, data: [u8; N] }
struct Wrap<T, const N: usize = 3> { x: T, data: [u8; N] }
struct Flag<const B: bool> { x: u8 }
struct Chr<const C: char> { x: u16 }
enum En { A, B(u64), C(i64, i64) }
enum Un { X, Y }
enum NestE { P(En), Q(u8) }
enum Maybe<T> { Nope, Yep(T) }
enum PairE<T, U = u64> { A(T), B(U), C }
enum ArrE<const N: usize> { X([u8; N]), Y }
struct Heap { s: String, v: Vec<u8>, m: HashMap<i64, i64> }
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
    if f::<size_of::<S>()>([0u8; 16]) != 16i64 { return 11i64 }
    if f::<align_of::<S>()>([0u8; 8]) != 8i64 { return 12i64 }
    if f::<offset_of(S, b)>([0u8; 8]) != 8i64 { return 13i64 }
    if f::<offset_of(S, a)>([0u8; 0]) != 0i64 { return 14i64 }
    if f::<size_of::<P>()>([0u8; 16]) != 16i64 { return 15i64 }
    if f::<offset_of(P, 1)>([0u8; 8]) != 8i64 { return 16i64 }
    if f::<size_of::<G<u64>>()>([0u8; 16]) != 16i64 { return 17i64 }
    if f::<align_of::<G<u64>>()>([0u8; 8]) != 8i64 { return 18i64 }
    if f::<size_of::<G<u8>>()>([0u8; 2]) != 2i64 { return 19i64 }
    if f::<size_of::<H<u32>>()>([0u8; 24]) != 24i64 { return 20i64 }
    if f::<align_of::<H<u32>>()>([0u8; 8]) != 8i64 { return 21i64 }
    if f::<offset_of(G<u64>, b)>([0u8; 8]) != 8i64 { return 22i64 }
    if f::<offset_of(G<u8>, b)>([0u8; 1]) != 1i64 { return 23i64 }
    if f::<offset_of(H<u32>, y)>([0u8; 8]) != 8i64 { return 24i64 }
    if f::<offset_of(H<u32>, z)>([0u8; 16]) != 16i64 { return 25i64 }
    if f::<size_of::<K>()>([0u8; 24]) != 24i64 { return 26i64 }
    if f::<offset_of(K, g.b)>([0u8; 8]) != 8i64 { return 27i64 }
    if f::<size_of::<Buf<4>>()>([0u8; 4]) != 4i64 { return 28i64 }
    if f::<align_of::<Buf<4>>()>([0u8; 1]) != 1i64 { return 29i64 }
    if f::<offset_of(Buf<4>, data)>([0u8; 0]) != 0i64 { return 30i64 }
    if f::<size_of::<Buf<5>>()>([0u8; 5]) != 5i64 { return 31i64 }
    if f::<size_of::<Buf2<u64, 3>>()>([0u8; 16]) != 16i64 { return 32i64 }
    if f::<offset_of(Buf2<u64, 3>, data)>([0u8; 8]) != 8i64 { return 33i64 }
    if f::<size_of::<Buf2<u8, 3>>()>([0u8; 4]) != 4i64 { return 34i64 }
    if f::<size_of::<Wrap<u64>>()>([0u8; 16]) != 16i64 { return 35i64 }
    if f::<offset_of(Wrap<u64>, data)>([0u8; 8]) != 8i64 { return 36i64 }
    if f::<size_of::<Flag<true>>()>([0u8; 1]) != 1i64 { return 37i64 }
    if f::<size_of::<Chr<'A'>>()>([0u8; 2]) != 2i64 { return 38i64 }
    if f::<size_of::<En>()>([0u8; 24]) != 24i64 { return 39i64 }
    if f::<align_of::<En>()>([0u8; 8]) != 8i64 { return 40i64 }
    if f::<size_of::<Un>()>([0u8; 4]) != 4i64 { return 41i64 }
    if f::<align_of::<Un>()>([0u8; 4]) != 4i64 { return 42i64 }
    if f::<size_of::<NestE>()>([0u8; 32]) != 32i64 { return 43i64 }
    if f::<align_of::<NestE>()>([0u8; 8]) != 8i64 { return 44i64 }
    if f::<size_of::<Maybe<u64>>()>([0u8; 16]) != 16i64 { return 45i64 }
    if f::<align_of::<Maybe<u64>>()>([0u8; 8]) != 8i64 { return 46i64 }
    if f::<size_of::<Maybe<u8>>()>([0u8; 8]) != 8i64 { return 47i64 }
    if f::<size_of::<PairE<u32>>()>([0u8; 16]) != 16i64 { return 48i64 }
    if f::<size_of::<PairE<u8, u8>>()>([0u8; 8]) != 8i64 { return 49i64 }
    if f::<size_of::<ArrE<8>>()>([0u8; 12]) != 12i64 { return 50i64 }
    if f::<size_of::<Option<u64>>()>([0u8; 16]) != 16i64 { return 51i64 }
    if f::<align_of::<Option<u64>>()>([0u8; 8]) != 8i64 { return 52i64 }
    if f::<size_of::<Option<u8>>()>([0u8; 8]) != 8i64 { return 53i64 }
    if f::<size_of::<Result<u32, u64>>()>([0u8; 16]) != 16i64 { return 54i64 }
    if f::<align_of::<Result<u32, u64>>()>([0u8; 8]) != 8i64 { return 55i64 }
    if f::<size_of::<Option<En>>()>([0u8; 32]) != 32i64 { return 56i64 }
    if f::<size_of::<String>()>([0u8; 24]) != 24i64 { return 57i64 }
    if f::<align_of::<String>()>([0u8; 8]) != 8i64 { return 58i64 }
    if f::<size_of::<Vec<u8>>()>([0u8; 24]) != 24i64 { return 59i64 }
    if f::<size_of::<HashMap<i64, i64>>()>([0u8; 24]) != 24i64 { return 60i64 }
    if f::<size_of::<Heap>()>([0u8; 72]) != 72i64 { return 61i64 }
    if f::<align_of::<Heap>()>([0u8; 8]) != 8i64 { return 62i64 }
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
    let cases: [(&str, &str, &str, &str); 10] = [
        (
            "enum_repr_unsupported",
            "#[repr(C)] enum E { A, B(u64) }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<E>()>() }\n",
            "E-TYPE-MISMATCH",
            "`#[repr(...)]` enum",
        ),
        (
            "generic_enum_bare_needs_instance",
            "enum Maybe<T> { Nope, Yep(T) }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<Maybe>()>() }\n",
            "E-TYPE-MISMATCH",
            "需具体实例",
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
        (
            "repr_unsupported",
            "#[repr(C)] struct R { a: u8, b: u64 }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<R>()>() }\n",
            "E-TYPE-MISMATCH",
            "`#[repr(...)]` struct",
        ),
        (
            "generic_const_arg_type",
            "struct Buf<const N: usize> { a: [u8; N] }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<Buf<u8>>()>() }\n",
            "E-TYPE-MISMATCH",
            "需要编译期常量",
        ),
        (
            "generic_const_arg_kind",
            "struct Buf<const N: usize> { a: [u8; N] }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<Buf<true>>()>() }\n",
            "E-TYPE-MISMATCH",
            "类型不匹配",
        ),
        (
            "generic_bare_needs_instance",
            "struct Buf<const N: usize> { a: [u8; N] }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<size_of::<Buf>()>() }\n",
            "E-TYPE-MISMATCH",
            "需具体实例",
        ),
        (
            "generic_field_unknown",
            "struct G<T> { a: T }\nfn f<const N: usize>() i64 { return N as i64 }\nfn main() i64 { return f::<offset_of(G<u64>, b)>() }\n",
            "E-TYPE-MISMATCH",
            "泛型 struct `G` 没有字段 `b`",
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
