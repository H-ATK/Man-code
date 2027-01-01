//! GL-04f（GAP-19 条件 1）：`@` 插值规范表现状校准的缺口测试。
//!
//! 覆盖已有实现但此前无定向测试的边界：
//! - `@` 在字符串字面量外 → `E-PARSE-EXPR`；
//! - `@@` 转义与插值混用（`@@` → 字面 `@`，不只是 `@@` 单独出现）；
//! - `@name` 只接受裸标识符、`@{expr}` 接受任意表达式（含字段/算术）；
//! - `@{}` 空 / 尾部裸 `@` → `E-PARSE-EXPR`；
//! - 不支持类型（`char` / `String` / `&String`）→ `E-FORMAT-TYPE`（`Display`/格式说明符未实现，见 13 §13.3.7 规范表）。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-atfmt-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-atfmt-home-{tag}"));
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

/// `@` 在字符串字面量外 → 语法错误 `E-PARSE-EXPR`。
#[test]
fn at_sign_outside_string_is_parse_error() {
    let (c, _, err) = check(
        "outside",
        "fn main() i64 {\n    let x = @\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(1), "字符串外 `@` 应报错：{err}");
    assert!(err.contains("E-PARSE-EXPR"), "应报 E-PARSE-EXPR：{err}");
}

/// `@@` 转义与插值混用：`"a@@b=@x"` → `a@b=<x>`（`@@` 只是字面 `@`，不吞掉后面的插值）。
#[test]
fn double_at_escape_mixed_with_interpolation_prints_literal_at() {
    let (c, out, err) = run(
        "escapemix",
        "fn main() i64 {\n    let x: i64 = 5i64\n    print(\"a@@b=@x\\n\")\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    assert!(
        out.contains("a@b=5"),
        "stdout 应为 `a@b=5`：out={out:?} err={err:?}"
    );
}

/// `@name` = 裸标识符；`@{expr}` = 任意表达式（字段/算术）。
#[test]
fn at_name_ident_and_at_brace_expressions() {
    let (c, out, err) = run(
        "exprs",
        "struct P {\n    a: i64,\n}\n\nfn main() i64 {\n    let v: i64 = 7i64\n    let p: P = P(3i64)\n    print(\"n=@v m=@{p.a} sum=@{1i64 + 2i64}\\n\")\n    return 0i64\n}\n",
    );
    assert_eq!(c, Some(0), "程序应成功：{out}{err}");
    assert!(
        out.contains("n=7 m=3 sum=3"),
        "stdout 应为 `n=7 m=3 sum=3`：out={out:?} err={err:?}"
    );
}

/// `@{}` 空 / 尾部裸 `@` → `E-PARSE-EXPR`（不静默输出空/吞掉）。
#[test]
fn empty_brace_and_trailing_at_are_parse_errors() {
    for (tag, fmt) in [("emptybrace", "x=@{}\\n"), ("trailat", "x=@\\n")] {
        let body = format!("fn main() i64 {{\n    print(\"{fmt}\")\n    return 0i64\n}}\n");
        let (c, _, err) = check(tag, &body);
        assert_eq!(c, Some(1), "[{tag}] 应报错：{err}");
        assert!(
            err.contains("E-PARSE-EXPR"),
            "[{tag}] 应报 E-PARSE-EXPR：{err}"
        );
    }
}

/// 不支持的插值类型：`char` / `String` / `&String` → `E-FORMAT-TYPE`（`Display` 未实现）。
#[test]
fn at_brace_rejects_char_string_and_ref_string() {
    let cases = [
        (
            "char",
            "fn main() i64 {\n    let c: char = 'a'\n    print(\"v=@{c}\\n\")\n    return 0i64\n}\n",
        ),
        (
            "string",
            "fn main() i64 {\n    let s: String = string_from(\"hi\")\n    print(\"v=@{s}\\n\")\n    return 0i64\n}\n",
        ),
        (
            "refstring",
            "fn main() i64 {\n    let s: String = string_from(\"hi\")\n    let r: &String = &s\n    print(\"v=@{r}\\n\")\n    return 0i64\n}\n",
        ),
    ];
    for (tag, body) in cases {
        let (c, _, err) = check(tag, body);
        assert_eq!(c, Some(1), "[{tag}] 应报错：{err}");
        assert!(
            err.contains("E-FORMAT-TYPE"),
            "[{tag}] 应报 E-FORMAT-TYPE：{err}"
        );
    }
}
