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
use l_mir::{print_program, verify};
use l_types::Target;

/// 裸机链接脚本：入口 `_start`，地址固定在 1MiB。
const LINKER_SCRIPT: &str = "\
ENTRY(_start)
SECTIONS {
  . = 0x100000;
  .text : { *(.text .text.*) }
  .rodata : { *(.rodata .rodata.*) }
  .data : { *(.data .data.*) }
  .bss : {
    . = ALIGN(16);
    __stack_bottom = .;
    . += 0x10000;          /* 64 KiB 栈 */
    __stack_top = .;
    *(.bss .bss.*) *(COMMON)
  }
}
";

const DATALAYOUT: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128";
/// 由三元组决定指针宽度（`usize`/指针的宽度）。
fn target_of(triple: &str) -> Target {
    if triple.starts_with("i386")
        || triple.starts_with("i486")
        || triple.starts_with("i586")
        || triple.starts_with("i686")
        || triple.starts_with("x86-")
        || triple.contains("riscv32")
        || triple.contains("thumb")
        || triple.contains("armv7")
    {
        return Target { pointer_bits: 32 };
    }
    Target::X86_64
}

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
    let mut target: Option<String> = None;
    let mut opt: String = "-O0".to_string();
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
            "--target" => {
                i += 1;
                target = args.get(i).cloned();
            }
            "-O0" | "-O1" | "-O2" | "-O3" | "-Os" => opt = args[i].clone(),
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

    let chosen = match (&target, freestanding) {
        (Some(t), _) => t.clone(),
        (None, true) => "x86_64-unknown-none".to_string(),
        (None, false) => host_triple().to_string(),
    };
    // `.mans` 库：项目根目录（源文件所在目录）里的所有 .mans，
    // 免导入直接可用（规划 §7.5）。库在前、主文件在后，主文件可覆写。
    let mut lib_diags: Vec<l_frontend::Diagnostic> = Vec::new();
    let mut program = match load_libraries(&path, &mut lib_diags) {
        Some(items) => {
            let mut items = items;
            items.extend(parsed.program.items.clone());
            l_frontend::ast::Program { items }
        }
        None => parsed.program.clone(),
    };
    program.items.shrink_to_fit();
    if report(&lib_diags) {
        return ExitCode::FAILURE;
    }

    let mut hir = resolve(&program, target_of(&chosen), &NoLibraries);
    if report(&hir.diags) {
        return ExitCode::FAILURE;
    }

    let tdiags = check(&mut hir.hir, &mut hir.types);
    if report(&tdiags) {
        return ExitCode::FAILURE;
    }

    // ---- 中端 ----
    let debug_assertions = opt == "-O0" || opt == "-O1";
    let lowered = l_mir::lower_with(&hir.hir, &mut hir.types, debug_assertions);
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

    // 检查算术一旦生成失败路径，就**必须**有 #[panic_handler]。
    // 没有它，`l.panic` 只是个声明，链接期才炸——那是很差的体验。
    if needs_panic_handler(&lowered.mir) && !lowered.mir.fns.iter().any(|f| f.is_panic_handler) {
        eprintln!(
            "error[{}]: 有检查算术（除零/移位越界），但没有 `#[panic_handler]`",
            l_frontend::codes::NO_PANIC_HANDLER
        );
        eprintln!("  = help: 加一个 `#[panic_handler] fn on_panic() {{ loop {{ }} }}`");
        return ExitCode::FAILURE;
    }

    if emit_mir {
        print!("{}", print_program(&lowered.mir, &hir.types));
        return ExitCode::SUCCESS;
    }

    // ---- 后端 ----
    let triple = chosen;
    let ir = emit_module(&lowered.mir, &hir.types, &triple, DATALAYOUT);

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
    cmd.arg(&ll).arg("-o").arg(&exe).arg(&opt);

    if freestanding {
        // 不链接 libc / CRT：L4 的硬指标。
        //
        // **两步走**：clang 只负责 IR → 目标文件；链接直接调 `ld.lld`。
        // 原因：`clang -target x86_64-unknown-none` 在 Windows 上会走 GCC 驱动，
        // 试图 exec `gcc`（不存在）→ "program not executable"。
        let obj = dir.join("out.o");
        let compiled = std::process::Command::new("clang")
            .arg("-target")
            .arg(&triple)
            .arg(&opt)
            // 裸机：SSE 未启用（CR4.OSFXSR=0），XMM 指令会 #UD。
            // 不关掉的话 clang 会用 movsd 做小 memcpy，一执行就崩。
            .arg("-mno-sse")
            .arg("-mno-sse2")
            .arg("-mno-mmx")
            .arg("-c")
            .arg(&ll)
            .arg("-o")
            .arg(&obj)
            .output();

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

        let script = dir.join("link.ld");
        if let Err(e) = std::fs::write(&script, LINKER_SCRIPT) {
            eprintln!("错误：写不了链接脚本：{e}");
            return ExitCode::FAILURE;
        }

        let linked = std::process::Command::new(find_tool("ld.lld"))
            .arg("-T")
            .arg(&script)
            .arg("-e")
            .arg("_start")
            .arg("--build-id=none")
            // 不要把一个页拆成 R / RX 两个 LOAD 段：
            // multiboot 加载器对重叠段的处理不一致
            .arg("-z")
            .arg("noseparate-code")
            .arg("-o")
            .arg(&exe)
            .arg(&obj)
            .output();

        match linked {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                eprintln!("ld.lld 失败：\n{}", String::from_utf8_lossy(&out.stderr));
                return ExitCode::FAILURE;
            }
            Err(e) => {
                eprintln!("错误：跑不了 ld.lld：{e}");
                return ExitCode::FAILURE;
            }
        }

        return ExitCode::SUCCESS;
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

/// 是否有任何函数走到失败路径（`Statement::Panic`）。
/// 读源文件同目录下所有 `*.mans`，返回它们的 items。
///
/// 解析失败就报错并返回 None——**不能静默忽略**（那会让用户以为库生效了）。
fn load_libraries(
    main_path: &str,
    diags: &mut Vec<l_frontend::Diagnostic>,
) -> Option<Vec<l_frontend::ast::Item>> {
    let dir = std::path::Path::new(main_path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));

    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "mans"))
        .collect();
    if files.is_empty() {
        return None;
    }
    files.sort();

    let mut items = Vec::new();
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let parsed = l_frontend::parse(&text);
        diags.extend(parsed.diags);
        items.extend(parsed.program.items);
    }
    Some(items)
}

fn needs_panic_handler(mir: &l_mir::Mir) -> bool {
    mir.fns.iter().any(|f| {
        f.blocks
            .iter()
            .any(|b| b.stmts.iter().any(|s| matches!(s, l_mir::Statement::Panic)))
    })
}

/// 在 PATH 里找可执行文件（Windows 要补 `.exe`）。
///
/// 直接写 `ld.lld` 在有些环境里找不到：`Command` 的查找规则和 shell 不完全一样。
fn find_tool(name: &str) -> std::path::PathBuf {
    let mut candidates = vec![name.to_string()];
    if cfg!(windows) {
        candidates.push(format!("{name}.exe"));
    }

    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            for cand in &candidates {
                let full = dir.join(cand);
                if full.is_file() {
                    return full;
                }
            }
        }
    }
    std::path::PathBuf::from(name)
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
