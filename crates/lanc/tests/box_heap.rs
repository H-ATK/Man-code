//! GL-11c 主线 R25/R26（2026-12-19）：`Box<T>`——堆上单值（第一刀）+ 非 Copy/带析构元素收尾。
//!
//! R26 增补：`Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`/含堆聚合（元素 drop glue + move 进堆）、
//! `box_take(b)`（取回所有权并 free 外壳）、`b.field` 自动解引用（R26 仅 Copy/纯数据字段）、
//! `Box::new(x)` 别名（= `box_new`）；`*b` 移出非 Copy 值 2027-01-01 起支持（消费 b、load 堆上 T、free 外壳，等价 `box_take(b)`；再用 b → `E-USE-AFTER-MOVE`、与 `&b`/`&*b`/`&mut *b` 活跃借用冲突 → `E-BORROW-CONFLICT`）；`*b = …` 非 Copy 写回 R7 起支持（先析构旧 `*b` 再存新值，复用盒分配；仍须 `let mut b`）。
//!
//! GAP-03 新批 R18（2026-12-20）：**非 Copy 字段访问与部分移动**——`b.s` 读/借用（`string_len(b.s)`/`&b.s`）、
//! 移出（`let s = b.s`）、覆盖（`b.s = new` 先析构旧值）均已放开；部分移出后作用域末只析构剩余字段 +
//! 释放外壳；`*b = H(..)` 部分移出后只析构剩余字段再整体覆盖；整体使用/二次移动/显式 `drop(b)`/`box_take(b)`、
//! `&b.s` 借用期间移出/覆盖 `b.s`、`&*b` 借用期间移出字段 → move_check/borrow 拒绝（`E-USE-AFTER-MOVE`/
//! `E-BORROW-CONFLICT`）。本轮把原 R26 的 `box_field_noncopy_read.man`/`box_field_noncopy_write.man` 两个
//! 负例移出（现为合法），正/负例见 `box_field_move.rs`。整 `*b` 移出非 Copy 值自 2027-01-01 起支持（原 `box_deref_move_holder` 负例转正，见 `box_deref_move_owned_values`；移出后语义负例见 `box_owned_element_rules`）。
//!
//! 语义（第一刀，边界如实）：
//! - `TyData::Box(TyId)`：布局 `{ ptr }`（一个机器字），**非 Copy**、`needs_drop=true`（move 追踪 + 作用域末释放）；
//! - `box_new(x) -> Box<T>`：`malloc(size)` + store（元素判据 `box_elem_ok`：**可复制纯数据**——标量/纯数据
//!   struct/enum/数组/元组，**不含引用/裸指针/函数指针/切片/闭包/令牌/堆资源**；对齐 ≤16）；
//! - `*b` 读（按值复制元素）；`*b = …` 写（要求 `let mut b`）；`&*b` 共享借用参与借用检查；
//! - 析构：显式 `drop(b)` + 作用域末自动释放（drop glue = 取堆指针 → `free`；元素无析构，第一刀）；
//!   `Box` 可作局部/参数/返回值/struct 字段/数组元素（move 语义；聚合/数组 drop glue 递归到 Box）；
//! - **仍拒**：`Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`（元素有析构/堆资源 → 后续轮）、`Box<&T>`/
//!   `Box<*const T>`/`Box<fn>`/`Box<Cap<T>>` 等（生命周期/别名追踪 → 后续轮）、对齐 >16；
//! - **不做**：`b.field` 自动解引用（第一刀用 `(*b).field` 或 `let v = *b; v.field`）、`box_set`/`box_take`/
//!   `Box::new` 关联函数、`Box<dyn Trait>`、`Box` 的 `as` 转型、`#[no_alloc]` 里 `box_new` 的专门诊断（先随
//!   `malloc` 计为分配？——第一刀 `box_new` 走 `@malloc`，`#[no_alloc]` 检查未把它计入，记后续轮）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-box-heap-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-box-home-{tag}"));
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

const BOX_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    a: i64,
    b: i64
}

struct Holder {
    b: Box<i64>,
    n: i64
}

enum Msg {
    Idle,
    Move(i64)
}

fn make() Box<i64> {
    let b: Box<i64> = box_new(7i64)
    return b
}

fn take(b: Box<i64>) i64 {
    let x = *b
    return x + 1i64
}

