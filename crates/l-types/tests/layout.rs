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
    let _ = t.slice(i8_id);
    let _ = t.atomic(64);
    let _ = t.string_ty();
    let i64_id2 = t.i64();
    let _ = t.vec_ty(i64_id2);
    let _ = t.box_ty(i64_id2);
    // GL-11c R36：HashMap<i64,i64> 布局 = {ptr, len, cap} = 3 个机器字
    let hm = t.hashmap_ty(i64_id2, i64_id2);
    assert_eq!(size(&t, hm), 24, "HashMap 布局应为 3 个机器字");
    assert_eq!(align(&t, hm), 8, "HashMap 对齐应为指针宽");
    // GAP-07 R27：用户地址句柄（UserPtr 一个指针宽；UserSlice {ptr,len}）
    let _ = t.user_ptr_ty(i64_id2);
    let _ = t.user_slice_ty(i64_id2);
    let fn_ty = t.fn_ty(vec![i64_id2], i64_id2);
    let _ = fn_ty;
    let _ = t.volatile_ty(i64_id2);
    let _ = t.mmio_ty(i64_id2);
    let _ = t.shared_ty(i64_id2);
    let sl = t.spinlock_ty(i64_id2);
    let oc = t.once_ty(i64_id2);
    assert_eq!(size(&t, sl), 16, "SpinLock<u64> 隐藏布局 16B");
    assert_eq!(align(&t, sl), 8, "SpinLock<u64> 对齐 8");
    assert_eq!(size(&t, oc), 16, "Once<u64> 隐藏布局 16B");
    assert_eq!(align(&t, oc), 8, "Once<u64> 对齐 8");
    let sg = t.spinguard_ty(i64_id2);
    assert_eq!(size(&t, sg), 8, "SpinGuard<u64> = 锁地址 ptr 8B");
    assert_eq!(align(&t, sg), 8, "SpinGuard<u64> 对齐 8");
    let _ = t.tuple(vec![i8_id]);
    let _ = t.define_struct("S", vec![("f".to_string(), i8_id)]);
    let _ = t.define_enum(
        "E",
        vec![("A".to_string(), vec![]), ("B".to_string(), vec![i8_id])],
    );
    // D67：trait object（{data, vtable} 胖指针）
    let _ = t.trait_object(0, "Shape");
    // D67 S3：捕获闭包值（{code, env}）
    let env_ty = t.tuple(vec![i8_id, i8_id]);
    let _ = t.closure(vec![i8_id], i8_id, env_ty);
    // D67 S3c：`dyn Fn(A) -> R` 可调用 trait object
    let _ = t.dyn_fn_object(vec![i8_id], i8_id);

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
            TyData::Str => "Str",
            TyData::Format => "Format",
            TyData::Ptr { .. } => "Ptr",
            TyData::Ref { .. } => "Ref",
            TyData::Array { .. } => "Array",
            TyData::Slice(_) => "Slice",
            TyData::Atomic { .. } => "Atomic",
            TyData::String => "String",
            TyData::Vec(_) => "Vec",
            TyData::Box(_) => "Box",
            TyData::HashMap { .. } => "HashMap",
            TyData::UserPtr(_) => "UserPtr",
            TyData::UserSlice(_) => "UserSlice",
            TyData::Fn { .. } => "Fn",
            TyData::Volatile(_) => "Volatile",
            TyData::Mmio(_) => "Mmio",
            TyData::Shared(_) => "Shared",
            TyData::SpinLock(_) => "SpinLock",
            TyData::Once(_) => "Once",
            TyData::SpinGuard(_) => "SpinGuard",
            TyData::Tuple(_) => "Tuple",
            TyData::Struct(_) => "Struct",
            TyData::Enum(_) => "Enum",
            TyData::Cap(_) => "Cap",
            TyData::TraitObject { .. } => "TraitObject",
            TyData::Closure { .. } => "Closure",
            TyData::DynFnObject { .. } => "DynFnObject",
        })
        .collect();

    let expect: std::collections::BTreeSet<&str> = [
        "Int",
        "Float",
        "Bool",
        "Char",
        "Never",
        "Unit",
        "Ptr",
        "Ref",
        "Array",
        "Slice",
        "Atomic",
        "String",
        "Vec",
        "Box",
        "HashMap",
        "UserPtr",
        "UserSlice",
        "Fn",
        "Volatile",
        "Mmio",
        "Shared",
        "SpinLock",
        "Once",
        "SpinGuard",
        "Tuple",
        "Struct",
        "Enum",
        "TraitObject",
        "Closure",
        "DynFnObject",
    ]
    .into_iter()
    .collect();

    assert_eq!(seen, expect, "TyData 有变体没被测试覆盖");
}

