//! GAP-03 主线 R31（2026-12-19）：含堆载荷 enum 的 `needs_drop` / move / drop 追踪。
//!
//! R31 前 `needs_drop(Enum)` 恒 false：`Msg::Text(String)` 不参与析构/move（`drop(m)` 报
//! `E-DROP-COPY`、`let m2=m1` 按复制、struct/Vec/Box 里的 owned 载荷泄漏）。R31：
//! - `needs_drop(Enum)` = 任一变体任一字段 needs_drop（递归）；纯数据 enum 仍 false（R17/R18/R22/R25
//!   的纯数据枚举 / `Box<Msg>` 复制语义不变）；
//! - drop glue：`@__man_drop_<Enum>` 读 tag（偏移 0/i32）`switch` 到**当前变体**，只析构该变体 owned
//!   payload 字段（逆声明序）；`collect_drop_types` 递归 enum 变体字段（struct/Vec/Box/嵌套 enum 跟着走）；
//! - move/borrow：`let m2=m1`/传参/返回/`drop(m)`/`&m` 期间移动 都按 owned 走（R30 移动即写自动生效）；
//! - `match` 绑定 owned 载荷：binding 接管 payload，scrutinee 标为已移走（否则双 free）；`_` 不绑定 →
//!   scrutinee 照常 drop；arm body 直接是 binding → binding move 进结果（既有逻辑）。
//! - 边界：多 owned 字段变体里未绑定的 owned 字段、或「绑定 arm 未命中但同 enum 另有 owned 变体」时
//!   保守移动整个 scrutinee → 可能泄漏（不双 free）；`match` 不支持按引用绑定；纯数据 enum 的
//!   `match`/复制保持原语义。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-enum-drop-{}", std::process::id()))
        .join(tag)
}

