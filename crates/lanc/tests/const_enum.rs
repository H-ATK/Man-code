//! GL-11a 主线 R6（2026-12-19）：枚举值作 `const`/`static` 初值与读取。
//!
//! 覆盖：
//! - unit 变体（`Color::Red`）、带载荷变体（`Msg::Move(9)`、`Msg::Pair(3, 4)`）、结构体/数组/嵌套枚举载荷；
//! - `const`（含数组/结构体里含枚举、`const` 引用链、prelude `Option`/`Result`）与 `static mut` 初值；
//! - 读取：赋值、传参、`match`（含直接 `match 常量`、`match 静态`）、数组/结构体里的枚举；
//! - 边界：字符串/函数调用载荷报 `E-UNSUPPORTED`；指针载荷 `const` 读取报 `E-UNSUPPORTED`；类型/变体错误由 checker 报。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-enum-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-enum-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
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

const READ_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

enum Color {
    Red,
    Green,
    Blue,
}

enum Msg {
    Quit,
    Move(i64),
    Pair(i64, i64),
    Point(Point),
    Arr([i64; 2]),
    Wrap(Color),
}

struct Holder {
    c: Color,
    m: Msg,
}

const RED: Color = Color::Red
const GREEN: Color = Color::Green
const BLUE: Color = Color::Blue
const QUIT: Msg = Msg::Quit
const MOVE9: Msg = Msg::Move(9i64)
const PAIR: Msg = Msg::Pair(3i64, 4i64)
const PT: Msg = Msg::Point(Point(5i64, 6i64))
const ARR: Msg = Msg::Arr([7i64, 8i64])
const WRAP: Msg = Msg::Wrap(Color::Blue)
const ARR_C: [Color; 3] = [Color::Red, Color::Green, Color::Blue]
const ARR_M: [Msg; 2] = [Msg::Quit, Msg::Move(11i64)]
const REPS: [Color; 3] = [Color::Blue; 3]
const REPS0: [Color; 2] = [Color::Red; 2]
const REPS_M: [Msg; 2] = [Msg::Move(5i64); 2]
const HOLD: Holder = Holder(Color::Green, Msg::Pair(12i64, 13i64))
const CHAIN: Color = GREEN
const CHAIN_MSG: Msg = MOVE9

fn score(c: Color) i64 {
    return match c {
        Color::Red => 1i64,
        Color::Green => 2i64,
        Color::Blue => 3i64,
    }
}

fn msg_score(m: Msg) i64 {
    return match m {
        Msg::Quit => 0i64,
        Msg::Move(x) => x,
        Msg::Pair(a, b) => a * 100i64 + b,
        Msg::Point(p) => p.x * 10i64 + p.y,
        Msg::Arr(xs) => xs[0] * 10i64 + xs[1],
        Msg::Wrap(c) => 1000i64 + score(c),
    }
}

fn main() i64 {
    let c: Color = RED
    let g: Color = GREEN
    let q: Msg = QUIT
    let m: Msg = MOVE9
    let p: Msg = PAIR
    let pt: Msg = PT
    let ar: Msg = ARR
    let wr: Msg = WRAP
    let ac: [Color; 3] = ARR_C
    let am: [Msg; 2] = ARR_M
    let h: Holder = HOLD
    let ch: Color = CHAIN
    let cm: Msg = CHAIN_MSG
    if score(c) != 1i64 { return 1i64 }
    if score(g) != 2i64 { return 2i64 }
    if score(ch) != 2i64 { return 3i64 }
    if msg_score(cm) != 9i64 { return 4i64 }
    if score(ac[2]) != 3i64 { return 5i64 }
    if msg_score(q) != 0i64 { return 6i64 }
    if msg_score(m) != 9i64 { return 7i64 }
    if msg_score(p) != 304i64 { return 8i64 }
    if msg_score(pt) != 56i64 { return 9i64 }
    if msg_score(ar) != 78i64 { return 10i64 }
    if msg_score(wr) != 1003i64 { return 11i64 }
    if match am[1] { Msg::Move(x) => x, _ => 0i64 } != 11i64 { return 12i64 }
    if score(h.c) != 2i64 || msg_score(h.m) != 1213i64 { return 13i64 }
    if score(RED) != 1i64 { return 14i64 }
    if msg_score(MOVE9) != 9i64 { return 15i64 }
    if msg_score(Msg::Pair(1i64, 2i64)) != 102i64 { return 16i64 }
    let direct: i64 = match GREEN {
        Color::Red => 10i64,
        Color::Green => 20i64,
        Color::Blue => 30i64,
    }
    if direct != 20i64 { return 17i64 }
    let reps: [Color; 3] = REPS
    let reps0: [Color; 2] = REPS0
    let reps_m: [Msg; 2] = REPS_M
    if match reps[1] { Color::Blue => 1i64, _ => 0i64 } != 1i64 { return 18i64 }
    if match reps0[1] { Color::Red => 1i64, _ => 0i64 } != 1i64 { return 19i64 }
    if match reps_m[1] { Msg::Move(x) => x, _ => 0i64 } != 5i64 { return 20i64 }
    return 0i64
}
"#;

