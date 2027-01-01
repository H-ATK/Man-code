//! GL-04f（GAP-19 条件 3）：`let <可反驳模式> = <expr> else { <发散块> }`。
//!
//! - 模式 = `match` 单层模式（`E::V(...)` 绑定的 i64/Copy 载荷 / 字面量）；成功时绑定进入**当前**作用域；
//! - 失败时执行 `else` 块，且 else 必须发散（`return`/`break`/`continue` 结尾或尾表达式 `!`）；
//! - v1 边界：owned 载荷绑定（String/Vec/Box）显式 `E-UNSUPPORTED`（用 `match`）；`mut` 可反驳模式不支持。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-letelse-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-letelse-home-{tag}"));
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

/// 正例：`Option::Some(x)` 命中后绑定 x 继续执行（40+2=42）。
#[test]
fn let_else_option_binds_and_continues() {
    let (c, _, err) = run(
        "opt",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let Option::Some(x) = o else {\n        return 0i64\n    }\n    return x + 2i64\n}\n",
    );
    assert_eq!(c, Some(42), "let ... else 命中应绑定 x 并继续：{err}");
}

/// 正例：`None` 走 else（发散 `return`）。
#[test]
fn let_else_none_takes_else() {
    let (c, _, err) = run(
        "none",
        "fn main() i64 {\n    let o: Option<i64> = Option::None\n    let Option::Some(x) = o else {\n        return 7i64\n    }\n    return x\n}\n",
    );
    assert_eq!(c, Some(7), "None 应走 else 返回 7：{err}");
}

/// 正例：自定义枚举变体绑定 + 整数字面量模式。
#[test]
fn let_else_custom_enum_and_literal() {
    let (c, _, err) = run(
        "enum",
        "enum E {\n    A(i64),\n    B,\n}\n\nfn main() i64 {\n    let e: E = E::A(9i64)\n    let E::A(v) = e else {\n        return 0i64\n    }\n    return v\n}\n",
    );
    assert_eq!(c, Some(9), "自定义枚举 let ... else 应绑定 v=9：{err}");
    let (c2, _, err2) = run(
        "lit",
        "fn main() i64 {\n    let x: i64 = 5i64\n    let 5i64 = x else {\n        return 0i64\n    }\n    return 7i64\n}\n",
    );
    assert_eq!(c2, Some(7), "整数字面量模式命中应继续返回 7：{err2}");
}

/// 正例：bool / char 字面量模式（`else` 用 `return` 发散）。
#[test]
fn let_else_bool_and_char_literals() {
    let (c, _, err) = run(
        "bool",
        "fn main() i64 {\n    let b: bool = true\n    let true = b else {\n        return 1i64\n    }\n    return 2i64\n}\n",
    );
    assert_eq!(c, Some(2), "bool 字面量模式命中应返回 2：{err}");
    let (c2, _, err2) = run(
        "char",
        "fn main() i64 {\n    let ch: char = 'x'\n    let 'x' = ch else {\n        return 0i64\n    }\n    return 5i64\n}\n",
    );
    assert_eq!(c2, Some(5), "char 字面量模式命中应返回 5：{err2}");
}

/// 正例：绑定在当前作用域后续语句可见。
#[test]
fn let_else_binding_is_visible_after_statement() {
    let (c, _, err) = run(
        "after",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(5i64)\n    let Option::Some(x) = o else {\n        return 0i64\n    }\n    let y: i64 = x + 1i64\n    return y\n}\n",
    );
    assert_eq!(c, Some(6), "绑定 x 应在其后语句可见：{err}");
}

/// 正例：`else { break }` 在 `loop` 里（用 let-else 当消费式循环）。累加 3+2+1+0=6。
#[test]
fn let_else_break_in_loop() {
    let (c, _, err) = run(
        "loopbreak",
        "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(3i64)\n    let mut sum: i64 = 0i64\n    loop {\n        let Option::Some(v) = x else { break }\n        sum = sum + v\n        if v > 0i64 {\n            x = Option::Some(v - 1i64)\n        } else {\n            x = Option::None\n        }\n    }\n    return sum\n}\n",
    );
    assert_eq!(c, Some(6), "else {{ break }} 应出循环，sum=6：{err}");
}

/// 负例：else 块不发散 → `E-TYPE-MISMATCH`。
#[test]
fn let_else_else_must_diverge() {
    let (c, _, err) = check(
        "neg_diverge",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(1i64)\n    let Option::Some(x) = o else {\n    }\n    return x\n}\n",
    );
    assert_eq!(c, Some(1), "else 不发散应报错：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH") && err.contains("必须发散"),
        "应报 else 必须发散：{err}"
    );
}

/// 负例：else 里看不到绑定（作用域）→ `E-RESOLVE-UNDEFINED`。
#[test]
fn let_else_binding_not_visible_in_else() {
    let (c, _, err) = check(
        "neg_scope",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(1i64)\n    let Option::Some(x) = o else {\n        return x\n    }\n    return x\n}\n",
    );
    assert_eq!(c, Some(1), "else 里不应看见绑定 x：{err}");
    assert!(err.contains("E-RESOLVE-UNDEFINED"), "应报未定义：{err}");
}

/// 负例：owned 载荷绑定（String）在 let-else v1 显式拒绝 → `E-UNSUPPORTED`。
#[test]
fn let_else_owned_payload_binding_is_rejected() {
    let (c, _, err) = check(
        "neg_owned",
        "fn main() i64 {\n    let o: Option<String> = Option::Some(string_from(\"hi\"))\n    let Option::Some(s) = o else {\n        return 0i64\n    }\n    let _ = s\n    return 1i64\n}\n",
    );
    assert_eq!(c, Some(1), "owned 载荷绑定应显式拒绝：{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("owned"),
        "应报 E-UNSUPPORTED（owned 载荷）：{err}"
    );
}

/// 负例：绑定个数不对 → `E-CALL-ARITY`；变体模式对非枚举 → `E-TYPE-MISMATCH`。
#[test]
fn let_else_pattern_errors_reuse_match_diagnostics() {
    let (c, _, err) = check(
        "neg_arity",
        "enum E {\n    A(i64),\n    B,\n}\n\nfn main() i64 {\n    let e: E = E::A(1i64)\n    let E::A(a, b) = e else {\n        return 0i64\n    }\n    return a\n}\n",
    );
    assert_eq!(c, Some(1), "绑定个数错应报错：{err}");
    assert!(err.contains("E-CALL-ARITY"), "应报 E-CALL-ARITY：{err}");
    let (c2, _, err2) = check(
        "neg_scalar",
        "enum E {\n    A(i64),\n    B,\n}\n\nfn main() i64 {\n    let E::A(v) = 1i64 else {\n        return 0i64\n    }\n    return v\n}\n",
    );
    assert_eq!(c2, Some(1), "枚举模式对非枚举应报错：{err2}");
    assert!(
        err2.contains("E-TYPE-MISMATCH"),
        "应报 E-TYPE-MISMATCH：{err2}"
    );
}

/// 负例：可反驳 `let` 缺 `else` → 语法错误（`E-PARSE-TOKEN`）。
#[test]
fn let_else_missing_else_is_rejected() {
    let (c, _, err) = check(
        "neg_noelse",
        "fn main() i64 {\n    let o: Option<i64> = Option::Some(1i64)\n    let Option::Some(x) = o\n    return x\n}\n",
    );
    assert_eq!(c, Some(1), "可反驳 let 缺 else 应报错：{err}");
    assert!(err.contains("E-PARSE"), "应报解析错误：{err}");
}
