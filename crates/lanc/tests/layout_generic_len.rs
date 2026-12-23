//! GL-11a 主线 R10（2026-12-19）：数组长度/长度上下文里的**内建泛型布局**收口。
//!
//! R9 的 `ensure_nominal_ready` 只认 `type_names` 里的用户名义类型；内建泛型枚举实例
//! （`Option<T>`/`Result<T,E>`）不在 `type_names`，且布局是实例化时缓存的 → 在结构体字段长度里
//! `size_of::<Option<After>>()` 会报「无法确定」或读到 After 未填/未刷新时的旧布局。R10 修：
//! 访问到的内建泛型实例与用户名义类型一起按值 DFS + refresh 到稳定。
//!
//! 覆盖：
//! - `size_of::<Option<i64>>()`/`Result<i64, u8>`/`Option<After>`/`Result<After, u8>`/`Option<[After; 2]>`/
//!   `Option<Vec<u8>>`/`Option<Option<i64>>`/`Option<Regs>`/`Result<Regs, u8>` 直接作数组长度；
//! - 前向引用：`FwdOpt { a: [u8; size_of::<Option<After>>()] }`、`FwdResult`、`FwdArrOpt` 写在 `After` 前；
//! - 枚举载荷里的布局长度（`enum E { A([u8; size_of::<After>()]), B(u64) }` 写在 `After` 前）；
//! - 重复次数 `[0u8; size_of::<Regs>()]`、`[1u8; align_of::<Regs>()]`、`[7u8; offset_of(Regs, data)]`；
//! - `const N: usize = size_of::<Option<After>>()` 作字段长度（写在 `After` 前）；
//! - 边界：`Option<SelfRef>`/`Result<SelfRef, u8>`/枚举自引用 → `E-UNSUPPORTED`「无法确定」；
//!   `Option<Missing>` → `E-TYPE-UNKNOWN`；`offset_of(Option<i64>, …)` → `E-UNSUPPORTED`「必须是结构体」。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-layout-generic-len-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-layout-generic-len-home-{tag}"));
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

const GENERIC_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct FwdOpt {
    a: [u8; size_of::<Option<After>>()],
}

struct FwdResult {
    a: [u8; size_of::<Result<After, u8>>()],
}

struct FwdArrOpt {
    a: [u8; size_of::<Option<[After; 2]>>()],
}

struct After {
    v: u64,
}

struct Regs {
    ctrl: u32,
    status: u32,
    data: u64,
}

struct Buf {
    a: [u8; size_of::<Option<i64>>()],
    b: [u8; size_of::<Result<i64, u8>>()],
    c: [u8; size_of::<Option<Vec<u8>>>()],
}

const _: () = assert(size_of::<Option<i64>>() == 16)
const _: () = assert(size_of::<Result<i64, u8>>() == 16)
const _: () = assert(size_of::<Option<After>>() == 16)
const _: () = assert(size_of::<Result<After, u8>>() == 16)
const _: () = assert(size_of::<Option<[After; 2]>>() == 24)
const _: () = assert(size_of::<Option<Vec<u8>>>() == 32)
const _: () = assert(size_of::<Option<Option<i64>>>() == 24)
const _: () = assert(size_of::<Option<Regs>>() == 24)
const _: () = assert(size_of::<Result<Regs, u8>>() == 24)
const _: () = assert(size_of::<FwdOpt>() == 16)
const _: () = assert(size_of::<FwdResult>() == 16)
const _: () = assert(size_of::<FwdArrOpt>() == 24)
const _: () = assert(size_of::<Buf>() == 64)

fn main() i64 {
    let a: [u8; size_of::<Option<After>>()] = [0u8; 16]
    let b: [u8; size_of::<Result<Regs, u8>>()] = [0u8; 24]
    let c: [u8; size_of::<Option<Option<i64>>>()] = [0u8; 24]
    if a[0] != 0u8 || b[0] != 0u8 || c[0] != 0u8 { return 1i64 }
    return 0i64
}
"#;

const REPEAT_ENUM_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Regs {
    ctrl: u32,
    status: u32,
    data: u64,
}

const N: usize = size_of::<Option<After>>()

// 枚举载荷长度引用后面才声明的 After（前向引用）；载荷含 u64 使 align=8、size=16。
enum E {
    A([u8; size_of::<After>()]),
    B(u64),
}

struct ConstOptBuf {
    a: [u8; N],
    b: [u8; N - 8],
}

struct After {
    v: u64,
}

static mut SBUF: [u8; align_of::<Regs>()] = [0u8; align_of::<Regs>()]

const _: () = assert(N == 16)
const _: () = assert(size_of::<ConstOptBuf>() == 24)
const _: () = assert(size_of::<Option<After>>() == 16)
const _: () = assert(size_of::<E>() == 16)
const _: () = assert(align_of::<E>() == 8)

fn main() i64 {
    let z: [u8; size_of::<Regs>()] = [0u8; size_of::<Regs>()]
    let o: [u8; align_of::<Regs>()] = [1u8; align_of::<Regs>()]
    let q: [u8; offset_of(Regs, data)] = [7u8; offset_of(Regs, data)]
    if z[0] != 0u8 || o[0] != 1u8 || q[0] != 7u8 { return 1i64 }
    if size_of::<[u8; 0]>() != 0 { return 2i64 }
    unsafe {
        if (*SBUF)[0] != 0u8 { return 3i64 }
    }
    return 0i64
}
"#;

#[test]
fn builtin_generic_layouts_in_array_lengths_run() {
    let src = source("layout_generic.man", GENERIC_SRC);
    let home = target_home("generic");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "内建泛型布局长度应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn generic_layout_in_repeat_enum_and_const_lengths_run() {
    let src = source("layout_generic_repeat.man", REPEAT_ENUM_SRC);
    let home = target_home("repeat");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "重复次数/枚举载荷/const 泛型长度应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn generic_layout_in_len_boundaries_are_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "self_option.man",
            "struct SelfRef {\n    a: [u8; size_of::<Option<SelfRef>>()],\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "无法确定",
        ),
        (
            "self_result.man",
            "struct SelfRef {\n    a: [u8; size_of::<Result<SelfRef, u8>>()],\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "无法确定",
        ),
        (
            "self_enum.man",
            "enum E {\n    A([u8; size_of::<E>()]),\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "无法确定",
        ),
        (
            "option_unknown.man",
            "struct S {\n    a: [u8; size_of::<Option<Missing>>()],\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-UNKNOWN",
            "Missing",
        ),
        (
            "offset_on_option.man",
            "struct S {\n    a: [u8; offset_of(Option<i64>, x)],\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "必须是结构体",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}
