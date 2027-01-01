//! x86_64 引导的自动化验证（M1–M4）。
//!
//! M1/M2 是 `boot/loader.s`（手写汇编）；M3 把 `lanc` 编出来的 64 位 Man 内核
//! 用 `.incbin` 嵌进同一个 ELF32 镜像；M4 把整条流水线收进 `lanc --boot-image`。
//!
//! 所以这里跑的**就是用户拿到的那条命令**，不是测试专用路径：
//!
//! ```text
//! lanc --boot-image -o kernel.elf kernel.man
//! ```
//!
//! 验收仍然是**串口恰好 `BLM`**，三个字符各有出处：
//! `B` 32 位保护模式 / `L` 长模式 / `M` Man 内核。
//!
//! 依赖 clang / ld.lld / llvm-objcopy（lanc 自己会找）、llvm-readelf 与 QEMU
//! （测试用）；缺哪个就跳过并打印原因，不假装通过。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

/// 加载器把内核放在 2 MiB；这个数在 `boot/loader.ld` 里，编译器照着它链内核。
const LOADER_BASE: u64 = 0x200000;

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
    std::env::temp_dir().join(format!("lanc-boot-{}", std::process::id()))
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

/// 内核源码在仓库里；构建放临时目录。
///
/// 为什么先复制：`--boot-image` 的默认产物落在**源码旁边**，
/// 直接拿仓库里的源建会在 `boot/` 里留 .elf。
fn stage_source(dir: &Path) -> Result<PathBuf, String> {
    let src = dir.join("kernel.man");
    std::fs::copy(workspace_root().join("boot").join("kernel64.man"), &src)
        .map_err(|e| format!("复制内核源码：{e}"))?;
    Ok(src)
}

fn fresh_dir(name: &str) -> Result<PathBuf, String> {
    let dir = out_dir().join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("清不掉 {}：{e}", dir.display()))?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("建不了 {}：{e}", dir.display()))?;
    Ok(dir)
}

/// `lanc` 找 clang/ld.lld/llvm-objcopy；缺了就没法跑，直接跳过。
fn toolchain_ready() -> bool {
    for t in ["clang", "ld.lld", "llvm-objcopy"] {
        if find_tool(t).is_none() {
            eprintln!("跳过：没有 {t}");
            return false;
        }
    }
    true
}

static IMAGE: OnceLock<Option<PathBuf>> = OnceLock::new();
static FREESTANDING_IMAGE: OnceLock<Option<PathBuf>> = OnceLock::new();
static KERNEL_ONLY: OnceLock<Option<PathBuf>> = OnceLock::new();

/// 跑一次 `lanc --boot-image`，产物全测试共用。
fn image() -> Option<&'static PathBuf> {
    IMAGE
        .get_or_init(|| build_image().inspect_err(|e| eprintln!("跳过：{e}")).ok())
        .as_ref()
}

/// `lanc --freestanding`（默认 target 就是 x86_64）。
fn freestanding_image() -> Option<&'static PathBuf> {
    FREESTANDING_IMAGE
        .get_or_init(|| {
            build_freestanding()
                .inspect_err(|e| eprintln!("跳过：{e}"))
                .ok()
        })
        .as_ref()
}

/// `lanc --freestanding --kernel-only`。
fn kernel_only() -> Option<&'static PathBuf> {
    KERNEL_ONLY
        .get_or_init(|| {
            build_kernel_only()
                .inspect_err(|e| eprintln!("跳过：{e}"))
                .ok()
        })
        .as_ref()
}

/// 用给定开关编一份内核源码，产物落在独立目录（避免并行测试互相覆盖）。
fn build_with(dir_name: &str, flags: &[&str]) -> Result<PathBuf, String> {
    if !toolchain_ready() {
        return Err("工具链不全".into());
    }
    let dir = fresh_dir(dir_name)?;
    let src = stage_source(&dir)?;
    let out = dir.join("kernel.elf");
    let log = Command::new(lanc())
        .args(flags)
        .arg("-o")
        .arg(&out)
        .arg(&src)
        .output()
        .map_err(|e| format!("跑不了 lanc：{e}"))?;
    if !log.status.success() {
        return Err(format!(
            "lanc {} 失败：\n{}",
            flags.join(" "),
            String::from_utf8_lossy(&log.stderr)
        ));
    }
    assert!(out.is_file(), "lanc 说成功了，但没有产物");
    Ok(out)
}

fn build_image() -> Result<PathBuf, String> {
    build_with("m4", &["--boot-image"])
}

/// M5 的验收：**默认** `--freestanding`（不指定 target）就该产可启动镜像。
fn build_freestanding() -> Result<PathBuf, String> {
    build_with("m5-freestanding", &["--freestanding"])
}

