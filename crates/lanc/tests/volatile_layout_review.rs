//! 独立复核（2027-01-01，ISS-20270101-07）：`Volatile<T>`/`Mmio<T>` 透明布局。
//!
//! core-2 的 `volatile_field.rs` 覆盖了基础字段/嵌套/数组；本文件是复核时补的真实
//! MMIO 寄存器块、寄存器数组、按值 ABI、聚合载荷、元组/枚举载荷等场景，用运行期
//! `--run` 结果与 `size_of`/`align_of`/`offset_of` 再次锁定“LLVM 类型 == layout_of”。
//! 期望旧缺陷（`llvm_ty` 把 Volatile/Mmio 当 `{ i64, T }`）下这些场景会错值/错布局。

use std::path::PathBuf;
use std::process::Command;

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

/// 写源码 → `lanc --run`；返回 (退出码, stderr)。
fn run_man(tag: &str, parts: &[&str], main_body: &str) -> (Option<i32>, String) {
    let root = std::env::temp_dir().join(format!("lanc-volatile-review-{}", std::process::id()));
    let d = root.join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let src = d.join(format!("{tag}.man"));
    std::fs::write(&src, prog(parts, main_body)).expect("写源码");
    let home: PathBuf = std::env::temp_dir().join(format!(
        "lanc-volatile-review-home-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::new(env!("CARGO_BIN_EXE_lanc"))
        .args(["--run", src.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .output()
        .expect("跑 lanc");
    let code = out.status.code();
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&root);
    (code, err)
}

/// 真实 MMIO 寄存器块：多种整字宽度的 `Volatile`/`Mmio` 字段 + 普通字节/填充邻居；
/// 以及“寄存器数组”结构体（字段为 `[Volatile<u32>; 4]`，运行期下标读写）。
#[test]
fn mmio_register_block_and_register_array_layout() {
    let parts = &[
        r#"struct RegBank {
    ctrl: Volatile<u32>,
    status: Mmio<u32>,
    data: Volatile<u8>,
    pad: [u8; 3],
    irq: Mmio<u16>,
    tail: Volatile<u16>,
}"#,
        r#"struct Bank {
    regs: [Volatile<u32>; 4],
    flag: Volatile<u8>,
}"#,
    ];
    // RegBank: ctrl@0(4) status@4(4) data@8(1) pad@9(3) irq@12(2) tail@14(2) → 16/4
    // Bank: regs@0(16) flag@16(1) → 20/4
    let main = r#"    if size_of::<RegBank>() != 16usize { return 1i64 }
    if align_of::<RegBank>() != 4usize { return 2i64 }
    if offset_of(RegBank, ctrl) != 0usize { return 3i64 }
    if offset_of(RegBank, status) != 4usize { return 4i64 }
    if offset_of(RegBank, data) != 8usize { return 5i64 }
    if offset_of(RegBank, pad) != 9usize { return 6i64 }
    if offset_of(RegBank, irq) != 12usize { return 7i64 }
    if offset_of(RegBank, tail) != 14usize { return 8i64 }
    let mut b: RegBank = RegBank(volatile_new(2882400001u32), mmio_new(1717171717u32), volatile_new(90u8), [1u8, 2u8, 3u8], mmio_new(48879u16), volatile_new(51966u16))
    let mut c: u32 = 0u32
    let mut s: u32 = 0u32
    let mut d: u8 = 0u8
    let mut iq: u16 = 0u16
    let mut tl: u16 = 0u16
    unsafe {
        c = volatile_read(b.ctrl)
        s = mmio_read(b.status)
        d = volatile_read(b.data)
        iq = mmio_read(b.irq)
        tl = volatile_read(b.tail)
    }
    if c != 2882400001u32 { return 10i64 }
    if s != 1717171717u32 { return 11i64 }
    if d != 90u8 { return 12i64 }
    if iq != 48879u16 { return 13i64 }
    if tl != 51966u16 { return 14i64 }
    if b.pad[0] != 1u8 { return 15i64 }
    if b.pad[1] != 2u8 { return 16i64 }
    if b.pad[2] != 3u8 { return 17i64 }
    unsafe {
        volatile_write(b.status, 7u32)
        mmio_write(b.ctrl, 9u32)
        volatile_write(b.data, 255u8)
        mmio_write(b.irq, 65535u16)
        volatile_write(b.tail, 1u16)
    }
    let mut c2: u32 = 0u32
    let mut s2: u32 = 0u32
    let mut d2: u8 = 0u8
    let mut iq2: u16 = 0u16
    let mut tl2: u16 = 0u16
    unsafe {
        c2 = volatile_read(b.ctrl)
        s2 = mmio_read(b.status)
        d2 = volatile_read(b.data)
        iq2 = mmio_read(b.irq)
        tl2 = volatile_read(b.tail)
    }
    if c2 != 9u32 { return 20i64 }
    if s2 != 7u32 { return 21i64 }
    if d2 != 255u8 { return 22i64 }
    if iq2 != 65535u16 { return 23i64 }
    if tl2 != 1u16 { return 24i64 }
    if b.pad[2] != 3u8 { return 25i64 }

    if size_of::<Bank>() != 20usize { return 30i64 }
    if align_of::<Bank>() != 4usize { return 31i64 }
    if offset_of(Bank, regs) != 0usize { return 32i64 }
    if offset_of(Bank, flag) != 16usize { return 33i64 }
    let mut bank: Bank = Bank([volatile_new(10u32), volatile_new(20u32), volatile_new(30u32), volatile_new(40u32)], volatile_new(1u8))
    let mut idx: i64 = 2i64
    let mut r2: u32 = 0u32
    unsafe { r2 = volatile_read(bank.regs[idx]) }
    if r2 != 30u32 { return 34i64 }
    unsafe { volatile_write(bank.regs[idx], 300u32) }
    let mut r2b: u32 = 0u32
    let mut r3: u32 = 0u32
    unsafe {
        r2b = volatile_read(bank.regs[2i64])
        r3 = volatile_read(bank.regs[3i64])
    }
    if r2b != 300u32 { return 35i64 }
    if r3 != 40u32 { return 36i64 }
    let mut fl: u8 = 0u8
    unsafe { fl = volatile_read(bank.flag) }
    if fl != 1u8 { return 37i64 }
    return 0i64"#;
    let (code, err) = run_man("mmio_bank", parts, main);
    assert_eq!(code, Some(0), "真实 MMIO 寄存器块/寄存器数组应正确：{err}");
}

/// 按值 ABI（`Volatile<u32>` 标量参数/返回、`Volatile<Word>` 聚合参数/返回）；
/// 以及 `Volatile<struct>`/`Mmio<[u8;4]>` 作为结构体字段的聚合载荷布局。
#[test]
fn volatile_by_value_abi_and_aggregate_payloads() {
    let parts = &[
        r#"struct Word {
    lo: u8,
    hi: u8,
}

struct Reg {
    ctrl: Volatile<Word>,
    tail: u8,
}

struct ArrReg {
    tag: u8,
    data: Mmio<[u8; 4]>,
}

struct Pair {
    tag: u8,
    v: Volatile<u32>,
    m: Mmio<u16>,
}"#,
        r#"fn make_vol(x: u32) Volatile<u32> {
    return volatile_new(x)
}

fn read_vol(v: Volatile<u32>) u32 {
    let mut x: u32 = 0u32
    unsafe { x = volatile_read(v) }
    return x
}

fn make_word_vol(lo: u8, hi: u8) Volatile<Word> {
    return volatile_new(Word(lo, hi))
}

fn read_word_vol(v: Volatile<Word>) u8 {
    let mut w: Word = Word(0u8, 0u8)
    unsafe { w = volatile_read(v) }
    return w.hi
}

fn make_pair(t: u8, v: u32, m: u16) Pair {
    return Pair(t, volatile_new(v), mmio_new(m))
}

fn read_pair(p: Pair) u32 {
    let mut x: u32 = 0u32
    unsafe { x = volatile_read(p.v) }
    return x
}"#,
    ];
    // Word: 2/1；Reg: ctrl@0(2) tail@2(1) → 3/1；ArrReg: tag@0(1) data@1(4) → 5/1；
    // Pair: tag@0(1) v@4(4) m@8(2) → 12/4。
    let main = r#"    let v: Volatile<u32> = make_vol(4242u32)
    if read_vol(v) != 4242u32 { return 1i64 }
    let wv: Volatile<Word> = make_word_vol(3u8, 5u8)
    if read_word_vol(wv) != 5u8 { return 2i64 }

    if size_of::<Word>() != 2usize { return 3i64 }
    if size_of::<Reg>() != 3usize { return 4i64 }
    if offset_of(Reg, tail) != 2usize { return 5i64 }
    let mut r: Reg = Reg(volatile_new(Word(3u8, 4u8)), 9u8)
    let mut w: Word = Word(0u8, 0u8)
    unsafe { w = volatile_read(r.ctrl) }
    if w.lo != 3u8 { return 6i64 }
    if w.hi != 4u8 { return 7i64 }
    if r.tail != 9u8 { return 8i64 }
    unsafe { volatile_write(r.ctrl, Word(7u8, 8u8)) }
    let mut w2: Word = Word(0u8, 0u8)
    unsafe { w2 = volatile_read(r.ctrl) }
    if w2.lo != 7u8 { return 9i64 }
    if w2.hi != 8u8 { return 10i64 }
    if r.tail != 9u8 { return 11i64 }

    if size_of::<ArrReg>() != 5usize { return 12i64 }
    if offset_of(ArrReg, data) != 1usize { return 13i64 }
    let mut a: ArrReg = ArrReg(6u8, mmio_new([10u8, 20u8, 30u8, 40u8]))
    let mut arr: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    unsafe { arr = mmio_read(a.data) }
    if arr[0] != 10u8 { return 14i64 }
    if arr[1] != 20u8 { return 15i64 }
    if arr[2] != 30u8 { return 16i64 }
    if arr[3] != 40u8 { return 17i64 }
    if a.tag != 6u8 { return 18i64 }
    unsafe { mmio_write(a.data, [50u8, 60u8, 70u8, 80u8]) }
    let mut arr2: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    unsafe { arr2 = mmio_read(a.data) }
    if arr2[0] != 50u8 { return 19i64 }
    if arr2[3] != 80u8 { return 20i64 }
    if a.tag != 6u8 { return 21i64 }

    if size_of::<Pair>() != 12usize { return 22i64 }
    if offset_of(Pair, v) != 4usize { return 23i64 }
    if offset_of(Pair, m) != 8usize { return 24i64 }
    let p: Pair = make_pair(5u8, 424242u32, 777u16)
    if p.tag != 5u8 { return 25i64 }
    if read_pair(p) != 424242u32 { return 26i64 }
    return 0i64"#;
    let (code, err) = run_man("abi_agg", parts, main);
    assert_eq!(code, Some(0), "按值 ABI/聚合载荷应正确：{err}");
}

