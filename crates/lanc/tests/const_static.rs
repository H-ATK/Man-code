//! GL-11a 首刀：`const` 可读（标量 + 单层聚合）与 `static` 聚合初始化。
//!
//! 覆盖：
//! - `const` 读：标量（i64/bool/char/f64）与单层聚合（数组/结构体）；
//! - `static`/`static mut` 初值：数组、结构体、嵌套数组、重复、零值、bool/char/f64；
//! - `static` 初值类型检查（语义层，不再拖到 codegen）；
//! - 常量引用/循环引用/非常量初值的清晰诊断；
//! - 边界如实：指针/枚举/元组等的 `const` 读、非零指针常量、浮点→整数 NaN/越界转换暂不支持（E-UNSUPPORTED）；
//!   嵌套聚合 `const` 读 R5 起支持（`const_nested_read.rs`）；整数/bool/char 常量运算（R1，`const_eval_ops.rs`）与浮点常量运算/`as` 转换（R2，`const_eval_float_cast.rs`）已支持。

use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-static-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn compile(args: &[&str], src: &Path) -> (bool, String) {
    let mut cmd = Command::new(lanc());
    for a in args {
        cmd.arg(a);
    }
    cmd.arg(src);
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn compile_stdout(args: &[&str], src: &Path) -> (bool, String) {
    let mut cmd = Command::new(lanc());
    for a in args {
        cmd.arg(a);
    }
    cmd.arg(src);
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
    )
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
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

const GOOD: &str = r#"
struct Pair { a: i64, b: i64 }

const N: i64 = 5
const BIG: [i64; 3] = [1i64, 2i64, 3i64]
const PAIR: Pair = Pair(7i64, 9i64)

static mut TABLE: [i64; 2] = [N, 20i64]
static mut PAIRS: [Pair; 2] = [Pair(1i64, 2i64), Pair(3i64, 4i64)]
static mut P: Pair = PAIR
static mut NESTED: [[i64; 2]; 2] = [[1i64, 2i64], [3i64, 4i64]]
static mut REP: [u8; 4] = [7u8; 4]
static mut ZERO: [u8; 8] = [0u8; 8]
static mut BOOLS: [bool; 2] = [true, false]
static mut CHARS: [char; 2] = ['a', 'b']
static mut FLOATS: [f64; 2] = [1.5, 2.5]

#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let n: i64 = N
    let big: [i64; 3] = BIG
    let p: Pair = PAIR
    let mut sum: i64 = n + big[1] + p.a + p.b
    unsafe {
        let t: *mut i64 = TABLE as *mut i64
        sum = sum + *t + *(t + 1i64)
        let ps: *mut i64 = PAIRS as *mut i64
        sum = sum + *ps + *(ps + 1i64) + *(ps + 2i64) + *(ps + 3i64)
        let q: *mut i64 = P as *mut i64
        sum = sum + *q + *(q + 1i64)
        let ne: *mut i64 = NESTED as *mut i64
        sum = sum + *ne + *(ne + 1i64) + *(ne + 2i64) + *(ne + 3i64)
        let rp: *mut u8 = REP as *mut u8
        sum = sum + (*(rp + 3i64) as i64)
        let zp: *mut u8 = ZERO as *mut u8
        sum = sum + (*(zp + 7i64) as i64)
        let bp: *mut bool = BOOLS as *mut bool
        if *bp { sum = sum + 1i64 }
        let cp: *mut char = CHARS as *mut char
        if *cp == 'a' { sum = sum + 1i64 }
        let fp: *mut f64 = FLOATS as *mut f64
        if *fp == 1.5 { sum = sum + 1i64 }
    }
    if sum == 94i64 { return 0i64 }
    return 1i64
}
"#;

