//! Man(L) 类型化 MIR。
//!
//! 管线位置（规划 §8.1）：
//!
//! ```text
//! typed HIR → MIR(CFG/Place/checked op/layout) → 借用/能力 → LLVM IR
//!              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ 本 crate
//! ```
//!
//! 形状见 `docs/l2/mir-design.md`。不依赖 LLVM。

pub mod dce;
pub mod lower;
pub mod mir;
pub mod print;
pub mod verify;

pub use dce::{dce, dce_track, DceStats};

pub use lower::{lower, lower_with, lower_with_opts, LowerOptions, LowerResult};
pub use mir::AsmReg;
pub use mir::{
    AtomicRmwOp, BasicBlock, BinOp, BlockId, Callee, ConstValue, FormatPart, Local, Mir, MirFn,
    Operand, Place, Projection, Rvalue, SliceBase, Statement, StrPredOp, Terminator, UnOp,
};
pub use mir::{GlobalInit, MirGlobal};
pub use print::{print_fn, print_program, ty_name};
pub use verify::{
    no_alloc_indirect_violations, no_alloc_unknown_external_violations, no_alloc_violations,
    rvalue_used_locals, verify, verify_after_dce,
};
