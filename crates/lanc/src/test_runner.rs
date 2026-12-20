//! 第 187 轮：`lanc test` MVP —— 运行 `#[test]` 函数。
//!
//! 范围（不是完整测试框架）：
//! - 测试源**不得定义 `fn main`**（本命令为每个测试生成入口）；
//! - `#[test] fn name()`（返回 `()`）或 `#[test] fn name() -> i64`；返回 `i64` 时 0=通过、非 0=失败；
//! - 每个测试独立编译 + 运行（互不污染；失败不会掩盖其它测试）；
//! - 第 190 轮：`--list`（只列名字、不编译）、`--filter <子串>`（可配 `--exact`）选测试；
//! - 第 198 轮：**失败时捕获并显示测试的 stdout/stderr**（失败消息/定位）；**`--jobs <N>` 并行**
//!   （默认 `min(可用 CPU, 4)`；结果仍按测试声明顺序输出）；**多文件/目录发现**
//!   （`lanc test <目录>` 递归找 `*.man` 中带 `#[test]` 的文件；多文件时标签为 `文件::测试名`）；
//! - 第 200 轮：**`--timeout <秒>`**（默认 **60s**；`0` = 不限）：超时 kill + wait 回收子进程、计为失败
//!   （`FAILED (超时 Ns)`）；stdout/stderr 由独立线程并发读取；配合 `loop {}` panic handler 兜底，不再无限挂住；
//! - 第 218 轮：**`--shuffle[=<种子>]`**：按种子（SplitMix64 + Fisher–Yates）打乱测试执行顺序并打印
//!   `shuffle seed: <N>`（同一 seed 可复现；不带种子用当前时间）；`--list` 仍按发现顺序列出、不打乱；
//! - 第 248 轮：**`--fail-fast`**：第一个失败出现后**不再启动新测试**（已启动的并行测试跑完）；
//!   未启动的按声明顺序打印 `skipped (fail-fast)`，摘要为 `...; N skipped (fail-fast)`；`--jobs 1` 时
//!   严格在第一个失败处停止；`--list` 不受影响；
//! - 第 265 轮：**`--retry <N>`**（默认 1 = 不重试；1..=20）：单个测试失败（含编译失败/超时/非 0 退出）
//!   时在 worker 内**串行重跑**，最多 N 次尝试；只有最终仍失败才计失败/触发 `--fail-fast`；重试后通过
//!   打印 `ok (after N attempts)`，最终失败打印 `FAILED (...)(after N attempts)`；摘要末尾追加
//!   ` (retried K test(s), M extra attempt(s))`（仅 K>0 时）；`--list` 不重试、`--jobs`/`--shuffle`/
//!   `--filter`/`--exact`/`--fail-fast` 均兼容；`--retry 0`/非数字/缺值 → 用法错误 exit 2；
//! - 第 321 轮：`--filter` 空子串 → 错误 exit 2（此前静默匹配全部）；`--exact` 未配 `--filter` → 错误 exit 2（此前静默跑全部）；
//! - 第 420 轮：`--filter`/`--exact` 同时匹配**测试名**与多文件标签 `文件::测试名`（旧只比测试名 → 多文件里
//!   `--filter a.man::ok` 报「没有匹配」、`--exact --filter ok` 同跑所有文件的 `ok`；现在按标签可精确选一个）；
//! - 不支持参数、方法 `self`、断言宏；后续轮次再补。
//! - **第 211 轮起自动注入 `#[panic_handler]`**：测试源没写 handler 时，harness 注入
//!   `extern "C" fn exit(code: i32)`（若源文件未自行声明）+ 退出型 handler（`exit(9)`）→
//!   `assert`/`assert_eq`/越界/溢出等 panic 立即以 `FAILED (exit 9)` 结束（不再 `E-NO-PANIC-HANDLER` 或等超时）；
//!   用户自己写的 `#[panic_handler]` **不被覆盖**（若用 `loop {}`，失败仍等 `--timeout`，默认 60s）。
//!
//! 退出码：至少一个测试且全部通过 = 0；有失败/无测试/用法错误 = 非 0。
//! 测试返回 i64 0=通过、非 0=失败；0..=255 之外的返回码归一为 1（避免 POSIX 低 8 位把 256 当成 0）。

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use l_frontend::ast::{Item, ScalarTy, Type};
use l_frontend::parse;

