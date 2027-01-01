//! GAP-03 新一批 R8（2026-12-20）：初始化分析第二刀——跨分支/循环 may-init 保守化 + 未初始化读取/方法接收者拒绝。
//!
//! R7 只拦「显式 `&x`/`&mut x`/`*p` 对未初始化局部」；但初始化标记是**线性**更新的：`if c { s = ... }`
//! 之后把 s 当成已初始化，`let r = &mut s; *r = new` 会析构未初始化旧值（旧 `--run` **116**）；读未初始化
//! （`string_len(s)`、`h.k`、`x+1`、`let g = s`、`useit(x)`、`for x in v`、`match e`）旧 check 0、garbage/崩溃；
//! 方法接收者 `p.get()` 旧 check 0 / run 1；`let mut b: Box<String>; if c { b = .. }; *b = new` 同类。
//!
//! R8 修（`l-mir/src/lower.rs`）：
//! - **may-init**：`if` 两分支各自从 if 前状态开始，按落空分支取**交集**（无 else 的分支视为保持 before；
//!   `return`/`break`/`continue` 的分支不参与交集）；`else { ... }`（parser 包成 `If{cond:true}`）按块线性降级；
//!   `while`/`for`/`for-each`/`loop` 循环体从进入前状态开始、循环后恢复进入前状态（循环可能 0 次执行；
//!   `break` 路径赋值也不计入）；分支/循环内新建局部补 false 保持 `initialized` 与 `locals` 对齐。
//! - **循环内首次初始化 owned 局部**：R8 时明确 `E-UNSUPPORTED`；**R19（GAP-03 第十二刀）起支持**——未初始化声明的
//!   owned 局部分配**运行时 drop 标志**（`<init-flag:x>` bool 局部，初值 false；整体初始化/字段齐升级 → true；
//!   覆盖旧值先按 flag 析构；作用域末按 flag 守卫析构；显式 `drop` 后清 false；`if`/循环合并取 **may-init 并集**）。
//!   循环前后**读**仍按 must-init：循环内首次初始化后直接读仍 `E-UNINIT-USE`（要读请在两分支/循环外先初始化）。
//!   **字段级**循环携带首次初始化仍 `E-UNSUPPORTED`（flag 只覆盖整根；字段级请循环外先整体初始化）。
//!   已初始化后循环内重赋值（R7）仍每轮 drop 旧值（带 flag 时按 flag 守卫）。
//! - **读取拒绝 `E-UNINIT-USE`**：`lower_operand`（操作数/实参/条件/返回/`let` 右侧以外的路径读）、
//!   `lower_expr` Local（`let g = s`/闭包捕获）、Field 读（`h.k`/切片 `.len`）、Index 读（`v[i]`/`a[i]`）、
//!   切片基址、`drop(s)`、match 被匹配值（含字面量 match）、for-each 被遍历 Vec、方法接收者（`p.get()`；
//!   「不能调用未初始化的局部 `p` 的方法」）→ `E-UNINIT-USE`；`&x`/`&mut x`/`*p` 仍是 R7 的借用/解引用守卫。
//! - 状态：**门 1583 预期 / 诊断码 102**（R8 无新码）。
//!
//! 边界：部分初始化聚合（`let mut h: H; h.s = a;`）的字段级初始化跟踪（R9）对**条件/循环字段级**初始化仍不设
//! 运行时标志（读 `h.s` 按 must-init 保守 `E-UNINIT-USE`；字段级循环携带首次初始化 `E-UNSUPPORTED`；条件字段级
//! 初始化在作用域末只析构静态确定字段 → 另一路径可能泄漏，见 P-76）；R19 flag 只覆盖**整根**初始化；
//! 同一局部在某路径被移出/显式 drop、另一路径仅整体初始化时，作用域末保守按「已整根移走」跳过守卫 drop
//! （另一路径可能泄漏；避免混用）；显式 `drop` 仍要求静态确定已初始化（may-init 显式 drop → `E-UNINIT-USE`）；
//! 未初始化读取经方法接收者已拦，但其它隐式读取/raw 指针 `*p`（unsafe）仍是 GAP-04 边界；`match` 各 arm
//! 内赋值（arm body 为单表达式，无赋值语句）不参与 may-init 交集。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-init-flow-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-init-flow-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-init-flow-home-{tag}"));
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

const P_DEF: &str = "struct P {\n    x: i64\n}\n\nimpl P {\n    fn get(&self) i64 {\n        return self.x\n    }\n}\n";
const H_DEF: &str = "struct H {\n    s: String,\n    k: i64\n}\n";
const E_DEF: &str = "enum E {\n    A(i64),\n    B\n}\n";
const USEIT_DEF: &str = "fn useit(x: i64) i64 {\n    return x\n}\n";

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

