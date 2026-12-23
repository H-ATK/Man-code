//! GAP-03 新一批 R9（2026-12-20）：字段级部分初始化跟踪 + 条件 return / match arm 作用域析构修正。
//!
//! R8 的初始化是「整根」的：`let mut h: H2; h.s = ...` 之后读/借用 `h.s` 仍被保守拒绝（E-UNINIT-USE）、
//! 作用域末不自动 Drop（保守泄漏）、`h = H2(..)` 旧 `h.s` 不析构、全部字段都赋值后 `&h` 仍被拒绝；
//! 同时 R9 发现两处 GL-04a 漏析构/潜在 UB（R7/R1 遗留）：
//! - 条件分支里的 `return` 会把 `live`/`moved` 全局置 dead → 落空路径漏 Drop（`if c { return }` 后
//!   `h.s = a; h.x = b; h.k = 1` 落空末只 drop 旧 `h.s`；R7 的 drop 计数把 return 块 drop 当成了末 drop）；
//! - R1 的 match arm 隐藏局部（bindings / `unbound` / `unbound_enum`）留在函数末才 Drop：未执行 arm 的
//!   隐藏局部在函数末被当活跃处理（未初始化 garbage / 双 free），R7 的 early-return 状态 bug 恰好掩盖了它。
//!
//! R9 修（`l-mir/src/lower.rs`）：
//! - **字段级初始化**：`initialized: Vec<bool>`（整根）+ `init_fields: Vec<HashSet<Vec<String>>>`（根未整体
//!   初始化时已初始化字段路径的规范化极大集合）。字段赋值记录路径；所有字段齐 → 升级为整根已初始化。
//!   读/借用用前缀覆盖判断（`h.s` 初始化后读/`&h.s` 合法；`h.k` 未初始化带字段名拒绝）；作用域末/整体替换/
//!   `return` 只析构**已初始化字段**（逆声明序、跳过 moved；与整根 drop glue 一致）；`h = H2(..)` 先只 drop
//!   已初始化旧字段；`*r = new` 经 `&mut h.s` 先 drop 旧 `h.s`。
//! - **条件 return**：`HirStmt::Return` 快照 `live`/`moved`，`emit_return` 的 Drop/StorageDead 只属于返回块；
//!   返回后恢复（新建局部补 false）→ 落空路径照常 Drop 活跃局部；`moved` 不被返回值的 move 污染。
//! - **match arm 作用域**：`arm_mark = begin_scope()` 提到 arm 的 bindings/隐藏 `unbound`/`unbound_enum`
//!   之前；arm 结束即 Drop + StorageDead（直接 `=> binding` 仍 mark_local_moved 进 result）→ R1 的
//!   「pattern binding 仍留到函数末」边界收口；未执行 arm 的隐藏局部不再在函数末被 Drop。
//! - 诊断码仍 **102**（无新码；新诊断文本带「（字段 `x` 未初始化）」后缀）。
//!
//! 边界：**字段级**循环携带首次初始化仍 `E-UNSUPPORTED`（R19 起**整根**循环携带初始化已有运行时 drop 标志；
//! 字段级仍请循环外先整体初始化）；
//! 数组/元组/枚举载荷的字段级部分初始化未做（`o.arr[i] = v` 不跟踪）；循环后读仍要求循环前已初始化；
//! raw 指针 `*p`（unsafe）仍 GAP-04。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) {
    let d = std::env::temp_dir()
        .join(format!("lanc-partial-init-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-partial-init-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-partial-init-home-{tag}"));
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

const H2_DEF: &str = "struct H2 {\n    s: String,\n    x: String,\n    k: i64\n}\n";
const OUT_DEF: &str =
    "struct In {\n    a: String,\n    b: String\n}\n\nstruct Out {\n    i: In,\n    k: i64\n}\n";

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

