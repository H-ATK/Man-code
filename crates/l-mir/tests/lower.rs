//! MIR 降级测试：从真实源码一路到 MIR 文本。

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_mir::{lower, print_program};
use l_types::Target;

/// 源码 → HIR → MIR 文本。
fn mir_of(src: &str) -> String {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);

    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(hir.diags.is_empty(), "解析层: {:#?}", hir.diags);

    let diags = check(&mut hir.hir, &mut hir.types);
    assert!(diags.is_empty(), "类型检查: {diags:#?}");

    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "降级: {:#?}", out.diags);

    print_program(&out.mir, &hir.types)
}

#[test]
fn straight_line_function() {
    let text = mir_of("fn add(a: i64, b: i64) i64 {\n    return a + b\n}\n");
    assert!(text.contains("fn add(_0: i64, _1: i64) -> i64"), "{text}");
    assert!(text.contains("add(copy _0, copy _1)"), "{text}");
    assert!(text.contains("return"), "{text}");
}

#[test]
fn let_becomes_a_local_and_an_assign() {
    let text = mir_of("fn f() i64 {\n    let x: i64 = 7\n    return x\n}\n");
    assert!(
        text.contains("let _0: i64;"),
        "参数以外的局部要声明:\n{text}"
    );
    assert!(text.contains("const 7"), "{text}");
}

#[test]
fn assignment_shows_in_mir() {
    let text = mir_of("fn f() {\n    let mut x: i64 = 1\n    x = 2\n}\n");
    assert_eq!(text.matches("const 2").count(), 1, "{text}");
}

#[test]
fn struct_construction_becomes_aggregate() {
    let src = "\
struct Point {\n    x: i64,\n    y: i64,\n}\n\
fn f() Point {\n    return Point(1, 2)\n}\n";
    let text = mir_of(src);
    assert!(text.contains("aggregate Point"), "{text}");
}

#[test]
fn field_read_shows_offset_in_place() {
    let src = "\
struct Mixed {\n    a: u8,\n    b: u64,\n}\n\
fn f(m: Mixed) u64 {\n    return m.b\n}\n";
    let text = mir_of(src);
    assert!(text.contains("_0.b"), "{text}");
}

#[test]
fn deref_shows_as_projection() {
    let src = "fn f(p: *mut i64) i64 {\n    return *p\n}\n";
    let text = mir_of(src);
    assert!(text.contains(".*"), "解引用要在 place 里可见:\n{text}");
}

#[test]
fn cast_keeps_source_type() {
    let src = "fn f(x: i64) u8 {\n    return x as u8\n}\n";
    let text = mir_of(src);
    assert!(text.contains("cast(copy _0 as u8)"), "{text}");
}

#[test]
fn call_to_another_function() {
    let src = "fn g() i64 {\n    return 1\n}\nfn f() i64 {\n    return g()\n}\n";
    let text = mir_of(src);
    assert!(text.contains("call fn#0()"), "{text}");
}

#[test]
fn every_function_has_exactly_one_block_terminated_by_return() {
    let text = mir_of("fn f() i64 {\n    return 1\n}\n");
    assert_eq!(text.matches("bb0:").count(), 1, "{text}");
    assert!(text.contains("return"), "{text}");
}

// ---------------------------------------------------------------- 不支持的要说出来

#[test]
fn loop_lowers_to_a_back_edge() {
    let text = mir_of("fn f() {\n    loop {\n        let x: i64 = 1\n    }\n}\n");
    // 头块末尾必须有一条跳回自己的 goto —— 这就是回边
    assert_eq!(
        text.matches("goto bb1").count(),
        2,
        "入口跳头块 + 头块跳回自己 = 回边:\n{text}"
    );
    assert!(text.matches("bb").count() >= 2, "{text}");
}

#[test]
fn while_lowers_to_switch_and_branch() {
    let src = "fn f() {\n    let mut i: i64 = 0\n    while i < 3 {\n        i = i + 1\n    }\n}\n";
    let text = mir_of(src);
    assert!(text.contains("switch"), "while 条件应降成 switch:\n{text}");
    assert!(text.contains("0 -> "), "0 跳出口:\n{text}");
    assert!(text.contains("goto bb"), "体内应跳回头块:\n{text}");
}

#[test]
fn match_lowers_to_tag_switch() {
    let src = "\
enum E {\n    A,\n    B,\n}\n\
fn f(e: E) i64 {\n    return match e {\n        E::A => 0,\n        E::B => 1,\n    }\n}\n";
    let text = mir_of(src);
    assert!(text.contains("tag(_0)"), "应读 tag:\n{text}");
    assert!(text.contains("switch"), "应降成 switch:\n{text}");
}

#[test]
fn match_without_wildcard_has_unreachable() {
    let src = "\
enum E {\n    A,\n    B,\n}\n\
fn f(e: E) i64 {\n    return match e {\n        E::A => 0,\n        E::B => 1,\n    }\n}\n";
    let text = mir_of(src);
    assert!(
        text.contains("unreachable"),
        "穷尽 match 的 otherwise 应该是 unreachable:\n{text}"
    );
}

