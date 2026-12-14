//! MIR 打印格式测试：手搭 MIR，验证 `--emit=mir` 文本稳定可读。

use l_frontend::Span;
use l_hir::LocalId;
use l_mir::*;
use l_types::{Target, TyId, TypeTable};

/// 搭一个最小的函数：`fn add(a b) -> i64 { return a + b }`
fn build(types: &mut TypeTable) -> (Mir, TyId) {
    let i64_ty = types.i64();

    let mut mir = Mir::default();
    mir.fns.push(MirFn {
        is_panic_handler: false,
        is_entry: false,
        is_naked: false,
        no_mangle: false,
        no_alloc: false,
        blocking: false,
        unsafe_reason: false,
        inline: false,
        cold: false,
        section: None,
        is_extern_c: false,
        is_decl: false,
        is_interrupt: None,
        name: "add".to_string(),
        params: vec![LocalId(0), LocalId(1)],
        ret: i64_ty,
        locals: vec![
            Local {
                ty: i64_ty,
                name: "a".to_string(),
                mutable: false,
            },
            Local {
                ty: i64_ty,
                name: "b".to_string(),
                mutable: false,
            },
            Local {
                ty: i64_ty,
                name: "sum".to_string(),
                mutable: false,
            },
        ],
        blocks: vec![BasicBlock {
            stmts: vec![Statement::Assign {
                place: Place::local(LocalId(2)),
                value: Rvalue::Binary {
                    op: BinOp::Add,
                    lhs: Operand::Copy(Place::local(LocalId(0))),
                    rhs: Operand::Copy(Place::local(LocalId(1))),
                    ty: i64_ty,
                },
            }],
            terminator: Terminator::Return { value: None },
        }],
        span: Span::empty(0),
        stmt_spans: Vec::new(),
    });

    (mir, i64_ty)
}

#[test]
fn prints_a_simple_function() {
    let mut types = TypeTable::new(Target::X86_64);
    let (mir, _) = build(&mut types);

    let text = print_program(&mir, &types);
    assert!(text.contains("fn add(_0: i64, _1: i64) -> i64 {"), "{text}");
    assert!(text.contains("let _2: i64;"), "{text}");
    assert!(text.contains("bb0: {"), "{text}");
    assert!(text.contains("_2 = add(copy _0, copy _1) -> i64"), "{text}");
    assert!(text.contains("        return"), "{text}");
}

#[test]
fn every_block_has_a_terminator() {
    // 这条测试是形式的：BasicBlock 的定义里 terminator 不是 Option，
    // 所以"没有终结符"在类型层面就不可能。这里把它钉成契约。
    let mut types = TypeTable::new(Target::X86_64);
    let (mir, _) = build(&mut types);
    for f in &mir.fns {
        for block in &f.blocks {
            // 能取到就说明存在
            let _ = &block.terminator;
        }
    }
    let text = print_program(&mir, &types);
    assert_eq!(text.matches("bb0:").count(), 1);
}

#[test]
fn switch_int_renders_targets() {
    let mut types = TypeTable::new(Target::X86_64);
    let i32_ty = types.i32();

    let mir = Mir {
        globals: Vec::new(),
        strings: Vec::new(),
        vtables: Vec::new(),
        dyn_fn_vtables: Vec::new(),
        fns: vec![MirFn {
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
            no_mangle: false,
            no_alloc: false,
            blocking: false,
            unsafe_reason: false,
            inline: false,
            cold: false,
            section: None,
            is_extern_c: false,
            is_decl: false,
            is_interrupt: None,
            name: "classify".to_string(),
            params: vec![LocalId(0)],
            ret: i32_ty,
            locals: vec![Local {
                ty: i32_ty,
                name: "tag".to_string(),
                mutable: false,
            }],
            blocks: vec![
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::SwitchInt {
                        discriminant: Operand::Copy(Place::local(LocalId(0))),
                        targets: vec![(0, BlockId(1)), (1, BlockId(2))],
                        otherwise: BlockId(3),
                    },
                },
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::Goto { target: BlockId(3) },
                },
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::Goto { target: BlockId(3) },
                },
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::Unreachable,
                },
            ],
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    };

    let text = print_program(&mir, &types);
    assert!(
        text.contains("switch copy _0 { 0 -> bb1, 1 -> bb2, otherwise -> bb3 }"),
        "{text}"
    );
    assert!(text.contains("unreachable"), "{text}");
}

