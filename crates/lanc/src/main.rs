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

use l_codegen_llvm::{emit_module_opts_debug, CodegenOptions};
use l_frontend::{parse, parse_with_file};
use l_hir::{check, resolve, resolve_with_platform, NoLibraries, PackageCtx};
use l_mir::{print_program, verify};
use l_types::Target;

/// 裸机链接脚本：入口 `_start`，加载地址可配（默认 1 MiB）。
///
/// 64 位载体需要把 64 位 payload 链到别的地址（如 `0x200000`），
/// 由 32 位 trampoline 切完长模式后跳过去。
///
/// 末尾带两条链接期断言：`.text` 必须从基址开始，且（有入口符号时）`_start`
/// 必须等于基址。`--boot-image` 的加载器跳到的是 blob 起点，不是 ELF 入口；
/// 两者分开时 QEMU 只会"卡住不回话"，没有任何报错（M3 的 `.eh_frame` 孤儿段）。
fn linker_script(base: u64) -> String {
    format!(
        "\
ENTRY(_start)
SECTIONS {{
  . = {base:#x};
  .text : {{ *(.text .text.*) }}
  .rodata : {{ *(.rodata .rodata.*) }}
  /* `.eh_frame` / ARM 的 `.ARM.exidx` 是**孤儿段**：不给规则时 ld.lld 会把它们
     排在 `.text` 前面，于是 `_start` 不再等于镜像基址——M3 的 `jmp *_kernel_blob`
     就跳进了这几十字节垃圾里（见 docs/l5b/boot-m3-handoff.md §1）。
     裸机镜像没有 unwinder，这些段本来就是死重量，直接丢掉；
     以后 freestanding 真要 DWARF/异常回溯，再改成显式排在 `.data` 之后。 */
  /DISCARD/ : {{ *(.eh_frame .eh_frame.*) *(.ARM.exidx .ARM.exidx.* .ARM.extab .ARM.extab.*) }}
  .data : {{ *(.data .data.*) }}
  .bss : {{
    . = ALIGN(16);
    __bss_start = .;
    __stack_bottom = .;
    . += 0x10000;
    __stack_top = .;
    *(.bss .bss.*) *(COMMON)
    . = ALIGN(16);
    __bss_end = .;
  }}
  /* 契约：镜像入口就是基址。
     `--boot-image` 的加载器 `jmp` 到 blob **起点**，不是 ELF 入口；
     两者一旦分开就是静默跳飞（M3 踩过）。让 ld.lld 当场失败，
     而不是等 QEMU 卡住不回话。

     第一条不看符号：任何孤儿段（`.eh_frame` 那种）排到 `.text` 前面都会被抓住。
     第二条只在有 `_start` 时要求它等于基址——纯数据镜像（只放 `static mut`）
     没有入口符号，不该因此链不出来。 */
  ASSERT(ADDR(.text) == {base:#x}, \"镜像的 .text 必须从基址开始：检查是否有孤儿段排在它前面\")
  ASSERT(!DEFINED(_start) || _start == {base:#x}, \"入口必须等于镜像基址：有符号排在 _start 前面？\")
}}
"
    )
}

const DATALAYOUT: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128";
/// 由三元组决定指针宽度（`usize`/指针的宽度）。
fn target_of(triple: &str) -> Target {
    let pointer_bits = if triple.starts_with("i386")
        || triple.starts_with("i486")
        || triple.starts_with("i586")
        || triple.starts_with("i686")
        || triple.starts_with("x86-")
        || triple.contains("riscv32")
        || triple.contains("thumb")
        || triple.contains("armv7")
    {
        32
    } else {
        64
    };
    Target {
        pointer_bits,
        arch: arch_of(triple),
        freestanding: false,
        long_bits: if triple.contains("windows") || triple.contains("msvc") {
            32
        } else {
            pointer_bits
        },
    }
}

/// 三维组 → 目标架构（平台相关内建用，比如 `kprint` 的 UART）。
fn arch_of(triple: &str) -> l_types::Arch {
    if triple.starts_with("x86_64")
        || triple.starts_with("i386")
        || triple.starts_with("i486")
        || triple.starts_with("i586")
        || triple.starts_with("i686")
        || triple.starts_with("x86-")
    {
        l_types::Arch::X86
    } else if triple.starts_with("aarch64") {
        l_types::Arch::Aarch64
    } else if triple.contains("riscv") {
        l_types::Arch::Riscv
    } else if triple.contains("thumb") || triple.contains("armv7") {
        l_types::Arch::Arm
    } else if triple.contains("wasm") {
        l_types::Arch::Wasm
    } else {
        l_types::Arch::Other
    }
}

/// 是不是 x86 家族（决定要不要加 `-mno-sse*`）。
///
/// 不能拿 `target_of` 代替：它把 riscv64 也归到 64 位，但 riscv64 不认 SSE 开关。
fn is_x86_triple(triple: &str) -> bool {
    triple.starts_with("x86_64")
        || triple.starts_with("i386")
        || triple.starts_with("i486")
        || triple.starts_with("i586")
        || triple.starts_with("i686")
        || triple.starts_with("x86-")
}

/// 裸机 x86 的 clang 编译参数（GAP-18）：
/// SSE/MMX 必须关（裸机 CR4.OSFXSR=0，XMM 指令 #UD）；x86_64 还要关 **red zone**
/// （启动栈上没有 128B 安全区，中断/信号会踩到）。
fn freestanding_x86_cflags(triple: &str) -> &'static [&'static str] {
    if triple.starts_with("x86_64") {
        &["-mno-sse", "-mno-sse2", "-mno-mmx", "-mno-red-zone"]
    } else {
        &["-mno-sse", "-mno-sse2", "-mno-mmx"]
    }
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

mod audit;
mod build;
mod cli;
mod dap;
mod doc;
mod edit;
mod fmt;
mod hover;
mod image;
mod lsp;
mod pkg;
mod screen;
mod sha256;
mod targets;
mod term;
mod test_runner;

/// `lanc pkg ...` 子命令入口（L6b）。
///
/// 两个动作：
/// - `lock`   ：解析 → 写 `mans.lock`（确定性，重复跑结果逐字节相同）
/// - `verify` ：重新解析并与现有 lock 比对，不一致 → 非零退出（CI 用）
fn run_pkg(args: &[String]) -> ExitCode {
    let Some(cmd) = args.first() else {
        eprintln!("错误：`lanc pkg` 需要 `lock` 或 `verify`");
        return ExitCode::from(2);
    };
    // 第 358 轮：**先判子命令、再判多余参数**——357 的「多余目录」检查放在 cmd 匹配之前，导致
    // `pkg bogus a b` 报「只接受一个目录」而不是「不认识的 pkg bogus」（错误优先级错位）。先校验 cmd。
    if !matches!(cmd.as_str(), "lock" | "verify") {
        eprintln!("错误：不认识的 `lanc pkg {cmd}`（只有 lock / verify）");
        return ExitCode::from(2);
    }
    // 第 357 轮：`pkg lock/verify` 只接受一个目录；此前多余参数（`pkg lock a b` 的 `b`）被静默忽略。
    if let Some(extra) = args.get(2) {
        eprintln!("错误：`lanc pkg {cmd}` 只接受一个目录（多给了 `{extra}`）");
        return ExitCode::from(2);
    }
    let dir = match args.get(1) {
        Some(d) => std::path::PathBuf::from(d),
        None => std::path::PathBuf::from("."),
    };

    let entries = match pkg::resolve(&dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let text = pkg::render_lock(&entries);
    let lock_path = dir.join("mans.lock");

    match cmd.as_str() {
        "lock" => {
            if let Err(e) = std::fs::write(&lock_path, &text) {
                eprintln!("错误：写不了 {}：{e}", lock_path.display());
                return ExitCode::FAILURE;
            }
            println!("已写 {}（{} 个依赖）", lock_path.display(), entries.len());
            ExitCode::SUCCESS
        }
        "verify" => {
            let current = std::fs::read_to_string(&lock_path).unwrap_or_default();
            // 第 372 轮：宽容 BOM——用户/脚本重存过的 `mans.lock` 若带 UTF-8 BOM，不应误报不一致
            // （`lanc pkg lock` 自己写出的 lock 无 BOM；真实内容不一致仍照常 E-PKG-LOCK）。
            let current = current.strip_prefix('\u{feff}').unwrap_or(&current);
            if current == text {
                ExitCode::SUCCESS
            } else {
                eprintln!(
                    "error[E-PKG-LOCK]: {} 与当前依赖树不一致，请重跑 `lanc pkg lock`",
                    lock_path.display()
                );
                ExitCode::FAILURE
            }
        }
        // 子命令已在前面校验（lock/verify 之外早退）；这里防御性兜底，保持穷尽匹配。
        _ => ExitCode::from(2),
    }
}

/// `lanc edit <文件> [--script <命令文件>]`（L6d 编辑器骨架）。
///
/// 这一版是**可测的编辑核心 + 脚本驱动**：
/// - `--script` 时按命令改缓冲区并保存，跑完打印结果（CI/回归用）
/// - 没有 `--script` 时打印当前缓冲区并说明全屏前端尚未接入
///
/// 保存后会跑一次 `--check` 并把诊断打在状态行位置（进程隔离，同 L6c）。
/// `lanc fmt [--check] <文件.man>`：只动空白的格式化（L6e）。
/// `lanc doc`：从 `///` 生成文档（L6 余项，14 章 §3.8.1）。
///
/// 输出：
/// - 默认写 `target/doc/<包>/index.html` + `search-index.json`；
/// - 第 417 轮：解析有 error 时**仍尽量出文档，但 exit 1**（旧代码 exit 0 静默给残缺文档）；
/// - `--format md` 打到 stdout（CI/审查用，不落盘）；
/// - `--out <dir>` 换输出根目录。
///
/// **不做**类型检查：文档生成不该被"这个文件还没写完"卡住；签名从 AST 就够。
fn run_doc(args: &[String]) -> ExitCode {
    let mut source: Option<String> = None;
    let mut out_dir: Option<String> = None;
    let mut format = "html".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                // 第 394 轮：`--out` 缺值/空/以 `-` 开头旧被静默忽略——`doc f.man --out` 照常写默认 target/doc
                // （也照常 exit 0）；`doc --out --format md d.man` 把 `--format` 当目录、`md` 当输入 → 报「多给了 d.man；
                // 已有 md」。现在明确 exit 2。
                match args.get(i) {
                    Some(v) if !v.is_empty() && !v.starts_with('-') => out_dir = Some(v.clone()),
                    _ => {
                        eprintln!("错误：`--out` 需要一个输出目录");
                        return ExitCode::from(2);
                    }
                }
            }
            "--format" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("md") | Some("markdown") => format = "md".to_string(),
                    Some("html") => format = "html".to_string(),
                    _ => {
                        eprintln!("错误：`--format` 只接受 `html` 或 `md`");
                        return ExitCode::from(2);
                    }
                }
            }
            other if other.starts_with('-') => {
                eprintln!("错误：不认识的参数 `{other}`");
                return ExitCode::from(2);
            }
            other => {
                if let Some(prev) = &source {
                    // 第 373 轮：单文件命令**不再静默「后者赢」**——`lanc doc a.man b.man` 旧只编 b.man。
                    eprintln!(
                        "错误：`lanc doc` 只接受一个输入文件（多给了 `{other}`；已有 `{prev}`）"
                    );
                    return ExitCode::from(2);
                }
                source = Some(other.to_string());
            }
        }
        i += 1;
    }
    let Some(path) = source else {
        eprintln!("用法：lanc doc [--out 目录] [--format html|md] <文件.man>");
        return ExitCode::from(2);
    };
    // 第 394 轮：`--format md` 是**打到 stdout**（既有行为，见 doc_generates_markdown_from_doc_comments）；旧代码
    // `--format md --out outmd` 把 `--out` 静默忽略、不写任何文件（exit 0 只打 markdown）。二选一语义 → 明确拒绝。
    if format == "md" && out_dir.is_some() {
        eprintln!(
            "错误：`--format md` 输出到 stdout，不能和 `--out` 一起用（要写文件请用 `--format html`，或重定向 stdout）"
        );
        return ExitCode::from(2);
    }
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误：读不到 `{path}`：{e}");
            return ExitCode::from(2);
        }
    };
    let (entries, diags) = doc::collect(&src);
    // 诊断照报，但不阻止出文档（语法错时条目会少，这是可以接受的）。
    // 第 417 轮：**但 exit code 必须是 1**——旧代码 `let _ = report(..)` 丢掉返回值：语法错的文件仍 exit 0
    // （stderr 有 error[E-PARSE-TOKEN]/E-PARSE-ITEM，stdout 却是残缺 markdown / 残缺 html，脚本 `lanc doc && 发布`
    // 会当成功）；其它单文件命令（--check/audit/test/hints/hover）解析错都是 exit 1。现在：诊断照报、文档照出
    // （保留"语法错也尽量出文档"的旧行为），但**有 error 就 exit 1**；无错仍 0；用法/读文件错仍 2。
    let had_error = report(&src, false, &diags);

    let title = doc::package_name(&path);
    if format == "md" {
        print!("{}", doc::render_markdown(&title, &entries));
        return if had_error {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        };
    }

    let root = out_dir.unwrap_or_else(|| "target/doc".to_string());
    let dir = std::path::Path::new(&root).join(&title);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("错误：建不了目录 `{}`：{e}", dir.display());
        return ExitCode::FAILURE;
    }
    if let Err(e) = std::fs::write(dir.join("index.html"), doc::render_html(&title, &entries)) {
        eprintln!("错误：写不了 index.html：{e}");
        return ExitCode::FAILURE;
    }
    if let Err(e) = std::fs::write(dir.join("search-index.json"), doc::render_json(&entries)) {
        eprintln!("错误：写不了 search-index.json：{e}");
        return ExitCode::FAILURE;
    }
    println!(
        "文档已生成：{}（{} 个公开项）",
        dir.display(),
        entries.len()
    );
    // 第 417 轮：解析有错时文档仍已写出（可能残缺），但返回 1 让脚本/CI 能发现。
    if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
///
/// 退出码：0 已格式化（或已写好）；1 `--check` 下发现需要格式化 / 词法有错；2 用法或 IO 错。
fn run_fmt(args: &[String]) -> ExitCode {
    let mut check_only = false;
    let mut file: Option<String> = None;
    for a in args {
        match a.as_str() {
            "--check" => check_only = true,
            other if other.starts_with("--") => {
                eprintln!("lanc fmt: 未知选项 `{other}`");
                return ExitCode::from(2);
            }
            other => {
                if let Some(prev) = &file {
                    eprintln!(
                        "错误：`lanc fmt` 只接受一个输入文件（多给了 `{other}`；已有 `{prev}`）"
                    );
                    return ExitCode::from(2);
                }
                file = Some(other.to_string());
            }
        }
    }
    let Some(path) = file else {
        eprintln!("用法：lanc fmt [--check] <文件.man>");
        return ExitCode::from(2);
    };
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("lanc fmt: 读不了 `{path}`：{e}");
            return ExitCode::from(2);
        }
    };
    let formatted = match fmt::format(&src) {
        Ok(f) => f,
        Err(msgs) => {
            for m in msgs {
                eprintln!("lanc fmt: {m}");
            }
            eprintln!("lanc fmt: 词法有错，拒绝格式化 `{path}`");
            return ExitCode::from(1);
        }
    };
    if formatted == src {
        return ExitCode::SUCCESS;
    }
    if check_only {
        eprintln!("{path}: 需要格式化（跑 `lanc fmt {path}`）");
        return ExitCode::from(1);
    }
    if let Err(e) = std::fs::write(&path, &formatted) {
        eprintln!("lanc fmt: 写不了 `{path}`：{e}");
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}
fn run_edit(args: &[String]) -> ExitCode {
    let mut file: Option<String> = None;
    let mut script: Option<String> = None;
    let mut keys: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            // 第 387 轮：`--script`/`--keys` 缺值旧被静默忽略（`edit f.man --script` → 当成交互模式 →
            // 「需要真终端；脚本驱动请用 --script 或 --keys」，误导）；现在明确 exit 2。
            "--script" => {
                i += 1;
                match args.get(i) {
                    Some(v) if !v.is_empty() => script = Some(v.clone()),
                    _ => {
                        eprintln!("错误：`--script` 需要一个命令文件路径");
                        return ExitCode::from(2);
                    }
                }
            }
            "--keys" => {
                i += 1;
                match args.get(i) {
                    Some(v) if !v.is_empty() => keys = Some(v.clone()),
                    _ => {
                        eprintln!("错误：`--keys` 需要一个按键文件路径");
                        return ExitCode::from(2);
                    }
                }
            }
            other if other.starts_with("--") => {
                eprintln!("错误：`lanc edit` 不认识选项 `{other}`");
                return ExitCode::from(2);
            }
            other => {
                if let Some(prev) = &file {
                    eprintln!(
                        "错误：`lanc edit` 只接受一个输入文件（多给了 `{other}`；已有 `{prev}`）"
                    );
                    return ExitCode::from(2);
                }
                file = Some(other.to_string());
            }
        }
        i += 1;
    }
    let Some(file) = file else {
        eprintln!("用法：lanc edit <文件.man> [--script <命令文件> | --keys <按键文件>]");
        return ExitCode::from(2);
    };
    // 第 387 轮：用法里是 `--script <文件> | --keys <文件>`（二选一），旧代码同时给时**先跑脚本、再喂按键**
    // （两者都生效、无冲突提示；参数顺序无关）——和 384 编译模式冲突同类。现在明确拒绝 exit 2（读文件/编辑之前）。
    if script.is_some() && keys.is_some() {
        eprintln!("错误：`--script` 和 `--keys` 不能一起用（二选一：脚本驱动 or 按键记录）");
        return ExitCode::from(2);
    }

    // 第 393 轮：只有「文件不存在」才当新文件（空缓冲）；其它读错误（**非 UTF-8**/权限/是目录）必须报错——
    // 旧 `unwrap_or_default()` 静默当空文件：`lanc edit --keys k.txt bad.man`（bad.man 为非 UTF-8 字节）会把
    // 原文件覆盖成按键结果（实测 5 字节 `FF FE 61 62 0A` → 1 字节 `Z`，原内容无提示丢失）。
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            eprintln!("错误：读不了 `{file}`：{e}");
            return ExitCode::from(2);
        }
    };
    let mut buf = edit::Buffer::from_text(&text);
    let mut dirty = false;

    let script_given = script.is_some();
    if let Some(sc) = script.clone() {
        let cmds = match std::fs::read_to_string(&sc) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("错误：读不到脚本 `{sc}`：{e}");
                return ExitCode::from(2);
            }
        };
        if let Err(e) = edit::run_script(&mut buf, &cmds) {
            eprintln!("error[E-EDIT-SCRIPT]: {e}");
            return ExitCode::FAILURE;
        }
        dirty = true;
    }

    // `--keys`：把一段按键字节流喂给同一套解析/渲染逻辑。
    // 这样**交互路径本身**可以在没有终端的环境里测（CI 用）。
    if let Some(kf) = keys {
        let bytes = match std::fs::read(&kf) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("错误：读不到按键文件 `{kf}`：{e}");
                return ExitCode::from(2);
            }
        };
        for msg in screen::parse_keys(&bytes) {
            if buf.apply(&msg) {
                break;
            }
            if matches!(msg, edit::Msg::Save) {
                dirty = true;
                if let Err(e) = std::fs::write(&file, buf.text()) {
                    eprintln!("错误：写不了 `{file}`：{e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        let (cols, rows) = term::size();
        print!("{}", screen::render(&buf, cols, rows, dirty, &file));
        println!();
        return ExitCode::SUCCESS;
    }

    // 真交互：raw-mode + 全屏重绘。
    if !script_given {
        if !term::stdin_is_console() {
            eprintln!("错误：`lanc edit` 需要真终端；脚本驱动请用 `--script` 或 `--keys`");
            return ExitCode::from(2);
        }
        let raw = term::RawMode::enable();
        if !raw.is_raw() {
            eprintln!("错误：无法进入 raw-mode（拿不到控制台模式）");
            return ExitCode::FAILURE;
        }
        if !raw.vt_input() {
            // 不静默降级：告诉用户少了什么，免得以为是编辑器坏了
            eprintln!("提示：本终端不接受 VT 输入，方向键不可用；打字/Backspace/Enter/Ctrl-S/Ctrl-Q 正常。");
        }
        print!("{}", screen::ENTER_SCREEN);
        let mut stdin = std::io::stdin();
        let mut quit = false;
        while !quit {
            let (cols, rows) = term::size();
            print!("{}", screen::render(&buf, cols, rows, dirty, &file));
            use std::io::Write;
            let _ = std::io::stdout().flush();

            let mut byte = [0u8; 1];
            use std::io::Read;
            if stdin.read(&mut byte).unwrap_or(0) == 0 {
                break;
            }
            // 方向键是三字节序列，能读多少读多少，攒一小段再解析
            let mut seq = vec![byte[0]];
            if byte[0] == 0x1b {
                let mut rest = [0u8; 2];
                if stdin.read(&mut rest).unwrap_or(0) >= 1 {
                    seq.push(rest[0]);
                    if rest[0] == b'[' && stdin.read(&mut rest[1..]).unwrap_or(0) >= 1 {
                        seq.push(rest[1]);
                    }
                }
            }
            for msg in screen::parse_keys(&seq) {
                if matches!(msg, edit::Msg::Save) {
                    if std::fs::write(&file, buf.text()).is_ok() {
                        dirty = false;
                    }
                    continue;
                }
                if buf.apply(&msg) {
                    quit = true;
                    break;
                }
                dirty = true;
            }
        }
        print!("{}", screen::LEAVE_SCREEN);
        drop(raw);
        return ExitCode::SUCCESS;
    }

    if dirty {
        if let Err(e) = std::fs::write(&file, buf.text()) {
            eprintln!("错误：写不了 `{file}`：{e}");
            return ExitCode::FAILURE;
        }
        let (r, c) = buf.cursor_1based();
        println!("已保存 {file}（光标 {r}:{c}，{} 行）", buf.lines.len());
    } else {
        println!("{}", buf.text());
    }

    // 保存后即时体检：诊断打到 stderr（stdout 留给内容）
    let exe = std::env::current_exe().unwrap_or_else(|_| "lanc".into());
    if let Ok(out) = std::process::Command::new(exe)
        .arg("--check")
        .arg(&file)
        .output()
    {
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stderr);
            for line in msg.lines().take(3) {
                eprintln!("{line}");
            }
        }
    }
    ExitCode::SUCCESS
}

