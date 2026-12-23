//! GAP-03 证据：**真实异步中断（PIT/PIC）与嵌套 ISR**（QEMU 实跑，单核）。
//!
//! 这是 23 章 §8.2 的 I-02 形态（`isr_shared.rs` 是软件 `int 0x80` 的 I-01）：
//! 1. **异步中断**：重映射 8259 PIC、把 PIT 通道 0 设成 1000Hz、`sti` 后由定时器 IRQ0
//!    （向量 32）异步打断主上下文；ISR 用原子 `fetch_add` 计数并回 EOI。
//! 2. **irqsave 临界区**（SYN-2 的原始机制，`CriticalSection` 令牌尚未进语言）：
//!    - `pushfq; pop; cli` 保存并关闭本核中断 → 期间定时器计数必须**不变**（`C`）；
//!    - **嵌套** `irq_save` 看到的先前 IF=0，内层恢复后仍必须关中断（不能变成无条件 `sti`）（`N`）；
//!    - 外层恢复（`popfq`）后中断重新可用，计数恢复增长（`R`）。
//! 3. **嵌套中断的 GP/FPU 现场**：`int 0x80` 的 ISR 内再 `int 0x81`；两层都用 `f64` 与
//!    普通局部变量，返回后外层的值必须原样可用（ISR-8(a) 的"嵌套时状态必须保住"）。
//!
//! **限制（写清楚）**：单核、软件/定时器中断；**不是 SMP、不是弱序 litmus**（那需要 `-smp 2`
//! 与 AP bring-up，属 GL-04c 后续）；`irq_save/irq_restore` 是测试内核里的 `asm!` 模式，
//! 不是语言内置原语。
//!
//! 串口期望：定时器测试 `BLSACNRD`；嵌套测试 `BLIOD`（`BL` 是加载器）。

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

const TIMER_KERNEL: &str = r#"
#[repr(align(16))]
static mut IDT: [u8; 4096] = [0u8; 4096]

#[repr(align(16))]
static mut IDTR: [u8; 16] = [0u8; 16]

// ISR 与主上下文只经原子共享（ISR-7）。
static mut TICKS: AtomicU64 = 0

fn putc(ch: u8) {
    let port: u16 = 0x3F8
    unsafe { asm!("outb $0, $1", in(reg) ch, in("dx") port) }
}

fn outb(port: u16, val: u8) {
    unsafe { asm!("outb $0, $1", in(reg) val, in("dx") port) }
}

fn gate_u16(vector: usize, off: usize, v: u16) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u16) = v }
}

fn gate_u32(vector: usize, off: usize, v: u32) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u32) = v }
}

fn gate_u8(vector: usize, off: usize, v: u8) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u8) = v }
}

fn set_gate(vector: usize, handler: usize) {
    gate_u16(vector, 0, (handler & 0xFFFF) as u16)
    gate_u16(vector, 2, 0x18)
    gate_u8(vector, 4, 0)
    gate_u8(vector, 5, 0x8E)
    gate_u16(vector, 6, ((handler >> 16) & 0xFFFF) as u16)
    gate_u32(vector, 8, (handler >> 32) as u32)
    gate_u32(vector, 12, 0)
}

fn isr_addr() usize {
    let mut p: usize = 0
    unsafe { asm!("leaq timer_isr(%rip), $0", out(reg) p) }
    return p
}

fn idtr_byte(off: usize, v: u8) {
    unsafe { *((IDTR as usize + off) as *mut u8) = v }
}

fn lidt() {
    unsafe { asm!("lidt ($0)", in(reg) IDTR as usize) }
}

// 8259 PIC：标准重映射到 0x20..0x2F，只放开 IRQ0（定时器）。
fn pic_init() {
    outb(0x20u16, 0x11u8)
    outb(0xA0u16, 0x11u8)
    outb(0x21u16, 0x20u8)
    outb(0xA1u16, 0x28u8)
    outb(0x21u16, 0x04u8)
    outb(0xA1u16, 0x02u8)
    outb(0x21u16, 0x01u8)
    outb(0xA1u16, 0x01u8)
    outb(0x21u16, 0xFEu8)
    outb(0xA1u16, 0xFFu8)
}

// PIT 通道 0：模式 3（方波），1193182 / 1193 ≈ 1000 Hz。
fn pit_init() {
    outb(0x43u16, 0x36u8)
    let div: u16 = 1193u16
    outb(0x40u16, (div & 0xFFu16) as u8)
    outb(0x40u16, (div >> 8u16) as u8)
}

