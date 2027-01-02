//! GL-04b：泛型枚举的 inherent 关联函数（显式泛型实参 + 返回/构造本枚举实例）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-enum-assoc-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-enum-assoc-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-enum-assoc-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

#[test]
fn generic_enum_assoc_fns_run() {
    prepare("enum_assoc");
    let home = target_home("enum_assoc");
    let text = format!(
        "#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\nenum Maybe<T> {{\n    Some(T),\n    None,\n}}\nimpl<T> Maybe<T> {{\n    fn none() Maybe<T> {{\n        return Maybe::<T>::None\n    }}\n    fn wrap(x: T) Maybe<T> {{\n        return Maybe::<T>::Some(x)\n    }}\n}}\nfn main() i64 {{\n    let a: Maybe<i64> = Maybe::<i64>::none()\n    let b: Maybe<i64> = Maybe::<i64>::wrap(5i64)\n    let v: i64 = match b {{ Maybe::Some(x) => x, Maybe::None => 0i64 }}\n    if v != 5i64 {{ return 1i64 }}\n    let n: i64 = match a {{ Maybe::Some(x) => x, Maybe::None => 0i64 }}\n    if n != 0i64 {{ return 2i64 }}\n    return 0i64\n}}\n"
    );
    let src = source("enum_assoc", "generic_enum_assoc.man", &text);
    let out = Command::new(lanc())
        .args(["--run", src.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .output()
        .expect("跑 lanc");
    assert_eq!(
        out.status.code(),
        Some(0),
        "泛型枚举关联函数正例应 exit 0：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let mir = Command::new(lanc())
        .args(["--emit-mir", src.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .output()
        .expect("跑 lanc");
    assert_eq!(
        mir.status.code(),
        Some(0),
        "--emit-mir 应成功：{}",
        String::from_utf8_lossy(&mir.stderr)
    );
    let text = String::from_utf8_lossy(&mir.stdout).to_string();
    assert!(text.contains("Maybe$i64"), "MIR 应含 Maybe$i64：\n{text}");
}
