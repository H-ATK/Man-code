//! GAP-03 证据：原子内存序的 **IR 映射** 与 **x86-64 指令落地**。
//!
//! 13 章 §13.3.4 的原子序表曾被写错（`Release`→`sfence`、`Acquire`→`lfence`）；
//! 这里把"表里写的"变成可执行证据：
//!
//! | Man `order` | LLVM IR | x86-64（-O2，LLVM 23） |
//! |---|---|---|
//! | 0 Relaxed | `monotonic` | 普通 `mov`；`fence(0)` 无指令 |
//! | 1 Acquire | `acquire` | 普通 `mov`（TSO 已保证）；`fence` 只有编译器屏障 `#MEMBARRIER` |
//! | 2 Release | `release` | 普通 `mov`；`fence` 只有编译器屏障 |
//! | 3 AcqRel | `acq_rel` | RMW 用 `lock xadd`；`fence` 只有编译器屏障 |
//! | 4 SeqCst | `seq_cst` | RMW 用 `lock`；`fence` 是完整屏障（`lock orl $0,(%rsp)` 或 `mfence`） |
//!
//! 关键回归：**x86 上不得出现 `lfence`/`sfence`**（旧表的错误）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn source(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-atomics-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("建临时目录");
    let path = dir.join(name);
    std::fs::write(&path, text).expect("写源码");
    path
}

/// 从 IR/asm 里切出某个符号的 body：从 `@name(` / `\nname:` 到下一个 `}` / `# -- End function`。
fn body<'a>(text: &'a str, name: &str) -> &'a str {
    let at = text
        .find(&format!("@{name}("))
        .or_else(|| text.find(&format!("\n{name}:")))
        .unwrap_or_else(|| panic!("找不到符号 {name}：\n{text}"));
    let end = text[at..]
        .find("\n}")
        .or_else(|| text[at..].find("# -- End function"))
        .map(|i| at + i)
        .unwrap_or(text.len());
    &text[at..end]
}

/// 订单探针：每个 order 一个函数，外加 load/store/rmw/cmpxchg 各一条。
const PROBE: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

static mut A: AtomicU32 = 0

#[no_mangle]
fn ld0() u32 { unsafe { return atomic_load_u32(A, 0u32) } }
#[no_mangle]
fn ld1() u32 { unsafe { return atomic_load_u32(A, 1u32) } }
#[no_mangle]
fn st2(v: u32) { unsafe { atomic_store_u32(A, v, 2u32) } }
#[no_mangle]
fn rmw3(v: u32) u32 { unsafe { return atomic_fetch_add_u32(A, v, 3u32) } }
#[no_mangle]
fn cmpx(e: u32, n: u32) u32 { unsafe { return atomic_cmpxchg_u32(A, e, n, 4u32) } }
#[no_mangle]
fn f0() { unsafe { fence(0u32) } }
#[no_mangle]
fn f1() { unsafe { fence(1u32) } }
#[no_mangle]
fn f2() { unsafe { fence(2u32) } }
#[no_mangle]
fn f3() { unsafe { fence(3u32) } }
#[no_mangle]
fn f4() { unsafe { fence(4u32) } }
"#;

/// 13 章原子序表 ↔ LLVM IR（含 cmpxchg 的 success/failure 两个序）。
#[test]
fn atomic_orders_have_ir_evidence() {
    let src = source("ir_orders.man", PROBE);
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "--emit-ir 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout).to_string();

    assert!(body(&ir, "ld0").contains("monotonic"), "Relaxed load：{ir}");
    assert!(body(&ir, "ld1").contains(" acquire"), "Acquire load：{ir}");
    assert!(
        body(&ir, "st2").contains("store atomic") && body(&ir, "st2").contains(" release"),
        "Release store：{ir}"
    );
    assert!(
        body(&ir, "rmw3").contains("acq_rel"),
        "AcqRel 的 atomicrmw：{ir}"
    );
    let cmpx = body(&ir, "cmpx");
    assert!(
        cmpx.contains("cmpxchg") && cmpx.contains("seq_cst seq_cst"),
        "SeqCst cmpxchg 的成功/失败序：{ir}"
    );

    // fence(0) 是 no-op；其余四个 order 各自映射。
    assert!(
        !body(&ir, "f0").contains("fence"),
        "fence(0) 不应有指令：{ir}"
    );
    assert!(body(&ir, "f1").contains("fence acquire"), "{ir}");
    assert!(body(&ir, "f2").contains("fence release"), "{ir}");
    assert!(body(&ir, "f3").contains("fence acq_rel"), "{ir}");
    assert!(body(&ir, "f4").contains("fence seq_cst"), "{ir}");
}

