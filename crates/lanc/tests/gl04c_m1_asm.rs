//! GL-04c M1 — **x86_64 asm 断言**（v2 §9-4 退出标准；B15-R8）。
//!
//! `lanc --target x86_64-unknown-none --emit-asm -o out.s`（与宿主架构无关；ARM CI 也测同一 x86_64 目标）：
//! 对 M1 示例逐档检查 x86_64 **原子指令落地**，补上 §9-4 的 asm 证据缺口（此前只有 IR 断言）：
//!
//! | M1 机制 | IR 证据（已有） | x86_64 asm 断言（本轮） |
//! |---|---|---|
//! | `spin_lock` 取锁 | `cmpxchg ptr … acq_rel acquire`（R24 等） | `lock cmpxchgl … L(%rip)`（CAS 循环） |
//! | guard `*g` 读/写 | `load/store` | `L+8(%rip)`（payload 偏移读写） |
//! | guard drop 释放 | `store atomic i32 0 release` | `movl $0, L(%rip)`（release store；TSO 下普通 mov） |
//! | `call_once` 状态机 | `cmpxchg ptr … acq_rel acquire` + `store i32 2 release` | `lock cmpxchgl … O(%rip)` / `T(%rip)` + `movl $2, O(%rip)` / `T(%rip)` |
//! | `once_get` 聚合/`call_once` 聚合 fence | `fence acquire` | `#MEMBARRIER`（LLVM x86 fence 记号；≥2：聚合 once_get + 聚合 call_once） |
//! | 无隐藏分配/无隐藏锁 | IR 无 malloc | asm 无 `malloc`/`pthread` |
//! | TSO 正确性 | 旧表错误 `lfence`/`sfence` | asm **不得出现 `lfence`/`sfence`**（同 `atomics.rs`） |
//!
//! 范围：x86_64 指令落地（`-O0/-O2/-O3/-Os`）；**不验证互斥/HB/多核/弱序**（M1 不宣称；M2+；QEMU 单核 4 O 见 `gl04c_m1_qemu.rs`）。
//! **不称安全/多核/GL-04c 关闭。**

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lanc-gl04c-m1-asm-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("建临时目录");
    dir
}

/// M1 示例源（`-O2` 时 `main` 内联 spin_lock/call_once/once_get；`-O0` 时走符号引用）。
const M1_SOURCE: &str = r#"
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
fn lock_demo() u64 {
    let mut g = spin_lock(&*L)
    let v: u64 = *g
    *g = v + 5u64
    return *g
}
fn main() i64 {
    let w: u64 = lock_demo()
    let a1: u64 = call_once(&*O, init)
    let o: Option<u64> = once_get(&*O)
    let a2: u64 = match o {
        Option::Some(x) => x,
        Option::None => 0u64,
    }
    let t: (i64, i64) = call_once(&*T, init2)
    let s: u64 = match once_get(&*T) {
        Option::Some(x) => (x.0 + x.1) as u64,
        Option::None => 0u64,
    }
    return (w + a1 + a2 + s + (t.0 as u64)) as i64
}
"#;

fn emit_asm(opt: &str) -> String {
    let dir = temp_dir();
    let src = dir.join(format!("m1asm{}.man", opt.replace('-', "")));
    std::fs::write(&src, M1_SOURCE).expect("写源码");
    let out = dir.join(format!("m1asm{}.s", opt.replace('-', "")));
    let _ = std::fs::remove_file(&out);
    let run = Command::new(lanc())
        .args([opt, "--target", "x86_64-unknown-none", "--emit-asm", "-o"])
        .arg(&out)
        .arg(&src)
        .output()
        .expect("跑 lanc --emit-asm");
    assert!(
        run.status.success(),
        "lanc {opt} --emit-asm 失败：{}",
        String::from_utf8_lossy(&run.stderr)
    );
    std::fs::read_to_string(&out).unwrap_or_else(|e| panic!("读 asm 失败：{e}"))
}

/// 把空白折叠成单个空格，便于稳定断言指令文本（不依赖 tab 数）。
fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// GL-04c M1 x86_64 asm 证据：4 O 级都出现 `lock cmpxchgl` 原子 CAS、`#MEMBARRIER` fence（≥2）、
/// 无 `lfence`/`sfence`/`malloc`/`pthread`；`-O2/-O3/-Os` 进一步断言符号级落点
/// （`movl $0, L(%rip)` drop release、`movl $2, O(%rip)`/`T(%rip)` done store、`L+8(%rip)` payload、`cmpxchgl … L/O/T(%rip)`）。
#[test]
fn gl04c_m1_asm_x86_64_atomic_evidence() {
    let mut summary: Vec<String> = Vec::new();
    for opt in ["-O0", "-O2", "-O3", "-Os"] {
        let raw = emit_asm(opt);
        let n = norm(&raw);

        // 1) 原子 CAS（spin_lock / call_once 状态机）；acquire 路径在 x86 是 lock cmpxchg。
        assert!(
            n.contains("lock cmpxchgl"),
            "GL-04c M1 {opt}：应出现 x86 `lock cmpxchgl` 原子 CAS"
        );
        assert!(
            n.contains("cmpxchgl"),
            "GL-04c M1 {opt}：应出现 cmpxchgl（CAS 循环）"
        );

        // 2) 聚合 fence（LLVM x86 的 fence 记号 #MEMBARRIER）：聚合 once_get + 聚合 call_once 至少 2 处。
        let fences = n.matches("#MEMBARRIER").count();
        assert!(
            fences >= 2,
            "GL-04c M1 {opt}：聚合 fence 应 ≥2 处 #MEMBARRIER，实际 {fences}"
        );

        // 3) TSO：不得出现 lfence/sfence（13 章旧表的错误）。
        assert!(
            !n.contains("lfence") && !n.contains("sfence"),
            "GL-04c M1 {opt}：x86 TSO 下不得出现 lfence/sfence"
        );

        // 4) 无隐藏分配/隐藏锁。
        assert!(
            !n.contains("malloc") && !n.contains("calloc") && !n.contains("pthread"),
            "GL-04c M1 {opt}：asm 不得引入 malloc/calloc/pthread（无隐藏分配/隐藏锁）"
        );

        // 5) init 被引用（或内联）。
        assert!(
            n.contains("l.init"),
            "GL-04c M1 {opt}：应引用 init（l.init）"
        );

        // 6) 符号级落点（O2/O3/Os；O0 走 GOT/符号引用，不强制直接 RIP 相对）。
        if opt != "-O0" {
            assert!(
                n.contains("movl $0, L(%rip)"),
                "GL-04c M1 {opt}：guard drop 应落 `movl $0, L(%rip)`（release store；TSO mov）"
            );
            assert!(
                n.contains("movl $2, O(%rip)") && n.contains("movl $2, T(%rip)"),
                "GL-04c M1 {opt}：call_once 完成应落 `movl $2, O(%rip)`/`T(%rip)`（state=Done）"
            );
            assert!(
                n.contains("L+8(%rip)"),
                "GL-04c M1 {opt}：payload 应经 `L+8(%rip)` 读写"
            );
            assert!(
                n.contains("cmpxchgl")
                    && n.contains("L(%rip)")
                    && n.contains("O(%rip)")
                    && n.contains("T(%rip)"),
                "GL-04c M1 {opt}：CAS 应落 L/O/T 三处（spin_lock/call_once 标量/聚合）"
            );
        }

        summary.push(format!(
            "{opt}:lock_cmpxchg=Y,fence={fences},lfence=0,sym={}",
            opt != "-O0"
        ));
    }
    println!("GL04C_M1_ASM_X86_64 {}", summary.join(" "));
}
