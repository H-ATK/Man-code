//! 2027-01-01 GL-04f：`let` 结构体/元组结构体解构——`let S { x, y } = s`、`let P(a, b) = p`。
//!
//! 去糖：`let __man_str$N = e; let x = __man_str$N.x; let a = __man_str$N.0; ...`（复用元组解构的
//! 「临时 + 逐字段 let」模式）。v1 边界：仅**非泛型具体 struct**（查 `struct_asts` 校验类型/字段/arity）；
//! 具名字段 `[mut] 字段名` 或 `字段: 模式`（重命名/嵌套/`字段: _`）**完整列出**（无 `..`）；元组结构体按位置
//! `0..n-1`（可嵌套）；`S(..)`/`P { .. }` 语法错配明确报 `E-TYPE-MISMATCH`；泛型结构体/枚举变体/结构体
//! **match 模式**仍不支持（泛型可用 `let (a, b) = p` 位置解构）。临时以 `$` 命名（用户写不出、不报未使用），
//! 绑定顺序 = 模式顺序，未绑定/剩余字段随临时作用域末析构。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-struct-pat-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-struct-pat-home-{tag}"));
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

/// 正例：`let S { x, y } = s`（具名，字段顺序任意含尾逗号）/ `let P(a, b) = p`（元组结构体，`mut` 元素、`_`、
/// 外层 `let mut P(..)`、嵌套 `let W { inner, k } = w; let P(c, d) = inner`、3 字段 `_` 剩余字段作用域末析构）。
/// `--run` exit 0（无双重 free/析构正确）。
#[test]
fn struct_let_destructure_run() {
    const STRUCT_PAT_SRC: &str = r#"#[panic_handler]
fn on_panic() ! { loop { } }

struct S { x: i64, y: String }
struct P(i64, String)
struct T3(i64, String, String)
struct W { inner: P, k: i64 }
struct TP { pair: (i64, i64), tag: String }
struct BX { boxed: Box<P>, k: i64 }

fn order() i64 {
    let S { y, x } = S(7i64, string_from("gh"))
    if x != 7i64 || string_len(y) != 2usize { return 1i64 }
    return 0i64
}
fn trail() i64 {
    let S { x, y, } = S(11i64, string_from("mn"))
    if x != 11i64 || string_len(y) != 2usize { return 1i64 }
    return 0i64
}

fn main() i64 {
    let s: S = S(1i64, string_from("ab"))
    let S { x, y } = s
    if x != 1i64 || string_len(y) != 2usize { return 1i64 }

    let mut p: P = P(3i64, string_from("cd"))
    let P(mut a, b) = p
    a = a + 1i64
    if a != 4i64 || string_len(b) != 2usize { return 2i64 }

    let P(_, bb) = P(5i64, string_from("ef"))
    if string_len(bb) != 2usize { return 3i64 }

    if order() != 0i64 { return 4i64 }
    if trail() != 0i64 { return 7i64 }

    let w: W = W(P(9i64, string_from("ij")), 10i64)
    let W { inner, k } = w
    let P(c, d) = inner
    if c != 9i64 || string_len(d) != 2usize || k != 10i64 { return 5i64 }

    let mut P(m1, m2) = P(1i64, string_from("kl"))
    m1 = m1 + 2i64
    if m1 != 3i64 || string_len(m2) != 2usize { return 6i64 }

    let T3(t1, _, _) = T3(13i64, string_from("op"), string_from("qr"))
    if t1 != 13i64 { return 8i64 }

    let S { x: xx, y: yy } = S(31i64, string_from("wx"))
    if xx != 31i64 || string_len(yy) != 2usize { return 10i64 }

    let S { x: only, y: _ } = S(41i64, string_from("yz"))
    if only != 41i64 { return 11i64 }

    let tp: TP = TP((21i64, 22i64), string_from("uv"))
    let TP { pair: (p0, p1), tag: tg } = tp
    if p0 != 21i64 || p1 != 22i64 || string_len(tg) != 2usize { return 12i64 }

    let w2: W = W(P(9i64, string_from("ij")), 10i64)
    let W { inner: P(c2, d2), k: k2 } = w2
    if c2 != 9i64 || string_len(d2) != 2usize || k2 != 10i64 { return 13i64 }

    let bx: BX = BX(box_new(P(71i64, string_from("kl"))), 8i64)
    let BX { boxed: Box(P(c3, d3)), k: k3 } = bx
    if c3 != 71i64 || string_len(d3) != 2usize || k3 != 8i64 { return 14i64 }

    let (S { x: tx, y: _ }, tl) = (S(51i64, string_from("ab")), 6i64)
    if tx != 51i64 || tl != 6i64 { return 15i64 }

    let S { x: mut mx, y: _ } = S(81i64, string_from("cd"))
    mx = mx + 1i64
    if mx != 82i64 { return 16i64 }

    let mut TP { pair: (qa, qb), tag: _ } = TP((1i64, 2i64), string_from("ef"))
    qa = qa + 3i64
    if qa != 4i64 || qb != 2i64 { return 17i64 }

    return 0i64
}"#;
    let home = target_home("run");
    let src = source("run", "struct_let_pos.man", STRUCT_PAT_SRC);
    let sp = src.to_str().expect("utf8");
    let (c, out, err) = run_env(&home, &["--check", sp]);
    assert_eq!(c, Some(0), "结构体 let 解构应通过 --check：{out}{err}");
    let (c, out, err) = run_env(&home, &["--run", sp]);
    assert_eq!(c, Some(0), "结构体 let 解构程序应 exit 0：{out}{err}");
}

