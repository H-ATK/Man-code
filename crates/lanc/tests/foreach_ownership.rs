//! GL-11a 主线 R15（2026-12-19）：P0 GAP-03 第二刀——for-each 元素所有权收口。
//!
//! 背景（R15 前）：for-each 的语义是**元素复制**、容器不消费（D63）；对 `Copy` 元素正确。
//! 对含所有权/引用的元素（`String`/`Vec`/含 owned 字段的结构体/含 `String` 的枚举）：`Vec<String>` 只读遍历偶然可跑，
//! 但 `let t = s`/`drop(s)` 会因 move_check 的 `<for-elem>` 根标记报 `E-USE-AFTER-MOVE`（误导）；
//! 数组 `[String; 2]` 只读遍历被误报 `E-USE-AFTER-MOVE: tmp`（for-each 把数组拷进临时，再把元素
//! 拷贝当 move 标根）；`&[String]` 切片只读遍历被误报 `E-USE-AFTER-MOVE: <for-iter>`；参数数组
//! `[String;2]` 还出现 `E-DOUBLE-DROP: a` 假阳性；复制所有权本身也不安全。
//!
//! R15：checker 在 `HirStmt::ForEach` 明确拒绝**非 Copy 元素**（`E-UNSUPPORTED`，清晰文案 +
//! 替代方案），不再让下游 move_check 产生假阳性/误导诊断；`Copy` 元素（标量、`&T`/`&str`/
//! `&dyn Trait`、Copy 结构体/数组/元组）的 for-each 全部保留。owned 元素用
//! `for i in 0..len` + `vec_pop`/`vec_remove` 显式处理。
//!
//! R17（GAP-03 第十刀）：**借用遍历**落地——`for x in &v`/`&mut v`（Vec）、`&arr`/`&mut arr`、
//! `&[T]`/`&mut [T]` 对**非 Copy 元素**给出元素引用（x: `&T` / `&mut T`）；值遍历（`for s in v`/`a`）
//! 仍只支持 Copy 元素（本题剩余负例即值遍历形态）。`&[String]`/`&[String;2]` 引用参数遍历现在是
//! 借用遍历正例（见 `for_borrow.rs`），不再是负例。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-foreach-ownership-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-foreach-ownership-home-{tag}"));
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

/// Copy 元素：Vec/数组/切片/&[T;N]/Copy 结构体数组/`Vec<&str>`/`Vec<&dyn Trait>` 全部保留。
const COPY_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct P {
    x: i64,
    y: i64,
}

trait Op {
    fn run(&self, x: i64) i64
}

struct Counter {
    v: i64,
}

impl Op for Counter {
    fn run(&self, x: i64) i64 {
        return self.v + x
    }
}

fn sum(xs: &[i64]) i64 {
    let mut s = 0i64
    for x in xs {
        s = s + x
    }
    return s
}

fn main() i64 {
    // Vec<i64>
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 10i64)
    vec_push(v, 20i64)
    let mut n = 0i64
    for x in v {
        n = n + x
    }
    if n != 30i64 { return 1i64 }

    // 数组值 + 切片实参 + &[T;N]
    let a = [1i64, 2i64, 3i64]
    let mut m = 0i64
    for x in a {
        m = m + x
    }
    if m != 6i64 { return 2i64 }
    if sum(&a) != 6i64 { return 3i64 }
    let mut k = 0i64
    for x in &a {
        k = k + x
    }
    if k != 6i64 { return 4i64 }

    // Copy 结构体数组
    let ps = [P(1i64, 2i64), P(3i64, 4i64)]
    let mut q = 0i64
    for p in ps {
        q = q + p.x + p.y
    }
    if q != 10i64 { return 5i64 }

    // Vec<&str>（引用是 Copy）
    let mut vs: Vec<&str> = vec_new()
    vec_push(vs, "ab")
    vec_push(vs, "cde")
    let mut t = 0i64
    for s in vs {
        t = t + s.len as i64
    }
    if t != 5i64 { return 6i64 }

    // Vec<&dyn Trait>（胖引用是 Copy）：只读遍历 + 动态分派
    let c = Counter(5i64)
    let mut vd: Vec<&dyn Op> = vec_new()
    vec_push(vd, &c as &dyn Op)
    vec_push(vd, &c as &dyn Op)
    let mut r = 0i64
    for op in vd {
        r = r + op.run(1i64)
    }
    if r != 12i64 { return 7i64 }
    return 0i64
}
"#;

