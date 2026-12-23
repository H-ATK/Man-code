//! GAP-07 主线 R29（2026-12-19）：`user_ptr_in_range` / `user_slice_in_range`——用户地址**范围算术**校验。
//!
//! 语义（第一刀，边界如实）：
//! - `user_ptr_in_range(p: UserPtr<T>) -> bool`：`p != 0 && p <= USER_ADDR_LIMIT`
//!   （`USER_ADDR_LIMIT = 0x0000_7FFF_FFFF_F000` = 140737488351232，x86_64 4K 页用户半区最高页基址）；
//! - `user_slice_in_range(s: UserSlice<T>) -> bool`：`len == 0`（或元素大小为 0）恒真；否则要求
//!   `len * size_of::<T>()` 不溢出、`ptr != 0`、`end = ptr + len*size` 不回绕且 `end <= USER_ADDR_LIMIT`；
//! - **纯算术、不访问内存、不需要 `unsafe`**：`#[no_alloc]`/ISR 可用；`dce` 视为纯计算；
//!   **不验证映射/权限/页表**（范围内的坏地址仍 UB；`validate`/页表 = GAP-07 后续轮）；
//! - `user_copy_in`/`user_copy_out`（R28）现在**先做同样的范围校验（fail-closed）**：空指针/`n*size`
//!   溢出/`addr+bytes` 回绕/`end > LIMIT` → 返回 0 且**不触碰内存**（空拷贝或非法均返回 0，无法区分，
//!   后续 `validate`/EFAULT 协议细化）；范围内的合法地址照常拷贝并返回元素数。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-user-range-{}", std::process::id()))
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

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-user-range-home-{tag}"));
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

/// 正向：合法地址/边界（`LIMIT-8` + 1 个 i64 恰好到 LIMIT）/空指针/零长/溢出/超上限；
/// `user_copy_in`/`user_copy_out` fail-closed（非法范围 → 0 且缓冲不变；合法范围照常拷贝）；
/// `#[no_alloc]` 纯算术允许。
const USER_RANGE_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

const LIMIT: usize = 140737488351232usize

#[no_alloc]
fn no_alloc_range(a: usize) bool {
    let p: UserPtr<u8> = user_ptr_from(a)
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    return user_ptr_in_range(p) && user_slice_in_range(s)
}

fn main() i64 {
    let mut buf: [i64; 4] = [1i64, 2i64, 3i64, 4i64]
    let base: usize = (&buf[0] as *const i64) as usize
    let s: UserSlice<i64> = user_slice_from(base, 4usize)
    if !user_slice_in_range(s) { return 1i64 }
    let p: UserPtr<i64> = user_ptr_from(base)
    if !user_ptr_in_range(p) { return 2i64 }

    // 空指针：指针不在范围；切片 len=0 视为空（无访问）→ 在范围
    let z: usize = 0usize
    let np: UserPtr<i64> = user_ptr_from(z)
    if user_ptr_in_range(np) { return 3i64 }
    let ns: UserSlice<i64> = user_slice_from(z, 4usize)
    if user_slice_in_range(ns) { return 4i64 }
    let es: UserSlice<i64> = user_slice_from(z, 0usize)
    if !user_slice_in_range(es) { return 5i64 }

    // 溢出 / 超上限
    let huge: usize = 18446744073709551615usize
    let hs: UserSlice<i64> = user_slice_from(base, huge)
    if user_slice_in_range(hs) { return 6i64 }
    let hp: UserPtr<i64> = user_ptr_from(huge)
    if user_ptr_in_range(hp) { return 7i64 }
    let top: usize = LIMIT - 8usize
    let near: UserPtr<i64> = user_ptr_from(top)
    if !user_ptr_in_range(near) { return 8i64 }
    let ends_at_limit: UserSlice<i64> = user_slice_from(top, 1usize)
    if !user_slice_in_range(ends_at_limit) { return 9i64 }
    let one_past: UserSlice<i64> = user_slice_from(top, 2usize)
    if user_slice_in_range(one_past) { return 10i64 }
    let at_limit: UserPtr<i64> = user_ptr_from(LIMIT)
    if !user_ptr_in_range(at_limit) { return 11i64 }
    let over_limit: UserPtr<i64> = user_ptr_from(LIMIT + 1usize)
    if user_ptr_in_range(over_limit) { return 12i64 }

    // copy fail-closed：空/越界/回绕 slice → 返回 0 且内核缓冲不被写
    let mut kb: [i64; 4] = [7i64, 7i64, 7i64, 7i64]
    let bad_null: UserSlice<i64> = user_slice_from(z, 4usize)
    let mut n: usize = 99usize
    unsafe { n = user_copy_in(&mut kb, bad_null) }
    if n != 0usize || kb[0] != 7i64 { return 13i64 }
    let bad_top: UserSlice<i64> = user_slice_from(LIMIT, 1usize)
    unsafe { n = user_copy_in(&mut kb, bad_top) }
    if n != 0usize || kb[0] != 7i64 { return 14i64 }
    let bad_wrap: UserSlice<i64> = user_slice_from(huge - 8usize, 2usize)
    unsafe { n = user_copy_in(&mut kb, bad_wrap) }
    if n != 0usize || kb[0] != 7i64 { return 15i64 }
    // copy_out 同样 fail-closed
    let mut ko: [i64; 2] = [5i64, 6i64]
    unsafe { n = user_copy_out(bad_null, &ko) }
    if n != 0usize { return 16i64 }

    // 合法 copy 仍工作（范围校验通过）：用户 2 个 i64 → 缓冲 4 个
    let good: UserSlice<i64> = user_slice_from(base, 2usize)
    unsafe { n = user_copy_in(&mut kb, good) }
    if n != 2usize || kb[0] != 1i64 || kb[1] != 2i64 || kb[2] != 7i64 { return 17i64 }

    // 合法 copy_out
    let good2: UserSlice<i64> = user_slice_from(base, 2usize)
    unsafe { n = user_copy_out(good2, &ko) }
    if n != 2usize || buf[0] != 5i64 || buf[1] != 6i64 || buf[2] != 3i64 { return 18i64 }

    // no_alloc 纯算术
    let _r = no_alloc_range(base)

    return 0i64
}
"#;

