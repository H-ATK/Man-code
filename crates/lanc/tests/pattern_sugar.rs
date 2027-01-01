//! GL-04f（GAP-19 条件 3）：`if let` / `while let`（模式糖；去糖为 `match`/`loop`）。
//!
//! - `if let P = e { then } [else ...]` → `match e { P => { then }, _ => { else } }`；
//! - `while let P = e { body }` → `loop { if let P = e { body } else { break } }`（每轮重求值 e）；
//! - 模式复用 `match` 单层模式（`_` / 枚举变体（含 owned 载荷绑定）/ 字面量）；
//! - `else if` / `else if let` 链与普通 `if` 同形。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-patsugar-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-patsugar-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_env(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn src_file(tag: &str, body: &str) -> PathBuf {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    p
}

fn run(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let p = src_file(tag, body);
    let home = target_home(tag);
    run_env(&home, &["--run", p.to_str().expect("utf8")])
}

fn check(tag: &str, body: &str) -> (Option<i32>, String, String) {
    let p = src_file(tag, body);
    let home = target_home(tag);
    run_env(&home, &["--check", p.to_str().expect("utf8")])
}

/// 正例：`if let Option::Some(x) = o { ... } else { ... }` 绑定并返回 42。
#[test]
fn if_let_binds_option_and_returns() {
    let (c, _, err) = run(
        "opt",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    if let Option::Some(x) = o {\n        return x + 2i64\n    } else {\n        return 0i64\n    }\n}\n",
    );
    assert_eq!(c, Some(42), "if let 应绑定 Some 载荷并返回 42：{err}");
}

/// 正例：`None` 走 else（无 else 时自然跳过 then）。
#[test]
fn if_let_none_takes_else_and_no_else_is_fine() {
    let (c, _, err) = run(
        "none",
        "fn main() i64 {\n    let o: Option<i64> = Option::None\n    if let Option::Some(x) = o {\n        return x\n    } else {\n        return 7i64\n    }\n}\n",
    );
    assert_eq!(c, Some(7), "None 应走 else 返回 7：{err}");
    let (c2, _, err2) = run(
        "noelse",
        "fn main() i64 {\n    let o: Option<i64> = Option::None\n    if let Option::Some(x) = o {\n        return x\n    }\n    return 3i64\n}\n",
    );
    assert_eq!(c2, Some(3), "无 else 的 None 应跳过 then：{err2}");
}

/// 正例：`else if` / `else if let` 链（字面量模式 + 变体模式）。
#[test]
fn if_let_else_if_chain() {
    let (c, _, err) = run(
        "chain",
        "fn main() i64 {\n    let x: i64 = 2i64\n    if let 1i64 = x {\n        return 10i64\n    } else if let 2i64 = x {\n        return 20i64\n    } else {\n        return 30i64\n    }\n}\n",
    );
    assert_eq!(c, Some(20), "else if let 链应命中第二个分支返回 20：{err}");
    let (c2, _, err2) = run(
        "chain_opt",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(5i64)\n    if let Option::Some(x) = o {\n        return x\n    } else if let 9i64 = 0i64 {\n        return 90i64\n    } else {\n        return 91i64\n    }\n}\n",
    );
    assert_eq!(c2, Some(5), "Option 分支应优先：{err2}");
}

/// 正例：自定义枚举变体绑定（i64 载荷）与 return/else。
#[test]
fn if_let_custom_enum_binding() {
    let (c, _, err) = run(
        "enum",
        "enum E {\n    A(i64),\n    B,\n}\n\nfn main() i64 {\n    let e: E = E::A(7i64)\n    if let E::A(v) = e {\n        return v\n    } else {\n        return 0i64\n    }\n}\n",
    );
    assert_eq!(c, Some(7), "自定义枚举绑定应返回 7：{err}");
}

