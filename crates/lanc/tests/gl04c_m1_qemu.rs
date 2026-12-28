//! GL-04c M1 — **QEMU 单核非竞争 4 O 级运行**（v2 §9-2 退出标准；B15-R7）。
//!
//! 在 **x86_64 QEMU（默认单核 / 无 `-smp`）** 的 freestanding 内核里运行 M1 示例：
//! - `static L: SpinLock<u64> = spin_new(0)` → `lock_demo()`：`spin_lock(&*L)`、`*g` 读、`*g = v+5` 写、
//!   早返回（guard drop → release store）→ 5；
//! - `static O: Once<u64> = once_new()`：`once_get(&*O)` 在 `call_once` 前 → None（0）；
//!   `call_once(&*O, init)` → 7（init 返回 7）；再 `once_get(&*O)` → Some(7)；
//! - `static T: Once<(i64,i64)> = once_new()`：`call_once(&*T, init2)` → (3,4)；
//!   `once_get(&*T)` → Some((3,4)) → 3+4 = 7。
//!
//! 串口输出（UART 0x3F8，固定立即数）：`BL`（32 位加载器前缀）+ `K`（7 项断言全部通过；失败 `F`）
//! = **`BLK`**；`-O0/-O2/-O3/-Os` 四档必须一致。
//!
//! **范围**：单核（QEMU 默认 1 vCPU；**不传 `-smp`**）、非竞争、x86_64；**不验证互斥/HB/自旋竞争/多核/弱序**
//! （M1 不宣称；M2+）。**不称安全/多核/GL-04c 关闭。**
//!
//! 没有 QEMU 时跳过并打印说明（同 `qemu.rs`；不假装验证过）。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

/// 找 QEMU：PATH → 常见安装目录（同 `qemu.rs`）。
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
    let dir = std::env::temp_dir().join(format!("lanc-gl04c-m1-qemu-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("建临时目录");
    dir
}

/// 源码 → 可启动镜像（`lanc --freestanding <opt> -o x.elf x.man`）。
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
        "构建失败（{name} {opt}）：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    elf
}

/// QEMU 测试串行锁（并行启动会互相抢资源；同 `qemu.rs`）。
static QEMU_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 启动 QEMU 若干秒（**不传 `-smp` → 默认单核**），返回串口字节。
fn boot_single_core(qemu: &Path, elf: &Path, seconds: u64) -> Vec<u8> {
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

/// GL-04c M1 QEMU 单核非竞争示例：计算 7 项断言，全部成立 → 串口 `K`（失败 → `F`）。
/// - `a0 = once_get(&*O)` 在 call_once 前 → None → 0；
/// - `w = lock_demo()`：`spin_lock(&*L)` 读 0 写 5、早返回（guard drop → release）→ 5；
/// - `a1 = call_once(&*O, init)` → 7；`a2 = once_get(&*O)` → Some(7)；
/// - `t = call_once(&*T, init2)` → (3,4)；`s = once_get(&*T)` 的 `x.0 + x.1` → 7；`t.0=3`、`t.1=4`。
///
/// 用固定立即数 UART 输出（不依赖动态 `outb %al`；避免未声明 clobber 的 UB）。
const M1_KERNEL: &str = r#"
fn lock_demo() u64 {
    let mut g = spin_lock(&*L)
    let v: u64 = *g
    *g = v + 5u64
    return *g
}
#[entry]
fn _start() {
    let a0: u64 = match once_get(&*O) {
        Option::Some(x) => x,
        Option::None => 0u64,
    }
    let w: u64 = lock_demo()
    let a1: u64 = call_once(&*O, init)
    let a2: u64 = match once_get(&*O) {
        Option::Some(x) => x,
        Option::None => 0u64,
    }
    let t: (i64, i64) = call_once(&*T, init2)
    let s: u64 = match once_get(&*T) {
        Option::Some(x) => (x.0 + x.1) as u64,
        Option::None => 0u64,
    }
    if a0 != 0u64 { putF()
        loop { } }
    if w != 5u64 { putF()
        loop { } }
    if a1 != 7u64 { putF()
        loop { } }
    if a2 != 7u64 { putF()
        loop { } }
    if s != 7u64 { putF()
        loop { } }
    if t.0 != 3i64 { putF()
        loop { } }
    if t.1 != 4i64 { putF()
        loop { } }
    putK()
    loop { }
}
#[panic_handler]
fn on_panic() ! {
    loop { }
}
static L: SpinLock<u64> = spin_new(0u64)
static O: Once<u64> = once_new()
static T: Once<(i64, i64)> = once_new()
fn init() u64 {
    return 7u64
}
fn init2() (i64, i64) {
    return (3i64, 4i64)
}
fn putK() {
    unsafe { asm!("movw $$0x3F8, %dx; movb $$75, %al; outb %al, %dx") }
}
fn putF() {
    unsafe { asm!("movw $$0x3F8, %dx; movb $$70, %al; outb %al, %dx") }
}
"#;

/// GL-04c M1 QEMU 单核非竞争 4 O（`-O0/-O2/-O3/-Os`）：串口 `BLK` 四档一致（7 项断言全部成立）。
#[test]
fn gl04c_m1_qemu_single_core_4_opt_levels() {
    let Some(qemu) = qemu() else {
        eprintln!(
            "跳过：没有 qemu-system-x86_64（GL-04c M1 QEMU 单核非竞争 4 O 未运行；不假装验证过）"
        );
        return;
    };
    let mut seen: Vec<(String, Vec<u8>)> = Vec::new();
    for (tag, opt) in [("o0", "-O0"), ("o2", "-O2"), ("o3", "-O3"), ("os", "-Os")] {
        let elf = build_image_with(&format!("m1qemu_{tag}.man"), M1_KERNEL, opt);
        assert!(elf.is_file(), "没有产物（{opt}）");
        let serial = boot_single_core(&qemu, &elf, 5);
        assert_eq!(
            serial,
            b"BLK",
            "GL-04c M1 QEMU 单核 {opt}：期望 BLK（BL 加载器 + 通过标记 K；失败为 BLF），实际 {:?}",
            String::from_utf8_lossy(&serial)
        );
        seen.push((opt.to_string(), serial));
    }
    for w in seen.windows(2) {
        assert_eq!(w[0].1, w[1].1, "{} 与 {} 四档须一致", w[0].0, w[1].0);
    }
    println!("GL04C_M1_QEMU_SINGLE_CORE serial=BLK opt_levels=4 (no -smp; non-contention; x86_64)");
}
