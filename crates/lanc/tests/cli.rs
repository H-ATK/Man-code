//! 驱动层测试：`lanc` 真的能把源码编成可执行文件并跑出结果。
//!
//! 没有 I/O 库，所以用**退出码**验证：`fn main() i64 { return 42 }` → 退出码 42。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

/// 第 325 轮：`lanc-tests` 静态目录（22 文件）跨轮复用；**首次**用时清掉 mtime **>15 分钟**的陈旧文件
/// （本 run/并发 run 的新鲜文件保留；cli 全量 ~2s，阈值 15min 安全），避免改名/退役测试的旧文件永久遗留。
fn sweep_stale_tests_dir(dir: &std::path::Path) {
    let cutoff = std::time::SystemTime::now() - std::time::Duration::from_secs(15 * 60);
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(md) = e.metadata() else { continue };
        if md.is_file() && md.modified().map(|m| m < cutoff).unwrap_or(false) {
            let _ = std::fs::remove_file(&p);
        }
    }
}

fn temp_source(name: &str, src: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-tests-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("建临时目录");
    static SWEEP: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    SWEEP.get_or_init(|| sweep_stale_tests_dir(&dir));
    let path = dir.join(name);
    std::fs::write(&path, src).expect("写临时文件");
    path
}

#[test]
fn emit_ir_produces_llvm_ir() {
    let src = temp_source(
        "add.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn add(a: i64, b: i64) i64 {\n    return a + b\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(ir.contains("define i64 @l.add"), "{ir}");
    assert!(ir.contains("add i64"), "{ir}");
}

#[test]
fn emit_mir_produces_text() {
    let src = temp_source("mir.man", "fn f() i64 {\n    return 1\n}\n");
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("fn f("), "{text}");
    assert!(text.contains("bb0"), "{text}");
}

#[test]
fn program_runs_and_returns_exit_code() {
    // 没有 libc：用退出码验证行为
    let src = temp_source("ret42.man", "fn main() i64 {\n    return 42\n}\n");
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() || out.status.code() == Some(42),
        "编译或运行失败：{stderr}"
    );
    assert_eq!(
        out.status.code(),
        Some(42),
        "退出码应该是 42，stderr={stderr}"
    );
}

#[test]
fn arithmetic_is_evaluated_at_runtime() {
    // (7 + 5) * 3 = 36
    let src = temp_source(
        "calc.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn calc() i64 {\n    return (7i64 + 5i64) * 3i64\n}\nfn main() i64 {\n    return calc()\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert_eq!(
        out.status.code(),
        Some(36),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn errors_go_to_stderr_and_exit_nonzero() {
    let src = temp_source("bad.man", "fn f() {\n    let x = nope\n}\n");
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert!(!out.status.success(), "有错必须非 0 退出");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E-RESOLVE-UNDEFINED"), "{stderr}");
    assert!(out.stdout.is_empty(), "有错时不该有输出");
}

#[test]
fn borrow_error_blocks_compilation() {
    let src = temp_source(
        "borrow.man",
        "fn main() i64 {\n    let mut a: i64 = 1\n    let r = &a\n    a = 2\n    let _ = r\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");

    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("E-BORROW-CONFLICT"), "{stderr}");
}

// ---------------------------------------------------------------- freestanding

fn readelf(args: &[&str], file: &std::path::Path) -> String {
    let out = Command::new("llvm-readelf").args(args).arg(file).output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => {
            eprintln!("跳过：没有 llvm-readelf");
            String::new()
        }
    }
}

fn build_elf(name: &str, src_text: &str) -> PathBuf {
    let src = temp_source(name, src_text);
    let elf = src.with_extension("elf");
    // `--kernel-only`：这些测试检查的是**内核 ELF 本身**（ELF64、入口、.text、汇编）
    // 而不是可启动镜像（ELF32 + 32 位加载器 + 内嵌内核）。
    // 从 M5 起 `--freestanding` 在 x86_64 上默认产可启动镜像，所以这里必须显式要内核。
    let out = Command::new(lanc())
        .args(["--freestanding", "--kernel-only"])
        .arg("-o")
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "freestanding 构建失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    elf
}

#[test]
fn freestanding_produces_an_executable_elf() {
    let elf = build_elf("elf1.man", "#[entry]\nfn _start() {\n    loop { }\n}\n");
    assert!(elf.exists(), "没有产物");

    let header = readelf(&["-h"], &elf);
    if header.is_empty() {
        return;
    }
    assert!(header.contains("EXEC"), "必须是可执行文件：\n{header}");
    assert!(
        header.to_lowercase().contains("x86-64"),
        "目标架构不对：\n{header}"
    );
}

#[test]
fn entry_point_is_the_start_symbol() {
    let elf = build_elf("elf2.man", "#[entry]\nfn _start() {\n    loop { }\n}\n");
    let header = readelf(&["-h"], &elf);
    let syms = readelf(&["-s"], &elf);
    if header.is_empty() || syms.is_empty() {
        return;
    }

    let entry = header
        .lines()
        .find(|l| l.contains("Entry point address"))
        .and_then(|l| l.rsplit(' ').next())
        .expect("读不到入口");

    let start = syms
        .lines()
        .find(|l| l.trim_end().ends_with(" _start"))
        .and_then(|l| l.split_whitespace().nth(1))
        .expect("读不到 _start 符号");

    let parse = |s: &str| {
        u64::from_str_radix(s.trim().trim_start_matches("0x"), 16)
            .unwrap_or_else(|_| panic!("解析不了地址 `{s}`"))
    };
    assert_eq!(
        parse(entry),
        parse(start),
        "入口必须等于 _start 的地址\n{header}\n{syms}"
    );
}

#[test]
fn freestanding_has_no_dynamic_linking() {
    let elf = build_elf("elf3.man", "#[entry]\nfn _start() {\n    loop { }\n}\n");
    let dynamic = readelf(&["-d"], &elf);
    if dynamic.is_empty() {
        return;
    }
    assert!(
        dynamic.contains("There is no dynamic section") || dynamic.contains("no dynamic"),
        "裸机产物不该有动态段：\n{dynamic}"
    );
}

#[test]
fn freestanding_has_text_section() {
    let elf = build_elf("elf4.man", "#[entry]\nfn _start() {\n    loop { }\n}\n");
    let sections = readelf(&["-S"], &elf);
    if sections.is_empty() {
        return;
    }
    assert!(sections.contains(".text"), "缺 .text：\n{sections}");
}

#[test]
fn inline_asm_reaches_the_binary() {
    // `asm!("hlt")` 必须真的出现在产物里，而不是被优化掉
    // （P0-15 起 asm 需要 unsafe 上下文，这里用 `#[entry] unsafe fn`）
    let elf = build_elf(
        "asm1.man",
        "#[entry]\nunsafe fn _start() {\n    asm!(\"hlt\")\n    loop { }\n}\n",
    );

    let disasm = Command::new("llvm-objdump").arg("-d").arg(&elf).output();
    let Ok(out) = disasm else {
        eprintln!("跳过：没有 llvm-objdump");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("hlt"),
        "汇编没进产物（可能被优化掉了）：\n{text}"
    );
}

// ------------------------------------------------- 第 300 轮：临时构建目录回收

/// 跑 `lanc`（带 PID 可核对 `%TEMP%\lanc-<pid>` 是否残留）。
fn run_lanc_capture_pid(args: &[&std::ffi::OsStr]) -> (std::process::Output, u32) {
    let child = Command::new(lanc()).args(args).spawn().expect("启动 lanc");
    let pid = child.id();
    let out = child.wait_with_output().expect("等 lanc 结束");
    (out, pid)
}

fn temp_build_dir(pid: u32) -> PathBuf {
    std::env::temp_dir().join(format!("lanc-{pid}"))
}

const TEMP_SRC: &str =
    "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    return 7\n}\n";

/// 第 300 轮：`-o 输出` 构建结束（含成功/失败/提前 return）后 `%TEMP%\lanc-<pid>` 必须被回收。
#[test]
fn output_flag_cleans_temp_build_dir() {
    let src = temp_source("tempclean_o.man", TEMP_SRC);
    let exe = src.with_extension("exe");
    let _ = std::fs::remove_file(&exe);
    let args: [&std::ffi::OsStr; 3] =
        [std::ffi::OsStr::new("-o"), exe.as_os_str(), src.as_os_str()];
    let (out, pid) = run_lanc_capture_pid(&args);
    assert!(
        out.status.success(),
        "构建失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(exe.exists(), "应产出 -o 指定的可执行文件");
    let dir = temp_build_dir(pid);
    assert!(
        !dir.exists(),
        "带 -o 构建后不应残留临时目录 {}",
        dir.display()
    );
}

/// 第 300 轮：`--run` 运行结束（退出码已转发）后 `%TEMP%\lanc-<pid>` 必须被回收。
#[test]
fn run_flag_cleans_temp_build_dir() {
    let src = temp_source("tempclean_run.man", TEMP_SRC);
    let args: [&std::ffi::OsStr; 2] = [std::ffi::OsStr::new("--run"), src.as_os_str()];
    let (out, pid) = run_lanc_capture_pid(&args);
    assert_eq!(
        out.status.code(),
        Some(7),
        "退出码应转发 7，stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dir = temp_build_dir(pid);
    assert!(
        !dir.exists(),
        "--run 结束后不应残留临时目录 {}",
        dir.display()
    );
}

/// 第 300 轮：`--emit-asm -o 输出` 后临时构建目录也必须回收（IR 不再需要）。
#[test]
fn emit_asm_with_output_cleans_temp_build_dir() {
    let src = temp_source("tempclean_asm.man", TEMP_SRC);
    let asm = src.with_extension("s");
    let _ = std::fs::remove_file(&asm);
    let args: [&std::ffi::OsStr; 4] = [
        std::ffi::OsStr::new("--emit-asm"),
        std::ffi::OsStr::new("-o"),
        asm.as_os_str(),
        src.as_os_str(),
    ];
    let (out, pid) = run_lanc_capture_pid(&args);
    assert!(
        out.status.success(),
        "emit-asm 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(asm.exists(), "应产出 -o 指定的汇编文件");
    let dir = temp_build_dir(pid);
    assert!(
        !dir.exists(),
        "emit-asm 带 -o 后不应残留临时目录 {}",
        dir.display()
    );
}

/// 第 300 轮：无 `-o` 且不 `--run` 时，默认产物本来就在 `%TEMP%\lanc-<pid>`（保留旧行为）；
/// 本测试确认这一边界并把测试自己产生的目录清掉。
#[test]
fn no_output_no_run_keeps_default_artifact_in_temp() {
    let src = temp_source("tempclean_default.man", TEMP_SRC);
    let args: [&std::ffi::OsStr; 1] = [src.as_os_str()];
    let (out, pid) = run_lanc_capture_pid(&args);
    assert!(
        out.status.success(),
        "默认构建失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dir = temp_build_dir(pid);
    assert!(
        dir.join("a.out").exists(),
        "无 -o/--run 时默认产物应保留在 {}",
        dir.display()
    );
    // 测试自己清理：保持 %TEMP% 不新增残留。
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 308 轮：`lanc doctor` 的 D11 冒烟目录按 pid 隔离——并发跑多个 doctor 不得互删 `smoke.man`
/// （304 曾把固定 `%TEMP%\lanc-doctor-smoke` 用完即删：两个 doctor 并发时一方删掉另一方正在用的目录 →
/// D11 `读不到 ...\lanc-doctor-smoke\smoke.man`；R34 门第 2 次因此作废）。
///
/// 本测试并行起 6 个 doctor，同时用一个「同伴」线程反复创建/删除共享 `lanc-doctor-smoke` 目录来模拟
/// 并发互踩：pid 隔离后 doctor 完全不碰共享目录 → 全部 `0 errors`/exit 0；旧实现会被同伴的删除打断
/// D11（`读不到`/`写不了冒烟源`）。结束后每个子进程的 `lanc-doctor-smoke-<pid>` 用后已删、共享目录不存在。
#[test]
fn doctor_concurrent_runs_use_isolated_temp_dirs() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let shared = std::env::temp_dir().join(format!("lanc-doctor-smoke-{}", std::process::id()));
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let shared2 = shared.clone();
    // 同伴：模拟另一个旧版 doctor 的「用完删共享目录」，反复建/删共享目录。
    let churn = std::thread::spawn(move || {
        while !stop2.load(Ordering::Relaxed) {
            let _ = std::fs::create_dir_all(&shared2);
            let _ = std::fs::remove_dir_all(&shared2);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    });

    let n = 6;
    let mut children = Vec::new();
    for _ in 0..n {
        let child = Command::new(lanc())
            .arg("doctor")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("起 lanc doctor");
        children.push(child);
    }
    let mut results = Vec::new();
    for child in children {
        let pid = child.id();
        let out = child.wait_with_output().expect("等 lanc doctor");
        results.push((pid, out));
    }
    stop.store(true, Ordering::Relaxed);
    let _ = churn.join();
    let _ = std::fs::remove_dir_all(&shared);

    for (pid, out) in &results {
        let text = String::from_utf8_lossy(&out.stdout);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(0),
            "doctor(pid {pid}) 应退出 0：{text}{err}"
        );
        assert!(
            text.contains("0 errors"),
            "doctor(pid {pid}) 应 0 errors（不得被打断 D11）：{text}{err}"
        );
        let dir = std::env::temp_dir().join(format!("lanc-doctor-smoke-{pid}"));
        assert!(
            !dir.exists(),
            "doctor(pid {pid}) 的 pid 目录用后应已删：{}",
            dir.display()
        );
    }
    assert!(
        !shared.exists(),
        "共享 lanc-doctor-smoke 目录应已清理：{}",
        shared.display()
    );
}

/// 第 309 轮：子命令 `--help`/`-h`（及 `lanc help <子命令>`）统一打印用法、退出 0、**不执行子命令、无副作用**。
/// 此前：`lanc new --help` 把 `--help` 当项目名创建 `--help/` 目录（副作用）；`build/run/fmt/doc/edit/audit/doctor --help`
/// 报「不认识的参数/选项」；`pkg --help` 去读 mans.toml；`target --help` 退出 2；`env --help` 打 JSON；
/// `lsp/dap --help` 直接起服务等 stdin。`test --help` 仍走 test_runner 的详细选项帮助。
#[test]
fn subcommand_help_flags_print_usage_without_side_effects() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-help-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let cmds = [
        "new",
        "build",
        "run",
        "pkg",
        "target",
        "fmt",
        "doc",
        "edit",
        "audit",
        "doctor",
        "env",
        "lsp",
        "dap",
        "termcheck",
    ];
    for cmd in cmds {
        for flag in ["--help", "-h"] {
            let out = Command::new(lanc())
                .current_dir(&cwd)
                .args([cmd, flag])
                .stdin(std::process::Stdio::null())
                .output()
                .unwrap_or_else(|e| panic!("跑 lanc {cmd} {flag}：{e}"));
            let text = String::from_utf8_lossy(&out.stdout);
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(
                out.status.code(),
                Some(0),
                "lanc {cmd} {flag} 应退出 0：{text}{err}"
            );
            assert!(
                text.starts_with(&format!("用法：lanc {cmd}")),
                "lanc {cmd} {flag} 应打印用法：{text}{err}"
            );
            let left: Vec<String> = std::fs::read_dir(&cwd)
                .expect("读 cwd")
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            assert!(
                left.is_empty(),
                "lanc {cmd} {flag} 不应在 cwd 产生文件/目录：{left:?}"
            );
        }
        let out = Command::new(lanc())
            .current_dir(&cwd)
            .args(["help", cmd])
            .output()
            .unwrap_or_else(|e| panic!("跑 lanc help {cmd}：{e}"));
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            out.status.code(),
            Some(0),
            "lanc help {cmd} 应退出 0：{text}"
        );
        assert!(
            text.starts_with(&format!("用法：lanc {cmd}")),
            "lanc help {cmd} 应打印用法：{text}"
        );
    }
    // test --help 仍由 test_runner 打详细选项帮助。
    let out = Command::new(lanc())
        .current_dir(&cwd)
        .args(["test", "--help"])
        .output()
        .expect("跑 lanc test --help");
    let t = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "test --help: {t}");
    assert!(
        t.contains("--fail-fast") && t.contains("--retry") && t.contains("--shuffle"),
        "test --help 应列选项：{t}"
    );
    // 主帮助：提到子命令帮助，且 doctor 项数修正为 D1–D16。
    let mainh = Command::new(lanc())
        .arg("--help")
        .output()
        .expect("跑 lanc --help");
    let mt = String::from_utf8_lossy(&mainh.stdout);
    assert_eq!(mainh.status.code(), Some(0), "lanc --help 应退出 0");
    assert!(
        mt.contains("lanc <子命令> --help") && mt.contains("D1–D16"),
        "主帮助应提子命令帮助且 doctor 为 D1–D16：{mt}"
    );
    // 第 319 轮：主帮助 `lanc test` 行同步 296/297/315——支持 () 返回、断言 A1/A2、失败 exit 9（此前仍写「返回 i64，0=通过」）。
    assert!(
        mt.contains("返回 i64 或 ()") && mt.contains("exit 9") && mt.contains("lanc test --help"),
        "主帮助的 lanc test 行应含 `返回 i64 或 ()`、`exit 9`、`lanc test --help`：{mt}"
    );
    // 第 323 轮：lsp/dap 子命令帮助补全真实能力（旧帮助只有一句「LSP/DAP 服务端」）；主帮助指向各自 --help。
    let lsp_h = Command::new(lanc())
        .args(["lsp", "--help"])
        .output()
        .expect("跑 lanc lsp --help");
    let lt = String::from_utf8_lossy(&lsp_h.stdout);
    assert_eq!(lsp_h.status.code(), Some(0), "lsp --help 应 exit 0：{lt}");
    for needle in [
        "textDocument/hover",
        "inlayHint",
        "publishDiagnostics",
        "shutdown",
        "didChange",
        "按请求 range 过滤",
        "didClose",
    ] {
        assert!(
            lt.contains(needle),
            "lanc lsp --help 应含 `{needle}`（LSP 已实现方法）：{lt}"
        );
    }
    let dap_h = Command::new(lanc())
        .args(["dap", "--help"])
        .output()
        .expect("跑 lanc dap --help");
    let dt = String::from_utf8_lossy(&dap_h.stdout);
    assert_eq!(dap_h.status.code(), Some(0), "dap --help 应 exit 0：{dt}");
    for needle in [
        "setBreakpoints",
        "stepOut",
        "pause",
        "evaluate",
        "terminate",
        "disconnect(terminateDebuggee=false)",
        // 第 334 轮：exceptionInfo 请求 + 运行中请求语义（329/331/333 现状）+ 异常第二次机会。
        "exceptionInfo",
        "运行中请求",
        "第二次机会",
        // 第 343 轮：条件/命中次数/日志点断点不支持 → verified=false + 说明（不静默当普通断点）。
        "仅普通行断点",
        // 第 359 轮：断点只支持主源文件（其它文件 verified=false）。
        "只支持本次调试的主源文件",
        "condition/hitCondition/logMessage",
        "verified=false",
        // 第 345 轮：stackTrace 分页（startFrame/levels）。
        "startFrame/levels",
        "totalFrames=完整帧数",
        "帧 id 仍为完整栈序号",
    ] {
        assert!(
            dt.contains(needle),
            "lanc dap --help 应含 `{needle}`（DAP 已实现请求/语义）：{dt}"
        );
    }
    assert!(
        mt.contains("lanc lsp --help") && mt.contains("lanc dap --help"),
        "主帮助 lsp/dap 行应指向各自 --help：{mt}"
    );
    // 第 336 轮：主帮助其余子命令行同步真实行为——**overflow 默认（D70：所有 -O 检查溢出，F-4 已撤销）**、
    // build/run 选项与默认 -O2、target 形式、edit 命令语法（不再写「TUI 编辑器」）、audit 账本/E-UNSAFE-REASON、
    // new 名字规则、env 始终输出 JSON。
    for needle in [
        "默认所有 -O 级别都检查溢出",
        "F-4 已撤销",
        "-O0..-O3|-Os",
        "--overflow-checks=on|off",
        "包构建默认 -O2",
        "add <triple>",
        "add --file <目录|.tar>",
        "remove <triple>",
        "--script <命令文件>",
        "--keys <按键文件>",
        "全屏前端未接入",
        "E-UNSAFE-REASON",
        "名字只能含字母/数字/_/-",
        "不能以 - 开头",
        "始终输出 JSON",
    ] {
        assert!(
            mt.contains(needle),
            "主帮助应含 `{needle}`（与真实行为同步）：{mt}"
        );
    }
    assert!(
        !mt.contains("TUI 编辑器"),
        "主帮助不应再把 edit 写成「TUI 编辑器」（全屏前端未接入）：{mt}"
    );
    assert!(
        !mt.contains("默认跟随 -O"),
        "主帮助不应再写「默认跟随 -O：-O2 起回绕」（F-4 已撤销；D70 所有 -O 检查）：{mt}"
    );
    // 第 324 轮：其余子命令帮助准确性（build/run 默认 -O2 与 --overflow-checks 形式；target add/--file/remove；
    // edit 的 --script|--keys 语法；audit 账本列与 E-UNSAFE-REASON；new 名字规则；env --json 说明）；
    // 以及 build/run 未知参数错误提示同步补全（旧提示只有 `[-O2]`，缺 -O0..-O3/--overflow-checks）。
    let help_of = |cmd: &str| -> String {
        let out = Command::new(lanc())
            .current_dir(&cwd)
            .args([cmd, "--help"])
            .output()
            .unwrap_or_else(|e| panic!("跑 lanc {cmd} --help：{e}"));
        assert_eq!(
            out.status.code(),
            Some(0),
            "lanc {cmd} --help 应 exit 0：{}",
            String::from_utf8_lossy(&out.stdout)
        );
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    let build_h = help_of("build");
    for needle in ["默认 -O2", "--overflow-checks=on|off", "-O0..-O3|-Os"] {
        assert!(
            build_h.contains(needle),
            "lanc build --help 应含 `{needle}`：{build_h}"
        );
    }
    let run_h = help_of("run");
    assert!(
        run_h.contains("默认 -O2"),
        "lanc run --help 应含 `默认 -O2`：{run_h}"
    );
    let target_h = help_of("target");
    for needle in ["add <triple>", "add --file <目录|.tar>", "remove <triple>"] {
        assert!(
            target_h.contains(needle),
            "lanc target --help 应含 `{needle}`：{target_h}"
        );
    }
    let edit_h = help_of("edit");
    for needle in ["--script <命令文件>", "--keys <按键文件>"] {
        assert!(
            edit_h.contains(needle),
            "lanc edit --help 应含 `{needle}`：{edit_h}"
        );
    }
    let audit_h = help_of("audit");
    for needle in ["E-UNSAFE-REASON", "Cap 构造", "用户拷贝"] {
        assert!(
            audit_h.contains(needle),
            "lanc audit --help 应含 `{needle}`：{audit_h}"
        );
    }
    let new_h = help_of("new");
    assert!(
        new_h.contains("字母、数字"),
        "lanc new --help 应含名字规则：{new_h}"
    );
    // 第 353 轮：new 拒绝空名与 `-` 开头。
    assert!(
        new_h.contains("不能为空") && new_h.contains("不能以 `-` 开头"),
        "lanc new --help 应说明不能为空/不能以 `-` 开头：{new_h}"
    );
    let env_h = help_of("env");
    assert!(
        env_h.contains("始终输出 JSON"),
        "lanc env --help 应说明始终输出 JSON：{env_h}"
    );
    for cmd in ["build", "run"] {
        let out = Command::new(lanc())
            .current_dir(&cwd)
            .args([cmd, "--nope"])
            .output()
            .expect("跑 lanc build/run 未知参数");
        let se = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(2),
            "lanc {cmd} --nope 应 exit 2：{se}"
        );
        assert!(
            se.contains("不认识的参数")
                && se.contains("--overflow-checks=on|off")
                && se.contains(&format!("用法：lanc {cmd}")),
            "lanc {cmd} 未知参数提示应含完整选项：{se}"
        );
    }
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 316 轮：doctor/lsp 临时目录测试的**隔离 temp 根**——把子进程的 TMP/TEMP/TMPDIR 指到本测试专用目录，
/// 不再读写全局 `%TEMP%\man_lsp-*`。修 CI flaky（run `50512192186` windows：`doctor_handshake_cleans_lsp_temp_dir`
/// 在 `tests/cli.rs:581` panic）：旧版该测试对全局 `man_lsp-*` 做前后快照，而**同一 cli 测试二进制内并行**的
/// `lsp_sweeps_dead_man_lsp_dirs_on_start` 会故意造死 PID 的 `man_lsp-<pid>` 目录 → 被当成 doctor 泄漏（偶发；
/// 同树 `b746ff0` CI success）。隔离后 doctor/lsp 只看到自己的 temp 根，测试彼此不再干扰。
struct IsoTemp(PathBuf);

impl IsoTemp {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("建隔离 temp");
        Self(p)
    }
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    /// 给子进程设 TMP/TEMP/TMPDIR → 其 `std::env::temp_dir()` 落到本隔离目录（Windows/Unix 通用）。
    fn apply<'a>(&self, cmd: &'a mut Command) -> &'a mut Command {
        cmd.env("TMP", &self.0)
            .env("TEMP", &self.0)
            .env("TMPDIR", &self.0)
    }
    fn names(&self) -> Vec<String> {
        std::fs::read_dir(&self.0)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default()
    }
}