// irqsave / irqrestore（SYN-2 的原始模式）：保存先前 RFLAGS 再 cli；恢复用 popfq（不是无条件 sti）。
fn irq_save() u64 {
    let mut f: u64 = 0
    unsafe { asm!("pushfq\npopq $0\ncli", out(reg) f) }
    return f
}

fn irq_restore(f: u64) {
    unsafe { asm!("pushq $0\npopfq", in(reg) f) }
}

// 向量 32（IRQ0 重映射后）：原子计数 + EOI。
// ISR-9：碰静态状态（TICKS）必须声明并发理由。
#[unsafe(reason = "单核：定时器 ISR 与主上下文只经 AtomicU64 TICKS 共享（fetch_add/load），无锁不阻塞")]
#[interrupt(32)]
fn timer() {
    unsafe { let _ = atomic_fetch_add_u64(TICKS, 1u64, 0u32) }
    outb(0x20u16, 0x20u8)
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut idt_addr: usize = 0
    unsafe { idt_addr = IDT as usize }
    set_gate(32, isr_addr())

    idtr_byte(0, 0xFF)
    idtr_byte(1, 0x0F)
    let mut i: usize = 0
    while i < 8 {
        idtr_byte(i + 2, ((idt_addr >> (i * 8)) & 0xFF) as u8)
        i = i + 1
    }
    lidt()
    pic_init()
    pit_init()
    putc(0x53) // 'S' 设置完成
    unsafe { asm!("sti") }

    // 1) 异步 IRQ：等定时器至少 2 次（有界轮询，防死等）
    let mut t: u64 = 0
    let mut spins: u64 = 0
    while spins < 20000000u64 {
        unsafe { t = atomic_load_u64(TICKS, 0u32) }
        if t >= 2u64 {
            break
        }
        spins = spins + 1u64
    }
    if t >= 2u64 {
        putc(0x41) // 'A'
    } else {
        putc(0x58) // 'X'
    }

    // 2) 关中断临界区：定时器计数必须冻结
    let flags = irq_save()
    let mut c1: u64 = 0
    let mut c2: u64 = 0
    unsafe { c1 = atomic_load_u64(TICKS, 0u32) }
    let mut k: u64 = 0
    while k < 2000000u64 {
        k = k + 1u64
    }
    unsafe { c2 = atomic_load_u64(TICKS, 0u32) }
    if c2 == c1 {
        putc(0x43) // 'C'
    } else {
        putc(0x58) // 'X'
    }

    // 3) 嵌套 irqsave：内层恢复的是"先前 IF=0"，不能提前开中断
    let flags2 = irq_save()
    let mut c3: u64 = 0
    unsafe { c3 = atomic_load_u64(TICKS, 0u32) }
    let mut k2: u64 = 0
    while k2 < 2000000u64 {
        k2 = k2 + 1u64
    }
    let mut c4: u64 = 0
    unsafe { c4 = atomic_load_u64(TICKS, 0u32) }
    irq_restore(flags2)
    let mut k3: u64 = 0
    while k3 < 2000000u64 {
        k3 = k3 + 1u64
    }
    let mut c5: u64 = 0
    unsafe { c5 = atomic_load_u64(TICKS, 0u32) }
    if c3 == c4 && c5 == c4 {
        putc(0x4E) // 'N'
    } else {
        putc(0x58) // 'X'
    }

    // 4) 外层恢复后中断重新可用
    irq_restore(flags)
    let mut t2: u64 = 0
    let mut spins2: u64 = 0
    while spins2 < 20000000u64 {
        unsafe { t2 = atomic_load_u64(TICKS, 0u32) }
        if t2 > c5 {
            break
        }
        spins2 = spins2 + 1u64
    }
    if t2 > c5 {
        putc(0x52) // 'R'
    } else {
        putc(0x58) // 'X'
    }
    putc(0x44) // 'D'
    loop { }
}
"#;

const NESTED_KERNEL: &str = r#"
#[repr(align(16))]
static mut IDT: [u8; 4096] = [0u8; 4096]

#[repr(align(16))]
static mut IDTR: [u8; 16] = [0u8; 16]

