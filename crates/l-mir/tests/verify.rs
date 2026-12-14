//! MIR 验证器测试：好 MIR 通过，坏 MIR 被拒。
//!
//! **验证器自己也要有负例**——否则它就是一段没人验证的代码。

use l_frontend::Span;
use l_hir::LocalId;
use l_mir::*;
use l_types::{Target, TyId, TypeTable};

fn i64_ty(t: &mut TypeTable) -> TyId {
    t.i64()
}

/// 一个合法的单块函数。
fn good(types: &mut TypeTable) -> Mir {
    let ty = i64_ty(types);
    Mir {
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
            name: "f".to_string(),
            params: vec![LocalId(0)],
            ret: ty,
            locals: vec![Local {
                ty,
                name: "a".to_string(),
                mutable: false,
            }],
            blocks: vec![BasicBlock {
                stmts: vec![Statement::StorageLive(LocalId(0))],
                terminator: Terminator::Return {
                    value: Some(Operand::Copy(Place::local(LocalId(0)))),
                },
            }],
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    }
}

#[test]
fn a_well_formed_function_passes() {
    let mut types = TypeTable::new(Target::X86_64);
    let mir = good(&mut types);
    let diags = verify(&mir, &types);
    assert!(diags.is_empty(), "{diags:#?}");
}

#[test]
fn jump_to_missing_block_is_rejected() {
    let mut types = TableWithTarget::new();
    let mut mir = good(&mut types.types);
    mir.fns[0].blocks[0].terminator = Terminator::Goto {
        target: BlockId(99),
    };
    let diags = verify(&mir, &types.types);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "E-MIR-BLOCK");
}

#[test]
fn switch_with_duplicate_values_is_rejected() {
    let mut types = TableWithTarget::new();
    let ty = types.types.i64();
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
            name: "f".to_string(),
            params: vec![LocalId(0)],
            ret: ty,
            locals: vec![Local {
                ty,
                name: "a".to_string(),
                mutable: false,
            }],
            blocks: vec![
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::SwitchInt {
                        discriminant: Operand::Copy(Place::local(LocalId(0))),
                        targets: vec![(1, BlockId(1)), (1, BlockId(1))],
                        otherwise: BlockId(1),
                    },
                },
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::Return { value: None },
                },
            ],
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    };
    let diags = verify(&mir, &types.types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-DUP-TARGET"),
        "{diags:#?}"
    );
}

#[test]
fn switch_on_non_integer_is_rejected() {
    let mut types = TableWithTarget::new();
    // `bool` 现在允许（IR 里就是 i8）；用指针当"非整数"的反例
    let ptr_ty = {
        let i64_t = types.types.i64();
        types.types.ptr(true, i64_t)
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
            name: "f".to_string(),
            params: vec![LocalId(0)],
            ret: types.types.unit(),
            locals: vec![Local {
                ty: ptr_ty,
                name: "b".to_string(),
                mutable: false,
            }],
            blocks: vec![
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::SwitchInt {
                        discriminant: Operand::Copy(Place::local(LocalId(0))),
                        targets: vec![(0, BlockId(1))],
                        otherwise: BlockId(1),
                    },
                },
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::Return { value: None },
                },
            ],
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    };
    let diags = verify(&mir, &types.types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-SWITCH-NOT-INT"),
        "{diags:#?}"
    );
}

#[test]
fn assign_type_mismatch_is_rejected() {
    let mut types = TableWithTarget::new();
    let i64_t = types.types.i64();
    let u8_t = types.types.u8();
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
            name: "f".to_string(),
            params: Vec::new(),
            ret: types.types.unit(),
            locals: vec![
                Local {
                    ty: u8_t,
                    name: "x".to_string(),
                    mutable: true,
                },
                Local {
                    ty: i64_t,
                    name: "y".to_string(),
                    mutable: false,
                },
            ],
            blocks: vec![BasicBlock {
                stmts: vec![
                    Statement::StorageLive(LocalId(0)),
                    Statement::StorageLive(LocalId(1)),
                    Statement::Assign {
                        place: Place::local(LocalId(0)),
                        value: Rvalue::Use(Place::local(LocalId(1))),
                    },
                ],
                terminator: Terminator::Return { value: None },
            }],
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    };
    let diags = verify(&mir, &types.types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-MISMATCH"),
        "{diags:#?}"
    );
}

