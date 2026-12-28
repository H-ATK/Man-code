//! 硬规则 3 的**类型矩阵**：每个 `TyData` 变体都必须有一条正例/负例矩阵。
//!
//! 驱动源是 `TyKind::ALL`（= `TyData::ALL_KINDS`）；`TyData::kind()` 是穷尽 match，
//! 新增 `TyData` 变体时这里会编译失败/计数失败，不允许"加变体不登记"。
//!
//! 每个变体断言五件事：
//! 1. `kind()` 往返一致；
//! 2. `is_copy` 与声明一致；
//! 3. `needs_drop` 与声明一致；
//! 4. 有布局的能算布局；`Format` 没有布局必须 panic（负例）；
//! 5. `is_send`/`is_sync` 与 23 章 §5.2 的声明一致（GL-04c）。

use l_types::{Target, TyData, TyKind, TypeTable};

/// (kind, is_copy, needs_drop, has_layout, is_send, is_sync)
const EXPECTED: &[(TyKind, bool, bool, bool, bool, bool)] = &[
    (TyKind::Int, true, false, true, true, true),
    (TyKind::Float, true, false, true, true, true),
    (TyKind::Bool, true, false, true, true, true),
    (TyKind::Char, true, false, true, true, true),
    (TyKind::Never, true, false, true, true, true),
    (TyKind::Unit, true, false, true, true, true),
    (TyKind::Str, true, false, true, true, true),
    // `Format` 没有布局：只能传给 print/format（负例：layout_of 必须 panic）
    // 它也不是可共享的运行期值 → 既非 Send 也非 Sync
    (TyKind::Format, true, false, false, false, false),
    // 裸指针既非 Send 也非 Sync（SS-4）
    (TyKind::Ptr, true, false, true, false, false),
    // 样本是 `&i64`：&T Send/Sync ⇔ T Sync（SS-3；i64 恒 Sync）
    (TyKind::Ref, true, false, true, true, true),
    (TyKind::Array, true, false, true, true, true),
    (TyKind::Slice, true, false, true, true, true),
    (TyKind::Tuple, true, false, true, true, true),
    (TyKind::Struct, true, false, true, true, true),
    // 枚举含 tag：整体不是 Copy（复制会丢变体信息）；载荷全 Send/Sync → 整体 Send/Sync
    (TyKind::Enum, false, false, true, true, true),
    // 能力永远不是 Copy：复制能力等于伪造权限；也非 Send/Sync（SS-5）
    // Cap（第 157 轮）：非 Copy；needs_drop=true 仅用于 move 追踪（析构 glue 空操作、不分配；
    // `[cap, cap]`/重复按值传参/含 Cap 结构体复制由 move 检查拒绝）。
    (TyKind::Cap, false, true, true, false, false),
    // 原子有内部可变性：不是 Copy；但是 Send+Sync（SS-7）
    (TyKind::Atomic, false, false, true, true, true),
    (TyKind::String, false, true, true, true, true),
    (TyKind::Vec, false, true, true, true, true),
    // Box<T>（GL-11c R25）：非 Copy；needs_drop=true（析构 = free 堆内存）；样本 T=i64 → Send+Sync
    (TyKind::Box, false, true, true, true, true),
    (TyKind::HashMap, false, true, true, true, true),
    // UserPtr<T> / UserSlice<T>（GAP-07 R27）：Copy、无析构；同裸指针非 Send/非 Sync
    (TyKind::UserPtr, true, false, true, false, false),
    (TyKind::UserSlice, true, false, true, false, false),
    (TyKind::Fn, true, false, true, true, true),
    (TyKind::TraitObject, true, false, true, false, false),
    (TyKind::Closure, true, false, true, false, false),
    (TyKind::DynFnObject, true, false, true, false, false),
    // Volatile<T>：Send 随 T（样本 T=i64），非 Sync（SS-7）
    (TyKind::Volatile, true, false, true, true, false),
    // Mmio<T>：Send，非 Sync（SS-6）
    (TyKind::Mmio, true, false, true, true, false),
    // Shared<T>（第 152 轮，SYN-3）：非 Copy；needs_drop=true 用于 move 追踪（析构 glue 空操作、不分配）；
    // 样本 T=i64 → Send+Sync（共享访问由 CS 令牌保护；Send/Sync 都要求 T: Send）
    (TyKind::Shared, false, true, true, true, true),
    // GL-04c M1（task-147）：SpinLock<T>/Once<T>：非 Copy；needs_drop=true（move 追踪；析构 glue 空操作）；隐藏布局 16B/8；Send+Sync（同 Shared：T 须 Send）
    (TyKind::SpinLock, false, true, true, true, true),
    (TyKind::Once, false, true, true, true, true),
    // GL-04c M1：SpinGuard<T>：非 Copy；needs_drop=true（drop 时 release）；隐藏表示=锁地址 ptr（8B/8）；!Send/!Sync（SL-4 绑上下文）
    (TyKind::SpinGuard, false, true, true, false, false),
];

