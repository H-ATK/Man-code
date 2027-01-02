//! B2-R5（GL-11b / GAP-03 源语法）：**元组源语法第一刀**——
//! 元组字面量 `(a, b)`、元组字段 `t.0`/`t.1`（含嵌套 `n.0.1`/`n.0.10`；`.` 后数字按整数字段下标切分，不词法成浮点）、
//! 元组类型（参数/返回/结构体字段/数组/Vec 元素）、`&`/`&mut`/`Box` 元组字段自动解引用、owned 元素 move/覆盖。
//!
//! B2-R6 起：**元组解构 `let (a, b) = e`**（≥2 项、元素 ident/`_`/`mut`/嵌套元组模式；`let (a, b): (T, U) = ...`；
//! `let mut (a, b)` 全部绑定可变；模式元数必须与元组元数一致；`_` 字段随临时作用域末析构）。
//! B2-R15 起：**单元素元组 `(e,)`/`(T,)`/`(a,)`** 已支持（单元素模式必须尾逗号；`(e)` 仍括号、`(a)` 仍 E-PARSE-TOKEN）。
//! 边界（如实）：**元组模式 match**、
//! 元组字段的**部分初始化**（`let mut t: (String, i64); t.0 = ...`）与字段级条件 init 标志不在本轮；`Vec<(String, i64)>`
//! 下标（非 Copy Vec 元素索引）仍是既有 Vec 边界（`E-UNSUPPORTED`）；引用元组移出 owned 字段仍 `E-MOVE-OUT-OF-REF`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-tuple-syntax-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-tuple-syntax-{}", std::process::id()))
        .join(tag);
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
    // （R5 时「解构 `let (a, b) = ...` 不支持」的负例 B2-R6 转正；R15 起单元素元组 `(e,)` 也转正，见下方单元素测试。）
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
/// 负例：元数不符/非元组/嵌套元数不符/重复绑定/无初始值/引用元组移出 owned/解构后原变量不可用（单元素 `(a,)` 自 R15 起转正）。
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
    // （R15 起单元素元组模式 `(a,)` 转正；`(a)` 仍 E-PARSE-TOKEN，见下方单元素测试。）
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

