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

// ---------------------------------------------------------------- B3-R1（GAP-25）活跃性 worklist/共享位集
/// 构造一个只含一个函数的 Mir（本地：若干 i64 + bool；块由调用者给）。
fn mk_live_fn(types: &mut TypeTable, n_locals: usize, blocks: Vec<BasicBlock>) -> Mir {
    let ty = types.i64();
    let locals: Vec<Local> = (0..n_locals)
        .map(|i| Local {
            ty,
            name: format!("v{i}"),
            mutable: i == 1,
        })
        .collect();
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
            params: Vec::new(),
            ret: ty,
            locals,
            blocks,
            span: Span::empty(0),
            stmt_spans: Vec::new(),
        }],
    }
}

/// B3-R1（GAP-25）：活跃性改为 **worklist + 共享位集** 后，语义必须不变——
/// 循环回边/join 要迭代到不动点（`_0` 在 bb0 live、循环后 bb3 读它合法：may-live）；`_1` 在循环体 bb2 写、
/// bb3 返回；`_2` 仅 live 不读（可选槽）。若 worklist 不回边迭代，bb3 会把 `_0` 判成没 live。
#[test]
fn liveness_worklist_handles_loop_back_edge_and_join() {
    let mut types = TableWithTarget::new();
    let ty = types.types.i64();
    let blocks = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::StorageLive(LocalId(1)),
                Statement::StorageLive(LocalId(2)),
            ],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        // bb1：若 _0 为 0 去 bb3，否则进循环体 bb2
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(LocalId(0))),
                targets: vec![(0, BlockId(3))],
                otherwise: BlockId(2),
            },
        },
        // bb2：循环体，回边到 bb1
        BasicBlock {
            stmts: vec![Statement::Assign {
                place: Place::local(LocalId(1)),
                value: Rvalue::Use(Place::local(LocalId(0))),
            }],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        // bb3：循环后读 _0（→ _1），返回 _1
        BasicBlock {
            stmts: vec![Statement::Assign {
                place: Place::local(LocalId(1)),
                value: Rvalue::Use(Place::local(LocalId(0))),
            }],
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(1)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 3, blocks);
    let _ = ty;
    let diags = verify(&mir, &types.types);
    assert!(diags.is_empty(), "{diags:#?}");
}

/// B3-R1（GAP-25）：链式 CFG 上 `StorageDead` 必须传播——bb0 live 后立刻 dead，bb2（经 bb1 goto）再用 → 报
/// `E-MIR-NOT-LIVE`（worklist 的 kill 传播/块内覆盖表都要对）。
#[test]
fn liveness_worklist_propagates_storage_dead_along_chain() {
    let mut types = TableWithTarget::new();
    let blocks = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::StorageDead(LocalId(0)),
            ],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Goto { target: BlockId(2) },
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(0)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 1, blocks);
    let diags = verify(&mir, &types.types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-NOT-LIVE"),
        "StorageDead 后读必须报 E-MIR-NOT-LIVE：{diags:#?}"
    );
}

/// B3-R1（GAP-25）：不可达块以「全函数 StorageLive 过的局部」打底（旧语义）——bb1 不可达，但 `_0` 在 bb0
/// StorageLive 过，bb1 读 `_0` 合法；`_1` 从未 StorageLive → bb1 读它报 `E-MIR-NOT-LIVE`。
#[test]
fn liveness_worklist_keeps_unreachable_global_seed_semantics() {
    let mut types = TableWithTarget::new();
    // 正例：不可达块读「别处 StorageLive 过」的 _0 → 允许
    let blocks_ok = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::StorageLive(LocalId(1)),
                Statement::Assign {
                    place: Place::local(LocalId(1)),
                    value: Rvalue::Use(Place::local(LocalId(0))),
                },
            ],
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(1)))),
            },
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(0)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 2, blocks_ok);
    let diags = verify(&mir, &types.types);
    assert!(diags.is_empty(), "不可达块按全局活跃：{diags:#?}");
    // 负例：不可达块读从未 StorageLive 的 _1 → E-MIR-NOT-LIVE
    let blocks_bad = vec![
        BasicBlock {
            stmts: vec![Statement::StorageLive(LocalId(0))],
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(0)))),
            },
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(1)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 2, blocks_bad);
    let diags = verify(&mir, &types.types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-NOT-LIVE"),
        "不可达块读从未 live 的局部必须报 E-MIR-NOT-LIVE：{diags:#?}"
    );
}