#[test]
fn copy_element_for_each_forms_run() {
    let src = source("foreach_copy.man", COPY_SRC);
    let home = target_home("copy");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Copy 元素 for-each 各形态应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 2027-01-02 OQ-U-09：`v[i]` owned 元素 move-out（tombstone 有效性位图）——
/// 移出后 len 不变、槽位变墓碑；借用遍历跳过墓碑、消费式遍历先压缩；push 追加、set 复活、
/// pop 跳过尾部墓碑、insert/remove/swap_remove/reverse/drain/truncate/reserve/shrink 按位图搬运；
/// drop glue 跳过死槽（不双 free）；`&mut Vec` 参数、结构体元素、条件移出均运行 0；
/// 负例：不可变 Vec 移出 → `E-ASSIGN-IMMUTABLE`；借用活时移出 → `E-BORROW-CONFLICT`；
/// 共享引用经 `r[i]` 移出 owned → `E-UNSUPPORTED`。
#[test]
fn owned_vec_index_take_tombstone_semantics() {
    let body = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct P { a: String, b: i64 }
fn take0(r: &mut Vec<String>) i64 {
    let x: String = r[0usize]
    if string_len(x) as i64 != 2i64 { return 9i64 }
    if vec_len(*r) != 1usize { return 8i64 }
    return 0i64
}
fn cond(c: bool) i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("aa"))
    vec_push(v, string_from("bb"))
    if c {
        let x: String = v[0usize]
    }
    return 0i64
}
fn main() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("a"))
    vec_push(v, string_from("bb"))
    vec_push(v, string_from("ccc"))
    let t1: String = v[1usize]
    if string_len(t1) as i64 != 2i64 { return 1i64 }
    if vec_len(v) != 3usize { return 2i64 }
    let mut sum: i64 = 0i64
    for s in &v {
        sum = sum + string_len(s) as i64
    }
    if sum != 4i64 { return 3i64 }
    vec_push(v, string_from("dddd"))
    if vec_len(v) != 4usize { return 4i64 }
    let r3: &String = &v[3usize]
    if string_len(r3) as i64 != 4i64 { return 5i64 }
    vec_set(v, 1usize, string_from("zz"))
    let r1: &String = &v[1usize]
    if string_len(r1) as i64 != 2i64 { return 6i64 }
    let t3: String = v[3usize]
    if string_len(t3) as i64 != 4i64 { return 7i64 }
    let p1: String = vec_pop(v)
    if string_len(p1) as i64 != 3i64 { return 8i64 }
    if vec_len(v) != 2usize { return 9i64 }
    let t0: String = v[0usize]
    if string_len(t0) as i64 != 1i64 { return 10i64 }
    vec_insert(v, 0usize, string_from("kk"))
    if vec_len(v) != 3usize { return 11i64 }
    let rr: &String = &v[2usize]
    if string_len(rr) as i64 != 2i64 { return 12i64 }
    let rm: String = vec_remove(v, 0usize)
    if string_len(rm) as i64 != 2i64 { return 13i64 }
    if vec_len(v) != 2usize { return 14i64 }
    let rz: &String = &v[1usize]
    if string_len(rz) as i64 != 2i64 { return 15i64 }
    vec_reserve(v, 10usize)
    vec_push(v, string_from("m"))
    vec_push(v, string_from("nn"))
    vec_push(v, string_from("p"))
    if vec_len(v) != 5usize { return 16i64 }
    let mut s2: i64 = 0i64
    for s in &v {
        s2 = s2 + string_len(s) as i64
    }
    if s2 != 6i64 { return 17i64 }
    vec_reverse(v)
    let rfirst: &String = &v[0usize]
    if string_len(rfirst) as i64 != 1i64 { return 18i64 }
    vec_drain(v, 1usize, 2usize)
    if vec_len(v) != 4usize { return 19i64 }
    let r1b: &String = &v[2usize]
    if string_len(r1b) as i64 != 2i64 { return 20i64 }
    vec_truncate(v, 1usize)
    if vec_len(v) != 1usize { return 21i64 }
    vec_shrink_to_fit(v)
    let tn: String = v[0usize]
    if string_len(tn) as i64 != 1i64 { return 22i64 }
    let mut iters: i64 = 0i64
    for z in v {
        iters += 1i64
    }
    if iters != 0i64 { return 23i64 }
    if vec_len(v) != 0usize { return 24i64 }
    let mut rv: Vec<String> = vec_new()
    vec_push(rv, string_from("aa"))
    if take0(&mut rv) != 0i64 { return 30i64 }
    if vec_len(rv) != 1usize { return 31i64 }
    let mut ps: Vec<P> = vec_new()
    vec_push(ps, P(string_from("xyz"), 7i64))
    let pv: P = ps[0usize]
    if string_len(pv.a) as i64 != 3i64 { return 32i64 }
    if pv.b != 7i64 { return 33i64 }
    if vec_len(ps) != 1usize { return 34i64 }
    if cond(true) != 0i64 { return 35i64 }
    if cond(false) != 0i64 { return 36i64 }
    let mut v9: Vec<String> = vec_new()
    vec_push(v9, string_from("a"))
    vec_push(v9, string_from("b"))
    vec_push(v9, string_from("c"))
    let tc: String = v9[2usize]
    if string_len(tc) as i64 != 1i64 { return 37i64 }
    let ra: String = vec_swap_remove(v9, 0usize)
    if string_len(ra) as i64 != 1i64 { return 38i64 }
    if vec_len(v9) != 1usize { return 39i64 }
    let rb: &String = &v9[0usize]
    if string_len(rb) as i64 != 1i64 { return 40i64 }
    return 0i64
}
"#;
    let src = source("vec_tombstone_pos.man", body);
    let home = target_home("vec_tombstone");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "v[i] owned move-out 墓碑语义应返回 0：stdout={out} stderr={err}"
    );

    let neg_immut = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
