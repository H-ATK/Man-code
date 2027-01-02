//! GL-04b：裸泛型枚举变体模式由 scrutinee 具体类型反推泛型实参。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-generic-pat-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-generic-pat-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-generic-pat-home-{tag}"));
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
fn bare_generic_enum_patterns_infer_from_scrutinee() {
    prepare("pat_infer");
    let home = target_home("pat_infer");
    let text = prog(
        &[r#"enum Arr<const N: usize> {
    Data([u8; N]),
    Empty,
}
enum Maybe<T> {
    Some(T),
    None,
}
fn wrap_maybe(x: i64) Maybe<i64> {
    return Maybe::Some(x)
}
fn make_arr() Arr<3> {
    return Arr::<3>::Data([1u8, 2u8, 3u8])
}"#],
        r#"    let a: Arr<3> = Arr::<3>::Data([1u8, 2u8, 3u8])
    let v: i64 = match a { Arr::Data(d) => 1i64, Arr::Empty => 0i64 }
    if v != 1i64 { return 1i64 }
    let m: Maybe<i64> = Maybe::Some(9i64)
    let w: i64 = match m { Maybe::Some(x) => x, Maybe::None => 0i64 }
    if w != 9i64 { return 2i64 }
    let a2: Arr<3> = Arr::<3>::Data([0u8; 3])
    if let Arr::Data(d) = a2 {
        if d[0] != 0u8 { return 3i64 }
    } else {
        return 4i64
    }
    let m2: Maybe<i64> = Maybe::Some(5i64)
    if let Maybe::Some(x) = m2 {
        if x != 5i64 { return 5i64 }
    } else {
        return 6i64
    }
    let a3: Arr<3> = Arr::<3>::Data([0u8; 3])
    let Arr::Data(d) = a3 else { return 7i64 }
    let _ = d
    let m3: Maybe<i64> = wrap_maybe(11i64)
    let z: i64 = match m3 { Maybe::Some(x) => x, Maybe::None => 0i64 }
    if z != 11i64 { return 8i64 }
    let a4: Arr<3> = make_arr()
    let z2: i64 = match a4 { Arr::Data(d) => 1i64, Arr::Empty => 0i64 }
    if z2 != 1i64 { return 9i64 }
    return 0i64"#,
    );
    let src = source("pat_infer", "generic_enum_pattern_infer.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "裸泛型枚举模式按 scrutinee 推断正例应 exit 0：{out}{err}"
    );
    let (c, mir, err) = run_env(&home, &["--emit-mir", sp]);
    assert_eq!(c, Some(0), "--emit-mir 应成功：{err}");
    for inst in ["Arr$k3", "Maybe$i64"] {
        assert!(
            mir.contains(inst),
            "MIR 应含推断后的枚举实例 {inst}：\n{mir}"
        );
    }
}

#[test]
fn bare_generic_enum_pattern_wrong_instance_negative() {
    prepare("pat_infer_neg");
    let home = target_home("pat_infer_neg");
    let text = prog(
        &[r#"enum Arr<const N: usize> {
    Data([u8; N]),
    Empty,
}"#],
        r#"    let a: Arr<3> = Arr::<3>::Data([0u8; 3])
    let v: i64 = match a { Arr::<2>::Data(d) => 1i64, Arr::Empty => 0i64 }
    return 0i64"#,
    );
    let src = source("pat_infer_neg", "pat_neg.man", &text);
    let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "显式错实例模式应被拒绝：{out}{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应报 E-TYPE-MISMATCH：{err}"
    );
}

#[test]
fn bare_generic_enum_patterns_infer_in_while_let() {
    prepare("pat_while");
    let home = target_home("pat_while");
    let text = prog(
        &[r#"enum Maybe<T> {
    Some(T),
    None,
}
enum Arr<const N: usize> {
    Data([u8; N]),
    Empty,
}"#],
        r#"    let mut cur: Maybe<i64> = Maybe::Some(3i64)
    let mut sum: i64 = 0i64
    while let Maybe::Some(x) = cur {
        sum = sum + x
        cur = Maybe::None
    }
    if sum != 3i64 { return 1i64 }
    let mut cur2: Arr<2> = Arr::<2>::Data([1u8, 2u8])
    let mut ok: i64 = 0i64
    while let Arr::Data(d) = cur2 {
        let _ = d
        ok = 1i64
        cur2 = Arr::Empty
    }
    if ok != 1i64 { return 2i64 }
    return 0i64"#,
    );
    let src = source("pat_while", "pat_while.man", &text);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(
        c,
        Some(0),
        "while let 裸泛型枚举模式按 scrutinee 推断应 exit 0：{out}{err}"
    );
}
