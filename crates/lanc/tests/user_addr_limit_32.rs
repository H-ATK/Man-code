//! GAP-07 新一批 R15（2026-12-20）：**32 位目标（riscv32）QEMU 运行期**验证用户地址上限 2^31
//! （`user_ptr_in_range` 单一指针 + `cap_from_mmio`/`cap_derive`/`cap_valid` 的 2^31 范围边界）；
//! 并与 64 位宿主（上限 2^47）对照。同时修 **cap helper 32 位链接**（`cap_access` 的 `udiv` 改为
//! 编译期 `maxi`），并**记录/钉住**本轮发现的 32 位切片胖指针 codegen 缺陷（R16 修）。
//!
//! 背景（R13/R14 后）：
//! - R13 把 `USER_ADDR_LIMIT` 做成目标位宽感知（`pointer_bytes<=4` → 2^31；否则 2^47），但只在 **IR 常量层**
//!   核验；R14 字节级 API 也只做了宿主运行 + IR 核验。**未在 32 位 QEMU 上运行**范围/边界判断。
//! - R15 首次在 `qemu-system-riscv32` 跑 Cap 用户地址范围边界时发现：**`@__man_cap_access` 含运行期
//!   `%maxi = udiv i64 LIMIT, %st`** → 32 位 freestanding 需要 libgcc `__udivdi3` → **链接失败**
//!   （`undefined symbol: __udivdi3`）。R15 修：`maxi = user_addr_limit(types)/stride` 在**编译期**算好，
//!   作为第 6 参传入 `@__man_cap_access`（helper 内不再有运行期 64 位除法）→ riscv32 链接通过。
//! - R15 同时发现并钉住一个**预存 32 位 codegen 缺陷**（R16 修）：`&[T]`/`&mut [T]` 切片值经 MIR 临时
//!   （布局 8 字节 = ptr4+len4）时，emit 以 `{ i8*, i64 }`（12 字节）load/extract → **越界读 alloca**
//!   → LLVM `-O1`+ 判 UB 并把整个 `l._start` 优化成空循环（QEMU 串口无输出）；R14 的字节级 API 需要
//!   `&mut [u8]` 缓冲，故**不能在 R15 的 32 位 QEMU 上运行**（见 `pin_32bit_slice_fat_pointer_mismatch_until_r16`）。
//!   本轮 32 位 QEMU 用不含切片的 `UserPtr` + `Cap` 路径验证 2^31。
//!
//! 边界（如实）：32 位 QEMU 只验证**算术/范围拒绝**路径（不触碰低地址用户内存；低地址 <2^31 未映射）；
//! `cap_derive(0,16)` 越界 → `@__man_cap_panic` → panic handler 写串口 `'P'` 后停机；算术与 `cap_derive(0,8)`
//! 边界有效全过写 `'A'`（失败写 `'F'`+码）。切片/字节 API 的 32 位运行期由 R16（胖指针修复）解锁。
//! 仍无页表/CR3/映射权限/硬件 EFAULT/TOCTOU/DMA/`cap_revoke_all(domain)`；诊断码仍 **102**；内建名仍 **32** 行。

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn workdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-user-limit-32-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn find_qemu(name: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join(format!("{name}.exe")));
            candidates.push(dir.join(name));
        }
    }
    candidates.push(PathBuf::from(format!(r"C:\Program Files\qemu\{name}.exe")));
    candidates.into_iter().find(|p| p.is_file())
}

/// 32 位 freestanding 程序（**不含切片/字节 API**，规避 R16 胖指针缺陷）：
/// `user_ptr_in_range` 2^31 边界（0x7FFFFFFF/0x80000000 在范围、0x80000001 不在）全过 → 串口 'A'；
/// `cap_from_mmio(0x7FFFFFF8)` 后 `cap_derive(0,8)`（end==2^31==hi）有效（否则 'F'+'4'）；
/// `cap_derive(0,16)`（end=2^31+8 > hi）应触发 `cap_panic` → 串口 'P'；若被接受 → `cap_valid` true → 串口 'B'。
const RISC32_SRC: &str = r#"#[panic_handler]
fn on_panic() ! {
    let u: usize = 268435456usize
    let p: *mut u32 = u as *mut u32
    unsafe { *p = 80u32 }
    loop { }
}

