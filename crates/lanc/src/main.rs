//! `lanc` —— Man(L) 编译器驱动。
//!
//! 用法：
//!
//! ```text
//! lanc --emit-ir file.man         # 输出 LLVM IR 到 stdout
//! lanc --emit-mir file.man        # 输出 MIR 到 stdout
//! lanc -o out file.man            # 编译成可执行文件
//! lanc --run file.man             # 编译并运行，转发退出码
//! ```
//!
//! 诊断一律走 stderr，退出码非 0。

use std::process::ExitCode;

use l_codegen_llvm::emit_module;
use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_mir::{lower, print_program, verify};
use l_types::Target;

const DATALAYOUT: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128";
/// 宿主三元组：`--run` 要在本机执行，所以跟宿主走。
///
/// **注意**：宿主运行会链接 CRT/libc——这只是"跑得起来"的验证，
/// 不等于"无 libc"。真正的 freestanding 产物由 `--freestanding` 走另一条路。
fn host_triple() -> &'static str {
    if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else if cfg!(target_os = "macos") {
        "x86_64-apple-darwin"
    } else {
        "x86_64-unknown-linux-gnu"
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("用法：lanc [--emit-ir|--emit-mir] [-o 输出] [--run] <文件.man>");
        return ExitCode::from(2);
    }

    let mut emit_ir = false;
    let mut emit_mir = false;
    let mut run = false;
    let mut freestanding = false;
    let mut output: Option<String> = None;
    let mut source: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--emit-ir" => emit_ir = true,
            "--emit-mir" => emit_mir = true,
            "--run" => run = true,
            "--freestanding" => freestanding = true,
            "-o" => {
                i += 1;
                output = args.get(i).cloned();
            }
            other => source = Some(other.to_string()),
        }
        i += 1;
    }

    let Some(path) = source else {
        eprintln!("错误：没有输入文件");
        return ExitCode::from(2);
    };

    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误：读不到 `{path}`：{e}");
            return ExitCode::from(2);
        }
    };

    // ---- 前端 ----
    let parsed = parse(&src);
    if report(&parsed.diags) {
        return ExitCode::FAILURE;
    }

    let mut hir = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    if report(&hir.diags) {
        return ExitCode::FAILURE;
    }

    let tdiags = check(&mut hir.hir, &mut hir.types);
    if report(&tdiags) {
        return ExitCode::FAILURE;
    }

    // ---- 中端 ----
    let lowered = lower(&hir.hir, &mut hir.types);
    if report(&lowered.diags) {
        return ExitCode::FAILURE;
    }

    let vdiags = verify(&lowered.mir, &hir.types);
    if report(&vdiags) {
        return ExitCode::FAILURE;
    }

    let bdiags = l_borrow::check(&lowered.mir, &hir.types);
    if report(&bdiags) {
        return ExitCode::FAILURE;
    }

    if emit_mir {
        print!("{}", print_program(&lowered.mir, &hir.types));
        return ExitCode::SUCCESS;
    }

    // ---- 后端 ----
    let ir = emit_module(&lowered.mir, &hir.types, host_triple(), DATALAYOUT);

    if emit_ir {
        print!("{ir}");
        return ExitCode::SUCCESS;
    }

    // 写 IR 到临时文件，用 clang 编译
    let dir = std::env::temp_dir().join(format!("lanc-{}", std::process::id()));
    if std::fs::create_dir_all(&dir).is_err() {
        eprintln!("错误：建不了临时目录");
        return ExitCode::FAILURE;
    }
    let ll = dir.join("out.ll");
    if let Err(e) = std::fs::write(&ll, &ir) {
        eprintln!("错误：写不了 IR：{e}");
        return ExitCode::FAILURE;
    }

    let exe = match &output {
        Some(o) => o.clone(),
        None => dir.join("a.out").to_string_lossy().to_string(),
    };

    let mut cmd = std::process::Command::new("clang");
    cmd.arg(&ll).arg("-o").arg(&exe).arg("-O0");
    if freestanding {
        // 不链接 libc / CRT（L4 的硬指标）。宿主上跑不了，留给 QEMU 验。
        cmd.arg("-nostdlib")
            .arg("-static")
            .arg("-fno-builtin")
            .arg("-Wl,-e,main");
    }
    let compiled = cmd.output();

    match compiled {
        Ok(out) if out.status.success() => {}
        Ok(out) => {
            eprintln!("clang 失败：\n{}", String::from_utf8_lossy(&out.stderr));
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("错误：跑不了 clang：{e}");
            return ExitCode::FAILURE;
        }
    }

    if !run {
        return ExitCode::SUCCESS;
    }

    match std::process::Command::new(&exe).status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(0) as u8),
        Err(e) => {
            eprintln!("错误：跑不了产物：{e}");
            ExitCode::FAILURE
        }
    }
}

/// 打印诊断；有错误返回 true。
fn report(diags: &[l_frontend::Diagnostic]) -> bool {
    let mut has_error = false;
    for d in diags {
        eprintln!("{d}");
        if d.is_error() {
            has_error = true;
        }
    }
    has_error
}
