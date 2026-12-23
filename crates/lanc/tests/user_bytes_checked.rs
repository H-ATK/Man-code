//! GAP-07 新一批 R14（2026-12-20）：字节级严格批量 checked 读写——
//! `user_read_bytes_checked` / `user_write_bytes_checked`（`UserSlice<u8>` + 字节 offset/len + 内核缓冲）。
//!
//! 旧行为（R13 后）：只有 R2 单元素 `user_read_checked`/`user_write_checked`（元素索引，支持任意纯数据 T）
//! 与 R37 批量 `user_copy_in/out_checked`（`min(用户,内核)` 夹取、无字节偏移/严格长度、无重叠语义）；
//! **没有**“按字节偏移 + 严格长度 + 内核 `&mut [u8]`/`&[u8]` 缓冲 + 重叠拒绝”的字节级批量 checked API；
//! 想读用户区第 `offset` 字节起的 `len` 字节只能用 `u8` 单元素循环（无批量/重叠）或 `user_copy_*_checked`
//! （越界会静默夹取为 `min`，不能区分“读全/读短”）。
//!
//! R14 交付：
//! - `user_read_bytes_checked(s: UserSlice<u8>, offset: usize, len: usize, out: &mut [u8]) -> i64`
//! - `user_write_bytes_checked(s: UserSlice<u8>, offset: usize, len: usize, src: &[u8]) -> i64`
//! - 返回 **`0`=成功、`-1`=算术非法/空指针/越界/重叠**（失败**不触碰内存**）；**严格**：`offset+len <= s.len`
//!   且 `len <= 缓冲.len`（不夹取；与 R37 的 `min` 夹取互补）；`offset`/`len` 为**字节**单位；`s` 必须
//!   `UserSlice<u8>`；输出/源必须是 `&mut [u8]`/`&[u8]`（`&mut [u8; N]`/`&[u8; N]` 自动切片化）；
//! - 校验（全部在触碰内存前）：`offset <= len`；`offset+len` 不溢出且 `<= s.len`；`len <= 缓冲.len`；
//!   `len == 0` 直接成功（不 deref；空指针也允许）；非空；`base <= USER_ADDR_LIMIT`；`addr=base+offset`
//!   不回绕；`addr+len` 不回绕且 `<= LIMIT`（R13 目标位宽感知：32 位 2^31 / 64 位 2^47）；
//!   用户区 `[addr, addr+len)` 与内核缓冲 `[buf, buf+len)` **相交 → -1**；逐字节 `align 1` 拷贝；
//! - 必须 `unsafe`；`#[no_alloc]` 允许（纯访问、不分配）；计入 `lanc audit unsafe` 的「用户拷贝」账本并强制理由；
//! - 诊断码仍 **102**（无新码）；内建名仍 **32** 行（BI-09 用户指针族新增 2 个函数名，不新增 BI 编号）。
//!
//! 边界（如实）：仍**无页表/映射/权限/硬件 EFAULT/故障处理**（算术合法范围内坏地址仍 UB；`-1` 不是硬件 EFAULT）；
//! 字节级 API 仅 `u8`（字符串/owned 变体未做）；重叠只检测 user↔kernel 缓冲；`offset`/`len` 为字节（非元素）；
//! 32 位目标只做 **IR 常量核验**（未在 32 位 QEMU 跑用户内存读写）；`validate`/页表/CR3/TOCTOU/DMA/
//! `cap_revoke_all(domain)`、跨包域/syscall 边界仍缺（D90：全部 1.0 必做）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) {
    let d = std::env::temp_dir()
        .join(format!("lanc-user-bytes-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-user-bytes-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-user-bytes-home-{tag}"));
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

