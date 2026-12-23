//! GAP-03 主线 R30（2026-12-19）：**移动即写**——移动进调用实参/聚合构造/`box_new`/`vec_push` 等
//! owned 值的移动点，与活跃借用冲突（`E-BORROW-CONFLICT`「无法移动 `s`：它正被 `&s` 借用」）。
//!
//! 背景（R30 前）：borrow 侧只有 `Rvalue::Use(place)`（`let t = s` / `x = s`）与 `drop`/`box_take`/
//! `vec_free` 按移动/写检查；**调用实参 `take(s)`、结构体/数组聚合 `H(s, …)`/`[s, …]`、
//! `box_new(s)`、`vec_push(v, s)`（owned 元素）** 只按共享读检查——`let r=&s; take(s); r` 能绕过
//! 「无法移动」。R30 把这些移动点统一按 **owned 值移动 = 写** 检查（`operand_moves`：根局部
//! `needs_drop`），`return s` 同理；纯数据（`needs_drop=false`）仍按复制读（不受影响）。
//!
//! NLL：借用活到持有者最后一次使用（R23）——最后一次使用之后移动是允许的；未使用/作用域结束的
//! 借用也不拦（`let r=&s; take(s)` 合法）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-move-borrow-{}", std::process::id()))
        .join(tag)
}

