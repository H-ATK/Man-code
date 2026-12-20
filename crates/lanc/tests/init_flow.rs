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
//! - **循环内首次初始化 owned 局部**（循环外声明、循环内首次赋值）：第 1 轮未初始化、后续轮有旧值可析构，
//!   需要运行时 drop 标志 → 明确 `E-UNSUPPORTED`「不能在循环内首次初始化 owned 局部 `x`」；先在循环外初始化，
//!   或循环体内 `let` 新局部。已初始化后循环内重赋值（R7）仍每轮 drop 旧值。
//! - **读取拒绝 `E-UNINIT-USE`**：`lower_operand`（操作数/实参/条件/返回/`let` 右侧以外的路径读）、
//!   `lower_expr` Local（`let g = s`/闭包捕获）、Field 读（`h.k`/切片 `.len`）、Index 读（`v[i]`/`a[i]`）、
//!   切片基址、`drop(s)`、match 被匹配值（含字面量 match）、for-each 被遍历 Vec、方法接收者（`p.get()`；
//!   「不能调用未初始化的局部 `p` 的方法」）→ `E-UNINIT-USE`；`&x`/`&mut x`/`*p` 仍是 R7 的借用/解引用守卫。
//! - 状态：**门 1583 预期 / 诊断码 102**（R8 无新码）。
//!
//! 边界：部分初始化聚合（`let mut h: H; h.s = a;`）的**字段级**初始化跟踪未做——读 `h.s`/`&h.s` 仍保守
//! `E-UNINIT-USE`，作用域末不自动 drop（保守泄漏；仅写字段本身允许）；循环携带初始化（先循环外声明、循环内首次
//! 赋值）需 drop 标志 → `E-UNSUPPORTED`；未初始化读取经方法接收者已拦，但其它隐式读取/raw 指针 `*p`（unsafe）
//! 仍是 GAP-04 边界；`match` 各 arm 内赋值（arm body 为单表达式，无赋值语句）不参与 may-init 交集。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join("lanc-init-flow").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir().join("lanc-init-flow").join(tag);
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

/// 负例：分支/循环 may-init 保守（`if c { s = .. }` 后借用/读 → E-UNINIT-USE；循环内首次初始化 owned →
/// E-UNSUPPORTED；Copy 分支/循环后读同样拒绝）；正例：两分支都赋值、else-if 链、if 后赋值、
/// 分支内使用、循环前已初始化再循环内重赋值、循环体新局部、Copy 两分支都赋值。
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
    // 5) 循环内首次初始化循环外声明的 owned 局部（while / for / loop）→ E-UNSUPPORTED。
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
            "E-UNSUPPORTED",
            "不能在循环内首次初始化 owned 局部 `s`",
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
