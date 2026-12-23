//! GAP-03 新一批 R12（2026-12-20）：数组元素级部分初始化 + 常量下标元素级 move/drop（GL-04a）。
//!
//! R9 的字段级初始化为「结构体字段」；R9/R12 边界列着「数组/元组字段级不跟踪」：
//! - 旧代码：`let mut arr: [String; 2]; arr[0] = ...; arr[1] = ...` 两条赋值**静默不计入初始化**
//!   （`mark_place_initialized` 对非 Field 投影 no-op）→ 之后 `arr[0]` 读 `E-UNINIT-USE`；
//!   作用域末 `arr` 不 Drop（泄漏）；`arr[0] = new` 不 drop 旧元素。
//! - 旧代码 **P0 双 free（R12 实测）**：`let mut arr = [a, b]; let s = arr[0]; arr[1] = "ccc"`
//!   → `let s = arr[0]` 把**整根**移动（`move_key` 对 Index 退化为根）；`arr[1] = new` 的
//!   `unmark_place` 又把整根 moved 清掉 → 作用域末整根 Drop 连 `arr[0]` 一起 free →
//!   `--run` **exit 116**（与 `s` 双 free）；`let s = arr[0]; let t = arr[1]` 旧也 E-USE-AFTER-MOVE。
//!
//! R12 落地（`l-mir/src/mir.rs` + `lower.rs` + `l-borrow/src/move_check.rs`）：
//! - `Projection::Index` 增 `const_index: Option<u64>`（降级期记录常量下标；codegen/verify 不变）；
//! - `move_key`/`MoveKey` 支持常量下标 `#i` 段：`arr[0]`、`h.arr[0]`、`arr[0][1]` 元素级初始化/移动/析构；
//!   动态下标仍退化为根（保守；动态写未整体初始化根不计入初始化 → 后续读仍 E-UNINIT-USE）；
//! - `is_initialized`/`mark_place_initialized`/`upgrade_init`/`ty_at_field_path`/`child_segments`：
//!   数组按 `#0..#len-1` 合并（全齐 → 父路径/整根）；结构体+数组嵌套同规则；
//! - 读守卫：数组下标 `arr[i]` 的 `uninit_read_ok` 放到**加完 Index 投影之后**（常量下标按元素判断）；
//! - 析构：`emit_init_drops_at`/`emit_field_drops` 支持数组元素（只 drop 已初始化/未移走元素；
//!   元素 place 用常量下标临时）；`emit_init_field_drops` 整根被移走时不再滴元素（防双 free）；
//! - `AssignOp`：复合赋值读旧值前检查已初始化（旧 `arr[0] += 1` 对未初始化元素静默读垃圾 → 现 E-UNINIT-USE）；
//! - 诊断码仍 **102**（无新码）；未初始化元素诊断带「（元素 `arr[0]` 未初始化）」后缀。
//!
//! 边界：元组源语法当前不支持（`(A, B)` 类型/`t.0` 字段解析报 E-PARSE-TOKEN；布局层 `Tuple` 保留）→
//! 本轮只做数组；动态下标（循环变量/局部）不做元素级（写不计初始化、move 按整根保守）；`drop(arr[0])`
//! 仍受 `drop(v)` 只接受直接局部限制（E-DROP-REF）；`Box` 字段/`*r` 仍按根；raw 指针 GAP-04。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) {
    let d = std::env::temp_dir()
        .join(format!("lanc-array-init-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-array-init-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-array-init-home-{tag}"));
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

const HA_DEF: &str = "struct HA {\n    arr: [String; 2],\n    k: i64\n}\n";

const TAKE_DEF: &str = "fn take(a: [String; 2]) i64 {\n    return string_len(a[0]) as i64\n}\n";

const BORROW_DEF: &str = "fn take_len(a: &[String; 2]) i64 {\n    let _ = a\n    return 2i64\n}\n";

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

