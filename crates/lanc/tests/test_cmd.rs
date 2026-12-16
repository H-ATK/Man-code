//! 第 187 轮：`lanc test` MVP 的端到端回归（通过/失败/拒绝 main）。
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lanc"))
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("man-lanc-test-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn lanc_test_runs_passing_tests_and_unit_tests() {
    let dir = temp_dir("pass");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn add(a: i64, b: i64) i64 {
    return a + b
}

#[test]
fn adds() i64 {
    if add(1i64, 2i64) != 3i64 {
        return 1
    }
    return 0
}

#[test]
fn unit_ok() {
    return
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .arg("test")
        .arg(&src)
        .output()
        .expect("跑 lanc test");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "全通过应 exit 0；stderr={stderr} stdout={stdout}"
    );
    assert!(stdout.contains("test adds ... ok"), "stdout={stdout}");
    assert!(stdout.contains("test unit_ok ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test result: ok. 2 passed; 0 failed"),
        "stdout={stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn lanc_test_reports_failing_test_and_exit_code() {
    let dir = temp_dir("fail");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[test]
fn ok() i64 {
    return 0
}

#[test]
fn bad() i64 {
    return 3
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .arg("test")
        .arg(&src)
        .output()
        .expect("跑 lanc test");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success(),
        "有失败应非 0；stderr={stderr} stdout={stdout}"
    );
    assert!(stdout.contains("test ok ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test bad ... FAILED (exit 3)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 1 failed"),
        "stdout={stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn lanc_test_rejects_source_with_main() {
    let dir = temp_dir("main");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    return 0
}

#[test]
fn a() i64 {
    return 0
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .arg("test")
        .arg(&src)
        .output()
        .expect("跑 lanc test");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "带 main 应拒绝；stdout={stdout}");
    assert!(
        stderr.contains("不能定义 fn main"),
        "应提示不能定义 main：stderr={stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