/// 正例 + 边界/重叠/`#[no_alloc]` + 负例 + 审计账本：字节级严格批量 checked 读/写。
#[test]
fn bytes_checked_strict_read_write_and_overlap() {
    prepare("pos");
    let home = target_home("pos");

    // 1) 主正例：读/写/越界/零长/空指针/重叠/相邻/无溢出；`--run` 0 + MIR/IR 断言。
    let text = prog(
        &[r#"#[no_alloc]
fn na_read(a: usize, out: &mut [u8]) i64 {
    let s: UserSlice<u8> = user_slice_from(a, 8usize)
    let mut st: i64 = 0i64
    unsafe { st = user_read_bytes_checked(s, 0usize, 4usize, out) }
    return st
}
"#],
        r#"    let mut arr: [u8; 8] = [1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8, 8u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 8usize)
    let mut kb: [u8; 8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
    let mut st: i64 = 0i64
    // 读 offset=2 len=3
    unsafe { st = user_read_bytes_checked(s, 2usize, 3usize, &mut kb) }
    if st != 0i64 { return 1i64 }
    if kb[0] != 3u8 || kb[1] != 4u8 || kb[2] != 5u8 { return 2i64 }
    // 写 offset=1 len=2
    let src: [u8; 2] = [9u8, 10u8]
    unsafe { st = user_write_bytes_checked(s, 1usize, 2usize, &src) }
    if st != 0i64 { return 3i64 }
    if arr[1] != 9u8 || arr[2] != 10u8 { return 4i64 }
    // 越界 offset+len > s.len → -1 且不触碰
    let mut keep: [u8; 8] = [77u8, 77u8, 77u8, 77u8, 77u8, 77u8, 77u8, 77u8]
    unsafe { st = user_read_bytes_checked(s, 6usize, 3usize, &mut keep) }
    if st != -1i64 { return 5i64 }
    if keep[0] != 77u8 { return 6i64 }
    // len > 输出缓冲长度 → -1 且不触碰
    let mut small: [u8; 2] = [0u8, 0u8]
    unsafe { st = user_read_bytes_checked(s, 0usize, 3usize, &mut small) }
    if st != -1i64 { return 7i64 }
    if small[0] != 0u8 { return 8i64 }
    // 零长：offset == s.len 成功；offset > s.len 失败
    unsafe { st = user_read_bytes_checked(s, 8usize, 0usize, &mut small) }
    if st != 0i64 { return 9i64 }
    unsafe { st = user_read_bytes_checked(s, 9usize, 0usize, &mut small) }
    if st != -1i64 { return 10i64 }
    // offset+len 溢出 → -1
    let huge: usize = 18446744073709551615usize
    unsafe { st = user_read_bytes_checked(s, huge, 1usize, &mut small) }
    if st != -1i64 { return 11i64 }
    // 空指针：len>0 → -1；len=0 → 0（不 deref）
    let z: usize = 0usize
    let ns: UserSlice<u8> = user_slice_from(z, 0usize)
    unsafe { st = user_read_bytes_checked(ns, 0usize, 1usize, &mut small) }
    if st != -1i64 { return 12i64 }
    unsafe { st = user_read_bytes_checked(ns, 0usize, 0usize, &mut small) }
    if st != 0i64 { return 13i64 }
    // 重叠读：out = arr[2..5]，用户区 offset=1 len=2 → [arr1,arr3) 与 [arr2,arr5) 相交 → -1 不触碰
    unsafe { st = user_read_bytes_checked(s, 1usize, 2usize, &mut arr[2..5]) }
    if st != -1i64 { return 14i64 }
    if arr[2] != 10u8 || arr[3] != 4u8 { return 15i64 }
    // 写 offset=2 len=2（非重叠）→ 0；arr[2..4] = [1,2]
    let src2: [u8; 2] = [1u8, 2u8]
    unsafe { st = user_write_bytes_checked(s, 2usize, 2usize, &src2) }
    if st != 0i64 { return 16i64 }
    if arr[2] != 1u8 || arr[3] != 2u8 { return 17i64 }
    // 相邻不重叠读：out = arr[4..8]，用户区 offset=0 len=4 → [arr0,arr4) 与 [arr4,arr8) 不交 → 成功
    unsafe { st = user_read_bytes_checked(s, 0usize, 4usize, &mut arr[4..8]) }
    if st != 0i64 { return 18i64 }
    // 复制的是 arr[0..4] = [1, 9, 1, 2]
    if arr[4] != 1u8 || arr[7] != 2u8 { return 19i64 }
    // 写重叠：src = &arr[5..8]（=arr 自身区域），用户区 offset=0 len=3 → 相交 → -1 不触碰
    let mut st2: i64 = 0i64
    unsafe { st2 = user_write_bytes_checked(s, 0usize, 3usize, &arr[1..4]) }
    if st2 != -1i64 { return 20i64 }
    if arr[0] != 1u8 || arr[2] != 1u8 { return 21i64 }
    // no_alloc 正例：读 offset 0 len 4 进独立缓冲
    let mut kb2: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let st3: i64 = na_read(a, &mut kb2)
    if st3 != 0i64 { return 22i64 }
    if kb2[0] != 1u8 || kb2[3] != 2u8 { return 23i64 }
    // 精确边界 offset+len == s.len：offset=4 len=4 → 0 且内容为 arr[4..8]（此前已被相邻读改写为 [1,9,1,2]）
    let mut kb3: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    unsafe { st = user_read_bytes_checked(s, 4usize, 4usize, &mut kb3) }
    if st != 0i64 { return 24i64 }
    if kb3[0] != 1u8 || kb3[3] != 2u8 { return 25i64 }
    return 0i64"#,
    );
    let src = source("pos", "p1_bytes.man", &text);
    let ps = src.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "[p1] --run 应 exit 0：{out}{err}");
    let (c2, mir, e2) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c2, Some(0), "[p1] --emit-mir 应成功：{e2}");
    assert!(
        mir.contains("user_read_bytes_checked(") && mir.contains("user_write_bytes_checked("),
        "MIR 应含字节 checked 读/写：{mir}"
    );
    let (c3, ir, e3) = run_in(&home, &["--emit-ir", ps]);
    assert_eq!(c3, Some(0), "[p1] --emit-ir 应成功：{e3}");
    for needle in [
        "@__man_user_read_bytes_chk",
        "@__man_user_write_bytes_chk",
        "%allok",
        "%nover",
        "%ovchk",
    ] {
        assert!(ir.contains(needle), "IR 应含 {needle}：{ir}");
    }

    // 2) 上限/越界边界（不触碰内存的算术拒绝）：end > LIMIT、base > LIMIT、写越界/写零长/写溢出/写空指针。
    let text = prog(
        &[],
        r#"    let mut arr: [u8; 8] = [1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8, 8u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 8usize)
    let mut kb: [u8; 8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
    let mut st: i64 = 0i64
    // base = LIMIT - 4；len=8 → end > LIMIT → -1（不触碰）
    let lim: usize = 140737488351232usize
    let ns: UserSlice<u8> = user_slice_from(lim - 4usize, 8usize)
    unsafe { st = user_read_bytes_checked(ns, 0usize, 8usize, &mut kb) }
    if st != -1i64 { return 1i64 }
    // base > LIMIT → -1
    let bs: UserSlice<u8> = user_slice_from(lim + 4096usize, 8usize)
    unsafe { st = user_read_bytes_checked(bs, 0usize, 1usize, &mut kb) }
    if st != -1i64 { return 2i64 }
    // 写：len > src 缓冲长度 → -1 且不触碰
    let small: [u8; 2] = [1u8, 2u8]
    unsafe { st = user_write_bytes_checked(s, 0usize, 3usize, &small) }
    if st != -1i64 { return 3i64 }
    if arr[0] != 1u8 { return 4i64 }
    // 写零长：offset == s.len → 0
    unsafe { st = user_write_bytes_checked(s, 8usize, 0usize, &small) }
    if st != 0i64 { return 5i64 }
    // 写溢出 offset=huge → -1
    let huge: usize = 18446744073709551615usize
    unsafe { st = user_write_bytes_checked(s, huge, 1usize, &small) }
    if st != -1i64 { return 6i64 }
    // 写越界 offset+len > s.len → -1
    unsafe { st = user_write_bytes_checked(s, 7usize, 2usize, &small) }
    if st != -1i64 { return 7i64 }
    // 写空指针 len>0 → -1
    let z: usize = 0usize
    let nsl: UserSlice<u8> = user_slice_from(z, 0usize)
    unsafe { st = user_write_bytes_checked(nsl, 0usize, 1usize, &small) }
    if st != -1i64 { return 8i64 }
    // 写零长空指针 → 0
    unsafe { st = user_write_bytes_checked(nsl, 0usize, 0usize, &small) }
    if st != 0i64 { return 9i64 }
    return 0i64"#,
    );
    let src = source("pos", "p2_edges.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "[p2] 边界 --run 应 exit 0：{out}{err}");

    // 3) 负例：非 unsafe / 元素类型 / 缓冲类型 / offset 类型 / arity / UserPtr。
    check_err(
        &home,
        "pos",
        "n1_unsafe.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let mut out: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let st: i64 = user_read_bytes_checked(s, 0usize, 4usize, &mut out)
    return st"#,
        ),
        "E-UNSAFE-REQUIRED",
        "`user_read_bytes_checked` 必须在 `unsafe` 块内调用",
    );
    check_err(
        &home,
        "pos",
        "n2_wrong_elem.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<i64> = user_slice_from(a, 2usize)
    let mut out: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let mut st: i64 = 0i64
    unsafe { st = user_read_bytes_checked(s, 0usize, 4usize, &mut out) }
    return st"#,
        ),
        "E-TYPE-MISMATCH",
        "`user_read_bytes_checked` 的第一参数必须是 `UserSlice<u8>`",
    );
    check_err(
        &home,
        "pos",
        "n3_ptr.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let p: UserPtr<u8> = user_ptr_from(a)
    let mut out: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let mut st: i64 = 0i64
    unsafe { st = user_read_bytes_checked(p, 0usize, 1usize, &mut out) }
    return st"#,
        ),
        "E-TYPE-MISMATCH",
        "第一参数必须是 `UserSlice<u8>`",
    );
    check_err(
        &home,
        "pos",
        "n4_offset_i64.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let mut out: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let mut st: i64 = 0i64
    unsafe { st = user_read_bytes_checked(s, 0i64, 1usize, &mut out) }
    return st"#,
        ),
        "E-TYPE-MISMATCH",
        "`user_read_bytes_checked` 的 offset（字节偏移）",
    );
    check_err(
        &home,
        "pos",
        "n5_out_i64.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let mut out: [i64; 2] = [0i64, 0i64]
    let mut st: i64 = 0i64
    unsafe { st = user_read_bytes_checked(s, 0usize, 1usize, &mut out) }
    return st"#,
        ),
        "E-TYPE-MISMATCH",
        "的输出缓冲需要 `&mut [u8]`",
    );
    check_err(
        &home,
        "pos",
        "n6_src_i64.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let src: [i64; 2] = [1i64, 2i64]
    let mut st: i64 = 0i64
    unsafe { st = user_write_bytes_checked(s, 0usize, 1usize, &src) }
    return st"#,
        ),
        "E-TYPE-MISMATCH",
        "的源缓冲需要 `&[u8]`",
    );
    check_err(
        &home,
        "pos",
        "n7_arity.man",
        &prog(
            &[],
            r#"    let arr: [u8; 4] = [1u8, 2u8, 3u8, 4u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let mut out: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let mut st: i64 = 0i64
    unsafe { st = user_read_bytes_checked(s, 0usize, &mut out) }
    return st"#,
        ),
        "E-CALL-ARITY",
        "`user_read_bytes_checked` 需要 4 个参数",
    );

    // 4) 审计账本：字节级 checked 读/写计入「用户拷贝」并强制理由。
    let audit_src = format!(
        "{HDR}fn bad(a: usize) i64 {{
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let mut kb: [u8; 4] = [0u8, 0u8, 0u8, 0u8]
    let mut st: i64 = 0i64
    unsafe {{ st = user_read_bytes_checked(s, 0usize, 4usize, &mut kb) }}
    return st
}}

