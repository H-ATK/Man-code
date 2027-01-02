//! GL-04b：泛型 trait / 泛型 impl 自身 const 形参与方法级泛型组合。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-trait-const-combo-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-trait-const-combo-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-trait-const-combo-home-{tag}"));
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
fn trait_const_params_with_method_level_generics_run() {
    prepare("combo");
    let home = target_home("combo");
    let text = prog(
        &[r#"trait Fixed<const N: usize = 2> {
    fn show<U>(&self, x: U) U
    fn mark<const M: usize>(&self) usize
}
struct Leaf {
    v: i64,
}
impl Fixed for Leaf {
    fn show<U>(&self, x: U) U {
        let _ = self
        return x
    }
    fn mark<const M: usize>(&self) usize {
        let _ = self
        return N + M
    }
}
struct Buf<const N: usize> {
    data: [u8; N],
}
impl<const N: usize> Buf<N> {
    fn get<const M: usize>(&self) usize {
        let _ = self
        return N + M
    }
}
trait Len {
    fn size<const M: usize>(&self) usize
}
impl<const N: usize> Len for Buf<N> {
    fn size<const M: usize>(&self) usize {
        let _ = self
        return N + M
    }
}
trait SliceSize<const K: usize> {
    fn total<const M: usize>(&self) usize
}
impl<const N: usize> SliceSize<N> for Buf<N> {
    fn total<const M: usize>(&self) usize {
        let _ = self
        return N + M
    }
}
trait Mix<T, const K: usize> {
    fn mix<const M: usize>(&self, x: T) T
}
struct CBoxed<T, const K: usize> {
    inner: T,
}
impl<T, const K: usize> Mix<T, K> for CBoxed<T, K> {
    fn mix<const M: usize>(&self, x: T) T {
        let _ = K
        let _ = M
        let _ = self
        return x
    }
}"#],
        r#"    let leaf: Leaf = Leaf(1i64)
    let a: i64 = leaf.show::<i64>(5i64)
    if a != 5i64 { return 1i64 }
    let b: usize = leaf.mark::<3>()
    if b != 5usize { return 2i64 }
    let buf: Buf<2> = Buf::<2>([1u8, 2u8])
    let c: usize = buf.get::<3>()
    if c != 5usize { return 3i64 }
    let d: usize = buf.size::<4>()
    if d != 6usize { return 4i64 }
    let e: usize = buf.total::<5>()
    if e != 7usize { return 5i64 }
    let boxed: CBoxed<i64, 2> = CBoxed(9i64)
    let f: i64 = boxed.mix::<3>(9i64)
    if f != 9i64 { return 6i64 }
    return 0i64"#,
    );
    let src = source("combo", "trait_method_const_combo.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "泛型 trait/impl const 形参与方法级泛型组合正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "show$i64", "mark$k3", "get$k3", "size$k4", "total$k5", "mix$k3",
    ] {
        assert!(mir.contains(inst), "MIR 应含方法级泛型实例 {inst}：\n{mir}");
    }
}
