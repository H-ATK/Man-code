//! GL-04b：inherent 关联函数的显式方法 turbofish（`Type::method::<T>(..)`）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-assoc-turbofish-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-assoc-turbofish-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-assoc-turbofish-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_env(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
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

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

#[test]
fn assoc_fn_explicit_method_turbofish_run() {
    prepare("assoc_turbofish");
    let home = target_home("assoc_turbofish");
    let text = prog(
        &[r#"struct Pair<T, U> {
    a: T,
    b: U,
}
struct Leaf {
    v: i64,
}
impl Leaf {
    fn make<V>(v: V) Leaf {
        let _ = v
        return Leaf(0i64)
    }
    fn same<U>(x: U) U {
        return x
    }
    fn arr<const N: usize>(x: u8) [u8; N] {
        let _ = x
        return [0u8; N]
    }
}
impl<T, U> Pair<T, U> {
    fn make<const N: usize>(a: T, b: U) Pair<T, U> {
        let _ = N
        return Pair::<T, U>(a, b)
    }
    fn parr<const N: usize>(a: T) [u8; N] {
        let _ = a
        return [0u8; N]
    }
}
enum Flag {
    On,
    Off,
}
impl Flag {
    fn pick<V>(v: V) Flag {
        let _ = v
        return Flag::On
    }
    fn size<const N: usize>() [u8; N] {
        return [0u8; N]
    }
}"#],
        r#"    let a: Leaf = Leaf::make::<bool>(true)
    if a.v != 0i64 { return 1i64 }
    let b: i64 = Leaf::same::<i64>(7i64)
    if b != 7i64 { return 2i64 }
    let c: [u8; 4] = Leaf::arr::<4>(1u8)
    if c[0] != 0u8 { return 3i64 }
    let p: Pair<i64, u8> = Pair::<i64, u8>::make::<2>(1, 2)
    if p.a != 1i64 || p.b != 2u8 { return 4i64 }
    let q: Pair<i64, u8> = Pair::make::<3>(3, 4)
    if q.a != 3i64 || q.b != 4u8 { return 5i64 }
    let d: [u8; 5] = Pair::<i64, u8>::parr::<5>(9)
    if d[0] != 0u8 { return 6i64 }
    let f: Flag = Flag::pick::<char>('A')
    let on: i64 = match f { Flag::On => 1i64, Flag::Off => 0i64 }
    if on != 1i64 { return 7i64 }
    let g: [u8; 6] = Flag::size::<6>()
    if g[0] != 0u8 { return 8i64 }
    return 0i64"#,
    );
    let src = source("assoc_turbofish", "assoc_fn_turbofish.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "关联函数显式方法 turbofish 正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "make$bool",
        "same$i64",
        "arr$k4",
        "make$k2",
        "make$k3",
        "parr$k5",
        "pick$char",
        "size$k6",
    ] {
        assert!(
            mir.contains(inst),
            "MIR 应含显式方法 turbofish 实例 {inst}：\n{mir}"
        );
    }
}

#[test]
fn assoc_fn_explicit_method_turbofish_negative() {
    prepare("assoc_turbofish_neg");
    let home = target_home("assoc_turbofish_neg");
    let base = "struct Leaf { v: i64 }\nimpl Leaf {\n    fn same<U>(x: U) U {\n        return x\n    }\n    fn arr<const N: usize>(x: u8) [u8; N] {\n        let _ = x\n        return [0u8; N]\n    }\n}\n";
    let cases: &[(&str, &str)] = &[
        (
            "too_many.man",
            "let b: i64 = Leaf::same::<i64, bool>(7i64)\n    return 0i64",
        ),
        (
            "wrong_const.man",
            "let a: [u8; 4] = Leaf::arr::<bool>(1u8)\n    return 0i64",
        ),
        (
            "wrong_arg_type.man",
            "let b: bool = Leaf::same::<bool>(7i64)\n    return 0i64",
        ),
    ];
    for (name, body) in cases {
        let text = format!("{HDR}{base}fn main() i64 {{\n    {body}\n}}\n");
        let src = source("assoc_turbofish_neg", name, &text);
        let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(
            err.contains("E-TYPE-MISMATCH"),
            "[{name}] 应报 E-TYPE-MISMATCH：{err}"
        );
    }
}
