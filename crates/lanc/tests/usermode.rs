//! L5c-1/2a/2b 验收：**进 ring 3**、系统调用、**按页隔离（含代码页只读）**、
//! 以及「用户态崩了内核还活着并能重启它」。
//!
//! 串口期望（四轮）：
//!
//! ```text
//! BLG IDT=<16 hex>   加载器 + 自建 GDT（limit==71）+ 打出 IDT 地址当"内核页"样本
//! U3 CS=…002B SS=…0033 RIP=…    `int 0x80` 从 ring3 进来（RIP 在**用户代码页**里）
//! P RIP=…                      模式 1：`outb`（IOPL=0）→ #GP(13)
//! K                            杀掉 + 重启
//! F PF=<IDT>   E=<0x5> RIP=…   模式 2：**读**内核 IDT 页 → #PF（P|U，没 W）
//! K
//! F PF=<code>  E=<0x7> RIP=…   模式 3：**写自己的代码页** → #PF（P|W|U：代码页只读）
//! K
//! F PF=<IDT>   E=<0x7> RIP=…   模式 4：**写**内核 IDT 页 → #PF（P|W|U）
//! K
//! ```
//!
//! **为什么这是硬验收**：
//! - `U3` 里 CS==0x2B 且 QEMU `cpl=3` → 真在 ring3；
//! - `P` → 特权指令被拦；
//! - 三个 `PF` 的 `E` 值分别证明：读内核页被拒（0x5）、**写自己的代码页被拒（0x7）**、
//!   写内核页被拒（0x7）——最后这条正是 L5c-2b 早期版本缺的 P0
//!   （那时代码页是 `P|RW|U`，ring3 能改内核代码再骗 ring0 执行）；
//! - 四个 `K` → 内核每次都活着并**重启**了用户任务。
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

/// 取**所有** `label` 后面的 hex（用于多轮输出）。
fn all_hex_after(s: &str, label: &str, digits: usize) -> Vec<u64> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(pos) = s[from..].find(label) {
        let at = from + pos + label.len();
        if let Some(slice) = s.get(at..at + digits) {
            if let Ok(v) = u64::from_str_radix(slice, 16) {
                out.push(v);
            }
        }
        from = at;
    }
    out
}

/// **L5c-1/2a/2b 的验收**：ring3 跑得起来、特权指令被拦、**代码页/内核页都碰不到**、
/// 用户态崩了内核还活着并把它重启。
#[test]
fn ring3_is_isolated_by_page_and_the_kernel_restarts_the_user_task() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("ring3.man", KERNEL);
    let (serial, alive) = boot(&qemu, &elf, 6);
    let out = String::from_utf8_lossy(&serial).to_string();
    println!("--- 串口 ---\n{out}\n------------");

    // 1) 加载器 + 自建 GDT + IDT 地址
    assert!(
        out.starts_with("BLG IDT="),
        "期望 `BLG IDT=` 开头（G = sgdt 回读 limit==71），实际 {out:?}"
    );
    let idt = hex_after(&out, "IDT=", 16).expect("解析 IDT 地址");
    assert_ne!(idt, 0, "IDT 地址不该是 0");

    // 2) 四轮都在 ring3：帧里 CS == 0x2B（RPL=3）、SS == 0x33
    assert_eq!(out.matches("U3").count(), 5, "应该跑五轮：{out:?}");
    let cs = hex_after(&out, "S=  ", 16).expect("解析 CS");
    assert_eq!(cs, 0x2B, "帧里的 CS 必须是用户代码段 0x28|3 = 0x2b");
    let ss = hex_after(&out, "SS= ", 16).expect("解析 SS");
    assert_eq!(ss, 0x33, "帧里的 SS 必须是用户数据段 0x30|3 = 0x33");

    // 3) 用户代码在**独立页**里跑：`int 0x80` 的 RIP 和 `outb` 的 RIP 同页，
    //    且不在内核 `.text` 的第一页（0x200000..0x200FFF）里。
    let u3_rip = hex_after(&out, "RIP=", 16).expect("解析 U3 的 RIP");
    let gp_rip = hex_after(&out, "P RIP=", 16).expect("解析 #GP 的 RIP");
    assert_eq!(
        u3_rip & !0xFFF,
        gp_rip & !0xFFF,
        "用户代码应该在同一页里（UCODE）；RIP={u3_rip:#x} / {gp_rip:#x}"
    );
    assert!(
        (u3_rip & !0xFFF) >= 0x210000,
        "用户代码页 {:#x} 不该是内核 .text 的第一页",
        u3_rip & !0xFFF
    );

    // 4) 四个 #PF，逐个核对 CR2 与错误码
    let pfs = all_hex_after(&out, "PF=", 16);
    let ecs = all_hex_after(&out, " E= ", 16);
    assert_eq!(pfs.len(), 4, "应该有四个 #PF：{out:?}");
    assert_eq!(ecs.len(), 4, "每个 #PF 都要有错误码：{out:?}");

    // 4a) 读内核 IDT 页：present + user（0x5），没有 W（那是读）
    assert_eq!(pfs[0], idt, "第 1 个 #PF 应该是在读 IDT 页");
    assert_eq!(ecs[0], 0x5, "读 supervisor 页的错误码是 P|U = 0x5");

    // 4b) **写自己的代码页**：present + write + user（0x7）
    //     —— 这条是 P0 回归：代码页曾经是 `P|RW|U`，ring3 能改内核代码。
    let code_page = u3_rip & !0xFFF;
    assert_eq!(pfs[1], code_page, "第 2 个 #PF 应该是在写用户代码页");
    assert_eq!(
        ecs[1], 0x7,
        "写只读代码页的错误码必须是 P|W|U = 0x7（代码页不可写）"
    );
    assert_ne!(
        ecs[1] & 0x2,
        0,
        "代码页 #PF 必须带 write 位，说明是写操作被拒"
    );

    // 4c) 写内核 IDT 页：也是 P|W|U
    assert_eq!(pfs[2], idt, "第 3 个 #PF 应该是在写 IDT 页");
    assert_eq!(ecs[2], 0x7, "写 supervisor 页的错误码是 P|W|U = 0x7");

    // 4d) **跳进内核 `.text`**：取指被 supervisor 页拦下。
    //     CR2 == RIP 说明**就是取指那一条**炸的（I/D 位要有 NX 才置位，这里不断言它）；
    //     错误码没有 W 位 → 不是写造成的。
    let fetch_pf = pfs[3];
    assert!(
        !(fetch_pf & !0xFFF == code_page),
        "第 4 个 #PF 不该落在用户代码页（那是跳进内核 .text 的测试）"
    );
    assert!(
        (0x200000..0x220000).contains(&fetch_pf),
        "第 4 个 #PF 的地址 {fetch_pf:#x} 应是内核镜像里的 .text"
    );
    let fetch_rip = all_hex_after(&out, " RIP=", 16);
    let last_rip = *fetch_rip.last().expect("有 RIP");
    assert_eq!(
        fetch_pf, last_rip,
        "跳进内核 .text 时 CR2 必须等于 RIP（在取指处炸）"
    );
    assert_eq!(
        ecs[3] & 0x2,
        0,
        "取指违规不该带 write 位（说明不是写造成的）"
    );
    assert_ne!(ecs[3] & 0x5, 0, "取指违规也要是 present + user 页");

    // 5) 五个 K：内核每次都活着并重启了用户任务
    assert_eq!(out.matches('K').count(), 5, "应该杀掉并重启五次：{out:?}");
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
    unsafe { asm!("hlt") }
}

