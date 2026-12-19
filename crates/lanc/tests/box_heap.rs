//! GL-11c 主线 R25（2026-12-19）：`Box<T>` 第一刀——堆上单值。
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
    let d = std::env::temp_dir().join("lanc-box-heap");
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

/// 第一刀边界：`Box<T>` 只接受可复制纯数据、无引用/指针/析构的元素。
#[test]
fn box_element_restrictions_are_diagnostics() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "box_string_elem.man",
            "fn f() {\n    let b: Box<String> = box_new(string_from(\"hi\"))\n}\n",
            "有析构/堆资源",
        ),
        (
            "box_vec_elem.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let b: Box<Vec<i64>> = box_new(v)\n}\n",
            "有析构/堆资源",
        ),
        (
            "box_box_elem.man",
            "fn f() {\n    let inner: Box<i64> = box_new(1i64)\n    let b: Box<Box<i64>> = box_new(inner)\n}\n",
            "有析构/堆资源",
        ),
        (
            "box_ref_elem.man",
            "fn f() {\n    let x = 1i64\n    let b: Box<&i64> = box_new(&x)\n}\n",
            "含引用/裸指针/函数指针/切片/令牌",
        ),
        (
            "box_ptr_elem.man",
            "fn f() {\n    let x = 1i64\n    let p = &x as *const i64\n    let b: Box<*const i64> = box_new(p)\n}\n",
            "含引用/裸指针/函数指针/切片/令牌",
        ),
        (
            "box_fn_elem.man",
            "fn g(x: i64) i64 {\n    return x\n}\nfn f() {\n    let fp: fn(i64) -> i64 = g\n    let b: Box<fn(i64) -> i64> = box_new(fp)\n}\n",
            "含引用/裸指针/函数指针/切片/令牌",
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
            "box_field_no_autoderef.man",
            "struct P {\n    a: i64\n}\nfn f() {\n    let p: Box<P> = box_new(P(1i64))\n    let x = p.a\n}\n",
            "E-TYPE-MISMATCH",
            "这个类型没有字段",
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