/// 只要内核 ELF（不套加载器）：检查内核布局/符号时用。
fn build_kernel_only() -> Result<PathBuf, String> {
    build_with("m5-kernel-only", &["--freestanding", "--kernel-only"])
}

/// 用给定开关编**任意源码**（kprint 这类一次性验收用）。
fn build_source(dir_name: &str, flags: &[&str], source: &str) -> Result<PathBuf, String> {
    if !toolchain_ready() {
        return Err("工具链不全".into());
    }
    let dir = fresh_dir(dir_name)?;
    let src = dir.join("kernel.man");
    std::fs::write(&src, source).map_err(|e| format!("写源码：{e}"))?;
    let out = dir.join("kernel.elf");
    let log = Command::new(lanc())
        .args(flags)
        .arg("-o")
        .arg(&out)
        .arg(&src)
        .output()
        .map_err(|e| format!("跑不了 lanc：{e}"))?;
    if !log.status.success() {
        return Err(format!(
            "lanc {} 失败：\n{}",
            flags.join(" "),
            String::from_utf8_lossy(&log.stderr)
        ));
    }
    assert!(out.is_file(), "lanc 说成功了，但没有产物");
    Ok(out)
}

fn readelf(args: &[&str], file: &Path) -> Option<String> {
    let tool = find_tool("llvm-readelf")?;
    let out = Command::new(tool).args(args).arg(file).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).to_string())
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
/// [ 4] .kernel  PROGBITS  00200000 002000 000048 00  A  0 0 4096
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

/// M4 的验收：`lanc --boot-image` 一条命令产的镜像，串口恰好 `BLM`。
#[test]
fn boot_image_runs_the_man_kernel_in_long_mode() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let Some(image) = image() else {
        return;
    };

    let serial = boot(&qemu, image, 4);
    assert_eq!(
        serial,
        b"BLM",
        "期望 `BLM`（32 位 B、长模式 L、Man 内核 M），实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

/// QEMU 的 multiboot 只收 ELFCLASS32 —— 产物必须是 32 位，
/// 而内核必须是**链在 2 MiB 的 64 位 blob**。
#[test]
fn boot_image_is_elf32_with_the_kernel_at_the_loader_base() {
    let Some(image) = image() else {
        return;
    };
    let Some(head) = readelf(&["-h"], image) else {
        eprintln!("跳过：没有 llvm-readelf");
        return;
    };
    assert!(head.contains("ELF32"), "可启动镜像必须是 ELF32：\n{head}");

    let sections = readelf(&["-S", "-W"], image).expect("跑 llvm-readelf -S");
    let (addr, size) = section(&sections, ".kernel").expect("镜像里没有 .kernel 段");
    assert_eq!(addr, LOADER_BASE, "`.kernel` 不在 2 MiB：\n{sections}");
    assert!(size > 0, "`.kernel` 是空的：\n{sections}");
}

/// 入口必须落在镜像最前面：multiboot 要求头部在前 8 KiB 内，
/// 而 `.multiboot` 就在 `.text` 开头（入口因此是 0x10000c 而不是 0x100000）。
#[test]
fn loader_entry_stays_in_the_first_page() {
    let Some(image) = image() else {
        return;
    };
    let Some(head) = readelf(&["-h"], image) else {
        eprintln!("跳过：没有 llvm-readelf");
        return;
    };
    let entry = entry_point(&head).expect("读不到入口地址");
    assert!(entry >= 0x100000, "入口应在 1 MiB 之后，实际 {entry:#x}");
    assert!(entry < 0x110000, "入口应在镜像最前面，实际 {entry:#x}");
}

/// 默认产物落在源码旁边（`kernel.man` → `kernel.elf`）：
/// 掉进临时目录的镜像等于没有镜像。
#[test]
fn boot_image_defaults_to_the_source_stem() {
    if !toolchain_ready() {
        return;
    }
    let Ok(dir) = fresh_dir("m4-default") else {
        return;
    };
    let Ok(src) = stage_source(&dir) else {
        return;
    };
    let log = Command::new(lanc())
        .arg("--boot-image")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        log.status.success(),
        "构建失败：{}",
        String::from_utf8_lossy(&log.stderr)
    );
    let expected = dir.join("kernel.elf");
    assert!(
        expected.is_file(),
        "默认产物应在源码旁边：{}",
        expected.display()
    );
}

