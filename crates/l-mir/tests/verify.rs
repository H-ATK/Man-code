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
        fns: vec![MirFn {
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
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
        fns: vec![MirFn {
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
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
        fns: vec![MirFn {
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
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
        fns: vec![MirFn {
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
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
        fns: vec![MirFn {
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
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
        fns: vec![MirFn {
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
            is_interrupt: None,
            name: "f".to_string(),
            params: Vec::new(),
            ret: types.types.unit(),
            locals: Vec::new(),
            blocks: Vec::new(),
            span: Span::empty(0),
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
