//! 2027-01-02 GL-04f：`match` 守卫 v1——`pat if cond => body`。
//!
//! v1 范围：标量字面量（整数/bool/char）与 `_` 分支的守卫；模式命中后守卫为 false 继续按顺序尝试
//! 后续分支（同值字面量/后续 `_`/兜底）；守卫类型必须 bool；守卫 `_` 不算兜底（穷尽性仍需无守卫 `_`）。
//! 枚举/绑定模式守卫本切片显式 `E-UNSUPPORTED`；`if let`/`while let`/`let ... else` 守卫后续。
//! 运行期与常量求值（`const`/`const fn`）同语义（`eval_const_match`）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-match-guard-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run(tag: &str, body: &str, check_only: bool) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-match-guard-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args([
            if check_only { "--check" } else { "--run" },
            p.to_str().expect("utf8"),
        ])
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

#[test]
fn literal_match_guards_run_and_fallthrough() {
    const SRC: &str = r#"
fn pick(x: i64, flag: bool) i64 {
    return match x {
        0i64 if flag => 10i64,
        0i64 => 20i64,
        1i64 if flag => 30i64,
        1i64 if !flag => 40i64,
        1i64 => 50i64,
        _ if flag => 60i64,
        _ => 70i64,
    }
}

fn main() i64 {
    if pick(0i64, true) != 10i64 { return 1i64 }
    if pick(0i64, false) != 20i64 { return 2i64 }
    if pick(1i64, true) != 30i64 { return 3i64 }
    if pick(1i64, false) != 40i64 { return 4i64 }
    if pick(2i64, true) != 60i64 { return 5i64 }
    if pick(2i64, false) != 70i64 { return 6i64 }

    let b = match true {
        true if false => 1i64,
        true => 2i64,
        false if true => 3i64,
        _ => 4i64,
    }
    if b != 2i64 { return 7i64 }

    let c = match 'b' {
        'a' if true => 1i64,
        'b' if false => 2i64,
        'b' => 3i64,
        _ => 4i64,
    }
    if c != 3i64 { return 8i64 }

    let mut i = 0i64
    let mut sum = 0i64
    while i < 5i64 {
        sum += match i {
            0i64 if i == 0i64 => 10i64,
            0i64 => 20i64,
            2i64 if sum > 0i64 => 30i64,
            _ => 1i64,
        }
        i += 1i64
    }
    if sum != 43i64 { return 9i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", SRC, false);
    assert_eq!(c, Some(0), "match 守卫运行应 exit 0：{out}{err}");
}

#[test]
fn const_match_guards() {
    const SRC: &str = r#"
const FLAG: bool = false
const A: i64 = match 0i64 {
    0i64 if FLAG => 10i64,
    0i64 => 20i64,
    _ => 30i64,
}
const B: i64 = match 0i64 {
    0i64 if true => 10i64,
    0i64 => 20i64,
    _ => 30i64,
}
const _: () = assert(A == 20i64)
const _: () = assert(B == 10i64)
const fn cfast(x: i64, g: bool) i64 {
    return match x {
        0i64 if g => 7i64,
        0i64 => 8i64,
        _ => 9i64,
    }
}
const C: i64 = cfast(0i64, false)
const _: () = assert(C == 8i64)
fn main() i64 {
    if A != 20i64 || B != 10i64 || C != 8i64 { return 1i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("const", SRC, false);
    assert_eq!(c, Some(0), "const/const fn 守卫应同语义：{out}{err}");
}

#[test]
fn guard_diagnostics_and_boundaries() {
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "non_bool",
            "fn main() i64 { return match 0i64 { 0i64 if 1i64 => 1i64, _ => 0i64 } }\n".to_string(),
            "E-TYPE-MISMATCH",
            "match 守卫",
        ),
        (
            "guarded_wild_not_exhaustive",
            "fn main() i64 { return match 0i64 { 0i64 => 1i64, _ if true => 2i64 } }\n".to_string(),
            "E-MATCH-NON-EXHAUSTIVE",
            "`match` 的字面量模式必须带 `_ => ...` 兜底",
        ),
        (
            "enum_guard_unsupported",
            "enum E { A, B }\nfn main() i64 { let e: E = E::A\n return match e { E::A if true => 1i64, _ => 0i64 } }\n".to_string(),
            "E-UNSUPPORTED",
            "带守卫的 `match` v1 仅支持标量字面量",
        ),
        (
            "binding_guard_unsupported",
            "fn main() i64 { let o: Option<i64> = Option::Some(1i64)\n return match o { Option::Some(x) if x > 0i64 => 1i64, _ => 0i64 } }\n".to_string(),
            "E-UNSUPPORTED",
            "带守卫的 `match` v1 仅支持标量字面量",
        ),
    ];
    for (tag, text, code, needle) in cases {
        let (c, _out, err) = run(tag, &text, true);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}
