//! `Region` 固定内存 bump 分配器契约测试（G8-0：T-24-FS-01 运行时基础）。

use std::slice;

use man_alloc::{AllocError, Layout, Region};

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).expect("valid test layout")
}

#[test]
fn freestanding_region_try_alloc_budget() {
    // 256 字节栈上固定区域（8 字节对齐）；不依赖任何全局分配器/OS（man-alloc 为 no_std）。
    let mut storage = [0u64; 32];
    let base = storage.as_mut_ptr().cast::<u8>();
    let len = storage.len() * core::mem::size_of::<u64>();
    // SAFETY: storage 在本测试内独占、可写，base+len 恰为数组末尾；Region 不拥有内存。
    let mut region = unsafe { Region::from_raw_parts(base, len) };
    assert_eq!(region.capacity(), 256);
    assert_eq!(region.used(), 0);
    assert_eq!(region.remaining(), 256);

    let l = layout(64, 8);
    let mut ptrs = Vec::new();
    for i in 0..4u8 {
        let p = region
            .try_alloc(l)
            .expect("budget must fit exact 4 x 64 bytes");
        assert!(!p.is_null());
        assert_eq!(p as usize % 8, 0);
        // SAFETY: p 位于 storage 内且可写 64 字节；块互不重叠。
        unsafe { slice::from_raw_parts_mut(p, 64).fill(i + 1) };
        ptrs.push(p);
    }
    assert_eq!(region.used(), 256);
    assert_eq!(region.remaining(), 0);

    // 第 5 次：空间不足 → Err(OutOfMemory)，cursor 不变（不部分提交）。
    assert!(matches!(region.try_alloc(l), Err(AllocError::OutOfMemory)));
    assert_eq!(region.used(), 256);
    assert_eq!(region.remaining(), 0);

    // 各块内容互不覆盖。
    for (i, p) in ptrs.iter().enumerate() {
        // SAFETY: 每块已初始化 64 字节且仍有效。
        let bytes = unsafe { slice::from_raw_parts(*p, 64) };
        assert!(bytes.iter().all(|&b| b == i as u8 + 1));
    }

    // reset：整体回收（cursor 归零），不返还 OS；旧指针悬垂（不再使用）。
    region.reset();
    assert_eq!(region.used(), 0);
    assert_eq!(region.remaining(), 256);
    let again = region
        .try_alloc(l)
        .expect("reset must reclaim the whole budget");
    assert_eq!(again as usize, base as usize);
    // SAFETY: again 位于 storage 内、可写 64 字节。
    unsafe { slice::from_raw_parts_mut(again, 64).fill(0x7E) };
}

#[test]
fn region_try_alloc_honours_layout_alignment_with_unaligned_base() {
    let mut storage = [0u64; 32];
    let raw = storage.as_mut_ptr().cast::<u8>();
    // 基线故意错开 1 字节：base 不是 8/16/64 对齐；长度 255 字节。
    // SAFETY: raw+1 起 255 字节仍在数组中；Region 在本测试内独占该区间。
    let base = unsafe { raw.add(1) };
    let mut region = unsafe { Region::from_raw_parts(base, 255) };

    let l = layout(64, 64);
    let p = region.try_alloc(l).unwrap();
    assert!(!p.is_null());
    assert_eq!(
        p as usize % 64,
        0,
        "must align to Layout.align even when base is not aligned"
    );
    let offset = p as usize - base as usize;
    assert_eq!(region.used(), offset + 64);
    assert!(region.used() <= 255);
    assert_eq!(region.remaining(), 255 - region.used());
    // SAFETY: p 起 64 字节在 storage 区间内可写。
    unsafe { slice::from_raw_parts_mut(p, 64).fill(0x5C) };

    // 8 对齐、8 大小的请求：size 取整后仍为 8，指针按 8 对齐、块不重叠。
    let q = region.try_alloc(layout(8, 8)).unwrap();
    assert_eq!(q as usize % 8, 0);
    assert!(q as usize >= p as usize + 64);
    let q_offset = q as usize - base as usize;
    assert_eq!(region.used(), q_offset + 8);
    assert!(q as usize + 8 <= base as usize + 255);
    // SAFETY: q 起 8 字节在 storage 区间内可写。
    unsafe { slice::from_raw_parts_mut(q, 8).fill(0x33) };
}

#[test]
fn region_overcommit_is_err_and_keeps_cursor() {
    let mut storage = [0u64; 16]; // 128 字节
    let base = storage.as_mut_ptr().cast::<u8>();
    // SAFETY: storage 独占且可写 128 字节。
    let mut region = unsafe { Region::from_raw_parts(base, 128) };
    let l = layout(64, 8);

    let first = region.try_alloc(l).unwrap();
    let second = region.try_alloc(l).unwrap();
    assert_eq!(region.used(), 128);
    assert_eq!(region.remaining(), 0);

    // 再要 1 字节也失败；cursor 不变，不 overcommit。
    assert!(matches!(
        region.try_alloc(layout(1, 1)),
        Err(AllocError::OutOfMemory)
    ));
    assert_eq!(region.used(), 128);

    // 已成功块仍可写（失败未破坏已有分配）。
    // SAFETY: first/second 各 64 字节，均在 storage 内且未重叠。
    unsafe {
        slice::from_raw_parts_mut(first, 64).fill(0xA1);
        slice::from_raw_parts_mut(second, 64).fill(0xB2);
    }
}

#[test]
fn region_zero_size_does_not_consume_budget_and_empty_region_rejects() {
    let mut storage = [0u64; 1]; // 8 字节
    let base = storage.as_mut_ptr().cast::<u8>();
    // SAFETY: storage 独占且可写 8 字节。
    let mut region = unsafe { Region::from_raw_parts(base, 8) };
    let p = region.try_alloc(layout(0, 64)).unwrap();
    assert!(!p.is_null());
    assert_eq!(p as usize % 64, 0);
    assert_eq!(region.used(), 0);
    assert_eq!(region.remaining(), 8);

    // 零容量（非空悬挂基址）Region：非零请求一律 Err；零大小请求仍返回对齐悬挂指针。
    // SAFETY: len == 0；本测试只做零大小请求与非零请求失败路径，不访问任何内存。
    let mut empty = unsafe { Region::from_raw_parts(64 as *mut u8, 0) };
    assert!(empty.is_empty());
    assert_eq!(empty.capacity(), 0);
    assert!(matches!(
        empty.try_alloc(layout(1, 1)),
        Err(AllocError::OutOfMemory)
    ));
    assert_eq!(empty.used(), 0);
    let z = empty.try_alloc(layout(0, 16)).unwrap();
    assert_eq!(z as usize, 16);
}
