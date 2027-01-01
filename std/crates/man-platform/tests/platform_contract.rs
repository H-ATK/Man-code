//! GL-08 / G8-5 运行时参考测试：`PlatformSpec` 能力矩阵、能力门、`E-PLATFORM-*` 计划码。
//!
//! 注意：均为独立运行时参考证据；编译器 `codes::ALL`、真实 `--target`/target JSON 解析、
//! `use std` 编译期拒绝与诊断发射**未接入**（compiler core / G8-5 后续）。

use man_platform::{Capability, PlatformError, PlatformSpec, Profile};

const CAPS: [Capability; 6] = [
    Capability::Std,
    Capability::Threads,
    Capability::Fs,
    Capability::Alloc,
    Capability::Stdio,
    Capability::Time,
];

fn errors_of(spec: PlatformSpec) -> [Option<PlatformError>; 6] {
    [
        spec.allows(Capability::Std).err(),
        spec.allows(Capability::Threads).err(),
        spec.allows(Capability::Fs).err(),
        spec.allows(Capability::Alloc).err(),
        spec.allows(Capability::Stdio).err(),
        spec.allows(Capability::Time).err(),
    ]
}

#[test]
fn platform_spec_from_target() {
    // 运行时 profile → 能力投影（§5.2）；真实 triple 解析/TargetSpec 属 compiler 12/14 章。
    assert_eq!(Profile::HostX64.platform_spec(), PlatformSpec::HOST);
    assert_eq!(
        Profile::Freestanding.platform_spec(),
        PlatformSpec::FREESTANDING
    );
    assert_eq!(Profile::Uefi.platform_spec(), PlatformSpec::UEFI);
    assert_eq!(Profile::Wasm32.platform_spec(), PlatformSpec::WASM32);
    assert_eq!(Profile::ThumbV8m.platform_spec(), PlatformSpec::THUMB_V8M);

    assert_eq!(Profile::HostX64.id(), "host-x64");
    assert_eq!(Profile::Freestanding.id(), "freestanding");
    assert_eq!(Profile::Uefi.id(), "uefi");
    assert_eq!(Profile::Wasm32.id(), "wasm32");
    assert_eq!(Profile::ThumbV8m.id(), "thumbv8m");

    assert_eq!(
        PlatformSpec::HOST,
        PlatformSpec::new(true, true, true, true, true, true)
    );
    assert_eq!(
        PlatformSpec::from_profile(Profile::Uefi),
        PlatformSpec::new(false, false, true, true, true, true)
    );
    assert_eq!(
        [
            Capability::Std.name(),
            Capability::Threads.name(),
            Capability::Fs.name()
        ],
        ["std", "threads", "fs"]
    );
}

#[test]
fn platform_capability_matrix_matches_24_5_2() {
    // host x64：全能力为真。
    assert_eq!(
        errors_of(PlatformSpec::HOST),
        [None, None, None, None, None, None]
    );

    // freestanding：全能力为假（分配器仅注入后真）。
    let fs_errors = [
        Some(PlatformError::StdUnavailable),
        Some(PlatformError::NoThreads),
        Some(PlatformError::NoFs),
        Some(PlatformError::NoAlloc),
        Some(PlatformError::NoStdio),
        Some(PlatformError::NoTime),
    ];
    assert_eq!(errors_of(PlatformSpec::FREESTANDING), fs_errors);
    for (cap, expected) in CAPS.iter().zip(fs_errors.iter().copied()) {
        assert_eq!(PlatformSpec::FREESTANDING.allows(*cap).err(), expected);
    }

    // freestanding + 注入分配器：只放开 alloc；std/threads/fs/stdio/time 仍为假。
    let injected = PlatformSpec::FREESTANDING.with_alloc_injected();
    assert_eq!(
        errors_of(injected),
        [
            Some(PlatformError::StdUnavailable),
            Some(PlatformError::NoThreads),
            Some(PlatformError::NoFs),
            None,
            Some(PlatformError::NoStdio),
            Some(PlatformError::NoTime),
        ]
    );

    // UEFI（§5.2）：无 OS/线程；fs/alloc/stdio/time 为真（目标）；v1 `use std` 仍不可用。
    assert_eq!(
        errors_of(PlatformSpec::UEFI),
        [
            Some(PlatformError::StdUnavailable),
            Some(PlatformError::NoThreads),
            None,
            None,
            None,
            None,
        ]
    );

    // wasm32 / thumbv8m（§5.2）：全为假（alloc 仅注入后真）。
    for spec in [PlatformSpec::WASM32, PlatformSpec::THUMB_V8M] {
        assert_eq!(errors_of(spec), fs_errors);
        assert_eq!(
            errors_of(spec.with_alloc_injected()),
            [
                Some(PlatformError::StdUnavailable),
                Some(PlatformError::NoThreads),
                Some(PlatformError::NoFs),
                None,
                Some(PlatformError::NoStdio),
                Some(PlatformError::NoTime),
            ]
        );
    }
}

