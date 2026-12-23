//! GAP-03 证据：**ISR 与主上下文的共享状态**（QEMU 实跑，软件中断 `int 0x80`）。
//!
//! 这是 23 章 §8.2 的 I-01 落地形态（单核、确定性中断点；**不是 SMP / 弱序 litmus**）：
//! 1. **发布-获取**：ISR 先 `atomic_store(DATA, Relaxed)` 再 `atomic_store(FLAG, Release)`；
//!    主上下文 `atomic_load(FLAG, Acquire)` 看到 1 后读 `DATA` 必须是 0x1234；
//! 2. **原子 RMW 无丢失更新**：主上下文和 ISR 都对同一个 `AtomicU64` 做 `fetch_add`，
//!    软件中断在主上下文两次自增之间插入，最终计数必须精确等于总次数。
//!
//! 顺带验证第 142/143 轮新规则不会误伤合法 ISR：handler 只用原子静态与 `*const` 帧指针。
//!
//! 串口期望：`BLSOD`（B/L 加载器、S 装好门、O 两段检查都过、D 收尾）；QEMU 4 秒后仍存活。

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

const KERNEL: &str = r#"
#[repr(align(16))]
static mut IDT: [u8; 4096] = [0u8; 4096]

#[repr(align(16))]
static mut IDTR: [u8; 16] = [0u8; 16]

// 共享状态只能是原子类型（ISR-7）；第 143 轮起编译器会拒绝 ISR 碰非原子 static mut。
static mut DATA: AtomicU64 = 0
static mut FLAG: AtomicU64 = 0
static mut COUNT: AtomicU64 = 0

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

fn isr80_addr() usize {
    let mut p: usize = 0
    unsafe { asm!("leaq soft_int_isr(%rip), $0", out(reg) p) }
    return p
}

fn idtr_byte(off: usize, v: u8) {
    unsafe { *((IDTR as usize + off) as *mut u8) = v }
}

fn lidt() {
    unsafe { asm!("lidt ($0)", in(reg) IDTR as usize) }
}

// 0x80 软件中断：发布数据（Relaxed 写 DATA + Release 写 FLAG），并给共享计数器 +1。
// ISR-9：碰静态状态必须声明并发理由（单核：与主上下文只用原子共享，无锁）。
#[unsafe(reason = "单核：ISR 与主上下文只经 AtomicU64 DATA/FLAG/COUNT 共享，全部原子操作，无锁无阻塞")]
#[interrupt(128)]
fn soft_int() {
    unsafe {
        atomic_store_u64(DATA, 0x1234u64, 0u32)
        atomic_store_u64(FLAG, 1u64, 2u32)
        let _ = atomic_fetch_add_u64(COUNT, 1u64, 0u32)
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
    set_gate(128, isr80_addr())

    idtr_byte(0, 0xFF)
    idtr_byte(1, 0x0F)
    let mut i: usize = 0
    while i < 8 {
        idtr_byte(i + 2, ((idt_addr >> (i * 8)) & 0xFF) as u8)
        i = i + 1
    }
    lidt()
    putc(0x53)   // 'S'

    // 1) 发布-获取：10 轮软件中断，每次 acquire 读 FLAG 后读 DATA。
    let mut ok: u64 = 0
    let mut i2: u64 = 0
    while i2 < 10 {
        unsafe { asm!("int $$0x80") }
        let mut f: u64 = 0
        let mut d: u64 = 0
        unsafe {
            f = atomic_load_u64(FLAG, 1u32)
            d = atomic_load_u64(DATA, 0u32)
            if f == 1u64 && d == 0x1234u64 {
                ok = ok + 1u64
            }
            atomic_store_u64(FLAG, 0u64, 2u32)
        }
        i2 = i2 + 1
    }

    // 2) 原子 RMW：主上下文每轮自增一次，随后软件中断里再自增一次。
    let mut j: u64 = 0
    while j < 10 {
        unsafe {
            let _ = atomic_fetch_add_u64(COUNT, 1u64, 0u32)
            asm!("int $$0x80")
        }
        j = j + 1
    }

    let mut c: u64 = 0
    unsafe { c = atomic_load_u64(COUNT, 4u32) }
    if ok == 10u64 && c == 30u64 {
        putc(0x4F)   // 'O'
    } else {
        putc(0x58)   // 'X'
    }
    putc(0x44)       // 'D'
    loop { }
}
"#;

fn build_image(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-isr-shared-{}", std::process::id()));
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

fn boot(qemu: &Path, elf: &Path, seconds: u64) -> (Vec<u8>, bool) {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("lanc-isr-shared-{}", std::process::id()));
    let serial = dir.join("serial-isr-shared.txt");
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

/// **GAP-03 / I-01**：ISR 与主上下文经原子静态共享数据——发布-获取可见性 + RMW 无丢失更新。
#[test]
fn isr_and_main_share_state_through_atomics() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("isr_shared.man", KERNEL);
    assert!(elf.is_file(), "没有产物");

    let (serial, alive) = boot(&qemu, &elf, 4);
    let out = String::from_utf8_lossy(&serial).to_string();

    assert!(
        out.starts_with("BLS"),
        "期望 `BLS` 开头（加载器 + 门已装），实际 {:?}",
        out
    );
    assert!(
        out.starts_with("BLSOD"),
        "期望 `BLSOD`（O=发布-获取 10/10 且 COUNT==30），实际 {:?}。`X` 表示可见性或原子计数失败",
        out
    );
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}
