//! GL-04c / 23 章 §4.4、§5.2：`Send`/`Sync` 自动推导矩阵（`l-types` 第一刀）。
//!
//! 这里测的是**类型级分类**，不是线程 API（v1 无 `thread::spawn`）。
//! 强制点：不可变 `static` 必须 `Sync`（`E-STATIC-NOT-SYNC`，见 `crates/lanc/tests/checks.rs`）。

use l_types::{Target, TypeTable};

fn table() -> TypeTable {
    TypeTable::new(Target::X86_64)
}

fn send_sync(t: &TypeTable, ty: l_types::TyId) -> (bool, bool) {
    (t.data(ty).is_send(t), t.data(ty).is_sync(t))
}

#[test]
fn scalars_and_atomics_are_send_sync() {
    let mut t = table();
    let tys = [
        t.i8(),
        t.u32(),
        t.i64(),
        t.u64(),
        t.usize(),
        t.f32(),
        t.f64(),
        t.bool(),
        t.char(),
        t.unit(),
        t.never(),
        t.str_ty(),
        t.atomic(32),
        t.atomic(64),
        t.atomic(8),
        t.atomic(16),
    ];
    for ty in tys {
        assert_eq!(send_sync(&t, ty), (true, true), "标量/原子应 Send+Sync");
    }
    let fmt = t.format_ty();
    assert_eq!(send_sync(&t, fmt), (false, false), "Format 不是值");
}

#[test]
fn raw_pointers_and_caps_are_neither() {
    let mut t = table();
    let u8_ty = t.u8();
    let p_const = t.ptr(false, u8_ty);
    let p_mut = t.ptr(true, u8_ty);
    assert_eq!(send_sync(&t, p_const), (false, false), "SS-4");
    assert_eq!(send_sync(&t, p_mut), (false, false), "SS-4");
    let atomic = t.atomic(64);
    let cap = t.cap(atomic);
    assert_eq!(
        send_sync(&t, cap),
        (false, false),
        "SS-5：Cap 绑定授权上下文"
    );
}

#[test]
fn refs_follow_ss3() {
    let mut t = table();
    let u64_ty = t.u64();
    let atomic = t.atomic(64);
    let u32_ty = t.u32();
    let mmio = t.mmio_ty(u32_ty);
    let raw = t.ptr(true, u64_ty);

    let r_u64 = t.reference(false, u64_ty);
    let rm_u64 = t.reference(true, u64_ty);
    let r_atomic = t.reference(false, atomic);
    let r_mmio = t.reference(false, mmio);
    let rm_mmio = t.reference(true, mmio);
    let r_raw = t.reference(false, raw);
    let rm_raw = t.reference(true, raw);

    assert_eq!(send_sync(&t, r_u64), (true, true));
    assert_eq!(send_sync(&t, rm_u64), (true, true));
    assert_eq!(send_sync(&t, r_atomic), (true, true));
    // &T Send ⇔ T Sync；&T Sync ⇔ T Sync —— Mmio 非 Sync
    assert_eq!(send_sync(&t, r_mmio), (false, false));
    // &mut T Send ⇔ T Send；&mut T Sync ⇔ T Sync —— Mmio 是 Send
    assert_eq!(send_sync(&t, rm_mmio), (true, false));
    assert_eq!(send_sync(&t, r_raw), (false, false));
    assert_eq!(send_sync(&t, rm_raw), (false, false));
}

#[test]
fn mmio_and_volatile_are_send_but_not_sync() {
    let mut t = table();
    let u32_ty = t.u32();
    let raw = t.ptr(false, u32_ty);
    let mmio = t.mmio_ty(u32_ty);
    let vol = t.volatile_ty(u32_ty);
    let vol_raw = t.volatile_ty(raw);
    assert_eq!(send_sync(&t, mmio), (true, false), "SS-6");
    assert_eq!(
        send_sync(&t, vol),
        (true, false),
        "SS-7：Volatile<T> Send 随 T、非 Sync"
    );
    assert_eq!(
        send_sync(&t, vol_raw),
        (false, false),
        "Volatile<*mut T>：Send 随 T"
    );
}

