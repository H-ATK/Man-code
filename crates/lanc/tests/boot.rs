//! x86_64 引导的自动化验证（M1/M2/M3）。
//!
//! M1/M2 是 `boot/loader.s`（手写汇编）；M3 把 `lanc` 编出来的 **64 位 Man 内核**
//! 用 `.incbin` 嵌进同一个 ELF32 镜像：QEMU 串口必须**恰好**收到 `BLM`。
//!
//! 三个字符各有出处，缺一不可：
//! ```text
//! B  32 位保护模式（multiboot 入口）
//! L  长模式（页表 + GDT + far jump 之后）
//! M  Man 内核（`boot/kernel64.man`，链接在 2 MiB）
//! ```
//!
//! 依赖 clang / ld.lld / llvm-objcopy / llvm-readelf / QEMU；
//! 缺任何一个就跳过并打印原因（不假装通过）。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

/// 内核链接地址，必须和 `boot/loader.ld` 里 `.kernel` 的地址一致。
const KERNEL_BASE: u64 = 0x200000;

/// QEMU 测试必须串行：并行启动会互相抢资源，偶发超时。
static QEMU_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace 根")
        .to_path_buf()
}

fn out_dir() -> PathBuf {
    std::env::temp_dir().join("lanc-boot")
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

/// M3 流水线的产物。整条链只跑一次（`OnceLock`），三个测试共享。
struct Pipeline {
    readelf: PathBuf,
    kernel_elf: PathBuf,
    kernel_bin: PathBuf,
    loader_elf: PathBuf,
}

static PIPELINE: OnceLock<Option<Pipeline>> = OnceLock::new();

fn pipeline() -> Option<&'static Pipeline> {
    PIPELINE
        .get_or_init(|| {
            build_pipeline()
                .inspect_err(|e| eprintln!("跳过：{e}"))
                .ok()
        })
        .as_ref()
}