/// `lanc audit unsafe <文件>`（规划 §0.6 第 7 项的执行端）。
///
/// 规则（详见 `docs/l3/kernel-unsafe-policy.md`）：
/// **含 `unsafe` 块的函数必须带 `#[unsafe(reason = "...")]`**，否则审计失败。
fn run_audit(args: &[String]) -> ExitCode {
    let Some(what) = args.first() else {
        eprintln!("用法：lanc audit unsafe <文件.man>");
        return ExitCode::from(2);
    };
    if what != "unsafe" {
        eprintln!("错误：`lanc audit` 目前只支持 `unsafe`");
        return ExitCode::from(2);
    }
    // 第 388 轮：`audit unsafe` 把未知选项当文件名——`audit unsafe --bogus` 旧报「读不到 `--bogus`」、
    // `audit unsafe --bogus d.man`/`audit unsafe d.man --bogus` 旧报「只接受一个输入文件（多给了 …）」；
    // 和 385 的单文件编译选项同类。现在先校验 `-…` 选项并点名「不认识的参数」exit 2。
    let mut path: Option<&String> = None;
    for a in &args[1..] {
        if a.starts_with('-') {
            eprintln!("错误：`lanc audit unsafe` 不认识选项 `{a}`（`lanc audit --help` 看用法）");
            return ExitCode::from(2);
        }
        if let Some(prev) = path {
            // 第 373 轮：`lanc audit unsafe a.man b.man` 旧静默忽略 b.man；现在明确拒绝。
            eprintln!(
                "错误：`lanc audit unsafe` 只接受一个输入文件（多给了 `{a}`；已有 `{prev}`）"
            );
            return ExitCode::from(2);
        }
        path = Some(a);
    }
    let Some(path) = path else {
        eprintln!("用法：lanc audit unsafe <文件.man>");
        return ExitCode::from(2);
    };
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误：读不到 `{path}`：{e}");
            return ExitCode::from(2);
        }
    };

    let parsed = parse(&src);
    if report(&src, false, &parsed.diags) {
        return ExitCode::FAILURE;
    }
    let hir = resolve(&parsed.program, target_of(host_triple()), &NoLibraries);
    if report(&src, false, &hir.diags) {
        return ExitCode::FAILURE;
    }

    let rows = audit::audit_program(&hir.hir.fns);
    println!("unsafe 审计：{path}");
    if rows.is_empty() {
        println!("  没有函数使用 unsafe / 构造能力 / 用户地址边界");
        return ExitCode::SUCCESS;
    }
    let mut missing = 0usize;
    for r in &rows {
        let mark = if r.ok() { "OK" } else { "缺理由" };
        let kind = if r.unsafe_fn { "unsafe fn" } else { "" };
        // R32：账本补列用户地址构造（安全）与用户拷贝边界（必须 unsafe+理由）
        println!(
            "  {:<24} unsafe 块 {:>2}  Cap 构造 {:>2}  用户地址 {:>2}  用户拷贝 {:>2}  {} [{}]",
            r.name, r.unsafe_blocks, r.cap_sites, r.user_sites, r.user_copy_sites, kind, mark
        );
        if !r.ok() {
            missing += 1;
        }
    }
    println!(
        "共 {} 个函数含 unsafe / 能力构造 / 用户地址边界，{} 个缺 `#[unsafe(reason = \"...\")]`",
        rows.len(),
        missing
    );
    if missing > 0 {
        eprintln!(
            "error[E-UNSAFE-REASON]: 有 unsafe 块 / unsafe fn / Cap 构造 / 用户拷贝边界没写理由，审计不通过"
        );
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// `lanc target <list|add|remove>`（L7p / 14 章 §3.8.5）。
fn run_target(args: &[String]) -> i32 {
    match args.first().map(|s| s.as_str()) {
        Some("list") => {
            // 第 357 轮：`target list` 不接受参数（此前 `target list x` 静默忽略 x 照列）。
            if let Some(extra) = args.get(1) {
                eprintln!("错误：`target list` 不接受参数（多给了 `{extra}`）");
                return 2;
            }
            targets::list()
        }
        Some("add") => targets::add(&args[1..]),
        Some("remove") => targets::remove(&args[1..]),
        _ => targets::usage(),
    }
}

fn main() -> ExitCode {
    // 编译器主体是**递归下降 + 递归遍历**（parser/checker/lower 都递归）。主线程默认栈
    // 只有 8 MiB，机器生成的深嵌套输入会把进程打成 0xC00000FD（栈溢出），那是崩溃不是诊断。
    // 给编译流水线一个明确的大栈（64 MiB），parser 再用 E-NEST-DEPTH 兜底。
    std::thread::Builder::new()
        .name("lanc-main".to_string())
        .stack_size(64 * 1024 * 1024)
        .spawn(run_main)
        .expect("启动编译线程")
        .join()
        .unwrap_or(ExitCode::FAILURE)
}

fn run_main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        // 用法只维护一份（`cli::usage_text()`）：`--help` 打 stdout，无参数打 stderr
        eprint!("{}", cli::usage_text());
        return ExitCode::from(2);
    }

    // 第 309/314 轮：子命令帮助统一——`lanc <子命令> [任意参数] --help|-h` 与 `lanc help <子命令>` 打印该子命令
    // 用法并退出 0，**不执行子命令**（此前 `new --help` 会把 `--help` 当项目名建目录；build/run/fmt/doc/edit/
    // audit/doctor 报不认识参数；pkg 读 mans.toml；target 退 2；env 打 JSON；lsp/dap 起服务）。
    // 314：`--help` 不再要求紧跟子命令——`lanc pkg lock --help`、`lanc build --target x --help` 也走帮助；
    // 其余参数一律不解析、不产生副作用（如 `lanc new proj --help` 只打用法、不建 `proj/`）。
    // `test --help` 仍由 test_runner 打详细选项（不在 cli::subcommand_help 表里）。
    if args.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        if let Some(text) = cli::subcommand_help(&args[0]) {
            print!("{text}");
            return ExitCode::SUCCESS;
        }
    }
    if args[0] == "help" && args.len() >= 2 {
        if let Some(text) = cli::subcommand_help(&args[1]) {
            print!("{text}");
            return ExitCode::SUCCESS;
        }
    }

    // ---- 子命令：包管理（L6b）----
    // `lanc --version`：三行（版本/LLVM/host）
    // `lanc --help`：打印用法到 **stdout**（`--help` 是请求，不是错误）
    if args[0] == "--help" || args[0] == "-h" || args[0] == "help" {
        print!("{}", cli::usage_text());
        return ExitCode::SUCCESS;
    }
    if args[0] == "--version" || args[0] == "-V" {
        return ExitCode::from(cli::version() as u8);
    }
    // 第 425 轮：**跨命令统一清扫 `%TEMP%` 残留**——任何真实子命令启动时都清一遍所有已知模式的死进程残留
    //（`lanc-<pid>` 仍要求目录内最新文件 >15min，避免误删父进程已退出但子进程还在用的编译目录）。
    // 此前各命令只清自己的模式（dap/lsp/test/boot-image/doctor/编译各自清）→ 某个命令很久不再运行时，
    // 它当年崩溃/强杀留下的目录会一直留着；现在任一 lanc 子命令启动都能清掉。
    sweep_stale_temp_dirs(std::process::id());
    if args[0] == "lsp" {
        // 第 353 轮：`lsp` 不接受参数（`--help`/`-h` 已由 subcommand_help 拦截）；此前 `lsp --bogus` 静默忽略并启动
        // 服务（stdin 关闭时 exit 0），像把拼错的选项吞掉。现在明确报用法错误 exit 2。
        if let Some(extra) = args.get(1) {
            eprintln!("错误：`lsp` 不接受参数 `{extra}`（只有 --help；服务端走 stdio）");
            return ExitCode::from(2);
        }
        return ExitCode::from(lsp::serve() as u8);
    }
    if args[0] == "termcheck" {
        // R-03（task-125）：`termcheck` 已进 `--help`/`termcheck --help`；与 `lsp` 一致，多余参数报用法错误（exit 2）。
        if let Some(extra) = args.get(1) {
            eprintln!("错误：`termcheck` 不接受参数 `{extra}`（只有 --help）");
            return ExitCode::from(2);
        }
        print!("{}", term::probe());
        return ExitCode::SUCCESS;
    }
    if args[0] == "audit" {
        return run_audit(&args[1..]);
    }
    if args[0] == "edit" {
        return run_edit(&args[1..]);
    }
    if args[0] == "pkg" {
        return run_pkg(&args[1..]);
    }
    if args[0] == "fmt" {
        return run_fmt(&args[1..]);
    }
    if args[0] == "env" {
        // 第 353 轮：`env` 只接受 `--json`（且可省）；此前 `env --bogus` 静默输出 JSON、exit 0。
        for a in &args[1..] {
            if a != "--json" {
                eprintln!(
                    "错误：`env` 不认识参数 `{a}`（只接受 --json；`--json` 可省，始终输出 JSON）"
                );
                return ExitCode::from(2);
            }
        }
        return ExitCode::from(cli::env_json() as u8);
    }
    if args[0] == "doctor" {
        return ExitCode::from(cli::doctor(&args[1..]) as u8);
    }
    if args[0] == "new" {
        return ExitCode::from(cli::new_project(&args[1..]) as u8);
    }
    if args[0] == "target" {
        return ExitCode::from(run_target(&args[1..]) as u8);
    }
    if args[0] == "build" {
        return ExitCode::from(build::build(&args[1..]) as u8);
    }
    if args[0] == "run" {
        return ExitCode::from(build::run(&args[1..]) as u8);
    }
    if args[0] == "test" {
        return test_runner::run(&args[1..]);
    }
    if args[0] == "doc" {
        return run_doc(&args[1..]);
    }
    if args[0] == "dap" {
        // 第 386 轮：`dap` 不接受参数（`--help`/`-h` 已由 subcommand_help 拦截）；此前 `dap --bogus`/`dap foo`/
        // `dap --version` 都被静默忽略并启动服务（stdin 关闭时 exit 0）——与 353 修的 `lsp --bogus` 同类。
        // 现在明确报错 exit 2（和 `lsp` 的「不接受参数」口径一致）。
        if let Some(extra) = args.get(1) {
            eprintln!("错误：`dap` 不接受参数 `{extra}`（只有 --help；服务端走 stdio）");
            return ExitCode::from(2);
        }
        return ExitCode::from(dap::serve() as u8);
    }

    let mut emit_ir = false;
    let mut emit_mir = false;
    let mut run = false;
    let mut freestanding = false;
    let mut target: Option<String> = None;
    let mut opt: String = "-O0".to_string();
    let mut output: Option<String> = None;
    let mut source: Option<String> = None;
    // 裸机加载地址；64 位 payload 需要链到与 32 位 trampoline 不重叠的地址
    let mut image_base: u64 = 0x100000;
    // 用户是否**显式**给了 `--image-base`（要和默认值区分：--boot-image 的基址另有来源）
    let mut image_base_set = false;
    // 一条命令出可启动镜像（M4；内部走 M3 的流水线，见 `image.rs`）
    let mut boot_image = false;
    // 只要内核 ELF，不套 32 位加载器（M5：x86_64 的 `--freestanding` 默认产可启动镜像，
    // 这是给"嵌入/检查内核本身"留的出口，不是给用户程序的）
    let mut kernel_only = false;
    // 诊断输出格式：human（默认，人读）| json（机器读，LSP 用）
    let mut diag_json = false;
    // 只诊断、不产出（LSP / CI）
    let mut check_only = false;
    // `--hover`：给 LSP 算"光标处符号的类型"
    let mut hover = false;
    // `--hints`：给 LSP 的 inlay hint 输出推断点（`lanc --hints <文件>`）
    let mut inlay_hints = false;
    let mut hover_at: Option<usize> = None;
    // 出汇编而不是可执行文件（性能调查用）
    let mut emit_asm = false;
    // -g / --debug-info：产 DWARF 行表（L6 lanc dap 的前置）
    let mut debug_info = false;
    // 简单循环的向量化宽度提示。默认 4：全量 22 对复测把 <0.95 从 6 项降到 3 项；
    // `--loop-vec-width 0` 显式关掉（见 docs/l7 §2.13l）。
    let mut loop_vec_width: u32 = 4;
    // --loop-vec-width auto：按 target 原生位宽推导（和显式数字二选一）
    let mut loop_vec_width_auto = false;
    // GAP-02：借用参数属性默认关闭（实验性）；`--param-attrs=on` 显式打开。
    let mut param_attrs = false;
    // `--overflow-checks=off`：关掉溢出/移位检查（回绕语义，像 C）。
    // L7c：基准要跟 C -O2 比，而 C 不做检查；默认**开**，只有显式指定才关。
    // 默认**不写死**：按优化级别决定（规格 F-4），`None` = 跟随 `debug_assertions`
    let mut overflow_checks: Option<bool> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--emit-ir" => emit_ir = true,
            "--emit-mir" => emit_mir = true,
            "--run" => run = true,
            "--freestanding" => freestanding = true,
            // 第 385 轮：`-o`/`--target` 缺值旧**静默忽略**（`lanc r7.man -o` 照常编到临时目录 exit 0；
            // `lanc r7.man --target` 照常按宿主编 exit 0）；现在明确 exit 2。
            "-o" => {
                i += 1;
                match args.get(i) {
                    Some(o) if !o.is_empty() => output = Some(o.clone()),
                    _ => {
                        eprintln!("错误：`-o` 需要一个输出路径");
                        return ExitCode::from(2);
                    }
                }
            }
            "--target" => {
                i += 1;
                match args.get(i) {
                    Some(t) if !t.is_empty() && !t.starts_with('-') => target = Some(t.clone()),
                    _ => {
                        eprintln!(
                            "错误：`--target` 需要一个目标三元组（如 `x86_64-unknown-none` / `aarch64-unknown-none`）"
                        );
                        return ExitCode::from(2);
                    }
                }
            }
            "--image-base" => {
                i += 1;
                match args.get(i).and_then(|s| {
                    let s = s.trim_start_matches("0x");
                    u64::from_str_radix(s, 16).ok()
                }) {
                    Some(v) => {
                        image_base = v;
                        image_base_set = true;
                    }
                    None => {
                        eprintln!("错误：`--image-base` 需要十六进制地址，例如 0x200000");
                        return ExitCode::from(2);
                    }
                }
            }
            "--boot-image" => boot_image = true,
            "--kernel-only" => kernel_only = true,
            "--check" => check_only = true,
            // LSP hover 的后端：`--hover --at <字节偏移> <文件>`
            // 输出一行"符号：类型"，找不到就退 2（LSP 会把空结果当"没有 hover"）。
            "--hover" => hover = true,
            // LSP inlay hint 的后端：`--hints <文件>`，逐行 `行:列\t: 类型`
            "--hints" => inlay_hints = true,
            "--at" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    Some(n) => hover_at = Some(n),
                    None => {
                        eprintln!("错误：`--at` 需要字节偏移（整数）");
                        return ExitCode::from(2);
                    }
                }
            }
            "--emit-asm" => emit_asm = true,
            // -g：调试信息（clang 也传 -g，否则 DWARF 进不了产物）
            "-g" | "--debug-info" => debug_info = true,
            "--overflow-checks" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("off") | Some("false") | Some("no") => overflow_checks = Some(false),
                    Some("on") | Some("true") | Some("yes") => overflow_checks = Some(true),
                    _ => {
                        eprintln!("错误：`--overflow-checks` 只接受 `on` 或 `off`");
                        return ExitCode::from(2);
                    }
                }
            }
            // 也接受 `--overflow-checks=off`（少打一个空格的习惯写法）
            other if other.starts_with("--overflow-checks=") => {
                match other.trim_start_matches("--overflow-checks=") {
                    "off" | "false" | "no" => overflow_checks = Some(false),
                    "on" | "true" | "yes" => overflow_checks = Some(true),
                    _ => {
                        eprintln!("错误：`--overflow-checks` 只接受 `on` 或 `off`");
                        return ExitCode::from(2);
                    }
                }
            }
            "--param-attrs" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("on") | Some("true") | Some("yes") => param_attrs = true,
                    Some("off") | Some("false") | Some("no") => param_attrs = false,
                    _ => {
                        eprintln!("错误：`--param-attrs` 只接受 `on` 或 `off`");
                        return ExitCode::from(2);
                    }
                }
            }
            other if other.starts_with("--param-attrs=") => {
                match other.trim_start_matches("--param-attrs=") {
                    "on" | "true" | "yes" => param_attrs = true,
                    "off" | "false" | "no" => param_attrs = false,
                    _ => {
                        eprintln!("错误：`--param-attrs` 只接受 `on` 或 `off`");
                        return ExitCode::from(2);
                    }
                }
            }
            "--loop-vec-width" => {
                i += 1;
                // `auto`：按 target 原生位宽推 VF（14 章 §3.8 / L7c）
                match args.get(i).map(|s| s.as_str()) {
                    Some("auto") => {
                        loop_vec_width = 0;
                        loop_vec_width_auto = true;
                    }
                    Some(v) => match v.parse::<u32>() {
                        Ok(n) => loop_vec_width = n,
                        Err(_) => {
                            eprintln!("错误：`--loop-vec-width` 需要整数或 `auto`，例如 4 / auto");
                            return ExitCode::from(2);
                        }
                    },
                    None => {
                        eprintln!("错误：`--loop-vec-width` 需要整数或 `auto`，例如 4 / auto");
                        return ExitCode::from(2);
                    }
                }
            }
            "--diag-format" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("json") => diag_json = true,
                    Some("human") => diag_json = false,
                    _ => {
                        eprintln!("错误：`--diag-format` 只接受 `human` 或 `json`");
                        return ExitCode::from(2);
                    }
                }
            }
            "-O0" | "-O1" | "-O2" | "-O3" | "-Os" => opt = args[i].clone(),
            // 第 385 轮：未知选项旧被当成**输入文件名**——`lanc --bogus r7.man` 报「只接受一个输入文件
            // （多给了 r7.man；已有 --bogus）」、`lanc --bogus` 报「读不到 `--bogus`」；`-O9`/`-O` 同样。
            // 现在按其它子命令的口径明确报「不认识的参数 / 非法优化级别」exit 2。
            other if other.starts_with("-O") => {
                eprintln!(
                    "错误：`{other}` 不是合法优化级别（只支持 `-O0` / `-O1` / `-O2` / `-O3` / `-Os`）"
                );
                return ExitCode::from(2);
            }
            other if other.starts_with('-') => {
                eprintln!("错误：不认识的参数 `{other}`（`lanc --help` 查看可用选项；选项要放在输入文件前面）");
                return ExitCode::from(2);
            }
            other => {
                if let Some(prev) = &source {
                    // 第 373 轮：**多输入文件不再静默「后者赢」**——`lanc --check a.man b.man` 旧只查 b.man
                    // （a 的诊断被吞）；`lanc a.man b.man`/`--run`/`--emit-ir`/`--hover`/`--hints` 同理。
                    eprintln!("错误：`lanc` 只接受一个输入文件（多给了 `{other}`；已有 `{prev}`）");
                    return ExitCode::from(2);
                }
                source = Some(other.to_string());
            }
        }
        i += 1;
    }

    let Some(path) = source else {
        eprintln!("错误：没有输入文件");
        return ExitCode::from(2);
    };

    // 第 384 轮：**单文件模式互斥校验**——旧代码里 `--check`/`--run`/`--emit-ir`/`--emit-mir`/`--emit-asm`/
    // `--hover`/`--hints` 同时给会**静默忽略其中一个**（实测 `--check --run` 不跑、`--emit-ir --emit-mir` 只出 MIR、
    // `--run --emit-ir` 不跑、`--check --emit-ir` 两样都不做、`--hover --hints` 什么都不出）；`-o` 配 `--check`/
    // `--hover`/`--hints` 也被静默忽略；`--at` 单独给更是什么都不做。这里一律明确报错 exit 2（与 357/358/373 同类）。
    let modes: [(&str, bool); 7] = [
        ("--check", check_only),
        ("--run", run),
        ("--emit-ir", emit_ir),
        ("--emit-mir", emit_mir),
        ("--emit-asm", emit_asm),
        ("--hover", hover),
        ("--hints", inlay_hints),
    ];
    let active: Vec<&str> = modes
        .iter()
        .filter(|(_, on)| *on)
        .map(|(n, _)| *n)
        .collect();
    if active.len() > 1 {
        eprintln!(
            "错误：`{}` 和 `{}` 不能一起用（一条命令只做一件事：编译 / --run / --check / --emit-ir / --emit-mir / --emit-asm / --hover / --hints）",
            active[0], active[1]
        );
        return ExitCode::from(2);
    }
    if let Some(o) = &output {
        let non_output = if check_only {
            Some("--check")
        } else if hover {
            Some("--hover")
        } else if inlay_hints {
            Some("--hints")
        } else {
            None
        };
        if let Some(m) = non_output {
            eprintln!("错误：`{m}` 不产出文件，不能和 `-o {o}` 一起用");
            return ExitCode::from(2);
        }
    }
    if hover_at.is_some() && !hover {
        eprintln!(
            "错误：`--at` 只和 `--hover` 一起用（`lanc --hover --at <字节偏移> <文件.man>`）"
        );
        return ExitCode::from(2);
    }
    // 注：`--hover` 缺 `--at` 仍由原有检查（语义检查后）报「用法：lanc --hover --at …」；不在此提前，
    // 否则 `--boot-image --hover` 会先报 hover 用法而掩盖 `--boot-image` 冲突。

    // `--kernel-only` 是 `--kernel-only` 的出口，不是独立模式：它必须依附
    // `--freestanding`，且和"出可启动镜像"互斥（一个说"套加载器"，一个说"不套"）。
    if kernel_only {
        if boot_image {
            eprintln!("错误：`--kernel-only` 和 `--boot-image` 互斥（一个不套加载器，一个要套）");
            return ExitCode::from(2);
        }
        if !freestanding {
            eprintln!(
                "错误：`--kernel-only` 只和 `--freestanding` 一起用——\
                 它的意思是「只产内核 ELF，不套 32 位加载器」"
            );
            return ExitCode::from(2);
        }
    }

    // `--boot-image` 是"出镜像"模式：它自己决定产物和步骤，
    // 和"只诊断/只出中间产物/直接跑"是互斥的。静默忽略其中一半才是坑。
    if boot_image {
        let conflict = if emit_ir {
            Some("--emit-ir")
        } else if emit_mir {
            Some("--emit-mir")
        } else if emit_asm {
            Some("--emit-asm")
        } else if check_only {
            Some("--check")
        } else if run {
            Some("--run")
        } else if hover {
            Some("--hover")
        } else if inlay_hints {
            Some("--hints")
        } else {
            None
        };
        if let Some(flag) = conflict {
            eprintln!("错误：`--boot-image` 不能和 `{flag}` 一起用（一条命令只产一个可启动镜像）");
            return ExitCode::from(2);
        }
    }

    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误：读不到 `{path}`：{e}");
            return ExitCode::from(2);
        }
    };
    let mut sources = SourceMap::new(path.clone(), src.clone());

    // B3-R19（GAP-25）：`MAN_PHASE_TIME=1` 阶段计时**起点提前到 parse 之前**（旧计时从 resolve 前才开始：
    // 真正 lex+parse 的时间落在 total−phase_end 里，而打印的 `[phase] parse` 其实是 resolve 累计——
    // PowerShell 还会把首行 `[phase] resolve` 吃掉前缀 → 之前证据把 resolve 当 parse）。现在：
    // `parse` = lex+parser；`resolve` = resolve；`libs` 等归入 parse 与 resolve 之间的差值。
    let phase_t0 = std::time::Instant::now();
    let phase_on = std::env::var_os("MAN_PHASE_TIME").is_some();
    macro_rules! phase_mark {
        ($name:expr) => {
            if phase_on {
                eprintln!("[phase] {} {:.3}s", $name, phase_t0.elapsed().as_secs_f64());
            }
        };
    }

    // ---- 前端 ----
    let parsed = parse(&src);
    phase_mark!("parse");
    if report_map(&sources, diag_json, &parsed.diags) {
        return ExitCode::FAILURE;
    }

    let chosen = match (&target, freestanding || boot_image) {
        (Some(t), _) => t.clone(),
        (None, true) => "x86_64-unknown-none".to_string(),
        (None, false) => host_triple().to_string(),
    };
    // 加载器是 32 位代码 + 长模式跳转，只认 x86_64 内核。
    if boot_image && !chosen.starts_with("x86_64") {
        eprintln!(
            "错误：`--boot-image` 只产 x86_64 内核（32 位加载器切长模式后跳进去），\
             不支持目标 `{chosen}`"
        );
        return ExitCode::from(2);
    }

    // M5：x86_64 上的 `--freestanding` **默认产可启动镜像**。
    // 旧行为（裸 ELF64）是个陷阱：默认产物 QEMU 根本起不来。
    // i386 不套加载器（那是用户自己写 multiboot 头的场景），要裸内核用 `--kernel-only`。
    //
    // 但"只出中间产物/只诊断"的模式（`--emit-ir`/`--emit-mir`/`--check`/`--emit-asm`）
    // 根本不会走到链接，所以它们不该受镜像的约束——例如 `--emit-ir --image-base`
    // 是合法的（IR 里没有基址这回事），别拿镜像的规矩去拒它。
    let emits_instead = emit_ir || emit_mir || check_only || emit_asm;
    let bootable = (boot_image || freestanding)
        && !kernel_only
        && !emits_instead
        && chosen.starts_with("x86_64");
    if bootable {
        // 可启动镜像的基址由 `boot/loader.ld` 决定（32 位加载器按它跳转），
        // 编译器不能一边改内核地址一边不改加载器。
        if image_base_set {
            eprintln!(
                "错误：可启动镜像的基址来自内嵌的 `boot/loader.ld`，不能用 `--image-base` 单独改；\
                 要自己指定基址请用 `--freestanding --kernel-only`（只产内核 ELF）"
            );
            return ExitCode::from(2);
        }
        // 裸机镜像在宿主机上跑不了：QEMU 之外没有能执行它的东西。
        if run {
            eprintln!(
                "错误：`--run` 不能和可启动镜像一起用——它是 32 位裸机镜像，\
                 要在 QEMU 里跑（`scripts\\boot-m3.ps1 -Run 4`），宿主机执行不了"
            );
            return ExitCode::from(2);
        }
    }
    // 第 385 轮：`--run` 只跑**宿主、非裸机**产物——
    // - `--freestanding`/`--kernel-only`/交叉目标产物在宿主机不可执行：旧代码在 freestanding 链接完成后直接
    //   `return SUCCESS`，`--run` 被静默忽略（实测 `--run --freestanding --target aarch64-unknown-none` exit 0 没跑）；
    // - `--target <非宿主>` 在非 freestanding 路径下实际仍按宿主编译（target 只影响 IR/前端），`--run` 会跑出
    //   宿主结果（实测 `--run --target aarch64-unknown-none` 跑出 7）→ 必须显式拒绝，避免「以为跑了交叉目标」。
    if run && freestanding {
        eprintln!(
            "错误：`--run` 不能跑裸机产物（`--freestanding`/`--kernel-only` 产物要在 QEMU/目标机里跑）；\
             要本机运行请去掉 `--freestanding`"
        );
        return ExitCode::from(2);
    }
    if run {
        if let Some(t) = target.as_deref() {
            if t != host_triple() {
                eprintln!(
                    "错误：`--run` 只能跑宿主目标 `{}` 的产物；`--target {t}` 是交叉目标，不能在本机执行\
                     （交叉产物请用 QEMU/目标机）",
                    host_triple()
                );
                return ExitCode::from(2);
            }
        }
    }
    // `.mans` 库：项目根目录（源文件所在目录）里的所有 .mans，
    // 免导入直接可用（规划 §7.5）。库在前、主文件在后，主文件可覆写。
    let mut lib_diags: Vec<l_frontend::Diagnostic> = Vec::new();
    let mut lib_index = MansLibraries::default();
    let mut lib_item_count = 0usize;
    // GL-04e：包可见性上下文（无 `mans.toml` 时为空 = 不启用跨包 `#[internal]` 检查，旧行为不变）。
    let mut pkg_ctx = PackageCtx::default();
    let mut program = match load_libraries(&path, &mut lib_diags, &mut sources) {
        Ok(Some(loaded)) => {
            lib_index = loaded.index;
            lib_item_count = loaded.items.len();
            pkg_ctx = loaded.packages;
            let mut items = loaded.items;
            items.extend(parsed.program.items.clone());
            l_frontend::ast::Program { items }
        }
        Ok(None) => parsed.program.clone(),
        // GL-04e：入口在包内但 manifest/依赖树无效（E-PKG-*）→ 显式失败，不静默忽略包边界。
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    program.items.shrink_to_fit();
    if report_map(&sources, diag_json, &lib_diags) {
        return ExitCode::FAILURE;
    }

    // GL-11c R12（2027-01-02）：`std::alloc::GlobalAlloc`/`Allocator` 是编译器提供的内置
    // trait——用户导入时注入 trait 声明（Man 类型语法不接受全限定类型，故同时注入类型导入）。
    // GlobalAlloc 可被 `#[global_allocator]` 的转发 shim 静态分派；Allocator 供泛型分配器代码使用。
    let uses_global_alloc_trait = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "alloc"
                    && u.path[2] == "GlobalAlloc"
        )
    });
    let uses_allocator_trait = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "alloc"
                    && u.path[2] == "Allocator"
        )
    });
    if uses_global_alloc_trait || uses_allocator_trait {
        let mut trait_src = String::from("use std::alloc::Layout\n");
        if uses_allocator_trait {
            trait_src.push_str("use std::alloc::AllocError\nuse std::alloc::Region\n");
        }
        if uses_global_alloc_trait {
            trait_src.push_str(
                r#"trait GlobalAlloc {
    unsafe fn alloc(&self, layout: Layout) *mut u8
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout)
    unsafe fn alloc_zeroed(&self, layout: Layout) *mut u8 {
        let mut p: *mut u8 = 0usize as *mut u8
        unsafe { p = self.alloc(layout) }
        if p as usize == 0usize { return p }
        let mut i: usize = 0usize
        while i < layout.size {
            unsafe {
                let q = (p as usize + i) as *mut u8
                *q = 0u8
            }
            i = i + 1usize
        }
        return p
    }
    unsafe fn realloc(&self, ptr: *mut u8, old: Layout, new: Layout) *mut u8 {
        let mut np: *mut u8 = 0usize as *mut u8
        unsafe { np = self.alloc(new) }
        if np as usize == 0usize { return np }
        let mut n: usize = old.size
        if new.size < n { n = new.size }
        let mut i: usize = 0usize
        while i < n {
            unsafe {
                let src = (ptr as usize + i) as *const u8
                let dst = (np as usize + i) as *mut u8
                *dst = *src
            }
            i = i + 1usize
        }
        unsafe { self.dealloc(ptr, old) }
        return np
    }
}
"#,
            );
        }
        if uses_allocator_trait {
            trait_src.push_str(
                r#"trait Allocator {
    unsafe fn alloc(&mut self, layout: Layout) Result<*mut u8, AllocError>
    unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout)
    unsafe fn alloc_zeroed(&mut self, layout: Layout) Result<*mut u8, AllocError> {
        let mut r: Result<*mut u8, AllocError> = Result::Err(AllocError::OutOfMemory)
        unsafe { r = self.alloc(layout) }
        match r {
            Result::Ok(p) => {
                let mut i: usize = 0usize
                while i < layout.size {
                    unsafe {
                        let q = (p as usize + i) as *mut u8
                        *q = 0u8
                    }
                    i = i + 1usize
                }
                return Result::Ok(p)
            }
            Result::Err(e) => { return Result::Err(e) }
        }
    }
    unsafe fn realloc(&mut self, ptr: *mut u8, old: Layout, new: Layout) Result<*mut u8, AllocError> {
        let mut r: Result<*mut u8, AllocError> = Result::Err(AllocError::OutOfMemory)
        unsafe { r = self.alloc(new) }
        match r {
            Result::Ok(np) => {
                let mut n: usize = old.size
                if new.size < n { n = new.size }
                let mut i: usize = 0usize
                while i < n {
                    unsafe {
                        let src = (ptr as usize + i) as *const u8
                        let dst = (np as usize + i) as *mut u8
                        *dst = *src
                    }
                    i = i + 1usize
                }
                unsafe { self.dealloc(ptr, old) }
                return Result::Ok(np)
            }
            Result::Err(e) => { return Result::Err(e) }
        }
    }
}
impl Allocator for Region {
    unsafe fn alloc(&mut self, layout: Layout) Result<*mut u8, AllocError> {
        return std::alloc::region_try_alloc(self, layout.size, layout.align)
    }
    unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        let _ = ptr
        let _ = layout.size
        let _ = layout.align
    }
}
"#,
            );
        }
        let fid = sources.add(
            std::path::Path::new("<allocator_traits>"),
            trait_src.clone(),
        );
        let trait_ast = parse_with_file(&trait_src, fid);
        if report_map(&sources, diag_json, &trait_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(trait_ast.program.items);
    }

    // GL-11c R12（2027-01-02）：`std::io::Write` 是编译器提供的内置 trait；导入时注入声明和
    // `File`/`Vec<u8>`/`String`/`i64` 的 Result 级实现；`BufWriter` 单独按需注入。
    let uses_io_write_trait = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "io"
                    && (u.path[2] == "Write" || u.path[2] == "BufWriter")
        )
    });
    let uses_io_buf_writer = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "io"
                    && u.path[2] == "BufWriter"
        )
    });
    // 2027-01-03 GL-11c R13：`std::cell::{Cell, RefCell}` 内部可变性——导入时注入泛型定义。
    let uses_cell_types = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "cell"
                    && matches!(u.path[2].as_str(), "Cell" | "RefCell")
        )
    });
    // 2027-01-03 GL-11c R13：`std::mem::{ManuallyDrop, forget}` 显式泄漏——导入时注入泛型定义。
    let uses_manually_drop = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "mem"
                    && (u.path[2] == "ManuallyDrop" || u.path[2] == "forget")
        )
    });
    // 2027-01-03 GL-11c R13：`std::mem::MaybeUninit`——导入时注入泛型定义。
    let uses_maybe_uninit = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "mem"
                    && u.path[2] == "MaybeUninit"
        )
    });
    // 2027-01-03 GL-11c R13：`std::rc::Rc` 引用计数（单线程）——导入时注入定义（同时按需注入
    // MaybeUninit，供 RcBox 保存未初始化槽位）。
    let uses_rc = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "rc"
                    && (u.path[2] == "Rc" || u.path[2] == "RcWeak")
        )
    });
    // 2027-01-03 GL-11c R13：`std::sync::Arc` 跨线程引用计数（原子计数）——导入时注入定义
    // （同时按需注入 MaybeUninit）。
    let uses_arc = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "sync"
                    && (u.path[2] == "Arc" || u.path[2] == "ArcWeak")
        )
    });
    // 2027-01-03 GL-11c R12：`#[derive(Clone)]` 也需要 Clone trait/impls（未显式 use 时自动注入）。
    let has_derive_clone = program.items.iter().any(|it| match it {
        l_frontend::ast::Item::Struct(s) => s.attrs.iter().any(|a| {
            a.name == "derive"
                && a.args
                    .iter()
                    .any(|arg| arg.name == "Clone" && arg.value.is_none())
        }),
        l_frontend::ast::Item::Enum(e) => e.attrs.iter().any(|a| {
            a.name == "derive"
                && a.args
                    .iter()
                    .any(|arg| arg.name == "Clone" && arg.value.is_none())
        }),
        _ => false,
    });
    // 2027-01-03 GL-11c R12：`std::clone::Clone` 显式深拷贝 trait——导入时注入 trait 与常用
    // 具体类型的 impl（标量/String/Vec<T>/Box<T>/Option<T>/Result<T,E>/HashMap/Rc/Arc 等；仅 host 目标）。
    let uses_clone = has_derive_clone
        || program.items.iter().any(|it| {
            matches!(
                it,
                l_frontend::ast::Item::Use(u)
                    if u.path.len() == 3
                        && u.path[0] == "std"
                        && u.path[1] == "clone"
                        && u.path[2] == "Clone"
            )
        });
    // 2027-01-03 GL-11c R13：`std::sync::Ordering`（原子内存序枚举）——导入时注入枚举。
    let uses_ordering = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "sync"
                    && u.path[2] == "Ordering"
        )
    });
    // 2027-01-03 GL-11c R13：`std::alloc::{Pool, Slot}` 类型化固定池——导入时注入泛型定义。
    let uses_pool_types = program.items.iter().any(|it| {
        matches!(
            it,
            l_frontend::ast::Item::Use(u)
                if u.path.len() == 3
                    && u.path[0] == "std"
                    && u.path[1] == "alloc"
                    && (u.path[2] == "Pool" || u.path[2] == "Slot")
        )
    });
    if uses_io_write_trait {
        let write_src = r#"use std::io::Error
use std::fs::File
trait Write {
    fn write(&mut self, data: &[u8]) Result<usize, Error>
    fn write_all(&mut self, data: &[u8]) Result<(), Error> {
        let mut i: usize = 0usize
        while i < data.len {
            let one: [u8; 1] = [data[i]]
            let bytes: &[u8] = (&one) as &[u8]
            let r = self.write(bytes)
            match r {
                Result::Ok(n) => {
                    if n != 1usize {
                        return Result::Err(std::io::error_from_code(5i64))
                    }
                }
                Result::Err(e) => { return Result::Err(e) }
            }
            i = i + 1usize
        }
        return std::io::ok_result()
    }
    fn write_vectored(&mut self, bufs: &[&[u8]]) Result<usize, Error> {
        let mut total: usize = 0usize
        let mut i: usize = 0usize
        while i < bufs.len {
            let r = self.write_all(bufs[i])
            match r {
                Result::Ok(_x) => { total = total + bufs[i].len }
                Result::Err(e) => { return Result::Err(e) }
            }
            i = i + 1usize
        }
        return Result::Ok(total)
    }
    fn flush(&mut self) Result<(), Error> {
        return std::io::ok_result()
    }
}
impl Write for File {
    fn write(&mut self, data: &[u8]) Result<usize, Error> {
        let r = std::fs::write_some_result(self, data)
        match r {
            Result::Ok(n) => { return Result::Ok(n as usize) }
            Result::Err(e) => { return Result::Err(e) }
        }
    }
    fn write_all(&mut self, data: &[u8]) Result<(), Error> {
        return std::io::write_all_result(self, data)
    }
    fn write_vectored(&mut self, bufs: &[&[u8]]) Result<usize, Error> {
        let mut total: usize = 0usize
        let mut i: usize = 0usize
        while i < bufs.len {
            let r = std::io::write_all_result(self, bufs[i])
            match r {
                Result::Ok(_x) => { total = total + bufs[i].len }
                Result::Err(e) => { return Result::Err(e) }
            }
            i = i + 1usize
        }
        return Result::Ok(total)
    }
    fn flush(&mut self) Result<(), Error> {
        return std::fs::flush_file_result(self)
    }
}
impl Write for Vec<u8> {
    fn write(&mut self, data: &[u8]) Result<usize, Error> {
        let mut i: usize = 0usize
        while i < data.len {
            if !vec_try_push(self, data[i]) {
                return Result::Err(std::io::error_from_code(12i64))
            }
            i = i + 1usize
        }
        return Result::Ok(data.len)
    }
    fn write_all(&mut self, data: &[u8]) Result<(), Error> {
        let mut i: usize = 0usize
        while i < data.len {
            if !vec_try_push(self, data[i]) {
                return Result::Err(std::io::error_from_code(12i64))
            }
            i = i + 1usize
        }
        return std::io::ok_result()
    }
}
impl Write for String {
    fn write(&mut self, data: &[u8]) Result<usize, Error> {
        let o = str_from_utf8(data)
        match o {
            Option::Some(t) => {
                if !string_try_push_str(self, t) {
                    return Result::Err(std::io::error_from_code(12i64))
                }
                return Result::Ok(data.len)
            }
            Option::None => { return Result::Err(std::io::error_from_code(22i64)) }
        }
    }
    fn write_all(&mut self, data: &[u8]) Result<(), Error> {
        let r = self.write(data)
        match r {
            Result::Ok(_n) => { return std::io::ok_result() }
            Result::Err(e) => { return Result::Err(e) }
        }
    }
}
impl Write for i64 {
    fn write(&mut self, data: &[u8]) Result<usize, Error> {
        let r = std::fs::write_some_result(*self, data)
        match r {
            Result::Ok(n) => { return Result::Ok(n as usize) }
            Result::Err(e) => { return Result::Err(e) }
        }
    }
    fn write_all(&mut self, data: &[u8]) Result<(), Error> {
        return std::io::write_all_result(*self, data)
    }
    fn write_vectored(&mut self, bufs: &[&[u8]]) Result<usize, Error> {
        let mut total: usize = 0usize
        let mut i: usize = 0usize
        while i < bufs.len {
            let r = std::io::write_all_result(*self, bufs[i])
            match r {
                Result::Ok(_x) => { total = total + bufs[i].len }
                Result::Err(e) => { return Result::Err(e) }
            }
            i = i + 1usize
        }
        return Result::Ok(total)
    }
    fn flush(&mut self) Result<(), Error> {
        return std::fs::flush_file_result(*self)
    }
}
"#;
        let fid = sources.add(
            std::path::Path::new("<io_write_trait>"),
            write_src.to_string(),
        );
        let write_ast = parse_with_file(write_src, fid);
        if report_map(&sources, diag_json, &write_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(write_ast.program.items);
    }
    if uses_io_buf_writer {
        let buf_src = r#"struct BufWriter<W: Write> {
    inner: W,
    buf: Vec<u8>,
    cap: usize,
}
impl<W: Write> BufWriter<W> {
    fn new(inner: W) BufWriter<W> {
        let b: Vec<u8> = vec_new()
        return BufWriter(inner, b, 0usize)
    }
    fn with_capacity(cap: usize, inner: W) BufWriter<W> {
        let b: Vec<u8> = vec_with_capacity(cap)
        return BufWriter(inner, b, cap)
    }
    fn buffered(&self) usize {
        return vec_len(self.buf)
    }
    fn capacity(&self) usize {
        return vec_capacity(self.buf)
    }
}
impl<W: Write> Write for BufWriter<W> {
    fn write(&mut self, data: &[u8]) Result<usize, Error> {
        let mut i: usize = 0usize
        while i < data.len {
            if !vec_try_push(self.buf, data[i]) {
                return Result::Err(std::io::error_from_code(12i64))
            }
            i = i + 1usize
        }
        if self.cap > 0usize {
            if vec_len(self.buf) >= self.cap {
                let fr = self.flush()
                match fr {
                    Result::Ok(_x) => {}
                    Result::Err(e) => { return Result::Err(e) }
                }
            }
        }
        return Result::Ok(data.len)
    }
    fn write_all(&mut self, data: &[u8]) Result<(), Error> {
        let r = self.write(data)
        match r {
            Result::Ok(_n) => { return std::io::ok_result() }
            Result::Err(e) => { return Result::Err(e) }
        }
    }
    fn write_vectored(&mut self, bufs: &[&[u8]]) Result<usize, Error> {
        let mut total: usize = 0usize
        let mut i: usize = 0usize
        while i < bufs.len {
            let r = self.write_all(bufs[i])
            match r {
                Result::Ok(_x) => { total = total + bufs[i].len }
                Result::Err(e) => { return Result::Err(e) }
            }
            i = i + 1usize
        }
        return Result::Ok(total)
    }
    fn flush(&mut self) Result<(), Error> {
        if vec_len(self.buf) == 0usize {
            return std::io::ok_result()
        }
        let r = self.inner.write_all(&self.buf)
        match r {
            Result::Ok(_x) => {
                vec_clear(self.buf)
                return std::io::ok_result()
            }
            Result::Err(e) => { return Result::Err(e) }
        }
    }
}
impl<W: Write> Drop for BufWriter<W> {
    fn drop(&mut self) {
        let r = self.flush()
        match r {
            Result::Ok(_x) => {}
            Result::Err(_e) => {}
        }
    }
}
"#;
        let fid = sources.add(std::path::Path::new("<io_buf_writer>"), buf_src.to_string());
        let buf_ast = parse_with_file(buf_src, fid);
        if report_map(&sources, diag_json, &buf_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(buf_ast.program.items);
    }

    if uses_cell_types {
        let cell_src = r#"struct Cell<T> {
    value: T,
}
impl<T: Copy> Cell<T> {
    fn new(value: T) Cell<T> {
        return Cell(value)
    }
    fn into_inner(self) T {
        return self.value
    }
    fn get(&self) T {
        unsafe { return *(&self.value as *const T) }
    }
    fn set(&self, value: T) {
        unsafe {
            let p: *mut T = (&self.value as *const T) as *mut T
            *p = value
        }
    }
    fn replace(&self, value: T) T {
        unsafe {
            let old: T = *(&self.value as *const T)
            let p: *mut T = (&self.value as *const T) as *mut T
            *p = value
            return old
        }
    }
}
struct RefCell<T> {
    value: T,
    borrow: i64,
}
impl<T> RefCell<T> {
    fn new(value: T) RefCell<T> {
        return RefCell(value, 0i64)
    }
    fn into_inner(self) T {
        return self.value
    }
    fn borrow<U>(&self, f: fn(&T, &RefCell<T>) -> U) Option<U> {
        if self.borrow < 0i64 {
            return Option::None
        }
        unsafe {
            let bp: *mut i64 = (&self.borrow as *const i64) as *mut i64
            *bp = *bp + 1i64
        }
        let out: U = f(&self.value, self)
        unsafe {
            let bp: *mut i64 = (&self.borrow as *const i64) as *mut i64
            *bp = *bp - 1i64
        }
        return Option::Some(out)
    }
    fn borrow_mut<U>(&self, f: fn(&mut T, &RefCell<T>) -> U) Option<U> {
        if self.borrow != 0i64 {
            return Option::None
        }
        unsafe {
            let bp: *mut i64 = (&self.borrow as *const i64) as *mut i64
            *bp = -1i64
            let vp: *mut T = (&self.value as *const T) as *mut T
            let out: U = f(&mut *vp, self)
            *bp = 0i64
            return Option::Some(out)
        }
    }
}
"#;
        let fid = sources.add(std::path::Path::new("<cell_types>"), cell_src.to_string());
        let cell_ast = parse_with_file(cell_src, fid);
        if report_map(&sources, diag_json, &cell_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(cell_ast.program.items);
    }

    if uses_manually_drop {
        let md_src = r#"struct ManuallyDrop<T> {
    value: T,
}
impl<T> ManuallyDrop<T> {
    fn new(value: T) ManuallyDrop<T> {
        return ManuallyDrop(value)
    }
    fn into_inner(m: ManuallyDrop<T>) T {
        return m.value
    }
}
unsafe fn forget<T>(value: T) {
    let _m: ManuallyDrop<T> = ManuallyDrop::new(value)
}
"#;
        let fid = sources.add(
            std::path::Path::new("<mem_manually_drop>"),
            md_src.to_string(),
        );
        let md_ast = parse_with_file(md_src, fid);
        if report_map(&sources, diag_json, &md_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(md_ast.program.items);
    }

    if uses_maybe_uninit || uses_rc || uses_arc {
        // v1：`MaybeUninit<T>` 按类型包装内部值；`uninit()` 以 all-zero 位模式表示未初始化存储
        // （zeroed() 对任意 T 开放；零位非法类型须先 write/覆盖），`assume_init` 为 unsafe（调用者保证已初始化）。
        // 内部值不运行 Drop（l-types `is_maybe_uninit` 同 ManuallyDrop）。
        let mu_src = r#"struct MaybeUninit<T> {
    value: T,
}
impl<T> MaybeUninit<T> {
    fn new(value: T) MaybeUninit<T> {
        return MaybeUninit(value)
    }
    fn uninit() MaybeUninit<T> {
        unsafe {
            return MaybeUninit(std::mem::zeroed())
        }
    }
    fn write(&mut self, value: T) {
        let old: T = mem_replace(&mut self.value, value)
        let _leak: MaybeUninit<T> = MaybeUninit::new(old)
    }
    fn as_mut_ptr(&mut self) *mut T {
        return &mut self.value as *mut T
    }
    fn as_ptr(&self) *const T {
        return &self.value as *const T
    }
    unsafe fn assume_init_drop(&mut self) {
        unsafe {
            let _old: T = mem_replace(&mut self.value, std::mem::zeroed())
        }
    }
    unsafe fn assume_init(self) T {
        return self.value
    }
}
"#;
        let fid = sources.add(
            std::path::Path::new("<mem_maybe_uninit>"),
            mu_src.to_string(),
        );
        let mu_ast = parse_with_file(mu_src, fid);
        if report_map(&sources, diag_json, &mu_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(mu_ast.program.items);
    }

    if uses_rc {
        // v1：`Rc<T>` 单线程引用计数。共享堆块 `RcBox<T>` 用 `MaybeUninit<T>` 保存值（堆块本身
        // 无 drop glue，裸指针放置不会析构未初始化旧值）；`strong` 为 usize 并以 AtomicUsize
        // 指针做原子计数（目标 64 位，导入门已限制）；最后一个引用释放时 assume_init_drop 后 free。
        // `new`/`clone`/`strong_count`/`with`；`with` 以回调暴露 `&T`（与 RefCell 同为不逃逸设计）。
        // 注意：mono 会把 owned 泛型参数传给带 &mut self 方法参数时误报 E-DOUBLE-DROP（既有移动
        // 检查缺陷），因此 new 用 mem_replace 内联写槽位，不调用 MaybeUninit::write(value 参数)。
        let rc_src = r#"struct RcBox<T> {
    strong: usize,
    weak: usize,
    value: MaybeUninit<T>,
}
struct Rc<T> {
    ptr: *mut RcBox<T>,
}
struct RcWeak<T> {
    ptr: *mut RcBox<T>,
}
impl<T> Rc<T> {
    fn new(value: T) Rc<T> {
        let mut raw: *mut u8 = 0usize as *mut u8
        unsafe {
            raw = alloc(size_of::<RcBox<T>>(), align_of::<RcBox<T>>())
        }
        let p: *mut RcBox<T> = raw as *mut RcBox<T>
        unsafe {
            *p = RcBox(1usize, 1usize, MaybeUninit::uninit())
            let old: T = mem_replace(&mut (*p).value.value, value)
            let _leak: MaybeUninit<T> = MaybeUninit::new(old)
        }
        return Rc(p)
    }
    fn clone(&self) Rc<T> {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            let _ = atomic_fetch_add_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 1usize, 4u32)
        }
        return Rc(rp)
    }
    fn strong_count(&self) usize {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            return atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
        }
    }
    fn weak_count(&self) usize {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            let s: usize = atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
            let w: usize = atomic_load_usize((&mut (*rp).weak) as *mut usize as *mut AtomicUsize, 0u32)
            if s == 0usize { return w }
            if w == 0usize { return 0usize }
            return w - 1usize
        }
    }
    fn downgrade(&self) RcWeak<T> {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            let _ = atomic_fetch_add_usize((&mut (*rp).weak) as *mut usize as *mut AtomicUsize, 1usize, 4u32)
        }
        return RcWeak(rp)
    }
    fn with<U>(&self, f: fn(&T) -> U) U {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            return f(&(*rp).value.value)
        }
    }
    fn ptr_eq(&self, other: &Rc<T>) bool {
        return (self.ptr as usize) == (other.ptr as usize)
    }
    fn try_new(value: T) Option<Rc<T>> {
        let raw: Option<*mut u8> = std::alloc::try_alloc(size_of::<RcBox<T>>(), align_of::<RcBox<T>>())
        let base: *mut u8 = match raw {
            Option::Some(p) => p,
            Option::None => {
                return Option::None
            }
        }
        let p: *mut RcBox<T> = base as *mut RcBox<T>
        unsafe {
            *p = RcBox(1usize, 1usize, MaybeUninit::uninit())
            let old: T = mem_replace(&mut (*p).value.value, value)
            let _leak: MaybeUninit<T> = MaybeUninit::new(old)
        }
        return Option::Some(Rc(p))
    }
    fn into_raw(self) *mut RcBox<T> {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            let _ = atomic_fetch_add_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 1usize, 4u32)
        }
        return rp
    }
    unsafe fn from_raw(ptr: *mut RcBox<T>) Rc<T> {
        return Rc(ptr)
    }
}
impl<T> RcWeak<T> {
    fn ptr_eq(&self, other: &RcWeak<T>) bool {
        return (self.ptr as usize) == (other.ptr as usize)
    }
    fn upgrade(&self) Option<Rc<T>> {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            let mut cur: usize = atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
            while cur > 0usize {
                let old: usize = atomic_cmpxchg_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, cur, cur + 1usize, 4u32)
                if old == cur {
                    return Option::Some(Rc(rp))
                }
                cur = old
            }
            return Option::None
        }
    }
    fn strong_count(&self) usize {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            return atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
        }
    }
    fn weak_count(&self) usize {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            let s: usize = atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
            let w: usize = atomic_load_usize((&mut (*rp).weak) as *mut usize as *mut AtomicUsize, 0u32)
            if s == 0usize { return w }
            if w == 0usize { return 0usize }
            return w - 1usize
        }
    }
}
impl<T> Drop for Rc<T> {
    fn drop(&mut self) {
        unsafe {
            let p: *mut RcBox<T> = self.ptr
            let old: usize = atomic_fetch_add_usize((&mut (*p).strong) as *mut usize as *mut AtomicUsize, 18446744073709551615usize, 4u32)
            if old == 1usize {
                (*p).value.assume_init_drop()
                let oldw: usize = atomic_fetch_add_usize((&mut (*p).weak) as *mut usize as *mut AtomicUsize, 18446744073709551615usize, 4u32)
                if oldw == 1usize {
                    free(p as *mut u8)
                }
            }
        }
    }
}
impl<T> Drop for RcWeak<T> {
    fn drop(&mut self) {
        unsafe {
            let p: *mut RcBox<T> = self.ptr
            let oldw: usize = atomic_fetch_add_usize((&mut (*p).weak) as *mut usize as *mut AtomicUsize, 18446744073709551615usize, 4u32)
            if oldw == 1usize {
                free(p as *mut u8)
            }
        }
    }
}
"#;
        let fid = sources.add(std::path::Path::new("<rc_rc>"), rc_src.to_string());
        let rc_ast = parse_with_file(rc_src, fid);
        if report_map(&sources, diag_json, &rc_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(rc_ast.program.items);
    }

    if uses_arc {
        // v1：`Arc<T>` 跨线程引用计数。结构与 `Rc<T>` 对称，共享堆块 `ArcBox<T>` 同样以
        // MaybeUninit<T> 槽位 + AtomicUsize 计数管理；区别在 l-types：`Arc<T>` 的 Send/Sync
        // 随 T: Send + Sync（arc_inner 从 ptr→ArcBox→MaybeUninit 取出 T），Rc 为 !Send/!Sync。
        // 同样因 mono 对 owned 泛型参数传给方法参数的 E-DOUBLE-DROP 误报，new 用 mem_replace 内联写槽位。
        let arc_src = r#"struct ArcBox<T> {
    strong: usize,
    weak: usize,
    value: MaybeUninit<T>,
}
struct Arc<T> {
    ptr: *mut ArcBox<T>,
}
struct ArcWeak<T> {
    ptr: *mut ArcBox<T>,
}
impl<T> Arc<T> {
    fn new(value: T) Arc<T> {
        let mut raw: *mut u8 = 0usize as *mut u8
        unsafe {
            raw = alloc(size_of::<ArcBox<T>>(), align_of::<ArcBox<T>>())
        }
        let p: *mut ArcBox<T> = raw as *mut ArcBox<T>
        unsafe {
            *p = ArcBox(1usize, 1usize, MaybeUninit::uninit())
            let old: T = mem_replace(&mut (*p).value.value, value)
            let _leak: MaybeUninit<T> = MaybeUninit::new(old)
        }
        return Arc(p)
    }
    fn clone(&self) Arc<T> {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            let _ = atomic_fetch_add_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 1usize, 4u32)
        }
        return Arc(rp)
    }
    fn strong_count(&self) usize {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            return atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
        }
    }
    fn weak_count(&self) usize {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            let s: usize = atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
            let w: usize = atomic_load_usize((&mut (*rp).weak) as *mut usize as *mut AtomicUsize, 0u32)
            if s == 0usize { return w }
            if w == 0usize { return 0usize }
            return w - 1usize
        }
    }
    fn downgrade(&self) ArcWeak<T> {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            let _ = atomic_fetch_add_usize((&mut (*rp).weak) as *mut usize as *mut AtomicUsize, 1usize, 4u32)
        }
        return ArcWeak(rp)
    }
    fn with<U>(&self, f: fn(&T) -> U) U {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            return f(&(*rp).value.value)
        }
    }
    fn ptr_eq(&self, other: &Arc<T>) bool {
        return (self.ptr as usize) == (other.ptr as usize)
    }
    fn try_new(value: T) Option<Arc<T>> {
        let raw: Option<*mut u8> = std::alloc::try_alloc(size_of::<ArcBox<T>>(), align_of::<ArcBox<T>>())
        let base: *mut u8 = match raw {
            Option::Some(p) => p,
            Option::None => {
                return Option::None
            }
        }
        let p: *mut ArcBox<T> = base as *mut ArcBox<T>
        unsafe {
            *p = ArcBox(1usize, 1usize, MaybeUninit::uninit())
            let old: T = mem_replace(&mut (*p).value.value, value)
            let _leak: MaybeUninit<T> = MaybeUninit::new(old)
        }
        return Option::Some(Arc(p))
    }
    fn into_raw(self) *mut ArcBox<T> {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            let _ = atomic_fetch_add_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 1usize, 4u32)
        }
        return rp
    }
    unsafe fn from_raw(ptr: *mut ArcBox<T>) Arc<T> {
        return Arc(ptr)
    }
}
impl<T> ArcWeak<T> {
    fn ptr_eq(&self, other: &ArcWeak<T>) bool {
        return (self.ptr as usize) == (other.ptr as usize)
    }
    fn upgrade(&self) Option<Arc<T>> {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            let mut cur: usize = atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
            while cur > 0usize {
                let old: usize = atomic_cmpxchg_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, cur, cur + 1usize, 4u32)
                if old == cur {
                    return Option::Some(Arc(rp))
                }
                cur = old
            }
            return Option::None
        }
    }
    fn strong_count(&self) usize {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            return atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
        }
    }
    fn weak_count(&self) usize {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            let s: usize = atomic_load_usize((&mut (*rp).strong) as *mut usize as *mut AtomicUsize, 0u32)
            let w: usize = atomic_load_usize((&mut (*rp).weak) as *mut usize as *mut AtomicUsize, 0u32)
            if s == 0usize { return w }
            if w == 0usize { return 0usize }
            return w - 1usize
        }
    }
}
impl<T> Drop for Arc<T> {
    fn drop(&mut self) {
        unsafe {
            let p: *mut ArcBox<T> = self.ptr
            let old: usize = atomic_fetch_add_usize((&mut (*p).strong) as *mut usize as *mut AtomicUsize, 18446744073709551615usize, 4u32)
            if old == 1usize {
                (*p).value.assume_init_drop()
                let oldw: usize = atomic_fetch_add_usize((&mut (*p).weak) as *mut usize as *mut AtomicUsize, 18446744073709551615usize, 4u32)
                if oldw == 1usize {
                    free(p as *mut u8)
                }
            }
        }
    }
}
impl<T> Drop for ArcWeak<T> {
    fn drop(&mut self) {
        unsafe {
            let p: *mut ArcBox<T> = self.ptr
            let oldw: usize = atomic_fetch_add_usize((&mut (*p).weak) as *mut usize as *mut AtomicUsize, 18446744073709551615usize, 4u32)
            if oldw == 1usize {
                free(p as *mut u8)
            }
        }
    }
}
"#;
        let fid = sources.add(std::path::Path::new("<sync_arc>"), arc_src.to_string());
        let arc_ast = parse_with_file(arc_src, fid);
        if report_map(&sources, diag_json, &arc_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(arc_ast.program.items);
    }

    let clone_hosted =
        l_types::PlatformSpec::from_triple(&chosen, freestanding || boot_image).has_os;
    if uses_clone && clone_hosted {
        // v1：显式 Clone。trait 用 Self 返回（Round 23 的 trait Self 支持）；
        // 标量直接复制；String 以 string_new + string_push_str 深拷贝；Vec<T: Clone> 泛型 impl
        // 依赖 Round 25 mono 的内置泛型 trait impl 实例化（fix_type 触发、Generic self_ty）。
        let mut clone_src = r#"trait Clone {
    fn clone(&self) Self
}
impl Clone for i8 { fn clone(&self) i8 { return *self } }
impl Clone for i16 { fn clone(&self) i16 { return *self } }
impl Clone for i32 { fn clone(&self) i32 { return *self } }
impl Clone for i64 { fn clone(&self) i64 { return *self } }
impl Clone for u8 { fn clone(&self) u8 { return *self } }
impl Clone for u16 { fn clone(&self) u16 { return *self } }
impl Clone for u32 { fn clone(&self) u32 { return *self } }
impl Clone for u64 { fn clone(&self) u64 { return *self } }
impl Clone for f32 { fn clone(&self) f32 { return *self } }
impl Clone for f64 { fn clone(&self) f64 { return *self } }
impl Clone for bool { fn clone(&self) bool { return *self } }
impl Clone for char { fn clone(&self) char { return *self } }
impl Clone for String {
    fn clone(&self) String {
        let mut out: String = string_new()
        string_push_str(out, self)
        return out
    }
}
impl<T: Clone> Clone for Vec<T> {
    fn clone(&self) Vec<T> {
        let mut out: Vec<T> = vec_with_capacity(vec_len(self))
        let mut i: usize = 0usize
        while i < vec_len(self) {
            let r: &T = &self[i]
            let item: T = r.clone()
            vec_push(out, item)
            i = i + 1usize
        }
        return out
    }
}
impl<T: Clone> Clone for Box<T> {
    fn clone(&self) Box<T> {
        let r: &T = &**self
        let c: T = r.clone()
        return box_new(c)
    }
}
impl<T: Clone> Clone for Option<T> {
    fn clone(&self) Option<T> {
        match self {
            Option::Some(v) => {
                let c: T = v.clone()
                return Option::Some(c)
            }
            Option::None => {
                return Option::None
            }
        }
    }
}
impl<T: Clone, E: Clone> Clone for Result<T, E> {
    fn clone(&self) Result<T, E> {
        match self {
            Result::Ok(v) => {
                let c: T = v.clone()
                return Result::Ok(c)
            }
            Result::Err(e) => {
                let c: E = e.clone()
                return Result::Err(c)
            }
        }
    }
}
impl Clone for HashMap<i64, i64> {
    fn clone(&self) HashMap<i64, i64> {
        let mut out: HashMap<i64, i64> = hashmap_new()
        for (k, v) in self {
            hashmap_insert(out, k, v)
        }
        return out
    }
}
"#
        .to_string();
        // 2027-01-03 GL-11c R12：Rc<T>/Arc<T> 的 trait Clone（共享句柄，引用计数 +1；与 Rust 一致，
        // 非深拷贝）。仅在同时导入 `std::clone::Clone` 与 `std::rc::Rc`/`RcWeak` 或 `std::sync::Arc`/`ArcWeak` 时注入。
        if uses_rc {
            clone_src.push_str(
                r#"
impl<T> Clone for Rc<T> {
    fn clone(&self) Rc<T> {
        return self.clone()
    }
}
impl<T> Clone for RcWeak<T> {
    fn clone(&self) RcWeak<T> {
        let rp: *mut RcBox<T> = self.ptr
        unsafe {
            let _ = atomic_fetch_add_usize((&mut (*rp).weak) as *mut usize as *mut AtomicUsize, 1usize, 4u32)
        }
        return RcWeak(rp)
    }
}
"#,
            );
        }
        if uses_arc {
            clone_src.push_str(
                r#"
impl<T> Clone for Arc<T> {
    fn clone(&self) Arc<T> {
        return self.clone()
    }
}
impl<T> Clone for ArcWeak<T> {
    fn clone(&self) ArcWeak<T> {
        let rp: *mut ArcBox<T> = self.ptr
        unsafe {
            let _ = atomic_fetch_add_usize((&mut (*rp).weak) as *mut usize as *mut AtomicUsize, 1usize, 4u32)
        }
        return ArcWeak(rp)
    }
}
"#,
            );
        }
        // 2027-01-03 GL-11c R12/R13：Cell/RefCell/ManuallyDrop 的 Clone（同时导入对应模块与 Clone 时）。
        if uses_cell_types {
            clone_src.push_str(
                r#"
impl<T: Copy> Clone for Cell<T> {
    fn clone(&self) Cell<T> {
        return Cell(self.value)
    }
}
impl<T: Clone> Clone for RefCell<T> {
    fn clone(&self) RefCell<T> {
        return RefCell(self.value.clone(), 0i64)
    }
}
"#,
            );
        }
        if uses_manually_drop {
            clone_src.push_str(
                r#"
impl<T: Clone> Clone for ManuallyDrop<T> {
    fn clone(&self) ManuallyDrop<T> {
        return ManuallyDrop::new(self.value.clone())
    }
}
"#,
            );
        }
        let fid = sources.add(std::path::Path::new("<clone_trait>"), clone_src.clone());
        let clone_ast = parse_with_file(&clone_src, fid);
        if report_map(&sources, diag_json, &clone_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(clone_ast.program.items);
    }

    if uses_ordering {
        let ord_src = r#"enum Ordering {
    Relaxed,
    Acquire,
    Release,
    AcqRel,
    SeqCst,
}
"#;
        let fid = sources.add(std::path::Path::new("<sync_ordering>"), ord_src.to_string());
        let ord_ast = parse_with_file(ord_src, fid);
        if report_map(&sources, diag_json, &ord_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(ord_ast.program.items);
    }

    if uses_pool_types {
        let pool_src = r#"struct Pool<T, const N: usize> {
    free: [u8; N],
    used: usize,
}
struct Slot<T> {
    value: T,
    index: usize,
}
impl<T, const N: usize> Pool<T, N> {
    fn new() Pool<T, N> {
        return Pool([1u8; N], 0usize)
    }
    fn capacity(&self) usize {
        return N
    }
    fn used(&self) usize {
        return self.used
    }
    fn available(&self) usize {
        return N - self.used
    }
    fn is_empty(&self) bool {
        return self.used == 0usize
    }
    fn is_full(&self) bool {
        return self.used == N
    }
    fn alloc(&mut self, value: T) Option<Slot<T>> {
        let mut i: usize = 0usize
        while i < N {
            if self.free[i] == 1u8 {
                self.free[i] = 0u8
                self.used = self.used + 1usize
                return Option::Some(Slot(value, i))
            }
            i = i + 1usize
        }
        return Option::None
    }
    fn release(&mut self, slot: Slot<T>) T {
        if slot.index < N {
            if self.free[slot.index] == 0u8 {
                self.free[slot.index] = 1u8
                self.used = self.used - 1usize
            }
        }
        return slot.value
    }
}
"#;
        let fid = sources.add(
            std::path::Path::new("<alloc_typed_pool>"),
            pool_src.to_string(),
        );
        let pool_ast = parse_with_file(pool_src, fid);
        if report_map(&sources, diag_json, &pool_ast.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(pool_ast.program.items);
    }

    // 2027-01-03 GL-11c R12：内置 `#[derive(Clone)]`（mono 前展开为 Clone impl；须在其后注入 Clone）。
    let _derive_clone_expanded = expand_derive_clone(&mut program);

    // 2027-01-03 GL-11c R12：trait 默认方法——在 mono 前把非泛型 trait 的默认方法
    // 注入所有缺省实现该方法的 impl；泛型 trait 的默认方法由 mono 在实例化时按形参替换后注入。
    expand_default_trait_methods(&mut program);

    // GL-04b：AST 级单态化前置 pass（泛型函数/类型/impl 的实例化、去重、预算、mangling 名）。
    // 放在库项+用户项合并之后、resolve 之前；错误即停（E-MONO-BUDGET / E-UNSUPPORTED / E-TYPE-MISMATCH）。
    let mono = l_hir::mono::monomorphize(&program, target_of(&chosen).pointer_bits);
    if report_map(&sources, diag_json, &mono.diags) {
        return ExitCode::FAILURE;
    }
    let mut program = mono.program;

    // GL-11c R12（2027-01-02）：`#[global_allocator]` v1——在 AST 层合成 C ABI 的
    // `malloc/free` 转发函数，复用既有“用户注入分配器”路径（codegen 省 declare、容器/alloc
    // 全部经 malloc/free 符号）。分配器对象是不可变 static，方法是
    // `alloc(&self, layout: Layout)` 与 `dealloc(&self, ptr, layout: Layout)`（见 13/24 章）。
    let shim_static = program.items.iter().find_map(|it| match it {
        l_frontend::ast::Item::Static { name, attrs, .. }
            if attrs.iter().any(|a| a.name == "global_allocator") =>
        {
            Some(name.clone())
        }
        _ => None,
    });
    if let Some(name) = shim_static {
        let shim_src = format!(
            r#"#[no_mangle]
extern "C" fn malloc(n: usize) *mut u8 {{
    if n > 18446744073709551600usize {{ return 0usize as *mut u8 }}
    let total: usize = n + 16usize
    let l = std::alloc::layout_new(total, 16usize)
    let mut raw: *mut u8 = 0usize as *mut u8
    unsafe {{ raw = (*{name}).alloc(l) }}
    if raw as usize == 0usize {{ return raw }}
    let hp: *mut usize = raw as *mut usize
    unsafe {{ *hp = total }}
    return (raw as usize + 16usize) as *mut u8
}}
#[no_mangle]
extern "C" fn free(p: *mut u8) {{
    if p as usize == 0usize {{ return }}
    let raw: *mut u8 = ((p as usize) - 16usize) as *mut u8
    let hp: *const usize = raw as *const usize
    let mut total: usize = 0usize
    unsafe {{ total = *hp }}
    let l = std::alloc::layout_new(total, 16usize)
    unsafe {{ (*{name}).dealloc(raw, l) }}
}}
"#,
        );
        let fid = sources.add(
            std::path::Path::new("<global_allocator_shim>"),
            shim_src.clone(),
        );
        let shim = parse_with_file(&shim_src, fid);
        if report_map(&sources, diag_json, &shim.diags) {
            return ExitCode::FAILURE;
        }
        program.items.extend(shim.program.items);
    }

    // P0-22：传**真**库索引（以前恒传 `NoLibraries`，`.mans` 的 `use` 必报 E-LIB-NOT-FOUND）。
    // `lib_item_count` 告诉解析器"前 N 项来自库"——它们不该触发"与库同名要给 #[override]"。
    // 来自库的项在 AST 里的位置：解析器据此跳过"遮蔽库函数"检查
    let lib_spans: std::collections::HashSet<l_frontend::Span> = program.items[..lib_item_count]
        .iter()
        .filter_map(|item| match item {
            l_frontend::ast::Item::Fn(f) => Some(f.span),
            l_frontend::ast::Item::Const(c) => Some(c.span),
            l_frontend::ast::Item::Struct(s) => Some(s.span),
            l_frontend::ast::Item::Enum(e) => Some(e.span),
            l_frontend::ast::Item::Static { span, .. } => Some(*span),
            _ => None,
        })
        .collect();
    // GL-08 G8-5a：平台能力投影由「有效目标 triple + freestanding/boot」决定（源码不可覆盖；
    // 24 章 §4.7 R-24.7-b）。当前用于 `use std` 能力门（`has_os=false` → E-PLATFORM-STD-UNAVAILABLE）。
    // 2027-01-02 GL-08：已装 target 包的 `target.toml` 可声明 `has_*` 能力——只能更窄；
    // 声明比 triple 基底更宽 → `E-PLATFORM-SPEC-CONFLICT`（不把冲突静默当成可用）。
    let base_platform = l_types::PlatformSpec::from_triple(&chosen, freestanding || boot_image);
    let platform = match base_platform.narrow_with(crate::targets::platform_claim(&chosen)) {
        Ok(p) => p,
        Err(field) => {
            eprintln!(
                "错误：E-PLATFORM-SPEC-CONFLICT：target 包 `{chosen}` 的 target.toml 声明 `{field} = true`，但目标 triple 基底没有该能力（target 包只能提供更窄声明；24 章 R-24.7-b）"
            );
            return ExitCode::FAILURE;
        }
    };
    // 2027-01-03 GL-11c R12：hosted（has_os）默认 panic handler——无用户 `#[panic_handler]`
    // 时由 codegen 生成 `@l.panic` → CRT abort；freestanding 仍要求用户 handler。
    let hosted_default_panic = platform.has_os;
    let mut hir = resolve_with_platform(
        &program,
        Target {
            freestanding: freestanding || boot_image,
            ..target_of(&chosen)
        },
        &lib_index,
        &lib_spans,
        &pkg_ctx,
        platform,
    );
    // GL-11h R11：`#[link(name = "...")]` 已在语义层校验/去重；宿主链接阶段按序传 `-l`。
    let link_libs = hir.link_libs.clone();
    phase_mark!("resolve");
    if report_map(&sources, diag_json, &hir.diags) {
        return ExitCode::FAILURE;
    }

    let tdiags = check(&mut hir.hir, &mut hir.types);
    if report_map(&sources, diag_json, &tdiags) {
        return ExitCode::FAILURE;
    }

    // LSP hover：到这里类型信息才齐（resolve 给名字、check 给类型），
    // 所以放在语义检查之后、降级之前。
    if inlay_hints {
        // 输出 `行:列\t标签`（LSP 口吻：0 基行、UTF-16 列）。
        // 编译器内部只有字节偏移，换算在这里做一次，LSP 层就不用懂编码。
        for (offset, label) in hover::inlay_hints(&hir.hir, &hir.types, &src) {
            let (line, character) = byte_to_position(&src, offset);
            println!("{line}:{character}\t{label}");
        }
        return ExitCode::SUCCESS;
    }
    if hover {
        let Some(at) = hover_at else {
            eprintln!("用法：lanc --hover --at <字节偏移> <文件.man>");
            return ExitCode::from(2);
        };
        return match hover::hover_at_offset(&hir.hir, &hir.types, &src, at, &parsed.program) {
            Some(text) => {
                println!("{text}");
                ExitCode::SUCCESS
            }
            // 光标不在任何已知符号上：按 LSP 惯例"没有 hover"
            // 第 411 轮：旧代码这里 **exit 2 且什么都不打印**——用户/脚本分不清「偏移没落在符号上」和「用法错误」
            // （用法错也是 exit 2）；`--at` 是字节偏移（不是行列）本来就容易给错。现在：stderr 说明 + **exit 1**
            // （查询「没有结果」不是用法错）；LSP 层不经 CLI，仍回 null（行为不变）。
            None => {
                eprintln!(
                    "偏移 {at} 处没有可悬停的符号（`--at` 是字节偏移，不是行列号；把偏移放在标识符/类型名上）"
                );
                ExitCode::FAILURE
            }
        };
    }

    phase_mark!("check");
    // ---- 中端 ----
    let debug_assertions = opt == "-O0" || opt == "-O1";
    // D70（F-4 已撤销）：**默认所有优化级别都检查**整数 `+ - *` 溢出；
    // `-O2/-O3` 不再自动回绕。要 C-like 回绕只能显式 `--overflow-checks=off`；
    // 要"无检查的性能承诺"用源代码里的 `unchecked { }`（溢出=UB）。
    let mut lowered = l_mir::lower_with_opts(
        &hir.hir,
        &mut hir.types,
        l_mir::LowerOptions {
            debug: debug_assertions,
            overflow_checks: overflow_checks.unwrap_or(true),
        },
    );
    if report_map(&sources, diag_json, &lowered.diags) {
        return ExitCode::FAILURE;
    }

    phase_mark!("lower");
    let vdiags = verify(&lowered.mir, &hir.types);
    if report_map(&sources, diag_json, &vdiags) {
        return ExitCode::FAILURE;
    }
    phase_mark!("verify1");

    let bdiags = l_borrow::check(&lowered.mir, &hir.types);
    if report_map(&sources, diag_json, &bdiags) {
        return ExitCode::FAILURE;
    }

    phase_mark!("borrow");
    let mdiags = l_borrow::check_moves(&lowered.mir, &hir.types);
    if report_map(&sources, diag_json, &mdiags) {
        return ExitCode::FAILURE;
    }

    // MIR DCE（规划 §8.2b）：**放在借用检查之后**——让借用检查看到的是
    // "用户写的那份程序"，别因为删掉死代码而改变借用诊断。
    // 删完再验一遍（验证器是独立检查，DCE 若破坏了不变量要当场炸，而不是静默错值）。
    //
    // **`--check` 也必须走这一段**：否则 check 只验证"DCE 之前"的 MIR，
    // 会放过"DCE 后才不合法"的程序（14 章 §8.1 G-3：语义层接受、代码生成拒绝 = P0）。
    phase_mark!("moves");
    let (dce_stats, changed_fns) = l_mir::dce_track(&mut lowered.mir);
    if phase_on {
        eprintln!(
            "[phase] dce-stats removed_assigns={} removed_blocks={} changed_fns={}",
            dce_stats.removed_assigns,
            dce_stats.removed_blocks,
            changed_fns.len()
        );
    }
    phase_mark!("dce");
    // B3-R6（GAP-25）：DCE 没改动任何函数 → MIR 与 verify1 验证过的完全相同 → 跳过第二遍 verify；
    // 有改动时只对改动函数重跑 `verify_fn`（跨函数/ISR/CS 检查仍全量重算）——见 `verify_after_dce`。
    if changed_fns.is_empty() {
        if phase_on {
            eprintln!("[phase] verify2 skipped (dce no-op)");
        }
    } else {
        let vdiags = l_mir::verify_after_dce(&lowered.mir, &hir.types, Some(&changed_fns));
        phase_mark!("verify2");
        if report_map(&sources, diag_json, &vdiags) {
            return ExitCode::FAILURE;
        }
    }

    // 检查算术一旦生成失败路径，就**必须**有 #[panic_handler]。
    // 没有它，`l.panic` 只是个声明，链接期才炸——那是很差的体验。
    // L8b-4：`#[no_alloc]` 函数（含间接调用链）不许用分配器。
    let na = l_mir::no_alloc_violations(&lowered.mir, &hir.types);
    if !na.is_empty() {
        eprintln!(
            "error[{}]: `#[no_alloc]` 函数里不能用分配器（直接或间接调用 alloc/free）：{}",
            l_frontend::codes::UNSUPPORTED,
            na.join("、")
        );
        return ExitCode::FAILURE;
    }
    // 第 154 轮（L8b-4 补齐）：`#[no_alloc]` 也不允许经函数指针/`dyn`/闭包间接调用
    // （调用图只追直接调用，间接调用无法证明不分配）。
    let nai: Vec<String> = l_mir::no_alloc_indirect_violations(&lowered.mir, &hir.types)
        .into_iter()
        .filter(|n| !na.contains(n))
        .collect();
    if !nai.is_empty() {
        eprintln!(
            "error[{}]: `#[no_alloc]` 函数里不能经函数指针/`dyn`/闭包间接调用（无法证明不分配；改成直接调用）：{}",
            l_frontend::codes::UNSUPPORTED,
            nai.join("、")
        );
        return ExitCode::FAILURE;
    }
    // 第 158 轮（L8b-4 补齐）：`#[no_alloc]` 也不能调静态不可分析的外部调用
    // （库函数 / 无函数体 extern 声明：可能有分配/阻塞效果）。
    let nau: Vec<String> = l_mir::no_alloc_unknown_external_violations(&lowered.mir)
        .into_iter()
        .filter(|n| !na.contains(n) && !nai.contains(n))
        .collect();
    if !nau.is_empty() {
        eprintln!(
            "error[{}]: `#[no_alloc]` 函数里不能调库函数/无函数体 extern 声明（无法证明不分配；改成同文件有函数体的函数）：{}",
            l_frontend::codes::UNSUPPORTED,
            nau.join("、")
        );
        return ExitCode::FAILURE;
    }

    if needs_panic_handler(&lowered.mir)
        && !lowered.mir.fns.iter().any(|f| f.is_panic_handler)
        && !hosted_default_panic
    {
        eprintln!(
            "error[{}]: 有检查算术（除零/移位越界），但没有 `#[panic_handler]`",
            l_frontend::codes::NO_PANIC_HANDLER
        );
        eprintln!("  = help: 加一个 `#[panic_handler] fn on_panic() {{ loop {{ }} }}`");
        return ExitCode::FAILURE;
    }

    // 镜像的入口就是 `#[entry]` 生成的裸桩：没有它，加载器跳到基址也只是跳进
    // 一段没人调用的代码。这里显式报错，不产出一个"能启动但什么都不做"的镜像。
    if boot_image && !lowered.mir.fns.iter().any(|f| f.is_entry) {
        eprintln!(
            "错误：`--boot-image` 需要 `#[entry]` 函数——32 位加载器跳到镜像基址，\
             那里必须是入口桩（`#[entry] fn _start() {{ ... }}`）"
        );
        return ExitCode::FAILURE;
    }

    // 所有语义检查都过了，这时才打**警告**（`W-`）：
    // - 有错时不掺警告，避免噪声；
    // - JSON 模式下一次编译仍只产出一个对象（LSP 的解析依赖这条约定）。
    // 警告不影响退出码。
    if !hir.warnings.is_empty() {
        let _ = report_map(&sources, diag_json, &hir.warnings);
    }

    if emit_mir {
        // 第 397 轮：`-o` 对 `--emit-mir`/`--emit-ir` 此前被**静默忽略**（只打 stdout：`-o out.mir` 不写文件、
        // 连 `-o sub/missing/out` 也 exit 0 无报错）——与 `--emit-asm -o` 不一致，也违背 usage `[-o 输出]` 的暗示。
        // 现在：无 `-o` 仍打 stdout（既有行为）；有 `-o` 写入该文件并打印路径（与 `--emit-asm` 同口径）。
        let text = print_program(&lowered.mir, &hir.types);
        match &output {
            Some(o) => match std::fs::write(o, text) {
                Ok(()) => {
                    println!("{o}");
                    return ExitCode::SUCCESS;
                }
                Err(e) => {
                    eprintln!("错误：写不了 `{o}`：{e}");
                    return ExitCode::FAILURE;
                }
            },
            None => {
                print!("{text}");
                return ExitCode::SUCCESS;
            }
        }
    }

    // `--check`：只做诊断，不产任何产物（LSP / CI 用）。
    // 停在借用检查之后、代码生成之前——语义层的错都报完了，后端不必跑。
    if check_only {
        return ExitCode::SUCCESS;
    }

    // ---- 后端 ----
    let triple = chosen;
    // `-g`：每个源文件一个 `DIFile`；函数用 `Span.file` 选自己的文件。
    let dbg_files: Vec<l_codegen_llvm::DebugFile> = sources
        .files
        .iter()
        .map(|f| {
            let p = std::path::Path::new(&f.path);
            l_codegen_llvm::DebugFile {
                filename: p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("input.man")
                    .to_string(),
                directory: p
                    .parent()
                    .map(|d| d.display().to_string())
                    .filter(|d| !d.is_empty())
                    .unwrap_or_else(|| ".".to_string()),
            }
        })
        .collect();
    let fn_files: Vec<u32> = lowered.mir.fns.iter().map(|f| f.span.file).collect();
    let fn_lines: Vec<u32> = lowered
        .mir
        .fns
        .iter()
        .map(|f| sources.line_of(f.span))
        .collect();
    // GL-11e（ISS-20270101-06）：全局/静态变量声明位置（与 `mir.globals` 同序）→ 全局 DIE 的
    // `DW_AT_decl_line`/`file`（`MirGlobal.span` 由 `HirStatic.span` 降级而来）。
    let global_files: Vec<u32> = lowered.mir.globals.iter().map(|g| g.span.file).collect();
    let global_lines: Vec<u32> = lowered
        .mir
        .globals
        .iter()
        .map(|g| sources.line_of(g.span))
        .collect();
    // 语句级行号：`stmt_lines[fn][block][stmt]`，与 MIR 一一对应。
    // 转行号必须有源码，所以在这里算好再交给 codegen（它不碰源码）。
    // 语句级行表只在 `-g` 时需要；非调试构建别为它做 O(语句数) 的行号换算。
    let stmt_lines: Vec<Vec<Vec<u32>>> = if debug_info {
        lowered
            .mir
            .fns
            .iter()
            .map(|f| {
                f.blocks
                    .iter()
                    .enumerate()
                    .map(|(bi, block)| {
                        (0..block.stmts.len())
                            .map(|si| {
                                f.span_at(bi, si)
                                    .map(|span| sources.line_of(span))
                                    .unwrap_or(0)
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect()
    } else {
        Vec::new()
    };
    let ir = emit_module_opts_debug(
        &lowered.mir,
        &hir.types,
        &triple,
        DATALAYOUT,
        CodegenOptions {
            loop_vec_width,
            loop_vec_width_auto,
            param_attrs,
            hosted_default_panic,
        },
        if debug_info {
            Some(l_codegen_llvm::DebugSource {
                files: &dbg_files,
                fn_files: &fn_files,
                fn_lines: &fn_lines,
                stmt_lines: &stmt_lines,
                global_files: &global_files,
                global_lines: &global_lines,
            })
        } else {
            None
        },
    );

    if emit_ir {
        // 第 397 轮：同 `--emit-mir`——`-o` 旧被静默忽略；现在写文件并打印路径，无 `-o` 仍打 stdout。
        match &output {
            Some(o) => match std::fs::write(o, &ir) {
                Ok(()) => {
                    println!("{o}");
                    return ExitCode::SUCCESS;
                }
                Err(e) => {
                    eprintln!("错误：写不了 `{o}`：{e}");
                    return ExitCode::FAILURE;
                }
            },
            None => {
                print!("{ir}");
                return ExitCode::SUCCESS;
            }
        }
    }

    // `--boot-image` / x86_64 的 `--freestanding`：一条命令出可启动镜像（M4/M5）。
    // 内部就是 M3 手工验过的流水线（见 `image.rs`），不是第二套实现。
    if bootable {
        let out = match &output {
            Some(o) => std::path::PathBuf::from(o),
            // 默认落在源码旁边：`kernel.man` → `kernel.elf`。
            // 掉进临时目录的产物等于没有产物。
            None => std::path::Path::new(&path).with_extension("elf"),
        };
        return match image::build(&ir, &triple, &opt, &out) {
            Ok(built) => {
                println!("启动镜像：{}", built.path.display());
                println!(
                    "  内核基址：{:#x}（来自内嵌 loader.ld）  blob {} 字节",
                    built.base, built.blob
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("错误：{e}");
                ExitCode::FAILURE
            }
        };
    }

    // 写 IR 到临时文件，用 clang 编译
    // 第 406 轮：**陈旧 `lanc-<pid>` 临时构建目录清扫**——无 `-o` 且不 `--run` 的普通编译 / `--emit-asm` 无 `-o`
    // 会在 `%TEMP%\lanc-<pid>` 留下 `a.out` / `a.out.s`（`--emit-asm` 会打印路径）；进程退出后无人回收 → 逐次累积。
    // 这里在**建自己的目录前**清「PID 已死且目录 mtime 早于 15 分钟」的 `lanc-<pid>`：最近 15 分钟内的保留
    // （`--emit-asm` 刚打印的路径仍可用，与 checks 侧既有「>15min 后可能被清」语义一致）；活进程/自己不动。
    sweep_stale_lanc_dirs(std::process::id());
    let dir = std::env::temp_dir().join(format!("lanc-{}", std::process::id()));
    if std::fs::create_dir_all(&dir).is_err() {
        eprintln!("错误：建不了临时目录");
        return ExitCode::FAILURE;
    }
    // 第 300 轮：`%TEMP%\lanc-<pid>` 里只有 IR/中间目标/默认产物；构建结束（或 `--run` 运行完）后
    // 已无用，离开函数时回收（含错误/提前 return）。旧行为从不删除 → 实测累积 8,267 个目录。
    // 无 `-o` 且不 `--run` 时默认产物本来就在该目录（a.out / `--emit-asm` 的 a.out.s），保留旧行为不删。
    let _temp_dir = TempDirGuard {
        dir: dir.clone(),
        remove: output.is_some() || run,
    };
    let ll = dir.join("out.ll");
    if let Err(e) = std::fs::write(&ll, &ir) {
        eprintln!("错误：写不了 IR：{e}");
        return ExitCode::FAILURE;
    }

    let exe = match &output {
        Some(o) => o.clone(),
        None => dir.join("a.out").to_string_lossy().to_string(),
    };

    let mut cmd = std::process::Command::new(find_tool("clang"));
    // D53：宿主链接也要走私有 LLVM 的 linker。平台不同：
    // - Windows/MSVC：lld-link（MSVC 风格参数），否则 clang 找不到 link.exe；
    // - Linux/ELF：ld.lld（GNU 风格参数）。
    // 把 Windows 的 lld-link 传给 Linux 的 clang 会解析成 "could not open 'now'"
    // 这类垃圾错误（GNU 参数被当成文件名），所以必须按平台选。
    let linker = if cfg!(windows) {
        find_tool("lld-link")
    } else {
        find_tool("ld.lld")
    };
    if linker.is_absolute() {
        cmd.arg(format!("--ld-path={}", linker.display()));
    }
    // D53：full 包内置 MSVC/UCRT/Windows SDK 库目录 → 显式 `-L`。
    // 干净机器没有 VS 时，clang 自己找不到这些 libpath，只能靠包里的。
    for libdir in bundled_msvc_lib_dirs() {
        cmd.arg("-L").arg(libdir);
    }
    cmd.arg(&ll).arg("-o").arg(&exe).arg(&opt);
    // Linux full（B4-R6）：宿主 ELF 链接时 `f64 % f64` 等 LLVM `frem` 会降级为 libm 的 `fmod`（x86 无 frem 指令）；
    // clang 默认**不**链 libm → 运行期 `%` 的宿主程序在 Linux 上链接失败（const_eval_float_cast 实测；Windows msvcrt
    // 自带 fmod 所以没暴露）。非 Windows 显式 `-lm`；Windows 不加（避免找 libm）。
    if !cfg!(windows) {
        cmd.arg("-lm");
    }
    // GL-11h R11：显式 C 库链接。`#[link]` 只允许 host 路径；属性本身不接受路径
    // （避免把任意参数注入链接器）。库搜索目录由链接器标准目录与 `LIBRARY_PATH` 提供；
    // Windows 的 clang/lld-link 不会自动把 `LIBRARY_PATH` 转成 `/libpath:`，所以这里
    // 在存在显式库时自行把 `LIBRARY_PATH` 的每项转成 `-L`（跨平台同一口径）。
    if !link_libs.is_empty() {
        if let Some(paths) = std::env::var_os("LIBRARY_PATH") {
            for dir in std::env::split_paths(&paths) {
                cmd.arg("-L").arg(dir);
            }
        }
    }
    for lib in &link_libs {
        cmd.arg(format!("-l{lib}"));
    }
    // GAP-25/GAP-12（第 160 轮）：**可复现构建**。
    // Windows PE 的 COFF TimeDateStamp 默认写构建时间：实测同一源码相隔 1 秒构建两次，
    // 111104 字节里**只有 1 个字节**不同（偏移 0x80 的时间戳），其余逐字节相同。
    // `/Brepro` 让 lld-link 用内容哈希派生时间戳 → 两次构建 SHA256 完全一致。
    // （Linux 宿主链接走 ld.lld；本轮未在 Linux 实测，暂不改动，登记为 GAP-25 后续。）
    if cfg!(windows) {
        cmd.arg("-Wl,/Brepro");
    }
    if debug_info {
        // 没有它，clang 不会把 IR 里的 `!dbg` 落成 `.debug_line` / `.debug_info`
        cmd.arg("-g");
        if cfg!(windows) {
            // GAP-25：Windows 上 clang -g 默认让 lld-link 生成 PDB，并把随机 GUID/时间戳
            // 写进 PE（调试目录 + RSDS + COFF TimeDateStamp），同输入两次构建仍有几十字节
            // 不同。`/debug:none` 先关掉 CodeView/PDB，紧接着 `/debug:dwarf` 保留 clang -g
            // 产生的 DWARF 段（DAP 只用 DWARF）；顺序敏感。这样 -g 宿主 exe 也可复现。
            cmd.arg("-Wl,/debug:none");
            cmd.arg("-Wl,/debug:dwarf");
        }
    }

    // `--emit-asm`：出汇编而不是可执行文件。
    //
    // 存在的理由：产出的 exe 没有符号表，`llvm-nm`/`llvm-objdump` 定位不到 `main`，
    // 没法逐条比机器码（性能调查时卡过）。有 .s 就能直接看循环体。
    if emit_asm {
        let asm_path = if exe.ends_with(".s") {
            exe.clone()
        } else {
            format!("{exe}.s")
        };
        let out = std::process::Command::new(find_tool("clang"))
            .arg("-target")
            .arg(&triple)
            .arg(&opt)
            .arg("-S")
            .arg(&ll)
            .arg("-o")
            .arg(&asm_path)
            .output();
        match out {
            Ok(o) if o.status.success() => {
                println!("{asm_path}");
                return ExitCode::SUCCESS;
            }
            Ok(o) => {
                eprintln!("clang -S 失败：\n{}", String::from_utf8_lossy(&o.stderr));
                return ExitCode::FAILURE;
            }
            Err(e) => {
                eprintln!("错误：跑不了 clang：{e}");
                return ExitCode::FAILURE;
            }
        }
    }

    if freestanding {
        // 不链接 libc / CRT：L4 的硬指标。
        //
        // **两步走**：clang 只负责 IR → 目标文件；链接直接调 `ld.lld`。
        // 原因：`clang -target x86_64-unknown-none` 在 Windows 上会走 GCC 驱动，
        // 试图 exec `gcc`（不存在）→ "program not executable"。
        let obj = dir.join("out.o");
        let mut clang = std::process::Command::new(find_tool("clang"));
        clang.arg("-target").arg(&triple).arg(&opt);
        // 裸机 x86：SSE 未启用（CR4.OSFXSR=0），XMM 指令会 #UD。
        // 不关掉的话 clang 会用 movsd 做小 memcpy，一执行就崩。
        // **只对 x86 加**：aarch64/riscv64 不认 `-mno-sse*`，加了会直接拒绝编译
        // （L7d 交叉 smoke 第一次跑就踩到）。
        if is_x86_triple(&triple) {
            clang.args(freestanding_x86_cflags(&triple));
        }
        let compiled = clang.arg("-c").arg(&ll).arg("-o").arg(&obj).output();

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
        if let Err(e) = std::fs::write(&script, linker_script(image_base)) {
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

    // 第 384 轮：`--run -o <相对文件名>`（如 `-o o7.exe`）旧在 Windows 上 `Command::new("o7.exe")` 不搜 cwd →
    // 「错误：跑不了产物：program not found」（明明已编出 o7.exe）；`-o` 相对路径统一转绝对再执行
    // （无 `-o`/绝对路径行为不变）。
    let run_path = {
        let p = std::path::Path::new(&exe);
        if p.is_absolute() {
            exe.clone()
        } else {
            std::env::current_dir()
                .map(|d| d.join(p).to_string_lossy().to_string())
                .unwrap_or_else(|_| exe.clone())
        }
    };
    match std::process::Command::new(&run_path).status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(0) as u8),
        Err(e) => {
            eprintln!("错误：跑不了产物：{e}");
            ExitCode::FAILURE
        }
    }
}

/// 第 300 轮：`%TEMP%\lanc-<pid>` 临时构建目录守卫——函数返回（含 `?`/提前 `return`/`--run` 结束）时
/// 按 `remove` 回收；`remove=false` 用于「无 `-o` 且不 `--run`」：默认产物就在该目录，保留旧行为。
struct TempDirGuard {
    dir: std::path::PathBuf,
    remove: bool,
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        if self.remove {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
}

/// 是否有任何函数走到失败路径（`Statement::Panic`）。
/// 读源文件同目录下所有 `*.mans`，返回它们的 items。
///
/// 解析失败就报错并返回 None——**不能静默忽略**（那会让用户以为库生效了）。
/// `.mans` 库的真实索引（P0-22 / D34）。
///
/// 库名 = 文件名（`uart.mans` → `uart`）；导出 = 该文件顶层的 `fn` 与 `const`。
/// `use uart::init` 靠它校验。注意：`.mans` 的 items 仍会被拼进同一个程序，
/// 所以调用解析成**本地函数**（符号 `l.init`），链接自然能找到——
/// 这里只补"`use` 的合法性"这一环，不引入单独的编译单元。
#[derive(Default)]
struct MansLibraries {
    fns: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    consts: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
}

impl MansLibraries {
    fn add(&mut self, lib: &str, items: &[l_frontend::ast::Item]) {
        let fns = self.fns.entry(lib.to_string()).or_default();
        let consts = self.consts.entry(lib.to_string()).or_default();
        for item in items {
            match item {
                l_frontend::ast::Item::Fn(f) => {
                    fns.insert(f.name.clone());
                }
                l_frontend::ast::Item::Const(c) => {
                    consts.insert(c.name.clone());
                }
                _ => {}
            }
        }
    }
}

impl l_hir::LibraryIndex for MansLibraries {
    fn has_fn(&self, lib: &str, name: &str) -> bool {
        self.fns.get(lib).is_some_and(|s| s.contains(name))
    }
    fn has_const(&self, lib: &str, name: &str) -> bool {
        self.consts.get(lib).is_some_and(|s| s.contains(name))
    }
    fn libs(&self) -> Vec<String> {
        self.fns.keys().cloned().collect()
    }
}

/// GL-04e：一次库加载的结果（入口包 + 依赖包的 `.mans` 项、库索引、包上下文）。
struct LoadedLibraries {
    items: Vec<l_frontend::ast::Item>,
    index: MansLibraries,
    packages: PackageCtx,
}

/// 读入口文件同目录 + 依赖包库目录的 `*.mans`。
///
/// GL-04e（包可见性）：入口 `.man` 在某个 `mans.toml` 包内时（从入口目录向上找，规则同 `lanc build`），
/// 递归加载 `[dependencies]` path 依赖包的 `.mans` 库，并按 `Span.file` 记录每个文件属哪个包：
/// - 入口包（pkg 0）：入口 `.man` + 入口文件同目录的 `*.mans`（既有规则；`lanc build` 布局即 `src/`）；
/// - 依赖包（1..）：`<dep>/src/*.mans`（若 `src` 目录存在）否则 `<dep>/*.mans`（07 §3.4.1 包根布局），
///   按依赖名（`pkg::resolve_package_dirs` 已排序）/文件名排序；非递归。
///
/// 无 `mans.toml` → 只扫入口同目录 `.mans`（旧行为；`PackageCtx` 为空 = 不启用跨包检查）。
/// manifest / 依赖树无效（`E-PKG-*`）→ `Err`，编译入口打印错误并失败（不静默忽略包边界）。
/// 解析失败就报错（`diags`）——不能静默忽略；返回的库项在 `lib_item_count` 之前（`lib_spans` 覆盖）。
fn load_libraries(
    main_path: &str,
    diags: &mut Vec<l_frontend::Diagnostic>,
    sources: &mut SourceMap,
) -> Result<Option<LoadedLibraries>, String> {
    let dir = std::path::Path::new(main_path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));

    // GL-04e：入口所在包（向上找 mans.toml）。用规范化绝对路径做祖先搜索；扫描/报错路径仍用原 `dir`。
    let entry_abs =
        std::fs::canonicalize(main_path).unwrap_or_else(|_| std::path::PathBuf::from(main_path));
    let entry_parent = entry_abs
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."));
    let root_pkg = crate::build::find_package_root(entry_parent);
    let mut packages = PackageCtx::default();
    // (库目录, 包下标)：入口包目录在前，依赖包按名排序在后。
    let mut lib_dirs: Vec<(std::path::PathBuf, u32)> = Vec::new();
    if let Some(root) = &root_pkg {
        let manifest = crate::pkg::load_manifest(root).map_err(|e| e.to_string())?;
        packages.pkg_names.push(manifest.name); // 0 = 入口包
        lib_dirs.push((dir.to_path_buf(), 0));
        let deps = crate::pkg::resolve_package_dirs(root).map_err(|e| e.to_string())?;
        for (name, dep_dir) in deps {
            let id = packages.pkg_names.len() as u32;
            packages.pkg_names.push(name);
            // 依赖包库目录：有 `src/` 用 `src/`（`lanc build` 布局），否则包根（07 §3.4.1 布局）。
            let dep_lib_dir = if dep_dir.join("src").is_dir() {
                dep_dir.join("src")
            } else {
                dep_dir
            };
            lib_dirs.push((dep_lib_dir, id));
        }
    } else {
        lib_dirs.push((dir.to_path_buf(), 0));
    }

    let mut files: Vec<(std::path::PathBuf, u32)> = Vec::new();
    for (lib_dir, pkg) in &lib_dirs {
        let mut here: Vec<std::path::PathBuf> = match std::fs::read_dir(lib_dir) {
            Ok(rd) => rd
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "mans"))
                .collect(),
            Err(_) => Vec::new(),
        };
        here.sort();
        for f in here {
            files.push((f, *pkg));
        }
    }
    if files.is_empty() {
        return Ok(None);
    }
    // 有 `mans.toml` 才启用包检查；入口文件 id=0 属入口包。
    if root_pkg.is_some() {
        packages.file_pkg.insert(0, 0);
    }

    let mut items = Vec::new();
    let mut index = MansLibraries::default();
    for (file, pkg) in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let id = sources.files.len() as u32;
        sources.add(&file, text.clone());
        if root_pkg.is_some() {
            let prev = packages.file_pkg.insert(id, pkg);
            debug_assert!(prev.is_none(), "源文件 id 必须唯一");
        }
        let parsed = l_frontend::parse_with_file(&text, id);
        diags.extend(parsed.diags);
        // 库名取文件主名：`uart.mans` → 库 `uart`
        if let Some(stem) = file.file_stem().and_then(|s| s.to_str()) {
            index.add(stem, &parsed.program.items);
        }
        items.extend(parsed.program.items);
    }
    Ok(Some(LoadedLibraries {
        items,
        index,
        packages,
    }))
}

fn needs_panic_handler(mir: &l_mir::Mir) -> bool {
    mir.fns.iter().any(|f| {
        f.blocks
            .iter()
            .any(|b| b.stmts.iter().any(|s| matches!(s, l_mir::Statement::Panic)))
    })
}

/// 一个源文件 + 它在 `Span.file` 里的 id。
struct SourceFile {
    path: String,
    text: String,
}

/// 多文件源表：主文件 id=0，`.mans` 库从 1 起。
struct SourceMap {
    files: Vec<SourceFile>,
    /// 每个文件的行首字节偏移（`line_starts[i]` 与 `files[i]` 对应）。
    /// 行号查询用二分，避免 `line_of` 每次都从头数换行（大文件是 O(n²)）。
    line_starts: Vec<Vec<usize>>,
}

fn compute_line_starts(text: &str) -> Vec<usize> {
    let mut starts = Vec::with_capacity(text.len() / 32);
    starts.push(0);
    for (i, b) in text.bytes().enumerate() {
        if b == b'\n' {
            starts.push(i + 1);
        }
    }
    starts
}

impl SourceMap {
    fn new(path: String, text: String) -> Self {
        let starts = compute_line_starts(&text);
        Self {
            files: vec![SourceFile { path, text }],
            line_starts: vec![starts],
        }
    }

    fn single(text: &str) -> Self {
        Self::new("<source>".to_string(), text.to_string())
    }

    fn add(&mut self, path: &std::path::Path, text: String) -> u32 {
        let id = self.files.len() as u32;
        let starts = compute_line_starts(&text);
        self.files.push(SourceFile {
            path: path.display().to_string(),
            text,
        });
        self.line_starts.push(starts);
        id
    }

    fn get(&self, id: u32) -> &SourceFile {
        self.files.get(id as usize).unwrap_or(&self.files[0])
    }

    /// 字节偏移 → **1 基**行号（DWARF 的行号是 1 基，0 表示"没有行信息"）。
    fn line_of(&self, span: l_frontend::Span) -> u32 {
        let starts = match self.line_starts.get(span.file as usize) {
            Some(s) => s,
            None => return line_of(&self.get(span.file).text, span.start),
        };
        // starts 是行首偏移；`starts[i] <= offset` 的行数 - 1 = 换行数。
        // 偏移落在多字节字符中间不影响行号（行只按 \n 切）。
        starts.partition_point(|&s| s <= span.start) as u32
    }

    fn line_col(&self, span: l_frontend::Span) -> (usize, usize) {
        line_col_utf16(&self.get(span.file).text, span.start)
    }
}

/// 字节偏移 → **1 基**行号（DWARF 的行号是 1 基，0 表示"没有行信息"）。
fn line_of(src: &str, offset: usize) -> u32 {
    let mut end = offset.min(src.len());
    // 偏移可能落在多字节字符中间（库文件偏移 + 中文源码）——回退到字符边界
    while end > 0 && !src.is_char_boundary(end) {
        end -= 1;
    }
    (src[..end].bytes().filter(|b| *b == b'\n').count() as u32) + 1
}

/// 字节偏移 → (0 基行, UTF-16 列)。LSP 的 `character` 是 UTF-16 码元。
///
/// 反向换算（列 → 字节）在 `lsp.rs::position_to_byte`；两边都按 UTF-16 算，
/// 所以中文/emoji 的列号不会错位。
fn byte_to_position(src: &str, offset: usize) -> (usize, usize) {
    let mut line = 0usize;
    let mut character = 0usize;
    let mut bytes = 0usize;
    for ch in src.chars() {
        if bytes >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            character = 0;
        } else if ch != '\r' {
            character += ch.len_utf16();
        }
        bytes += ch.len_utf8();
    }
    (line, character)
}
/// 在 PATH 里找可执行文件（Windows 要补 `.exe`）。
///
/// 直接写 `ld.lld` 在有些环境里找不到：`Command` 的查找规则和 shell 不完全一样。
/// 检索目录按 **D53** 的顺序：`MAN_LLVM` → `MAN_HOME/lib/man/llvm/bin` → `PATH`。
pub(crate) fn find_tool(name: &str) -> std::path::PathBuf {
    let dirs = tool_search_dirs(
        std::env::var_os("MAN_LLVM").map(std::path::PathBuf::from),
        Some(crate::cli::man_home()),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf())),
    );
    let names = tool_names(name);
    for dir in &dirs {
        for cand in &names {
            let full = dir.join(cand);
            if full.is_file() {
                return full;
            }
        }
    }
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            for cand in &names {
                let full = dir.join(cand);
                if full.is_file() {
                    return full;
                }
            }
        }
    }
    std::path::PathBuf::from(name)
}

