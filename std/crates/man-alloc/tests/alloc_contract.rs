//! `man-alloc` 分配器 / OOM 策略契约定向测试（G8-0：24 章 T-24-HS-02/03 的运行时基础）。

mod support;

use std::ptr;
use std::slice;

use man_alloc::injection::FailureInjector;
use man_alloc::{
    alloc_or_oom, alloc_zeroed_or_oom, dealloc, realloc_or_oom, try_alloc, try_alloc_zeroed,
    try_realloc, AllocError, Layout, LayoutError, OomPolicy, DEFAULT_OOM_POLICY,
};
use support::TestBump;

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).expect("valid test layout")
}

#[test]
fn layout_rounds_size_up_to_align_and_rejects_invalid() {
    // 5 字节按 8 对齐 → 8；写入 8 字节不会越过块尾。
    let l = layout(5, 8);
    assert_eq!((l.size(), l.align()), (8, 8));
    assert_eq!((layout(24, 8).size(), layout(24, 8).align()), (24, 8));
    assert_eq!((layout(1, 1).size(), layout(1, 1).align()), (1, 1));
    // 零大小合法：仍保留对齐。
    let z = layout(0, 64);
    assert_eq!((z.size(), z.align()), (0, 64));

    // 非法对齐：0 或非 2 的幂 → Err，不静默截断/取整。
    for bad in [0usize, 3, 5, 6, 7, 9, 12, usize::MAX] {
        assert_eq!(
            Layout::from_size_align(8, bad),
            Err(LayoutError::InvalidAlign),
            "align={bad} must be rejected"
        );
    }

    // 溢出与超过 isize::MAX 上限 → Err。
    let max = isize::MAX as usize;
    assert_eq!(
        Layout::from_size_align(usize::MAX, 1),
        Err(LayoutError::SizeOverflow)
    );
    assert_eq!(
        Layout::from_size_align(max, 8),
        Err(LayoutError::SizeOverflow)
    );
    assert_eq!(
        Layout::from_size_align(max - 6, 8),
        Err(LayoutError::SizeOverflow)
    );
    assert_eq!(Layout::from_size_align(max - 7, 8).unwrap().size(), max - 7);
    let half = max / 2;
    assert_eq!(
        Layout::from_size_align(half, 8).unwrap().size(),
        (half + 7) & !7
    );
}

#[test]
fn zero_size_returns_aligned_dangling_without_allocation() {
    let mut bump = TestBump::new(4);
    let zero8 = layout(0, 8);

    let p = try_alloc(&mut bump, zero8).unwrap();
    assert!(!p.is_null());
    assert_eq!(p as usize % 8, 0);
    assert_eq!(
        bump.used(),
        0,
        "zero-size allocation must not consume budget"
    );

    let z = try_alloc_zeroed(&mut bump, layout(0, 32)).unwrap();
    assert!(!z.is_null());
    assert_eq!(z as usize % 32, 0);
    assert_eq!(bump.used(), 0);

    // realloc 到零大小 → 返回对齐悬挂指针并释放旧块（旧块本为零大小，dealloc 为空操作）。
    let z2 = unsafe { try_realloc(&mut bump, p, zero8, layout(0, 64)) }.unwrap();
    assert!(!z2.is_null());
    assert_eq!(z2 as usize % 64, 0);
    assert_eq!(bump.used(), 0);
    unsafe { dealloc(&mut bump, z2, layout(0, 64)) };

    // 注入器对零大小请求不计数、不触碰内层分配器。
    let mut injector = FailureInjector::new(TestBump::new(0), 0);
    let d = try_alloc(&mut injector, zero8).unwrap();
    assert!(!d.is_null());
    assert_eq!(injector.alloc_attempts(), 0);
}

#[test]
fn try_alloc_returns_err_not_null() {
    let l = layout(64, 8);
    let mut injector = FailureInjector::new(TestBump::new(16), 0);

    assert!(matches!(
        try_alloc(&mut injector, l),
        Err(AllocError::OutOfMemory)
    ));
    assert!(matches!(
        try_alloc_zeroed(&mut injector, l),
        Err(AllocError::OutOfMemory)
    ));
    assert_eq!(injector.alloc_attempts(), 2);

    // 放行一次：成功返回非空、对齐块；随后预算耗尽 → Err 而非 null。
    let mut injector = FailureInjector::new(TestBump::new(16), 1);
    let p = try_alloc(&mut injector, l).unwrap();
    assert!(!p.is_null());
    assert_eq!(p as usize % 8, 0);
    // SAFETY: p 为刚分配的 64 字节可写块。
    unsafe { ptr::write_bytes(p, 0x2A, 64) };
    assert!(matches!(
        try_alloc(&mut injector, l),
        Err(AllocError::OutOfMemory)
    ));
    // 失败请求不破坏已成功块。
    // SAFETY: p 仍有效且未释放。
    assert_eq!(unsafe { *p.add(63) }, 0x2A);
    // SAFETY: p 来自同一注入器的成功分配，布局相同且未释放。
    unsafe { dealloc(&mut injector, p, l) };
}

