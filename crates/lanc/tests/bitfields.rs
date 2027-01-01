//! OQ-U-05 位域（GL-11a）：S2 切片——存储单元布局 + 常量宽度求值 + 显式未实现边界。
//!
//! S2 已落：`field: u8 : N` 的宽度常量求值（顶层 const/算术）与范围校验；l-types 布局
//! （同基类型连续 LSB 打包/剩余位不足开新单元/普通字段分隔/对齐/packed）；`size_of`/`align_of`
//! 反映布局；`offset_of` 对位域显式拒绝。
//!
//! **读写/构造/方法语义在 S3/S4**：S2 暂以显式 `E-UNSUPPORTED` 拒绝（绝不静默当普通字段）。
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

/// S2 正例：同基类型连续位域 LSB 打包 + 换基类型/普通字段开新单元 + 对齐/尾部补齐；
/// 宽度可来自顶层 const / 算术常量表达式；`size_of`/`align_of` 自动反映布局。
#[test]
fn bitfield_layout_packs_units_and_const_widths_evaluate() {
    prepare("layout");
    let home = target_home("layout");
    let text = prog(
        &[r#"const W: u8 = 3
const NB: usize = 5

struct Flags {
    a: u8 : 3,
    b: u8 : 5,
    c: u16 : 4,
    d: u16 : 12,
}

struct ConstWidths {
    x: u8 : W,
    y: u8 : NB,
    z: u8 : 1 + 1,
}

struct Mixed {
    head: u8 : 5,
    tag: u8,
    tail: u8 : 5,
}

struct Wide {
    lo: u32 : 20,
    hi: u32 : 20,
}"#],
        r#"    if size_of::<Flags>() != 4usize { return 1i64 }
    if align_of::<Flags>() != 2usize { return 2i64 }
    if size_of::<ConstWidths>() != 2usize { return 3i64 }
    if align_of::<ConstWidths>() != 1usize { return 4i64 }
    if size_of::<Mixed>() != 3usize { return 5i64 }
    if size_of::<Wide>() != 8usize { return 6i64 }
    if align_of::<Wide>() != 4usize { return 7i64 }
    return 0i64"#,
    );
    let src = source("layout", "bitfield_layout.man", &text);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "S2 布局程序应通过 --check：{err}");
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "布局 size_of/align_of 断言应全过：{err}");
}

/// S1 负例（保留）：基类型必须是无符号整数（i64/f64/bool/usize 等拒绝）。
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

/// S1/S2 负例：字面量位宽 0/超宽/负值拒绝；边界合法宽度编译通过。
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

    // 边界合法宽度（u8:8 / u16:16 / u64:64 / u16:1）→ S2 起布局可用、编译通过
    for (tag, field) in [
        ("u8_8", "    f: u8 : 8,"),
        ("u16_16", "    f: u16 : 16,"),
        ("u64_64", "    f: u64 : 64,"),
        ("u16_1", "    f: u16 : 1,"),
    ] {
        let text = prog(&[&format!("struct W {{\n{}\n}}", field)], "    return 0i64");
        let src = source("width", &format!("bitfield_width_ok_{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(0), "[{tag}] 合法边界宽度应通过 S2 检查：{err}");
    }
}

/// S2 负例：位宽常量表达式（顶层 const / 算术）结果越界或引用未定义名字 → 明确诊断。
#[test]
fn bitfield_width_const_expr_is_validated() {
    prepare("widthconst");
    let home = target_home("widthconst");
    let too_wide = prog(
        &[r#"const BAD: usize = 9
struct Bad {
    f: u8 : BAD,
}"#],
        "    return 0i64",
    );
    let src = source("widthconst", "width_const_over.man", &too_wide);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "const 求值越界应被拒：{err}");
    assert!(
        err.contains("位域") && err.contains("宽度") && err.contains("1..=8"),
        "诊断应说明位宽范围：{err}"
    );

    let unknown = prog(
        &[r#"struct Bad {
    f: u8 : NOT_A_CONST,
}"#],
        "    return 0i64",
    );
    let src = source("widthconst", "width_const_unknown.man", &unknown);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "未知常量名应被拒：{err}");
    assert!(
        err.contains("找不到名字") && err.contains("NOT_A_CONST"),
        "诊断应点名未定义名字：{err}"
    );
}

/// S2 负例：`offset_of` 对位域显式拒绝（位域没有独立字节偏移）；普通字段仍可 `offset_of`。
#[test]
fn bitfield_offset_of_is_rejected() {
    prepare("off");
    let home = target_home("off");
    let text = prog(
        &[r#"struct Reg {
    flags: u8 : 3,
    mode: u8 : 5,
    count: u32,
}"#],
        r#"    let o: usize = offset_of(Reg, flags)
    return 0i64"#,
    );
    let src = source("off", "bitfield_offset_of.man", &text);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "offset_of 位域应被拒：{err}");
    assert!(
        err.contains("位域") && err.contains("offset_of") && err.contains("没有独立"),
        "诊断应说明位域没有独立偏移：{err}"
    );

    let ok = prog(
        &[r#"struct Reg {
    flags: u8 : 3,
    mode: u8 : 5,
    count: u32,
}"#],
        r#"    let o: usize = offset_of(Reg, count)
    if o != 4usize { return 1i64 }
    return 0i64"#,
    );
    let src = source("off", "bitfield_offset_of_plain.man", &ok);
    let (c, _, err) = run_env(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "普通字段 offset_of 应正常（单元后对齐）：{err}");
}

/// S2 边界：读写/构造语义在 S3/S4 才落；当前显式 `E-UNSUPPORTED`（绝不静默当普通字段）。
#[test]
fn bitfield_semantic_use_explicitly_unsupported_in_s2() {
    prepare("sem");
    let home = target_home("sem");
    let read = prog(
        &[r#"struct Flags {
    a: u8 : 3,
    b: u8 : 5,
}"#],
        r#"    let f: Flags = Flags(1u8, 2u8)
    let x: u8 = f.a
    return 0i64"#,
    );
    let src = source("sem", "bitfield_read.man", &read);
    let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "S2 读写仍应显式失败：{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("位域") && err.contains("S3/S4"),
        "应报 S3/S4 语义切片未实现：{err}"
    );
    assert!(
        err.contains("构造语义尚未实现") || err.contains("读写语义尚未实现"),
        "诊断应点名未实现点：{err}"
    );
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