impl Drop for IsoTemp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// 第 310/316 轮：`lanc doctor` D10（LSP 握手）必须**优雅收尾**——关 stdin 让 `lanc lsp` 退出并回收自己的
/// `man_lsp-<pid>`；D11 冒烟目录 `lanc-doctor-smoke-<pid>` 也须清掉。316：隔离 temp 根（见 IsoTemp）——
/// 不再对全局 `man_lsp-*` 做前后快照（与并行 `lsp_sweeps_dead_man_lsp_dirs_on_start` 的假死目录互踩 = CI flaky）。
/// 旧代码（D10 直接 `kill`）会在隔离根里留下 `man_lsp-<pid>` → 断言失败（回归仍可抓）。
#[test]
fn doctor_handshake_cleans_lsp_temp_dir() {
    let iso = IsoTemp::new("lanc-doctor-iso");
    let out = iso
        .apply(Command::new(lanc()).arg("doctor"))
        .output()
        .expect("跑 lanc doctor");
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "doctor 应退出 0：{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("0 errors"), "doctor 应 0 errors：{text}");
    assert!(text.contains("D10"), "应含 D10：{text}");
    let names = iso.names();
    let bad: Vec<&String> = names
        .iter()
        .filter(|n| n.starts_with("man_lsp-") || n.starts_with("lanc-doctor-smoke"))
        .collect();
    assert!(
        bad.is_empty(),
        "doctor 退出前应清掉自己的临时目录（D10 man_lsp-<pid> / D11 lanc-doctor-smoke-<pid>）；残留：{names:?}"
    );
}

/// 第 310/316 轮：`lanc lsp` 在 stdin 关闭（EOF，未显式 `exit`）时必须退出并回收自己的 `man_lsp-<pid>`
/// （316：隔离 temp 根）。
#[test]
fn lsp_cleans_temp_dir_on_stdin_eof() {
    use std::io::Write;
    let iso = IsoTemp::new("lanc-lsp-eof-iso");
    let mut child = iso
        .apply(Command::new(lanc()).arg("lsp"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("起 lanc lsp");
    let pid = child.id();
    let dir = iso.path().join(format!("man_lsp-{pid}"));
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        let m = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        write!(stdin, "Content-Length: {}\r\n\r\n{}", m.len(), m).expect("写 initialize");
        stdin.flush().expect("flush");
    }
    // 关 stdin（EOF）→ LSP 自然退出；不 kill。
    drop(child.stdin.take());
    let out = child.wait_with_output().expect("等 lsp 退出");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdin EOF 后 lsp 应正常退出 0：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("serverInfo"),
        "握手应已回 serverInfo"
    );
    assert!(
        !dir.exists(),
        "stdin EOF 后 man_lsp-<pid> 应已回收：{}",
        dir.display()
    );
}

/// 第 311/316 轮：`lanc lsp` 启动时清扫**死进程**留下的 `man_lsp-<pid>` 目录；活 PID 目录不碰。
/// 316：全部在隔离 temp 根内（造死/活目录 + lsp 子进程同根），不再依赖全局 `%TEMP%`。
#[test]
fn lsp_sweeps_dead_man_lsp_dirs_on_start() {
    use std::io::Write;
    let iso = IsoTemp::new("lanc-lsp-sweep-iso");
    // 第 365 轮：**不再用「刚退出的进程 PID」当死 PID**——PID 会被并行测试新起的 lanc 进程立刻复用，
    // 扫到「存活」就不删（365 轮全量 cli 偶发失败：本测试 FAILED，单跑/重跑 32/32 通过）。
    // 改用高位空闲 PID：Windows OpenProcess 失败（last_error≠5）→ 死；Linux /proc/<pid> 不存在 → 死；
    // 现实中不会被分配，测试确定。（macOS 走「保守视为存活」，本测试不适用 macOS；CI 跑 Windows/Linux。）
    const DEAD_PID: u32 = 2_147_483_640;
    let dead_dir = iso.path().join(format!("man_lsp-{DEAD_PID}"));
    let _ = std::fs::remove_dir_all(&dead_dir);
    std::fs::create_dir_all(&dead_dir).expect("建死 PID 目录");
    std::fs::write(dead_dir.join("stale.man"), "// stale").expect("写 stale");
    let my_pid = std::process::id();
    let alive_dir = iso.path().join(format!("man_lsp-{my_pid}"));
    std::fs::create_dir_all(&alive_dir).expect("建活 PID 目录");

    let mut child = iso
        .apply(Command::new(lanc()).arg("lsp"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("起 lanc lsp");
    let lsp_pid = child.id();
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        let m = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        write!(stdin, "Content-Length: {}\r\n\r\n{}", m.len(), m).expect("写 initialize");
        stdin.flush().expect("flush");
    }
    drop(child.stdin.take());
    let out = child.wait_with_output().expect("等 lsp 退出");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdin EOF 后 lsp 应正常退出 0：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !dead_dir.exists(),
        "启动清扫应删除死进程的 man_lsp-<pid>：{}",
        dead_dir.display()
    );
    assert!(
        alive_dir.exists(),
        "活进程的 man_lsp-<pid> 不应被清扫：{}",
        alive_dir.display()
    );
    assert!(
        !iso.path().join(format!("man_lsp-{lsp_pid}")).exists(),
        "lsp 自己的 man_lsp-<pid> 退出后应已回收"
    );
}

/// 第 314 轮：子命令帮助**不要求 `--help`/`-h` 紧跟子命令**——`lanc pkg lock --help`、`lanc build --target x --help`、
/// `lanc new proj --help`（不建 `proj/`）等也打印该子命令用法、退出 0、**不执行子命令/无副作用**。
/// 309 只处理 `args[1] == --help|-h`；带其它参数时此前会走原逻辑（new 建 `proj/`、build 报不认识参数、pkg 读
/// mans.toml、fmt 报未知选项、doctor 报不认识参数、env 打 JSON…）。
#[test]
fn subcommand_help_is_recognized_anywhere_after_command() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-help2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let cases: &[(&str, &[&str])] = &[
        ("new", &["proj", "--help"]),
        ("new", &["other", "-h"]),
        ("build", &["--target", "aarch64-unknown-none", "--help"]),
        ("run", &["-O2", "--help"]),
        ("pkg", &["lock", "--help"]),
        ("pkg", &["verify", "-h"]),
        ("target", &["add", "--file", "x", "--help"]),
        ("fmt", &["--check", "--help"]),
        ("edit", &["f.man", "--script", "s", "--help"]),
        ("doctor", &["--json", "-h"]),
        ("env", &["--json", "--help"]),
        ("dap", &["--help"]),
    ];
    for (cmd, rest) in cases {
        let out = Command::new(lanc())
            .current_dir(&cwd)
            .arg(cmd)
            .args(*rest)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap_or_else(|e| panic!("跑 lanc {cmd} {rest:?}：{e}"));
        let text = String::from_utf8_lossy(&out.stdout);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(0),
            "lanc {cmd} {rest:?} 应退出 0：{text}{err}"
        );
        assert!(
            text.starts_with(&format!("用法：lanc {cmd}")),
            "lanc {cmd} {rest:?} 应打印该子命令用法：{text}{err}"
        );
        let left: Vec<String> = std::fs::read_dir(&cwd)
            .expect("读 cwd")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            left.is_empty(),
            "lanc {cmd} {rest:?} 不应在 cwd 产生文件/目录：{left:?}"
        );
    }
    // test --help 仍走 test_runner 的详细选项帮助（不受影响）。
    let t = Command::new(lanc())
        .current_dir(&cwd)
        .args(["test", "--help"])
        .output()
        .expect("跑 lanc test --help");
    assert_eq!(t.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&t.stdout).contains("--fail-fast"));
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 325 轮：静态 `lanc-tests` 目录陈旧清理语义——>15min 旧文件被清、新鲜文件保留；`temp_source` 幂等复用。
#[test]
fn stale_static_test_dir_entries_are_swept() {
    let d = std::env::temp_dir().join(format!("lanc-tests-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    let old = d.join(format!("sweep-old-{}.man", std::process::id()));
    let fresh = d.join(format!("sweep-fresh-{}.man", std::process::id()));
    std::fs::write(&old, "// old").unwrap();
    std::fs::write(&fresh, "// fresh").unwrap();
    let f = std::fs::File::options().write(true).open(&old).unwrap();
    f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 60))
        .unwrap();
    drop(f);
    sweep_stale_tests_dir(&d);
    assert!(!old.exists(), ">15min 的旧文件应被清理：{}", old.display());
    assert!(fresh.exists(), "新鲜文件不应被清理：{}", fresh.display());
    sweep_stale_tests_dir(&d);
    assert!(fresh.exists(), "重复 sweep 不应误删新鲜文件");
    let _ = std::fs::remove_file(&fresh);
}