#[test]
fn aggregates_are_all_fields() {
    let mut t = table();
    let u64_ty = t.u64();
    let atomic = t.atomic(64);
    let raw = t.ptr(true, u64_ty);
    let mmio = t.mmio_ty(u64_ty);

    // 聚合：全部字段 Send/Sync 才成立
    let good = t.define_struct(
        "Good",
        vec![("a".to_string(), u64_ty), ("b".to_string(), atomic)],
    );
    let bad = t.define_struct(
        "Bad",
        vec![("a".to_string(), u64_ty), ("p".to_string(), raw)],
    );
    let reg = t.define_struct("Reg", vec![("m".to_string(), mmio)]);
    assert_eq!(send_sync(&t, good), (true, true));
    assert_eq!(
        send_sync(&t, bad),
        (false, false),
        "含裸指针的 struct 不是 Send/Sync"
    );
    assert_eq!(
        send_sync(&t, reg),
        (true, false),
        "含 Mmio 的 struct：Send 非 Sync"
    );

    let arr_good = t.array(atomic, 4);
    let arr_bad = t.array(raw, 4);
    assert_eq!(send_sync(&t, arr_good), (true, true));
    assert_eq!(send_sync(&t, arr_bad), (false, false));

    let tup_good = t.tuple(vec![u64_ty, atomic]);
    let tup_bad = t.tuple(vec![u64_ty, raw]);
    let tup_mmio = t.tuple(vec![u64_ty, mmio]);
    assert_eq!(send_sync(&t, tup_good), (true, true));
    assert_eq!(send_sync(&t, tup_bad), (false, false));
    assert_eq!(send_sync(&t, tup_mmio), (true, false));

    // 容器
    let string = t.string_ty();
    let vec_good = t.vec_ty(u64_ty);
    let vec_bad = t.vec_ty(raw);
    assert_eq!(send_sync(&t, string), (true, true));
    assert_eq!(send_sync(&t, vec_good), (true, true));
    assert_eq!(send_sync(&t, vec_bad), (false, false));
}

#[test]
fn enums_are_all_variants() {
    let mut t = table();
    let u64_ty = t.u64();
    let raw = t.ptr(true, u64_ty);
    let atomic = t.atomic(64);

    let good = t.define_enum(
        "GoodE",
        vec![
            ("A".to_string(), vec![]),
            ("B".to_string(), vec![u64_ty, atomic]),
        ],
    );
    let bad = t.define_enum(
        "BadE",
        vec![
            ("A".to_string(), vec![]),
            ("B".to_string(), vec![u64_ty, raw]),
        ],
    );
    assert_eq!(send_sync(&t, good), (true, true));
    assert_eq!(send_sync(&t, bad), (false, false), "任一变体含裸指针就不是");
}

#[test]
fn fn_pointers_are_send_sync_but_closures_and_dyn_are_not() {
    let mut t = table();
    let u64_ty = t.u64();
    let f = t.fn_ty(vec![u64_ty], u64_ty);
    assert_eq!(send_sync(&t, f), (true, true), "SS-8：无捕获函数指针");

    let env = t.tuple(vec![u64_ty, u64_ty]);
    let closure = t.closure(vec![u64_ty], u64_ty, env);
    assert_eq!(send_sync(&t, closure), (false, false), "SS-8：闭包不自动");

    let obj = t.trait_object(0, "Shape");
    let dyn_fn = t.dyn_fn_object(vec![u64_ty], u64_ty);
    assert_eq!(send_sync(&t, obj), (false, false));
    assert_eq!(send_sync(&t, dyn_fn), (false, false));
}

#[test]
fn slice_follows_element() {
    let mut t = table();
    let u64_ty = t.u64();
    let raw = t.ptr(true, u64_ty);
    let slice_good = t.slice(u64_ty);
    let slice_bad = t.slice(raw);
    assert_eq!(send_sync(&t, slice_good), (true, true));
    assert_eq!(send_sync(&t, slice_bad), (false, false));
    // &[u64] 等价于 &Slice(u64)：Send/Sync ⇔ Slice Sync
    let r_slice = t.reference(false, slice_good);
    assert_eq!(send_sync(&t, r_slice), (true, true));
}