fn main() i64 {
    // 1. 基本：box_new + `*b` 读
    let b: Box<i64> = box_new(42i64)
    let x = *b
    if x != 42i64 { return 1i64 }

    // 2. `*b = …` 写（要求 let mut）
    let mut mb: Box<i64> = box_new(1i64)
    *mb = 9i64
    if *mb != 9i64 { return 2i64 }

    // 3. 纯数据 struct 元素：`*p` 按值复制后访问字段
    let p: Box<Pair> = box_new(Pair(3i64, 4i64))
    let pv = *p
    if pv.a != 3i64 || pv.b != 4i64 { return 3i64 }

    // 4. 枚举元素：`*e` 复制后 match
    let e: Box<Msg> = box_new(Msg::Move(5i64))
    let ev = *e
    let n = match ev { Msg::Idle => 0i64, Msg::Move(v) => v }
    if n != 5i64 { return 4i64 }

    // 5. 返回值：make 里 Box move 出去，调用方持有并释放
    let m = make()
    if *m != 7i64 { return 5i64 }

    // 6. 显式 drop（之后不可再用由负例覆盖）
    let d: Box<i64> = box_new(3i64)
    drop(d)

    // 7. 数组元素：Box<[i64; 3]>（纯数据数组）
    let arr: Box<[i64; 3]> = box_new([1i64, 2i64, 3i64])
    let av = *arr
    if av[2] != 3i64 { return 6i64 }

    // 8. `&*b` 共享借用：经引用读堆上的值（借用检查参与）
    let leaf: Box<i64> = box_new(11i64)
    let rr = &*leaf
    let rv = *rr
    if rv != 11i64 { return 7i64 }

    // 9. struct 字段：`Box<i64>` 作为字段（move 进结构体；drop glue 递归释放）
    let hb: Box<i64> = box_new(5i64)
    let h = Holder(hb, 10i64)
    let hx = *h.b
    if hx != 5i64 || h.n != 10i64 { return 8i64 }

    // 10. 按值传参：Box move 进函数，函数结束自动释放
    let c: Box<i64> = box_new(20i64)
    let y = take(c)
    if y != 21i64 { return 9i64 }

    // 11. 数组元素：`[Box<i64>; 2]`（数组 drop glue 逐个释放）
    let a1: Box<i64> = box_new(1i64)
    let a2: Box<i64> = box_new(2i64)
    let ba: [Box<i64>; 2] = [a1, a2]
    if *ba[0] != 1i64 || *ba[1] != 2i64 { return 10i64 }

    // 12. `&mut *b` 可变借用：经引用写堆上的值（要求 let mut b）
    let mut wb: Box<i64> = box_new(1i64)
    let wr = &mut *wb
    *wr = 12i64
    if *wb != 12i64 { return 11i64 }

    return 0i64
}
"#;

