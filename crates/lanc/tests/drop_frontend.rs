//! GL-04a 前端切片：`drop(v)` + move 后使用/重复 drop。
//!
//! 这不是完整 D68；只验证当前显式切片：
//! - `drop(String/Vec)` 接受；
//! - drop 后使用 → E-USE-AFTER-MOVE；
//! - 重复 drop → E-DOUBLE-DROP；
//! - Copy 类型 → E-DROP-COPY；
//! - 临时/非局部 → E-DROP-REF。

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-drop-frontend-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text.trim_start()).expect("写源码");
    p
}

fn check(text: &str) -> (bool, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let p = source(&format!("case-{n}.man"), text);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .stdout(Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn drop_string_is_accepted() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    drop(s)
    return 0i64
}
"#,
    );
    assert!(ok, "{err}");
}

#[test]
fn use_after_drop_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    drop(s)
    let n = string_len(s)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-USE-AFTER-MOVE"), "{err}");
}

#[test]
fn double_drop_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    drop(s)
    drop(s)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-DOUBLE-DROP"), "{err}");
}

#[test]
fn drop_copy_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let x = 1i64
    drop(x)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-DROP-COPY"), "{err}");
}

/// B11-R2（GL-04a）：临时自有值 `drop(string_from("hi"))` 允许（Rust 允；R46/B10-R6 前 E-DROP-REF 保守）。
#[test]
fn drop_temporary_is_allowed_b11r2() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    drop(string_from("hi"))
    return 0i64
}
"#,
    );
    assert!(ok, "临时 String 应可 drop：{err}");
}

#[test]
fn string_free_then_use_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    unsafe { string_free(s) }
    let n = string_len(s)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-USE-AFTER-MOVE"), "{err}");
}

#[test]
fn assignment_moves_owned_value() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    let t = s
    let n = string_len(s)
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-USE-AFTER-MOVE"), "{err}");
}

