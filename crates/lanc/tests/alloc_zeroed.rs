//! 2027-01-02 GL-08/GL-11c：`alloc_zeroed(size, align) -> *mut u8`。
//!
//! 与 `alloc` 同对齐规则/失败语义（OOM panic），成功返回全零可写块；`free` 释放。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-alloc-zeroed-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-alloc-zeroed-home-{tag}"));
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
    let p = alloc_zeroed(64usize, 8usize)
    if p as usize == 0usize { return 2i64 }
    unsafe {
        let q = p as *mut u64
        if *q != 0u64 {
            free(p)
            return 3i64
        }
        let r = (p as usize + 56usize) as *mut u64
        if *r != 0u64 {
            free(p)
            return 4i64
        }
        *q = 42u64
        let v = *q
        free(p)
        if v == 42u64 { return 0i64 }
    }
    return 1i64
}
"#;

#[test]
fn alloc_zeroed_run() {
    let (c, out, err) = run_args("run", RUN_BODY, &["--run"]);
    assert_eq!(c, Some(0), "alloc_zeroed 正例应 exit 0：{out}{err}");
}

#[test]
fn alloc_zeroed_ir_uses_helpers() {
    let src = "fn main() i64 {\n    let p = alloc_zeroed(16usize, 8usize)\n    if p as usize == 0usize { return 2i64 }\n    unsafe { free(p) }\n    return 0i64\n}\n";
    let (c, out, err) = run_args("ir", src, &["--emit-ir"]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    assert!(
        out.contains("define ptr @__man_alloc_zeroed_checked(i64 %n)"),
        "IR 应含 alloc_zeroed helper 定义：{out}"
    );
    assert!(
        out.contains("define ptr @__man_alloc_checked(i64 %n)"),
        "IR 应含依赖的 alloc_checked helper 定义：{out}"
    );
    assert!(
        out.contains("declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)"),
        "IR 应含 memset 声明：{out}"
    );
    assert!(
        out.contains("call ptr @__man_alloc_zeroed_checked(i64"),
        "IR 应调用 alloc_zeroed helper：{out}"
    );
}

#[test]
fn alloc_zeroed_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity1",
            "fn f() {\n    let p = alloc_zeroed(8usize)\n}\n",
            "E-CALL-ARITY",
            "alloc_zeroed",
        ),
        (
            "bad_size",
            "fn f() {\n    let p = alloc_zeroed(8i64, 8usize)\n}\n",
            "E-TYPE-MISMATCH",
            "alloc_zeroed 的大小",
        ),
        (
            "bad_align_type",
            "fn f() {\n    let p = alloc_zeroed(8usize, 8i64)\n}\n",
            "E-TYPE-MISMATCH",
            "alloc_zeroed 的对齐",
        ),
        (
            "nonliteral_align",
            "fn f(a: usize) {\n    let p = alloc_zeroed(8usize, a)\n}\n",
            "E-UNSUPPORTED",
            "`alloc_zeroed` 的对齐必须是编译期整数字面量",
        ),
        (
            "not_pow2_align",
            "fn f() {\n    let p = alloc_zeroed(8usize, 3usize)\n}\n",
            "E-UNSUPPORTED",
            "对齐 3 不是 2 的幂",
        ),
        (
            "too_big_align",
            "fn f() {\n    let p = alloc_zeroed(8usize, 32usize)\n}\n",
            "E-UNSUPPORTED",
            "v1 的 `alloc_zeroed` 只支持 <=16 对齐",
        ),
        (
            "no_alloc",
            "#[no_alloc]\nfn f() {\n    let p = alloc_zeroed(8usize, 8usize)\n    free(p)\n}\n",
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
fn alloc_zeroed_platform_gate() {
    let body = "fn main() i64 {\n    let p = alloc_zeroed(8usize, 8usize)\n    unsafe { free(p) }\n    return 0i64\n}\n";
    let (c, _out, err) = run_args("platform", body, &["--check", "--freestanding"]);
    assert_eq!(c, Some(1), "freestanding 无分配器应拒绝：{err}");
    assert!(
        err.contains("E-PLATFORM-NO-ALLOC") && err.contains("alloc_zeroed"),
        "应报 E-PLATFORM-NO-ALLOC 且点名 alloc_zeroed：{err}"
    );
}
