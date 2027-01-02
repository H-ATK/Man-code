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

/// GL-11a R1/R3：整数常量求值的共享纯函数（l-mir 求值器与 l-hir 数组长度解析共用）。
pub mod const_eval;

use std::collections::HashMap;

/// 23 章 SYN-2（第 150 轮）：`CriticalSection` 令牌的隐藏类型名。
///
/// 含 `$` —— 源码标识符写不出来，所以用户既不能命名它、也不能构造它；
/// 只有编译器内建 `critical_section_enter()` 能产出令牌。见 `TypeTable::critical_section`。
pub const CRITICAL_SECTION_TYPE: &str = "$CriticalSection";

/// 2027-01-03 GL-11c R13：`Cell<T>`/`RefCell<T>` 内部可变性类型（mono 后带 `$` 类型实参后缀）。
/// 两者都强制 `!Sync`（SS-7）；`Send` 仍随内部值推导。
fn is_interior_mut_cell(name: &str) -> bool {
    name == "Cell" || name == "RefCell" || name.starts_with("Cell$") || name.starts_with("RefCell$")
}

/// 2027-01-03 GL-11c R13：`ManuallyDrop<T>` 显式泄漏包装（mono 后带 `$` 类型实参后缀）。
/// 它按定义**不运行**内部值的析构，由调用者经 `into_inner` 恢复所有权或永久泄漏。
fn is_manually_drop(name: &str) -> bool {
    name == "ManuallyDrop" || name.starts_with("ManuallyDrop$")
}

/// 2027-01-03 GL-11c R13：`MaybeUninit<T>` 可能未初始化，**不运行**内部值的析构
/// （mono 后带 `$` 类型实参后缀）；与 ManuallyDrop 同样按 `needs_drop=false` 处理。
fn is_maybe_uninit(name: &str) -> bool {
    name == "MaybeUninit" || name.starts_with("MaybeUninit$")
}

/// 2027-01-03 GL-11c R13：`Arc<T>`/`ArcWeak<T>` 的 Send/Sync 特判——从注入结构
/// `Arc<T> { ptr: *mut ArcBox<T> }` → `ArcBox<T> { strong: usize, value: MaybeUninit<T> }`
/// → `MaybeUninit<T> { value: T }` 取出内部 `T`。`Rc<T>` 不特判（裸指针聚合 → !Send/!Sync）。
fn arc_inner(types: &TypeTable, id: StructId) -> Option<TyId> {
    let def = types.struct_def(id)?;
    let is_arc = def.name == "Arc"
        || def.name.starts_with("Arc$")
        || def.name == "ArcWeak"
        || def.name.starts_with("ArcWeak$");
    if !is_arc {
        return None;
    }
    let ptr_ty = def.fields.iter().find(|f| f.name == "ptr")?.ty;
    let box_ty = match types.data(ptr_ty) {
        TyData::Ptr { inner, .. } => *inner,
        _ => return None,
    };
    let box_def = match types.data(box_ty) {
        TyData::Struct(bid) => types.struct_def(*bid)?,
        _ => return None,
    };
    if box_def.name != "ArcBox" && !box_def.name.starts_with("ArcBox$") {
        return None;
    }
    let val_ty = box_def.fields.iter().find(|f| f.name == "value")?.ty;
    let mu_def = match types.data(val_ty) {
        TyData::Struct(mid) => types.struct_def(*mid)?,
        _ => return None,
    };
    if mu_def.name != "MaybeUninit" && !mu_def.name.starts_with("MaybeUninit$") {
        return None;
    }
    let inner_ty = mu_def.fields.iter().find(|f| f.name == "value")?.ty;
    Some(inner_ty)
}

// ----------------------------------------------------------------------
// 目标信息
// ----------------------------------------------------------------------

/// 目标架构（只用于**平台相关的内建**，比如 `kprint` 的 UART 端口；布局只看指针宽度）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    X86,
    Aarch64,
    Riscv,
    Arm,
    Wasm,
    Other,
}

/// 与布局相关的目标属性。
///
/// 指针宽度是**跨目标会变**的东西（L0-4 §3.2），必须显式传，不能写死 8。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub pointer_bits: u16,
    /// 平台相关内建（`kprint`）用它选实现/报错
    pub arch: Arch,
    /// 是否 `--freestanding`（`kprint` 只在裸机目标可用）
    pub freestanding: bool,
    /// C ABI `long` 的位宽：Windows x64 LLP64 = 32；LP64/ILP32 = 指针宽度。
    pub long_bits: u16,
}

impl Target {
    pub const X86_64: Target = Target {
        pointer_bits: 64,
        arch: Arch::X86,
        freestanding: false,
        long_bits: 64,
    };
    pub const AARCH64: Target = Target {
        pointer_bits: 64,
        arch: Arch::Aarch64,
        freestanding: false,
        long_bits: 64,
    };
    pub const RISCV32: Target = Target {
        pointer_bits: 32,
        arch: Arch::Riscv,
        freestanding: false,
        long_bits: 32,
    };
    pub const THUMB: Target = Target {
        pointer_bits: 32,
        arch: Arch::Arm,
        freestanding: false,
        long_bits: 32,
    };

    pub fn pointer_bytes(self) -> u64 {
        (self.pointer_bits / 8) as u64
    }
}

/// GL-08 G8-5a：平台能力投影（24 章 §4.7 `PlatformSpec`）。
///
/// 由**构建目标**决定（编译器内置 triple 能力表；源码不得声明/覆盖），
/// 用于编译期能力门：`has_os=false` 的目标 `use std` → `E-PLATFORM-STD-UNAVAILABLE`。
/// 已接 `has_os`（`use std` 门）与 `has_alloc`（分配 API 门，G8-5b：`has_alloc=false`
/// 且未注入用户分配器 → `E-PLATFORM-NO-ALLOC`；用户 `#[no_mangle] extern "C" fn malloc/free`
/// 注入由 `l-hir` 的 `user_allocator` 单独判定，不改本投影）。其余能力位对应的
/// `E-PLATFORM-NO-*` 门待 std 模块/目标收窄落地；见 24 章 §5.2。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformSpec {
    /// 有进程/文件/时间等 OS 抽象；为假时 `use std` = 编译错误。
    pub has_os: bool,
    pub has_threads: bool,
    pub has_fs: bool,
    /// 目标**自带**可用分配器（host/UEFI 真；freestanding 恒假）。v1 用户注入不改变此位，
    /// 由 `l-hir` 在 `PlatformSpec` 之上叠加判定后放行分配 API。
    pub has_alloc: bool,
    pub has_stdio: bool,
    pub has_time: bool,
}

impl PlatformSpec {
    /// host 目标（Windows/Linux/macOS 等有 OS 的 triple）：六项全真。
    pub const HOST: PlatformSpec = PlatformSpec {
        has_os: true,
        has_threads: true,
        has_fs: true,
        has_alloc: true,
        has_stdio: true,
        has_time: true,
    };
    /// freestanding / wasm32 / thumbv8m 等无 OS 目标：六项全假（无自带分配器；
    /// 用户注入 `malloc/free` 由 `l-hir` 判定）。
    pub const FREESTANDING: PlatformSpec = PlatformSpec {
        has_os: false,
        has_threads: false,
        has_fs: false,
        has_alloc: false,
        has_stdio: false,
        has_time: false,
    };
    /// UEFI：无 os/threads；fs/alloc/stdio/time 按 24 章 §5.2 为真（当前均未实现/未验收）。
    /// v1 `use std` 仍不可用（`has_os=false` → `E-PLATFORM-STD-UNAVAILABLE`）。
    pub const UEFI: PlatformSpec = PlatformSpec {
        has_os: false,
        has_threads: false,
        has_fs: true,
        has_alloc: true,
        has_stdio: true,
        has_time: true,
    };

    /// 由目标三元组与 `--freestanding` 得到能力投影（规则见 24 章 §5.2）。
    ///
    /// - 含 `uefi` → [`UEFI`](Self::UEFI)（即使带 `--freestanding`，能力仍按固件族单列）；
    /// - `--freestanding` 或 triple 含 `none` / 以 `wasm` 开头 → [`FREESTANDING`](Self::FREESTANDING)；
    /// - 其余（windows/linux/darwin 等有 OS 的 triple）→ [`HOST`](Self::HOST)。
    pub fn from_triple(triple: &str, freestanding: bool) -> PlatformSpec {
        if triple.contains("uefi") {
            return Self::UEFI;
        }
        if freestanding || triple.contains("none") || triple.starts_with("wasm") {
            return Self::FREESTANDING;
        }
        Self::HOST
    }

    /// `std` 是否可用：只要求 `has_os`（24 章 §4.7 表 / §5.2 `std` 列）。
    pub fn std_available(&self) -> bool {
        self.has_os
    }

    /// GL-08（2027-01-02）：目标包能力声明只能**更窄**（24 章 R-24.7-b；target 包 `target.toml`
    /// 的 `has_*` 键）：`Some(false)` 收窄、`None` 沿用 triple 基底；`Some(true)` 而基底为假
    /// → `Err(能力字段名)`（调用点报 `E-PLATFORM-SPEC-CONFLICT`，不把冲突静默当成可用）。
    pub fn narrow_with(self, claim: PlatformClaim) -> Result<PlatformSpec, &'static str> {
        fn one(base: bool, claim: Option<bool>, name: &'static str) -> Result<bool, &'static str> {
            match claim {
                None => Ok(base),
                Some(true) if !base => Err(name),
                Some(v) => Ok(v && base),
            }
        }
        Ok(PlatformSpec {
            has_os: one(self.has_os, claim.has_os, "has_os")?,
            has_threads: one(self.has_threads, claim.has_threads, "has_threads")?,
            has_fs: one(self.has_fs, claim.has_fs, "has_fs")?,
            has_alloc: one(self.has_alloc, claim.has_alloc, "has_alloc")?,
            has_stdio: one(self.has_stdio, claim.has_stdio, "has_stdio")?,
            has_time: one(self.has_time, claim.has_time, "has_time")?,
        })
    }
}

