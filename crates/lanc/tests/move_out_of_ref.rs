//! GAP-03 新一批 R4（2026-12-20）：禁止从引用/解引用后移出（或释放）owned 值
//! （新诊断码 `E-MOVE-OUT-OF-REF`；Rust E0507 语义）。
//!
//! 旧代码实测（`--run` exit 116，双 free/UAF）：
//! - `let t: String = h.s`（`h: &H`）/`let t: String = *r`（`r: &String`）——把借用字段/引用目标搬走；
//! - `match *e`（`e: &E`）绑定 owned 载荷；`return h.s`；`consume(h.s)`；`W(r.s)` 聚合；
//! - `vec_push(v, r.s)`；`string_free(r.s)`（unsafe）；`vec_free(r.v)`（unsafe）。
//!
//! 引用/裸指针/`Box` 解引用**不拥有**该值：搬走/释放后所有者（调用方/外层结构体）仍会在作用域末析构，
//! 与接收方/新所有者重复 free。R4：在 move 检查的每个 move 点拒绝（不标移走、不产生连锁误报）。
//!
//! **允许的相邻语义（不误伤）**：
//! - 通过引用只读 Copy 字段/值（`r.k`、`*rx`、`b.k`）与 Copy 载荷 `match *re { E::Text(_) => 1, E::Num(k) => k }`；
//! - 通过引用读 owned 字段（`string_len(r.s)`、`string_len(*p)`——内置只读，不搬走/不释放）；
//! - **owned 局部**的字段按值搬出（`let t = h.s` / `consume(h.s)`，`h: H`；保守整根 move，剩余 `Copy` 字段可读）；
//! - `box_take(b)`（`b: Box<T>` 局部）；`*b`/`b.s` 非 Copy 搬出仍是既有 `E-UNSUPPORTED`（GAP-03 后续轮）。
//!
//! 仍缺（GAP-03 🟡）：`arr[i]`/下标移出 owned 仍是保守整根 move（其余 owned 元素泄漏、不 double free）；
//! `Box` 字段部分移动；闭包捕获 owned；按 arm 结束 Drop；`&mut T` 替换/`swap`；线程/锁/SMP/litmus。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-move-out-of-ref-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-move-out-of-ref-home-{tag}"));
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

/// 负向：每条路径都必须报 `E-MOVE-OUT-OF-REF`（并指出根名），不能放行（旧代码 `--run` 116）。
#[test]
fn moving_owned_out_of_reference_is_rejected() {
    prepare("neg");
    let home = target_home("neg");
    // (文件名, 源码正文, 应指出的根名)
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "deref_shared.man",
            r#"fn steal(r: &String) String {
    let t: String = *r
    return t
}

fn main() i64 {
    let a: String = string_from("abcd")
    let t: String = steal(&a)
    if string_len(t) != 4usize { return 1i64 }
    return 0i64
}
"#,
            "r",
        ),
        (
            "deref_mut.man",
            r#"fn steal(r: &mut String) String {
    let t: String = *r
    return t
}

fn main() i64 {
    let mut a: String = string_from("abcd")
    let t: String = steal(&mut a)
    if string_len(t) != 4usize { return 1i64 }
    return 0i64
}
"#,
            "r",
        ),
        (
            "field_shared.man",
            r#"struct H {
    s: String,
    k: i64
}

fn steal(h: &H) String {
    let t: String = h.s
    return t
}

fn main() i64 {
    let h: H = H(string_from("abc"), 1i64)
    let t: String = steal(&h)
    if string_len(t) != 3usize { return 1i64 }
    return 0i64
}
"#,
            "h",
        ),
        (
            "field_mut.man",
            r#"struct H {
    s: String
}

fn take(h: &mut H) String {
    let t: String = h.s
    return t
}

fn main() i64 {
    let mut h: H = H(string_from("xyz"))
    let t: String = take(&mut h)
    if string_len(t) != 3usize { return 1i64 }
    return 0i64
}
"#,
            "h",
        ),
        (
            "call_arg.man",
            r#"struct H {
    s: String
}