fn main() i64 {
    let v: Vec<String> = vec_new()
    let x: String = v[0usize]
    return 0i64
}
"#;
    let s = source("vec_tombstone_immut.man", neg_immut);
    let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "不可变 Vec 移出应被拒：{err}");
    assert!(
        err.contains("E-ASSIGN-IMMUTABLE") && err.contains("墓碑"),
        "应报 E-ASSIGN-IMMUTABLE 并说明墓碑：{err}"
    );

    let neg_borrow = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
fn main() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("aa"))
    let r: &String = &v[0usize]
    let x: String = v[0usize]
    return string_len(r) as i64
}
"#;
    let s = source("vec_tombstone_borrow.man", neg_borrow);
    let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "借用活时移出应被拒：{err}");
    assert!(
        err.contains("E-BORROW-CONFLICT"),
        "应为 E-BORROW-CONFLICT：{err}"
    );

    let neg_shared = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
fn f(r: &Vec<String>) i64 {
    let x: String = r[0usize]
    return 0i64
}
fn main() i64 { return 0i64 }
"#;
    let s = source("vec_tombstone_shared.man", neg_shared);
    let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "共享引用移出 owned 应被拒：{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("共享引用"),
        "应为 E-UNSUPPORTED 并说明共享引用：{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn non_copy_element_for_each_is_rejected_cleanly() {
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "array_string_read.man",
            "fn main() i64 {\n    let a = [string_new(), string_new()]\n    let mut n = 0i64\n    for s in a {\n        n = n + string_len(s) as i64\n    }\n    return n\n}\n",
            "`String` 不是 Copy",
        ),
        (
            "array_string_drop.man",
            "fn main() i64 {\n    let a = [string_new(), string_new()]\n    for s in a {\n        drop(s)\n    }\n    return 0i64\n}\n",
            "`String` 不是 Copy",
        ),
    ];
    let home = target_home("neg");
    for (name, body, needle) in cases {
        let src = source(name, body);
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(
            err.contains("E-UNSUPPORTED"),
            "[{name}] 应为 E-UNSUPPORTED：{err}"
        );
        assert!(err.contains(needle), "[{name}] 应含「{needle}」：{err}");
        assert!(
            err.contains("for-each 是元素复制") && err.contains("不是 Copy"),
            "[{name}] 应解释 for-each 元素复制/非 Copy 限制：{err}"
        );
        // R15 前这些形状会落到 move_check 的假阳性：不再出现。
        assert!(
            !err.contains("E-USE-AFTER-MOVE") && !err.contains("E-DOUBLE-DROP"),
            "[{name}] 不应再出现 move_check 假阳性：{err}"
        );
    }
}

