//! 第 187 轮：`lanc test` MVP —— 运行 `#[test]` 函数。
//!
//! 范围（MVP，别当完整测试框架）：
//! - 单文件；测试源**不得定义 `fn main`**（本命令为每个测试生成入口）；
//! - `#[test] fn name()`（返回 `()`）或 `#[test] fn name() -> i64`；返回 `i64` 时 0=通过、非 0=失败；
//! - 每个测试独立编译 + 运行（互不污染；失败不会掩盖其它测试）；
//! - 第 190 轮：`--list`（只列名字、不编译）、`--filter <子串>`（可配 `--exact`）选测试；
//! - 不支持参数、方法 `self`、断言宏、并行/shuffle；后续轮次再补。
//!
//! 退出码：至少一个测试且全部通过 = 0；有失败/无测试/用法错误 = 非 0。

use std::path::Path;
use std::process::{Command, ExitCode};

use l_frontend::ast::{Item, ScalarTy, Type};
use l_frontend::parse;

struct TestFn {
    name: String,
    returns_i64: bool,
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

fn harness(src: &str, t: &TestFn) -> String {
    let body = if t.returns_i64 {
        format!("    return {}()\n", t.name)
    } else {
        format!("    {}()\n    return 0\n", t.name)
    };
    format!("{src}\nfn main() i64 {{\n{body}}}\n")
}

/// 运行 `lanc test [--list] [--filter <子串>] [--exact] <文件.man>`。
pub fn run(args: &[String]) -> ExitCode {
    let mut file: Option<&str> = None;
    let mut list = false;
    let mut exact = false;
    let mut filter: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--list" => list = true,
            "--exact" => exact = true,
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
            _ if a.starts_with('-') => {
                eprintln!("错误：`lanc test` 暂不支持选项 `{a}`");
                return ExitCode::from(2);
            }
            _ => {
                if file.is_some() {
                    eprintln!("错误：`lanc test` 一次只接受一个源文件");
                    return ExitCode::from(2);
                }
                file = Some(a);
            }
        }
        i += 1;
    }
    let Some(file) = file else {
        eprintln!("用法：lanc test [--list] [--filter <子串>] [--exact] <文件.man>");
        return ExitCode::from(2);
    };
    let path = Path::new(file);
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误：读不到 `{file}`：{e}");
            return ExitCode::from(2);
        }
    };
    let parsed = parse(&src);
    if crate::report(&src, false, &parsed.diags) {
        return ExitCode::FAILURE;
    }
    let tests = match find_tests(&parsed.program) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("错误：{e}");
            return ExitCode::FAILURE;
        }
    };
    if tests.is_empty() {
        eprintln!("错误：`{file}` 里没有 `#[test]` 函数");
        return ExitCode::FAILURE;
    }
    // 第 190 轮：`--filter`（子串）/`--exact` 选测试；`--list` 只列名字、不编译。
    let selected: Vec<TestFn> = tests
        .into_iter()
        .filter(|t| match &filter {
            None => true,
            Some(f) => {
                if exact {
                    t.name == *f
                } else {
                    t.name.contains(f.as_str())
                }
            }
        })
        .collect();
    if list {
        for t in &selected {
            println!("test {}", t.name);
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
    let self_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("错误：拿不到 lanc 自身路径：{e}");
            return ExitCode::FAILURE;
        }
    };
    let dir = std::env::temp_dir().join(format!("man-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("错误：建临时目录失败：{e}");
        return ExitCode::FAILURE;
    }

    let mut passed = 0usize;
    let mut failed = 0usize;
    for (i, t) in selected.iter().enumerate() {
        let stem = format!("t{i}");
        let src_path = dir.join(format!("{stem}.man"));
        let exe_path = dir.join(format!("{stem}.exe"));
        let text = harness(&src, t);
        if let Err(e) = std::fs::write(&src_path, &text) {
            println!("test {} ... FAILED (写临时源失败：{e})", t.name);
            failed += 1;
            continue;
        }
        let comp = Command::new(&self_exe)
            .arg("-o")
            .arg(&exe_path)
            .arg(&src_path)
            .output();
        let comp = match comp {
            Ok(o) => o,
            Err(e) => {
                println!("test {} ... FAILED (启动编译失败：{e})", t.name);
                failed += 1;
                continue;
            }
        };
        if !comp.status.success() {
            println!("test {} ... FAILED (编译失败)", t.name);
            let err = String::from_utf8_lossy(&comp.stderr);
            for line in err.lines() {
                eprintln!("    {line}");
            }
            failed += 1;
            continue;
        }
        match Command::new(&exe_path).output() {
            Ok(o) if o.status.success() => {
                println!("test {} ... ok", t.name);
                passed += 1;
            }
            Ok(o) => {
                println!(
                    "test {} ... FAILED (exit {})",
                    t.name,
                    o.status.code().unwrap_or(-1)
                );
                failed += 1;
            }
            Err(e) => {
                println!("test {} ... FAILED (运行失败：{e})", t.name);
                failed += 1;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!();
    if failed == 0 {
        println!("test result: ok. {passed} passed; 0 failed");
        ExitCode::SUCCESS
    } else {
        println!("test result: FAILED. {passed} passed; {failed} failed");
        ExitCode::FAILURE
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
        let t = TestFn {
            name: "ok".to_string(),
            returns_i64: true,
        };
        let h = harness("fn ok() i64 {\n    return 0\n}\n", &t);
        assert!(h.contains("fn main() i64 {"));
        assert!(h.contains("return ok()"));
        let t2 = TestFn {
            name: "unit".to_string(),
            returns_i64: false,
        };
        let h2 = harness("fn unit() {\n    return\n}\n", &t2);
        assert!(h2.contains("unit()"));
        assert!(h2.contains("return 0"));
    }
}
