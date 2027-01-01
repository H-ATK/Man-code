//! `Pool<T, N>` / `Slot<T>` 固定池定向测试（GAP-17 运行时参考；24 章 R-24.2-g）。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use man_alloc::{Pool, Slot};

#[test]
fn pool_alloc_exhaustion_returns_none() {
    let pool: Pool<u32, 2> = Pool::new();
    assert_eq!(pool.capacity(), 2);
    assert_eq!(pool.used(), 0);
    assert_eq!(pool.available(), 2);
    assert!(pool.is_empty());
    assert!(!pool.is_full());

    let a: Slot<'_, u32> = pool.alloc(10).expect("slot 1");
    let b = pool.alloc(20).expect("slot 2");
    assert_eq!(pool.used(), 2);
    assert_eq!(pool.available(), 0);
    assert!(pool.is_full());
    assert!(!pool.is_empty());
    assert_eq!(*a, 10);
    assert_eq!(*b, 20);

    // 池满 → None（不是 panic、不是阻塞、不 overcommit）。
    assert!(pool.alloc(30).is_none());
    assert_eq!(pool.used(), 2);

    // Drop 归还槽位；后续 alloc 复用。
    drop(a);
    assert_eq!(pool.used(), 1);
    assert_eq!(pool.available(), 1);
    assert!(!pool.is_full());
    let c = pool.alloc(30).expect("freed slot must be reusable");
    assert_eq!(*c, 30);
    assert_eq!(pool.used(), 2);
    assert!(pool.alloc(40).is_none());

    drop(b);
    drop(c);
    assert!(pool.is_empty());
    assert_eq!(pool.used(), 0);
    assert_eq!(pool.available(), 2);
}

#[test]
fn pool_slot_deref_mut_and_drop_returns_slot() {
    let pool: Pool<String, 2> = Pool::new();
    let mut a = pool.alloc(String::from("hello")).expect("slot");
    // DerefMut / get_mut 可变访问。
    a.push_str(" world");
    assert_eq!(a.as_str(), "hello world");
    a.get_mut().push('!');
    assert_eq!(a.get(), "hello world!");
    assert_eq!(pool.used(), 1);
    drop(a);
    assert_eq!(pool.used(), 0);
    assert_eq!(pool.available(), 2);
}

#[test]
fn pool_drop_releases_values_and_slots() {
    struct Tracked(Arc<AtomicUsize>);
    impl Drop for Tracked {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    let drops = Arc::new(AtomicUsize::new(0));
    let pool: Pool<Tracked, 2> = Pool::new();
    let a = pool.alloc(Tracked(Arc::clone(&drops))).expect("slot 1");
    let b = pool.alloc(Tracked(Arc::clone(&drops))).expect("slot 2");
    // 池满：传入值被丢弃（按值所有权语义），槽位账本不变。
    assert!(pool.alloc(Tracked(Arc::clone(&drops))).is_none());
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(pool.used(), 2);

    // Slot Drop：槽位归还且值被析构（每个值恰好一次）。
    drop(a);
    assert_eq!(pool.used(), 1);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
    drop(b);
    assert_eq!(pool.used(), 0);
    assert_eq!(drops.load(Ordering::SeqCst), 3);
    assert_eq!(pool.available(), 2);
}

#[test]
fn pool_zero_capacity_returns_none_and_many_slots_reuse() {
    let empty: Pool<u8, 0> = Pool::new();
    assert_eq!(empty.capacity(), 0);
    assert_eq!(empty.used(), 0);
    assert_eq!(empty.available(), 0);
    assert!(empty.is_empty());
    assert!(empty.is_full());
    assert!(empty.alloc(1).is_none());
    assert_eq!(empty.used(), 0);

    // N=4：全部借出、释放中间槽、再次借出复用；容量恒定。
    let pool: Pool<u16, 4> = Pool::new();
    let mut slots: Vec<Option<Slot<'_, u16>>> = Vec::new();
    for i in 0..4u16 {
        slots.push(Some(pool.alloc(i).unwrap()));
    }
    assert_eq!(pool.capacity(), 4);
    assert_eq!(pool.used(), 4);
    assert!(pool.alloc(99).is_none());
    slots[1] = None;
    assert_eq!(pool.used(), 3);
    let reused = pool.alloc(7).expect("freed middle slot reusable");
    assert_eq!(*reused, 7);
    assert_eq!(pool.used(), 4);
    slots[1] = Some(reused);
    slots.clear();
    assert_eq!(pool.used(), 0);
    assert!(pool.is_empty());
}