/// 第 337 轮：**doctor 探针文件名按 pid 隔离**——旧 `dir_writable` 用固定 `.lanc-doctor-probe`：并发 doctor
/// （同一 MAN_HOME/缓存目录）互相 write/remove 同名探针 → 一方删除 delete-pending 时另一方 create 失败 →
/// D2/D9 假失败、doctor 退出 1（CI 50523152361 `doctor_concurrent_runs_use_isolated_temp_dirs` 失败；
/// 本地 240 并发复现 1 次 `[FAIL] D2 E-DOCTOR-HOME`）。本测试：`MAN_HOME=<临时目录>`，同伴线程不停
/// create/remove 旧固定名 `.lanc-doctor-probe`；并发 12 个 `lanc doctor` 必须全部 exit 0 + `0 errors`，
/// 且结束后 MAN_HOME 无 `.lanc-doctor-probe*` 残留（新探针 `-<pid>` 用完即删）。
#[test]
fn doctor_concurrent_runs_ignore_legacy_shared_probe_churn() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let home = std::env::temp_dir().join(format!("man-doctor-probe-churn-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).expect("建 MAN_HOME 临时目录");
    let legacy = home.join(".lanc-doctor-probe");
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let legacy2 = legacy.clone();
    // 同伴：不停建/删旧的固定探针名（模拟旧版/并发 doctor 的同名探针互踩）。
    let churn = std::thread::spawn(move || {
        while !stop2.load(Ordering::Relaxed) {
            let _ = std::fs::write(&legacy2, b"x");
            let _ = std::fs::remove_file(&legacy2);
            std::thread::yield_now();
        }
    });

    let n = 12;
    let mut children = Vec::new();
    for _ in 0..n {
        let child = Command::new(lanc())
            .arg("doctor")
            .env("MAN_HOME", &home)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("起 lanc doctor");
        children.push(child);
    }
    let mut results = Vec::new();
    for child in children {
        let pid = child.id();
        let out = child.wait_with_output().expect("等 lanc doctor");
        results.push((pid, out));
    }
    stop.store(true, Ordering::Relaxed);
    let _ = churn.join();
    let _ = std::fs::remove_file(&legacy);

    for (pid, out) in &results {
        let text = String::from_utf8_lossy(&out.stdout);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(0),
            "doctor(pid {pid}) 应退出 0（旧固定探针并发假失败 D2/D9）：{text}{err}"
        );
        assert!(
            text.contains("0 errors"),
            "doctor(pid {pid}) 应 0 errors：{text}{err}"
        );
    }
    // 新探针 `-<pid>` 用完即删；旧固定名不得残留。
    if let Ok(rd) = std::fs::read_dir(&home) {
        let leftovers: Vec<String> = rd
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.starts_with(".lanc-doctor-probe"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "MAN_HOME 不应残留探针文件：{leftovers:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 349 轮：**`lanc env --json` / `lanc env` / `lanc --version` 三者契约一致**（编辑器/IDE 读 env JSON；
/// 此前只有 `env --help` 断言，无 JSON 字段/一致性测试）：`env` 与 `env --json` 输出相同 JSON；字段
/// `schema=1`/`host`/`target`/`version`/`commit`/`llvm`/`home`/`std`/`pkgCache`/`targets` 齐全；`targets` 含 host；
/// `--version` 的 `lanc <version> (commit <commit>)`/`LLVM <llvm>`/`host <host>` 与 env JSON 一致。
#[test]
fn lanc_env_json_and_version_are_consistent() {
    let run = |args: &[&str]| -> (bool, String, String) {
        let out = Command::new(lanc()).args(args).output().expect("跑 lanc");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let (ok1, ej, e1) = run(&["env", "--json"]);
    assert!(ok1, "lanc env --json 应 exit 0：{e1}");
    let (ok2, ep, e2) = run(&["env"]);
    assert!(ok2, "lanc env 应 exit 0：{e2}");
    assert_eq!(
        ej, ep,
        "`env` 与 `env --json` 应输出相同 JSON（`--json` 可省，始终输出 JSON）"
    );
    for needle in [
        "\"schema\": 1",
        "\"host\": ",
        "\"target\": ",
        "\"version\": ",
        "\"commit\": ",
        "\"llvm\": ",
        "\"home\": ",
        "\"std\": ",
        "\"pkgCache\": ",
        "\"targets\": [",
    ] {
        assert!(ej.contains(needle), "env JSON 应含字段 {needle}：{ej}");
    }
    let field = |name: &str| -> String {
        let key = format!("\"{name}\": \"");
        let i = ej
            .find(&key)
            .unwrap_or_else(|| panic!("env JSON 缺字段 {name}：{ej}"));
        let rest = &ej[i + key.len()..];
        let end = rest
            .find('"')
            .unwrap_or_else(|| panic!("env JSON 字段 {name} 缺结束引号：{ej}"));
        rest[..end].to_string()
    };
    let version = field("version");
    let commit = field("commit");
    let host = field("host");
    let llvm = field("llvm");
    for (name, v) in [
        ("version", &version),
        ("commit", &commit),
        ("host", &host),
        ("llvm", &llvm),
    ] {
        assert!(!v.is_empty(), "env JSON 字段 {name} 不应为空");
    }
    assert!(
        ej.contains(&format!("\"{host}\"")),
        "env JSON 的 targets 应含 host `{host}`：{ej}"
    );
    let (ok3, ver, e3) = run(&["--version"]);
    assert!(ok3, "lanc --version 应 exit 0：{e3}");
    assert!(
        ver.contains(&format!("lanc {version} (commit {commit})")),
        "--version 首行应与 env 的 version/commit 一致（期望 lanc {version} (commit {commit})）：{ver}"
    );
    assert!(
        ver.contains(&format!("LLVM {llvm}")),
        "--version 的 LLVM 应与 env 的 llvm 一致（期望 LLVM {llvm}）：{ver}"
    );
    assert!(
        ver.contains(&format!("host {host}")),
        "--version 的 host 应与 env 的 host 一致（期望 host {host}）：{ver}"
    );
}

/// 第 351 轮：**`lanc doctor --json` 机器可读契约 + 与文本输出一致**（此前 doctor 只有 `--json` 参数存在性/并发探针测试，
/// 无 JSON 字段与文本一致性断言）：JSON 可被直接解析（以 `{` 开头到 `}` 结束、无杂讯）；`schema:1`；`checks` 恰 16 项
/// D1–D16 各一次，每项含 `id/status/code/message/advice`；**状态词表**（第 360 轮更正）：JSON `ok`/`warning`/`error`/`skip`，
/// 文本 `[ok]`/`[warn]`/`[FAIL]`/`[skip]`（原写 `ok/warn/fail/skip` 与 `[warn]/[fail]` 有误——默认环境恰好无 warning/error 才没暴露；
/// 360 用便携包 error 场景复验过 `[FAIL]`/`1 errors`）；文本各标签行数与 JSON 各状态计数逐项一致、总数为 16；两者 exit code 一致。
#[test]
fn lanc_doctor_json_contract_and_text_consistency() {
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .output()
            .expect("跑 lanc doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let (code_j, jout, jerr) = run(&["doctor", "--json"]);
    let (code_t, tout, terr) = run(&["doctor"]);
    assert_eq!(
        code_j, code_t,
        "--json 与文本输出 exit code 应一致（json={code_j:?}, text={code_t:?}；json_err={jerr}；text_err={terr}）"
    );
    let j = jout.trim();
    assert!(
        j.starts_with('{') && j.ends_with('}'),
        "doctor --json 输出应是纯 JSON（不得混入文本/ANSI；首尾应为 {{ }}）：{jout}"
    );
    assert!(
        j.contains("\"schema\":1"),
        "doctor --json 应含 schema:1：{j}"
    );
    assert!(
        j.contains("\"checks\":["),
        "doctor --json 应含 checks 数组：{j}"
    );
    // D1–D16 各恰一次。
    for d in 1..=16 {
        let id = format!("\"id\":\"D{d}\"");
        assert_eq!(
            j.matches(&id).count(),
            1,
            "doctor --json 应恰含一次 {id}：{j}"
        );
    }
    // 每项字段齐全：id/status/code/message/advice（字段出现次数 = 16）。
    for field in [
        "\"id\":",
        "\"status\":",
        "\"code\":",
        "\"message\":",
        "\"advice\":",
    ] {
        assert_eq!(
            j.matches(field).count(),
            16,
            "doctor --json 的 checks 每项都应含 {field}（计 16 次）：{j}"
        );
    }
    // 状态计数：JSON（ok/warning/error/skip）与文本（[ok]/[warn]/[FAIL]/[skip]）一致；总 = 16。
    // 第 360 轮更正：真实词表是 warning/error 与 [warn]/[FAIL]（原写 warn/fail 只会命中默认环境的 0 计数）。
    let stat_keys = ["ok", "warning", "error", "skip"];
    let text_tags = ["[ok]", "[warn]", "[FAIL]", "[skip]"];
    let mut json_counts = [0usize; 4];
    for (i, st) in stat_keys.iter().enumerate() {
        json_counts[i] = j.matches(&format!("\"status\":\"{st}\"")).count();
        assert!(
            json_counts[i] <= 16,
            "doctor --json status={st} 计数异常：{}",
            json_counts[i]
        );
    }
    let json_total: usize = json_counts.iter().sum();
    assert_eq!(json_total, 16, "doctor --json 状态总数应为 16：{j}");
    let text_counts = [
        tout.lines()
            .filter(|l| l.trim_start().starts_with(text_tags[0]))
            .count(),
        tout.lines()
            .filter(|l| l.trim_start().starts_with(text_tags[1]))
            .count(),
        tout.lines()
            .filter(|l| l.trim_start().starts_with(text_tags[2]))
            .count(),
        tout.lines()
            .filter(|l| l.trim_start().starts_with(text_tags[3]))
            .count(),
    ];
    for (i, st) in stat_keys.iter().enumerate() {
        assert_eq!(
            text_counts[i], json_counts[i],
            "文本 `{}` 行数应与 JSON status={st} 一致（text={:?}, json={:?}）\n--- text ---\n{tout}\n--- json ---\n{j}",
            text_tags[i], text_counts, json_counts
        );
    }
    let text_total: usize = text_counts.iter().sum();
    assert_eq!(text_total, 16, "doctor 文本应有 16 条检查：{tout}");
    assert!(
        tout.contains("errors, ") && tout.contains("warnings"),
        "doctor 文本应含 errors/warnings 汇总：{tout}"
    );

    // 带 `--target <host>`：D8 应从 skip 变 ok，仍 16 项、exit 0（D8 正常 push 路径）。
    let (_, envj, _) = run(&["env", "--json"]);
    let key = "\"host\": \"";
    let hi = envj
        .find(key)
        .unwrap_or_else(|| panic!("env --json 缺 host：{envj}"));
    let rest = &envj[hi + key.len()..];
    let host = rest[..rest.find('"').expect("host 结束引号")].to_string();
    let (code_h, hout, herr) = run(&["doctor", "--json", "--target", &host]);
    assert_eq!(
        code_h,
        Some(0),
        "doctor --json --target <host> 应 exit 0：{herr}"
    );
    let hj = hout.trim();
    assert!(
        hj.contains("\"id\":\"D8\"") && hj.contains("\"status\":\"ok\""),
        "--target <host> 时 D8 应为 ok：{hj}"
    );
    for d in 1..=16 {
        assert_eq!(
            hj.matches(&format!("\"id\":\"D{d}\"")).count(),
            1,
            "--target <host> 时 doctor --json 应恰含一次 D{d}：{hj}"
        );
    }
}

/// 第 352 轮：**`doctor --target` 缺值校验**——此前 `lanc doctor --target`（无值）静默当作没给 `--target`（exit 0、
/// D8 skip）；`--target --json` 把 `--json` 当 triple 用（文本输出 + D8 warn）。与 `build --target`（缺值 exit 2
/// 「需要一个 triple」）不一致。现：缺值/后接 `-` 开头选项 → 用法错误 exit 2 + 明确 stderr；非 host triple 仍
/// D8 warn + exit 0（既有语义）。
#[test]
fn lanc_doctor_target_requires_value() {
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .output()
            .expect("跑 lanc doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let msg = "`doctor --target` 需要一个 triple";
    for args in [
        vec!["doctor", "--target"],
        vec!["doctor", "--json", "--target"],
        vec!["doctor", "--target", "--json"],
    ] {
        let (code, out, err) = run(&args);
        assert_eq!(
            code,
            Some(2),
            "`lanc {}` 应 exit 2（用法错误；不得静默忽略）：stdout={out} stderr={err}",
            args.join(" ")
        );
        assert!(
            err.contains(msg) && out.trim().is_empty(),
            "`lanc {}` 应在 stderr 报「{msg}」且 stdout 无输出：stdout={out} stderr={err}",
            args.join(" ")
        );
    }
    // 非 host triple：D8 warn + exit 0（既有语义不变）。
    let (code, out, err) = run(&["doctor", "--target", "i686-unknown-linux-gnu"]);
    assert_eq!(
        code,
        Some(0),
        "非 host triple 应 exit 0（D8 warn 不计 error）：stderr={err}"
    );
    assert!(
        out.contains("[warn] D8") && out.contains("E-DOCTOR-TARGET") && out.contains("1 warnings"),
        "非 host triple 应 D8 warn + 1 warnings：{out}"
    );
    assert!(
        !out.contains("[skip] D8"),
        "给了 --target 时 D8 不应是 skip：{out}"
    );
}

/// 第 353 轮：**选项形/空名参数校验**（三个此前静默吞掉坏参数的命令）——`new --bogus` 旧被当项目名在 cwd 建出
/// `--bogus/`；`new ""` 旧通过字符检查（空名）；`env --bogus` 旧忽略参数照打 JSON（exit 0）；`lsp --bogus` 旧
/// 忽略参数直接起服务（stdin 关闭即 exit 0）。现在：均明确报错 exit 2、不产生副作用（不建目录/不启动服务）。
#[test]
fn lanc_new_env_lsp_reject_bad_args() {
    let dir = std::env::temp_dir().join(format!("lanc-badargs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时 cwd");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&dir)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // new --bogus：exit 2 + 不建目录。
    let (c1, o1, e1) = run(&["new", "--bogus"]);
    assert_eq!(c1, Some(2), "`new --bogus` 应 exit 2：out={o1} err={e1}");
    assert!(
        e1.contains("不能以 `-` 开头") && o1.trim().is_empty(),
        "`new --bogus` 应 stderr 报不能以 `-` 开头：out={o1} err={e1}"
    );
    assert!(
        !dir.join("--bogus").exists(),
        "`new --bogus` 不应在 cwd 建出 `--bogus/` 目录"
    );
    // new ""：exit 2 + 不建 mans.toml。
    let (c2, o2, e2) = run(&["new", ""]);
    assert_eq!(c2, Some(2), "`new \"\"` 应 exit 2：out={o2} err={e2}");
    assert!(
        e2.contains("不能为空") && o2.trim().is_empty(),
        "`new \"\"` 应 stderr 报不能为空：out={o2} err={e2}"
    );
    assert!(
        !dir.join("mans.toml").exists(),
        "`new \"\"` 不应生成 mans.toml"
    );
    // env --bogus：exit 2 + 不输出 JSON。
    let (c3, o3, e3) = run(&["env", "--bogus"]);
    assert_eq!(c3, Some(2), "`env --bogus` 应 exit 2：out={o3} err={e3}");
    assert!(
        e3.contains("`env` 不认识参数 `--bogus`") && o3.trim().is_empty(),
        "`env --bogus` 应 stderr 报不认识参数且无 JSON 输出：out={o3} err={e3}"
    );
    // env --json 仍正常（exit 0，JSON）。
    let (c4, o4, e4) = run(&["env", "--json"]);
    assert_eq!(c4, Some(0), "`env --json` 应 exit 0：err={e4}");
    assert!(
        o4.contains("\"schema\": 1"),
        "`env --json` 应输出 JSON：{o4}"
    );
    // lsp --bogus：exit 2 + 不启动服务（stderr 指名；stdout 不崩）。
    let (c5, o5, e5) = run(&["lsp", "--bogus"]);
    assert_eq!(c5, Some(2), "`lsp --bogus` 应 exit 2：out={o5} err={e5}");
    assert!(
        e5.contains("`lsp` 不接受参数 `--bogus`") && o5.trim().is_empty(),
        "`lsp --bogus` 应 stderr 报不接受参数：out={o5} err={e5}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 357 轮：**`target` / `pkg` 多余参数校验**——此前 `target add x y` 静默「最后一个赢」登记 `y`（x 被丢）；
/// `target add --file a b` 忽略 b；`target list x`、`pkg lock a b`、`pkg verify a b` 静默忽略多余参数。
/// 现在均明确报错 exit 2、不产生副作用（不登记目标）；`MAN_HOME` 指向临时目录隔离，避免污染真实 targets。
#[test]
fn lanc_target_and_pkg_reject_extra_args() {
    let dir = std::env::temp_dir().join(format!("lanc-extraargs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时 cwd");
    let home = dir.join("manhome");
    std::fs::create_dir_all(&home).expect("建临时 MAN_HOME");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&dir)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // ① target add x y：exit 2 + 不登记 y。
    let (c1, o1, e1) = run(&["target", "add", "x", "y"]);
    assert_eq!(c1, Some(2), "`target add x y` 应 exit 2：out={o1} err={e1}");
    assert!(
        e1.contains("一次只登记一个 triple") && o1.trim().is_empty(),
        "`target add x y` 应 stderr 报一次只登记一个：out={o1} err={e1}"
    );
    let (_, l1, _) = run(&["target", "list"]);
    assert!(
        !l1.lines().any(|l| l.starts_with("y ")),
        "`target add x y` 失败后不应登记 y：{l1}"
    );

    // ② target add --file <path> x：exit 2（互斥），不尝试读文件。
    let (c2, o2, e2) = run(&["target", "add", "--file", "missing.tar", "x"]);
    assert_eq!(
        c2,
        Some(2),
        "`target add --file … x` 应 exit 2：out={o2} err={e2}"
    );
    assert!(
        e2.contains("只能给一个") && o2.trim().is_empty(),
        "`target add --file … x` 应 stderr 报互斥：out={o2} err={e2}"
    );

    // ③ target list x：exit 2 + 不打印列表。
    let (c3, o3, e3) = run(&["target", "list", "x"]);
    assert_eq!(c3, Some(2), "`target list x` 应 exit 2：out={o3} err={e3}");
    assert!(
        e3.contains("`target list` 不接受参数") && o3.trim().is_empty(),
        "`target list x` 应 stderr 报不接受参数：out={o3} err={e3}"
    );

    // ④ pkg lock a b / pkg verify a b：exit 2 + stderr 指名多余参数（不再去读 a/mans.toml 才报错）。
    for cmd in ["lock", "verify"] {
        let (c, o, e) = run(&["pkg", cmd, "a", "b"]);
        assert_eq!(c, Some(2), "`pkg {cmd} a b` 应 exit 2：out={o} err={e}");
        assert!(
            e.contains("只接受一个目录") && e.contains("`b`") && o.trim().is_empty(),
            "`pkg {cmd} a b` 应 stderr 报只接受一个目录：out={o} err={e}"
        );
    }
    // ⑤ valid：target list（无多余参数）仍 exit 0；pkg lock 单目录仍按既有路径工作（这里只验 target list）。
    let (c5, o5, e5) = run(&["target", "list"]);
    assert_eq!(c5, Some(0), "`target list` 应 exit 0：err={e5}");
    assert!(
        o5.contains("x86_64-pc-windows-msvc") || o5.contains("builtin"),
        "target list 应打印 host：{o5}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 358 轮：**CLI 校验收尾（错误优先级 + 重复选项）**——① `pkg bogus a b` 在 357 之后先报「只接受一个目录」
/// 而不是「不认识的 pkg bogus」（错误优先级错位）；② `target add --file a --file b` 旧「后者赢」静默覆盖。
/// 现：未知子命令优先报错；重复 `--file` 明确 exit 2（不读文件、不登记）。
#[test]
fn lanc_pkg_error_order_and_duplicate_file_flag() {
    let dir = std::env::temp_dir().join(format!("lanc-orderargs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时 cwd");
    let home = dir.join("manhome");
    std::fs::create_dir_all(&home).expect("建临时 MAN_HOME");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&dir)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // ① 未知子命令 + 多余参数：先报未知子命令。
    let (c1, o1, e1) = run(&["pkg", "bogus", "a", "b"]);
    assert_eq!(c1, Some(2), "`pkg bogus a b` 应 exit 2：out={o1} err={e1}");
    assert!(
        e1.contains("不认识的 `lanc pkg bogus`") && !e1.contains("只接受一个目录"),
        "`pkg bogus a b` 应先报未知子命令（不得报只接受一个目录）：out={o1} err={e1}"
    );
    // 未知子命令（无多余参数）同样报未知子命令。
    let (c2, _, e2) = run(&["pkg", "bogus"]);
    assert_eq!(c2, Some(2), "`pkg bogus` 应 exit 2：err={e2}");
    assert!(
        e2.contains("不认识的 `lanc pkg bogus`"),
        "`pkg bogus` 应报未知子命令：err={e2}"
    );
    // 已知子命令 + 多余参数仍报「只接受一个目录」（357 行为保留）。
    let (c3, _, e3) = run(&["pkg", "lock", "a", "b"]);
    assert_eq!(c3, Some(2), "`pkg lock a b` 应 exit 2：err={e3}");
    assert!(
        e3.contains("只接受一个目录") && e3.contains("`b`"),
        "`pkg lock a b` 应报只接受一个目录：err={e3}"
    );
    // ② 重复 --file：exit 2 + stderr 指名；不读文件、不登记。
    let (c4, o4, e4) = run(&[
        "target",
        "add",
        "--file",
        "first.tar",
        "--file",
        "second.tar",
    ]);
    assert_eq!(
        c4,
        Some(2),
        "`target add --file a --file b` 应 exit 2：out={o4} err={e4}"
    );
    assert!(
        e4.contains("`--file` 只能给一次") && o4.trim().is_empty(),
        "重复 --file 应 stderr 报只能给一次：out={o4} err={e4}"
    );
    // --file 与 <triple> 互斥（357 行为保留）。
    let (c5, _, e5) = run(&["target", "add", "--file", "x.tar", "triple"]);
    assert_eq!(
        c5,
        Some(2),
        "`target add --file x.tar triple` 应 exit 2：err={e5}"
    );
    assert!(e5.contains("只能给一个"), "应报互斥：err={e5}");
    // ③ 正常 target add <triple> 仍工作（临时 MAN_HOME 内登记，随后 remove 清理）。
    let (c6, o6, e6) = run(&["target", "add", "demo-triple"]);
    assert_eq!(
        c6,
        Some(0),
        "`target add demo-triple` 应 exit 0：out={o6} err={e6}"
    );
    let (c7, _, e7) = run(&["target", "remove", "demo-triple"]);
    assert_eq!(
        c7,
        Some(0),
        "`target remove demo-triple` 应 exit 0：err={e7}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 360 轮：**便携包 D16 正路径 + 畸形/越界清单条目硬化**——此前只测过「哈希不符 → fail」与「无清单 → skip」；
/// 且 `check_portable` 遇到缺 `path`/`sha256` 的条目直接 `continue`（把某文件的 sha256 删掉就能让它不被校验，
/// D16 仍 `[ok]`）、`../` 路径能读到包外文件并「校验通过」。现：正路径（含 BOM 清单）→ ok；缺字段 / 路径越界 /
/// 非法 sha256 → D16 fail `E-DOCTOR-MANIFEST`；哈希不符仍 fail。
#[test]
fn lanc_doctor_portable_manifest_hardening() {
    const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let dir = std::env::temp_dir().join(format!("lanc-portable-hard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = dir.join("pkg");
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    let home = dir.join("home");
    std::fs::create_dir_all(&home).expect("建 home");
    std::fs::write(root.join("README.md"), b"hello").expect("写 README");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(root.join("bin/lanc.exe"))
            .args(args)
            .current_dir(&root)
            .env("MAN_HOME", &home)
            .output()
            .expect("跑 portable lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let write_manifest = |body: &str, bom: bool| {
        let mut text = String::new();
        if bom {
            text.push('\u{feff}');
        }
        text.push_str(body);
        std::fs::write(root.join("manifest.json"), text).expect("写 manifest");
    };

    // ① 正路径 + BOM 清单：哈希正确 → D16 ok「便携包完整（校验 1 个文件）」、exit 0。
    write_manifest(
        &format!(
            "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
        ),
        true,
    );
    let (c1, j1, e1) = run(&["doctor", "--json"]);
    assert_eq!(c1, Some(0), "便携包完整应 exit 0：err={e1}");
    assert!(
        j1.contains("\"id\":\"D16\",\"status\":\"ok\"")
            && j1.contains("便携包完整（校验 1 个文件）"),
        "正路径 D16 应 ok 且校验 1 个文件：{j1}"
    );
    let (c1t, t1, _) = run(&["doctor"]);
    assert_eq!(c1t, Some(0), "文本 doctor 应 exit 0");
    assert!(
        t1.contains("[ok]   D16") && t1.contains("便携包完整（校验 1 个文件）"),
        "文本 D16 应 [ok] 便携包完整：{t1}"
    );

    // ② 清单条目缺 sha256（只留 path）：旧代码静默跳过 → D16 仍 ok（校验 0 个文件），文件实际未被校验；
    //    新代码应 fail E-DOCTOR-MANIFEST、exit 1。
    write_manifest(
        "{\"schema\":1,\"files\":[{\"path\":\"README.md\",\"bytes\":5}]}",
        false,
    );
    let (c2, j2, _) = run(&["doctor", "--json"]);
    assert_eq!(c2, Some(1), "畸形清单条目应 exit 1：{j2}");
    assert!(
        j2.contains("\"id\":\"D16\",\"status\":\"error\",\"code\":\"E-DOCTOR-MANIFEST\"")
            && j2.contains("缺 path 或 sha256"),
        "缺字段条目应 D16 error E-DOCTOR-MANIFEST 并说明：{j2}"
    );
    // 文本口径：D16 打 [FAIL] + 1 errors 汇总（JSON status=error ↔ 文本 [FAIL]）。
    let (c2t, t2, _) = run(&["doctor"]);
    assert_eq!(c2t, Some(1), "畸形清单文本 doctor 应 exit 1");
    assert!(
        t2.contains("[FAIL] D16") && t2.contains("1 errors"),
        "文本应 [FAIL] D16 且 1 errors：{t2}"
    );

    // ③ 路径越界（../outside.txt 指向包外、且内容哈希正确）：旧代码会读包外文件并判「校验通过」；
    //    新代码应 fail（条目非法）、exit 1。
    std::fs::write(dir.join("outside.txt"), b"hello").expect("写包外文件");
    write_manifest(
        &format!(
            "{{\"schema\":1,\"files\":[{{\"path\":\"../outside.txt\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
        ),
        false,
    );
    let (c3, j3, _) = run(&["doctor", "--json"]);
    assert_eq!(c3, Some(1), "越界条目应 exit 1：{j3}");
    assert!(
        j3.contains("\"id\":\"D16\",\"status\":\"error\"")
            && j3.contains("条目非法")
            && j3.contains("outside.txt"),
        "越界条目应 D16 fail 并指出条目非法：{j3}"
    );

    // ④ 哈希不符仍 fail（既有行为回归）。
    std::fs::write(root.join("README.md"), b"hello!").expect("改 README");
    write_manifest(
        &format!(
            "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
        ),
        false,
    );
    let (c4, j4, _) = run(&["doctor", "--json"]);
    assert_eq!(c4, Some(1), "哈希不符应 exit 1：{j4}");
    assert!(
        j4.contains("E-DOCTOR-MANIFEST") && j4.contains("sha256 不符"),
        "哈希不符应报 E-DOCTOR-MANIFEST / sha256 不符：{j4}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 361 轮：**D16 空清单不得报「便携包完整」**——`manifest.json` 的 `files` 为空数组时旧代码走
/// `if bad.is_empty()` → `ok("便携包完整（校验 0 个文件）")`（什么都没校验也算完整）；现明确
/// `error` `E-DOCTOR-MANIFEST`「manifest 的 `files` 为空（没有可校验的文件）」、exit 1。
#[test]
fn lanc_doctor_portable_manifest_rejects_empty_files() {
    let dir = std::env::temp_dir().join(format!("lanc-portable-empty-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = dir.join("pkg");
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    let home = dir.join("home");
    std::fs::create_dir_all(&home).expect("建 home");
    std::fs::write(root.join("manifest.json"), r#"{"schema":1,"files":[]}"#).expect("写 manifest");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(root.join("bin/lanc.exe"))
            .args(args)
            .current_dir(&root)
            .env("MAN_HOME", &home)
            .output()
            .expect("跑 portable lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let (cj, j, _) = run(&["doctor", "--json"]);
    assert_eq!(cj, Some(1), "空 files 清单应 exit 1：{j}");
    assert!(
        j.contains("\"id\":\"D16\",\"status\":\"error\",\"code\":\"E-DOCTOR-MANIFEST\"")
            && j.contains("files` 为空")
            && j.contains("没有可校验的文件"),
        "空 files 清单应 D16 error E-DOCTOR-MANIFEST 并说明：{j}"
    );
    assert!(!j.contains("便携包完整"), "空清单不得报便携包完整：{j}");
    let (ct, t, _) = run(&["doctor"]);
    assert_eq!(ct, Some(1), "空 files 清单文本 doctor 应 exit 1");
    assert!(
        t.contains("[FAIL] D16") && t.contains("1 errors"),
        "文本应 [FAIL] D16 且 1 errors：{t}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 363 轮：**doctor 的 warning 状态契约**（把 360 更正的词表在「有警告」场景闭环）——`--target <非 host>`
/// 让 D8 产生 1 条 warning：JSON `"status":"warning"` + `"code":"E-DOCTOR-TARGET"`，文本 `[warn] D8`、`0 errors, 1 warnings`，
/// exit 0；JSON 各状态计数与文本 `[ok]/[warn]/[FAIL]/[skip]` 行数逐项一致、总 16；warning 恰 1、error 恰 0。
/// （351 契约测试在默认环境 0 warning/0 error 下跑；这里专门在 warning 场景验词表与一致性。）
#[test]
fn lanc_doctor_warning_status_contract() {
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .output()
            .expect("跑 lanc doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let tgt = "i686-unknown-linux-gnu";
    let (cj, j, je) = run(&["doctor", "--json", "--target", tgt]);
    let (ct, t, te) = run(&["doctor", "--target", tgt]);
    assert_eq!(
        cj,
        Some(0),
        "非 host target 应 exit 0（warning 不算 error）：{je}"
    );
    assert_eq!(ct, Some(0), "文本同样 exit 0：{te}");
    assert_eq!(cj, ct, "JSON 与文本 exit code 应一致");
    assert!(
        j.contains("\"id\":\"D8\",\"status\":\"warning\",\"code\":\"E-DOCTOR-TARGET\""),
        "D8 应为 JSON status=warning + E-DOCTOR-TARGET：{j}"
    );
    assert!(
        j.contains("\"status\":\"warning\""),
        "JSON 应有 warning 状态：{j}"
    );
    assert!(
        t.contains("[warn] D8") && t.contains("0 errors, 1 warnings"),
        "文本应为 [warn] D8 + 0 errors, 1 warnings：{t}"
    );
    // JSON 状态计数 vs 文本标签行数：逐项一致、总 16；warning=1、error=0。
    let tags = [
        ("[ok]", "\"status\":\"ok\""),
        ("[warn]", "\"status\":\"warning\""),
        ("[FAIL]", "\"status\":\"error\""),
        ("[skip]", "\"status\":\"skip\""),
    ];
    let mut tot = 0usize;
    for (tag, key) in tags {
        let jc = j.matches(key).count();
        let tc = t
            .lines()
            .filter(|l| l.trim_start().starts_with(tag))
            .count();
        assert_eq!(jc, tc, "文本 {tag} 行数应等于 JSON {key} 计数（jc={jc}, tc={tc}）\n--- text ---\n{t}\n--- json ---\n{j}");
        tot += jc;
    }
    assert_eq!(tot, 16, "状态总数应为 16：{j}");
    assert_eq!(
        j.matches("\"status\":\"warning\"").count(),
        1,
        "本场景应恰 1 条 warning（D8）：{j}"
    );
    assert_eq!(
        j.matches("\"status\":\"error\"").count(),
        0,
        "本场景不应有 error：{j}"
    );
    // 对照：--target <host> 时 0 warning（D8 变 ok）——warning 差 1。
    let (_, hostj, _) = run(&["env", "--json"]);
    let key = "\"host\": \"";
    let hi = hostj.find(key).expect("env host");
    let rest = &hostj[hi + key.len()..];
    let host = rest[..rest.find('"').expect("host 引号")].to_string();
    let (ch, hj, _) = run(&["doctor", "--json", "--target", &host]);
    assert_eq!(ch, Some(0), "--target <host> 应 exit 0");
    assert_eq!(
        hj.matches("\"status\":\"warning\"").count(),
        0,
        "--target <host> 应 0 条 warning（D8 ok）：{hj}"
    );
}

/// 第 366 轮：**doctor D12（包内自检：cwd 有 mans.toml 时跑 `pkg verify`）正/负路径**——此前只有默认环境（包外）
/// 的 `[skip]` 覆盖；D12 的 ok「mans.toml / mans.lock 一致」与 error `E-DOCTOR-PKG`（lock 不一致）未测。
#[test]
fn lanc_doctor_package_check_d12_ok_and_fail() {
    let dir = std::env::temp_dir().join(format!("lanc-doctor-pkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建包目录");
    let home = dir.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(
        dir.join("mans.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .expect("写 mans.toml");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&dir)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // 先 pkg lock 生成一致的 mans.lock。
    let (cl, ol, el) = run(&["pkg", "lock"]);
    assert_eq!(cl, Some(0), "pkg lock 应 exit 0：out={ol} err={el}");
    assert!(dir.join("mans.lock").is_file(), "pkg lock 应写 mans.lock");

    // ① 包内 doctor：D12 应为 ok「mans.toml / mans.lock 一致」、exit 0。
    let (c1, j1, e1) = run(&["doctor", "--json"]);
    assert_eq!(c1, Some(0), "包内 doctor 应 exit 0：err={e1}");
    assert!(
        j1.contains("\"id\":\"D12\",\"status\":\"ok\"")
            && j1.contains("mans.toml / mans.lock 一致"),
        "D12 应为 ok 且说明一致：{j1}"
    );
    let (c1t, t1, _) = run(&["doctor"]);
    assert_eq!(c1t, Some(0), "文本 doctor 应 exit 0");
    assert!(
        t1.contains("[ok]   D12") && t1.contains("mans.toml / mans.lock 一致"),
        "文本 D12 应 [ok] 且说明一致：{t1}"
    );

    // ② 篡改 mans.lock → D12 error E-DOCTOR-PKG、exit 1（`pkg verify` 失败）。
    std::fs::write(dir.join("mans.lock"), "# tampered\n").expect("改 mans.lock");
    let (c2, j2, _) = run(&["doctor", "--json"]);
    assert_eq!(c2, Some(1), "lock 不一致 doctor 应 exit 1：{j2}");
    assert!(
        j2.contains("\"id\":\"D12\",\"status\":\"error\",\"code\":\"E-DOCTOR-PKG\"")
            && j2.contains("pkg verify"),
        "D12 应 error E-DOCTOR-PKG 且提到 pkg verify：{j2}"
    );
    let (c2t, t2, _) = run(&["doctor"]);
    assert_eq!(c2t, Some(1), "文本 doctor 应 exit 1");
    assert!(
        t2.contains("[FAIL] D12") && t2.contains("1 errors"),
        "文本应 [FAIL] D12 且 1 errors：{t2}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 369 轮：**`lanc new` 脚手架 → `lanc build` → `lanc run` 端到端**（用户旅程/打包验收面）——此前只有
/// `new hello` 生成 mans.toml 的检查（checks.rs）与 `pkg`/`build` 各自单测；「新建项目 → 构建成功产出 target/<name>.exe
/// → 运行返回程序退出码」整条链未端到端覆盖。`MAN_HOME` 隔离到临时目录。
#[test]
fn lanc_new_project_build_run_end_to_end() {
    let dir = std::env::temp_dir().join(format!("lanc-proj-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时 cwd");
    let home = dir.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let run = |cwd: &std::path::Path, args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // ① lanc new demo：生成 mans.toml + src/main.man。
    let (c1, o1, e1) = run(&dir, &["new", "demo"]);
    assert_eq!(c1, Some(0), "`lanc new demo` 应 exit 0：out={o1} err={e1}");
    let proj = dir.join("demo");
    assert!(proj.join("mans.toml").is_file(), "应生成 demo/mans.toml");
    let manifest = std::fs::read_to_string(proj.join("mans.toml")).expect("读 mans.toml");
    assert!(
        manifest.contains("name") && manifest.contains("demo") && manifest.contains("0.1.0"),
        "mans.toml 应含包名 demo / 版本 0.1.0：{manifest}"
    );
    let main_man = proj.join("src").join("main.man");
    assert!(main_man.is_file(), "应生成 demo/src/main.man");
    let main_text = std::fs::read_to_string(&main_man).expect("读 main.man");
    assert!(
        main_text.contains("fn main() i64") && main_text.contains("return 0"),
        "main.man 应是可运行的最小 main：{main_text}"
    );

    // ② 项目内 lanc build：产出 demo/target/demo（Windows 为 demo.exe）。
    // A-02（Linux full）：宿主产物名按平台取——Windows `demo.exe`，Linux `demo`。
    let exe_name = if cfg!(windows) { "demo.exe" } else { "demo" };
    let (c2, o2, e2) = run(&proj, &["build"]);
    assert_eq!(
        c2,
        Some(0),
        "`lanc build`（项目内）应 exit 0：out={o2} err={e2}"
    );
    let exe = proj.join("target").join(exe_name);
    assert!(exe.is_file(), "应产出 demo/target/{exe_name}：out={o2}");
    assert!(
        o2.contains("已构建") && o2.contains(exe_name),
        "build 输出应说明已构建到 {exe_name}：{o2}"
    );

    // ③ 项目内 lanc run：exit 0（main 返回 0）。
    let (c3, o3, e3) = run(&proj, &["run"]);
    assert_eq!(
        c3,
        Some(0),
        "`lanc run`（返回 0）应 exit 0：out={o3} err={e3}"
    );

    // ④ 改 main 返回 7 → 重新 run 应 exit 7（run 透传程序退出码）；build 重建成功。
    std::fs::write(&main_man, main_text.replace("return 0", "return 7")).expect("改 main.man");
    let (c4, o4, e4) = run(&proj, &["build"]);
    assert_eq!(
        c4,
        Some(0),
        "改源码后 `lanc build` 应 exit 0：out={o4} err={e4}"
    );
    let (c5, o5, e5) = run(&proj, &["run"]);
    assert_eq!(
        c5,
        Some(7),
        "`lanc run` 应透传程序退出码 7：out={o5} err={e5}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 373 轮：**单文件命令拒绝多个输入文件**（旧：静默「后者赢」，前面的文件被吞）——
/// `lanc --check a.man b.man` 旧只查 `b.man`（a 的诊断消失）；`lanc a.man b.man` / `--run` / `--emit-ir` /
/// `doc` / `fmt` / `edit` / `audit unsafe` 同样；现在 exit 2 + 点名多给的文件，不写任何东西；单文件路径不变。
#[test]
fn single_file_commands_reject_multiple_inputs() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-multi-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let a_src = "fn main() i64 {\n    let x: i64 = true\n    return 0\n}\n";
    let b_src = "fn main() i64 {\n    return nope\n}\n";
    let ok_src = "fn main() i64 {\n    return 0\n}\n";
    std::fs::write(cwd.join("a.man"), a_src).expect("写 a.man");
    std::fs::write(cwd.join("b.man"), b_src).expect("写 b.man");
    std::fs::write(cwd.join("ok.man"), ok_src).expect("写 ok.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 两个输入文件 → 一律 exit 2 +「只接受一个输入文件」+ 点名多给的文件。
    let cases: &[(&str, &[&str])] = &[
        ("lanc", &["--check", "a.man", "b.man"]),
        ("lanc", &["a.man", "b.man"]),
        ("lanc", &["--emit-ir", "a.man", "b.man"]),
        ("lanc", &["--run", "a.man", "b.man"]),
        ("doc", &["doc", "a.man", "b.man"]),
        ("fmt", &["fmt", "a.man", "b.man"]),
        ("fmt", &["fmt", "--check", "a.man", "b.man"]),
        ("edit", &["edit", "a.man", "b.man"]),
        ("audit", &["audit", "unsafe", "a.man", "b.man"]),
    ];
    for (who, args) in cases {
        let (code, _, err) = run(args);
        assert_eq!(code, Some(2), "[{who}] `{args:?}` 多输入应 exit 2：{err}");
        assert!(
            err.contains("只接受一个输入文件") && err.contains("b.man"),
            "[{who}] 应说明只接受一个输入文件并点名 b.man：{err}"
        );
        assert!(
            !err.contains("error["),
            "[{who}] 应在编译/执行前拒绝（不应先报诊断）：{err}"
        );
    }
    // 拒绝发生在任何写操作之前：a.man 未被 fmt/doc 改动、未生成 target/doc。
    assert_eq!(
        std::fs::read_to_string(cwd.join("a.man")).expect("读 a.man"),
        a_src,
        "多输入被拒时不得改动 a.man"
    );
    assert!(
        !cwd.join("target/doc").exists(),
        "doc 多输入被拒时不得生成 target/doc"
    );

    // ② 单文件路径不变：--check a.man → exit 1 + a 自己的诊断；--check ok.man → 0；audit unsafe ok.man → 0。
    let (code, _, err) = run(&["--check", "a.man"]);
    assert_eq!(code, Some(1), "--check a.man 应 exit 1：{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH"),
        "单文件 --check 应报 a.man 自己的诊断：{err}"
    );
    assert!(
        !err.contains("只接受一个输入文件"),
        "单文件不应报多输入：{err}"
    );
    let (code, _, err) = run(&["--check", "ok.man"]);
    assert_eq!(code, Some(0), "--check ok.man 应 exit 0：{err}");
    let (code, out, err) = run(&["audit", "unsafe", "ok.man"]);
    assert_eq!(code, Some(0), "audit unsafe ok.man 应 exit 0：{out}{err}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 375 轮：**顶层 `--help` 文档准确性**——单文件编译模式在 main.rs 支持的一批选项
/// （`--check`/`--diag-format`/`-g`/`--debug-info`/`--target`/`--hover`/`--hints`/`--image-base`/`--param-attrs`/`-O*`）
/// 此前不在 `lanc --help` 里（只写了 emit/run/loop-vec-width）；`--check` 是 LSP/CI 常用模式、`-g` 是 DAP 前置，
/// 用户只能翻源码。现在 `--help` 有「单文件选项」块，`--help` 与无参数用法文本一致。
#[test]
fn lanc_help_documents_single_file_flags() {
    let help = Command::new(lanc())
        .arg("--help")
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --help");
    assert_eq!(help.status.code(), Some(0), "--help 应 exit 0");
    let h = String::from_utf8_lossy(&help.stdout).to_string();
    assert!(
        h.contains("单文件选项"),
        "顶层 help 应有「单文件选项」块：{h}"
    );
    for flag in [
        "--check",
        "--diag-format",
        "--debug-info",
        "--target",
        "--hover",
        "--hints",
        "--image-base",
        "--param-attrs",
        "-O0..-O3|-Os",
    ] {
        assert!(h.contains(flag), "顶层 help 应说明单文件选项 `{flag}`：{h}");
    }
    assert!(
        h.contains("只诊断不产出") && h.contains("有诊断 exit 1"),
        "应说明 --check 语义与退出码：{h}"
    );
    // 无参数调用打印同一份用法（到 stderr）并 exit 2。
    let bare = Command::new(lanc())
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc（无参数）");
    assert_eq!(bare.status.code(), Some(2), "无参数应 exit 2");
    let u = String::from_utf8_lossy(&bare.stderr).to_string();
    assert!(
        u.contains("单文件选项") && u.contains("--diag-format"),
        "无参数用法应与 --help 同源（含单文件选项）：{u}"
    );
}

/// 第 384 轮：**单文件模式互斥**——`--check`/`--run`/`--emit-ir`/`--emit-mir`/`--emit-asm`/`--hover`/`--hints`
/// 同时给，旧代码静默忽略其中一个：`--check --run`（不跑，exit 0）、`--emit-ir --emit-mir`（只出 MIR）、
/// `--run --emit-ir`（不跑，只出 IR）、`--check --emit-ir`（两样都不做）、`--hover --hints`（什么都不出）、
/// `--check -o x`（不写文件）、`--at` 单独给（什么都不做）。现在一律 exit 2 + 说明；并保留单模式正常路径。
#[test]
fn lanc_compile_mode_conflicts_are_rejected() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-modes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(cwd.join("r7.man"), "fn main() i64 {\n    return 7\n}\n").expect("写 r7.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 模式互斥：exit 2 + 点名两个标志 +「不能一起用」，不产生任何产物。
    let cases: &[(&[&str], &[&str])] = &[
        (
            &["--check", "--run", "r7.man"],
            &["--check", "--run", "不能一起用"],
        ),
        (
            &["--run", "--emit-ir", "r7.man"],
            &["--run", "--emit-ir", "不能一起用"],
        ),
        (
            &["--run", "--emit-mir", "r7.man"],
            &["--run", "--emit-mir", "不能一起用"],
        ),
        (
            &["--run", "--emit-asm", "r7.man"],
            &["--run", "--emit-asm", "不能一起用"],
        ),
        (
            &["--emit-ir", "--emit-mir", "r7.man"],
            &["--emit-ir", "--emit-mir", "不能一起用"],
        ),
        (
            &["--emit-ir", "--emit-asm", "r7.man"],
            &["--emit-ir", "--emit-asm", "不能一起用"],
        ),
        (
            &["--check", "--emit-ir", "r7.man"],
            &["--check", "--emit-ir", "不能一起用"],
        ),
        (
            &["--check", "--emit-mir", "r7.man"],
            &["--check", "--emit-mir", "不能一起用"],
        ),
        (
            &["--hover", "--hints", "r7.man"],
            &["--hover", "--hints", "不能一起用"],
        ),
        (&["--at", "5", "r7.man"], &["--at", "--hover", "一起用"]),
        (&["--hover", "r7.man"], &["用法：lanc --hover --at"]),
        (
            &["--check", "-o", "x.exe", "r7.man"],
            &["--check", "-o", "不产出"],
        ),
        (
            &["--hints", "-o", "x.exe", "r7.man"],
            &["--hints", "-o", "不产出"],
        ),
        (
            &["--boot-image", "--hover", "r7.man"],
            &["--boot-image", "--hover", "不能和"],
        ),
    ];
    for (args, needles) in cases {
        let (code, out, err) = run(args);
        assert_eq!(code, Some(2), "`{args:?}` 应 exit 2：out={out} err={err}");
        for n in *needles {
            assert!(err.contains(n), "`{args:?}` stderr 应含 `{n}`：{err}");
        }
        assert!(out.is_empty(), "`{args:?}` 不应有 stdout：{out}");
    }
    for f in ["x.exe", "r7.s", "r7.exe"] {
        assert!(!cwd.join(f).exists(), "拒绝时不应写出 {f}");
    }

    // ①b help 说明互斥（文档准确性）：`--help` 含「互斥：」+ 各模式 + `-o`/`--at` 规则。
    let help = Command::new(lanc())
        .arg("--help")
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 --help");
    let h = String::from_utf8_lossy(&help.stdout).to_string();
    assert!(
        h.contains(
            "互斥：--check / --run / --emit-ir / --emit-mir / --emit-asm / --hover / --hints"
        ) && h.contains("-o 不能配 --check/--hover/--hints")
            && h.contains("--at 只配 --hover"),
        "help 应说明模式互斥与 -o/--at 规则：{h}"
    );

    // ② 单模式正常：--check 0；--run 透传 7；--emit-ir 出 IR；--emit-mir 出 MIR；--hover/--hints 0。
    let (code, out, err) = run(&["--check", "r7.man"]);
    assert_eq!(code, Some(0), "--check 应 exit 0：{out}{err}");
    let (code, out, err) = run(&["--run", "r7.man"]);
    assert_eq!(code, Some(7), "--run 应透传 7：{out}{err}");
    let (code, out, err) = run(&["--emit-ir", "r7.man"]);
    assert_eq!(code, Some(0), "--emit-ir 应 exit 0：{err}");
    assert!(
        out.contains("define") && out.contains("target triple"),
        "--emit-ir 应出 IR：{out}"
    );
    let (code, out, err) = run(&["--emit-mir", "r7.man"]);
    assert_eq!(code, Some(0), "--emit-mir 应 exit 0：{err}");
    assert!(
        out.contains("fn main()") && out.contains("const 7i64"),
        "--emit-mir 应出 MIR：{out}"
    );
    let (code, _, err) = run(&["--hover", "--at", "5", "r7.man"]);
    assert_eq!(code, Some(0), "--hover --at 应 exit 0：{err}");
    let (code, _, err) = run(&["--hints", "r7.man"]);
    assert_eq!(code, Some(0), "--hints 应 exit 0：{err}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 384 轮：**`--run -o <相对文件名>`** 旧 bug——`--run -o o7.exe` 已编出 `o7.exe`，却因 Windows
/// `Command::new("o7.exe")` 不搜 cwd 而报「错误：跑不了产物：program not found」exit 1；现 `-o` 相对路径转绝对
/// 再执行 → 透传程序退出码 7。`-o` 绝对路径/无 `-o` 行为不变。
#[test]
fn lanc_run_with_relative_output_path_runs_the_program() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-runout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(cwd.join("sub")).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(cwd.join("r7.man"), "fn main() i64 {\n    return 7\n}\n").expect("写 r7.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // ① 裸相对文件名（旧 bug）：应编出 o7.exe 并运行，透传 7。
    let (code, out, err) = run(&["--run", "-o", "o7.exe", "r7.man"]);
    assert_eq!(
        code,
        Some(7),
        "`--run -o o7.exe` 应运行并 exit 7：out={out} err={err}"
    );
    assert!(cwd.join("o7.exe").is_file(), "应写出 o7.exe");
    // ② 带目录的相对路径：同样运行并透传 7。
    let (code, _, err) = run(&["--run", "-o", "sub/o8.exe", "r7.man"]);
    assert_eq!(
        code,
        Some(7),
        "`--run -o sub/o8.exe` 应运行并 exit 7：{err}"
    );
    assert!(cwd.join("sub/o8.exe").is_file(), "应写出 sub/o8.exe");
    // ③ 绝对路径：透传 7。
    let abs = cwd.join("o9.exe");
    let (code, _, err) = run(&["--run", "-o", &abs.to_string_lossy(), "r7.man"]);
    assert_eq!(
        code,
        Some(7),
        "`--run -o <绝对路径>` 应运行并 exit 7：{err}"
    );
    assert!(abs.is_file(), "应写出绝对路径产物");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 385 轮：**单文件选项解析缺口**——未知选项旧被当输入文件：`--bogus r7.man` 报「只接受一个输入文件
/// （多给了 r7.man；已有 --bogus）」、`--bogus` 报「读不到 `--bogus`」、`-O9`/`-O` 同样；`-o`/`--target` 缺值
/// 旧被**静默忽略**（照常编译 exit 0）；`--loop-vec-width` 错值旧 exit 1。现均明确报错 exit 2。
#[test]
fn lanc_unknown_and_incomplete_options_are_rejected() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-opts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(cwd.join("r7.man"), "fn main() i64 {\n    return 7\n}\n").expect("写 r7.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    let cases: &[(&[&str], &[&str])] = &[
        (&["--bogus", "r7.man"], &["不认识的参数", "--bogus"]),
        (&["--bogus"], &["不认识的参数", "--bogus"]),
        (&["-x", "r7.man"], &["不认识的参数", "-x"]),
        (&["-O9", "r7.man"], &["不是合法优化级别", "-O9", "-O0"]),
        (&["-O", "r7.man"], &["不是合法优化级别", "-O"]),
        (&["r7.man", "--target"], &["`--target` 需要", "目标三元组"]),
        (
            &["--target", "--check", "r7.man"],
            &["`--target` 需要", "目标三元组"],
        ),
        (&["r7.man", "-o"], &["`-o` 需要", "输出路径"]),
        (&["r7.man", "-o", ""], &["`-o` 需要", "输出路径"]),
        (
            &["--loop-vec-width", "r7.man"],
            &["`--loop-vec-width` 需要", "整数或"],
        ),
    ];
    for (args, needles) in cases {
        let (code, out, err) = run(args);
        assert_eq!(code, Some(2), "`{args:?}` 应 exit 2：out={out} err={err}");
        for n in *needles {
            assert!(err.contains(n), "`{args:?}` stderr 应含 `{n}`：{err}");
        }
        assert!(out.is_empty(), "`{args:?}` 不应有 stdout：{out}");
    }
    // 拒绝时不留产物（cwd 只有源文件）。
    let names: Vec<String> = std::fs::read_dir(&cwd)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert!(
        names.iter().all(|n| n == "r7.man" || n == "manhome"),
        "拒绝后不应有额外产物：{names:?}"
    );

    // 正常路径仍可用：合法 -O / 显式 -o / 交叉 --check。
    let (code, _, err) = run(&["-O2", "-o", "ok.exe", "r7.man"]);
    assert_eq!(code, Some(0), "`-O2 -o ok.exe` 应 exit 0：{err}");
    assert!(cwd.join("ok.exe").is_file(), "应写出 ok.exe");
    let (code, _, err) = run(&["--check", "--target", "aarch64-unknown-none", "r7.man"]);
    assert_eq!(code, Some(0), "交叉 `--check` 应 exit 0：{err}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 385 轮：**`--run` 只跑宿主、非裸机产物**——旧代码 `--run --target aarch64-unknown-none` 实际按宿主编译
/// 并跑出宿主结果（exit 7，target 被静默忽略）；`--run --freestanding --target aarch64-unknown-none` 在 freestanding
/// 链接后直接 return（exit 0，没跑）。现在交叉目标/裸机一律 exit 2 明确拒绝；显式宿主 `--target` 与无 target 正常。
#[test]
fn lanc_run_with_cross_target_or_freestanding_is_rejected() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-runx-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(cwd.join("r7.man"), "fn main() i64 {\n    return 7\n}\n").expect("写 r7.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // ① 交叉目标 + --run（旧跑出宿主 exit 7）→ 明确拒绝。
    let (code, out, err) = run(&["--run", "--target", "aarch64-unknown-none", "r7.man"]);
    assert_eq!(
        code,
        Some(2),
        "`--run --target aarch64-unknown-none` 应 exit 2：out={out} err={err}"
    );
    assert!(
        err.contains("`--run` 只能跑宿主目标")
            && err.contains("aarch64-unknown-none")
            && err.contains("交叉目标"),
        "应说明 --run 只能跑宿主目标：{err}"
    );
    // ② freestanding 交叉（旧 exit 0 没跑）→ 拒绝。
    let (code, _, err) = run(&[
        "--run",
        "--freestanding",
        "--target",
        "aarch64-unknown-none",
        "r7.man",
    ]);
    assert_eq!(
        code,
        Some(2),
        "`--run --freestanding --target aarch64…` 应 exit 2：{err}"
    );
    assert!(
        err.contains("`--run` 不能跑裸机产物"),
        "应说明不能跑裸机产物：{err}"
    );
    // ③ x86_64 --freestanding + --run：保留既有「可启动镜像」拒绝。
    let (code, _, err) = run(&["--run", "--freestanding", "r7.man"]);
    assert_eq!(code, Some(2), "`--run --freestanding` 应 exit 2：{err}");
    assert!(
        err.contains("不能和可启动镜像一起用"),
        "应说明可启动镜像不可 --run：{err}"
    );
    // ④ 无 target 正常跑；显式宿主 target 也正常跑（透传 7）。
    let (code, _, err) = run(&["--run", "r7.man"]);
    assert_eq!(code, Some(7), "`--run` 应透传 7：{err}");
    let host = if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else {
        "x86_64-unknown-linux-gnu"
    };
    let (code, _, err) = run(&["--run", "--target", host, "r7.man"]);
    assert_eq!(code, Some(7), "`--run --target <宿主>` 应透传 7：{err}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 386 轮：**`lanc dap` 不接受参数**——旧 `dap --bogus`/`dap foo`/`dap --version` 被静默忽略并启动服务
/// （stdin 关闭时 exit 0，像把拼错的选项吞掉；与 353 修的 `lsp --bogus` 同类）；现明确 exit 2 + 点名参数。
/// `--help`/`-h` 仍只打印用法（exit 0，不启动服务）。
#[test]
fn lanc_dap_rejects_arguments_but_keeps_help() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-dapargs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc dap");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    for extra in ["--bogus", "foo", "--version", "-x"] {
        let (code, out, err) = run(&["dap", extra]);
        assert_eq!(
            code,
            Some(2),
            "`dap {extra}` 应 exit 2：out={out} err={err}"
        );
        assert!(
            err.contains("`dap` 不接受参数") && err.contains(extra) && err.contains("只有 --help"),
            "`dap {extra}` 应点名参数并说明只有 --help：{err}"
        );
        assert!(out.is_empty(), "`dap {extra}` 不应有 stdout：{out}");
    }
    // `--help` / `-h` 仍只打印用法（exit 0，不启动服务）。
    for flag in ["--help", "-h"] {
        let (code, out, err) = run(&["dap", flag]);
        assert_eq!(code, Some(0), "`dap {flag}` 应 exit 0：{err}");
        assert!(
            out.contains("用法：lanc dap")
                && out.contains("不启动服务")
                && out.contains("其它参数报错"),
            "`dap {flag}` 应打印用法并说明其它参数报错：{out}"
        );
        assert!(err.is_empty(), "`dap {flag}` 不应有 stderr：{err}");
    }
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 387 轮：**`lanc edit` 的 `--script`/`--keys` 冲突与缺值**——用法是 `--script <文件> | --keys <文件>`
/// （二选一）：旧代码同时给时**先跑脚本、再喂按键（两者都生效、无冲突提示；参数顺序无关）**；`edit f.man --script`/`--keys` 缺值被静默
/// 忽略 → 掉进交互模式报「需要真终端；脚本驱动请用 --script 或 --keys」（误导）。现均 exit 2 且不改文件。
#[test]
fn lanc_edit_script_and_keys_conflicts_and_missing_values() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-editargs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let man = cwd.join("e.man");
    let original = "fn main() i64 {\n    return 0\n}\n";
    std::fs::write(&man, original).expect("写 e.man");
    std::fs::write(cwd.join("s.txt"), "i X\n").expect("写脚本");
    // 按键：End → 'Z' → Ctrl-S（保存）
    std::fs::write(cwd.join("k.txt"), [0x1b, b'[', b'F', b'Z', 0x13]).expect("写按键");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc edit");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 两种顺序同时给 → exit 2 + 点名两个选项 +「不能一起用」，文件不变。
    for args in [
        ["edit", "--script", "s.txt", "--keys", "k.txt", "e.man"],
        ["edit", "--keys", "k.txt", "--script", "s.txt", "e.man"],
    ] {
        let (code, out, err) = run(&args);
        assert_eq!(code, Some(2), "`{args:?}` 应 exit 2：out={out} err={err}");
        assert!(
            err.contains("`--script` 和 `--keys` 不能一起用") && err.contains("二选一"),
            "应说明 --script/--keys 互斥：{err}"
        );
        assert!(out.is_empty(), "冲突时不应渲染屏幕：{out}");
        assert_eq!(
            std::fs::read_to_string(&man).expect("读 e.man"),
            original,
            "冲突时不应改文件"
        );
    }

    // ② 缺值 → exit 2 + 点名选项（不落进交互模式）。
    let (code, _, err) = run(&["edit", "e.man", "--script"]);
    assert_eq!(code, Some(2), "`edit e.man --script` 应 exit 2：{err}");
    assert!(
        err.contains("`--script` 需要一个命令文件路径"),
        "应说明 --script 缺值：{err}"
    );
    let (code, _, err) = run(&["edit", "e.man", "--keys"]);
    assert_eq!(code, Some(2), "`edit e.man --keys` 应 exit 2：{err}");
    assert!(
        err.contains("`--keys` 需要一个按键文件路径"),
        "应说明 --keys 缺值：{err}"
    );
    assert!(
        !err.contains("需要真终端"),
        "缺值不应掉进交互模式提示：{err}"
    );
    assert_eq!(
        std::fs::read_to_string(&man).expect("读 e.man"),
        original,
        "缺值拒绝时不应改文件"
    );

    // ③ 单独 --script / 单独 --keys 仍正常。
    let (code, _, err) = run(&["edit", "--script", "s.txt", "e.man"]);
    assert_eq!(code, Some(0), "`edit --script` 应 exit 0：{err}");
    let text = std::fs::read_to_string(&man).expect("读 e.man");
    assert!(
        text.starts_with("Xfn main()"),
        "脚本应把 X 插到开头：{text:?}"
    );
    std::fs::write(&man, original).expect("还原 e.man");
    let (code, out, err) = run(&["edit", "--keys", "k.txt", "e.man"]);
    assert_eq!(code, Some(0), "`edit --keys` 应 exit 0：{err}");
    let text = std::fs::read_to_string(&man).expect("读 e.man");
    assert!(text.contains('Z'), "按键应在末尾插入 Z：{text:?}");
    assert!(!out.is_empty(), "按键模式应渲染屏幕：{out}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 387 轮：**`lanc build`/`lanc run` 的非法优化级别**——旧 `build -O9` 把任意 `-O*` 透传给子 `lanc`，
/// 子进程报「不是合法优化级别」但 build 返回 exit **1**（用法错误应 exit 2，与 `lanc -O9`/`build --bogus` 不一致；
/// `-O` 同）。现在 build/run 自己校验 `-O0..-O3|-Os` → exit 2；合法 `-O2` 仍正常。
#[test]
fn lanc_build_and_run_invalid_opt_level_exit_2() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-buildopt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(cwd.join("src")).expect("建项目");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(
        cwd.join("mans.toml"),
        "[package]\nname = \"optproj\"\nversion = \"0.1.0\"\n",
    )
    .expect("写 mans.toml");
    std::fs::write(
        cwd.join("src/main.man"),
        "fn main() i64 {\n    return 0\n}\n",
    )
    .expect("写 main.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc build");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    for cmd in ["build", "run"] {
        for bad in ["-O9", "-O", "-Ofast"] {
            let (code, out, err) = run(&[cmd, bad]);
            assert_eq!(
                code,
                Some(2),
                "`{cmd} {bad}` 应 exit 2：out={out} err={err}"
            );
            assert!(
                err.contains("不是合法优化级别") && err.contains(bad),
                "`{cmd} {bad}` 应报非法优化级别：{err}"
            );
        }
    }
    // 合法 `-O2` 仍正常：build 产出 target/optproj、run 透传退出码 0。
    let (code, _, err) = run(&["build", "-O2"]);
    assert_eq!(code, Some(0), "`build -O2` 应 exit 0：{err}");
    let artifact = if cfg!(windows) {
        cwd.join("target/optproj.exe")
    } else {
        cwd.join("target/optproj")
    };
    assert!(
        artifact.is_file(),
        "build 应产出 target/optproj(.exe)：{artifact:?}"
    );
    let (code, _, err) = run(&["run", "-O2"]);
    assert_eq!(code, Some(0), "`run -O2` 应 exit 0：{err}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 388 轮：**`audit unsafe` 的未知选项**——旧把 `-…` 当文件名：`audit unsafe --bogus` →「读不到 `--bogus`」；
/// `audit unsafe --bogus d.man` →「只接受一个输入文件（多给了 `d.man`）」；`audit unsafe d.man --bogus` →
///「只接受一个输入文件（多给了 `--bogus`）」（和 385 的单文件选项同类）。现先校验 `-…` →「不认识选项」exit 2；
/// 多输入仍「只接受一个输入文件」；单文件/`--help` 正常。
#[test]
fn lanc_audit_unsafe_rejects_unknown_options() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-auditargs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(cwd.join("d.man"), "fn main() i64 {\n    return 0\n}\n").expect("写 d.man");
    std::fs::write(cwd.join("e.man"), "fn main() i64 {\n    return 0\n}\n").expect("写 e.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc audit");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let cases: &[&[&str]] = &[
        &["audit", "unsafe", "--bogus"],
        &["audit", "unsafe", "--bogus", "d.man"],
        &["audit", "unsafe", "d.man", "--bogus"],
        &["audit", "unsafe", "-x", "d.man"],
    ];
    for args in cases {
        let (code, out, err) = run(args);
        assert_eq!(code, Some(2), "`{args:?}` 应 exit 2：out={out} err={err}");
        assert!(
            err.contains("`lanc audit unsafe` 不认识选项")
                && (err.contains("--bogus") || err.contains("-x")),
            "`{args:?}` 应点名不认识的选项：{err}"
        );
        assert!(!err.contains("读不到"), "不应把选项当文件读：{err}");
        assert!(!out.contains("unsafe 审计"), "不应输出审计结果：{out}");
    }
    // 多输入仍拒绝（保留 373 行为，消息带「已有」）。
    let (code, _, err) = run(&["audit", "unsafe", "d.man", "e.man"]);
    assert_eq!(code, Some(2), "`audit unsafe d.man e.man` 应 exit 2：{err}");
    assert!(
        err.contains("只接受一个输入文件") && err.contains("e.man") && err.contains("已有 `d.man`"),
        "多输入应说明并点名：{err}"
    );
    // 单文件 / --help 正常。
    let (code, out, err) = run(&["audit", "unsafe", "d.man"]);
    assert_eq!(code, Some(0), "`audit unsafe d.man` 应 exit 0：{out}{err}");
    assert!(out.contains("unsafe 审计：d.man"), "应输出审计表：{out}");
    let (code, out, _) = run(&["audit", "unsafe", "--help"]);
    assert_eq!(code, Some(0), "`audit unsafe --help` 应 exit 0：{out}");
    assert!(
        out.contains("用法：lanc audit unsafe"),
        "--help 应打印用法：{out}"
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 391 轮：**手写 `mans.toml` 包名的路径穿越**——旧代码 `parse_manifest` 不校验包名：`name = "../evil"` 时
/// `lanc build` 把产物写到 `target/../evil.exe`（项目根、target 之外；实测输出「已构建 `../evil` →
/// …\proj\target\../evil.exe」）；`name = "a/b"`、`..`、绝对路径/前导 `-` 同理（`Path::join` 遇绝对路径直接覆盖）。
/// `lanc new` 有名字规则、但手写/外来 manifest 绕过。现解析入口统一校验（字母/数字/`_`/`-`，不以 `-` 开头）：
/// build/run → exit 2「包名 … 非法」且不建 target/不产出；pkg lock → exit 1 `E-PKG-TOML`；合法名字不变。
#[test]
fn lanc_manifest_name_path_traversal_is_rejected() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-pkgname-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(cwd.join("proj/src")).expect("建项目");
    std::fs::write(
        cwd.join("proj/src/main.man"),
        "fn main() i64 {\n    return 0\n}\n",
    )
    .expect("写 main.man");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let proj = cwd.join("proj");
    let abs_evil = cwd.join("abs_evil").to_string_lossy().replace('\\', "/");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&proj)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let toml_str = |v: &str| v.replace('\\', "\\\\").replace('"', "\\\"");
    let bad_names = [
        "../evil",
        "..",
        ".",
        "a/b",
        "a\\b",
        "-evil",
        "",
        "evil name",
        "evil.pkg",
        abs_evil.as_str(),
    ];
    for name in bad_names {
        std::fs::write(
            proj.join("mans.toml"),
            format!(
                "[package]\nname = \"{}\"\nversion = \"0.1.0\"\n",
                toml_str(name)
            ),
        )
        .expect("写 mans.toml");
        // build / run → exit 2 +「包名」+「非法」+ 点名；不建 target、不产出。
        for cmd in ["build", "run"] {
            let (code, out, err) = run(&[cmd]);
            assert_eq!(
                code,
                Some(2),
                "`{cmd}`（包名 `{name}`）应 exit 2：out={out} err={err}"
            );
            assert!(
                err.contains("包名")
                    && err.contains("非法")
                    && (err.contains(name) || err.contains(&toml_str(name))),
                "`{cmd}`（包名 `{name}`）应报包名非法并点名：{err}"
            );
            assert!(
                !proj.join("target").exists(),
                "拒绝时不应建 target/（name=`{name}`）"
            );
        }
        // pkg lock → exit 1 + E-PKG-TOML + 包名；不写 mans.lock。
        let (code, _, err) = run(&["pkg", "lock"]);
        assert_eq!(code, Some(1), "`pkg lock`（包名 `{name}`）应 exit 1：{err}");
        assert!(
            err.contains("E-PKG-TOML") && err.contains("包名") && err.contains("非法"),
            "`pkg lock`（包名 `{name}`）应报 E-PKG-TOML + 包名非法：{err}"
        );
        assert!(
            !proj.join("mans.lock").exists(),
            "拒绝时不应写 mans.lock（name=`{name}`）"
        );
    }
    // 旧代码会把产物写到项目根/绝对路径：这些位置必须不存在。
    for f in [
        cwd.join("evil.exe"),
        cwd.join("abs_evil.exe"),
        proj.join("evil.exe"),
    ] {
        assert!(!f.exists(), "不应产出到 `{}`（路径穿越）", f.display());
    }

    // 合法名字（含数字开头/大写/`_`/`-`；与 `lanc new` 规则一致）仍可 build / pkg lock。
    for name in ["demo", "a_b-2", "9x", "X"] {
        std::fs::write(
            proj.join("mans.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
        )
        .expect("写 mans.toml");
        let (code, _, err) = run(&["pkg", "lock"]);
        assert_eq!(
            code,
            Some(0),
            "`pkg lock`（合法包名 `{name}`）应 exit 0：{err}"
        );
        assert!(proj.join("mans.lock").is_file(), "合法包名应写 mans.lock");
    }
    std::fs::write(
        proj.join("mans.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .expect("写 mans.toml");
    let (code, _, err) = run(&["build"]);
    assert_eq!(code, Some(0), "`build`（合法包名 demo）应 exit 0：{err}");
    let artifact = if cfg!(windows) {
        proj.join("target/demo.exe")
    } else {
        proj.join("target/demo")
    };
    assert!(artifact.is_file(), "应在 target/ 下产出：{artifact:?}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 392 轮：**`lanc target list` 不再静默吞掉损坏的已装 target**——旧代码 `load(name)` 失败（target.toml
/// 缺失/垃圾/读不了）直接跳过：`targets/broken/target.toml` 是垃圾时 list 输出「除 host 外没有装其它 target」，
/// 像没装过（而 `target remove broken` 又能删）。现：损坏项逐个告警到 stderr（点名 + 原因 + remove 提示），
/// 合法已装 target 照常列出；仅当既无合法也无损坏时才打「没有装其它 target」；exit 仍 0。
#[test]
fn lanc_target_list_warns_on_corrupt_installed_target() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-tlist-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    let mh = cwd.join("mh");
    std::fs::create_dir_all(mh.join("targets/broken")).expect("建 broken target 目录");
    std::fs::create_dir_all(mh.join("targets/empty")).expect("建 empty target 目录");
    std::fs::create_dir_all(mh.join("targets/good")).expect("建 good target 目录");
    std::fs::write(mh.join("targets/broken/target.toml"), "garbage\n").expect("写坏 manifest");
    std::fs::write(
        mh.join("targets/good/target.toml"),
        "[target]\ntriple = \"demo-target\"\npointer_bits = 64\nhost = false\nsource = \"test\"\n",
    )
    .expect("写好 manifest");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &mh)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc target");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 混合：good 列出；broken/empty 报警；不出现「没有装其它 target」。
    let (code, out, err) = run(&["target", "list"]);
    assert_eq!(code, Some(0), "target list 应 exit 0：out={out} err={err}");
    assert!(
        out.contains("demo-target") && out.contains("installed"),
        "合法已装 target 应列出：{out}"
    );
    assert!(
        err.contains("警告：已装 target `broken`") && err.contains("target.toml"),
        "损坏的 broken 应告警：{err}"
    );
    assert!(
        err.contains("警告：已装 target `empty`") && err.contains("读不到 target.toml"),
        "缺 target.toml 的 empty 应告警：{err}"
    );
    assert!(!err.contains("`good`"), "合法 target 不应告警：{err}");
    assert!(
        !out.contains("没有装其它 target"),
        "有合法已装 target 时不应说没有装：{out}"
    );

    // ② 只有损坏项：不出现「没有装其它 target」，但有告警；host 仍列出。
    std::fs::remove_dir_all(mh.join("targets/good")).expect("移除 good");
    let (code, out, err) = run(&["target", "list"]);
    assert_eq!(
        code,
        Some(0),
        "target list（仅损坏）应 exit 0：out={out} err={err}"
    );
    assert!(
        out.contains("x86_64-pc-windows-msvc") || out.contains("builtin"),
        "host 应列出：{out}"
    );
    assert!(
        !out.contains("没有装其它 target"),
        "存在损坏项时不应说「没有装其它 target」：{out}"
    );
    assert!(
        err.contains("警告：已装 target `broken`") && err.contains("警告：已装 target `empty`"),
        "两个损坏项都应告警：{err}"
    );

    // ③ remove 清理后：无告警、恢复「没有装其它 target」。
    let (code, _, err) = run(&["target", "remove", "broken"]);
    assert_eq!(code, Some(0), "remove broken 应 exit 0：{err}");
    let (code, _, err) = run(&["target", "remove", "empty"]);
    assert_eq!(code, Some(0), "remove empty 应 exit 0：{err}");
    let (code, out, err) = run(&["target", "list"]);
    assert_eq!(code, Some(0), "清空后 list 应 exit 0：out={out} err={err}");
    assert!(err.is_empty(), "清理后不应再有告警：{err}");
    assert!(
        out.contains("没有装其它 target"),
        "无已装/损坏项时应恢复「没有装其它 target」：{out}"
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 393 轮：**`lanc edit` 读不了文件时不得静默当空文件（数据丢失）**——旧 `read_to_string(&file).unwrap_or_default()`：
/// 非 UTF-8 文件（实测 5 字节 `FF FE 61 62 0A`）+ `--keys`（End→Z→Ctrl-S）→ exit 0，**原文件被覆盖成 1 字节 `Z`**；
/// 目录当 `<file>` 也先被当空缓冲再在保存时报「写不了」。现：只有 NotFound 才当新文件；其它读错（非 UTF-8/权限/目录）
/// → exit 2 +「读不了 `<file>`」，**不覆盖原文件**；新文件（NotFound）仍可创建。
#[test]
fn lanc_edit_rejects_unreadable_or_non_utf8_file_without_overwriting() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-editread-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let bad_bytes: &[u8] = &[0xFF, 0xFE, b'a', b'b', b'\n'];
    std::fs::write(cwd.join("bad.man"), bad_bytes).expect("写非 UTF-8 文件");
    std::fs::write(cwd.join("s.txt"), "i X\n").expect("写脚本");
    // 按键：End → 'Z' → Ctrl-S（保存）
    std::fs::write(cwd.join("k.txt"), [0x1b, b'[', b'F', b'Z', 0x13]).expect("写按键");
    std::fs::create_dir_all(cwd.join("adir")).expect("建目录");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc edit");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // ① --keys 模式：非 UTF-8 → exit 2 +「读不了」；原字节**不变**（旧代码会变 1 字节 Z）。
    let (code, out, err) = run(&["edit", "--keys", "k.txt", "bad.man"]);
    assert_eq!(
        code,
        Some(2),
        "`edit --keys`（非 UTF-8 文件）应 exit 2：out={out} err={err}"
    );
    assert!(
        err.contains("读不了") && err.contains("bad.man"),
        "应说明读不了并点名文件：{err}"
    );
    assert!(out.is_empty(), "拒绝时不应渲染屏幕：{out}");
    assert_eq!(
        std::fs::read(cwd.join("bad.man")).expect("读 bad.man"),
        bad_bytes,
        "拒绝时不得改动原文件（旧代码会覆盖成 Z）"
    );
    // ② --script 模式：同样拒绝且不改文件。
    let (code, _, err) = run(&["edit", "--script", "s.txt", "bad.man"]);
    assert_eq!(
        code,
        Some(2),
        "`edit --script`（非 UTF-8 文件）应 exit 2：{err}"
    );
    assert!(
        err.contains("读不了") && err.contains("bad.man"),
        "应说明读不了：{err}"
    );
    assert_eq!(
        std::fs::read(cwd.join("bad.man")).expect("读 bad.man"),
        bad_bytes,
        "脚本模式拒绝时也不得改动原文件"
    );
    // ③ 目录当输入文件 → exit 2 +「读不了」，不静默当空文件。
    let (code, _, err) = run(&["edit", "--script", "s.txt", "adir"]);
    assert_eq!(code, Some(2), "`edit`（目录当文件）应 exit 2：{err}");
    assert!(
        err.contains("读不了") && err.contains("adir"),
        "应说明读不了目录：{err}"
    );
    assert!(cwd.join("adir").is_dir(), "目录不应被当文件覆盖");
    // ④ 文件不存在（NotFound）仍当新文件：--keys 保存后创建 `newfile.man`。
    let (code, out, err) = run(&["edit", "--keys", "k.txt", "newfile.man"]);
    assert_eq!(code, Some(0), "`edit` 新文件应 exit 0：out={out} err={err}");
    let text = std::fs::read_to_string(cwd.join("newfile.man")).expect("读 newfile.man");
    assert_eq!(text, "Z", "新文件按键 End→Z→保存应得 `Z`：{text:?}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 394 轮：**`lanc doc` 的 `--out` 缺值/空值 + `--format md --out` 冲突**——旧代码：`doc f.man --out` 缺值被静默
/// 忽略、照常写默认 target/doc 并 exit 0；`--out --format md` 把 `--format` 当目录、`md` 当输入（报「多给了 d.man；
/// 已有 md」）；`--format md --out outmd` 把 `--out` 静默忽略（只打 stdout、不写 outmd）。现均 exit 2 明确报错；
/// 单独 `--format md`（stdout）、`--out`（html 文件）、默认（target/doc）均保持。
#[test]
fn lanc_doc_out_and_md_conflicts() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-docargs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(
        cwd.join("d.man"),
        "/// 一个点。\nstruct Point {\n    x: i32,\n    y: i32,\n}\n",
    )
    .expect("写 d.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc doc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① --out 缺值 / 空 / 以 `-` 开头 → exit 2 +「`--out` 需要一个输出目录」；不建 target/doc。
    for args in [
        &["doc", "d.man", "--out"][..],
        &["doc", "--out", "", "d.man"][..],
        &["doc", "--out", "--format", "md", "d.man"][..],
    ] {
        let (code, out, err) = run(args);
        assert_eq!(code, Some(2), "`{args:?}` 应 exit 2：out={out} err={err}");
        assert!(
            err.contains("`--out` 需要一个输出目录"),
            "`{args:?}` 应说明 --out 缺值：{err}"
        );
        assert!(!err.contains("只接受一个输入文件"), "不应误报多输入：{err}");
        assert!(!cwd.join("target/doc").exists(), "拒绝时不应建 target/doc");
    }

    // ② --format md + --out → 明确冲突（旧代码静默忽略 --out）；不写文件、stdout 空。
    let (code, out, err) = run(&["doc", "--format", "md", "--out", "outmd", "d.man"]);
    assert_eq!(code, Some(2), "md+out 应 exit 2：out={out} err={err}");
    assert!(
        err.contains("`--format md`") && err.contains("不能和 `--out` 一起用"),
        "应说明 md 与 --out 冲突：{err}"
    );
    assert!(out.is_empty(), "冲突时不应打 markdown：{out}");
    assert!(!cwd.join("outmd").exists(), "冲突时不应写 outmd");

    // ③ 正常路径：--format md → stdout markdown；--out → html 文件；默认 → target/doc。
    let (code, out, err) = run(&["doc", "--format", "md", "d.man"]);
    assert_eq!(code, Some(0), "`doc --format md` 应 exit 0：{err}");
    assert!(
        out.contains("# d") && out.contains("一个点。"),
        "应打 markdown：{out}"
    );
    let outdir = cwd.join("outdir");
    let (code, _, err) = run(&["doc", "--out", &outdir.to_string_lossy(), "d.man"]);
    assert_eq!(code, Some(0), "`doc --out` 应 exit 0：{err}");
    assert!(
        outdir.join("d/index.html").is_file(),
        "应写 outdir/d/index.html"
    );
    assert!(
        outdir.join("d/search-index.json").is_file(),
        "应写 search-index.json"
    );
    let (code, _, err) = run(&["doc", "d.man"]);
    assert_eq!(code, Some(0), "默认 `doc` 应 exit 0：{err}");
    assert!(
        cwd.join("target/doc/d/index.html").is_file(),
        "默认应写 target/doc/d/index.html"
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 395 轮：**`lanc run --freestanding` 在构建前就拒绝**——旧代码先构建（stdout 打印「启动镜像：…」、
/// 写出 `target/<name>.exe`）再报「`--freestanding` 的产物是裸机镜像（`<name>`），宿主机跑不了」exit 2：
/// 非法组合仍产生构建副作用。现与 `run --target <交叉>` 一致：locate/构建之前 exit 2，不建 target/、无 stdout；
/// `build --freestanding` 仍正常出镜像；普通 `run` 仍透传退出码。
#[test]
fn lanc_run_freestanding_rejected_before_build() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-runfs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(cwd.join("src")).expect("建项目");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(
        cwd.join("mans.toml"),
        "[package]\nname = \"fsproj\"\nversion = \"0.1.0\"\n",
    )
    .expect("写 mans.toml");
    std::fs::write(
        cwd.join("src/main.man"),
        "fn main() i64 {\n    return 3\n}\n",
    )
    .expect("写 main.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① run --freestanding → 构建前拒绝：exit 2 + 说明；无 stdout（旧代码会打印「启动镜像：…」）；不建 target/。
    let (code, out, err) = run(&["run", "--freestanding"]);
    assert_eq!(
        code,
        Some(2),
        "`run --freestanding` 应 exit 2：out={out} err={err}"
    );
    assert!(
        err.contains("`lanc run --freestanding` 不能在本机跑裸机产物")
            && err.contains("QEMU/目标机")
            && err.contains("lanc build --freestanding"),
        "应说明不能本机跑裸机产物并给替代：{err}"
    );
    assert!(out.is_empty(), "拒绝时不应先构建打印启动镜像：{out}");
    assert!(
        !cwd.join("target").exists(),
        "拒绝时不应建 target/（旧代码会写出 target/fsproj.exe）"
    );

    // ② 交叉目标 + freestanding：沿用交叉目标拒绝文案，同样不构建。
    let (code, out, err) = run(&["run", "--target", "aarch64-unknown-none", "--freestanding"]);
    assert_eq!(
        code,
        Some(2),
        "交叉+freestanding 应 exit 2：out={out} err={err}"
    );
    assert!(
        err.contains("不能在本机执行") && err.contains("aarch64-unknown-none"),
        "应报交叉目标不能本机执行：{err}"
    );
    assert!(!cwd.join("target").exists(), "交叉拒绝时不应建 target/");

    // ③ build --freestanding 仍正常出镜像（不受影响）；**产物是 `.elf`**（第 419 轮：`--freestanding` 无 `--target`
    //    时有效目标为 `x86_64-unknown-none`，旧代码按 host 命名成 `target/fsproj.exe`——可启动镜像冒充 .exe）。
    let (code, out, err) = run(&["build", "--freestanding"]);
    assert_eq!(
        code,
        Some(0),
        "`build --freestanding` 应 exit 0：out={out} err={err}"
    );
    assert!(
        out.contains("启动镜像") || out.contains("已构建"),
        "build 应正常输出：{out}"
    );
    assert!(
        cwd.join("target/fsproj.elf").is_file(),
        "build 应产出 target/fsproj.elf（第 419 轮：不再是 .exe）"
    );
    assert!(
        !cwd.join("target/fsproj.exe").exists(),
        "不应再产出 target/fsproj.exe（可启动镜像冒充 .exe）"
    );

    // ④ 普通 run 仍透传退出码 3。
    let (code, _, err) = run(&["run"]);
    assert_eq!(code, Some(3), "普通 `run` 应透传 3：{err}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 397 轮：**`--emit-ir` / `--emit-mir` 尊重 `-o`**——旧代码 `-o` 被静默忽略：`--emit-ir -o out.ll` 仍把 IR
/// 打 stdout、不写 out.ll；`-o sub/missing/out.ll` 也 exit 0 无报错（usage 是 `[-o 输出]`，`--emit-asm -o` 会写
/// 文件并打印路径，口径不一致）。现：无 `-o` 仍打 stdout；有 `-o` 写入该文件并打印路径；写不了 → exit 1。
#[test]
fn lanc_emit_ir_mir_honor_output_path() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-emito-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    std::fs::write(cwd.join("r7.man"), "fn main() i64 {\n    return 7\n}\n").expect("写 r7.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① --emit-ir -o out.ll：写文件 + stdout 打印路径（不再把 IR 打到 stdout）。
    let (code, out, err) = run(&["--emit-ir", "-o", "out.ll", "r7.man"]);
    assert_eq!(code, Some(0), "`--emit-ir -o out.ll` 应 exit 0：err={err}");
    assert!(out.contains("out.ll"), "应打印输出路径：{out}");
    assert!(
        !out.contains("target datalayout"),
        "有 -o 时不应把 IR 打到 stdout：{out}"
    );
    let ir = std::fs::read_to_string(cwd.join("out.ll")).expect("应写 out.ll");
    assert!(
        ir.contains("target triple") && ir.contains("define"),
        "out.ll 应是 IR：{ir}"
    );
    assert!(err.is_empty(), "正常写文件不应有 stderr：{err}");

    // ② --emit-mir -o out.mir：写文件 + 打印路径。
    let (code, out, err) = run(&["--emit-mir", "-o", "out.mir", "r7.man"]);
    assert_eq!(
        code,
        Some(0),
        "`--emit-mir -o out.mir` 应 exit 0：err={err}"
    );
    assert!(
        out.contains("out.mir") && !out.contains("fn main()"),
        "应只打印路径：{out}"
    );
    let mir = std::fs::read_to_string(cwd.join("out.mir")).expect("应写 out.mir");
    assert!(
        mir.contains("fn main()") && mir.contains("const 7i64"),
        "out.mir 应是 MIR：{mir}"
    );

    // ③ 无 -o：仍打 stdout（既有行为），不写默认文件。
    let (code, out, err) = run(&["--emit-ir", "r7.man"]);
    assert_eq!(code, Some(0), "`--emit-ir`（无 -o）应 exit 0：{err}");
    assert!(
        out.contains("target datalayout"),
        "无 -o 应打 stdout：{out}"
    );
    assert!(!cwd.join("sub").exists(), "无 -o 不应建目录");
    let (code, out, err) = run(&["--emit-mir", "r7.man"]);
    assert_eq!(code, Some(0), "`--emit-mir`（无 -o）应 exit 0：{err}");
    assert!(
        out.contains("fn main()") && out.contains("const 7i64"),
        "无 -o 应打 stdout：{out}"
    );

    // ④ 写不了（父目录不存在）→ exit 1 + 「写不了」；旧代码 exit 0 且不写。
    let (code, out, err) = run(&["--emit-ir", "-o", "sub/missing/out.ll", "r7.man"]);
    assert_eq!(
        code,
        Some(1),
        "`-o sub/missing/out.ll` 应 exit 1：out={out} err={err}"
    );
    assert!(
        err.contains("写不了") && err.contains("sub/missing/out.ll"),
        "应说明写不了并点名路径：{err}"
    );
    assert!(
        !out.contains("target datalayout"),
        "写失败不应把 IR 打 stdout：{out}"
    );

    // ⑤ --emit-asm -o 既有行为不变（写 asmo.s 并打印路径）。
    let (code, out, err) = run(&["--emit-asm", "-o", "asmo", "r7.man"]);
    assert_eq!(code, Some(0), "`--emit-asm -o asmo` 应 exit 0：{err}");
    assert!(cwd.join("asmo.s").is_file(), "应写 asmo.s");
    assert!(out.contains("asmo.s"), "应打印 asmo.s 路径：{out}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 399 轮：**`build`/`run` 在解析层校验 `--target` 值与 `--overflow-checks`**——旧：`build --target -O2` /
/// `--target --check` 把 `-O2`/`--check` 当 triple 传子 lanc → 子报「`--target` 需要一个目标三元组」但 build 返回
/// **exit 1**；`run --target -O2` 甚至被当交叉目标报「不能在本机执行」；`build/run --overflow-checks=bogus`（及空格
/// 形式）透传子进程 → 子报「只接受 on 或 off」但 exit 1（用法错应 2）。现解析层校验 → exit 2、不 spawn 子进程；
/// 合法 `--target aarch64-unknown-none --freestanding` 与 `--overflow-checks=off/on` 仍正常。
#[test]
fn lanc_build_and_run_validate_target_and_overflow_checks() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-bopt2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(cwd.join("src")).expect("建项目");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    std::fs::write(
        cwd.join("mans.toml"),
        "[package]\nname = \"bopt2\"\nversion = \"0.1.0\"\n",
    )
    .expect("写 mans.toml");
    std::fs::write(
        cwd.join("src/main.man"),
        "fn main() i64 {\n    return 0\n}\n",
    )
    .expect("写 main.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① --target 值以 `-` 开头（缺值/被下一个选项占用）→ 解析层拒绝 exit 2 +「需要一个 triple」；不建 target/。
    for args in [
        &["build", "--target", "-O2"][..],
        &["build", "--target", "--check"][..],
        &["run", "--target", "-O2"][..],
        &["run", "--target", "--check"][..],
    ] {
        let (code, out, err) = run(args);
        assert_eq!(code, Some(2), "`{args:?}` 应 exit 2：out={out} err={err}");
        assert!(
            err.contains("`--target` 需要一个 triple") && err.contains("x86_64-unknown-none"),
            "`{args:?}` 应说明 --target 缺合法 triple：{err}"
        );
        assert!(!err.contains("不能在本机执行"), "不应误报交叉目标：{err}");
        assert!(
            !cwd.join("target").exists(),
            "拒绝时不应建 target/（{args:?}）"
        );
    }

    // ② --overflow-checks 非法值（= 与空格两种写法、build 与 run）→ exit 2 +「只接受 on 或 off」；不构建。
    for args in [
        &["build", "--overflow-checks=bogus"][..],
        &["build", "--overflow-checks", "bogus"][..],
        &["run", "--overflow-checks=bogus"][..],
        &["run", "--overflow-checks", "bogus"][..],
    ] {
        let (code, out, err) = run(args);
        assert_eq!(code, Some(2), "`{args:?}` 应 exit 2：out={out} err={err}");
        assert!(
            err.contains("`--overflow-checks` 只接受 `on` 或 `off`"),
            "`{args:?}` 应说明 overflow-checks 非法：{err}"
        );
        assert!(
            !cwd.join("target").exists(),
            "拒绝时不应建 target/（{args:?}）"
        );
    }

    // ③ 合法值仍正常：--overflow-checks=off / 空格 on / 交叉 target+freestanding / 普通 run。
    let (code, _, err) = run(&["build", "--overflow-checks=off"]);
    assert_eq!(
        code,
        Some(0),
        "`build --overflow-checks=off` 应 exit 0：{err}"
    );
    let art = if cfg!(windows) {
        cwd.join("target/bopt2.exe")
    } else {
        cwd.join("target/bopt2")
    };
    assert!(art.is_file(), "应产出 {art:?}");
    let (code, _, err) = run(&["build", "--overflow-checks", "on"]);
    assert_eq!(
        code,
        Some(0),
        "`build --overflow-checks on` 应 exit 0：{err}"
    );
    let (code, _, err) = run(&["run", "--overflow-checks=off"]);
    assert_eq!(
        code,
        Some(0),
        "`run --overflow-checks=off` 应 exit 0：{err}"
    );
    let (code, _, err) = run(&[
        "build",
        "--target",
        "aarch64-unknown-none",
        "--freestanding",
    ]);
    assert_eq!(
        code,
        Some(0),
        "`build --target aarch64-unknown-none --freestanding` 应 exit 0：{err}"
    );
    assert!(cwd.join("target/bopt2.elf").is_file(), "应产出 bopt2.elf");
    let (code, _, err) = run(&["run"]);
    assert_eq!(code, Some(0), "普通 `run` 应 exit 0：{err}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 400 轮：**`lanc new` 生成的项目必须自洽（doctor 绿）**——旧 `lanc new` 不写 `mans.lock`：
/// 新建项目立刻跑 `lanc doctor` → D12 FAIL（`pkg verify` 报 E-PKG-LOCK「mans.lock 与当前依赖树不一致，
/// 请重跑 pkg lock」）exit 1，出厂即不自洽。现在 `new` 同时写 0 依赖 `mans.lock`（与 `pkg lock` 输出逐字节
/// 一致）：`doctor` exit 0 + D12 [ok]「mans.toml / mans.lock 一致」；`pkg verify` 0；`pkg lock` 幂等不改内容。
#[test]
fn lanc_new_project_is_doctor_green_and_locked() {
    let dir = std::env::temp_dir().join(format!("lanc-new-doctor-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时 cwd");
    let home = dir.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let run = |cwd: &std::path::Path, args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 新建：exit 0；输出提到 mans.lock；目录里真有 mans.lock（0 依赖，含 lock 头、无 [[package]]）。
    let (code, out, err) = run(&dir, &["new", "probe"]);
    assert_eq!(
        code,
        Some(0),
        "`lanc new probe` 应 exit 0：out={out} err={err}"
    );
    assert!(out.contains("mans.lock"), "new 输出应列出 mans.lock：{out}");
    let proj = dir.join("probe");
    let lock = proj.join("mans.lock");
    assert!(lock.is_file(), "`lanc new` 应生成 probe/mans.lock");
    let lock_text = std::fs::read_to_string(&lock).expect("读 mans.lock");
    assert!(
        lock_text.contains("由 `lanc pkg lock` 生成") && !lock_text.contains("[[package]]"),
        "新项目 mans.lock 应是 0 依赖 lock：{lock_text:?}"
    );

    // ② 新建项目跑 doctor：exit 0、D12 [ok]「mans.toml / mans.lock 一致」、无 E-PKG-LOCK（旧代码 exit 1 + D12 FAIL）。
    let (code, out, err) = run(&proj, &["doctor"]);
    assert_eq!(
        code,
        Some(0),
        "新项目 `doctor` 应 exit 0：out={out} err={err}"
    );
    assert!(
        out.contains("[ok]") && out.contains("D12") && out.contains("mans.toml / mans.lock 一致"),
        "D12 应 [ok] 一致：{out}"
    );
    assert!(
        !out.contains("E-PKG-LOCK") && !out.contains("E-DOCTOR-PKG"),
        "不应有 D12 错误：{out}"
    );

    // ③ pkg verify 通过；pkg lock 幂等（不改 mans.lock 字节）。
    let (code, _, err) = run(&proj, &["pkg", "verify"]);
    assert_eq!(code, Some(0), "新项目 `pkg verify` 应 exit 0：{err}");
    let (code, out, err) = run(&proj, &["pkg", "lock"]);
    assert_eq!(code, Some(0), "`pkg lock` 应 exit 0：out={out} err={err}");
    assert!(out.contains("0 个依赖"), "应写 0 个依赖：{out}");
    let lock_after = std::fs::read_to_string(&lock).expect("读 mans.lock");
    assert_eq!(
        lock_after, lock_text,
        "`pkg lock` 后 mans.lock 应逐字节不变（幂等）"
    );
    let (code, _, err) = run(&proj, &["pkg", "verify"]);
    assert_eq!(code, Some(0), "重 lock 后 `pkg verify` 应 exit 0：{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 401 轮：**`mans.toml` 重复键/重复表不得静默「后者赢」**——旧 `parse_manifest` 用 `BTreeMap`/`Option` 直接
/// 覆盖：`[package]` 里 `name` 写两遍取后者；`[dependencies]` 里 `libx` 写两遍取后者（误写/粘贴重复会悄悄用错
/// 依赖路径）；`[package]` 段重复、内联表 `path` 重复同样被吞。TOML 不允许重复键/重复表 → 现在明确 `E-PKG-TOML`：
/// `pkg lock` exit 1、`build` exit 2；正常清单与合法依赖不受影响。
#[test]
fn lanc_manifest_duplicate_keys_are_rejected() {
    let root = std::env::temp_dir().join(format!("lanc-dupkeys-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("app/src")).expect("建 app");
    std::fs::create_dir_all(root.join("one/src")).expect("建 one");
    std::fs::create_dir_all(root.join("two/src")).expect("建 two");
    let home = root.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    for (d, n) in [("app", "app"), ("one", "one"), ("two", "two")] {
        std::fs::write(
            root.join(d).join("src/main.man"),
            "fn main() i64 {\n    return 0\n}\n",
        )
        .expect("写 main.man");
        if d != "app" {
            std::fs::write(
                root.join(d).join("mans.toml"),
                format!("[package]\nname = \"{n}\"\nversion = \"0.1.0\"\n"),
            )
            .expect("写依赖 mans.toml");
        }
    }
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(root.join("app"))
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let write_manifest = |text: &str| {
        std::fs::write(root.join("app/mans.toml"), text).expect("写 mans.toml");
        let _ = std::fs::remove_file(root.join("app/mans.lock"));
    };

    // ① [package] 里 name 写两遍（旧：后者赢，lock exit 0）→ E-PKG-TOML exit 1；build exit 2。
    write_manifest("[package]\nname = \"app\"\nname = \"other\"\nversion = \"0.1.0\"\n");
    let (code, _, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(1), "重复 name 应 exit 1：{err}");
    assert!(
        err.contains("E-PKG-TOML") && err.contains("`name` 重复") && err.contains("不允许重复键"),
        "应报 E-PKG-TOML / name 重复：{err}"
    );
    let (code, _, err) = run(&["build"]);
    assert_eq!(code, Some(2), "重复 name 的 build 应 exit 2：{err}");
    assert!(
        err.contains("`name` 重复") && err.contains("不允许重复键"),
        "build 应报 name 重复（build 文案不带诊断码）：{err}"
    );
    assert!(
        !root.join("app/mans.lock").exists(),
        "拒绝时不应写 mans.lock"
    );

    // ② version 重复 → 拒绝。
    write_manifest("[package]\nname = \"app\"\nversion = \"0.1.0\"\nversion = \"0.2.0\"\n");
    let (code, _, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(1), "重复 version 应 exit 1：{err}");
    assert!(err.contains("`version` 重复"), "应报 version 重复：{err}");

    // ③ 依赖键重复（libx 写两遍，两个路径都真实存在）→ 拒绝；旧代码会静默用 ../two。
    write_manifest(
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nlibx = { path = \"../one\" }\nlibx = { path = \"../two\" }\n",
    );
    let (code, _, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(1), "重复依赖键应 exit 1：{err}");
    assert!(
        err.contains("E-PKG-TOML") && err.contains("依赖 `libx` 重复"),
        "应报依赖 libx 重复：{err}"
    );

    // ④ 内联表里 path 重复 → 拒绝。
    write_manifest(
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nlibx = { path = \"../one\", path = \"../two\" }\n",
    );
    let (code, _, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(1), "内联表 path 重复应 exit 1：{err}");
    assert!(err.contains("`path` 重复"), "应报内联表 path 重复：{err}");

    // ⑤ [package] 段重复（例如粘贴了两遍）→ 拒绝。
    write_manifest(
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
    );
    let (code, _, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(1), "重复 [package] 段应 exit 1：{err}");
    assert!(
        err.contains("`[package]` 段重复"),
        "应报 [package] 段重复：{err}"
    );

    // ⑥ 正常清单（单个 [package] + 一个依赖）→ lock/verify 正常，lock 用 ../one。
    write_manifest(
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\none = { path = \"../one\" }\n",
    );
    let (code, out, err) = run(&["pkg", "lock"]);
    assert_eq!(
        code,
        Some(0),
        "正常清单 lock 应 exit 0：out={out} err={err}"
    );
    assert!(out.contains("1 个依赖"), "应写 1 个依赖：{out}");
    let lock = std::fs::read_to_string(root.join("app/mans.lock")).expect("读 mans.lock");
    assert!(
        lock.contains("name = \"one\"") && lock.contains("source = \"path+../one\""),
        "lock 应含依赖 one：{lock}"
    );
    let (code, _, err) = run(&["pkg", "verify"]);
    assert_eq!(code, Some(0), "正常清单 verify 应 exit 0：{err}");
    let _ = std::fs::remove_dir_all(&root);
}

/// 第 403 轮：**死进程临时目录清扫（补 `lanc dap` / `lanc doctor` 的残留口）**——`lanc lsp` 早有 `man_lsp-<pid>`
/// 死 PID 清扫，但 `lanc dap` 的 `%TEMP%\lanc-dap-<pid>`（`.man` 源码启动编译目录）与 `man-dap-*-<pid>`（测试/
/// 工具临时目录）、`lanc doctor` 的 `lanc-doctor-smoke-<pid>` 在进程被强杀后从不回收。现在：dap 启动清
/// `lanc-dap-<pid>`/`man-dap-*-<pid>`，doctor 启动清 `lanc-doctor-smoke-<pid>`；**只删已死 PID 且非自己的目录**，
/// 活进程目录与无关目录不碰。
/// **第 425 轮更新**：跨命令统一清扫——任何真实子命令启动都会清所有已知模式的死 PID 残留，所以 doctor 也会
/// 清掉死 PID 的 `lanc-dap-*`/`man-dap-*`（旧只清自己的 smoke；某个命令很久不再运行时残留会一直留着）。
#[test]
fn lanc_dap_and_doctor_sweep_dead_temp_dirs() {
    let cwd = std::env::temp_dir().join(format!("lanc-sweep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    let tmp = cwd.join("tp");
    std::fs::create_dir_all(&tmp).expect("建临时 TEMP");
    let home = cwd.join("home");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let mypid = std::process::id();

    // 用**固定高位空 PID** 当「死进程」——此前用「刚退出的子进程 PID」在并行满负载下会被其它测试的 `lanc`
    // 进程很快复用 → `pid_alive` 判活 → 清扫跳过 → 偶发 FAIL（404 实测一次）。高位 PID（近 u32::MAX）系统不会
    // 分配，OpenProcess 必然失败 = 稳定判死。
    let dead: u32 = 4_294_967_000;

    let mk = |name: &str| -> std::path::PathBuf {
        let p = tmp.join(name);
        std::fs::create_dir_all(&p).expect("建假残留目录");
        std::fs::write(p.join("x.txt"), b"stale").expect("写残留文件");
        p
    };
    let dead_dap = mk(&format!("lanc-dap-{dead}"));
    let dead_man = mk(&format!("man-dap-tag-{dead}"));
    let dead_smoke = mk(&format!("lanc-doctor-smoke-{dead}"));
    let live_dap = mk(&format!("lanc-dap-{mypid}"));
    let live_man = mk(&format!("man-dap-tag-{mypid}"));
    let unrelated = mk(&format!("other-{dead}"));

    // ① doctor 跑一遍（用 `new` 建的自洽项目；TEMP/TMP/TMPDIR 指向自定义临时目录）：
    //    → 清 `lanc-doctor-smoke-<dead>`；自己的 smoke 用完即删；425 起跨命令统一清扫也会清死 PID 的
    //    dap/man-dap；**不动**活进程目录/无关目录。
    let run = |cwd: &std::path::Path, args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(cwd)
            .env("MAN_HOME", &home)
            .env("TEMP", &tmp)
            .env("TMP", &tmp)
            .env("TMPDIR", &tmp)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let (code, out, err) = run(&cwd, &["new", "proj"]);
    assert_eq!(code, Some(0), "`lanc new` 应 exit 0：out={out} err={err}");
    let proj = cwd.join("proj");
    let (code, out, err) = run(&proj, &["doctor"]);
    assert_eq!(
        code,
        Some(0),
        "新项目 doctor 应 exit 0：out={out} err={err}"
    );
    assert!(
        !dead_smoke.exists(),
        "doctor 应清掉死进程残留 lanc-doctor-smoke-<dead>（{}）",
        dead_smoke.display()
    );
    // 第 425 轮：跨命令统一清扫——doctor 也会清死 PID 的 `lanc-dap-*`/`man-dap-*`（旧只清 smoke）。
    assert!(
        !dead_dap.exists(),
        "doctor 的跨命令统一清扫应清掉死 PID 的 lanc-dap-<dead>"
    );
    assert!(
        !dead_man.exists(),
        "doctor 的跨命令统一清扫应清掉死 PID 的 man-dap-*-<dead>"
    );
    assert!(
        live_dap.exists() && live_man.exists(),
        "doctor 不应动活进程目录"
    );
    assert!(unrelated.exists(), "doctor 不应动无关目录");
    let leftover_smoke: Vec<String> = std::fs::read_dir(&tmp)
        .expect("读 tmp")
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
        .filter(|n| n.starts_with("lanc-doctor-smoke-"))
        .collect();
    assert!(
        leftover_smoke.is_empty(),
        "doctor 自身 smoke 目录应已删：{leftover_smoke:?}"
    );

    // ② dap 跑一个 initialize→disconnect 会话（TEMP 指向自定义目录）：→ 清 `lanc-dap-<dead>` 与
    //    `man-dap-*-<dead>`；**不动**活进程目录、`lanc-doctor-smoke-*` 与无关目录。
    //    第 425 轮：dead_dap/dead_man 已被 doctor 的跨命令清扫删掉；重建以继续验证 dap 自身的清扫路径。
    let dead_dap = mk(&format!("lanc-dap-{dead}"));
    let dead_man = mk(&format!("man-dap-tag-{dead}"));
    if cfg!(windows) {
        use std::io::Write as _;
        let mut dap = Command::new(lanc())
            .arg("dap")
            .env("MAN_HOME", &home)
            .env("TEMP", &tmp)
            .env("TMP", &tmp)
            .env("TMPDIR", &tmp)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn lanc dap");
        {
            let stdin = dap.stdin.as_mut().expect("dap stdin");
            for body in [
                r#"{"seq":1,"type":"request","command":"initialize","arguments":{"adapterID":"man"}}"#,
                r#"{"seq":2,"type":"request","command":"disconnect"}"#,
            ] {
                write!(stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body).expect("写 DAP 帧");
            }
            stdin.flush().expect("flush");
        }
        drop(dap.stdin.take());
        let st = dap.wait().expect("等 dap 退出");
        assert!(st.success(), "dap initialize→disconnect 应 exit 0：{st:?}");
        assert!(!dead_dap.exists(), "dap 应清掉死进程残留 lanc-dap-<dead>");
        assert!(!dead_man.exists(), "dap 应清掉死进程残留 man-dap-*-<dead>");
        assert!(
            live_dap.exists() && live_man.exists(),
            "dap 不应动活进程目录"
        );
        assert!(unrelated.exists(), "dap 不应动无关目录");
        assert!(!dead_smoke.exists(), "lanc-doctor-smoke 已被 doctor 清掉");
    }

    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 405 轮：**Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9）不能当项目名/包名/triple**——旧：`lanc new con`
/// 走到底报「建目录失败：参数错误。(os error 87)」（纯 OS 错误）；更糟的是包名 `con` 能「构建成功」出
/// `target/con.exe`（Windows 上 Explorer/cmd 打不开、删不掉的设备名文件，实测 build exit 0）。现在在入口明确拒绝
/// （跨平台一致）；长得像但不是保留名的（console/com0/com10/con1）仍允许。
#[test]
fn lanc_reserved_windows_device_names_rejected() {
    let cwd = std::env::temp_dir().join(format!("lanc-reserved-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let run = |cwd: &std::path::Path, args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(cwd)
            .env("MAN_HOME", &home)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① new 保留名（大小写混合）→ exit 2 +「保留设备名」+ 常量说明；不建目录（旧代码 exit 1「建目录失败」）。
    for n in ["con", "NUL", "Aux", "prn", "COM1", "lpt9"] {
        let (code, out, err) = run(&cwd, &["new", n]);
        assert_eq!(code, Some(2), "`new {n}` 应 exit 2：out={out} err={err}");
        assert!(
            err.contains("保留设备名")
                && err.contains("CON/PRN/AUX/NUL/COM1–9/LPT1–9")
                && err.contains("不能用作项目名/目录名"),
            "`new {n}` 应说明是保留设备名：{err}"
        );
        assert!(
            !err.contains("建目录失败"),
            "不应再落到建目录报 OS 错：{err}"
        );
        assert!(!cwd.join(n).exists(), "`new {n}` 不应建目录");
    }
    // ② 长得像但不是保留名 → 允许（console/com0/com10/con1）。
    for n in ["console", "com0", "com10", "con1"] {
        let (code, out, err) = run(&cwd, &["new", n]);
        assert_eq!(code, Some(0), "`new {n}` 应 exit 0：out={out} err={err}");
        assert!(
            cwd.join(n).join("mans.toml").is_file(),
            "`new {n}` 应建项目"
        );
    }

    // ③ 手写 mans.toml 包名 = 保留名 → pkg lock exit 1 + E-PKG-TOML「保留设备名」；build exit 2；name=console 正常。
    let proj = cwd.join("proj");
    std::fs::create_dir_all(proj.join("src")).expect("建项目");
    std::fs::write(
        proj.join("src/main.man"),
        "fn main() i64 {\n    return 0\n}\n",
    )
    .expect("写 main.man");
    std::fs::write(
        proj.join("mans.toml"),
        "[package]\nname = \"con\"\nversion = \"0.1.0\"\n",
    )
    .expect("写 mans.toml");
    let (code, _, err) = run(&proj, &["pkg", "lock"]);
    assert_eq!(code, Some(1), "包名 con 的 `pkg lock` 应 exit 1：{err}");
    assert!(
        err.contains("E-PKG-TOML") && err.contains("保留设备名"),
        "应报 E-PKG-TOML / 保留设备名：{err}"
    );
    let (code, _, err) = run(&proj, &["build"]);
    assert_eq!(code, Some(2), "包名 con 的 `build` 应 exit 2：{err}");
    assert!(err.contains("保留设备名"), "build 应报保留设备名：{err}");
    assert!(!proj.join("target").exists(), "拒绝时不应建 target/");
    std::fs::write(
        proj.join("mans.toml"),
        "[package]\nname = \"console\"\nversion = \"0.1.0\"\n",
    )
    .expect("换成 console");
    let (code, out, err) = run(&proj, &["build"]);
    assert_eq!(code, Some(0), "包名 console 应能构建：out={out} err={err}");
    let art = if cfg!(windows) {
        proj.join("target/console.exe")
    } else {
        proj.join("target/console")
    };
    assert!(art.is_file(), "应产出 console 产物：{art:?}");

    // ④ target add 保留名 triple → exit 2 + 说明；不建 targets/con。
    let (code, _, err) = run(&cwd, &["target", "add", "con"]);
    assert_eq!(code, Some(2), "`target add con` 应 exit 2：{err}");
    assert!(err.contains("保留设备名"), "应说明是保留设备名：{err}");
    assert!(
        !home.join("targets").join("con").exists(),
        "不应建 targets/con"
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 406 轮：**陈旧 `lanc-<pid>` 与死进程 `man-test-<pid>` / `lanc-boot-image-<pid>` 临时目录清扫**——
/// 无 `-o` 的普通编译 / `--emit-asm` 无 `-o` 在 `%TEMP%\lanc-<pid>` 留产物（`--emit-asm` 打印路径）；`lanc test` 的
/// `man-test-<pid>`、`--boot-image`/`--freestanding` 的 `lanc-boot-image-<pid>` 在强杀时走不到清理。现在：
/// ① 编译（到建临时目录处）清「死 PID 且 mtime >15 分钟」的 `lanc-<pid>`（最近 15 分钟保留；活/自己不动）；
/// ② `lanc test` 清死 `man-test-<pid>`；③ `--freestanding` 清死 `lanc-boot-image-<pid>`。只删已死 PID、非自己。
#[test]
fn lanc_stale_temp_dirs_are_swept() {
    let cwd = std::env::temp_dir().join(format!("lanc-sweep2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    let tmp = cwd.join("tp");
    std::fs::create_dir_all(&tmp).expect("建临时 TEMP");
    let home = cwd.join("home");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let mypid = std::process::id();
    let dead: u32 = 4_294_967_000;
    let dead2: u32 = 4_294_966_999;

    let mk = |name: &str, old: bool| -> std::path::PathBuf {
        let p = tmp.join(name);
        std::fs::create_dir_all(&p).expect("建假目录");
        std::fs::write(p.join("x.txt"), b"stale").expect("写文件");
        if old {
            let f = std::fs::OpenOptions::new()
                .write(true)
                .open(p.join("x.txt"))
                .expect("open mtime 文件");
            let t = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
            f.set_times(std::fs::FileTimes::new().set_modified(t))
                .expect("设旧 mtime");
        }
        p
    };
    let old_lanc = mk(&format!("lanc-{dead}"), true);
    let fresh_lanc = mk(&format!("lanc-{dead2}"), false);
    let self_lanc = mk(&format!("lanc-{mypid}"), true);
    let unrelated = mk(&format!("other-{dead}"), true);
    let dead_man_test = mk(&format!("man-test-{dead}"), false);
    let live_man_test = mk(&format!("man-test-{mypid}"), false);
    let dead_boot = mk(&format!("lanc-boot-image-{dead}"), false);
    let live_boot = mk(&format!("lanc-boot-image-{mypid}"), false);

    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .env("MAN_HOME", &home)
            .env("TEMP", &tmp)
            .env("TMP", &tmp)
            .env("TMPDIR", &tmp)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    std::fs::write(cwd.join("r7.man"), "fn main() i64 {\n    return 7\n}\n").expect("写 r7.man");
    std::fs::write(
        cwd.join("t.man"),
        "#[test]\nfn ok() i64 {\n    return 0\n}\n",
    )
    .expect("写 t.man");

    // ① 编译（`-o out.exe` 走到建临时目录处）：清旧 lanc-<dead>；保留最近（<15min）的、自己的、无关的。
    let (code, _, err) = run(&["-o", "out.exe", "r7.man"]);
    assert_eq!(code, Some(0), "编译应 exit 0：{err}");
    assert!(!old_lanc.exists(), "应清掉陈旧的 lanc-<dead>");
    assert!(
        fresh_lanc.exists(),
        "最近 15 分钟内的 lanc-<dead2> 应保留（--emit-asm 刚打印的路径）"
    );
    assert!(self_lanc.exists(), "不应删自己 PID 的 lanc-<self>");
    assert!(unrelated.exists(), "不应删无关目录");

    // ② lanc test：清死 man-test-<dead>；活 man-test-<mypid> 保留。
    let (code, out, err) = run(&["test", "t.man"]);
    assert_eq!(code, Some(0), "`lanc test` 应 exit 0：out={out} err={err}");
    assert!(!dead_man_test.exists(), "test 应清掉死进程 man-test-<dead>");
    assert!(live_man_test.exists(), "不应删活进程 man-test-<mypid>");
    let leftover_man_test: Vec<String> = std::fs::read_dir(&tmp)
        .expect("读 tmp")
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
        .filter(|n| n.starts_with("man-test-"))
        .collect();
    assert_eq!(
        leftover_man_test.len(),
        1,
        "只应剩活进程 man-test：{leftover_man_test:?}"
    );

    // ③ --freestanding（走 boot-image 路径）：清死 lanc-boot-image-<dead>；活目录保留。
    let (code, out, err) = run(&["--freestanding", "-o", "boot.elf", "r7.man"]);
    assert_eq!(
        code,
        Some(0),
        "`--freestanding -o boot.elf` 应 exit 0：out={out} err={err}"
    );
    assert!(cwd.join("boot.elf").is_file(), "应产出 boot.elf");
    assert!(
        !dead_boot.exists(),
        "boot-image 应清掉死进程 lanc-boot-image-<dead>"
    );
    assert!(live_boot.exists(), "不应删活进程 lanc-boot-image-<mypid>");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 411 轮：**`--hover --at` 偏移处没有符号时不再「静默 exit 2」**——旧代码 `hover_at_offset` 返回 None 时直接
/// `ExitCode::from(2)`、**无任何输出**：与用法错误（`--hover` 缺 `--at`、`--at` 非整数，也是 exit 2）无法区分；
/// 而 `--at` 是字节偏移（不是行列），本来就容易给错。现在：stderr 说明是偏移没落在符号上 + **exit 1**；
/// 有符号仍 exit 0 打类型；`--hover` 缺 `--at` 仍用法 exit 2；LSP hover（空处 null）不受影响。
#[test]
fn lanc_hover_miss_reports_exit_1() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-hovermiss-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    std::fs::write(
        cwd.join("h.man"),
        "fn main() i64 {\n    let x = 1i64\n    return x\n}\n",
    )
    .expect("写 h.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 偏移在关键字 `fn` 上（0）/ 空白上（2）/ 超界（999）→ exit 1 + stderr 说明；stdout 空（旧代码静默 exit 2）。
    for at in ["0", "2", "999"] {
        let (code, out, err) = run(&["--hover", "--at", at, "h.man"]);
        assert_eq!(
            code,
            Some(1),
            "`--hover --at {at}`（无符号）应 exit 1：out={out} err={err}"
        );
        assert!(
            err.contains("没有可悬停的符号") && err.contains("字节偏移"),
            "应说明偏移没落在符号上、是字节偏移：{err}"
        );
        assert!(out.is_empty(), "无符号时 stdout 应空：{out}");
        assert!(!err.contains("用法"), "不应像用法错误：{err}");
    }

    // ② 偏移落在 `main`（3）/ 局部 `x`（24）→ exit 0 + 类型（既有行为）。
    let (code, out, err) = run(&["--hover", "--at", "3", "h.man"]);
    assert_eq!(code, Some(0), "`--hover --at 3`（main）应 exit 0：{err}");
    assert!(out.contains("fn main() -> i64"), "应打函数签名：{out}");
    let (code, out, err) = run(&["--hover", "--at", "24", "h.man"]);
    assert_eq!(code, Some(0), "`--hover --at 24`（x）应 exit 0：{err}");
    assert!(out.contains("局部 `x`: i64"), "应打局部类型：{out}");

    // ③ `--hover` 缺 `--at` 仍用法 exit 2（不被 ① 改动影响）。
    let (code, _, err) = run(&["--hover", "h.man"]);
    assert_eq!(code, Some(2), "`--hover` 缺 `--at` 应 exit 2：{err}");
    assert!(err.contains("用法：lanc --hover --at"), "仍应给用法：{err}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 414 轮：**`lanc edit --keys` 的 CRLF 按键文件：`\r\n` 算一个 Enter**——旧 `parse_keys` 对 `\r` 和 `\n` 各发一个
/// `Msg::Enter`：Windows 记事本保存的按键文件（CRLF）或粘贴 CRLF 文本时，**每个换行都会变成两个空行**
/// （实测 `i Z\r\n\x13` → 文件写成 `i Z\n\nabc`；LF 版是 `i Z\nabc`）。现在 `\r\n` 归一成一个 Enter；
/// 孤立 `\r`/`\n` 仍各一个、`\r\r` 仍是两个；`--script` 不受影响（它的行解析本来就吃 CRLF）。
#[test]
fn lanc_edit_keys_crlf_counts_as_one_enter() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-keyscrlf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let run_keys = |name: &str, keys: &[u8]| -> (Option<i32>, String, String) {
        std::fs::write(cwd.join(name), keys).expect("写按键文件");
        std::fs::write(cwd.join("e.man"), "abc\n").expect("重置 e.man");
        let out = Command::new(lanc())
            .args(["edit", "--keys", name, "e.man"])
            .current_dir(&cwd)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc edit");
        let text = std::fs::read_to_string(cwd.join("e.man")).expect("读 e.man");
        (
            out.status.code(),
            text,
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① `i Z\r\n` + Ctrl-S：CRLF 算一个 Enter → 内容 `i Z\nabc\n`（旧代码 `i Z\n\nabc\n` → FAILED）。
    let (code, text, err) = run_keys("crlf.bin", b"i Z\r\n\x13");
    assert_eq!(code, Some(0), "CRLF 按键应 exit 0：{err}");
    assert_eq!(
        text, "i Z\nabc\n",
        "CRLF 应只换一行（旧代码多出一个空行）：{text:?}"
    );

    // ② 纯 LF 按键 → 同样一行。
    let (code, text, err) = run_keys("lf.bin", b"i Z\n\x13");
    assert_eq!(code, Some(0), "LF 按键应 exit 0：{err}");
    assert_eq!(text, "i Z\nabc\n", "LF 应只换一行：{text:?}");

    // ③ 孤立 `\r`（终端 Enter 的原始字节）→ 仍一个 Enter。
    let (code, text, _) = run_keys("cr.bin", b"i Z\r\x13");
    assert_eq!(code, Some(0));
    assert_eq!(text, "i Z\nabc\n", "孤立 CR 应一个 Enter：{text:?}");

    // ④ `\r\r` → 两个 Enter；`\r\n\r\n` → 两个 Enter（各算一个）。
    let (_, text, _) = run_keys("crcr.bin", b"i Z\r\r\x13");
    assert_eq!(text, "i Z\n\nabc\n", "两个 CR 应两个 Enter：{text:?}");
    let (_, text, _) = run_keys("crlf2.bin", b"i Z\r\n\r\n\x13");
    assert_eq!(
        text, "i Z\n\nabc\n",
        "两个 CRLF 应两个 Enter（每个 CRLF 一个）：{text:?}"
    );

    // ⑤ 负例：不得把 `\n\r` 误当 CRLF（应两个 Enter）。
    let (_, text, _) = run_keys("lfcr.bin", b"i Z\n\r\x13");
    assert_eq!(text, "i Z\n\nabc\n", "`\\\\n\\\\r` 应两个 Enter：{text:?}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 416 轮：**UTF-8 BOM 文件的字节偏移与位置映射一致**——旧 `l-frontend::lex` 用 `strip_prefix('\u{feff}')`
/// 把扫描源换成「去 BOM」文本，token span 相对去 BOM 文本；而 `lanc` 的诊断行列 / `--hover --at` / `--hints`
/// 都用**原始 src**（含 BOM）映射字节 → BOM 文件所有位置左移 3：实测 `--hints` 报 `1:6`（无 BOM `1:9`）、
/// 诊断 JSON `character: 5`（无 BOM `8`）、`--hover --at` 也整体错位。现在 lex 跳过 BOM 但 span 仍是原始字节
/// 偏移：`--hints` 与无 BOM 完全一致、诊断 line/character 一致（startByte/endByte +3）、`--hover --at` 按含 BOM
/// 的原始字节偏移命中。
#[test]
fn lanc_bom_positions_match_plain_text() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-bom-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let plain = "fn main() i64 {\n    let x = 1i64\n    return x\n}\n";
    let bom = format!("\u{feff}{plain}");
    std::fs::write(cwd.join("h.man"), plain).expect("写 h.man");
    std::fs::write(cwd.join("bh.man"), &bom).expect("写 bh.man");
    let err_plain = "fn main() i64 {\n    let = 1\n}\n";
    std::fs::write(cwd.join("bad.man"), err_plain).expect("写 bad.man");
    std::fs::write(cwd.join("berr.man"), format!("\u{feff}{err_plain}")).expect("写 berr.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① `--hints`：BOM 与无 BOM 输出逐字节一致（旧：BOM `1:6` / 无 BOM `1:9`）。
    let (code_p, hints_p, err_p) = run(&["--hints", "h.man"]);
    let (code_b, hints_b, err_b) = run(&["--hints", "bh.man"]);
    assert_eq!(code_p, Some(0), "--hints 无 BOM 应 exit 0：{err_p}");
    assert_eq!(code_b, Some(0), "--hints BOM 应 exit 0：{err_b}");
    assert_eq!(
        hints_b, hints_p,
        "BOM 文件的 inlay hint 位置应与无 BOM 完全一致（旧代码左移 3 字节）：{hints_p:?} vs {hints_b:?}"
    );
    assert!(
        hints_p.contains("1:9"),
        "无 BOM 首条 hint 应在 1:9：{hints_p:?}"
    );

    // ② `--hover --at`：按**含 BOM 的原始字节偏移**命中：x 在无 BOM 为 24（行首 16 + 缩进/let/空格 8）、BOM 为 27。
    let (code_p, out_p, err_p) = run(&["--hover", "--at", "24", "h.man"]);
    assert_eq!(code_p, Some(0), "无 BOM `--at 24` 应命中 x：{err_p}");
    assert!(out_p.contains("局部 `x`: i64"), "应打局部类型：{out_p}");
    let (code_b, out_b, err_b) = run(&["--hover", "--at", "27", "bh.man"]);
    assert_eq!(
        code_b,
        Some(0),
        "BOM `--at 27` 应命中 x（原始偏移含 BOM 3 字节）：{err_b}"
    );
    assert!(out_b.contains("局部 `x`: i64"), "应打局部类型：{out_b}");
    let (code_old, out_old, err_old) = run(&["--hover", "--at", "24", "bh.man"]);
    assert_eq!(
        code_old,
        Some(1),
        "BOM 文件用无 BOM 偏移 24 不应再命中（旧代码会命中）：out={out_old} err={err_old}"
    );
    assert!(out_old.is_empty(), "未命中时 stdout 应空：{out_old}");

    // ③ 诊断 JSON：line/character 与无 BOM 一致；startByte/endByte 含 BOM（+3）。
    let (code_p, json_p, _) = run(&["--check", "--diag-format", "json", "bad.man"]);
    let (code_b, json_b, _) = run(&["--check", "--diag-format", "json", "berr.man"]);
    assert_eq!(code_p, Some(1), "无 BOM 错误文件应 exit 1：{json_p}");
    assert_eq!(code_b, Some(1), "BOM 错误文件应 exit 1：{json_b}");
    assert!(
        json_p.contains("\"start\":{\"line\":1,\"character\":8}"),
        "无 BOM 诊断应在 line 1 char 8：{json_p}"
    );
    assert!(
        json_b.contains("\"start\":{\"line\":1,\"character\":8}"),
        "BOM 诊断 line/character 应与无 BOM 相同（旧代码 character 5）：{json_b}"
    );
    assert!(
        json_p.contains("\"startByte\":24") && json_b.contains("\"startByte\":27"),
        "BOM startByte 应比无 BOM +3（旧代码仍 24）：plain={json_p} bom={json_b}"
    );
    assert!(
        json_p.contains("\"endByte\":25") && json_b.contains("\"endByte\":28"),
        "BOM endByte 应比无 BOM +3：plain={json_p} bom={json_b}"
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 417 轮：**`lanc doc` 解析出错时仍出文档，但 exit 1**——旧代码 `let _ = report(..)` 丢掉返回值：语法错的文件
/// stderr 报 `error[E-PARSE-…]`、stdout 却是残缺 markdown / 写残缺 html，**exit 0**（脚本 `lanc doc && 发布` 当成功）。
/// 其它单文件命令（`--check`/`audit`/`test`/`--hints`/`--hover`）解析错都 exit 1。现在：诊断照报、文档照出
/// （保留「语法错也尽量出文档」旧行为），有 error 就 **exit 1**；无错 0；用法/读文件错仍 2。
#[test]
fn lanc_doc_parse_error_still_outputs_but_exits_1() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-docerr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    std::fs::write(
        cwd.join("good.man"),
        "/// 点结构\nstruct Point {\n    x: i64,\n}\n",
    )
    .expect("写 good.man");
    std::fs::write(
        cwd.join("bad.man"),
        "/// 点结构\nstruct Point {\n    x: i64,\n}\n\n/// 坏函数\nfn broken() i64 {\n    let = 1\n}\n",
    )
    .expect("写 bad.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 好文件：`--format md` 与 `--out` 仍 exit 0。
    let (code, out, err) = run(&["doc", "--format", "md", "good.man"]);
    assert_eq!(code, Some(0), "好文件 doc md 应 exit 0：{err}");
    assert!(
        out.contains("点结构") && out.contains("struct Point"),
        "应出文档：{out}"
    );
    assert!(err.is_empty(), "好文件不应有诊断：{err}");
    let (code, _, err) = run(&["doc", "--out", "outgood", "good.man"]);
    assert_eq!(code, Some(0), "好文件 doc --out 应 exit 0：{err}");
    assert!(
        cwd.join("outgood/good/index.html").is_file(),
        "应写 index.html"
    );

    // ② 坏文件 `--format md`：stderr 报解析错、stdout 仍出残缺 markdown、**exit 1**（旧代码 0 → FAILED）。
    let (code, out, err) = run(&["doc", "--format", "md", "bad.man"]);
    assert_eq!(
        code,
        Some(1),
        "解析错时 doc md 应 exit 1（旧代码 exit 0）：out={out} err={err}"
    );
    assert!(err.contains("error[E-PARSE-"), "stderr 应报解析错：{err}");
    assert!(
        out.contains("点结构") && out.contains("struct Point"),
        "语法错前的条目仍应出文档（保留旧行为）：{out}"
    );

    // ③ 坏文件 `--out`：仍写出残缺 html、**exit 1**（旧代码 0）。
    let (code, out, err) = run(&["doc", "--out", "outbad", "bad.man"]);
    assert_eq!(
        code,
        Some(1),
        "解析错时 doc --out 应 exit 1（旧代码 exit 0）：out={out} err={err}"
    );
    assert!(err.contains("error[E-PARSE-"), "stderr 应报解析错：{err}");
    let html =
        std::fs::read_to_string(cwd.join("outbad/bad/index.html")).expect("仍应写 index.html");
    assert!(
        html.contains("点结构"),
        "残缺 html 仍应有已解析条目：{html}"
    );

    // ④ 用法错仍 exit 2；`--help` 文案说明 exit 1 契约。
    let (code, _, _) = run(&["doc"]);
    assert_eq!(code, Some(2), "doc 缺文件应 exit 2");
    let (code, help, _) = run(&["doc", "--help"]);
    assert_eq!(code, Some(0), "doc --help 应 exit 0");
    assert!(
        help.contains("解析出错仍出残缺文档但 exit 1"),
        "doc --help 应说明解析出错 exit 1：{help}"
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 419 轮：**`lanc build --freestanding`（无 `--target`）的产物应是 `.elf`，不是 `.exe`**——`--freestanding` 无
/// `--target` 时子编译驱动按 `x86_64-unknown-none` 编、产可启动 ELF 镜像；旧 `build` 把 `opts.target`（None）传给
/// `locate` → 按 host 命名出 `target/p.exe`（实测 9 KB 可启动镜像叫 `.exe`，用户会当 Windows exe 双击）。
/// 现在有效目标把 `--freestanding` 当作 `x86_64-unknown-none` → `.elf`；显式 `--target x86_64-unknown-none` 同样
/// `.elf`；`run --freestanding` 仍在构建前拒绝（不产任何产物）。
#[test]
fn lanc_build_freestanding_artifact_is_elf() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-fself-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(cwd.join("src")).expect("建项目");
    std::fs::write(
        cwd.join("mans.toml"),
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\n",
    )
    .expect("写 mans.toml");
    std::fs::write(
        cwd.join("src/main.man"),
        "fn main() i64 {\n    return 3\n}\n",
    )
    .expect("写 main");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&cwd)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① `build --freestanding`：产物 `target/p.elf`（ELF 魔数），**不**出现 `target/p.exe`。
    let (code, out, err) = run(&["build", "--freestanding"]);
    assert_eq!(
        code,
        Some(0),
        "`build --freestanding` 应 exit 0：{out}{err}"
    );
    assert!(out.contains("p.elf"), "输出应指向 `.elf` 产物：{out}");
    let elf = cwd.join("target/p.elf");
    assert!(elf.is_file(), "应写 target/p.elf（旧代码写 target/p.exe）");
    let magic = std::fs::read(&elf).expect("读 p.elf");
    assert!(
        magic.starts_with(&[0x7f, b'E', b'L', b'F']),
        "p.elf 应是 ELF（前 4 字节 7F 45 4C 46）：{:?}",
        &magic[..magic.len().min(8)]
    );
    assert!(
        !cwd.join("target/p.exe").exists(),
        "不应再产出 `target/p.exe`（旧 bug：可启动镜像冒充 .exe）"
    );

    // ② 显式 `--target x86_64-unknown-none` 一致：`.elf`。
    let _ = std::fs::remove_dir_all(cwd.join("target"));
    let (code, out, err) = run(&["build", "--freestanding", "--target", "x86_64-unknown-none"]);
    assert_eq!(code, Some(0), "显式 none 目标应 exit 0：{out}{err}");
    assert!(
        cwd.join("target/p.elf").is_file(),
        "显式 none 目标仍应产 p.elf：{out}"
    );
    assert!(!cwd.join("target/p.exe").exists(), "不应产 p.exe");

    // ③ `run --freestanding` 仍在构建前拒绝（不产产物、exit 2）。
    let _ = std::fs::remove_dir_all(cwd.join("target"));
    let (code, _, err) = run(&["run", "--freestanding"]);
    assert_eq!(code, Some(2), "`run --freestanding` 应 exit 2：{err}");
    assert!(err.contains("不能在本机跑裸机产物"), "应说明原因：{err}");
    assert!(!cwd.join("target").exists(), "拒绝时不应建 target/ 产物");

    // ④ 宿主默认（无 --freestanding）仍按平台后缀（Windows `.exe` / 其它无扩展名）。
    let _ = std::fs::remove_dir_all(cwd.join("target"));
    let (code, out, err) = run(&["build"]);
    assert_eq!(code, Some(0), "宿主 build 应 exit 0：{out}{err}");
    let host_artifact = if cfg!(windows) {
        cwd.join("target/p.exe")
    } else {
        cwd.join("target/p")
    };
    assert!(host_artifact.is_file(), "宿主产物应保持平台后缀：{out}");
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 428 轮：**`lanc edit` 对 CRLF 文件的 `End`+插入不能写坏行尾**——旧代码 `Buffer::from_text` 用
/// `split('\n')` 把 `\r` 留在行尾：`End` 后插入 `x` 落在 `\r` 之后 → 文件字节 `ab\r x \n`（`61 62 0d 78 0a`，
/// CR 跑到行中间、文本错位；CRLF 被破坏）。现在行内不含 `\r`、按源风格保存 CRLF：`abx\r\ncd\r\n`。
#[test]
fn lanc_edit_keys_crlf_file_preserves_line_endings_on_end_insert() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-editcrlf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let man = cwd.join("e.man");
    std::fs::write(&man, b"ab\r\ncd\r\n").expect("写 CRLF e.man");
    // 按键：End（ESC [ F）→ 'x' → Ctrl-S（保存）。
    std::fs::write(cwd.join("k.bin"), [0x1b, b'[', b'F', b'x', 0x13]).expect("写按键");
    let out = Command::new(lanc())
        .args(["edit", "--keys", "k.bin", "e.man"])
        .current_dir(&cwd)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc edit");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "edit 应 exit 0：out={stdout} err={stderr}"
    );
    let after = std::fs::read(&man).expect("读回 e.man");
    assert_eq!(
        after,
        b"abx\r\ncd\r\n",
        "CRLF 文件 End+插入后应保留 CRLF 且 x 在该行末尾（旧代码会得到 ab\\rx\\ncd\\r\\n）：{:?}",
        String::from_utf8_lossy(&after)
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 429 轮：**`lanc edit` 对带 UTF-8 BOM 的文件，行首插入不能把 BOM 挤到文件中间**——旧代码把 BOM 当第 1 行
/// 普通字符：`Home` + 插入 → 字节 `20 EF BB BF ...`（空格跑到 BOM 之前、BOM 进文件中段）→ `lanc --check` 报
/// `E-LEX-CHAR: 非法字符`、源文件写坏。现在 BOM 单独保存、保存时放回文件头：字节 `EF BB BF 20 ...`，`--check` 通过。
#[test]
fn lanc_edit_keys_bom_file_keeps_bom_at_start_on_home_insert() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-editbom-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let man = cwd.join("b.man");
    // 有效 Man 源 + BOM；在文件最开头（Home）插入一个空格（合法空白）→ 只有 BOM 还在文件头时 --check 才通过。
    std::fs::write(&man, b"\xEF\xBB\xBFfn main() i64 {\n    return 0\n}\n").expect("写 BOM b.man");
    // 按键：Home（ESC [ H）→ ' '（空格）→ Ctrl-S（保存）。
    std::fs::write(cwd.join("k.bin"), [0x1b, b'[', b'H', b' ', 0x13]).expect("写按键");
    let out = Command::new(lanc())
        .args(["edit", "--keys", "k.bin", "b.man"])
        .current_dir(&cwd)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc edit");
    assert!(
        out.status.success(),
        "edit 应 exit 0：out={} err={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let after = std::fs::read(&man).expect("读回 b.man");
    assert_eq!(
        after, b"\xEF\xBB\xBF fn main() i64 {\n    return 0\n}\n",
        "BOM 应仍在文件头、插入的空格在 BOM 之后（旧代码会把 BOM 挤到空格后面，字节 EF BB BF 不在文件头）"
    );
    // 编辑后的文件必须仍能通过 `lanc --check`（旧代码会 E-LEX-CHAR 非法字符）。
    let chk = Command::new(lanc())
        .args(["--check", "b.man"])
        .current_dir(&cwd)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    assert!(
        chk.status.success(),
        "--check 应通过（BOM 未被写进文件中间）：{}",
        String::from_utf8_lossy(&chk.stderr)
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// 第 430 轮：**`lanc edit --script` 的脚本文件带 UTF-8 BOM 应能正常执行**——旧代码把 BOM 当第 1 行命令的一部分
/// （`i X` → `\u{feff}i`）→ `error[E-EDIT-SCRIPT]: 第 1 行：不认识的命令`、exit 1、文件不变。现在先剥开头 BOM。
#[test]
fn lanc_edit_script_file_with_bom_is_accepted() {
    let cwd = std::env::temp_dir().join(format!("lanc-cli-editbom2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cwd);
    std::fs::create_dir_all(&cwd).expect("建临时 cwd");
    let home = cwd.join("manhome");
    std::fs::create_dir_all(&home).expect("建 MAN_HOME");
    let man = cwd.join("e.man");
    std::fs::write(&man, b"ab\ncd\n").expect("写 e.man");
    std::fs::write(cwd.join("s.txt"), b"\xEF\xBB\xBFi X\ngoto 2\ni Y\nsave\n")
        .expect("写 BOM 脚本");
    let out = Command::new(lanc())
        .args(["edit", "--script", "s.txt", "e.man"])
        .current_dir(&cwd)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc edit");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "带 BOM 的脚本应 exit 0（旧代码 E-EDIT-SCRIPT 第 1 行不认识的命令）：{stderr}"
    );
    assert!(
        !stderr.contains("E-EDIT-SCRIPT"),
        "不应报 E-EDIT-SCRIPT：{stderr}"
    );
    let after = std::fs::read(&man).expect("读回 e.man");
    assert_eq!(
        after, b"Xab\nYcd\n",
        "脚本应正常执行（i X → 行首插 X；goto 2；i Y → 第 2 行首插 Y；save）"
    );
    let _ = std::fs::remove_dir_all(&cwd);
}

/// B3-R19（GAP-25）：`MAN_PHASE_TIME=1` 的阶段 mark 修正——计时起点提前到 `parse` 之前：
/// `[phase] parse X` 是**真正的 lex+parser** 耗时、`[phase] resolve Y` 是 resolve 累计（Y ≥ X）；
/// 旧实现计时从 resolve 前才开始（`parse` 行实为 resolve 累计、真正 parse 落在 total−phase_end），
/// 且 `resolve` 行易被首行前缀吞掉。这里钉住：parse/resolve/check/lower/verify1 都打出、parse ≤ resolve。
#[test]
fn phase_time_marks_parse_before_resolve() {
    let src = temp_source(
        "phase_probe.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x: i64 = 1 + 2\n    return x\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .env("MAN_PHASE_TIME", "1")
        .output()
        .expect("跑 lanc");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    let secs = |line: &str| -> f64 {
        line.rsplit(' ')
            .next()
            .expect("有时间")
            .trim_end_matches('s')
            .parse::<f64>()
            .expect("秒数")
    };
    let parse = err
        .lines()
        .find(|l| l.starts_with("[phase] parse "))
        .unwrap_or_else(|| panic!("应有 `[phase] parse`：{err}"));
    let resolve = err
        .lines()
        .find(|l| l.starts_with("[phase] resolve "))
        .unwrap_or_else(|| panic!("应有 `[phase] resolve`：{err}"));
    assert!(
        secs(parse) <= secs(resolve),
        "parse（lex+parser）应在 resolve 之前完成：parse={parse:?} resolve={resolve:?}；stderr={err}"
    );
    for name in ["check", "lower", "verify1"] {
        assert!(
            err.lines()
                .any(|l| l.starts_with(&format!("[phase] {name} "))),
            "缺 `{name}` 阶段：{err}"
        );
    }
}
