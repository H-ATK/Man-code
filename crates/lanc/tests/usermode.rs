//! L5c-1 验收：**进 ring 3**（自建 GDT + TSS + 页表 U 位），系统调用进得来，
//! 特权指令被挡住（QEMU 实跑）。
//!
//! 串口期望：
//!
//! ```text
//! BL   加载器（32 位 → 长模式）
//! G    自建 GDT 生效（`sgdt` 回读 limit == 71）
//! U3   `int 0x80` 从 ring3 进来，帧里 CS == 0x2B（RPL=3）；后面跟 CS/SS/RIP
//! P    ring3 里执行 `outb`（IOPL=0）被 #GP(13) 拦下，handler 打印后 halt
//! ```
//!
//! **为什么这是硬验收**：光看"程序没崩"证明不了特权级——
//! `int 0x80` 的帧里 CS 是 0x2B 且 QEMU 日志 `cpl=3`，才是真在 ring3；
//! 而 `outb` 在 ring3 触发 #GP，说明特权检查真的在生效（不是假装进了用户态）。
//!
//! 内核源码在 `tests/fixtures/ring3.man`（它是**真的 Man 代码**，不是字符串拼的）。

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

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

/// 内核源码（真·Man 文件）。
const KERNEL: &str = include_str!("fixtures/ring3.man");

fn build_image(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("lanc-usermode");
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let src = dir.join(name);
    std::fs::write(&src, text).expect("写源码");
    let elf = src.with_extension("elf");
    let out = Command::new(lanc())
        .arg("--freestanding")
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

/// QEMU 测试必须串行：并行启动会互相抢资源。
static QEMU_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 返回（串口字节, 进程是否还活着）。`-no-reboot` 下三重故障会让 QEMU 自己退出。
fn boot(qemu: &Path, elf: &Path, seconds: u64) -> (Vec<u8>, bool) {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join("lanc-usermode");
    let serial = dir.join("serial-ring3.txt");
    let _ = std::fs::remove_file(&serial);

    let mut child: Child = Command::new(qemu)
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

    let alive = matches!(child.try_wait(), Ok(None));
    let _ = child.kill();
    let _ = child.wait();
    (std::fs::read(&serial).unwrap_or_default(), alive)
}

fn hex_after(s: &str, label: &str, digits: usize) -> Option<u64> {
    let at = s.find(label)? + label.len();
    let slice = s.get(at..at + digits)?;
    u64::from_str_radix(slice, 16).ok()
}

/// **L5c-1 的验收**：ring3 真的跑起来了，系统调用进得来，特权指令被拦。
#[test]
fn ring3_runs_our_code_and_blocks_privileged_instruction() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("ring3.man", KERNEL);
    let (serial, alive) = boot(&qemu, &elf, 4);
    let out = String::from_utf8_lossy(&serial).to_string();

    // 1) 加载器 + 自建 GDT 生效
    assert!(
        out.starts_with("BLG"),
        "期望 `BLG` 开头（G = sgdt 回读 limit==71），实际 {out:?}"
    );

    // 2) 系统调用是从 ring3 进来的：帧里 CS == 0x2B（RPL=3）
    assert!(out.contains("U3"), "系统调用应报告 CS==0x2B，实际 {out:?}");
    let cs = hex_after(&out, "S=  ", 16).expect("解析 CS");
    assert_eq!(cs, 0x2B, "帧里的 CS 必须是用户代码段 0x28|3 = 0x2b");
    let ss = hex_after(&out, "SS= ", 16).expect("解析 SS");
    assert_eq!(ss, 0x33, "帧里的 SS 必须是用户数据段 0x30|3 = 0x33");

    // 3) 回到 ring3 后执行 `outb`：IOPL=0，必须 #GP
    assert!(
        out.trim_end().ends_with('P'),
        "ring3 的 `outb` 应该触发 #GP 并打印 P，实际 {out:?}"
    );

    // 4) 没三重故障：handler 里 `loop {}`，QEMU 应该还活着
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {out:?}");
}

/// 回归：`asm!(..., out(reg) p)` 出现在**块尾**（如 `if` 分支最后一个语句）时，
/// 必须按语句降级。曾经被降成右值、输出静默丢掉 → llvm-as 报
/// "invalid operand in inline asm"（模板里的 `$0` 悬空）。
#[test]
fn asm_with_output_in_a_block_tail_keeps_its_output_operand() {
    let dir = std::env::temp_dir().join("lanc-usermode");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("asm_tail.man");
    std::fs::write(
        &src,
        r#"
#[panic_handler]
fn on_panic() ! { loop { } }

fn addr(which: usize) usize {
    let mut p: usize = 0
    if which == 0 {
        asm!("leaq l.on_panic(%rip), $0", out(reg) p)
    }
    return p
}

fn f() {
    let a = addr(0)
    let port: u16 = 0x3F8
    asm!("outb $0, $1", in(reg) a, in("dx") port)
}
"#,
    )
    .unwrap();
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let ir = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "块尾带输出的 asm 必须能过 llvm-as：{err}\n{ir}"
    );
    assert!(
        ir.contains("=r") || ir.contains("=\"="),
        "输出操作数必须出现在约束里：\n{ir}"
    );
}