#[test]
fn type_names_come_from_the_table() {
    let mut types = TypeTable::new(Target::X86_64);

    let u8_ty = types.u8();
    assert_eq!(ty_name(&types, u8_ty), "u8");

    let i64_ty = types.i64();
    let ptr = types.ptr(true, i64_ty);
    assert_eq!(ty_name(&types, ptr), "*mut i64");

    let r = types.reference(false, i64_ty);
    assert_eq!(ty_name(&types, r), "&i64");

    let arr = types.array(i64_ty, 4);
    assert_eq!(ty_name(&types, arr), "[i64; 4]");

    let s = types.define_struct("Point", vec![("x".to_string(), i64_ty)]);
    assert_eq!(ty_name(&types, s), "Point");

    let e = types.define_enum("Error", vec![("Timeout".to_string(), vec![])]);
    assert_eq!(ty_name(&types, e), "Error");
}

#[test]
fn struct_field_offset_is_visible_in_place() {
    let mut types = TypeTable::new(Target::X86_64);
    let u8_ty = types.u8();
    let u64_ty = types.u64();
    let s = types.define_struct(
        "Mixed",
        vec![("a".to_string(), u8_ty), ("b".to_string(), u64_ty)],
    );
    let (_, offset, field_ty) = types.field_by_name(s, "b").unwrap();

    let place = Place {
        local: LocalId(0),
        projections: vec![Projection::Field {
            name: "b".to_string(),
            ty: field_ty,
            offset,
        }],
    };

    let mir = Mir {
        globals: Vec::new(),
        strings: Vec::new(),
        vtables: Vec::new(),
        dyn_fn_vtables: Vec::new(),
        fns: vec![MirFn {
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
            no_mangle: false,
            no_alloc: false,
            blocking: false,
            unsafe_reason: false,
            inline: false,
            cold: false,
            section: None,
            is_extern_c: false,
            is_decl: false,
            is_interrupt: None,
            name: "read_b".to_string(),
            params: vec![LocalId(0)],
            ret: u64_ty,
            locals: vec![Local {
                ty: s,
                name: "m".to_string(),
                mutable: false,
            }],
            blocks: vec![BasicBlock {
                stmts: vec![Statement::Assign {
                    place: Place::local(LocalId(1)),
                    value: Rvalue::Use(place),
                }],
                terminator: Terminator::Return { value: None },
            }],
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    };

    let text = print_program(&mir, &types);
    assert!(text.contains("_0.b"), "{text}");
}

/// GL-04a：显式析构在 MIR 文本里可读（`drop(place)`）。
#[test]
fn prints_drop_statement() {
    let mut types = TypeTable::new(Target::X86_64);
    let string_ty = types.string_ty();
    let unit_ty = types.unit();
    let mut mir = Mir::default();
    mir.fns.push(MirFn {
        is_panic_handler: false,
        is_entry: false,
        is_naked: false,
        no_mangle: false,
        no_alloc: false,
        blocking: false,
        unsafe_reason: false,
        inline: false,
        cold: false,
        section: None,
        is_extern_c: false,
        is_decl: false,
        is_interrupt: None,
        name: "f".to_string(),
        params: Vec::new(),
        ret: unit_ty,
        locals: vec![Local {
            ty: string_ty,
            name: "s".to_string(),
            mutable: false,
        }],
        blocks: vec![BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::Drop {
                    place: Place::local(LocalId(0)),
                },
                Statement::StorageDead(LocalId(0)),
            ],
            terminator: Terminator::Return { value: None },
        }],
        span: Span::empty(0),
        stmt_spans: Vec::new(),
    });
    let text = print_program(&mir, &types);
    assert!(text.contains("drop(_0)"), "{text}");
}