/// B3-R5（GAP-25）：**无读/无 StorageDead/无 Drop 的 `unreachable` 汇合块**（panic/trap 形）不参与活跃性传播
/// （`live_in` 不并进它）；但其语句仍逐条验证（重复 StorageLive 照样报）。
#[test]
fn liveness_read_free_unreachable_sink_is_skipped_but_still_checked() {
    let mut types = TableWithTarget::new();
    // bb1 = sink（Unreachable，只有 StorageLive + 常量赋值 = 无读）；bb2 正常返回读 _1。
    let blocks = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::StorageLive(LocalId(1)),
            ],
            terminator: Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(LocalId(0))),
                targets: vec![(0, BlockId(2))],
                otherwise: BlockId(1),
            },
        },
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(2)),
                Statement::Assign {
                    place: Place::local(LocalId(2)),
                    value: Rvalue::Const(ConstValue::Int {
                        value: 1,
                        ty: types.types.i64(),
                    }),
                },
            ],
            terminator: Terminator::Unreachable,
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(1)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 3, blocks);
    let diags = verify(&mir, &types.types);
    assert!(
        diags.is_empty(),
        "sink 块无读，不应影响活跃性/不应误报：{diags:#?}"
    );

    // 负例：sink 块里的重复 StorageLive 仍要报（块的语句照常验证）。
    let mut types2 = TableWithTarget::new();
    let bad = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::StorageLive(LocalId(1)),
            ],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(2)),
                Statement::StorageLive(LocalId(2)),
            ],
            terminator: Terminator::Unreachable,
        },
    ];
    let mir2 = mk_live_fn(&mut types2.types, 3, bad);
    let diags2 = verify(&mir2, &types2.types);
    assert!(
        diags2.iter().any(|d| d.code == "E-MIR-DOUBLE-LIVE"),
        "sink 块的重复 StorageLive 仍须报 E-MIR-DOUBLE-LIVE：{diags2:#?}"
    );
}

/// B3-R5 续：含**读**或 **StorageDead** 的 `unreachable` 块**不是** sink——仍按 `live_in` 校验（不可达块按
/// 全函数 StorageLive 过的局部打底）：读从未 live 的 `_2` → `E-MIR-NOT-LIVE`；StorageDead 从未 live 的 `_2`
/// → `E-MIR-DEAD-NOT-LIVE`。
#[test]
fn liveness_unreachable_block_with_reads_or_dead_is_still_checked() {
    // 读 `_2`（从未 StorageLive）→ E-MIR-NOT-LIVE。
    let mut types = TableWithTarget::new();
    let blocks = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::StorageLive(LocalId(1)),
            ],
            terminator: Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(LocalId(0))),
                targets: vec![(0, BlockId(2))],
                otherwise: BlockId(1),
            },
        },
        BasicBlock {
            stmts: vec![Statement::Assign {
                place: Place::local(LocalId(0)),
                value: Rvalue::Use(Place::local(LocalId(2))),
            }],
            terminator: Terminator::Unreachable,
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(1)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 3, blocks);
    let diags = verify(&mir, &types.types);
    assert!(
        diags.iter().any(|d| d.code == "E-MIR-NOT-LIVE"),
        "含读的 unreachable 块仍须按 live_in 校验 → E-MIR-NOT-LIVE：{diags:#?}"
    );

    // StorageDead `_2`（从未 StorageLive）→ E-MIR-DEAD-NOT-LIVE。
    let mut types2 = TableWithTarget::new();
    let blocks2 = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::StorageLive(LocalId(1)),
            ],
            terminator: Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(LocalId(0))),
                targets: vec![(0, BlockId(2))],
                otherwise: BlockId(1),
            },
        },
        BasicBlock {
            stmts: vec![Statement::StorageDead(LocalId(2))],
            terminator: Terminator::Unreachable,
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(1)))),
            },
        },
    ];
    let mir2 = mk_live_fn(&mut types2.types, 3, blocks2);
    let diags2 = verify(&mir2, &types2.types);
    assert!(
        diags2.iter().any(|d| d.code == "E-MIR-DEAD-NOT-LIVE"),
        "含 StorageDead 的 unreachable 块不是 sink → 须报 E-MIR-DEAD-NOT-LIVE：{diags2:#?}"
    );
}

