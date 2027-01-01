//! `Pool<T, N>`/`Slot<T>` 操作不分配堆内存（INV-04/05：无隐藏分配）。
//!
//! 单测试二进制 + 计数全局分配器：在测量窗口内 alloc/drop/None 路径的堆分配数必须为 0。

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use man_alloc::Pool;

struct CountingAlloc;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: 所有操作按同一 layout 转发给 System；仅额外计数。
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::SeqCst);
        // SAFETY: 同一 layout 转发给 System。
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: 同一 layout 转发给 System。
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::SeqCst);
        // SAFETY: 同一 layout 转发给 System。
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::SeqCst);
        // SAFETY: 同一 layout/new_size 转发给 System。
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

#[test]
fn pool_operations_do_not_allocate() {
    // 预热（本测试自身/运行时的一次性懒初始化）后清零计数。
    let warm: Pool<u64, 2> = Pool::new();
    let w = warm.alloc(0).expect("warm slot");
    drop(w);
    ALLOCATIONS.store(0, Ordering::SeqCst);

    let pool: Pool<u64, 4> = Pool::new();
    let a = pool.alloc(1).expect("slot 1");
    let b = pool.alloc(2).expect("slot 2");
    let c = pool.alloc(3).expect("slot 3");
    let d = pool.alloc(4).expect("slot 4");
    let none = pool.alloc(5);
    let used_after_full = pool.used();
    drop(a);
    let reused = pool.alloc(6).expect("reused slot");
    drop(b);
    drop(c);
    drop(d);
    drop(reused);
    let used_after_drop = pool.used();

    let allocations = ALLOCATIONS.load(Ordering::SeqCst);
    assert!(none.is_none());
    assert_eq!(used_after_full, 4);
    assert_eq!(used_after_drop, 0);
    assert_eq!(
        allocations, 0,
        "Pool alloc/drop/None paths must not allocate from the heap"
    );
}