/// D53：full 包内置的 **MSVC/UCRT/Windows SDK 库目录**（链接用户程序用）。
///
/// 布局：`<包>/lib/man/msvc/lib/x64/{msvc,ucrt,um,clang}`，按 D53 的查找顺序：
/// `MAN_HOME` → 可执行文件旁边的 `../lib/man/msvc` → `MAN_LLVM` 的同级 `msvc`。
/// 只在 Windows 宿主上有意义；其它平台返回空。
pub(crate) fn bundled_msvc_lib_dirs() -> Vec<std::path::PathBuf> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let mut roots: Vec<std::path::PathBuf> = Vec::new();
    if let Some(home) = std::env::var_os("MAN_HOME") {
        roots.push(std::path::PathBuf::from(home).join("lib/man/msvc/lib/x64"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin) = exe.parent() {
            roots.push(bin.join("../lib/man/msvc/lib/x64"));
        }
    }
    if let Some(llvm) = std::env::var_os("MAN_LLVM") {
        // MAN_LLVM 是 .../lib/man/llvm（或它的 bin）；msvc 与 llvm 同级。
        let p = std::path::PathBuf::from(llvm);
        let man_dir = if p.file_name().and_then(|n| n.to_str()) == Some("bin") {
            p.parent().and_then(|d| d.parent()).map(|d| d.to_path_buf())
        } else {
            p.parent().map(|d| d.to_path_buf())
        };
        if let Some(d) = man_dir {
            roots.push(d.join("msvc/lib/x64"));
        }
    }
    let mut out = Vec::new();
    for root in roots {
        for sub in ["msvc", "ucrt", "um", "clang"] {
            let dir = root.join(sub);
            if dir.is_dir() && !out.contains(&dir) {
                out.push(dir);
            }
        }
    }
    out
}