fn putc(ch: u8) {
    let port: u16 = 0x3F8
    unsafe { asm!("outb $0, $1", in(reg) ch, in("dx") port) }
}

fn gate_u16(vector: usize, off: usize, v: u16) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u16) = v }
}

fn gate_u32(vector: usize, off: usize, v: u32) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u32) = v }
}

fn gate_u8(vector: usize, off: usize, v: u8) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u8) = v }
}

fn set_gate(vector: usize, handler: usize) {
    gate_u16(vector, 0, (handler & 0xFFFF) as u16)
    gate_u16(vector, 2, 0x18)
    gate_u8(vector, 4, 0)
    gate_u8(vector, 5, 0x8E)
    gate_u16(vector, 6, ((handler >> 16) & 0xFFFF) as u16)
    gate_u32(vector, 8, (handler >> 32) as u32)
    gate_u32(vector, 12, 0)
}

fn outer_addr() usize {
    let mut p: usize = 0
    unsafe { asm!("leaq outer_isr(%rip), $0", out(reg) p) }
    return p
}

fn inner_addr() usize {
    let mut p: usize = 0
    unsafe { asm!("leaq inner_isr(%rip), $0", out(reg) p) }
    return p
}

fn idtr_byte(off: usize, v: u8) {
    unsafe { *((IDTR as usize + off) as *mut u8) = v }
}

fn lidt() {
    unsafe { asm!("lidt ($0)", in(reg) IDTR as usize) }
}

// 内层：用 f64 + 普通局部变量，再把结果打印；主上下文/外层不应被它破坏。
#[interrupt(129)]
fn inner() {
    let a: f64 = 100.25f64
    let b: f64 = a + 0.5f64
    let mut n: u64 = 0x1234u64
    n = n + 1u64
    if b == 100.75f64 && n == 0x1235u64 {
        putc(0x49) // 'I'
    } else {
        putc(0x59) // 'Y'
    }
}

// 外层：计算 → 触发内层 → 回来继续用**之前**的 xmm/GP 值。
#[interrupt(128)]
fn outer() {
    let a: f64 = 1.5f64
    let x: f64 = a * 2.0f64
    let mut n: u64 = 0x1111u64
    unsafe { asm!("int $$0x81") }
    let y: f64 = a * 3.0f64
    n = n + 2u64
    if x == 3.0f64 && y == 4.5f64 && n == 0x1113u64 {
        putc(0x4F) // 'O'
    } else {
        putc(0x58) // 'X'
    }
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut idt_addr: usize = 0
    unsafe { idt_addr = IDT as usize }
    set_gate(128, outer_addr())
    set_gate(129, inner_addr())

    idtr_byte(0, 0xFF)
    idtr_byte(1, 0x0F)
    let mut i: usize = 0
    while i < 8 {
        idtr_byte(i + 2, ((idt_addr >> (i * 8)) & 0xFF) as u8)
        i = i + 1
    }
    lidt()
    unsafe { asm!("int $$0x80") }
    putc(0x44) // 'D'
    loop { }
}
"#;

fn build_image(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-isr-async-{}", std::process::id()));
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

fn boot(qemu: &Path, elf: &Path, tag: &str, seconds: u64) -> (Vec<u8>, bool) {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("lanc-isr-async-{}", std::process::id()));
    let serial = dir.join(format!("serial-{tag}.txt"));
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

/// **GAP-03 / ISR-4·ISR-8 基础**：真实 PIT 定时器中断（异步）+ `irq_save`/`irq_restore`
/// 临界区（关中断冻结计数、嵌套恢复先前 IF、外层恢复后中断回来）。
#[test]
fn pit_timer_irq_and_irqsave_critical_section() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("isr_timer.man", TIMER_KERNEL);
    assert!(elf.is_file(), "没有产物");

    let (serial, alive) = boot(&qemu, &elf, "timer", 6);
    let out = String::from_utf8_lossy(&serial).to_string();

    assert!(
        out.starts_with("BLS"),
        "期望 `BLS` 开头（加载器 + 门/PIC/PIT 已装），实际 {:?}",
        out
    );
    assert!(
        out.starts_with("BLSACNRD"),
        "期望 `BLSACNRD`（A=异步 IRQ、C=cli 冻结、N=嵌套恢复保持 IF=0、R=外层恢复后中断回来），实际 {:?}；X 表示对应检查失败",
        out
    );
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}

