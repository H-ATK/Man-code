//! 垂直切片的最终验收：**QEMU 启动并执行 Man 内核**（M5 起跑在 x86_64 上）。
//!
//! 规划 §0.3 的「第一刀」：
//! ```text
//! #[entry] fn _start() { uart_put('M'); loop {} }
//! ```
//!
//! M5 之前这些测试用 `--target i386-unknown-none` 直接跑 32 位镜像——
//! 等于**用 i386 冒充 x86_64**：真正要交付的是 64 位代码，却只测了 32 位。
//!
//! 现在统一走 `--freestanding`：x86_64 上它产「32 位加载器 + 内嵌 64 位内核」
//! 的可启动镜像（M4/M5）。所以串口先出加载器的 `BL`，再出内核自己写的东西：
//!
//! ```text
//! BL  加载器：32 位保护模式 → 长模式
//! M   内核：#\[entry\] 里的 asm! 写出来的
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

/// 源码 → **可启动镜像**（ELF32 + 32 位加载器 + 内嵌 64 位内核）。
///
/// 就是用户会写的那条命令：`lanc --freestanding -o x.elf x.man`。
/// 不再传 `--target i386-unknown-none`：默认目标已经是 x86_64。
fn build_image_with(name: &str, src_text: &str, opt: &str) -> PathBuf {
    let dir = temp_dir();
    let src = dir.join(name);
    std::fs::write(&src, src_text).expect("写源码");
    let elf = src.with_extension("elf");

    let out = Command::new(lanc())
        .arg("--freestanding")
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

fn build_image(name: &str, src_text: &str) -> PathBuf {
    build_image_with(name, src_text, "-O0")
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

/// 切片源码：**不再自带 multiboot 头**。
///
/// 头是 32 位加载器的事（`boot/loader.s`）。内核里再放一个会让镜像里出现
/// 第二个 `0x1BADB002`——这正是 M5 之前"内核自己就是 multiboot 镜像"的残留。
const SLICE: &str = r#"
#[entry]
fn _start() {
    // 端口 0x3F8 超出 imm8，先放进 %dx
    unsafe { asm!("movw $$0x3F8, %dx") }
    unsafe { asm!("movb $$0x4D, %al") }
    unsafe { asm!("outb %al, %dx") }
    loop { }
}
"#;

#[test]
fn qemu_boots_the_slice_and_prints_m() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("slice.man", SLICE);
    assert!(elf.is_file(), "没有产物");

    // `BL` 来自加载器，`M` 来自内核。
    let serial = boot(&qemu, &elf, 4);
    assert_eq!(
        serial,
        b"BLM",
        "期望 `BLM`（加载器 BL + 内核 M），实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

#[test]
fn a_kernel_that_writes_nothing_prints_only_the_boot_prefix() {
    // 反例：确认「输出 M」不是 QEMU 自己吐的。
    // 内核什么都不写时，串口只该有加载器的 `BL`。
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let src = r#"
#[entry]
fn _start() {
    loop { }
}
"#;
    let elf = build_image("silent.man", src);
    let serial = boot(&qemu, &elf, 3);
    assert_eq!(
        serial,
        b"BL",
        "内核不写就该只有加载器的 `BL`，实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

/// `-O0` 与 `-O2` 行为必须一致（规划 §0.3 验收项），且都要跑在 x86_64 上。
#[test]
fn optimization_levels_behave_the_same() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let o0 = build_image_with("opt0.man", SLICE, "-O0");
    let o2 = build_image_with("opt2.man", SLICE, "-O2");

    let s0 = boot(&qemu, &o0, 4);
    let s2 = boot(&qemu, &o2, 4);

    assert_eq!(s0, b"BLM", "-O0 应该输出 BLM");
    assert_eq!(s2, b"BLM", "-O2 应该输出 BLM");
    assert_eq!(s0, s2, "两个优化级别行为必须一致");
}
