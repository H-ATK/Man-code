//! 2027-01-02 GL-04f 余项：`match` 的元组 / 元组结构体 / 结构体 / Box 不可反驳解构模式语义。
//!
//! 归约（resolve 去糖，不新增源语法）：scrutinee 求值一次 → 合成临时（元组临时名带元数 →
//! checker 校验元数/类型）→ 每臂按 `let` 解构展开绑定（嵌套/`mut`/`_`/`字段: 模式`）→
//! 带守卫的臂 `match guard { true => body, _ => 后续分支 }`。守卫失败继续后续分支时后续分支会
//! 重读同一临时，因此带守卫臂的绑定要求 Copy/纯数据（`E-UNSUPPORTED`）；第一个无守卫的
//! 不可反驳分支总是命中（终止臂），其后分支不可达；全带守卫无兜底 → `E-MATCH-NON-EXHAUSTIVE`。
//! 与变体/字面量模式混用 → `E-TYPE-MISMATCH`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-match-pat-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-match-pat-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_env(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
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

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn program(body: &str) -> String {
    format!("{HDR}{body}")
}

/// 正例：元组/嵌套元组/元组结构体/具名结构体（简写、重命名、`字段: _`、嵌套结构体/元组结构体）/
/// Box 模式/守卫链（多个带守卫臂 + `_` 兜底；`_` 守卫在前）/终止臂后不可达臂/match 值位置/
/// `if let`/`while let` 解构与守卫；`--run` exit 0（无双重 free/析构正确）。
#[test]
fn match_destructure_patterns_run() {
    const SRC: &str = r#"struct Inner { a: i64, b: i64 }
struct Outer { inner: Inner, k: i64 }
struct P(i64, String)
struct W { p: P, n: i64 }
struct S { x: i64, y: String }

fn add(a: i64, b: i64) i64 { return a + b }

fn tuple_match(t: (i64, i64)) i64 {
    return match t { (a, b) => a + b }
}

fn nested_tuple(t: ((i64, i64), i64)) i64 {
    return match t { ((a, b), c) => a * 100i64 + b * 10i64 + c }
}

fn tuple_wild(t: (i64, i64)) i64 {
    return match t { (a, _) => a }
}

fn owned_tuple(t: (String, i64)) i64 {
    return match t { (s, x) => string_len(s) as i64 + x }
}

fn tuple_struct(p: P) i64 {
    return match p { P(a, b) => a + string_len(b) as i64 }
}

fn named_struct(s: S) i64 {
    return match s { S { x, y } => x + string_len(y) as i64 }
}

fn renamed(s: S) i64 {
    return match s { S { x: v, y: w } => v * 10i64 + string_len(w) as i64 }
}

fn wild_field(s: S) i64 {
    return match s { S { x, y: _ } => x }
}

fn nested_struct(o: Outer) i64 {
    return match o { Outer { inner: Inner { a, b }, k } => a * 100i64 + b * 10i64 + k }
}

fn nested_tuple_struct(w: W) i64 {
    return match w { W { p: P(a, b), n } => a * 100i64 + string_len(b) as i64 * 10i64 + n }
}

fn box_match(b: Box<(i64, i64)>) i64 {
    return match b { Box((a, c)) => a * 10i64 + c }
}

fn guard_chain(x: i64) i64 {
    return match (x, 3i64) {
        (a, b) if a > 10i64 => 1i64,
        (a, b) if b < 10i64 => 2i64,
        _ => 3i64,
    }
}

fn guarded_multi(a0: i64, b0: i64) i64 {
    return match (a0, b0) {
        (a, b) if a > b => a - b,
        (a, b) if a == b => 100i64,
        (_, b) => b,
    }
}

fn wild_guard(flag: bool) i64 {
    return match (4i64, 5i64) {
        _ if flag => 100i64,
        (a, b) => a + b,
    }
}

fn unreachable_after_terminal() i64 {
    return match (1i64, 2i64) {
        (a, b) => a + b,
        _ => 99i64,
    }
}

fn value_positions() i64 {
    let v: i64 = match (1i64, 2i64) { (a, b) => a + b }
    if v != 3i64 { return 1i64 }
    let y: i64 = add(match (2i64, 3i64) { (a, b) => a * b }, 1i64)
    if y != 7i64 { return 2i64 }
    let tp: (i64, i64) = (match (4i64, 5i64) { (a, b) => a + b }, 9i64)
    if tp.0 != 9i64 || tp.1 != 9i64 { return 3i64 }
    return 0i64
}

fn iflet_tuple(t: (i64, i64)) i64 {
    if let (a, b) = t {
        return a + b
    }
    return 99i64
}

fn iflet_guard(x: i64) i64 {
    if let (a, b) = (x, 2i64) if a > 1i64 {
        return a + b
    }
    return 0i64
}

fn while_destructure() i64 {
    let mut i: i64 = 0i64
    let mut sum: i64 = 0i64
    while let (a, _b) = (i, 10i64) if i < 3i64 {
        sum = sum + a
        i = i + 1i64
    }
    return sum
}

const fn const_match() i64 {
    let t: (i64, i64) = (2i64, 3i64)
    return match t { (a, b) => a + b }
}
const CONST_K: i64 = const_match()

fn ref_tuple(t: &(i64, i64)) i64 {
    return match t { (a, b) => a + b }
}

fn main() i64 {
    if tuple_match((1i64, 2i64)) != 3i64 { return 1i64 }
    if nested_tuple(((1i64, 2i64), 3i64)) != 123i64 { return 2i64 }
    if tuple_wild((7i64, 8i64)) != 7i64 { return 3i64 }
    if owned_tuple((string_from("abc"), 4i64)) != 7i64 { return 4i64 }
    if tuple_struct(P(5i64, string_from("de"))) != 7i64 { return 5i64 }
    if named_struct(S(1i64, string_from("fgh"))) != 4i64 { return 6i64 }
    if renamed(S(2i64, string_from("ij"))) != 22i64 { return 7i64 }
    if wild_field(S(9i64, string_from("kl"))) != 9i64 { return 8i64 }
    if nested_struct(Outer(Inner(3i64, 4i64), 5i64)) != 345i64 { return 9i64 }
    if nested_tuple_struct(W(P(6i64, string_from("mn")), 7i64)) != 627i64 { return 10i64 }
    if box_match(box_new((2i64, 3i64))) != 23i64 { return 11i64 }
    if guard_chain(5i64) != 2i64 { return 12i64 }
    if guard_chain(20i64) != 1i64 { return 13i64 }
    if guarded_multi(9i64, 4i64) != 5i64 { return 14i64 }
    if guarded_multi(4i64, 4i64) != 100i64 { return 15i64 }
    if guarded_multi(1i64, 4i64) != 4i64 { return 16i64 }
    if wild_guard(true) != 100i64 { return 17i64 }
    if wild_guard(false) != 9i64 { return 18i64 }
    if unreachable_after_terminal() != 3i64 { return 19i64 }
    if value_positions() != 0i64 { return 20i64 }
    if iflet_tuple((2i64, 3i64)) != 5i64 { return 21i64 }
    if iflet_guard(5i64) != 7i64 { return 22i64 }
    if iflet_guard(0i64) != 0i64 { return 23i64 }
    if while_destructure() != 3i64 { return 24i64 }
    let b: Box<S> = box_new(S(8i64, string_from("op")))
    let boxed: i64 = match b { Box(S { x, y }) => x + string_len(y) as i64 }
    if boxed != 10i64 { return 25i64 }
    if CONST_K != 5i64 { return 26i64 }
    if const_match() != 5i64 { return 27i64 }
    let r: (i64, i64) = (10i64, 20i64)
    if ref_tuple(&r) != 30i64 { return 28i64 }
    return 0i64
}"#;
    let home = target_home("run");
    let src = source("run", "match_pat_pos.man", &program(SRC));
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--check", sp]);
    assert_eq!(c, Some(0), "match 解构模式应通过 --check：{out}{err}");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(c, Some(0), "match 解构模式程序应 exit 0：{out}{err}");
}