struct TestFn {
    name: String,
    returns_i64: bool,
}

struct SourceFile {
    display: String,
    src: String,
    tests: Vec<TestFn>,
}

struct TestCase {
    /// 打印用标签：单文件 = 测试名；多文件/目录 = `文件::测试名`。
    label: String,
    /// 原始测试名（`--filter` 只匹配它）。
    name: String,
    src: String,
    returns_i64: bool,
}

enum Outcome {
    Passed,
    Failed {
        headline: String,
        details: Vec<String>,
    },
}

fn find_tests(program: &l_frontend::ast::Program) -> Result<Vec<TestFn>, String> {
    if program
        .items
        .iter()
        .any(|it| matches!(it, Item::Fn(f) if f.name == "main"))
    {
        return Err("测试源文件不能定义 fn main（`lanc test` 会为每个测试生成入口）".to_string());
    }
    let mut out = Vec::new();
    for it in &program.items {
        let Item::Fn(f) = it else {
            continue;
        };
        if !f.attrs.iter().any(|a| a.name == "test") {
            continue;
        }
        if f.is_decl {
            return Err(format!("测试函数 `{}` 不能只有声明", f.name));
        }
        if f.receiver.is_some() {
            return Err(format!("测试函数 `{}` 不能是方法（暂不支持 self）", f.name));
        }
        if !f.params.is_empty() {
            return Err(format!("测试函数 `{}` 暂不支持参数", f.name));
        }
        let returns_i64 = match &f.ret {
            None => false,
            Some(Type::Scalar(ScalarTy::I64)) => true,
            Some(_) => {
                return Err(format!(
                    "测试函数 `{}` 必须返回 i64 或 ()（0=通过；非 0=失败）",
                    f.name
                ))
            }
        };
        out.push(TestFn {
            name: f.name.clone(),
            returns_i64,
        });
    }
    Ok(out)
}

/// 第 211 轮：源文件没有 `#[panic_handler]` 时由 harness 自动注入退出型 handler（`exit(9)`），
/// 让 `assert`/`assert_eq`/越界/溢出等 panic 的失败**立即**以退出码 9 结束，而不是编译报
/// `E-NO-PANIC-HANDLER` 或等 `--timeout`。忽略整行注释里的同名文本。
fn has_panic_handler(src: &str) -> bool {
    src.lines().any(|line| {
        let t = line.trim_start();
        !t.starts_with("//") && t.contains("#[panic_handler]")
    })
}

/// 源文件是否自己声明了 `exit`（如 `extern "C" fn exit(code: i32)`）；有则注入的 handler 直接调用它。
fn has_exit_decl(src: &str) -> bool {
    src.lines().any(|line| {
        let t = line.trim_start();
        !t.starts_with("//") && t.contains("fn exit(")
    })
}

fn harness(src: &str, name: &str, returns_i64: bool) -> String {
    // 第 199 轮 P1 修复（Unix 退出码）：POSIX 退出码只保留低 8 位，测试返回 256/512 会变成 0
    // → 被误判为通过（Windows 不会）。这里在生成的 main 里把 0..=255 之外的非 0 返回码归一为 1；
    // 1..=255 保留（保持 `FAILED (exit N)` 的可读消息）。
    let body = if returns_i64 {
        format!(
            "    let __t = {name}()\n    if __t < 0i64 || __t > 255i64 {{\n        return 1i64\n    }}\n    return __t\n"
        )
    } else {
        format!("    {name}()\n    return 0\n")
    };
    // 第 211 轮：没写 `#[panic_handler]` 时自动注入退出型 handler（不覆盖用户自己写的 handler）。
    let panic_support = if has_panic_handler(src) {
        String::new()
    } else if has_exit_decl(src) {
        "\n#[panic_handler]\nfn __lanc_test_panic() ! {\n    exit(9)\n    loop { }\n}\n".to_string()
    } else {
        "\nextern \"C\" fn exit(code: i32)\n\n#[panic_handler]\nfn __lanc_test_panic() ! {\n    exit(9)\n    loop { }\n}\n"
            .to_string()
    };
    format!("{src}{panic_support}\nfn main() i64 {{\n{body}}}\n")
}

