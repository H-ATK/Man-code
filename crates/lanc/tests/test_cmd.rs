//! 第 187 轮：`lanc test` MVP 的端到端回归（通过/失败/拒绝 main）。
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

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

/// 第 211 轮：测试源没写 `#[panic_handler]` 时 harness 自动注入退出型 handler；
/// `assert_eq` 失败立即 `FAILED (exit 9)`，而不是 `E-NO-PANIC-HANDLER` 或等超时。
#[test]
fn lanc_test_injects_panic_handler_for_assertions_without_boilerplate() {
    let dir = temp_dir("auto-ph");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn ok() {
    assert_eq(1i64, 1i64)
}

#[test]
fn bad() {
    assert_eq(1i64, 2i64)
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
        "有失败应非 0；stdout={stdout} stderr={stderr}"
    );
    assert!(stdout.contains("test ok ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test bad ... FAILED (exit 9)"),
        "assert_eq 失败应立即 exit 9：stdout={stdout} stderr={stderr}"
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 1 failed"),
        "stdout={stdout}"
    );
    assert!(
        !stdout.contains("E-NO-PANIC-HANDLER") && !stderr.contains("E-NO-PANIC-HANDLER"),
        "不应再报缺少 panic handler：stdout={stdout} stderr={stderr}"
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

/// 第 198 轮：`--jobs N` 并行仍按声明顺序输出；失败时捕获并显示测试 stdout（失败消息），通过的不刷屏。
#[test]
fn lanc_test_parallel_jobs_preserve_order_and_show_failure_output() {
    let dir = temp_dir("jobs");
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
    print(\"alpha-out=@{1i64}\")
    return 0
}

#[test]
fn beta() i64 {
    print(\"beta-out=@{4i64}\")
    return 4
}

#[test]
fn gamma() i64 {
    print(\"gamma-out=@{0i64}\")
    return 0
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--jobs", "3"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --jobs 3");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "有失败应非 0：stdout={stdout}");
    assert!(
        stdout.contains("test alpha ... ok")
            && stdout.contains("test beta ... FAILED (exit 4)")
            && stdout.contains("test gamma ... ok"),
        "并行结果应按声明顺序输出：stdout={stdout} stderr={stderr}"
    );
    let pa = stdout.find("test alpha").unwrap();
    let pb = stdout.find("test beta").unwrap();
    let pg = stdout.find("test gamma").unwrap();
    assert!(pa < pb && pb < pg, "输出顺序应按声明顺序：{stdout}");
    assert!(
        stdout.contains("beta-out"),
        "失败的测试应显示捕获的 stdout：{stdout}"
    );
    assert!(
        stdout.contains("    stdout:"),
        "失败消息应带 stdout 标题：{stdout}"
    );
    assert!(
        !stdout.contains("alpha-out") && !stdout.contains("gamma-out"),
        "通过的测试不应刷屏：{stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 2 passed; 1 failed"),
        "stdout={stdout}"
    );

    let bad = Command::new(bin())
        .args(["test", "--jobs", "0"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --jobs 0");
    let bad_err = String::from_utf8_lossy(&bad.stderr);
    assert!(!bad.status.success(), "非法 --jobs 应非 0");
    assert!(bad_err.contains("--jobs"), "stderr={bad_err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 198 轮：项目级发现——`lanc test <目录>` 递归找含 `#[test]` 的 `.man`（跳过无测试文件），
/// 多文件时标签为 `相对路径::测试名`；也支持直接给多个文件。
#[test]
fn lanc_test_discovers_project_directory_and_multiple_files() {
    let dir = temp_dir("discover");
    let sub = dir.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let body = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[test]
fn same() i64 {
    return 0
}
";
    std::fs::write(dir.join("a.man"), body).unwrap();
    std::fs::write(sub.join("b.man"), body).unwrap();
    std::fs::write(
        dir.join("helper.man"),
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn helper() i64 {
    return 1
}
",
    )
    .unwrap();

    // 目录发现：只跑 a.man / sub/b.man；同名测试用文件前缀区分。
    let out = Command::new(bin())
        .arg("test")
        .arg(&dir)
        .output()
        .expect("跑 lanc test <目录>");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "目录发现应全过；stderr={stderr} stdout={stdout}"
    );
    assert!(
        stdout.contains("test a.man::same ... ok")
            && stdout.contains("test sub/b.man::same ... ok"),
        "目录发现标签应带相对路径：stdout={stdout}"
    );
    assert!(
        !stdout.contains("helper"),
        "不含 #[test] 的文件应跳过：stdout={stdout}"
    );
    assert!(
        stdout.contains("test result: ok. 2 passed; 0 failed"),
        "stdout={stdout}"
    );

    // 多个显式文件：标签用命令行里的路径。
    let out = Command::new(bin())
        .args(["test", "a.man", "sub/b.man"])
        .current_dir(&dir)
        .output()
        .expect("跑 lanc test a.man sub/b.man");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "多文件应全过：{stdout}");
    assert!(
        stdout.contains("test a.man::same ... ok")
            && stdout.contains("test sub/b.man::same ... ok"),
        "多文件标签应带路径：stdout={stdout}"
    );
    assert!(
        stdout.contains("test result: ok. 2 passed; 0 failed"),
        "stdout={stdout}"
    );

    // 空目录（没有测试文件）→ 明确报错。
    let empty = dir.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let out = Command::new(bin())
        .arg("test")
        .arg(&empty)
        .output()
        .expect("跑 lanc test <空目录>");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "空目录应非 0");
    assert!(stderr.contains("没有含 `#[test]`"), "stderr={stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 203 轮：`#[test]` 里用 `assert_eq(a, b)`——相等通过、不等经 panic handler 非 0 退出并报 FAILED。
#[test]
fn lanc_test_assert_eq_builtin_reports_pass_and_fail() {
    let dir = temp_dir("assert-eq");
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
fn same() i64 {
    assert_eq(3i64, 3i64)
    return 0
}

#[test]
fn diff() i64 {
    assert_eq(3i64, 4i64)
    return 0
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--filter", "same"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter same");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "assert_eq(相等) 的测试应通过：stderr={stderr} stdout={stdout}"
    );
    assert!(stdout.contains("test same ... ok"), "stdout={stdout}");

    let out = Command::new(bin())
        .args(["test", "--filter", "diff"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter diff");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !out.status.success(),
        "assert_eq(不等) 的测试应失败：{stdout}"
    );
    assert!(
        stdout.contains("test diff ... FAILED (exit 9)"),
        "应报 FAILED (exit 9)：{stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 200 轮：`--timeout`（默认 60s）——挂死测试在超时后被 kill 回收并报 `FAILED (超时 Ns)`；
/// `--timeout 0` 关闭；非法值报错。
#[test]
fn lanc_test_timeout_kills_hanging_test() {
    let dir = temp_dir("timeout");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[test]
fn hang() {
    loop { }
}

#[test]
fn ok() i64 {
    return 0
}
",
    )
    .unwrap();

    let t0 = Instant::now();
    let out = Command::new(bin())
        .args(["test", "--timeout", "1", "--filter", "hang"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --timeout 1");
    let elapsed = t0.elapsed();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "挂死测试应判失败：{stdout}");
    assert!(
        stdout.contains("FAILED (超时 1s)"),
        "应报告超时：stdout={stdout} stderr={stderr}"
    );
    assert!(
        stdout.contains("test result: FAILED. 0 passed; 1 failed"),
        "摘要应计失败：{stdout}"
    );
    assert!(
        elapsed < Duration::from_secs(20),
        "应在 ~1s 内超时结束（不是无限挂住）：{:?}",
        elapsed
    );

    // 0 = 不限：正常测试仍通过。
    let out = Command::new(bin())
        .args(["test", "--timeout", "0", "--filter", "ok"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --timeout 0");
    assert!(
        out.status.success(),
        "`--timeout 0` 下正常测试应通过：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // 非法值：明确报错。
    let out = Command::new(bin())
        .args(["test", "--timeout", "abc"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --timeout abc");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "非法 --timeout 应非 0");
    assert!(stderr.contains("--timeout"), "stderr={stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 199 轮 P1：返回码超出 0..=255 时归一为 1（避免 POSIX 低 8 位把 256 误判为通过）；
/// 1..=255 保留原值（`FAILED (exit N)`）。
#[test]
fn lanc_test_normalizes_out_of_range_return_codes() {
    let dir = temp_dir("exitnorm");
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
fn big() i64 {
    return 256
}

#[test]
fn neg() i64 {
    return -1
}

#[test]
fn small() i64 {
    return 7
}
",
    )
    .unwrap();

    for (name, expected) in [("big", "FAILED (exit 1)"), ("neg", "FAILED (exit 1)")] {
        let out = Command::new(bin())
            .args(["test", "--filter", name])
            .arg(&src)
            .output()
            .expect("跑 lanc test");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(!out.status.success(), "{name} 应失败：{stdout}");
        assert!(
            stdout.contains(expected),
            "{name} 应归一为 exit 1（Unix 低 8 位不会变 0）：{stdout}"
        );
    }
    let out = Command::new(bin())
        .args(["test", "--filter", "small"])
        .arg(&src)
        .output()
        .expect("跑 lanc test");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "small 应失败：{stdout}");
    assert!(
        stdout.contains("FAILED (exit 7)"),
        "1..=255 应保留原值：{stdout}"
    );
    let out = Command::new(bin())
        .args(["test", "--filter", "ok"])
        .arg(&src)
        .output()
        .expect("跑 lanc test");
    assert!(out.status.success(), "ok 应通过");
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

/// 第 219 轮：`assert_eq` 失败消息打印两侧值（i64/bool/f64/u8/char），并随失败 stdout 显示；
/// 通过时不打印；freestanding 目标行为不变（见 lower.rs 的 `!freestanding` 门控）。
#[test]
fn lanc_test_assert_eq_failure_prints_both_values() {
    let dir = temp_dir("assert-eq-msg");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn same() i64 {
    assert_eq(3i64, 3i64)
    return 0
}

#[test]
fn int_diff() i64 {
    assert_eq(3i64, 4i64)
    return 0
}

#[test]
fn bool_diff() {
    assert_eq(true, false)
}

#[test]
fn float_diff() {
    assert_eq(1.5, 2.5)
}

#[test]
fn u8_diff() {
    assert_eq(250u8, 3u8)
}

#[test]
fn char_diff() {
    assert_eq('a', 'b')
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--jobs", "1"])
        .arg(&src)
        .output()
        .expect("跑 lanc test（assert_eq 失败消息）");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "应失败：{stdout}");
    assert!(stdout.contains("test same ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test int_diff ... FAILED (exit 9)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("assert_eq 失败: left = 3, right = 4"),
        "i64 失败消息应含两侧值：{stdout}"
    );
    assert!(
        stdout.contains("assert_eq 失败: left = true, right = false"),
        "bool 失败消息：{stdout}"
    );
    assert!(
        stdout.contains("assert_eq 失败: left = 1.5, right = 2.5"),
        "f64 失败消息：{stdout}"
    );
    assert!(
        stdout.contains("assert_eq 失败: left = 250, right = 3"),
        "u8 失败消息：{stdout}"
    );
    assert!(
        stdout.contains("assert_eq 失败: left = 97, right = 98"),
        "char 失败消息（按码位十进制）：{stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 5 failed"),
        "stdout={stdout}"
    );

    // 通过的测试不打印失败消息。
    let out = Command::new(bin())
        .args(["test", "--filter", "same"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter same");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout={stdout}");
    assert!(
        !stdout.contains("assert_eq 失败"),
        "通过的 assert_eq 不应打印失败消息：{stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 230 轮：`assert(cond, msg)` / `assert_eq(a, b, msg)` 自定义消息——失败时随 stdout 显示
/// （`assert 失败: <msg>` / `assert_eq 失败: <msg>; left = …, right = …`），通过时不打印；
/// `&String` 隐式转 `&str` 的消息也可用。
#[test]
fn lanc_test_assert_custom_messages() {
    let dir = temp_dir("assert-custom-msg");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn pass_msg() i64 {
    assert(1i64 < 2i64, \"never printed\")
    assert_eq(2i64, 2i64, \"same\")
    return 0
}

#[test]
fn fail_assert() {
    let s = string_from(\"bad state\")
    assert(false, &s)
}

#[test]
fn fail_assert_eq() {
    assert_eq(1i64, 2i64, \"mismatch!\")
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--jobs", "1"])
        .arg(&src)
        .output()
        .expect("跑 lanc test（自定义断言消息）");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "有失败应非 0：{stdout}");
    assert!(stdout.contains("test pass_msg ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test fail_assert ... FAILED (exit 9)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("assert 失败: bad state"),
        "assert 失败应打印自定义消息（&String 隐式转 &str）：{stdout}"
    );
    assert!(
        stdout.contains("assert_eq 失败: mismatch!; left = 1, right = 2"),
        "assert_eq 失败应打印消息+两侧值：{stdout}"
    );
    assert!(
        !stdout.contains("never printed") && !stdout.contains("same"),
        "通过的断言不应打印消息：{stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 2 failed"),
        "stdout={stdout}"
    );

    let out = Command::new(bin())
        .args(["test", "--filter", "pass_msg"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --filter pass_msg");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout={stdout}");
    assert!(
        !stdout.contains("失败:"),
        "通过时不应打印断言失败消息：{stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 233 轮：`assert_ne(a, b[, msg])` 在 `#[test]` 中——不等通过；相等失败并打印两侧值/自定义消息。
#[test]
fn lanc_test_assert_ne_reports_pass_and_fail() {
    let dir = temp_dir("assert-ne");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn pass_ne() i64 {
    assert_ne(1i64, 2i64)
    assert_ne(1i64, 2i64, \"never printed\")
    return 0
}

#[test]
fn fail_ne() {
    assert_ne(5i64, 5i64)
}

#[test]
fn fail_ne_msg() {
    assert_ne(5i64, 5i64, \"same!\")
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--jobs", "1"])
        .arg(&src)
        .output()
        .expect("跑 lanc test（assert_ne）");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "有失败应非 0：{stdout}");
    assert!(stdout.contains("test pass_ne ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test fail_ne ... FAILED (exit 9)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("assert_ne 失败: left = 5, right = 5"),
        "assert_ne 失败应打印两侧值：{stdout}"
    );
    assert!(
        stdout.contains("assert_ne 失败: same!; left = 5, right = 5"),
        "assert_ne 失败应打印消息+两侧值：{stdout}"
    );
    assert!(
        !stdout.contains("never printed"),
        "通过的 assert_ne 不应打印消息：{stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 2 failed"),
        "stdout={stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 218 轮：`--shuffle` 打乱执行顺序并打印 seed；同一 seed 可复现；`--list` 不打乱；坏种子报错。
#[test]
fn lanc_test_shuffle_is_reproducible_and_lists_in_order() {
    let dir = temp_dir("shuffle");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[test]
fn t1() {
    return
}

#[test]
fn t2() {
    return
}

#[test]
fn t3() {
    return
}

#[test]
fn t4() {
    return
}

#[test]
fn t5() {
    return
}
",
    )
    .unwrap();
    let run_shuffled = |seed: &str| {
        let out = Command::new(bin())
            .args(["test", &format!("--shuffle={seed}"), "--jobs", "1"])
            .arg(&src)
            .output()
            .expect("跑 lanc test --shuffle");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let order = |stdout: &str| -> Vec<String> {
        stdout
            .lines()
            .filter_map(|l| {
                let rest = l.strip_prefix("test ")?;
                let rest = rest.strip_suffix(" ... ok")?;
                Some(rest.to_string())
            })
            .collect()
    };
    let (ok, stdout7, stderr7) = run_shuffled("7");
    assert!(ok, "stdout={stdout7} stderr={stderr7}");
    assert!(
        stdout7.contains("shuffle seed: 7"),
        "应打印 seed：{stdout7}"
    );
    let o7 = order(&stdout7);
    assert_eq!(o7.len(), 5, "5 个测试都应通过：{stdout7}");
    assert!(
        o7 != ["t1", "t2", "t3", "t4", "t5"],
        "种子 7 下顺序应与声明顺序不同：{o7:?}"
    );
    assert!(
        stdout7.contains("test result: ok. 5 passed; 0 failed"),
        "stdout={stdout7}"
    );

    let (ok, stdout7b, _) = run_shuffled("7");
    assert!(ok);
    assert_eq!(o7, order(&stdout7b), "同一 seed 必须可复现");

    let (ok, stdout8, _) = run_shuffled("8");
    assert!(ok);
    assert!(
        o7 != order(&stdout8),
        "不同 seed 顺序应不同（7: {o7:?}；8: {:?}）",
        order(&stdout8)
    );

    // 不带种子：时间种子，仍打印 seed 且全部通过。
    let out = Command::new(bin())
        .args(["test", "--shuffle", "--jobs", "1"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --shuffle");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout={stdout}");
    assert!(
        stdout.contains("shuffle seed: ") && stdout.contains("test result: ok. 5 passed; 0 failed"),
        "不带种子的 --shuffle 应打印 seed 并全过：{stdout}"
    );

    // `--list` 仍按发现顺序（不打乱）列出。
    let out = Command::new(bin())
        .args(["test", "--list", "--shuffle=7"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --list --shuffle=7");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout={stdout}");
    let listed: Vec<String> = stdout
        .lines()
        .filter_map(|l| l.strip_prefix("test ").map(|s| s.to_string()))
        .collect();
    assert_eq!(
        listed,
        ["t1", "t2", "t3", "t4", "t5"],
        "--list 应保持发现顺序：{stdout}"
    );

    // 坏种子报用法错误（exit 2），不跑测试。
    let out = Command::new(bin())
        .args(["test", "--shuffle=abc"])
        .arg(&src)
        .output()
        .expect("跑 lanc test --shuffle=abc");
    assert_eq!(out.status.code(), Some(2), "坏种子应 exit 2");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("种子"), "stderr={stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 240 轮：`#[test]` 里 `assert_eq`/`assert_ne` 支持 `&str`/`&mut str`/`&String`（内容比较）；
/// 失败时打印带引号的两侧值与可选消息。
#[test]
fn lanc_test_assert_str_refs_report_pass_and_fail() {
    let dir = temp_dir("assert-str");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn pass_str() i64 {
    let a = \"hi\"
    let b = \"hi\"
    let c = \"yo\"
    assert_eq(a, b)
    assert_eq(a, b, \"same\")
    assert_ne(a, c)
    assert_ne(a, c, \"diff\")
    let x = string_from(\"ab\")
    let y = string_from(\"ab\")
    assert_eq(&x, &y)
    let mut m1 = string_from(\"zz\")
    let mut m2 = string_from(\"zz\")
    let r1: &mut str = (&mut m1) as &mut str
    let r2: &mut str = (&mut m2) as &mut str
    assert_eq(r1, r2)
    return 0
}

#[test]
fn fail_str_eq() {
    let a = \"hi\"
    let c = \"yo\"
    assert_eq(a, c, \"greet\")
}

#[test]
fn fail_str_ne() {
    let a = \"hi\"
    let b = \"hi\"
    assert_ne(a, b)
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--jobs", "1"])
        .arg(&src)
        .output()
        .expect("跑 lanc test（&str 断言）");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "有失败应非 0：{stdout}");
    assert!(stdout.contains("test pass_str ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test fail_str_eq ... FAILED (exit 9)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("test fail_str_ne ... FAILED (exit 9)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("assert_eq 失败: greet; left = \"hi\", right = \"yo\""),
        "&str assert_eq 失败应打印带引号两侧值：{stdout}"
    );
    assert!(
        stdout.contains("assert_ne 失败: left = \"hi\", right = \"hi\""),
        "&str assert_ne 失败应打印带引号两侧值：{stdout}"
    );
    assert!(
        !stdout.contains("same") && !stdout.contains("diff"),
        "通过的断言不应打印消息：{stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 2 failed"),
        "stdout={stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 248 轮：`lanc test --fail-fast`——第一个失败后不再启动新测试：未启动的打印
/// `skipped (fail-fast)`，摘要 `...; N skipped (fail-fast)`；`--jobs 1` 严格在首个失败处停；
/// 不带 `--fail-fast` 仍跑完；全通过时与普通模式一致；`--list` 不受影响；帮助列出选项。
#[test]
fn lanc_test_fail_fast_stops_after_first_failure() {
    let dir = temp_dir("fail-fast");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn a() i64 {
    return 0
}

#[test]
fn b() i64 {
    return 1
}

#[test]
fn c() i64 {
    return 0
}
",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(bin())
            .args(["test"])
            .args(args)
            .arg(&src)
            .output()
            .expect("跑 lanc test --fail-fast");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // 严格串行 + --fail-fast：a 通过、b 失败、c 未启动（skipped）。
    let (ok, stdout, stderr) = run(&["--jobs", "1", "--fail-fast"]);
    assert!(!ok, "有失败应非 0：stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("test a ... ok"), "stdout={stdout}");
    assert!(stdout.contains("test b ... FAILED"), "stdout={stdout}");
    assert!(
        stdout.contains("test c ... skipped (fail-fast)"),
        "失败后未启动的测试应标 skipped：{stdout}"
    );
    assert!(
        !stdout.contains("test c ... ok"),
        "fail-fast 后不应再跑 c：{stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 1 failed; 1 skipped (fail-fast)"),
        "摘要应含 skipped：{stdout}"
    );

    // 不带 --fail-fast：c 仍运行，2 通过 1 失败。
    let (ok, stdout, stderr) = run(&["--jobs", "1"]);
    assert!(!ok, "有失败应非 0：stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("test c ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test result: FAILED. 2 passed; 1 failed") && !stdout.contains("skipped"),
        "无 --fail-fast 不应有 skipped：{stdout}"
    );

    // 全通过 + --fail-fast：与普通模式一致（无 skipped）。
    let (ok, stdout, stderr) = run(&["--jobs", "1", "--fail-fast", "--filter", "a"]);
    assert!(ok, "全通过应 exit 0：stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("test result: ok. 1 passed; 0 failed") && !stdout.contains("skipped"),
        "全通过不应 skipped：{stdout}"
    );

    // --list 不受 --fail-fast 影响（列出全部 3 个，exit 0）。
    let (ok, stdout, stderr) = run(&["--list", "--fail-fast"]);
    assert!(ok, "--list 应 exit 0：stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("test a") && stdout.contains("test b") && stdout.contains("test c"),
        "--list 应列出全部测试：{stdout}"
    );

    // 帮助列出 --fail-fast。
    let help = Command::new(bin())
        .args(["--help"])
        .output()
        .expect("跑 lanc --help");
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_out.contains("--fail-fast"),
        "--help 应列出 --fail-fast：{help_out}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 265 轮：`lanc test --retry <N>`——失败测试在 worker 内串行重跑，最多 N 次尝试（1..=20；默认 1）；
/// 通过/未失败测试不重跑；`--retry=3` 等价；重试后仍失败打印 `(after N attempts)`、摘要追加
/// `(retried K test(s), M extra attempt(s))`；`--list` 不重试；`--fail-fast` 只在最终失败后停止；
/// `--jobs` 并行兼容；断言失败（exit 9）也重试；非法/缺值 → exit 2；`--help` 列出 `--retry`。
#[test]
fn lanc_test_retry_reruns_failed_tests() {
    let dir = temp_dir("retry");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn a() i64 {
    return 0
}

#[test]
fn b() i64 {
    return 1
}

#[test]
fn c() i64 {
    return 0
}
",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(bin())
            .args(["test"])
            .args(args)
            .arg(&src)
            .output()
            .expect("跑 lanc test --retry");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // --retry 3：b 重试到 3 次尝试后仍失败；a/c 各只跑一次；摘要带 retried 统计。
    let (ok, stdout, stderr) = run(&["--jobs", "1", "--retry", "3"]);
    assert!(!ok, "有失败应非 0：stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("test a ... ok"), "stdout={stdout}");
    assert!(
        stdout.contains("test b ... FAILED (exit 1) (after 3 attempts)"),
        "失败重试后应标 after 3 attempts：{stdout}"
    );
    assert!(stdout.contains("test c ... ok"), "stdout={stdout}");
    assert!(
        !stdout.contains("test a ... ok (after"),
        "通过的测试不应重试：{stdout}"
    );
    assert!(
        stdout.contains(
            "test result: FAILED. 2 passed; 1 failed (retried 1 test(s), 2 extra attempt(s))"
        ),
        "摘要应带 retried 统计：{stdout}"
    );

    // --retry=3 等价（仅 filter b）。
    let (ok, stdout, stderr) = run(&["--jobs", "1", "--retry=3", "--filter", "b"]);
    assert!(!ok, "有失败应非 0：stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("test b ... FAILED (exit 1) (after 3 attempts)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("(retried 1 test(s), 2 extra attempt(s))"),
        "stdout={stdout}"
    );

    // --retry 1 与默认：无 after / 无 retried。
    for args in [&["--jobs", "1", "--retry", "1"][..], &["--jobs", "1"][..]] {
        let (ok, stdout, stderr) = run(args);
        assert!(!ok, "有失败应非 0：stdout={stdout} stderr={stderr}");
        assert!(
            stdout.contains("test b ... FAILED (exit 1)") && !stdout.contains("after "),
            "{args:?} 不应有重试后缀：{stdout}"
        );
        assert!(
            !stdout.contains("retried"),
            "{args:?} 摘要不应有 retried：{stdout}"
        );
    }

    // 全通过 + --retry 3：exit 0、无重试、无 note。
    let (ok, stdout, stderr) = run(&["--jobs", "1", "--retry", "3", "--filter", "a"]);
    assert!(ok, "全通过应 exit 0：stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("test result: ok. 1 passed; 0 failed") && !stdout.contains("retried"),
        "全通过不应有 retried：{stdout}"
    );

    // --fail-fast + --retry 3 + --jobs 1：b 重试 3 次最终失败后停止，c 标 skipped；摘要带 skipped + retried。
    let (ok, stdout, stderr) = run(&["--jobs", "1", "--fail-fast", "--retry", "3"]);
    assert!(!ok, "有失败应非 0：stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("test b ... FAILED (exit 1) (after 3 attempts)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("test c ... skipped (fail-fast)"),
        "最终失败后应跳过 c：{stdout}"
    );
    assert!(
        stdout.contains(
            "test result: FAILED. 1 passed; 1 failed; 1 skipped (fail-fast) (retried 1 test(s), 2 extra attempt(s))"
        ),
        "摘要应带 skipped + retried：{stdout}"
    );

    // --list 不受影响（不编译/不重试/无 retried）。
    let (ok, stdout, stderr) = run(&["--list", "--retry", "3"]);
    assert!(ok, "--list 应 exit 0：stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("3 tests") && !stdout.contains("retried"),
        "--list 应只列 3 个测试：{stdout}"
    );

    // --jobs 2 + --retry 2：并行下也重试（b 2 次尝试）。
    let (ok, stdout, stderr) = run(&["--jobs", "2", "--retry", "2"]);
    assert!(!ok, "有失败应非 0：stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("test b ... FAILED (exit 1) (after 2 attempts)"),
        "并行下也应重试：{stdout}"
    );
    assert!(
        stdout.contains("(retried 1 test(s), 1 extra attempt(s))"),
        "stdout={stdout}"
    );

    // 断言失败（exit 9）也重试（无自定义 panic handler → 自动注入退出型 handler）。
    let src2 = dir.join("assert.man");
    std::fs::write(&src2, "#[test]\nfn boom() {\n    assert(false)\n}\n").unwrap();
    let out = Command::new(bin())
        .args(["test", "--jobs", "1", "--retry", "2"])
        .arg(&src2)
        .output()
        .expect("跑 lanc test --retry（assert）");
    let so = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "断言失败应非 0：{so}");
    assert!(
        so.contains("test boom ... FAILED (exit 9) (after 2 attempts)"),
        "断言失败也应重试：{so}"
    );
    assert!(
        so.contains("(retried 1 test(s), 1 extra attempt(s))"),
        "stdout={so}"
    );

    // 非法/缺值：exit 2 + 错误提到 --retry。
    for args in [
        vec!["--retry"],
        vec!["--retry", "0"],
        vec!["--retry", "21"],
        vec!["--retry", "abc"],
        vec!["--retry="],
    ] {
        let out = Command::new(bin())
            .arg("test")
            .args(&args)
            .arg(&src)
            .output()
            .expect("跑 lanc test --retry（非法）");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{args:?} 应 exit 2：stderr={err}"
        );
        assert!(
            err.contains("--retry"),
            "{args:?} 错误应提到 --retry：{err}"
        );
    }

    // --help 列出 --retry。
    let help = Command::new(bin())
        .args(["--help"])
        .output()
        .expect("跑 lanc --help");
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_out.contains("--retry"),
        "--help 应列出 --retry：{help_out}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 283 轮：`lanc test --help` / `-h` 打印用法并 exit 0（此前报“暂不支持选项 `--help`” exit 2）；
/// 列出 `--list`/`--filter`/`--exact`/`--jobs`/`--timeout`/`--retry`/`--shuffle`/`--fail-fast`/`--help`，
/// 说明 `#[test]` 返回 i64 与断言/自动 handler；stderr 为空；未知选项仍 exit 2 并点名。
/// 第 315 轮：帮助补全断言/规则/退出码——`()` 返回、禁止 `fn main`、断言失败 exit 9、A1 String 内容、
/// A2 标量元素序列（`left.len()`/`left[i]`、`assert_ne` 相等 `all elements equal`、`&[T;N]` 不支持）、
/// 断言内建不扩展 `==`（OQ-22）、`--retry` 覆盖编译失败/超时/非 0/断言失败、`--list` 不编译。
#[test]
fn lanc_test_help_flag_prints_usage() {
    for flag in ["--help", "-h"] {
        let out = Command::new(bin())
            .args(["test", flag])
            .output()
            .expect("跑 lanc test --help");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(0),
            "lanc test {flag} 应 exit 0：stdout={stdout} stderr={stderr}"
        );
        for needle in [
            "用法：lanc test",
            "--list",
            "--filter",
            "--exact",
            "--jobs",
            "--timeout",
            "--retry",
            "--shuffle",
            "--fail-fast",
            "-h, --help",
            "#[test]",
            "assert_eq",
            // 315：断言/规则/退出码说明。
            "返回 i64 或 ()",
            "fn main",
            "exit 9",
            "String",
            "all elements equal",
            "&[T;N]",
            "不扩展",
            "`--list` 不编译",
            // 321：--filter 不能为空 / --exact 单独使用报错。
            "不能为空",
            "单独使用报错",
        ] {
            assert!(
                stdout.contains(needle),
                "lanc test {flag} 帮助应含 `{needle}`：{stdout}"
            );
        }
        assert!(
            stderr.trim().is_empty(),
            "lanc test {flag} 不应写 stderr：{stderr}"
        );
        assert!(
            !stdout.contains("暂不支持选项"),
            "lanc test {flag} 不应报未知选项：{stdout}"
        );
    }
    let bad = Command::new(bin())
        .args(["test", "--no-such-flag"])
        .output()
        .expect("跑 lanc test 未知选项");
    assert_eq!(
        bad.status.code(),
        Some(2),
        "未知选项应 exit 2：{}",
        String::from_utf8_lossy(&bad.stderr)
    );
    let bad_err = String::from_utf8_lossy(&bad.stderr);
    assert!(
        bad_err.contains("--no-such-flag"),
        "未知选项错误应点名：{bad_err}"
    );
}

/// 第 296 轮（294 设计门 A1，用户/Lead 批准）：`assert_eq`/`assert_ne` 支持 `String` 值——
/// 按内容比较、失败消息带引号两侧值、不 move（断言后仍可使用/移动/再断言）；混用
/// `String` 与 `&String`/`&str` 仍 `E-TYPE-MISMATCH`（不重开 OQ-22）。
#[test]
fn lanc_test_assert_string_values_content_and_messages() {
    let dir = temp_dir("assert-string-values");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn pass_owned_strings() i64 {
    let a = string_from(\"hi\")
    let b = string_from(\"hi\")
    let c = string_from(\"yo\")
    assert_eq(a, b)
    assert_eq(a, b, \"same\")
    assert_ne(a, c)
    assert_ne(a, c, \"diff\")
    // 临时值也可直接断言（取临时引用，不 move）。
    assert_eq(string_from(\"hi\"), string_from(\"hi\"))
    // 断言后仍可使用（借用只覆盖断言语句）、可移动、可再断言。
    assert_eq(string_len(a), 2u64)
    let d = a
    assert_eq(d, b)
    assert(string_eq(d, b))
    let mut m = string_from(\"zz\")
    let e = string_from(\"zz\")
    assert_eq(m, e)
    string_push_str(m, \"!\")
    assert_ne(m, e)
    return 0
}

#[test]
fn fail_owned_eq() {
    let a = string_from(\"hi\")
    let c = string_from(\"yo\")
    assert_eq(a, c, \"greet\")
}

#[test]
fn fail_owned_ne() {
    let a = string_from(\"hi\")
    let b = string_from(\"hi\")
    assert_ne(a, b)
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--jobs", "1"])
        .arg(&src)
        .output()
        .expect("跑 lanc test（String 值断言）");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "有失败应非 0：{stdout} {stderr}");
    assert!(
        stdout.contains("test pass_owned_strings ... ok"),
        "String 值断言通过用例应 ok；stdout={stdout} stderr={stderr}"
    );
    assert!(
        stdout.contains("test fail_owned_eq ... FAILED (exit 9)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("test fail_owned_ne ... FAILED (exit 9)"),
        "stdout={stdout}"
    );
    assert!(
        stdout.contains("assert_eq 失败: greet; left = \"hi\", right = \"yo\""),
        "String 值 assert_eq 失败应打印带引号两侧值：{stdout}"
    );
    assert!(
        stdout.contains("assert_ne 失败: left = \"hi\", right = \"hi\""),
        "String 值 assert_ne 失败应打印带引号两侧值：{stdout}"
    );
    assert!(
        !stdout.contains("same") && !stdout.contains("diff"),
        "通过的断言不应打印消息：{stdout}"
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 2 failed"),
        "stdout={stdout}"
    );

    // 混用 `String` 与 `&String`/`&str`：仍类型不一致拒绝（OQ-22：不引入隐式深比较/混合）。
    for (tag, body) in [
        ("mix-ref", "    let a = string_from(\"hi\")\n    let b = string_from(\"hi\")\n    assert_eq(a, &b)\n"),
        ("mix-str", "    let a = string_from(\"hi\")\n    assert_eq(a, \"hi\")\n"),
        ("mix-ne", "    let a = string_from(\"hi\")\n    let b = string_from(\"hi\")\n    assert_ne(a, &b)\n"),
    ] {
        let bad = dir.join(format!("bad_{tag}.man"));
        std::fs::write(
            &bad,
            format!("#[test]\nfn t() i64 {{\n{body}    return 0\n}}\n"),
        )
        .unwrap();
        let out = Command::new(bin())
            .arg("test")
            .arg(&bad)
            .output()
            .expect("跑 lanc test（混用类型）");
        let so = String::from_utf8_lossy(&out.stdout);
        let se = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success(),
            "{tag}: 混用 String 与引用应编译失败：{so} {se}"
        );
        assert!(
            so.contains("E-TYPE-MISMATCH") || se.contains("E-TYPE-MISMATCH"),
            "{tag}: 应报 E-TYPE-MISMATCH：{so} {se}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 297 轮（294 设计门 A2，用户/Lead 批准）：`assert_eq`/`assert_ne` 支持标量元素的
/// `[T;N]` / `&[T]` / `Vec<T>`——按长度 + 逐元素比较；失败消息给长度或首个不同下标与两侧值
/// （bool `true`/`false`、char 码位、signed/unsigned 按类型）；不 move；`==` 运算符不变。
#[test]
fn lanc_test_assert_sequences_scalar_elements() {
    let dir = temp_dir("assert-seq");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn pass_seq() i64 {
    let a: [i64; 3] = [1i64, 2i64, 3i64]
    let b: [i64; 3] = [1i64, 2i64, 3i64]
    assert_eq(a, b)
    assert_eq(a, b, \"arr\")
    let c: [i64; 3] = [1i64, 2i64, 9i64]
    assert_ne(a, c)
    assert_eq([1i64, 2i64], [1i64, 2i64])
    assert_ne([1i64, 2i64], [1i64, 3i64])
    let u: [u8; 3] = [1u8, 2u8, 3u8]
    let v: [u8; 3] = [1u8, 2u8, 3u8]
    assert_eq(u, v)
    let u2: [u16; 2] = [1u16, 2u16]
    let u3: [u16; 2] = [1u16, 2u16]
    assert_eq(u2, u3)
    let u4: [u32; 2] = [1u32, 2u32]
    let u5: [u32; 2] = [1u32, 2u32]
    assert_eq(u4, u5)
    let u6: [u64; 2] = [1u64, 2u64]
    let u7: [u64; 2] = [1u64, 2u64]
    assert_eq(u6, u7)
    let n1: [i16; 2] = [(-2i16), 3i16]
    let n2: [i16; 2] = [(-2i16), 3i16]
    assert_eq(n1, n2)
    let n3: [i32; 2] = [(-5i32), 7i32]
    let n4: [i32; 2] = [(-5i32), 7i32]
    assert_eq(n3, n4)
    let bo1: [bool; 3] = [true, false, true]
    let bo2: [bool; 3] = [true, false, true]
    assert_eq(bo1, bo2)
    let ch1: [char; 2] = ['a', 'b']
    let ch2: [char; 2] = ['a', 'b']
    assert_eq(ch1, ch2)
    let ch3: [char; 2] = ['a', 'c']
    assert_ne(ch1, ch3)
    // 切片（同类型 &[T]）；Vec 切片
    let s1: [i64; 4] = [1i64, 2i64, 3i64, 4i64]
    let s2: [i64; 4] = [9i64, 2i64, 3i64, 8i64]
    assert_eq(s1[1..3], s2[1..3])
    assert_ne(s1[0..2], s2[0..2])
    assert_ne(a[0..1], a[0..2])
    let mut w: Vec<i64> = vec_new()
    vec_push(w, 1i64)
    vec_push(w, 2i64)
    vec_push(w, 3i64)
    assert_eq(w[0..2], a[0..2])
    assert_ne(w[1..3], a[0..2])
    // Vec：不 move（断言后仍可用/可 push/可再断言）
    let mut v1: Vec<i64> = vec_new()
    let mut v2: Vec<i64> = vec_new()
    vec_push(v1, 1i64)
    vec_push(v1, 2i64)
    vec_push(v2, 1i64)
    vec_push(v2, 2i64)
    assert_eq(v1, v2)
    vec_push(v2, 3i64)
    assert_ne(v1, v2)
    vec_push(v1, 3i64)
    assert_eq(v1, v2)
    // 数组：断言后可移动/再用
    let d = a
    assert_eq(d, b)
    return 0
}

#[test]
fn fail_array_diff() {
    let a: [i64; 3] = [1i64, 2i64, 3i64]
    let b: [i64; 3] = [1i64, 7i64, 3i64]
    assert_eq(a, b, \"arr\")
}

#[test]
fn fail_slice_len() {
    let a: [i64; 3] = [1i64, 2i64, 3i64]
    let b: [i64; 3] = [1i64, 2i64, 3i64]
    assert_eq(a[0..2], b[0..3])
}

#[test]
fn fail_slice_diff() {
    let a: [i64; 4] = [1i64, 2i64, 3i64, 4i64]
    let b: [i64; 4] = [1i64, 2i64, 5i64, 4i64]
    assert_eq(a[0..4], b[0..4], \"slice\")
}

#[test]
fn fail_vec_len() {
    let mut a: Vec<u8> = vec_new()
    let mut b: Vec<u8> = vec_new()
    vec_push(a, 1u8)
    vec_push(b, 1u8)
    vec_push(b, 2u8)
    assert_eq(a, b)
}

#[test]
fn fail_vec_diff() {
    let mut a: Vec<i8> = vec_new()
    let mut b: Vec<i8> = vec_new()
    vec_push(a, (-3i8))
    vec_push(a, 7i8)
    vec_push(b, (-3i8))
    vec_push(b, 9i8)
    assert_eq(a, b)
}

#[test]
fn fail_bool_diff() {
    let a: [bool; 2] = [true, false]
    let b: [bool; 2] = [true, true]
    assert_eq(a, b)
}

#[test]
fn fail_char_diff() {
    let a: [char; 2] = ['a', 'b']
    let b: [char; 2] = ['a', 'c']
    assert_eq(a, b)
}

#[test]
fn fail_ne_equal() {
    let a: [i64; 2] = [5i64, 6i64]
    let b: [i64; 2] = [5i64, 6i64]
    assert_ne(a, b, \"same\")
}
",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["test", "--jobs", "1"])
        .arg(&src)
        .output()
        .expect("跑 lanc test（数组/切片/Vec 断言）");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "有失败应非 0：{stdout} {stderr}");
    assert!(
        stdout.contains("test pass_seq ... ok"),
        "通过用例应 ok；stdout={stdout} stderr={stderr}"
    );
    for line in [
        "assert_eq 失败: arr; left[1] = 2, right[1] = 7",
        "assert_eq 失败: left.len() = 2, right.len() = 3",
        "assert_eq 失败: slice; left[2] = 3, right[2] = 5",
        "assert_eq 失败: left.len() = 1, right.len() = 2",
        "assert_eq 失败: left[1] = 7, right[1] = 9",
        "assert_eq 失败: left[1] = false, right[1] = true",
        "assert_eq 失败: left[1] = 98, right[1] = 99",
        "assert_ne 失败: same; left.len() = 2, all elements equal",
    ] {
        assert!(
            stdout.contains(line),
            "缺少失败消息 `{line}`；stdout={stdout}"
        );
    }
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 8 failed"),
        "stdout={stdout}"
    );

    // 负例：不支持元素/类型 → E-UNSUPPORTED；数组长度不同/类型不同 → E-TYPE-MISMATCH。
    let cases: [(&str, &str, &str); 7] = [
        (
            "float",
            "let a: [f64; 2] = [1.0, 2.0]\n    let b: [f64; 2] = [1.0, 2.0]\n    assert_eq(a, b)\n",
            "E-UNSUPPORTED",
        ),
        (
            "nested",
            "let a: [[i64; 2]; 2] = [[1i64, 2i64], [3i64, 4i64]]\n    let b: [[i64; 2]; 2] = [[1i64, 2i64], [3i64, 4i64]]\n    assert_eq(a, b)\n",
            "E-UNSUPPORTED",
        ),
        (
            "struct-arr",
            "let a: [P; 2] = [P(1i64), P(2i64)]\n    let b: [P; 2] = [P(1i64), P(2i64)]\n    assert_eq(a, b)\n",
            "E-UNSUPPORTED",
        ),
        (
            "vec-string",
            "let mut a: Vec<String> = vec_new()\n    let mut b: Vec<String> = vec_new()\n    vec_push(a, string_from(\"hi\"))\n    vec_push(b, string_from(\"hi\"))\n    assert_eq(a, b)\n",
            "E-UNSUPPORTED",
        ),
        (
            "ref-array",
            "let a: [i64; 2] = [1i64, 2i64]\n    let b: [i64; 2] = [1i64, 2i64]\n    assert_eq(&a, &b)\n",
            "E-UNSUPPORTED",
        ),
        (
            "arr-len",
            "let a: [i64; 2] = [1i64, 2i64]\n    let b: [i64; 3] = [1i64, 2i64, 3i64]\n    assert_eq(a, b)\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "mixed",
            "let a: [i64; 2] = [1i64, 2i64]\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    assert_eq(a, v)\n",
            "E-TYPE-MISMATCH",
        ),
    ];
    for (tag, body, needle) in cases {
        let f = dir.join(format!("bad_{tag}.man"));
        let prelude = if tag == "struct-arr" {
            "struct P { x: i64 }\n"
        } else {
            ""
        };
        std::fs::write(
            &f,
            format!("{prelude}#[test]\nfn t() i64 {{\n    {body}    return 0\n}}\n"),
        )
        .unwrap();
        let r = Command::new(bin())
            .arg("test")
            .arg(&f)
            .output()
            .expect("跑 lanc test（负例）");
        let so = String::from_utf8_lossy(&r.stdout);
        let se = String::from_utf8_lossy(&r.stderr);
        assert!(!r.status.success(), "{tag}: 应编译失败：{so} {se}");
        assert!(
            so.contains(needle) || se.contains(needle),
            "{tag}: 应报 {needle}：{so} {se}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 321 轮：`--filter` 空子串 / `--exact` 未配 `--filter` 必须在读文件/编译前报错 exit 2
/// （此前静默：空子串 `contains("")` 匹配全部测试、`--exact` 单独被忽略照跑全部）。
/// 用「有编译错误的 bad.man」证明校验发生在编译前；正例 `--filter adds --exact` 仍只跑 adds。
#[test]
fn lanc_test_rejects_empty_filter_and_exact_without_filter() {
    let dir = temp_dir("opt-filter");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn adds() i64 {
    return 0
}
#[test]
fn other() i64 {
    return 0
}
",
    )
    .unwrap();
    // 若走到编译会报错；校验应在编译前拦截。
    let bad_src = dir.join("bad.man");
    std::fs::write(
        &bad_src,
        "\
#[test]
fn bad() i64 {
    return undefined_symbol
}
",
    )
    .unwrap();
    let bad = bad_src.to_str().unwrap();
    for args in [
        vec!["test", "--filter", "", bad],
        vec!["test", "--filter=", bad],
        vec!["test", "--list", "--filter=", bad],
    ] {
        let out = Command::new(bin())
            .args(&args)
            .output()
            .expect("跑 lanc test 空 filter");
        let so = String::from_utf8_lossy(&out.stdout);
        let se = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{args:?} 应 exit 2：so={so} se={se}"
        );
        assert!(
            se.contains("`--filter` 不能为空"),
            "{args:?} 应报 `--filter` 不能为空：{se}"
        );
        assert!(
            so.trim().is_empty(),
            "{args:?} 不应输出测试结果/列表（也不应走到编译）：{so}"
        );
    }
    for args in [
        vec!["test", "--exact", bad],
        vec!["test", "--exact", "--list", bad],
    ] {
        let out = Command::new(bin())
            .args(&args)
            .output()
            .expect("跑 lanc test --exact");
        let so = String::from_utf8_lossy(&out.stdout);
        let se = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{args:?} 应 exit 2：so={so} se={se}"
        );
        assert!(
            se.contains("`--exact` 需配合 `--filter"),
            "{args:?} 应报 `--exact` 需配合 `--filter`：{se}"
        );
        assert!(so.trim().is_empty(), "{args:?} 不应输出：{so}");
    }
    // 正例：`--filter adds --exact` / `--filter=adds --exact` 只跑 adds。
    let ok = src.to_str().unwrap();
    for args in [
        vec!["test", "--filter", "adds", "--exact", ok],
        vec!["test", "--filter=adds", "--exact", ok],
    ] {
        let out = Command::new(bin())
            .args(&args)
            .output()
            .expect("跑 lanc test --filter adds --exact");
        let so = String::from_utf8_lossy(&out.stdout);
        let se = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{args:?} 应 exit 0：so={so} se={se}"
        );
        assert!(so.contains("adds"), "{args:?} 应跑 adds：{so}");
        assert!(!so.contains("other"), "{args:?} 不应跑 other：{so}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 322 轮：`lanc test` 数值/取值选项校验回归——`--jobs`(1..=64)、`--timeout`(0..=3600)、`--retry`(1..=20)、
/// `--shuffle=<种子>`(u64)、缺值（`--jobs`/`--timeout`/`--retry`/`--filter` 作为末参数）、未知选项（`-x`/`--nope`）：
/// 全部必须在读文件/编译前报错 exit 2、stderr 点名、stdout 空（用含编译错误的 bad.man 证明未走到编译）。
/// 行为在 321 时已实测正确（本轮补覆盖）；边界正例（jobs=64/timeout=3600/retry=20/shuffle=0/`--shuffle` 随机）正常。
#[test]
fn lanc_test_rejects_invalid_numeric_options_and_missing_values() {
    let dir = temp_dir("opt-num");
    let src = dir.join("t.man");
    std::fs::write(
        &src,
        "\
#[test]
fn adds() i64 {
    return 0
}
#[test]
fn other() i64 {
    return 0
}
",
    )
    .unwrap();
    // 若走到编译会失败；校验应在编译前拦截。
    let bad_src = dir.join("bad.man");
    std::fs::write(
        &bad_src,
        "\
#[test]
fn bad() i64 {
    return undefined_symbol
}
",
    )
    .unwrap();
    let bad = bad_src.to_str().unwrap();
    // (参数（bad.man 由测试追加/不追加见注释）, stderr 应含)
    let bad_cases: Vec<(Vec<&str>, &str)> = vec![
        // 缺值：选项作为末参数（不追加 bad.man，否则会被当作值消费）。
        (vec!["test", "--jobs"], "`--jobs` 需要一个正整数"),
        (vec!["test", "--list", "--jobs"], "`--jobs` 需要一个正整数"),
        (vec!["test", "--timeout"], "`--timeout` 需要秒数"),
        (vec!["test", "--retry"], "`--retry` 需要一个正整数"),
        (vec!["test", "--filter"], "`--filter` 需要一个子串"),
    ];
    for (args, needle) in &bad_cases {
        let out = Command::new(bin())
            .args(args)
            .output()
            .expect("跑 lanc test 缺值");
        let so = String::from_utf8_lossy(&out.stdout);
        let se = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{args:?} 应 exit 2：so={so} se={se}"
        );
        assert!(se.contains(needle), "{args:?} 应报 `{needle}`：{se}");
        assert!(so.trim().is_empty(), "{args:?} 不应输出：{so}");
    }
    // 取值非法（追加 bad.man）：exit 2 + 点名 + 不编译。
    let bad_value_cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["test", "--jobs", "0"], "`--jobs` 必须是 1..=64"),
        (vec!["test", "--jobs", "65"], "`--jobs` 必须是 1..=64"),
        (vec!["test", "--jobs", "abc"], "`--jobs` 必须是 1..=64"),
        (vec!["test", "--jobs=0"], "`--jobs` 必须是 1..=64"),
        (vec!["test", "--jobs="], "`--jobs` 必须是 1..=64"),
        (
            vec!["test", "--timeout", "abc"],
            "`--timeout` 必须是 0..=3600",
        ),
        (
            vec!["test", "--timeout", "3601"],
            "`--timeout` 必须是 0..=3600",
        ),
        (vec!["test", "--timeout=abc"], "`--timeout` 必须是 0..=3600"),
        (vec!["test", "--timeout="], "`--timeout` 必须是 0..=3600"),
        (vec!["test", "--retry", "0"], "`--retry` 必须是 1..=20"),
        (vec!["test", "--retry", "21"], "`--retry` 必须是 1..=20"),
        (vec!["test", "--retry", "abc"], "`--retry` 必须是 1..=20"),
        (vec!["test", "--retry=0"], "`--retry` 必须是 1..=20"),
        (vec!["test", "--retry="], "`--retry` 必须是 1..=20"),
        (
            vec!["test", "--shuffle=abc"],
            "`--shuffle=<种子>` 的种子必须是 0..=18446744073709551615",
        ),
        (
            vec!["test", "--shuffle="],
            "`--shuffle=<种子>` 的种子必须是 0..=18446744073709551615",
        ),
        (
            vec!["test", "--shuffle=-1"],
            "`--shuffle=<种子>` 的种子必须是 0..=18446744073709551615",
        ),
        (vec!["test", "-x"], "`lanc test` 暂不支持选项 `-x`"),
        (vec!["test", "--nope"], "`lanc test` 暂不支持选项 `--nope`"),
    ];
    for (args, needle) in &bad_value_cases {
        let mut full = args.clone();
        full.push(bad);
        let out = Command::new(bin())
            .args(&full)
            .output()
            .expect("跑 lanc test 非法取值");
        let so = String::from_utf8_lossy(&out.stdout);
        let se = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{full:?} 应 exit 2：so={so} se={se}"
        );
        assert!(se.contains(needle), "{full:?} 应报 `{needle}`：{se}");
        assert!(so.trim().is_empty(), "{full:?} 不应输出/不应走到编译：{so}");
    }
    // 边界正例：最大合法值 / 最小值 / `--shuffle` 随机种子 → `--list` 正常。
    let ok = src.to_str().unwrap();
    for args in [
        vec![
            "test",
            "--list",
            "--jobs",
            "64",
            "--timeout",
            "3600",
            "--retry",
            "20",
            "--shuffle=0",
            ok,
        ],
        vec![
            "test",
            "--list",
            "--jobs=1",
            "--timeout=0",
            "--retry=1",
            "--shuffle",
            ok,
        ],
    ] {
        let out = Command::new(bin())
            .args(&args)
            .output()
            .expect("跑 lanc test 边界正例");
        let so = String::from_utf8_lossy(&out.stdout);
        let se = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{args:?} 应 exit 0：so={so} se={se}"
        );
        assert!(
            so.contains("adds") && so.contains("other"),
            "{args:?} --list 应列出两个测试：{so}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 381 轮：**`lanc test` 列表/过滤/无测试的边界**——`--list --filter` 无匹配（exit 0 + `0 tests`，不报错）与
/// 运行态 `--filter` 无匹配（exit 1「没有匹配 `--filter …` 的测试」）语义不同；`--list` 不编译（语法错文件也能列）；
/// 无 `#[test]` 文件/空目录的明确错误；`--list` 多文件合并计数。此前 203/281 只覆盖有匹配的 list/filter。
#[test]
fn lanc_test_list_and_filter_no_match_edges() {
    let dir = temp_dir("listedge");
    let t = dir.join("t.man");
    std::fs::write(
        &t,
        "#[test]\nfn alpha() i64 {\n    return 0\n}\n\n#[test]\nfn beta() i64 {\n    return 0\n}\n",
    )
    .unwrap();
    let bad = dir.join("bad.man");
    // 语法错（return 后缺表达式）：`--list` 不编译，应仍能列出。
    std::fs::write(&bad, "#[test]\nfn broken() i64 {\n    return\n}\n").unwrap();
    let notest = dir.join("notest.man");
    std::fs::write(&notest, "fn helper() i64 {\n    return 0\n}\n").unwrap();
    let empty = dir.join("emptydir");
    std::fs::create_dir_all(&empty).unwrap();
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(bin())
            .arg("test")
            .args(args)
            .output()
            .expect("跑 lanc test");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let ts = t.to_string_lossy().to_string();
    let bs = bad.to_string_lossy().to_string();
    let ns = notest.to_string_lossy().to_string();
    let es = empty.to_string_lossy().to_string();

    // ① `--list --filter zzz` 无匹配：exit 0 + `0 tests`（列表模式不报错）。
    let (code, out, err) = run(&["--list", "--filter", "zzz", &ts]);
    assert_eq!(code, Some(0), "--list 无匹配应 exit 0：out={out} err={err}");
    assert!(out.contains("0 tests"), "应打印 0 tests：{out}");
    assert!(err.is_empty(), "列表模式无匹配不应有 stderr：{err}");

    // ② 运行态 `--filter zzz` 无匹配：exit 1 + 明确说明（不静默当通过）。
    let (code, _, err) = run(&["--filter", "zzz", &ts]);
    assert_eq!(code, Some(1), "运行态无匹配应 exit 1：{err}");
    assert!(
        err.contains("没有匹配") && err.contains("--filter zzz") && err.contains("的测试"),
        "应说明没有匹配 `--filter zzz` 的测试：{err}"
    );

    // ③ `--list` 不编译：语法错文件仍能列出测试名（不报诊断/不失败）。
    let (code, out, err) = run(&["--list", &bs]);
    assert_eq!(
        code,
        Some(0),
        "--list 语法错文件应 exit 0：out={out} err={err}"
    );
    assert!(
        out.contains("broken") && out.contains("1 tests"),
        "--list 应列出 broken 且 1 tests：{out}"
    );
    assert!(!err.contains("error["), "--list 不应编译报诊断：{err}");

    // ④ 没有 `#[test]` 的文件：exit 1 + 明确错误。
    let (code, _, err) = run(&[&ns]);
    assert_eq!(code, Some(1), "无 #[test] 文件应 exit 1：{err}");
    assert!(
        err.contains("没有") && err.contains("#[test]") && err.contains("函数"),
        "应说明文件里没有 #[test] 函数：{err}"
    );

    // ⑤ 空目录：exit 1 + 说明无含 #[test] 的 .man + 跳过目录提示。
    let (code, _, err) = run(&[&es]);
    assert_eq!(code, Some(1), "空目录应 exit 1：{err}");
    assert!(
        err.contains("没有含") && err.contains("#[test]") && err.contains("跳过"),
        "应说明目录里没有含 #[test] 的 .man 并列出跳过项：{err}"
    );

    // ⑥ `--list` 多文件合并：3 个测试（含语法错文件里的）。
    let (code, out, _) = run(&["--list", &ts, &bs]);
    assert_eq!(code, Some(0), "--list 多文件应 exit 0：{out}");
    assert!(
        out.contains("alpha")
            && out.contains("beta")
            && out.contains("broken")
            && out.contains("3 tests"),
        "--list 多文件应合并列出 3 tests：{out}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 420 轮：**多文件模式 `--filter`/`--exact` 也匹配 `文件::测试名` 标签**——多文件目录里 `--list` 显示的标签是
/// `a.man::ok`；旧代码只比测试名：`--filter a.man::ok` 报「没有匹配 `--filter a.man::ok` 的测试」（exit 1），
/// `--exact --filter ok` 把 a/b 两个文件的 `ok` 都跑掉（无法只选一个）。现在 name 或 label 任一命中即可：
/// 旧用法（只给名字）行为不变；给完整标签可精确选到那一个测试。
#[test]
fn lanc_test_filter_and_exact_match_file_labels() {
    let dir = temp_dir("labels");
    let t = dir.join("t");
    std::fs::create_dir_all(&t).unwrap();
    let ok_body = "#[test]\nfn ok() i64 {\n    return 0\n}\n";
    std::fs::write(
        t.join("a.man"),
        format!("{ok_body}\n#[test]\nfn other() i64 {{\n    return 0\n}}\n"),
    )
    .unwrap();
    std::fs::write(t.join("b.man"), ok_body).unwrap();
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(bin())
            .args(args)
            .current_dir(&t)
            .output()
            .expect("跑 lanc test");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① `--list --filter a.man::ok`：只列 a.man::ok（旧代码「没有匹配」exit 1）。
    let (code, out, err) = run(&["test", "--list", "--filter", "a.man::ok", "."]);
    assert_eq!(
        code,
        Some(0),
        "标签过滤应 exit 0（旧代码没有匹配）：out={out} err={err}"
    );
    assert!(out.contains("a.man::ok"), "应列 a.man::ok：{out}");
    assert!(!out.contains("b.man::ok"), "不应列 b.man::ok：{out}");
    assert!(!out.contains("other"), "不应列 other：{out}");

    // ② `--list --exact --filter a.man::ok`：精确标签只选一个。
    let (code, out, err) = run(&["test", "--list", "--exact", "--filter", "a.man::ok", "."]);
    assert_eq!(code, Some(0), "精确标签应 exit 0：out={out} err={err}");
    assert!(
        out.contains("a.man::ok") && !out.contains("b.man::ok"),
        "只应列 a.man::ok：{out}"
    );

    // ③ 旧用法不变：`--exact --filter ok` 仍跑两个文件的 ok（按测试名全等）；`--filter other` 只跑 other。
    let (code, out, err) = run(&["test", "--exact", "--filter", "ok", "."]);
    assert_eq!(code, Some(0), "按测试名 exact 应 exit 0：{err}");
    assert!(
        out.contains("a.man::ok") && out.contains("b.man::ok") && out.contains("2 passed"),
        "按名字 exact 仍应跑两个 ok：{out}"
    );
    let (code, out, err) = run(&["test", "--filter", "other", "."]);
    assert_eq!(code, Some(0), "--filter other 应 exit 0：{err}");
    assert!(
        out.contains("a.man::other") && out.contains("1 passed"),
        "只应跑 a.man::other：{out}"
    );

    // ④ 单文件模式：label == name，行为不变；`--exact --filter a.man` 不匹配（不是完整标签）→ exit 1。
    let (code, out, err) = run(&["test", "--filter", "ok", "a.man"]);
    assert_eq!(code, Some(0), "单文件过滤应 exit 0：{err}");
    assert!(out.contains("test ok ... ok"), "单文件应跑 ok：{out}");
    let (code, out, err) = run(&["test", "--exact", "--filter", "a.man", "."]);
    assert_eq!(code, Some(1), "非完整标签应 exit 1：out={out} err={err}");
    assert!(err.contains("没有匹配"), "应报没有匹配：{err}");
    let _ = std::fs::remove_dir_all(&dir);
}
