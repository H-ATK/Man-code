//! GL-04b：方法级 const 形参的返回类型推断（链式接收者）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-method-const-result-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-method-const-result-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-method-const-result-home-{tag}"));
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
fn method_const_result_inference_chains_run() {
    prepare("method_const_result");
    let home = target_home("method_const_result");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
}
impl<T> Boxed<T> {
    fn same<U>(&self, y: U) U {
        return y
    }
}
struct Leaf {
    v: i64,
}
impl Leaf {
    fn wrap<const N: usize = 3>(&self) Boxed<[u8; N]> {
        return Boxed::<[u8; N]>([0u8; N])
    }
    fn buf<const N: usize = 4>(&self) [u8; N] {
        return [0u8; N]
    }
}"#],
        r#"    let leaf: Leaf = Leaf(1i64)
    let x: i64 = leaf.wrap().same(9i64)
    if x != 9i64 { return 1i64 }
    let y: i64 = leaf.wrap::<2>().same(8i64)
    if y != 8i64 { return 2i64 }
    let b: u8 = leaf.buf()[0]
    if b != 0u8 { return 3i64 }
    return 0i64"#,
    );
    let src = source("method_const_result", "method_const_result.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "方法级 const 结果链式推断正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["wrap$k3", "wrap$k2", "buf$k4"] {
        assert!(
            mir.contains(inst),
            "MIR 应含 const 方法实例 {inst}：\n{mir}"
        );
    }
}
