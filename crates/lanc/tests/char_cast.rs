//! GL-04f（GAP-33 F4 / OQ-13-07）：`整数 as char`——合法 Unicode 标量值转换。
//!
//! 语义（2027-01-01）：
//! - 整数（任意宽度/符号）→ `char` 允许；`char`/`bool`/浮点/聚合 → `char` 仍 `E-CAST-INVALID`；
//! - 运行期校验：源码值须在 `0..=0x10FFFF` 且不在代理区 `0xD800..=0xDFFF`，否则 **panic**
//!   （与 `f as iN` 的失败语义一致；本测试用 panic handler `exit(7)` 观测）；
//! - 窄类型按范围省去不可能触发的检查：`u8`/`u16` 恒合法、`i8`/`i16` 只需非负；
//! - 常量上下文（`const`/`static`/`const fn`）在编译期校验，非法标量值报 `E-UNSUPPORTED`；
//! - 合法值边界：`0`、`0xD7FF`、`0xE000`、`0x10FFFF`（含 1..4 字节 UTF-8）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-charcast-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-charcast-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

/// 非法 `as char` 触发 panic 时调 `exit(7)`，避免默认 panic handler 无限循环。
const HDR: &str =
    "#[panic_handler]\nfn on_panic() ! { exit(7i32) loop { } }\nextern \"C\" fn exit(code: i32)\n";

fn run(tag: &str, body: &str) -> (Option<i32>, String, String) {
    run_args(tag, body, &[])
}

/// 带优化级别（`-O0`/`-O2`）运行，验证守卫不随优化级别消失。
fn run_opt(tag: &str, body: &str, opt: &str) -> (Option<i32>, String, String) {
    run_args(tag, body, &[opt])
}

