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

#[test]
fn drop_temporary_is_rejected() {
    let (ok, err) = check(
        r#"
fn main() i64 {
    drop(string_from("hi"))
    return 0i64
}
"#,
    );
    assert!(!ok);
    assert!(err.contains("E-DROP-REF"), "{err}");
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
/// 仅析构剩余字段，R14/R25 部分移动机制）；仍拒临时（`drop(P(..).s)`）、下标（`drop(a[0].s)`；Rust E0508）、
/// 经引用/Box 字段（`drop(r.s)`；Rust E0507）、Copy 字段（E-DROP-COPY）。
/// - **允（Rust 允；运行值断言）**：D1 `drop(p.s); p.k` → 1；E8 嵌套 `drop(o.p.s); o.z` → 2；E9 条件
///   `if c { drop(p.s) } return p.k` → 7；Vec 字段 `drop(v.v); v.k` → 7。
/// - **拒（Rust 拒/既有规则）**：D2 `drop(p.s); drop(p)`（Rust E0382 部分移出；Man E-USE-AFTER-MOVE）；
///   D3 `drop(p.s); string_len(p.s)`（E-USE-AFTER-MOVE）；E1 重复 drop 字段（E-DOUBLE-DROP）；
///   E2/E3 借字段/借整根后 drop 字段（E-BORROW-CONFLICT）；E4 Copy 字段（E-DROP-COPY）；
///   E5 `drop(r.s)`（经 &mut；E-DROP-REF）；E6 `drop(a[0].s)`（E-DROP-REF）；E7 临时字段（E-DROP-REF，保守）。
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
    rej(
        "e6_index_field",
        &format!("{st}fn main() i64 {{\n    let a: [P; 2] = [P(string_from(\"a\"), 1i64), P(string_from(\"b\"), 2i64)]\n    drop(a[0].s)\n    return 0i64\n}}\n"),
        "E-DROP-REF",
    );
    rej(
        "e7_temp_field",
        &format!(
            "{st}fn main() i64 {{\n    drop(P(string_from(\"a\"), 1i64).s)\n    return 0i64\n}}\n"
        ),
        "E-DROP-REF",
    );
}
