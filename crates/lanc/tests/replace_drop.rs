//! GAP-03 新一批 R7（2026-12-20）：赋值/替换旧值析构（GL-04a/GL-11c）+ `*b = …` 非 Copy 写回 + 未初始化使用拒绝。
//!
//! 旧代码实测（`--check` 0、`--run` 0；MIR 无旧值 drop）：
//! - `let mut s = string_from("aaaa"); s = string_from("bb")` → MIR `_1 = string_from(..); _1 = string_from(..)`（旧堆泄漏）；
//! - `h = H(string_from("bb"), 2)`（整体重赋值）、`h.s = string_from("bb")`（字段重赋值）→ 旧 `h.s` 泄漏；
//! - `let r: &mut String = &mut s; *r = string_from("bb")` → MIR `_3.* = string_from(..)`，旧 `*r` 泄漏；
//! - `*b = string_from("bb")`（`Box<String>`）→ `E-ASSIGN-IMMUTABLE`「Box 元素是非 Copy 有析构值：`*b = …` 写回暂不支持」；
//! - `let mut s: String; let r: &mut String = &mut s; *r = string_from("abc")` → `--check` 0（未初始化旧值将被析构/读取）；
//!   `let mut b: Box<String>; *b = string_from("x")` → `--check` 0、`--run` 非 0（写穿未初始化 Box 指针）。
//!
//! R7 修（`l-mir/src/lower.rs` + `l-borrow/src/move_check.rs` + `l-hir/src/check.rs`）：
//! - 赋值/替换前**先析构旧值**：RHS 先落到临时（RHS 可借用/移走旧目标），再 `drop_old_for_assign`（整根用
//!   `emit_remaining_drops`：部分 move 只析构剩余字段/整根 move 跳过；字段/下标/解引用用 `Drop { place }`），
//!   最后把临时 move 进目标并重新初始化。覆盖 `s = new`、`h = H(..)`、`h.s = new`、`*r = new`（`&mut T`）、
//!   `*b = new`（Box 非 Copy 写回放开；drop 旧 `*b` + 复用盒分配）、`r.s = new`（经 `&mut` 字段）。
//! - 初始化跟踪：`let mut x: T`（无初值）→ 未初始化；首次 `x = …` 不析构旧值；整体赋值后算初始化；
//!   未初始化局部不自动析构（避免对未初始化字段调 drop glue）；`x = x` 自赋值保持 no-op；`s = idstr(s)`
//!   （RHS 移走再赋回）按「先求值 RHS → 旧值已被移走 → 不重复析构 → 存回」工作。
//! - `move_check`：整根目标曾 move/drop 后**重新初始化**合法（Rust 语义 `drop(s); s = new` / `let g = s; s = new`；
//!   祖先被 move 时写字段仍非法）。
//! - 未初始化使用拒绝：新码 **`E-UNINIT-USE`**（102）——`&x`/`&mut x` 借用或 `*p` 解引用未初始化局部
//!   （`let mut s: T` 未赋值；部分初始化的聚合 `let mut h: H; h.s = ..; &h.s` 也保守拒绝）。
//! - 仍不做/边界：`Vec<String>` 下标写 `v[i] = owned` 仍 `E-UNSUPPORTED`（用 `vec_set`——其 helper 已析构旧元素）；
//!   部分初始化聚合的剩余字段/借用、`for` 循环变量借用（旧保守冲突）、方法接收者/普通读取未初始化（GAP-04）、
//!   raw 指针 `*p` 未初始化（unsafe）仍是边界；`*r` replace/`swap` 原语未做。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-replace-drop-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-replace-drop-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-replace-drop-home-{tag}"));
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

const H_DEF: &str = "struct H {\n    s: String,\n    k: i64\n}\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

/// 截取 IR 里的 `@main` 函数体（drop 调用计数只算 main；drop glue 定义里的递归调用不算）。
fn main_ir(ir: &str) -> &str {
    let Some(start) = ir.find("define i64 @main(") else {
        return "";
    };
    let rest = &ir[start..];
    let end = rest[1..]
        .find("\ndefine ")
        .map(|i| i + 1)
        .unwrap_or(rest.len());
    &rest[..end]
}

fn main_drop_calls(ir: &str) -> usize {
    main_ir(ir).matches("call void @__man_drop_").count()
}

