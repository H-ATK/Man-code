//! 属性与可见性（`#[internal]` / `#[override]`）。

use l_frontend::parse;
use l_hir::{resolve, FakeLibraries, LibraryIndex, NoLibraries};
use l_types::Target;

fn codes(src: &str) -> Vec<&'static str> {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "语法层: {:#?}", parsed.diags);
    let out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    out.diags.iter().map(|d| d.code).collect()
}

fn codes_with(src: &str, libs: &dyn LibraryIndex) -> Vec<&'static str> {
    let parsed = parse(src);
    assert!(parsed.diags.is_empty(), "{:#?}", parsed.diags);
    let out = resolve(&parsed.program, Target::X86_64, libs);
    out.diags.iter().map(|d| d.code).collect()
}

// ---------------------------------------------------------------- 属性校验

#[test]
fn implemented_attributes_are_accepted() {
    assert!(codes("#[entry]\nfn f() {\n}\n").is_empty());
    assert!(codes("#[naked]\nfn f() {\n}\n").is_empty());
    assert!(codes("#[internal]\nfn f() {\n}\n").is_empty());
    assert!(codes("#[domain(user)]\nfn f() {\n}\n").is_empty());
}

/// 认得出但**没实现**的属性必须报错。
///
/// 之前 `#[repr(C)]` 被静默接受——那正是规划点名的
/// （注意：D24 定案后 `repr(C)` 已合法，所以这里用 `packed` 等其他形式锁同一条契约）
/// 「语义层接受、代码生成忽略」= 静默错值（P0）。
/// 这条测试锁住新契约：实现前不许装作认识。
#[test]
fn unimplemented_attributes_are_rejected_not_ignored() {
    for (src, name) in [
        // D57 起 `#[repr(packed)]` 已实现（struct 布局无填充）；这里用仍不支持的
        // `repr(Rust)` 锁同一条契约：认得出但没实现 → 必须报错
        ("#[repr(Rust)]\nstruct S {\n    a: i64,\n}\n", "repr(Rust)"),
        // `#[no_alloc]` 2026-12-12 已实现（MIR 检查直接/间接 alloc/free），不再属于未实现属性
        ("#[global_allocator]\nfn f() {\n}\n", "global_allocator"),
    ] {
        let got = codes(src);
        assert_eq!(
            got,
            vec!["E-ATTR-UNSUPPORTED"],
            "`#[{name}]` 没实现就必须报错，不能静默接受"
        );
    }
}

#[test]
fn unknown_attribute_is_rejected() {
    // 拼错必须报错：静默忽略等于让 repr(C) 失效
    assert_eq!(
        codes("#[reprr(C)]\nstruct S {\n    a: i64,\n}\n"),
        vec!["E-ATTR-UNKNOWN"]
    );
    assert_eq!(codes("#[entri]\nfn f() {\n}\n"), vec!["E-ATTR-UNKNOWN"]);
}

#[test]
fn unknown_attribute_error_explains_why() {
    let parsed = parse("#[entri]\nfn f() {\n}\n");
    let out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    let help = out.diags[0].help.as_deref().unwrap_or("");
    assert!(help.contains("静默"), "help 要说明为什么报错: {help}");
}

// ---------------------------------------------------------------- internal

#[test]
fn internal_is_recorded_on_functions() {
    let parsed = parse("#[internal]\nfn hidden() {\n}\nfn open() {\n}\n");
    let out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    assert!(out.hir.fn_by_name("hidden").unwrap().internal);
    assert!(!out.hir.fn_by_name("open").unwrap().internal);
}

#[test]
fn internal_is_recorded_on_consts() {
    let parsed = parse("#[internal]\nconst K: i64 = 1\n");
    let out = resolve(&parsed.program, Target::X86_64, &NoLibraries);
    assert!(out.diags.is_empty(), "{:#?}", out.diags);
    assert!(out.hir.consts[0].internal);
}

#[test]
fn internal_does_not_affect_same_package_use() {
    // 同一个文件里用 #[internal] 的东西是允许的
    let src =
        "#[internal]\nfn helper() i64 {\n    return 1\n}\nfn f() i64 {\n    return helper()\n}\n";
    assert!(codes(src).is_empty());
}

// ---------------------------------------------------------------- override

#[test]
fn same_name_as_library_fn_needs_override() {
    let libs = FakeLibraries::new(&[("uart", &["init"])]);
    let src = "use uart::init\nfn init() {\n}\n";
    assert_eq!(codes_with(src, &libs), vec!["E-SHADOW-WITHOUT-OVERRIDE"]);
}

#[test]
fn override_accepts_when_library_has_it() {
    let libs = FakeLibraries::new(&[("uart", &["init"])]);
    let src = "use uart::init\n#[override]\nfn init() {\n}\n";
    assert_eq!(codes_with(src, &libs), Vec::<&str>::new());
}

#[test]
fn override_without_base_is_rejected() {
    // 库里没有 f，却写了 #[override]
    let libs = FakeLibraries::new(&[("uart", &["init"])]);
    assert_eq!(
        codes_with("#[override]\nfn f() {\n}\n", &libs),
        vec!["E-OVERRIDE-NO-BASE"]
    );
}

#[test]
fn different_name_is_fine() {
    let libs = FakeLibraries::new(&[("uart", &["init"])]);
    let src = "use uart::init\nfn my_init() {\n}\n";
    assert_eq!(codes_with(src, &libs), Vec::<&str>::new());
}