#[test]
fn use_before_storage_live_is_rejected() {
    let mut types = TableWithTarget::new();
    let ty = types.types.i64();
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
            name: "f".to_string(),
            params: Vec::new(),
            ret: ty,
            locals: vec![Local {
                ty,
                name: "a".to_string(),
                mutable: true,
            }],
            // 故意不写 StorageLive，直接 return _0
            blocks: vec![BasicBlock {
                stmts: Vec::new(),
                terminator: Terminator::Return {
                    value: Some(Operand::Copy(Place::local(LocalId(0)))),
                },
            }],
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    };
    let diags = verify(&mir, &types.types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-NOT-LIVE"),
        "{diags:#?}"
    );
}

#[test]
fn function_with_no_blocks_is_rejected() {
    let mut types = TableWithTarget::new();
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
            name: "f".to_string(),
            params: Vec::new(),
            ret: types.types.unit(),
            locals: Vec::new(),
            blocks: Vec::new(),
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    };
    let diags = verify(&mir, &types.types);
    assert!(diags.iter().any(|d| d.code == "E-MIR-BLOCK"), "{diags:#?}");
}

/// 让 `TypeTable` 先填好常用类型，避免测试里反复借用。
struct TableWithTarget {
    types: TypeTable,
}

impl TableWithTarget {
    fn new() -> Self {
        let mut types = TypeTable::new(Target::X86_64);
        let _ = types.i64();
        let _ = types.u8();
        let _ = types.bool();
        let _ = types.unit();
        Self { types }
    }
}

// ---------------------------------------------------------------- P0-24：CFG 数据流

/// 构造一个"循环 + 出口"的函数，`exit_early` 决定出口块**编号靠前还是靠后**。
///
/// 两个变体的图**完全同构**，只是块编号不同：
/// - `exit_early=false`：bb0 入口 → bb1 条件 → bb2 体 → bb1；bb3 出口
/// - `exit_early=true` ：bb0 入口 → bb1 条件 → bb3 体 → bb1；bb2 出口
///
/// 旧验证器按块序号线性扫，结论会随编号变（这正是 P0-24）；新实现必须两边一致。
fn loop_with_exit(types: &mut TypeTable, exit_early: bool) -> Mir {
    let ty = types.i64();
    let body = if exit_early { 3 } else { 2 };
    let exit = if exit_early { 2 } else { 3 };
    Mir {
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
            name: "loopish".to_string(),
            params: Vec::new(),
            ret: types.unit(),
            locals: vec![Local {
                ty,
                name: "x".to_string(),
                mutable: false,
            }],
            blocks: vec![
                // bb0 入口
                BasicBlock {
                    stmts: vec![Statement::StorageLive(LocalId(0))],
                    terminator: Terminator::Goto { target: BlockId(1) },
                },
                // bb1 条件
                BasicBlock {
                    stmts: Vec::new(),
                    terminator: Terminator::SwitchInt {
                        discriminant: Operand::Copy(Place::local(LocalId(0))),
                        targets: vec![(0, BlockId(exit))],
                        otherwise: BlockId(body),
                    },
                },
                // bb2 / bb3：一个体、一个出口（编号对调）
                if exit_early {
                    BasicBlock {
                        stmts: vec![Statement::StorageDead(LocalId(0))],
                        terminator: Terminator::Return { value: None },
                    }
                } else {
                    BasicBlock {
                        stmts: Vec::new(),
                        terminator: Terminator::Goto { target: BlockId(1) },
                    }
                },
                if exit_early {
                    BasicBlock {
                        stmts: Vec::new(),
                        terminator: Terminator::Goto { target: BlockId(1) },
                    }
                } else {
                    BasicBlock {
                        stmts: vec![Statement::StorageDead(LocalId(0))],
                        terminator: Terminator::Return { value: None },
                    }
                },
            ],
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    }
}