#[test]
fn user_range_checks_are_arithmetic_and_copy_fails_closed() {
    prepare("pos");
    let src = source("pos", "user_range_positive.man", USER_RANGE_POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "user_range 正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负向：参数类型（`UserPtr<T>` vs `UserSlice<T>` vs `usize`）、arity、结果类型（`bool` 不能当 `i64`/`usize`）。
#[test]
fn user_range_type_and_arity_rules() {
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "user_range_ptr_arg_slice.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 4usize)\n    let x = user_ptr_in_range(s)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_ptr_in_range` 的参数必须是 `UserPtr<T>`，这里是 `UserSlice<i64>`",
        ),
        (
            "user_range_slice_arg_ptr.man",
            "fn f(a: usize) {\n    let p: UserPtr<i64> = user_ptr_from(a)\n    let x = user_slice_in_range(p)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_slice_in_range` 的参数必须是 `UserSlice<T>`，这里是 `UserPtr<i64>`",
        ),
        (
            "user_range_ptr_arg_usize.man",
            "fn f(a: usize) {\n    let x = user_ptr_in_range(a)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_ptr_in_range` 的参数必须是 `UserPtr<T>`，这里是 `u64`",
        ),
        (
            "user_range_ptr_arity0.man",
            "fn f() {\n    let x = user_ptr_in_range()\n}\n",
            "E-CALL-ARITY",
            "`user_ptr_in_range` 需要 1 个参数",
        ),
        (
            "user_range_slice_arity2.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 4usize)\n    let x = user_slice_in_range(s, s)\n}\n",
            "E-CALL-ARITY",
            "`user_slice_in_range` 需要 1 个参数",
        ),
        (
            "user_range_ptr_ret_i64.man",
            "fn f(a: usize) {\n    let p: UserPtr<i64> = user_ptr_from(a)\n    let x: i64 = user_ptr_in_range(p)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_ptr_in_range` 的结果需要 `i64`，却得到 `bool`",
        ),
        (
            "user_range_slice_ret_i64.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 4usize)\n    let x: i64 = user_slice_in_range(s)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_slice_in_range` 的结果需要 `i64`，却得到 `bool`",
        ),
        (
            "user_range_ptr_ret_usize.man",
            "fn f(a: usize) {\n    let p: UserPtr<i64> = user_ptr_from(a)\n    let x: usize = user_ptr_in_range(p)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_ptr_in_range` 的结果需要 `u64`，却得到 `bool`",
        ),
    ];
    prepare("rules");
    for (name, body, code, needle) in cases {
        let src = source("rules", name, &format!("{header}{body}"));
        let (exit, _out, err) = run_in(
            &target_home("rules"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}
