//! GL-11b 主线 R24（2026-12-19）：NLL 收尾——驱动风格借用回归 + 引用绑定重赋值。
//!
//! R23 落了 NLL 第一刀（借用活到持有者最后一次使用）。R24 把**驱动/内核风格**的借用模式钉成
//! 回归集（字段拆分、`&mut` 字段 + 另一字段写、`&self`/`&mut self` 方法、`&mut [i64]` 缓冲区、
//! 切片传参 / 循环 / 早返回、`Vec` 循环临时切片、引用绑定重赋值），并修掉 checker 的一个
//! 误报：`let mut r: &i64 = &x; r = &y` 曾把「写绑定 r 本身」当成「通过 `&T` 写」而报
//! `E-ASSIGN-IMMUTABLE`（R24 起裸局部赋值按 `let mut` 判；经 `&T`/`&mut T` 投影写仍按引用可变性）；
//! 同时确认两阶段借用对方法接收者已可用（`p.bump(p.b)`：参数先求值/接收者借用不阻塞自身字段读）。
//!
//! 仍缺（如实）：函数返回借用不传播（`str_trim(m)` 的 `&str`）、`&mut` 视图经函数返回、
//! Index/Deref 精确路径、真实内核/硬件跑测（GL-11d）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-nll-driver-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-nll-driver-home-{tag}"));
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

const DRIVER_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    a: i64,
    b: i64
}

impl Pair {
    fn bump(&mut self, k: i64) i64 {
        self.a = self.a + k
        return self.a
    }
    fn get(&self) i64 {
        return self.a + self.b
    }
}

fn fill(xs: &mut [i64], n: usize) {
    let mut i = 0usize
    while i < n {
        xs[i] = (i as i64) + 10i64
        i += 1usize
    }
}

fn sum(xs: &[i64]) i64 {
    let mut t = 0i64
    for x in xs {
        t = t + x
    }
    return t
}

fn first_pos(xs: &[i64]) i64 {
    for x in xs {
        if x > 0i64 {
            return x
        }
    }
    return 0i64
}

fn main() i64 {
    // 1. 字段拆分：`&mut p.a` 活跃时写另一字段 `p.b`（NLL + 路径拆分）
    let mut p = Pair(1i64, 2i64)
    let ra = &mut p.a
    p.b = 20i64
    *ra = 10i64
    if p.a != 10i64 || p.b != 20i64 { return 1i64 }

    // 2. 两个字段的共享借用并存
    let rb = &p.b
    let ra2 = &p.a
    if *rb != 20i64 || *ra2 != 10i64 { return 2i64 }

    // 3. 方法调用 + 自身字段实参（两阶段接收者：`p.bump(p.b)` 可用）
    let v = p.bump(p.b)
    if v != 30i64 { return 3i64 }

    // 4. 方法循环 + NLL：共享借用最后一次使用后即可调 `&mut self` 方法
    let mut q = Pair(0i64, 0i64)
    let rq = &q
    let qs = rq.get()
    q.bump(3i64)
    q.bump(q.b)
    if qs != 0i64 || q.a != 3i64 { return 4i64 }

    // 5. `&mut [i64]` 缓冲区参数：fill（写缓冲区）→ 共享切片 sum/first_pos → 切片最后使用后写 d[0]
    let mut data = [0i64, 0i64, 0i64, 0i64]
    let sl: &mut [i64] = (&mut data) as &mut [i64]
    fill(sl, 4usize)
    let rs = data[0..4]
    let t = sum(rs)
    let fp = first_pos(rs)
    let last = rs[3]
    data[0] = last + 100i64
    if t != 46i64 || fp != 10i64 || data[0] != 113i64 { return 5i64 }

    // 6. 引用绑定重赋值（R24 修复）：`let mut r: &T; r = &y` / `let mut m: &mut T; m = &mut y`
    let mut x = 1i64
    let mut y = 2i64
    let mut r: &i64 = &x
    let a = *r
    r = &y
    let b = *r
    let mut mr: &mut i64 = &mut x
    *mr = 5i64
    mr = &mut y
    *mr = 6i64
    if a != 1i64 || b != 2i64 || x != 5i64 || y != 6i64 { return 6i64 }

    // 7. Vec 循环：临时切片最后一次读之后继续 push
    let mut w: Vec<i64> = vec_new()
    let mut i = 0i64
    while i < 3i64 {
        vec_push(w, i)
        let s = w[0..1]
        let e = s[0]
        vec_push(w, e + 1i64)
        i += 1i64
    }
    if vec_len(w) != 6usize { return 7i64 }

    // 8. 早返回 + 借用：循环里借用元素、满足条件立即 return（借用不在返回路径上拖累）
    //    `data[0]` 在上一步已改成 113，所以首个正数是 113。
    let got = first_pos(&data[0..4])
    if got != 113i64 { return 8i64 }

    return 0i64
}
"#;

