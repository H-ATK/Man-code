//! `manc` —— Man 编译器命令行（Man Compiler）。
//!
//! 流水线：读源码 → 词法/语法 → 语义 + 峰值内存 → LLVM IR → clang → 可执行文件。
//! `--check` 只跑到语义分析；`--emit=ir` 只产出 IR 文本。

mod render;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use man_frontend::{parse_program, SourceFile};
use man_sema::analyze;

const USAGE: &str = "\
manc —— Man 语言编译器

用法:
    manc [选项] <文件.man>

选项:
    --check              只做词法/语法/语义检查，不产码
    --mem-report         打印峰值内存报告（写 stderr）
    --emit <exe|ir>      产物形态：可执行文件（默认）或 LLVM IR 文本
    -o, --output <路径>   产物路径
    -h, --help           显示帮助
    -V, --version        显示版本

示例:
    manc examples/hello.man -o hello
    manc --check --mem-report examples/fn.man
    manc --emit=ir examples/hello.man
";

#[derive(Default)]
struct Options {
    input: Option<PathBuf>,
    check: bool,
    mem_report: bool,
    emit: Option<String>,
    output: Option<PathBuf>,
    help: bool,
    version: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let opts = match parse_args(&args) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("manc: {message}");
            eprintln!("试试 `manc --help`");
            return ExitCode::from(2);
        }
    };

    if opts.help {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if opts.version {
        println!("manc {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    ExitCode::from(run(opts))
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opts = Options::default();
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => opts.help = true,
            "-V" | "--version" => opts.version = true,
            "--check" => opts.check = true,
            "--mem-report" => opts.mem_report = true,
            "-o" | "--output" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("`-o` 后面需要一个路径".to_string());
                };
                opts.output = Some(PathBuf::from(value));
            }
            "--emit" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("`--emit` 后面需要 `exe` 或 `ir`".to_string());
                };
                opts.emit = Some(value.clone());
            }
            other if other.starts_with("--emit=") => {
                opts.emit = Some(other["--emit=".len()..].to_string());
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(format!("未知选项 `{other}`"));
            }
            other => {
                if opts.input.is_some() {
                    return Err("一次只能编译一个文件".to_string());
                }
                opts.input = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }

    if let Some(emit) = &opts.emit {
        if emit != "exe" && emit != "ir" {
            return Err(format!("`--emit` 只认 `exe` 或 `ir`，不认识 `{emit}`"));
        }
    }

    Ok(opts)
}

fn run(opts: Options) -> u8 {
    let Some(path) = opts.input.clone() else {
        eprintln!("manc: 没有输入文件");
        eprintln!("试试 `manc --help`");
        return 2;
    };

    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("manc: 读不到 `{}`: {err}", path.display());
            return 2;
        }
    };

    // Windows 记事本保存 UTF-8 会带 BOM。词法器虽然会跳过它，
    // 但行号/列号是按字节算的，留着 BOM 会让所有 caret 偏移一列——
    // 所以在入口处一次性剪掉，后面的 SourceFile 与词法器看到的是同一份干净文本。
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();

    let source = SourceFile::new(path.display().to_string(), text);
    let (program, mut diags) = parse_program(&source.text);

    // 语法错误太多时不做语义分析：AST 已经是坏的，硬跑只会雪崩
    let parse_failed = diags.iter().any(|diag| diag.is_error());
    let mut mem = None;

    if !parse_failed {
        let analysis = analyze(&program);
        mem = Some(analysis.mem);
        diags.extend(analysis.diags);
    }

    for diag in &diags {
        eprint!("{}", render::diagnostic(&source, diag));
    }

    let errors = diags.iter().filter(|diag| diag.is_error()).count();
    let warnings = diags.len() - errors;
    if !diags.is_empty() {
        eprintln!("{}", render::summary(errors, warnings));
    }

    if opts.mem_report {
        match &mem {
            // 报告是被显式请求的产物，走 stdout（与 --emit=ir 一致），
            // 这样才能 `manc --mem-report x.man > report.txt`
            Some(report) => println!("{}", render::mem_report(report)),
            None => eprintln!("note: 语法错误太多，没法做内存分析"),
        }
    }

    if errors > 0 {
        return 1;
    }
    if opts.check {
        return 0;
    }

    // ------------------------------------------------------------------
    // 代码生成
    // ------------------------------------------------------------------

    let ir = match man_codegen_llvm::generate(&program, &source.name) {
        Ok(ir) => ir,
        Err(codegen_diags) => {
            for diag in &codegen_diags {
                eprint!("{}", render::diagnostic(&source, diag));
            }
            eprintln!("{}", render::summary(codegen_diags.len(), 0));
            return 1;
        }
    };

    if opts.emit.as_deref().unwrap_or("exe") == "ir" {
        return match &opts.output {
            Some(target) => match std::fs::write(target, &ir) {
                Ok(()) => 0,
                Err(err) => {
                    eprintln!("manc: 写不了 `{}`: {err}", target.display());
                    2
                }
            },
            None => {
                print!("{ir}");
                0
            }
        };
    }

    let output = opts.output.clone().unwrap_or_else(|| default_output(&path));
    match compile_with_clang(&ir, &output) {
        Ok(()) => 0,
        Err(code) => code,
    }
}

/// 把 IR 交给 clang：解析 → 优化 → 生成机器码 → 链接。
fn compile_with_clang(ir: &str, output: &Path) -> Result<(), u8> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let ir_path = std::env::temp_dir().join(format!("manc-{stamp}.ll"));

    if let Err(err) = std::fs::write(&ir_path, ir) {
        eprintln!("manc: 写不了临时文件 `{}`: {err}", ir_path.display());
        return Err(70);
    }

    let result = Command::new("clang")
        .arg(&ir_path)
        .arg("-O2")
        .arg("-o")
        .arg(output)
        .output();

    match result {
        Err(err) => {
            eprintln!("manc: 找不到 `clang`（{err}）");
            eprintln!("  装上 LLVM 后把它的 bin 目录加进 PATH；也可以先用 `--emit=ir` 只看 IR");
            let _ = std::fs::remove_file(&ir_path);
            Err(2)
        }
        Ok(finished) if !finished.status.success() => {
            eprintln!("manc: clang 处理 IR 失败");
            eprint!("{}", String::from_utf8_lossy(&finished.stderr));
            eprintln!("  中间产物保留在 `{}`", ir_path.display());
            Err(1)
        }
        Ok(_) => {
            let _ = std::fs::remove_file(&ir_path);
            Ok(())
        }
    }
}

fn default_output(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("a.out"));
    let mut out = input.with_file_name(stem);
    if cfg!(windows) {
        out.set_extension("exe");
    }
    out
}
