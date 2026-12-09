//! 布局与类型表测试。
//!
//! 布局是 L0-3 §3.3 的"唯一实现"，错了会静默错值（Man 的两个 bug 就来自布局），
//! 所以这里用**手算的 C 规则**逐条钉死。

use l_types::{Layout, Target, TyData, TyId, TypeTable};

fn table64() -> TypeTable {
    TypeTable::new(Target::X86_64)
}

fn size(t: &TypeTable, id: TyId) -> u64 {
    t.layout_of(id).size
}

fn align(t: &TypeTable, id: TyId) -> u64 {
    t.layout_of(id).align
}

// ---------------------------------------------------------------- 标量

#[test]
fn scalar_sizes_match_c() {
    let mut t = table64();
    for (id, want) in [
        (t.i8(), 1u64),
        (t.i16(), 2),
        (t.i32(), 4),
        (t.i64(), 8),
        (t.u8(), 1),
        (t.u32(), 4),
        (t.u64(), 8),
        (t.f32(), 4),
        (t.f64(), 8),
        (t.bool(), 1),
        (t.char(), 4),
        (t.unit(), 0),
    ] {
        assert_eq!(size(&t, id), want, "类型 {:?}", t.data(id));
        assert_eq!(align(&t, id), want.max(1), "对齐 {:?}", t.data(id));
    }
}

#[test]
fn pointer_width_follows_target() {
    // 跨目标会变的东西必须跟着 Target 走，不能写死 8
    let mut t64 = TypeTable::new(Target::X86_64);
    let p64 = {
        let inner = t64.i64();
        t64.ptr(true, inner)
    };
    assert_eq!(size(&t64, p64), 8);

    let mut t32 = TypeTable::new(Target::RISCV32);
    let p32 = {
        let inner = t32.i64();
        t32.ptr(true, inner)
    };
    assert_eq!(size(&t32, p32), 4);
    assert_eq!(align(&t32, p32), 4);
}

#[test]
fn usize_is_pointer_width() {
    let mut t32 = TypeTable::new(Target::RISCV32);
    let usize_id = t32.usize();
    assert_eq!(size(&t32, usize_id), 4);

    let mut t64 = table64();
    let usize_id = t64.usize();
    assert_eq!(size(&t64, usize_id), 8);
}

// ---------------------------------------------------------------- 数组

#[test]
fn array_layout() {
    let mut t = table64();
    let i32_id = t.i32();
    let arr = t.array(i32_id, 4);
    assert_eq!(size(&t, arr), 16);
    assert_eq!(align(&t, arr), 4);

    let i64_id = t.i64();
    let arr = t.array(i64_id, 3);
    assert_eq!(size(&t, arr), 24);
    assert_eq!(align(&t, arr), 8);

    // 零长数组
    let zero = t.array(i64_id, 0);
    assert_eq!(size(&t, zero), 0);
}

#[test]
fn array_element_offsets() {
    let mut t = table64();
    let i32_id = t.i32();
    let arr = t.array(i32_id, 4);
    assert_eq!(t.field_offset(arr, 0), Some(0));
    assert_eq!(t.field_offset(arr, 3), Some(12));
    assert_eq!(t.field_offset(arr, 4), None, "越界应返回 None");
}

// ---------------------------------------------------------------- 元组

#[test]
fn tuple_padding_matches_c_struct() {
    let mut t = table64();

    // (i8, i64)：i8 占 0，i64 对齐到 8，总大小 16
    let i8_id = t.i8();
    let i64_id = t.i64();
    let tup = t.tuple(vec![i8_id, i64_id]);
    assert_eq!(size(&t, tup), 16);
    assert_eq!(align(&t, tup), 8);
    assert_eq!(t.field_offset(tup, 0), Some(0));
    assert_eq!(t.field_offset(tup, 1), Some(8));
}

#[test]
fn tuple_of_bytes_has_no_padding() {
    let mut t = table64();
    let u8_id = t.u8();
    let tup = t.tuple(vec![u8_id, u8_id, u8_id]);
    assert_eq!(size(&t, tup), 3);
    assert_eq!(align(&t, tup), 1);
    assert_eq!(t.field_offset(tup, 2), Some(2));
}

#[test]
fn empty_tuple_is_zero_sized() {
    let mut t = table64();
    let empty = t.tuple(vec![]);
    assert_eq!(t.layout_of(empty), Layout::ZERO);
}