/// 正例：owned 载荷绑定（String）可移动进函数（match 的移动/析构语义）。
#[test]
fn if_let_owned_payload_binding_moves() {
    let (c, _, err) = run(
        "owned",
        "fn take(s: String) i64 {\n    let _ = s\n    return 7i64\n}\n\nfn main() i64 {\n    let o: Option<String> = Option::Some(string_from(\"hi\"))\n    if let Option::Some(s) = o {\n        return take(s)\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(7), "owned 载荷绑定应可移动并返回 7：{err}");
}

/// 正例：`_` 通配模式对任意类型 scrutinee 合法（非枚举/非标量也可），且 then 执行。
#[test]
fn if_let_wildcard_accepts_any_scrutinee() {
    let (c, _, err) = run(
        "wild",
        "struct P {\n    a: i64,\n}\n\nfn main() i64 {\n    let p: P = P(1i64)\n    if let _ = p {\n        return 5i64\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(5), "`if let _ = p` 应合法并执行 then：{err}");
}

/// 正例：`while let` 每轮重求值 scrutinee，`Some` 累加直到 `None`（3+2+1+0=6）。
#[test]
fn while_let_sums_until_none() {
    let (c, _, err) = run(
        "while_sum",
        "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(3i64)\n    let mut sum: i64 = 0i64\n    while let Option::Some(v) = x {\n        sum = sum + v\n        if v > 0i64 {\n            x = Option::Some(v - 1i64)\n        } else {\n            x = Option::None\n        }\n    }\n    return sum\n}\n",
    );
    assert_eq!(c, Some(6), "while let 应累加 3+2+1+0=6：{err}");
}

/// 正例：`while let` 体内 `break`/`continue`（continue 回到循环头重新求值；break 出循环）。
#[test]
fn while_let_break_and_continue() {
    let (c, _, err) = run(
        "while_bc",
        "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(5i64)\n    let mut sum: i64 = 0i64\n    while let Option::Some(v) = x {\n        x = Option::None\n        sum = sum + v\n        if v > 3i64 {\n            continue\n        }\n        break\n    }\n    return sum\n}\n",
    );
    assert_eq!(c, Some(5), "continue 后 x=None 结束、sum=5：{err}");
}

/// 正例：嵌套 `if let`（内层用字面量模式）。
#[test]
fn nested_if_let() {
    let (c, _, err) = run(
        "nested",
        "enum E {\n    A(i64),\n    B,\n}\n\nfn main() i64 {\n    let e: E = E::A(4i64)\n    if let E::A(v) = e {\n        if let 4i64 = v {\n            return 44i64\n        }\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(44), "嵌套 if let 应返回 44：{err}");
}

/// 负例：枚举变体模式对非枚举 scrutinee → `E-TYPE-MISMATCH`。
#[test]
fn if_let_variant_pattern_on_scalar_is_rejected() {
    let (c, _, err) = check(
        "neg_scalar",
        "enum E {\n    A(i64),\n    B,\n}\n\nfn main() i64 {\n    if let E::A(v) = 1i64 {\n        return v\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "类型不匹配应报错：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应报 E-TYPE-MISMATCH：{err}"
    );
}

/// 负例：字面量模式对枚举 scrutinee → `E-TYPE-MISMATCH`。
#[test]
fn if_let_literal_pattern_on_enum_is_rejected() {
    let (c, _, err) = check(
        "neg_enum_lit",
        "enum E {\n    A,\n    B,\n}\n\nfn main() i64 {\n    let e: E = E::A\n    if let 1i64 = e {\n        return 1i64\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "枚举上用字面量模式应报错：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应报 E-TYPE-MISMATCH：{err}"
    );
}

/// 负例：变体模式绑定个数不对 → `E-CALL-ARITY`（复用 match 诊断）。
#[test]
fn if_let_wrong_binding_arity_is_rejected() {
    let (c, _, err) = check(
        "neg_arity",
        "enum E {\n    A(i64),\n    B,\n}\n\nfn main() i64 {\n    let e: E = E::A(1i64)\n    if let E::A(a, b) = e {\n        return a\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "绑定个数错应报错：{err}");
    assert!(err.contains("E-CALL-ARITY"), "应报 E-CALL-ARITY：{err}");
}

/// 负例：模式绑定只活在 then 块内——else 里用绑定名 / then 之后用绑定名 → `E-RESOLVE-UNDEFINED`。
#[test]
fn if_let_binding_scope_is_then_block_only() {
    let (c, _, err) = check(
        "neg_scope_else",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(1i64)\n    if let Option::Some(v) = o {\n        return v\n    } else {\n        return v\n    }\n}\n",
    );
    assert_eq!(c, Some(1), "else 里不应看见绑定 v：{err}");
    assert!(err.contains("E-RESOLVE-UNDEFINED"), "应报未定义：{err}");
    let (c2, _, err2) = check(
        "neg_scope_after",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(1i64)\n    if let Option::Some(v) = o {\n        let _ = v\n    }\n    return v\n}\n",
    );
    assert_eq!(c2, Some(1), "if let 之后不应看见绑定 v：{err2}");
    assert!(err2.contains("E-RESOLVE-UNDEFINED"), "应报未定义：{err2}");
}

/// 负例：`while let` 变体模式对非枚举 scrutinee → `E-TYPE-MISMATCH`。
#[test]
fn while_let_variant_pattern_on_scalar_is_rejected() {
    let (c, _, err) = check(
        "neg_while",
        "enum E {\n    A(i64),\n    B,\n}\n\nfn main() i64 {\n    while let E::A(v) = 1i64 {\n        let _ = v\n    }\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "while let 类型不匹配应报错：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "应报 E-TYPE-MISMATCH：{err}"
    );
}