/// D53 的私有 LLVM 目录（`MAN_LLVM` 显式指定 → `MAN_HOME/lib/man/llvm` →
/// **可执行文件旁边的 `../lib/man/llvm`**，给"解压即用"的便携包用）。
///
/// 返回的目录里应当有 `bin/`；顺序即上；没有的项直接跳过（`None`）。
fn tool_search_dirs(
    man_llvm: Option<std::path::PathBuf>,
    man_home_dir: Option<std::path::PathBuf>,
    exe_dir: Option<std::path::PathBuf>,
) -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    if let Some(root) = man_llvm {
        dirs.push(root.join("bin"));
    }
    if let Some(home) = man_home_dir {
        dirs.push(home.join("lib").join("man").join("llvm").join("bin"));
    }
    if let Some(exe) = exe_dir {
        // portable layout: <pkg>/bin/lanc[.exe] + <pkg>/lib/man/llvm/bin/*
        if let Some(pkg) = exe.parent() {
            dirs.push(pkg.join("lib").join("man").join("llvm").join("bin"));
        }
    }
    dirs
}

/// 同一工具在不同平台的候选文件名（Windows 补 `.exe`）。
fn tool_names(name: &str) -> Vec<String> {
    let mut names = vec![name.to_string()];
    if cfg!(windows) {
        names.push(format!("{name}.exe"));
    }
    names
}