fn prepare(tag: &str) -> PathBuf {
    let d = dir(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = dir(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-enum-drop-home-{tag}"));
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

/// 正向：owned enum 的 match 绑定/`_`/Num 变体/结构体字段/Vec/Box/显式 drop/嵌套 enum/
/// 绑定后 arm 内使用/`take(m)`/字段拆分；纯数据 enum 在 `#[no_alloc]` 下仍允许。
const ENUM_DROP_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Msg {
    Text(String),
    Num(i64)
}

enum Outer {
    Inner(Msg),
    Empty
}

enum Flag {
    On(i64),
    Off
}

struct Holder {
    m: Msg,
    k: i64
}

struct Holder2 {
    m: Msg,
    k: i64
}

fn take(m: Msg) {
    drop(m)
}

#[no_alloc]
fn no_alloc_flag(x: Flag) {
}

fn main() i64 {
    // 1. match 绑定 owned 载荷（arm body 直接是 binding → move 进结果）
    let m1 = Msg::Text(string_from("hi"))
    let r = match m1 {
        Msg::Text(x) => x,
        Msg::Num(_) => string_from("z")
    }
    if !string_eq_str(r, "hi") { return 1i64 }

    // 2. `_` 不绑定 → scrutinee 照常 drop（payload 释放）
    let m2 = Msg::Text(string_from("bye"))
    let n2 = match m2 {
        Msg::Text(_) => 1i64,
        Msg::Num(k) => k
    }
    if n2 != 1i64 { return 2i64 }

    // 3. Num 变体（同 enum 类型 needs_drop=true；无 owned 绑定 → 无 drop 动作）
    let m3 = Msg::Num(5i64)
    let n3 = match m3 {
        Msg::Text(_) => 0i64,
        Msg::Num(k) => k
    }
    if n3 != 5i64 { return 3i64 }

    // 4. 结构体字段里的 owned enum：绑定 h.m 的载荷 → 字段移出、h 不再 drop 该字段
    let h = Holder(Msg::Text(string_from("q")), 7i64)
    let r4 = match h.m {
        Msg::Text(x) => x,
        Msg::Num(_) => string_from("z")
    }
    if !string_eq_str(r4, "q") { return 4i64 }

    // 5. Vec<Msg>：逐元素析构（Text payload 释放 + 缓冲区 free）
    let mut v: Vec<Msg> = vec_new()
    vec_push(v, Msg::Text(string_from("a")))
    vec_push(v, Msg::Num(2i64))

    // 6. Box<Msg>：外壳 free 前先析构 enum 载荷
    let _b: Box<Msg> = box_new(Msg::Text(string_from("b")))

    // 7. 显式 drop(owned enum)（R31 前是 E-DROP-COPY）
    let m7 = Msg::Text(string_from("c"))
    drop(m7)

    // 8. 嵌套 enum（Outer::Inner(Msg::Text(..))）递归析构
    let _o = Outer::Inner(Msg::Text(string_from("d")))

    // 9. 绑定后在 arm body 使用（string_len 取 String 值）
    let m9 = Msg::Text(string_from("xy"))
    let n9 = match m9 {
        Msg::Text(x) => string_len(x),
        Msg::Num(_) => 0usize
    }
    if n9 != 2usize { return 9i64 }

    // 10. take(m) 移动 owned enum（借用已结束）
    let m10 = Msg::Text(string_from("e"))
    take(m10)

    // 11. 字段拆分：移动 h9.m 时 &h9.k 仍活跃（其他字段借用不冲突）
    let h9 = Holder2(Msg::Text(string_from("f")), 9i64)
    let rk = &h9.k
    let mm = h9.m
    let bk = rk as *const i64 as usize
    if bk == 0usize { return 11i64 }
    let n11 = match mm {
        Msg::Text(_) => 1i64,
        Msg::Num(k) => k
    }
    if n11 != 1i64 { return 12i64 }

    // 12. 纯数据 enum 在 no_alloc 下允许（无 drop/分配）
    let _fl = Flag::On(1i64)
    no_alloc_flag(_fl)

    return 0i64
}
"#;

#[test]
fn owned_enum_payloads_are_dropped_and_moved() {
    prepare("pos");
    let src = source("pos", "enum_owned_positive.man", ENUM_DROP_POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "owned enum 正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负向：owned enum 的 use-after-move / double-drop / 借用期间移动·析构·传参 /
/// `#[no_alloc]` 下 owned enum（含 struct 含 owned enum）/ 整结构体与字段移动冲突。
#[test]
fn owned_enum_move_borrow_and_no_alloc_rules() {
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\nenum Msg {\n    Text(String),\n    Num(i64)\n}\nstruct H {\n    m: Msg,\n    k: i64\n}\nfn take(m: Msg) {\n    drop(m)\n}\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "enum_use_after_move.man",
            "fn f() {\n    let m1 = Msg::Text(string_from(\"a\"))\n    let m2 = m1\n    let n = match m1 {\n        Msg::Text(_) => 1i64,\n        Msg::Num(k) => k\n    }\n    drop(m2)\n}\n",
            "E-USE-AFTER-MOVE",
            "`m1` 已 move/drop，不能再用",
        ),
        (
            "enum_double_drop.man",
            "fn f() {\n    let m = Msg::Text(string_from(\"a\"))\n    drop(m)\n    drop(m)\n}\n",
            "E-DOUBLE-DROP",
            "`m` 被重复 drop/free",
        ),
        (
            "enum_move_while_borrowed.man",
            "fn f() {\n    let m = Msg::Text(string_from(\"a\"))\n    let r = &m\n    let m2 = m\n    let b = r as *const Msg as usize\n    if b != 0usize { }\n    drop(m2)\n}\n",
            "E-BORROW-CONFLICT",
            "无法移动 `m`：它正被 `&m` 借用",
        ),
        (
            "enum_drop_while_borrowed.man",
            "fn f() {\n    let m = Msg::Text(string_from(\"a\"))\n    let r = &m\n    drop(m)\n    let b = r as *const Msg as usize\n    if b != 0usize { }\n}\n",
            "E-BORROW-CONFLICT",
            "无法析构 `m`：它正被 `&m` 借用",
        ),
        (
            "enum_call_while_borrowed.man",
            "fn f() {\n    let m = Msg::Text(string_from(\"a\"))\n    let r = &m\n    take(m)\n    let b = r as *const Msg as usize\n    if b != 0usize { }\n}\n",
            "E-BORROW-CONFLICT",
            "无法移动 `m`：它正被 `&m` 借用",
        ),
        (
            "enum_no_alloc_param.man",
            "#[no_alloc]\nfn g(m: Msg) {\n}\n",
            "E-UNSUPPORTED",
            "不能用分配器",
        ),
        (
            "enum_no_alloc_struct.man",
            "#[no_alloc]\nfn g(h: H) {\n}\n",
            "E-UNSUPPORTED",
            "不能用分配器",
        ),
        (
            "enum_move_whole_struct_while_field_borrowed.man",
            "fn f() {\n    let h = H(Msg::Text(string_from(\"a\")), 1i64)\n    let r = &h.m\n    let h2 = h\n    let b = r as *const Msg as usize\n    if b != 0usize { }\n    drop(h2)\n}\n",
            "E-BORROW-CONFLICT",
            "无法移动 `h`：它正被 `&h.m` 借用",
        ),
        (
            "enum_move_field_while_same_field_borrowed.man",
            "fn f() {\n    let h = H(Msg::Text(string_from(\"a\")), 1i64)\n    let r = &h.m\n    let mm = h.m\n    let b = r as *const Msg as usize\n    if b != 0usize { }\n    drop(mm)\n}\n",
            "E-BORROW-CONFLICT",
            "无法移动 `h.m`：它正被 `&h.m` 借用",
        ),
    ];
    prepare("neg");
    for (name, body, code, needle) in cases {
        let src = source("neg", name, &format!("{header}{body}"));
        let (exit, _out, err) = run_in(
            &target_home("neg"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}

/// GAP-03 细化（2026-12-20 新一批 R1）：owned enum `match` 的静态 move 追踪 + 未绑定 owned 载荷析构。
///
/// 旧代码两类问题（实测）：
/// 1. **双重释放**：`match m { Msg::Text(s) => ... }` 之后 `drop(m)`/再用 `m`/再匹配/按值传参，旧代码
///    `--check` 通过、`--run` 退出 116（allocator 双 free）；现：读取 owned `EnumPayload` 把 scrutinee
///    标为已移走 → `drop(m)` = `E-DOUBLE-DROP`、再用/再匹配/传参 = `E-USE-AFTER-MOVE`。
/// 2. **部分绑定 / 未命中 arm 泄漏**：消费型 match（任一 arm 绑定 owned 载荷，或 scrutinee 是临时值）中，
///    variant arm 未绑定的 owned payload 字段 → 隐藏 `unbound`（作用域末自动 Drop）；wildcard 兜底 →
///    整个 scrutinee 移进隐藏 `unbound_enum`（作用域末按 tag Drop）；temp scrutinee 一律按消费处理。
///    非消费（用户局部 + 无 owned 绑定，如 `Msg::Text(_)`/Copy 绑定）保持原语义：仍可复用/显式 drop。
#[test]
fn owned_match_moves_scrutinee_and_drops_unbound_payloads() {
    let pos = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Msg {
    Text(String),
    Num(i64)
}

enum Pair {
    Two(String, i64),
    Both(String, String),
    None
}

struct HolderP {
    p: Pair,
    k: i64
}

fn make_pair() Pair {
    return Pair::Both(string_from("t1"), string_from("t2"))
}

fn make_two() Pair {
    return Pair::Two(string_from("t3"), 9i64)
}

fn main() i64 {
    // 1. 用户局部：绑定 owned a + 未绑定 owned 字段（Pair::Both 的第二个 String）
    let p1 = Pair::Both(string_from("a"), string_from("b"))
    let n1 = match p1 {
        Pair::Both(a, _) => string_len(a),
        _ => 0usize
    }
    if n1 != 1usize { return 1i64 }

    // 2. 用户局部：另一 arm 绑定 owned → 消费；运行时落在 wildcard（Two 含 owned String）
    let p2 = Pair::Two(string_from("c"), 5i64)
    let n2 = match p2 {
        Pair::Both(a, _) => string_len(a) as i64,
        _ => 7i64
    }
    if n2 != 7i64 { return 2i64 }

    // 3. 临时 scrutinee（函数返回 owned enum）：全绑定
    let n3 = match make_pair() {
        Pair::Both(x, y) => string_len(x) + string_len(y),
        _ => 0usize
    }
    if n3 != 4usize { return 3i64 }

    // 4. 临时 scrutinee：wildcard 兜底 → 隐藏 unbound_enum 按 tag 析构
    let n4 = match make_two() {
        Pair::Two(_, k) => k,
        _ => 0i64
    }
    if n4 != 9i64 { return 4i64 }

    // 5. 字段 scrutinee（结构体字段 h.p）：部分绑定；h.k 仍可读
    let h = HolderP(Pair::Both(string_from("d"), string_from("e")), 3i64)
    let n5 = match h.p {
        Pair::Both(a, _) => string_len(a),
        _ => 0usize
    }
    if n5 != 1usize || h.k != 3i64 { return 5i64 }

    // 6. 非消费：Copy-only/通配模式（无 owned 绑定）用户局部 → 仍可复用/显式 drop
    let m6 = Msg::Text(string_from("f"))
    let n6 = match m6 {
        Msg::Text(_) => 1i64,
        Msg::Num(k) => k
    }
    drop(m6)
    if n6 != 1i64 { return 6i64 }

    // 7. 非消费：Copy 字段绑定（i64）
    let m7 = Msg::Num(4i64)
    let n7 = match m7 {
        Msg::Num(k) => k,
        Msg::Text(_) => 0i64
    }
    if n7 != 4i64 { return 7i64 }

    // 8. 全绑定 owned（Two(a, k)）
    let p8 = Pair::Two(string_from("g"), 11i64)
    let n8 = match p8 {
        Pair::Two(a, k) => string_len(a) as i64 + k,
        _ => 0i64
    }
    if n8 != 12i64 { return 8i64 }

    // 9. 全绑定 owned（Both(a, b)：两个 String 都被绑定）
    let p9 = Pair::Both(string_from("h"), string_from("i"))
    let n9 = match p9 {
        Pair::Both(a, b) => string_len(a) + string_len(b),
        _ => 0usize
    }
    if n9 != 2usize { return 9i64 }

    return 0i64
}
"#;
    prepare("partial");
    let home = target_home("partial");
    let src = source("partial", "enum_partial_positive.man", pos);
    let ps = src.to_str().expect("utf8");
    let (exit, out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(
        exit,
        Some(0),
        "部分绑定/未绑定载荷正向应通过检查：{out}{err}"
    );
    let (code, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(
        code,
        Some(0),
        "部分绑定/未绑定载荷正向应运行返回 0（无双 free）：{out}{err}"
    );

    // MIR 证据：Both 第二个 String 未绑定 → 隐藏 payload 拆取；wildcard/temp → 整 enum 移动；多路 drop。
    let (c, mir, err) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c, Some(0), "emit-mir 应成功：{err}");
    assert!(
        mir.lines()
            .any(|l| l.contains("payload(") && l.contains("v1, f1") && l.contains("-> String")),
        "MIR 应含 Both 未绑定字段（v1, f1）的隐藏 payload 拆取：{mir}"
    );
    assert!(
        mir.lines().filter(|l| l.contains("payload(")).count() >= 5,
        "MIR 应有多处 payload 拆取：{mir}"
    );
    assert!(
        mir.lines()
            .filter(|l| l.trim_start().starts_with('_') && l.contains(" = _"))
            .count()
            >= 2,
        "MIR 应含 wildcard/temp 的整 enum 隐藏移动（`_N = _M`）：{mir}"
    );
    assert!(
        mir.matches("drop(_").count() >= 4,
        "MIR 应有多路隐藏/绑定 Drop：{mir}"
    );
    // IR 证据：enum/字段 drop glue（@__man_drop_*）与 free 均被调用。
    let (c, ir, err) = run_in(&home, &["--emit-ir", ps]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    assert!(
        ir.contains("define void @__man_drop_"),
        "IR 应有 drop glue 定义：{err}"
    );
    assert!(
        ir.contains("call void @__man_drop_"),
        "IR 应调用 drop glue：{err}"
    );
    assert!(ir.contains("call void @free"), "IR 应调用 free：{err}");

    // 负向：owned 绑定后 scrutinee 被静态视为已移走。
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\nenum Msg {\n    Text(String),\n    Num(i64)\n}\nenum Pair {\n    Two(String, i64),\n    Both(String, String),\n    None\n}\nstruct HolderP {\n    p: Pair,\n    k: i64\n}\nfn take(m: Msg) {\n    drop(m)\n}\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "match_owned_then_drop.man",
            "fn main() i64 {\n    let m = Msg::Text(string_from(\"hi\"))\n    let n = match m { Msg::Text(s) => string_len(s), Msg::Num(_) => 0usize }\n    drop(m)\n    if n == 2usize { return 0i64 }\n    return 1i64\n}\n",
            "E-DOUBLE-DROP",
            "`m` 被重复 drop/free",
        ),
        (
            "match_owned_then_rematch.man",
            "fn main() i64 {\n    let m = Msg::Text(string_from(\"hi\"))\n    let n = match m { Msg::Text(s) => string_len(s), Msg::Num(_) => 0usize }\n    let k = match m { Msg::Text(s) => string_len(s), Msg::Num(_) => 0usize }\n    if n + k == 4usize { return 0i64 }\n    return 1i64\n}\n",
            "E-USE-AFTER-MOVE",
            "`m` 已 move/drop，不能再用",
        ),
        (
            "match_owned_wildcard_then_drop.man",
            "fn main() i64 {\n    let m = Msg::Text(string_from(\"hi\"))\n    let n = match m { Msg::Text(s) => string_len(s), _ => 0usize }\n    drop(m)\n    if n == 2usize { return 0i64 }\n    return 1i64\n}\n",
            "E-DOUBLE-DROP",
            "`m` 被重复 drop/free",
        ),
        (
            "match_owned_then_take.man",
            "fn main() i64 {\n    let m = Msg::Text(string_from(\"hi\"))\n    let n = match m { Msg::Text(s) => string_len(s), Msg::Num(_) => 0usize }\n    take(m)\n    if n == 2usize { return 0i64 }\n    return 1i64\n}\n",
            "E-USE-AFTER-MOVE",
            "`m` 已 move/drop，不能再用",
        ),
        (
            "match_owned_field_then_drop_struct.man",
            "fn main() i64 {\n    let h = HolderP(Pair::Both(string_from(\"d\"), string_from(\"e\")), 3i64)\n    let n = match h.p { Pair::Both(a, _) => string_len(a), _ => 0usize }\n    drop(h)\n    if n == 1usize { return 0i64 }\n    return 1i64\n}\n",
            "E-USE-AFTER-MOVE",
            "`h` 已 move/drop，不能再用",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("partial", name, &format!("{header}{body}"));
        let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}
