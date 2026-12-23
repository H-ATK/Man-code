//! GAP-07 主线 R34（2026-12-19）：Cap 生命周期“最小但完整”协议（OQ-U-10 已裁决，19 §4.12）。
//!
//! 实现面：`cap_derive(&parent, read, write, off, len)`（派生；权限/范围 ⊆ 父）、
//! `cap_revoke(cap)`（显式撤销：自身+全部派生子树失效；消费句柄）、Cap 作用域退出**自动撤销**
//! （Drop glue → revoke；无任务原语前作为“任务退出自动撤销”的当前载体）、epoch 世代 +
//! `cap_mmio_read/write` 访问前校验 → 有定义失败（运行期 `E-CAP-REVOKED`，`call @l.panic`）、
//! `cap_valid(&cap)` 安全查询、`lanc audit unsafe` 把 `cap_derive`/`cap_revoke` 计入 Cap 账本并强制理由。
//!
//! 边界（如实）：页表/映射权限、`validate`/EFAULT、在途 DMA/IOMMU、MMIO 解映射/任务重启等仍是
//! GAP-07/GL-04d 其余 Gate-L P0 项；`cap_revoke_all(domain)` 按域批量 API 后置（当前无任务/域模型）；
//! `cap_derive` 的权限/范围是**运行期**校验（父权限位/父范围），不是编译期静态证明。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-cap-lifecycle-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-cap-lifecycle-home-{tag}"));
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

/// 正向运行（panic handler 不会触发；返回 0）。
const POS_HEADER: &str = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
"#;

/// 失败语义：panic handler 直接 exit(9) → 运行期有定义失败可观察。
const FAIL_HEADER: &str = r#"#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern "C" fn exit(code: i32)
"#;

const MAIN_PROLOGUE: &str = r#"fn main() i64 {
    let mut x: u32 = 7u32
    let addr: usize = (&mut x as *mut u32) as usize
"#;