/// P0-24：**结论不许依赖块编号**。
///
/// 循环体里 `StorageLive`、循环出口块里 `StorageDead`，回边会把"可能活跃"带回出口块。
/// 两个编号变体都必须通过——旧线性扫描会因为"出口块排在体前面"而误报。
#[test]
fn liveness_verdict_does_not_depend_on_block_numbering() {
    let mut types = TypeTable::new(Target::X86_64);
    let late = loop_with_exit(&mut types, false);
    let early = loop_with_exit(&mut types, true);
    let d1 = verify(&late, &types);
    let d2 = verify(&early, &types);
    assert!(d1.is_empty(), "出口块编号靠后时不该报错：{d1:#?}");
    assert!(d2.is_empty(), "出口块编号靠前时也不该报错：{d2:#?}");
}

/// 兜底不能把真 bug 一起放过：没有任何 `StorageLive` 就 `StorageDead` 仍要报。
#[test]
fn storage_dead_without_any_live_is_still_rejected() {
    let mut types = TypeTable::new(Target::X86_64);
    let ty = types.i64();
    let mut mir = loop_with_exit(&mut types, false);
    // 把体内的 StorageLive 删掉（模拟降级漏 live）
    mir.fns[0].blocks[0].stmts.clear();
    let _ = ty;
    let diags = verify(&mir, &types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-DEAD-NOT-LIVE"),
        "没 live 就 dead 必须被抓：{diags:#?}"
    );
}

/// 同一块里连着 `StorageLive` 两次仍然是 bug（这条改成块内判定，不能失效）。
#[test]
fn double_live_in_one_block_is_still_rejected() {
    let mut types = TypeTable::new(Target::X86_64);
    let mut mir = good(&mut types);
    mir.fns[0].blocks[0]
        .stmts
        .insert(0, Statement::StorageLive(LocalId(0)));
    let diags = verify(&mir, &types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-DOUBLE-LIVE"),
        "块内重复 live 必须被抓：{diags:#?}"
    );
}

/// GL-04a：`Drop` 只允许需要析构的类型；`Copy` 标量必须被验证器拒绝（D68-R4）。
#[test]
fn drop_of_copy_type_is_rejected() {
    let mut types = TypeTable::new(Target::X86_64);
    let mut mir = good(&mut types);
    mir.fns[0].blocks[0].stmts.push(Statement::Drop {
        place: Place::local(LocalId(0)),
    });
    let diags = verify(&mir, &types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-DROP"),
        "对 i64 的 Drop 必须报 E-MIR-DROP：{diags:#?}"
    );
}

/// GL-04a：对 `String` 的 `Drop` 是合法的（且 place 必须已 live）。
fn string_drop_fn(types: &mut TypeTable) -> Mir {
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
        name: "main".to_string(),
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
    mir
}

#[test]
fn drop_of_owned_string_is_accepted() {
    let mut types = TypeTable::new(Target::X86_64);
    let mir = string_drop_fn(&mut types);
    let diags = verify(&mir, &types);
    assert!(diags.is_empty(), "String 的 Drop 应合法：{diags:#?}");
}

#[test]
fn drop_before_storage_live_is_rejected() {
    let mut types = TypeTable::new(Target::X86_64);
    let mut mir = string_drop_fn(&mut types);
    mir.fns[0].blocks[0].stmts.remove(0); // 去掉 StorageLive
    let diags = verify(&mir, &types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-NOT-LIVE"),
        "未 live 就 Drop 必须报 E-MIR-NOT-LIVE：{diags:#?}"
    );
}

/// GL-04a / D68-R9：`#[no_alloc]` 函数里出现 Drop（堆析构要 free）= alloc 效果。
#[test]
fn drop_in_no_alloc_function_is_a_violation() {
    let mut types = TypeTable::new(Target::X86_64);
    let mut mir = string_drop_fn(&mut types);
    mir.fns[0].no_alloc = true;
    let bad = no_alloc_violations(&mir, &types);
    assert_eq!(
        bad,
        vec!["main".to_string()],
        "no_alloc 里的 Drop 必须被拒绝"
    );
}
