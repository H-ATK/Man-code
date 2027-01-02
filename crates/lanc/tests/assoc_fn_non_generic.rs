//! GL-04b：非泛型 struct/enum 的 inherent 关联函数方法级泛型。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-assoc-nongeneric-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-assoc-nongeneric-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-assoc-nongeneric-home-{tag}"));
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
fn non_generic_type_assoc_fn_method_generics_run() {
    prepare("assoc_nongeneric");
    let home = target_home("assoc_nongeneric");
    let text = prog(
        &[r#"struct Boxed<T> {
    value: T,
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
    fn arr<const N: usize = 3>(x: u8) [u8; N] {
        let _ = x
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
}"#],
        r#"    let a: Leaf = Leaf::make(true)
    if a.v != 0i64 { return 1i64 }
    let b: bool = Leaf::same(true)
    if b != true { return 2i64 }
    let c: Leaf = Leaf::make(Boxed(5i64))
    if c.v != 0i64 { return 3i64 }
    let f: Flag = Flag::pick('A')
    let on: i64 = match f { Flag::On => 1i64, Flag::Off => 0i64 }
    if on != 1i64 { return 4i64 }
    let arr: [u8; 3] = Leaf::arr(1u8)
    if arr[0] != 0u8 { return 5i64 }
    return 0i64"#,
    );
    let src = source("assoc_nongeneric", "assoc_fn_non_generic.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "非泛型类型的方法级泛型关联函数正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in [
        "make$bool",
        "make$g$Boxed$i64",
        "same$bool",
        "pick$char",
        "arr$k3",
    ] {
        assert!(
            mir.contains(inst),
            "MIR 应含非泛型类型关联函数实例 {inst}：\n{mir}"
        );
    }
}
