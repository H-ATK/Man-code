//! host 分配器 + OOM 策略定向测试（G8-0：T-24-HS-02/03 的宿主运行时基础）。

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::slice;

use man_std::alloc::injection::FailureInjector;
use man_std::alloc::{
    alloc_or_oom, dealloc, try_alloc, try_alloc_zeroed, try_realloc, AllocError, Layout, OomPolicy,
    DEFAULT_OOM_POLICY,
};
use man_std::sys::SystemAllocator;

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).expect("valid test layout")
}

#[test]
fn system_allocator_roundtrip_and_zeroed() {
    let mut sys = SystemAllocator::new();
    let l = layout(64, 8);
    let p = try_alloc(&mut sys, l).unwrap();
    assert!(!p.is_null());
    assert_eq!(p as usize % 8, 0);
    // SAFETY: 刚分配的 64 字节可写块。
    unsafe { ptr::write_bytes(p, 0x3C, 64) };
    // SAFETY: p 有效且未释放。
    assert_eq!(unsafe { *p.add(63) }, 0x3C);

    let zl = layout(48, 16);
    let z = try_alloc_zeroed(&mut sys, zl).unwrap();
    assert!(!z.is_null());
    assert_eq!(z as usize % 16, 0);
    // SAFETY: 刚分配 48 字节可读块。
    let zeros = unsafe { slice::from_raw_parts(z, 48) };
    assert!(zeros.iter().all(|&b| b == 0));

    // SAFETY: 两块均来自同一 SystemAllocator，布局相同且未释放。
    unsafe {
        dealloc(&mut sys, p, l);
        dealloc(&mut sys, z, zl);
    }
}

#[test]
fn alloc_failure_is_defined() {
    // 默认 OOM 策略写死为 panic/abort（唯一取值），不存在运行时可切换的“返回 Err/null”模式。
    assert_eq!(DEFAULT_OOM_POLICY, OomPolicy::Panic);

    let l = layout(128, 16);
    let mut injector = FailureInjector::new(SystemAllocator::new(), 0);
    // 显式可恢复入口：返回 Err(OutOfMemory)，不是 null。
    assert!(matches!(
        try_alloc(&mut injector, l),
        Err(AllocError::OutOfMemory)
    ));

    // 默认不可恢复入口：不返回任何指针/null，而是以固定诊断 panic（有定义失败）。
    let caught = catch_unwind(AssertUnwindSafe(|| alloc_or_oom(&mut injector, l)));
    let payload = caught.expect_err("OOM must never return a pointer or null");
    let msg = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("<non-string panic payload>");
    assert!(
        msg.contains("out of memory"),
        "OOM panic must carry the fixed diagnostic, got: {msg}"
    );
    // 默认路径不曾分配：仅一次 try_alloc 尝试 + 一次失败尝试。
    assert_eq!(injector.alloc_attempts(), 2);
}

#[test]
fn try_alloc_returns_err_not_null() {
    let l = layout(32, 8);
    let mut injector = FailureInjector::new(SystemAllocator::new(), 1);

    // 第一次放行：非空、对齐、可读写。
    let p = try_alloc(&mut injector, l).unwrap();
    assert!(!p.is_null());
    assert_eq!(p as usize % 8, 0);
    // SAFETY: 刚分配的 32 字节可写块。
    unsafe { ptr::write_bytes(p, 0x11, 32) };

    // 预算耗尽：返回 Err(OutOfMemory)，绝不返回 null 指针。
    assert!(matches!(
        try_alloc(&mut injector, l),
        Err(AllocError::OutOfMemory)
    ));
    assert!(matches!(
        try_alloc_zeroed(&mut injector, l),
        Err(AllocError::OutOfMemory)
    ));
    assert_eq!(injector.alloc_attempts(), 3);

    // 旧块仍有效，内容未被失败请求破坏。
    // SAFETY: p 有效且未释放。
    assert_eq!(unsafe { *p.add(31) }, 0x11);
    // SAFETY: p 来自同一注入器，布局相同且未释放。
    unsafe { dealloc(&mut injector, p, l) };
}

#[test]
fn realloc_failure_keeps_old_block_valid() {
    let old = layout(16, 8);
    let new = layout(64, 16);
    let mut injector = FailureInjector::new(SystemAllocator::new(), 1);
    let p = try_alloc(&mut injector, old).unwrap();
    let pattern: Vec<u8> = (0..16u8)
        .map(|i| i.wrapping_mul(5).wrapping_add(1))
        .collect();
    // SAFETY: p 为 16 字节可写块。
    unsafe { ptr::copy_nonoverlapping(pattern.as_ptr(), p, 16) };

    // SAFETY: p 来自同一注入器、布局为 old 且未释放；新分配被注入失败。
    let r = unsafe { try_realloc(&mut injector, p, old, new) };
    assert!(matches!(r, Err(AllocError::OutOfMemory)));
    // SAFETY: p 仍有效且未释放。
    let now = unsafe { slice::from_raw_parts(p, 16) };
    assert_eq!(
        now,
        &pattern[..],
        "failed realloc must leave old bytes unchanged"
    );
    // SAFETY: p 来自同一注入器，布局相同且未释放。
    unsafe { dealloc(&mut injector, p, old) };
}

#[test]
fn zero_size_never_reaches_os_allocator() {
    let z = layout(0, 64);
    let mut injector = FailureInjector::new(SystemAllocator::new(), 0);
    let p = try_alloc(&mut injector, z).unwrap();
    assert!(!p.is_null());
    assert_eq!(p as usize % 64, 0);
    let q = try_alloc_zeroed(&mut injector, z).unwrap();
    assert!(!q.is_null());
    assert_eq!(q as usize % 64, 0);
    assert_eq!(
        injector.alloc_attempts(),
        0,
        "zero-size must not touch allocator"
    );
    // SAFETY: 零大小布局的 dealloc 按契约为空操作，不触碰系统分配器。
    unsafe { dealloc(&mut injector, p, z) };
    assert_eq!(injector.alloc_attempts(), 0);

    // 零大小请求即使预算为 0 也成功（返回对齐悬挂指针），且永远非 null。
    assert_eq!(p as usize, 64);
}

#[test]
fn default_oom_policy_constant_is_single_valued() {
    // 编译期即只有一种策略取值：`OomPolicy::Panic`；不存在“返回 Err/null”的默认模式。
    let policies = [OomPolicy::Panic];
    assert_eq!(policies, [DEFAULT_OOM_POLICY]);
}