/// `--run` 0 + 取 `--emit-mir` / `--emit-ir`。
fn run_case(home: &std::path::Path, tag: &str, name: &str, text: &str) -> (String, String) {
    let src = source(tag, name, text);
    let ps = src.to_str().expect("utf8");
    let (c, out, err) = run_in(home, &["--run", ps]);
    assert_eq!(c, Some(0), "[{name}] --run 应 exit 0：{out}{err}");
    let (c2, mir, e2) = run_in(home, &["--emit-mir", ps]);
    assert_eq!(c2, Some(0), "[{name}] --emit-mir 应成功：{e2}");
    let (c3, ir, e3) = run_in(home, &["--emit-ir", ps]);
    assert_eq!(c3, Some(0), "[{name}] --emit-ir 应成功：{e3}");
    (mir, ir)
}

/// 截取 IR 里的 `@main` 函数体（drop 调用计数只算 main；drop glue 定义里的递归调用不算）。
fn main_ir(ir: &str) -> &str {
    let Some(start) = ir.find("define i64 @main(") else {
        return "";
    };
    let rest = &ir[start..];
    let end = rest.find("\n}\n").map(|i| i + 3).unwrap_or(rest.len());
    &rest[..end]
}

fn main_drop_calls(ir: &str) -> usize {
    main_ir(ir).matches("call void @__man_drop_").count()
}

