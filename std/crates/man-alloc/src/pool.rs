//! `Pool<T, N>`：定长槽 + 空闲表的固定池（24 章 R-24.2-g；GAP-17 运行时参考）。
//!
//! 语义（目标形态）：
//! - 容量固定为编译期常量 `N`，不向 OS 申请、不 overcommit；池空 → `alloc` 返回 `None`（**不是 panic**）；
//! - 借出的 `Slot<T>` 在 `Drop` 时归还槽位（RAII；无需手动 free）；同时存活 `Slot` 数 ≤ N；
//! - `Pool` 不实现通用 `Allocator`/`GlobalAlloc`（无任意 `dealloc`/`realloc`；固定容量）；
//! - 操作不分配堆内存（无隐藏分配）；空闲表扫描 O(N)。
//!
//! 运行时参考偏差（诚实口径）：
//! - 本 shim 的 `Slot<T>` 直接拥有值 `T`（值不在 Pool 内联存储；无未初始化槽/`MaybeUninit` API），
//!   固定容量/空闲表/`Option`/Drop 归还语义与目标一致；
//! - Man 可见 `Pool<T,N>`/`Slot<T>`/RAII 属 GL-04b（用户泛型 + Drop）之后的 compiler 层工作，**未接入**；
//! - 本 shim 不提供 `Cap<Region>` 能力约束（GAP-07 目标，未实现）；
//! - 内部用 `Cell` 记录空闲表，故 `Pool` 为 `!Sync`（单线程/ISR 预分配用途；跨线程同步归 23 章）。

use core::array;
use core::cell::Cell;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};

/// 固定容量池（N 个槽）：`alloc` 返回 `Option<Slot<T>>`，池满/零容量 → `None`。
#[derive(Debug)]
pub struct Pool<T, const N: usize> {
    free: [Cell<bool>; N],
    used: Cell<usize>,
    _marker: PhantomData<T>,
}

impl<T, const N: usize> Default for Pool<T, N> {
    fn default() -> Pool<T, N> {
        Pool::new()
    }
}

impl<T, const N: usize> Pool<T, N> {
    /// 构造空池：N 个槽全部空闲；不分配堆内存。
    #[must_use]
    pub fn new() -> Pool<T, N> {
        Pool {
            free: array::from_fn(|_| Cell::new(true)),
            used: Cell::new(0),
            _marker: PhantomData,
        }
    }

    /// 固定容量 `N`。
    #[must_use]
    pub const fn capacity(&self) -> usize {
        N
    }

    /// 当前已借出的槽数。
    #[must_use]
    pub fn used(&self) -> usize {
        self.used.get()
    }

    /// 当前空闲槽数（`N - used`）。
    #[must_use]
    pub fn available(&self) -> usize {
        N - self.used.get()
    }

    /// 是否没有借出的槽。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.used.get() == 0
    }

    /// 是否已满（`available == 0`；容量为 0 时恒为真）。
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.used.get() == N
    }

    /// 借出一个槽并放入 `value`；池满 → `None`（不 panic、不等待、不 overcommit）。
    ///
    /// 所有权语义：`value` 按值传入；池满时 `value` 随本次调用被丢弃（与 `Option` 失败路径一致）。
    pub fn alloc(&self, value: T) -> Option<Slot<'_, T>> {
        let index = self.free.iter().position(Cell::get)?;
        self.free[index].set(false);
        self.used.set(self.used.get() + 1);
        Some(Slot {
            free_cell: &self.free[index],
            used: &self.used,
            value,
        })
    }
}

/// 借出的槽：拥有值 `T`，`Drop` 时归还槽位（RAII；无需手动 free）。
#[derive(Debug)]
pub struct Slot<'a, T> {
    free_cell: &'a Cell<bool>,
    used: &'a Cell<usize>,
    value: T,
}

impl<T> Slot<'_, T> {
    /// 借用槽内值。
    #[must_use]
    pub fn get(&self) -> &T {
        &self.value
    }

    /// 可变借用槽内值。
    pub fn get_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T> Deref for Slot<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Slot<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T> Drop for Slot<'_, T> {
    fn drop(&mut self) {
        // 先归还槽位计数，再让 `value` 的析构运行：即使值的 Drop 观察池/发生恐慌，容量账本一致。
        self.free_cell.set(true);
        self.used.set(self.used.get() - 1);
    }
}
