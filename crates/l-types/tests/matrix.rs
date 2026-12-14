//! 硬规则 3 的**类型矩阵**：每个 `TyData` 变体都必须有一条正例/负例矩阵。
//!
//! 驱动源是 `TyKind::ALL`（= `TyData::ALL_KINDS`）；`TyData::kind()` 是穷尽 match，
//! 新增 `TyData` 变体时这里会编译失败/计数失败，不允许"加变体不登记"。
//!
//! 每个变体断言四件事：
//! 1. `kind()` 往返一致；
//! 2. `is_copy` 与声明一致；
//! 3. `needs_drop` 与声明一致；
//! 4. 有布局的能算布局；`Format` 没有布局必须 panic（负例）。

use l_types::{Target, TyData, TyKind, TypeTable};

/// (kind, is_copy, needs_drop, has_layout)
const EXPECTED: &[(TyKind, bool, bool, bool)] = &[
    (TyKind::Int, true, false, true),
    (TyKind::Float, true, false, true),
    (TyKind::Bool, true, false, true),
    (TyKind::Char, true, false, true),
    (TyKind::Never, true, false, true),
    (TyKind::Unit, true, false, true),
    (TyKind::Str, true, false, true),
    // `Format` 没有布局：只能传给 print/format（负例：layout_of 必须 panic）
    (TyKind::Format, true, false, false),
    (TyKind::Ptr, true, false, true),
    (TyKind::Ref, true, false, true),
    (TyKind::Array, true, false, true),
    (TyKind::Slice, true, false, true),
    (TyKind::Tuple, true, false, true),
    (TyKind::Struct, true, false, true),
    // 枚举含 tag：整体不是 Copy（复制会丢变体信息）
    (TyKind::Enum, false, false, true),
    // 能力永远不是 Copy：复制能力等于伪造权限
    (TyKind::Cap, false, false, true),
    // 原子有内部可变性：不是 Copy
    (TyKind::Atomic, false, false, true),
    (TyKind::String, false, true, true),
    (TyKind::Vec, false, true, true),
    (TyKind::Fn, true, false, true),
    (TyKind::TraitObject, true, false, true),
    (TyKind::Closure, true, false, true),
    (TyKind::DynFnObject, true, false, true),
    (TyKind::Volatile, true, false, true),
    (TyKind::Mmio, true, false, true),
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
        TyKind::Fn => t.fn_ty(vec![i64_ty], i64_ty),
        TyKind::TraitObject => t.trait_object(0, "Shape"),
        TyKind::Closure => {
            let env = t.tuple(vec![i64_ty, i64_ty]);
            t.closure(vec![i64_ty], i64_ty, env)
        }
        TyKind::DynFnObject => t.dyn_fn_object(vec![i64_ty], i64_ty),
        TyKind::Volatile => t.volatile_ty(i64_ty),
        TyKind::Mmio => t.mmio_ty(i64_ty),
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
        let (want_kind, want_copy, want_drop, has_layout) = EXPECTED[idx];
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
