//! B2-R5（GL-11b / GAP-03 源语法）：**元组源语法第一刀**——
//! 元组字面量 `(a, b)`、元组字段 `t.0`/`t.1`（含嵌套 `n.0.1`/`n.0.10`；`.` 后数字按整数字段下标切分，不词法成浮点）、
//! 元组类型（参数/返回/结构体字段/数组/Vec 元素）、`&`/`&mut`/`Box` 元组字段自动解引用、owned 元素 move/覆盖。
//!
//! B2-R6 起：**元组解构 `let (a, b) = e`**（≥2 项、元素 ident/`_`/`mut`/嵌套元组模式；`let (a, b): (T, U) = ...`；
//! `let mut (a, b)` 全部绑定可变；模式元数必须与元组元数一致；`_` 字段随临时作用域末析构）。
//! 边界（如实）：**单元素元组/模式 `(e,)`（`(a,)`）**、**元组模式 match**、
//! 元组字段的**部分初始化**（`let mut t: (String, i64); t.0 = ...`）与字段级条件 init 标志不在本轮；`Vec<(String, i64)>`
//! 下标（非 Copy Vec 元素索引）仍是既有 Vec 边界（`E-UNSUPPORTED`）；引用元组移出 owned 字段仍 `E-MOVE-OUT-OF-REF`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join("lanc-tuple-syntax").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir().join("lanc-tuple-syntax").join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-tuple-syntax-home-{tag}"));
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

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

fn check_err(home: &std::path::Path, tag: &str, name: &str, text: &str, code: &str, needle: &str) {
    let src = source(tag, name, text);
    let (c, out, err) = run_in(home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
    assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
    assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
}

fn run_ok(home: &std::path::Path, tag: &str, name: &str, text: &str) {
    let src = source(tag, name, text);
    let (c, out, err) = run_in(home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "[{name}] --run 应 exit 0：{out}{err}");
}

fn emit_mir(home: &std::path::Path, tag: &str, name: &str, text: &str) -> String {
    let src = source(tag, name, text);
    let (c, mir, err) = run_in(home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "[{name}] --emit-mir 应成功：{err}");
    mir
}

/// 正例：元组字面量/类型/字段读写/嵌套（含 `.0.10` 词法切分）/函数/结构体字段/数组/Vec（Copy）/引用元组/尾逗号。
#[test]
fn tuple_literals_fields_and_functions_run() {
    prepare("pos");
    let home = target_home("pos");
    let text = prog(
        &[r#"fn pair() (i64, i64) {
    return (5i64, 6i64)
}
fn add(p: (i64, i64)) i64 {
    return p.0 + p.1
}
fn bump(t: &mut (i64, i64)) i64 {
    t.0 = 10i64
    return t.0 + t.1
}
fn read(t: &(i64, i64)) i64 {
    return t.0 + t.1
}
struct S {
    p: (i64, i64)
}
"#],
        r#"    let t: (i64, i64) = (1i64, 2i64)
    if t.0 != 1i64 { return 1i64 }
    if t.1 != 2i64 { return 2i64 }
    let mut u: (i64, bool) = (3i64, true)
    u.0 = 9i64
    if u.0 != 9i64 { return 3i64 }
    if !u.1 { return 4i64 }
    let n: ((i64, i64), (i64, i64)) = ((1i64, 2i64), (3i64, 4i64))
    if n.0.1 != 2i64 { return 5i64 }
    if n.1.0 != 3i64 { return 6i64 }
    let big: (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) = (0i64, 1i64, 2i64, 3i64, 4i64, 5i64, 6i64, 7i64, 8i64, 9i64, 10i64)
    if big.10 != 10i64 { return 7i64 }
    let deep: ((i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64), i64) = (big, 11i64)
    if deep.0.10 != 10i64 { return 8i64 }
    if deep.1 != 11i64 { return 9i64 }
    let p: (i64, i64) = pair()
    if add(p) != 11i64 { return 10i64 }
    let s: S = S((7i64, 8i64))
    if s.p.0 != 7i64 { return 11i64 }
    if s.p.1 != 8i64 { return 12i64 }
    let arr: [(i64, i64); 2] = [(1i64, 2i64), (3i64, 4i64)]
    if arr[1].0 != 3i64 { return 13i64 }
    let mut v: Vec<(i64, i64)> = vec_new()
    vec_push(v, (5i64, 6i64))
    vec_push(v, (7i64, 8i64))
    if v[0].1 != 6i64 { return 14i64 }
    if v[1].0 != 7i64 { return 15i64 }
    unsafe { vec_free(v) }
    let mut r: (i64, i64) = (1i64, 2i64)
    let rr: &(i64, i64) = &r
    if read(rr) != 3i64 { return 16i64 }
    if bump(&mut r) != 12i64 { return 17i64 }
    if r.0 != 10i64 { return 18i64 }
    let tc: (i64, i64) = (1i64, 2i64,)
    if tc.0 + tc.1 != 3i64 { return 19i64 }
    return 0i64"#,
    );
    run_ok(&home, "pos", "tuple_all.man", &text);
    let src = source("pos", "tuple_all.man", &text);
    let (c1, mir, e1) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c1, Some(0), "元组程序应能 --emit-mir：{e1}");
    assert!(
        mir.matches("drop(_").count() >= 1,
        "owned 字段/容器应有 drop：{mir}"
    );
    let (c2, _ir, e2) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(c2, Some(0), "元组程序应能 --emit-ir：{e2}");
    let _ = std::fs::remove_dir_all(&home);
}

