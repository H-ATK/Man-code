//! GL-11b 主线 R23（2026-12-19）：NLL（non-lexical lifetimes）第一刀。
//!
//! R23 前：借用活到被借用者/持有者的 `StorageDead`／作用域结束（词法借用）。R23 起：借用活到
//! **持有者（引用变量）的最后一次使用**——MIR 上做后向活跃性数据流（`live_in/live_out/live_after`），
//! 持有者不再活跃（或被重新赋值）即释放借用事实；`tmp` 临时持有者仍按语句作用域释放。
//!
//! 验证：① 最后一次使用之后可以写/移动/重新借用被借用值（共享/可变/切片/Vec 切片/`&str` 视图/
//! 循环内局部借用/引用重绑定）；② 持有者仍活跃（或在同一条写语句里还要读）时的冲突照旧报
//! `E-BORROW-CONFLICT`（共享/可变/切片/循环/`&str`/`x = *r`/字段借用/交叠借用）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-nll-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-nll-home-{tag}"));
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

/// 正向：借用最后一次使用之后即可写/重新借用；运行期结果也正确。
const NLL_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

enum Color {
    Red,
    Green
}

fn main() i64 {
    // 1. 共享借用：最后一次读之后写
    let mut x = 10i64
    let r = &x
    let a = *r
    x = a + 1i64
    if x != 11i64 { return 1i64 }

    // 2. 可变借用：最后一次写之后直接写被借用变量
    let mut y = 1i64
    let rm = &mut y
    *rm = 5i64
    y = y + 1i64
    if y != 6i64 { return 2i64 }

    // 3. 顺序借用：共享 → 可变 → 共享
    let mut z = 1i64
    let r1 = &z
    let a1 = *r1
    let r2 = &mut z
    *r2 = a1 + 1i64
    let r3 = &z
    let a3 = *r3
    if a3 != 2i64 { return 3i64 }

    // 4. Vec 切片：最后一次读之后 vec_push
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    vec_push(v, 2i64)
    let s = v[0..1]
    let e = s[0]
    vec_push(v, e + 10i64)
    if vec_len(v) != 3usize { return 4i64 }

    // 5. 循环内局部借用：每轮最后一次读之后写 Vec
    let mut i = 0i64
    let mut w: Vec<i64> = vec_new()
    while i < 3i64 {
        vec_push(w, i)
        let t = w[0..1]
        let e2 = t[0]
        vec_push(w, e2 + 1i64)
        i += 1i64
    }
    if vec_len(w) != 6usize { return 5i64 }

    // 6. 数组切片：最后一次读之后写元素
    let mut arr = [1i64, 2i64, 3i64, 4i64]
    let asl = arr[0..3]
    let ae = asl[0]
    arr[0] = ae + 100i64
    if arr[0] != 101i64 { return 6i64 }

    // 7. &str 视图：最后一次读之后改 String
    let mut st = string_from("hello")
    let sv: &str = (&st) as &str
    let b = str_contains(sv, "ell")
    string_push_str(st, "!")
    if !b || !string_eq_str(st, "hello!") { return 7i64 }

    // 8. `&mut str` 视图最后一次使用之后改 String（NLL 前会因可变借用拖到作用域末而报冲突）
    let mut s2 = string_from("  hi  ")
    let m2: &mut str = &mut s2 as &mut str
    let t2 = str_trim(m2)
    string_push_str(s2, "!")
    if !str_eq(t2, "hi") { return 8i64 }

    // 9. 枚举值在 match 里的借用（只读一次后即可写）
    let mut c = Color::Red
    let rc = &c
    let is_red = match *rc { Color::Red => true, Color::Green => false }
    c = Color::Green
    if !is_red { return 9i64 }

    // 10. 条件分支作用域里的借用结束后，外层随后可写
    let mut n = 1i64
    if true {
        let rn = &n
        let vn = *rn
        if vn != 1i64 { return 10i64 }
    }
    n = 2i64
    if n != 2i64 { return 11i64 }

    // 11. 未使用的借用立即结束：`let _ru = &u` 后可直接写 u
    let mut u = 1i64
    let _ru = &u
    u = 2i64
    if u != 2i64 { return 12i64 }

    // 12. 可变借用最后一次使用之后读取被借用变量
    let mut m = 1i64
    let mm = &mut m
    *mm = 2i64
    let mv = m
    if mv != 2i64 { return 13i64 }

    // 13. reborrow 在最后一次使用后结束：之后可再用原 `&mut`
    let mut w2 = 1i64
    let pw = &mut w2
    let rw = &mut *pw
    *rw = 2i64
    *pw = 3i64
    if w2 != 3i64 { return 14i64 }

    // 14. 赋值先求值 RHS：`let r = &x; x = *r`（B8-R19；rustc 允：r 最后用于 RHS，写 x 时 r 借用已结束）
    let mut w3 = 1i64
    let rw3 = &w3
    w3 = *rw3
    if w3 != 1i64 { return 15i64 }

    return 0i64
}
"#;