#[test]
fn none_target_use_std_rejected() {
    // `has_os=false` 时 `use std` → E-PLATFORM-STD-UNAVAILABLE（即使注入分配器/有 fs 也一样）。
    for profile in [
        Profile::Freestanding,
        Profile::Uefi,
        Profile::Wasm32,
        Profile::ThumbV8m,
    ] {
        let spec = profile.platform_spec();
        let err = spec.allows(Capability::Std).unwrap_err();
        assert_eq!(err, PlatformError::StdUnavailable);
        assert_eq!(err.code(), "E-PLATFORM-STD-UNAVAILABLE");
        assert_eq!(err.to_string(), "E-PLATFORM-STD-UNAVAILABLE");
    }
    assert_eq!(
        PlatformSpec::FREESTANDING
            .with_alloc_injected()
            .allows(Capability::Std),
        Err(PlatformError::StdUnavailable)
    );
    // UEFI 有 fs/alloc/stdio/time，但 v1 仍不允许 `use std`。
    assert_eq!(
        PlatformSpec::UEFI.allows(Capability::Std),
        Err(PlatformError::StdUnavailable)
    );
    assert_eq!(PlatformSpec::HOST.allows(Capability::Std), Ok(()));
}

#[test]
fn none_target_fs_rejected() {
    // 无文件系统的目标：fs::* → E-PLATFORM-NO-FS。
    for profile in [Profile::Freestanding, Profile::Wasm32, Profile::ThumbV8m] {
        let err = profile.platform_spec().allows(Capability::Fs).unwrap_err();
        assert_eq!(err, PlatformError::NoFs);
        assert_eq!(err.code(), "E-PLATFORM-NO-FS");
    }
    assert_eq!(
        PlatformSpec::FREESTANDING
            .with_alloc_injected()
            .allows(Capability::Fs),
        Err(PlatformError::NoFs)
    );
    // host 与 UEFI 有 fs。
    assert_eq!(PlatformSpec::HOST.allows(Capability::Fs), Ok(()));
    assert_eq!(PlatformSpec::UEFI.allows(Capability::Fs), Ok(()));
}

#[test]
fn platform_spec_cannot_be_overridden() {
    // 源码不得声明/覆盖 PlatformSpec（R-24.7-b）：任何源码声明都 SpecConflict。
    for spec in [
        PlatformSpec::HOST,
        PlatformSpec::FREESTANDING,
        PlatformSpec::UEFI,
        PlatformSpec::new(false, false, false, false, false, false),
    ] {
        assert_eq!(
            spec.reject_source_override(),
            Err(PlatformError::SpecConflict)
        );
    }
    assert_eq!(
        PlatformError::SpecConflict.code(),
        "E-PLATFORM-SPEC-CONFLICT"
    );

    // target 包只能更窄：子集允许；放宽/新增能力 → SpecConflict。
    let subset = PlatformSpec::new(false, false, false, false, false, false);
    assert_eq!(
        PlatformSpec::HOST.apply_target_narrowing(subset),
        Ok(subset)
    );
    assert_eq!(
        PlatformSpec::FREESTANDING.apply_target_narrowing(PlatformSpec::HOST),
        Err(PlatformError::SpecConflict)
    );
    let uefi_narrow = PlatformSpec::new(false, false, true, true, false, false);
    assert_eq!(
        PlatformSpec::UEFI.apply_target_narrowing(uefi_narrow),
        Ok(uefi_narrow)
    );
    assert_eq!(
        PlatformSpec::UEFI.apply_target_narrowing(PlatformSpec::HOST),
        Err(PlatformError::SpecConflict)
    );
    assert_eq!(
        PlatformSpec::UEFI
            .apply_target_narrowing(PlatformSpec::new(false, true, true, true, true, true)),
        Err(PlatformError::SpecConflict)
    );
}

