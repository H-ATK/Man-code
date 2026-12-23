//! GAP-07 新一批 R13（2026-12-20）：`user_slice_addr` + `user_copy_in_checked`/`user_copy_out_checked`
//! 重叠检测 + 目标位宽感知 USER 地址上限（32 位目标 2^31；64 位 2^47）。
//!
//! 旧行为（R12 后）：
//! - 只有 `user_ptr_addr(p)`（UserPtr 基址），**没有 `user_slice_addr(s)`**（UserSlice 的 ptr 只能经 `.len`/copy 间接用）；
//! - `user_copy_in/out`（含 checked）对 **用户区与内核缓冲重叠** 不做检查：`user_copy_in_checked(&mut arr[0..4], s over arr[0..4])`
//!   会逐字节自我拷贝（返回 4）而不是 fail-safe；`user_copy_out_checked` 同理；
//! - 用户地址上限 `USER_ADDR_LIMIT = 0x7FFF_FFFF_F000`（2^47）**写死在 helper/内联校验里**：32 位目标
//!   （riscv32 等）仍用 2^47 → 用户半区（2^31）判定失真（`user_ptr_in_range`/`user_slice_in_range`/
//!   `*_checked`/`@__man_user_copy`/`cap_from_mmio` 全受影响）。
//!
//! R13 交付：
//! - **`user_slice_addr(s: UserSlice<T>) -> usize`**：切片基址（fat 指针字段 0 → ptrtoint）；**安全**（纯地址读，
//!   不 deref）；`#[no_alloc]`/ISR 可用；`T` 任意；与 `user_ptr_addr`/`user_slice_from` 一致（不验证映射/权限）。
//! - **重叠检测**（`@__man_user_copy`）：拷贝前比较 `dst`/`src` 区域 `[p, p+bytes)`；相交 → 返回 `-1`
//!   且**不触碰内存**；`*_checked` 直接得到 `-1`；非 checked（R28）把 `-1` 映射回 `0`（fail-closed）；紧邻不重叠照常。
//! - **目标位宽感知上限**：`user_addr_limit(types)`——`pointer_bytes <= 4` → `0x8000_0000`（2^31），否则
//!   `0x7FFF_FFFF_F000`（2^47）；`user_ptr_in_range`/`user_slice_in_range` 内联校验、`@__man_user_copy`、
//!   `@__man_user_read_chk_*`/`@__man_user_write_chk_*`、`@__man_cap_new`/cap 访问范围校验一致使用；
//!   64 位语义不变（host 运行期用例验证）。
//! - 诊断码仍 **102**（无新码）。
//!
//! 边界（如实）：仍**无页表/映射/权限/硬件 EFAULT/故障处理**（算术合法范围内坏地址仍 UB；重叠只覆盖
//! `user_copy_in/out` 的 user↔kernel 区域；单元素 `user_read_checked` 的 out 与用户元素同址为良性同址读后写，不判）；
//! 32 位目标只做 **IR 常量核验**（未在 32 位 QEMU 上跑用户内存读写）；32 位下 `usize` 与 `ptrtoint i64` 的
//! 返回宽度沿用既有 `user_ptr_addr` 约定；`user_slice_addr` 不验证指针/范围（先用 `user_slice_in_range`）；
//! 字节级/批量新 API（`user_read_bytes_checked` 等）、`validate`/页表/CR3/TOCTOU/DMA/`cap_revoke_all(domain)`、
//! 跨包域/syscall 边界仍缺（D90：全部 1.0 必做）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) {
    let d = std::env::temp_dir()
        .join(format!("lanc-user-overlap-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-user-overlap-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-user-overlap-home-{tag}"));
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

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

