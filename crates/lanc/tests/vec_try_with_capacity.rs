//! GL-11c（GAP-30）：`vec_try_with_capacity(n) -> Option<Vec<T>>`——可失败预分配（不 panic）。
//!
//! 覆盖：`Some` 成功路径（cap=n、len=0、可继续 push 且容量足够）/ `n==0` 不分配；
//! 溢出（`usize::MAX`）→ `Option::None` 不 panic；owned 元素 `Vec<String>`（构造/析构）；
//! 诊断边界：无上下文 `E-INFER-AMBIGUOUS`、错期望类型 `E-TYPE-MISMATCH`、arity、非 `usize` 容量、
//! CS 内 `E-CS-EFFECT`、`#[no_alloc]` 拒绝、直接 `match` 无类型上下文。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-vtwc-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_prog(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-vtwc-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn run_ok(tag: &str, body: &str) {
    let (c, out, err) = run_prog(tag, body);
    assert_eq!(c, Some(0), "[{tag}] 运行应成功：{out}{err}");
}

fn check_bad(tag: &str, body: &str, want_code: &str, want_msg: &str) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-vtwc-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(!out.status.success(), "[{tag}] 应报 {want_code}：{err}");
    assert!(
        err.contains(want_code) && err.contains(want_msg),
        "[{tag}] 应含 `{want_code}` 与 `{want_msg}`：{err}"
    );
}

/// `Some` 成功路径：cap=8、len=0、push 2 个后 len=2 且和=3；`n==0` → 空 Vec（cap=0，不分配）。
#[test]
fn vec_try_with_capacity_some_and_zero() {
    let body = r#"
fn check_some(v: Vec<i64>) i64 {
    let mut w: Vec<i64> = v
    if vec_capacity(w) != 8usize { return 1i64 }
    if vec_len(w) != 0usize { return 2i64 }
    vec_push(w, 1i64)
    vec_push(w, 2i64)
    if vec_len(w) != 2usize { return 3i64 }
    if w[0] + w[1] != 3i64 { return 4i64 }
    return 0i64
}

fn main() i64 {
    let o: Option<Vec<i64>> = vec_try_with_capacity(8usize)
    let n: i64 = match o {
        Option::Some(v) => check_some(v),
        Option::None => 100i64,
    }
    if n != 0i64 { return n }
    let z: Option<Vec<i64>> = vec_try_with_capacity(0usize)
    let nz: i64 = match z {
        Option::Some(v) => vec_capacity(v) as i64,
        Option::None => 100i64,
    }
    if nz != 0i64 { return 10i64 + nz }
    return 0i64
}
"#;
    run_ok("some", body);
}

/// `usize::MAX` 超出元素容量上限 → `Option::None`（不 panic）；正常小容量仍是 `Some`（防「总是 None」）。
#[test]
fn vec_try_with_capacity_overflow_is_none() {
    let body = r#"
fn main() i64 {
    let huge: usize = 18446744073709551615usize
    let o: Option<Vec<i64>> = vec_try_with_capacity(huge)
    let n: i64 = match o {
        Option::Some(v) => 100i64,
        Option::None => 0i64,
    }
    if n != 0i64 { return 1i64 }
    let s: Option<Vec<u64>> = vec_try_with_capacity(huge)
    let m: i64 = match s {
        Option::Some(v) => 101i64,
        Option::None => 0i64,
    }
    if m != 0i64 { return 2i64 }
    let one: Option<Vec<i64>> = vec_try_with_capacity(1usize)
    let k: i64 = match one {
        Option::Some(v) => vec_capacity(v) as i64,
        Option::None => -1i64,
    }
    if k != 1i64 { return 3i64 }
    return 0i64
}
"#;
    run_ok("overflow", body);
}

/// owned 元素 `Vec<String>`：预分配 2 → push 两个 String → pop 校验内容长度与剩余 len，作用域末析构。
#[test]
fn vec_try_with_capacity_owned_elements() {
    let body = r#"
fn check_owned(v: Vec<String>) i64 {
    let mut w: Vec<String> = v
    if vec_capacity(w) != 2usize { return 1i64 }
    vec_push(w, string_from("aa"))
    vec_push(w, string_from("bbb"))
    if vec_len(w) != 2usize { return 2i64 }
    let s: String = vec_pop(w)
    if string_len(s) != 3usize { return 3i64 }
    if vec_len(w) != 1usize { return 4i64 }
    return 0i64
}

fn main() i64 {
    let o: Option<Vec<String>> = vec_try_with_capacity(2usize)
    let n: i64 = match o {
        Option::Some(v) => check_owned(v),
        Option::None => 100i64,
    }
    if n != 0i64 { return n }
    return 0i64
}
"#;
    run_ok("owned", body);
}

/// 诊断边界：上下文缺失、期望类型不符、arity、容量类型、CS 内分配、`#[no_alloc]`、直接 `match` 无上下文。
#[test]
fn vec_try_with_capacity_boundaries() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "nocontext",
            "fn f() {\n    let o = vec_try_with_capacity(8usize)\n}\n",
            "E-INFER-AMBIGUOUS",
            "Option<Vec<T>>",
        ),
        (
            "wrongexp",
            "fn f() {\n    let v: Vec<i64> = vec_try_with_capacity(8usize)\n}\n",
            "E-TYPE-MISMATCH",
            "Option<Vec<T>>",
        ),
        (
            "wrongopt",
            "fn f() {\n    let o: Option<i64> = vec_try_with_capacity(8usize)\n}\n",
            "E-TYPE-MISMATCH",
            "Option<Vec<T>>",
        ),
        (
            "arity",
            "fn f() {\n    let o: Option<Vec<i64>> = vec_try_with_capacity()\n}\n",
            "E-CALL-ARITY",
            "vec_try_with_capacity",
        ),
        (
            "badarg",
            "fn f() {\n    let o: Option<Vec<i64>> = vec_try_with_capacity(8i64)\n}\n",
            "E-TYPE-MISMATCH",
            "vec_try_with_capacity 的容量",
        ),
        (
            "cs",
            "fn f() {\n    let cs = critical_section_enter()\n    let o: Option<Vec<i64>> = vec_try_with_capacity(1usize)\n    drop(cs)\n}\n",
            "E-CS-EFFECT",
            "vec_try_with_capacity",
        ),
        (
            "noalloc",
            "#[no_alloc]\nfn g() {\n    let o: Option<Vec<i64>> = vec_try_with_capacity(1usize)\n}\n",
            "E-UNSUPPORTED",
            "no_alloc",
        ),
        (
            "directmatch",
            "fn f() {\n    let n: i64 = match vec_try_with_capacity(4usize) {\n        Option::Some(v) => 1i64,\n        Option::None => 0i64,\n    }\n}\n",
            "E-INFER-AMBIGUOUS",
            "Option<Vec<T>>",
        ),
    ];
    for (tag, body, code, msg) in cases {
        check_bad(tag, body, code, msg);
    }
}
