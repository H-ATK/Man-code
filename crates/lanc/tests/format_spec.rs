//! GL-04f（GAP-19 条件 1）：`@{}` 格式说明符 v1——整数进制 `:x`（小写十六进制）/`:X`（大写）/`:b`（二进制）。
//!
//! 语义：按整数类型位宽输出无符号位模式（负数为其补码，不输出负号）；`v=0` → `0`。
//! 覆盖 print / format / format_into 三个宿主 sink（kprint 由 freestanding `--emit-ir` 探针核对）、
//! 多整数类型（i64/u8/i8/u32）、负数/零/字面量/表达式/字符串内含 `:` 的说明符拆分；
//! 边界：非整数（浮点/`bool`/`str`）→ `E-FORMAT-TYPE`；未知/空说明符 → `E-FORMAT-MISUSE`；空表达式 → `E-PARSE-EXPR`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-fmtspec-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-fmtspec-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn check(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-fmtspec-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// print 路径：多类型/负数补码/零/字面量/表达式；`::` 与字符串内 `:` 不误拆说明符。
#[test]
fn format_spec_radix_print_types_and_exprs() {
    let body = r#"
fn main() i64 {
    let a: i64 = 255i64
    let b: i64 = -1i64
    let c: u8 = 255u8
    let d: i8 = -1i8
    let e: u32 = 10u32
    let z: i64 = 0i64
    print("a=@{a:x} A=@{a:X} b=@{b:x}\n")
    print("c=@{c:x} d=@{d:x} e=@{e:b} zero=@{z:x} neg8=@{d:X}\n")
    print("lit=@{255i64:x} @{255i64:X} @{255i64:b} expr=@{a + 1i64:x} colon=@{string_len(string_from(\"a:b\")) as i64:x}\n")
    return 0i64
}
"#;
    let (c, out, err) = run("print", body);
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    let norm = out.replace("\r\n", "\n");
    assert_eq!(
        norm,
        "a=ff A=FF b=ffffffffffffffff\nc=ff d=ff e=1010 zero=0 neg8=FF\nlit=ff FF 11111111 expr=100 colon=3\n",
        "print 输出不符：{out:?} err={err:?}"
    );
}

/// format（String sink）与 format_into（缓冲 sink）的说明符输出与长度/字节。
#[test]
fn format_spec_format_and_format_into() {
    let body = r#"
fn main() i64 {
    let a: i64 = 255i64
    let b: i64 = -1i64
    let s: String = format("x=@{a:x} b=@{a:b}")
    if string_len(s) != 15usize { return 1i64 }
    let s2: String = format("@{b:x}")
    if string_len(s2) != 16usize { return 2i64 }
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{a:x} b=@{a:b}")
    let n = match r {
        Result::Ok(k) => k,
        Result::Err(k) => k,
    }
    if n != 15usize { return 3i64 }
    if buf[2] != 102u8 { return 4i64 }
    if buf[3] != 102u8 { return 5i64 }
    if buf[5] != 98u8 { return 6i64 }
    if buf[7] != 49u8 { return 7i64 }
    if buf[14] != 49u8 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("sinks", body);
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
}

/// 边界：非整数说明符 → `E-FORMAT-TYPE`；未知/空说明符 → `E-FORMAT-MISUSE`；空表达式 → `E-PARSE-EXPR`。
#[test]
fn format_spec_boundaries() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "float",
            "fn f() {\n    let x: f64 = 1.5f64\n    print(\"@{x:x}\")\n}\n",
            "E-FORMAT-TYPE",
            "只能用于整数",
        ),
        (
            "bool",
            "fn f() {\n    let b: bool = true\n    print(\"@{b:x}\")\n}\n",
            "E-FORMAT-TYPE",
            "只能用于整数",
        ),
        (
            "str",
            "fn f() {\n    let s: &str = \"hi\"\n    print(\"@{s:x}\")\n}\n",
            "E-FORMAT-TYPE",
            "只能用于整数",
        ),
        (
            "unknown",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:q}\")\n}\n",
            "E-FORMAT-MISUSE",
            "未知格式说明符",
        ),
        (
            "emptyspec",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:}\")\n}\n",
            "E-FORMAT-MISUSE",
            "未知格式说明符",
        ),
        (
            "noexpr",
            "fn f() {\n    print(\"@{:x}\")\n}\n",
            "E-PARSE-EXPR",
            "无法解析",
        ),
    ];
    for (tag, body, code, msg) in cases {
        let (c, _, err) = check(tag, body);
        assert_eq!(c, Some(1), "[{tag}] 应报错：{err}");
        assert!(
            err.contains(code) && err.contains(msg),
            "[{tag}] 应含 `{code}` 与 `{msg}`：{err}"
        );
    }
}
