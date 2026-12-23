//! GAP-07 新一批 R2（2026-12-20）：`user_read_checked` / `user_write_checked`——checked 单元素
//! 用户内存读/写（`i64` 状态：`0`=成功、`-1`=算术非法/空指针/索引越界，失败不触碰内存）。
//!
//! 语义（如实边界）：
//! - `user_read_checked(s: UserSlice<T>, index: usize, out: &mut T) -> i64`：`index < s.len` 且范围合法时
//!   把用户内存第 `index` 个元素读入 `*out` 并返回 `0`；否则返回 `-1`（`*out` 保持原值）。
//! - `user_write_checked(s: UserSlice<T>, index: usize, value: T) -> i64`：把 `value` 写入用户内存第
//!   `index` 个元素并返回 `0`；否则返回 `-1`（用户内存不被触碰）。
//! - 元素 `T` = 可复制纯数据（标量/纯数据 struct·enum/数组/元组；拒 String/Vec/Box/UserPtr/引用/指针/令牌），
//!   且大小必须 > 0（不支持零大小类型如 `()`）；`index: usize`；读的 `out` 必须 `&mut T`；必须 `unsafe`；
//!   `#[no_alloc]` 允许（纯访问、不分配）；`*_checked` 计入 `lanc audit unsafe` 的「用户拷贝」账本并强制理由。
//! - **仍无页表/映射/权限/硬件故障校验**：`-1` 只代表**算术**范围非法/空指针/`index >= s.len`；算术合法范围内
//!   的坏地址仍 UB（由 `unsafe` 调用方与后续 `validate`/页表负责）；元素 load/store 用户内存用 `align 1`
//!   （未对齐安全，与 `user_copy` 逐字节一致）；`*out` 用自然对齐。
//! - 与 `user_copy_in_checked/out_checked`（R37）互补：R37 = 批量拷贝 `min(len)`；R2 = 按索引单元素读/写
//!   + 越界判定（`index >= s.len`）。`user_ptr_in_range`/`user_slice_in_range` 仍可先做纯算术预检。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-user-rw-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-user-rw-home-{tag}"));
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

/// 正向：有效读/写、越界、空指针、end>LIMIT、地址过大、`no_alloc`、聚合元素 `Pair`；
/// IR 证据：按元素 helper `@__man_user_read_chk_*`/`@__man_user_write_chk_*`（`align 1` + `ret i64 -1`）。
#[test]
fn user_read_write_checked_roundtrip_and_efault() {
    prepare("pos");
    let home = target_home("pos");
    let src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    a: i64,
    b: i64
}

#[no_alloc]
fn rd_na(s: UserSlice<i64>, out: &mut i64) i64 {
    let mut st: i64 = 0i64
    unsafe { st = user_read_checked(s, 0usize, out) }
    return st
}