/// B3-R6（GAP-25）：`dce_track` 只报告真正被改动的函数下标；`verify_after_dce(Some(&changed))` 只对改动
/// 函数重跑逐函数检查（跨函数/ISR/CS 检查仍全量）；`None` 等价于 `verify`（全量）。
#[test]
fn dce_track_and_verify_after_dce_partial_recheck() {
    let mut types = TableWithTarget::new();
    // f0 "bad"：没 StorageLive 就读 `_0` → E-MIR-NOT-LIVE。
    let bad_blocks = vec![BasicBlock {
        stmts: Vec::new(),
        terminator: Terminator::Return {
            value: Some(Operand::Copy(Place::local(LocalId(0)))),
        },
    }];
    let mut mir = mk_live_fn(&mut types.types, 1, bad_blocks);
    mir.fns[0].name = "bad".to_string();
    // f1 "clean"：正常返回 + 一个**不可达块**（DCE 会清它 → 该函数进 changed）。
    let clean_blocks = vec![
        BasicBlock {
            stmts: vec![Statement::StorageLive(LocalId(0))],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(0)))),
            },
        },
        BasicBlock {
            stmts: vec![Statement::StorageLive(LocalId(0))],
            terminator: Terminator::Unreachable,
        },
    ];
    let mut clean = mk_live_fn(&mut types.types, 1, clean_blocks);
    clean.fns[0].name = "clean".to_string();
    mir.fns.push(clean.fns.pop().unwrap());

    // 全量 verify（verify1 角色）：f0 的读未 live 被报。
    let full = verify(&mir, &types.types);
    assert!(
        full.iter().any(|d| d.code == "E-MIR-NOT-LIVE"),
        "全量 verify 应报 f0：{full:#?}"
    );

    // dce_track：只有含不可达块的 f1（下标 1）进 changed。
    let (_stats, changed) = l_mir::dce_track(&mut mir);
    assert_eq!(changed, vec![1usize], "只有 f1 应进 changed：{changed:?}");

    // 局部复验：只重验 f1 → f0 的 E-MIR-NOT-LIVE 不再出现（调用方已用 verify1 报过）。
    let partial = l_mir::verify_after_dce(&mir, &types.types, Some(&changed));
    assert!(
        !partial.iter().any(|d| d.code == "E-MIR-NOT-LIVE"),
        "未改动的 f0 不应在局部复验里重报：{partial:#?}"
    );
    // None = 全量（等价 verify）→ 仍报 f0。
    let all = l_mir::verify_after_dce(&mir, &types.types, None);
    assert!(
        all.iter().any(|d| d.code == "E-MIR-NOT-LIVE"),
        "None 应等价全量 verify：{all:#?}"
    );
}