/// 运行 + 取 MIR/IR（run 必须 exit 0）。
fn run_case(home: &std::path::Path, tag: &str, name: &str, text: &str) -> (String, String) {
    let src = source(tag, name, text);
    let path = src.to_str().expect("utf8");
    let (c, out, err) = run_in(home, &["--run", path]);
    assert_eq!(c, Some(0), "[{name}] --run 应 exit 0：{out}{err}");
    let (c, mir, err) = run_in(home, &["--emit-mir", path]);
    assert_eq!(c, Some(0), "[{name}] --emit-mir 应成功：{err}");
    let (c, ir, err) = run_in(home, &["--emit-ir", path]);
    assert_eq!(c, Some(0), "[{name}] --emit-ir 应成功：{err}");
    (mir, ir)
}

/// 负例：`--check` 必须 exit 1，且含诊断码与说明。
fn check_err(home: &std::path::Path, tag: &str, name: &str, text: &str, code: &str, needle: &str) {
    let src = source(tag, name, text);
    let (c, out, err) = run_in(home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
    assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
    assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
}

/// 正例：赋值/替换旧值析构——MIR 旧值 drop 在 store 之前、IR main 里 drop 调用次数正确；
/// 以及未初始化首次赋值不 drop、部分 move 重赋值不重复 drop、自赋值/移出再赋回不双析构。
#[test]
fn reassign_and_replace_drops_old_value() {
    prepare("pos");
    let home = target_home("pos");

    // 1) 局部 String 连续两次重赋值：old1 drop → store1；old2 drop → store2；end drop。
    let text = prog(
        &[],
        r#"    let mut s: String = string_from("aaaa")
    if string_len(s) != 4usize { return 1i64 }
    s = string_from("bb")
    if string_len(s) != 2usize { return 2i64 }
    s = string_from("cccccc")
    if string_len(s) != 6usize { return 3i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "local_reassign.man", &text);
    // R9：条件分支里的 `return` 现在各自析构活跃局部（旧 R7 计数 3 是「return 块 1 + 重赋值 2」，
    // 落空路径末漏 drop）。修正后 = 3 个 return 块 + 2 次重赋值 + 末 drop = 6。
    assert_eq!(
        mir.matches("drop(_1)").count(),
        6,
        "旧值两次 + 3 个 return 块 + 作用域末：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 6, "main 应 6 处 drop 调用：{ir}");
    assert!(
        mir.find("drop(_1)").unwrap() < mir.rfind("_1 = ").unwrap(),
        "旧值 drop 必须在重赋值 store 之前：{mir}"
    );

    // 2) 整体 struct 重赋值：drop(old h) → store new H → end drop。
    let text = prog(
        &[H_DEF],
        r#"    let mut h: H = H(string_from("aaaa"), 1i64)
    h = H(string_from("bb"), 2i64)
    if string_len(h.s) != 2usize || h.k != 2i64 { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "struct_reassign.man", &text);
    assert_eq!(
        mir.matches("drop(_1)").count(),
        3,
        "旧 H + return 块 + 落空末：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 3);
    assert!(
        mir.find("drop(_1)").unwrap() < mir.rfind("_1 = ").unwrap(),
        "旧 H 先析构：{mir}"
    );

    // 3) 字段重赋值：drop(h.s old) → store → end drop(h)。
    let text = prog(
        &[H_DEF],
        r#"    let mut h: H = H(string_from("aaaa"), 1i64)
    h.s = string_from("bb")
    if string_len(h.s) != 2usize || h.k != 1i64 { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "field_reassign.man", &text);
    assert_eq!(
        mir.matches("drop(").count(),
        3,
        "旧字段 + return 块 h + 落空末 h：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 3);
    assert!(mir.contains("drop(_1.s)"), "字段旧值 drop：{mir}");
    assert!(
        mir.find("drop(_1.s)").unwrap() < mir.find("_1.s = ").unwrap(),
        "旧字段先析构再存新值：{mir}"
    );

    // 4) 经 `&mut H` 字段重赋值（函数内 `r.s = new`）。
    let set_def = "fn set(r: &mut H) {\n    r.s = string_from(\"bb\")\n}\n";
    let text = prog(
        &[H_DEF, set_def],
        r#"    let mut h: H = H(string_from("aaaa"), 1i64)
    set(&mut h)
    if string_len(h.s) != 2usize || h.k != 1i64 { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "mutref_field.man", &text);
    assert!(
        mir.contains("drop(_0.*.s)"),
        "`r.s = new` 先 drop 旧 `*r.s`：{mir}"
    );
    assert!(
        mir.find("drop(_0.*.s)").unwrap() < mir.find("_0.*.s = ").unwrap(),
        "旧 `*r.s` 先析构：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 2, "main：return 块 h + 末 h：{ir}");

    // 5) `*r = new`（&mut String）与 `*r = string_from(&*r)`（RHS 借用旧值 → 先求值 RHS 再 drop）。
    let text = prog(
        &[],
        r#"    let mut s: String = string_from("abc")
    let r: &mut String = &mut s
    *r = string_from(&*r)
    if string_len(*r) != 3usize { return 1i64 }
    *r = string_from("bbbb")
    if string_len(s) != 4usize { return 2i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "mutref_replace.man", &text);
    assert_eq!(
        main_drop_calls(&ir),
        5,
        "两次替换各 drop 旧 *r + 两个 return 块 s + 末 s：{ir}"
    );
    assert!(mir.contains("drop(_3.*)"), "*r 旧值 drop：{mir}");
    assert!(
        mir.find("drop(_3.*)").unwrap() < mir.find("_3.* = ").unwrap(),
        "旧 *r 先析构：{mir}"
    );
    // RHS 借用旧值：`_6 = string_from(copy _5)` 必须在第一次 `drop(_3.*)` 之前。
    assert!(
        mir.find("string_from(copy _5)").unwrap() < mir.find("drop(_3.*)").unwrap(),
        "RHS 必须先于旧值析构求值：{mir}"
    );

    // 6) `*b = new`（Box<String> 非 Copy 写回）+ box_take：drop 旧 `*b` → 存新 → box_take → drop String。
    let text = prog(
        &[],
        r#"    let mut b: Box<String> = box_new(string_from("aaaa"))
    *b = string_from("bb")
    if string_len(*b) != 2usize { return 1i64 }
    let s: String = box_take(b)
    if string_len(s) != 2usize { return 2i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "box_replace.man", &text);
    assert!(mir.contains("drop(_1.*)"), "Box 旧元素 drop：{mir}");
    assert!(
        mir.find("drop(_1.*)").unwrap() < mir.find("_1.* = ").unwrap(),
        "旧 `*b` 先析构：{mir}"
    );
    assert_eq!(
        main_drop_calls(&ir),
        4,
        "旧 *b + return 块 Box + return 块 String + 末 String：{ir}"
    );
    assert!(mir.contains("box_take("), "box_take 仍可用：{mir}");

    // 7) `*b = new`（Box<H> 含 String 字段）：旧 H.s 析构，box_take 取回新 H。
    let text = prog(
        &[H_DEF],
        r#"    let mut b: Box<H> = box_new(H(string_from("aaaa"), 1i64))
    *b = H(string_from("bb"), 2i64)
    let h: H = box_take(b)
    if string_len(h.s) != 2usize || h.k != 2i64 { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "box_struct_replace.man", &text);
    assert!(mir.contains("drop(_1.*)"), "Box<H> 旧值 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 3, "旧 *b + return 块 H + 末 H：{ir}");

    // 8) `let mut s: T`（无初值）首次赋值不析构旧值；第二次才析构。
    let text = prog(
        &[],
        r#"    let mut s: String
    s = string_from("abc")
    if string_len(s) != 3usize { return 1i64 }
    s = string_from("bbbb")
    if string_len(s) != 4usize { return 2i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "uninit_then_reassign.man", &text);
    assert_eq!(
        main_drop_calls(&ir),
        4,
        "首次不 drop；第二次 old + 两个 return 块 + 末 new：{ir}"
    );
    assert_eq!(mir.matches("drop(").count(), 4, "MIR 四处 drop：{mir}");
    // 首次 store 前没有 drop：第一个 drop 必须在第二个（replace）store 之后。
    let last_store = mir.rfind("_1 = ").unwrap();
    assert!(
        mir.find("drop(").unwrap() < last_store,
        "replace 旧值 drop 在第二次 store 之前：{mir}"
    );
    // 首次 `_1 = string_from` 之前无 drop。
    let first_store = mir.find("_1 = ").unwrap();
    assert!(
        mir.find("drop(").unwrap() > first_store,
        "首次赋值前不得 drop 未初始化旧值：{mir}"
    );

    // 9) 循环内重赋值：每轮 drop 旧值（MIR 循环体 1 处 + 末 1 处）；运行 3 轮后值正确。
    let text = prog(
        &[],
        r#"    let mut s: String = string_from("x")
    for i in 0..3 {
        s = string_from("ab")
        if string_len(s) != 2usize { return 1i64 }
    }
    if string_len(s) != 2usize { return 2i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "loop_reassign.man", &text);
    assert_eq!(
        mir.matches("drop(_1)").count(),
        4,
        "循环体 1 + 循环内 return 块 1 + 循环后 return 块 1 + 末 1：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 4);
    assert!(
        mir.find("drop(_1)").unwrap() < mir.rfind("_1 = _").unwrap(),
        "循环体旧值 drop 在 store 之前：{mir}"
    );

    // 10) 部分 move 后整体重赋值：`h = H(h.s, 2)` 移走 h.s → 旧 h 不整根 drop（不双析构），只剩末 drop。
    let text = prog(
        &[H_DEF],
        r#"    let mut h: H = H(string_from("aaaaaaaa"), 1i64)
    h = H(h.s, 2i64)
    if string_len(h.s) != 8usize || h.k != 2i64 { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "partial_move_reassign.man", &text);
    assert_eq!(
        main_drop_calls(&ir),
        2,
        "旧 h.s 已移进新 H；return 块 + 末 drop 各一次：{ir}"
    );
    assert_eq!(
        mir.matches("drop(").count(),
        2,
        "MIR return 块 + 末 drop：{mir}"
    );
    assert!(
        mir.find("drop(").unwrap() > mir.find("_1 = _4").or_else(|| mir.find("_1 = _")).unwrap(),
        "重赋值前不得 drop 旧 h：{mir}"
    );

    // 11) 自赋值 `s = s` / `h.s = h.s`：no-op，不 drop、不双析构。
    let text = prog(
        &[H_DEF],
        r#"    let mut s: String = string_from("abc")
    s = s
    if string_len(s) != 3usize { return 1i64 }
    let mut h: H = H(string_from("xy"), 1i64)
    h.s = h.s
    if string_len(h.s) != 2usize { return 2i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "self_assign.man", &text);
    // return1 块 drop s(1)；return2 块 drop h+s(2,3)；末 drop h+s(4,5) = 5。
    assert_eq!(
        main_drop_calls(&ir),
        5,
        "两个 return 块 + 末 drop s + h：{ir}"
    );
    assert_eq!(
        mir.matches("drop(").count(),
        5,
        "自赋值无中间 drop（仅 return 块 + 末）：{mir}"
    );
    assert!(mir.contains("_1 = _1"), "自赋值保持原样：{mir}");

    // 12) RHS 移走再赋回：`s = idstr(s)` → 旧 s 移进调用、返回后存回；不析构旧值、不双析构。
    let id_def = "fn idstr(x: String) String {\n    return x\n}\n";
    let text = prog(
        &[id_def],
        r#"    let mut s: String = string_from("abc")
    s = idstr(s)
    if string_len(s) != 3usize { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "move_out_and_back.man", &text);
    assert_eq!(
        main_drop_calls(&ir),
        2,
        "旧 s 移出后不重复析构；return 块 + 末 drop：{ir}"
    );
    assert_eq!(
        mir.matches("drop(").count(),
        2,
        "MIR return 块 + 末 drop：{mir}"
    );
    assert!(mir.contains("call fn#"), "RHS 调用在 MIR：{mir}");
    assert!(
        mir.find("drop(").unwrap() > mir.rfind("_1 = ").unwrap(),
        "移出再赋回不 drop 旧值：{mir}"
    );

    // 13) Vec<String>：`vec_set`/`vec_clear` 的 owned 元素替换/清空仍走按元素析构 helper（R225/R226）。
    let text = prog(
        &[],
        r#"    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("aaaa"))
    vec_push(v, string_from("bb"))
    vec_set(v, 0usize, string_from("cc"))
    if vec_len(v) != 2usize { return 1i64 }
    vec_clear(v)
    if vec_len(v) != 0usize { return 2i64 }
    return 0i64"#,
    );
    let (_mir, ir) = run_case(&home, "pos", "vec_owned_replace.man", &text);
    assert!(
        ir.contains("@__man_vec_set_2"),
        "vec_set owned helper：{ir}"
    );
    assert!(
        ir.contains("@__man_vec_drop_elems_2"),
        "vec_clear 逐元素析构 helper：{ir}"
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// 负例：未初始化借用/解引用 → `E-UNINIT-USE`；不可变 Box 写 → `E-ASSIGN-IMMUTABLE`；
/// 正例：赋值后借用/解引用、match 绑定借用、`&*b`/`&mut *r` 合法。
#[test]
fn uninit_use_rejected_and_borrow_after_init_allowed() {
    prepare("neg");
    let home = target_home("neg");

    check_err(
        &home,
        "neg",
        "borrow_uninit_string.man",
        &prog(&[], "    let mut s: String\n    let r: &String = &s\n    if string_len(*r) != 0usize { return 1i64 }\n    return 0i64"),
        "E-UNINIT-USE",
        "不能借用未初始化的局部 `s`",
    );
    check_err(
        &home,
        "neg",
        "mut_borrow_uninit_string.man",
        &prog(
            &[],
            "    let mut s: String\n    let r: &mut String = &mut s\n    return 0i64",
        ),
        "E-UNINIT-USE",
        "不能借用未初始化的局部 `s`",
    );
    check_err(
        &home,
        "neg",
        "borrow_uninit_copy.man",
        &prog(&[], "    let x: i64\n    let r: &i64 = &x\n    if *r != 0i64 { return 1i64 }\n    return 0i64"),
        "E-UNINIT-USE",
        "不能借用未初始化的局部 `x`",
    );
    check_err(
        &home,
        "neg",
        "borrow_partial_struct_uninit_field.man",
        &prog(
            &[H_DEF],
            "    let mut h: H\n    h.s = string_from(\"a\")\n    let q: &i64 = &h.k\n    if *q != 0i64 { return 1i64 }\n    return 0i64",
        ),
        "E-UNINIT-USE",
        "不能借用未初始化的局部 `h`（字段 `k` 未初始化）",
    );
    check_err(
        &home,
        "neg",
        "uninit_box_write.man",
        &prog(
            &[],
            "    let mut b: Box<String>\n    *b = string_from(\"x\")\n    return 0i64",
        ),
        "E-UNINIT-USE",
        "不能解引用未初始化的局部 `b`",
    );
    check_err(
        &home,
        "neg",
        "uninit_box_read.man",
        &prog(&[], "    let b: Box<i64>\n    return *b"),
        "E-UNINIT-USE",
        "不能解引用未初始化的局部 `b`",
    );
    check_err(
        &home,
        "neg",
        "uninit_ref_deref.man",
        &prog(&[], "    let r: &i64\n    return *r"),
        "E-UNINIT-USE",
        "不能解引用未初始化的局部 `r`",
    );
    check_err(
        &home,
        "neg",
        "uninit_box_borrow.man",
        &prog(
            &[],
            "    let b: Box<i64>\n    let r: &i64 = &*b\n    return 0i64",
        ),
        "E-UNINIT-USE",
        "不能解引用未初始化的局部 `b`",
    );
    check_err(
        &home,
        "neg",
        "immut_box_write.man",
        &prog(&[], "    let b: Box<String> = box_new(string_from(\"a\"))\n    *b = string_from(\"b\")\n    return 0i64"),
        "E-ASSIGN-IMMUTABLE",
        "Box 绑定没有用 `let mut` 声明",
    );

    // 正例 1：`let mut s: T` 先赋值后借用/解引用 / 重赋值。
    let text = prog(
        &[],
        r#"    let mut s: String
    s = string_from("abc")
    let r: &String = &s
    if string_len(*r) != 3usize { return 1i64 }
    let q: &mut String = &mut s
    if string_len(*q) != 3usize { return 2i64 }
    *q = string_from("dddd")
    if string_len(s) != 4usize { return 3i64 }
    return 0i64"#,
    );
    let src = source("pos", "borrow_after_init.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "赋值后借用/解引用/经 &mut 替换应允许：{out}{err}"
    );

    // 正例 2：match 绑定（owned 载荷绑定局部）借用合法。
    let text = prog(
        &[
            "enum E {\n    A(String),\n    B\n}\n",
            "fn lenref(s: &String) usize {\n    return string_len(*s)\n}\n",
        ],
        r#"    let e: E = E::A(string_from("abc"))
    let n: usize = match e {
        E::A(v) => lenref(&v),
        E::B => 0usize
    }
    if n != 3usize { return 1i64 }
    return 0i64"#,
    );
    let src = source("pos", "match_bind_borrow.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "match 绑定局部借用应允许：{out}{err}");

    // 正例 3：已初始化 Box 的 `&*b` 借用读 + `*b` 写回。
    let text = prog(
        &[],
        r#"    let mut b: Box<String> = box_new(string_from("abc"))
    let r: &String = &*b
    if string_len(*r) != 3usize { return 1i64 }
    *b = string_from("dddd")
    if string_len(*b) != 4usize { return 2i64 }
    return 0i64"#,
    );
    let src = source("pos", "box_borrow_after_init.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "已初始化 Box 的借用读/写回应允许：{out}{err}");

    let _ = std::fs::remove_dir_all(&home);
}