const STATIC_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

enum Color {
    Red,
    Green,
    Blue,
}

enum Msg {
    Quit,
    Move(i64),
    Pair(i64, i64),
    Point(Point),
    Arr([i64; 2]),
    Wrap(Color),
}

const GREEN: Color = Color::Green
const MOVE9: Msg = Msg::Move(9i64)

static mut S_COLOR: Color = Color::Blue
static mut S_GREEN: Color = GREEN
static mut S_MSG: Msg = Msg::Move(9i64)
static mut S_PAIR: Msg = Msg::Pair(3i64, 4i64)
static mut S_PT: Msg = Msg::Point(Point(5i64, 6i64))
static mut S_ARR: Msg = Msg::Arr([7i64, 8i64])
static mut S_WRAP: Msg = Msg::Wrap(Color::Blue)
static mut S_CONST_MSG: Msg = MOVE9
static mut S_OPTS: [Option<i64>; 3] = [Option::Some(7i64), Option::None, Option::Some(9i64)]
static mut S_RES: Result<i64, i64> = Result::Ok(5i64)
static mut S_REPS: [Color; 2] = [Color::Green; 2]
static mut S_REPS_M: [Msg; 2] = [Msg::Move(6i64); 2]

const OPT: Option<i64> = Option::Some(7i64)
const NONE: Option<i64> = Option::None
const RES_OK: Result<i64, i64> = Result::Ok(5i64)
const RES_ERR: Result<i64, i64> = Result::Err(2i64)
const OPT_ARR: [Option<i64>; 2] = [Option::Some(4i64), Option::None]
const RES_ARR: [Result<i64, i64>; 2] = [Result::Ok(1i64), Result::Err(3i64)]

fn opt_score(o: Option<i64>) i64 {
    return match o {
        Option::Some(x) => x,
        Option::None => 0i64,
    }
}

fn res_score(r: Result<i64, i64>) i64 {
    return match r {
        Result::Ok(x) => x,
        Result::Err(e) => 100i64 + e,
    }
}

fn col_score(c: Color) i64 {
    return match c {
        Color::Red => 1i64,
        Color::Green => 2i64,
        Color::Blue => 3i64,
    }
}