#[test]
fn recursive_types_terminate_coinductively() {
    let mut t = table();
    // struct Node { next: &mut Node }：环经 &mut 回到自身 → coinductive 成立。
    let node = t.define_struct("Node", vec![]);
    let next = t.reference(true, node);
    t.fill_struct(node, vec![("next".to_string(), next)]);
    assert_eq!(send_sync(&t, node), (true, true));

    // struct Loop { p: *mut Loop }：环被裸指针截断（裸指针非 Send/Sync）。
    let lp = t.define_struct("Loop", vec![]);
    let p = t.ptr(true, lp);
    t.fill_struct(lp, vec![("p".to_string(), p)]);
    assert_eq!(send_sync(&t, lp), (false, false));
}

/// 23 章 SYN-3/§5.2（第 152 轮）：`Shared<T>` 的 Send/Sync 都要求 `T: Send`。
#[test]
fn shared_is_send_sync_iff_inner_is_send() {
    let mut t = table();
    let u64_ty = t.u64();
    let s = t.shared_ty(u64_ty);
    assert_eq!(send_sync(&t, s), (true, true), "Shared<u64> 是 Send+Sync");
    // 裸指针非 Send → Shared<*mut u64> 既非 Send 也非 Sync（令牌保护不豁免 T 的 Send）
    let raw = t.ptr(true, u64_ty);
    let bad = t.shared_ty(raw);
    assert_eq!(
        send_sync(&t, bad),
        (false, false),
        "SS-4：T 非 Send 时 Shared<T> 也非"
    );
    // 非 Copy（共享单元复制 = 凭空多别名）；布局与 T 相同
    assert!(!t.data(s).is_copy(&t));
    assert_eq!(t.layout_of(s), t.layout_of(u64_ty));
}

/// GL-11c R13：`std::sync::MutexGuard` 绑定持有线程——非 Copy、非 Send、非 Sync，
/// 且 needs_drop=true 以便作用域退出自动解锁。
#[test]
fn mutex_guard_is_non_copy_non_send_non_sync_and_needs_drop() {
    let mut t = table();
    let handle = t.i64();
    let guard = t.define_struct(
        "std::sync::MutexGuard",
        vec![("handle".to_string(), handle)],
    );
    assert!(!t.data(guard).is_copy(&t), "MutexGuard 非 Copy");
    assert_eq!(
        send_sync(&t, guard),
        (false, false),
        "MutexGuard 绑定线程：非 Send 非 Sync"
    );
    assert!(t.data(guard).needs_drop(&t), "MutexGuard 必须跑 drop glue");
}

/// 2027-01-03 GL-11c R13：`Cell<T>`/`RefCell<T>` 的内部可变性静态分类——Send 随内部值，
/// 恒 !Sync（SS-7），且内部可变性类型非 Copy（mono 实例化名 `Cell$...`/`RefCell$...`）。
#[test]
fn cell_refcell_are_send_iff_inner_send_and_never_sync() {
    let mut t = table();
    let i64_ty = t.i64();
    let cell = t.define_struct("Cell$i64", vec![("value".to_string(), i64_ty)]);
    let refcell = t.define_struct(
        "RefCell$i64",
        vec![
            ("value".to_string(), i64_ty),
            ("borrow".to_string(), i64_ty),
        ],
    );
    assert_eq!(send_sync(&t, cell), (true, false), "Cell<i64> Send 非 Sync");
    assert_eq!(
        send_sync(&t, refcell),
        (true, false),
        "RefCell<i64> Send 非 Sync"
    );
    assert!(!t.data(cell).is_copy(&t), "Cell 非 Copy");
    assert!(!t.data(refcell).is_copy(&t), "RefCell 非 Copy");
    let raw = t.ptr(true, i64_ty);
    let raw_cell = t.define_struct("Cell$raw", vec![("value".to_string(), raw)]);
    assert_eq!(send_sync(&t, raw_cell), (false, false), "Cell<raw> 非 Send");
}