fn prepare(tag: &str) -> PathBuf {
    let d = dir(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = dir(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-move-borrow-home-{tag}"));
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

/// 正向：NLL 最后一次使用后移动（调用实参/`H(s,…)`/`vec_push`/`box_new`）；借用未使用即移动；
/// `if` 作用域内借用结束后的移动；字段移动（另一字段借用仍活跃）；一次调用多个 owned 实参；
/// 纯数据 / `Vec<i64>` 推入不受影响。
const MOVE_BORROW_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct H {
    a: String,
    b: String
}

fn take(s: String) {
    drop(s)
}

fn take2(a: String, b: String) {
    drop(a)
    drop(b)
}

fn main() i64 {
    // 1. NLL：借用最后一次使用之后即可移动（调用实参）
    let s1 = string_from("a")
    let r1 = &s1
    let x1: &str = r1 as &str
    if !str_eq(x1, "a") { return 1i64 }
    take(s1)

    // 2. 借用从未使用 → 直接移动
    let s2 = string_from("b")
    let r2 = &s2
    take(s2)

    // 3. if 作用域内借用，离开后移动
    let s3 = string_from("c")
    if true {
        let r3 = &s3
        let x3: &str = r3 as &str
        if !str_eq(x3, "c") { return 3i64 }
    }
    take(s3)

    // 4. 结构体聚合移动：借用结束后
    let s4 = string_from("d")
    let r4 = &s4
    let x4: &str = r4 as &str
    if !str_eq(x4, "d") { return 4i64 }
    let h = H(s4, string_from("e"))
    drop(h)

    // 5. 字段移动：借用另一个字段仍活跃
    let h2 = H(string_from("x"), string_from("y"))
    let ra = &h2.a
    let sb = h2.b
    let xa: &str = ra as &str
    if !str_eq(xa, "x") { return 5i64 }
    drop(sb)

    // 6. Vec<String> 推入 owned 元素（借用结束后）
    let s6 = string_from("f")
    let r6 = &s6
    let x6: &str = r6 as &str
    if !str_eq(x6, "f") { return 6i64 }
    let mut v: Vec<String> = vec_new()
    vec_push(v, s6)

    // 7. box_new owned 元素（借用结束后）
    let s7 = string_from("g")
    let r7 = &s7
    let x7: &str = r7 as &str
    if !str_eq(x7, "g") { return 7i64 }
    let b: Box<String> = box_new(s7)
    drop(b)

    // 8. 一次调用移动多个 owned 实参（临时值）
    take2(string_from("h"), string_from("i"))

    // 9. 纯数据 / Vec<i64> 仍按复制读（不受移动检查影响）
    let mut vi: Vec<i64> = vec_new()
    vec_push(vi, 1i64)
    vec_push(vi, 2i64)
    let n = vec_len(vi)
    if n != 2usize { return 9i64 }

    return 0i64
}
"#;

#[test]
fn move_after_last_borrow_use_is_allowed() {
    prepare("pos");
    let src = source("pos", "move_borrow_positive.man", MOVE_BORROW_POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "move-borrow 正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负向：移动进调用实参/结构体聚合/数组聚合/`vec_push`/`box_new`、`&mut` 期间、字段移动、
/// 赋值移动——被借用仍活跃时全 `E-BORROW-CONFLICT` +「无法移动 `…`：它正被 `…` 借用」。
#[test]
fn moving_owned_value_while_borrowed_is_rejected() {
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\nstruct H {\n    a: String,\n    b: String\n}\nfn take(s: String) {\n    drop(s)\n}\n";
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "move_call_arg.man",
            "fn f() {\n    let s = string_from(\"a\")\n    let r = &s\n    take(s)\n    let x: &str = r as &str\n    if !str_eq(x, \"a\") { }\n}\n",
            "无法移动 `s`：它正被 `&s` 借用",
        ),
        (
            "move_vec_push_owned.man",
            "fn f() {\n    let s = string_from(\"a\")\n    let r = &s\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, s)\n    let x: &str = r as &str\n    if !str_eq(x, \"a\") { }\n}\n",
            "无法移动 `s`：它正被 `&s` 借用",
        ),
        (
            "move_box_new_owned.man",
            "fn f() {\n    let s = string_from(\"a\")\n    let r = &s\n    let b: Box<String> = box_new(s)\n    let x: &str = r as &str\n    if !str_eq(x, \"a\") { }\n    drop(b)\n}\n",
            "无法移动 `s`：它正被 `&s` 借用",
        ),
        (
            "move_struct_aggregate.man",
            "fn f() {\n    let s = string_from(\"a\")\n    let r = &s\n    let h = H(s, string_from(\"b\"))\n    let x: &str = r as &str\n    if !str_eq(x, \"a\") { }\n    drop(h)\n}\n",
            "无法移动 `s`：它正被 `&s` 借用",
        ),
        (
            "move_array_aggregate.man",
            "fn f() {\n    let s = string_from(\"a\")\n    let r = &s\n    let a: [String; 2] = [s, string_from(\"b\")]\n    let x: &str = r as &str\n    if !str_eq(x, \"a\") { }\n}\n",
            "无法移动 `s`：它正被 `&s` 借用",
        ),
        (
            "move_while_mut_borrowed.man",
            "fn f() {\n    let mut s = string_from(\"a\")\n    let r = &mut s\n    take(s)\n    let x: &str = r as &str\n    if !str_eq(x, \"a\") { }\n}\n",
            "无法移动 `s`：它正被 `&mut s` 借用",
        ),
        (
            "move_assign_while_borrowed.man",
            "fn f() {\n    let s = string_from(\"a\")\n    let mut t = string_from(\"z\")\n    let r = &s\n    t = s\n    let x: &str = r as &str\n    if !str_eq(x, \"a\") { }\n    drop(t)\n}\n",
            "无法移动 `s`：它正被 `&s` 借用",
        ),
        (
            "move_field_whole_borrow.man",
            "fn f() {\n    let h = H(string_from(\"x\"), string_from(\"y\"))\n    let r = &h\n    let sb = h.b\n    let x: &str = (&r.a) as &str\n    if !str_eq(x, \"x\") { }\n    drop(sb)\n}\n",
            "无法移动 `h.b`：它正被 `&h` 借用",
        ),
    ];
    prepare("neg");
    for (name, body, needle) in cases {
        let src = source("neg", name, &format!("{header}{body}"));
        let (exit, _out, err) = run_in(
            &target_home("neg"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应为 E-BORROW-CONFLICT：{err}"
        );
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}

/// B3-R16（GAP-25）：`move_check` 的无环 CFG **单遍（拓扑序）** 快速路径与有环 CFG 旧两遍路径
/// 语义一致——① 直线（DAG）`let t = s; let u = s` → `E-USE-AFTER-MOVE`；② 循环（有回边 → 两遍不动点）
/// 体内 `let t = s` → `E-USE-AFTER-MOVE`（回边把 may-moved 传回循环头）；③ 直线合法移动+析构 → exit 0。
#[test]
fn move_check_dag_and_cyclic_cfg_paths() {
    prepare("cfg");
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let dag_uam = r#"fn main() i64 {
    let s: String = string_from("a")
    let t: String = s
    let u: String = s
    drop(t)
    drop(u)
    return 0i64
}
"#;
    let cyclic_uam = r#"fn main() i64 {
    let mut s: String = string_from("a")
    let mut i: i64 = 0i64
    while i < 2i64 {
        i = i + 1i64
        let t: String = s
        drop(t)
    }
    return 0i64
}
"#;
    let dag_ok = r#"fn main() i64 {
    let t: String = string_from("a")
    drop(t)
    let u: String = string_from("b")
    drop(u)
    return 0i64
}
"#;
    let cases: Vec<(&str, &str, Option<i32>)> = vec![
        ("move_dag_uam.man", dag_uam, Some(1)),
        ("move_cyclic_uam.man", cyclic_uam, Some(1)),
        ("move_dag_ok.man", dag_ok, Some(0)),
    ];
    for (name, body, want) in cases {
        let src = source("cfg", name, &format!("{header}{body}"));
        let (exit, out, err) = run_in(
            &target_home("cfg"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, want, "[{name}] exit 不符：stdout={out} stderr={err}");
        if want == Some(1) {
            assert!(
                err.contains("E-USE-AFTER-MOVE"),
                "[{name}] 应为 E-USE-AFTER-MOVE（DAG 单遍/有环两遍同判）：{err}"
            );
        } else {
            assert!(
                !err.contains("E-USE-AFTER-MOVE"),
                "[{name}] 直线合法移动不应误报：{err}"
            );
        }
    }
}
