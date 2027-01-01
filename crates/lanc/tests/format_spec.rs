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

/// 边界：非整数/非浮点精度说明符 → `E-FORMAT-TYPE`；未知/空说明符与非法精度 → `E-FORMAT-MISUSE`；
/// 空表达式 → `E-PARSE-EXPR`。
#[test]
fn format_spec_boundaries() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "float",
            "fn f() {\n    let x: f64 = 1.5f64\n    print(\"@{x:x}\")\n}\n",
            "E-FORMAT-TYPE",
            "不支持进制",
        ),
        (
            "bool",
            "fn f() {\n    let b: bool = true\n    print(\"@{b:x}\")\n}\n",
            "E-FORMAT-TYPE",
            "只用于整数",
        ),
        (
            "str",
            "fn f() {\n    let s: &str = \"hi\"\n    print(\"@{s:x}\")\n}\n",
            "E-FORMAT-TYPE",
            "只用于整数",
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
            "空格式说明符",
        ),
        (
            "zeroleft",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:<08}\")\n}\n",
            "E-FORMAT-MISUSE",
            "只支持右对齐",
        ),
        (
            "zeronowidth",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:0}\")\n}\n",
            "E-FORMAT-MISUSE",
            "需要配合宽度",
        ),
        (
            "zeroleading",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:008}\")\n}\n",
            "E-FORMAT-MISUSE",
            "不能以 0 开头",
        ),
        (
            "alignnowidth",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:<}\")\n}\n",
            "E-FORMAT-MISUSE",
            "需要配合宽度",
        ),
        (
            "centernowidth",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:^}\")\n}\n",
            "E-FORMAT-MISUSE",
            "需要配合宽度",
        ),
        (
            "fillnoalign",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:*8}\")\n}\n",
            "E-FORMAT-MISUSE",
            "未知格式说明符",
        ),
        (
            "fillzero",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:*>08}\")\n}\n",
            "E-FORMAT-MISUSE",
            "自定义填充不能与零填充同时使用",
        ),
        (
            "fillnowidth",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:*<}\")\n}\n",
            "E-FORMAT-MISUSE",
            "需要配合宽度",
        ),
        (
            "toolarge",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:65}\")\n}\n",
            "E-FORMAT-MISUSE",
            "必须在 1..=64",
        ),
        (
            "float_radix",
            "fn f() {\n    let x: f64 = 1.5f64\n    print(\"@{x:.2x}\")\n}\n",
            "E-FORMAT-TYPE",
            "不支持进制",
        ),
        (
            "bool_prec",
            "fn f() {\n    let b: bool = true\n    print(\"@{b:.2}\")\n}\n",
            "E-FORMAT-MISUSE",
            "只能用于浮点",
        ),
        (
            "bool_zero",
            "fn f() {\n    let b: bool = true\n    print(\"@{b:08}\")\n}\n",
            "E-FORMAT-MISUSE",
            "零填充",
        ),
        (
            "str_zero",
            "fn f() {\n    let s: &str = \"hi\"\n    print(\"@{s:08}\")\n}\n",
            "E-FORMAT-MISUSE",
            "零填充",
        ),
        (
            "str_prec",
            "fn f() {\n    let s: &str = \"hi\"\n    print(\"@{s:8.2}\")\n}\n",
            "E-FORMAT-MISUSE",
            "只能用于浮点",
        ),
        (
            "prec_empty",
            "fn f() {\n    let x: f64 = 1.5f64\n    print(\"@{x:.}\")\n}\n",
            "E-FORMAT-MISUSE",
            "精度说明符需要数字",
        ),
        (
            "prec_big",
            "fn f() {\n    let x: f64 = 1.5f64\n    print(\"@{x:.10}\")\n}\n",
            "E-FORMAT-MISUSE",
            "精度必须在 0..=9",
        ),
        (
            "prec_lead0",
            "fn f() {\n    let x: f64 = 1.5f64\n    print(\"@{x:.05}\")\n}\n",
            "E-FORMAT-MISUSE",
            "精度不能以 0 开头",
        ),
        (
            "prec_int",
            "fn f() {\n    let x: i64 = 1i64\n    print(\"@{x:.2}\")\n}\n",
            "E-FORMAT-MISUSE",
            "只能用于浮点",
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

/// 宽度/对齐：`[<|>][宽度]`（空格填充、右对齐默认）+ 进制组合；format/format_into 长度与字节。
#[test]
fn format_spec_width_alignment() {
    let body = r#"
fn main() i64 {
    let a: i64 = 42i64
    let n: i64 = -7i64
    let b: i8 = -1i8
    print("[@{a:8}][@{a:<8}][@{a:8x}][@{a:<8x}][@{a:>8x}]\n")
    print("[@{n:5}][@{n:<5}][@{b:5X}][@{0i64:4}]\n")
    let s: String = format("@{a:8}")
    if string_len(s) != 8usize { return 1i64 }
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{a:<6}")
    let k = match r {
        Result::Ok(v) => v,
        Result::Err(v) => v,
    }
    if k != 8usize { return 2i64 }
    if buf[0] != 120u8 { return 3i64 }
    if buf[1] != 61u8 { return 4i64 }
    if buf[2] != 52u8 { return 5i64 }
    if buf[3] != 50u8 { return 6i64 }
    if buf[4] != 32u8 { return 7i64 }
    if buf[7] != 32u8 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("width", body);
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    let norm = out.replace("\r\n", "\n");
    assert_eq!(
        norm, "[      42][42      ][      2a][2a      ][      2a]\n[   -7][-7   ][   FF][   0]\n",
        "宽度/对齐输出不符：{out:?} err={err:?}"
    );
}

/// 零填充（`0` 前缀、仅右对齐；十进制负数符号在零前）+ 居中（`^`；左 pad = floor(pad/2)）。
#[test]
fn format_spec_zero_and_center() {
    let body = r#"
fn main() i64 {
    let a: i64 = 42i64
    let n: i64 = -7i64
    let b: i8 = -1i8
    print("[@{a:08}][@{n:05}][@{a:08x}][@{b:04X}]\n")
    print("[@{a:^8}][@{a:^9}][@{n:^6}][@{a:>08}]\n")
    let s: String = format("@{a:08}")
    if string_len(s) != 8usize { return 1i64 }
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{a:^6}")
    let k = match r {
        Result::Ok(v) => v,
        Result::Err(v) => v,
    }
    if k != 8usize { return 2i64 }
    if buf[2] != 32u8 { return 3i64 }
    if buf[3] != 32u8 { return 4i64 }
    if buf[4] != 52u8 { return 5i64 }
    if buf[5] != 50u8 { return 6i64 }
    if buf[6] != 32u8 { return 7i64 }
    if buf[7] != 32u8 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("zero", body);
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    let norm = out.replace("\r\n", "\n");
    assert_eq!(
        norm, "[00000042][-0007][0000002a][00FF]\n[   42   ][   42    ][  -7  ][00000042]\n",
        "零填充/居中输出不符：{out:?} err={err:?}"
    );
}

/// 自定义填充字符（`[填充][<|>|^]`，如 `:*<8`/`:_>6`/`:0>5`；填充 '0' 非符号感知，区别于 `:05`）。
#[test]
fn format_spec_custom_fill() {
    let body = r#"
fn main() i64 {
    let a: i64 = 42i64
    let n: i64 = -7i64
    print("[@{a:*<8}][@{a:*^8}][@{a:*>8}][@{n:_>6}][@{a:0>5}][@{n:0>5}][@{n:05}]\n")
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{a:*<5}")
    let k = match r {
        Result::Ok(v) => v,
        Result::Err(v) => v,
    }
    if k != 7usize { return 1i64 }
    if buf[2] != 52u8 { return 2i64 }
    if buf[3] != 50u8 { return 3i64 }
    if buf[4] != 42u8 { return 4i64 }
    if buf[6] != 42u8 { return 5i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("fill", body);
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    let norm = out.replace("\r\n", "\n");
    assert_eq!(
        norm, "[42******][***42***][******42][____-7][00042][000-7][-0007]\n",
        "自定义填充输出不符：{out:?} err={err:?}"
    );
}

/// 浮点精度（`:.N`，0..=9）：固定 N 位小数、half-up 舍入、保留尾随零、符号、进位、f32、大数指数形式；
/// 四入口中 print/format/format_into 已测（kprint 见 freestanding 探针）。
#[test]
fn format_spec_float_precision() {
    let body = r#"
fn main() i64 {
    let a: f64 = 3.14159f64
    let b: f64 = 1.5f64
    let c: f64 = -1.5f64
    let d: f64 = 0.0f64
    let e: f64 = 9.999f64
    let g: f64 = 2.0f64
    let z: f32 = 1.25f32
    let big: f64 = 100000000000000000000.0f64
    let nan: f64 = 0.0f64 / 0.0f64
    let inf: f64 = 1.0f64 / 0.0f64
    let ninf: f64 = -1.0f64 / 0.0f64
    print("[@{a:.2}][@{b:.0}][@{c:.0}][@{d:.2}][@{e:.2}][@{g:.3}][@{a:.0}][@{z:.1}][@{big:.2}]\n")
    print("[@{nan:.2}][@{inf:.2}][@{ninf:.2}][@{inf:.0}]\n")
    let s: String = format("@{a:.2}")
    if string_len(s) != 4usize { return 1i64 }
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{a:.2}")
    let k = match r {
        Result::Ok(v) => v,
        Result::Err(v) => v,
    }
    if k != 6usize { return 2i64 }
    if buf[2] != 51u8 { return 3i64 }
    if buf[3] != 46u8 { return 4i64 }
    if buf[4] != 49u8 { return 5i64 }
    if buf[5] != 52u8 { return 6i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("prec", body);
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    let norm = out.replace("\r\n", "\n");
    assert_eq!(
        norm, "[3.14][2][-2][0.00][10.00][2.000][3][1.3][1.00e20]\n[NaN][inf][-inf][inf]\n",
        "浮点精度输出不符：{out:?} err={err:?}"
    );
}

/// 浮点宽度/对齐/居中/自定义填充/零填充（`[填充][<|>|^][0][宽度][.N]`）：符号感知零填充、非有限值回退空格、
/// 自定义填充 `'0'` 非符号感知；format/format_into 长度与字节。
#[test]
fn format_spec_float_width_alignment() {
    let body = r#"
fn main() i64 {
    let a: f64 = 3.14159f64
    let n: f64 = -3.14159f64
    let b: f64 = -1.5f64
    let inf: f64 = 1.0f64 / 0.0f64
    let ninf: f64 = -1.0f64 / 0.0f64
    let nan: f64 = 0.0f64 / 0.0f64
    print("[@{a:8.2}][@{a:<8.2}][@{a:^8.2}][@{a:*<8.2}][@{n:08.2}][@{b:08.1}][@{a:8}][@{a:.2}]\n")
    print("[@{inf:08}][@{nan:08.2}][@{ninf:08}][@{n:0>8.2}][@{n:0<8.2}][@{n:0^8.2}]\n")
    let s: String = format("@{a:8.2}")
    if string_len(s) != 8usize { return 1i64 }
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{n:08.2}")
    let k = match r {
        Result::Ok(v) => v,
        Result::Err(v) => v,
    }
    if k != 10usize { return 2i64 }
    if buf[2] != 45u8 { return 3i64 }
    if buf[3] != 48u8 { return 4i64 }
    if buf[6] != 51u8 { return 5i64 }
    if buf[7] != 46u8 { return 6i64 }
    if buf[8] != 49u8 { return 7i64 }
    if buf[9] != 52u8 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("fpad", body);
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    let norm = out.replace("\r\n", "\n");
    assert_eq!(
        norm,
        "[    3.14][3.14    ][  3.14  ][3.14****][-0003.14][-00001.5][ 3.14159][3.14]\n[     inf][     NaN][    -inf][000-3.14][-3.14000][0-3.1400]\n",
        "浮点宽度/对齐输出不符：{out:?} err={err:?}"
    );
}

/// `bool`/`&str` 宽度/对齐/居中/自定义填充：`str` 宽度按 UTF-8 字节计、空串、宽度不足不截断；
/// `:0>8` 自定义填充合法（区别于零填充标志）；format/format_into 长度与字节。
#[test]
fn format_spec_bool_str_width() {
    let body = r#"
fn main() i64 {
    let t: bool = true
    let f: bool = false
    let s: &str = "hi"
    let e: &str = ""
    let u: &str = "é"
    print("[@{t:8}][@{t:<8}][@{t:^8}][@{f:*>8}][@{t:5}][@{f:2}][@{t:0>6}]\n")
    print("[@{s:6}][@{s:<6}][@{s:^6}][@{s:_>6}][@{s:2}][@{e:3}][@{u:4}][@{s:0>8}]\n")
    let fs: String = format("@{t:8}")
    if string_len(fs) != 8usize { return 1i64 }
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "x=@{s:*<5}")
    let k = match r {
        Result::Ok(v) => v,
        Result::Err(v) => v,
    }
    if k != 7usize { return 2i64 }
    if buf[0] != 120u8 { return 3i64 }
    if buf[2] != 104u8 { return 4i64 }
    if buf[3] != 105u8 { return 5i64 }
    if buf[4] != 42u8 { return 6i64 }
    if buf[6] != 42u8 { return 7i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("bs", body);
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    let norm = out.replace("\r\n", "\n");
    assert_eq!(
        norm,
        "[    true][true    ][  true  ][***false][ true][false][00true]\n[    hi][hi    ][  hi  ][____hi][hi][   ][  é][000000hi]\n",
        "bool/str 宽度输出不符：{out:?} err={err:?}"
    );
}

/// 2027-01-01 GL-04f：`@` 直接插值 `String` 值（不消费，读 ptr/len；宽度/对齐/自定义填充同 `&str`）——
/// 覆盖 print / format / format_into；插值后 `String` 仍可读；临时 `string_from` `@{}` 可用；零填充仍显式拒绝。
#[test]
fn format_spec_string_value_interpolation_and_width() {
    let body = r#"
fn main() i64 {
    let s: String = string_from("hi")
    print("a=@{s} b=@{s:>5} c=@{s:*^6} d=@{s:<4} e=@{s:>8}\n")
    if string_len(s) != 2usize { return 1i64 }
    let f: String = format("f=[@{s:>6}]")
    if string_len(f) != 10usize { return 2i64 }
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "g=[@{s:>5}]")
    let n = match r {
        Result::Ok(k) => k,
        Result::Err(k) => k,
    }
    if n != 9usize { return 3i64 }
    if buf[0] != 103u8 { return 4i64 }
    if buf[6] != 104u8 { return 5i64 }
    if buf[8] != 93u8 { return 6i64 }
    let name: String = string_from("name")
    let tmp: String = string_from("xy")
    print("n=@name t=@{tmp} tmp2=@{string_from(\"yx\")}\n")
    return 0i64
}
"#;
    let (c, out, err) = run("stringfmt", body);
    assert_eq!(c, Some(0), "String 插值程序应成功：{out}{err}");
    assert!(
        out.contains("a=hi b=   hi c=**hi** d=hi   e=      hi"),
        "print 的 String 宽度/对齐/填充输出不对：{out:?}"
    );
    assert!(
        out.contains("n=name t=xy tmp2=yx"),
        "`@name`/临时 String 输出不对：{out:?}"
    );

    // 零填充 `:0` 对 String 仍显式拒绝（非数值类型，提示改用自定义填充）。
    let (c, _, err) = check(
        "stringzero",
        "fn main() i64 {\n    let s: String = string_from(\"hi\")\n    print(\"@{s:08}\\n\")\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "String 零填充应报错：{err}");
    assert!(
        err.contains("E-FORMAT-MISUSE") || err.contains("E-FORMAT-TYPE"),
        "应报格式说明符错误：{err}"
    );

    // kprint sink（freestanding）：`--emit-ir` 核对 String 走三字段 extract + `__man_fmt_str_pad` + kprint 字节。
    // 2027-01-01 GL-08 G8-5b：freestanding 无分配器，`String`/`format` 必须在源码注入
    // `#[no_mangle] extern "C" fn malloc/free`（v1 注入形态）；这里只 emit IR，不链接。
    let dir = prepare("stringkprint");
    let ksrc = r#"#[entry]
fn _start() {
    let s: String = string_from("hi")
    kprint("k=@{s:>4}\n")
    loop { }
}

#[no_mangle]
extern "C" fn malloc(n: usize) *mut u8 {
    return 0usize as *mut u8
}

#[no_mangle]
extern "C" fn free(p: *mut u8) {
}
"#;
    let src = dir.join("k.man");
    let ll = dir.join("k.ll");
    std::fs::write(&src, format!("{HDR}{ksrc}")).expect("写 kprint 源码");
    let home = std::env::temp_dir().join(format!(
        "lanc-fmtspec-home-stringkprint-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&home);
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
        "freestanding kprint String 编译应成功：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = std::fs::read_to_string(&ll).expect("读 kprint IR");
    assert!(
        ir.contains("extractvalue { i8*, i64, i64 }"),
        "kprint String 应读取三字段 String（ptr/len）:\n{ir}"
    );
    assert!(
        ir.contains("__man_fmt_str_pad") && ir.contains("__man_kprint_bytes"),
        "kprint String 应调用宽度填充 helper 并写 UART 字节:\n{ir}"
    );
}

/// 2027-01-01 GL-04f：`@` 直接插值 `char`（UTF-8 编码输出；宽度/对齐/填充按 UTF-8 字节计）——
/// print/format/format_into + freestanding kprint IR；ASCII/多字节 `é`/字面量；零填充显式拒绝。
#[test]
fn format_spec_char_interpolation_and_width() {
    let body = r#"
fn main() i64 {
    let c: char = 'A'
    let e: char = 'é'
    let m: char = '中'
    let g: char = '😀'
    print("a=@{c} b=@{c:>3} c=@{c:*^5} d=@{c:<2} e=@{e} e2=@{e:>4} em=@{e:^4}\n")
    print("m=@{m:>5} g=@{g:>6}\n")
    let u: String = format("@{m}@{g}")
    if string_len(u) != 7usize { return 6i64 }
    let f: String = format("f=[@{c:>3}]")
    if string_len(f) != 7usize { return 1i64 }
    let mut buf: [u8; 64] = [0u8; 64]
    let r: Result<usize, usize> = format_into(&mut buf, "g=[@{e:>4}]")
    let n = match r {
        Result::Ok(k) => k,
        Result::Err(k) => k,
    }
    if n != 8usize { return 2i64 }
    if buf[5] != 195u8 { return 3i64 }
    if buf[6] != 169u8 { return 4i64 }
    if buf[7] != 93u8 { return 5i64 }
    print("lit=@{'Z':>3}\n")
    return 0i64
}
"#;
    let (c, out, err) = run("charfmt", body);
    assert_eq!(c, Some(0), "char 插值程序应成功：{out}{err}");
    assert!(
        out.contains("a=A b=  A c=**A** d=A  e=é e2=  é em= é"),
        "char 宽度/对齐/填充（UTF-8 字节计）输出不对：{out:?}"
    );
    assert!(out.contains("lit=  Z"), "char 字面量插值输出不对：{out:?}");
    assert!(
        out.contains("m=  中 g=  😀"),
        "char 3/4 字节 UTF-8（宽度按字节计）输出不对：{out:?}"
    );

    let (c, _, err) = check(
        "charzero",
        "fn main() i64 {\n    let c: char = 'A'\n    print(\"@{c:05}\\n\")\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "char 零填充应报错：{err}");
    assert!(
        err.contains("E-FORMAT-MISUSE") || err.contains("E-FORMAT-TYPE"),
        "应报格式说明符错误：{err}"
    );

    // kprint sink（freestanding）：`--emit-ir` 核对 `__man_char_utf8` + `fmt_str_pad` + kprint 字节。
    let dir = prepare("charkprint");
    let ksrc = r#"#[entry]
fn _start() {
    let c: char = 'é'
    kprint("k=@{c:>4}\n")
    loop { }
}
"#;
    let src = dir.join("k.man");
    let ll = dir.join("k.ll");
    std::fs::write(&src, format!("{HDR}{ksrc}")).expect("写 kprint 源码");
    let home = std::env::temp_dir().join(format!(
        "lanc-fmtspec-home-charkprint-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&home);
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
        "freestanding kprint char 编译应成功：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = std::fs::read_to_string(&ll).expect("读 kprint IR");
    assert!(
        ir.contains("__man_char_utf8")
            && ir.contains("__man_fmt_str_pad")
            && ir.contains("__man_kprint_bytes"),
        "kprint char 应编码 UTF-8 并走宽度填充 helper:\\n{ir}"
    );
}