#[test]
fn driver_style_borrow_patterns_run() {
    let src = source("driver_positive.man", DRIVER_POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "驱动风格 NLL 正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负向：驱动风格下「借用仍活跃」的冲突照旧拒绝（字段/方法/切片/缓冲区/交叠）。
#[test]
fn driver_style_borrow_violations_are_rejected() {
    let header = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct Pair {
    a: i64,
    b: i64
}
impl Pair {
    fn bump(&mut self, k: i64) i64 {
        self.a = self.a + k
        return self.a
    }
    fn get(&self) i64 {
        return self.a + self.b
    }
}
"#;
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "drv_field_write_after_borrow.man",
            "let mut p = Pair(1i64, 2i64)\n    let ra = &p.a\n    p.a = 3i64\n    let x = *ra",
            "无法写入 `p.a`",
        ),
        (
            "drv_field_read_while_mut.man",
            "let mut p = Pair(1i64, 2i64)\n    let r = &mut p.a\n    let x = p.a\n    *r = 5i64",
            "无法读取 `p.a`",
        ),
        (
            "drv_method_while_field_borrowed.man",
            "let mut p = Pair(1i64, 2i64)\n    let ra = &p.a\n    p.bump(1i64)\n    let x = *ra",
            "`&p.a` 与 `&mut p` 冲突",
        ),
        (
            "drv_slice_write_while_slice_borrowed.man",
            "let mut d = [1i64, 2i64, 3i64, 4i64]\n    let s = d[0..2]\n    d[0] = 9i64\n    let x = s[0]",
            "无法写入 `d[…]`",
        ),
        (
            "drv_two_mut_field_borrows.man",
            "let mut p = Pair(1i64, 2i64)\n    let r1 = &mut p.a\n    let r2 = &mut p.a\n    *r1 = 1i64\n    *r2 = 2i64",
            "`&mut p.a` 与 `&mut p.a` 冲突",
        ),
        (
            "drv_mut_then_shared_field.man",
            "let mut p = Pair(1i64, 2i64)\n    let r = &mut p.a\n    let s = &p.a\n    *r = 3i64\n    let x = *s",
            "`&mut p.a` 与 `&p.a` 冲突",
        ),
        (
            "drv_shared_method_while_mut_field.man",
            "let mut p = Pair(1i64, 2i64)\n    let r = &mut p.a\n    let s = p.get()\n    *r = 3i64\n    let x = s",
            "`&mut p.a` 与 `&p` 冲突",
        ),
        (
            "drv_whole_mut_then_field_write.man",
            "let mut p = Pair(1i64, 2i64)\n    let r = &mut p\n    p.b = 1i64\n    let x = r.a",
            "无法写入 `p.b`",
        ),
    ];
    for (name, body, needle) in cases {
        let src = source(
            name,
            &format!("{header}\nfn main() i64 {{\n    {body}\n    return 0i64\n}}\n"),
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

/// R24 修复：裸局部的 `=`/`+=` 按绑定是否 `let mut` 判；`&T`/`&mut T` 投影写仍按引用可变性。
#[test]
fn reference_binding_reassignment_requires_let_mut() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "ref_reassign_shared_immut.man",
            "fn f() {\n    let mut x = 1i64\n    let mut y = 2i64\n    let r: &i64 = &x\n    r = &y\n}\n",
            "这个变量没有用 `let mut` 声明",
        ),
        (
            "ref_reassign_mut_immut.man",
            "fn f() {\n    let mut x = 1i64\n    let mut y = 2i64\n    let m: &mut i64 = &mut x\n    m = &mut y\n}\n",
            "这个变量没有用 `let mut` 声明",
        ),
        (
            "ref_write_through_shared_still_rejected.man",
            "fn f() {\n    let mut x = 1i64\n    let r: &i64 = &x\n    *r = 2i64\n}\n",
            "不能通过 `*const T` / `&T` 写",
        ),
        (
            "ref_field_write_through_shared_still_rejected.man",
            "struct P {\n    a: i64\n}\nfn f() {\n    let mut p = P(1i64)\n    let r = &p\n    r.a = 2i64\n}\n",
            "不能通过 `&T` 写",
        ),
        (
            "slice_write_through_shared_still_rejected.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let mut s = v[0..1]\n    s[0] = 9i64\n}\n",
            "不能通过 `&T` 写",
        ),
    ];
    for (name, body, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\n{body}"),
        );
        let (exit, _out, err) = run_in(
            &target_home("assign"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(
            err.contains("E-ASSIGN-IMMUTABLE"),
            "[{name}] 应为 E-ASSIGN-IMMUTABLE：{err}"
        );
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}
