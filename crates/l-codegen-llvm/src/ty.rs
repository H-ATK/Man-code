//! L 类型 → LLVM 类型文本。
//!
//! **唯一映射点**（设计 §2）：codegen 各处不许再判断宽度。
//!
//! 一条硬规则：**不把窄标量提升到 i64**。
//! Man 把所有值当 i64、在边界截断扩展，结果宽度处处要记、处处会错。

use l_types::{TyData, TyId, TypeTable};

/// 返回 LLVM 类型文本，例如 `i32`、`ptr`、`[4 x i8]`、`%Point`。
pub fn llvm_ty(types: &TypeTable, ty: TyId) -> String {
    match types.data(ty) {
        TyData::Int { bits, .. } => format!("i{bits}"),

        // 注意：`bool` 在 L 里占 1 字节，所以映射成 i8 而不是 i1。
        // i1 在内存里的占用与对齐在 LLVM 里有额外规则，把它挡在类型层面更安全。
        TyData::Bool => "i8".to_string(),

        // `char` 是 Unicode 标量，4 字节
        TyData::Char => "i32".to_string(),

        TyData::Float { bits } => match bits {
            32 => "float".to_string(),
            64 => "double".to_string(),
            other => format!("f{other}"),
        },

        // `!` 与 `()` 都没有值；返回位置写 `void`
        TyData::Never | TyData::Unit => "void".to_string(),

        // 两者都不该走到 codegen（check 会先拦下）。显式 panic，不给假类型。
        TyData::Format => panic!("`Format` 没有 LLVM 类型：只能传给 print/format"),

        // opaque pointer：指针宽度信息在 datalayout 里，不在类型里
        TyData::Ptr { .. } => "ptr".to_string(),
        // OQ-U-10（R34）：`Cap<Mmio<T>>` 运行时值 = 能力句柄（i64：低 16 位 slot、高位 epoch）；
        // 布局仍是一个指针宽（8 字节），但值不是裸地址——访问/派生/撤销走 `@__man_cap_*` 状态表。
        TyData::Cap(_) => "i64".to_string(),

        // `&[T]`：胖指针按结构体传（与 `[T]` 同形），不是普通 ptr。
        TyData::Ref { inner, .. }
            if matches!(types.data(*inner), TyData::Slice(_) | TyData::Str) =>
        {
            "{ i8*, i64 }".to_string()
        }
        // D67：`&dyn Trait` = { data, vtable }
        TyData::Ref { inner, .. } if matches!(types.data(*inner), TyData::TraitObject { .. }) => {
            "{ ptr, ptr }".to_string()
        }
        // D67 S3c：`&dyn Fn(...)` = { data, vtable }
        TyData::Ref { inner, .. } if matches!(types.data(*inner), TyData::DynFnObject { .. }) => {
            "{ ptr, ptr }".to_string()
        }
        TyData::Ref { .. } => "ptr".to_string(),

        TyData::Array { elem, len } => format!("[{len} x {}]", llvm_ty(types, *elem)),

        // 原子整数（L8b）：LLVM 侧就是同宽整数，原子性由指令（load atomic 等）保证
        TyData::Atomic { bits } => match bits {
            32 => "i32".to_string(),
            64 => "i64".to_string(),
            other => format!("i{other}"),
        },

        // 切片（L8）：胖指针 { i8*, i64 }。用户还写不出切片语法，先给正确布局；
        // 真正的切片索引/传参发射在 L8 Step C3。
        TyData::Slice(_) | TyData::Str => "{ i8*, i64 }".to_string(),
        // L8b-6：String = { ptr, len, cap }
        TyData::String => "{ i8*, i64, i64 }".to_string(),
        // L8c：Vec<T> = { ptr, len, cap }
        TyData::Vec(_) => "{ ptr, i64, i64 }".to_string(),
        // GL-11c R36：HashMap<i64, i64> = { ptr, len, cap }（第一刀仅 i64 键值）
        TyData::HashMap { .. } => "{ ptr, i64, i64 }".to_string(),
        // GL-11c R25：Box<T> = 单个堆指针（标量 ABI，move 语义由 checker/move_check 保证）
        TyData::Box(_) => "ptr".to_string(),
        // GAP-07 R27：UserPtr<T> = 一个指针宽（用户地址）；UserSlice<T> = { ptr, len } 胖指针
        TyData::UserPtr(_) => "ptr".to_string(),
        TyData::UserSlice(_) => "{ i8*, i64 }".to_string(),
        // L9a：函数指针就是一个代码指针
        TyData::Fn { .. } => "ptr".to_string(),
        // D67：trait object = { data ptr, vtable ptr }（与 layout_of 一致）
        TyData::TraitObject { .. } => "{ ptr, ptr }".to_string(),
        // D67 S3：闭包值 = { code, env }
        TyData::Closure { env, .. } => {
            format!("{{ ptr, {} }}", llvm_ty(types, *env))
        }
        // D67 S3c：`dyn Fn` 可调用 trait object = { data, vtable }
        TyData::DynFnObject { .. } => "{ ptr, ptr }".to_string(),
        // D57：Volatile<T>/Mmio<T> 在 LLVM 里就是 T（volatile 体现在 load/store 指令上；布局与 T 完全一致）。
        // 注意：不能与 SpinLock/Once 合并成 `{ i64, T }`——那会让结构体字段偏移（按 layout_of 算）与
        // LLVM 类型大小/对齐不符（既有缺陷：`struct { v: Volatile<u32> }` 读出错值；2027-01-01 修复）。
        TyData::Volatile(inner) | TyData::Mmio(inner) => llvm_ty(types, *inner),
        // GL-04c M1：SpinLock<T>/Once<T> 隐藏布局 = { i64 头, payload }（16B/8 对齐；payload T ≤ 8B）
        TyData::SpinLock(inner) | TyData::Once(inner) => {
            format!("{{ i64, {} }}", llvm_ty(types, *inner))
        }
        // GL-04c M1：SpinGuard<T> 隐藏表示 = 锁地址（ptr）
        TyData::SpinGuard(_) => "ptr".to_string(),
        TyData::Shared(inner) => llvm_ty(types, *inner),

        TyData::Tuple(items) => {
            if items.is_empty() {
                "{}".to_string()
            } else {
                let parts: Vec<String> = items.iter().map(|t| llvm_ty(types, *t)).collect();
                format!("{{ {} }}", parts.join(", "))
            }
        }

        // 名义类型用命名的 LLVM struct，定义在模块头部
        TyData::Struct(id) => format!("%struct.{}", id.0),
        TyData::Enum(id) => format!("%enum.{}", id.0),
    }
}

