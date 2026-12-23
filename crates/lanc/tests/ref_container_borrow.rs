//! GAP-03 新一批 R6（2026-12-20）：引用装进聚合/容器/字段后的借用跟踪 + 返回含引用聚合拒绝。
//!
//! 旧代码实测（`--check` 0；`--run` 悬垂/静默错值）：
//! - `struct R { r: &String }`：`let w = R(&s); drop(s); string_len(*w.r)` → 0；
//! - `struct H2 { t: &str }`：`let h = H2(&s as &str, 1); drop(s); str_eq(h.t, "abc")` → 0（运行时错值）；
//! - `Option<&String>` / `enum E { A(&String) }` / `Vec<&String>` / 结构体拷贝 / 字段取出引用 / 闭包捕获 `&s` 后 drop(s) 再用 → 0；
//! - `&mut String` 字段：`let w = Rm(&mut s); s = string_from("zzzz"); string_len(*w.r)` → 0（运行时错值）；
//! - `fn mk() R { let s = ...; return R(&s) }`（返回含引用 struct/enum/Option/Vec）→ 0（悬垂引用逃逸）。
//!
//! R6 修：
//! - `borrow/check.rs` pass_edges 从「胖指针」扩到**所有引用**（`&T`/`&mut T`/`&str`/`&dyn`/切片；含 struct/enum/数组/元组/
//!   Vec/Box/闭包 env 递归）：`Aggregate` 目标含引用 → 各引用操作数→目标；`VecPush/Set/Insert` value→**vec 操作数**根；
//!   `BoxNew`→目标；`Use` 引用复制/写字段/字段取出→目标根（普通瘦引用局部拷贝 `let q = r` 保持旧语义）；
//!   `EnumPayload`→绑定局部。事实持有者=下游全部局部；NLL 活到各自最后一次**真实使用**。
//! - NLL 修正：① `drop(x)` 不计作「对 x 所借用值的使用」（drop glue 只释放自有堆，不读引用；否则
//!   `let mut w: Vec<&str> = vec_new(); let s = string_from(..); vec_push(w, &s); return 0` 会因 s 先于 w 声明/
//!   析构而误报「无法析构 s」）；② pass_edges 预登记的下游持有者若在某路径**永远不会被定义**（提前返回），
//!   不再以 pending 状态存活到 drop（`let w = R(&s); if .. { return 1 }; let w2 = w` 的 return 路径不再误报）。
//! - `l-hir/check.rs::ty_contains_ref` 递归补 struct/enum/Vec/Box/闭包 env/HashMap → 返回任何「含引用的类型」
//!   一律 `E-BORROW-ESCAPE`（与返回 `&T` 的保守规则一致；v1 无生命周期）。
//!
//! 仍不做/边界：普通瘦引用**局部拷贝** `let q = r` 的传递仍保持旧语义（`let r=&s; let q=r; drop(s); *q` 仍放行）；
//! `&mut` 只挂最后非 tmp 持有者；胖指针经**返回含引用聚合**已被上条拒绝（不再放行）；`for x in &v` 迭代器借用、
//! `Box` 字段部分移动、按 arm 结束 Drop、下标移出/部分 move、`*r` replace/swap 仍未做。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-ref-container-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-ref-container-home-{tag}"));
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

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

const R_DEF: &str = "struct R {\n    r: &String,\n    k: i64\n}\n";
const H2_DEF: &str = "struct H2 {\n    t: &str,\n    k: i64\n}\n";
const RM_DEF: &str = "struct Rm {\n    r: &mut String\n}\n";
const E_DEF: &str = "enum E {\n    A(&String),\n    B\n}\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

fn borrow_escape_msg() -> &'static str {
    "函数不能返回引用（含结构体/枚举/容器/闭包里的引用）"
}

