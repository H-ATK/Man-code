//! GAP-03 新一批 R10（2026-12-20）：`mem_replace` / `mem_swap` 不析构的替换/交换原语（GL-04a/GL-11c）。
//!
//! 旧代码（R9 后）：`mem_replace`/`mem_swap` 不存在（未定义内建）——用户只能用 `*r = new`（R7：先 drop 旧值再写）
//! 或手动 `let old = s; s = new`（需要 move 出局部；`&mut` 场景下 R4 禁止 `*r` move-out）。R7/R9 边界里
//! 「`*r` 显式 replace/swap 原语」因此是 GL-04a 缺口。
//!
//! R10 落地（`l-hir` 内建名 + 检查器 + `l-mir` 新 Rvalue `MemReplace`/`MemSwap` + codegen + move/borrow 检查）：
//! - `mem_replace(&mut place, value) -> T`：把 `value` move 进 `*place`、把旧值**移出到结果**；旧值不析构
//!   （所有权交给调用方），新值不复制（源局部不再自动 Drop）；`*place` 始终已初始化。
//! - `mem_swap(&mut a, &mut b)`：交换两处值；不析构、不复制；返回 `()`。
//! - 支持 T = String/Vec/Box/结构体/数组（含 Copy）/嵌套字段；目标可为局部、字段、`arr[i]`、`*r` 解引用；
//!   可与 `&mut` 借用（`&mut h.s` 与 `&mut h.x` 两不同字段同时 swap）。
//! - 自别名显式拒绝（E-BORROW-CONFLICT）：owned `mem_replace(&mut x, x)`（旧值与新值共享堆缓冲）、
//!   `mem_replace(&mut h.s, h.s)`、`mem_swap(&mut x, &mut x)`、`mem_swap(&mut h.s, &mut h.s)`；
//!   Copy 值的 `mem_replace(&mut x, x)` 无别名风险，允许。
//! - 诊断码仍 **102**（无新码）；内建名 30 → 32（BI-31 `mem_replace`/BI-32 `mem_swap`）。
//!
//! 边界（B3-R2 更新）：`T` 可为 `&T`/`&mut T`（引用是 Copy：旧引用返回、新引用写入；无析构）——`mem_replace(&mut r, &b)`、
//! `mem_swap(&mut r, &mut q)` 支持；**含引用类型的聚合**（元组/数组/切片，如 `(&String, i64)`/`[&String; 2]`）仍 E-UNSUPPORTED；
//! `(&mut)` 自别名/`&mut *r`/下标等保守不判；
//! 自别名只静态判 `&mut local/field` 与同路径 Local/Field 链（`&mut *r`/下标等保守不判）；
//! 借用冲突沿用现有 `&mut` 实参边界（`mem_swap(&mut s, &mut s)` 由本原语显式拦，`take2(&mut s, &mut s)` 等既有
//! 临时 `&mut` 实参仍不报；`&mut` 不要求 `let mut` 绑定——均为既有语义）；raw 指针 `*p` 仍 GAP-04。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) {
    let d = std::env::temp_dir()
        .join(format!("lanc-replace-swap-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-replace-swap-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-replace-swap-home-{tag}"));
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

