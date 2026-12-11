//! L5b-3 验收：x86_64 的 IDT / `lidt` / `sidt` / #DE 捕获（QEMU 实跑）。
//!
//! 这个内核**自己**搭 IDT、装门、`lidt`、`sidt` 回读校验，然后用 `div` 触发 #DE，
//! 由 `#[interrupt(0)]` 生成的裸桩接住并打印。串口期望 `BLSD`：
//!
//! ```text
//! BL  加载器：32 位保护模式 → 长模式
//! S   sidt 回读：base == IDT 地址 且 limit == 4095
//! D   #DE handler 跑到了（打印后 halt，不 iretq 回 1/0）
//! ```
//!
//! **为什么这是硬验收**：没有 IDT 时 `div` 一执行就是三重故障，
//! 串口只会停在 `BLS`（或更早），QEMU 直接退出——不会"看起来成功"。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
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

/// 这个内核**故意**写得很"原始"：直接用字节写门描述符。
///
/// v1 还没有 struct 字面量初始化的 static、也没有函数指针，
/// 所以取 ISR 桩地址只能走 `asm!` 的符号引用（`<fn>_isr` 是 codegen 的稳定名字）。
/// 名字写错的话会在**汇编期**报 undefined symbol，不是静默错值。
const KERNEL: &str = r#"
// ---- IDT：256 个门 × 16 字节 = 4096 ----
#[repr(align(16))]
static mut IDT: [u8; 4096] = [0u8; 4096]

// IDTR：10 字节（u16 limit + u64 base）；多留几个字节无所谓
#[repr(align(16))]
static mut IDTR: [u8; 16] = [0u8; 16]

// sidt 回读的目标
#[repr(align(16))]
static mut IDTR2: [u8; 16] = [0u8; 16]

fn putc(ch: u8) {
    let port: u16 = 0x3F8
    asm!("outb $0, $1", in(reg) ch, in("dx") port)
}

// 门描述符字段：offset_low(2) selector(2) ist(1) flags(1) offset_mid(2) offset_high(4) reserved(4)
fn gate_u16(vector: usize, off: usize, v: u16) {
    unsafe {
        *((IDT as usize + vector * 16 + off) as *mut u16) = v
    }
}

fn gate_u32(vector: usize, off: usize, v: u32) {
    unsafe {
        *((IDT as usize + vector * 16 + off) as *mut u32) = v
    }
}

fn gate_u8(vector: usize, off: usize, v: u8) {
    unsafe {
        *((IDT as usize + vector * 16 + off) as *mut u8) = v
    }
}

// 装一个 64 位中断门：selector 0x18 是加载器 GDT 里的 64 位代码段
fn set_gate(vector: usize, handler: usize) {
    gate_u16(vector, 0, (handler & 0xFFFF) as u16)
    gate_u16(vector, 2, 0x18)
    gate_u8(vector, 4, 0)
    gate_u8(vector, 5, 0x8E)
    gate_u16(vector, 6, ((handler >> 16) & 0xFFFF) as u16)
    gate_u32(vector, 8, (handler >> 32) as u32)
    gate_u32(vector, 12, 0)
}

fn isr0_addr() usize {
    let mut p: usize = 0
    asm!("leaq divide_error_isr(%rip), $0", out(reg) p)
    return p
}

fn isr8_addr() usize {
    let mut p: usize = 0
    asm!("leaq double_fault_isr(%rip), $0", out(reg) p)
    return p
}

fn idtr_byte(off: usize, v: u8) {
    unsafe {
        *((IDTR as usize + off) as *mut u8) = v
    }
}

fn idtr2_byte(off: usize) u8 {
    unsafe {
        return *((IDTR2 as usize + off) as *const u8)
    }
}

fn lidt() {
    unsafe {
        asm!("lidt ($0)", in(reg) IDTR as usize)
    }
}

fn sidt() {
    unsafe {
        asm!("sidt ($0)", in(reg) IDTR2 as usize)
    }
}

// sidt 回读的 base 是否等于 IDT 的地址（按字节比，避免在 offset 2 做未对齐的 u64 读）
fn base_matches(expected: usize) bool {
    let mut i: usize = 0
    while i < 8 {
        let want: u8 = ((expected >> (i * 8)) & 0xFF) as u8
        if idtr2_byte(i + 2) != want {
            return false
        }
        i = i + 1
    }
    return true
}

#[interrupt(0)]
fn divide_error() {
    putc(0x44)   // 'D'
    loop { }
}

#[interrupt(8)]
fn double_fault() {
    putc(0x46)   // 'F'
    loop { }
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut idt_addr: usize = 0
    unsafe {
        idt_addr = IDT as usize
    }

    set_gate(0, isr0_addr())
    set_gate(8, isr8_addr())

    // IDTR：limit = 4095，base = IDT
    idtr_byte(0, 0xFF)
    idtr_byte(1, 0x0F)
    let mut i: usize = 0
    while i < 8 {
        idtr_byte(i + 2, ((idt_addr >> (i * 8)) & 0xFF) as u8)
        i = i + 1
    }

    lidt()
    sidt()

    // 回读校验：base 和 limit 都要对
    if idtr2_byte(0) == 0xFF {
        if idtr2_byte(1) == 0x0F {
            if base_matches(idt_addr) {
                putc(0x53)   // 'S'
            }
        }
    }

    // 触发 #DE：divl 的除数是 0
    asm!("xorl %eax, %eax")
    asm!("divl %eax")
    loop { }
}
"#;

fn build_image(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("lanc-interrupts");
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

/// QEMU 测试必须串行：并行启动会互相抢资源，偶发超时。
static QEMU_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn boot(qemu: &Path, elf: &Path, seconds: u64) -> Vec<u8> {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join("lanc-interrupts");
    let serial = dir.join("serial-idt.txt");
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

/// **L5b-3 的验收**：装上 IDT 之后，`div` 触发的 #DE 被自己的门接住。
#[test]
fn divide_error_is_caught_by_the_installed_idt() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("idt.man", KERNEL);
    assert!(elf.is_file(), "没有产物");

    let serial = boot(&qemu, &elf, 4);
    assert_eq!(
        serial,
        b"BLSD",
        "期望 `BLSD`（S = sidt 校验通过，D = #DE handler 跑到）；\
         只有 `BL`/`BLS` 说明 #DE 没被接住（三重故障）。实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}