/// B3-R9（GAP-25）：验证循环的**代数覆盖表**（`over_gen/over_val` + `bl_gen`）语义——同块内末次
/// StorageLive/Dead 生效；覆盖 `base`；`StorageLive → StorageDead → 读` 仍报 `E-MIR-NOT-LIVE`；
/// `StorageLive → StorageDead → 再 StorageLive → 读` 通过；多局部互不串扰。
#[test]
fn validation_overlay_generation_last_write_wins() {
    let mut types = TableWithTarget::new();
    // (a) live → dead → 读：末次写 dead 覆盖 base（base 为空）→ NOT-LIVE。
    let blocks = vec![BasicBlock {
        stmts: vec![
            Statement::StorageLive(LocalId(0)),
            Statement::StorageDead(LocalId(0)),
        ],
        terminator: Terminator::Return {
            value: Some(Operand::Copy(Place::local(LocalId(0)))),
        },
    }];
    let mir = mk_live_fn(&mut types.types, 1, blocks);
    let d = verify(&mir, &types.types);
    assert!(
        d.iter().any(|x| x.code == "E-MIR-NOT-LIVE"),
        "StorageDead 后读应报 E-MIR-NOT-LIVE：{d:#?}"
    );
    // (b) live（bb0）→ dead（bb1）→ 再 live（bb2）→ 读：bb2 的覆盖表末次写 live 生效 → 通过。
    //（同一块内两次 StorageLive 是 `E-MIR-DOUBLE-LIVE`，所以这里用三块。）
    let blocks = vec![
        BasicBlock {
            stmts: vec![Statement::StorageLive(LocalId(0))],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        BasicBlock {
            stmts: vec![Statement::StorageDead(LocalId(0))],
            terminator: Terminator::Goto { target: BlockId(2) },
        },
        BasicBlock {
            stmts: vec![Statement::StorageLive(LocalId(0))],
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(0)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 1, blocks);
    let d = verify(&mir, &types.types);
    assert!(d.is_empty(), "再次 StorageLive 后读应通过：{d:#?}");
    // (c) 多局部：_0 live、_1 live、_0 dead → 读 _1 通过；读 _0 报。
    let ok_blocks = vec![BasicBlock {
        stmts: vec![
            Statement::StorageLive(LocalId(0)),
            Statement::StorageLive(LocalId(1)),
            Statement::StorageDead(LocalId(0)),
        ],
        terminator: Terminator::Return {
            value: Some(Operand::Copy(Place::local(LocalId(1)))),
        },
    }];
    let mir = mk_live_fn(&mut types.types, 2, ok_blocks);
    assert!(verify(&mir, &types.types).is_empty(), "读 _1 应通过");
    let bad_blocks = vec![BasicBlock {
        stmts: vec![
            Statement::StorageLive(LocalId(0)),
            Statement::StorageLive(LocalId(1)),
            Statement::StorageDead(LocalId(0)),
        ],
        terminator: Terminator::Return {
            value: Some(Operand::Copy(Place::local(LocalId(0)))),
        },
    }];
    let mir = mk_live_fn(&mut types.types, 2, bad_blocks);
    let d = verify(&mir, &types.types);
    assert!(
        d.iter().any(|x| x.code == "E-MIR-NOT-LIVE"),
        "读已 dead 的 _0 应报 E-MIR-NOT-LIVE：{d:#?}"
    );
}

/// B3-R9（GAP-25）：越界局部（畸形 MIR）走 `oor` 回退，保持旧 HashMap/HashSet 语义——重复
/// `StorageLive(_7)` 仍报 `E-MIR-DOUBLE-LIVE`；越界 `StorageLive` 的覆盖仍生效（其后读 `_7` 不报
/// NOT-LIVE）；越界 id 不污染合法局部（`_0` 未 live 仍报）。
#[test]
fn validation_out_of_range_local_fallback_semantics() {
    let mut types = TableWithTarget::new();
    let blocks = vec![BasicBlock {
        stmts: vec![
            Statement::StorageLive(LocalId(0)),
            Statement::StorageLive(LocalId(7)),
            Statement::StorageLive(LocalId(7)),
        ],
        terminator: Terminator::Return {
            value: Some(Operand::Copy(Place::local(LocalId(0)))),
        },
    }];
    let mir = mk_live_fn(&mut types.types, 1, blocks);
    let d = verify(&mir, &types.types);
    assert!(
        d.iter().any(|x| x.code == "E-MIR-DOUBLE-LIVE"),
        "越界局部重复 StorageLive 仍应报 E-MIR-DOUBLE-LIVE：{d:#?}"
    );
    assert!(
        !d.iter().any(|x| x.code == "E-MIR-NOT-LIVE"),
        "合法局部 _0 已 live，不应报 NOT-LIVE：{d:#?}"
    );
    // 越界 StorageLive 的末次写覆盖仍生效：读 _7 不报 NOT-LIVE（旧语义）。
    let blocks = vec![BasicBlock {
        stmts: vec![
            Statement::StorageLive(LocalId(0)),
            Statement::StorageLive(LocalId(7)),
            Statement::StorageDead(LocalId(0)),
        ],
        terminator: Terminator::Return {
            value: Some(Operand::Copy(Place::local(LocalId(7)))),
        },
    }];
    let mir = mk_live_fn(&mut types.types, 1, blocks);
    let d = verify(&mir, &types.types);
    assert!(d.is_empty(), "越界 StorageLive 覆盖读 _7 应不报：{d:#?}");
}

/// B3-R10（GAP-25）：单遍队列 worklist + 扁平边表后，**入口块固定 ⊥、不接受回边并入**仍成立：
/// bb0 读 `_1`（只在 bb1 StorageLive、经 bb1→bb0 回边）；若入口被回边并入，`_1` 会被当成 live 而漏报；
/// 现在 live_in[0] 保持空 → 读 `_1` 报 `E-MIR-NOT-LIVE`。
#[test]
fn liveness_entry_is_fixed_and_not_joined_from_back_edge() {
    let mut types = TableWithTarget::new();
    let blocks = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(0)),
                Statement::Assign {
                    place: Place::local(LocalId(0)),
                    value: Rvalue::Use(Place::local(LocalId(1))),
                },
            ],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        BasicBlock {
            stmts: vec![Statement::StorageLive(LocalId(1))],
            terminator: Terminator::Goto { target: BlockId(0) },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 2, blocks);
    let d = verify(&mir, &types.types);
    assert!(
        d.iter().any(|x| x.code == "E-MIR-NOT-LIVE"),
        "入口块读只在回边另一头 StorageLive 的 `_1` 应报 E-MIR-NOT-LIVE：{d:#?}"
    );
}