/// 同一组序在 x86-64 上落成什么指令：TSO 下 acquire/release 是普通 `mov`，
/// seq_cst 才是完整屏障；**不得出现 `lfence`/`sfence`**（13 章旧表的错误）。
#[test]
fn atomic_orders_lower_to_x86_tso_instructions() {
    let src = source("asm_orders.man", PROBE);
    let asm_path =
        std::env::temp_dir().join(format!("lanc-atomics-{}/asm_orders.s", std::process::id()));
    let _ = std::fs::remove_file(&asm_path);
    let out = Command::new(lanc())
        .args(["--emit-asm", "-O2", "-o"])
        .arg(&asm_path)
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-asm");
    assert!(
        out.status.success(),
        "--emit-asm 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let asm = std::fs::read_to_string(&asm_path).expect("读 .s");

    // 旧表的两个错误：x86 不得用 lfence/sfence 实现 acquire/release。
    assert!(
        !asm.contains("lfence") && !asm.contains("sfence"),
        "x86-64 上不应出现 lfence/sfence：\n{asm}"
    );

    let ld1 = body(&asm, "ld1");
    assert!(
        ld1.contains("movl") && !ld1.contains("lock"),
        "acquire load 应是普通 mov：\n{ld1}"
    );
    let st2 = body(&asm, "st2");
    assert!(
        st2.contains("movl") && !st2.contains("lock"),
        "release store 应是普通 mov：\n{st2}"
    );

    let rmw3 = body(&asm, "rmw3");
    assert!(
        rmw3.contains("lock") && rmw3.contains("xadd"),
        "acq_rel fetch_add 应是 lock xadd：\n{rmw3}"
    );
    let cmpx = body(&asm, "cmpx");
    assert!(
        cmpx.contains("lock") && cmpx.contains("cmpxchg"),
        "seq_cst cmpxchg 应是 lock cmpxchg：\n{cmpx}"
    );

    // fence(0) 无指令；acquire/release/acq_rel 只有编译器屏障注释；
    // seq_cst 是完整屏障（LLVM 用 `lock or` 代替 mfence，两者等价）。
    assert!(
        !body(&asm, "f0").contains("lock"),
        "fence(0) 不应有指令：\n{asm}"
    );
    for name in ["f1", "f2", "f3"] {
        let b = body(&asm, name);
        assert!(
            !b.contains("lock") && !b.contains("mfence"),
            "{name} 在 x86 上只应有编译器屏障：\n{b}"
        );
        assert!(
            b.contains("#MEMBARRIER"),
            "{name} 应有编译器屏障标记：\n{b}"
        );
    }
    let f4 = body(&asm, "f4");
    assert!(
        f4.contains("lock") || f4.contains("mfence"),
        "fence(4) 必须是完整屏障：\n{f4}"
    );
}

/// 23 章 R-09：原子指针对齐检查。
/// - 直接传已对齐的静态全局（编译器保证对齐）→ **不**生成运行时检查（性能零成本）；
/// - 传任意指针 → 生成 `ptr & (align-1) != 0 → panic` 检查。
#[test]
fn atomic_alignment_is_checked_only_for_pointer_arguments() {
    let src = source(
        "align_check.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

static mut A: AtomicU64 = 0

#[no_mangle]
fn direct() u64 {
    unsafe { return atomic_load_u64(A, 0u32) }
}

#[no_mangle]
fn via_ptr(p: *mut AtomicU64) u64 {
    unsafe { return atomic_load_u64(p, 0u32) }
}
"#,
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "--emit-ir 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout).to_string();

    let direct = body(&ir, "direct");
    assert!(
        direct.contains("load atomic") && !direct.contains("and i64"),
        "静态全局的原子访问不应有运行时对齐检查：\n{direct}"
    );
    let via_ptr = body(&ir, "via_ptr");
    assert!(
        via_ptr.contains("and i64") && via_ptr.contains("icmp eq") && via_ptr.contains("@l.panic"),
        "任意指针的原子访问必须有对齐检查（不对齐 → panic）：\n{via_ptr}"
    );
}

/// 23 章 A-04 / BAR-2：**Man MIR DCE 不能删掉原子/volatile 操作**——即使结果没人用。
#[test]
fn dce_keeps_atomic_and_volatile_operations() {
    let src = source(
        "dce_atomic.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

static mut A: AtomicU64 = 0

#[no_mangle]
fn f() {
    let mut v: Volatile<u32> = volatile_new(0u32)
    unsafe {
        volatile_write(v, 5u32)
        let r = volatile_read(v)
        let _ = r
        atomic_store_u64(A, 1u64, 0u32)
        let x = atomic_fetch_add_u64(A, 1u64, 0u32)
        let _ = x
        fence(4u32)
    }
}
"#,
    );
    let out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "--emit-ir 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout).to_string();
    let f = body(&ir, "f");
    assert!(f.contains("store volatile"), "volatile store 被删了：\n{f}");
    assert!(f.contains("load volatile"), "volatile load 被删了：\n{f}");
    assert!(f.contains("store atomic"), "atomic store 被删了：\n{f}");
    assert!(f.contains("atomicrmw add"), "atomicrmw 被删了：\n{f}");
    assert!(f.contains("fence seq_cst"), "fence 被删了：\n{f}");
}

/// B5-R21（GAP-07 缺陷修复）：**`volatile_read` 读裸局部 `Volatile<T>` 时初值不得被 DCE 删除**。
///
/// 旧 DCE 把 `VolatileRead { place }` 误按 `mark_place_write` 标记——对**裸局部**不标读 →
/// `let vv: Volatile<u32> = volatile_new(7u32); volatile_read(vv)` 的初值赋值被删 → 读到 0/未初始化；
/// 带投影（`*p`/`p.x`）因 `mark_place_write` 对非空投影标基址读而幸免。修复：DCE 按读标记（基址+下标局部）。
/// 正例：`new(7)`→read=7（exit 7）；`new(0)`+`volatile_write(vv,9)`→read=9（exit 9）；IR 保留 `store i32 7`
/// 与 `load volatile`（旧行为下 IR 无初值 store 且 exit 0，本测试会失败）。
#[test]
fn volatile_read_local_initial_value_survives_dce() {
    let src = source(
        "volatile_read_local.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let vv: Volatile<u32> = volatile_new(7u32)
    let mut x: u32 = 0u32
    unsafe {
        x = volatile_read(vv)
    }
    return x as i64
}
"#,
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert_eq!(
        out.status.code(),
        Some(7),
        "volatile_read 裸局部初值应为 7：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir_out = Command::new(lanc())
        .arg("--emit-ir")
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        ir_out.status.success(),
        "--emit-ir 失败：{}",
        String::from_utf8_lossy(&ir_out.stderr)
    );
    let ir = String::from_utf8_lossy(&ir_out.stdout).to_string();
    let m = body(&ir, "main");
    assert!(
        m.contains("store i32 7"),
        "volatile_new(7) 初值 store 被 DCE 删了：\n{m}"
    );
    assert!(m.contains("load volatile"), "volatile load 被删了：\n{m}");

    // 写后读：volatile_write 的 store 保留、volatile_read 读到 9。
    let src2 = source(
        "volatile_rw_local.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

fn main() i64 {
    let mut vv: Volatile<u32> = volatile_new(0u32)
    let mut x: u32 = 0u32
    unsafe {
        volatile_write(vv, 9u32)
        x = volatile_read(vv)
    }
    return x as i64
}
"#,
    );
    let out2 = Command::new(lanc())
        .arg("--run")
        .arg(&src2)
        .output()
        .expect("跑 lanc --run");
    assert_eq!(
        out2.status.code(),
        Some(9),
        "volatile 写 9 后读应得 9：{}",
        String::from_utf8_lossy(&out2.stderr)
    );
}

/// 第 163 轮（GAP-03 证据）：原子序在 **aarch64 / riscv64** 上的指令落点。
///
/// x86 TSO 证据见 `atomic_orders_lower_to_x86_tso_instructions`；13/23 章要求
/// "x86/ARM 差异"有 IR/指令证据，不能只测 x86。同一个源：
/// - aarch64：relaxed load=`ldr` / acquire=`ldar`；relaxed store=`str` / release=`stlr`；
///   RMW=`ldaxr`+`stlxr`；seq_cst fence=`dmb ish`；
/// - riscv64：relaxed=`lw`/`sw`（无 fence）；acquire/release 前后有 `fence`；
///   RMW=`amoadd.w.aqrl`；cmpxchg=`lr.w.aqrl`+`sc.w.rl`；seq_cst fence=`fence rw, rw`。
#[test]
fn atomic_orders_lower_to_arm_and_riscv_instructions() {
    let src = source(
        "atomics_xarch.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
static mut A: AtomicU32 = 0
fn ld0() u32 {
    unsafe { return atomic_load_u32(A, 0u32) }
}
fn ld4() u32 {
    unsafe { return atomic_load_u32(A, 4u32) }
}
fn st0(v: u32) {
    unsafe { atomic_store_u32(A, v, 0u32) }
}
fn st4(v: u32) {
    unsafe { atomic_store_u32(A, v, 4u32) }
}
fn rmw4(v: u32) u32 {
    unsafe { return atomic_fetch_add_u32(A, v, 4u32) }
}
fn cmpx4(e: u32, n: u32) u32 {
    unsafe { return atomic_cmpxchg_u32(A, e, n, 4u32) }
}
fn f4() {
    unsafe { fence(4u32) }
}
fn main() i64 {
    return 0i64
}
"#,
    );
    fn block(asm: &str, label: &str) -> String {
        let start = asm
            .find(&format!("{label}:"))
            .unwrap_or_else(|| panic!("asm 里没有 {label}"));
        let rest = &asm[start..];
        let end = rest.find("ret").map(|i| i + 3).unwrap_or(rest.len());
        rest[..end].to_string()
    }
    fn emit(src: &std::path::Path, target: &str, ext: &str) -> String {
        let out = src.with_extension(ext);
        let r = Command::new(lanc())
            .args(["-O2", "--target", target, "--emit-asm", "-o"])
            .arg(&out)
            .arg(src)
            .output()
            .expect("跑 lanc --emit-asm");
        assert!(
            r.status.success(),
            "{target} --emit-asm 失败：{}",
            String::from_utf8_lossy(&r.stderr)
        );
        std::fs::read_to_string(&out).unwrap_or_default()
    }

    let a64 = emit(&src, "aarch64-unknown-none", "a64.s");
    let b = block(&a64, "l.ld0");
    assert!(
        b.contains("ldr") && !b.contains("ldar"),
        "relaxed load 不该用 ldar：\n{b}"
    );
    assert!(
        block(&a64, "l.ld4").contains("ldar"),
        "acquire load 应用 ldar"
    );
    let b = block(&a64, "l.st0");
    assert!(
        b.contains("str") && !b.contains("stlr"),
        "relaxed store 不该用 stlr：\n{b}"
    );
    assert!(
        block(&a64, "l.st4").contains("stlr"),
        "release store 应用 stlr"
    );
    let b = block(&a64, "l.rmw4");
    assert!(
        b.contains("ldaxr") && b.contains("stlxr"),
        "seq_cst RMW 应 ldaxr+stlxr：\n{b}"
    );
    let b = block(&a64, "l.cmpx4");
    assert!(
        b.contains("ldaxr") && b.contains("stlxr"),
        "seq_cst cmpxchg 应 ldaxr+stlxr：\n{b}"
    );
    let b = block(&a64, "l.f4");
    assert!(
        b.contains("dmb") && b.contains("ish"),
        "seq_cst fence 应 dmb ish：\n{b}"
    );

    for (target, ext) in [
        ("riscv64-unknown-none-elf", "rv64.s"),
        ("riscv32-unknown-elf", "rv32.s"),
    ] {
        let rv = emit(&src, target, ext);
        let b = block(&rv, "l.ld0");
        assert!(
            b.contains("lw") && !b.contains("fence"),
            "{target} relaxed load 不该有 fence：\n{b}"
        );
        let b = block(&rv, "l.ld4");
        assert!(
            b.contains("fence") && b.contains("lw"),
            "{target} acquire load 应有 fence+lw：\n{b}"
        );
        let b = block(&rv, "l.st0");
        assert!(
            b.contains("sw") && !b.contains("fence"),
            "{target} relaxed store 不该有 fence：\n{b}"
        );
        let b = block(&rv, "l.st4");
        assert!(
            b.contains("fence") && b.contains("sw"),
            "{target} release store 应有 fence+sw：\n{b}"
        );
        assert!(
            block(&rv, "l.rmw4").contains("amoadd.w.aqrl"),
            "{target} seq_cst RMW 应 amoadd.w.aqrl"
        );
        let b = block(&rv, "l.cmpx4");
        assert!(
            b.contains("lr.w.aqrl") && b.contains("sc.w.rl"),
            "{target} seq_cst cmpxchg 应 lr.w.aqrl+sc.w.rl：\n{b}"
        );
        let b = block(&rv, "l.f4");
        assert!(
            b.contains("fence") && b.contains("rw, rw"),
            "{target} seq_cst fence 应 fence rw, rw：\n{b}"
        );
    }
}

/// 2027-01-03 GL-11c R13：`AtomicU8`/`AtomicU16` 内建宽度与 load/store/fetch_add/
/// xchg/cmpxchg 原子操作端到端。
#[test]
fn atomic_u8_u16_operations_run() {
    let src = source(
        "atomic_u8_u16.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
static mut A8: AtomicU8 = 0
static mut A16: AtomicU16 = 0
fn main() i64 {
    unsafe {
        atomic_store_u8(A8, 7u8, 4u32)
        if atomic_load_u8(A8, 0u32) != 7u8 { return 1i64 }
        let o8 = atomic_fetch_add_u8(A8, 5u8, 3u32)
        if o8 != 7u8 { return 2i64 }
        if atomic_load_u8(A8, 4u32) != 12u8 { return 3i64 }
        let x8 = atomic_xchg_u8(A8, 9u8, 4u32)
        if x8 != 12u8 { return 4i64 }
        let c8 = atomic_cmpxchg_u8(A8, 9u8, 11u8, 4u32)
        if c8 != 9u8 { return 5i64 }
        if atomic_load_u8(A8, 4u32) != 11u8 { return 6i64 }
        atomic_store_u16(A16, 300u16, 2u32)
        if atomic_load_u16(A16, 1u32) != 300u16 { return 7i64 }
        let o16 = atomic_fetch_add_u16(A16, 200u16, 3u32)
        if o16 != 300u16 { return 8i64 }
        if atomic_load_u16(A16, 4u32) != 500u16 { return 9i64 }
        let x16 = atomic_xchg_u16(A16, 400u16, 4u32)
        if x16 != 500u16 { return 10i64 }
        let c16 = atomic_cmpxchg_u16(A16, 400u16, 401u16, 4u32)
        if c16 != 400u16 { return 11i64 }
        if atomic_load_u16(A16, 4u32) != 401u16 { return 12i64 }
    }
    return 0i64
}
"#,
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert_eq!(
        out.status.code(),
        Some(0),
        "AtomicU8/U16 操作失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 2027-01-03 GL-11c R13：`std::sync::Ordering` 枚举形式的内存序（兼容 u32 常量）；
/// load/store/RMW/cmpxchg/fence 端到端；load 使用 Release 必须被拒。
#[test]
fn atomic_ordering_enum_operations_run() {
    let src = source(
        "atomic_ordering_enum.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
use std::sync::Ordering
static mut A: AtomicU32 = 0
fn main() i64 {
    unsafe {
        atomic_store_u32(A, 10u32, Ordering::Release)
        if atomic_load_u32(A, Ordering::Acquire) != 10u32 { return 1i64 }
        let old = atomic_fetch_add_u32(A, 5u32, Ordering::AcqRel)
        if old != 10u32 { return 2i64 }
        let x = atomic_xchg_u32(A, 20u32, Ordering::SeqCst)
        if x != 15u32 { return 3i64 }
        let c = atomic_cmpxchg_u32(A, 20u32, 21u32, Ordering::AcqRel)
        if c != 20u32 { return 4i64 }
        if atomic_load_u32(A, Ordering::SeqCst) != 21u32 { return 5i64 }
        fence(Ordering::SeqCst)
        if atomic_load_u32(A, Ordering::Relaxed) != 21u32 { return 6i64 }
    }
    return 0i64
}
"#,
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert_eq!(
        out.status.code(),
        Some(0),
        "Ordering 枚举原子操作失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bad = source(
        "atomic_ordering_bad_load.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
use std::sync::Ordering
static mut A: AtomicU32 = 0
fn main() i64 {
    unsafe { let _ = atomic_load_u32(A, Ordering::Release) }
    return 0i64
}
"#,
    );
    let bad_out = Command::new(lanc())
        .arg("--check")
        .arg(&bad)
        .output()
        .expect("跑 lanc --check");
    assert!(
        !bad_out.status.success(),
        "load 使用 Ordering::Release 应被拒：{}",
        String::from_utf8_lossy(&bad_out.stderr)
    );
    let bad_err = String::from_utf8_lossy(&bad_out.stderr);
    assert!(
        bad_err.contains("不接受这个内存序") || bad_err.contains("load 只允许"),
        "load Release 诊断不对：{bad_err}"
    );
}

/// 2027-01-03 GL-11c R13：`AtomicUsize` 按目标指针位宽映射到同宽原子整数，
/// 值类型为 `usize`；load/store/fetch_add/xchg/cmpxchg 端到端。
#[test]
fn atomic_usize_operations_run() {
    let src = source(
        "atomic_usize.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
static mut AU: AtomicUsize = 0
fn main() i64 {
    unsafe {
        atomic_store_usize(AU, 7usize, 4u32)
        if atomic_load_usize(AU, 0u32) != 7usize { return 1i64 }
        let o = atomic_fetch_add_usize(AU, 5usize, 3u32)
        if o != 7usize { return 2i64 }
        if atomic_load_usize(AU, 4u32) != 12usize { return 3i64 }
        let x = atomic_xchg_usize(AU, 9usize, 4u32)
        if x != 12usize { return 4i64 }
        let c = atomic_cmpxchg_usize(AU, 9usize, 11usize, 4u32)
        if c != 9usize { return 5i64 }
        if atomic_load_usize(AU, 4u32) != 11usize { return 6i64 }
    }
    return 0i64
}
"#,
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert_eq!(
        out.status.code(),
        Some(0),
        "AtomicUsize 操作失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 2027-01-03 GL-11c R13：`AtomicPtr<T>` 指针原子 v1——按目标指针位宽映射到同宽原子存储，
/// `atomic_load_ptr`/`atomic_store_ptr`/`atomic_xchg_ptr`/`atomic_cmpxchg_ptr` 的值类型为
/// `*mut T`；内存序同样接受 `Ordering` 变体。空指针初始化（`= 0`）与指针往返/旧值返回。
#[test]
fn atomic_ptr_operations_run() {
    let src = source(
        "atomic_ptr.man",
        r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}
use std::sync::Ordering
static mut AP: AtomicPtr<i64> = 0
fn main() i64 {
    let mut a: i64 = 11i64
    let mut b: i64 = 22i64
    let pa: *mut i64 = &mut a as *mut i64
    let pb: *mut i64 = &mut b as *mut i64
    unsafe { atomic_store_ptr(AP, pa, Ordering::Release) }
    let mut got: *mut i64 = 0usize as *mut i64
    unsafe { got = atomic_load_ptr(AP, Ordering::Acquire) }
    if got as usize != pa as usize { return 1i64 }
    if got as usize == 0usize { return 2i64 }
    let mut old: *mut i64 = 0usize as *mut i64
    unsafe { old = atomic_xchg_ptr(AP, pb, Ordering::AcqRel) }
    if old as usize != pa as usize { return 3i64 }
    let mut c: *mut i64 = 0usize as *mut i64
    unsafe { c = atomic_cmpxchg_ptr(AP, pb, pa, Ordering::SeqCst) }
    if c as usize != pb as usize { return 4i64 }
    let mut c2: *mut i64 = 0usize as *mut i64
    unsafe { c2 = atomic_cmpxchg_ptr(AP, pb, pa, Ordering::SeqCst) }
    if c2 as usize != pa as usize { return 5i64 }
    let mut d: *mut i64 = 0usize as *mut i64
    unsafe { d = atomic_load_ptr(AP, Ordering::Relaxed) }
    if d as usize != pa as usize { return 6i64 }
    return 0i64
}
"#,
    );
    let out = Command::new(lanc())
        .arg("--run")
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert_eq!(
        out.status.code(),
        Some(0),
        "AtomicPtr 操作失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 2027-01-03 GL-11c R13：`AtomicPtr<T>` 指针操作的类型校验负例——load 缺类型上下文、
/// 结果非 `*mut T`、store 值非指针、`*const T` 结果、原子对象宽度不符。
#[test]
fn atomic_ptr_type_checks() {
    let cases = [
        (
            "ptr_ambiguous.man",
            r#"
#[panic_handler]
fn on_panic() ! { loop { } }
static mut AP: AtomicPtr<i64> = 0
fn main() i64 {
    unsafe { let p = atomic_load_ptr(AP, 4u32) }
    return 0i64
}
"#,
            "E-INFER-AMBIGUOUS",
            "缺少期望类型应报 E-INFER-AMBIGUOUS",
        ),
        (
            "ptr_bad_result.man",
            r#"
#[panic_handler]
fn on_panic() ! { loop { } }
static mut AP: AtomicPtr<i64> = 0
fn main() i64 {
    unsafe { let p: i64 = atomic_load_ptr(AP, 4u32) }
    return 0i64
}
"#,
            "E-TYPE-MISMATCH",
            "load 结果不是 *mut T 应报 E-TYPE-MISMATCH",
        ),
        (
            "ptr_bad_store.man",
            r#"
#[panic_handler]
fn on_panic() ! { loop { } }
static mut AP: AtomicPtr<i64> = 0
fn main() i64 {
    unsafe { atomic_store_ptr(AP, 7i64, 4u32) }
    return 0i64
}
"#,
            "E-TYPE-MISMATCH",
            "store 值不是指针应报 E-TYPE-MISMATCH",
        ),
        (
            "ptr_const_result.man",
            r#"
#[panic_handler]
fn on_panic() ! { loop { } }
static mut AP: AtomicPtr<i64> = 0
fn main() i64 {
    unsafe { let p: *const i64 = atomic_load_ptr(AP, 4u32) }
    return 0i64
}
"#,
            "E-TYPE-MISMATCH",
            "load 结果不是 *mut T（*const 不接受）应报 E-TYPE-MISMATCH",
        ),
        (
            "ptr_wrong_atomic.man",
            r#"
#[panic_handler]
fn on_panic() ! { loop { } }
static mut A8: AtomicU8 = 0
fn main() i64 {
    unsafe { let p: *mut i64 = atomic_load_ptr(A8, 4u32) }
    return 0i64
}
"#,
            "E-TYPE-MISMATCH",
            "指针原子操作用于 8 位原子对象应报 E-TYPE-MISMATCH",
        ),
    ];
    for (name, text, want, why) in cases {
        let src = source(name, text);
        let out = Command::new(lanc())
            .arg("--check")
            .arg(&src)
            .output()
            .expect("跑 lanc --check");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{why}：{err}");
        assert!(err.contains(want), "{why}（期望诊断 {want}）：{err}");
    }
}