#[test]
fn nested_tuple_accumulates_padding() {
    let mut t = table64();
    let u8_id = t.u8();
    let i64_id = t.i64();
    // 内层 (u8, i64) = 16 对齐 8；外层 (u8, 内层) → u8@0, 内层@8 → 24
    let inner = t.tuple(vec![u8_id, i64_id]);
    let outer = t.tuple(vec![u8_id, inner]);
    assert_eq!(size(&t, outer), 24);
    assert_eq!(t.field_offset(outer, 1), Some(8));
}

// ---------------------------------------------------------------- interning

#[test]
fn identical_types_are_interned() {
    let mut t = table64();
    let a = t.i64();
    let b = t.i64();
    assert_eq!(a, b, "同样的类型必须得到同一个 TyId");
    assert_eq!(t.len(), 1);
}

#[test]
fn pointer_mutability_is_part_of_identity() {
    let mut t = table64();
    let i64_id = t.i64();
    let p_mut = t.ptr(true, i64_id);
    let p_const = t.ptr(false, i64_id);
    assert_ne!(p_mut, p_const, "*mut T 与 *const T 是不同类型");
}

#[test]
fn reference_and_pointer_are_distinct() {
    let mut t = table64();
    let i64_id = t.i64();
    let p = t.ptr(true, i64_id);
    let r = t.reference(true, i64_id);
    assert_ne!(p, r);
}

// ---------------------------------------------------------------- 符号性

#[test]
fn signedness_comes_from_the_type() {
    let mut t = table64();
    let (i, u, b, f) = (t.i64(), t.u64(), t.bool(), t.f64());
    assert_eq!(t.signedness(i), Some(true));
    assert_eq!(t.signedness(u), Some(false));
    assert_eq!(t.signedness(b), None, "bool 不是整数");
    assert_eq!(t.signedness(f), None);
}

#[test]
fn copy_and_inhabited() {
    let mut t = table64();
    let i64_id = t.i64();
    assert!(t.data(i64_id).is_copy(&t));

    let arr = t.array(i64_id, 4);
    assert!(t.data(arr).is_copy(&t), "全 Copy 元素的数组是 Copy");

    let never = t.never();
    let unit = t.unit();
    assert!(!t.data(never).is_inhabited());
    assert!(t.data(unit).is_inhabited());
}

// ---------------------------------------------------------------- 全变体覆盖

/// `TyData` 的每个变体都必须被上面的测试碰到。
///
/// 这是 L0 测试策略 §4.1 的"`Ty::ALL` 驱动"的最小版：
/// 加变体时如果忘了写测试，这条会失败。
#[test]
fn every_tydata_variant_is_constructed_somewhere() {
    let mut t = table64();
    let i8_id = t.i8();
    let _ = t.i16();
    let _ = t.i32();
    let _ = t.i64();
    let _ = t.u8();
    let _ = t.u32();
    let _ = t.u64();
    let _ = t.isize();
    let _ = t.usize();
    let _ = t.f32();
    let _ = t.f64();
    let _ = t.bool();
    let _ = t.char();
    let _ = t.unit();
    let _ = t.never();
    let _ = t.ptr(true, i8_id);
    let _ = t.reference(false, i8_id);
    let _ = t.array(i8_id, 1);
    let _ = t.tuple(vec![i8_id]);

    // 已经建出来的每个 TyId 都能算布局（不 panic）
    for i in 0..t.len() {
        let _ = t.layout_of(TyId(i as u32));
    }

    // 变体清单：加新变体时这里要跟着加（编译期不会提醒，靠 code review）
    let seen: std::collections::BTreeSet<&str> = (0..t.len())
        .map(|i| match t.data(TyId(i as u32)) {
            TyData::Int { .. } => "Int",
            TyData::Float { .. } => "Float",
            TyData::Bool => "Bool",
            TyData::Char => "Char",
            TyData::Never => "Never",
            TyData::Unit => "Unit",
            TyData::Ptr { .. } => "Ptr",
            TyData::Ref { .. } => "Ref",
            TyData::Array { .. } => "Array",
            TyData::Tuple(_) => "Tuple",
        })
        .collect();

    let expect: std::collections::BTreeSet<&str> = [
        "Int", "Float", "Bool", "Char", "Never", "Unit", "Ptr", "Ref", "Array", "Tuple",
    ]
    .into_iter()
    .collect();

    assert_eq!(seen, expect, "TyData 有变体没被测试覆盖");
}
