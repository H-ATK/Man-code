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

/// 第 190 轮：`--list` 只列名字、不编译（用会编译失败的测试体证明）；`--filter`/`--exact` 可选子集。
#[test]
fn lanc_test_lists_and_filters_names_without_compiling() {
    let dir = temp_dir("list");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[test]
fn adds() i64 {
    return true
}

#[test]
fn adds_negative() i64 {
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
        .arg("--list")
        .arg(&src)
        .output()
        .expect("跑 lanc test --list");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "--list 不应编译/应 exit 0；stderr={stderr} stdout={stdout}"
    );
    assert!(stdout.contains("test adds\n"), "stdout={stdout}");
    assert!(stdout.contains("test adds_negative\n"), "stdout={stdout}");
    assert!(stdout.contains("test unit_ok\n"), "stdout={stdout}");
    assert!(stdout.contains("3 tests"), "stdout={stdout}");

    let out = Command::new(bin())
        .args(["test", "--list", "--filter", "add"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --list --filter add");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout={stdout}");
    assert!(stdout.contains("test adds\n"), "stdout={stdout}");
    assert!(stdout.contains("test adds_negative\n"), "stdout={stdout}");
    assert!(
        !stdout.contains("unit_ok"),
        "过滤掉的名字不该出现：{stdout}"
    );
    assert!(stdout.contains("2 tests"), "stdout={stdout}");

    let out = Command::new(bin())
        .args(["test", "--list", "--exact", "--filter", "adds"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --list --exact --filter adds");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout={stdout}");
    assert!(stdout.contains("test adds\n"), "stdout={stdout}");
    assert!(
        !stdout.contains("adds_negative"),
        "--exact 不应匹配更长名字：{stdout}"
    );
    assert!(stdout.contains("1 tests"), "stdout={stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 190 轮：`--filter` 只运行匹配测试；未匹配报错。
#[test]
fn lanc_test_filter_runs_only_matching_tests() {
    let dir = temp_dir("filter");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[test]
fn alpha() i64 {
    return 0
}

#[test]
fn beta() i64 {
    return 4
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--filter", "alpha"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter alpha");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "只跑 alpha 应通过；stderr={stderr} stdout={stdout}"
    );
    assert!(stdout.contains("test alpha ... ok"), "stdout={stdout}");
    assert!(!stdout.contains("beta"), "不应运行 beta：{stdout}");
    assert!(
        stdout.contains("test result: ok. 1 passed; 0 failed"),
        "stdout={stdout}"
    );

    let out = Command::new(bin())
        .args(["test", "--filter", "beta"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter beta");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "beta 失败应非 0：{stdout}");
    assert!(
        stdout.contains("test beta ... FAILED (exit 4)"),
        "stdout={stdout}"
    );
    assert!(!stdout.contains("alpha"), "不应运行 alpha：{stdout}");
    assert!(
        stdout.contains("test result: FAILED. 0 passed; 1 failed"),
        "stdout={stdout}"
    );

    let out = Command::new(bin())
        .args(["test", "--filter", "nope"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter nope");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "未匹配应非 0：stdout={stdout}");
    assert!(stderr.contains("没有匹配"), "stderr={stderr}");
    assert!(stdout.trim().is_empty(), "未匹配不应跑任何测试：{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 193 轮：`#[test]` 里用 `assert(cond)`——true 通过、false 经 panic handler 非 0 退出并报 FAILED。
#[test]
fn lanc_test_assert_builtin_reports_pass_and_fail() {
    let dir = temp_dir("assert");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern \"C\" fn exit(code: i32)

#[test]
fn alpha() i64 {
    assert(1i64 < 2i64)
    return 0
}

#[test]
fn beta() i64 {
    assert(2i64 < 1i64)
    return 0
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--filter", "alpha"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter alpha");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "assert(true) 的测试应通过：stderr={stderr} stdout={stdout}"
    );
    assert!(stdout.contains("test alpha ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test result: ok. 1 passed; 0 failed"),
        "stdout={stdout}"
    );

    let out = Command::new(bin())
        .args(["test", "--filter", "beta"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter beta");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !out.status.success(),
        "assert(false) 的测试应失败：{stdout}"
    );
    assert!(
        stdout.contains("test beta ... FAILED (exit 9)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 0 passed; 1 failed"),
        "stdout={stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