#[test]
fn nll_releases_borrows_at_last_use_and_runs() {
    let src = source("nll_positive.man", NLL_POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "NLL 正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负向：持有者仍活跃时的冲突照旧报 `E-BORROW-CONFLICT`。
/// B8-R19：`let r=&x; x=*r` 已按 rustc 改为允许（赋值先求值 RHS；r 最后用于 RHS）→ 移入正向用例 §14；
/// 持有者调用后仍用（`x=?` 后 `*r`）等仍拒。
#[test]
fn active_borrows_still_reject_writes() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "nll_conflict_shared_use_after.man",
            "fn f() {\n    let mut x = 1i64\n    let r = &x\n    x = 2i64\n    let y = *r\n}\n",
            "无法写入 `x`",
        ),
        (
            "nll_conflict_mut_use_after.man",
            "fn f() {\n    let mut x = 1i64\n    let rm = &mut x\n    x = 2i64\n    *rm = 3i64\n}\n",
            "无法写入 `x`",
        ),
        (
            "nll_conflict_overlap.man",
            "fn f() {\n    let mut x = 1i64\n    let rm = &mut x\n    let r = &x\n    let y = *r\n    *rm = 1i64\n}\n",
            "`&mut x` 与 `&x` 冲突",
        ),
        (
            "nll_conflict_slice_used_after.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let s = v[0..1]\n    vec_push(v, 2i64)\n    let x = s[0]\n}\n",
            "无法写入 `v`",
        ),
        (
            "nll_conflict_loop_slice.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let mut i = 0i64\n    while i < 2i64 {\n        let s = v[0..1]\n        vec_push(v, 2i64)\n        let x = s[0]\n        i += 1i64\n    }\n}\n",
            "无法写入 `v`",
        ),
        (
            "nll_conflict_str_view_used_after.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let t: &str = (&s) as &str\n    string_push_str(s, \"!\")\n    let b = str_contains(t, \"h\")\n}\n",
            "无法写入 `s`",
        ),
        (
            "nll_conflict_field_borrow.man",
            "struct P {\n    x: i64,\n    y: i64\n}\nfn f() {\n    let mut p = P(1i64, 2i64)\n    let r = &p.x\n    p.x = 3i64\n    let y = *r\n}\n",
            "无法写入 `p.x`",
        ),
        (
            "nll_conflict_reborrow_while_live.man",
            "fn f() {\n    let mut x = 1i64\n    let r = &x\n    let rm = &mut x\n    let y = *r\n    *rm = 2i64\n}\n",
            "`&x` 与 `&mut x` 冲突",
        ),
    ];
    for (name, body, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\n{body}"),
        );
        let (exit, _out, err) = run_in(
            &target_home("neg"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应报借用冲突：{err}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应为 E-BORROW-CONFLICT：{err}"
        );
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}
