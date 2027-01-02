//! GL-08 G8-5a：`PlatformSpec` 能力投影（24 章 §4.7/§5.2）。
//!
//! 来源规则：由「目标 triple + `--freestanding`」决定（源码不可覆盖）。
//! 本文件只锁纯函数投影与能力矩阵；编译器端 `use std` 能力门见 `crates/lanc/tests/platform.rs`。
use l_types::{PlatformClaim, PlatformSpec};

/// host 目标（有 OS 的 triple）：六项全真，`std` 能力可用。
#[test]
fn host_targets_have_all_capabilities() {
    for t in [
        "x86_64-pc-windows-msvc",
        "x86_64-unknown-linux-gnu",
        "x86_64-unknown-linux-musl",
        "i686-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "aarch64-apple-darwin",
    ] {
        let s = PlatformSpec::from_triple(t, false);
        assert_eq!(s, PlatformSpec::HOST, "{t} 应是 host 全真能力");
        assert!(s.std_available(), "{t} std 可用");
    }
}

/// 裸机/无 OS 目标：六项全假（v1 无分配器注入），`std` 不可用。
#[test]
fn bare_metal_targets_have_no_capabilities() {
    for t in [
        "x86_64-unknown-none",
        "aarch64-unknown-none",
        "i386-unknown-none",
        "riscv64-unknown-none",
        "thumbv8m.main-none-eabi",
        "armv7a-none-eabi",
    ] {
        let s = PlatformSpec::from_triple(t, false);
        assert_eq!(s, PlatformSpec::FREESTANDING, "{t} 应是无能力矩阵");
        assert!(!s.std_available(), "{t} std 不可用");
    }
}

/// `--freestanding` 标志强制无 OS 能力（即使 triple 是宿主 OS triple）。
#[test]
fn freestanding_flag_strips_host_capabilities() {
    let s = PlatformSpec::from_triple("x86_64-pc-windows-msvc", true);
    assert_eq!(s, PlatformSpec::FREESTANDING);
    assert!(!s.std_available());
    let s2 = PlatformSpec::from_triple("x86_64-unknown-linux-gnu", true);
    assert_eq!(s2, PlatformSpec::FREESTANDING);
    assert!(!s2.std_available());
}

/// wasm32：无 OS/线程/文件系统/stdio/时间 → 全假（v1 无注入分配器）。
#[test]
fn wasm_targets_have_no_os() {
    for t in ["wasm32-unknown-unknown", "wasm32-wasi"] {
        let s = PlatformSpec::from_triple(t, false);
        assert_eq!(s, PlatformSpec::FREESTANDING, "{t} 应是无能力矩阵");
        assert!(!s.std_available(), "{t} std 不可用");
    }
}

/// UEFI：按 24 章 §5.2 —— os/threads 假，fs/alloc/stdio/time 真；v1 `use std` 仍不可用。
#[test]
fn uefi_matrix_matches_24_5_2() {
    let s = PlatformSpec::from_triple("x86_64-unknown-uefi", false);
    assert_eq!(s, PlatformSpec::UEFI);
    assert!(!s.has_os && !s.has_threads, "UEFI 无 os/threads");
    assert!(
        s.has_fs && s.has_alloc && s.has_stdio && s.has_time,
        "UEFI fs/alloc/stdio/time 按 §5.2 为真"
    );
    assert!(
        !s.std_available(),
        "v1 UEFI：use std 仍不可用（has_os=false）"
    );
    // 带 --freestanding 的 UEFI 仍按固件族矩阵（不误判成六项全假）。
    assert_eq!(
        PlatformSpec::from_triple("x86_64-unknown-uefi", true),
        PlatformSpec::UEFI
    );
}

/// `std` 可用性只跟 `has_os` 走（24 章 §4.7 表）；矩阵里的六格与 `std` 列一致。
#[test]
fn std_availability_follows_has_os() {
    let cases = [
        ("x86_64-pc-windows-msvc", false, true),
        ("x86_64-unknown-linux-gnu", false, true),
        ("x86_64-unknown-none", false, false),
        ("x86_64-unknown-uefi", false, false),
        ("wasm32-unknown-unknown", false, false),
        ("x86_64-pc-windows-msvc", true, false),
    ];
    for (t, free, want) in cases {
        let s = PlatformSpec::from_triple(t, free);
        assert_eq!(s.has_os, want, "{t} (freestanding={free}) has_os");
        assert_eq!(s.std_available(), want, "{t} (freestanding={free}) std");
    }
}

/// 投影是确定的纯函数（同一目标 + 同一标志 → 同一结果；无源码覆盖入口）。
#[test]
fn projection_is_deterministic_and_source_cannot_override() {
    for t in [
        "x86_64-pc-windows-msvc",
        "x86_64-unknown-none",
        "x86_64-unknown-uefi",
        "wasm32-unknown-unknown",
    ] {
        for free in [false, true] {
            let a = PlatformSpec::from_triple(t, free);
            let b = PlatformSpec::from_triple(t, free);
            assert_eq!(a, b, "{t} freestanding={free} 投影应确定");
        }
    }
}

/// GL-08（2027-01-02）：target 包能力声明只能更窄——None 沿用、Some(false) 收窄、
/// Some(true) 而 triple 基底为假 → Err(字段名)（调用点报 E-PLATFORM-SPEC-CONFLICT）。
#[test]
fn target_claim_can_only_narrow_capabilities() {
    let host = PlatformSpec::HOST;
    assert_eq!(host.narrow_with(PlatformClaim::default()), Ok(host));
    let narrowed = host
        .narrow_with(PlatformClaim {
            has_fs: Some(false),
            has_threads: Some(false),
            ..PlatformClaim::default()
        })
        .expect("host 收窄应允许");
    assert!(!narrowed.has_fs && !narrowed.has_threads);
    assert!(narrowed.has_os && narrowed.has_alloc && narrowed.has_stdio && narrowed.has_time);

    let none = PlatformSpec::FREESTANDING;
    assert_eq!(
        none.narrow_with(PlatformClaim {
            has_fs: Some(true),
            ..Default::default()
        }),
        Err("has_fs")
    );
    assert_eq!(
        none.narrow_with(PlatformClaim {
            has_os: Some(true),
            ..Default::default()
        }),
        Err("has_os")
    );
    assert_eq!(
        none.narrow_with(PlatformClaim {
            has_time: Some(true),
            ..Default::default()
        }),
        Err("has_time")
    );
    assert_eq!(
        none.narrow_with(PlatformClaim {
            has_fs: Some(false),
            ..Default::default()
        }),
        Ok(none)
    );

    let uefi = PlatformSpec::UEFI;
    assert_eq!(
        uefi.narrow_with(PlatformClaim {
            has_threads: Some(true),
            ..Default::default()
        }),
        Err("has_threads")
    );
    assert_eq!(
        uefi.narrow_with(PlatformClaim {
            has_fs: Some(true),
            ..Default::default()
        }),
        Ok(uefi)
    );
    let narrowed_uefi = uefi
        .narrow_with(PlatformClaim {
            has_fs: Some(false),
            ..Default::default()
        })
        .expect("UEFI 可收窄 fs");
    assert!(!narrowed_uefi.has_fs);
}
