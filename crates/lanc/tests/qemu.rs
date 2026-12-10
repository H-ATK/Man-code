//! 垂直切片的最终验收：**QEMU 启动并输出 `M`**。
//!
//! 规划 §0.3 的「第一刀」：
//! ```text
//! #[entry] fn _start() { uart_put('M'); loop {} }
//! ```
//!
//! 没有 QEMU 时跳过并打印说明——不假装验证过。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

/// 找 QEMU：PATH → 常见安装目录。
fn qemu() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join("qemu-system-x86_64.exe"));
            candidates.push(dir.join("qemu-system-x86_64"));
        }
    }
    candidates.push(PathBuf::from(
        r"C:\Program Files\qemu\qemu-system-x86_64.exe",
    ));
    candidates.push(PathBuf::from(
        r"C:\Program Files (x86)\qemu\qemu-system-x86_64.exe",
    ));

    candidates.into_iter().find(|p| p.is_file())
}

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("lanc-qemu");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    dir
}

/// 源码 → 32 位裸机 ELF。
///
/// **必须是 32 位**：QEMU 的 multiboot 加载器只接受 32 位 ELF，
/// 64 位会报 `Cannot load x86-64 image, give a 32bit one`。
fn build_kernel(name: &str, src_text: &str) -> PathBuf {
    build_kernel_with(name, src_text, "-O0")
}

fn build_kernel_with(name: &str, src_text: &str, opt: &str) -> PathBuf {
    let dir = temp_dir();
    let src = dir.join(name);
    std::fs::write(&src, src_text).expect("写源码");
    let elf = src.with_extension("elf");

    let out = Command::new(lanc())
        .arg("--freestanding")
        .arg("--target")
        .arg("i386-unknown-none")
        .arg(opt)
        .arg("-o")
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

/// 启动 QEMU 若干秒，返回串口收到的字节。
/// QEMU 测试必须串行：并行启动会互相抢资源，偶发超时。
static QEMU_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn boot(qemu: &Path, elf: &Path, seconds: u64) -> Vec<u8> {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = temp_dir();
    let serial = dir.join(format!(
        "serial-{}.txt",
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

    std::thread::sleep(Duration::from_secs(seconds));
    let _ = child.kill();
    let _ = child.wait();

    std::fs::read(&serial).unwrap_or_default()
}

const SLICE: &str = r#"
// Multiboot 头：QEMU 的 -kernel 靠它认这个 ELF。
// 魔数 0x1BADB002 / flags 0 / checksum = -(magic+flags)。
#[naked]
fn _multiboot_header() {
    asm!(".long 0x1BADB002")
    asm!(".long 0")
    asm!(".long -0x1BADB002")
}

#[entry]
fn _start() {
    // 端口 0x3F8 超出 imm8，先放进 %dx
    asm!("movw $$0x3F8, %dx")
    asm!("movb $$0x4D, %al")
    asm!("outb %al, %dx")
    loop { }
}
"#;

#[test]
fn qemu_boots_the_slice_and_prints_m() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_kernel("slice.man", SLICE);
    assert!(elf.is_file(), "没有产物");

    let serial = boot(&qemu, &elf, 4);
    assert_eq!(
        serial,
        b"M",
        "串口应该收到一个 `M`，实际收到 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

#[test]
fn a_kernel_that_writes_nothing_prints_nothing() {
    // 反例：确认「输出 M」不是 QEMU 自己吐的
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let src = r#"
#[naked]
fn _multiboot_header() {
    asm!(".long 0x1BADB002")
    asm!(".long 0")
    asm!(".long -0x1BADB002")
}

#[entry]
fn _start() {
    loop { }
}
"#;
    let elf = build_kernel("silent.man", src);
    let serial = boot(&qemu, &elf, 3);
    assert!(
        serial.is_empty(),
        "什么都不写就该收不到字节，实际收到 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

/// `-O0` 与 `-O2` 行为必须一致（规划 §0.3 验收项）。
#[test]
fn optimization_levels_behave_the_same() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let o0 = build_kernel_with("opt0.man", SLICE, "-O0");
    let o2 = build_kernel_with("opt2.man", SLICE, "-O2");

    let s0 = boot(&qemu, &o0, 4);
    let s2 = boot(&qemu, &o2, 4);

    assert_eq!(s0, b"M", "-O0 应该输出 M");
    assert_eq!(s2, b"M", "-O2 应该输出 M");
    assert_eq!(s0, s2, "两个优化级别行为必须一致");
}