/// B3-R10（GAP-25）：**不可达块（无前驱）按 `global` 打底后仍把 out 传给后继**：
/// bb2（无前驱，不可达）`StorageLive _1` → bb3 `Return _1`；`_1` 未在可达块 StorageLive，靠 `global`
/// 打底 + bb2→bb3 的 out 传播，bb3 读 `_1` 合法（不报 NOT-LIVE）。
#[test]
fn liveness_unreachable_block_propagates_out_to_successor() {
    let mut types = TableWithTarget::new();
    let blocks = vec![
        BasicBlock {
            stmts: vec![Statement::StorageLive(LocalId(0))],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(0)))),
            },
        },
        BasicBlock {
            stmts: vec![Statement::StorageLive(LocalId(1))],
            terminator: Terminator::Goto { target: BlockId(3) },
        },
        BasicBlock {
            stmts: Vec::new(),
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(1)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 2, blocks);
    let d = verify(&mir, &types.types);
    assert!(
        d.is_empty(),
        "不可达 bb2 的 StorageLive _1 经 out 传给 bb3 后 Return _1 应合法：{d:#?}"
    );
}

/// B3-R14（GAP-25）：空 `out` 的 O(1) 快速路径（`Rc::ptr_eq(&out, &empty)`）语义——块内把 live_in 的局部全部
/// `StorageDead` 后 out 为空（**新建的空集**，非 `empty` 同一份），仍要走传播路径：后继 live_in 不被并入任何
/// 东西。bb1 把 `_1`/`_2` 都 kill 掉；bb2 的 `StorageDead _2`（`_2` 已不 live）→ `E-MIR-DEAD-NOT-LIVE`，
/// `return _1`（`_1` 已不 live）→ `E-MIR-NOT-LIVE`（若空 out 被误当「无变化」跳过传播或误并入，会漏报/误报）。
#[test]
fn liveness_empty_transfer_output_clears_successor() {
    let mut types = TableWithTarget::new();
    let blocks = vec![
        BasicBlock {
            stmts: vec![
                Statement::StorageLive(LocalId(1)),
                Statement::StorageLive(LocalId(2)),
            ],
            terminator: Terminator::Goto { target: BlockId(1) },
        },
        BasicBlock {
            stmts: vec![
                Statement::StorageDead(LocalId(1)),
                Statement::StorageDead(LocalId(2)),
            ],
            terminator: Terminator::Goto { target: BlockId(2) },
        },
        BasicBlock {
            stmts: vec![Statement::StorageDead(LocalId(2))],
            terminator: Terminator::Return {
                value: Some(Operand::Copy(Place::local(LocalId(1)))),
            },
        },
    ];
    let mir = mk_live_fn(&mut types.types, 3, blocks);
    let d = verify(&mir, &types.types);
    assert!(
        d.iter().any(|x| x.code == "E-MIR-DEAD-NOT-LIVE"),
        "bb2 的 `StorageDead _2` 应报 E-MIR-DEAD-NOT-LIVE（out 为空后 `_2` 不 live）：{d:#?}"
    );
    assert!(
        d.iter().any(|x| x.code == "E-MIR-NOT-LIVE"),
        "bb2 的 `return _1` 应报 E-MIR-NOT-LIVE（`_1` 已被 bb1 StorageDead）：{d:#?}"
    );
}

