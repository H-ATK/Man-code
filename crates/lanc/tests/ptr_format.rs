//! GL-04f（GAP-19 条件 1）：`@` 插值裸指针（十六进制）。
//!
//! 语义（2027-01-01）：
//! - 仅裸指针 `*const T`/`*mut T`；输出 `0x` + 小写十六进制（最小位数、无前导零；空指针 `0x0`）；
//! - 纯 `@p`/`@{p}`；任何格式说明符（宽度/对齐/填充/零填充/进制/精度）→ `E-FORMAT-MISUSE`；
//! - 安全引用 `&T`/`&mut T`（含 `&String`）仍 `E-FORMAT-TYPE`；`Display`/用户类型仍不做；
//! - `print`/`format`/`format_into`/`kprint` 四 sink 复用既有整数格式化（lower 合成 `Lit("0x")` +
//!   `Int{radix: HexLower}`，不新增隐藏调用/分配；kprint 由 freestanding `--emit-ir` 核对）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-ptrfmt-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-ptrfmt-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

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

fn run(tag: &str, body: &str) -> (Option<i32>, String, String) {
    run_args(tag, body, &[])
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

/// 验证输出里的 `dyn=0x...`：地址样式为 `0x` + 非空小写十六进制、且不是空指针 `0x0`。
fn assert_dynamic_ptr_line(out: &str) {
    let line = out
        .lines()
        .find(|l| l.starts_with("dyn="))
        .unwrap_or_else(|| panic!("缺少 dyn 行：{out:?}"));
    let addr = line.trim_start_matches("dyn=");
    assert!(addr.starts_with("0x"), "动态指针应以 0x 开头：{addr:?}");
    let hex = &addr[2..];
    assert!(!hex.is_empty(), "动态指针缺少 hex 数字：{addr:?}");
    assert!(
        hex.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "动态指针应为小写十六进制：{addr:?}"
    );
    assert_ne!(hex, "0", "取址指针不应为空指针：{addr:?}");
}

/// 裸指针 `@`：空指针/固定地址（小写、最小位数）、`@name`、运行时取址、`format`、`format_into`。
#[test]
fn ptr_interpolation_hex_forms_and_sinks() {
    let body = r#"
fn main() i64 {
    let z: *const u8 = 0usize as *const u8
    let a: *const u8 = 0x1234usize as *const u8
    let b: *mut i64 = 0xABusize as *mut i64
    let x: i64 = 7i64
    let p: *const i64 = (&x) as *const i64
    print("z=@{z} a=@{a} b=@{b}\n")
    print("name=@a\n")
    let f: String = format("f=@{z} g=@{a} h=@{b}")
    print("@{f}\n")
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "b=@{a}")
    let n = match r {
        Result::Ok(k) => k,
        Result::Err(k) => k,
    }
    if n != 8usize { return 1i64 }
    if buf[0] != 98u8 { return 2i64 }
    if buf[1] != 61u8 { return 3i64 }
    if buf[2] != 48u8 { return 4i64 }
    if buf[3] != 120u8 { return 5i64 }
    if buf[4] != 49u8 { return 6i64 }
    if buf[5] != 50u8 { return 7i64 }
    if buf[6] != 51u8 { return 8i64 }
    if buf[7] != 52u8 { return 9i64 }
    print("dyn=@{p}\n")
    return 0i64
}
"#;
    let (c, out, err) = run("pos", body);
    assert_eq!(c, Some(0), "裸指针插值应运行成功：{out}{err}");
    assert!(
        out.contains("z=0x0 a=0x1234 b=0xab"),
        "空指针/固定地址/小写最小位数不对：{out:?}"
    );
    assert!(out.contains("name=0x1234"), "@name 裸指针对不对：{out:?}");
    assert!(
        out.contains("f=0x0 g=0x1234 h=0xab"),
        "format sink 不对：{out:?}"
    );
    assert_dynamic_ptr_line(&out);

    let (c2, out2, err2) = run_args("pos_o2", body, &["-O2"]);
    assert_eq!(c2, Some(0), "-O2 裸指针插值应运行成功：{out2}{err2}");
    assert!(
        out2.contains("z=0x0 a=0x1234 b=0xab") && out2.contains("name=0x1234"),
        "-O2 裸指针输出不对：{out2:?}"
    );
    assert_dynamic_ptr_line(&out2);
}

