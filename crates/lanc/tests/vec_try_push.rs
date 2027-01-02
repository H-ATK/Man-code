//! 2027-01-02 GL-11c/GL-08：`vec_try_push(v, x) -> bool`（Copy/纯数据元素）。
//!
//! 溢出/分配失败返回 false 且 Vec 不变（不 panic）；成功追加到末尾并 len+1。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-vec-try-push-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_args(tag: &str, body: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = std::env::temp_dir().join(format!("lanc-vec-try-push-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let mut cmd = Command::new(lanc());
    cmd.args(args)
        .arg(p.to_str().expect("utf8"))
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null());
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const RUN_BODY: &str = r#"
fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    if !vec_try_push(v, 1i64) { return 1i64 }
    if !vec_try_push(v, 2i64) { return 2i64 }
    if vec_len(v) != 2usize { return 3i64 }
    if vec_get(v, 0usize) != 1i64 { return 4i64 }
    if vec_get(v, 1usize) != 2i64 { return 5i64 }
    let mut w: Vec<u8> = vec_with_capacity(1usize)
    let mut i = 0i64
    while i < 20i64 {
        if !vec_try_push(w, 7u8) { return 6i64 }
        i = i + 1i64
    }
    if vec_len(w) != 20usize { return 7i64 }
    if vec_capacity(w) < 20usize { return 8i64 }
    if vec_get(w, 19usize) != 7u8 { return 9i64 }
    return 0i64
}
"#;

#[test]
fn vec_try_push_run() {
    let (c, out, err) = run_args("run", RUN_BODY, &["--run"]);
    assert_eq!(c, Some(0), "vec_try_push 正例应 exit 0：{out}{err}");
}

#[test]
fn vec_try_push_ir_uses_helpers() {
    let src = "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    if !vec_try_push(v, 5i64) { return 1i64 }\n    return vec_len(v) as i64\n}\n";
    let (c, out, err) = run_args("ir", src, &["--emit-ir"]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    assert!(
        out.contains("define i1 @__man_vec_try_push_"),
        "IR 应含 vec_try_push helper 定义：{out}"
    );
    assert!(
        out.contains("define i1 @__man_vec_try_reserve_"),
        "IR 应含依赖的 vec_try_reserve helper 定义：{out}"
    );
    assert!(
        out.contains("call i1 @__man_vec_try_push_"),
        "IR 应调用 try_push helper：{out}"
    );
}

#[test]
fn vec_try_push_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity1",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let ok = vec_try_push(v)\n}\n",
            "E-CALL-ARITY",
            "vec_try_push",
        ),
        (
            "bad_first",
            "fn f() {\n    let n: i64 = 1i64\n    let ok = vec_try_push(n, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "第一个参数必须是 `Vec<T>`",
        ),
        (
            "immutable_receiver",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    let ok = vec_try_push(v, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "必须是可变地点（`let mut v`）",
        ),
        (
            "non_copy_element",
            "fn f() {\n    let mut v: Vec<String> = vec_new()\n    let s: String = string_from(\"a\")\n    let ok = vec_try_push(v, s)\n}\n",
            "E-UNSUPPORTED",
            "只支持 Copy/纯数据元素",
        ),
        (
            "bad_element",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let ok = vec_try_push(v, 1u8)\n}\n",
            "E-TYPE-MISMATCH",
            "vec_try_push 的元素",
        ),
        (
            "no_alloc",
            "#[no_alloc]\nfn f() {\n    let mut v: Vec<i64> = vec_new()\n    let ok = vec_try_push(v, 1i64)\n}\n",
            "E-UNSUPPORTED",
            "不能用分配器",
        ),
    ];
    for (tag, body, code, needle) in cases {
        let (c, _out, err) = run_args(tag, body, &["--check"]);
        assert_eq!(c, Some(1), "[{tag}] 应失败：{err}");
        assert!(
            err.contains(code) && err.contains(needle),
            "[{tag}] 应含 {code} +「{needle}」：{err}"
        );
    }
}

#[test]
fn vec_try_push_platform_gate() {
    let body = "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let ok = vec_try_push(v, 1i64)\n    return 0i64\n}\n";
    let (c, _out, err) = run_args("platform", body, &["--check", "--freestanding"]);
    assert_eq!(c, Some(1), "freestanding 无分配器应拒绝：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC") && err.contains("vec_try_push"),
        "应报 E-PLATFORM-NO-ALLOC 且点名 vec_try_push：{err}"
    );
}
