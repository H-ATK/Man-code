//! GAP-07 主线 R34（2026-12-19）：Cap 生命周期协议 QEMU 实跑证据（OQ-U-10）。
//!
//! x86_64 freestanding 内核（`--freestanding` + QEMU 串口）：在裸机目标上验证
//! 根能力读写 → 派生只读子窗 → 子读 → `cap_valid` → 撤销父 → 子失效 的**运行期**闭环
//! （状态表/epoch/范围/权限 helper 在 freestanding 下同样工作；无分配、无页表）。
//! 输出 `BL`（引导桩）+ `B` + `V`（成功）或 `B` + `X`（失败）；QEMU 仍存活。
//!
//! **边界**：本测试只证明 Cap 生命周期状态机在裸机 x86_64 上可运行；页表/映射权限、
//! `validate`/EFAULT、在途 DMA/IOMMU、MMIO 解映射/任务重启仍是 GAP-07 其余 Gate-L P0。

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
fn putc(ch: u8) {
    let port: u16 = 0x3F8
    unsafe { asm!("outb $0, $1", in(reg) ch, in("dx") port) }
}

fn probe() u64 {
    let mut x: u32 = 7u32
    let addr: usize = (&mut x as *mut u32) as usize
    unsafe {
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let v = cap_mmio_read(parent, 0usize)
        if v != 7u32 { return 0u64 }
        cap_mmio_write(parent, 0usize, 42u32)
        if x != 42u32 { return 0u64 }
        let child: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        let w = cap_mmio_read(child, 0usize)
        if w != 42u32 { return 0u64 }
        if !cap_valid(&child) { return 0u64 }
        cap_revoke(parent)
        if cap_valid(&child) { return 0u64 }
    }
    return 1u64
}

#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[entry]
fn _start() {
    putc(0x42)   // 'B'：begin
    if probe() == 1u64 {
        putc(0x56)   // 'V'：Cap 生命周期闭环通过
    } else {
        putc(0x58)   // 'X'
    }
    loop { }
}
"#;

fn build_image(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-cap-qemu-{}", std::process::id()));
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
    let dir = std::env::temp_dir().join(format!("lanc-cap-qemu-{}", std::process::id()));
    let serial = dir.join("serial-cap.txt");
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

/// **GAP-07 / OQ-U-10**：x86_64 裸机 QEMU 上 Cap 生命周期闭环（`BV`）。
#[test]
fn cap_lifecycle_runs_on_qemu_x86_64_freestanding() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let elf = build_image("cap_lifecycle.man", KERNEL);
    assert!(elf.is_file(), "没有产物");
    let (serial, alive) = boot(&qemu, &elf, 4);
    let out = String::from_utf8_lossy(&serial).to_string();
    assert!(
        out.starts_with("BLBV"),
        "期望 `BLBV`（引导 `BL` + Cap 生命周期闭环：根读写→派生子→读→cap_valid→撤销父→子失效），实际 {:?}",
        out
    );
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}
