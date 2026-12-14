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
    let dir = std::env::temp_dir().join("lanc-atomics");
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
    let asm_path = std::env::temp_dir().join("lanc-atomics/asm_orders.s");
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
