//! GL-11a 主线 R14（2026-12-19）：GAP-03/GL-04a **字段级 / 部分 move**。
//!
//! 背景：此前 move 只跟踪局部根——`let a = p.s` 把整个 `p` 标成 moved：
//! - 剩余字段 `p.x` 不再自动 Drop → String 泄漏；
//! - `let a = p.s; let b = p.x` 被误报 `E-USE-AFTER-MOVE`。
//!
//! R14：`l-mir` 的 `moved` 改为（局部根 + 字段路径）并递归 Drop 剩余字段（逆声明序）；
//! `l-borrow` move_check 同步为路径感知：字段可独立 move、移走字段后再用报
//! `E-USE-AFTER-MOVE`、部分 move 后整体 move/drop 报 `E-USE-AFTER-MOVE`、同字段重复 move
//! 报 `E-USE-AFTER-MOVE`；字段可重新初始化（`p.s = new`）；显式 `drop(p.s)` 仍是 v1 边界
//! （`E-DROP-REF`：drop 只接受直接局部变量）；非 Field 投影（下标/解引用）退化为根（保守）。
//! 根级 move 规则不变（`let q = p`、`drop(s); drop(s)` 等既有回归保留）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-field-moves-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-field-moves-home-{tag}"));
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

/// 部分 move 后，剩余字段仍被正确 Drop（MIR 里是 `drop(_1.x)` / 嵌套 `drop(_1.i.b)`，不再整根跳过）。
const PARTIAL_DROP_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    s: String,
    x: String,
}

struct Inner {
    a: String,
    b: String,
}

struct Outer {
    i: Inner,
    z: String,
}

fn main() i64 {
    // 只移走 s：调用方接管 a；p.x 仍必须在作用域末 Drop（不能整根跳过、也不能整根 Drop）。
    let p = Pair(string_new(), string_new())
    let a = p.s
    drop(a)

    // 嵌套：移走 o.i.a；剩余 o.z 与 o.i.b 仍 Drop（逆声明序）。
    let o = Outer(Inner(string_new(), string_new()), string_new())
    let x = o.i.a
    drop(x)
    return 0i64
}
"#;

#[test]
fn partial_field_move_drops_remaining_fields() {
    let src = source("partial_drop.man", PARTIAL_DROP_SRC);
    let home = target_home("drops");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");

    let (mir_exit, mir, mir_err) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(mir_exit, Some(0), "--emit-mir 应通过：{mir_err}");
    // p：只 Drop 剩余字段 x，不再 Drop 整根 _1。
    assert!(mir.contains("drop(_1.x)"), "应 Drop 剩余字段 p.x：\n{mir}");
    assert!(
        !mir.contains("drop(_1)"),
        "部分 move 后不应再整根 Drop p：\n{mir}"
    );
    // o：剩余 z 与 i.b 逆声明序 Drop；不整根 Drop。
    assert!(mir.contains("drop(_6.z)"), "应 Drop o.z：\n{mir}");
    assert!(mir.contains("drop(_6.i.b)"), "应 Drop o.i.b：\n{mir}");
    assert!(
        !mir.contains("drop(_6)"),
        "部分 move 后不应再整根 Drop o：\n{mir}"
    );
    assert!(!mir.contains("drop(_6.i)"), "不应整根 Drop o.i：\n{mir}");

    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "运行应返回 0：stdout={out} stderr={err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// 两个字段独立移走、字段重新初始化、按值传参移走字段、Copy 字段按值调用不搬根。
const INDEPENDENT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    s: String,
    x: String,
}

struct Mix {
    s: String,
    n: i64,
}

fn take(s: String) i64 {
    return 1i64
}

fn takei(n: i64) i64 {
    return n
}

fn main() i64 {
    // 两个字段可独立移走（此前第二个字段会误报 E-USE-AFTER-MOVE）。
    let p = Pair(string_new(), string_new())
    let a = p.s
    let b = p.x
    drop(a)
    drop(b)

    // 字段移走后重新初始化，再移走新值。
    let mut q = Pair(string_new(), string_new())
    let c = q.s
    q.s = string_new()
    let d = q.s
    drop(c)
    drop(d)

    // 按值传参移走字段：剩余字段仍 Drop。
    let r = Pair(string_new(), string_new())
    let n = take(r.s)
    // Copy 字段（i64）按值传参：不把根 m 标 moved（m.s 仍正常 Drop）。
    let m = Mix(string_new(), 7i64)
    let v = takei(m.n)
    let w = m.n
    if n != 1i64 || v != 7i64 || w != 7i64 {
        return 1i64
    }
    return 0i64
}
"#;

