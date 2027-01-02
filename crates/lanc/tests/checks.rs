//! 检查算术的验收测试（规划 `docs/l4/checked-arithmetic-design.md` §6）。
//!
//! 关键三条：
//! - 除零**必须**跳到 `#[panic_handler]`（不是三重故障）
//! - 正常除法**必须**走正常路径
//! - 没有 panic handler 时**必须**编译报错

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

/// 第 189 轮：启动 `lanc --run`（Unix 下放进独立进程组，便于整树清理）。
/// 注意：`lanc --run` 会再 spawn 产物 `a.out`；trap 测试只 kill `lanc` 会把 `a.out` 留成孤儿。
fn spawn_run(lanc_bin: &str, src: &Path, home: &Path) -> std::process::Child {
    let mut cmd = Command::new(lanc_bin);
    cmd.arg("--run").arg(src).env("MAN_HOME", home);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn().expect("跑 lanc --run")
}

/// 第 189 轮：杀测试子进程树（Windows `taskkill /T`；Unix 杀进程组），再 wait。
/// 只 kill `lanc` 不够：trap 测试的 `a.out` 会继续死循环并占住临时输出（曾导致门 `permission denied`）。
fn kill_process_tree(child: &mut std::process::Child) {
    let pid = child.id();
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-KILL", &format!("-{pid}")])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// 在 PATH 与 `%USERPROFILE%\llvm\bin` 里找一个 LLVM 工具（测试里只用到 dwarfdump）。
fn find_tool(name: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join(format!("{name}.exe")));
            candidates.push(dir.join(name));
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        candidates.push(
            PathBuf::from(&home)
                .join("llvm/bin")
                .join(format!("{name}.exe")),
        );
        candidates.push(PathBuf::from(&home).join("llvm/bin").join(name));
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn qemu_named(name: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join(format!("{name}.exe")));
            candidates.push(dir.join(name));
        }
    }
    candidates.push(PathBuf::from(format!(r"C:\Program Files\qemu\{name}.exe")));
    candidates.into_iter().find(|p| p.is_file())
}

fn qemu() -> Option<PathBuf> {
    qemu_named("qemu-system-x86_64")
}

/// 第 325 轮：`lanc-checks` 是**跨轮复用**的静态目录（实测 874 文件 / 18.4MB；测试名改过后旧文件会永久遗留）。
/// 每次测试二进制**首次**用时递归清掉 **mtime 超过 15 分钟**的陈旧文件（本 run 新建、并发 run 正在用的文件都 <15min，
/// 不会被误删；checks 全量 ~160s、门内 checks ~2.7min），并顺手删空子目录；`lanc-tests` 同理见 cli.rs。
fn sweep_tree(p: &Path, cutoff: std::time::SystemTime) {
    let Ok(rd) = std::fs::read_dir(p) else {
        return;
    };
    for e in rd.flatten() {
        let ep = e.path();
        let Ok(md) = e.metadata() else { continue };
        if md.is_dir() {
            sweep_tree(&ep, cutoff);
            let empty = std::fs::read_dir(&ep)
                .map(|mut it| it.next().is_none())
                .unwrap_or(false);
            if empty {
                let _ = std::fs::remove_dir(&ep);
            }
        } else if md.is_file() && md.modified().map(|m| m < cutoff).unwrap_or(false) {
            let _ = std::fs::remove_file(&ep);
        }
    }
}

fn sweep_stale(dir: &Path) {
    let cutoff = std::time::SystemTime::now() - Duration::from_secs(15 * 60);
    sweep_tree(dir, cutoff);
}

/// 第 330 轮：checks 里不少测试跑 `lanc --emit-ir`（无 `-o`）——按 300 的设计默认产物留在 `%TEMP%\lanc-<pid>`
/// （a.out/out.ll），每次全量 checks 累积十余个目录（实测 15 个/0.3MB，01:41–01:46）。这里在**首次**使用临时目录时
/// 清掉「目录内最新 mtime 已超过 15 分钟」的 `lanc-<数字>` 构建目录：正在构建/并发 run 的目录有新文件 → 保留；
/// 崩溃/历史遗留的旧构建目录 → 回收（`--emit-asm` 无 `-o` 打印的 a.out.s 路径属「>15min 后可能被清」的既有临时语义）。
fn sweep_stale_lanc_build_dirs() {
    let cutoff = std::time::SystemTime::now() - Duration::from_secs(15 * 60);
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some(pid) = name.strip_prefix("lanc-") else {
            continue;
        };
        if pid.is_empty() || !pid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        // 取**文件**最新 mtime（构建时写 a.out/out.ll 更新的是文件 mtime；目录 mtime 在 Windows 上写文件不会变）；
        // 没有文件时退回目录自身 mtime。最新文件仍旧于阈值 → 判定为历史/崩溃遗留，回收。
        let mut newest: Option<std::time::SystemTime> = None;
        if let Ok(inner) = std::fs::read_dir(&p) {
            for ie in inner.flatten() {
                if let Ok(t) = ie.metadata().and_then(|m| m.modified()) {
                    if newest.map(|n| t > n).unwrap_or(true) {
                        newest = Some(t);
                    }
                }
            }
        }
        let newest = newest.unwrap_or_else(|| {
            e.metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH)
        });
        if newest < cutoff {
            let _ = std::fs::remove_dir_all(&p);
        }
    }
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-checks-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    static SWEEP: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    SWEEP.get_or_init(|| {
        sweep_stale(&d);
        sweep_stale_lanc_build_dirs();
    });
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

/// 编译并返回 (成功?, stderr)。
fn compile(args: &[&str], src: &Path) -> (bool, String) {
    let mut cmd = Command::new(lanc());
    for a in args {
        cmd.arg(a);
    }
    cmd.arg(src);
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 同 `compile`，但拿的是 **stdout**（`lanc doc --format md` 走 stdout）。
fn compile_stdout(args: &[&str], src: &Path) -> (bool, String) {
    let mut cmd = Command::new(lanc());
    for a in args {
        cmd.arg(a);
    }
    cmd.arg(src);
    let out = cmd.output().expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
    )
}

fn build_elf(name: &str, text: &str) -> PathBuf {
    let src = source(name, text);
    let elf = src.with_extension("elf");
    // M5：x86_64 上 `--freestanding` 默认产可启动镜像（32 位加载器 + 内嵌内核）。
    // 这里**不再**传 `--target i386-unknown-none` —— 那些 QEMU 测试现在真的跑 x86_64。
    let out = Command::new(lanc())
        .args(["--freestanding", "-o"])
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "构建失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    elf
}

/// QEMU 测试必须串行：并行启动会互相抢资源，偶发超时。
static QEMU_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn boot(qemu: &Path, elf: &Path, seconds: u64) -> Vec<u8> {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let serial = dir().join(format!(
        "ser-{}.txt",
        elf.file_stem().unwrap_or_default().to_string_lossy()
    ));
    let _ = std::fs::remove_file(&serial);
    let mut child = Command::new(qemu)
        .arg("-kernel")
        .arg(elf)
        .arg("-m")
        .arg("128")
        .arg("-serial")
        .arg(format!("file:{}", serial.display()))
        .arg("-display")
        .arg("none")
        .arg("-no-reboot")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("启动 QEMU");
    // 先给足 `seconds`（内核输出也在窗口内），只在**加载器还没起来**时再宽限，
    // 避免整套测试并行时 CPU 被抢导致偶发 "BL 前缀不在"。
    std::thread::sleep(Duration::from_secs(seconds));
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    while !std::fs::read(&serial)
        .map(|d| d.starts_with(b"BL"))
        .unwrap_or(false)
    {
        if std::time::Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // `BL` 只是**加载器**跑起来了；内核自己的第一个字节可能晚一点（尤其整套测试并行、
    // 杀毒扫描抢 CPU 时）。只等到 BL 就 kill 会让内核输出为空 → 假失败。
    // 等到串口至少出现「BL + 1 字节内核输出」，再杀。
    let out_deadline = std::time::Instant::now() + Duration::from_secs(15);
    while std::fs::read(&serial).map(|d| d.len() < 3).unwrap_or(true) {
        if std::time::Instant::now() >= out_deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();

    let serial = std::fs::read(&serial).unwrap_or_default();
    // M5：镜像是「32 位加载器 + 内嵌 64 位内核」，加载器先打 `BL`。
    // **前缀必须真的在**（证明加载器跑到长模式了），然后只把内核自己的输出交回去。
    // 这样每条测试仍然是对内核输出的**精确相等**，不是"包含"。
    assert!(
        serial.starts_with(b"BL"),
        "引导前缀 `BL` 不在（加载器没跑起来？）：{:?}",
        String::from_utf8_lossy(&serial)
    );
    serial[2..].to_vec()
}

// ---------------------------------------------------------------- 编译期

#[test]
fn division_without_panic_handler_is_rejected() {
    let src = source(
        "nohandler.man",
        "fn f(a: i64, b: i64) i64 {\n    return a / b\n}\n",
    );
    // 2027-01-03 GL-11c R12：hosted 目标已有默认 abort handler；freestanding 仍要求用户提供
    // `#[panic_handler]`（13 章 R-13.3.6-c）。
    let (ok, stderr) = compile(&["--emit-ir", "--freestanding"], &src);
    assert!(!ok, "freestanding 没有 panic handler 时不该编译通过");
    assert!(
        stderr.contains("E-NO-PANIC-HANDLER"),
        "错误码不对：{stderr}"
    );
}

#[test]
fn division_with_panic_handler_compiles() {
    let src = source(
        "withhandler.man",
        "#[panic_handler]\nfn on_panic() {\n    loop { }\n}\nfn f(a: i64, b: i64) i64 {\n    return a / b\n}\n",
    );
    let (ok, stderr) = compile(&["--emit-ir"], &src);
    assert!(ok, "应该编译通过：{stderr}");
}

#[test]
fn mir_shows_the_division_check() {
    let src = source(
        "mirsrc.man",
        "#[panic_handler]\nfn on_panic() {\n    loop { }\n}\nfn f(a: i64, b: i64) i64 {\n    return a / b\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("switch"), "检查应该降成 switch：\n{text}");
    assert!(text.contains("panic()"), "失败块应该有 panic：\n{text}");
    assert!(text.contains("ne("), "应该是 != 0 的检查：\n{text}");
}

#[test]
fn shift_range_check_appears_in_ir() {
    let src = source(
        "shift.man",
        "#[panic_handler]\nfn on_panic() {\n    loop { }\n}\nfn f(a: u32, b: u32) u32 {\n    return a << b\n}\n",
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
    assert!(
        ir.contains("call void @l.panic()"),
        "移位越界要能跳 panic：\n{ir}"
    );
}

// ---------------------------------------------------------------- 运行期

const HEADER: &str = r#"
// 注意：这里**没有** multiboot 头。
// M5 起这些源码跑在「32 位加载器 + 内嵌 64 位内核」的镜像里，
// 头由加载器提供；内核再放一个会让镜像里出现第二个 0x1BADB002。

// panic handler 输出 'P' 然后停机 —— 用它证明 trap 路径真的走到了
#[panic_handler]
fn on_panic() {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }
    unsafe { asm!("outb %al, %dx") }
    loop { }
}
"#;

#[test]
fn normal_division_takes_the_normal_path() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let a: i32 = 10\n    let b: i32 = 2\n    let c = a / b\n    unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n    unsafe {{ asm!(\"movb $$0x4F, %al\") }}\n    unsafe {{ asm!(\"outb %al, %dx\") }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("normal.man", &text);
    let serial = boot(&qemu, &elf, 4);
    assert_eq!(
        serial,
        b"O",
        "正常除法应打印 O，实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

#[test]
fn division_by_zero_calls_the_panic_handler() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let a: i32 = 10\n    let b: i32 = 0\n    let c = a / b\n    unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n    unsafe {{ asm!(\"movb $$0x4F, %al\") }}\n    unsafe {{ asm!(\"outb %al, %dx\") }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("divzero.man", &text);
    let serial = boot(&qemu, &elf, 4);
    assert_eq!(
        serial,
        b"P",
        "除零应该走 panic（打印 P），而不是打印 O 或三重故障。实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

#[test]
fn min_divided_by_minus_one_traps() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // i32 的 MIN = -2147483647 - 1（直接写 -2147483648 会先被字面量范围检查拦下）
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let a: i32 = -2147483647 - 1\n    let b: i32 = -1\n    let c = a / b\n    unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n    unsafe {{ asm!(\"movb $$0x4F, %al\") }}\n    unsafe {{ asm!(\"outb %al, %dx\") }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("mindiv.man", &text);
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"P",
        "MIN / -1 在 LLVM 里是 UB，必须走 panic"
    );
}

#[test]
fn ordinary_negative_divisor_is_fine() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // 反例：-100 / -1 是合法的，不能误判
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let a: i32 = -100\n    let b: i32 = -1\n    let c = a / b\n    unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n    unsafe {{ asm!(\"movb $$0x4F, %al\") }}\n    unsafe {{ asm!(\"outb %al, %dx\") }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("negdiv.man", &text);
    assert_eq!(boot(&qemu, &elf, 4), b"O", "-100 / -1 应该正常执行");
}

// ---------------------------------------------------------------- 溢出

fn overflow_kernel(value: &str) -> String {
    format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let a: i32 = {value}\n    let b: i32 = 1\n    let c = a + b\n    unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n    unsafe {{ asm!(\"movb $$0x4F, %al\") }}\n    unsafe {{ asm!(\"outb %al, %dx\") }}\n    loop {{ }}\n}}\n"
    )
}

fn build_elf_opt(name: &str, text: &str, opt: &str) -> PathBuf {
    let src = source(name, text);
    let elf = src.with_extension("elf");
    let out = Command::new(lanc())
        .args(["--freestanding", opt, "-o"])
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "构建失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    elf
}

#[test]
fn overflow_traps_in_debug_builds() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let elf = build_elf_opt("ovf_dbg.man", &overflow_kernel("2147483647"), "-O0");
    assert_eq!(boot(&qemu, &elf, 4), b"P", "-O0 下 MAX + 1 必须走 panic");
}

#[test]
fn overflow_traps_in_release_builds() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // D70：-O2 不再回绕，MAX + 1 必须 panic。
    let elf = build_elf_opt("ovf_rel.man", &overflow_kernel("2147483647"), "-O2");
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"P",
        "D70：-O2 下 MAX + 1 必须 panic（不再回绕）"
    );
}

#[test]
fn overflow_wraps_with_explicit_off_in_release() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // `--overflow-checks=off` 是显式 C-like 逃逸：这里才回绕。
    let src = source("ovf_rel_off.man", &overflow_kernel("2147483647"));
    let elf = src.with_extension("elf");
    let out = Command::new(lanc())
        .args(["--freestanding", "-O2", "--overflow-checks=off", "-o"])
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "构建失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"O",
        "--overflow-checks=off 时必须回绕并继续执行"
    );
}

#[test]
fn non_overflowing_add_is_fine_in_debug() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let elf = build_elf_opt("ovf_ok.man", &overflow_kernel("100"), "-O0");
    assert_eq!(boot(&qemu, &elf, 4), b"O", "100 + 1 不该 panic");
}

// ---------------------------------------------------------------- if / else

fn if_kernel(value: &str) -> String {
    format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let x: i32 = {value}\n    if x > 3 {{\n        unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n        unsafe {{ asm!(\"movb $$0x59, %al\") }}\n        unsafe {{ asm!(\"outb %al, %dx\") }}\n    }} else {{\n        unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n        unsafe {{ asm!(\"movb $$0x4E, %al\") }}\n        unsafe {{ asm!(\"outb %al, %dx\") }}\n    }}\n    loop {{ }}\n}}\n"
    )
}

#[test]
fn if_takes_the_then_branch() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let elf = build_elf("if_then.man", &if_kernel("5"));
    assert_eq!(boot(&qemu, &elf, 4), b"Y", "5 > 3 应该走 then 分支");
}

#[test]
fn if_takes_the_else_branch() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let elf = build_elf("if_else.man", &if_kernel("1"));
    assert_eq!(boot(&qemu, &elf, 4), b"N", "1 > 3 应该走 else 分支");
}

// ---------------------------------------------------------------- asm 操作数

#[test]
fn asm_input_operand_reaches_the_binary() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // 字符通过 in(reg) 传进汇编；端口用立即数
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let ch: u8 = 0x41\n    unsafe {{ asm!(\"movw $$0x3F8, %dx; outb $0, %dx\", in(reg) ch) }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("asmop.man", &text);
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"A",
        "in(reg) 的值应该真的进了汇编（0x41 = 'A'）"
    );
}

#[test]
fn asm_input_shows_in_ir() {
    let src = source(
        "asmop_ir.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(x: u8) {\n    unsafe { asm!(\"outb $0, $$0x3F8\", in(reg) x) }\n}\n",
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
    assert!(
        ir.contains("\"r,~{memory}\""),
        "约束应该是 r + 默认内存 clobber：\n{ir}"
    );
    assert!(ir.contains("outb $0"), "模板要保留：\n{ir}");
}

// ---------------------------------------------------------------- 数组

#[test]
fn array_literal_and_index_work() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let arr: [i32; 3] = [10, 20, 30]\n    let v: i32 = arr[1]\n    if v == 20 {{\n        unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n        unsafe {{ asm!(\"movb $$0x54, %al\") }}\n        unsafe {{ asm!(\"outb %al, %dx\") }}\n    }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("arr_idx.man", &text);
    assert_eq!(boot(&qemu, &elf, 4), b"T", "arr[1] 应该是 20");
}

#[test]
fn array_passed_to_function_keeps_its_elements() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = format!(
        "{HEADER}\nfn pick(a: [i32; 3]) i32 {{\n    return a[1]\n}}\n\n#[entry]\nfn _start() {{\n    let arr: [i32; 3] = [10, 20, 30]\n    let v: i32 = pick(arr)\n    if v == 20 {{\n        unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n        unsafe {{ asm!(\"movb $$0x54, %al\") }}\n        unsafe {{ asm!(\"outb %al, %dx\") }}\n    }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("arr_param.man", &text);
    assert_eq!(boot(&qemu, &elf, 4), b"T", "数组按值传参后 a[1] 仍应是 20");
}

/// 裸机不启用 SSE：一旦编译器生成 XMM 指令就会 #UD。
#[test]
fn freestanding_ir_avoids_sse() {
    let src = source(
        "nosse.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() i32 {\n    let a: [i32; 3] = [1, 2, 3]\n    return a[1]\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // LLVM IR 里不出现 <2 x double> 之类向量类型
    assert!(
        !ir.contains("<2 x double>") && !ir.contains("xmm"),
        "不该出现 SSE 类型：\n{ir}"
    );
}

// ---------------------------------------------------------------- 寄存器类

#[test]
fn fixed_register_class_reaches_the_binary() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // 端口走 in("dx")：outb 要求端口必须在 %dx
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let ch: u8 = 0x52\n    let port: u16 = 0x3F8\n    unsafe {{ asm!(\"outb $0, $1\", in(reg) ch, in(\"dx\") port) }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("regcls.man", &text);
    assert_eq!(boot(&qemu, &elf, 4), b"R", "in(\"dx\") 应该把端口放进 %dx");
}

#[test]
fn fixed_register_class_shows_in_ir() {
    let src = source(
        "regcls_ir.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(p: u16) {\n    unsafe { asm!(\"outb $0, $1\", in(reg) p, in(\"dx\") p) }\n}\n",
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
    assert!(ir.contains("{dx}"), "约束应该含 {{dx}}：\n{ir}");
}

// ---------------------------------------------------------------- asm 输出

#[test]
fn asm_output_operand_writes_back() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // asm 把 0x41 写进 v，再判断 v 确实是 0x41，然后打印
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let v: u8 = 0\n    unsafe {{ asm!(\"movb $$0x41, $0\", out(reg) v) }}\n    if v == 0x41 {{\n        unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n        unsafe {{ asm!(\"outb $0, %dx\", in(reg) v) }}\n    }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("asm_out.man", &text);
    assert_eq!(boot(&qemu, &elf, 4), b"A", "out(reg) 应该把值写回 v");
}

#[test]
fn asm_output_constraint_is_eq_r() {
    let src = source(
        "asm_out_ir.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() u8 {\n    let v: u8 = 0\n    unsafe { asm!(\"movb $$1, $0\", out(reg) v) }\n    return v\n}\n",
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
    assert!(
        ir.contains("\"=r,~{memory}\""),
        "输出约束应该是 =r + 默认内存 clobber：\n{ir}"
    );
}

// ---------------------------------------------------------------- unsafe

#[test]
fn user_domain_cannot_use_unsafe() {
    // 规划 D39（10 章 §5.3）：user 域**禁止** `unsafe`——
    // `unsafe { }` 不能用来绕过域限制。这条以前是反过来的（P0-25）。
    let src = source(
        "unsafe_bad_domain.man",
        "#[domain(user)]\nfn read(addr: *const u32) u32 {\n    unsafe {\n        let v = *addr\n    }\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "user 域里的 unsafe 必须被拒：{stderr}");
    assert!(
        stderr.contains("E-DOMAIN-VIOLATION"),
        "应报 E-DOMAIN-VIOLATION：{stderr}"
    );
}

#[test]
fn kernel_domain_may_use_unsafe() {
    // 反过来也要成立：kernel 域（或无域）里 unsafe 是正常手段
    let src = source(
        "unsafe_ok_kernel.man",
        "#[domain(kernel)]\nfn read(addr: *const u32) u32 {\n    unsafe {\n        let v = *addr\n        return v\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "kernel 域 + unsafe 应该通过：{stderr}");
}

#[test]
fn raw_deref_without_unsafe_is_rejected() {
    let src = source(
        "unsafe_bad.man",
        "#[domain(user)]\nfn read(addr: *const u32) u32 {\n    let v = *addr\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--emit-ir"], &src);
    assert!(!ok, "没有 unsafe 时不该通过");
    assert!(
        stderr.contains("E-DOMAIN-VIOLATION"),
        "错误码不对：{stderr}"
    );
}

/// 规划 §5.4 的硬规定：`unsafe` 只放开域限制，**不关借用检查**。
#[test]
fn unsafe_does_not_disable_borrow_checking() {
    let src = source(
        "unsafe_borrow.man",
        "fn f() {\n    let mut x: i32 = 1\n    let r = &x\n    unsafe {\n        x = 2\n        let y = *r\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--emit-mir"], &src);
    assert!(!ok, "unsafe 里写借用冲突仍然要报错");
    assert!(stderr.contains("E-BORROW-CONFLICT"), "错误码不对：{stderr}");
}

// ---------------------------------------------------------------- .mans 驱动库

const UART_LIB: &str = r#"
fn uart_write(port: u16, value: u8) {
    unsafe { asm!("outb $0, $1", in(reg) value, in("dx") port) }
}

fn uart_init() {
    let ier: u16 = 0x3F9
    let lcr: u16 = 0x3FB
    let fcr: u16 = 0x3FA
    let dll: u16 = 0x3F8
    let dlm: u16 = 0x3F9
    let zero: u8 = 0
    let dlab: u8 = 0x80
    let one: u8 = 1
    let eight_n: u8 = 3
    let fifo: u8 = 0xC7
    uart_write(ier, zero)
    uart_write(lcr, dlab)
    uart_write(dll, one)
    uart_write(dlm, zero)
    uart_write(lcr, eight_n)
    uart_write(fcr, fifo)
}

fn uart_putc(ch: u8) {
    let port: u16 = 0x3F8
    uart_write(port, ch)
}
"#;

/// 规划 §7.5：`.mans` 放项目根目录、**免导入**直接可用。
#[test]
fn mans_library_is_visible_without_import() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let d = dir().join("mansproj");
    std::fs::create_dir_all(&d).expect("建目录");
    std::fs::write(d.join("uart.mans"), UART_LIB).expect("写库");
    let main = d.join("main.man");
    std::fs::write(
        &main,
        format!(
            "{HEADER}\n#[entry]\nfn _start() {{\n    uart_init()\n    uart_putc(0x43)\n    loop {{ }}\n}}\n"
        ),
    )
    .expect("写主文件");

    let elf = main.with_extension("elf");
    let out = Command::new(lanc())
        .args(["--freestanding", "-o"])
        .arg(&elf)
        .arg(&main)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    assert_eq!(boot(&qemu, &elf, 4), b"C", "驱动库的 uart_putc 应该输出 C");
}

/// `.mans` 库里的错误必须指向**库文件**和库内行号，不能按主文件偏移乱算。
#[test]
fn library_diagnostic_uses_library_file_and_line() {
    let d = dir().join("libspan");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建目录");
    std::fs::write(
        d.join("bad.mans"),
        "fn lib_bad() i64 {\n    return true\n}\n",
    )
    .expect("写库");
    let main = d.join("main.man");
    std::fs::write(&main, "fn main() i64 {\n    return lib_bad()\n}\n").expect("写主文件");

    let out = Command::new(lanc())
        .arg("--check")
        .arg(&main)
        .output()
        .expect("跑 lanc --check");
    assert!(!out.status.success(), "库里的类型错误必须失败");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("bad.mans:2:"),
        "诊断应指向 bad.mans 第 2 行，实际：\n{err}"
    );
}

/// `-g` 的 DIFile 表里要出现库文件。
#[test]
fn library_debug_info_has_its_own_difile() {
    let d = dir().join("libdbg");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建目录");
    std::fs::write(
        d.join("u.mans"),
        "fn lib_add(a: i64, b: i64) i64 {\n    return a + b\n}\n",
    )
    .expect("写库");
    let main = d.join("main.man");
    std::fs::write(
        &main,
        "fn main() i64 {\n    return lib_add(1i64, 2i64)\n}\n",
    )
    .expect("写主文件");
    let out = Command::new(lanc())
        .args(["-g", "-O2", "--emit-ir", "--overflow-checks=off"])
        .arg(&main)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("filename: \"u.mans\""),
        "DIFile 表里没有 u.mans：\n{ir}"
    );
}

/// 操作数不能被静默丢弃（丢掉 `$0` 会让汇编越界）。
#[test]
fn asm_operand_that_cannot_lower_is_reported() {
    let src = source(
        "asm_lit.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    unsafe { asm!(\"outb $0, $1\", in(reg) 0u8, in(\"dx\") 0x3F8u16) }\n}\n",
    );
    let (ok, stderr) = compile(&["--emit-mir"], &src);
    assert!(!ok, "字面量操作数目前无法降级，必须报错而不是丢掉");
    assert!(stderr.contains("E-UNSUPPORTED"), "应该有明确诊断：{stderr}");
}

/// L6d 全屏前端：按键字节流 → 缓冲 → 保存，走的是和交互同一套解析/渲染。
#[test]
fn edit_keys_drives_buffer_and_saves() {
    let dir = dir();
    let f = dir.join("tui_demo.man");
    std::fs::write(&f, "abc").unwrap();
    let k = dir.join("tui_demo.keys");
    // End → 'd' → Enter → "xyz" → Ctrl-S
    let bytes: Vec<u8> = vec![0x1b, b'[', b'F', b'd', 0x0d, b'x', b'y', b'z', 0x13];
    std::fs::write(&k, &bytes).unwrap();

    let out = Command::new(lanc())
        .arg("edit")
        .arg(&f)
        .arg("--keys")
        .arg(&k)
        .output()
        .expect("跑 lanc edit --keys");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let text = std::fs::read_to_string(&f).unwrap();
    assert_eq!(text, "abcd\nxyz", "按键序列应当被正确应用并保存");

    // 渲染帧里要有状态栏（反显 + 文件名）
    let screen = String::from_utf8_lossy(&out.stdout);
    assert!(screen.contains("tui_demo.man"), "状态栏要文件名：{screen}");
    assert!(screen.contains("\x1b[7m"), "状态栏要反显：{screen}");
}
/// 带 UTF-8 BOM 的源文件必须能编。
///
/// Windows 记事本、VS、PowerShell `Out-File -Encoding utf8` 默认都写 BOM；
/// 不认的话用户第一行就撞 `E-LEX-CHAR: 非法字符 ﻿`。
#[test]
fn source_with_utf8_bom_is_accepted() {
    let dir = dir();
    let f = dir.join("bom.man");
    let text = "#[panic_handler]\nfn p() ! { loop { } }\nfn main() i64 { return 0 }\n";
    let mut bytes = vec![0xEFu8, 0xBB, 0xBF];
    bytes.extend_from_slice(text.as_bytes());
    std::fs::write(&f, &bytes).unwrap();

    let out = Command::new(lanc())
        .arg("--check")
        .arg(&f)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "带 BOM 的文件应当能编：{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
// ------------------------------------------------- 内核 unsafe 策略

/// 含 `unsafe` 但没写理由 → 审计必须失败（退出码非 0）。
#[test]
fn audit_rejects_unsafe_without_reason() {
    let src = source(
        "audit_bad.man",
        "#[panic_handler]\nfn p() ! { loop { } }\nfn f() {\n    unsafe {\n        let x = 0u8\n        let q = (&x) as *const u8\n        let _ = *q\n    }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("audit")
        .arg("unsafe")
        .arg(&src)
        .output()
        .expect("跑 lanc audit");
    assert!(!out.status.success(), "缺理由应当审计失败");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E-UNSAFE-REASON"), "{err}");
}

/// 写了理由 → 审计通过。
#[test]
fn audit_accepts_unsafe_with_reason() {
    let src = source(
        "audit_ok.man",
        "#[panic_handler]\nfn p() ! { loop { } }\n#[unsafe(reason = \"读固定物理地址，硬件约定\")]\nfn f() {\n    unsafe {\n        let x = 0u8\n        let q = (&x) as *const u8\n        let _ = *q\n    }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("audit")
        .arg("unsafe")
        .arg(&src)
        .output()
        .expect("跑 lanc audit");
    assert!(
        out.status.success(),
        "有理由应当通过：{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
// ------------------------------------------------- L6d 编辑器骨架

/// 脚本驱动编辑：`i`/`enter`/`save` 之后文件内容必须正确。
#[test]
fn edit_applies_script_and_saves() {
    let dir = dir();
    let f = dir.join("edit_demo.man");
    std::fs::write(&f, "").unwrap();
    let sc = dir.join("edit_demo.script");
    std::fs::write(&sc, "i fn f() i64 {\nenter\ni     return 7\nenter\ni }\n").unwrap();

    let out = Command::new(lanc())
        .arg("edit")
        .arg(&f)
        .arg("--script")
        .arg(&sc)
        .output()
        .expect("跑 lanc edit");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = std::fs::read_to_string(&f).unwrap();
    assert_eq!(text, "fn f() i64 {\n    return 7\n}");
}

/// 保存后会跑一次检查，把诊断打到 stderr（stdout 留给内容）。
#[test]
fn edit_reports_diagnostics_after_save() {
    let dir = dir();
    let f = dir.join("edit_bad.man");
    std::fs::write(&f, "").unwrap();
    let sc = dir.join("edit_bad.script");
    std::fs::write(
        &sc,
        "i #[panic_handler]\nenter\ni fn p() ! {\nenter\ni     loop { }\nenter\ni }\nenter\ni fn f() i64 {\nenter\ni     let x: i64 = \"oops\"\nenter\ni     return 0\nenter\ni }\n",
    )
    .unwrap();

    let out = Command::new(lanc())
        .arg("edit")
        .arg(&f)
        .arg("--script")
        .arg(&sc)
        .output()
        .expect("跑 lanc edit");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E-TYPE-MISMATCH"), "保存后要报诊断：{err}");
}
// ------------------------------------------------- L6c LSP 服务端

/// 走一遍真实 LSP 往返：initialize → didOpen → 必须收到 publishDiagnostics。
///
/// 这条测试同时锁住三件事：Content-Length 帧、JSON 解析、位置口径（0 基行）。
#[test]
fn lsp_publishes_diagnostics_on_did_open() {
    use std::io::Write;

    let mut child = Command::new(lanc())
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("起 lanc lsp");

    let msgs = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#,
        r##"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///t.man","languageId":"man","version":1,"text":"#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() i64 {\n    let x: i64 = \"oops\"\n    return 0\n}\n"}}}"##,
        r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
    ];
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        for m in msgs {
            write!(stdin, "Content-Length: {}\r\n\r\n{}", m.len(), m).unwrap();
        }
    }
    let out = child.wait_with_output().expect("等 lsp 退出");
    let text = String::from_utf8_lossy(&out.stdout);

    assert!(
        text.contains("\"serverInfo\""),
        "initialize 要回能力：{text}"
    );
    assert!(
        text.contains("textDocument/publishDiagnostics"),
        "didOpen 要推诊断：{text}"
    );
    assert!(text.contains("E-TYPE-MISMATCH"), "要带诊断码：{text}");
    // 字符串在第 6 行（0 基是 5）
    assert!(text.contains("\"line\":5"), "行列口径必须是 0 基：{text}");
    assert_eq!(out.status.code(), Some(0), "shutdown 后 exit 应返回 0");
}
// ------------------------------------------------- L7p：发布线命令层

/// `lanc --version`：三行（版本 / LLVM / host），且都非空。
#[test]
fn version_reports_three_lines() {
    let out = Command::new(lanc())
        .arg("--version")
        .output()
        .expect("跑 lanc");
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "应该是三行：{text}");
    assert!(lines[0].starts_with("lanc "), "第一行是版本：{text}");
    assert!(lines[1].starts_with("LLVM"), "第二行是 LLVM：{text}");
    assert!(lines[2].starts_with("host "), "第三行是 host：{text}");
}

/// `lanc env --json`：14 章 §3.8.4 的冻结字段一个都不能少。
#[test]
fn env_json_has_the_frozen_fields() {
    let out = Command::new(lanc())
        .args(["env", "--json"])
        .output()
        .expect("跑 lanc");
    assert!(out.status.success(), "env --json 应该成功");
    let text = String::from_utf8_lossy(&out.stdout);
    for key in [
        "\"schema\"",
        "\"host\"",
        "\"target\"",
        "\"version\"",
        "\"commit\"",
        "\"llvm\"",
        "\"home\"",
        "\"std\"",
        "\"pkgCache\"",
        "\"targets\"",
    ] {
        assert!(text.contains(key), "缺字段 {key}：{text}");
    }
    assert!(text.contains("\"schema\": 1"), "schema 必须是 1：{text}");
}

/// `lanc doctor`：本机应该 `0 errors`、退出码 0，且每项都有 id。
#[test]
fn doctor_is_green_on_a_working_machine() {
    // 用独立可写 MAN_HOME（否则在受限环境里 D2/D9 会因默认 LOCALAPPDATA 不可写而 FAIL，
    // 与 doctor 自身无关；本测试只验证 `0 errors` 与各检查项存在）。
    let home = std::env::temp_dir().join(format!("lanc-doctor-green-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).expect("建 doctor 临时 MAN_HOME");
    let out = Command::new(lanc())
        .arg("doctor")
        .env("MAN_HOME", &home)
        .output()
        .expect("跑 lanc");
    let _ = std::fs::remove_dir_all(&home);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("[ok]"), "应该有 ok 项：{text}");
    assert!(
        text.contains("0 errors"),
        "本机没有 error 才允许退出 0：{text}"
    );
    assert_eq!(out.status.code(), Some(0), "退出码应为 0：{text}");
    assert!(text.contains("D1"), "每项要带 id：{text}");
    assert!(text.contains("D11"), "冒烟检查要在：{text}");
}

/// D2 的负例：`MAN_HOME` 不可写 → `E-DOCTOR-HOME` + 退出码 1。
#[test]
fn doctor_fails_when_man_home_is_unwritable() {
    // 用一个**文件**当 MAN_HOME：create_dir_all 必然失败（第 308 轮：按 pid 命名，避免并行复跑互删）
    let blocker =
        std::env::temp_dir().join(format!("lanc-doctor-not-a-dir-{}", std::process::id()));
    std::fs::write(&blocker, b"x").expect("写阻塞文件");
    let out = Command::new(lanc())
        .arg("doctor")
        .env("MAN_HOME", &blocker)
        .output()
        .expect("跑 lanc");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("E-DOCTOR-HOME"), "要报 E-DOCTOR-HOME：{text}");
    assert_eq!(out.status.code(), Some(1), "有 error 就该退 1：{text}");
    let _ = std::fs::remove_file(&blocker);
}

/// `lanc new` 生成的工程必须能过 `--check`（模板不能是坏的）。
#[test]
fn new_generates_a_project_that_checks() {
    let dir = std::env::temp_dir().join(format!("lanc-new-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");

    let out = Command::new(lanc())
        .arg("new")
        .arg("hello")
        .current_dir(&dir)
        .output()
        .expect("跑 lanc new");
    assert!(
        out.status.success(),
        "new 应该成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(dir.join("hello/mans.toml").is_file(), "要生成 mans.toml");
    let manifest = std::fs::read_to_string(dir.join("hello/mans.toml")).expect("读 mans.toml");
    assert!(
        manifest.contains("edition = \"1\""),
        "模板必须写 edition = \"1\"：{manifest}"
    );
    let main = dir.join("hello/src/main.man");
    assert!(main.is_file(), "要生成 src/main.man");

    // 生成的源码要能过诊断
    let check = Command::new(lanc())
        .arg("--check")
        .arg(&main)
        .output()
        .expect("跑 lanc --check");
    assert!(
        check.status.success(),
        "模板应能过 --check：{}",
        String::from_utf8_lossy(&check.stderr)
    );

    // 重名要拒绝
    let again = Command::new(lanc())
        .arg("new")
        .arg("hello")
        .current_dir(&dir)
        .output()
        .expect("跑 lanc new");
    assert!(!again.status.success(), "重名应该失败");
    let _ = std::fs::remove_dir_all(&dir);
}

/// L7e #7：`--help` 是 CLI 的对外契约，已实现的子命令不能在用法里漏掉。
/// 18 章 §8.1/§8.3 曾把 new/build/run/doctor/env/target/doc/dap 都写成"计划"。
#[test]
fn help_lists_every_shipped_command() {
    let out = Command::new(lanc())
        .arg("--help")
        .output()
        .expect("跑 lanc --help");
    assert!(
        out.status.success(),
        "--help 应该成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    for cmd in [
        "new",
        "build",
        "run",
        "pkg",
        "target",
        "fmt",
        "doc",
        "lsp",
        "dap",
        "edit",
        "audit",
        "doctor",
        "env",
        "termcheck",
        "--version",
    ] {
        assert!(text.contains(cmd), "用法里缺 `{cmd}`：\n{text}");
    }
}
// ------------------------------------------------- L7p：包级 build / run / help

/// 建一个临时包（用 `lanc new`，保证模板与真实出厂一致），返回包目录。
fn new_package(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-pkg-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let out = Command::new(lanc())
        .args(["new", "demo"])
        .current_dir(&dir)
        .output()
        .expect("跑 lanc new");
    assert!(
        out.status.success(),
        "new 应该成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    dir.join("demo")
}

/// `lanc build`：编当前包 → `target/<name>`，退出码 0。
#[test]
fn build_compiles_the_package_into_target() {
    let pkg = new_package("build");
    let out = Command::new(lanc())
        .arg("build")
        .current_dir(&pkg)
        .output()
        .expect("跑 lanc build");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "build 应该成功：{} {}",
        text,
        String::from_utf8_lossy(&out.stderr)
    );
    let exe = if cfg!(windows) {
        pkg.join("target/demo.exe")
    } else {
        pkg.join("target/demo")
    };
    assert!(exe.is_file(), "产物应在 target/ 下：{}", exe.display());
    let _ = std::fs::remove_dir_all(&pkg);
}

/// `lanc run`：编完直接跑，**退出码透传**（程序返回 3 → lanc 退 3）。
#[test]
fn run_executes_the_package_and_passes_the_exit_code() {
    let pkg = new_package("run");
    std::fs::write(
        pkg.join("src/main.man"),
        "fn main() i64 {\n    return 3\n}\n",
    )
    .expect("写源");
    let out = Command::new(lanc())
        .arg("run")
        .current_dir(&pkg)
        .output()
        .expect("跑 lanc run");
    assert_eq!(
        out.status.code(),
        Some(3),
        "run 必须透传程序退出码（stderr={}）",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 包外 `lanc build` 必须给出**可行动**的错误并退 2（不是只打一行红字）。
#[test]
fn build_outside_a_package_fails_with_advice() {
    let dir = std::env::temp_dir().join(format!("lanc-no-package-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let out = Command::new(lanc())
        .arg("build")
        .current_dir(&dir)
        .output()
        .expect("跑 lanc build");
    assert_eq!(out.status.code(), Some(2), "用法/环境错误退 2");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("mans.toml"), "要说清缺什么：{err}");
    assert!(err.contains("lanc new"), "要给下一步：{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `--help`：打 **stdout**、退出码 0（帮助不是错误）；无参数才打 stderr 退 2。
#[test]
fn help_goes_to_stdout_and_no_args_exits_two() {
    let help = Command::new(lanc())
        .arg("--help")
        .output()
        .expect("跑 lanc");
    assert_eq!(help.status.code(), Some(0), "--help 是成功");
    let text = String::from_utf8_lossy(&help.stdout);
    assert!(text.contains("lanc build"), "要列 build：{text}");
    assert!(text.contains("lanc doctor"), "要列 doctor：{text}");

    let none = Command::new(lanc()).output().expect("跑 lanc");
    assert_eq!(none.status.code(), Some(2), "无参数是用法错误");
    assert!(
        String::from_utf8_lossy(&none.stderr).contains("用法：lanc"),
        "无参数时用法走 stderr"
    );
}
// ------------------------------------------------- L7p：target list/add/remove

/// 每个测试用**自己的 MAN_HOME**，绝不动开发机的真目录。
fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-targets-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// `target list` 至少要有 host（builtin）；空目录时给"怎么装"的提示。
#[test]
fn target_list_always_shows_the_host() {
    let home = target_home("list");
    let (code, out, err) = run_in(&home, &["target", "list"]);
    assert_eq!(code, Some(0), "list 应该成功：{out}{err}");
    assert!(out.contains("builtin"), "host 要标 builtin：{out}");
    assert!(
        out.contains("x86_64") || out.contains("aarch64") || out.contains("linux"),
        "要列出 host triple：{out}"
    );
    assert!(
        out.contains("target add --file"),
        "空的时候要给安装提示：{out}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// add → list → remove 的闭环；add 幂等；host 不能删。
#[test]
fn target_add_list_remove_roundtrip() {
    let home = target_home("roundtrip");
    let (code, out, err) = run_in(&home, &["target", "add", "riscv32-unknown-elf"]);
    assert_eq!(code, Some(0), "add 应该成功：{err}");
    // 注意：这条"注意：没有 std"是 **stdout**（正常输出，不是错误）
    assert!(
        out.contains("std") && out.contains("sysroot"),
        "add 必须如实说清没有 std/sysroot：{out}"
    );

    let (_, out, _) = run_in(&home, &["target", "list"]);
    assert!(out.contains("riscv32-unknown-elf"), "list 要包含它：{out}");
    assert!(out.contains("32 位"), "要显示指针宽度：{out}");

    // 幂等
    let (code, out, _) = run_in(&home, &["target", "add", "riscv32-unknown-elf"]);
    assert_eq!(code, Some(0));
    assert!(out.contains("已经装过"), "重复 add 要幂等：{out}");

    // host 不能删（B4-R6：host triple 按平台取——Windows x86_64-pc-windows-msvc；Linux x86_64-unknown-linux-gnu）
    let host = if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else {
        "x86_64-unknown-linux-gnu"
    };
    let (code, _, err) = run_in(&home, &["target", "remove", host]);
    assert_eq!(code, Some(2), "删 host 必须拒绝");
    assert!(err.contains("host"), "要说明原因：{err}");

    let (code, _, _) = run_in(&home, &["target", "remove", "riscv32-unknown-elf"]);
    assert_eq!(code, Some(0), "remove 应该成功");
    let (_, out, _) = run_in(&home, &["target", "list"]);
    assert!(
        !out.contains("riscv32-unknown-elf"),
        "删掉后不该再列出：{out}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// `--file` 装本地目标包（目录形态），装完能 list 到；压缩包要**明确拒绝**。
#[test]
fn target_add_file_installs_a_local_package() {
    let home = target_home("file");
    let pkg = std::env::temp_dir().join(format!("lanc-targets-pkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(pkg.join("aarch64-unknown-none/std")).expect("建包目录");
    std::fs::write(
        pkg.join("aarch64-unknown-none/target.toml"),
        "[target]\ntriple = \"aarch64-unknown-none\"\npointer_bits = 64\nhost = false\nsource = \"man-target-aarch64-1.0.0\"\n",
    )
    .expect("写 manifest");
    std::fs::write(pkg.join("aarch64-unknown-none/std/core.mans"), "// stub\n").expect("写 std");

    let dir = pkg.join("aarch64-unknown-none");
    let (code, out, err) = run_in(&home, &["target", "add", "--file", &dir.to_string_lossy()]);
    assert_eq!(code, Some(0), "装目录包应该成功：{out}{err}");
    assert!(
        home.join("targets/aarch64-unknown-none/std/core.mans")
            .is_file(),
        "包里的文件要落到 MAN_HOME/targets/<triple>/"
    );

    let (_, listed, _) = run_in(&home, &["target", "list"]);
    assert!(
        listed.contains("aarch64-unknown-none"),
        "装完要能列出：{listed}"
    );

    // 压缩包：明确说"不支持"，而不是含糊失败
    std::fs::write(pkg.join("pkg.tar.zst"), [1u8, 2, 3]).expect("写假压缩包");
    let (code, _, err) = run_in(
        &home,
        &[
            "target",
            "add",
            "--file",
            &pkg.join("pkg.tar.zst").to_string_lossy(),
        ],
    );
    assert_eq!(code, Some(2), "压缩包应该拒绝");
    assert!(err.contains("不支持"), "要说清是不支持压缩：{err}");
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}
/// 第 370 轮：**`.tar` 离线目标包安装 + 路径穿越拒绝**——此前 `--file` 只测了目录形态（与压缩包拒绝）；
/// `.tar` 形态（`read_tar` 解包）未覆盖，且 `add_from_file` 直接 `dir.join(name)` 写条目：tar 里
/// `../escape.txt`（或反斜杠 `..\escape.txt`）会写出 `MAN_HOME/targets/<triple>/` 之外。现在安装前逐条校验
/// 条目路径，非法即 exit 2 且不建目录/不落任何文件。
#[test]
fn target_add_file_tar_installs_and_rejects_traversal() {
    fn tar_entry(name: &str, data: &[u8]) -> Vec<u8> {
        let mut v = vec![0u8; 512];
        let nb = name.as_bytes();
        assert!(nb.len() < 100, "tar 名字应 <100 字节");
        v[..nb.len()].copy_from_slice(nb);
        let sz = format!("{:011o}\0", data.len());
        v[124..136].copy_from_slice(sz.as_bytes());
        v.extend_from_slice(data);
        while !v.len().is_multiple_of(512) {
            v.push(0);
        }
        v
    }
    fn tar_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut v = Vec::new();
        for (n, d) in entries {
            v.extend_from_slice(&tar_entry(n, d));
        }
        v.extend_from_slice(&[0u8; 1024]);
        v
    }
    let manifest = b"[target]\ntriple = \"demo-unknown-none\"\npointer_bits = 64\nhost = false\nsource = \"tar-test\"\n";
    let home = target_home("tar");
    let pkg = std::env::temp_dir().join(format!("lanc-targets-tar-pkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(&pkg).expect("建包工作目录");

    // ① 正路径：合法 .tar（target.toml + std/core.mans；read_tar 会去掉 `./` 前缀）→ 安装成功。
    let good = pkg.join("good.tar");
    std::fs::write(
        &good,
        tar_bytes(&[
            ("./target.toml", manifest),
            ("./std/core.mans", b"// stub\n"),
        ]),
    )
    .expect("写 good.tar");
    let (code, out, err) = run_in(&home, &["target", "add", "--file", &good.to_string_lossy()]);
    assert_eq!(code, Some(0), "合法 .tar 应安装成功：{out}{err}");
    assert!(
        home.join("targets/demo-unknown-none/target.toml").is_file(),
        ".tar 里的 target.toml 应落到 targets/<triple>/"
    );
    assert!(
        home.join("targets/demo-unknown-none/std/core.mans")
            .is_file(),
        ".tar 里的 std/core.mans 应落到 targets/<triple>/std/"
    );
    let (_, listed, _) = run_in(&home, &["target", "list"]);
    assert!(
        listed.contains("demo-unknown-none"),
        "装完应能 list 到：{listed}"
    );

    // ② 路径穿越：`../escape.txt` / `..\\escape.txt` → exit 2、说明路径非法、不建目标目录、不写出任何文件。
    for (i, bad_name) in ["../escape.txt", "..\\escape.txt", "a/../../escape2.txt"]
        .iter()
        .enumerate()
    {
        let triple = format!("evil{i}-unknown-none");
        let m = format!(
            "[target]\ntriple = \"{triple}\"\npointer_bits = 64\nhost = false\nsource = \"tar-test\"\n"
        );
        let evil = pkg.join(format!("evil{i}.tar"));
        std::fs::write(
            &evil,
            tar_bytes(&[("target.toml", m.as_bytes()), (bad_name, b"pwned\n")]),
        )
        .expect("写 evil.tar");
        let (code, _, err) = run_in(&home, &["target", "add", "--file", &evil.to_string_lossy()]);
        assert_eq!(code, Some(2), "条目 `{bad_name}` 应被拒绝（exit 2）：{err}");
        assert!(
            err.contains("路径非法") && err.contains(*bad_name),
            "应说明条目路径非法并点名：{err}"
        );
        assert!(
            !home.join(format!("targets/{triple}")).exists(),
            "拒绝时不得创建 targets/{triple}（不装任何文件）"
        );
        assert!(
            !home.join("targets/escape.txt").exists() && !home.join("targets/escape2.txt").exists(),
            "不得写出 targets/ 之外（escape.txt/escape2.txt）"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 第 371 轮：**`target remove` 的 triple 路径穿越**——`add` 早已校验 `/`/`\`/`..`，但 `remove` 漏查：
/// `target remove ../outside-victim` 会删 `MAN_HOME/targets/../outside-victim`（targets 之外的任意目录）。
/// 现与 add 同规则拒绝（exit 2），不删任何东西；正常已装 target 的 remove 仍工作（见 roundtrip）。
#[test]
fn target_remove_rejects_path_traversal() {
    let home = target_home("removetrav");
    std::fs::create_dir_all(home.join("targets")).expect("建 targets");
    let victim = home.join("outside-victim");
    std::fs::create_dir_all(&victim).expect("建 targets 之外的目录");
    std::fs::write(victim.join("keep.txt"), "keep").expect("写 keep");
    for bad in [
        "../outside-victim",
        "sub/victim",
        "..",
        "a\\b",
        "C:\\tmp\\lanc-victim",
    ] {
        let (code, _, err) = run_in(&home, &["target", "remove", bad]);
        assert_eq!(code, Some(2), "`target remove {bad}` 应 exit 2：{err}");
        assert!(
            err.contains("路径分隔符") && err.contains("拒绝"),
            "应说明 triple 含路径分隔符并拒绝：{err}"
        );
        assert!(
            victim.join("keep.txt").is_file(),
            "拒绝时不得删除 targets 之外的目录（`{bad}`）"
        );
    }
    // 对照：真正装过的目标仍能 remove。
    let (code, _, err) = run_in(&home, &["target", "add", "riscv32-unknown-elf"]);
    assert_eq!(code, Some(0), "add 应成功：{err}");
    let (code, _, err) = run_in(&home, &["target", "remove", "riscv32-unknown-elf"]);
    assert_eq!(code, Some(0), "正常 remove 应成功：{err}");
    let (_, listed, _) = run_in(&home, &["target", "list"]);
    assert!(
        !listed.contains("riscv32-unknown-elf"),
        "remove 后不应再列出：{listed}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 372 轮：**UTF-8 BOM 容忍**（Windows 记事本 / PowerShell 5 `Set-Content -Encoding UTF8` 保存的 TOML）——
/// 旧代码：带 BOM 的 `mans.toml` → `lanc build`「第 1 行：键值对必须写在某个表里」exit 2、`pkg lock`
/// `E-PKG-TOML`；带 BOM 的 `mans.lock` → `pkg verify` 误报不一致；带 BOM 的 `target.toml` → `target add --file`
/// 失败。现在：三个入口都剥行首 BOM（只剥一次）；真实内容不一致仍报 E-PKG-LOCK。
#[test]
fn bom_in_mans_toml_lock_and_build_is_tolerated() {
    let proj = std::env::temp_dir().join(format!("lanc-bom-proj-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&proj);
    std::fs::create_dir_all(proj.join("src")).expect("建工程");
    let bom = [0xEFu8, 0xBB, 0xBF];
    let manifest = "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n";
    let mut man_bytes = bom.to_vec();
    man_bytes.extend_from_slice(manifest.as_bytes());
    std::fs::write(proj.join("mans.toml"), &man_bytes).expect("写 BOM mans.toml");
    std::fs::write(
        proj.join("src/main.man"),
        "fn main() i64 {\n    return 0\n}\n",
    )
    .expect("写 main.man");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&proj)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① BOM mans.toml → build 成功、pkg lock 成功。
    let (code, out, err) = run(&["build"]);
    assert_eq!(
        code,
        Some(0),
        "BOM mans.toml 的 `lanc build` 应 exit 0：out={out} err={err}"
    );
    // A-03（Linux full）：宿主产物名按平台取（Windows `demo.exe`；Linux `demo`）。
    let host_exe = if cfg!(windows) { "demo.exe" } else { "demo" };
    assert!(
        proj.join("target").join(host_exe).is_file(),
        "应产出 target/{host_exe}"
    );
    let (code, out, err) = run(&["pkg", "lock"]);
    assert_eq!(
        code,
        Some(0),
        "BOM mans.toml 的 `pkg lock` 应 exit 0：out={out} err={err}"
    );
    let lock0 = std::fs::read(proj.join("mans.lock")).expect("读 mans.lock");
    assert!(!lock0.starts_with(&bom), "lock 由工具写出，不应带 BOM");

    // ② BOM mans.lock → verify 仍成功（不误报）。
    let mut lock_bom = bom.to_vec();
    lock_bom.extend_from_slice(&lock0);
    std::fs::write(proj.join("mans.lock"), &lock_bom).expect("写 BOM mans.lock");
    let (code, _, err) = run(&["pkg", "verify"]);
    assert_eq!(
        code,
        Some(0),
        "BOM mans.lock 的 `pkg verify` 应 exit 0：{err}"
    );

    // ③ 真实不一致（内容变了）→ 仍 E-PKG-LOCK exit 1（BOM 容忍不掩盖真错误）。
    let mut tampered = bom.to_vec();
    tampered.extend_from_slice(b"# tampered\n");
    std::fs::write(proj.join("mans.lock"), &tampered).expect("写篡改 lock");
    let (code, _, err) = run(&["pkg", "verify"]);
    assert_eq!(code, Some(1), "篡改 mans.lock 应 exit 1：{err}");
    assert!(err.contains("E-PKG-LOCK"), "应报 E-PKG-LOCK：{err}");
    let _ = std::fs::remove_dir_all(&proj);
}

/// 第 377 轮：**`target add --file` 的负路径闭环 + `.tar` 垃圾诊断**——此前只测了目录安装、压缩包拒绝、
/// `.tar` 正路径与穿越；「路径不存在 / 既非目录也非 .tar / .tar.gz / 缺 target.toml / target.toml 的 triple
/// 含路径分隔符 / 重复安装」都未覆盖。另：**空/过短 `.tar`**（如 14 字节垃圾）旧返回空表 → 误报「缺 target.toml」
/// （exit 2）；现 `read_tar` 明确「不是有效 tar（没有可读条目）」→「解析 tar 失败」exit 1。
#[test]
fn target_add_file_error_paths() {
    let home = target_home("fileerr");
    let pkg = std::env::temp_dir().join(format!("lanc-targets-fileerr-pkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(&pkg).expect("建包工作目录");
    std::fs::write(pkg.join("foo.txt"), b"hello").expect("写普通文件");
    std::fs::write(pkg.join("x.tar.gz"), b"x").expect("写 tar.gz");
    std::fs::write(pkg.join("bad.tar"), b"not a tar at all").expect("写垃圾 tar");

    // ① 路径不存在 → exit 2 + 不存在
    let (code, _, err) = run_in(
        &home,
        &[
            "target",
            "add",
            "--file",
            &pkg.join("nope").to_string_lossy(),
        ],
    );
    assert_eq!(code, Some(2), "不存在应 exit 2：{err}");
    assert!(err.contains("不存在"), "应说路径不存在：{err}");

    // ② 普通文件（非目录非 .tar）→ exit 2 + 既不是目录也不是 .tar
    let (code, _, err) = run_in(
        &home,
        &[
            "target",
            "add",
            "--file",
            &pkg.join("foo.txt").to_string_lossy(),
        ],
    );
    assert_eq!(code, Some(2), "普通文件应 exit 2：{err}");
    assert!(
        err.contains("既不是目录也不是 .tar"),
        "应说明既不是目录也不是 .tar：{err}"
    );

    // ③ .tar.gz → exit 2 + 是压缩包/不支持 + 先解压
    let (code, _, err) = run_in(
        &home,
        &[
            "target",
            "add",
            "--file",
            &pkg.join("x.tar.gz").to_string_lossy(),
        ],
    );
    assert_eq!(code, Some(2), ".tar.gz 应 exit 2：{err}");
    assert!(
        err.contains("是压缩包") && err.contains("不支持") && err.contains("先解压"),
        "应说明不支持压缩并提示先解压：{err}"
    );

    // ④ 目录缺 target.toml → exit 2 + 缺 `target.toml`
    let notoml = pkg.join("notoml");
    std::fs::create_dir_all(&notoml).expect("建 notoml");
    std::fs::write(notoml.join("a.txt"), b"a").expect("写 a");
    let (code, _, err) = run_in(
        &home,
        &["target", "add", "--file", &notoml.to_string_lossy()],
    );
    assert_eq!(code, Some(2), "缺 target.toml 应 exit 2：{err}");
    assert!(
        err.contains("缺 `target.toml`"),
        "应说缺 target.toml：{err}"
    );

    // ⑤ 垃圾 .tar（过短）→ 旧「缺 target.toml」exit 2；新「解析 tar 失败：不是有效 tar」exit 1
    let (code, _, err) = run_in(
        &home,
        &[
            "target",
            "add",
            "--file",
            &pkg.join("bad.tar").to_string_lossy(),
        ],
    );
    assert_eq!(code, Some(1), "垃圾 tar 应 exit 1（解析失败）：{err}");
    assert!(
        err.contains("解析 tar 失败") && err.contains("不是有效 tar"),
        "应明确不是有效 tar（不得误报缺 target.toml）：{err}"
    );
    assert!(
        !err.contains("缺 `target.toml`"),
        "垃圾 tar 不应报缺 target.toml：{err}"
    );

    // ⑥ target.toml 的 triple 含路径分隔符 → exit 2 + 拒绝安装；不产生 targets 外目录/文件
    let evil = pkg.join("evil");
    std::fs::create_dir_all(&evil).expect("建 evil");
    std::fs::write(
        evil.join("target.toml"),
        "[target]\ntriple = \"../evil-triple\"\npointer_bits = 64\nhost = false\nsource = \"t\"\n",
    )
    .expect("写 evil target.toml");
    let (code, _, err) = run_in(&home, &["target", "add", "--file", &evil.to_string_lossy()]);
    assert_eq!(code, Some(2), "triple 含路径分隔符应 exit 2：{err}");
    assert!(
        err.contains("路径分隔符") && err.contains("拒绝安装"),
        "应说明路径分隔符并拒绝：{err}"
    );
    assert!(
        !home.join("evil-triple").exists() && !home.join("targets/evil-triple").exists(),
        "不得在 targets 之外创建 evil-triple"
    );

    // ⑦ 正路径 + 重复安装：装一次 exit 0；再装 exit 1「已经装过了…remove」；remove 后可重装。
    let good = pkg.join("good");
    std::fs::create_dir_all(&good).expect("建 good");
    std::fs::write(
        good.join("target.toml"),
        "[target]\ntriple = \"good-unknown-none\"\npointer_bits = 64\nhost = false\nsource = \"t\"\n",
    )
    .expect("写 good target.toml");
    std::fs::write(good.join("f.txt"), b"f").expect("写 f");
    let (code, out, err) = run_in(&home, &["target", "add", "--file", &good.to_string_lossy()]);
    assert_eq!(code, Some(0), "正路径应 exit 0：{out}{err}");
    let (code, _, err) = run_in(&home, &["target", "add", "--file", &good.to_string_lossy()]);
    assert_eq!(code, Some(1), "重复安装应 exit 1：{err}");
    assert!(
        err.contains("已经装过了") && err.contains("remove"),
        "应提示已装过并指向 remove：{err}"
    );
    let (code, _, err) = run_in(&home, &["target", "remove", "good-unknown-none"]);
    assert_eq!(code, Some(0), "remove 应成功：{err}");
    let (code, _, err) = run_in(&home, &["target", "add", "--file", &good.to_string_lossy()]);
    assert_eq!(code, Some(0), "remove 后可重装：{err}");

    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 第 372 轮：**`target.toml` 带 UTF-8 BOM** 也能 `target add --file`（旧代码「target.toml 第 1 行：
/// 不是 key = value」）；安装后 list 可见、可 remove。
#[test]
fn bom_in_target_toml_is_tolerated() {
    let home = target_home("bom");
    let pkg = std::env::temp_dir().join(format!("lanc-targets-bom-pkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(&pkg).expect("建目标包目录");
    let bom = [0xEFu8, 0xBB, 0xBF];
    let mut toml_bytes = bom.to_vec();
    toml_bytes.extend_from_slice(
        b"[target]\ntriple = \"bom-unknown-none\"\npointer_bits = 64\nhost = false\nsource = \"bom-test\"\n",
    );
    std::fs::write(pkg.join("target.toml"), &toml_bytes).expect("写 BOM target.toml");
    let (code, out, err) = run_in(&home, &["target", "add", "--file", &pkg.to_string_lossy()]);
    assert_eq!(
        code,
        Some(0),
        "BOM target.toml 的 `target add --file` 应 exit 0：{out}{err}"
    );
    assert!(
        home.join("targets/bom-unknown-none/target.toml").is_file(),
        "应安装到 targets/bom-unknown-none/"
    );
    let (_, listed, _) = run_in(&home, &["target", "list"]);
    assert!(
        listed.contains("bom-unknown-none"),
        "装完应能 list 到：{listed}"
    );
    let (code, _, err) = run_in(&home, &["target", "remove", "bom-unknown-none"]);
    assert_eq!(code, Some(0), "remove 应成功：{err}");
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 第 379 轮：**`pkg lock` / `pkg verify` 路径依赖端到端 + 确定性 + 漂移检测**——此前只有 `pkg.rs` 单测
/// （解析/渲染/环）与 366 的无依赖 D12 端到端；「app → liba → libb 两级 path 依赖 → lock 列出 2 条且排序 →
/// 第二次 lock 逐字节相同 → verify 0 → 改 libb 版本 verify 1 `E-PKG-LOCK` → 重 lock 后 verify 0 → 删依赖
/// verify 1 → relock 0 条 → verify 0」整条链未端到端；缺依赖路径错误也未覆盖。
#[test]
fn lanc_pkg_lock_verify_with_path_deps_end_to_end() {
    let root = std::env::temp_dir().join(format!("lanc-pkg-deps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let write = |rel: &str, text: &str| {
        let p = root.join(rel);
        if let Some(par) = p.parent() {
            std::fs::create_dir_all(par).expect("建目录");
        }
        std::fs::write(&p, text).expect("写文件");
    };
    write("app/src/main.man", "fn main() i64 {\n    return 0\n}\n");
    write("liba/src/main.man", "fn main() i64 {\n    return 0\n}\n");
    write("libb/src/main.man", "fn main() i64 {\n    return 0\n}\n");
    let app_deps = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nliba = { path = \"../liba\" }\n";
    write("app/mans.toml", app_deps);
    write(
        "liba/mans.toml",
        "[package]\nname = \"liba\"\nversion = \"0.2.0\"\n\n[dependencies]\nlibb = { path = \"../libb\" }\n",
    );
    write(
        "libb/mans.toml",
        "[package]\nname = \"libb\"\nversion = \"0.3.0\"\n",
    );
    let app = root.join("app");
    let run = |args: &[&str]| -> (Option<i32>, String, String) {
        let out = Command::new(lanc())
            .args(args)
            .current_dir(&app)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 lanc");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① lock：两级路径依赖 → 2 条、liba 在 libb 前、source=path+../x、确定性头。
    let (code, out, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(0), "pkg lock 应 exit 0：{out}{err}");
    assert!(
        out.contains("已写") && out.contains("2 个依赖"),
        "lock 输出应说明 2 个依赖：{out}"
    );
    let lock1 = std::fs::read(app.join("mans.lock")).expect("读 mans.lock");
    let text1 = String::from_utf8_lossy(&lock1).to_string();
    assert!(
        text1.contains("复现性契约"),
        "lock 应有确定性契约头：{text1}"
    );
    assert!(
        text1.contains("name = \"liba\"")
            && text1.contains("version = \"0.2.0\"")
            && text1.contains("source = \"path+../liba\""),
        "lock 应含 liba 0.2.0 / path+../liba：{text1}"
    );
    assert!(
        text1.contains("name = \"libb\"")
            && text1.contains("version = \"0.3.0\"")
            && text1.contains("source = \"path+../libb\""),
        "lock 应含 libb 0.3.0 / path+../libb：{text1}"
    );
    let p_liba = text1.find("name = \"liba\"").expect("liba 条目");
    let p_libb = text1.find("name = \"libb\"").expect("libb 条目");
    assert!(
        p_liba < p_libb,
        "lock 条目应按名字排序（liba 在 libb 前）：{text1}"
    );

    // ② 再次 lock：逐字节相同（确定性）。
    let (code, _, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(0), "重复 pkg lock 应 exit 0：{err}");
    assert_eq!(
        std::fs::read(app.join("mans.lock")).expect("再读 mans.lock"),
        lock1,
        "两次 pkg lock 应逐字节相同"
    );

    // ③ verify：一致 → 0。
    let (code, _, err) = run(&["pkg", "verify"]);
    assert_eq!(code, Some(0), "一致时 pkg verify 应 exit 0：{err}");

    // ④ 改 libb 版本 0.3.0 → 0.3.1：verify 应 exit 1 + E-PKG-LOCK；重 lock 后 verify 0 且锁里是新版本。
    write(
        "libb/mans.toml",
        "[package]\nname = \"libb\"\nversion = \"0.3.1\"\n",
    );
    let (code, _, err) = run(&["pkg", "verify"]);
    assert_eq!(code, Some(1), "依赖版本漂移时 verify 应 exit 1：{err}");
    assert!(
        err.contains("E-PKG-LOCK") && err.contains("不一致") && err.contains("pkg lock"),
        "应报 E-PKG-LOCK 并提示重跑 pkg lock：{err}"
    );
    let (code, _, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(0), "重 lock 应 exit 0：{err}");
    let (code, _, err) = run(&["pkg", "verify"]);
    assert_eq!(code, Some(0), "重 lock 后 verify 应 exit 0：{err}");
    let text2 = std::fs::read_to_string(app.join("mans.lock")).expect("读新 mans.lock");
    assert!(
        text2.contains("version = \"0.3.1\""),
        "重 lock 应写入 0.3.1：{text2}"
    );

    // ⑤ 删掉依赖（只留 [package]）：verify 应 exit 1（锁里还有 2 条）；relock → 0 个依赖、verify 0。
    write(
        "app/mans.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
    );
    let (code, _, err) = run(&["pkg", "verify"]);
    assert_eq!(code, Some(1), "删除依赖后 verify 应 exit 1：{err}");
    assert!(err.contains("E-PKG-LOCK"), "应报 E-PKG-LOCK：{err}");
    let (code, out, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(0), "删依赖后 relock 应 exit 0：{out}{err}");
    assert!(out.contains("0 个依赖"), "relock 应说明 0 个依赖：{out}");
    let (code, _, err) = run(&["pkg", "verify"]);
    assert_eq!(code, Some(0), "0 依赖时 verify 应 exit 0：{err}");

    // ⑥ 依赖路径不存在 → pkg lock exit 1 + E-PKG-MANIFEST + 读不到 …mans.toml。
    write(
        "app/mans.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nlibx = { path = \"../nope\" }\n",
    );
    let (code, _, err) = run(&["pkg", "lock"]);
    assert_eq!(code, Some(1), "缺依赖路径时 lock 应 exit 1：{err}");
    assert!(
        err.contains("E-PKG-MANIFEST") && err.contains("mans.toml"),
        "应报 E-PKG-MANIFEST 且指出读不到 mans.toml：{err}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

// ------------------------------------------------- L7p：便携包自检（doctor D16）

/// D16 的两条**负**路径：manifest 的 sha256 不符 → `[FAIL] E-DOCTOR-MANIFEST` 退 1；
/// 没有 manifest.json → `[skip]`（不是便携布局，不算错）。
///
/// 正路径（哈希正确 → `[ok]`）由 `dist/package.ps1` 打出来的真包覆盖：
/// 集成测试拿不到二进制内部的 `sha256::hex_digest`（不在同一个 crate 里），
/// 所以这里只锁"抓到不一致"和"不误报"。SHA-256 本体由 `sha256.rs` 的
/// 4 条 FIPS 向量单测保证（空串 / abc / 两块的串 / 100 万个 'a'）。
#[test]
fn doctor_detects_a_tampered_portable_package() {
    let root = std::env::temp_dir().join(format!("lanc-portable-check-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    // 把当前的 lanc 拷成"便携包里的 bin/lanc"；manifest 里的哈希故意写错
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    std::fs::write(root.join("README.md"), b"hello").expect("写 README");
    let manifest = r#"{"schema":1,"files":[{"path":"README.md","bytes":5,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}"#;
    std::fs::write(root.join("manifest.json"), manifest).expect("写 manifest");

    let out = Command::new(root.join("bin/lanc.exe"))
        .arg("doctor")
        .env("MAN_HOME", root.join("home"))
        .output()
        .expect("跑 portable doctor");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("E-DOCTOR-MANIFEST"),
        "哈希不符要报 E-DOCTOR-MANIFEST：{text}"
    );
    assert!(text.contains("README.md"), "要指出是哪个文件：{text}");
    assert_eq!(out.status.code(), Some(1), "有 error 就退 1：{text}");

    // 没有 manifest.json：跳过，不报错
    let plain = std::env::temp_dir().join(format!("lanc-portable-plain-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&plain);
    std::fs::create_dir_all(plain.join("bin")).expect("建 bin");
    std::fs::copy(lanc(), plain.join("bin/lanc.exe")).expect("拷 lanc");
    let out2 = Command::new(plain.join("bin/lanc.exe"))
        .arg("doctor")
        .env("MAN_HOME", plain.join("home"))
        .output()
        .expect("跑 plain doctor");
    let text2 = String::from_utf8_lossy(&out2.stdout);
    assert!(
        text2.contains("[skip]") && text2.contains("D16"),
        "没 manifest 要 skip 而不是报错：{text2}"
    );
    assert!(!text2.contains("E-DOCTOR-MANIFEST"), "不该误报：{text2}");

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&plain);
}
/// 第 376 轮：**D16 校验 manifest 的 `bytes` 字段**（`dist/package.ps1`/`package.sh` 都会写）——此前只校
/// sha256：清单里 `bytes` 写错/陈旧（sha 对但 bytes 错）D16 仍 `[ok]`。现在：`bytes` 存在时必须是非负整数且
/// 等于实际大小（不符 → `E-DOCTOR-MANIFEST`）；`bytes` 非法（字符串等）→ error；缺 `bytes` 仍按旧行为只校 sha。
#[test]
fn doctor_d16_checks_manifest_bytes_when_present() {
    let root = std::env::temp_dir().join(format!("lanc-portable-bytes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    std::fs::write(root.join("README.md"), b"hello").expect("写 README"); // 5 字节
                                                                          // "hello" 的 sha256（与 package 无关，按内容写死便于与 bytes 解耦）。
    let sha_hello = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let manifest = |bytes_field: &str| -> String {
        format!(
            "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\"{bytes_field},\"sha256\":\"{sha_hello}\"}}]}}"
        )
    };
    let doctor = |m: &str| -> (Option<i32>, String, String) {
        std::fs::write(root.join("manifest.json"), m).expect("写 manifest");
        let out = Command::new(root.join("bin/lanc.exe"))
            .arg("doctor")
            .env("MAN_HOME", root.join("home"))
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 portable doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① bytes 不符（6 vs 实际 5，sha 正确）→ error 并点名 bytes 不符；旧代码只校 sha → [ok] exit 0。
    let (code, text, err) = doctor(&manifest(",\"bytes\":6"));
    assert_eq!(code, Some(1), "bytes 不符应 exit 1：{text}{err}");
    assert!(
        text.contains("E-DOCTOR-MANIFEST")
            && text.contains("bytes 不符")
            && text.contains("README.md"),
        "应报 E-DOCTOR-MANIFEST 且指出 README.md bytes 不符：{text}"
    );

    // ② bytes 正确（5）→ D16 [ok]、exit 0。
    let (code, text, err) = doctor(&manifest(",\"bytes\":5"));
    assert_eq!(code, Some(0), "bytes 正确应 exit 0：{text}{err}");
    assert!(
        text.contains("[ok]") && text.contains("D16") && text.contains("便携包完整"),
        "D16 应 [ok]：{text}"
    );

    // ③ bytes 非法（字符串）→ error（畸形条目不得静默跳过）。
    let (code, text, _) = doctor(&manifest(",\"bytes\":\"5\""));
    assert_eq!(code, Some(1), "bytes 非整数应 exit 1：{text}");
    assert!(
        text.contains("E-DOCTOR-MANIFEST") && text.contains("bytes 字段非法"),
        "应报 bytes 字段非法：{text}"
    );

    // ④ 缺 bytes（只有 path+sha256）→ 旧行为不变：D16 [ok] exit 0（兼容手写/旧清单）。
    let (code, text, err) = doctor(&manifest(""));
    assert_eq!(code, Some(0), "缺 bytes 应仍 exit 0：{text}{err}");
    assert!(
        text.contains("[ok]") && text.contains("D16") && text.contains("便携包完整"),
        "缺 bytes 时 D16 应 [ok]：{text}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

// ------------------------------------------------- L7c：--loop-vec-width auto

/// `auto` 按 target 原生位宽推 VF：x86_64（SSE2 128 位）/ i64 元素 → **2**；
/// 显式数字优先；非 x86/arm 的 triple 不猜（不发提示）。
#[test]
fn loop_vec_width_auto_derives_from_the_target() {
    let src = source(
        "lvw.man",
        "fn f(n: i64) i64 {\n    let mut acc: i64 = 0\n    let mut i: i64 = 0\n    while i < n {\n        acc = acc + i\n        i = i + 1i64\n    }\n    return acc\n}\n",
    );
    let width_of = |args: &[&str]| -> String {
        // 这些用例只看循环向量宽度提示；关掉溢出检查避免要求 panic_handler。
        let mut all: Vec<&str> = args.to_vec();
        all.push("--overflow-checks=off");
        let (ok, out) = compile_stdout(&all, &src);
        assert!(ok, "emit-ir 应该成功：{out}");
        out.lines()
            .find(|l| l.contains("llvm.loop.vectorize.width"))
            .unwrap_or("")
            .trim()
            .to_string()
    };

    // x86_64 基线 SSE2 = 128 位；i64 元素 → VF 2
    let auto_x86 = width_of(&["--emit-ir", "-O2", "--loop-vec-width", "auto"]);
    assert!(
        auto_x86.ends_with("i32 2}"),
        "x86_64 上 i64 循环的 auto 应该是 2：{auto_x86}"
    );

    // 显式数字优先于 auto（两个都给时也不该混）
    let explicit = width_of(&["--emit-ir", "-O2", "--loop-vec-width", "4"]);
    assert!(
        explicit.ends_with("i32 4}"),
        "显式 4 应该原样生效：{explicit}"
    );

    // aarch64 的 NEON 也是 128 位 → 同样是 2
    let auto_arm = width_of(&[
        "--emit-ir",
        "-O2",
        "--loop-vec-width",
        "auto",
        "--target",
        "aarch64-unknown-linux-gnu",
    ]);
    assert!(
        auto_arm.ends_with("i32 2}"),
        "aarch64 上 i64 循环的 auto 也应该是 2：{auto_arm}"
    );

    // 默认给简单循环原生宽度 4；`--loop-vec-width 0` 显式关掉
    let (ok, out) = compile_stdout(&["--emit-ir", "-O2", "--overflow-checks=off"], &src);
    assert!(ok);
    assert!(
        out.contains("vectorize.width\", i32 4"),
        "默认应给简单循环宽度 4：{out}"
    );
    let (ok0, out0) = compile_stdout(
        &[
            "--emit-ir",
            "-O2",
            "--loop-vec-width",
            "0",
            "--overflow-checks=off",
        ],
        &src,
    );
    assert!(ok0);
    assert!(
        !out0.contains("vectorize.width"),
        "显式 0 应该关掉宽度提示：{out0}"
    );
}
// ------------------------------------------------- L7p：安装器骨架

/// 安装器脚本的**静态契约**：不装则不能谎称"支持"。
///
/// 这里只做纯文本断言（不依赖 Inno/平台），重点锁规范 s3.9 的三条：
/// per-user 安装、只改 PATH、不覆盖系统 LLVM/不改 shell profile。
#[test]
fn installer_scripts_keep_the_documented_promises() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let iss = std::fs::read_to_string(root.join("dist/windows/inno.iss"))
        .expect("应在 dist/windows/inno.iss");
    // per-user：装到 {localappdata}，不要管理员
    assert!(
        iss.contains("DefaultDirName={localappdata}"),
        "要 per-user 目录：{iss}"
    );
    assert!(iss.contains("PrivilegesRequired=lowest"), "不要 UAC 提权");
    // 只动用户 PATH
    assert!(iss.contains("ChangesEnvironment=yes"), "要声明会改环境");
    assert!(iss.contains("HKCU"), "只写 HKCU");
    assert!(!iss.contains("HKLM"), "不该碰 HKLM");
    // 装的是便携包里的东西
    assert!(
        iss.contains("manifest.json"),
        "manifest 要一起装（D16 靠它）"
    );
    // 有卸载器
    assert!(
        iss.contains("[UninstallRun]") || iss.contains("{uninstallexe}"),
        "要有卸载"
    );

    let sh = std::fs::read_to_string(root.join("dist/linux/install.sh"))
        .expect("应在 dist/linux/install.sh");
    assert!(sh.starts_with("#!/bin/sh"), "POSIX sh");
    assert!(sh.contains("set -eu"), "要 fail-fast");
    // 明确不做的事（写进脚本注释，避免以后有人"顺手"加上）
    assert!(
        sh.contains("does NOT edit your shell profile") || sh.contains("we did NOT edit it"),
        "要说明不改 shell profile"
    );
    assert!(
        !sh.contains(".bashrc") || sh.contains("NOT"),
        "不该去写 .bashrc"
    );
    // 装前自检：包不完整要拒绝，不能装半套
    assert!(
        sh.contains("manifest.json missing"),
        "缺 manifest 要拒绝安装"
    );
    assert!(sh.contains("--uninstall"), "要能卸载");
}

/// `install.sh` 真跑一遍（**有 sh 才跑**：Windows 上通常没有，跳过并说明）。
///
/// 用假的 `bin/lanc`（一个 shell 脚本）避免在 Linux 上依赖真实二进制；
/// 这样测的是**安装器自己的机制**（复制/软链/卸载），不是编译器。
/// B5-R25：包 `manifest.json` 带真实 `files`（path/bytes/sha256）——repair 485 起 `install.sh`
/// 先校验 payload（FI-FIND-01；无 files 列表/哈希不符即拒绝），夹具需给出固定内容哈希。
#[test]
fn install_sh_installs_and_uninstalls() {
    // 找一个能用的 sh：PATH 里的，或 git 自带的 usr/bin/sh.exe
    let mut sh: Option<(PathBuf, Option<String>)> = None;
    if Command::new("sh").arg("-c").arg("true").output().is_ok() {
        sh = Some((PathBuf::from("sh"), None));
    } else if let Ok(home) = std::env::var("USERPROFILE") {
        let git_sh = PathBuf::from(&home).join("git/usr/bin/sh.exe");
        if git_sh.is_file() {
            let git_bin = PathBuf::from(&home).join("git/usr/bin");
            // git 的 sh 需要它的 coreutils（sed/dirname）在 PATH 上
            // git-bash 的 PATH 用 `:` 分隔，且要正斜杠（`;` + 反斜杠会被当成一个路径）
            let git_bin_posix = git_bin.display().to_string().replace('\\', "/");
            let path = format!(
                "{git_bin_posix}:{}",
                std::env::var("PATH").unwrap_or_default()
            );
            sh = Some((git_sh, Some(path)));
        }
    }
    let Some((sh_exe, path_override)) = sh else {
        eprintln!("跳过：本机没有可用的 sh（Windows 上通常没有）");
        return;
    };

    let root = std::env::temp_dir().join(format!("lanc-install-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pkg = root.join("pkg");
    std::fs::create_dir_all(pkg.join("bin")).expect("建包目录");
    // 假的 lanc：能被 `sh -n` 与 `--version` 用即可
    std::fs::write(
        pkg.join("bin/lanc"),
        "#!/bin/sh\necho 'lanc 0.1.0 (fake)'\n",
    )
    .expect("写假 lanc");
    std::fs::write(pkg.join("README.md"), b"readme").expect("write readme");
    std::fs::write(
        pkg.join("mans.toml"),
        b"[package]\nname=\"x\"\nversion=\"0.1.0\"\n",
    )
    .expect("write mans");
    // B5-R25（修复 485 联动）：repair 485 起 `install.sh` 会按包内 `manifest.json` 的 `files`
    // （path/bytes/sha256）校验 payload（FI-FIND-01）——夹具必须给出真实哈希，否则拒绝安装。
    // 固定夹具内容对应哈希（若改假 lanc/README/mans 文本须同步更新；install.sh 本身不列入）。
    let fixture_manifest = concat!(
        "{\"schema\":1,\"files\":[",
        "{\"path\":\"bin/lanc\",\"bytes\":35,\"sha256\":\"b2e885abbd583e4633139031c942983da6a9d96f2e20b1e7b709b19e05e644a6\"},",
        "{\"path\":\"README.md\",\"bytes\":6,\"sha256\":\"711a6108ba2ce6ca93dd47d6817f2361db10d8ab6eec89460b2dfc2c325efabe\"},",
        "{\"path\":\"mans.toml\",\"bytes\":35,\"sha256\":\"0de0c47146f288c51e198ab9c1b893acbf933f76ab763e898f7f41f758f671d5\"}",
        "]}"
    );
    std::fs::write(pkg.join("manifest.json"), fixture_manifest).expect("write manifest");
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::copy(
        repo_root.join("dist/linux/install.sh"),
        pkg.join("install.sh"),
    )
    .expect("拷 install.sh");

    // B5-R25：repair 485 起 `install.sh` 校验 payload 需要 sha256 工具（sha256sum/shasum/openssl）。
    // Linux CI 有原生 sha256sum；Windows/git-bash 常没有 → 提供测试 stub（certutil/python 回退），
    // 仅当原生工具不存在时启用（放在 PATH 最前；脚本用 `sh -c chmod +x` 赋可执行位）。
    let base_path = path_override
        .clone()
        .unwrap_or_else(|| std::env::var("PATH").unwrap_or_default());
    let native_hash = Command::new(&sh_exe)
        .env("PATH", &base_path)
        .args([
            "-c",
            "command -v sha256sum >/dev/null 2>&1 || command -v shasum >/dev/null 2>&1 || command -v openssl >/dev/null 2>&1",
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let effective_path = if native_hash {
        base_path
    } else {
        let stub_dir = root.join("stubbin");
        std::fs::create_dir_all(&stub_dir).expect("建 stub 目录");
        let stub = stub_dir.join("sha256sum");
        std::fs::write(
            &stub,
            r#"#!/bin/sh
if command -v certutil >/dev/null 2>&1; then
  certutil -hashfile "$1" SHA256 2>/dev/null | sed -n '2p' | tr -d ' \r' | tr 'A-F' 'a-f'
  exit 0
fi
if command -v python >/dev/null 2>&1; then
  python -c 'import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
  exit 0
fi
if command -v python3 >/dev/null 2>&1; then
  python3 -c 'import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
  exit 0
fi
exit 1
"#,
        )
        .expect("写 sha256sum stub");
        // MSYS/git-bash 只可靠识别 POSIX 形式路径（`/c/...`）；纯 `C:/...` 在非前缀位置可能不被搜索
        // （实测：PATH 以 /tmp/stub 开头时 `C:/.../git/usr/bin` 不生效 → mkdir not found）。转 POSIX 段。
        let to_posix = |s: &str| -> String {
            let p = s.replace('\\', "/");
            if p.len() >= 2 && p.as_bytes()[1] == b':' {
                format!("/{}{}", p[..1].to_ascii_lowercase(), &p[2..])
            } else {
                p
            }
        };
        let stub_posix = to_posix(&stub_dir.display().to_string());
        // base_path 以 git-bash 的 usr/bin 开头（`<git_bin>:<Windows PATH>`）；把 git_bin 段转 POSIX，
        // 其余 Windows PATH 段保留（MSYS 会自行把盘符段映射成 /c/...）。
        let rest = match path_override.as_deref() {
            // path_override 形如 `C:/.../git/usr/bin:<Windows PATH>`；注意不能按第一个 `:` 切
            // （会切在盘符 `C:` 上）→ 从索引 2 起找分隔冒号。
            Some(p) => match p[2..].find(':') {
                Some(i) => {
                    let cut = 2 + i;
                    format!("{}:{}", to_posix(&p[..cut]), &p[cut + 1..])
                }
                None => to_posix(p),
            },
            None => std::env::var("PATH").unwrap_or_default(),
        };
        format!("{stub_posix}:{rest}")
    };

    let prefix = root.join("pfx");
    let mut cmd = Command::new(&sh_exe);
    cmd.env("PATH", &effective_path);
    // 先 `sh -n`：语法错就别装了
    let syntax = cmd
        .arg("-n")
        .arg(pkg.join("install.sh"))
        .output()
        .expect("跑 sh -n");
    assert!(
        syntax.status.success(),
        "install.sh 语法错：{}",
        String::from_utf8_lossy(&syntax.stderr)
    );

    let mut cmd = Command::new(&sh_exe);
    cmd.env("PATH", &effective_path);
    let out = cmd
        .arg(pkg.join("install.sh"))
        .args(["--prefix", &prefix.to_string_lossy()])
        .output()
        .expect("跑 install.sh");
    assert!(
        out.status.success(),
        "安装应该成功：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        prefix.join("lib/man/bin/lanc").is_file(),
        "要装到 <prefix>/lib/man/bin/lanc"
    );
    assert!(
        prefix.join("bin/lanc").exists(),
        "要在 <prefix>/bin/lanc 建软链"
    );

    // 卸载：文件与软链都要没了
    let mut cmd = Command::new(&sh_exe);
    cmd.env("PATH", &effective_path);
    let out = cmd
        .arg(pkg.join("install.sh"))
        .args(["--prefix", &prefix.to_string_lossy(), "--uninstall"])
        .output()
        .expect("跑 install.sh --uninstall");
    assert!(out.status.success(), "卸载应该成功");
    assert!(!prefix.join("lib/man").exists(), "卸载要删掉 lib/man");
    assert!(!prefix.join("bin/lanc").exists(), "卸载要删掉软链");

    let _ = std::fs::remove_dir_all(&root);
}
/// 第 163 轮（P0 修复）：**带接收者的方法 + 额外参数**曾把第一个参数错当成接收者类型。
///
/// 根因：`resolve.rs::build_fn` 构造 `param_types = [receiver, p1, p2, ...]` 后，
/// 接收者分支没有消费 `ty_iter` 的第 0 项，参数循环从接收者类型开始取 →
/// `fn add(&self, k: i64)` 里 `k` 被当成 `&P`：`p.add(4i64)` 报
/// "方法实参需要 `&P`，却得到 `i64`"，方法体里 `self.x + k` 也按 `&P` 检查。
/// 无参方法（`total(&self)`）不受影响，所以 D65/D67 的测试没抓到。
/// 本测试同时覆盖：固有 `&self`/`&mut self`/`self` + trait 静态分派 + `&dyn Trait`，
/// 以及修复后错类型/错参数个数仍必须报错（不能变成不检查）。
#[test]
fn methods_with_receiver_and_parameters_are_typed_correctly() {
    let src = source(
        "method_args.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct P {\n    x: i64,\n    y: i64,\n}\nimpl P {\n    fn add(&self, k: i64) i64 {\n        return self.x + k\n    }\n    fn add_to(&mut self, k: i64) {\n        self.x = self.x + k\n    }\n    fn consume(self, k: i64) i64 {\n        return self.x + k\n    }\n}\ntrait T {\n    fn mix(&self, k: i64) i64\n}\nimpl T for P {\n    fn mix(&self, k: i64) i64 {\n        return self.x * k\n    }\n}\nfn main() i64 {\n    let mut p = P(3i64, 2i64)\n    let a = p.add(4i64)\n    p.add_to(5i64)\n    let b = p.x\n    let c = p.mix(2i64)\n    let d = P(10i64, 0i64).consume(5i64)\n    let dynp: &dyn T = &p as &dyn T\n    let e = dynp.mix(3i64)\n    print(\"@{a} @{b} @{c} @{d} @{e}\")\n    return 0i64\n}\n",
    );
    for opt in ["-O0", "-O2"] {
        let (ok, out) = compile_stdout(&[opt, "--run"], &src);
        assert!(ok, "{opt} 方法带参数应能跑：{out}");
        assert_eq!(out.trim(), "7 8 16 15 24", "{opt} 方法参数结果不对：{out}");
    }
    let bad_type = source(
        "method_bad_type.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct P {\n    x: i64,\n}\nimpl P {\n    fn add(&self, k: i64) i64 {\n        return self.x + k\n    }\n}\nfn main() i64 {\n    let p = P(1i64)\n    let _r = p.add(true)\n    return 0i64\n}\n",
    );
    let (ok, err) = compile(&["--check"], &bad_type);
    assert!(
        !ok && err.contains("E-TYPE-MISMATCH"),
        "错参类型应报 E-TYPE-MISMATCH：{err}"
    );
    let bad_arity = source(
        "method_bad_arity.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct P {\n    x: i64,\n}\nimpl P {\n    fn add(&self, k: i64) i64 {\n        return self.x + k\n    }\n}\nfn main() i64 {\n    let p = P(1i64)\n    let _r = p.add(1i64, 2i64)\n    return 0i64\n}\n",
    );
    let (ok, err) = compile(&["--check"], &bad_arity);
    assert!(
        !ok && err.contains("E-CALL-ARITY"),
        "错参个数应报 E-CALL-ARITY：{err}"
    );
}

/// 第 163 轮（P0 修复）：`print`/`format` 插值 **bool 变量**曾把 i8 栈值当 i1 传给 helper
/// → clang 报 "defined with type 'i8' but expected 'i1'"（语义层接受、代码生成拒绝 = P0）。
/// bool 字面量走 i1 常量所以没暴露；变量走 `load i8`。修法：`bool_to_i1`（i8 → `icmp ne 0`）。
#[test]
fn format_and_print_interpolate_bool_variables() {
    let src = source(
        "bool_fmt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let t = 1i64 < 2i64\n    let f = 2i64 < 1i64\n    print(\"@{t} @{f} @{true} @{false}\")\n    let _s = format(\"@{t}/@{f}\")\n    return 0i64\n}\n",
    );
    for opt in ["-O0", "-O2"] {
        let (ok, out) = compile_stdout(&[opt, "--run"], &src);
        assert!(ok, "{opt} bool 变量插值应能跑：{out}");
        assert_eq!(out.trim(), "true false true false", "{opt} 输出不对：{out}");
    }
}

// ------------------------------------------------- L6 余项：DWARF 行表（`-g`）

/// `-g` 必须让产物的 `.debug_line` 里有**我们的源文件与行号**。
///
/// 这是 `lanc dap` 的前置：没有行表就没有断点地址。粒度是**函数入口**
/// （MIR 的语句还没有 span），所以断言"文件对 + 行号是那几条"就够了。
#[test]
fn debug_info_produces_a_dwarf_line_table() {
    let Some(dwarfdump) = find_tool("llvm-dwarfdump") else {
        eprintln!("跳过：没有 llvm-dwarfdump");
        return;
    };
    let src = source(
        "dwarf.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn add(a: i64, b: i64) i64 {\n    return a + b\n}\n\nfn main() i64 {\n    return add(1i64, 2i64)\n}\n",
    );
    let exe = src.with_extension("exe");
    let out = Command::new(lanc())
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "带 -g 应该能编译：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let dump = Command::new(&dwarfdump)
        .arg("--debug-line")
        .arg(&exe)
        .output()
        .expect("跑 llvm-dwarfdump");
    let text = String::from_utf8_lossy(&dump.stdout);
    assert!(text.contains("dwarf.man"), "行表里要有源文件名：{text}");
    // 行表每行形如 `0x...1000      4      0      1 ...`
    let lines: Vec<u32> = text
        .lines()
        .filter(|l| l.trim_start().starts_with("0x"))
        .filter_map(|l| l.split_whitespace().nth(1).and_then(|s| s.parse().ok()))
        .collect();
    assert!(!lines.is_empty(), "行表不能是空的：{text}");
    for expect in [2u32, 6, 10] {
        assert!(
            lines.contains(&expect),
            "缺少第 {expect} 行（函数入口）：{lines:?}"
        );
    }

    // `.debug_info` 里要能查到函数（DAP 的 stackTrace 靠它）
    let info = Command::new(&dwarfdump)
        .arg("--debug-info")
        .arg(&exe)
        .output()
        .expect("跑 llvm-dwarfdump --debug-info");
    let info_text = String::from_utf8_lossy(&info.stdout);
    assert!(
        info_text.contains("DW_TAG_subprogram") && info_text.contains("l.add"),
        "debug_info 要有子程序：{info_text}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// 第 162/180 轮（DAP 局部变量/参数）：`-g` 必须在 `.debug_info` 里发出**标量**参数/局部变量
/// （位置 `DW_OP_fbreg`，-O0 栈槽）；第 180 轮起 `String` 也发合成聚合类型（`ptr/len/cap`）。
#[test]
fn debug_info_emits_scalar_and_string_locals() {
    let Some(dwarfdump) = find_tool("llvm-dwarfdump") else {
        eprintln!("跳过：没有 llvm-dwarfdump");
        return;
    };
    let src = source(
        "dapvars.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn add(a: i64, b: i64) i64 {\n    let c = a + b\n    let d = c * 2i64\n    return d\n}\n\nfn str_local() i64 {\n    let ss = string_new()\n    return 0i64\n}\n\nfn main() i64 {\n    let x = add(3i64, 4i64)\n    return x\n}\n",
    );
    let exe = src.with_extension("exe");
    let out = Command::new(lanc())
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "带 -g 应该能编译：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dump = Command::new(&dwarfdump)
        .arg("--debug-info")
        .arg(&exe)
        .output()
        .expect("跑 llvm-dwarfdump --debug-info");
    let text = String::from_utf8_lossy(&dump.stdout);
    assert!(text.contains("DW_TAG_variable"), "要有变量 DIE：{text}");
    for name in ["a", "b", "c", "d", "x"] {
        assert!(
            text.contains(&format!("DW_AT_name\t(\"{name}\")")),
            "缺少变量 {name}：{text}"
        );
    }
    assert!(text.contains("DW_OP_fbreg"), "变量位置应是 fbreg：{text}");
    assert!(
        text.contains("DW_AT_type\t(0x") && text.contains("\"i64\""),
        "变量要有 i64 类型"
    );
    // 第 180 轮：String 局部变量以合成聚合发出（ss 是 String；DAP 显示 ptr/len/cap 元数据）。
    assert!(
        text.contains("DW_AT_name\t(\"ss\")"),
        "String 局部变量应进 DWARF：{text}"
    );
    assert!(
        text.contains("DW_TAG_structure_type")
            && text.contains("DW_AT_name\t(\"String\")")
            && text.contains("DW_AT_name\t(\"ptr\")")
            && text.contains("DW_AT_name\t(\"len\")")
            && text.contains("DW_AT_name\t(\"cap\")"),
        "String 应有 ptr/len/cap 合成聚合类型：{text}"
    );
    // 非 -g 的 IR 里不应出现调试变量元数据（不能给正常构建增加负担）。
    let ir = Command::new(lanc())
        .args(["--emit-ir"])
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    let ir_text = String::from_utf8_lossy(&ir.stdout);
    assert!(
        !ir_text.contains("DILocalVariable") && !ir_text.contains("llvm.dbg.declare"),
        "非 -g 构建不该发变量调试元数据：{ir_text}"
    );
    // -g 的 IR 里两者都要有（供 DAP 与排查）。
    let ir_g = Command::new(lanc())
        .args(["-g", "--emit-ir"])
        .arg(&src)
        .output()
        .expect("跑 lanc -g --emit-ir");
    let ir_g_text = String::from_utf8_lossy(&ir_g.stdout);
    assert!(
        ir_g_text.contains("DILocalVariable") && ir_g_text.contains("llvm.dbg.declare"),
        "-g 的 IR 要有 DILocalVariable + dbg.declare：{ir_g_text}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// 第 221/222 轮（DAP 聚合指针）：`-g` 的 DWARF 里聚合/枚举 pointee 的指针要发**真实 baseType**
/// （`*const Point`→`Point *`、`*const Msg`→`Msg *`；供 DAP `*p` 解引用）；自引用结构体
/// `struct Node { next: *const Node }` 的字段指针是 `Node *`（前向引用结构体 DIE，不再回退 `void *`）。
#[test]
fn debug_info_emits_aggregate_pointer_types() {
    let Some(dwarfdump) = find_tool("llvm-dwarfdump") else {
        eprintln!("跳过：没有 llvm-dwarfdump");
        return;
    };
    let src = source(
        "aggptr.man",
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Point {
    x: i64,
    y: i64,
}

enum Msg {
    Move(i64),
    Quit,
}

struct Node {
    val: i64,
    next: *const Node,
}

fn show(pp: *const Point, mp: *const Msg) i64 {
    let a = pp as usize
    let b = mp as usize
    return (a as i64) * 0i64 + (b as i64) * 0i64
}

fn main() i64 {
    let p = Point(7i64, 8i64)
    let m = Msg::Move(9i64)
    let z = show((&p) as *const Point, (&m) as *const Msg)
    let mut node = Node(1i64, (&p) as *const Point as *const Node)
    node.next = &node as *const Node
    return z
}
",
    );
    let exe = src.with_extension("exe");
    let out = Command::new(lanc())
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "带 -g 应该能编译：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dump = Command::new(&dwarfdump)
        .arg("--debug-info")
        .arg(&exe)
        .output()
        .expect("跑 llvm-dwarfdump --debug-info");
    let text = String::from_utf8_lossy(&dump.stdout);
    assert!(
        text.contains("DW_TAG_pointer_type")
            && text.contains("\"Point *\"")
            && text.contains("\"Msg *\""),
        "聚合/枚举指针应发真实类型名 `Point *`/`Msg *`：{text}"
    );
    assert!(
        text.contains("DW_AT_name\t(\"Point\")") && text.contains("DW_AT_name\t(\"Msg\")"),
        "指针 baseType 指向的 Point/Msg 聚合/枚举 DIE 应存在：{text}"
    );
    assert!(
        text.contains("DW_AT_name\t(\"Node\")") && text.contains("\"Node *\""),
        "自引用 Node 的 next 应为 `Node *`（前向引用结构体 DIE）：{text}"
    );
    // 只有指针参数、没有 Point 局部变量的函数也会按需发 Point DIE（`show` 在 main 之前）。
    let show_pos = text.find("\"l.show\"").unwrap_or(usize::MAX);
    let point_ptr_pos = text.find("\"Point *\"").unwrap_or(usize::MAX);
    assert!(
        show_pos != usize::MAX && point_ptr_pos != usize::MAX,
        "应同时有 l.show 与 Point *：{text}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// 第 228 轮（DAP 指针的指针）：`-g` 的 DWARF 里 `&*const i64` / `*const *const i64` 要发真实
/// 指针 baseType（内层指针 DIE `i64 *`，外层指针链 `i64 **`）；供 DAP `**pp` 逐层解引用。
#[test]
fn debug_info_emits_pointer_to_pointer_type() {
    let Some(dwarfdump) = find_tool("llvm-dwarfdump") else {
        eprintln!("跳过：没有 llvm-dwarfdump");
        return;
    };
    let src = source(
        "ppptr.man",
        "\
#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn show(pp: &*const i64, p: *const i64) i64 {
    let a = pp as usize
    let b = p as usize
    return (a as i64) * 0i64 + (b as i64) * 0i64
}
fn main() i64 {
    let x = 7i64
    let p: *const i64 = (&x) as *const i64
    let pp: &*const i64 = &p
    let z = show(pp, p)
    return z
}
",
    );
    let exe = src.with_extension("exe");
    let out = Command::new(lanc())
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "带 -g 应该能编译：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dump = Command::new(&dwarfdump)
        .arg("--debug-info")
        .arg(&exe)
        .output()
        .expect("跑 llvm-dwarfdump --debug-info");
    let text = String::from_utf8_lossy(&dump.stdout);
    let ptr_count = text.matches("DW_TAG_pointer_type").count();
    assert!(
        text.contains("\"i64 *\"") && text.contains("\"i64 **\""),
        "指针的指针应发真实 baseType（`i64 *` → `i64 **`）：{text}"
    );
    assert!(
        ptr_count >= 2,
        "应有至少两个指针 DIE（内层 `i64 *` + 外层指向它的指针）：{ptr_count}"
    );
    let _ = std::fs::remove_file(&exe);
}

/// 第 162 轮（DAP 局部变量/参数）端到端：`lanc dap` 在断点处 `scopes` 有 Locals、
/// `variables` 显示标量参数/局部值，`next` 后新声明的局部出现（`d=14`）。
/// 只在 Windows 跑（DAP 后端是 Win32 Debug API）；直接走 stdin/stdout 管道驱动协议。
#[cfg(windows)]
#[test]
fn dap_shows_scalar_locals_and_params_at_breakpoint() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    fn send(stdin: &mut std::process::ChildStdin, text: &str) {
        write!(stdin, "Content-Length: {}\r\n\r\n{text}", text.len()).expect("写 DAP 请求");
        stdin.flush().expect("flush DAP 请求");
    }
    fn read_msg(reader: &mut BufReader<std::process::ChildStdout>) -> Option<String> {
        let mut len = 0usize;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).ok()? == 0 {
                return None;
            }
            let t = line.trim();
            if t.is_empty() {
                break;
            }
            if let Some(v) = t.strip_prefix("Content-Length:") {
                len = v.trim().parse().ok()?;
            }
        }
        let mut buf = vec![0u8; len];
        reader.read_exact(&mut buf).ok()?;
        Some(String::from_utf8_lossy(&buf).into_owned())
    }
    fn wait_msg(reader: &mut BufReader<std::process::ChildStdout>, needle: &str) -> String {
        for _ in 0..16 {
            let Some(msg) = read_msg(reader) else {
                break;
            };
            if msg.contains(needle) {
                return msg;
            }
        }
        panic!("DAP 没有等到 {needle}");
    }

    let src = source(
        "dap_e2e.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn add(a: i64, b: i64) i64 {\n    let c = a + b\n    let d = c * 2i64\n    return d\n}\nfn main() i64 {\n    let x = add(3i64, 4i64)\n    return x\n}\n",
    );
    let path_json = src.to_string_lossy().replace('\\', "\\\\");
    let mut child = Command::new(lanc())
        .arg("dap")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("启动 lanc dap");
    let mut stdin = child.stdin.take().expect("dap stdin");
    let stdout = child.stdout.take().expect("dap stdout");
    let mut reader = BufReader::new(stdout);
    let child = Arc::new(Mutex::new(child));
    let done = Arc::new(AtomicBool::new(false));
    {
        let child = Arc::clone(&child);
        let done = Arc::clone(&done);
        std::thread::spawn(move || {
            for _ in 0..300 {
                if done.load(Ordering::SeqCst) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let mut c = child.lock().unwrap_or_else(|e| e.into_inner());
            let _ = c.kill();
        });
    }

    send(
        &mut stdin,
        r#"{"seq":1,"type":"request","command":"initialize","arguments":{"adapterID":"man","linesStartAt1":true,"columnsStartAt1":true,"pathFormat":"path"}}"#,
    );
    let r = wait_msg(&mut reader, r#""request_seq":1,"#);
    assert!(r.contains(r#""success":true"#), "initialize 失败：{r}");

    send(
        &mut stdin,
        &format!(
            r#"{{"seq":2,"type":"request","command":"launch","arguments":{{"program":"{path_json}","stopOnEntry":false}}}}"#
        ),
    );
    let r = wait_msg(&mut reader, r#""request_seq":2,"#);
    assert!(r.contains(r#""success":true"#), "launch 失败：{r}");

    send(
        &mut stdin,
        &format!(
            r#"{{"seq":3,"type":"request","command":"setBreakpoints","arguments":{{"source":{{"path":"{path_json}"}},"breakpoints":[{{"line":7}}]}}}}"#
        ),
    );
    let r = wait_msg(&mut reader, r#""request_seq":3,"#);
    assert!(r.contains(r#""verified":true"#), "断点没落上：{r}");

    send(
        &mut stdin,
        r#"{"seq":4,"type":"request","command":"configurationDone"}"#,
    );
    let r = wait_msg(&mut reader, r#""request_seq":4,"#);
    assert!(
        r.contains(r#""success":true"#),
        "configurationDone 失败：{r}"
    );
    let stopped = wait_msg(&mut reader, r#""event":"stopped""#);
    assert!(
        stopped.contains(r#""reason":"breakpoint""#),
        "应停在断点：{stopped}"
    );

    send(
        &mut stdin,
        r#"{"seq":5,"type":"request","command":"stackTrace","arguments":{"threadId":1}}"#,
    );
    let r = wait_msg(&mut reader, r#""request_seq":5,"#);
    assert!(
        r.contains(r#""name":"l.add""#) && r.contains(r#""line":7"#),
        "stackTrace 应为 l.add:7：{r}"
    );

    send(
        &mut stdin,
        r#"{"seq":6,"type":"request","command":"scopes","arguments":{"frameId":1}}"#,
    );
    let r = wait_msg(&mut reader, r#""request_seq":6,"#);
    assert!(
        r.contains(r#""name":"Locals""#) && r.contains(r#""variablesReference":2"#),
        "scopes 应有 Locals(ref=2)：{r}"
    );

    send(
        &mut stdin,
        r#"{"seq":7,"type":"request","command":"variables","arguments":{"variablesReference":2}}"#,
    );
    let r = wait_msg(&mut reader, r#""request_seq":7,"#);
    for expect in [
        r#""name":"a","value":"3""#,
        r#""name":"b","value":"4""#,
        r#""name":"c","value":"7""#,
    ] {
        assert!(r.contains(expect), "断点处 Locals 缺 {expect}：{r}");
    }
    assert!(!r.contains(r#""name":"d""#), "d 还没声明，不该显示：{r}");

    // next → 第 8 行（return d）：d=14 出现。
    send(
        &mut stdin,
        r#"{"seq":8,"type":"request","command":"next","arguments":{"threadId":1}}"#,
    );
    let _ = wait_msg(&mut reader, r#""request_seq":8,"#);
    let _ = wait_msg(&mut reader, r#""event":"stopped""#);
    send(
        &mut stdin,
        r#"{"seq":9,"type":"request","command":"stackTrace","arguments":{"threadId":1}}"#,
    );
    let r = wait_msg(&mut reader, r#""request_seq":9,"#);
    assert!(r.contains(r#""line":8"#), "next 后应到第 8 行：{r}");
    send(
        &mut stdin,
        r#"{"seq":10,"type":"request","command":"variables","arguments":{"variablesReference":2}}"#,
    );
    let r = wait_msg(&mut reader, r#""request_seq":10,"#);
    assert!(
        r.contains(r#""name":"d","value":"14""#),
        "next 后 Locals 应有 d=14：{r}"
    );

    send(
        &mut stdin,
        r#"{"seq":11,"type":"request","command":"disconnect","arguments":{"terminateDebuggee":true}}"#,
    );
    let _ = wait_msg(&mut reader, r#""request_seq":11,"#);
    done.store(true, Ordering::SeqCst);
    let mut c = child.lock().unwrap_or_else(|e| e.into_inner());
    let _ = c.wait();
}

/// 语句级行表：同一个函数里**不同语句**必须落到不同行。
///
/// 这是 `lanc dap` 能设"行断点"的前提。只测函数入口行不够——
/// 函数级行表里所有指令都指向 `fn` 那一行，断点永远只停一次。
#[test]
fn debug_info_has_statement_level_lines() {
    let Some(dwarfdump) = find_tool("llvm-dwarfdump") else {
        eprintln!("跳过：没有 llvm-dwarfdump");
        return;
    };
    let src = source(
        "stmt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn add(a: i64, b: i64) i64 {\n    let s = a + b\n    let t = s + 1i64\n    return t\n}\n\nfn main() i64 {\n    return add(1i64, 2i64)\n}\n",
    );
    let exe = src.with_extension("exe");
    let out = Command::new(lanc())
        .args(["-g", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -g");
    assert!(
        out.status.success(),
        "带 -g 应该能编译：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let dump = Command::new(&dwarfdump)
        .arg("--debug-line")
        .arg(&exe)
        .output()
        .expect("跑 llvm-dwarfdump");
    let text = String::from_utf8_lossy(&dump.stdout);
    let lines: Vec<u32> = text
        .lines()
        .filter(|l| l.trim_start().starts_with("0x"))
        .filter_map(|l| l.split_whitespace().nth(1).and_then(|s| s.parse().ok()))
        .collect();
    // add() 里第 7/8/9 行是三条独立语句；函数级行表只会出现第 6 行。
    for expect in [7u32, 8, 9] {
        assert!(
            lines.contains(&expect),
            "缺少语句行 {expect}（行表仍是函数级？）：{lines:?}"
        );
    }
    let _ = std::fs::remove_file(&exe);
}

/// 不带 `-g` 时不该有调试段（避免默认产物变大、也防止将来"静默开调试"）。
#[test]
fn without_debug_flag_there_is_no_dwarf() {
    let src = source("nodwarf.man", "fn main() i64 {\n    return 0\n}\n");
    let exe = src.with_extension("exe");
    let out = Command::new(lanc())
        .args(["-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(out.status.success());
    let (ok, ir) = compile_stdout(&["--emit-ir"], &src);
    assert!(ok);
    assert!(!ir.contains("!DICompileUnit"), "默认不该产调试元数据：{ir}");
    let _ = std::fs::remove_file(&exe);
}
// ------------------------------------------------- L7c：溢出检查与优化级别

/// D70（F-4 已撤销）：**默认所有优化级别都检查**整数 `+ - *` 溢出；
/// 只有显式 `--overflow-checks=off` 才回绕。
///
/// 用 IR 契约锁住（比跑二进制快，且能证明"检查到底生成了没有"）：
/// `-O0`/`-O2`/`-O3` 默认都有；`--overflow-checks=off` 后没有。
#[test]
fn overflow_checks_follow_opt_level_and_can_be_overridden() {
    let src = source(
        "ovf.man",
        "#[panic_handler]\nfn on_panic() ! { loop { } }\n\nfn f(a: i64, b: i64) i64 {\n    return a + b\n}\n",
    );
    // B3-R18（GAP-25 P0）：`+`/`-` 溢出检查改用 LLVM `*.with.overflow` 溢出位（与 `*` 同路）；
    // 旧实现是位技巧（`xor i64`），readall 40k 的 `sum += v_i` RHS 186ms 里约 170ms 在那——
    // 这里以 IR 里的 `with.overflow` 作为「溢出检查存在」的判据（add/sub/mul 统一）。
    let count = |args: &[&str]| -> usize {
        let (ok, out) = compile_stdout(args, &src);
        assert!(ok, "emit-ir 应该成功：{out}");
        out.matches("with.overflow").count()
    };
    assert!(
        count(&["--emit-ir", "-O0"]) > 0,
        "-O0 必须有溢出检查（F-4）"
    );
    // D70：F-4 已撤销——默认**所有**优化级别都检查溢出。
    assert!(
        count(&["--emit-ir", "-O2"]) > 0,
        "D70：-O2 默认也必须检查溢出（不再回绕）"
    );
    assert!(
        count(&["--emit-ir", "-O3"]) > 0,
        "D70：-O3 默认也必须检查溢出"
    );
    assert_eq!(
        count(&["--emit-ir", "-O2", "--overflow-checks=off"]),
        0,
        "--overflow-checks=off 只作显式 C-like 逃逸"
    );
    assert_eq!(
        count(&["--emit-ir", "-O0", "--overflow-checks=off"]),
        0,
        "--overflow-checks=off 应该能关掉 debug 的检查"
    );
    assert!(
        count(&["--emit-ir", "-O2", "--overflow-checks=on"]) > 0,
        "--overflow-checks=on 应该能让 release 也检查"
    );
}
// ------------------------------------------------- L6 余项：inlay hint

/// `lanc --hints` 只报**推断**出来的 `let`（有注解的不报）。
#[test]
fn hints_only_report_inferred_lets() {
    let src = source(
        "hints.man",
        "fn f() i32 {\n    let a: i64 = 1\n    let b = a + 1\n    return 0\n}\n",
    );
    let (ok, out) = compile_stdout(&["--hints"], &src);
    assert!(ok, "hints 应该成功：{out}");
    // `let b = a + 1` 在第 2 行（0 基），`b` 之后是列 9
    assert!(out.contains("2:9"), "推断点要在 b 之后：{out}");
    assert!(out.contains(": i64"), "to 显示推断类型：{out}");
    assert_eq!(out.lines().count(), 1, "有注解的 `a` 不该出现：{out}");
}

/// LSP `textDocument/inlayHint` 走真实 stdio，返回 InlayHint[]。
#[test]
fn lsp_inlay_hint_returns_the_inferred_type() {
    use std::io::Write;

    let mut child = Command::new(lanc())
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("起 lanc lsp");

    let src = "fn f() i32 {\n    let n = 7\n    return n\n}\n";
    let escaped = src
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    let msgs = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#.to_string(),
        format!(
            r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"file:///hint.man","languageId":"man","version":1,"text":"{escaped}"}}}}}}"#
        ),
        r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/inlayHint","params":{"textDocument":{"uri":"file:///hint.man"},"range":{"start":{"line":0,"character":0},"end":{"line":9,"character":0}}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":3,"method":"shutdown"}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ];
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        for m in &msgs {
            write!(stdin, "Content-Length: {}\r\n\r\n{}", m.len(), m).unwrap();
        }
    }
    let out = child.wait_with_output().expect("等 lsp 退出");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("\"inlayHintProvider\":true"),
        "initialize 要声明 inlay hint 能力：{text}"
    );
    assert!(
        text.contains("\"label\":\": i32\""),
        "要给出推断类型：{text}"
    );
    assert_eq!(out.status.code(), Some(0));
}
// ------------------------------------------------- L6 余项：lanc doc

/// `lanc doc --format md`：文档注释要跟着 item 走，`#[internal]` 不列。
#[test]
fn doc_generates_markdown_from_doc_comments() {
    let src = source(
        "doc.man",
        "/// 串口输出。\n///\n/// 只支持 COM1。\nstruct Uart {\n    port: u16,\n}\n\n/// 往串口写一个字节。\nfn put(ch: u8) {\n}\n\n/// 内部实现，不该进文档。\n#[internal]\nfn helper() {\n}\n",
    );
    let (ok, out) = compile_stdout(&["doc", "--format", "md"], &src);
    assert!(ok, "doc 应该成功：{out}");
    assert!(out.contains("串口输出。"), "要带文档正文：{out}");
    assert!(out.contains("只支持 COM1。"), "多行注释要连起来：{out}");
    assert!(out.contains("fn put(ch: u8)"), "要列函数签名：{out}");
    assert!(
        !out.contains("helper"),
        "`#[internal]` 的项不该出现在文档里：{out}"
    );
}

/// `lanc doc` 默认写 `target/doc/<包>/index.html` + `search-index.json`。
#[test]
fn doc_writes_html_and_search_index() {
    let src = source(
        "docout.man",
        "/// 一个点。\nstruct Point {\n    x: i32,\n    y: i32,\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("lanc-doc-out-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let out_arg = dir.to_string_lossy().to_string();
    let (ok, out) = compile(&["doc", "--out", &out_arg], &src);
    assert!(ok, "doc 应该成功：{out}");

    let pkg = dir.join("docout");
    let html = std::fs::read_to_string(pkg.join("index.html")).expect("要写 index.html");
    assert!(html.contains("一个点。"), "HTML 要带文档：{html}");
    assert!(html.contains("x: i32"), "HTML 要列字段：{html}");
    let json = std::fs::read_to_string(pkg.join("search-index.json")).expect("要写 JSON");
    assert!(json.contains("\"name\":\"Point\""), "JSON 要有条目：{json}");
    assert!(
        json.contains("\"kind\":\"struct\""),
        "JSON 要有种类：{json}"
    );
}
// ------------------------------------------------- L6 余项：LSP hover

/// LSP `textDocument/hover` 必须回"光标处符号的类型"。
///
/// 后端是 `lanc --hover --at <字节>`；LSP 层负责 (行, UTF-16 列) → 字节。
/// 这条测试同时锁住"没有注解时显示**推断**结果"（L2.5 留的尾巴）。
#[test]
fn lsp_hover_shows_the_inferred_type() {
    use std::io::Write;

    let mut child = Command::new(lanc())
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("起 lanc lsp");

    // 第 4 行（0 基 4）= `    let sum = a + b`：`sum` 在 UTF-16 列 8
    let text = "#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn add(a: i32, b: i32) i32 {
    let sum = a + b
    return sum
}
";
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    let did_open = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"file:///hover.man","languageId":"man","version":1,"text":"{escaped}"}}}}}}"#
    );
    let msgs = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#.to_string(),
        did_open,
        // `fn add` 在第 4 行（0 基），`add` 从列 3 开始
        r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///hover.man"},"position":{"line":4,"character":3}}}"#.to_string(),
        // `sum` 在第 5 行，列 8
        r#"{"jsonrpc":"2.0","id":3,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///hover.man"},"position":{"line":5,"character":8}}}"#.to_string(),
        // 空白处：没有 hover（result 为 null）
        r#"{"jsonrpc":"2.0","id":4,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///hover.man"},"position":{"line":0,"character":0}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":5,"method":"shutdown"}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ];
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        for m in &msgs {
            write!(stdin, "Content-Length: {}\r\n\r\n{}", m.len(), m).unwrap();
        }
    }
    let out = child.wait_with_output().expect("等 lsp 退出");
    let text = String::from_utf8_lossy(&out.stdout);

    assert!(
        text.contains("\"hoverProvider\":true"),
        "initialize 必须声明 hover 能力：{text}"
    );
    assert!(
        text.contains("fn add(i32, i32) -> i32"),
        "函数 hover 要给出签名：{text}"
    );
    assert!(
        text.contains("局部 `sum`: i32"),
        "没有注解的 let 要显示推断结果：{text}"
    );
    assert_eq!(out.status.code(), Some(0), "shutdown 后 exit 应返回 0");
}
// ------------------------------------------------- L6a 结构化诊断（JSON）

/// `--check --diag-format json` 必须给出**机器可读**的位置信息。
///
/// 行列口径：0 基 + UTF-16 列（对齐 LSP `Position`）。这里故意在源码里放中文，
/// 一旦有人把"列"实现成字节或字符数，这个测试就会炸——中文是 3 字节/1 个 UTF-16 码元。
#[test]
fn check_json_reports_utf16_positions() {
    let src = source(
        "diagjson.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() i64 {\n    let 名字: i64 = \"oops\"\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg("--diag-format")
        .arg("json")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(!out.status.success(), "有错就必须非零退出");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.starts_with("{\"diagnostics\":["),
        "stdout 只能是 JSON：{text}"
    );
    assert!(text.contains("\"code\":\"E-TYPE-MISMATCH\""), "{text}");
    assert!(
        text.contains("\"start\":{\"line\":5,"),
        "行号应为 0 基的 5：{text}"
    );
    assert!(
        text.contains("\"startByte\":"),
        "要带字节偏移供 formatter 用：{text}"
    );
}

/// 正常文件在 `--check --diag-format json` 下必须**零输出**且成功。
#[test]
fn check_json_is_silent_on_success() {
    let src = source(
        "diagjson_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() i64 {\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg("--diag-format")
        .arg("json")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.is_empty(),
        "成功时不该有任何输出：{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// `--check` 与真实编译都必须跑 DCE + 复验（14 章 §8.1 G-3）。
/// 死代码程序是这条路径的最小回归：两边结论必须一致。
#[test]
fn check_and_codegen_agree_on_dead_code_program() {
    let src = source(
        "check_dce.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let dead = 1\n    return 0\n}\n",
    );
    let (check_ok, check_err) = compile(&["--check"], &src);
    assert!(check_ok, "--check 拒绝了死代码程序：{check_err}");
    let (emit_ok, emit_err) = compile(&["--emit-ir"], &src);
    assert!(emit_ok, "--emit-ir（会跑 DCE）拒绝了同一程序：{emit_err}");
}
// ---------------------------------------------------------------- 指针转型

#[test]
fn pointer_integer_roundtrip_keeps_the_value() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let x: u8 = 0x41\n    let mut addr: usize = 0\n    unsafe {{\n        let p: *const u8 = (&x) as *const u8\n        addr = p as usize\n    }}\n    let mut back: u8 = 0\n    unsafe {{\n        let q: *const u8 = addr as *const u8\n        back = *q\n    }}\n    if back == 0x41 {{\n        unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n        unsafe {{ asm!(\"outb $0, %dx\", in(reg) back) }}\n    }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("ptrround.man", &text);
    assert_eq!(boot(&qemu, &elf, 4), b"A", "指针→整数→指针应保留值");
}

#[test]
fn pointer_casts_use_ptrtoint_and_inttoptr() {
    let src = source(
        "ptrcase.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(x: u32) usize {\n    let p: *const u32 = (&x) as *const u32\n    return p as usize\n}\n",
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
    assert!(ir.contains("ptrtoint"), "指针转整数要用 ptrtoint：\n{ir}");
    assert!(!ir.contains("trunc ptr"), "不能用 trunc 转指针：\n{ir}");
}

// ---------------------------------------------------------------- 乘法溢出

fn mul_kernel(a: &str, b: &str, ty: &str) -> String {
    format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let a: {ty} = {a}\n    let b: {ty} = {b}\n    let c = a * b\n    unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n    unsafe {{ asm!(\"movb $$0x4F, %al\") }}\n    unsafe {{ asm!(\"outb %al, %dx\") }}\n    loop {{ }}\n}}\n"
    )
}

#[test]
fn multiplication_overflow_traps_in_debug() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let elf = build_elf_opt("mul_dbg.man", &mul_kernel("2147483647", "2", "i32"), "-O0");
    assert_eq!(boot(&qemu, &elf, 4), b"P", "-O0 下 MAX * 2 必须 panic");
}

#[test]
fn multiplication_overflow_traps_in_release() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // D70：-O2 不再回绕，MAX * 2 必须 panic。
    let elf = build_elf_opt("mul_rel.man", &mul_kernel("2147483647", "2", "i32"), "-O2");
    assert_eq!(boot(&qemu, &elf, 4), b"P", "D70：-O2 下 MAX * 2 必须 panic");
}

#[test]
fn multiplication_without_overflow_is_fine() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let elf = build_elf_opt("mul_ok.man", &mul_kernel("100", "2", "i32"), "-O0");
    assert_eq!(boot(&qemu, &elf, 4), b"O", "100 * 2 不该 panic");
}

#[test]
fn min_times_minus_one_traps_in_debug() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    // MIN = -2147483647 - 1（直接写字面量会被范围检查拦下）
    let elf = build_elf_opt(
        "mul_min.man",
        &mul_kernel("-2147483647 - 1", "-1", "i32"),
        "-O0",
    );
    assert_eq!(boot(&qemu, &elf, 4), b"P", "MIN * -1 必须 panic");
}

#[test]
fn unsigned_multiplication_overflow_traps() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let elf = build_elf_opt("mul_u.man", &mul_kernel("4294967295", "2", "u32"), "-O0");
    assert_eq!(boot(&qemu, &elf, 4), b"P", "u32 MAX * 2 必须 panic");
}

// ---------------------------------------------------------------- asm options

#[test]
fn asm_options_keep_sideeffect_by_default() {
    let src = source(
        "opts_def.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    unsafe { asm!(\"nop\", options(nostack, preserves_flags)) }\n}\n",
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
    assert!(
        ir.contains("asm sideeffect \"nop\""),
        "nostack/preserves_flags 不该去掉 sideeffect：\n{ir}"
    );
}

#[test]
fn pure_option_drops_sideeffect() {
    let src = source(
        "opts_pure.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    unsafe { asm!(\"nop\", options(pure)) }\n}\n",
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
    assert!(
        ir.contains("asm \"nop\"") && !ir.contains("asm sideeffect \"nop\""),
        "pure 应该去掉 sideeffect：\n{ir}"
    );
}

/// 23 章 BAR-3（第 146 轮）：普通 `asm!` 默认带 `~{memory}`（编译器看不到的内存访问不能跨 asm 重排）；
/// `options(pure|nomem)` 承诺不读写内存 → 不加；`clobber("memory")` 幂等接受，但与 pure/nomem 冲突。
#[test]
fn asm_defaults_to_memory_clobber() {
    let plain = source(
        "asm_mem_plain.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    unsafe { asm!(\"nop\") }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&plain)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("~{memory}"),
        "默认 asm 应带 ~{{memory}}：\n{ir}"
    );

    for opt in ["nomem", "pure"] {
        let src = source(
            &format!("asm_mem_{opt}.man"),
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn f() {{\n    unsafe {{ asm!(\"nop\", options({opt})) }}\n}}\n"),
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
        assert!(
            !ir.contains("~{memory}"),
            "options({opt}) 不应带 ~{{memory}}：\n{ir}"
        );
    }

    let explicit = source(
        "asm_mem_explicit.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    unsafe { asm!(\"nop\", clobber(\"memory\")) }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&explicit)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "clobber(memory) 应被接受：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("~{memory}"),
        "显式 clobber(memory) 的 IR 应带 ~{{memory}}：\n{ir}"
    );

    let conflict = source(
        "asm_mem_conflict.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    unsafe { asm!(\"nop\", options(nomem), clobber(\"memory\")) }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &conflict);
    assert!(!ok, "clobber(memory) 与 nomem 冲突必须报错");
    assert!(stderr.contains("E-ASM-OPTION"), "错误码不对：{stderr}");
}

#[test]
fn unknown_asm_option_is_rejected() {
    let src = source(
        "opts_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    unsafe { asm!(\"nop\", options(bogus)) }\n}\n",
    );
    let (ok, stderr) = compile(&["--emit-ir"], &src);
    assert!(!ok, "未知选项必须报错");
    assert!(stderr.contains("E-ASM-OPTION"), "错误码不对：{stderr}");
}

/// `#[deprecated]` 函数被调用：警告，不是错误。
#[test]
fn deprecated_function_call_warns() {
    let src = source(
        "deprecated.man",
        "#[deprecated(\"use replacement\")]\nfn old() {\n}\n\nfn main() i64 {\n    old()\n    return 0\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(ok, "deprecated 只是警告，不该失败：{err}");
    assert!(err.contains("W-DEPRECATED"), "应报弃用警告：{err}");
    assert!(err.contains("use replacement"), "警告应带说明：{err}");
}

/// `#[deprecated]` 目前只支持函数；写在 struct 上要报错。
#[test]
fn deprecated_on_struct_is_rejected() {
    let src = source(
        "deprecated_struct.man",
        "#[deprecated]\nstruct S {\n    a: i64,\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(!ok, "struct 上的 #[deprecated] 不应通过");
    assert!(err.contains("E-ATTR-UNSUPPORTED"), "错误码不对：{err}");
}

/// `#[must_use]` 的返回值被 `let _ =` 丢弃时警告；正常接住不警告。
#[test]
fn must_use_warns_on_discarded_return() {
    let discarded = source(
        "must_use_discard.man",
        "#[must_use]\nfn pick() i64 {\n    return 1i64\n}\n\nfn main() i64 {\n    let _ = pick()\n    return 0\n}\n",
    );
    let (ok, err) = compile(&["--check"], &discarded);
    assert!(ok, "must_use 只是警告，不该失败：{err}");
    assert!(err.contains("W-MUST-USE"), "应报 must_use 警告：{err}");

    let used = source(
        "must_use_used.man",
        "#[must_use]\nfn pick() i64 {\n    return 1i64\n}\n\nfn main() i64 {\n    let x = pick()\n    return x\n}\n",
    );
    let (ok2, err2) = compile(&["--check"], &used);
    assert!(ok2, "正常接住不该失败：{err2}");
    assert!(!err2.contains("W-MUST-USE"), "接住了就不该警告：{err2}");
}

/// 字节数组循环要拿到原生向量宽度提示（否则 i64 归纳变量会被选成 VF=2）。
#[test]
fn byte_loop_gets_native_vector_width_hint() {
    let src = source(
        "byte_vec.man",
        "static mut B: [u8; 64] = [0u8; 64]\n\nfn main() i64 {\n    unsafe {\n        let p = B as *mut u8\n        let mut i: i64 = 0\n        while i < 64i64 {\n            let q = p + i\n            *q = 1u8\n            i = i + 1i64\n        }\n    }\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("-O2")
        .arg("--emit-ir")
        .arg("--overflow-checks=off")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("llvm.loop.vectorize.width\", i32 4"),
        "字节循环没有原生宽度提示：\n{ir}"
    );
}

/// v1 只实现 C ABI；其它 ABI 必须显式报错，不能静默按 C 处理。
#[test]
fn unsupported_extern_abi_is_rejected() {
    let src = source(
        "extern_system.man",
        "extern \"system\" fn f() {\n}\n\nfn main() i64 {\n    return 0\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(!ok, "`extern \"system\"` 不应通过");
    assert!(err.contains("E-UNSUPPORTED"), "错误码不对：{err}");
}

/// `extern "C" { fn ... }` 块里全是声明。
#[test]
fn extern_c_block_parses_declarations() {
    let src = source(
        "extern_c_block.man",
        "extern \"C\" {\n    fn exit(code: i32)\n}\n\nfn main() i64 {\n    exit(0i32)\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("-O2")
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "extern C 块应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("declare void @exit(i32"),
        "块里的声明没变成 declare：\n{ir}"
    );
}

/// `extern "C" fn` 只声明（无函数体）要发 LLVM `declare`，调用链接外部符号。
#[test]
fn extern_c_declaration_emits_declare() {
    let src = source(
        "extern_c_decl.man",
        "extern \"C\" fn exit(code: i32)\n\nfn main() i64 {\n    exit(0i32)\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("-O2")
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "extern C 声明应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("W-UNUSED-VARIABLE"),
        "声明的参数不该报未使用：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("declare void @exit(i32"),
        "没有 declare @exit：\n{ir}"
    );
    assert!(
        ir.contains("call void @exit(i32 0)"),
        "调用点没走外部符号：\n{ir}"
    );
}

/// `extern "C"` 定义的符号不 mangle（C ABI 边界）。
#[test]
fn extern_c_definition_keeps_the_symbol_name() {
    let src = source(
        "extern_c.man",
        "extern \"C\" fn c_add(a: i64, b: i64) i64 {\n    return a + b\n}\n\nfn main() i64 {\n    return c_add(1i64, 2i64)\n}\n",
    );
    let out = Command::new(lanc())
        .arg("-O2")
        .arg("--emit-ir")
        .arg("--overflow-checks=off")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "extern C 定义应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("define i64 @c_add("),
        "extern C 符号被 mangle 了：\n{ir}"
    );
    assert!(ir.contains("call i64 @c_add("), "调用点没走 C 符号：\n{ir}");
}

/// `#[link_section("...")]` 要进 LLVM 全局的 section。
#[test]
fn link_section_on_static_emits_section() {
    let src = source(
        "link_section.man",
        "#[link_section(\".mydata\")]\nstatic mut X: i64 = 0\n\nfn main() i64 {\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "link_section 程序应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("section \".mydata\""),
        "IR 里没有 section：\n{ir}"
    );
}

/// `#[repr(align(N))]` 也要能写在 enum 上。
#[test]
fn repr_align_on_enum_is_accepted() {
    let src = source(
        "repr_align_enum.man",
        "#[repr(align(16))]\nenum E {\n    A,\n    B(i64),\n}\n\nfn main() i64 {\n    return 0\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(ok, "enum 上的 #[repr(align(16))] 应通过：{err}");
    assert!(!err.contains("E-ATTR-UNSUPPORTED"), "不应报不支持：{err}");
}

/// enum 的 `repr(align)` 也要进 codegen（alloca 的 align 必须是 N）。
#[test]
fn repr_align_on_enum_reaches_codegen() {
    let src = source(
        "repr_align_enum_ir.man",
        "#[repr(align(16))]\nenum E {\n    A,\n    B(i64),\n}\n\nfn main() i64 {\n    let e: E = E::A\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("-O2")
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "enum repr(align) 应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("alloca %enum.0, align 16"),
        "enum alloca 不是 16 对齐：\n{ir}"
    );
}

/// `#[repr(align(N))]` 要进结构体布局（alloca 的 align 必须是 N）。
#[test]
fn repr_align_on_struct_overrides_layout() {
    let src = source(
        "repr_align_struct.man",
        "#[repr(align(16))]\nstruct S {\n    a: i64,\n}\n\nfn main() i64 {\n    let s: S = S(1i64)\n    return s.a\n}\n",
    );
    let out = Command::new(lanc())
        .arg("-O2")
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "repr(align) struct 应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("align 16"),
        "IR 里没有 16 对齐的 alloca：\n{ir}"
    );
}

/// 宿主 PE 也要保留自定义 section（否则 `#[link_section]` 只停在 IR）。
/// A-04（Linux full）：本测试的断言与产物名是 **PE 语义**（`link_section_pe.exe` + PE `.mydata`），
/// 仅 Windows 宿主适用；Linux 宿主 ELF 由 `link_section_survives_freestanding_elf` 覆盖
/// （Linux full v1 预期跳过 1 项，见 `docs/l9.5/linux-full-ci-job-2026-12-22.md`）。
#[cfg(windows)]
#[test]
fn link_section_survives_host_pe() {
    let Some(readobj) = find_tool("llvm-readobj") else {
        eprintln!("跳过：没有 llvm-readobj");
        return;
    };
    let src = source(
        "link_section_pe.man",
        "#[link_section(\".mydata\")]\nstatic mut X: i64 = 7i64\n\nfn main() i64 {\n    unsafe { return *X }\n}\n",
    );
    let exe = dir().join("link_section_pe.exe");
    let out = Command::new(lanc())
        .args(["-O2", "-o"])
        .arg(&exe)
        .arg(&src)
        .output()
        .expect("跑 lanc -o");
    assert!(
        out.status.success(),
        "宿主 PE 链接失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let sec = Command::new(readobj)
        .arg("--sections")
        .arg(&exe)
        .output()
        .expect("跑 llvm-readobj");
    let text = String::from_utf8_lossy(&sec.stdout);
    assert!(
        text.contains(".mydata"),
        "PE 里没有 .mydata section（GlobalOpt 又并回 .data 了？）：\n{text}"
    );
}

/// freestanding ELF 里要真的保留自定义 section（不是只在 IR 里）。
#[test]
fn link_section_survives_freestanding_elf() {
    let Some(readobj) = find_tool("llvm-readobj") else {
        eprintln!("跳过：没有 llvm-readobj");
        return;
    };
    let src = source(
        "link_section_elf.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\n#[link_section(\".mydata\")]\nstatic mut X: i64 = 7i64\n\n#[entry]\nfn _start() ! {\n    loop { }\n}\n",
    );
    let elf = dir().join("link_section.elf");
    let out = Command::new(lanc())
        .args(["--freestanding", "--kernel-only", "-o"])
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc --freestanding");
    assert!(
        out.status.success(),
        "freestanding 链接失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let sec = Command::new(readobj)
        .arg("--sections")
        .arg(&elf)
        .output()
        .expect("跑 llvm-readobj");
    let text = String::from_utf8_lossy(&sec.stdout);
    assert!(
        text.contains(".mydata"),
        "ELF 里没有 .mydata section：\n{text}"
    );
}

/// 函数上的 `#[link_section("...")]` 要进 LLVM `define` 的 section。
#[test]
fn link_section_on_function_emits_section() {
    let src = source(
        "link_section_fn.man",
        "#[link_section(\".text.foo\")]\nfn f() {\n}\n\nfn main() i64 {\n    f()\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "函数 link_section 应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("section \".text.foo\""),
        "函数 IR 里没有 section：\n{ir}"
    );
}

/// `#[inline]` 不是 static 属性，必须报错而不是静默忽略。
#[test]
fn function_only_attr_on_static_is_rejected() {
    let src = source("inline_static.man", "#[inline]\nstatic mut X: i64 = 0\n");
    let (ok, err) = compile(&["--check"], &src);
    assert!(!ok, "static 上的 #[inline] 不应通过");
    assert!(err.contains("E-ATTR-UNSUPPORTED"), "错误码不对：{err}");
}

/// `#[inline]` / `#[cold]` 必须落到 LLVM 函数属性，不能只被 parser 认下。
#[test]
fn inline_and_cold_emit_llvm_attrs() {
    let src = source(
        "inline_cold.man",
        "#[inline]\nfn hot(x: i64) i64 {\n    return x + 1i64\n}\n\n#[cold]\nfn cold_path(x: i64) i64 {\n    return x - 1i64\n}\n\nfn main() i64 {\n    return hot(1i64) + cold_path(1i64)\n}\n",
    );
    let out = Command::new(lanc())
        .arg("-O2")
        .arg("--emit-ir")
        .arg("--overflow-checks=off")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "inline/cold 程序应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(ir.contains("inlinehint"), "缺少 inlinehint：\n{ir}");
    assert!(ir.contains(" cold"), "缺少 cold：\n{ir}");
}

/// 函数专用属性写在 struct 上必须报错，不能静默接受。
#[test]
fn function_only_attr_on_struct_is_rejected() {
    let src = source(
        "inline_struct.man",
        "#[inline]\nstruct S {\n    a: i64,\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(!ok, "struct 上的 #[inline] 不应通过");
    assert!(err.contains("E-ATTR-UNSUPPORTED"), "错误码不对：{err}");
}

/// `unchecked { }` 必须让整数加法带 `nsw`（溢出=UB），块外不变。
#[test]
fn unchecked_block_emits_nsw_add() {
    let src = source(
        "unchecked_add.man",
        "fn f(a: i32, b: i32) i32 {\n    let mut r: i32 = 0\n    unchecked {\n        r = a + b\n    }\n    return r\n}\n",
    );
    // D70：默认所有 -O 级别都检查；unchecked 仍必须发 nsw（性能承诺，溢出=UB）
    let out = Command::new(lanc())
        .arg("-O2")
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "unchecked 程序应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("add nsw i32"),
        "unchecked 块内的加法没有 nsw：\n{ir}"
    );
}

/// `unchecked` 是**上下文关键字**：`let unchecked = 1` 仍然是普通标识符。
#[test]
fn unchecked_is_not_a_reserved_keyword() {
    let src = source(
        "unchecked_name.man",
        "fn f() i32 {\n    let unchecked: i32 = 1\n    return unchecked\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(ok, "`unchecked` 不应被保留成关键字：{err}");
}

/// D45：`+=` 等复合赋值必须真的读旧值、写回同一个 place。
#[test]
fn compound_assignment_updates_the_place() {
    let src = source(
        "compound_basic.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut x: i64 = 1\n    x += 2i64\n    x *= 2i64\n    x -= 1i64\n    x /= 2i64\n    return x\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert_eq!(
        out.status.code(),
        Some(2),
        "复合赋值结果不对（stderr={}）",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `a[next()] += 1` 的 `next()` **只能求值一次**；两次会返回 2。
#[test]
fn compound_assignment_evaluates_the_place_once() {
    let src = source(
        "compound_once.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nstatic mut IDX: i64 = 0\n\nfn next() i64 {\n    unsafe {\n        let p = IDX as *mut i64\n        *p = *p + 1i64\n        return *p - 1i64\n    }\n}\n\nfn main() i64 {\n    let mut a: [i64; 3] = [0i64; 3]\n    a[next()] += 5i64\n    unsafe {\n        return *IDX\n    }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert_eq!(
        out.status.code(),
        Some(1),
        "place 被求值了多次（stderr={}）",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 不可变绑定上做复合赋值必须报 `E-ASSIGN-IMMUTABLE`。
#[test]
fn compound_assignment_requires_a_mutable_place() {
    let src = source(
        "compound_immutable.man",
        "fn main() i64 {\n    let x: i64 = 1\n    x += 1i64\n    return x\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(!ok, "不可变绑定不应通过");
    assert!(err.contains("E-ASSIGN-IMMUTABLE"), "错误码不对：{err}");
}

/// `#[no_mangle]` 必须真的改 LLVM 符号，而不是只被 parser 认出来。
#[test]
fn no_mangle_keeps_the_symbol_name() {
    let src = source(
        "no_mangle.man",
        "#[no_mangle]\nfn efi_main() i64 {\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "no_mangle 程序应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("define i64 @efi_main("),
        "no_mangle 符号没有生效：\n{ir}"
    );
    assert!(
        !ir.contains("@l.efi_main"),
        "no_mangle 仍被加了 `l.` 前缀：\n{ir}"
    );
}

/// D40 / §17.10：普通函数（含 `unsafe fn`）的 `asm!` 不许约束 RSP/RBP。
/// 以前会原样发成 LLVM `{rsp}`，语义层放行、汇编期才炸。
#[test]
fn asm_rejects_stack_and_frame_pointer_registers() {
    for reg in ["rsp", "rbp", "esp", "ebp"] {
        let src = source(
            &format!("asm_reg_{reg}.man"),
            &format!(
                "fn f() {{\n    let x: u64 = 0\n    unsafe {{ asm!(\"nop\", in(\"{reg}\") x) }}\n}}\n"
            ),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "`in(\"{reg}\")` 必须被拒绝");
        assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");
        assert!(
            stderr.contains(reg) && stderr.contains("栈/帧指针"),
            "错误信息应点名 {reg} 与栈/帧指针：{stderr}"
        );
    }
}

// ---------------------------------------------------------------- @ 插值（阶段 A）

fn fmt_prog(name: &str, body: &str) -> PathBuf {
    source(
        &format!("{name}.man"),
        &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn f(x: i32) {{\n{body}\n}}\n"),
    )
}

#[test]
fn format_literal_cannot_be_stored() {
    let src = fmt_prog("fmt_store", "    let s = \"x=@x\"");
    let (ok, stderr) = compile(&["--emit-mir"], &src);
    assert!(!ok, "`let s = \"x=@x\"` 必须报错");
    assert!(
        stderr.contains("E-FORMAT-NEEDS-FORMAT"),
        "错误码不对：{stderr}"
    );
}

#[test]
fn at_name_must_be_defined() {
    let src = fmt_prog("fmt_undef", "    let s = \"x=@y\"");
    let (ok, stderr) = compile(&["--emit-mir"], &src);
    assert!(!ok, "未定义的 @name 必须报错");
    assert!(
        stderr.contains("E-RESOLVE-UNDEFINED"),
        "错误码不对：{stderr}"
    );
}

#[test]
fn double_at_is_a_plain_string_not_a_format() {
    // `"@@name"` 里没有真的插值 → 是普通 `&str`（L8b-5 已实现），
    // 但**不能**被当成 Format（那会要求插值变量存在）。
    let src = fmt_prog("fmt_escape", "    let s = \"@@name\"");
    let (ok, stderr) = compile(&["--emit-mir"], &src);
    assert!(
        !stderr.contains("E-FORMAT"),
        "`@@` 是转义，不该被当成 Format：{stderr}"
    );
    // 是合法程序（`&str` 字面量），不再因 "str 没布局" 报错
    assert!(ok, "`@@name` 应作为普通字符串编译通过：{stderr}");
}

#[test]
fn at_brace_with_unsupported_type_is_rejected() {
    let src = fmt_prog(
        "fmt_type",
        "    let a: [i32; 2] = [1, 2]\n    let s = \"v=@{a}\"",
    );
    let (ok, stderr) = compile(&["--emit-mir"], &src);
    assert!(!ok, "元组不能插值");
    assert!(stderr.contains("E-FORMAT-TYPE"), "错误码不对：{stderr}");
}

// ---------------------------------------------------------------- [v; N] 重复

#[test]
fn zero_repeat_uses_zeroinitializer_not_n_allocas() {
    let src = source(
        "rep_zero.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() u8 {\n    let idt: [u8; 2048] = [0u8; 2048]\n    return idt[0]\n}\n",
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
    assert!(
        ir.contains("zeroinitializer"),
        "零重复应生成 zeroinitializer：\n{ir}"
    );
    // 关键：不能每个元素一个 alloca
    let allocas = ir.matches("alloca i8, align 1").count();
    assert!(
        allocas < 10,
        "不该为 2048 个元素各建 alloca（实际 {allocas} 个）"
    );
}

#[test]
fn repeat_array_is_indexable_at_runtime() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let buf: [u8; 256] = [0u8; 256]\n    let v: u8 = buf[255]\n    if v == 0 {{\n        unsafe {{ asm!(\"movw $$0x3F8, %dx\") }}\n        unsafe {{ asm!(\"movb $$0x5A, %al\") }}\n        unsafe {{ asm!(\"outb %al, %dx\") }}\n    }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("rep_run.man", &text);
    assert_eq!(boot(&qemu, &elf, 4), b"Z", "零重复数组的每个元素都应是 0");
}

// ---------------------------------------------------------------- static mut（第一步：只生成全局）

#[test]
fn static_mut_emits_a_global() {
    let src = source(
        "static_basic.man",
        "static mut IDT: [u8; 2048] = [0u8; 2048]\nstatic mut FLAG: u32 = 0\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() u8 {\n    return 0u8\n}\n",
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
    assert!(
        ir.contains("@IDT = internal global [2048 x i8] zeroinitializer"),
        "IDT 应该是 2048 字节零初始化的 global：\n{ir}"
    );
    assert!(
        ir.contains("@FLAG = internal global i32"),
        "FLAG 应该存在：\n{ir}"
    );
}

#[test]
fn static_global_lands_in_the_elf_with_its_size() {
    let src = source(
        "static_elf.man",
        "static mut IDT: [u8; 2048] = [0u8; 2048]\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() u8 {\n    return 0u8\n}\n",
    );
    let elf = src.with_extension("elf");
    // 这条测的是**内核 ELF 本身**（符号/大小），不是可启动镜像：
    // 镜像的外壳是 32 位加载器，符号表里根本没有内核的 `IDT`。
    let out = Command::new(lanc())
        .args(["--freestanding", "--kernel-only", "-o"])
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // 用 readelf 查符号（没装 llvm-readelf 就跳过）
    let Ok(txt) = std::process::Command::new("llvm-readelf")
        .arg("-s")
        .arg(&elf)
        .output()
    else {
        eprintln!("跳过符号检查：没有 llvm-readelf");
        return;
    };
    let s = String::from_utf8_lossy(&txt.stdout);
    let line = s
        .lines()
        .find(|l| l.contains(" IDT"))
        .unwrap_or_else(|| panic!("ELF 里找不到 IDT 符号：\n{s}"));
    assert!(line.contains("2048"), "IDT 应该是 2048 字节：{line}");
}

// ---------------------------------------------------------------- L5b-2：static mut

/// 只产内核 ELF（看符号/布局用；`--kernel-only` = 不套 32 位加载器）。
fn build_kernel_only(name: &str, text: &str) -> (PathBuf, bool, String) {
    let src = source(name, text);
    let elf = src.with_extension("elf");
    let out = Command::new(lanc())
        .args(["--freestanding", "--kernel-only", "-o"])
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc");
    (
        elf,
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 从 `llvm-readelf -s -W` 里取某个符号的地址（没装工具就 None）。
fn symbol_addr(elf: &Path, name: &str) -> Option<u64> {
    let out = Command::new("llvm-readelf")
        .args(["-s", "-W"])
        .arg(elf)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 8 && cols[cols.len() - 1] == name {
            return u64::from_str_radix(cols[1], 16).ok();
        }
    }
    None
}

/// 规划 §5.5：「`static mut` 只在 `unsafe`」。
///
/// 这条之前**没有执行**：`IDT as usize` 在 `unsafe` 外面照样通过，
/// 等于把可变全局的安全语义静默放行了。
#[test]
fn static_mut_access_requires_unsafe() {
    let src = source(
        "static_unsafe.man",
        "static mut IDT: [u8; 16] = [0u8; 16]\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n#[entry]\nfn _start() {\n    let a: usize = IDT as usize\n    loop { }\n}\n",
    );
    let (ok, stderr) = compile(&["--freestanding", "--kernel-only"], &src);
    assert!(!ok, "没有 `unsafe` 就不该通过");
    assert!(
        stderr.contains("E-UNSAFE-REQUIRED"),
        "应该报 E-UNSAFE-REQUIRED：\n{stderr}"
    );
}

/// 反例：不可变 `static` 不需要 `unsafe`——规则只针对 `static mut`。
#[test]
fn plain_static_is_not_gated_by_unsafe() {
    let src = source(
        "static_shared.man",
        "static LIMIT: u32 = 7\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n#[entry]\nfn _start() {\n    let a: usize = LIMIT as usize\n    loop { }\n}\n",
    );
    let (ok, stderr) = compile(&["--freestanding", "--kernel-only"], &src);
    assert!(ok, "不可变 `static` 不该要求 unsafe：\n{stderr}");
}

/// 2027-01-03 GL-11c R12/R13：无接收者 `unsafe fn` 关联函数调用点必须处于 unsafe 上下文——
/// 普通 `B::make()` 与泛型实例化 `Box2::<i64>::make()` 在安全上下文报 `E-UNSAFE-REQUIRED`；
/// 包进 `unsafe { ... }` 后正常执行。
#[test]
fn unsafe_assoc_fn_requires_unsafe_context() {
    let home = target_home("unsafe-assoc-fn");
    let ok = source(
        "unsafe_assoc_ok.man",
        "struct B { v: i64 }\nimpl B {\n    unsafe fn make(x: i64) B {\n        return B(x)\n    }\n}\nstruct Box2<T> { v: T }\nimpl<T> Box2<T> {\n    unsafe fn make(x: T) Box2<T> {\n        return Box2(x)\n    }\n}\nfn main() i64 {\n    let mut b: B = B(0i64)\n    unsafe {\n        b = B::make(5i64)\n    }\n    let mut g: Box2<i64> = Box2(0i64)\n    unsafe {\n        g = Box2::<i64>::make(7i64)\n    }\n    if b.v != 5i64 { return 1i64 }\n    if g.v != 7i64 { return 2i64 }\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "unsafe 关联函数包进 unsafe 后应正常：{out}{err}"
    );

    let negs = [
        (
            "unsafe_assoc_plain_neg.man",
            "struct B { v: i64 }\nimpl B {\n    unsafe fn make(x: i64) B {\n        return B(x)\n    }\n}\nfn main() i64 {\n    let b: B = B::make(5i64)\n    return 0i64\n}\n",
        ),
        (
            "unsafe_assoc_generic_neg.man",
            "struct Box2<T> { v: T }\nimpl<T> Box2<T> {\n    unsafe fn make(x: T) Box2<T> {\n        return Box2(x)\n    }\n}\nfn main() i64 {\n    let g: Box2<i64> = Box2::<i64>::make(7i64)\n    return 0i64\n}\n",
        ),
    ];
    for (name, body) in negs {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 安全上下文调用 unsafe 关联函数必须报错");
        assert!(
            stderr.contains("E-UNSAFE-REQUIRED") && stderr.contains("unsafe fn make"),
            "{name} 诊断不对：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// `#[repr(align(N))]` 必须真的让链接器对齐。
///
/// 反例就是这条测试的另一半：`[u8; 4096]` 的自然对齐只有 1，
/// 前面放一个 1 字节全局，IDT 就落到奇数地址上——
/// 而规划要求「IDT 至少 16 字节对齐」。之前能对齐纯属 .bss 段恰好 16 对齐。
#[test]
fn repr_align_actually_aligns_the_global() {
    let head = "static mut PAD: [u8; 1] = [0u8; 1]\n\n";
    let tail = "\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n";
    let plain = format!("{head}static mut IDT: [u8; 16] = [0u8; 16]{tail}");
    let aligned = format!("{head}#[repr(align(16))]\nstatic mut IDT: [u8; 16] = [0u8; 16]{tail}");

    let (e_plain, ok, err) = build_kernel_only("align_plain.man", &plain);
    assert!(ok, "构建失败：\n{err}");
    let (e_aligned, ok, err) = build_kernel_only("align_16.man", &aligned);
    assert!(ok, "构建失败：\n{err}");

    let Some(p) = symbol_addr(&e_plain, "IDT") else {
        eprintln!("跳过：没有 llvm-readelf");
        return;
    };
    let a = symbol_addr(&e_aligned, "IDT").expect("读不到 IDT");

    assert_eq!(
        p % 16,
        1,
        "没有 repr(align) 时 IDT 应紧跟 1 字节的 PAD（1 mod 16），实际 {p:#x}"
    );
    assert_eq!(a % 16, 0, "有 repr(align(16)) 时必须 16 对齐，实际 {a:#x}");
}

/// 对齐值不合法要报 `E-ATTR-VALUE`，不能静默当成 1 或随便取整。
#[test]
fn repr_align_rejects_bad_values() {
    for n in ["3", "0", "8192"] {
        let text = format!(
            "#[repr(align({n}))]\nstatic mut IDT: [u8; 16] = [0u8; 16]\n\n#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n"
        );
        let src = source(&format!("align_bad_{n}.man"), &text);
        let (ok, stderr) = compile(&["--freestanding", "--kernel-only"], &src);
        assert!(!ok, "`align({n})` 应该被拒");
        assert!(
            stderr.contains("E-ATTR-VALUE"),
            "`align({n})` 应报 E-ATTR-VALUE：\n{stderr}"
        );
    }
}

/// `static` 上只支持 `repr(align(N))`；`repr(C)`/`repr(packed)` 是给 struct 的。
#[test]
fn repr_c_on_a_static_is_rejected() {
    let src = source(
        "static_repr_c.man",
        "#[repr(C)]\nstatic mut IDT: [u8; 16] = [0u8; 16]\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n",
    );
    let (ok, stderr) = compile(&["--freestanding", "--kernel-only"], &src);
    assert!(!ok, "`repr(C)` 用在 static 上应该被拒");
    assert!(
        stderr.contains("E-ATTR-UNSUPPORTED"),
        "应报 E-ATTR-UNSUPPORTED：\n{stderr}"
    );
}

/// 运行期验收：IDT 非零且 16 字节对齐（在 x86_64 内核里真跑一遍）。
#[test]
fn aligned_static_is_aligned_at_runtime() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
static mut PAD: [u8; 1] = [0u8; 1]

#[repr(align(16))]
static mut IDT: [u8; 4096] = [0u8; 4096]

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut a: usize = 0
    unsafe {
        a = IDT as usize
    }
    if a != 0 {
        if a % 16 == 0 {
            unsafe { asm!("movw $$0x3F8, %dx") }
            unsafe { asm!("movb $$0x41, %al") }
            unsafe { asm!("outb %al, %dx") }
        }
    }
    loop { }
}
"#;
    let elf = build_elf("align_rt.man", text);
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"A",
        "IDT 应该非零且 16 字节对齐（否则不打印 A）"
    );
}

// ---------------------------------------------------------------- L5b-3：地点写入

/// P0 回归：`*((p as usize) as *mut T) = v` 曾经被降级成"把值写进一个临时变量"。
///
/// 语义层接受它是地点（`*expr` 是地点），但 `try_place` 的 Deref 分支要求
/// 内层本身也是 place，于是掉进 `lower_place` 的兜底：先 `load` 一次再存到临时槽。
/// **写入静默丢失**，读回来还是旧值。L5b-3 搭 IDT 时踩到（串口停在 `BL`、三重故障）。
#[test]
fn write_through_a_deref_of_a_cast_is_a_real_store() {
    let src = source(
        "write_cast_place.man",
        "static mut CELL: u64 = 0\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn w(v: u64) {\n    unsafe {\n        *((CELL as usize) as *mut u64) = v\n    }\n}\n",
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
    let ir = String::from_utf8_lossy(&out.stdout).to_string();

    // 算指针这一步必须在：`ptrtoint` + `inttoptr`
    assert!(
        ir.contains("inttoptr"),
        "`as *mut u64` 应该降级成 inttoptr：\n{ir}"
    );

    // 关键区别：
    //   正确 → `store i64 ..., ptr %tK`（写进算出来的指针）
    //   错误 → `store i64 ..., ptr %aK`（写进 alloca 临时槽，而且还会先多一次 load）
    let written_through_pointer = ir.lines().any(|line| {
        let line = line.trim_start();
        let Some(rest) = line.strip_prefix("store i64 ") else {
            return false;
        };
        let Some((_, ptr_operand)) = rest.rsplit_once(", ptr ") else {
            return false;
        };
        // `%a…` 是 alloca（栈槽），`%t…` 是临时值（这里就是算出来的指针）
        ptr_operand.starts_with("%t")
    });
    assert!(
        written_through_pointer,
        "`*((p as usize) as *mut u64) = v` 必须真的往算出来的指针里 store；\
         否则写入落到 alloca 临时槽、静默丢失。\n{ir}"
    );
}

/// 同一件事的运行期证据：写进去、读回来，值对才打印 `W`。
#[test]
fn write_through_a_cast_place_roundtrips_at_runtime() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
static mut CELL: u64 = 0

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    unsafe {
        *((CELL as usize) as *mut u64) = 0x57
    }
    let mut v: u64 = 0
    unsafe {
        v = *((CELL as usize) as *const u64)
    }
    if v == 0x57 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x57, %al") }
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("write_cast.man", text);
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"W",
        "经 cast 地点写入后读回来应该还是 0x57（否则写入被静默丢了）"
    );
}

// ---------------------------------------------------------------- L2.5：推断的边界

/// 规划 §3.8：无注解时默认 `i32`，但**超出 `i32` 必须报错**。
///
/// 之前这里静默截断：`let x = 5000000000` 变成 `store i32 705032704`
/// （5000000000 mod 2^32）——静默错值，P0。
#[test]
fn big_literal_without_annotation_is_an_error() {
    let src = source("big_lit.man", "fn f() {\n    let x = 5000000000\n}\n");
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "超出 i32 的字面量不该静默通过");
    assert!(
        stderr.contains("E-LIT-RANGE"),
        "应报 E-LIT-RANGE：\n{stderr}"
    );
    assert!(stderr.contains("i32"), "help 应指出默认是 i32：\n{stderr}");
}

/// 反例：写了注解就合法（`u64` 放得下）。
#[test]
fn big_literal_with_annotation_is_fine() {
    let src = source("big_ann.man", "fn f() {\n    let x: u64 = 5000000000\n}\n");
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "带注解应该通过：\n{stderr}");
}

/// 规划 §3.8：初始值没有类型 → `E-INFER-AMBIGUOUS`，不能报成"没有初始值"。
#[test]
fn untyped_initializer_is_ambiguous_not_missing() {
    let src = source("ambig.man", "fn f() {\n    let a = []\n}\n");
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "空数组字面量推不出元素类型，不该通过");
    assert!(
        stderr.contains("E-INFER-AMBIGUOUS"),
        "应报 E-INFER-AMBIGUOUS：\n{stderr}"
    );
    assert!(
        !stderr.contains("E-MISSING-TYPE"),
        "有初值时不该报「没有初始值」：\n{stderr}"
    );
}

/// 对照：真没有初值也没有类型，才是 `E-MISSING-TYPE`。
#[test]
fn missing_type_is_reserved_for_declarations_without_init() {
    let src = source("no_init.man", "fn f() {\n    let x\n}\n");
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok);
    assert!(
        stderr.contains("E-MISSING-TYPE"),
        "应报 E-MISSING-TYPE：\n{stderr}"
    );
}

/// P0 回归：`while` / `loop` 体的**尾表达式**位置上，调用曾经被整条丢掉。
///
/// `lower_expr` 只"算"不"发射"（Call 的 assign 由调用方做）。`while`/`loop` 收尾时
/// 直接 `let _ = lower_expr(tail)`，于是 `while ... { uart_putc(b) }` 这种循环体
/// 在 MIR 里只剩实参计算、`call` 消失——副作用静默丢失。
/// （L5b-4 写十六进制输出时踩到：`put_hex64` 一个字符都打不出来。）
#[test]
fn call_in_loop_tail_is_emitted() {
    let src = source(
        "loop_tail.man",
        "fn g() {\n    unsafe { asm!(\"hlt\") }\n}\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn f() {\n    let mut i: u64 = 0\n    while i < 3 {\n        i = i + 1\n        g()\n    }\n}\n",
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
    assert!(
        ir.contains("call void @l.g()"),
        "循环体尾部的调用必须真的发出来（否则循环体整条消失）：\n{ir}"
    );
}

/// 同一件事的运行期证据：循环体尾部调用的函数真的被执行 3 次。
#[test]
fn call_in_loop_tail_runs_at_runtime() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
fn tick() {
    let ch: u8 = 0x41
    let port: u16 = 0x3F8
    unsafe { asm!("outb $0, $1", in(reg) ch, in("dx") port) }
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut i: u64 = 0
    while i < 3 {
        i = i + 1
        tick()
    }
    loop { }
}
"#;
    let elf = build_elf("loop_tail_rt.man", text);
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"AAA",
        "循环体尾部的 tick() 应该跑 3 次（每次打印 A）"
    );
}

/// §8.2b：未使用的局部绑定 → `W-UNUSED-VARIABLE`，**警告不是错误**（退出码 0）。
#[test]
fn unused_local_is_warned_but_not_fatal() {
    let src = source(
        "unused_warn.man",
        "fn f() {\n    let unused = 1\n    unsafe { asm!(\"hlt\") }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("W-UNUSED-VARIABLE"), "应报未使用警告：{err}");
    assert!(err.contains("unused"), "要指名是哪个变量：{err}");
    assert!(out.status.success(), "警告不该让编译失败：{err}");
}

/// `_` 模式不报（`let _ = f()` 是"故意丢弃"，不是写错）。
#[test]
fn underscore_pattern_suppresses_the_unused_warning() {
    let src = source(
        "unused_wild.man",
        "fn f() {\n    let _ = 42\n    unsafe { asm!(\"hlt\") }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("W-UNUSED-VARIABLE"), "`_` 不该报警告：{err}");
    assert!(out.status.success());
}

/// 第 150 轮：`let _x = ...` 与参数 / `for` 变量统一——`_` 开头表示"故意不用"，
/// 不报 `W-UNUSED-VARIABLE`（典型场景：RAII 守卫 `let _cs = critical_section_enter()`，
/// 令牌的值由 Drop 使用）。
#[test]
fn underscore_prefixed_local_is_not_warned() {
    let src = source(
        "unused_underscore_local.man",
        "fn f() {\n    let _ignored = 42\n    let _cs = critical_section_enter()\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !err.contains("W-UNUSED-VARIABLE"),
        "`_` 开头的局部不该报警告：{err}"
    );
    assert!(out.status.success(), "应编译通过：{err}");
}

/// 23 章 SYN-2（第 150 轮）：`critical_section_enter()` 返回 RAII 令牌：
/// 构造 = `pushfq; pop; cli`；析构 = `push flags; popfq`（恢复**先前** IF，不是无条件 sti）；
/// 令牌**非 Copy**、**类型不可命名**（不能伪造/构造）、无参数。
#[test]
fn critical_section_token_is_raii_and_unforgeable() {
    // IR：构造发 pushfq/cli；作用域结束调用 drop glue；drop glue 里 popfq。
    let ok_src = source(
        "cs_ok.man",
        "fn f() {\n    let _cs = critical_section_enter()\n    unsafe { asm!(\"nop\") }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&ok_src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(ir.contains("pushfq"), "应发出 `pushfq` 保存 RFLAGS：\n{ir}");
    assert!(
        ir.contains("pushq $0; popfq"),
        "drop glue 应 `push flags; popfq` 恢复先前 IF：\n{ir}"
    );
    assert!(
        ir.contains("@__man_drop_"),
        "令牌作用域结束应调用 drop glue：\n{ir}"
    );

    // 非 Copy：第二次使用 → E-USE-AFTER-MOVE
    let copy_use = source(
        "cs_copy.man",
        "fn f() {\n    let a = critical_section_enter()\n    let b = a\n    let c = a\n    let _ = b\n    let _ = c\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &copy_use);
    assert!(!ok, "令牌非 Copy：用完一次再用必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断不对：{stderr}");

    // 第 153 轮：令牌类型**可命名**（`&CriticalSection` 参数/返回/结构体字段），
    // 但只能由 `critical_section_enter()` 产生——未初始化/const/static 都不能伪造令牌。
    let named = source(
        "cs_named.man",
        "fn f() {\n    let x: CriticalSection = critical_section_enter()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &named);
    assert!(ok, "令牌类型可命名（显式标注应通过）：{stderr}");

    // 未初始化的令牌局部：`&cs` 会绕过 Shared 的令牌门控 → 必须拒绝
    let uninit = source(
        "cs_uninit.man",
        "fn f() {\n    let cs: CriticalSection\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &uninit);
    assert!(!ok, "未初始化的令牌局部必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断不对：{stderr}");

    // `const`/`static` 令牌：const 不是运行期值（`&C` 会绕过门控）；static 令牌=永久关中断
    let const_cs = source(
        "cs_const.man",
        "const C: CriticalSection = critical_section_enter()\n",
    );
    let (ok, stderr) = compile(&["--check"], &const_cs);
    assert!(!ok, "const 令牌必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断不对：{stderr}");

    let static_cs = source("cs_static.man", "static mut S: CriticalSection = 0\n");
    let (ok, stderr) = compile(&["--check"], &static_cs);
    assert!(!ok, "static mut 令牌必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断不对：{stderr}");

    // 返回 `&CriticalSection`：GAP-01 保守拒绝返回引用
    let ret_ref = source(
        "cs_ret_ref.man",
        "fn get() &CriticalSection {\n    let cs = critical_section_enter()\n    return &cs\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ret_ref);
    assert!(!ok, "返回令牌引用必须报错");
    assert!(stderr.contains("E-BORROW-ESCAPE"), "诊断不对：{stderr}");

    // 参数个数
    let arity = source(
        "cs_arity.man",
        "fn f() {\n    let _x = critical_section_enter(1)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &arity);
    assert!(!ok, "critical_section_enter 不接受参数");
    assert!(stderr.contains("E-CALL-ARITY"), "诊断不对：{stderr}");
}

/// 「只写不读」也报同一诊断（§8.2b）：赋值目标不算一次读取。
/// 第 154 轮（ISR-4/ISR-8 收口）：ISR 调用图内**禁止间接调用**（函数指针/`dyn`/闭包）。
/// ISR-3/4/7/8/9 的静态检查只追直接调用；间接调用会让它们全部失效
/// （实测旧行为：ISR 经 fn 指针调分配函数 / `#[blocking]` 函数 → exit 0）。
#[test]
fn isr_indirect_calls_are_rejected() {
    // 经 fn 指针调分配函数（旧行为绕过 ISR-3）
    let alloc_ptr = source(
        "isr_indirect_alloc.man",
        "#[interrupt(0)]\nfn handler() {\n    let f: fn() = worker\n    f()\n}\nfn worker() {\n    let _ = string_new()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &alloc_ptr);
    assert!(!ok, "ISR 经函数指针调分配函数必须报错");
    assert!(stderr.contains("E-ISR-INDIRECT"), "诊断不对：{stderr}");
    assert!(
        !stderr.contains("E-ISR-ALLOC"),
        "间接调用不追调用图，不应误报 E-ISR-ALLOC：{stderr}"
    );

    // 经 fn 指针调 `#[blocking]` 函数（旧行为绕过 ISR-4）
    let blocking_ptr = source(
        "isr_indirect_block.man",
        "#[blocking]\nfn slow() {\n}\n#[interrupt(0)]\nfn handler() {\n    let f: fn() = slow\n    f()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &blocking_ptr);
    assert!(!ok, "ISR 经函数指针调阻塞函数必须报错");
    assert!(stderr.contains("E-ISR-INDIRECT"), "诊断不对：{stderr}");
    assert!(
        !stderr.contains("E-ISR-BLOCKING"),
        "间接调用不追调用图，不应误报 E-ISR-BLOCKING：{stderr}"
    );

    // 经 helper 间接调（调用图传播）
    let via_helper = source(
        "isr_indirect_helper.man",
        "fn worker() {\n    let _ = string_new()\n}\nfn hub() {\n    let f: fn() = worker\n    f()\n}\n#[interrupt(0)]\nfn handler() {\n    hub()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &via_helper);
    assert!(!ok, "ISR 经 helper 间接调必须报错");
    assert!(stderr.contains("E-ISR-INDIRECT"), "诊断不对：{stderr}");

    // `dyn Fn` 调用
    let dyn_call = source(
        "isr_indirect_dyn.man",
        "#[interrupt(0)]\nfn handler() {\n    let n = 1i64\n    let c = |x: i64| -> i64 {\n        return x + n\n    }\n    let f: &dyn Fn(i64) -> i64 = &c as &dyn Fn(i64) -> i64\n    let _ = f(1i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &dyn_call);
    assert!(!ok, "ISR 里 `dyn Fn` 调用必须报错");
    assert!(
        stderr.contains("E-ISR-INDIRECT") && stderr.contains("dyn"),
        "诊断不对：{stderr}"
    );

    // 捕获闭包直接调用
    let closure_call = source(
        "isr_indirect_closure.man",
        "#[interrupt(0)]\nfn handler() {\n    let n = 1i64\n    let c = |x: i64| -> i64 {\n        return x + n\n    }\n    let _ = c(1i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &closure_call);
    assert!(!ok, "ISR 里捕获闭包调用必须报错");
    assert!(
        stderr.contains("E-ISR-INDIRECT") && stderr.contains("闭包"),
        "诊断不对：{stderr}"
    );

    // 正例：ISR 直接调 helper；主上下文可用函数指针/闭包
    let ok_src = source(
        "isr_indirect_ok.man",
        "fn helper() {\n    let _ = 1u64\n}\n#[interrupt(0)]\nfn handler() {\n    helper()\n}\nfn main_ctx() {\n    let p: fn() = helper\n    p()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "ISR 直接调用 + 主上下文间接调用应通过：{stderr}");
}

/// 第 154 轮（L8b-4 补齐）：`#[no_alloc]` 函数不能经函数指针/`dyn`/闭包间接调用
/// （调用图只追直接调用，无法证明不分配；旧行为 exit 0）。
#[test]
fn no_alloc_rejects_indirect_calls() {
    let direct = source(
        "noalloc_indirect.man",
        "#[no_alloc]\nfn g() {\n    let f: fn() = worker\n    f()\n}\nfn worker() {\n    let _ = string_new()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &direct);
    assert!(!ok, "no_alloc 经函数指针调分配函数必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("间接调用") && stderr.contains('g'),
        "诊断不对：{stderr}"
    );

    let via_helper = source(
        "noalloc_indirect_helper.man",
        "#[no_alloc]\nfn g() {\n    hub()\n}\nfn hub() {\n    let f: fn() = worker\n    f()\n}\nfn worker() {\n    let _ = string_new()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &via_helper);
    assert!(!ok, "no_alloc 经 helper 间接调必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断不对：{stderr}");

    let closure = source(
        "noalloc_closure.man",
        "#[no_alloc]\nfn g() {\n    let n = 1i64\n    let c = |x: i64| -> i64 {\n        return x + n\n    }\n    let _ = c(1i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &closure);
    assert!(!ok, "no_alloc 里闭包调用必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断不对：{stderr}");

    // 正例：no_alloc 只直接调不分配的 helper
    let ok_src = source(
        "noalloc_indirect_ok.man",
        "#[no_alloc]\nfn g() {\n    helper()\n}\nfn helper() {\n    let _ = 1u64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "no_alloc 直接调用应通过：{stderr}");
}

/// 第 153 轮（SYN-2/SYN-3 收口）：令牌类型 `CriticalSection` **可命名**——
/// helper 可接 `&CriticalSection` 参数并在令牌保护下访问 `Shared<T>`；也可放进结构体字段；
/// 令牌仍只能由 `critical_section_enter()` 产生（未初始化/const/static 见上一条测试）。
#[test]
fn critical_section_type_is_nameable_and_composable() {
    // helper 持 &CriticalSection 访问 Shared（该 token 由调用方给出）
    let helper = source(
        "cs_helper.man",
        "fn read(s: &Shared<u64>, cs: &CriticalSection) u64 {\n    let v = shared_read(*s, cs)\n    return v\n}\nfn write(s: &mut Shared<u64>, cs: &CriticalSection, v: u64) {\n    shared_write(*s, cs, v)\n}\nfn main_ctx() {\n    let mut s = shared_new(0u64)\n    let cs = critical_section_enter()\n    write(&mut s, &cs, 42u64)\n    let x = read(&s, &cs)\n    if x == 42u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &helper);
    assert!(
        ok,
        "helper 持 &CriticalSection 应可访问 Shared<T>：{stderr}"
    );

    // 令牌可作返回值（RAII 所有权转移；调用方负责 Drop）
    let make = source(
        "cs_make.man",
        "fn enter() CriticalSection {\n    return critical_section_enter()\n}\nfn f() {\n    let cs = enter()\n    let s = shared_new(0u64)\n    let v = shared_read(s, &cs)\n    if v == 0u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &make);
    assert!(ok, "返回 CriticalSection 令牌应通过：{stderr}");

    // 令牌可放进结构体字段；用 `&h.cs` 访问 Shared
    let holder = source(
        "cs_holder.man",
        "struct Hold {\n    cs: CriticalSection,\n    tag: u64\n}\nfn f() {\n    let s = shared_new(7u64)\n    let h = Hold(critical_section_enter(), 7u64)\n    let v = shared_read(s, &h.cs)\n    if v == 7u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &holder);
    assert!(ok, "令牌作结构体字段应通过：{stderr}");

    // ISR 不能接 `&CriticalSection` 参数（ISR-2：签名不得含引用）
    let isr = source(
        "cs_isr_token.man",
        "#[interrupt(0)]\nfn handler(cs: &CriticalSection) {\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &isr);
    assert!(!ok, "ISR 不能接令牌引用参数");
    assert!(stderr.contains("E-ISR-REF-SIGNATURE"), "诊断不对：{stderr}");
}

/// 第 153 轮（GL-04a 补齐）：owned 值被搬进聚合/容器 = move（与 `let y = x` 同规则）：
/// - `[s, s]` / `[cs, cs]` / `H(cs)` 后再用同一局部 → `E-USE-AFTER-MOVE`；
/// - `vec_push(v, s)` 后再用 s → `E-USE-AFTER-MOVE`；再 `drop(s)` → `E-DOUBLE-DROP`；
/// - 正例：不同 owned 值搬进数组/vec/结构体合法。
#[test]
fn owned_values_in_aggregates_are_moved() {
    // String 填两次数组：旧行为会双 free
    let arr_dup = source(
        "move_arr_dup.man",
        "fn f() {\n    let s = string_new()\n    let arr = [s, s]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &arr_dup);
    assert!(!ok, "同一个 owned 值填两次数组必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断不对：{stderr}");

    // 令牌填两次数组（复制令牌会破坏互斥）
    let cs_dup = source(
        "move_cs_dup.man",
        "fn f() {\n    let cs = critical_section_enter()\n    let arr = [cs, cs]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &cs_dup);
    assert!(!ok, "同一个令牌填两次数组必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断不对：{stderr}");

    // 结构体构造后源局部还能用（旧行为会复制 token/String）
    let ctor_dup = source(
        "move_ctor_dup.man",
        "struct H {\n    cs: CriticalSection,\n    t: u64\n}\nfn f() {\n    let cs = critical_section_enter()\n    let h = H(cs, 1u64)\n    let cs2 = cs\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ctor_dup);
    assert!(!ok, "结构体构造后源令牌还能用必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断不对：{stderr}");

    // vec_push 后源 String 还能用 → 双 free
    let push_dup = source(
        "move_push_dup.man",
        "fn f() {\n    let mut v: Vec<String> = vec_new()\n    let s = string_new()\n    vec_push(v, s)\n    vec_push(v, s)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &push_dup);
    assert!(!ok, "vec_push 后源值还能用必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断不对：{stderr}");

    let push_drop = source(
        "move_push_drop.man",
        "fn f() {\n    let mut v: Vec<String> = vec_new()\n    let s = string_new()\n    vec_push(v, s)\n    drop(s)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &push_drop);
    assert!(!ok, "vec_push 后再 drop 源值必须报错");
    assert!(stderr.contains("E-DOUBLE-DROP"), "诊断不对：{stderr}");

    // 正例：不同 owned 值搬进数组 / vec / 结构体
    let ok_src = source(
        "move_ok.man",
        "struct H {\n    t: u64\n}\nfn f() {\n    let a = string_new()\n    let b = string_new()\n    let arr = [a, b]\n    let mut v: Vec<String> = vec_new()\n    let c = string_new()\n    vec_push(v, c)\n    let d = string_new()\n    vec_push(v, d)\n    let h = H(1u64)\n    let _ = h\n    let _ = arr\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "不同 owned 值搬进数组/vec 应通过：{stderr}");
}

/// 第 156 轮（SYN-2 收口）：`CriticalSection` 临界区内（令牌持有期间）禁止
/// 分配/释放、可能阻塞的 I/O、`#[blocking]` 调用（含经调用链）与未知外部/间接调用。
#[test]
fn critical_section_forbids_alloc_blocking_and_unknown_calls() {
    // 正例：CS 内只做 Shared/普通计算/直接 helper；分配在 CS 外；显式 drop(cs) 后分配也可
    let ok_src = source(
        "cs_effect_ok.man",
        "fn helper() {\n    let _ = 1u64\n}\nfn main_ctx() {\n    let before = string_new()\n    let mut s = shared_new(0u64)\n    let cs = critical_section_enter()\n    shared_write(s, &cs, 42u64)\n    let v = shared_read(s, &cs)\n    helper()\n    let cs2 = critical_section_enter()\n    if v == 42u64 {\n    }\n    drop(cs2)\n    drop(cs)\n    let after = format(\"n=@{1}\")\n    let _ = before\n    let _ = after\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "CS 内无副作用/显式 drop 后分配应通过：{stderr}");

    // 分配：format（含 String 分配 + 析构）
    let fmt = source(
        "cs_effect_format.man",
        "fn f() {\n    let cs = critical_section_enter()\n    let s = format(\"n=@{1}\")\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &fmt);
    assert!(!ok, "CS 内 format 必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");

    // 释放：CS 内 drop(String) → 析构 free
    let drop_str = source(
        "cs_effect_drop.man",
        "fn f() {\n    let s = string_new()\n    let cs = critical_section_enter()\n    drop(s)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &drop_str);
    assert!(!ok, "CS 内 drop(String) 必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");
    assert!(stderr.contains("析构"), "应指出析构 free：{stderr}");

    // 可能分配：CS 内 vec_push（Vec 在 CS 外声明）
    let push = source(
        "cs_effect_vec.man",
        "fn f() {\n    let mut v: Vec<u64> = vec_new()\n    let cs = critical_section_enter()\n    vec_push(v, 1u64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &push);
    assert!(!ok, "CS 内 vec_push 必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");
    assert!(stderr.contains("vec_push"), "应指出 vec_push：{stderr}");

    // 阻塞：直接调 #[blocking]
    let blocking = source(
        "cs_effect_block.man",
        "#[blocking]\nfn slow() {\n}\nfn f() {\n    let cs = critical_section_enter()\n    slow()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &blocking);
    assert!(!ok, "CS 内调 #[blocking] 必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");
    assert!(stderr.contains("blocking"), "应指出 blocking：{stderr}");

    // 阻塞经调用链
    let blocking_helper = source(
        "cs_effect_block_helper.man",
        "#[blocking]\nfn slow() {\n}\nfn hub() {\n    slow()\n}\nfn f() {\n    let cs = critical_section_enter()\n    hub()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &blocking_helper);
    assert!(!ok, "CS 内经 helper 调 #[blocking] 必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");

    // 间接调用（函数指针）
    let indirect = source(
        "cs_effect_indirect.man",
        "fn helper() {\n    let _ = 1u64\n}\nfn f() {\n    let cs = critical_section_enter()\n    let p: fn() = helper\n    p()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &indirect);
    assert!(!ok, "CS 内间接调用必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");

    // 可能阻塞的 I/O：print
    let print = source(
        "cs_effect_print.man",
        "fn f() {\n    let cs = critical_section_enter()\n    print(\"n=@{1}\")\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &print);
    assert!(!ok, "CS 内 print 必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");

    // 未知外部调用：extern 声明
    let ext = source(
        "cs_effect_extern.man",
        "extern \"C\" fn ext()\nfn f() {\n    let cs = critical_section_enter()\n    ext()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ext);
    assert!(!ok, "CS 内调无函数体 extern 必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");

    // 令牌移进帮手：帮手（owned 令牌参数）里分配 → 报；帮手无副作用 → 之后分配可以
    let take_alloc = source(
        "cs_effect_take_alloc.man",
        "fn take(cs: CriticalSection) {\n    let _ = format(\"n=@{1}\")\n}\nfn f() {\n    let cs = critical_section_enter()\n    take(cs)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &take_alloc);
    assert!(!ok, "帮手持有 owned 令牌时分配必须报错");
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");

    let take_ok = source(
        "cs_effect_take_ok.man",
        "fn take(cs: CriticalSection) {\n    let _ = 1u64\n}\nfn f() {\n    let cs = critical_section_enter()\n    take(cs)\n    let s = string_new()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &take_ok);
    assert!(ok, "令牌移进无副作用帮手后，分配在 CS 外应通过：{stderr}");
}

/// 第 157 轮（GAP-07）：`Cap` 反伪造/反复制加固。
/// - 复制能力：`[cap, cap]`、`take(cap); take(cap)`、含 Cap 结构体 `let h2 = h; let h3 = h`
///   → `E-USE-AFTER-MOVE`（Cap 非 Copy 且按 owned 值 move 追踪）；
/// - 伪造能力：未初始化 `Cap`/含 Cap 结构体、`static mut`/`const` Cap → `E-UNSUPPORTED`；
/// - 单次 move / 借用 / 字段读仍按设计（字段读 `E-CAP-COPY`）。
#[test]
fn cap_forgery_and_duplication_are_rejected() {
    // 数组重复
    let arr_dup = source(
        "cap_arr_dup.man",
        "fn f() {\n    unsafe {\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(0x1000usize)\n        let arr = [cap, cap]\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &arr_dup);
    assert!(!ok, "同一 Cap 填两次数组必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断码不对：{stderr}");

    // 按值传参两次
    let param_dup = source(
        "cap_param_dup.man",
        "fn take(c: Cap<Mmio<u32>>) {\n}\nfn f() {\n    unsafe {\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(0x1000usize)\n        take(cap)\n        take(cap)\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &param_dup);
    assert!(!ok, "同一 Cap 按值传参两次必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断码不对：{stderr}");

    // 含 Cap 结构体复制（H 非 Copy，按 owned move 追踪）
    let struct_copy = source(
        "cap_struct_copy.man",
        "struct H {\n    c: Cap<Mmio<u32>>\n}\nfn f() {\n    unsafe {\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(0x1000usize)\n        let h = H(cap)\n        let h2 = h\n        let h3 = h\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &struct_copy);
    assert!(!ok, "含 Cap 结构体复制必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断码不对：{stderr}");

    // 未初始化 Cap 局部
    let uninit_cap = source(
        "cap_uninit.man",
        "fn f() {\n    let c: Cap<Mmio<u32>>\n    unsafe {\n        let v = cap_mmio_read(c, 0usize)\n        let _ = v\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &uninit_cap);
    assert!(!ok, "未初始化的 Cap 局部必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");
    assert!(stderr.contains("Cap"), "应指出 Cap：{stderr}");

    // 未初始化含 Cap 结构体
    let uninit_holder = source(
        "cap_uninit_holder.man",
        "struct H {\n    c: Cap<Mmio<u32>>\n}\nfn f() {\n    let h: H\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &uninit_holder);
    assert!(!ok, "未初始化的含 Cap 结构体必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");

    // static mut Cap（零初始化 = 伪造能力）
    let static_mut = source("cap_static_mut.man", "static mut C: Cap<Mmio<u32>> = 0\n");
    let (ok, stderr) = compile(&["--check"], &static_mut);
    assert!(!ok, "static mut Cap 必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");

    // const Cap
    let const_cap = source(
        "cap_const.man",
        "const C: Cap<Mmio<u32>> = cap_from_mmio(0usize)\n",
    );
    let (ok, stderr) = compile(&["--check"], &const_cap);
    assert!(!ok, "const Cap 必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");

    // 字段读（Cap 不能按值取出）仍 E-CAP-COPY
    let field_read = source(
        "cap_field_read.man",
        "struct H {\n    c: Cap<Mmio<u32>>\n}\nfn f() {\n    unsafe {\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(0x1000usize)\n        let h = H(cap)\n        let c2 = h.c\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &field_read);
    assert!(!ok, "从结构体按值取 Cap 字段必须报错");
    assert!(stderr.contains("E-CAP-COPY"), "诊断码不对：{stderr}");

    // 正例：单次 move 进函数 / 进结构体 / 借用 / 多次安全使用（cap_mmio_read/write）
    let ok_src = source(
        "cap_move_once.man",
        "struct H {\n    c: Cap<Mmio<u32>>\n}\nfn take(c: Cap<Mmio<u32>>) {\n    unsafe {\n        let v = cap_mmio_read(c, 0usize)\n        let _ = v\n    }\n}\nfn ro(c: &Cap<Mmio<u32>>) u32 {\n    unsafe {\n        return cap_mmio_read(*c, 0usize)\n    }\n}\nfn f() {\n    unsafe {\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(0x1000usize)\n        let v = ro(&cap)\n        let _ = v\n        let h = H(cap)\n        let h2 = h\n        take_h(h2)\n    }\n}\nfn take_h(h: H) {\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "Cap 单次 move / 借用应通过：{stderr}");
}

/// 第 157 轮（GAP-07）：`lanc audit unsafe` 也审计 `unsafe fn` 与 Cap 构造点
/// （`cap_from_mmio`）——缺 `#[unsafe(reason)]` 必须失败；带理由通过且输出列出 Cap 构造数。
#[test]
fn audit_covers_cap_construction_and_unsafe_fn() {
    // unsafe fn + cap_from_mmio 无理由 → 失败（旧行为："没有函数使用 unsafe" exit 0）
    let no_reason = source(
        "audit_cap_no_reason.man",
        "unsafe fn f(addr: usize) {\n    let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)\n    let _ = cap\n}\n",
    );
    let out = Command::new(lanc())
        .arg("audit")
        .arg("unsafe")
        .arg(&no_reason)
        .output()
        .expect("跑 lanc audit");
    assert!(
        !out.status.success(),
        "unsafe fn 里铸能力缺理由必须审计失败"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E-UNSAFE-REASON"), "{err}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Cap 构造"), "应列出 Cap 构造数：{stdout}");
    assert!(stdout.contains("unsafe fn"), "应标出 unsafe fn：{stdout}");
    assert!(stdout.contains("缺理由"), "应标出缺理由：{stdout}");

    // 带理由 → 通过，输出里 Cap 构造 1
    let with_reason = source(
        "audit_cap_ok.man",
        "#[unsafe(reason = \"把设备寄存器窗铸成 MMIO 能力，硬件约定\")]\nunsafe fn f(addr: usize) {\n    let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)\n    let _ = cap\n}\n",
    );
    let out = Command::new(lanc())
        .arg("audit")
        .arg("unsafe")
        .arg(&with_reason)
        .output()
        .expect("跑 lanc audit");
    assert!(
        out.status.success(),
        "带理由应当通过：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("Cap 构造  1"),
        "应数到 1 处 Cap 构造：{stdout}"
    );
    assert!(stdout.contains("OK"), "应标 OK：{stdout}");

    // 普通 unsafe fn（无 Cap）缺理由 → 也失败
    let unsafe_fn = source(
        "audit_unsafe_fn_no_reason.man",
        "unsafe fn f(p: *const u8) u8 {\n    return *p\n}\n",
    );
    let out = Command::new(lanc())
        .arg("audit")
        .arg("unsafe")
        .arg(&unsafe_fn)
        .output()
        .expect("跑 lanc audit");
    assert!(!out.status.success(), "unsafe fn 缺理由必须审计失败");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("E-UNSAFE-REASON"), "{err}");
}

/// 第 158 轮（GAP-03/GL-04c 收口）：ISR 与 `#[no_alloc]` 的调用图不得调到**静态不可分析
/// 的外部调用**（无函数体 `extern "C"` 声明；库函数 `Callee::Lib` 同理）——
/// 旧行为：ISR 直接/经 helper 调 `extern "C" fn ext_io()` 均 exit 0（ISR-3/4/7/9 全部失效）；
/// `#[no_alloc]` 调 extern 声明也 exit 0（无法证明不分配）。
#[test]
fn isr_and_no_alloc_reject_unknown_external_calls() {
    // ISR 直接调 extern 声明
    let isr_direct = source(
        "isr_extern_direct.man",
        "extern \"C\" fn ext_io(x: u32) u32\n\n#[interrupt(0)]\nfn timer_irq() {\n    let v = ext_io(1u32)\n    let _ = v\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &isr_direct);
    assert!(!ok, "ISR 直接调 extern 声明必须报错");
    assert!(stderr.contains("E-ISR-EXTERN"), "诊断码不对：{stderr}");
    assert!(stderr.contains("ext_io"), "应指出外部函数名：{stderr}");

    // ISR 经 helper 调 extern 声明（调用图传播）
    let isr_via_helper = source(
        "isr_extern_helper.man",
        "extern \"C\" fn ext_io(x: u32) u32\nfn helper() u32 {\n    return ext_io(1u32)\n}\n#[interrupt(0)]\nfn timer_irq() {\n    let v = helper()\n    let _ = v\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &isr_via_helper);
    assert!(!ok, "ISR 经 helper 调 extern 声明必须报错");
    assert!(stderr.contains("E-ISR-EXTERN"), "诊断码不对：{stderr}");

    // 正例：ISR 只调同文件有函数体的 helper（静态可分析）仍通过
    let isr_ok = source(
        "isr_helper_ok.man",
        "fn helper(x: u32) u32 {\n    return x\n}\n#[interrupt(0)]\nfn timer_irq() {\n    let v = helper(1u32)\n    let _ = v\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &isr_ok);
    assert!(ok, "ISR 调同文件 helper 应通过：{stderr}");

    // `#[no_alloc]` 直接调 extern 声明
    let no_alloc_direct = source(
        "no_alloc_extern_direct.man",
        "extern \"C\" fn ext_io(x: u32) u32\n#[no_alloc]\nfn f() u32 {\n    return ext_io(1u32)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_alloc_direct);
    assert!(!ok, "no_alloc 直接调 extern 声明必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("no_alloc"),
        "诊断不对：{stderr}"
    );

    // `#[no_alloc]` 经 helper 调 extern 声明
    let no_alloc_helper = source(
        "no_alloc_extern_helper.man",
        "extern \"C\" fn ext_io(x: u32) u32\nfn helper() u32 {\n    return ext_io(1u32)\n}\n#[no_alloc]\nfn f() u32 {\n    return helper()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_alloc_helper);
    assert!(!ok, "no_alloc 经 helper 调 extern 声明必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("no_alloc"),
        "诊断不对：{stderr}"
    );

    // 正例：`#[no_alloc]` 只调同文件 helper 仍通过
    let no_alloc_ok = source(
        "no_alloc_helper_ok.man",
        "fn helper() u32 {\n    return 7u32\n}\n#[no_alloc]\nfn f() u32 {\n    return helper()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_alloc_ok);
    assert!(ok, "no_alloc 调同文件 helper 应通过：{stderr}");
}

#[test]
fn write_only_binding_is_warned() {
    let src = source(
        "unused_write_only.man",
        "fn f() {\n    let mut x = 0\n    x = 1\n    unsafe { asm!(\"hlt\") }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("W-UNUSED-VARIABLE") && err.contains('x'),
        "只写不读也要报：{err}"
    );
    assert!(out.status.success());
}

/// 读一次就不报——别把"用过的变量"也说成没用。
#[test]
fn read_binding_is_not_warned() {
    let src = source(
        "used_ok.man",
        "fn f() i64 {\n    let a = 7\n    let b = a + 1\n    unsafe { asm!(\"hlt\") }\n    return b\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !err.contains("W-UNUSED-VARIABLE"),
        "读过的变量不该报：{err}"
    );
}

// ---------------------------------------------------------------- L2.5：MIR DCE

/// 正例：只写不读的**纯计算**该被 DCE 删掉。
#[test]
fn dead_pure_computation_is_removed() {
    let src = source(
        "dce_dead.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let dead = 12345\n    unsafe { asm!(\"hlt\") }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let mir = String::from_utf8_lossy(&out.stdout);
    assert!(!mir.contains("12345"), "没人读的纯计算应该被删：\n{mir}");
}

/// 负例：调用**不能**删（不能只看签名猜 pure）。
#[test]
fn dead_computation_with_a_call_is_kept() {
    let src = source(
        "dce_call.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn side() {\n    unsafe { asm!(\"hlt\") }\n}\nfn f() {\n    let dead = side()\n    unsafe { asm!(\"hlt\") }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let mir = String::from_utf8_lossy(&out.stdout);
    assert!(
        mir.contains("call fn#1()"),
        "有副作用的调用必须留着：\n{mir}"
    );
}

/// 负例：经指针的读可能是 MMIO/volatile，不能删。
#[test]
fn dead_computation_reading_through_a_pointer_is_kept() {
    let src = source(
        "dce_deref.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(p: *const u32) {\n    let dead = *p\n    unsafe { asm!(\"hlt\") }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let mir = String::from_utf8_lossy(&out.stdout);
    assert!(
        mir.contains(".*"),
        "经指针读的结果即使没人用也不能删（可能是在读 MMIO）：\n{mir}"
    );
}

/// 正例：`return` 之后的代码不可达，DCE 要把那些块的语句清掉。
#[test]
fn code_after_return_is_dropped() {
    let src = source(
        "dce_unreach.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() i64 {\n    return 1\n    let dead = 2\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-mir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let mir = String::from_utf8_lossy(&out.stdout);
    assert!(
        !mir.contains("const 2"),
        "return 之后的代码不可达，应该被清掉：\n{mir}"
    );
}

// ---------------------------------------------------------------- L2.5：浮点

/// 规划 §3.8：浮点字面量**默认 `f64`**；后缀 `f32` 覆盖。
#[test]
fn float_literal_defaults_to_f64_and_suffix_overrides() {
    let src = source(
        "fp_lit.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() f64 {\n    let a = 3.14\n    return a\n}\nfn g() f32 {\n    let b = 1.5f32\n    return b\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("store double 3.14e0"),
        "无后缀的 3.14 应该是 f64：\n{ir}"
    );
    assert!(
        ir.contains("store float 1.5e0"),
        "`1.5f32` 应该是 f32：\n{ir}"
    );
}

/// 浮点没有整数上下文时不能悄悄当整数用。
#[test]
fn float_literal_needs_a_float_context() {
    let src = source(
        "fp_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let x: i32 = 3.14\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`let x: i32 = 3.14` 应该报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH"),
        "应报类型不匹配：\n{stderr}"
    );
}

/// 浮点在运行期要对：乘法、比较、int↔float 转换（QEMU 实跑）。
#[test]
fn float_arithmetic_comparison_and_casts_work() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! { loop { } }

#[entry]
fn _start() {
    let a = 1.5
    let b = 2.0
    let c = a * b
    if c == 3.0 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x46, %al") }   // 'F'
        unsafe { asm!("outb %al, %dx") }
    }
    let n: i64 = 7
    let d = n as f64
    if d / 2.0 > 3.0 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x44, %al") }   // 'D'
        unsafe { asm!("outb %al, %dx") }
    }
    let e = 10.0
    let m = e as i64
    if m == 10 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x49, %al") }   // 'I'
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("fp_rt.man", text);
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"FDI",
        "1.5*2.0==3.0（F）、(7 as f64)/2.0>3.0（D）、10.0 as i64==10（I）"
    );
}

// ---------------------------------------------------------------- 未使用参数

/// 参数也是绑定：没读过就报 `W-UNUSED-VARIABLE`（警告，不是错误）。
#[test]
fn unused_parameter_is_warned() {
    let src = source(
        "unused_param.man",
        "fn f(a: i64, b: i64) i64 {\n    return a\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("参数 `b`"), "应指名未使用的参数：{err}");
    assert!(out.status.success(), "警告不该让编译失败：{err}");
}

/// `_` 开头的参数按约定"故意不用"，不报。
#[test]
fn underscore_parameter_is_exempt() {
    let src = source(
        "underscore_param.man",
        "fn f(_unused: i64, used: i64) i64 {\n    return used\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !err.contains("W-UNUSED-VARIABLE"),
        "`_unused` 不该报：{err}"
    );
}

/// 失败语义（docs/l0/01-failure-model.md）：`f as i64` 遇到 NaN / 越界要 **panic**，
/// 不能把 LLVM 的 UB 直接发出去。
#[test]
fn float_to_int_nan_traps_instead_of_being_ub() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }   // 'P'
    unsafe { asm!("outb %al, %dx") }
    loop { }
}

#[entry]
fn _start() {
    let e = 10.0
    let m = e as i64
    if m == 10 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x49, %al") }   // 'I'
        unsafe { asm!("outb %al, %dx") }
    }
    let zero: f64 = 0.0
    let nan = zero / zero
    let k = nan as i64          // NaN → 必须 panic
    if k == 0 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x58, %al") }   // 'X'：不该出现
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("fp_nan.man", text);
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"IP",
        "先打 I（正常转换），NaN 转换时必须进 panic 打 P，不能出 X"
    );
}

#[test]
fn global_address_is_taken_via_ptr() {
    let src = source(
        "global_addr.man",
        "static mut IDT: [u8; 2048] = [0u8; 2048]\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() usize {\n    let mut p: usize = 0\n    unsafe {\n        p = IDT as usize\n    }\n    return p\n}\n",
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
    assert!(ir.contains("ptr @IDT"), "应当取到 @IDT 的地址：\n{ir}");
}

#[test]
#[ignore]
// 单字节串口断言对并行负载最敏感（BL 已出、内核字节晚到）→ 由 check.ps1 串行跑。
fn global_address_is_valid_at_runtime() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
static mut IDT: [u8; 2048] = [0u8; 2048]

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut addr: usize = 0
    unsafe {
        addr = IDT as usize
    }
    if addr > 0 {
        if addr < 0x2000000 {
            unsafe { asm!("movw $$0x3F8, %dx") }
            unsafe { asm!("movb $$0x47, %al") }
            unsafe { asm!("outb %al, %dx") }
        }
    }
    loop { }
}
"#;
    let elf = build_elf("global_addr.man", text);
    // 机器负载高（并行测试/杀毒扫描）时内核输出可能晚到；BL 引导前缀在、内核输出空
    // 属于**环境抖动**而不是语义错误，重试一次并放宽窗口。
    let mut out = boot(&qemu, &elf, 4);
    if out != b"G" {
        out = boot(&qemu, &elf, 8);
    }
    assert_eq!(out, b"G", "IDT 的地址应该落在 RAM 里");
}

/// 规划 L5b-2 验收「读写走 unsafe」：通过指针写全局，再读回来。
#[test]
fn pointer_write_to_global_roundtrips() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
static mut CELL: u64 = 0

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut got: u64 = 0
    unsafe {
        let p: *mut u64 = CELL as *mut u64
        *p = 0x47
        got = *p
    }
    if got == 0x47 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x47, %al") }
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("global_rw.man", text);
    assert_eq!(boot(&qemu, &elf, 4), b"G", "写进全局再读回来应该还是 0x47");
}

#[test]
fn pointer_write_emits_a_store() {
    let src = source(
        "deref_store.man",
        "static mut CELL: u64 = 0\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    unsafe {\n        let p: *mut u64 = CELL as *mut u64\n        *p = 65\n    }\n}\n",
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
    assert!(
        ir.contains("store i64 65, ptr"),
        "应该有一条真实 store：\n{ir}"
    );
}

// ---------------------------------------------------------------- 指针算术

#[test]
fn pointer_plus_int_uses_element_stride() {
    let src = source(
        "ptr_arith.man",
        "static mut IDT: [u64; 256] = [0u64; 256]\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() u64 {\n    let mut v: u64 = 0\n    unsafe {\n        let base: *mut u64 = IDT as *mut u64\n        let p: *mut u64 = base + 3\n        *p = 0x41\n        v = *p\n    }\n    return v\n}\n",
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
    assert!(
        ir.contains("getelementptr i64"),
        "指针加法要按元素类型走 GEP：\n{ir}"
    );
    // 我们刻意不加 inbounds：不承诺不越界
    assert!(
        !ir.contains("getelementptr inbounds i64"),
        "不该加 inbounds：\n{ir}"
    );
}

#[test]
fn pointer_arith_lands_on_the_right_element() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
static mut IDT: [u64; 256] = [0u64; 256]

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut ok: bool = false
    unsafe {
        let base: *mut u64 = IDT as *mut u64
        let p3: *mut u64 = base + 3
        *p3 = 0x4B
        if *base == 0 {
            if *p3 == 0x4B {
                ok = true
            }
        }
    }
    if ok {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x4B, %al") }
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("ptr_arith_run.man", text);
    assert_eq!(
        boot(&qemu, &elf, 4),
        b"K",
        "base+3 应该正好落在第 3 个元素上"
    );
}

#[test]
fn pointer_plus_non_integer_is_rejected() {
    let src = source(
        "ptr_arith_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(p: *mut u64) {\n    let q: *mut u64 = p + true\n}\n",
    );
    let (ok, stderr) = compile(&["--emit-ir"], &src);
    assert!(!ok, "指针不能加 bool");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");
}

// ---------------------------------------------------------------- P0-23：有符号减法

/// P0-23 回归：`5 - 6` **不许**误判溢出。
///
/// 原 bug：有符号减法的溢出判定第二项写成 `l ^ t`（等于第一项），
/// 于是 `x3 = x1 & x1 = x1`，只要 `a ^ t` 为负就报溢出 → `-O0` 下 `5 - 6` 直接 panic。
#[test]
fn subtraction_does_not_false_positive_overflow() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }   // 'P'：误判就会看到它
    unsafe { asm!("outb %al, %dx") }
    loop { }
}

#[entry]
fn _start() {
    let a: i32 = 5
    let b: i32 = 6
    let c = a - b
    if c == -1 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x54, %al") }   // 'T'
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("sub_no_false_positive.man", text);
    assert_eq!(boot(&qemu, &elf, 3), b"T", "5 - 6 必须是 -1，不许 panic");
}

/// P0-23 回归的另一半：真溢出**必须**仍然被抓到（别把检查修没了）。
#[test]
fn subtraction_still_detects_real_overflow() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }   // 'P'
    unsafe { asm!("outb %al, %dx") }
    loop { }
}

#[entry]
fn _start() {
    let zero: i32 = 0
    let big: i32 = zero - 2147483647 - 1   // = i32::MIN（两步都不溢出）
    let one: i32 = 1
    let c = big - one          // MIN - 1 → 必须 panic
    if c == 0 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x54, %al") }   // 'T'：不该出现
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("sub_real_overflow.man", text);
    assert_eq!(boot(&qemu, &elf, 3), b"P", "MIN - 1 必须 panic");
}

// ---------------------------------------------------------------- P0-20：as 白名单

/// P0-20 回归：`as` 只允许 06 章 §3.6.1 白名单里的格，其余报 `E-CAST-INVALID`。
#[test]
fn cast_outside_the_whitelist_is_rejected() {
    let cases: &[(&str, &str)] = &[
        (
            "cast_struct.man",
            "struct Point { x: i32, y: i32 }\n\nfn f(p: Point) i64 {\n    return p as i64\n}\n",
        ),
        (
            "cast_cap.man",
            "fn f(c: Cap<u8>) usize {\n    return c as usize\n}\n",
        ),
        (
            "cast_array.man",
            "fn f(a: [u8; 4]) u32 {\n    return a as u32\n}\n",
        ),
        (
            "cast_to_bool.man",
            "fn f(x: i32) bool {\n    return x as bool\n}\n",
        ),
    ];
    for (name, body) in cases {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name}: 不该通过：{stderr}");
        assert!(
            stderr.contains("E-CAST-INVALID"),
            "{name}: 应报 E-CAST-INVALID：{stderr}"
        );
    }
}

/// 白名单**内**的格必须照旧通过（别把 `as` 修成什么都拒）。
#[test]
fn cast_inside_the_whitelist_is_accepted() {
    let src = source(
        "cast_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn f(p: *mut u8, x: i64, y: f64, b: bool, c: char) usize {\n    let a = p as usize\n    let q = a as *mut u8\n    let i = x as i32\n    let j = y as i32\n    let k = x as f64\n    let bb = b as u8\n    let cc = c as u32\n    return a\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "白名单内的转换不该报错：{stderr}");
}

// ---------------------------------------------------------------- P0-19：fptosi/fptoui

/// P0-19 回归：浮点→**有符号**整数要用 `fptosi`（原来恒用 `fptoui`，负值是 poison）。
#[test]
fn float_to_signed_integer_uses_fptosi() {
    let src = source(
        "fptosi.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(x: f64) i32 {\n    return x as i32\n}\nfn g(x: f64) u32 {\n    return x as u32\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("fptosi double") && ir.contains("to i32"),
        "`f64 as i32` 必须是 fptosi：\n{ir}"
    );
    assert!(
        ir.contains("fptoui double"),
        "`f64 as u32` 仍应是 fptoui：\n{ir}"
    );
}

/// P0-19 运行期：负浮点转有符号整数要得到对的负数（不是 UB）。
#[test]
fn negative_float_casts_to_signed_integer() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }
    unsafe { asm!("outb %al, %dx") }
    loop { }
}

#[entry]
fn _start() {
    let x: f64 = 0.0 - 1.5
    let i = x as i32
    if i == -1 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x54, %al") }   // 'T'
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("neg_float_cast.man", text);
    assert_eq!(boot(&qemu, &elf, 3), b"T", "(-1.5) as i32 必须是 -1");
}

// ---------------------------------------------------------------- P0-13/P0-21（批 ②）

/// P0-13 回归：浮点取负必须是 `fneg`（`sub double 0, x` 是非法 IR，llvm-as 拒绝）。
#[test]
fn float_negation_uses_fneg() {
    let src = source(
        "fneg.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(x: f64) f64 {\n    let y = -x\n    return y\n}\n",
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
    assert!(ir.contains("fneg double"), "浮点取负应该用 fneg：\n{ir}");
    assert!(
        !ir.contains("sub double 0,"),
        "不许再发 `sub double 0, x`：\n{ir}"
    );
}

/// P0-13 运行期：`-x` 对浮点要得到对的负值。
#[test]
fn float_negation_works_at_runtime() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }
    unsafe { asm!("outb %al, %dx") }
    loop { }
}

#[entry]
fn _start() {
    let x: f64 = 1.5
    let y = -x
    if y == 0.0 - 1.5 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x54, %al") }   // 'T'
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("fneg_rt.man", text);
    assert_eq!(boot(&qemu, &elf, 3), b"T", "-1.5 要等于 0.0 - 1.5");
}

/// P0-21 回归：`Cap<T>` 不可复制（`let b = a` / 赋值 / 返回局部能力）。
#[test]
fn capability_copy_is_rejected() {
    let cases: &[(&str, &str)] = &[
        ("cap_copy_let.man", "fn f(c: Cap<u8>) {\n    let b = c\n}\n"),
        (
            "cap_copy_assign.man",
            "fn f(c: Cap<u8>) {\n    let mut d = c\n    d = c\n}\n",
        ),
        (
            "cap_copy_return.man",
            "fn f(c: Cap<u8>) Cap<u8> {\n    return c\n}\n",
        ),
    ];
    for (name, body) in cases {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name}: 复制能力必须被拒：{stderr}");
        assert!(
            stderr.contains("E-CAP-COPY"),
            "{name}: 应报 E-CAP-COPY：{stderr}"
        );
    }
}

/// 借用能力（`&cap`）仍然允许：那不是复制。
#[test]
fn capability_reference_is_allowed() {
    let src = source(
        "cap_ref.man",
        "fn g(c: &Cap<u8>) u8 {\n    return 0\n}\n\nfn f(c: Cap<u8>) {\n    let r = g(&c)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "`&cap` 借用不该被拒：{stderr}");
}

// ---------------------------------------------------------------- P0-15（批 ③）

/// P0-15 回归：`asm!` 必须写在 unsafe 上下文里（普通函数里裸写要报错）。
#[test]
fn asm_outside_unsafe_context_is_rejected() {
    let src = source(
        "asm_needs_unsafe.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    asm!(\"nop\")\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "普通函数里的 asm! 必须被拒：{stderr}");
    assert!(
        stderr.contains("E-UNSAFE-REQUIRED"),
        "应报 E-UNSAFE-REQUIRED：{stderr}"
    );
}

/// 四种 unsafe 上下文都要放行：`unsafe {}`、`unsafe fn`、`#[naked]`、`#[interrupt]`。
#[test]
fn asm_inside_unsafe_contexts_is_accepted() {
    let cases: &[(&str, &str)] = &[
        (
            "asm_unsafe_block.man",
            "fn f() {\n    unsafe {\n        asm!(\"nop\")\n    }\n}\n",
        ),
        (
            "asm_unsafe_fn.man",
            "unsafe fn f() {\n    asm!(\"nop\")\n}\n",
        ),
        (
            "asm_naked.man",
            "#[naked]\nfn f() {\n    asm!(\"ret\")\n}\n",
        ),
        (
            "asm_interrupt.man",
            "#[interrupt(32)]\nfn f() {\n    asm!(\"iretq\")\n}\n",
        ),
    ];
    for (name, body) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(ok, "{name}: 这个上下文里的 asm 应该放行：{stderr}");
    }
}

// ---------------------------------------------------------------- 批 ④：P0-17 / P0-16 / P0-12

/// P0-17（D38）：分号必须报错，不许 parser 静默吞掉。
#[test]
fn semicolon_is_rejected() {
    let src = source("semi.man", "fn f() {\n    let x = 1;\n}\n");
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "分号必须报错：{stderr}");
    assert!(
        stderr.contains("E-PARSE-SEMI"),
        "应报 E-PARSE-SEMI：{stderr}"
    );
}

/// P0-16（D24）：显式 `#[repr(C)]` 与默认布局一致，必须允许（struct 与 enum）。
#[test]
fn explicit_repr_c_is_accepted() {
    let src = source(
        "repr_c.man",
        "#[repr(C)]\nstruct S { x: i32, y: i64 }\n\n#[repr(C)]\nenum E { A, B }\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn f(s: S) i32 {\n    return s.x\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "显式 repr(C) 应该被接受：{stderr}");
}

/// 其余 repr 形式仍然报错（不许静默接受），且 `repr(C)` 不能乱写在函数上。
#[test]
fn other_repr_forms_and_wrong_targets_are_rejected() {
    // D57：`repr(packed)` 已实现（struct 上允许）
    let packed = source(
        "repr_packed.man",
        "#[repr(packed)]\nstruct S { x: i32, y: i64 }\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &packed);
    assert!(ok, "repr(packed) 现在应被接受：{stderr}");

    // 仍不支持的 repr 形式（Rust）必须报错，不许静默接受
    let rust_repr = source(
        "repr_rust.man",
        "#[repr(Rust)]\nstruct S { x: i32 }\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &rust_repr);
    assert!(!ok, "repr(Rust) 还没实现，必须报错：{stderr}");
    assert!(stderr.contains("E-ATTR-UNSUPPORTED"), "{stderr}");

    let on_fn = source(
        "repr_fn.man",
        "#[repr(C)]\nfn f() {\n}\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &on_fn);
    assert!(!ok, "`repr(C)` 不该能标在函数上：{stderr}");
    assert!(stderr.contains("E-ATTR-UNSUPPORTED"), "{stderr}");
}

/// P0-12：`inout`/`lateout`/`clobber` 以前被静默丢弃，现在必须显式报错。
#[test]
fn unsupported_asm_operands_are_rejected() {
    let cases: &[(&str, &str)] = &[
        (
            "asm_inout.man",
            "fn f() {\n    let mut x: i32 = 1\n    unsafe {\n        asm!(\"addl $$1, $0\", inout(reg) x)\n    }\n}\n",
        ),
        (
            "asm_lateout.man",
            "fn f() {\n    let mut x: i32 = 1\n    unsafe {\n        asm!(\"movl $$1, $0\", lateout(reg) x)\n    }\n}\n",
        ),
        (
            "asm_clobber.man",
            "fn f() {\n    unsafe {\n        asm!(\"nop\", clobber(\"rax\"))\n    }\n}\n",
        ),
    ];
    for (name, body) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name}: 不该静默丢弃：{stderr}");
        assert!(
            stderr.contains("E-UNSUPPORTED"),
            "{name}: 应报 E-UNSUPPORTED：{stderr}"
        );
    }
}

// ---------------------------------------------------------------- 批 ④：P0-14 / P0-11

/// P0-14：常量下标越界必须**编译期**报错（不留给运行期越界读写）。
#[test]
fn constant_index_out_of_bounds_is_rejected() {
    let src = source(
        "oob_const.man",
        "fn f() i32 {\n    let a: [i32; 3] = [1, 2, 3]\n    return a[5]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "常量越界必须报错：{stderr}");
    assert!(stderr.contains("E-INDEX-OOB"), "应报 E-INDEX-OOB：{stderr}");
}

/// P0-14：非恒定下标在**运行期**越界要 panic（不是越界读写）。
#[test]
fn runtime_index_out_of_bounds_panics() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }   // 'P'
    unsafe { asm!("outb %al, %dx") }
    loop { }
}

#[entry]
fn _start() {
    let a: [i32; 3] = [1, 2, 3]
    let i: usize = 5
    let v = a[i]              // 越界 → panic
    if v == 0 {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x54, %al") }   // 'T'：不该出现
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("oob_runtime.man", text);
    assert_eq!(boot(&qemu, &elf, 3), b"P", "越界下标必须 panic");
}

/// 第 161 轮（P0 修复回归）：数组**越界运行期检查**不能在
/// `return a[i]` / `a[i] = v` / `g(a[i])` 这些走"地点/操作数"的路径上被绕过。
/// 旧行为：只有 `let v = a[i]`（lower_expr）有检查；上面三类直接取地址，静默越界。
/// 这里先在 MIR 层锁"`lt` + `switch` + `panic()`"三件套，再由下面的 QEMU 测试运行级验证。
#[test]
fn array_bounds_check_is_not_bypassed_in_place_paths() {
    let cases: &[(&str, &str)] = &[
        (
            "return_index",
            "fn f(i: usize) i64 {\n    let a = [1i64, 2i64, 3i64, 4i64]\n    return a[i]\n}\n",
        ),
        (
            "assign_index",
            "fn f(i: usize) {\n    let mut a = [0i64, 0i64, 0i64, 0i64]\n    a[i] = 7i64\n}\n",
        ),
        (
            "call_arg_index",
            "fn g(x: i64) i64 {\n    return x\n}\nfn f(i: usize) i64 {\n    let a = [1i64, 2i64, 3i64, 4i64]\n    return g(a[i])\n}\n",
        ),
    ];
    for (name, body) in cases {
        let src = source(
            &format!("oob_place_{name}.man"),
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}fn main() i64 {{\n    return 0i64\n}}\n"
            ),
        );
        let (ok, mir) = compile_stdout(&["--emit-mir"], &src);
        assert!(ok, "{name}: --emit-mir 失败：{mir}");
        // 只看 `fn f` 的函数体，避免被 main/panic handler 干扰。
        let f_start = mir
            .find("fn f(")
            .unwrap_or_else(|| panic!("{name}: MIR 里没有 fn f：\n{mir}"));
        let f_end = mir[f_start..]
            .find("\n}")
            .map(|i| f_start + i)
            .unwrap_or(mir.len());
        let f_body = &mir[f_start..f_end];
        assert!(
            f_body.contains("lt(") && f_body.contains("switch") && f_body.contains("panic()"),
            "{name}: 数组越界检查缺失（旧 P0：地点/操作数路径绕过检查）\n{f_body}"
        );
    }
}

/// 第 161 轮（P0 修复运行级回归）：`return a[i]` / `a[i] = v` / `g(a[i])` 越界必须 panic。
/// 三个内核各打 'P' 后 halt；`build_elf` 走 `--freestanding`（x86_64 可启动镜像）。
#[test]
fn place_path_index_out_of_bounds_panics() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let header = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }   // 'P'
    unsafe { asm!("outb %al, %dx") }
    loop { }
}
"#;
    let cases: &[(&str, &str)] = &[
        (
            "oob_place_return",
            r#"
fn get(a: [i64; 4], i: usize) i64 {
    return a[i]
}
#[entry]
fn _start() {
    let i: usize = 5usize
    let v = get([1i64, 2i64, 3i64, 4i64], i)
    if v == 0 {
        loop { }
    }
    loop { }
}
"#,
        ),
        (
            "oob_place_assign",
            r#"
#[entry]
fn _start() {
    let mut a = [0i64, 0i64, 0i64, 0i64]
    let i: usize = 5usize
    a[i] = 1i64
    loop { }
}
"#,
        ),
        (
            "oob_place_call_arg",
            r#"
fn take(x: i64) {
    let _ = x
}
#[entry]
fn _start() {
    let a = [1i64, 2i64, 3i64, 4i64]
    let i: usize = 5usize
    take(a[i])
    loop { }
}
"#,
        ),
    ];
    for (name, body) in cases {
        let elf = build_elf(&format!("{name}.man"), &format!("{header}{body}"));
        assert_eq!(
            boot(&qemu, &elf, 3),
            b"P",
            "{name}: 越界下标必须 panic（旧 P0：该路径绕过检查）"
        );
    }
}

/// P0-11：`&&` 必须短路——左侧为假时**右侧不求值**。
#[test]
fn logical_and_short_circuits() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }
    unsafe { asm!("outb %al, %dx") }
    loop { }
}

fn boom() bool {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x42, %al") }   // 'B'
    unsafe { asm!("outb %al, %dx") }
    return true
}

#[entry]
fn _start() {
    let a = false && boom()   // 短路：不该打 B
    let b = true && boom()    // 不短路：打 B
    if b {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x59, %al") }   // 'Y'
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("and_short.man", text);
    assert_eq!(
        boot(&qemu, &elf, 3),
        b"BY",
        "只有第二个 `&&` 该求值右侧（第一个短路）"
    );
}

/// P0-11：`||` 同理——左侧为真时右侧不求值。
#[test]
fn logical_or_short_circuits() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = r#"
#[panic_handler]
fn on_panic() ! {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x50, %al") }
    unsafe { asm!("outb %al, %dx") }
    loop { }
}

fn boom() bool {
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x42, %al") }   // 'B'
    unsafe { asm!("outb %al, %dx") }
    return false
}

#[entry]
fn _start() {
    let a = true || boom()    // 短路：不该打 B
    let b = false || boom()   // 不短路：打 B
    if a {
        unsafe { asm!("movw $$0x3F8, %dx") }
        unsafe { asm!("movb $$0x59, %al") }   // 'Y'
        unsafe { asm!("outb %al, %dx") }
    }
    loop { }
}
"#;
    let elf = build_elf("or_short.man", text);
    assert_eq!(
        boot(&qemu, &elf, 3),
        b"BY",
        "只有第二个 `||` 该求值右侧（第一个短路）"
    );
}

#[test]
fn cross_targets_codegen_and_link_freestanding_elfs() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let Some(readobj) = find_tool("llvm-readobj") else {
        eprintln!("跳过：没有 llvm-readobj");
        return;
    };
    let src = source(
        "cross_min.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn add(a: i64, b: i64) i64 {\n    return a + b\n}\n\nfn main() i64 {\n    return add(1i64, 2i64)\n}\n",
    );

    for (triple, machine) in [
        ("aarch64-unknown-none", "EM_AARCH64"),
        ("riscv64-unknown-none-elf", "EM_RISCV"),
    ] {
        let tag = triple.split('-').next().unwrap();
        let ll = dir().join(format!("cross-{tag}.ll"));
        let obj = dir().join(format!("cross-{tag}.o"));
        let elf = dir().join(format!("cross-{tag}.elf"));

        let ir = Command::new(lanc())
            .args(["--target", triple, "--emit-ir"])
            .arg(&src)
            .output()
            .expect("跑 lanc --emit-ir");
        assert!(
            ir.status.success(),
            "{triple} --emit-ir 失败：{}",
            String::from_utf8_lossy(&ir.stderr)
        );
        std::fs::write(&ll, &ir.stdout).expect("写 IR");

        let obj_out = Command::new(&clang)
            .args(["-target", triple, "-c"])
            .arg(&ll)
            .arg("-o")
            .arg(&obj)
            .output()
            .expect("跑 clang -c");
        if !obj_out.status.success() {
            let err = String::from_utf8_lossy(&obj_out.stderr);
            eprintln!("跳过 {triple}：这份 LLVM 不支持该 target：{err}");
            let _ = std::fs::remove_file(&ll);
            continue;
        }
        let hdr = Command::new(&readobj)
            .arg("--file-headers")
            .arg(&obj)
            .output()
            .expect("跑 llvm-readobj");
        assert!(
            String::from_utf8_lossy(&hdr.stdout).contains(machine),
            "{triple} 的目标文件不是 {machine}：{}",
            String::from_utf8_lossy(&hdr.stdout)
        );

        // 不带 `#[entry]`（entry 桩目前是 x86 专用）：只验证 freestanding 链接与机器类型
        let link = Command::new(lanc())
            .args(["--target", triple, "--freestanding", "--kernel-only", "-o"])
            .arg(&elf)
            .arg(&src)
            .output()
            .expect("跑 lanc --freestanding");
        assert!(
            link.status.success(),
            "{triple} freestanding 链接失败：{}",
            String::from_utf8_lossy(&link.stderr)
        );
        let ehdr = Command::new(&readobj)
            .arg("--file-headers")
            .arg(&elf)
            .output()
            .expect("跑 llvm-readobj");
        assert!(
            String::from_utf8_lossy(&ehdr.stdout).contains(machine),
            "{triple} 的 ELF 不是 {machine}：{}",
            String::from_utf8_lossy(&ehdr.stdout)
        );

        let _ = std::fs::remove_file(&ll);
        let _ = std::fs::remove_file(&obj);
        let _ = std::fs::remove_file(&elf);
    }
}

#[test]
fn cross_entry_stub_compiles_and_links() {
    let Some(readobj) = find_tool("llvm-readobj") else {
        eprintln!("跳过：没有 llvm-readobj");
        return;
    };
    let src = source(
        "cross_entry.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\n#[entry]\nfn _start() ! {\n    loop { }\n}\n",
    );

    for (triple, machine) in [
        ("aarch64-unknown-none", "EM_AARCH64"),
        ("riscv64-unknown-none-elf", "EM_RISCV"),
    ] {
        let tag = triple.split('-').next().unwrap();
        let elf = dir().join(format!("cross-entry-{tag}.elf"));
        let link = Command::new(lanc())
            .args(["--target", triple, "--freestanding", "--kernel-only", "-o"])
            .arg(&elf)
            .arg(&src)
            .output()
            .expect("跑 lanc --freestanding");
        assert!(
            link.status.success(),
            "{triple} 的 #[entry] 桩链接失败：{}",
            String::from_utf8_lossy(&link.stderr)
        );
        let hdr = Command::new(&readobj)
            .arg("--file-headers")
            .arg(&elf)
            .output()
            .expect("跑 llvm-readobj");
        let text = String::from_utf8_lossy(&hdr.stdout);
        assert!(
            text.contains(machine),
            "{triple} 的 ELF 不是 {machine}：{text}"
        );
        // 链接脚本的契约：入口就是镜像基址（默认 0x100000）
        assert!(
            text.contains("Entry: 0x100000"),
            "{triple} 的入口不是基址：{text}"
        );
        let _ = std::fs::remove_file(&elf);
    }
}

/// aarch64/riscv64 的 **QEMU 实跑**：入口桩建栈/清 bss，然后写 PL011/NS16550 UART。///
/// 这一步比"编译过"强：它能抓住入口桩、链接地址、MMIO 写法的错。
/// 没有对应 QEMU 时跳过并说明，不冒充通过。
#[test]
fn cross_targets_boot_in_qemu() {
    let cases = [
        (
            "aarch64-unknown-none",
            "qemu-system-aarch64",
            "0x40000000",
            "0x09000000",
            0x41u32,
            'A',
            &["-machine", "virt", "-cpu", "cortex-a57"][..],
        ),
        (
            "riscv64-unknown-none-elf",
            "qemu-system-riscv64",
            "0x80000000",
            "0x10000000",
            0x52u32,
            'R',
            &["-machine", "virt", "-bios", "none"][..],
        ),
        (
            "riscv32-unknown-none-elf",
            "qemu-system-riscv32",
            "0x80000000",
            "0x10000000",
            0x53u32,
            'S',
            &["-machine", "virt", "-bios", "none"][..],
        ),
    ];

    for (triple, qemu_name, base, uart, value, want, machine_args) in cases {
        let Some(qemu) = qemu_named(qemu_name) else {
            eprintln!("跳过 {triple}：没有 {qemu_name}");
            continue;
        };
        let tag = triple.split('-').next().unwrap();
        let src = source(
            &format!("cross_boot_{tag}.man"),
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n\n#[entry]\nfn _start() ! {{\n    let addr: usize = {uart}\n    let p: *mut u32 = addr as *mut u32\n    unsafe {{ *p = {value} }}\n    loop {{ }}\n}}\n"
            ),
        );
        let elf = dir().join(format!("cross-boot-{tag}.elf"));
        let build = Command::new(lanc())
            .args([
                "--target",
                triple,
                "--freestanding",
                "--kernel-only",
                "--image-base",
                base,
                "-o",
            ])
            .arg(&elf)
            .arg(&src)
            .output()
            .expect("跑 lanc --freestanding");
        assert!(
            build.status.success(),
            "{triple} 交叉内核编译失败：{}",
            String::from_utf8_lossy(&build.stderr)
        );

        // 轮询串口文件：整套测试并行时 2 秒固定等待会偶发假失败（flake 不是回归）
        let serial = dir().join(format!("cross-serial-{tag}.txt"));
        let _ = std::fs::remove_file(&serial);
        let mut cmd = Command::new(&qemu);
        cmd.args(machine_args)
            .args(["-nographic", "-monitor", "none", "-serial"])
            .arg(format!("file:{}", serial.display()))
            .args(["-kernel"])
            .arg(&elf)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = cmd.spawn().expect("启动 QEMU");
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        let mut stdout = String::new();
        while std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(200));
            stdout =
                String::from_utf8_lossy(&std::fs::read(&serial).unwrap_or_default()).to_string();
            if stdout.contains(want) {
                break;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_file(&serial);
        assert!(
            stdout.contains(want),
            "{triple} 的 QEMU 没有输出 {want:?}：serial={stdout:?}"
        );
        let _ = std::fs::remove_file(&elf);
    }
}

/// Tier 2 编译级 smoke：thumbv8m 产 `EM_ARM` ELF，wasm32 产 WASM object。
/// 不做启动断言（没有 QEMU 机器），不能把"编译过"写成"平台可用"。
#[test]
fn tier2_thumbv8m_and_wasm32_codegen() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let Some(readobj) = find_tool("llvm-readobj") else {
        eprintln!("跳过：没有 llvm-readobj");
        return;
    };
    let src = source("tier2_min.man", "fn f() i32 {\n    return 1\n}\n");

    // thumbv8m：`--freestanding` 链接要丢掉 `.ARM.exidx` 孤儿段，否则
    // `ASSERT(ADDR(.text) == base)` 会失败。
    let thumb_elf = dir().join("tier2-thumb.elf");
    let thumb = Command::new(lanc())
        .args([
            "--target",
            "thumbv8m.main-none-eabi",
            "--freestanding",
            "--kernel-only",
            "-o",
        ])
        .arg(&thumb_elf)
        .arg(&src)
        .output()
        .expect("跑 thumbv8m freestanding");
    assert!(
        thumb.status.success(),
        "thumbv8m 链接失败：{}",
        String::from_utf8_lossy(&thumb.stderr)
    );
    let hdr = Command::new(&readobj)
        .arg("--file-headers")
        .arg(&thumb_elf)
        .output()
        .expect("跑 llvm-readobj");
    let text = String::from_utf8_lossy(&hdr.stdout);
    assert!(text.contains("EM_ARM"), "thumbv8m ELF 不是 ARM：{text}");
    let _ = std::fs::remove_file(&thumb_elf);

    // wasm32：clang 只能产 WASM object；`ld.lld` 不是 wasm 链接器，不做 ELF 链接。
    let ir = Command::new(lanc())
        .args(["--target", "wasm32-unknown-unknown", "--emit-ir"])
        .arg(&src)
        .output()
        .expect("跑 wasm32 --emit-ir");
    assert!(
        ir.status.success(),
        "wasm32 出 IR 失败：{}",
        String::from_utf8_lossy(&ir.stderr)
    );
    let ll = dir().join("tier2-wasm32.ll");
    std::fs::write(&ll, &ir.stdout).expect("写 wasm IR");
    let obj = dir().join("tier2-wasm32.o");
    let clang_out = Command::new(&clang)
        .args(["-target", "wasm32-unknown-unknown", "-c"])
        .arg(&ll)
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("跑 clang wasm32");
    assert!(
        clang_out.status.success(),
        "clang wasm32 失败：{}",
        String::from_utf8_lossy(&clang_out.stderr)
    );
    let wasm_hdr = Command::new(&readobj)
        .arg("--file-headers")
        .arg(&obj)
        .output()
        .expect("跑 llvm-readobj wasm");
    let wasm_text = String::from_utf8_lossy(&wasm_hdr.stdout);
    assert!(
        wasm_text.contains("Format: WASM"),
        "wasm32 产物不是 WASM：{wasm_text}"
    );
    let _ = std::fs::remove_file(&ll);
    let _ = std::fs::remove_file(&obj);
}

/// UEFI 是 COFF 目标：只验 IR→COFF object，不做 ELF 链接/启动。
#[test]
fn tier2_uefi_codegen() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let Some(readobj) = find_tool("llvm-readobj") else {
        eprintln!("跳过：没有 llvm-readobj");
        return;
    };
    let src = source("tier2_uefi.man", "fn f() i32 {\n    return 1\n}\n");
    let ir = Command::new(lanc())
        .args(["--target", "x86_64-unknown-uefi", "--emit-ir"])
        .arg(&src)
        .output()
        .expect("跑 uefi --emit-ir");
    assert!(
        ir.status.success(),
        "UEFI 出 IR 失败：{}",
        String::from_utf8_lossy(&ir.stderr)
    );
    let ll = dir().join("tier2-uefi.ll");
    std::fs::write(&ll, &ir.stdout).expect("写 UEFI IR");
    let obj = dir().join("tier2-uefi.obj");
    let out = Command::new(&clang)
        .args(["-target", "x86_64-unknown-uefi", "-c"])
        .arg(&ll)
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("跑 clang uefi");
    assert!(
        out.status.success(),
        "clang UEFI 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let hdr = Command::new(&readobj)
        .arg("--file-headers")
        .arg(&obj)
        .output()
        .expect("跑 llvm-readobj uefi");
    let text = String::from_utf8_lossy(&hdr.stdout);
    assert!(text.contains("COFF-x86-64"), "UEFI 不是 COFF：{text}");
    assert!(
        text.contains("IMAGE_FILE_MACHINE_AMD64"),
        "UEFI 机器类型不对：{text}"
    );
    let _ = std::fs::remove_file(&ll);
    let _ = std::fs::remove_file(&obj);
}

/// UEFI PE 链接：COFF object → PE32+ `.efi`（`Subsystem = EFI_APPLICATION`）。
/// 仍然**不启动**：没有 OVMF/loader 断言，不能把"能链接"写成"UEFI 可运行"。
#[test]
fn tier2_uefi_pe_link() {
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let Some(lld_link) = find_tool("lld-link") else {
        eprintln!("跳过：没有 lld-link");
        return;
    };
    let Some(readobj) = find_tool("llvm-readobj") else {
        eprintln!("跳过：没有 llvm-readobj");
        return;
    };
    // `main` 是 codegen 已有的宿主入口符号（不加 `l.` 前缀），适合做 PE entry。
    let src = source("tier2_uefi_link.man", "fn main() i64 {\n    return 0\n}\n");
    let ir = Command::new(lanc())
        .args(["--target", "x86_64-unknown-uefi", "--emit-ir"])
        .arg(&src)
        .output()
        .expect("跑 uefi --emit-ir");
    assert!(
        ir.status.success(),
        "UEFI 出 IR 失败：{}",
        String::from_utf8_lossy(&ir.stderr)
    );
    let ll = dir().join("tier2-uefi-link.ll");
    std::fs::write(&ll, &ir.stdout).expect("写 UEFI IR");
    let obj = dir().join("tier2-uefi-link.obj");
    let out = Command::new(&clang)
        .args(["-target", "x86_64-unknown-uefi", "-c"])
        .arg(&ll)
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("跑 clang uefi");
    assert!(
        out.status.success(),
        "clang UEFI 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let efi = dir().join("tier2-uefi.efi");
    let link = Command::new(&lld_link)
        .args(["/entry:main", "/subsystem:efi_application", "/nodefaultlib"])
        .arg(format!("/out:{}", efi.display()))
        .arg(&obj)
        .output()
        .expect("跑 lld-link");
    assert!(
        link.status.success(),
        "lld-link UEFI 失败：{}",
        String::from_utf8_lossy(&link.stderr)
    );
    let hdr = Command::new(&readobj)
        .arg("--file-headers")
        .arg(&efi)
        .output()
        .expect("跑 llvm-readobj efi");
    let text = String::from_utf8_lossy(&hdr.stdout);
    assert!(text.contains("Magic: 0x20B"), "不是 PE32+：{text}");
    assert!(
        text.contains("Subsystem: IMAGE_SUBSYSTEM_EFI_APPLICATION"),
        "子系统不是 EFI_APPLICATION：{text}"
    );
    let _ = std::fs::remove_file(&ll);
    let _ = std::fs::remove_file(&obj);
    let _ = std::fs::remove_file(&efi);
}

/// UEFI **真启动**：OVMF + vvfat，`EFI/BOOT/BOOTX64.EFI` 往 0xE9 写一个字节。
/// 这是目前唯一能证明"Man 产的 .efi 被固件加载并执行"的测试。
#[test]
fn tier2_uefi_boots_in_ovmf() {
    let Some(qemu) = qemu_named("qemu-system-x86_64") else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let Some(lld_link) = find_tool("lld-link") else {
        eprintln!("跳过：没有 lld-link");
        return;
    };
    // A-06（Linux full）：OVMF 固件路径按平台探测——Windows 用 QEMU 安装目录的 edk2-*.fd；
    // Linux 用发行版的 OVMF 包（优先 4M 变体，回退旧名）。找不到 → 预期跳过（不静默假通过）。
    let mut ovmf_candidates: Vec<(PathBuf, PathBuf)> = Vec::new();
    if cfg!(windows) {
        ovmf_candidates.push((
            PathBuf::from(r"C:\Program Files\qemu\share\edk2-x86_64-code.fd"),
            PathBuf::from(r"C:\Program Files\qemu\share\edk2-i386-vars.fd"),
        ));
    } else {
        for (code, vars) in [
            (
                "/usr/share/OVMF/OVMF_CODE_4M.fd",
                "/usr/share/OVMF/OVMF_VARS_4M.fd",
            ),
            (
                "/usr/share/OVMF/OVMF_CODE.fd",
                "/usr/share/OVMF/OVMF_VARS.fd",
            ),
            (
                "/usr/share/edk2/x64/OVMF_CODE.4m.fd",
                "/usr/share/edk2/x64/OVMF_VARS.4m.fd",
            ),
        ] {
            ovmf_candidates.push((PathBuf::from(code), PathBuf::from(vars)));
        }
    }
    let Some((ovmf, vars_src)) = ovmf_candidates
        .into_iter()
        .find(|(code, vars)| code.is_file() && vars.is_file())
    else {
        eprintln!("跳过：没有 OVMF 固件");
        return;
    };

    let root = dir().join("uefi-boot");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("EFI/BOOT")).expect("建 EFI 目录");
    let src = source(
        "uefi_boot.man",
        "fn main() i64 {\n    unsafe {\n        asm!(\"movw $$0xE9, %dx\")\n        asm!(\"movb $$0x55, %al\")\n        asm!(\"outb %al, %dx\")\n    }\n    return 0\n}\n",
    );
    let ir = Command::new(lanc())
        .args(["--target", "x86_64-unknown-uefi", "--emit-ir"])
        .arg(&src)
        .output()
        .expect("跑 uefi --emit-ir");
    assert!(
        ir.status.success(),
        "UEFI 出 IR 失败：{}",
        String::from_utf8_lossy(&ir.stderr)
    );
    let ll = root.join("boot.ll");
    std::fs::write(&ll, &ir.stdout).expect("写 UEFI IR");
    let obj = root.join("boot.obj");
    let out = Command::new(&clang)
        .args(["-target", "x86_64-unknown-uefi", "-c"])
        .arg(&ll)
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("跑 clang uefi");
    assert!(
        out.status.success(),
        "clang UEFI 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let efi = root.join("EFI/BOOT/BOOTX64.EFI");
    let link = Command::new(&lld_link)
        .args(["/entry:main", "/subsystem:efi_application", "/nodefaultlib"])
        .arg(format!("/out:{}", efi.display()))
        .arg(&obj)
        .output()
        .expect("跑 lld-link");
    assert!(
        link.status.success(),
        "lld-link UEFI 失败：{}",
        String::from_utf8_lossy(&link.stderr)
    );

    let vars = root.join("vars.fd");
    std::fs::copy(&vars_src, &vars).expect("复制 OVMF vars");
    let debug = root.join("debug.log");
    let mut cmd = Command::new(&qemu);
    cmd.args([
        "-machine",
        "q35",
        "-m",
        "256",
        "-drive",
        &format!("if=pflash,format=raw,readonly=on,file={}", ovmf.display()),
        "-drive",
    ])
    .arg(format!("if=pflash,format=raw,file={}", vars.display()))
    .arg("-drive")
    .arg(format!("format=raw,file=fat:rw:{}", root.display()))
    .args([
        "-net",
        "none",
        "-display",
        "none",
        "-serial",
        "none",
        "-monitor",
        "none",
        "-debugcon",
    ])
    .arg(format!("file:{}", debug.display()))
    .args(["-global", "isa-debugcon.iobase=0xE9", "-no-reboot"])
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    let mut child = cmd.spawn().expect("启动 OVMF");
    // 轮询等 0x55：并行跑全量测试时机器很忙，固定 8 秒会偶发假失败
    // （单跑 8 秒就能过、全量跑就红，是 flake 不是回归）。最多等 30 秒，看到就提前结束。
    let mut bytes: Vec<u8> = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(90);
    while std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(500));
        bytes = std::fs::read(&debug).unwrap_or_default();
        if bytes.contains(&0x55) {
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    assert!(
        bytes.contains(&0x55),
        "OVMF 启动后没有收到 0xE9 的 0x55（debug bytes={:02X?}）",
        bytes
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// P1-02：`struct Node { next: *mut Node }` 必须能声明；指针打破递归。
#[test]
fn self_referential_struct_via_pointer_is_accepted() {
    let src = source(
        "self_ref.man",
        "struct Node {\n    next: *mut Node,\n    value: i64,\n}\n\nfn f(p: *mut Node) *mut Node {\n    return p\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(ok, "自引用指针结构体应通过 --check：{err}");
    let (emit_ok, emit_err) = compile(&["--emit-ir"], &src);
    assert!(emit_ok, "自引用指针结构体应能出 IR：{emit_err}");
}

/// 按值递归（中间没有指针）必须报错，不能把布局静默算成 0。
#[test]
fn by_value_recursive_struct_is_rejected() {
    let src = source(
        "recursive_value.man",
        "struct A {\n    b: B,\n}\n\nstruct B {\n    a: A,\n}\n",
    );
    let (ok, err) = compile(&["--check"], &src);
    assert!(!ok, "按值递归必须被拒绝");
    assert!(err.contains("E-UNSUPPORTED"), "错误码不对：{err}");
    assert!(err.contains("递归类型"), "错误信息没点明递归：{err}");
}

/// L8 C3b1：`&[T]` 是切片的合法使用位置（参数/借用），裸 `[T]` 值类型仍拒绝。
#[test]
fn slice_ref_parameter_type_is_allowed() {
    let src = source(
        "slice_param.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(xs: &[i64]) i64 {\n    let _ = xs\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "`&[T]` 参数应能通过 --check：{stderr}");
}

#[test]
fn bare_slice_value_type_is_rejected() {
    let src = source(
        "slice_bare.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let x: [i64] = 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "裸 `[T]` 值类型必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");
}

/// 第 202 轮：`&[T; N] as &[T]` / `&mut [T; N] as &mut [T]` 显式切片强转端到端（`SliceFromArray`）；
/// 之前会落到通用 Ref→Ref bitcast，clang 报 `invalid cast from 'ptr' to '{ ptr, i64 }'`。
#[test]
fn explicit_array_ref_to_slice_cast_runs() {
    let home = target_home("slice-cast-run");
    let src = source(
        "slice_cast_run.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn sum(xs: &[i64]) i64 {\n    let mut s = 0i64\n    for x in xs {\n        s = s + x\n    }\n    return s\n}\nfn main() i64 {\n    let a: [i64; 3] = [10i64, 20i64, 30i64]\n    let xs: &[i64] = &a as &[i64]\n    let mut b: [i64; 2] = [1i64, 2i64]\n    let ys: &mut [i64] = &mut b as &mut [i64]\n    ys[0] = 5i64\n    if sum(xs) == 60i64 && ys[0] == 5i64 && ys[1] == 2i64 {\n        return 0\n    }\n    return 1\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(0),
        "`&a as &[i64]` 应得到 [10,20,30]（sum=60），`&mut b as &mut [i64]` 写穿 ys[0]=5；{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 202 轮负例：不支持的引用强转必须在语义层报 `E-CAST-INVALID`，
/// 不能放过到 codegen 才让 clang 报非法 IR。
#[test]
fn invalid_fat_ref_casts_are_rejected_before_codegen() {
    let src = source(
        "bad_fat_cast.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x = 1i64\n    let bad: &[i64] = &x as &[i64]\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`&i64 as &[i64]` 必须报错");
    assert!(
        stderr.contains("E-CAST-INVALID"),
        "错误码不对（应为 E-CAST-INVALID）：{stderr}"
    );
}

/// 第 207 轮：`&String`/`&mut String as &str` 显式 unsizing 强转——读 String 的 ptr/len 构造 `&str`
/// （`s.len` 与内容比较都正确）；`&String as &mut str`、`&i64 as &str` 等非法目标报 `E-CAST-INVALID`
/// （第 232 轮起 `&mut String as &mut str` 已支持，见 `mut_str_target_unsizing`）。
#[test]
fn string_ref_cast_to_str_reads_ptr_and_len() {
    let home = target_home("str-cast-run");
    let src = source(
        "str_cast_run.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn strlen(s: &str) i64 {\n    return s.len as i64\n}\nfn main() i64 {\n    let s = string_from(\"hello\")\n    let a: &str = &s as &str\n    let n = strlen(a)\n    let t = string_from(\"hello\")\n    let eq = string_eq_str(t, a)\n    let mut m = string_from(\"hi\")\n    let b: &str = &mut m as &str\n    let k = strlen(b)\n    let mut r = 99i64\n    if eq {\n        r = n + k\n    }\n    return r\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(7),
        "`&s as &str`（len=5、内容等于 \"hello\"）+ `&mut m as &str`（len=2）应返回 7：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);

    // 第 232 轮：`&mut String as &mut str` 已支持；不可变 `&String` 仍不能变出 `&mut str`。
    let bad_mut = source(
        "str_cast_bad_mut.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let s = string_from(\"x\")\n    let bad: &mut str = (&s) as &mut str\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_mut);
    assert!(!ok, "`&String as &mut str` 必须报错");
    assert!(
        stderr.contains("E-CAST-INVALID"),
        "错误码不对（应为 E-CAST-INVALID）：{stderr}"
    );

    let bad_src = source(
        "str_cast_bad_src.man",
        "fn main() i64 {\n    let x = 1i64\n    let bad: &str = &x as &str\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_src);
    assert!(!ok, "`&i64 as &str` 必须报错");
    assert!(
        stderr.contains("E-CAST-INVALID"),
        "错误码不对（应为 E-CAST-INVALID）：{stderr}"
    );
}

/// 第 232 轮：`&mut String as &mut str` 显式 unsizing（与 `&String as &str` 同路径；读 ptr/len 构造
/// `{ptr,len}`，不分配）；实参隐式 `&mut String`→`&mut str` 也可用；`&String` 不能变 `&mut str`；
/// `&mut str` 入参不接受 `&String`；返回指向局部的 `&mut str` 仍被 `E-BORROW-ESCAPE` 拒绝。
#[test]
fn mut_str_target_unsizing() {
    let home = target_home("mut-str");
    let src = source(
        "mut_str_run.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn slen(x: &mut str) i64 {\n    return x.len as i64\n}\nfn main() i64 {\n    let mut s = string_from(\"hello\")\n    let mut t = string_from(\"abcd\")\n    let mut a = 0i64\n    if true {\n        let r: &mut str = (&mut s) as &mut str\n        a = r.len as i64\n    }\n    let b = slen(&mut s)\n    let rm: &mut String = &mut t\n    let rr: &mut str = rm as &mut str\n    let c = rr.len as i64\n    print(\"@{a} @{b} @{c}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(0),
        "`&mut String as &mut str` / `slen(&mut s)` / `&mut String` 变量强转都应工作：{out}{err}"
    );
    assert_eq!(
        out.trim(),
        "5 5 4",
        "`&mut str` 的 len 应为 5/5/4：{out}{err}"
    );

    let bad_src = source(
        "mut_str_bad_src.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let s = string_from(\"hi\")\n    let bad: &mut str = (&s) as &mut str\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_src);
    assert!(!ok, "`&String as &mut str` 必须报错");
    assert!(
        stderr.contains("E-CAST-INVALID") && stderr.contains("&mut str"),
        "错误码/说明不对：{stderr}"
    );

    let bad_arg = source(
        "mut_str_bad_arg.man",
        "fn take(x: &mut str) i64 {\n    return x.len as i64\n}\nfn main() i64 {\n    let s = string_from(\"hi\")\n    let n = take(&s)\n    return n\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_arg);
    assert!(!ok, "`&mut str` 形参不接受 `&String`");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("&mut str"),
        "错误码/说明不对：{stderr}"
    );

    let bad_ret = source(
        "mut_str_bad_ret.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn leak() &mut str {\n    let mut s = string_from(\"x\")\n    return (&mut s) as &mut str\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_ret);
    assert!(!ok, "返回指向局部的 `&mut str` 必须被拒");
    assert!(
        stderr.contains("E-BORROW-ESCAPE"),
        "错误码不对（应为 E-BORROW-ESCAPE）：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 210 轮：函数/关联函数/方法实参隐式 `&String`/`&mut String` → `&str` 强转（与 `&[T;N]`→`&[T]` 同类；
/// 显式 `as` 之外传参也能直接给 `&s`/`&mut s`）；`&i64` 传 `&str` 仍报 `E-TYPE-MISMATCH`。
#[test]
fn string_ref_argument_coercion_runs() {
    let home = target_home("str-arg-coerce");
    let src = source(
        "str_arg_coerce.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct S {\n    d: i64,\n}\nimpl S {\n    fn one(x: &str) i64 {\n        return x.len as i64\n    }\n    fn measure(&self, x: &str) i64 {\n        return x.len as i64 + self.d\n    }\n}\nfn strlen(s: &str) i64 {\n    return s.len as i64\n}\nfn main() i64 {\n    let s = string_from(\"hello\")\n    let n = strlen(&s)\n    let mut m = string_from(\"hi\")\n    let k = strlen(&mut m)\n    let o = S(1i64)\n    let a = S::one(&s)\n    let b = o.measure(&s)\n    return n + k + a + (b - 1i64)\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(17),
        "`strlen(&s)`=5 + `strlen(&mut m)`=2 + `S::one(&s)`=5 + `o.measure(&s)`-1=5 → 17：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);

    let bad = source(
        "str_arg_bad.man",
        "fn strlen(s: &str) i64 {\n    return s.len as i64\n}\nfn main() i64 {\n    let x = 1i64\n    return strlen(&x)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad);
    assert!(!ok, "`&i64` 传给 `&str` 形参必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH"),
        "错误码不对（应为 E-TYPE-MISMATCH）：{stderr}"
    );
}

/// 第 212 轮：构造器字段隐式 `&String`/`&mut String` → `&str`（结构体构造 `Holder(&s)`、枚举变体
/// `E::Name(&s)`、prelude `Result::Ok(&s)`）；与函数实参（第 210 轮）一致。
#[test]
fn constructor_fields_coerce_string_refs() {
    let home = target_home("ctor-str-coerce");
    let src = source(
        "ctor_str_coerce.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Holder {\n    name: &str,\n}\nenum E {\n    Name(&str),\n    None,\n}\nfn len_of(e: E) i64 {\n    return match e {\n        E::Name(n) => n.len as i64,\n        E::None => 100i64,\n    }\n}\nfn ok_len(r: Result<&str, i64>) i64 {\n    return match r {\n        Result::Ok(t) => t.len as i64,\n        Result::Err(e) => e,\n    }\n}\nfn main() i64 {\n    let s = string_from(\"hello\")\n    let h = Holder(&s)\n    let e = E::Name(&s)\n    let mut r = h.name.len as i64\n    r = r + len_of(e)\n    let mut m = string_from(\"hi\")\n    let h2 = Holder(&mut m)\n    let ok: Result<&str, i64> = Result::Ok(&s)\n    r = r + ok_len(ok)\n    return r + h2.name.len as i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(17),
        "Holder(&s)=5 + E::Name(&s)=5 + Result::Ok(&s)=5 + Holder(&mut m)=2 → 17：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 213 轮：内建 `&str` 参数隐式 `&String`/`&mut String` → `&str`（`string_from(&s)`、
/// `string_push_str(m, &s)`、`string_eq_str(t, &s)`、`str_eq(&s, &t)`）。
#[test]
fn builtin_str_args_coerce_string_refs() {
    let home = target_home("builtin-str-coerce");
    let src = source(
        "builtin_str_coerce.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut s = string_from(\"hello\")\n    let t = string_from(&s)\n    let mut m = string_from(\"\")\n    string_push_str(m, &mut s)\n    if string_eq_str(t, &s) && str_eq(&s, &s) && string_eq_str(m, &t) {\n        return 7\n    }\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(7),
        "`string_from(&s)`/`string_push_str(m, &mut s)`/`string_eq_str(t, &s)`/`str_eq(&s, &s)` 应通过并返回 7：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 214 轮：数组字面量按期望类型 `[T; N]` 定元素类型并做 `&String`/`&mut String`→`&str`
/// 隐式强转（`[&s, &t]` → `[&str; 2]`）；长度不符仍报错。
#[test]
fn array_literal_expected_type_coerces_string_refs() {
    let home = target_home("array-str-coerce");
    let src = source(
        "array_str_coerce.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn total(xs: [&str; 2]) i64 {\n    return (xs[0].len as i64) + (xs[1].len as i64)\n}\nfn main() i64 {\n    let s = string_from(\"hello\")\n    let t = string_from(\"hi\")\n    let a: [&str; 2] = [&s, &t]\n    let mut u = string_from(\"hey\")\n    let b: [&str; 2] = [&mut u, &s]\n    return total(a) + (b[0].len as i64)\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(10),
        "[&s, &t] → [&str; 2]：total=5+2=7；b[0].len=3 → 10：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);

    let bad = source(
        "array_str_len_bad.man",
        "fn main() i64 {\n    let s = string_from(\"a\")\n    let a: [&str; 2] = [&s, &s, &s]\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad);
    assert!(!ok, "长度 3 的数组字面量赋给 `[&str; 2]` 必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH"),
        "错误码不对（应为 E-TYPE-MISMATCH）：{stderr}"
    );
}

/// 第 215 轮：`Vec<&str>` 的 `vec_push(v, &s)`/`vec_set(v, i, &mut s)` 元素隐式 `&String`→`&str`。
#[test]
fn vec_element_args_coerce_string_refs() {
    let home = target_home("vec-str-coerce");
    let src = source(
        "vec_str_coerce.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let s = string_from(\"hello\")\n    let t = string_from(\"hi\")\n    let mut v: Vec<&str> = vec_new()\n    vec_push(v, &s)\n    vec_push(v, &t)\n    let n = vec_len(v)\n    let mut u = string_from(\"hey\")\n    vec_set(v, 0usize, &mut u)\n    let mut total = 0i64\n    for x in v {\n        total = total + (x.len as i64)\n    }\n    return (n as i64) * 10i64 + total\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(25),
        "n=2 → 20；set 后元素为 hey(3)+hi(2)=5 → 25：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);

    let bad = source(
        "vec_str_bad.man",
        "fn main() i64 {\n    let x = 1i64\n    let mut v: Vec<&str> = vec_new()\n    vec_push(v, &x)\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad);
    assert!(!ok, "`&i64` push 进 `Vec<&str>` 必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH"),
        "错误码不对（应为 E-TYPE-MISMATCH）：{stderr}"
    );
}

/// 第 208 轮：`==`/`!=` 只允许标量/裸指针/引用/函数指针（2027-01-01 GL-11a 起另允许无载荷/标量载荷枚举）；
/// 结构体/字符串/数组等聚合仍在语义层报 `E-TYPE-MISMATCH`（此前 `Point == Point` 通过 `--check` 后 clang 报
/// `icmp requires integer operands`）；枚举相等正/负例见 `tests/enum_eq.rs`。
#[test]
fn equality_rejects_aggregates_and_strings_before_codegen() {
    let cases = [
        (
            "struct",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let p = Point(1i64, 2i64)\n    let q = Point(1i64, 2i64)\n    let r = p == q\n    return 0\n}\n",
        ),
        (
            "string",
            "fn main() i64 {\n    let s = string_from(\"a\")\n    let t = string_from(\"a\")\n    let r = s == t\n    return 0\n}\n",
        ),
        (
            "array",
            "fn main() i64 {\n    let a: [i64; 2] = [1i64, 2i64]\n    let b: [i64; 2] = [1i64, 2i64]\n    let r = a == b\n    return 0\n}\n",
        ),
    ];
    for (tag, text) in cases {
        let src = source(&format!("eq_bad_{tag}.man"), text);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "`{tag}` 的 `==` 必须在语义层被拒：{stderr}");
        assert!(
            stderr.contains("E-TYPE-MISMATCH"),
            "`{tag}` 错误码不对（应为 E-TYPE-MISMATCH）：{stderr}"
        );
        assert!(
            stderr.contains("==") && stderr.contains("不支持"),
            "`{tag}` 诊断应说明 == 不支持该类型：{stderr}"
        );
    }

    // 反例：裸指针与引用相等仍可用（icmp ptr），且运行返回 0。
    let home = target_home("eq-ptr-ok");
    let ok_src = source(
        "eq_ptr_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x = 1i64\n    let p = (&x) as *const i64\n    let q = p\n    let a = &x\n    let b = &x\n    if p == q && a == b {\n        return 0\n    }\n    return 9\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok_src.to_str().expect("utf8 path")]);
    assert_eq!(code, Some(0), "裸指针/引用相等应可用并返回 0：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// L8 C3b2 目标（尚未实现）：`&[T; N]` 实参强转成 `&[T]` 形参，端到端能跑。
///
/// 期望演进：HIR `SliceFromArray` + checker 逐参数强转 + MIR `Aggregate{ptr,len}`。
/// 现在 `#[ignore]`：**不是通过**，是"锁定期望行为"，实现后去掉 ignore。
#[test]
fn slice_argument_coercion_e2e() {
    let src = source(
        "slice_e2e.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn peek(xs: &[i64]) i64 {\n    return xs.len as i64\n}\nfn main() i64 {\n    let a: [i64; 3] = [1i64, 2i64, 3i64]\n    return peek(&a)\n}\n",
    );
    let (ok, stderr) = compile(&["--emit-mir"], &src);
    assert!(ok, "切片实参强转（MIR）应能编译：{stderr}");
    let (ok, stderr) = compile(&["--emit-ir"], &src);
    assert!(ok, "切片实参强转（IR/codegen）应能编译：{stderr}");
}

/// L8 C3b 运行时验证：切片参数 + `xs.len` 真的在跑起来后返回 3。
#[test]
fn slice_len_runs_and_returns_three() {
    let home = target_home("slice-len-run");
    let src = source(
        "slice_len_run.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn len_of(xs: &[i64]) i64 {\n    return xs.len as i64\n}\nfn main() i64 {\n    let a: [i64; 3] = [1i64, 2i64, 3i64]\n    if len_of(&a) == 3i64 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(code, Some(0), "切片 len 应等于 3（退出码 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// L8 C3c：切片索引 + 运行期边界检查（`xs[0] + xs[1] == 3`）。
#[test]
fn slice_index_runs() {
    let home = target_home("slice-idx-run");
    let src = source(
        "slice_idx_run.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn sum2(xs: &[i64]) i64 {\n    return xs[0] + xs[1]\n}\nfn main() i64 {\n    let a: [i64; 3] = [1i64, 2i64, 3i64]\n    if sum2(&a) == 3i64 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(0),
        "xs[0]+xs[1] 应等于 3（退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8 C3c 失败语义：切片越界必须 trap（panic 块死循环），**不能**读到越界值后正常退出。
/// panic_handler 是 `loop {}`，所以断言"进程 2 秒内没退出"即等于"走的是 trap 路径"。
#[test]
fn slice_out_of_bounds_traps_instead_of_wrong_value() {
    let home = target_home("slice-oob");
    let src = source(
        "slice_oob.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn at(xs: &[i64], i: usize) i64 {\n    return xs[i]\n}\nfn main() i64 {\n    let a: [i64; 3] = [1i64, 2i64, 3i64]\n    return at(&a, 5usize)\n}\n",
    );
    let mut child = spawn_run(lanc(), &src, &home);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut exited = None;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("try_wait") {
            exited = Some(status);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if exited.is_some() {
        panic!("越界应 trap（panic 块死循环）；进程却退出了：{exited:?}");
    }
    kill_process_tree(&mut child);
    let _ = std::fs::remove_dir_all(&home);
}

/// L8：`&mut [T]` 写元素，且**写穿到原数组**（`a[0] == 42`）。
#[test]
fn mutable_slice_write_runs_and_writes_through() {
    let home = target_home("slice-mut-run");
    let src = source(
        "slice_mut_run.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn set0(xs: &mut [i64]) i64 {\n    xs[0] = 42i64\n    return xs[0]\n}\nfn main() i64 {\n    let mut a: [i64; 3] = [1i64, 2i64, 3i64]\n    let got = set0(&mut a)\n    if got == 42i64 && a[0] == 42i64 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8 path")]);
    assert_eq!(
        code,
        Some(0),
        "可变切片写入应穿透到原数组（退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8 切片差分：Man 与 C 的等价"切片求和"，同输入同退出码。
#[test]
fn slice_sum_matches_c() {
    let home = target_home("slice-diff");
    let man = source(
        "slice_diff.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn sum(xs: &[i64]) i64 {\n    let mut i: usize = 0usize\n    let mut acc: i64 = 0i64\n    while i < xs.len {\n        acc = acc + xs[i]\n        i = i + 1usize\n    }\n    return acc\n}\nfn main() i64 {\n    let a: [i64; 4] = [1i64, 2i64, 3i64, 4i64]\n    return sum(&a)\n}\n",
    );
    let (man_code, out, err) = run_in(&home, &["--run", man.to_str().expect("utf8")]);
    assert_eq!(man_code, Some(10), "Man 端应返回 10（1+2+3+4）：{out}{err}");

    // 等价的 C 程序
    let cdir = std::env::temp_dir().join(format!("lanc-slice-diff-c-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cdir);
    std::fs::create_dir_all(&cdir).expect("mkdir c");
    let csrc = cdir.join("diff.c");
    std::fs::write(
        &csrc,
        "#include <stddef.h>\nlong long sum(const long long *xs, size_t n) {\n    long long acc = 0;\n    for (size_t i = 0; i < n; i++) acc += xs[i];\n    return acc;\n}\nint main(void) {\n    long long a[4] = {1, 2, 3, 4};\n    return (int)sum(a, 4);\n}\n",
    )
    .expect("write c");
    let cexe = cdir.join("diff.exe");
    let cc = Command::new("clang")
        .arg("-O2")
        .arg(&csrc)
        .arg("-o")
        .arg(&cexe)
        .output()
        .expect("跑 clang");
    assert!(
        cc.status.success(),
        "C 版编译失败：{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let status = Command::new(&cexe).status().expect("跑 C 程序");
    assert_eq!(status.code(), Some(10), "C 端也应返回 10（差分基线）");
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&cdir);
}

/// L8b：原子整数的内建类型名已能被解析（`&AtomicU64` 参数可过 --check）。
/// 原子**操作**（load/store/fetch_add/cmpxchg）尚未实现，见清单 §6.17 下一步。
#[test]
fn atomic_type_name_is_recognized() {
    let src = source(
        "atomic_name.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn peek(a: &AtomicU64) i64 {\n    let _ = a\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "`&AtomicU64` 参数应能通过 --check：{stderr}");
}

/// L8b：`static mut A: AtomicU64 = 0` 能过语义层，并在 IR 里是 i64 的零初始化全局
/// （原子操作的指令发射在下一步；这条锁住"原子类型的静态存储"这一层）。
#[test]
fn atomic_static_global_is_zero_initialized() {
    let src = source(
        "atomic_static.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut A: AtomicU64 = 0\n\nfn f() i64 {\n    return 0\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("@A = internal global i64"),
        "AtomicU64 全局应是 i64 零初始化：\n{ir}"
    );
}

/// L8b-3：原子操作内建函数尚未实现时，必须给**明确诊断**（不是"找不到函数"）。
#[test]
fn atomic_intrinsic_reports_unimplemented_instead_of_undefined() {
    let src = source(
        "atomic_call.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut A: AtomicU64 = 0\n\nfn f() u64 {\n    unsafe {\n        return atomic_fetch_sub_u64(A, 1u64, 4u32)\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "原子操作还没实现，必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("原子操作"),
        "要说明是尚未实现，而不是找不到函数：{stderr}"
    );
    assert!(
        !stderr.contains("找不到函数"),
        "不应退化成 undefined-name 诊断：{stderr}"
    );
}

/// L8b-3：原子 store/load 端到端（static mut AtomicU64，SeqCst）。
#[test]
fn atomic_store_load_runs() {
    let home = target_home("atomic-rt");
    let src = source(
        "atomic_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut A: AtomicU64 = 0\n\nfn main() i64 {\n    unsafe {\n        atomic_store_u64(A, 7u64, 4u32)\n        let v = atomic_load_u64(A, 4u32)\n        if v == 7u64 {\n            return 0i64\n        }\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "store 7 后 load 应为 7（退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8b-3 负例：load 不接受 release（2）语义；内存序必须是编译期常量。
#[test]
fn atomic_memory_order_rules_are_enforced() {
    let bad_order = source(
        "atomic_bad_order.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut A: AtomicU64 = 0\n\nfn f() u64 {\n    unsafe {\n        return atomic_load_u64(A, 2u32)\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_order);
    assert!(!ok, "load 用 release 语义必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");

    let non_const = source(
        "atomic_nonconst_order.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut A: AtomicU64 = 0\n\nfn f(o: u32) u64 {\n    unsafe {\n        return atomic_load_u64(A, o)\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &non_const);
    assert!(!ok, "非编译期常量的内存序必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");
}

/// L8b-3：fetch_add / xchg / cmpxchg 端到端（都返回旧值；cmpxchg 成功=旧值==expected）。
#[test]
fn atomic_rmw_and_cmpxchg_run() {
    let home = target_home("atomic-rmw");
    let src = source(
        "atomic_rmw.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut A: AtomicU64 = 0\n\nfn main() i64 {\n    unsafe {\n        let old1 = atomic_fetch_add_u64(A, 5u64, 4u32)\n        let old2 = atomic_xchg_u64(A, 9u64, 4u32)\n        let old3 = atomic_cmpxchg_u64(A, 9u64, 11u64, 4u32)\n        let old4 = atomic_cmpxchg_u64(A, 9u64, 99u64, 4u32)\n        let v = atomic_load_u64(A, 4u32)\n        if old1 == 0u64 && old2 == 5u64 && old3 == 9u64 && old4 == 11u64 && v == 11u64 {\n            return 0i64\n        }\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "fetch_add/xchg/cmpxchg 语义不对（退出码 0 期望）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8b-3 负例：cmpxchg 参数不足要报错（不静默）。
#[test]
fn atomic_cmpxchg_arity_is_checked() {
    let src = source(
        "atomic_cmpxchg_arity.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut A: AtomicU64 = 0\n\nfn f() u64 {\n    unsafe {\n        return atomic_cmpxchg_u64(A, 1u64, 4u32)\n    }\n}\n",
    );
    let (ok, _stderr) = compile(&["--check"], &src);
    assert!(!ok, "cmpxchg 少参数必须报错");
}

/// L8b-3：u32 原子操作（AtomicU32，全部内建都要按位宽工作）。
#[test]
fn atomic_u32_ops_run() {
    let home = target_home("atomic-u32");
    let src = source(
        "atomic_u32.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut B: AtomicU32 = 0\n\nfn main() i64 {\n    unsafe {\n        let old1 = atomic_fetch_add_u32(B, 5u32, 4u32)\n        let old2 = atomic_xchg_u32(B, 9u32, 4u32)\n        let old3 = atomic_cmpxchg_u32(B, 9u32, 11u32, 4u32)\n        let v = atomic_load_u32(B, 4u32)\n        atomic_store_u32(B, 0u32, 4u32)\n        let z = atomic_load_u32(B, 4u32)\n        if old1 == 0u32 && old2 == 5u32 && old3 == 9u32 && v == 11u32 && z == 0u32 {\n            return 0i64\n        }\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "u32 原子 ops 语义不对（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8b-4：`alloc`/`free` 端到端（host = CRT malloc/free）：写指针再读回。
#[test]
fn alloc_free_roundtrip_runs() {
    let home = target_home("alloc-rt");
    let src = source(
        "alloc_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let p = alloc(64usize, 8usize)\n    if p as usize == 0usize {\n        return 2i64\n    }\n    let q = (p as usize + 8usize) as *mut u64\n    unsafe {\n        *q = 42u64\n        let v = *q\n        free(p)\n        if v == 42u64 {\n            return 0i64\n        }\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "alloc/free 往返失败（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8b-4 负例：对齐必须是编译期常量、2 的幂、<=16。
#[test]
fn alloc_align_rules_are_enforced() {
    let not_pow2 = source(
        "alloc_bad_align.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() *mut u8 {\n    return alloc(8usize, 3usize)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &not_pow2);
    assert!(!ok, "对齐 3 不是 2 的幂，必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");

    let too_big = source(
        "alloc_align_big.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() *mut u8 {\n    return alloc(8usize, 32usize)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &too_big);
    assert!(!ok, "对齐 32 超过 v1 上限（16），必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");
}

/// L8b-4：`#[no_alloc]` —— 直接或间接用分配器都要拒绝；不用则放行。
#[test]
fn no_alloc_attribute_is_enforced() {
    let direct = source(
        "noalloc_direct.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n#[no_alloc]\nfn f() i64 {\n    let p = alloc(8usize, 8usize)\n    free(p)\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &direct);
    assert!(!ok, "`#[no_alloc]` 里直接 alloc 必须报错");
    assert!(
        stderr.contains("no_alloc"),
        "错误信息应提到 no_alloc：{stderr}"
    );

    let indirect = source(
        "noalloc_indirect_f.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn helper() i64 {\n    let p = alloc(8usize, 8usize)\n    free(p)\n    return 0i64\n}\n#[no_alloc]\nfn f() i64 {\n    return helper()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &indirect);
    assert!(!ok, "`#[no_alloc]` 里间接 alloc 必须报错");
    assert!(
        stderr.contains("no_alloc"),
        "错误信息应提到 no_alloc：{stderr}"
    );

    let good = source(
        "noalloc_good.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n#[no_alloc]\nfn pure_fn() i64 {\n    return 7i64\n}\nfn main() i64 {\n    return pure_fn()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &good);
    assert!(ok, "不用分配器的 `#[no_alloc]` 应通过：{stderr}");
}

/// L8b-5：`str` 字面量（只读全局字节）+ `&str` 参数 + `.len`。
#[test]
fn str_literal_len_and_param_run() {
    let home = target_home("str-rt");
    let src = source(
        "str_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn len_of(s: &str) usize {\n    return s.len\n}\n\nfn main() i64 {\n    let s = \"hello\"\n    if s.len == 5usize && len_of(s) == 5usize && len_of(\"hi\") == 2usize {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "str 字面量/len/&str 参数失败（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8b-6：`String` 端到端（string_new / string_from / string_len / string_free）。
#[test]
fn string_ops_run() {
    let home = target_home("string-rt");
    let src = source(
        "string_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let s = string_new()\n    let t = string_from(\"hello\")\n    let n = string_len(t)\n    let m = string_len(s)\n    unsafe { string_free(t) }\n    unsafe { string_free(s) }\n    if n == 5usize && m == 0usize {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "String 端到端失败（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8c G1：泛型语法先认，但语义显式报"未实现"（不静默接受 = 不埋 P0）。
#[test]
fn generic_types_are_rejected_explicitly_until_implemented() {
    // 注：`Result<T,E>`/`Option<T>`/`Vec<T>`/`Box<T>`/`HashMap<K,V>` 已实例化（HashMap R36 第一刀），
    // 不再属"未实现"；这里锁**仍然未实现的泛型名**（`Rc`）和**用户自定义泛型**。
    let unsupported = source(
        "generic_rc.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(r: Rc<u32>) i64 {\n    let _ = r\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &unsupported);
    assert!(!ok, "`Rc<u32>` 尚未实现，必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");
    assert!(stderr.contains("泛型"), "要明确说是泛型未实现：{stderr}");

    // GL-04b S2（2026-01-01）：泛型 struct 已实现 → 未实例化的泛型 struct 声明合法（模板不生成代码）。
    // `Rc<u32>` 仍按上面断言报 E-UNSUPPORTED；泛型 enum/impl/trait/约束在后续切片。
    let user_generic = source(
        "generic_user.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Foo<T> {\n    x: T,\n}\nfn f() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &user_generic);
    assert!(
        ok,
        "GL-04b S2：用户泛型 struct 声明应被接受（未实例化合法）：{stderr}"
    );
}

/// L8c G2：prelude 泛型类型（Result/Option）按实参实例化；类型同一性 + 负例。
#[test]
fn prelude_generics_instantiate_types() {
    // 正例：Result<i64,i64> 作参数/返回类型（两处实例，名字一致 = 同一实例）
    let ok_src = source(
        "g2_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn take(r: Result<i64, i64>) i64 {\n    let _ = r\n    return 0i64\n}\nfn take2(r: Result<i64, i64>) i64 {\n    let _ = r\n    return 1i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "Result<i64,i64> 注解应通过：{stderr}");
    let out = Command::new(lanc())
        .args(["--emit-mir", ok_src.to_str().expect("utf8")])
        .output()
        .expect("跑 lanc --emit-mir");
    let mir = String::from_utf8_lossy(&out.stdout);
    assert!(
        mir.matches("Result<i64, i64>").count() >= 2,
        "两处注解应指向同一实例类型名：\n{mir}"
    );

    // 负例：实参个数不对
    let arity = source(
        "g2_arity.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(r: Result<i64>) i64 {\n    let _ = r\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &arity);
    assert!(!ok, "`Result<i64>` 少实参必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");

    // 负例：裸 Result（必须写实参）
    let bare = source(
        "g2_bare.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(r: Result) i64 {\n    let _ = r\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bare);
    assert!(!ok, "裸 `Result` 必须报错");
    assert!(stderr.contains("内建泛型类型"), "要提示写实参：{stderr}");
}

/// L8c G3：`Result`/`Option` 的构造 + match 解构端到端。
#[test]
fn prelude_variants_construct_and_match_runs() {
    let home = target_home("g3-result");
    let src = source(
        "g3_result.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn make(ok: bool) Result<i64, i64> {\n    if ok {\n        return Result::Ok(7i64)\n    }\n    return Result::Err(9i64)\n}\n\nfn get(r: Result<i64, i64>) i64 {\n    return match r {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n}\n\nfn opt(o: bool) Option<i64> {\n    if o {\n        return Option::Some(5i64)\n    }\n    return Option::None\n}\n\nfn get_opt(x: Option<i64>) i64 {\n    return match x {\n        Option::Some(v) => v,\n        Option::None => 0i64,\n    }\n}\n\nfn main() i64 {\n    let a = get(make(true))\n    let b = get(make(false))\n    let c = get_opt(opt(true)) + get_opt(opt(false))\n    if a + b == 16i64 && c == 5i64 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Result/Option 构造+match 语义不对（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8c G3 负例：没有类型上下文时构造 `Result` 必须报推断错误（不猜 E 类型）。
#[test]
fn prelude_variant_without_context_is_rejected() {
    let src = source(
        "g3_noctx.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x = Result::Ok(7i64)\n    let _ = x\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "无上下文的 `Result::Ok` 必须报错");
    assert!(stderr.contains("E-INFER-AMBIGUOUS"), "错误码不对：{stderr}");
}

/// 回归：畸形 match 分支（缺少 `=>`）不能死循环/OOM，必须快速报语法错。
/// 注：2027-01-02 GL-04f 起 `pat => { ... }` 块体分支已合法（见 `match_block_arm.rs`）。
#[test]
fn malformed_match_arm_does_not_hang() {
    let src = source(
        "bad_match.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(x: i64) i64 {\n    return match x {\n        Result::Ok(v)\n        {\n            return v\n        },\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "缺少 `=>` 的 match 分支应报语法错");
    assert!(stderr.contains("E-PARSE"), "应是语法诊断：{stderr}");
}

/// L8c G3：`?` 运算符端到端（错误提前返回）。
#[test]
fn question_mark_propagates_errors() {
    let home = target_home("g3-try");
    let src = source(
        "g3_try.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn step(x: i64) Result<i64, i64> {\n    if x > 0i64 {\n        return Result::Ok(x * 2i64)\n    }\n    return Result::Err(99i64)\n}\n\nfn add(x: i64) Result<i64, i64> {\n    let a = step(x)?\n    let b = step(a)?\n    return Result::Ok(a + b)\n}\n\nfn main() i64 {\n    let ok = match add(1i64) {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n    let bad = match add(-1i64) {\n        Result::Ok(v) => v,\n        Result::Err(e) => e,\n    }\n    if ok == 6i64 && bad == 99i64 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "`?` 传播语义不对（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8c G3 负例：`?` 只能在返回 Result 的函数里、且错误类型必须一致。
#[test]
fn question_mark_rules_are_enforced() {
    let not_result = source(
        "g3_try_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn step(x: i64) Result<i64, i64> {\n    return Result::Ok(x)\n}\nfn f() i64 {\n    let a = step(1i64)?\n    return a\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &not_result);
    assert!(!ok, "非 Result 函数里用 `?` 必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");

    let bad_err_ty = source(
        "g3_try_err.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn step(x: i64) Result<i64, i64> {\n    return Result::Ok(x)\n}\nfn f() Result<i64, bool> {\n    let a = step(1i64)?\n    return Result::Ok(a)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_err_ty);
    assert!(!ok, "错误类型不一致必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");
}

/// L8c：`Vec<T>` 第一刀（vec_new / vec_len / vec_free）。
#[test]
fn vec_new_len_free_runs() {
    let home = target_home("vec-rt");
    let src = source(
        "vec_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let v: Vec<i64> = vec_new()\n    let n = vec_len(v)\n    unsafe { vec_free(v) }\n    let w: Vec<u8> = vec_new()\n    let m = vec_len(w)\n    unsafe { vec_free(w) }\n    if n == 0usize && m == 0usize {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Vec new/len/free 失败（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8c 负例：`vec_new` 没有类型上下文必须报推断错误。
#[test]
fn vec_new_without_context_is_rejected() {
    let src = source(
        "vec_noctx.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let v = vec_new()\n    let _ = v\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "无上下文的 `vec_new` 必须报错");
    assert!(stderr.contains("E-INFER-AMBIGUOUS"), "错误码不对：{stderr}");
}

/// L8c：`Vec<T>` push/get 端到端（含容量倍增：4→8→16）。
#[test]
fn vec_push_get_growth_runs() {
    let home = target_home("vec-growth");
    let src = source(
        "vec_growth.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let mut i: i64 = 0i64\n    while i < 10i64 {\n        vec_push(v, i)\n        i = i + 1i64\n    }\n    let mut sum: i64 = 0i64\n    let mut j: usize = 0usize\n    let n = vec_len(v)\n    while j < n {\n        sum = sum + vec_get(v, j)\n        j = j + 1usize\n    }\n    unsafe { vec_free(v) }\n    if sum == 45i64 && n == 10usize {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Vec 增长/读取不对（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8c 失败语义：`vec_get` 越界必须 trap（panic 块死循环），不能读到越界内存。
#[test]
fn vec_get_out_of_bounds_traps() {
    let home = target_home("vec-oob");
    let src = source(
        "vec_oob.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    return vec_get(v, 5usize)\n}\n",
    );
    let mut child = spawn_run(lanc(), &src, &home);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut exited = None;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("try_wait") {
            exited = Some(status);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if exited.is_some() {
        panic!("vec_get 越界应 trap；进程却退出了：{exited:?}");
    }
    kill_process_tree(&mut child);
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 223 轮：`Vec<T>` 下标 `v[i]`（读）/ `v[i] = x`（写）——Copy 元素（i64/&str）可用；
/// 读下标不搬走 Vec 根（之后还能写/读/len）；动态下标只求值一次；越界走 trap（panic）。
#[test]
fn vec_index_read_write_copy_elements_runs() {
    let home = target_home("vec-index");
    let src = source(
        "vec_index.man",
        "\
#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern \"C\" fn exit(code: i32)
fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 10i64)
    vec_push(v, 20i64)
    vec_push(v, 30i64)
    let i: usize = 1usize
    let a = v[i]
    v[2] = 7i64
    let b = v[2]
    let c = v[0]
    let n = vec_len(v)
    let mut w: Vec<&str> = vec_new()
    let s = string_from(\"hello\")
    let t = string_from(\"hi\")
    vec_push(w, &s)
    vec_push(w, &t)
    let j: usize = 1usize
    let total = (w[j].len as i64) + (w[0].len as i64)
    return a + b + c + (n as i64) + total
}
",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(47),
        "Vec 下标读写不对：20+7+10+3=40，加 w[1].len(2)+w[0].len(5)=7 → 47：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 223 轮：`v[i]` 越界必须 trap；非 Copy 元素（`Vec<String>`）明确 E-UNSUPPORTED；
/// 下标必须 `usize`；不可变 Vec 写元素报 E-ASSIGN-IMMUTABLE；非下标基类型仍报错。
#[test]
fn vec_index_rules_are_enforced() {
    // 运行期越界 → panic 块（loop 卡住，不退出）
    let home = target_home("vec-index-oob");
    let oob = source(
        "vec_index_oob.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let i: usize = 5usize\n    let x = v[i]\n    return x\n}\n",
    );
    let mut child = spawn_run(lanc(), &oob, &home);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut exited = None;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("try_wait") {
            exited = Some(status);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if exited.is_some() {
        panic!("v[i] 越界应 trap；进程却退出了：{exited:?}");
    }
    kill_process_tree(&mut child);
    let _ = std::fs::remove_dir_all(&home);

    // 2027-01-02 OQ-U-09：`Vec<String>` 的 `v[i]` owned 元素 move-out 需可写地点；
    // 不可变绑定明确 E-ASSIGN-IMMUTABLE（移出会把槽位标为墓碑）。
    let non_copy = source(
        "vec_index_noncopy.man",
        "fn f() {\n    let v: Vec<String> = vec_new()\n    let x = v[0]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &non_copy);
    assert!(!ok, "不可变 `Vec<String>` 下标移出必须报错");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE") && stderr.contains("墓碑"),
        "错误码/说明不对：{stderr}"
    );

    // 下标不是 usize（i64）→ E-UNSUPPORTED（与切片同规则，不做整数提升）
    let bad_idx = source(
        "vec_index_i64.man",
        "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let i = 0i64\n    let x = v[i]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_idx);
    assert!(!ok, "i64 下标必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("下标必须是 `usize`"),
        "错误码/说明不对：{stderr}"
    );

    // 不可变 Vec 写元素 → E-ASSIGN-IMMUTABLE
    let immut = source(
        "vec_index_immut.man",
        "fn f() {\n    let v: Vec<i64> = vec_new()\n    v[0] = 1i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &immut);
    assert!(!ok, "不可变 Vec 写元素必须报错");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE"),
        "错误码不对：{stderr}"
    );

    // 非数组/切片/Vec 基类型下标仍报错（且提示更新为三种）
    let bad_base = source(
        "index_bad_base.man",
        "struct P {\n    x: i64\n}\nfn f() {\n    let p = P(1i64)\n    let x = p[0usize]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_base);
    assert!(!ok, "结构体下标必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("只有数组、切片和 `Vec`"),
        "错误码/说明不对：{stderr}"
    );
}

/// B5-R5（GAP-03）：`Vec<S>` 非 Copy 元素的**地点访问**——`&v[0]`/`&mut v[0]`、Copy 字段读 `v[0].n`、
/// `&mut v[0].n`、owned 字段借用 `(&v[0].t) as &str`、`&self`/`&mut self` 方法 `v[1].get()`/`v[0].bump()`、
/// 嵌套 `Vec<Vec<i64>>` 的 `vv[0][1]`/`&vv[0][0]`；值位置搬出/借用冲突仍拒绝
/// （`let x = v[0]` E-UNSUPPORTED、`let t: String = v[0].t` E-MOVE-OUT-OF-REF、`&mut v[0]` 活时
/// `vec_push(v)` E-BORROW-CONFLICT）。**B5-R7 起 `v[0] = S(...)` 整体写允许**（旧负例改判正例；旧值 Drop 见
/// `vec_noncopy_element_assign_drops_old`）。`--run` 期望 47。
#[test]
fn vec_noncopy_place_access_runs_and_borrows() {
    let home = target_home("vec-noncopy-place");
    let ok = source(
        "vec_noncopy_place.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nstruct S {\n    t: String,\n    n: i64,\n}\n\nimpl S {\n    fn get(&self) i64 {\n        return self.n\n    }\n    fn bump(&mut self) {\n        self.n = self.n + 1i64\n    }\n}\n\nfn nested_vec() i64 {\n    let mut vv: Vec<Vec<i64>> = vec_new()\n    let mut inner: Vec<i64> = vec_new()\n    vec_push(inner, 3i64)\n    vec_push(inner, 4i64)\n    vec_push(vv, inner)\n    let x = vv[0][1]\n    let s: &i64 = &vv[0][0]\n    return x + *s\n}\n\nfn main() i64 {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    vec_push(v, S(string_from(\"cde\"), 7i64))\n    let r: &S = &v[0]\n    let a = r.n\n    let c = v[1].get()\n    let d = v[0].n\n    let m: &mut S = &mut v[0]\n    m.n = 9i64\n    v[0].bump()\n    let e = v[0].n\n    let s: &str = (&v[0].t) as &str\n    let tl = s.len as i64\n    let mn: &mut i64 = &mut v[0].n\n    *mn = 11i64\n    let f = v[0].n\n    return a + c + d + e + tl + f + nested_vec()\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(47),
        "非 Copy Vec 元素地点访问应返回 47（5+7+5+10+2+11+7）：{out}{err}"
    );

    // ① 2027-01-02 OQ-U-09：值位置搬出 mut `Vec<S>` 的 owned 元素允许（move-out + 墓碑；
    // 运行期行为见 foreach_ownership 的 tombstone 正例）。
    let value_move = source(
        "vec_noncopy_value.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    let x = v[0]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &value_move);
    assert!(
        ok,
        "`let x = v[0]`（非 Copy 值搬出，mut Vec）OQ-U-09 起应通过 --check：{stderr}"
    );

    // ② 搬出 owned 字段 → E-MOVE-OUT-OF-REF
    let owned_field = source(
        "vec_noncopy_owned_field.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    let t: String = v[0].t\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &owned_field);
    assert!(!ok, "`let t: String = v[0].t` 必须报错");
    assert!(
        stderr.contains("E-MOVE-OUT-OF-REF"),
        "owned 字段搬出诊断不对：{stderr}"
    );

    // ③ B5-R7 起整体写 `v[0] = S(...)` 允许（旧负例改判正例；旧值 Drop 由 R7 测试覆盖）
    let whole_assign = source(
        "vec_noncopy_assign.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct S {\n    t: String,\n    n: i64,\n}\nfn f() i64 {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    v[0] = S(string_from(\"xyz\"), 6i64)\n    return v[0].n\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &whole_assign);
    assert!(
        ok,
        "`v[0] = S(...)`（非 Copy 整体写）B5-R7 起应通过 --check：{stderr}"
    );

    // ④ `&mut v[0]` 活着时 `vec_push(v)` → E-BORROW-CONFLICT（元素借用按 `v.ptr.*[…]` 跟踪，防 realloc 悬垂）
    let conflict = source(
        "vec_noncopy_conflict.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    let m: &mut S = &mut v[0]\n    vec_push(v, S(string_from(\"cde\"), 7i64))\n    let _ = m.n\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &conflict);
    assert!(!ok, "`&mut v[0]` 活时 vec_push 必须报冲突");
    assert!(
        stderr.contains("E-BORROW-CONFLICT") && stderr.contains("`v`"),
        "借用冲突诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 224 轮：`&Vec<T>` / `&mut Vec<T>` 下标——函数里 `v[i]` 读、`v[i] = x`/`v[i] += x` 写；
/// `&Vec` 写元素报 `E-ASSIGN-IMMUTABLE`；非 Copy 元素仍拒绝；越界 trap。
#[test]
fn vec_index_through_refs_and_rules() {
    let home = target_home("vec-index-refs");
    let src = source(
        "vec_index_refs.man",
        "\
#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern \"C\" fn exit(code: i32)
fn sum(v: &Vec<i64>) i64 {
    return v[0] + v[1]
}
fn bump(v: &mut Vec<i64>) {
    v[0] = 10i64
    v[1] += 5i64
}
fn total(w: &Vec<&str>) i64 {
    return (w[0].len as i64) + (w[1].len as i64)
}
fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    vec_push(v, 2i64)
    let a = sum(&v)
    bump(&mut v)
    let b = v[0] + v[1]
    let mut w: Vec<&str> = vec_new()
    let s = string_from(\"hello\")
    let t = string_from(\"hi\")
    vec_push(w, &s)
    vec_push(w, &t)
    let c = total(&w)
    return a + b + c
}
",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(27),
        "&Vec/&mut Vec 下标不对：sum=3 + bump 后 10+7=17 + total=7 → 27：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);

    // 越界经 &Vec 同样 trap（2 秒内不退出）
    let home = target_home("vec-index-refs-oob");
    let oob = source(
        "vec_index_refs_oob.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn at(v: &Vec<i64>, i: usize) i64 {\n    return v[i]\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    return at(&v, 5usize)\n}\n",
    );
    let mut child = spawn_run(lanc(), &oob, &home);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut exited = None;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("try_wait") {
            exited = Some(status);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if exited.is_some() {
        panic!("`&Vec` 下标越界应 trap；进程却退出了：{exited:?}");
    }
    kill_process_tree(&mut child);
    let _ = std::fs::remove_dir_all(&home);

    // `&Vec` 写元素 → E-ASSIGN-IMMUTABLE（可变性来自 `&mut`）
    let immut = source(
        "vec_index_refs_immut.man",
        "fn f(v: &Vec<i64>) {\n    v[0] = 1i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &immut);
    assert!(!ok, "`&Vec` 写元素必须报错");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE"),
        "错误码不对：{stderr}"
    );

    // `&Vec<String>` 下标仍拒绝（非 Copy 元素）
    let non_copy = source(
        "vec_index_refs_noncopy.man",
        "fn f(v: &Vec<String>) {\n    let x = v[0]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &non_copy);
    assert!(!ok, "`&Vec<String>` 下标必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("不是 Copy"),
        "错误码/说明不对：{stderr}"
    );
}

/// 第 225/226 轮：`Vec` 非 Copy 元素（`Vec<String>` 等 owned 元素）所有权——
/// 225：`vec_get` 双 free 改明确拒绝；`vec_set` 先析构旧值；`vec_pop` move 可用；
/// 226：`vec_clear`/`vec_free` 逐个析构 owned 元素（先析构再归零/释放），不再泄漏。
#[test]
fn vec_owned_element_ops_are_sound() {
    // 运行级：pop（move）、set（析构旧值）、clear（析构全部+可复用）、free（析构+释放）
    let home = target_home("vec-owned");
    let src = source(
        "vec_owned.man",
        "\
#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern \"C\" fn exit(code: i32)
fn main() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from(\"hello\"))
    vec_push(v, string_from(\"yo\"))
    let a = vec_pop(v)
    let b = vec_pop(v)
    let n = vec_len(v)
    let mut w: Vec<String> = vec_new()
    vec_push(w, string_from(\"aaa\"))
    vec_push(w, string_from(\"bb\"))
    let s = string_from(\"longer\")
    vec_set(w, 0usize, s)
    let p = vec_pop(w)
    let q = vec_pop(w)
    let base = (string_len(a) as i64) * 10i64 + (string_len(b) as i64) + (n as i64) + (string_len(p) as i64) * 10i64 + (string_len(q) as i64)
    let mut cv: Vec<String> = vec_new()
    vec_push(cv, string_from(\"aa\"))
    vec_push(cv, string_from(\"bbb\"))
    vec_clear(cv)
    let n0 = vec_len(cv)
    vec_push(cv, string_from(\"z\"))
    let n1 = vec_len(cv)
    let cs = vec_pop(cv)
    let csl = string_len(cs) as i64
    unsafe { vec_free(cv) }
    let mut fv: Vec<String> = vec_new()
    vec_push(fv, string_from(\"qq\"))
    vec_push(fv, string_from(\"rrr\"))
    unsafe { vec_free(fv) }
    let mut z: Vec<Vec<i64>> = vec_new()
    let mut a2: Vec<i64> = vec_new()
    vec_push(a2, 1i64)
    vec_push(z, a2)
    vec_clear(z)
    let mut b2: Vec<i64> = vec_new()
    vec_push(b2, 2i64)
    vec_push(z, b2)
    let zl = vec_len(z)
    unsafe { vec_free(z) }
    return base + (n0 as i64) * 100i64 + (n1 as i64) * 10i64 + csl + (zl as i64)
}
",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(63),
        "Vec<String> pop/set/clear/free 不对：base=51（yo2*10+hello5+0+bb2*10+longer6）+ n0=0*100 + n1=1*10 + csl=1 + zl=1 = 63：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);

    // vec_get 非 Copy 元素 → 仍明确拒绝（旧行为双 free；不再编译出会崩的代码）
    let get = source(
        "vec_owned_get.man",
        "fn f() {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_new())\n    let s = vec_get(v, 0usize)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &get);
    assert!(!ok, "`Vec<String>` 的 vec_get 必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("会复制 owned 元素"),
        "错误码/说明不对：{stderr}"
    );

    // 第 226 轮：vec_clear / vec_free（unsafe）对 owned 元素已允许（运行级见上）
    let clear_free = source(
        "vec_owned_clear_free.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_new())\n    vec_clear(v)\n    let mut w: Vec<Vec<i64>> = vec_new()\n    unsafe { vec_free(w) }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &clear_free);
    assert!(
        ok,
        "`Vec<String>` 的 vec_clear 与 `Vec<Vec<i64>>` 的 unsafe vec_free 应通过：{stderr}"
    );

    // Copy 元素不受影响：vec_get/vec_set/vec_clear/vec_free 仍可用
    let copy_ok = source(
        "vec_copy_ops.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let x = vec_get(v, 0usize)\n    vec_set(v, 0usize, 2i64)\n    vec_clear(v)\n    unsafe { vec_free(v) }\n    let _ = x\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &copy_ok);
    assert!(ok, "Copy 元素应继续允许 vec_get/set/clear/free：{stderr}");
}

/// 第 226 轮：`vec_clear` / `vec_free` 对 non-Copy 元素逐个析构（`Vec<String>` 与 `Vec<Vec<i64>>`）；
/// clear 后可复用（cap/缓冲保留、len 归零）；free 后不再重复析构（move 检查）。
#[test]
fn vec_owned_clear_and_free_drop_elements() {
    let home = target_home("vec-owned-clear");
    let src = source(
        "vec_owned_clear.man",
        "\
#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern \"C\" fn exit(code: i32)
fn main() i64 {
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from(\"aa\"))
    vec_push(v, string_from(\"bbb\"))
    vec_clear(v)
    let a = vec_len(v)
    vec_push(v, string_from(\"z\"))
    let b = vec_len(v)
    unsafe { vec_free(v) }
    let mut z: Vec<Vec<i64>> = vec_new()
    let mut x: Vec<i64> = vec_new()
    vec_push(x, 7i64)
    vec_push(z, x)
    vec_clear(z)
    let c = vec_len(z)
    unsafe { vec_free(z) }
    return (a as i64) + (b as i64) * 10i64 + (c as i64) * 100i64
}
",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(10),
        "`Vec<String>` clear 后 len=0、push 后 len=1、`Vec<Vec<i64>>` clear 后 len=0 → 0+1*10+0*100=10：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 227 轮：`vec_insert(v, index, value)` / `vec_remove(v, index)`——
/// Copy 元素（`Vec<i64>`）与 owned 元素（`Vec<String>`）的插入/移除；owned 元素 move 语义安全。
#[test]
fn vec_insert_and_remove_runs() {
    // Copy：push 1,3 → insert(1,2) → remove(1)=2 → remove(0)=1 → 剩 [3]，len=1
    // → 2 + 1*10 + 3*100 + 1*1000 = 1312（exitCode 32 = 1312 % 256）
    let home = target_home("vec-insrem-copy");
    let copy_src = source(
        "vec_insrem_copy.man",
        "\
#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern \"C\" fn exit(code: i32)
fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    vec_push(v, 3i64)
    vec_insert(v, 1usize, 2i64)
    let a = vec_remove(v, 1usize)
    let b = vec_remove(v, 0usize)
    let c = vec_get(v, 0usize)
    let n = vec_len(v)
    return a + b * 10i64 + c * 100i64 + (n as i64) * 1000i64
}
",
    );
    let (code, out, err) = run_in(&home, &["--run", copy_src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(32),
        "Vec<i64> insert/remove 不对：2 + 10 + 300 + 1000 = 1312 → 32：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);

    // Owned：push "bb","dd" → insert(1,"cc") → ["bb","cc","dd"] → remove(0)="bb" → insert(0,"aa")
    // → ["aa","cc","dd"] → remove(1)="cc"；x=2, y=2, z=2("dd"), len=0 → 222（exitCode 222）
    let home = target_home("vec-insrem-owned");
    let owned_src = source(
        "vec_insrem_owned.man",
        "\
#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern \"C\" fn exit(code: i32)
fn main() i64 {
    let mut s: Vec<String> = vec_new()
    vec_push(s, string_from(\"bb\"))
    vec_push(s, string_from(\"dd\"))
    vec_insert(s, 1usize, string_from(\"cc\"))
    let x = vec_remove(s, 0usize)
    let y = vec_remove(s, 0usize)
    let z = vec_remove(s, 0usize)
    return (string_len(x) as i64) + (string_len(y) as i64) * 10i64 + (string_len(z) as i64) * 100i64 + (vec_len(s) as i64) * 1000i64
}
",
    );
    let (code, out, err) = run_in(&home, &["--run", owned_src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(222),
        "Vec<String> insert/remove 不对：2 + 20 + 200 + 0 = 222：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 227 轮：`vec_insert`/`vec_remove` 规则——可变地点、usize 下标、owned 值 move、
/// 越界 trap（insert: index > len；remove: index >= len）；CS 内 vec_insert 可能分配 → `E-CS-EFFECT`。
#[test]
fn vec_insert_remove_rules_and_traps() {
    // 不可变 Vec → 报错
    let immut = source(
        "vec_insrem_immut.man",
        "fn f() {\n    let v: Vec<i64> = vec_new()\n    vec_insert(v, 0usize, 1i64)\n    let x = vec_remove(v, 0usize)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &immut);
    assert!(!ok, "不可变 Vec 的 vec_insert/vec_remove 必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("可变地点"),
        "错误码/说明不对：{stderr}"
    );

    // i64 下标 → 报错（与 vec_get/vec_set 同规则：下标须 usize）
    let bad_idx = source(
        "vec_insrem_idx.man",
        "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let i = 0i64\n    vec_insert(v, i, 1i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_idx);
    assert!(!ok, "i64 下标必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("vec_insert 的下标"),
        "错误码/说明不对：{stderr}"
    );

    // owned 值插入后源不可再用（move）
    let moved = source(
        "vec_insrem_move.man",
        "fn f() {\n    let mut v: Vec<String> = vec_new()\n    let s = string_new()\n    vec_insert(v, 0usize, s)\n    let x = s\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &moved);
    assert!(!ok, "vec_insert 后源 String 还能用必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "错误码不对：{stderr}");

    // CS 内 vec_insert 可能分配（malloc 增长）→ E-CS-EFFECT 并点名 vec_insert
    let cs = source(
        "vec_insrem_cs.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<u64> = vec_new()\n    let cs = critical_section_enter()\n    vec_insert(v, 0usize, 1u64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &cs);
    assert!(!ok, "CS 内 vec_insert 必须报 E-CS-EFFECT");
    assert!(
        stderr.contains("E-CS-EFFECT") && stderr.contains("vec_insert"),
        "诊断码/说明不对：{stderr}"
    );

    // 越界 trap：insert index > len（len 1，index 5）
    let home = target_home("vec-insrem-oob");
    let oob_insert = source(
        "vec_insrem_oob_insert.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_insert(v, 5usize, 7i64)\n    return 0i64\n}\n",
    );
    let mut child = spawn_run(lanc(), &oob_insert, &home);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut exited = None;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("try_wait") {
            exited = Some(status);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if exited.is_some() {
        panic!("vec_insert 越界应 trap；进程却退出了：{exited:?}");
    }
    kill_process_tree(&mut child);
    let _ = std::fs::remove_dir_all(&home);

    // 越界 trap：remove index >= len（len 1，index 5）
    let home = target_home("vec-insrem-oob-rm");
    let oob_remove = source(
        "vec_insrem_oob_remove.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let x = vec_remove(v, 5usize)\n    return x\n}\n",
    );
    let mut child = spawn_run(lanc(), &oob_remove, &home);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut exited = None;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("try_wait") {
            exited = Some(status);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if exited.is_some() {
        panic!("vec_remove 越界应 trap；进程却退出了：{exited:?}");
    }
    kill_process_tree(&mut child);
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 234 轮：`vec_capacity(v)` / `vec_reserve(v, additional)` / `vec_shrink_to_fit(v)`——
/// 容量查询；reserve 按需倍增（不缩、够用不分配；`len+additional` 溢出 panic）；shrink 缩到 cap==len
///（len==0 释放缓冲 cap=0）；Copy/owned 元素均可用；改 Vec 的内建要可变地点；CS 内 reserve/shrink
/// 报 `E-CS-EFFECT`、capacity 允许。
#[test]
fn vec_capacity_reserve_shrink_runs_and_rules() {
    let home = target_home("vec-cap");
    // Copy 元素：0 → push 后 cap 4 → reserve(2) 不够涨（need 3 ≤ 4）→ reserve(10) 涨到 16 →
    // push 到 len 5 → shrink 到 cap 5。
    let copy_src = source(
        "vec_cap_copy.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let c0 = vec_capacity(v)\n    vec_push(v, 1i64)\n    let c1 = vec_capacity(v)\n    vec_reserve(v, 2usize)\n    let c1b = vec_capacity(v)\n    vec_reserve(v, 10usize)\n    let c2 = vec_capacity(v)\n    vec_push(v, 2i64)\n    vec_push(v, 3i64)\n    vec_push(v, 4i64)\n    vec_push(v, 5i64)\n    vec_shrink_to_fit(v)\n    let c3 = vec_capacity(v)\n    let n = vec_len(v)\n    print(\"@{c0} @{c1} @{c1b} @{c2} @{c3} @{n}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", copy_src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "Copy Vec 容量操作应成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "0 4 4 16 5 5",
        "容量序列应为 0 4 4 16 5 5：{out}{err}"
    );

    // Owned 元素：push 2 个后 cap 4 → reserve(5) need 7 → cap 8 → shrink → cap 2 →
    // pop 两次（"bbb"/"aa"）→ shrink（len 0 → cap 0）；元素内容/析构不坏。
    let owned_src = source(
        "vec_cap_owned.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut s: Vec<String> = vec_new()\n    vec_push(s, string_from(\"aa\"))\n    vec_push(s, string_from(\"bbb\"))\n    let c0 = vec_capacity(s)\n    vec_reserve(s, 5usize)\n    let c1 = vec_capacity(s)\n    vec_shrink_to_fit(s)\n    let c2 = vec_capacity(s)\n    let p = vec_pop(s)\n    let q = vec_pop(s)\n    vec_shrink_to_fit(s)\n    let c3 = vec_capacity(s)\n    let n = vec_len(s)\n    print(\"@{c0} @{c1} @{c2} @{c3} @{n} @{string_len(p)} @{string_len(q)}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", owned_src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "Owned Vec 容量操作应成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "4 8 2 0 0 3 2",
        "Owned 容量/元素序列应为 4 8 2 0 0 3 2：{out}{err}"
    );

    // 不可变 Vec：reserve/shrink 报“可变地点”；capacity 可读不可变 Vec。
    let immut = source(
        "vec_cap_immut.man",
        "fn f() {\n    let v: Vec<i64> = vec_new()\n    let c = vec_capacity(v)\n    vec_reserve(v, 1usize)\n    vec_shrink_to_fit(v)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &immut);
    assert!(!ok, "不可变 Vec 的 reserve/shrink 必须报错");
    assert!(
        stderr.contains("vec_reserve") && stderr.contains("可变地点"),
        "vec_reserve 诊断不对：{stderr}"
    );
    assert!(
        stderr.contains("vec_shrink_to_fit") && stderr.contains("可变地点"),
        "vec_shrink_to_fit 诊断不对：{stderr}"
    );
    assert!(
        !stderr.contains("vec_capacity"),
        "vec_capacity 应允许不可变 Vec（不应报错）：{stderr}"
    );

    // 附加容量必须是 usize。
    let bad_ty = source(
        "vec_cap_ty.man",
        "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_reserve(v, 1i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_ty);
    assert!(!ok, "vec_reserve 的附加容量必须是 usize");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("vec_reserve"),
        "诊断不对：{stderr}"
    );

    // 参数个数。
    let arity = source(
        "vec_cap_arity.man",
        "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_reserve(v)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &arity);
    assert!(!ok, "vec_reserve 1 个参数应报错");
    assert!(
        stderr.contains("E-CALL-ARITY") && stderr.contains("vec_reserve"),
        "诊断不对：{stderr}"
    );

    // CS 内：reserve/shrink 可能分配 → E-CS-EFFECT；capacity 允许。
    let cs = source(
        "vec_cap_cs.man",
        "fn f() {\n    let mut v: Vec<u64> = vec_new()\n    let cs = critical_section_enter()\n    vec_reserve(v, 1usize)\n    vec_shrink_to_fit(v)\n    let c = vec_capacity(v)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &cs);
    assert!(!ok, "CS 内 reserve/shrink 应报 E-CS-EFFECT");
    assert!(
        stderr.contains("E-CS-EFFECT") && stderr.contains("vec_reserve"),
        "CS 诊断应点名 vec_reserve：{stderr}"
    );
    assert!(
        stderr.contains("E-CS-EFFECT") && stderr.contains("vec_shrink_to_fit"),
        "CS 诊断应点名 vec_shrink_to_fit：{stderr}"
    );

    // `len + additional` 溢出 → panic（用 exit(9) handler 观察，防挂死）。
    let ovf = source(
        "vec_cap_ovf.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_reserve(v, 18446744073709551615usize)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ovf.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "len + additional 溢出应走 panic（exit 9）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 236 轮：`vec_with_capacity(n) -> Vec<T>`——预分配容量（T 由期望类型决定；n==0 不分配）；
/// Copy/owned 均可用；容量可被 push/reserve/shrink 正常使用；类型/推断/arity/CS 规则明确。
#[test]
fn vec_with_capacity_runs_and_rules() {
    let home = target_home("vec-wc");
    let ok = source(
        "vec_wc.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<i64> = vec_with_capacity(8usize)\n    let c0 = vec_capacity(v)\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    vec_push(v, 3i64)\n    let n = vec_len(v)\n    vec_shrink_to_fit(v)\n    let c1 = vec_capacity(v)\n    let mut z: Vec<i64> = vec_with_capacity(0usize)\n    let c2 = vec_capacity(z)\n    vec_push(z, 9i64)\n    let c3 = vec_capacity(z)\n    let mut s: Vec<String> = vec_with_capacity(4usize)\n    vec_push(s, string_from(\"aa\"))\n    vec_push(s, string_from(\"bbb\"))\n    let c4 = vec_capacity(s)\n    vec_reserve(s, 10usize)\n    let c5 = vec_capacity(s)\n    vec_shrink_to_fit(s)\n    let c6 = vec_capacity(s)\n    let p = vec_pop(s)\n    let q = vec_pop(s)\n    print(\"copy @{c0} @{n} @{c1} | empty @{c2} @{c3} | owned @{c4} @{c5} @{c6} @{string_len(p)} @{string_len(q)}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "vec_with_capacity 运行应成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "copy 8 3 3 | empty 0 4 | owned 4 16 2 3 2",
        "容量/元素序列不符合：{out}{err}"
    );

    let infer = source(
        "vec_wc_infer.man",
        "fn f() {\n    let v = vec_with_capacity(8usize)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &infer);
    assert!(!ok, "无期望类型应报 E-INFER-AMBIGUOUS");
    assert!(
        stderr.contains("E-INFER-AMBIGUOUS") && stderr.contains("vec_with_capacity"),
        "推断诊断不对：{stderr}"
    );

    let bad_ty = source(
        "vec_wc_ty.man",
        "fn f() {\n    let v: Vec<i64> = vec_with_capacity(8i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_ty);
    assert!(!ok, "容量必须是 usize");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("vec_with_capacity"),
        "类型诊断不对：{stderr}"
    );

    let arity = source(
        "vec_wc_arity.man",
        "fn f() {\n    let v: Vec<i64> = vec_with_capacity()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &arity);
    assert!(!ok, "vec_with_capacity 0 参应报错");
    assert!(
        stderr.contains("E-CALL-ARITY") && stderr.contains("vec_with_capacity"),
        "arity 诊断不对：{stderr}"
    );

    let cs = source(
        "vec_wc_cs.man",
        "fn f() {\n    let cs = critical_section_enter()\n    let v: Vec<u64> = vec_with_capacity(1usize)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &cs);
    assert!(!ok, "CS 内 vec_with_capacity 应报 E-CS-EFFECT");
    assert!(
        stderr.contains("E-CS-EFFECT") && stderr.contains("vec_with_capacity"),
        "CS 诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 237 轮：`v[a..b]` —— `Vec<T>` 切片（`&[T]` 视图；仅 Copy 元素；`a/b` 须 usize；
/// `a <= b <= len` 否则 trap）；可下标/传 `&[T]` 形参/`for` 遍历/`.len`；借用事实活到
/// 持有者释放（`vec_push(v,..)` 在切片/`&v`/`&mut v` 借用期间报 `E-BORROW-CONFLICT`；
/// `if` 块内借用随块结束释放）；写穿 `&[T]` 报 `E-ASSIGN-IMMUTABLE`。
#[test]
fn vec_slice_runs_borrows_and_traps() {
    let home = target_home("vec-slice");
    let ok = source(
        "vec_slice.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn sum(xs: &[i64]) i64 {\n    let mut t = 0i64\n    for x in xs {\n        t = t + x\n    }\n    return t\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 10i64)\n    vec_push(v, 20i64)\n    vec_push(v, 30i64)\n    vec_push(v, 40i64)\n    vec_push(v, 50i64)\n    if true {\n        let s = v[1..4]\n        let a = s[0]\n        let b = s[2]\n        let e = v[0..0]\n        let el = e.len\n        let n = sum(v[2..5])\n        let mut ls = 0i64\n        for x in v[0..3] {\n            ls = ls + x\n        }\n        print(\"@{a} @{b} @{n} @{ls} @{el} | \")\n    }\n    vec_push(v, 60i64)\n    let z = v[5..6]\n    let z0 = z[0]\n    print(\"@{z0}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "Vec 切片运行应成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "20 40 120 60 0 | 60",
        "切片值/遍历/传参/作用域释放序列不符：{out}{err}"
    );

    // 越界/逆序 trap（exit(9) handler 观察，防挂死）。
    for (name, body) in [
        ("vec_slice_rev.man", "let s = v[2..1]"),
        ("vec_slice_over.man", "let s = v[0..3]"),
    ] {
        let src = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    exit(9i32)\n    loop {{ }}\n}}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {{\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    {body}\n    let z = s[0]\n    return 0i64\n}}\n"
            ),
        );
        let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "{name} 越界/逆序应走 panic（exit 9）：{out}{err}"
        );
    }

    // 借用冲突：切片活着时改 Vec；循环切片期间改 Vec；`&v`/`&mut v` 借用期间 vec_push。
    let borrow_cases: &[(&str, &str)] = &[
        (
            // R23 NLL：切片在最后一次使用后借用即结束；这里在写之后再用 `s[0]`，让借用保持活跃以验证冲突。
            "vec_slice_borrow.man",
            "let s = v[0..1]\n    let x = s[0]\n    vec_push(v, 2i64)\n    let y = s[0]",
        ),
        (
            "vec_slice_for_borrow.man",
            "for x in v[0..1] {\n        vec_push(v, 2i64)\n    }",
        ),
        (
            "vec_ref_borrow.man",
            "let r = &v\n    vec_push(v, 2i64)\n    let x = r[0]",
        ),
        (
            "vec_mutref_borrow.man",
            "let r = &mut v\n    vec_push(v, 2i64)\n    let x = r[0]",
        ),
    ];
    for (name, body) in borrow_cases {
        let src = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn f() {{\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    {body}\n}}\n"
            ),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains("`v`"),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 写穿 `&[T]`：即使局部是 `let mut s`，`s[0] = x` 也报 E-ASSIGN-IMMUTABLE。
    let write = source(
        "vec_slice_write.man",
        "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let mut s = v[0..1]\n    s[0] = 9i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &write);
    assert!(!ok, "写穿 &[T] 应报错");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE") && stderr.contains("不能通过 `&T` 写"),
        "写穿切片诊断不对：{stderr}"
    );

    // B5-R6（GAP-03）：`Vec<S>` 非 Copy 元素也可切（`&[S]` 视图不搬元素；旧负例 vec_slice_noncopy 改判正例）。
    let noncopy = source(
        "vec_slice_noncopy.man",
        "fn f() i64 {\n    let mut sv: Vec<String> = vec_new()\n    vec_push(sv, string_from(\"ab\"))\n    let ss = sv[0..1]\n    return ss.len as i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &noncopy);
    assert!(
        ok,
        "Vec<String> 切片（非 Copy 视图）应通过 --check：{stderr}"
    );
    // 第 243 轮起数组/`&[T]` 基已支持，第 250 轮起 `String` 直接切片也支持；这里改用不支持的标量基。
    for (name, body) in [
        ("vec_slice_bool.man", "let b = true\n    let q = b[0..1]"),
        ("vec_slice_int.man", "let n = 1i64\n    let q = n[0..1]"),
    ] {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn f() {{\n    {body}\n}}\n"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报 E-TYPE-MISMATCH");
        assert!(
            stderr.contains("E-TYPE-MISMATCH")
                && stderr.contains("`Vec<T>`/`[T; N]`/`&[T]`/`String` 基或 `&str`"),
            "{name} 诊断不对：{stderr}"
        );
    }
    let bad_idx = source(
        "vec_slice_idx.man",
        "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let s = v[0i64..1i64]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_idx);
    assert!(!ok, "i64 下标应报 E-UNSUPPORTED");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("usize"),
        "下标诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 239 轮：`&str`/`&mut str` 的 `==`/`!=` 按**内容**比较（复用 str_eq 字节比较；不再对 16 字节
/// 胖指针生成非法 `icmp`）；`&[T]`/`&dyn` 等其它胖引用 `==` 明确报 `E-TYPE-MISMATCH`（不再泄漏
/// clang `icmp requires integer operands`）；`String == String` 仍按聚合拒绝；薄引用（`&[T;N]`）仍按地址。
#[test]
fn str_reference_equality_by_content_and_fat_refs() {
    let home = target_home("str-eq2");
    let ok = source(
        "str_eq2.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn same(a: &str, b: &str) i64 {\n    if a == b { return 1i64 }\n    return 0i64\n}\nfn main() i64 {\n    let x = string_from(\"hi\")\n    let y = string_from(\"hi\")\n    let z = string_from(\"yo\")\n    let a = \"hi\"\n    let b = \"hi\"\n    let c = \"yo\"\n    let eq1 = a == b\n    let ne1 = a != b\n    let eq2 = a == c\n    let ne2 = a != c\n    let n1 = same(&x, &y)\n    let n2 = same(&x, &z)\n    let t1 = a == b\n    let mut m1 = string_from(\"ab\")\n    let mut m2 = string_from(\"ab\")\n    let r1: &mut str = (&mut m1) as &mut str\n    let r2: &mut str = (&mut m2) as &mut str\n    let meq = r1 == r2\n    print(\"@{eq1} @{ne1} @{eq2} @{ne2} @{n1} @{n2} @{t1} @{meq}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "&str 内容相等比较应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "true false false true 1 0 true true",
        "&str/&mut str == 与 != 的内容比较结果不符：{out}{err}"
    );

    let slice_eq = source(
        "fat_eq_slice.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let a: [i64; 2] = [1i64, 2i64]\n    let s1: &[i64] = (&a) as &[i64]\n    let s2: &[i64] = (&a) as &[i64]\n    let x = s1 == s2\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &slice_eq);
    assert!(
        !ok,
        "&[i64] 直接 == 应报 E-TYPE-MISMATCH（不能生成非法 icmp）"
    );
    assert!(
        stderr.contains("E-TYPE-MISMATCH")
            && stderr.contains("胖引用")
            && stderr.contains("&[i64]"),
        "&[T] 诊断不对：{stderr}"
    );

    let dyn_eq = source(
        "fat_eq_dyn.man",
        "trait T { fn m(&self) i64 }\nstruct P { x: i64 }\nimpl T for P { fn m(&self) i64 { return self.x } }\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let p = P(1i64)\n    let d1: &dyn T = (&p) as &dyn T\n    let d2: &dyn T = (&p) as &dyn T\n    let y = d1 == d2\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &dyn_eq);
    assert!(!ok, "&dyn T 直接 == 应报 E-TYPE-MISMATCH");
    assert!(
        stderr.contains("E-TYPE-MISMATCH")
            && stderr.contains("胖引用")
            && stderr.contains("&dyn T"),
        "&dyn 诊断不对：{stderr}"
    );

    // String（聚合）仍拒绝（208 轮语义不变）；带 panic_handler 以过检查阶段。
    let string_eq = source(
        "string_eq_eq.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let q = string_from(\"a\")\n    let r = string_from(\"b\")\n    let z = q == r\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &string_eq);
    assert!(!ok, "String == String 仍应被拒（聚合）；用 string_eq");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("String"),
        "String == 诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 240 轮：`assert_eq`/`assert_ne` 支持 `&str`/`&mut str`（按内容比较；`&String`/`&mut String`
/// 两侧隐式转 `&str`）；失败消息里字符串带引号（`left = "hi", right = "yo"`）。
/// 第 296 轮（A1，294 设计门批准）：`String` 值按内容断言（不再拒绝）；混用仍 E-TYPE-MISMATCH；聚合仍拒绝。
#[test]
fn assert_eq_assert_ne_support_str_refs() {
    let home = target_home("assert-str");
    let ok = source(
        "assert_str.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let a = \"hi\"\n    let b = \"hi\"\n    let c = \"yo\"\n    assert_eq(a, b)\n    assert_eq(a, b, \"same\")\n    assert_ne(a, c)\n    assert_ne(a, c, \"diff\")\n    let x = string_from(\"ab\")\n    let y = string_from(\"ab\")\n    assert_eq(&x, &y)\n    let mut m1 = string_from(\"zz\")\n    let mut m2 = string_from(\"zz\")\n    let r1: &mut str = (&mut m1) as &mut str\n    let r2: &mut str = (&mut m2) as &mut str\n    assert_eq(r1, r2)\n    assert_ne(a, c, \"ok\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "&str assert_eq/assert_ne 应全部通过：{out}{err}"
    );

    let bad_eq = source(
        "assert_str_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let a = \"hi\"\n    let c = \"yo\"\n    assert_eq(a, c, \"greet\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", bad_eq.to_str().expect("utf8")]);
    assert_eq!(code, Some(9), "&str 不等应 panic（exit 9）：{out}{err}");
    let all = format!("{out}{err}");
    assert!(
        all.contains("assert_eq 失败: greet; left = \"hi\", right = \"yo\""),
        "assert_eq &str 失败消息应带引号：{all}"
    );

    let bad_ne = source(
        "assert_str_bad2.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let a = \"hi\"\n    let b = \"hi\"\n    assert_ne(a, b)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", bad_ne.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "&str 相等 assert_ne 应 panic（exit 9）：{out}{err}"
    );
    let all = format!("{out}{err}");
    assert!(
        all.contains("assert_ne 失败: left = \"hi\", right = \"hi\""),
        "assert_ne &str 失败消息应带引号：{all}"
    );

    // 第 296 轮（A1，294 设计门批准）：`String` 值现在按内容断言（不再 E-UNSUPPORTED）；
    // 混用 `String` 与 `&String`/`&str` 仍类型不一致拒绝；聚合仍 E-UNSUPPORTED。
    let string_val = source(
        "assert_str_val.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let x = string_from(\"a\")\n    let y = string_from(\"a\")\n    assert_eq(x, y)\n    assert_ne(x, string_from(\"b\"))\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", string_val.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "String 值 assert_eq/assert_ne 应按内容通过（A1）：{out}{err}"
    );
    let string_mixed = source(
        "assert_str_mixed.man",
        "fn main() i64 {\n    let x = string_from(\"a\")\n    let y = string_from(\"a\")\n    assert_eq(x, &y)\n    return 0\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &string_mixed);
    assert!(!ok, "String 与 &String 混用仍应被拒");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("assert_eq"),
        "String 与 &String 混用诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 241 轮：`&Vec`/`&mut Vec`/`&&Vec` 引用链的切片与下标——
/// `r[1..4]`（&Vec 切片）、`rm[1..3]`（&mut Vec 切片，仍只读视图）、`rr[1..3]`（&&Vec 切片）、
/// `rr[1]`（&&Vec 下标）、`rm[4] = 55`（&mut Vec 下标写）；借用仍按词法：切片/引用活着时改 `v` 或经
/// `rm[0] = x` 写都 `E-BORROW-CONFLICT`；非 Copy 元素仍拒绝。
#[test]
fn vec_ref_chain_slice_and_index() {
    let home = target_home("vec-refchain");
    let ok = source(
        "vec_ref_chain.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn sum(xs: &[i64]) i64 {\n    let mut t = 0i64\n    for x in xs {\n        t = t + x\n    }\n    return t\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 10i64)\n    vec_push(v, 20i64)\n    vec_push(v, 30i64)\n    vec_push(v, 40i64)\n    vec_push(v, 50i64)\n    let mut acc = 0i64\n    if true {\n        let r = &v\n        let s = r[1..4]\n        acc = acc + s[0] + s[2] + sum(r[2..5]) + r[1] + ((r[0..0]).len as i64)\n    }\n    let mut acc2 = 0i64\n    if true {\n        let rm = &mut v\n        let s2 = rm[1..3]\n        acc2 = s2[0] + s2[1] + rm[2]\n    }\n    if true {\n        let rm = &mut v\n        rm[4] = 55i64\n    }\n    if true {\n        let r = &v\n        let rr = &r\n        let s3 = rr[1..3]\n        acc2 = acc2 + s3[0] + s3[1] + rr[1]\n    }\n    vec_push(v, 60i64)\n    let n = vec_len(v)\n    print(\"@{acc} @{acc2} @{n}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "Vec 引用链切片/下标应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "200 150 6",
        "&Vec/&mut Vec/&&Vec 切片与下标结果不符：{out}{err}"
    );

    // 借用：&Vec 切片活着时改 v；&mut Vec 切片活着时经 rm 写；&&Vec 下标活着时改 v。
    let cases: &[(&str, &str)] = &[
        (
            "ref_slice_push.man",
            "let r = &v\n    let s = r[0..1]\n    let x = s[0]\n    vec_push(v, 2i64)\n    let y = r[0]",
        ),
        (
            "mutref_slice_write.man",
            "let rm = &mut v\n    let s = rm[0..1]\n    let x = s[0]\n    rm[0] = 9i64\n    let y = s[0]",
        ),
        (
            "refref_index_push.man",
            "let r = &v\n    let rr = &r\n    let x = rr[1]\n    vec_push(v, 2i64)\n    let y = rr[1]\n    let z = r[0]",
        ),
    ];
    for (name, body) in cases {
        let src = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn f() {{\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    {body}\n}}\n"
            ),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT"),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 非 Copy 元素：&Vec<String> 切片、&&Vec<String> 下标仍拒绝。
    let noncopy = source(
        "ref_chain_noncopy.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut sv: Vec<String> = vec_new()\n    let r = &sv\n    let s = r[0..0]\n    let rr = &r\n    let x = rr[0]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &noncopy);
    assert!(!ok, "Vec<String> 引用链切片/下标应报 E-UNSUPPORTED");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("不是 Copy"),
        "非 Copy 引用链诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R6（GAP-03）：`Vec<S>`/`[S; N]`/`&[S]` 非 Copy 元素切片视图——`&v[a..b]`、`&mut v[a..b]`（写穿）、
/// `&arr[..]`、`&[S]` 再切、`s[0].n`/`s[0].get()`/`&s[0]`/`(&s[0].t) as &str`、`for x in s`（借用遍历 → `&S`）；
/// 元素按值搬出/搬 owned 字段/值 for-in/“视图活时 `vec_push`”/“共享视图写”仍拒绝。`--run` 期望 50
/// （2+5+7+12+2+19+3：len 2、`s[0].get()` 5、`s[1].n` 7、`sum_slice` 12、`ab` 2、写穿后 11+8=19、数组切片 1+2=3）。
#[test]
fn noncopy_slice_views_run_and_borrow() {
    let home = target_home("noncopy-slice");
    let ok = source(
        "noncopy_slice.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nstruct S {\n    t: String,\n    n: i64,\n}\n\nimpl S {\n    fn get(&self) i64 {\n        return self.n\n    }\n    fn bump(&mut self) {\n        self.n = self.n + 1i64\n    }\n}\n\nfn sum_slice(s: &[S]) i64 {\n    let mut t = 0i64\n    for x in s {\n        t = t + x.n\n    }\n    return t\n}\n\nfn main() i64 {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    vec_push(v, S(string_from(\"cde\"), 7i64))\n    vec_push(v, S(string_from(\"f\"), 9i64))\n    let s: &[S] = &v[0..2]\n    let a = s.len as i64\n    let b = s[0].get()\n    let c = s[1].n\n    let d = sum_slice(s)\n    let ts: &str = (&s[0].t) as &str\n    let e = ts.len as i64\n    let ms: &mut [S] = &mut v[0..2]\n    ms[0].n = 11i64\n    ms[1].bump()\n    let g = v[0].n + v[1].n\n    let mut arr: [S; 2] = [S(string_from(\"x\"), 1i64), S(string_from(\"yy\"), 2i64)]\n    let asl: &[S] = &arr[0..2]\n    let h = asl[0].n + asl[1].n\n    return a + b + c + d + e + g + h\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(50), "非 Copy 切片视图应返回 50：{out}{err}");

    // ① 元素按值搬出 → E-MOVE-OUT-OF-REF（视图不拥有元素）
    let owned = source(
        "nc_slice_owned.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    let s: &[S] = &v[0..1]\n    let x: S = s[0]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &owned);
    assert!(!ok, "从 `&[S]` 搬出元素必须报错");
    assert!(
        stderr.contains("E-MOVE-OUT-OF-REF"),
        "元素搬出诊断不对：{stderr}"
    );

    // ② 搬 owned 字段 → E-MOVE-OUT-OF-REF
    let owned_field = source(
        "nc_slice_owned_field.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    let s: &[S] = &v[0..1]\n    let t: String = s[0].t\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &owned_field);
    assert!(!ok, "从 `&[S]` 搬 owned 字段必须报错");
    assert!(
        stderr.contains("E-MOVE-OUT-OF-REF"),
        "owned 字段诊断不对：{stderr}"
    );

    // ③ 值遍历 `for x in v` 仍仅 Copy（非 Copy → E-UNSUPPORTED；借用遍历 `for x in s` 正例已覆盖）
    let value_for = source(
        "nc_slice_value_for.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    let mut t = 0i64\n    for x in v {\n        t = t + x.n\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &value_for);
    assert!(!ok, "`for x in v`（非 Copy 值遍历）必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("不是 Copy"),
        "值遍历诊断不对：{stderr}"
    );

    // ④ 切片视图活着时 `vec_push(v)` → E-BORROW-CONFLICT（`&v` 借用覆盖切片/视图；防 realloc 悬垂）
    let conflict = source(
        "nc_slice_push_conflict.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    let s = &v[0..1]\n    vec_push(v, S(string_from(\"cd\"), 6i64))\n    let _ = s.len\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &conflict);
    assert!(!ok, "切片视图活时 vec_push 必须报冲突");
    assert!(
        stderr.contains("E-BORROW-CONFLICT") && stderr.contains("`v`"),
        "借用冲突诊断不对：{stderr}"
    );

    // ⑤ 共享视图写字段 → E-ASSIGN-IMMUTABLE（`不能通过 &T 写`）；可变视图 `ms[0].n = 11` 正例已覆盖
    let shared_write = source(
        "nc_slice_shared_write.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"ab\"), 5i64))\n    let s: &[S] = &v[0..1]\n    s[0].n = 1i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &shared_write);
    assert!(!ok, "共享切片视图写字段必须报错");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE") && stderr.contains("不能通过 `&T` 写"),
        "共享视图写诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R7（GAP-03）：`Vec<S>` 非 Copy 元素**整体写/字段写**——`v[0] = S(...)`、`v[i] = S(...)`（动态下标）、
/// `v[0].n = 10`、`v[0].t = string_from(...)`、循环内 `v[1] = S(...)` 每轮覆盖；旧值由 lowering
/// `drop_old_for_assign` 通用 Drop-place 析构（MIR：`drop(_1.ptr.*[…])` / `drop(_1.ptr.*[…].t)`）；
/// 拒绝：非 Copy 值搬出（`v[0] = v[1]`/`v[0] = v[0]` → E-UNSUPPORTED）、共享借用活时写/整体赋（E-BORROW-CONFLICT）、
/// 类型不符（E-TYPE-MISMATCH）、不可变 Vec（E-ASSIGN-IMMUTABLE）。`--run` 期望 21（10+2+5+4）。
#[test]
fn vec_noncopy_element_assign_drops_old() {
    let home = target_home("vec-noncopy-assign");
    let ok = source(
        "vec_noncopy_assign_old.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nstruct S {\n    t: String,\n    n: i64,\n}\n\nfn main() i64 {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"a\"), 1i64))\n    vec_push(v, S(string_from(\"bb\"), 2i64))\n    v[0] = S(string_from(\"xyz\"), 6i64)\n    let i: usize = 1usize\n    v[i] = S(string_from(\"pqrs\"), 7i64)\n    v[0].n = 10i64\n    v[0].t = string_from(\"hello\")\n    let mut k: usize = 0usize\n    while k < 3usize {\n        v[1] = S(string_from(\"loop\"), k as i64)\n        k = k + 1usize\n    }\n    let s1: &str = (&v[0].t) as &str\n    let s2: &str = (&v[1].t) as &str\n    return v[0].n + v[1].n + s1.len as i64 + s2.len as i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(21),
        "非 Copy 元素整体写/字段写应返回 21（10+2+5+4）：{out}{err}"
    );
    let (mc, mir, me) = run_in(&home, &["--emit-mir", ok.to_str().expect("utf8")]);
    assert_eq!(mc, Some(0), "emit-mir 应成功：{me}");
    let elem_drops = mir.matches("drop(_1.ptr.*[").count();
    assert!(
        elem_drops >= 4,
        "旧元素/旧字段应按 Drop-place 析构（期望 ≥4 处 `drop(_1.ptr.*[…])`：v[0]/v[i]/v[0].t/循环 v[1]）：{elem_drops}\n{mir}"
    );
    assert!(
        mir.contains(".t)"),
        "`v[0].t = new` 应先 `drop(_1.ptr.*[…].t)`：\n{mir}"
    );

    // ① 2027-01-02 OQ-U-09：RHS `v[i]` 的 owned 元素 move-out（墓碑）已支持——
    // `v[0] = v[1]` 与 `v[0] = v[0]` 在 --check 期接受（运行期语义见 foreach_ownership；
    // 自赋值先移出再写死槽 → 运行期 panic，定义失败）。
    for (name, body) in [
        (
            "nc_assign_from_elem.man",
            "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"a\"), 1i64))\n    vec_push(v, S(string_from(\"b\"), 2i64))\n    v[0] = v[1]\n}\n",
        ),
        (
            "nc_assign_self.man",
            "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"a\"), 1i64))\n    v[0] = v[0]\n}\n",
        ),
    ] {
        let with_hdr = format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}");
        let src = source(name, &with_hdr);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(
            ok,
            "{name} 的 RHS `v[i]` owned move-out 应通过 --check：{stderr}"
        );
    }

    // ② 共享借用活时整体赋/字段写 → E-BORROW-CONFLICT（防悬垂/别名）
    for (name, body) in [
        (
            "nc_assign_while_shared.man",
            "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"a\"), 1i64))\n    let r: &S = &v[0]\n    v[0] = S(string_from(\"bb\"), 2i64)\n    let _ = r.n\n}\n",
        ),
        (
            "nc_field_write_while_shared.man",
            "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    vec_push(v, S(string_from(\"a\"), 1i64))\n    let r: &S = &v[0]\n    v[0].n = 9i64\n    let _ = r.n\n}\n",
        ),
    ] {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT"),
            "{name} 诊断不对：{stderr}"
        );
    }

    // ③ 类型不符 / 不可变 Vec
    let bad_ty = source(
        "nc_assign_bad_ty.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let mut v: Vec<S> = vec_new()\n    v[0] = 5i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_ty);
    assert!(!ok, "`v[0] = 5i64` 应报类型不符");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("赋值的右值"),
        "类型不符诊断不对：{stderr}"
    );
    let immut = source(
        "nc_assign_immut.man",
        "struct S {\n    t: String,\n    n: i64,\n}\nfn f() {\n    let v: Vec<S> = vec_new()\n    v[0] = S(string_from(\"a\"), 1i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &immut);
    assert!(!ok, "不可变 Vec 写元素应报错");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE"),
        "不可变 Vec 诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R9（GL-11c/GAP-03）：**`&`/`&mut`/`Box` 链作 Vec/String/HashMap 内建接收者自动逐层解引用**——
/// `r: &mut Vec<T>` → `vec_push(r,..)/vec_len(r)/vec_get(r,..)`；`rr: &mut &mut Vec<T>` → `vec_push(*rr,..)`；
/// `r: &mut Box<Vec<T>>` → `vec_push(br,..)`；`sr: &mut String` → `string_push_str(sr,..)/string_len(sr)`；
/// `mr: &mut HashMap` → `hashmap_insert(mr,..)/hashmap_get(mr,..)/hashmap_len(mr)`；`&Vec`/`&String`/`&HashMap`
/// 只读内建可用（`vec_len(r2)`/`string_len(sr2)`/`hashmap_get(r3,..)`）；写内建经 `&` 仍拒
/// （`E-TYPE-MISMATCH`「第一参必须是可变地点」）。与显式 `vec_push(*r, x)` 同形。`--run` 期望 162。
#[test]
fn builtin_chain_receivers_auto_deref() {
    let home = target_home("builtin-ref-recv");
    let ok = source(
        "builtin_ref_recv.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let mut r: &mut Vec<i64> = &mut v\n    vec_push(r, 1i64)\n    vec_push(r, 2i64)\n    vec_push(r, 3i64)\n    let a = vec_len(r) as i64\n    let b = vec_get(r, 1usize)\n    let mut rr: &mut &mut Vec<i64> = &mut r\n    vec_push(*rr, 4i64)\n    let d = vec_len(v) as i64\n    let mut s = string_from(\"ab\")\n    let mut sr: &mut String = &mut s\n    string_push_str(sr, \"cde\")\n    let e = string_len(sr) as i64\n    let sr2: &String = &s\n    let e2 = string_len(sr2) as i64\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    let mut mr: &mut HashMap<i64, i64> = &mut m\n    hashmap_insert(mr, 7i64, 70i64)\n    let g = hashmap_get(mr, 7i64)\n    let h = hashmap_len(mr) as i64\n    let r3: &HashMap<i64, i64> = &m\n    let g2 = hashmap_get(r3, 7i64)\n    let mut bv: Vec<i64> = vec_new()\n    let mut br: &mut Box<Vec<i64>> = &mut box_new(bv)\n    vec_push(br, 9i64)\n    let k = vec_len(*br) as i64\n    let mut v2: Vec<i64> = vec_new()\n    vec_push(v2, 5i64)\n    let r2: &Vec<i64> = &v2\n    let l = vec_len(r2) as i64\n    return a + b + d + e + e2 + g + g2 + h + k + l\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(162),
        "内建引用/Box 链接收者自动解引用应返回 162（3+2+4+5+5+70+70+1+1+1）：{out}{err}"
    );

    // 经 `&` 写内建接收者 → E-TYPE-MISMATCH「第一参必须是可变地点」
    let shared_cases = [
        (
            "ref_recv_vec_push.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let r: &Vec<i64> = &v\n    vec_push(r, 1i64)\n}\n",
            "要修改这个 Vec",
            "Vec",
        ),
        (
            "ref_recv_string_push.man",
            "fn f() {\n    let mut s = string_from(\"a\")\n    let r: &String = &s\n    string_push_str(r, \"b\")\n}\n",
            "要修改字符串",
            "String",
        ),
        (
            "ref_recv_hashmap_insert.man",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    let r: &HashMap<i64, i64> = &m\n    hashmap_insert(r, 1i64, 2i64)\n}\n",
            "要修改 HashMap",
            "HashMap",
        ),
    ];
    for (name, body, needle, _ty) in shared_cases {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 经 & 写内建接收者必须报错");
        assert!(
            stderr.contains("E-TYPE-MISMATCH")
                && stderr.contains(needle)
                && stderr.contains("第一参必须是可变地点"),
            "{name} 诊断不对：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R10（GAP-03）：**`match &e` / `match &mut e`（enum 引用 scrutinee）与 `match &x`（标量引用）自动解一层**——
/// 只读 tag/值：unit 变体/`_`/`E::B(_)` 无载荷绑定模式（`&e` 不改原值、`&mut e` 后可再赋值）；`&i64`/`&mut i64`
/// 字面量模式 + `_`、`&bool` 字面量 + `_`；enum 含 owned 载荷时 `match &o { O::S(_) => .. }` 不搬走、之后可 `match o`
/// 按值取载荷。**owned 载荷绑定**（`O::S(s)`）：全共享引用层（`&o`/`&&o`）自 GL-11c R12 起绑定为 `&T`（不搬原 enum）；
/// 含 `&mut` 层的引用 scrutinee 仍拒绝（`E-UNSUPPORTED`）；Copy/纯数据载荷绑定自 B5-R11 起按值拷贝允许，
/// 见 `match_ref_payload_copy_and_multilayer`；`match *m`/`match m` 既有）。
/// `--run` 期望 137（2+10+5+7+9+1+100+3）。
#[test]
fn match_ref_scrutinee_unit_and_scalar() {
    let home = target_home("match-ref-scrut");
    let ok = source(
        "match_ref_scrut.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nenum E {\n    A,\n    B(i64),\n    C,\n}\n\nenum O {\n    Nil,\n    S(String),\n}\n\nfn main() i64 {\n    let e: E = E::B(5i64)\n    let a = match &e { E::A => 1i64, E::B(_) => 2i64, E::C => 3i64 }\n    let mut e2: E = E::A\n    let b = match &mut e2 { E::A => 10i64, E::B(_) => 20i64, E::C => 30i64 }\n    e2 = E::C\n    let b2 = match &e2 { E::C => 5i64, _ => 0i64 }\n    let mut x: i64 = 5i64\n    let c = match &x { 5i64 => 7i64, _ => 0i64 }\n    let d = match &mut x { 5i64 => 9i64, _ => 0i64 }\n    let t: bool = true\n    let f = match &t { true => 1i64, _ => 0i64 }\n    let o: O = O::S(string_from(\"abc\"))\n    let g = match &o { O::Nil => 0i64, O::S(_) => 100i64 }\n    let h = match o { O::Nil => 0i64, O::S(s) => string_len(s) as i64 }\n    return a + b + b2 + c + d + f + g + h\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(137),
        "引用 scrutinee match 应返回 137（2+10+5+7+9+1+100+3）：{out}{err}"
    );

    // ① 引用 scrutinee 的 **owned** 载荷绑定：
    //   - 全共享引用层（`&o`）自 GL-11c R12 起允许，绑定为 `&T`（s: &String），不搬原 enum；
    //   - 含 `&mut` 层的引用 scrutinee 仍 E-UNSUPPORTED。
    let shared_ok = source(
        "ref_match_shared_owned_bind.man",
        "enum O {\n    Nil,\n    S(String),\n}\nfn main() i64 {\n    let o: O = O::S(string_from(\"ab\"))\n    let v = match &o { O::Nil => 0i64, O::S(s) => string_len(s) as i64 }\n    return v\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &shared_ok);
    assert!(ok, "共享引用 owned 载荷绑定应允许（s: &String）：{stderr}");
    let (code, out, err) = run_in(&home, &["--run", shared_ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(2),
        "共享引用 owned 载荷绑定应读到长度 2：{out}{err}"
    );
    let mut_src = source(
        "ref_match_mut_owned_bind.man",
        "enum O {\n    Nil,\n    S(String),\n}\nfn f() i64 {\n    let mut o: O = O::S(string_from(\"ab\"))\n    let v = match &mut o { O::Nil => 0i64, O::S(s) => string_len(s) as i64 }\n    return v\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &mut_src);
    assert!(!ok, "ref_match_mut_owned_bind 必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED")
            && stderr.contains("引用 `match` 的 owned 载荷绑定暂不支持"),
        "ref_match_mut_owned_bind 诊断不对：{stderr}"
    );

    // ② 引用 scrutinee 的穷尽性仍按内层 enum 检查：缺 C → E-MATCH-NON-EXHAUSTIVE
    let non_exh = source(
        "ref_match_nonexh.man",
        "enum E {\n    A,\n    B(i64),\n    C,\n}\nfn f() i64 {\n    let e: E = E::A\n    return match &e { E::A => 1i64, E::B(_) => 2i64 }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &non_exh);
    assert!(!ok, "&e 缺分支必须报穷尽性");
    assert!(
        stderr.contains("E-MATCH-NON-EXHAUSTIVE") && stderr.contains("C"),
        "穷尽性诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R11（GAP-03）：引用 scrubinee `match` 增强—— ① **Copy/纯数据载荷绑定按值拷贝**：`match &e { E::B(v) => v + 1 }`、
/// `match &mut e { E::B(v) => v * 2 }`（不搬走、不写回；owned 载荷绑定仍拒，R10 测试覆盖）；② **任意层引用**（≤8 层）：
/// `match & &e`、`rr: &mut &mut E` 直接 `match rr`、`match &rr`（3 层）与 `match & &x`（`&&i64`）逐层 Deref 读 tag/值。
/// 测试用 `& &`/`&mut &mut`（`&&` 表达式是逻辑与 token，需空格）。`--run` 期望 153（6+10+100+1000+10+1+50=1177 → 1177 % 256=153）。
#[test]
fn match_ref_payload_copy_and_multilayer() {
    let home = target_home("match-ref-r11");
    let ok = source(
        "match_ref_r11.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nenum E {\n    A,\n    B(i64),\n    C,\n}\n\nenum O {\n    Nil,\n    S(String),\n}\n\nfn main() i64 {\n    let e: E = E::B(5i64)\n    let a = match &e { E::A => 1i64, E::B(v) => v + 1i64, E::C => 3i64 }\n    let mut e2: E = E::A\n    let b = match &mut e2 { E::A => 10i64, E::B(v) => v * 2i64, E::C => 30i64 }\n    let mut x: i64 = 7i64\n    let c = match & &x { 7i64 => 100i64, _ => 0i64 }\n    let mut e3: E = E::C\n    let d = match & &e3 { E::C => 1000i64, _ => 0i64 }\n    let mut r3: &mut E = &mut e3\n    let rr3: &mut &mut E = &mut r3\n    let d2 = match rr3 { E::C => 10i64, _ => 0i64 }\n    let d3 = match &rr3 { E::C => 1i64, _ => 0i64 }\n    let o: O = O::S(string_from(\"ab\"))\n    let g = match &o { O::Nil => 0i64, O::S(_) => 50i64 }\n    return a + b + c + d + d2 + d3 + g\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(153),
        "引用 match Copy 载荷绑定/多层引用应返回 153（1177 % 256）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 2027-01-03 GL-11c R12：引用 scrutinee 的 owned 载荷绑定为 `&T`（全共享引用层）——
/// `match &o { O::S(s) => ... }` 中 `s: &String`，不搬原 enum；`&&o` 同样支持；
/// 共享引用绑定存活期间写被借根 → E-BORROW-CONFLICT；`&mut` 层仍 E-UNSUPPORTED（见上）。
#[test]
fn match_ref_shared_owned_bind_as_ref() {
    let home = target_home("match-ref-owned-ref");
    let ok = source(
        "match_ref_owned_ref.man",
        "enum O {\n    Nil,\n    S(String),\n}\nfn main() i64 {\n    let o: O = O::S(string_from(\"ab\"))\n    let mut n: i64 = 0i64\n    match &o { O::Nil => { return 1i64 }, O::S(v) => { let rv: &String = v\n        n = string_len(rv) as i64 } }\n    let r: &O = &o\n    match &r { O::Nil => { return 2i64 }, O::S(w) => { let rw: &String = w\n        n = n + string_len(rw) as i64 } }\n    let h = match o { O::Nil => 0i64, O::S(s) => string_len(s) as i64 }\n    return n + h\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(6),
        "共享引用 owned 绑定应可读 &T 且不消费原 enum（2+2+2=6）：{out}{err}"
    );

    // 绑定 v: &String 存活期间写被借根 → E-BORROW-CONFLICT
    let conflict = source(
        "match_ref_owned_ref_conflict.man",
        "enum O {\n    Nil,\n    S(String),\n}\nfn main() i64 {\n    let mut o: O = O::S(string_from(\"ab\"))\n    match &o { O::Nil => {}, O::S(v) => { o = O::S(string_from(\"x\"))\n        if string_len(v) != 2usize { return 1i64 } } }\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &conflict);
    assert!(!ok, "共享引用绑定存活期间写被借根必须报错");
    assert!(
        stderr.contains("E-BORROW-CONFLICT"),
        "应报 E-BORROW-CONFLICT：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R12（GAP-03/GL-11c）：**unsized/重借用隐式强转补齐到 `let`/赋值/match 分支位置**（与实参/方法实参/数组字面量一致）——
/// `let s: &[i64] = &a`（`&[T;N]`→`&[T]`）、`let t: &str = &x`（`&String`→`&str`）、`s = &a`、`t = &x`、
/// `match c { true => &a, _ => &b }`（期望 `&[T]`）/`match c { true => &x, _ => &y }`（期望 `&str`）、
/// 无期望 `let m = match ..` 后 `let s: &[i64] = m`（整体强转）、`let s: &mut [i64] = &mut a`、`let t: &mut str = &mut x`。
/// 负例：元素类型不符（`&[i32] = &a`）/共享到可变（`&mut [i64] = &a`）/String→slice、match 分支类型不符仍 `E-TYPE-MISMATCH`。
/// `--run` 期望 20（3+1+2+1+1+1+1+9+1）。
#[test]
fn unsized_coercions_let_assign_match() {
    let home = target_home("unsized-coerce-pos");
    let ok = source(
        "unsized_coerce_pos.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let a = [1i64, 2i64]\n    let s: &[i64] = &a\n    let c0 = s[0] + s[1]\n    let x = string_from(\"ab\")\n    let y = string_from(\"cd\")\n    let t: &str = &x\n    let c1 = match str_eq(t, \"ab\") { true => 1i64, _ => 0i64 }\n    let b = [3i64, 4i64]\n    let mut ms: &[i64] = &b\n    ms = &a\n    let c2 = ms[1]\n    let mut ts: &str = \"hi\"\n    ts = &x\n    let c3 = match str_eq(ts, \"ab\") { true => 1i64, _ => 0i64 }\n    let s4: &[i64] = match true { true => &a, _ => &b }\n    let c4 = s4[0]\n    let m = match true { true => &a, _ => &b }\n    let s5: &[i64] = m\n    let c5 = s5[0]\n    let s6: &str = match true { true => &x, _ => &y }\n    let c6 = match str_eq(s6, \"ab\") { true => 1i64, _ => 0i64 }\n    let mut am = [1i64, 2i64]\n    let s7: &mut [i64] = &mut am\n    s7[0] = 9i64\n    let c7 = am[0]\n    let mut z = string_from(\"ab\")\n    let tz: &mut str = &mut z\n    let c8 = match str_eq(tz, \"ab\") { true => 1i64, _ => 0i64 }\n    return c0 + c1 + c2 + c3 + c4 + c5 + c6 + c7 + c8\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(20),
        "unsized/重借用强转在 let/赋值/match 位置应返回 20（3+1+2+1+1+1+1+9+1）：{out}{err}"
    );

    // 负例：不适用的强转仍报 E-TYPE-MISMATCH
    let negatives = [
        (
            "unsized_neg_elem.man",
            "fn f() i64 {\n    let a = [1i64, 2i64]\n    let s: &[i32] = &a\n    return 0i64\n}\n",
            "初始值",
        ),
        (
            "unsized_neg_mut.man",
            "fn f() i64 {\n    let a = [1i64, 2i64]\n    let s: &mut [i64] = &a\n    return 0i64\n}\n",
            "初始值",
        ),
        (
            "unsized_neg_str_from_vec.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let t: &str = &v\n    return 0i64\n}\n",
            "初始值",
        ),
        (
            "unsized_neg_assign.man",
            "fn f() i64 {\n    let b = [3i64, 4i64]\n    let x = string_from(\"ab\")\n    let mut s: &[i64] = &b\n    s = &x\n    return 0i64\n}\n",
            "赋值的右值",
        ),
        (
            "unsized_neg_match_arm.man",
            "fn f() i64 {\n    let a = [1i64, 2i64]\n    let x = string_from(\"ab\")\n    let s: &[i64] = match true { true => &a, _ => &x }\n    return 0i64\n}\n",
            "match 分支的返回值",
        ),
    ];
    for (name, body, where_txt) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains("E-TYPE-MISMATCH") && stderr.contains(where_txt),
            "{name} 诊断不对：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R13（GL-11c/GAP-03）：**`&Vec<T>` → `&[T]` / `&mut Vec<T>` → `&mut [T]` unsizing 强转**（与 `&[T;N]`→`&[T]` 同一套位置）——
/// 实参 `sum2(&v)`/`bump(&mut v4)`、方法实参 `w.add(&v6)`、`let s: &[i64] = &v`、`let ms: &mut [i64] = &mut v3`（写穿）、
/// 赋值 `ss = &a`（`ss: &[i64]`）、`match` 分支（期望 `&[i64]`）、`&mut Vec`→`&[T]`（共享借用：`sum1(&mut v5)`）。
/// 负例：元素类型不符（`&[i32]` 实参）、共享→可变（`let s: &mut [i64] = &v`）、`&Vec` 不转 `&str`、赋值/分支不符 → `E-TYPE-MISMATCH`。
/// `--run` 期望 40（1+3+2+11+1+1+4+17）。
#[test]
fn vec_slice_coercion_positions() {
    let home = target_home("vec-slice-coerce");
    let ok = source(
        "vec_slice_coerce.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn sum2(s: &[i64]) i64 {\n    return s[0] + s[1]\n}\n\nfn sum1(s: &[i64]) i64 {\n    return s[0]\n}\n\nfn bump(s: &mut [i64]) {\n    s[0] = s[0] + 10i64\n}\n\nstruct W {\n    n: i64,\n}\n\nimpl W {\n    fn add(&self, s: &[i64]) i64 {\n        return s[0] + self.n\n    }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let s: &[i64] = &v\n    let c0 = s[0]\n    let mut v2: Vec<i64> = vec_new()\n    vec_push(v2, 1i64)\n    vec_push(v2, 2i64)\n    let c1 = sum2(&v2)\n    let mut v3: Vec<i64> = vec_new()\n    vec_push(v3, 0i64)\n    let ms: &mut [i64] = &mut v3\n    ms[0] = 2i64\n    let c2 = vec_get(v3, 0usize)\n    let mut v4: Vec<i64> = vec_new()\n    vec_push(v4, 1i64)\n    bump(&mut v4)\n    let c3 = vec_get(v4, 0usize)\n    let mut a: Vec<i64> = vec_new()\n    let mut b: Vec<i64> = vec_new()\n    vec_push(a, 1i64)\n    vec_push(b, 2i64)\n    let mut ss: &[i64] = &b\n    ss = &a\n    let c4 = ss[0]\n    let c5 = match true { true => s[0], _ => 0i64 }\n    let mut v5: Vec<i64> = vec_new()\n    vec_push(v5, 3i64)\n    let c6 = sum1(&mut v5) + s[0]\n    let mut v6: Vec<i64> = vec_new()\n    vec_push(v6, 7i64)\n    let w = W(10i64)\n    let c7 = w.add(&v6)\n    return c0 + c1 + c2 + c3 + c4 + c5 + c6 + c7\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(40),
        "Vec→slice 强转应返回 40（1+3+2+11+1+1+4+17）：{out}{err}"
    );

    let negatives = [
        (
            "vec_slice_neg_elem.man",
            "fn sum(s: &[i32]) i64 {\n    return 0i64\n}\nfn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    return sum(&v)\n}\n",
            "实参",
        ),
        (
            "vec_slice_neg_mut.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let s: &mut [i64] = &v\n    return 0i64\n}\n",
            "初始值",
        ),
        (
            "vec_slice_neg_str.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let t: &str = &v\n    return 0i64\n}\n",
            "初始值",
        ),
        (
            "vec_slice_neg_assign.man",
            "fn f() i64 {\n    let mut a: Vec<i64> = vec_new()\n    let x = string_from(\"ab\")\n    let mut s: &[i64] = &a\n    s = &x\n    return 0i64\n}\n",
            "赋值的右值",
        ),
        (
            "vec_slice_neg_match.man",
            "fn f() i64 {\n    let mut a: Vec<i64> = vec_new()\n    let x = string_from(\"ab\")\n    let s: &[i64] = match true { true => &a, _ => &x }\n    return 0i64\n}\n",
            "match 分支的返回值",
        ),
    ];
    for (name, body, where_txt) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains("E-TYPE-MISMATCH") && stderr.contains(where_txt),
            "{name} 诊断不对：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R14（GAP-03）：**unsized 胖指针共享重借用**——`&mut [T]`→`&[T]`、`&mut str`→`&str`（与显式 `as` 同形
/// 的 Ref→Ref bitcast；不走 `&*`，避免胖指针地点 `ref _n.*` len 语义错）。覆盖：`let s: &[i64] = ms`、
/// 实参 `sum(ms)`、`let s2: &[i64] = match true { true => ms, _ => s }`、赋值 `t = ms`、`let s3: &[i64] = &mut q[1..3]`、
/// 实参 `sum(&mut q[0..2])`；`&mut str`→`&str` 的 let/实参/赋值；`ms` 经 `&[i64]` 视图后仍可读（c0+c3）。
/// 负例：元素不符（`&[i32] = ms`）、`&mut [i64]` 不转 `&str`、赋值类型不符 → `E-TYPE-MISMATCH`。
/// `--run` 期望 20（3+3+1+2+5+3+1+1+1）。
#[test]
fn mut_ref_unsized_shared_reborrow() {
    let home = target_home("mut-ref-unsized");
    let ok = source(
        "mut_ref_unsized.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn sum(s: &[i64]) i64 {\n    return s[0] + s[1]\n}\n\nfn eq(t: &str) i64 {\n    if str_eq(t, \"ab\") {\n        return 1i64\n    }\n    return 0i64\n}\n\nfn main() i64 {\n    let mut a = [1i64, 2i64, 3i64]\n    let ms: &mut [i64] = &mut a\n    let s: &[i64] = ms\n    let c0 = s[0] + s[1]\n    let c1 = sum(ms)\n    let s2: &[i64] = match true { true => ms, _ => s }\n    let c2 = s2[0]\n    let mut b = [7i64, 8i64]\n    let mb: &mut [i64] = &mut b\n    let mut t: &[i64] = mb\n    t = ms\n    let c3 = t[1]\n    let mut q = [1i64, 2i64, 3i64]\n    let s3: &[i64] = &mut q[1..3]\n    let c4 = s3[0] + s3[1]\n    let c5 = sum(&mut q[0..2])\n    let mut x = string_from(\"ab\")\n    let mstr: &mut str = &mut x\n    let ts: &str = mstr\n    let c6 = match str_eq(ts, \"ab\") { true => 1i64, _ => 0i64 }\n    let c7 = eq(mstr)\n    let mut y = string_from(\"cd\")\n    let my: &mut str = &mut y\n    let mut t2: &str = my\n    t2 = mstr\n    let c8 = match str_eq(t2, \"ab\") { true => 1i64, _ => 0i64 }\n    return c0 + c1 + c2 + c3 + c4 + c5 + c6 + c7 + c8\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(20),
        "unsized &mut→& 共享重借用应返回 20（3+3+1+2+5+3+1+1+1）：{out}{err}"
    );

    let negatives = [
        (
            "unsized_reborrow_neg_elem.man",
            "fn f() i64 {\n    let mut a = [1i64, 2i64]\n    let ms: &mut [i64] = &mut a\n    let s: &[i32] = ms\n    return 0i64\n}\n",
            "初始值",
        ),
        (
            "unsized_reborrow_neg_str.man",
            "fn f() i64 {\n    let mut a = [1i64, 2i64]\n    let ms: &mut [i64] = &mut a\n    let t: &str = ms\n    return 0i64\n}\n",
            "初始值",
        ),
        (
            "unsized_reborrow_neg_assign.man",
            "fn f() i64 {\n    let mut a = [1i64, 2i64]\n    let b = [3i32, 4i32]\n    let ms: &mut [i64] = &mut a\n    let mut t = &b as &[i32]\n    t = ms\n    return 0i64\n}\n",
            "赋值的右值",
        ),
    ];
    for (name, body, where_txt) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains("E-TYPE-MISMATCH") && stderr.contains(where_txt),
            "{name} 诊断不对：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R15（GL-11c）：**`hashmap_entries(m) -> Vec<(i64, i64)>` 键值对快照**（只读；分配；顺序未定义）——
/// 配 `for (k, v) in hashmap_entries(m)` 迭代（元组解构）；只含 `state==1` 活项（**跳过空槽与墓碑**：
/// insert 1/2/3 → remove 2 → 快照只含 1、3）；空表返回空 Vec（len 0、不分配）；`&HashMap`/`&mut HashMap`
/// 局部经自动解引用接收（`hashmap_entries(r)`）；快照独立于后续表变更（复制出 owned Vec）。
/// 负例：元数（`E-CALL-ARITY`）、非 HashMap 实参、`&m` 直接实参（非 place 解引用）、结果类型不符 → 诊断。
/// `--run` 期望 242（498 % 256 = 2+440+55+1+0）。
#[test]
fn hashmap_entries_snapshot_run() {
    let home = target_home("hashmap-entries");
    let ok = source(
        "hashmap_entries.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut m: HashMap<i64, i64> = hashmap_new()\n    hashmap_insert(m, 1i64, 10i64)\n    hashmap_insert(m, 2i64, 20i64)\n    hashmap_insert(m, 3i64, 30i64)\n    let _r = hashmap_remove(m, 2i64)\n    let e: Vec<(i64, i64)> = hashmap_entries(m)\n    let n = vec_len(e) as i64\n    let mut sum = 0i64\n    for (k, v) in e {\n        sum = sum + k * 100i64 + v\n    }\n    let mut m2: HashMap<i64, i64> = hashmap_new()\n    hashmap_insert(m2, 5i64, 50i64)\n    let r: &HashMap<i64, i64> = &m2\n    let e2: Vec<(i64, i64)> = hashmap_entries(r)\n    let mut sum2 = 0i64\n    for (k, v) in e2 {\n        sum2 = sum2 + k + v\n    }\n    let mut m3: HashMap<i64, i64> = hashmap_new()\n    hashmap_insert(m3, 7i64, 70i64)\n    let mr: &mut HashMap<i64, i64> = &mut m3\n    let e3: Vec<(i64, i64)> = hashmap_entries(mr)\n    let n3 = vec_len(e3) as i64\n    let m4: HashMap<i64, i64> = hashmap_new()\n    let e0: Vec<(i64, i64)> = hashmap_entries(m4)\n    let z = vec_len(e0) as i64\n    return n + sum + sum2 + n3 + z\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(242),
        "hashmap_entries 快照应返回 242（498 % 256）：{out}{err}"
    );

    let negatives: &[(&str, &str, &str)] = &[
        (
            "hashmap_entries_arity.man",
            "fn f() i64 {\n    let e = hashmap_entries()\n    return 0i64\n}\n",
            "E-CALL-ARITY",
        ),
        (
            "hashmap_entries_notmap.man",
            "fn f() i64 {\n    let x: i64 = 1i64\n    let e = hashmap_entries(x)\n    return 0i64\n}\n",
            "第一个参数必须是 `HashMap<i64, i64>`",
        ),
        (
            "hashmap_entries_refarg.man",
            "fn f() i64 {\n    let m: HashMap<i64, i64> = hashmap_new()\n    let e: Vec<(i64, i64)> = hashmap_entries(&m)\n    return 0i64\n}\n",
            "这里是 `&HashMap<i64, i64>`",
        ),
        (
            "hashmap_entries_expected.man",
            "fn f() i64 {\n    let m: HashMap<i64, i64> = hashmap_new()\n    let e: Vec<i64> = hashmap_entries(m)\n    return 0i64\n}\n",
            "`hashmap_entries` 的结果",
        ),
    ];
    for (name, body, needle) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains(needle)
                && (stderr.contains("E-TYPE-MISMATCH") || stderr.contains("E-CALL-ARITY")),
            "{name} 诊断不对（期望 {needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R16（GL-11c）：**`vec_extend(v, xs)` 批量追加**（`xs` 为 `&[T]`：可传 `&[..]` 数组字面量、`&arr`、`&Vec`、
/// `&mut Vec`、切片视图、空 Vec；`coerce_ref_to_slice` 统一强转；元素 Copy/纯数据 → 逐个 push 复制）。
/// 源码目标 `&v`（自扩展）与增长迁移：`vec_extend(v, &v)` 由 helper 重定位源指针（旧缓冲元素先复制到新缓冲、
/// 源指针按偏移重定位）→ 结果 = 先快照再追加（`[1,2]` → `[1,2,1,2]`），增长（cap=4→8）后读回正确；
/// 纯数据结构体 `Vec<P>` 自扩展同理。**仍拒**：非 Copy 元素（`E-UNSUPPORTED`）、不可变目标、元数、源类型不符、
/// 别名自扩展（`let s: &[i64] = &v; vec_extend(v, s)` → `E-BORROW-CONFLICT`，`s` 持有 `v` 借用）。
/// `--run` 期望 28（sum 20 + n 4 + ps[3].y 4）。
#[test]
fn vec_extend_copy_runs_and_borrows() {
    let home = target_home("vec-extend");
    let ok = source(
        "vec_extend.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nstruct P {\n    x: i64,\n    y: i64,\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_extend(v, &[1i64, 2i64])\n    let a = [3i64, 4i64]\n    vec_extend(v, &a)\n    vec_extend(v, &v)\n    let mut sum = 0i64\n    for x in v {\n        sum = sum + x\n    }\n    let mut ps: Vec<P> = vec_new()\n    let pa = [P(1i64, 2i64), P(3i64, 4i64)]\n    vec_extend(ps, &pa)\n    vec_extend(ps, &ps)\n    let n = vec_len(ps) as i64\n    return sum + n + vec_get(ps, 3usize).y\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(28),
        "vec_extend 应返回 28（sum 20 + n 4 + 4）：{out}{err}"
    );

    let negatives: &[(&str, &str, &str, &str)] = &[
        (
            "vec_extend_noncopy.man",
            "fn f() i64 {\n    let mut v: Vec<String> = vec_new()\n    let a = [string_from(\"a\")]\n    vec_extend(v, &a)\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "只支持 Copy/纯数据元素",
        ),
        (
            "vec_extend_immut.man",
            "fn f() i64 {\n    let v: Vec<i64> = vec_new()\n    let a = [1i64]\n    vec_extend(v, &a)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "第一参必须是可变地点",
        ),
        (
            "vec_extend_arity.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_extend(v)\n    return 0i64\n}\n",
            "E-CALL-ARITY",
            "需要 2 个参数",
        ),
        (
            "vec_extend_badsrc.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let a = [1i32, 2i32]\n    vec_extend(v, &a)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "vec_extend 的源切片",
        ),
        (
            "vec_extend_alias_self.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let s: &[i64] = &v\n    vec_extend(v, s)\n    return s[0]\n}\n",
            "E-BORROW-CONFLICT",
            "`v`",
        ),
    ];
    for (name, body, code_want, needle) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R16（GAP-03 修 R13 漏洞）：**`&Vec<T>`→`&[T]` 切片视图的借用事实挂在 `v` 上**（不再挂临时 `&Vec`）——
/// `let s: &[i64] = &v; vec_push(v, ..)` / `vec_set(v, ..)` 报 `E-BORROW-CONFLICT`（旧实现漏报：临时借用随语句
/// 释放 → 扩容后 `s` 悬垂）；`let ms: &mut [i64] = &mut v` 期间读/写 `v` 也冲突；NLL 释放后（最后一次使用后）
/// 再写/读允许（`s[0]` 后 `vec_push`；`ms[0] = 7` 后 `vec_get`）；`&Vec` 局部 `r` → `&[T]` 仍可用。
/// `--run` 期望 9（1+7+1）。
#[test]
fn vec_slice_view_borrow_loans() {
    let home = target_home("vec-slice-loans");
    let ok = source(
        "vec_slice_loans.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let s: &[i64] = &v\n    let c0 = s[0]\n    vec_push(v, 2i64)\n    let mut v2: Vec<i64> = vec_new()\n    vec_push(v2, 5i64)\n    let ms: &mut [i64] = &mut v2\n    ms[0] = 7i64\n    let c1 = vec_get(v2, 0usize)\n    let r: &Vec<i64> = &v\n    let t: &[i64] = r\n    let c2 = t[0]\n    return c0 + c1 + c2\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "切片视图借用/NLL 应返回 9（1+7+1）：{out}{err}"
    );

    let negatives: &[(&str, &str, &str)] = &[
        (
            "vec_slice_loan_push.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let s: &[i64] = &v\n    vec_push(v, 2i64)\n    return s[0]\n}\n",
            "`v`",
        ),
        (
            "vec_slice_loan_set.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let s: &[i64] = &v\n    vec_set(v, 0usize, 9i64)\n    return s[0]\n}\n",
            "`v`",
        ),
        (
            "vec_mut_slice_loan_push.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let ms: &mut [i64] = &mut v\n    vec_push(v, 2i64)\n    return ms[0]\n}\n",
            "`v`",
        ),
        (
            "vec_mut_slice_loan_read.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let ms: &mut [i64] = &mut v\n    let c = vec_get(v, 0usize)\n    return ms[0] + c\n}\n",
            "`v`",
        ),
    ];
    for (name, body, needle) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains(needle),
            "{name} 诊断不对（期望 E-BORROW-CONFLICT/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R18（GL-11c）：**`vec_binary_search(v, x) -> i64` 升序二分查找**（`vec_sort` 同序：整数按符号性、`char` 按码位、
/// `&str` 按字节序；`bool` 按 false<true；只读、O(log n)、不分配；返回某匹配下标或 -1）——正例：`Vec<i64>`（含负数，
/// sort 后查 7/-5/10/3 命中 2/0/3/-1 → 202）、`Vec<&str>`（2/0/-1 → 199）、`Vec<u64>`（200/5/6 → 209）、`Vec<char>`
/// （'b'/'a'/'z' → 99）、手动升序 `Vec<bool>`（false→0, true→1 → 1）、空 Vec（-1）、重复元素（返回某匹配下标 2）。
/// 负例：查找值类型不符（`E-TYPE-MISMATCH`）、非 Vec 首参、非 Copy 元素（`vec_binary_search` 只支持整数/bool/char/&str）、
/// 元数（`E-CALL-ARITY`）。`--run` 期望 199（711 % 256 = 202+199+209+99+1-1+2）。
#[test]
fn vec_binary_search_sorted_run() {
    let home = target_home("vec-bsearch");
    let ok = source(
        "vec_bsearch.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 10i64)\n    vec_push(v, -5i64)\n    vec_push(v, 7i64)\n    vec_push(v, 0i64)\n    vec_sort(v)\n    let a = vec_binary_search(v, 7i64) * 100i64 + vec_binary_search(v, -5i64) * 10i64 + vec_binary_search(v, 10i64) + vec_binary_search(v, 3i64)\n    let mut w: Vec<&str> = vec_new()\n    vec_push(w, \"pear\")\n    vec_push(w, \"apple\")\n    vec_push(w, \"fig\")\n    vec_push(w, \"banana\")\n    vec_sort(w)\n    let b = vec_binary_search(w, \"fig\") * 100i64 + vec_binary_search(w, \"apple\") * 10i64 + vec_binary_search(w, \"kiwi\")\n    let mut u: Vec<u64> = vec_new()\n    vec_push(u, 5u64)\n    vec_push(u, 1u64)\n    vec_push(u, 200u64)\n    vec_sort(u)\n    let c = vec_binary_search(u, 200u64) * 100i64 + vec_binary_search(u, 5u64) * 10i64 + vec_binary_search(u, 6u64)\n    let mut ch: Vec<char> = vec_new()\n    vec_push(ch, 'c')\n    vec_push(ch, 'a')\n    vec_push(ch, 'b')\n    vec_sort(ch)\n    let d = vec_binary_search(ch, 'b') * 100i64 + vec_binary_search(ch, 'a') * 10i64 + vec_binary_search(ch, 'z')\n    let mut bo: Vec<bool> = vec_new()\n    vec_push(bo, false)\n    vec_push(bo, true)\n    let e = vec_binary_search(bo, false) * 10i64 + vec_binary_search(bo, true)\n    let em: Vec<i64> = vec_new()\n    let f = vec_binary_search(em, 1i64)\n    let mut du: Vec<i64> = vec_new()\n    vec_push(du, 2i64)\n    vec_push(du, 2i64)\n    vec_push(du, 2i64)\n    vec_push(du, 2i64)\n    vec_sort(du)\n    let g = vec_binary_search(du, 2i64)\n    return a + b + c + d + e + f + g\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(199),
        "vec_binary_search 应返回 199（711 % 256）：{out}{err}"
    );

    let negatives: &[(&str, &str, &str, &str)] = &[
        (
            "vec_bsearch_badtype.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    return vec_binary_search(v, \"x\")\n}\n",
            "E-TYPE-MISMATCH",
            "vec_binary_search 的查找值需要 `i64`",
        ),
        (
            "vec_bsearch_notvec.man",
            "fn f() i64 {\n    let x: i64 = 1i64\n    return vec_binary_search(x, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "第一个参数必须是 `Vec<T>`",
        ),
        (
            "vec_bsearch_noncopy.man",
            "fn f() i64 {\n    let mut v: Vec<Box<i64>> = vec_new()\n    return vec_binary_search(v, box_new(1i64))\n}\n",
            "E-UNSUPPORTED",
            "只支持整数/浮点/`bool`/`char`/`&str`/`String` 元素",
        ),
        (
            "vec_bsearch_arity.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    return vec_binary_search(v)\n}\n",
            "E-CALL-ARITY",
            "需要 2 个参数",
        ),
    ];
    for (name, body, code_want, needle) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R19（GL-11c）：**`string_replace(s, from, to) -> String` 按字节全量替换**（不修改 `s`；分配新 String；
/// 空 `from` → 原样拷贝；空结果 → `{null,0,0}`；`&String`/`&mut String` 实参隐式转 `&str`；三次分配均由 Vec/String
/// Drop 释放）——正例：`"a-b-c"` 减号→加号（"a+b+c" 且 len 5）、空 from 拷贝（"a-b-c"）、删去 "b"（"a--c"）、
/// 多匹配 "banana" 的 "na"→"NA"（"baNANA"）、增长 "aaa" 的 "a"→"aa"（len 6）、非重叠 "aaaa" 的 "aa"→"X"（"XX"）、
/// `&String` 参数、无匹配原样、空源（len 0）。负例：元数、s/from/to 类型不符、返回类型不符 (`String` ≠ i64)。
/// `--run` 期望 10。
#[test]
fn string_replace_alloc_run() {
    let home = target_home("string-replace");
    let ok = source(
        "string_replace.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let s = string_from(\"a-b-c\")\n    let r = string_replace(&s, \"-\", \"+\")\n    let c1 = match str_eq(&r, \"a+b+c\") { true => 1i64, _ => 0i64 }\n    let c2 = match string_len(r) as i64 { 5i64 => 1i64, _ => 0i64 }\n    let t = string_replace(&s, \"\", \"x\")\n    let c3 = match str_eq(&t, \"a-b-c\") { true => 1i64, _ => 0i64 }\n    let u = string_replace(&s, \"b\", \"\")\n    let c4 = match str_eq(&u, \"a--c\") { true => 1i64, _ => 0i64 }\n    let w = string_replace(\"banana\", \"na\", \"NA\")\n    let c5 = match str_eq(&w, \"baNANA\") { true => 1i64, _ => 0i64 }\n    let x = string_replace(\"aaa\", \"a\", \"aa\")\n    let c6 = match string_len(x) as i64 { 6i64 => 1i64, _ => 0i64 }\n    let ov = string_replace(\"aaaa\", \"aa\", \"X\")\n    let c7 = match str_eq(&ov, \"XX\") { true => 1i64, _ => 0i64 }\n    let pat = string_from(\"-\")\n    let rep = string_from(\"+\")\n    let r2 = string_replace(&s, &pat, &rep)\n    let c8 = match str_eq(&r2, \"a+b+c\") { true => 1i64, _ => 0i64 }\n    let nm = string_replace(\"a-b-c\", \"zz\", \"y\")\n    let c9 = match str_eq(&nm, \"a-b-c\") { true => 1i64, _ => 0i64 }\n    let e = string_replace(\"\", \"a\", \"b\")\n    let c10 = match string_len(e) as i64 { 0i64 => 1i64, _ => 0i64 }\n    return c1 + c2 + c3 + c4 + c5 + c6 + c7 + c8 + c9 + c10\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(10),
        "string_replace 应返回 10（10 个场景各 1）：{out}{err}"
    );

    let negatives: &[(&str, &str, &str, &str)] = &[
        (
            "str_replace_arity.man",
            "fn f() i64 {\n    let x = string_replace(\"a\", \"b\")\n    return 0i64\n}\n",
            "E-CALL-ARITY",
            "`string_replace` 需要 3 个参数",
        ),
        (
            "str_replace_bads.man",
            "fn f() i64 {\n    let x = string_replace(1i64, \"a\", \"b\")\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "string_replace 的 s 参数需要 `&str`",
        ),
        (
            "str_replace_badfrom.man",
            "fn f() i64 {\n    let x = string_replace(\"a\", 2i64, \"b\")\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "string_replace 的 from 参数需要 `&str`",
        ),
        (
            "str_replace_badto.man",
            "fn f() i64 {\n    let x = string_replace(\"a\", \"b\", 3i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "string_replace 的 to 参数需要 `&str`",
        ),
        (
            "str_replace_ret.man",
            "fn f() i64 {\n    let x: i64 = string_replace(\"a\", \"b\", \"c\")\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `String`",
        ),
    ];
    for (name, body, code_want, needle) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R22（GL-11c）：**`string_reverse(s) -> String` 按 UTF-8 码位反转**（多字节字符不拆散；ASCII 不特殊分支；
/// 不修改 `s`；分配新 String 且字节数不变；空串 `{null,0,0}`；`&String`/`&mut String` 参数隐式转 `&str`）——
/// 正例：`"abc"`→`"cba"`；`"aé中"`（1+2+3 字节）→`"中éa"` 且 len 6；`"x🙂y"`（4 字节 emoji）→`"y🙂x"` 且 len 6；
/// `"abba"` 回文；空串 len 0；`string_from("hello")`→`"olleh"`。负例：元数、参数类型、返回类型 (`String` ≠ i64)。
/// `--run` 期望 8。
#[test]
fn string_reverse_utf8_run() {
    let home = target_home("string-reverse");
    let ok = source(
        "string_reverse.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let a = string_reverse(\"abc\")\n    let c1 = match str_eq(&a, \"cba\") { true => 1i64, _ => 0i64 }\n    let b = string_reverse(\"aé中\")\n    let c2 = match str_eq(&b, \"中éa\") { true => 1i64, _ => 0i64 }\n    let c3 = match string_len(b) as i64 { 6i64 => 1i64, _ => 0i64 }\n    let d = string_reverse(\"x🙂y\")\n    let c4 = match str_eq(&d, \"y🙂x\") { true => 1i64, _ => 0i64 }\n    let c5 = match string_len(d) as i64 { 6i64 => 1i64, _ => 0i64 }\n    let e = string_reverse(\"\")\n    let c6 = match string_len(e) as i64 { 0i64 => 1i64, _ => 0i64 }\n    let f = string_reverse(\"abba\")\n    let c7 = match str_eq(&f, \"abba\") { true => 1i64, _ => 0i64 }\n    let s = string_from(\"hello\")\n    let g = string_reverse(&s)\n    let c8 = match str_eq(&g, \"olleh\") { true => 1i64, _ => 0i64 }\n    return c1 + c2 + c3 + c4 + c5 + c6 + c7 + c8\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(8),
        "string_reverse 应返回 8（8 个场景各 1）：{out}{err}"
    );

    let negatives: &[(&str, &str, &str, &str)] = &[
        (
            "str_reverse_arity.man",
            "fn f() i64 {\n    let x = string_reverse()\n    return 0i64\n}\n",
            "E-CALL-ARITY",
            "`string_reverse` 需要 1 个参数",
        ),
        (
            "str_reverse_type.man",
            "fn f() i64 {\n    let x = string_reverse(1i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "string_reverse 的参数需要 `&str`",
        ),
        (
            "str_reverse_ret.man",
            "fn f() i64 {\n    let x: i64 = string_reverse(\"a\")\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `String`",
        ),
    ];
    for (name, body, code_want, needle) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R23（GAP-03 缺陷修复）：**引用复制传播借用事实 + 拒绝 `&mut` 直接复制**——
/// 旧实现把「直接瘦 Ref 局部拷贝 `let b = a`」排除在 pass-through 之外（`&T`/`&String`/`&E`/`&[T]`/`&str`），
/// 复制后对原值的写/移/重新赋值不报 → 悬垂；`&mut` 直接复制产生两个独占别名也不报。
/// 现：① 共享引用复制沿 `p → place` 传播事实（借用到 b 的最后一次使用，NLL）；② `let b = a`（源为裸 `&mut T`）
/// 或把裸 `&mut` 局部存进聚合字段（`HM(a)`）→ `E-BORROW-CONFLICT`「`&mut` 引用不能直接复制」；闭包 env 构造/
/// 胖引用 `{ptr,len}` 聚合（编译器内部）不受影响。
/// 正例（`--run` 期望 28 = 2+3+3+3+2+5+2+1+7）：`&String` 复制→读→随后重赋值；`&[i64]` 复制→读→随后 push；
/// `&mut *m` 重借用；`&mut→&` 共享（`let su: &Vec = mu`）→读→经 mu 写；`&E` 复制→match→随后重赋值；
/// 复制后未使用（NLL 允许）；结构体字段 `H(&vv)` 读→随后 push。
/// 负例：`&String` 复制后写 s；`&[i64]` 复制后 push；`&E` 复制后重赋值；`&mut Vec` 直接复制；`&mut [i64]` 直接复制；
/// `HM(a)` 存 &mut 字段 → 对应 `E-BORROW-CONFLICT`。
#[test]
fn ref_copy_borrow_propagation_run() {
    let home = target_home("ref-copy-r23");
    let ok = source(
        "ref_copy.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nenum E {\n    A,\n    S(String),\n}\n\nstruct H {\n    r: &Vec<i64>,\n}\n\nfn main() i64 {\n    let mut s: String = string_from(\"ab\")\n    let a: &String = &s\n    let b: &String = a\n    let n1 = string_len(b) as i64\n    s = string_from(\"xyz\")\n    let n2 = string_len(s) as i64\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let sl: &[i64] = &v\n    let sl2: &[i64] = sl\n    let n3 = sl2[0usize] + sl2[1usize]\n    vec_push(v, 3i64)\n    let n4 = vec_len(v) as i64\n    let mut w: Vec<i64> = vec_new()\n    vec_push(w, 10i64)\n    let m: &mut Vec<i64> = &mut w\n    let m2: &mut Vec<i64> = &mut *m\n    vec_push(m2, 20i64)\n    let n5 = vec_len(w) as i64\n    let mut u: Vec<i64> = vec_new()\n    vec_push(u, 5i64)\n    let mu: &mut Vec<i64> = &mut u\n    let su: &Vec<i64> = mu\n    let n6 = su[0usize]\n    vec_push(mu, 6i64)\n    let n7 = vec_len(u) as i64\n    let mut e: E = E::S(string_from(\"q\"))\n    let rr: &E = &e\n    let r2: &E = rr\n    let n8 = match r2 { E::A => 0i64, E::S(_) => 1i64 }\n    e = E::A\n    let mut t: String = string_from(\"k\")\n    let ta: &String = &t\n    let _tb: &String = ta\n    t = string_from(\"mm\")\n    let mut vv: Vec<i64> = vec_new()\n    vec_push(vv, 7i64)\n    let h: H = H(&vv)\n    let n9 = h.r[0usize]\n    vec_push(vv, 8i64)\n    return n1 + n2 + n3 + n4 + n5 + n6 + n7 + n8 + n9\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(28),
        "引用复制传播/重借用合法用例应返回 28（2+3+3+3+2+5+2+1+7）：{out}{err}"
    );

    let negatives: &[(&str, &str, &str, &str)] = &[
        (
            "refcopy_thin_write.man",
            "fn f() i64 {\n    let mut s: String = string_from(\"a\")\n    let a: &String = &s\n    let b: &String = a\n    s = string_from(\"bb\")\n    return string_len(b) as i64\n}\n",
            "E-BORROW-CONFLICT",
            "无法写入 `s`",
        ),
        (
            "refcopy_slice_push.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let sl: &[i64] = &v\n    let sl2: &[i64] = sl\n    vec_push(v, 2i64)\n    return sl2[0usize]\n}\n",
            "E-BORROW-CONFLICT",
            "无法写入 `v`",
        ),
        (
            "refcopy_enum_reassign.man",
            "enum E {\n    A,\n    S(String),\n}\n\nfn f() i64 {\n    let mut e: E = E::S(string_from(\"a\"))\n    let a: &E = &e\n    let b: &E = a\n    e = E::A\n    let n = match b { E::A => 7i64, E::S(_) => 3i64 }\n    return n\n}\n",
            "E-BORROW-CONFLICT",
            "无法写入 `e`",
        ),
        (
            "refcopy_mut_copy.man",
            "fn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let a: &mut Vec<i64> = &mut v\n    let b: &mut Vec<i64> = a\n    vec_push(v, 1i64)\n    vec_push(b, 2i64)\n    return vec_len(v) as i64\n}\n",
            "E-BORROW-CONFLICT",
            "`&mut` 引用不能直接复制",
        ),
        (
            "refcopy_mut_slice_copy.man",
            "fn f() i64 {\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let m: &mut [i64] = &mut a\n    let b: &mut [i64] = m\n    b[0usize] = 9i64\n    return a[0usize]\n}\n",
            "E-BORROW-CONFLICT",
            "`&mut` 引用不能直接复制",
        ),
        (
            "refcopy_agg_mut.man",
            "struct HM {\n    r: &mut Vec<i64>,\n}\n\nfn f() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let a: &mut Vec<i64> = &mut v\n    let h: HM = HM(a)\n    vec_push(v, 1i64)\n    return vec_len(h.r) as i64\n}\n",
            "E-BORROW-CONFLICT",
            "`&mut` 引用不能直接复制",
        ),
    ];
    for (name, body, code_want, needle) in negatives {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 必须报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R24（GL-04a/GAP-03）：**分配/副作用效果清单补全**——旧 `alloc_usage` 只列 Alloc/Free/BoxNew/BoxTake/
/// VecTryReserve/HashMap*：`#[no_alloc]` 函数里堆值被显式 `unsafe { vec_free/string_free }` 接管（无 Drop glue）
/// 时，`vec_push`/`vec_with_capacity`/`vec_reserve`/`vec_extend`/`vec_insert`/`vec_shrink_to_fit`、`string_from`/
/// `string_push_str`/`string_push_char`/`string_insert`/`string_reserve`/`string_shrink_to_fit`/`string_replace`/
/// `string_reverse`、`format`、`vec_retain`（回调）全部漏网（旧行为 exit 0）；CS/ISR 的分配清单漏 `string_replace`/
/// `string_reverse`/`vec_clear`(owned)。现两清单对齐补齐；`vec_clear/vec_drain/vec_truncate` 按元素 drop glue 判定。
/// 正例：no_alloc 纯计算/`str_eq`（无分配、无 Drop）允许；CS 外分配仍允许（既有 CS 正例）。
#[test]
fn alloc_effects_cover_new_builtins_no_alloc_and_cs() {
    let noalloc_cases: &[(&str, &str)] = &[
        ("na_vec_with_capacity.man", "fn f() {\n    let v: Vec<i64> = vec_with_capacity(4usize)\n    unsafe { vec_free(v) }\n}\n"),
        ("na_vec_push.man", "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    unsafe { vec_free(v) }\n}\n"),
        ("na_vec_reserve.man", "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_reserve(v, 4usize)\n    unsafe { vec_free(v) }\n}\n"),
        ("na_vec_extend.man", "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_extend(v, &[1i64, 2i64])\n    unsafe { vec_free(v) }\n}\n"),
        ("na_vec_insert.man", "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_insert(v, 0usize, 1i64)\n    unsafe { vec_free(v) }\n}\n"),
        ("na_vec_shrink.man", "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_shrink_to_fit(v)\n    unsafe { vec_free(v) }\n}\n"),
        ("na_string_from.man", "fn f() {\n    let s: String = string_from(\"ab\")\n    unsafe { string_free(s) }\n}\n"),
        ("na_string_push_str.man", "fn f() {\n    let mut s: String = string_new()\n    string_push_str(s, \"abc\")\n    unsafe { string_free(s) }\n}\n"),
        ("na_string_push_char.man", "fn f() {\n    let mut s: String = string_new()\n    string_push_char(s, 'x')\n    unsafe { string_free(s) }\n}\n"),
        ("na_string_insert.man", "fn f() {\n    let mut s: String = string_new()\n    string_insert(s, 0usize, 'x')\n    unsafe { string_free(s) }\n}\n"),
        ("na_string_reserve.man", "fn f() {\n    let mut s: String = string_new()\n    string_reserve(s, 4usize)\n    unsafe { string_free(s) }\n}\n"),
        ("na_string_shrink.man", "fn f() {\n    let mut s: String = string_new()\n    string_shrink_to_fit(s)\n    unsafe { string_free(s) }\n}\n"),
        ("na_string_replace.man", "fn f() {\n    let s: String = string_replace(\"a\", \"a\", \"b\")\n    unsafe { string_free(s) }\n}\n"),
        ("na_string_reverse.man", "fn f() {\n    let s: String = string_reverse(\"ab\")\n    unsafe { string_free(s) }\n}\n"),
        ("na_format.man", "fn f() {\n    let s: String = format(\"x=@{1}\")\n    unsafe { string_free(s) }\n}\n"),
        ("na_vec_retain.man", "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_retain(v, cb)\n    unsafe { vec_free(v) }\n}\nfn cb(x: i64) bool {\n    return x > 0i64\n}\n"),
        ("na_vec_clear_owned.man", "fn f() {\n    let mut v: Vec<String> = vec_new()\n    vec_clear(v)\n    unsafe { vec_free(v) }\n}\n"),
    ];
    for (name, body) in noalloc_cases {
        let src = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n\n#[no_alloc]\n{body}\nfn main() i64 {{\n    return 0i64\n}}\n"
            ),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name}: #[no_alloc] 应拒绝隐藏分配；stderr={stderr}");
        assert!(
            stderr.contains("E-UNSUPPORTED") && stderr.contains("不能用分配器"),
            "{name} 诊断不对：{stderr}"
        );
    }
    let ok_src = source(
        "na_pure_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\n#[no_alloc]\nfn f() i64 {\n    let n = 1i64 + 2i64\n    return n\n}\n\n#[no_alloc]\nfn g() bool {\n    return str_eq(\"a\", \"a\")\n}\n\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "no_alloc 纯计算/str_eq 应通过：{stderr}");

    let cs_cases: &[(&str, &str, &str)] = &[
        (
            "cs_string_replace.man",
            "fn f() {\n    let cs = critical_section_enter()\n    let s: String = string_replace(\"a\", \"a\", \"b\")\n}\n",
            "string_replace",
        ),
        (
            "cs_string_reverse.man",
            "fn f() {\n    let cs = critical_section_enter()\n    let s: String = string_reverse(\"ab\")\n}\n",
            "string_reverse",
        ),
        (
            "cs_vec_clear_owned.man",
            "fn f() {\n    let mut v: Vec<String> = vec_new()\n    let cs = critical_section_enter()\n    vec_clear(v)\n}\n",
            "vec_clear",
        ),
    ];
    for (name, body, needle) in cs_cases {
        let src = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n\n{body}\nfn main() i64 {{\n    return 0i64\n}}\n"
            ),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name}: CS 内应拒绝；stderr={stderr}");
        assert!(
            stderr.contains("E-CS-EFFECT") && stderr.contains(needle),
            "{name} 诊断不对（应 E-CS-EFFECT + {needle}）：{stderr}"
        );
    }
}

/// 第 243 轮：数组 `[T; N]`、`&[T; N]`、`&[T]`/`&mut [T]` 的切片（含 `&[T]` 再切片）。
/// `a[1..3]`/`r[2..4]`（&数组）/`xs[1..4]`（&[T]）/`xs2[0..2]`（&mut [T]）/`vs[1..3]`（Vec 切片的
/// 切片）；运行期 `a<=b<=len` 否则 trap；借用：数组切片活着时写 `a[0]`、`&mut [T]` 切片活着时写
/// `xs[0]` 均 `E-BORROW-CONFLICT`；DCE 读基（数组字面量不被误删）；`&str` 基仍拒绝；非 Copy 元素**视图**自 B5-R6 起允许（见 `noncopy_slice_views_run_and_borrow`）。
#[test]
fn array_and_slice_slicing() {
    let home = target_home("arr-slice");
    let ok = source(
        "arr_slice.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn sum(xs: &[i64]) i64 {\n    let mut t = 0i64\n    for x in xs {\n        t = t + x\n    }\n    return t\n}\nfn main() i64 {\n    let mut a: [i64; 4] = [10i64, 20i64, 30i64, 40i64]\n    let mut x1 = 0i64\n    let mut x2 = 0i64\n    let mut x3 = 0i64\n    if true {\n        let s1 = a[1..3]\n        x1 = s1[0] + s1[1]\n        let r: &[i64; 4] = &a\n        let s2 = r[2..4]\n        x2 = s2[0] + s2[1]\n        let xs: &[i64] = (&a) as &[i64]\n        let s3 = xs[1..4]\n        x3 = sum(s3)\n    }\n    let mut acc = 0i64\n    if true {\n        let mut xs2: &mut [i64] = (&mut a) as &mut [i64]\n        let s4 = xs2[0..2]\n        acc = s4[0] + s4[1]\n    }\n    let mut x4 = 0i64\n    if true {\n        let mut v: Vec<i64> = vec_new()\n        vec_push(v, 1i64)\n        vec_push(v, 2i64)\n        vec_push(v, 3i64)\n        vec_push(v, 4i64)\n        let vs = v[1..4]\n        let ss = vs[1..3]\n        x4 = ss[0] + ss[1]\n    }\n    print(\"@{x1} @{x2} @{x3} @{acc} @{x4}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "数组/切片切片应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "50 70 90 30 7",
        "数组/&[T;N]/&[T]/&mut [T]/切片再切片结果不符：{out}{err}"
    );

    // 越界/逆序 trap：数组逆序、数组越界、切片越界。
    for (name, body) in [
        ("arr_slice_rev.man", "let s = a[2..1]"),
        ("arr_slice_over.man", "let s = a[0..5]"),
        (
            "slice_slice_over.man",
            "let xs: &[i64] = (&a) as &[i64]\n    let s = xs[0..5]",
        ),
    ] {
        let src = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    exit(9i32)\n    loop {{ }}\n}}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {{\n    let a: [i64; 4] = [10i64, 20i64, 30i64, 40i64]\n    {body}\n    let x = s[0]\n    return 0i64\n}}\n"
            ),
        );
        let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "{name} 越界/逆序应走 panic（exit 9）：{out}{err}"
        );
    }

    // 借用：数组切片活着时写 a[0] / 重新赋值 a；&mut [T] 切片活着时写 xs[0]。
    let cases: &[(&str, &str)] = &[
        (
            "arr_slice_write.man",
            "let mut a: [i64; 4] = [10i64, 20i64, 30i64, 40i64]\n    let s = a[0..1]\n    let x = s[0]\n    a[0] = 9i64\n    let y = s[0]",
        ),
        (
            "arr_slice_reassign.man",
            "let mut a: [i64; 4] = [10i64, 20i64, 30i64, 40i64]\n    let s = a[0..1]\n    let x = s[0]\n    a = [1i64, 2i64, 3i64, 4i64]\n    let y = s[0]",
        ),
        (
            "mut_slice_slice_write.man",
            "let mut a: [i64; 4] = [10i64, 20i64, 30i64, 40i64]\n    let mut xs: &mut [i64] = (&mut a) as &mut [i64]\n    let s = xs[0..1]\n    let x = s[0]\n    xs[0] = 9i64\n    let y = s[0]",
        ),
    ];
    for (name, body) in cases {
        let src = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn f() {{\n    {body}\n}}\n"
            ),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT"),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // B5-R6（GAP-03）：非 Copy 元素的数组/切片也可切（`&[S]`/`&mut [S]` 视图不搬元素；旧负例改判正例）。
    let noncopy_arr = source(
        "arr_slice_noncopy.man",
        "fn f() i64 {\n    let a: [String; 2] = [string_from(\"a\"), string_from(\"b\")]\n    let s = a[0..1]\n    return s.len as i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &noncopy_arr);
    assert!(
        ok,
        "[String; 2] 切片（非 Copy 视图）应通过 --check：{stderr}"
    );
    let noncopy_slice = source(
        "slice_slice_noncopy.man",
        "fn f(xs: &[String]) i64 {\n    let s = xs[0..1]\n    return s.len as i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &noncopy_slice);
    assert!(
        ok,
        "&[String] 再切片（非 Copy 视图）应通过 --check：{stderr}"
    );

    // 非地点基（`(&a)[0..1]`）→ E-UNSUPPORTED；`&str` 基 → E-TYPE-MISMATCH。
    let nonplace = source(
        "arr_slice_nonplace.man",
        "fn f() {\n    let a: [i64; 2] = [1i64, 2i64]\n    let s = (&a)[0..1]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &nonplace);
    assert!(!ok, "(&a)[0..1] 非地点基应报 E-UNSUPPORTED");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("必须是可寻址地点"),
        "非地点基诊断不对：{stderr}"
    );
    // 第 250 轮起 `String` 基已支持（见 `string_slicing_runs_and_borrows`）；非切片基仍 E-TYPE-MISMATCH。
    let bool_base = source(
        "str_slice_bool.man",
        "fn f() {\n    let b = true\n    let s = b[0..1]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bool_base);
    assert!(!ok, "非切片基应报 E-TYPE-MISMATCH");
    assert!(
        stderr.contains("E-TYPE-MISMATCH")
            && stderr.contains("`Vec<T>`/`[T; N]`/`&[T]`/`String` 基或 `&str`"),
        "非切片基诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 244 轮：`&str`/`&mut str`/`&&str` 切片 `s[a..b]` → `&str`（字节偏移；运行期查
/// `a<=b<=len` **且 a/b 是 UTF-8 字符边界**，否则 trap）；可 `.len`/与字面量内容 `==`/传 `&str` 形参；
/// 基须地点（字面量直接切报 `E-UNSUPPORTED`）；`String` 基第 250 轮起已支持（见
/// `string_slicing_runs_and_borrows`）；非切片基（`bool`/整数等）报 `E-TYPE-MISMATCH`；`&mut str` 切片活着时
/// 重新赋值 `r` 报 `E-BORROW-CONFLICT`。
#[test]
fn str_slicing_runs_utf8_and_rules() {
    let home = target_home("str-slice");
    let ok = source(
        "str_slice.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn f(s: &str) i64 {\n    let t = s[1..4]\n    let mut n = 0i64\n    if t == \"ell\" {\n        n = 1i64\n    }\n    return n + (t.len as i64)\n}\nfn main() i64 {\n    let s = \"hello\"\n    let a = s[1..4]\n    let h = s[0..1]\n    let e = s[5..5]\n    let mut n = 0i64\n    if a == \"ell\" {\n        n = 1i64\n    }\n    let mut m = string_from(\"world\")\n    let mut acc = 0i64\n    if true {\n        let r: &mut str = (&mut m) as &mut str\n        let t = r[1..3]\n        acc = t.len as i64\n    }\n    if true {\n        let rr = &s\n        let t = rr[2..5]\n        if t == \"llo\" {\n            acc = acc + 10i64\n        }\n    }\n    let fv = f(s)\n    print(\"@{a.len} @{h.len} @{e.len} @{n} @{acc} @{fv}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "&str 切片应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "3 1 0 1 12 4",
        "&str/&mut str/&&str 切片结果不符：{out}{err}"
    );

    // UTF-8 字符边界：合法边界可切（"é" 2 字节）；切在续字节上 trap。
    let utf8 = source(
        "str_slice_utf8.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let s = \"héllo\"\n    let ok = s[1..3]\n    let two = s[0..3]\n    let mut n = 0i64\n    if ok == \"é\" {\n        n = 1i64\n    }\n    print(\"@{ok.len} @{two.len} @{n}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", utf8.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "合法 UTF-8 边界切片应成功：{out}{err}");
    assert_eq!(out.trim(), "2 3 1", "UTF-8 边界切片结果不符：{out}{err}");

    for (name, body) in [
        (
            "str_slice_utf8_bad.man",
            "let s = \"héllo\"\n    let bad = s[0..2]",
        ),
        (
            "str_slice_over.man",
            "let s = \"hello\"\n    let bad = s[0..6]",
        ),
        (
            "str_slice_rev.man",
            "let s = \"hello\"\n    let bad = s[3..2]",
        ),
    ] {
        let src = source(
            name,
            &format!(
                "#[panic_handler]\nfn on_panic() ! {{\n    exit(9i32)\n    loop {{ }}\n}}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {{\n    {body}\n    let n = bad.len as i64\n    print(\"@{{n}}\")\n    return 0i64\n}}\n"
            ),
        );
        let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "{name} 非边界/越界/逆序应走 panic（exit 9）：{out}{err}"
        );
    }

    // 借用：&mut str 切片活着时重新赋值 r → 冲突。
    let borrow = source(
        "str_slice_borrow.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut m = string_from(\"world\")\n    let mut r: &mut str = (&mut m) as &mut str\n    let t = r[1..3]\n    let x = t.len\n    let mut m2 = string_from(\"bye\")\n    r = (&mut m2) as &mut str\n    let y = t.len\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &borrow);
    assert!(!ok, "&mut str 切片活着时重赋值应报借用冲突");
    assert!(
        stderr.contains("E-BORROW-CONFLICT") && stderr.contains("`r`"),
        "str 切片借用诊断不对：{stderr}"
    );

    // 基：整数等非切片 → E-TYPE-MISMATCH；字面量直接切（非地点）→ E-UNSUPPORTED。
    // （第 250 轮起 `String` 直接切片已支持，见 `string_slicing_runs_and_borrows`。）
    let int_base = source(
        "str_slice_int.man",
        "fn f() {\n    let x = 5i64\n    let q = x[0..1]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &int_base);
    assert!(!ok, "非切片基应报 E-TYPE-MISMATCH");
    assert!(
        stderr.contains("E-TYPE-MISMATCH")
            && stderr.contains("`Vec<T>`/`[T; N]`/`&[T]`/`String` 基或 `&str`"),
        "非切片基诊断不对：{stderr}"
    );
    let literal_base = source(
        "str_slice_literal.man",
        "fn f() {\n    let q = \"hello\"[1..3]\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &literal_base);
    assert!(!ok, "字面量直接切片应报 E-UNSUPPORTED（非地点）");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("必须是可寻址地点"),
        "字面量基诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 245 轮：`vec_try_reserve(v, additional) -> bool`——像 `vec_reserve` 但**不 panic**：
/// 溢出/分配失败返回 false（Vec 内容与容量不变）；成功 true。必须可变 Vec 地点；借用冲突、
/// CRITICAL SECTION 内分配、参数类型/arity 检查；`#[no_alloc]` 视为可能分配。
#[test]
fn vec_try_reserve_runs_and_checks() {
    let home = target_home("try-reserve");
    let ok = source(
        "try_reserve.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let c0 = vec_capacity(v) as i64\n    let add: usize = 100\n    let ok1 = vec_try_reserve(v, add)\n    let c1 = vec_capacity(v) as i64\n    let ok2 = vec_try_reserve(v, 0usize)\n    let huge: usize = 18446744073709551615\n    let ok3 = vec_try_reserve(v, huge)\n    let c2 = vec_capacity(v) as i64\n    vec_push(v, 3i64)\n    let n = vec_len(v) as i64\n    let x = v[0] + v[1] + v[2]\n    let mut b1 = 0i64\n    if ok1 {\n        b1 = 1i64\n    }\n    let mut b2 = 0i64\n    if ok2 {\n        b2 = 1i64\n    }\n    let mut b3 = 0i64\n    if ok3 {\n        b3 = 1i64\n    }\n    print(\"@{c0} @{c1} @{c2} @{n} @{x} @{b1} @{b2} @{b3}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "vec_try_reserve 应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "4 102 102 3 6 1 1 0",
        "vec_try_reserve 结果不符（c0/c1/c2/len/sum/ok1/ok2/ok3）：{out}{err}"
    );

    // 不可变 Vec 地点 / 借用冲突 / CS 内分配 / arity / 参数类型 / no_alloc。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "try_reserve_immut.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    let ok = vec_try_reserve(v, 10usize)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "try_reserve_borrow.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let s = &v\n    let n = s[0]\n    let ok = vec_try_reserve(v, 10usize)\n    let m = s[0]\n}\n",
            "E-BORROW-CONFLICT",
            "`v`",
        ),
        (
            "try_reserve_cs.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let cs = critical_section_enter()\n    let ok = vec_try_reserve(v, 10usize)\n    drop(cs)\n}\n",
            "E-CS-EFFECT",
            "vec_try_reserve",
        ),
        (
            "try_reserve_arity.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let ok = vec_try_reserve(v)\n}\n",
            "E-CALL-ARITY",
            "vec_try_reserve",
        ),
        (
            "try_reserve_nonvec.man",
            "fn f() {\n    let mut x = 1i64\n    let ok = vec_try_reserve(x, 1usize)\n}\n",
            "E-TYPE-MISMATCH",
            "第一个参数必须是 `Vec<T>`",
        ),
        (
            "try_reserve_bad_add.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let ok = vec_try_reserve(v, 10i64)\n}\n",
            "E-TYPE-MISMATCH",
            "vec_try_reserve 的附加容量",
        ),
        (
            "try_reserve_noalloc.man",
            "#[no_alloc]\nfn g() {\n    let mut v: Vec<i64> = vec_new()\n    let ok = vec_try_reserve(v, 1usize)\n}\n",
            "E-UNSUPPORTED",
            "no_alloc",
        ),
    ];
    for (name, body, code_str, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报 {code_str}");
        assert!(
            stderr.contains(code_str) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_str} + {needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 246 轮：`&str`/`&mut str` 的 `<`/`<=`/`>`/`>=` 按**内容字典序**（逐字节无符号；全同比长度）。
/// 覆盖前缀、相等、空串、UTF-8 多字节（按字节序）、`&mut str` 两侧、切片结果；`String`/切片/
/// 结构体/混合类型拒绝；`String` 先转 `&str`。
#[test]
fn str_ordering_compares_lexicographically() {
    let home = target_home("str-ord");
    let ok = source(
        "str_ord.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let a = \"apple\"\n    let b = \"banana\"\n    let c = \"app\"\n    let d = \"apple\"\n    let mut n = 0i64\n    if a < b { n = n + 1i64 }\n    if a <= d { n = n + 10i64 }\n    if a < d { n = n + 100i64 }\n    if a > c { n = n + 1000i64 }\n    if c < a { n = n + 10000i64 }\n    if \"ab\" < \"abc\" { n = n + 100000i64 }\n    if \"\" < \"a\" { n = n + 1000000i64 }\n    if \"a\" >= \"a\" { n = n + 10000000i64 }\n    if \"é\" > \"z\" { n = n + 100000000i64 }\n    if \"Z\" < \"a\" { n = n + 1000000000i64 }\n    let mut m1 = string_from(\"b\")\n    let mut m2 = string_from(\"a\")\n    let mut acc = 0i64\n    if true {\n        let r1: &mut str = (&mut m1) as &mut str\n        let r2: &mut str = (&mut m2) as &mut str\n        if r1 > r2 { acc = 1i64 }\n        if r2 <= r1 { acc = acc + 2i64 }\n    }\n    let s = \"hello\"\n    let t = s[1..4]\n    let mut k = 0i64\n    if t < \"f\" { k = k + 1i64 }\n    if t < \"e\" { k = k + 10i64 }\n    let lt = t < \"f\"\n    if lt { k = k + 100i64 }\n    print(\"@{n} @{acc} @{k}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "&str 排序比较应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "1111111011 3 101",
        "&str 字典序比较结果不符（n/acc/k）：{out}{err}"
    );

    // 不支持的类型：String / &[T] / 结构体 / 混合类型。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "ord_string.man",
            "fn f() {\n    let a = string_from(\"a\")\n    let b = string_from(\"b\")\n    if a < b { }\n}\n",
            "E-TYPE-MISMATCH",
            "只支持整数、浮点与 `&str`/`&mut str`",
        ),
        (
            "ord_slice.man",
            "fn f() {\n    let a: [i64; 2] = [1i64, 2i64]\n    let b: [i64; 2] = [3i64, 4i64]\n    let x: &[i64] = (&a) as &[i64]\n    let y: &[i64] = (&b) as &[i64]\n    if x < y { }\n}\n",
            "E-TYPE-MISMATCH",
            "只支持整数、浮点与 `&str`/`&mut str`",
        ),
        (
            "ord_struct.man",
            "struct P { x: i64 }\nfn f() {\n    let a = P(1i64)\n    let b = P(2i64)\n    if a < b { }\n}\n",
            "E-TYPE-MISMATCH",
            "只支持整数、浮点与 `&str`/`&mut str`",
        ),
        (
            "ord_mixed.man",
            "fn f() {\n    let a = \"a\"\n    if a < 1i64 { }\n}\n",
            "E-TYPE-MISMATCH",
            "比较两侧",
        ),
        (
            "ord_mut_mixed.man",
            "fn f() {\n    let mut m = string_from(\"m\")\n    let r: &mut str = (&mut m) as &mut str\n    if r < 1i64 { }\n}\n",
            "E-TYPE-MISMATCH",
            "比较两侧",
        ),
    ];
    for (name, body, code_str, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报 {code_str}");
        assert!(
            stderr.contains(code_str) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_str} + {needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 247 轮：`@{}` 插值接受 `&str`/`&mut str`（变量、切片结果、`format`/`format_into`/`print` 共用）：
/// `let s="hello"; @{s}`、`let t=s[1..4]; @{t}`、`@{s[2..5]}`、`&mut str` 变量；`format`
/// 与 `format_into` 均写入正确字节；`&[T]` 仍 `E-FORMAT-TYPE`（`String`/`char` 值自 2027-01-01 起可直接插值；
/// `&String`/`&mut String`/`&&str` 自 2027-01-02 起支持，见 `at_format.rs`）。
#[test]
fn at_brace_accepts_str_values() {
    let home = target_home("at-str");
    let ok = source(
        "at_str.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let s = \"hello\"\n    let t = s[1..4]\n    let mut m = string_from(\"world\")\n    let mut ok = 0i64\n    let mut fi = 0i64\n    let mut budget = 0i64\n    if true {\n        let rr: &mut str = (&mut m) as &mut str\n        let f = format(\"t=@{t}\")\n        if string_eq_str(f, \"t=ell\") { ok = 1i64 }\n        let mut buf: [u8; 8] = [0u8; 8]\n        let _res: Result<usize, usize> = format_into(&mut buf, \"@{t}!\")\n        if buf[0] == 101u8 && buf[1] == 108u8 && buf[2] == 108u8 && buf[3] == 33u8 { fi = 1i64 }\n        if true {\n            let st = \"budget\"\n            let q = format(\"@{st}!\")\n            if string_eq_str(q, \"budget!\") { budget = 1i64 }\n        }\n        print(\"r=@{rr} s=@{s} t=@{t} slice=@{s[2..5]} ok=@{ok} fi=@{fi} budget=@{budget}\")\n    }\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "@{{}} 插值 &str 应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "r=world s=hello t=ell slice=llo ok=1 fi=1 budget=1",
        "@{{}} 插值 &str/&mut str 结果不符：{out}{err}"
    );

    // 仍拒绝：&[T]（&String/&mut String/&&str 自 2027-01-02 起支持）。
    let cases: &[(&str, &str)] = &[
        (
            "at_slice.man",
            "fn f() {\n    let a: [i64; 2] = [1i64, 2i64]\n    let xs: &[i64] = (&a) as &[i64]\n    let t = format(\"@{xs}\")\n}\n",
        ),
    ];
    for (name, body) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报 E-FORMAT-TYPE");
        assert!(
            stderr.contains("E-FORMAT-TYPE") && stderr.contains("整数 / 浮点 / `str` / `&str`"),
            "{name} 诊断不对：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 248 轮：`char` 排序比较 `<`/`<=`/`>`/`>=` 按**码点无符号**比较（`'a' < 'b'`、`'A' < 'a'`、
/// `'9' < 'A'`、`'é' > 'z'`）；`char` 相等仍走既有 `==`/`!=`；`bool` 排序仍拒绝；
/// 与整数/`&str` 混用报“比较两侧”。
#[test]
fn char_ordering_compares_code_points() {
    let home = target_home("char-ord");
    let ok = source(
        "char_ord.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut n = 0i64\n    if 'a' < 'b' { n = n + 1i64 }\n    if 'A' < 'a' { n = n + 10i64 }\n    if '9' < 'A' { n = n + 100i64 }\n    if 'a' <= 'a' { n = n + 1000i64 }\n    if 'b' > 'a' { n = n + 10000i64 }\n    if 'z' >= 'a' { n = n + 100000i64 }\n    if 'a' < 'a' { n = n + 1000000i64 }\n    if 'é' > 'z' { n = n + 10000000i64 }\n    print(\"@{n}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "char 排序比较应运行成功：{out}{err}");
    assert_eq!(out.trim(), "10111111", "char 码点排序结果不符：{out}{err}");

    let cases: &[(&str, &str, &str)] = &[
        (
            "char_ord_bool.man",
            "fn f() {\n    if true < false { }\n}\n",
            "只支持整数、浮点与 `&str`/`&mut str` 按内容比较，以及 `char`",
        ),
        (
            "char_ord_mixed.man",
            "fn f() {\n    let a = 'a'\n    if a < 1i64 { }\n}\n",
            "比较两侧",
        ),
        (
            "char_ord_str.man",
            "fn f() {\n    let s = \"a\"\n    if s < 'a' { }\n}\n",
            "比较两侧",
        ),
    ];
    for (name, body, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报 E-TYPE-MISMATCH");
        assert!(
            stderr.contains("E-TYPE-MISMATCH") && stderr.contains(needle),
            "{name} 诊断不对（期望 {needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 250 轮：`String` 直接切片 `s[a..b]` → `&str`（`&String`/`&mut String` 基也可）：读 String 的
/// ptr/len 复用 `@__man_str_slice_<u8>`（UTF-8 字符边界 + 越界/逆序 trap）；读取借用 String 地点。
/// 同轮补齐两处借用洞：`string_push_str(s, ..)` 写 String 地点的冲突检查；`(&s) as &str` /
/// `(&mut s) as &mut str` 的借用事实沿 `StrFromString`/`Cast` 链传播到真正持有视图的局部
/// （否则 `let t: &str = (&s) as &str; string_push_str(s, "!")` 会静默放行 → 悬垂 `&str`）。
#[test]
fn string_slicing_runs_and_borrows() {
    let home = target_home("str-slice-string");
    let ok = source(
        "string_slice.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let s = string_from(\"hello\")\n    let t = s[1..4]\n    let mut n = 0i64\n    if t == \"ell\" { n = n + 1i64 }\n    let mut m = string_from(\"world\")\n    let mut acc = 0i64\n    if true {\n        let r: &String = &s\n        let t2 = r[1..4]\n        if t2 == \"ell\" { acc = acc + 1i64 }\n        let rm: &mut String = &mut m\n        let t3 = rm[1..4]\n        if t3 == \"orl\" { acc = acc + 10i64 }\n    }\n    let u = string_from(\"héllo\")\n    let v = u[1..5]\n    if v.len == 4 && v == \"éll\" { n = n + 10i64 }\n    print(\"t=@{t} tlen=@{t.len} n=@{n} acc=@{acc} vlen=@{v.len}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "String 直接切片应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "t=ell tlen=3 n=11 acc=11 vlen=4",
        "String/&String/&mut String 切片结果不符：{out}{err}"
    );

    // UTF-8 字符边界：切在 `é` 的续字节上 trap（exit 9）。
    let trap = source(
        "string_slice_utf8.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let u = string_from(\"héllo\")\n    let t = u[2..3]\n    print(\"@{t}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", trap.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "String 切片切在 UTF-8 续字节上应 panic（exit 9）：{out}{err}"
    );

    // 借用冲突：切片/&str 视图存活期间改 String（含 string_push_str 写地点检查）。
    let borrow_cases: &[(&str, &str, &str)] = &[
        (
            "string_slice_borrow_push.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t = s[1..4]\n    string_push_str(s, \"!\")\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
        (
            "string_slice_borrow_assign.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t = s[1..4]\n    s = string_from(\"x\")\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
        (
            "str_view_borrow_push.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t: &str = (&s) as &str\n    string_push_str(s, \"!\")\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
        (
            "str_view_borrow_assign.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t: &str = (&s) as &str\n    s = string_from(\"x\")\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
        (
            "mut_str_view_borrow_push.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t: &mut str = (&mut s) as &mut str\n    string_push_str(s, \"!\")\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
    ];
    for (name, body, needle) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains(needle),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 负例：临时 String 基（非地点）→ E-UNSUPPORTED；下标非 usize；非切片基 → E-TYPE-MISMATCH。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "string_slice_tmp.man",
            "fn f() {\n    let t = string_from(\"hi\")[0..1]\n}\n",
            "E-UNSUPPORTED",
            "必须是可寻址地点",
        ),
        (
            "string_slice_badidx.man",
            "fn f() {\n    let s = string_from(\"hello\")\n    let i = 1i64\n    let t = s[i..2]\n}\n",
            "E-UNSUPPORTED",
            "下标必须是 `usize`",
        ),
        (
            "string_slice_intbase.man",
            "fn f() {\n    let x = 5i64\n    let t = x[0..1]\n}\n",
            "E-TYPE-MISMATCH",
            "`Vec<T>`/`[T; N]`/`&[T]`/`String` 基或 `&str`",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 251 轮：`&mut base[a..b]` → `&mut [T]` 可变切片（数组/Vec/`&mut [T]` 基；写穿 + 长度/下标读）；
/// `&base[a..b]` 与 `base[a..b]` 同义（`&[T]`/`&str`，不套 `&&`）；独占借用（活着时改/读基、再取
/// `&mut` 切片、`vec_push(v)` 均报 `E-BORROW-CONFLICT`；`&mut r[1..3]` 活着时写 `r` 也报冲突）；
/// 非可变基 `E-ASSIGN-IMMUTABLE`；`&str`/`String` 可变切片 `E-TYPE-MISMATCH`；越界/逆序 trap。
/// B5-R3/R4（GAP-03）：`&mut T`→`&T` 共享重借用（定大小 T 走 `&*`；**B5-R14 起 unsized `&mut [T]`→`&[T]`/
/// `&mut str`→`&str` 走 Ref→Ref bitcast（与显式 `as` 同形）**，见 `mut_ref_unsized_shared_reborrow`；
/// 旧 `mut_slice_shared_let` 负例（`&mut a[1..3]` 赋 `&[i64]`）已改判正例/替换为 `mut_slice_shared_from_shared`）。
#[test]
fn mut_slice_views_run_and_borrow() {
    let home = target_home("mut-slice");
    let ok = source(
        "mut_slice.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut a: [i64; 4] = [10i64, 20i64, 30i64, 40i64]\n    if true {\n        let s: &mut [i64] = &mut a[1..3]\n        s[0] = 99i64\n        s[1] = 77i64\n    }\n    let t: &[i64] = &a[0..2]\n    let mut tn = 0i64\n    if t.len == 2 && t[0] == 10i64 && t[1] == 99i64 { tn = 1i64 }\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    vec_push(v, 3i64)\n    vec_push(v, 4i64)\n    if true {\n        let s: &mut [i64] = &mut v[1..4]\n        s[0] = 20i64\n        s[2] = 40i64\n    }\n    let mut b: [i64; 4] = [1i64, 2i64, 3i64, 4i64]\n    let r: &mut [i64] = &mut b as &mut [i64]\n    if true {\n        let s = &mut r[1..3]\n        s[0] = 9i64\n        s[1] = 8i64\n    }\n    r[0] = 7i64\n    print(\"a=@{a[0]} @{a[1]} @{a[2]} @{a[3]} t=@{t[0]} @{t[1]} tn=@{tn} v=@{v[0]} @{v[1]} @{v[2]} @{v[3]} b=@{b[0]} @{b[1]} @{b[2]} @{b[3]}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "`&mut [T]` 切片应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "a=10 99 77 40 t=10 99 tn=1 v=1 20 3 40 b=7 9 8 4",
        "`&mut [T]` 切片/写穿结果不符：{out}{err}"
    );

    // 越界/逆序 trap（exit 9）。
    for (name, body) in [
        (
            "mut_slice_oob.man",
            "fn main() i64 {\n    let mut a: [i64; 3] = [1i64, 2i64, 3i64]\n    let s = &mut a[2..9]\n    s[0] = 1i64\n    return 0i64\n}\n",
        ),
        (
            "mut_slice_rev.man",
            "fn main() i64 {\n    let mut a: [i64; 3] = [1i64, 2i64, 3i64]\n    let s = &mut a[3..2]\n    s[0] = 1i64\n    return 0i64\n}\n",
        ),
    ] {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    exit(9i32)\n    loop {{ }}\n}}\nextern \"C\" fn exit(code: i32)\n{body}"),
        );
        let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "{name} 越界/逆序应 panic（exit 9）：{out}{err}"
        );
    }

    // 借用冲突：可变切片独占（活着时改/读基、再取 &mut、vec_push 均冲突；切片套切片时写 r 冲突）。
    let borrow_cases: &[(&str, &str, &str)] = &[
        (
            "mut_slice_write_base.man",
            "fn f() {\n    let mut a: [i64; 4] = [1i64, 2i64, 3i64, 4i64]\n    let s = &mut a[1..3]\n    a[0] = 9i64\n    let _ = s.len\n}\n",
            "`a",
        ),
        (
            "mut_slice_read_base.man",
            "fn f() {\n    let mut a: [i64; 4] = [1i64, 2i64, 3i64, 4i64]\n    let s = &mut a[1..3]\n    let x = a[0]\n    let _ = s.len\n    let _ = x\n}\n",
            "`a",
        ),
        (
            "mut_slice_vec_push.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let s = &mut v[0..0]\n    vec_push(v, 1i64)\n    let _ = s.len\n}\n",
            "`v",
        ),
        (
            "mut_slice_two_mut.man",
            "fn f() {\n    let mut a: [i64; 4] = [1i64, 2i64, 3i64, 4i64]\n    let s = &mut a[1..3]\n    let t = &mut a[0..1]\n    let _ = s.len\n    let _ = t.len\n}\n",
            "`&mut a`",
        ),
        (
            "mut_slice_shared_then_mut.man",
            "fn f() {\n    let mut a: [i64; 4] = [1i64, 2i64, 3i64, 4i64]\n    let t = &a[1..3]\n    let s = &mut a[0..1]\n    let _ = s.len\n    let _ = t.len\n}\n",
            "`a",
        ),
        (
            "mut_slice_of_slice_write.man",
            "fn f() {\n    let mut a: [i64; 4] = [1i64, 2i64, 3i64, 4i64]\n    let r: &mut [i64] = &mut a as &mut [i64]\n    let s = &mut r[1..3]\n    r[0] = 5i64\n    let _ = s.len\n}\n",
            "`r",
        ),
    ];
    for (name, body, needle) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains(needle),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 负例：非可变基 / `&mut [T]` 基只读 → E-ASSIGN-IMMUTABLE；字符串可变切片 → E-TYPE-MISMATCH；
    // 共享切片不能当 `&mut [T]` 用（B5-R14 起反向 `&mut [T]`→`&[T]` 允许，旧 `mut_slice_shared_let` 已替换）。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "mut_slice_immut.man",
            "fn f() {\n    let a: [i64; 3] = [1i64, 2i64, 3i64]\n    let s = &mut a[1..3]\n}\n",
            "E-ASSIGN-IMMUTABLE",
            "基必须是可变地点",
        ),
        (
            "mut_slice_immref.man",
            "fn f() {\n    let a: [i64; 3] = [1i64, 2i64, 3i64]\n    let r: &[i64] = &a as &[i64]\n    let s = &mut r[1..2]\n}\n",
            "E-ASSIGN-IMMUTABLE",
            "基必须是可变地点",
        ),
        (
            "mut_slice_str.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t = &mut s[1..3]\n}\n",
            "E-TYPE-MISMATCH",
            "只读的",
        ),
        (
            "mut_slice_shared_from_shared.man",
            "fn f() {\n    let mut a: [i64; 3] = [1i64, 2i64, 3i64]\n    let s: &mut [i64] = &a[1..3]\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `&[i64]`",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 252 轮：`String` 容量/清空内建——`string_capacity(s) -> usize` 读 cap；`string_reserve(s, additional)`
/// 保证 `cap >= len + additional`（溢出/OOM panic）；`string_try_reserve(s, additional) -> bool`
/// （不 panic；溢出/失败返回 false 且 String 不变）；`string_clear(s)` 置 `len = 0`（保留容量）。
/// 写 String 地点走借用检查（活着时 `&str` 切片/`&s` 视图/`&mut s` 均冲突）；`s` 须可变地点。
#[test]
fn string_capacity_reserve_clear_run_and_borrow() {
    let home = target_home("str-cap");
    let ok = source(
        "str_cap.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut s = string_new()\n    string_push_str(s, \"hello\")\n    let c0 = string_capacity(s) as i64\n    string_reserve(s, 100usize)\n    let c1 = string_capacity(s) as i64\n    let l1 = string_len(s) as i64\n    let mut t = string_new()\n    string_push_str(t, \"abc\")\n    let ok1 = string_try_reserve(t, 50usize)\n    let c2 = string_capacity(t) as i64\n    let ok2 = string_try_reserve(t, 18446744073709551615usize)\n    let c2b = string_capacity(t) as i64\n    let ok3 = string_try_reserve(t, 1000000usize)\n    let c3 = string_capacity(t) as i64\n    string_clear(t)\n    let l2 = string_len(t) as i64\n    let c4 = string_capacity(t) as i64\n    string_push_str(t, \"x\")\n    let l3 = string_len(t) as i64\n    let mut a = 0i64\n    if ok1 { a = a + 1i64 }\n    if ok2 { a = a + 10i64 }\n    if ok3 { a = a + 100i64 }\n    print(\"c0=@{c0} c1=@{c1} l1=@{l1} c2=@{c2} c2b=@{c2b} c3=@{c3} l2=@{l2} c4=@{c4} l3=@{l3} a=@{a}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "String 容量/清空内建应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "c0=5 c1=105 l1=5 c2=53 c2b=53 c3=1000003 l2=0 c4=1000003 l3=1 a=101",
        "string_capacity/reserve/try_reserve/clear 结果不符：{out}{err}"
    );

    // `string_reserve` 溢出 → panic（exit 9）；`string_try_reserve` 溢出只返回 false（上面已覆盖）。
    let ovf = source(
        "str_reserve_ovf.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut s = string_from(\"hello\")\n    string_reserve(s, 18446744073709551615usize)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ovf.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "string_reserve 溢出应 panic（exit 9）：{out}{err}"
    );

    // 借用冲突：写 String 地点（clear/reserve/try_reserve）对活跃切片/视图/可变借用均冲突；
    // 读 cap 对活跃 `&mut s` 冲突。
    let borrow_cases: &[(&str, &str, &str)] = &[
        (
            "str_clear_while_slice.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t = s[1..4]\n    string_clear(s)\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
        (
            "str_reserve_while_view.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t: &str = (&s) as &str\n    string_reserve(s, 10usize)\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
        (
            "str_try_reserve_while_slice.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let t = s[1..4]\n    let ok = string_try_reserve(s, 10usize)\n    print(\"@{t}@{ok}\")\n}\n",
            "`s`",
        ),
        (
            "str_capacity_while_mut.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let r: &mut String = &mut s\n    let c = string_capacity(s)\n    let _ = r\n    let _ = c\n}\n",
            "`s`",
        ),
    ];
    for (name, body, needle) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains(needle),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 负例：不可变 String 写 → E-TYPE-MISMATCH（可变地点）；附加容量类型/参数类型/元数。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "str_clear_immut.man",
            "fn f() {\n    let s = string_from(\"hello\")\n    string_clear(s)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_reserve_immut.man",
            "fn f() {\n    let s = string_from(\"hello\")\n    string_reserve(s, 10usize)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_try_reserve_immut.man",
            "fn f() {\n    let s = string_from(\"hello\")\n    let ok = string_try_reserve(s, 10usize)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_reserve_i64.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    string_reserve(s, 5i64)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `u64`，却得到 `i64`",
        ),
        (
            "str_clear_int.man",
            "fn f() {\n    string_clear(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "参数必须是 `String`",
        ),
        (
            "str_capacity_amp.man",
            "fn f() {\n    let s = string_from(\"hi\")\n    let c = string_capacity(&s)\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `&String`",
        ),
        (
            "str_try_reserve_arity.man",
            "fn f() {\n    let mut s = string_from(\"hello\")\n    let ok = string_try_reserve(s)\n}\n",
            "E-CALL-ARITY",
            "string_try_reserve",
        ),
        (
            "str_capacity_arity.man",
            "fn f() {\n    let s = string_from(\"hi\")\n    let c = string_capacity(s, 1usize)\n}\n",
            "E-CALL-ARITY",
            "string_capacity",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 253 轮：`string_push_char(s, ch)`（UTF-8 编码追加，可能分配）；`string_truncate(s, new_len)`
/// （截断到 new_len；`> len` 或非 UTF-8 字符边界 panic；不分配）；`string_shrink_to_fit(s)`
/// （`cap > len` 时缩到 len；`len == 0` 释放缓冲；失败 panic）；写 String 地点走借用检查；
/// `s` 须可变地点；`ch` 须 `char`；`new_len` 须 `usize`。
#[test]
fn string_push_char_truncate_shrink_run_and_borrow() {
    let home = target_home("str-chars");
    let ok = source(
        "str_chars.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut s = string_new()\n    string_push_char(s, 'A')\n    string_push_char(s, 'é')\n    string_push_char(s, '中')\n    string_push_char(s, '😀')\n    let l0 = string_len(s) as i64\n    let mut e0 = 0i64\n    if string_eq_str(s, \"Aé中😀\") { e0 = 1i64 }\n    string_truncate(s, 3usize)\n    let l1 = string_len(s) as i64\n    let mut e1 = 0i64\n    if string_eq_str(s, \"Aé\") { e1 = 1i64 }\n    string_truncate(s, 0usize)\n    let l2 = string_len(s) as i64\n    string_push_str(s, \"xyz\")\n    let l3 = string_len(s) as i64\n    let mut t = string_new()\n    string_push_str(t, \"hello\")\n    let c0 = string_capacity(t) as i64\n    string_reserve(t, 100usize)\n    let c1 = string_capacity(t) as i64\n    string_shrink_to_fit(t)\n    let c2 = string_capacity(t) as i64\n    let l4 = string_len(t) as i64\n    let mut e2 = 0i64\n    if string_eq_str(t, \"hello\") { e2 = 1i64 }\n    string_clear(t)\n    string_shrink_to_fit(t)\n    let c3 = string_capacity(t) as i64\n    string_push_str(t, \"z\")\n    let l5 = string_len(t) as i64\n    let c4 = string_capacity(t) as i64\n    print(\"l0=@{l0} e0=@{e0} l1=@{l1} e1=@{e1} l2=@{l2} l3=@{l3} c0=@{c0} c1=@{c1} c2=@{c2} l4=@{l4} e2=@{e2} c3=@{c3} l5=@{l5} c4=@{c4}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "String 字符/截断/缩容应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "l0=10 e0=1 l1=3 e1=1 l2=0 l3=3 c0=5 c1=105 c2=5 l4=5 e2=1 c3=0 l5=1 c4=4",
        "push_char/truncate/shrink 结果不符：{out}{err}"
    );

    // 连续 push_char 触发增长（10 × '中' = 30 字节；cap 4→8→16→32）。
    let many = source(
        "str_chars_grow.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut s = string_new()\n    let mut i = 0i64\n    while i < 10i64 {\n        string_push_char(s, '中')\n        i = i + 1i64\n    }\n    let l = string_len(s) as i64\n    let c = string_capacity(s) as i64\n    let mut eq = 0i64\n    if string_eq_str(s, \"中中中中中中中中中中\") { eq = 1i64 }\n    print(\"l=@{l} c=@{c} eq=@{eq}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", many.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "连续 push_char 应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "l=30 c=32 eq=1",
        "连续 push_char 增长结果不符：{out}{err}"
    );

    // 截断陷阱：非 UTF-8 字符边界 / 超过 len → panic（exit 9）。
    for (name, body) in [
        (
            "str_trunc_mid.man",
            "fn main() i64 {\n    let mut s = string_from(\"é\")\n    string_truncate(s, 1usize)\n    return 0i64\n}\n",
        ),
        (
            "str_trunc_mid2.man",
            "fn main() i64 {\n    let mut s = string_from(\"aé\")\n    string_truncate(s, 2usize)\n    return 0i64\n}\n",
        ),
        (
            "str_trunc_over.man",
            "fn main() i64 {\n    let mut s = string_from(\"abc\")\n    string_truncate(s, 9usize)\n    return 0i64\n}\n",
        ),
    ] {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    exit(9i32)\n    loop {{ }}\n}}\nextern \"C\" fn exit(code: i32)\n{body}"),
        );
        let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "{name} 非字符边界/越界截断应 panic（exit 9）：{out}{err}"
        );
    }

    // 借用冲突：写 String 地点（push_char/truncate/shrink）对活跃切片/视图均冲突。
    let borrow_cases: &[(&str, &str, &str)] = &[
        (
            "str_push_char_slice.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let t = s[0..1]\n    string_push_char(s, 'a')\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
        (
            "str_trunc_slice.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let t = s[0..1]\n    string_truncate(s, 1usize)\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
        (
            "str_shrink_view.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let t: &str = (&s) as &str\n    string_shrink_to_fit(s)\n    print(\"@{t}\")\n}\n",
            "`s`",
        ),
    ];
    for (name, body, needle) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains(needle),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 负例：不可变 String 写 → E-TYPE-MISMATCH（可变地点）；字符/长度类型；参数类型；元数。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "str_push_char_immut.man",
            "fn f() {\n    let s = string_from(\"hi\")\n    string_push_char(s, 'a')\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_trunc_immut.man",
            "fn f() {\n    let s = string_from(\"hi\")\n    string_truncate(s, 1usize)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_shrink_immut.man",
            "fn f() {\n    let s = string_from(\"hi\")\n    string_shrink_to_fit(s)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_push_char_i64.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    string_push_char(s, 65i64)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `char`，却得到 `i64`",
        ),
        (
            "str_push_char_str.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    string_push_char(s, \"a\")\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `char`，却得到 `&str`",
        ),
        (
            "str_trunc_i64.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    string_truncate(s, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `u64`，却得到 `i64`",
        ),
        (
            "str_trunc_int.man",
            "fn f() {\n    string_truncate(1i64, 1usize)\n}\n",
            "E-TYPE-MISMATCH",
            "第一参必须是 `String`",
        ),
        (
            "str_shrink_int.man",
            "fn f() {\n    string_shrink_to_fit(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "参数必须是 `String`",
        ),
        (
            "str_push_char_arity.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    string_push_char(s)\n}\n",
            "E-CALL-ARITY",
            "string_push_char",
        ),
        (
            "str_shrink_arity.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    string_shrink_to_fit(s, 1usize)\n}\n",
            "E-CALL-ARITY",
            "string_shrink_to_fit",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 255 轮：`str_contains`/`str_starts_with`/`str_ends_with` → bool、`str_find(a, b) -> i64`
/// （按字节子串/前后缀/首个匹配下标；空 needle：contains/starts/ends 恒真、find 为 0；未找到 find 为 -1）；
/// 实参 `&str`（`&String`/`&mut String` 隐式强转；`&mut str` 仍不接受）；只读（不解除借用）。
#[test]
fn str_predicates_and_find_run_and_borrow() {
    let home = target_home("str-pred");
    let ok = source(
        "str_pred.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let s = \"hello world\"\n    let mut r = 0i64\n    if str_contains(s, \"lo w\") { r = r + 1i64 }\n    if str_contains(s, \"xyz\") { r = r + 10i64 }\n    if str_contains(s, \"\") { r = r + 100i64 }\n    if str_starts_with(s, \"hello\") { r = r + 1000i64 }\n    if str_starts_with(s, \"\") { r = r + 10000i64 }\n    if str_starts_with(s, \"world\") { r = r + 100000i64 }\n    if str_ends_with(s, \"world\") { r = r + 1000000i64 }\n    if str_ends_with(s, \"hello\") { r = r + 10000000i64 }\n    let u = \"aé中\"\n    let mut f = 0i64\n    let i1 = str_find(u, \"中\")\n    let i2 = str_find(u, \"é\")\n    let i3 = str_find(s, \"l\")\n    let i4 = str_find(s, \"zz\")\n    let i5 = str_find(s, \"\")\n    let i6 = str_find(\"abc\", \"abcd\")\n    if i1 == 3i64 && i2 == 1i64 && i3 == 2i64 && i4 == -1i64 && i5 == 0i64 && i6 == -1i64 { f = 1i64 }\n    let mut name = string_from(\"hello world\")\n    let mut g = 0i64\n    if str_contains(&name, \"wor\") { g = g + 1i64 }\n    if str_starts_with(&name, \"hell\") { g = g + 2i64 }\n    if str_ends_with(&name, \"rld\") { g = g + 4i64 }\n    if str_find(&name, \"llo\") == 2i64 { g = g + 8i64 }\n    if str_contains(&mut name, \"o w\") { g = g + 16i64 }\n    let mut e = 0i64\n    if str_starts_with(\"é中\", \"é\") { e = e + 1i64 }\n    if str_ends_with(\"aé中\", \"中\") { e = e + 2i64 }\n    if str_contains(\"aé中\", \"é中\") { e = e + 4i64 }\n    print(\"r=@{r} f=@{f} g=@{g} e=@{e}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "str 谓词/查找应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "r=1011101 f=1 g=31 e=7",
        "str_contains/starts_with/ends_with/find 结果不符：{out}{err}"
    );

    // 只读：不解除借用——在 `&mut s` 期间取 `&s` 仍冲突；借用视图活着时写 String 仍冲突。
    let borrow_cases: &[(&str, &str, &str)] = &[
        (
            "str_pred_read_while_mut.man",
            "fn main() i64 {\n    let mut s = string_from(\"abc\")\n    let r: &mut String = &mut s\n    let b = str_contains(&s, \"a\")\n    let _ = r\n    let _ = b\n    return 0i64\n}\n",
            "`&mut s` 与 `&s` 冲突",
        ),
        (
            "str_pred_view_then_push.man",
            "fn main() i64 {\n    let mut s = string_from(\"hello\")\n    let t: &str = (&s) as &str\n    let b = str_contains(t, \"ell\")\n    string_push_str(s, \"!\")\n    print(\"@{t}\")\n    let _ = b\n    return 0i64\n}\n",
            "无法写入 `s`",
        ),
    ];
    for (name, body, needle) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains(needle),
            "{name} 借用诊断不对（期望 {needle}）：{stderr}"
        );
    }

    // 负例：元数、`&str` 实参类型、返回值类型、`&mut str` 仍不接受。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "str_contains_arity.man",
            "fn main() i64 {\n    let b = str_contains(\"abc\")\n    return 0i64\n}\n",
            "E-CALL-ARITY",
            "str_contains",
        ),
        (
            "str_find_arity.man",
            "fn main() i64 {\n    let i = str_find(\"abc\")\n    return 0i64\n}\n",
            "E-CALL-ARITY",
            "str_find",
        ),
        (
            "str_contains_int.man",
            "fn main() i64 {\n    let b = str_contains(\"abc\", 1i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `i64`",
        ),
        (
            "str_ends_bool.man",
            "fn main() i64 {\n    let b = str_ends_with(\"abc\", true)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `bool`",
        ),
        (
            "str_contains_string_val.man",
            "fn main() i64 {\n    let s = string_from(\"abc\")\n    let b = str_contains(s, \"a\")\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `String`",
        ),
        (
            "str_find_int.man",
            "fn main() i64 {\n    let i = str_find(\"abc\", 1i64)\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `i64`",
        ),
        (
            "str_pred_ret_type.man",
            "fn main() i64 {\n    let x: i64 = str_contains(\"a\", \"a\")\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "却得到 `bool`",
        ),
        (
            "str_starts_arity.man",
            "fn main() i64 {\n    let b = str_starts_with(\"abc\")\n    let _ = b\n    return 0i64\n}\n",
            "E-CALL-ARITY",
            "str_starts_with",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 256 轮：`match` 字面量模式——整数（`1i64`/`-1i64`/无后缀按 scrutinee 落位）、`bool`（`true`/`false`）、
/// `char`（`'a'`）；必须带 `_ => ...` 兜底；类型/范围/负数无符号等检查；枚举 `match` 行为不变。
#[test]
fn match_literal_patterns_run_and_check() {
    let home = target_home("match-lit");
    let ok = source(
        "match_lit.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nenum Msg { Quit, Go(i64) }\nfn main() i64 {\n    let n = 2i64\n    let a = match n { 1i64 => 10i64, 2i64 => 20i64, _ => 30i64 }\n    let d = -1i64\n    let b = match d { -1i64 => 100i64, 0i64 => 200i64, _ => 300i64 }\n    let c = match 2i64 + 1i64 { 3i64 => 7i64, _ => 8i64 }\n    let u: u8 = 7u8\n    let e = match u { 7u8 => 1i64, 0u8 => 2i64, _ => 3i64 }\n    let x = 5i32\n    let f = match x { 5 => 11i64, _ => 12i64 }\n    let bo = true\n    let g = match bo { true => 21i64, false => 22i64, _ => 23i64 }\n    let ch = 'b'\n    let h = match ch { 'a' => 31i64, 'b' => 32i64, _ => 33i64 }\n    let idx = str_find(\"abcabc\", \"bc\")\n    let i = match idx { 0i64 => 41i64, 1i64 => 42i64, -1i64 => 43i64, _ => 44i64 }\n    let neg: i8 = -1i8\n    let j = match neg { -1i8 => 51i64, _ => 52i64 }\n    let k = match 'x' { 'x' => 61i64, _ => 62i64 }\n    let msg = Msg::Go(9i64)\n    let m = match msg { Msg::Quit => 1i64, Msg::Go(v) => v, }\n    print(\"a=@{a} b=@{b} c=@{c} e=@{e} f=@{f} g=@{g} h=@{h} i=@{i} j=@{j} k=@{k} m=@{m}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "字面量模式 match 应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "a=20 b=100 c=7 e=1 f=11 g=21 h=32 i=42 j=51 k=61 m=9",
        "字面量模式 match 结果不符：{out}{err}"
    );

    // 负例：穷尽性/类型/范围/负数无符号/枚举混用/对象类型/负号后非整数。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "match_lit_no_wild.man",
            "fn main() i64 {\n    let n = 1i64\n    let a = match n { 1i64 => 10i64 }\n    return a\n}\n",
            "E-MATCH-NON-EXHAUSTIVE",
            "必须带 `_ => ...` 兜底",
        ),
        (
            "match_lit_bool_no_wild.man",
            "fn main() i64 {\n    let b = true\n    let a = match b { true => 1i64, false => 2i64 }\n    return a\n}\n",
            "E-MATCH-NON-EXHAUSTIVE",
            "必须带 `_ => ...` 兜底",
        ),
        (
            "match_lit_suffix.man",
            "fn main() i64 {\n    let n = 1i64\n    let a = match n { 1i32 => 10i64, _ => 20i64 }\n    return a\n}\n",
            "E-TYPE-MISMATCH",
            "模式里的整数字面量需要 `i64`，却得到 `i32`",
        ),
        (
            "match_lit_bool_on_int.man",
            "fn main() i64 {\n    let n = 1i64\n    let a = match n { true => 1i64, _ => 2i64 }\n    return a\n}\n",
            "E-TYPE-MISMATCH",
            "模式里的 `bool` 字面量需要 `i64`，却得到 `bool`",
        ),
        (
            "match_lit_char_on_int.man",
            "fn main() i64 {\n    let n = 1i64\n    let a = match n { 'a' => 1i64, _ => 2i64 }\n    return a\n}\n",
            "E-TYPE-MISMATCH",
            "模式里的 `char` 字面量需要 `i64`，却得到 `char`",
        ),
        (
            "match_lit_on_enum.man",
            "enum Msg { Quit, Go(i64) }\nfn main() i64 {\n    let m = Msg::Quit\n    let a = match m { Msg::Quit => 1i64, 2i64 => 2i64, _ => 3i64 }\n    return a\n}\n",
            "E-TYPE-MISMATCH",
            "枚举 `match` 里不能用字面量模式",
        ),
        (
            "match_lit_variant_on_int.man",
            "enum Msg { Quit }\nfn main() i64 {\n    let n = 1i64\n    let a = match n { Msg::Quit => 1i64, _ => 2i64 }\n    return a\n}\n",
            "E-TYPE-MISMATCH",
            "枚举变体模式只能用于枚举类型的 `match`",
        ),
        (
            "match_lit_range.man",
            "fn main() i64 {\n    let x: i8 = 1i8\n    let a = match x { 300i8 => 1i64, _ => 2i64 }\n    return a\n}\n",
            "E-LIT-RANGE",
            "字面量 300 超出 `i8` 的范围",
        ),
        (
            "match_lit_neg_unsigned.man",
            "fn main() i64 {\n    let x: u8 = 1u8\n    let a = match x { -1u8 => 1i64, _ => 2i64 }\n    return a\n}\n",
            "E-LIT-RANGE",
            "负数字面量 `-1` 不能匹配无符号类型 `u8`",
        ),
        (
            "match_lit_neg_range.man",
            "fn main() i64 {\n    let x: i8 = -1i8\n    let a = match x { -129i8 => 1i64, _ => 2i64 }\n    return a\n}\n",
            "E-LIT-RANGE",
            "字面量 `-129` 超出 `i8` 的范围",
        ),
        (
            "match_lit_str_scrutinee.man",
            "fn main() i64 {\n    let a = match \"abc\" { _ => 1i64 }\n    return a\n}\n",
            "E-TYPE-MISMATCH",
            "`match` 的对象必须是枚举，或整数/`bool`/`char`",
        ),
        (
            "match_lit_minus_bad.man",
            "fn main() i64 {\n    let n = 1i64\n    let a = match n { -x => 1i64, _ => 2i64 }\n    return a\n}\n",
            "E-PARSE-TOKEN",
            "`-` 后面需要整数字面量模式",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 257 轮：`string_pop(s) -> char`（移除末字符；空串 panic）、`string_remove(s, idx) -> char`
/// （移除字节下标 idx 起一个字符；`idx >= len`/非字符边界 panic）、`string_insert(s, idx, ch)`
/// （在 idx 插入字符；`idx > len`/非边界 panic；可能分配）；`idx` 为 `usize` 字节下标；须可变 String 地点。
#[test]
fn string_pop_remove_insert_run_and_borrow() {
    let home = target_home("str-edit");
    let ok = source(
        "str_edit.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut s = string_from(\"Aé中😀\")\n    let c1 = string_pop(s)\n    let c2 = string_pop(s)\n    let l1 = string_len(s)\n    let c3 = string_remove(s, 1usize)\n    let eq1 = string_eq_str(s, \"A\")\n    string_insert(s, 1usize, '中')\n    let eq2 = string_eq_str(s, \"A中\")\n    string_insert(s, 0usize, 'é')\n    let eq3 = string_eq_str(s, \"éA中\")\n    let l2 = string_len(s)\n    let c4 = string_pop(s)\n    let eq4 = string_eq_str(s, \"éA\")\n    let mut t = string_from(\"\")\n    string_insert(t, 0usize, '😀')\n    let l3 = string_len(t)\n    let c5 = string_pop(t)\n    let l4 = string_len(t)\n    let mut u = string_from(\"abcdef\")\n    let c6 = string_remove(u, 0usize)\n    let c7 = string_remove(u, 4usize)\n    let eq5 = string_eq_str(u, \"bcde\")\n    let mut w = string_from(\"中\")\n    string_insert(w, 0usize, 'a')\n    string_insert(w, 1usize, 'b')\n    string_insert(w, 5usize, 'c')\n    let eq6 = string_eq_str(w, \"ab中c\")\n    let mut g = string_from(\"\")\n    let mut k = 0i64\n    while k < 10i64 {\n        string_insert(g, 0usize, '中')\n        k = k + 1i64\n    }\n    let gl = string_len(g)\n    let geq = string_eq_str(g, \"中中中中中中中中中中\")\n    print(\"c1=@{c1 as i64} c2=@{c2 as i64} l1=@{l1} c3=@{c3 as i64} eq1=@{eq1} eq2=@{eq2} eq3=@{eq3} l2=@{l2} c4=@{c4 as i64} eq4=@{eq4} l3=@{l3} c5=@{c5 as i64} l4=@{l4} c6=@{c6 as i64} c7=@{c7 as i64} eq5=@{eq5} eq6=@{eq6} gl=@{gl} geq=@{geq}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "String pop/remove/insert 应运行成功：{out}{err}"
    );
    assert_eq!(
        out.trim(),
        "c1=128512 c2=20013 l1=3 c3=233 eq1=true eq2=true eq3=true l2=6 c4=20013 eq4=true l3=4 c5=128512 l4=0 c6=97 c7=102 eq5=true eq6=true gl=30 geq=true",
        "String pop/remove/insert 结果不符：{out}{err}"
    );

    // 陷阱：空串 pop、remove 越界/非字符边界、insert 越界/非字符边界 → panic（exit 9）。
    for (name, body) in [
        (
            "str_pop_empty.man",
            "fn main() i64 {\n    let mut s = string_from(\"\")\n    let _c = string_pop(s)\n    return 0i64\n}\n",
        ),
        (
            "str_remove_end.man",
            "fn main() i64 {\n    let mut s = string_from(\"abc\")\n    let _c = string_remove(s, 3usize)\n    return 0i64\n}\n",
        ),
        (
            "str_remove_mid.man",
            "fn main() i64 {\n    let mut s = string_from(\"aé\")\n    let _c = string_remove(s, 2usize)\n    return 0i64\n}\n",
        ),
        (
            "str_insert_over.man",
            "fn main() i64 {\n    let mut s = string_from(\"abc\")\n    string_insert(s, 4usize, 'x')\n    return 0i64\n}\n",
        ),
        (
            "str_insert_mid.man",
            "fn main() i64 {\n    let mut s = string_from(\"aé\")\n    string_insert(s, 2usize, 'x')\n    return 0i64\n}\n",
        ),
        (
            "str_insert_empty1.man",
            "fn main() i64 {\n    let mut s = string_from(\"\")\n    string_insert(s, 1usize, 'x')\n    return 0i64\n}\n",
        ),
    ] {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    exit(9i32)\n    loop {{ }}\n}}\nextern \"C\" fn exit(code: i32)\n{body}"),
        );
        let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "{name} 空串/越界/非字符边界应 panic（exit 9）：{out}{err}"
        );
    }

    // 借用冲突：写 String 地点（pop/remove/insert）对活跃切片/视图均冲突。
    let borrow_cases: &[(&str, &str)] = &[
        (
            "str_pop_slice.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let t = s[0..1]\n    let _c = string_pop(s)\n    print(\"@{t}\")\n}\n",
        ),
        (
            "str_remove_view.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let t: &str = (&s) as &str\n    let _c = string_remove(s, 0usize)\n    print(\"@{t}\")\n}\n",
        ),
        (
            "str_insert_slice.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let t = s[0..1]\n    string_insert(s, 0usize, 'a')\n    print(\"@{t}\")\n}\n",
        ),
    ];
    for (name, body) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains("`s`"),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 负例：不可变 String；元数；下标/字符/首参类型；返回类型。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "str_pop_immut.man",
            "fn f() {\n    let s = string_from(\"hi\")\n    let _c = string_pop(s)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_remove_immut.man",
            "fn f() {\n    let s = string_from(\"hi\")\n    let _c = string_remove(s, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_insert_immut.man",
            "fn f() {\n    let s = string_from(\"hi\")\n    string_insert(s, 0usize, 'a')\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "str_pop_arity.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let _c = string_pop()\n}\n",
            "E-CALL-ARITY",
            "string_pop",
        ),
        (
            "str_remove_arity.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let _c = string_remove(s)\n}\n",
            "E-CALL-ARITY",
            "string_remove",
        ),
        (
            "str_insert_arity.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    string_insert(s, 0usize)\n}\n",
            "E-CALL-ARITY",
            "string_insert",
        ),
        (
            "str_remove_i64idx.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let _c = string_remove(s, 0i64)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `u64`，却得到 `i64`",
        ),
        (
            "str_insert_i64ch.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    string_insert(s, 0usize, 65i64)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `char`，却得到 `i64`",
        ),
        (
            "str_pop_first_i64.man",
            "fn f() {\n    let _c = string_pop(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "第一参必须是 `String`",
        ),
        (
            "str_pop_ret_i64.man",
            "fn f() {\n    let mut s = string_from(\"hi\")\n    let n: i64 = string_pop(s)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `i64`，却得到 `char`",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 258 轮：`vec_reverse(v)`（原地反转任意 T）、`vec_drain(v, start, end)`（移除 `[start,end)` 并析构
/// owned 元素、尾部左移；`0<=start<=end<=len` 否则 panic）、`vec_truncate(v, new_len)`（`new_len<len`
/// 析构尾部并截断；`>=len` no-op）；均不分配、写 Vec 地点。
#[test]
fn vec_reverse_drain_truncate_run_and_borrow() {
    let home = target_home("vec-edit");
    let ok = source(
        "vec_edit.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    vec_push(v, 3i64)\n    vec_push(v, 4i64)\n    vec_push(v, 5i64)\n    vec_reverse(v)\n    let mut r = 0i64\n    if v[0] == 5i64 && v[1] == 4i64 && v[2] == 3i64 && v[3] == 2i64 && v[4] == 1i64 { r = r + 1i64 }\n    vec_drain(v, 1usize, 3usize)\n    let l1 = vec_len(v)\n    if v[0] == 5i64 && v[1] == 2i64 && v[2] == 1i64 { r = r + 10i64 }\n    vec_truncate(v, 2usize)\n    let l2 = vec_len(v)\n    vec_truncate(v, 9usize)\n    let l3 = vec_len(v)\n    vec_drain(v, 0usize, 0usize)\n    let l4 = vec_len(v)\n    let mut e: Vec<i64> = vec_new()\n    vec_reverse(e)\n    vec_drain(e, 0usize, 0usize)\n    vec_truncate(e, 3usize)\n    let l5 = vec_len(e)\n    let mut w: Vec<String> = vec_new()\n    vec_push(w, string_from(\"a\"))\n    vec_push(w, string_from(\"b\"))\n    vec_push(w, string_from(\"c\"))\n    vec_reverse(w)\n    let p1 = vec_pop(w)\n    vec_drain(w, 0usize, 1usize)\n    let l6 = vec_len(w)\n    let p2 = vec_pop(w)\n    let mut t: Vec<String> = vec_new()\n    vec_push(t, string_from(\"x\"))\n    vec_push(t, string_from(\"y\"))\n    vec_push(t, string_from(\"z\"))\n    vec_truncate(t, 1usize)\n    let l7 = vec_len(t)\n    let p3 = vec_pop(t)\n    let eqs = string_eq_str(p1, \"a\") && string_eq_str(p2, \"b\") && string_eq_str(p3, \"x\")\n    print(\"r=@{r} l1=@{l1} l2=@{l2} l3=@{l3} l4=@{l4} l5=@{l5} l6=@{l6} l7=@{l7} eqs=@{eqs}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Vec reverse/drain/truncate 应运行成功：{out}{err}"
    );
    assert_eq!(
        out.trim(),
        "r=11 l1=3 l2=2 l3=2 l4=2 l5=0 l6=1 l7=1 eqs=true",
        "Vec reverse/drain/truncate 结果不符：{out}{err}"
    );

    // 陷阱：drain 起止非法 → panic（exit 9）。
    for (name, body) in [
        (
            "vec_drain_start_gt_end.man",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_drain(v, 1usize, 0usize)\n    return 0i64\n}\n",
        ),
        (
            "vec_drain_end_over.man",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_drain(v, 0usize, 2usize)\n    return 0i64\n}\n",
        ),
        (
            "vec_drain_empty_over.man",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_drain(v, 0usize, 1usize)\n    return 0i64\n}\n",
        ),
    ] {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    exit(9i32)\n    loop {{ }}\n}}\nextern \"C\" fn exit(code: i32)\n{body}"),
        );
        let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "{name} drain 起止非法应 panic（exit 9）：{out}{err}"
        );
    }

    // 借用冲突：三项都写 Vec 地点，对活跃切片/&Vec 冲突。
    let borrow_cases: &[(&str, &str)] = &[
        (
            "vec_reverse_slice.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let s = v[0..2]\n    vec_reverse(v)\n    print(\"@{s[0]}\")\n}\n",
        ),
        (
            "vec_drain_ref.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let r: &Vec<i64> = &v\n    vec_drain(v, 0usize, 1usize)\n    print(\"@{r[0]}\")\n}\n",
        ),
        (
            "vec_trunc_slice.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let s = v[0..1]\n    vec_truncate(v, 0usize)\n    print(\"@{s[0]}\")\n}\n",
        ),
    ];
    for (name, body) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains("`v`"),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 负例：不可变 Vec；元数；下标类型；首参类型。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "vec_reverse_immut.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    vec_reverse(v)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "vec_drain_immut.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    vec_drain(v, 0usize, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "vec_trunc_immut.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    vec_truncate(v, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "可变地点",
        ),
        (
            "vec_reverse_arity.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_reverse(v, 1usize)\n}\n",
            "E-CALL-ARITY",
            "vec_reverse",
        ),
        (
            "vec_drain_arity.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_drain(v, 0usize)\n}\n",
            "E-CALL-ARITY",
            "vec_drain",
        ),
        (
            "vec_trunc_arity.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_truncate(v)\n}\n",
            "E-CALL-ARITY",
            "vec_truncate",
        ),
        (
            "vec_drain_i64idx.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_drain(v, 0i64, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `u64`，却得到 `i64`",
        ),
        (
            "vec_trunc_i64len.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_truncate(v, 0i64)\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `u64`，却得到 `i64`",
        ),
        (
            "vec_reverse_first_i64.man",
            "fn f() {\n    vec_reverse(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "第一个参数必须是 `Vec<T>`",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 259 轮：`str_trim(s) -> &str`（去两端 ASCII 空白 ` `/`\t`/`\r`/`\n`；返回原串子视图，不分配）、
/// `str_rfind(a, b) -> i64`（最后匹配字节下标；未找到 -1；空 b = a 长度）；`&mut str` 读重借
/// （`str_eq`/`str_contains`/`starts_with`/`ends_with`/`find`/`rfind`/`trim` 与 `==`/排序均可把 `&mut str` 当只读 `&str`）。
#[test]
fn str_trim_rfind_and_mutstr_reborrow() {
    let home = target_home("str-trim");
    let ok = source(
        "str_trim.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut r = 0i64\n    if str_trim(\"  hi  \") == \"hi\" { r = r + 1i64 }\n    if str_trim(\"\\t hi \\n\") == \"hi\" { r = r + 2i64 }\n    if str_trim(\"   \") == \"\" { r = r + 4i64 }\n    if str_trim(\"\") == \"\" { r = r + 8i64 }\n    if str_trim(\"abc\") == \"abc\" { r = r + 16i64 }\n    if str_trim(\"  é中  \") == \"é中\" { r = r + 32i64 }\n    let t = str_trim(\"  hello  \")\n    if str_eq(t, \"hello\") { r = r + 64i64 }\n    let f1 = str_rfind(\"abcabc\", \"bc\")\n    let f2 = str_rfind(\"abcabc\", \"abc\")\n    let f3 = str_rfind(\"abc\", \"z\")\n    let f4 = str_rfind(\"abc\", \"\")\n    let f5 = str_rfind(\"\", \"\")\n    let f6 = str_rfind(\"abc\", \"abcd\")\n    let f7 = str_rfind(\"aé中aé\", \"é\")\n    let f8 = str_find(\"aé中aé\", \"é\")\n    if f1 == 4i64 && f2 == 3i64 && f3 == -1i64 && f4 == 3i64 && f5 == 0i64 && f6 == -1i64 && f7 == 7i64 && f8 == 1i64 { r = r + 128i64 }\n    let mut s = string_from(\"  abc  \")\n    let m: &mut str = &mut s as &mut str\n    let mut q = 0i64\n    if str_eq(m, \"  abc  \") { q = q + 1i64 }\n    if str_contains(m, \"ab\") { q = q + 2i64 }\n    if str_starts_with(m, \"  a\") { q = q + 4i64 }\n    if str_ends_with(m, \"  \") { q = q + 8i64 }\n    if str_find(m, \"b\") == 3i64 { q = q + 16i64 }\n    if str_rfind(m, \"b\") == 3i64 { q = q + 32i64 }\n    if str_trim(m) == \"abc\" { q = q + 64i64 }\n    if m == \"  abc  \" { q = q + 128i64 }\n    if \"  abc  \" == m { q = q + 256i64 }\n    if m < \"  abd\" { q = q + 512i64 }\n    if \"  abc  \" <= m { q = q + 1024i64 }\n    print(\"r=@{r} q=@{q}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "str_trim/str_rfind/&mut str 应运行成功：{out}{err}"
    );
    assert_eq!(
        out.trim(),
        "r=255 q=2047",
        "str_trim/str_rfind/&mut str 结果不符：{out}{err}"
    );

    // 借用冲突：`&mut str` 活着时写 String 仍冲突；`&str` 视图（显式绑定）活着时写 String 冲突。
    let borrow_cases: &[(&str, &str, &str)] = &[
        (
            "str_trim_mut_then_push.man",
            "fn f() {\n    let mut s = string_from(\"  hi  \")\n    let m: &mut str = &mut s as &mut str\n    let t = str_trim(m)\n    print(\"@{t}\")\n    string_push_str(s, \"!\")\n    let i = str_rfind(m, \"h\")\n    print(\"@{i}\")\n}\n",
            "`&mut s`",
        ),
        (
            "str_rfind_mut_then_push.man",
            "fn f() {\n    let mut s = string_from(\"abc\")\n    let m: &mut str = &mut s as &mut str\n    let i = str_rfind(m, \"b\")\n    string_push_str(s, \"!\")\n    let j = str_rfind(m, \"c\")\n    print(\"@{i}@{j}\")\n}\n",
            "`&mut s`",
        ),
        (
            "str_trim_view_then_push.man",
            "fn f() {\n    let mut s = string_from(\"  hi  \")\n    let v: &str = (&s) as &str\n    let t = str_trim(v)\n    string_push_str(s, \"!\")\n    let j = str_find(v, \"h\")\n    print(\"@{t}@{j}\")\n}\n",
            "`&s`",
        ),
    ];
    for (name, body, needle) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains(needle),
            "{name} 借用诊断不对（期望 {needle}）：{stderr}"
        );
    }

    // 负例：元数、实参类型、返回类型（`&str` 不是 `&mut str`）、比较混用非 str。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "str_trim_i64.man",
            "fn f() {\n    let t = str_trim(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "str_trim 的参数需要 `&str`，却得到 `i64`",
        ),
        (
            "str_trim_arity0.man",
            "fn f() {\n    let t = str_trim()\n}\n",
            "E-CALL-ARITY",
            "str_trim",
        ),
        (
            "str_trim_arity2.man",
            "fn f() {\n    let t = str_trim(\"a\", \"b\")\n}\n",
            "E-CALL-ARITY",
            "str_trim",
        ),
        (
            "str_trim_ret_i64.man",
            "fn f() {\n    let n: i64 = str_trim(\" x \")\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `i64`，却得到 `&str`",
        ),
        (
            "str_trim_ret_mutstr.man",
            "fn f() {\n    let t: &mut str = str_trim(\" x \")\n}\n",
            "E-TYPE-MISMATCH",
            "需要 `&mut str`，却得到 `&str`",
        ),
        (
            "str_trim_string_val.man",
            "fn f() {\n    let s = string_from(\" x \")\n    let t = str_trim(s)\n}\n",
            "E-TYPE-MISMATCH",
            "str_trim 的参数需要 `&str`，却得到 `String`",
        ),
        (
            "str_rfind_arity.man",
            "fn f() {\n    let i = str_rfind(\"abc\")\n}\n",
            "E-CALL-ARITY",
            "str_rfind",
        ),
        (
            "str_rfind_i64b.man",
            "fn f() {\n    let i = str_rfind(\"abc\", 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "str_rfind 的参数需要 `&str`，却得到 `i64`",
        ),
        (
            "str_eq_mut_i64.man",
            "fn f() {\n    let mut s = string_from(\"a\")\n    let m: &mut str = &mut s as &mut str\n    let b = m == 1i64\n}\n",
            "E-TYPE-MISMATCH",
            "比较两侧需要 `i64`，却得到 `&mut str`",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 260 轮：`vec_retain(v, pred)`（`pred: fn(T) -> bool` fn 指针；稳定保留为真元素；仅 Copy 元素；
/// 不分配）与 `vec_swap_remove(v, index) -> T`（`index < len`；末尾补位并返回被移除元素；不分配、不析构）。
#[test]
fn vec_retain_and_swap_remove_run_and_borrow() {
    let home = target_home("vec-retain");
    let ok = source(
        "vec_retain.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn is_even(x: i64) bool {\n    return x % 2i64 == 0i64\n}\nfn is_positive(x: i64) bool {\n    return x > 0i64\n}\nfn never(_x: i64) bool {\n    return false\n}\nfn keep_bool(b: bool) bool {\n    return b\n}\nfn is_hi(s: &str) bool {\n    return s == \"hi\"\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    vec_push(v, 3i64)\n    vec_push(v, 4i64)\n    vec_push(v, 5i64)\n    vec_push(v, 6i64)\n    vec_retain(v, is_even)\n    let l1 = vec_len(v)\n    let mut r = 0i64\n    if l1 == 3usize && v[0] == 2i64 && v[1] == 4i64 && v[2] == 6i64 { r = r + 1i64 }\n    vec_retain(v, is_positive)\n    let l2 = vec_len(v)\n    vec_push(v, 8i64)\n    let l3 = vec_len(v)\n    if l2 == 3usize && l3 == 4usize && v[3] == 8i64 { r = r + 10i64 }\n    vec_retain(v, never)\n    let l4 = vec_len(v)\n    let mut b: Vec<bool> = vec_new()\n    vec_push(b, true)\n    vec_push(b, false)\n    vec_push(b, true)\n    vec_push(b, false)\n    vec_retain(b, keep_bool)\n    let l5 = vec_len(b)\n    let bok = b[0] && b[1]\n    let mut w: Vec<&str> = vec_new()\n    vec_push(w, \"a\")\n    vec_push(w, \"hi\")\n    vec_push(w, \"hi\")\n    vec_push(w, \"b\")\n    vec_retain(w, is_hi)\n    let l6 = vec_len(w)\n    if l5 == 2usize && bok && l6 == 2usize && w[0] == \"hi\" && w[1] == \"hi\" { r = r + 100i64 }\n    let mut s: Vec<i64> = vec_new()\n    vec_push(s, 1i64)\n    vec_push(s, 2i64)\n    vec_push(s, 3i64)\n    vec_push(s, 4i64)\n    let x1 = vec_swap_remove(s, 1usize)\n    let l7 = vec_len(s)\n    let x2 = vec_swap_remove(s, 0usize)\n    let x3 = vec_swap_remove(s, 1usize)\n    let l8 = vec_len(s)\n    if x1 == 2i64 && x2 == 1i64 && x3 == 4i64 && l7 == 3usize && l8 == 1usize && s[0] == 3i64 { r = r + 1000i64 }\n    let mut t: Vec<String> = vec_new()\n    vec_push(t, string_from(\"a\"))\n    vec_push(t, string_from(\"b\"))\n    vec_push(t, string_from(\"c\"))\n    let y1 = vec_swap_remove(t, 0usize)\n    let y2 = vec_swap_remove(t, 1usize)\n    let y3 = vec_pop(t)\n    let eqs = string_eq_str(y1, \"a\") && string_eq_str(y2, \"b\") && string_eq_str(y3, \"c\")\n    print(\"r=@{r} l1=@{l1} l2=@{l2} l3=@{l3} l4=@{l4} l5=@{l5} l6=@{l6} l7=@{l7} l8=@{l8} eqs=@{eqs}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "vec_retain/vec_swap_remove 应运行成功：{out}{err}"
    );
    assert_eq!(
        out.trim(),
        "r=1111 l1=3 l2=3 l3=4 l4=0 l5=2 l6=2 l7=3 l8=1 eqs=true",
        "vec_retain/vec_swap_remove 结果不符：{out}{err}"
    );

    // 陷阱：swap_remove 空 Vec / index == len → panic（exit 9）。
    for (name, body) in [
        (
            "vec_swap_empty.man",
            "fn main() i64 {\n    let mut s: Vec<i64> = vec_new()\n    let _x = vec_swap_remove(s, 0usize)\n    return 0i64\n}\n",
        ),
        (
            "vec_swap_over.man",
            "fn main() i64 {\n    let mut s: Vec<i64> = vec_new()\n    vec_push(s, 1i64)\n    let _x = vec_swap_remove(s, 1usize)\n    return 0i64\n}\n",
        ),
    ] {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    exit(9i32)\n    loop {{ }}\n}}\nextern \"C\" fn exit(code: i32)\n{body}"),
        );
        let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "{name} swap_remove 越界应 panic（exit 9）：{out}{err}"
        );
    }

    // 借用冲突：两项都写 Vec 地点，对活跃切片/`&Vec` 冲突。
    let borrow_cases: &[(&str, &str)] = &[
        (
            "vec_retain_slice.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let s = v[0..2]\n    vec_retain(v, is_even)\n    print(\"@{s[0]}\")\n}\n",
        ),
        (
            "vec_retain_ref.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let r: &Vec<i64> = &v\n    vec_retain(v, is_even)\n    print(\"@{r[0]}\")\n}\n",
        ),
        (
            "vec_swap_slice.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let s = v[0..2]\n    let x = vec_swap_remove(v, 0usize)\n    print(\"@{s[0]}\")\n}\n",
        ),
        (
            "vec_swap_ref.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let r: &Vec<i64> = &v\n    let x = vec_swap_remove(v, 0usize)\n    print(\"@{r[0]}\")\n}\n",
        ),
    ];
    for (name, body) in borrow_cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn is_even(x: i64) bool {{\n    return x % 2i64 == 0i64\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains("无法写入 `v`"),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // 负例：元素非 Copy、不可变地点、元数、谓词签名、下标类型、首参非 Vec；CS 内调用回调。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "vec_retain_owned.man",
            "fn f() {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_from(\"a\"))\n    vec_retain(v, is_hi)\n}\n",
            "E-UNSUPPORTED",
            "`vec_retain` 只支持可复制纯数据元素",
        ),
        (
            "vec_retain_immut.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    vec_retain(v, is_even)\n}\n",
            "E-TYPE-MISMATCH",
            "`vec_retain` 要修改 Vec，第一参必须是可变地点（`let mut`）",
        ),
        (
            "vec_retain_arity.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_retain(v)\n}\n",
            "E-CALL-ARITY",
            "`vec_retain` 需要 2 个参数",
        ),
        (
            "vec_retain_pred_i64.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_retain(v, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "vec_retain 的谓词需要 `fn(i64) -> bool`，却得到 `i64`",
        ),
        (
            "vec_retain_pred_ret_i64.man",
            "fn bad(x: i64) i64 {\n    return x\n}\nfn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_retain(v, bad)\n}\n",
            "E-TYPE-MISMATCH",
            "vec_retain 的谓词需要 `fn(i64) -> bool`，却得到 `fn(i64) -> i64`",
        ),
        (
            "vec_swap_immut.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    let _x = vec_swap_remove(v, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "`vec_swap_remove` 要修改 Vec，第一参必须是可变地点（`let mut`）",
        ),
        (
            "vec_swap_arity.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let _x = vec_swap_remove(v)\n}\n",
            "E-CALL-ARITY",
            "`vec_swap_remove` 需要 2 个参数",
        ),
        (
            "vec_swap_idx_i64.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    let _x = vec_swap_remove(v, 0i64)\n}\n",
            "E-TYPE-MISMATCH",
            "vec_swap_remove 的下标需要 `u64`，却得到 `i64`",
        ),
        (
            "vec_swap_first_i64.man",
            "fn f() {\n    let _x = vec_swap_remove(1i64, 0usize)\n}\n",
            "E-TYPE-MISMATCH",
            "`vec_swap_remove` 的第一个参数必须是 `Vec<T>`",
        ),
        (
            "vec_retain_cs.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let cs = critical_section_enter()\n    vec_retain(v, is_even)\n    drop(cs)\n}\n",
            "E-CS-EFFECT",
            "`vec_retain` 会调用回调",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\nfn is_even(x: i64) bool {{\n    return x % 2i64 == 0i64\n}}\nfn is_hi(s: &str) bool {{\n    return s == \"hi\"\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 260 轮核实：`&mut v[i]`（Vec 下标）/`&mut a[i]`（数组）/`&mut p.x`（字段）/`&mut s[i]`（`&mut [T]` 切片）
/// 单元素可变引用**已可用**（此前待修“未做”标注有误）；v1 词法借用：`r` 活着时读写 `v` 仍冲突。
#[test]
fn vec_mut_elem_refs_still_work() {
    let home = target_home("mut-elem-ref");
    let ok = source(
        "mut_elem_ref.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nstruct P { x: i64, y: i64 }\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    if true {\n        let r: &mut i64 = &mut v[0]\n        *r = 9i64\n    }\n    let mut a: [i64; 2] = [1i64, 2i64]\n    if true {\n        let r: &mut i64 = &mut a[0]\n        *r = 9i64\n    }\n    let mut p = P(1i64, 2i64)\n    if true {\n        let r: &mut i64 = &mut p.x\n        *r = 9i64\n    }\n    if true {\n        let s: &mut [i64] = (&mut a) as &mut [i64]\n        let r: &mut i64 = &mut s[1]\n        *r = 7i64\n    }\n    print(\"v0=@{v[0]} a0=@{a[0]} x=@{p.x} a1=@{a[1]}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "&mut v[i]/a[i]/p.x/s[i] 应运行成功：{out}{err}"
    );
    assert_eq!(
        out.trim(),
        "v0=9 a0=9 x=9 a1=7",
        "&mut 单元素引用结果不符：{out}{err}"
    );

    // v1 词法借用：`r` 活着时读 `v` 仍冲突（不是“不支持”，而是借用未结束）。
    let conflict = source(
        "mut_elem_ref_conflict.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let r: &mut i64 = &mut v[0]\n    print(\"@{v[0]}\")\n    *r = 9i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &conflict);
    assert!(!ok, "r 活着时读 v 应冲突");
    assert!(
        stderr.contains("E-BORROW-CONFLICT"),
        "借用冲突诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 261 轮：`vec_sort(v)`——原地升序插入排序（稳定）；元素仅整数（按符号性）/`char`（按码位）/
/// `&str`（按内容字节序）；不分配、不析构；其它类型 `E-UNSUPPORTED`；写 Vec 地点（对活跃借用冲突）；
/// 无分配效果，CS 内允许。
#[test]
fn vec_sort_run_and_borrow() {
    let home = target_home("vec-sort");
    let ok = source(
        "vec_sort.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut r = 0i64\n    let mut a: Vec<i64> = vec_new()\n    vec_push(a, 3i64)\n    vec_push(a, 1i64)\n    vec_push(a, 4i64)\n    vec_push(a, 1i64)\n    vec_push(a, 5i64)\n    vec_push(a, 9i64)\n    vec_push(a, 2i64)\n    vec_push(a, 6i64)\n    vec_sort(a)\n    if vec_len(a) == 8usize && a[0] == 1i64 && a[1] == 1i64 && a[2] == 2i64 && a[3] == 3i64 && a[4] == 4i64 && a[5] == 5i64 && a[6] == 6i64 && a[7] == 9i64 { r = r + 1i64 }\n    let mut b: Vec<u64> = vec_new()\n    vec_push(b, 5u64)\n    vec_push(b, 1u64)\n    vec_push(b, 9u64)\n    vec_push(b, 3u64)\n    vec_sort(b)\n    let mut c: Vec<i32> = vec_new()\n    vec_push(c, 7i32)\n    vec_push(c, -3i32)\n    vec_push(c, 0i32)\n    vec_push(c, -1i32)\n    vec_sort(c)\n    let mut d: Vec<char> = vec_new()\n    vec_push(d, 'z')\n    vec_push(d, 'é')\n    vec_push(d, 'a')\n    vec_push(d, 'z')\n    vec_sort(d)\n    let mut e: Vec<&str> = vec_new()\n    vec_push(e, \"pear\")\n    vec_push(e, \"apple\")\n    vec_push(e, \"fig\")\n    vec_push(e, \"apple\")\n    vec_push(e, \"é\")\n    vec_sort(e)\n    if b[0] == 1u64 && b[3] == 9u64 { r = r + 10i64 }\n    if c[0] == -3i32 && c[1] == -1i32 && c[2] == 0i32 && c[3] == 7i32 { r = r + 100i64 }\n    if d[0] == 'a' && d[1] == 'z' && d[2] == 'z' && d[3] == 'é' { r = r + 1000i64 }\n    if e[0] == \"apple\" && e[1] == \"apple\" && e[2] == \"fig\" && e[3] == \"pear\" && e[4] == \"é\" { r = r + 10000i64 }\n    let mut f: Vec<i64> = vec_new()\n    vec_sort(f)\n    vec_push(f, 2i64)\n    vec_push(f, 1i64)\n    vec_sort(f)\n    vec_push(f, 3i64)\n    if vec_len(f) == 3usize && f[0] == 1i64 && f[1] == 2i64 && f[2] == 3i64 { r = r + 100000i64 }\n    print(\"r=@{r}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "vec_sort 应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "r=111111",
        "vec_sort 结果不符（i64/u64/i32/char/&str/空+追加）：{out}{err}"
    );

    // 借用冲突：写 Vec 地点，对活跃切片 / `&Vec` 冲突。
    for (name, body) in [
        (
            "vec_sort_slice.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 2i64)\n    vec_push(v, 1i64)\n    let s = v[0..2]\n    vec_sort(v)\n    print(\"@{s[0]}\")\n}\n",
        ),
        (
            "vec_sort_ref.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 2i64)\n    let r: &Vec<i64> = &v\n    vec_sort(v)\n    print(\"@{r[0]}\")\n}\n",
        ),
    ] {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报借用冲突");
        assert!(
            stderr.contains("E-BORROW-CONFLICT") && stderr.contains("无法写入 `v`"),
            "{name} 借用诊断不对：{stderr}"
        );
    }

    // CS 内允许：`vec_sort` 无分配/无析构/无外部调用（`&str` 只读比较）。
    let cs_ok = source(
        "vec_sort_cs.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 2i64)\n    vec_push(v, 1i64)\n    let cs = critical_section_enter()\n    vec_sort(v)\n    drop(cs)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &cs_ok);
    assert!(ok, "vec_sort 在 CS 内应允许：{stderr}");

    // 负例：不可变地点、元数（0/2）、首参非 Vec、非支持元素类型。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "vec_sort_immut.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    vec_sort(v)\n}\n",
            "E-TYPE-MISMATCH",
            "`vec_sort` 要修改 Vec，第一参必须是可变地点（`let mut`）",
        ),
        (
            "vec_sort_arity0.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_sort()\n}\n",
            "E-CALL-ARITY",
            "`vec_sort` 需要 1 个参数",
        ),
        (
            "vec_sort_arity2.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_sort(v, 1i64)\n}\n",
            "E-CALL-ARITY",
            "`vec_sort` 需要 1 个参数",
        ),
        (
            "vec_sort_first_i64.man",
            "fn f() {\n    vec_sort(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "`vec_sort` 的第一个参数必须是 `Vec<T>`",
        ),
        (
            "vec_sort_nested_vec.man",
            "fn f() {\n    let mut v: Vec<Vec<i64>> = vec_new()\n    vec_sort(v)\n}\n",
            "E-UNSUPPORTED",
            "`Vec<Vec<i64>>` 不支持",
        ),
        (
            "vec_sort_box2.man",
            "fn f() {\n    let mut v: Vec<Box<i64>> = vec_new()\n    vec_sort(v)\n}\n",
            "E-UNSUPPORTED",
            "`Vec<Box<i64>>` 不支持",
        ),
        (
            "vec_sort_box.man",
            "fn f() {\n    let mut v: Vec<Box<i64>> = vec_new()\n    vec_sort(v)\n}\n",
            "E-UNSUPPORTED",
            "`Vec<Box<i64>>` 不支持",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B6-R9（GL-11c）：`vec_sort(v)` 支持 `bool` 元素（false < true）——`bool` 占 1 字节（LLVM i8，值 0/1），
/// codegen 排序 helper 用无符号比较（`icmp ugt i8`）；与 `vec_binary_search`/`vec_position` 配套：
/// 排序后 false 在前、true 在后；不分配、CS 内允许；不可排序元素（`Vec<Vec<i64>>` 等）仍 `E-UNSUPPORTED`。
#[test]
fn vec_sort_bool_run_and_gate() {
    let home = target_home("vec-sort-bool");
    let ok = source(
        "vec_sort_bool.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<bool> = vec_new()\n    vec_push(v, true)\n    vec_push(v, false)\n    vec_push(v, true)\n    vec_push(v, false)\n    vec_sort(v)\n    let i0: i64 = vec_binary_search(v, false)\n    let i1: i64 = vec_binary_search(v, true)\n    let p0: i64 = vec_position(v, false)\n    print(\"@{i0} @{i1} @{p0} @{v[0]} @{v[1]} @{v[2]} @{v[3]}\")\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "Vec<bool> vec_sort 应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "1 2 0 false false true true",
        "Vec<bool> vec_sort 结果不符（false 在前/true 在后 + binary_search/position）：{out}{err}"
    );

    // CS 内允许（无分配/无析构/无外部调用；bool 比较为纯整数比较）。
    let cs_ok = source(
        "vec_sort_bool_cs.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<bool> = vec_new()\n    vec_push(v, true)\n    vec_push(v, false)\n    let cs = critical_section_enter()\n    vec_sort(v)\n    drop(cs)\n}\n",
    );
    let (ok_cs, stderr) = compile(&["--check"], &cs_ok);
    assert!(ok_cs, "Vec<bool> vec_sort 在 CS 内应允许：{stderr}");

    // 不可排序元素仍拒：`Vec<Vec<i64>>`。
    let bad = source(
        "vec_sort_nested_vec_neg.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<Vec<i64>> = vec_new()\n    vec_sort(v)\n}\n",
    );
    let (ok_bad, stderr) = compile(&["--check"], &bad);
    assert!(!ok_bad, "Vec<Vec<i64>> 排序应被拒绝");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("`Vec<Vec<i64>>` 不支持"),
        "Vec<Vec<i64>> 诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B6-R10（GL-11c）：`vec_sort(v)` 支持 `String` 元素（按内容字节序，与 `&str` 同序）——`String` 占 24 字节
/// `{ptr,len,cap}`，helper 只搬移元素、比较提取 ptr/len 复用 `@__man_str_cmp`（`need_str_cmp` 随之置位）；
/// 不分配/不析构、稳定；`Vec<Box<i64>>` 等不可排序元素仍 `E-UNSUPPORTED`。
/// 观察：`for x in &v { print("@{string_len(x)};") }`（`[bbbb,a,ccc,dd]` 内容序 → a,bbbb,ccc,dd → 长度 `1;4;3;2;`）。
#[test]
fn vec_sort_string_run_and_gate() {
    let home = target_home("vec-sort-str");
    let ok = source(
        "vec_sort_string.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_from(\"bbbb\"))\n    vec_push(v, string_from(\"a\"))\n    vec_push(v, string_from(\"ccc\"))\n    vec_push(v, string_from(\"dd\"))\n    vec_sort(v)\n    for x in &v {\n        print(\"@{string_len(x)};\")\n    }\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "Vec<String> vec_sort 应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "1;4;3;2;",
        "Vec<String> vec_sort 结果不符（内容序 a<bbbb<ccc<dd → 长度 1;4;3;2;）：{out}{err}"
    );

    // CS 内允许：只搬移 24B 元素 + 调纯比较 `__man_str_cmp`，无分配/无析构。
    let cs_ok = source(
        "vec_sort_string_cs.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_from(\"b\"))\n    vec_push(v, string_from(\"a\"))\n    let cs = critical_section_enter()\n    vec_sort(v)\n    drop(cs)\n}\n",
    );
    let (ok_cs, stderr) = compile(&["--check"], &cs_ok);
    assert!(ok_cs, "Vec<String> vec_sort 在 CS 内应允许：{stderr}");

    // 不可排序元素仍拒：`Vec<Box<i64>>`。
    let bad = source(
        "vec_sort_box_neg.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<Box<i64>> = vec_new()\n    vec_sort(v)\n}\n",
    );
    let (ok_bad, stderr) = compile(&["--check"], &bad);
    assert!(!ok_bad, "Vec<Box<i64>> 排序应被拒绝");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("`Vec<Box<i64>>` 不支持"),
        "Vec<Box<i64>> 诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B6-R12（GL-11c）：`vec_sort(v)` 支持浮点（`f64`/`f32`）——排序总序：**NaN 最大（排最后）**；-0.0 与 +0.0
/// 比较相等（不换位，稳定）；其余按数值升序（`fcmp ogt`；helper 用 `uno`/`ogt` + 布尔组合处理 NaN）。
/// 不分配、CS 内允许（纯 fcmp）；`Vec<Box<i64>>` 等不可排序元素仍 `E-UNSUPPORTED`。
/// 观察：`v[i]` 可读 Copy 的浮点元素 → `print("@{v[0]} …")`（`[3.5,-1.0,2.25,0.0]` → `-1 0 2.25 3.5`）。
#[test]
fn vec_sort_float_run_and_gate() {
    let home = target_home("vec-sort-float");
    let ok = source(
        "vec_sort_float.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<f64> = vec_new()\n    vec_push(v, 3.5f64)\n    vec_push(v, -1.0f64)\n    vec_push(v, 2.25f64)\n    vec_push(v, 0.0f64)\n    vec_sort(v)\n    print(\"@{v[0]} @{v[1]} @{v[2]} @{v[3]}\")\n    let z: f64 = 0.0f64\n    let nan: f64 = z / z\n    let mut w: Vec<f64> = vec_new()\n    vec_push(w, 3.5f64)\n    vec_push(w, nan)\n    vec_push(w, -1.0f64)\n    vec_push(w, nan)\n    vec_push(w, 2.0f64)\n    vec_sort(w)\n    print(\"| @{w[0]} @{w[1]} @{w[2]} @{w[3]} @{w[4]}\")\n    let mut u: Vec<f32> = vec_new()\n    vec_push(u, 2.25f32)\n    vec_push(u, 0.5f32)\n    vec_push(u, -3.0f32)\n    vec_sort(u)\n    print(\"| @{u[0]} @{u[1]} @{u[2]}\")\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "浮点 vec_sort 应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "-1 0 2.25 3.5| -1 2 3.5 NaN NaN| -3 0.5 2.25",
        "浮点 vec_sort 结果不符（f64 升序 / NaN 排最后 / f32 升序）：{out}{err}"
    );

    // CS 内允许：纯 fcmp，无分配/无析构/无外部调用。
    let cs_ok = source(
        "vec_sort_float_cs.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<f64> = vec_new()\n    vec_push(v, 2.0f64)\n    vec_push(v, 1.0f64)\n    let cs = critical_section_enter()\n    vec_sort(v)\n    drop(cs)\n}\n",
    );
    let (ok_cs, stderr) = compile(&["--check"], &cs_ok);
    assert!(ok_cs, "浮点 vec_sort 在 CS 内应允许：{stderr}");
    let _ = std::fs::remove_dir_all(&home);
}

/// B6-R13（GL-11c）：浮点查找——`vec_contains`/`vec_position`/`vec_binary_search` 支持 `f64`/`f32` 元素，
/// 与 R12 `vec_sort` 总序配套：`vec_contains`/`vec_position` 用 IEEE `fcmp oeq`（-0/+0 相等；NaN 不等于 NaN →
/// contains/position NaN 为 false/-1）；`vec_binary_search` 用同排序总序（NaN 最大：非 NaN 元素 < NaN → 右移；
/// 遇到 NaN 元素视为相等返回其下标；-0/+0 相等）。
#[test]
fn vec_search_float_run_and_gate() {
    let home = target_home("vec-search-float");
    let ok = source(
        "vec_search_float.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<f64> = vec_new()\n    vec_push(v, 3.5f64)\n    vec_push(v, -1.0f64)\n    vec_push(v, 2.25f64)\n    vec_push(v, 0.0f64)\n    vec_sort(v)\n    let c1: bool = vec_contains(v, 2.25f64)\n    let c2: bool = vec_contains(v, 9.0f64)\n    let p1: i64 = vec_position(v, 2.25f64)\n    let p2: i64 = vec_position(v, 0.0f64)\n    let b1: i64 = vec_binary_search(v, 2.25f64)\n    let b2: i64 = vec_binary_search(v, -1.0f64)\n    let b3: i64 = vec_binary_search(v, 9.0f64)\n    print(\"@{c1} @{c2} @{p1} @{p2} @{b1} @{b2} @{b3}\")\n    let z: f64 = 0.0f64\n    let nan: f64 = z / z\n    let mut w: Vec<f64> = vec_new()\n    vec_push(w, 3.5f64)\n    vec_push(w, nan)\n    vec_push(w, -1.0f64)\n    vec_push(w, nan)\n    vec_push(w, 2.0f64)\n    vec_sort(w)\n    let c3: bool = vec_contains(w, 2.0f64)\n    let c4: bool = vec_contains(w, nan)\n    let p3: i64 = vec_position(w, 3.5f64)\n    let p4: i64 = vec_position(w, nan)\n    let b4: i64 = vec_binary_search(w, 3.5f64)\n    let b5: i64 = vec_binary_search(w, 9.0f64)\n    let b6: i64 = vec_binary_search(w, nan)\n    print(\"| @{c3} @{c4} @{p3} @{p4} @{b4} @{b5} @{b6}\")\n    let mut u: Vec<f32> = vec_new()\n    vec_push(u, 2.25f32)\n    vec_push(u, 0.5f32)\n    vec_push(u, -3.0f32)\n    vec_sort(u)\n    let c5: bool = vec_contains(u, 0.5f32)\n    let b7: i64 = vec_binary_search(u, 2.25f32)\n    print(\"| @{c5} @{b7}\")\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "浮点查找应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "true false 2 1 2 0 -1| true false 2 -1 2 -1 4| true 2",
        "浮点查找结果不符（f64 升序查找 / NaN 总序：contains NaN=false、position NaN=-1、bsearch NaN=4；f32）：{out}{err}"
    );

    // 不支持元素仍拒：`Vec<Vec<i64>>` 查找。
    let bad = source(
        "vec_search_nested_neg.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<Vec<i64>> = vec_new()\n    let b = vec_contains(v, vec_new())\n}\n",
    );
    let (ok_bad, stderr) = compile(&["--check"], &bad);
    assert!(!ok_bad, "Vec<Vec<i64>> 查找应被拒绝");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("`Vec<Vec<i64>>` 不支持"),
        "Vec<Vec<i64>> 查找诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B6-R11（GL-11c）：`Vec<String>` 的查找——`vec_contains`/`vec_position`/`vec_binary_search` 支持 `String` 元素
/// （按内容；查找值 `&str`/`&String` 隐式转 `&str`；`String` 元素 24B，helper 提取 ptr/len 与 `&str` 值比较：
/// `@__man_str_eq` / `@__man_str_cmp`，`need_eq`/`need_str_cmp` 随之置位）。与 R10 `vec_sort(Vec<String>)` 配套。
#[test]
fn vec_search_string_run_and_gate() {
    let home = target_home("vec-search-str");
    let ok = source(
        "vec_search_string.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut v: Vec<String> = vec_new()\n    vec_push(v, string_from(\"bbbb\"))\n    vec_push(v, string_from(\"a\"))\n    vec_push(v, string_from(\"ccc\"))\n    vec_push(v, string_from(\"dd\"))\n    vec_sort(v)\n    let c1: bool = vec_contains(v, \"ccc\")\n    let c2: bool = vec_contains(v, \"zzz\")\n    let p1: i64 = vec_position(v, \"dd\")\n    let p2: i64 = vec_position(v, \"a\")\n    let b1: i64 = vec_binary_search(v, \"bbbb\")\n    let b2: i64 = vec_binary_search(v, \"dd\")\n    let b3: i64 = vec_binary_search(v, \"zzz\")\n    print(\"@{c1} @{c2} @{p1} @{p2} @{b1} @{b2} @{b3}\")\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "Vec<String> 查找应运行成功：{out}{err}");
    assert_eq!(
        out.trim(),
        "true false 3 0 1 3 -1",
        "Vec<String> 查找结果不符（排序后 a,bbbb,ccc,dd：contains ccc/zzz、position dd/a、bsearch bbbb/dd/zzz）：{out}{err}"
    );

    // 不支持元素仍拒：`Vec<Box<i64>>` 的 contains（文案已含浮点/String 支持）。
    let bad = source(
        "vec_search_box_neg.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<Box<i64>> = vec_new()\n    let b = vec_contains(v, box_new(1i64))\n}\n",
    );
    let (ok_bad, stderr) = compile(&["--check"], &bad);
    assert!(!ok_bad, "Vec<Box<i64>> 查找应被拒绝");
    assert!(
        stderr.contains("E-UNSUPPORTED")
            && stderr.contains("`Vec<Box<i64>>` 不支持")
            && stderr.contains("String"),
        "Vec<Box<i64>> 查找诊断不对：{stderr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 263 轮：`vec_contains(v, x) -> bool` 与 `vec_position(v, x) -> i64`——线性查找；只读 Vec；
/// 元素仅整数/`bool`/`char`/`&str`（`&str` 按内容，查找值 `&String` 隐式转 `&str`）；返回首个匹配
/// 下标（未找到 -1）；不分配；CS 内允许；读借用不冲突；其它元素类型 `E-UNSUPPORTED`。
#[test]
fn vec_contains_position_run_and_borrow() {
    let home = target_home("vec-find");
    let ok = source(
        "vec_find.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let mut r = 0i64\n    let mut a: Vec<i64> = vec_new()\n    vec_push(a, 10i64)\n    vec_push(a, 20i64)\n    vec_push(a, 30i64)\n    vec_push(a, 20i64)\n    let c1 = vec_contains(a, 20i64)\n    let c2 = vec_contains(a, 99i64)\n    let p1 = vec_position(a, 20i64)\n    let p2 = vec_position(a, 30i64)\n    let p3 = vec_position(a, 99i64)\n    let im: Vec<i64> = vec_new()\n    let c3 = vec_contains(im, 1i64)\n    let p4 = vec_position(im, 1i64)\n    if c1 && !c2 && p1 == 1i64 && p2 == 2i64 && p3 == -1i64 && !c3 && p4 == -1i64 { r = r + 1i64 }\n    let mut b: Vec<bool> = vec_new()\n    vec_push(b, true)\n    vec_push(b, false)\n    if vec_contains(b, false) && vec_position(b, true) == 0i64 && vec_position(b, false) == 1i64 { r = r + 10i64 }\n    let mut ch: Vec<char> = vec_new()\n    vec_push(ch, 'a')\n    vec_push(ch, 'é')\n    vec_push(ch, 'z')\n    if vec_contains(ch, 'é') && vec_position(ch, 'z') == 2i64 && !vec_contains(ch, 'q') { r = r + 100i64 }\n    let mut s: Vec<&str> = vec_new()\n    vec_push(s, \"pear\")\n    vec_push(s, \"apple\")\n    vec_push(s, \"fig\")\n    vec_push(s, \"apple\")\n    if vec_contains(s, \"fig\") && vec_position(s, \"apple\") == 1i64 && !vec_contains(s, \"kiwi\") && vec_position(s, \"kiwi\") == -1i64 { r = r + 1000i64 }\n    let t = string_from(\"fig\")\n    if vec_contains(s, &t) { r = r + 10000i64 }\n    print(\"r=@{r} c1=@{c1} p1=@{p1} p3=@{p3}\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "vec_contains/vec_position 应运行成功：{out}{err}"
    );
    assert_eq!(
        out.trim(),
        "r=11111 c1=true p1=1 p3=-1",
        "vec_contains/vec_position 结果不符（i64/bool/char/&str/空/首个匹配/未找到）：{out}{err}"
    );

    // 只读性质：`&v` 活跃时仍可查找；CS 内允许（无分配/无析构/无回调）。
    for (name, body) in [
        (
            "vec_find_ref_alive.man",
            "fn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let r: &Vec<i64> = &v\n    let b = vec_contains(v, 1i64)\n    print(\"@{r[0]} @{b}\")\n}\n",
        ),
        (
            "vec_find_cs.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    let cs = critical_section_enter()\n    let b = vec_contains(v, 1i64)\n    let i = vec_position(v, 1i64)\n    drop(cs)\n    if b && i == -1i64 { }\n}\n",
        ),
    ] {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(ok, "{name} 应编译通过（只读查找）：{stderr}");
    }

    // 负例：不支持元素、元数（1/3）、首参非 Vec、查找值类型不匹配。
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "vec_find_f64.man",
            "fn f() {\n    let mut v: Vec<Box<i64>> = vec_new()\n    let b = vec_contains(v, box_new(1i64))\n}\n",
            "E-UNSUPPORTED",
            "`vec_contains` 只支持整数/浮点/`bool`/`char`/`&str`/`String` 元素，`Vec<Box<i64>>` 不支持",
        ),
        (
            "vec_find_f64_position.man",
            "fn f() {\n    let mut v: Vec<Box<i64>> = vec_new()\n    let i = vec_position(v, box_new(1i64))\n}\n",
            "E-UNSUPPORTED",
            "`vec_position` 只支持整数/浮点/`bool`/`char`/`&str`/`String` 元素，`Vec<Box<i64>>` 不支持",
        ),
        (
            "vec_find_arity1.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    let b = vec_contains(v)\n}\n",
            "E-CALL-ARITY",
            "`vec_contains` 需要 2 个参数：`vec_contains(v, x)`",
        ),
        (
            "vec_find_arity3.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    let i = vec_position(v, 1i64, 2i64)\n}\n",
            "E-CALL-ARITY",
            "`vec_position` 需要 2 个参数：`vec_position(v, x)`",
        ),
        (
            "vec_find_first_i64.man",
            "fn f() {\n    let i = vec_position(1i64, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "`vec_position` 的第一个参数必须是 `Vec<T>`",
        ),
        (
            "vec_find_x_wrong.man",
            "fn f() {\n    let v: Vec<i64> = vec_new()\n    let b = vec_contains(v, 1i32)\n}\n",
            "E-TYPE-MISMATCH",
            "vec_contains 的查找值需要 `i64`，却得到 `i32`",
        ),
        (
            "vec_find_str_x_wrong.man",
            "fn f() {\n    let v: Vec<&str> = vec_new()\n    let b = vec_contains(v, 1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "vec_contains 的查找值需要 `&str`，却得到 `i64`",
        ),
    ];
    for (name, body, code_want, needle) in cases {
        let src = source(
            name,
            &format!("#[panic_handler]\nfn on_panic() ! {{\n    loop {{ }}\n}}\n{body}"),
        );
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "{name} 应报错");
        assert!(
            stderr.contains(code_want) && stderr.contains(needle),
            "{name} 诊断不对（期望 {code_want}/{needle}）：{stderr}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// L8c 负例：`vec_push` 要可变地点、元素类型必须匹配。
#[test]
fn vec_push_rules_are_enforced() {
    let not_mut = source(
        "vec_not_mut.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &not_mut);
    assert!(!ok, "不可变 Vec 的 push 必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");

    let wrong_elem = source(
        "vec_wrong_elem.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f() {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i32)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &wrong_elem);
    assert!(!ok, "push 元素类型不匹配必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");
}

/// L9a：函数指针 —— 取地址、间接调用、当参数传递。
#[test]
fn function_pointers_call_through() {
    let home = target_home("fnptr");
    let src = source(
        "fnptr.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn double(x: i64) i64 {\n    return x * 2i64\n}\n\nfn apply(f: fn(i64) -> i64, x: i64) i64 {\n    return f(x)\n}\n\nfn main() i64 {\n    let f: fn(i64) -> i64 = double\n    let a = f(21i64)\n    let b = apply(double, 10i64)\n    if a == 42i64 && b == 20i64 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "函数指针调用不对（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L9a 负例：签名不匹配、对非函数指针调用都要报错（不静默）。
#[test]
fn function_pointer_rules_are_enforced() {
    let wrong_sig = source(
        "fnptr_sig.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn double(x: i64) i64 {\n    return x * 2i64\n}\nfn main() i64 {\n    let f: fn(i32) -> i64 = double\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &wrong_sig);
    assert!(!ok, "函数签名不匹配必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");

    let call_i64 = source(
        "fnptr_call.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x: i64 = 1i64\n    return x(2i64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &call_i64);
    assert!(!ok, "调用 i64 必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");
}

/// D57：`fence(order)` —— seq_cst/acq_rel 等发 IR fence，Relaxed(0) 是 no-op。
#[test]
fn fence_emits_barrier_and_runs() {
    let home = target_home("fence");
    let src = source(
        "fence_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    fence(4u32)\n    fence(0u32)\n    return 0i64\n}\n",
    );
    let (ir_code, ir_out, ir_err) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(ir_code, Some(0), "fence 程序应编译：{ir_err}");
    assert!(
        ir_out.contains("fence seq_cst"),
        "IR 里应有 fence seq_cst：{ir_out}"
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "fence 运行应成功：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D57 负例：`fence` 只收编译期常量 0..=4。
#[test]
fn fence_order_rules_are_enforced() {
    let out_of_range = source(
        "fence_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    fence(5u32)\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &out_of_range);
    assert!(!ok, "fence(5) 必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");

    let not_const = source(
        "fence_var.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let o: u32 = 4u32\n    fence(o)\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &not_const);
    assert!(!ok, "非编译期内存序必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");
}

/// D57：`Volatile<T>`/`Mmio<T>` —— 读写必须发 volatile load/store 且运行正确。
#[test]
fn volatile_and_mmio_emit_volatile_ops() {
    let home = target_home("volatile");
    let src = source(
        "volatile_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut reg: Volatile<u32> = volatile_new(0u32)\n    unsafe {\n        volatile_write(reg, 7u32)\n    }\n    let mut v: u32 = 0u32\n    unsafe {\n        v = volatile_read(reg)\n    }\n    let mut io: Mmio<u16> = mmio_new(0u16)\n    unsafe {\n        mmio_write(io, 300u16)\n    }\n    let mut w: u16 = 0u16\n    unsafe {\n        w = mmio_read(io)\n    }\n    if v == 7u32 && w == 300u16 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (ir_code, ir_out, ir_err) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(ir_code, Some(0), "volatile 程序应编译：{ir_err}");
    assert!(
        ir_out.contains("load volatile") && ir_out.contains("store volatile"),
        "IR 里必须有 volatile load/store：{ir_out}"
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "volatile 运行应成功：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D57 负例：volatile 访问必须在 unsafe 里、参数类型必须是包装类型。
#[test]
fn volatile_rules_are_enforced() {
    let no_unsafe = source(
        "vol_unsafe.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let reg: Volatile<u32> = volatile_new(0u32)\n    let v = volatile_read(reg)\n    let _ = v\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_unsafe);
    assert!(!ok, "volatile 读不在 unsafe 里必须报错");
    assert!(stderr.contains("E-UNSAFE-REQUIRED"), "错误码不对：{stderr}");

    let wrong_ty = source(
        "vol_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x: u32 = 1u32\n    let mut v: u32 = 0u32\n    unsafe {\n        v = volatile_read(x)\n    }\n    let _ = v\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &wrong_ty);
    assert!(!ok, "对非包装类型做 volatile 读必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");
}

/// D75：手动释放内建（`string_free`/`vec_free`）必须显式 `unsafe`；作用域自动清理不受影响。
#[test]
fn free_builtins_require_unsafe() {
    let safe_string = source(
        "free_safe_string.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let s = string_new()\n    string_free(s)\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &safe_string);
    assert!(!ok, "安全上下文里的 string_free 必须报错");
    assert!(stderr.contains("E-UNSAFE-REQUIRED"), "错误码不对：{stderr}");

    let safe_vec = source(
        "free_safe_vec.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let v: Vec<i64> = vec_new()\n    vec_free(v)\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &safe_vec);
    assert!(!ok, "安全上下文里的 vec_free 必须报错");
    assert!(stderr.contains("E-UNSAFE-REQUIRED"), "错误码不对：{stderr}");

    let wrapped = source(
        "free_unsafe_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let s = string_new()\n    let v: Vec<i64> = vec_new()\n    unsafe {\n        string_free(s)\n        vec_free(v)\n    }\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &wrapped);
    assert!(ok, "unsafe 里的 string_free/vec_free 应通过：{stderr}");
}

/// D57：`#[repr(packed)]` 结构体 —— 字段无填充、读写用 align 1（不能错值）。
#[test]
fn packed_struct_field_access_runs() {
    let home = target_home("packed");
    let src = source(
        "packed_rt.man",
        "#[repr(packed)]\nstruct Regs {\n    a: u8,\n    b: u64,\n}\n\n#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut r: Regs = Regs(1u8, 2u64)\n    let x = r.a\n    let y = r.b\n    r.b = 5u64\n    let z = r.b\n    if x == 1u8 && y == 2u64 && z == 5u64 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (ir_code, ir_out, ir_err) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(ir_code, Some(0), "packed 程序应编译：{ir_err}");
    assert!(
        ir_out.contains("type <{") || ir_out.contains("type < {"),
        "packed struct 的 LLVM 类型必须是 <{{...}}>：{ir_out}"
    );
    assert!(
        ir_out.contains("align 1"),
        "packed 访问必须带 align 1：{ir_out}"
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "packed 读写值不对（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// D57 负例：`repr(packed)` 只能写在 struct 上。
#[test]
fn packed_on_enum_is_rejected() {
    let src = source(
        "packed_enum.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n#[repr(packed)]\nenum E {\n    A,\n    B,\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "enum 上的 packed 必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");
}

/// D57：`Cap<Mmio<T>>` —— 能力句柄 + volatile 读写（内核/引导代码铸能力）。
#[test]
fn cap_mmio_access_runs() {
    let home = target_home("cap-mmio");
    let src = source(
        "cap_mmio.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut regs: [u32; 4] = [0u32; 4]\n    let addr: usize = (&mut regs as *mut [u32; 4]) as usize\n    let mut ok: i64 = 1i64\n    unsafe {\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)\n        cap_mmio_write(cap, 1usize, 7u32)\n        let v = cap_mmio_read(cap, 1usize)\n        if v == 7u32 {\n            ok = 0i64\n        }\n    }\n    return ok\n}\n",
    );
    let (ir_code, ir_out, ir_err) = run_in(&home, &["--emit-ir", src.to_str().expect("utf8")]);
    assert_eq!(ir_code, Some(0), "cap mmio 程序应编译：{ir_err}");
    assert!(ir_out.contains("inttoptr"), "铸能力应有 inttoptr：{ir_out}");
    assert!(ir_out.contains("volatile"), "读写必须 volatile：{ir_out}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "cap mmio 读写往返不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D57 负例：`Cap<Mmio<T>>` 访问必须 unsafe、类型必须是能力、铸能力要有上下文。
#[test]
fn cap_mmio_rules_are_enforced() {
    let no_unsafe = source(
        "cap_no_unsafe.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(cap: Cap<Mmio<u32>>) u32 {\n    return cap_mmio_read(cap, 0usize)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_unsafe);
    assert!(!ok, "cap_mmio_read 不在 unsafe 里必须报错");
    assert!(stderr.contains("E-UNSAFE-REQUIRED"), "错误码不对：{stderr}");

    let wrong_ty = source(
        "cap_wrong.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(x: u32) u32 {\n    let mut v: u32 = 0u32\n    unsafe {\n        v = cap_mmio_read(x, 0usize)\n    }\n    return v\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &wrong_ty);
    assert!(!ok, "对非能力调用 cap_mmio_read 必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");

    let no_ctx = source(
        "cap_noctx.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(addr: usize) i64 {\n    unsafe {\n        let cap = cap_from_mmio(addr)\n        let _ = cap\n    }\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_ctx);
    assert!(!ok, "cap_from_mmio 没有类型上下文必须报错");
    assert!(stderr.contains("E-INFER-AMBIGUOUS"), "错误码不对：{stderr}");
}

/// L9b：不捕获环境的闭包 = 函数指针（含零参闭包、当实参传递）。
#[test]
fn non_capturing_closures_are_function_pointers() {
    let home = target_home("closure");
    let src = source(
        "closure_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn apply(f: fn(i64) -> i64, x: i64) i64 {\n    return f(x)\n}\n\nfn main() i64 {\n    let inc: fn(i64) -> i64 = |x: i64| -> i64 {\n        return x + 1i64\n    }\n    let a = inc(41i64)\n    let b = apply(|x: i64| -> i64 {\n        return x * 2i64\n    }, 21i64)\n    let noop: fn() -> () = || -> () {\n        return\n    }\n    noop()\n    if a == 42i64 && b == 42i64 {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "不捕获闭包调用不对（期望退出码 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// D67 S3：捕获闭包 = 创建时快照（改原变量后闭包仍看旧值），且多参数可用。
#[test]
fn capturing_closures_snapshot_values() {
    let home = target_home("closure-capture");
    let src = source(
        "closure_capture.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut n: i64 = 1i64
    let f = |x: i64| -> i64 { return x + n }
    n = 100i64
    if f(1i64) != 2i64 { return 1i64 }
    let g = |x: i64, y: i64| -> i64 { return x * y + n }
    if g(2i64, 3i64) != 106i64 { return 2i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "捕获闭包快照语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D67 S3：嵌套闭包——内层闭包捕获外层闭包捕获到的值（逐层穿透）。
#[test]
fn nested_closures_capture_through_outer_env() {
    let home = target_home("closure-nested");
    let src = source(
        "closure_nested.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let a: i64 = 10i64
    let outer = |x: i64| -> i64 {
        let inner = |y: i64| -> i64 { return y + a }
        return inner(x) + 1i64
    }
    if outer(1i64) != 12i64 { return 1i64 }
    if outer(2i64) != 13i64 { return 2i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "嵌套捕获闭包语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}
/// L8c：`Vec` 常用操作（pop/set/clear）端到端。
#[test]
fn vec_pop_set_clear_runs() {
    let home = target_home("vec-ops");
    let src = source(
        "vec_ops.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 10i64)\n    vec_push(v, 20i64)\n    vec_push(v, 30i64)\n    vec_set(v, 1usize, 22i64)\n    let a = vec_get(v, 1usize)\n    let p = vec_pop(v)\n    let n = vec_len(v)\n    vec_clear(v)\n    let m = vec_len(v)\n    unsafe { vec_free(v) }\n    if a == 22i64 && p == 30i64 && n == 2usize && m == 0usize {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Vec pop/set/clear 语义不对（期望 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L8c 失败语义：空 Vec 的 `vec_pop` 必须 trap（不能读到垃圾）。
#[test]
fn vec_pop_on_empty_traps() {
    let home = target_home("vec-pop-oob");
    let src = source(
        "vec_pop_empty.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    return vec_pop(v)\n}\n",
    );
    let mut child = spawn_run(lanc(), &src, &home);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut exited = None;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("try_wait") {
            exited = Some(status);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if exited.is_some() {
        panic!("空 Vec 的 pop 应 trap；进程却退出了：{exited:?}");
    }
    kill_process_tree(&mut child);
    let _ = std::fs::remove_dir_all(&home);
}

/// L8b：`String` 追加 + 按字节比较（含倍增增长边界）。
#[test]
fn string_push_and_eq_runs() {
    let home = target_home("string-ops");
    let src = source(
        "string_ops.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut s: String = string_new()\n    string_push_str(s, \"he\")\n    string_push_str(s, \"llo\")\n    string_push_str(s, \" world\")\n    let n = string_len(s)\n    let eq1 = string_eq_str(s, \"hello world\")\n    let mut t: String = string_from(\"hello world\")\n    let eq2 = string_eq(s, t)\n    let eq3 = str_eq(\"abc\", \"abc\")\n    let eq4 = str_eq(\"abc\", \"abd\")\n    let mut i: i64 = 0i64\n    while i < 20i64 {\n        string_push_str(s, \"x\")\n        i = i + 1i64\n    }\n    let grown = string_len(s)\n    unsafe { string_free(s) }\n    unsafe { string_free(t) }\n    if n == 11usize && eq1 && eq2 && eq3 && !eq4 && grown == 31usize {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "String 追加/比较不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// L5-format D：`format(fmt) -> String` —— 编译期展开，运行期不解析格式串。
#[test]
fn format_builds_string_from_interpolation() {
    let home = target_home("format");
    let src = source(
        "format_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let x: i64 = 42i64\n    let s: String = format(\"x=@x ok=@{true} name=@{3i32} neg=@{(-7i64)}\")\n    let eq = string_eq_str(s, \"x=42 ok=true name=3 neg=-7\")\n    unsafe { string_free(s) }\n    if eq {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "format 结果不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// L5-format D 负例：`format` 只收格式字面量，普通字符串要报错。
#[test]
fn format_rejects_plain_string_argument() {
    let src = source(
        "format_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let s: String = format(\"plain\")\n    unsafe { string_free(s) }\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "format 收普通字符串必须报错");
    assert!(stderr.contains("E-FORMAT"), "错误码不对：{stderr}");
}

/// L5-format D：`print(fmt)` —— 编译期展开写 stdout（不建中间 String）。
#[test]
fn print_writes_formatted_output() {
    let home = target_home("print");
    let src = source(
        "print_rt.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let n: i32 = 7i32\n    print(\"hello n=@n ok=@{true}\\n\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "print 程序应成功：{out}{err}");
    assert!(
        out.contains("hello n=7 ok=true"),
        "stdout 内容不对：out={out:?} err={err:?}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// L5-format D 负例：`print` 也只收格式字面量。
#[test]
fn print_rejects_plain_string_argument() {
    let src = source(
        "print_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    print(\"plain\")\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "print 收普通字符串必须报错");
    assert!(stderr.contains("E-FORMAT"), "错误码不对：{stderr}");
}

/// 回归：`@{}` 只能放一个完整表达式；`a += b` / `a = ...` 是语句，不能塞进插值。
/// 旧实现会把 `@{a += b}` 解析成 `a`、静默丢弃 `+= b`（P0 静默错误）。
#[test]
fn interpolation_rejects_assignment_statements_and_trailing_tokens() {
    for bad in ["@{a += b}", "@{a = a + b}", "@{a b}"] {
        let text = format!(
            "#[panic_handler]\nfn on_panic() ! {{ loop {{ }} }}\nfn main() i64 {{\n    let mut a = 1\n    let b = 2\n    let _ = b\n    print(\"{bad}\\n\")\n    return 0\n}}\n"
        );
        let src = source("interp_bad.man", &text);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "`{bad}` 必须报错，不能被接受/忽略：{stderr}");
        assert!(
            stderr.contains("E-PARSE-EXPR"),
            "`{bad}` 的错误码应为 E-PARSE-EXPR：{stderr}"
        );
    }
}

/// L5-format D：浮点插值（`f32` 提升到 `f64`；最多 6 位小数、去尾零；进位）。
#[test]
fn format_interpolates_floats() {
    let home = target_home("format-float");
    let src = source(
        "format_float.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let s: String = format(\"a=@{1.5} b=@{(-0.5)} c=@{0.25f32} d=@{3.0} e=@{1.0f64/3.0f64} f=@{0.0} g=@{0.9999999}\")\n    let eq = string_eq_str(s, \"a=1.5 b=-0.5 c=0.25 d=3 e=0.333333 f=0 g=1\")\n    unsafe { string_free(s) }\n    if eq {\n        return 0i64\n    }\n    return 1i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "浮点格式化不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// L5-format D 阶段 B：`format_into(buf, fmt)` —— 无堆 sink；`Ok(写入数)` / `Err(所需数)`。
#[test]
fn format_into_writes_bytes_and_reports_size() {
    let home = target_home("format-into");
    let src = source(
        "format_into.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    let mut buf: [u8; 64] = [0u8; 64]\n    let r: Result<usize, usize> = format_into(&mut buf, \"ab=@{1} cd=@{true} f=@{1.5} q=@{(-7i64)}\")\n    let code = match r {\n        Result::Ok(n) => n,\n        Result::Err(e) => e,\n    }\n    if code != 23usize { return 11i64 }\n    if buf[0] != 97u8 { return 21i64 }\n    if buf[1] != 98u8 { return 22i64 }\n    if buf[3] != 49u8 { return 23i64 }\n    if buf[4] != 32u8 { return 24i64 }\n    if buf[6] != 100u8 { return 25i64 }\n    if buf[15] != 49u8 { return 26i64 }\n    if buf[16] != 46u8 { return 27i64 }\n    if buf[17] != 53u8 { return 28i64 }\n    if buf[21] != 45u8 { return 29i64 }\n    if buf[22] != 55u8 { return 30i64 }\n    let mut small: [u8; 4] = [0u8; 4]\n    let r2: Result<usize, usize> = format_into(&mut small, \"@{12345}\")\n    let code2 = match r2 {\n        Result::Ok(n) => 0i64 - (n as i64),\n        Result::Err(e) => e as i64,\n    }\n    if code2 != 5i64 { return 31i64 }\n    if small[0] != 0u8 { return 32i64 }\n    if small[3] != 0u8 { return 33i64 }\n    let mut exact: [u8; 5] = [0u8; 5]\n    let r3: Result<usize, usize> = format_into(&mut exact, \"@{12345}\")\n    let code3 = match r3 {\n        Result::Ok(n) => n as i64,\n        Result::Err(e) => 0i64 - (e as i64),\n    }\n    if code3 != 5i64 { return 41i64 }\n    if exact[0] != 49u8 { return 42i64 }\n    if exact[4] != 53u8 { return 43i64 }\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "format_into 结果不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// L5-format D 阶段 B 负例：`format_into` 的第一个参数必须是 `&mut [u8]`。
#[test]
fn format_into_rejects_non_buffer_argument() {
    let src = source(
        "format_into_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let r: Result<usize, usize> = format_into(1i64, \"@{1}\")\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "format_into 第一个参数不是 &mut [u8] 必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");
}

/// L5-format D 阶段 B 负例：第二个参数必须是格式字面量。
#[test]
fn format_into_rejects_plain_string_argument() {
    let src = source(
        "format_into_bad2.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut b: [u8; 4] = [0u8; 4]\n    let r: Result<usize, usize> = format_into(&mut b, \"plain\")\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "format_into 收普通字符串必须报错");
    assert!(stderr.contains("E-FORMAT"), "错误码不对：{stderr}");
}

/// L5-format D 阶段 C 负例：`kprint` 只在 x86 `--freestanding` 可用（宿主构建必须报错）。
#[test]
fn kprint_rejected_outside_x86_freestanding() {
    let src = source(
        "kprint_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    kprint(\"x=@{1}\")\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "宿主上 kprint 必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "错误码不对：{stderr}");
}

/// L5-format D：浮点的特殊值/大数（`NaN`/`inf`/`-inf`、`|x| >= 2^64` 用指数、`-0`）。
#[test]
fn print_float_special_and_large_values() {
    let home = target_home("print-float");
    let src = source(
        "print_float.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nfn main() i64 {\n    print(\"n=@{0.0f64/0.0f64} i=@{1.0f64/0.0f64} j=@{(-1.0f64)/0.0f64}\\n\")\n    print(\"big=@{10000000000.0*10000000000.0} neg=@{(-1.0)*(10000000000.0*10000000000.0)} z=@{-0.0f64}\\n\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "print 浮点程序应成功：{out}{err}");
    assert!(
        out.contains("n=NaN i=inf j=-inf"),
        "特殊值输出不对：out={out:?} err={err:?}"
    );
    assert!(
        out.contains("big=1e20 neg=-1e20 z=-0"),
        "大数/负零输出不对：out={out:?} err={err:?}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// D62：`for i in a..b`（整数范围）——运行级语义。
///
/// 覆盖：总和、`continue`（先自增再判条件，不会死循环）、`break`、空范围（0 次）、
/// 嵌套、以及**终点表达式只求值一次**（`bound()` 里的静态计数必须等于 1）。
#[test]
fn for_range_iterates_with_break_and_continue() {
    let home = target_home("for-range");
    let src = source(
        "for_range.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
static mut CALLS: i64 = 0
fn bound() i64 {
    unsafe { *CALLS = *CALLS + 1i64 }
    return 3i64
}
fn main() i64 {
    let mut sum: i64 = 0
    for i in 0i64..5i64 {
        sum = sum + i
    }
    if sum != 10i64 { return 11i64 }
    let mut a: i64 = 0
    for i in 0i64..5i64 {
        if i == 2i64 { continue }
        a = a + i
    }
    if a != 8i64 { return 21i64 }
    let mut b: i64 = 0
    for i in 0i64..5i64 {
        if i == 2i64 { break }
        b = b + i
    }
    if b != 1i64 { return 22i64 }
    let mut c: i64 = 0
    for _ in 0i64..0i64 { c = c + 1 }
    if c != 0i64 { return 23i64 }
    let mut d: i64 = 0
    for _i in 0i64..3i64 {
        for _j in 0i64..2i64 { d = d + 1 }
    }
    if d != 6i64 { return 24i64 }
    let mut e: i64 = 0
    for _k in 0i64..bound() { e = e + 1 }
    if e != 3i64 { return 25i64 }
    let mut calls: i64 = 0
    unsafe { calls = *CALLS }
    if calls != 1i64 { return 26i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "for 范围语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D62 负例：v1 的 `for` 范围两端必须是整数（浮点范围报 `E-TYPE-MISMATCH`）。
#[test]
fn for_rejects_non_integer_range() {
    let src = source(
        "for_float_range.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let mut s: i64 = 0\n    for i in 0.5..3.5 {\n        s = s + (i as i64)\n    }\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "浮点范围必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") || stderr.contains("E-UNSUPPORTED"),
        "错误码不对：{stderr}"
    );
}

/// D62：循环变量只读（`i = 1` 报 `E-ASSIGN-IMMUTABLE`），和 `let` 绑定一致。
#[test]
fn for_binding_is_immutable() {
    let src = source(
        "for_binding_mut.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    for i in 0i64..3i64 {\n        i = 1i64\n    }\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "给循环变量赋值必须报错");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE"),
        "错误码不对：{stderr}"
    );
}

/// D62：未使用的范围循环变量也报 `W-UNUSED-VARIABLE`（`_` 开头抑制）。
#[test]
fn for_range_unused_binding_warns() {
    let src = source(
        "for_range_unused.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    for i in 0i64..3i64 {\n    }\n    for _ in 0i64..2i64 {\n    }\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "警告不应让编译失败：{stderr}");
    assert!(
        stderr.contains("W-UNUSED-VARIABLE") && stderr.contains("`i`"),
        "应当对未使用的 `i` 告警：{stderr}"
    );
    let count = stderr.matches("W-UNUSED-VARIABLE").count();
    assert_eq!(count, 1, "`_` 循环变量不应告警：{stderr}");
}

/// D63：`for x in xs`（切片遍历）——运行级语义：总和、`continue`、`break`。
#[test]
fn for_each_slice_iterates_with_break_and_continue() {
    let home = target_home("for-each");
    let src = source(
        "for_each.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn sum_all(xs: &[i64]) i64 {
    let mut s: i64 = 0
    for x in xs {
        s = s + x
    }
    return s
}
fn sum_no2(xs: &[i64]) i64 {
    let mut s: i64 = 0
    for x in xs {
        if x == 2i64 { continue }
        s = s + x
    }
    return s
}
fn until2(xs: &[i64]) i64 {
    let mut s: i64 = 0
    for x in xs {
        if x == 2i64 { break }
        s = s + x
    }
    return s
}
fn main() i64 {
    let a: [i64; 3] = [1i64, 2i64, 3i64]
    if sum_all(&a) != 6i64 { return 1i64 }
    if sum_no2(&a) != 4i64 { return 2i64 }
    if until2(&a) != 1i64 { return 3i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "for x in 切片 语义不对（期望 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// D63 负例：`for x in <非容器>` 报 `E-UNSUPPORTED`。
#[test]
fn for_each_rejects_non_slice_iterator() {
    let src = source(
        "for_each_int.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    for x in 5 {\n        return x\n    }\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "非容器 for x in 必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("切片"),
        "错误码/帮助不对：{stderr}"
    );
}

/// D63 扩展：数组 / `&[T;N]` / `&mut [T;N]` 都能遍历（元素复制；continue 先自增）。
#[test]
fn for_each_array_and_array_reference_iterate() {
    let home = target_home("for-each-array");
    let src = source(
        "for_each_array.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let a: [i64; 3] = [1i64, 2i64, 3i64]
    let mut s: i64 = 0
    for x in &a {
        s = s + x
    }
    if s != 6i64 { return 1i64 }
    let mut t: i64 = 0
    for x in a {
        t = t + x
    }
    if t != 6i64 { return 2i64 }
    let mut a2: [i64; 3] = a
    let mut u: i64 = 0
    for x in &mut a2 {
        if x == 2i64 { continue }
        u = u + x
    }
    if u != 4i64 { return 3i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "数组遍历语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D63 扩展：`Vec<T>` 可遍历；遍历不消费 Vec（之后 `vec_len` 仍是原长度）。
#[test]
fn for_each_vec_iterates_without_consuming() {
    let home = target_home("for-each-vec");
    let src = source(
        "for_each_vec.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn main() i64 {
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 10i64)
    vec_push(v, 20i64)
    vec_push(v, 30i64)
    let mut s: i64 = 0
    for x in v {
        s = s + x
    }
    if s != 60i64 { return 1i64 }
    let mut n: i64 = 0
    for x in v {
        if x == 20i64 { continue }
        n = n + 1i64
    }
    if n != 2i64 { return 2i64 }
    if vec_len(v) != 3usize { return 3i64 }
    unsafe { vec_free(v) }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "Vec 遍历语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D63：遍历变量只读（`x = 1` 报 `E-ASSIGN-IMMUTABLE`）。
#[test]
fn for_each_binding_is_immutable() {
    let src = source(
        "for_each_immut.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(xs: &[i64]) i64 {\n    for x in xs {\n        x = 1i64\n    }\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "给遍历变量赋值必须报错");
    assert!(
        stderr.contains("E-ASSIGN-IMMUTABLE"),
        "错误码不对：{stderr}"
    );
}

/// D63：未使用的遍历变量报 `W-UNUSED-VARIABLE`（`_` 抑制）。
#[test]
fn for_each_unused_binding_warns() {
    let src = source(
        "for_each_unused.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(xs: &[i64]) i64 {\n    for x in xs {\n    }\n    for _ in xs {\n    }\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "警告不应让编译失败：{stderr}");
    assert!(
        stderr.contains("W-UNUSED-VARIABLE") && stderr.contains("`x`"),
        "应当对未使用的 `x` 告警：{stderr}"
    );
    let count = stderr.matches("W-UNUSED-VARIABLE").count();
    assert_eq!(count, 1, "`_` 遍历变量不应告警：{stderr}");
}

/// 空数组字面量 `[]`：期望类型 `[T; 0]` 时应正常定型、可运行、可当切片实参。
///
/// 回归：曾经 `let e: [i64; 0] = []` 报 `E-MIR-MISMATCH`（Aggregate 的 ty 是占位 0）。
#[test]
fn empty_array_literal_takes_type_from_zero_len_array() {
    let home = target_home("empty-array");
    let src = source(
        "empty_array.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn count(xs: &[i64]) i64 {
    let mut n: i64 = 0
    for x in xs {
        n = n + x
    }
    return n
}
fn main() i64 {
    let e: [i64; 0] = []
    if count(&e) != 0i64 { return 1i64 }
    let u: [u8; 0] = []
    let _ = u
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "空数组字面量应可运行：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// 空数组字面量 `[]` 与期望长度不符 → `E-TYPE-MISMATCH`（不是 MIR 崩溃/错值）。
#[test]
fn empty_array_literal_length_mismatch_is_a_type_error() {
    let src = source(
        "empty_array_len1.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let e: [i64; 1] = []\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "长度不符必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "错误码不对：{stderr}");
}

/// 空数组字面量 `[]` 没有上下文类型 → `E-INFER-AMBIGUOUS`（不猜、不 UB）。
#[test]
fn empty_array_literal_without_context_is_ambiguous() {
    let src = source(
        "empty_array_ambig.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let e = []\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "无上下文必须报歧义");
    assert!(stderr.contains("E-INFER-AMBIGUOUS"), "错误码不对：{stderr}");
}

/// D65 S2b：trait impl 的静态分派——两个类型各自实现，调用点直接调用对应方法。
#[test]
fn trait_static_dispatch_calls_impl_methods() {
    let home = target_home("trait-dispatch");
    let src = source(
        "trait_dispatch.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Area {
    fn area(&self) i64
    fn id(self) i64
}
struct Circle {
    r: i64,
}
struct Rect {
    w: i64,
    h: i64,
}
impl Area for Circle {
    fn area(&self) i64 {
        return self.r * self.r
    }
    fn id(self) i64 {
        return 1i64
    }
}
impl Area for Rect {
    fn area(&self) i64 {
        return self.w * self.h
    }
    fn id(self) i64 {
        return 2i64
    }
}
fn main() i64 {
    let c: Circle = Circle(3i64)
    let r: Rect = Rect(2i64, 5i64)
    if c.area() != 9i64 { return 1i64 }
    if r.area() != 10i64 { return 2i64 }
    let n = c.id() + r.id()
    if n != 3i64 { return 3i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "trait 静态分派不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D65 负例：顶层函数不能带接收者（`self` 只属于 impl 方法）。
#[test]
fn top_level_receiver_is_rejected() {
    let src = source(
        "receiver_top.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(&self) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "顶层接收者必须报错");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("只能出现在 `impl` 方法里"),
        "诊断不对：{stderr}"
    );
}

/// D65：`&self` 之外的无名引用参数（`&i64`）要报人话，不能静默吞掉。
#[test]
fn trait_method_with_unnamed_ref_param_is_reported() {
    let src = source(
        "trait_bad_param.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait T {\n    fn m(&i64)\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "`&i64` 参数缺名字必须报错");
    assert!(
        stderr.contains("参数必须写成") || stderr.contains("E-PARSE"),
        "诊断不对：{stderr}"
    );
}

/// D65 S2b 负例：类型没有该方法的 trait impl → `E-METHOD-NOT-FOUND`。
#[test]
fn method_call_without_impl_is_reported() {
    let src = source(
        "method_no_impl.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Circle {\n    r: i64,\n}\nfn main() i64 {\n    let c: Circle = Circle(1i64)\n    let _a = c.area()\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "没有 impl 的方法调用必须报错");
    assert!(
        stderr.contains("E-METHOD-NOT-FOUND") && stderr.contains("area"),
        "诊断不对：{stderr}"
    );
}

/// D65 S2b：`&mut self` 方法能改接收者；同一变量连续调用不误报借用冲突
/// （临时引用在语句末尾 `StorageDead`，借用随 holder 结束）。
#[test]
fn trait_mut_self_method_updates_receiver() {
    let home = target_home("trait-mut-self");
    let src = source(
        "trait_mut_self.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Bump {
    fn bump(&mut self) i64
    fn get(&self) i64
}
struct Counter {
    v: i64,
}
impl Bump for Counter {
    fn bump(&mut self) i64 {
        self.v = self.v + 1i64
        return self.v
    }
    fn get(&self) i64 {
        return self.v
    }
}
fn main() i64 {
    let mut c: Counter = Counter(0i64)
    let _ = c.bump()
    let _ = c.bump()
    if c.get() != 2i64 { return 1i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "&mut self 方法不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D65 S2b 负例：impl 漏实现 trait 方法 → `E-TRAIT-METHOD-MISSING`。
#[test]
fn trait_method_missing_in_impl_is_reported() {
    let src = source(
        "trait_missing_method.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Shape {\n    fn area(&self) i64\n    fn name(&self) i64\n}\nstruct Circle {\n    r: i64,\n}\nimpl Shape for Circle {\n    fn area(&self) i64 {\n        return self.r\n    }\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "漏实现 trait 方法必须报错");
    assert!(
        stderr.contains("E-TRAIT-METHOD-MISSING") && stderr.contains("name"),
        "诊断不对：{stderr}"
    );
}

/// D65 S2b 负例：impl 方法签名与 trait 不一致 → `E-TYPE-MISMATCH`。
#[test]
fn trait_impl_signature_mismatch_is_reported() {
    let src = source(
        "trait_sig_mismatch.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Shape {\n    fn area(&self) i64\n}\nstruct Circle {\n    r: i64,\n}\nimpl Shape for Circle {\n    fn area(&self, extra: i64) i64 {\n        return self.r + extra\n    }\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "签名不一致必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("签名"),
        "诊断不对：{stderr}"
    );
}

/// D65 S2b 负例：impl 一个不存在的 trait → `E-RESOLVE-UNDEFINED`。
#[test]
fn trait_impl_unknown_trait_is_reported() {
    let src = source(
        "trait_unknown.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Circle {\n    r: i64,\n}\nimpl Nope for Circle {\n    fn area(&self) i64 {\n        return self.r\n    }\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "未知 trait 必须报错");
    assert!(
        stderr.contains("E-RESOLVE-UNDEFINED") && stderr.contains("Nope"),
        "诊断不对：{stderr}"
    );
}

/// D65 S2b 负例：同一 trait 对同一类型重复 impl → `E-RESOLVE-DUPLICATE`。
#[test]
fn trait_impl_duplicate_is_reported() {
    let src = source(
        "trait_dup_impl.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Shape {\n    fn area(&self) i64\n}\nstruct Circle {\n    r: i64,\n}\nimpl Shape for Circle {\n    fn area(&self) i64 {\n        return self.r\n    }\n}\nimpl Shape for Circle {\n    fn area(&self) i64 {\n        return 0i64\n    }\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "重复 impl 必须报错");
    assert!(
        stderr.contains("E-RESOLVE-DUPLICATE") && stderr.contains("重复 impl"),
        "诊断不对：{stderr}"
    );
}

/// D65 S2b 负例：`&mut self` 方法要求接收者可写（不可变绑定要报错）。
#[test]
fn mut_self_method_on_immutable_receiver_is_reported() {
    let src = source(
        "trait_mut_immut.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Bump {\n    fn bump(&mut self) i64\n}\nstruct Counter {\n    v: i64,\n}\nimpl Bump for Counter {\n    fn bump(&mut self) i64 {\n        return self.v\n    }\n}\nfn main() i64 {\n    let c: Counter = Counter(0i64)\n    let _ = c.bump()\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "不可变接收者调用 `&mut self` 必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("&mut self"),
        "诊断不对：{stderr}"
    );
}

/// D65 S3：字段自动解引用（`p.x`，p 是 `&T`/`&mut T`）与显式 `(*p).x` 都可用。
#[test]
fn field_access_auto_derefs_through_references() {
    let home = target_home("autoderef");
    let src = source(
        "autoderef.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Point {
    x: i64,
    y: i64,
}
fn sum(p: &Point) i64 {
    return p.x + p.y
}
fn main() i64 {
    let mut a: Point = Point(1i64, 2i64)
    let p: &Point = &a
    if p.x != 1i64 { return 1i64 }
    if sum(&a) != 3i64 { return 2i64 }
    if (*p).y != 2i64 { return 4i64 }
    let mut b: Point = a
    let m: &mut Point = &mut b
    m.x = 10i64
    if (*m).x != 10i64 { return 3i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "字段自动解引用不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D65 S3：`&self` 方法里读字段写 `self.r`（自动解引用），方法间调用也走同一套分派。
#[test]
fn method_bodies_use_auto_deref_fields_and_self_calls() {
    let home = target_home("autoderef-methods");
    let src = source(
        "autoderef_methods.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Area {
    fn area(&self) i64
    fn twice(&self) i64
}
struct Circle {
    r: i64,
}
impl Area for Circle {
    fn area(&self) i64 {
        return self.r * self.r
    }
    fn twice(&self) i64 {
        return self.area() + self.area()
    }
}
trait Bump {
    fn bump(&mut self) i64
}
struct Counter {
    v: i64,
}
impl Bump for Counter {
    fn bump(&mut self) i64 {
        self.v = self.v + 1i64
        return self.v
    }
}
fn main() i64 {
    let c: Circle = Circle(3i64)
    if c.twice() != 18i64 { return 1i64 }
    let mut k: Counter = Counter(0i64)
    let _ = k.bump()
    let _ = k.bump()
    if k.v != 2i64 { return 2i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "方法体自动解引用/自调用不对（期望 0）：{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// D65 S4：固有 impl（`impl Ty { ... }`）的方法可直接调用；同名时**固有方法优先**于 trait impl。
#[test]
fn inherent_impl_methods_work_and_win_over_trait() {
    let home = target_home("inherent-impl");
    let src = source(
        "inherent_impl.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Counter {
    v: i64,
}
impl Counter {
    fn bump(&mut self) i64 {
        self.v = self.v + 1i64
        return self.v
    }
    fn get(&self) i64 {
        return self.v
    }
}
struct Point {
    x: i64,
}
impl Point {
    fn double(&self) i64 {
        return self.x * 2i64
    }
}
trait Named {
    fn get(self) i64
}
impl Named for Counter {
    fn get(self) i64 {
        return 99i64
    }
}
fn main() i64 {
    let mut c: Counter = Counter(0i64)
    let _ = c.bump()
    let _ = c.bump()
    if c.get() != 2i64 { return 1i64 }
    let p: Point = Point(21i64)
    if p.double() != 42i64 { return 2i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "固有 impl 语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D65 S4 负例：固有方法重名 → `E-RESOLVE-DUPLICATE`。
#[test]
fn inherent_impl_duplicate_method_is_reported() {
    let src = source(
        "inherent_dup.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Point {\n    x: i64,\n}\nimpl Point {\n    fn get(&self) i64 {\n        return self.x\n    }\n    fn get(&self) i64 {\n        return 0i64\n    }\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "固有方法重名必须报错");
    assert!(
        stderr.contains("E-RESOLVE-DUPLICATE") && stderr.contains("重复定义"),
        "诊断不对：{stderr}"
    );
}

/// D65 S5：关联函数 `Point::new(...)` 可调用（含关联函数互调），返回结构体后可继续点方法。
#[test]
fn associated_functions_construct_values() {
    let home = target_home("assoc-fn");
    let src = source(
        "assoc_fn.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Point {
    x: i64,
    y: i64,
}
impl Point {
    fn new(x: i64, y: i64) Point {
        return Point(x, y)
    }
    fn origin() Point {
        return Point::new(0i64, 0i64)
    }
    fn sum(&self) i64 {
        return self.x + self.y
    }
}
fn main() i64 {
    let p: Point = Point::new(3i64, 4i64)
    if p.sum() != 7i64 { return 1i64 }
    let o: Point = Point::origin()
    if o.sum() != 0i64 { return 2i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "关联函数语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D65 S5 负例：类型没有这个关联函数 → `E-METHOD-NOT-FOUND`（help 列出可用关联函数）。
#[test]
fn unknown_associated_function_is_reported() {
    let src = source(
        "assoc_unknown.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct Point {\n    x: i64,\n}\nimpl Point {\n    fn new(x: i64) Point {\n        return Point(x)\n    }\n}\nfn main() i64 {\n    let p: Point = Point::nope()\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "未知关联函数必须报错");
    assert!(
        stderr.contains("E-METHOD-NOT-FOUND") && stderr.contains("nope"),
        "诊断不对：{stderr}"
    );
}

/// D67 S2b：对象安全 trait 的 `&dyn Shape` 签名/参数现在合法（`--check` 通过）。
#[test]
fn dyn_trait_object_safe_signature_is_accepted() {
    let src = source(
        "dyn_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Shape {\n    fn area(&self) i64\n}\nfn measure(s: &dyn Shape) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "对象安全 trait 的 `&dyn Shape` 现在应合法：{stderr}");
}
/// D67 S2a：trait 不是对象安全（方法没有 `&self`）时，`&dyn Trait` 报 `E-DYN-NOT-OBJECT-SAFE`。
#[test]
fn dyn_trait_not_object_safe_is_reported() {
    let src = source(
        "dyn_not_safe.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Shape {\n    fn area(&self) i64\n    fn make() i64\n}\nfn take(s: &dyn Shape) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "对象不安全 trait 的 dyn 必须报错");
    assert!(
        stderr.contains("E-DYN-NOT-OBJECT-SAFE") && stderr.contains("make"),
        "应指出违规方法 `make`：{stderr}"
    );
}

/// D67 S2a 负例：`dyn` 一个不存在的 trait → `E-TYPE-UNKNOWN`。
#[test]
fn dyn_unknown_trait_is_reported() {
    let src = source(
        "dyn_unknown.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn take(s: &dyn Nope) i64 {\n    return 0i64\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "未知 trait 的 dyn 必须报错");
    assert!(
        stderr.contains("E-TYPE-UNKNOWN") && stderr.contains("Nope"),
        "诊断不对：{stderr}"
    );
}

/// D67 S2b：`&dyn Trait` 胖指针 + vtable 槽位动态分派（两种具体类型走同一 trait 方法）。
#[test]
fn trait_object_dispatches_through_vtable() {
    let home = target_home("dyn-dispatch");
    let src = source(
        "dyn_dispatch.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Shape {
    fn area(&self) i64
    fn name_len(&self) i64
}
struct Circle {
    r: i64,
}
impl Shape for Circle {
    fn area(&self) i64 {
        return self.r * self.r
    }
    fn name_len(&self) i64 {
        return 6i64
    }
}
struct Square {
    s: i64,
}
impl Shape for Square {
    fn area(&self) i64 {
        return self.s * self.s
    }
    fn name_len(&self) i64 {
        return 6i64
    }
}
fn measure(x: &dyn Shape) i64 {
    return x.area()
}
fn main() i64 {
    let c: Circle = Circle(3i64)
    let s: Square = Square(4i64)
    if measure(&c as &dyn Shape) != 9i64 { return 1i64 }
    if measure(&s as &dyn Shape) != 16i64 { return 2i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "dyn 分派语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D67 S2b：`&mut dyn Trait` 可调用 `&mut self` 方法并真正改状态。
#[test]
fn trait_object_mut_methods_through_mut_dyn() {
    let home = target_home("dyn-mut");
    let src = source(
        "dyn_mut.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
trait Counter {
    fn bump(&mut self) i64
}
struct C {
    n: i64,
}
impl Counter for C {
    fn bump(&mut self) i64 {
        self.n = self.n + 1i64
        return self.n
    }
}
fn twice(c: &mut dyn Counter) i64 {
    let _ = c.bump()
    return c.bump()
}
fn main() i64 {
    let mut x: C = C(40i64)
    let r: i64 = twice(&mut x as &mut dyn Counter)
    if r != 42i64 { return 1i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "&mut dyn 语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D67 S2b 负例：类型没实现 trait → `&x as &dyn Trait` 报 `E-CAST-INVALID`。
#[test]
fn dyn_cast_requires_impl() {
    let src = source(
        "dyn_cast_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Shape {\n    fn area(&self) i64\n}\nstruct Point {\n    x: i64,\n}\nfn main() i64 {\n    let p: Point = Point(1i64)\n    let d: &dyn Shape = &p as &dyn Shape\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "没实现 trait 的类型不能 as 成 &dyn Trait");
    assert!(stderr.contains("E-CAST-INVALID"), "诊断不对：{stderr}");
}

/// D67 S2b 负例：`&dyn T` 不能调用 `&mut self` 方法（需要 `&mut dyn T`）。
#[test]
fn dyn_shared_ref_rejects_mut_method() {
    let src = source(
        "dyn_mut_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Counter {\n    fn bump(&mut self) i64\n}\nstruct C {\n    n: i64,\n}\nimpl Counter for C {\n    fn bump(&mut self) i64 {\n        return self.n\n    }\n}\nfn use_it(c: &dyn Counter) i64 {\n    return c.bump()\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "&dyn 调用 &mut self 方法必须报错");
    assert!(
        stderr.contains("E-TYPE-MISMATCH") && stderr.contains("bump"),
        "诊断不对：{stderr}"
    );
}

/// D67 S3c：对象安全的 `&dyn Fn(i64) -> i64` 作为参数类型现在合法。
#[test]
fn dyn_fn_signature_is_accepted() {
    let src = source(
        "dyn_fn_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn use_cb(cb: &dyn Fn(i64) -> i64) i64 {\n    return cb(1i64)\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "`&dyn Fn(i64) -> i64` 现在应合法：{stderr}");
}

/// D67 S3c：捕获闭包经 `&dyn Fn` 传参后调用——thunk 解引用闭包值，各自看到自己的快照。
#[test]
fn dyn_fn_callbacks_dispatch_through_thunk() {
    let home = target_home("dyn-fn-call");
    let src = source(
        "dyn_fn_call.man",
        r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
fn apply(f: &dyn Fn(i64) -> i64, x: i64) i64 {
    return f(x)
}
fn main() i64 {
    let a: i64 = 10i64
    let f = |x: i64| -> i64 { return x + a }
    let b: i64 = 100i64
    let g = |x: i64| -> i64 { return x * 2i64 + b }
    if apply(&f as &dyn Fn(i64) -> i64, 5i64) != 15i64 { return 1i64 }
    if apply(&g as &dyn Fn(i64) -> i64, 5i64) != 110i64 { return 2i64 }
    return 0i64
}
"#,
    );
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "&dyn Fn 回调语义不对（期望 0）：{out}{err}");
    let _ = std::fs::remove_dir_all(&home);
}

/// D67 S3c 负例：函数指针不能 as 成 `&dyn Fn`（fn 没有 env）——显式拒绝。
#[test]
fn fn_ptr_as_dyn_fn_is_rejected() {
    let src = source(
        "dyn_fn_fnptr.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn add1(x: i64) i64 {\n    return x + 1i64\n}\nfn main() i64 {\n    let fp: fn(i64) -> i64 = add1\n    let d: &dyn Fn(i64) -> i64 = &fp as &dyn Fn(i64) -> i64\n    let _ = d\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "&fn_ptr as &dyn Fn 必须显式拒绝");
    assert!(
        stderr.contains("E-UNSUPPORTED") && stderr.contains("fn_ptr"),
        "诊断不对：{stderr}"
    );
}

/// D67 S3c 负例：闭包签名与 `dyn Fn` 不一致 → `E-TYPE-MISMATCH`。
#[test]
fn dyn_fn_signature_mismatch_is_reported() {
    let src = source(
        "dyn_fn_sig.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let a: i64 = 1i64\n    let f = |x: i64| -> i64 { return x + a }\n    let d: &dyn Fn(i64, i64) -> i64 = &f as &dyn Fn(i64, i64) -> i64\n    let _ = d\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "签名不一致的 dyn Fn 转换必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "诊断不对：{stderr}");
}

// ---------------------------------------------------------------- GAP-01 安全子集反例

/// GAP-01-2：`&T ± int` 曾静默按指针算术放行（`*q` 读栈邻居）。
#[test]
fn reference_arithmetic_is_rejected() {
    let src = source(
        "ref_arith.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn main() i64 {\n    let x: i64 = 1\n    let p: &i64 = &x\n    let q = p + 1\n    return *q\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "引用算术必须报错（GAP-01）");
    assert!(stderr.contains("E-REF-ARITH"), "诊断不对：{stderr}");
}

/// GAP-01-4：`#[panic_handler]` 返回后，panic 路径的 `unreachable` 就是 UB。
#[test]
fn panic_handler_that_returns_is_rejected() {
    let src = source(
        "panic_ret.man",
        "#[panic_handler]\nfn on_panic() {\n}\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--emit-ir"], &src);
    assert!(!ok, "返回型 panic handler 必须报错（GAP-01）");
    assert!(stderr.contains("E-PANIC-HANDLER-RET"), "诊断不对：{stderr}");
}

/// GAP-01-3：负移位量在 LLVM 是 poison；IR 必须先查 `amount >= 0`。
#[test]
fn negative_shift_amount_is_checked() {
    let src = source(
        "neg_shift_ir.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn f(a: i32, b: i32) i32 {\n    return a << b\n}\n",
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
    assert!(ir.contains("icmp sge"), "缺少负移位量检查：\n{ir}");
    assert!(
        ir.contains("call void @l.panic()"),
        "负移位量要能跳 panic：\n{ir}"
    );
}

/// GAP-01-3 运行级：`1i64 << -1` 必须走 panic（打印 P），不是静默错值。
#[test]
fn negative_shift_traps_at_runtime() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = format!(
        "{HEADER}\n#[entry]\nfn _start() {{\n    let a: i64 = 1i64\n    let b: i64 = -1\n    let c = a << b\n    let _ = c\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("negshift.man", &text);
    let serial = boot(&qemu, &elf, 4);
    assert_eq!(
        serial,
        b"P",
        "负移位应走 panic（打印 P），实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

/// GAP-01-1：v1 无生命周期；函数返回引用必须被保守拒绝（`E-BORROW-ESCAPE`）。
#[test]
fn returning_a_reference_is_rejected() {
    let src = source(
        "ret_ref.man",
        "fn f(a: &i64) &i64 {\n    return a\n}\nfn main() i64 {\n    let x: i64 = 1\n    return *f(&x)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "返回引用必须报错（GAP-01）");
    assert!(stderr.contains("E-BORROW-ESCAPE"), "诊断不对：{stderr}");
}

/// 23 章 ISR-6（GL-04c）：`#[interrupt]` handler 只能返回 `()` 或 `!`。
#[test]
fn isr_handler_return_type_must_be_unit_or_never() {
    let src = source(
        "isr_ret.man",
        "#[interrupt(0)]\nfn handler(frame: *const u64) i64 {\n    return 0i64\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "ISR 返回值必须报错（ISR-6）");
    assert!(stderr.contains("E-ISR-RET"), "诊断不对：{stderr}");

    // `!` 是允许的（handler 自己 halt）。
    let ok_src = source(
        "isr_never.man",
        "#[interrupt(0)]\nfn handler(frame: *const u64) ! {\n    loop { }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "返回 `!` 的 ISR 必须通过：{stderr}");
}

/// 23 章 ISR-1/ISR-2：ISR 签名不得含引用/切片（含数组/tuple 里的引用）。
#[test]
fn isr_handler_signature_must_not_contain_references() {
    let by_ref = source(
        "isr_ref.man",
        "#[interrupt(0)]\nfn handler(frame: &u64) {\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &by_ref);
    assert!(!ok, "ISR 参数用引用必须报错（ISR-1/2）");
    assert!(stderr.contains("E-ISR-REF-SIGNATURE"), "诊断不对：{stderr}");

    let nested = source(
        "isr_ref_nested.man",
        "#[interrupt(0)]\nfn handler(frames: [&u64; 2]) {\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &nested);
    assert!(!ok, "数组里的引用也必须报错");
    assert!(stderr.contains("E-ISR-REF-SIGNATURE"), "诊断不对：{stderr}");
}

/// 23 章 ISR-3：ISR 调用图内不得分配（直接 + 经 helper 间接）。
#[test]
fn isr_handler_must_not_allocate() {
    let direct = source(
        "isr_alloc.man",
        "#[interrupt(0)]\nfn handler(frame: *const u64) {\n    let p = alloc(8usize, 8usize)\n    unsafe { *((p as usize) as *mut u64) = 1u64 }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &direct);
    assert!(!ok, "ISR 里直接 alloc 必须报错（ISR-3）");
    assert!(stderr.contains("E-ISR-ALLOC"), "诊断不对：{stderr}");

    let indirect = source(
        "isr_alloc_indirect.man",
        "fn make() *mut u8 {\n    return alloc(8usize, 8usize)\n}\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    let p = make()\n    unsafe { *((p as usize) as *mut u64) = 1u64 }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &indirect);
    assert!(!ok, "ISR 经 helper 间接分配也必须报错（调用图）");
    assert!(stderr.contains("E-ISR-ALLOC"), "诊断不对：{stderr}");
}

/// 23 章 ISR-7 正面：ISR 只用 `*const` 帧指针 + `'static` 原子状态 + `fence` 时通过。
#[test]
fn isr_handler_with_static_atomic_state_is_accepted() {
    let src = source(
        "isr_ok.man",
        "static mut A: AtomicU64 = 0\n\n#[unsafe(reason = \"单核：ISR 与主上下文只经原子 A 共享，无锁无阻塞\")]\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    unsafe {\n        atomic_store_u64(A, 1u64, 0u32)\n        fence(4u32)\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "合法 ISR 必须通过（ISR-7）：{stderr}");
}

/// 23 章 ISR-7：ISR 调用图内不得访问**非原子** `static mut`（读写都查，含经 helper 间接）。
/// 只读 `static`（非 mut）与 `AtomicU32/U64` 放行。
#[test]
fn isr_handler_must_not_touch_non_atomic_static_mut() {
    let write = source(
        "isr_static_write.man",
        "static mut X: u64 = 0\n\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    unsafe { *X = 1u64 }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &write);
    assert!(!ok, "ISR 写非原子 static mut 必须报错（ISR-7）");
    assert!(stderr.contains("E-ISR-STATIC-MUT"), "诊断不对：{stderr}");

    let read = source(
        "isr_static_read.man",
        "static mut X: u64 = 0\n\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    let mut v: u64 = 0\n    unsafe { v = *X }\n    if v == 1u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &read);
    assert!(!ok, "ISR 读非原子 static mut 也必须报错（ISR-7）");
    assert!(stderr.contains("E-ISR-STATIC-MUT"), "诊断不对：{stderr}");

    let indirect = source(
        "isr_static_indirect.man",
        "static mut X: u64 = 0\n\nfn bump() {\n    unsafe { *X = *X + 1u64 }\n}\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    bump()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &indirect);
    assert!(!ok, "ISR 经 helper 间接访问 static mut 也必须报错");
    assert!(stderr.contains("E-ISR-STATIC-MUT"), "诊断不对：{stderr}");

    // 只读 static（非 mut）在 ISR 里可以读；Atomic 类型也放行（上面正向用例已覆盖）。
    let readonly = source(
        "isr_static_readonly.man",
        "static X: u64 = 7\n\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    let mut v: u64 = 0\n    unsafe { v = *X }\n    if v == 7u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &readonly);
    assert!(ok, "ISR 读只读 static 必须通过（ISR-7）：{stderr}");

    // 显式豁免：访问非原子 static mut 的函数带 `#[unsafe(reason = "...")]`（理由可审计）。
    let waived = source(
        "isr_static_waived.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut X: u64 = 0\n\n#[unsafe(reason = \"这段是和硬件达成的约定，ISR 独占 X\")]\nfn bump() {\n    unsafe { *X = *X + 1u64 }\n}\n#[unsafe(reason = \"单核：X 由 ISR 独占，主上下文不进该段（见 bump 的理由）\")]\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    bump()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &waived);
    assert!(
        ok,
        "带 `#[unsafe(reason)]` 的显式豁免必须通过（ISR-7）：{stderr}"
    );
}

/// 23 章 R-09：原子指针必须按宽度对齐；不对齐的 `*mut AtomicU64` 在运行期
/// 走 panic（有定义失败），不是 UB / 静默错值（QEMU 实跑；`HEADER` 的 panic handler 打 'P'）。
#[test]
fn misaligned_atomic_pointer_traps_at_runtime() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let text = format!(
        "{HEADER}\nstatic mut RAW: [u8; 16] = [0u8; 16]\n#[entry]\nfn _start() {{\n    let mut p: *mut AtomicU64 = 0usize as *mut AtomicU64\n    unsafe {{ p = (RAW as usize + 4usize) as *mut AtomicU64 }}\n    let mut v: u64 = 0\n    unsafe {{ v = atomic_load_u64(p, 0u32) }}\n    if v == 0u64 {{\n    }}\n    loop {{ }}\n}}\n"
    );
    let elf = build_elf("atomic_misalign.man", &text);
    let serial = boot(&qemu, &elf, 4);
    assert_eq!(
        serial,
        b"P",
        "未对齐的原子访问应走 panic（打印 P），实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

/// GAP-03 R-09 配套：`#[repr(align(N))]` 不能小于静态类型的自然对齐
/// （否则会发弱对齐全局，R-09 的"静态全局免查"就建立在假对齐上）。
#[test]
fn undersized_static_align_is_rejected() {
    let bad_atomic = source(
        "align_bad_atomic.man",
        "#[repr(align(4))]\nstatic mut A: AtomicU64 = 0\nfn f() u64 {\n    unsafe { return atomic_load_u64(A, 0u32) }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_atomic);
    assert!(!ok, "AtomicU64 标 align(4) 必须报错（自然对齐 8）");
    assert!(stderr.contains("E-ATTR-VALUE"), "诊断码不对：{stderr}");

    let bad_plain = source(
        "align_bad_plain.man",
        "#[repr(align(4))]\nstatic X: u64 = 0\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_plain);
    assert!(!ok, "u64 标 align(4) 必须报错（自然对齐 8）");
    assert!(stderr.contains("E-ATTR-VALUE"), "诊断码不对：{stderr}");

    let ok_src = source(
        "align_ok.man",
        "#[repr(align(16))]\nstatic mut A: AtomicU64 = 0\n#[repr(align(4))]\nstatic mut B: AtomicU32 = 0\n",
    );
    let (ok, stderr) = compile(&["--check"], &ok_src);
    assert!(ok, "≥ 自然对齐的 align 必须通过：{stderr}");
}

/// GAP-03 证据：**15 个并发规则负例**（原子内存序/类型/参数个数/对齐之外的类型错误），
/// 每条都必须给出明确诊断码（不得静默接受）。
#[test]
fn concurrency_rules_reject_negative_cases() {
    let head = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic mut A: AtomicU64 = 0\nstatic mut B32: AtomicU32 = 0\n";
    let cases: &[(&str, &str, &str)] = &[
        (
            "load_release",
            "fn f() u64 { unsafe { return atomic_load_u64(A, 2u32) } }",
            "E-UNSUPPORTED",
        ),
        (
            "load_acqrel",
            "fn f() u64 { unsafe { return atomic_load_u64(A, 3u32) } }",
            "E-UNSUPPORTED",
        ),
        (
            "store_acquire",
            "fn f() { unsafe { atomic_store_u64(A, 1u64, 1u32) } }",
            "E-UNSUPPORTED",
        ),
        (
            "store_acqrel",
            "fn f() { unsafe { atomic_store_u64(A, 1u64, 3u32) } }",
            "E-UNSUPPORTED",
        ),
        (
            "load_nonconst",
            "fn f(o: u32) u64 { unsafe { return atomic_load_u64(A, o) } }",
            "E-UNSUPPORTED",
        ),
        (
            "fence_5",
            "fn f() { unsafe { fence(5u32) } }",
            "E-UNSUPPORTED",
        ),
        (
            "fence_nonconst",
            "fn f(o: u32) { unsafe { fence(o) } }",
            "E-UNSUPPORTED",
        ),
        (
            "load_plain_ptr",
            "fn f(p: *mut u64) u64 { unsafe { return atomic_load_u64(p, 0u32) } }",
            "E-TYPE-MISMATCH",
        ),
        (
            "load_const_ptr",
            "fn f(p: *const AtomicU64) u64 { unsafe { return atomic_load_u64(p, 0u32) } }",
            "E-TYPE-MISMATCH",
        ),
        (
            "store_wrong_width",
            "fn f() { unsafe { atomic_store_u64(A, 1u32, 0u32) } }",
            "E-TYPE-MISMATCH",
        ),
        (
            "fetch_wrong_width",
            "fn f() u64 { unsafe { return atomic_fetch_add_u64(A, 1u32, 0u32) } }",
            "E-TYPE-MISMATCH",
        ),
        (
            "cmpxchg_arity",
            "fn f() u64 { unsafe { return atomic_cmpxchg_u64(A, 1u64, 0u32) } }",
            "E-CALL-ARITY",
        ),
        (
            "xchg_arity",
            "fn f() u64 { unsafe { return atomic_xchg_u64(A, 0u32) } }",
            "E-CALL-ARITY",
        ),
        (
            "load_wrong_atomic_ty",
            "fn f(p: *mut AtomicU32) u64 { unsafe { return atomic_load_u64(p, 0u32) } }",
            "E-TYPE-MISMATCH",
        ),
        (
            "fence_wrong_ty",
            "fn f() { unsafe { fence(4i32) } }",
            "E-TYPE-MISMATCH",
        ),
    ];
    for (name, body, code) in cases {
        let src = source(&format!("neg_{name}.man"), &format!("{head}{body}\n"));
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "负例 `{name}` 必须报错（不能静默接受）");
        assert!(
            stderr.contains(code),
            "负例 `{name}` 期望诊断码 {code}，实际：{stderr}"
        );
    }
}

/// GL-04c / 23 章 SS-1、§5.2：不可变 `static` 会被所有上下文共享 ⇒ 类型必须 `Sync`。
/// 非 Sync 类型（裸指针、`Volatile`、`Mmio`、`Cap`、闭包/dyn…）→ `E-STATIC-NOT-SYNC`；
/// `static mut` 不在此强制（访问本就要 `unsafe` + 理由，ISR-7 另行检查），与 Rust 一致。
#[test]
fn immutable_static_must_be_sync() {
    let bad: &[(&str, &str)] = &[
        ("static_ptr.man", "static P: *mut u8 = 0\n"),
        (
            "static_volatile.man",
            "static V: Volatile<u32> = volatile_new(0u32)\n",
        ),
        ("static_mmio.man", "static M: Mmio<u16> = mmio_new(0u16)\n"),
    ];
    for (name, body) in bad {
        let src = source(name, body);
        let (ok, stderr) = compile(&["--check"], &src);
        assert!(!ok, "`{name}` 必须报 E-STATIC-NOT-SYNC（不可共享的类型）");
        assert!(
            stderr.contains("E-STATIC-NOT-SYNC"),
            "`{name}` 诊断码不对：{stderr}"
        );
    }

    // 正例：标量 / 原子 / 只读聚合（Sync）；`static mut` 的裸指针（unsafe 访问）放行。
    let good = source(
        "static_sync_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstatic X: u64 = 7\nstatic A: AtomicU64 = 0\nstatic ARR: [u8; 8] = [0u8; 8]\nstatic mut B: AtomicU64 = 0\nstatic mut P: *mut u8 = 0\nfn f() u64 {\n    unsafe { return atomic_load_u64(B, 0u32) }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &good);
    assert!(ok, "Sync 的不可变 static 必须通过：{stderr}");
}

/// 23 章 ISR-9：ISR 调用图访问/修改任何可变静态状态（含 `AtomicU32/U64`）时，handler 必须带
/// `#[unsafe(reason = "...")]` 声明"谁保证不并发访问"；只读 static / 不碰静态状态的 ISR 不需要。
#[test]
fn isr_static_state_requires_declared_reason() {
    // 负例 1：直接碰原子静态但没有理由
    let direct = source(
        "isr_reason_missing.man",
        "static mut A: AtomicU64 = 0\n\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    unsafe { let _ = atomic_fetch_add_u64(A, 1u64, 0u32) }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &direct);
    assert!(!ok, "ISR 碰静态状态却无理由必须报错（ISR-9）");
    assert!(stderr.contains("E-ISR-REASON"), "诊断不对：{stderr}");

    // 负例 2：经 helper 间接碰原子静态，handler 无理由
    let indirect = source(
        "isr_reason_indirect.man",
        "static mut A: AtomicU64 = 0\n\nfn bump() {\n    unsafe { let _ = atomic_fetch_add_u64(A, 1u64, 0u32) }\n}\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    bump()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &indirect);
    assert!(!ok, "经 helper 间接碰静态状态也必须要求理由");
    assert!(stderr.contains("E-ISR-REASON"), "诊断不对：{stderr}");

    // 正例 1：handler 带理由
    let with_reason = source(
        "isr_reason_ok.man",
        "static mut A: AtomicU64 = 0\n\n#[unsafe(reason = \"单核：只用原子 A，无锁\")]\n#[interrupt(0)]\nfn handler(frame: *const u64) {\n    unsafe { let _ = atomic_fetch_add_u64(A, 1u64, 0u32) }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &with_reason);
    assert!(ok, "带理由的 ISR 必须通过（ISR-9）：{stderr}");

    // 正例 2：不碰静态状态的 ISR 不需要理由
    let no_static = source(
        "isr_reason_none.man",
        "#[interrupt(0)]\nfn handler() {\n    let x: u64 = 1u64\n    if x == 2u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_static);
    assert!(ok, "不碰静态状态的 ISR 不要求理由：{stderr}");

    // 正例 3：只读 static 不是可变静态状态
    let readonly = source(
        "isr_reason_readonly.man",
        "static X: u64 = 7\n\n#[interrupt(0)]\nfn handler() {\n    let mut v: u64 = 0\n    unsafe { v = *X }\n    if v == 7u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &readonly);
    assert!(ok, "只读 static 不触发 ISR-9：{stderr}");
}

/// 23 章 ISR-5 / 12 §12.3.5-c（第 149 轮）：`#[interrupt]` 桩与保存集是 **x86 ABI**
/// （`pushq/iretq/fxsave`）。非 x86 目标以前会静默发出 x86 asm（语义接受、代码生成错）；
/// 现在直接 `E-ISR-TARGET`。x86_64 / i386 仍可用。
#[test]
fn interrupt_handlers_are_x86_only() {
    let src = source("isr_target.man", "#[interrupt(0)]\nfn handler() {\n}\n");

    let (ok, stderr) = compile(&["--check"], &src);
    assert!(ok, "x86_64 上的 ISR 应通过：{stderr}");

    let (ok, stderr) = compile(&["--check", "--target", "i386-unknown-none"], &src);
    assert!(ok, "i386 上的 ISR 应通过（桩是 32 位 cdecl）：{stderr}");

    for triple in [
        "aarch64-unknown-linux-gnu",
        "riscv64-unknown-linux-gnu",
        "thumbv8m.main-none-eabi",
        "wasm32-unknown-unknown",
    ] {
        let (ok, stderr) = compile(&["--check", "--target", triple], &src);
        assert!(
            !ok,
            "{triple} 上的 `#[interrupt]` 必须报错（ISR 桩是 x86 ABI）"
        );
        assert!(
            stderr.contains("E-ISR-TARGET"),
            "{triple} 诊断码不对：{stderr}"
        );
    }

    // 负例证明不再发出 x86 桩：aarch64 的 --emit-ir 必须失败（不是产出 x86 asm 的 IR）。
    let out = Command::new(lanc())
        .args(["--emit-ir", "--target", "aarch64-unknown-linux-gnu"])
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(!out.status.success(), "aarch64 ISR 不应产出 IR");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stdout.contains("pushq") && !stdout.contains("iretq"),
        "aarch64 产物里不应出现 x86 ISR 桩：\n{stdout}"
    );
}

/// 23 章 ISR-4（第 151 轮）：ISR 调用图不得调到 `#[blocking]` 函数（可能阻塞/睡眠）。
/// 负例：直接调用、经 helper 间接调用；正例：主上下文调用 `#[blocking]` 合法、ISR 调普通 helper 合法。
#[test]
fn isr_must_not_call_blocking_functions() {
    // 直接调用
    let direct = source(
        "isr_blocking_direct.man",
        "#[blocking]\nfn wait_io() {\n}\n#[interrupt(0)]\nfn handler() {\n    wait_io()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &direct);
    assert!(!ok, "ISR 直接调用 `#[blocking]` 函数必须报错");
    assert!(stderr.contains("E-ISR-BLOCKING"), "诊断码不对：{stderr}");
    assert!(
        stderr.contains("wait_io") && stderr.contains("handler"),
        "要指名阻塞函数与 handler：{stderr}"
    );

    // 间接：ISR → helper → blocking
    let indirect = source(
        "isr_blocking_indirect.man",
        "#[blocking]\nfn sleep() {\n}\nfn helper() {\n    sleep()\n}\n#[interrupt(0)]\nfn handler() {\n    helper()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &indirect);
    assert!(!ok, "ISR 经 helper 调到 `#[blocking]` 函数也必须报错");
    assert!(stderr.contains("E-ISR-BLOCKING"), "诊断码不对：{stderr}");
    assert!(
        stderr.contains("sleep"),
        "要指名最终阻塞的函数 `sleep`：{stderr}"
    );

    // 正例 1：主上下文（没有 ISR）调 `#[blocking]` 合法
    let main_ok = source(
        "blocking_main_ok.man",
        "#[blocking]\nfn wait_io() {\n}\nfn main_ctx() {\n    wait_io()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &main_ok);
    assert!(ok, "主上下文调用 `#[blocking]` 应通过：{stderr}");

    // 正例 2：ISR 调普通 helper（没有 blocking）合法
    let isr_ok = source(
        "isr_plain_helper_ok.man",
        "#[interrupt(0)]\nfn handler() {\n    helper()\n}\nfn helper() {\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &isr_ok);
    assert!(ok, "ISR 调普通 helper 应通过：{stderr}");
}

/// 23 章 ISR-8（第 151 轮）：ISR 内不得嵌套 `CriticalSection`（中断门入口已清 IF）。
/// 同时锁"令牌析构不算分配"：ISR 内用令牌只报 `E-ISR-CS`，不再误报 `E-ISR-ALLOC`；
/// `#[no_alloc]` 里用令牌也合法（析构只是 `popfq`）。
#[test]
fn isr_must_not_enter_critical_section() {
    // 直接：ISR 内创建令牌
    let direct = source(
        "isr_cs_direct.man",
        "#[interrupt(0)]\nfn handler() {\n    let _cs = critical_section_enter()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &direct);
    assert!(!ok, "ISR 内创建 CriticalSection 令牌必须报错");
    assert!(stderr.contains("E-ISR-CS"), "诊断码不对：{stderr}");
    assert!(
        !stderr.contains("E-ISR-ALLOC"),
        "CS 令牌析构不是分配，不应误报 E-ISR-ALLOC：{stderr}"
    );

    // 间接：ISR → helper → 令牌
    let indirect = source(
        "isr_cs_indirect.man",
        "fn helper() {\n    let _cs = critical_section_enter()\n}\n#[interrupt(0)]\nfn handler() {\n    helper()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &indirect);
    assert!(!ok, "ISR 经 helper 创建令牌也必须报错");
    assert!(stderr.contains("E-ISR-CS"), "诊断码不对：{stderr}");

    // 正例 1：主上下文用令牌合法
    let main_ok = source(
        "cs_main_ok.man",
        "fn main_ctx() {\n    let _cs = critical_section_enter()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &main_ok);
    assert!(ok, "主上下文用令牌应通过：{stderr}");

    // 正例 2：ISR 只用原子（带并发理由）不触发 ISR-8
    let isr_ok = source(
        "isr_atomic_ok.man",
        "static mut TICKS: AtomicU64 = 0\n#[unsafe(reason = \"单核：ISR 只 fetch_add，主上下文 atomic_load\")]\n#[interrupt(0)]\nfn handler() {\n    unsafe { let _ = atomic_fetch_add_u64(TICKS, 1u64, 0u32) }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &isr_ok);
    assert!(ok, "ISR 只用原子应通过：{stderr}");

    // 正例 3：`#[no_alloc]` 函数可用令牌（析构不分配）
    let no_alloc_ok = source(
        "no_alloc_cs_ok.man",
        "#[no_alloc]\nfn f() {\n    let _cs = critical_section_enter()\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_alloc_ok);
    assert!(
        ok,
        "CriticalSection 析构不分配，`#[no_alloc]` 里应允许：{stderr}"
    );
}

/// 第 151 轮 `#[blocking]` 属性契约：
/// - 只能写在函数上（struct 上报 `E-ATTR-UNSUPPORTED`）；
/// - 不能与 `#[interrupt]` 同用（ISR 本身不得阻塞，报 `E-ATTR-VALUE`）；
/// - 普通函数上合法且不产生警告。
#[test]
fn blocking_attribute_rules() {
    let on_struct = source(
        "blocking_on_struct.man",
        "#[blocking]\nstruct S {\n    x: u32\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &on_struct);
    assert!(!ok, "`#[blocking]` 写在 struct 上必须报错");
    assert!(
        stderr.contains("E-ATTR-UNSUPPORTED") && stderr.contains("只能写在函数上"),
        "诊断不对：{stderr}"
    );

    let conflict = source(
        "blocking_interrupt_conflict.man",
        "#[blocking]\n#[interrupt(0)]\nfn handler() {\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &conflict);
    assert!(!ok, "`#[blocking]` + `#[interrupt]` 必须报错");
    assert!(stderr.contains("E-ATTR-VALUE"), "诊断码不对：{stderr}");

    let ok_fn = source("blocking_fn_ok.man", "#[blocking]\nfn wait_io() {\n}\n");
    let (ok, stderr) = compile(&["--check"], &ok_fn);
    assert!(ok, "`#[blocking]` 写在普通函数上应通过：{stderr}");
}

/// 23 章 SYN-3（第 152 轮）：`Shared<T>` 只能凭 `CriticalSection` 令牌访问。
/// 正例：令牌作用域内 `shared_write`/`shared_read`；helper 持 `&Shared<T>`/`&mut Shared<T>`
/// 自己拿令牌。IR：volatile store/load + 令牌 `pushfq`/`popfq`。
/// 负例：无令牌 / 第二参给字面量 / 第一参不是 Shared / 写不可变地点 → `E-TYPE-MISMATCH`。
#[test]
fn shared_access_requires_critical_section_token() {
    let ok_src = source(
        "shared_ok.man",
        "fn main_ctx() {\n    let mut s = shared_new(0u64)\n    let cs = critical_section_enter()\n    shared_write(s, &cs, 42u64)\n    let v = shared_read(s, &cs)\n    if v == 42u64 {\n    }\n}\n",
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&ok_src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("store volatile i64 42"),
        "Shared 写应是 volatile store：\n{ir}"
    );
    assert!(
        ir.contains("load volatile i64"),
        "Shared 读应是 volatile load：\n{ir}"
    );
    assert!(
        ir.contains("pushfq") && ir.contains("popfq"),
        "令牌构造/析构应在 IR 里：\n{ir}"
    );

    // helper 持 &Shared<T> 自己拿令牌；&mut Shared<T> 写
    let helper = source(
        "shared_helper.man",
        "fn read(s: &Shared<u64>) u64 {\n    let cs = critical_section_enter()\n    let v = shared_read(*s, &cs)\n    return v\n}\nfn write(s: &mut Shared<u64>) {\n    let cs = critical_section_enter()\n    shared_write(*s, &cs, 5u64)\n}\nfn main_ctx() {\n    let mut s = shared_new(0u64)\n    write(&mut s)\n    let x = read(&s)\n    if x == 5u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &helper);
    assert!(ok, "helper 持 &Shared<T> 自己拿令牌应通过：{stderr}");

    // 无令牌（第二参给数字）
    let no_token = source(
        "shared_no_token.man",
        "fn f() {\n    let mut s = shared_new(0u64)\n    shared_write(s, 42u64, 1u64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_token);
    assert!(!ok, "shared_write 无令牌必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "诊断码不对：{stderr}");

    // 读的第二参给字面量
    let read_bad = source(
        "shared_read_bad_token.man",
        "fn f() {\n    let s = shared_new(0u64)\n    let x = shared_read(s, 7u64)\n    if x == 0u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &read_bad);
    assert!(!ok, "shared_read 第二参不是 &CriticalSection 必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "诊断码不对：{stderr}");

    // 第一参不是 Shared
    let wrong_target = source(
        "shared_wrong_target.man",
        "fn f() {\n    let cs = critical_section_enter()\n    let x = shared_read(7u64, &cs)\n    if x == 0u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &wrong_target);
    assert!(!ok, "第一参不是 Shared<T> 必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "诊断码不对：{stderr}");

    // 写不可变地点
    let immut = source(
        "shared_immut_write.man",
        "fn f() {\n    let s = shared_new(0u64)\n    let cs = critical_section_enter()\n    shared_write(s, &cs, 1u64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &immut);
    assert!(!ok, "shared_write 写不可变 Shared 地点必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "诊断码不对：{stderr}");
}

/// 第 152/155 轮（SYN-3）：`Shared<T>` 非 Copy；T 必须是**可 Copy 的纯数据**
/// （标量/裸指针/Copy 结构体/数组/元组）；String/含 String 的结构体/引用/令牌等**非 Copy**
/// 载荷一律 `E-UNSUPPORTED`（读是拷贝、写是整值替换，非 Copy 会复制所有权）。
#[test]
fn shared_is_noncopy_and_requires_copy_data() {
    let move_use = source(
        "shared_move.man",
        "fn f() {\n    let a = shared_new(0u32)\n    let b = a\n    let c = a\n    let _ = b\n    let _ = c\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &move_use);
    assert!(!ok, "Shared 非 Copy：再用必须报错");
    assert!(stderr.contains("E-USE-AFTER-MOVE"), "诊断码不对：{stderr}");

    // 非 Copy 载荷：String
    let string_payload = source(
        "shared_string.man",
        "fn f() {\n    let s = shared_new(string_new())\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &string_payload);
    assert!(!ok, "Shared<String> 必须报错（非 Copy）");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");

    // 含 String 字段的结构体（整体非 Copy）
    let struct_string = source(
        "shared_struct_string.man",
        "struct Bad {\n    s: String,\n    n: u64\n}\nfn f() {\n    let b = Bad(string_new(), 1u64)\n    let s = shared_new(b)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &struct_string);
    assert!(!ok, "Shared<含 String 的结构体> 必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");

    // 引用载荷：生命周期无法证明
    let ref_payload = source(
        "shared_ref.man",
        "fn f() {\n    let x = 1u64\n    let s = shared_new(&x)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &ref_payload);
    assert!(!ok, "Shared<&u64> 必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");

    // 令牌载荷：非 Copy 且不能在共享单元里复制
    let cs_payload = source(
        "shared_cs.man",
        "fn f() {\n    let s = shared_new(critical_section_enter())\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &cs_payload);
    assert!(!ok, "Shared<CriticalSection> 必须报错");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");

    let drop_shared = source(
        "shared_drop.man",
        "fn f() {\n    let s = shared_new(0u32)\n    drop(s)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &drop_shared);
    assert!(!ok, "drop(Shared) 必须报错");
    assert!(stderr.contains("E-DROP-CAP"), "诊断码不对：{stderr}");

    let static_init = source(
        "shared_static.man",
        "static S: Shared<u64> = shared_new(0u64)\n",
    );
    let (ok, stderr) = compile(&["--check"], &static_init);
    assert!(!ok, "static 初值必须是常量（不能 shared_new）");
    assert!(stderr.contains("E-UNSUPPORTED"), "诊断码不对：{stderr}");

    // #[no_alloc] + Shared：析构空操作，不算分配
    let no_alloc = source(
        "shared_no_alloc.man",
        "#[no_alloc]\nfn f() {\n    let mut s = shared_new(0u64)\n    let cs = critical_section_enter()\n    shared_write(s, &cs, 1u64)\n    let v = shared_read(s, &cs)\n    if v == 1u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_alloc);
    assert!(ok, "#[no_alloc] 里用 Shared 应通过（析构不分配）：{stderr}");

    // ISR 内创建 Shared + 令牌 → E-ISR-CS（不误报 E-ISR-ALLOC）
    let isr = source(
        "shared_isr.man",
        "#[interrupt(0)]\nfn handler() {\n    let s = shared_new(0u32)\n    let cs = critical_section_enter()\n    let v = shared_read(s, &cs)\n    if v == 0u32 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &isr);
    assert!(!ok, "ISR 内创建令牌必须报错");
    assert!(stderr.contains("E-ISR-CS"), "诊断码不对：{stderr}");
    assert!(
        !stderr.contains("E-ISR-ALLOC"),
        "Shared/令牌析构不是分配，不应误报 E-ISR-ALLOC：{stderr}"
    );
}

/// 第 155 轮（SYN-3）：`Shared<T>` 放宽到 **Copy 聚合**（Copy 结构体/数组/元组）——
/// 读写是与 T 同布局的整值 volatile load/store；令牌门控不变（无令牌 `E-TYPE-MISMATCH`）。
#[test]
fn shared_aggregate_payloads_are_token_gated() {
    let agg = source(
        "shared_agg_ok.man",
        "struct Pair {\n    a: u64,\n    b: u64\n}\nfn f() {\n    let mut s = shared_new(Pair(1u64, 2u64))\n    let cs = critical_section_enter()\n    let p = shared_read(s, &cs)\n    if p.a == 1u64 && p.b == 2u64 {\n        shared_write(s, &cs, Pair(3u64, 4u64))\n    }\n    let q = shared_read(s, &cs)\n    if q.a == 3u64 {\n    }\n    let mut arr = shared_new([1u64, 2u64])\n    let cs2 = critical_section_enter()\n    let v = shared_read(arr, &cs2)\n    if v[0] == 1u64 {\n        shared_write(arr, &cs2, [3u64, 4u64])\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &agg);
    assert!(ok, "Shared<Copy 结构体/数组> 应通过：{stderr}");

    // IR：整值 volatile load/store（结构体 { i64, i64 }、数组 [2 x i64]）+ 令牌 cli/popfq
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&agg)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("load volatile %struct.0") && ir.contains("store volatile %struct.0"),
        "Shared<Pair> 应发整值 volatile load/store：\n{ir}"
    );
    assert!(
        ir.contains("load volatile [2 x i64]") && ir.contains("store volatile [2 x i64]"),
        "Shared<[u64; 2]> 应发整值 volatile load/store：\n{ir}"
    );
    assert!(
        ir.contains("pushfq") && ir.contains("popfq"),
        "令牌 cli/popfq 应在 IR 里"
    );
    // 无令牌：聚合读写同样被拦
    let no_token = source(
        "shared_agg_no_token.man",
        "struct Pair {\n    a: u64,\n    b: u64\n}\nfn f() {\n    let s = shared_new(Pair(1u64, 2u64))\n    let p = shared_read(s, 1u64)\n    if p.a == 1u64 {\n    }\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &no_token);
    assert!(!ok, "聚合 Shared 无令牌必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "诊断码不对：{stderr}");
    // 写值类型不匹配
    let bad_write = source(
        "shared_agg_bad_write.man",
        "struct Pair {\n    a: u64,\n    b: u64\n}\nfn f() {\n    let s = shared_new(Pair(1u64, 2u64))\n    let cs = critical_section_enter()\n    shared_write(s, &cs, 1u64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &bad_write);
    assert!(!ok, "Shared<Pair> 写 u64 必须报错");
    assert!(stderr.contains("E-TYPE-MISMATCH"), "诊断码不对：{stderr}");
}

/// 第 164 轮 P0（conformance 扩量抓到）：f32↔f64 的 `as` 必须发 `fpext`/`fptrunc`。
/// 旧 `int_bits` 把 Float 落到默认 64 位，f32/f64 都当 64 位 → 发非法
/// `bitcast float %t0 to double`（语义层接受、codegen 拒绝 = P0）。
#[test]
fn float_width_casts_emit_fpext_and_fptrunc() {
    let src = source(
        "float_width_cast.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nfn widen(x: f32) f64 {\n    return x as f64\n}\nfn narrow(x: f64) f32 {\n    return x as f32\n}\n",
    );
    let out = Command::new(lanc())
        .args(["--emit-ir"])
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "浮点宽度转换应能出 IR：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("fpext float"),
        "f32→f64 应发 fpext float：\n{ir}"
    );
    assert!(
        ir.contains("fptrunc double"),
        "f64→f32 应发 fptrunc double：\n{ir}"
    );
    assert!(
        !ir.contains("bitcast float") && !ir.contains("bitcast double"),
        "浮点位宽转换不能发 bitcast：\n{ir}"
    );
}

/// 第 164 轮（conformance 扩量抓到）：结构体字段名必须唯一。
/// 旧 `fill_struct_decl` 直接填字段，重复字段会让字段访问/布局含义不明。
#[test]
fn duplicate_struct_fields_are_rejected() {
    let src = source(
        "dup_struct_fields.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct P {\n    x: i64,\n    x: i64,\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &src);
    assert!(!ok, "重复结构体字段必须被拒");
    assert!(
        stderr.contains("E-RESOLVE-DUPLICATE"),
        "诊断码不对：{stderr}"
    );
    assert!(stderr.contains("重复定义"), "应说明重复定义：{stderr}");
}

/// 第 193 轮：`assert(cond)` 内建——true 正常返回；false 走 panic（有定义失败）；条件非 bool 编译报错。
/// 用 `exit(9)` 作 panic 出口，避免 false 分支卡在 `loop {}` 把测试挂死。
#[test]
fn assert_builtin_panics_on_false_and_passes_on_true() {
    let home = target_home("assert");
    let ok = source(
        "assert_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    assert(1i64 < 2i64)\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "assert(true) 应正常通过：{out}{err}");

    let bad = source(
        "assert_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    assert(2i64 < 1i64)\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", bad.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "assert(false) 应走 panic handler（exit 9）：{out}{err}"
    );

    let wrong = source(
        "assert_ty.man",
        "fn main() i64 {\n    assert(1i64)\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", wrong.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "assert(整数) 应被类型检查拒绝：{out}{err}");
    assert!(
        err.contains("assert") && err.contains("bool"),
        "诊断应指出 assert 的条件要 bool：{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 203 轮：`assert_eq(a, b)` 内建——同类型标量相等通过；不等走 panic（exit 9）；
/// 两侧类型不一致/非标量/参数个数不对在编译期报错。
#[test]
fn assert_eq_builtin_passes_equal_panics_unequal_and_checks_types() {
    let home = target_home("assert-eq");
    let ok = source(
        "assert_eq_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    assert_eq(7i64, 7i64)\n    assert_eq(true, true)\n    assert_eq(1.5, 1.5)\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "assert_eq(相等) 应通过（i64/bool/f64）：{out}{err}"
    );

    let bad = source(
        "assert_eq_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    assert_eq(7i64, 8i64)\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", bad.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "assert_eq(不等) 应走 panic handler（exit 9）：{out}{err}"
    );
    assert!(
        out.contains("assert_eq 失败: left = 7, right = 8"),
        "第 219 轮：assert_eq 失败消息应打印两侧值：stdout={out} stderr={err}"
    );

    let mismatch = source(
        "assert_eq_ty.man",
        "fn main() i64 {\n    assert_eq(1i64, 2i32)\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", mismatch.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "两侧类型不一致应报错：{out}{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH") && err.contains("assert_eq"),
        "诊断应指出 assert_eq 两侧类型不一致：{err}"
    );

    let unsupported = source(
        "assert_eq_agg.man",
        "struct P {\n    x: i64,\n}\nfn main() i64 {\n    assert_eq(P(1i64), P(1i64))\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", unsupported.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "非标量应报错：{out}{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("assert_eq"),
        "诊断应说明 assert_eq 仅支持标量：{err}"
    );

    let arity = source(
        "assert_eq_arity.man",
        "fn main() i64 {\n    assert_eq(1i64)\n    return 0\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", arity.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "参数个数不对应报错：{out}{err}");
    assert!(
        err.contains("assert_eq") && err.contains("2 个参数"),
        "诊断应说明 assert_eq 需要 2 个参数：{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 230 轮：`assert(cond, msg)` / `assert_eq(a, b, msg)` 可选 `&str` 消息——
/// host 失败时先打印自定义消息再 panic；`&String` 隐式转 `&str`；类型/参数个数错误在编译期报。
#[test]
fn assert_and_assert_eq_optional_messages() {
    let home = target_home("assert-msg");
    let run_src = source(
        "assert_msg_run.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let ok = string_from(\"ok\")\n    assert(1i64 < 2i64, \"cond ok\")\n    assert(1i64 < 2i64, &ok)\n    assert_eq(3i64, 3i64, \"eq ok\")\n    assert_eq(true, true, &ok)\n    let s = string_from(\"why\")\n    assert(2i64 < 1i64, &s)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", run_src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "带消息的 assert(false) 应走 panic：{out}{err}"
    );
    assert!(
        out.contains("assert 失败: why"),
        "assert 失败应打印自定义消息（&String 隐式转 &str）：stdout={out} stderr={err}"
    );
    assert!(
        !out.contains("cond ok") && !out.contains("eq ok"),
        "通过的 assert/assert_eq 不应打印消息：stdout={out}"
    );

    let eq_msg = source(
        "assert_eq_msg.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    assert_eq(3i64, 4i64, \"counts differ\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", eq_msg.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "带消息的 assert_eq(不等) 应走 panic：{out}{err}"
    );
    assert!(
        out.contains("assert_eq 失败: counts differ; left = 3, right = 4"),
        "assert_eq 失败应打印消息+两侧值：stdout={out} stderr={err}"
    );

    let bad_ty = source(
        "assert_msg_ty.man",
        "fn main() i64 {\n    assert(true, 42i64)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", bad_ty.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "assert 消息类型不对应报错：{out}{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH") && err.contains("assert") && err.contains("&str"),
        "诊断应说明 assert 的消息要 &str：{err}"
    );

    let bad_arity = source(
        "assert_msg_arity.man",
        "fn main() i64 {\n    assert_eq(1i64, 1i64, \"m\", \"n\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", bad_arity.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "assert_eq 4 个参数应报错：{out}{err}");
    assert!(
        err.contains("E-CALL-ARITY") && err.contains("assert_eq"),
        "诊断应指出 assert_eq 参数个数：{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 233 轮：`assert_ne(a, b[, msg])` —— 同类型标量不等通过、相等走 panic；host 失败先打印
/// `assert_ne 失败: [<msg>; ]left = …, right = …`；类型/非标量/参数个数错误在编译期报。
#[test]
fn assert_ne_builtin_passes_panics_and_checks() {
    let home = target_home("assert-ne");
    let ok = source(
        "assert_ne_ok.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    let s = string_from(\"s\")\n    assert_ne(1i64, 2i64)\n    assert_ne(1.5f64, 2.5f64)\n    assert_ne(true, false)\n    assert_ne('a', 'b')\n    assert_ne(1i64, 2i64, \"diff ok\")\n    assert_ne(1i64, 2i64, &s)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", ok.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "不等的 assert_ne 应通过：{out}{err}");

    let bad = source(
        "assert_ne_bad.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    assert_ne(1i64, 1i64)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", bad.to_str().expect("utf8")]);
    assert_eq!(code, Some(9), "相等的 assert_ne 应走 panic：{out}{err}");
    assert!(
        out.contains("assert_ne 失败: left = 1, right = 1"),
        "assert_ne 失败应打印两侧值：stdout={out} stderr={err}"
    );

    let bad_msg = source(
        "assert_ne_bad_msg.man",
        "#[panic_handler]\nfn on_panic() ! {\n    exit(9i32)\n    loop { }\n}\nextern \"C\" fn exit(code: i32)\nfn main() i64 {\n    assert_ne(3i64, 3i64, \"should differ\")\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--run", bad_msg.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(9),
        "带消息的 assert_ne(相等) 应走 panic：{out}{err}"
    );
    assert!(
        out.contains("assert_ne 失败: should differ; left = 3, right = 3"),
        "assert_ne 失败应打印消息+两侧值：stdout={out} stderr={err}"
    );

    let mismatch = source(
        "assert_ne_ty.man",
        "fn main() i64 {\n    assert_ne(1i64, 2i32)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", mismatch.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "两侧类型不一致应报错：{out}{err}");
    assert!(
        err.contains("E-TYPE-MISMATCH") && err.contains("assert_ne"),
        "诊断应指出 assert_ne 两侧类型不一致：{err}"
    );

    let unsupported = source(
        "assert_ne_agg.man",
        "struct P {\n    x: i64,\n}\nfn main() i64 {\n    assert_ne(P(1i64), P(1i64))\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", unsupported.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "非标量应报错：{out}{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("assert_ne"),
        "诊断应说明 assert_ne 仅支持标量：{err}"
    );

    let arity = source(
        "assert_ne_arity.man",
        "fn main() i64 {\n    assert_ne(1i64)\n    return 0i64\n}\n",
    );
    let (code, out, err) = run_in(&home, &["--check", arity.to_str().expect("utf8")]);
    assert_eq!(code, Some(1), "参数个数不对应报错：{out}{err}");
    assert!(
        err.contains("E-CALL-ARITY") && err.contains("assert_ne"),
        "诊断应说明 assert_ne 参数个数：{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 第 325 轮：静态 `lanc-checks` 目录的陈旧清理语义——**>15min** 的旧文件（含子目录内）被清、空子目录删；
/// **新鲜**文件（本 run/并发 run）保留；`sweep_stale` 可重复调用且不误伤新鲜内容。
#[test]
fn stale_static_check_dir_entries_are_swept() {
    let d = dir();
    let old = d.join(format!("sweep-old-{}.man", std::process::id()));
    let fresh = d.join(format!("sweep-fresh-{}.man", std::process::id()));
    std::fs::write(&old, "// old").unwrap();
    std::fs::write(&fresh, "// fresh").unwrap();
    // 把 old 的 mtime 设为 30 分钟前（>15min 阈值）。
    let f = std::fs::File::options().write(true).open(&old).unwrap();
    f.set_modified(std::time::SystemTime::now() - Duration::from_secs(30 * 60))
        .unwrap();
    drop(f);
    // 子目录：旧文件 + 新鲜文件 → 旧文件删、新鲜保留、目录保留；纯旧文件的子目录 → 整个目录删。
    let mix = d.join(format!("sweep-mix-{}", std::process::id()));
    let old_only = d.join(format!("sweep-oldonly-{}", std::process::id()));
    std::fs::create_dir_all(&mix).unwrap();
    std::fs::create_dir_all(&old_only).unwrap();
    let mix_old = mix.join("old.txt");
    let mix_fresh = mix.join("fresh.txt");
    let oo = old_only.join("old.txt");
    std::fs::write(&mix_old, "old").unwrap();
    std::fs::write(&mix_fresh, "fresh").unwrap();
    std::fs::write(&oo, "old").unwrap();
    for p in [&mix_old, &oo] {
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(std::time::SystemTime::now() - Duration::from_secs(30 * 60))
            .unwrap();
    }
    sweep_stale(&d);
    assert!(!old.exists(), ">15min 的旧文件应被清理：{}", old.display());
    assert!(fresh.exists(), "新鲜文件不应被清理：{}", fresh.display());
    assert!(!mix_old.exists(), "子目录内旧文件应被清理");
    assert!(mix_fresh.exists(), "子目录内新鲜文件应保留");
    assert!(mix.exists(), "含新鲜文件的子目录不应被删");
    assert!(!old_only.exists(), "只剩旧文件的子目录应被删");
    // 再次 sweep（幂等）：新鲜仍保留。
    sweep_stale(&d);
    assert!(fresh.exists(), "重复 sweep 不应误删新鲜文件");
    let _ = std::fs::remove_file(&fresh);
    let _ = std::fs::remove_dir_all(&mix);
}

/// 第 330 轮：`lanc-<pid>` 旧构建目录清理语义——**目录内文件最新 mtime >15min** 的 `lanc-<数字>` 目录被删
/// （即便目录自身 mtime 新：Windows 写文件不更新目录 mtime）；含新鲜文件的目录保留；其它名字不碰；幂等。
#[test]
fn stale_lanc_build_dirs_are_swept() {
    let tmp = std::env::temp_dir();
    let old_pid = 990001u32 + (std::process::id() % 1000) * 10;
    let old_dir = tmp.join(format!("lanc-{old_pid}"));
    let fresh_pid = old_pid + 1;
    let fresh_dir = tmp.join(format!("lanc-{fresh_pid}"));
    let _ = std::fs::remove_dir_all(&old_dir);
    let _ = std::fs::remove_dir_all(&fresh_dir);
    std::fs::create_dir_all(&old_dir).unwrap();
    std::fs::create_dir_all(&fresh_dir).unwrap();
    let old_file = old_dir.join("a.out");
    let fresh_file = fresh_dir.join("a.out");
    std::fs::write(&old_file, "old").unwrap();
    std::fs::write(&fresh_file, "fresh").unwrap();
    let f = std::fs::File::options()
        .write(true)
        .open(&old_file)
        .unwrap();
    f.set_modified(std::time::SystemTime::now() - Duration::from_secs(30 * 60))
        .unwrap();
    drop(f);
    // 非 `lanc-<数字>` 名字不碰。
    let other = tmp.join(format!("lanc-keep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&other);
    std::fs::create_dir_all(&other).unwrap();
    sweep_stale_lanc_build_dirs();
    assert!(
        !old_dir.exists(),
        "文件 mtime >15min 的 lanc-<pid> 应被清理：{}",
        old_dir.display()
    );
    assert!(
        fresh_dir.exists(),
        "含新鲜文件的 lanc-<pid> 不应被清理：{}",
        fresh_dir.display()
    );
    assert!(
        other.exists(),
        "非 lanc-<数字> 的目录不应被碰：{}",
        other.display()
    );
    // 幂等：再扫一次不报错、新鲜仍保留。
    sweep_stale_lanc_build_dirs();
    assert!(fresh_dir.exists(), "重复 sweep 不应误删新鲜目录");
    let _ = std::fs::remove_dir_all(&fresh_dir);
    let _ = std::fs::remove_dir_all(&other);
}

/// 第 396 轮：**D16 完整性补全——未列入 manifest 的额外文件 + 重复条目**——旧代码只校验 manifest 里列出的
/// 文件：往便携包里塞 `bin/evil.dll` / 残留文件不会被发现，D16 仍 `[ok]「便携包完整」`；同一 path 列两次也各自
/// 校验通过。`dist/package.ps1/sh` 的 manifest 覆盖包内全部文件（枚举 stage 后才写 manifest.json、SBOM 回填），
/// 唯二例外 = `manifest.json` 自身与正在运行的 `bin/lanc.exe` 本体。现：多出未列文件 → E-DOCTOR-MANIFEST
/// 「未列入 manifest 的额外文件」；重复条目 →「manifest 条目重复」；正常包/仅 bin/lanc 未列仍 [ok]。
#[test]
fn doctor_d16_detects_extra_unlisted_files_and_duplicate_entries() {
    const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let root = std::env::temp_dir().join(format!("lanc-portable-extra-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    std::fs::write(root.join("README.md"), b"hello").expect("写 README");
    let doctor = |manifest: &str| -> (Option<i32>, String, String) {
        std::fs::write(root.join("manifest.json"), manifest).expect("写 manifest");
        let out = Command::new(root.join("bin/lanc.exe"))
            .arg("doctor")
            .env("MAN_HOME", root.join("home"))
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 portable doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let good = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );

    // ① 基线：README 列出 + manifest.json + bin/lanc.exe（运行本体）→ D16 [ok]、exit 0。
    let (code, text, err) = doctor(&good);
    assert_eq!(code, Some(0), "正常包应 exit 0：{text}{err}");
    assert!(
        text.contains("[ok]")
            && text.contains("D16")
            && text.contains("便携包完整（校验 1 个文件）"),
        "D16 应 [ok] 便携包完整：{text}"
    );
    assert!(!text.contains("额外文件"), "正常包不应报额外文件：{text}");

    // ② 塞入未列文件 bin/evil.dll → D16 error 并点名；旧代码只校 README、仍 [ok]。
    std::fs::write(root.join("bin/evil.dll"), b"evil").expect("塞 evil.dll");
    let (code, text, err) = doctor(&good);
    assert_eq!(code, Some(1), "有未列文件应 exit 1：{text}{err}");
    assert!(
        text.contains("E-DOCTOR-MANIFEST")
            && text.contains("未列入 manifest 的额外文件")
            && text.contains("bin/evil.dll"),
        "应报 E-DOCTOR-MANIFEST 并点名 bin/evil.dll：{text}"
    );
    std::fs::remove_file(root.join("bin/evil.dll")).expect("删 evil.dll");

    // ③ 深层目录残留 lib/extra/x.txt → 同样被抓到（递归）。
    std::fs::create_dir_all(root.join("lib/extra")).expect("建 lib/extra");
    std::fs::write(root.join("lib/extra/x.txt"), b"x").expect("写残留");
    let (code, text, _) = doctor(&good);
    assert_eq!(code, Some(1), "深层未列文件应 exit 1：{text}");
    assert!(
        text.contains("未列入 manifest 的额外文件") && text.contains("lib/extra/x.txt"),
        "应点名 lib/extra/x.txt：{text}"
    );
    std::fs::remove_dir_all(root.join("lib")).expect("删 lib");

    // ④ 重复条目（README.md 列两次、两次哈希都对）→ 「manifest 条目重复」exit 1；旧代码通过 → [ok]。
    let dup = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}},{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    let (code, text, err) = doctor(&dup);
    assert_eq!(code, Some(1), "重复条目应 exit 1：{text}{err}");
    assert!(
        text.contains("E-DOCTOR-MANIFEST")
            && text.contains("manifest 条目重复")
            && text.contains("README.md"),
        "应报 manifest 条目重复并点名：{text}"
    );

    // ⑤ 恢复正常清单 → 回到 [ok] exit 0（不误报 bin/lanc.exe / manifest.json）。
    let (code, text, err) = doctor(&good);
    assert_eq!(code, Some(0), "恢复后应 exit 0：{text}{err}");
    assert!(text.contains("便携包完整"), "恢复后 D16 应 [ok]：{text}");
    let _ = std::fs::remove_dir_all(&root);
}

/// 第 398 轮：**D16 拒绝 rooted 路径条目**——`path = "/tmp/.../outside.txt"`（Windows 上无盘符前缀，`is_absolute()`
/// 为 false；`root.join` 却跳到当前盘根）旧代码判「条目合法」并**读包外文件校验通过**、D16 `[ok]` exit 0。
/// 现 `has_root()`/前导 `/` 或 `\` 一律「条目非法」exit 1；带盘符绝对路径与 `..` 仍拒；正常相对清单不受影响。
#[test]
fn doctor_d16_rejects_rooted_path_entries() {
    const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let dir = std::env::temp_dir().join(format!("lanc-portable-rooted-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = dir.join("pkg");
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    std::fs::write(root.join("README.md"), b"hello").expect("写 README");
    std::fs::write(dir.join("outside.txt"), b"hello").expect("写包外文件");
    let doctor = |manifest: &str| -> (Option<i32>, String, String) {
        std::fs::write(root.join("manifest.json"), manifest).expect("写 manifest");
        let out = Command::new(root.join("bin/lanc.exe"))
            .arg("doctor")
            .env("MAN_HOME", dir.join("home"))
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 portable doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let good = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );

    // ① 基线：README 相对路径 → D16 [ok]。
    let (code, text, err) = doctor(&good);
    assert_eq!(code, Some(0), "基线应 exit 0：{text}{err}");
    assert!(text.contains("便携包完整"), "基线 D16 应 [ok]：{text}");

    // ② rooted 路径（无盘符）：指向包外 outside.txt（sha/bytes 都对）→ 必须「条目非法」exit 1。
    //    Windows 上 `C:\tmp\...` 的 rooted 形式是 `/tmp/.../outside.txt`。
    let rooted = format!(
        "/{}",
        dir.join("outside.txt")
            .to_string_lossy()
            .replace('\\', "/")
            .trim_start_matches('/')
    );
    let m_rooted = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"{rooted}\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    let (code, text, err) = doctor(&m_rooted);
    assert_eq!(
        code,
        Some(1),
        "rooted 条目应 exit 1（旧代码读包外并 [ok]）：{text}{err}"
    );
    assert!(
        text.contains("E-DOCTOR-MANIFEST")
            && text.contains("条目非法")
            && text.contains("outside.txt"),
        "应报条目非法并点名 outside.txt：{text}"
    );
    assert!(
        !text.contains("便携包完整（校验 1 个文件）"),
        "不得报便携包完整：{text}"
    );

    // ③ 带盘符的绝对路径仍拒（既有 360 行为保持）。
    let abs = dir.join("outside.txt").to_string_lossy().replace('\\', "/");
    let m_abs = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"{abs}\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    let (code, text, _) = doctor(&m_abs);
    assert_eq!(code, Some(1), "绝对路径应 exit 1：{text}");
    assert!(text.contains("条目非法"), "绝对路径应报条目非法：{text}");

    // ④ 恢复相对清单 → [ok] exit 0（不误伤）。
    let (code, text, err) = doctor(&good);
    assert_eq!(code, Some(0), "恢复后应 exit 0：{text}{err}");
    assert!(text.contains("便携包完整"), "恢复后应 [ok]：{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 第 402 轮：**`target add <host>` 不再建重复副本；旧 bug 残留的 host 已装副本可删**——旧 `target add <host>` 会新建
/// `targets/<host>/`：host 本就 builtin → `target list` 出现两行同 triple（builtin + installed）；且 `target remove <host>`
/// 按「host 不能删（本来也不在 targets/ 里）」拒绝 → 副本永远删不掉。现：add host → 幂等说明、不建目录；`--file`
/// 包 triple == host → 拒绝；`remove <host>`：有已装副本（旧残留）就删副本并说明 builtin 仍在，否则维持拒绝。
#[test]
fn target_add_host_is_noop_and_stale_copy_removable() {
    let home = target_home("hostadd");
    // 从 `target list` 第一数据行（含 builtin）取 host triple，避免把 Windows/Linux host 写死。
    let (code, out, err) = run_in(&home, &["target", "list"]);
    assert_eq!(code, Some(0), "list 应成功：{out}{err}");
    let host = out
        .lines()
        .find(|l| l.contains("builtin"))
        .and_then(|l| l.split_whitespace().next())
        .expect("list 第一数据行应有 host triple")
        .to_string();

    // ① `target add <host>`：exit 0 + 幂等说明；不建 targets/<host>；list 里 host 只出现一次。
    let (code, out, err) = run_in(&home, &["target", "add", &host]);
    assert_eq!(
        code,
        Some(0),
        "`target add <host>` 应 exit 0（幂等）：out={out} err={err}"
    );
    assert!(
        out.contains("宿主目标") && out.contains("不用登记"),
        "应说明是宿主目标、不用登记：{out}"
    );
    assert!(
        !home.join("targets").join(&host).exists(),
        "不应建 targets/<host>/（旧代码会建）"
    );
    let (_, out, _) = run_in(&home, &["target", "list"]);
    assert_eq!(
        out.matches(&host).count(),
        1,
        "list 里 host 应只出现一次：{out}"
    );

    // ② 模拟旧 bug 残留：targets/<host>/target.toml 存在（list 会显示两行）→ `remove <host>` 删副本、builtin 仍在。
    std::fs::create_dir_all(home.join("targets").join(&host)).expect("建残留副本目录");
    std::fs::write(
        home.join("targets").join(&host).join("target.toml"),
        format!("[target]\ntriple = \"{host}\"\npointer_bits = 64\nhost = true\nsource = \"stale-copy\"\n"),
    )
    .expect("写残留 target.toml");
    let (_, out, _) = run_in(&home, &["target", "list"]);
    assert_eq!(
        out.matches(&host).count(),
        2,
        "残留副本存在时 list 会显示两行（记录旧状态）：{out}"
    );
    let (code, out, err) = run_in(&home, &["target", "remove", &host]);
    assert_eq!(
        code,
        Some(0),
        "有已装副本时 `remove <host>` 应删副本 exit 0：out={out} err={err}"
    );
    assert!(
        out.contains("已移除") && out.contains("builtin 仍在"),
        "应说明移除副本且 builtin 仍在：{out}"
    );
    assert!(
        !home.join("targets").join(&host).exists(),
        "副本目录应已删除"
    );
    let (_, out, _) = run_in(&home, &["target", "list"]);
    assert_eq!(
        out.matches(&host).count(),
        1,
        "删副本后 host 只剩 builtin：{out}"
    );
    // 没有副本时仍维持「host 不能删」。
    let (code, _, err) = run_in(&home, &["target", "remove", &host]);
    assert_eq!(code, Some(2), "无副本时 `remove <host>` 仍应 exit 2：{err}");
    assert!(
        err.contains("host") && err.contains("不能删"),
        "应说明 host 不能删：{err}"
    );

    // ③ `--file` 目标包的 triple == host → 拒绝（exit 2），不建 targets/<host>。
    let pkg = std::env::temp_dir().join(format!("lanc-targets-hostpkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(pkg.join("std")).expect("建包目录");
    std::fs::write(
        pkg.join("target.toml"),
        format!(
            "[target]\ntriple = \"{host}\"\npointer_bits = 64\nhost = true\nsource = \"hostpkg\"\n"
        ),
    )
    .expect("写包 manifest");
    std::fs::write(pkg.join("std/core.mans"), "// stub\n").expect("写 std");
    let (code, _, err) = run_in(&home, &["target", "add", "--file", &pkg.to_string_lossy()]);
    assert_eq!(code, Some(2), "host triple 目标包应 exit 2：{err}");
    assert!(
        err.contains("宿主目标") && err.contains("不用安装"),
        "应说明是宿主目标不用安装：{err}"
    );
    assert!(
        !home.join("targets").join(&host).exists(),
        "拒绝时不应建 targets/<host>/"
    );

    // ④ 普通 triple 仍可登记（回归）。
    let (code, out, err) = run_in(&home, &["target", "add", "riscv32-unknown-elf"]);
    assert_eq!(code, Some(0), "普通 add 应 exit 0：out={out} err={err}");
    let (_, out, _) = run_in(&home, &["target", "list"]);
    assert!(
        out.contains("riscv32-unknown-elf"),
        "list 应含普通 target：{out}"
    );
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 第 404 轮：**D16 额外文件检查不得把安装器生成/自带文件当「包里多出的文件」**——396 的额外文件扫描没排除
/// Inno 安装目录里的 `install-manifest.json`（D61 安装清单）、`manifest-helper.ps1`/`manifest-helper.log`
/// （inno.iss 的 D61 辅助脚本/日志）、`unins000.dat`/`unins000.exe`（Inno 卸载器）与 Linux `install.sh` 写的
/// `install-manifest.json` → 真实 Inno 验收的 `doctor` 报 D16「未列入 manifest 的额外文件」（release `9398316`
/// windows-full 的 FULL Inno acceptance 失败）。现在这些文件名忽略（仍抓真正的塞文件：`bin/evil.dll` 等）。
#[test]
fn doctor_d16_ignores_installer_generated_files() {
    const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let root = std::env::temp_dir().join(format!("lanc-portable-inno-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    std::fs::write(root.join("README.md"), b"hello").expect("写 README");
    let manifest = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    std::fs::write(root.join("manifest.json"), &manifest).expect("写 manifest");
    let doctor = || -> (Option<i32>, String, String) {
        let out = Command::new(root.join("bin/lanc.exe"))
            .arg("doctor")
            .env("MAN_HOME", root.join("home"))
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 portable doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 模拟 Inno 安装后的目录：加 install-manifest.json / manifest-helper.* / unins000.* → D16 仍 [ok] exit 0。
    for f in [
        "install-manifest.json",
        "manifest-helper.ps1",
        "manifest-helper.log",
        "unins000.dat",
        "unins000.exe",
    ] {
        std::fs::write(root.join(f), b"installer artifact").expect("写安装器文件");
    }
    let (code, text, err) = doctor();
    assert_eq!(
        code,
        Some(0),
        "安装器生成文件不应让 D16 失败（旧 396 代码会报未列入 manifest 的额外文件）：{text}{err}"
    );
    assert!(
        text.contains("[ok]") && text.contains("便携包完整"),
        "D16 应 [ok] 便携包完整：{text}"
    );
    assert!(
        !text.contains("未列入 manifest"),
        "不应把安装器文件当额外文件：{text}"
    );

    // ② 仍抓真正的塞文件：bin/evil.dll → D16 fail 点名（额外文件检测本身不放松）。
    std::fs::write(root.join("bin/evil.dll"), b"evil").expect("塞 evil.dll");
    let (code, text, _) = doctor();
    assert_eq!(code, Some(1), "塞 bin/evil.dll 仍应 exit 1：{text}");
    assert!(
        text.contains("E-DOCTOR-MANIFEST")
            && text.contains("未列入 manifest 的额外文件")
            && text.contains("bin/evil.dll"),
        "仍应抓到 bin/evil.dll：{text}"
    );
    std::fs::remove_file(root.join("bin/evil.dll")).expect("删 evil.dll");

    // ③ 嵌套目录里的同名 unins 文件（不在包根）不算 Inno 卸载器 → 仍抓（防借名塞文件）。
    std::fs::create_dir_all(root.join("lib")).expect("建 lib");
    std::fs::write(root.join("lib/unins000.exe"), b"x").expect("写嵌套 unins");
    let (code, text, _) = doctor();
    assert_eq!(code, Some(1), "嵌套 lib/unins000.exe 仍应 exit 1：{text}");
    assert!(
        text.contains("lib/unins000.exe") && text.contains("未列入 manifest 的额外文件"),
        "应点名 lib/unins000.exe：{text}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// 第 407 轮：**`target add --file` 支持单层顶层目录的 `.tar`**——`tar -czf demo.tar mypkg/` 的常见形态里条目是
/// `mypkg/target.toml`，旧代码只找根 `target.toml` → 报「目标包缺 `target.toml`」。现在：所有条目共享同一顶层目录
/// 且该层有 `target.toml` → 剥掉前缀后安装（等价于先解压再 `--file <解压目录>`）；根上有 `target.toml`（含 `./`
/// 前缀）、多顶层目录、根文件混合的包行为不变（真缺 `target.toml` 仍报缺）。
#[test]
fn target_add_file_tar_with_single_top_dir() {
    fn tar_entry(name: &str, data: &[u8]) -> Vec<u8> {
        let mut v = vec![0u8; 512];
        let nb = name.as_bytes();
        assert!(nb.len() < 100, "tar 名字应 <100 字节");
        v[..nb.len()].copy_from_slice(nb);
        let sz = format!("{:011o}\0", data.len());
        v[124..136].copy_from_slice(sz.as_bytes());
        v.extend_from_slice(data);
        while !v.len().is_multiple_of(512) {
            v.push(0);
        }
        v
    }
    fn tar_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut v = Vec::new();
        for (n, d) in entries {
            v.extend_from_slice(&tar_entry(n, d));
        }
        v.extend_from_slice(&[0u8; 1024]);
        v
    }
    const MANIFEST: &[u8] =
        b"[target]\ntriple = \"wrap-unknown-none\"\npointer_bits = 64\nhost = false\nsource = \"wrap-test\"\n";
    let home = target_home("wraptar");
    let pkg = std::env::temp_dir().join(format!("lanc-targets-wrap-pkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(&pkg).expect("建包工作目录");

    // ① 单层顶层目录 `mypkg/` → 安装成功（目标目录是 target.toml 里的 triple，不是顶层目录名）。
    let wrap = pkg.join("wrap.tar");
    std::fs::write(
        &wrap,
        tar_bytes(&[
            ("mypkg/target.toml", MANIFEST),
            ("mypkg/std/core.mans", b"// stub\n"),
        ]),
    )
    .expect("写 wrap.tar");
    let (code, out, err) = run_in(&home, &["target", "add", "--file", &wrap.to_string_lossy()]);
    assert_eq!(code, Some(0), "单层顶层目录 tar 应安装成功：{out}{err}");
    assert!(
        out.contains("wrap-unknown-none") && out.contains("2 个文件"),
        "应说明安装 triple 与文件数：{out}"
    );
    assert!(
        home.join("targets/wrap-unknown-none/target.toml").is_file(),
        "target.toml 应落到 targets/wrap-unknown-none/"
    );
    assert!(
        home.join("targets/wrap-unknown-none/std/core.mans")
            .is_file(),
        "std/core.mans 应落到 targets/wrap-unknown-none/std/"
    );
    assert!(
        !home.join("targets/mypkg").exists(),
        "不应按顶层目录名建目标目录"
    );
    let (_, listed, _) = run_in(&home, &["target", "list"]);
    assert!(
        listed.contains("wrap-unknown-none"),
        "装完应能 list 到：{listed}"
    );

    // ② 两个顶层目录（a/、b/），没有根 target.toml → 仍「缺 target.toml」exit 2（不瞎猜装哪个）。
    let two = pkg.join("two.tar");
    std::fs::write(
        &two,
        tar_bytes(&[
            ("a/target.toml", MANIFEST),
            ("b/std/core.mans", b"// stub\n"),
        ]),
    )
    .expect("写 two.tar");
    let (code, _, err) = run_in(&home, &["target", "add", "--file", &two.to_string_lossy()]);
    assert_eq!(code, Some(2), "多顶层目录 tar 应 exit 2：{err}");
    assert!(
        err.contains("目标包缺 `target.toml`"),
        "应报缺 target.toml：{err}"
    );

    // ③ 根文件 + 子目录混合（`README.md` + `mypkg/target.toml`）→ 仍「缺 target.toml」（不剥前缀）。
    let mixed = pkg.join("mixed.tar");
    std::fs::write(
        &mixed,
        tar_bytes(&[("README.md", b"hello\n"), ("mypkg/target.toml", MANIFEST)]),
    )
    .expect("写 mixed.tar");
    let (code, _, err) = run_in(
        &home,
        &["target", "add", "--file", &mixed.to_string_lossy()],
    );
    assert_eq!(code, Some(2), "根文件混合 tar 应 exit 2：{err}");
    assert!(
        err.contains("目标包缺 `target.toml`"),
        "应报缺 target.toml：{err}"
    );

    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 第 409 轮：**长路径 tar 支持（ustar prefix / GNU LongLink / PAX path）**——旧 `read_tar` 只读 header 前 100 字节
/// name：`tar.exe`/bsdtar 把长路径写进 ustar `prefix` 字段（345..500）→ 被截断/拼错（实测 130 字节路径的包 →
/// 「目标包缺 `target.toml`」/路径乱）；GNU tar 用 `././@LongLink`（type 'L'），PAX 用 type 'x' + `path=`。现在都支持。
#[test]
fn target_add_file_tar_supports_long_paths() {
    // 带 prefix / typeflag 的 ustar 头（512 字节）。
    fn hdr(name: &str, prefix: &str, typeflag: u8, size: usize) -> Vec<u8> {
        let mut h = vec![0u8; 512];
        let nb = name.as_bytes();
        assert!(nb.len() <= 100, "name 字段 ≤100");
        h[..nb.len()].copy_from_slice(nb);
        let sz = format!("{:011o}\0", size);
        h[124..136].copy_from_slice(sz.as_bytes());
        h[156] = typeflag;
        let pb = prefix.as_bytes();
        assert!(pb.len() <= 155, "prefix 字段 ≤155");
        h[345..345 + pb.len()].copy_from_slice(pb);
        h
    }
    fn body(h: Vec<u8>, data: &[u8]) -> Vec<u8> {
        let mut v = h;
        v.extend_from_slice(data);
        while !v.len().is_multiple_of(512) {
            v.push(0);
        }
        v
    }
    fn finish(mut v: Vec<u8>) -> Vec<u8> {
        v.extend_from_slice(&[0u8; 1024]);
        v
    }
    const MANIFEST: &[u8] =
        b"[target]\ntriple = \"long-unknown-none\"\npointer_bits = 64\nhost = false\nsource = \"long-test\"\n";
    let home = target_home("longtar");
    let pkg = std::env::temp_dir().join(format!("lanc-targets-long-pkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(&pkg).expect("建包工作目录");

    let a40 = "a".repeat(40);
    let b40 = "b".repeat(40);
    let c30 = "c".repeat(30);
    let prefix_ustar = format!("std/{a40}/{b40}");
    let name_ustar = format!("{c30}/u.mans");
    let pax_long = format!("std/{a40}/{b40}/{c30}/p.mans");
    let gnu_long = format!("std/{a40}/{b40}/{c30}/g.mans");
    let pax_rec = format!("{} path={pax_long}\n", 2 + "path=".len() + pax_long.len());
    let mut pax_data = pax_rec.into_bytes();
    while !pax_data.len().is_multiple_of(512) {
        pax_data.push(0);
    }

    let mut tar = Vec::new();
    tar.extend(body(hdr("target.toml", "", b'0', MANIFEST.len()), MANIFEST));
    // ① ustar prefix 字段（bsdtar/tar.exe 长路径形态）。
    tar.extend(body(hdr(&name_ustar, &prefix_ustar, b'0', 7), b"// u\n"));
    // ② GNU LongLink：`@LongLink`（type 'L'）数据 = 下一项全名；下一项 name 字段放截断名。
    tar.extend(body(
        hdr("././@LongLink", "", b'L', gnu_long.len() + 1),
        format!("{gnu_long}\0").as_bytes(),
    ));
    tar.extend(body(hdr("trunc/g.mans", "", b'0', 5), b"// g\n"));
    // ③ PAX：type 'x' 数据 `len path=...`；下一项 name 字段放截断名。
    tar.extend(body(
        hdr("PaxHeaders.X/p", "", b'x', pax_data.len()),
        &pax_data,
    ));
    tar.extend(body(hdr("trunc/p.mans", "", b'0', 5), b"// p\n"));
    let tarp = pkg.join("long.tar");
    std::fs::write(&tarp, finish(tar)).expect("写 long.tar");

    let (code, out, err) = run_in(&home, &["target", "add", "--file", &tarp.to_string_lossy()]);
    assert_eq!(code, Some(0), "长路径 tar 应安装成功：{out}{err}");
    assert!(
        out.contains("long-unknown-none") && out.contains("4 个文件"),
        "应装 4 个文件：{out}"
    );
    let base = home.join("targets/long-unknown-none");
    assert!(base.join("target.toml").is_file(), "target.toml 应在");
    for rel in [
        format!("std/{a40}/{b40}/{c30}/u.mans"),
        pax_long.clone(),
        gnu_long.clone(),
    ] {
        assert!(
            base.join(&rel).is_file(),
            "长路径 `{rel}` 应完整落盘（ustar prefix / PAX / GNU LongLink）"
        );
    }
    assert_eq!(
        std::fs::read(base.join(&pax_long)).unwrap(),
        b"// p\n",
        "PAX 路径内容应正确"
    );
    assert_eq!(
        std::fs::read(base.join(&gnu_long)).unwrap(),
        b"// g\n",
        "GNU LongLink 路径内容应正确"
    );
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 第 410 轮：**D16 接受 manifest 里的 Windows 反斜杠路径**（手写清单 `sub\data.txt`）——旧代码 `listed` 存原样
/// `sub\data.txt`，额外文件扫描把磁盘相对路径统一成 `sub/data.txt` → 读文件/sha 都对，却报「未列入 manifest 的
/// 额外文件：sub/data.txt」（误报）。现在比较前把 manifest 路径也归一成 `/`；`..`/rooted 等非法检查仍在前面。
#[cfg(windows)]
#[test]
fn doctor_d16_accepts_backslash_manifest_paths() {
    const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let root = std::env::temp_dir().join(format!("lanc-portable-bslash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    std::fs::create_dir_all(root.join("sub")).expect("建 sub");
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    std::fs::write(root.join("README.md"), b"hello").expect("写 README");
    std::fs::write(root.join("sub/data.txt"), b"hello").expect("写 sub/data.txt");
    let doctor = |manifest: &str| -> (Option<i32>, String, String) {
        std::fs::write(root.join("manifest.json"), manifest).expect("写 manifest");
        let out = Command::new(root.join("bin/lanc.exe"))
            .arg("doctor")
            .env("MAN_HOME", root.join("home"))
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 portable doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① README.md（正斜杠）+ `sub\data.txt`（反斜杠，JSON 里写成 `sub\\data.txt`）→ D16 应 [ok]「校验 2 个文件」。
    let m = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}},{{\"path\":\"sub\\\\data.txt\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    let (code, text, err) = doctor(&m);
    assert_eq!(
        code,
        Some(0),
        "反斜杠 manifest 路径应 D16 [ok]（旧代码误报额外文件）：{text}{err}"
    );
    assert!(
        text.contains("[ok]") && text.contains("便携包完整（校验 2 个文件）"),
        "应校验 2 个文件：{text}"
    );
    assert!(
        !text.contains("未列入 manifest"),
        "不应误报额外文件：{text}"
    );

    // ② 反斜杠重复条目（`sub\data.txt` 列两次）→ 仍报「manifest 条目重复」。
    let dup = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"sub\\\\data.txt\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}},{{\"path\":\"sub\\\\data.txt\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    let (code, text, _) = doctor(&dup);
    assert_eq!(code, Some(1), "反斜杠重复条目应 exit 1：{text}");
    assert!(text.contains("manifest 条目重复"), "应报重复：{text}");

    // ③ 反斜杠越界（`..\\outside.txt`）→ 仍「条目非法」（`..` 检查在前）。
    let (code, text, _) = doctor(
        "{\"schema\":1,\"files\":[{\"path\":\"..\\\\outside.txt\",\"bytes\":5,\"sha256\":\"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\"}]}",
    );
    assert_eq!(code, Some(1), "`..\\\\` 越界条目应 exit 1：{text}");
    assert!(text.contains("条目非法"), "应报条目非法：{text}");
    let _ = std::fs::remove_dir_all(&root);
}

/// 第 412 轮：**`target add` 拒绝含空白/结尾点的 triple + 写失败回滚**——Win32 会裁掉结尾空格/点：旧
/// `target add "con "` 建出 `targets/con`（保留设备名）后写 target.toml 报「系统找不到指定的路径」并**留下损坏
/// 空目录**（`target list` 随后警告 target.toml 缺失）；`target add "demo "` 同；`target add "a b"` 甚至「成功」
/// 登记带空格 triple；`target add "trail."` 建 `targets/trail` 但 list 显示 `trail.`。现在：含空白/控制字符或结尾
/// `.` → exit 2、不建目录；`con ` 经 trim 后也按保留设备名拒；写失败回滚删目录；`target remove` 仍能清理旧残留。
#[test]
fn target_add_rejects_blank_triples_and_rolls_back() {
    let home = target_home("blanktriple");
    // ① 含空白/控制/结尾点 → exit 2 + 说明 + 不建目录、不留损坏目录。
    for t in ["a b", "trail.", "demo ", "con ", "tab\tx", "line\nx"] {
        let (code, _, err) = run_in(&home, &["target", "add", t]);
        assert_eq!(code, Some(2), "`target add {t:?}` 应 exit 2：{err}");
        assert!(
            err.contains("含空白/控制字符或以 `.` 结尾"),
            "`{t:?}` 应说明含空白/结尾点：{err}"
        );
        assert!(
            !err.contains("写 target.toml 失败"),
            "不应再走到写失败：{err}"
        );
    }
    assert!(
        !home.join("targets").exists()
            || std::fs::read_dir(home.join("targets"))
                .unwrap()
                .next()
                .is_none(),
        "拒绝时不应在 targets/ 留任何目录"
    );
    let (_, listed, _) = run_in(&home, &["target", "list"]);
    assert!(
        !listed.contains("警告") && !listed.contains("损坏"),
        "不应留下损坏 target 告警：{listed}"
    );

    // ② `con ` 经 trim 也算保留设备名（若空白检查没拦，保留名检查应拦；两者都 exit 2）。
    let (code, _, err) = run_in(&home, &["target", "add", "con "]);
    assert_eq!(code, Some(2));
    assert!(
        err.contains("含空白/控制字符") || err.contains("保留设备名"),
        "应说明空白或保留名：{err}"
    );

    // ③ 正常 triple 仍可登记（带 `_`/`-`/数字）。
    let (code, out, err) = run_in(&home, &["target", "add", "x86_64-unknown-none"]);
    assert_eq!(code, Some(0), "正常 triple 应 exit 0：{out}{err}");
    let (_, listed, _) = run_in(&home, &["target", "list"]);
    assert!(
        listed.contains("x86_64-unknown-none"),
        "list 应含它：{listed}"
    );

    // ④ 旧 bug 残留的损坏目录（`targets/con/` 空目录，无 target.toml）仍能用 `target remove con` 清掉。
    std::fs::create_dir_all(home.join("targets/con")).expect("造旧残留 targets/con");
    let (code, out, err) = run_in(&home, &["target", "remove", "con"]);
    assert_eq!(
        code,
        Some(0),
        "`target remove con` 应能清理旧残留：{out}{err}"
    );
    assert!(!home.join("targets/con").exists(), "targets/con 应被删");

    // ⑤ `--file` 目标包 triple 含空白 → exit 2、不安装。
    let pkg = std::env::temp_dir().join(format!("lanc-targets-blankpkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(&pkg).expect("建包目录");
    std::fs::write(
        pkg.join("target.toml"),
        "[target]\ntriple = \"demo \"\npointer_bits = 64\nhost = false\nsource = \"blank\"\n",
    )
    .expect("写包 manifest");
    let (code, _, err) = run_in(&home, &["target", "add", "--file", &pkg.to_string_lossy()]);
    assert_eq!(code, Some(2), "空白 triple 的包应 exit 2：{err}");
    assert!(
        err.contains("含空白/控制字符或以 `.` 结尾"),
        "应说明空白 triple：{err}"
    );
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 第 413 轮：**`.tar` 同名条目拒绝**——tar 里 `target.toml` 出现两次时旧代码：parse 用**第一条**（triple1 → 装到
/// `targets/<triple1>`），安装循环两条都写（**第二条**覆盖磁盘 target.toml）→ 目录名与 manifest 的 triple 不一致
/// （list 显示 triple2；`remove triple1`/`remove triple2` 都别扭）。重复条目是可疑包（tar 追加/拼包残留）→ 拒绝。
#[test]
fn target_add_file_tar_rejects_duplicate_entries() {
    fn tar_entry(name: &str, data: &[u8]) -> Vec<u8> {
        let mut v = vec![0u8; 512];
        let nb = name.as_bytes();
        assert!(nb.len() < 100, "tar 名字应 <100 字节");
        v[..nb.len()].copy_from_slice(nb);
        let sz = format!("{:011o}\0", data.len());
        v[124..136].copy_from_slice(sz.as_bytes());
        v.extend_from_slice(data);
        while !v.len().is_multiple_of(512) {
            v.push(0);
        }
        v
    }
    fn tar_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut v = Vec::new();
        for (n, d) in entries {
            v.extend_from_slice(&tar_entry(n, d));
        }
        v.extend_from_slice(&[0u8; 1024]);
        v
    }
    let home = target_home("duptar");
    let pkg = std::env::temp_dir().join(format!("lanc-targets-dup-pkg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pkg);
    std::fs::create_dir_all(&pkg).expect("建包工作目录");
    let ma = b"[target]\ntriple = \"dupa-unknown-none\"\npointer_bits = 64\nhost = false\nsource = \"dup-a\"\n";
    let mb = b"[target]\ntriple = \"dupb-unknown-none\"\npointer_bits = 64\nhost = false\nsource = \"dup-b\"\n";

    // ① 两个 target.toml（triple 不同）→ exit 1 + 「同名条目 `target.toml` 重复」；不建任何 target 目录、list 无它。
    let dup = pkg.join("dup.tar");
    std::fs::write(
        &dup,
        tar_bytes(&[
            ("target.toml", ma),
            ("std/core.mans", b"// stub\n"),
            ("target.toml", mb),
        ]),
    )
    .expect("写 dup.tar");
    let (code, _, err) = run_in(&home, &["target", "add", "--file", &dup.to_string_lossy()]);
    assert_eq!(code, Some(1), "重复 target.toml 的 tar 应 exit 1：{err}");
    assert!(
        err.contains("同名条目 `target.toml` 重复") && err.contains("解析 tar 失败"),
        "应报同名条目重复：{err}"
    );
    let targets_dir = home.join("targets");
    assert!(
        !targets_dir.exists() || std::fs::read_dir(&targets_dir).unwrap().next().is_none(),
        "拒绝时不应建 targets/<triple>"
    );
    let (_, listed, _) = run_in(&home, &["target", "list"]);
    assert!(
        !listed.contains("dupa-unknown-none") && !listed.contains("dupb-unknown-none"),
        "list 不应出现：{listed}"
    );

    // ② 普通文件（std/core.mans）重复 → 同样拒绝。
    let dup2 = pkg.join("dup2.tar");
    std::fs::write(
        &dup2,
        tar_bytes(&[
            ("target.toml", ma),
            ("std/core.mans", b"// one\n"),
            ("std/core.mans", b"// two\n"),
        ]),
    )
    .expect("写 dup2.tar");
    let (code, _, err) = run_in(&home, &["target", "add", "--file", &dup2.to_string_lossy()]);
    assert_eq!(code, Some(1), "重复 std/core.mans 的 tar 应 exit 1：{err}");
    assert!(
        err.contains("同名条目 `std/core.mans` 重复"),
        "应点名重复条目 std/core.mans：{err}"
    );
    assert!(
        !targets_dir.exists() || std::fs::read_dir(&targets_dir).unwrap().next().is_none(),
        "拒绝时不应建 targets/<triple>"
    );

    // ③ 正常单份 tar 仍安装成功（回归）。
    let good = pkg.join("good.tar");
    std::fs::write(
        &good,
        tar_bytes(&[("target.toml", ma), ("std/core.mans", b"// one\n")]),
    )
    .expect("写 good.tar");
    let (code, out, err) = run_in(&home, &["target", "add", "--file", &good.to_string_lossy()]);
    assert_eq!(code, Some(0), "正常 tar 应 exit 0：{out}{err}");
    assert!(
        home.join("targets/dupa-unknown-none/target.toml").is_file(),
        "应装 a"
    );
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&pkg);
}

/// 第 418 轮：**D16 接受 Windows 大小写不同的 manifest 路径**——Windows 文件系统大小写不敏感：手写清单写成
/// `README.MD`/`Bin\LANC.EXE`/`Sub\Data.TXT` 时 `root.join(rel)` 照常读到（sha 也对），但旧 `listed` 存原样
/// 大小写、额外文件扫描用磁盘实际大小写（`README.md`/`sub/data.txt`）→ 同一文件两边 key 不同：既校验通过，
/// 又报「未列入 manifest 的额外文件」（误报；与 410 反斜杠同类）。现在 Windows 上比较前统一 ASCII 小写
/// （仅 `cfg(windows)`；Linux 大小写敏感保持原样）；大小写变体的重复条目 → 「manifest 条目重复」。
#[cfg(windows)]
#[test]
fn doctor_d16_accepts_case_variant_manifest_paths() {
    const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let root = std::env::temp_dir().join(format!("lanc-portable-case-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("bin")).expect("建 bin");
    std::fs::create_dir_all(root.join("sub")).expect("建 sub");
    std::fs::copy(lanc(), root.join("bin/lanc.exe")).expect("拷 lanc");
    std::fs::write(root.join("README.md"), b"hello").expect("写 README");
    std::fs::write(root.join("sub/data.txt"), b"hello").expect("写 sub/data.txt");
    let doctor = |manifest: &str| -> (Option<i32>, String, String) {
        std::fs::write(root.join("manifest.json"), manifest).expect("写 manifest");
        let out = Command::new(root.join("bin/lanc.exe"))
            .arg("doctor")
            .env("MAN_HOME", root.join("home"))
            .stdin(std::process::Stdio::null())
            .output()
            .expect("跑 portable doctor");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };

    // ① 大小写不同（`README.MD` / `Sub\Data.TXT`）→ D16 应 [ok]「校验 2 个文件」、不报额外文件。
    let m = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"README.MD\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}},{{\"path\":\"Sub\\\\Data.TXT\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    let (code, text, err) = doctor(&m);
    assert_eq!(
        code,
        Some(0),
        "大小写变体 manifest 路径应 D16 [ok]（旧代码误报额外文件）：{text}{err}"
    );
    assert!(
        text.contains("[ok]") && text.contains("便携包完整（校验 2 个文件）"),
        "应校验 2 个文件：{text}"
    );
    assert!(
        !text.contains("未列入 manifest"),
        "不应误报额外文件：{text}"
    );

    // ② 大小写变体重复条目（`README.md` + `README.MD`，Windows 上同一文件）→ 仍「manifest 条目重复」。
    let dup = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}},{{\"path\":\"README.MD\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    let (code, text, _) = doctor(&dup);
    assert_eq!(code, Some(1), "大小写变体重复条目应 exit 1：{text}");
    assert!(text.contains("manifest 条目重复"), "应报重复：{text}");

    // ③ 真正多出的文件（未列、也不是大小写变体）仍被抓住（回归 396）。
    std::fs::write(root.join("evil.dll"), b"x").expect("写 evil.dll");
    let m2 = format!(
        "{{\"schema\":1,\"files\":[{{\"path\":\"README.md\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}},{{\"path\":\"sub/data.txt\",\"bytes\":5,\"sha256\":\"{HELLO_SHA}\"}}]}}"
    );
    let (code, text, _) = doctor(&m2);
    assert_eq!(code, Some(1), "多出 evil.dll 应 exit 1：{text}");
    assert!(
        text.contains("evil.dll（未列入 manifest 的额外文件）"),
        "应点名 evil.dll：{text}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// 第 425 轮：**跨命令统一清扫 `%TEMP%` 残留**——任一 `lanc` 子命令启动时清所有已知模式的死进程残留
///（此前各命令只清自己的模式：dap/lsp/test/boot-image/doctor/编译各自清 → 某个命令很久不再运行时，
/// 它当年崩溃/强杀留下的目录会一直留着）。旧代码跑 `lanc --check` 只清 `lanc-<pid>`（>15min），
/// `man_lsp-*`/`lanc-boot-image-*`/`man-test-*`/`lanc-doctor-smoke-*`/`lanc-dap-*`/`man-dap-*`/`lanc-dap-*.log`
/// 都留；新代码全部清掉。只删死 PID：活 PID 目录与新鲜 `lanc-<pid>`（<15min）保留。
#[test]
fn cross_command_sweep_clears_stale_temp_dirs_of_all_patterns() {
    let tmp = std::env::temp_dir();
    let dead: u32 = 4_294_967_000;
    let live = std::process::id();
    let dirs = [
        format!("man_lsp-{dead}"),
        format!("lanc-boot-image-{dead}"),
        format!("man-test-{dead}"),
        format!("lanc-doctor-smoke-{dead}"),
        format!("lanc-dap-{dead}"),
        format!("man-dap-x-{dead}"),
        format!("lanc-{dead}"),    // 新鲜：<15min → 必须保留
        format!("man_lsp-{live}"), // 活 PID → 必须保留
    ];
    let logs = [
        format!("lanc-dap-{dead}.stdout.log"),
        format!("lanc-dap-{dead}.stderr.log"),
    ];
    // 预清（上次失败运行的残留），再建。
    for d in &dirs {
        let _ = std::fs::remove_dir_all(tmp.join(d));
    }
    for f in &logs {
        let _ = std::fs::remove_file(tmp.join(f));
    }
    for d in &dirs {
        std::fs::create_dir_all(tmp.join(d)).expect("建临时目录");
    }
    for f in &logs {
        std::fs::write(tmp.join(f), b"x").expect("写日志");
    }
    let src = tmp.join(format!("sweep-425-{live}.man"));
    std::fs::write(&src, "fn main() i64 {\n    return 0\n}\n").expect("写源");
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc --check");
    let _ = std::fs::remove_file(&src);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "--check 应 exit 0：{stderr}");
    for d in &dirs[..6] {
        assert!(
            !tmp.join(d).exists(),
            "死 PID 的 `{d}` 应被跨命令清扫删掉（旧代码只在对应命令启动时才清）"
        );
    }
    for f in &logs {
        assert!(!tmp.join(f).exists(), "死 PID 的 `{f}` 日志应被清掉");
    }
    assert!(
        tmp.join(&dirs[6]).exists(),
        "新鲜 `lanc-<dead>`（<15min）不应被清（15 分钟保护）"
    );
    assert!(
        tmp.join(&dirs[7]).exists(),
        "活 PID 的 `man_lsp-<live>` 不应被清（只删死 PID）"
    );
    // 清自己建的。
    for d in &dirs {
        let _ = std::fs::remove_dir_all(tmp.join(d));
    }
    for f in &logs {
        let _ = std::fs::remove_file(tmp.join(f));
    }
}

/// B3-R11（GAP-25）：`verify_after_dce` 的**按需事实/按需 CS 效果**跳过条件不能漏报——
/// ① 只有 `&CriticalSection` 参数（无 owned 令牌）的 helper 里分配；持有令牌的调用方调 helper →
///    仍在**调用点**报 `E-CS-EFFECT`（`need_cs` 由「含 `CriticalSection` 类型的局部/参数」判定，含引用）；
/// ② 纯非 CS 函数里 `format`/`vec_push` → 不报 CS 效果（`need_cs=false` 路径，事实整段不算）。
#[test]
fn cs_effect_detection_survives_need_based_skip() {
    let helper = source(
        "cs_need_helper.man",
        "fn helper(cs: &CriticalSection) {\n    let s = format(\"n=@{1}\")\n}\nfn f() {\n    let cs = critical_section_enter()\n    helper(&cs)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &helper);
    assert!(
        !ok,
        "持有令牌调会分配的 helper 必须报 E-CS-EFFECT：{stderr}"
    );
    assert!(stderr.contains("E-CS-EFFECT"), "诊断码不对：{stderr}");
    assert!(stderr.contains("helper"), "应指出调到 helper：{stderr}");
    let plain = source(
        "cs_need_plain.man",
        "fn g() {\n    let s = format(\"v=@{1}\")\n    let mut v: Vec<u64> = vec_new()\n    vec_push(v, 1u64)\n}\n",
    );
    let (ok, stderr) = compile(&["--check"], &plain);
    assert!(ok, "非 CS 函数分配/vec_push 不应报 CS 效果：{stderr}");
}
