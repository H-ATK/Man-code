//! x86_64 引导的自动化验证（M1/M2）。
//!
//! M1/M2 是 `boot/loader.s`（手写汇编），不经过 `lanc`。
//! 但它是 L5b 的前置：**没有测试的里程碑等于没有里程碑**——
//! 今天 `BL` 是手工跑出来的，明天谁改坏了不会有任何提醒。
//!
//! 依赖 clang / ld.lld / QEMU；缺任何一个就跳过并打印原因（不假装通过）。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// QEMU 测试必须串行：并行启动会互相抢资源，偶发超时。
static QEMU_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace 根")
        .to_path_buf()
}

fn out_dir() -> PathBuf {
    let d = std::env::temp_dir().join("lanc-boot");
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

/// 在 PATH 里找工具（Windows 要补 `.exe`）。
fn find_tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var("PATH").ok()?;
    for dir in std::env::split_paths(&path) {
        for suffix in ["", ".exe"] {
            let p = dir.join(format!("{name}{suffix}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn qemu() -> Option<PathBuf> {
    find_tool("qemu-system-x86_64").or_else(|| {
        let p = PathBuf::from(r"C:\Program Files\qemu\qemu-system-x86_64.exe");
        p.is_file().then_some(p)
    })
}

/// 汇编 + 链接 `boot/loader.s`，返回 ELF 路径。
fn build_loader(clang: &Path, lld: &Path) -> PathBuf {
    let root = workspace_root();
    let dir = out_dir();
    let obj = dir.join("loader.o");
    let elf = dir.join("loader.elf");

    let out = Command::new(clang)
        .args(["-target", "i386-unknown-none", "-mno-sse", "-c"])
        .arg(root.join("boot").join("loader.s"))
        .arg("-o")
        .arg(&obj)
        .output()
        .expect("跑 clang");
    assert!(
        out.status.success(),
        "汇编失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let out = Command::new(lld)
        .arg("-T")
        .arg(root.join("boot").join("loader.ld"))
        .arg("-o")
        .arg(&elf)
        .arg(&obj)
        .output()
        .expect("跑 ld.lld");
    assert!(
        out.status.success(),
        "链接失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    elf
}

fn boot(qemu: &Path, elf: &Path, seconds: u64) -> Vec<u8> {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let serial = out_dir().join("serial.txt");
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

#[test]
fn loader_enters_long_mode_and_prints_bl() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let Some(lld) = find_tool("ld.lld") else {
        eprintln!("跳过：没有 ld.lld");
        return;
    };

    let elf = build_loader(&clang, &lld);

    // 产物必须是 ELF32：QEMU 的 multiboot 只收 32 位
    let hdr = Command::new("llvm-readelf")
        .arg("-h")
        .arg(&elf)
        .output()
        .ok();
    if let Some(hdr) = hdr {
        let s = String::from_utf8_lossy(&hdr.stdout);
        assert!(s.contains("ELF32"), "加载器必须是 ELF32：\n{s}");
    }

    // `B` 是 32 位段打的，`L` 是切长模式之后在 64 位段打的。
    // 两个字符同时出现，才能证明「长模式真的进去了」。
    let serial = boot(&qemu, &elf, 3);
    assert_eq!(
        serial,
        b"BL",
        "期望 `BL`（32 位打印 B、64 位打印 L），实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

#[test]
fn loader_elf_entry_is_in_first_page() {
    // 多引导要求入口和头部都在镜像最前面；这里只做一个便宜的健全检查：
    // 入口地址必须 >= 1MiB（链接脚本的基址），且在前 64KiB 内。
    let Some(clang) = find_tool("clang") else {
        eprintln!("跳过：没有 clang");
        return;
    };
    let Some(lld) = find_tool("ld.lld") else {
        eprintln!("跳过：没有 ld.lld");
        return;
    };
    let elf = build_loader(&clang, &lld);
    let out = Command::new("llvm-readelf")
        .arg("-h")
        .arg(&elf)
        .output()
        .expect("跑 llvm-readelf");
    let s = String::from_utf8_lossy(&out.stdout);
    let entry = s
        .lines()
        .find(|l| l.contains("Entry point address"))
        .and_then(|l| l.rsplit(':').next())
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    let addr = u64::from_str_radix(entry.trim_start_matches("0x"), 16).unwrap_or(0);
    assert!(addr >= 0x100000, "入口应在 1MiB 之后，实际 {entry}");
    assert!(addr < 0x110000, "入口应在镜像最前面，实际 {entry}");
}