/// 正向：根读写 → 派生只读子窗 → 子读写校验 → `cap_valid` → 撤销父 → 子失效；
/// 撤销子不影响父；helper 退出自动撤销子（父仍有效）；派生句柄可返回/移动。
#[test]
fn cap_lifecycle_runs_and_auto_revokes() {
    prepare("pos");
    let home = target_home("pos");

    // 1. 基本闭环：根读写 + 派生只读子 + cap_valid + 撤销父 → 子失效
    let basic = format!(
        "{POS_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let v = cap_mmio_read(parent, 0usize)
        if v != 7u32 {{ return 1i64 }}
        cap_mmio_write(parent, 0usize, 42u32)
        if x != 42u32 {{ return 2i64 }}
        let child: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        let w = cap_mmio_read(child, 0usize)
        if w != 42u32 {{ return 3i64 }}
        if !cap_valid(&child) {{ return 4i64 }}
        if !cap_valid(&parent) {{ return 5i64 }}
        cap_revoke(parent)
        if cap_valid(&child) {{ return 6i64 }}
    }}
    return 0i64
}}
"
    );
    let p = source("pos", "cap_basic.man", &basic);
    let (code, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "cap 基本闭环应通过检查：{out}{err}");
    let (code, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "cap 基本闭环应运行返回 0：{out}{err}");

    // 2. 撤销子 → 父仍有效，可再派生
    let revoke_child = format!(
        "{POS_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let c1: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        cap_revoke(c1)
        if !cap_valid(&parent) {{ return 1i64 }}
        let c2: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        let w = cap_mmio_read(c2, 0usize)
        if w != 7u32 {{ return 2i64 }}
    }}
    return 0i64
}}
"
    );
    let p = source("pos", "cap_revoke_child.man", &revoke_child);
    let (code, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "撤销子不应影响父：{out}{err}");

    // 3. helper 内派生的子句柄在 helper 返回时自动撤销（Drop glue）——父仍有效、可再派生
    let auto = format!(
        "{POS_HEADER}fn helper(p: &Cap<Mmio<u32>>) i64 {{
    unsafe {{
        let c: Cap<Mmio<u32>> = cap_derive(p, true, false, 0usize, 4usize)
        let w = cap_mmio_read(c, 0usize)
        if w != 7u32 {{ return 1i64 }}
        return 0i64
    }}
}}
{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let n = helper(&parent)
        if n != 0i64 {{ return 1i64 }}
        if !cap_valid(&parent) {{ return 2i64 }}
        let c2: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        let w = cap_mmio_read(c2, 0usize)
        if w != 7u32 {{ return 3i64 }}
    }}
    return 0i64
}}
"
    );
    let p = source("pos", "cap_auto_revoke.man", &auto);
    let (code, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "helper 返回自动撤销子句柄应不误伤父：{out}{err}"
    );

    // 4. 派生句柄可被返回/移动；读写位继承（rw 子可写）
    let derived_return = format!(
        "{POS_HEADER}fn make(p: &Cap<Mmio<u32>>) Cap<Mmio<u32>> {{
    unsafe {{
        return cap_derive(p, true, true, 0usize, 4usize)
    }}
}}
{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let c: Cap<Mmio<u32>> = make(&parent)
        let w = cap_mmio_read(c, 0usize)
        if w != 7u32 {{ return 1i64 }}
        cap_mmio_write(c, 0usize, 55u32)
        if x != 55u32 {{ return 2i64 }}
    }}
    return 0i64
}}
"
    );
    let p = source("pos", "cap_derived_return.man", &derived_return);
    let (code, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "派生句柄返回/移动应可用：{out}{err}");

    // 5. IR 证据：生命周期 helper + 访问前校验 + volatile + 自动撤销 Drop glue
    let (ic, ir, ierr) = run_in(&home, &["--emit-ir", p.to_str().expect("utf8")]);
    assert_eq!(ic, Some(0), "emit-ir 应成功：{ierr}");
    for needle in [
        "@__man_cap_new",
        "@__man_cap_access",
        "@__man_cap_derive",
        "@__man_cap_revoke",
        "@__man_cap_valid",
        "@__man_cap_panic",
        "call void @l.panic() noreturn",
        "load volatile i32",
        "store volatile i32",
        // 自动撤销：Cap 的 Drop glue 里调用 revoke（`%ch` = 从句柄位置 load 的 i64）
        "call void @__man_cap_revoke(i64 %ch)",
    ] {
        assert!(
            ir.contains(needle),
            "IR 应含 `{needle}`（生命周期/校验/自动撤销证据）"
        );
    }
    let (mc, mir, merr) = run_in(&home, &["--emit-mir", p.to_str().expect("utf8")]);
    assert_eq!(mc, Some(0), "emit-mir 应成功：{merr}");
    assert!(mir.contains("cap_derive("), "MIR 应显示 cap_derive：{mir}");
    assert!(
        mir.contains("drop("),
        "MIR 应含自动 Drop（Cap 作用域退出）：{mir}"
    );

    // 6. `#[no_alloc]` 函数可用 Cap 派生/访问（状态表在 .bss，不分配）
    let no_alloc = format!(
        "{POS_HEADER}#[no_alloc]
fn n(p: &Cap<Mmio<u32>>) i64 {{
    unsafe {{
        let c: Cap<Mmio<u32>> = cap_derive(p, true, false, 0usize, 4usize)
        let w = cap_mmio_read(c, 0usize)
        if w != 7u32 {{ return 1i64 }}
        return 0i64
    }}
}}
{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        if n(&parent) != 0i64 {{ return 1i64 }}
    }}
    return 0i64
}}
"
    );
    let p = source("pos", "cap_no_alloc.man", &no_alloc);
    let (code, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(code, Some(0), "no_alloc 下 Cap 生命周期应可用：{out}{err}");

    let _ = std::fs::remove_dir_all(&home);
}