/// 负例：引用装进 struct/`&str` 字段/`&mut` 字段/Option/enum/Vec/结构体拷贝/字段取出/闭包捕获后，
/// 来源被 drop/move/重赋值且持有者之后仍用 → `E-BORROW-CONFLICT`；返回含引用聚合 → `E-BORROW-ESCAPE`。
#[test]
fn refs_in_aggregates_keep_source_borrowed() {
    prepare("neg");
    let home = target_home("neg");
    let mut cases: Vec<(&str, String, &str, &str)> = Vec::new();
    macro_rules! add {
        ($name:literal, $parts:expr, $main:literal, $code:literal, $needle:expr) => {
            cases.push(($name, prog($parts, $main), $code, $needle));
        };
    }
    add!(
        "struct_ref_drop.man",
        &[R_DEF],
        r#"    let s: String = string_from("abc")
    let w: R = R(&s, 1i64)
    drop(s)
    if string_len(*w.r) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&s` 借用"
    );
    add!(
        "struct_ref_move.man",
        &[R_DEF],
        r#"    let s: String = string_from("abc")
    let w: R = R(&s, 1i64)
    let g: String = s
    if string_len(*w.r) != 3usize || string_len(g) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法移动 `s`：它正被 `&s` 借用"
    );
    add!(
        "str_field_drop.man",
        &[H2_DEF],
        r#"    let s: String = string_from("abc")
    let h: H2 = H2(&s as &str, 1i64)
    drop(s)
    if !str_eq(h.t, "abc") { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&s` 借用"
    );
    add!(
        "str_field_reassign.man",
        &[H2_DEF],
        r#"    let mut s: String = string_from("abc")
    let h: H2 = H2(&s as &str, 1i64)
    s = string_from("zzzz")
    if !str_eq(h.t, "abc") { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法写入 `s`：它正被 `&s` 借用"
    );
    add!(
        "mut_ref_assign.man",
        &[RM_DEF],
        r#"    let mut s: String = string_from("abc")
    let w: Rm = Rm(&mut s)
    s = string_from("zzzz")
    if string_len(*w.r) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法写入 `s`：它正被 `&mut s` 借用"
    );
    add!(
        "mut_ref_drop.man",
        &[RM_DEF],
        r#"    let mut s: String = string_from("abc")
    let w: Rm = Rm(&mut s)
    drop(s)
    if string_len(*w.r) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&mut s` 借用"
    );
    add!(
        "option_ref_drop.man",
        &[],
        r#"    let s: String = string_from("abc")
    let o: Option<&String> = Option::Some(&s)
    drop(s)
    let n: usize = match o {
        Option::Some(r) => string_len(*r),
        Option::None => 0usize
    }
    if n != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&s` 借用"
    );
    add!(
        "enum_ref_drop.man",
        &[E_DEF],
        r#"    let s: String = string_from("abc")
    let e: E = E::A(&s)
    drop(s)
    let n: usize = match e {
        E::A(r) => string_len(*r),
        E::B => 0usize
    }
    if n != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&s` 借用"
    );
    add!(
        "vec_ref_drop.man",
        &[],
        r#"    let s: String = string_from("abc")
    let mut v: Vec<&String> = vec_new()
    vec_push(v, &s)
    drop(s)
    if string_len(*v[0]) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&s` 借用"
    );
    add!(
        "struct_copy_drop.man",
        &[R_DEF],
        r#"    let s: String = string_from("abc")
    let w: R = R(&s, 1i64)
    let w2: R = w
    drop(s)
    if string_len(*w2.r) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&s` 借用"
    );
    add!(
        "field_read_ref_drop.man",
        &[R_DEF],
        r#"    let s: String = string_from("abc")
    let w: R = R(&s, 1i64)
    let x: &String = w.r
    drop(s)
    if string_len(*x) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&s` 借用"
    );
    add!(
        "closure_ref_capture_drop.man",
        &[],
        r#"    let s: String = string_from("abc")
    let r: &String = &s
    let f = || -> usize { return string_len(*r) }
    drop(s)
    let a: usize = f()
    if a != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-CONFLICT",
        "无法析构 `s`：它正被 `&s` 借用"
    );
    // 返回含引用聚合——局部来源（悬垂逃逸）与参数来源（保守，同返回 `&T` 规则）均拒绝。
    add!(
        "return_struct_local.man",
        &[
            R_DEF,
            "fn mk() R {\n    let s: String = string_from(\"abc\")\n    return R(&s, 1i64)\n}\n"
        ],
        r#"    let w: R = mk()
    if string_len(*w.r) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-ESCAPE",
        borrow_escape_msg()
    );
    add!(
        "return_struct_param.man",
        &[R_DEF, "fn wrap(s: &String) R {\n    return R(s, 1i64)\n}\n"],
        r#"    let s: String = string_from("abc")
    let w: R = wrap(&s)
    if string_len(*w.r) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-ESCAPE",
        borrow_escape_msg()
    );
    add!(
        "return_enum_local.man",
        &[
            E_DEF,
            "fn mk() E {\n    let s: String = string_from(\"abc\")\n    return E::A(&s)\n}\n"
        ],
        r#"    let e: E = mk()
    let n: usize = match e {
        E::A(r) => string_len(*r),
        E::B => 0usize
    }
    if n != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-ESCAPE",
        borrow_escape_msg()
    );
    add!(
        "return_option_local.man",
        &["fn mk() Option<&String> {\n    let s: String = string_from(\"abc\")\n    return Option::Some(&s)\n}\n"],
        r#"    let o: Option<&String> = mk()
    let n: usize = match o {
        Option::Some(r) => string_len(*r),
        Option::None => 0usize
    }
    if n != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-ESCAPE",
        borrow_escape_msg()
    );
    add!(
        "return_vec_local.man",
        &["fn mk() Vec<&String> {\n    let s: String = string_from(\"abc\")\n    let mut v: Vec<&String> = vec_new()\n    vec_push(v, &s)\n    return v\n}\n"],
        r#"    let v: Vec<&String> = mk()
    if string_len(*v[0]) != 3usize { return 1i64 }
    return 0i64"#,
        "E-BORROW-ESCAPE",
        borrow_escape_msg()
    );

    for (name, text, code, needle) in cases {
        let src = source("neg", name, &text);
        let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }

    let _ = std::fs::remove_dir_all(&home);
}

/// 正向：引用最后一次使用之后 drop/move 来源（NLL）；struct 拷贝/字段取出/`&str` 字段/`&mut` 字段
/// （块末结束）/Option/enum/Vec/闭包捕获 `&s` 先使用后 drop 全部允许并运行正确。
#[test]
fn refs_used_before_source_drop_are_allowed() {
    prepare("pos");
    let home = target_home("pos");
    let body = r#"    let s: String = string_from("abcdef")
    let w: R = R(&s, 7i64)
    if string_len(*w.r) != 6usize || w.k != 7i64 { return 1i64 }
    let w2: R = w
    if string_len(*w2.r) != 6usize { return 2i64 }
    let x: &String = w.r
    if string_len(*x) != 6usize { return 3i64 }
    let h: H2 = H2(&s as &str, 1i64)
    if !str_eq(h.t, "abcdef") { return 4i64 }
    let o: Option<&String> = Option::Some(&s)
    let n1: usize = match o {
        Option::Some(r) => string_len(*r),
        Option::None => 0usize
    }
    if n1 != 6usize { return 5i64 }
    let e: E = E::A(&s)
    let n2: usize = match e {
        E::A(r) => string_len(*r),
        E::B => 0usize
    }
    if n2 != 6usize { return 6i64 }
    let mut v: Vec<&String> = vec_new()
    vec_push(v, &s)
    if string_len(*v[0]) != 6usize { return 7i64 }
    let r: &String = &s
    let f = || -> usize { return string_len(*r) }
    if f() != 6usize { return 8i64 }
    drop(s)
    let mut m: String = string_from("abc")
    if true {
        let mr: Rm = Rm(&mut m)
        if string_len(*mr.r) != 3usize { return 9i64 }
    }
    m = string_from("zzzz")
    if string_len(m) != 4usize { return 10i64 }
    return 0i64"#;
    let text = prog(&[R_DEF, H2_DEF, RM_DEF, E_DEF], body);
    let src = source("pos", "refs_nll_ok.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "引用先使用后 drop 来源 / 块末结束的 &mut 字段应允许：{out}{err}"
    );

    let _ = std::fs::remove_dir_all(&home);
}
