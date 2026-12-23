//! GL-11a 主线 R13 / 修复 AI 277 交主线缺口①、②（2026-12-19）：
//! `&dyn Trait` 存进结构体字段/枚举 payload + `Vec<&dyn Trait>` 元素直接方法调用。
//!
//! - 缺口①：trait 名/签名登记（`resolve_traits`）此前在填字段/枚举 payload **之后**才做 →
//!   `struct H { op: &dyn Op }`、`enum E { A(&dyn Op) }`、`Option<&dyn Op>` payload 报
//!   `E-TYPE-UNKNOWN：找不到 trait Op`（形参/局部正常）。R13 把 `resolve_traits` 前移到
//!   predeclare 之后、填字段之前（含前向 trait 声明：结构体先于 trait 声明也可用）。
//! - 缺口②：`Vec<&dyn Trait>` 的 `v[0].run(1)` 误报 `E-DOUBLE-DROP`。根因：动态分派
//!   `Callee::Dyn` 的第一个实参是 lowering 从接收者胖指针取出的 data 指针（借用），
//!   move_check 把它当用户函数 owned 实参 → 把根 `v` 标成 moved → 函数末 `drop(v)` 假阳性。
//!   R13 在 move_check 里对 `Callee::Dyn` 的 arg0 只做 `check_operand`（不标 move），
//!   其余实参仍按 owned move 处理；真正的显式 double drop 仍报 `E-DOUBLE-DROP`。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-dyn-storage-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-dyn-storage-home-{tag}"));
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

const FIELDS_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

// 前向：结构体/枚举写在使用它们的 trait 之前（R13 前会 E-TYPE-UNKNOWN）。
struct Holder {
    op: &dyn Op,
}

enum E {
    A(&dyn Op),
    B,
}

enum EO {
    O(Option<&dyn Op>),
    N,
}

struct NamedHolder {
    n: &dyn Named,
}

trait Op {
    fn run(&self, x: i64) i64
}

trait Named {
    fn name(&self) i64
}

struct Counter {
    v: i64,
}

impl Counter {
    fn new(v: i64) Counter {
        return Counter(v)
    }
}

impl Op for Counter {
    fn run(&self, x: i64) i64 {
        return self.v + x
    }
}

impl Named for Counter {
    fn name(&self) i64 {
        return 42i64
    }
}

fn main() i64 {
    let c = Counter::new(5)
    let d: &dyn Op = &c as &dyn Op
    let h = Holder(&c as &dyn Op)
    if h.op.run(1) != 6i64 {
        return 1i64
    }
    let e = E::A(&c as &dyn Op)
    let r = match e {
        E::A(op) => op.run(2),
        E::B => 0i64,
    }
    if r != 7i64 {
        return 2i64
    }
    let eo = EO::O(Option::Some(d))
    let or = match eo {
        EO::O(o) => match o {
            Option::Some(op) => op.run(3),
            Option::None => 0i64,
        },
        EO::N => 0i64,
    }
    if or != 8i64 {
        return 3i64
    }
    let n = NamedHolder(&c as &dyn Named)
    if n.n.name() != 42i64 {
        return 4i64
    }
    return 0i64
}
"#;

const VEC_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

trait Op {
    fn run(&self, x: i64) i64
}

struct Counter {
    v: i64,
}

impl Op for Counter {
    fn run(&self, x: i64) i64 {
        return self.v + x
    }
}

fn main() i64 {
    let c = Counter(5)
    let d: &dyn Op = &c as &dyn Op
    let mut v: Vec<&dyn Op> = vec_new()
    vec_push(v, d)
    vec_push(v, &c as &dyn Op)
    // 缺口②：元素上直接方法调用（不再误报 E-DOUBLE-DROP）。
    let a = v[0].run(1i64)
    let b = v[1].run(10i64)
    if a + b != 21i64 {
        return 1i64
    }
    // 先取出元素再调用（原本就可用的规避写法）仍可用。
    let r = v[0]
    if r.run(2i64) != 7i64 {
        return 2i64
    }
    if vec_len(v) != 2usize {
        return 3i64
    }
    return 0i64
}
"#;

#[test]
fn dyn_trait_fields_payloads_and_forward_trait_decl_run() {
    let src = source("dyn_fields.man", FIELDS_SRC);
    let home = target_home("fields");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "结构体字段/枚举 payload 里的 &dyn Trait 应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn vec_dyn_trait_element_method_calls_run() {
    let src = source("dyn_vec.man", VEC_SRC);
    let home = target_home("vec");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(
        exit,
        Some(0),
        "Vec<&dyn Trait> 元素方法调用不应再误报 E-DOUBLE-DROP：stdout={out} stderr={err}"
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Vec<&dyn Trait> 元素方法调用应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn real_double_drop_is_still_rejected() {
    let src = source(
        "real_double_drop.man",
        "fn main() i64 {\n    let s = string_new()\n    drop(s)\n    drop(s)\n    return 0i64\n}\n",
    );
    let home = target_home("neg");
    let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(1), "显式重复 drop 仍应报错（exit 1）：{err}");
    assert!(err.contains("E-DOUBLE-DROP"), "应含 E-DOUBLE-DROP：{err}");
    assert!(err.contains("被重复 drop"), "应含「被重复 drop」：{err}");
}