fn consume(x: String) i64 {
    return string_len(x) as i64
}

fn steal(h: &H) i64 {
    return consume(h.s)
}

fn main() i64 {
    let h: H = H(string_from("abc"))
    let n: i64 = steal(&h)
    if n != 3i64 { return 1i64 }
    return 0i64
}
"#,
            "h",
        ),
        (
            "return_field.man",
            r#"struct H {
    s: String
}

fn get(h: &H) String {
    return h.s
}

fn main() i64 {
    let h: H = H(string_from("abc"))
    let t: String = get(&h)
    if string_len(t) != 3usize { return 1i64 }
    return 0i64
}
"#,
            "h",
        ),
        (
            "aggregate.man",
            r#"struct H {
    s: String
}

struct W {
    v: String
}

fn main() i64 {
    let h: H = H(string_from("abc"))
    let r: &H = &h
    let w: W = W(r.s)
    if string_len(w.v) != 3usize { return 1i64 }
    return 0i64
}
"#,
            "r",
        ),
        (
            "vec_push_ref.man",
            r#"struct H {
    s: String
}

fn main() i64 {
    let h: H = H(string_from("abc"))
    let r: &H = &h
    let mut v: Vec<String> = vec_new()
    vec_push(v, r.s)
    return 0i64
}
"#,
            "r",
        ),
        (
            "vec_set_ref.man",
            r#"struct H {
    s: String
}

fn main() i64 {
    let h: H = H(string_from("abc"))
    let r: &H = &h
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("a"))
    vec_set(v, 0usize, r.s)
    return 0i64
}
"#,
            "r",
        ),
        (
            "vec_insert_ref.man",
            r#"struct H {
    s: String
}

fn main() i64 {
    let h: H = H(string_from("abc"))
    let r: &H = &h
    let mut v: Vec<String> = vec_new()
    vec_insert(v, 0usize, r.s)
    return 0i64
}
"#,
            "r",
        ),
        (
            "match_deref_owned.man",
            r#"enum E {
    Text(String),
    Num(i64)
}

fn take(e: &E) String {
    let t: String = match *e {
        E::Text(s) => s,
        E::Num(k) => string_from("x")
    }
    return t
}

fn main() i64 {
    let e: E = E::Text(string_from("abcd"))
    let t: String = take(&e)
    if string_len(t) != 4usize { return 1i64 }
    return 0i64
}
"#,
            "e",
        ),
        (
            "string_free_ref.man",
            r#"struct H {
    s: String
}

fn main() i64 {
    let h: H = H(string_from("abc"))
    let r: &H = &h
    unsafe { string_free(r.s) }
    return 0i64
}
"#,
            "r",
        ),
        (
            "vec_free_ref.man",
            r#"struct H {
    v: Vec<i64>
}

fn main() i64 {
    let h: H = H(vec_new())
    let r: &H = &h
    unsafe { vec_free(r.v) }
    return 0i64
}
"#,
            "r",
        ),
        (
            "box_take_ref.man",
            r#"struct HB {
    b: Box<String>
}

fn main() i64 {
    let hb: HB = HB(box_new(string_from("abc")))
    let r: &HB = &hb
    unsafe {
        let t: String = box_take(r.b)
        if string_len(t) != 3usize { return 1i64 }
    }
    return 0i64
}
"#,
            "r",
        ),
        (
            "box_new_ref.man",
            r#"struct H {
    s: String
}