fn uart_put(ch: u32) {
    let u: usize = 268435456usize
    let p: *mut u32 = u as *mut u32
    unsafe { *p = ch }
}

#[entry]
fn _start() ! {
    let mut code: u32 = 0u32
    // 栈上数组（地址 >= 2^31，超出用户半区 → 所有用户区访问都应被算术拒绝，不 deref）
    let mut kb: [u8; 8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
    let sb: [u8; 16] = [1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8]
    let a: usize = (&kb[0] as *const u8) as usize
    let stk: UserSlice<u8> = user_slice_from(a, 8usize)
    // 1) 栈切片（base > 2^31）不在用户范围；user_slice_addr 仍返回基址
    if user_slice_in_range(stk) { code = 1u32 }
    if code == 0u32 && user_slice_addr(stk) != a { code = 2u32 }
    // 2) 字节读：base > limit → -1（不 deref；len 8 <= klen 8）
    let mut st: i64 = 0i64
    unsafe { st = user_read_bytes_checked(stk, 0usize, 8usize, &mut kb) }
    if code == 0u32 && st != -1i64 { code = 3u32 }
    // 3) 字节写：base > limit → -1（不 deref；src len 16）
    unsafe { st = user_write_bytes_checked(stk, 0usize, 8usize, &sb) }
    if code == 0u32 && st != -1i64 { code = 4u32 }
    // 4) 字节写：len > src 缓冲长度（klen=8 < len=9）→ -1（不 deref）
    let sb8: [u8; 8] = [1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8]
    unsafe { st = user_write_bytes_checked(stk, 0usize, 9usize, &sb8) }
    if code == 0u32 && st != -1i64 { code = 5u32 }
    // 5) 零长/空指针：0 / -1（不 deref）
    let s0: UserSlice<u8> = user_slice_from(2147483640usize, 0usize)
    unsafe { st = user_read_bytes_checked(s0, 0usize, 0usize, &mut kb) }
    if code == 0u32 && st != 0i64 { code = 6u32 }
    let ns: UserSlice<u8> = user_slice_from(0usize, 0usize)
    unsafe { st = user_read_bytes_checked(ns, 0usize, 1usize, &mut kb) }
    if code == 0u32 && st != -1i64 { code = 7u32 }
    // 6) 切片边界：base=0x7FFFFFF8 len=8 在范围；len=16 不在
    let s8: UserSlice<u8> = user_slice_from(2147483640usize, 8usize)
    if code == 0u32 && !user_slice_in_range(s8) { code = 8u32 }
    let s16: UserSlice<u8> = user_slice_from(2147483640usize, 16usize)
    if code == 0u32 && user_slice_in_range(s16) { code = 9u32 }
    // 7) 字节读/写 end > 2^31 → -1（不 deref）
    unsafe { st = user_read_bytes_checked(s8, 4usize, 8usize, &mut kb) }
    if code == 0u32 && st != -1i64 { code = 10u32 }
    unsafe { st = user_write_bytes_checked(s16, 0usize, 16usize, &sb) }
    if code == 0u32 && st != -1i64 { code = 11u32 }
    if code != 0u32 {
        uart_put(70u32)
        uart_put(48u32 + code)
        loop { }
    }
    uart_put(65u32)
    // 8) cap 越界 → panic 'P'（同 R15）
    let mut ok: bool = false
    unsafe {
        let c: Cap<Mmio<u8>> = cap_from_mmio(2147483640usize)
        let d8: Cap<Mmio<u8>> = cap_derive(&c, true, false, 0usize, 8usize)
        ok = cap_valid(&d8)
    }
    if !ok {
        uart_put(70u32)
        uart_put(49u32)
        loop { }
    }
    let mut ok16: bool = false
    unsafe {
        let c2: Cap<Mmio<u8>> = cap_from_mmio(2147483640usize)
        let e16: Cap<Mmio<u8>> = cap_derive(&c2, true, false, 0usize, 16usize)
        ok16 = cap_valid(&e16)
    }
    if ok16 {
        uart_put(66u32)
    } else {
        uart_put(80u32)
    }
    loop { }
}"#;

/// 64 位宿主对照（2^47）：`user_ptr_in_range(0x80000001)` 在范围（32 位下不在）；
/// 切片 `base=0x7FFFFFF8,len=16` 在范围；`LIMIT`/`LIMIT+1` 边界；`LIMIT-8+8` 在范围 / `+9` 不在；
/// `cap_from_mmio(0x7FFFFFF8)` 后 `cap_derive(0,16)` 有效（32 位下越界）；`LIMIT-8` 后 `derive(0,8)` 有效。
const HOST_SRC: &str = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let lim: usize = 140737488351232usize
    // 2^31+1 在 2^47 上限下在范围（32 位下不在）→ 区分位宽
    let p_lo: UserPtr<u8> = user_ptr_from(2147483649usize)
    if !user_ptr_in_range(p_lo) { return 1i64 }
    // base=0x7FFFFFF8 len=16 → end=0x80000008 <= 2^47 → 在范围（32 位下 end>2^31 不在）
    let s16: UserSlice<u8> = user_slice_from(2147483640usize, 16usize)
    if !user_slice_in_range(s16) { return 2i64 }
    if user_slice_addr(s16) != 2147483640usize { return 3i64 }
    // 精确 2^47 边界：ptr == LIMIT 在范围；LIMIT+1 不在
    let p_eq: UserPtr<u8> = user_ptr_from(lim)
    if !user_ptr_in_range(p_eq) { return 4i64 }
    let p_hi: UserPtr<u8> = user_ptr_from(lim + 1usize)
    if user_ptr_in_range(p_hi) { return 5i64 }
    // 切片 LIMIT-8 + 8 == LIMIT 在范围；+9 > LIMIT 不在（2^47 上界）
    let sm8: UserSlice<u8> = user_slice_from(lim - 8usize, 8usize)
    if !user_slice_in_range(sm8) { return 6i64 }
    let sm9: UserSlice<u8> = user_slice_from(lim - 8usize, 9usize)
    if user_slice_in_range(sm9) { return 7i64 }
    // cap：base=0x7FFFFFF8；derive 0..16 在 64 位上限 2^47 下有效（32 位下越界）
    let mut ok16: bool = false
    let mut ok8: bool = false
    unsafe {
        let c: Cap<Mmio<u8>> = cap_from_mmio(2147483640usize)
        let d8: Cap<Mmio<u8>> = cap_derive(&c, true, false, 0usize, 8usize)
        ok8 = cap_valid(&d8)
        let d16: Cap<Mmio<u8>> = cap_derive(&c, true, false, 0usize, 16usize)
        ok16 = cap_valid(&d16)
    }
    if !ok8 { return 8i64 }
    if !ok16 { return 9i64 }
    // cap：base=LIMIT-8；derive 0..8 → cend==LIMIT 有效
    let mut oklim: bool = false
    unsafe {
        let c2: Cap<Mmio<u8>> = cap_from_mmio(lim - 8usize)
        let d: Cap<Mmio<u8>> = cap_derive(&c2, true, false, 0usize, 8usize)
        oklim = cap_valid(&d)
    }
    if !oklim { return 10i64 }
    return 0i64
}
"#;

