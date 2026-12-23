//! B2-R8（GL-04f / GAP-19）：**元组结构体** `struct Pair(T1, T2)`——
//! 按位置字段名为 `"0"`/`"1"`…（≥1 项、可尾逗号）；`Pair(a, b)` 构造、`p.0`/`p.1` 读写（含 `&`/`&mut`/`Box` 自动解引用、
//! 嵌套 `w.0.1`、`self.0` 方法、数组/Vec（Copy））；`let (a, b) = p` 按位置解构（含 `&p`、嵌套、owned 字段 move/覆盖）；
//! 构造/字段/丢弃/借用/move 全部走既有结构体路径（字段名即数字串）。
//!
//! 边界（如实）：**元组结构体模式 `S(a, b)` / `match S(..)`** 仍不支持（match 只认枚举/字面量）；
//! **零字段元组结构体 `struct S()`** 报 `E-PARSE-TOKEN`；`offset_of(S, 0)` 取数字字段名不支持（`offset_of` 第二参是标识符）；
//! `let (a, b) = named_struct` 仍拒绝（命名结构体不是元组/元组结构体）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-tuple-struct-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-tuple-struct-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-tuple-struct-home-{tag}"));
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

/// 正例：元组结构体构造/字段/`&`·`&mut` 自动解引用/嵌套/`self.0`/数组/Vec(Copy)/按位置解构（含 `&` 嵌套）。
#[test]
fn tuple_structs_construct_fields_refs_and_destructure_run() {
    prepare("pos");
    let home = target_home("pos");
    let text = prog(
        &[r#"struct Pair(i64, i64)
struct Wrap(Pair, i64)

fn mk() Pair {
    return Pair(3i64, 4i64)
}
fn bump(p: &mut Pair) i64 {
    p.0 = 10i64
    return p.0 + p.1
}
fn read(p: &Pair) i64 {
    return p.0 + p.1
}
impl Pair {
    fn sum(&self) i64 {
        return self.0 + self.1
    }
}
"#],
        r#"    let p: Pair = Pair(1i64, 2i64)
    if p.0 != 1i64 { return 1i64 }
    if p.1 != 2i64 { return 2i64 }
    if p.sum() != 3i64 { return 3i64 }
    let mut q: Pair = mk()
    if read(&q) != 7i64 { return 4i64 }
    if bump(&mut q) != 14i64 { return 5i64 }
    if q.0 != 10i64 { return 6i64 }
    q.1 = 4i64
    if q.sum() != 14i64 { return 7i64 }
    let (a, b) = q
    if a + b != 14i64 { return 8i64 }
    let (c, d) = &p
    if c + d != 3i64 { return 9i64 }
    let w: Wrap = Wrap(Pair(5i64, 6i64), 7i64)
    if w.0.1 != 6i64 { return 10i64 }
    if w.1 != 7i64 { return 11i64 }
    let mut m: Wrap = Wrap(Pair(1i64, 2i64), 3i64)
    m.0.0 = 9i64
    if m.0.0 != 9i64 { return 12i64 }
    let (mp, mk2) = &m
    if mp.0 + mk2 != 12i64 { return 13i64 }
    let arr: [Pair; 2] = [Pair(1i64, 2i64), Pair(3i64, 4i64)]
    if arr[1].0 != 3i64 { return 14i64 }
    let mut v: Vec<Pair> = vec_new()
    vec_push(v, Pair(7i64, 8i64))
    if v[0].1 != 8i64 { return 15i64 }
    unsafe { vec_free(v) }
    return 0i64"#,
    );
    run_ok(&home, "pos", "tuple_struct_all.man", &text);
    let src = source("pos", "tuple_struct_all.man", &text);
    let (c1, mir, e1) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c1, Some(0), "元组结构体程序应能 --emit-mir：{e1}");
    assert!(
        mir.matches("drop(_").count() >= 1 || mir.contains("VecPush"),
        "{mir}"
    );
    let (c2, _ir, e2) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(c2, Some(0), "元组结构体程序应能 --emit-ir：{e2}");
    let _ = std::fs::remove_dir_all(&home);
}

