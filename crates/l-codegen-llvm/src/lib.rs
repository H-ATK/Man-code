//! Man(L) LLVM 文本 IR 代码生成。
//!
//! 管线位置：`MIR → LLVM IR → clang`。
//! 设计见 `docs/l4/llvm-design.md`。
//!
//! 三条硬规则：
//! 1. 类型映射只有一个函数（[`ty::llvm_ty`]），别处不许判断宽度
//! 2. 布局只有 `layout_of` 一个源；GEP 一律用字节偏移，绝不 `inbounds`
//! 3. 符号性从 `TypeTable::signedness` 查，不猜

pub mod emit;
pub mod ty;

pub use emit::{
    emit_module, emit_module_opts, emit_module_opts_debug, CodegenOptions, DebugFile, DebugSource,
};
pub use ty::{llvm_ty, llvm_typedefs, returns_void};