/// 打印诊断；有错误返回 true。
///
/// `json` 为真时输出**机器可读**的结构化诊断（LSP 的地基）：
/// 行列都是 **0 基**，列按 **UTF-16 码元**计数——和 LSP 的 `Position` 一致，
/// 编辑器拿到就能直接用，不用再做一次换算。
fn report(src: &str, json: bool, diags: &[l_frontend::Diagnostic]) -> bool {
    let map = SourceMap::single(src);
    report_map(&map, json, diags)
}

/// 多文件版诊断：位置按 `Span.file` 查对应源文件。
fn report_map(map: &SourceMap, json: bool, diags: &[l_frontend::Diagnostic]) -> bool {
    let mut has_error = false;
    if json {
        // 空集合不输出：一次编译只有**出错的那一级**会打，机器侧拿到的就是单个对象。
        // （多级都非空时会出现多个对象——聚合留给 LSP 服务层，见 docs/l6/tooling-design.md）
        if !diags.is_empty() {
            let mut items = Vec::new();
            for d in diags {
                let file = map.get(d.span.file);
                let (sl, sc) = map.line_col(d.span);
                let (el, ec) = map.line_col(l_frontend::Span {
                    file: d.span.file,
                    start: d.span.end,
                    end: d.span.end,
                });
                items.push(format!(
                    "{{\"file\":{},\"severity\":\"{}\",\"code\":\"{}\",\"message\":{},\"help\":{},\
                     \"start\":{{\"line\":{sl},\"character\":{sc}}},\
                     \"end\":{{\"line\":{el},\"character\":{ec}}},\
                     \"startByte\":{},\"endByte\":{}}}",
                    json_str(&file.path),
                    match d.severity {
                        l_frontend::Severity::Error => "error",
                        l_frontend::Severity::Warning => "warning",
                    },
                    d.code,
                    json_str(&d.message),
                    d.help
                        .as_deref()
                        .map(json_str)
                        .unwrap_or_else(|| "null".into()),
                    d.span.start,
                    d.span.end
                ));
            }
            println!("{{\"diagnostics\":[{}]}}", items.join(","));
        }
    } else {
        for d in diags {
            if d.span.file == 0 {
                eprintln!("{d}");
            } else {
                let f = map.get(d.span.file);
                let (line, col) = map.line_col(d.span);
                eprintln!("{}:{}:{}: {d}", f.path, line + 1, col + 1);
            }
        }
    }
    for d in diags {
        if d.is_error() {
            has_error = true;
        }
    }
    has_error
}

