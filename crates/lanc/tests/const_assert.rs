//! GL-11a 主线 R7（2026-12-19）：编译期断言 `const _: () = assert(cond)`。
//!
//! 覆盖：
//! - `const _` 匿名常量（可重复、不进入名字表、不生成运行期代码）+ `assert(cond)` 在常量求值里判定；
//! - 条件方言：整数/浮点/char/bool 常量运算与比较、`const` 引用、逻辑/位/移位、`as` 转换、`!`；
//! - 失败诊断：`E-ASSERT-FAILED`（专用码，不是 `E-UNSUPPORTED`），消息带 `const` 名与原因；
//! - 边界：条件非 bool → `E-TYPE-MISMATCH`；消息必须是常量 `&str`（false 时求值）；
//!   `assert_eq`/`assert_ne` 支持标量/`&str`/固定数组/元组/struct（含位域物理成员、嵌套/零初始化）/枚举（标签+载荷字段）；
//!   切片/Vec/String 不做；
//!   函数调用/除零 → `E-UNSUPPORTED`（常量求值边界）；
//!   命名常量重复仍 `E-RESOLVE-DUPLICATE`（匿名豁免不外溢）；`const _: () = 5` 类型错。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-const-assert-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-const-assert-home-{tag}"));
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

const OK_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const A: i64 = 3i64
const FLAG: bool = 3i64 > 2i64
const _: () = assert(A * 3i64 == 9i64)
const _: () = assert(1i64 < 2i64)
const _: () = assert(true && !false)
const _: () = assert('a' < 'b')
const _: () = assert(1.5f64 * 2.0f64 == 3.0f64)
const _: () = assert((1i64 << 3i64) == 8i64)
const _: () = assert(7i64 % 4i64 == 3i64)
const _: () = assert((255u8 as i64) == 255i64)
const _: () = assert(FLAG)
const _: () = assert(2.0f64 == 1.5f64 + 0.5f64)
const _: () = assert(false || true)
const CHECK: () = assert(2i64 + 2i64 == 4i64)
const _: () = assert(2i64 + 2i64 == 4i64, "算术")
const MSG: &str = "常量消息"
const _: () = assert(true, MSG)
const _: () = assert_eq(1i64 + 1i64, 2i64)
const _: () = assert_eq('a', 'a')
const _: () = assert_eq(1.5f64, 1.5f64)
const _: () = assert_eq("ab", "ab", "str")
const _: () = assert_ne(1i64, 2i64, "neq")
const EQ_MSG: &str = "eq 常量消息"
const _: () = assert_eq("x", "x", EQ_MSG)
const ARR_EQ: [i64; 2] = [1i64, 2i64]
const _: () = assert_eq(ARR_EQ, [1i64, 2i64], "arr")
const _: () = assert_ne([1i64, 2i64], [1i64, 3i64])
const ZARR: [u8; 2] = [0u8; 2]
const _: () = assert_eq(ZARR, [0u8, 0u8], "zero arr")
const fn cfast(x: i64) i64 {
    assert_eq(x, x, "self")
    assert_ne(x, x + 1i64, "diff")
    return x
}
const _: () = assert_eq(cfast(3i64), 3i64)

fn main() i64 {
    return 0i64
}
"#;

