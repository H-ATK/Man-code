//! 类型表与布局（L0 十不变量的第 1、2 条）。
//!
//! > **类型随值走**：每个值/place 带 `TyId`；codegen 禁止 `infer_*`。
//! > **单一布局源**：`layout_of(TyId)` 唯一实现；与 LLVM 交叉验证。
//!
//! 为什么单独一个 crate：
//! - 语义层、MIR、codegen 都要查它，但不能各自实现一遍
//! - **不依赖 LLVM**，所以 LSP 能用（规划 §8.5）
//!
//! ## 当前范围（L2 第 1 步）
//!
//! 只有**结构类型**：标量、指针、引用、数组、元组。
//! `struct`/`enum` 是名义类型，需要类型定义表，下一小步再加——
//! 加的时候 `layout_of` 会因为 `match` 不穷尽而**编译失败**，这是有意的。

use std::collections::HashMap;

// ----------------------------------------------------------------------
// 目标信息
// ----------------------------------------------------------------------

/// 与布局相关的目标属性。
///
/// 指针宽度是**跨目标会变**的东西（L0-4 §3.2），必须显式传，不能写死 8。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub pointer_bits: u16,
}

impl Target {
    pub const X86_64: Target = Target { pointer_bits: 64 };
    pub const AARCH64: Target = Target { pointer_bits: 64 };
    pub const RISCV32: Target = Target { pointer_bits: 32 };
    pub const THUMB: Target = Target { pointer_bits: 32 };

    pub fn pointer_bytes(self) -> u64 {
        (self.pointer_bits / 8) as u64
    }
}

// ----------------------------------------------------------------------
// 类型
// ----------------------------------------------------------------------

/// 类型标识：索引进 [`TypeTable`]。
///
/// `Copy` 且 4 字节——所有地方都能随手传，不需要借用类型表。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TyId(pub u32);

/// 类型的结构（**interned**：同样结构只存一份）。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TyData {
    /// 整数：符号性 + 位宽（`isize`/`usize` 在构造时按目标解析成具体位宽）
    Int {
        signed: bool,
        bits: u16,
    },
    /// 浮点：位宽
    Float {
        bits: u16,
    },
    Bool,
    /// Unicode 标量（4 字节）
    Char,
    /// `!`：永不返回；**没有值的类型**
    Never,
    /// `()`：零大小
    Unit,
    Ptr {
        mutable: bool,
        inner: TyId,
    },
    Ref {
        mutable: bool,
        inner: TyId,
    },
    Array {
        elem: TyId,
        len: u64,
    },
    Tuple(Vec<TyId>),
}

impl TyData {
    pub fn is_copy(&self, table: &TypeTable) -> bool {
        match self {
            TyData::Int { .. } | TyData::Float { .. } | TyData::Bool | TyData::Char => true,
            TyData::Ptr { .. } | TyData::Ref { .. } => true,
            TyData::Array { elem, .. } => table.data(*elem).is_copy(table),
            TyData::Tuple(items) => items.iter().all(|t| table.data(*t).is_copy(table)),
            TyData::Never | TyData::Unit => true,
        }
    }

    /// 是否可以作为值存在（`!` 不可以）。
    pub fn is_inhabited(&self) -> bool {
        !matches!(self, TyData::Never)
    }
}

// ----------------------------------------------------------------------
// 布局
// ----------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: u64,
    pub align: u64,
}

impl Layout {
    pub const ZERO: Layout = Layout { size: 0, align: 1 };
}

fn round_up(value: u64, align: u64) -> u64 {
    if align <= 1 {
        return value;
    }
    value.div_ceil(align) * align
}

// ----------------------------------------------------------------------
// 类型表
// ----------------------------------------------------------------------

#[derive(Default)]
pub struct TypeTable {
    target: Option<Target>,
    types: Vec<TyData>,
    interner: HashMap<TyData, TyId>,
}

impl TypeTable {
    pub fn new(target: Target) -> Self {
        Self {
            target: Some(target),
            types: Vec::new(),
            interner: HashMap::new(),
        }
    }

    pub fn target(&self) -> Target {
        self.target.expect("TypeTable 必须带目标")
    }

