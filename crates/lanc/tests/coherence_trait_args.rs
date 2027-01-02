//! GL-04b：coherence 同时比较 trait 泛型实参（含默认/const 实参），避免同 trait 不同实参误报重叠。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-coherence-args-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-coherence-args-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-coherence-args-home-{tag}"));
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
fn coherence_trait_args_distinct_impls_run() {
    prepare("coherence_ok");
    let home = target_home("coherence_ok");
    let text = prog(
        &[r#"trait Show<T> {
    fn show(&self) T
}
trait Pick<const N: usize> {
    fn pick(&self) usize
}
struct Wrap<T> {
    v: T,
}
impl<T> Show<i64> for Wrap<T> {
    fn show(&self) i64 {
        let _ = self
        return 11i64
    }
}
impl<T> Show<u8> for Wrap<T> {
    fn show(&self) u8 {
        let _ = self
        return 22u8
    }
}
impl<T> Pick<2> for Wrap<T> {
    fn pick(&self) usize {
        let _ = self
        return 2usize
    }
}
impl<T> Pick<3> for Wrap<T> {
    fn pick(&self) usize {
        let _ = self
        return 3usize
    }
}
struct Leaf {
    v: i64,
}
impl Show<i64> for Leaf {
    fn show(&self) i64 {
        return self.v
    }
}
impl Show<u8> for Leaf {
    fn show(&self) u8 {
        return 44u8
    }
}
trait Mix<T, const K: usize = 2> {
    fn mixv(&self) i64
}
struct MixWrap<T> {
    v: T,
}
impl<T> Mix<i64> for MixWrap<T> {
    fn mixv(&self) i64 {
        let _ = self
        return 1i64
    }
}
impl<T> Mix<i64, 3> for MixWrap<T> {
    fn mixv(&self) i64 {
        let _ = self
        return 2i64
    }
}"#],
        r#"    let w: Wrap<i64> = Wrap(1i64)
    let a: i64 = w.show()
    if a != 11i64 { return 1i64 }
    let leaf: Leaf = Leaf(33i64)
    let b: i64 = leaf.show()
    if b != 33i64 { return 2i64 }
    return 0i64"#,
    );
    let src = source("coherence_ok", "coherence_ok.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "同 trait 不同泛型实参的 impl 应共存并通过：{out}{err}"
    );
}

#[test]
fn coherence_trait_args_overlap_negative() {
    prepare("coherence_neg");
    let home = target_home("coherence_neg");
    let cases: &[(&str, &str)] = &[
        (
            "explicit_vs_generic.man",
            r#"trait Show<T> {
    fn show(&self) T
}
struct Wrap<T> {
    v: T,
}
impl<T> Show<i64> for Wrap<T> {
    fn show(&self) i64 { return 1i64 }
}
impl Show<i64> for Wrap<i64> {
    fn show(&self) i64 { return 2i64 }
}"#,
        ),
        (
            "argvar_vs_concrete.man",
            r#"trait Show<T> {
    fn show(&self) T
}
struct Wrap<T> {
    v: T,
}
impl<T> Show<T> for Wrap<T> {
    fn show(&self) T { return self.v }
}
impl<T> Show<i64> for Wrap<T> {
    fn show(&self) i64 { return 1i64 }
}"#,
        ),
        (
            "default_vs_explicit.man",
            r#"trait Show<T = i64> {
    fn show(&self) T
}
struct Wrap<T> {
    v: T,
}
impl<T> Show for Wrap<T> {
    fn show(&self) i64 { return 1i64 }
}
impl<T> Show<i64> for Wrap<T> {
    fn show(&self) i64 { return 2i64 }
}"#,
        ),
        (
            "const_var_vs_literal.man",
            r#"trait Pick<const N: usize> {
    fn pick(&self) usize
}
struct Wrap<T> {
    v: T,
}
impl<T, const N: usize> Pick<N> for Wrap<T> {
    fn pick(&self) usize { return N }
}
impl<T> Pick<2> for Wrap<T> {
    fn pick(&self) usize { return 2usize }
}"#,
        ),
        (
            "const_default_vs_explicit.man",
            r#"trait Mix<T, const K: usize = 2> {
    fn mixv(&self) i64
}
struct MixWrap<T> {
    v: T,
}
impl<T> Mix<i64> for MixWrap<T> {
    fn mixv(&self) i64 { return 1i64 }
}
impl<T> Mix<i64, 2> for MixWrap<T> {
    fn mixv(&self) i64 { return 2i64 }
}"#,
        ),
    ];
    for (name, decls) in cases {
        let text = format!("{HDR}{decls}\nfn main() i64 {{\n    return 0i64\n}}\n");
        let src = source("coherence_neg", name, &text);
        let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报 coherence 冲突：{out}{err}");
        assert!(
            err.contains("E-RESOLVE-DUPLICATE") && err.contains("coherence"),
            "[{name}] 应报 E-RESOLVE-DUPLICATE coherence：{err}"
        );
    }
}
