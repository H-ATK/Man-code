//! GAP-07 主线 R32（2026-12-19）：`lanc audit unsafe` 的**用户地址边界账本**。
//!
//! R32 前审计只数 `unsafe` 块 / `unsafe fn` / `cap_from_mmio` 构造点（R157）；R27–R29 新增的
//! 用户地址边界（安全构造 `user_ptr_from`/`user_slice_from`、必须 `unsafe` 的显式拷贝
//! `user_copy_in`/`user_copy_out`）不在账本里。R32：
//! - `user_ptr_from`/`user_slice_from` → `用户地址` 计数（安全构造，只记入账本、不强制理由）；
//! - `user_copy_in`/`user_copy_out` → `用户拷贝` 计数（必须 `unsafe` + 理由；缺
//!   `#[unsafe(reason = "...")]` → 审计失败 `E-UNSAFE-REASON`）；
//! - `audit_program` 把含用户地址边界的函数也纳入账本；输出行多两列（用户地址/用户拷贝）。
//!
//! 规则：`#[unsafe(reason)]` 仍是函数级；`user_copy_*` 在 `unsafe` 块内由 checker 强制（`E-UNSAFE-REQUIRED`），审计再确认理由；`user_ptr_from`/`user_slice_from` 安全但会被账本列出。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-audit-cap-{}", std::process::id()))
        .join(tag)
}

fn prepare(tag: &str) -> PathBuf {
    let d = dir(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = dir(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn audit(src: &std::path::Path) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .arg("audit")
        .arg("unsafe")
        .arg(src)
        .output()
        .expect("跑 lanc audit unsafe");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 正向：账本同时列出 Cap 构造 / 用户地址构造（安全）/ 用户拷贝边界（unsafe+理由）；
/// 全带理由 → 通过；且纯安全构造（`user_ptr_from` 无 unsafe）函数只记入账本、不强制理由。
const AUDIT_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[unsafe(reason = "MMIO 读，硬件寄存器约定")]
fn peek(addr: usize) u32 {
    unsafe {
        let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)
        return cap_mmio_read(cap, 0i64)
    }
}

#[unsafe(reason = "显式用户地址拷贝边界，调用方已校验映射")]
fn copy_in(src: UserSlice<u8>, dst: &mut [u8]) usize {
    let mut n: usize = 0usize
    unsafe { n = user_copy_in(dst, src) }
    return n
}

#[unsafe(reason = "显式用户地址拷贝边界，调用方已校验映射")]
fn copy_out(s: UserSlice<u8>, src: &[u8]) usize {
    let mut n: usize = 0usize
    unsafe { n = user_copy_out(s, src) }
    return n
}

fn mk_slice(addr: usize, len: usize) UserSlice<u8> {
    return user_slice_from(addr, len)
}

fn mk_ptr(addr: usize) UserPtr<u8> {
    return user_ptr_from(addr)
}

fn main() i64 {
    return 0i64
}
"#;

#[test]
fn audit_ledger_counts_cap_user_address_and_copy_boundaries() {
    prepare("pos");
    let src = source("pos", "audit_boundary_ok.man", AUDIT_POSITIVE_SRC);
    let (code, out, err) = audit(&src);
    assert_eq!(code, Some(0), "全带理由应审计通过：{out}{err}");
    assert!(out.contains("用户地址"), "账本应有用户地址列：{out}");
    assert!(out.contains("用户拷贝"), "账本应有用户拷贝列：{out}");
    // 逐函数计数（格式：`<name> ... Cap 构造  1  用户地址  0  用户拷贝  0`）
    let line = |name: &str| {
        out.lines()
            .find(|l| l.trim_start().starts_with(name))
            .unwrap_or_else(|| panic!("账本缺 {name} 行：{out}"))
            .to_string()
    };
    let peek = line("peek");
    assert!(
        peek.contains("Cap 构造  1")
            && peek.contains("用户地址  0")
            && peek.contains("用户拷贝  0"),
        "peek 应 Cap 构造 1：{peek}"
    );
    let copy_in = line("copy_in");
    assert!(
        copy_in.contains("用户拷贝  1") && copy_in.contains("Cap 构造  0"),
        "copy_in 应 用户拷贝 1：{copy_in}"
    );
    let copy_out = line("copy_out");
    assert!(
        copy_out.contains("用户拷贝  1"),
        "copy_out 应 用户拷贝 1：{copy_out}"
    );
    let mk_slice = line("mk_slice");
    assert!(
        mk_slice.contains("用户地址  1") && mk_slice.contains("用户拷贝  0"),
        "mk_slice 应 用户地址 1：{mk_slice}"
    );
    let mk_ptr = line("mk_ptr");
    assert!(
        mk_ptr.contains("用户地址  1") && mk_ptr.contains("[OK]"),
        "mk_ptr 应 用户地址 1 且 OK：{mk_ptr}"
    );
    assert!(
        out.contains("共 5 个函数含 unsafe / 能力构造 / 用户地址边界"),
        "汇总应含 5 个函数：{out}"
    );
    assert!(
        out.contains("0 个缺 `#[unsafe(reason = \"...\")]`"),
        "汇总应 0 缺理由：{out}"
    );
}

/// 负向/边界：`user_copy_in` 所在函数缺理由 → `E-UNSAFE-REASON`（审计失败）；
/// 纯安全 `user_ptr_from`（无 unsafe）→ 只记入账本、通过；无边界程序 → 明确提示。
#[test]
fn audit_requires_reason_for_user_copy_and_allows_safe_user_addr() {
    prepare("neg");
    let bad = source(
        "neg",
        "audit_copy_noreason.man",
        "#[panic_handler]\nfn on_panic() ! { loop { } }\n\nfn bad_copy(src: UserSlice<u8>, dst: &mut [u8]) usize {\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_in(dst, src) }\n    return n\n}\n\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (code, out, err) = audit(&bad);
    assert_eq!(code, Some(1), "缺理由应审计失败：{out}{err}");
    assert!(
        err.contains("E-UNSAFE-REASON") && err.contains("用户拷贝边界"),
        "应为 E-UNSAFE-REASON 且提到用户拷贝边界：{err}"
    );
    assert!(
        out.contains("bad_copy") && out.contains("用户拷贝  1") && out.contains("[缺理由]"),
        "账本应显示 bad_copy 用户拷贝 1 缺理由：{out}"
    );

    let safe = source(
        "neg",
        "audit_user_addr_safe.man",
        "#[panic_handler]\nfn on_panic() ! { loop { } }\n\nfn mk_ptr(addr: usize) UserPtr<u8> {\n    return user_ptr_from(addr)\n}\n\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (code, out, err) = audit(&safe);
    assert_eq!(code, Some(0), "安全构造不应要求理由：{out}{err}");
    assert!(
        out.contains("mk_ptr") && out.contains("用户地址  1") && out.contains("[OK]"),
        "应记入账本并 OK：{out}"
    );

    let none = source(
        "neg",
        "audit_none.man",
        "#[panic_handler]\nfn on_panic() ! { loop { } }\n\nfn main() i64 {\n    return 0i64\n}\n",
    );
    let (code, out, err) = audit(&none);
    assert_eq!(code, Some(0), "无边界程序应通过：{out}{err}");
    assert!(
        out.contains("没有函数使用 unsafe / 构造能力 / 用户地址边界"),
        "应提示无边界：{out}"
    );
}