#[interrupt(13)]
fn with_code() {
    unsafe { asm!("hlt") }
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

/// 用户态 UART 驱动的内核（真·Man 文件）。
const DRIVER: &str = include_str!("fixtures/uart_driver.man");

/// **L5c-3 的验收**（规划原文那两条）：**用户态 UART 驱动** + **崩溃可重启**。
///
/// 内核通过 TSS 的 **I/O 权限位图**只授权 `0x3F8..0x3FF`；驱动在 ring3 直接 `outb`
/// 写串口（不需要 syscall），然后故意去写未授权的 COM2(`0x2F8`) → #GP → 内核杀掉并重启它。
///
/// 串口期望：`BL` + `G` + `UT` + `P` + `K` + `UT` + `P` + `K`
/// - `UT`：ring3 的驱动自己把 'U''T' 写进了串口（位图授权生效）；
/// - `P` ：碰未授权端口被 #GP 拦下（**能力边界**，不是"谁都能碰设备"）；
/// - `K` ：内核收尸并重启驱动，所以 `UT` 出现两次。
#[test]
fn user_mode_uart_driver_gets_a_port_capability_and_restarts() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu-system-x86_64");
        return;
    };

    let elf = build_image("uart_driver.man", DRIVER);
    let (serial, alive) = boot(&qemu, &elf, 6);
    let out = String::from_utf8_lossy(&serial).to_string();
    println!("--- 串口 ---\n{out}\n------------");

    // 1) 加载器 + 自建 GDT（TSS 带 I/O 位图；sgdt limit 仍是 GDT 的 71）
    assert!(out.starts_with("BLG"), "期望 `BLG` 开头，实际 {out:?}");

    // 2) 驱动在 ring3 真的写了串口：两轮各一次 "UT"
    assert_eq!(
        out.matches("UT").count(),
        2,
        "驱动应该在两轮里各写一次 'U''T'：{out:?}"
    );

    // 3) 每次崩溃都有 #GP + 重启
    assert_eq!(out.matches('P').count(), 2, "两轮各一次 #GP：{out:?}");
    assert_eq!(out.matches('K').count(), 2, "两轮各一次重启：{out:?}");

    // 4) 顺序对：先写成功（UT），再崩（P）——不是"没授权也能写"
    let first_ut = out.find("UT").expect("有 UT");
    let first_p = out.find('P').expect("有 P");
    assert!(
        first_ut < first_p,
        "应该是先 UT（写成功）后 P（越权崩）：{out:?}"
    );

    // 5) 没有三重故障
    assert!(alive, "QEMU 自己退了 = 三重故障；实际串口 {out:?}");
}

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
        unsafe { asm!("leaq l.on_panic(%rip), $0", out(reg) p) }
    }
    return p
}

fn f() {
    let a = addr(0)
    let port: u16 = 0x3F8
    unsafe { asm!("outb $0, $1", in(reg) a, in("dx") port) }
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