/// 字节偏移 → (0 基行号, 0 基 UTF-16 列)。
fn line_col_utf16(src: &str, offset: usize) -> (usize, usize) {
    let mut off = offset.min(src.len());
    // 落在 UTF-8 字符中间时回退到边界，避免切片 panic
    while off > 0 && !src.is_char_boundary(off) {
        off -= 1;
    }
    let mut line = 0usize;
    let mut line_start = 0usize;
    for (i, b) in src.bytes().enumerate() {
        if i >= off {
            break;
        }
        if b == b'\n' {
            line += 1;
            line_start = i + 1;
        }
    }
    let col: usize = src[line_start..off].chars().map(|c| c.len_utf16()).sum();
    (line, col)
}

/// 最小 JSON 字符串转义（只处理 JSON 要求的那些）。
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 第 406 轮：清扫「死 PID 且 mtime 早于 15 分钟」的 `lanc-<pid>` 临时构建目录（保留最近产物；见调用处注释）。
/// 第 425 轮：**跨命令统一清扫** `%TEMP%` 里已知的 lanc 残留模式（只删**已死 PID** 的；`lanc-<pid>` 另要求
/// 目录内最新文件 >15min）。所有真实子命令在 `run_main` 里都会调用一次；各命令原有的同类清扫保留（幂等，
/// 且它们在「本命令自己」的路径上可能更早执行）。
///
/// 覆盖：`lanc-<pid>`（>15min）、`lanc-dap-<pid>`、`man-dap-<...>-<pid>`/`man-dap-<pid>`、
/// `man_lsp-<pid>`、`man-test-<pid>`、`lanc-boot-image-<pid>`、`lanc-doctor-smoke-<pid>`、
/// `lanc-dap-<pid>.{stdout,stderr}.log`（第 423 轮输出捕获日志）。
fn sweep_stale_temp_dirs(my_pid: u32) {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    let cutoff = std::time::SystemTime::now() - std::time::Duration::from_secs(15 * 60);
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let path = ent.path();
        // 文件：423 轮的 DAP 输出捕获日志（只删已死 PID 的）。
        if let Some(rest) = name.strip_prefix("lanc-dap-") {
            if let Some(pid_text) = rest
                .strip_suffix(".stdout.log")
                .or_else(|| rest.strip_suffix(".stderr.log"))
            {
                if let Ok(pid) = pid_text.parse::<u32>() {
                    if pid != my_pid && !crate::lsp::pid_alive(pid) {
                        let _ = std::fs::remove_file(&path);
                    }
                }
                continue;
            }
        }
        // 目录模式 → (是否要求 >15min 陈旧, pid)。
        // 注意顺序：`lanc-dap-*`/`lanc-boot-image-*`/`lanc-doctor-smoke-*` 必须先于泛化的 `lanc-<pid>` 判断
        // （否则会被当成 `lanc-` 前缀、`dap-123` 解析不出 pid 而漏掉）。
        let (require_old, pid_text): (bool, String) =
            if let Some(rest) = name.strip_prefix("lanc-dap-") {
                (false, rest.to_string())
            } else if let Some(rest) = name.strip_prefix("lanc-boot-image-") {
                (false, rest.to_string())
            } else if let Some(rest) = name.strip_prefix("lanc-doctor-smoke-") {
                (false, rest.to_string())
            } else if let Some(rest) = name.strip_prefix("lanc-") {
                (true, rest.to_string())
            } else if let Some(rest) = name.strip_prefix("man-dap-") {
                // `man-dap-<tag>-<pid>`（测试 TempDir）或 `man-dap-<pid>`
                match rest.rsplit_once('-') {
                    Some((_, tail)) if !tail.is_empty() => (false, tail.to_string()),
                    _ => (false, rest.to_string()),
                }
            } else if let Some(rest) = name.strip_prefix("man_lsp-") {
                (false, rest.to_string())
            } else if let Some(rest) = name.strip_prefix("man-test-") {
                (false, rest.to_string())
            } else {
                continue;
            };
        let Ok(pid) = pid_text.parse::<u32>() else {
            continue;
        };
        if pid == my_pid || crate::lsp::pid_alive(pid) {
            continue;
        }
        if !path.is_dir() {
            continue;
        }
        if require_old
            && !newest_mtime_in_dir(&path)
                .map(|m| m < cutoff)
                .unwrap_or(false)
        {
            continue;
        }
        let _ = std::fs::remove_dir_all(&path);
    }
}