/// 2027-01-03 GL-11c R13：`ManuallyDrop<T>` 按定义不运行内部值的析构（mono 名
/// `ManuallyDrop$...`）；Copy 仍跟随内部 T。
#[test]
fn manually_drop_suppresses_inner_drop() {
    let mut t = table();
    let string = t.string_ty();
    let md_string = t.define_struct("ManuallyDrop$String", vec![("value".to_string(), string)]);
    assert!(
        !t.data(md_string).needs_drop(&t),
        "ManuallyDrop<String> 不应析构内部 String"
    );
    assert!(
        !t.data(md_string).is_copy(&t),
        "ManuallyDrop<String> 仍非 Copy"
    );
    let i64_ty = t.i64();
    let md_i64 = t.define_struct("ManuallyDrop$i64", vec![("value".to_string(), i64_ty)]);
    assert!(!t.data(md_i64).needs_drop(&t), "ManuallyDrop<i64> 无析构");
    assert!(t.data(md_i64).is_copy(&t), "ManuallyDrop<i64> 仍 Copy");
}

/// 2027-01-03 GL-11c R13：`MaybeUninit<T>` 可能未初始化，按定义不运行内部值的析构
/// （mono 名 `MaybeUninit$...`）；Send/Sync/Copy 仍按内部 T 推导。
#[test]
fn maybe_uninit_suppresses_inner_drop() {
    let mut t = table();
    let string = t.string_ty();
    let mu_string = t.define_struct("MaybeUninit$String", vec![("value".to_string(), string)]);
    assert!(
        !t.data(mu_string).needs_drop(&t),
        "MaybeUninit<String> 不应析构内部 String"
    );
    assert!(
        !t.data(mu_string).is_copy(&t),
        "MaybeUninit<String> 仍非 Copy"
    );
    let i64_ty = t.i64();
    let mu_i64 = t.define_struct("MaybeUninit$i64", vec![("value".to_string(), i64_ty)]);
    assert!(!t.data(mu_i64).needs_drop(&t), "MaybeUninit<i64> 无析构");
    assert!(t.data(mu_i64).is_copy(&t), "MaybeUninit<i64> 仍 Copy");
    assert_eq!(
        send_sync(&t, mu_i64),
        (true, true),
        "MaybeUninit<i64> 的 Send/Sync 随内部 T"
    );
    let raw = t.ptr(true, i64_ty);
    let mu_raw = t.define_struct("MaybeUninit$raw", vec![("value".to_string(), raw)]);
    assert_eq!(
        send_sync(&t, mu_raw),
        (false, false),
        "MaybeUninit<raw> 非 Send/非 Sync"
    );
}

/// 2027-01-03 GL-11c R13：`Rc<T>` 以裸指针持有共享堆块 → 聚合字段推导为
/// 非 Send/非 Sync（单线程引用计数；`Arc<T>` 的跨线程语义仍待续）。
#[test]
fn rc_with_raw_pointer_is_not_send_sync() {
    let mut t = table();
    let i64_ty = t.i64();
    let raw = t.ptr(true, i64_ty);
    let rc = t.define_struct("Rc$i64", vec![("ptr".to_string(), raw)]);
    assert_eq!(
        send_sync(&t, rc),
        (false, false),
        "Rc 持有裸指针应非 Send/非 Sync"
    );
}

