//! 2027-01-02 GL-11c/GL-08：`hashmap_try_insert(m, key, value) -> bool`。
//!
//! 先 try_reserve(1) 再插入：过大/分配失败返回 false 且表不变（不 panic）；成功插入/覆盖返回 true。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-hashmap-try-insert-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-hashmap-try-insert-home-{tag}"));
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
    let mut m: HashMap<i64, i64> = hashmap_new()
    if !hashmap_try_insert(m, 1i64, 10i64) { return 1i64 }
    if !hashmap_try_insert(m, 2i64, 20i64) { return 2i64 }
    if hashmap_len(m) != 2usize { return 3i64 }
    if hashmap_get(m, 1i64) != 10i64 { return 4i64 }
    if !hashmap_try_insert(m, 1i64, 11i64) { return 5i64 }
    if hashmap_get(m, 1i64) != 11i64 { return 6i64 }
    if hashmap_len(m) != 2usize { return 7i64 }
    let mut i = 0i64
    while i < 20i64 {
        if !hashmap_try_insert(m, i + 100i64, i) { return 8i64 }
        i = i + 1i64
    }
    if hashmap_len(m) != 22usize { return 9i64 }
    if hashmap_get(m, 119i64) != 19i64 { return 10i64 }
    return 0i64
}
"#;

#[test]
fn hashmap_try_insert_run() {
    let (c, out, err) = run_args("run", RUN_BODY, &["--run"]);
    assert_eq!(c, Some(0), "hashmap_try_insert 正例应 exit 0：{out}{err}");
}

#[test]
fn hashmap_try_insert_ir_uses_helpers() {
    let src = "fn main() i64 {\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    if !hashmap_try_insert(m, 1i64, 2i64) { return 1i64 }\n    return hashmap_len(m) as i64\n}\n";
    let (c, out, err) = run_args("ir", src, &["--emit-ir"]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    assert!(
        out.contains("define internal i8 @__man_hashmap_try_insert(ptr %map, i64 %key, i64 %val)"),
        "IR 应含 hashmap_try_insert helper 定义：{out}"
    );
    assert!(
        out.contains("call i8 @__man_hashmap_try_insert(ptr"),
        "IR 应调用 try_insert helper：{out}"
    );
}

#[test]
fn hashmap_try_insert_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity2",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    let ok = hashmap_try_insert(m, 1i64)\n}\n",
            "E-CALL-ARITY",
            "hashmap_try_insert",
        ),
        (
            "bad_first",
            "fn f() {\n    let n: i64 = 1i64\n    let ok = hashmap_try_insert(n, 1i64, 2i64)\n}\n",
            "E-TYPE-MISMATCH",
            "第一个参数必须是 `HashMap<i64, i64>`",
        ),
        (
            "immutable_receiver",
            "fn f() {\n    let m: HashMap<i64, i64> = hashmap_new()\n    let ok = hashmap_try_insert(m, 1i64, 2i64)\n}\n",
            "E-TYPE-MISMATCH",
            "要修改 HashMap，第一参必须是可变地点（`let mut`）",
        ),
        (
            "bad_key",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    let ok = hashmap_try_insert(m, 1u8, 2i64)\n}\n",
            "E-TYPE-MISMATCH",
            "hashmap_try_insert 的键",
        ),
        (
            "bad_value",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    let ok = hashmap_try_insert(m, 1i64, 2u8)\n}\n",
            "E-TYPE-MISMATCH",
            "hashmap_try_insert 的值",
        ),
        (
            "no_alloc",
            "#[no_alloc]\nfn f() {\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    let ok = hashmap_try_insert(m, 1i64, 2i64)\n}\n",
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
fn hashmap_try_insert_platform_gate() {
    let body = "fn main() i64 {\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    let ok = hashmap_try_insert(m, 1i64, 2i64)\n    return 0i64\n}\n";
    let (c, _out, err) = run_args("platform", body, &["--check", "--freestanding"]);
    assert_eq!(c, Some(1), "freestanding 无分配器应拒绝：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC") && err.contains("hashmap_try_insert"),
        "应报 E-PLATFORM-NO-ALLOC 且点名 hashmap_try_insert：{err}"
    );
}
