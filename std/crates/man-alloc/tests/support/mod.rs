//! 测试支撑：基于固定内存的 bump 分配器（仅测试；单块 dealloc 为空操作）。

use man_alloc::{AllocResult, Allocator, Layout, Region};

/// 由 `Box<[u64]>` 支撑的测试分配器：地址稳定、按 8 字节对齐；`dealloc` 不回收单块。
pub struct TestBump {
    region: Region,
    _storage: Box<[u64]>,
}

impl TestBump {
    /// 创建 `words` 个 `u64` 的测试区域（字节初始为 `0xA5`）。
    pub fn new(words: usize) -> TestBump {
        let mut storage = vec![0xA5A5_A5A5_A5A5_A5A5u64; words].into_boxed_slice();
        let base = storage.as_mut_ptr().cast::<u8>();
        let len = storage.len() * core::mem::size_of::<u64>();
        // SAFETY: `storage` 是堆上 Box 的独占内存（移动 Box 不改变其堆地址），生命周期由
        // 字段 `_storage` 保证到 TestBump 释放；Region 不拥有/不释放该内存。
        let region = unsafe { Region::from_raw_parts(base, len) };
        TestBump {
            region,
            _storage: storage,
        }
    }

    pub fn used(&self) -> usize {
        self.region.used()
    }
}

impl Allocator for TestBump {
    fn alloc(&mut self, layout: Layout) -> AllocResult<*mut u8> {
        self.region.try_alloc(layout)
    }

    unsafe fn dealloc(&mut self, _ptr: *mut u8, _layout: Layout) {
        // 测试用 bump：不回收单块；默认 realloc 通过 alloc+copy 仍可验证语义，
        // 旧块泄漏在测试结束后随 `_storage` 一起释放。
    }
}
