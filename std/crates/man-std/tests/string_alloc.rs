//! G8-1 `String::push_char` OOM 有定义失败测试（T-24-TXT-01 / T-24-HS-03 运行时基础）。
//!
//! 本测试二进制使用可切换失败的全局分配器（仅测试用）：在 `push_char` 需要增长时注入
//! 分配失败，验证它返回 `Err(AllocError::OutOfMemory)`、字符串内容不变、不 panic；
//! 恢复后继续可用。独立测试进程 + 单测试，避免影响其它测试。

use std::alloc::{GlobalAlloc, Layout as StdLayout, System};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};

use man_std::alloc::AllocError;
use man_std::text::String;

struct ToggleAlloc;

static FAIL_ALLOC: AtomicBool = AtomicBool::new(false);

// SAFETY: 所有操作按同一 layout 转发给 System；仅在测试注入窗口内返回 null，且该窗口只覆盖
// `try_reserve` 的失败路径（不触发 `handle_alloc_error`/abort）。
unsafe impl GlobalAlloc for ToggleAlloc {
    unsafe fn alloc(&self, layout: StdLayout) -> *mut u8 {
        if FAIL_ALLOC.load(Ordering::SeqCst) {
            return ptr::null_mut();
        }
        // SAFETY: 同一 layout 转发给 System。
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: StdLayout) {
        // SAFETY: 同一 layout 转发给 System。
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: StdLayout) -> *mut u8 {
        if FAIL_ALLOC.load(Ordering::SeqCst) {
            return ptr::null_mut();
        }
        // SAFETY: 同一 layout 转发给 System。
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: StdLayout, new_size: usize) -> *mut u8 {
        if FAIL_ALLOC.load(Ordering::SeqCst) {
            return ptr::null_mut();
        }
        // SAFETY: 同一 layout/new_size 转发给 System。
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: ToggleAlloc = ToggleAlloc;

#[test]
fn string_push_char_alloc_error_defined() {
    let mut s = String::new();
    // 先填满当前容量，使下一次 push 必须增长分配。
    while s.len() < s.capacity() {
        s.push_char('a').unwrap();
    }
    assert_eq!(s.len(), s.capacity());
    let before_len = s.len();
    let before = s.as_str().to_owned();

    // 注入 OOM：push_char 必须返回 Err(AllocError::OutOfMemory)，不 panic、不改内容。
    FAIL_ALLOC.store(true, Ordering::SeqCst);
    let result = s.push_char('b');
    FAIL_ALLOC.store(false, Ordering::SeqCst);
    assert_eq!(result, Err(AllocError::OutOfMemory));
    assert_eq!(
        s.len(),
        before_len,
        "failed push_char must not change length"
    );
    assert_eq!(
        s.as_str(),
        before.as_str(),
        "failed push_char must not change contents"
    );

    // 恢复后继续增长，内容保持合法 UTF-8。
    s.push_char('é').unwrap();
    assert_eq!(s.as_str(), format!("{before}é"));
    assert!(man_std::text::from_utf8(s.as_bytes()).is_ok());
}