/// owned 元素的安全替代：`for i in 0..len` + `vec_pop`/`vec_remove` 显式转移所有权。
const ALT_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("aa"))
    vec_push(v, string_from("bbb"))
    let n = vec_len(v)
    let mut total = 0i64
    for _i in 0usize..n {
        let s = vec_pop(v)
        total = total + string_len(s) as i64
        drop(s)
    }
    if total != 5i64 { return 1i64 }
    if vec_len(v) != 0usize { return 2i64 }

    // vec_remove 移出指定元素，其余元素保持完好。
    let mut w: Vec<String> = vec_new()
    vec_push(w, string_from("x"))
    vec_push(w, string_from("yy"))
    vec_push(w, string_from("zzz"))
    let got = vec_remove(w, 1usize)
    if string_len(got) as i64 != 2i64 { return 3i64 }
    drop(got)
    if vec_len(w) != 2usize { return 4i64 }
    return 0i64
}
"#;

#[test]
fn owned_element_alternatives_work() {
    let src = source("foreach_alt.man", ALT_SRC);
    let home = target_home("alt");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "owned 元素替代方案（for i + vec_pop/vec_remove）应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn owned_vec_element_for_each_consumes() {
    let body = r#"
#[panic_handler]
fn on_panic() ! { loop { } }
struct Pair {
    a: String,
    b: i64
}
fn main() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("ab"))
    vec_push(v, string_from("cde"))
    let mut total = 0i64
    for s in v {
        total = total + string_len(s) as i64
    }
    if total != 5i64 { return 1i64 }
    if vec_len(v) != 0usize { return 2i64 }
    let mut v2: Vec<String> = vec_new()
    vec_push(v2, string_from("x"))
    vec_push(v2, string_from("y"))
    vec_push(v2, string_from("z"))
    let mut n = 0i64
    for s in v2 {
        n += 1i64
        if n == 1i64 { break }
    }
    if n != 1i64 { return 3i64 }
    if vec_len(v2) != 2usize { return 4i64 }
    let mut v3: Vec<String> = vec_new()
    vec_push(v3, string_from("p"))
    vec_push(v3, string_from("q"))
    let mut out: Vec<String> = vec_new()
    for s in v3 {
        vec_push(out, s)
    }
    if vec_len(out) != 2usize { return 5i64 }
    if vec_len(v3) != 0usize { return 6i64 }
    let mut vv: Vec<Vec<i64>> = vec_new()
    let mut w: Vec<i64> = vec_new()
    vec_push(w, 7i64)
    vec_push(vv, w)
    let mut got = 0i64
    for x in vv {
        got = got + vec_len(x) as i64
    }
    if got != 1i64 { return 7i64 }
    let mut vp: Vec<Pair> = vec_new()
    vec_push(vp, Pair(string_from("k"), 1i64))
    for p in vp {
        if p.b != 1i64 { return 8i64 }
    }
    let mut cv: Vec<i64> = vec_new()
    vec_push(cv, 1i64)
    vec_push(cv, 2i64)
    let mut sum = 0i64
    for x in cv {
        sum += x
    }
    if sum != 3i64 { return 9i64 }
    if vec_len(cv) != 2usize { return 10i64 }
    let mut vb: Vec<String> = vec_new()
    vec_push(vb, string_from("one"))
    vec_push(vb, string_from("two"))
    let b: Box<Vec<String>> = box_new(vb)
    let mut bn = 0i64
    for s in b {
        bn = bn + string_len(s) as i64
    }
    if bn != 6i64 { return 11i64 }
    let mut vc: Vec<String> = vec_new()
    vec_push(vc, string_from("z"))
    let b1: Box<Vec<String>> = box_new(vc)
    let bb: Box<Box<Vec<String>>> = box_new(b1)
    let mut cn = 0i64
    for s in bb {
        cn = cn + string_len(s) as i64
    }
    if cn != 1i64 { return 12i64 }
    return 0i64
}
"#;
    let src = source("owned_vec_for_each.man", body);
    let home = target_home("owned_vec_for_each");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "owned Vec 消费式 for-each（移出/break/转存/嵌套 Vec/owned struct/Copy Vec 不变）应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}
