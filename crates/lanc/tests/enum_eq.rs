//! GL-11a（GAP-28）：枚举 `==`/`!=`（v1：无载荷或标量载荷 整数/`bool`/`char`；运行时 + `const`/`const fn`）。
//!
//! 覆盖：单元/标量载荷枚举（tag + 字段比较、`!=`、动态构造、比较后仍可用）；`Option<i64>`/`Result<i64,i64>`
//! 预置枚举；`const`/`const fn` 常量求值；边界：结构体/数组仍 `E-TYPE-MISMATCH`，含 `String`/`&str`/
//! 嵌套枚举/浮点载荷的枚举 → `E-UNSUPPORTED`，不同枚举类型 `E-TYPE-MISMATCH`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-enumeq-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_prog(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-enumeq-home-{tag}"));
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

fn run_ok(tag: &str, body: &str) {
    let (c, out, err) = run_prog(tag, body);
    assert_eq!(c, Some(0), "[{tag}] 运行应成功：{out}{err}");
}

fn check_bad(tag: &str, body: &str, want_code: &str, want_msg: &str) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-enumeq-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(!out.status.success(), "[{tag}] 应报 {want_code}：{err}");
    assert!(
        err.contains(want_code) && err.contains(want_msg),
        "[{tag}] 应含 `{want_code}` 与 `{want_msg}`：{err}"
    );
}

/// 单元/标量载荷枚举：tag 不同不相等；同 tag 比字段；`!=`；动态构造；比较后源值仍可用。
#[test]
fn enum_eq_unit_and_scalar_payload_runtime() {
    let body = r#"
enum Msg {
    Move(i64),
    Quit,
}

enum Flag {
    A(i64, bool),
    B(char),
    C,
}

const fn make(x: i64) Msg {
    if x > 0i64 {
        return Msg::Move(x)
    }
    return Msg::Quit
}

fn main() i64 {
    let a: Msg = Msg::Move(5i64)
    let b: Msg = Msg::Move(5i64)
    let c: Msg = Msg::Move(6i64)
    let d: Msg = Msg::Quit
    let e: Msg = Msg::Quit
    if !(a == b) { return 1i64 }
    if a == c { return 2i64 }
    if a == d { return 3i64 }
    if !(d == e) { return 4i64 }
    if a != c { } else { return 5i64 }
    if d != a { } else { return 6i64 }
    if a != Msg::Move(5i64) { return 7i64 }
    let f: Flag = Flag::A(3i64, true)
    let g: Flag = Flag::A(3i64, true)
    let h: Flag = Flag::A(3i64, false)
    let i: Flag = Flag::B('x')
    let j: Flag = Flag::B('y')
    if !(f == g) { return 8i64 }
    if f == h { return 9i64 }
    if i == j { return 10i64 }
    if f == i { return 11i64 }
    if make(9i64) == make(9i64) { } else { return 12i64 }
    if make(9i64) == make(8i64) { return 13i64 }
    return 0i64
}
"#;
    run_ok("runtime", body);
}

/// 预置枚举：`Option<i64>` / `Result<i64, i64>` 的 `Some/None`、`Ok/Err` 相等与不等。
#[test]
fn enum_eq_option_and_result() {
    let body = r#"
fn main() i64 {
    let o1: Option<i64> = Option::Some(7i64)
    let o2: Option<i64> = Option::Some(7i64)
    let o3: Option<i64> = Option::None
    if !(o1 == o2) { return 1i64 }
    if o1 == o3 { return 2i64 }
    if !(o3 == Option::None) { return 3i64 }
    let r1: Result<i64, i64> = Result::Ok(1i64)
    let r2: Result<i64, i64> = Result::Ok(1i64)
    let r3: Result<i64, i64> = Result::Err(1i64)
    if !(r1 == r2) { return 4i64 }
    if r1 == r3 { return 5i64 }
    if r2 != r3 { } else { return 6i64 }
    let b1: Option<bool> = Option::Some(true)
    let b2: Option<bool> = Option::Some(false)
    if b1 == b2 { return 7i64 }
    if !(b1 == Option::Some(true)) { return 8i64 }
    return 0i64
}
"#;
    run_ok("option", body);
}

/// 常量求值：`const` 初值里的枚举 `==`/`!=` 与 `const fn` 体内的枚举比较。
#[test]
fn enum_eq_const_and_const_fn() {
    let body = r#"
enum Msg {
    Move(i64),
    Quit,
}

const A: Msg = Msg::Move(5i64)
const B: Msg = Msg::Move(5i64)
const C: Msg = Msg::Quit
const EQ1: bool = A == B
const EQ2: bool = A == C
const NE1: bool = A != C
const _: () = assert(EQ1)
const _: () = assert(EQ2 == false)
const _: () = assert(NE1)

const fn is_quit(m: Msg) bool {
    return m == Msg::Quit
}

const fn same(x: i64, y: i64) bool {
    return Msg::Move(x) == Msg::Move(y)
}

const Q1: bool = is_quit(Msg::Quit)
const Q2: bool = is_quit(Msg::Move(1i64))
const S1: bool = same(3i64, 3i64)
const S2: bool = same(3i64, 4i64)

fn main() i64 {
    if !Q1 { return 1i64 }
    if Q2 { return 2i64 }
    if !S1 { return 3i64 }
    if S2 { return 4i64 }
    return 0i64
}
"#;
    run_ok("const", body);
}

/// 边界：结构体/数组仍 `E-TYPE-MISMATCH`；含 owned/引用/嵌套枚举/浮点载荷的枚举 `E-UNSUPPORTED`；不同枚举类型不匹配。
#[test]
fn enum_eq_boundaries() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "struct",
            "struct P { x: i64 }\nfn f() {\n    let a = P(1i64)\n    let b = P(1i64)\n    let r = a == b\n}\n",
            "E-TYPE-MISMATCH",
            "不支持类型",
        ),
        (
            "array",
            "fn f() {\n    let a: [i64; 2] = [1i64, 2i64]\n    let b: [i64; 2] = [1i64, 2i64]\n    let r = a == b\n}\n",
            "E-TYPE-MISMATCH",
            "不支持类型",
        ),
        (
            "owned",
            "enum S { T(String), U }\nfn f(a: S) {\n    let r = a == a\n}\n",
            "E-UNSUPPORTED",
            "只支持无载荷或标量载荷",
        ),
        (
            "ref_payload",
            "enum S { T(&str), U }\nfn f(a: S) {\n    let r = a == a\n}\n",
            "E-UNSUPPORTED",
            "只支持无载荷或标量载荷",
        ),
        (
            "nested",
            "enum Inner { A }\nenum Outer { X(Inner), Y }\nfn f(a: Outer) {\n    let r = a == a\n}\n",
            "E-UNSUPPORTED",
            "只支持无载荷或标量载荷",
        ),
        (
            "float_payload",
            "enum F { A(f64), B }\nfn f(a: F) {\n    let r = a == a\n}\n",
            "E-UNSUPPORTED",
            "只支持无载荷或标量载荷",
        ),
        (
            "diff_enums",
            "enum E1 { A }\nenum E2 { A }\nfn f() {\n    let a: E1 = E1::A\n    let b: E2 = E2::A\n    let r = a == b\n}\n",
            "E-TYPE-MISMATCH",
            "比较两侧",
        ),
    ];
    for (tag, body, code, msg) in cases {
        check_bad(tag, body, code, msg);
    }
}