/// `Volatile<T>` 作为元组元素与枚举载荷（含外层结构体）时的布局/读写。
#[test]
fn volatile_in_tuple_and_enum_payloads() {
    let parts = &[r#"enum Val {
    Hold(Volatile<u32>),
    Empty,
}

struct Wrap {
    tag: u8,
    val: Val,
}

fn read_v(v: Volatile<u32>) u32 {
    let mut x: u32 = 0u32
    unsafe { x = volatile_read(v) }
    return x
}

fn unwrap_val(v: Val) u32 {
    return match v {
        Val::Hold(r) => read_v(r),
        Val::Empty => 0u32
    }
}"#];
    let main = r#"    let t: (u8, Volatile<u32>, Mmio<u16>) = (1u8, volatile_new(99u32), mmio_new(7u16))
    let mut x: u32 = 0u32
    unsafe { x = volatile_read(t.1) }
    if x != 99u32 { return 1i64 }
    let mut y: u16 = 0u16
    unsafe { y = mmio_read(t.2) }
    if y != 7u16 { return 2i64 }
    if t.0 != 1u8 { return 3i64 }
    let mut t2: (u8, Volatile<u32>, Mmio<u16>) = (2u8, volatile_new(0u32), mmio_new(0u16))
    unsafe { volatile_write(t2.1, 111u32) }
    let mut z: u32 = 0u32
    unsafe { z = volatile_read(t2.1) }
    if z != 111u32 { return 4i64 }
    if t2.0 != 2u8 { return 5i64 }

    let v: Val = Val::Hold(volatile_new(123u32))
    if unwrap_val(v) != 123u32 { return 6i64 }
    let mut w: Wrap = Wrap(9u8, Val::Hold(volatile_new(456u32)))
    if unwrap_val(w.val) != 456u32 { return 7i64 }
    if w.tag != 9u8 { return 8i64 }
    return 0i64"#;
    let (code, err) = run_man("tuple_enum", parts, main);
    assert_eq!(code, Some(0), "元组/枚举载荷里的 Volatile 应正确：{err}");
}