/// 负例：分支/循环 may-init 保守（`if c { s = .. }` 后借用/读 → E-UNINIT-USE；循环内首次初始化 owned 本身
/// R19 起允许，但循环后读仍 E-UNINIT-USE；Copy 分支/循环后读同样拒绝）；正例：两分支都赋值、else-if 链、
/// if 后赋值、分支内使用、循环前已初始化再循环内重赋值、循环体新局部、Copy 两分支都赋值。
#[test]
fn branch_and_loop_init_flow_is_conservative() {
    prepare("flow");
    let home = target_home("flow");

    // 1) `if c { s = .. }`（无 else）后 `&mut s` + `*r = new`：R7 旧代码 check 0 / run 116。
    check_err(
        &home,
        "flow",
        "if_then_mutref.man",
        &prog(
            &[],
            r#"    let mut s: String
    let c: bool = true
    if c {
        s = string_from("abc")
    }
    let r: &mut String = &mut s
    *r = string_from("zz")
    if string_len(*r) != 2usize { return 1i64 }
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "不能借用未初始化的局部 `s`",
    );
    // 2) `if c { s = .. }` 后直接读。
    check_err(
        &home,
        "flow",
        "if_then_read.man",
        &prog(
            &[],
            r#"    let mut s: String
    let c: bool = true
    if c {
        s = string_from("abc")
    }
    return string_len(s) as i64"#,
        ),
        "E-UNINIT-USE",
        "读取未初始化的局部 `s`",
    );
    // 3) 嵌套 if（内层两分支/单分支）后读。
    check_err(
        &home,
        "flow",
        "nested_if_read.man",
        &prog(
            &[],
            r#"    let mut s: String
    let c: bool = true
    if c {
        if c {
            s = string_from("abc")
        }
    }
    if string_len(s) != 3usize { return 1i64 }
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "读取未初始化的局部 `s`",
    );
    // 4) `if c { s = .. }` 后 `let g = s`。
    check_err(
        &home,
        "flow",
        "if_then_let_move.man",
        &prog(
            &[],
            r#"    let mut s: String
    let c: bool = true
    if c {
        s = string_from("abc")
    }
    let g: String = s
    if string_len(g) != 3usize { return 1i64 }
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "读取未初始化的局部 `s`",
    );
    // 5) R19 起循环内首次初始化 owned 局部**允许**（运行时 drop 标志）；但**循环后直接读**仍按 must-init →
    //    E-UNINIT-USE（要读请先在循环外初始化或两分支都赋值）。while / for / loop 三形态。
    for (name, body) in [
        (
            "while_first_init",
            r#"    let mut s: String
    let mut i: i64 = 0i64
    while i < 1i64 {
        s = string_from("abc")
        i = i + 1i64
    }
    return string_len(s) as i64"#,
        ),
        (
            "for_first_init",
            r#"    let mut s: String
    for i in 0..3 {
        s = string_from("abc")
    }
    return string_len(s) as i64"#,
        ),
        (
            "loop_first_init",
            r#"    let mut s: String
    loop {
        s = string_from("abc")
        break
    }
    return string_len(s) as i64"#,
        ),
    ] {
        let text = prog(&[], body);
        check_err(
            &home,
            "flow",
            &format!("{name}.man"),
            &text,
            "E-UNINIT-USE",
            "读取未初始化的局部 `s`",
        );
    }
    // 6) Copy 局部：if 单分支赋值后读 → 仍拒绝（may-init）；循环内赋值后读也拒绝（循环可 0 次）。
    check_err(
        &home,
        "flow",
        "copy_if_read.man",
        &prog(
            &[],
            r#"    let mut x: i64
    let c: bool = true
    if c {
        x = 1i64
    }
    let y = x + 1i64
    return y"#,
        ),
        "E-UNINIT-USE",
        "读取未初始化的局部 `x`",
    );
    check_err(
        &home,
        "flow",
        "copy_loop_read.man",
        &prog(
            &[],
            r#"    let mut x: i64
    for i in 0..2 {
        x = i as i64
    }
    return x"#,
        ),
        "E-UNINIT-USE",
        "读取未初始化的局部 `x`",
    );

    // 正例 1：if/else 两分支都赋值 → 之后借用/读合法。
    run_ok(
        &home,
        "flow",
        "both_branches.man",
        &prog(
            &[],
            r#"    let mut s: String
    let c: bool = true
    if c {
        s = string_from("abc")
    } else {
        s = string_from("xy")
    }
    let r: &String = &s
    if string_len(*r) != 3usize { return 1i64 }
    return 0i64"#,
        ),
    );
    // 正例 2：else-if 链每层都有赋值。
    run_ok(
        &home,
        "flow",
        "else_if_chain.man",
        &prog(
            &[],
            r#"    let mut s: String
    let c: bool = false
    if c {
        s = string_from("aa")
    } else if c {
        s = string_from("bbb")
    } else {
        s = string_from("cccc")
    }
    if string_len(s) != 4usize { return 1i64 }
    return 0i64"#,
        ),
    );
    // 正例 3：if 后整体赋值 → 合法（else 路径随后赋值）。
    run_ok(
        &home,
        "flow",
        "assign_after_if.man",
        &prog(
            &[],
            r#"    let mut s: String
    let c: bool = true
    if c {
        s = string_from("abc")
    }
    s = string_from("xy")
    if string_len(s) != 2usize { return 1i64 }
    return 0i64"#,
        ),
    );
    // 正例 4：分支内赋值后立刻在分支内使用。
    run_ok(
        &home,
        "flow",
        "use_inside_branch.man",
        &prog(
            &[],
            r#"    let mut s: String
    let c: bool = true
    if c {
        s = string_from("abc")
        if string_len(s) != 3usize { return 1i64 }
    }
    return 0i64"#,
        ),
    );
    // 正例 5：循环前已初始化 → 循环内重赋值（R7 旧值析构）仍合法。
    run_ok(
        &home,
        "flow",
        "loop_preinit_reassign.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("init")
    for i in 0..3 {
        s = string_from("ab")
        if string_len(s) != 2usize { return 1i64 }
    }
    if string_len(s) != 2usize { return 2i64 }
    return 0i64"#,
        ),
    );
    // 正例 6：循环体内 `let` 新局部（每轮新值，非循环携带）。
    run_ok(
        &home,
        "flow",
        "loop_body_local.man",
        &prog(
            &[],
            r#"    let mut total: usize = 0usize
    for i in 0..3 {
        let s: String = string_from("ab")
        total = total + string_len(s)
    }
    if total != 6usize { return 1i64 }
    return 0i64"#,
        ),
    );
    // 正例 7：循环前已初始化的局部在 if 分支内重赋值（分支后仍算已初始化）。
    run_ok(
        &home,
        "flow",
        "if_assign_preinit.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("aaaa")
    let c: bool = false
    if c {
        s = string_from("bb")
    }
    if string_len(s) != 4usize { return 1i64 }
    return 0i64"#,
        ),
    );
    // 正例 8：Copy 局部两分支都赋值 → 之后读合法。
    run_ok(
        &home,
        "flow",
        "copy_both_branches.man",
        &prog(
            &[],
            r#"    let mut x: i64
    let c: bool = true
    if c {
        x = 1i64
    } else {
        x = 2i64
    }
    if x + 1i64 != 2i64 { return 1i64 }
    return 0i64"#,
        ),
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// 负例：读取/析构/自赋值/返回/字段/条件/运算/`let` 移值/实参/for 遍历/下标/match/方法接收者的未初始化局部
/// → `E-UNINIT-USE`；正例：先赋值后读/方法/调用/遍历合法；部分初始化聚合仅写字段不读仍允许（边界）。
#[test]
fn uninit_reads_and_method_receivers_are_rejected() {
    prepare("read");
    let home = target_home("read");

    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "read_builtin_arg.man",
            prog(
                &[],
                r#"    let mut s: String
    return string_len(s) as i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `s`",
        ),
        (
            "drop_uninit.man",
            prog(
                &[],
                r#"    let mut s: String
    drop(s)
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "未初始化的局部 `s`",
        ),
        (
            "self_assign_uninit.man",
            prog(
                &[],
                r#"    let mut s: String
    s = s
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `s`",
        ),
        (
            "return_uninit.man",
            prog(
                &["fn pick() String {\n    let s: String\n    return s\n}\n"],
                "    let x: String = pick()\n    return 0i64",
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `s`",
        ),
        (
            "field_read_uninit.man",
            prog(
                &[H_DEF],
                r#"    let h: H
    return h.k"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `h`",
        ),
        (
            "if_cond_uninit.man",
            prog(
                &[],
                r#"    let c: bool
    if c { return 1i64 }
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `c`",
        ),
        (
            "binop_uninit.man",
            prog(
                &[],
                r#"    let x: i64
    let y = x + 1i64
    return y"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `x`",
        ),
        (
            "let_move_uninit.man",
            prog(
                &[],
                r#"    let s: String
    let g: String = s
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `s`",
        ),
        (
            "for_each_uninit_vec.man",
            prog(
                &[],
                r#"    let v: Vec<i64>
    let mut total: i64 = 0i64
    for x in v {
        total = total + x
    }
    return total"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `v`",
        ),
        (
            "call_arg_uninit.man",
            prog(
                &[USEIT_DEF],
                r#"    let x: i64
    return useit(x)"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `x`",
        ),
        (
            "method_receiver_uninit.man",
            prog(
                &[P_DEF],
                r#"    let p: P
    if p.get() != 0i64 { return 1i64 }
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "不能调用未初始化的局部 `p` 的方法",
        ),
        (
            "vec_index_uninit.man",
            prog(
                &[],
                r#"    let v: Vec<i64>
    return v[0]"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `v`",
        ),
        (
            "array_index_uninit.man",
            prog(
                &[],
                r#"    let a: [i64; 2]
    return a[0]"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `a`",
        ),
        (
            "match_literal_uninit.man",
            prog(
                &[],
                r#"    let x: i64
    let r: i64 = match x {
        0i64 => 1i64,
        _ => 2i64
    }
    return r"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `x`",
        ),
        (
            "match_enum_uninit.man",
            prog(
                &[E_DEF],
                r#"    let e: E
    let r: i64 = match e {
        E::A(x) => x,
        E::B => 0i64
    }
    return r"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `e`",
        ),
    ];
    for (name, text, code, needle) in cases {
        check_err(&home, "read", name, &text, code, needle);
    }

    // 正例：先整体赋值后，读/方法/调用/索引/遍历都合法。
    run_ok(
        &home,
        "read",
        "after_init_ops.man",
        &prog(
            &[P_DEF, USEIT_DEF],
            r#"    let mut s: String
    s = string_from("abc")
    if string_len(s) != 3usize { return 1i64 }
    let mut p: P
    p = P(7i64)
    if p.get() != 7i64 { return 2i64 }
    let mut x: i64
    x = 4i64
    if useit(x + 1i64) != 5i64 { return 3i64 }
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    vec_push(v, 2i64)
    let mut total: i64 = 0i64
    for e in v {
        total = total + e
    }
    if total != 3i64 { return 4i64 }
    return 0i64"#,
        ),
    );
    // 边界：未初始化聚合只写字段、不读 → 允许（字段级初始化跟踪未做；作用域末保守不 drop）。
    run_ok(
        &home,
        "read",
        "partial_init_write_only.man",
        &prog(
            &[H_DEF],
            "    let mut h: H\n    h.s = string_from(\"a\")\n    return 0i64",
        ),
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// R19（GAP-03 第十二刀）：条件/循环携带首次初始化 → **运行时 drop 标志**（`<init-flag:s>` bool 局部）：
/// 允许整根循环内首次初始化；覆盖旧值先按 flag 析构；作用域末按 flag 守卫析构（`if`/`for`/`while`/`loop`、break、
/// 条件分支、返回路径）；字段级循环携带首次初始化仍 `E-UNSUPPORTED`；may-init 显式 drop 仍 `E-UNINIT-USE`。
#[test]
fn conditional_and_loop_carried_init_use_runtime_drop_flags() {
    prepare("flag");
    let home = target_home("flag");
    // 正例：各种条件/循环首次初始化 + 覆盖 + return/drop 路径；run 0（不泄漏/不双 free 的运行时证据）。
    run_ok(
        &home,
        "flag",
        "loop_cond_init.man",
        &prog(
            &[],
            r#"    let mut s: String
    for i in 0..3 {
        if i == 0i32 {
            s = string_from("aa")
        }
    }
    return 0i64"#,
        ),
    );
    run_ok(
        &home,
        "flag",
        "loop_uncond_init_overwrite.man",
        &prog(
            &[],
            r#"    let mut s: String
    for i in 0..3 {
        s = string_from("aa")
    }
    s = string_from("bbb")
    return 0i64"#,
        ),
    );
    run_ok(
        &home,
        "flag",
        "while_cond_init.man",
        &prog(
            &[],
            r#"    let mut s: String
    let mut i: i64 = 0i64
    while i < 3i64 {
        if i == 0i64 {
            s = string_from("aa")
        }
        i = i + 1i64
    }
    return 0i64"#,
        ),
    );
    run_ok(
        &home,
        "flag",
        "loop_break_init.man",
        &prog(
            &[],
            r#"    let mut s: String
    loop {
        s = string_from("aa")
        break
    }
    return 0i64"#,
        ),
    );
    run_ok(
        &home,
        "flag",
        "if_runtime_cond.man",
        &prog(
            &["fn f(c: bool) i64 {
    let mut s: String
    if c {
        s = string_from(\"aa\")
    }
    return 0i64
}
"],
            "    let a: i64 = f(true)
    let b: i64 = f(false)
    return a + b",
        ),
    );
    run_ok(
        &home,
        "flag",
        "if_both_init_read.man",
        &prog(
            &["fn f(c: bool) i64 {
    let mut s: String
    if c {
        s = string_from(\"aa\")
    } else {
        s = string_from(\"bbb\")
    }
    return string_len(s) as i64
}
"],
            "    if f(true) + f(false) != 5i64 { return 1i64 }
    return 0i64",
        ),
    );
    run_ok(
        &home,
        "flag",
        "return_in_branch.man",
        &prog(
            &["fn f(c: bool) i64 {
    let mut s: String
    if c {
        s = string_from(\"aa\")
        return string_len(s) as i64
    }
    return 0i64
}
"],
            "    if f(true) != 2i64 { return 1i64 }
    if f(false) != 0i64 { return 2i64 }
    return 0i64",
        ),
    );
    run_ok(
        &home,
        "flag",
        "drop_in_branch.man",
        &prog(
            &["fn f(c: bool) i64 {
    let mut s: String
    if c {
        s = string_from(\"aa\")
        drop(s)
    }
    return 0i64
}
"],
            "    return f(true) + f(false)",
        ),
    );
    run_ok(
        &home,
        "flag",
        "overwrite_existing_in_loop.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("init")
    for i in 0..3 {
        if i == 1i32 {
            s = string_from("new")
        }
    }
    if string_len(s) != 3usize { return 1i64 }
    return 0i64"#,
        ),
    );
    run_ok(
        &home,
        "flag",
        "vec_loop_init.man",
        &prog(
            &[],
            r#"    let mut v: Vec<i64>
    for i in 0..3 {
        v = vec_new()
        vec_push(v, i as i64)
    }
    return 0i64"#,
        ),
    );
    // MIR 证据：整根循环首次初始化生成 drop 标志（main 里 `_2: bool` 标志：`_2 = const false` 声明、`_2 = const true`
    // 整体初始化、`switch copy _2` 守卫、`drop(_1)`；`--emit-mir` 不打印局部名，按本小型程序的编号断言）。
    let src = source(
        "flag",
        "flag_mir.man",
        &prog(
            &[],
            r#"    let mut s: String
    for i in 0..3 {
        s = string_from("aa")
    }
    return 0i64"#,
        ),
    );
    let (c, out, err) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "flag_mir --emit-mir 应成功：{err}");
    assert!(
        out.contains("_2 = const false") && out.contains("_2 = const true"),
        "应生成 bool 标志局部（false 初始 / true 整体初始化）：{out}"
    );
    assert!(
        out.contains("switch copy _2") && out.contains("drop(_1)"),
        "应有 flag 守卫分支 + 析构：{out}"
    );
    // 字段级循环携带首次初始化仍 E-UNSUPPORTED（flag 只覆盖整根）。
    check_err(
        &home,
        "flag",
        "loop_field_init.man",
        &prog(
            &["struct H {\n    s: String,\n    k: i64\n}\n"],
            r#"    let mut h: H
    for i in 0..3 {
        h.s = string_from("aa")
    }
    return 0i64"#,
        ),
        "E-UNSUPPORTED",
        "循环携带**字段级**初始化未实现",
    );
    // may-init 显式 drop 仍 E-UNINIT-USE（作用域末自动按 flag 析构；显式 drop 需静态确定已初始化）。
    check_err(
        &home,
        "flag",
        "drop_maybe_init.man",
        &prog(
            &[],
            r#"    let mut s: String
    for i in 0..3 {
        s = string_from("aa")
    }
    drop(s)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "未初始化的局部 `s`",
    );
}

/// R21（独立评审 P1 修复）：循环携带首次初始化**每轮覆盖前**按 drop 标志守卫析构旧值（R19 时只在循环末 drop
/// 最后一轮 → 前 n-1 个值泄漏：`for i in 0..3 { s = ... }` MIR 只有循环末 `drop(_1)`，无 in-loop 守卫）。
/// 断言：MIR 里 `drop(_1)` 与 `switch copy _2` 各 **2** 次（循环体覆盖前 + 作用域末）；首个 drop 早于首个赋值；
/// 覆盖型循环（for/while/条件覆盖/loop+break）运行 exit 0；`for` 条件覆盖与 while 同样有 in-loop 守卫。
#[test]
fn loop_carried_init_overwrite_drops_previous_values() {
    prepare("overwrite");
    let home = target_home("overwrite");
    let src = source(
        "overwrite",
        "for_overwrite.man",
        &prog(
            &[],
            r#"    let mut s: String
    for i in 0..3 {
        s = string_from("aa")
    }
    return 0i64"#,
        ),
    );
    let (c, out, err) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "for_overwrite --emit-mir 应成功：{err}");
    assert_eq!(
        out.matches("drop(_1)").count(),
        2,
        "应恰有 2 处整根 drop（循环体内覆盖前 + 作用域末；R19 时只有 1 处）：{out}"
    );
    assert_eq!(
        out.matches("switch copy _2").count(),
        2,
        "应有 2 处 drop 标志守卫（循环体内覆盖前 + 作用域末）：{out}"
    );
    let first_drop = out.find("drop(_1)").expect("应有 drop(_1)");
    let first_store = out.find("_1 = ").expect("应有首次赋值");
    assert!(
        first_drop < first_store,
        "循环体内应先按 flag 析构旧值、再存新值（R21 修复顺序）：{out}"
    );
    // 运行：各种覆盖形态 exit 0（不双 free/不崩溃）。
    run_ok(
        &home,
        "overwrite",
        "for_overwrite_run.man",
        &prog(
            &[],
            r#"    let mut s: String
    for i in 0..3 {
        s = string_from("aa")
    }
    return 0i64"#,
        ),
    );
    run_ok(
        &home,
        "overwrite",
        "while_overwrite.man",
        &prog(
            &[],
            r#"    let mut s: String
    let mut i: i64 = 0i64
    while i < 4i64 {
        s = string_from("bb")
        i = i + 1i64
    }
    return 0i64"#,
        ),
    );
    run_ok(
        &home,
        "overwrite",
        "for_cond_overwrite.man",
        &prog(
            &[],
            r#"    let mut s: String
    for i in 0..4 {
        if i > 0i32 {
            s = string_from("cc")
        }
    }
    return 0i64"#,
        ),
    );
    run_ok(
        &home,
        "overwrite",
        "loop_overwrite_break.man",
        &prog(
            &[],
            r#"    let mut s: String
    let mut i: i64 = 0i64
    loop {
        s = string_from("dd")
        i = i + 1i64
        if i >= 3i64 {
            break
        }
    }
    return 0i64"#,
        ),
    );
    // while 覆盖型：MIR 同样应有 in-loop 守卫 + 作用域末守卫（各 1 次 drop/switch）。
    let src2 = source(
        "overwrite",
        "while_overwrite_mir.man",
        &prog(
            &[],
            r#"    let mut s: String
    let mut i: i64 = 0i64
    while i < 4i64 {
        s = string_from("bb")
        i = i + 1i64
    }
    return 0i64"#,
        ),
    );
    let (c2, out2, err2) = run_in(&home, &["--emit-mir", src2.to_str().expect("utf8")]);
    assert_eq!(c2, Some(0), "while_overwrite --emit-mir 应成功：{err2}");
    assert_eq!(
        out2.matches("drop(_1)").count(),
        2,
        "while 覆盖型应恰有 2 处整根 drop：{out2}"
    );
}

/// B2-R4（GAP-03 混合路径；R21 评审首候选）：**整根条件消费 + 运行时 drop 标志**（`<drop-flag:#根:名>`）：
/// `if c { drop(s) } else { s = new }` 不再误报 `E-DOUBLE-DROP`（运行时按 flag 精确析构）；仅条件 drop 的未 drop 路径
/// 由作用域末守卫补析构（不再泄漏）；条件整根 move 同理；真正「条件 drop 后仍使用」仍 `E-USE-AFTER-MOVE`。
#[test]
fn mixed_conditional_drop_and_reinit_use_drop_flags() {
    prepare("mixed");
    let home = target_home("mixed");

    // 1) 已初始化局部：then drop、else 重新赋值 → 接受；c=true 与 c=false 都 run 0（不双 free/不漏）。
    let drop_else = prog(
        &[r#"fn f(c: bool) i64 {
    let mut s: String = string_from("aa")
    if c {
        drop(s)
    } else {
        s = string_from("bb")
    }
    return 0i64
}
"#],
        "    return f(true) + f(false)",
    );
    run_ok(&home, "mixed", "drop_else_reinit.man", &drop_else);
    let mir = emit_mir(&home, "mixed", "drop_else_reinit.man", &drop_else);
    assert!(
        mir.matches("switch copy _").count() >= 3,
        "应有 if + else 旧值守卫 + 作用域末守卫（≥3 switch）：{mir}"
    );
    assert!(
        mir.matches("drop(_").count() >= 3,
        "应有 then 显式 drop + else 旧值守卫 drop + 作用域末守卫 drop（≥3）：{mir}"
    );
    assert!(
        mir.matches("= const false").count() >= 1 && mir.matches("= const true").count() >= 2,
        "flag 应在 then 被清 false、在 else 重赋值后置 true（false≥1、true≥2）：{mir}"
    );

    // 2) 未初始化声明（R19 `<init-flag:#...>`）：then 初始化+drop、else 初始化 → 混合路径由 flag 守卫，不再误报。
    let flagged = prog(
        &[r#"fn f(c: bool) i64 {
    let mut s: String
    if c {
        s = string_from("aa")
        drop(s)
    } else {
        s = string_from("bb")
    }
    return 0i64
}
"#],
        "    return f(true) + f(false)",
    );
    run_ok(&home, "mixed", "flagged_drop_else_init.man", &flagged);
    let mir2 = emit_mir(&home, "mixed", "flagged_drop_else_init.man", &flagged);
    assert!(
        mir2.matches("switch copy _").count() >= 3 && mir2.matches("= const false").count() >= 2,
        "R19 未初始化标志根在混合路径应发 if + 旧值守卫 + 作用域末守卫（switch≥3、flag false≥2）：{mir2}"
    );

    // 3) 仅条件 drop（无重新赋值）：接受；c=false 路径由作用域末 flag 守卫补析构（不再按静态 moved 整根跳过 → 不泄漏）。
    let drop_only = prog(
        &[r#"fn f(c: bool) i64 {
    let mut s: String = string_from("aa")
    if c {
        drop(s)
    }
    return 0i64
}
"#],
        "    return f(true) + f(false)",
    );
    run_ok(&home, "mixed", "drop_only_branch.man", &drop_only);
    let mir3 = emit_mir(&home, "mixed", "drop_only_branch.man", &drop_only);
    assert!(
        mir3.matches("switch copy _").count() >= 2
            && mir3.matches("drop(_").count() >= 2
            && mir3.matches("= const false").count() >= 1,
        "仅条件 drop 也应有 if + 作用域末 flag 守卫（switch≥2、drop≥2、flag false≥1）：{mir3}"
    );

    // 4) 条件 drop 之后**仍使用** s → 仍应拒绝（静态可能 move：then 路径 s 已 drop）。
    check_err(
        &home,
        "mixed",
        "drop_then_use.man",
        &prog(
            &[r#"fn f(c: bool) i64 {
    let mut s: String = string_from("aa")
    if c {
        drop(s)
    }
    let n: usize = string_len(s)
    return n as i64
}
"#],
            "    return f(false)",
        ),
        "E-USE-AFTER-MOVE",
        "已 move/drop",
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R4：混合路径其余形态——**条件整根 move**（`if c { let t = s }`，else 路径由 flag 守卫析构）、循环内 drop+重新赋值、
/// 嵌套 if、参数根条件 drop（参数也装 flag）。
#[test]
fn mixed_conditional_move_loop_and_param_use_drop_flags() {
    prepare("mixed2");
    let home = target_home("mixed2");

    // 1) 条件整根 move：then 路径 move 进 t（flag=false），else 路径保留 s（flag=true → 作用域末 Drop）。
    let cond_move = prog(
        &[r#"fn f(c: bool) i64 {
    let s: String = string_from("aa")
    if c {
        let t: String = s
        if string_len(t) != 2usize { return 1i64 }
    }
    return 0i64
}
"#],
        "    return f(true) + f(false)",
    );
    run_ok(&home, "mixed2", "cond_move.man", &cond_move);
    let mir = emit_mir(&home, "mixed2", "cond_move.man", &cond_move);
    assert!(
        mir.matches("switch copy _").count() >= 2
            && mir.matches("drop(_").count() >= 1
            && mir.matches("= const false").count() >= 1,
        "条件整根 move 应清 flag 且作用域末有守卫：{mir}"
    );

    // 2) 循环内 drop + 重新赋值：每轮先按 flag 析构旧值；作用域末析构最后值。
    let loop_src = prog(
        &[],
        r#"    let mut s: String = string_from("aa")
    let mut i: i64 = 0i64
    while i < 3i64 {
        drop(s)
        s = string_from("bb")
        i = i + 1i64
    }
    if string_len(s) != 2usize { return 1i64 }
    return 0i64"#,
    );
    run_ok(&home, "mixed2", "loop_drop_reinit.man", &loop_src);
    let mir2 = emit_mir(&home, "mixed2", "loop_drop_reinit.man", &loop_src);
    assert!(
        mir2.matches("switch copy _").count() >= 2
            && mir2.matches("drop(_").count() >= 2
            && mir2.matches("= const false").count() >= 1,
        "循环内 drop+重赋值应有旧值守卫 + 作用域末守卫：{mir2}"
    );

    // 3) 嵌套 if：只在最内层 drop（外/内分支条件都可能不走 → 双层 flag 守卫）。
    let nested = prog(
        &[r#"fn f(a: bool, b: bool) i64 {
    let s: String = string_from("aa")
    if a {
        if b {
            drop(s)
        }
    }
    return 0i64
}
"#],
        "    return f(true, true) + f(true, false) + f(false, true) + f(false, false)",
    );
    run_ok(&home, "mixed2", "nested_drop.man", &nested);

    // 4) 参数根条件 drop：参数也可装 flag（入口 flag=true；drop 清 false；作用域末守卫）。
    let param = prog(
        &[r#"fn take(c: bool, s: String) i64 {
    if c {
        drop(s)
    }
    return 0i64
}
"#],
        "    return take(true, string_from(\"aa\")) + take(false, string_from(\"bb\"))",
    );
    run_ok(&home, "mixed2", "param_drop.man", &param);
    let mir3 = emit_mir(&home, "mixed2", "param_drop.man", &param);
    assert!(
        mir3.matches("switch copy _").count() >= 2
            && mir3.matches("drop(_").count() >= 1
            && mir3.matches("= const false").count() >= 1,
        "参数根条件 drop 应装 flag 并有作用域末守卫：{mir3}"
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R9（GAP-03 字段级混合路径）：**条件字段 move 的运行时 drop 标志**——`if c { let x = p.s }` 在 c=false 路径
/// 不再泄漏 p.s（作用域末按 `<fflag:#根:名.路径>` 守卫析构）；c=true 路径 x 接管、守卫跳过（不双 free）。
/// 覆盖：两字段互斥分支（`if c { s } else { t }`）、嵌套 `p.q.a`/`p.q.b`、元组 `t.0`、三元嵌套、参数根、
/// 只读条件字段（无 move：flag 恒 true → 照常析构）；run 两路 0 + MIR 守卫/清 flag 形状。
#[test]
fn conditional_field_move_uses_field_drop_flags() {
    prepare("field1");
    let home = target_home("field1");
    let text = prog(
        &[r#"struct P {
    s: String,
    t: String,
    n: i64
}
struct Q {
    a: String,
    b: String
}
struct W {
    q: Q,
    k: String
}
struct R {
    a: String,
    b: String,
    c: String
}
fn two(c: bool) i64 {
    let p: P = P(string_from("aa"), string_from("bb"), 1i64)
    if c {
        let x: String = p.s
        if string_len(x) != 2usize { return 1i64 }
    } else {
        let y: String = p.t
        if string_len(y) != 2usize { return 2i64 }
    }
    return p.n
}
fn nested(c: bool) i64 {
    let w: W = W(Q(string_from("aa"), string_from("bb")), string_from("cc"))
    if c {
        let x: String = w.q.a
        if string_len(x) != 2usize { return 1i64 }
    } else {
        let y: String = w.q.b
        if string_len(y) != 2usize { return 2i64 }
    }
    return string_len(w.k) as i64
}
fn tup(c: bool) i64 {
    let t: (String, (String, i64)) = (string_from("aa"), (string_from("bb"), 2i64))
    if c {
        let x: String = t.1.0
        if string_len(x) != 2usize { return 1i64 }
    }
    return t.1.1
}
fn three(x: i64) i64 {
    let p: R = R(string_from("aa"), string_from("bb"), string_from("cc"))
    if x == 0i64 {
        let v: String = p.a
        if string_len(v) != 2usize { return 1i64 }
    } else {
        if x == 1i64 {
            let v: String = p.b
            if string_len(v) != 2usize { return 2i64 }
        } else {
            let v: String = p.c
            if string_len(v) != 2usize { return 3i64 }
        }
    }
    return 0i64
}
fn param(c: bool, p: P) i64 {
    if c {
        let x: String = p.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.n
}
fn ro(c: bool) i64 {
    let p: P = P(string_from("aa"), string_from("bb"), 1i64)
    let mut k: i64 = 0i64
    if c {
        k = string_len(p.s) as i64
    }
    return k + string_len(p.t) as i64
}
"#],
        r#"    if two(false) != 1i64 { return 1i64 }
    if two(true) != 1i64 { return 2i64 }
    if nested(false) != 2i64 { return 3i64 }
    if nested(true) != 2i64 { return 4i64 }
    if tup(false) != 2i64 { return 5i64 }
    if tup(true) != 2i64 { return 6i64 }
    if three(0i64) != 0i64 { return 7i64 }
    if three(1i64) != 0i64 { return 8i64 }
    if three(2i64) != 0i64 { return 9i64 }
    if param(false, P(string_from("aa"), string_from("bb"), 1i64)) != 1i64 { return 10i64 }
    if param(true, P(string_from("aa"), string_from("bb"), 1i64)) != 1i64 { return 11i64 }
    if ro(false) != 2i64 { return 12i64 }
    if ro(true) != 4i64 { return 13i64 }
    return 0i64"#,
    );
    run_ok(&home, "field1", "field_flags_all.man", &text);
    let mir = emit_mir(&home, "field1", "field_flags_all.man", &text);
    // 守卫形状：字段 drop（`.s)`/`.t)`/`.a)`/`.b)`/`.n)`）+ 清 flag（`= const false`）+ 多次 switch。
    assert!(
        mir.matches(".s)").count() >= 2
            && mir.matches(".t)").count() >= 2
            && mir.matches(".a)").count() >= 1
            && mir.matches(".b)").count() >= 1
            && mir.matches(".c)").count() >= 1,
        "条件字段 move 应有字段级守卫 drop：{mir}"
    );
    assert!(
        mir.matches("= const false").count() >= 6,
        "字段 move 应清字段 flag（= const false）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 10,
        "字段/整根守卫应有多个 switch：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R9 续：条件字段 move 后的**覆盖/整体重赋值**（旧值按 flag 守卫，防双 free；随后置 true）+ 边界负例：
/// 条件字段 move 后读/写混合分支仍 `E-USE-AFTER-MOVE`（move_check 保守，不再泄漏）；`drop(p.s)` 仍 `E-DROP-REF`；
/// 循环携带条件字段 move 仍 `E-USE-AFTER-MOVE`；Box 字段路径不做字段标志（保持旧行为：不双 free、条件移出仍泄漏）。
#[test]
fn conditional_field_move_overwrite_and_boundaries() {
    prepare("field2");
    let home = target_home("field2");
    let text = prog(
        &[r#"struct Q {
    a: String,
    b: String
}
struct P {
    s: String,
    t: String,
    n: i64
}
struct W {
    q: Q,
    k: String
}
fn overwrite(c: bool) i64 {
    let mut p: P = P(string_from("aa"), string_from("bb"), 1i64)
    if c {
        let x: String = p.s
        if string_len(x) != 2usize { return 1i64 }
    }
    p.s = string_from("ccc")
    if string_len(p.s) != 3usize { return 2i64 }
    return p.n
}
fn nested_assign(c: bool) i64 {
    let mut w: W = W(Q(string_from("aa"), string_from("bb")), string_from("cc"))
    if c {
        let x: String = w.q.a
        if string_len(x) != 2usize { return 1i64 }
    }
    w.q.a = string_from("zzz")
    if string_len(w.q.a) != 3usize { return 2i64 }
    if string_len(w.q.b) != 2usize { return 3i64 }
    return string_len(w.k) as i64
}
fn whole(c: bool) i64 {
    let mut p: P = P(string_from("aa"), string_from("bb"), 1i64)
    if c {
        let x: String = p.s
        if string_len(x) != 2usize { return 1i64 }
    }
    p = P(string_from("ccc"), string_from("dddd"), 2i64)
    if string_len(p.s) != 3usize { return 2i64 }
    if string_len(p.t) != 4usize { return 3i64 }
    return p.n
}
fn early(c: bool) i64 {
    let p: P = P(string_from("aa"), string_from("bb"), 1i64)
    if c {
        let x: String = p.s
        if string_len(x) != 2usize { return 1i64 }
        return 7i64
    }
    return p.n
}
fn take(s: String) i64 {
    return string_len(s) as i64
}
fn arm(t: i64) i64 {
    let p: P = P(string_from("aa"), string_from("bb"), 1i64)
    let k: i64 = match t {
        0i64 => take(p.s),
        _ => 0i64
    }
    return k + p.n
}
"#],
        r#"    if overwrite(false) != 1i64 { return 1i64 }
    if overwrite(true) != 1i64 { return 2i64 }
    if nested_assign(false) != 2i64 { return 3i64 }
    if nested_assign(true) != 2i64 { return 4i64 }
    if whole(false) != 2i64 { return 5i64 }
    if whole(true) != 2i64 { return 6i64 }
    if early(false) != 1i64 { return 7i64 }
    if early(true) != 7i64 { return 8i64 }
    if arm(0i64) != 3i64 { return 9i64 }
    if arm(1i64) != 1i64 { return 10i64 }
    return 0i64"#,
    );
    run_ok(&home, "field2", "field_flags_overwrite.man", &text);

    // 负例 1：条件字段 move 后读同字段 → E-USE-AFTER-MOVE（保守；不泄漏也不双 free）。
    check_err(
        &home,
        "field2",
        "use_after.man",
        &prog(
            &[r#"struct P {
    s: String,
    t: String,
    n: i64
}
"#],
            r#"    let p: P = P(string_from("aa"), string_from("bb"), 1i64)
    let c: bool = false
    if c { let x: String = p.s }
    return string_len(p.s) as i64"#,
        ),
        "E-USE-AFTER-MOVE",
        "已 move/drop",
    );
    // 负例 2：混合分支后使用 → E-USE-AFTER-MOVE（R4 整根才有 flag 感知；字段混合分支后使用仍保守拒绝）。
    check_err(
        &home,
        "field2",
        "else_assign.man",
        &prog(
            &[r#"struct P {
    s: String,
    t: String,
    n: i64
}
"#],
            r#"    let mut p: P = P(string_from("aa"), string_from("bb"), 1i64)
    let c: bool = false
    if c { let x: String = p.s } else { p.s = string_from("cc") }
    return string_len(p.s) as i64"#,
        ),
        "E-USE-AFTER-MOVE",
        "已 move/drop",
    );
    // 负例 3：循环携带条件字段 move → E-USE-AFTER-MOVE（回边静态 may-move；不引入 UB）。
    check_err(
        &home,
        "field2",
        "loop_field.man",
        &prog(
            &[r#"struct P {
    s: String,
    t: String,
    n: i64
}
"#],
            r#"    let p: P = P(string_from("aa"), string_from("bb"), 1i64)
    for i in 0..3 {
        if i == 2 {
            let x: String = p.s
        }
    }
    return p.n"#,
        ),
        "E-USE-AFTER-MOVE",
        "已 move/drop",
    );
    // 2027-01-01 GL-04a：自有数组字面量下标元素字段 `drop(a[0].s)` 现已允许（原负例转正；见
    // drop_frontend::drop_array_elements_b13r14）；剩余字段 `a[0].t`/`a[0].n` 由作用域末正常析构。
    run_ok(
        &home,
        "field2",
        "drop_index_field.man",
        &prog(
            &[r#"struct P {
    s: String,
    t: String,
    n: i64
}
"#],
            r#"    let a: [P; 1] = [P(string_from("aa"), string_from("bb"), 1i64)]
    drop(a[0].s)
    if a[0].n != 1i64 { return 1i64 }
    return 0i64"#,
        ),
    );
    // 边界：Box 字段路径（`p.b.s`）不做字段级 flag（Box 整棵 Drop 会与移出字段重复析构）——保持旧行为：
    // 条件移出仍可能泄漏（c=false），但**不双 free**；两路 run 均 0。
    let boxed = prog(
        &[r#"struct Q {
    s: String,
    n: i64
}
struct P {
    b: Box<Q>,
    k: String
}
fn run(c: bool) i64 {
    let p: P = P(box_new(Q(string_from("aa"), 1i64)), string_from("cc"))
    if c {
        let x: String = p.b.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.b.n + string_len(p.k) as i64
}
"#],
        r#"    if run(false) != 3i64 { return 1i64 }
    if run(true) != 3i64 { return 2i64 }
    return 0i64"#,
    );
    run_ok(&home, "field2", "box_boundary.man", &boxed);
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R12（GAP-03 未初始化声明根字段级混合路径）：**全叶 drop 标志**——`let mut p: P`（无初值）的字段/元素在
/// 条件/循环内初始化、移动、覆盖时，作用域末/覆盖旧值按**每个 owned 叶**的 `<fflag:#根:名.叶路径>` 守卫
/// （初值 false；字段/整根初始化置 true；move 清 false；未初始化叶不析构）。
/// 覆盖：部分字段初始化 + 条件字段 move（c=false 不再泄漏 s，c=true x 接管）、只初始化单字段 + 条件 move、
/// 整根赋值后条件 move、数组字段常量下标元素初始化 + 条件 move、条件（部分）字段初始化（c=true 析构、c=false 跳过）、
/// 条件初始化另一字段 + move 已初始化字段、循环整根重赋值、未初始化根整根条件 move（R19 路径）。
#[test]
fn uninit_root_field_conditional_move_uses_leaf_drop_flags() {
    prepare("uninit_field");
    let home = target_home("uninit_field");
    let text = prog(
        &[r#"struct P {
    s: String,
    t: String,
    n: i64
}
struct A {
    arr: [String; 2],
    n: i64
}
struct Q {
    s: String,
    n: i64
}
struct B {
    b: Box<Q>,
    k: String
}
fn partial_cmove(c: bool) i64 {
    let mut p: P
    p.s = string_from("aa")
    p.t = string_from("bb")
    p.n = 1i64
    if c {
        let x: String = p.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.n
}
fn partial_only_cmove(c: bool) i64 {
    let mut p: P
    p.s = string_from("aa")
    if c {
        let x: String = p.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return 0i64
}
fn whole_then_cmove(c: bool) i64 {
    let mut p: P
    p = P(string_from("aa"), string_from("bb"), 1i64)
    if c {
        let x: String = p.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.n
}
fn arr_cmove(c: bool) i64 {
    let mut a2: A
    a2.arr[0] = string_from("aa")
    a2.arr[1] = string_from("bb")
    a2.n = 1i64
    if c {
        let x: String = a2.arr[0]
        if string_len(x) != 2usize { return 1i64 }
    }
    return a2.n
}
fn cond_init_all(c: bool) i64 {
    let mut p: P
    if c {
        p.s = string_from("aa")
        p.t = string_from("bb")
        p.n = 1i64
    }
    return 0i64
}
fn cond_init_partial(c: bool) i64 {
    let mut p: P
    if c {
        p.s = string_from("aa")
    }
    return 0i64
}
fn cond_init_move(c: bool) i64 {
    let mut p: P
    p.s = string_from("aa")
    if c {
        p.t = string_from("bb")
    }
    let x: String = p.s
    if string_len(x) != 2usize { return 1i64 }
    return 0i64
}
fn loop_reinit() i64 {
    let mut p: P
    for i in 0..2 {
        p = P(string_from("aa"), string_from("bb"), i as i64)
    }
    return 0i64
}
fn whole_cf_move(c: bool) i64 {
    let mut p: P
    p = P(string_from("aa"), string_from("bb"), 1i64)
    if c {
        let y: P = p
        if y.n != 1i64 { return 1i64 }
    }
    return 0i64
}
fn box_boundary(c: bool) i64 {
    let mut p: B
    p.b = box_new(Q(string_from("aa"), 1i64))
    p.k = string_from("cc")
    if c {
        let x: String = p.b.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.b.n + string_len(p.k) as i64
}
"#],
        r#"    if partial_cmove(false) != 1i64 { return 1i64 }
    if partial_cmove(true) != 1i64 { return 2i64 }
    if partial_only_cmove(false) != 0i64 { return 3i64 }
    if partial_only_cmove(true) != 0i64 { return 4i64 }
    if whole_then_cmove(false) != 1i64 { return 5i64 }
    if whole_then_cmove(true) != 1i64 { return 6i64 }
    if arr_cmove(false) != 1i64 { return 7i64 }
    if arr_cmove(true) != 1i64 { return 8i64 }
    if cond_init_all(false) != 0i64 { return 9i64 }
    if cond_init_all(true) != 0i64 { return 10i64 }
    if cond_init_partial(false) != 0i64 { return 11i64 }
    if cond_init_partial(true) != 0i64 { return 12i64 }
    if cond_init_move(false) != 0i64 { return 13i64 }
    if cond_init_move(true) != 0i64 { return 14i64 }
    if loop_reinit() != 0i64 { return 15i64 }
    if whole_cf_move(false) != 0i64 { return 16i64 }
    if whole_cf_move(true) != 0i64 { return 17i64 }
    if box_boundary(false) != 3i64 { return 18i64 }
    if box_boundary(true) != 3i64 { return 19i64 }
    return 0i64"#,
    );
    run_ok(&home, "uninit_field", "uninit_leaf_flags.man", &text);
    let mir = emit_mir(&home, "uninit_field", "uninit_leaf_flags.man", &text);
    assert!(
        mir.matches(".s)").count() >= 3 && mir.matches(".t)").count() >= 2,
        "未初始化根字段应有叶守卫/静态 drop（.s)/.t)）：{mir}"
    );
    assert!(
        mir.matches(".arr[").count() >= 1,
        "数组字段元素应有守卫/静态 drop（.arr[）：{mir}"
    );
    assert!(
        mir.matches("= const false").count() >= 8 && mir.matches("= const true").count() >= 6,
        "叶 flag 初值/初始化置 true/move 清 false 形状：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 16,
        "多个叶/整根守卫 switch：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R12 续：未初始化声明根的边界与诊断——条件字段 move 后读同字段/整根 `drop` 仍 `E-USE-AFTER-MOVE`（保守）；
/// 部分初始化时 `drop(p)` → `E-UNINIT-USE`；Box 字段（全叶枚举遇 Box → 不做叶标志）保持旧行为（两路 run 0、不双 free）。
#[test]
fn uninit_root_field_conditional_move_diagnostics() {
    prepare("uninit_neg");
    let home = target_home("uninit_neg");
    let cases = [
        (
            "use_after_partial.man",
            r#"struct P { s: String, t: String, n: i64 }
fn main() i64 {
    let mut p: P
    p.s = string_from("aa")
    let c: bool = false
    if c { let x: String = p.s }
    return string_len(p.s) as i64
}
"#,
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "use_after_full.man",
            r#"struct P { s: String, t: String, n: i64 }
fn main() i64 {
    let mut p: P
    p = P(string_from("aa"), string_from("bb"), 1i64)
    let c: bool = false
    if c { let x: String = p.s }
    return string_len(p.s) as i64
}
"#,
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "drop_whole_after_move.man",
            r#"struct P { s: String, t: String, n: i64 }
fn main() i64 {
    let mut p: P
    p = P(string_from("aa"), string_from("bb"), 1i64)
    let c: bool = false
    if c { let x: String = p.s }
    drop(p)
    return 0i64
}
"#,
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "drop_partial.man",
            r#"struct P { s: String, t: String, n: i64 }
fn main() i64 {
    let mut p: P
    p.s = string_from("aa")
    drop(p)
    return 0i64
}
"#,
            "E-UNINIT-USE",
            "先初始化",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("uninit_neg", name, body);
        let (c, _o, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 应含「{needle}」：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R17（GAP-25）：`flag_scan` 一次扫描派生三张候选表（R4 整根 drop 标志 / R9 字段级 / R12 未初始化根全叶）——
/// 同一函数内三类共存、互不串扰：`c=false` 与 `c=true` 两轮 `--run` 都返回 0（守卫路径不泄漏/不双析构；
/// 旧实现由三个 `FlagScan` 各走一遍函数体，合并后三表内容须与旧一致）。
#[test]
fn flag_scan_derives_three_candidate_tables_in_one_function() {
    let home = target_home("flags3");
    let body = |c: &str| {
        format!(
            r#"    let c: bool = {c}
    // R4 整根条件消费 → 整根 drop 标志
    let a: String = string_from("a")
    if c {{ drop(a) }}
    // R9 字段级条件消费 → 字段 drop 标志
    let p = P(string_from("p"), 1i64)
    if c {{ let _x: String = p.s }}
    // R12 未初始化根的条件字段使用 → 全叶标志
    let mut q: P
    q = P(string_from("q"), 2i64)
    if c {{ let _y: String = q.s }}
    return 0i64"#
        )
    };
    for (name, c) in [("flags3_false.man", "false"), ("flags3_true.man", "true")] {
        let text = prog(&[r#"struct P { s: String, k: i64 }"#], &body(c));
        run_ok(&home, "flags3", name, &text);
    }
    let _ = std::fs::remove_dir_all(&home);
}
