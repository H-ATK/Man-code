//! L5c-1/2a/2b 验收：**进 ring 3**、系统调用、**按页隔离**、以及「用户态崩了内核还活着并能重启它」。
//!
//! 串口期望（两轮）：
//!
//! ```text
//! BLG IDT=<16 hex>   加载器 + 自建 GDT（limit==71）+ 把 IDT 地址打出来当"内核页"样本
//! U3 CS=…002B SS=…0033 RIP=…    第 1 轮：`int 0x80` 从 ring3 进来
//! P RIP=…                       第 1 轮：`outb`（IOPL=0）→ #GP(13)
//! K                             内核杀掉用户任务
//! U3 CS=…002B SS=…0033 RIP=…    第 2 轮：内核把它**重新拉起**
//! F PF=<IDT 地址> RIP=…         第 2 轮：读内核 IDT 页 → #PF(14)，CR2 就是那个地址
//! K                             再杀一次，然后停
//! ```
//!
//! **为什么这是硬验收**：
//! - `U3` 里 CS==0x2B 且 QEMU `cpl=3` → 真在 ring3，不是假装；
//! - `P` 说明特权指令被拦；`F` 的 `PF` 与 `IDT` 完全一致说明 **ring3 碰不到内核页**
//!   （L5c-1 那版整页放行，读得到；现在是 4KiB 精确授权）；
//! - 两个 `K` 说明内核不但活着，还**把用户任务重启了一次**（"驱动崩溃可重启"的骨架）。
//!
//! 内核源码在 `tests/fixtures/ring3.man`（它是**真的 Man 代码**，不是字符串拼的）。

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

/// 内核源码（真·Man 文件）。
const KERNEL: &str = include_str!("fixtures/ring3.man");

fn build_image(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("lanc-usermode");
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

/// QEMU 测试必须串行：并行启动会互相抢资源。
static QEMU_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 返回（串口字节, 进程是否还活着）。`-no-reboot` 下三重故障会让 QEMU 自己退出。
fn boot(qemu: &Path, elf: &Path, seconds: u64) -> (Vec<u8>, bool) {
    let _guard = QEMU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join("lanc-usermode");
    let serial = dir.join("serial-ring3.txt");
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

fn hex_after(s: &str, label: &str, digits: usize) -> Option<u64> {
    let at = s.find(label)? + label.len();
    let slice = s.get(at..at + digits)?;
    u64::from_str_radix(slice, 16).ok()
}

/// **L5c-1/2a/2b 的验收**：ring3 跑得起来、特权指令被拦、**内核页碰不到**、
/// 用户态崩了内核还活着并把它重启一次。
#[test]
fn ring3_is_isolated_and_the_kernel_restarts_the_user_task() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("ring3.man", KERNEL);
    let (serial, alive) = boot(&qemu, &elf, 4);
    let out = String::from_utf8_lossy(&serial).to_string();

    // 1) 加载器 + 自建 GDT + IDT 地址
    assert!(
        out.starts_with("BLG IDT="),
        "期望 `BLG IDT=` 开头（G = sgdt 回读 limit==71），实际 {out:?}"
    );
    let idt = hex_after(&out, "IDT=", 16).expect("解析 IDT 地址");
    assert_ne!(idt, 0, "IDT 地址不该是 0");

    // 2) 两轮都在 ring3：帧里 CS == 0x2B（RPL=3）、SS == 0x33
    assert_eq!(out.matches("U3").count(), 2, "应该跑两轮：{out:?}");
    let cs = hex_after(&out, "S=  ", 16).expect("解析 CS");
    assert_eq!(cs, 0x2B, "帧里的 CS 必须是用户代码段 0x28|3 = 0x2b");
    let ss = hex_after(&out, "SS= ", 16).expect("解析 SS");
    assert_eq!(ss, 0x33, "帧里的 SS 必须是用户数据段 0x30|3 = 0x33");

    // 3) 第 1 轮：特权指令 `outb` 触发 #GP
    let gp_rip = hex_after(&out, "P RIP=", 16).expect("解析 #GP 的 RIP");
    assert!(
        (0x200000..0x220000).contains(&gp_rip),
        "#GP 的 RIP {gp_rip:#x} 应落在内核代码段里"
    );

    // 4) 第 2 轮：读内核 IDT 页 → #PF，且 **CR2 就是那个 IDT 地址**
    let pf = hex_after(&out, "PF=", 16).expect("解析 #PF 的 CR2");
    assert_eq!(
        pf, idt,
        "用户态碰的必须正是内核 IDT 页（PF={pf:#x}，IDT={idt:#x}）——\
         相等才说明 ring3 真的读不到内核页"
    );

    // 5) 两个 K：内核杀一次、重启一次，最后还活着
    assert_eq!(out.matches('K').count(), 2, "应该杀掉并重启各一次：{out:?}");
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {out:?}");
}

/// 带错误码的向量（#DF/#GP/#PF…）桩必须：帧指针跳过错误码、返回前把错误码弹掉。
/// 这条锁 IR 形状，不用跑 QEMU。
#[test]
fn error_code_vectors_have_a_shifted_frame_and_pop_the_error_code() {
    let dir = std::env::temp_dir().join("lanc-usermode");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("ec.man");
    std::fs::write(
        &src,
        r#"
#[panic_handler]
fn on_panic() ! { loop { } }

#[interrupt(0)]
fn no_code() {
    asm!("hlt")
}

#[interrupt(13)]
fn with_code() {
    asm!("hlt")
}
"#,
    )
    .unwrap();
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let ir = String::from_utf8_lossy(&out.stdout);
    assert!(
        ir.contains("leaq 80(%rbp), %rdi"),
        "#DE（无错误码）帧偏移应该是 80：\n{ir}"
    );
    assert!(
        ir.contains("leaq 88(%rbp), %rdi"),
        "#GP（有错误码）帧偏移应该是 88：\n{ir}"
    );
    assert!(
        ir.contains("addq $$8, %rsp"),
        "#GP 返回前要把错误码弹掉：\n{ir}"
    );
}

/// 回归：`asm!(..., out(reg) p)` 出现在**块尾**（如 `if` 分支最后一个语句）时，
/// 必须按语句降级。曾经被降成右值、输出静默丢掉 → llvm-as 报
/// "invalid operand in inline asm"（模板里的 `$0` 悬空）。
#[test]
fn asm_with_output_in_a_block_tail_keeps_its_output_operand() {
    let dir = std::env::temp_dir().join("lanc-usermode");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("asm_tail.man");
    std::fs::write(
        &src,
        r#"
#[panic_handler]
fn on_panic() ! { loop { } }

fn addr(which: usize) usize {
    let mut p: usize = 0
    if which == 0 {
        asm!("leaq l.on_panic(%rip), $0", out(reg) p)
    }
    return p
}

fn f() {
    let a = addr(0)
    let port: u16 = 0x3F8
    asm!("outb $0, $1", in(reg) a, in("dx") port)
}
"#,
    )
    .unwrap();
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let ir = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "块尾带输出的 asm 必须能过 llvm-as：{err}\n{ir}"
    );
    assert!(
        ir.contains("=r") || ir.contains("=\"="),
        "输出操作数必须出现在约束里：\n{ir}"
    );
}