/// 正例：字段级部分初始化——只析构已初始化字段、字段读/借用、重赋值先 drop 旧字段、全部字段齐升级整根、
/// 部分整体赋值只 drop 已初始化旧字段、嵌套字段、循环内已初始化字段重赋值、两分支都赋值。
#[test]
fn partial_field_init_drops_initialized_fields_and_upgrades() {
    prepare("pos");
    let home = target_home("pos");

    // 1) 只初始化 s：作用域末只 drop `h.s`（不整根、不 drop 未初始化的 x/k）；旧 R7/R8：无 drop（泄漏）。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "only_s_scope.man", &text);
    assert!(
        mir.contains("drop(_1.s)"),
        "只应 drop 已初始化字段 h.s：{mir}"
    );
    assert!(
        !mir.contains("drop(_1)"),
        "根未整体初始化，不应整根 drop：{mir}"
    );
    assert!(!mir.contains("drop(_1.x)"), "x 未初始化，不应 drop：{mir}");
    assert!(!mir.contains("drop(_1.k)"), "k 未初始化，不应 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 1, "main 只 1 处 drop h.s：{ir}");

    // 2) 读已初始化字段（旧 R8 保守拒绝）：`string_len(h.s)`。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    if string_len(h.s) != 2usize { return 1i64 }
    return 0i64"#,
    );
    run_ok(&home, "pos", "read_inited_field.man", &text);

    // 3) 两个字段都初始化（k 未）：drop x、drop s（逆声明序），不整根。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    h.x = string_from("bb")
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "two_fields.man", &text);
    assert!(
        mir.contains("drop(_1.x)"),
        "应 drop 已初始化字段 h.x：{mir}"
    );
    assert!(
        mir.contains("drop(_1.s)"),
        "应 drop 已初始化字段 h.s：{mir}"
    );
    assert!(
        !mir.contains("drop(_1)"),
        "k 未初始化，不应整根 drop：{mir}"
    );
    assert!(
        mir.find("drop(_1.x)").unwrap() < mir.find("drop(_1.s)").unwrap(),
        "按逆声明序 drop：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 2, "main 2 处 drop：{ir}");

    // 4) 全部字段都初始化 → 升级为整根已初始化：`&h` 合法、末 drop 整根（`drop(_1)`）。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    h.x = string_from("bb")
    h.k = 1i64
    let r: &H2 = &h
    if string_len(r.s) != 2usize { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "all_fields_borrow.man", &text);
    assert!(mir.contains("drop(_1)"), "全字段齐 → 整根 drop：{mir}");
    // `if ... { return 1 }` 的 return 块与落空末各 drop 整根一次。
    assert!(
        mir.matches("drop(_1)").count() == 2,
        "return 块 + 落空末各一次：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 2, "main 2 处整根 drop：{ir}");

    // 5) 字段重赋值：第二次赋值先 drop 旧 h.s；末 drop 新 h.s（各一次；旧 R8 全漏）。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    h.s = string_from("bbb")
    if string_len(h.s) != 3usize { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "field_reassign.man", &text);
    assert_eq!(
        mir.matches("drop(_1.s)").count(),
        3,
        "旧字段 + return 块 + 末新字段：{mir}"
    );
    assert!(
        mir.find("drop(_1.s)").unwrap() < mir.rfind("_1.s = ").unwrap(),
        "旧字段 drop 在第二次 store 之前：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 3, "main 3 处 drop：{ir}");

    // 6) 部分初始化后整体赋值：先只 drop 已初始化旧字段 h.s（不 drop 未初始化 x），再存新 H，末 drop 新 H。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    h = H2(string_from("bb"), string_from("cc"), 1i64)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "partial_whole_assign.man", &text);
    assert!(
        mir.contains("drop(_1.s)"),
        "整体替换前应只 drop 已初始化旧字段 h.s：{mir}"
    );
    assert!(
        !mir.contains("drop(_1.x)"),
        "旧 x 未初始化，不应 drop：{mir}"
    );
    assert!(
        mir.find("drop(_1.s)").unwrap() < mir.rfind("_1 = ").unwrap(),
        "旧 h.s drop 在整体 store 之前：{mir}"
    );
    assert!(mir.contains("drop(_1)"), "末 drop 新 H：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "旧 h.s + 末新 H：{ir}");

    // 7) 全字段齐后移走一个字段：末只 drop 剩余字段 x；不整根 drop（s 已移走）；不双 free。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    h.x = string_from("bb")
    h.k = 1i64
    let g: String = h.s
    if string_len(g) != 2usize { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "all_then_move_field.man", &text);
    assert!(mir.contains("drop(_1.x)"), "剩余字段 h.x 应 drop：{mir}");
    assert!(!mir.contains("drop(_1)"), "s 已移走，不应整根 drop：{mir}");
    assert!(
        !mir.contains("drop(_1.s)"),
        "s 已移走，不应 drop 旧 s：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 4, "return 块(g+x) + 末(g+x)：{ir}");

    // 8) 部分初始化后移走字段再重新赋值：移动后旧值不 drop；新值末 drop；g 末 drop。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    let g: String = h.s
    h.s = string_from("bbb")
    if string_len(g) != 2usize { return 1i64 }
    if string_len(h.s) != 3usize { return 2i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "move_then_reassign.man", &text);
    assert_eq!(
        mir.matches("drop(_1.s)").count(),
        3,
        "return1 + return2 + 末 drop 新 h.s（移走的旧值不 drop）：{mir}"
    );
    assert!(
        mir.find("drop(_1.s)").unwrap() > mir.rfind("_1.s = ").unwrap(),
        "不应对已移走旧值 drop：{mir}"
    );
    assert_eq!(
        main_drop_calls(&ir),
        6,
        "return1(h.s+g) + return2(h.s+g) + 末(h.s+g)：{ir}"
    );

    // 9) 嵌套字段：`o.i.a` 只 drop 到字段级；`o.i` 两字段齐 → 升为 `o.i`；再加 k → 整根。
    let text = prog(
        &[OUT_DEF],
        r#"    let mut o: Out
    o.i.a = string_from("aa")
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "nested_one.man", &text);
    assert!(
        mir.contains("drop(_1.i.a)"),
        "只 drop 已初始化 o.i.a：{mir}"
    );
    assert!(!mir.contains("drop(_1)"), "不应整根 drop o：{mir}");
    assert!(
        !mir.contains("drop(_1.i)"),
        "o.i 未全初始化，不应 drop 整 o.i：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 1, "main 1 处 drop：{ir}");

    let text = prog(
        &[OUT_DEF],
        r#"    let mut o: Out
    o.i.a = string_from("aa")
    o.i.b = string_from("bb")
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "nested_two.man", &text);
    assert!(
        mir.contains("drop(_1.i)"),
        "o.i 两字段齐 → drop 整 o.i：{mir}"
    );
    assert!(!mir.contains("drop(_1)"), "o.k 未初始化，不整根：{mir}");
    assert_eq!(main_drop_calls(&ir), 1);

    // 10) 嵌套 + 全部字段齐：`&o` 合法、末 drop 整根。
    let text = prog(
        &[OUT_DEF],
        r#"    let mut o: Out
    o.i.a = string_from("aa")
    o.i.b = string_from("bb")
    o.k = 1i64
    let r: &Out = &o
    if string_len(r.i.a) != 2usize { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "nested_all.man", &text);
    assert!(mir.contains("drop(_1)"), "全字段齐 → 整根 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "return 块 + 落空末：{ir}");

    // 11) 循环内已初始化字段重赋值：每轮 drop 旧 h.s + 末 drop → MIR 2 处；旧 R8 因根未初始化直接
    //     E-UNSUPPORTED（循环内首次初始化 owned 局部 h）→ R9 合法。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    for i in 0..2 {
        h.s = string_from("bb")
        if string_len(h.s) != 2usize { return 1i64 }
    }
    if string_len(h.s) != 2usize { return 2i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "loop_field_reassign.man", &text);
    // 循环内 `if len != 2 { return }` 的 return 块也 drop h.s → 循环体 drop(旧) + 循环内 return 块 +
    // 循环后 return 块 + 末 drop = 4 处（运行时第 1 轮 drop 初始旧值、第 2 轮 drop 上轮旧值、末 drop）。
    assert_eq!(
        mir.matches("drop(_1.s)").count(),
        4,
        "循环体旧值 + 2 个 return 块 + 末：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 4, "main 4 处 drop：{ir}");

    // 12) 两分支都初始化 s → if 后读/借用合法，末只 drop s。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    let c: bool = true
    if c {
        h.s = string_from("aa")
    } else {
        h.s = string_from("bbb")
    }
    if string_len(h.s) != 2usize { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "branch_both_s.man", &text);
    assert!(mir.contains("drop(_1.s)"), "末 drop h.s：{mir}");
    assert!(!mir.contains("drop(_1)"), "x/k 未初始化，不整根：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "return 块 + 末：{ir}");

    // 13) 两分支都把所有字段赋值 → if 后整根已初始化（`&h` 合法），末 drop 整根。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    let c: bool = true
    if c {
        h.s = string_from("aa")
        h.x = string_from("bb")
        h.k = 1i64
    } else {
        h.s = string_from("cc")
        h.x = string_from("dd")
        h.k = 2i64
    }
    let r: &H2 = &h
    if string_len(r.s) != 2usize { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "branch_all_fields.man", &text);
    assert!(mir.contains("drop(_1)"), "两分支全字段齐 → 整根：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "return 块 + 落空末：{ir}");

    // 14) 先赋 Copy 字段 k，再赋 s/x → 同样升级整根（`&h` 合法）。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.k = 1i64
    h.s = string_from("aa")
    h.x = string_from("bb")
    let r: &H2 = &h
    if r.k != 1i64 { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "copy_field_first.man", &text);
    assert!(mir.contains("drop(_1)"), "全字段齐 → 整根：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "return 块 + 落空末：{ir}");

    // 15) `&mut h.s` + `*r = new`：先 drop 旧 `*r`（h.s），末 drop 新 h.s；不整根。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2
    h.s = string_from("aa")
    let r: &mut String = &mut h.s
    *r = string_from("bbb")
    if string_len(h.s) != 3usize { return 1i64 }
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "mutref_partial_field.man", &text);
    assert_eq!(
        mir.matches("drop(").count(),
        3,
        "旧 *r + return 块 h.s + 末 h.s：{mir}"
    );
    assert!(mir.contains("drop(_1.s)"), "末 drop h.s：{mir}");
    assert_eq!(
        main_drop_calls(&ir),
        3,
        "旧 *r + return 块 h.s + 末 h.s：{ir}"
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// 负例：部分初始化后的未初始化字段读/借用/整根读/整根借用/drop；单分支/异字段分支/循环首次初始化；
/// 嵌套未初始化字段；`&o` 在仅 `o.i` 全初始化时仍拒绝。正例：先赋值后借用/重赋值、`&o.i`、循环前初始化。
#[test]
fn partial_init_reads_and_control_flow_are_checked() {
    prepare("neg");
    let home = target_home("neg");

    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "read_uninit_field.man",
            prog(
                &[H2_DEF],
                r#"    let mut h: H2
    h.s = string_from("aa")
    return string_len(h.x) as i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `h`（字段 `x` 未初始化）",
        ),
        (
            "borrow_root_partial.man",
            prog(
                &[H2_DEF],
                r#"    let mut h: H2
    h.s = string_from("aa")
    let r: &H2 = &h
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "不能借用未初始化的局部 `h`",
        ),
        (
            "move_root_partial.man",
            prog(
                &[H2_DEF],
                r#"    let mut h: H2
    h.s = string_from("aa")
    let g: H2 = h
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `h`",
        ),
        (
            "drop_root_partial.man",
            prog(
                &[H2_DEF],
                r#"    let mut h: H2
    h.s = string_from("aa")
    drop(h)
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `h`",
        ),
        (
            "borrow_uninit_field.man",
            prog(
                &[H2_DEF],
                r#"    let mut h: H2
    h.s = string_from("aa")
    let q: &String = &h.x
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "不能借用未初始化的局部 `h`（字段 `x` 未初始化）",
        ),
        (
            "branch_one_sided.man",
            prog(
                &[H2_DEF],
                r#"    let mut h: H2
    let c: bool = true
    if c {
        h.s = string_from("aa")
    }
    return string_len(h.s) as i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `h`（字段 `s` 未初始化）",
        ),
        (
            "branch_different_fields.man",
            prog(
                &[H2_DEF],
                r#"    let mut h: H2
    let c: bool = true
    if c {
        h.s = string_from("aa")
    } else {
        h.x = string_from("bb")
    }
    return string_len(h.s) as i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `h`（字段 `s` 未初始化）",
        ),
        (
            "loop_first_init_field.man",
            prog(
                &[H2_DEF],
                r#"    let mut h: H2
    for i in 0..2 {
        h.s = string_from("aa")
    }
    return 0i64"#,
            ),
            "E-UNSUPPORTED",
            "不能在循环内首次初始化 owned 局部 `h`",
        ),
        (
            "nested_read_uninit.man",
            prog(
                &[OUT_DEF],
                r#"    let mut o: Out
    o.i.a = string_from("aa")
    return string_len(o.i.b) as i64"#,
            ),
            "E-UNINIT-USE",
            "读取未初始化的局部 `o`（字段 `i.b` 未初始化）",
        ),
        (
            "nested_borrow_root_partial.man",
            prog(
                &[OUT_DEF],
                r#"    let mut o: Out
    o.i.a = string_from("aa")
    o.i.b = string_from("bb")
    let r: &Out = &o
    return 0i64"#,
            ),
            "E-UNINIT-USE",
            "不能借用未初始化的局部 `o`",
        ),
    ];
    for (name, text, code, needle) in cases {
        check_err(&home, "neg", name, &text, code, needle);
    }

    // 正例 1：`&h.s` 借用 + 重赋值（R7 旧负例 `borrow_partial_struct` 在 R9 合法）；NLL 下借用先结束。
    run_ok(
        &home,
        "neg",
        "borrow_inited_field.man",
        &prog(
            &[H2_DEF],
            r#"    let mut h: H2
    h.s = string_from("aa")
    let q: &String = &h.s
    if string_len(*q) != 2usize { return 1i64 }
    h.s = string_from("bbb")
    if string_len(h.s) != 3usize { return 2i64 }
    return 0i64"#,
        ),
    );
    // 正例 2：嵌套 `&o.i`（i 两字段齐）合法；再赋 k 后 `&o` 合法。
    run_ok(
        &home,
        "neg",
        "nested_i_then_root.man",
        &prog(
            &[OUT_DEF],
            r#"    let mut o: Out
    o.i.a = string_from("aa")
    o.i.b = string_from("bb")
    let r: &In = &o.i
    if string_len(r.a) != 2usize { return 1i64 }
    o.k = 1i64
    let q: &Out = &o
    if string_len(q.i.b) != 2usize { return 2i64 }
    return 0i64"#,
        ),
    );
    // 正例 3：两分支都赋 s、不同值 → 分支后读合法。
    run_ok(
        &home,
        "neg",
        "branch_both_s_read.man",
        &prog(
            &[H2_DEF],
            r#"    let mut h: H2
    let c: bool = true
    if c {
        h.s = string_from("aa")
    } else {
        h.s = string_from("bbb")
    }
    if string_len(h.s) != 2usize { return 1i64 }
    return 0i64"#,
        ),
    );

    let _ = std::fs::remove_dir_all(&home);
}