/// 负例：未知/泛型 struct、未知/缺失/重复字段、裸 `_`、元组 arity、`S(..)`/`P { .. }` 语法错配、
/// 缺初始值、字段名前的 `mut`、嵌套未知 struct/字段/arity/重复绑定、非 struct 初值、解构后再用源。
#[test]
fn struct_let_destructure_diagnostics() {
    let home = target_home("neg");
    const HEAD: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "unknown_struct",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let s = S(1i64, string_from(\"ab\"))\n let Q {{ x, y }} = s\n return 0i64 }}\n"),
            "E-UNSUPPORTED",
            "结构体模式 `Q` 需要非泛型具体 struct 定义",
        ),
        (
            "unknown_field",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let s = S(1i64, string_from(\"ab\"))\n let S {{ x, z }} = s\n return 0i64 }}\n"),
            "E-FIELD-UNKNOWN",
            "结构体 `S` 没有字段 `z`",
        ),
        (
            "missing_field",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let s = S(1i64, string_from(\"ab\"))\n let S {{ x }} = s\n return 0i64 }}\n"),
            "E-TYPE-MISMATCH",
            "模式完整列出需 2 个",
        ),
        (
            "dup_field",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let s = S(1i64, string_from(\"ab\"))\n let S {{ x, x }} = s\n return 0i64 }}\n"),
            "E-RESOLVE-DUPLICATE",
            "重复绑定字段 `x`",
        ),
        (
            "wild_named",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let s = S(1i64, string_from(\"ab\"))\n let S {{ x, _ }} = s\n return 0i64 }}\n"),
            "E-UNSUPPORTED",
            "裸 `_` 不指明字段",
        ),
        (
            "tuple_arity",
            format!("{HEAD}struct P(i64, String)\nfn main() i64 {{ let p = P(1i64, string_from(\"ab\"))\n let P(a) = p\n return 0i64 }}\n"),
            "E-TYPE-MISMATCH",
            "有 2 个字段，模式给了 1 个",
        ),
        (
            "named_syntax_on_tuple",
            format!("{HEAD}struct P(i64, String)\nfn main() i64 {{ let p = P(1i64, string_from(\"ab\"))\n let P {{ a, b }} = p\n return 0i64 }}\n"),
            "E-TYPE-MISMATCH",
            "`P` 是元组结构体",
        ),
        (
            "tuple_syntax_on_named",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let s = S(1i64, string_from(\"ab\"))\n let S(x, y) = s\n return 0i64 }}\n"),
            "E-TYPE-MISMATCH",
            "`S` 不是元组结构体",
        ),
        (
            "generic_struct",
            format!("{HEAD}struct G<T> {{ v: T }}\nfn main() i64 {{ let g: G<i64> = G::<i64>(1i64)\n let G {{ v }} = g\n return 0i64 }}\n"),
            "E-UNSUPPORTED",
            "结构体模式 `G` 需要非泛型具体 struct 定义",
        ),
        (
            "no_init",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let S {{ x, y }}\n return 0i64 }}\n"),
            "E-PARSE-TOKEN",
            "结构体解构需要初始值",
        ),
        (
            "nested_unknown_struct",
            format!("{HEAD}struct Inner {{ a: i64, b: i64 }}\nstruct Outer {{ inner: Inner, k: i64 }}\nfn main() i64 {{ let o = Outer(Inner(1i64, 2i64), 3i64)\n let Outer {{ inner: Q {{ a, b }}, k }} = o\n return 0i64 }}\n"),
            "E-UNSUPPORTED",
            "结构体模式 `Q`",
        ),
        (
            "nested_unknown_field",
            format!("{HEAD}struct Inner {{ a: i64, b: i64 }}\nstruct Outer {{ inner: Inner, k: i64 }}\nfn main() i64 {{ let o = Outer(Inner(1i64, 2i64), 3i64)\n let Outer {{ inner: Inner {{ a, c }}, k }} = o\n return 0i64 }}\n"),
            "E-FIELD-UNKNOWN",
            "结构体 `Inner` 没有字段 `c`",
        ),
        (
            "nested_arity",
            format!("{HEAD}struct T2(i64, i64)\nstruct W2(T2, i64)\nfn main() i64 {{ let w = W2(T2(1i64, 2i64), 3i64)\n let W2(T2(a), k) = w\n return 0i64 }}\n"),
            "E-TYPE-MISMATCH",
            "有 2 个字段，模式给了 1 个",
        ),
        (
            "nested_dup_binding",
            format!("{HEAD}struct Inner {{ x: i64 }}\nstruct Outer {{ a: Inner, b: Inner }}\nfn main() i64 {{ let o = Outer(Inner(1i64), Inner(2i64))\n let Outer {{ a: Inner {{ x }}, b: Inner {{ x }} }} = o\n return 0i64 }}\n"),
            "E-RESOLVE-DUPLICATE",
            "同一个作用域里重复定义 `x`",
        ),
        (
            "field_mut_before_colon",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let s = S(1i64, string_from(\"ab\"))\n let S {{ mut x: a, y }} = s\n return 0i64 }}\n"),
            "E-PARSE-TOKEN",
            "字段名前的 `mut` 不能用于",
        ),
        (
            "wrong_type",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let S {{ x, y }} = 1i64\n return 0i64 }}\n"),
            "E-TYPE-MISMATCH",
            "这个类型没有字段",
        ),
        (
            "use_after_struct",
            format!("{HEAD}struct S {{ x: i64, y: String }}\nfn main() i64 {{ let s = S(1i64, string_from(\"ab\"))\n let S {{ x, y }} = s\n if string_len(y) != 2usize {{ return 1i64 }}\n let z = s.x\n return z }}\n"),
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "use_after_tuplestruct",
            format!("{HEAD}struct P(i64, String)\nfn main() i64 {{ let p = P(1i64, string_from(\"ab\"))\n let P(a, b) = p\n if string_len(b) != 2usize {{ return 1i64 }}\n return a + p.0 }}\n"),
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
    ];
    for (tag, text, code, needle) in cases {
        let src = source("neg", &format!("{tag}.man"), &text);
        let (c, _, err) = run_env(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应报 {code} +「{needle}」：{err}"
        );
    }
}