fn check_err(home: &std::path::Path, tag: &str, name: &str, text: &str, code: &str, needle: &str) {
    let src = source(tag, name, text);
    let (c, out, err) = run_in(home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
    assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
    assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
}

fn run_ok(home: &std::path::Path, tag: &str, name: &str, text: &str) -> (String, String) {
    let src = source(tag, name, text);
    let ps = src.to_str().expect("utf8");
    let (c, out, err) = run_in(home, &["--run", ps]);
    assert_eq!(c, Some(0), "[{name}] --run 应 exit 0：{out}{err}");
    let (c2, mir, e2) = run_in(home, &["--emit-mir", ps]);
    assert_eq!(c2, Some(0), "[{name}] --emit-mir 应成功：{e2}");
    let (c3, ir, e3) = run_in(home, &["--emit-ir", ps]);
    assert_eq!(c3, Some(0), "[{name}] --emit-ir 应成功：{e3}");
    (mir, ir)
}

/// 正例 + 负例：`user_slice_addr` 语义/类型/安全；copy_in/out（含 checked）重叠检测。
#[test]
fn user_slice_addr_and_copy_overlap_detection() {
    prepare("pos");
    let home = target_home("pos");

    // 1) 基址 + 安全/no_alloc + 重叠/非重叠拷贝 + 64 位上限不变。
    let text = prog(
        &[r#"#[no_alloc]
fn addr_noalloc(a: usize) usize {
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    return user_slice_addr(s)
}
"#],
        r#"    let mut arr: [u8; 8] = [1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8, 8u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let p: UserPtr<u8> = user_ptr_from(a)
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    if user_ptr_addr(p) != a { return 1i64 }
    if user_slice_addr(s) != a { return 2i64 }
    if s.len != 4usize { return 3i64 }
    if addr_noalloc(a) != a { return 4i64 }
    // UserSlice<i64> 同样适用（基址与元素类型无关）
    let arr64: [i64; 2] = [11i64, 22i64]
    let a64: usize = (&arr64[0] as *const i64) as usize
    let s64: UserSlice<i64> = user_slice_from(a64, 2usize)
    if user_slice_addr(s64) != a64 { return 5i64 }
    // 64 位上限不变：2^31 在范围内；2^47 以上不在范围（且不 deref）
    let p31: UserPtr<u8> = user_ptr_from(2147483648usize)
    if !user_ptr_in_range(p31) { return 6i64 }
    let ptoo: UserPtr<u8> = user_ptr_from(140737488351232usize + 4096usize)
    if user_ptr_in_range(ptoo) { return 7i64 }
    // 重叠：内核 buf = arr[0..4]，用户区 = arr[0..4] → checked 返回 -1 且不触碰
    let mut st: i64 = 0i64
    unsafe { st = user_copy_in_checked(&mut arr[0..4], s) }
    if st != -1i64 { return 8i64 }
    if arr[0] != 1u8 || arr[1] != 2u8 || arr[3] != 4u8 { return 9i64 }
    // 非重叠（独立缓冲）→ 4 个元素
    let mut kb: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    unsafe { st = user_copy_in_checked(&mut kb, s) }
    if st != 4i64 { return 10i64 }
    if kb[0] != 1u8 || kb[3] != 4u8 { return 11i64 }
    // copy_out_checked 重叠：内核 src = arr[0..4]，用户区 = arr[0..4] → -1 且不触碰
    let mut st2: i64 = 0i64
    unsafe { st2 = user_copy_out_checked(s, &arr[0..4]) }
    if st2 != -1i64 { return 12i64 }
    if arr[0] != 1u8 || arr[3] != 4u8 { return 13i64 }
    // copy_out_checked 非重叠 → 4 个元素
    let src: [u8; 4] = [9u8, 8u8, 7u8, 6u8]
    unsafe { st2 = user_copy_out_checked(s, &src) }
    if st2 != 4i64 { return 14i64 }
    if arr[0] != 9u8 || arr[3] != 6u8 { return 15i64 }
    // 紧邻不重叠（buf = arr[4..8]）→ 允许
    let mut st3: i64 = 0i64
    unsafe { st3 = user_copy_in_checked(&mut arr[4..8], s) }
    if st3 != 4i64 { return 16i64 }
    if arr[4] != 9u8 || arr[7] != 6u8 { return 17i64 }
    // 非 checked（R28）重叠：fail-closed 映射为 0（不触碰）
    let mut arr2: [u8; 4] = [10u8, 11u8, 12u8, 13u8]
    let a2: usize = (&arr2[0] as *const u8) as usize
    let s2: UserSlice<u8> = user_slice_from(a2, 4usize)
    let mut n: usize = 99usize
    unsafe { n = user_copy_in(&mut arr2[0..4], s2) }
    if n != 0usize { return 18i64 }
    if arr2[0] != 10u8 || arr2[3] != 13u8 { return 19i64 }
    return 0i64"#,
    );
    let src = source("pos", "p1_addr_overlap.man", &text);
    let ps = src.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "[p1] --run 应 exit 0：{out}{err}");
    let (c2, mir, e2) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c2, Some(0), "[p1] --emit-mir 应成功：{e2}");
    assert!(
        mir.contains("user_slice_addr("),
        "MIR 应有 user_slice_addr 调用：{mir}"
    );
    let (c3, ir, e3) = run_in(&home, &["--emit-ir", ps]);
    assert_eq!(c3, Some(0), "[p1] --emit-ir 应成功：{e3}");
    assert!(
        ir.contains("@__man_user_copy"),
        "IR 应含 @__man_user_copy helper：{ir}"
    );
    assert!(
        ir.contains("%nover") && ir.contains("ok3"),
        "IR 的 user_copy helper 应含重叠检测（nover/ok3）：{ir}"
    );

    // 2) 类型/arity 负例。
    check_err(
        &home,
        "pos",
        "n1_wrong_type.man",
        &prog(
            &[],
            r#"    let x: usize = user_slice_addr(5i64)
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`user_slice_addr` 的参数必须是 `UserSlice<T>`",
    );
    check_err(
        &home,
        "pos",
        "n2_ptr_not_slice.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let p: UserPtr<u8> = user_ptr_from(a)
    let x: usize = user_slice_addr(p)
    return 0i64"#,
        ),
        "E-TYPE-MISMATCH",
        "`user_slice_addr` 的参数必须是 `UserSlice<T>`",
    );
    check_err(
        &home,
        "pos",
        "n3_arity.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let x: usize = user_slice_addr()
    return 0i64"#,
        ),
        "E-CALL-ARITY",
        "`user_slice_addr` 需要 1 个参数",
    );
    check_err(
        &home,
        "pos",
        "n4_result_type.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let x: i64 = user_slice_addr(s)
    return x"#,
        ),
        "E-TYPE-MISMATCH",
        "`user_slice_addr` 的结果",
    );

    // 3) 正例回归：安全调用（无需 unsafe）+ UserSlice<i64>。
    let text = prog(
        &[],
        r#"    let arr: [i64; 2] = [5i64, 6i64]
    let a: usize = (&arr[0] as *const i64) as usize
    let s: UserSlice<i64> = user_slice_from(a, 2usize)
    let x: usize = user_slice_addr(s)
    if x != a { return 1i64 }
    if !user_slice_in_range(s) { return 2i64 }
    return 0i64"#,
    );
    let (_, _) = run_ok(&home, "pos", "p2_ok_smoke.man", &text);
}