fn sweep_stale_lanc_dirs(my_pid: u32) {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    let cutoff = std::time::SystemTime::now() - std::time::Duration::from_secs(15 * 60);
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix("lanc-") else {
            continue;
        };
        let Ok(pid) = rest.parse::<u32>() else {
            continue;
        };
        if pid == my_pid || crate::lsp::pid_alive(pid) {
            continue;
        }
        if !ent.path().is_dir() {
            continue;
        }
        // 用**目录内最新文件 mtime** 判陈旧（Windows 上写文件不更新目录 mtime；与 checks 侧 `sweep_stale` 同口径）。
        if newest_mtime_in_dir(&ent.path())
            .map(|m| m < cutoff)
            .unwrap_or(false)
        {
            let _ = std::fs::remove_dir_all(ent.path());
        }
    }
}

/// 目录树内**最新文件**的 mtime（无文件则退回目录自身 mtime）。
fn newest_mtime_in_dir(dir: &std::path::Path) -> Option<std::time::SystemTime> {
    let mut newest: Option<std::time::SystemTime> = None;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for ent in rd.flatten() {
            let Ok(ft) = ent.file_type() else {
                continue;
            };
            if ft.is_dir() {
                stack.push(ent.path());
                continue;
            }
            let Ok(md) = ent.metadata() else {
                continue;
            };
            if let Ok(m) = md.modified() {
                newest = Some(match newest {
                    Some(n) => n.max(m),
                    None => m,
                });
            }
        }
    }
    newest.or_else(|| std::fs::metadata(dir).ok().and_then(|m| m.modified().ok()))
}