/// 为每个变体构造一个**真实、可布局**的代表类型。
fn sample(t: &mut TypeTable, kind: TyKind, i64_ty: l_types::TyId) -> l_types::TyId {
    match kind {
        TyKind::Int => i64_ty,
        TyKind::Float => t.f64(),
        TyKind::Bool => t.bool(),
        TyKind::Char => t.char(),
        TyKind::Never => t.never(),
        TyKind::Unit => t.unit(),
        TyKind::Str => t.intern(TyData::Str),
        TyKind::Format => t.format_ty(),
        TyKind::Ptr => t.ptr(false, i64_ty),
        TyKind::Ref => t.reference(false, i64_ty),
        TyKind::Array => t.array(i64_ty, 2),
        TyKind::Slice => t.slice(i64_ty),
        TyKind::Tuple => t.tuple(vec![i64_ty]),
        TyKind::Struct => t.define_struct("S", vec![("f".to_string(), i64_ty)]),
        TyKind::Enum => t.define_enum(
            "E",
            vec![("A".to_string(), vec![]), ("B".to_string(), vec![i64_ty])],
        ),
        TyKind::Cap => t.cap(i64_ty),
        TyKind::Atomic => t.atomic(64),
        TyKind::String => t.string_ty(),
        TyKind::Vec => t.vec_ty(i64_ty),
        TyKind::Box => t.box_ty(i64_ty),
        TyKind::HashMap => t.hashmap_ty(i64_ty, i64_ty),
        TyKind::UserPtr => t.user_ptr_ty(i64_ty),
        TyKind::UserSlice => t.user_slice_ty(i64_ty),
        TyKind::Fn => t.fn_ty(vec![i64_ty], i64_ty),
        TyKind::TraitObject => t.trait_object(0, "Shape"),
        TyKind::Closure => {
            let env = t.tuple(vec![i64_ty, i64_ty]);
            t.closure(vec![i64_ty], i64_ty, env)
        }
        TyKind::DynFnObject => t.dyn_fn_object(vec![i64_ty], i64_ty),
        TyKind::Volatile => t.volatile_ty(i64_ty),
        TyKind::Mmio => t.mmio_ty(i64_ty),
        TyKind::Shared => t.shared_ty(i64_ty),
        TyKind::SpinLock => t.spinlock_ty(i64_ty),
        TyKind::Once => t.once_ty(i64_ty),
        TyKind::SpinGuard => t.spinguard_ty(i64_ty),
    }
}

#[test]
fn every_tykind_has_matrix_entry() {
    let kinds = TyKind::ALL;
    assert_eq!(
        kinds.len(),
        EXPECTED.len(),
        "TyKind::ALL 与矩阵表长度不一致：新增变体必须同时登记两者"
    );
    assert_eq!(
        TyData::ALL_KINDS.len(),
        kinds.len(),
        "`TyData::ALL_KINDS` 必须与 `TyKind::ALL` 同步"
    );

    let mut t = TypeTable::new(Target::X86_64);
    let i64_ty = t.i64();
    let mut seen = Vec::new();

    for (idx, &kind) in kinds.iter().enumerate() {
        let (want_kind, want_copy, want_drop, has_layout, want_send, want_sync) = EXPECTED[idx];
        assert_eq!(want_kind, kind, "矩阵表顺序必须与 TyKind::ALL 一致");

        let id = sample(&mut t, kind, i64_ty);
        assert_eq!(t.data(id).kind(), kind, "`{kind:?}` kind() 往返不一致");
        seen.push(kind);

        assert_eq!(
            t.data(id).is_copy(&t),
            want_copy,
            "`{kind:?}` 的 is_copy 与矩阵声明不一致"
        );
        assert_eq!(
            t.data(id).needs_drop(&t),
            want_drop,
            "`{kind:?}` 的 needs_drop 与矩阵声明不一致"
        );
        assert_eq!(
            t.data(id).is_send(&t),
            want_send,
            "`{kind:?}` 的 is_send 与 23 章 §5.2 声明不一致"
        );
        assert_eq!(
            t.data(id).is_sync(&t),
            want_sync,
            "`{kind:?}` 的 is_sync 与 23 章 §5.2 声明不一致"
        );

        if has_layout {
            let layout = t.layout_of(id);
            assert!(layout.align > 0, "`{kind:?}` 有布局但 align = 0（假尺寸）");
        } else {
            // 负例：没有布局的类型必须显式 panic，不能返回假尺寸。
            let no_layout = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = t.layout_of(id);
            }));
            assert!(
                no_layout.is_err(),
                "`{kind:?}` 声明为无布局，但 layout_of 没有 panic"
            );
        }
    }

    let unique: std::collections::BTreeSet<_> = seen.iter().copied().collect();
    assert_eq!(unique.len(), kinds.len(), "TyKind::ALL 存在重复项");
}
