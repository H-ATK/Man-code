//! `manc` 的端到端测试：真的起进程，真的看退出码。

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn manc() -> Command {
    Command::new(env!("CARGO_BIN_EXE_manc"))
}

fn examples(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    path.to_string_lossy().into_owned()
}

fn temp_file(tag: &str, content: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("manc-test-{}-{tag}.man", std::process::id()));
    std::fs::write(&path, content).unwrap();
    path
}

fn run(args: &[&str]) -> Output {
    manc().args(args).output().expect("启动 manc 失败")
}

/// 第 264 轮（P-18，待修专项）：运行编译产物。CI 上曾偶发“编译成功但运行产物 stdout 为空/
/// 进程瞬时失败”（旧 `manc` 测试；疑似 Defender 扫描或进程启动瞬时问题），导致误红。
/// 对“stdout 与 stderr 都为空”的静默结果做有限重试（最多 5 次、间隔 200ms）；其余结果原样返回，
/// 不掩盖真正的输出错误。启动失败也重试后带 exe 路径报错。
fn run_built(exe: &Path) -> Output {
    let mut last: Option<String> = None;
    for attempt in 0..5 {
        match Command::new(exe).output() {
            Ok(out) => {
                if !out.stdout.is_empty() || !out.stderr.is_empty() {
                    return out;
                }
                last = Some(format!("静默退出（退出码 {:?}）", out.status.code()));
                if attempt == 4 {
                    return out;
                }
            }
            Err(e) => {
                last = Some(format!("无法启动产物：{e}"));
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    panic!(
        "运行产物失败（已重试 5 次）：{}；exe={}",
        last.unwrap_or_default(),
        exe.display()
    );
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

// ---------------------------------------------------------------- 基本行为

#[test]
fn check_clean_file_exits_zero() {
    let out = run(&["--check", &examples("hello.man")]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(
        stderr(&out).is_empty(),
        "干净文件不该有输出: {}",
        stderr(&out)
    );
}

#[test]
fn help_and_version() {
    let help = run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(stdout(&help).contains("--mem-report"));

    let version = run(&["--version"]);
    assert_eq!(version.status.code(), Some(0));
    assert!(stdout(&version).contains("manc"));
}

#[test]
fn missing_file_is_usage_error() {
    let out = run(&["--check", "no-such-file.man"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("读不到"));
}

#[test]
fn unknown_flag_is_usage_error() {
    let out = run(&["--nope", "x.man"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("未知选项"));
}

// ---------------------------------------------------------------- 诊断

#[test]
fn undefined_name_is_an_error_with_caret() {
    let file = temp_file("undefined", "let a = 1\nprint b\n");
    let out = run(&["--check", file.to_str().unwrap()]);

    assert_eq!(out.status.code(), Some(1));
    let text = stderr(&out);
    assert!(text.contains("error[E0101]"), "实际输出:\n{text}");
    assert!(text.contains("^"), "应该有 caret 定位:\n{text}");
    assert!(text.contains("1 个错误"), "应该有摘要:\n{text}");
}

#[test]
fn parse_error_stops_before_sema() {
    let file = temp_file("parse", "let = 1\n");
    let out = run(&["--check", file.to_str().unwrap()]);

    assert_eq!(out.status.code(), Some(1));
    let text = stderr(&out);
    assert!(text.contains("error["), "实际输出:\n{text}");
}

// ---------------------------------------------------------------- 内存报告

#[test]
fn mem_report_shows_the_real_numbers() {
    let out = run(&["--check", "--mem-report", &examples("fn.man")]);
    assert_eq!(out.status.code(), Some(0));

    // 报告是被请求的产物，走 stdout，这样能重定向到文件
    let text = stdout(&out);
    assert!(text.contains("peak stack"), "实际输出:\n{text}");
    assert!(text.contains("40B"), "fn.man 的峰值应该是 40B:\n{text}");
    assert!(text.contains("OK"), "实际输出:\n{text}");
}

#[test]
fn mem_report_marks_recursion_unbounded() {
    let out = run(&["--check", "--mem-report", &examples("budget.man")]);
    assert_eq!(out.status.code(), Some(0), "警告不该影响退出码");

    let report = stdout(&out);
    assert!(report.contains("unbounded"), "实际输出:\n{report}");

    // 警告仍然走 stderr
    let warnings = stderr(&out);
    assert!(warnings.contains("W0203"), "实际输出:\n{warnings}");
}

#[test]
fn warnings_do_not_fail_the_build() {
    let out = run(&["--check", &examples("budget.man")]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stderr(&out).contains("warning:"));
}

// ---------------------------------------------------------------- 代码生成

#[test]
fn emit_ir_prints_to_stdout() {
    let out = run(&["--emit=ir", &examples("hello.man")]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    let text = stdout(&out);
    assert!(text.contains("define i32 @main()"), "实际输出:\n{text}");
    assert!(text.contains("call i32 @puts"), "实际输出:\n{text}");
}

#[test]
fn unsupported_construct_reports_e0300() {
    // 浮点变量还没进代码生成
    let file = temp_file("unsupported", "let x = 1.5\n");
    let out = run(&["--emit=ir", file.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("E0300"),
        "实际输出:\n{}",
        stderr(&out)
    );
}

/// 里程碑：`examples/` 五个文件全部编译成功，且输出逐字节正确。
#[test]
fn all_examples_compile_and_run() {
    if !clang_available() {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let expected: &[(&str, &str)] = &[
        ("hello.man", "Hello Man\n"),
        (
            "interp.man",
            "我在Man家里,a = 42\n字面量: @a  |  插值: 42\n",
        ),
        ("fn.man", "x = 3\nsum(1..100) = 5050\n5053\n"),
        (
            "loop.man",
            "奇数: 1\n奇数: 3\n奇数: 5\n奇数: 7\n奇数: 9\nk = 0\nk = 1\nk = 2\nB\n",
        ),
        (
            "budget.man",
            "fib(0) = 0\nfib(1) = 1\nfib(2) = 1\nfib(3) = 2\nfib(4) = 3\n\
             fib(5) = 5\nfib(6) = 8\nfib(7) = 13\nfib(8) = 21\nfib(9) = 34\n",
        ),
    ];

    let dir = std::env::temp_dir().join(format!("manc-examples-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    for (name, want) in expected {
        let exe = dir.join(format!("{}.exe", name.trim_end_matches(".man")));
        let out = run(&[&examples(name), "-o", exe.to_str().unwrap()]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name} 编译失败:\n{}",
            stderr(&out)
        );

        let program = run_built(&exe);
        let got = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
        assert_eq!(&got, want, "{name} 的输出不对");
    }
}

fn clang_available() -> bool {
    Command::new("clang")
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

#[test]
fn end_to_end_compiles_and_runs() {
    if !clang_available() {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let dir = std::env::temp_dir().join(format!("manc-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("hello.exe");

    let out = run(&[&examples("hello.man"), "-o", exe.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "编译失败:\n{}", stderr(&out));
    assert!(exe.exists(), "产物不存在: {}", exe.display());

    let program = run_built(&exe);
    assert_eq!(String::from_utf8_lossy(&program.stdout).trim(), "Hello Man");
}

#[test]
fn end_to_end_functions() {
    if !clang_available() {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_file(
        "funcs",
        "fn add a: i64, b: i64 -> i64 {\n    return a + b\n}\n\
         fn square x: i64 -> i64 {\n    return x * x\n}\n\
         print add(square(2), 5)\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-fn-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("funcs.exe");

    let out = run(&[file.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "编译失败:\n{}", stderr(&out));

    let program = run_built(&exe);
    // add(square(2), 5) = 4 + 5 = 9
    assert_eq!(String::from_utf8_lossy(&program.stdout).trim(), "9");
}

#[test]
fn mutual_recursion_compiles() {
    if !clang_available() {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // 会死循环，所以只编译不运行：验证 LLVM 接受「先调用后定义」
    let file = temp_file(
        "mutual",
        "fn a x: i64 -> i64 {\n    return b(x)\n}\nfn b x: i64 -> i64 {\n    return a(x)\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-mut-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("mutual.exe");

    let out = run(&[file.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "编译失败:\n{}", stderr(&out));
    assert!(exe.exists());
}

#[test]
fn end_to_end_control_flow() {
    if !clang_available() {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_file(
        "flow",
        "fn fib n: i64 -> i64 {\n    if n < 2 {\n        return n\n    }\n    return fib(n - 1) + fib(n - 2)\n}\n\
         \n\
         let mut i = 0\nwhile i < 10 {\n    let v = fib i\n    print v\n    i += 1\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-flow-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("flow.exe");

    let out = run(&[file.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "编译失败:\n{}", stderr(&out));

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout);
    let numbers: Vec<&str> = stdout.split_whitespace().collect();
    assert_eq!(
        numbers,
        vec!["0", "1", "1", "2", "3", "5", "8", "13", "21", "34"]
    );
}

#[test]
fn end_to_end_for_and_break() {
    if !clang_available() {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_file(
        "loops",
        "let mut sum = 0\nfor k in 1..6 {\n    sum += k\n}\nprint sum\n\
         let mut n = 0\nwhile true {\n    n += 1\n    if n > 3 {\n        break\n    }\n}\nprint n\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-loops-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("loops.exe");

    let out = run(&[file.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "编译失败:\n{}", stderr(&out));

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout);
    let values: Vec<&str> = stdout.split_whitespace().collect();
    assert_eq!(values, vec!["15", "4"]);
}

#[test]
fn bom_is_stripped_before_column_counting() {
    // 记事本保存的 UTF-8 会带 BOM：诊断的列号不能因此偏移
    let mut content = String::from("\u{feff}");
    content.push_str("fn main -> i32 {\n    return 0\n}\n");
    let file = temp_file("bom", &content);

    let out = run(&["--check", file.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));

    // 有 BOM 时列号仍应从 1 开始
    let file = temp_file("bom2", "\u{feff}print nope\n");
    let out = run(&["--check", file.to_str().unwrap()]);
    assert!(
        stderr(&out).contains(":1:7:"),
        "列号不对:\n{}",
        stderr(&out)
    );
}
#[test]
fn end_to_end_computes_and_prints_numbers() {
    if !clang_available() {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_file(
        "numbers",
        "let a = 6\nlet b = 7\nlet mut sum = 0\nsum += a * b\nprint sum / 2\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-num-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("numbers.exe");

    let out = run(&[file.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "编译失败:\n{}", stderr(&out));

    let program = run_built(&exe);
    // (0 + 6*7) / 2 = 21
    assert_eq!(String::from_utf8_lossy(&program.stdout).trim(), "21");
}
