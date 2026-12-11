//! L5b-3/L5b-4 验收：x86_64 的 IDT / `lidt` / `sidt` / #DE 捕获 + 诊断打印（QEMU 实跑）。
//!
//! 这个内核**自己**搭 IDT、装门、`lidt`、`sidt` 回读校验，然后用 `div` 触发 #DE，
//! 由 `#[interrupt(0)]` 生成的裸桩接住；handler 打印**真正的异常帧**
//! （RIP / CS / RFLAGS）后 halt。串口期望：
//!
//! ```text
//! BL                                        加载器：32 位保护模式 → 长模式
//! S                                         sidt 回读：base == IDT 且 limit == 4095
//! EXC 0 RIP=0000000000200abc CS= 0018 RFL=...   #DE 被捕获并打印
//! ```
//!
//! **为什么这是硬验收**：没有 IDT 时 `div` 一执行就是三重故障，
//! 串口只会停在 `BLS`，QEMU 直接退出——不会"看起来成功"。
//! 所以测试除了比串口内容，还断言 **QEMU 在 4 秒后仍然活着**（没复位/没 tripl fault）。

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

/// 这个内核**故意**写得很"原始"：直接用字节写门描述符、手写十六进制输出。
///
/// v1 还没有 struct 字面量初始化的 static、没有格式化（`print`/`format` 等 L8）、
/// 也没有函数指针，所以取 ISR 桩地址只能走 `asm!` 的符号引用
/// （`<fn>_isr` 是 codegen 的稳定名字；写错会在**汇编期**报 undefined symbol）。
const KERNEL: &str = r#"
// ---- 异常帧：CPU 在 #DE 上压 RIP/CS/RFLAGS（#DE 没有错误码）----
struct ExcFrame {
    rip: u64,
    cs: u64,
    rflags: u64,
}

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
    unsafe { asm!("outb $0, $1", in(reg) ch, in("dx") port) }
}

// 四个字符的标签（"EXC "、"RIP=" …）——没有 String，只能一个一个写
fn put4(a: u8, b: u8, c: u8, d: u8) {
    putc(a)
    putc(b)
    putc(c)
    putc(d)
}

fn put_hex_digit(d: u8) {
    if d < 10 {
        putc(0x30 + d)
    } else {
        putc(0x37 + d)
    }
}

fn put_hex64(v: u64) {
    let mut i: u64 = 16
    while i > 0 {
        i = i - 1
        put_hex_digit(((v >> (i * 4)) & 0xF) as u8)
    }
}

fn put_hex16(v: u64) {
    let mut i: u64 = 4
    while i > 0 {
        i = i - 1
        put_hex_digit(((v >> (i * 4)) & 0xF) as u8)
    }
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
    unsafe { asm!("leaq divide_error_isr(%rip), $0", out(reg) p) }
    return p
}

fn isr8_addr() usize {
    let mut p: usize = 0
    unsafe { asm!("leaq double_fault_isr(%rip), $0", out(reg) p) }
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
        unsafe { asm!("lidt ($0)", in(reg) IDTR as usize) }
    }
}

fn sidt() {
    unsafe {
        unsafe { asm!("sidt ($0)", in(reg) IDTR2 as usize) }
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

// #DE：打印向量 + RIP/CS/RFLAGS，然后 halt（不 iretq 回 1/0，否则会无限重触发）
#[interrupt(0)]
fn divide_error(frame: *const ExcFrame) {
    let mut rip: u64 = 0
    let mut cs: u64 = 0
    let mut rflags: u64 = 0
    unsafe {
        rip = (*frame).rip
        cs = (*frame).cs
        rflags = (*frame).rflags
    }

    put4(0x45, 0x58, 0x43, 0x20)   // "EXC "
    putc(0x30)                     // '0'
    putc(0x20)                     // ' '
    put4(0x52, 0x49, 0x50, 0x3D)   // "RIP="
    put_hex64(rip)
    putc(0x20)                     // ' '
    put4(0x43, 0x53, 0x3D, 0x20)   // "CS= "
    put_hex16(cs)
    putc(0x20)                     // ' '
    put4(0x52, 0x46, 0x4C, 0x3D)   // "RFL="
    put_hex64(rflags)
    putc(0x0A)                     // '\n'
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
    unsafe { asm!("xorl %eax, %eax") }
    unsafe { asm!("divl %eax") }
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

/// 启动 QEMU，等若干秒，返回（串口字节, 进程是否还活着）。
///
/// 「还活着」是重要信号：`-no-reboot` 下三重故障会让 QEMU **自己退出**。
/// 所以 alive == true 就说明没有复位/没有三重故障。
fn boot(qemu: &Path, elf: &Path, seconds: u64) -> (Vec<u8>, bool) {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join("lanc-interrupts");
    let serial = dir.join("serial-idt.txt");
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

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// 从 `... RIP=<16 hex> ...` 里取出 RIP。
fn hex_after(s: &str, label: &str, digits: usize) -> Option<u64> {
    let at = s.find(label)? + label.len();
    let slice = s.get(at..at + digits)?;
    u64::from_str_radix(slice, 16).ok()
}

/// **L5b-3 + L5b-4 的验收**：装上 IDT 后，`div` 触发的 #DE 被自己的门接住，
/// handler 打印出**真正的异常帧**（向量 0 / RIP / CS / RFLAGS），然后 halt。
#[test]
fn divide_error_is_caught_and_prints_the_frame() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("idt.man", KERNEL);
    assert!(elf.is_file(), "没有产物");

    let (serial, alive) = boot(&qemu, &elf, 4);
    let out = text(&serial);

    // 1) 加载器 BL + sidt 校验 S
    assert!(
        out.starts_with("BLS"),
        "期望 `BLS` 开头（BL 加载器、S sidt 校验通过），实际 {:?}",
        out
    );

    // 2) #DE 被捕获，且打印了帧
    assert!(
        out.contains("EXC 0 RIP="),
        "handler 应打印向量与 RIP，实际 {:?}",
        out
    );
    assert!(out.contains(" CS= "), "handler 应打印 CS，实际 {:?}", out);
    assert!(
        out.contains(" RFL="),
        "handler 应打印 RFLAGS，实际 {:?}",
        out
    );

    // 3) 帧里的值要对：RIP 在核心里、CS 是加载器的 64 位代码段、RFLAGS 保留位常在
    let rip = hex_after(&out, "RIP=", 16).expect("解析 RIP");
    assert!(
        (0x200000..0x220000).contains(&rip),
        "RIP {rip:#x} 应落在内核代码段里（0x200000 起）"
    );
    let cs = hex_after(&out, "CS= ", 4).expect("解析 CS");
    assert_eq!(cs, 0x18, "CS 应该是加载器的 64 位代码段 0x18");
    let rflags = hex_after(&out, "RFL=", 16).expect("解析 RFLAGS");
    assert_ne!(rflags & 0x2, 0, "RFLAGS bit1 恒为 1，实际 {rflags:#x}");

    // 4) 没有三重故障/复位：handler 里 `loop {}`，QEMU 应该还活着
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}