/// owned 元素：字段 move（剩余字段析构）、覆盖旧值（先析构旧 String）、结构体元组字段；负例：越界/非数字字段/
/// 元数不符/元素类型不符/结构体数字字段/单元素元组/引用元组移出/重复移出（8 负例；旧「解构不支持」负例 B2-R6 转正）。
#[test]
fn tuple_owned_fields_move_reinit_and_diagnostics() {
    prepare("owned");
    let home = target_home("owned");
    let text = prog(
        &[r#"struct S {
    p: (String, i64)
}
"#],
        r#"    let mut t: (String, String) = (string_from("aa"), string_from("bb"))
    let a: String = t.0
    if string_len(a) != 2usize { return 1i64 }
    t.1 = string_from("ccc")
    t.0 = string_from("dddd")
    if string_len(t.0) != 4usize { return 2i64 }
    if string_len(t.1) != 3usize { return 3i64 }
    let mut s: S = S((string_from("xx"), 5i64))
    let x: String = s.p.0
    if string_len(x) != 2usize { return 4i64 }
    s.p.0 = string_from("yyy")
    if string_len(s.p.0) != 3usize { return 5i64 }
    let mut o: (String, i64) = (string_from("aa"), 1i64)
    o.0 = string_from("bbb")
    if string_len(o.0) != 3usize { return 6i64 }
    return 0i64"#,
    );
    run_ok(&home, "owned", "owned_tuple.man", &text);
    let mir = emit_mir(&home, "owned", "owned_tuple.man", &text);
    assert!(
        mir.matches("drop(_").count() >= 4,
        "覆盖旧值 + 剩余字段应有 drop（≥4：o 旧/新、t 剩余、s 剩余）：{mir}"
    );

    // 负例 1：下标越界 → E-FIELD-UNKNOWN。
    check_err(
        &home,
        "owned",
        "oob.man",
        &prog(&[], "    let t: (i64, i64) = (1i64, 2i64)\n    return t.2"),
        "E-FIELD-UNKNOWN",
        "元组没有字段 `2`",
    );
    // 负例 2：非数字字段名 → E-FIELD-UNKNOWN。
    check_err(
        &home,
        "owned",
        "badname.man",
        &prog(&[], "    let t: (i64, i64) = (1i64, 2i64)\n    return t.x"),
        "E-FIELD-UNKNOWN",
        "元组没有字段 `x`",
    );
    // 负例 3：元数不符 → E-TYPE-MISMATCH（元组）。
    check_err(
        &home,
        "owned",
        "arity.man",
        &prog(
            &[],
            "    let t: (i64, i64) = (1i64, 2i64, 3i64)\n    return 0i64",
        ),
        "E-TYPE-MISMATCH",
        "元组需要 `(i64, i64)`",
    );
    // 负例 4：元素类型不符 → E-TYPE-MISMATCH（元组元素）。
    check_err(
        &home,
        "owned",
        "elem.man",
        &prog(&[], "    let t: (i64, i64) = (1i64, true)\n    return 0i64"),
        "E-TYPE-MISMATCH",
        "元组元素需要 `i64`",
    );
    // 负例 5：结构体没有数字字段 → E-FIELD-UNKNOWN（不误当元组）。
    check_err(
        &home,
        "owned",
        "struct_num.man",
        &prog(
            &["struct P {\n    p: i64\n}\n"],
            "    let s: P = P(1i64)\n    return s.0",
        ),
        "E-FIELD-UNKNOWN",
        "这个结构体没有字段 `0`",
    );
    // 负例 6：单元素元组字面量 `(e,)` → 解析错误（边界：类型 `(T,)` 按括号类型；单值写 `(e)`）。
    check_err(
        &home,
        "owned",
        "singleton.man",
        &prog(&[], "    let t: (i64, i64) = (1i64,)\n    return 0i64"),
        "E-PARSE-TOKEN",
        "至少需要 2 项",
    );
    // （R5 时「解构 `let (a, b) = ...` 不支持」的负例已在 B2-R6 转为正例，见下方解构测试。）
    // 负例 8：引用元组移出 owned 字段 → E-MOVE-OUT-OF-REF。
    check_err(
        &home,
        "owned",
        "ref_move.man",
        &prog(
            &["fn take(t: &(String, i64)) i64 {\n    let s: String = t.0\n    return string_len(s) as i64\n}\n"],
            "    let t: (String, i64) = (string_from(\"aa\"), 3i64)\n    return take(&t)",
        ),
        "E-MOVE-OUT-OF-REF",
        "不能通过引用/解引用移出 owned 值",
    );
    // 负例 9：同一元组字段重复移出 → E-USE-AFTER-MOVE。
    check_err(
        &home,
        "owned",
        "double_move.man",
        &prog(
            &[],
            r#"    let t: (String, i64) = (string_from("aa"), 1i64)
    let a: String = t.0
    let b: String = t.0
    return 0i64"#,
        ),
        "E-USE-AFTER-MOVE",
        "`t` 已 move/drop，不能再用",
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R6：**元组解构** `let (a, b) = e`——Copy/嵌套/`mut`/`_`/类型标注/结构体元组字段/owned 字段 move + 剩余字段随临时析构；
/// 负例：元数不符/非元组/嵌套元数不符/单元素 `(a,)`/重复绑定/无初始值/引用元组移出 owned/解构后原变量不可用。
#[test]
fn tuple_destructuring_binds_fields_and_drops_rest() {
    prepare("destr");
    let home = target_home("destr");
    let text = prog(
        &[r#"fn pair() (String, i64) {
    return (string_from("ab"), 3i64)
}
struct S {
    p: (String, i64)
}
"#],
        r#"    let (a, b) = (1i64, 2i64)
    if a + b != 3i64 { return 1i64 }
    let (mut x, y) = (1i64, 2i64)
    x = 5i64
    if x + y != 7i64 { return 2i64 }
    let mut (p, q) = (2i64, 3i64)
    p = 9i64
    if p + q != 12i64 { return 3i64 }
    let (_, z) = (9i64, 4i64)
    if z != 4i64 { return 4i64 }
    let (c, d): (i64, i64) = (3i64, 4i64)
    if c + d != 7i64 { return 5i64 }
    let ((e1, e2), e3) = ((1i64, 2i64), 3i64)
    if e1 + e2 + e3 != 6i64 { return 6i64 }
    let (f1, (f2, f3)) = (4i64, (5i64, 6i64))
    if f1 + f2 + f3 != 15i64 { return 7i64 }
    let t: (String, String) = (string_from("aa"), string_from("bb"))
    let (s1, s2) = t
    if string_len(s1) + string_len(s2) != 4usize { return 8i64 }
    let (s3, n) = pair()
    if string_len(s3) != 2usize { return 9i64 }
    if n != 3i64 { return 10i64 }
    let (_, k) = (string_from("cc"), 7i64)
    if k != 7i64 { return 11i64 }
    let s: S = S((string_from("xx"), 5i64))
    let (xs, xk) = s.p
    if string_len(xs) != 2usize { return 12i64 }
    if xk != 5i64 { return 13i64 }
    return 0i64"#,
    );
    run_ok(&home, "destr", "destructure_all.man", &text);
    let mir = emit_mir(&home, "destr", "destructure_all.man", &text);
    assert!(
        mir.matches("drop(_").count() >= 4,
        "解构 owned 元组/结构体字段/`_` 丢弃字段应有 drop（≥4）：{mir}"
    );

    // 负例 1：模式元数 ≠ 元组元数 → E-TYPE-MISMATCH（元组模式有 2 项…）。
    check_err(
        &home,
        "destr",
        "arity.man",
        &prog(&[], "    let (a, b) = (1i64, 2i64, 3i64)\n    return 0i64"),
        "E-TYPE-MISMATCH",
        "元组模式有 2 项，却匹配",
    );
    // 负例 2：右侧不是元组 → E-TYPE-MISMATCH。
    check_err(
        &home,
        "destr",
        "nontuple.man",
        &prog(&[], "    let (a, b) = 5i64\n    return 0i64"),
        "E-TYPE-MISMATCH",
        "元组模式（2 项）需要元组值",
    );
    // 负例 3：嵌套元组模式元数不符 → 同样在子临时上校验。
    check_err(
        &home,
        "destr",
        "nested_arity.man",
        &prog(
            &[],
            "    let ((a, b), c) = ((1i64, 2i64, 3i64), 4i64)\n    return 0i64",
        ),
        "E-TYPE-MISMATCH",
        "元组模式有 2 项，却匹配",
    );
    // 负例 4：单元素元组模式 `(a,)` → E-PARSE-TOKEN。
    check_err(
        &home,
        "destr",
        "single.man",
        &prog(&[], "    let (a,) = (1i64,)\n    return 0i64"),
        "E-PARSE-TOKEN",
        "元组模式至少需要 2 项",
    );
    // 负例 5：同一模式重复绑定同名 → E-RESOLVE-DUPLICATE（与同作用域重复 `let` 一致；不支持遮蔽）。
    check_err(
        &home,
        "destr",
        "dup.man",
        &prog(&[], "    let (a, a) = (1i64, 2i64)\n    return 0i64"),
        "E-RESOLVE-DUPLICATE",
        "重复定义 `a`",
    );
    // 负例 6：无初始值 → E-PARSE-TOKEN「需要初始值」。
    check_err(
        &home,
        "destr",
        "noinit.man",
        &prog(&[], "    let (a, b)\n    return 0i64"),
        "E-PARSE-TOKEN",
        "需要初始值",
    );
    // 负例 7：引用元组解构 owned 字段 → E-MOVE-OUT-OF-REF。
    check_err(
        &home,
        "destr",
        "ref_owned.man",
        &prog(
            &[],
            "    let t: (String, i64) = (string_from(\"aa\"), 1i64)\n    let (s, n) = &t\n    return 0i64",
        ),
        "E-MOVE-OUT-OF-REF",
        "不能通过引用/解引用移出 owned 值",
    );
    // 负例 8：解构整根 move 后原变量不可再用 → E-USE-AFTER-MOVE。
    check_err(
        &home,
        "destr",
        "use_after.man",
        &prog(
            &[],
            r#"    let t: (String, i64) = (string_from("aa"), 1i64)
    let (s, n) = t
    let s2: String = t.0
    return 0i64"#,
        ),
        "E-USE-AFTER-MOVE",
        "`t` 已 move/drop，不能再用",
    );
    let _ = std::fs::remove_dir_all(&home);
}