/// 2027-01-03 GL-11c R13：`Arc<T>` 的 Send/Sync ⇔ T: Send + Sync（arc_inner 从
/// ptr→ArcBox→MaybeUninit 取出 T）；Rc 与 Arc 的跨线程差异由此体现。
#[test]
fn arc_send_sync_follows_inner() {
    let mut t = table();
    let i64_ty = t.i64();
    let usize_ty = t.usize();
    let string = t.string_ty();
    let raw = t.ptr(true, i64_ty);

    let mu_i = t.define_struct("MaybeUninit$i64", vec![("value".to_string(), i64_ty)]);
    let box_i = t.define_struct(
        "ArcBox$i64",
        vec![
            ("strong".to_string(), usize_ty),
            ("value".to_string(), mu_i),
        ],
    );
    let ptr_i = t.ptr(true, box_i);
    let arc_i = t.define_struct("Arc$i64", vec![("ptr".to_string(), ptr_i)]);
    assert_eq!(send_sync(&t, arc_i), (true, true), "Arc<i64> 应 Send+Sync");

    let mu_s = t.define_struct("MaybeUninit$String", vec![("value".to_string(), string)]);
    let box_s = t.define_struct(
        "ArcBox$String",
        vec![
            ("strong".to_string(), usize_ty),
            ("value".to_string(), mu_s),
        ],
    );
    let ptr_s = t.ptr(true, box_s);
    let arc_s = t.define_struct("Arc$String", vec![("ptr".to_string(), ptr_s)]);
    assert_eq!(
        send_sync(&t, arc_s),
        (true, true),
        "Arc<String> 应 Send+Sync"
    );

    let mu_r = t.define_struct("MaybeUninit$raw", vec![("value".to_string(), raw)]);
    let box_r = t.define_struct(
        "ArcBox$raw",
        vec![
            ("strong".to_string(), usize_ty),
            ("value".to_string(), mu_r),
        ],
    );
    let ptr_r = t.ptr(true, box_r);
    let arc_r = t.define_struct("Arc$raw", vec![("ptr".to_string(), ptr_r)]);
    assert_eq!(
        send_sync(&t, arc_r),
        (false, false),
        "Arc<raw> 非 Send/非 Sync"
    );

    let cell = t.define_struct("Cell$i64", vec![("value".to_string(), i64_ty)]);
    let mu_c = t.define_struct("MaybeUninit$Cell", vec![("value".to_string(), cell)]);
    let box_c = t.define_struct(
        "ArcBox$Cell",
        vec![
            ("strong".to_string(), usize_ty),
            ("value".to_string(), mu_c),
        ],
    );
    let ptr_c = t.ptr(true, box_c);
    let arc_c = t.define_struct("Arc$Cell", vec![("ptr".to_string(), ptr_c)]);
    assert_eq!(
        send_sync(&t, arc_c),
        (false, false),
        "Arc<Cell<i64>> 非 Send/非 Sync（要求 T: Send+Sync）"
    );
}

/// 2027-01-03 GL-11c R13：`ArcWeak<T>` 的 Send/Sync ⇔ T: Send + Sync（同 Arc）；
/// `RcWeak<T>` 走裸指针聚合默认 → 非 Send/非 Sync。
#[test]
fn arc_weak_send_sync_follows_inner() {
    let mut t = table();
    let i64_ty = t.i64();
    let usize_ty = t.usize();
    let raw = t.ptr(true, i64_ty);

    let mu_i = t.define_struct("MaybeUninit$i64", vec![("value".to_string(), i64_ty)]);
    let box_i = t.define_struct(
        "ArcBox$i64",
        vec![
            ("strong".to_string(), usize_ty),
            ("value".to_string(), mu_i),
        ],
    );
    let ptr_i = t.ptr(true, box_i);
    let arc_i = t.define_struct("Arc$i64", vec![("ptr".to_string(), ptr_i)]);
    let aw_i = t.define_struct("ArcWeak$i64", vec![("ptr".to_string(), ptr_i)]);
    assert_eq!(
        send_sync(&t, aw_i),
        (true, true),
        "ArcWeak<i64> 应 Send+Sync"
    );
    assert_eq!(send_sync(&t, arc_i), (true, true), "Arc<i64> 仍 Send+Sync");

    let mu_r = t.define_struct("MaybeUninit$raw", vec![("value".to_string(), raw)]);
    let box_r = t.define_struct(
        "ArcBox$raw",
        vec![
            ("strong".to_string(), usize_ty),
            ("value".to_string(), mu_r),
        ],
    );
    let ptr_r = t.ptr(true, box_r);
    let aw_r = t.define_struct("ArcWeak$raw", vec![("ptr".to_string(), ptr_r)]);
    assert_eq!(
        send_sync(&t, aw_r),
        (false, false),
        "ArcWeak<raw> 非 Send/非 Sync"
    );

    let mu_rc = t.define_struct("MaybeUninit$i64r", vec![("value".to_string(), i64_ty)]);
    let rc_box = t.define_struct(
        "RcBox$i64",
        vec![
            ("strong".to_string(), usize_ty),
            ("value".to_string(), mu_rc),
        ],
    );
    let rc_ptr = t.ptr(true, rc_box);
    let rw_i = t.define_struct("RcWeak$i64", vec![("ptr".to_string(), rc_ptr)]);
    assert_eq!(
        send_sync(&t, rw_i),
        (false, false),
        "RcWeak<i64> 非 Send/非 Sync"
    );
}