#[test]
fn independent_field_moves_reinit_and_copy_field_calls_run() {
    let src = source("independent.man", INDEPENDENT_SRC);
    let home = target_home("indep");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");

    let (mir_exit, mir, mir_err) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(mir_exit, Some(0), "--emit-mir 应通过：{mir_err}");
    // 两个字段都移走后，p 不再有任何 Drop；q 重新初始化 s 后再移走 → 只剩 q.x；
    // r 只 Drop 剩余 x；m 的 s 仍 Drop（Copy 字段按值传参不搬根）。
    assert!(
        !mir.contains("drop(_1)"),
        "p 两字段都移走后不应整根 Drop：\n{mir}"
    );
    assert!(
        mir.contains("drop(_8.x)"),
        "q 应只 Drop 剩余字段 q.x：\n{mir}"
    );
    // GAP-03 新批 R7：`q.s = new` 重赋值经临时局部（RHS 先求值）→ 之后 r/m 的 MIR 局部编号后移
    // （r=_16、m=_20；q 仍 _8）。断言按 R7 后编号，并补「r 不整根 drop」。
    assert!(
        mir.contains("drop(_16.x)"),
        "r 应 Drop 剩余字段 r.x：\n{mir}"
    );
    assert!(
        !mir.contains("drop(_16)"),
        "r 只移走 s，不应整根 Drop r：\n{mir}"
    );
    assert!(
        mir.contains("drop(_20)"),
        "m 的 s 仍应整根 Drop（Copy 字段按值传参不搬根）：\n{mir}"
    );

    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "运行应返回 0：stdout={out} stderr={err}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn field_move_boundaries_are_diagnostics() {
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "same_field_twice.man",
            "struct Pair {\n    s: String,\n    x: String,\n}\nfn main() i64 {\n    let p = Pair(string_new(), string_new())\n    let a = p.s\n    let b = p.s\n    drop(a)\n    drop(b)\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "whole_after_partial.man",
            "struct Pair {\n    s: String,\n    x: String,\n}\nfn main() i64 {\n    let p = Pair(string_new(), string_new())\n    let a = p.s\n    let q = p\n    drop(a)\n    drop(q)\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "drop_whole_after_partial.man",
            "struct Pair {\n    s: String,\n    x: String,\n}\nfn main() i64 {\n    let p = Pair(string_new(), string_new())\n    let a = p.s\n    drop(a)\n    drop(p)\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "use_moved_field.man",
            "struct Pair {\n    s: String,\n    x: String,\n}\nfn main() i64 {\n    let p = Pair(string_new(), string_new())\n    let a = p.s\n    drop(a)\n    let b = p.s\n    drop(b)\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            // B10-R6（GL-04a）：`drop(p.s)` 自有聚合字段；B11-R2 临时字段/整体；2027-01-01 起自有数组**字面量**
            // 下标元素字段 `drop(a[0].s)` 允许（见 drop_frontend::drop_array_elements_b13r14）；动态/const 名下标仍拒。
            "drop_index_dynamic_unsupported.man",
            "struct Pair {\n    s: String,\n    x: String,\n}\nfn main() i64 {\n    let i: usize = 0usize\n    let a: [Pair; 1] = [Pair(string_new(), string_new())]\n    drop(a[i].s)\n    return 0i64\n}\n",
            "E-DROP-REF",
            "自有数组的常量下标元素",
        ),
        (
            "double_drop_moved_field.man",
            "struct Pair {\n    s: String,\n    x: String,\n}\nfn main() i64 {\n    let p = Pair(string_new(), string_new())\n    let a = p.s\n    drop(a)\n    drop(a)\n    return 0i64\n}\n",
            "E-DOUBLE-DROP",
            "被重复 drop",
        ),
        (
            "double_drop_root.man",
            "fn main() i64 {\n    let s = string_new()\n    drop(s)\n    drop(s)\n    return 0i64\n}\n",
            "E-DOUBLE-DROP",
            "被重复 drop",
        ),
    ];
    let home = target_home("neg");
    for (name, body, code, needle) in cases {
        let src = source(name, body);
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 应含「{needle}」：{err}");
    }
}