#[test]
fn const_and_static_aggregate_values_run() {
    let src = source("const_static_good.man", GOOD);
    let home = target_home("good");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "const/static 常量程序应成功（期望 sum==94）：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn static_aggregate_globals_emit_constant_initializers() {
    let src = source(
        "const_static_ir.man",
        r#"
struct Pair { a: i64, b: i64 }

static TABLE: [i64; 2] = [5i64, 20i64]
static P: Pair = Pair(7i64, 9i64)
static mut REP: [u8; 4] = [7u8; 4]
static mut ZERO: [u8; 8] = [0u8; 8]
static mut BYTES: [u8; 4] = [0; 4]
static mut PTR: *mut u8 = 0

fn main() i64 {
    return 0
}
"#,
    );
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok, "--emit-ir 应成功：{ir}");
    assert!(
        ir.contains("@TABLE = internal constant [2 x i64] [i64 5, i64 20]"),
        "static 数组常量初始值 IR 不符：\n{ir}"
    );
    assert!(
        ir.contains("@P = internal constant %struct.") && ir.contains("{ i64 7, i64 9 }"),
        "static 结构体常量初始值 IR 不符：\n{ir}"
    );
    assert!(
        ir.contains("@REP = internal global [4 x i8] [i8 7, i8 7, i8 7, i8 7]"),
        "非零重复数组初始化 IR 不符：\n{ir}"
    );
    assert!(
        ir.contains("@ZERO = internal global [8 x i8] zeroinitializer"),
        "零数组应走 zeroinitializer：\n{ir}"
    );
    assert!(
        ir.contains("@BYTES = internal global [4 x i8] zeroinitializer"),
        "期望类型应把 `[0; 4]` 的 0 落位成 u8（且零值走 zeroinitializer）：\n{ir}"
    );
    assert!(
        ir.contains("@PTR = internal global ptr zeroinitializer"),
        "`static mut P: *mut u8 = 0` 应仍是零初始化指针：\n{ir}"
    );
}

#[test]
fn static_initializer_is_type_checked() {
    let src = source(
        "static_bad_type.man",
        "static X: i64 = true\nfn main() i64 {\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`static X: i64 = true` 应被类型检查拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("static 初值需要 `i64`"),
        "错误码/消息不对：{stderr}"
    );
}

#[test]
fn const_read_type_mismatch_is_checked() {
    let src = source(
        "const_read_type.man",
        "const N: i64 = 5\nfn main() i64 {\n    let x: i32 = N\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`let x: i32 = N`（N: i64）应被拒绝");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("`x` 的初始值需要 `i32`"),
        "错误码/消息不对：{stderr}"
    );
}

#[test]
fn const_cycle_is_reported() {
    let src = source(
        "const_cycle.man",
        "const A: i64 = B\nconst B: i64 = A\nfn main() i64 {\n    return A\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "const 循环引用应报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("循环引用"),
        "错误码/消息不对：{stderr}"
    );
}

#[test]
fn non_constant_initializers_are_rejected() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "const_call_init.man",
            "fn foo() i64 {\n    return 1\n}\nconst N: i64 = foo()\nfn main() i64 {\n    return N\n}\n",
            "函数调用不是常量",
        ),
        (
            "static_call_init.man",
            "fn foo() i64 {\n    return 1\n}\nstatic X: i64 = foo()\nfn main() i64 {\n    return 0\n}\n",
            "函数调用不是常量",
        ),
        (
            "const_nan_cast_init.man",
            "const N: i64 = (0.0 / 0.0) as i64\nfn main() i64 {\n    return 0\n}\n",
            "NaN/无穷大",
        ),
        (
            "const_nonzero_ptr_cast_init.man",
            "const P: *mut u8 = 1i64 as *mut u8\nfn main() i64 {\n    return 0\n}\n",
            "非零整数→指针",
        ),
        (
            "const_pointer_read.man",
            "const P: *mut u8 = 0i64 as *mut u8\nfn main() i64 {\n    let p: *mut u8 = P\n    return 0\n}\n",
            "目前不能在函数体里读取",
        ),
    ];
    for (name, text, needle) in cases {
        let src = source(name, text);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains(needle),
            "{name} 错误码/消息不对（想要 {needle}）：{stderr}"
        );
    }
}