fn main() i64 {
    let mut arr: [i64; 4] = [10i64, 20i64, 30i64, 40i64]
    let base: usize = (&arr[0] as *const i64) as usize
    let s: UserSlice<i64> = user_slice_from(base, 4usize)
    let mut out: i64 = 0i64
    let mut st: i64 = 0i64
    // 1. 有效读：idx 2 → 30
    unsafe { st = user_read_checked(s, 2usize, &mut out) }
    if st != 0i64 || out != 30i64 { return 1i64 }
    // 2. 越界（index >= len）：-1 且 out 不被触碰
    let mut keep: i64 = 7i64
    unsafe { st = user_read_checked(s, 4usize, &mut keep) }
    if st != -1i64 || keep != 7i64 { return 2i64 }
    // 3. 空指针：-1
    let sn: UserSlice<i64> = user_slice_from(0usize, 4usize)
    unsafe { st = user_read_checked(sn, 0usize, &mut keep) }
    if st != -1i64 || keep != 7i64 { return 3i64 }
    // 4. end > USER_ADDR_LIMIT：-1
    let slim: UserSlice<i64> = user_slice_from(140737488351232usize, 2usize)
    unsafe { st = user_read_checked(slim, 0usize, &mut keep) }
    if st != -1i64 || keep != 7i64 { return 4i64 }
    // 5. 地址过大（> LIMIT）：-1
    let sbig: UserSlice<i64> = user_slice_from(18446744073709551610usize, 1usize)
    unsafe { st = user_read_checked(sbig, 0usize, &mut keep) }
    if st != -1i64 || keep != 7i64 { return 5i64 }
    // 6. 有效写：idx 1 ← 99
    unsafe { st = user_write_checked(s, 1usize, 99i64) }
    if st != 0i64 || arr[1] != 99i64 { return 6i64 }
    // 7. 越界写：-1 且数组不被触碰
    unsafe { st = user_write_checked(s, 4usize, 123i64) }
    if st != -1i64 || arr[3] != 40i64 { return 7i64 }
    // 8. 空指针写：-1
    unsafe { st = user_write_checked(sn, 0usize, 5i64) }
    if st != -1i64 { return 8i64 }
    // 9. 聚合元素 Pair：有效读
    let mut ps: [Pair; 2] = [Pair(1i64, 2i64), Pair(3i64, 4i64)]
    let pbase: usize = (&ps[0] as *const Pair) as usize
    let sp: UserSlice<Pair> = user_slice_from(pbase, 2usize)
    let mut pr: Pair = Pair(0i64, 0i64)
    unsafe { st = user_read_checked(sp, 1usize, &mut pr) }
    if st != 0i64 || pr.a != 3i64 || pr.b != 4i64 { return 9i64 }
    // 10. 聚合元素 Pair：有效写
    unsafe { st = user_write_checked(sp, 0usize, Pair(9i64, 8i64)) }
    if st != 0i64 || ps[0].a != 9i64 || ps[0].b != 8i64 { return 10i64 }
    // 11. 聚合越界读：-1 且 out 不被触碰
    unsafe { st = user_read_checked(sp, 2usize, &mut pr) }
    if st != -1i64 || pr.a != 3i64 || pr.b != 4i64 { return 11i64 }
    // 12. no_alloc 下允许：读 idx 0（arr[0]=10）
    if rd_na(s, &mut out) != 0i64 || out != 10i64 { return 12i64 }
    return 0i64
}
"#;
    let p = source("pos", "user_rw_checked_positive.man", src);
    let ps = p.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(
        c,
        Some(0),
        "user_read/write_checked 正向应通过检查：{out}{err}"
    );
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(
        c,
        Some(0),
        "user_read/write_checked 正向应运行返回 0：{out}{err}"
    );

    // IR 证据：按元素 helper（含越界/范围校验、align 1、ret -1）与调用点
    let (c, ir, err) = run_in(&home, &["--emit-ir", ps]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    for needle in [
        "define i64 @__man_user_read_chk_",
        "define i64 @__man_user_write_chk_",
        "call i64 @__man_user_read_chk_",
        "call i64 @__man_user_write_chk_",
        "ret i64 -1",
        "align 1",
    ] {
        assert!(
            ir.contains(needle),
            "IR 应含 `{needle}`（R2 checked 读/写证据）"
        );
    }
    // MIR 证据：两个 rvalue 与 i64 结果
    let (c, mir, err) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c, Some(0), "emit-mir 应成功：{err}");
    assert!(
        mir.contains("user_read_checked("),
        "MIR 应显示 user_read_checked：{mir}"
    );
    assert!(
        mir.contains("user_write_checked("),
        "MIR 应显示 user_write_checked：{mir}"
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// 负向：unsafe 要求 / arity / 两端类型 / 非纯数据或零大小元素 / 索引·输出·值类型 / 结果 i64 /
/// 丢弃 / `&out` 与 `&mut out` 借用冲突；审计：计入「用户拷贝」并强制理由。
#[test]
fn user_read_write_checked_rules_and_audit() {
    prepare("rules");
    let home = target_home("rules");
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "rw_read_no_unsafe.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut out: i64 = 0i64\n    let st = user_read_checked(s, 0usize, &mut out)\n    return st\n}\n",
            "E-UNSAFE-REQUIRED",
            "`user_read_checked` 必须在 `unsafe` 块内调用",
        ),
        (
            "rw_write_no_unsafe.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let st = user_write_checked(s, 0usize, 1i64)\n    return st\n}\n",
            "E-UNSAFE-REQUIRED",
            "`user_write_checked` 必须在 `unsafe` 块内调用",
        ),
        (
            "rw_read_arity.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut out: i64 = 0i64\n    unsafe { let st = user_read_checked(s, 0usize) }\n    return 0i64\n}\n",
            "E-CALL-ARITY",
            "`user_read_checked` 需要 3 个参数：`user_read_checked(user_slice, index, out)`",
        ),
        (
            "rw_write_arity.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    unsafe { let st = user_write_checked(s, 0usize) }\n    return 0i64\n}\n",
            "E-CALL-ARITY",
            "`user_write_checked` 需要 3 个参数：`user_write_checked(user_slice, index, value)`",
        ),
        (
            "rw_wrong_slice.man",
            "fn f() i64 {\n    let mut out: i64 = 0i64\n    let x: i64 = 1i64\n    unsafe { let st = user_read_checked(x, 0usize, &mut out) }\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`user_read_checked` 的第一个参数必须是 `UserSlice<T>`",
        ),
        (
            "rw_nonpure_elem.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<String> = user_slice_from(a, 1usize)\n    let mut out: String = string_new()\n    unsafe { let st = user_read_checked(s, 0usize, &mut out) }\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "`user_read_checked` 的元素只支持可复制纯数据",
        ),
        (
            "rw_zero_size_elem.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<()> = user_slice_from(a, 1usize)\n    let mut out: i64 = 0i64\n    unsafe { let st = user_read_checked(s, 0usize, &mut out) }\n    return 0i64\n}\n",
            "E-UNSUPPORTED",
            "`user_read_checked` 的元素大小必须大于 0",
        ),
        (
            "rw_index_ty.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut out: i64 = 0i64\n    unsafe { let st = user_read_checked(s, 0i32, &mut out) }\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`user_read_checked` 的索引需要 `u64`",
        ),
        (
            "rw_out_shared_ref.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let out: i64 = 0i64\n    unsafe { let st = user_read_checked(s, 0usize, &out) }\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`user_read_checked` 的输出需要 `&mut i64`，却得到 `&i64`",
        ),
        (
            "rw_out_value.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let out: i64 = 0i64\n    unsafe { let st = user_read_checked(s, 0usize, out) }\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`user_read_checked` 的输出需要 `&mut i64`",
        ),
        (
            "rw_value_ty.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    unsafe { let st = user_write_checked(s, 0usize, 1i32) }\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`user_write_checked` 的值需要 `i64`，却得到 `i32`",
        ),
        (
            "rw_result_ty.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut out: i64 = 0i64\n    let mut n: usize = 0usize\n    unsafe { n = user_read_checked(s, 0usize, &mut out) }\n    return 0i64\n}\n",
            "E-TYPE-MISMATCH",
            "`user_read_checked` 的结果需要",
        ),
        (
            "rw_discard_result.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut out: i64 = 0i64\n    unsafe {\n        user_read_checked(s, 0usize, &mut out)\n        let x = 1i64\n        if x == 0i64 { }\n    }\n    return 0i64\n}\n",
            "E-UNUSED-RESULT",
            "结果被丢弃",
        ),
        (
            "rw_borrow_conflict.man",
            "fn f(a: usize) i64 {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut out: i64 = 0i64\n    let r = &out\n    let mut st: i64 = 0i64\n    unsafe { st = user_read_checked(s, 0usize, &mut out) }\n    let b = r as *const i64 as usize\n    if b == 0usize || st != 0i64 { return 1i64 }\n    return 0i64\n}\n",
            "E-BORROW-CONFLICT",
            "`&out` 与 `&mut out` 冲突",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("rules", name, &format!("{header}{body}"));
        let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }

    // 审计：`*_checked` 读/写都计入「用户拷贝」账本并强制理由
    let audit_src = format!(
        "{header}fn bad(a: usize) i64 {{
    let s: UserSlice<i64> = user_slice_from(a, 2usize)
    let mut out: i64 = 0i64
    let mut st: i64 = 0i64
    unsafe {{ st = user_read_checked(s, 0usize, &mut out) }}
    return st
}}