#[test]
fn freestanding_alloc_requires_injection() {
    let fro = PlatformSpec::FREESTANDING;
    assert_eq!(fro.allows(Capability::Alloc), Err(PlatformError::NoAlloc));
    assert_eq!(PlatformError::NoAlloc.code(), "E-PLATFORM-NO-ALLOC");
    assert_eq!(fro.require_allocation(false), Ok(()));
    assert_eq!(
        fro.require_allocation(true),
        Err(PlatformError::AllocNotInjected)
    );
    assert_eq!(
        PlatformError::AllocNotInjected.code(),
        "E-PLATFORM-ALLOC-NOT-INJECTED"
    );

    let injected = fro.with_alloc_injected();
    assert!(injected.has_alloc);
    assert_eq!(injected.allows(Capability::Alloc), Ok(()));
    assert_eq!(injected.require_allocation(true), Ok(()));
    assert_eq!(injected.require_allocation(false), Ok(()));
    // 注入分配器不放开其它能力。
    assert_eq!(
        injected.allows(Capability::Std),
        Err(PlatformError::StdUnavailable)
    );
    assert_eq!(
        injected.allows(Capability::Threads),
        Err(PlatformError::NoThreads)
    );
    assert_eq!(injected.allows(Capability::Fs), Err(PlatformError::NoFs));
    assert_eq!(
        injected.allows(Capability::Stdio),
        Err(PlatformError::NoStdio)
    );
    assert_eq!(
        injected.allows(Capability::Time),
        Err(PlatformError::NoTime)
    );

    // host/UEFI 有分配器：有分配点直接通过；wasm32 未注入 → AllocNotInjected。
    assert_eq!(PlatformSpec::HOST.require_allocation(true), Ok(()));
    assert_eq!(PlatformSpec::UEFI.require_allocation(true), Ok(()));
    assert_eq!(
        PlatformSpec::WASM32.require_allocation(true),
        Err(PlatformError::AllocNotInjected)
    );
    assert_eq!(
        PlatformSpec::THUMB_V8M.require_allocation(true),
        Err(PlatformError::AllocNotInjected)
    );
}

#[test]
fn platform_error_codes_are_planned() {
    // 24 章 §4.7-d 的 9 个计划码（尚未进 compiler codes::ALL；本 crate 仅提供字符串参考）。
    let expected = [
        (PlatformError::StdUnavailable, "E-PLATFORM-STD-UNAVAILABLE"),
        (PlatformError::NoThreads, "E-PLATFORM-NO-THREADS"),
        (PlatformError::NoFs, "E-PLATFORM-NO-FS"),
        (PlatformError::NoAlloc, "E-PLATFORM-NO-ALLOC"),
        (PlatformError::NoStdio, "E-PLATFORM-NO-STDIO"),
        (PlatformError::NoTime, "E-PLATFORM-NO-TIME"),
        (
            PlatformError::AllocNotInjected,
            "E-PLATFORM-ALLOC-NOT-INJECTED",
        ),
        (PlatformError::SpecConflict, "E-PLATFORM-SPEC-CONFLICT"),
        (PlatformError::DepDirection, "E-PLATFORM-DEP-DIRECTION"),
    ];
    for (err, code) in expected {
        assert_eq!(err.code(), code);
        assert_eq!(err.to_string(), code);
    }
    // 线程/时间/stdio 门的计划码一一对应（本片不做 G8-2 实现）。
    assert_eq!(
        PlatformSpec::FREESTANDING
            .allows(Capability::Threads)
            .unwrap_err()
            .code(),
        "E-PLATFORM-NO-THREADS"
    );
    assert_eq!(
        PlatformSpec::FREESTANDING
            .allows(Capability::Time)
            .unwrap_err()
            .code(),
        "E-PLATFORM-NO-TIME"
    );
    assert_eq!(
        PlatformSpec::FREESTANDING
            .allows(Capability::Stdio)
            .unwrap_err()
            .code(),
        "E-PLATFORM-NO-STDIO"
    );
}