// ---------------------------------------------------------------- struct

#[test]
fn struct_layout_matches_c_rules() {
    let mut t = table64();
    let u8_id = t.u8();
    let u32_id = t.u32();
    let u64_id = t.u64();

    // struct S { a: u8, b: u64, c: u8 }  → 24 字节，对齐 8
    let s = t.define_struct(
        "S",
        vec![
            ("a".to_string(), u8_id),
            ("b".to_string(), u64_id),
            ("c".to_string(), u8_id),
        ],
    );

    assert_eq!(size(&t, s), 24);
    assert_eq!(align(&t, s), 8);

    assert_eq!(t.field_by_name(s, "a").map(|(_, o, _)| o), Some(0));
    assert_eq!(t.field_by_name(s, "b").map(|(_, o, _)| o), Some(8));
    assert_eq!(t.field_by_name(s, "c").map(|(_, o, _)| o), Some(16));
    assert_eq!(t.field_by_name(s, "nope"), None);

    let _ = u32_id;
}

#[test]
fn empty_struct_is_zero_sized() {
    let mut t = table64();
    let s = t.define_struct("Empty", vec![]);
    assert_eq!(size(&t, s), 0);
    assert_eq!(align(&t, s), 1);
}

#[test]
fn nested_struct_layout() {
    let mut t = table64();
    let u8_id = t.u8();
    let u64_id = t.u64();

    // Inner { a: u8, b: u64 } = 16
    let inner = t.define_struct(
        "Inner",
        vec![("a".to_string(), u8_id), ("b".to_string(), u64_id)],
    );
    // Outer { x: u8, i: Inner, y: u8 } = 8 + 16 + 8 = ... 实际 32
    let outer = t.define_struct(
        "Outer",
        vec![
            ("x".to_string(), u8_id),
            ("i".to_string(), inner),
            ("y".to_string(), u8_id),
        ],
    );

    assert_eq!(size(&t, inner), 16);
    assert_eq!(size(&t, outer), 32);
    assert_eq!(t.field_by_name(outer, "i").map(|(_, o, _)| o), Some(8));
    assert_eq!(t.field_by_name(outer, "y").map(|(_, o, _)| o), Some(24));
}

#[test]
fn struct_field_type_is_queryable() {
    let mut t = table64();
    let u32_id = t.u32();
    let s = t.define_struct("S", vec![("n".to_string(), u32_id)]);
    let (index, offset, ty) = t.field_by_name(s, "n").unwrap();
    assert_eq!(index, 0);
    assert_eq!(offset, 0);
    assert_eq!(ty, u32_id);
}

#[test]
fn struct_copy_requires_all_fields_copy() {
    let mut t = table64();
    let u8_id = t.u8();
    let s = t.define_struct("S", vec![("a".to_string(), u8_id)]);
    assert!(t.data(s).is_copy(&t));
}