/// 边界：安全引用仍 `E-FORMAT-TYPE`；裸指针任何格式说明符 → `E-FORMAT-MISUSE`。
#[test]
fn ptr_interpolation_rejects_refs_and_specs() {
    let cases = [
        (
            "ref_i64",
            "fn f() {\n    let x: i64 = 1i64\n    let r: &i64 = &x\n    let t = format(\"@{r}\")\n}\n",
            "E-FORMAT-TYPE",
            "`@{...}` 里只能是",
        ),
        (
            "ref_string",
            "fn f() {\n    let s: String = string_from(\"hi\")\n    let r: &String = &s\n    let t = format(\"@{r}\")\n}\n",
            "E-FORMAT-TYPE",
            "`@{...}` 里只能是",
        ),
        (
            "ptr_width",
            "fn f() {\n    let z: *const u8 = 0usize as *const u8\n    let t = format(\"@{z:>8}\")\n}\n",
            "E-FORMAT-MISUSE",
            "裸指针插值只支持纯",
        ),
        (
            "ptr_radix",
            "fn f() {\n    let z: *const u8 = 0usize as *const u8\n    let t = format(\"@{z:x}\")\n}\n",
            "E-FORMAT-MISUSE",
            "裸指针插值只支持纯",
        ),
        (
            "ptr_zero",
            "fn f() {\n    let z: *const u8 = 0usize as *const u8\n    let t = format(\"@{z:08}\")\n}\n",
            "E-FORMAT-MISUSE",
            "裸指针插值只支持纯",
        ),
        (
            "ptr_prec",
            "fn f() {\n    let z: *const u8 = 0usize as *const u8\n    let t = format(\"@{z:.2}\")\n}\n",
            "E-FORMAT-MISUSE",
            "裸指针插值只支持纯",
        ),
    ];
    for (tag, body, want_code, want_msg) in cases {
        let (c, err) = check(tag, body);
        assert_eq!(c, Some(1), "[{tag}] 应报错：{err}");
        assert!(
            err.contains(want_code) && err.contains(want_msg),
            "[{tag}] 应报 {want_code}（含 {want_msg:?}），实际：{err}"
        );
    }
}

/// kprint sink（freestanding）：`--emit-ir` 核对 0x 字面量与整数十六进制 helper（不新建 String/不新增调用）。
#[test]
fn ptr_interpolation_kprint_uses_hex_helper() {
    let dir = prepare("kprint");
    let src = dir.join("k.man");
    let ll = dir.join("k.ll");
    let body = r#"#[entry]
fn _start() {
    let z: *const u8 = 0usize as *const u8
    kprint("p=@{z}\n")
    loop { }
}
"#;
    std::fs::write(&src, format!("{HDR}{body}")).expect("写 kprint 源码");
    let home = target_home("kprint");
    let out = Command::new(lanc())
        .args([
            "--freestanding",
            "--emit-ir",
            src.to_str().expect("utf8"),
            "-o",
            ll.to_str().expect("utf8"),
        ])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --freestanding --emit-ir");
    assert!(
        out.status.success(),
        "freestanding kprint 指针编译应成功：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = std::fs::read_to_string(&ll).expect("读 kprint IR");
    assert!(
        ir.contains("__man_kprint_bytes") && ir.contains("__man_fmt_radix") && ir.contains("0x"),
        "kprint 裸指针应走 0x 字面量 + 十六进制 helper：\n{ir}"
    );
}