fn main() i64 {
    let h: H = H(string_from("abc"))
    let r: &H = &h
    let b: Box<String> = box_new(r.s)
    return 0i64
}
"#,
            "r",
        ),
        (
            "raw_ptr.man",
            r#"fn main() i64 {
    let a: String = string_from("abc")
    let p: *const String = &a as *const String
    unsafe {
        let t: String = *p
        if string_len(t) != 3usize { return 1i64 }
    }
    return 0i64
}
"#,
            "p",
        ),
    ];
    for (name, body, root) in cases {
        let src = source("neg", name, &format!("{HDR}{body}"));
        let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(
            exit,
            Some(1),
            "[{name}] 应被拒绝（E-MOVE-OUT-OF-REF）：{out}{err}"
        );
        assert!(
            err.contains("E-MOVE-OUT-OF-REF"),
            "[{name}] 应报 E-MOVE-OUT-OF-REF：{err}"
        );
        assert!(
            err.contains("不能通过引用/解引用移出 owned 值"),
            "[{name}] 诊断文案应说明引用/解引用不拥有该值：{err}"
        );
        assert!(
            err.contains(&format!("（`{root}`）")),
            "[{name}] 诊断应指出根 `{root}`：{err}"
        );
    }

    let _ = std::fs::remove_dir_all(&home);
}

/// 正向：引用只读（Copy/owned 只读）、owned 局部字段按值搬出、Box 局部 `box_take` 保持可用；
/// 并留 MIR 证据（只读 `string_len(copy ...)` / 局部 move `drop(_`）与「无 E-MOVE 误报」。
#[test]
fn borrowed_reads_and_owned_local_moves_are_allowed() {
    prepare("pos");
    let home = target_home("pos");
    let reads = r#"struct H {
    s: String,
    k: i64
}

enum E {
    Text(String),
    Num(i64)
}

fn slen_ref(s: &String) usize {
    return string_len(*s)
}

fn main() i64 {
    let h: H = H(string_from("abcdef"), 7i64)
    let r: &H = &h
    let k: i64 = r.k
    if k != 7i64 { return 1i64 }
    let n: usize = string_len(r.s)
    if n != 6usize { return 2i64 }
    let p: &String = &r.s
    let n2: usize = slen_ref(p)
    if n2 != 6usize { return 3i64 }
    let e: E = E::Num(5i64)
    let re: &E = &e
    let v: i64 = match *re {
        E::Text(_) => 1i64,
        E::Num(k2) => k2
    }
    if v != 5i64 { return 4i64 }
    let x: i64 = 3i64
    let rx: &i64 = &x
    let vx: i64 = *rx
    if vx != 3i64 { return 5i64 }
    return 0i64
}
"#;
    let p = source("pos", "reads_ok.man", &format!("{HDR}{reads}"));
    let ps = p.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(c, Some(0), "引用只读应通过检查：{out}{err}");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "引用只读应运行返回 0：{out}{err}");
    let (c, mir, err) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c, Some(0), "emit-mir 应成功：{err}");
    assert!(
        mir.contains("string_len(copy "),
        "MIR 应显示 owned 字段经引用只读（不搬走）：{mir}"
    );

    let owned = r#"struct H {
    s: String,
    k: i64
}

fn consume(x: String) i64 {
    return string_len(x) as i64
}

fn main() i64 {
    // owned 局部字段按值搬出（保守整根 move；剩余 Copy 字段可读；不 double free）
    let h: H = H(string_from("abc"), 1i64)
    let t: String = h.s
    if string_len(t) != 3usize { return 1i64 }
    if h.k != 1i64 { return 2i64 }
    let h2: H = H(string_from("wxyz"), 2i64)
    let m: i64 = consume(h2.s)
    if m != 4i64 { return 3i64 }
    // Box 局部：box_take 取回 owned 值（允许）
    let b: Box<String> = box_new(string_from("boxed"))
    let s: String = box_take(b)
    if string_len(s) != 5usize { return 4i64 }
    return 0i64
}
"#;
    let p = source("pos", "owned_local_ok.man", &format!("{HDR}{owned}"));
    let ps = p.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(c, Some(0), "owned 局部字段 move 应通过检查：{out}{err}");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "owned 局部字段 move 应运行返回 0：{out}{err}");
    let (c, mir, err) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c, Some(0), "emit-mir 应成功：{err}");
    assert!(mir.contains("drop("), "MIR 应显示值析构：{mir}");

    let _ = std::fs::remove_dir_all(&home);
}