/// GL-08（2027-01-02）：目标包（`target.toml`）对六项能力的**收窄声明**。
/// `None` = 沿用 triple 基底；`Some(false)` = 目标包不提供该能力（收窄）；
/// `Some(true)` = 目标包要求该能力（基底没有则冲突 → `E-PLATFORM-SPEC-CONFLICT`）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlatformClaim {
    pub has_os: Option<bool>,
    pub has_threads: Option<bool>,
    pub has_fs: Option<bool>,
    pub has_alloc: Option<bool>,
    pub has_stdio: Option<bool>,
    pub has_time: Option<bool>,
}

// ----------------------------------------------------------------------
// 类型
// ----------------------------------------------------------------------

/// 类型标识：索引进 [`TypeTable`]。
///
/// `Copy` 且 4 字节——所有地方都能随手传，不需要借用类型表。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TyId(pub u32);

/// 名义类型（struct）的标识：`TyData::Struct` 里存它。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StructId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDef {
    pub name: String,
    pub ty: TyId,
    /// OQ-U-05：位域宽度（`field: u8 : N`）；`None` = 普通字段。
    /// 位域的 `ty` 是基类型（仅 `u8`/`u16`/`u32`/`u64`），值域 `0..=width` 位。
    pub bit_width: Option<u32>,
}

/// OQ-U-05：位域字段在结构体里的物理落位（`StructDef::bit_fields` 与 `fields` 等长）。
///
/// 位域没有独立地址/偏移：`field_offset` 对位域返回 `None`，`offset_of`/取址由语义层拒绝。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitFieldPos {
    /// 存储单元起始字节偏移（相对结构体起始）
    pub unit_offset: u64,
    /// 在存储单元内的 LSB 起始位
    pub bit_offset: u32,
    /// 位宽（1..=unit_bits）
    pub width: u32,
    /// 存储单元位数（= 基类型位数：8/16/32/64）
    pub unit_bits: u32,
}

/// 名义类型（enum）的标识。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnumId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantDef {
    pub name: String,
    /// 单元变体为空
    pub fields: Vec<TyId>,
}

#[derive(Clone, Debug)]
pub struct EnumDef {
    pub name: String,
    pub variants: Vec<VariantDef>,
    /// v1 布局：tag(4) + 最大变体的 payload
    pub layout: Layout,
    pub tag_offset: u64,
    pub payload_offset: u64,
    /// `#[repr(align(N))]` 覆盖（必须 ≥ 自然对齐）；`None` = 自然对齐
    pub align: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<FieldDef>,
    /// 定义时算好，之后只读——布局只有一个时刻算错的机会
    pub layout: Layout,
    /// OQ-U-05：位域落位（与 `fields` 等长；非位域为 `None`）。由布局扫描生成，唯一来源。
    pub bit_fields: Vec<Option<BitFieldPos>>,
    /// `#[repr(align(N))]` 覆盖（必须 ≥ 自然对齐）；`None` = 自然对齐
    pub align: Option<u64>,
    /// `#[repr(packed)]`：字段无填充、整体对齐 1（D57，寄存器/DMA 结构）
    pub packed: bool,
}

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
    /// `str`：字符串视图（v1 只作类型占位，尚无布局/操作）
    Str,
    /// `Format`：编译期格式描述（**没有布局**，只能传给 print/format）
    Format,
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
    /// 切片 `[T]`（L8）：`{ ptr, len }` 胖指针；v1 只经 `&[T]`/`&mut [T]` 使用。
    Slice(TyId),
    Tuple(Vec<TyId>),
    /// 名义类型：字段表在 `TypeTable::struct_def(id)`
    Struct(StructId),
    /// 名义类型：变体表在 `TypeTable::enum_def(id)`
    Enum(EnumId),
    /// 能力句柄：**不可复制、不可构造**，只有内核/引导代码能给
    Cap(TyId),
    /// 原子整数（L8b）：只有原子操作可用；布局与同宽整数一致。
    Atomic {
        bits: u16,
    },
    /// 堆上字符串（L8b-6）：`{ptr, len, cap}`，拥有堆内存，不可 Copy
    String,
    /// 堆上动态数组（L8c）：`Vec<T>` = `{ptr, len, cap}`（24/8），不可 Copy
    Vec(TyId),
    /// GL-11c 主线 R25（2026-12-19）：堆上单值 `Box<T>` = `{ ptr }`（一个机器字），拥有堆内存、不可 Copy。
    /// R25 第一刀 T 必须无析构；R26 起 T = owned（String/Vec/Box/含堆聚合）。
    Box(TyId),
    /// GL-11c 主线 R36（2026-12-19）：`HashMap<K, V>` = `{ptr, len, cap}`（24/8，同 Vec 布局），
    /// 拥有堆表、不可 Copy。第一刀仅 `HashMap<i64, i64>`（键/值必须 `i64`；其他键值/迭代/Entry 后续轮）。
    HashMap {
        key: TyId,
        value: TyId,
    },
    /// GAP-07 主线 R27（2026-12-19）：`UserPtr<T>` = 用户地址（一个机器字，Copy）；内核侧**不能直接解引用/索引**，
    /// 只能构造（`user_ptr_from`）/取回地址（`user_ptr_addr`）；校验与 copy_in/out、页表/撤销后续轮。
    UserPtr(TyId),
    /// GAP-07 主线 R27：`UserSlice<T>` = `{ ptr, len }`（用户态切片句柄，Copy）；不能直接索引/遍历，
    /// 只有内建 `.len` 与 `user_slice_from(addr, len)`；copy_in/out 后续轮。
    UserSlice(TyId),
    /// 函数指针（L9a）：参数/返回类型已解析成 TyId
    Fn {
        params: Vec<TyId>,
        ret: TyId,
        is_unsafe: bool,
    },
    /// D67：`dyn Trait` trait object —— 胖指针 `{ data, vtable }`。
    /// `trait_id` 是 HIR 的 trait 索引（对类型表不透明，只用于类型同一性）。
    TraitObject {
        trait_id: u32,
    },
    /// D67 S3：捕获闭包的值类型 `{ code: ptr, env: Env }`。
    /// 闭包类型不可命名（只能局部使用或转 `&dyn Fn`）；`env` 是捕获项组成的 tuple。
    Closure {
        params: Vec<TyId>,
        ret: TyId,
        env: TyId,
    },
    /// D67 S3c：`dyn Fn(A) -> R` 可调用 trait object —— 胖指针 `{ data, vtable }`。
    /// vtable 只有一个槽：把 `data`（闭包值地址）转发给闭包 code 的 thunk。
    DynFnObject {
        params: Vec<TyId>,
        ret: TyId,
    },
    /// `Volatile<T>`（D57）：布局与 T 相同；load/store 必须带 volatile，不许优化
    Volatile(TyId),
    /// `Mmio<T>`（D57）：同 `Volatile<T>`，语义上是硬件寄存器
    Mmio(TyId),
    /// `Shared<T>`（23 章 SYN-3，第 152 轮）：跨上下文共享单元；**只能凭 `CriticalSection`
    /// 令牌访问**（`shared_read`/`shared_write` 的第二个参数必须是 `&CriticalSection`）。
    /// 布局与 `T` 相同；非 Copy；Send/Sync 都要求 `T: Send`（访问由令牌/锁保护）；
    /// v1 只允许标量 `T`（由 checker 在构造/访问时限制）。
    Shared(TyId),
    /// GL-04c M1（task-147）：`SpinLock<T>` 最小自旋锁（隐藏布局：锁字+payload；T 须 Copy 白名单；Sync；只能经 spin_lock/guard 访问）。
    SpinLock(TyId),
    /// GL-04c M1（task-147）：`Once<T>` 一次性初始化单元（隐藏布局：状态字+payload；T 须 Copy 白名单；Sync；once_get/call_once）。
    Once(TyId),
    /// GL-04c M1（task-147）：`SpinGuard<T>`（spin_lock 返回的 RAII guard；隐藏表示=锁地址 ptr；非 Copy；drop→release；!Send/!Sync）。
    SpinGuard(TyId),
}

/// `TyData` 的**变体标签**（无载荷），供 `ALL_KINDS` 驱动类型矩阵测试。
///
/// 硬规则 3：每个 `Ty` 变体必须有一条正例/负例矩阵；新增 `TyData` 变体时
/// `TyData::kind()` 的穷尽 match 会编译失败，必须同时把新标签加进 `TyKind::ALL`，
/// 否则 `every_tykind_has_matrix_entry` 的计数/覆盖断言会失败。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TyKind {
    Int,
    Float,
    Bool,
    Char,
    Never,
    Unit,
    Str,
    Format,
    Ptr,
    Ref,
    Array,
    Slice,
    Tuple,
    Struct,
    Enum,
    Cap,
    Atomic,
    String,
    Vec,
    Box,
    HashMap,
    UserPtr,
    UserSlice,
    Fn,
    TraitObject,
    Closure,
    DynFnObject,
    Volatile,
    Mmio,
    Shared,
    SpinLock,
    Once,
    SpinGuard,
}

impl TyKind {
    /// 全部 `TyData` 变体（顺序与 `TyData` 声明顺序一致；新增变体必须加进来）。
    pub const ALL: &'static [TyKind] = &[
        TyKind::Int,
        TyKind::Float,
        TyKind::Bool,
        TyKind::Char,
        TyKind::Never,
        TyKind::Unit,
        TyKind::Str,
        TyKind::Format,
        TyKind::Ptr,
        TyKind::Ref,
        TyKind::Array,
        TyKind::Slice,
        TyKind::Tuple,
        TyKind::Struct,
        TyKind::Enum,
        TyKind::Cap,
        TyKind::Atomic,
        TyKind::String,
        TyKind::Vec,
        TyKind::Box,
        TyKind::HashMap,
        TyKind::UserPtr,
        TyKind::UserSlice,
        TyKind::Fn,
        TyKind::TraitObject,
        TyKind::Closure,
        TyKind::DynFnObject,
        TyKind::Volatile,
        TyKind::Mmio,
        TyKind::Shared,
        TyKind::SpinLock,
        TyKind::Once,
        TyKind::SpinGuard,
    ];
}

