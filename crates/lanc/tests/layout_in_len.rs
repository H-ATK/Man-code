//! GL-11a 主线 R9（2026-12-19）：布局内建进**数组长度/长度上下文**（R8 的边界补齐）。
//!
//! 覆盖：
//! - `[u8; size_of::<S>()]`、`[u8; align_of::<S>()]`、`[u8; offset_of(S, f)]` 直接作数组长度；
//! - `const N: usize = size_of::<S>()` 作长度（`[u8; N]`、`[u8; N + 1]`）、`[u8; size_of::<S>() + 1]`；
//! - **前向引用**：`struct Fwd { data: [u8; size_of::<After>()] }` 写在 `struct After` 之前
//!   （resolve 按需先填目标类型、刷新布局）；结构体字段/static/函数参数/局部/const 数组都可用；
//! - **寄存器布局证据**：`#[repr(C)]` 寄存器块、`#[repr(packed)]`、`#[repr(align(16))]`、
//!   `offset_of` 各寄存器偏移 + 数组长度断言（与 l-types → clang 交叉验证期望一致）；
//! - 边界：自引用/互相依赖（正在填的类型出现在按其长度里）→ `E-UNSUPPORTED`「无法确定」（绝不给错 0 布局）；
//!   `offset_of` 非结构体/未知字段、未知类型/`Format` 在长度上下文 → 相应诊断。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-layout-in-len-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-layout-in-len-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const LEN_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Header {
    magic: u32,
    len: u32,
}

struct Regs {
    ctrl: u32,
    status: u32,
    data: u64,
}

// R9 前向引用：Fwd 写在 After 之前；长度按需填 After 后取布局。
struct Fwd {
    data: [u8; size_of::<After>()],
    pad: [u8; align_of::<After>()],
}

struct After {
    v: u64,
}

struct Frame {
    hdr: Header,
    body: [u8; size_of::<Header>()],
    tail: [u8; align_of::<Regs>()],
}

struct RegBuf {
    raw: [u8; size_of::<Regs>()],
    data_at: [u8; offset_of(Regs, data)],
}

const REG_BYTES: usize = size_of::<Regs>()
const A8: usize = align_of::<Regs>()
const _: () = assert(REG_BYTES == 16)

struct ConstBuf {
    raw: [u8; REG_BYTES],
    plus: [u8; REG_BYTES + 1],
}

struct AlignBuf {
    raw: [u8; A8],
}

const ZEROS: [u8; size_of::<Regs>()] = [0u8; 16]

const _: () = assert(size_of::<Fwd>() == 16)
const _: () = assert(align_of::<Fwd>() == 1)
const _: () = assert(size_of::<After>() == 8)
const _: () = assert(size_of::<Frame>() == 24)
const _: () = assert(align_of::<Frame>() == 4)
const _: () = assert(offset_of(Frame, hdr) == 0)
const _: () = assert(offset_of(Frame, body) == 8)
const _: () = assert(offset_of(Frame, tail) == 16)
const _: () = assert(size_of::<RegBuf>() == 24)
const _: () = assert(offset_of(RegBuf, data_at) == 16)
const _: () = assert(size_of::<ConstBuf>() == 33)
const _: () = assert(align_of::<ConstBuf>() == 1)
const _: () = assert(size_of::<AlignBuf>() == 8)

static mut SBUF: [u8; size_of::<Regs>()] = [0u8; 16]

fn take(buf: [u8; size_of::<Regs>()]) i64 {
    return buf[0] as i64
}

fn main() i64 {
    let a: [u8; size_of::<Regs>()] = [0u8; 16]
    let b: [u8; REG_BYTES] = [0u8; 16]
    let c: [u8; offset_of(Regs, data)] = [0u8; 8]
    let d: [u8; align_of::<Regs>()] = [0u8; 8]
    let e: [u8; size_of::<Header>() + 1] = [0u8; 9]
    if take(a) != 0 { return 1i64 }
    if b[0] != 0u8 || c[0] != 0u8 || d[0] != 0u8 || e[0] != 0u8 { return 2i64 }
    let z: [u8; 16] = ZEROS
    if z[0] != 0u8 { return 3i64 }
    if size_of::<Frame>() != 24 { return 4i64 }
    unsafe {
        if (*SBUF)[0] != 0u8 { return 5i64 }
    }
    return 0i64
}
"#;

const REG_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[repr(C)]
struct UartRegs {
    data: u32,
    status: u32,
    ctrl: u32,
}

#[repr(C)]
struct RegBlock {
    ctrl: u32,
    status: u32,
    data: u64,
    flags: u16,
}

#[repr(packed)]
struct PackedReg {
    a: u8,
    b: u32,
}

