//! 分层 / 依赖方向自检（C-24-1 的独立运行时层证据；非 Man 包依赖检查）。

use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn dependency_lines(manifest: &str) -> Vec<String> {
    let mut in_deps = false;
    let mut out = Vec::new();
    for line in manifest.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_deps = t == "[dependencies]";
            continue;
        }
        if in_deps && !t.is_empty() && !t.starts_with('#') {
            out.push(t.to_string());
        }
    }
    out
}

#[test]
fn layer_dependency_direction_is_downward() {
    let root = workspace_root();
    let core = fs::read_to_string(root.join("crates/man-core/Cargo.toml")).unwrap();
    let alloc = fs::read_to_string(root.join("crates/man-alloc/Cargo.toml")).unwrap();
    let platform = fs::read_to_string(root.join("crates/man-platform/Cargo.toml")).unwrap();
    let std_ = fs::read_to_string(root.join("crates/man-std/Cargo.toml")).unwrap();

    // core：零依赖（不得依赖 alloc/std）。
    assert!(
        dependency_lines(&core).is_empty(),
        "man-core must not depend on anything"
    );

    // alloc：只依赖 core；不得依赖 std。
    let alloc_deps = dependency_lines(&alloc);
    assert_eq!(alloc_deps.len(), 1, "man-alloc deps: {alloc_deps:?}");
    assert!(alloc_deps[0].starts_with("man-core"));

    // platform：叶子（目标能力层；无依赖）。
    assert!(
        dependency_lines(&platform).is_empty(),
        "man-platform must not depend on anything"
    );

    // std：只允许向下依赖 core + alloc + platform，且三者都必须存在。
    let std_deps = dependency_lines(&std_);
    assert_eq!(std_deps.len(), 3, "man-std deps: {std_deps:?}");
    assert!(std_deps.iter().any(|d| d.starts_with("man-core")));
    assert!(std_deps.iter().any(|d| d.starts_with("man-alloc")));
    assert!(std_deps.iter().any(|d| d.starts_with("man-platform")));
    assert!(std_deps.iter().all(|d| d.starts_with("man-core")
        || d.starts_with("man-alloc")
        || d.starts_with("man-platform")));

    // 四个 crate 无外部依赖（可离线构建、无隐藏传递依赖）。
    for (name, text) in [
        ("man-core", &core),
        ("man-alloc", &alloc),
        ("man-platform", &platform),
        ("man-std", &std_),
    ] {
        for dep in dependency_lines(text) {
            assert!(
                dep.starts_with("man-core")
                    || dep.starts_with("man-alloc")
                    || dep.starts_with("man-platform"),
                "{name} has unexpected external dependency: {dep}"
            );
        }
    }
}

#[test]
fn core_and_alloc_are_os_free_no_std() {
    let root = workspace_root();
    let core_src = fs::read_to_string(root.join("crates/man-core/src/lib.rs")).unwrap();
    assert!(core_src.contains("#![cfg_attr(not(test), no_std)]"));
    assert!(
        !core_src.contains("extern crate std") && !core_src.contains("extern crate alloc"),
        "man-core must not pull in Rust std/alloc"
    );

    // man-alloc 仍是 no_std、不依赖 OS/Rust std；`String` 用 Rust 内建 alloc crate，
    // 最终二进制需全局分配器（host 由 Rust std 提供；freestanding 注入待实现）。
    let alloc_src = fs::read_to_string(root.join("crates/man-alloc/src/lib.rs")).unwrap();
    assert!(alloc_src.contains("#![cfg_attr(not(test), no_std)]"));
    assert!(!alloc_src.contains("extern crate std"));
    assert!(alloc_src.contains("extern crate alloc;"));

    // man-platform：纯数据/能力门，no_std + forbid(unsafe_code)、无任何 extern crate。
    let platform_src = fs::read_to_string(root.join("crates/man-platform/src/lib.rs")).unwrap();
    assert!(platform_src.contains("#![cfg_attr(not(test), no_std)]"));
    assert!(platform_src.contains("#![forbid(unsafe_code)]"));
    assert!(
        !platform_src.contains("extern crate std") && !platform_src.contains("extern crate alloc")
    );

    // 宿主适配集中在 man-std::sys；man-std 只做重导出与宿主 OS 适配。
    let std_src = fs::read_to_string(root.join("crates/man-std/src/lib.rs")).unwrap();
    assert!(std_src.contains("pub mod sys"));
    let sys_src = fs::read_to_string(root.join("crates/man-std/src/sys.rs")).unwrap();
    assert!(sys_src.contains("std::alloc::System"));
}

#[test]
fn layer_reexports_expose_core_alloc_and_text() {
    // 运行时层重导出可用：core text、alloc Layout/Policy、std 系统分配器。
    assert_eq!(man_std::text::from_utf8(b"ok").unwrap(), "ok");
    let l = man_std::Layout::from_size_align(0, 8).unwrap();
    assert_eq!(l.size(), 0);
    assert_eq!(man_std::DEFAULT_OOM_POLICY, man_std::OomPolicy::Panic);
    let _ = man_std::sys::SystemAllocator::new();
    let s = man_std::text::String::new();
    assert!(s.is_empty());
    let _ = man_std::fs::OpenMode::Read;
    let _ = man_std::io::ErrorKind::InvalidInput;
    let _ = man_std::env::Error::NotPresent;
    let _ = man_std::path::Path::new("ok").unwrap();
    let _ = man_std::process::args();
    // G8-5 运行时参考：PlatformSpec 能力矩阵/E-PLATFORM 计划码（未接编译器）。
    assert_eq!(
        man_std::platform::PlatformSpec::HOST.allows(man_std::platform::Capability::Std),
        Ok(())
    );
    assert_eq!(
        man_std::platform::PlatformSpec::FREESTANDING.allows(man_std::platform::Capability::Fs),
        Err(man_std::platform::PlatformError::NoFs)
    );
    let _ = man_std::platform::Profile::HostX64;
}

#[test]
fn g81_modules_exist() {
    let root = workspace_root();
    for rel in [
        "crates/man-std/src/fs.rs",
        "crates/man-std/src/path.rs",
        "crates/man-std/src/io.rs",
        "crates/man-std/src/env.rs",
        "crates/man-std/src/process.rs",
        "crates/man-std/src/text.rs",
    ] {
        assert!(root.join(rel).exists(), "missing G8-1 module: {rel}");
    }
}

#[test]
fn g85_platform_reference_is_reexported() {
    let root = workspace_root();
    assert!(root.join("crates/man-platform/src/lib.rs").exists());
    assert_eq!(
        man_std::platform::Profile::Freestanding.platform_spec(),
        man_std::platform::PlatformSpec::FREESTANDING
    );
    assert_eq!(
        man_std::platform::PlatformError::StdUnavailable.code(),
        "E-PLATFORM-STD-UNAVAILABLE"
    );
}