/// 与 clang 交叉验证：同样的结构体在 C 里的 sizeof/offsetof 必须一致。
///
/// 没有 clang 就跳过（不假装验证过）。
#[test]
fn layout_cross_checks_with_clang() {
    let mut t = table64();
    let u8_id = t.u8();
    let u32_id = t.u32();
    let u64_id = t.u64();

    let s = t.define_struct(
        "S",
        vec![
            ("a".to_string(), u8_id),
            ("b".to_string(), u64_id),
            ("c".to_string(), u32_id),
            ("d".to_string(), u8_id),
        ],
    );

    let ours_size = size(&t, s);
    let ours_align = align(&t, s);
    let ours_offsets: Vec<u64> = ["a", "b", "c", "d"]
        .iter()
        .map(|n| t.field_by_name(s, n).unwrap().1)
        .collect();

    let dir = std::env::temp_dir().join("l-types-clang-check");
    let _ = std::fs::create_dir_all(&dir);
    let src = dir.join("layout.c");
    let exe = dir.join("layout.exe");

    let c_src = r#"
#include <stdio.h>
#include <stddef.h>
struct S { unsigned char a; unsigned long long b; unsigned int c; unsigned char d; };
int main(void) {
    printf("%zu %zu %zu %zu %zu %zu\n", sizeof(struct S), _Alignof(struct S),
           offsetof(struct S, a), offsetof(struct S, b),
           offsetof(struct S, c), offsetof(struct S, d));
    return 0;
}
"#;
    if std::fs::write(&src, c_src).is_err() {
        eprintln!("跳过：写不了临时文件");
        return;
    }

    let compiled = std::process::Command::new("clang")
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output();

    let Ok(compiled) = compiled else {
        eprintln!("跳过：没有 clang");
        return;
    };
    if !compiled.status.success() {
        eprintln!(
            "跳过：clang 编译失败：{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        return;
    }

    let Ok(out) = std::process::Command::new(&exe).output() else {
        eprintln!("跳过：跑不了产物");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let nums: Vec<u64> = text
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect();

    assert_eq!(nums.len(), 6, "clang 输出格式变了：{text}");
    assert_eq!(nums[0], ours_size, "sizeof 不一致");
    assert_eq!(nums[1], ours_align, "_Alignof 不一致");
    assert_eq!(&nums[2..6], &ours_offsets[..], "字段偏移不一致");
}

/// OQ-U-05（GL-11a 2027-01-01）：C 位域布局交叉验证——同样的字段/宽度/打包在 clang 下的
/// `sizeof`/`_Alignof` 必须与 `l-types` 位域布局一致（同基类型连续 LSB 打包、剩余位不足开新单元、
/// 普通字段分隔、`packed`）；另断言关键位落位（unit_offset/bit_offset/width）。
/// 没有 clang 就跳过（不假装验证过）；跨基类型合并等 C ABI 差异不在本测试范围（Man v1 不做跨基类型合并）。
#[test]
fn bitfield_layout_cross_checks_with_clang() {
    let mut t = table64();
    let u8_id = t.u8();
    let u16_id = t.intern(TyData::Int {
        bits: 16,
        signed: false,
    });
    let u32_id = t.u32();
    let u64_id = t.u64();

    let def = |t: &mut TypeTable, name: &str, fields: Vec<(&str, TyId, Option<u32>)>| -> TyId {
        let id = t.define_struct(name, vec![]);
        t.fill_struct_bits(
            id,
            fields
                .into_iter()
                .map(|(n, ty, w)| (n.to_string(), ty, w))
                .collect(),
        );
        id
    };
    let b1 = def(
        &mut t,
        "B1",
        vec![
            ("a", u8_id, Some(3)),
            ("b", u8_id, Some(5)),
            ("c", u32_id, Some(4)),
            ("d", u32_id, Some(12)),
        ],
    );
    let b2 = def(
        &mut t,
        "B2",
        vec![("a", u8_id, Some(5)), ("b", u8_id, Some(5))],
    );
    let b3 = def(
        &mut t,
        "B3",
        vec![
            ("a", u16_id, Some(9)),
            ("b", u16_id, Some(9)),
            ("c", u8_id, Some(3)),
        ],
    );
    let b4 = def(
        &mut t,
        "B4",
        vec![
            ("f", u8_id, Some(3)),
            ("x", u32_id, None),
            ("g", u8_id, Some(5)),
        ],
    );
    let b5 = def(
        &mut t,
        "B5",
        vec![("a", u64_id, Some(33)), ("b", u64_id, Some(31))],
    );
    let b6 = def(
        &mut t,
        "B6",
        vec![("a", u32_id, Some(20)), ("b", u32_id, Some(20))],
    );
    let bp = t.define_struct_packed("BP", vec![]);
    t.fill_struct_bits(
        bp,
        vec![
            ("a".to_string(), u8_id, Some(3)),
            ("x".to_string(), u64_id, None),
            ("b".to_string(), u8_id, Some(5)),
        ],
    );

    // 手动断言位落位（LSB-first；跨越不足开新单元；普通字段分隔；packed 无填充）。
    let pos = |t: &TypeTable, ty: TyId, i: usize| {
        let p = t.bit_field(ty, i).unwrap();
        (p.unit_offset, p.bit_offset, p.width)
    };
    assert_eq!(pos(&t, b1, 0), (0, 0, 3));
    assert_eq!(pos(&t, b1, 1), (0, 3, 5));
    assert_eq!(pos(&t, b1, 2), (4, 0, 4));
    assert_eq!(pos(&t, b1, 3), (4, 4, 12));
    assert_eq!(pos(&t, b2, 1), (1, 0, 5));
    assert_eq!(pos(&t, b3, 1), (2, 0, 9));
    assert_eq!(pos(&t, b3, 2), (4, 0, 3));
    assert_eq!(pos(&t, bp, 2), (9, 0, 5));

    let ours: Vec<(u64, u64)> = [b1, b2, b3, b4, b5, b6, bp]
        .iter()
        .map(|id| (size(&t, *id), align(&t, *id)))
        .collect();
    assert_eq!(
        ours,
        vec![(8, 4), (2, 1), (6, 2), (12, 4), (8, 8), (8, 4), (10, 1)],
        "Man 位域布局手算基线"
    );

    let dir = std::env::temp_dir().join("l-types-clang-bitfield-check");
    let _ = std::fs::create_dir_all(&dir);
    let src = dir.join("bitfield_layout.c");
    let exe = dir.join("bitfield_layout.exe");
    let c_src = r#"
#include <stdio.h>
struct B1 { unsigned char a:3; unsigned char b:5; unsigned int c:4; unsigned int d:12; };
struct B2 { unsigned char a:5; unsigned char b:5; };
struct B3 { unsigned short a:9; unsigned short b:9; unsigned char c:3; };
struct B4 { unsigned char f:3; unsigned int x; unsigned char g:5; };
struct B5 { unsigned long long a:33; unsigned long long b:31; };
struct B6 { unsigned int a:20; unsigned int b:20; };
struct __attribute__((packed)) BP { unsigned char a:3; unsigned long long x; unsigned char b:5; };
int main(void) {
    printf("%zu %zu %zu %zu %zu %zu %zu %zu %zu %zu %zu %zu %zu %zu
",
        sizeof(struct B1), _Alignof(struct B1),
        sizeof(struct B2), _Alignof(struct B2),
        sizeof(struct B3), _Alignof(struct B3),
        sizeof(struct B4), _Alignof(struct B4),
        sizeof(struct B5), _Alignof(struct B5),
        sizeof(struct B6), _Alignof(struct B6),
        sizeof(struct BP), _Alignof(struct BP));
    return 0;
}
"#;
    if std::fs::write(&src, c_src).is_err() {
        eprintln!("跳过：写不了临时文件");
        return;
    }
    let compiled = std::process::Command::new("clang")
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output();
    let Ok(compiled) = compiled else {
        eprintln!("跳过：没有 clang");
        return;
    };
    if !compiled.status.success() {
        eprintln!(
            "跳过：clang 编译失败：{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        return;
    }
    let Ok(out) = std::process::Command::new(&exe).output() else {
        eprintln!("跳过：跑不了产物");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let nums: Vec<u64> = text
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect();
    assert_eq!(nums.len(), 14, "clang 输出格式变了：{text}");
    let clang_pairs: Vec<(u64, u64)> = nums.chunks(2).map(|c| (c[0], c[1])).collect();
    assert_eq!(
        clang_pairs, ours,
        "C 位域 sizeof/_Alignof 与 Man 位域布局不一致：clang={clang_pairs:?} man={ours:?}"
    );
}

// ---------------------------------------------------------------- enum

#[test]
fn enum_layout_is_tag_plus_largest_variant() {
    let mut t = table64();
    let u8_id = t.u8();
    let u64_id = t.u64();

    // A 无字段；B(u8)；C(u64)
    let e = t.define_enum(
        "E",
        vec![
            ("A".to_string(), vec![]),
            ("B".to_string(), vec![u8_id]),
            ("C".to_string(), vec![u64_id]),
        ],
    );

    let layout = t.layout_of(e);
    // tag 4 字节；payload 对齐 8 → 偏移 8；最大 payload 8 → 16；总对齐 8
    assert_eq!(layout.align, 8);
    assert_eq!(layout.size, 16);

    let def = t.enum_def(l_types::EnumId(0)).unwrap();
    assert_eq!(def.tag_offset, 0);
    assert_eq!(def.payload_offset, 8);
    assert_eq!(def.variants.len(), 3);
}

#[test]
fn enum_with_only_unit_variants_is_tag_sized() {
    let mut t = table64();
    let e = t.define_enum(
        "E",
        vec![("A".to_string(), vec![]), ("B".to_string(), vec![])],
    );
    assert_eq!(size(&t, e), 4);
    assert_eq!(align(&t, e), 4);
}

#[test]
fn variant_index_lookup() {
    let mut t = table64();
    let u8_id = t.u8();
    let e = t.define_enum(
        "E",
        vec![("A".to_string(), vec![]), ("B".to_string(), vec![u8_id])],
    );
    assert_eq!(t.variant_index(e, "A"), Some(0));
    assert_eq!(t.variant_index(e, "B"), Some(1));
    assert_eq!(t.variant_index(e, "C"), None);
}

// ---------------------------------------------------------------- Cap

#[test]
fn cap_is_pointer_sized_and_never_copy() {
    let mut t = table64();
    let u32_id = t.u32();
    let cap = t.cap(u32_id);

    assert_eq!(size(&t, cap), 8, "能力句柄与指针同宽");
    assert_eq!(align(&t, cap), 8);
    assert!(!t.data(cap).is_copy(&t), "复制能力等于伪造权限");
}

/// R22（GAP-07 32 位固定表示一致性）：`Cap<T>` 运行时值是 **i64 句柄**（低 16 位 slot、高位 epoch；见 codegen
/// `TyData::Cap => "i64"` 与 `@__man_cap_*`/drop glue `load i64`），布局固定 8B/8 对齐 **不随目标位宽缩**；
/// 旧代码按指针宽（32 位 4B）→ 含 Cap 字段的结构体/数组偏移与 codegen i64 访问不符。
#[test]
fn cap_handle_is_fixed_i64_on_all_targets() {
    let mut t = TypeTable::new(Target::RISCV32);
    let u32_id = t.u32();
    let cap = t.cap(u32_id);
    assert_eq!(size(&t, cap), 8, "32 位 Cap 句柄仍为 i64（8B）");
    assert_eq!(align(&t, cap), 8);
    let mut t64 = table64();
    let cap64 = t64.cap(u32_id);
    assert_eq!(size(&t64, cap64), 8);
}

#[test]
fn two_phase_fill_recomputes_forward_by_value_layouts() {
    let mut t = table64();
    let i64t = t.i64();

    // 前向引用：A 先占位，B 后填；A 的布局必须被重算，不能停在占位 0。
    let a = t.define_struct("A", vec![]);
    let b = t.define_struct("B", vec![]);
    t.fill_struct(a, vec![("b".to_string(), b)]);
    t.fill_struct(b, vec![("x".to_string(), i64t)]);
    for _ in 0..4 {
        t.refresh_nominal(a);
        t.refresh_nominal(b);
    }
    assert_eq!(size(&t, a), 8, "A 含 B(i64) 应为 8 字节");
    assert_eq!(align(&t, a), 8);

    // 自引用指针：字段是指针宽度，不递归；布局必须能算出来。
    let node = t.define_struct("Node", vec![]);
    let ptr = t.intern(TyData::Ptr {
        mutable: true,
        inner: node,
    });
    t.fill_struct(node, vec![("next".to_string(), ptr)]);
    t.refresh_nominal(node);
    assert_eq!(size(&t, node), 8, "Node 的 next 指针应占 8 字节");
}

#[test]
fn aligned_struct_overrides_layout_alignment() {
    let mut t = table64();
    let i64t = t.i64();
    let s = t.define_struct_aligned("S", vec![("a".to_string(), i64t)], Some(16));
    assert_eq!(align(&t, s), 16);
    assert_eq!(size(&t, s), 16, "尾部必须补到 16 的倍数");

    // 两遍声明后 fill 不能把覆盖对齐丢掉。
    let f = t.define_struct_aligned("F", vec![], Some(32));
    t.fill_struct(f, vec![("x".to_string(), i64t)]);
    for _ in 0..3 {
        t.refresh_nominal(f);
    }
    assert_eq!(align(&t, f), 32);
    assert_eq!(size(&t, f), 32);

    // 低于自然对齐的覆盖不能降低对齐。
    let low = t.define_struct_aligned("L", vec![("a".to_string(), i64t)], Some(2));
    assert_eq!(align(&t, low), 8);
    assert_eq!(size(&t, low), 8);
}

#[test]
fn aligned_enum_overrides_layout_alignment() {
    let mut t = table64();
    let e = t.define_enum_aligned("E", vec![("A".to_string(), vec![])], Some(16));
    assert_eq!(align(&t, e), 16);
    assert_eq!(size(&t, e), 16);

    // 两遍声明后 fill 不能把覆盖对齐丢掉。
    let f = t.define_enum_aligned("F", vec![], Some(32));
    t.fill_enum(f, vec![("A".to_string(), vec![])]);
    for _ in 0..3 {
        t.refresh_nominal(f);
    }
    assert_eq!(align(&t, f), 32);
    assert_eq!(size(&t, f), 32);

    // 低于自然对齐的覆盖不能降低对齐。
    let low = t.define_enum_aligned("L", vec![("A".to_string(), vec![])], Some(1));
    assert_eq!(align(&t, low), 4);
}

#[test]
fn slice_layout_is_fat_pointer() {
    // L8：`[T]` 是胖指针 {ptr, len}，与元素类型无关。
    let mut t = table64();
    let i8_id = t.i8();
    let s = t.slice(i8_id);
    let l = t.layout_of(s);
    assert_eq!(l.size, 16, "64 位下切片 = 2 个指针");
    assert_eq!(l.align, 8);
}

#[test]
fn ref_slice_layout_is_fat_pointer() {
    // L8：`&[T]` 是胖指针（ptr+len），**不是**普通引用（8 字节）。
    let mut t = table64();
    let i64_id = t.i64();
    let slice = t.slice(i64_id);
    let r = t.reference(false, slice);
    let l = t.layout_of(r);
    assert_eq!((l.size, l.align), (16, 8), "&[i64] 应是胖指针 16/8");
}

#[test]
fn atomic_layout_matches_integer_width() {
    // L8b：原子整数布局与同宽整数一致（32/64）
    let mut t = table64();
    let a64 = t.atomic(64);
    let l = t.layout_of(a64);
    assert_eq!((l.size, l.align), (8, 8));
    let a32 = t.atomic(32);
    let l = t.layout_of(a32);
    assert_eq!((l.size, l.align), (4, 4));
}

/// D57：`#[repr(packed)]` —— 字段无填充、整体对齐 1。
#[test]
fn packed_struct_has_no_padding() {
    let mut t = table64();
    let u8_id = t.u8();
    let u64_id = t.u64();
    let packed = t.define_struct_packed(
        "Packed",
        vec![("a".to_string(), u8_id), ("b".to_string(), u64_id)],
    );
    assert_eq!(t.layout_of(packed).size, 9, "packed 结构体大小应为 1+8=9");
    assert_eq!(t.layout_of(packed).align, 1, "packed 结构体对齐应为 1");
    assert_eq!(t.field_offset(packed, 0), Some(0));
    assert_eq!(t.field_offset(packed, 1), Some(1), "packed 字段 b 紧挨着 a");
}

/// D67：`dyn Trait`（trait object）= { data ptr, vtable ptr }，2 个机器字，可复制。
#[test]
fn trait_object_is_two_words_and_copy() {
    let mut t = table64();
    let id = t.trait_object(0, "Shape");
    let l = t.layout_of(id);
    assert_eq!(
        (l.size, l.align),
        (16, 8),
        "trait object 应是 16 字节/8 对齐"
    );
    assert!(t.data(id).is_copy(&t), "trait object（胖指针）应可复制");
    assert_eq!(t.trait_name(0), Some("Shape"));
}

/// D67 S3：闭包值 = { code: ptr, env: tuple }；env 内联在 code 之后，可复制随 env。
#[test]
fn closure_value_is_code_ptr_plus_env() {
    let mut t = table64();
    let i8_ty = t.i8();
    let env_ty = t.tuple(vec![i8_ty, i8_ty]);
    let id = t.closure(vec![i8_ty], i8_ty, env_ty);
    let l = t.layout_of(id);
    // {ptr(8), tuple(1+1)} → env 偏移 8，总大小补齐到 align 8
    assert_eq!((l.size, l.align), (16, 8), "closure 布局不对");
    assert_eq!(t.field_offset(id, 0), Some(0), "code 字段在 0");
    assert_eq!(t.field_offset(id, 1), Some(8), "env 字段在 8");
    assert!(t.data(id).is_copy(&t), "捕获项都可复制 → 闭包可复制");
}

/// D67 S3c：`dyn Fn(A) -> R` 可调用 trait object = { data, vtable }（16 字节/8 对齐，可复制）。
#[test]
fn dyn_fn_object_is_fat_pointer() {
    let mut t = table64();
    let i64_ty = t.i64();
    let id = t.dyn_fn_object(vec![i64_ty], i64_ty);
    let l = t.layout_of(id);
    assert_eq!((l.size, l.align), (16, 8), "dyn Fn 应是胖指针");
    assert!(t.data(id).is_copy(&t), "dyn Fn 胖指针可复制");
    // `&dyn Fn` 也是胖指针（16 字节）
    let r = t.reference(false, id);
    let lr = t.layout_of(r);
    assert_eq!((lr.size, lr.align), (16, 8), "&dyn Fn 应是胖指针");
}

/// GL-04a：`needs_drop` 只对拥有堆资源的类型（及含它们的聚合）为真。
#[test]
fn needs_drop_only_for_heap_owners() {
    let mut t = table64();
    let i64_ty = t.i64();
    let u8_ty = t.u8();
    let unit_ty = t.unit();
    let string_ty = t.string_ty();
    let vec_i64 = t.vec_ty(i64_ty);
    let vec_string = t.vec_ty(string_ty);
    let ref_string = t.reference(false, string_ty);
    let cap = t.cap(i64_ty);
    let tuple_heap = t.tuple(vec![i64_ty, string_ty]);
    let tuple_plain = t.tuple(vec![i64_ty, u8_ty]);
    let arr_heap = t.array(string_ty, 4);
    let arr_plain = t.array(i64_ty, 4);

    assert!(t.data(string_ty).needs_drop(&t), "String 需要析构");
    assert!(
        t.data(vec_i64).needs_drop(&t),
        "Vec<i64> 需要析构（释放堆缓冲）"
    );
    assert!(
        t.data(vec_string).needs_drop(&t),
        "Vec<String> 需要递归析构"
    );
    assert!(!t.data(i64_ty).needs_drop(&t), "标量不需要析构");
    assert!(!t.data(u8_ty).needs_drop(&t), "u8 不需要析构");
    assert!(!t.data(unit_ty).needs_drop(&t), "unit 不需要析构");
    assert!(
        !t.data(ref_string).needs_drop(&t),
        "引用不拥有值，不需要析构"
    );
    assert!(
        t.data(cap).needs_drop(&t),
        "Cap 不拥有堆资源，但 needs_drop=true 仅用于 move 追踪（析构 glue 空操作、不分配；第 157 轮）"
    );
    assert!(
        t.data(tuple_heap).needs_drop(&t),
        "含 String 的 tuple 需要析构"
    );
    assert!(!t.data(tuple_plain).needs_drop(&t), "标量 tuple 不需要析构");
    assert!(t.data(arr_heap).needs_drop(&t), "含 String 的数组需要析构");
    assert!(!t.data(arr_plain).needs_drop(&t), "标量数组不需要析构");
}