    pub fn len(&self) -> usize {
        self.types.len()
    }

    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }

    pub fn data(&self, id: TyId) -> &TyData {
        &self.types[id.0 as usize]
    }

    /// 登记一个类型（同样的结构只存一份）。
    pub fn intern(&mut self, data: TyData) -> TyId {
        if let Some(existing) = self.interner.get(&data) {
            return *existing;
        }
        let id = TyId(self.types.len() as u32);
        self.types.push(data.clone());
        self.interner.insert(data, id);
        id
    }

    // ---- 常用构造 ----

    pub fn i8(&mut self) -> TyId {
        self.intern(TyData::Int {
            signed: true,
            bits: 8,
        })
    }
    pub fn i16(&mut self) -> TyId {
        self.intern(TyData::Int {
            signed: true,
            bits: 16,
        })
    }
    pub fn i32(&mut self) -> TyId {
        self.intern(TyData::Int {
            signed: true,
            bits: 32,
        })
    }
    pub fn i64(&mut self) -> TyId {
        self.intern(TyData::Int {
            signed: true,
            bits: 64,
        })
    }
    pub fn u8(&mut self) -> TyId {
        self.intern(TyData::Int {
            signed: false,
            bits: 8,
        })
    }
    pub fn u32(&mut self) -> TyId {
        self.intern(TyData::Int {
            signed: false,
            bits: 32,
        })
    }
    pub fn u64(&mut self) -> TyId {
        self.intern(TyData::Int {
            signed: false,
            bits: 64,
        })
    }
    pub fn isize(&mut self) -> TyId {
        let bits = self.target().pointer_bits;
        self.intern(TyData::Int { signed: true, bits })
    }
    pub fn usize(&mut self) -> TyId {
        let bits = self.target().pointer_bits;
        self.intern(TyData::Int {
            signed: false,
            bits,
        })
    }
    pub fn f32(&mut self) -> TyId {
        self.intern(TyData::Float { bits: 32 })
    }
    pub fn f64(&mut self) -> TyId {
        self.intern(TyData::Float { bits: 64 })
    }
    pub fn bool(&mut self) -> TyId {
        self.intern(TyData::Bool)
    }
    pub fn char(&mut self) -> TyId {
        self.intern(TyData::Char)
    }
    pub fn unit(&mut self) -> TyId {
        self.intern(TyData::Unit)
    }
    pub fn never(&mut self) -> TyId {
        self.intern(TyData::Never)
    }
    pub fn ptr(&mut self, mutable: bool, inner: TyId) -> TyId {
        self.intern(TyData::Ptr { mutable, inner })
    }
    pub fn reference(&mut self, mutable: bool, inner: TyId) -> TyId {
        self.intern(TyData::Ref { mutable, inner })
    }
    pub fn array(&mut self, elem: TyId, len: u64) -> TyId {
        self.intern(TyData::Array { elem, len })
    }
    pub fn tuple(&mut self, items: Vec<TyId>) -> TyId {
        self.intern(TyData::Tuple(items))
    }

    // ---- 布局：唯一实现 ----

    /// 类型的布局（大小 + 对齐）。
    ///
    /// **这是全项目唯一的布局实现**。codegen 不许重算，必须在 MIR 里带上
    /// 这里算出来的数字。
    pub fn layout_of(&self, id: TyId) -> Layout {
        match self.data(id) {
            TyData::Int { bits, .. } => {
                let size = (*bits as u64) / 8;
                Layout {
                    size,
                    align: size.max(1),
                }
            }
            TyData::Float { bits } => {
                let size = (*bits as u64) / 8;
                Layout {
                    size,
                    align: size.max(1),
                }
            }
            TyData::Bool => Layout { size: 1, align: 1 },
            TyData::Char => Layout { size: 4, align: 4 },

            // `!` 没有值，也就没有布局；`()` 是零大小。
            // 给 0/1 是占位，调用方不应依赖（见 `is_inhabited`）。
            TyData::Never | TyData::Unit => Layout::ZERO,

            TyData::Ptr { .. } | TyData::Ref { .. } => {
                let size = self.target().pointer_bytes();
                Layout { size, align: size }
            }

            TyData::Array { elem, len } => {
                let inner = self.layout_of(*elem);
                Layout {
                    size: round_up(inner.size * len, inner.align),
                    align: inner.align,
                }
            }

            // 元组按字段顺序，各自对齐、尾部补齐（与 C struct 同规则）
            TyData::Tuple(items) => {
                let mut size = 0u64;
                let mut align = 1u64;
                for item in items {
                    let field = self.layout_of(*item);
                    size = round_up(size, field.align) + field.size;
                    align = align.max(field.align);
                }
                Layout {
                    size: round_up(size, align),
                    align,
                }
            }
        }
    }

    /// 字段/元素的字节偏移（元组与数组用）。
    pub fn field_offset(&self, id: TyId, index: usize) -> Option<u64> {
        match self.data(id) {
            TyData::Tuple(items) => {
                let mut offset = 0u64;
                for (i, item) in items.iter().enumerate() {
                    let field = self.layout_of(*item);
                    offset = round_up(offset, field.align);
                    if i == index {
                        return Some(offset);
                    }
                    offset += field.size;
                }
                None
            }
            TyData::Array { elem, len } => {
                let inner = self.layout_of(*elem);
                if (index as u64) < *len {
                    Some(inner.size * index as u64)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

// ----------------------------------------------------------------------
// 符号性（L0-3 §3.2）
// ----------------------------------------------------------------------

impl TypeTable {
    /// 整数是否有符号；非整型返回 `None`。
    ///
    /// **符号性是类型的属性**，比较/除法/右移据此选指令——
    /// Man 的"u64 用有符号指令"就是没查这张表。
    pub fn signedness(&self, id: TyId) -> Option<bool> {
        match self.data(id) {
            TyData::Int { signed, .. } => Some(*signed),
            _ => None,
        }
    }

    pub fn is_integer(&self, id: TyId) -> bool {
        matches!(self.data(id), TyData::Int { .. })
    }

    pub fn is_float(&self, id: TyId) -> bool {
        matches!(self.data(id), TyData::Float { .. })
    }

    pub fn is_numeric(&self, id: TyId) -> bool {
        self.is_integer(id) || self.is_float(id)
    }
}