impl TyData {
    /// 这个值属于哪个 `TyData` 变体（穷尽 match；新增变体不更新会编译失败）。
    pub fn kind(&self) -> TyKind {
        match self {
            TyData::Int { .. } => TyKind::Int,
            TyData::Float { .. } => TyKind::Float,
            TyData::Bool => TyKind::Bool,
            TyData::Char => TyKind::Char,
            TyData::Never => TyKind::Never,
            TyData::Unit => TyKind::Unit,
            TyData::Str => TyKind::Str,
            TyData::Format => TyKind::Format,
            TyData::Ptr { .. } => TyKind::Ptr,
            TyData::Ref { .. } => TyKind::Ref,
            TyData::Array { .. } => TyKind::Array,
            TyData::Slice(_) => TyKind::Slice,
            TyData::Tuple(_) => TyKind::Tuple,
            TyData::Struct(_) => TyKind::Struct,
            TyData::Enum(_) => TyKind::Enum,
            TyData::Cap(_) => TyKind::Cap,
            TyData::Atomic { .. } => TyKind::Atomic,
            TyData::String => TyKind::String,
            TyData::Vec(_) => TyKind::Vec,
            TyData::Box(_) => TyKind::Box,
            TyData::HashMap { .. } => TyKind::HashMap,
            TyData::UserPtr(_) => TyKind::UserPtr,
            TyData::UserSlice(_) => TyKind::UserSlice,
            TyData::Fn { .. } => TyKind::Fn,
            TyData::TraitObject { .. } => TyKind::TraitObject,
            TyData::Closure { .. } => TyKind::Closure,
            TyData::DynFnObject { .. } => TyKind::DynFnObject,
            TyData::Volatile(_) => TyKind::Volatile,
            TyData::Mmio(_) => TyKind::Mmio,
            TyData::Shared(_) => TyKind::Shared,
            TyData::SpinLock(_) => TyKind::SpinLock,
            TyData::Once(_) => TyKind::Once,
            TyData::SpinGuard(_) => TyKind::SpinGuard,
        }
    }

    /// 全部 `TyKind`（= `TyKind::ALL` 的别名；测试矩阵用）。
    pub const ALL_KINDS: &'static [TyKind] = TyKind::ALL;

    /// GL-04a（D68）：这个类型按值销毁时**需要跑析构**吗？
    ///
    /// 只有拥有堆/资源的类型需要：`String`/`Vec<T>`；聚合类型只要有一个字段需要就整体需要。
    /// 指针/标量/引用/`Cap`/`Mmio` **不需要**（`Cap` 的撤销是显式协议，不是普通析构）。
    pub fn needs_drop(&self, table: &TypeTable) -> bool {
        match self {
            TyData::String | TyData::Vec(_) | TyData::Box(_) | TyData::HashMap { .. } => true,
            // 23 章 SYN-3（第 152 轮）：`Shared<T>` 本身不拥有堆资源（析构 glue 是空操作），
            // 但**必须按非 Copy 值 move 追踪**（搬走/再用由 move 检查拒绝）；`needs_drop=true`
            // 正是 move 检查的判据（`let b = a` 对 owned 值按 move 处理）。
            TyData::Shared(_) => true,
            // GL-04c M1：SpinLock<T>/Once<T> 同为共享单元（非 Copy、move 追踪；析构 glue 空操作）
            TyData::SpinLock(_) | TyData::Once(_) => true,
            // GL-04c M1：SpinGuard<T> drop 时 release（needs_drop=true 保证 Drop/glue；glue 特判）
            TyData::SpinGuard(_) => true,
            // 22 章 GAP-07（第 157 轮）：`Cap<T>` 同样**不拥有堆资源**（析构 glue 空操作），
            // 但必须按非 Copy 值做 move 追踪：否则 `[cap, cap]`、`take(cap); take(cap)`、
            // 含 Cap 结构体的 `let h2 = h; let h3 = h` 会复制能力（对抗性负例要求全拒）。
            TyData::Cap(_) => true,
            // GAP-03 新批 R5：捕获闭包 env 里可能有 owned 值（String/Vec/Box/聚合）→ 需要析构/Drop glue
            // （drop glue 只析构 env 字段；code 是函数指针）。Copy 捕获闭包 env 全 Copy → false，不改变旧语义。
            TyData::Closure { env, .. } => table.data(*env).needs_drop(table),
            TyData::Array { elem, .. } => table.data(*elem).needs_drop(table),
            TyData::Tuple(items) => items.iter().any(|t| table.data(*t).needs_drop(table)),
            TyData::Struct(id) => table
                .struct_def(*id)
                .map(|def| {
                    if is_manually_drop(&def.name) || is_maybe_uninit(&def.name) {
                        return false;
                    }
                    // 23 章 SYN-2：`CriticalSection` 令牌析构必须恢复先前的 IF（见 codegen drop glue）
                    def.name == CRITICAL_SECTION_TYPE
                        || def.name == "std::alloc::Region"
                        || def.name == "std::alloc::Pool"
                        || def.name == "std::fs::File"
                        || def.name == "std::sync::MutexGuard"
                        || table.drop_structs.contains(&id.0)
                        || def
                            .fields
                            .iter()
                            .any(|f| table.data(f.ty).needs_drop(table))
                })
                .unwrap_or(false),
            // GAP-03 主线 R31：含堆载荷的 enum 需要析构 / move 追踪（任一变体任一字段 needs_drop
            // → 整体 true）；纯数据 enum 仍 false（R17/R18/R22/R25 的纯数据枚举 / `Box<Msg>` 复制语义不变）。
            TyData::Enum(id) => table
                .enum_def(*id)
                .map(|def| {
                    table.drop_enums.contains(&id.0)
                        || def
                            .variants
                            .iter()
                            .any(|v| v.fields.iter().any(|t| table.data(*t).needs_drop(table)))
                })
                .unwrap_or(false),
            // 其它（标量/指针/引用/trait 对象/能力/设备）目前按值销毁不需要动作；
            // 闭包捕获 owned 自新批 R5 起走上面的 `Closure { env }` 分支（move 进 env + env 析构）。
            TyData::Int { .. }
            | TyData::Float { .. }
            | TyData::Bool
            | TyData::Char
            | TyData::Unit
            | TyData::Never
            | TyData::Str
            | TyData::Format
            | TyData::Ptr { .. }
            | TyData::Ref { .. }
            | TyData::Slice(_)
            | TyData::UserPtr(_)
            | TyData::UserSlice(_)
            | TyData::Fn { .. }
            | TyData::DynFnObject { .. }
            | TyData::TraitObject { .. }
            | TyData::Atomic { .. }
            | TyData::Volatile(_)
            | TyData::Mmio(_) => false,
        }
    }

    pub fn is_copy(&self, table: &TypeTable) -> bool {
        match self {
            TyData::Int { .. } | TyData::Float { .. } | TyData::Bool | TyData::Char => true,
            TyData::Ptr { .. }
            | TyData::Ref { .. }
            | TyData::Slice(_)
            | TyData::UserPtr(_)
            | TyData::UserSlice(_)
            | TyData::Fn { .. }
            | TyData::TraitObject { .. } => true,
            // 闭包可复制 ⇔ env（捕获项）全部可复制
            TyData::Closure { env, .. } => table.data(*env).is_copy(table),
            // `dyn Fn` 是胖指针，可复制
            TyData::DynFnObject { .. } => true,
            // 包装类型按内层判 Copy（布局透明）
            TyData::Volatile(inner) | TyData::Mmio(inner) => table.data(*inner).is_copy(table),
            // String / Vec / Box / HashMap 拥有堆内存：不是 Copy
            TyData::String | TyData::Vec(_) | TyData::Box(_) | TyData::HashMap { .. } => false,
            // 23 章 SYN-3（第 152 轮）：`Shared<T>` 是共享单元，复制会凭空多出一份别名 → 非 Copy
            TyData::Shared(_) => false,
            TyData::SpinLock(_) | TyData::Once(_) => false,
            // GL-04c M1：guard 非 Copy（复制=双 release/绕过 RAII）
            TyData::SpinGuard(_) => false,
            // 原子不是 Copy（有内部可变性；复制会掩盖别名语义）
            TyData::Atomic { .. } => false,
            // `Format` 不是普通值，谈不上 Copy；`str` v1 还没有布局
            TyData::Str | TyData::Format => true,
            TyData::Array { elem, .. } => table.data(*elem).is_copy(table),
            TyData::Tuple(items) => items.iter().all(|t| table.data(*t).is_copy(table)),
            TyData::Struct(id) => table
                .struct_def(*id)
                .map(|def| {
                    // 23 章 SYN-2：临界区令牌**非 Copy**（复制令牌 = 多次恢复 IF / 跨作用域逃逸）
                    def.name != CRITICAL_SECTION_TYPE
                        && def.name != "std::alloc::Region"
                        && def.name != "std::alloc::Pool"
                        && def.name != "std::fs::File"
                        && def.name != "std::sync::MutexGuard"
                        && !is_interior_mut_cell(&def.name)
                        && !table.drop_structs.contains(&id.0)
                        && def.fields.iter().all(|f| table.data(f.ty).is_copy(table))
                })
                .unwrap_or(false),
            // 枚举含 tag，整体不是 Copy（避免复制时丢变体信息）
            TyData::Enum(_) => false,
            // 能力**永远不是 Copy**：复制能力等于伪造权限
            TyData::Cap(_) => false,
            TyData::Never | TyData::Unit => true,
        }
    }

