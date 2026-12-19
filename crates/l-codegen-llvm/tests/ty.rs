//! 类型映射测试 + 与 `layout_of` 的交叉验证。
//!
//! 设计 §2 说"类型到 LLVM 的映射只写一次"——这里验证它和布局表**说的是一回事**。

use l_codegen_llvm::{llvm_ty, llvm_typedefs};
use l_types::{Target, TyId, TypeTable};

fn table() -> TypeTable {
    TypeTable::new(Target::X86_64)
}

// ---------------------------------------------------------------- 标量

#[test]
fn integer_widths_match() {
    let mut t = table();
    let ids = [t.i8(), t.i16(), t.i32(), t.i64(), t.u8(), t.u32(), t.u64()];
    let wants = ["i8", "i16", "i32", "i64", "i8", "i32", "i64"];
    for (id, want) in ids.iter().zip(wants.iter()) {
        assert_eq!(&llvm_ty(&t, *id), want, "int 映射");
    }
}

#[test]
fn bool_is_i8_not_i1() {
    // `bool` 在 L 里占 1 字节；映射成 i1 会和布局表不一致
    let mut t = table();
    let b = t.bool();
    assert_eq!(llvm_ty(&t, b), "i8");
    assert_eq!(t.layout_of(b).size, 1, "布局说 1 字节");
}

#[test]
fn char_is_i32() {
    let mut t = table();
    let ch = t.char();
    assert_eq!(llvm_ty(&t, ch), "i32");
}

#[test]
fn floats_map_by_width() {
    let mut t = table();
    let f32_t = t.f32();
    let f64_t = t.f64();
    assert_eq!(llvm_ty(&t, f32_t), "float");
    assert_eq!(llvm_ty(&t, f64_t), "double");
}

#[test]
fn pointers_are_opaque() {
    let mut t = table();
    let i64_t = t.i64();
    let p = t.ptr(true, i64_t);
    let r = t.reference(false, i64_t);
    for ty in [p, r] {
        assert_eq!(llvm_ty(&t, ty), "ptr", "指针/引用是 opaque ptr");
    }
    // OQ-U-10（R34）：`Cap<Mmio<T>>` 运行时值是能力句柄 i64（slot+epoch），不是裸地址；
    // 布局仍是指针宽 8 字节（`l-types` 的 `layout_of(Cap)` 不变），访问/派生/撤销走状态表 helper。
    let c = t.cap(i64_t);
    assert_eq!(
        llvm_ty(&t, c),
        "i64",
        "Cap 运行时值是 i64 句柄（R34/OQ-U-10）"
    );
}

#[test]
fn unit_and_never_are_void() {
    let mut t = table();
    let unit = t.unit();
    let never = t.never();
    assert_eq!(llvm_ty(&t, unit), "void");
    assert_eq!(llvm_ty(&t, never), "void");
}

// ---------------------------------------------------------------- 复合

#[test]
fn arrays_keep_length_and_element() {
    let mut t = table();
    let u8_t = t.u8();
    let arr = t.array(u8_t, 16);
    assert_eq!(llvm_ty(&t, arr), "[16 x i8]");
}

#[test]
fn tuples_become_literal_structs() {
    let mut t = table();
    let a = t.u8();
    let b = t.i64();
    let tup = t.tuple(vec![a, b]);
    assert_eq!(llvm_ty(&t, tup), "{ i8, i64 }");
}

#[test]
fn structs_are_named() {
    let mut t = table();
    let i64_t = t.i64();
    let s = t.define_struct("Point", vec![("x".to_string(), i64_t)]);
    assert!(llvm_ty(&t, s).starts_with("%struct."), "具名类型");
}

#[test]
fn typedefs_are_emitted_for_structs() {
    let mut t = table();
    let u8_t = t.u8();
    let u64_t = t.u64();
    t.define_struct(
        "Mixed",
        vec![("a".to_string(), u8_t), ("b".to_string(), u64_t)],
    );
    let defs = llvm_typedefs(&t);
    assert_eq!(defs.len(), 1);
    assert!(
        defs[0].contains("i8") && defs[0].contains("i64"),
        "{defs:?}"
    );
}

