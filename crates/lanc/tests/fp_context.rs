//! GAP-18：QEMU 上的 **FP 上下文往返**验收（x86_64 裸机）。
//!
//! 背景：ISR 桩用 `fxsave64`/`fxrstor64` 保存 x87/XMM，但第 140 轮之前**没有任何测试
//! 证明状态真的被恢复**——第 141 轮写这个测试时抓到真 bug：桩先 `movq %rsp, %r12`
//! 再 `subq $512`，`fxrstor64 (%r12)` 读的是保存区的**末尾**，等于什么都没恢复。
//!
//! 本测试的内核：
//! 1. 正常装 IDT、`lidt`、`sidt` 回读（打印 `BLS`）；
//! 2. 在**同一条 `asm!`** 里把 XMM0 设成全 1、x87 ST0 设成 1.0，然后 `divl %ecx` 触发 #DE；
//! 3. `#[interrupt(0)]` handler 做 f64 运算（依赖异常帧 RIP，编译期折不掉），
//!    再把 XMM0 清零（`pxor`），最后把帧 RIP +2（`divl %ecx` 是 2 字节）→ 返回；
//! 4. 返回后把 XMM0 和 x87 ST0 存进内存，与期望位型逐位比较。
//!
//! 串口期望：`BLSHOD`
//! - `BLS`：加载器 + sidt 校验；
//! - `H`：handler 里 f64 运算结果正确（说明 handler 确实执行了）；
//! - `O`：返回后 XMM0 == 全 1 且 x87 ST0 == 1.0（fxsave/fxrstor 真的恢复了）；
//! - `D`：收尾。
//!
//! 失败形态（都是明确错误，不会"看起来成功"）：
//! - `X`：XMM0 没恢复（回到 0）；
//! - `x`：x87 没恢复；
//! - `h`：handler 的 f64 运算结果错；
//! - QEMU 自己退出 = 三重故障。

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

/// 内核源码。刻意不用 `format`/`String`（它们是 L8，且这里要最原始的串口输出）。
const KERNEL: &str = r#"
struct ExcFrame {
    rip: u64,
    cs: u64,
    rflags: u64,
}

#[repr(align(16))]
static mut IDT: [u8; 4096] = [0u8; 4096]

#[repr(align(16))]
static mut IDTR: [u8; 16] = [0u8; 16]

#[repr(align(16))]
static mut IDTR2: [u8; 16] = [0u8; 16]

// [0] 返回后 XMM0 的位型；[1] 返回后 x87 ST0 的 f64 位型
#[repr(align(16))]
static mut FPWORDS: [u64; 2] = [0u64; 2]

fn putc(ch: u8) {
    let port: u16 = 0x3F8
    unsafe { asm!("outb $0, $1", in(reg) ch, in("dx") port) }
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

// #DE：f64 运算依赖帧 RIP（运行时值，编译期折不掉）→ 打印 'H'；
// 清零 XMM0 制造"handler 破坏 FP 现场"→ 只有桩恢复对了才看不到 'X'；
// 最后把帧 RIP +2 跳过 `divl %ecx`（2 字节），这样能真的 iretq 回去。
#[interrupt(0)]
fn divide_error(frame: *const ExcFrame) {
    let mut p: usize = 0
    unsafe { p = frame as usize }
    let mut rip: u64 = 0
    unsafe { rip = *((p) as *const u64) }

    let x: f64 = rip as f64
    let y: f64 = x * 0.5 + 1.0
    let z: f64 = y * 2.0 - 2.0
    if z == x {
        putc(0x48)   // 'H'
    } else {
        putc(0x68)   // 'h'
    }

    unsafe { asm!("pxor %xmm0, %xmm0") }

    unsafe {
        *((p) as *mut u64) = rip + 2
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

    set_gate(0, isr0_addr())

    idtr_byte(0, 0xFF)
    idtr_byte(1, 0x0F)
    let mut i: usize = 0
    while i < 8 {
        idtr_byte(i + 2, ((idt_addr >> (i * 8)) & 0xFF) as u8)
        i = i + 1
    }

    lidt()
    sidt()

    if idtr2_byte(0) == 0xFF {
        if idtr2_byte(1) == 0x0F {
            if base_matches(idt_addr) {
                putc(0x53)   // 'S'
            }
        }
    }

    // XMM0 = 全 1；x87 ST0 = 1.0；`divl %ecx` 故障。返回点紧跟其后（2 字节指令），
    // 于是能把两个 FP 状态原样存下来做逐位比较。
    unsafe {
        asm!("pcmpeqd %xmm0, %xmm0; fld1; xorl %ecx, %ecx; divl %ecx; movq %xmm0, %rax; movq %rax, ($0); fstpl 8($0)", in("rdi") FPWORDS as usize)
    }

    let mut xmm_bits: u64 = 0
    let mut x87_bits: u64 = 0
    unsafe {
        xmm_bits = *((FPWORDS as usize) as *const u64)
        x87_bits = *((FPWORDS as usize + 8) as *const u64)
    }

    if xmm_bits == 0xFFFFFFFFFFFFFFFF {
        if x87_bits == 0x3FF0000000000000 {
            putc(0x4F)   // 'O'
        } else {
            putc(0x78)   // 'x'：x87 没恢复
        }
    } else {
        putc(0x58)       // 'X'：XMM 没恢复
    }
    putc(0x44)           // 'D'
    loop { }
}
"#;

fn build_image(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-fp-context-{}", std::process::id()));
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
    let dir = std::env::temp_dir().join(format!("lanc-fp-context-{}", std::process::id()));
    let serial = dir.join("serial-fp.txt");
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

/// **GAP-18 验收**：handler 破坏 XMM0/x87 后，桩必须把被中断代码的 FP 状态原样恢复。
#[test]
fn isr_restores_xmm_and_x87_state() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("fp_context.man", KERNEL);
    assert!(elf.is_file(), "没有产物");

    let (serial, alive) = boot(&qemu, &elf, 4);
    let out = String::from_utf8_lossy(&serial).to_string();

    assert!(
        out.starts_with("BLS"),
        "期望 `BLS` 开头（加载器 + sidt 校验），实际 {:?}",
        out
    );
    assert!(
        out.starts_with("BLSHOD"),
        "期望 `BLSHOD`（H=f64 运算正确、O=XMM/x87 都恢复、D=收尾），实际 {:?}。\
         `X`=XMM 没恢复、`x`=x87 没恢复、`h`=handler f64 结果错",
        out
    );
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}
