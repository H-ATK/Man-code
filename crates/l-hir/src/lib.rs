//! Man(L) 带类型的 HIR。
//!
//! 管线位置（规划 §8.1）：
//!
//! ```text
//! AST → 名字解析 → typed HIR(TyId/Place) → MIR → ...
//!                   ^^^^^^^^^^^^^^^^^^^^^^ 本 crate
//! ```
//!
//! 不依赖 LLVM，LSP 可用。

pub mod check;
pub mod hir;
pub mod mono;
pub mod resolve;

pub use check::{check, display_type};
pub use hir::{
    AllocBuiltin, AtomicBuiltin, AtomicOp, Callee, CapMmioOp, ConstId, FakeLibraries, FnId,
    HashMapBuiltin, Hir, HirArm, HirArmLit, HirArmPat, HirAssocFn, HirBlock, HirConst, HirExpr,
    HirExprKind, HirFn, HirFormatPart, HirImpl, HirImplMethod, HirInherentImpl, HirParam,
    HirReceiver, HirStmt, HirTrait, HirTraitMethod, LibraryIndex, LocalId, MethodTarget,
    NoLibraries, StringBuiltin, UnOp, VecBuiltin, VolatileOp,
};
pub use resolve::{
    has_errors, resolve, resolve_with_libs, resolve_with_packages, resolve_with_platform,
    PackageCtx, ResolveResult,
};
