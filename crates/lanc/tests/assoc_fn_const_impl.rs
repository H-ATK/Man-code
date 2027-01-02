//! GL-04b：带 const 形参的泛型 impl 上的 inherent 关联函数（方法级泛型组合）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-assoc-const-impl-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-assoc-const-impl-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-assoc-const-impl-home-{tag}"));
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
fn assoc_fn_on_const_generic_impl_with_method_generics_run() {
    prepare("assoc_const_impl");
    let home = target_home("assoc_const_impl");
    let text = prog(
        &[r#"struct Buf<const N: usize> {
    data: [u8; N]
}
impl<const N: usize> Buf<N> {
    fn make<U>(x: U) Buf<N> {
        let _ = x
        return Buf::<N>([0u8; N])
    }
    fn combine<const M: usize>(x: u8) usize {
        let _ = x
        return N + M
    }
    fn same<U>(x: U) U {
        return x
    }
}
enum Arr<const N: usize> {
    Data([u8; N])
}
impl<const N: usize> Arr<N> {
    fn zero<U>(x: U) Arr<N> {
        let _ = x
        return Arr::<N>::Data([0u8; N])
    }
}"#],
        r#"    let b: Buf<2> = Buf::<2>::make::<bool>(true)
    if b.data[0] != 0u8 { return 1i64 }
    let c: usize = Buf::<2>::combine::<3>(1u8)
    if c != 5usize { return 2i64 }
    let s: bool = Buf::<2>::same::<bool>(true)
    if s != true { return 3i64 }
    let a: Arr<3> = Arr::<3>::zero::<u8>(1u8)
    let v: i64 = match a { Arr::<3>::Data(d) => 1i64 }
    if v != 1i64 { return 4i64 }
    return 0i64"#,
    );
    let src = source("assoc_const_impl", "assoc_fn_const_impl.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "泛型 const impl 关联函数方法级泛型正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["make$bool", "combine$k3", "same$bool", "zero$u8"] {
        assert!(
            mir.contains(inst),
            "MIR 应含泛型 const impl 关联函数实例 {inst}：\n{mir}"
        );
    }
}

#[test]
fn assoc_fn_on_const_generic_impl_missing_const_args_negative() {
    prepare("assoc_const_impl_neg");
    let home = target_home("assoc_const_impl_neg");
    let base = "struct Buf<const N: usize> { data: [u8; N] }\nimpl<const N: usize> Buf<N> {\n    fn make<U>(x: U) Buf<N> {\n        let _ = x\n        return Buf::<N>([0u8; N])\n    }\n    fn combine<const M: usize>(x: u8) usize {\n        let _ = x\n        return N + M\n    }\n}\n";
    let cases: &[(&str, &str, &str)] = &[
        (
            "bare_impl_args.man",
            "let b: Buf<2> = Buf::make(true)\n    return 0i64",
            "E-TYPE-MISMATCH",
        ),
        (
            "wrong_impl_const.man",
            "let b: Buf<2> = Buf::<true>::make::<bool>(true)\n    return 0i64",
            "E-TYPE-MISMATCH",
        ),
    ];
    for (name, body, code) in cases {
        let text = format!("{HDR}{base}fn main() i64 {{\n    {body}\n}}\n");
        let src = source("assoc_const_impl_neg", name, &text);
        let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应报 {code}：{err}");
    }
    // 方法级 const 形参无默认值时省略实参必须 fail-closed（不能静默生成错实例）。
    let src = source(
        "assoc_const_impl_neg",
        "missing_method_const.man",
        &format!(
            "{HDR}{base}fn main() i64 {{\n    let c: usize = Buf::<2>::combine(1u8)\n    return 0i64\n}}\n"
        ),
    );
    let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "缺少方法 const 实参应被拒绝：{out}{err}");
    assert!(err.contains("combine"), "诊断应指向 combine：{err}");
}
