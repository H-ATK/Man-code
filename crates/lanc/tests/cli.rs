//! 驱动层测试：`lanc` 真的能把源码编成可执行文件并跑出结果。
//!
//! 没有 I/O 库，所以用**退出码**验证：`fn main() i64 { return 42 }` → 退出码 42。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn temp_source(name: &str, src: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("lanc-tests");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let path = dir.join(name);
    std::fs::write(&path, src).expect("写临时文件");
    path
}

#[test]
fn emit_ir_produces_llvm_ir() {
    let src = temp_source(
        "add.man",
        "fn add(a: i64, b: i64) i64 {\n    return a + b\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(ir.contains("define i64 @l.add"), "{ir}");
    assert!(ir.contains("add i64"), "{ir}");
}

#[test]
fn emit_mir_produces_text() {
    let src = temp_source("mir.man", "fn f() i64 {\n    return 1\n}\n");
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("fn f("), "{text}");
    assert!(text.contains("bb0"), "{text}");
}

#[test]
fn program_runs_and_returns_exit_code() {
    // 没有 libc：用退出码验证行为
    let src = temp_source("ret42.man", "fn main() i64 {\n    return 42\n}\n");
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() || out.status.code() == Some(42),
        "编译或运行失败：{stderr}"
    );
    assert_eq!(
        out.status.code(),
        Some(42),
        "退出码应该是 42，stderr={stderr}"
    );
}

#[test]
fn arithmetic_is_evaluated_at_runtime() {
    // (7 + 5) * 3 = 36
    let src = temp_source(
        "calc.man",
        "fn calc() i64 {\n    return (7i64 + 5i64) * 3i64\n}\nfn main() i64 {\n    return calc()\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert_eq!(
        out.status.code(),
        Some(36),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn errors_go_to_stderr_and_exit_nonzero() {
    let src = temp_source("bad.man", "fn f() {\n    let x = nope\n}\n");
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert!(!out.status.success(), "有错必须非 0 退出");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E-RESOLVE-UNDEFINED"), "{stderr}");
    assert!(out.stdout.is_empty(), "有错时不该有输出");
}

#[test]
fn borrow_error_blocks_compilation() {
    let src = temp_source(
        "borrow.man",
        "fn main() i64 {\n    let mut a: i64 = 1\n    let r = &a\n    a = 2\n    let _ = r\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E-BORROW-CONFLICT"), "{stderr}");
}