#[test]
fn box_allocates_reads_writes_moves_and_drops() {
    let src = source("box_positive.man", BOX_POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Box 正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 元素限制（R25 起）：`Box<T>` 只接受可拥有（owned）类型；引用/裸指针/函数指针/切片/闭包/
/// 令牌/原子/共享单元一律拒绝（否则借用生命周期/别名/令牌会藏进堆里）。R26 起 `String`/`Vec`/`Box`
/// 与含它们的聚合已放行（见 `box_owned_elements_move_take_and_drop`）。
#[test]
fn box_element_restrictions_are_diagnostics() {
    let needle = "含引用/裸指针/函数指针/切片/闭包/令牌/原子/共享单元";
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "box_ref_elem.man",
            "fn f() {\n    let x = 1i64\n    let b: Box<&i64> = box_new(&x)\n}\n",
            needle,
        ),
        (
            "box_ptr_elem.man",
            "fn f() {\n    let x = 1i64\n    let p = &x as *const i64\n    let b: Box<*const i64> = box_new(p)\n}\n",
            needle,
        ),
        (
            "box_fn_elem.man",
            "fn g(x: i64) i64 {\n    return x\n}\nfn f() {\n    let fp: fn(i64) -> i64 = g\n    let b: Box<fn(i64) -> i64> = box_new(fp)\n}\n",
            needle,
        ),
        (
            "box_vec_ref_elem.man",
            "fn f() {\n    let x = 1i64\n    let mut v: Vec<&i64> = vec_new()\n    vec_push(v, &x)\n    let b: Box<Vec<&i64>> = box_new(v)\n}\n",
            needle,
        ),
        (
            "box_cap_elem.man",
            "fn f(c: Cap<u32>) {\n    let b: Box<Cap<u32>> = box_new(c)\n}\n",
            needle,
        ),
        (
            "box_shared_elem.man",
            "fn f(s: Shared<i64>) {\n    let b: Box<Shared<i64>> = box_new(s)\n}\n",
            needle,
        ),
        (
            "box_cs_elem.man",
            "fn f(cs: CriticalSection) {\n    let b: Box<CriticalSection> = box_new(cs)\n}\n",
            "CriticalSection",
        ),
        (
            "box_mmio_elem.man",
            "fn f(m: Mmio<i64>) {\n    let b: Box<Mmio<i64>> = box_new(m)\n}\n",
            needle,
        ),
    ];
    for (name, body, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\n{body}"),
        );
        let (exit, _out, err) = run_in(
            &target_home("elem"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(
            err.contains("E-UNSUPPORTED"),
            "[{name}] 应为 E-UNSUPPORTED：{err}"
        );
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}

/// move/借用/写权限/arity/类型/字段自动解引用（第一刀不做）的负例。
#[test]
fn box_move_borrow_and_write_rules() {
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "box_use_after_move.man",
            "fn f() {\n    let b: Box<i64> = box_new(1i64)\n    let c = b\n    let x = *b\n    let y = *c\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "box_double_drop.man",
            "fn f() {\n    let b: Box<i64> = box_new(1i64)\n    drop(b)\n    drop(b)\n}\n",
            "E-DOUBLE-DROP",
            "重复 drop",
        ),
        (
            "box_write_immut.man",
            "fn f() {\n    let b: Box<i64> = box_new(1i64)\n    *b = 2i64\n}\n",
            "E-ASSIGN-IMMUTABLE",
            "Box 绑定没有用 `let mut` 声明",
        ),
        (
            "box_borrow_then_drop.man",
            "fn f() {\n    let b: Box<i64> = box_new(1i64)\n    let r = &*b\n    drop(b)\n    let x = *r\n}\n",
            "E-BORROW-CONFLICT",
            "正被 `&b.*` 借用",
        ),
        (
            "box_arity0.man",
            "fn f() {\n    let b: Box<i64> = box_new()\n}\n",
            "E-CALL-ARITY",
            "`box_new` 需要 1 个参数",
        ),
        (
            "box_arity2.man",
            "fn f() {\n    let b: Box<i64> = box_new(1i64, 2i64)\n}\n",
            "E-CALL-ARITY",
            "`box_new` 需要 1 个参数",
        ),
        (
            "box_type_mismatch.man",
            "fn f() {\n    let b: Box<i64> = box_new(true)\n}\n",
            "E-TYPE-MISMATCH",
            "`box_new` 的结果需要 `Box<i64>`",
        ),
        (
            "box_deref_non_box.man",
            "fn f() {\n    let x = 5i64\n    let y = *x\n}\n",
            "E-TYPE-MISMATCH",
            "只能解引用指针、引用或 `Box<T>`",
        ),
        (
            "box_no_alloc.man",
            "#[no_alloc]\nfn f() {\n    let b: Box<i64> = box_new(1i64)\n    let x = *b\n}\n",
            "E-UNSUPPORTED",
            "不能用分配器",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\n{body}"),
        );
        let (exit, _out, err) = run_in(
            &target_home("rules"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}

/// R26：非 Copy / 带析构元素（`String`/`Vec`/`Box`/含堆聚合）——move 进堆、`box_take` 取回、
/// 元素 drop glue（先析构元素再 free 外壳）；`b.field` 自动解引用（Copy 字段）；`Box::new` 别名。
const BOX_OWNED_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    a: i64,
    b: i64
}

struct Holder {
    s: String,
    n: i64
}

fn main() i64 {
    // 1. Box<String>：box_new(move) → box_take → 使用（元素所有权移出；外壳 free）
    let b1: Box<String> = box_new(string_from("hi"))
    let s1 = box_take(b1)
    if !string_eq_str(s1, "hi") { return 1i64 }

    // 2. Box<Vec<i64>>：Vec move 进堆 → take 后使用
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 7i64)
    let bv: Box<Vec<i64>> = box_new(v)
    let v2 = box_take(bv)
    if vec_len(v2) != 1usize { return 2i64 }

    // 3. Box<Box<i64>>：嵌套；take 外层得到内层 Box，再解引用；另一个隐式 drop（递归析构）
    let inner: Box<i64> = box_new(5i64)
    let outer: Box<Box<i64>> = box_new(inner)
    let ib = box_take(outer)
    if *ib != 5i64 { return 3i64 }
    let inner2: Box<i64> = box_new(6i64)
    let outer2: Box<Box<i64>> = box_new(inner2)
    drop(outer2)

    // 4. Box<Holder>（含 String 字段的聚合）：move 进堆 → take 后访问字段；另一个隐式 drop
    let bh: Box<Holder> = box_new(Holder(string_from("z"), 3i64))
    let h = box_take(bh)
    if !string_eq_str(h.s, "z") || h.n != 3i64 { return 4i64 }
    let bh2: Box<Holder> = box_new(Holder(string_from("q"), 4i64))
    drop(bh2)

    // 5. Box<Pair> 字段自动解引用：读 + 写（写需 let mut）
    let p: Box<Pair> = box_new(Pair(1i64, 2i64))
    if p.a != 1i64 || p.b != 2i64 { return 5i64 }
    let mut mp: Box<Pair> = box_new(Pair(1i64, 2i64))
    mp.a = 9i64
    mp.b = 10i64
    if mp.a != 9i64 || mp.b != 10i64 { return 6i64 }

    // 6. `Box::new` 是 `box_new` 的别名
    let alias: Box<i64> = Box::new(42i64)
    if *alias != 42i64 { return 7i64 }

    // 7. String move 进 Box；隐式 drop 释放（源已 move，不双 free）
    let mv = string_from("moved")
    let bm: Box<String> = box_new(mv)
    drop(bm)

    // 8. `&*b` 借用读后再 take
    let bs: Box<String> = box_new(string_from("borrow"))
    let r: &String = &*bs
    let sv: &str = r as &str
    if !str_eq(sv, "borrow") { return 8i64 }
    let s2 = box_take(bs)
    if !string_eq_str(s2, "borrow") { return 9i64 }

    // 9. Box<String> 作用域末隐式 drop（元素 String 先 drop 再 free 外壳）
    let b3: Box<String> = box_new(string_from("dropme"))
    let _x = b3

    return 0i64
}
"#;

#[test]
fn box_owned_elements_move_take_and_drop() {
    let src = source("box_owned_positive.man", BOX_OWNED_SRC);
    let home = target_home("owned");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Box 非 Copy 元素正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11c（2027-01-01）：`*b` 在值上下文把 `Box<T>` 里的**非 Copy 有析构值**移出来——lower 成 `Rvalue::BoxTake`
/// （消费 b、load 堆上 T、free 外壳，等价 `box_take(b)`）；`let v: String = *b`/`let h: Holder = *b`/`consume(*b)`/
/// `return *b`/`Box<Vec<String>>`/`Box<Box<String>>` 均通过；移出后 b 不可再用、与活跃借用冲突（负例见
/// `box_owned_element_rules`）；`--run` exit 0（无双重 free/析构正确）。
#[test]
fn box_deref_move_owned_values() {
    const DEREF_MOVE_SRC: &str = r#"#[panic_handler]
fn on_panic() ! { loop { } }

struct Holder { s: String, n: i64 }
fn consume(s: String) i64 { return string_len(s) as i64 }
fn take_box(b: Box<String>) String { return *b }
fn main() i64 {
    let b: Box<String> = box_new(string_from("ab"))
    let v: String = *b
    if string_len(v) != 2usize { return 1i64 }
    let b2: Box<String> = box_new(string_from("xyz"))
    let n = consume(*b2)
    if n != 3i64 { return 2i64 }
    let hb: Box<Holder> = box_new(Holder(string_from("q"), 7i64))
    let h: Holder = *hb
    if h.n != 7i64 || string_len(h.s) != 1usize { return 3i64 }
    let b3: Box<String> = box_new(string_from("zz"))
    let s3: String = *b3
    if !string_eq_str(s3, "zz") { return 4i64 }
    let mut bv: Box<Vec<String>> = box_new(vec_new())
    vec_push(*bv, string_from("k"))
    let vv: Vec<String> = *bv
    if vec_len(vv) != 1usize { return 5i64 }
    let bb: Box<Box<String>> = box_new(box_new(string_from("n")))
    let inner: Box<String> = *bb
    let s4: String = *inner
    if string_len(s4) != 1usize { return 6i64 }
    let s5: String = take_box(box_new(string_from("r")))
    if !string_eq_str(s5, "r") { return 7i64 }
    return 0i64
}"#;
    let src = source("box_deref_move_owned.man", DEREF_MOVE_SRC);
    let home = target_home("deref-move");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "`*b` 非 Copy 移出正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负例：`*b` 移出后再用/再 drop/借用冲突（2027-01-01 起移出合法）；不能 `*b =` 写回（不可变）；非 Copy 字段不自动解引用；
/// `box_take` 的类型/arity/借用/重复取；move 进 Box 后源不可再用；`#[no_alloc]` 计分配。
#[test]
fn box_owned_element_rules() {
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\nstruct Pair {\n    a: i64,\n    b: i64\n}\nstruct Holder {\n    s: String,\n    n: i64\n}\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        // 2027-01-01：`*b` 非 Copy 移出已支持（原 `box_deref_move_string/holder` 负例转正，见 `box_deref_move_owned_values`）；
        // 下列为移出后的语义负例：再用 b / 再 drop / 与活跃借用冲突。
        (
            "box_deref_move_twice.man",
            "fn f() {\n    let b: Box<String> = box_new(string_from(\"a\"))\n    let s = *b\n    let t = *b\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "box_deref_move_use_after.man",
            "fn f() {\n    let b: Box<String> = box_new(string_from(\"a\"))\n    let s = *b\n    let c = b\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "box_deref_move_drop_after.man",
            "fn f() {\n    let b: Box<String> = box_new(string_from(\"a\"))\n    let s = *b\n    drop(b)\n}\n",
            "E-DOUBLE-DROP",
            "被重复 drop/free",
        ),
        (
            "box_deref_move_borrowed_whole.man",
            "fn f() {\n    let b: Box<String> = box_new(string_from(\"a\"))\n    let r = &b\n    let s = *b\n    if string_len(*r) != 1usize { }\n}\n",
            "E-BORROW-CONFLICT",
            "正被 `&b` 借用",
        ),
        (
            "box_deref_move_borrowed_deref.man",
            "fn f() {\n    let b: Box<String> = box_new(string_from(\"a\"))\n    let r = &*b\n    let s = *b\n    let n = string_len(r)\n}\n",
            "E-BORROW-CONFLICT",
            "正被 `&b.*` 借用",
        ),
        (
            "box_deref_move_borrowed_mut.man",
            "fn f() {\n    let mut b: Box<String> = box_new(string_from(\"a\"))\n    let r = &mut *b\n    let s = *b\n    string_push_char(r, 'x')\n}\n",
            "E-BORROW-CONFLICT",
            "正被 `&mut b.*` 借用",
        ),
        // GAP-03 新批 R7：`*b = …` 对非 Copy 有析构元素已放开（先析构旧 `*b` 再存新值）；仍须 `let mut b`。
        (
            "box_write_owned_immut.man",
            "fn f() {\n    let b: Box<String> = box_new(string_from(\"a\"))\n    *b = string_from(\"b\")\n}\n",
            "E-ASSIGN-IMMUTABLE",
            "Box 绑定没有用 `let mut` 声明",
        ),
        (
            "box_field_unknown.man",
            "fn f() {\n    let p: Box<Pair> = box_new(Pair(1i64, 2i64))\n    let x = p.zzz\n}\n",
            "E-FIELD-UNKNOWN",
            "`Box` 指向的类型没有字段",
        ),
        (
            "box_take_nonbox.man",
            "fn f() {\n    let x = 1i64\n    let y = box_take(x)\n}\n",
            "E-TYPE-MISMATCH",
            "`box_take` 的参数必须是 `Box<T>`",
        ),
        (
            "box_take_arity.man",
            "fn f() {\n    let b: Box<i64> = box_new(1i64)\n    let x = box_take()\n}\n",
            "E-CALL-ARITY",
            "`box_take` 需要 1 个参数",
        ),
        (
            "box_take_borrowed.man",
            "fn f() {\n    let b: Box<i64> = box_new(1i64)\n    let r = &*b\n    let x = box_take(b)\n    let y = *r\n}\n",
            "E-BORROW-CONFLICT",
            "正被 `&b.*` 借用",
        ),
        (
            "box_take_twice.man",
            "fn f() {\n    let b: Box<i64> = box_new(1i64)\n    let x = box_take(b)\n    let y = box_take(b)\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "box_take_after_move.man",
            "fn f() {\n    let b: Box<String> = box_new(string_from(\"a\"))\n    let c = b\n    let s = box_take(b)\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "box_new_move_source_reuse.man",
            "fn f() {\n    let s = string_from(\"a\")\n    let b: Box<String> = box_new(s)\n    let c: Box<String> = box_new(s)\n}\n",
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
        (
            "box_owned_elem_mismatch.man",
            "fn f() {\n    let b: Box<String> = box_new(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "`box_new` 的结果需要 `Box<String>`",
        ),
        (
            "box_take_no_alloc.man",
            "#[no_alloc]\nfn f(b: Box<i64>) {\n    let x = box_take(b)\n}\n",
            "E-UNSUPPORTED",
            "不能用分配器",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source(name, &format!("{header}{body}"));
        let (exit, _out, err) = run_in(
            &target_home("owned-rules"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}

/// B3-R4（GL-11c）：`Box<Vec<T>>` / `Box<String>` / `Box<HashMap<i64,i64>>` **多级**——`box_new(vec_new())`/
/// `box_new(hashmap_new())`/`box_new(box_new(vec_new()))` 推断（期望类型递归传给实参）；内建接收者自动解引用
/// （`vec_push(b, x)`/`vec_len(b)`/`vec_get(b, i)`/`vec_clear(b)`/`string_len(b)`/`hashmap_insert(b, k, v)`/
/// `hashmap_get(b, k)`/`hashmap_len(b)`/`hashmap_take` 走 `*b`）；`box_take` 取回 Map；`for x in b`（Box<Vec>）；
/// `Box<Box<Vec>>` 读 `vec_len(**bb)`、**写** `vec_push(*bb, ..)`（B3-R21 起 `place_mutability` 递归：需 `let mut bb`）；
/// `Box<Box<HashMap>>` 写 `hashmap_insert(*mm, ..)`；`Box<Vec<String>>` push 后 `vec_len`；显式 `*b` 仍可用。`--run` exit 0。
#[test]
fn boxed_containers_auto_deref_and_inference() {
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let body = r#"fn main() i64 {
    let mut b: Box<Vec<i64>> = box_new(vec_new())
    vec_push(b, 1i64)
    vec_push(b, 2i64)
    assert_eq(vec_len(b), 2usize)
    assert_eq(vec_get(b, 1usize), 2i64)
    vec_clear(b)
    assert_eq(vec_len(b), 0usize)
    let s: Box<String> = box_new(string_from("ab"))
    assert_eq(string_len(s), 2usize)
    if !str_eq(&*s, "ab") { return 1i64 }
    let mut bs: Box<Vec<String>> = box_new(vec_new())
    vec_push(bs, string_from("aa"))
    vec_push(bs, string_from("bbb"))
    assert_eq(vec_len(bs), 2usize)
    let mut inner: Vec<i64> = vec_new()
    vec_push(inner, 5i64)
    let bb: Box<Box<Vec<i64>>> = box_new(box_new(inner))
    assert_eq(vec_len(**bb), 1usize)
    let mut bbw: Box<Box<Vec<i64>>> = box_new(box_new(vec_new()))
    vec_push(*bbw, 7i64)
    vec_push(*bbw, 8i64)
    assert_eq(vec_len(*bbw), 2usize)
    assert_eq(vec_len(**bbw), 2usize)
    let mut sum2: i64 = 0i64
    for x in **bbw { sum2 = sum2 + x }
    assert_eq(sum2, 15i64)
    let mut mm: Box<Box<HashMap<i64, i64>>> = box_new(box_new(hashmap_new()))
    hashmap_insert(*mm, 5i64, 6i64)
    assert_eq(hashmap_len(*mm), 1usize)
    assert_eq(hashmap_get(*mm, 5i64), 6i64)
    let mut m: Box<HashMap<i64, i64>> = box_new(hashmap_new())
    hashmap_insert(m, 1i64, 2i64)
    hashmap_insert(m, 3i64, 4i64)
    assert_eq(hashmap_len(m), 2usize)
    assert_eq(hashmap_get(m, 1i64), 2i64)
    let m2: HashMap<i64, i64> = box_take(m)
    assert_eq(hashmap_get(m2, 3i64), 4i64)
    let mut b2: Box<Vec<i64>> = box_new(vec_new())
    vec_push(b2, 1i64)
    vec_push(b2, 5i64)
    let mut sum: i64 = 0i64
    for x in b2 { sum = sum + x }
    assert_eq(sum, 6i64)
    let mut ex: Box<Vec<i64>> = box_new(vec_new())
    vec_push(*ex, 7i64)
    assert_eq(vec_len(*ex), 1usize)
    return 0i64
}
"#;
    let src = source("box_multi_pos.man", &format!("{hdr}{body}"));
    let home = target_home("multi_pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Box 容器多级正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let (exit, _ir, err) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--emit-ir 应通过：{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R4 续（边界/负例）：自动解引用只对 `Box<Vec|String|HashMap>` 一层生效——不可变绑定写 `E-TYPE-MISMATCH`；
/// 元素类型不符；`string_len` 对 `Box<Vec>` / `vec_len` 对 `Box<i64>` 不解引用（报原类型）；`Box<&i64>` 仍
/// `E-UNSUPPORTED`；无类型上下文 `box_new(hashmap_new())` 仍 `E-INFER-AMBIGUOUS`；`Box<HashMap>` 不可变插入拒绝；
/// **B3-R21 起**多层 `Box<Box<Vec>>` 写（`vec_push(*bb, ..)`/`hashmap_insert(*mm, ..)`）**放开**（`place_mutability`
/// 递归内部地点，需 `let mut bb`；旧 R4 边界「只读 `**bb`、写拒绝」）；`let bb` 非 mut 仍 `E-TYPE-MISMATCH`。
#[test]
fn boxed_container_boundaries() {
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "box_multi_push_immut.man",
            "fn main() i64 {\n    let b: Box<Vec<i64>> = box_new(vec_new())\n    vec_push(b, 1i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "vec_push` 要修改这个 Vec，第一参必须是可变地点",
        ),
        (
            "box_multi_elem_type.man",
            "fn main() i64 {\n    let mut b: Box<Vec<i64>> = box_new(vec_new())\n    vec_push(b, 1.0f64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "vec_push 的元素需要 `i64`，却得到 `f64`",
        ),
        (
            "box_multi_string_on_vec.man",
            "fn main() i64 {\n    let b: Box<Vec<i64>> = box_new(vec_new())\n    let n: usize = string_len(b)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "string_len 的参数需要 `String`，却得到 `Vec<i64>`",
        ),
        (
            "box_multi_vec_on_int.man",
            "fn main() i64 {\n    let b: Box<i64> = box_new(5i64)\n    let n: usize = vec_len(b)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `Vec<T>`，这里是 `Box<i64>`",
        ),
        (
            "box_multi_ref_elem.man",
            "fn main() i64 {\n    let x: i64 = 1i64\n    let b: Box<&i64> = box_new(&x)\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "暂不支持元素 `&i64`",
        ),
        (
            "box_multi_ambiguous.man",
            "fn main() i64 {\n    let b = box_new(hashmap_new())\n    return 0i64\n}\n",
            "E-INFER-AMBIGUOUS",
            "无法推断 `HashMap` 的键/值类型",
        ),
        (
            "box_multi_map_immut.man",
            "fn main() i64 {\n    let m: Box<HashMap<i64, i64>> = box_new(hashmap_new())\n    hashmap_insert(m, 1i64, 2i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "hashmap_insert` 要修改 HashMap，第一参必须是可变地点",
        ),
        (
            "box_multi_nested_write_immut.man",
            "fn main() i64 {\n    let bb: Box<Box<Vec<i64>>> = box_new(box_new(vec_new()))\n    vec_push(*bb, 1i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "vec_push` 要修改这个 Vec，第一参必须是可变地点",
        ),
    ];
    let home = target_home("multi_neg");
    for (name, body, code, needle) in cases {
        let src = source(name, &format!("{hdr}{body}"));
        let (exit, _o, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 应含 `{needle}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}
