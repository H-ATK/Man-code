//! 驱动层测试：`lanc` 真的能把源码编成可执行文件并跑出结果。
//!
//! 没有 I/O 库，所以用**退出码**验证：`fn main() i64 { return 42 }` → 退出码 42。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn temp_source(name: &str, src: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("lanc-tests");
    std::fs::create_dir_all(&dir).expect("建临时目录");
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
