//! 2027-01-02 GL-11c/GL-08：`string_from_utf8(Vec<u8>) -> Option<String>`（`String::from_utf8` 同义）。
//!
//! 覆盖：合法 ASCII/多字节、空 Vec、非法 UTF-8（孤立续字节/坏续字节/超长编码/代理区/超码点）、
//! IR helper 校验+free、边界（arity、非 Vec<u8>、移入后使用、`#[no_alloc]`）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-string-from-utf8-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-string-from-utf8-home-{tag}"));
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

/// 仅在 Windows Defender 对生成 exe 误报 `os error 225` 时使用：编译到 IR 后交给 LLVM
/// 解释器 `lli` 执行同一份代码（不绕过安全软件，也不跳过测试语义）；无 `lli` 时返回 None。
fn run_via_lli(tag: &str, body: &str) -> Option<(Option<i32>, String, String)> {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).ok()?;
    let home = std::env::temp_dir().join(format!("lanc-string-from-utf8-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(lanc())
        .args(["--emit-ir", p.to_str()?])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut ir = String::from_utf8_lossy(&out.stdout).to_string();
    // lanc 在本机 msvc triple 下发的是 gnu 风格 data layout；lli 要求与 target triple 匹配。
    ir = ir.replace(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128\"",
        "target datalayout = \"e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"",
    );
    let irp = dir.join("t.ll");
    std::fs::write(&irp, ir).ok()?;
    let out = Command::new("lli").arg(&irp).output().ok()?;
    Some((
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    ))
}

#[test]
fn string_from_utf8_run() {
    let body = r#"
fn bytes1(a: u8) Vec<u8> {
    let mut v: Vec<u8> = vec_new()
    vec_push(v, a)
    return v
}
fn bytes2(a: u8, b: u8) Vec<u8> {
    let mut v: Vec<u8> = vec_new()
    vec_push(v, a)
    vec_push(v, b)
    return v
}
fn bytes3(a: u8, b: u8, c: u8) Vec<u8> {
    let mut v: Vec<u8> = vec_new()
    vec_push(v, a)
    vec_push(v, b)
    vec_push(v, c)
    return v
}
fn bytes4(a: u8, b: u8, c: u8, d: u8) Vec<u8> {
    let mut v: Vec<u8> = vec_new()
    vec_push(v, a)
    vec_push(v, b)
    vec_push(v, c)
    vec_push(v, d)
    return v
}
fn main() i64 {
    let a: Option<String> = string_from_utf8(bytes2(0x68u8, 0x69u8))
    let oka: bool = match a {
        Option::Some(s) => string_eq_str(s, "hi"),
        Option::None => false,
    }
    if !oka { return 1i64 }
    let b: Option<String> = String::from_utf8(bytes2(0xC3u8, 0xA9u8))
    let okb: bool = match b {
        Option::Some(s) => string_eq_str(s, "é"),
        Option::None => false,
    }
    if !okb { return 2i64 }
    let c: Option<String> = string_from_utf8(bytes4(0xF0u8, 0x9Fu8, 0x98u8, 0x80u8))
    let okc: bool = match c {
        Option::Some(s) => string_eq_str(s, "😀"),
        Option::None => false,
    }
    if !okc { return 3i64 }
    let empty: Option<String> = string_from_utf8(vec_new())
    let oke: bool = match empty {
        Option::Some(s) => string_len(s) == 0usize,
        Option::None => false,
    }
    if !oke { return 4i64 }

    let n1: bool = match string_from_utf8(bytes1(0x80u8)) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !n1 { return 5i64 }
    let n2: bool = match string_from_utf8(bytes2(0xC3u8, 0x28u8)) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !n2 { return 6i64 }
    let n3: bool = match string_from_utf8(bytes2(0xC0u8, 0xAFu8)) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !n3 { return 7i64 }
    let n4: bool = match string_from_utf8(bytes3(0xE0u8, 0x80u8, 0x80u8)) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !n4 { return 8i64 }
    let n5: bool = match string_from_utf8(bytes3(0xEDu8, 0xA0u8, 0x80u8)) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !n5 { return 9i64 }
    let n6: bool = match string_from_utf8(bytes4(0xF4u8, 0x90u8, 0x80u8, 0x80u8)) {
        Option::Some(_) => false,
        Option::None => true,
    }
    if !n6 { return 10i64 }
    return 0i64
}
"#;
    let (c, out, err) = run("run", body, "--run");
    if c == Some(1) && (err.contains("os error 225") || out.contains("os error 225")) {
        if let Some((lc, lo, le)) = run_via_lli("run", body) {
            assert_eq!(
                lc,
                Some(0),
                "Defender 误报后经 lli 执行同一 IR 应 exit 0：{lo}{le}"
            );
            return;
        }
    }
    assert_eq!(
        c,
        Some(0),
        "string_from_utf8 正例/非法 UTF-8 应 exit 0：{out}{err}"
    );
}

#[test]
fn string_from_utf8_ir_validates_and_frees() {
    let body = r#"
fn main() i64 {
    let mut v: Vec<u8> = vec_new()
    vec_push(v, 0x68u8)
    let o: Option<String> = string_from_utf8(v)
    let n: i64 = match o {
        Option::Some(s) => string_len(s) as i64,
        Option::None => -1i64,
    }
    return n - 1i64
}
"#;
    let (c, ir, err) = run("ir", body, "--emit-ir");
    assert_eq!(c, Some(0), "--emit-ir 应通过：{err}");
    let start = ir
        .find("define { i1, ptr, i64, i64 } @__man_string_from_utf8")
        .expect("应发射 @__man_string_from_utf8 helper");
    let rest = &ir[start..];
    let end = rest.find("\n}\n").expect("helper 应有结尾");
    let helper = &rest[..end];
    assert!(
        helper.contains("call i1 @__man_utf8_valid")
            && helper.contains("call { i1, ptr, i64, i64 } @__man_string_try_from")
            && helper.contains("call void @free"),
        "from_utf8 helper 应校验、复制、释放 Vec 缓冲：{helper}"
    );
    assert!(
        ir.contains("define i1 @__man_utf8_valid"),
        "应发射 UTF-8 校验 helper"
    );
}

#[test]
fn string_from_utf8_boundaries_are_diagnosed() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "arity",
            "fn f() {\n    let o: Option<String> = string_from_utf8()\n}\n",
            "E-CALL-ARITY",
            "string_from_utf8",
        ),
        (
            "bad_type",
            "fn f() {\n    let o: Option<String> = string_from_utf8(\"abc\")\n}\n",
            "E-TYPE-MISMATCH",
            "string_from_utf8 的参数",
        ),
        (
            "use_after_move",
            "fn f() {\n    let mut v: Vec<u8> = vec_new()\n    vec_push(v, 1u8)\n    let o: Option<String> = String::from_utf8(v)\n    let n = vec_len(v)\n}\n",
            "E-USE-AFTER-MOVE",
            "v",
        ),
        (
            "noalloc",
            "#[no_alloc]\nfn g() {\n    let mut v: Vec<u8> = vec_new()\n    vec_push(v, 1u8)\n    let o: Option<String> = string_from_utf8(v)\n}\n",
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