#[test]
fn break_jumps_out_of_the_loop() {
    let text = mir_of("fn f() {\n    loop {\n        break\n    }\n}\n");
    assert!(text.contains("goto bb"), "{text}");
    assert!(text.matches("bb").count() >= 2, "{text}");
}

#[test]
fn storage_dead_is_emitted_before_return() {
    // 借用检查要靠 StorageDead 划作用域边界，所以它必须成对出现
    let text = mir_of("fn f() i64 {\n    let x: i64 = 1\n    return x\n}\n");
    // _0 是返回槽，_1 是 x
    assert!(text.contains("storage_live(_1)"), "{text}");
    assert!(
        text.contains("storage_dead(_1)"),
        "非参数局部要有 StorageDead:\\n{text}"
    );
    let dead = text.find("storage_dead(_1)").unwrap();
    let ret = text.find("return").unwrap();
    assert!(dead < ret, "StorageDead 要在 return 之前:\\n{text}");
}

#[test]
fn parameters_are_not_released() {
    // 参数由调用者管理，不在函数末尾 StorageDead
    let text = mir_of("fn f(a: i64) i64 {\n    return a\n}\n");
    // _0 是参数，_1 是返回槽；两者都不该被 StorageDead
    assert!(
        !text.contains("storage_dead(_0)"),
        "参数不该被 StorageDead:\\n{text}"
    );
}

#[test]
fn lowering_produces_verified_mir() {
    // 真实降级出来的 MIR 必须能通过验证器
    let src = "fn f(a: i64) i64 {\n    let b: i64 = a + 1\n    return b\n}\n";
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    let diags = check(&mut hir.hir, &mut hir.types);
    assert!(diags.is_empty(), "{diags:#?}");

    let out = lower(&hir.hir, &mut hir.types);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);

    let vdiags = l_mir::verify(&out.mir, &hir.types);
    assert!(vdiags.is_empty(), "降级产物必须通过验证:\\n{vdiags:#?}");
}

/// B3-R18（GAP-25 P0）：`+`/`-` 溢出检查改用 LLVM `*.with.overflow` 溢出位（`Rvalue::OverflowFlag`）——
/// 旧实现是有符号 `(a^t)&(b^t)<0` / 无符号 `t<a` 的 7 条位技巧 MIR 序列（6 个临时）；现在与乘法同路：
/// `overflow_flag(copy _0 Add copy _1)` + `not` + `switch`。断言：add/sub/mul/u64 add 都出现 `overflow_flag`，
/// 且 add/sub 不再出现位技巧 `bitxor`/`bitand`（`sub` 旧式为 `(a^t)&(a^b)`，add 为 `(a^t)&(b^t)`）。
#[test]
fn checked_add_sub_use_overflow_flag() {
    let add = mir_of("fn f(a: i64, b: i64) i64 {\n    return a + b\n}\n");
    assert!(
        add.contains("overflow_flag(copy _0 Add copy _1)"),
        "i64 add 应发 overflow_flag(Add)：\n{add}"
    );
    assert!(
        !add.contains("bitxor") && !add.contains("bitand"),
        "i64 add 不应再用位技巧：\n{add}"
    );
    let sub = mir_of("fn f(a: i64, b: i64) i64 {\n    return a - b\n}\n");
    assert!(
        sub.contains("overflow_flag(copy _0 Sub copy _1)"),
        "i64 sub 应发 overflow_flag(Sub)：\n{sub}"
    );
    assert!(
        !sub.contains("bitxor") && !sub.contains("bitand"),
        "i64 sub 不应再用位技巧：\n{sub}"
    );
    let uadd = mir_of("fn f(a: u64, b: u64) u64 {\n    return a + b\n}\n");
    assert!(
        uadd.contains("overflow_flag(copy _0 Add copy _1)"),
        "u64 add 应发 overflow_flag(Add)：\n{uadd}"
    );
    let mul = mir_of("fn f(a: i64, b: i64) i64 {\n    return a * b\n}\n");
    assert!(
        mul.contains("overflow_flag(copy _0 Mul copy _1)"),
        "i64 mul 仍应发 overflow_flag(Mul)：\n{mul}"
    );
    // `unchecked`：假设不溢出 → 不发 overflow_flag、不 panic 分支。
    let unc =
        mir_of("fn f(a: i64, b: i64) i64 {\n    unchecked {\n        return a + b\n    }\n}\n");
    assert!(
        !unc.contains("overflow_flag"),
        "unchecked 内 add 不应发 overflow_flag：\n{unc}"
    );
}

/// B3-R18（GAP-25 P0）：无 owned 局部的函数走 `release_all_locals`/`release_scope` 快速路径——
/// 仍配平 `StorageDead`、不误发 `drop`；含 owned 局部（String）时仍正常析构（快速路径未误用）。
#[test]
fn scalar_only_function_releases_without_drop_scan() {
    let text =
        mir_of("fn f() i64 {\n    let a: i64 = 1\n    let b: i64 = 2\n    return a + b\n}\n");
    assert!(
        text.contains("storage_dead("),
        "标量函数返回前仍应配平 StorageDead：\n{text}"
    );
    assert!(
        !text.contains("drop("),
        "无 owned 局部不应发 drop：\n{text}"
    );
    let owned =
        mir_of("fn g() i64 {\n    let s: String = string_from(\"x\")\n    return 0i64\n}\n");
    assert!(
        owned.contains("drop("),
        "含 owned 局部（String）仍应析构：\n{owned}"
    );
}