/// 该类型在**函数返回位置**是否是无值（`void`）。
pub fn returns_void(types: &TypeTable, ty: TyId) -> bool {
    matches!(types.data(ty), TyData::Unit | TyData::Never)
}

/// 生成具名 struct / enum 的 LLVM 类型定义（放模块头部）。
///
/// struct 用**字段类型**定义，让 LLVM 自己算布局；
/// 我们的 `layout_of` 与它交叉验证（见测试）。
pub fn llvm_typedefs(types: &TypeTable) -> Vec<String> {
    let mut out = Vec::new();

    // 注意：`TypeTable` 只暴露按 id 查 struct_def/enum_def，
    // 所以这里按 id 递增探测（id 与插入顺序一致）。
    let mut struct_id = 0u32;
    while let Some(def) = types.struct_def(l_types::StructId(struct_id)) {
        let fields: Vec<String> = if def.bit_fields.iter().any(|b| b.is_some()) {
            // OQ-U-05：含位域的结构体按**物理存储单元**发 LLVM 字段（普通字段 + 每个存储单元一个整型），
            // 与 l-types 的布局扫描一一对应；逻辑位域不各占 LLVM 字段（否则大小/对齐/偏移与 layout_of 不符）。
            let mut phys: Vec<String> = Vec::new();
            let mut last_unit: Option<u64> = None;
            for (i, f) in def.fields.iter().enumerate() {
                match def.bit_fields.get(i).copied().flatten() {
                    Some(pos) => {
                        if last_unit != Some(pos.unit_offset) {
                            phys.push(llvm_ty(types, f.ty)); // 存储单元 = 基类型
                            last_unit = Some(pos.unit_offset);
                        }
                    }
                    None => {
                        last_unit = None;
                        phys.push(llvm_ty(types, f.ty));
                    }
                }
            }
            phys
        } else {
            def.fields.iter().map(|f| llvm_ty(types, f.ty)).collect()
        };
        if def.packed {
            // D57 `#[repr(packed)]`：LLVM 类型也必须是 **packed struct** `<{...}>`，
            // 否则 LLVM 按 ABI 在字段间插填充，字段偏移就和 `layout_of` 不一致（错值）。
            out.push(format!(
                "%struct.{struct_id} = type <{{ {} }}>",
                fields.join(", ")
            ));
        } else {
            out.push(format!(
                "%struct.{struct_id} = type {{ {} }}",
                fields.join(", ")
            ));
        }
        struct_id += 1;
    }

    let mut enum_id = 0u32;
    while let Some(def) = types.enum_def(l_types::EnumId(enum_id)) {
        // GL-11a 主线 R6（2026-12-19）：枚举 LLVM 类型必须与 `layout_of` **严格一致**：
        // tag(i32) 在 0..4，其后是 `size-4` 字节的 payload 区（字段按 `enum_payload_field_offset`
        // 落位）；末尾用零长数组把对齐抬到 `layout.align`。
        // 之前写成 `{ i32, [round_up(size-4, align) x i8] }`：Option<i64> 会是 20 字节/align 4，
        // 而布局是 16/8 → 含枚举的数组步长、结构体字段偏移与全局初值错位（S_OPTS[2] 读到错值）。
        let payload = def.layout.size.saturating_sub(4);
        let align = def.layout.align.max(4);
        let align_marker = if align <= 4 {
            ""
        } else if align <= 8 {
            ", [0 x i64]"
        } else {
            ", [0 x i128]"
        };
        out.push(format!(
            "%enum.{enum_id} = type {{ i32, [{payload} x i8]{align_marker} }}"
        ));
        enum_id += 1;
    }

    out
}