/// owned 字段 move/覆盖/嵌套字段路径 + 按位置解构（含 `_`）；负例：越界字段/构造元数/构造类型/元组模式元数/
/// 命名结构体解构/零字段/缺 `)`/命名结构体 `.0` 不误当元组。
#[test]
fn tuple_struct_owned_fields_move_reinit_and_diagnostics() {
    prepare("owned");
    let home = target_home("owned");
    let text = prog(
        &[r#"struct Owned(String, i64)
struct S(Owned, i64)
struct Pair(i64, i64)
struct Named {
    a: i64,
    b: i64
}
"#],
        r#"    let mut t: Owned = Owned(string_from("aa"), 1i64)
    let s: String = t.0
    if string_len(s) != 2usize { return 1i64 }
    t.1 = 5i64
    t.0 = string_from("bbb")
    if string_len(t.0) != 3usize { return 2i64 }
    if t.1 != 5i64 { return 3i64 }
    let mut s2: S = S(Owned(string_from("xx"), 2i64), 4i64)
    let x: String = s2.0.0
    if string_len(x) != 2usize { return 4i64 }
    s2.0.0 = string_from("yyy")
    if string_len(s2.0.0) != 3usize { return 5i64 }
    let (y, k) = s2
    if string_len(y.0) != 3usize { return 6i64 }
    if k != 4i64 { return 7i64 }
    let (_, z) = (string_from("cc"), 9i64)
    if z != 9i64 { return 8i64 }
    let p: Pair = Pair(1i64, 2i64)
    let (pa, pb) = p
    if pa + pb != 3i64 { return 9i64 }
    return 0i64"#,
    );
    run_ok(&home, "owned", "owned_tuple_struct.man", &text);
    let mir = emit_mir(&home, "owned", "owned_tuple_struct.man", &text);
    assert!(
        mir.matches("drop(_").count() >= 4,
        "覆盖旧值 + 剩余字段 + `_` 丢弃字段应有 drop（≥4）：{mir}"
    );

    // 负例 1：字段越界 → E-FIELD-UNKNOWN（元组结构体是结构体字段 "0"..；越界即无此字段）。
    check_err(
        &home,
        "owned",
        "oob.man",
        &prog(
            &["struct Pair(i64, i64)\n"],
            "    let p: Pair = Pair(1i64, 2i64)\n    return p.2",
        ),
        "E-FIELD-UNKNOWN",
        "这个结构体没有字段 `2`",
    );
    // 负例 2：构造元数不符 → E-CALL-ARITY。
    check_err(
        &home,
        "owned",
        "ctor_arity.man",
        &prog(
            &["struct Pair(i64, i64)\n"],
            "    let p: Pair = Pair(1i64, 2i64, 3i64)\n    return 0i64",
        ),
        "E-CALL-ARITY",
        "结构体构造需要 2 个字段",
    );
    // 负例 3：构造字段类型不符 → E-TYPE-MISMATCH（字段名即数字串 `1`）。
    check_err(
        &home,
        "owned",
        "ctor_type.man",
        &prog(
            &["struct Pair(i64, i64)\n"],
            "    let p: Pair = Pair(1i64, true)\n    return 0i64",
        ),
        "E-TYPE-MISMATCH",
        "字段 `1`",
    );
    // 负例 4：元组模式元数 ≠ 元组结构体字段数 → E-TYPE-MISMATCH。
    check_err(
        &home,
        "owned",
        "destr_arity.man",
        &prog(
            &["struct Triple(i64, i64, i64)\n"],
            "    let (a, b) = Triple(1i64, 2i64, 3i64)\n    return 0i64",
        ),
        "E-TYPE-MISMATCH",
        "元组模式有 2 项，却匹配 `Triple`（3 项）",
    );
    // 负例 5：命名结构体不可按位置解构 → E-TYPE-MISMATCH。
    check_err(
        &home,
        "owned",
        "destr_named.man",
        &prog(
            &["struct Named {\n    a: i64,\n    b: i64\n}\n"],
            "    let n: Named = Named(1i64, 2i64)\n    let (a, b) = n\n    return 0i64",
        ),
        "E-TYPE-MISMATCH",
        "需要元组值/元组结构体",
    );
    // 负例 6：命名结构体 `.0` 不误当元组。
    check_err(
        &home,
        "owned",
        "named_dot0.man",
        &prog(
            &["struct Named {\n    a: i64,\n    b: i64\n}\n"],
            "    let n: Named = Named(1i64, 2i64)\n    return n.0",
        ),
        "E-FIELD-UNKNOWN",
        "这个结构体没有字段 `0`",
    );
    // 负例 7：零字段元组结构体 → E-PARSE-TOKEN（至少 1 字段）。
    check_err(
        &home,
        "owned",
        "empty.man",
        &prog(&["struct Empty()\n"], "    return 0i64"),
        "E-PARSE-TOKEN",
        "元组结构体至少需要 1 个字段",
    );
    // 负例 8：缺 `)` → 解析错误。
    check_err(
        &home,
        "owned",
        "missing_paren.man",
        &prog(&["struct Pair(i64, i64\n"], "    return 0i64"),
        "E-PARSE-TOKEN",
        "`)`",
    );
    let _ = std::fs::remove_dir_all(&home);
}