/// **GAP-03 / ISR-8(a)**：嵌套中断（`int 0x81` 在 `int 0x80` 的 ISR 内）后，
/// 外层的 GP 局部与 XMM（`f64`）现场必须原样可用。
#[test]
fn nested_interrupts_preserve_gp_and_fpu_state() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("isr_nested.man", NESTED_KERNEL);
    assert!(elf.is_file(), "没有产物");

    let (serial, alive) = boot(&qemu, &elf, "nested", 4);
    let out = String::from_utf8_lossy(&serial).to_string();

    assert!(
        out.starts_with("BLIOD"),
        "期望 `BLIOD`（I=内层 ISR、O=外层 ISR 回来后仍能用自己的 f64/GP 值、D=主上下文），实际 {:?}；Y/X 表示现场被破坏",
        out
    );
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}

/// 23 章 SYN-2（第 150 轮）：**RAII 临界区令牌**（`critical_section_enter()`）。
///
/// 与 `TIMER_KERNEL` 用同一套 PIT/PIC 异步中断，但临界区改用语言令牌：
/// - 构造令牌 = `pushfq; pop; cli`；作用域结束 Drop = `push flags; popfq`（恢复**先前** IF）；
/// - 外层函数内冻结（`F`），函数返回自动 Drop 后中断回来（`R`）；
/// - 嵌套令牌：内层恢复 IF=0（仍冻结，`N`），外层返回后恢复 IF=1（`Q`）；
/// - 串口 `BLSAFRNQD`。
///
/// **限制**：单核；`CriticalSection` 只关本核中断（不是 SMP 锁）；`Shared<T>`/`SpinLock` 仍未做。
const CRITICAL_KERNEL: &str = r#"
#[repr(align(16))]
static mut IDT: [u8; 4096] = [0u8; 4096]

#[repr(align(16))]
static mut IDTR: [u8; 16] = [0u8; 16]

static mut TICKS: AtomicU64 = 0

fn putc(ch: u8) {
    let port: u16 = 0x3F8
    unsafe { asm!("outb $0, $1", in(reg) ch, in("dx") port) }
}

fn outb(port: u16, val: u8) {
    unsafe { asm!("outb $0, $1", in(reg) val, in("dx") port) }
}

fn gate_u16(vector: usize, off: usize, v: u16) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u16) = v }
}

fn gate_u32(vector: usize, off: usize, v: u32) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u32) = v }
}

fn gate_u8(vector: usize, off: usize, v: u8) {
    unsafe { *((IDT as usize + vector * 16 + off) as *mut u8) = v }
}

fn set_gate(vector: usize, handler: usize) {
    gate_u16(vector, 0, (handler & 0xFFFF) as u16)
    gate_u16(vector, 2, 0x18)
    gate_u8(vector, 4, 0)
    gate_u8(vector, 5, 0x8E)
    gate_u16(vector, 6, ((handler >> 16) & 0xFFFF) as u16)
    gate_u32(vector, 8, (handler >> 32) as u32)
    gate_u32(vector, 12, 0)
}

fn isr_addr() usize {
    let mut p: usize = 0
    unsafe { asm!("leaq timer_isr(%rip), $0", out(reg) p) }
    return p
}

fn idtr_byte(off: usize, v: u8) {
    unsafe { *((IDTR as usize + off) as *mut u8) = v }
}

fn lidt() {
    unsafe { asm!("lidt ($0)", in(reg) IDTR as usize) }
}

fn pic_init() {
    outb(0x20u16, 0x11u8)
    outb(0xA0u16, 0x11u8)
    outb(0x21u16, 0x20u8)
    outb(0xA1u16, 0x28u8)
    outb(0x21u16, 0x04u8)
    outb(0xA1u16, 0x02u8)
    outb(0x21u16, 0x01u8)
    outb(0xA1u16, 0x01u8)
    outb(0x21u16, 0xFEu8)
    outb(0xA1u16, 0xFFu8)
}

fn pit_init() {
    outb(0x43u16, 0x36u8)
    let div: u16 = 1193u16
    outb(0x40u16, (div & 0xFFu16) as u8)
    outb(0x40u16, (div >> 8u16) as u8)
}

#[unsafe(reason = "单核：定时器 ISR 与主上下文只经 AtomicU64 TICKS 共享（fetch_add/load），无锁不阻塞")]
#[interrupt(32)]
fn timer() {
    unsafe { let _ = atomic_fetch_add_u64(TICKS, 1u64, 0u32) }
    outb(0x20u16, 0x20u8)
}