#[test]
fn alloc_zeroed_returns_zeroed_memory_while_alloc_is_uninitialized() {
    let mut bump = TestBump::new(8);
    let l = layout(24, 8);

    // alloc 不保证清零：测试区域初值为 0xA5，未初始化分配应保留原字节。
    let raw = try_alloc(&mut bump, l).unwrap();
    // SAFETY: 刚分配 24 字节可读可写。
    let raw_bytes = unsafe { slice::from_raw_parts(raw, 24) };
    assert!(
        raw_bytes.iter().all(|&b| b == 0xA5),
        "raw={raw:p} bytes={raw_bytes:?}"
    );

    // alloc_zeroed 成功后全部为 0。
    let zeroed = try_alloc_zeroed(&mut bump, l).unwrap();
    // SAFETY: 刚分配 24 字节可读。
    let zeroed_bytes = unsafe { slice::from_raw_parts(zeroed, 24) };
    assert!(zeroed_bytes.iter().all(|&b| b == 0));
    // SAFETY: 两块均来自同一 TestBump，布局相同且未释放。
    unsafe {
        dealloc(&mut bump, raw, l);
        dealloc(&mut bump, zeroed, l);
    }
}

#[test]
fn realloc_failure_preserves_old_block() {
    let old = layout(16, 8);
    let new = layout(64, 16);
    // 放行第一次（旧块），realloc 的新分配被注入失败。
    let mut injector = FailureInjector::new(TestBump::new(32), 1);
    let p = try_alloc(&mut injector, old).unwrap();
    let pattern: Vec<u8> = (0..16u8)
        .map(|i| i.wrapping_mul(7).wrapping_add(3))
        .collect();
    // SAFETY: p 为 16 字节可写块。
    unsafe { ptr::copy_nonoverlapping(pattern.as_ptr(), p, 16) };

    let result = unsafe { try_realloc(&mut injector, p, old, new) };
    assert!(matches!(result, Err(AllocError::OutOfMemory)));
    assert_eq!(
        injector.alloc_attempts(),
        2,
        "realloc must attempt a new allocation"
    );

    // 失败后旧块保持有效且内容逐字节不变。
    // SAFETY: p 仍为有效的 16 字节块，未被释放。
    let now = unsafe { slice::from_raw_parts(p, 16) };
    assert_eq!(now, &pattern[..]);
    // SAFETY: p 来自同一注入器，布局相同且未释放。
    unsafe { dealloc(&mut injector, p, old) };
}

#[test]
fn realloc_success_preserves_prefix_and_aligns_to_new_layout() {
    let old = layout(16, 8);
    let new = layout(32, 16);
    let mut injector = FailureInjector::new(TestBump::new(32), 2);
    let p = try_alloc(&mut injector, old).unwrap();
    let pattern: Vec<u8> = (0..16u8).collect();
    // SAFETY: p 为 16 字节可写块。
    unsafe { ptr::copy_nonoverlapping(pattern.as_ptr(), p, 16) };

    // SAFETY: p 来自同一注入器、布局为 old 且未释放。
    let q = unsafe { try_realloc(&mut injector, p, old, new) }.unwrap();
    assert!(!q.is_null());
    assert_eq!(
        q as usize % 16,
        0,
        "realloc success must honour new alignment"
    );
    // SAFETY: q 为 32 字节有效块，前 16 字节来自旧块。
    let now = unsafe { slice::from_raw_parts(q, 16) };
    assert_eq!(now, &pattern[..]);
    // SAFETY: q 来自同一注入器，布局为 new 且未释放。
    unsafe { dealloc(&mut injector, q, new) };
}

#[test]
fn oom_policy_is_written_down_as_panic() {
    assert_eq!(DEFAULT_OOM_POLICY, OomPolicy::Panic);
}

#[test]
#[should_panic(expected = "out of memory")]
fn alloc_or_oom_panics_instead_of_returning_null() {
    let mut injector = FailureInjector::new(TestBump::new(16), 0);
    // 若默认路径返回 null/空值，本测试不会 panic，因而失败。
    let _ = alloc_or_oom(&mut injector, layout(64, 8));
}

#[test]
#[should_panic(expected = "out of memory")]
fn alloc_zeroed_or_oom_panics_instead_of_returning_null() {
    let mut injector = FailureInjector::new(TestBump::new(16), 0);
    let _ = alloc_zeroed_or_oom(&mut injector, layout(64, 8));
}

#[test]
#[should_panic(expected = "out of memory")]
fn realloc_or_oom_panics_on_failure() {
    let old = layout(16, 8);
    let new = layout(64, 16);
    let mut injector = FailureInjector::new(TestBump::new(32), 1);
    let p = try_alloc(&mut injector, old).unwrap();
    // SAFETY: p 来自同一注入器、布局为 old 且未释放；新分配将被注入失败 → panic。
    let _ = unsafe { realloc_or_oom(&mut injector, p, old, new) };
}