#[test]
fn move_then_use_new_local_is_accepted() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    let s = string_from("hi")
    let t = s
    let n = string_len(t)
    return 0i64
}
"#,
    );
    assert!(ok, "{err}");
}
#[test]
fn function_call_moves_owned_argument() {
    let (ok, err) = check(
        r#"
#[panic_handler]
fn p() ! {
    loop { }
}

fn consume(s: String) i64 {
    return 0i64
}

fn main() i64 {
    let s = string_from("hi")
    let r = consume(s)
    let n = string_len(s)
    return r
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-USE-AFTER-MOVE"), "{err}");
}

// ---------------------------------------------------------------- B10-R6（GL-04a Drop 全语义）：`drop(p.s)` 自有聚合字段按值析构
/// B10-R6（P46/B10 第六轮；**GL-04a Drop 全语义——字段级显式析构**；core-first，非 FP-only）：
/// `drop(p.s)`（自有 Struct/Tuple 字段；含嵌套 `o.p.s`、Vec/枚举字段）——R7 起 E-DROP-REF「必须是直接局部变量
///（v1 不支持临时/字段）」；B10-R6 接受：lowering 已支持字段 place（`mark_place_moved` + `Drop{place}`；作用域末
/// 仅析构剩余字段，R14/R25 部分移动机制）；仍拒经引用字段（`drop(r.s)`；Rust E0507）；2027-01-01 起自有数组元素字段
/// 经引用/Box 字段（`drop(r.s)`；Rust E0507）、Copy 字段（E-DROP-COPY）。
/// - **允（Rust 允；运行值断言）**：D1 `drop(p.s); p.k` → 1；E8 嵌套 `drop(o.p.s); o.z` → 2；E9 条件
///   `if c { drop(p.s) } return p.k` → 7；Vec 字段 `drop(v.v); v.k` → 7。
/// - **拒（Rust 拒/既有规则）**：D2 `drop(p.s); drop(p)`（Rust E0382 部分移出；Man E-USE-AFTER-MOVE）；
///   D3 `drop(p.s); string_len(p.s)`（E-USE-AFTER-MOVE）；E1 重复 drop 字段（E-DOUBLE-DROP）；
///   E2/E3 借字段/借整根后 drop 字段（E-BORROW-CONFLICT）；E4 Copy 字段（E-DROP-COPY）；
///   E5 `drop(r.s)`（经 &mut；E-DROP-REF）；**E6 `drop(a[0].s)`：2027-01-01 起允许**（转正）；**E7 临时字段：B11-R2 起允许**（Rust 允）。
/// - 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn drop_owned_field_moves_out_b10r6() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n";
    let run_exit = |name: &str, src: &str| -> i32 {
        let p = source(&format!("b10r6-{name}.man"), &format!("{hdr}{src}"));
        let out = Command::new(lanc())
            .args(["--run", p.to_str().expect("utf8")])
            .output()
            .expect("跑 lanc --run");
        assert!(
            out.stderr.is_empty(),
            "[{name}] --run 有 stderr：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.status.code().unwrap_or(-1)
    };
    let rej = |name: &str, src: &str, needle: &str| {
        let (ok, err) = check(&format!("{hdr}{src}"));
        assert!(!ok, "[{name}] 应被拒绝：{err}");
        assert!(err.contains(needle), "[{name}] 应含 {needle}：{err}");
    };
    let st = "struct P {\n    s: String,\n    k: i64\n}\nstruct O {\n    p: P,\n    z: String\n}\nstruct V {\n    v: Vec<i64>,\n    k: i64\n}\n";
    // 允 + 运行值（Rust 允）
    assert_eq!(
        run_exit(
            "d1",
            &format!("{st}fn main() i64 {{\n    let p: P = P(string_from(\"ab\"), 1i64)\n    drop(p.s)\n    return p.k\n}}\n")
        ),
        1,
        "D1：drop(p.s) 后 p.k 仍可读（返回 1）"
    );
    assert_eq!(
        run_exit(
            "e8",
            &format!("{st}fn main() i64 {{\n    let o: O = O(P(string_from(\"ab\"), 1i64), string_from(\"cd\"))\n    drop(o.p.s)\n    let n: usize = string_len(o.z)\n    return n as i64\n}}\n")
        ),
        2,
        "E8：嵌套 drop(o.p.s) 后 o.z 仍可用（返回 2）"
    );
    assert_eq!(
        run_exit(
            "e9",
            &format!("{st}fn main() i64 {{\n    let c: bool = true\n    let p: P = P(string_from(\"ab\"), 7i64)\n    if c {{ drop(p.s) }}\n    return p.k\n}}\n")
        ),
        7,
        "E9：条件 drop(p.s) 后 p.k 仍可读（返回 7）"
    );
    assert_eq!(
        run_exit(
            "vecfield",
            &format!("{st}fn main() i64 {{\n    let mut v: V = V(vec_new(), 7i64)\n    vec_push(v.v, 1i64)\n    drop(v.v)\n    return v.k\n}}\n")
        ),
        7,
        "Vec 字段 drop(v.v) 后 v.k 仍可读（返回 7）"
    );
    // 拒（Rust 拒 / 既有规则）
    rej(
        "d2_drop_field_then_whole",
        &format!("{st}fn main() i64 {{\n    let p: P = P(string_from(\"ab\"), 1i64)\n    drop(p.s)\n    drop(p)\n    return 0i64\n}}\n"),
        "E-USE-AFTER-MOVE",
    );
    rej(
        "d3_use_after_field_drop",
        &format!("{st}fn main() i64 {{\n    let p: P = P(string_from(\"ab\"), 1i64)\n    drop(p.s)\n    let n: usize = string_len(p.s)\n    return n as i64\n}}\n"),
        "E-USE-AFTER-MOVE",
    );
    rej(
        "e1_double_drop_field",
        &format!("{st}fn main() i64 {{\n    let p: P = P(string_from(\"ab\"), 1i64)\n    drop(p.s)\n    drop(p.s)\n    return 0i64\n}}\n"),
        "E-DOUBLE-DROP",
    );
    rej(
        "e2_borrow_field_then_drop",
        &format!("{st}fn main() i64 {{\n    let p: P = P(string_from(\"ab\"), 1i64)\n    let g: &String = &p.s\n    drop(p.s)\n    let n: usize = string_len(*g)\n    return n as i64\n}}\n"),
        "E-BORROW-CONFLICT",
    );
    rej(
        "e3_borrow_whole_then_drop",
        &format!("{st}fn main() i64 {{\n    let p: P = P(string_from(\"ab\"), 1i64)\n    let g: &P = &p\n    drop(p.s)\n    let n: i64 = g.k\n    return n\n}}\n"),
        "E-BORROW-CONFLICT",
    );
    rej(
        "e4_drop_copy_field",
        &format!("{st}fn main() i64 {{\n    let p: P = P(string_from(\"ab\"), 1i64)\n    drop(p.k)\n    return 0i64\n}}\n"),
        "E-DROP-COPY",
    );
    rej(
        "e5_via_mut_ref",
        &format!("{st}fn main() i64 {{\n    let mut p: P = P(string_from(\"ab\"), 1i64)\n    let r: &mut P = &mut p\n    drop(r.s)\n    return 0i64\n}}\n"),
        "E-DROP-REF",
    );
    // 2027-01-01 GL-04a：`drop(a[0].s)` 自有数组元素字段已允许（原 E6 负例转正；见 `drop_array_elements_b13r14`）。
    assert_eq!(
        run_exit(
            "e6_index_field",
            &format!("{st}fn main() i64 {{\n    let a: [P; 2] = [P(string_from(\"a\"), 1i64), P(string_from(\"b\"), 2i64)]\n    drop(a[0].s)\n    if a[0].k != 1i64 || string_len(a[1].s) != 1usize {{ return 1i64 }}\n    return 0i64\n}}\n")
        ),
        0,
        "E6：drop(a[0].s) 自有数组元素字段（2027-01-01 起允许）"
    );
    // B11-R2（GL-04a）：临时字段现允许（Rust 允；B10-R6 时保守拒）→ 运行值 0。
    assert_eq!(
        run_exit(
            "e7_temp_field",
            &format!(
                "{st}fn main() i64 {{\n    drop(P(string_from(\"a\"), 1i64).s)\n    return 0i64\n}}\n"
            )
        ),
        0,
        "E7：drop(P(..).s) 临时字段应允并运行"
    );
}

// ---------------------------------------------------------------- B11-R2（GL-04a 收窄）：临时自有聚合值/字段可 drop（`drop(P(..).s)`、`drop(P(..))`、`drop(string_from(..))`）
/// B11-R2（P70/B11 第二轮；**GL-04a Drop 全语义收窄（FP 收窄；非新 IR/P0 族）**）：
/// B10-R6（R46）只允许直接局部/自有聚合字段；**临时聚合值/字段**（`drop(P(..).s)`、`drop(O(..).p.s)`、
/// `drop(P(..))`、`drop(string_from(..))`）保守拒（E-DROP-REF；Rust 允）。R70：`l-hir/src/check.rs`
/// `is_drop_place` 允许临时自有聚合（Call/Tuple/ArrayLit/Repeat/Variant）及其字段（lowering 已
/// `lower_place` 物化临时 + `Drop{temp}`；作用域末只析构剩余字段）。
/// - **允 + 运行值**：T1 `drop(P(..).s)`→1；T2 `drop(O(..).p.s)`→2；T3 `drop(P(..))`→3；`drop(string_from(..))`→0。
/// - **仍拒（Rust E0507 等）**：`drop(r.s)`（经 &mut；E-DROP-REF）；**`drop(a[0].s)`：2027-01-01 起自有数组字面量下标元素字段允许**（见 `drop_array_elements_b13r14`）；
///   `drop(p.b.s)` 经 Box 字段：**B11-R3 起允许**（Rust 允）；`drop(p.s); drop(p)`（E-USE-AFTER-MOVE）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B11 非 B10/B9；不预判 v57。
#[test]
fn drop_temporary_owned_values_b11r2() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n";
    let run_exit = |name: &str, src: &str| -> i32 {
        let p = source(&format!("b11r2-{name}.man"), &format!("{hdr}{src}"));
        let out = Command::new(lanc())
            .args(["--run", p.to_str().expect("utf8")])
            .output()
            .expect("跑 lanc --run");
        assert!(
            out.stderr.is_empty(),
            "[{name}] --run 有 stderr：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.status.code().unwrap_or(-1)
    };
    let rej = |name: &str, src: &str, needle: &str| {
        let (ok, err) = check(&format!("{hdr}{src}"));
        assert!(!ok, "[{name}] 应被拒绝：{err}");
        assert!(err.contains(needle), "[{name}] 应含 {needle}：{err}");
    };
    let st = "struct P {\n    s: String,\n    k: i64\n}\nstruct O {\n    p: P,\n    z: String\n}\n";
    assert_eq!(run_exit("t1", &format!("{st}fn main() i64 {{\n    drop(P(string_from(\"ab\"), 1i64).s)\n    return 1i64\n}}\n")), 1, "T1：drop(P(..).s) 临时字段");
    assert_eq!(run_exit("t2", &format!("{st}fn main() i64 {{\n    drop(O(P(string_from(\"ab\"), 1i64), string_from(\"cd\")).p.s)\n    return 2i64\n}}\n")), 2, "T2：drop(O(..).p.s) 嵌套临时字段");
    assert_eq!(run_exit("t3", &format!("{st}fn main() i64 {{\n    drop(P(string_from(\"ab\"), 1i64))\n    return 3i64\n}}\n")), 3, "T3：drop(P(..)) 临时整体");
    assert_eq!(
        run_exit(
            "t4",
            "fn main() i64 {\n    drop(string_from(\"hi\"))\n    return 0i64\n}\n"
        ),
        0,
        "T4：drop(string_from(..)) 临时 String"
    );
    // 2027-01-01 GL-04a：自有数组元素字段 `drop(a[0].s)` 已允许（见 `drop_array_elements_b13r14`）；仍拒经 &mut 字段。
    assert_eq!(
        run_exit("idx_field", &format!("{st}fn main() i64 {{\n    let a: [P; 1] = [P(string_from(\"a\"), 1i64)]\n    drop(a[0].s)\n    if a[0].k != 1i64 {{ return 1i64 }}\n    return 0i64\n}}\n")),
        0,
        "idx_field：drop(a[0].s) 自有数组元素字段（2027-01-01 起允许）"
    );
    rej("ref_field", &format!("{st}fn main() i64 {{\n    let mut p: P = P(string_from(\"a\"), 1i64)\n    let r: &mut P = &mut p\n    drop(r.s)\n    return 0i64\n}}\n"), "E-DROP-REF");
    // B11-R3（R71）起经 Box 字段 `drop(p.b.s)` 允许（Rust 允；见 drop_box_field_b11r3）。
    assert_eq!(run_exit("box_field", &format!("{st}struct B {{\n    b: Box<P>,\n    k: i64\n}}\nfn main() i64 {{\n    let p: B = B(box_new(P(string_from(\"a\"), 1i64)), 2i64)\n    drop(p.b.s)\n    return p.k\n}}\n")), 2, "B11-R3：drop(p.b.s) 经 Box 字段应允（p.k=2）");
    // 部分移动后整根仍拒（E-USE-AFTER-MOVE）
    rej("partial_then_whole", &format!("{st}fn main() i64 {{\n    let p: P = P(string_from(\"a\"), 1i64)\n    drop(p.s)\n    drop(p)\n    return 0i64\n}}\n"), "E-USE-AFTER-MOVE");
}

// ---------------------------------------------------------------- B11-R3（GL-04a 收窄）：经 Box 字段可 `drop`（`drop(p.b.s)` / `drop(b.s)` / 临时 Box 字段 / 嵌套）
/// B11-R3（P71/B11 第三轮；**GL-04a 收窄（FP 收窄；非新 IR/P0 族）**）：
/// B10-R6（R46）/B11-R2（R70）只允许自有聚合字段与临时聚合；**经 Box 字段**（`drop(p.b.s)`、`drop(b.s)`、
/// `drop(box_new(P(..)).s)`、`drop(o.p.b.s)`）保守拒 E-DROP-REF（Rust 允；Box 解引用可移出字段）。
/// R71：`l-hir/src/check.rs::is_drop_place` 的 Field 基允许 `Box(inner)`（inner 为 Struct/Tuple）且 base 为合法
/// drop place（直接/自有字段/临时 Box）→ 允许；lowering 的 Box 字段移出/部分移动已支持。
/// - **允 + 运行值**：Q5 `drop(p.b.s); p.k`→2；S1 `drop(b.s); b.k`→3；S2 `drop(box_new(P(..)).s)`→4；
///   S3 `drop(p.b.s); p.b.k + p.k`→5；S6 `drop(o.p.b.s); o.p.k + o.p.b.k`→5。
/// - **仍拒**：S4 `drop(p.b.s); drop(p.b)` / S5 `drop(p.b.s); drop(p)` → E-USE-AFTER-MOVE（Rust E0382 同）；
///   `drop(*b)`（Box 解引用移动；Rust 允）→ E-DROP-REF（保守→后续）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B11 非 B10/B9；不预判 v57。
#[test]
fn drop_box_field_b11r3() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n";
    let run_exit = |name: &str, src: &str| -> i32 {
        let p = source(&format!("b11r3-{name}.man"), &format!("{hdr}{src}"));
        let out = Command::new(lanc())
            .args(["--run", p.to_str().expect("utf8")])
            .output()
            .expect("跑 lanc --run");
        assert!(
            out.stderr.is_empty(),
            "[{name}] --run 有 stderr：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.status.code().unwrap_or(-1)
    };
    let rej = |name: &str, src: &str, needle: &str| {
        let (ok, err) = check(&format!("{hdr}{src}"));
        assert!(!ok, "[{name}] 应被拒绝：{err}");
        assert!(err.contains(needle), "[{name}] 应含 {needle}：{err}");
    };
    let st =
        "struct P {\n    s: String,\n    k: i64\n}\nstruct B {\n    b: Box<P>,\n    k: i64\n}\n";
    assert_eq!(run_exit("q5", &format!("{st}fn main() i64 {{\n    let p: B = B(box_new(P(string_from(\"ab\"), 3i64)), 2i64)\n    drop(p.b.s)\n    return p.k\n}}\n")), 2, "Q5 drop(p.b.s)");
    assert_eq!(run_exit("s1", &format!("{st}fn main() i64 {{\n    let b: Box<P> = box_new(P(string_from(\"ab\"), 3i64))\n    drop(b.s)\n    return b.k\n}}\n")), 3, "S1 drop(b.s)");
    assert_eq!(run_exit("s2", &format!("{st}fn main() i64 {{\n    drop(box_new(P(string_from(\"ab\"), 4i64)).s)\n    return 4i64\n}}\n")), 4, "S2 临时 Box 字段");
    assert_eq!(run_exit("s3", &format!("{st}fn main() i64 {{\n    let p: B = B(box_new(P(string_from(\"ab\"), 3i64)), 2i64)\n    drop(p.b.s)\n    return p.b.k + p.k\n}}\n")), 5, "S3 兄弟字段读");
    assert_eq!(run_exit("s6", &format!("struct Z {{\n    p: B,\n    z: String\n}}\n{st}fn main() i64 {{\n    let o: Z = Z(B(box_new(P(string_from(\"ab\"), 3i64)), 2i64), string_from(\"cd\"))\n    drop(o.p.b.s)\n    return o.p.k + o.p.b.k\n}}\n")), 5, "S6 嵌套 Box 字段");
    rej("s4_drop_box_then_box", &format!("{st}fn main() i64 {{\n    let p: B = B(box_new(P(string_from(\"ab\"), 3i64)), 2i64)\n    drop(p.b.s)\n    drop(p.b)\n    return 0i64\n}}\n"), "E-USE-AFTER-MOVE");
    rej("s5_drop_box_then_whole", &format!("{st}fn main() i64 {{\n    let p: B = B(box_new(P(string_from(\"ab\"), 3i64)), 2i64)\n    drop(p.b.s)\n    drop(p)\n    return 0i64\n}}\n"), "E-USE-AFTER-MOVE");
    // B11-R4（R72）起 `drop(*b)`（Box 解引用移动；Rust 允）允许（见 drop_box_deref_b11r4）；经 `&Box` 解引用仍拒。
    assert_eq!(run_exit("box_deref", "struct Q {\n    s: String,\n    n: i64\n}\nfn main() i64 {\n    let b: Box<Q> = box_new(Q(string_from(\"aa\"), 1i64))\n    drop(*b)\n    return 0i64\n}\n"), 0, "B11-R4：drop(*b) 应允");
}

// ---------------------------------------------------------------- B11-R4（GL-04a 收窄）：Box 解引用移动 `drop(*b)`（`drop(*p.b)` / 临时 Box）→ 允（等价 drop(b)；Rust 允）
/// B11-R4（P72/B11 第四轮；**GL-04a 收窄（FP 收窄；非新 IR/P0 族）**）：
/// R46–B11-R3 起 `drop(*b)`（`b: Box<T>`；Rust DerefMove 允）保守拒 E-DROP-REF。
/// R72：① `l-hir/src/check.rs::is_drop_place` 允许 `Unary Deref` 且被解引用表达式类型为 `Box(_)` 且是合法 drop place；
/// ② `l-mir/src/lower.rs` Drop 降级把 `*Box` 归约到 **Box 本身**（`drop(*b)` ≡ `drop(b)`：释放 Box 分配 + 析构内部值 +
/// 标记 Box 已移动；直接 `lower_place(*b)` 只会得 `b.*` → 只析构内部值而不释放 Box → 泄漏/重复析构）。
/// - **允 + 运行值**：D1 `drop(*b)` local → 1；D2 `drop(*p.b); p.k` → 2；D3 `drop(*box_new(Q(..)))` → 4；Q2（b11r3）→0。
/// - **仍拒（Rust E0507）**：D4 `drop(*r)`（r: &mut Q）→ E-DROP-REF；D5 `drop(*rb)`（rb: &Box<Q>）→ E-DROP-REF；
///   D6 `drop(*b); b.n` → E-USE-AFTER-MOVE（Rust E0382 同）。
///
/// 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 保持 OPEN；B11 非 B10/B9；不预判 v57。
#[test]
fn drop_box_deref_b11r4() {
    let hdr = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n";
    let run_exit = |name: &str, src: &str| -> i32 {
        let p = source(&format!("b11r4-{name}.man"), &format!("{hdr}{src}"));
        let out = Command::new(lanc())
            .args(["--run", p.to_str().expect("utf8")])
            .output()
            .expect("跑 lanc --run");
        assert!(
            out.stderr.is_empty(),
            "[{name}] --run 有 stderr：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.status.code().unwrap_or(-1)
    };
    let rej = |name: &str, src: &str, needle: &str| {
        let (ok, err) = check(&format!("{hdr}{src}"));
        assert!(!ok, "[{name}] 应被拒绝：{err}");
        assert!(err.contains(needle), "[{name}] 应含 {needle}：{err}");
    };
    let st =
        "struct Q {\n    s: String,\n    n: i64\n}\nstruct P {\n    b: Box<Q>,\n    k: i64\n}\n";
    assert_eq!(run_exit("d1", &format!("{st}fn main() i64 {{\n    let b: Box<Q> = box_new(Q(string_from(\"aa\"), 3i64))\n    drop(*b)\n    return 1i64\n}}\n")), 1, "D1 drop(*b) local");
    assert_eq!(run_exit("d2", &format!("{st}fn main() i64 {{\n    let p: P = P(box_new(Q(string_from(\"aa\"), 3i64)), 2i64)\n    drop(*p.b)\n    return p.k\n}}\n")), 2, "D2 drop(*p.b)");
    assert_eq!(run_exit("d3", &format!("{st}fn main() i64 {{\n    drop(*box_new(Q(string_from(\"aa\"), 3i64)))\n    return 4i64\n}}\n")), 4, "D3 临时 Box 解引用");
    rej("d4_mut_ref", &format!("{st}fn main() i64 {{\n    let mut q: Q = Q(string_from(\"aa\"), 1i64)\n    let r: &mut Q = &mut q\n    drop(*r)\n    return 0i64\n}}\n"), "E-DROP-REF");
    rej("d5_shared_box_ref", &format!("{st}fn main() i64 {{\n    let b: Box<Q> = box_new(Q(string_from(\"aa\"), 3i64))\n    let rb: &Box<Q> = &b\n    drop(*rb)\n    return 0i64\n}}\n"), "E-DROP-REF");
    rej("d6_use_after_drop", &format!("{st}fn main() i64 {{\n    let b: Box<Q> = box_new(Q(string_from(\"aa\"), 3i64))\n    drop(*b)\n    return b.n\n}}\n"), "E-USE-AFTER-MOVE");
}

/// 2027-01-01 GL-04a：**自有数组元素 drop**（仅整数/带后缀字面量下标）——`drop(a[0])`/`drop(a[1usize])`/
/// 嵌套 `drop(a[0][1])`/字段 `drop(a[0].s)`/Box 字段内数组 `drop(b.a[0])`；元素级 moved 跟踪（再用 →
/// `E-USE-AFTER-MOVE`、重复 → `E-DOUBLE-DROP`）；剩余元素与作用域末析构正确、`drop(a[1]); a[1] = new` 后
/// 重初始化可再析构（`--run` exit 0）。负例：动态下标/`const` 名下标（整数组保守 move）、切片、临时聚合
/// 数组元素、指针解引用 → `E-DROP-REF`；Copy 元素仍 `E-DROP-COPY`。
#[test]
fn drop_array_elements_b13r14() {
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let run_exit = |name: &str, src: &str| -> i32 {
        let p = source(&format!("b13r14-{name}.man"), &format!("{hdr}{src}"));
        let out = Command::new(lanc())
            .args(["--run", p.to_str().expect("utf8")])
            .output()
            .expect("跑 lanc --run");
        assert!(
            out.stderr.is_empty(),
            "[{name}] --run 有 stderr：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.status.code().unwrap_or(-1)
    };
    let rej = |name: &str, src: &str, needle: &str| {
        let (ok, err) = check(&format!("{hdr}{src}"));
        assert!(!ok, "[{name}] 应被拒绝：{err}");
        assert!(err.contains(needle), "[{name}] 应含 {needle}：{err}");
    };
    let st = "struct H {\n    s: String,\n    n: i64\n}\n";
    // a1：`drop(a[0])`；剩余 a[1] 正常可读
    assert_eq!(
        run_exit("a1", &format!("{st}fn main() i64 {{\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    drop(a[0])\n    if string_len(a[1]) != 1usize {{ return 1i64 }}\n    return 0i64\n}}\n")),
        0, "a1 drop(a[0])"
    );
    // a2：`drop(a[1])` 后 `a[1] = new` 重初始化，作用域末再析构
    assert_eq!(
        run_exit("a2", &format!("{st}fn main() i64 {{\n    let mut a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    drop(a[1])\n    a[1] = string_from(\"cc\")\n    if string_len(a[1]) != 2usize {{ return 1i64 }}\n    if string_len(a[0]) != 1usize {{ return 2i64 }}\n    return 0i64\n}}\n")),
        0, "a2 drop + 重初始化"
    );
    // a3：嵌套数组 `drop(a[0][1])`；a[0][0]/a[1][1] 仍可读
    assert_eq!(
        run_exit("a3", &format!("{st}fn main() i64 {{\n    let a: [[String; 2]; 2] = [[string_from(\"a\"), string_from(\"b\")], [string_from(\"c\"), string_from(\"d\")]]\n    drop(a[0][1])\n    if string_len(a[0][0]) != 1usize || string_len(a[1][1]) != 1usize {{ return 1i64 }}\n    return 0i64\n}}\n")),
        0, "a3 嵌套数组元素"
    );
    // a4：数组元素字段 `drop(a[0].s)`；a[0].n / a[1].s 仍可读
    assert_eq!(
        run_exit("a4", &format!("{st}fn main() i64 {{\n    let a: [H; 2] = [H(string_from(\"a\"), 1i64), H(string_from(\"b\"), 2i64)]\n    drop(a[0].s)\n    if a[0].n != 1i64 || string_len(a[1].s) != 1usize {{ return 1i64 }}\n    return 0i64\n}}\n")),
        0, "a4 drop(a[0].s)"
    );
    // a5：Box 字段内数组元素 `drop(b.a[0])`
    assert_eq!(
        run_exit("a5", "struct W {\n    a: [String; 2],\n    n: i64\n}\nfn main() i64 {\n    let b: Box<W> = box_new(W([string_from(\"a\"), string_from(\"b\")], 3i64))\n    drop(b.a[0])\n    if b.n != 3i64 || string_len(b.a[1]) != 1usize { return 1i64 }\n    return 0i64\n}\n"),
        0, "a5 Box 字段数组元素"
    );
    // a6：带后缀字面量下标 `drop(a[1usize])`
    assert_eq!(
        run_exit("a6", &format!("{st}fn main() i64 {{\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    drop(a[1usize])\n    if string_len(a[0]) != 1usize {{ return 1i64 }}\n    return 0i64\n}}\n")),
        0, "a6 后缀字面量下标"
    );
    // 负例：元素再用/重复 drop
    rej(
        "a_use",
        &format!("{st}fn main() i64 {{\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    drop(a[0])\n    let n = string_len(a[0])\n    return 0i64\n}}\n"),
        "E-USE-AFTER-MOVE",
    );
    rej(
        "a_dup",
        &format!("{st}fn main() i64 {{\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    drop(a[0])\n    drop(a[0])\n    return 0i64\n}}\n"),
        "E-DOUBLE-DROP",
    );
    // 动态下标 / const 名下标（整数组保守 move）/ 临时聚合数组元素 / 切片 / 指针解引用 → E-DROP-REF
    rej(
        "a_dyn",
        &format!("{st}fn main() i64 {{\n    let i: usize = 1usize\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    drop(a[i])\n    return 0i64\n}}\n"),
        "E-DROP-REF",
    );
    rej(
        "a_const_name",
        &format!("const I: usize = 1\n{st}fn main() i64 {{\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    drop(a[I])\n    return 0i64\n}}\n"),
        "E-DROP-REF",
    );
    rej(
        "a_temp",
        &format!("struct S {{ a: [String; 2] }}\n{st}fn mk() S {{ return S([string_from(\"a\"), string_from(\"b\")]) }}\nfn main() i64 {{\n    drop(mk().a[0])\n    return 0i64\n}}\n"),
        "E-DROP-REF",
    );
    rej(
        "a_slice",
        &format!("{st}fn main() i64 {{\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    let s: &[String] = &a\n    drop(s[0])\n    return 0i64\n}}\n"),
        "E-DROP-REF",
    );
    rej(
        "a_ptr",
        &format!("{st}fn main() i64 {{\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    let p: *const [String; 2] = (&a) as *const [String; 2]\n    drop((*p)[0])\n    return 0i64\n}}\n"),
        "E-DROP-REF",
    );
    // Copy/纯数据元素仍 E-DROP-COPY
    rej(
        "a_copy",
        "fn main() i64 {\n    let a: [i64; 2] = [1i64, 2i64]\n    drop(a[0])\n    return 0i64\n}\n",
        "E-DROP-COPY",
    );
}

/// 2027-01-02 GL-04a：用户 `Drop` trait（D68-R8）——`impl Drop for S/E/W<T>` 在作用域末/显式 drop/
/// Vec 元素析构时调用 `drop(&mut self)`（先用户析构再字段析构）；泛型 move（`id<T>` 传 Drop 值）、
/// 元组解构 pattern binding 的 Drop 绑定、Vec 元素析构均运行；负例：直接调用 `Drop::drop`、
/// `&dyn Drop`、非结构体/枚举的 Drop、错误接收者/额外方法、`#[no_alloc]` 持有自定义 Drop 类型、
/// Drop 类型复制（非 Copy → E-USE-AFTER-MOVE）、`T: Copy` 约束拒绝 Drop 类型。
#[test]
fn drop_trait_raii_runs_and_rules() {
    let body = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct S { x: i64, s: String }
impl Drop for S {
    fn drop(&mut self) {
        print("S@{self.x}\n")
    }
}
struct W<T> { v: T, k: i64 }
impl<T> Drop for W<T> {
    fn drop(&mut self) {
        print("W@{self.k}\n")
    }
}
enum E { A(i64), B(String) }
impl Drop for E {
    fn drop(&mut self) {
        print("E@{7i64}\n")
    }
}
fn id<T>(x: T) T {
    return x
}
fn scope() {
    let a = S(1i64, string_from("aa"))
}
fn pattern() {
    let pair: (S, String) = (S(2i64, string_from("bb")), string_from("cc"))
    let (p, q) = pair
}
fn main() i64 {
    scope()
    let m: S = id::<S>(S(3i64, string_from("dd")))
    print("M@{0i64}\n")
    pattern()
    let w: W<String> = W::<String>(string_from("zz"), 8i64)
    let e: E = E::B(string_from("ee"))
    let explicit = S(4i64, string_from("ff"))
    drop(explicit)
    let mut v: Vec<S> = vec_new()
    vec_push(v, S(5i64, string_from("gg")))
    vec_push(v, S(6i64, string_from("hh")))
    print("END@{9i64}\n")
    return 0i64
}
"#;
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let p = source(&format!("drop-trait-{n}.man"), body);
    let home =
        std::env::temp_dir().join(format!("lanc-drop-trait-home-{}-{n}", std::process::id()));
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .output()
        .expect("跑 lanc");
    let so = String::from_utf8_lossy(&out.stdout).to_string();
    let se = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        out.status.success(),
        "Drop trait 正例应 exit 0：stdout={so} stderr={se}"
    );
    for tok in ["S1", "S2", "S3", "S4", "S5", "S6", "W8", "E7", "M0", "END9"] {
        assert!(
            so.contains(tok),
            "stdout 应含 `{tok}`（用户 drop 运行证据）：{so}"
        );
    }
    let pos = |t: &str| so.find(t).unwrap_or(!0);
    assert!(pos("S1") < pos("M0"), "scope 末 drop 应在 M0 前：{so}");
    assert!(
        pos("M0") < pos("S2"),
        "元组解构 pattern binding 的 Drop 绑定应在 pattern() 返回时析构：{so}"
    );
    assert!(
        pos("S4") < pos("END9"),
        "显式 drop(explicit) 应立即调用用户 drop：{so}"
    );
    assert!(
        pos("END9") < pos("S3"),
        "main 作用域末逆初始化序：m 的 drop 在 END9 后：{so}"
    );
    assert!(
        pos("END9") < pos("S5") && pos("S5") < pos("S6"),
        "Vec<S> 析构按元素序调用用户 Drop：{so}"
    );
    let _ = std::fs::remove_dir_all(&home);

    let neg = |name: &str, text: &str, code: &str, needle: &str| {
        let (ok, err) = check(text);
        assert!(!ok, "[{name}] 应被拒绝：{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 应含「{needle}」：{err}");
    };
    let st = "#[panic_handler]\nfn on_panic() ! { loop { } }\nstruct S { x: i64 }\n";
    let imp = "impl Drop for S { fn drop(&mut self) { } }\n";
    neg(
        "direct",
        &format!(
            "{st}{imp}fn main() i64 {{\n    let s = S(1i64)\n    s.drop()\n    return 0i64\n}}\n"
        ),
        "E-UNSUPPORTED",
        "不能直接调用",
    );
    neg(
        "dyn_drop",
        &format!(
            "{st}{imp}fn f(r: &dyn Drop) i64 {{ return 0i64 }}\nfn main() i64 {{ return 0i64 }}\n"
        ),
        "E-UNSUPPORTED",
        "dyn Drop",
    );
    neg(
        "not_aggregate",
        "#[panic_handler]\nfn on_panic() ! { loop { } }\nimpl Drop for i64 { fn drop(&mut self) { } }\nfn main() i64 { return 0i64 }\n",
        "E-UNSUPPORTED",
        "只能为用户定义",
    );
    neg(
        "wrong_receiver",
        &format!(
            "{st}impl Drop for S {{ fn drop(&self) {{ }} }}\nfn main() i64 {{ return 0i64 }}\n"
        ),
        "E-TYPE-MISMATCH",
        "接收者与 trait 不一致",
    );
    neg(
        "extra_trait_method",
        "#[panic_handler]\nfn on_panic() ! { loop { } }\ntrait Drop {\n    fn drop(&mut self)\n    fn other(&self)\n}\nstruct S { x: i64 }\nimpl Drop for S {\n    fn drop(&mut self) { }\n}\nfn main() i64 {\n    return 0i64\n}\n",
        "E-UNSUPPORTED",
        "只支持 `fn drop(&mut self)`",
    );
    neg(
        "no_alloc",
        &format!("{st}{imp}#[no_alloc]\nfn f() {{\n    let s = S(1i64)\n}}\nfn main() i64 {{ return 0i64 }}\n"),
        "E-UNSUPPORTED",
        "no_alloc",
    );
    neg(
        "copy_after_drop_impl",
        &format!("{st}{imp}fn main() i64 {{\n    let a = S(1i64)\n    let b = a\n    let c = a\n    return 0i64\n}}\n"),
        "E-USE-AFTER-MOVE",
        "已 move/drop",
    );
    neg(
        "copy_bound",
        &format!("{st}{imp}fn need<T: Copy>(x: T) i64 {{ return 0i64 }}\nfn main() i64 {{\n    let s = S(1i64)\n    return need::<S>(s)\n}}\n"),
        "E-TRAIT-BOUND",
        "不满足约束",
    );
}

/// 2027-01-02 GL-04a（D68-R10/panic=abort）：abort/trap 路径不执行作用域末 Drop（无 unwind 清理）——
/// 运行期越界触发 panic 后 panic handler 直接 exit(9)，值 S 的用户 Drop 不运行（stdout 只有 B2）。
#[test]
fn panic_abort_skips_scope_drop_cleanup() {
    let body = r#"
#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern "C" fn exit(code: i32)
struct S { x: i64 }
impl Drop for S {
    fn drop(&mut self) {
        print("D@{self.x}\n")
    }
}
fn main() i64 {
    let a = S(1i64)
    print("B@{2i64}\n")
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("aa"))
    let x: String = v[5usize]
    return 0i64
}
"#;
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let p = source(&format!("drop-abort-{n}.man"), body);
    let home =
        std::env::temp_dir().join(format!("lanc-drop-abort-home-{}-{n}", std::process::id()));
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .output()
        .expect("跑 lanc");
    let so = String::from_utf8_lossy(&out.stdout).to_string();
    let se = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(
        out.status.code(),
        Some(9),
        "panic handler 应 exit(9)：stdout={so} stderr={se}"
    );
    assert!(so.contains("B2"), "panic 前输出 B2：{so}");
    assert!(
        !so.contains("D1"),
        "abort 路径不应执行作用域末 Drop（无 unwind 清理）：{so}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 2027-01-02 GL-11i：字段级条件 `drop`/重赋值混合路径的运行时 drop 标志——
/// `if c { drop(p.a) } else { p.a = new }`：c=true 由显式 drop 析构旧值且作用域末不重复；
/// c=false 重赋值前析构旧值、作用域末析构新值；字段自身的用户 `Drop` 与 owned 字段 glue 都运行。
#[test]
fn drop_field_conditional_drop_and_assign_runs_user_drop() {
    let body = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct Inner { id: i64, s: String }
impl Drop for Inner {
    fn drop(&mut self) {
        print("I@{self.id}\n")
    }
}
struct P { a: Inner, b: Inner }
struct Small { id: i64 }
impl Drop for Small {
    fn drop(&mut self) {
        print("S@{self.id}\n")
    }
}
struct Q { a: Small, b: Small }
fn f(c: bool) {
    let mut p: P = P(Inner(1i64, string_from("aa")), Inner(2i64, string_from("bb")))
    if c {
        drop(p.a)
    } else {
        p.a = Inner(3i64, string_from("cc"))
    }
    let _ = p.b
}
fn g(c: bool) {
    let p: P = P(Inner(4i64, string_from("dd")), Inner(5i64, string_from("ee")))
    if c {
        let x: Inner = p.a
        let _ = x
    }
    let _ = p.b
}
fn h(c: bool) {
    let mut p: Q
    if c {
        p.a = Small(6i64)
    }
    if c {
        p.b = Small(7i64)
    } else {
        p.b = Small(8i64)
    }
}
fn h2(c: bool) {
    let mut p: P
    if c {
        p.a = Inner(6i64, string_from("ff"))
    }
    if c {
        p.b = Inner(7i64, string_from("gg"))
    } else {
        p.b = Inner(8i64, string_from("hh"))
    }
}
fn j() {
    let mut p: P
    p.a = Inner(9i64, string_from("ii"))
    p.b = Inner(10i64, string_from("jj"))
    let x: Inner = p.a
    let _ = x
}
fn k() {
    let mut p: P
    // 只初始化用户 Drop 结构的 owned 字段（标量字段仍未初始化）：
    // 不得把整体自标志置 true，因此作用域末不运行用户 Drop。
    p.a.s = string_from("kk")
}
fn k2() {
    let mut p: P
    p.a.id = 11i64
    p.a.s = string_from("ll")
}
fn f2(c: bool) {
    let mut p: P
    if c {
        p.a.id = 12i64
        p.a.s = string_from("mm")
    } else {
        p.a.id = 13i64
        p.a.s = string_from("nn")
    }
}
fn main() i64 {
    f(true)
    f(false)
    g(true)
    g(false)
    h(true)
    h(false)
    h2(true)
    h2(false)
    j()
    k()
    k2()
    f2(true)
    f2(false)
    return 0i64
}
"#;
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let p = source(&format!("drop-field-cond-{n}.man"), body);
    let home = std::env::temp_dir().join(format!(
        "lanc-drop-field-cond-home-{}-{n}",
        std::process::id()
    ));
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .output()
        .expect("跑 lanc");
    let so = String::from_utf8_lossy(&out.stdout).to_string();
    let se = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(
        out.status.code(),
        Some(0),
        "字段级条件 drop/重赋值应运行成功：stdout={so} stderr={se}"
    );
    assert_eq!(
        so.replace("\r\n", "\n"),
        "I1\nI2\nI1\nI2\nI3\nI4\nI5\nI5\nI4\nS7\nS6\nS8\nI7\nI6\nI8\nI9\nI10\nI11\nI12\nI13\n",
        "条件 drop/重赋值/条件 move/未初始化根条件字段初始化/整字段移出/部分初始化都应正确析构且不双析构：{so}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 2027-01-02 GL-11i：用户 `Drop` 类型禁止部分移出字段/元素（Rust E0509 语义）；
/// 整体移动仍允许。否则 `Drop::drop` 会看到已移走字段或被静默跳过。
#[test]
fn moving_field_out_of_drop_type_is_rejected() {
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let defs = r#"
struct Inner { id: i64, s: String }
impl Drop for Inner {
    fn drop(&mut self) {
        print("I@{self.id}\n")
    }
}
fn takes(s: String) {
    let _ = s
}
fn take_inner(i: Inner) {
    let _ = i
}
struct P { b: Box<Inner> }
"#;
    let cases = [
        (
            "let",
            "fn main() i64 {\n    let i: Inner = Inner(3i64, string_from(\"aa\"))\n    let s: String = i.s\n    let _ = s\n    return 0i64\n}\n",
        ),
        (
            "arg",
            "fn main() i64 {\n    let i: Inner = Inner(3i64, string_from(\"aa\"))\n    takes(i.s)\n    return 0i64\n}\n",
        ),
        (
            "drop_field",
            "fn main() i64 {\n    let i: Inner = Inner(3i64, string_from(\"aa\"))\n    drop(i.s)\n    return 0i64\n}\n",
        ),
        (
            "drop_box_field",
            "fn main() i64 {\n    let p: P = P(box_new(Inner(3i64, string_from(\"aa\"))))\n    drop(p.b.s)\n    return 0i64\n}\n",
        ),
    ];
    for (tag, body) in cases {
        let (ok, err) = check(&format!("{hdr}{defs}{body}"));
        assert!(!ok, "[{tag}] 从 Drop 类型移出字段应被拒绝：{err}");
        assert!(
            err.contains("E-UNSUPPORTED") && err.contains("不能从实现 `Drop` 的类型中移出字段"),
            "[{tag}] 应报 E-UNSUPPORTED + 移出 Drop 字段说明：{err}"
        );
    }
    let whole = format!(
        "{hdr}{defs}fn main() i64 {{\n    let i: Inner = Inner(3i64, string_from(\"aa\"))\n    take_inner(i)\n    return 0i64\n}}\n"
    );
    let (ok, err) = check(&whole);
    assert!(ok, "整体移动用户 Drop 值应仍允许：{err}");
}

/// 2027-01-02 GL-11i：用户 `Drop` 枚举的 owned 载荷也不能经模式绑定移出；
/// Copy 载荷读取仍允许。
#[test]
fn moving_owned_payload_out_of_drop_enum_is_rejected() {
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let defs = r#"
enum E { A(String), B }
impl Drop for E {
    fn drop(&mut self) {
        print("E@{1i64}\n")
    }
}
"#;
    let negative = format!(
        "{hdr}{defs}fn main() i64 {{\n    let e: E = E::A(string_from(\"aa\"))\n    match e {{ E::A(s) => {{ let _ = s }} E::B => {{}} }}\n    return 0i64\n}}\n"
    );
    let (ok, err) = check(&negative);
    assert!(!ok, "从 Drop 枚举移出 owned 载荷应被拒绝：{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("不能从实现 `Drop` 的枚举中移出 owned 载荷"),
        "应报 E-UNSUPPORTED + Drop 枚举载荷说明：{err}"
    );
    let copy_defs = r#"
enum E2 { A(i64), B }
impl Drop for E2 {
    fn drop(&mut self) {
        print("E2@{1i64}\n")
    }
}
"#;
    let positive = format!(
        "{hdr}{copy_defs}fn main() i64 {{\n    let e: E2 = E2::A(4i64)\n    match e {{ E2::A(n) => {{ let _ = n }} E2::B => {{}} }}\n    return 0i64\n}}\n"
    );
    let (ok, err) = check(&positive);
    assert!(ok, "读取 Drop 枚举的 Copy 载荷应仍允许：{err}");
}