/// 负例：元数/非元组/未知结构体/未知字段/缺失字段/语法错配/守卫无兜底/与可反驳模式混用/
/// 守卫臂 owned 绑定/同作用域重复绑定/解构后源再用。
#[test]
fn match_destructure_patterns_diagnostics() {
    let home = target_home("neg");
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "tuple_arity",
            program("fn main() i64 {\n    let t: (i64, i64) = (1i64, 2i64)\n    return match t { (a,) => a }\n}\n"),
            "E-TYPE-MISMATCH",
            "元组模式有 1 项，却匹配 `(i64, i64)`（2 项）",
        ),
        (
            "non_tuple",
            program("fn main() i64 {\n    return match 5i64 { (a, b) => a + b }\n}\n"),
            "E-TYPE-MISMATCH",
            "元组模式（2 项）需要元组值/元组结构体",
        ),
        (
            "unknown_struct",
            program("fn main() i64 {\n    return match 1i64 { Q { x } => x }\n}\n"),
            "E-UNSUPPORTED",
            "结构体模式 `Q` 需要非泛型具体 struct 定义",
        ),
        (
            "unknown_field",
            program("struct S { x: i64, y: i64 }\nfn main() i64 {\n    return match S(1i64, 2i64) { S { x, z } => x + z }\n}\n"),
            "E-FIELD-UNKNOWN",
            "结构体 `S` 没有字段 `z`",
        ),
        (
            "missing_field",
            program("struct S { x: i64, y: i64 }\nfn main() i64 {\n    return match S(1i64, 2i64) { S { x } => x }\n}\n"),
            "E-TYPE-MISMATCH",
            "模式完整列出需 2 个",
        ),
        (
            "tuple_syntax_on_named",
            program("struct S { x: i64, y: i64 }\nfn main() i64 {\n    return match S(1i64, 2i64) { S(x, y) => x + y }\n}\n"),
            "E-TYPE-MISMATCH",
            "`S` 不是元组结构体",
        ),
        (
            "named_syntax_on_tuple",
            program("struct P(i64, i64)\nfn main() i64 {\n    return match P(1i64, 2i64) { P { a, b } => a }\n}\n"),
            "E-TYPE-MISMATCH",
            "`P` 是元组结构体",
        ),
        (
            "guarded_no_fallback",
            program("fn main() i64 {\n    return match (1i64, 2i64) { (a, b) if a > 0i64 => a }\n}\n"),
            "E-MATCH-NON-EXHAUSTIVE",
            "必须以一条无守卫的不可反驳分支兜底",
        ),
        (
            "mixed_variant",
            program("enum E { A, B }\nfn main() i64 {\n    return match (1i64, 2i64) { (a, b) => a, E::A => 0i64 }\n}\n"),
            "E-TYPE-MISMATCH",
            "只能与不可反驳模式",
        ),
        (
            "mixed_literal",
            program("fn main() i64 {\n    return match (1i64, 2i64) { (a, b) => a, true => 0i64 }\n}\n"),
            "E-TYPE-MISMATCH",
            "只能与不可反驳模式",
        ),
        (
            "guarded_owned_binding",
            program("fn main() i64 {\n    let t: (String, i64) = (string_from(\"ab\"), 1i64)\n    return match t { (s, x) if x > 0i64 => string_len(s) as i64, _ => 0i64 }\n}\n"),
            "E-UNSUPPORTED",
            "带守卫的解构 `match` 分支暂不支持绑定 owned/非 Copy 值",
        ),
        (
            "duplicate_binding",
            program("struct S { x: i64, y: i64 }\nfn main() i64 {\n    return match S(1i64, 2i64) { S { x: a, y: a } => a }\n}\n"),
            "E-RESOLVE-DUPLICATE",
            "同一个作用域里重复定义 `a`",
        ),
        (
            "use_after_move",
            program("fn main() i64 {\n    let t: (String, i64) = (string_from(\"ab\"), 1i64)\n    let n: i64 = match t { (s, x) => string_len(s) as i64 + x }\n    if n != 3i64 { return 1i64 }\n    return t.1\n}\n"),
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
    ];
    for (tag, text, code, needle) in cases {
        let src = source("neg", &format!("{tag}.man"), &text);
        let (c, out, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{out}{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应报 {code} +「{needle}」：{err}"
        );
    }
}