#[repr(align(16))]
struct AlignedReg {
    v: u64,
}

struct RegFile {
    uart: UartRegs,
    block: RegBlock,
}

struct RegFileBuf {
    raw: [u8; size_of::<RegFile>()],
    regs: [RegBlock; 2],
}

const _: () = assert(size_of::<UartRegs>() == 12)
const _: () = assert(align_of::<UartRegs>() == 4)
const _: () = assert(offset_of(UartRegs, data) == 0)
const _: () = assert(offset_of(UartRegs, status) == 4)
const _: () = assert(offset_of(UartRegs, ctrl) == 8)
const _: () = assert(size_of::<RegBlock>() == 24)
const _: () = assert(align_of::<RegBlock>() == 8)
const _: () = assert(offset_of(RegBlock, ctrl) == 0)
const _: () = assert(offset_of(RegBlock, status) == 4)
const _: () = assert(offset_of(RegBlock, data) == 8)
const _: () = assert(offset_of(RegBlock, flags) == 16)
const _: () = assert(size_of::<PackedReg>() == 5)
const _: () = assert(align_of::<PackedReg>() == 1)
const _: () = assert(offset_of(PackedReg, a) == 0)
const _: () = assert(offset_of(PackedReg, b) == 1)
const _: () = assert(size_of::<AlignedReg>() == 16)
const _: () = assert(align_of::<AlignedReg>() == 16)
const _: () = assert(size_of::<RegFile>() == 40)
const _: () = assert(align_of::<RegFile>() == 8)
const _: () = assert(offset_of(RegFile, uart) == 0)
const _: () = assert(offset_of(RegFile, block) == 16)
const _: () = assert(size_of::<RegFileBuf>() == 88)
const _: () = assert(align_of::<RegFileBuf>() == 8)
const _: () = assert(offset_of(RegFileBuf, regs) == 40)
const _: () = assert(size_of::<[RegBlock; 2]>() == 48)
const _: () = assert(offset_of(RegFileBuf, regs) == size_of::<RegFile>())

static mut REG_BUF: [u8; size_of::<RegBlock>()] = [0u8; 24]

fn main() i64 {
    let r: [u8; size_of::<UartRegs>()] = [0u8; 12]
    let s: [u8; align_of::<AlignedReg>()] = [0u8; 16]
    let t: [u8; offset_of(RegBlock, data)] = [0u8; 8]
    if r[0] != 0u8 || s[0] != 0u8 || t[0] != 0u8 { return 1i64 }
    unsafe {
        if (*REG_BUF)[0] != 0u8 { return 2i64 }
    }
    return 0i64
}
"#;

#[test]
fn layout_builtins_in_array_lengths_and_forward_refs_run() {
    let src = source("layout_in_len.man", LEN_SRC);
    let home = target_home("len");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "数组长度/前向引用/const 长度应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn layout_in_lengths_register_layout_evidence_run() {
    let src = source("layout_in_len_regs.man", REG_SRC);
    let home = target_home("regs");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "寄存器布局（repr C/packed/align）长度/偏移断言应返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn layout_in_len_boundaries_are_diagnostics() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "self_ref.man",
            "struct SelfRef {\n    data: [u8; size_of::<SelfRef>()],\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "无法确定",
        ),
        (
            "mutual_ref.man",
            "struct A {\n    b: [u8; size_of::<B>()],\n}\nstruct B {\n    a: [u8; size_of::<A>()],\n}\nfn main() i64 {\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "无法确定",
        ),
        (
            "offset_non_struct.man",
            "fn main() i64 {\n    let a: [u8; offset_of(i64, x)] = [0u8; 8]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "必须是结构体",
        ),
        (
            "offset_unknown_field.man",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn main() i64 {\n    let a: [u8; offset_of(Point, z)] = [0u8; 8]\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "结构体没有字段 `z`",
        ),
        (
            "size_of_unknown_type.man",
            "fn main() i64 {\n    let a: [u8; size_of::<Missing>()] = [0u8; 8]\n    return 0i64\n}\n",
            "E-TYPE-UNKNOWN",
            "Missing",
        ),
        (
            "format_len.man",
            "fn main() i64 {\n    let a: [u8; size_of::<Format>()] = [0u8; 8]\n    return 0i64\n}\n",
            "E-TYPE-UNKNOWN",
            "Format",
        ),
    ];
    for (name, text, code, needle) in cases {
        let src = source(name, text);
        let home = target_home("neg");
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "{name} 应报错（exit 1）：{err}");
        assert!(err.contains(code), "{name} 应含 {code}：{err}");
        assert!(err.contains(needle), "{name} 应含「{needle}」：{err}");
    }
}