#[test]
fn const_asserts_compile_and_run() {
    let src = source("const_assert_ok.man", OK_SRC);
    let home = target_home("ok");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "编译期断言不生成运行期代码，--run 应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_asserts_struct_tuples_and_arrays() {
    const SRC: &str = r#"
struct P { x: i64, y: i64 }
struct Q { p: P, t: (u8, i64), a: [i64; 2] }
const _: () = assert_eq(P(1i64, 2i64), P(1i64, 2i64))
const _: () = assert_ne(P(1i64, 2i64), P(1i64, 3i64))
const _: () = assert_eq((1i64, 2i64), (1i64, 2i64))
const _: () = assert_ne((1i64, 2i64), (2i64, 2i64))
const _: () = assert_eq(Q(P(1i64, 2i64), (3u8, 4i64), [5i64, 6i64]), Q(P(1i64, 2i64), (3u8, 4i64), [5i64, 6i64]))
const _: () = assert_eq([P(1i64, 2i64), P(3i64, 4i64)], [P(1i64, 2i64), P(3i64, 4i64)])
const _: () = assert_ne([P(1i64, 2i64)], [P(1i64, 9i64)])
fn main() i64 {
    return 0i64
}
"#;
    let src = source("const_assert_agg.man", SRC);
    let home = target_home("agg");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "聚合常量断言应 --check 通过：{out}{err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "聚合常量断言 --run 应返回 0：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_asserts_enums_and_payloads() {
    const SRC: &str = r#"
enum E { A, B(i64), C(i64, bool) }
enum K { X, Y(i64) }
struct S { k: K, n: i64 }
struct B { a: u8 : 3, b: u8 : 5 }
struct C { x: i64, f: B }
const _: () = assert_eq(E::B(1i64), E::B(1i64))
const _: () = assert_ne(E::A, E::B(1i64))
const _: () = assert_eq(E::C(1i64, true), E::C(1i64, true))
const _: () = assert_eq(S(K::Y(3i64), 4i64), S(K::Y(3i64), 4i64))
const _: () = assert_ne(K::X, K::Y(3i64))
const _: () = assert_eq(B(1u8, 2u8), B(1u8, 2u8))
const _: () = assert_ne(B(1u8, 2u8), B(1u8, 3u8))
const _: () = assert_eq(C(9i64, B(1u8, 2u8)), C(9i64, B(1u8, 2u8)))
fn main() i64 {
    return 0i64
}
"#;
    let src = source("const_assert_enum.man", SRC);
    let home = target_home("enum");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "枚举常量断言应 --check 通过：{out}{err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "枚举常量断言 --run 应返回 0：{out}{err}");

    const FAIL: &str = r#"
enum E { A, B(i64), C(i64, bool) }
const _: () = assert_eq(E::C(1i64, true), E::C(2i64, true))
fn main() i64 {
    return 0i64
}
"#;
    let fail = source("const_assert_enum_fail.man", FAIL);
    let (exit, _out, err) = run_in(&home, &["--check", fail.to_str().expect("utf8")]);
    assert_eq!(exit, Some(1), "不同的枚举载荷应断言失败：{err}");
    assert!(
        err.contains("E-ASSERT-FAILED") && err.contains("两值不相等"),
        "应报 E-ASSERT-FAILED：{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn const_assert_failures_use_dedicated_diagnostic() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "false_literal.man",
            "const _: () = assert(1i64 + 1i64 == 3i64)\nfn main() i64 {\n    return 0i64\n}\n",
            "`const _` 的编译期断言失败",
        ),
        (
            "const_ref_false.man",
            "const N: i64 = 3i64\nconst _: () = assert(N > 5i64)\nfn main() i64 {\n    return 0i64\n}\n",
            "`const _` 的编译期断言失败",
        ),
        (
            "named_false.man",
            "const CHECK: () = assert(false)\nfn main() i64 {\n    return 0i64\n}\n",
            "`const CHECK` 的编译期断言失败",
        ),
        (
            "second_assert_false.man",
            "const _: () = assert(true)\nconst _: () = assert(2i64 * 3i64 == 5i64)\nfn main() i64 {\n    return 0i64\n}\n",
            "`const _` 的编译期断言失败",
        ),
        (
            "message_false.man",
            "const _: () = assert(1i64 == 2i64, \"自定义失败消息\")\nfn main() i64 {\n    return 0i64\n}\n",
            "自定义失败消息",
        ),
        (
            "eq_failure.man",
            "const _: () = assert_eq(1i64, 2i64, \"eq 自定义消息\")\nfn main() i64 {\n    return 0i64\n}\n",
            "eq 自定义消息",
        ),
        (
            "ne_failure.man",
            "const _: () = assert_ne(3i64, 3i64)\nfn main() i64 {\n    return 0i64\n}\n",
            "两值相等",
        ),
        (
            "array_eq_failure.man",
            "const _: () = assert_eq([1i64, 2i64], [1i64, 3i64], \"数组不相等\")\nfn main() i64 {\n    return 0i64\n}\n",
            "数组不相等",
        ),
        (
            "struct_eq_failure.man",
            "struct P { x: i64, y: i64 }\nconst _: () = assert_eq(P(1i64, 2i64), P(1i64, 3i64), \"struct 不相等\")\nfn main() i64 {\n    return 0i64\n}\n",
            "struct 不相等",
        ),
    ];
    for (name, text, needle) in cases {
        let src = source(name, text);
        let home = target_home("fail");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应编译失败（exit 1）：{err}");
        assert!(
            err.contains("E-ASSERT-FAILED"),
            "{name} 应报专用码 E-ASSERT-FAILED：{err}"
        );
        assert!(
            !err.contains("E-UNSUPPORTED"),
            "{name} 不应把断言失败报成 E-UNSUPPORTED：{err}"
        );
        assert!(
            err.contains(needle) && err.contains("编译期断言失败"),
            "{name} 消息应含「{needle}」与「编译期断言失败」：{err}"
        );
    }
}

#[test]
fn const_assert_boundaries_are_checked() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "non_bool_cond.man",
            "const _: () = assert(1i64 + 2i64)\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`assert` 的条件",
        ),
        (
            "zero_cond.man",
            "const _: () = assert(0i64)\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`assert` 的条件",
        ),
        (
            "nonconstant_message.man",
            "fn msg() String {\n    return string_from(\"x\")\n}\nconst _: () = assert(1i64 == 2i64, &msg())\nfn main() i64 {\n    return 0i64\n}\n",
            "E-ASSERT-FAILED",
            "消息不是常量",
        ),
        (
            "call_in_cond.man",
            "fn foo() bool {\n    return true\n}\nconst _: () = assert(foo())\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "函数调用不是常量",
        ),
        (
            "div_zero_cond.man",
            "const _: () = assert(1i64 / 0i64 == 0i64)\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "除零",
        ),
        (
            "unit_init_mismatch.man",
            "const _: () = 5i64\nfn main() i64 {\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "常量初值",
        ),
        (
            "named_duplicate.man",
            "const N: i64 = 1i64\nconst N: i64 = 2i64\nfn main() i64 {\n    return 0i64\n}\n",
            "E-RESOLVE-DUPLICATE",
            "常量 `N` 重复定义",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("bound");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}