fn run_args(tag: &str, body: &str, extra: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let mut args: Vec<&str> = extra.to_vec();
    args.push("--run");
    args.push(p.to_str().expect("utf8"));
    let out = Command::new(lanc())
        .args(&args)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --run");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn check(tag: &str, body: &str) -> (Option<i32>, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 合法整数→char：各宽度/符号、边界值（0、D7FF、E000、10FFFF、1F600）、`@` 输出与 `as u32` 回读。
#[test]
fn int_to_char_valid_scalars_all_widths() {
    let body = r#"
fn main() i64 {
    let a = 65i8 as char
    let b = 0x4E2Di16 as char
    let c = 0x1F600i32 as char
    let d = 0x10FFFFi64 as char
    let e = 0xE9u8 as char
    let f = 0xD7FFu16 as char
    let g = 0x10000u32 as char
    let h = 0x42u64 as char
    let i = 0x43usize as char
    let j = 0x44isize as char
    let k = 0i32 as char
    let l = 0xE000u32 as char
    print("A中😀 @{a}\n")
    print("@{a as u32} @{b as u32} @{c as u32} @{d as u32} @{e as u32} @{f as u32} @{g as u32} @{h as u32} @{i as u32} @{j as u32} @{k as u32} @{l as u32}\n")
    return 0i64
}
"#;
    let (c, out, err) = run("valid", body);
    assert_eq!(c, Some(0), "合法整数 as char 应运行成功：{out}{err}");
    assert!(out.contains("A中😀"), "char 的 @ 输出不对：{out:?}");
    assert!(
        out.contains("65 20013 128512 1114111 233 55295 65536 66 67 68 0 57344"),
        "各宽度/边界值回读不对：{out:?}"
    );
    let (c2, out2, err2) = run_opt("valid_o2", body, "-O2");
    assert_eq!(c2, Some(0), "-O2 合法整数 as char 应成功：{out2}{err2}");
    assert!(
        out2.contains("A中😀") && out2.contains("65 20013 128512 1114111"),
        "-O2 输出不对：{out2:?}"
    );
}

/// 非法标量值在运行期 panic（exit 7）：负值、代理区、越界；`i8`/`i16`/`i32`/`i64`/`u32`/`u64` 覆盖。
#[test]
fn invalid_int_to_char_panics_at_runtime() {
    let cases = [
        "(-1i32) as char",
        "(-1i8) as char",
        "(-1i16) as char",
        "(-1i64) as char",
        "0xD800u32 as char",
        "0xDFFFi64 as char",
        "0x110000i32 as char",
        "0xFFFFFFFFu32 as char",
        "0x100000000u64 as char",
    ];
    for (i, expr) in cases.iter().enumerate() {
        let body = format!(
            "fn main() i64 {{\n    let x = {expr}\n    print(\"@{{x}}\")\n    return 0i64\n}}\n"
        );
        let (c, out, err) = run(&format!("bad{i}"), &body);
        assert_eq!(
            c,
            Some(7),
            "[{expr}] 非法标量值应触发 panic（exit 7）：out={out:?} err={err}"
        );
        assert!(out.is_empty(), "[{expr}] panic 前不应有输出：{out:?}");
    }
    for (i, expr) in ["(-1i32) as char", "0x110000i32 as char"]
        .iter()
        .enumerate()
    {
        let body = format!("fn main() i64 {{\n    let x = {expr}\n    return 0i64\n}}\n");
        let (c, out, err) = run_opt(&format!("bad_o2_{i}"), &body, "-O2");
        assert_eq!(
            c,
            Some(7),
            "[{expr}] -O2 非法标量值仍应 panic：out={out:?} err={err}"
        );
    }
}

/// 常量上下文：`const`/`static`/`const fn` 走编译期校验；合法值可读回，非法标量值报编译错误。
#[test]
fn int_to_char_const_and_const_fn() {
    let ok = r#"
const A: char = 65i64 as char
const MAX: char = 0x10FFFFu32 as char
static S: char = 0x4E2Du32 as char
const fn mk(n: u32) char {
    return n as char
}
fn main() i64 {
    let x: char = mk(67u32)
    let mut s: char = 'A'
    unsafe {
        s = *S
    }
    print("@{A}@{s}@{x} @{A as u32} @{s as u32} @{x as u32} @{MAX as u32}\n")
    return 0i64
}
"#;
    let (c, out, err) = run("constok", ok);
    assert_eq!(c, Some(0), "常量整数 as char 应成功：{out}{err}");
    assert!(
        out.contains("A中C 65 20013 67 1114111"),
        "const/static/const fn 结果不对：{out:?}"
    );

    let bads = [
        ("surrogate", "const BAD: char = 0xD800i32 as char\n"),
        ("negative", "const BAD: char = (-1i32) as char\n"),
        ("too_big", "const BAD: char = 0x110000i64 as char\n"),
        (
            "via_const",
            "const N: u32 = 55296u32\nconst BAD: char = N as char\n",
        ),
    ];
    for (tag, defs) in bads {
        let body = format!("{defs}fn main() i64 {{\n    return 0i64\n}}\n");
        let (c, err) = check(&format!("badconst_{tag}"), &body);
        assert_eq!(c, Some(1), "[{tag}] 非法常量 as char 应被拒：{err}");
        assert!(
            err.contains("E-UNSUPPORTED") && err.contains("不是合法 Unicode 标量值"),
            "[{tag}] 诊断不对：{err}"
        );
    }
}

/// 非整数来源仍拒绝：`char as char`/`bool as char`/`f64 as char` → `E-CAST-INVALID`。
#[test]
fn int_to_char_rejects_non_integer_sources() {
    let cases = [
        (
            "char_to_char",
            "fn f(c: char) char {\n    return c as char\n}\n",
        ),
        (
            "bool_to_char",
            "fn f(b: bool) char {\n    return b as char\n}\n",
        ),
        (
            "float_to_char",
            "fn f(x: f64) char {\n    return x as char\n}\n",
        ),
    ];
    for (tag, body) in cases {
        let (c, err) = check(tag, body);
        assert_eq!(c, Some(1), "[{tag}] 应报错：{err}");
        assert!(
            err.contains("E-CAST-INVALID"),
            "[{tag}] 应报 E-CAST-INVALID：{err}"
        );
    }
}