// ---------------------------------------------------------------- 交叉验证

/// 标量：LLVM 类型的字节宽度必须等于 `layout_of` 的 size。
#[test]
fn llvm_width_agrees_with_layout() {
    let mut t = table();
    let ids = [
        t.i8(),
        t.i16(),
        t.i32(),
        t.i64(),
        t.u8(),
        t.u32(),
        t.f32(),
        t.f64(),
        t.bool(),
        t.char(),
    ];

    for id in ids {
        let text = llvm_ty(&t, id);
        let bits: u64 =
            text.trim_start_matches('i')
                .parse()
                .unwrap_or_else(|_| match text.as_str() {
                    "float" => 32,
                    "double" => 64,
                    other => panic!("没见过的标量类型文本: {other}"),
                });
        assert_eq!(
            bits / 8,
            t.layout_of(id).size,
            "`{text}` 的字节宽度和 layout_of 不一致"
        );
    }
}

/// 生成的类型定义必须能被 `llvm-as` 接受。
#[test]
fn typedefs_pass_llvm_as() {
    let mut t = table();
    let u8_t = t.u8();
    let u64_t = t.u64();
    let i32_t = t.i32();
    let inner = t.define_struct("Inner", vec![("v".to_string(), u64_t)]);
    t.define_struct(
        "Outer",
        vec![("tag".to_string(), u8_t), ("inner".to_string(), inner)],
    );
    let _ = t.define_enum(
        "Err",
        vec![("A".to_string(), vec![]), ("B".to_string(), vec![i32_t])],
    );

    let mut ir = String::from("target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n8:16:32:64-S128\"\ntarget triple = \"x86_64-unknown-none\"\n\n");
    for def in llvm_typedefs(&t) {
        ir.push_str(&def);
        ir.push('\n');
    }

    let dir = std::env::temp_dir().join("l-codegen-tycheck");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("types.ll");
    if std::fs::write(&path, &ir).is_err() {
        eprintln!("跳过：写不了临时文件");
        return;
    }

    let out = std::process::Command::new("llvm-as")
        .arg(&path)
        .arg("-o")
        .arg(dir.join("types.bc"))
        .output();

    let Ok(out) = out else {
        eprintln!("跳过：没有 llvm-as");
        return;
    };
    assert!(
        out.status.success(),
        "llvm-as 拒绝了生成的类型定义:\n{}\n---\n{ir}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 空类型表也能生成（没有 struct/enum）。
#[test]
fn no_typedefs_when_no_nominal_types() {
    let t = table();
    assert!(llvm_typedefs(&t).is_empty());
}

/// `TyId` 只是下标；映射函数不该 panic。
#[test]
fn all_interned_types_map_without_panic() {
    let mut t = table();
    let u8_t = t.u8();
    let _ = t.ptr(true, u8_t);
    let _ = t.array(u8_t, 2);
    let _ = t.tuple(vec![u8_t, u8_t]);
    let _ = t.define_struct("S", vec![("a".to_string(), u8_t)]);

    for i in 0..t.len() {
        let _ = llvm_ty(&t, TyId(i as u32));
    }
}

#[test]
fn slice_is_fat_pointer_aggregate() {
    // L8 C3a：切片 = { i8*, i64 }，且**必须按聚合类型处理**（结构体传参），
    // 否则会被当标量传，ABI 直接错。
    let mut t = table();
    let i8_id = t.i8();
    let s = t.slice(i8_id);
    assert_eq!(llvm_ty(&t, s), "{ i8*, i64 }");
    let l = t.layout_of(s);
    assert_eq!((l.size, l.align), (16, 8));
}

#[test]
fn ref_slice_llvm_ty_is_fat_pointer_struct() {
    let mut t = table();
    let i64_id = t.i64();
    let slice = t.slice(i64_id);
    let r = t.reference(false, slice);
    assert_eq!(llvm_ty(&t, r), "{ i8*, i64 }");
}