    /// 23 章 §4.4 / §5.2（GL-04c 第 1 步）：`T: Send` = `T` 的值可安全**转移**到另一上下文。
    ///
    /// 自动推导（SS-2）：`struct`/`enum`/数组/元组看**所有**字段；引用按 SS-3；
    /// 裸指针/`Cap`/闭包/`dyn`/`TraitObject` 默认**不是** `Send`（SS-4/SS-5/SS-8）；
    /// `Mmio`/`Volatile` 是 `Send`（SS-6/SS-7）；`AtomicU32/U64` 是 `Send+Sync`（SS-7）。
    /// 递归类型（经引用成环）按 coinductive 处理：环上先假设成立，再看其它字段。
    pub fn is_send(&self, table: &TypeTable) -> bool {
        self.send_sync(table, true, &mut Vec::new())
    }

    /// 23 章 §4.4 / §5.2：`T: Sync` = `&T` 可安全**共享**给另一上下文。
    ///
    /// `Mmio`/`Volatile` **不是** `Sync`（SS-6/SS-7）；`AtomicU32/U64` 是 `Sync`（SS-7）。
    pub fn is_sync(&self, table: &TypeTable) -> bool {
        self.send_sync(table, false, &mut Vec::new())
    }

    /// `is_send`/`is_sync` 的共同实现；`want_send=true` 求 `Send`，否则求 `Sync`。
    ///
    /// 环检测：只用名义类型（struct/enum）的 id 做栈——环必须经名义类型；
    /// 裸指针直接返回 `false`，不会递归。
    fn send_sync(&self, table: &TypeTable, want_send: bool, stack: &mut Vec<(u8, u32)>) -> bool {
        match self {
            // 标量与无资源值：恒 Send + Sync
            TyData::Int { .. }
            | TyData::Float { .. }
            | TyData::Bool
            | TyData::Char
            | TyData::Unit
            | TyData::Never => true,
            // `str` 是不可变字节视图；`Format` 不是可共享的运行期值
            TyData::Str => true,
            TyData::Format => false,
            // SS-4：裸指针既非 Send 也非 Sync（跨上下文传裸指针必须 unsafe）
            TyData::Ptr { .. } => false,
            // GAP-07 R27：用户地址句柄同裸指针——跨上下文传递需显式协议（非 Send/非 Sync）
            TyData::UserPtr(_) | TyData::UserSlice(_) => false,
            // SS-5：Cap 绑定授权上下文
            TyData::Cap(_) => false,
            // SS-7：原子是安全共享的唯一安全基元
            TyData::Atomic { .. } => true,
            // SS-6：Mmio 可转移所有权（Send），不可共享（非 Sync）
            TyData::Mmio(_) => want_send,
            // SS-7：Volatile<T> 的 Send 随 T，恒非 Sync
            TyData::Volatile(inner) => {
                want_send && table.data(*inner).send_sync(table, true, stack)
            }
            // 23 章 SYN-3/§5.2（第 152 轮）：`Shared<T>` 的 Send 与 Sync 都要求 `T: Send`
            // （跨上下文访问由 `CriticalSection` 令牌/锁保护，T 本身不必 Sync）。
            TyData::Shared(inner) => table.data(*inner).send_sync(table, true, stack),
            // GL-04c M1：SpinLock<T>/Once<T> Send+Sync（与 Shared 同：T 须 Send；内部由原子/Payload 白名单约束）
            // GL-04c M1：guard 绑上下文（SL-4）→ 非 Send、非 Sync
            TyData::SpinGuard(_) => false,
            TyData::SpinLock(inner) | TyData::Once(inner) => {
                table.data(*inner).send_sync(table, true, stack)
            }
            // SS-3：&T Send ⇔ T Sync；&T Sync ⇔ T Sync；
            //       &mut T Send ⇔ T Send；&mut T Sync ⇔ T Sync
            TyData::Ref { mutable, inner } => {
                table
                    .data(*inner)
                    .send_sync(table, *mutable && want_send, stack)
            }
            // 数组/元组/切片/容器：每个元素都要满足（SS-2）
            TyData::Array { elem, .. }
            | TyData::Slice(elem)
            | TyData::Vec(elem)
            | TyData::Box(elem) => table.data(*elem).send_sync(table, want_send, stack),
            TyData::HashMap { key, value } => {
                table.data(*key).send_sync(table, want_send, stack)
                    && table.data(*value).send_sync(table, want_send, stack)
            }
            TyData::Tuple(items) => items
                .iter()
                .all(|t| table.data(*t).send_sync(table, want_send, stack)),
            // 名义类型：所有字段 / 所有变体载荷（SS-2）；环上先假设成立（coinductive）
            TyData::Struct(id) => {
                let key = (0u8, id.0);
                if stack.contains(&key) {
                    return true;
                }
                stack.push(key);
                let ok = table
                    .struct_def(*id)
                    .map(|def| {
                        // 2027-01-03 GL-11c R13：`Arc<T>` 的 Send/Sync ⇔ T: Send + Sync（原子计数共享堆块）。
                        if let Some(inner) = arc_inner(table, *id) {
                            return table.data(inner).send_sync(table, true, stack)
                                && table.data(inner).send_sync(table, false, stack);
                        }
                        // 23 章 SYN-2：临界区令牌非 Send 非 Sync（绑定核/上下文；不能跨上下文传）
                        def.name != CRITICAL_SECTION_TYPE
                            && def.name != "std::sync::MutexGuard"
                            && (want_send || !is_interior_mut_cell(&def.name))
                            && def
                                .fields
                                .iter()
                                .all(|f| table.data(f.ty).send_sync(table, want_send, stack))
                    })
                    .unwrap_or(false);
                stack.pop();
                ok
            }
            TyData::Enum(id) => {
                let key = (1u8, id.0);
                if stack.contains(&key) {
                    return true;
                }
                stack.push(key);
                let ok = table
                    .enum_def(*id)
                    .map(|def| {
                        def.variants.iter().all(|v| {
                            v.fields
                                .iter()
                                .all(|t| table.data(*t).send_sync(table, want_send, stack))
                        })
                    })
                    .unwrap_or(false);
                stack.pop();
                ok
            }
            // String 拥有独立缓冲：Send + Sync
            TyData::String => true,
            // SS-8：无捕获函数指针 Send + Sync；闭包 / dyn Trait / dyn Fn 默认都不自动
            TyData::Fn { .. } => true,
            TyData::Closure { .. } | TyData::TraitObject { .. } | TyData::DynFnObject { .. } => {
                false
            }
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

/// OQ-U-05：`scan_struct_fields` 的结果（布局 + 位域落位 + 普通字段偏移）。
struct StructScan {
    layout: Layout,
    bit_fields: Vec<Option<BitFieldPos>>,
    /// 普通字段的字节偏移（位域字段为 `None`：位域没有独立地址/偏移）。
    offsets: Vec<Option<u64>>,
}

// ----------------------------------------------------------------------
// 类型表
// ----------------------------------------------------------------------

#[derive(Default)]
pub struct TypeTable {
    target: Option<Target>,
    types: Vec<TyData>,
    interner: HashMap<TyData, TyId>,
    structs: Vec<StructDef>,
    enums: Vec<EnumDef>,
    /// D67：trait 索引 → 名字（只用于 `dyn Trait` 的显示/诊断）
    trait_names: HashMap<u32, String>,
    /// 2027-01-02 GL-04a（D68-R8）：有用户 `impl Drop` 的 struct/enum 索引——
    /// 这类类型非 Copy、needs_drop=true（作用域末/显式 drop 调用户 `drop(&mut self)`）。
    drop_structs: std::collections::HashSet<u32>,
    drop_enums: std::collections::HashSet<u32>,
}

impl TypeTable {
    pub fn new(target: Target) -> Self {
        Self {
            target: Some(target),
            types: Vec::new(),
            interner: HashMap::new(),
            structs: Vec::new(),
            enums: Vec::new(),
            trait_names: HashMap::new(),
            drop_structs: std::collections::HashSet::new(),
            drop_enums: std::collections::HashSet::new(),
        }
    }

    /// 2027-01-02 GL-04a（D68-R8）：标记类型有用户 `Drop` 实现。
    pub fn mark_user_drop(&mut self, ty: TyId) {
        let kind = match self.data(ty) {
            TyData::Struct(id) => Some((true, id.0)),
            TyData::Enum(id) => Some((false, id.0)),
            _ => None,
        };
        if let Some((is_struct, id)) = kind {
            if is_struct {
                self.drop_structs.insert(id);
            } else {
                self.drop_enums.insert(id);
            }
        }
    }

    /// 2027-01-02 GL-04a：该类型（本身）是否有用户 `Drop` 实现。
    pub fn has_user_drop(&self, ty: TyId) -> bool {
        match self.data(ty) {
            TyData::Struct(id) => self.drop_structs.contains(&id.0),
            TyData::Enum(id) => self.drop_enums.contains(&id.0),
            _ => false,
        }
    }

    /// D67：登记 trait 名字（`dyn Trait` 显示用）
    pub fn set_trait_name(&mut self, trait_id: u32, name: &str) {
        self.trait_names.insert(trait_id, name.to_string());
    }

    pub fn trait_name(&self, trait_id: u32) -> Option<&str> {
        self.trait_names.get(&trait_id).map(|s| s.as_str())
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

    /// 23 章 SYN-2/SYN-3（第 153 轮）：类型里是否含 `CriticalSection` 令牌。
    ///
    /// 递归到数组/`Vec`/`Cap`/`Volatile`/`Mmio`/`Shared`/引用/元组/结构体字段/枚举载荷；
    /// 递归过深按"含令牌"保守处理（拒绝未初始化声明/static 令牌比放过伪造安全）。
    /// 用途：① 禁止 `static`/`static mut` 令牌（伪造/永久关中断）；② 禁止未初始化的
    /// 令牌局部（`let cs: CriticalSection` 的 `&cs` 会绕过 `Shared<T>` 的令牌门控）。
    pub fn contains_critical_section(&self, ty: TyId) -> bool {
        fn go(types: &TypeTable, ty: TyId, depth: u32) -> bool {
            if depth > 8 {
                return true;
            }
            match types.data(ty) {
                TyData::Struct(id) => types
                    .struct_def(*id)
                    .map(|def| {
                        def.name == CRITICAL_SECTION_TYPE
                            || def.fields.iter().any(|f| go(types, f.ty, depth + 1))
                    })
                    .unwrap_or(false),
                TyData::Enum(id) => types
                    .enum_def(*id)
                    .map(|def| {
                        def.variants
                            .iter()
                            .any(|v| v.fields.iter().any(|t| go(types, *t, depth + 1)))
                    })
                    .unwrap_or(false),
                TyData::Array { elem, .. }
                | TyData::Vec(elem)
                | TyData::Box(elem)
                | TyData::Cap(elem)
                | TyData::Shared(elem)
                | TyData::Volatile(elem)
                | TyData::Mmio(elem) => go(types, *elem, depth + 1),
                TyData::HashMap { key, value } => {
                    go(types, *key, depth + 1) || go(types, *value, depth + 1)
                }
                TyData::Ref { inner, .. } => go(types, *inner, depth + 1),
                TyData::Tuple(items) => items.iter().any(|t| go(types, *t, depth + 1)),
                _ => false,
            }
        }
        go(self, ty, 0)
    }

    /// 22 章 GAP-07（第 157 轮）：类型里是否含 `Cap<T>` 能力（递归到数组/`Vec`/引用/
    /// 元组/包装/结构体字段/枚举载荷；递归过深按"含能力"保守处理）。
    ///
    /// 用途：① 禁止未初始化的能力局部（`let c: Cap<Mmio<u32>>` 的 `&c` 就是伪造能力）；
    /// ② 禁止把能力放进 `static`/`static mut`/`const`（无法构造、只能伪造/零初始化）。
    pub fn contains_cap(&self, ty: TyId) -> bool {
        fn go(types: &TypeTable, ty: TyId, depth: u32) -> bool {
            if depth > 8 {
                return true;
            }
            match types.data(ty) {
                TyData::Cap(_) => true,
                TyData::Struct(id) => types
                    .struct_def(*id)
                    .map(|def| def.fields.iter().any(|f| go(types, f.ty, depth + 1)))
                    .unwrap_or(false),
                TyData::Enum(id) => types
                    .enum_def(*id)
                    .map(|def| {
                        def.variants
                            .iter()
                            .any(|v| v.fields.iter().any(|t| go(types, *t, depth + 1)))
                    })
                    .unwrap_or(false),
                TyData::Array { elem, .. }
                | TyData::Vec(elem)
                | TyData::Box(elem)
                | TyData::Volatile(elem)
                | TyData::Mmio(elem)
                | TyData::Shared(elem) => go(types, *elem, depth + 1),
                TyData::HashMap { key, value } => {
                    go(types, *key, depth + 1) || go(types, *value, depth + 1)
                }
                TyData::Ref { inner, .. } => go(types, *inner, depth + 1),
                TyData::Tuple(items) => items.iter().any(|t| go(types, *t, depth + 1)),
                _ => false,
            }
        }
        go(self, ty, 0)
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
    pub fn u16(&mut self) -> TyId {
        self.intern(TyData::Int {
            signed: false,
            bits: 16,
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
    pub fn str_ty(&mut self) -> TyId {
        self.intern(TyData::Str)
    }
    pub fn format_ty(&mut self) -> TyId {
        self.intern(TyData::Format)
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
    /// GAP-03 新批 R17：查**已登记**的 `&T`/`&mut T`（不新建类型；降级期 TypeTable 只读）。
    /// 用于 for-each 借用遍历：checker 已为循环变量登记 `&T`/`&mut T`，lower 直接取用。
    pub fn existing_reference(&self, mutable: bool, inner: TyId) -> Option<TyId> {
        self.interner.get(&TyData::Ref { mutable, inner }).copied()
    }
    /// 2027-01-01 GL-11c：查**已登记**的 `Vec<T>`（不新建；降级期 TypeTable 只读）。
    /// 用于 `for (k, v) in m` 快照：checker 已登记 `Vec<(i64, i64)>`，lower 直接取用。
    pub fn existing_vec(&self, elem: TyId) -> Option<TyId> {
        self.interner.get(&TyData::Vec(elem)).copied()
    }
    /// 2027-01-01 GL-11c：查**已登记**的元组类型（不新建；降级期 TypeTable 只读）。
    pub fn existing_tuple(&self, items: &[TyId]) -> Option<TyId> {
        self.interner.get(&TyData::Tuple(items.to_vec())).copied()
    }
    pub fn array(&mut self, elem: TyId, len: u64) -> TyId {
        self.intern(TyData::Array { elem, len })
    }
    /// `[T]`（L8）：胖指针切片。v1 只经 `&[T]`/`&mut [T]` 使用。
    pub fn slice(&mut self, elem: TyId) -> TyId {
        self.intern(TyData::Slice(elem))
    }
    /// 原子整数（L8b）：只有原子操作可用；布局与同宽整数一致。
    /// 堆上字符串（L8b-6）。
    /// `Vec<T>`（L8c）：堆上动态数组 {ptr, len, cap}。
    pub fn vec_ty(&mut self, elem: TyId) -> TyId {
        self.intern(TyData::Vec(elem))
    }

    /// `Box<T>`（GL-11c 主线 R25）：堆上单值 {ptr}。
    pub fn box_ty(&mut self, elem: TyId) -> TyId {
        self.intern(TyData::Box(elem))
    }

    /// `HashMap<K, V>`（GL-11c 主线 R36）：堆上哈希表 {ptr, len, cap}；第一刀仅 i64 键值。
    pub fn hashmap_ty(&mut self, key: TyId, value: TyId) -> TyId {
        self.intern(TyData::HashMap { key, value })
    }

    /// `UserPtr<T>`（GAP-07 主线 R27）：用户地址句柄（Copy，不可直接解引用）。
    pub fn user_ptr_ty(&mut self, elem: TyId) -> TyId {
        self.intern(TyData::UserPtr(elem))
    }

    /// `UserSlice<T>`（GAP-07 主线 R27）：用户切片句柄 {ptr,len}（Copy，不可直接索引）。
    pub fn user_slice_ty(&mut self, elem: TyId) -> TyId {
        self.intern(TyData::UserSlice(elem))
    }

    /// `Volatile<T>`（D57）。
    pub fn volatile_ty(&mut self, inner: TyId) -> TyId {
        self.intern(TyData::Volatile(inner))
    }

    /// `Mmio<T>`（D57）。
    pub fn mmio_ty(&mut self, inner: TyId) -> TyId {
        self.intern(TyData::Mmio(inner))
    }

    /// `Shared<T>`（23 章 SYN-3，第 152 轮）。
    pub fn shared_ty(&mut self, inner: TyId) -> TyId {
        self.intern(TyData::Shared(inner))
    }

    /// `SpinLock<T>`（GL-04c M1；隐藏布局）。
    pub fn spinlock_ty(&mut self, inner: TyId) -> TyId {
        self.intern(TyData::SpinLock(inner))
    }

    /// `Once<T>`（GL-04c M1；隐藏布局）。
    pub fn once_ty(&mut self, inner: TyId) -> TyId {
        self.intern(TyData::Once(inner))
    }

    /// `SpinGuard<T>`（GL-04c M1；隐藏表示=锁地址 ptr）。
    pub fn spinguard_ty(&mut self, inner: TyId) -> TyId {
        self.intern(TyData::SpinGuard(inner))
    }

    /// 函数指针（L9a）。
    pub fn fn_ty(&mut self, params: Vec<TyId>, ret: TyId) -> TyId {
        self.intern(TyData::Fn {
            params,
            ret,
            is_unsafe: false,
        })
    }

    /// 2027-01-03 GL-11c R12：`unsafe fn(...) -> R` 函数指针类型。
    pub fn unsafe_fn_ty(&mut self, params: Vec<TyId>, ret: TyId) -> TyId {
        self.intern(TyData::Fn {
            params,
            ret,
            is_unsafe: true,
        })
    }

    /// D67：`dyn Trait`（trait object）类型；`trait_id` 是类型同一性标记 + 名字登记。
    pub fn trait_object(&mut self, trait_id: u32, name: &str) -> TyId {
        self.set_trait_name(trait_id, name);
        self.intern(TyData::TraitObject { trait_id })
    }

    /// D67 S3：捕获闭包值类型 `{ code, env }`。
    pub fn closure(&mut self, params: Vec<TyId>, ret: TyId, env: TyId) -> TyId {
        self.intern(TyData::Closure { params, ret, env })
    }

    /// D67 S3c：`dyn Fn(A) -> R` 可调用 trait object 类型（`{data, vtable}` 胖指针）。
    pub fn dyn_fn_object(&mut self, params: Vec<TyId>, ret: TyId) -> TyId {
        self.intern(TyData::DynFnObject { params, ret })
    }

    pub fn string_ty(&mut self) -> TyId {
        self.intern(TyData::String)
    }

    pub fn atomic(&mut self, bits: u16) -> TyId {
        self.intern(TyData::Atomic { bits })
    }
    pub fn cap(&mut self, inner: TyId) -> TyId {
        self.intern(TyData::Cap(inner))
    }

    /// 23 章 SYN-2（第 150 轮）：`CriticalSection` 令牌的**隐藏类型** `{ flags: u64 }`。
    ///
    /// 用隐藏 struct 表示（名字含 `$`，源码标识符写不出来，也不会进 resolver 的名字表），
    /// 这样布局/字段偏移/聚合构造都能复用现有机制；它的特例只集中在
    /// `is_copy`（非 Copy）、`needs_drop`（析构恢复 IF）、`is_send`/`is_sync`（都非）
    /// 与 codegen 的 drop glue（`load flags; push flags; popfq`）。用户拿不到类型名，
    /// 只能经 `critical_section_enter()` 得到令牌，因此无法伪造。
    pub fn critical_section(&mut self) -> TyId {
        for i in 0..self.types.len() {
            if let TyData::Struct(sid) = self.data(TyId(i as u32)) {
                if self.struct_def(*sid).map(|d| d.name.as_str()) == Some(CRITICAL_SECTION_TYPE) {
                    return TyId(i as u32);
                }
            }
        }
        let flags = self.u64();
        self.define_struct(CRITICAL_SECTION_TYPE, vec![("flags".to_string(), flags)])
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
            // 这两个**没有布局**。语义层必须在它们进入 codegen 之前拦下，
            // 所以走到这里就是内部不变量被破坏——**显式 panic，不返回假尺寸**。
            TyData::Format => panic!("`Format` 没有布局：它只能传给 print/format"),
            // L8b-5：`str` = 胖指针 {ptr, len}（与 `[u8]` 同构）；`&str` 也是 16 字节。
            // R22（GAP-07 32 位布局一致性）：固定 16B/8 对齐（ptr 槽 + i64 len@8），与 LLVM 类型 `{ i8*, i64 }`
            // 一致；32 位上 ptr 占 4B、后 4B 填充。旧布局 2*ptr=8B → 与 codegen 16B typed load/store 不符
            // （结构体字段偏移/数组步长按 8B 算 → 越界/覆盖）。
            TyData::Str => Layout { size: 16, align: 8 },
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
            // L8b-6：String = { ptr, len, cap } 三个机器字
            // R36：HashMap 同布局 { ptr, len, cap }
            // R22（GAP-07 32 位布局一致性）：固定 24B/8 对齐（ptr@0（32 位 4B+4B 填充）、i64 len@8、i64 cap@16），
            // 与 LLVM 类型 `{ i8*/ptr, i64, i64 }` 一致；旧布局 3*ptr=12B（32 位）→ 与 codegen 24B typed 访问不符
            // （含 String/Vec/HashMap 字段的结构体/数组偏移错位 → 32 位运行期损坏）。
            // GL-04c M1（task-147）：SpinLock<T>/Once<T> 隐藏布局 = 8B 头（锁字/状态字；i32+填充）+ payload T（偏移 8）
            TyData::SpinLock(inner) | TyData::Once(inner) => {
                let p = self.layout_of(*inner);
                let align = 8u64.max(p.align);
                let size = (8 + p.size).div_ceil(align) * align;
                Layout { size, align }
            }
            // GL-04c M1：SpinGuard<T> 隐藏表示 = 锁地址（ptr 宽）
            TyData::SpinGuard(_) => Layout {
                size: self.target().pointer_bytes(),
                align: self.target().pointer_bytes(),
            },
            TyData::String | TyData::Vec(_) | TyData::HashMap { .. } => {
                Layout { size: 24, align: 8 }
            }
            // GL-11c R25：Box<T> = { ptr } 一个机器字（堆上单值）
            TyData::Box(_) => {
                let ptr = self.target().pointer_bytes();
                Layout {
                    size: ptr,
                    align: ptr,
                }
            }
            // GAP-07 R27：UserPtr<T> = 用户地址（一个指针宽）；UserSlice<T> = { ptr, len }
            TyData::UserPtr(_) => {
                let ptr = self.target().pointer_bytes();
                Layout {
                    size: ptr,
                    align: ptr,
                }
            }
            // R22：固定 16B/8 对齐（ptr + i64 len@8），与 LLVM `{ i8*, i64 }` 一致（旧 2*ptr=8B on 32-bit）。
            TyData::UserSlice(_) => Layout { size: 16, align: 8 },
            // 原子整数：布局与同宽整数一致
            TyData::Atomic { bits } => {
                let size = (*bits as u64) / 8;
                Layout {
                    size,
                    align: size.max(1),
                }
            }
            TyData::Char => Layout { size: 4, align: 4 },

            // `!` 没有值，也就没有布局；`()` 是零大小。
            // 给 0/1 是占位，调用方不应依赖（见 `is_inhabited`）。
            TyData::Never | TyData::Unit => Layout::ZERO,

            TyData::Ptr { .. } | TyData::Fn { .. } => {
                let size = self.target().pointer_bytes();
                Layout { size, align: size }
            }
            // D67：trait object = { data ptr, vtable ptr }（2 个机器字，align = 指针）
            TyData::TraitObject { .. } => {
                let ptr = self.target().pointer_bytes();
                Layout {
                    size: 2 * ptr,
                    align: ptr,
                }
            }
            // D67 S3：闭包值 = { code: ptr, env: Env }（env 按 tuple 布局内联在后）
            TyData::Closure { env, .. } => {
                let ptr = self.target().pointer_bytes();
                let env_layout = self.layout_of(*env);
                let env_off = round_up(ptr, env_layout.align.max(1));
                let size = round_up(env_off + env_layout.size, ptr.max(env_layout.align));
                Layout {
                    size,
                    align: ptr.max(env_layout.align),
                }
            }
            // D67 S3c：`dyn Fn` 可调用 trait object = { data ptr, vtable ptr }
            TyData::DynFnObject { .. } => {
                let ptr = self.target().pointer_bytes();
                Layout {
                    size: 2 * ptr,
                    align: ptr,
                }
            } // D57：Volatile<T>/Mmio<T> 布局与 T 完全一致（不额外对齐/不额外填充）
            TyData::Volatile(inner) | TyData::Mmio(inner) | TyData::Shared(inner) => {
                self.layout_of(*inner)
            }

            // `&[T]` 是**胖指针**（ptr+len），不是普通引用：布局按 2 个指针算。
            // 这是 L8 切片语义的关键（`[T]` 本身无布局/不可按值使用）。
            TyData::Ref { inner, .. } => {
                let ptr = self.target().pointer_bytes();
                match self.data(*inner) {
                    // R22：`&[T]`/`&str` = { ptr, i64 len@8 } 固定 16B/8 对齐（与 LLVM `{ i8*, i64 }` 一致；
                    // 旧 2*ptr=8B on 32-bit → 结构体/数组里的胖引用字段错位）。
                    TyData::Slice(_) | TyData::Str => Layout { size: 16, align: 8 },
                    // D67：`&dyn Trait` / `&dyn Fn` 是 {data, vtable} 两个指针宽（32 位 8B；与 LLVM `{ ptr, ptr }` 一致）。
                    TyData::TraitObject { .. } | TyData::DynFnObject { .. } => Layout {
                        size: 2 * ptr,
                        align: ptr,
                    },
                    _ => Layout {
                        size: ptr,
                        align: ptr,
                    },
                }
            }

            // 切片是胖指针：{ptr, len}；R22 固定 16B/8 对齐（与 LLVM `{ i8*, i64 }` 一致；旧 8B on 32-bit）。
            TyData::Slice(_) => Layout { size: 16, align: 8 },

            TyData::Array { elem, len } => {
                let inner = self.layout_of(*elem);
                Layout {
                    size: round_up(inner.size * len, inner.align),
                    align: inner.align,
                }
            }

            TyData::Enum(id) => self
                .enums
                .get(id.0 as usize)
                .map(|def| def.layout)
                .unwrap_or(Layout::ZERO),

            // 能力是句柄：运行时值是 **i64**（低 16 位 slot、高位 epoch；见 emit `TyData::Cap(_) => "i64"`；
            // drop glue `load i64` / `@__man_cap_revoke(i64)`）。R22：布局固定 8B/8 对齐（旧 = 指针宽 → 32 位 4B，
            // 含 Cap 字段的结构体/数组偏移与 codegen i64 访问不符；32 位本地 Cap alloca 用 llvm i64 8B）。
            TyData::Cap(_) => Layout { size: 8, align: 8 },

            // 名义类型：定义时已经算好
            TyData::Struct(id) => self
                .structs
                .get(id.0 as usize)
                .map(|def| def.layout)
                .unwrap_or(Layout::ZERO),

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

    // ---- 名义类型 ----

    /// 定义一个 enum，返回它的 `TyId`。
    ///
    /// **v1 布局**（规划 §3.3：默认布局不承诺，但要有唯一实现）：
    ///
    /// ```text
    /// 偏移 0: tag (u32)
    /// 偏移 round_up(4, payload_align): 最大变体的 payload
    /// ```
    ///
    /// 不做 niche 优化；`Option<&T>` 的同大小保证是**语言特例**，
    /// 在类型检查层处理，不靠这里。
    pub fn define_enum(
        &mut self,
        name: impl Into<String>,
        variants: Vec<(String, Vec<TyId>)>,
    ) -> TyId {
        self.define_enum_aligned(name, variants, None)
    }

    /// 与 [`Self::define_enum`] 相同，但可带 `#[repr(align(N))]` 覆盖对齐。
    pub fn define_enum_aligned(
        &mut self,
        name: impl Into<String>,
        variants: Vec<(String, Vec<TyId>)>,
        align_override: Option<u64>,
    ) -> TyId {
        let mut max_payload = 0u64;
        let mut payload_align = 1u64;
        let mut defs = Vec::with_capacity(variants.len());

        for (variant_name, fields) in variants {
            let mut size = 0u64;
            for field in &fields {
                let field_layout = self.layout_of(*field);
                size = round_up(size, field_layout.align) + field_layout.size;
                payload_align = payload_align.max(field_layout.align);
            }
            max_payload = max_payload.max(size);
            defs.push(VariantDef {
                name: variant_name,
                fields,
            });
        }

        let payload_align = payload_align.max(1);
        let payload_offset = round_up(4, payload_align);
        let tag_align = 4u64;
        let mut align = tag_align.max(payload_align);
        if let Some(n) = align_override {
            align = align.max(n);
        }
        let size = round_up(payload_offset + max_payload, align);

        let id = EnumId(self.enums.len() as u32);
        self.enums.push(EnumDef {
            name: name.into(),
            variants: defs,
            layout: Layout { size, align },
            tag_offset: 0,
            payload_offset,
            align: align_override,
        });
        self.intern(TyData::Enum(id))
    }

    /// GL-04c M1（B14-R33）：按名字查已存在枚举的 TyId（`Option<T>` 同一性：resolver 先创建/checker 后创建复用）。
    pub fn enum_named(&mut self, name: &str) -> Option<TyId> {
        let idx = self.enums.iter().position(|e| e.name == name)?;
        Some(self.intern(TyData::Enum(EnumId(idx as u32))))
    }

    /// 2027-01-02 GL-08：按名字查已存在 struct 的 TyId（内建 `std::fs::Metadata` 同一性）。
    pub fn struct_named(&mut self, name: &str) -> Option<TyId> {
        let idx = self.structs.iter().position(|s| s.name == name)?;
        Some(self.intern(TyData::Struct(StructId(idx as u32))))
    }

    pub fn enum_def(&self, id: EnumId) -> Option<&EnumDef> {
        self.enums.get(id.0 as usize)
    }

    /// 变体名 → 下标。
    pub fn variant_index(&self, ty: TyId, name: &str) -> Option<usize> {
        let TyData::Enum(id) = self.data(ty) else {
            return None;
        };
        self.enum_def(*id)?
            .variants
            .iter()
            .position(|v| v.name == name)
    }

    /// 定义一个 struct，返回它的 `TyId`。
    ///
    /// 布局在这里算**一次**并缓存：C 规则（字段顺序不变、各自对齐、尾部补齐）。
    pub fn define_struct(&mut self, name: impl Into<String>, fields: Vec<(String, TyId)>) -> TyId {
        self.define_struct_aligned(name, fields, None)
    }

    /// 与 [`Self::define_struct`] 相同，但可带 `#[repr(align(N))]` 覆盖对齐。
    /// `N` 小于自然对齐时按自然对齐（不能降低对齐）。
    pub fn define_struct_aligned(
        &mut self,
        name: impl Into<String>,
        fields: Vec<(String, TyId)>,
        align_override: Option<u64>,
    ) -> TyId {
        self.define_struct_full(name, fields, align_override, false)
    }

    /// `#[repr(packed)]`（D57）：字段之间**没有任何填充**、整体对齐 1。
    pub fn define_struct_packed(
        &mut self,
        name: impl Into<String>,
        fields: Vec<(String, TyId)>,
    ) -> TyId {
        self.define_struct_full(name, fields, None, true)
    }

    fn define_struct_full(
        &mut self,
        name: impl Into<String>,
        fields: Vec<(String, TyId)>,
        align_override: Option<u64>,
        packed: bool,
    ) -> TyId {
        let defs: Vec<FieldDef> = fields
            .into_iter()
            .map(|(field_name, ty)| FieldDef {
                name: field_name,
                ty,
                bit_width: None,
            })
            .collect();
        // OQ-U-05：布局统一走 `scan_struct_fields`（普通字段与位域同一份扫描/唯一来源）。
        let scan = self.scan_struct_fields(&defs, packed, align_override);
        let layout = scan.layout;

        let id = StructId(self.structs.len() as u32);
        self.structs.push(StructDef {
            name: name.into(),
            fields: defs,
            layout,
            bit_fields: scan.bit_fields,
            align: align_override,
            packed,
        });
        self.intern(TyData::Struct(id))
    }

    /// OQ-U-05：结构体字段序列 → 布局 + 位域落位 + 普通字段偏移（**唯一布局扫描**）。
    ///
    /// 规则（06 章/计划 S2）：
    /// - 按字段声明顺序扫描；**同基类型**的连续位域按 LSB-first 打进同一存储单元（单元类型 = 基类型，
    ///   8/16/32/64 位）；当前单元剩余位不足 → 关单元开新单元；遇不同基类型或普通字段先关单元。
    /// - 存储单元在结构体中的位置 = 该组位域首次出现处；对齐 = 基类型自然对齐。
    /// - `#[repr(packed)]`：字段/单元之间无填充、整体对齐 1（`align_override` 若给仍按旧规则取 max）。
    /// - `#[repr(align(N))]`：整体对齐取 max(自然对齐, N)，尾部补齐。
    fn scan_struct_fields(
        &self,
        fields: &[FieldDef],
        packed: bool,
        align_override: Option<u64>,
    ) -> StructScan {
        let mut size = 0u64;
        let mut align = 1u64;
        let mut bit_fields = vec![None; fields.len()];
        let mut offsets = vec![None; fields.len()];
        // 当前打开中的存储单元：(基类型, 起始偏移, 单元位数, 已用位数)
        let mut open: Option<(TyId, u64, u32, u32)> = None;
        for (i, field) in fields.iter().enumerate() {
            if let Some(width) = field.bit_width {
                let unit = self.layout_of(field.ty);
                let unit_bits = (unit.size * 8) as u32;
                debug_assert!(
                    width >= 1 && width <= unit_bits,
                    "位域宽度越界（{width} not in 1..={unit_bits}）；应由语义层先校验"
                );
                let width = width.clamp(1, unit_bits.max(1));
                let reuse = match open {
                    Some((ty, _, bits, used)) => {
                        ty == field.ty && u64::from(used) + u64::from(width) <= u64::from(bits)
                    }
                    None => false,
                };
                if reuse {
                    let (ty, off, bits, used) = open.expect("复用单元必须已打开");
                    bit_fields[i] = Some(BitFieldPos {
                        unit_offset: off,
                        bit_offset: used,
                        width,
                        unit_bits: bits,
                    });
                    open = Some((ty, off, bits, used + width));
                } else {
                    // 关旧单元（其整单元大小在打开时已计入 `size`），按自然对齐开新单元。
                    let off = if packed {
                        size
                    } else {
                        round_up(size, unit.align.max(1))
                    };
                    if !packed {
                        align = align.max(unit.align.max(1));
                    }
                    size = off + unit.size;
                    bit_fields[i] = Some(BitFieldPos {
                        unit_offset: off,
                        bit_offset: 0,
                        width,
                        unit_bits,
                    });
                    open = Some((field.ty, off, unit_bits, width));
                }
            } else {
                // 普通字段：先关当前位域单元，再按普通字段规则落位。
                open = None;
                let fl = self.layout_of(field.ty);
                if packed {
                    offsets[i] = Some(size);
                    size += fl.size;
                } else {
                    let off = round_up(size, fl.align.max(1));
                    offsets[i] = Some(off);
                    size = off + fl.size;
                    align = align.max(fl.align.max(1));
                }
            }
        }
        if packed {
            align = 1;
        }
        if let Some(n) = align_override {
            align = align.max(n);
        }
        StructScan {
            layout: Layout {
                size: round_up(size, align),
                align,
            },
            bit_fields,
            offsets,
        }
    }

    pub fn struct_def(&self, id: StructId) -> Option<&StructDef> {
        self.structs.get(id.0 as usize)
    }

    /// 两遍类型声明用：先占位（空字段），解析完所有字段后再填。
    /// 只接受 `TyData::Struct`；递归类型由 HIR 检查负责拒绝/放行。
    pub fn fill_struct(&mut self, id: TyId, fields: Vec<(String, TyId)>) {
        self.fill_struct_bits(
            id,
            fields
                .into_iter()
                .map(|(name, ty)| (name, ty, None))
                .collect(),
        );
    }

    /// OQ-U-05：与 [`Self::fill_struct`] 相同，但每个字段可带位域宽度（`None` = 普通字段）。
    /// 宽度由语义层校验（1..=基类型位数）；布局/落位统一在 [`Self::refresh_nominal`] 里算。
    pub fn fill_struct_bits(&mut self, id: TyId, fields: Vec<(String, TyId, Option<u32>)>) {
        let TyData::Struct(sid) = *self.data(id) else {
            return;
        };
        let def = &mut self.structs[sid.0 as usize];
        def.fields = fields
            .into_iter()
            .map(|(name, ty, bit_width)| FieldDef {
                name,
                ty,
                bit_width,
            })
            .collect();
        self.refresh_nominal(id);
    }

    /// 按当前字段重算名义类型布局；返回布局是否变化。
    /// 两遍声明时字段可能先引用"还没填"的类型，所以外层要反复调用到稳定。
    pub fn refresh_nominal(&mut self, id: TyId) -> bool {
        match *self.data(id) {
            TyData::Struct(sid) => {
                let fields = self.structs[sid.0 as usize].fields.clone();
                let packed = self.structs[sid.0 as usize].packed;
                let align_override = self.structs[sid.0 as usize].align;
                let scan = self.scan_struct_fields(&fields, packed, align_override);
                let layout = scan.layout;
                let old = self.structs[sid.0 as usize].layout;
                self.structs[sid.0 as usize].layout = layout;
                self.structs[sid.0 as usize].bit_fields = scan.bit_fields;
                old != layout
            }
            TyData::Enum(eid) => {
                let variants = self.enums[eid.0 as usize].variants.clone();
                let mut max_payload = 0u64;
                let mut payload_align = 1u64;
                for v in &variants {
                    let mut size = 0u64;
                    for field in &v.fields {
                        let layout = self.layout_of(*field);
                        size = round_up(size, layout.align) + layout.size;
                        payload_align = payload_align.max(layout.align);
                    }
                    max_payload = max_payload.max(size);
                }
                let payload_align = payload_align.max(1);
                let payload_offset = round_up(4, payload_align);
                let mut align = 4u64.max(payload_align);
                if let Some(n) = self.enums[eid.0 as usize].align {
                    align = align.max(n);
                }
                let layout = Layout {
                    size: round_up(payload_offset + max_payload, align),
                    align,
                };
                let old = self.enums[eid.0 as usize].layout;
                self.enums[eid.0 as usize].layout = layout;
                self.enums[eid.0 as usize].payload_offset = payload_offset;
                old != layout
            }
            _ => false,
        }
    }

    /// 两遍声明用：先占位（空变体），解析完后再填。
    pub fn fill_enum(&mut self, id: TyId, variants: Vec<(String, Vec<TyId>)>) {
        let TyData::Enum(eid) = *self.data(id) else {
            return;
        };
        let def = &mut self.enums[eid.0 as usize];
        def.variants = variants
            .into_iter()
            .map(|(name, fields)| VariantDef { name, fields })
            .collect();
        self.refresh_nominal(id);
    }

    /// 按名字查字段：返回 (索引, 偏移, 类型)。
    ///
    /// 偏移统一走 [`Self::field_offset`]——**不在这里再算一遍**，
    /// 否则 layout 与 codegen 会各有一份字段偏移（单一布局源）。
    pub fn field_by_name(&self, ty: TyId, name: &str) -> Option<(usize, u64, TyId)> {
        let TyData::Struct(id) = self.data(ty) else {
            return None;
        };
        let def = self.struct_def(*id)?;
        let index = def.fields.iter().position(|f| f.name == name)?;
        // OQ-U-05：位域没有独立字节偏移；这里返回**存储单元起始偏移**（仅供字段类型/位域路径），
        // 独立地址语义（`offset_of`/取址/普通地点）由 `field_offset == None` 与语义层显式拒绝。
        let offset = match self.bit_field(ty, index) {
            Some(pos) => pos.unit_offset,
            None => self.field_offset(ty, index)?,
        };
        Some((index, offset, def.fields[index].ty))
    }

    /// 2027-01-01 GL-11a：`offset_of` 的字段/下标查表——**结构体按字段名、元组/固定数组按数字下标**；
    /// 返回 `(序号, 字节偏移, 字段类型)`，偏移统一走 `field_offset`（单一布局源）。结构体路径委托
    /// [`Self::field_by_name`]（含位域单元起始偏移语义，由语义层另行拒绝位域 `offset_of`）。
    pub fn offset_field_by_name(&self, ty: TyId, name: &str) -> Option<(usize, u64, TyId)> {
        if let TyData::Tuple(items) = self.data(ty) {
            let index: usize = name.parse().ok()?;
            let elem = *items.get(index)?;
            let offset = self.field_offset(ty, index)?;
            return Some((index, offset, elem));
        }
        // 2027-01-02 GL-11a：固定数组按数字下标；数组元素连续、无字段间填充（偏移 = 下标 × 元素大小）。
        if let TyData::Array { elem, len } = self.data(ty) {
            let index: usize = name.parse().ok()?;
            if (index as u64) >= *len {
                return None;
            }
            let offset = self.field_offset(ty, index)?;
            return Some((index, offset, *elem));
        }
        self.field_by_name(ty, name)
    }

    /// OQ-U-05：结构体第 `index` 个字段的位域落位；非位域/越界返回 `None`。
    pub fn bit_field(&self, ty: TyId, index: usize) -> Option<BitFieldPos> {
        let TyData::Struct(id) = self.data(ty) else {
            return None;
        };
        self.struct_def(*id)?
            .bit_fields
            .get(index)
            .copied()
            .flatten()
    }

    /// OQ-U-05：按名字查位域落位；普通字段/未知字段返回 `None`。
    pub fn bit_field_named(&self, ty: TyId, name: &str) -> Option<BitFieldPos> {
        let TyData::Struct(id) = self.data(ty) else {
            return None;
        };
        let def = self.struct_def(*id)?;
        let index = def.fields.iter().position(|f| f.name == name)?;
        def.bit_fields.get(index).copied().flatten()
    }

    /// OQ-U-05：结构体是否直接含位域字段。
    pub fn struct_has_bitfields(&self, ty: TyId) -> bool {
        let TyData::Struct(id) = self.data(ty) else {
            return false;
        };
        self.struct_def(*id)
            .map(|def| def.bit_fields.iter().any(|b| b.is_some()))
            .unwrap_or(false)
    }

    /// OQ-U-05（GL-11a）：含位域结构体的**物理成员**（按 LLVM 表示顺序：普通字段 + 每个位域存储单元
    /// 一个整型），返回 `(成员类型, 字节偏移)`。非位域结构体/非结构体返回 `None`。
    /// 常量聚合（`GlobalInit::Aggregate`）、全局初值与 `Rvalue::Aggregate` 按此列表消费物理项。
    pub fn struct_physical_members(&self, ty: TyId) -> Option<Vec<(TyId, u64)>> {
        let TyData::Struct(id) = self.data(ty) else {
            return None;
        };
        let def = self.struct_def(*id)?;
        if !def.bit_fields.iter().any(|b| b.is_some()) {
            return None;
        }
        let mut out = Vec::new();
        let mut last_unit: Option<u64> = None;
        for (i, f) in def.fields.iter().enumerate() {
            match def.bit_fields.get(i).copied().flatten() {
                Some(pos) => {
                    if last_unit != Some(pos.unit_offset) {
                        out.push((f.ty, pos.unit_offset));
                        last_unit = Some(pos.unit_offset);
                    }
                }
                None => {
                    last_unit = None;
                    out.push((f.ty, self.field_offset(ty, i)?));
                }
            }
        }
        Some(out)
    }

    /// OQ-U-05：类型按值是否含位域（结构体字段/数组/元组/包装递归；深度保护）。
    /// 用于 `Volatile<T>`/`Mmio<T>` 等 v1 显式边界判定。
    pub fn type_contains_bitfields(&self, ty: TyId) -> bool {
        fn go(types: &TypeTable, ty: TyId, depth: u32) -> bool {
            if depth > 16 {
                return false;
            }
            match types.data(ty) {
                TyData::Struct(id) => types
                    .struct_def(*id)
                    .map(|def| {
                        def.bit_fields.iter().any(|b| b.is_some())
                            || def.fields.iter().any(|f| go(types, f.ty, depth + 1))
                    })
                    .unwrap_or(false),
                TyData::Array { elem, .. }
                | TyData::Vec(elem)
                | TyData::Box(elem)
                | TyData::Volatile(elem)
                | TyData::Mmio(elem) => go(types, *elem, depth + 1),
                TyData::Tuple(items) => items.iter().any(|item| go(types, *item, depth + 1)),
                _ => false,
            }
        }
        go(self, ty, 0)
    }

    /// 枚举某个变体的 payload 字段偏移（相对枚举起始）。
    ///
    /// `index` 只数 **payload 字段**（不含 tag）；tag 固定在 `tag_offset`。
    /// 布局规则与 struct 一致：按字段顺序、各自对齐、尾部补齐。
    pub fn enum_payload_field_offset(&self, ty: TyId, variant: usize, index: usize) -> Option<u64> {
        let TyData::Enum(id) = self.data(ty) else {
            return None;
        };
        let def = self.enum_def(*id)?;
        let v = def.variants.get(variant)?;
        let mut offset = def.payload_offset;
        for (i, field_ty) in v.fields.iter().enumerate() {
            let field_layout = self.layout_of(*field_ty);
            offset = round_up(offset, field_layout.align);
            if i == index {
                return Some(offset);
            }
            offset += field_layout.size;
        }
        None
    }

    /// 字段/元素的字节偏移（struct、元组与数组用）。
    pub fn field_offset(&self, id: TyId, index: usize) -> Option<u64> {
        match self.data(id) {
            // L8 切片胖指针：字段 0 = 数据指针、字段 1 = 长度（各一个指针宽）。
            // GAP-07 R27：UserSlice 同形（{ptr,len}，`.len` 内建字段）。
            TyData::Slice(_) | TyData::Str | TyData::UserSlice(_) => {
                if index <= 1 {
                    Some(index as u64 * self.target().pointer_bytes())
                } else {
                    None
                }
            }
            TyData::String | TyData::Vec(_) | TyData::HashMap { .. } => {
                if index <= 2 {
                    Some(index as u64 * self.target().pointer_bytes())
                } else {
                    None
                }
            }
            TyData::Ref { inner, .. } if matches!(self.data(*inner), TyData::String) => None,
            // D67：trait object 胖指针 { data, vtable }（1.x 先只给字段偏移，不参与 struct 嵌套）
            TyData::TraitObject { .. } | TyData::DynFnObject { .. } => {
                if index <= 1 {
                    Some(index as u64 * self.target().pointer_bytes())
                } else {
                    None
                }
            }
            TyData::Ref { inner, .. }
                if matches!(
                    self.data(*inner),
                    TyData::TraitObject { .. } | TyData::DynFnObject { .. }
                ) =>
            {
                if index <= 1 {
                    Some(index as u64 * self.target().pointer_bytes())
                } else {
                    None
                }
            }
            // D67 S3：闭包值字段 0 = code 指针、字段 1 = env（tuple）
            TyData::Closure { env, .. } => {
                if index == 0 {
                    Some(0)
                } else if index == 1 {
                    let ptr = self.target().pointer_bytes();
                    Some(round_up(ptr, self.layout_of(*env).align.max(1)))
                } else {
                    None
                }
            }
            TyData::Ref { inner, .. }
                if matches!(self.data(*inner), TyData::Slice(_) | TyData::Str) =>
            {
                if index <= 1 {
                    Some(index as u64 * self.target().pointer_bytes())
                } else {
                    None
                }
            }
            // 名义类型：字段顺序固定，各自对齐、尾部补齐（与 `define_struct` 同一规则）；
            // `repr(packed)` 时字段之间**没有任何填充**。
            TyData::Struct(sid) => {
                let def = self.struct_def(*sid)?;
                // OQ-U-05：与布局同一份扫描（位域单元占整单元大小；位域字段本身 `None`）。
                let scan = self.scan_struct_fields(&def.fields, def.packed, def.align);
                scan.offsets.get(index).copied().flatten()
            }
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