/// B2-R13（GL-04f）：**`for (a, b) in xs` 元组解构遍历**——parser 解析元组模式并在遍历体前插入
/// `let (a, b) = __man_for$<file>_<start>_<end>`（复用 R6 元组解构去糖；resolve/checker/lower 零改动）。
/// 覆盖：`Vec<(i64,i64)>` 值遍历/`&v`/`&mut v`、数组值、`&[T]` 切片、`&arr`/`&mut arr`、元组结构体 `Pair(i64,i64)` 数组、
/// 嵌套 `((a, _), mut c)`、`_` 通配、`mut` 元素、`continue`/`break`；两路值断言 + MIR 元素字段访问（`.0`/`.1`）。
#[test]
fn for_tuple_destructuring_iterates_copy_elements() {
    prepare("for_tuple");
    let home = target_home("for_tuple");
    let text = prog(
        &[r#"struct Pair(i64, i64)
fn vec_sum() i64 {
    let mut v: Vec<(i64, i64)> = vec_new()
    vec_push(v, (1i64, 2i64))
    vec_push(v, (3i64, 4i64))
    let mut s: i64 = 0i64
    for (a, b) in v {
        s += a + b
    }
    return s
}
fn arr_sum() i64 {
    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]
    let mut s: i64 = 0i64
    for (a, b) in arr {
        s += a * b
    }
    return s
}
fn slice_sum(xs: &[(i64, i64)]) i64 {
    let mut s: i64 = 0i64
    for (a, b) in xs {
        s += a - b
    }
    return s
}
fn arr_ref_sum() i64 {
    let arr: [(i64, i64); 2] = [(10i64, 2i64), (20i64, 5i64)]
    let mut s: i64 = 0i64
    for (a, b) in &arr {
        s += a + b
    }
    return s
}
fn arr_mut_ref_sum() i64 {
    let mut arr: [(i64, i64); 2] = [(1i64, 2i64), (3i64, 4i64)]
    let mut s: i64 = 0i64
    for (a, b) in &mut arr {
        s += a + b
    }
    return s
}
fn pair_sum() i64 {
    let ps: [Pair; 2] = [Pair(1i64, 2i64), Pair(3i64, 4i64)]
    let mut s: i64 = 0i64
    for (a, b) in ps {
        s += a + b
    }
    return s
}
fn nested_sum() i64 {
    let arr: [((i64, i64), i64); 2] = [((1i64, 2i64), 10i64), ((3i64, 4i64), 20i64)]
    let mut s: i64 = 0i64
    for ((a, _), mut c) in arr {
        c += a
        s += c
    }
    return s
}
fn vec_ref_sum() i64 {
    let mut v: Vec<(i64, i64)> = vec_new()
    vec_push(v, (1i64, 2i64))
    vec_push(v, (3i64, 4i64))
    let mut s: i64 = 0i64
    for (a, b) in &v {
        s += a + b
    }
    return s
}
fn vec_ref_mut_sum() i64 {
    let mut v: Vec<(i64, i64)> = vec_new()
    vec_push(v, (1i64, 2i64))
    vec_push(v, (3i64, 4i64))
    let mut s: i64 = 0i64
    for (a, b) in &mut v {
        s += a + b
    }
    return s
}
fn break_continue_sum() i64 {
    let arr: [(i64, i64); 4] = [(1i64, 1i64), (2i64, 2i64), (3i64, 3i64), (4i64, 4i64)]
    let mut s: i64 = 0i64
    for (a, b) in arr {
        if a == 2i64 { continue }
        if a == 4i64 { break }
        s += a + b
    }
    return s
}
fn owned_vec_tuple_sum() i64 {
    let mut v: Vec<(String, i64)> = vec_new()
    vec_push(v, (string_from("aa"), 1i64))
    vec_push(v, (string_from("bb"), 2i64))
    let mut s: i64 = 0i64
    for (a, b) in v {
        s += string_len(a) as i64 + b
    }
    if vec_len(v) != 0usize { return -1i64 }
    return s
}
"#],
        r#"    if vec_sum() != 10i64 { return 1i64 }
    if arr_sum() != 44i64 { return 2i64 }
    if arr_ref_sum() != 37i64 { return 3i64 }
    if arr_mut_ref_sum() != 10i64 { return 4i64 }
    if pair_sum() != 10i64 { return 5i64 }
    if nested_sum() != 34i64 { return 6i64 }
    if break_continue_sum() != 8i64 { return 7i64 }
    if vec_ref_sum() != 10i64 { return 8i64 }
    if vec_ref_mut_sum() != 10i64 { return 9i64 }
    let arr: [(i64, i64); 2] = [(10i64, 2i64), (20i64, 5i64)]
    if slice_sum(&arr) != 23i64 { return 10i64 }
    if owned_vec_tuple_sum() != 7i64 { return 11i64 }
    return 0i64"#,
    );
    run_ok(&home, "for_tuple", "for_tuple_pos.man", &text);
    let mir = emit_mir(&home, "for_tuple", "for_tuple_pos.man", &text);
    assert!(
        mir.matches(".0").count() >= 2 && mir.matches(".1").count() >= 2,
        "元组解构应生成字段访问 .0/.1：{mir}"
    );
    assert!(
        mir.matches("vec_push").count() >= 2 && mir.matches("switch copy _").count() >= 8,
        "for-each 循环/向量构造应存在：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R13 续：`for (a, b)` 诊断与边界——范围循环写元组解构、单项/空元组模式 → `E-PARSE-TOKEN`；
/// 元素元数不符、元素非元组 → `E-TYPE-MISMATCH`；非迭代源 → `E-UNSUPPORTED`；
/// owned 元组值遍历（2027-01-02 GL-11a 起 `Vec` 为消费式移出，正例见上；数组 owned 仍 `E-UNSUPPORTED`）；
/// 边界：`for (a, b) in &v`（owned 元组）→ `E-MOVE-OUT-OF-REF`（R6 引用元组移出 owned 字段的既有边界）。
#[test]
fn for_tuple_destructuring_diagnostics() {
    prepare("for_tuple_neg");
    let home = target_home("for_tuple_neg");
    let arr_ty = "let arr: [(i64, i64); 2] = [(1i64, 2i64), (3i64, 4i64)]\n";
    let cases = [
        (
            "n1_range.man",
            "fn main() i64 {\n    for (a, b) in 0..3 {\n        let _x: i64 = a + b\n    }\n    return 0i64\n}\n",
            "E-PARSE-TOKEN",
            "只能绑定单个变量",
        ),
        (
            "n2_one.man",
            &format!("fn main() i64 {{\n    {arr_ty}    for (a) in arr {{\n        let _x: i64 = a\n    }}\n    return 0i64\n}}\n"),
            "E-PARSE-TOKEN",
            "至少需要 2 项",
        ),
        (
            "n3_empty.man",
            &format!("fn main() i64 {{\n    {arr_ty}    for () in arr {{\n    }}\n    return 0i64\n}}\n"),
            "E-PARSE-TOKEN",
            "`for` 元组解构至少需要 1 项",
        ),
        (
            "n4_arity.man",
            &format!("fn main() i64 {{\n    {arr_ty}    for (a, b, c) in arr {{\n        let _x: i64 = a + b + c\n    }}\n    return 0i64\n}}\n"),
            "E-TYPE-MISMATCH",
            "元组模式有 3 项",
        ),
        (
            "n5_nontuple.man",
            "fn main() i64 {\n    let nums: [i64; 2] = [1i64, 2i64]\n    for (a, b) in nums {\n        let _x: i64 = a + b\n    }\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "需要元组值/元组结构体",
        ),
        (
            "n6_noniter.man",
            "fn main() i64 {\n    for (a, b) in 40i64 {\n        let _x: i64 = a + b\n    }\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "只能遍历切片、数组、`Vec<T>`",
        ),
        (
            "n8_owned_ref.man",
            "fn main() i64 {\n    let mut v: Vec<(String, i64)> = vec_new()\n    vec_push(v, (string_from(\"aa\"), 1i64))\n    let mut s: i64 = 0i64\n    for (a, b) in &v {\n        s += string_len(a) as i64 + b\n    }\n    return s\n}\n",
            "E-MOVE-OUT-OF-REF",
            "不能通过引用/解引用移出 owned 值",
        ),
    ];
    for (name, body, code, needle) in cases {
        check_err(&home, "for_tuple_neg", name, body, code, needle);
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R15（GL-04f）：**单元素元组 `(e,)`/`(T,)`/`(a,)`**——字面量/类型/字段 `.0`/函数参数与返回、`let (a,)` 解构
/// （owned `(String,)` 移出/`_` 随作用域末析构/`mut`）、1 字段元组结构体 `struct W(i64)`、数组/Vec `for (a,) in xs`、
/// 嵌套 `((a,), b)`/`((c,),)`、条件 move `t.0`（R9 元组字段守卫）；`(e)` 仍括号；诊断：`(a)`/`for ()` 语法拒绝、
/// 元数/非元组/字段越界/类型元数错误、类型显示 `(i64,)`。
#[test]
fn single_element_tuples_literals_types_fields_and_patterns() {
    prepare("single");
    let home = target_home("single");
    let text = prog(
        &[r#"struct W(i64)
fn id(t: (i64,)) (i64,) {
    return t
}
fn for_arr() i64 {
    let arr: [(i64,); 2] = [(1i64,), (2i64,)]
    let mut s: i64 = 0i64
    for (a,) in arr {
        s += a
    }
    return s
}
fn for_vec() i64 {
    let mut v: Vec<(i64,)> = vec_new()
    vec_push(v, (1i64,))
    vec_push(v, (2i64,))
    let mut s: i64 = 0i64
    for (a,) in v {
        s += a
    }
    return s
}
fn cond_cmove(c: bool) i64 {
    let t: (String,) = (string_from("aa"),)
    if c {
        let x: String = t.0
        if string_len(x) != 2usize { return 1i64 }
    }
    return 0i64
}
"#],
        r#"    let t: (i64,) = (1i64,)
    if t.0 != 1i64 { return 1i64 }
    let a: (i64,) = id((7i64,))
    if a.0 != 7i64 { return 2i64 }
    let owned: (String,) = (string_from("aa"),)
    let (s,) = owned
    if string_len(s) != 2usize { return 3i64 }
    let w: W = W(7i64)
    let (x,) = w
    if x != 7i64 { return 4i64 }
    let (mut m,) = (1i64,)
    m += 2i64
    if m != 3i64 { return 5i64 }
    let n: ((i64,), i64) = ((1i64,), 2i64)
    let ((na,), nb) = n
    if na + nb != 3i64 { return 6i64 }
    let u: ((i64,),) = ((4i64,),)
    let ((ua,),) = u
    if ua != 4i64 { return 7i64 }
    let paren: i64 = (1i64)
    if paren != 1i64 { return 8i64 }
    if for_arr() != 3i64 { return 9i64 }
    if for_vec() != 3i64 { return 10i64 }
    if cond_cmove(false) != 0i64 { return 11i64 }
    if cond_cmove(true) != 0i64 { return 12i64 }
    let wild: (String,) = (string_from("bb"),)
    let (_,) = wild
    return 0i64"#,
    );
    run_ok(&home, "single", "single_tuple_pos.man", &text);
    let mir = emit_mir(&home, "single", "single_tuple_pos.man", &text);
    assert!(
        mir.contains("(i64,)") && mir.matches(".0").count() >= 2,
        "单元素元组类型应打印 `(i64,)` 且字段访问 `.0`：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 4,
        "条件 move t.0 应有字段守卫/循环 switch：{mir}"
    );

    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let negs = [
        (
            "n1_paren_pat.man",
            format!("{hdr}fn main() i64 {{\n    let t: (i64,) = (1i64,)\n    let (a) = t\n    return a\n}}\n"),
            "E-PARSE-TOKEN",
            "单元素元组写 `(a,)`",
        ),
        (
            "n2_arity.man",
            format!("{hdr}fn main() i64 {{\n    let t: (i64, i64) = (1i64, 2i64)\n    let (a,) = t\n    return a\n}}\n"),
            "E-TYPE-MISMATCH",
            "元组模式有 1 项，却匹配 `(i64, i64)`（2 项）",
        ),
        (
            "n3_non_tuple.man",
            format!("{hdr}fn main() i64 {{\n    let (a,) = 5i64\n    return a\n}}\n"),
            "E-TYPE-MISMATCH",
            "元组模式（1 项）需要元组值/元组结构体",
        ),
        (
            "n4_field.man",
            format!("{hdr}fn main() i64 {{\n    let t: (i64,) = (1i64,)\n    return t.1\n}}\n"),
            "E-FIELD-UNKNOWN",
            "元组没有字段 `1`",
        ),
        (
            "n5_type_arity.man",
            format!("{hdr}fn main() i64 {{\n    let t: (i64, i64) = (1i64,)\n    return 0i64\n}}\n"),
            "E-TYPE-MISMATCH",
            "元组需要 `(i64, i64)`，却得到 `(i64,)`",
        ),
        (
            "n6_display.man",
            format!("{hdr}fn main() i64 {{\n    let t: (i64,) = 5i64\n    return 0i64\n}}\n"),
            "E-TYPE-MISMATCH",
            "`t` 的初始值需要 `(i64,)`，却得到 `i64`",
        ),
        (
            "n7_for_range.man",
            format!("{hdr}fn main() i64 {{\n    for (a,) in 0..3 {{\n        let _x: i64 = a\n    }}\n    return 0i64\n}}\n"),
            "E-PARSE-TOKEN",
            "只能绑定单个变量",
        ),
        (
            "n8_for_empty.man",
            format!("{hdr}fn main() i64 {{\n    let arr: [(i64,); 2] = [(1i64,), (2i64,)]\n    for () in arr {{\n    }}\n    return 0i64\n}}\n"),
            "E-PARSE-TOKEN",
            "`for` 元组解构至少需要 1 项",
        ),
    ];
    for (name, body, code, needle) in negs {
        let s = source("single", name, &body);
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 2027-01-02 GL-04f 余项：match 的元组/元组结构体/结构体模式尚未实现时给出明确 E-UNSUPPORTED
/// （而非含糊的 E-PARSE-TOKEN/E-VARIANT-UNKNOWN），并保持解析恢复；`let` 解构路径不受影响。
#[test]
fn match_tuple_struct_pattern_diagnostics_are_explicit() {
    prepare("matchpat");
    let home = target_home("matchpat");
    let tuple = prog(
        &[r#"fn f(t: (i64, i64)) i64 {
    return match t { (a, b) => a + b }
}"#],
        "    return 0i64",
    );
    check_err(
        &home,
        "matchpat",
        "tuple_match.man",
        &tuple,
        "E-UNSUPPORTED",
        "match 的元组模式尚未支持",
    );
    let ts = prog(
        &[r#"struct P(i64, i64)
fn f(p: P) i64 {
    return match p { P(a, b) => a + b }
}"#],
        "    return 0i64",
    );
    check_err(
        &home,
        "matchpat",
        "tuple_struct_match.man",
        &ts,
        "E-UNSUPPORTED",
        "元组结构体模式尚未支持",
    );
    let st = prog(
        &[r#"struct S { a: i64, b: i64 }
fn f(p: S) i64 {
    return match p { S { a, b } => a + b }
}"#],
        "    return 0i64",
    );
    check_err(
        &home,
        "matchpat",
        "struct_match.man",
        &st,
        "E-UNSUPPORTED",
        "结构体模式尚未支持",
    );
    let _ = std::fs::remove_dir_all(&home);
}