/// MIR 里的 drop 行（`drop(`）；含 `[` 的是**元素级** Drop（`drop(_1[_7 x 24])`），否则是整根/局部 Drop。
fn drop_lines(mir: &str) -> Vec<String> {
    mir.lines()
        .filter(|l| l.contains("drop("))
        .map(|l| l.trim().to_string())
        .collect()
}

fn elem_drops(mir: &str) -> usize {
    drop_lines(mir).iter().filter(|l| l.contains('[')).count()
}

fn whole_drops(mir: &str) -> usize {
    drop_lines(mir).iter().filter(|l| !l.contains('[')).count()
}

/// 把 MIR 里的 drop 行拼起来（用于断言路径片段，如 `.arr[`）。
fn drop_text(mir: &str) -> String {
    drop_lines(mir).join("\n")
}

/// 正例：数组元素级部分初始化（初始化/读/重赋值/整根升级/嵌套/if 合并）+ 元素级 move/drop。
#[test]
fn array_elements_partial_init_and_element_moves() {
    prepare("pos");
    let home = target_home("pos");

    // 1) 两元素都赋值 → 升级整根：作用域末整根 Drop（1 次；无元素级 Drop）。
    let text = prog(
        &[],
        r#"    let mut arr: [String; 2]
    arr[0] = string_from("aa")
    arr[1] = string_from("bb")
    assert_eq(string_len(arr[0]), 2usize)
    assert_eq(string_len(arr[1]), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p1_both_init.man", &text);
    assert_eq!(elem_drops(&mir), 0, "整根升级后不应有元素级 drop：{mir}");
    assert_eq!(whole_drops(&mir), 1, "整根只 drop 1 次：{mir}");
    assert_eq!(main_drop_calls(&ir), 1, "IR main 整根 drop 1 次：{ir}");

    // 2) 只初始化 arr[0] → 作用域末只 Drop arr[0]（元素级 1 次；不 drop 未初始化 arr[1]、不整根 Drop）。
    let text = prog(
        &[],
        r#"    let mut arr: [String; 2]
    arr[0] = string_from("aa")
    assert_eq(string_len(arr[0]), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p2_partial_one.man", &text);
    assert_eq!(elem_drops(&mir), 1, "应只 drop 已初始化的 arr[0]：{mir}");
    assert_eq!(whole_drops(&mir), 0, "未整体初始化不应 drop 整根：{mir}");
    assert!(
        drop_text(&mir).contains("_1["),
        "应是对 arr 的元素级 Drop：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 1, "IR main 元素 drop 1 次：{ir}");

    // 3) Copy 数组部分初始化 + 读：无 drop；运行期值正确。
    let text = prog(
        &[],
        r#"    let mut arr: [i64; 2]
    arr[0] = 1i64
    let x: i64 = arr[0]
    assert_eq(x, 1i64)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p3_copy_partial.man", &text);
    assert_eq!(elem_drops(&mir), 0, "Copy 不应有 drop：{mir}");
    assert_eq!(whole_drops(&mir), 0, "Copy 不应有 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 0, "IR 不应有 drop：{ir}");

    // 4) 部分初始化后重赋值同一元素：先 drop 旧 arr[0]（元素级），作用域末再 drop 新 arr[0]（元素级）→ 2 元素级。
    let text = prog(
        &[],
        r#"    let mut arr: [String; 2]
    arr[0] = string_from("aa")
    arr[0] = string_from("bbb")
    assert_eq(string_len(arr[0]), 3usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p4_reinit_partial.man", &text);
    assert_eq!(
        elem_drops(&mir),
        2,
        "旧元素 + 新元素各一次元素级 drop：{mir}"
    );
    assert_eq!(whole_drops(&mir), 0, "未整根初始化：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 元素 drop 2 次：{ir}");

    // 5) 全初始化后重赋值 arr[0]：先 drop 旧 arr[0]（元素级），作用域末整根 drop → 1 元素 + 1 整根。
    let text = prog(
        &[],
        r#"    let mut arr: [String; 2] = [string_from("aa"), string_from("bb")]
    arr[0] = string_from("x")
    assert_eq(string_len(arr[0]), 1usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p5_reinit_full.man", &text);
    assert_eq!(
        elem_drops(&mir),
        1,
        "旧 arr[0] 应在 store 前元素级 drop：{mir}"
    );
    assert_eq!(whole_drops(&mir), 1, "作用域末整根 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 共 2 次 drop：{ir}");
    let old_drop = mir.lines().position(|l| l.contains("drop(_1["));
    let store = mir
        .lines()
        .position(|l| l.contains("_1[") && l.contains(" = "));
    assert!(
        old_drop.is_some() && store.is_some() && old_drop.unwrap() < store.unwrap(),
        "旧 arr[0] 的 drop 应在写入新值（`_1[...] = ...`）之前：{mir}"
    );

    // 6) 部分初始化后整根赋值：先 drop 旧已初始化元素（元素级），再整根新值（作用域末整根 drop）。
    let text = prog(
        &[],
        r#"    let mut arr: [String; 2]
    arr[0] = string_from("aa")
    arr = [string_from("ccc"), string_from("dddd")]
    assert_eq(string_len(arr[1]), 4usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p6_whole_assign.man", &text);
    assert_eq!(elem_drops(&mir), 1, "整根赋值前应 drop 旧 arr[0]：{mir}");
    assert_eq!(whole_drops(&mir), 1, "整根赋值后作用域末整根 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 共 2 次 drop：{ir}");

    // 7) 嵌套字段 h.arr[0]/h.arr[1] + h.k 全齐 → 整根升级（整根 drop 1 次）。
    let text = prog(
        &[HA_DEF],
        r#"    let mut h: HA
    h.arr[0] = string_from("aa")
    h.arr[1] = string_from("bb")
    h.k = 1i64
    assert_eq(string_len(h.arr[1]), 2usize)
    assert_eq(h.k, 1i64)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p7_ha_all.man", &text);
    assert_eq!(elem_drops(&mir), 0, "h 整根升级后不应有元素级 drop：{mir}");
    assert_eq!(whole_drops(&mir), 1, "h 整根 drop 1 次：{mir}");
    assert_eq!(main_drop_calls(&ir), 1, "IR main 整根 drop 1 次：{ir}");

    // 8) 嵌套字段仅 h.arr[0] 初始化 → 只 drop h.arr[0]（元素级；路径含 `.arr[`）。
    let text = prog(
        &[HA_DEF],
        r#"    let mut h: HA
    h.arr[0] = string_from("aa")
    assert_eq(string_len(h.arr[0]), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p8_ha_partial.man", &text);
    assert_eq!(elem_drops(&mir), 1, "只 drop 已初始化的 h.arr[0]：{mir}");
    assert_eq!(whole_drops(&mir), 0, "h 未整体初始化：{mir}");
    assert!(
        drop_text(&mir).contains(".arr["),
        "元素 drop 路径应含 .arr[：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 1, "IR main 元素 drop 1 次：{ir}");

    // 9) h.arr 全齐但 h.k 未初始化 → 只 drop h.arr（整数组字段，非元素级；h 不整根 drop）。
    let text = prog(
        &[HA_DEF],
        r#"    let mut h: HA
    h.arr[0] = string_from("aa")
    h.arr[1] = string_from("bb")
    assert_eq(string_len(h.arr[0]), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p9_ha_arr_full_k_uninit.man", &text);
    assert_eq!(
        elem_drops(&mir),
        0,
        "h.arr 全齐 → 整数组字段 drop（非元素级）：{mir}"
    );
    assert_eq!(whole_drops(&mir), 1, "h.arr 整字段 drop 1 次：{mir}");
    assert!(
        drop_text(&mir).contains(".arr"),
        "应 drop h.arr 字段：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 1, "IR main drop 1 次：{ir}");

    // 10) 嵌套二维数组 [[String;2];2] 全齐 → 整根 1 次。
    let text = prog(
        &[],
        r#"    let mut arr: [[String; 2]; 2]
    arr[0][0] = string_from("a")
    arr[0][1] = string_from("bb")
    arr[1][0] = string_from("ccc")
    arr[1][1] = string_from("dddd")
    assert_eq(string_len(arr[1][1]), 4usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p10_nested_all.man", &text);
    assert_eq!(elem_drops(&mir), 0, "二维全齐 → 整根：{mir}");
    assert_eq!(whole_drops(&mir), 1, "整根 drop 1 次：{mir}");
    assert_eq!(main_drop_calls(&ir), 1, "IR main 1 次：{ir}");

    // 11) 二维数组只初始化 arr[1][0] → 只 drop 该元素（路径两层下标）。
    let text = prog(
        &[],
        r#"    let mut arr: [[String; 2]; 2]
    arr[1][0] = string_from("aa")
    assert_eq(string_len(arr[1][0]), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p11_nested_partial.man", &text);
    assert_eq!(elem_drops(&mir), 1, "只 drop 已初始化的 arr[1][0]：{mir}");
    assert_eq!(whole_drops(&mir), 0, "未整体初始化：{mir}");
    assert!(
        drop_lines(&mir).iter().any(|l| l.matches('[').count() >= 2),
        "元素 drop 应有两层下标：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 1, "IR main 1 次：{ir}");

    // 12) 元素 move + 另一元素读（旧 E-USE-AFTER-MOVE）→ 现允许：s 取 arr[0]；作用域只 drop arr[1]（元素级）+ s。
    let text = prog(
        &[],
        r#"    let arr: [String; 2] = [string_from("aa"), string_from("bb")]
    let s: String = arr[0]
    assert_eq(string_len(arr[1]), 2usize)
    assert_eq(string_len(s), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p12_move_then_other.man", &text);
    assert_eq!(elem_drops(&mir), 1, "只 drop 未移走的 arr[1]：{mir}");
    assert_eq!(whole_drops(&mir), 1, "s 的 drop：{mir}");
    assert_eq!(
        main_drop_calls(&ir),
        2,
        "IR main 2 次 drop（arr[1] + s）：{ir}"
    );

    // 13) **旧 P0 双 free 回归**：`let s = arr[0]; arr[1] = "ccc"` 旧 --run exit 116；现 0。
    //     元素级：旧 arr[1] drop（store 前）+ 新 arr[1] drop（作用域末）+ s drop = 2 元素 + 1 局部。
    let text = prog(
        &[],
        r#"    let mut arr: [String; 2] = [string_from("aa"), string_from("bb")]
    let s: String = arr[0]
    arr[1] = string_from("ccc")
    assert_eq(string_len(arr[1]), 3usize)
    assert_eq(string_len(s), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p13_old_double_free.man", &text);
    assert_eq!(elem_drops(&mir), 2, "旧/新 arr[1] 各一次元素级 drop：{mir}");
    assert_eq!(whole_drops(&mir), 1, "s 的 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 3, "IR main 3 次 drop：{ir}");

    // 14) 元素 move 后整根赋值：旧 arr[1]（未移走）先 drop（元素级）→ 再整根新值 drop；s 单独 drop → 3 次。
    let text = prog(
        &[],
        r#"    let mut arr: [String; 2] = [string_from("aa"), string_from("bb")]
    let s: String = arr[0]
    arr = [string_from("ccc"), string_from("dddd")]
    assert_eq(string_len(arr[0]), 3usize)
    assert_eq(string_len(s), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p14_whole_assign_after_move.man", &text);
    assert_eq!(elem_drops(&mir), 1, "旧未移走 arr[1] 元素级 drop：{mir}");
    assert_eq!(
        whole_drops(&mir),
        2,
        "s + 新整根 = 2 次整根/局部 drop：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 3, "IR main 3 次 drop：{ir}");

    // 15) 两元素都 move 走：作用域不 drop 元素；只 drop s、t（2 次局部）。
    let text = prog(
        &[],
        r#"    let arr: [String; 2] = [string_from("aa"), string_from("bb")]
    let s: String = arr[0]
    let t: String = arr[1]
    assert_eq(string_len(s), 2usize)
    assert_eq(string_len(t), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p15_two_moves.man", &text);
    assert_eq!(elem_drops(&mir), 0, "两元素都已移走 → 无元素级 drop：{mir}");
    assert_eq!(whole_drops(&mir), 2, "只 drop s、t：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 2 次 drop：{ir}");

    // 16) if 两分支都初始化 arr[0] → 合并后读 arr[0] 合法；作用域末元素级 drop 一次。
    let text = prog(
        &[],
        r#"    let c: bool = true
    let mut arr: [String; 2]
    if c {
        arr[0] = string_from("aa")
    } else {
        arr[0] = string_from("bb")
    }
    assert_eq(string_len(arr[0]), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p16_if_same_elem.man", &text);
    assert_eq!(
        elem_drops(&mir),
        1,
        "分支合并后只 drop arr[0]（元素级）：{mir}"
    );
    assert_eq!(whole_drops(&mir), 0, "arr 未整体初始化：{mir}");
    assert_eq!(main_drop_calls(&ir), 1, "IR main 1 次：{ir}");

    // 17) if 两分支都初始化全部元素 → 合并升级整根；随后整根 move 合法（g 接管；arr 不再 drop）。
    let text = prog(
        &[],
        r#"    let c: bool = true
    let mut arr: [String; 2]
    if c {
        arr[0] = string_from("aa")
        arr[1] = string_from("bb")
    } else {
        arr[0] = string_from("cc")
        arr[1] = string_from("dd")
    }
    let g: [String; 2] = arr
    assert_eq(string_len(g[0]), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p17_if_all_move.man", &text);
    assert_eq!(elem_drops(&mir), 0, "整根 move 后无元素级 drop：{mir}");
    assert_eq!(whole_drops(&mir), 1, "只 drop g（整根）：{mir}");
    assert_eq!(main_drop_calls(&ir), 1, "IR main 1 次：{ir}");

    // 18) 部分初始化数组元素复合赋值：arr[0]=1; arr[0]+=2 → 3；无 drop。
    let text = prog(
        &[],
        r#"    let mut arr: [i64; 2]
    arr[0] = 1i64
    arr[0] += 2i64
    assert_eq(arr[0], 3i64)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p18_assignop_partial.man", &text);
    assert_eq!(elem_drops(&mir), 0, "Copy 无 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 0, "IR 无 drop：{ir}");

    // 19) 部分初始化数组元素经 `return arr[0]` 移出（helper）：运行期值正确；作用域只 drop 剩余 arr[1]。
    let text = format!(
        "{HDR}fn take_first() String {{\n    let mut arr: [String; 2]\n    arr[0] = string_from(\"aa\")\n    return arr[0]\n}}\n\nfn main() i64 {{\n    let s: String = take_first()\n    assert_eq(string_len(s), 2usize)\n    return 0i64\n}}\n"
    );
    let src = source("pos", "p19_return_partial.man", &text);
    let ps = src.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "[p19] --run 应 exit 0：{out}{err}");
    let (c2, mir, e2) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c2, Some(0), "[p19] --emit-mir 应成功：{e2}");
    assert!(mir.contains("take_first"), "MIR 应含 take_first：{mir}");

    // 20) Copy 元素 move 读（`let x = arr[0]`）：无 drop、无 move 追踪；arr[1] 仍可读。
    let text = prog(
        &[],
        r#"    let arr: [i64; 2] = [1i64, 2i64]
    let x: i64 = arr[0]
    assert_eq(x + arr[1], 3i64)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p20_copy_elem_move.man", &text);
    assert_eq!(elem_drops(&mir), 0, "Copy 无 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 0, "IR 无 drop：{ir}");
}

/// 负例：元素未初始化读/借用/移出/复合赋值、整根使用、分支/动态下标保守、move 后使用。
#[test]
fn uninitialized_or_moved_array_elements_are_rejected() {
    prepare("neg");
    let home = target_home("neg");

    // 1) 读未初始化元素（带元素后缀）。
    check_err(
        &home,
        "neg",
        "n1_read_uninit_elem.man",
        &prog(
            &[],
            r#"    let mut arr: [String; 2]
    arr[0] = string_from("aa")
    assert_eq(string_len(arr[1]), 2usize)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "（元素 `arr[1]` 未初始化）",
    );

    // 2) 借用未初始化元素。
    check_err(
        &home,
        "neg",
        "n2_borrow_uninit_elem.man",
        &prog(
            &[],
            r#"    let arr: [String; 2]
    let r: &String = &arr[0]
    assert_eq(string_len(*r), 2usize)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "不能借用未初始化的局部 `arr`（元素 `arr[0]` 未初始化）",
    );

    // 3) 移出未初始化元素（`let s = arr[0]`）→ 读守卫拒绝（带元素后缀）。
    check_err(
        &home,
        "neg",
        "n3_move_uninit_elem.man",
        &prog(
            &[],
            r#"    let arr: [String; 2]
    let s: String = arr[0]
    assert_eq(string_len(s), 2usize)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "（元素 `arr[0]` 未初始化）",
    );

    // 4) 部分初始化后整根借用 `&arr`（传给 `&[String; 2]` 形参）→ 拒绝（整根未初始化）。
    check_err(
        &home,
        "neg",
        "n4_borrow_whole_partial.man",
        &prog(
            &[BORROW_DEF],
            r#"    let mut arr: [String; 2]
    arr[0] = string_from("aa")
    assert_eq(take_len(&arr), 2i64)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "不能借用未初始化的局部 `arr`",
    );

    // 5) 部分初始化后整根 move `let g = arr` → 拒绝。
    check_err(
        &home,
        "neg",
        "n5_move_whole_partial.man",
        &prog(
            &[],
            r#"    let mut arr: [String; 2]
    arr[0] = string_from("aa")
    let g: [String; 2] = arr
    assert_eq(string_len(g[0]), 2usize)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "读取未初始化的局部 `arr`",
    );

    // 6) 部分初始化后整根传参（按值）→ 拒绝。
    check_err(
        &home,
        "neg",
        "n6_pass_whole_partial.man",
        &prog(
            &[TAKE_DEF],
            r#"    let mut arr: [String; 2]
    arr[0] = string_from("aa")
    if take(arr) != 2i64 { return 1i64 }
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "读取未初始化的局部 `arr`",
    );

    // 7) 单分支初始化 arr[0] → 合并后读 `arr[0]` 拒绝。
    check_err(
        &home,
        "neg",
        "n7_one_branch.man",
        &prog(
            &[],
            r#"    let c: bool = true
    let mut arr: [String; 2]
    if c {
        arr[0] = string_from("aa")
    }
    assert_eq(string_len(arr[0]), 2usize)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "（元素 `arr[0]` 未初始化）",
    );

    // 8) 两分支分别初始化不同元素（then #0 / else #1）→ 读 arr[0] 拒绝（不同键不相交）。
    check_err(
        &home,
        "neg",
        "n8_diff_elems_branches.man",
        &prog(
            &[],
            r#"    let c: bool = true
    let mut arr: [String; 2]
    if c {
        arr[0] = string_from("aa")
    } else {
        arr[1] = string_from("bb")
    }
    assert_eq(string_len(arr[0]), 2usize)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "（元素 `arr[0]` 未初始化）",
    );

    // 9) 嵌套字段 h.arr[1] 未初始化（h.s 已初始化；带元素后缀）→ 读拒绝。
    check_err(
        &home,
        "neg",
        "n9_nested_uninit.man",
        &prog(
            &[HA_DEF],
            r#"    let mut h: HA
    h.arr[0] = string_from("aa")
    assert_eq(string_len(h.arr[1]), 2usize)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "（元素 `arr[1]` 未初始化）",
    );

    // 10) 动态下标写未整体初始化根：不计入初始化（保守）→ 之后常量下标读仍 E-UNINIT-USE。
    check_err(
        &home,
        "neg",
        "n10_dynamic_write_conservative.man",
        &prog(
            &[],
            r#"    let i: usize = 0usize
    let mut arr: [String; 2]
    arr[i] = string_from("aa")
    assert_eq(string_len(arr[0]), 2usize)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "（元素 `arr[0]` 未初始化）",
    );

    // 11) 未初始化元素复合赋值（旧静默读垃圾 exit 0）→ 现 E-UNINIT-USE。
    check_err(
        &home,
        "neg",
        "n11_assignop_uninit_elem.man",
        &prog(
            &[],
            r#"    let mut arr: [i64; 2]
    arr[0] += 1i64
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "（元素 `arr[0]` 未初始化）",
    );

    // 12) 未初始化结构体字段复合赋值（R12 补守卫）→ E-UNINIT-USE。
    check_err(
        &home,
        "neg",
        "n12_assignop_uninit_field.man",
        &prog(
            &[HA_DEF],
            r#"    let mut h: HA
    h.arr[0] = string_from("aa")
    h.k += 1i64
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "（字段 `k` 未初始化）",
    );

    // 13) 部分初始化数组 for 遍历（整根读）→ 拒绝。
    check_err(
        &home,
        "neg",
        "n13_for_partial.man",
        &prog(
            &[],
            r#"    let mut arr: [i64; 2]
    arr[0] = 1i64
    let mut t = 0i64
    for x in arr {
        t = t + x
    }
    assert_eq(t, 1i64)
    return 0i64"#,
        ),
        "E-UNINIT-USE",
        "读取未初始化的局部 `arr`",
    );

    // 14) 元素 move 后读该元素 → E-USE-AFTER-MOVE（元素级路径）。
    check_err(
        &home,
        "neg",
        "n14_read_after_elem_move.man",
        &prog(
            &[],
            r#"    let arr: [String; 2] = [string_from("aa"), string_from("bb")]
    let s: String = arr[0]
    assert_eq(string_len(arr[0]), 2usize)
    assert_eq(string_len(s), 2usize)
    return 0i64"#,
        ),
        "E-USE-AFTER-MOVE",
        "`arr` 已 move/drop",
    );

    // 15) 元素 move 后整根 drop(arr) → E-USE-AFTER-MOVE（部分 move 后不能整根析构）。
    check_err(
        &home,
        "neg",
        "n15_drop_whole_after_elem_move.man",
        &prog(
            &[],
            r#"    let arr: [String; 2] = [string_from("aa"), string_from("bb")]
    let s: String = arr[0]
    drop(arr)
    assert_eq(string_len(s), 2usize)
    return 0i64"#,
        ),
        "E-USE-AFTER-MOVE",
        "`arr` 已 move/drop",
    );

    // 16) 正例回归：部分初始化 + 读 + 复合赋值 + 嵌套字段（防负例过严）。
    let text = prog(
        &[HA_DEF],
        r#"    let mut h: HA
    h.arr[0] = string_from("aa")
    h.k = 1i64
    let mut arr: [i64; 2]
    arr[0] = 1i64
    arr[0] += 2i64
    assert_eq(string_len(h.arr[0]), 2usize)
    assert_eq(h.k, 1i64)
    assert_eq(arr[0], 3i64)
    return 0i64"#,
    );
    let src = source("neg", "n16_ok_smoke.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "[n16] 正例回归应 exit 0：{out}{err}");
}