fn main() i64 {
    let o: Option<i64> = OPT
    let n: Option<i64> = NONE
    let ok: Result<i64, i64> = RES_OK
    let er: Result<i64, i64> = RES_ERR
    if opt_score(o) != 7i64 { return 1i64 }
    if opt_score(n) != 0i64 { return 2i64 }
    if res_score(ok) != 5i64 { return 3i64 }
    if res_score(er) != 102i64 { return 4i64 }
    let oa: [Option<i64>; 2] = OPT_ARR
    let ra: [Result<i64, i64>; 2] = RES_ARR
    if match oa[0] { Option::Some(x) => x, Option::None => 0i64 } != 4i64 { return 5i64 }
    if match oa[1] { Option::Some(x) => x, Option::None => 0i64 } != 0i64 { return 6i64 }
    if match ra[1] { Result::Ok(x) => x, Result::Err(e) => 100i64 + e } != 103i64 { return 7i64 }
    if opt_score(Option::Some(6i64)) != 6i64 { return 8i64 }
    if res_score(Result::Err(8i64)) != 108i64 { return 9i64 }
    unsafe {
        if match *S_COLOR { Color::Red => 1i64, Color::Green => 2i64, Color::Blue => 3i64 } != 3i64 { return 10i64 }
        if match *S_GREEN { Color::Red => 1i64, Color::Green => 11i64, Color::Blue => 3i64 } != 11i64 { return 11i64 }
        if match *S_MSG { Msg::Move(x) => x, _ => 0i64 } != 9i64 { return 12i64 }
        if match *S_PAIR { Msg::Pair(a, b) => a * 10i64 + b, _ => 0i64 } != 34i64 { return 13i64 }
        if match *S_PT { Msg::Point(p) => p.x * 10i64 + p.y, _ => 0i64 } != 56i64 { return 14i64 }
        if match *S_ARR { Msg::Arr(xs) => xs[0] * 10i64 + xs[1], _ => 0i64 } != 78i64 { return 15i64 }
        if match *S_WRAP { Msg::Wrap(c) => col_score(c), _ => 0i64 } != 3i64 { return 16i64 }
        if match *S_CONST_MSG { Msg::Move(x) => x, _ => 0i64 } != 9i64 { return 17i64 }
        if match (*S_OPTS)[0] { Option::Some(x) => x, Option::None => 0i64 } != 7i64 { return 18i64 }
        if match (*S_OPTS)[1] { Option::Some(x) => x, Option::None => 0i64 } != 0i64 { return 19i64 }
        if match (*S_OPTS)[2] { Option::Some(x) => x, Option::None => 0i64 } != 9i64 { return 20i64 }
        if match *S_RES { Result::Ok(x) => x, Result::Err(e) => 100i64 + e } != 5i64 { return 21i64 }
        if match (*S_REPS)[1] { Color::Green => 1i64, _ => 0i64 } != 1i64 { return 22i64 }
        if match (*S_REPS_M)[1] { Msg::Move(x) => x, _ => 0i64 } != 6i64 { return 23i64 }
    }
    return 0i64
}
"#;

#[test]
fn enum_consts_run() {
    let src = source("enum_consts.man", READ_SRC);
    let home = target_home("read");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "枚举常量读取应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn enum_consts_static_and_prelude_run() {
    let src = source("enum_consts_static.man", STATIC_SRC);
    let home = target_home("static");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "枚举 static 初值 / prelude Option·Result 常量应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn enum_const_boundaries_are_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "string_payload.man",
            "enum Msg {\n    Name(&str),\n    N(i64),\n}\nconst NAME: Msg = Msg::Name(\"hi\")\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "字符串初值暂不支持",
        ),
        (
            "call_payload.man",
            "enum Msg {\n    Move(i64),\n    N(i64),\n}\nfn foo() i64 {\n    return 1i64\n}\nconst M: Msg = Msg::Move(foo())\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "函数调用不是常量",
        ),
        (
            "ptr_payload_read.man",
            "enum Boxed {\n    Ptr(*mut u8),\n    N(i64),\n}\nconst BP: Boxed = Boxed::Ptr(0i64 as *mut u8)\nfn main() i64 {\n    let b: Boxed = BP\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "目前不能在函数体里读取",
        ),
        (
            "wrong_enum_variant.man",
            "enum Color {\n    Red,\n    Blue,\n}\nenum Msg {\n    Quit,\n    Go(i64),\n}\nconst C: Color = Msg::Quit\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "",
        ),
        (
            "wrong_init_type.man",
            "enum Color {\n    Red,\n    Blue,\n}\nconst C: Color = 1i64\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含诊断码 {code}：{err}");
        if !needle.is_empty() {
            assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
        }
    }
}