/// B3-R15（GAP-25）：DCE 的「读集合/可达块」从 `HashSet<u32>` 改按 id 下标的位标记数组（`Vec<u8>`）后语义不变——
/// 未读的**纯**赋值删；被读的赋值留；**带投影写**（`p.x = v`）留（写投影要读基址，且碰内存不能删）；
/// `dce_track` 报 `removed_assigns=1`、`changed=[0]`；删语句同步删 `stmt_spans` 不适用于本例（无 span）。
#[test]
fn dce_read_flags_remove_dead_pure_assigns_only() {
    let mut types = TableWithTarget::new();
    let ty = types.types.i64();
    let field_place = |local: u32| Place {
        local: LocalId(local),
        projections: vec![Projection::Field {
            name: "x".to_string(),
            ty,
            offset: 0,
        }],
    };
    let blocks = vec![BasicBlock {
        stmts: vec![
            Statement::StorageLive(LocalId(0)),
            Statement::StorageLive(LocalId(1)),
            Statement::StorageLive(LocalId(2)),
            Statement::StorageLive(LocalId(3)),
            // 死：`_1` 从不被读 → 纯赋值可删
            Statement::Assign {
                place: Place::local(LocalId(1)),
                value: Rvalue::Use(Place::local(LocalId(0))),
            },
            // 活：`_2` 被 return 读 → 留
            Statement::Assign {
                place: Place::local(LocalId(2)),
                value: Rvalue::Use(Place::local(LocalId(0))),
            },
            // 带投影写：`_3.x = _0`（读基址 `_3`）→ 不能当天赋值删
            Statement::Assign {
                place: field_place(3),
                value: Rvalue::Use(Place::local(LocalId(0))),
            },
            Statement::StorageDead(LocalId(3)),
            Statement::StorageDead(LocalId(2)),
            Statement::StorageDead(LocalId(1)),
        ],
        terminator: Terminator::Return {
            value: Some(Operand::Copy(Place::local(LocalId(2)))),
        },
    }];
    let mut mir = mk_live_fn(&mut types.types, 4, blocks);
    let (stats, changed) = l_mir::dce_track(&mut mir);
    assert_eq!(
        stats.removed_assigns, 1,
        "只应删 `_1` 的死纯赋值（`_2` 被读、`_3` 带投影写都应留）：{stats:?}"
    );
    assert_eq!(stats.removed_blocks, 0, "无可达性删除：{stats:?}");
    assert_eq!(changed, vec![0usize], "f0 有改动应进 changed：{changed:?}");
    let stmts = &mir.fns[0].blocks[0].stmts;
    assert_eq!(stmts.len(), 9, "10 条删 1 条剩 9 条：{stmts:?}");
    assert!(
        !stmts
            .iter()
            .any(|s| matches!(s, Statement::Assign { place, .. } if place.local == LocalId(1))),
        "`_1` 的死纯赋值应被删：{stmts:?}"
    );
    assert!(
        stmts
            .iter()
            .any(|s| matches!(s, Statement::Assign { place, .. } if place.local == LocalId(2))),
        "`_2` 的活赋值应保留：{stmts:?}"
    );
    assert!(
        stmts.iter().any(|s| matches!(
            s,
            Statement::Assign { place, .. }
                if place.local == LocalId(3) && !place.projections.is_empty()
        )),
        "带投影写应保留：{stmts:?}"
    );
}