/// 扫描目录：递归找 `*.man`；跳过构建/工具/文档目录，按路径排序保证确定性。
fn collect_man_files(
    dir: &Path,
    base: &Path,
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("读目录 `{}` 失败：{e}", dir.display()))?;
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if p.is_dir() {
            if matches!(
                name.as_str(),
                "target" | ".git" | "dist" | "workspace" | "docs" | "node_modules"
            ) {
                continue;
            }
            collect_man_files(&p, base, out)?;
        } else if p.extension().and_then(|s| s.to_str()) == Some("man") {
            let rel = p
                .strip_prefix(base)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, p));
        }
    }
    Ok(())
}

/// 读一个源文件并解析出测试；`report_diags` 为真时打印解析诊断。
fn load_source(
    display: &str,
    path: &Path,
    require_test: bool,
) -> Result<Option<SourceFile>, ExitCode> {
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误：读不到 `{}`：{e}", path.display());
            return Err(ExitCode::from(2));
        }
    };
    // 目录发现时，快速跳过明显不含 `#[test]` 的文件（避免对普通示例报错）；
    // 显式传入的文件必须含测试。
    if !require_test && !src.contains("#[test]") {
        return Ok(None);
    }
    let parsed = parse(&src);
    if crate::report(&src, false, &parsed.diags) {
        return Err(ExitCode::FAILURE);
    }
    let tests = match find_tests(&parsed.program) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("错误：{e}");
            return Err(ExitCode::FAILURE);
        }
    };
    if tests.is_empty() {
        if require_test {
            eprintln!("错误：`{display}` 里没有 `#[test]` 函数");
            return Err(ExitCode::FAILURE);
        }
        return Ok(None);
    }
    Ok(Some(SourceFile {
        display: display.to_string(),
        src,
        tests,
    }))
}

/// `(exit_code, timed_out, stdout, stderr)`。
type RunOutput = (Option<i32>, bool, Vec<u8>, Vec<u8>);

/// 第 200 轮：跑测试可执行文件并支持**超时**。stdout/stderr 由两个线程并发读取（避免管道写满死锁）；
/// 超时则 `kill` + `wait` 回收子进程（不留孤儿）。
fn run_test_exe(exe: &Path, timeout: Option<Duration>) -> std::io::Result<RunOutput> {
    let mut child = Command::new(exe)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let out_pipe = child.stdout.take();
    let err_pipe = child.stderr.take();
    let out_h = std::thread::spawn(move || {
        let mut v = Vec::new();
        if let Some(mut s) = out_pipe {
            let _ = s.read_to_end(&mut v);
        }
        v
    });
    let err_h = std::thread::spawn(move || {
        let mut v = Vec::new();
        if let Some(mut s) = err_pipe {
            let _ = s.read_to_end(&mut v);
        }
        v
    });
    let deadline = timeout.map(|d| Instant::now() + d);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait()? {
            Some(s) => break s,
            None => {
                if let Some(dl) = deadline {
                    if Instant::now() >= dl {
                        timed_out = true;
                        let _ = child.kill();
                        break child.wait()?;
                    }
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    };
    let out = out_h.join().unwrap_or_default();
    let err = err_h.join().unwrap_or_default();
    Ok((status.code(), timed_out, out, err))
}

fn push_output(details: &mut Vec<String>, label: &str, bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    if !text.trim().is_empty() {
        details.push(format!("    {label}:"));
        for line in text.lines() {
            details.push(format!("        {line}"));
        }
    }
}

fn run_one(
    self_exe: &Path,
    dir: &Path,
    idx: usize,
    case: &TestCase,
    timeout: Option<Duration>,
) -> Outcome {
    let tmp_src = dir.join(format!("t{idx}.man"));
    let exe = dir.join(format!("t{idx}.exe"));
    let text = harness(&case.src, &case.name, case.returns_i64);
    if let Err(e) = std::fs::write(&tmp_src, text) {
        return Outcome::Failed {
            headline: format!("FAILED (写临时源失败：{e})"),
            details: Vec::new(),
        };
    }
    let comp = match Command::new(self_exe)
        .arg("-o")
        .arg(&exe)
        .arg(&tmp_src)
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            return Outcome::Failed {
                headline: format!("FAILED (启动编译失败：{e})"),
                details: Vec::new(),
            }
        }
    };
    if !comp.status.success() {
        let mut details = Vec::new();
        for line in String::from_utf8_lossy(&comp.stderr).lines() {
            details.push(format!("    {line}"));
        }
        return Outcome::Failed {
            headline: "FAILED (编译失败)".to_string(),
            details,
        };
    }
    match run_test_exe(&exe, timeout) {
        Ok((code, timed_out, so, se)) => {
            // 第 198 轮：失败时显示测试的 stdout/stderr（失败消息/定位；通过的测试不刷屏）。
            let mut details = Vec::new();
            push_output(&mut details, "stdout", &so);
            push_output(&mut details, "stderr", &se);
            if timed_out {
                let secs = timeout
                    .map(|d| {
                        if d.subsec_nanos() == 0 {
                            format!("{}", d.as_secs())
                        } else {
                            format!("{}", d.as_secs_f64())
                        }
                    })
                    .unwrap_or_else(|| "?".to_string());
                return Outcome::Failed {
                    headline: format!("FAILED (超时 {secs}s)"),
                    details,
                };
            }
            if code == Some(0) {
                Outcome::Passed
            } else {
                Outcome::Failed {
                    headline: format!("FAILED (exit {})", code.unwrap_or(-1)),
                    details,
                }
            }
        }
        Err(e) => Outcome::Failed {
            headline: format!("FAILED (运行失败：{e})"),
            details: Vec::new(),
        },
    }
}