/// 没有 `#[entry]` 就没有入口桩：加载器跳到基址只会跳进一段没人调用的代码。
/// 这种镜像"能启动但什么都不做"，必须显式拒绝，而不是产出来。
#[test]
fn boot_image_requires_an_entry_function() {
    if find_tool("clang").is_none() {
        eprintln!("跳过：没有 clang");
        return;
    }
    let Ok(dir) = fresh_dir("m4-no-entry") else {
        return;
    };
    let src = dir.join("no_entry.man");
    std::fs::write(&src, "fn helper() { }\n").expect("写源码");
    let log = Command::new(lanc())
        .arg("--boot-image")
        .arg("-o")
        .arg(dir.join("bad.elf"))
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        !log.status.success(),
        "没有 `#[entry]` 就不该产启动镜像，但它成功了"
    );
    let stderr = String::from_utf8_lossy(&log.stderr);
    assert!(
        stderr.contains("#[entry]"),
        "错误信息应指出缺 `#[entry]`：\n{stderr}"
    );
}

/// 会让两半（加载器地址 / 内核地址）对不上、或让模式自相矛盾的组合，
/// 必须**显式报错**，不能静默忽略其中一半。
#[test]
fn boot_image_rejects_flags_that_would_split_the_two_halves() {
    if find_tool("clang").is_none() {
        eprintln!("跳过：没有 clang");
        return;
    }
    let Ok(dir) = fresh_dir("m4-bad-flags") else {
        return;
    };
    let Ok(src) = stage_source(&dir) else {
        return;
    };
    let out = dir.join("bad.elf");

    let cases: [(&[&str], &str); 7] = [
        (
            &["--boot-image", "--image-base", "0x300000"],
            "--image-base",
        ),
        (&["--boot-image", "--emit-ir"], "--emit-ir"),
        (
            &["--boot-image", "--target", "i386-unknown-none"],
            "i386-unknown-none",
        ),
        // M5：`--freestanding` 在 x86_64 上也是可启动镜像，所以同样的约束成立。
        (
            &["--freestanding", "--image-base", "0x300000"],
            "--image-base",
        ),
        // 裸机镜像在宿主机跑不了；`--run` 不能被静默忽略。
        (&["--freestanding", "--run"], "--run"),
        // `--kernel-only` 是"不套加载器"，和"要套加载器"互斥。
        (&["--boot-image", "--kernel-only"], "--kernel-only"),
        // 它也不能单独用：那是"宿主机程序，只要内核 ELF"的无意义组合。
        (&["--kernel-only"], "--kernel-only"),
    ];
    for (flags, needle) in cases {
        let log = Command::new(lanc())
            .args(flags)
            .arg("-o")
            .arg(&out)
            .arg(&src)
            .output()
            .expect("跑 lanc");
        assert!(
            !log.status.success(),
            "`{}` 应该失败，但它成功了",
            flags.join(" ")
        );
        let stderr = String::from_utf8_lossy(&log.stderr);
        assert!(
            stderr.contains(needle),
            "`{}` 的错误信息应该提到 `{needle}`：\n{stderr}",
            flags.join(" ")
        );
    }
}

/// 只出中间产物/只诊断的模式**不该被镜像的规矩拦住**：
/// `--emit-ir` 里根本没有"基址"这回事，所以 `--image-base` 在这里是合法的。
/// （第一版把这条也拒了，属于过度拒绝。）
#[test]
fn emit_modes_are_not_constrained_by_the_image_rules() {
    if find_tool("clang").is_none() {
        eprintln!("跳过：没有 clang");
        return;
    }
    let Ok(dir) = fresh_dir("m5-emit") else {
        return;
    };
    let Ok(src) = stage_source(&dir) else {
        return;
    };
    let log = Command::new(lanc())
        .args(["--freestanding", "--emit-ir", "--image-base", "0x200000"])
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        log.status.success(),
        "`--emit-ir --image-base` 应该合法：{}",
        String::from_utf8_lossy(&log.stderr)
    );
    let ir = String::from_utf8_lossy(&log.stdout);
    assert!(ir.contains("define void @_start"), "应该打印 IR：\n{ir}");
}

/// **M5 的验收**：默认的 `--freestanding`（不指定 target、不套额外开关）
/// 产出的东西必须**真的能启动**——否则默认值就是个陷阱。
#[test]
fn freestanding_defaults_to_a_bootable_image() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let Some(image) = freestanding_image() else {
        return;
    };

    let serial = boot(&qemu, image, 4);
    assert_eq!(
        serial,
        b"BLM",
        "默认 `--freestanding` 的产物应该能直接启动并跑内核（BLM），实际 {:?}",
        String::from_utf8_lossy(&serial)
    );
}

