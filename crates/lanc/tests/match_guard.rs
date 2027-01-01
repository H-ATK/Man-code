//! 2027-01-02 GL-04f：`match` 守卫 v1——`pat if cond => body`。
//!
//! v1 范围：标量字面量（整数/bool/char）与 `_` 分支，以及 Copy/no-drop 枚举变体（含 Copy 载荷绑定）守卫；
//! 模式命中后守卫为 false 继续按顺序尝试后续分支（同值字面量/同变体/后续 `_`/兜底）；守卫类型必须 bool；
//! 守卫 `_` 与守卫变体不算穷尽覆盖（穷尽性仍需无守卫分支）。需要析构的临时被匹配值（如含 String 的 enum）
//! 或任一分支绑定需析构载荷显式 `E-UNSUPPORTED`；局部变量且只用 `_`/Copy 载荷时可用（不消费）。
//! `if let P = e if cond` / `while let P = e if cond` 同样支持
//! （守卫 false 走 else / 退出循环）；`let ... else` 守卫支持（2027-01-02，守卫可读模式绑定，
//! false 走 else，运行期/常量同语义）。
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
fn enum_match_guards_run_and_const() {
    const SRC: &str = r#"
enum E { A, B(i64), C(i64, i64) }
fn pick(e: E, flag: bool) i64 {
    return match e {
        E::A if flag => 10i64,
        E::A => 20i64,
        E::B(x) if x > 0i64 => x,
        E::B(x) if x < 0i64 => x + 100i64,
        E::B(_) => 0i64,
        E::C(a, b) if a == b => a + b,
        E::C(a, _) => a,
    }
}
fn pref(e: &E, flag: bool) i64 {
    return match e {
        E::A if flag => 1i64,
        E::A => 2i64,
        E::B(x) if x > 0i64 => x,
        E::B(_) => 0i64,
        E::C(a, _) => a,
    }
}
const EC: E = E::B(5i64)
const X: i64 = match EC {
    E::B(x) if x > 0i64 => x,
    _ => 0i64,
}
const _: () = assert(X == 5i64)
fn main() i64 {
    if pick(E::A, true) != 10i64 { return 1i64 }
    if pick(E::A, false) != 20i64 { return 2i64 }
    if pick(E::B(5i64), false) != 5i64 { return 3i64 }
    if pick(E::B(-3i64), false) != 97i64 { return 4i64 }
    if pick(E::B(0i64), false) != 0i64 { return 5i64 }
    if pick(E::C(2i64, 2i64), false) != 4i64 { return 6i64 }
    if pick(E::C(2i64, 3i64), false) != 2i64 { return 7i64 }
    if pref(&E::A, true) != 1i64 { return 8i64 }
    if pref(&E::A, false) != 2i64 { return 9i64 }
    if pref(&E::B(7i64), false) != 7i64 { return 10i64 }
    if pref(&E::C(9i64, 0i64), false) != 9i64 { return 11i64 }
    if X != 5i64 { return 12i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("enum", SRC, false);
    assert_eq!(
        c,
        Some(0),
        "枚举 Copy/no-drop 守卫（含前缀 &e 与 const）应 exit 0：{out}{err}"
    );
}

#[test]
fn if_let_and_while_let_guards_run_and_const() {
    const SRC: &str = r#"
enum E { A, B(i64) }
fn main() i64 {
    let mut sum = 0i64
    let e1 = E::B(5i64)
    if let E::B(x) = e1 if x > 0i64 {
        sum += x
    } else {
        return 1i64
    }
    let e2 = E::B(-1i64)
    if let E::B(x) = e2 if x > 0i64 {
        return 2i64
    } else {
        sum += 1i64
    }
    if sum != 6i64 { return 3i64 }

    let mut count = 0i64
    if let 1i64 = 1i64 if count == 0i64 {
        count += 1i64
    } else {
        return 4i64
    }
    if let 2i64 = 1i64 if true {
        return 5i64
    } else {
        count += 10i64
    }
    if count != 11i64 { return 6i64 }

    while let 1i64 = 1i64 if count < 13i64 {
        count += 1i64
    }
    if count != 13i64 { return 7i64 }

    let mut k = 0i64
    while let E::B(_) = E::B(1i64) if k < 2i64 {
        k += 1i64
    }
    if k != 2i64 { return 8i64 }
    return 0i64
}

const fn wl(limit: i64) i64 {
    let mut k = 0i64
    while let 1i64 = 1i64 if k < limit {
        k += 1i64
    }
    return k
}
const fn ifl(flag: bool) i64 {
    let mut r = 0i64
    if let 1i64 = 1i64 if flag {
        r = 10i64
    } else {
        r = 20i64
    }
    return r
}
const _: () = assert(wl(3i64) == 3i64)
const _: () = assert(ifl(true) == 10i64)
const _: () = assert(ifl(false) == 20i64)
"#;
    let (c, out, err) = run("iflet", SRC, false);
    assert_eq!(
        c,
        Some(0),
        "if let / while let 守卫（运行期与 const fn）应 exit 0：{out}{err}"
    );
}

#[test]
fn let_else_guards_run_and_const() {
    const SRC: &str = r#"
enum E { A, B(i64) }

fn pick(e: E, flag: bool) i64 {
    let E::B(x) = e if x > 0i64 && flag else { return 7i64 }
    return x
}

fn scalar(n: i64, flag: bool) i64 {
    let 1i64 = n if flag else { return 9i64 }
    return n
}

fn bind_in_guard(n: i64) i64 {
    let mut sum = 0i64
    loop {
        let E::B(x) = E::B(n) if x > 0i64 else {
            sum += 100i64
            break
        }
        sum += x
        break
    }
    return sum
}

const fn cfast(e: E, flag: bool) i64 {
    let E::B(x) = e if x > 0i64 && flag else { return 7i64 }
    return x
}

const fn cscalar(n: i64, flag: bool) i64 {
    let 1i64 = n if flag else { return 9i64 }
    return n
}

const CA: i64 = cfast(E::B(3i64), true)
const CB: i64 = cfast(E::B(3i64), false)
const CC: i64 = cfast(E::A, true)
const CD: i64 = cscalar(1i64, true)
const CE: i64 = cscalar(1i64, false)
const _: () = assert(CA == 3i64)
const _: () = assert(CB == 7i64)
const _: () = assert(CC == 7i64)
const _: () = assert(CD == 1i64)
const _: () = assert(CE == 9i64)

fn main() i64 {
    if pick(E::B(5i64), true) != 5i64 { return 1i64 }
    if pick(E::B(5i64), false) != 7i64 { return 2i64 }
    if pick(E::B(-2i64), true) != 7i64 { return 3i64 }
    if pick(E::A, true) != 7i64 { return 4i64 }
    if scalar(1i64, true) != 1i64 { return 5i64 }
    if scalar(1i64, false) != 9i64 { return 6i64 }
    if scalar(2i64, true) != 9i64 { return 7i64 }
    if bind_in_guard(4i64) != 4i64 { return 8i64 }
    if bind_in_guard(-4i64) != 100i64 { return 9i64 }
    if CA != 3i64 || CB != 7i64 || CC != 7i64 || CD != 1i64 || CE != 9i64 { return 10i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("letelse", SRC, false);
    assert_eq!(
        c,
        Some(0),
        "let ... else 守卫（运行期与 const fn，含绑定/守卫 false/模式不匹配）应 exit 0：{out}{err}"
    );
}

#[test]
fn drop_enum_local_guards_preserve_value_run() {
    const SRC: &str = r#"
enum E { A, B(String) }

fn score(e: E, flag: bool) i64 {
    let v: i64 = match e {
        E::A if flag => 10i64,
        E::A => 20i64,
        E::B(_) if flag => 30i64,
        E::B(_) => 40i64,
    }
    let n: i64 = match e {
        E::A => 0i64,
        E::B(s) => string_len(s) as i64,
    }
    return v + n
}

fn ifcheck(e: E, flag: bool) i64 {
    let mut r = 0i64
    if let E::A = e if flag { r = 100i64 } else { r = 1i64 }
    let n: i64 = match e {
        E::A => 0i64,
        E::B(s) => string_len(s) as i64,
    }
    return r + n
}

fn check_tmp(e: E, flag: bool) i64 {
    let tmp = e
    let v: i64 = match tmp {
        E::A if flag => 5i64,
        E::A => 6i64,
        E::B(_) if flag => 7i64,
        E::B(_) => 8i64,
    }
    let n: i64 = match tmp {
        E::A => 0i64,
        E::B(s) => string_len(s) as i64,
    }
    return v + n
}

fn main() i64 {
    if score(E::A, true) != 10i64 { return 1i64 }
    if score(E::A, false) != 20i64 { return 2i64 }
    if score(E::B(string_from("abcd")), true) != 34i64 { return 3i64 }
    if score(E::B(string_from("abcd")), false) != 44i64 { return 4i64 }
    if ifcheck(E::A, true) != 100i64 { return 5i64 }
    if ifcheck(E::B(string_from("xyz")), false) != 4i64 { return 6i64 }
    if ifcheck(E::B(string_from("xyz")), true) != 4i64 { return 7i64 }
    if check_tmp(E::B(string_from("mn")), true) != 9i64 { return 8i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("drop_local", SRC, false);
    assert_eq!(
        c,
        Some(0),
        "局部含堆枚举守卫（match/if let，含同名 tmp 局部）应保留值并 exit 0：{out}{err}"
    );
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
            "enum_guard_needs_drop_unsupported",
            "enum E { A, B(String) }\nfn main() i64 { return match E::A { E::A if true => 1i64, _ => 0i64 } }\n".to_string(),
            "E-UNSUPPORTED",
            "带守卫的枚举 `match` 暂不支持需要析构的临时被匹配值",
        ),
        (
            "enum_guard_drop_with_other_owned_binding",
            "enum E { A, B(String) }\nfn main() i64 { let e: E = E::A\n return match e { E::A if true => 1i64, E::B(s) => string_len(s) as i64, _ => 0i64 } }\n".to_string(),
            "E-UNSUPPORTED",
            "带守卫的枚举 `match` 暂不支持需要析构的临时被匹配值",
        ),
        (
            "enum_guard_owned_binding_unsupported",
            "enum E { A(String) }\nfn main() i64 { let e: E = E::A(string_from(\"x\"))\n return match &e { E::A(x) if true => string_len(x) as i64, _ => 0i64 } }\n".to_string(),
            "E-UNSUPPORTED",
            "带守卫的枚举 `match` 暂不支持绑定 owned/非 Copy 载荷",
        ),
        (
            "let_else_non_bool_guard",
            "fn main() i64 { let 1i64 = 1i64 if 1i64 else { return 0i64 }\n return 0i64 }\n".to_string(),
            "E-TYPE-MISMATCH",
            "`let ... else` 守卫",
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
