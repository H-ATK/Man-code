//! GL-04b：trait 方法级 const 形参（显式方法 turbofish / const 默认值）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-trait-method-const-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-trait-method-const-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-trait-method-const-home-{tag}"));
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
fn trait_method_const_params_run() {
    prepare("trait_method_const");
    let home = target_home("trait_method_const");
    let text = prog(
        &[r#"trait Show {
    fn count<const N: usize>(&self) i64
    fn first<const N: usize>(&self, x: [u8; N]) u8
    fn tag<const N: usize = 2>(&self) i64
}
struct Leaf {
    v: i64,
}
impl Show for Leaf {
    fn count<const N: usize>(&self) i64 {
        return N as i64 + self.v
    }
    fn first<const N: usize>(&self, x: [u8; N]) u8 {
        return x[0]
    }
    fn tag<const N: usize = 2>(&self) i64 {
        return N as i64
    }
}"#],
        r#"    let leaf: Leaf = Leaf(1i64)
    let a: i64 = leaf.count::<4>()
    if a != 5i64 { return 1i64 }
    let arr: [u8; 3] = [7u8, 8u8, 9u8]
    let b: u8 = leaf.first::<3>(arr)
    if b != 7u8 { return 2i64 }
    let c: i64 = leaf.tag()
    if c != 2i64 { return 3i64 }
    return 0i64"#,
    );
    let src = source("trait_method_const", "trait_method_const.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "trait 方法级 const 形参正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["count$k4", "first$k3", "tag$k2"] {
        assert!(
            mir.contains(inst),
            "MIR 应含 trait 方法 const 实例 {inst}：\n{mir}"
        );
    }
}

#[test]
fn trait_method_const_params_negative() {
    prepare("trait_method_const_neg");
    let home = target_home("trait_method_const_neg");
    let cases: &[(&str, &str, &str)] = &[
        (
            "missing",
            "trait Show { fn count<const N: usize>(&self) i64 }\nstruct Leaf { v: i64 }\nimpl Show for Leaf {\n    fn count<const N: usize>(&self) i64 { return N as i64 }\n}\nfn main() i64 {\n    let leaf: Leaf = Leaf(1i64)\n    let a: i64 = leaf.count()\n    return a\n}\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "wrong_const_kind",
            "trait Show { fn count<const N: usize>(&self) i64 }\nstruct Leaf { v: i64 }\nimpl Show for Leaf {\n    fn count<const N: usize>(&self) i64 { return N as i64 }\n}\nfn main() i64 {\n    let leaf: Leaf = Leaf(1i64)\n    let a: i64 = leaf.count::<true>()\n    return a\n}\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "trait_level_const",
            "trait Fixed<const N: usize = 2> { fn show<U>(&self, x: U) U }\nstruct Leaf { v: i64 }\nfn main() i64 { return 0i64 }\n",
            "E-UNSUPPORTED",
        ),
    ];
    for (name, text, code) in cases {
        let src = source("trait_method_const_neg", name, text);
        let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应报 {code}：{err}");
    }
}