/// 2027-01-03 GL-11c R12：trait 默认方法——非泛型 trait 在此预 mono 展开；
/// 泛型 trait 的默认方法由 mono 实例化时注入（见 `mono::Mono::injected_trait_defaults`）。
fn expand_default_trait_methods(program: &mut l_frontend::ast::Program) {
    let mut defaults: std::collections::HashMap<String, Vec<l_frontend::ast::MethodSig>> =
        std::collections::HashMap::new();
    for item in &program.items {
        if let l_frontend::ast::Item::Trait(t) = item {
            if t.type_params.is_empty() {
                let ms: Vec<_> = t
                    .methods
                    .iter()
                    .filter(|m| m.body.is_some())
                    .cloned()
                    .collect();
                if !ms.is_empty() {
                    defaults.insert(t.name.clone(), ms);
                }
            }
        }
    }
    if defaults.is_empty() {
        return;
    }
    for item in &mut program.items {
        let l_frontend::ast::Item::Impl(imp) = item else {
            continue;
        };
        let Some(tn) = imp.trait_name.clone() else {
            continue;
        };
        let Some(defs) = defaults.get(&tn).cloned() else {
            continue;
        };
        for def in defs {
            if imp.methods.iter().any(|m| m.name == def.name) {
                continue;
            }
            let Some(body) = def.body.clone() else {
                continue;
            };
            imp.methods.push(l_frontend::ast::FnDecl {
                attrs: Vec::new(),
                type_params: def.type_params.clone(),
                is_const: false,
                is_unsafe: def.is_unsafe,
                abi: None,
                name: def.name.clone(),
                receiver: def.receiver,
                params: def.params.clone(),
                ret: def.ret.clone(),
                body,
                is_decl: false,
                span: def.span,
            });
        }
    }
}

/// 2027-01-03 GL-11c R12：内置 `#[derive(Clone)]` 预 pass（v1 仅 Clone）。
///
/// 在 mono 前把带 `#[derive(Clone)]` 的 struct/enum 展开为
/// `impl<T: Clone> Clone for Name<T> { fn clone(&self) Name<T> { ... } }`，
/// 并移除该项 attrs 中的 `Clone` derive 参数（其他 derive 参数保留 → 既有 `E-ATTR-UNSUPPORTED`）。
/// 返回是否展开了至少一个 Clone derive。
fn expand_derive_clone(program: &mut l_frontend::ast::Program) -> bool {
    use l_frontend::ast::{Expr, Item, MatchArm, MatchPat};
    let mut generated = Vec::new();
    let mut expanded = false;
    for item in &mut program.items {
        match item {
            Item::Struct(s) => {
                if !strip_derive_clone(&mut s.attrs) {
                    continue;
                }
                expanded = true;
                let span = s.span;
                let self_ty = derive_self_ty(&s.name, &s.type_params);
                let type_params = derive_impl_type_params(&s.type_params, span);
                let args: Vec<Expr> = s
                    .fields
                    .iter()
                    .map(|f| {
                        let field_expr = Expr::Field {
                            base: Box::new(Expr::Path("self".to_string(), span)),
                            name: f.name.clone(),
                            span,
                        };
                        derive_clone_value(field_expr, &f.ty, span)
                    })
                    .collect();
                let body = if s.fields.is_empty() {
                    Expr::Path(s.name.clone(), span)
                } else {
                    let callee = if s.type_params.is_empty() {
                        Expr::Path(s.name.clone(), span)
                    } else {
                        Expr::GenericPath {
                            name: s.name.clone(),
                            type_args: derive_type_args(&s.type_params),
                            rest: Vec::new(),
                            method_type_args: Vec::new(),
                            span,
                        }
                    };
                    Expr::Call {
                        callee: Box::new(callee),
                        args,
                        span,
                    }
                };
                generated.push(Item::Impl(derive_clone_impl(
                    self_ty,
                    type_params,
                    body,
                    span,
                )));
            }
            Item::Enum(e) => {
                if !strip_derive_clone(&mut e.attrs) {
                    continue;
                }
                expanded = true;
                let span = e.span;
                let self_ty = derive_self_ty(&e.name, &e.type_params);
                let type_params = derive_impl_type_params(&e.type_params, span);
                let variant_type_args = derive_type_args(&e.type_params);
                let is_generic = !e.type_params.is_empty();
                let mut arms = Vec::new();
                for v in &e.variants {
                    let mut bindings = Vec::new();
                    let mut args = Vec::new();
                    for (i, field_ty) in v.fields.iter().enumerate() {
                        let name = format!("__derive_clone_{i}");
                        let value = Expr::Path(name.clone(), span);
                        args.push(derive_clone_value(value, field_ty, span));
                        bindings.push(Some(name));
                    }
                    let path = vec![e.name.clone(), v.name.clone()];
                    let pat = if is_generic {
                        MatchPat::GenericVariant {
                            name: e.name.clone(),
                            type_args: variant_type_args.clone(),
                            variant: v.name.clone(),
                            bindings,
                            span,
                        }
                    } else {
                        MatchPat::Variant {
                            path: path.clone(),
                            bindings,
                            span,
                        }
                    };
                    let ctor = if is_generic {
                        Expr::GenericPath {
                            name: e.name.clone(),
                            type_args: variant_type_args.clone(),
                            rest: vec![v.name.clone()],
                            method_type_args: Vec::new(),
                            span,
                        }
                    } else {
                        Expr::Variant { path, span }
                    };
                    let body = if v.fields.is_empty() {
                        ctor
                    } else {
                        Expr::Call {
                            callee: Box::new(ctor),
                            args,
                            span,
                        }
                    };
                    arms.push(MatchArm {
                        pat,
                        guard: None,
                        body,
                        span,
                    });
                }
                let body = Expr::Match {
                    scrutinee: Box::new(Expr::Path("self".to_string(), span)),
                    arms,
                    span,
                };
                generated.push(Item::Impl(derive_clone_impl(
                    self_ty,
                    type_params,
                    body,
                    span,
                )));
            }
            _ => {}
        }
    }
    program.items.extend(generated);
    expanded
}

/// derive 的显式泛型实参（类型与 const 参数都先记为 `Type::Named`，由 mono 按参数种类解析）。
fn derive_type_args(type_params: &[l_frontend::ast::TypeParam]) -> Vec<l_frontend::ast::Type> {
    type_params
        .iter()
        .map(|p| l_frontend::ast::Type::Named(p.name.clone()))
        .collect()
}

/// 从 attrs 中移除 `derive(Clone)` 的 Clone 参数；返回是否移除过。
fn strip_derive_clone(attrs: &mut Vec<l_frontend::ast::Attr>) -> bool {
    let mut found = false;
    for attr in attrs.iter_mut() {
        if attr.name != "derive" {
            continue;
        }
        let before = attr.args.len();
        attr.args
            .retain(|a| !(a.name == "Clone" && a.value.is_none()));
        if attr.args.len() != before {
            found = true;
        }
    }
    if found {
        attrs.retain(|a| !(a.name == "derive" && a.args.is_empty()));
    }
    found
}

/// derive 生成的 impl self 类型：`Name` 或 `Name<T, N>`（const 参数单名按 `Type::Named`）。
fn derive_self_ty(name: &str, type_params: &[l_frontend::ast::TypeParam]) -> l_frontend::ast::Type {
    if type_params.is_empty() {
        l_frontend::ast::Type::Named(name.to_string())
    } else {
        l_frontend::ast::Type::Generic {
            name: name.to_string(),
            args: type_params
                .iter()
                .map(|p| l_frontend::ast::Type::Named(p.name.clone()))
                .collect(),
        }
    }
}

/// derive 生成的 impl 类型参数：每个类型参数补 `Clone` bound（const 参数不动；默认实参去掉）。
fn derive_impl_type_params(
    type_params: &[l_frontend::ast::TypeParam],
    span: l_frontend::Span,
) -> Vec<l_frontend::ast::TypeParam> {
    type_params
        .iter()
        .map(|p| {
            let mut q = p.clone();
            q.default_ty = None;
            q.default = None;
            if !q.is_const && !q.bounds.iter().any(|b| b.name == "Clone") {
                q.bounds.push(l_frontend::ast::TraitBound {
                    name: "Clone".to_string(),
                    args: Vec::new(),
                    span,
                });
            }
            q
        })
        .collect()
}

/// 字段值为语法可复制的内建类型时直接复制；否则生成 `.clone()`（泛型 T 由 bound 保证）。
fn derive_clone_value(
    value: l_frontend::ast::Expr,
    ty: &l_frontend::ast::Type,
    span: l_frontend::Span,
) -> l_frontend::ast::Expr {
    if derive_syntactic_copy(ty) {
        value
    } else {
        l_frontend::ast::Expr::MethodCall {
            recv: Box::new(value),
            method: "clone".to_string(),
            type_args: Vec::new(),
            args: Vec::new(),
            span,
        }
    }
}

/// 语法层可复制内建类型（标量/指针/引用/原子、Copy 字段的数组与元组）。
fn derive_syntactic_copy(ty: &l_frontend::ast::Type) -> bool {
    use l_frontend::ast::Type;
    match ty {
        Type::Never | Type::Scalar(_) => true,
        Type::Ref { .. } | Type::Ptr { .. } | Type::Atomic { .. } => true,
        Type::Named(n) => matches!(
            n.as_str(),
            "bool"
                | "char"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "usize"
                | "f32"
                | "f64"
        ),
        Type::Array { elem, .. } => derive_syntactic_copy(elem),
        Type::Tuple(items) => items.iter().all(derive_syntactic_copy),
        _ => false,
    }
}

/// 生成 `impl<T: Clone> Clone for Name<T> { fn clone(&self) Name<T> { return <body> } }`。
fn derive_clone_impl(
    self_ty: l_frontend::ast::Type,
    type_params: Vec<l_frontend::ast::TypeParam>,
    body_expr: l_frontend::ast::Expr,
    span: l_frontend::Span,
) -> l_frontend::ast::ImplDecl {
    use l_frontend::ast::{Block, FnDecl, ImplDecl, Receiver, Stmt};
    let method = FnDecl {
        attrs: Vec::new(),
        type_params: Vec::new(),
        is_const: false,
        is_unsafe: false,
        abi: None,
        name: "clone".to_string(),
        receiver: Some(Receiver::Ref),
        params: Vec::new(),
        ret: Some(self_ty.clone()),
        body: Block {
            stmts: vec![Stmt::Return {
                value: Some(body_expr),
                span,
            }],
            tail: None,
            span,
        },
        is_decl: false,
        span,
    };
    ImplDecl {
        attrs: Vec::new(),
        type_params,
        trait_name: Some("Clone".to_string()),
        trait_args: Vec::new(),
        self_ty,
        methods: vec![method],
        span,
    }
}

#[cfg(test)]
mod find_tool_tests {
    use super::{freestanding_x86_cflags, tool_names, tool_search_dirs};
    use std::path::PathBuf;

    #[test]
    fn d53_search_dirs_order_is_man_llvm_then_man_home_then_exe() {
        // Linux full（B4-R6）：旧测试硬编码 `C:\\...` 路径——在 Unix 上 `"C:\\pkg\\bin".parent()` 无分隔符
        // → 父目录为空，与期望不符（2 测试只在 Linux 失败）。改用平台无关的相对根（`PathBuf::from("pkg").join("bin")`），
        // Windows/Linux 都按同一 join/parent 语义验证顺序与布局。
        let llvm = PathBuf::from("llvm-private");
        let home = PathBuf::from("man-home");
        let exe = PathBuf::from("pkg").join("bin");
        let dirs = tool_search_dirs(Some(llvm.clone()), Some(home.clone()), Some(exe));
        assert_eq!(
            dirs,
            vec![
                llvm.join("bin"),
                home.join("lib").join("man").join("llvm").join("bin"),
                PathBuf::from("pkg")
                    .join("lib")
                    .join("man")
                    .join("llvm")
                    .join("bin"),
            ]
        );
    }

    #[test]
    fn d53_search_dirs_skip_missing_roots() {
        assert_eq!(
            tool_search_dirs(None, Some(PathBuf::from("/home/u/.man")), None),
            vec![PathBuf::from("/home/u/.man").join("lib/man/llvm/bin")]
        );
        assert!(tool_search_dirs(None, None, None).is_empty());
    }

    #[test]
    fn d53_exe_relative_dir_is_used_for_portable_zip() {
        // 平台无关（同 test1；Unix 上 `C:\\man\\bin` 的 parent() 为空）。
        let dirs = tool_search_dirs(None, None, Some(PathBuf::from("man").join("bin")));
        assert_eq!(
            dirs,
            vec![PathBuf::from("man")
                .join("lib")
                .join("man")
                .join("llvm")
                .join("bin")]
        );
    }

    #[test]
    fn tool_names_include_exe_on_windows_only() {
        let names = tool_names("ld.lld");
        if cfg!(windows) {
            assert_eq!(names, vec!["ld.lld", "ld.lld.exe"]);
        } else {
            assert_eq!(names, vec!["ld.lld"]);
        }
    }

    #[test]
    fn freestanding_x86_flags_disable_red_zone_on_64bit() {
        let f64 = freestanding_x86_cflags("x86_64-unknown-none");
        assert!(
            f64.contains(&"-mno-red-zone"),
            "x86_64 裸机必须关 red zone：{f64:?}"
        );
        assert!(f64.contains(&"-mno-sse"));
        let f32 = freestanding_x86_cflags("i386-unknown-none");
        assert!(
            !f32.contains(&"-mno-red-zone"),
            "i386 没有 red zone：{f32:?}"
        );
    }
}
