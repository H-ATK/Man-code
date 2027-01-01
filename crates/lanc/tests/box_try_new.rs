//! 2027-01-02 GL-08/GL-11c：`box_try_new(x) -> Option<Box<T>>`（`Box::try_new` 同义）。
//!
//! 覆盖：Some 成功（标量/String/别名/无上下文推断）、IR 失败分支含 malloc null 与 drop glue
//! 且不 panic、诊断边界（arity、元素限制、错误期望、移入后使用、`#[no_alloc]`）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-box-try-new-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run(tag: &str, body: &str, mode: &str) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-box-try-new-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args([mode, p.to_str().expect("utf8")])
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
fn box_try_new_some_alias_and_inference_run() {
    let body = r#"
fn check_i(o: Option<Box<i64>>) i64 {
    let v: i64 = match o {
        Option::Some(b) => *b,
        Option::None => -1i64,
    }
    return v
}

fn check_s(o: Option<Box<String>>) i64 {
    let n: i64 = match o {
        Option::Some(b) => string_len(*b) as i64,
        Option::None => -1i64,
    }
    return n
}

fn main() i64 {
    let a: Option<Box<i64>> = box_try_new(42i64)
    if check_i(a) != 42i64 { return 1i64 }
    let b: Option<Box<i64>> = Box::try_new(7i64)
    if check_i(b) != 7i64 { return 2i64 }
    let c: Option<Box<String>> = box_try_new(string_from("hello"))
    if check_s(c) != 5i64 { return 3i64 }
    let d: Option<Box<String>> = Box::try_new(string_from("xy"))
    if check_s(d) != 2i64 { return 4i64 }
    let e = box_try_new(9i64)
    if check_i(e) != 9i64 { return 5i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("some", body, "--run");
    assert_eq!(
        c,
        Some(0),
        "box_try_new/Box::try_new 成功路径应 exit 0：{out}{err}"
    );
}

#[test]
fn box_try_new_failure_branch_drops_value_without_panic() {
    let body = r#"
fn main() i64 {
    let o: Option<Box<String>> = box_try_new(string_from("x"))
    let n: i64 = match o {
        Option::Some(b) => string_len(*b) as i64,
        Option::None => -1i64,
    }
    return n
}
"#;
    let (c, ir, err) = run("ir", body, "--emit-ir");
    assert_eq!(c, Some(0), "--emit-ir 应通过：{err}");
    let start = ir.find("define i64 @main()").expect("应有 main 定义");
    let rest = &ir[start..];
    let end = rest.find("\n}\n").expect("main 应有结尾");
    let main = &rest[..end];
    assert!(
        main.contains("call ptr @malloc(i64 ") && main.contains("icmp eq ptr "),
        "main 应含 Box try 的 malloc/null 检查：{main}"
    );
    assert!(
        main.contains("call void @__man_drop_") && !main.contains("@l.panic"),
        "失败分支应析构已移入的 String 且不 panic：{main}"
    );
}

#[test]
fn box_try_new_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity",
            "fn f() {\n    let o: Option<Box<i64>> = box_try_new()\n}\n",
            "E-CALL-ARITY",
            "box_try_new",
        ),
        (
            "bad_elem",
            "fn f() {\n    let x: i64 = 1i64\n    let o: Option<Box<&i64>> = box_try_new(&x)\n}\n",
            "E-UNSUPPORTED",
            "暂不支持元素",
        ),
        (
            "wrong_expected",
            "fn f() {\n    let b: Box<i64> = Box::try_new(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "box_try_new` 的结果",
        ),
        (
            "use_after_move",
            "fn f() {\n    let t = string_from(\"x\")\n    let o: Option<Box<String>> = box_try_new(t)\n    let n = string_len(t)\n}\n",
            "E-USE-AFTER-MOVE",
            "t",
        ),
        (
            "noalloc",
            "#[no_alloc]\nfn g() {\n    let o: Option<Box<i64>> = box_try_new(1i64)\n}\n",
            "E-UNSUPPORTED",
            "no_alloc",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run(tag, body, "--check");
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}