/// 32 位/64 位目标 IR 常量核验：用户地址上限与重叠 helper（R13 32 位目标增量）。
#[test]
fn user_addr_limit_is_target_aware_and_overlap_helper() {
    prepare("ir");
    let home = target_home("ir");
    let src_text = format!(
        "{HDR}
fn probe(p: UserPtr<u8>, s: UserSlice<u8>) bool {{
    return user_ptr_in_range(p) && user_slice_in_range(s)
}}

fn main() i64 {{
    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let p: UserPtr<u8> = user_ptr_from(a)
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    if !probe(p, s) {{ return 1i64 }}
    let mut kb: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let mut out: u8 = 0u8
    let mut st: i64 = 0i64
    unsafe {{
        st = user_copy_in_checked(&mut kb, s)
        st = user_read_checked(s, 0usize, &mut out)
        st = user_write_checked(s, 1usize, 7u8)
    }}
    if st < 0i64 {{ return 2i64 }}
    unsafe {{
        let c: Cap<Mmio<u32>> = cap_from_mmio(a)
        let v: u32 = cap_mmio_read(c, 0usize)
        if v == 0u32 {{ return 3i64 }}
    }}
    return 0i64
}}
"
    );
    let src = source("ir", "limit_probe.man", &src_text);
    let ps = src.to_str().expect("utf8");
    let (c, _out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(c, Some(0), "[limit_probe] --check 应成功：{err}");

    let ir_of = |target: Option<&str>| -> String {
        let out = match target {
            Some(t) => Command::new(lanc())
                .args(["--target", t, "--freestanding", "--emit-ir"])
                .arg(ps)
                .output()
                .expect("跑 lanc 交叉 IR"),
            None => Command::new(lanc())
                .args(["--emit-ir"])
                .arg(ps)
                .output()
                .expect("跑 lanc 宿主 IR"),
        };
        assert!(
            out.status.success(),
            "[{target:?}] --emit-ir 应成功：{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    // 32 位目标：2^31（2147483648）；不得再出现 2^47（140737488351232）。
    let ir32 = ir_of(Some("riscv32-unknown-none-elf"));
    assert!(
        ir32.contains("2147483648"),
        "riscv32 IR 应含 32 位用户上限 2147483648：{ir32}"
    );
    assert!(
        !ir32.contains("140737488351232"),
        "riscv32 IR 不应再出现 64 位上限 140737488351232：{ir32}"
    );
    for needle in [
        "@__man_user_copy",
        "@__man_user_read_chk_",
        "@__man_user_write_chk_",
        "@__man_cap_new",
    ] {
        assert!(ir32.contains(needle), "riscv32 IR 应含 {needle}：{ir32}");
    }
    assert!(
        ir32.contains("%nover") && ir32.contains("ok3"),
        "riscv32 IR 的 copy helper 应含重叠检测（nover/ok3）：{ir32}"
    );
    // 上限出现次数：ptr/slice in_range 内联 + R2 读/写 helper + user_copy helper + cap（new/access）≥ 7 处。
    assert!(
        ir32.matches("2147483648").count() >= 7,
        "riscv32 IR 应在 ptr/slice 范围、R2 helper、copy helper、cap helper 都用 2^31：{ir32}"
    );
    assert!(
        ir32.contains("store i64 2147483648, ptr %ph"),
        "riscv32 的 cap_from_mmio 默认范围上界应为 2^31：{ir32}"
    );

    // 64 位目标：保持 2^47；不得出现 2^31。
    for t in [
        None,
        Some("riscv64-unknown-none-elf"),
        Some("aarch64-unknown-none"),
    ] {
        let ir = ir_of(t);
        assert!(
            ir.contains("140737488351232"),
            "[{t:?}] IR 应含 64 位用户上限 140737488351232：{ir}"
        );
        assert!(
            !ir.contains("2147483648"),
            "[{t:?}] IR 不应出现 32 位上限 2147483648：{ir}"
        );
        assert!(
            ir.contains("store i64 140737488351232, ptr %ph"),
            "[{t:?}] cap_from_mmio 默认范围上界应为 2^47：{ir}"
        );
    }
}
