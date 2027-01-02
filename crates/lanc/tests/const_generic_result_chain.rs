//! GL-04b：const 泛型函数/关联函数调用结果的链式类型推断。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-chain-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-const-chain-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-chain-home-{tag}"));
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
fn const_generic_call_results_chain_into_method_receivers() {
    prepare("const_chain");
    let home = target_home("const_chain");
    let text = prog(
        &[r#"struct Wrap<const N: usize> {
    data: [u8; N]
}
impl<const N: usize> Wrap<N> {
    fn len_of(&self) usize {
        let _ = self
        return N
    }
    fn same<U>(&self, x: U) U {
        let _ = self
        return x
    }
}
fn mk<const N: usize>() Wrap<N> {
    return Wrap::<N>([0u8; N])
}
struct Buf<const N: usize> {
    data: [u8; N]
}
impl<const N: usize> Buf<N> {
    fn make<U>(x: U) Buf<N> {
        let _ = x
        return Buf::<N>([0u8; N])
    }
    fn same<U>(&self, x: U) U {
        let _ = self
        return x
    }
}
enum Arr<const N: usize> {
    Data([u8; N])
}
impl<const N: usize> Arr<N> {
    fn same<U>(&self, x: U) U {
        let _ = self
        return x
    }
}"#],
        r#"    let x: usize = mk::<3>().len_of()
    if x != 3usize { return 1i64 }
    let y: bool = mk::<2>().same::<bool>(true)
    if y != true { return 2i64 }
    let a: i64 = Buf::<2>::make::<bool>(true).same::<i64>(7i64)
    if a != 7i64 { return 3i64 }
    let b: i64 = Buf::<2>::make(true).same::<i64>(8i64)
    if b != 8i64 { return 4i64 }
    let c: bool = Buf::<2>::make::<bool>(false).same(false)
    if c != false { return 5i64 }
    let d: bool = Arr::<3>::Data([1u8, 2u8, 3u8]).same::<bool>(true)
    if d != true { return 6i64 }
    return 0i64"#,
    );
    let src = source("const_chain", "const_generic_result_chain.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "const 泛型调用结果链式推断正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["len_of", "same$bool", "same$i64", "assoc_Buf$k2_make$bool"] {
        assert!(
            mir.contains(inst),
            "MIR 应含 const 泛型链式接收者实例 {inst}：\n{mir}"
        );
    }
}

#[test]
fn const_generic_call_result_chain_negative() {
    prepare("const_chain_neg");
    let home = target_home("const_chain_neg");
    let text = prog(
        &[r#"struct Wrap<const N: usize> {
    data: [u8; N]
}
impl<const N: usize> Wrap<N> {
    fn same<U>(&self, x: U) U {
        let _ = self
        return x
    }
}
fn mk<const N: usize>() Wrap<N> {
    return Wrap::<N>([0u8; N])
}"#],
        r#"    let y: i64 = mk::<2>().same::<i64>(true)
    return 0i64"#,
    );
    let src = source("const_chain_neg", "const_chain_neg.man", &text);
    let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(1),
        "链式接收者推断后实参类型错误应被拒绝：{out}{err}"
    );
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应报 E-TYPE-MISMATCH：{err}"
    );
}