#[unsafe(reason = \"用户内存边界；范围/越界由 helper 算术校验（0=成功、-1=非法）\")]
fn good(a: usize) i64 {{
    let s: UserSlice<i64> = user_slice_from(a, 2usize)
    let mut st: i64 = 0i64
    unsafe {{ st = user_write_checked(s, 0usize, 1i64) }}
    return st
}}

fn both(a: usize) i64 {{
    let s: UserSlice<i64> = user_slice_from(a, 2usize)
    let mut out: i64 = 0i64
    let mut st: i64 = 0i64
    unsafe {{
        st = user_read_checked(s, 0usize, &mut out)
        st = user_write_checked(s, 1usize, out)
    }}
    return st
}}
"
    );
    let audit_path = source("rules", "audit_user_rw.man", &audit_src);
    let out = Command::new(lanc())
        .args(["audit", "unsafe"])
        .arg(&audit_path)
        .output()
        .expect("跑 lanc audit unsafe");
    assert!(!out.status.success(), "缺理由的 checked 读/写应审计失败");
    let so = String::from_utf8_lossy(&out.stdout).to_string();
    let se = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(se.contains("E-UNSAFE-REASON"), "应报 E-UNSAFE-REASON：{se}");
    assert!(
        so.contains("bad") && so.contains("缺理由"),
        "bad 应缺理由：{so}"
    );
    assert!(
        so.contains("good") && so.contains("[OK]"),
        "good 应 OK：{so}"
    );
    assert!(
        so.contains("用户拷贝  1"),
        "read/write 各计 1 次用户拷贝：{so}"
    );
    assert!(
        so.contains("用户拷贝  2"),
        "both（read+write）应计 2 次用户拷贝：{so}"
    );

    let _ = std::fs::remove_dir_all(&home);
}