/// B4-R1（GAP-25 P0）：**`+`/`-`/`*` 溢出检查复用同一个 bool 临时放 `Not`**——旧形：`flag = overflow_flag(...)`、
/// `ok = not(copy flag)`、`switch copy ok`（2 个 bool 临时 + 2 条 StorageLive/Dead）；现在：
/// `flag = overflow_flag(...)` → `flag = not(copy flag)` → `switch copy flag`（1 个 bool 临时，省 1 局部 +
/// 80k 语句/40k add）。断言：`not` 目标与 `overflow_flag` 目标同一局部、不出现第二个 bool 临时；
/// `switch` 仍按取反后的 flag 分支到 panic 块（语义不变：溢出→panic）。
#[test]
fn checked_arith_reuses_one_bool_temp_for_flag_and_not() {
    let text = mir_of("fn f(a: i64, b: i64) i64 {\n    return a + b\n}\n");
    assert!(
        text.contains("_4 = overflow_flag(copy _0 Add copy _1)"),
        "f 的溢出位应写进 bool 临时 `_4`：\n{text}"
    );
    assert!(
        text.contains("_4 = not(copy _4) -> bool"),
        "`not` 应复用同一个 bool 临时 `_4`（B4-R1 旧形是 `_5 = not(copy _4)`）：\n{text}"
    );
    assert!(
        !text.contains("_5 = not("),
        "不应再为 `not` 造第二个 bool 临时：\n{text}"
    );
    assert!(
        text.contains("switch copy _4 { 1 -> bb2, otherwise -> bb1 }"),
        "溢出检查仍应按取反后的 flag 分支（真→继续；假→panic 块）：\n{text}"
    );
    // 只需一个 bool 局部：`let _4: bool;` 存在、没有第二个 bool 局部。
    assert_eq!(
        text.matches(": bool;").count(),
        1,
        "每个被检查的加减乘只应有一个 bool 临时：\n{text}"
    );
}

/// B4-R1（GAP-25 P0）：lowering 的容量预留 + 赋值快速路径（`unmark_place` moved 为空、`mark_place_initialized`
/// 简单整根已初始化、`target_needs_drop`/同地点判定只用一次）+ 临时复用后：纯标量函数仍**配平 StorageLive/Dead**
/// （返回槽只 Live 不 Dead → live = dead+1）、每个 `+` 恰好 2 个局部（结果 + flag）、无 drop/flag 局部、无 `bitxor`；
/// 行为不变（40 次赋值零额外语句/局部）。
#[test]
fn scalar_assigns_balance_storage_with_one_temp_per_checked_add() {
    let mut src = String::from("fn f() i64 {\n");
    for i in 0..40 {
        src.push_str(&format!("    let v{i}: i64 = {i}i64\n"));
    }
    src.push_str("    let mut sum: i64 = 0i64\n");
    for i in 0..40 {
        src.push_str(&format!("    sum = sum + v{i}\n"));
    }
    src.push_str("    return sum\n}\n");
    let text = mir_of(&src);
    let live = text.matches("storage_live(").count();
    let dead = text.matches("storage_dead(").count();
    assert_eq!(
        live,
        dead + 1,
        "纯标量函数 StorageLive/StorageDead 应配平（仅返回槽只 Live）：live={live} dead={dead}\n{text}"
    );
    // 局部：40 个 v_i + sum + 40 个结果 t + 40 个 flag（复用同一 bool 放 not）+ 1 个返回槽 = 122；dead = 121。
    assert_eq!(live, 122, "局部数应为 40+1+40+40+1=122：\n{text}");
    assert_eq!(dead, 121, "StorageDead 应为 121：\n{text}");
    assert_eq!(
        text.matches("overflow_flag(").count(),
        40,
        "40 次 `+` 各一个 overflow_flag：\n{text}"
    );
    assert_eq!(
        text.matches("= not(").count(),
        40,
        "40 次 `+` 各一个 not（复用 flag 临时）：\n{text}"
    );
    assert!(!text.contains("drop("), "纯标量函数不应发 drop：\n{text}");
    assert!(
        !text.contains("bitxor"),
        "不应出现旧位技巧 bitxor：\n{text}"
    );
    assert!(
        !text.contains("<drop-flag") && !text.contains("<fflag"),
        "纯标量函数不应装 drop/字段 flag 局部：\n{text}"
    );
    // 每个 `sum = sum + v_i` 仍是一条 `sum = copy t` 赋值（结果先落 t 再赋目标）——不因快速路径丢赋值。
    assert_eq!(
        text.matches("= add(copy ").count(),
        40,
        "应有 40 条 add 结果计算：\n{text}"
    );
}