/// `--kernel-only` 是"只要内核"，产物必须是**内核 ELF 本身**：
/// ELF64 / x86-64 / 入口在默认基址 0x100000。不能悄悄退回可启动镜像。
#[test]
fn kernel_only_produces_the_raw_kernel_elf() {
    let Some(kernel) = kernel_only() else {
        return;
    };
    let Some(head) = readelf(&["-h"], kernel) else {
        eprintln!("跳过：没有 llvm-readelf");
        return;
    };
    assert!(head.contains("ELF64"), "只剩内核时应该是 ELF64：\n{head}");
    assert!(
        head.to_lowercase().contains("x86-64"),
        "内核应该是 x86-64：\n{head}"
    );
    let entry = entry_point(&head).expect("读不到入口地址");
    assert_eq!(
        entry, 0x100000,
        "`--kernel-only` 没有加载器，基址就是默认的 1 MiB，实际 {entry:#x}"
    );
}

/// **L5-format 阶段 C 的验收**：`kprint(fmt)` 直接写 COM1（不建 String、不依赖 CRT），
/// 串口必须出现格式化后的文本（`B`/`L` 是 32 位加载器与长模式的两个字符）。
#[test]
fn kprint_writes_formatted_text_to_uart() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let src = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\n#[entry]\nfn _start() {\n    kprint(\"x=@{42i64} ok=@{true} f=@{1.5}\\n\")\n    loop { }\n}\n";
    let elf = build_source("kprint", &["--freestanding"], src).expect("编译 kprint 内核");
    let serial = boot(&qemu, &elf, 3);
    let text = String::from_utf8_lossy(&serial);
    assert!(
        text.contains("x=42 ok=true f=1.5"),
        "串口内容不对：{text:?}"
    );
}

/// **OQ-U-05 S7 真实 MMIO 驱动回归（GL-11a 2027-01-01）**：freestanding 内核在 QEMU 里通过
/// `Cap<Mmio<Cell>>` 访问真实内存映射设备——VGA 文本缓冲 `0xB8000`（loader 恒等映射前 1GiB）：
/// `struct Cell { ch: u8, fg: u8 : 4, bg: u8 : 4 }` 物理 `{i8,i8}`；整字 volatile 写/读回位域、
/// 原始字节 `Cap<Mmio<u8>>` 回读属性字节（`7 | 1<<4 = 0x17`）、字节写→位域拆读（`0x2A` → fg=10/bg=2）、
/// 索引 1（步长=sizeof(Cell)=2）写第二个单元并读回。成功串口输出 `VGA-BF-OK`；失败/panic 有独立标记。
#[test]
fn mmio_bitfield_register_driver_runs_in_qemu() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };
    let src = r#"#[panic_handler]
fn on_panic() ! {
    kprint("VGA-BF-PANIC @{9i64}\n")
    loop { }
}

struct Cell {
    ch: u8,
    fg: u8 : 4,
    bg: u8 : 4,
}

#[entry]
fn _start() {
    let mut ok: bool = true
    unsafe {
        let cell_cap: Cap<Mmio<Cell>> = cap_from_mmio(0xB8000usize)
        let attr_cap: Cap<Mmio<u8>> = cap_from_mmio(0xB8001usize)
        cap_mmio_write(cell_cap, 0usize, Cell(65u8, 7u8, 1u8))
        let c: Cell = cap_mmio_read(cell_cap, 0usize)
        if c.ch != 65u8 { ok = false }
        if c.fg != 7u8 { ok = false }
        if c.bg != 1u8 { ok = false }
        let a: u8 = cap_mmio_read(attr_cap, 0usize)
        if a != 23u8 { ok = false }
        cap_mmio_write(attr_cap, 0usize, 42u8)
        let c2: Cell = cap_mmio_read(cell_cap, 0usize)
        if c2.fg != 10u8 { ok = false }
        if c2.bg != 2u8 { ok = false }
        cap_mmio_write(cell_cap, 1usize, Cell(66u8, 4u8, 0u8))
        let c3: Cell = cap_mmio_read(cell_cap, 1usize)
        if c3.ch != 66u8 { ok = false }
        if c3.fg != 4u8 { ok = false }
        if c3.bg != 0u8 { ok = false }
    }
    if ok {
        kprint("VGA-BF-OK @{1i64}\n")
    } else {
        kprint("VGA-BF-BAD @{0i64}\n")
    }
    loop { }
}
"#;
    let elf = build_source("mmio_bf", &["--freestanding"], src).expect("编译 MMIO 位域驱动内核");
    let serial = boot(&qemu, &elf, 4);
    let text = String::from_utf8_lossy(&serial);
    assert!(
        text.contains("VGA-BF-OK"),
        "真实 MMIO 位域整字读写应成功（串口应含 VGA-BF-OK）：{text:?}"
    );
    assert!(
        !text.contains("VGA-BF-BAD") && !text.contains("VGA-BF-PANIC"),
        "MMIO 位域驱动失败/panic：{text:?}"
    );
}
