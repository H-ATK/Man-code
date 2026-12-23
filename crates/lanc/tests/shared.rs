//! GAP-03 / SYN-3（第 152 轮）：`Shared<T>` —— 只能凭 `CriticalSection` 令牌访问。
//!
//! QEMU 实跑（x86_64 freestanding）：`shared_new` 构造共享单元；在 `critical_section_enter()`
//! 令牌作用域内 `shared_write` / `shared_read`（volatile store/load）；函数返回时令牌析构
//! 恢复先前 IF；值读回一致 → 串口 `BLV`（V=值一致），QEMU 仍存活。第 155 轮加 Copy 聚合
//! 载荷（`Pair` 结构体，整值 volatile load/store）。
//!
//! **边界**：单核、无 SMP；这里验证的是"访问必须有令牌"的编译期约束 + 运行时读写/令牌路径，
//! 不是并发正确性验证（互斥由令牌的 `cli/popfq` 保证；多核/线程仍属 GAP-03 后续）。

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

// 第 153 轮：令牌类型可命名——helper 接 `&CriticalSection`，在调用方给的令牌保护下访问 Shared。
fn write(s: &mut Shared<u64>, cs: &CriticalSection, v: u64) {
    shared_write(*s, cs, v)
}

fn read(s: &Shared<u64>, cs: &CriticalSection) u64 {
    let v = shared_read(*s, cs)
    return v
}

// 令牌作用域内写/读 `Shared<u64>`；函数返回时令牌 Drop（恢复先前 IF）。
// 第 155 轮：Copy 聚合载荷 `Shared<Pair>`（整值 volatile load/store）。
struct Pair {
    a: u64,
    b: u64
}

fn probe() u64 {
    let mut s = shared_new(0u64)
    let cs = critical_section_enter()
    write(&mut s, &cs, 42u64)
    let v = read(&s, &cs)
    if v != 42u64 {
        return 0u64
    }
    let mut p = shared_new(Pair(1u64, 2u64))
    let cs2 = critical_section_enter()
    let got = shared_read(p, &cs2)
    if got.a != 1u64 || got.b != 2u64 {
        return 0u64
    }
    shared_write(p, &cs2, Pair(3u64, 4u64))
    let got2 = shared_read(p, &cs2)
    if got2.a == 3u64 && got2.b == 4u64 {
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
    if probe() == 1u64 {
        putc(0x56)   // 'V'：Shared 写读一致（helper 持令牌）
    } else {
        putc(0x58)   // 'X'
    }
    loop { }
}
"#;

fn build_image(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-shared-{}", std::process::id()));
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
    let dir = std::env::temp_dir().join(format!("lanc-shared-{}", std::process::id()));
    let serial = dir.join("serial-shared.txt");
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

/// **GAP-03 / SYN-3**：`Shared<T>` 在 `CriticalSection` 令牌作用域内写读一致；
/// 令牌 Drop 恢复先前 IF 后正常收尾（`BLV`）。
#[test]
fn shared_access_under_critical_section_token() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("shared.man", KERNEL);
    assert!(elf.is_file(), "没有产物");

    let (serial, alive) = boot(&qemu, &elf, 4);
    let out = String::from_utf8_lossy(&serial).to_string();

    assert!(
        out.starts_with("BLV"),
        "期望 `BLV`（Shared 写读一致 + 令牌析构后正常收尾），实际 {:?}；X 表示值不一致或读回失败",
        out
    );
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {:?}", out);
}