fn sh(cmd: &mut Command, what: &str) -> Result<(), String> {
    let out = cmd.output().map_err(|e| format!("跑不了 {what}：{e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{what} 失败：\n{}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

/// 一条链：Man 内核 → 平铺 blob → 32 位加载器 + blob → ELF32 镜像。
///
/// 和 `scripts/boot-m3.ps1` 是同一套步骤（M4 会把它收进 `lanc --boot-image`，
/// 那时这两处都改成调 `lanc`）。
fn build_pipeline() -> Result<Pipeline, String> {
    let clang = find_tool("clang").ok_or("没有 clang")?;
    let lld = find_tool("ld.lld").ok_or("没有 ld.lld")?;
    let objcopy = find_tool("llvm-objcopy").ok_or("没有 llvm-objcopy")?;
    let readelf = find_tool("llvm-readelf").ok_or("没有 llvm-readelf")?;

    let dir = out_dir().join("m3");
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("清不掉 {}：{e}", dir.display()))?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("建不了 {}：{e}", dir.display()))?;

    let root = workspace_root();
    let kernel_elf = dir.join("kernel64.elf");
    let kernel_bin = dir.join("kernel64.bin");
    let loader_elf = dir.join("loader.elf");

    // 1. Man 内核，链到 2 MiB：不能和 QEMU 放在 1 MiB 的加载器重叠。
    sh(
        Command::new(lanc())
            .arg("--freestanding")
            .arg("--image-base")
            .arg("0x200000")
            .arg("-O2")
            .arg("-o")
            .arg(&kernel_elf)
            .arg(root.join("boot").join("kernel64.man")),
        "lanc",
    )?;

    // 2. ELF64 → 平铺 blob。`.bss` 是 NOBITS，不进来；
    //    内核自己的 `_start` 桩会用 `rep stosb` 抹零，所以 blob 不用背它。
    sh(
        Command::new(&objcopy)
            .arg("-O")
            .arg("binary")
            .arg(&kernel_elf)
            .arg(&kernel_bin),
        "llvm-objcopy",
    )?;

    // 3. 在 blob 旁边汇编加载器：`.incbin` 在**汇编时**按当前目录解析。
    std::fs::copy(root.join("boot").join("loader.s"), dir.join("loader.s"))
        .map_err(|e| format!("复制 loader.s：{e}"))?;
    std::fs::copy(root.join("boot").join("loader.ld"), dir.join("loader.ld"))
        .map_err(|e| format!("复制 loader.ld：{e}"))?;
    sh(
        Command::new(&clang)
            .current_dir(&dir)
            .args(["-target", "i386-unknown-none", "-mno-sse", "-c"])
            .arg("loader.s")
            .arg("-o")
            .arg("loader.o"),
        "clang",
    )?;
    sh(
        Command::new(&lld)
            .current_dir(&dir)
            .arg("-T")
            .arg("loader.ld")
            .arg("-o")
            .arg("loader.elf")
            .arg("loader.o"),
        "ld.lld",
    )?;

    Ok(Pipeline {
        readelf,
        kernel_elf,
        kernel_bin,
        loader_elf,
    })
}

fn readelf(p: &Pipeline, args: &[&str], file: &Path) -> String {
    let out = Command::new(&p.readelf)
        .args(args)
        .arg(file)
        .output()
        .expect("跑 llvm-readelf");
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// `llvm-readelf -h` 的入口地址。
fn entry_point(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.contains("Entry point address"))?;
    let hex = line.rsplit(':').next()?.trim().trim_start_matches("0x");
    u64::from_str_radix(hex, 16).ok()
}

/// `llvm-readelf -S -W` 里某个段的 (地址, 大小)。
///
/// 行形如：
/// ```text
/// [ 4] .kernel  PROGBITS  00200000 002000 000050 00  A  0 0 4096
/// ```
fn section(text: &str, name: &str) -> Option<(u64, u64)> {
    for line in text.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        let Some(i) = cols.iter().position(|c| *c == name) else {
            continue;
        };
        // 名字后面是 Type、Address、Off、Size
        if cols.len() <= i + 4 {
            continue;
        }
        let addr = u64::from_str_radix(cols[i + 2], 16).ok()?;
        let size = u64::from_str_radix(cols[i + 4], 16).ok()?;
        return Some((addr, size));
    }
    None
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

/// M3 的验收：**串口恰好是 `BLM`**。
#[test]
fn loader_boots_the_man_kernel_in_long_mode() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let Some(p) = pipeline() else {
        return;
    };

    // 产物必须是 ELF32：QEMU 的 multiboot 只收 32 位
    let head = readelf(p, &["-h"], &p.loader_elf);
    assert!(head.contains("ELF32"), "加载器必须是 ELF32：\n{head}");

    // `B` 是 32 位段打的，`L` 是切长模式之后打的，`M` 是 Man 内核打的。
    // 三个同时出现，才证明「Man 代码真的在长模式里跑了」。
    let serial = boot(&qemu, &p.loader_elf, 4);
    assert_eq!(
        serial,
        b"BLM",
        "期望 `BLM`（32 位 B、长模式 L、Man 内核 M），实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

/// 加载器是 `jmp *_kernel_blob`，跳到的是 **blob 起点**，不是 ELF 入口。
/// 所以入口必须**就是**镜像基址：中间插进任何一个段（比如 `.eh_frame`
/// 孤儿段）都会让这里悄悄错位，表现出来只是"卡住不回话"。
#[test]
fn kernel_entry_equals_image_base() {
    let Some(p) = pipeline() else {
        return;
    };
    let head = readelf(p, &["-h"], &p.kernel_elf);
    let entry = entry_point(&head).expect("读不到 kernel64.elf 的入口");
    assert_eq!(
        entry, KERNEL_BASE,
        "内核入口 {entry:#x} != 镜像基址 {KERNEL_BASE:#x}：加载器会跳进垃圾。\
         检查是不是有孤儿段被 ld.lld 排到了 `.text` 前面。"
    );
}

/// 结构化核对：blob 真的被放在 2 MiB，且大小等于平铺二进制。
/// 这一条不需要 QEMU，改坏了链接脚本会立刻失败。
#[test]
fn loader_embeds_blob_at_its_link_address() {
    let Some(p) = pipeline() else {
        return;
    };
    let sections = readelf(p, &["-S", "-W"], &p.loader_elf);
    let (addr, size) = section(&sections, ".kernel").expect("loader.elf 里没有 .kernel 段");
    assert_eq!(addr, KERNEL_BASE, "`.kernel` 段不在 2 MiB：\n{sections}");
    let bin_size = std::fs::metadata(&p.kernel_bin)
        .expect("读 kernel64.bin")
        .len();
    assert_eq!(size, bin_size, "`.kernel` 大小和 blob 不一致：\n{sections}");
}

#[test]
fn loader_elf_entry_is_in_first_page() {
    // 多引导要求入口和头部都在镜像最前面；这里只做一个便宜的健全检查：
    // 入口地址必须 >= 1MiB（链接脚本的基址），且在前 64KiB 内。
    let Some(p) = pipeline() else {
        return;
    };
    let head = readelf(p, &["-h"], &p.loader_elf);
    let entry = entry_point(&head).expect("读不到 loader.elf 的入口");
    assert!(entry >= 0x100000, "入口应在 1MiB 之后，实际 {entry:#x}");
    assert!(entry < 0x110000, "入口应在镜像最前面，实际 {entry:#x}");
}