/// 负向运行期（有定义失败 = panic handler exit 9）：撤销后访问、越权写、派生越权、
/// 越界下标、派生范围越界、从已撤销父派生——全部 `E-CAP-REVOKED` 语义（不静默 UB）。
#[test]
fn cap_defined_failure_on_revoked_out_of_rights_or_range() {
    prepare("fail");
    let home = target_home("fail");
    let cases: Vec<(&str, String, &str)> = vec![
        (
            "cap_read_after_parent_revoke.man",
            format!(
                "{FAIL_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let child: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        cap_revoke(parent)
        let w = cap_mmio_read(child, 0usize)
        if w != 7u32 {{ return 1i64 }}
    }}
    return 0i64
}}
"
            ),
            "父撤销后读子句柄",
        ),
        (
            "cap_write_on_ro_child.man",
            format!(
                "{FAIL_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let child: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        cap_mmio_write(child, 0usize, 9u32)
    }}
    return 0i64
}}
"
            ),
            "只读子句柄写",
        ),
        (
            "cap_derive_escalation.man",
            format!(
                "{FAIL_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let ro: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        let rw: Cap<Mmio<u32>> = cap_derive(&ro, true, true, 0usize, 4usize)
        let w = cap_mmio_read(rw, 0usize)
        if w != 7u32 {{ return 1i64 }}
    }}
    return 0i64
}}
"
            ),
            "从只读父派生写权限（权限越权）",
        ),
        (
            "cap_access_out_of_child_window.man",
            format!(
                "{FAIL_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let child: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        let w = cap_mmio_read(child, 1usize)
        if w != 7u32 {{ return 1i64 }}
    }}
    return 0i64
}}
"
            ),
            "子窗口长度 4 却读下标 1（越界）",
        ),
        (
            "cap_derive_range_beyond_parent.man",
            format!(
                "{FAIL_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let child: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 140737488351232usize, 4usize)
        let w = cap_mmio_read(child, 0usize)
        if w != 7u32 {{ return 1i64 }}
    }}
    return 0i64
}}
"
            ),
            "派生窗口超出父范围（off=LIMIT）",
        ),
        (
            "cap_derive_from_revoked_parent.man",
            format!(
                "{FAIL_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let child: Cap<Mmio<u32>> = cap_derive(&parent, true, false, 0usize, 4usize)
        cap_revoke(parent)
        let g: Cap<Mmio<u32>> = cap_derive(&child, true, false, 0usize, 4usize)
        let w = cap_mmio_read(g, 0usize)
        if w != 7u32 {{ return 1i64 }}
    }}
    return 0i64
}}
"
            ),
            "从已撤销的子句柄再派生",
        ),
        (
            "cap_write_after_child_revoke.man",
            format!(
                "{FAIL_HEADER}{MAIN_PROLOGUE}    unsafe {{
        let parent: Cap<Mmio<u32>> = cap_from_mmio(addr)
        let child: Cap<Mmio<u32>> = cap_derive(&parent, true, true, 0usize, 4usize)
        cap_revoke(child)
        let w = cap_mmio_read(child, 0usize)
        if w != 7u32 {{ return 1i64 }}
    }}
    return 0i64
}}
"
            ),
            "撤销子句柄后再读（应捕获 E-USE-AFTER-MOVE）",
        ),
    ];
    for (name, src, what) in &cases {
        let p = source("fail", name, src);
        // 最后一个用例是静态 use-after-move（编译期 E-USE-AFTER-MOVE），不是运行期 panic
        if name.contains("write_after_child_revoke") {
            let (ok, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
            assert_eq!(ok, Some(1), "[{name}] {what} 应被静态拒绝：{out}{err}");
            assert!(
                err.contains("E-USE-AFTER-MOVE"),
                "[{name}] 应为 E-USE-AFTER-MOVE：{err}"
            );
            continue;
        }
        let (code, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
        assert_eq!(
            code,
            Some(9),
            "[{name}] {what} 应有定义失败（panic handler exit 9）：stdout={out} stderr={err}"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// 静态规则 + 审计：`cap_derive`/`cap_revoke` 必须 unsafe、类型/权限签名检查、借用期撤销冲突、
/// 撤销后不可再用；`cap_valid` 安全可无 unsafe；audit 把 derive/revoke 计入 Cap 账本并要求理由。
#[test]
fn cap_static_rules_borrow_and_audit() {
    prepare("static");
    let home = target_home("static");
    let negs: Vec<(&str, String, &str, &str)> = vec![
        (
            "derive_no_unsafe.man",
            format!(
                "{POS_HEADER}fn f(p: &Cap<Mmio<u32>>) Cap<Mmio<u32>> {{\n    return cap_derive(p, true, false, 0usize, 4usize)\n}}\n"
            ),
            "E-UNSAFE-REQUIRED",
            "能力派生必须包在 `unsafe` 里",
        ),
        (
            "revoke_no_unsafe.man",
            format!("{POS_HEADER}fn f(c: Cap<Mmio<u32>>) {{\n    cap_revoke(c)\n}}\n"),
            "E-UNSAFE-REQUIRED",
            "能力撤销必须包在 `unsafe` 里",
        ),
        (
            "derive_wrong_parent.man",
            format!(
                "{POS_HEADER}fn f() {{\n    unsafe {{\n        let c: Cap<Mmio<u32>> = cap_derive(5i64, true, false, 0usize, 4usize)\n    }}\n}}\n"
            ),
            "E-TYPE-MISMATCH",
            "`cap_derive` 的第一参必须是 `&Cap<Mmio<T>>`",
        ),
        (
            "derive_wrong_bool.man",
            format!(
                "{POS_HEADER}fn f(p: &Cap<Mmio<u32>>) {{\n    unsafe {{\n        let c: Cap<Mmio<u32>> = cap_derive(p, 1i64, false, 0usize, 4usize)\n    }}\n}}\n"
            ),
            "E-TYPE-MISMATCH",
            "cap_derive 的 read 标志",
        ),
        (
            "revoke_wrong_ty.man",
            format!("{POS_HEADER}fn f() {{\n    unsafe {{\n        cap_revoke(5i64)\n    }}\n}}\n"),
            "E-TYPE-MISMATCH",
            "`cap_revoke` 的第一参必须是 `Cap<Mmio<T>>`",
        ),
        (
            "valid_wrong_ty.man",
            format!(
                "{POS_HEADER}fn f() i64 {{\n    if cap_valid(5i64) {{ return 1i64 }}\n    return 0i64\n}}\n"
            ),
            "E-TYPE-MISMATCH",
            "`cap_valid` 的第一参必须是 `&Cap<Mmio<T>>`",
        ),
        (
            "borrow_then_revoke.man",
            format!(
                "{POS_HEADER}{MAIN_PROLOGUE}    unsafe {{\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)\n        let r = &cap\n        cap_revoke(cap)\n        let b = r as *const Cap<Mmio<u32>> as usize\n        if b != 0usize {{ }}\n    }}\n    return 0i64\n}}\n"
            ),
            "E-BORROW-CONFLICT",
            "无法移动 `cap`：它正被 `&cap` 借用",
        ),
        (
            "use_after_revoke.man",
            format!(
                "{POS_HEADER}{MAIN_PROLOGUE}    unsafe {{\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)\n        cap_revoke(cap)\n        let v = cap_mmio_read(cap, 0usize)\n        if v != 7u32 {{ }}\n    }}\n    return 0i64\n}}\n"
            ),
            "E-USE-AFTER-MOVE",
            "`cap` 已 move/drop，不能再用",
        ),
        (
            "double_revoke.man",
            format!(
                "{POS_HEADER}{MAIN_PROLOGUE}    unsafe {{\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)\n        cap_revoke(cap)\n        cap_revoke(cap)\n    }}\n    return 0i64\n}}\n"
            ),
            "E-USE-AFTER-MOVE",
            "`cap` 已 move/drop，不能再用",
        ),
    ];
    for (name, src, code, needle) in &negs {
        let p = source("static", name, src);
        let (ok, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
        assert_eq!(ok, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }

    // `cap_valid` 是安全查询：无 unsafe 也通过；no_alloc 可用
    let valid_safe = format!(
        "{POS_HEADER}{MAIN_PROLOGUE}    unsafe {{\n        let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)\n        if cap_valid(&cap) {{ }}\n    }}\n    return 0i64\n}}\n"
    );
    let p = source("static", "valid_safe.man", &valid_safe);
    let (ok, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(ok, Some(0), "cap_valid 无需 unsafe：{out}{err}");

    // 审计：derive/revoke 计入 Cap 账本并强制理由；cap_valid 不计入、不强制
    let audit_src = format!(
        "{POS_HEADER}fn derive_bad(p: &Cap<Mmio<u32>>) Cap<Mmio<u32>> {{\n    unsafe {{\n        let c: Cap<Mmio<u32>> = cap_derive(p, true, false, 0usize, 4usize)\n        return c\n    }}\n}}\n\n#[unsafe(reason = \"派生只读子窗口；调用方已校验父能力\")]\nfn derive_ok(p: &Cap<Mmio<u32>>) Cap<Mmio<u32>> {{\n    unsafe {{\n        let c: Cap<Mmio<u32>> = cap_derive(p, true, false, 0usize, 4usize)\n        return c\n    }}\n}}\n\nfn revoke_bad(c: Cap<Mmio<u32>>) {{\n    unsafe {{\n        cap_revoke(c)\n    }}\n}}\n\nfn valid_safe(p: &Cap<Mmio<u32>>) bool {{\n    return cap_valid(p)\n}}\n"
    );
    let p = source("static", "audit_lifecycle.man", &audit_src);
    let out = Command::new(lanc())
        .args(["audit", "unsafe"])
        .arg(&p)
        .output()
        .expect("跑 lanc audit unsafe");
    assert!(!out.status.success(), "缺理由的 derive/revoke 应审计失败");
    let so = String::from_utf8_lossy(&out.stdout).to_string();
    let se = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(se.contains("E-UNSAFE-REASON"), "应报 E-UNSAFE-REASON：{se}");
    assert!(
        so.contains("derive_bad") && so.contains("缺理由"),
        "derive_bad 应缺理由：{so}"
    );
    assert!(
        so.contains("revoke_bad") && so.contains("缺理由"),
        "revoke_bad 应缺理由：{so}"
    );
    assert!(
        so.contains("derive_ok") && so.contains("[OK]"),
        "derive_ok 应 OK：{so}"
    );
    assert!(
        !so.contains("valid_safe"),
        "cap_valid 是安全查询、不应计入 Cap 账本：{so}"
    );
    // 三个函数都计入 Cap 构造数（derive_bad/derive_ok/revoke_bad 各 1）
    assert_eq!(
        so.matches("Cap 构造  1").count(),
        3,
        "derive/revoke 都应计入 Cap 账本：{so}"
    );

    // 加理由后只留 revoke_bad → 只剩它缺理由；全部有理由 → 通过
    let only_revoke = format!(
        "{POS_HEADER}#[unsafe(reason = \"显式撤销已完成的 DMA 窗口能力\")]\nfn revoke_ok(c: Cap<Mmio<u32>>) {{\n    unsafe {{\n        cap_revoke(c)\n    }}\n}}\n"
    );
    let p = source("static", "audit_revoke_ok.man", &only_revoke);
    let out = Command::new(lanc())
        .args(["audit", "unsafe"])
        .arg(&p)
        .output()
        .expect("跑 lanc audit unsafe");
    assert!(
        out.status.success(),
        "带理由的 cap_revoke 应审计通过：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let so = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        so.contains("revoke_ok") && so.contains("Cap 构造  1"),
        "应计 1：{so}"
    );
    assert!(so.contains("[OK]"), "应 OK：{so}");

    let _ = std::fs::remove_dir_all(&home);
}