#[unsafe(reason = \"用户内存边界；字节级严格长度/重叠由 helper 算术校验（0=成功、-1=非法）\")]
fn good(a: usize) i64 {{
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let src: [u8; 2] = [7u8, 8u8]
    let mut st: i64 = 0i64
    unsafe {{ st = user_write_bytes_checked(s, 0usize, 2usize, &src) }}
    return st
}}
"
    );
    let audit_path = source("pos", "audit_bytes.man", &audit_src);
    let out = Command::new(lanc())
        .args(["audit", "unsafe"])
        .arg(&audit_path)
        .output()
        .expect("跑 lanc audit unsafe");
    assert!(
        !out.status.success(),
        "缺理由的字节 checked 读/写应审计失败"
    );
    let so = String::from_utf8_lossy(&out.stdout).to_string();
    let se = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(se.contains("E-UNSAFE-REASON"), "应报 E-UNSAFE-REASON：{se}");
    assert!(
        so.contains("bad") && so.contains("缺理由"),
        "bad 应缺理由：{so}"
    );
    assert!(
        so.contains("good") && so.contains("[OK]"),
        "good（带理由）应审计通过：{so}"
    );
}

/// 32 位/64 位目标 IR：字节 helper 的目标位宽感知上限（2^31 / 2^47）+ 重叠检测指令。
#[test]
fn bytes_helpers_are_target_aware_and_check_overlap() {
    prepare("ir");
    let home = target_home("ir");
    // 32 位安全源码（无 u64 大常量）：读 + 写各一次，确保两个 helper 都发射。
    let src_text = format!(
        "{HDR}fn main() i64 {{
    let arr: [u8; 8] = [1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8, 8u8]
    let a: usize = (&arr[0] as *const u8) as usize
    let s: UserSlice<u8> = user_slice_from(a, 8usize)
    let mut kb: [u8; 8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
    let mut st: i64 = 0i64
    unsafe {{ st = user_read_bytes_checked(s, 0usize, 4usize, &mut kb) }}
    if st != 0i64 {{ return 1i64 }}
    let src: [u8; 2] = [9u8, 10u8]
    unsafe {{ st = user_write_bytes_checked(s, 1usize, 2usize, &src) }}
    if st != 0i64 {{ return 2i64 }}
    return 0i64
}}
"
    );
    let src = source("ir", "bytes_ir.man", &src_text);
    let ps = src.to_str().expect("utf8");
    let (c, _out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(c, Some(0), "[bytes_ir] --check 应成功：{err}");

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

    // 32 位：两个 helper 都用 2^31；不出现 2^47；含重叠检测与零长直通。
    let ir32 = ir_of(Some("riscv32-unknown-none-elf"));
    assert!(
        ir32.contains("@__man_user_read_bytes_chk") && ir32.contains("@__man_user_write_bytes_chk"),
        "riscv32 IR 应含两个字节 helper：{ir32}"
    );
    assert!(
        ir32.contains("2147483648"),
        "riscv32 字节 helper 应用 32 位上限 2147483648：{ir32}"
    );
    assert!(
        !ir32.contains("140737488351232"),
        "riscv32 IR 不应出现 64 位上限 140737488351232：{ir32}"
    );
    // 每个 helper：blim + le 各 1 处 → 2 个 helper 至少 4 处 2^31。
    assert!(
        ir32.matches("2147483648").count() >= 4,
        "riscv32 两个字节 helper 应各有 blim/le 两处 2^31：{ir32}"
    );
    for needle in ["%ovchk", "%zerochk", "%ovl", "%nover", "%allok"] {
        assert!(
            ir32.contains(needle),
            "riscv32 字节 helper 应含 {needle}：{ir32}"
        );
    }

    // 64 位：保持 2^47；不出现 2^31。
    for t in [
        None,
        Some("riscv64-unknown-none-elf"),
        Some("aarch64-unknown-none"),
    ] {
        let ir = ir_of(t);
        assert!(
            ir.contains("@__man_user_read_bytes_chk") && ir.contains("@__man_user_write_bytes_chk"),
            "[{t:?}] IR 应含两个字节 helper：{ir}"
        );
        assert!(
            ir.contains("140737488351232"),
            "[{t:?}] 字节 helper 应用 64 位上限 140737488351232：{ir}"
        );
        assert!(
            !ir.contains("2147483648"),
            "[{t:?}] 不应出现 32 位上限 2147483648：{ir}"
        );
        assert!(
            ir.matches("140737488351232").count() >= 4,
            "[{t:?}] 两个字节 helper 应各有 blim/le 两处 2^47：{ir}"
        );
    }
}