/// 第 218 轮：确定性洗牌（SplitMix64 + Fisher–Yates）。同一 seed 顺序可复现。
fn shuffle_cases(cases: &mut [TestCase], seed: u64) {
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    for i in (1..cases.len()).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        cases.swap(i, j);
    }
}

/// 运行 `lanc test [--list] [--filter <子串>] [--exact] [--jobs <N>] [--timeout <秒>] [--retry <N>] [--shuffle[=<种子>]] <文件或目录>...`。
pub fn run(args: &[String]) -> ExitCode {
    // 第 283 轮：`lanc test --help` / `-h`——打印用法并 exit 0（此前走未知选项分支报
    // “暂不支持选项 `--help`” exit 2；`lanc --help` 虽有 test 一行，但子命令内无帮助）。
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("用法：lanc test [--list] [--filter <子串>] [--exact] [--jobs <N>] [--timeout <秒>] [--retry <N>] [--shuffle[=<种子>]] [--fail-fast] <文件或目录>...");
        println!("  --list             只列测试名（不编译/不运行）");
        println!("  --filter <子串>    只跑名字含子串的测试（多文件时 `文件::测试名` 标签也可匹配；配 --exact 为全等；不能为空）");
        println!("  --exact            配合 --filter：测试名或 `文件::测试名` 标签完全相等（单独使用报错）");
        println!("  --jobs <N>         并行 worker 数（1..=64）");
        println!("  --timeout <秒>     单测超时（默认 60；0=不限）；超时 kill 并判失败");
        println!("  --retry <N>        失败测试最多 N 次尝试（1..=20；默认 1=不重试）");
        println!("  --shuffle[=<种子>] 打乱执行顺序（确定性洗牌；打印 seed）");
        println!("  --fail-fast        首个失败后不再启动新测试");
        println!("  -h, --help         显示本帮助");
        // 第 315 轮：帮助补全断言/规则/退出码说明（A1 String、A2 序列、`()` 返回、`fn main` 禁止、断言失败 exit 9、`&[T;N]` 边界）。
        println!("说明：`#[test]` 函数返回 i64 或 ()（i64 0 / () = 通过；非 0 = 失败）；不能定义 `fn main`（自动生成入口）；无 `#[panic_handler]` 时自动注入退出型 handler；");
        println!("      失败时显示 stdout/stderr；断言失败 exit 9；`--retry` 对编译失败/超时/非 0 退出/断言失败都重试；`--list` 不编译。");
        println!("      断言 `assert(cond[, msg])` / `assert_eq(a, b[, msg])` / `assert_ne(a, b[, msg])`：标量、`&str`/`&String`/`String` 值（按内容、引号打印）；");
        println!("      标量元素（整数/bool/char）的 `[T;N]` 值、`&[T]`/`&mut [T]`、`Vec<T>`（逐元素：`left.len()`/`left[i]`；`assert_ne` 相等时 `left.len() = N, all elements equal`；");
        println!(
            "      `&[T;N]`/浮点/引用/聚合/String 元素不支持）；断言内建不扩展 `==`（OQ-22）。"
        );
        return ExitCode::SUCCESS;
    }
    let mut paths: Vec<String> = Vec::new();
    let mut list = false;
    let mut exact = false;
    let mut filter: Option<String> = None;
    let mut jobs: Option<usize> = None;
    let mut timeout_secs: Option<u64> = None;
    // 第 248 轮：`--fail-fast`——第一个失败后不再启动新测试。
    let mut fail_fast = false;
    // 第 218 轮：`--shuffle` = 随机种子（时间）；`--shuffle=<N>` = 指定种子。
    let mut shuffle: Option<Option<u64>> = None;
    // 第 265 轮：`--retry <N>`——失败测试重跑，最多 N 次尝试（默认 1 = 不重试）。
    let mut retry: usize = 1;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--list" => list = true,
            "--exact" => exact = true,
            "--fail-fast" => fail_fast = true,
            "--filter" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("错误：`--filter` 需要一个子串");
                    return ExitCode::from(2);
                }
                filter = Some(args[i].clone());
            }
            _ if a.starts_with("--filter=") => {
                filter = Some(a["--filter=".len()..].to_string());
            }
            "--jobs" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("错误：`--jobs` 需要一个正整数");
                    return ExitCode::from(2);
                }
                match args[i].parse::<usize>() {
                    Ok(n) if (1..=64).contains(&n) => jobs = Some(n),
                    _ => {
                        eprintln!("错误：`--jobs` 必须是 1..=64 的整数");
                        return ExitCode::from(2);
                    }
                }
            }
            _ if a.starts_with("--jobs=") => match a["--jobs=".len()..].parse::<usize>() {
                Ok(n) if (1..=64).contains(&n) => jobs = Some(n),
                _ => {
                    eprintln!("错误：`--jobs` 必须是 1..=64 的整数");
                    return ExitCode::from(2);
                }
            },
            "--timeout" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("错误：`--timeout` 需要秒数（0 = 不限）");
                    return ExitCode::from(2);
                }
                match args[i].parse::<u64>() {
                    Ok(n) if n <= 3600 => timeout_secs = Some(n),
                    _ => {
                        eprintln!("错误：`--timeout` 必须是 0..=3600 的整数秒（0 = 不限）");
                        return ExitCode::from(2);
                    }
                }
            }
            _ if a.starts_with("--timeout=") => match a["--timeout=".len()..].parse::<u64>() {
                Ok(n) if n <= 3600 => timeout_secs = Some(n),
                _ => {
                    eprintln!("错误：`--timeout` 必须是 0..=3600 的整数秒（0 = 不限）");
                    return ExitCode::from(2);
                }
            },
            "--retry" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("错误：`--retry` 需要一个正整数（1..=20；1 = 不重试）");
                    return ExitCode::from(2);
                }
                match args[i].parse::<usize>() {
                    Ok(n) if (1..=20).contains(&n) => retry = n,
                    _ => {
                        eprintln!("错误：`--retry` 必须是 1..=20 的整数（1 = 不重试）");
                        return ExitCode::from(2);
                    }
                }
            }
            _ if a.starts_with("--retry=") => match a["--retry=".len()..].parse::<usize>() {
                Ok(n) if (1..=20).contains(&n) => retry = n,
                _ => {
                    eprintln!("错误：`--retry` 必须是 1..=20 的整数（1 = 不重试）");
                    return ExitCode::from(2);
                }
            },
            "--shuffle" => shuffle = Some(None),
            _ if a.starts_with("--shuffle=") => match a["--shuffle=".len()..].parse::<u64>() {
                Ok(n) => shuffle = Some(Some(n)),
                Err(_) => {
                    eprintln!(
                        "错误：`--shuffle=<种子>` 的种子必须是 0..=18446744073709551615 的整数"
                    );
                    return ExitCode::from(2);
                }
            },
            _ if a.starts_with('-') => {
                eprintln!("错误：`lanc test` 暂不支持选项 `{a}`");
                return ExitCode::from(2);
            }
            _ => paths.push(a.clone()),
        }
        i += 1;
    }
    // 第 321 轮：选项组合/取值校验——`--filter` 不能为空子串（否则 `contains("")` 静默匹配全部）；
    // `--exact` 必须配 `--filter`（此前单独使用被静默忽略 → 跑全部测试）。都在读文件/编译前报错 exit 2。
    if let Some(f) = &filter {
        if f.is_empty() {
            eprintln!("错误：`--filter` 不能为空子串（配 `--exact` 时须给完整测试名）");
            return ExitCode::from(2);
        }
    }
    if exact && filter.is_none() {
        eprintln!("错误：`--exact` 需配合 `--filter <子串>` 使用（测试名必须完全相等）");
        return ExitCode::from(2);
    }
    if paths.is_empty() {
        eprintln!(
            "用法：lanc test [--list] [--filter <子串>] [--exact] [--jobs <N>] [--timeout <秒>] [--retry <N>] [--shuffle[=<种子>]] [--fail-fast] <文件或目录>..."
        );
        return ExitCode::from(2);
    }

    // 第 198 轮：允许多个文件/目录；目录递归发现 `*.man` 里带 `#[test]` 的文件。
    let mut sources: Vec<SourceFile> = Vec::new();
    let mut discovered_any = false;
    for arg in &paths {
        let p = Path::new(arg);
        if p.is_dir() {
            let mut files = Vec::new();
            if let Err(e) = collect_man_files(p, p, &mut files) {
                eprintln!("错误：{e}");
                return ExitCode::FAILURE;
            }
            let mut found = false;
            for (rel, fp) in files {
                match load_source(&rel, &fp, false) {
                    Ok(Some(s)) => {
                        found = true;
                        sources.push(s);
                    }
                    Ok(None) => {}
                    Err(code) => return code,
                }
            }
            if !found {
                eprintln!(
                    "错误：目录 `{arg}` 里没有含 `#[test]` 的 `.man` 测试文件（跳过 target/.git/dist/workspace/docs/node_modules）"
                );
                return ExitCode::FAILURE;
            }
            discovered_any = true;
        } else {
            match load_source(arg, p, true) {
                Ok(Some(s)) => sources.push(s),
                Ok(None) => {}
                Err(code) => return code,
            }
        }
    }
    let multi = sources.len() > 1 || discovered_any;
    let mut selected: Vec<TestCase> = Vec::new();
    for s in sources {
        for t in s.tests {
            let label = if multi {
                format!("{}::{}", s.display, t.name)
            } else {
                t.name.clone()
            };
            // 第 420 轮：**多文件模式的标签 `文件::测试名` 也能被 `--filter`/`--exact` 匹配**——旧代码只比 `t.name`：
            // 多文件目录里 `--filter a.man::ok`（`--list` 显示的就是这个标签）报「没有匹配」；`--exact --filter ok`
            // 会把所有文件里叫 `ok` 的测试全跑（无法只选某一个）。现在 `name` 或 `label` 任一命中即可：
            // 旧用法（只给测试名，`--filter ok` / `--exact --filter ok`）行为不变；给完整标签可精确选到那一个。
            let keep = match &filter {
                None => true,
                Some(f) => {
                    if exact {
                        t.name == *f || label == *f
                    } else {
                        t.name.contains(f.as_str()) || label.contains(f.as_str())
                    }
                }
            };
            if keep {
                selected.push(TestCase {
                    label,
                    name: t.name,
                    src: s.src.clone(),
                    returns_i64: t.returns_i64,
                });
            }
        }
    }
    if list {
        for t in &selected {
            println!("test {}", t.label);
        }
        println!("{} tests", selected.len());
        return ExitCode::SUCCESS;
    }
    if selected.is_empty() {
        eprintln!(
            "错误：没有匹配 `--filter {}` 的测试",
            filter.unwrap_or_default()
        );
        return ExitCode::FAILURE;
    }

    // 第 218 轮：过滤后打乱执行顺序；`--list` 已在上方按发现顺序返回（不打乱）。
    if let Some(seed) = shuffle {
        let s = seed.unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x5EED)
        });
        shuffle_cases(&mut selected, s);
        println!("shuffle seed: {s}");
    }

    let self_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("错误：拿不到 lanc 自身路径：{e}");
            return ExitCode::FAILURE;
        }
    };
    // 第 406 轮：清扫死进程留下的 `man-test-<pid>`（测试被强杀/超时时末尾 remove 走不到；只删已死 PID、非自己）。
    sweep_dead_man_test_dirs(std::process::id());
    let dir = std::env::temp_dir().join(format!("man-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("错误：建临时目录失败：{e}");
        return ExitCode::FAILURE;
    }

    // 第 200 轮：默认每个测试 60s 超时（`--timeout 0` 关闭）；超时 kill + 回收，计为失败。
    let timeout = match timeout_secs.unwrap_or(60) {
        0 => None,
        n => Some(Duration::from_secs(n)),
    };
    // 第 198 轮：并行执行；结果按测试声明顺序输出（确定性）。
    let auto_jobs = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 4);
    let workers = jobs.unwrap_or(auto_jobs).min(selected.len()).max(1);
    // 第 265 轮：结果带尝试次数（重试后通过/最终失败都要显示 `after N attempts`）。
    let mut results: Vec<Option<(Outcome, usize)>> = (0..selected.len()).map(|_| None).collect();
    let next = AtomicUsize::new(0);
    // 第 248 轮：`--fail-fast` 的停止标志（一个 worker 见到失败即置位；其余 worker 不再取新测试）。
    let stop = AtomicBool::new(false);
    let (tx, rx) = mpsc::channel::<(usize, Outcome, usize)>();
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let tx = tx.clone();
            let next = &next;
            let selected = &selected;
            let self_exe = &self_exe;
            let dir = &dir;
            let stop = &stop;
            scope.spawn(move || loop {
                if fail_fast && stop.load(Ordering::Relaxed) {
                    break;
                }
                let idx = next.fetch_add(1, Ordering::Relaxed);
                if idx >= selected.len() {
                    break;
                }
                // 第 265 轮：`--retry <N>`——失败在 worker 内串行重跑，最多 N 次尝试；
                // 只有最终仍失败才计失败/触发 `--fail-fast`。
                let mut attempts = 1usize;
                let mut outcome = run_one(self_exe, dir, idx, &selected[idx], timeout);
                while attempts < retry && !matches!(outcome, Outcome::Passed) {
                    attempts += 1;
                    outcome = run_one(self_exe, dir, idx, &selected[idx], timeout);
                }
                if fail_fast && !matches!(outcome, Outcome::Passed) {
                    stop.store(true, Ordering::Relaxed);
                }
                let _ = tx.send((idx, outcome, attempts));
            });
        }
        drop(tx);
        for (idx, outcome, attempts) in rx {
            results[idx] = Some((outcome, attempts));
        }
    });

    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut skipped = 0usize;
    // 第 265 轮：重试统计（仅当发生重试时追加到摘要）。
    let mut retried_tests = 0usize;
    let mut retry_attempts = 0usize;
    for (case, outcome) in selected.iter().zip(results) {
        match outcome {
            Some((Outcome::Passed, attempts)) => {
                if attempts > 1 {
                    println!("test {} ... ok (after {attempts} attempts)", case.label);
                    retried_tests += 1;
                    retry_attempts += attempts - 1;
                } else {
                    println!("test {} ... ok", case.label);
                }
                passed += 1;
            }
            Some((Outcome::Failed { headline, details }, attempts)) => {
                if attempts > 1 {
                    println!(
                        "test {} ... {headline} (after {attempts} attempts)",
                        case.label
                    );
                    retried_tests += 1;
                    retry_attempts += attempts - 1;
                } else {
                    println!("test {} ... {headline}", case.label);
                }
                for line in details {
                    println!("{line}");
                }
                failed += 1;
            }
            None => {
                if fail_fast {
                    // 第 248 轮：`--fail-fast` 下未启动的测试（不是错误）。
                    println!("test {} ... skipped (fail-fast)", case.label);
                    skipped += 1;
                } else {
                    println!("test {} ... FAILED (内部错误：没有结果)", case.label);
                    failed += 1;
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    let retry_note = if retried_tests > 0 {
        format!(" (retried {retried_tests} test(s), {retry_attempts} extra attempt(s))")
    } else {
        String::new()
    };
    println!();
    if failed == 0 {
        println!("test result: ok. {passed} passed; 0 failed{retry_note}");
        ExitCode::SUCCESS
    } else if skipped > 0 {
        println!(
            "test result: FAILED. {passed} passed; {failed} failed; {skipped} skipped (fail-fast){retry_note}"
        );
        ExitCode::FAILURE
    } else {
        println!("test result: FAILED. {passed} passed; {failed} failed{retry_note}");
        ExitCode::FAILURE
    }
}

/// 第 406 轮：清扫死进程留下的 `man-test-<pid>` 临时测试目录（只删已死 PID、非自己）。
fn sweep_dead_man_test_dirs(my_pid: u32) {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix("man-test-") else {
            continue;
        };
        let Ok(pid) = rest.parse::<u32>() else {
            continue;
        };
        if pid == my_pid || crate::lsp::pid_alive(pid) {
            continue;
        }
        let _ = std::fs::remove_dir_all(ent.path());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_test_functions_and_rejects_main_or_params() {
        let src = "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[test]
fn a() i64 {
    return 0
}

#[test]
fn b() {
    return
}
";
        let parsed = parse(src);
        assert!(parsed.diags.is_empty(), "{:?}", parsed.diags);
        let tests = find_tests(&parsed.program).unwrap();
        assert_eq!(tests.len(), 2);
        assert_eq!(tests[0].name, "a");
        assert!(tests[0].returns_i64);
        assert_eq!(tests[1].name, "b");
        assert!(!tests[1].returns_i64);
        let with_main = format!("{src}\nfn main() i64 {{\n    return 0\n}}\n");
        let parsed_main = parse(&with_main);
        assert!(find_tests(&parsed_main.program).is_err());
        let with_param = "\
#[test]
fn bad(x: i64) i64 {
    return x
}
";
        let parsed_param = parse(with_param);
        assert!(find_tests(&parsed_param.program).is_err());
    }

    #[test]
    fn harness_calls_test_and_returns_its_code() {
        let h = harness("fn ok() i64 {\n    return 0\n}\n", "ok", true);
        assert!(h.contains("fn main() i64 {"));
        assert!(h.contains("let __t = ok()"));
        assert!(h.contains("if __t < 0i64 || __t > 255i64"));
        assert!(h.contains("return __t"));
        let h2 = harness("fn unit() {\n    return\n}\n", "unit", false);
        assert!(h2.contains("unit()"));
        assert!(h2.contains("return 0"));
        // 第 211 轮：无 handler → 注入退出型 handler + exit 声明；已有 handler 不覆盖。
        assert!(h.contains("extern \"C\" fn exit(code: i32)"));
        assert!(h.contains("fn __lanc_test_panic() !"));
        assert!(h.contains("exit(9)"));
        assert!(
            h.contains("loop { }"),
            "handler 必须发散（exit 后 loop）：{h}"
        );
        let with_handler = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn ok() i64 {\n    return 0\n}\n";
        let h3 = harness(with_handler, "ok", true);
        assert!(!h3.contains("__lanc_test_panic"));
        assert!(!h3.contains("extern \"C\" fn exit"));
        let with_exit = "extern \"C\" fn exit(code: i32)\nfn ok() i64 {\n    return 0\n}\n";
        let h4 = harness(with_exit, "ok", true);
        assert!(h4.contains("fn __lanc_test_panic() !"));
        assert_eq!(h4.matches("fn exit(").count(), 1, "不应重复声明 exit：{h4}");
        // 注释里的 `#[panic_handler]` 不算（仍注入）。
        let commented = "// #[panic_handler]\nfn ok() i64 {\n    return 0\n}\n";
        let h5 = harness(commented, "ok", true);
        assert!(h5.contains("fn __lanc_test_panic() !"), "{h5}");
    }
}
