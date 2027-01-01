//! GL-11c（GAP-30）：`hashmap_try_with_capacity(n) -> Option<HashMap<i64, i64>>`——可失败预分配（不 panic）。
//!
//! 覆盖：`Some` 成功路径（容量满足、len=0、insert/get/remove 正常）/ `n==0` 不分配；
//! `usize::MAX` 与 `2^60+1`（表容量增长越限）→ `Option::None` 不 panic；正常小容量仍 `Some`；
//! `Option<HashMap>` 的 drop 路径（循环 50 次 make+drop）；
//! 诊断边界：无上下文、错期望类型、非 i64 键（HashMap 第一刀）、arity、非 `usize` 容量、CS、`#[no_alloc]`、直接 `match`。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-htwc-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-htwc-home-{tag}"));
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
    let home = std::env::temp_dir().join(format!("lanc-htwc-home-{tag}"));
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

/// `Some` 成功路径：容量 ≥16、len=0；insert/get/remove 正常；`n==0` → cap=0 且可首次 insert。
#[test]
fn hashmap_try_with_capacity_some_and_zero() {
    let body = r#"
fn check_map(m: HashMap<i64, i64>) i64 {
    let mut h: HashMap<i64, i64> = m
    if hashmap_len(h) != 0usize { return 1i64 }
    if hashmap_capacity(h) < 16usize { return 2i64 }
    hashmap_insert(h, 1i64, 10i64)
    hashmap_insert(h, 2i64, 20i64)
    if hashmap_len(h) != 2usize { return 3i64 }
    if hashmap_get(h, 1i64) + hashmap_get(h, 2i64) != 30i64 { return 4i64 }
    if !hashmap_remove(h, 2i64) { return 5i64 }
    if hashmap_len(h) != 1usize { return 6i64 }
    return 0i64
}

fn check_zero(m: HashMap<i64, i64>) i64 {
    let mut h: HashMap<i64, i64> = m
    if hashmap_capacity(h) != 0usize { return 1i64 }
    hashmap_insert(h, 7i64, 70i64)
    if hashmap_get(h, 7i64) != 70i64 { return 2i64 }
    return 0i64
}

fn main() i64 {
    let o: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(16usize)
    let n: i64 = match o {
        Option::Some(m) => check_map(m),
        Option::None => 100i64,
    }
    if n != 0i64 { return n }
    let z: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(0usize)
    let nz: i64 = match z {
        Option::Some(m) => check_zero(m),
        Option::None => 100i64,
    }
    if nz != 0i64 { return 10i64 + nz }
    return 0i64
}
"#;
    run_ok("some", body);
}

/// `usize::MAX` 与 `2^60+1`（表容量增长越限）→ `Option::None`（不 panic）；小容量仍 `Some`。
#[test]
fn hashmap_try_with_capacity_overflow_is_none() {
    let body = r#"
fn main() i64 {
    let huge: usize = 18446744073709551615usize
    let o: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(huge)
    let n: i64 = match o {
        Option::Some(m) => 100i64,
        Option::None => 0i64,
    }
    if n != 0i64 { return 1i64 }
    let big: usize = 1152921504606846977usize
    let b: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(big)
    let nb: i64 = match b {
        Option::Some(m) => 100i64,
        Option::None => 0i64,
    }
    if nb != 0i64 { return 2i64 }
    let one: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(1usize)
    let cap: i64 = match one {
        Option::Some(m) => hashmap_capacity(m) as i64,
        Option::None => -1i64,
    }
    if cap < 1i64 { return 3i64 }
    return 0i64
}
"#;
    run_ok("overflow", body);
}

/// `Option<HashMap>` 的 drop 路径：循环 50 次 make + drop（Some/None 之外的基本析构不崩/不重复释放）。
#[test]
fn hashmap_try_with_capacity_drop_paths() {
    let body = r#"
fn make() Option<HashMap<i64, i64>> {
    return hashmap_try_with_capacity(4usize)
}

fn main() i64 {
    let mut i: i64 = 0
    while i < 50i64 {
        let o: Option<HashMap<i64, i64>> = make()
        drop(o)
        i += 1i64
    }
    return 0i64
}
"#;
    run_ok("drop", body);
}

/// 诊断边界：上下文缺失、期望类型不符、非 i64 键（第一刀）、arity、容量类型、CS、`#[no_alloc]`、直接 `match`。
#[test]
fn hashmap_try_with_capacity_boundaries() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "nocontext",
            "fn f() {\n    let o = hashmap_try_with_capacity(8usize)\n}\n",
            "E-INFER-AMBIGUOUS",
            "Option<HashMap<i64, i64>>",
        ),
        (
            "wrongexp",
            "fn f() {\n    let m: HashMap<i64, i64> = hashmap_try_with_capacity(8usize)\n}\n",
            "E-TYPE-MISMATCH",
            "Option<HashMap<i64, i64>>",
        ),
        (
            "wrongopt",
            "fn f() {\n    let o: Option<i64> = hashmap_try_with_capacity(8usize)\n}\n",
            "E-TYPE-MISMATCH",
            "Option<HashMap<i64, i64>>",
        ),
        (
            "badkey",
            "fn f() {\n    let o: Option<HashMap<u64, i64>> = hashmap_try_with_capacity(8usize)\n}\n",
            "E-UNSUPPORTED",
            "HashMap 第一刀",
        ),
        (
            "arity",
            "fn f() {\n    let o: Option<HashMap<i64, i64>> = hashmap_try_with_capacity()\n}\n",
            "E-CALL-ARITY",
            "hashmap_try_with_capacity",
        ),
        (
            "badarg",
            "fn f() {\n    let o: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(8i64)\n}\n",
            "E-TYPE-MISMATCH",
            "hashmap_try_with_capacity 的容量",
        ),
        (
            "cs",
            "fn f() {\n    let cs = critical_section_enter()\n    let o: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(1usize)\n    drop(cs)\n}\n",
            "E-CS-EFFECT",
            "hashmap_try_with_capacity",
        ),
        (
            "noalloc",
            "#[no_alloc]\nfn g() {\n    let o: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(1usize)\n}\n",
            "E-UNSUPPORTED",
            "no_alloc",
        ),
        (
            "directmatch",
            "fn f() {\n    let n: i64 = match hashmap_try_with_capacity(4usize) {\n        Option::Some(m) => 1i64,\n        Option::None => 0i64,\n    }\n}\n",
            "E-INFER-AMBIGUOUS",
            "Option<HashMap<i64, i64>>",
        ),
    ];
    for (tag, body, code, msg) in cases {
        check_bad(tag, body, code, msg);
    }
}