fn ticks() u64 {
    let mut t: u64 = 0
    unsafe { t = atomic_load_u64(TICKS, 0u32) }
    return t
}

fn wait_more(prev: u64) u64 {
    let mut t: u64 = 0
    let mut spins: u64 = 0
    while spins < 20000000u64 {
        t = ticks()
        if t > prev {
            return 1u64
        }
        spins = spins + 1u64
    }
    return 0u64
}

// 令牌作用域内：定时器计数必须冻结（F）。
fn cs_outer() u64 {
    let _cs = critical_section_enter()
    let c1 = ticks()
    let mut k: u64 = 0
    while k < 2000000u64 {
        k = k + 1u64
    }
    let c2 = ticks()
    if c2 == c1 {
        return 1u64
    }
    return 0u64
}

// 内层令牌：保存的先前 IF 是 0，返回时恢复 0 → 外面仍在临界区。
fn cs_inner() u64 {
    let _cs = critical_section_enter()
    let c1 = ticks()
    let mut k: u64 = 0
    while k < 1000000u64 {
        k = k + 1u64
    }
    let c2 = ticks()
    if c2 == c1 {
        return 1u64
    }
    return 0u64
}

// 嵌套：外层令牌 → 调内层（返回后仍 IF=0）→ 外层仍冻结（N）。
fn cs_nested() u64 {
    let _cs = critical_section_enter()
    let c1 = ticks()
    let r = cs_inner()
    let mut k: u64 = 0
    while k < 1000000u64 {
        k = k + 1u64
    }
    let c2 = ticks()
    if r == 1u64 && c2 == c1 {
        return 1u64
    }
    return 0u64
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    let mut idt_addr: usize = 0
    unsafe { idt_addr = IDT as usize }
    set_gate(32, isr_addr())

    idtr_byte(0, 0xFF)
    idtr_byte(1, 0x0F)
    let mut i: usize = 0
    while i < 8 {
        idtr_byte(i + 2, ((idt_addr >> (i * 8)) & 0xFF) as u8)
        i = i + 1
    }
    lidt()
    pic_init()
    pit_init()
    putc(0x53) // 'S'
    unsafe { asm!("sti") }

    // 等异步中断至少 2 次（A）
    let mut t: u64 = 0
    let mut spins: u64 = 0
    while spins < 20000000u64 {
        t = ticks()
        if t >= 2u64 {
            break
        }
        spins = spins + 1u64
    }
    if t >= 2u64 {
        putc(0x41) // 'A'
    } else {
        putc(0x58) // 'X'
    }

    // 1) 令牌作用域内冻结（F）；函数返回（Drop）后恢复 IF=1（R）
    if cs_outer() == 1u64 {
        putc(0x46) // 'F'
    } else {
        putc(0x58) // 'X'
    }
    let c = ticks()
    if wait_more(c) == 1u64 {
        putc(0x52) // 'R'
    } else {
        putc(0x58) // 'X'
    }

    // 2) 嵌套令牌：内层恢复 IF=0；外层返回后恢复 IF=1（N/Q）
    if cs_nested() == 1u64 {
        putc(0x4E) // 'N'
    } else {
        putc(0x58) // 'X'
    }
    let c2 = ticks()
    if wait_more(c2) == 1u64 {
        putc(0x51) // 'Q'
    } else {
        putc(0x58) // 'X'
    }
    putc(0x44) // 'D'
    loop { }
}
"#;

/// **GAP-03 / SYN-2**：RAII 临界区令牌——冻结、自动恢复先前 IF、嵌套恢复 IF=0。
#[test]
fn critical_section_token_raii_guard() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("cs_raii.man", CRITICAL_KERNEL);
    assert!(elf.is_file(), "没有产物");

    let (serial, alive) = boot(&qemu, &elf, "cs", 6);
    let out = String::from_utf8_lossy(&serial).to_string();

    assert!(
        out.starts_with("BLSAFRNQD"),
        "期望 `BLSAFRNQD`（A=异步 IRQ、F=令牌内冻结、R=Drop 后中断回来、N=嵌套内层恢复 IF=0、Q=外层恢复后中断回来），实际 {:?}；X 表示对应检查失败",
        out
    );
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}