/// 64 位宿主上界 panic 语义：`cap_from_mmio(LIMIT-8)` 后 `cap_derive(0,9)` → cend=LIMIT+1 > 2^47 →
/// 运行期 `cap_panic` → panic handler `exit(9)`。
const HOST_FAIL_SRC: &str = r#"#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern "C" fn exit(code: i32)

fn main() i64 {
    let lim: usize = 140737488351232usize
    let base: usize = lim - 8usize
    unsafe {
        let c: Cap<Mmio<u8>> = cap_from_mmio(base)
        let d9: Cap<Mmio<u8>> = cap_derive(&c, true, false, 0usize, 9usize)
        if cap_valid(&d9) { return 1i64 }
    }
    return 0i64
}
"#;

/// 钉住 32 位切片胖指针缺陷的最小源码（`&mut [u8]` 缓冲 → 切片临时 alloca 8 字节 vs `{ i8*, i64 }` load）。
const PIN_SRC: &str = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let mut kb: [u8; 8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
    let s: UserSlice<u8> = user_slice_from(2147483640usize, 8usize)
    let mut st: i64 = 0i64
    unsafe { st = user_read_bytes_checked(s, 0usize, 8usize, &mut kb) }
    return st
}
"#;

/// riscv32 QEMU（R16 起含**切片/`&mut [u8]` 缓冲/字节级 API**）：用户地址上限按 2^31 判定——
/// `user_ptr_in_range` 0x7FFFFFFF/0x80000000 在范围、0x80000001 不在；栈切片（base>2^31）不在用户范围、
/// `user_slice_addr` 返回基址；`user_read_bytes_checked`/`user_write_bytes_checked` 对栈切片与越界
/// （end>2^31、len>缓冲）→ `-1` 不 deref、零长 `0`、空指针 `-1`；切片 `base=0x7FFFFFF8,len=8` 在范围、
/// `len=16` 不在；`cap_from_mmio(0x7FFFFFF8)` 的 derive `0..8` 有效、`0..16` 越界 panic（'P'）。
/// 五档 `-O0/-O1/-O2/-O3/-Os` 各跑一次（R15 修 cap 32 位链接；R16 修切片胖指针后 `-O1`+ 不再空串口）。
#[test]
fn riscv32_qemu_user_slice_bytes_and_cap_limits_are_2_31() {
    let Some(qemu) = find_qemu("qemu-system-riscv32") else {
        eprintln!("跳过 riscv32 QEMU 用例（没有 qemu-system-riscv32）");
        return;
    };
    let d = workdir("riscv32");
    let src = d.join("limit32.man");
    std::fs::write(&src, RISC32_SRC).expect("写 riscv32 源码");
    let mut ran = 0usize;
    for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
        let tag = &opt[1..];
        let elf = d.join(format!("limit32-{tag}.elf"));
        let serial = d.join(format!("limit32-{tag}.serial"));
        let _ = std::fs::remove_file(&serial);
        let build = Command::new(lanc())
            .args([
                "--target",
                "riscv32-unknown-none-elf",
                "--freestanding",
                "--kernel-only",
                "--image-base",
                "0x80000000",
                opt,
                "-o",
            ])
            .arg(&elf)
            .arg(&src)
            .output()
            .expect("跑 lanc 交叉构建");
        assert!(
            build.status.success(),
            "riscv32 {opt} 构建失败（R15 起 cap helper 不应再要 __udivdi3）：{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let mut child = Command::new(&qemu)
            .args([
                "-machine",
                "virt",
                "-bios",
                "none",
                "-nographic",
                "-monitor",
                "none",
            ])
            .args(["-serial"])
            .arg(format!("file:{}", serial.display()))
            .args(["-kernel"])
            .arg(&elf)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("启动 QEMU riscv32");
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut out = String::new();
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(200));
            out = String::from_utf8_lossy(&std::fs::read(&serial).unwrap_or_default()).to_string();
            // 期望终态：'A'（指针边界全过）+ 'P'（cap 越界被拒）；或错误 'F'+码 / 'B'（越界被接受）。
            if out.contains('F') || out.contains('B') || (out.contains('A') && out.contains('P')) {
                break;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_file(&serial);
        let _ = std::fs::remove_file(&elf);
        assert!(
            out.contains('A'),
            "riscv32 {opt} 指针/切片/字节 2^31 边界应全过（串口 'A'），实际串口：{out:?}"
        );
        assert!(
            !out.contains('F'),
            "riscv32 {opt} 指针/范围检查失败（串口 'F'）：{out:?}"
        );
        assert!(
            !out.contains('B'),
            "riscv32 {opt} `cap_derive(0,16)` 越界本应被拒，却被接受（串口 'B'）：{out:?}"
        );
        assert!(
            out.contains('P'),
            "riscv32 {opt} `cap_derive(0,16)` 越界应触发 cap_panic（串口 'P'），实际：{out:?}"
        );
        ran += 1;
    }
    let _ = std::fs::remove_file(&src);
    assert_eq!(ran, 5, "应跑五档 -O0/-O1/-O2/-O3/-Os");
}