fn count(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

/// 正例：`mem_replace`/`mem_swap` 在 String/Vec/Box/结构体/字段/数组/解引用/循环/移动来源上的语义与析构计数。
#[test]
fn mem_replace_moves_old_out_and_swaps_without_dropping() {
    prepare("pos");
    let home = target_home("pos");

    // 1) 替换 String：旧值返回（不 drop）、新值进 s；作用域末 drop old + s 共 2 次；MIR/IR 无额外 drop。
    let text = prog(
        &[],
        r#"    let mut s: String = string_from("aaaa")
    let old: String = mem_replace(&mut s, string_from("bb"))
    assert_eq(string_len(s), 2usize)
    assert_eq(string_len(old), 4usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p1_replace_string.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(
        count(&mir, "drop("),
        2,
        "MIR 只应 drop old 与 s（共 2；替换时不析构旧值）：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");
    assert!(
        mir.find("mem_replace(").unwrap() < mir.find("drop(").unwrap(),
        "替换前不应析构旧 s（mem_replace 必须早于首个 drop）：{mir}"
    );

    // 2) 交换两 String：长度对调；作用域末 drop a + b 共 2 次；MIR 1 次 mem_swap。
    let text = prog(
        &[],
        r#"    let mut a: String = string_from("aa")
    let mut b: String = string_from("bbb")
    mem_swap(&mut a, &mut b)
    assert_eq(string_len(a), 3usize)
    assert_eq(string_len(b), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p2_swap_strings.man", &text);
    assert_eq!(count(&mir, "mem_swap("), 1, "MIR 应有 1 次 mem_swap：{mir}");
    assert_eq!(count(&mir, "drop("), 2, "MIR 只应 drop a 与 b：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");

    // 3) 替换整个结构体：旧 H2 返回；h 与 old 各 1 次整根 drop。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    let old: H2 = mem_replace(&mut h, H2(string_from("x"), string_from("yy"), 2i64))
    assert_eq(string_len(h.s), 1usize)
    assert_eq(string_len(old.x), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p3_replace_struct.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(count(&mir, "drop("), 2, "MIR 只应 drop h 与 old：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");

    // 4) 字段：replace h.s + swap h.s/h.x（两不同字段同时 &mut）；只 drop old 与 h。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    let old: String = mem_replace(&mut h.s, string_from("zz"))
    mem_swap(&mut h.s, &mut h.x)
    assert_eq(string_len(h.s), 2usize)
    assert_eq(string_len(h.x), 2usize)
    assert_eq(string_len(old), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p4_field_ops.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(count(&mir, "mem_swap("), 1, "MIR 应有 1 次 mem_swap：{mir}");
    assert_eq!(count(&mir, "drop("), 2, "MIR 只应 drop old 与 h：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");

    // 5) Vec 交换：两 Vec 互换；drop v + w。
    let text = prog(
        &[],
        r#"    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    let mut w: Vec<i64> = vec_new()
    vec_push(w, 2i64)
    vec_push(w, 3i64)
    mem_swap(&mut v, &mut w)
    assert_eq(vec_len(v), 2usize)
    assert_eq(vec_len(w), 1usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p5_vec_swap.man", &text);
    assert_eq!(count(&mir, "mem_swap("), 1, "MIR 应有 1 次 mem_swap：{mir}");
    assert_eq!(count(&mir, "drop("), 2, "MIR 只应 drop v 与 w：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");

    // 6) Box 交换：a/b 互换；drop a + b。
    let text = prog(
        &[],
        r#"    let mut a: Box<String> = box_new(string_from("aa"))
    let mut b: Box<String> = box_new(string_from("bbb"))
    mem_swap(&mut a, &mut b)
    assert_eq(string_len(*a), 3usize)
    assert_eq(string_len(*b), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p6_box_swap.man", &text);
    assert_eq!(count(&mir, "mem_swap("), 1, "MIR 应有 1 次 mem_swap：{mir}");
    assert_eq!(count(&mir, "drop("), 2, "MIR 只应 drop a 与 b：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");

    // 7) 数组元素交换（Copy 元素）：无 drop；运行期值对调。
    let text = prog(
        &[],
        r#"    let mut arr: [i64; 2] = [1i64, 2i64]
    mem_swap(&mut arr[0], &mut arr[1])
    assert_eq(arr[0], 2i64)
    assert_eq(arr[1], 1i64)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p7_array_swap.man", &text);
    assert_eq!(count(&mir, "mem_swap("), 1, "MIR 应有 1 次 mem_swap：{mir}");
    assert_eq!(count(&mir, "drop("), 0, "Copy 元素数组不应有 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 0, "IR main 不应有 drop：{ir}");

    // 8) 解引用目标：`&mut *r` 替换；r 不被 R4 move-out 拒绝；drop old + s。
    let text = prog(
        &[],
        r#"    let mut s: String = string_from("aa")
    let r: &mut String = &mut s
    let old: String = mem_replace(&mut *r, string_from("bbb"))
    assert_eq(string_len(s), 3usize)
    assert_eq(string_len(old), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p8_deref_replace.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(count(&mir, "drop("), 2, "MIR 只应 drop old 与 s：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");

    // 9) Copy 类型：`mem_replace(&mut x, 2)` 返回旧值 1；无 drop；swap 两 i64。
    let text = prog(
        &[],
        r#"    let mut x: i64 = 1i64
    let old: i64 = mem_replace(&mut x, 2i64)
    assert_eq(old, 1i64)
    assert_eq(x, 2i64)
    let mut y: i64 = 5i64
    mem_swap(&mut x, &mut y)
    assert_eq(x, 5i64)
    assert_eq(y, 2i64)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p9_copy_ops.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(count(&mir, "mem_swap("), 1, "MIR 应有 1 次 mem_swap：{mir}");
    assert_eq!(count(&mir, "drop("), 0, "Copy 不应有 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 0, "IR main 不应有 drop：{ir}");

    // 10) 循环内多次 swap：后仍只 drop a + b（无循环携带析构/旧值累积）。
    let text = prog(
        &[],
        r#"    let mut a: String = string_from("a")
    let mut b: String = string_from("bb")
    for i in 0..3 {
        mem_swap(&mut a, &mut b)
    }
    assert_eq(string_len(a), 2usize)
    assert_eq(string_len(b), 1usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p10_loop_swap.man", &text);
    assert_eq!(count(&mir, "mem_swap("), 1, "MIR 应有 1 次 mem_swap：{mir}");
    assert_eq!(count(&mir, "drop("), 2, "MIR 只应 drop a 与 b：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");

    // 11) 移动来源：`mem_replace(&mut s, h.s)` 把 h.s 移进 s、旧 s 返回；只 drop old + h.x + s（h.s 已 move）。
    let text = prog(
        &[H2_DEF],
        r#"    let mut s: String = string_from("x")
    let h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    let old: String = mem_replace(&mut s, h.s)
    assert_eq(string_len(s), 2usize)
    assert_eq(string_len(old), 1usize)
    assert_eq(string_len(h.x), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p11_move_field_source.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(
        count(&mir, "drop("),
        3,
        "MIR 应 drop old、h.x、s（h.s 已 move 进 s）：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 3, "IR main 应 3 次 drop：{ir}");

    // 12) 链式：swap 后 replace；旧值/两变量各 drop 一次（共 3）。
    let text = prog(
        &[],
        r#"    let mut a: String = string_from("a")
    let mut b: String = string_from("bb")
    mem_swap(&mut a, &mut b)
    let old: String = mem_replace(&mut a, string_from("ccc"))
    assert_eq(string_len(a), 3usize)
    assert_eq(string_len(b), 1usize)
    assert_eq(string_len(old), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p12_swap_then_replace.man", &text);
    assert_eq!(count(&mir, "mem_swap("), 1, "MIR 应有 1 次 mem_swap：{mir}");
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(count(&mir, "drop("), 3, "MIR 应 drop old、a、b：{mir}");
    assert_eq!(main_drop_calls(&ir), 3, "IR main 应 3 次 drop：{ir}");

    // 13) 两字段各 replace：只 drop old1、old2、h（共 3）；两次 mem_replace。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    let old1: String = mem_replace(&mut h.s, string_from("zz"))
    let old2: String = mem_replace(&mut h.x, string_from("yy"))
    assert_eq(string_len(h.s), 2usize)
    assert_eq(string_len(h.x), 2usize)
    assert_eq(string_len(old1) + string_len(old2), 4usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p13_two_field_replaces.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        2,
        "MIR 应有 2 次 mem_replace：{mir}"
    );
    assert_eq!(count(&mir, "drop("), 3, "MIR 应 drop old1、old2、h：{mir}");
    assert_eq!(main_drop_calls(&ir), 3, "IR main 应 3 次 drop：{ir}");

    // 14) 嵌套字段 `o.i.a`：replace 旧值返回；只 drop old 与 o。
    let text = prog(
        &[OUT_DEF],
        r#"    let mut o: Out = Out(In(string_from("aa"), string_from("bb")), 1i64)
    let old: String = mem_replace(&mut o.i.a, string_from("zzz"))
    assert_eq(string_len(o.i.a), 3usize)
    assert_eq(string_len(old), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p14_nested_field.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(count(&mir, "drop("), 2, "MIR 只应 drop old 与 o：{mir}");
    assert_eq!(main_drop_calls(&ir), 2, "IR main 只应 2 次 drop：{ir}");

    // 15) 跨字段移动：`mem_replace(&mut h.s, h.x)` 把 h.x 移进 h.s；drop old + h.s = 2（h.x 已 move）。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    let old: String = mem_replace(&mut h.s, h.x)
    assert_eq(string_len(h.s), 2usize)
    assert_eq(string_len(old), 2usize)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p15_cross_field_move.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(
        count(&mir, "drop("),
        2,
        "MIR 应 drop old 与 h.s（h.x 已 move）：{mir}"
    );
    assert_eq!(main_drop_calls(&ir), 2, "IR main 应 2 次 drop：{ir}");

    // 16) Copy 值自别名 `mem_replace(&mut x, x)` 允许（复制无堆缓冲共享）：old=1、x=1。
    let text = prog(
        &[],
        r#"    let mut x: i64 = 1i64
    let old: i64 = mem_replace(&mut x, x)
    assert_eq(old, 1i64)
    assert_eq(x, 1i64)
    return 0i64"#,
    );
    let (mir, ir) = run_case(&home, "pos", "p16_copy_alias.man", &text);
    assert_eq!(
        count(&mir, "mem_replace("),
        1,
        "MIR 应有 1 次 mem_replace：{mir}"
    );
    assert_eq!(count(&mir, "drop("), 0, "Copy 不应有 drop：{mir}");
    assert_eq!(main_drop_calls(&ir), 0, "IR main 不应有 drop：{ir}");
}

/// 负例：类型/arity/引用 T/自别名/移动来源/旧值移动后使用；并确认 Copy 自别名以外的安全边界。
#[test]
fn mem_replace_and_swap_reject_invalid_uses() {
    prepare("neg");
    let home = target_home("neg");

    // 1) 值类型不匹配。
    check_err(
        &home,
        "neg",
        "n1_value_type.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    let _x: i64 = mem_replace(&mut s, 5i64)
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`mem_replace` 的第二个参数需要 `String`",
    );

    // 2) 第一个参数不是 `&mut T`。
    check_err(
        &home,
        "neg",
        "n2_first_not_mut_ref.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    let _x: String = mem_replace(s, string_from("b"))
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`mem_replace` 的第一个参数必须是 `&mut T`",
    );

    // 3) swap 类型不同。
    check_err(
        &home,
        "neg",
        "n3_swap_mismatch.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    let mut n: i64 = 1i64
    mem_swap(&mut s, &mut n)
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`mem_swap` 的两个参数必须是同一个 `T`",
    );

    // 4) swap 第一/第二个参数不是 `&mut T`。
    check_err(
        &home,
        "neg",
        "n4_swap_first_shared.man",
        &prog(
            &[],
            r#"    let s: String = string_from("a")
    let mut t: String = string_from("b")
    mem_swap(&s, &mut t)
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`mem_swap` 的第一个参数必须是 `&mut T`",
    );
    check_err(
        &home,
        "neg",
        "n5_swap_second_shared.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    let t: String = string_from("b")
    mem_swap(&mut s, &t)
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`mem_swap` 的第二个参数必须是 `&mut T`",
    );

    // 5) arity。
    check_err(
        &home,
        "neg",
        "n6_replace_arity.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    let _x: String = mem_replace(&mut s)
    return 0i64"#,
        ),
        "E-CALL-ARITY",
        "`mem_replace` 需要 2 个参数",
    );
    check_err(
        &home,
        "neg",
        "n7_swap_arity.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    mem_swap(&mut s)
    return 0i64"#,
        ),
        "E-CALL-ARITY",
        "`mem_swap` 需要 2 个参数",
    );

    // 6) 引用 T 的实参不匹配（B3-R2 起 `&T`/`&mut T` 本身已是合法 T；这里测类型不符）。
    check_err(
        &home,
        "neg",
        "n8_replace_mutref_with_shared.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    let t: String = string_from("b")
    let mut r: &mut String = &mut s
    let old: &mut String = mem_replace(&mut r, &t)
    assert_eq(string_len(*old), 1usize)
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`mem_replace` 的第二个参数需要 `&mut String`",
    );
    check_err(
        &home,
        "neg",
        "n9_swap_shared_vs_mut.man",
        &prog(
            &[],
            r#"    let s: String = string_from("a")
    let mut t: String = string_from("b")
    let mut r: &String = &s
    let mut q: &mut String = &mut t
    mem_swap(&mut r, &mut q)
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`mem_swap` 的两个参数必须是同一个 `T`",
    );

    // 7) owned 自别名：`mem_replace(&mut s, s)`、`mem_replace(&mut h.s, h.s)`、`mem_swap(&mut s, &mut s)`、
    //    `mem_swap(&mut h.s, &mut h.s)` → E-BORROW-CONFLICT（对 owned 共享堆缓冲会悬垂；同址两 &mut）。
    check_err(
        &home,
        "neg",
        "n10_replace_same_local.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    let _x: String = mem_replace(&mut s, s)
    return 0i64"#,
        ),
        "E-BORROW-CONFLICT",
        "不能把同一局部自己换进同一地点",
    );
    check_err(
        &home,
        "neg",
        "n11_replace_same_field.man",
        &prog(
            &[H2_DEF],
            r#"    let mut h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    let _x: String = mem_replace(&mut h.s, h.s)
    return 0i64"#,
        ),
        "E-BORROW-CONFLICT",
        "不能把字段 `s` 自己换进同一地点",
    );
    check_err(
        &home,
        "neg",
        "n12_swap_same_local.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    mem_swap(&mut s, &mut s)
    return 0i64"#,
        ),
        "E-BORROW-CONFLICT",
        "不能是同一局部",
    );
    check_err(
        &home,
        "neg",
        "n13_swap_same_field.man",
        &prog(
            &[H2_DEF],
            r#"    let mut h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    mem_swap(&mut h.s, &mut h.s)
    return 0i64"#,
        ),
        "E-BORROW-CONFLICT",
        "不能是字段 `s`",
    );

    // 8) 旧值返回后 move 走再使用 → E-USE-AFTER-MOVE（所有权在调用方）。
    check_err(
        &home,
        "neg",
        "n14_old_use_after_move.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("aaaa")
    let old: String = mem_replace(&mut s, string_from("b"))
    let moved: String = old
    assert_eq(string_len(old), 4usize)
    assert_eq(string_len(moved), 4usize)
    return 0i64"#,
        ),
        "E-USE-AFTER-MOVE",
        "`old` 已 move/drop",
    );

    // 9) 移动来源只能移一次：`mem_replace(&mut s, g)` 两次 → 第二次 E-USE-AFTER-MOVE。
    check_err(
        &home,
        "neg",
        "n15_source_moved_twice.man",
        &prog(
            &[],
            r#"    let mut s: String = string_from("a")
    let g: String = string_from("gg")
    let o1: String = mem_replace(&mut s, g)
    let o2: String = mem_replace(&mut s, g)
    assert_eq(string_len(o1), 1usize)
    assert_eq(string_len(o2), 2usize)
    return 0i64"#,
        ),
        "E-USE-AFTER-MOVE",
        "`g` 已 move/drop",
    );

    // 10) 新值来自 `*r` 解引用（owned）→ 仍是 R4 `E-MOVE-OUT-OF-REF`（`mem_replace` 不是绕过口）。
    check_err(
        &home,
        "neg",
        "n16_value_from_deref.man",
        &prog(
            &[H2_DEF],
            r#"    let mut h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    let mut h2: H2 = H2(string_from("cc"), string_from("dd"), 2i64)
    let r: &mut H2 = &mut h2
    let old: H2 = mem_replace(&mut h, *r)
    assert_eq(string_len(old.s), 2usize)
    return 0i64"#,
        ),
        "E-MOVE-OUT-OF-REF",
        "不能通过引用/解引用移出 owned 值",
    );

    // 11) Copy 值同址 swap 也拒绝（同址两个 &mut；交换自身 no-op）。
    check_err(
        &home,
        "neg",
        "n17_swap_same_copy.man",
        &prog(
            &[],
            r#"    let mut x: i64 = 1i64
    mem_swap(&mut x, &mut x)
    return 0i64"#,
        ),
        "E-BORROW-CONFLICT",
        "不能是同一局部",
    );

    // 12) 正例回归：类型/边界都正确时仍通过（防负例过严）。
    let text = prog(
        &[H2_DEF],
        r#"    let mut h: H2 = H2(string_from("aa"), string_from("bb"), 1i64)
    let old: String = mem_replace(&mut h.s, string_from("zz"))
    mem_swap(&mut h.s, &mut h.x)
    assert_eq(string_len(old), 2usize)
    assert_eq(string_len(h.s), 2usize)
    assert_eq(string_len(h.x), 2usize)
    return 0i64"#,
    );
    run_ok(&home, "neg", "n18_ok_smoke.man", &text);
}

/// B3-R2（GAP-03）：`mem_replace`/`mem_swap` 的 `T` 可为 `&T`/`&mut T`（引用是 Copy：旧引用返回、新引用写入；无析构）。
/// `mem_swap(&mut r, &mut q)` 交换两个 `&String`；`mem_replace(&mut r, &a)` 返回旧 `&String`；`&mut String` 交换/替换；
/// `&i64` 交换读回。`--run` exit 0。
#[test]
fn mem_replace_and_swap_reference_values() {
    prepare("refs");
    let home = target_home("refs");
    let text = prog(
        &[],
        r#"    let a: String = string_from("aa")
    let b: String = string_from("bbb")
    let mut r: &String = &a
    let mut q: &String = &b
    mem_swap(&mut r, &mut q)
    assert_eq(string_len(*r), 3usize)
    assert_eq(string_len(*q), 2usize)
    let old: &String = mem_replace(&mut r, &a)
    assert_eq(string_len(*old), 3usize)
    assert_eq(string_len(*r), 2usize)
    let mut x: String = string_from("x")
    let mut y: String = string_from("yy")
    let mut mr: &mut String = &mut x
    let mut mq: &mut String = &mut y
    mem_swap(&mut mr, &mut mq)
    assert_eq(string_len(*mr), 2usize)
    assert_eq(string_len(*mq), 1usize)
    let mut x2: String = string_from("x")
    let mut y2: String = string_from("yy")
    let mut mr2: &mut String = &mut x2
    let oldm: &mut String = mem_replace(&mut mr2, &mut y2)
    assert_eq(string_len(*oldm), 1usize)
    assert_eq(string_len(*mr2), 2usize)
    let c: i64 = 1i64
    let d: i64 = 2i64
    let mut cr: &i64 = &c
    let mut dr: &i64 = &d
    mem_swap(&mut cr, &mut dr)
    assert_eq(*cr, 2i64)
    assert_eq(*dr, 1i64)
    return 0i64"#,
    );
    run_ok(&home, "refs", "mem_refs_pos.man", &text);
}

/// B3-R2 续（GAP-03 边界）：**含引用类型的聚合**（元组 `(&String, i64)` / 数组 `[&String; 2]`）仍 E-UNSUPPORTED
/// （`&T`/`&mut T` 本身已支持）；`mem_replace`/`mem_swap` 的引用 T 仍须精确同型（`&T` 与 `&mut T` 不混）。
#[test]
fn mem_replace_and_swap_reference_aggregate_boundaries() {
    prepare("refneg");
    let home = target_home("refneg");
    let mut cases: Vec<(&str, String, &str, &str)> = Vec::new();
    cases.push((
        "b1_swap_tuple_refs.man",
        prog(
            &[],
            r#"    let a: String = string_from("a")
    let b: String = string_from("b")
    let mut p: (&String, i64) = (&a, 1i64)
    let mut q: (&String, i64) = (&b, 2i64)
    mem_swap(&mut p, &mut q)
    return 0i64"#,
        ),
        "E-UNSUPPORTED",
        "含引用类型的聚合",
    ));
    cases.push((
        "b2_replace_array_refs.man",
        prog(
            &[],
            r#"    let a: String = string_from("a")
    let b: String = string_from("b")
    let mut arr: [&String; 2] = [&a, &b]
    let old: [&String; 2] = mem_replace(&mut arr, [&b, &a])
    return 0i64"#,
        ),
        "E-UNSUPPORTED",
        "含引用类型的聚合",
    ));
    for (name, body, code, needle) in cases {
        check_err(&home, "refneg", name, &body, code, needle);
    }
}
