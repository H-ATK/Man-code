//! OQ-U-05 位域（GL-11a）：S1 切片——语法 `field: u8 : N` + 基类型/位宽校验。
//!
//! **语义（布局/同基类型连续打包/LSB 掩码读写/禁取址借用/MMIO 边界）尚未实现**：
//! 解析通过后 `--check` 必须显式报 `E-UNSUPPORTED`（不静默把位域当普通字段）。正负例见下。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-bitfields-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-bitfields-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-bitfields-home-{tag}"));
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

/// S1 正例：合法位域语法被解析（不是 E-PARSE），语义未实现 → 明确 `E-UNSUPPORTED`（不静默当普通字段）。
#[test]
fn bitfield_syntax_parses_and_semantics_explicitly_unsupported() {
    prepare("syntax");
    let home = target_home("syntax");
    let text = prog(
        &[r#"struct Packet {
    flags: u8 : 3,
    mode: u8 : 5,
    payload: i64,
}"#],
        r#"    return 0i64"#,
    );
    let src = source("syntax", "bitfield_syntax.man", &text);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "语义未实现应失败（E-UNSUPPORTED）：{err}");
    assert!(
        !err.contains("E-PARSE"),
        "位域语法应被解析，不应是语法错：{err}"
    );
    assert!(
        err.contains("E-UNSUPPORTED"),
        "应明确报 E-UNSUPPORTED：{err}"
    );
    assert!(err.contains("位域字段"), "诊断应点名位域字段：{err}");
    assert!(err.contains("语义尚未实现"), "应说明语义切片未实现：{err}");
}

/// S1 负例：基类型必须是无符号整数（i64/f64/bool/引用等拒绝）。
#[test]
fn bitfield_base_type_must_be_unsigned_int() {
    prepare("base");
    let home = target_home("base");
    let cases: &[(&str, &str)] = &[
        ("signed", "    flags: i64 : 3,"),
        ("float", "    flags: f64 : 3,"),
        ("bool", "    flags: bool : 1,"),
        ("usize", "    flags: usize : 3,"),
    ];
    for (tag, field) in cases {
        let text = prog(
            &[&format!("struct Bad {{\n{}\n}}", field)],
            "    return 0i64",
        );
        let src = source("base", &format!("bitfield_base_{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应被拒：{err}");
        assert!(
            err.contains("基类型必须是无符号整数"),
            "[{tag}] 诊断应说明基类型限制：{err}"
        );
        assert!(
            !err.contains("E-PARSE"),
            "[{tag}] 应为语义校验而非语法错：{err}"
        );
    }
}

/// S1 负例：位宽必须 1..=基类型位数（0、超宽、负值拒绝）。
#[test]
fn bitfield_width_range_is_checked() {
    prepare("width");
    let home = target_home("width");
    let cases: &[(&str, &str)] = &[
        ("zero", "    f: u8 : 0,"),
        ("nine", "    f: u8 : 9,"),
        ("neg", "    f: u8 : -1,"),
        ("u16_over", "    f: u16 : 17,"),
    ];
    for (tag, field) in cases {
        let text = prog(&[&format!("struct W {{\n{}\n}}", field)], "    return 0i64");
        let src = source("width", &format!("bitfield_width_{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应被拒：{err}");
        assert!(
            err.contains("位域") && (err.contains("宽度") || err.contains("位宽")),
            "[{tag}] 诊断应说明位宽问题：{err}"
        );
    }

    // 边界合法宽度（u8:8 / u16:16 / u64:64 / u16:1）→ 仅语义未实现（E-UNSUPPORTED），无位宽诊断
    for (tag, field) in [
        ("u8_8", "    f: u8 : 8,"),
        ("u16_16", "    f: u16 : 16,"),
        ("u64_64", "    f: u64 : 64,"),
        ("u16_1", "    f: u16 : 1,"),
    ] {
        let text = prog(&[&format!("struct W {{\n{}\n}}", field)], "    return 0i64");
        let src = source("width", &format!("bitfield_width_ok_{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 语义未实现仍应失败：{err}");
        assert!(
            err.contains("位域字段") && err.contains("语义尚未实现"),
            "[{tag}] 应为语义未实现提示：{err}"
        );
        assert!(
            !err.contains("宽度") && !err.contains("位宽"),
            "[{tag}] 合法边界宽度不应报位宽错误：{err}"
        );
    }
}

/// 回归：普通 struct（无位域）不受影响。
#[test]
fn plain_struct_still_compiles() {
    prepare("plain");
    let home = target_home("plain");
    let text = prog(
        &[r#"struct P {
    a: i64,
    b: u8,
}"#],
        r#"    let p: P = P(7i64, 1u8)
    if p.a != 7i64 { return 1i64 }
    return 0i64"#,
    );
    let src = source("plain", "plain_struct.man", &text);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "普通 struct 应仍可运行：{err}");
}