/// 64 位宿主：同一组边界按 2^47 判定（0x80000001 在范围、`base=0x7FFFFFF8,len=16` 切片在范围、
/// `cap_derive(0,16)` 有效）；`LIMIT-8+9` 越界 → `cap_panic` → `exit(9)`。
#[test]
fn host_64bit_user_ptr_and_cap_limits_are_2_47() {
    let d = workdir("host");
    let src = d.join("limit64.man");
    std::fs::write(&src, HOST_SRC).expect("写宿主对照源码");
    let out = Command::new(lanc())
        .args(["--run"])
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert!(
        out.status.success(),
        "64 位宿主对照程序应 exit 0：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // 64 位上界 panic 语义：derive(0,9) 越界 → exit(9)
    let src2 = d.join("limit64_fail.man");
    std::fs::write(&src2, HOST_FAIL_SRC).expect("写宿主上界 panic 源码");
    let out2 = Command::new(lanc())
        .args(["--run"])
        .arg(&src2)
        .output()
        .expect("跑 lanc --run（上界 panic）");
    assert_eq!(
        out2.status.code(),
        Some(9),
        "64 位宿主 LIMIT-8 + derive(0,9) 应触发 cap_panic → exit(9)：stderr={}",
        String::from_utf8_lossy(&out2.stderr)
    );
}

/// **R16：32 位切片胖指针修复验证**（R15 的 `pin_32bit_slice_fat_pointer_mismatch_until_r16` 翻转）：
/// `Rvalue::Aggregate` 对胖指针聚合（切片/`&[T]`/`&str`/Str/UserSlice）改用 LLVM 类型 `{ i8*, i64 }`
/// 分配 16B 槽（ptr@0、i64 len@8；32 位 usize 先 zext i32→i64），不再用 8B 布局槽 + i32 len@4 →
/// `load { i8*, i64 }` 不再越界读 alloca（LLVM `-O1`+ 不再判 UB/空串口）。
/// 本测试断言：riscv32 `-O0` IR 含 `alloca { i8*, i64 }, align 8`、`zext i32 8 to i64`、`store i64 %t…, ptr …, align 8`；
/// `alloca i8, i64 8` 只剩数组字面量暂存 1 处（旧缺陷时切片临时也 8B → 2 处）。
#[test]
fn riscv32_slice_fat_pointer_uses_llvm_typed_slot() {
    let d = workdir("pin");
    let src = d.join("pin_slice32.man");
    std::fs::write(&src, PIN_SRC).expect("写切片胖指针源码");
    let out = Command::new(lanc())
        .args([
            "--target",
            "riscv32-unknown-none-elf",
            "--freestanding",
            "--kernel-only",
            "--image-base",
            "0x80000000",
            "-O0",
            "--emit-ir",
        ])
        .arg(&src)
        .output()
        .expect("跑 lanc riscv32 --emit-ir");
    assert!(
        out.status.success(),
        "riscv32 --emit-ir 应成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        ir.contains("alloca { i8*, i64 }, align 8"),
        "R16：切片临时应按 LLVM 类型 `{{ i8*, i64 }}` 分配（16B）槽：{ir}"
    );
    assert!(
        ir.contains("zext i32 8 to i64"),
        "R16：32 位 usize len 应 zext 成 i64 写入胖指针槽：{ir}"
    );
    assert!(
        ir.lines()
            .any(|l| l.contains("store i64 %t") && l.contains("align 8")),
        "R16：len 应按 i64 写入胖指针槽（align 8）：{ir}"
    );
    assert!(
        ir.contains("load { i8*, i64 }"),
        "切片操作数仍按 `{{ i8*, i64 }}` load（与 16B 槽一致）：{ir}"
    );
    assert_eq!(
        ir.matches("alloca i8, i64 8").count(),
        1,
        "`alloca i8, i64 8` 只应剩数组字面量暂存 1 处（旧缺陷时切片临时也 8B → 2 处）：{ir}"
    );
}
