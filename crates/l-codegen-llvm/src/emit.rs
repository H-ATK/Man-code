//! MIR → LLVM 文本 IR。
//!
//! 三条硬规则（设计 §2–§5）：
//! 1. 类型只经 [`crate::llvm_ty`] 得到
//! 2. 地址一律**字节 GEP**，绝不 `inbounds`
//! 3. 比较/除法/右移按 `signedness` 选指令

use l_mir::{
    BinOp, BlockId, Mir, MirFn, Operand, Place, Projection, Rvalue, Statement, Terminator, UnOp,
};
use l_types::{TyData, TyId, TypeTable};

use crate::ty::{llvm_ty, returns_void};

/// 生成 toute 一个模块。
/// 代码生成选项。
#[derive(Debug, Clone, Copy, Default)]
pub struct CodegenOptions {
    /// 给「简单循环」挂 `llvm.loop.vectorize.width` 提示；0 = 关（默认）。
    ///
    /// 背景（docs/l7/release-design.md §2.13l）：`call_heavy` 这类纯计算循环，
    /// LLVM 的代价模型选了「宽度 2 + 交错 2」，比 C 的「宽度 4」慢一倍。
    /// 受控实验表明只对**单块/两块**循环提宽度是净收益（达标项 12→13，
    /// 低于 0.95 从 7 项减到 5 项），而全局强制会让多块分支循环崩塌
    /// （`nested_if` 1.28→0.39）。
    ///
    /// 所以只对"回边跨度 ≤ 2 块"的循环生效，且**默认关闭**——
    /// 这是平台相关的性能旋钮，不该默认改别人的代码生成。
    pub loop_vec_width: u32,

    /// `--loop-vec-width auto`：按 target 的**原生向量位宽**推导 VF。
    ///
    /// 为什么要有这个：`--loop-vec-width 4` 是个**裸数字**，它隐含"元素是 64 位、
    /// 硬件有 256 位向量"。换到 32 位 ARM（NEON 只有 128 位）上，4 就变成
    /// "拆成两条 128 位"，收益归零甚至变负。`auto` 让驱动按 **target 的真实位宽**
    /// 除元素宽度得出 VF，并把上限夹在 4（超过 4 的收益在 22 对基准里看不到，
    /// 只增加寄存器压力）。
    pub loop_vec_width_auto: bool,

    /// GAP-02：是否发射借用相关的参数属性（`noalias`/`nonnull`/`dereferenceable`）。
    ///
    /// 借用检查尚未迁移到路径敏感数据流（分支/循环漏报、读-写冲突），
    /// 这些属性会把"借用错误"升级成 LLVM 层的 UB。规范 12 章要求：
    /// 健全性达成前标为**实验性/可关闭**。所以**默认关闭**；
    /// `--param-attrs=on` 显式打开（实验性，仅用于基准/对比）。
    pub param_attrs: bool,

    /// 2027-01-03 GL-11c R12：hosted 目标未提供 `#[panic_handler]` 时，在模块内生成默认
    /// `@l.panic` 定义（调用 CRT `abort()` 后 unreachable）；freestanding 仍由 lanc 报
    /// `E-NO-PANIC-HANDLER`（无默认 handler）。
    pub hosted_default_panic: bool,
}

pub fn emit_module(mir: &Mir, types: &TypeTable, triple: &str, datalayout: &str) -> String {
    emit_module_opts(mir, types, triple, datalayout, CodegenOptions::default())
}

/// target 的**原生向量位宽**（位）。0 = 不知道，`auto` 就不发提示。
///
/// 只写我们**真的知道**的：x86_64 / i386 基线是 SSE2 = 128 位；
/// aarch64 的 NEON 固定 128 位。其余（riscv/arm/wasm）v1 不猜——
/// 猜错会让 LLVM 生成"拆成多条更窄的向量"，比不发更慢。
fn native_vec_bits(triple: &str) -> u32 {
    if triple.starts_with("x86_64") || triple.starts_with("i686") || triple.starts_with("i386") {
        return 128;
    }
    if triple.starts_with("aarch64") || triple.starts_with("arm64") {
        return 128;
    }
    0
}

/// 由「原生位宽 / 元素位宽」推 VF，夹在 `[1, 4]`。
///
/// 元素位宽取**循环头条件里那个整数的宽度**（`while i < n` 的 `i`）：
/// 计数循环的元素通常和下标同宽，拿它当代理比"扫整个循环体找最宽类型"稳。
/// 取不到就按 64 位算。
///
/// 上限 4：22 对基准里宽度 >4 没有额外收益，只增寄存器压力。
fn auto_vec_width(ctx: &FnCtx, native_bits: u32, cond_block: usize) -> u32 {
    if native_bits == 0 {
        return 0;
    }
    let mut elem_bits = 64u32;
    if let Some(block) = ctx.f.blocks.get(cond_block) {
        if let Terminator::SwitchInt { discriminant, .. } = &block.terminator {
            let ty = operand_ty(ctx, discriminant);
            if let l_types::TyData::Int { bits, .. } = ctx.types.data(ty) {
                elem_bits = *bits as u32;
            }
        }
    }
    (native_bits / elem_bits.max(1)).clamp(1, 4)
}

/// 调试信息源（`-g`）：文件、目录、每个函数的起始行，以及**语句级**行号。
///
/// `fn_lines` 与 `mir.fns` 一一对应（函数入口行，兜底用）；
/// `stmt_lines[fi][block][stmt]` 与 `mir.fns[fi].stmt_spans` 同形，
/// 由驱动用 `span` + 源码算好（codegen 不碰源码）。
///
/// **粒度**：有 `stmt_lines` 时到**语句**；缺失/为 0 时退回函数入口行。
pub struct DebugFile {
    pub filename: String,
    pub directory: String,
}

/// 多文件调试源：`files` 与 `Span.file` 一一对应（0 = 主文件）。
pub struct DebugSource<'a> {
    pub files: &'a [DebugFile],
    /// 每个 MIR 函数属于哪个文件（索引进 `files`）
    pub fn_files: &'a [u32],
    pub fn_lines: &'a [u32],
    /// 每个函数、每个基本块、每条语句的 **1 基**行号；0 或缺失 = 没有位置。
    pub stmt_lines: &'a [Vec<Vec<u32>>],
    /// 每个 MIR 全局/静态变量属于哪个文件（索引进 `files`；与 `mir.globals` 同序）。
    pub global_files: &'a [u32],
    /// 每个全局/静态变量声明行的 **1 基**行号（与 `mir.globals` 同序）；0 或缺失 = 不发 `line`。
    /// GL-11e（ISS-20270101-06）：全局 DIE 的 `DW_AT_decl_line`。
    pub global_lines: &'a [u32],
}

/// 一个函数的调试句柄：`DISubprogram` id、入口 `DILocation` id、语句行号表。
#[derive(Clone, Copy)]
struct DebugFn<'a> {
    sp: u32,
    entry_loc: u32,
    entry_line: u32,
    lines: &'a [Vec<u32>],
    /// 第 162 轮（DAP 局部变量/参数）：`(MIR 局部下标, DILocalVariable 元数据 id)`。
    /// 只含标量参数/用户局部；`emit_fn` 在 alloca 之后发 `llvm.dbg.declare`。
    vars: &'a [(u32, u32)],
}

/// `-g` 变量类型映射：`(DAP/IR 类型名, 位宽, DWARF 编码)`。
/// v1 只发标量（整数/浮点/bool/char）；聚合/指针/字符串不发——DAP 不假装能显示。
fn debug_scalar_type(types: &TypeTable, ty: TyId) -> Option<(String, u64, &'static str)> {
    let bits = types.layout_of(ty).size * 8;
    match types.data(ty) {
        TyData::Int { signed, bits: w } => Some((
            format!("{}{}", if *signed { "i" } else { "u" }, w),
            *w as u64,
            if *signed {
                "DW_ATE_signed"
            } else {
                "DW_ATE_unsigned"
            },
        )),
        TyData::Float { bits: w } => Some((format!("f{w}"), *w as u64, "DW_ATE_float")),
        TyData::Bool => Some(("bool".to_string(), bits, "DW_ATE_boolean")),
        TyData::Char => Some(("char".to_string(), bits, "DW_ATE_unsigned")),
        _ => None,
    }
}

/// 第 177 轮（DAP 指针变量）：`*T` / `&T` 的 DWARF 指针类型名 + 可用的标量 pointee 基础类型。
/// 指针本身是 8 字节；pointee 是标量时发 `T *`（便于 DAP 显示）；聚合 pointee 用 `void *`。
/// 第 221 轮：结构体/枚举/`String`/`Vec` 的 pointee 也发真实 baseType（类型名 `Point *`/`Msg *`/
/// `String *`/`Vec<i64> *`），DAP `*p` 才能解引用聚合；其余（函数指针/切片/闭包/`&str` 等）仍 `void *`。
/// 第 228 轮：指针指向指针（`*const *const T` / `&*const T`）也发真实 baseType（baseType 是内层指针 DIE，
/// 类型名 `i64 * *`），DAP 可 `**pp` 逐层解引用。
type DebugPointerInfo = (String, DebugPtrBase);

enum DebugPtrBase {
    /// 标量 pointee：`(name, bits, encoding)`。
    Scalar(String, u64, &'static str),
    /// 聚合/枚举/`String`/`Vec` pointee：发真实 DIE，并让指针 baseType 指向它。
    Type(TyId),
    /// 无可表示的 pointee：`void *`。
    Void,
}

fn debug_pointer_type(types: &TypeTable, ty: TyId) -> Option<DebugPointerInfo> {
    match types.data(ty) {
        TyData::Ptr { inner, .. } | TyData::Ref { inner, .. } => {
            if let Some((name, bits, enc)) = debug_scalar_type(types, *inner) {
                return Some((format!("{name} *"), DebugPtrBase::Scalar(name, bits, enc)));
            }
            match types.data(*inner) {
                TyData::Struct(_)
                | TyData::Enum(_)
                | TyData::String
                | TyData::Vec(_)
                | TyData::Closure { .. } => {
                    let name = debug_type_name(types, *inner, 0)?;
                    Some((format!("{name} *"), DebugPtrBase::Type(*inner)))
                }
                // 第 275 轮：指向胖引用（`*const &[T]`/`*const &str`/`*const &dyn Fn(...)`）——
                // baseType 指向 16 字节合成 DIE（`&[T]`/`&str`/`&dyn Fn(...)`），类型名 `<胖引用> *`
                // （8 字节指针，DAP `*p` 得胖引用值）。
                TyData::Ref { inner: ri, .. }
                    if matches!(
                        types.data(*ri),
                        TyData::Slice(_)
                            | TyData::Str
                            | TyData::TraitObject { .. }
                            | TyData::DynFnObject { .. }
                    ) =>
                {
                    let name = debug_type_name(types, *inner, 0)?;
                    Some((format!("{name} *"), DebugPtrBase::Type(*inner)))
                }
                // 第 228 轮：指针指向指针——内层指针也有真实 DIE（`i64 *`），外层 baseType 指向它。
                TyData::Ptr { .. } => {
                    let name = debug_type_name(types, *inner, 0)?;
                    Some((format!("{name} *"), DebugPtrBase::Type(*inner)))
                }
                // 第 274 轮：指向固定数组的引用/指针（`&[T; N]`/`*const [T; N]`）——baseType 指向数组 DIE，
                // 类型名 `[T; N] *`；DAP 可 `*r`/`r[i]`/`(*r)[i]`（此前退化成 `void *`）。
                TyData::Array { .. } => {
                    let name = debug_type_name(types, *inner, 0)?;
                    Some((format!("{name} *"), DebugPtrBase::Type(*inner)))
                }
                // 第 274 轮：指向函数指针的引用/指针（`&fn(i64) -> i64`）——baseType 指向 fn 合成 DIE，
                // 类型名 `fn(i64) -> i64 *`；DAP 按 8 字节地址显示、`*pf` 得 fn 指针地址。
                TyData::Fn { .. } => {
                    let name = debug_type_name(types, *inner, 0)?;
                    Some((format!("{name} *"), DebugPtrBase::Type(*inner)))
                }
                _ => Some(("void *".to_string(), DebugPtrBase::Void)),
            }
        }
        _ => None,
    }
}

fn debug_align_up(v: u64, a: u64) -> u64 {
    if a <= 1 {
        v
    } else {
        v.div_ceil(a) * a
    }
}

type DebugBasicIds = std::collections::BTreeMap<(String, u64, &'static str), u32>;
type DebugPtrIds = std::collections::BTreeMap<String, u32>;
type DebugStructIds = std::collections::BTreeMap<String, u32>;

fn debug_basic_id(
    dbg_meta: &mut Vec<String>,
    next: &mut u32,
    ty_ids: &mut DebugBasicIds,
    name: String,
    bits: u64,
    enc: &'static str,
) -> u32 {
    let key = (name.clone(), bits, enc);
    if let Some(id) = ty_ids.get(&key) {
        return *id;
    }
    let id = *next;
    *next += 1;
    dbg_meta.push(format!(
        "!{id} = !DIBasicType(name: \"{}\", size: {bits}, encoding: {enc})",
        escape_meta(&name)
    ));
    ty_ids.insert(key, id);
    id
}

fn debug_void_ptr_id(
    dbg_meta: &mut Vec<String>,
    next: &mut u32,
    ty_ids: &mut DebugBasicIds,
    ptr_ids: &mut DebugPtrIds,
) -> u32 {
    if let Some(id) = ptr_ids.get("void *") {
        return *id;
    }
    let base = debug_basic_id(
        dbg_meta,
        next,
        ty_ids,
        "void".to_string(),
        0,
        "DW_ATE_unsigned",
    );
    let id = *next;
    *next += 1;
    dbg_meta.push(format!(
        "!{id} = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !{base}, size: 64)"
    ));
    ptr_ids.insert("void *".to_string(), id);
    id
}

/// 第 180 轮：合成聚合（`String`={ptr,len,cap}、`Vec`={ptr,len,cap}、`str`/`&str`/`&[T]`={ptr,len}）。
/// 只发元数据；不解引用指针，因此无元素类型/字符串内容。
fn debug_synthetic_aggregate(
    name: &str,
    size: u64,
    fields: &[(&str, u32, u64)],
    dbg_meta: &mut Vec<String>,
    next: &mut u32,
    struct_ids: &mut DebugStructIds,
) -> u32 {
    if let Some(id) = struct_ids.get(name) {
        return *id;
    }
    let mut offset = 0u64;
    let mut members = Vec::new();
    for (fname, fid, fsize) in fields {
        let mid = *next;
        *next += 1;
        let mut text = format!(
            "!{mid} = !DIDerivedType(tag: DW_TAG_member, name: \"{}\", baseType: !{fid}, size: {}",
            escape_meta(fname),
            fsize * 8
        );
        if offset > 0 {
            text.push_str(&format!(", offset: {}", offset * 8));
        }
        text.push(')');
        dbg_meta.push(text);
        members.push(mid);
        offset += fsize;
    }
    let elems = members
        .iter()
        .map(|m| format!("!{m}"))
        .collect::<Vec<_>>()
        .join(", ");
    let list_id = *next;
    *next += 1;
    dbg_meta.push(format!("!{list_id} = !{{{elems}}}"));
    let cid = *next;
    *next += 1;
    dbg_meta.push(format!(
        "!{cid} = distinct !DICompositeType(tag: DW_TAG_structure_type, name: \"{}\", size: {}, elements: !{list_id})",
        escape_meta(name),
        size * 8
    ));
    struct_ids.insert(name.to_string(), cid);
    cid
}

/// 第 197 轮（DAP 带载荷枚举）：按**显式偏移**发合成结构体（payload 字段是 tag 之后的绝对偏移，
/// 不能像 `debug_synthetic_aggregate` 那样从 0 顺序累加）。字段名用 `"0"`、`"1"`…（位置字段）。
fn debug_aggregate_with_offsets(
    name: &str,
    size: u64,
    fields: &[(&str, u32, u64, u64)],
    dbg_meta: &mut Vec<String>,
    next: &mut u32,
    struct_ids: &mut DebugStructIds,
) -> u32 {
    if let Some(id) = struct_ids.get(name) {
        return *id;
    }
    let mut members = Vec::new();
    for (fname, fid, fsize, offset) in fields {
        let mid = *next;
        *next += 1;
        let mut text = format!(
            "!{mid} = !DIDerivedType(tag: DW_TAG_member, name: \"{}\", baseType: !{fid}, size: {}",
            escape_meta(fname),
            fsize * 8
        );
        if *offset > 0 {
            text.push_str(&format!(", offset: {}", offset * 8));
        }
        text.push(')');
        dbg_meta.push(text);
        members.push(mid);
    }
    let elems = members
        .iter()
        .map(|m| format!("!{m}"))
        .collect::<Vec<_>>()
        .join(", ");
    let list_id = *next;
    *next += 1;
    dbg_meta.push(format!("!{list_id} = !{{{elems}}}"));
    let cid = *next;
    *next += 1;
    dbg_meta.push(format!(
        "!{cid} = distinct !DICompositeType(tag: DW_TAG_structure_type, name: \"{}\", size: {}, elements: !{list_id})",
        escape_meta(name),
        size * 8
    ));
    struct_ids.insert(name.to_string(), cid);
    cid
}

/// 第 182 轮：给 `Vec<T>` 的合成类型名提供元素类型（仅标量/指针/结构体/String/嵌套 Vec 等可命名类型）。
fn debug_type_name(types: &TypeTable, ty: TyId, depth: u32) -> Option<String> {
    if depth > 4 {
        return None;
    }
    if let Some((name, _, _)) = debug_scalar_type(types, ty) {
        return Some(name);
    }
    // 第 275 轮：`dyn Trait`/`&dyn Trait`/`dyn Fn(...)`/`&dyn Fn(...)`（胖指针 16 字节）。
    if let Some(name) = debug_dyn_type_name(types, ty, depth) {
        return Some(name);
    }
    match types.data(ty) {
        // 第 217 轮：`&str`/`&[T]` 引用在 `Vec<...>`/`&[...]` 合成类型名里保留引用形式
        // （`Vec<&str>`、`Vec<&[i64]>`），不再写成 `str *`/`i64 *`——否则 DAP 会把
        // 16 字节胖引用元素误当 8 字节指针显示。
        TyData::Ref { inner, mutable } => match types.data(*inner) {
            TyData::Str if !*mutable => Some("&str".to_string()),
            TyData::Slice(elem) => {
                let n = debug_type_name(types, *elem, depth + 1)?;
                Some(format!("&[{n}]"))
            }
            _ => {
                let n = debug_type_name(types, *inner, depth + 1)?;
                Some(format!("{n} *"))
            }
        },
        TyData::Ptr { inner, .. } => {
            let n = debug_type_name(types, *inner, depth + 1)?;
            Some(format!("{n} *"))
        }
        TyData::Struct(id) => types.struct_def(*id).map(|d| d.name.clone()),
        // 第 199 轮：枚举也能命名（供 `Vec<Enum>`/`&[Enum]`/`[Enum; N]` 合成类型名使用）。
        TyData::Enum(id) => types.enum_def(*id).map(|d| d.name.clone()),
        TyData::String => Some("String".to_string()),
        TyData::Str => Some("str".to_string()),
        TyData::Vec(elem) => {
            let n = debug_type_name(types, *elem, depth + 1)?;
            Some(format!("Vec<{n}>"))
        }
        // 2027-01-01 GL-11e（ISS-20270101-06 子项 1）：`Box<T>`/`HashMap<K, V>` 内建泛型也能命名
        // （供局部/参数/字段/`Vec<Box<T>>` 等合成类型名与 `debug_synthetic_id` 使用）。
        TyData::Box(elem) => {
            let n = debug_type_name(types, *elem, depth + 1)?;
            Some(format!("Box<{n}>"))
        }
        TyData::HashMap { key, value } => {
            let k = debug_type_name(types, *key, depth + 1)?;
            let v = debug_type_name(types, *value, depth + 1)?;
            Some(format!("HashMap<{k}, {v}>"))
        }
        TyData::Array { elem, len } => {
            let n = debug_type_name(types, *elem, depth + 1)?;
            Some(format!("[{n}; {len}]"))
        }
        // 第 274 轮：函数指针类型命名（`fn(i64) -> i64` / `fn()`；返回 `()` 省略 `-> ()`）。
        // 与 `debug_type_id` 发出的同名合成结构体一致；DAP 按 8 字节指针显示。
        TyData::Fn { params, ret, .. } => debug_fn_type_name(types, params, *ret, depth + 1),
        // 第 275 轮：闭包值（`closure fn(...) -> ...`）与内部元组（闭包 env，`(i64)`）。
        TyData::Closure { params, ret, .. } => {
            debug_closure_type_name(types, params, *ret, depth + 1)
        }
        TyData::Tuple(items) => {
            let mut ns = Vec::with_capacity(items.len());
            for it in items {
                ns.push(debug_type_name(types, *it, depth + 1)?);
            }
            Some(format!("({})", ns.join(", ")))
        }
        _ => None,
    }
}

/// 第 274/275 轮：函数签名参数表（`(p1, p2) -> ret`；返回 `()` 时省略箭头）。任一参数/返回不可命名 → `None`。
fn debug_fn_sig(types: &TypeTable, params: &[TyId], ret: TyId, depth: u32) -> Option<String> {
    let mut ps = Vec::with_capacity(params.len());
    for p in params {
        ps.push(debug_type_name(types, *p, depth + 1)?);
    }
    let mut out = format!("({})", ps.join(", "));
    if !matches!(types.data(ret), TyData::Unit) {
        let r = debug_type_name(types, ret, depth + 1)?;
        out.push_str(&format!(" -> {r}"));
    }
    Some(out)
}

/// 第 274 轮：函数指针类型名（`fn(p1, p2) -> ret`）。
fn debug_fn_type_name(types: &TypeTable, params: &[TyId], ret: TyId, depth: u32) -> Option<String> {
    Some(format!("fn{}", debug_fn_sig(types, params, ret, depth)?))
}

/// 第 275/278 轮：`dyn Trait`/`&dyn Trait`/`dyn Fn(...)`/`&dyn Fn(...)` 类型名。
/// TypeTable 在 `trait_object(trait_id, name)` 时登记了 trait 名（`trait_name(trait_id)`）→
/// 第 278 轮起显示具体 `dyn Op`/`&dyn Op`（多个 trait 可区分）；未登记时回退通用 `dyn Trait`/`&dyn Trait`
/// （不伪造具体名）。`DynFnObject` 有参数/返回，显示 `&dyn Fn(i64) -> i64`。
fn debug_dyn_type_name(types: &TypeTable, ty: TyId, depth: u32) -> Option<String> {
    if depth > 4 {
        return None;
    }
    let trait_name = |trait_id: u32| -> String {
        types
            .trait_name(trait_id)
            .map(|n| format!("dyn {n}"))
            .unwrap_or_else(|| "dyn Trait".to_string())
    };
    match types.data(ty) {
        TyData::TraitObject { trait_id } => Some(trait_name(*trait_id)),
        TyData::DynFnObject { params, ret } => Some(format!(
            "dyn Fn{}",
            debug_fn_sig(types, params, *ret, depth + 1)?
        )),
        TyData::Ref { inner, .. } => match types.data(*inner) {
            TyData::TraitObject { trait_id } => Some(format!("&{}", trait_name(*trait_id))),
            TyData::DynFnObject { params, ret } => Some(format!(
                "&dyn Fn{}",
                debug_fn_sig(types, params, *ret, depth + 1)?
            )),
            _ => None,
        },
        _ => None,
    }
}

/// 第 275 轮：闭包值类型名（`closure fn(i64) -> i64`；返回 `()` 省略箭头）。
fn debug_closure_type_name(
    types: &TypeTable,
    params: &[TyId],
    ret: TyId,
    depth: u32,
) -> Option<String> {
    Some(format!(
        "closure fn{}",
        debug_fn_sig(types, params, ret, depth)?
    ))
}

/// 第 180 轮：`String`/`Vec`/`str`/`&str`/`&[T]` 的合成聚合类型；其它返回 `None`。
/// 第 182 轮：`Vec` 类型名带元素类型（`Vec<i64>`），便于 DAP 读元素值；无法命名时退回 `Vec`。
fn debug_synthetic_id(
    types: &TypeTable,
    ty: TyId,
    dbg_meta: &mut Vec<String>,
    next: &mut u32,
    ty_ids: &mut DebugBasicIds,
    ptr_ids: &mut DebugPtrIds,
    struct_ids: &mut DebugStructIds,
) -> Option<u32> {
    let ptr_bytes = types.target().pointer_bytes();
    // R22：String/Vec = 24B、Str/&str/&[T] = 16B（固定长度字段布局，与 layout_of/LLVM 表示一致；32 位也不缩）。
    // 第 275 轮：`dyn Trait`/`&dyn Trait`/`dyn Fn(...)`/`&dyn Fn(...)` 胖指针 → 16 字节 `{ data, vtable }`。
    if let Some(name) = debug_dyn_type_name(types, ty, 0) {
        let ptr_id = debug_void_ptr_id(dbg_meta, next, ty_ids, ptr_ids);
        let size = types.layout_of(ty).size;
        let fields: &[(&str, u32, u64)] =
            &[("data", ptr_id, ptr_bytes), ("vtable", ptr_id, ptr_bytes)];
        return Some(debug_synthetic_aggregate(
            &name, size, fields, dbg_meta, next, struct_ids,
        ));
    }
    // 2027-01-01 GL-11e（ISS-20270101-06 子项 1）：`Box<T>`/`HashMap<K,V>` 合成类型 DIE。
    // - `Box<T>` 布局 = 一个机器字（堆上单值指针）：字段 `ptr: void *`（DAP 显示 `Box<T> { ptr: 0x… }`，
    //   与指针同口径不解引用；不递归发 `T` DIE）。
    // - `HashMap<K,V>` 布局 = `{ptr, len, cap}`（24B，同 `Vec`）：字段同 `Vec` 元数据。
    // 此前两者 `debug_type_id` 返回 `None` → 局部/参数没有 `DILocalVariable`/类型 DIE（DAP 看不到）。
    if let TyData::Box(elem) = types.data(ty) {
        let elem_name = debug_type_name(types, *elem, 0).unwrap_or_else(|| "T".to_string());
        let ptr_id = debug_void_ptr_id(dbg_meta, next, ty_ids, ptr_ids);
        let size = types.layout_of(ty).size;
        return Some(debug_synthetic_aggregate(
            &format!("Box<{elem_name}>"),
            size,
            &[("ptr", ptr_id, ptr_bytes)],
            dbg_meta,
            next,
            struct_ids,
        ));
    }
    if let TyData::HashMap { key, value } = types.data(ty) {
        let key_name = debug_type_name(types, *key, 0).unwrap_or_else(|| "K".to_string());
        let value_name = debug_type_name(types, *value, 0).unwrap_or_else(|| "V".to_string());
        let ptr_id = debug_void_ptr_id(dbg_meta, next, ty_ids, ptr_ids);
        let u64_id = debug_basic_id(
            dbg_meta,
            next,
            ty_ids,
            "u64".to_string(),
            64,
            "DW_ATE_unsigned",
        );
        let fields: &[(&str, u32, u64)] = &[
            ("ptr", ptr_id, ptr_bytes),
            ("len", u64_id, 8),
            ("cap", u64_id, 8),
        ];
        return Some(debug_synthetic_aggregate(
            &format!("HashMap<{key_name}, {value_name}>"),
            24,
            fields,
            dbg_meta,
            next,
            struct_ids,
        ));
    }
    let (name, size, is_str_view) = match types.data(ty) {
        TyData::String => ("String".to_string(), 24, false),
        TyData::Vec(elem) => {
            let elem_name = debug_type_name(types, *elem, 0).unwrap_or_else(|| "T".to_string());
            (format!("Vec<{elem_name}>"), 24, false)
        }
        TyData::Str => ("str".to_string(), 16, true),
        TyData::Ref { inner, .. } => match types.data(*inner) {
            TyData::Str => ("&str".to_string(), 16, true),
            TyData::Slice(elem) => {
                let elem_name = debug_type_name(types, *elem, 0).unwrap_or_else(|| "T".to_string());
                (format!("&[{elem_name}]"), 16, true)
            }
            _ => return None,
        },
        _ => return None,
    };
    let ptr_id = debug_void_ptr_id(dbg_meta, next, ty_ids, ptr_ids);
    let u64_id = debug_basic_id(
        dbg_meta,
        next,
        ty_ids,
        "u64".to_string(),
        64,
        "DW_ATE_unsigned",
    );
    let fields: &[(&str, u32, u64)] = if is_str_view {
        &[("ptr", ptr_id, ptr_bytes), ("len", u64_id, 8)]
    } else {
        &[
            ("ptr", ptr_id, ptr_bytes),
            ("len", u64_id, 8),
            ("cap", u64_id, 8),
        ]
    };
    Some(debug_synthetic_aggregate(
        &name, size, fields, dbg_meta, next, struct_ids,
    ))
}

/// 第 178 轮（DAP 聚合变量）：标量/指针/结构体（递归字段）的 DWARF 类型 id。
/// 只支持标量、指针和字段也可调试的结构体；数组/枚举/字符串/容器等仍返回 `None`（不显示假值）。
#[allow(clippy::too_many_arguments)]
fn debug_type_id(
    types: &TypeTable,
    ty: TyId,
    dbg_meta: &mut Vec<String>,
    next: &mut u32,
    ty_ids: &mut DebugBasicIds,
    ptr_ids: &mut DebugPtrIds,
    struct_ids: &mut DebugStructIds,
    depth: u32,
) -> Option<u32> {
    if let Some(id) = debug_synthetic_id(types, ty, dbg_meta, next, ty_ids, ptr_ids, struct_ids) {
        // 第 209 轮：`Vec<T>`/`&[T]` 的元素类型也递归发 DIEs——`Vec<Vec<T>>` 的内层 `Vec<T>`、
        // `Vec<String>` 的 `String`、`Vec<Struct/Enum>` 的 Struct/Enum（无需另设同类型局部变量）。
        match types.data(ty) {
            TyData::Vec(elem) => {
                let _ = debug_type_id(
                    types,
                    *elem,
                    dbg_meta,
                    next,
                    ty_ids,
                    ptr_ids,
                    struct_ids,
                    depth + 1,
                );
            }
            TyData::Ref { inner, .. } => {
                if let TyData::Slice(elem) = types.data(*inner) {
                    let _ = debug_type_id(
                        types,
                        *elem,
                        dbg_meta,
                        next,
                        ty_ids,
                        ptr_ids,
                        struct_ids,
                        depth + 1,
                    );
                }
            }
            _ => {}
        }
        return Some(id);
    }
    // 第 185 轮：枚举 → DWARF 枚举类型（枚举名 + 变体名/值）；第 191 轮起带载荷枚举也发（枚举 DIE
    // 只表示 4 字节 tag）；第 197 轮起再为每个带载荷变体发一个 `Enum::Variant` 合成结构体，
    // 字段名 "0".."N-1"、偏移是相对枚举起点的绝对偏移 → DAP 可显示/展开 payload 字段值。
    // 若某变体的任一 payload 字段类型无法用 DWARF 表示，则跳过该变体的结构体（DAP 只显示变体名）。
    if let TyData::Enum(eid) = types.data(ty) {
        let def = types.enum_def(*eid)?;
        let name = def.name.clone();
        if let Some(id) = struct_ids.get(&name) {
            if *id == 0 {
                return None;
            }
            return Some(*id);
        }
        if depth >= 4 {
            return None;
        }
        let mut enumerators = Vec::new();
        for (i, v) in def.variants.iter().enumerate() {
            let eid = *next;
            *next += 1;
            dbg_meta.push(format!(
                "!{eid} = !DIEnumerator(name: \"{}\", value: {i})",
                escape_meta(&v.name)
            ));
            enumerators.push(eid);
        }
        let elems = enumerators
            .iter()
            .map(|e| format!("!{e}"))
            .collect::<Vec<_>>()
            .join(", ");
        let list_id = *next;
        *next += 1;
        dbg_meta.push(format!("!{list_id} = !{{{elems}}}"));
        let cid = *next;
        *next += 1;
        // 第 199 轮：枚举 DIE 的 size 用**整个枚举布局大小**（tag + payload；单位枚举=4），
        // 不再固定 32 bits——DAP 读 `Vec<Enum>` 元素步长需要真实大小；tag 仍在偏移 0（4 字节）。
        dbg_meta.push(format!(
            "!{cid} = distinct !DICompositeType(tag: DW_TAG_enumeration_type, name: \"{}\", size: {}, elements: !{list_id})",
            escape_meta(&name),
            types.layout_of(ty).size * 8
        ));
        // 先登记枚举自己，payload 字段若再次引用同一枚举（或结构体互相引用）不会无限递归。
        struct_ids.insert(name.clone(), cid);
        for (vi, v) in def.variants.iter().enumerate() {
            if v.fields.is_empty() {
                continue;
            }
            let pname = format!("{name}::{}", v.name);
            let mut pfields: Vec<(String, u32, u64, u64)> = Vec::new();
            let mut ok = true;
            for (fi, fty) in v.fields.iter().enumerate() {
                let Some(fid) = debug_type_id(
                    types,
                    *fty,
                    dbg_meta,
                    next,
                    ty_ids,
                    ptr_ids,
                    struct_ids,
                    depth + 1,
                ) else {
                    ok = false;
                    break;
                };
                let fl = types.layout_of(*fty);
                let off = types
                    .enum_payload_field_offset(ty, vi, fi)
                    .unwrap_or(def.payload_offset);
                pfields.push((fi.to_string(), fid, fl.size, off));
            }
            if !ok || pfields.is_empty() {
                continue;
            }
            let refs: Vec<(&str, u32, u64, u64)> = pfields
                .iter()
                .map(|(n, id, sz, off)| (n.as_str(), *id, *sz, *off))
                .collect();
            debug_aggregate_with_offsets(
                &pname,
                types.layout_of(ty).size,
                &refs,
                dbg_meta,
                next,
                struct_ids,
            );
        }
        return Some(cid);
    }
    // 第 183 轮：固定数组 → 合成结构体（字段名 "0".."N-1"；第 188 轮起 >32 也发，字段只发前 32 个；返回 `[T; N]` 摘要/字段）。
    if let TyData::Array { elem, len } = types.data(ty) {
        if *len == 0 || depth >= 4 {
            return None;
        }
        let name = debug_type_name(types, ty, 0)?;
        if let Some(id) = struct_ids.get(&name) {
            return Some(*id);
        }
        let elem_id = debug_type_id(
            types,
            *elem,
            dbg_meta,
            next,
            ty_ids,
            ptr_ids,
            struct_ids,
            depth + 1,
        )?;
        let elem_size = types.layout_of(*elem).size;
        let show = (*len).min(32) as usize;
        let names: Vec<String> = (0..show).map(|i| i.to_string()).collect();
        let fields: Vec<(&str, u32, u64)> = names
            .iter()
            .map(|n| (n.as_str(), elem_id, elem_size))
            .collect();
        let cid = debug_synthetic_aggregate(
            &name,
            types.layout_of(ty).size,
            &fields,
            dbg_meta,
            next,
            struct_ids,
        );
        return Some(cid);
    }
    // 第 274 轮：函数指针值 → 合成结构体（`fn(...) -> ...`，8 字节单个 `code` 成员）；
    // DAP 以 8 字节地址显示（不按聚合展开）；`Vec<fn(...)>`/枚举 payload 同理可显示地址。
    if let TyData::Fn { .. } = types.data(ty) {
        let name = debug_type_name(types, ty, 0)?;
        if let Some(id) = struct_ids.get(&name) {
            return Some(*id);
        }
        let ptr_bytes = types.target().pointer_bytes();
        let ptr_id = debug_void_ptr_id(dbg_meta, next, ty_ids, ptr_ids);
        let cid = debug_synthetic_aggregate(
            &name,
            types.layout_of(ty).size,
            &[("code", ptr_id, ptr_bytes)],
            dbg_meta,
            next,
            struct_ids,
        );
        return Some(cid);
    }
    // 第 275 轮：闭包值 → 合成结构体 `closure fn(...) -> ...`（size 取 layout；`code: void *`；
    // 有捕获时按 layout 的 env 偏移追加 `env: (T1, ...)` 元组）。闭包类型不可命名，但局部/`&closure` 可见。
    if let TyData::Closure { params, ret, env } = types.data(ty) {
        let name = debug_closure_type_name(types, params, *ret, 0)?;
        if let Some(id) = struct_ids.get(&name) {
            return Some(*id);
        }
        let layout = types.layout_of(ty);
        let ptr_bytes = types.target().pointer_bytes();
        let env_layout = types.layout_of(*env);
        let env_off = debug_align_up(ptr_bytes, env_layout.align.max(1));
        let ptr_id = debug_void_ptr_id(dbg_meta, next, ty_ids, ptr_ids);
        let mut fields: Vec<(&str, u32, u64, u64)> = vec![("code", ptr_id, ptr_bytes, 0)];
        if env_layout.size > 0 {
            if let Some(env_id) = debug_type_id(
                types,
                *env,
                dbg_meta,
                next,
                ty_ids,
                ptr_ids,
                struct_ids,
                depth + 1,
            ) {
                fields.push(("env", env_id, env_layout.size, env_off));
            }
        }
        return Some(debug_aggregate_with_offsets(
            &name,
            layout.size,
            &fields,
            dbg_meta,
            next,
            struct_ids,
        ));
    }
    // 第 275 轮：内部元组（闭包 env）→ 合成结构体 `(T1, T2)`，字段 `0`..、按布局对齐偏移。
    if let TyData::Tuple(items) = types.data(ty) {
        let name = debug_type_name(types, ty, 0)?;
        if let Some(id) = struct_ids.get(&name) {
            return Some(*id);
        }
        let layout = types.layout_of(ty);
        let mut offset = 0u64;
        let mut ids: Vec<(u64, u32, u64)> = Vec::with_capacity(items.len());
        for it in items {
            let il = types.layout_of(*it);
            offset = debug_align_up(offset, il.align.max(1));
            let id = debug_type_id(
                types,
                *it,
                dbg_meta,
                next,
                ty_ids,
                ptr_ids,
                struct_ids,
                depth + 1,
            )?;
            ids.push((offset, id, il.size));
            offset += il.size;
        }
        let names: Vec<String> = (0..items.len()).map(|i| i.to_string()).collect();
        let fields: Vec<(&str, u32, u64, u64)> = names
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), ids[i].1, ids[i].2, ids[i].0))
            .collect();
        return Some(debug_aggregate_with_offsets(
            &name,
            layout.size,
            &fields,
            dbg_meta,
            next,
            struct_ids,
        ));
    }
    if let Some((name, bits, enc)) = debug_scalar_type(types, ty) {
        return Some(debug_basic_id(dbg_meta, next, ty_ids, name, bits, enc));
    }
    if let Some((pname, base)) = debug_pointer_type(types, ty) {
        // 第 221 轮：标量 pointee 走 basicType；聚合/枚举/String/Vec 递归发真实 DIE；
        // 递归中（如 `struct Node { next: *const Node }`）或不可表示 → 回退 `void *`。
        let base_id = match base {
            DebugPtrBase::Scalar(bname, bbits, benc) => {
                debug_basic_id(dbg_meta, next, ty_ids, bname, bbits, benc)
            }
            DebugPtrBase::Type(inner) => match debug_type_id(
                types,
                inner,
                dbg_meta,
                next,
                ty_ids,
                ptr_ids,
                struct_ids,
                depth + 1,
            ) {
                Some(id) => id,
                None => return Some(debug_void_ptr_id(dbg_meta, next, ty_ids, ptr_ids)),
            },
            DebugPtrBase::Void => return Some(debug_void_ptr_id(dbg_meta, next, ty_ids, ptr_ids)),
        };
        if let Some(id) = ptr_ids.get(&pname) {
            return Some(*id);
        }
        let id = *next;
        *next += 1;
        dbg_meta.push(format!(
            "!{id} = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !{base_id}, size: 64)"
        ));
        ptr_ids.insert(pname, id);
        return Some(id);
    }
    if depth >= 4 {
        return None;
    }
    let TyData::Struct(sid) = types.data(ty) else {
        return None;
    };
    let def = types.struct_def(*sid)?;
    let name = def.name.clone();
    if let Some(&id) = struct_ids.get(&name) {
        return Some(id);
    }
    // 第 222 轮：先预留并登记结构体 DIE id；字段里的自引用/互递归指针
    // （`struct Node { next: *const Node }`、A↔B）可立即指向它（LLVM metadata 允许前向引用），
    // 本函数返回前一定把 `!{cid}` 定义推入 dbg_meta。
    let cid = *next;
    *next += 1;
    struct_ids.insert(name.clone(), cid);
    let mut offset = 0u64;
    let mut members = Vec::new();
    let mut member_defs: Vec<String> = Vec::new();
    for field in &def.fields {
        let fl = types.layout_of(field.ty);
        if !def.packed {
            offset = debug_align_up(offset, fl.align.max(1));
        }
        let Some(fid) = debug_type_id(
            types,
            field.ty,
            dbg_meta,
            next,
            ty_ids,
            ptr_ids,
            struct_ids,
            depth + 1,
        ) else {
            // 第 222 轮：某字段类型不可表示时保留已成功字段（partial，不假装缺失字段），
            // 仍发结构体 DIE——因为字段里可能已有指针引用了预留的 cid。
            break;
        };
        let mid = *next;
        *next += 1;
        let bits = fl.size * 8;
        let mut text = format!(
            "!{mid} = !DIDerivedType(tag: DW_TAG_member, name: \"{}\", baseType: !{fid}, size: {bits}",
            escape_meta(&field.name)
        );
        if offset > 0 {
            text.push_str(&format!(", offset: {}", offset * 8));
        }
        text.push(')');
        member_defs.push(text);
        members.push(mid);
        offset += fl.size;
    }
    dbg_meta.extend(member_defs);
    let elems = members
        .iter()
        .map(|m| format!("!{m}"))
        .collect::<Vec<_>>()
        .join(", ");
    let list_id = *next;
    *next += 1;
    dbg_meta.push(format!("!{list_id} = !{{{elems}}}"));
    dbg_meta.push(format!(
        "!{cid} = distinct !DICompositeType(tag: DW_TAG_structure_type, name: \"{}\", size: {}, elements: !{list_id})",
        escape_meta(&name),
        types.layout_of(ty).size * 8
    ));
    Some(cid)
}

/// 非参数局部变量的“声明行”：第一条写它的 `Assign` 所在行（没有写入就不发变量，
/// 免得 DAP 显示未初始化的栈垃圾）。
fn first_assign_line(f: &MirFn, stmt_lines: &[Vec<u32>], local: u32) -> Option<u32> {
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            if let Statement::Assign { place, .. } = stmt {
                if place.local.0 == local && place.projections.is_empty() {
                    let line = stmt_lines
                        .get(bi)
                        .and_then(|l| l.get(si))
                        .copied()
                        .unwrap_or(0);
                    if line > 0 {
                        return Some(line);
                    }
                }
            }
        }
    }
    None
}

pub fn emit_module_opts(
    mir: &Mir,
    types: &TypeTable,
    triple: &str,
    datalayout: &str,
    opts: CodegenOptions,
) -> String {
    emit_module_opts_debug(mir, types, triple, datalayout, opts, None)
}

pub fn emit_module_opts_debug(
    mir: &Mir,
    types: &TypeTable,
    triple: &str,
    datalayout: &str,
    opts: CodegenOptions,
    debug: Option<DebugSource>,
) -> String {
    let mut out = String::new();

    out.push_str(&format!("target datalayout = \"{datalayout}\"\n"));
    out.push_str(&format!("target triple = \"{triple}\"\n\n"));

    out.push_str("declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)\n");
    // L8b-4：分配器内建映射到 CRT（host 目标静态 CRT 已含 malloc/free）。
    // B2-R3（GAP-07 第十二刀）：用户用 `#[no_mangle] extern "C" fn malloc/free` **自带分配器**时，
    // 不能再发 `declare @malloc/@free`——clang 对 `.ll` 输入里「declare + define 同名 libc 函数」报
    // `invalid redefinition of function 'malloc'`（C→IR 无 declare 则允许）。因此检测用户定义并省掉 declare；
    // 符号名一致（`no_mangle`/`extern "C"`）时调用仍能解析到用户定义。64 位无用户分配器时行为不变。
    let user_sym = |sym: &str| {
        mir.fns
            .iter()
            .any(|f| (f.no_mangle || f.is_extern_c) && f.name == sym)
    };
    if !user_sym("malloc") {
        out.push_str("declare ptr @malloc(i64)\n");
    }
    if !user_sym("free") {
        out.push_str("declare void @free(ptr)\n");
    }
    if debug.is_some() {
        // 第 162 轮（DAP 局部变量/参数）：`llvm.dbg.declare` 把入口 alloca 绑到 DILocalVariable。
        out.push_str("declare void @llvm.dbg.declare(metadata, metadata, metadata)\n");
    }
    // B2-R3（GAP-07 第十二刀）：`@__man_string_from` / `@__man_alloc_checked` 必须排在**所有用户函数之后**——
    // `--freestanding` 链接脚本断言 `_start` 等于镜像基址（`.text` 顺序 = IR 定义顺序）；此前二者发在 `out`
    // 开头 → 任何 freestanding 程序只要用 `String::from`/`alloc` 就会让 `_start` 偏移非 0（32 位 QEMU 首次触发
    // `入口必须等于镜像基址：有符号排在 _start 前面`）。改收进 `late_helpers`，用户函数/handler 之后追加。
    let mut late_helpers = String::new();
    // L8b-6：String 的 `from(&str)` 需要把字节拷到堆上。只在真的用到时发，
    // 免得 freestanding 程序白带一个 `malloc` 依赖。
    if uses_str_to_owned(mir) {
        late_helpers.push_str(
            "define { i8*, i64, i64 } @__man_string_from(ptr %src, i64 %n) {\n\
             entry:\n\
             \x20 %cap = add i64 %n, 1\n\
             \x20 %buf = call ptr @malloc(i64 %cap)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %fail, label %loop\n\
             fail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %entry ], [ %i.next, %copy ]\n\
             \x20 %done = icmp uge i64 %i, %n\n\
             \x20 br i1 %done, label %finish, label %copy\n\
             copy:\n\
             \x20 %sp = getelementptr i8, ptr %src, i64 %i\n\
             \x20 %ch = load i8, ptr %sp\n\
             \x20 %dp = getelementptr i8, ptr %buf, i64 %i\n\
             \x20 store i8 %ch, ptr %dp\n\
             \x20 %i.next = add i64 %i, 1\n\
             \x20 br label %loop\n\
             finish:\n\
             \x20 %s0 = insertvalue { i8*, i64, i64 } undef, ptr %buf, 0\n\
             \x20 %s1 = insertvalue { i8*, i64, i64 } %s0, i64 %n, 1\n\
             \x20 %s2 = insertvalue { i8*, i64, i64 } %s1, i64 %cap, 2\n\
             \x20 ret { i8*, i64, i64 } %s2\n\
             }\n\n",
        );
    }
    // 2027-01-02 GL-08/GL-11c：`String::try_from`/`string_try_from`——可失败拷贝。
    // malloc 失败或长度 `usize::MAX`（+1 溢出）返回 `{false, null, 0, 0}`，不 panic。
    if uses_str_try_to_owned(mir) {
        late_helpers.push_str(
            "define { i1, ptr, i64, i64 } @__man_string_try_from(ptr %src, i64 %n) {\n\
             entry:\n\
             \x20 %ovf = icmp eq i64 %n, -1\n\
             \x20 br i1 %ovf, label %fail, label %alloc\n\
             alloc:\n\
             \x20 %cap = add i64 %n, 1\n\
             \x20 %buf = call ptr @malloc(i64 %cap)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %fail, label %loop\n\
             fail:\n\
             \x20 %f0 = insertvalue { i1, ptr, i64, i64 } undef, i1 false, 0\n\
             \x20 %f1 = insertvalue { i1, ptr, i64, i64 } %f0, ptr null, 1\n\
             \x20 %f2 = insertvalue { i1, ptr, i64, i64 } %f1, i64 0, 2\n\
             \x20 %f3 = insertvalue { i1, ptr, i64, i64 } %f2, i64 0, 3\n\
             \x20 ret { i1, ptr, i64, i64 } %f3\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %alloc ], [ %i.next, %copy ]\n\
             \x20 %done = icmp uge i64 %i, %n\n\
             \x20 br i1 %done, label %finish, label %copy\n\
             copy:\n\
             \x20 %sp = getelementptr i8, ptr %src, i64 %i\n\
             \x20 %ch = load i8, ptr %sp\n\
             \x20 %dp = getelementptr i8, ptr %buf, i64 %i\n\
             \x20 store i8 %ch, ptr %dp\n\
             \x20 %i.next = add i64 %i, 1\n\
             \x20 br label %loop\n\
             finish:\n\
             \x20 %s0 = insertvalue { i1, ptr, i64, i64 } undef, i1 true, 0\n\
             \x20 %s1 = insertvalue { i1, ptr, i64, i64 } %s0, ptr %buf, 1\n\
             \x20 %s2 = insertvalue { i1, ptr, i64, i64 } %s1, i64 %n, 2\n\
             \x20 %s3 = insertvalue { i1, ptr, i64, i64 } %s2, i64 %cap, 3\n\
             \x20 ret { i1, ptr, i64, i64 } %s3\n\
             }\n\n",
        );
    }
    // G8-0（GAP-17）：`alloc(size, align)` 的不可恢复 OOM → panic（有定义失败；24 章 §5.3）。
    // 只在使用 `alloc` 内建时才发，freestanding 默认不白带 malloc 依赖。
    if uses_alloc_builtin(mir) {
        late_helpers.push_str(
            "define ptr @__man_alloc_checked(i64 %n) {\n\
             entry:\n\
             \x20 %p = call ptr @malloc(i64 %n)\n\
             \x20 %isnull = icmp eq ptr %p, null\n\
             \x20 br i1 %isnull, label %fail, label %ok\n\
             fail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 ret ptr %p\n\
             }\n\n",
        );
    }
    // 2027-01-02 GL-08/GL-11c：`alloc_zeroed(size, align)` 的零初始化 helper（malloc 失败同 alloc panic）。
    // 只在用到 `alloc_zeroed` 时发；`llvm.memset` 仅在此声明，避免未使用声明。
    if uses_alloc_zeroed_builtin(mir) {
        late_helpers.push_str(
            "declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)\n\n\
             define ptr @__man_alloc_zeroed_checked(i64 %n) {\n\
             entry:\n\
             \x20 %p = call ptr @__man_alloc_checked(i64 %n)\n\
             \x20 call void @llvm.memset.p0.i64(ptr %p, i8 0, i64 %n, i1 false)\n\
             \x20 ret ptr %p\n\
             }\n\n",
        );
    }
    // ====================== GL-08（2027-01-02）：host std 运行时首切片 helper ======================
    // 仅 64 位有 OS 目标（resolver 已门控）且程序实际调用 `std::…` 时发；引用 libc
    // fopen/fread/fwrite/fclose/getenv/strlen/time/exit 与现有 malloc/free。读取类先做 UTF-8 校验，
    // 失败返回 Option::None（不把非法 UTF-8 放进 String）；不可恢复的 OOM 走既有 panic 路径。
    let std_env = std_runtime_used(mir, "env.var");
    let std_read_string_result = std_runtime_used(mir, "fs.read_to_string_result");
    let std_read = std_runtime_used(mir, "fs.read_to_string") || std_read_string_result;
    let std_readdir_result = std_runtime_used(mir, "fs.read_dir_result");
    let std_readdir = std_runtime_used(mir, "fs.read_dir") || std_readdir_result;
    let std_str_chars = std_runtime_used(mir, "str.chars");
    let std_str_char_indices = std_runtime_used(mir, "str.char_indices");
    let std_str_bytes = std_runtime_used(mir, "str.bytes");
    let std_str_unicode = std_str_chars || std_str_char_indices || std_str_bytes;
    let std_append_result = std_runtime_used(mir, "fs.append_string_result");
    let std_append = std_runtime_used(mir, "fs.append_string") || std_append_result;
    let std_write_string_result = std_runtime_used(mir, "fs.write_string_result");
    let std_write_result = std_runtime_used(mir, "fs.write_result") || std_write_string_result;
    let std_write = std_runtime_used(mir, "fs.write_string")
        || std_runtime_used(mir, "fs.write")
        || std_write_result;
    let std_read_result = std_runtime_used(mir, "fs.read_result");
    let std_readbytes = std_runtime_used(mir, "fs.read") || std_read_result;
    let std_file_open_result = std_runtime_used(mir, "fs.open_result");
    let std_file_open = std_runtime_used(mir, "fs.open")
        || std_runtime_used(mir, "fs.open_mode")
        || std_runtime_used(mir, "fs.create")
        || std_file_open_result;
    let std_file_read_result = std_runtime_used(mir, "fs.read_some_result");
    let std_file_read = std_runtime_used(mir, "fs.read_some") || std_file_read_result;
    let std_file_write_result = std_runtime_used(mir, "fs.write_some_result");
    let std_file_write = std_runtime_used(mir, "fs.write_some") || std_file_write_result;
    let std_file_flush_result = std_runtime_used(mir, "fs.flush_file_result");
    let std_file_flush = std_runtime_used(mir, "fs.flush_file") || std_file_flush_result;
    let std_file_close_result = std_runtime_used(mir, "fs.close_file_result");
    let std_file_drop = (0..types.len()).any(|i| is_file_struct(types, TyId(i as u32)));
    let std_file_close =
        std_runtime_used(mir, "fs.close_file") || std_file_close_result || std_file_drop;
    let std_file =
        std_file_open || std_file_read || std_file_write || std_file_flush || std_file_close;
    let std_metadata_result = std_runtime_used(mir, "fs.metadata_result");
    let std_metadata = std_runtime_used(mir, "fs.metadata") || std_metadata_result;
    let std_file_size_result = std_runtime_used(mir, "fs.file_size_result");
    let std_file_size =
        std_runtime_used(mir, "fs.file_size") || std_metadata || std_file_size_result;
    let std_is_dir = std_runtime_used(mir, "fs.is_dir") || std_metadata;
    let std_is_file = std_runtime_used(mir, "fs.is_file");
    let std_is_symlink = std_runtime_used(mir, "fs.is_symlink") || std_metadata;
    let std_stat = std_file_size || std_is_dir || std_is_file || std_is_symlink;
    let std_alloc_try = std_runtime_used(mir, "alloc.try_alloc");
    let std_alloc_try_zeroed = std_runtime_used(mir, "alloc.try_alloc_zeroed");
    let std_alloc_result =
        std_runtime_used(mir, "alloc.alloc") || std_runtime_used(mir, "alloc.alloc_zeroed");
    let std_alloc_layout_try = std_runtime_used(mir, "alloc.layout_try_new");
    let std_alloc_realloc = std_runtime_used(mir, "alloc.realloc");
    let std_alloc_pool = std_runtime_used(mir, "alloc.pool_new")
        || std_runtime_used(mir, "alloc.pool_alloc")
        || std_runtime_used(mir, "alloc.pool_free");
    let std_alloc = std_alloc_try
        || std_alloc_try_zeroed
        || std_alloc_result
        || std_alloc_realloc
        || std_alloc_pool;
    let std_region_try_alloc = std_runtime_used(mir, "alloc.region_try_alloc");
    let std_region_alloc = std_runtime_used(mir, "alloc.region_alloc") || std_region_try_alloc;
    let std_time = std_runtime_used(mir, "time.unix_seconds");
    let std_exit = std_runtime_used(mir, "process.exit");
    let std_setvar_result = std_runtime_used(mir, "env.set_var_result");
    let std_setvar = std_runtime_used(mir, "env.set_var") || std_setvar_result;
    let std_remove_result = std_runtime_used(mir, "fs.remove_result");
    let std_remove = std_runtime_used(mir, "fs.remove") || std_remove_result;
    let std_rename_result = std_runtime_used(mir, "fs.rename_result");
    let std_rename = std_runtime_used(mir, "fs.rename") || std_rename_result;
    let std_copy_result = std_runtime_used(mir, "fs.copy_result");
    let std_copy = std_runtime_used(mir, "fs.copy") || std_copy_result;
    let std_createdir_result = std_runtime_used(mir, "fs.create_dir_result");
    let std_removedir_result = std_runtime_used(mir, "fs.remove_dir_result");
    let std_ioprint_result = std_runtime_used(mir, "io.print_result");
    let std_ioeprint_result = std_runtime_used(mir, "io.eprint_result");
    let std_ioprint = std_runtime_used(mir, "io.print") || std_ioprint_result;
    let std_ioeprint = std_runtime_used(mir, "io.eprint") || std_ioeprint_result;
    let std_ioflush_result = std_runtime_used(mir, "io.flush_result");
    let std_ioflush = std_runtime_used(mir, "io.flush") || std_ioflush_result;
    let std_iostdout = std_runtime_used(mir, "io.stdout");
    let std_iostderr = std_runtime_used(mir, "io.stderr");
    let std_iostdin = std_runtime_used(mir, "io.stdin");
    let std_iowriteall_result = std_runtime_used(mir, "io.write_all_result");
    let std_removevar_result = std_runtime_used(mir, "env.remove_var_result");
    let std_currentdir_result = std_runtime_used(mir, "env.current_dir_result");
    let std_setcurdir_result = std_runtime_used(mir, "env.set_current_dir_result");
    let std_io_error_from_last = std_runtime_used(mir, "io.error_from_last");
    let std_iolasterror = std_runtime_used(mir, "io.last_error")
        || std_io_error_from_last
        || std_runtime_used(mir, "ffi.errno")
        || std_runtime_used(mir, "ffi.set_errno")
        || std_file_open_result
        || std_read_result
        || std_read_string_result
        || std_write_result
        || std_metadata_result
        || std_remove_result
        || std_rename_result
        || std_copy_result
        || std_createdir_result
        || std_removedir_result
        || std_readdir_result
        || std_append_result
        || std_file_read_result
        || std_file_write_result
        || std_file_flush_result
        || std_file_close_result
        || std_iowriteall_result
        || std_ioflush_result
        || std_ioprint_result
        || std_ioeprint_result
        || std_setvar_result
        || std_removevar_result
        || std_currentdir_result
        || std_setcurdir_result;
    let std_ioerrmsg = std_runtime_used(mir, "io.error_message");
    let std_io_error = std_runtime_used(mir, "io.error_from_code")
        || std_io_error_from_last
        || std_file_open_result
        || std_read_result
        || std_read_string_result
        || std_write_result
        || std_metadata_result
        || std_remove_result
        || std_rename_result
        || std_copy_result
        || std_createdir_result
        || std_removedir_result
        || std_readdir_result
        || std_append_result
        || std_file_read_result
        || std_file_write_result
        || std_file_flush_result
        || std_file_close_result
        || std_iowriteall_result
        || std_ioflush_result
        || std_ioprint_result
        || std_ioeprint_result
        || std_setvar_result
        || std_removevar_result
        || std_currentdir_result
        || std_setcurdir_result;
    let std_ioreadline = std_runtime_used(mir, "io.read_line");
    let std_iowriteall = std_runtime_used(mir, "io.write_all") || std_iowriteall_result;
    let std_io = std_ioprint
        || std_ioeprint
        || std_ioflush
        || std_iostdout
        || std_iostderr
        || std_iostdin
        || std_ioreadline;
    let std_removevar = std_runtime_used(mir, "env.remove_var") || std_removevar_result;
    let std_exists = std_runtime_used(mir, "fs.exists");
    let std_sleep = std_runtime_used(mir, "time.sleep_ms");
    let std_createdir = std_runtime_used(mir, "fs.create_dir") || std_createdir_result;
    let std_removedir = std_runtime_used(mir, "fs.remove_dir") || std_removedir_result;
    let std_unixmillis = std_runtime_used(mir, "time.unix_millis");
    let std_currentdir = std_runtime_used(mir, "env.current_dir") || std_currentdir_result;
    let std_setcurdir = std_runtime_used(mir, "env.set_current_dir") || std_setcurdir_result;
    let std_vars = std_runtime_used(mir, "env.vars");
    let std_args = std_runtime_used(mir, "process.args");
    let std_tls_dtor = std_runtime_used(mir, "thread.tls_alloc_dtor");
    let std_thread = std_runtime_used(mir, "thread.spawn")
        || std_runtime_used(mir, "thread.join")
        || std_runtime_used(mir, "thread.spawn_value")
        || std_runtime_used(mir, "thread.join_value")
        || std_runtime_used(mir, "thread.detach")
        || std_runtime_used(mir, "thread.tls_alloc")
        || std_runtime_used(mir, "thread.tls_set")
        || std_runtime_used(mir, "thread.tls_get")
        || std_runtime_used(mir, "thread.tls_free")
        || std_tls_dtor;
    let std_mutex_guard = std_runtime_used(mir, "sync.mutex_lock_guard");
    let std_sync = std_runtime_used(mir, "sync.mutex_new")
        || std_runtime_used(mir, "sync.mutex_lock")
        || std_runtime_used(mir, "sync.mutex_unlock")
        || std_runtime_used(mir, "sync.mutex_free")
        || std_runtime_used(mir, "sync.condvar_new")
        || std_runtime_used(mir, "sync.condvar_wait")
        || std_runtime_used(mir, "sync.condvar_signal")
        || std_runtime_used(mir, "sync.condvar_broadcast")
        || std_runtime_used(mir, "sync.condvar_free")
        || std_mutex_guard;
    let std_event = std_runtime_used(mir, "event.loop_new")
        || std_runtime_used(mir, "event.loop_post")
        || std_runtime_used(mir, "event.loop_poll")
        || std_runtime_used(mir, "event.loop_try_poll")
        || std_runtime_used(mir, "event.loop_close")
        || std_runtime_used(mir, "event.loop_free");
    let std_ffi_cstr_len = std_runtime_used(mir, "ffi.cstr_len");
    let std_ffi_cstr_string = std_runtime_used(mir, "ffi.cstr_to_string");
    let std_ffi_abi_check = std_runtime_used(mir, "ffi.abi_check");
    let std_ffi_set_errno = std_runtime_used(mir, "ffi.set_errno");
    let std_ffi = std_ffi_cstr_len || std_ffi_cstr_string || std_ffi_abi_check;
    let std_locale_needed = std_env
        || std_read
        || std_readbytes
        || std_write
        || std_setvar
        || std_remove
        || std_rename
        || std_copy
        || std_removevar
        || std_append
        || std_exists
        || std_createdir
        || std_removedir
        || std_currentdir
        || std_setcurdir
        || std_file_open
        || std_ioerrmsg
        || std_stat;
    // Windows（UCRT）：narrow 路径按当前 locale 解释——先 `setlocale(LC_ALL=0, ".UTF-8")`
    // 让 `fopen`/`getenv` 接受 UTF-8 字节（Windows 10+ UCRT 支持）；Linux 的 fopen 本就按字节=UTF-8。
    let std_win = triple.contains("windows");
    if std_locale_needed
        || std_time
        || std_exit
        || std_io
        || std_sleep
        || std_unixmillis
        || std_vars
        || std_file
        || std_alloc
        || std_alloc_layout_try
        || std_region_alloc
        || std_iowriteall
        || std_iolasterror
        || std_ioerrmsg
        || std_io_error
        || std_args
        || std_readdir
        || std_str_unicode
        || std_thread
        || std_sync
        || std_event
        || std_ffi
    {
        let mut decls = String::new();
        if std_env {
            decls.push_str("declare ptr @getenv(ptr)\n");
        }
        if std_env
            || std_currentdir
            || (std_vars && !std_win)
            || std_ioerrmsg
            || (std_readdir && !std_win)
        {
            decls.push_str("declare i64 @strlen(ptr)\n");
        }
        if std_read
            || std_readbytes
            || std_write
            || std_copy
            || std_append
            || std_exists
            || std_file_open
            || std_file_close
            || std_copy
            || (std_args && !std_win)
        {
            decls.push_str("declare ptr @fopen(ptr, ptr)\ndeclare i32 @fclose(ptr)\n");
        }
        if std_read || std_readbytes || std_file_read || std_copy || (std_args && !std_win) {
            decls.push_str("declare i64 @fread(ptr, i64, i64, ptr)\n");
        }
        let w_auto = mir_declares_fwrite(mir, types);
        if (std_write || std_io || std_file_write || std_iowriteall || std_copy) && !w_auto {
            decls.push_str("declare i64 @fwrite(ptr, i64, i64, ptr)\n");
        }
        if (std_io || std_file_flush) && !w_auto {
            decls.push_str("declare i32 @fflush(ptr)\n");
        }
        if std_file_read || std_file_write || std_iowriteall || std_copy {
            decls.push_str("declare i32 @ferror(ptr)\n");
        }
        if (std_setvar || std_removevar) && std_win {
            decls.push_str("declare i32 @_putenv_s(ptr, ptr)\n");
        }
        if std_setvar && !std_win {
            decls.push_str("declare i32 @setenv(ptr, ptr, i32)\n");
        }
        if std_removevar && !std_win {
            decls.push_str("declare i32 @unsetenv(ptr)\n");
        }
        if std_sleep {
            decls.push_str(if std_win {
                "declare void @Sleep(i32)\n"
            } else {
                "declare i32 @nanosleep(ptr, ptr)\n"
            });
        }
        if std_remove {
            decls.push_str("declare i32 @remove(ptr)\n");
        }
        if std_rename {
            decls.push_str("declare i32 @rename(ptr, ptr)\n");
        }
        if std_createdir {
            decls.push_str(if std_win {
                "declare i32 @_mkdir(ptr)\n"
            } else {
                "declare i32 @mkdir(ptr, i32)\n"
            });
        }
        if std_removedir {
            decls.push_str(if std_win {
                "declare i32 @_rmdir(ptr)\n"
            } else {
                "declare i32 @rmdir(ptr)\n"
            });
        }
        if std_currentdir {
            decls.push_str(if std_win {
                "declare ptr @_getcwd(ptr, i32)\n"
            } else {
                "declare ptr @getcwd(ptr, i64)\n"
            });
        }
        if std_setcurdir {
            decls.push_str(if std_win {
                "declare i32 @_chdir(ptr)\n"
            } else {
                "declare i32 @chdir(ptr)\n"
            });
        }
        if std_unixmillis {
            decls.push_str(if std_win {
                "declare i32 @_timespec64_get(ptr, i32)\n"
            } else {
                "declare i32 @timespec_get(ptr, i32)\n"
            });
        }
        if (std_args || std_vars || std_readdir) && std_win {
            decls.push_str(
                "declare i32 @WideCharToMultiByte(i32, i32, ptr, i32, ptr, i32, ptr, ptr)\n",
            );
        }
        if std_args && std_win {
            // Windows 命令行本身是 UTF-16：用壳层的 GetCommandLineW + CommandLineToArgvW
            // 拿完整 Unicode argv（窄 __p___argv 是 ANSI 代码页，中文路径会被当成非法
            // UTF-8 丢掉），再用 kernel32 的 WideCharToMultiByte 转成 UTF-8。
            // 只在本模块用到 process.args 时声明（shell32 的链接选项见模块尾的
            // `!llvm.linker.options`，等价于 `#pragma comment(lib, "shell32.lib")`）。
            decls.push_str(
                "declare ptr @GetCommandLineW()\n\
                 declare ptr @CommandLineToArgvW(ptr, ptr)\n\
                 declare ptr @LocalFree(ptr)\n",
            );
        }
        if (std_vars || std_readdir) && std_win {
            // 环境块是 UTF-16（GetEnvironmentStringsW），逐项转 UTF-8 后再按 '=' 切分。
            decls.push_str(
                "declare ptr @GetEnvironmentStringsW()\n\
                 declare i32 @FreeEnvironmentStringsW(ptr)\n\
                 declare i64 @wcslen(ptr)\n",
            );
        }
        if std_vars && !std_win {
            // POSIX：`char **environ`（以 NULL 结尾的 "K=V" 字节串数组）。
            decls.push_str("@environ = external global ptr\n");
        }
        if std_io {
            if std_win {
                decls.push_str("declare ptr @__acrt_iob_func(i32)\n");
            } else {
                decls.push_str(
                    "@stdin = external global ptr\n@stdout = external global ptr\n@stderr = external global ptr\n",
                );
            }
        }
        if std_iolasterror {
            decls.push_str(if std_win {
                "declare ptr @_errno()\n"
            } else {
                "declare ptr @__errno_location()\n"
            });
        }
        if std_ioerrmsg {
            decls.push_str("declare ptr @strerror(i32)\n");
        }
        if (std_readdir || std_is_symlink) && std_win {
            decls.push_str(
                "declare ptr @FindFirstFileW(ptr, ptr)\n\
                 declare i32 @FindNextFileW(ptr, ptr)\n\
                 declare i32 @FindClose(ptr)\n\
                 declare i32 @MultiByteToWideChar(i32, i32, ptr, i32, ptr, i32)\n",
            );
        }
        if std_readdir && std_win {
            decls.push_str("declare i32 @GetLastError()\n");
            if !std_iolasterror {
                decls.push_str("declare ptr @_errno()\n");
            }
        }
        if std_is_symlink && std_win {
            decls.push_str("declare i32 @GetFileAttributesW(ptr)\n");
        }
        if std_readdir && !std_win {
            decls.push_str(
                "declare ptr @opendir(ptr)\n\
                 declare ptr @readdir(ptr)\n\
                 declare i32 @closedir(ptr)\n",
            );
        }
        if std_stat {
            decls.push_str(if std_win {
                "declare i32 @_stat64(ptr, ptr)\n"
            } else {
                "declare i32 @stat(ptr, ptr)\n"
            });
        }
        if std_is_symlink && !std_win {
            decls.push_str("declare i32 @lstat(ptr, ptr)\n");
        }
        if std_ioreadline {
            decls.push_str("declare i32 @fgetc(ptr)\n");
        }
        if std_thread {
            decls.push_str(if std_win {
                "declare ptr @CreateThread(ptr, i64, ptr, ptr, i32, ptr)\n\
                 declare i32 @WaitForSingleObject(ptr, i32)\n\
                 declare i32 @CloseHandle(ptr)\n\
                 declare i32 @TlsAlloc()\n\
                 declare i32 @TlsSetValue(i32, ptr)\n\
                 declare ptr @TlsGetValue(i32)\n\
                 declare i32 @TlsFree(i32)\n\
                 declare i32 @FlsAlloc(ptr)\n\
                 declare i32 @FlsSetValue(i32, ptr)\n\
                 declare ptr @FlsGetValue(i32)\n\
                 declare i32 @FlsFree(i32)\n"
            } else {
                "declare i32 @pthread_create(ptr, ptr, ptr, ptr)\n\
                 declare i32 @pthread_join(i64, ptr)\n\
                 declare i32 @pthread_detach(i64)\n\
                 declare i32 @pthread_key_create(ptr, ptr)\n\
                 declare i32 @pthread_setspecific(i32, ptr)\n\
                 declare ptr @pthread_getspecific(i32)\n\
                 declare i32 @pthread_key_delete(i32)\n"
            });
            decls.push_str("@__man_tls_dtors = internal global [1024 x ptr] zeroinitializer\n");
        }
        if std_sync || std_event {
            decls.push_str(if std_win {
                "declare void @InitializeCriticalSection(ptr)\n\
                 declare void @EnterCriticalSection(ptr)\n\
                 declare void @LeaveCriticalSection(ptr)\n\
                 declare void @DeleteCriticalSection(ptr)\n\
                 declare void @InitializeConditionVariable(ptr)\n\
                 declare i32 @SleepConditionVariableCS(ptr, ptr, i32)\n\
                 declare void @WakeConditionVariable(ptr)\n\
                 declare void @WakeAllConditionVariable(ptr)\n"
            } else {
                "declare i32 @pthread_mutex_init(ptr, ptr)\n\
                 declare i32 @pthread_mutex_lock(ptr)\n\
                 declare i32 @pthread_mutex_unlock(ptr)\n\
                 declare i32 @pthread_mutex_destroy(ptr)\n\
                 declare i32 @pthread_cond_init(ptr, ptr)\n\
                 declare i32 @pthread_cond_wait(ptr, ptr)\n\
                 declare i32 @pthread_cond_signal(ptr)\n\
                 declare i32 @pthread_cond_broadcast(ptr)\n\
                 declare i32 @pthread_cond_destroy(ptr)\n"
            });
        }
        if std_time {
            decls.push_str("declare i64 @time(ptr)\n");
        }
        if std_exit {
            decls.push_str("declare void @exit(i32)\n");
        }
        let locale_line = if std_win && std_locale_needed {
            decls.push_str("declare ptr @setlocale(i32, ptr)\n");
            "  %loc = call ptr @setlocale(i32 0, ptr @.std.locale)\n"
        } else {
            ""
        };
        late_helpers.push_str(&decls);
        late_helpers.push('\n');
        if std_win && std_locale_needed {
            late_helpers.push_str(
                "@.std.locale = private unnamed_addr constant [7 x i8] c\".UTF-8\\00\"\n\n",
            );
        }
        if std_win && std_removevar {
            late_helpers
                .push_str("@.std.empty = private unnamed_addr constant [1 x i8] c\"\\00\"\n\n");
        }
        if std_thread {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                if std_win {
                    late_helpers.push_str(&fill(
                        r#"define i32 @__man_std_thread_trampoline(ptr %arg) {
entry:
  %fp = load ptr, ptr %arg
  call void %fp()
  call void @free(ptr %arg)
  ret i32 0
}

define void @__man_std_thread_spawn(ptr %out, ptr %fn) {
entry:
  %arg = call ptr @malloc(i64 8)
  %nul = icmp eq ptr %arg, null
  br i1 %nul, label %none, label %go
go:
  store ptr %fn, ptr %arg
  %h = call ptr @CreateThread(ptr null, i64 0, ptr @__man_std_thread_trampoline, ptr %arg, i32 0, ptr null)
  %bad = icmp eq ptr %h, null
  br i1 %bad, label %fail, label %some
some:
  %hi = ptrtoint ptr %h to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hi, ptr %pay
  ret void
fail:
  call void @free(ptr %arg)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_thread_join(i64 %h) {
entry:
  %p = inttoptr i64 %h to ptr
  %r = call i32 @WaitForSingleObject(ptr %p, i32 -1)
  %ok = icmp eq i32 %r, 0
  %c = call i32 @CloseHandle(ptr %p)
  ret i1 %ok
}

"#,
                    ));
                } else {
                    late_helpers.push_str(&fill(
                        r#"define ptr @__man_std_thread_trampoline(ptr %arg) {
entry:
  %fp = load ptr, ptr %arg
  call void %fp()
  call void @free(ptr %arg)
  ret ptr null
}

define void @__man_std_thread_spawn(ptr %out, ptr %fn) {
entry:
  %arg = call ptr @malloc(i64 8)
  %nul = icmp eq ptr %arg, null
  br i1 %nul, label %none, label %go
go:
  store ptr %fn, ptr %arg
  %tidp = alloca i64
  store i64 0, ptr %tidp
  %r = call i32 @pthread_create(ptr %tidp, ptr null, ptr @__man_std_thread_trampoline, ptr %arg)
  %bad = icmp ne i32 %r, 0
  br i1 %bad, label %fail, label %some
some:
  %tid = load i64, ptr %tidp
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %tid, ptr %pay
  ret void
fail:
  call void @free(ptr %arg)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_thread_join(i64 %tid) {
entry:
  %r = call i32 @pthread_join(i64 %tid, ptr null)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#,
                    ));
                }
            }
        }
        if std_thread && !std_tls_dtor {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                if std_win {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_tls_alloc(ptr %out) {
entry:
  %k = call i32 @TlsAlloc()
  %bad = icmp eq i32 %k, -1
  br i1 %bad, label %none, label %some
some:
  %ki = zext i32 %k to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %ki, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_tls_set(i64 %key, i64 %val) {
entry:
  %k32 = trunc i64 %key to i32
  %v1 = add i64 %val, 1
  %p = inttoptr i64 %v1 to ptr
  %r = call i32 @TlsSetValue(i32 %k32, ptr %p)
  %ok = icmp ne i32 %r, 0
  ret i1 %ok
}

define void @__man_std_tls_get(ptr %out, i64 %key) {
entry:
  %k32 = trunc i64 %key to i32
  %p = call ptr @TlsGetValue(i32 %k32)
  %z = icmp eq ptr %p, null
  br i1 %z, label %none, label %some
some:
  %pi = ptrtoint ptr %p to i64
  %v = sub i64 %pi, 1
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %v, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_tls_free(i64 %key) {
entry:
  %k32 = trunc i64 %key to i32
  %r = call i32 @TlsFree(i32 %k32)
  %ok = icmp ne i32 %r, 0
  ret i1 %ok
}

"#,
                    ));
                } else {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_tls_alloc(ptr %out) {
entry:
  %kp = alloca i32
  store i32 0, ptr %kp
  %r = call i32 @pthread_key_create(ptr %kp, ptr null)
  %bad = icmp ne i32 %r, 0
  br i1 %bad, label %none, label %some
some:
  %k32 = load i32, ptr %kp
  %ki = zext i32 %k32 to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %ki, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_tls_set(i64 %key, i64 %val) {
entry:
  %k32 = trunc i64 %key to i32
  %v1 = add i64 %val, 1
  %p = inttoptr i64 %v1 to ptr
  %r = call i32 @pthread_setspecific(i32 %k32, ptr %p)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

define void @__man_std_tls_get(ptr %out, i64 %key) {
entry:
  %k32 = trunc i64 %key to i32
  %p = call ptr @pthread_getspecific(i32 %k32)
  %z = icmp eq ptr %p, null
  br i1 %z, label %none, label %some
some:
  %pi = ptrtoint ptr %p to i64
  %v = sub i64 %pi, 1
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %v, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_tls_free(i64 %key) {
entry:
  %k32 = trunc i64 %key to i32
  %r = call i32 @pthread_key_delete(i32 %k32)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#,
                    ));
                }
            }
        }
        if std_thread && std_tls_dtor {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                if std_win {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_tls_dtor_cb(ptr %cell) {
entry:
  %isn = icmp eq ptr %cell, null
  br i1 %isn, label %done, label %do
do:
  %dtp = getelementptr i8, ptr %cell, i64 8
  %dtor = load ptr, ptr %dtp
  %nod = icmp eq ptr %dtor, null
  br i1 %nod, label %release, label %call
call:
  %v = load i64, ptr %cell
  call void %dtor(i64 %v)
  br label %release
release:
  call void @free(ptr %cell)
  ret void
done:
  ret void
}

define void @__man_std_tls_alloc_dtor(ptr %out, ptr %dtor) {
entry:
  %k = call i32 @FlsAlloc(ptr @__man_std_tls_dtor_cb)
  %bad0 = icmp eq i32 %k, -1
  %toolarge = icmp uge i32 %k, 1024
  %bad = or i1 %bad0, %toolarge
  br i1 %bad, label %none, label %some
some:
  %ki64 = zext i32 %k to i64
  %tp = getelementptr [1024 x ptr], ptr @__man_tls_dtors, i64 0, i64 %ki64
  store ptr %dtor, ptr %tp
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %ki64, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define void @__man_std_tls_alloc2(ptr %out) {
entry:
  call void @__man_std_tls_alloc_dtor(ptr %out, ptr null)
  ret void
}

define i1 @__man_std_tls_set2(i64 %key, i64 %val) {
entry:
  %ki = icmp uge i64 %key, 1024
  br i1 %ki, label %bad, label %go
go:
  %k32 = trunc i64 %key to i32
  %cell = call ptr @FlsGetValue(i32 %k32)
  %isnull = icmp eq ptr %cell, null
  br i1 %isnull, label %alloc, label %store
alloc:
  %newc = call ptr @malloc(i64 16)
  %an = icmp eq ptr %newc, null
  br i1 %an, label %bad, label %init
init:
  %tp = getelementptr [1024 x ptr], ptr @__man_tls_dtors, i64 0, i64 %key
  %dtor = load ptr, ptr %tp
  %dtp = getelementptr i8, ptr %newc, i64 8
  store ptr %dtor, ptr %dtp
  %set = call i32 @FlsSetValue(i32 %k32, ptr %newc)
  %setok = icmp ne i32 %set, 0
  br i1 %setok, label %storen, label %fail
fail:
  call void @free(ptr %newc)
  ret i1 false
storen:
  store i64 %val, ptr %newc
  ret i1 true
store:
  store i64 %val, ptr %cell
  ret i1 true
bad:
  ret i1 false
}

define void @__man_std_tls_get2(ptr %out, i64 %key) {
entry:
  %ki = icmp uge i64 %key, 1024
  br i1 %ki, label %none, label %go
go:
  %k32 = trunc i64 %key to i32
  %cell = call ptr @FlsGetValue(i32 %k32)
  %z = icmp eq ptr %cell, null
  br i1 %z, label %none, label %some
some:
  %v = load i64, ptr %cell
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %v, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_tls_free2(i64 %key) {
entry:
  %ki = icmp uge i64 %key, 1024
  br i1 %ki, label %bad, label %go
go:
  %k32 = trunc i64 %key to i32
  %cell = call ptr @FlsGetValue(i32 %k32)
  %n = icmp eq ptr %cell, null
  br i1 %n, label %del, label %fr
fr:
  %clr = call i32 @FlsSetValue(i32 %k32, ptr null)
  call void @free(ptr %cell)
  br label %del
del:
  %r = call i32 @FlsFree(i32 %k32)
  %ok = icmp ne i32 %r, 0
  %tp = getelementptr [1024 x ptr], ptr @__man_tls_dtors, i64 0, i64 %key
  store ptr null, ptr %tp
  ret i1 %ok
bad:
  ret i1 false
}

"#,
                    ));
                } else {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_tls_dtor_cb(ptr %cell) {
entry:
  %isn = icmp eq ptr %cell, null
  br i1 %isn, label %done, label %do
do:
  %dtp = getelementptr i8, ptr %cell, i64 8
  %dtor = load ptr, ptr %dtp
  %nod = icmp eq ptr %dtor, null
  br i1 %nod, label %release, label %call
call:
  %v = load i64, ptr %cell
  call void %dtor(i64 %v)
  br label %release
release:
  call void @free(ptr %cell)
  ret void
done:
  ret void
}

define void @__man_std_tls_alloc_dtor(ptr %out, ptr %dtor) {
entry:
  %kp = alloca i32
  store i32 0, ptr %kp
  %r = call i32 @pthread_key_create(ptr %kp, ptr @__man_std_tls_dtor_cb)
  %bad0 = icmp ne i32 %r, 0
  %k32 = load i32, ptr %kp
  %toolarge = icmp uge i32 %k32, 1024
  %bad = or i1 %bad0, %toolarge
  br i1 %bad, label %none, label %some
some:
  %ki64 = zext i32 %k32 to i64
  %tp = getelementptr [1024 x ptr], ptr @__man_tls_dtors, i64 0, i64 %ki64
  store ptr %dtor, ptr %tp
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %ki64, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define void @__man_std_tls_alloc2(ptr %out) {
entry:
  call void @__man_std_tls_alloc_dtor(ptr %out, ptr null)
  ret void
}

define i1 @__man_std_tls_set2(i64 %key, i64 %val) {
entry:
  %ki = icmp uge i64 %key, 1024
  br i1 %ki, label %bad, label %go
go:
  %k32 = trunc i64 %key to i32
  %cell = call ptr @pthread_getspecific(i32 %k32)
  %isnull = icmp eq ptr %cell, null
  br i1 %isnull, label %alloc, label %store
alloc:
  %newc = call ptr @malloc(i64 16)
  %an = icmp eq ptr %newc, null
  br i1 %an, label %bad, label %init
init:
  %tp = getelementptr [1024 x ptr], ptr @__man_tls_dtors, i64 0, i64 %key
  %dtor = load ptr, ptr %tp
  %dtp = getelementptr i8, ptr %newc, i64 8
  store ptr %dtor, ptr %dtp
  %set = call i32 @pthread_setspecific(i32 %k32, ptr %newc)
  %setok = icmp eq i32 %set, 0
  br i1 %setok, label %storen, label %fail
fail:
  call void @free(ptr %newc)
  ret i1 false
storen:
  store i64 %val, ptr %newc
  ret i1 true
store:
  store i64 %val, ptr %cell
  ret i1 true
bad:
  ret i1 false
}

define void @__man_std_tls_get2(ptr %out, i64 %key) {
entry:
  %ki = icmp uge i64 %key, 1024
  br i1 %ki, label %none, label %go
go:
  %k32 = trunc i64 %key to i32
  %cell = call ptr @pthread_getspecific(i32 %k32)
  %z = icmp eq ptr %cell, null
  br i1 %z, label %none, label %some
some:
  %v = load i64, ptr %cell
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %v, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_tls_free2(i64 %key) {
entry:
  %ki = icmp uge i64 %key, 1024
  br i1 %ki, label %bad, label %go
go:
  %k32 = trunc i64 %key to i32
  %cell = call ptr @pthread_getspecific(i32 %k32)
  %n = icmp eq ptr %cell, null
  br i1 %n, label %del, label %fr
fr:
  %clr = call i32 @pthread_setspecific(i32 %k32, ptr null)
  call void @free(ptr %cell)
  br label %del
del:
  %r = call i32 @pthread_key_delete(i32 %k32)
  %ok = icmp eq i32 %r, 0
  %tp = getelementptr [1024 x ptr], ptr @__man_tls_dtors, i64 0, i64 %key
  store ptr null, ptr %tp
  ret i1 %ok
bad:
  ret i1 false
}

"#,
                    ));
                }
            }
        }
        if std_sync {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                if std_win {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_mutex_new(ptr %out) {
entry:
  %p = call ptr @malloc(i64 64)
  %nul = icmp eq ptr %p, null
  br i1 %nul, label %none, label %go
go:
  call void @InitializeCriticalSection(ptr %p)
  %hi = ptrtoint ptr %p to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hi, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_mutex_lock(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  call void @EnterCriticalSection(ptr %p)
  ret i1 true
bad:
  ret i1 false
}

define i1 @__man_std_mutex_unlock(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  call void @LeaveCriticalSection(ptr %p)
  ret i1 true
bad:
  ret i1 false
}

define i1 @__man_std_mutex_free(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  call void @DeleteCriticalSection(ptr %p)
  call void @free(ptr %p)
  ret i1 true
bad:
  ret i1 false
}

"#,
                    ));
                } else {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_mutex_new(ptr %out) {
entry:
  %p = call ptr @malloc(i64 64)
  %nul = icmp eq ptr %p, null
  br i1 %nul, label %none, label %go
go:
  %r = call i32 @pthread_mutex_init(ptr %p, ptr null)
  %bad = icmp ne i32 %r, 0
  br i1 %bad, label %fail, label %ok
fail:
  call void @free(ptr %p)
  br label %none
ok:
  %hi = ptrtoint ptr %p to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hi, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_mutex_lock(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  %r = call i32 @pthread_mutex_lock(ptr %p)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
bad:
  ret i1 false
}

define i1 @__man_std_mutex_unlock(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  %r = call i32 @pthread_mutex_unlock(ptr %p)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
bad:
  ret i1 false
}

define i1 @__man_std_mutex_free(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  %r = call i32 @pthread_mutex_destroy(ptr %p)
  %ok = icmp eq i32 %r, 0
  br i1 %ok, label %dofree, label %bad
dofree:
  call void @free(ptr %p)
  ret i1 true
bad:
  ret i1 false
}

"#,
                    ));
                }
            }
        }
        if std_sync {
            if std_mutex_guard {
                if let Some((pay, some_tag, none_tag)) = option_mutex_guard_layout(types) {
                    let fill = |h: &str| {
                        h.replace("__PAY__", &pay.to_string())
                            .replace("__SOME__", &some_tag.to_string())
                            .replace("__NONE__", &none_tag.to_string())
                    };
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_mutex_lock_guard(ptr %out, i64 %h) {
entry:
  %ok = call i1 @__man_std_mutex_lock(i64 %h)
  br i1 %ok, label %some, label %none
some:
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %h, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                    ));
                }
            }
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                if std_win {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_condvar_new(ptr %out) {
entry:
  %p = call ptr @malloc(i64 64)
  %nul = icmp eq ptr %p, null
  br i1 %nul, label %none, label %go
go:
  call void @InitializeConditionVariable(ptr %p)
  %hi = ptrtoint ptr %p to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hi, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_condvar_wait(i64 %cv, i64 %m) {
entry:
  %z1 = icmp eq i64 %cv, 0
  %z2 = icmp eq i64 %m, 0
  %z = or i1 %z1, %z2
  br i1 %z, label %bad, label %go
go:
  %cp = inttoptr i64 %cv to ptr
  %mp = inttoptr i64 %m to ptr
  %r = call i32 @SleepConditionVariableCS(ptr %cp, ptr %mp, i32 -1)
  %ok = icmp ne i32 %r, 0
  ret i1 %ok
bad:
  ret i1 false
}

define i1 @__man_std_condvar_signal(i64 %cv) {
entry:
  %z = icmp eq i64 %cv, 0
  br i1 %z, label %bad, label %go
go:
  %cp = inttoptr i64 %cv to ptr
  call void @WakeConditionVariable(ptr %cp)
  ret i1 true
bad:
  ret i1 false
}

define i1 @__man_std_condvar_broadcast(i64 %cv) {
entry:
  %z = icmp eq i64 %cv, 0
  br i1 %z, label %bad, label %go
go:
  %cp = inttoptr i64 %cv to ptr
  call void @WakeAllConditionVariable(ptr %cp)
  ret i1 true
bad:
  ret i1 false
}

define i1 @__man_std_condvar_free(i64 %cv) {
entry:
  %z = icmp eq i64 %cv, 0
  br i1 %z, label %bad, label %go
go:
  %cp = inttoptr i64 %cv to ptr
  call void @free(ptr %cp)
  ret i1 true
bad:
  ret i1 false
}

"#,
                    ));
                } else {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_condvar_new(ptr %out) {
entry:
  %p = call ptr @malloc(i64 64)
  %nul = icmp eq ptr %p, null
  br i1 %nul, label %none, label %go
go:
  %r = call i32 @pthread_cond_init(ptr %p, ptr null)
  %bad = icmp ne i32 %r, 0
  br i1 %bad, label %fail, label %ok
fail:
  call void @free(ptr %p)
  br label %none
ok:
  %hi = ptrtoint ptr %p to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hi, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_condvar_wait(i64 %cv, i64 %m) {
entry:
  %z1 = icmp eq i64 %cv, 0
  %z2 = icmp eq i64 %m, 0
  %z = or i1 %z1, %z2
  br i1 %z, label %bad, label %go
go:
  %cp = inttoptr i64 %cv to ptr
  %mp = inttoptr i64 %m to ptr
  %r = call i32 @pthread_cond_wait(ptr %cp, ptr %mp)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
bad:
  ret i1 false
}

define i1 @__man_std_condvar_signal(i64 %cv) {
entry:
  %z = icmp eq i64 %cv, 0
  br i1 %z, label %bad, label %go
go:
  %cp = inttoptr i64 %cv to ptr
  %r = call i32 @pthread_cond_signal(ptr %cp)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
bad:
  ret i1 false
}

define i1 @__man_std_condvar_broadcast(i64 %cv) {
entry:
  %z = icmp eq i64 %cv, 0
  br i1 %z, label %bad, label %go
go:
  %cp = inttoptr i64 %cv to ptr
  %r = call i32 @pthread_cond_broadcast(ptr %cp)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
bad:
  ret i1 false
}

define i1 @__man_std_condvar_free(i64 %cv) {
entry:
  %z = icmp eq i64 %cv, 0
  br i1 %z, label %bad, label %go
go:
  %cp = inttoptr i64 %cv to ptr
  %r = call i32 @pthread_cond_destroy(ptr %cp)
  %ok = icmp eq i32 %r, 0
  br i1 %ok, label %dofree, label %bad
dofree:
  call void @free(ptr %cp)
  ret i1 true
bad:
  ret i1 false
}

"#,
                    ));
                }
            }
        }
        if std_str_unicode {
            late_helpers.push_str(
                r#"define { i32, i64 } @__man_std_str_decode(ptr %s, i64 %len, i64 %pos) {
entry:
  %p = getelementptr i8, ptr %s, i64 %pos
  %b0 = load i8, ptr %p
  %b0i = zext i8 %b0 to i32
  %is1 = icmp ult i32 %b0i, 128
  br i1 %is1, label %ascii, label %chk2
ascii:
  %a0 = insertvalue { i32, i64 } undef, i32 %b0i, 0
  %a1 = insertvalue { i32, i64 } %a0, i64 1, 1
  ret { i32, i64 } %a1
chk2:
  %is2 = icmp ult i32 %b0i, 224
  br i1 %is2, label %two, label %chk3
two:
  %p1 = getelementptr i8, ptr %p, i64 1
  %b1 = load i8, ptr %p1
  %b1i = zext i8 %b1 to i32
  %c1 = and i32 %b1i, 63
  %m0 = and i32 %b0i, 31
  %h0 = shl i32 %m0, 6
  %cp2 = or i32 %h0, %c1
  %r20 = insertvalue { i32, i64 } undef, i32 %cp2, 0
  %r21 = insertvalue { i32, i64 } %r20, i64 2, 1
  ret { i32, i64 } %r21
chk3:
  %is3 = icmp ult i32 %b0i, 240
  br i1 %is3, label %three, label %four
three:
  %p1b = getelementptr i8, ptr %p, i64 1
  %b1b = load i8, ptr %p1b
  %b1bi = zext i8 %b1b to i32
  %p2 = getelementptr i8, ptr %p, i64 2
  %b2 = load i8, ptr %p2
  %b2i = zext i8 %b2 to i32
  %m2a = and i32 %b1bi, 63
  %m2b = and i32 %b2i, 63
  %sh1 = shl i32 %m2a, 6
  %low3 = or i32 %sh1, %m2b
  %m0b = and i32 %b0i, 15
  %hi3 = shl i32 %m0b, 12
  %cp3 = or i32 %hi3, %low3
  %r30 = insertvalue { i32, i64 } undef, i32 %cp3, 0
  %r31 = insertvalue { i32, i64 } %r30, i64 3, 1
  ret { i32, i64 } %r31
four:
  %p1c = getelementptr i8, ptr %p, i64 1
  %b1c = load i8, ptr %p1c
  %b1ci = zext i8 %b1c to i32
  %p2c = getelementptr i8, ptr %p, i64 2
  %b2c = load i8, ptr %p2c
  %b2ci = zext i8 %b2c to i32
  %p3 = getelementptr i8, ptr %p, i64 3
  %b3 = load i8, ptr %p3
  %b3i = zext i8 %b3 to i32
  %m3a = and i32 %b1ci, 63
  %m3b = and i32 %b2ci, 63
  %m3c = and i32 %b3i, 63
  %s3a = shl i32 %m3a, 12
  %s3b = shl i32 %m3b, 6
  %low4a = or i32 %s3a, %s3b
  %low4 = or i32 %low4a, %m3c
  %m0c = and i32 %b0i, 7
  %hi4 = shl i32 %m0c, 18
  %cp4 = or i32 %hi4, %low4
  %r40 = insertvalue { i32, i64 } undef, i32 %cp4, 0
  %r41 = insertvalue { i32, i64 } %r40, i64 4, 1
  ret { i32, i64 } %r41
}

define i64 @__man_std_str_char_count(ptr %s, i64 %len) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %i2, %body ]
  %cnt = phi i64 [ 0, %entry ], [ %cnt2, %body ]
  %done = icmp uge i64 %i, %len
  br i1 %done, label %finish, label %body
body:
  %d = call { i32, i64 } @__man_std_str_decode(ptr %s, i64 %len, i64 %i)
  %w = extractvalue { i32, i64 } %d, 1
  %i2 = add i64 %i, %w
  %cnt2 = add i64 %cnt, 1
  br label %loop
finish:
  ret i64 %cnt
}

"#,
            );
            if std_str_chars {
                late_helpers.push_str(
                    r#"define { ptr, i64, i64 } @__man_std_str_chars(ptr %s, i64 %len) {
entry:
  %n = call i64 @__man_std_str_char_count(ptr %s, i64 %len)
  %z = icmp eq i64 %n, 0
  br i1 %z, label %empty, label %alloc
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
alloc:
  %bytes = mul i64 %n, 4
  %bt = add i64 %n, 7
  %bits = lshr i64 %bt, 3
  %total = add i64 %bytes, %bits
  %arr = call ptr @__man_alloc_checked(i64 %total)
  %bptr = getelementptr i8, ptr %arr, i64 %bytes
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %alloc ], [ %zi1, %zbody ]
  %zdone = icmp uge i64 %zi, %bits
  br i1 %zdone, label %fillinit, label %zbody
zbody:
  %zp = getelementptr i8, ptr %bptr, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  br label %zloop
fillinit:
  br label %loop
loop:
  %i = phi i64 [ 0, %fillinit ], [ %i2, %body ]
  %pos = phi i64 [ 0, %fillinit ], [ %pos2, %body ]
  %done = icmp uge i64 %i, %n
  br i1 %done, label %finish, label %body
body:
  %d = call { i32, i64 } @__man_std_str_decode(ptr %s, i64 %len, i64 %pos)
  %cp = extractvalue { i32, i64 } %d, 0
  %w = extractvalue { i32, i64 } %d, 1
  %off = mul i64 %i, 4
  %ep = getelementptr i8, ptr %arr, i64 %off
  store i32 %cp, ptr %ep
  %bi = lshr i64 %i, 3
  %bp = getelementptr i8, ptr %bptr, i64 %bi
  %cur = load i8, ptr %bp
  %bit = and i64 %i, 7
  %bit8 = trunc i64 %bit to i8
  %mask = shl i8 1, %bit8
  %nbit = or i8 %cur, %mask
  store i8 %nbit, ptr %bp
  %i2 = add i64 %i, 1
  %pos2 = add i64 %pos, %w
  br label %loop
finish:
  %v0 = insertvalue { ptr, i64, i64 } undef, ptr %arr, 0
  %v1 = insertvalue { ptr, i64, i64 } %v0, i64 %n, 1
  %v2 = insertvalue { ptr, i64, i64 } %v1, i64 %n, 2
  ret { ptr, i64, i64 } %v2
}

"#,
                );
            }
            if std_str_char_indices {
                if let Some((stride, umoff, coff)) = vec_tuple_usize_char_layout(types) {
                    let ptr32 = types.target().pointer_bits == 32;
                    let upos = if ptr32 {
                        "  %pos32 = trunc i64 %pos to i32\n  store i32 %pos32, ptr %up\n"
                    } else {
                        "  store i64 %pos, ptr %up\n"
                    };
                    let helper =
                        r#"define { ptr, i64, i64 } @__man_std_str_char_indices(ptr %s, i64 %len) {
entry:
  %n = call i64 @__man_std_str_char_count(ptr %s, i64 %len)
  %z = icmp eq i64 %n, 0
  br i1 %z, label %empty, label %alloc
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
alloc:
  %bytes = mul i64 %n, __STRIDE__
  %bt = add i64 %n, 7
  %bits = lshr i64 %bt, 3
  %total = add i64 %bytes, %bits
  %arr = call ptr @__man_alloc_checked(i64 %total)
  %bptr = getelementptr i8, ptr %arr, i64 %bytes
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %alloc ], [ %zi1, %zbody ]
  %zdone = icmp uge i64 %zi, %bits
  br i1 %zdone, label %fillinit, label %zbody
zbody:
  %zp = getelementptr i8, ptr %bptr, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  br label %zloop
fillinit:
  br label %loop
loop:
  %i = phi i64 [ 0, %fillinit ], [ %i2, %body ]
  %pos = phi i64 [ 0, %fillinit ], [ %pos2, %body ]
  %done = icmp uge i64 %i, %n
  br i1 %done, label %finish, label %body
body:
  %d = call { i32, i64 } @__man_std_str_decode(ptr %s, i64 %len, i64 %pos)
  %cp = extractvalue { i32, i64 } %d, 0
  %w = extractvalue { i32, i64 } %d, 1
  %off = mul i64 %i, __STRIDE__
  %ep = getelementptr i8, ptr %arr, i64 %off
  %up = getelementptr i8, ptr %ep, i64 __UOFF__
__UPOS__  %cp_p = getelementptr i8, ptr %ep, i64 __COFF__
  store i32 %cp, ptr %cp_p
  %bi = lshr i64 %i, 3
  %bp = getelementptr i8, ptr %bptr, i64 %bi
  %cur = load i8, ptr %bp
  %bit = and i64 %i, 7
  %bit8 = trunc i64 %bit to i8
  %mask = shl i8 1, %bit8
  %nbit = or i8 %cur, %mask
  store i8 %nbit, ptr %bp
  %i2 = add i64 %i, 1
  %pos2 = add i64 %pos, %w
  br label %loop
finish:
  %v0 = insertvalue { ptr, i64, i64 } undef, ptr %arr, 0
  %v1 = insertvalue { ptr, i64, i64 } %v0, i64 %n, 1
  %v2 = insertvalue { ptr, i64, i64 } %v1, i64 %n, 2
  ret { ptr, i64, i64 } %v2
}

"#
                        .replace("__STRIDE__", &stride.to_string())
                        .replace("__UOFF__", &umoff.to_string())
                        .replace("__COFF__", &coff.to_string())
                        .replace("__UPOS__", upos);
                    late_helpers.push_str(&helper);
                }
            }
            if std_str_bytes {
                late_helpers.push_str(
                    r#"define { ptr, i64, i64 } @__man_std_str_bytes(ptr %s, i64 %len) {
entry:
  %z = icmp eq i64 %len, 0
  br i1 %z, label %empty, label %alloc
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
alloc:
  %bt = add i64 %len, 7
  %bits = lshr i64 %bt, 3
  %total = add i64 %len, %bits
  %arr = call ptr @__man_alloc_checked(i64 %total)
  %bptr = getelementptr i8, ptr %arr, i64 %len
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %alloc ], [ %zi1, %zbody ]
  %zdone = icmp uge i64 %zi, %bits
  br i1 %zdone, label %fillinit, label %zbody
zbody:
  %zp = getelementptr i8, ptr %bptr, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  br label %zloop
fillinit:
  br label %loop
loop:
  %i = phi i64 [ 0, %fillinit ], [ %i2, %body ]
  %done = icmp uge i64 %i, %len
  br i1 %done, label %finish, label %body
body:
  %sp = getelementptr i8, ptr %s, i64 %i
  %ch = load i8, ptr %sp
  %dp = getelementptr i8, ptr %arr, i64 %i
  store i8 %ch, ptr %dp
  %bi = lshr i64 %i, 3
  %bp = getelementptr i8, ptr %bptr, i64 %bi
  %cur = load i8, ptr %bp
  %bit = and i64 %i, 7
  %bit8 = trunc i64 %bit to i8
  %mask = shl i8 1, %bit8
  %nbit = or i8 %cur, %mask
  store i8 %nbit, ptr %bp
  %i2 = add i64 %i, 1
  br label %loop
finish:
  %v0 = insertvalue { ptr, i64, i64 } undef, ptr %arr, 0
  %v1 = insertvalue { ptr, i64, i64 } %v0, i64 %len, 1
  %v2 = insertvalue { ptr, i64, i64 } %v1, i64 %len, 2
  ret { ptr, i64, i64 } %v2
}

"#,
                );
            }
        }
        if std_read
            || std_readbytes
            || std_write
            || std_append
            || std_exists
            || std_file_open
            || (std_args && !std_win)
        {
            late_helpers.push_str(
                "@.std.mode.rb = private unnamed_addr constant [3 x i8] c\"rb\\00\"\n\
                 @.std.mode.wb = private unnamed_addr constant [3 x i8] c\"wb\\00\"\n\
                 @.std.mode.ab = private unnamed_addr constant [3 x i8] c\"ab\\00\"\n\
                 @.std.mode.rw = private unnamed_addr constant [4 x i8] c\"r+b\\00\"\n\
                 @.std.mode.wpb = private unnamed_addr constant [4 x i8] c\"w+b\\00\"\n\n",
            );
        }
        if std_args && !std_win {
            late_helpers.push_str(
                "@.std.proc.cmdline = private unnamed_addr constant [19 x i8] c\"/proc/self/cmdline\\00\"\n\n",
            );
        }
        if std_env || std_read || std_currentdir {
            if let Some((pay, some_tag, none_tag)) = option_string_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__LOCALE__", locale_line)
                };
                if std_env {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_env_var(ptr %out, ptr %name, i64 %nlen) {
entry:
__LOCALE__
  %n1 = add i64 %nlen, 1
  %buf = alloca i8, i64 %n1
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %name, i64 %nlen, i1 false)
  %end = getelementptr i8, ptr %buf, i64 %nlen
  store i8 0, ptr %end
  %v = call ptr @getenv(ptr %buf)
  %nul = icmp eq ptr %v, null
  br i1 %nul, label %none, label %check
check:
  %len = call i64 @strlen(ptr %v)
  %valid = call i1 @__man_utf8_valid(ptr %v, i64 %len)
  br i1 %valid, label %copy, label %none
copy:
  %r = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %v, i64 %len)
  %ok = extractvalue { i1, ptr, i64, i64 } %r, 0
  br i1 %ok, label %some, label %none
some:
  store i32 __SOME__, ptr %out
  %s1 = extractvalue { i1, ptr, i64, i64 } %r, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %r, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %r, 3
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %s1, ptr %pay
  %p2p = getelementptr i8, ptr %pay, i64 8
  store i64 %s2, ptr %p2p
  %p3p = getelementptr i8, ptr %pay, i64 16
  store i64 %s3, ptr %p3p
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                    ));
                }
                if std_read {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_fs_read_to_string(ptr %out, ptr %path, i64 %plen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %f = call ptr @fopen(ptr %pbuf, ptr @.std.mode.rb)
  %fnul = icmp eq ptr %f, null
  br i1 %fnul, label %none, label %open_ok
open_ok:
  %bufv = alloca ptr
  %capv = alloca i64
  %lenv = alloca i64
  %first = call ptr @malloc(i64 4096)
  %bnul = icmp eq ptr %first, null
  br i1 %bnul, label %fail_f, label %init
init:
  store ptr %first, ptr %bufv
  store i64 4096, ptr %capv
  store i64 0, ptr %lenv
  br label %loop
loop:
  %buf = load ptr, ptr %bufv
  %cap = load i64, ptr %capv
  %len = load i64, ptr %lenv
  %avail = sub i64 %cap, %len
  %full = icmp eq i64 %avail, 0
  br i1 %full, label %grow, label %read
grow:
  %cap2 = mul i64 %cap, 2
  %nb = call ptr @malloc(i64 %cap2)
  %gnul = icmp eq ptr %nb, null
  br i1 %gnul, label %fail_buf, label %grow_ok
grow_ok:
  call void @llvm.memcpy.p0.p0.i64(ptr %nb, ptr %buf, i64 %len, i1 false)
  call void @free(ptr %buf)
  store ptr %nb, ptr %bufv
  store i64 %cap2, ptr %capv
  br label %loop
read:
  %bp = getelementptr i8, ptr %buf, i64 %len
  %got = call i64 @fread(ptr %bp, i64 1, i64 %avail, ptr %f)
  %len2 = add i64 %len, %got
  store i64 %len2, ptr %lenv
  %more = icmp eq i64 %got, %avail
  br i1 %more, label %loop, label %done
done:
  %bufd = load ptr, ptr %bufv
  %lend = load i64, ptr %lenv
  %cl = call i32 @fclose(ptr %f)
  %valid = call i1 @__man_utf8_valid(ptr %bufd, i64 %lend)
  br i1 %valid, label %copy, label %fail_data
copy:
  %r = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %bufd, i64 %lend)
  call void @free(ptr %bufd)
  %ok = extractvalue { i1, ptr, i64, i64 } %r, 0
  br i1 %ok, label %some, label %none
some:
  store i32 __SOME__, ptr %out
  %s1 = extractvalue { i1, ptr, i64, i64 } %r, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %r, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %r, 3
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %s1, ptr %pay
  %p2p = getelementptr i8, ptr %pay, i64 8
  store i64 %s2, ptr %p2p
  %p3p = getelementptr i8, ptr %pay, i64 16
  store i64 %s3, ptr %p3p
  ret void
fail_buf:
  %b1 = load ptr, ptr %bufv
  call void @free(ptr %b1)
  br label %fail_f
fail_data:
  call void @free(ptr %bufd)
  br label %none
fail_f:
  %cf = call i32 @fclose(ptr %f)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                    ));
                }
                if std_currentdir {
                    let getcwd_call = if std_win {
                        "  %r = call ptr @_getcwd(ptr %buf, i32 4096)\n"
                    } else {
                        "  %r = call ptr @getcwd(ptr %buf, i64 4096)\n"
                    };
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_env_current_dir(ptr %out) {
entry:
__LOCALE__
  %buf = alloca i8, i64 4096
__GETCWD__
  %nul = icmp eq ptr %r, null
  br i1 %nul, label %none, label %check
check:
  %len = call i64 @strlen(ptr %buf)
  %valid = call i1 @__man_utf8_valid(ptr %buf, i64 %len)
  br i1 %valid, label %copy, label %none
copy:
  %s = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %buf, i64 %len)
  %ok = extractvalue { i1, ptr, i64, i64 } %s, 0
  br i1 %ok, label %some, label %none
some:
  store i32 __SOME__, ptr %out
  %s1 = extractvalue { i1, ptr, i64, i64 } %s, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %s, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %s, 3
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %s1, ptr %pay
  %s2p = getelementptr i8, ptr %pay, i64 8
  store i64 %s2, ptr %s2p
  %s3p = getelementptr i8, ptr %pay, i64 16
  store i64 %s3, ptr %s3p
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#
                        .replace("__GETCWD__", getcwd_call)
                        .as_str(),
                    ));
                }
                if std_currentdir_result {
                    if let Some((rpay, rok, rerr, vsz)) = result_string_error_layout(types) {
                        let fill_r = |h: &str| {
                            fill(h)
                                .replace("__RPAY__", &rpay.to_string())
                                .replace("__ROK__", &rok.to_string())
                                .replace("__RERR__", &rerr.to_string())
                                .replace("__OPTSZ__", &(pay + vsz).to_string())
                                .replace("__VSZ__", &vsz.to_string())
                        };
                        late_helpers.push_str(&fill_r(
                            r#"define void @__man_std_env_current_dir_result(ptr %out) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_env_current_dir(ptr %opt)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __PAY__
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  call void @llvm.memcpy.p0.p0.i64(ptr %respay, ptr %opay, i64 __VSZ__, i1 false)
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                        ));
                    }
                }
            }
        }
        if std_readbytes {
            if let Some((pay, some_tag, none_tag)) = option_vec_u8_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__LOCALE__", locale_line)
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_read_bytes(ptr %out, ptr %path, i64 %plen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %f = call ptr @fopen(ptr %pbuf, ptr @.std.mode.rb)
  %fnul = icmp eq ptr %f, null
  br i1 %fnul, label %none, label %open_ok
open_ok:
  %bufv = alloca ptr
  %capv = alloca i64
  %lenv = alloca i64
  %first = call ptr @malloc(i64 4096)
  %bnul = icmp eq ptr %first, null
  br i1 %bnul, label %fail_f, label %init
init:
  store ptr %first, ptr %bufv
  store i64 4096, ptr %capv
  store i64 0, ptr %lenv
  br label %loop
loop:
  %buf = load ptr, ptr %bufv
  %cap = load i64, ptr %capv
  %len = load i64, ptr %lenv
  %avail = sub i64 %cap, %len
  %full = icmp eq i64 %avail, 0
  br i1 %full, label %grow, label %read
grow:
  %cap2 = mul i64 %cap, 2
  %nb = call ptr @malloc(i64 %cap2)
  %gnul = icmp eq ptr %nb, null
  br i1 %gnul, label %fail_buf, label %grow_ok
grow_ok:
  call void @llvm.memcpy.p0.p0.i64(ptr %nb, ptr %buf, i64 %len, i1 false)
  call void @free(ptr %buf)
  store ptr %nb, ptr %bufv
  store i64 %cap2, ptr %capv
  br label %loop
read:
  %bp = getelementptr i8, ptr %buf, i64 %len
  %got = call i64 @fread(ptr %bp, i64 1, i64 %avail, ptr %f)
  %len2 = add i64 %len, %got
  store i64 %len2, ptr %lenv
  %more = icmp eq i64 %got, %avail
  br i1 %more, label %loop, label %done
done:
  %bufd = load ptr, ptr %bufv
  %lend = load i64, ptr %lenv
  %cl = call i32 @fclose(ptr %f)
  %zero = icmp eq i64 %lend, 0
  br i1 %zero, label %empty, label %alloc
alloc:
  %bt = add i64 %lend, 7
  %bitsbytes = lshr i64 %bt, 3
  %total = add i64 %lend, %bitsbytes
  %vdata = call ptr @malloc(i64 %total)
  %vnull = icmp eq ptr %vdata, null
  br i1 %vnull, label %fail_data, label %copy
copy:
  call void @llvm.memcpy.p0.p0.i64(ptr %vdata, ptr %bufd, i64 %lend, i1 false)
  call void @free(ptr %bufd)
  %bword = alloca i64
  store i64 0, ptr %bword
  br label %zloop
zloop:
  %zi = load i64, ptr %bword
  %zdone = icmp uge i64 %zi, %bitsbytes
  br i1 %zdone, label %sinit, label %zbody
zbody:
  %zbase = getelementptr i8, ptr %vdata, i64 %lend
  %zp = getelementptr i8, ptr %zbase, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  store i64 %zi1, ptr %bword
  br label %zloop
sinit:
  %sword = alloca i64
  store i64 0, ptr %sword
  br label %sloop
sloop:
  %si = load i64, ptr %sword
  %sdone = icmp uge i64 %si, %lend
  br i1 %sdone, label %some, label %sbody
sbody:
  %sbase = getelementptr i8, ptr %vdata, i64 %lend
  %sbyte = lshr i64 %si, 3
  %sp = getelementptr i8, ptr %sbase, i64 %sbyte
  %scur = load i8, ptr %sp
  %sbit = and i64 %si, 7
  %sbit8 = trunc i64 %sbit to i8
  %smask = shl i8 1, %sbit8
  %snb = or i8 %scur, %smask
  store i8 %snb, ptr %sp
  %si1 = add i64 %si, 1
  store i64 %si1, ptr %sword
  br label %sloop
some:
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %vdata, ptr %pay
  %vp = getelementptr i8, ptr %pay, i64 8
  store i64 %lend, ptr %vp
  %vcp = getelementptr i8, ptr %pay, i64 16
  store i64 %lend, ptr %vcp
  ret void
empty:
  call void @free(ptr %bufd)
  store i32 __SOME__, ptr %out
  %epay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr null, ptr %epay
  %elp = getelementptr i8, ptr %epay, i64 8
  store i64 0, ptr %elp
  %ecp = getelementptr i8, ptr %epay, i64 16
  store i64 0, ptr %ecp
  ret void
fail_data:
  call void @free(ptr %bufd)
  br label %none
fail_buf:
  %b1 = load ptr, ptr %bufv
  call void @free(ptr %b1)
  br label %fail_f
fail_f:
  %cf = call i32 @fclose(ptr %f)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
        }
        if std_read_result {
            if let (Some((pay, some_tag, none_tag)), Some((rpay, rok, rerr, vsz))) = (
                option_vec_u8_layout(types),
                result_vec_u8_error_layout(types),
            ) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                        .replace("__OPTSZ__", &(pay + vsz).to_string())
                        .replace("__VSZ__", &vsz.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_read_result(ptr %out, ptr %path, i64 %plen) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_fs_read_bytes(ptr %opt, ptr %path, i64 %plen)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __PAY__
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  call void @llvm.memcpy.p0.p0.i64(ptr %respay, ptr %opay, i64 __VSZ__, i1 false)
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_read_string_result {
            if let (Some((pay, some_tag, none_tag)), Some((rpay, rok, rerr, vsz))) = (
                option_string_layout(types),
                result_string_error_layout(types),
            ) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                        .replace("__OPTSZ__", &(pay + vsz).to_string())
                        .replace("__VSZ__", &vsz.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_read_to_string_result(ptr %out, ptr %path, i64 %plen) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_fs_read_to_string(ptr %opt, ptr %path, i64 %plen)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __PAY__
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  call void @llvm.memcpy.p0.p0.i64(ptr %respay, ptr %opay, i64 __VSZ__, i1 false)
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_write {
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_write_string(ptr %path, i64 %plen, ptr %data, i64 %dlen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %f = call ptr @fopen(ptr %pbuf, ptr @.std.mode.wb)
  %fnul = icmp eq ptr %f, null
  br i1 %fnul, label %fail, label %open
open:
  %w = call i64 @fwrite(ptr %data, i64 1, i64 %dlen, ptr %f)
  %cl = call i32 @fclose(ptr %f)
  %wok = icmp eq i64 %w, %dlen
  %cok = icmp eq i32 %cl, 0
  %ok = and i1 %wok, %cok
  ret i1 %ok
fail:
  ret i1 false
}

"#.replace("__LOCALE__", locale_line).as_str(),
            );
        }
        if std_write_result {
            if let Some((rpay, rok, rerr)) = result_unit_error_layout(types) {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_write_result(ptr %out, ptr %path, i64 %plen, ptr %data, i64 %dlen) {
entry:
  %ok = call i1 @__man_std_fs_write_string(ptr %path, i64 %plen, ptr %data, i64 %dlen)
  br i1 %ok, label %okb, label %fail
okb:
  store i32 __ROK__, ptr %out
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_append_result {
            if let Some((rpay, rok, rerr)) = result_unit_error_layout(types) {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_append_string_result(ptr %out, ptr %path, i64 %plen, ptr %data, i64 %dlen) {
entry:
  %ok = call i1 @__man_std_fs_append_string(ptr %path, i64 %plen, ptr %data, i64 %dlen)
  br i1 %ok, label %okb, label %fail
okb:
  store i32 __ROK__, ptr %out
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_copy {
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_copy(ptr %src, i64 %slen, ptr %dst, i64 %dlen) {
entry:
__LOCALE__
  %s1 = add i64 %slen, 1
  %sbuf = alloca i8, i64 %s1
  call void @llvm.memcpy.p0.p0.i64(ptr %sbuf, ptr %src, i64 %slen, i1 false)
  %send = getelementptr i8, ptr %sbuf, i64 %slen
  store i8 0, ptr %send
  %d1 = add i64 %dlen, 1
  %dbuf = alloca i8, i64 %d1
  call void @llvm.memcpy.p0.p0.i64(ptr %dbuf, ptr %dst, i64 %dlen, i1 false)
  %dend = getelementptr i8, ptr %dbuf, i64 %dlen
  store i8 0, ptr %dend
  %buf = alloca i8, i64 4096
  %sf = call ptr @fopen(ptr %sbuf, ptr @.std.mode.rb)
  %sfbad = icmp eq ptr %sf, null
  br i1 %sfbad, label %fail, label %open_dst
open_dst:
  %df = call ptr @fopen(ptr %dbuf, ptr @.std.mode.wb)
  %dfbad = icmp eq ptr %df, null
  br i1 %dfbad, label %close_src_fail, label %loop
loop:
  %n = call i64 @fread(ptr %buf, i64 1, i64 4096, ptr %sf)
  %zero = icmp eq i64 %n, 0
  br i1 %zero, label %finish, label %write
write:
  %w = call i64 @fwrite(ptr %buf, i64 1, i64 %n, ptr %df)
  %short = icmp ne i64 %w, %n
  br i1 %short, label %close_fail, label %loop
finish:
  %ferr = call i32 @ferror(ptr %sf)
  %err = icmp ne i32 %ferr, 0
  br i1 %err, label %close_fail, label %close_ok
close_ok:
  %c1 = call i32 @fclose(ptr %df)
  %c2 = call i32 @fclose(ptr %sf)
  %ok1 = icmp eq i32 %c1, 0
  %ok2 = icmp eq i32 %c2, 0
  %ok = and i1 %ok1, %ok2
  ret i1 %ok
close_fail:
  %cf1 = call i32 @fclose(ptr %df)
  %cf2 = call i32 @fclose(ptr %sf)
  ret i1 false
close_src_fail:
  %cs = call i32 @fclose(ptr %sf)
  ret i1 false
fail:
  ret i1 false
}

"#
                .replace("__LOCALE__", locale_line)
                .as_str(),
            );
        }
        if std_time {
            late_helpers.push_str(
                r#"define i64 @__man_std_time_unix_seconds() {
entry:
  %t = call i64 @time(ptr null)
  ret i64 %t
}

"#,
            );
        }
        if std_remove {
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_remove(ptr %path, i64 %plen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %r = call i32 @remove(ptr %pbuf)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#
                .replace("__LOCALE__", locale_line)
                .as_str(),
            );
        }
        if std_remove_result {
            if let Some((rpay, rok, rerr)) = result_unit_error_layout(types) {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_remove_result(ptr %out, ptr %path, i64 %plen) {
entry:
  %ok = call i1 @__man_std_fs_remove(ptr %path, i64 %plen)
  br i1 %ok, label %okb, label %fail
okb:
  store i32 __ROK__, ptr %out
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_rename {
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_rename(ptr %old, i64 %olen, ptr %new, i64 %nlen) {
entry:
__LOCALE__
  %o1 = add i64 %olen, 1
  %obuf = alloca i8, i64 %o1
  call void @llvm.memcpy.p0.p0.i64(ptr %obuf, ptr %old, i64 %olen, i1 false)
  %oend = getelementptr i8, ptr %obuf, i64 %olen
  store i8 0, ptr %oend
  %n1 = add i64 %nlen, 1
  %nbuf = alloca i8, i64 %n1
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %new, i64 %nlen, i1 false)
  %nend = getelementptr i8, ptr %nbuf, i64 %nlen
  store i8 0, ptr %nend
  %r = call i32 @rename(ptr %obuf, ptr %nbuf)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#
                .replace("__LOCALE__", locale_line)
                .as_str(),
            );
        }
        if std_rename_result {
            if let Some((rpay, rok, rerr)) = result_unit_error_layout(types) {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_rename_result(ptr %out, ptr %old, i64 %olen, ptr %new, i64 %nlen) {
entry:
  %ok = call i1 @__man_std_fs_rename(ptr %old, i64 %olen, ptr %new, i64 %nlen)
  br i1 %ok, label %okb, label %fail
okb:
  store i32 __ROK__, ptr %out
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_copy_result {
            if let Some((rpay, rok, rerr)) = result_unit_error_layout(types) {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_copy_result(ptr %out, ptr %src, i64 %slen, ptr %dst, i64 %dlen) {
entry:
  %ok = call i1 @__man_std_fs_copy(ptr %src, i64 %slen, ptr %dst, i64 %dlen)
  br i1 %ok, label %okb, label %fail
okb:
  store i32 __ROK__, ptr %out
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_createdir_result {
            if let Some((rpay, rok, rerr)) = result_unit_error_layout(types) {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_create_dir_result(ptr %out, ptr %path, i64 %plen) {
entry:
  %ok = call i1 @__man_std_fs_create_dir(ptr %path, i64 %plen)
  br i1 %ok, label %okb, label %fail
okb:
  store i32 __ROK__, ptr %out
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_removedir_result {
            if let Some((rpay, rok, rerr)) = result_unit_error_layout(types) {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_remove_dir_result(ptr %out, ptr %path, i64 %plen) {
entry:
  %ok = call i1 @__man_std_fs_remove_dir(ptr %path, i64 %plen)
  br i1 %ok, label %okb, label %fail
okb:
  store i32 __ROK__, ptr %out
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_setvar {
            let setvar_call = if std_win {
                "  %r = call i32 @_putenv_s(ptr %nbuf, ptr %vbuf)\n"
            } else {
                "  %r = call i32 @setenv(ptr %nbuf, ptr %vbuf, i32 1)\n"
            };
            late_helpers.push_str(
                r#"define i1 @__man_std_env_set_var(ptr %name, i64 %nlen, ptr %val, i64 %vlen) {
entry:
__LOCALE__
  %n1 = add i64 %nlen, 1
  %nbuf = alloca i8, i64 %n1
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %name, i64 %nlen, i1 false)
  %nend = getelementptr i8, ptr %nbuf, i64 %nlen
  store i8 0, ptr %nend
  %v1 = add i64 %vlen, 1
  %vbuf = alloca i8, i64 %v1
  call void @llvm.memcpy.p0.p0.i64(ptr %vbuf, ptr %val, i64 %vlen, i1 false)
  %vend = getelementptr i8, ptr %vbuf, i64 %vlen
  store i8 0, ptr %vend
__SETVAR_CALL__
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#
                .replace("__LOCALE__", locale_line)
                .replace("__SETVAR_CALL__", setvar_call)
                .as_str(),
            );
        }
        if std_io {
            let out_fp = if std_win {
                "  %fpo = call ptr @__acrt_iob_func(i32 1)\n"
            } else {
                "  %fpo = load ptr, ptr @stdout\n"
            };
            let err_fp = if std_win {
                "  %fpe = call ptr @__acrt_iob_func(i32 2)\n"
            } else {
                "  %fpe = load ptr, ptr @stderr\n"
            };
            late_helpers.push_str(
                r#"define i1 @__man_std_io_write(ptr %data, i64 %len, i32 %which) {
entry:
  %isout = icmp eq i32 %which, 1
  br i1 %isout, label %outbb, label %errbb
outbb:
__OUT_FP__
  br label %wr
errbb:
__ERR_FP__
  br label %wr
wr:
  %fp = phi ptr [ %fpo, %outbb ], [ %fpe, %errbb ]
  %w = call i64 @fwrite(ptr %data, i64 1, i64 %len, ptr %fp)
  %fl = call i32 @fflush(ptr %fp)
  %ok = icmp eq i64 %w, %len
  ret i1 %ok
}

"#
                .replace("__OUT_FP__", out_fp)
                .replace("__ERR_FP__", err_fp)
                .as_str(),
            );
        }
        if std_append {
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_append_string(ptr %path, i64 %plen, ptr %data, i64 %dlen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %f = call ptr @fopen(ptr %pbuf, ptr @.std.mode.ab)
  %fnul = icmp eq ptr %f, null
  br i1 %fnul, label %fail, label %open
open:
  %w = call i64 @fwrite(ptr %data, i64 1, i64 %dlen, ptr %f)
  %cl = call i32 @fclose(ptr %f)
  %ok = icmp eq i64 %w, %dlen
  ret i1 %ok
fail:
  ret i1 false
}

"#
                .replace("__LOCALE__", locale_line)
                .as_str(),
            );
        }
        if std_exists {
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_exists(ptr %path, i64 %plen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %f = call ptr @fopen(ptr %pbuf, ptr @.std.mode.rb)
  %nul = icmp eq ptr %f, null
  br i1 %nul, label %no, label %yes
yes:
  %cl = call i32 @fclose(ptr %f)
  ret i1 true
no:
  ret i1 false
}

"#
                .replace("__LOCALE__", locale_line)
                .as_str(),
            );
        }
        if std_removevar {
            let rm_call = if std_win {
                "  %r = call i32 @_putenv_s(ptr %nbuf, ptr @.std.empty)\n"
            } else {
                "  %r = call i32 @unsetenv(ptr %nbuf)\n"
            };
            late_helpers.push_str(
                r#"define i1 @__man_std_env_remove_var(ptr %name, i64 %nlen) {
entry:
__LOCALE__
  %n1 = add i64 %nlen, 1
  %nbuf = alloca i8, i64 %n1
  call void @llvm.memcpy.p0.p0.i64(ptr %nbuf, ptr %name, i64 %nlen, i1 false)
  %nend = getelementptr i8, ptr %nbuf, i64 %nlen
  store i8 0, ptr %nend
__RM_CALL__
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#
                .replace("__LOCALE__", locale_line)
                .replace("__RM_CALL__", rm_call)
                .as_str(),
            );
        }
        if std_sleep {
            let sleep_text = if std_win {
                r#"define i1 @__man_std_time_sleep_ms(i64 %ms) {
entry:
  %neg = icmp slt i64 %ms, 0
  br i1 %neg, label %bad, label %start
start:
  %remv = alloca i64
  store i64 %ms, ptr %remv
  br label %loop
loop:
  %rem = load i64, ptr %remv
  %done = icmp sle i64 %rem, 0
  br i1 %done, label %good, label %body
body:
  %big = icmp sgt i64 %rem, 1000000
  %chunk = select i1 %big, i64 1000000, i64 %rem
  %c32 = trunc i64 %chunk to i32
  call void @Sleep(i32 %c32)
  %rem2 = sub i64 %rem, %chunk
  store i64 %rem2, ptr %remv
  br label %loop
good:
  ret i1 true
bad:
  ret i1 false
}

"#
            } else {
                r#"define i1 @__man_std_time_sleep_ms(i64 %ms) {
entry:
  %neg = icmp slt i64 %ms, 0
  br i1 %neg, label %bad, label %start
start:
  %ts = alloca { i64, i64 }
  %sec = sdiv i64 %ms, 1000
  %mrem = srem i64 %ms, 1000
  %nsec = mul i64 %mrem, 1000000
  store i64 %sec, ptr %ts
  %nsp = getelementptr i8, ptr %ts, i64 8
  store i64 %nsec, ptr %nsp
  br label %loop
loop:
  %r = call i32 @nanosleep(ptr %ts, ptr %ts)
  %okr = icmp eq i32 %r, 0
  br i1 %okr, label %good, label %retry
retry:
  %s2 = load i64, ptr %ts
  %ns2 = load i64, ptr %nsp
  %z1 = icmp eq i64 %s2, 0
  %z2 = icmp eq i64 %ns2, 0
  %both = and i1 %z1, %z2
  br i1 %both, label %good, label %loop
good:
  ret i1 true
bad:
  ret i1 false
}

"#
            };
            late_helpers.push_str(sleep_text);
        }
        if std_createdir {
            let mk_call = if std_win {
                "  %r = call i32 @_mkdir(ptr %pbuf)\n"
            } else {
                "  %r = call i32 @mkdir(ptr %pbuf, i32 493)\n"
            };
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_create_dir(ptr %path, i64 %plen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
__MK_CALL__
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#
                .replace("__LOCALE__", locale_line)
                .replace("__MK_CALL__", mk_call)
                .as_str(),
            );
        }
        if std_removedir {
            let rm_call = if std_win {
                "  %r = call i32 @_rmdir(ptr %pbuf)\n"
            } else {
                "  %r = call i32 @rmdir(ptr %pbuf)\n"
            };
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_remove_dir(ptr %path, i64 %plen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
__RM_CALL__
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#
                .replace("__LOCALE__", locale_line)
                .replace("__RM_CALL__", rm_call)
                .as_str(),
            );
        }
        if std_setcurdir {
            let ch_call = if std_win {
                "  %r = call i32 @_chdir(ptr %pbuf)\n"
            } else {
                "  %r = call i32 @chdir(ptr %pbuf)\n"
            };
            late_helpers.push_str(
                r#"define i1 @__man_std_env_set_current_dir(ptr %path, i64 %plen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
__CH_CALL__
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
}

"#
                .replace("__LOCALE__", locale_line)
                .replace("__CH_CALL__", ch_call)
                .as_str(),
            );
        }
        if std_unixmillis {
            let ts_get = if std_win {
                "  %r = call i32 @_timespec64_get(ptr %ts, i32 1)\n"
            } else {
                "  %r = call i32 @timespec_get(ptr %ts, i32 1)\n"
            };
            late_helpers.push_str(
                r#"define i64 @__man_std_time_unix_millis() {
entry:
  %ts = alloca { i64, i64 }
  store i64 0, ptr %ts
  %nsp = getelementptr i8, ptr %ts, i64 8
  store i64 0, ptr %nsp
__TS_GET__
  %sec = load i64, ptr %ts
  %ns = load i64, ptr %nsp
  %ms = sdiv i64 %ns, 1000000
  %secms = mul i64 %sec, 1000
  %out = add i64 %secms, %ms
  ret i64 %out
}

"#
                .replace("__TS_GET__", ts_get)
                .as_str(),
            );
        }
        if std_ioflush {
            let out_fp = if std_win {
                "  %fpo = call ptr @__acrt_iob_func(i32 1)\n"
            } else {
                "  %fpo = load ptr, ptr @stdout\n"
            };
            let err_fp = if std_win {
                "  %fpe = call ptr @__acrt_iob_func(i32 2)\n"
            } else {
                "  %fpe = load ptr, ptr @stderr\n"
            };
            late_helpers.push_str(
                r#"define i1 @__man_std_io_flush() {
entry:
__OUT_FP__
__ERR_FP__
  %a = call i32 @fflush(ptr %fpo)
  %b = call i32 @fflush(ptr %fpe)
  %za = icmp eq i32 %a, 0
  %zb = icmp eq i32 %b, 0
  %ok = and i1 %za, %zb
  ret i1 %ok
}

"#
                .replace("__OUT_FP__", out_fp)
                .replace("__ERR_FP__", err_fp)
                .as_str(),
            );
        }
        if std_vars {
            // GL-08（2027-01-02）：`std::env::vars() -> Vec<(String, String)>`。
            // Windows：GetEnvironmentStringsW() 给出 UTF-16 的 "K=V\0...\0" 块，逐项
            // WideCharToMultiByte(CP_UTF8) 转 UTF-8 后按第一个 '=' 切成 Key/Value 两个
            // String（跳过 `=C:=...` 这类以 '=' 开头的隐藏项）；Linux：遍历 `environ`
            // （char* 数组，NULL 结尾），校验 UTF-8 后同样按 '=' 切分。
            // 返回的 Vec 按内建布局分配元素区（每项 48 字节 = 两个 String）并在元素区后
            // 附带并置位存活位图（for-each/drop 会按位图跳过项）。
            let vars_text = if std_win {
                r#"define { ptr, i64, i64 } @__man_std_env_vars() {
entry:
  %block = call ptr @GetEnvironmentStringsW()
  %bnul = icmp eq ptr %block, null
  br i1 %bnul, label %empty, label %cinit
cinit:
  %cnt = alloca i64
  store i64 0, ptr %cnt
  br label %cloop
cloop:
  %cp = phi ptr [ %block, %cinit ], [ %cnext, %cadv ]
  %cw = load i16, ptr %cp
  %cend = icmp eq i16 %cw, 0
  br i1 %cend, label %counted, label %cbody
cbody:
  %cskip = icmp eq i16 %cw, 61
  br i1 %cskip, label %cadv, label %cadd
cadd:
  %cc = load i64, ptr %cnt
  %cc1 = add i64 %cc, 1
  store i64 %cc1, ptr %cnt
  br label %cadv
cadv:
  %clen = call i64 @wcslen(ptr %cp)
  %cstep = add i64 %clen, 1
  %cnext = getelementptr i16, ptr %cp, i64 %cstep
  br label %cloop
counted:
  %n64 = load i64, ptr %cnt
  %nzero = icmp eq i64 %n64, 0
  br i1 %nzero, label %free_empty, label %finit
finit:
  %nbytes = mul i64 %n64, 48
  %bt = add i64 %n64, 7
  %bitsbytes = lshr i64 %bt, 3
  %total = add i64 %nbytes, %bitsbytes
  %arr = call ptr @malloc(i64 %total)
  %arrnull = icmp eq ptr %arr, null
  br i1 %arrnull, label %free_empty, label %zinit
zinit:
  %storedv = alloca i64
  store i64 0, ptr %storedv
  %zword = alloca i64
  store i64 0, ptr %zword
  br label %zloop
zloop:
  %zi = load i64, ptr %zword
  %zdone = icmp uge i64 %zi, %bitsbytes
  br i1 %zdone, label %floop_init, label %zbody
zbody:
  %zbase = getelementptr i8, ptr %arr, i64 %nbytes
  %zp = getelementptr i8, ptr %zbase, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  store i64 %zi1, ptr %zword
  br label %zloop
floop_init:
  br label %floop
floop:
  %fp = phi ptr [ %block, %floop_init ], [ %fnext, %fadv ]
  %fw = load i16, ptr %fp
  %fend = icmp eq i16 %fw, 0
  br i1 %fend, label %fin, label %fbody
fbody:
  %skip0 = icmp eq i16 %fw, 61
  br i1 %skip0, label %fadv, label %conv
conv:
  %need = call i32 @WideCharToMultiByte(i32 65001, i32 0, ptr %fp, i32 -1, ptr null, i32 0, ptr null, ptr null)
  %needbad = icmp sle i32 %need, 0
  br i1 %needbad, label %fadv, label %talloc
talloc:
  %need64 = sext i32 %need to i64
  %tmp = call ptr @malloc(i64 %need64)
  %tmpnull = icmp eq ptr %tmp, null
  br i1 %tmpnull, label %fadv, label %tconv
tconv:
  %wrote = call i32 @WideCharToMultiByte(i32 65001, i32 0, ptr %fp, i32 -1, ptr %tmp, i32 %need, ptr null, ptr null)
  %wbad = icmp sle i32 %wrote, 0
  br i1 %wbad, label %tfree_skip, label %split
split:
  %ep = phi ptr [ %tmp, %tconv ], [ %ep1, %scont ]
  %ec = load i8, ptr %ep
  %iseq = icmp eq i8 %ec, 61
  br i1 %iseq, label %found, label %schk
schk:
  %isnul = icmp eq i8 %ec, 0
  br i1 %isnul, label %tfree_skip, label %scont
scont:
  %ep1 = getelementptr i8, ptr %ep, i64 1
  br label %split
found:
  %epti = ptrtoint ptr %ep to i64
  %tpti = ptrtoint ptr %tmp to i64
  %eoff = sub i64 %epti, %tpti
  %kempty = icmp eq i64 %eoff, 0
  br i1 %kempty, label %tfree_skip, label %ktry
ktry:
  %ks = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %tmp, i64 %eoff)
  %kok = extractvalue { i1, ptr, i64, i64 } %ks, 0
  br i1 %kok, label %voff, label %tfree_skip
voff:
  %vlen = sub i64 %need64, %eoff
  %vlen2 = sub i64 %vlen, 2
  %vstart = getelementptr i8, ptr %tmp, i64 %eoff
  %vstart2 = getelementptr i8, ptr %vstart, i64 1
  %vs = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %vstart2, i64 %vlen2)
  %vok = extractvalue { i1, ptr, i64, i64 } %vs, 0
  br i1 %vok, label %store, label %kfree_skip
store:
  call void @free(ptr %tmp)
  %scnt = load i64, ptr %storedv
  %soff = mul i64 %scnt, 48
  %slot = getelementptr i8, ptr %arr, i64 %soff
  %ks1 = extractvalue { i1, ptr, i64, i64 } %ks, 1
  %ks2 = extractvalue { i1, ptr, i64, i64 } %ks, 2
  %ks3 = extractvalue { i1, ptr, i64, i64 } %ks, 3
  store ptr %ks1, ptr %slot
  %ksp2 = getelementptr i8, ptr %slot, i64 8
  store i64 %ks2, ptr %ksp2
  %ksp3 = getelementptr i8, ptr %slot, i64 16
  store i64 %ks3, ptr %ksp3
  %vslot = getelementptr i8, ptr %slot, i64 24
  %vs1 = extractvalue { i1, ptr, i64, i64 } %vs, 1
  %vs2 = extractvalue { i1, ptr, i64, i64 } %vs, 2
  %vs3 = extractvalue { i1, ptr, i64, i64 } %vs, 3
  store ptr %vs1, ptr %vslot
  %vsp2 = getelementptr i8, ptr %vslot, i64 8
  store i64 %vs2, ptr %vsp2
  %vsp3 = getelementptr i8, ptr %vslot, i64 16
  store i64 %vs3, ptr %vsp3
  %bbase = getelementptr i8, ptr %arr, i64 %nbytes
  %bbitoff = lshr i64 %scnt, 3
  %bbp = getelementptr i8, ptr %bbase, i64 %bbitoff
  %bcur = load i8, ptr %bbp
  %bbit = and i64 %scnt, 7
  %bbit8 = trunc i64 %bbit to i8
  %bmask = shl i8 1, %bbit8
  %bnb = or i8 %bcur, %bmask
  store i8 %bnb, ptr %bbp
  %scnt1 = add i64 %scnt, 1
  store i64 %scnt1, ptr %storedv
  br label %fadv
kfree_skip:
  %kp = extractvalue { i1, ptr, i64, i64 } %ks, 1
  call void @free(ptr %kp)
  br label %tfree_skip
tfree_skip:
  call void @free(ptr %tmp)
  br label %fadv
fadv:
  %elen = call i64 @wcslen(ptr %fp)
  %estep = add i64 %elen, 1
  %fnext = getelementptr i16, ptr %fp, i64 %estep
  br label %floop
fin:
  %ff = call i32 @FreeEnvironmentStringsW(ptr %block)
  %stored = load i64, ptr %storedv
  %v0 = insertvalue { ptr, i64, i64 } undef, ptr %arr, 0
  %v1 = insertvalue { ptr, i64, i64 } %v0, i64 %stored, 1
  %v2 = insertvalue { ptr, i64, i64 } %v1, i64 %n64, 2
  ret { ptr, i64, i64 } %v2
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
free_empty:
  %ff2 = call i32 @FreeEnvironmentStringsW(ptr %block)
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
}

"#
            } else {
                r#"define { ptr, i64, i64 } @__man_std_env_vars() {
entry:
  %envp = load ptr, ptr @environ
  %enul = icmp eq ptr %envp, null
  br i1 %enul, label %empty, label %cinit
cinit:
  %cntv = alloca i64
  store i64 0, ptr %cntv
  br label %cloop
cloop:
  %ci = load i64, ptr %cntv
  %ce = getelementptr ptr, ptr %envp, i64 %ci
  %cev = load ptr, ptr %ce
  %cend = icmp eq ptr %cev, null
  br i1 %cend, label %counted, label %cstep
cstep:
  %ci1 = add i64 %ci, 1
  store i64 %ci1, ptr %cntv
  br label %cloop
counted:
  %n64 = load i64, ptr %cntv
  %nzero = icmp eq i64 %n64, 0
  br i1 %nzero, label %empty, label %finit
finit:
  %nbytes = mul i64 %n64, 48
  %bt = add i64 %n64, 7
  %bitsbytes = lshr i64 %bt, 3
  %total = add i64 %nbytes, %bitsbytes
  %arr = call ptr @malloc(i64 %total)
  %arrnull = icmp eq ptr %arr, null
  br i1 %arrnull, label %empty, label %zinit
zinit:
  %storedv = alloca i64
  store i64 0, ptr %storedv
  %zword = alloca i64
  store i64 0, ptr %zword
  br label %zloop
zloop:
  %zi = load i64, ptr %zword
  %zdone = icmp uge i64 %zi, %bitsbytes
  br i1 %zdone, label %floop_init, label %zbody
zbody:
  %zbase = getelementptr i8, ptr %arr, i64 %nbytes
  %zp = getelementptr i8, ptr %zbase, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  store i64 %zi1, ptr %zword
  br label %zloop
floop_init:
  br label %floop
floop:
  %fi = phi i64 [ 0, %floop_init ], [ %fi1, %fadv ]
  %fe = getelementptr ptr, ptr %envp, i64 %fi
  %fp = load ptr, ptr %fe
  %fend = icmp eq ptr %fp, null
  br i1 %fend, label %fin, label %fbody
fbody:
  br label %scan
scan:
  %sp = phi ptr [ %fp, %fbody ], [ %sp1, %scont ]
  %sc = load i8, ptr %sp
  %iseq = icmp eq i8 %sc, 61
  br i1 %iseq, label %found, label %schk
schk:
  %isnul = icmp eq i8 %sc, 0
  br i1 %isnul, label %fadv, label %scont
scont:
  %sp1 = getelementptr i8, ptr %sp, i64 1
  br label %scan
found:
  %spti = ptrtoint ptr %sp to i64
  %fpti = ptrtoint ptr %fp to i64
  %eoff = sub i64 %spti, %fpti
  %kempty = icmp eq i64 %eoff, 0
  br i1 %kempty, label %fadv, label %kval
kval:
  %kvalid = call i1 @__man_utf8_valid(ptr %fp, i64 %eoff)
  br i1 %kvalid, label %kstr, label %fadv
kstr:
  %tlen = call i64 @strlen(ptr %fp)
  %vstart = getelementptr i8, ptr %fp, i64 %eoff
  %vstart2 = getelementptr i8, ptr %vstart, i64 1
  %vlen = sub i64 %tlen, %eoff
  %vlen2 = sub i64 %vlen, 1
  %vvalid = call i1 @__man_utf8_valid(ptr %vstart2, i64 %vlen2)
  br i1 %vvalid, label %ktry, label %fadv
ktry:
  %ks = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %fp, i64 %eoff)
  %kok = extractvalue { i1, ptr, i64, i64 } %ks, 0
  br i1 %kok, label %vtry, label %fadv
vtry:
  %vs = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %vstart2, i64 %vlen2)
  %vok = extractvalue { i1, ptr, i64, i64 } %vs, 0
  br i1 %vok, label %store, label %kfree_skip
store:
  %scnt = load i64, ptr %storedv
  %soff = mul i64 %scnt, 48
  %slot = getelementptr i8, ptr %arr, i64 %soff
  %ks1 = extractvalue { i1, ptr, i64, i64 } %ks, 1
  %ks2 = extractvalue { i1, ptr, i64, i64 } %ks, 2
  %ks3 = extractvalue { i1, ptr, i64, i64 } %ks, 3
  store ptr %ks1, ptr %slot
  %ksp2 = getelementptr i8, ptr %slot, i64 8
  store i64 %ks2, ptr %ksp2
  %ksp3 = getelementptr i8, ptr %slot, i64 16
  store i64 %ks3, ptr %ksp3
  %vslot = getelementptr i8, ptr %slot, i64 24
  %vs1 = extractvalue { i1, ptr, i64, i64 } %vs, 1
  %vs2 = extractvalue { i1, ptr, i64, i64 } %vs, 2
  %vs3 = extractvalue { i1, ptr, i64, i64 } %vs, 3
  store ptr %vs1, ptr %vslot
  %vsp2 = getelementptr i8, ptr %vslot, i64 8
  store i64 %vs2, ptr %vsp2
  %vsp3 = getelementptr i8, ptr %vslot, i64 16
  store i64 %vs3, ptr %vsp3
  %bbase = getelementptr i8, ptr %arr, i64 %nbytes
  %bbitoff = lshr i64 %scnt, 3
  %bbp = getelementptr i8, ptr %bbase, i64 %bbitoff
  %bcur = load i8, ptr %bbp
  %bbit = and i64 %scnt, 7
  %bbit8 = trunc i64 %bbit to i8
  %bmask = shl i8 1, %bbit8
  %bnb = or i8 %bcur, %bmask
  store i8 %bnb, ptr %bbp
  %scnt1 = add i64 %scnt, 1
  store i64 %scnt1, ptr %storedv
  br label %fadv
kfree_skip:
  %kp = extractvalue { i1, ptr, i64, i64 } %ks, 1
  call void @free(ptr %kp)
  br label %fadv
fadv:
  %fi1 = add i64 %fi, 1
  br label %floop
fin:
  %stored = load i64, ptr %storedv
  %v0 = insertvalue { ptr, i64, i64 } undef, ptr %arr, 0
  %v1 = insertvalue { ptr, i64, i64 } %v0, i64 %stored, 1
  %v2 = insertvalue { ptr, i64, i64 } %v1, i64 %n64, 2
  ret { ptr, i64, i64 } %v2
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
}

"#
            };
            late_helpers.push_str(vars_text);
        }
        if std_iostdout {
            let stdout_fp = if std_win {
                "  %fp = call ptr @__acrt_iob_func(i32 1)\n"
            } else {
                "  %fp = load ptr, ptr @stdout\n"
            };
            late_helpers.push_str(&format!(
                "define i64 @__man_std_io_stdout() {{\nentry:\n{stdout_fp}  %h = ptrtoint ptr %fp to i64\n  ret i64 %h\n}}\n\n"
            ));
        }
        if std_iostderr {
            let stderr_fp = if std_win {
                "  %fp = call ptr @__acrt_iob_func(i32 2)\n"
            } else {
                "  %fp = load ptr, ptr @stderr\n"
            };
            late_helpers.push_str(&format!(
                "define i64 @__man_std_io_stderr() {{\nentry:\n{stderr_fp}  %h = ptrtoint ptr %fp to i64\n  ret i64 %h\n}}\n\n"
            ));
        }
        if std_iostdin {
            let stdin_fp = if std_win {
                "  %fp = call ptr @__acrt_iob_func(i32 0)\n"
            } else {
                "  %fp = load ptr, ptr @stdin\n"
            };
            late_helpers.push_str(&format!(
                "define i64 @__man_std_io_stdin() {{\nentry:\n{stdin_fp}  %h = ptrtoint ptr %fp to i64\n  ret i64 %h\n}}\n\n"
            ));
        }
        if std_iolasterror {
            let errno_ptr = if std_win {
                "  %ep = call ptr @_errno()\n"
            } else {
                "  %ep = call ptr @__errno_location()\n"
            };
            late_helpers.push_str(&format!(
                "define i64 @__man_std_io_last_error() {{\nentry:\n{errno_ptr}  %v = load i32, ptr %ep\n  %r = sext i32 %v to i64\n  ret i64 %r\n}}\n\n"
            ));
            if std_ffi_set_errno {
                late_helpers.push_str(&format!(
                    "define void @__man_std_ffi_set_errno(i32 %v) {{\nentry:\n{errno_ptr}  store i32 %v, ptr %ep\n  ret void\n}}\n\n"
                ));
            }
        }
        if std_ioerrmsg {
            if let Some((pay, some_tag, none_tag)) = option_string_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__LOCALE__", locale_line)
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_io_error_message(ptr %out, i64 %code) {
entry:
__LOCALE__
  %c = trunc i64 %code to i32
  %p = call ptr @strerror(i32 %c)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %none, label %check
check:
  %len = call i64 @strlen(ptr %p)
  %valid = call i1 @__man_utf8_valid(ptr %p, i64 %len)
  br i1 %valid, label %copy, label %none
copy:
  %s = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %p, i64 %len)
  %ok = extractvalue { i1, ptr, i64, i64 } %s, 0
  br i1 %ok, label %some, label %none
some:
  store i32 __SOME__, ptr %out
  %s1 = extractvalue { i1, ptr, i64, i64 } %s, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %s, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %s, 3
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %s1, ptr %pay
  %p2 = getelementptr i8, ptr %pay, i64 8
  store i64 %s2, ptr %p2
  %p3 = getelementptr i8, ptr %pay, i64 16
  store i64 %s3, ptr %p3
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
        }
        if std_ioreadline {
            if let Some((pay, some_tag, none_tag)) = option_string_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                let stdin_fp = if std_win {
                    "  %fp = call ptr @__acrt_iob_func(i32 0)\n"
                } else {
                    "  %fp = load ptr, ptr @stdin\n"
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_io_read_line(ptr %out) {
entry:
__STDIN_FP__
  %bufv = alloca ptr
  %capv = alloca i64
  %lenv = alloca i64
  %first = call ptr @malloc(i64 64)
  %bnul = icmp eq ptr %first, null
  br i1 %bnul, label %none, label %init
init:
  store ptr %first, ptr %bufv
  store i64 64, ptr %capv
  store i64 0, ptr %lenv
  br label %loop
loop:
  %c = call i32 @fgetc(ptr %fp)
  %eof = icmp eq i32 %c, -1
  br i1 %eof, label %eof_done, label %gotc
gotc:
  %isnl = icmp eq i32 %c, 10
  br i1 %isnl, label %fin_line, label %store_c
store_c:
  %len = load i64, ptr %lenv
  %cap = load i64, ptr %capv
  %full = icmp uge i64 %len, %cap
  br i1 %full, label %grow, label %put
grow:
  %cap2 = mul i64 %cap, 2
  %nb = call ptr @malloc(i64 %cap2)
  %gnul = icmp eq ptr %nb, null
  br i1 %gnul, label %fail, label %grow_ok
grow_ok:
  %old = load ptr, ptr %bufv
  call void @llvm.memcpy.p0.p0.i64(ptr %nb, ptr %old, i64 %len, i1 false)
  call void @free(ptr %old)
  store ptr %nb, ptr %bufv
  store i64 %cap2, ptr %capv
  br label %put
put:
  %buf = load ptr, ptr %bufv
  %len3 = load i64, ptr %lenv
  %p = getelementptr i8, ptr %buf, i64 %len3
  %c8 = trunc i32 %c to i8
  store i8 %c8, ptr %p
  %len4 = add i64 %len3, 1
  store i64 %len4, ptr %lenv
  br label %loop
eof_done:
  %len5 = load i64, ptr %lenv
  %zero = icmp eq i64 %len5, 0
  br i1 %zero, label %free_none, label %fin_line
fin_line:
  %buf2 = load ptr, ptr %bufv
  %len6 = load i64, ptr %lenv
  %valid = call i1 @__man_utf8_valid(ptr %buf2, i64 %len6)
  br i1 %valid, label %mkstr, label %free_none
mkstr:
  %s = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %buf2, i64 %len6)
  %ok = extractvalue { i1, ptr, i64, i64 } %s, 0
  call void @free(ptr %buf2)
  br i1 %ok, label %some, label %none
some:
  store i32 __SOME__, ptr %out
  %s1 = extractvalue { i1, ptr, i64, i64 } %s, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %s, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %s, 3
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %s1, ptr %pay
  %p2 = getelementptr i8, ptr %pay, i64 8
  store i64 %s2, ptr %p2
  %p3 = getelementptr i8, ptr %pay, i64 16
  store i64 %s3, ptr %p3
  ret void
free_none:
  %bf = load ptr, ptr %bufv
  call void @free(ptr %bf)
  br label %none
fail:
  %bf2 = load ptr, ptr %bufv
  call void @free(ptr %bf2)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#
                    .replace("__STDIN_FP__", stdin_fp)
                    .replace("__PAY__", &pay.to_string())
                    .replace("__SOME__", &some_tag.to_string())
                    .replace("__NONE__", &none_tag.to_string())
                    .as_str(),
                ));
            }
        }
        if std_iowriteall {
            late_helpers.push_str(
                r#"define i1 @__man_std_io_write_all(i64 %h, ptr %data, i64 %len) {
entry:
  %nullh = icmp eq i64 %h, 0
  br i1 %nullh, label %fail, label %go
go:
  %f = inttoptr i64 %h to ptr
  %offv = alloca i64
  store i64 0, ptr %offv
  br label %loop
loop:
  %off = load i64, ptr %offv
  %done = icmp uge i64 %off, %len
  br i1 %done, label %ok, label %body
body:
  %rem = sub i64 %len, %off
  %p = getelementptr i8, ptr %data, i64 %off
  %n = call i64 @fwrite(ptr %p, i64 1, i64 %rem, ptr %f)
  %err = call i32 @ferror(ptr %f)
  %bad = icmp ne i32 %err, 0
  br i1 %bad, label %fail, label %adv
adv:
  %z = icmp eq i64 %n, 0
  br i1 %z, label %fail, label %next
next:
  %off2 = add i64 %off, %n
  store i64 %off2, ptr %offv
  br label %loop
ok:
  ret i1 true
fail:
  ret i1 false
}

"#,
            );
        }
        if std_args {
            let args_text = if std_win {
                r#"define { ptr, i64, i64 } @__man_std_process_args() {
entry:
  %cmd = call ptr @GetCommandLineW()
  %argcp = alloca i32
  store i32 0, ptr %argcp
  %argv = call ptr @CommandLineToArgvW(ptr %cmd, ptr %argcp)
  %anull = icmp eq ptr %argv, null
  br i1 %anull, label %empty, label %getn
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
getn:
  %n32 = load i32, ptr %argcp
  %n64 = sext i32 %n32 to i64
  %nonpos = icmp sle i64 %n64, 0
  br i1 %nonpos, label %free_empty, label %alloc
alloc:
  %nbytes = mul i64 %n64, 24
  %bt = add i64 %n64, 7
  %bitsbytes = lshr i64 %bt, 3
  %total = add i64 %nbytes, %bitsbytes
  %arr = call ptr @malloc(i64 %total)
  %arrnull = icmp eq ptr %arr, null
  br i1 %arrnull, label %free_empty, label %init
init:
  %cntv = alloca i64
  store i64 0, ptr %cntv
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %init ], [ %zi1, %zbody ]
  %zdone = icmp uge i64 %zi, %bitsbytes
  br i1 %zdone, label %loop, label %zbody
zbody:
  %zbase = getelementptr i8, ptr %arr, i64 %nbytes
  %zp = getelementptr i8, ptr %zbase, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  br label %zloop
loop:
  %i = phi i64 [ 0, %zloop ], [ %i2, %next ]
  %done = icmp uge i64 %i, %n64
  br i1 %done, label %fin, label %body
body:
  %argp = getelementptr ptr, ptr %argv, i64 %i
  %warg = load ptr, ptr %argp
  %need = call i32 @WideCharToMultiByte(i32 65001, i32 0, ptr %warg, i32 -1, ptr null, i32 0, ptr null, ptr null)
  %bad = icmp sle i32 %need, 0
  br i1 %bad, label %next, label %alloc2
alloc2:
  %need64 = sext i32 %need to i64
  %tmp = call ptr @malloc(i64 %need64)
  %tmpnull = icmp eq ptr %tmp, null
  br i1 %tmpnull, label %next, label %conv
conv:
  %wrote = call i32 @WideCharToMultiByte(i32 65001, i32 0, ptr %warg, i32 -1, ptr %tmp, i32 %need, ptr null, ptr null)
  %wbad = icmp sle i32 %wrote, 0
  br i1 %wbad, label %free_tmp, label %make
make:
  %len = sub i64 %need64, 1
  %s = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %tmp, i64 %len)
  %ok = extractvalue { i1, ptr, i64, i64 } %s, 0
  br i1 %ok, label %store, label %free_tmp
store:
  %cnt = load i64, ptr %cntv
  %off = mul i64 %cnt, 24
  %slot = getelementptr i8, ptr %arr, i64 %off
  %s1 = extractvalue { i1, ptr, i64, i64 } %s, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %s, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %s, 3
  store ptr %s1, ptr %slot
  %sp2 = getelementptr i8, ptr %slot, i64 8
  store i64 %s2, ptr %sp2
  %sp3 = getelementptr i8, ptr %slot, i64 16
  store i64 %s3, ptr %sp3
  %bbase = getelementptr i8, ptr %arr, i64 %nbytes
  %boff = lshr i64 %cnt, 3
  %bp = getelementptr i8, ptr %bbase, i64 %boff
  %cur = load i8, ptr %bp
  %bit = and i64 %cnt, 7
  %bit8 = trunc i64 %bit to i8
  %mask = shl i8 1, %bit8
  %nbit = or i8 %cur, %mask
  store i8 %nbit, ptr %bp
  %cnt1 = add i64 %cnt, 1
  store i64 %cnt1, ptr %cntv
  br label %free_tmp
free_tmp:
  call void @free(ptr %tmp)
  br label %next
next:
  %i2 = add i64 %i, 1
  br label %loop
fin:
  %ff = call ptr @LocalFree(ptr %argv)
  %cntf = load i64, ptr %cntv
  %v0 = insertvalue { ptr, i64, i64 } undef, ptr %arr, 0
  %v1 = insertvalue { ptr, i64, i64 } %v0, i64 %cntf, 1
  %v2 = insertvalue { ptr, i64, i64 } %v1, i64 %n64, 2
  ret { ptr, i64, i64 } %v2
free_empty:
  %fe = call ptr @LocalFree(ptr %argv)
  br label %empty
}

"#
            } else {
                r#"define { ptr, i64, i64 } @__man_std_process_args() {
entry:
  %f = call ptr @fopen(ptr @.std.proc.cmdline, ptr @.std.mode.rb)
  %fnul = icmp eq ptr %f, null
  br i1 %fnul, label %empty, label %open
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
open:
  %bufv = alloca ptr
  %capv = alloca i64
  %lenv = alloca i64
  %cntv = alloca i64
  %posv = alloca i64
  store i64 0, ptr %cntv
  store i64 0, ptr %posv
  %first = call ptr @malloc(i64 4096)
  %bnul = icmp eq ptr %first, null
  br i1 %bnul, label %fail_f, label %init
init:
  store ptr %first, ptr %bufv
  store i64 4096, ptr %capv
  store i64 0, ptr %lenv
  br label %loop
loop:
  %buf = load ptr, ptr %bufv
  %cap = load i64, ptr %capv
  %len = load i64, ptr %lenv
  %avail = sub i64 %cap, %len
  %full = icmp eq i64 %avail, 0
  br i1 %full, label %grow, label %read
grow:
  %cap2 = mul i64 %cap, 2
  %nb = call ptr @malloc(i64 %cap2)
  %gnul = icmp eq ptr %nb, null
  br i1 %gnul, label %fail_buf, label %grow_ok
grow_ok:
  call void @llvm.memcpy.p0.p0.i64(ptr %nb, ptr %buf, i64 %len, i1 false)
  call void @free(ptr %buf)
  store ptr %nb, ptr %bufv
  store i64 %cap2, ptr %capv
  br label %loop
read:
  %bp = getelementptr i8, ptr %buf, i64 %len
  %got = call i64 @fread(ptr %bp, i64 1, i64 %avail, ptr %f)
  %len2 = add i64 %len, %got
  store i64 %len2, ptr %lenv
  %more = icmp eq i64 %got, %avail
  br i1 %more, label %loop, label %done
done:
  %bufd = load ptr, ptr %bufv
  %lend = load i64, ptr %lenv
  %cl = call i32 @fclose(ptr %f)
  %zero = icmp eq i64 %lend, 0
  br i1 %zero, label %free_empty, label %alloc_arr
alloc_arr:
  %nbytes = mul i64 %lend, 24
  %bt = add i64 %lend, 7
  %bitsbytes = lshr i64 %bt, 3
  %total = add i64 %nbytes, %bitsbytes
  %arr = call ptr @malloc(i64 %total)
  %anul = icmp eq ptr %arr, null
  br i1 %anul, label %free_empty, label %initbits
initbits:
  %bzw = alloca i64
  store i64 0, ptr %bzw
  br label %zloop
zloop:
  %zi = load i64, ptr %bzw
  %zdone = icmp uge i64 %zi, %bitsbytes
  br i1 %zdone, label %sloop, label %zbody
zbody:
  %zbase = getelementptr i8, ptr %arr, i64 %nbytes
  %zp = getelementptr i8, ptr %zbase, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  store i64 %zi1, ptr %bzw
  br label %zloop
sloop:
  %pos = load i64, ptr %posv
  %sdone = icmp uge i64 %pos, %lend
  br i1 %sdone, label %fin, label %seg
seg:
  br label %scan
scan:
  %e = phi i64 [ %pos, %seg ], [ %e2, %scancont ]
  %eend = icmp uge i64 %e, %lend
  br i1 %eend, label %eval, label %chk
chk:
  %ep = getelementptr i8, ptr %bufd, i64 %e
  %b = load i8, ptr %ep
  %isnul = icmp eq i8 %b, 0
  br i1 %isnul, label %eval, label %scancont
scancont:
  %e2 = add i64 %e, 1
  br label %scan
eval:
  %seglen = sub i64 %e, %pos
  %nonzero = icmp sgt i64 %seglen, 0
  br i1 %nonzero, label %trycopy, label %advance
trycopy:
  %sp = getelementptr i8, ptr %bufd, i64 %pos
  %valid = call i1 @__man_utf8_valid(ptr %sp, i64 %seglen)
  br i1 %valid, label %copyseg, label %advance
copyseg:
  %s = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %sp, i64 %seglen)
  %ok = extractvalue { i1, ptr, i64, i64 } %s, 0
  br i1 %ok, label %put, label %advance
put:
  %cnt = load i64, ptr %cntv
  %off = mul i64 %cnt, 24
  %slot = getelementptr i8, ptr %arr, i64 %off
  %s1 = extractvalue { i1, ptr, i64, i64 } %s, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %s, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %s, 3
  store ptr %s1, ptr %slot
  %sp2 = getelementptr i8, ptr %slot, i64 8
  store i64 %s2, ptr %sp2
  %sp3 = getelementptr i8, ptr %slot, i64 16
  store i64 %s3, ptr %sp3
  %vbase = getelementptr i8, ptr %arr, i64 %nbytes
  %vbyte = lshr i64 %cnt, 3
  %vptr = getelementptr i8, ptr %vbase, i64 %vbyte
  %vcur = load i8, ptr %vptr
  %vbit = and i64 %cnt, 7
  %vbit8 = trunc i64 %vbit to i8
  %vmask = shl i8 1, %vbit8
  %vnbit = or i8 %vcur, %vmask
  store i8 %vnbit, ptr %vptr
  %cnt1 = add i64 %cnt, 1
  store i64 %cnt1, ptr %cntv
  br label %advance
advance:
  %nextpos = add i64 %e, 1
  store i64 %nextpos, ptr %posv
  br label %sloop
fin:
  call void @free(ptr %bufd)
  %cntf = load i64, ptr %cntv
  %v0 = insertvalue { ptr, i64, i64 } undef, ptr %arr, 0
  %v1 = insertvalue { ptr, i64, i64 } %v0, i64 %cntf, 1
  %v2 = insertvalue { ptr, i64, i64 } %v1, i64 %lend, 2
  ret { ptr, i64, i64 } %v2
fail_buf:
  %b1 = load ptr, ptr %bufv
  call void @free(ptr %b1)
  br label %fail_f
free_empty:
  call void @free(ptr %bufd)
  br label %empty
fail_f:
  %cf = call i32 @fclose(ptr %f)
  br label %empty
}

"#
            };
            late_helpers.push_str(args_text);
        }
        if std_readdir {
            if let Some((pay, some_tag, none_tag)) = option_vec_string_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                let readdir_text = if std_win {
                    r#"define void @__man_std_fs_read_dir(ptr %out, ptr %path, i64 %plen) {
entry:
  %buf = alloca i8, i64 592, align 8
  %cntv = alloca i64
  %cnt2v = alloca i64
  %pl32 = trunc i64 %plen to i32
  %wn = call i32 @MultiByteToWideChar(i32 65001, i32 0, ptr %path, i32 %pl32, ptr null, i32 0)
  %wnbad = icmp sle i32 %wn, 0
  br i1 %wnbad, label %none, label %walloc
walloc:
  %wn64 = zext i32 %wn to i64
  %wchars = add i64 %wn64, 3
  %wbytes = mul i64 %wchars, 2
  %wpath = call ptr @malloc(i64 %wbytes)
  %wpathnul = icmp eq ptr %wpath, null
  br i1 %wpathnul, label %none, label %wconv
wconv:
  %wrotep = call i32 @MultiByteToWideChar(i32 65001, i32 0, ptr %path, i32 %pl32, ptr %wpath, i32 %wn)
  %wrotepbad = icmp sle i32 %wrotep, 0
  br i1 %wrotepbad, label %free_none, label %append
append:
  %wslashp = getelementptr i16, ptr %wpath, i64 %wn64
  store i16 92, ptr %wslashp
  %wstarp = getelementptr i16, ptr %wpath, i64 %wn64
  %wstar1 = getelementptr i16, ptr %wstarp, i64 1
  store i16 42, ptr %wstar1
  %wnullp = getelementptr i16, ptr %wpath, i64 %wn64
  %wnull1 = getelementptr i16, ptr %wnullp, i64 2
  store i16 0, ptr %wnull1
  store i64 0, ptr %cntv
  %h = call ptr @FindFirstFileW(ptr %wpath, ptr %buf)
  %hi = ptrtoint ptr %h to i64
  %hbad = icmp eq i64 %hi, -1
  br i1 %hbad, label %find_none, label %p1body
find_none:
  %ge = call i32 @GetLastError()
  %m1e2 = icmp eq i32 %ge, 2
  %m1e3 = icmp eq i32 %ge, 3
  %m1miss = or i1 %m1e2, %m1e3
  %m1e5 = icmp eq i32 %ge, 5
  %m1c1 = select i1 %m1miss, i32 2, i32 5
  %m1c2 = select i1 %m1e5, i32 13, i32 %m1c1
  %m1p = call ptr @_errno()
  store i32 %m1c2, ptr %m1p
  br label %free_none
p1body:
  %namep = getelementptr i8, ptr %buf, i64 44
  %nlen = call i64 @wcslen(ptr %namep)
  %c0 = load i16, ptr %namep
  %c1p = getelementptr i16, ptr %namep, i64 1
  %c1 = load i16, ptr %c1p
  %dot0 = icmp eq i16 %c0, 46
  %dot1 = icmp eq i16 %c1, 46
  %is1 = icmp eq i64 %nlen, 1
  %is2 = icmp eq i64 %nlen, 2
  %skip1 = and i1 %is1, %dot0
  %dotboth = and i1 %dot0, %dot1
  %skip2 = and i1 %is2, %dotboth
  %skip = or i1 %skip1, %skip2
  br i1 %skip, label %p1next, label %p1inc
p1inc:
  %c = load i64, ptr %cntv
  %c1v = add i64 %c, 1
  store i64 %c1v, ptr %cntv
  br label %p1next
p1next:
  %rc = call i32 @FindNextFileW(ptr %h, ptr %buf)
  %more = icmp ne i32 %rc, 0
  br i1 %more, label %p1body, label %p1done
p1done:
  %cl = call i32 @FindClose(ptr %h)
  %n = load i64, ptr %cntv
  %iszero = icmp eq i64 %n, 0
  br i1 %iszero, label %some_empty, label %alloc
alloc:
  %nbytes = mul i64 %n, 24
  %bt = add i64 %n, 7
  %bits = lshr i64 %bt, 3
  %total = add i64 %nbytes, %bits
  %arr = call ptr @malloc(i64 %total)
  %arrnull = icmp eq ptr %arr, null
  br i1 %arrnull, label %free_none, label %zinit
zinit:
  %zi = phi i64 [ 0, %alloc ], [ %zi1, %zbody ]
  %zdone = icmp uge i64 %zi, %bits
  br i1 %zdone, label %open2, label %zbody
zbody:
  %zbase = getelementptr i8, ptr %arr, i64 %nbytes
  %zp = getelementptr i8, ptr %zbase, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  br label %zinit
open2:
  %h2 = call ptr @FindFirstFileW(ptr %wpath, ptr %buf)
  %h2i = ptrtoint ptr %h2 to i64
  %h2bad = icmp eq i64 %h2i, -1
  br i1 %h2bad, label %find2_none, label %finit
find2_none:
  %ge2 = call i32 @GetLastError()
  %m2e2 = icmp eq i32 %ge2, 2
  %m2e3 = icmp eq i32 %ge2, 3
  %m2miss = or i1 %m2e2, %m2e3
  %m2e5 = icmp eq i32 %ge2, 5
  %m2c1 = select i1 %m2miss, i32 2, i32 5
  %m2c2 = select i1 %m2e5, i32 13, i32 %m2c1
  %m2p = call ptr @_errno()
  store i32 %m2c2, ptr %m2p
  br label %free_arr_none
finit:
  store i64 0, ptr %cnt2v
  br label %p2body
p2body:
  %namep2 = getelementptr i8, ptr %buf, i64 44
  %dnlen = call i64 @wcslen(ptr %namep2)
  %d0 = load i16, ptr %namep2
  %d1p = getelementptr i16, ptr %namep2, i64 1
  %d1 = load i16, ptr %d1p
  %ddot0 = icmp eq i16 %d0, 46
  %ddot1 = icmp eq i16 %d1, 46
  %dis1 = icmp eq i64 %dnlen, 1
  %dis2 = icmp eq i64 %dnlen, 2
  %dskip1 = and i1 %dis1, %ddot0
  %ddotboth = and i1 %ddot0, %ddot1
  %dskip2 = and i1 %dis2, %ddotboth
  %dskip = or i1 %dskip1, %dskip2
  br i1 %dskip, label %p2next, label %p2conv
p2conv:
  %need32 = call i32 @WideCharToMultiByte(i32 65001, i32 0, ptr %namep2, i32 -1, ptr null, i32 0, ptr null, ptr null)
  %needbad = icmp sle i32 %need32, 0
  br i1 %needbad, label %p2next, label %p2alloc
p2alloc:
  %need64 = sext i32 %need32 to i64
  %tmp = call ptr @malloc(i64 %need64)
  %tmpnull = icmp eq ptr %tmp, null
  br i1 %tmpnull, label %p2next, label %p2conv2
p2conv2:
  %wrote = call i32 @WideCharToMultiByte(i32 65001, i32 0, ptr %namep2, i32 -1, ptr %tmp, i32 %need32, ptr null, ptr null)
  %wbad = icmp sle i32 %wrote, 0
  br i1 %wbad, label %p2free, label %p2str
p2str:
  %slen = sub i64 %need64, 1
  %s = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %tmp, i64 %slen)
  %sok = extractvalue { i1, ptr, i64, i64 } %s, 0
  br i1 %sok, label %p2store, label %p2free
p2store:
  %c2 = load i64, ptr %cnt2v
  %off = mul i64 %c2, 24
  %slot = getelementptr i8, ptr %arr, i64 %off
  %s1 = extractvalue { i1, ptr, i64, i64 } %s, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %s, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %s, 3
  store ptr %s1, ptr %slot
  %sp2 = getelementptr i8, ptr %slot, i64 8
  store i64 %s2, ptr %sp2
  %sp3 = getelementptr i8, ptr %slot, i64 16
  store i64 %s3, ptr %sp3
  %bbase = getelementptr i8, ptr %arr, i64 %nbytes
  %boff = lshr i64 %c2, 3
  %bp = getelementptr i8, ptr %bbase, i64 %boff
  %cur = load i8, ptr %bp
  %bit = and i64 %c2, 7
  %bit8 = trunc i64 %bit to i8
  %mask = shl i8 1, %bit8
  %nbit = or i8 %cur, %mask
  store i8 %nbit, ptr %bp
  %c2v = add i64 %c2, 1
  store i64 %c2v, ptr %cnt2v
  br label %p2free
p2free:
  call void @free(ptr %tmp)
  br label %p2next
p2next:
  %rc2 = call i32 @FindNextFileW(ptr %h2, ptr %buf)
  %more2 = icmp ne i32 %rc2, 0
  br i1 %more2, label %p2body, label %p2done
p2done:
  %cl2 = call i32 @FindClose(ptr %h2)
  %len = load i64, ptr %cnt2v
  store i32 __SOME__, ptr %out
  %payp = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %arr, ptr %payp
  %payp1 = getelementptr i8, ptr %payp, i64 8
  store i64 %len, ptr %payp1
  %payp2 = getelementptr i8, ptr %payp, i64 16
  store i64 %n, ptr %payp2
  call void @free(ptr %wpath)
  ret void
some_empty:
  store i32 __SOME__, ptr %out
  %pay0 = getelementptr i8, ptr %out, i64 __PAY__
  store ptr null, ptr %pay0
  %pay0a = getelementptr i8, ptr %pay0, i64 8
  store i64 0, ptr %pay0a
  %pay0b = getelementptr i8, ptr %pay0, i64 16
  store i64 0, ptr %pay0b
  call void @free(ptr %wpath)
  ret void
free_arr_none:
  call void @free(ptr %arr)
  br label %free_none
free_none:
  call void @free(ptr %wpath)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#
                } else {
                    r#"define void @__man_std_fs_read_dir(ptr %out, ptr %path, i64 %plen) {
entry:
  %cntv = alloca i64
  %cnt2v = alloca i64
  %p1 = add i64 %plen, 1
  %pb = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pb, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pb, i64 %plen
  store i8 0, ptr %pend
  %d = call ptr @opendir(ptr %pb)
  %dnul = icmp eq ptr %d, null
  br i1 %dnul, label %none, label %p1init
p1init:
  store i64 0, ptr %cntv
  br label %p1loop
p1loop:
  %e = call ptr @readdir(ptr %d)
  %enul = icmp eq ptr %e, null
  br i1 %enul, label %p1done, label %p1body
p1body:
  %namep = getelementptr i8, ptr %e, i64 19
  %c0 = load i8, ptr %namep
  %c1p = getelementptr i8, ptr %namep, i64 1
  %c1 = load i8, ptr %c1p
  %c2p = getelementptr i8, ptr %namep, i64 2
  %c2 = load i8, ptr %c2p
  %dot0 = icmp eq i8 %c0, 46
  %dot1 = icmp eq i8 %c1, 46
  %zero1 = icmp eq i8 %c1, 0
  %zero2 = icmp eq i8 %c2, 0
  %one = and i1 %dot0, %zero1
  %dotboth = and i1 %dot0, %dot1
  %two = and i1 %dotboth, %zero2
  %skip = or i1 %one, %two
  br i1 %skip, label %p1loop, label %p1inc
p1inc:
  %c = load i64, ptr %cntv
  %c1v = add i64 %c, 1
  store i64 %c1v, ptr %cntv
  br label %p1loop
p1done:
  %cl = call i32 @closedir(ptr %d)
  %n = load i64, ptr %cntv
  %iszero = icmp eq i64 %n, 0
  br i1 %iszero, label %some_empty, label %alloc
alloc:
  %nbytes = mul i64 %n, 24
  %bt = add i64 %n, 7
  %bits = lshr i64 %bt, 3
  %total = add i64 %nbytes, %bits
  %arr = call ptr @malloc(i64 %total)
  %arrnull = icmp eq ptr %arr, null
  br i1 %arrnull, label %none, label %zinit
zinit:
  %zi = phi i64 [ 0, %alloc ], [ %zi1, %zbody ]
  %zdone = icmp uge i64 %zi, %bits
  br i1 %zdone, label %open2, label %zbody
zbody:
  %zbase = getelementptr i8, ptr %arr, i64 %nbytes
  %zp = getelementptr i8, ptr %zbase, i64 %zi
  store i8 0, ptr %zp
  %zi1 = add i64 %zi, 1
  br label %zinit
open2:
  %d2 = call ptr @opendir(ptr %pb)
  %d2nul = icmp eq ptr %d2, null
  br i1 %d2nul, label %free_arr_none, label %finit
finit:
  store i64 0, ptr %cnt2v
  br label %p2loop
p2loop:
  %e2 = call ptr @readdir(ptr %d2)
  %e2nul = icmp eq ptr %e2, null
  br i1 %e2nul, label %p2done, label %p2body
p2body:
  %namep2 = getelementptr i8, ptr %e2, i64 19
  %d0 = load i8, ptr %namep2
  %d1p = getelementptr i8, ptr %namep2, i64 1
  %d1 = load i8, ptr %d1p
  %d2p = getelementptr i8, ptr %namep2, i64 2
  %d2b = load i8, ptr %d2p
  %ddot0 = icmp eq i8 %d0, 46
  %ddot1 = icmp eq i8 %d1, 46
  %dzero1 = icmp eq i8 %d1, 0
  %dzero2 = icmp eq i8 %d2b, 0
  %dskip1 = and i1 %ddot0, %dzero1
  %ddotboth = and i1 %ddot0, %ddot1
  %dskip2 = and i1 %ddotboth, %dzero2
  %dskip = or i1 %dskip1, %dskip2
  br i1 %dskip, label %p2loop, label %p2len
p2len:
  %len = call i64 @strlen(ptr %namep2)
  %valid = call i1 @__man_utf8_valid(ptr %namep2, i64 %len)
  br i1 %valid, label %p2str, label %p2loop
p2str:
  %s = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %namep2, i64 %len)
  %sok = extractvalue { i1, ptr, i64, i64 } %s, 0
  br i1 %sok, label %p2store, label %p2loop
p2store:
  %c2v0 = load i64, ptr %cnt2v
  %off = mul i64 %c2v0, 24
  %slot = getelementptr i8, ptr %arr, i64 %off
  %s1 = extractvalue { i1, ptr, i64, i64 } %s, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %s, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %s, 3
  store ptr %s1, ptr %slot
  %sp2 = getelementptr i8, ptr %slot, i64 8
  store i64 %s2, ptr %sp2
  %sp3 = getelementptr i8, ptr %slot, i64 16
  store i64 %s3, ptr %sp3
  %bbase = getelementptr i8, ptr %arr, i64 %nbytes
  %boff = lshr i64 %c2v0, 3
  %bp = getelementptr i8, ptr %bbase, i64 %boff
  %cur = load i8, ptr %bp
  %bit = and i64 %c2v0, 7
  %bit8 = trunc i64 %bit to i8
  %mask = shl i8 1, %bit8
  %nbit = or i8 %cur, %mask
  store i8 %nbit, ptr %bp
  %c2v1 = add i64 %c2v0, 1
  store i64 %c2v1, ptr %cnt2v
  br label %p2loop
p2done:
  %cl2 = call i32 @closedir(ptr %d2)
  %len2 = load i64, ptr %cnt2v
  store i32 __SOME__, ptr %out
  %payp = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %arr, ptr %payp
  %payp1 = getelementptr i8, ptr %payp, i64 8
  store i64 %len2, ptr %payp1
  %payp2 = getelementptr i8, ptr %payp, i64 16
  store i64 %n, ptr %payp2
  ret void
some_empty:
  store i32 __SOME__, ptr %out
  %pay0 = getelementptr i8, ptr %out, i64 __PAY__
  store ptr null, ptr %pay0
  %pay0a = getelementptr i8, ptr %pay0, i64 8
  store i64 0, ptr %pay0a
  %pay0b = getelementptr i8, ptr %pay0, i64 16
  store i64 0, ptr %pay0b
  ret void
free_arr_none:
  call void @free(ptr %arr)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#
                };
                late_helpers.push_str(&fill(readdir_text));
            }
        }
        if std_readdir_result {
            if let (Some((pay, some_tag, none_tag)), Some((rpay, rok, rerr, vsz))) = (
                option_vec_string_layout(types),
                result_vec_string_error_layout(types),
            ) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                        .replace("__OPTSZ__", &(pay + vsz).to_string())
                        .replace("__VSZ__", &vsz.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_read_dir_result(ptr %out, ptr %path, i64 %plen) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_fs_read_dir(ptr %opt, ptr %path, i64 %plen)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __PAY__
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  call void @llvm.memcpy.p0.p0.i64(ptr %respay, ptr %opay, i64 __VSZ__, i1 false)
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_file_open {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__LOCALE__", locale_line)
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_open(ptr %out, ptr %path, i64 %plen, i32 %mode) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %isread = icmp eq i32 %mode, 0
  %iswrite = icmp eq i32 %mode, 1
  %isappend = icmp eq i32 %mode, 2
  %mp1 = select i1 %iswrite, ptr @.std.mode.wb, ptr @.std.mode.rw
  %mp2 = select i1 %isappend, ptr @.std.mode.ab, ptr %mp1
  %mp = select i1 %isread, ptr @.std.mode.rb, ptr %mp2
  %f0 = call ptr @fopen(ptr %pbuf, ptr %mp)
  %f0nul = icmp eq ptr %f0, null
  %isrw = icmp eq i32 %mode, 3
  %retry = and i1 %f0nul, %isrw
  br i1 %retry, label %retry_rw, label %after
retry_rw:
  %probe = call ptr @fopen(ptr %pbuf, ptr @.std.mode.rb)
  %probe_ok = icmp ne ptr %probe, null
  br i1 %probe_ok, label %fail_rw, label %create_rw
create_rw:
  %f1 = call ptr @fopen(ptr %pbuf, ptr @.std.mode.wpb)
  br label %after
fail_rw:
  %closed = call i32 @fclose(ptr %probe)
  br label %after
after:
  %f = phi ptr [%f0, %entry], [%f1, %create_rw], [null, %fail_rw]
  %fnul = icmp eq ptr %f, null
  br i1 %fnul, label %none, label %some
some:
  %h = ptrtoint ptr %f to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %h, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
        }
        if std_file_open_result {
            if let (Some((pay, some_tag, none_tag)), Some((rpay, rok, rerr))) =
                (option_i64_layout(types), result_file_error_layout(types))
            {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                        .replace("__OPTSZ__", &(pay + 8).to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_open_result(ptr %out, ptr %path, i64 %plen, i32 %mode) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_fs_open(ptr %opt, ptr %path, i64 %plen, i32 %mode)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __PAY__
  %h = load i64, ptr %opay
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  store i64 %h, ptr %respay
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                ));
            }
        }
        if std_file_read {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_read_some(ptr %out, i64 %h, ptr %buf, i64 %len) {
entry:
  %nullh = icmp eq i64 %h, 0
  br i1 %nullh, label %none, label %go
go:
  %f = inttoptr i64 %h to ptr
  %n = call i64 @fread(ptr %buf, i64 1, i64 %len, ptr %f)
  %e = call i32 @ferror(ptr %f)
  %bad = icmp ne i32 %e, 0
  br i1 %bad, label %none, label %some
some:
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %n, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
            if std_file_read_result {
                if let (Some((pay, _some_tag, none_tag)), Some((rpay, rok, rerr))) =
                    (option_i64_layout(types), result_file_error_layout(types))
                {
                    let fill = |h: &str| {
                        h.replace("__PAY__", &pay.to_string())
                            .replace("__NONE__", &none_tag.to_string())
                            .replace("__RPAY__", &rpay.to_string())
                            .replace("__ROK__", &rok.to_string())
                            .replace("__RERR__", &rerr.to_string())
                            .replace("__OPTSZ__", &(pay + 8).to_string())
                    };
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_fs_read_some_result(ptr %out, i64 %h, ptr %buf, i64 %len) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_fs_read_some(ptr %opt, i64 %h, ptr %buf, i64 %len)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __PAY__
  %val = load i64, ptr %opay
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  store i64 %val, ptr %respay
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                    ));
                }
            }
        }
        if std_file_write {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_fs_write_some(ptr %out, i64 %h, ptr %data, i64 %len) {
entry:
  %nullh = icmp eq i64 %h, 0
  br i1 %nullh, label %none, label %go
go:
  %f = inttoptr i64 %h to ptr
  %n = call i64 @fwrite(ptr %data, i64 1, i64 %len, ptr %f)
  %e = call i32 @ferror(ptr %f)
  %bad = icmp ne i32 %e, 0
  br i1 %bad, label %none, label %some
some:
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %n, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
            if std_file_write_result {
                if let (Some((pay, _some_tag, none_tag)), Some((rpay, rok, rerr))) =
                    (option_i64_layout(types), result_file_error_layout(types))
                {
                    let fill = |h: &str| {
                        h.replace("__PAY__", &pay.to_string())
                            .replace("__NONE__", &none_tag.to_string())
                            .replace("__RPAY__", &rpay.to_string())
                            .replace("__ROK__", &rok.to_string())
                            .replace("__RERR__", &rerr.to_string())
                            .replace("__OPTSZ__", &(pay + 8).to_string())
                    };
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_fs_write_some_result(ptr %out, i64 %h, ptr %data, i64 %len) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_fs_write_some(ptr %opt, i64 %h, ptr %data, i64 %len)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __PAY__
  %val = load i64, ptr %opay
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  store i64 %val, ptr %respay
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                    ));
                }
            }
        }
        if std_file_flush {
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_flush_file(i64 %h) {
entry:
  %nullh = icmp eq i64 %h, 0
  br i1 %nullh, label %none, label %go
go:
  %f = inttoptr i64 %h to ptr
  %r = call i32 @fflush(ptr %f)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
none:
  ret i1 false
}

"#,
            );
        }
        if std_file_close {
            late_helpers.push_str(
                r#"define i1 @__man_std_fs_close_file(i64 %h) {
entry:
  %nullh = icmp eq i64 %h, 0
  br i1 %nullh, label %none, label %go
go:
  %f = inttoptr i64 %h to ptr
  %r = call i32 @fclose(ptr %f)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
none:
  ret i1 false
}

"#,
            );
        }
        if std_alloc_try {
            if let Some((pay, some_tag, none_tag)) = option_ptr_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_alloc_try(ptr %out, i64 %n) {
entry:
  %p = call ptr @malloc(i64 %n)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %none, label %some
some:
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %p, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
        }
        if std_alloc_try_zeroed {
            if let Some((pay, some_tag, none_tag)) = option_ptr_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_alloc_try_zeroed(ptr %out, i64 %n) {
entry:
  %p = call ptr @malloc(i64 %n)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %none, label %zinit
zinit:
  br label %zloop
zloop:
  %i = phi i64 [ 0, %zinit ], [ %i1, %zbody ]
  %done = icmp uge i64 %i, %n
  br i1 %done, label %some, label %zbody
zbody:
  %zp = getelementptr i8, ptr %p, i64 %i
  store i8 0, ptr %zp
  %i1 = add i64 %i, 1
  br label %zloop
some:
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %p, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
        }
        if std_alloc_result {
            if let Some((rpay, rok, rerr, errtag, oom, _inv)) = result_ptr_alloc_error_layout(types)
            {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                        .replace("__ERROFF__", &(rpay + errtag).to_string())
                        .replace("__OOM__", &oom.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_alloc_result(ptr %out, i64 %n) {
entry:
  %p = call ptr @malloc(i64 %n)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %err, label %ok
ok:
  store i32 __ROK__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __RPAY__
  store ptr %p, ptr %pay
  ret void
err:
  store i32 __RERR__, ptr %out
  %ep = getelementptr i8, ptr %out, i64 __ERROFF__
  store i32 __OOM__, ptr %ep
  ret void
}

define void @__man_std_alloc_zeroed_result(ptr %out, i64 %n) {
entry:
  %p = call ptr @malloc(i64 %n)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %err, label %zinit
zinit:
  br label %zloop
zloop:
  %i = phi i64 [ 0, %zinit ], [ %i1, %zbody ]
  %done = icmp uge i64 %i, %n
  br i1 %done, label %ok, label %zbody
zbody:
  %zp = getelementptr i8, ptr %p, i64 %i
  store i8 0, ptr %zp
  %i1 = add i64 %i, 1
  br label %zloop
ok:
  store i32 __ROK__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __RPAY__
  store ptr %p, ptr %pay
  ret void
err:
  store i32 __RERR__, ptr %out
  %ep = getelementptr i8, ptr %out, i64 __ERROFF__
  store i32 __OOM__, ptr %ep
  ret void
}

"#,
                ));
            }
        }
        if std_alloc_layout_try {
            if let Some((_rpay, rok, rerr, tagoff, erroff, inv, sizeoff, alignoff)) =
                result_layout_alloc_error_layout(types)
            {
                let ptr32 = types.target().pointer_bits == 32;
                let (conv, szty, szv, alty, alv) = if ptr32 {
                    (
                        "  %size32 = trunc i64 %size to i32\n  %align32 = trunc i64 %align to i32\n",
                        "i32",
                        "%size32",
                        "i32",
                        "%align32",
                    )
                } else {
                    ("", "i64", "%size", "i64", "%align")
                };
                let fill = |h: &str| {
                    h.replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                        .replace("__TAGOFF__", &tagoff.to_string())
                        .replace("__ERROFF__", &erroff.to_string())
                        .replace("__INV__", &inv.to_string())
                        .replace("__SIZEOFF__", &sizeoff.to_string())
                        .replace("__ALIGNOFF__", &alignoff.to_string())
                        .replace("__CONV__", conv)
                        .replace("__SZTYPE__", szty)
                        .replace("__SZV__", szv)
                        .replace("__ALTYPE__", alty)
                        .replace("__ALV__", alv)
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_alloc_layout_try(ptr %out, i64 %size, i64 %align) {
entry:
  %zero = icmp eq i64 %align, 0
  br i1 %zero, label %bad, label %powcheck
powcheck:
  %am1 = sub i64 %align, 1
  %powand = and i64 %align, %am1
  %ispow = icmp eq i64 %powand, 0
  br i1 %ispow, label %sizecalc, label %bad
sizecalc:
  %pad = sub i64 %align, 1
  %max = sub i64 -1, %pad
  %ov = icmp ugt i64 %size, %max
  br i1 %ov, label %bad, label %ok
ok:
  %tp = getelementptr i8, ptr %out, i64 __TAGOFF__
  store i32 __ROK__, ptr %tp
  %sp = getelementptr i8, ptr %out, i64 __SIZEOFF__
  %ap = getelementptr i8, ptr %out, i64 __ALIGNOFF__
__CONV__  store __SZTYPE__ __SZV__, ptr %sp
  store __ALTYPE__ __ALV__, ptr %ap
  ret void
bad:
  %tp2 = getelementptr i8, ptr %out, i64 __TAGOFF__
  store i32 __RERR__, ptr %tp2
  %ep = getelementptr i8, ptr %out, i64 __ERROFF__
  store i32 __INV__, ptr %ep
  ret void
}

"#,
                ));
            }
        }
        if std_alloc_realloc {
            if let Some((rpay, rok, rerr, errtag, oom, inv)) = result_ptr_alloc_error_layout(types)
            {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                        .replace("__ERROFF__", &(rpay + errtag).to_string())
                        .replace("__OOM__", &oom.to_string())
                        .replace("__INV__", &inv.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_alloc_realloc_result(ptr %out, ptr %old, i64 %oldn, i64 %newn) {
entry:
  %z = icmp eq i64 %newn, 0
  br i1 %z, label %err_layout, label %alloc
alloc:
  %np = call ptr @malloc(i64 %newn)
  %isnull = icmp eq ptr %np, null
  br i1 %isnull, label %err_oom, label %chk
chk:
  %oldnul = icmp eq ptr %old, null
  br i1 %oldnul, label %ok, label %copy
copy:
  %lt = icmp ult i64 %oldn, %newn
  %min = select i1 %lt, i64 %oldn, i64 %newn
  call void @llvm.memcpy.p0.p0.i64(ptr %np, ptr %old, i64 %min, i1 false)
  call void @free(ptr %old)
  br label %ok
ok:
  store i32 __ROK__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __RPAY__
  store ptr %np, ptr %pay
  ret void
err_layout:
  store i32 __RERR__, ptr %out
  %ep_l = getelementptr i8, ptr %out, i64 __ERROFF__
  store i32 __INV__, ptr %ep_l
  ret void
err_oom:
  store i32 __RERR__, ptr %out
  %ep_o = getelementptr i8, ptr %out, i64 __ERROFF__
  store i32 __OOM__, ptr %ep_o
  ret void
}

"#,
                ));
            }
        }
        if std_alloc_pool {
            if let Some((pay, some_tag, none_tag)) = option_pool_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_alloc_pool_new(ptr %out, ptr %base, i64 %len, i64 %slot_size) {
entry:
  %bnul = icmp eq ptr %base, null
  br i1 %bnul, label %none, label %szchk
szchk:
  %small = icmp ult i64 %slot_size, 8
  %lensmall = icmp ult i64 %len, %slot_size
  %rem8 = urem i64 %slot_size, 8
  %mis8 = icmp ne i64 %rem8, 0
  %b0 = or i1 %small, %lensmall
  %b1 = or i1 %b0, %mis8
  br i1 %b1, label %none, label %alignchk
alignchk:
  %bi = ptrtoint ptr %base to i64
  %mis = and i64 %bi, 7
  %misnz = icmp ne i64 %mis, 0
  br i1 %misnz, label %none, label %count
count:
  %countv = udiv i64 %len, %slot_size
  %znull = icmp eq i64 %countv, 0
  br i1 %znull, label %none, label %init
init:
  %cm1 = sub i64 %countv, 1
  br label %loop
loop:
  %i = phi i64 [ 0, %init ], [ %i2, %body ]
  %done = icmp uge i64 %i, %countv
  br i1 %done, label %store, label %body
body:
  %off = mul i64 %i, %slot_size
  %sp = getelementptr i8, ptr %base, i64 %off
  %nxt = add i64 %i, 2
  %last = icmp eq i64 %i, %cm1
  %nxtv = select i1 %last, i64 0, i64 %nxt
  store i64 %nxtv, ptr %sp
  %i2 = add i64 %i, 1
  br label %loop
store:
  store i32 __SOME__, ptr %out
  %p = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %base, ptr %p
  %p1 = getelementptr i8, ptr %p, i64 8
  store i64 %len, ptr %p1
  %p2 = getelementptr i8, ptr %p, i64 16
  store i64 %slot_size, ptr %p2
  %p3 = getelementptr i8, ptr %p, i64 24
  store i64 1, ptr %p3
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define void @__man_std_alloc_pool_alloc(ptr %out, ptr %pool) {
entry:
  %fhp = getelementptr i8, ptr %pool, i64 24
  %head = load i64, ptr %fhp
  %z = icmp eq i64 %head, 0
  br i1 %z, label %none, label %some
some:
  %base = load ptr, ptr %pool
  %sszp = getelementptr i8, ptr %pool, i64 16
  %ssz = load i64, ptr %sszp
  %idx = sub i64 %head, 1
  %off = mul i64 %idx, %ssz
  %addr = getelementptr i8, ptr %base, i64 %off
  %next = load i64, ptr %addr
  store i64 %next, ptr %fhp
  store i32 __SOME__, ptr %out
  %p = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %addr, ptr %p
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_alloc_pool_free(ptr %pool, ptr %p) {
entry:
  %base = load ptr, ptr %pool
  %lenp = getelementptr i8, ptr %pool, i64 8
  %len = load i64, ptr %lenp
  %sszp = getelementptr i8, ptr %pool, i64 16
  %ssz = load i64, ptr %sszp
  %bi = ptrtoint ptr %base to i64
  %pi = ptrtoint ptr %p to i64
  %ltbase = icmp ult i64 %pi, %bi
  br i1 %ltbase, label %bad, label %chklen
chklen:
  %off = sub i64 %pi, %bi
  %inlen = icmp ult i64 %off, %len
  br i1 %inlen, label %chkmod, label %bad
chkmod:
  %rem = urem i64 %off, %ssz
  %aligned = icmp eq i64 %rem, 0
  br i1 %aligned, label %scaninit, label %bad
scaninit:
  %headp = getelementptr i8, ptr %pool, i64 24
  %head0 = load i64, ptr %headp
  br label %scan
scan:
  %h = phi i64 [ %head0, %scaninit ], [ %next, %scannext ]
  %iszero = icmp eq i64 %h, 0
  br i1 %iszero, label %insert, label %scanbody
scanbody:
  %hind = sub i64 %h, 1
  %hoff = mul i64 %hind, %ssz
  %haddr = getelementptr i8, ptr %base, i64 %hoff
  %same = icmp eq ptr %haddr, %p
  br i1 %same, label %bad, label %scannext
scannext:
  %next = load i64, ptr %haddr
  br label %scan
insert:
  store i64 %head0, ptr %p
  %idx = udiv i64 %off, %ssz
  %newhead = add i64 %idx, 1
  store i64 %newhead, ptr %headp
  ret i1 true
bad:
  ret i1 false
}

"#,
                ));
            }
        }
        if std_thread {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                if std_win {
                    late_helpers.push_str(&fill(
                        r#"define i32 @__man_std_thread_trampoline_value(ptr %arg) {
entry:
  %fp = load ptr, ptr %arg
  %r = call i64 %fp()
  %rp = getelementptr i8, ptr %arg, i64 8
  store i64 %r, ptr %rp
  ret i32 0
}

define void @__man_std_thread_spawn_value(ptr %out, ptr %fn) {
entry:
  %arg = call ptr @malloc(i64 16)
  %anul = icmp eq ptr %arg, null
  br i1 %anul, label %none, label %aok
aok:
  store ptr %fn, ptr %arg
  %hb = call ptr @malloc(i64 16)
  %hnul = icmp eq ptr %hb, null
  br i1 %hnul, label %free_arg, label %go
go:
  %h = call ptr @CreateThread(ptr null, i64 0, ptr @__man_std_thread_trampoline_value, ptr %arg, i32 0, ptr null)
  %bad = icmp eq ptr %h, null
  br i1 %bad, label %free_both, label %some
some:
  %hi = ptrtoint ptr %h to i64
  store i64 %hi, ptr %hb
  %ap = getelementptr i8, ptr %hb, i64 8
  store ptr %arg, ptr %ap
  %hbi = ptrtoint ptr %hb to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hbi, ptr %pay
  ret void
free_arg:
  call void @free(ptr %arg)
  br label %none
free_both:
  call void @free(ptr %hb)
  call void @free(ptr %arg)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

define void @__man_std_thread_join_value(ptr %out, i64 %hb) {
entry:
  %z = icmp eq i64 %hb, 0
  br i1 %z, label %none, label %go
go:
  %hp = inttoptr i64 %hb to ptr
  %hi = load i64, ptr %hp
  %hd = inttoptr i64 %hi to ptr
  %r = call i32 @WaitForSingleObject(ptr %hd, i32 -1)
  %ok = icmp eq i32 %r, 0
  br i1 %ok, label %get, label %none
get:
  %c = call i32 @CloseHandle(ptr %hd)
  %app = getelementptr i8, ptr %hp, i64 8
  %arg = load ptr, ptr %app
  %rp = getelementptr i8, ptr %arg, i64 8
  %res = load i64, ptr %rp
  call void @free(ptr %arg)
  call void @free(ptr %hp)
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %res, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_thread_detach(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  %r = call i32 @CloseHandle(ptr %p)
  %ok = icmp ne i32 %r, 0
  ret i1 %ok
bad:
  ret i1 false
}

"#,
                    ));
                } else {
                    late_helpers.push_str(&fill(
                        r#"define ptr @__man_std_thread_trampoline_value(ptr %arg) {
entry:
  %fp = load ptr, ptr %arg
  %r = call i64 %fp()
  %rp = getelementptr i8, ptr %arg, i64 8
  store i64 %r, ptr %rp
  ret ptr null
}

define void @__man_std_thread_spawn_value(ptr %out, ptr %fn) {
entry:
  %arg = call ptr @malloc(i64 16)
  %anul = icmp eq ptr %arg, null
  br i1 %anul, label %none, label %aok
aok:
  store ptr %fn, ptr %arg
  %hb = call ptr @malloc(i64 16)
  %hnul = icmp eq ptr %hb, null
  br i1 %hnul, label %free_arg, label %go
go:
  %tidp = alloca i64
  store i64 0, ptr %tidp
  %r = call i32 @pthread_create(ptr %tidp, ptr null, ptr @__man_std_thread_trampoline_value, ptr %arg)
  %bad = icmp ne i32 %r, 0
  br i1 %bad, label %free_both, label %some
some:
  %tid = load i64, ptr %tidp
  store i64 %tid, ptr %hb
  %ap = getelementptr i8, ptr %hb, i64 8
  store ptr %arg, ptr %ap
  %hbi = ptrtoint ptr %hb to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hbi, ptr %pay
  ret void
free_arg:
  call void @free(ptr %arg)
  br label %none
free_both:
  call void @free(ptr %hb)
  call void @free(ptr %arg)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

define void @__man_std_thread_join_value(ptr %out, i64 %hb) {
entry:
  %z = icmp eq i64 %hb, 0
  br i1 %z, label %none, label %go
go:
  %hp = inttoptr i64 %hb to ptr
  %tid = load i64, ptr %hp
  %r = call i32 @pthread_join(i64 %tid, ptr null)
  %ok = icmp eq i32 %r, 0
  br i1 %ok, label %get, label %none
get:
  %app = getelementptr i8, ptr %hp, i64 8
  %arg = load ptr, ptr %app
  %rp = getelementptr i8, ptr %arg, i64 8
  %res = load i64, ptr %rp
  call void @free(ptr %arg)
  call void @free(ptr %hp)
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %res, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_thread_detach(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %r = call i32 @pthread_detach(i64 %h)
  %ok = icmp eq i32 %r, 0
  ret i1 %ok
bad:
  ret i1 false
}

"#,
                    ));
                }
            }
        }
        if std_event {
            if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                if std_win {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_event_loop_new(ptr %out) {
entry:
  %p = call ptr @malloc(i64 320)
  %nul = icmp eq ptr %p, null
  br i1 %nul, label %none, label %init
init:
  call void @InitializeCriticalSection(ptr %p)
  %cv = getelementptr i8, ptr %p, i64 64
  call void @InitializeConditionVariable(ptr %cv)
  %hp = getelementptr i8, ptr %p, i64 256
  store i64 0, ptr %hp
  %tp = getelementptr i8, ptr %p, i64 264
  store i64 0, ptr %tp
  %cp = getelementptr i8, ptr %p, i64 272
  store i64 0, ptr %cp
  %clp = getelementptr i8, ptr %p, i64 280
  store i64 0, ptr %clp
  %hi = ptrtoint ptr %p to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hi, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_event_loop_post(i64 %h, i64 %v) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  call void @EnterCriticalSection(ptr %p)
  %cntp = getelementptr i8, ptr %p, i64 272
  %cnt = load i64, ptr %cntp
  %full = icmp uge i64 %cnt, 16
  %clp = getelementptr i8, ptr %p, i64 280
  %cl = load i64, ptr %clp
  %closed = icmp ne i64 %cl, 0
  %bad2 = or i1 %full, %closed
  br i1 %bad2, label %unlock_bad, label %push
push:
  %tailp = getelementptr i8, ptr %p, i64 264
  %tail = load i64, ptr %tailp
  %q = getelementptr i8, ptr %p, i64 128
  %off = mul i64 %tail, 8
  %qp = getelementptr i8, ptr %q, i64 %off
  store i64 %v, ptr %qp
  %tail1 = add i64 %tail, 1
  %tailm = urem i64 %tail1, 16
  store i64 %tailm, ptr %tailp
  %cnt1 = add i64 %cnt, 1
  store i64 %cnt1, ptr %cntp
  %cv = getelementptr i8, ptr %p, i64 64
  call void @WakeConditionVariable(ptr %cv)
  call void @LeaveCriticalSection(ptr %p)
  ret i1 true
unlock_bad:
  call void @LeaveCriticalSection(ptr %p)
  ret i1 false
bad:
  ret i1 false
}

define void @__man_std_event_loop_poll(ptr %out, i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %none, label %go
go:
  %p = inttoptr i64 %h to ptr
  call void @EnterCriticalSection(ptr %p)
  br label %loop
loop:
  %cntp = getelementptr i8, ptr %p, i64 272
  %cnt = load i64, ptr %cntp
  %has = icmp ugt i64 %cnt, 0
  br i1 %has, label %pop, label %chk
chk:
  %clp = getelementptr i8, ptr %p, i64 280
  %cl = load i64, ptr %clp
  %closed = icmp ne i64 %cl, 0
  br i1 %closed, label %none_unlock, label %wait
wait:
  %cv = getelementptr i8, ptr %p, i64 64
  call i32 @SleepConditionVariableCS(ptr %cv, ptr %p, i32 -1)
  br label %loop
pop:
  %headp = getelementptr i8, ptr %p, i64 256
  %head = load i64, ptr %headp
  %q = getelementptr i8, ptr %p, i64 128
  %off = mul i64 %head, 8
  %qp = getelementptr i8, ptr %q, i64 %off
  %val = load i64, ptr %qp
  %head1 = add i64 %head, 1
  %headm = urem i64 %head1, 16
  store i64 %headm, ptr %headp
  %cnt1 = sub i64 %cnt, 1
  store i64 %cnt1, ptr %cntp
  call void @LeaveCriticalSection(ptr %p)
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %val, ptr %pay
  ret void
none_unlock:
  call void @LeaveCriticalSection(ptr %p)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

define void @__man_std_event_loop_try_poll(ptr %out, i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %none, label %go
go:
  %p = inttoptr i64 %h to ptr
  call void @EnterCriticalSection(ptr %p)
  %cntp = getelementptr i8, ptr %p, i64 272
  %cnt = load i64, ptr %cntp
  %has = icmp ugt i64 %cnt, 0
  br i1 %has, label %pop, label %none_unlock
pop:
  %headp = getelementptr i8, ptr %p, i64 256
  %head = load i64, ptr %headp
  %q = getelementptr i8, ptr %p, i64 128
  %off = mul i64 %head, 8
  %qp = getelementptr i8, ptr %q, i64 %off
  %val = load i64, ptr %qp
  %head1 = add i64 %head, 1
  %headm = urem i64 %head1, 16
  store i64 %headm, ptr %headp
  %cnt1 = sub i64 %cnt, 1
  store i64 %cnt1, ptr %cntp
  call void @LeaveCriticalSection(ptr %p)
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %val, ptr %pay
  ret void
none_unlock:
  call void @LeaveCriticalSection(ptr %p)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_event_loop_close(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  call void @EnterCriticalSection(ptr %p)
  %clp = getelementptr i8, ptr %p, i64 280
  store i64 1, ptr %clp
  %cv = getelementptr i8, ptr %p, i64 64
  call void @WakeAllConditionVariable(ptr %cv)
  call void @LeaveCriticalSection(ptr %p)
  ret i1 true
bad:
  ret i1 false
}

define i1 @__man_std_event_loop_free(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  call void @DeleteCriticalSection(ptr %p)
  call void @free(ptr %p)
  ret i1 true
bad:
  ret i1 false
}

"#,
                    ));
                } else {
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_event_loop_new(ptr %out) {
entry:
  %p = call ptr @malloc(i64 320)
  %nul = icmp eq ptr %p, null
  br i1 %nul, label %none, label %init
init:
  %r = call i32 @pthread_mutex_init(ptr %p, ptr null)
  %bad = icmp ne i32 %r, 0
  br i1 %bad, label %none, label %cinit
cinit:
  %cv = getelementptr i8, ptr %p, i64 64
  %r2 = call i32 @pthread_cond_init(ptr %cv, ptr null)
  %bad2 = icmp ne i32 %r2, 0
  br i1 %bad2, label %fail2, label %ok
fail2:
  %d = call i32 @pthread_mutex_destroy(ptr %p)
  call void @free(ptr %p)
  br label %none
ok:
  %hp = getelementptr i8, ptr %p, i64 256
  store i64 0, ptr %hp
  %tp = getelementptr i8, ptr %p, i64 264
  store i64 0, ptr %tp
  %cp = getelementptr i8, ptr %p, i64 272
  store i64 0, ptr %cp
  %clp = getelementptr i8, ptr %p, i64 280
  store i64 0, ptr %clp
  %hi = ptrtoint ptr %p to i64
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %hi, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_event_loop_post(i64 %h, i64 %v) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  %lr = call i32 @pthread_mutex_lock(ptr %p)
  %lbad = icmp ne i32 %lr, 0
  br i1 %lbad, label %bad, label %locked
locked:
  %cntp = getelementptr i8, ptr %p, i64 272
  %cnt = load i64, ptr %cntp
  %full = icmp uge i64 %cnt, 16
  %clp = getelementptr i8, ptr %p, i64 280
  %cl = load i64, ptr %clp
  %closed = icmp ne i64 %cl, 0
  %bad2 = or i1 %full, %closed
  br i1 %bad2, label %unlock_bad, label %push
push:
  %tailp = getelementptr i8, ptr %p, i64 264
  %tail = load i64, ptr %tailp
  %q = getelementptr i8, ptr %p, i64 128
  %off = mul i64 %tail, 8
  %qp = getelementptr i8, ptr %q, i64 %off
  store i64 %v, ptr %qp
  %tail1 = add i64 %tail, 1
  %tailm = urem i64 %tail1, 16
  store i64 %tailm, ptr %tailp
  %cnt1 = add i64 %cnt, 1
  store i64 %cnt1, ptr %cntp
  %cv = getelementptr i8, ptr %p, i64 64
  %sr = call i32 @pthread_cond_signal(ptr %cv)
  %ur = call i32 @pthread_mutex_unlock(ptr %p)
  %ok = icmp eq i32 %ur, 0
  ret i1 %ok
unlock_bad:
  %ur2 = call i32 @pthread_mutex_unlock(ptr %p)
  ret i1 false
bad:
  ret i1 false
}

define void @__man_std_event_loop_poll(ptr %out, i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %none, label %go
go:
  %p = inttoptr i64 %h to ptr
  %lr = call i32 @pthread_mutex_lock(ptr %p)
  %lbad = icmp ne i32 %lr, 0
  br i1 %lbad, label %none, label %loop
loop:
  %cntp = getelementptr i8, ptr %p, i64 272
  %cnt = load i64, ptr %cntp
  %has = icmp ugt i64 %cnt, 0
  br i1 %has, label %pop, label %chk
chk:
  %clp = getelementptr i8, ptr %p, i64 280
  %cl = load i64, ptr %clp
  %closed = icmp ne i64 %cl, 0
  br i1 %closed, label %none_unlock, label %wait
wait:
  %cv = getelementptr i8, ptr %p, i64 64
  %wr = call i32 @pthread_cond_wait(ptr %cv, ptr %p)
  br label %loop
pop:
  %headp = getelementptr i8, ptr %p, i64 256
  %head = load i64, ptr %headp
  %q = getelementptr i8, ptr %p, i64 128
  %off = mul i64 %head, 8
  %qp = getelementptr i8, ptr %q, i64 %off
  %val = load i64, ptr %qp
  %head1 = add i64 %head, 1
  %headm = urem i64 %head1, 16
  store i64 %headm, ptr %headp
  %cnt1 = sub i64 %cnt, 1
  store i64 %cnt1, ptr %cntp
  %ur = call i32 @pthread_mutex_unlock(ptr %p)
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %val, ptr %pay
  ret void
none_unlock:
  %ur2 = call i32 @pthread_mutex_unlock(ptr %p)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

define void @__man_std_event_loop_try_poll(ptr %out, i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %none, label %go
go:
  %p = inttoptr i64 %h to ptr
  %lr = call i32 @pthread_mutex_lock(ptr %p)
  %lbad = icmp ne i32 %lr, 0
  br i1 %lbad, label %none, label %chk
chk:
  %cntp = getelementptr i8, ptr %p, i64 272
  %cnt = load i64, ptr %cntp
  %has = icmp ugt i64 %cnt, 0
  br i1 %has, label %pop, label %none_unlock
pop:
  %headp = getelementptr i8, ptr %p, i64 256
  %head = load i64, ptr %headp
  %q = getelementptr i8, ptr %p, i64 128
  %off = mul i64 %head, 8
  %qp = getelementptr i8, ptr %q, i64 %off
  %val = load i64, ptr %qp
  %head1 = add i64 %head, 1
  %headm = urem i64 %head1, 16
  store i64 %headm, ptr %headp
  %cnt1 = sub i64 %cnt, 1
  store i64 %cnt1, ptr %cntp
  %ur = call i32 @pthread_mutex_unlock(ptr %p)
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %val, ptr %pay
  ret void
none_unlock:
  %ur2 = call i32 @pthread_mutex_unlock(ptr %p)
  br label %none
none:
  store i32 __NONE__, ptr %out
  ret void
}

define i1 @__man_std_event_loop_close(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  %lr = call i32 @pthread_mutex_lock(ptr %p)
  %lbad = icmp ne i32 %lr, 0
  br i1 %lbad, label %bad, label %locked
locked:
  %clp = getelementptr i8, ptr %p, i64 280
  store i64 1, ptr %clp
  %cv = getelementptr i8, ptr %p, i64 64
  %br = call i32 @pthread_cond_broadcast(ptr %cv)
  %ur = call i32 @pthread_mutex_unlock(ptr %p)
  %ok = icmp eq i32 %ur, 0
  ret i1 %ok
bad:
  ret i1 false
}

define i1 @__man_std_event_loop_free(i64 %h) {
entry:
  %z = icmp eq i64 %h, 0
  br i1 %z, label %bad, label %go
go:
  %p = inttoptr i64 %h to ptr
  %cv = getelementptr i8, ptr %p, i64 64
  %cr = call i32 @pthread_cond_destroy(ptr %cv)
  %mr = call i32 @pthread_mutex_destroy(ptr %p)
  %cok = icmp eq i32 %cr, 0
  %mok = icmp eq i32 %mr, 0
  %ok = and i1 %cok, %mok
  br i1 %ok, label %dofree, label %bad
dofree:
  call void @free(ptr %p)
  ret i1 true
bad:
  ret i1 false
}

"#,
                    ));
                }
            }
        }
        if std_ffi_cstr_len || std_ffi_cstr_string {
            late_helpers.push_str(
                r#"define i64 @__man_std_ffi_cstr_len(ptr %p) {
entry:
  %nul = icmp eq ptr %p, null
  br i1 %nul, label %zero, label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %i2, %body ]
  %q = getelementptr i8, ptr %p, i64 %i
  %c = load i8, ptr %q
  %done = icmp eq i8 %c, 0
  br i1 %done, label %finish, label %body
body:
  %i2 = add i64 %i, 1
  br label %loop
finish:
  ret i64 %i
zero:
  ret i64 0
}

"#,
            );
        }
        if std_ffi_cstr_string {
            if let Some((pay, some_tag, none_tag)) = option_string_layout(types) {
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_ffi_cstr_to_string(ptr %out, ptr %p) {
entry:
  %nul = icmp eq ptr %p, null
  br i1 %nul, label %none, label %scan0
scan0:
  br label %scan
scan:
  %i = phi i64 [ 0, %scan0 ], [ %i2, %body ]
  %q = getelementptr i8, ptr %p, i64 %i
  %c = load i8, ptr %q
  %done = icmp eq i8 %c, 0
  br i1 %done, label %have, label %body
body:
  %i2 = add i64 %i, 1
  br label %scan
have:
  %valid = call i1 @__man_utf8_valid(ptr %p, i64 %i)
  br i1 %valid, label %mk, label %none
mk:
  %s = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %p, i64 %i)
  %ok = extractvalue { i1, ptr, i64, i64 } %s, 0
  br i1 %ok, label %some, label %none
some:
  store i32 __SOME__, ptr %out
  %s1 = extractvalue { i1, ptr, i64, i64 } %s, 1
  %s2 = extractvalue { i1, ptr, i64, i64 } %s, 2
  %s3 = extractvalue { i1, ptr, i64, i64 } %s, 3
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %s1, ptr %pay
  %p1 = getelementptr i8, ptr %pay, i64 8
  store i64 %s2, ptr %p1
  %p2 = getelementptr i8, ptr %pay, i64 16
  store i64 %s3, ptr %p2
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
        }
        if std_ffi_abi_check {
            if let Some((rpay, rok, rerr, err_tag_off, unsupported)) =
                result_unit_abi_error_layout(types)
            {
                let fill = |h: &str| {
                    h.replace("__RPAY__", &rpay.to_string())
                        .replace("__ROK__", &rok.to_string())
                        .replace("__RERR__", &rerr.to_string())
                        .replace("__ERRTAG__", &err_tag_off.to_string())
                        .replace("__UNSUP__", &unsupported.to_string())
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_ffi_abi_check(ptr %out, i32 %version, i32 %supported) {
entry:
  %ok = icmp ule i32 %version, %supported
  br i1 %ok, label %okb, label %bad
okb:
  store i32 __ROK__, ptr %out
  ret void
bad:
  store i32 __RERR__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __RPAY__
  %et = getelementptr i8, ptr %pay, i64 __ERRTAG__
  store i32 __UNSUP__, ptr %et
  ret void
}

"#,
                ));
            }
        }
        if std_region_alloc {
            if let Some((pay, some_tag, none_tag)) = option_ptr_layout(types) {
                let ptr32 = types.target().pointer_bits == 32;
                let (len_off, cur_off, len_load, cur_load, cur_store) = if ptr32 {
                    (
                        "4",
                        "8",
                        "  %len32 = load i32, ptr %p_len\n  %len = zext i32 %len32 to i64\n",
                        "  %cur32 = load i32, ptr %p_cur\n  %cursor = zext i32 %cur32 to i64\n",
                        "  %end32 = trunc i64 %end to i32\n  store i32 %end32, ptr %p_cur\n",
                    )
                } else {
                    (
                        "8",
                        "16",
                        "  %len = load i64, ptr %p_len\n",
                        "  %cursor = load i64, ptr %p_cur\n",
                        "  store i64 %end, ptr %p_cur\n",
                    )
                };
                let fill = |h: &str| {
                    h.replace("__PAY__", &pay.to_string())
                        .replace("__SOME__", &some_tag.to_string())
                        .replace("__NONE__", &none_tag.to_string())
                        .replace("__LEN_OFF__", len_off)
                        .replace("__CUR_OFF__", cur_off)
                        .replace("__LEN_LOAD__", len_load)
                        .replace("__CUR_LOAD__", cur_load)
                        .replace("__CUR_STORE__", cur_store)
                };
                late_helpers.push_str(&fill(
                    r#"define void @__man_std_alloc_region_alloc(ptr %out, ptr %region, i64 %size, i64 %align) {
entry:
  %zero = icmp eq i64 %align, 0
  br i1 %zero, label %none, label %powcheck
powcheck:
  %am1 = sub i64 %align, 1
  %powand = and i64 %align, %am1
  %ispow = icmp eq i64 %powand, 0
  br i1 %ispow, label %calc, label %none
calc:
  %base = load ptr, ptr %region
  %p_len = getelementptr i8, ptr %region, i64 __LEN_OFF__
  %p_cur = getelementptr i8, ptr %region, i64 __CUR_OFF__
__LEN_LOAD____CUR_LOAD__
  %pad = sub i64 %align, 1
  %len_ok = icmp uge i64 %len, %pad
  br i1 %len_ok, label %cursorcheck, label %none
cursorcheck:
  %max_cur = sub i64 %len, %pad
  %cur_ok = icmp ule i64 %cursor, %max_cur
  br i1 %cur_ok, label %align_ok, label %none
align_ok:
  %basei = ptrtoint ptr %base to i64
  %anchor = add i64 %basei, %cursor
  %sum = add i64 %anchor, %pad
  %nmask = xor i64 %pad, -1
  %alignedi = and i64 %sum, %nmask
  %aligned = sub i64 %alignedi, %basei
  %rem = sub i64 %len, %aligned
  %size_ok = icmp ule i64 %size, %rem
  br i1 %size_ok, label %ok, label %none
ok:
  %end = add i64 %aligned, %size
__CUR_STORE__
  %addr = inttoptr i64 %alignedi to ptr
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store ptr %addr, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                ));
            }
            if std_region_try_alloc {
                let ptr32 = types.target().pointer_bits == 32;
                let (len_off, cur_off, len_load, cur_load, cur_store) = if ptr32 {
                    (
                        "4",
                        "8",
                        "  %len32 = load i32, ptr %p_len\n  %len = zext i32 %len32 to i64\n",
                        "  %cur32 = load i32, ptr %p_cur\n  %cursor = zext i32 %cur32 to i64\n",
                        "  %end32 = trunc i64 %end to i32\n  store i32 %end32, ptr %p_cur\n",
                    )
                } else {
                    (
                        "8",
                        "16",
                        "  %len = load i64, ptr %p_len\n",
                        "  %cursor = load i64, ptr %p_cur\n",
                        "  store i64 %end, ptr %p_cur\n",
                    )
                };
                if let Some((rpay, rok, rerr, errtag, oom, inv)) =
                    result_ptr_alloc_error_layout(types)
                {
                    let fill = |h: &str| {
                        h.replace("__RPAY__", &rpay.to_string())
                            .replace("__ROK__", &rok.to_string())
                            .replace("__RERR__", &rerr.to_string())
                            .replace("__ERROFF__", &(rpay + errtag).to_string())
                            .replace("__OOM__", &oom.to_string())
                            .replace("__INV__", &inv.to_string())
                            .replace("__LEN_OFF__", len_off)
                            .replace("__CUR_OFF__", cur_off)
                            .replace("__LEN_LOAD__", len_load)
                            .replace("__CUR_LOAD__", cur_load)
                            .replace("__CUR_STORE__", cur_store)
                    };
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_alloc_region_try_alloc(ptr %out, ptr %region, i64 %size, i64 %align) {
entry:
  %zero = icmp eq i64 %align, 0
  br i1 %zero, label %bad_layout, label %powcheck
powcheck:
  %am1 = sub i64 %align, 1
  %powand = and i64 %align, %am1
  %ispow = icmp eq i64 %powand, 0
  br i1 %ispow, label %calc, label %bad_layout
calc:
  %base = load ptr, ptr %region
  %p_len = getelementptr i8, ptr %region, i64 __LEN_OFF__
  %p_cur = getelementptr i8, ptr %region, i64 __CUR_OFF__
__LEN_LOAD____CUR_LOAD__
  %pad = sub i64 %align, 1
  %len_ok = icmp uge i64 %len, %pad
  br i1 %len_ok, label %cursorcheck, label %oom
cursorcheck:
  %max_cur = sub i64 %len, %pad
  %cur_ok = icmp ule i64 %cursor, %max_cur
  br i1 %cur_ok, label %align_ok, label %oom
align_ok:
  %basei = ptrtoint ptr %base to i64
  %anchor = add i64 %basei, %cursor
  %sum = add i64 %anchor, %pad
  %nmask = xor i64 %pad, -1
  %alignedi = and i64 %sum, %nmask
  %aligned = sub i64 %alignedi, %basei
  %rem = sub i64 %len, %aligned
  %size_ok = icmp ule i64 %size, %rem
  br i1 %size_ok, label %ok, label %oom
ok:
  %end = add i64 %aligned, %size
__CUR_STORE__
  %addr = inttoptr i64 %alignedi to ptr
  store i32 __ROK__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __RPAY__
  store ptr %addr, ptr %pay
  ret void
bad_layout:
  store i32 __RERR__, ptr %out
  %ep_l = getelementptr i8, ptr %out, i64 __ERROFF__
  store i32 __INV__, ptr %ep_l
  ret void
oom:
  store i32 __RERR__, ptr %out
  %ep_o = getelementptr i8, ptr %out, i64 __ERROFF__
  store i32 __OOM__, ptr %ep_o
  ret void
}

"#,
                    ));
                }
            }
        }
        if std_io_error {
            late_helpers.push_str(
                r#"define i32 @__man_std_io_error_kind(i32 %code) {
entry:
  %e2 = icmp eq i32 %code, 2
  br i1 %e2, label %bb_notfound, label %test13
bb_notfound:
  ret i32 0
test13:
  %e13 = icmp eq i32 %code, 13
  br i1 %e13, label %bb_perm, label %test17
bb_perm:
  ret i32 1
test17:
  %e17 = icmp eq i32 %code, 17
  br i1 %e17, label %bb_exists, label %test22
bb_exists:
  ret i32 2
test22:
  %e22 = icmp eq i32 %code, 22
  br i1 %e22, label %bb_invalid, label %test4
bb_invalid:
  ret i32 3
test4:
  %e4 = icmp eq i32 %code, 4
  br i1 %e4, label %bb_intr, label %test110
bb_intr:
  ret i32 6
test110:
  %e110 = icmp eq i32 %code, 110
  br i1 %e110, label %bb_timeout, label %test138
test138:
  %e138 = icmp eq i32 %code, 138
  br i1 %e138, label %bb_timeout, label %test12
bb_timeout:
  ret i32 5
test12:
  %e12 = icmp eq i32 %code, 12
  br i1 %e12, label %bb_oom, label %bb_other
bb_oom:
  ret i32 10
bb_other:
  ret i32 11
}

"#,
            );
            late_helpers.push_str(
                r#"define void @__man_std_io_error_build(ptr %out, i64 %code) {
entry:
  %c32 = trunc i64 %code to i32
  %tag = call i32 @__man_std_io_error_kind(i32 %c32)
  store i32 %tag, ptr %out
  %cp = getelementptr i8, ptr %out, i64 4
  store i32 %c32, ptr %cp
  ret void
}

"#,
            );
        }
        if std_stat {
            let st_size = if std_win { "56" } else { "144" };
            let stat_call = if std_win { "_stat64" } else { "stat" };
            let size_off = if std_win { "24" } else { "48" };
            let mode_off = if std_win { "6" } else { "24" };
            let mode_load = if std_win {
                "  %m16 = load i16, ptr %mp\n  %m32 = zext i16 %m16 to i32\n"
            } else {
                "  %m32 = load i32, ptr %mp\n"
            };
            if std_file_size {
                if let Some((pay, some_tag, none_tag)) = option_i64_layout(types) {
                    let fill = |h: &str| {
                        h.replace("__PAY__", &pay.to_string())
                            .replace("__SOME__", &some_tag.to_string())
                            .replace("__NONE__", &none_tag.to_string())
                            .replace("__ST_SIZE__", st_size)
                            .replace("__SIZE_OFF__", size_off)
                            .replace("__STAT__", stat_call)
                            .replace("__LOCALE__", locale_line)
                    };
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_fs_file_size(ptr %out, ptr %path, i64 %plen) {
entry:
__LOCALE__
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %st = alloca [__ST_SIZE__ x i8]
  %r = call i32 @__STAT__(ptr %pbuf, ptr %st)
  %ok = icmp eq i32 %r, 0
  br i1 %ok, label %some, label %none
some:
  %szp = getelementptr i8, ptr %st, i64 __SIZE_OFF__
  %sz = load i64, ptr %szp
  store i32 __SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __PAY__
  store i64 %sz, ptr %pay
  ret void
none:
  store i32 __NONE__, ptr %out
  ret void
}

"#,
                    ));
                }
            }
            if std_file_size_result {
                if let (Some((pay, some_tag, none_tag)), Some((rpay, rok, rerr))) =
                    (option_i64_layout(types), result_file_error_layout(types))
                {
                    let fill = |h: &str| {
                        h.replace("__PAY__", &pay.to_string())
                            .replace("__SOME__", &some_tag.to_string())
                            .replace("__NONE__", &none_tag.to_string())
                            .replace("__RPAY__", &rpay.to_string())
                            .replace("__ROK__", &rok.to_string())
                            .replace("__RERR__", &rerr.to_string())
                            .replace("__OPTSZ__", &(pay + 8).to_string())
                    };
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_fs_file_size_result(ptr %out, ptr %path, i64 %plen) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_fs_file_size(ptr %opt, ptr %path, i64 %plen)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __PAY__
  %val = load i64, ptr %opay
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  store i64 %val, ptr %respay
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                    ));
                }
            }
            let mk_stat_bool = |name: &str, bits: u32| -> String {
                format!(
                    "define i1 @__man_std_fs_{name}(ptr %path, i64 %plen) {{\nentry:\n{locale_line}  %p1 = add i64 %plen, 1\n  %pbuf = alloca i8, i64 %p1\n  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)\n  %pend = getelementptr i8, ptr %pbuf, i64 %plen\n  store i8 0, ptr %pend\n  %st = alloca [{st_size} x i8]\n  %r = call i32 @{stat_call}(ptr %pbuf, ptr %st)\n  %ok = icmp eq i32 %r, 0\n  br i1 %ok, label %chk, label %no\nchk:\n  %mp = getelementptr i8, ptr %st, i64 {mode_off}\n{mode_load}  %anded = and i32 %m32, 61440\n  %is = icmp eq i32 %anded, {bits}\n  ret i1 %is\nno:\n  ret i1 false\n}}\n\n"
                )
            };
            if std_is_dir {
                late_helpers.push_str(&mk_stat_bool("is_dir", 16384));
            }
            if std_is_file {
                late_helpers.push_str(&mk_stat_bool("is_file", 32768));
            }
            if std_is_symlink {
                if std_win {
                    // Windows：GetFileAttributesW 判 reparse point，再用 FindFirstFileW 的
                    // dwReserved0（offset 36）= IO_REPARSE_TAG_SYMLINK 精确区分符号链接与 junction。
                    late_helpers.push_str(
                        r#"define i1 @__man_std_fs_is_symlink(ptr %path, i64 %plen) {
entry:
  %pl32 = trunc i64 %plen to i32
  %wn = call i32 @MultiByteToWideChar(i32 65001, i32 0, ptr %path, i32 %pl32, ptr null, i32 0)
  %wnbad = icmp sle i32 %wn, 0
  br i1 %wnbad, label %no, label %walloc
walloc:
  %wn64 = zext i32 %wn to i64
  %wchars = add i64 %wn64, 1
  %wpath = alloca i16, i64 %wchars
  %n = call i32 @MultiByteToWideChar(i32 65001, i32 0, ptr %path, i32 %pl32, ptr %wpath, i32 %wn)
  %nbad = icmp sle i32 %n, 0
  br i1 %nbad, label %no, label %nul
nul:
  %ep = getelementptr i16, ptr %wpath, i64 %wn64
  %attrs = call i32 @GetFileAttributesW(ptr %wpath)
  %invalid = icmp eq i32 %attrs, -1
  br i1 %invalid, label %no, label %repchk
repchk:
  %isrep = and i32 %attrs, 1024
  %rep = icmp ne i32 %isrep, 0
  br i1 %rep, label %find, label %no
find:
  %buf = alloca i8, i64 592, align 8
  %h = call ptr @FindFirstFileW(ptr %wpath, ptr %buf)
  %hi = ptrtoint ptr %h to i64
  %hbad = icmp eq i64 %hi, -1
  br i1 %hbad, label %no, label %tag
tag:
  %tagp = getelementptr i8, ptr %buf, i64 36
  %tagv = load i32, ptr %tagp
  %issym = icmp eq i32 %tagv, -1610612724
  %cl = call i32 @FindClose(ptr %h)
  ret i1 %issym
no:
  ret i1 false
}

"#,
                    );
                } else {
                    let helper = r#"define i1 @__man_std_fs_is_symlink(ptr %path, i64 %plen) {
entry:
  %p1 = add i64 %plen, 1
  %pbuf = alloca i8, i64 %p1
  call void @llvm.memcpy.p0.p0.i64(ptr %pbuf, ptr %path, i64 %plen, i1 false)
  %pend = getelementptr i8, ptr %pbuf, i64 %plen
  store i8 0, ptr %pend
  %st = alloca [__ST_SIZE__ x i8]
  %r = call i32 @lstat(ptr %pbuf, ptr %st)
  %ok = icmp eq i32 %r, 0
  br i1 %ok, label %chk, label %no
chk:
  %mp = getelementptr i8, ptr %st, i64 24
  %m32 = load i32, ptr %mp
  %anded = and i32 %m32, 61440
  %is = icmp eq i32 %anded, 40960
  ret i1 %is
no:
  ret i1 false
}

"#
                    .replace("__ST_SIZE__", st_size);
                    late_helpers.push_str(&helper);
                }
            }
            if std_metadata {
                if let (
                    Some((size_pay, size_some, _)),
                    Some((_opt_ty, meta_pay, meta_some, meta_none, meta_ty)),
                ) = (option_i64_layout(types), option_metadata_layout(types))
                {
                    let len_off = types.field_offset(meta_ty, 0).unwrap_or(0);
                    let isdir_off = types.field_offset(meta_ty, 1).unwrap_or(8);
                    let issym_off = types.field_offset(meta_ty, 2).unwrap_or(9);
                    let helper =
                        r#"define void @__man_std_fs_metadata(ptr %out, ptr %path, i64 %plen) {
entry:
  %sz = alloca [32 x i8], align 8
  call void @__man_std_fs_file_size(ptr %sz, ptr %path, i64 %plen)
  %tag = load i32, ptr %sz
  %ok = icmp eq i32 %tag, __SIZE_SOME__
  br i1 %ok, label %some, label %none
some:
  store i32 __META_SOME__, ptr %out
  %pay = getelementptr i8, ptr %out, i64 __META_PAY__
  %szp = getelementptr i8, ptr %sz, i64 __SIZE_PAY__
  %len = load i64, ptr %szp
  %lenp = getelementptr i8, ptr %pay, i64 __LEN_OFF__
  store i64 %len, ptr %lenp
  %isdir = call i1 @__man_std_fs_is_dir(ptr %path, i64 %plen)
  %isdir8 = zext i1 %isdir to i8
  %isdirp = getelementptr i8, ptr %pay, i64 __ISDIR_OFF__
  store i8 %isdir8, ptr %isdirp
  %issym = call i1 @__man_std_fs_is_symlink(ptr %path, i64 %plen)
  %issym8 = zext i1 %issym to i8
  %issymp = getelementptr i8, ptr %pay, i64 __ISSYM_OFF__
  store i8 %issym8, ptr %issymp
  ret void
none:
  store i32 __META_NONE__, ptr %out
  ret void
}

"#
                        .replace("__SIZE_SOME__", &size_some.to_string())
                        .replace("__META_SOME__", &meta_some.to_string())
                        .replace("__META_NONE__", &meta_none.to_string())
                        .replace("__META_PAY__", &meta_pay.to_string())
                        .replace("__SIZE_PAY__", &size_pay.to_string())
                        .replace("__LEN_OFF__", &len_off.to_string())
                        .replace("__ISDIR_OFF__", &isdir_off.to_string())
                        .replace("__ISSYM_OFF__", &issym_off.to_string());
                    late_helpers.push_str(&helper);
                }
            }
            if std_metadata_result {
                if let (
                    Some((_opt_ty, meta_pay, meta_some, meta_none, meta_ty)),
                    Some((rpay, rok, rerr)),
                ) = (
                    option_metadata_layout(types),
                    result_metadata_error_layout(types),
                ) {
                    let vsz = types.layout_of(meta_ty).size;
                    let fill = |h: &str| {
                        h.replace("__OPAY__", &meta_pay.to_string())
                            .replace("__SOME__", &meta_some.to_string())
                            .replace("__NONE__", &meta_none.to_string())
                            .replace("__RPAY__", &rpay.to_string())
                            .replace("__ROK__", &rok.to_string())
                            .replace("__RERR__", &rerr.to_string())
                            .replace("__OPTSZ__", &(meta_pay + vsz).to_string())
                            .replace("__VSZ__", &vsz.to_string())
                    };
                    late_helpers.push_str(&fill(
                        r#"define void @__man_std_fs_metadata_result(ptr %out, ptr %path, i64 %plen) {
entry:
  %opt = alloca i8, i64 __OPTSZ__, align 8
  call void @__man_std_fs_metadata(ptr %opt, ptr %path, i64 %plen)
  %tag = load i32, ptr %opt
  %isnone = icmp eq i32 %tag, __NONE__
  br i1 %isnone, label %fail, label %ok
ok:
  store i32 __ROK__, ptr %out
  %opay = getelementptr i8, ptr %opt, i64 __OPAY__
  %respay = getelementptr i8, ptr %out, i64 __RPAY__
  call void @llvm.memcpy.p0.p0.i64(ptr %respay, ptr %opay, i64 __VSZ__, i1 false)
  ret void
fail:
  store i32 __RERR__, ptr %out
  %errpay = getelementptr i8, ptr %out, i64 __RPAY__
  %ec = call i64 @__man_std_io_last_error()
  call void @__man_std_io_error_build(ptr %errpay, i64 %ec)
  ret void
}

"#,
                    ));
                }
            }
        }
    }
    // 失败语义：所有检查失败都跳到同一个 panic 入口。
    // 用户提供了 `#[panic_handler]` 就是它的**定义**；
    // 否则只能留声明——链接期会暴露缺失（lanc 会先报 E-NO-PANIC-HANDLER）。
    if !mir.fns.iter().any(|f| f.is_panic_handler) {
        if opts.hosted_default_panic {
            if !user_sym("abort") {
                out.push_str("declare void @abort() noreturn\n");
            }
            out.push_str(
            "define void @l.panic() noreturn {\nentry:\n  call void @abort()\n  unreachable\n}\n\n",
        );
        } else {
            out.push_str("declare void @l.panic() noreturn\n\n");
        }
    } else {
        out.push('\n');
    }

    for def in crate::ty::llvm_typedefs(types) {
        out.push_str(&def);
        out.push('\n');
    }
    if !types.is_empty() {
        out.push('\n');
    }

    // 不写 `declare`：本模块里的函数都会给出 `define`，
    // 同时 declare + define 会被 llvm-as 判为"重复定义"。
    // （库函数的声明等 L5 有 .mans 链接时再加。）

    // 函数名表：调用点用 `FnId` 索引它（`Callee::Fn` 只带 id）
    let names: Vec<String> = mir.fns.iter().map(fn_symbol).collect();

    // GL-11e（ISS-20270101-06）：**全局/静态变量 DWARF**——把调试元数据容器提前到全局发射之前：
    // `@G` 需要挂 `!dbg !<DIGlobalVariableExpression>`，类型 DIE 由 `debug_type_id` 生成（不可表示的
    // 类型不挂 !dbg、不发 DIE，旧行为）。`!0`（CU）/`!1`（DIFile）稍后在调试块定义（metadata 可前向引用）。
    // 编号空间不变：500_000 起变量/类型；DIGlobalVariableExpression+var 各占一个 id。
    let mut dbg_meta: Vec<String> = Vec::new();
    let mut var_next: u32 = 500_000;
    let mut ty_ids: std::collections::BTreeMap<(String, u64, &'static str), u32> =
        std::collections::BTreeMap::new();
    let mut ptr_ids: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    let mut struct_ids: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    // 已产生 DIGlobalVariableExpression 的 id 列表（顺序同 `mir.globals`；写进 CU 的 `globals:`）。
    let mut global_dbg_exprs: Vec<u32> = Vec::new();

    // 全局数据（`static mut`）：名字**不 mangle**，符号要能查
    for (gi, g) in mir.globals.iter().enumerate() {
        let lt = llvm_ty(types, g.ty);
        let init = global_init_text(types, g.ty, &g.init, &mir.strings, &mir.fns);
        // `static mut` 一律用 `global`（可写）；只读的以后再说
        // GL-04c M1：SpinLock<T>/Once<T> 静态值内部可变（原子锁字/状态字）→ 必须放可写数据段（`global`）；否则常量只读段 CAS 写入会 fault
        // B14-R17：递归到 struct/tuple/array/enum/Box 字段（含 SpinLock/Once 的聚合 static 也发 global）。
        let kw = if g.mutable || type_has_interior_mut(types, g.ty) {
            "global"
        } else {
            "constant"
        };
        // `#[repr(align(N))]`：显式对齐。没有它就只用类型的自然对齐——
        // `[u8; 4096]` 的自然对齐是 1，IDT 会变成 1 字节对齐。
        let align = match g.align {
            Some(n) => format!(", align {n}"),
            None => String::new(),
        };
        let section = match &g.section {
            Some(s) => format!(", section \"{s}\""),
            None => String::new(),
        };
        // GL-11e（ISS-20270101-06）：`-g` 下为全局/静态变量发 DWARF `DW_TAG_variable`（+ 类型 DIE），
        // 并挂到 `@G` 的 `!dbg`（DIGlobalVariableExpression）；类型不可用 DWARF 表示时不挂（旧行为）。
        // 作用域=编译单元 `!0`；`file`/`line` 来自 `MirGlobal.span`（经 `DebugSource.global_files/global_lines`，
        // 多文件用 1000+file_id）；行号 0/缺失时不发 `line`。修 ISS-06：此前只有 COFF 符号、无 DW_TAG_variable，
        // 且无 `DW_AT_decl_line`（2027-01-01 补齐 ISS-06 子项②）。
        let global_decl = debug.as_ref().map(|src| {
            let file_id = src.global_files.get(gi).copied().unwrap_or(0);
            let file_meta = if file_id == 0 { 1 } else { 1000 + file_id };
            let line = src.global_lines.get(gi).copied().unwrap_or(0);
            (file_meta, line)
        });
        let mut dbg_attach = String::new();
        if let Some((file_meta, line)) = global_decl {
            if let Some(ty_id) = debug_type_id(
                types,
                g.ty,
                &mut dbg_meta,
                &mut var_next,
                &mut ty_ids,
                &mut ptr_ids,
                &mut struct_ids,
                0,
            ) {
                let expr_id = var_next;
                var_next += 1;
                let var_id = var_next;
                var_next += 1;
                global_dbg_exprs.push(expr_id);
                dbg_meta.push(format!(
                    "!{expr_id} = !DIGlobalVariableExpression(var: !{var_id}, expr: !DIExpression())"
                ));
                let line_field = if line > 0 {
                    format!("line: {line}, ")
                } else {
                    String::new()
                };
                dbg_meta.push(format!(
                    "!{var_id} = distinct !DIGlobalVariable(name: \"{}\", linkageName: \"{}\", \
                     scope: !0, file: !{file_meta}, {line_field}type: !{ty_id}, isLocal: false, isDefinition: true)",
                    escape_meta(&g.name),
                    escape_meta(&g.name)
                ));
                dbg_attach = format!(", !dbg !{expr_id}");
            }
        }
        out.push_str(&format!(
            "@{0} = internal {kw} {lt} {init}{section}{align}{dbg_attach}\n",
            g.name
        ));
    }
    if !mir.globals.is_empty() {
        out.push('\n');
    }
    // L8b-5：字符串字面量的只读字节（`Mir.strings` 与 `Rvalue::StrLit.index` 对应）
    for (i, text) in mir.strings.iter().enumerate() {
        let n = text.len();
        out.push_str(&format!(
            "@.str.{i} = private unnamed_addr constant [{n} x i8] c\"{}\"\n",
            llvm_c_string(text)
        ));
    }
    if !mir.strings.is_empty() {
        out.push('\n');
    }
    // D67：vtable 常量（每个 (trait, 具体类型) 一份；槽位 = 实现函数符号，按声明顺序）
    if !mir.vtables.is_empty() {
        for vt in &mir.vtables {
            let slots: Vec<String> = vt
                .slots
                .iter()
                .map(|id| match mir.fns.get(id.0 as usize) {
                    Some(f) => format!("ptr @{}", fn_symbol(f)),
                    None => "ptr null".to_string(),
                })
                .collect();
            out.push_str(&format!(
                "@l.vtable.{}.{} = internal constant [{} x ptr] [{}]\n",
                vt.trait_id,
                vt.self_ty.0,
                slots.len(),
                slots.join(", ")
            ));
        }
        out.push('\n');
    }
    // D67 S3c：`dyn Fn` 的 vtable（按签名一份；槽 0 = 合成 thunk）
    if !mir.dyn_fn_vtables.is_empty() {
        for vt in &mir.dyn_fn_vtables {
            let sym = mir
                .fns
                .get(vt.thunk.0 as usize)
                .map(fn_symbol)
                .unwrap_or_else(|| format!("l.fn{}", vt.thunk.0));
            out.push_str(&format!(
                "@l.vtable.fn.{} = internal constant [1 x ptr] [ptr @{}]\n",
                vt.ty.0, sym
            ));
        }
        out.push('\n');
    }
    // L8c：Vec 的 push/get 按元素类型生成 helper（stride 必须与元素布局一致）。
    //
    // **必须排在所有用户函数之后**：`--freestanding` 的链接脚本断言 `_start` 等于镜像基址，
    // 而 `.text` 内的顺序就是 IR 里的定义顺序；helper 排在 `_start` 前面会让入口偏移
    // （`ld.lld` 报「入口必须等于镜像基址」）。字符串/格式化 helper 同理。
    let mut helper_tail = String::new();
    emit_vec_helpers(mir, types, &mut helper_tail);
    // 2027-01-01 GL-11a：枚举 ==/!= 的 tag+字段比较 helper（按枚举类型；用到时发）
    emit_enum_eq_helpers(mir, types, &mut helper_tail);
    // GL-11c R36：HashMap<i64, i64> 第一刀运行时（用到时发）
    if uses_hashmap(mir) {
        emit_hashmap_helpers(&mut helper_tail);
    }
    emit_string_helpers(mir, types, triple, &mut helper_tail);
    // GL-04a：按需生成 Drop glue（`__man_drop_<tyid>`），同样排在用户函数之后
    emit_drop_helpers(mir, types, &mut helper_tail);
    // GAP-07 R28：显式用户内存拷贝 helper（只在用到时发）；R13：目标位宽感知上限 + 重叠检测
    let ulimit = user_addr_limit(types);
    if uses_user_copy(mir) {
        emit_user_copy_helper(&mut helper_tail, ulimit);
    }
    // GAP-07 新一批 R2：checked 单元素用户内存读/写 helper（按元素类型；用到时发；R13 目标位宽上限）
    emit_user_rw_helpers(mir, types, &mut helper_tail);
    // GAP-07 新一批 R14：字节级严格批量 checked 读写 helper（用到时发；目标位宽上限 + 重叠检测）
    emit_user_bytes_helpers(mir, types, &mut helper_tail);
    // OQ-U-10（R34）：Cap 生命周期运行时（用到 Cap 时发；含 Drop glue 引用的 revoke；R13 目标位宽上限）
    if uses_cap(mir, types) {
        emit_cap_helpers(&mut helper_tail, ulimit);
    }

    // `#[used]`：把符号放进 `@llvm.used`，阻止 DCE。
    // IDT 这类**只在 asm 文本里被引用**的全局，IR 里没有使用者，不加这个会被优化掉（测试 I-05）。
    // `#[link_section]` 也必须进：否则 clang -O2 的 GlobalOpt 会把 internal 全局并回 `.data`，
    // 宿主 PE 里就看不到自定义 section（手工验证：加 `@llvm.used` 后 clang 才会保留）。
    let used_globals: Vec<&str> = mir
        .globals
        .iter()
        .filter(|g| g.used || g.section.is_some())
        .map(|g| g.name.as_str())
        .collect();
    if !used_globals.is_empty() {
        let ptrs: Vec<String> = used_globals.iter().map(|n| format!("ptr @{n}")).collect();
        out.push_str(&format!(
            "@llvm.used = appending global [{} x ptr] [{}], section \"llvm.metadata\"\n\n",
            used_globals.len(),
            ptrs.join(", ")
        ));
    }

    // 引导桩：multiboot 不保证 ESP 有效，而 LLVM 的序言（`pushl %ebp`）
    // 一定排在函数体之前——所以栈只能在**桩**里建，桩必须是 naked。
    //
    // **桩里还要清 `.bss`**：规划 §17.8-9 要求「启动清 `.bss`」。
    // 之前完全依赖 ELF loader 兜底（`FileSiz = 0`，loader 才会抹零），
    // 换 loader / 真机就不成立（见测试 I-10）。
    // 顺序：先建栈（不写内存）→ `rep stosb` 抹零 → 跳真入口。
    let ptr32 = types.target().pointer_bits == 32;
    if let Some(entry) = mir.fns.iter().find(|f| f.is_entry) {
        let entry_sym = fn_symbol(entry);
        // 不同架构的序言完全不同：
        // - x86：`movq $symbol, %rsp` 直接取链接期常量；
        // - aarch64：没有 64 位立即数 mov，必须 `adrp` + `:lo12:` 分两步；
        // - riscv64：用 `la` 伪指令（auipc/addi）。
        // 清 .bss 的循环也各写各的；**没有在 QEMU 上验过启动**，只保证汇编/链接。
        let stub = if triple.starts_with("aarch64") {
            format!(
                "adrp x0, __stack_top; add x0, x0, :lo12:__stack_top; mov sp, x0; \
                 adrp x1, __bss_start; add x1, x1, :lo12:__bss_start; \
                 adrp x2, __bss_end; add x2, x2, :lo12:__bss_end; \
                 sub x2, x2, x1; mov x3, #0; \
                 1: cbz x2, 2f; strb w3, [x1], #1; sub x2, x2, #1; b 1b; \
                 2: b {entry_sym}",
            )
        } else if triple.starts_with("riscv") {
            // riscv32/riscv64 的栈/清 bss 序言相同（`la` 伪指令按 XLEN 展开）。
            format!(
                "la t0, __stack_top; mv sp, t0; \
                 la t1, __bss_start; la t2, __bss_end; \
                 sub t2, t2, t1; li t3, 0; \
                 1: beqz t2, 2f; sb t3, 0(t1); addi t1, t1, 1; addi t2, t2, -1; j 1b; \
                 2: j {entry_sym}",
            )
        } else if ptr32 {
            format!(
                // GAP-18：进入 `_start` 时 DF 未定义；清 .bss 用 `rep stosb`，
                // 必须先 `cld`，否则会反向擦写、启动即损坏内存。
                // 同时打开 CR4.OSFXSR/OSXMMEXCPT（bit 9/10）：ISR 用 fxsave/fxrstor
                // 保存 x87/XMM 状态的前提；QEMU/x86_64 都支持 FXSR。
                "cld; movl $$__stack_top, %esp; movl %cr4, %eax; orl $$0x600, %eax; \
                 movl %eax, %cr4; movl $$__bss_start, %edi; movl $$__bss_end, %ecx; \
                 subl %edi, %ecx; xorl %eax, %eax; rep stosb; jmp {entry_sym}",
            )
        } else {
            format!(
                // GAP-18：同上，64 位 x86 的 `_start` 也先 `cld`，并打开
                // CR4.OSFXSR/OSXMMEXCPT 供 ISR 的 fxsave/fxrstor 使用。
                "cld; movq $$__stack_top, %rsp; movq %cr4, %rax; orq $$0x600, %rax; \
                 movq %rax, %cr4; movq $$__bss_start, %rdi; movq $$__bss_end, %rcx; \
                 subq %rdi, %rcx; xorl %eax, %eax; rep stosb; jmp {entry_sym}",
            )
        };
        out.push_str(&format!(
            "define void @_start() naked {{\n  call void asm sideeffect \"{stub}\", \"\"()\n  unreachable\n}}\n\n"
        ));
    }

    // `#[interrupt(N)]`：生成 `<name>_isr` 裸桩（设计 docs/l5b §6）。
    // 桩只做四件事：保存现场 → 16 字节对齐 → 调 Man handler → 恢复并 `iret`/`iretq`。
    // 32/64 位分别用 pushl/iret 与 pushq/iretq（`pusha` 在 64 位是 #UD，不能用）。
    //
    // **帧指针作为第一个参数传给 handler**：异常帧（RIP/CS/RFLAGS，无错误码的异常
    // 只有这三项）正好紧跟在保存的寄存器上面，桩把它算成指针放进第一个参数寄存器
    // （64 位 `%rdi`；32 位按 cdecl 压栈）。这样 handler 能打印真正的
    // RIP/CS/RFLAGS，而不是只见一个字符——L5b-4 的验收就要这个。
    // 不接收参数的 handler 不受影响：多余的第一个参数被忽略。
    for f in mir.fns.iter().filter(|f| f.is_interrupt.is_some()) {
        // 有些向量 CPU 会**多压一个错误码**（Intel SDM）：#DF/#TS/#NP/#SS/#GP/#PF/
        // #AC/#CP/#VC。这种向量如果照常 iretq，弹栈就会错位——返回地址变成错误码。
        // 所以：帧指针跳过错误码（handler 拿到的还是 RIP 打头），返回前把错误码弹掉。
        let vector = f.is_interrupt.unwrap_or(0);
        let ec = has_error_code(vector);
        let (prologue, args, epilogue, ret) = if ptr32 {
            (
                // GAP-18：保存 GP + ebx（之前漏存）；`fxsave` 保存 x87/XMM（512B，16 对齐）。
                // `ebx` 指向 **fxsave 区起始**（cdecl callee-saved，handler 会保留）。
                // 必须先 `subl` 再记地址：之前先记 `%esp` 再 `subl`，保存与恢复相差 512 字节
                // （第 141 轮 QEMU 往返测试抓到；fxrstor 从 fxsave 区**末尾**读，等于没恢复）。
                "pushl %eax; pushl %ebx; pushl %ecx; pushl %edx; pushl %esi; pushl %edi; \
                 pushl %ebp; movl %esp, %ebp; andl $$-16, %esp; subl $$512, %esp; \
                 movl %esp, %ebx; fxsave (%ebx)",
                // 7 个寄存器 × 4 = 28；带错误码再 +4。cdecl 传参，顺带把栈补回 16 对齐
                if ec {
                    "subl $$12, %esp; leal 32(%ebp), %eax; pushl %eax"
                } else {
                    "subl $$12, %esp; leal 28(%ebp), %eax; pushl %eax"
                },
                // 先恢复 x87/XMM，再恢复 GP；rsp 指向错误码（如果有），弹掉再 iret
                if ec {
                    "fxrstor (%ebx); movl %ebp, %esp; popl %ebp; popl %edi; popl %esi; \
                     popl %edx; popl %ecx; popl %ebx; popl %eax; addl $$4, %esp"
                } else {
                    "fxrstor (%ebx); movl %ebp, %esp; popl %ebp; popl %edi; popl %esi; \
                     popl %edx; popl %ecx; popl %ebx; popl %eax"
                },
                "iret",
            )
        } else {
            (
                // GAP-18：保存 GP + r12（之前漏存）；`fxsave64` 保存 x87/XMM（512B，16 对齐）。
                // `r12` 指向 **fxsave 区起始**（SysV callee-saved，handler 会保留）。
                // 必须先 `subq` 再记地址：之前先记 `%rsp` 再 `subq`，保存与恢复相差 512 字节
                // （第 141 轮 QEMU 往返测试抓到；fxrstor 从 fxsave 区**末尾**读，等于没恢复）。
                "pushq %rax; pushq %rcx; pushq %rdx; pushq %rsi; pushq %rdi; pushq %rbp; \
                 pushq %r8; pushq %r9; pushq %r10; pushq %r11; pushq %r12; movq %rsp, %rbp; \
                 andq $$-16, %rsp; subq $$512, %rsp; movq %rsp, %r12; fxsave64 (%r12)",
                // 11 个寄存器 × 8 = 88；带错误码再 +8。SysV 第一个参数在 %rdi
                if ec {
                    "leaq 96(%rbp), %rdi"
                } else {
                    "leaq 88(%rbp), %rdi"
                },
                if ec {
                    "fxrstor64 (%r12); movq %rbp, %rsp; popq %r12; popq %r11; popq %r10; \
                     popq %r9; popq %r8; popq %rbp; popq %rdi; popq %rsi; popq %rdx; \
                     popq %rcx; popq %rax; addq $$8, %rsp"
                } else {
                    "fxrstor64 (%r12); movq %rbp, %rsp; popq %r12; popq %r11; popq %r10; \
                     popq %r9; popq %r8; popq %rbp; popq %rdi; popq %rsi; popq %rdx; \
                     popq %rcx; popq %rax"
                },
                "iretq",
            )
        };
        out.push_str(&format!(
            "define void @{0}_isr() naked {{\n  call void asm sideeffect \
             \"{1}; {2}; call l.{0}; {3}; {4}\", \"\"()\n  unreachable\n}}\n\n",
            f.name, prologue, args, epilogue, ret
        ));
    }

    // 循环宽度提示的元数据定义（模块级，所有函数收集到一起，最后统一输出）
    let mut meta_defs: Vec<String> = Vec::new();
    let mut next_meta: u32 = 900000;

    // ---- 调试信息（`-g`）：CU / DIFile / module flags / 每函数 SP+Location ----
    //
    // 编号空间：0..9 给模块级，10 起给每个函数（sp, loc 各一）。
    // 循环提示用的是 900000+，不冲突。`dbg_meta`/`var_next`/类型 id 表已在全局发射前初始化
    // （GL-11e：全局/静态变量 DWARF DIE 与 `@G` 的 `!dbg` 需要）；
    // 全局变量的 DIGlobalVariableExpression id 在 `global_dbg_exprs`。
    // 每个函数存 (DISubprogram id, 入口 DILocation id, 入口行)
    let mut dbg_locs: Vec<Option<(u32, u32, u32)>> = vec![None; mir.fns.len()];
    // 第 162 轮：每个函数的可显示变量 `(MIR 局部下标, DILocalVariable id)`
    let mut fn_vars: Vec<Vec<(u32, u32)>> = vec![Vec::new(); mir.fns.len()];
    if let Some(src) = &debug {
        let (main_filename, main_directory) = src
            .files
            .first()
            .map(|f| (f.filename.as_str(), f.directory.as_str()))
            .unwrap_or(("input.man", "."));
        dbg_meta.push("!llvm.dbg.cu = !{!0}".to_string());
        dbg_meta.push("!llvm.module.flags = !{!2, !3}".to_string());
        // 第 197 轮：`!0`（DICompileUnit）在变量/类型收集完后才发——带载荷枚举的
        // `Enum::Variant` 合成结构体没有被任何 DILocalVariable 直接引用，必须放进
        // retainedTypes，否则 LLVM 会把它们从 DWARF 里丢掉（实测 IR 里有、dwarfdump 没有）。
        // 见变量循环之后的 retainedTypes。
        dbg_meta.push(format!(
            "!1 = !DIFile(filename: \"{}\", directory: \"{}\")",
            escape_meta(main_filename),
            escape_meta(main_directory)
        ));
        // 库文件用 1000+id 的编号空间，不和函数元数据（10 起）冲突。
        for (id, f) in src.files.iter().enumerate().skip(1) {
            dbg_meta.push(format!(
                "!{} = !DIFile(filename: \"{}\", directory: \"{}\")",
                1000 + id,
                escape_meta(&f.filename),
                escape_meta(&f.directory)
            ));
        }
        dbg_meta.push("!2 = !{i32 2, !\"Dwarf Version\", i32 4}".to_string());
        dbg_meta.push("!3 = !{i32 2, !\"Debug Info Version\", i32 3}".to_string());
        // LLVM 要求 **定义的** DISubprogram 必须带 `type:`（!DISubroutineType）。
        // v1 的行表用不到函数签名，所以所有函数共用一个"空参数表"的类型。
        dbg_meta.push("!4 = !DISubroutineType(types: !5)".to_string());
        dbg_meta.push("!5 = !{}".to_string());
        for (i, _f) in mir.fns.iter().enumerate() {
            let line = src.fn_lines.get(i).copied().unwrap_or(0).max(1);
            let file_id = src.fn_files.get(i).copied().unwrap_or(0);
            let file_meta = if file_id == 0 { 1 } else { 1000 + file_id };
            let sp = 10 + (i as u32) * 2;
            let loc = sp + 1;
            dbg_meta.push(format!(
                "!{sp} = distinct !DISubprogram(name: \"{}\", scope: !{file_meta}, file: !{file_meta}, type: !4, \
                 line: {line}, scopeLine: {line}, spFlags: DISPFlagDefinition, unit: !0)",
                escape_meta(&names[i])
            ));
            dbg_meta.push(format!("!{loc} = !DILocation(line: {line}, scope: !{sp})"));
            dbg_locs[i] = Some((sp, loc, line));
        }
        // 第 162 轮（DAP 局部变量/参数）：标量参数 + 用户 `let` 局部变量进 DWARF。
        // MIR 局部名字：参数用源码名；`let` 用源码名；临时量是 `tmp`/`<for>`/`binding`/
        // `cap`/`_ret` 等，全部过滤。变量位置交由 LLVM 生成（-O0 下是 `DW_OP_fbreg`）。
        for (fi, f) in mir.fns.iter().enumerate() {
            if f.is_decl {
                continue;
            }
            let Some((sp, _, entry_line)) = dbg_locs[fi] else {
                continue;
            };
            let fn_file = src.fn_files.get(fi).copied().unwrap_or(0);
            let file_meta = if fn_file == 0 { 1 } else { 1000 + fn_file };
            let stmt_lines = src.stmt_lines.get(fi).map(|v| v.as_slice()).unwrap_or(&[]);
            for (li, local) in f.locals.iter().enumerate() {
                let is_param = li < f.params.len();
                let name = local.name.as_str();
                if name.is_empty()
                    || name.starts_with('_')
                    || name == "tmp"
                    || name == "cap"
                    || name == "binding"
                    || name.contains('<')
                {
                    continue;
                }
                let decl_line = if is_param {
                    entry_line
                } else {
                    match first_assign_line(f, stmt_lines, li as u32) {
                        Some(l) => l,
                        None => continue,
                    }
                };
                // 第 177/178 轮：标量/指针/结构体（递归字段）DWARF 类型。
                let Some(ty_id) = debug_type_id(
                    types,
                    local.ty,
                    &mut dbg_meta,
                    &mut var_next,
                    &mut ty_ids,
                    &mut ptr_ids,
                    &mut struct_ids,
                    0,
                ) else {
                    continue;
                };
                let id = var_next;
                var_next += 1;
                dbg_meta.push(format!(
                    "!{id} = !DILocalVariable(name: \"{}\", scope: !{sp}, file: !{file_meta}, \
                     line: {decl_line}, type: !{ty_id})",
                    escape_meta(name)
                ));
                fn_vars[fi].push((li as u32, id));
            }
        }
        // 第 197 轮：DICompileUnit + retainedTypes；保留带载荷枚举的 `Enum::Variant` 合成结构体。
        // 第 209 轮起保留**所有已收集的合成/结构类型**：嵌套容器的内层合成结构体
        // （`Vec<Vec<i64>>` 内层 `Vec<i64>`）、`Vec<Point>` 的 `Point` 等不被任何 DILocalVariable 直接引用，
        // 不放 retainedTypes 会被 LLVM 从 DWARF 丢掉（实测 `pts` 无 elems）。`debug_type_id` 只为用到的类型建 DIE。
        let mut retained: Vec<u32> = struct_ids.values().copied().collect();
        retained.sort_unstable();
        retained.dedup();
        let retained_field = if retained.is_empty() {
            String::new()
        } else {
            // 用 var_next 作为 retainedTypes 列表编号（不冲突；GL-11e 起后面还要给 globals 列表用，
            // 这里递增一次避免两个列表同 id）。
            let rt_list = var_next;
            var_next += 1;
            let refs = retained
                .iter()
                .map(|id| format!("!{id}"))
                .collect::<Vec<_>>()
                .join(", ");
            dbg_meta.push(format!("!{rt_list} = !{{{refs}}}"));
            format!(", retainedTypes: !{rt_list}")
        };
        // GL-11e（ISS-20270101-06）：DICompileUnit.globals 列出全局/静态变量的 DIGlobalVariableExpression；
        // 与 `@G` 上的 `!dbg` 指向同一 expr id（LLVM 要求两层都可见才在 DWARF 里保留 DW_TAG_variable）。
        let globals_field = if global_dbg_exprs.is_empty() {
            String::new()
        } else {
            let gl_list = var_next;
            let refs = global_dbg_exprs
                .iter()
                .map(|id| format!("!{id}"))
                .collect::<Vec<_>>()
                .join(", ");
            dbg_meta.push(format!("!{gl_list} = !{{{refs}}}"));
            format!(", globals: !{gl_list}")
        };
        dbg_meta.push(format!(
            "!0 = distinct !DICompileUnit(language: DW_LANG_C99, file: !1, \
             producer: \"lanc\", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug{retained_field}{globals_field})"
        ));
    }

    for (fi, f) in mir.fns.iter().enumerate() {
        let dbg = dbg_locs[fi].map(|(sp, entry_loc, entry_line)| DebugFn {
            sp,
            entry_loc,
            entry_line,
            lines: debug
                .as_ref()
                .and_then(|d| d.stmt_lines.get(fi))
                .map(|lines| lines.as_slice())
                .unwrap_or(&[]),
            vars: fn_vars[fi].as_slice(),
        });
        let (text, defs, next) = emit_fn(
            f,
            types,
            &names,
            &mir.strings,
            opts.loop_vec_width,
            opts.loop_vec_width_auto,
            opts.param_attrs,
            triple,
            std_tls_dtor,
            next_meta,
            dbg,
        );
        out.push_str(&text);
        out.push('\n');
        meta_defs.extend(defs);
        next_meta = next;
    }

    // B2-R3：`@__man_string_from` / `@__man_alloc_checked`（晚发 helper）也必须排在所有用户函数之后。
    if !late_helpers.is_empty() {
        out.push('\n');
        out.push_str(&late_helpers);
    }
    // helper 的函数体放在所有用户函数之后（见上面的 `.text` 顺序说明）。
    if !helper_tail.is_empty() {
        out.push('\n');
        out.push_str(&helper_tail);
    }

    if !meta_defs.is_empty() {
        out.push('\n');
        for d in meta_defs {
            out.push_str(&d);
            out.push('\n');
        }
    }

    // B2-R3（GAP-07 第十二刀）：**32 位 `malloc` ABI 对齐**——32 位 C ABI 的 `size_t` 是 i32（riscv32），
    // 而 helper/codegen 用 i64 计算尺寸。64 位不变（`@malloc(i64)`）；32 位：
    //   - `declare ptr @malloc(i64)` → `declare ptr @malloc(i32)`（与 C 原型/内建一致）；
    //   - 所有 `call ptr @malloc(i64 X)` → `call ptr @__man_alloc_bytes(i64 X)`；
    //   - 追加 `@__man_alloc_bytes`：`X > 4GiB-1` → panic（不静默截断），否则 `trunc i64 to i32` 再 `malloc(i32)`。
    // 这样用户可在 freestanding 32 位源码里用 `#[no_mangle] extern "C" fn malloc(n: usize) *mut u8`
    // 提供分配器（签名与 clang 内建 `ptr @malloc(i32)` 一致），String/Vec/HashMap 运行期可在 32 位跑。
    if types.target().pointer_bytes() == 4 {
        out = out.replace("declare ptr @malloc(i64)", "declare ptr @malloc(i32)");
        out = out.replace("call ptr @malloc(i64 ", "call ptr @__man_alloc_bytes(i64 ");
        // 只有真的用到分配（存在 `@__man_alloc_bytes` 调用）才发包装器：否则 freestanding 程序（如纯 Cap/切片/
        // 无堆测试）会因包装器引用 `@malloc` 而链接失败（`undefined symbol: malloc`）。
        if out.contains("call ptr @__man_alloc_bytes(") {
            out.push_str(
                "\ndefine internal ptr @__man_alloc_bytes(i64 %n) {\n\
             entry:\n\
             \x20 %big = icmp ugt i64 %n, 4294967295\n\
             \x20 br i1 %big, label %fail, label %ok\n\
             ok:\n\
             \x20 %n32 = trunc i64 %n to i32\n\
             \x20 %p = call ptr @malloc(i32 %n32)\n\
             \x20 ret ptr %p\n\
             fail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }\n",
            );
        }
    }

    // 调试信息：模块级 CU + module flags + 每个函数的 DISubprogram / DILocation。
    if debug.is_some() {
        for d in dbg_meta {
            out.push_str(&d);
            out.push('\n');
        }
    }

    // GL-08（2027-01-02）：Windows host 的 `std::process::args`（以及别名 `std::env::args`）
    // 走 GetCommandLineW + CommandLineToArgvW（shell32）；只在本模块真用到时把 shell32
    // 写进 IR 的 linker options（等价 `#pragma comment(lib, "shell32.lib")`），其余程序
    // 的链接命令与产物不变。`!llvm.linker.options` 编号取远离调试/循环提示用的号段。
    if std_args && std_win {
        out.push_str(
            "\n!llvm.linker.options = !{!4294967290}\n\
             !4294967290 = !{!\"/DEFAULTLIB:shell32.lib\"}\n",
        );
    }

    out
}

/// 把字节渲染成 LLVM `c"..."` 里的转义形式（非可打印字节用 `\XX`）。\nfn llvm_c_string(s: &str) -> String {\n    let mut out = String::new();\n    for b in s.as_bytes() {\n        match b {\n            b'"' => out.push_str("\\\\22"),\n            b'\\' => out.push_str("\\\\5C"),\n            0x20..=0x7E => out.push(*b as char),\n            other => out.push_str(&format!("\\\\{other:02X}")),\n        }\n    }\n    out\n}\n\n/// 元数据字符串转义：\\ 与 \\\\ 必须转义，否则 IR 解析失败（Windows 路径是重灾区）。
/// 把字节渲染成 LLVM `c"..."` 里的转义形式（非可打印字节用 `\XX`）。
fn llvm_c_string(text: &str) -> String {
    let mut out = String::new();
    for b in text.as_bytes() {
        match b {
            b'"' => out.push_str("\\22"),
            b'\\' => out.push_str("\\5C"),
            0x20..=0x7E => out.push(*b as char),
            other => out.push_str(&format!("\\{other:02X}")),
        }
    }
    out
}
/// 有没有 `alloc(size, align)` 内建调用（决定是否发 `@__man_alloc_checked`）。
fn uses_alloc_builtin(mir: &Mir) -> bool {
    use l_mir::Rvalue;
    fn scan_rv(rv: &Rvalue) -> bool {
        // `Rvalue` 目前只有顶层 `Alloc` 要检查；嵌套结构里不出现在本层。
        matches!(rv, Rvalue::Alloc { .. } | Rvalue::AllocZeroed { .. })
    }
    let unicode_alloc = std_runtime_used(mir, "str.chars")
        || std_runtime_used(mir, "str.char_indices")
        || std_runtime_used(mir, "str.bytes");
    unicode_alloc
        || mir.fns.iter().any(|f| {
            f.blocks.iter().any(|b| {
                b.stmts.iter().any(|st| match st {
                    l_mir::Statement::Assign { value, .. } => scan_rv(value),
                    _ => false,
                })
            })
        })
}

/// 有没有 `alloc_zeroed(size, align)` 内建调用（决定是否发 `@__man_alloc_zeroed_checked`）。
fn uses_alloc_zeroed_builtin(mir: &Mir) -> bool {
    use l_mir::Rvalue;
    mir.fns.iter().any(|f| {
        f.blocks.iter().any(|b| {
            b.stmts.iter().any(|st| match st {
                l_mir::Statement::Assign { value, .. } => {
                    matches!(value, Rvalue::AllocZeroed { .. })
                }
                _ => false,
            })
        })
    })
}

/// 有没有 `&str -> String` 的转换（决定是否发 `@__man_string_from`）。
fn uses_str_to_owned(mir: &Mir) -> bool {
    mir.fns.iter().any(|f| {
        f.blocks.iter().any(|b| {
            b.stmts.iter().any(|st| {
                matches!(
                    st,
                    l_mir::Statement::Assign {
                        value: l_mir::Rvalue::StrToOwned { .. },
                        ..
                    }
                )
            })
        })
    })
}
/// 有没有 `string_try_from`/`String::try_from`（决定是否发 `@__man_string_try_from`）。
fn uses_str_try_to_owned(mir: &Mir) -> bool {
    // GL-08（2027-01-02）：host std 运行时 env::var / fs::read_to_string 也复用 `@__man_string_try_from`。
    let std_str_try = std_runtime_used(mir, "env.var")
        || std_runtime_used(mir, "fs.read_to_string")
        || std_runtime_used(mir, "fs.read_to_string_result")
        || std_runtime_used(mir, "fs.read_dir")
        || std_runtime_used(mir, "fs.read_dir_result")
        || std_runtime_used(mir, "env.current_dir")
        || std_runtime_used(mir, "env.vars")
        || std_runtime_used(mir, "io.error_message")
        || std_runtime_used(mir, "io.read_line")
        || std_runtime_used(mir, "process.args")
        || std_runtime_used(mir, "ffi.cstr_to_string");
    mir.fns.iter().any(|f| {
        f.blocks.iter().any(|b| {
            b.stmts.iter().any(|st| {
                matches!(
                    st,
                    l_mir::Statement::Assign {
                        value: l_mir::Rvalue::StrTryToOwned { .. }
                            | l_mir::Rvalue::StringFromUtf8 { .. },
                        ..
                    }
                )
            })
        })
    }) || std_str_try
}

/// GL-08（2027-01-02）：是否有对 `std::<name>`（host std 运行时）的调用（`Callee::Lib{lib:"std"}`）。
fn std_runtime_used(mir: &Mir, want: &str) -> bool {
    mir.fns.iter().any(|f| {
        f.blocks.iter().any(|b| {
            b.stmts.iter().any(|st| {
                matches!(
                    st,
                    l_mir::Statement::Assign {
                        value: l_mir::Rvalue::Call {
                            callee: l_mir::Callee::Lib { lib, name },
                            ..
                        },
                        ..
                    } if lib == "std" && name == want
                )
            })
        })
    })
}

/// GL-08（2027-01-02）：host std 的 `Result<(), Error>` 返回值——底层 helper 返回 i1，
/// 这里用无分支 `select` 写判别式，并在错误载荷位置写 `io::Error`（Ok 时该载荷不被读取）。
/// 适用于 flush/close/write_all/print/env 设置这类只有成功/失败、没有成功载荷的 Result API。
fn emit_std_unit_result_value(
    ctx: &mut FnCtx<'_>,
    types: &TypeTable,
    ret_ty: TyId,
    ok: &str,
) -> (String, String) {
    let (rpay, rok, rerr) =
        result_unit_error_layout(types).expect("Result<(), std::io::Error> 布局应已登记");
    let llret = llvm_ty(types, ret_ty);
    let arr = ctx.entry_alloca(
        format!("alloca {llret}, align 8"),
        types.layout_of(ret_ty).size,
    );
    let tag = ctx.tmp();
    ctx.out.push_str(&format!(
        "  {tag} = select i1 {ok}, i32 {rok}, i32 {rerr}\n"
    ));
    ctx.out.push_str(&format!("  store i32 {tag}, ptr {arr}\n"));
    let errp = ctx.tmp();
    ctx.out.push_str(&format!(
        "  {errp} = getelementptr i8, ptr {arr}, i64 {rpay}\n"
    ));
    let ec = ctx.tmp();
    ctx.out
        .push_str(&format!("  {ec} = call i64 @__man_std_io_last_error()\n"));
    ctx.out.push_str(&format!(
        "  call void @__man_std_io_error_build(ptr {errp}, i64 {ec})\n"
    ));
    let t = ctx.tmp();
    ctx.out
        .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
    (t, llret)
}

/// GL-08（2027-01-02）：`print` / 宿主 `assert_eq` 会声明 libc `@fwrite`（`need_print`）——
/// std 运行时 `fs.write_string` 需要 `@fwrite` 时先看这里，避免重复 `declare`（llvm-as 拒绝）。
fn mir_declares_fwrite(mir: &Mir, types: &TypeTable) -> bool {
    mir.fns.iter().any(|f| {
        f.blocks.iter().any(|b| {
            b.stmts.iter().any(|st| {
                let l_mir::Statement::Assign { value, .. } = st else {
                    return false;
                };
                match value {
                    l_mir::Rvalue::Print { .. } => true,
                    l_mir::Rvalue::AssertSeq { .. } => !types.target().freestanding,
                    _ => false,
                }
            })
        })
    })
}

/// GL-08（2027-01-02）：类型表里的 `Option<String>` 布局——`(payload_offset, Some tag, None tag)`。
/// codegen 的 std 运行时 helper 直接把 tag 与 String 三元组写到 `%enum.N` 内存（与 MIR 布局同源）。
fn option_string_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let some = def.variants.iter().position(|v| {
            v.name == "Some"
                && v.fields.len() == 1
                && matches!(types.data(v.fields[0]), l_types::TyData::String)
        });
        let none = def
            .variants
            .iter()
            .position(|v| v.name == "None" && v.fields.is_empty());
        if let (Some(s), Some(n)) = (some, none) {
            return Some((def.payload_offset, s as u32, n as u32));
        }
    }
    None
}
/// GL-08（2027-01-02）：`Option<Vec<u8>>` 的布局（`fs::read` 字节 API 写 out 内存用）。
/// 与 `option_string_layout` 同法，但 Some 的载荷是 `Vec<u8>`（`fs.read` 返回的是拥有所有权的
/// 字节数组，`u8` 不可能是非法值，所以不需要 UTF-8 校验）。
fn option_vec_u8_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let some = def.variants.iter().position(|v| {
            v.name == "Some"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Vec(e)
                        if matches!(
                            types.data(*e),
                            l_types::TyData::Int { signed: false, bits: 8 }
                        )
                )
        });
        let none = def
            .variants
            .iter()
            .position(|v| v.name == "None" && v.fields.is_empty());
        if let (Some(s), Some(n)) = (some, none) {
            return Some((def.payload_offset, s as u32, n as u32));
        }
    }
    None
}
/// GL-08（2027-01-02）：`Option<Vec<String>>` 布局（`fs::read_dir` 写 out 内存用）。
/// 与 `option_vec_u8_layout` 同法，但 Some 的载荷是 `Vec<String>`。
fn option_vec_string_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let some = def.variants.iter().position(|v| {
            v.name == "Some"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Vec(e) if matches!(types.data(*e), l_types::TyData::String)
                )
        });
        let none = def
            .variants
            .iter()
            .position(|v| v.name == "None" && v.fields.is_empty());
        if let (Some(s), Some(n)) = (some, none) {
            return Some((def.payload_offset, s as u32, n as u32));
        }
    }
    None
}
/// GL-08（2027-01-02）：`Option<i64>` 的布局（`fs::open/create/read_some/write_some`
/// 写 out 内存用；`File` 是 i64 句柄的 v1 过渡别名，所以 `Option<File>` 同布局）。
fn is_file_struct(types: &TypeTable, ty: TyId) -> bool {
    matches!(
        types.data(ty),
        l_types::TyData::Struct(sid)
            if types
                .struct_def(*sid)
                .map(|d| d.name == "std::fs::File")
                .unwrap_or(false)
    )
}

/// `Option<File>` / `Result<File, Error>` 的载荷布局与 i64 句柄相同（File = { i64 }）。
fn is_i64_or_file_payload(types: &TypeTable, ty: TyId) -> bool {
    is_file_struct(types, ty)
        || matches!(
            types.data(ty),
            l_types::TyData::Int {
                signed: true,
                bits: 64
            }
        )
}

fn option_i64_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let some = def.variants.iter().position(|v| {
            v.name == "Some" && v.fields.len() == 1 && is_i64_or_file_payload(types, v.fields[0])
        });
        let none = def
            .variants
            .iter()
            .position(|v| v.name == "None" && v.fields.is_empty());
        if let (Some(s), Some(n)) = (some, none) {
            return Some((def.payload_offset, s as u32, n as u32));
        }
    }
    None
}

/// GL-11c R8（2027-01-02）：`Option<std::alloc::Pool>` 的布局（pool_new 写 out 用）。
fn option_pool_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let some = def.variants.iter().position(|v| {
            v.name == "Some"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::alloc::Pool")
                            .unwrap_or(false)
                )
        });
        let none = def
            .variants
            .iter()
            .position(|v| v.name == "None" && v.fields.is_empty());
        if let (Some(s), Some(n)) = (some, none) {
            return Some((def.payload_offset, s as u32, n as u32));
        }
    }
    None
}

/// GL-11c R13（2027-01-02）：`Option<MutexGuard>` 布局——`(payload_offset, Some tag, None tag)`。
fn option_mutex_guard_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let some = def.variants.iter().position(|v| {
            v.name == "Some"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::sync::MutexGuard")
                            .unwrap_or(false)
                )
        });
        let none = def
            .variants
            .iter()
            .position(|v| v.name == "None" && v.fields.is_empty());
        if let (Some(s), Some(n)) = (some, none) {
            return Some((def.payload_offset, s as u32, n as u32));
        }
    }
    None
}

/// GL-11c R8（2027-01-02）：`Vec<(usize, char)>` 元素布局 →（stride、usize 偏移、char 偏移）。
/// 32 位目标 usize 是 i32，codegen 时按偏移/位宽写字段；64 位是 i64。
fn vec_tuple_usize_char_layout(types: &TypeTable) -> Option<(u64, u64, u64)> {
    let ptr_bits = types.target().pointer_bits;
    for i in 0..types.len() {
        let ty = TyId(i as u32);
        let l_types::TyData::Vec(elem) = types.data(ty) else {
            continue;
        };
        let l_types::TyData::Tuple(fields) = types.data(*elem) else {
            continue;
        };
        if fields.len() != 2 {
            continue;
        }
        let usize_field = matches!(
            types.data(fields[0]),
            l_types::TyData::Int { signed: false, bits } if *bits == ptr_bits
        );
        let char_field = matches!(types.data(fields[1]), l_types::TyData::Char);
        if usize_field && char_field {
            let stride = types.layout_of(*elem).size;
            let uoff = types.field_offset(*elem, 0).unwrap_or(0);
            let coff = types.field_offset(*elem, 1).unwrap_or(0);
            return Some((stride, uoff, coff));
        }
    }
    None
}

/// 2027-01-02 GL-08：`Option<std::fs::Metadata>` 布局 →（Option 类型、payload 偏移、
/// Some/None tag、Metadata 类型）。
fn option_metadata_layout(types: &TypeTable) -> Option<(TyId, u64, u32, u32, TyId)> {
    for i in 0..types.len() {
        let ty = TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let Some(some) = def
            .variants
            .iter()
            .position(|v| v.name == "Some" && v.fields.len() == 1)
        else {
            continue;
        };
        let Some(none) = def
            .variants
            .iter()
            .position(|v| v.name == "None" && v.fields.is_empty())
        else {
            continue;
        };
        let inner = def.variants[some].fields[0];
        let l_types::TyData::Struct(sid) = types.data(inner) else {
            continue;
        };
        let Some(sd) = types.struct_def(*sid) else {
            continue;
        };
        if sd.name == "std::fs::Metadata" {
            return Some((ty, def.payload_offset, some as u32, none as u32, inner));
        }
    }
    None
}
/// GL-11c（2027-01-02）：`Option<*mut u8>` 的布局（`std::alloc::try_alloc*` 写 out 用）。
fn option_ptr_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let some = def.variants.iter().position(|v| {
            v.name == "Some"
                && v.fields.len() == 1
                && matches!(types.data(v.fields[0]), l_types::TyData::Ptr { .. })
        });
        let none = def
            .variants
            .iter()
            .position(|v| v.name == "None" && v.fields.is_empty());
        if let (Some(s), Some(n)) = (some, none) {
            return Some((def.payload_offset, s as u32, n as u32));
        }
    }
    None
}

/// GL-08（2027-01-02）：`Result<File, Error>` 的布局（`open_result` 写 out 用）。
/// Ok 载荷为 i64（File 句柄），Err 载荷为 `std::io::Error`。
fn result_file_error_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok = def.variants.iter().position(|v| {
            v.name == "Ok" && v.fields.len() == 1 && is_i64_or_file_payload(types, v.fields[0])
        });
        let err = def.variants.iter().position(|v| {
            v.name == "Err"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::io::Error")
                            .unwrap_or(false)
                )
        });
        if let (Some(o), Some(e)) = (ok, err) {
            return Some((def.payload_offset, o as u32, e as u32));
        }
    }
    None
}

/// GL-11c R8/R12（2027-01-02）：`Result<*mut u8, AllocError>` 布局。
/// 返回 `(Result payload_offset, Ok tag, Err tag, AllocError tag_offset, OutOfMemory 下标, InvalidLayout 下标)`。
fn result_ptr_alloc_error_layout(types: &TypeTable) -> Option<(u64, u32, u32, u64, u32, u32)> {
    let alloc_err_ty = (0..types.len())
        .map(|i| l_types::TyId(i as u32))
        .find(|ty| {
            matches!(
                types.data(*ty),
                l_types::TyData::Enum(eid)
                    if types
                        .enum_def(*eid)
                        .map(|d| d.name == "std::alloc::AllocError")
                        .unwrap_or(false)
            )
        })?;
    let l_types::TyData::Enum(alloc_eid) = types.data(alloc_err_ty) else {
        return None;
    };
    let alloc_def = types.enum_def(*alloc_eid)?;
    let out_of_memory = alloc_def
        .variants
        .iter()
        .position(|v| v.name == "OutOfMemory" && v.fields.is_empty())?;
    let invalid_layout = alloc_def
        .variants
        .iter()
        .position(|v| v.name == "InvalidLayout" && v.fields.is_empty())?;
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok = def.variants.iter().position(|v| {
            v.name == "Ok"
                && v.fields.len() == 1
                && matches!(types.data(v.fields[0]), l_types::TyData::Ptr { .. })
        });
        let err = def
            .variants
            .iter()
            .position(|v| v.name == "Err" && v.fields.len() == 1 && v.fields[0] == alloc_err_ty);
        if let (Some(o), Some(e)) = (ok, err) {
            return Some((
                def.payload_offset,
                o as u32,
                e as u32,
                alloc_def.tag_offset,
                out_of_memory as u32,
                invalid_layout as u32,
            ));
        }
    }
    None
}

/// 2027-01-02 GL-11c R12：`Result<Layout, std::alloc::AllocError>` 布局（`layout_try_new` helper 用）。
/// 返回 `(Result payload_offset, Ok tag, Err tag, Result tag_offset, AllocError tag 绝对偏移,
/// InvalidLayout 变体下标, size 绝对偏移, align 绝对偏移)`。
fn result_layout_alloc_error_layout(
    types: &TypeTable,
) -> Option<(u64, u32, u32, u64, u64, u32, u64, u64)> {
    let layout_ty = (0..types.len())
        .map(|i| l_types::TyId(i as u32))
        .find(|ty| {
            matches!(
                types.data(*ty),
                l_types::TyData::Struct(sid)
                    if types
                        .struct_def(*sid)
                        .map(|d| d.name == "std::alloc::Layout")
                        .unwrap_or(false)
            )
        })?;
    let size_off = types.field_offset(layout_ty, 0)?;
    let align_off = types.field_offset(layout_ty, 1)?;
    let alloc_err_ty = (0..types.len())
        .map(|i| l_types::TyId(i as u32))
        .find(|ty| {
            matches!(
                types.data(*ty),
                l_types::TyData::Enum(eid)
                    if types
                        .enum_def(*eid)
                        .map(|d| d.name == "std::alloc::AllocError")
                        .unwrap_or(false)
            )
        })?;
    let l_types::TyData::Enum(alloc_eid) = types.data(alloc_err_ty) else {
        return None;
    };
    let alloc_def = types.enum_def(*alloc_eid)?;
    let invalid_layout = alloc_def
        .variants
        .iter()
        .position(|v| v.name == "InvalidLayout" && v.fields.is_empty())?;
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok = def
            .variants
            .iter()
            .position(|v| v.name == "Ok" && v.fields.len() == 1 && v.fields[0] == layout_ty);
        let err = def
            .variants
            .iter()
            .position(|v| v.name == "Err" && v.fields.len() == 1 && v.fields[0] == alloc_err_ty);
        if let (Some(o), Some(e)) = (ok, err) {
            return Some((
                def.payload_offset,
                o as u32,
                e as u32,
                def.tag_offset,
                def.payload_offset + alloc_def.tag_offset,
                invalid_layout as u32,
                def.payload_offset + size_off,
                def.payload_offset + align_off,
            ));
        }
    }
    None
}

/// GL-08（2027-01-02）：`Result<Vec<u8>, Error>` 的布局（`read_result` 写 out 用）。
/// 返回 `(payload_offset, Ok tag, Err tag, Vec<u8> 载荷大小)`。
fn result_vec_u8_error_layout(types: &TypeTable) -> Option<(u64, u32, u32, u64)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok_ty = def.variants.iter().find_map(|v| {
            if v.name == "Ok" && v.fields.len() == 1 {
                match types.data(v.fields[0]) {
                    l_types::TyData::Vec(elem)
                        if matches!(
                            types.data(*elem),
                            l_types::TyData::Int {
                                signed: false,
                                bits: 8
                            }
                        ) =>
                    {
                        Some(v.fields[0])
                    }
                    _ => None,
                }
            } else {
                None
            }
        });
        let err = def.variants.iter().position(|v| {
            v.name == "Err"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::io::Error")
                            .unwrap_or(false)
                )
        });
        if let (Some(ok_ty), Some(e)) = (ok_ty, err) {
            let ok = def
                .variants
                .iter()
                .position(|v| v.name == "Ok" && v.fields.len() == 1)?;
            return Some((
                def.payload_offset,
                ok as u32,
                e as u32,
                types.layout_of(ok_ty).size,
            ));
        }
    }
    None
}

/// GL-08（2027-01-02）：`Result<Vec<String>, Error>` 的布局（`read_dir_result` 写 out 用）。
fn result_vec_string_error_layout(types: &TypeTable) -> Option<(u64, u32, u32, u64)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok_ty = def.variants.iter().find_map(|v| {
            if v.name == "Ok" && v.fields.len() == 1 {
                match types.data(v.fields[0]) {
                    l_types::TyData::Vec(elem)
                        if matches!(types.data(*elem), l_types::TyData::String) =>
                    {
                        Some(v.fields[0])
                    }
                    _ => None,
                }
            } else {
                None
            }
        });
        let err = def.variants.iter().position(|v| {
            v.name == "Err"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::io::Error")
                            .unwrap_or(false)
                )
        });
        if let (Some(ok_ty), Some(e)) = (ok_ty, err) {
            let ok = def
                .variants
                .iter()
                .position(|v| v.name == "Ok" && v.fields.len() == 1)?;
            return Some((
                def.payload_offset,
                ok as u32,
                e as u32,
                types.layout_of(ok_ty).size,
            ));
        }
    }
    None
}

/// GL-08（2027-01-02）：`Result<String, Error>` 的布局（`read_to_string_result` 写 out 用）。
fn result_string_error_layout(types: &TypeTable) -> Option<(u64, u32, u32, u64)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok_ty = def.variants.iter().find_map(|v| {
            if v.name == "Ok"
                && v.fields.len() == 1
                && matches!(types.data(v.fields[0]), l_types::TyData::String)
            {
                Some(v.fields[0])
            } else {
                None
            }
        });
        let err = def.variants.iter().position(|v| {
            v.name == "Err"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::io::Error")
                            .unwrap_or(false)
                )
        });
        if let (Some(ok_ty), Some(e)) = (ok_ty, err) {
            let ok = def
                .variants
                .iter()
                .position(|v| v.name == "Ok" && v.fields.len() == 1)?;
            return Some((
                def.payload_offset,
                ok as u32,
                e as u32,
                types.layout_of(ok_ty).size,
            ));
        }
    }
    None
}

/// GL-08（2027-01-02）：`Result<(), Error>` 的布局（`write_result` 写 out 用）。
fn result_unit_error_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok = def.variants.iter().position(|v| {
            v.name == "Ok"
                && v.fields.len() == 1
                && matches!(types.data(v.fields[0]), l_types::TyData::Unit)
        });
        let err = def.variants.iter().position(|v| {
            v.name == "Err"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::io::Error")
                            .unwrap_or(false)
                )
        });
        if let (Some(o), Some(e)) = (ok, err) {
            return Some((def.payload_offset, o as u32, e as u32));
        }
    }
    None
}

/// GL-11h R11（2027-01-02）：`Result<(), std::ffi::AbiError>` 布局。
/// 返回 `(Result payload_offset, Ok tag, Err tag, AbiError tag_offset, UnsupportedVersion 下标)`。
fn result_unit_abi_error_layout(types: &TypeTable) -> Option<(u64, u32, u32, u64, u32)> {
    let abi_err_ty = (0..types.len())
        .map(|i| l_types::TyId(i as u32))
        .find(|ty| {
            matches!(
                types.data(*ty),
                l_types::TyData::Enum(eid)
                    if types
                        .enum_def(*eid)
                        .map(|d| d.name == "std::ffi::AbiError")
                        .unwrap_or(false)
            )
        })?;
    let l_types::TyData::Enum(abi_eid) = types.data(abi_err_ty) else {
        return None;
    };
    let abi_def = types.enum_def(*abi_eid)?;
    let unsupported = abi_def
        .variants
        .iter()
        .position(|v| v.name == "UnsupportedVersion" && v.fields.is_empty())?;
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok = def.variants.iter().position(|v| {
            v.name == "Ok"
                && v.fields.len() == 1
                && matches!(types.data(v.fields[0]), l_types::TyData::Unit)
        });
        let err = def
            .variants
            .iter()
            .position(|v| v.name == "Err" && v.fields.len() == 1 && v.fields[0] == abi_err_ty);
        if let (Some(o), Some(e)) = (ok, err) {
            return Some((
                def.payload_offset,
                o as u32,
                e as u32,
                abi_def.tag_offset,
                unsupported as u32,
            ));
        }
    }
    None
}

/// GL-08（2027-01-02）：`Result<Metadata, Error>` 的布局（`metadata_result` 写 out 用）。
fn result_metadata_error_layout(types: &TypeTable) -> Option<(u64, u32, u32)> {
    for i in 0..types.len() {
        let ty = l_types::TyId(i as u32);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let ok = def.variants.iter().position(|v| {
            v.name == "Ok"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::fs::Metadata")
                            .unwrap_or(false)
                )
        });
        let err = def.variants.iter().position(|v| {
            v.name == "Err"
                && v.fields.len() == 1
                && matches!(
                    types.data(v.fields[0]),
                    l_types::TyData::Struct(sid)
                        if types
                            .struct_def(*sid)
                            .map(|d| d.name == "std::io::Error")
                            .unwrap_or(false)
                )
        });
        if let (Some(o), Some(e)) = (ok, err) {
            return Some((def.payload_offset, o as u32, e as u32));
        }
    }
    None
}
/// GAP-07 R28：有没有 `user_copy_in`/`user_copy_out`（决定是否发 `@__man_user_copy` helper）。
fn uses_user_copy(mir: &Mir) -> bool {
    mir.fns.iter().any(|f| {
        f.blocks.iter().any(|b| {
            b.stmts.iter().any(|st| {
                matches!(
                    st,
                    l_mir::Statement::Assign {
                        value: l_mir::Rvalue::UserCopyIn { .. } | l_mir::Rvalue::UserCopyOut { .. },
                        ..
                    }
                )
            })
        })
    })
}

/// OQ-U-10（R34）辅助：类型里是否含 `Cap<Mmio<T>>`（含结构体字段/数组/元组/Box/Vec 递归）。
fn ty_has_cap(types: &TypeTable, ty: TyId) -> bool {
    match types.data(ty) {
        TyData::Cap(_) => true,
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|d| d.fields.iter().any(|f| ty_has_cap(types, f.ty)))
            .unwrap_or(false),
        TyData::Array { elem, .. } | TyData::Box(elem) | TyData::Vec(elem) => {
            ty_has_cap(types, *elem)
        }
        TyData::Tuple(items) => items.iter().any(|t| ty_has_cap(types, *t)),
        _ => false,
    }
}

/// OQ-U-10（R34）：本模块是否用到 `Cap`（Cap 生命周期/访问 rvalue，或局部/全局类型含 Cap——
/// 后者决定 Drop glue 是否要引用 `@__man_cap_revoke`）。
fn uses_cap(mir: &Mir, types: &TypeTable) -> bool {
    if mir
        .fns
        .iter()
        .any(|f| f.locals.iter().any(|l| ty_has_cap(types, l.ty)))
    {
        return true;
    }
    if mir.globals.iter().any(|g| ty_has_cap(types, g.ty)) {
        return true;
    }
    mir.fns.iter().any(|f| {
        f.blocks.iter().any(|b| {
            b.stmts.iter().any(|st| {
                matches!(
                    st,
                    l_mir::Statement::Assign {
                        value: l_mir::Rvalue::CapFromRaw { .. }
                            | l_mir::Rvalue::CapMmioRead { .. }
                            | l_mir::Rvalue::CapMmioWrite { .. }
                            | l_mir::Rvalue::CapDerive { .. }
                            | l_mir::Rvalue::CapRevoke { .. }
                            | l_mir::Rvalue::CapValid { .. },
                        ..
                    }
                )
            })
        })
    })
}

/// OQ-U-10（R34）：Cap 生命周期运行时（"最小但完整"协议）：
/// - 句柄 `i64` = `(epoch << 16) | slot`；slot ∈ [0, 256)，全局单调次序号；
/// - 状态表（internal `.bss` 零初始化）：base/lo/hi/flags/parent/epoch；
/// - `cap_from_mmio` = 根能力（read+write、范围 `[addr, USER_ADDR_LIMIT]`、parent=-1）；
/// - `cap_derive(&parent, read, write, off, len)`：父必须有效（epoch 匹配）；子权限 ⊆ 父权限；
///   子窗口 `[parent.base+off, parent.base+off+len)` 必须 ⊆ 父 `[lo, hi]`；新槽 + 新 epoch；
/// - `cap_revoke(cap)`：自身+全部派生子树 `epoch = 0`（已失效/未知句柄 → no-op，支持 Drop 幂等）；
/// - `cap_mmio_read/write` 访问前：有效 + epoch + 读/写位 + 范围（无溢出/不回绕/≤hi）→ 才给出地址；
///   任一失败 → `@__man_cap_panic()`（`call void @l.panic()`，有定义失败 = 运行期 `E-CAP-REVOKED`）；
/// - `cap_valid(&cap)`：安全查询（同有效性判断）→ i8 0/1；
/// - **仍不做**：页表/映射权限校验、`validate`/EFAULT、在途 DMA/IOMMU、MMIO 解映射/任务重启；
///   这些属 GAP-07/GL-04d 其余 Gate-L P0 项。
fn emit_cap_helpers(out: &mut String, limit: u64) {
    let body = r#"
; ---- OQ-U-10（R34）：Cap 生命周期状态表（256 槽）与 helper ----
@__man_cap_base = internal global [256 x i64] zeroinitializer
@__man_cap_lo = internal global [256 x i64] zeroinitializer
@__man_cap_hi = internal global [256 x i64] zeroinitializer
@__man_cap_flags = internal global [256 x i64] zeroinitializer
@__man_cap_parent = internal global [256 x i64] zeroinitializer
@__man_cap_epoch = internal global [256 x i64] zeroinitializer
@__man_cap_next = internal global i64 0
@__man_cap_gen = internal global i64 0

define internal void @__man_cap_panic() {
entry:
  call void @l.panic() noreturn
  unreachable
}

; cap_from_mmio(addr) -> 根句柄：slot=next++、epoch=++gen；read+write；范围 [addr, LIMIT]
define internal i64 @__man_cap_new(i64 %addr) {
entry:
  %next = load i64, ptr @__man_cap_next
  %full = icmp sge i64 %next, 256
  br i1 %full, label %fail, label %ok
ok:
  %gen = load i64, ptr @__man_cap_gen
  %gen2 = add i64 %gen, 1
  store i64 %gen2, ptr @__man_cap_gen
  %next2 = add i64 %next, 1
  store i64 %next2, ptr @__man_cap_next
  %pb = getelementptr i64, ptr @__man_cap_base, i64 %next
  store i64 %addr, ptr %pb
  %pl = getelementptr i64, ptr @__man_cap_lo, i64 %next
  store i64 %addr, ptr %pl
  %ph = getelementptr i64, ptr @__man_cap_hi, i64 %next
  store i64 140737488351232, ptr %ph
  %pf = getelementptr i64, ptr @__man_cap_flags, i64 %next
  store i64 3, ptr %pf
  %pp = getelementptr i64, ptr @__man_cap_parent, i64 %next
  store i64 -1, ptr %pp
  %pe = getelementptr i64, ptr @__man_cap_epoch, i64 %next
  store i64 %gen2, ptr %pe
  %sh = shl i64 %gen2, 16
  %h = or i64 %sh, %next
  ret i64 %h
fail:
  call void @__man_cap_panic()
  unreachable
}

; cap_valid(&cap) -> i8 0/1（安全查询：不改状态、不 panic）
define internal i8 @__man_cap_valid(i64 %h) {
entry:
  %slot = and i64 %h, 65535
  %epoch = lshr i64 %h, 16
  %in = icmp ult i64 %slot, 256
  %nz = icmp ne i64 %epoch, 0
  %w = and i1 %in, %nz
  br i1 %w, label %chk, label %no
chk:
  %pe = getelementptr i64, ptr @__man_cap_epoch, i64 %slot
  %cur = load i64, ptr %pe
  %eq = icmp eq i64 %cur, %epoch
  %r = zext i1 %eq to i8
  ret i8 %r
no:
  ret i8 0
}

; cap_revoke(cap)：自身+派生子树 epoch=0（已失效/未知 → no-op；Drop glue 幂等）
define internal void @__man_cap_revoke(i64 %h) {
entry:
  %slot = and i64 %h, 65535
  %epoch = lshr i64 %h, 16
  %in = icmp ult i64 %slot, 256
  %nz = icmp ne i64 %epoch, 0
  %w = and i1 %in, %nz
  br i1 %w, label %chk, label %done
chk:
  %pe = getelementptr i64, ptr @__man_cap_epoch, i64 %slot
  %cur = load i64, ptr %pe
  %eq = icmp eq i64 %cur, %epoch
  br i1 %eq, label %kill, label %done
kill:
  ; 记为一次撤销世代（OQ-U-10：每次派生/撤销记录世代）
  %g = load i64, ptr @__man_cap_gen
  %g2 = add i64 %g, 1
  store i64 %g2, ptr @__man_cap_gen
  %n = load i64, ptr @__man_cap_next
  br label %iloop
iloop:
  %i = phi i64 [ 0, %kill ], [ %i2, %inext ]
  %ic = icmp slt i64 %i, %n
  br i1 %ic, label %ibody, label %done
ibody:
  br label %wloop
wloop:
  %curi = phi i64 [ %i, %ibody ], [ %par, %wnext ]
  %ist = icmp eq i64 %curi, %slot
  br i1 %ist, label %ikill, label %wnext
wnext:
  %ppar = getelementptr i64, ptr @__man_cap_parent, i64 %curi
  %par = load i64, ptr %ppar
  %neg = icmp slt i64 %par, 0
  br i1 %neg, label %inext, label %wloop
ikill:
  %pik = getelementptr i64, ptr @__man_cap_epoch, i64 %i
  store i64 0, ptr %pik
  br label %inext
inext:
  %i2 = add i64 %i, 1
  br label %iloop
done:
  ret void
}

; 访问前校验：句柄/epoch/读写位/范围（含不溢出/不回绕）→ 返回访问地址；失败 → cap panic
define internal ptr @__man_cap_access(i64 %h, i64 %index, i64 %stride, i64 %size, i64 %need, i64 %maxi) {
entry:
  %slot = and i64 %h, 65535
  %epoch = lshr i64 %h, 16
  %in = icmp ult i64 %slot, 256
  %nz = icmp ne i64 %epoch, 0
  %w = and i1 %in, %nz
  br i1 %w, label %chk, label %fail
chk:
  %pe = getelementptr i64, ptr @__man_cap_epoch, i64 %slot
  %cur = load i64, ptr %pe
  %eq = icmp eq i64 %cur, %epoch
  br i1 %eq, label %rights, label %fail
rights:
  %isw = icmp ne i64 %need, 0
  %bitw = select i1 %isw, i64 2, i64 1
  %pfl = getelementptr i64, ptr @__man_cap_flags, i64 %slot
  %fl = load i64, ptr %pfl
  %has = and i64 %fl, %bitw
  %okr = icmp ne i64 %has, 0
  br i1 %okr, label %range, label %fail
range:
  %s0 = icmp eq i64 %stride, 0
  %st = select i1 %s0, i64 1, i64 %stride
  ; GAP-07 新一批 R15：`maxi = LIMIT/stride` 由调用方在编译期算好传入（`user_addr_limit(types)/stride`）——
  ; 旧实现 `udiv i64 LIMIT, %st` 是运行期 64 位除法，32 位目标（riscv32）需要 libgcc `__udivdi3` → freestanding 链接失败。
  %iok = icmp ule i64 %index, %maxi
  br i1 %iok, label %calc, label %fail
calc:
  %off = mul i64 %index, %st
  %pb = getelementptr i64, ptr @__man_cap_base, i64 %slot
  %base = load i64, ptr %pb
  %addr = add i64 %base, %off
  %ovf = icmp ult i64 %addr, %base
  br i1 %ovf, label %fail, label %rng
rng:
  %plo = getelementptr i64, ptr @__man_cap_lo, i64 %slot
  %lo = load i64, ptr %plo
  %phi = getelementptr i64, ptr @__man_cap_hi, i64 %slot
  %hi = load i64, ptr %phi
  %ge = icmp uge i64 %addr, %lo
  %end = add i64 %addr, %size
  %eovf = icmp ult i64 %end, %addr
  %nof = xor i1 %eovf, true
  %le = icmp ule i64 %end, %hi
  %ok1 = and i1 %ge, %nof
  %ok2 = and i1 %ok1, %le
  br i1 %ok2, label %retaddr, label %fail
retaddr:
  %p = inttoptr i64 %addr to ptr
  ret ptr %p
fail:
  call void @__man_cap_panic()
  unreachable
}

; cap_derive(&parent, read, write, off, len) -> 子句柄：
; 父有效；子权限 ⊆ 父；子窗口 ⊆ 父范围；新槽 + 新 epoch；parent 链记录
define internal i64 @__man_cap_derive(i64 %h, i64 %r, i64 %w, i64 %off, i64 %len) {
entry:
  %slot = and i64 %h, 65535
  %epoch = lshr i64 %h, 16
  %in = icmp ult i64 %slot, 256
  %nz = icmp ne i64 %epoch, 0
  %v = and i1 %in, %nz
  br i1 %v, label %chk, label %fail
chk:
  %pe = getelementptr i64, ptr @__man_cap_epoch, i64 %slot
  %cur = load i64, ptr %pe
  %eq = icmp eq i64 %cur, %epoch
  br i1 %eq, label %rights, label %fail
rights:
  %pfl = getelementptr i64, ptr @__man_cap_flags, i64 %slot
  %pflags = load i64, ptr %pfl
  %rneed = and i64 %r, 1
  %pbits = and i64 %pflags, %rneed
  %rok = icmp eq i64 %pbits, %rneed
  %wneed = and i64 %w, 1
  %wshift = shl i64 %wneed, 1
  %pbitsw = and i64 %pflags, %wshift
  %wok = icmp eq i64 %pbitsw, %wshift
  %okrw = and i1 %rok, %wok
  br i1 %okrw, label %rng, label %fail
rng:
  %pb = getelementptr i64, ptr @__man_cap_base, i64 %slot
  %pbase = load i64, ptr %pb
  %plo = getelementptr i64, ptr @__man_cap_lo, i64 %slot
  %plo_v = load i64, ptr %plo
  %phi = getelementptr i64, ptr @__man_cap_hi, i64 %slot
  %p_hi = load i64, ptr %phi
  %cbase = add i64 %pbase, %off
  %o1 = icmp ult i64 %cbase, %pbase
  br i1 %o1, label %fail, label %rng2
rng2:
  %cend = add i64 %cbase, %len
  %o2 = icmp ult i64 %cend, %cbase
  br i1 %o2, label %fail, label %rng3
rng3:
  %ge = icmp uge i64 %cbase, %plo_v
  %le = icmp ule i64 %cend, %p_hi
  %ok = and i1 %ge, %le
  br i1 %ok, label %alloc, label %fail
alloc:
  %next = load i64, ptr @__man_cap_next
  %full = icmp sge i64 %next, 256
  br i1 %full, label %fail, label %alloc2
alloc2:
  %gen = load i64, ptr @__man_cap_gen
  %gen2 = add i64 %gen, 1
  store i64 %gen2, ptr @__man_cap_gen
  %next2 = add i64 %next, 1
  store i64 %next2, ptr @__man_cap_next
  %pb2 = getelementptr i64, ptr @__man_cap_base, i64 %next
  store i64 %cbase, ptr %pb2
  %pl2 = getelementptr i64, ptr @__man_cap_lo, i64 %next
  store i64 %cbase, ptr %pl2
  %ph2 = getelementptr i64, ptr @__man_cap_hi, i64 %next
  store i64 %cend, ptr %ph2
  %r1 = and i64 %r, 1
  %w1 = and i64 %w, 1
  %w2 = shl i64 %w1, 1
  %fl = or i64 %r1, %w2
  %pf2 = getelementptr i64, ptr @__man_cap_flags, i64 %next
  store i64 %fl, ptr %pf2
  %pa2 = getelementptr i64, ptr @__man_cap_parent, i64 %next
  store i64 %slot, ptr %pa2
  %pe2 = getelementptr i64, ptr @__man_cap_epoch, i64 %next
  store i64 %gen2, ptr %pe2
  %sh = shl i64 %gen2, 16
  %h2 = or i64 %sh, %next
  ret i64 %h2
fail:
  call void @__man_cap_panic()
  unreachable
}
"#;
    out.push_str(&body.replace("140737488351232", &limit.to_string()));
}

/// GAP-07 R29：用户半区上限（x86_64 4K 页用户空间最高页基址；`end ≤ LIMIT`；非当前/其他架构后续轮）。
/// `0x0000_7FFF_FFFF_F000` = 140737488351232。
pub const USER_ADDR_LIMIT: u64 = 0x0000_7FFF_FFFF_F000;

/// GAP-07 新一批 R13：**目标位宽感知**的用户地址上限——64 位 = `0x7FFF_FFFF_F000`（2^47 用户半区）；
/// 32 位（`pointer_bytes == 4`）= `0x8000_0000`（2^31 用户半区）。所有用户范围/拷贝/读写的算术校验、
/// 以及 `cap_from_mmio` 默认范围上界都用它（旧代码在 32 位目标上仍用 2^47 上限 → 32 位用户地址判定失真）。
pub fn user_addr_limit(types: &TypeTable) -> u64 {
    if types.target().pointer_bytes() <= 4 {
        0x8000_0000
    } else {
        USER_ADDR_LIMIT
    }
}

/// GAP-07 R28/R29/R37：显式用户内存拷贝 helper：
/// `@__man_user_copy(dst, src, ulen, klen, esz, user_dst) -> 元素数 | -1`。
/// 拷 `min(ulen, klen) * esz` 字节（逐字节，任意对齐/纯数据 padding 安全）；
/// 成功返回 `min(ulen, klen)`（`0` = 空拷贝成功）；**R37 起算术非法返回 `-1`（EFAULT 语义）**。
/// **R29 起范围算术校验（fail-closed）**：拷贝前检查用户指针（`user_dst ? dst : src`）非空、
/// `n*esz` 不溢出、`addr+bytes` 不回绕、`end ≤ USER_ADDR_LIMIT`；任一不满足 → 返回 `-1` 且**不触碰内存**。
/// `user_copy_in/out`（R28）在 codegen 侧把 `-1` 映射回 `0`（保持 fail-closed 0 契约）；
/// `user_copy_in_checked/out_checked`（R37）直接返回 `-1`，与空拷贝 `0` 可区分。
/// **仍无页表/故障/映射校验**：范围内的坏地址仍 UB（由 `unsafe` 调用方/后续 `validate` 负责）。
fn emit_user_copy_helper(out: &mut String, limit: u64) {
    let body = r#"define i64 @__man_user_copy(ptr %dst, ptr %src, i64 %ulen, i64 %klen, i64 %esz, i1 %user_dst) {
entry:
  %lt = icmp ult i64 %ulen, %klen
  %n = select i1 %lt, i64 %ulen, i64 %klen
  %nzero = icmp eq i64 %n, 0
  %ezero = icmp eq i64 %esz, 0
  %empty = or i1 %nzero, %ezero
  br i1 %empty, label %finish, label %check
check:
  %maxn = udiv i64 -1, %esz
  %mulovf = icmp ugt i64 %n, %maxn
  %usrc = select i1 %user_dst, ptr %dst, ptr %src
  %ui = ptrtoint ptr %usrc to i64
  %nz = icmp ne i64 %ui, 0
  %bytes = mul i64 %n, %esz
  %end = add i64 %ui, %bytes
  %nowrap = icmp ugt i64 %end, %ui
  %le = icmp ule i64 %end, 140737488351232
  %notovf = xor i1 %mulovf, true
  %ok1 = and i1 %nz, %nowrap
  %ok2 = and i1 %ok1, %le
  %ok = and i1 %ok2, %notovf
  ; R13 重叠检测：dst/src 区域 [d, d+bytes) 与 [s, s+bytes) 相交 → -1（不触碰内存）
  %di = ptrtoint ptr %dst to i64
  %si = ptrtoint ptr %src to i64
  %dend = add i64 %di, %bytes
  %send = add i64 %si, %bytes
  %ov1 = icmp ult i64 %di, %send
  %ov2 = icmp ult i64 %si, %dend
  %ovl = and i1 %ov1, %ov2
  %nover = xor i1 %ovl, true
  %ok3 = and i1 %ok, %nover
  br i1 %ok3, label %loop, label %invalid
loop:
  %i = phi i64 [ 0, %check ], [ %i.next, %body ]
  %done = icmp uge i64 %i, %bytes
  br i1 %done, label %finish, label %body
body:
  %sp = getelementptr i8, ptr %src, i64 %i
  %dp = getelementptr i8, ptr %dst, i64 %i
  %b = load i8, ptr %sp, align 1
  store i8 %b, ptr %dp, align 1
  %i.next = add i64 %i, 1
  br label %loop
invalid:
  ret i64 -1
finish:
  ret i64 %n
}

"#;
    out.push_str(&body.replace("140737488351232", &limit.to_string()));
}

/// GAP-07 新一批 R2：checked 单元素用户内存读/写 helper（按元素类型各一份；用到时发）。
/// 读：`@__man_user_read_chk_<id>(base, ulen, idx, out) -> i64`（0=成功并把元素写入 `*out`、-1=非法）；
/// 写：`@__man_user_write_chk_<id>(base, ulen, idx, val) -> i64`（0=成功并写入用户内存、-1=非法）。
/// 校验（全部在读写前；失败不触碰内存）：非空；`idx < ulen`；`idx <= USER_ADDR_LIMIT/esz`（乘不溢出）；
/// `base <= USER_ADDR_LIMIT`；`base+idx*esz` 不回绕；`end=addr+esz` 不回绕且 `end <= USER_ADDR_LIMIT`。
/// 用户内存 load/store 用 `align 1`（未对齐安全；与 `@__man_user_copy` 逐字节一致）；`*out` 用自然对齐。
/// **仍无页表/映射/硬件故障校验**：算术合法范围内的坏地址仍 UB（由 `unsafe` 调用方/后续 validate 负责）。
fn emit_user_rw_helpers(mir: &Mir, types: &TypeTable, out: &mut String) {
    use std::collections::BTreeSet;
    let limit = user_addr_limit(types);
    let mut reads: BTreeSet<u32> = BTreeSet::new();
    let mut writes: BTreeSet<u32> = BTreeSet::new();
    for f in &mir.fns {
        for b in &f.blocks {
            for st in &b.stmts {
                if let l_mir::Statement::Assign { value, .. } = st {
                    match value {
                        l_mir::Rvalue::UserReadChecked { elem, .. } => {
                            reads.insert(elem.0);
                        }
                        l_mir::Rvalue::UserWriteChecked { elem, .. } => {
                            writes.insert(elem.0);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    for id in reads {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let layout = types.layout_of(elem);
        let esz = layout.size.max(1);
        let align = layout.align.max(1);
        let maxoff = limit / esz;
        out.push_str(&format!(
            "define i64 @__man_user_read_chk_{id}(ptr %base, i64 %ulen, i64 %idx, ptr %out) {{\n\
entry:\n\
  %null = icmp eq ptr %base, null\n\
  %ge = icmp uge i64 %idx, %ulen\n\
  %bad0 = or i1 %null, %ge\n\
  br i1 %bad0, label %fail, label %chk\n\
chk:\n\
  %big = icmp ugt i64 %idx, {maxoff}\n\
  br i1 %big, label %fail, label %calc\n\
calc:\n\
  %basei = ptrtoint ptr %base to i64\n\
  %blim = icmp ule i64 %basei, {limit}\n\
  %off = mul i64 %idx, {esz}\n\
  %addr = getelementptr i8, ptr %base, i64 %off\n\
  %ai = ptrtoint ptr %addr to i64\n\
  %age = icmp uge i64 %ai, %basei\n\
  %end = add i64 %ai, {esz}\n\
  %nowrap = icmp uge i64 %end, %ai\n\
  %le = icmp ule i64 %end, {limit}\n\
  %ok1 = and i1 %blim, %age\n\
  %ok2 = and i1 %ok1, %nowrap\n\
  %ok = and i1 %ok2, %le\n\
  br i1 %ok, label %load, label %fail\n\
load:\n\
  %v = load {ty}, ptr %addr, align 1\n\
  store {ty} %v, ptr %out, align {align}\n\
  ret i64 0\n\
fail:\n\
  ret i64 -1\n\
}}\n\n"
        ));
    }
    for id in writes {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let layout = types.layout_of(elem);
        let esz = layout.size.max(1);
        let maxoff = limit / esz;
        out.push_str(&format!(
            "define i64 @__man_user_write_chk_{id}(ptr %base, i64 %ulen, i64 %idx, {ty} %val) {{\n\
entry:\n\
  %null = icmp eq ptr %base, null\n\
  %ge = icmp uge i64 %idx, %ulen\n\
  %bad0 = or i1 %null, %ge\n\
  br i1 %bad0, label %fail, label %chk\n\
chk:\n\
  %big = icmp ugt i64 %idx, {maxoff}\n\
  br i1 %big, label %fail, label %calc\n\
calc:\n\
  %basei = ptrtoint ptr %base to i64\n\
  %blim = icmp ule i64 %basei, {limit}\n\
  %off = mul i64 %idx, {esz}\n\
  %addr = getelementptr i8, ptr %base, i64 %off\n\
  %ai = ptrtoint ptr %addr to i64\n\
  %age = icmp uge i64 %ai, %basei\n\
  %end = add i64 %ai, {esz}\n\
  %nowrap = icmp uge i64 %end, %ai\n\
  %le = icmp ule i64 %end, {limit}\n\
  %ok1 = and i1 %blim, %age\n\
  %ok2 = and i1 %ok1, %nowrap\n\
  %ok = and i1 %ok2, %le\n\
  br i1 %ok, label %store, label %fail\n\
store:\n\
  store {ty} %val, ptr %addr, align 1\n\
  ret i64 0\n\
fail:\n\
  ret i64 -1\n\
}}\n\n"
        ));
    }
}

/// GAP-07 新一批 R14：字节级严格批量 checked 读/写 helper（用到时发；目标位宽上限 + 重叠检测）。
///
/// 读：`@__man_user_read_bytes_chk(base, ulen, off, len, buf, klen) -> i64`（0=成功并把 len 字节写入 `buf`、-1=非法）；
/// 写：`@__man_user_write_bytes_chk(base, ulen, off, len, buf, klen) -> i64`（0=成功并把 `buf` 的 len 字节写入用户内存）。
/// 校验（全部在触碰内存前；失败不触碰）：`off <= ulen`；`off+len` 不溢出且 `<= ulen`（**严格**，不夹取）；
/// `len <= klen`；`len == 0` 直接成功（不 deref，空指针也允许）；非空；`base <= LIMIT`；`addr=base+off` 不回绕；
/// `addr+len` 不回绕且 `<= LIMIT`；用户区 `[addr, addr+len)` 与内核缓冲 `[buf, buf+len)` 不相交（重叠 → -1）。
/// 逐字节 `align 1` 拷贝（任意对齐安全）；`*out` 类缓冲由调用方借用保证有效。`LIMIT` = R13 目标位宽感知上限。
/// **仍无页表/映射/硬件故障校验**：算术合法范围内的坏地址仍 UB（由 `unsafe` 调用方/后续 `validate` 负责）。
fn emit_user_bytes_helpers(mir: &Mir, types: &TypeTable, out: &mut String) {
    let mut need_read = false;
    let mut need_write = false;
    for f in &mir.fns {
        for b in &f.blocks {
            for st in &b.stmts {
                if let l_mir::Statement::Assign { value, .. } = st {
                    match value {
                        l_mir::Rvalue::UserReadBytesChecked { .. } => need_read = true,
                        l_mir::Rvalue::UserWriteBytesChecked { .. } => need_write = true,
                        _ => {}
                    }
                }
            }
        }
    }
    let limit = user_addr_limit(types);
    // 公共校验骨架（读/写仅循环体方向不同）：读完/写完 → %ok: ret 0；非法 → %fail: ret -1。
    let prelude = |body: &str| -> String {
        format!(
            r#"define i64 {name}(ptr %base, i64 %ulen, i64 %off, i64 %len, ptr %buf, i64 %klen) {{
entry:
  %oob0 = icmp ugt i64 %off, %ulen
  br i1 %oob0, label %fail, label %ovchk
ovchk:
  %e1 = add i64 %off, %len
  %ov1 = icmp ult i64 %e1, %off
  br i1 %ov1, label %fail, label %endchk
endchk:
  %oob1 = icmp ugt i64 %e1, %ulen
  br i1 %oob1, label %fail, label %kchk
kchk:
  %oobk = icmp ugt i64 %len, %klen
  br i1 %oobk, label %fail, label %zerochk
zerochk:
  %z = icmp eq i64 %len, 0
  br i1 %z, label %ok, label %ptrchk
ptrchk:
  %null = icmp eq ptr %base, null
  br i1 %null, label %fail, label %calc
calc:
  %bi = ptrtoint ptr %base to i64
  %blim = icmp ule i64 %bi, {limit}
  %addr = getelementptr i8, ptr %base, i64 %off
  %ai = ptrtoint ptr %addr to i64
  %wrap = icmp ult i64 %ai, %bi
  %e2 = add i64 %ai, %len
  %nowrap = icmp uge i64 %e2, %ai
  %le = icmp ule i64 %e2, {limit}
  %nowrapx = xor i1 %wrap, true
  %ok1 = and i1 %blim, %le
  %ok2 = and i1 %ok1, %nowrap
  %ok3 = and i1 %ok2, %nowrapx
  ; 重叠：用户区 [ai, e2) 与内核缓冲 [ki, kend) 相交 → fail（不触碰内存）
  %ki = ptrtoint ptr %buf to i64
  %kend = add i64 %ki, %len
  %ov1b = icmp ult i64 %ai, %kend
  %ov2b = icmp ult i64 %ki, %e2
  %ovl = and i1 %ov1b, %ov2b
  %nover = xor i1 %ovl, true
  %allok = and i1 %ok3, %nover
  br i1 %allok, label %loop, label %fail
loop:
  %i = phi i64 [ 0, %calc ], [ %i.next, %body ]
  %done = icmp uge i64 %i, %len
  br i1 %done, label %ok, label %body
body:
{body}
  %i.next = add i64 %i, 1
  br label %loop
ok:
  ret i64 0
fail:
  ret i64 -1
}}

"#,
            name = if body.contains("%dp = getelementptr i8, ptr %addr") {
                "@__man_user_write_bytes_chk"
            } else {
                "@__man_user_read_bytes_chk"
            },
            body = body,
            limit = limit
        )
    };
    if need_read {
        let body = "  %sp = getelementptr i8, ptr %addr, i64 %i\n  %dp = getelementptr i8, ptr %buf, i64 %i\n  %b = load i8, ptr %sp, align 1\n  store i8 %b, ptr %dp, align 1";
        out.push_str(&prelude(body));
    }
    if need_write {
        let body = "  %sp = getelementptr i8, ptr %buf, i64 %i\n  %dp = getelementptr i8, ptr %addr, i64 %i\n  %b = load i8, ptr %sp, align 1\n  store i8 %b, ptr %dp, align 1";
        out.push_str(&prelude(body));
    }
}

/// L8c：按元素类型生成 Vec 的 push/get helper（每个元素 TyId 一份）。
///
/// 为什么不在每个调用点内联：增长逻辑（倍增/拷贝/释放）很长，内联会爆炸；
/// 而且 stride 必须严格等于 `layout_of(elem).size`，集中生成只需要正确一次。
/// L8b：字符串 helper（按字节比较 + 追加）。**只在用到时发射**：
/// 这些 helper 引用 `malloc`/`memcpy`/`free`，freestanding 下多发一个定义就会链接失败。
fn emit_string_helpers(mir: &Mir, types: &TypeTable, triple: &str, out: &mut String) {
    let mut need_push = false;
    // 第 252 轮：`string_reserve` / `string_try_reserve` 的 helper 只在用到时发。
    let mut need_str_reserve = false;
    let mut need_str_try_reserve = false;
    // 第 253 轮：`string_push_char`（调 push_str）/ `string_truncate` / `string_shrink_to_fit` helper。
    let mut need_push_char = false;
    // 2027-01-02 GL-11c/GL-08：`string_try_push_char` 的 helper（依赖 try_reserve）。
    let mut need_try_push_char = false;
    // 2027-01-02 GL-11c/GL-08：`string_try_push_str` 的 helper（依赖 try_reserve）。
    let mut need_try_push_str = false;
    // 2027-01-02 GL-11c/GL-08：`string_try_with_capacity` 的 helper。
    let mut need_try_with_capacity = false;
    // 2027-01-02 GL-11c/GL-08：`string_with_capacity` 的 helper。
    let mut need_string_with_capacity = false;
    let mut need_truncate = false;
    // 2027-01-02 GL-11c/GL-08：`string_try_truncate` 的 helper。
    let mut need_try_truncate = false;
    let mut need_shrink = false;
    // 第 257 轮：`string_pop`/`string_remove`/`string_insert` helper。
    let mut need_pop = false;
    let mut need_remove = false;
    let mut need_insert = false;
    let mut need_eq = false;
    let mut need_str_cmp = false;
    // 第 255 轮：`str_contains`/`str_starts_with`/`str_ends_with` 与 `str_find` 的 helper。
    let mut need_str_pred = false;
    let mut need_str_find = false;
    // 第 259 轮：`str_rfind` 与 `str_trim` 的 helper。
    let mut need_str_rfind = false;
    let mut need_str_trim = false;
    // 2027-01-02 GL-11c/GL-08：`str_trim_start`/`str_trim_end` 的 helper。
    let mut need_str_trim_start = false;
    let mut need_str_trim_end = false;
    // B5-R19：`string_replace` 的 helper（`@__man_str_find_from` + `@__man_str_replace`）。
    let mut need_str_replace = false;
    // B5-R22：`string_reverse` 的 helper（`@__man_str_reverse`）。
    let mut need_str_reverse = false;
    // 2027-01-02 GL-11c：UTF-8 字符边界判定与 `str_get` 的 helper。
    let mut need_str_char_boundary = false;
    let mut need_str_get = false;
    // 2027-01-02 GL-11c/GL-08：UTF-8 校验 + `String::from_utf8` 的 helper。
    let mut need_utf8_valid = false;
    let mut need_string_from_utf8 = false;
    let mut need_str_from_utf8 = false;
    let mut need_fmt = false;
    let mut need_print = false;
    let mut need_float = false;
    // 2027-01-01 GL-04f：`@` 插值 `char` 的 UTF-8 编码 helper（`__man_char_utf8`）按需发射。
    let mut need_char_fmt = false;
    let mut need_into = false;
    let mut need_kprint = false;
    // 第 297 轮（A2）：`assert_eq`/`assert_ne` 的数组/切片/Vec 断言 helper。
    let mut need_assert_seq = false;
    for f in &mir.fns {
        for b in &f.blocks {
            for st in &b.stmts {
                if let l_mir::Statement::Assign { value, .. } = st {
                    match value {
                        l_mir::Rvalue::StringPushStr { .. } => need_push = true,
                        l_mir::Rvalue::StringReserve { .. } => need_str_reserve = true,
                        l_mir::Rvalue::StringTryReserve { .. } => need_str_try_reserve = true,
                        l_mir::Rvalue::StringPushChar { .. } => need_push_char = true,
                        l_mir::Rvalue::StringTryPushChar { .. } => {
                            need_try_push_char = true;
                            need_str_try_reserve = true;
                        }
                        l_mir::Rvalue::StringTryPushStr { .. } => {
                            need_try_push_str = true;
                            need_str_try_reserve = true;
                        }
                        l_mir::Rvalue::StringTryWithCapacity { .. } => {
                            need_try_with_capacity = true;
                        }
                        l_mir::Rvalue::StringWithCapacity { .. } => {
                            need_string_with_capacity = true;
                        }
                        l_mir::Rvalue::StringTruncate { .. } => need_truncate = true,
                        l_mir::Rvalue::StringTryTruncate { .. } => need_try_truncate = true,
                        l_mir::Rvalue::StringShrinkToFit { .. } => need_shrink = true,
                        l_mir::Rvalue::StringPop { .. } => need_pop = true,
                        l_mir::Rvalue::StringRemove { .. } => need_remove = true,
                        l_mir::Rvalue::StringInsert { .. } => {
                            need_insert = true;
                            // insert 复用 reserve 的增长/搬移 helper。
                            need_str_reserve = true;
                        }
                        l_mir::Rvalue::Format { parts, .. } => {
                            need_fmt = true;
                            need_float |= parts
                                .iter()
                                .any(|p| matches!(p, l_mir::FormatPart::Float { .. }));
                            need_char_fmt |= parts
                                .iter()
                                .any(|p| matches!(p, l_mir::FormatPart::Char { .. }));
                        }
                        l_mir::Rvalue::Print { parts, .. } => {
                            need_print = true;
                            need_float |= parts
                                .iter()
                                .any(|p| matches!(p, l_mir::FormatPart::Float { .. }));
                            need_char_fmt |= parts
                                .iter()
                                .any(|p| matches!(p, l_mir::FormatPart::Char { .. }));
                        }
                        l_mir::Rvalue::FormatInto { parts, .. } => {
                            need_into = true;
                            need_char_fmt |= parts
                                .iter()
                                .any(|p| matches!(p, l_mir::FormatPart::Char { .. }));
                        }
                        l_mir::Rvalue::Kprint { parts, .. } => {
                            need_kprint = true;
                            // kprint 复用 format_into 的 fmt_* 缓冲 helper（无堆、无 CRT）
                            need_into = true;
                            need_char_fmt |= parts
                                .iter()
                                .any(|p| matches!(p, l_mir::FormatPart::Char { .. }));
                        }
                        l_mir::Rvalue::StrEq { .. }
                        | l_mir::Rvalue::StringEq { .. }
                        | l_mir::Rvalue::StringEqStr { .. } => need_eq = true,
                        // 第 263 轮：`vec_contains`/`vec_position` 的 `&str` 元素比较复用 `@__man_str_eq`。
                        // B6-R11（GL-11c）：`Vec<String>` 查找也复用 `@__man_str_eq`。
                        l_mir::Rvalue::VecContains { elem, .. }
                        | l_mir::Rvalue::VecPosition { elem, .. }
                            if matches!(
                                types.data(*elem),
                                l_types::TyData::Ref { inner, .. }
                                    if matches!(types.data(*inner), l_types::TyData::Str)
                            ) || matches!(types.data(*elem), l_types::TyData::String) =>
                        {
                            need_eq = true;
                        }
                        l_mir::Rvalue::StrCmp { .. } => need_str_cmp = true,
                        // 第 261 轮：`vec_sort` 的 `&str` 元素比较复用 `@__man_str_cmp`。
                        // B6-R11（GL-11c）：`Vec<String>` 二分也复用 `@__man_str_cmp`。
                        l_mir::Rvalue::VecBinarySearch { elem, .. }
                            if matches!(
                                types.data(*elem),
                                l_types::TyData::Ref { inner, .. }
                                    if matches!(types.data(*inner), l_types::TyData::Str)
                            ) || matches!(types.data(*elem), l_types::TyData::String) =>
                        {
                            need_str_cmp = true;
                        }
                        // B6-R10（GL-11c）：`vec_sort` 的 `String` 元素比较同样复用 `@__man_str_cmp`。
                        l_mir::Rvalue::VecSort { elem, .. }
                            if matches!(
                                types.data(*elem),
                                l_types::TyData::Ref { inner, .. }
                                    if matches!(types.data(*inner), l_types::TyData::Str)
                            ) || matches!(types.data(*elem), l_types::TyData::String) =>
                        {
                            need_str_cmp = true;
                        }
                        l_mir::Rvalue::StrPred { .. } => need_str_pred = true,
                        l_mir::Rvalue::StrFind { .. } => need_str_find = true,
                        l_mir::Rvalue::StrRfind { .. } => need_str_rfind = true,
                        l_mir::Rvalue::StrTrim { .. } => need_str_trim = true,
                        l_mir::Rvalue::StrTrimStart { .. } => need_str_trim_start = true,
                        l_mir::Rvalue::StrTrimEnd { .. } => need_str_trim_end = true,
                        l_mir::Rvalue::StrIsCharBoundary { .. } => {
                            need_str_char_boundary = true;
                        }
                        l_mir::Rvalue::StrGet { .. } => {
                            need_str_char_boundary = true;
                            need_str_get = true;
                        }
                        l_mir::Rvalue::StringFromUtf8 { .. } => {
                            need_utf8_valid = true;
                            need_string_from_utf8 = true;
                        }
                        l_mir::Rvalue::StrFromUtf8 { .. } => {
                            need_utf8_valid = true;
                            need_str_from_utf8 = true;
                        }
                        l_mir::Rvalue::StrReplace { .. } => need_str_replace = true,
                        l_mir::Rvalue::StrReverse { .. } => need_str_reverse = true,
                        // GL-08（2027-01-02）：host std 运行时读取类 API 复用 `@__man_utf8_valid`
                        // （`@__man_string_try_from` 由 `uses_str_try_to_owned` 一并按需发）。
                        l_mir::Rvalue::Call {
                            callee: l_mir::Callee::Lib { lib, name },
                            ..
                        } if lib == "std" => {
                            if name.as_str() == "env.var"
                                || name.as_str() == "fs.read_to_string"
                                || name.as_str() == "fs.read_to_string_result"
                                || name.as_str() == "fs.read_dir"
                                || name.as_str() == "fs.read_dir_result"
                                || name.as_str() == "env.current_dir"
                                || name.as_str() == "env.vars"
                                || name.as_str() == "io.error_message"
                                || name.as_str() == "io.read_line"
                                || name.as_str() == "process.args"
                                || name.as_str() == "ffi.cstr_to_string"
                            {
                                need_utf8_valid = true;
                            }
                        }
                        l_mir::Rvalue::AssertSeq { .. } => {
                            need_assert_seq = true;
                            if !types.target().freestanding {
                                // host：失败消息用 fmt_* + print_str；freestanding 只比较不打印。
                                need_print = true;
                                need_into = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    if need_fmt || need_print {
        need_push = true;
    }
    if need_push_char {
        need_push = true;
    }
    if need_fmt || need_print {
        out.push_str(
            "
@.man.true = private unnamed_addr constant [4 x i8] c\"true\"
@.man.false = private unnamed_addr constant [5 x i8] c\"false\"

define void @__man_string_push_bool(ptr %s, i1 %v) {
entry:
  br i1 %v, label %t, label %f
t:
  %tp = getelementptr [4 x i8], ptr @.man.true, i64 0, i64 0
  call void @__man_string_push_str(ptr %s, ptr %tp, i64 4)
  ret void
f:
  %fp = getelementptr [5 x i8], ptr @.man.false, i64 0, i64 0
  call void @__man_string_push_str(ptr %s, ptr %fp, i64 5)
  ret void
}

define void @__man_string_push_i64(ptr %s, i64 %v) {
entry:
  %neg = icmp slt i64 %v, 0
  %abs = sub i64 0, %v
  %mag0 = select i1 %neg, i64 %abs, i64 %v
  %buf = alloca [20 x i8], align 1
  %magp = alloca i64, align 8
  store i64 %mag0, ptr %magp
  %pos = alloca i64, align 8
  store i64 20, ptr %pos
  br label %loop
loop:
  %p0 = load i64, ptr %pos
  %p = sub i64 %p0, 1
  store i64 %p, ptr %pos
  %m = load i64, ptr %magp
  %d = urem i64 %m, 10
  %d8 = trunc i64 %d to i8
  %ch = add i8 %d8, 48
  %bp = getelementptr [20 x i8], ptr %buf, i64 0, i64 %p
  store i8 %ch, ptr %bp
  %q = udiv i64 %m, 10
  %done = icmp eq i64 %q, 0
  br i1 %done, label %sign, label %cont
cont:
  store i64 %q, ptr %magp
  br label %loop
sign:
  br i1 %neg, label %negp, label %emit
negp:
  %p1 = load i64, ptr %pos
  %p2 = sub i64 %p1, 1
  store i64 %p2, ptr %pos
  %np = getelementptr [20 x i8], ptr %buf, i64 0, i64 %p2
  store i8 45, ptr %np
  br label %emit
emit:
  %p3 = load i64, ptr %pos
  %len = sub i64 20, %p3
  %dp = getelementptr [20 x i8], ptr %buf, i64 0, i64 %p3
  call void @__man_string_push_str(ptr %s, ptr %dp, i64 %len)
  ret void
}

define void @__man_string_push_u64(ptr %s, i64 %v) {
entry:
  %buf = alloca [20 x i8], align 1
  %magp = alloca i64, align 8
  store i64 %v, ptr %magp
  %pos = alloca i64, align 8
  store i64 20, ptr %pos
  br label %loop
loop:
  %p0 = load i64, ptr %pos
  %p = sub i64 %p0, 1
  store i64 %p, ptr %pos
  %m = load i64, ptr %magp
  %d = urem i64 %m, 10
  %d8 = trunc i64 %d to i8
  %ch = add i8 %d8, 48
  %bp = getelementptr [20 x i8], ptr %buf, i64 0, i64 %p
  store i8 %ch, ptr %bp
  %q = udiv i64 %m, 10
  %done = icmp eq i64 %q, 0
  br i1 %done, label %emit, label %cont
cont:
  store i64 %q, ptr %magp
  br label %loop
emit:
  %p3 = load i64, ptr %pos
  %len = sub i64 20, %p3
  %dp = getelementptr [20 x i8], ptr %buf, i64 0, i64 %p3
  call void @__man_string_push_str(ptr %s, ptr %dp, i64 %len)
  ret void
}

",
        );
    }
    if need_fmt || need_print {
        // 2027-01-01 GL-04f：`@{}` 整数进制说明符（`:x`/`:X`/`:b`）的 String sink helper。
        // 按类型位宽取无符号位模式（负数为其补码），不输出负号；v=0 输出 `0`。
        out.push_str(
            r#"
define void @__man_string_push_radix(ptr %s, i64 %v, i64 %bits, i64 %base, i64 %upper) {
entry:
  %bm = sub i64 %bits, 1
  %sh = shl i64 1, %bm
  %sh2 = shl i64 %sh, 1
  %mask = sub i64 %sh2, 1
  %val0 = and i64 %v, %mask
  %valp = alloca i64, align 8
  store i64 %val0, ptr %valp
  %upzero = icmp eq i64 %upper, 0
  %isupper = xor i1 %upzero, true
  %buf = alloca [64 x i8], align 1
  %posp = alloca i64, align 8
  store i64 64, ptr %posp
  br label %loop
loop:
  %p0 = load i64, ptr %posp
  %p = sub i64 %p0, 1
  store i64 %p, ptr %posp
  %val = load i64, ptr %valp
  %digit = urem i64 %val, %base
  %q = udiv i64 %val, %base
  %isbig = icmp uge i64 %digit, 10
  %d10 = add i64 %digit, 48
  %dA = add i64 %digit, 55
  %da = add i64 %digit, 87
  %upperd = select i1 %isupper, i64 %dA, i64 %da
  %ch64 = select i1 %isbig, i64 %upperd, i64 %d10
  %ch = trunc i64 %ch64 to i8
  %bp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %p
  store i8 %ch, ptr %bp
  %done = icmp eq i64 %q, 0
  br i1 %done, label %emit, label %cont
cont:
  store i64 %q, ptr %valp
  br label %loop
emit:
  %p3 = load i64, ptr %posp
  %len = sub i64 64, %p3
  %dp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %p3
  call void @__man_string_push_str(ptr %s, ptr %dp, i64 %len)
  ret void
}

"#,
        );
    }
    if need_fmt || need_print || need_into {
        // 2027-01-01 GL-04f：填充字符缓冲（String/缓冲 sink 的宽度/对齐 helper 共用）。
        out.push_str(
            r#"
define internal void @__man_fill64(ptr %buf, i8 %ch) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %i2, %body ]
  %done = icmp uge i64 %i, 64
  br i1 %done, label %fin, label %body
body:
  %p = getelementptr i8, ptr %buf, i64 %i
  store i8 %ch, ptr %p, align 1
  %i2 = add i64 %i, 1
  br label %loop
fin:
  ret void
}

"#,
        );
    }
    if need_fmt || need_print {
        // 2027-01-01 GL-04f：整数宽度/对齐（`[<|>][宽度]`，空格填充）String sink helper。
        out.push_str(
            r#"
@.man.fmtspec.spaces.s = private unnamed_addr constant [64 x i8] c"                                                                "
@.man.fmtspec.zeros.s = private unnamed_addr constant [64 x i8] c"0000000000000000000000000000000000000000000000000000000000000000"

define void @__man_string_push_str_pad(ptr %s, ptr %data, i64 %len, i64 %width, i64 %align, i64 %zeroflag, i64 %fill) {
entry:
  %fillb = trunc i64 %fill to i8
  %fp = alloca [64 x i8], align 1
  call void @__man_fill64(ptr %fp, i8 %fillb)
  %sp = alloca [64 x i8], align 1
  call void @__man_fill64(ptr %sp, i8 32)
  %fsp = getelementptr [64 x i8], ptr %fp, i64 0, i64 0
  %ssp = getelementptr [64 x i8], ptr %sp, i64 0, i64 0
  %gt = icmp ugt i64 %width, %len
  %diff = sub i64 %width, %len
  %pad = select i1 %gt, i64 %diff, i64 0
  %isleft = icmp eq i64 %align, 1
  %iscenter = icmp eq i64 %align, 2
  %zr = icmp ne i64 %zeroflag, 0
  br i1 %isleft, label %left, label %chkcenter
left:
  call void @__man_string_push_str(ptr %s, ptr %data, i64 %len)
  call void @__man_string_push_str(ptr %s, ptr %fsp, i64 %pad)
  ret void
chkcenter:
  br i1 %iscenter, label %center, label %right
center:
  %half = udiv i64 %pad, 2
  %rhalf = sub i64 %pad, %half
  call void @__man_string_push_str(ptr %s, ptr %fsp, i64 %half)
  call void @__man_string_push_str(ptr %s, ptr %data, i64 %len)
  call void @__man_string_push_str(ptr %s, ptr %fsp, i64 %rhalf)
  ret void
right:
  br i1 %zr, label %zeroright, label %plainright
plainright:
  call void @__man_string_push_str(ptr %s, ptr %fsp, i64 %pad)
  call void @__man_string_push_str(ptr %s, ptr %data, i64 %len)
  ret void
zeroright:
  %lenz = icmp eq i64 %len, 0
  br i1 %lenz, label %plainright, label %zchk
zchk:
  %b0p = getelementptr i8, ptr %data, i64 0
  %b0 = load i8, ptr %b0p, align 1
  %isneg = icmp eq i8 %b0, 45
  br i1 %isneg, label %zneg, label %zpos
zneg:
  %b1p = getelementptr i8, ptr %data, i64 1
  %b1 = load i8, ptr %b1p, align 1
  %n1 = icmp eq i8 %b1, 105
  %n2 = icmp eq i8 %b1, 78
  %nf1 = or i1 %n1, %n2
  br i1 %nf1, label %nfinf, label %znegpad
znegpad:
  call void @__man_string_push_str(ptr %s, ptr %data, i64 1)
  call void @__man_string_push_str(ptr %s, ptr %fsp, i64 %pad)
  %restp = getelementptr i8, ptr %data, i64 1
  %restlen = sub i64 %len, 1
  call void @__man_string_push_str(ptr %s, ptr %restp, i64 %restlen)
  ret void
zpos:
  %n3 = icmp eq i8 %b0, 105
  %n4 = icmp eq i8 %b0, 78
  %nf2 = or i1 %n3, %n4
  br i1 %nf2, label %nfinf, label %zpospad
zpospad:
  call void @__man_string_push_str(ptr %s, ptr %fsp, i64 %pad)
  call void @__man_string_push_str(ptr %s, ptr %data, i64 %len)
  ret void
nfinf:
  call void @__man_string_push_str(ptr %s, ptr %ssp, i64 %pad)
  call void @__man_string_push_str(ptr %s, ptr %data, i64 %len)
  ret void
}

define void @__man_string_push_int_pad(ptr %s, i64 %v, i64 %bits, i64 %base, i64 %upper, i64 %width, i64 %left, i64 %zeroflag, i64 %decsigned, i64 %fill) {
entry:
  %isdec = icmp eq i64 %base, 10
  %sgn = icmp ne i64 %decsigned, 0
  %dec_signed = and i1 %isdec, %sgn
  %neg = icmp slt i64 %v, 0
  %negok = and i1 %dec_signed, %neg
  %abs = sub i64 0, %v
  %bm = sub i64 %bits, 1
  %sh = shl i64 1, %bm
  %sh2 = shl i64 %sh, 1
  %mask = sub i64 %sh2, 1
  %masked = and i64 %v, %mask
  %mag_dec = select i1 %negok, i64 %abs, i64 %v
  %mag = select i1 %isdec, i64 %mag_dec, i64 %masked
  %upzero = icmp eq i64 %upper, 0
  %isupper = xor i1 %upzero, true
  %buf = alloca [64 x i8], align 1
  %valp = alloca i64, align 8
  store i64 %mag, ptr %valp
  %posp = alloca i64, align 8
  store i64 64, ptr %posp
  %fillp = alloca [64 x i8], align 1
  %fillb = trunc i64 %fill to i8
  br label %fillloop
fillloop:
  %fi = phi i64 [ 0, %entry ], [ %fi1, %fillbody ]
  %fc = icmp ult i64 %fi, 64
  br i1 %fc, label %fillbody, label %loop
fillbody:
  %fp = getelementptr [64 x i8], ptr %fillp, i64 0, i64 %fi
  store i8 %fillb, ptr %fp
  %fi1 = add i64 %fi, 1
  br label %fillloop
loop:
  %p0 = load i64, ptr %posp
  %p = sub i64 %p0, 1
  store i64 %p, ptr %posp
  %val = load i64, ptr %valp
  %digit = urem i64 %val, %base
  %q = udiv i64 %val, %base
  %isbig = icmp uge i64 %digit, 10
  %d10 = add i64 %digit, 48
  %dA = add i64 %digit, 55
  %da = add i64 %digit, 87
  %upperd = select i1 %isupper, i64 %dA, i64 %da
  %ch64 = select i1 %isbig, i64 %upperd, i64 %d10
  %ch = trunc i64 %ch64 to i8
  %bp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %p
  store i8 %ch, ptr %bp
  %done = icmp eq i64 %q, 0
  br i1 %done, label %sign, label %cont
cont:
  store i64 %q, ptr %valp
  br label %loop
sign:
  br i1 %negok, label %dash, label %padcalc
dash:
  %p1 = load i64, ptr %posp
  %p2 = sub i64 %p1, 1
  store i64 %p2, ptr %posp
  %np = getelementptr [64 x i8], ptr %buf, i64 0, i64 %p2
  store i8 45, ptr %np
  br label %padcalc
padcalc:
  %cstart = load i64, ptr %posp
  %len = sub i64 64, %cstart
  %less = icmp ult i64 %len, %width
  %pad0 = sub i64 %width, %len
  %pad = select i1 %less, i64 %pad0, i64 0
  %isleft = icmp eq i64 %left, 1
  %iscenter = icmp eq i64 %left, 2
  %half = udiv i64 %pad, 2
  %rest = sub i64 %pad, %half
  %l_right = select i1 %isleft, i64 0, i64 %pad
  %l_c = select i1 %iscenter, i64 %half, i64 %l_right
  %r_left = select i1 %isleft, i64 %pad, i64 0
  %r_c = select i1 %iscenter, i64 %rest, i64 %r_left
  %lpad = select i1 %less, i64 %l_c, i64 0
  %rpad = select i1 %less, i64 %r_c, i64 0
  %iszero = icmp ne i64 %zeroflag, 0
  %negbytes = select i1 %negok, i64 1, i64 0
  %dstart = add i64 %cstart, %negbytes
  %dlen = sub i64 %len, %negbytes
  %spc = getelementptr [64 x i8], ptr %fillp, i64 0, i64 0
  br i1 %iszero, label %zeropath, label %spacepath
zeropath:
  %sgp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %cstart
  call void @__man_string_push_str(ptr %s, ptr %sgp, i64 %negbytes)
  call void @__man_string_push_str(ptr %s, ptr %spc, i64 %lpad)
  %dgp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %dstart
  call void @__man_string_push_str(ptr %s, ptr %dgp, i64 %dlen)
  ret void
spacepath:
  call void @__man_string_push_str(ptr %s, ptr %spc, i64 %lpad)
  %cp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %cstart
  call void @__man_string_push_str(ptr %s, ptr %cp, i64 %len)
  call void @__man_string_push_str(ptr %s, ptr %spc, i64 %rpad)
  ret void
}

"#,
        );
    }
    if need_into || need_float {
        // 共享核心（String 浮点与 format_into 都用）：
        // 字节拷贝 + 无符号十进制数字 + 浮点缓冲区（不依赖 CRT，freestanding 同路径）。
        out.push_str(
            r#"
@.man.nan = private unnamed_addr constant [3 x i8] c"NaN"
@.man.inf = private unnamed_addr constant [3 x i8] c"inf"
@.man.ninf = private unnamed_addr constant [4 x i8] c"-inf"

define internal void @__man_copy_raw(ptr %dst, ptr %src, i64 %len) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %i2, %cont ]
  %done = icmp uge i64 %i, %len
  br i1 %done, label %fin, label %body
body:
  %sp = getelementptr i8, ptr %src, i64 %i
  %ch = load i8, ptr %sp, align 1
  %dp = getelementptr i8, ptr %dst, i64 %i
  store i8 %ch, ptr %dp, align 1
  br label %cont
cont:
  %i2 = add i64 %i, 1
  br label %loop
fin:
  ret void
}

define internal i64 @__man_fmt_digits(ptr %buf, i64 %v) {
entry:
  %pos = alloca i64, align 8
  store i64 20, ptr %pos
  %mag = alloca i64, align 8
  store i64 %v, ptr %mag
  br label %loop
loop:
  %p0 = load i64, ptr %pos
  %p = sub i64 %p0, 1
  store i64 %p, ptr %pos
  %m = load i64, ptr %mag
  %d = urem i64 %m, 10
  %d8 = trunc i64 %d to i8
  %ch = add i8 %d8, 48
  %bp = getelementptr i8, ptr %buf, i64 %p
  store i8 %ch, ptr %bp, align 1
  %q = udiv i64 %m, 10
  %qdone = icmp eq i64 %q, 0
  br i1 %qdone, label %fin, label %cont
cont:
  store i64 %q, ptr %mag
  br label %loop
fin:
  %p1 = load i64, ptr %pos
  %len = sub i64 20, %p1
  ret i64 %len
}

define internal i64 @__man_fmt_fixed6_buf(ptr %buf, double %a) {
entry:
  %ti0 = fptoui double %a to i64
  %tf = uitofp i64 %ti0 to double
  %frac = fsub double %a, %tf
  %scaled = fmul double %frac, 1.000000e+06
  %rounded = fadd double %scaled, 5.000000e-01
  %f6 = fptoui double %rounded to i64
  %carry = icmp eq i64 %f6, 1000000
  %ti1 = add i64 %ti0, 1
  %ti = select i1 %carry, i64 %ti1, i64 %ti0
  %fp = select i1 %carry, i64 0, i64 %f6
  %tb = alloca [20 x i8], align 1
  %tlen = call i64 @__man_fmt_digits(ptr %tb, i64 %ti)
  %ts = sub i64 20, %tlen
  %tsp = getelementptr [20 x i8], ptr %tb, i64 0, i64 %ts
  call void @__man_copy_raw(ptr %buf, ptr %tsp, i64 %tlen)
  %q5 = udiv i64 %fp, 100000
  %z5 = urem i64 %q5, 10
  %q4 = udiv i64 %fp, 10000
  %z4 = urem i64 %q4, 10
  %q3 = udiv i64 %fp, 1000
  %z3 = urem i64 %q3, 10
  %q2 = udiv i64 %fp, 100
  %z2 = urem i64 %q2, 10
  %q1 = udiv i64 %fp, 10
  %z1 = urem i64 %q1, 10
  %z0 = urem i64 %fp, 10
  %dstart = add i64 %tlen, 1
  %d0p = getelementptr i8, ptr %buf, i64 %dstart
  %b5 = trunc i64 %z5 to i8
  %c5 = add i8 %b5, 48
  store i8 %c5, ptr %d0p, align 1
  %d1i = add i64 %dstart, 1
  %d1p = getelementptr i8, ptr %buf, i64 %d1i
  %b4 = trunc i64 %z4 to i8
  %c4 = add i8 %b4, 48
  store i8 %c4, ptr %d1p, align 1
  %d2i = add i64 %dstart, 2
  %d2p = getelementptr i8, ptr %buf, i64 %d2i
  %b3 = trunc i64 %z3 to i8
  %c3 = add i8 %b3, 48
  store i8 %c3, ptr %d2p, align 1
  %d3i = add i64 %dstart, 3
  %d3p = getelementptr i8, ptr %buf, i64 %d3i
  %b2 = trunc i64 %z2 to i8
  %c2 = add i8 %b2, 48
  store i8 %c2, ptr %d3p, align 1
  %d4i = add i64 %dstart, 4
  %d4p = getelementptr i8, ptr %buf, i64 %d4i
  %b1 = trunc i64 %z1 to i8
  %c1 = add i8 %b1, 48
  store i8 %c1, ptr %d4p, align 1
  %d5i = add i64 %dstart, 5
  %d5p = getelementptr i8, ptr %buf, i64 %d5i
  %b0 = trunc i64 %z0 to i8
  %c0 = add i8 %b0, 48
  store i8 %c0, ptr %d5p, align 1
  br label %trim
trim:
  %l = phi i64 [ 6, %entry ], [ %l2, %tcont ]
  %fv = phi i64 [ %fp, %entry ], [ %fv2, %tcont ]
  %lz = icmp eq i64 %l, 0
  br i1 %lz, label %done6, label %peek6
peek6:
  %r = urem i64 %fv, 10
  %rz = icmp eq i64 %r, 0
  br i1 %rz, label %tcont, label %done6
tcont:
  %fv2 = udiv i64 %fv, 10
  %l2 = sub i64 %l, 1
  br label %trim
done6:
  %len6 = phi i64 [ 0, %trim ], [ %l, %peek6 ]
  %dotp = getelementptr i8, ptr %buf, i64 %tlen
  store i8 46, ptr %dotp, align 1
  %base = add i64 %tlen, 1
  %wf = add i64 %base, %len6
  %hasfrac = icmp ne i64 %len6, 0
  %total = select i1 %hasfrac, i64 %wf, i64 %tlen
  ret i64 %total
}

define internal i64 @__man_fmt_f64_buf(ptr %buf, double %v) {
entry:
  %bits = bitcast double %v to i64
  %neg = icmp slt i64 %bits, 0
  %isnan = fcmp uno double %v, %v
  br i1 %isnan, label %nan_l, label %abs_l
nan_l:
  store i8 78, ptr %buf, align 1
  %na = getelementptr i8, ptr %buf, i64 1
  store i8 97, ptr %na, align 1
  %nb = getelementptr i8, ptr %buf, i64 2
  store i8 78, ptr %nb, align 1
  ret i64 3
abs_l:
  %absbits = and i64 %bits, 9223372036854775807
  %abs = bitcast i64 %absbits to double
  %isinf = fcmp oeq double %abs, 0x7FF0000000000000
  br i1 %isinf, label %inf_l, label %finite
inf_l:
  br i1 %neg, label %ninf_l, label %pinf_l
ninf_l:
  store i8 45, ptr %buf, align 1
  %n1 = getelementptr i8, ptr %buf, i64 1
  store i8 105, ptr %n1, align 1
  %n2 = getelementptr i8, ptr %buf, i64 2
  store i8 110, ptr %n2, align 1
  %n3 = getelementptr i8, ptr %buf, i64 3
  store i8 102, ptr %n3, align 1
  ret i64 4
pinf_l:
  store i8 105, ptr %buf, align 1
  %p1 = getelementptr i8, ptr %buf, i64 1
  store i8 110, ptr %p1, align 1
  %p2 = getelementptr i8, ptr %buf, i64 2
  store i8 102, ptr %p2, align 1
  ret i64 3
finite:
  store i8 45, ptr %buf, align 1
  %signlen = select i1 %neg, i64 1, i64 0
  %dig = getelementptr i8, ptr %buf, i64 %signlen
  %big = fcmp oge double %abs, 0x43F0000000000000
  br i1 %big, label %norm_e, label %fixed
fixed:
  %l0 = call i64 @__man_fmt_fixed6_buf(ptr %dig, double %abs)
  %r0 = add i64 %signlen, %l0
  ret i64 %r0
norm_e:
  br label %norm
norm:
  %m = phi double [ %abs, %norm_e ], [ %m2, %norm ]
  %e = phi i64 [ 0, %norm_e ], [ %e2, %norm ]
  %ge = fcmp oge double %m, 1.000000e+01
  %m2 = fdiv double %m, 1.000000e+01
  %e2 = add i64 %e, 1
  br i1 %ge, label %norm, label %exp_l
exp_l:
  %l1 = call i64 @__man_fmt_fixed6_buf(ptr %dig, double %m)
  %p3 = add i64 %signlen, %l1
  %ep = getelementptr i8, ptr %buf, i64 %p3
  store i8 101, ptr %ep, align 1
  %tb = alloca [20 x i8], align 1
  %el = call i64 @__man_fmt_digits(ptr %tb, i64 %e)
  %es = sub i64 20, %el
  %esp = getelementptr [20 x i8], ptr %tb, i64 0, i64 %es
  %ep1 = add i64 %p3, 1
  %cp = getelementptr i8, ptr %buf, i64 %ep1
  call void @__man_copy_raw(ptr %cp, ptr %esp, i64 %el)
  %r1 = add i64 %ep1, %el
  ret i64 %r1
}

define internal i64 @__man_fmt_fixedn_buf(ptr %buf, double %a, i64 %prec) {
entry:
  %ti0 = fptoui double %a to i64
  %tf = uitofp i64 %ti0 to double
  %frac = fsub double %a, %tf
  %p10p = alloca i64, align 8
  store i64 1, ptr %p10p
  %ip = alloca i64, align 8
  store i64 0, ptr %ip
  br label %ploop
ploop:
  %i0 = load i64, ptr %ip
  %p0 = load i64, ptr %p10p
  %pdone = icmp uge i64 %i0, %prec
  br i1 %pdone, label %pfin, label %pbody
pbody:
  %pnext = mul i64 %p0, 10
  store i64 %pnext, ptr %p10p
  %i1 = add i64 %i0, 1
  store i64 %i1, ptr %ip
  br label %ploop
pfin:
  %pow10 = load i64, ptr %p10p
  %powd = uitofp i64 %pow10 to double
  %scaled = fmul double %frac, %powd
  %rounded = fadd double %scaled, 5.000000e-01
  %fN = fptoui double %rounded to i64
  %carry = icmp eq i64 %fN, %pow10
  %ti1 = add i64 %ti0, 1
  %ti = select i1 %carry, i64 %ti1, i64 %ti0
  %fp = select i1 %carry, i64 0, i64 %fN
  %tb = alloca [20 x i8], align 1
  %tlen = call i64 @__man_fmt_digits(ptr %tb, i64 %ti)
  %ts = sub i64 20, %tlen
  %tsp = getelementptr [20 x i8], ptr %tb, i64 0, i64 %ts
  call void @__man_copy_raw(ptr %buf, ptr %tsp, i64 %tlen)
  %noprec = icmp eq i64 %prec, 0
  br i1 %noprec, label %done0, label %fracgo
done0:
  ret i64 %tlen
fracgo:
  %dotp = getelementptr i8, ptr %buf, i64 %tlen
  store i8 46, ptr %dotp, align 1
  %db = alloca [10 x i8], align 1
  %jp = alloca i64, align 8
  store i64 0, ptr %jp
  %vp = alloca i64, align 8
  store i64 %fp, ptr %vp
  br label %dloop
dloop:
  %j0 = load i64, ptr %jp
  %jd = icmp uge i64 %j0, %prec
  br i1 %jd, label %dfin, label %dbody
dbody:
  %v0 = load i64, ptr %vp
  %dig = urem i64 %v0, 10
  %v1 = udiv i64 %v0, 10
  store i64 %v1, ptr %vp
  %d8 = trunc i64 %dig to i8
  %ch = add i8 %d8, 48
  %j1 = sub i64 %prec, 1
  %idx = sub i64 %j1, %j0
  %dp = getelementptr [10 x i8], ptr %db, i64 0, i64 %idx
  store i8 %ch, ptr %dp, align 1
  %j2 = add i64 %j0, 1
  store i64 %j2, ptr %jp
  br label %dloop
dfin:
  %dstp = getelementptr i8, ptr %buf, i64 %tlen
  %dstp1 = getelementptr i8, ptr %dstp, i64 1
  call void @__man_copy_raw(ptr %dstp1, ptr %db, i64 %prec)
  %tot = add i64 %tlen, 1
  %tot2 = add i64 %tot, %prec
  ret i64 %tot2
}

define internal i64 @__man_fmt_f64_prec_buf(ptr %buf, double %v, i64 %prec) {
entry:
  %bits = bitcast double %v to i64
  %neg = icmp slt i64 %bits, 0
  %isnan = fcmp uno double %v, %v
  br i1 %isnan, label %nan_l, label %abs_l
nan_l:
  store i8 78, ptr %buf, align 1
  %na = getelementptr i8, ptr %buf, i64 1
  store i8 97, ptr %na, align 1
  %nb = getelementptr i8, ptr %buf, i64 2
  store i8 78, ptr %nb, align 1
  ret i64 3
abs_l:
  %absbits = and i64 %bits, 9223372036854775807
  %abs = bitcast i64 %absbits to double
  %isinf = fcmp oeq double %abs, 0x7FF0000000000000
  br i1 %isinf, label %inf_l, label %finite
inf_l:
  br i1 %neg, label %ninf_l, label %pinf_l
ninf_l:
  store i8 45, ptr %buf, align 1
  %n1 = getelementptr i8, ptr %buf, i64 1
  store i8 105, ptr %n1, align 1
  %n2 = getelementptr i8, ptr %buf, i64 2
  store i8 110, ptr %n2, align 1
  %n3 = getelementptr i8, ptr %buf, i64 3
  store i8 102, ptr %n3, align 1
  ret i64 4
pinf_l:
  store i8 105, ptr %buf, align 1
  %p1 = getelementptr i8, ptr %buf, i64 1
  store i8 110, ptr %p1, align 1
  %p2 = getelementptr i8, ptr %buf, i64 2
  store i8 102, ptr %p2, align 1
  ret i64 3
finite:
  store i8 45, ptr %buf, align 1
  %signlen = select i1 %neg, i64 1, i64 0
  %dig = getelementptr i8, ptr %buf, i64 %signlen
  %big = fcmp oge double %abs, 0x43F0000000000000
  br i1 %big, label %norm_e, label %fixed
fixed:
  %l0 = call i64 @__man_fmt_fixedn_buf(ptr %dig, double %abs, i64 %prec)
  %r0 = add i64 %signlen, %l0
  ret i64 %r0
norm_e:
  br label %norm
norm:
  %m = phi double [ %abs, %norm_e ], [ %m2, %norm ]
  %e = phi i64 [ 0, %norm_e ], [ %e2, %norm ]
  %ge = fcmp oge double %m, 1.000000e+01
  %m2 = fdiv double %m, 1.000000e+01
  %e2 = add i64 %e, 1
  br i1 %ge, label %norm, label %exp_l
exp_l:
  %l1 = call i64 @__man_fmt_fixedn_buf(ptr %dig, double %m, i64 %prec)
  %p3 = add i64 %signlen, %l1
  %ep = getelementptr i8, ptr %buf, i64 %p3
  store i8 101, ptr %ep, align 1
  %tb = alloca [20 x i8], align 1
  %el = call i64 @__man_fmt_digits(ptr %tb, i64 %e)
  %es = sub i64 20, %el
  %esp = getelementptr [20 x i8], ptr %tb, i64 0, i64 %es
  %ep1 = add i64 %p3, 1
  %cp = getelementptr i8, ptr %buf, i64 %ep1
  call void @__man_copy_raw(ptr %cp, ptr %esp, i64 %el)
  %r1 = add i64 %ep1, %el
  ret i64 %r1
}

"#,
        );
    }
    if need_float {
        // String sink：格式化成栈缓冲再 push_str（不依赖 CRT）
        out.push_str(
            r#"
define void @__man_string_push_f64(ptr %s, double %v) {
entry:
  %b = alloca [40 x i8], align 1
  %len = call i64 @__man_fmt_f64_buf(ptr %b, double %v)
  call void @__man_string_push_str(ptr %s, ptr %b, i64 %len)
  ret void
}

define void @__man_string_push_f64_prec(ptr %s, double %v, i64 %prec) {
entry:
  %b = alloca [48 x i8], align 1
  %len = call i64 @__man_fmt_f64_prec_buf(ptr %b, double %v, i64 %prec)
  call void @__man_string_push_str(ptr %s, ptr %b, i64 %len)
  ret void
}

define void @__man_string_push_f64_pad(ptr %s, double %v, i64 %hasprec, i64 %prec, i64 %width, i64 %align, i64 %zeroflag, i64 %fill) {
entry:
  %b = alloca [48 x i8], align 1
  %hp = icmp ne i64 %hasprec, 0
  br i1 %hp, label %do_prec, label %do_plain
do_prec:
  %lp = call i64 @__man_fmt_f64_prec_buf(ptr %b, double %v, i64 %prec)
  br label %pad
do_plain:
  %ld = call i64 @__man_fmt_f64_buf(ptr %b, double %v)
  br label %pad
pad:
  %len = phi i64 [ %lp, %do_prec ], [ %ld, %do_plain ]
  call void @__man_string_push_str_pad(ptr %s, ptr %b, i64 %len, i64 %width, i64 %align, i64 %zeroflag, i64 %fill)
  ret void
}

"#,
        );
    }
    if need_into {
        // 无堆 sink：每个片段「放得下才写」，返回累计长度；调用方按
        // `pos <= cap` 造 `Result<usize, usize>`（Err = 所需字节数）。
        out.push_str(
            r#"
@.man.true.i = private unnamed_addr constant [4 x i8] c"true"
@.man.false.i = private unnamed_addr constant [5 x i8] c"false"

define internal i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %src, i64 %len) {
entry:
  %end = add i64 %pos, %len
  %room = icmp ule i64 %end, %cap
  %wrapped = icmp ult i64 %end, %pos
  %nowrap = xor i1 %wrapped, true
  %fits = and i1 %room, %nowrap
  br i1 %fits, label %w, label %no
w:
  %d = getelementptr i8, ptr %dst, i64 %pos
  call void @__man_copy_raw(ptr %d, ptr %src, i64 %len)
  br label %no
no:
  ret i64 %end
}

define internal i64 @__man_fmt_u64(ptr %dst, i64 %cap, i64 %pos, i64 %v) {
entry:
  %b = alloca [20 x i8], align 1
  %len = call i64 @__man_fmt_digits(ptr %b, i64 %v)
  %start = sub i64 20, %len
  %sp = getelementptr [20 x i8], ptr %b, i64 0, i64 %start
  %end = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %sp, i64 %len)
  ret i64 %end
}

define internal i64 @__man_fmt_i64(ptr %dst, i64 %cap, i64 %pos, i64 %v) {
entry:
  %neg = icmp slt i64 %v, 0
  %abs = sub i64 0, %v
  %mag = select i1 %neg, i64 %abs, i64 %v
  %b = alloca [21 x i8], align 1
  %one = getelementptr [21 x i8], ptr %b, i64 0, i64 1
  %len = call i64 @__man_fmt_digits(ptr %one, i64 %mag)
  %start1 = sub i64 21, %len
  %pre = sub i64 %start1, 1
  %pp = getelementptr [21 x i8], ptr %b, i64 0, i64 %pre
  store i8 45, ptr %pp, align 1
  %len2 = add i64 %len, 1
  %start = select i1 %neg, i64 %pre, i64 %start1
  %n = select i1 %neg, i64 %len2, i64 %len
  %sp = getelementptr [21 x i8], ptr %b, i64 0, i64 %start
  %end = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %sp, i64 %n)
  ret i64 %end
}

define internal i64 @__man_fmt_bool(ptr %dst, i64 %cap, i64 %pos, i1 %v) {
entry:
  %p = select i1 %v, ptr @.man.true.i, ptr @.man.false.i
  %l = select i1 %v, i64 4, i64 5
  %end = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %p, i64 %l)
  ret i64 %end
}

define internal i64 @__man_fmt_f64(ptr %dst, i64 %cap, i64 %pos, double %v) {
entry:
  %b = alloca [40 x i8], align 1
  %len = call i64 @__man_fmt_f64_buf(ptr %b, double %v)
  %end = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %b, i64 %len)
  ret i64 %end
}

define internal i64 @__man_fmt_f64_prec(ptr %dst, i64 %cap, i64 %pos, double %v, i64 %prec) {
entry:
  %b = alloca [48 x i8], align 1
  %len = call i64 @__man_fmt_f64_prec_buf(ptr %b, double %v, i64 %prec)
  %end = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %b, i64 %len)
  ret i64 %end
}

"#,
        );
        // 2027-01-01 GL-04f：`@{}` 整数进制说明符的缓冲 sink helper（format_into / kprint 共用 `__man_fmt_copy`）。
        out.push_str(
            r#"
define internal i64 @__man_fmt_radix(ptr %dst, i64 %cap, i64 %pos, i64 %v, i64 %bits, i64 %base, i64 %upper) {
entry:
  %bm = sub i64 %bits, 1
  %sh = shl i64 1, %bm
  %sh2 = shl i64 %sh, 1
  %mask = sub i64 %sh2, 1
  %val0 = and i64 %v, %mask
  %valp = alloca i64, align 8
  store i64 %val0, ptr %valp
  %upzero = icmp eq i64 %upper, 0
  %isupper = xor i1 %upzero, true
  %buf = alloca [64 x i8], align 1
  %posp = alloca i64, align 8
  store i64 64, ptr %posp
  br label %loop
loop:
  %p0 = load i64, ptr %posp
  %p = sub i64 %p0, 1
  store i64 %p, ptr %posp
  %val = load i64, ptr %valp
  %digit = urem i64 %val, %base
  %q = udiv i64 %val, %base
  %isbig = icmp uge i64 %digit, 10
  %d10 = add i64 %digit, 48
  %dA = add i64 %digit, 55
  %da = add i64 %digit, 87
  %upperd = select i1 %isupper, i64 %dA, i64 %da
  %ch64 = select i1 %isbig, i64 %upperd, i64 %d10
  %ch = trunc i64 %ch64 to i8
  %bp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %p
  store i8 %ch, ptr %bp
  %done = icmp eq i64 %q, 0
  br i1 %done, label %emit, label %cont
cont:
  store i64 %q, ptr %valp
  br label %loop
emit:
  %p3 = load i64, ptr %posp
  %len = sub i64 64, %p3
  %sp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %p3
  %end = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %sp, i64 %len)
  ret i64 %end
}

"#,
        );
        // 2027-01-01 GL-04f：整数宽度/对齐（`[<|>][宽度]`，空格填充）缓冲 sink helper（format_into/kprint）。
        out.push_str(
            r#"
@.man.fmtspec.spaces.b = private unnamed_addr constant [64 x i8] c"                                                                "
@.man.fmtspec.zeros.b = private unnamed_addr constant [64 x i8] c"0000000000000000000000000000000000000000000000000000000000000000"

define internal i64 @__man_fmt_int_pad(ptr %dst, i64 %cap, i64 %pos, i64 %v, i64 %bits, i64 %base, i64 %upper, i64 %width, i64 %left, i64 %zeroflag, i64 %decsigned, i64 %fill) {
entry:
  %isdec = icmp eq i64 %base, 10
  %sgn = icmp ne i64 %decsigned, 0
  %dec_signed = and i1 %isdec, %sgn
  %neg = icmp slt i64 %v, 0
  %negok = and i1 %dec_signed, %neg
  %abs = sub i64 0, %v
  %bm = sub i64 %bits, 1
  %sh = shl i64 1, %bm
  %sh2 = shl i64 %sh, 1
  %mask = sub i64 %sh2, 1
  %masked = and i64 %v, %mask
  %mag_dec = select i1 %negok, i64 %abs, i64 %v
  %mag = select i1 %isdec, i64 %mag_dec, i64 %masked
  %upzero = icmp eq i64 %upper, 0
  %isupper = xor i1 %upzero, true
  %buf = alloca [64 x i8], align 1
  %valp = alloca i64, align 8
  store i64 %mag, ptr %valp
  %posp = alloca i64, align 8
  store i64 64, ptr %posp
  %fillp = alloca [64 x i8], align 1
  %fillb = trunc i64 %fill to i8
  br label %fillloop
fillloop:
  %fi = phi i64 [ 0, %entry ], [ %fi1, %fillbody ]
  %fc = icmp ult i64 %fi, 64
  br i1 %fc, label %fillbody, label %loop
fillbody:
  %fp = getelementptr [64 x i8], ptr %fillp, i64 0, i64 %fi
  store i8 %fillb, ptr %fp
  %fi1 = add i64 %fi, 1
  br label %fillloop
loop:
  %p0 = load i64, ptr %posp
  %p = sub i64 %p0, 1
  store i64 %p, ptr %posp
  %val = load i64, ptr %valp
  %digit = urem i64 %val, %base
  %q = udiv i64 %val, %base
  %isbig = icmp uge i64 %digit, 10
  %d10 = add i64 %digit, 48
  %dA = add i64 %digit, 55
  %da = add i64 %digit, 87
  %upperd = select i1 %isupper, i64 %dA, i64 %da
  %ch64 = select i1 %isbig, i64 %upperd, i64 %d10
  %ch = trunc i64 %ch64 to i8
  %bp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %p
  store i8 %ch, ptr %bp
  %done = icmp eq i64 %q, 0
  br i1 %done, label %sign, label %cont
cont:
  store i64 %q, ptr %valp
  br label %loop
sign:
  br i1 %negok, label %dash, label %padcalc
dash:
  %p1 = load i64, ptr %posp
  %p2 = sub i64 %p1, 1
  store i64 %p2, ptr %posp
  %np = getelementptr [64 x i8], ptr %buf, i64 0, i64 %p2
  store i8 45, ptr %np
  br label %padcalc
padcalc:
  %cstart = load i64, ptr %posp
  %len = sub i64 64, %cstart
  %less = icmp ult i64 %len, %width
  %pad0 = sub i64 %width, %len
  %pad = select i1 %less, i64 %pad0, i64 0
  %isleft = icmp eq i64 %left, 1
  %iscenter = icmp eq i64 %left, 2
  %half = udiv i64 %pad, 2
  %rest = sub i64 %pad, %half
  %l_right = select i1 %isleft, i64 0, i64 %pad
  %l_c = select i1 %iscenter, i64 %half, i64 %l_right
  %r_left = select i1 %isleft, i64 %pad, i64 0
  %r_c = select i1 %iscenter, i64 %rest, i64 %r_left
  %lpad = select i1 %less, i64 %l_c, i64 0
  %rpad = select i1 %less, i64 %r_c, i64 0
  %iszero = icmp ne i64 %zeroflag, 0
  %negbytes = select i1 %negok, i64 1, i64 0
  %dstart = add i64 %cstart, %negbytes
  %dlen = sub i64 %len, %negbytes
  %spc = getelementptr [64 x i8], ptr %fillp, i64 0, i64 0
  br i1 %iszero, label %zeropath, label %spacepath
zeropath:
  %sgp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %cstart
  %z1 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %sgp, i64 %negbytes)
  %z2 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %z1, ptr %spc, i64 %lpad)
  %dgp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %dstart
  %z3 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %z2, ptr %dgp, i64 %dlen)
  ret i64 %z3
spacepath:
  %e1 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %spc, i64 %lpad)
  %cp = getelementptr [64 x i8], ptr %buf, i64 0, i64 %cstart
  %e2 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %e1, ptr %cp, i64 %len)
  %e3 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %e2, ptr %spc, i64 %rpad)
  ret i64 %e3
}

define internal i64 @__man_fmt_str_pad(ptr %dst, i64 %cap, i64 %pos, ptr %data, i64 %len, i64 %width, i64 %align, i64 %zeroflag, i64 %fill) {
entry:
  %fillb = trunc i64 %fill to i8
  %fp = alloca [64 x i8], align 1
  call void @__man_fill64(ptr %fp, i8 %fillb)
  %sp = alloca [64 x i8], align 1
  call void @__man_fill64(ptr %sp, i8 32)
  %fsp = getelementptr [64 x i8], ptr %fp, i64 0, i64 0
  %ssp = getelementptr [64 x i8], ptr %sp, i64 0, i64 0
  %gt = icmp ugt i64 %width, %len
  %diff = sub i64 %width, %len
  %pad = select i1 %gt, i64 %diff, i64 0
  %isleft = icmp eq i64 %align, 1
  %iscenter = icmp eq i64 %align, 2
  %zr = icmp ne i64 %zeroflag, 0
  br i1 %isleft, label %left, label %chkcenter
left:
  %le1 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %data, i64 %len)
  %le2 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %le1, ptr %fsp, i64 %pad)
  ret i64 %le2
chkcenter:
  br i1 %iscenter, label %center, label %right
center:
  %half = udiv i64 %pad, 2
  %rhalf = sub i64 %pad, %half
  %ce1 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %fsp, i64 %half)
  %ce2 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %ce1, ptr %data, i64 %len)
  %ce3 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %ce2, ptr %fsp, i64 %rhalf)
  ret i64 %ce3
right:
  br i1 %zr, label %zeroright, label %plainright
plainright:
  %pe1 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %fsp, i64 %pad)
  %pe2 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pe1, ptr %data, i64 %len)
  ret i64 %pe2
zeroright:
  %lenz = icmp eq i64 %len, 0
  br i1 %lenz, label %plainright, label %zchk
zchk:
  %b0p = getelementptr i8, ptr %data, i64 0
  %b0 = load i8, ptr %b0p, align 1
  %isneg = icmp eq i8 %b0, 45
  br i1 %isneg, label %zneg, label %zpos
zneg:
  %b1p = getelementptr i8, ptr %data, i64 1
  %b1 = load i8, ptr %b1p, align 1
  %n1 = icmp eq i8 %b1, 105
  %n2 = icmp eq i8 %b1, 78
  %nf1 = or i1 %n1, %n2
  br i1 %nf1, label %nfinf, label %znegpad
znegpad:
  %ne1 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %data, i64 1)
  %ne2 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %ne1, ptr %fsp, i64 %pad)
  %restp = getelementptr i8, ptr %data, i64 1
  %restlen = sub i64 %len, 1
  %ne3 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %ne2, ptr %restp, i64 %restlen)
  ret i64 %ne3
zpos:
  %n3 = icmp eq i8 %b0, 105
  %n4 = icmp eq i8 %b0, 78
  %nf2 = or i1 %n3, %n4
  br i1 %nf2, label %nfinf, label %zpospad
zpospad:
  %ze1 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %fsp, i64 %pad)
  %ze2 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %ze1, ptr %data, i64 %len)
  ret i64 %ze2
nfinf:
  %fe1 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %pos, ptr %ssp, i64 %pad)
  %fe2 = call i64 @__man_fmt_copy(ptr %dst, i64 %cap, i64 %fe1, ptr %data, i64 %len)
  ret i64 %fe2
}

define internal i64 @__man_fmt_f64_pad(ptr %dst, i64 %cap, i64 %pos, double %v, i64 %hasprec, i64 %prec, i64 %width, i64 %align, i64 %zeroflag, i64 %fill) {
entry:
  %b = alloca [48 x i8], align 1
  %hp = icmp ne i64 %hasprec, 0
  br i1 %hp, label %do_prec, label %do_plain
do_prec:
  %lp = call i64 @__man_fmt_f64_prec_buf(ptr %b, double %v, i64 %prec)
  br label %pad
do_plain:
  %ld = call i64 @__man_fmt_f64_buf(ptr %b, double %v)
  br label %pad
pad:
  %len = phi i64 [ %lp, %do_prec ], [ %ld, %do_plain ]
  %end = call i64 @__man_fmt_str_pad(ptr %dst, i64 %cap, i64 %pos, ptr %b, i64 %len, i64 %width, i64 %align, i64 %zeroflag, i64 %fill)
  ret i64 %end
}

"#,
        );
    }
    if need_kprint {
        // 阶段 C：UART sink（COM1 0x3F8）。只有 x86 freestanding 会走到这里
        // （checker 已按 `Target { arch, freestanding }` 拒绝其它目标）。
        out.push_str(
            r#"
define internal void @__man_kprint_byte(i16 %ch) {
entry:
  call void asm sideeffect "movw $$0x3F8, %dx\0A\09outb ${0:b}, %dx", "{ax},~{dx},~{dirflag},~{fpsr},~{flags}"(i16 %ch)
  ret void
}

define internal void @__man_kprint_bytes(ptr %data, i64 %len) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %i2, %cont ]
  %done = icmp uge i64 %i, %len
  br i1 %done, label %fin, label %body
body:
  %p = getelementptr i8, ptr %data, i64 %i
  %c = load i8, ptr %p, align 1
  %c16 = zext i8 %c to i16
  call void @__man_kprint_byte(i16 %c16)
  br label %cont
cont:
  %i2 = add i64 %i, 1
  br label %loop
fin:
  ret void
}

"#,
        );
    }
    if need_print {
        // host 的 stdout：MSVC 用 __acrt_iob_func(1)，其它 CRT 直接读 stdout 全局
        let (decl, get_fp) = if triple.contains("windows") {
            (
                "declare ptr @__acrt_iob_func(i32)\n",
                "  %fp = call ptr @__acrt_iob_func(i32 1)\n",
            )
        } else {
            (
                "@stdout = external global ptr\n",
                "  %fp = load ptr, ptr @stdout\n",
            )
        };
        out.push_str(decl);
        out.push_str("declare i64 @fwrite(ptr, i64, i64, ptr)\ndeclare i32 @fflush(ptr)\n\n");
        out.push_str(&format!(
            "define void @__man_print_str(ptr %data, i64 %len) {{\n\
             entry:\n\
             {get_fp}\
             \x20 %n = call i64 @fwrite(ptr %data, i64 1, i64 %len, ptr %fp)\n\
             \x20 %f = call i32 @fflush(ptr null)\n\
             \x20 ret void\n\
             }}\n\n"
        ));
    }
    if need_eq {
        out.push_str(
            "define i1 @__man_str_eq(ptr %a, i64 %alen, ptr %b, i64 %blen) {\n\
         entry:\n\
         \x20 %ne = icmp ne i64 %alen, %blen\n\
         \x20 br i1 %ne, label %no, label %setup\n\
         no:\n\
         \x20 ret i1 false\n\
         setup:\n\
         \x20 %ip = alloca i64, align 8\n\
         \x20 store i64 0, ptr %ip\n\
         \x20 br label %check\n\
         check:\n\
         \x20 %i = load i64, ptr %ip\n\
         \x20 %done = icmp uge i64 %i, %alen\n\
         \x20 br i1 %done, label %yes, label %body\n\
         body:\n\
         \x20 %ap = getelementptr i8, ptr %a, i64 %i\n\
         \x20 %av = load i8, ptr %ap\n\
         \x20 %bp = getelementptr i8, ptr %b, i64 %i\n\
         \x20 %bv = load i8, ptr %bp\n\
         \x20 %diff = icmp ne i8 %av, %bv\n\
         \x20 br i1 %diff, label %no, label %next\n\
         next:\n\
         \x20 %in = add i64 %i, 1\n\
         \x20 store i64 %in, ptr %ip\n\
         \x20 br label %check\n\
         yes:\n\
         \x20 ret i1 true\n\
         }\n\n",
        );
    }
    // 第 255 轮：`str_contains`/`str_starts_with`/`str_ends_with` helper——kind 0=contains、
    // 1=starts_with、2=ends_with；按字节比较；空 needle 对三者都恒真。
    if need_str_pred {
        out.push_str(
            r#"define i1 @__man_str_pred(ptr %a, i64 %alen, ptr %b, i64 %blen, i32 %kind) {
entry:
  %k1 = icmp eq i32 %kind, 1
  br i1 %k1, label %starts, label %k2
k2:
  %k2c = icmp eq i32 %kind, 2
  br i1 %k2c, label %ends, label %contains
starts:
  %sbig = icmp ugt i64 %blen, %alen
  br i1 %sbig, label %no, label %sloop
sloop:
  %si = phi i64 [ 0, %starts ], [ %sinext, %snext ]
  %sdone = icmp uge i64 %si, %blen
  br i1 %sdone, label %yes, label %sbody
sbody:
  %sap = getelementptr i8, ptr %a, i64 %si
  %sav = load i8, ptr %sap
  %sbp = getelementptr i8, ptr %b, i64 %si
  %sbv = load i8, ptr %sbp
  %sdiff = icmp ne i8 %sav, %sbv
  br i1 %sdiff, label %no, label %snext
snext:
  %sinext = add i64 %si, 1
  br label %sloop
ends:
  %ebig = icmp ugt i64 %blen, %alen
  br i1 %ebig, label %no, label %esetup
esetup:
  %base = sub i64 %alen, %blen
  br label %eloop
eloop:
  %ei = phi i64 [ 0, %esetup ], [ %einext, %enext ]
  %edone = icmp uge i64 %ei, %blen
  br i1 %edone, label %yes, label %ebody
ebody:
  %epos = add i64 %base, %ei
  %eap = getelementptr i8, ptr %a, i64 %epos
  %eav = load i8, ptr %eap
  %ebp = getelementptr i8, ptr %b, i64 %ei
  %ebv = load i8, ptr %ebp
  %ediff = icmp ne i8 %eav, %ebv
  br i1 %ediff, label %no, label %enext
enext:
  %einext = add i64 %ei, 1
  br label %eloop
contains:
  %cbig = icmp ugt i64 %blen, %alen
  br i1 %cbig, label %no, label %cempty
cempty:
  %cz = icmp eq i64 %blen, 0
  br i1 %cz, label %yes, label %csetup
csetup:
  %last = sub i64 %alen, %blen
  br label %cloop
cloop:
  %ci = phi i64 [ 0, %csetup ], [ %cinext, %cnext ]
  %cover = icmp ugt i64 %ci, %last
  br i1 %cover, label %no, label %csetup2
csetup2:
  br label %cinner
cinner:
  %cj = phi i64 [ 0, %csetup2 ], [ %cjnextb, %cjnext ]
  %cjdone = icmp uge i64 %cj, %blen
  br i1 %cjdone, label %yes, label %cjbody
cjbody:
  %cpos = add i64 %ci, %cj
  %cap = getelementptr i8, ptr %a, i64 %cpos
  %cav = load i8, ptr %cap
  %cbp = getelementptr i8, ptr %b, i64 %cj
  %cbv = load i8, ptr %cbp
  %cdiff = icmp ne i8 %cav, %cbv
  br i1 %cdiff, label %cnext, label %cjnext
cjnext:
  %cjnextb = add i64 %cj, 1
  br label %cinner
cnext:
  %cinext = add i64 %ci, 1
  br label %cloop
yes:
  ret i1 true
no:
  ret i1 false
}

"#,
        );
    }
    // 第 255 轮：`str_find(a, b) -> i64`——首个匹配的字节下标；未找到 -1；空 needle 0。
    if need_str_find {
        out.push_str(
            r#"define i64 @__man_str_find(ptr %a, i64 %alen, ptr %b, i64 %blen) {
entry:
  %z = icmp eq i64 %blen, 0
  br i1 %z, label %found0, label %chk
chk:
  %big = icmp ugt i64 %blen, %alen
  br i1 %big, label %miss, label %setup
setup:
  %last = sub i64 %alen, %blen
  br label %loop
loop:
  %i = phi i64 [ 0, %setup ], [ %inext, %next ]
  %over = icmp ugt i64 %i, %last
  br i1 %over, label %miss, label %inner_setup
inner_setup:
  br label %inner
inner:
  %j = phi i64 [ 0, %inner_setup ], [ %jnextb, %jnext ]
  %jdone = icmp uge i64 %j, %blen
  br i1 %jdone, label %found, label %body
body:
  %pos = add i64 %i, %j
  %ap = getelementptr i8, ptr %a, i64 %pos
  %av = load i8, ptr %ap
  %bp = getelementptr i8, ptr %b, i64 %j
  %bv = load i8, ptr %bp
  %diff = icmp ne i8 %av, %bv
  br i1 %diff, label %next, label %jnext
jnext:
  %jnextb = add i64 %j, 1
  br label %inner
next:
  %inext = add i64 %i, 1
  br label %loop
found:
  ret i64 %i
found0:
  ret i64 0
miss:
  ret i64 -1
}

"#,
        );
    }
    // 第 259 轮：`str_rfind(a, b) -> i64`——最后一个匹配的字节下标；未找到 -1；
    // 空 needle 返回 `a` 的长度（与 `str_find(a,"")==0` 对称）；从 `alen-blen` 往回扫。
    if need_str_rfind {
        out.push_str(
            r#"define i64 @__man_str_rfind(ptr %a, i64 %alen, ptr %b, i64 %blen) {
entry:
  %z = icmp eq i64 %blen, 0
  br i1 %z, label %empty, label %chk
empty:
  ret i64 %alen
chk:
  %big = icmp ugt i64 %blen, %alen
  br i1 %big, label %miss, label %setup
setup:
  %last = sub i64 %alen, %blen
  br label %loop
loop:
  %i = phi i64 [ %last, %setup ], [ %iprev, %prev2 ]
  br label %inner_setup
inner_setup:
  br label %inner
inner:
  %j = phi i64 [ 0, %inner_setup ], [ %jnextb, %jnext ]
  %jdone = icmp uge i64 %j, %blen
  br i1 %jdone, label %found, label %body
body:
  %pos = add i64 %i, %j
  %ap = getelementptr i8, ptr %a, i64 %pos
  %av = load i8, ptr %ap
  %bp = getelementptr i8, ptr %b, i64 %j
  %bv = load i8, ptr %bp
  %diff = icmp ne i8 %av, %bv
  br i1 %diff, label %prev, label %jnext
jnext:
  %jnextb = add i64 %j, 1
  br label %inner
prev:
  %atzero = icmp eq i64 %i, 0
  br i1 %atzero, label %miss, label %prev2
prev2:
  %iprev = sub i64 %i, 1
  br label %loop
found:
  ret i64 %i
miss:
  ret i64 -1
}

"#,
        );
    }
    // 第 259 轮：`str_trim(s) -> &str`——去掉两端 ASCII 空白（空格 0x20 / TAB 0x09 / LF 0x0A /
    // CR 0x0D）；ASCII 空白不会出现在 UTF-8 多字节序列内部，按字节裁剪仍落在字符边界；
    // 返回原串子视图（ptr+start, end-start）；不分配、不修改原串。
    if need_str_trim {
        out.push_str(
            r#"define { i8*, i64 } @__man_str_trim(ptr %d, i64 %len) {
entry:
  br label %left
left:
  %i = phi i64 [ 0, %entry ], [ %inext, %lnext ]
  %ldone = icmp uge i64 %i, %len
  br i1 %ldone, label %ldone_bb, label %lbody
lbody:
  %lp = getelementptr i8, ptr %d, i64 %i
  %lb = load i8, ptr %lp
  %ls1 = icmp eq i8 %lb, 32
  %ls2 = icmp eq i8 %lb, 9
  %ls3 = icmp eq i8 %lb, 10
  %ls4 = icmp eq i8 %lb, 13
  %ls12 = or i1 %ls1, %ls2
  %ls34 = or i1 %ls3, %ls4
  %lws = or i1 %ls12, %ls34
  br i1 %lws, label %lnext, label %ldone_bb
lnext:
  %inext = add i64 %i, 1
  br label %left
ldone_bb:
  br label %right
right:
  %j = phi i64 [ %len, %ldone_bb ], [ %jprev, %rnext ]
  %rdone = icmp ule i64 %j, %i
  br i1 %rdone, label %fin, label %rbody
rbody:
  %jm1 = sub i64 %j, 1
  %rp = getelementptr i8, ptr %d, i64 %jm1
  %rb = load i8, ptr %rp
  %rs1 = icmp eq i8 %rb, 32
  %rs2 = icmp eq i8 %rb, 9
  %rs3 = icmp eq i8 %rb, 10
  %rs4 = icmp eq i8 %rb, 13
  %rs12 = or i1 %rs1, %rs2
  %rs34 = or i1 %rs3, %rs4
  %rws = or i1 %rs12, %rs34
  br i1 %rws, label %rnext, label %fin
rnext:
  %jprev = sub i64 %j, 1
  br label %right
fin:
  %outp = getelementptr i8, ptr %d, i64 %i
  %outlen = sub i64 %j, %i
  %r0 = insertvalue { i8*, i64 } undef, ptr %outp, 0
  %r1 = insertvalue { i8*, i64 } %r0, i64 %outlen, 1
  ret { i8*, i64 } %r1
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`str_trim_start(s) -> &str`——只去开头 ASCII 空白
    //（空格 0x20 / TAB 0x09 / LF 0x0A / CR 0x0D）；返回原串子视图（ptr+i, len-i）；不分配。
    if need_str_trim_start {
        out.push_str(
            r#"define { i8*, i64 } @__man_str_trim_start(ptr %d, i64 %len) {
entry:
  br label %left
left:
  %i = phi i64 [ 0, %entry ], [ %inext, %lnext ]
  %ldone = icmp uge i64 %i, %len
  br i1 %ldone, label %fin, label %lbody
lbody:
  %lp = getelementptr i8, ptr %d, i64 %i
  %lb = load i8, ptr %lp
  %ls1 = icmp eq i8 %lb, 32
  %ls2 = icmp eq i8 %lb, 9
  %ls3 = icmp eq i8 %lb, 10
  %ls4 = icmp eq i8 %lb, 13
  %ls12 = or i1 %ls1, %ls2
  %ls34 = or i1 %ls3, %ls4
  %lws = or i1 %ls12, %ls34
  br i1 %lws, label %lnext, label %fin
lnext:
  %inext = add i64 %i, 1
  br label %left
fin:
  %outp = getelementptr i8, ptr %d, i64 %i
  %outlen = sub i64 %len, %i
  %r0 = insertvalue { i8*, i64 } undef, ptr %outp, 0
  %r1 = insertvalue { i8*, i64 } %r0, i64 %outlen, 1
  ret { i8*, i64 } %r1
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`str_trim_end(s) -> &str`——只去结尾 ASCII 空白
    //（空格 0x20 / TAB 0x09 / LF 0x0A / CR 0x0D）；返回原串子视图（ptr, j）；不分配。
    if need_str_trim_end {
        out.push_str(
            r#"define { i8*, i64 } @__man_str_trim_end(ptr %d, i64 %len) {
entry:
  br label %right
right:
  %j = phi i64 [ %len, %entry ], [ %jprev, %rnext ]
  %rdone = icmp eq i64 %j, 0
  br i1 %rdone, label %fin, label %rbody
rbody:
  %jm1 = sub i64 %j, 1
  %rp = getelementptr i8, ptr %d, i64 %jm1
  %rb = load i8, ptr %rp
  %rs1 = icmp eq i8 %rb, 32
  %rs2 = icmp eq i8 %rb, 9
  %rs3 = icmp eq i8 %rb, 10
  %rs4 = icmp eq i8 %rb, 13
  %rs12 = or i1 %rs1, %rs2
  %rs34 = or i1 %rs3, %rs4
  %rws = or i1 %rs12, %rs34
  br i1 %rws, label %rnext, label %fin
rnext:
  %jprev = sub i64 %j, 1
  br label %right
fin:
  %r0 = insertvalue { i8*, i64 } undef, ptr %d, 0
  %r1 = insertvalue { i8*, i64 } %r0, i64 %j, 1
  ret { i8*, i64 } %r1
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：UTF-8 字符边界判定（i==len 或第 i 字节非续字节；越界 false）。
    if need_str_char_boundary {
        out.push_str(
            r#"define i1 @__man_str_is_char_boundary(ptr %d, i64 %len, i64 %idx) {
entry:
  %oob = icmp ugt i64 %idx, %len
  br i1 %oob, label %false, label %atlen
atlen:
  %atend = icmp eq i64 %idx, %len
  br i1 %atend, label %true, label %check
check:
  %p = getelementptr i8, ptr %d, i64 %idx
  %b = load i8, ptr %p
  %m = and i8 %b, -64
  %cont = icmp eq i8 %m, -128
  br i1 %cont, label %false, label %true
true:
  ret i1 true
false:
  ret i1 false
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`str_get(s, start, end) -> { ok, ptr, len }`（不分配）；
    // 范围 start<=end<=len 且两端字符边界 -> 子视图；否则 ok=false。
    if need_str_get {
        out.push_str(
            r#"define { i1, i8*, i64 } @__man_str_get(ptr %d, i64 %len, i64 %start, i64 %end) {
entry:
  %badorder = icmp ugt i64 %start, %end
  %badoob = icmp ugt i64 %end, %len
  %bad = or i1 %badorder, %badoob
  br i1 %bad, label %fail, label %bounds
bounds:
  %bs = call i1 @__man_str_is_char_boundary(ptr %d, i64 %len, i64 %start)
  br i1 %bs, label %checke, label %fail
checke:
  %be = call i1 @__man_str_is_char_boundary(ptr %d, i64 %len, i64 %end)
  br i1 %be, label %ok, label %fail
ok:
  %p = getelementptr i8, ptr %d, i64 %start
  %l = sub i64 %end, %start
  %a0 = insertvalue { i1, i8*, i64 } undef, i1 true, 0
  %a1 = insertvalue { i1, i8*, i64 } %a0, ptr %p, 1
  %a2 = insertvalue { i1, i8*, i64 } %a1, i64 %l, 2
  ret { i1, i8*, i64 } %a2
fail:
  %f0 = insertvalue { i1, i8*, i64 } undef, i1 false, 0
  %f1 = insertvalue { i1, i8*, i64 } %f0, ptr null, 1
  %f2 = insertvalue { i1, i8*, i64 } %f1, i64 0, 2
  ret { i1, i8*, i64 } %f2
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：UTF-8 合法性校验（严格，不接受超长编码/代理区/越界码点）。
    if need_utf8_valid {
        out.push_str(
            r#"define i1 @__man_utf8_valid(ptr %d, i64 %len) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %n1, %ok1 ], [ %n2, %ok2 ], [ %n3, %ok3 ], [ %n4, %ok4 ]
  %more = icmp ult i64 %i, %len
  br i1 %more, label %body, label %ok
body:
  %p = getelementptr i8, ptr %d, i64 %i
  %b0 = load i8, ptr %p
  %rem = sub i64 %len, %i
  %is_ascii = icmp ult i8 %b0, 128
  br i1 %is_ascii, label %ok1, label %not_ascii
not_ascii:
  %lt_c2 = icmp ult i8 %b0, -62
  br i1 %lt_c2, label %false, label %ge_c2
ge_c2:
  %lt_e0 = icmp ult i8 %b0, -32
  br i1 %lt_e0, label %two, label %ge_e0
two:
  %rem2ok = icmp uge i64 %rem, 2
  br i1 %rem2ok, label %chk2, label %false
chk2:
  %i1 = add i64 %i, 1
  %p1 = getelementptr i8, ptr %d, i64 %i1
  %b1 = load i8, ptr %p1
  %c1 = and i8 %b1, -64
  %iscont1 = icmp eq i8 %c1, -128
  br i1 %iscont1, label %ok2, label %false
ge_e0:
  %lt_f0 = icmp ult i8 %b0, -16
  br i1 %lt_f0, label %three, label %ge_f0
three:
  %rem3ok = icmp uge i64 %rem, 3
  br i1 %rem3ok, label %chk3, label %false
chk3:
  %j1 = add i64 %i, 1
  %p1c = getelementptr i8, ptr %d, i64 %j1
  %b1c = load i8, ptr %p1c
  %j2 = add i64 %i, 2
  %p2 = getelementptr i8, ptr %d, i64 %j2
  %b2 = load i8, ptr %p2
  %c2a = and i8 %b1c, -64
  %b1cont = icmp eq i8 %c2a, -128
  %c2b = and i8 %b2, -64
  %b2cont = icmp eq i8 %c2b, -128
  %cont_ok = and i1 %b1cont, %b2cont
  br i1 %cont_ok, label %chk3b, label %false
chk3b:
  %is_e0 = icmp eq i8 %b0, -32
  %is_ed = icmp eq i8 %b0, -19
  %lt_a0 = icmp ult i8 %b1c, -96
  %ge_a0 = icmp uge i8 %b1c, -96
  %bad_e0 = and i1 %is_e0, %lt_a0
  %bad_ed = and i1 %is_ed, %ge_a0
  %bad3 = or i1 %bad_e0, %bad_ed
  br i1 %bad3, label %false, label %ok3
ge_f0:
  %le_f4 = icmp ule i8 %b0, -12
  br i1 %le_f4, label %four, label %false
four:
  %rem4ok = icmp uge i64 %rem, 4
  br i1 %rem4ok, label %chk4, label %false
chk4:
  %k1 = add i64 %i, 1
  %p1d = getelementptr i8, ptr %d, i64 %k1
  %b1d = load i8, ptr %p1d
  %k2 = add i64 %i, 2
  %p2b = getelementptr i8, ptr %d, i64 %k2
  %b2b = load i8, ptr %p2b
  %k3 = add i64 %i, 3
  %p3 = getelementptr i8, ptr %d, i64 %k3
  %b3 = load i8, ptr %p3
  %c4a = and i8 %b1d, -64
  %b1dcont = icmp eq i8 %c4a, -128
  %c4b = and i8 %b2b, -64
  %b2dcont = icmp eq i8 %c4b, -128
  %c4c = and i8 %b3, -64
  %b3cont = icmp eq i8 %c4c, -128
  %cont4a = and i1 %b1dcont, %b2dcont
  %cont4 = and i1 %cont4a, %b3cont
  br i1 %cont4, label %chk4b, label %false
chk4b:
  %is_f0 = icmp eq i8 %b0, -16
  %is_f4 = icmp eq i8 %b0, -12
  %lt_90 = icmp ult i8 %b1d, -112
  %ge_90 = icmp uge i8 %b1d, -112
  %bad_f0 = and i1 %is_f0, %lt_90
  %bad_f4 = and i1 %is_f4, %ge_90
  %bad4 = or i1 %bad_f0, %bad_f4
  br i1 %bad4, label %false, label %ok4
ok1:
  %n1 = add i64 %i, 1
  br label %loop
ok2:
  %n2 = add i64 %i, 2
  br label %loop
ok3:
  %n3 = add i64 %i, 3
  br label %loop
ok4:
  %n4 = add i64 %i, 4
  br label %loop
ok:
  ret i1 true
false:
  ret i1 false
}

"#,
        );
    }
    // 2027-01-02 GL-11c R12：`str_from_utf8` helper——严格校验后返回输入字节的借用视图。
    if need_str_from_utf8 {
        out.push_str(
            r#"define { i1, i8*, i64 } @__man_str_from_utf8(ptr %d, i64 %n) {
entry:
  %valid = call i1 @__man_utf8_valid(ptr %d, i64 %n)
  br i1 %valid, label %ok, label %bad
ok:
  %r0 = insertvalue { i1, i8*, i64 } undef, i1 true, 0
  %r1 = insertvalue { i1, i8*, i64 } %r0, ptr %d, 1
  %r2 = insertvalue { i1, i8*, i64 } %r1, i64 %n, 2
  ret { i1, i8*, i64 } %r2
bad:
  %b0 = insertvalue { i1, i8*, i64 } undef, i1 false, 0
  %b1 = insertvalue { i1, i8*, i64 } %b0, ptr null, 1
  %b2 = insertvalue { i1, i8*, i64 } %b1, i64 0, 2
  ret { i1, i8*, i64 } %b2
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`String::from_utf8` helper——先验 UTF-8；合法则调用
    // `@__man_string_try_from` 复制为 String；无论成功/失败都 free 输入 Vec 缓冲。
    if need_string_from_utf8 {
        out.push_str(
            r#"define { i1, ptr, i64, i64 } @__man_string_from_utf8(ptr %d, i64 %n) {
entry:
  %valid = call i1 @__man_utf8_valid(ptr %d, i64 %n)
  br i1 %valid, label %copy, label %fail
copy:
  %r = call { i1, ptr, i64, i64 } @__man_string_try_from(ptr %d, i64 %n)
  call void @free(ptr %d)
  ret { i1, ptr, i64, i64 } %r
fail:
  call void @free(ptr %d)
  %f0 = insertvalue { i1, ptr, i64, i64 } undef, i1 false, 0
  %f1 = insertvalue { i1, ptr, i64, i64 } %f0, ptr null, 1
  %f2 = insertvalue { i1, ptr, i64, i64 } %f1, i64 0, 2
  %f3 = insertvalue { i1, ptr, i64, i64 } %f2, i64 0, 3
  ret { i1, ptr, i64, i64 } %f3
}

"#,
        );
    }
    // 第 246 轮：`&str` 字典序比较 helper——逐字节无符号比较；不同则 -1/1；全同则比长度；
    // 返回 i32（-1/0/1），调用方再与 0 比较。
    // B5-R22：`string_reverse(s) -> String`——按 UTF-8 码位反转（从尾部回扫；续字节 `(b & 0xC0)==0x80` 跳过，
    // 定位码位首字节后整段 memcpy 到输出；长度=字节数不变；空串 `{null,0,0}`；malloc 失败 panic；不修改 s）。
    if need_str_reverse {
        out.push_str(
            r#"define { ptr, i64, i64 } @__man_str_reverse(ptr %s, i64 %slen) {
entry:
  %zero = icmp eq i64 %slen, 0
  br i1 %zero, label %empty, label %malloc
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
malloc:
  %buf = call ptr @malloc(i64 %slen)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %fail, label %init
init:
  br label %loop
loop:
  %end = phi i64 [ %slen, %init ], [ %p, %next ]
  %out = phi i64 [ 0, %init ], [ %out2, %next ]
  %done = icmp eq i64 %end, 0
  br i1 %done, label %fin, label %body
body:
  %endm1 = sub i64 %end, 1
  br label %scan
scan:
  %p = phi i64 [ %endm1, %body ], [ %pm1, %cont ]
  %bp = getelementptr i8, ptr %s, i64 %p
  %b = load i8, ptr %bp
  %low = and i8 %b, 192
  %iscont = icmp eq i8 %low, 128
  %go = icmp ugt i64 %p, 0
  %both = and i1 %iscont, %go
  br i1 %both, label %cont, label %found
cont:
  %pm1 = sub i64 %p, 1
  br label %scan
found:
  %clen = sub i64 %end, %p
  %src = getelementptr i8, ptr %s, i64 %p
  %dst = getelementptr i8, ptr %buf, i64 %out
  call void @llvm.memcpy.p0.p0.i64(ptr %dst, ptr %src, i64 %clen, i1 false)
  %out2 = add i64 %out, %clen
  br label %next
next:
  br label %loop
fin:
  %r0 = insertvalue { ptr, i64, i64 } { ptr null, i64 0, i64 0 }, ptr %buf, 0
  %r1 = insertvalue { ptr, i64, i64 } %r0, i64 %slen, 1
  %r2 = insertvalue { ptr, i64, i64 } %r1, i64 %slen, 2
  ret { ptr, i64, i64 } %r2
fail:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    // B5-R19：`string_replace(s, from, to) -> String`——先 `@__man_str_find_from` 计出现次数算输出长度，
    // 再 `malloc` + 二次扫描构建（`from` 为空 → 原样 `memcpy` 拷贝；输出长度 0 → `{null,0,0}`；
    // malloc 失败 → panic；不修改 s；字节级替换；from/to 为合法 UTF-8 时结果仍是合法 UTF-8）。
    if need_str_replace {
        out.push_str(
            r#"define i64 @__man_str_find_from(ptr %a, i64 %alen, ptr %b, i64 %blen, i64 %start) {
entry:
  %bzero = icmp eq i64 %blen, 0
  br i1 %bzero, label %ret_start, label %init
ret_start:
  ret i64 %start
init:
  %lim0 = sub i64 %alen, %blen
  %limok = icmp uge i64 %alen, %blen
  br i1 %limok, label %loop, label %miss
loop:
  %i = phi i64 [ %start, %init ], [ %inext, %next ]
  %iok = icmp ule i64 %i, %lim0
  br i1 %iok, label %chk, label %miss
chk:
  br label %kloop
kloop:
  %k = phi i64 [ 0, %chk ], [ %k1, %knext ]
  %kdone = icmp uge i64 %k, %blen
  br i1 %kdone, label %found, label %kbody
kbody:
  %ik = add i64 %i, %k
  %ap = getelementptr i8, ptr %a, i64 %ik
  %bp = getelementptr i8, ptr %b, i64 %k
  %ab = load i8, ptr %ap
  %bb = load i8, ptr %bp
  %eqb = icmp eq i8 %ab, %bb
  br i1 %eqb, label %knext, label %next
knext:
  %k1 = add i64 %k, 1
  br label %kloop
next:
  %inext = add i64 %i, 1
  br label %loop
found:
  ret i64 %i
miss:
  ret i64 -1
}

define { ptr, i64, i64 } @__man_str_replace(ptr %s, i64 %slen, ptr %f, i64 %flen, ptr %t, i64 %tlen) {
entry:
  %fzero = icmp eq i64 %flen, 0
  br i1 %fzero, label %copy_all, label %count
count:
  br label %cloop
cloop:
  %ci = phi i64 [ 0, %count ], [ %npos, %cnext ]
  %cc = phi i64 [ 0, %count ], [ %cc1, %cnext ]
  %pos = call i64 @__man_str_find_from(ptr %s, i64 %slen, ptr %f, i64 %flen, i64 %ci)
  %neg = icmp slt i64 %pos, 0
  br i1 %neg, label %computed, label %cnext
cnext:
  %cc1 = add i64 %cc, 1
  %npos = add i64 %pos, %flen
  br label %cloop
computed:
  %removed = mul i64 %cc, %flen
  %added = mul i64 %cc, %tlen
  %tmp = sub i64 %slen, %removed
  %outlen = add i64 %tmp, %added
  br label %alloc
copy_all:
  br label %alloc
alloc:
  %olen = phi i64 [ %outlen, %computed ], [ %slen, %copy_all ]
  %zero = icmp eq i64 %olen, 0
  br i1 %zero, label %empty, label %malloc
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
malloc:
  %buf = call ptr @malloc(i64 %olen)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %fail, label %build
build:
  br i1 %fzero, label %copy_plain, label %bloop_init
copy_plain:
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %s, i64 %slen, i1 false)
  br label %done
bloop_init:
  br label %bloop
bloop:
  %bi = phi i64 [ 0, %bloop_init ], [ %bi_next, %bnext ]
  %bo = phi i64 [ 0, %bloop_init ], [ %bo_next, %bnext ]
  %bpos = call i64 @__man_str_find_from(ptr %s, i64 %slen, ptr %f, i64 %flen, i64 %bi)
  %bneg = icmp slt i64 %bpos, 0
  br i1 %bneg, label %tail, label %bskip
bskip:
  %seg = sub i64 %bpos, %bi
  %segnz = icmp ne i64 %seg, 0
  br i1 %segnz, label %bseg, label %bseg_skip
bseg:
  %sd = getelementptr i8, ptr %s, i64 %bi
  %dd = getelementptr i8, ptr %buf, i64 %bo
  call void @llvm.memmove.p0.p0.i64(ptr %dd, ptr %sd, i64 %seg, i1 false)
  br label %bseg_skip
bseg_skip:
  %bo_mid = add i64 %bo, %seg
  %taddr = getelementptr i8, ptr %buf, i64 %bo_mid
  call void @llvm.memmove.p0.p0.i64(ptr %taddr, ptr %t, i64 %tlen, i1 false)
  %bo_next = add i64 %bo_mid, %tlen
  %bi_next = add i64 %bpos, %flen
  br label %bnext
bnext:
  br label %bloop
tail:
  %tseg = sub i64 %slen, %bi
  %tsegnz = icmp ne i64 %tseg, 0
  br i1 %tsegnz, label %tbody, label %done
tbody:
  %tsd = getelementptr i8, ptr %s, i64 %bi
  %tdd = getelementptr i8, ptr %buf, i64 %bo
  call void @llvm.memmove.p0.p0.i64(ptr %tdd, ptr %tsd, i64 %tseg, i1 false)
  br label %done
done:
  %r0 = insertvalue { ptr, i64, i64 } { ptr null, i64 0, i64 0 }, ptr %buf, 0
  %r1 = insertvalue { ptr, i64, i64 } %r0, i64 %olen, 1
  %r2 = insertvalue { ptr, i64, i64 } %r1, i64 %olen, 2
  ret { ptr, i64, i64 } %r2
fail:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    if need_str_cmp {
        out.push_str(
            "define i32 @__man_str_cmp(ptr %a, i64 %alen, ptr %b, i64 %blen) {\n\
         entry:\n\
         \x20 %min0 = icmp ult i64 %alen, %blen\n\
         \x20 %min = select i1 %min0, i64 %alen, i64 %blen\n\
         \x20 br label %loop\n\
         loop:\n\
         \x20 %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n\
         \x20 %done = icmp uge i64 %i, %min\n\
         \x20 br i1 %done, label %len, label %body\n\
         body:\n\
         \x20 %ap = getelementptr i8, ptr %a, i64 %i\n\
         \x20 %av = load i8, ptr %ap\n\
         \x20 %bp = getelementptr i8, ptr %b, i64 %i\n\
         \x20 %bv = load i8, ptr %bp\n\
         \x20 %diff = icmp ne i8 %av, %bv\n\
         \x20 br i1 %diff, label %cmp, label %next\n\
         next:\n\
         \x20 %inext = add i64 %i, 1\n\
         \x20 br label %loop\n\
         cmp:\n\
         \x20 %lt = icmp ult i8 %av, %bv\n\
         \x20 %r = select i1 %lt, i32 -1, i32 1\n\
         \x20 ret i32 %r\n\
         len:\n\
         \x20 %al = icmp ult i64 %alen, %blen\n\
         \x20 %ag = icmp ugt i64 %alen, %blen\n\
         \x20 %r1 = select i1 %al, i32 -1, i32 0\n\
         \x20 %r2 = select i1 %ag, i32 1, i32 %r1\n\
         \x20 ret i32 %r2\n\
         }\n\n",
        );
    }
    if need_push {
        out.push_str(
            "define void @__man_string_push_str(ptr %s, ptr %data, i64 %add) {\n\
         entry:\n\
         \x20 %lenp = getelementptr i8, ptr %s, i64 8\n\
         \x20 %capp = getelementptr i8, ptr %s, i64 16\n\
         \x20 %len = load i64, ptr %lenp\n\
         \x20 %cap = load i64, ptr %capp\n\
         \x20 %total = add i64 %len, %add\n\
         \x20 %need = icmp ugt i64 %total, %cap\n\
         \x20 br i1 %need, label %grow, label %copy_in\n\
         grow:\n\
         \x20 %cand = mul i64 %cap, 2\n\
         \x20 %c1 = icmp ult i64 %cand, 4\n\
         \x20 %c2 = select i1 %c1, i64 4, i64 %cand\n\
         \x20 %c3 = icmp ult i64 %c2, %total\n\
         \x20 %newcap = select i1 %c3, i64 %total, i64 %c2\n\
         \x20 %buf = call ptr @malloc(i64 %newcap)\n\
         \x20 %isnull = icmp eq ptr %buf, null\n\
         \x20 br i1 %isnull, label %oom, label %grow_ok\n\
         oom:\n\
         \x20 call void @l.panic() noreturn\n\
         \x20 unreachable\n\
         grow_ok:\n\
         \x20 %oldp = load ptr, ptr %s\n\
         \x20 call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %len, i1 false)\n\
         \x20 call void @free(ptr %oldp)\n\
         \x20 store ptr %buf, ptr %s\n\
         \x20 store i64 %newcap, ptr %capp\n\
         \x20 br label %copy_in\n\
         copy_in:\n\
         \x20 %datap = load ptr, ptr %s\n\
         \x20 %dst = getelementptr i8, ptr %datap, i64 %len\n\
         \x20 call void @llvm.memcpy.p0.p0.i64(ptr %dst, ptr %data, i64 %add, i1 false)\n\
         \x20 %newlen = add i64 %len, %add\n\
         \x20 store i64 %newlen, ptr %lenp\n\
         \x20 ret void\n\
         }\n\n",
        );
    }
    // 第 252 轮：`string_reserve(s, additional)`——保证 `cap >= len + additional`；`len+add` 溢出
    // panic；容量不足时倍增（最小 4）malloc+memcpy+free，失败 panic；容量够则不分配。
    if need_str_reserve {
        out.push_str(
            r#"define void @__man_string_reserve(ptr %s, i64 %add) {
entry:
  %lenp = getelementptr i8, ptr %s, i64 8
  %capp = getelementptr i8, ptr %s, i64 16
  %len = load i64, ptr %lenp
  %max = xor i64 %len, -1
  %ovf = icmp ugt i64 %add, %max
  br i1 %ovf, label %trap, label %ok
trap:
  call void @l.panic() noreturn
  unreachable
ok:
  %need = add i64 %len, %add
  %cap = load i64, ptr %capp
  br label %loop
loop:
  %cur = phi i64 [ %cap, %ok ], [ %nc, %grow ]
  %enough = icmp uge i64 %cur, %need
  br i1 %enough, label %done, label %grow
grow:
  %half = icmp ugt i64 %cur, 9223372036854775807
  %c2 = mul i64 %cur, 2
  %c2s = select i1 %half, i64 %need, i64 %c2
  %use_c2 = icmp ugt i64 %c2s, %need
  %tgt = select i1 %use_c2, i64 %c2s, i64 %need
  %small = icmp ult i64 %tgt, 4
  %nc = select i1 %small, i64 4, i64 %tgt
  br label %loop
done:
  %same = icmp eq i64 %cur, %cap
  br i1 %same, label %ret, label %realloc
realloc:
  %buf = call ptr @malloc(i64 %cur)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %bail, label %copy
copy:
  %oldp = load ptr, ptr %s
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %len, i1 false)
  call void @free(ptr %oldp)
  store ptr %buf, ptr %s
  store i64 %cur, ptr %capp
  br label %ret
ret:
  ret void
bail:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    // 第 252 轮：`string_try_reserve(s, additional) -> bool`——像 reserve 但**不 panic**：
    // `len+add` 溢出 / malloc 失败 → 返回 false（String 内容与容量不变）；成功/已够 → true。
    if need_str_try_reserve {
        out.push_str(
            r#"define i1 @__man_string_try_reserve(ptr %s, i64 %add) {
entry:
  %lenp = getelementptr i8, ptr %s, i64 8
  %capp = getelementptr i8, ptr %s, i64 16
  %len = load i64, ptr %lenp
  %max = xor i64 %len, -1
  %ovf = icmp ugt i64 %add, %max
  br i1 %ovf, label %fail, label %ok
ok:
  %need = add i64 %len, %add
  %cap = load i64, ptr %capp
  %enough = icmp uge i64 %cap, %need
  br i1 %enough, label %succ, label %grow
grow:
  %half = icmp ugt i64 %cap, 9223372036854775807
  %c2 = mul i64 %cap, 2
  %c2s = select i1 %half, i64 %need, i64 %c2
  %use_c2 = icmp ugt i64 %c2s, %need
  %tgt = select i1 %use_c2, i64 %c2s, i64 %need
  %small = icmp ult i64 %tgt, 4
  %newcap = select i1 %small, i64 4, i64 %tgt
  %buf = call ptr @malloc(i64 %newcap)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %fail, label %copy
copy:
  %oldp = load ptr, ptr %s
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %len, i1 false)
  call void @free(ptr %oldp)
  store ptr %buf, ptr %s
  store i64 %newcap, ptr %capp
  br label %succ
succ:
  ret i1 true
fail:
  ret i1 false
}

"#,
        );
    }
    // 第 253 轮：`string_push_char(s, ch)`——把 Unicode 码点编码成 UTF-8（1..4 字节）写进栈缓冲，
    // 再调 `@__man_string_push_str` 追加（增长/OOM 语义与 push_str 一致）。
    if need_push_char {
        out.push_str(
            r#"define void @__man_string_push_char(ptr %s, i32 %cp) {
entry:
  %buf = alloca [4 x i8], align 1
  %c1 = icmp ule i32 %cp, 127
  br i1 %c1, label %enc1, label %chk2
enc1:
  %b0 = trunc i32 %cp to i8
  store i8 %b0, ptr %buf
  call void @__man_string_push_str(ptr %s, ptr %buf, i64 1)
  ret void
chk2:
  %c2 = icmp ule i32 %cp, 2047
  br i1 %c2, label %enc2, label %chk3
enc2:
  %cp2 = and i32 %cp, 63
  %b21 = trunc i32 %cp2 to i8
  %o21 = or i8 %b21, -128
  %p21 = getelementptr i8, ptr %buf, i64 1
  store i8 %o21, ptr %p21
  %shr2 = lshr i32 %cp, 6
  %h2 = and i32 %shr2, 31
  %b20 = trunc i32 %h2 to i8
  %o20 = or i8 %b20, -64
  store i8 %o20, ptr %buf
  call void @__man_string_push_str(ptr %s, ptr %buf, i64 2)
  ret void
chk3:
  %c3 = icmp ule i32 %cp, 65535
  br i1 %c3, label %enc3, label %enc4
enc3:
  %cp3 = and i32 %cp, 63
  %b32 = trunc i32 %cp3 to i8
  %o32 = or i8 %b32, -128
  %p32 = getelementptr i8, ptr %buf, i64 2
  store i8 %o32, ptr %p32
  %shr3 = lshr i32 %cp, 6
  %m3 = and i32 %shr3, 63
  %b31 = trunc i32 %m3 to i8
  %o31 = or i8 %b31, -128
  %p31 = getelementptr i8, ptr %buf, i64 1
  store i8 %o31, ptr %p31
  %shr3b = lshr i32 %cp, 12
  %h3 = and i32 %shr3b, 15
  %b30 = trunc i32 %h3 to i8
  %o30 = or i8 %b30, -32
  store i8 %o30, ptr %buf
  call void @__man_string_push_str(ptr %s, ptr %buf, i64 3)
  ret void
enc4:
  %cp4 = and i32 %cp, 63
  %b43 = trunc i32 %cp4 to i8
  %o43 = or i8 %b43, -128
  %p43 = getelementptr i8, ptr %buf, i64 3
  store i8 %o43, ptr %p43
  %shr4 = lshr i32 %cp, 6
  %m4 = and i32 %shr4, 63
  %b42 = trunc i32 %m4 to i8
  %o42 = or i8 %b42, -128
  %p42 = getelementptr i8, ptr %buf, i64 2
  store i8 %o42, ptr %p42
  %shr4b = lshr i32 %cp, 12
  %m4b = and i32 %shr4b, 63
  %b41 = trunc i32 %m4b to i8
  %o41 = or i8 %b41, -128
  %p41 = getelementptr i8, ptr %buf, i64 1
  store i8 %o41, ptr %p41
  %shr4c = lshr i32 %cp, 18
  %h4 = and i32 %shr4c, 7
  %b40 = trunc i32 %h4 to i8
  %o40 = or i8 %b40, -16
  store i8 %o40, ptr %buf
  call void @__man_string_push_str(ptr %s, ptr %buf, i64 4)
  ret void
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`string_try_push_char(s, ch) -> bool`——编码 UTF-8 到栈缓冲，
    // 尝试 `try_reserve(len, n)`；预留失败返回 false 且 String 不变；成功写字节并更新 len。
    if need_try_push_char {
        out.push_str(
            r#"define i1 @__man_string_try_push_char(ptr %s, i32 %cp) {
entry:
  %buf = alloca [4 x i8], align 1
  %c1 = icmp ule i32 %cp, 127
  br i1 %c1, label %enc1, label %chk2
enc1:
  %b0 = trunc i32 %cp to i8
  store i8 %b0, ptr %buf
  br label %reserve
chk2:
  %c2 = icmp ule i32 %cp, 2047
  br i1 %c2, label %enc2, label %chk3
enc2:
  %cp2 = and i32 %cp, 63
  %b21 = trunc i32 %cp2 to i8
  %o21 = or i8 %b21, -128
  %p21 = getelementptr i8, ptr %buf, i64 1
  store i8 %o21, ptr %p21
  %shr2 = lshr i32 %cp, 6
  %h2 = and i32 %shr2, 31
  %b20 = trunc i32 %h2 to i8
  %o20 = or i8 %b20, -64
  store i8 %o20, ptr %buf
  br label %reserve
chk3:
  %c3 = icmp ule i32 %cp, 65535
  br i1 %c3, label %enc3, label %enc4
enc3:
  %cp3 = and i32 %cp, 63
  %b32 = trunc i32 %cp3 to i8
  %o32 = or i8 %b32, -128
  %p32 = getelementptr i8, ptr %buf, i64 2
  store i8 %o32, ptr %p32
  %shr3 = lshr i32 %cp, 6
  %m3 = and i32 %shr3, 63
  %b31 = trunc i32 %m3 to i8
  %o31 = or i8 %b31, -128
  %p31 = getelementptr i8, ptr %buf, i64 1
  store i8 %o31, ptr %p31
  %shr3b = lshr i32 %cp, 12
  %h3 = and i32 %shr3b, 15
  %b30 = trunc i32 %h3 to i8
  %o30 = or i8 %b30, -32
  store i8 %o30, ptr %buf
  br label %reserve
enc4:
  %cp4 = and i32 %cp, 63
  %b43 = trunc i32 %cp4 to i8
  %o43 = or i8 %b43, -128
  %p43 = getelementptr i8, ptr %buf, i64 3
  store i8 %o43, ptr %p43
  %shr4 = lshr i32 %cp, 6
  %m4 = and i32 %shr4, 63
  %b42 = trunc i32 %m4 to i8
  %o42 = or i8 %b42, -128
  %p42 = getelementptr i8, ptr %buf, i64 2
  store i8 %o42, ptr %p42
  %shr4b = lshr i32 %cp, 12
  %m4b = and i32 %shr4b, 63
  %b41 = trunc i32 %m4b to i8
  %o41 = or i8 %b41, -128
  %p41 = getelementptr i8, ptr %buf, i64 1
  store i8 %o41, ptr %p41
  %shr4c = lshr i32 %cp, 18
  %h4 = and i32 %shr4c, 7
  %b40 = trunc i32 %h4 to i8
  %o40 = or i8 %b40, -16
  store i8 %o40, ptr %buf
  br label %reserve
reserve:
  %n = phi i64 [ 1, %enc1 ], [ 2, %enc2 ], [ 3, %enc3 ], [ 4, %enc4 ]
  %ok = call i1 @__man_string_try_reserve(ptr %s, i64 %n)
  br i1 %ok, label %store, label %fail
store:
  %p0 = load ptr, ptr %s
  %lenp = getelementptr i8, ptr %s, i64 8
  %len1 = load i64, ptr %lenp
  %dst = getelementptr i8, ptr %p0, i64 %len1
  call void @llvm.memcpy.p0.p0.i64(ptr %dst, ptr %buf, i64 %n, i1 false)
  %newlen = add i64 %len1, %n
  store i64 %newlen, ptr %lenp
  ret i1 true
fail:
  ret i1 false
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`string_try_push_str(s, data, add) -> bool`——可失败追加字节串；
    // 记录源是否位于旧缓冲（重叠时预留后按偏移重算源地址）；失败返回 false 且 String 不变。
    if need_try_push_str {
        out.push_str(
            r#"define i1 @__man_string_try_push_str(ptr %s, ptr %data, i64 %add) {
entry:
  %oldp = load ptr, ptr %s
  %lenp = getelementptr i8, ptr %s, i64 8
  %oldlen = load i64, ptr %lenp
  %end = getelementptr i8, ptr %oldp, i64 %oldlen
  %ge = icmp uge ptr %data, %oldp
  %lt = icmp ult ptr %data, %end
  %inside = and i1 %ge, %lt
  %oldi = ptrtoint ptr %oldp to i64
  %datai = ptrtoint ptr %data to i64
  %off = sub i64 %datai, %oldi
  %ok = call i1 @__man_string_try_reserve(ptr %s, i64 %add)
  br i1 %ok, label %store, label %fail
store:
  %newp = load ptr, ptr %s
  %srcin = getelementptr i8, ptr %newp, i64 %off
  %src = select i1 %inside, ptr %srcin, ptr %data
  %len1 = load i64, ptr %lenp
  %dst = getelementptr i8, ptr %newp, i64 %len1
  call void @llvm.memcpy.p0.p0.i64(ptr %dst, ptr %src, i64 %add, i1 false)
  %newlen = add i64 %len1, %add
  store i64 %newlen, ptr %lenp
  ret i1 true
fail:
  ret i1 false
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`string_with_capacity(n) -> String` 的 helper——
    // n==0 返回空串（不分配）；否则 malloc(n) 失败 panic，成功返回 {ptr, 0, n}。
    if need_string_with_capacity {
        out.push_str(
            r#"define { i8*, i64, i64 } @__man_string_with_capacity(i64 %n) {
entry:
  %zero = icmp eq i64 %n, 0
  br i1 %zero, label %empty, label %alloc
empty:
  ret { i8*, i64, i64 } zeroinitializer
alloc:
  %buf = call ptr @malloc(i64 %n)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %bail, label %ok
ok:
  %v0 = insertvalue { i8*, i64, i64 } zeroinitializer, ptr %buf, 0
  %v1 = insertvalue { i8*, i64, i64 } %v0, i64 %n, 2
  ret { i8*, i64, i64 } %v1
bail:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`string_try_with_capacity(n) -> Option<String>` 的 helper——
    // 返回 `{ i1 ok, ptr, i64 len, i64 cap }`；n==0 返回空串（不分配）；malloc 失败 ok=false。
    if need_try_with_capacity {
        out.push_str(
            r#"define { i1, ptr, i64, i64 } @__man_string_try_with_capacity(i64 %n) {
entry:
  %iszero = icmp eq i64 %n, 0
  br i1 %iszero, label %empty, label %alloc
empty:
  %e0 = insertvalue { i1, ptr, i64, i64 } undef, i1 true, 0
  %e1 = insertvalue { i1, ptr, i64, i64 } %e0, ptr null, 1
  %e2 = insertvalue { i1, ptr, i64, i64 } %e1, i64 0, 2
  %e3 = insertvalue { i1, ptr, i64, i64 } %e2, i64 0, 3
  ret { i1, ptr, i64, i64 } %e3
alloc:
  %p = call ptr @malloc(i64 %n)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %fail, label %ok
ok:
  %s0 = insertvalue { i1, ptr, i64, i64 } undef, i1 true, 0
  %s1 = insertvalue { i1, ptr, i64, i64 } %s0, ptr %p, 1
  %s2 = insertvalue { i1, ptr, i64, i64 } %s1, i64 0, 2
  %s3 = insertvalue { i1, ptr, i64, i64 } %s2, i64 %n, 3
  ret { i1, ptr, i64, i64 } %s3
fail:
  %f0 = insertvalue { i1, ptr, i64, i64 } undef, i1 false, 0
  %f1 = insertvalue { i1, ptr, i64, i64 } %f0, ptr null, 1
  %f2 = insertvalue { i1, ptr, i64, i64 } %f1, i64 0, 2
  %f3 = insertvalue { i1, ptr, i64, i64 } %f2, i64 0, 3
  ret { i1, ptr, i64, i64 } %f3
}

"#,
        );
    }
    // 2027-01-01 GL-04f：`@` 插值 `char`——把 Unicode 码点编码进调用方 4 字节缓冲，返回 UTF-8 字节数
    // （1..4）；`print`/`format` 走 `__man_string_push_str[_pad]`，`format_into`/`kprint` 走 `__man_fmt_str_pad`/`__man_fmt_copy`。
    if need_char_fmt {
        out.push_str(
            r#"define i64 @__man_char_utf8(ptr %buf, i32 %cp) {
entry:
  %c1 = icmp ule i32 %cp, 127
  br i1 %c1, label %enc1, label %chk2
enc1:
  %b0 = trunc i32 %cp to i8
  store i8 %b0, ptr %buf
  ret i64 1
chk2:
  %c2 = icmp ule i32 %cp, 2047
  br i1 %c2, label %enc2, label %chk3
enc2:
  %cp2 = and i32 %cp, 63
  %b21 = trunc i32 %cp2 to i8
  %o21 = or i8 %b21, -128
  %p21 = getelementptr i8, ptr %buf, i64 1
  store i8 %o21, ptr %p21
  %shr2 = lshr i32 %cp, 6
  %h2 = and i32 %shr2, 31
  %b20 = trunc i32 %h2 to i8
  %o20 = or i8 %b20, -64
  store i8 %o20, ptr %buf
  ret i64 2
chk3:
  %c3 = icmp ule i32 %cp, 65535
  br i1 %c3, label %enc3, label %enc4
enc3:
  %cp3 = and i32 %cp, 63
  %b32 = trunc i32 %cp3 to i8
  %o32 = or i8 %b32, -128
  %p32 = getelementptr i8, ptr %buf, i64 2
  store i8 %o32, ptr %p32
  %shr3 = lshr i32 %cp, 6
  %m3 = and i32 %shr3, 63
  %b31 = trunc i32 %m3 to i8
  %o31 = or i8 %b31, -128
  %p31 = getelementptr i8, ptr %buf, i64 1
  store i8 %o31, ptr %p31
  %shr3b = lshr i32 %cp, 12
  %h3 = and i32 %shr3b, 15
  %b30 = trunc i32 %h3 to i8
  %o30 = or i8 %b30, -32
  store i8 %o30, ptr %buf
  ret i64 3
enc4:
  %cp4 = and i32 %cp, 63
  %b43 = trunc i32 %cp4 to i8
  %o43 = or i8 %b43, -128
  %p43 = getelementptr i8, ptr %buf, i64 3
  store i8 %o43, ptr %p43
  %shr4 = lshr i32 %cp, 6
  %m4 = and i32 %shr4, 63
  %b42 = trunc i32 %m4 to i8
  %o42 = or i8 %b42, -128
  %p42 = getelementptr i8, ptr %buf, i64 2
  store i8 %o42, ptr %p42
  %shr4b = lshr i32 %cp, 12
  %m4b = and i32 %shr4b, 63
  %b41 = trunc i32 %m4b to i8
  %o41 = or i8 %b41, -128
  %p41 = getelementptr i8, ptr %buf, i64 1
  store i8 %o41, ptr %p41
  %shr4c = lshr i32 %cp, 18
  %h4 = and i32 %shr4c, 7
  %b40 = trunc i32 %h4 to i8
  %o40 = or i8 %b40, -16
  store i8 %o40, ptr %buf
  ret i64 4
}

"#,
        );
    }
    // 2027-01-02 GL-11c/GL-08：`string_try_truncate(s, new_len) -> bool`——越界/非字符边界返回
    // false 且 String 不变；成功改 len 返回 true；不分配、不 panic。
    if need_try_truncate {
        out.push_str(
            r#"define i1 @__man_string_try_truncate(ptr %s, i64 %n) {
entry:
  %lenp = getelementptr i8, ptr %s, i64 8
  %len = load i64, ptr %lenp
  %over = icmp ugt i64 %n, %len
  br i1 %over, label %fail, label %chk
chk:
  %same = icmp eq i64 %n, %len
  br i1 %same, label %ok, label %bound
bound:
  %datap = load ptr, ptr %s
  %bp = getelementptr i8, ptr %datap, i64 %n
  %b = load i8, ptr %bp
  %cont = and i8 %b, -64
  %bad = icmp eq i8 %cont, -128
  br i1 %bad, label %fail, label %ok
ok:
  store i64 %n, ptr %lenp
  ret i1 true
fail:
  ret i1 false
}

"#,
        );
    }
    // 第 253 轮：`string_truncate(s, new_len)`——`new_len > len` 或 `new_len < len` 且该字节是
    // UTF-8 续字节（`0b10xxxxxx`）→ panic；否则 `len = new_len`（不分配）。
    if need_truncate {
        out.push_str(
            r#"define void @__man_string_truncate(ptr %s, i64 %n) {
entry:
  %lenp = getelementptr i8, ptr %s, i64 8
  %len = load i64, ptr %lenp
  %over = icmp ugt i64 %n, %len
  br i1 %over, label %trap, label %chk
chk:
  %same = icmp eq i64 %n, %len
  br i1 %same, label %ret, label %bound
bound:
  %datap = load ptr, ptr %s
  %bp = getelementptr i8, ptr %datap, i64 %n
  %b = load i8, ptr %bp
  %cont = and i8 %b, -64
  %bad = icmp eq i8 %cont, -128
  br i1 %bad, label %trap, label %set
set:
  store i64 %n, ptr %lenp
  br label %ret
ret:
  ret void
trap:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    // 第 253 轮：`string_shrink_to_fit(s)`——`cap > len` 时：`len == 0` 释放缓冲（ptr=null, cap=0）；
    // 否则 malloc(len)+memcpy+free 并 `cap = len`（失败 panic）；`cap <= len` 不动。
    if need_shrink {
        out.push_str(
            r#"define void @__man_string_shrink(ptr %s) {
entry:
  %lenp = getelementptr i8, ptr %s, i64 8
  %capp = getelementptr i8, ptr %s, i64 16
  %len = load i64, ptr %lenp
  %cap = load i64, ptr %capp
  %need = icmp ugt i64 %cap, %len
  br i1 %need, label %shrink, label %ret
shrink:
  %zero = icmp eq i64 %len, 0
  br i1 %zero, label %empty, label %alloc
empty:
  %oldp0 = load ptr, ptr %s
  call void @free(ptr %oldp0)
  store ptr null, ptr %s
  store i64 0, ptr %capp
  br label %ret
alloc:
  %buf = call ptr @malloc(i64 %len)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %bail, label %copy
copy:
  %oldp = load ptr, ptr %s
  call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %len, i1 false)
  call void @free(ptr %oldp)
  store ptr %buf, ptr %s
  store i64 %len, ptr %capp
  br label %ret
ret:
  ret void
bail:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    // 第 257 轮：`string_pop(s) -> char`（移除并返回最后一个 UTF-8 字符；空串 panic；
    // 从末尾回扫找字符起始字节，再按首字节解码码位；只改 len、不分配）。
    if need_pop {
        out.push_str(
            r#"define i32 @__man_string_pop(ptr %s) {
entry:
  %lenp = getelementptr i8, ptr %s, i64 8
  %len = load i64, ptr %lenp
  %empty = icmp eq i64 %len, 0
  br i1 %empty, label %trap, label %ok
ok:
  %datap = load ptr, ptr %s
  %last = sub i64 %len, 1
  br label %scan
scan:
  %i = phi i64 [ %last, %ok ], [ %im1, %cont_prev ]
  %bp = getelementptr i8, ptr %datap, i64 %i
  %b = load i8, ptr %bp
  %cont = and i8 %b, -64
  %iscont = icmp eq i8 %cont, -128
  br i1 %iscont, label %prev, label %found
prev:
  %atzero = icmp eq i64 %i, 0
  br i1 %atzero, label %trap, label %cont_prev
cont_prev:
  %im1 = sub i64 %i, 1
  br label %scan
found:
  store i64 %i, ptr %lenp
  %u0 = zext i8 %b to i32
  %lt80 = icmp ult i32 %u0, 128
  br i1 %lt80, label %ret1, label %chk2
ret1:
  ret i32 %u0
chk2:
  %ltE0 = icmp ult i32 %u0, 224
  br i1 %ltE0, label %dec2, label %chk3
dec2:
  %p21 = add i64 %i, 1
  %q21 = getelementptr i8, ptr %datap, i64 %p21
  %b21 = load i8, ptr %q21
  %z21 = zext i8 %b21 to i32
  %c2a = and i32 %u0, 31
  %c2b = shl i32 %c2a, 6
  %c2c = and i32 %z21, 63
  %cp2 = or i32 %c2b, %c2c
  ret i32 %cp2
chk3:
  %ltF0 = icmp ult i32 %u0, 240
  br i1 %ltF0, label %dec3, label %dec4
dec3:
  %p31 = add i64 %i, 1
  %q31 = getelementptr i8, ptr %datap, i64 %p31
  %b31 = load i8, ptr %q31
  %z31 = zext i8 %b31 to i32
  %p32 = add i64 %i, 2
  %q32 = getelementptr i8, ptr %datap, i64 %p32
  %b32 = load i8, ptr %q32
  %z32 = zext i8 %b32 to i32
  %c3a = and i32 %u0, 15
  %c3b = shl i32 %c3a, 12
  %c3c = and i32 %z31, 63
  %c3d = shl i32 %c3c, 6
  %c3e = and i32 %z32, 63
  %cp3a = or i32 %c3b, %c3d
  %cp3 = or i32 %cp3a, %c3e
  ret i32 %cp3
dec4:
  %p41 = add i64 %i, 1
  %q41 = getelementptr i8, ptr %datap, i64 %p41
  %b41 = load i8, ptr %q41
  %z41 = zext i8 %b41 to i32
  %p42 = add i64 %i, 2
  %q42 = getelementptr i8, ptr %datap, i64 %p42
  %b42 = load i8, ptr %q42
  %z42 = zext i8 %b42 to i32
  %p43 = add i64 %i, 3
  %q43 = getelementptr i8, ptr %datap, i64 %p43
  %b43 = load i8, ptr %q43
  %z43 = zext i8 %b43 to i32
  %c4a = and i32 %u0, 7
  %c4b = shl i32 %c4a, 18
  %c4c = and i32 %z41, 63
  %c4d = shl i32 %c4c, 12
  %c4e = and i32 %z42, 63
  %c4f = shl i32 %c4e, 6
  %c4g = and i32 %z43, 63
  %cp4a = or i32 %c4b, %c4d
  %cp4b = or i32 %cp4a, %c4f
  %cp4 = or i32 %cp4b, %c4g
  ret i32 %cp4
trap:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    // 第 257 轮：`string_remove(s, byte_idx) -> char`（移除 idx 起一个字符；`
    // idx >= len` 或 idx 落在续字节 → panic；memmove 左移尾部；只改 len、不分配）。
    if need_remove || need_insert || need_str_replace {
        out.push_str("declare void @llvm.memmove.p0.p0.i64(ptr, ptr, i64, i1)\n");
    }
    if need_remove {
        out.push_str(
            r#"define i32 @__man_string_remove(ptr %s, i64 %idx) {
entry:
  %lenp = getelementptr i8, ptr %s, i64 8
  %len = load i64, ptr %lenp
  %oob = icmp uge i64 %idx, %len
  br i1 %oob, label %trap, label %chk
chk:
  %datap = load ptr, ptr %s
  %bp = getelementptr i8, ptr %datap, i64 %idx
  %b = load i8, ptr %bp
  %cont = and i8 %b, -64
  %iscont = icmp eq i8 %cont, -128
  br i1 %iscont, label %trap, label %decode
decode:
  %u0 = zext i8 %b to i32
  %lt80 = icmp ult i32 %u0, 128
  br i1 %lt80, label %d1, label %dchk2
d1:
  br label %decoded
dchk2:
  %ltE0 = icmp ult i32 %u0, 224
  br i1 %ltE0, label %d2, label %dchk3
d2:
  %p21 = add i64 %idx, 1
  %q21 = getelementptr i8, ptr %datap, i64 %p21
  %b21 = load i8, ptr %q21
  %z21 = zext i8 %b21 to i32
  %c2a = and i32 %u0, 31
  %c2b = shl i32 %c2a, 6
  %c2c = and i32 %z21, 63
  %cp2 = or i32 %c2b, %c2c
  br label %decoded
dchk3:
  %ltF0 = icmp ult i32 %u0, 240
  br i1 %ltF0, label %d3, label %d4
d3:
  %p31 = add i64 %idx, 1
  %q31 = getelementptr i8, ptr %datap, i64 %p31
  %b31 = load i8, ptr %q31
  %z31 = zext i8 %b31 to i32
  %p32 = add i64 %idx, 2
  %q32 = getelementptr i8, ptr %datap, i64 %p32
  %b32 = load i8, ptr %q32
  %z32 = zext i8 %b32 to i32
  %c3a = and i32 %u0, 15
  %c3b = shl i32 %c3a, 12
  %c3c = and i32 %z31, 63
  %c3d = shl i32 %c3c, 6
  %c3e = and i32 %z32, 63
  %cp3a = or i32 %c3b, %c3d
  %cp3 = or i32 %cp3a, %c3e
  br label %decoded
d4:
  %p41 = add i64 %idx, 1
  %q41 = getelementptr i8, ptr %datap, i64 %p41
  %b41 = load i8, ptr %q41
  %z41 = zext i8 %b41 to i32
  %p42 = add i64 %idx, 2
  %q42 = getelementptr i8, ptr %datap, i64 %p42
  %b42 = load i8, ptr %q42
  %z42 = zext i8 %b42 to i32
  %p43 = add i64 %idx, 3
  %q43 = getelementptr i8, ptr %datap, i64 %p43
  %b43 = load i8, ptr %q43
  %z43 = zext i8 %b43 to i32
  %c4a = and i32 %u0, 7
  %c4b = shl i32 %c4a, 18
  %c4c = and i32 %z41, 63
  %c4d = shl i32 %c4c, 12
  %c4e = and i32 %z42, 63
  %c4f = shl i32 %c4e, 6
  %c4g = and i32 %z43, 63
  %cp4a = or i32 %c4b, %c4d
  %cp4b = or i32 %cp4a, %c4f
  %cp4 = or i32 %cp4b, %c4g
  br label %decoded
decoded:
  %n = phi i64 [ 1, %d1 ], [ 2, %d2 ], [ 3, %d3 ], [ 4, %d4 ]
  %cp = phi i32 [ %u0, %d1 ], [ %cp2, %d2 ], [ %cp3, %d3 ], [ %cp4, %d4 ]
  %srcidx = add i64 %idx, %n
  %srchead = getelementptr i8, ptr %datap, i64 %srcidx
  %dsthead = getelementptr i8, ptr %datap, i64 %idx
  %cnt = sub i64 %len, %srcidx
  call void @llvm.memmove.p0.p0.i64(ptr %dsthead, ptr %srchead, i64 %cnt, i1 false)
  %newlen = sub i64 %len, %n
  store i64 %newlen, ptr %lenp
  ret i32 %cp
trap:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    // 第 257 轮：`string_insert(s, byte_idx, ch)`（在 idx 处插入一个 UTF-8 字符；
    // `idx > len` 或 idx 落在续字节 → panic；编码进栈缓冲 → reserve 增长 → memmove 右移 → 写字节）。
    if need_insert {
        out.push_str(
            r#"define void @__man_string_insert(ptr %s, i64 %idx, i32 %cp) {
entry:
  %lenp = getelementptr i8, ptr %s, i64 8
  %len = load i64, ptr %lenp
  %oob = icmp ugt i64 %idx, %len
  br i1 %oob, label %trap, label %chk
chk:
  %atend = icmp eq i64 %idx, %len
  br i1 %atend, label %encode, label %chkbyte
chkbyte:
  %datap0 = load ptr, ptr %s
  %bp = getelementptr i8, ptr %datap0, i64 %idx
  %b0 = load i8, ptr %bp
  %cont = and i8 %b0, -64
  %iscont = icmp eq i8 %cont, -128
  br i1 %iscont, label %trap, label %encode
encode:
  %buf = alloca [4 x i8], align 1
  %lt80 = icmp ult i32 %cp, 128
  br i1 %lt80, label %e1, label %echk2
e1:
  %t1 = trunc i32 %cp to i8
  store i8 %t1, ptr %buf
  br label %encoded
echk2:
  %ltE0 = icmp ult i32 %cp, 2048
  br i1 %ltE0, label %e2, label %echk3
e2:
  %l2 = and i32 %cp, 63
  %l2b = trunc i32 %l2 to i8
  %l2o = or i8 %l2b, -128
  %bp2 = getelementptr i8, ptr %buf, i64 1
  store i8 %l2o, ptr %bp2
  %h2 = lshr i32 %cp, 6
  %h2a = and i32 %h2, 31
  %h2b = trunc i32 %h2a to i8
  %h2o = or i8 %h2b, -64
  store i8 %h2o, ptr %buf
  br label %encoded
echk3:
  %ltF0 = icmp ult i32 %cp, 65536
  br i1 %ltF0, label %e3, label %e4
e3:
  %l3 = and i32 %cp, 63
  %l3b = trunc i32 %l3 to i8
  %l3o = or i8 %l3b, -128
  %bp32 = getelementptr i8, ptr %buf, i64 2
  store i8 %l3o, ptr %bp32
  %m3 = lshr i32 %cp, 6
  %m3a = and i32 %m3, 63
  %m3b = trunc i32 %m3a to i8
  %m3o = or i8 %m3b, -128
  %bp31 = getelementptr i8, ptr %buf, i64 1
  store i8 %m3o, ptr %bp31
  %h3 = lshr i32 %cp, 12
  %h3a = and i32 %h3, 15
  %h3b = trunc i32 %h3a to i8
  %h3o = or i8 %h3b, -32
  store i8 %h3o, ptr %buf
  br label %encoded
e4:
  %l4 = and i32 %cp, 63
  %l4b = trunc i32 %l4 to i8
  %l4o = or i8 %l4b, -128
  %bp43 = getelementptr i8, ptr %buf, i64 3
  store i8 %l4o, ptr %bp43
  %m4 = lshr i32 %cp, 6
  %m4a = and i32 %m4, 63
  %m4b = trunc i32 %m4a to i8
  %m4o = or i8 %m4b, -128
  %bp42 = getelementptr i8, ptr %buf, i64 2
  store i8 %m4o, ptr %bp42
  %m4b2 = lshr i32 %cp, 12
  %m4b2a = and i32 %m4b2, 63
  %m4b2b = trunc i32 %m4b2a to i8
  %m4b2o = or i8 %m4b2b, -128
  %bp41 = getelementptr i8, ptr %buf, i64 1
  store i8 %m4b2o, ptr %bp41
  %h4 = lshr i32 %cp, 18
  %h4a = and i32 %h4, 7
  %h4b = trunc i32 %h4a to i8
  %h4o = or i8 %h4b, -16
  store i8 %h4o, ptr %buf
  br label %encoded
encoded:
  %n = phi i64 [ 1, %e1 ], [ 2, %e2 ], [ 3, %e3 ], [ 4, %e4 ]
  call void @__man_string_reserve(ptr %s, i64 %n)
  %datap = load ptr, ptr %s
  %srchead = getelementptr i8, ptr %datap, i64 %idx
  %dsti = add i64 %idx, %n
  %dsthead = getelementptr i8, ptr %datap, i64 %dsti
  %cnt = sub i64 %len, %idx
  call void @llvm.memmove.p0.p0.i64(ptr %dsthead, ptr %srchead, i64 %cnt, i1 false)
  br label %copy
copy:
  %k = phi i64 [ 0, %encoded ], [ %knext, %copybody ]
  %done = icmp uge i64 %k, %n
  br i1 %done, label %finish, label %copybody
copybody:
  %sp = getelementptr i8, ptr %buf, i64 %k
  %sb = load i8, ptr %sp
  %dpos = add i64 %idx, %k
  %dp = getelementptr i8, ptr %datap, i64 %dpos
  store i8 %sb, ptr %dp
  %knext = add i64 %k, 1
  br label %copy
finish:
  %newlen = add i64 %len, %n
  store i64 %newlen, ptr %lenp
  ret void
trap:
  call void @l.panic() noreturn
  unreachable
}

"#,
        );
    }
    if need_assert_seq {
        emit_assert_seq_helper(types.target().freestanding, out);
    }
}
/// 第 297 轮（A2）：`assert_eq`/`assert_ne` 的标量元素数组/切片/Vec 断言 helper。
///
/// `@__man_assert_seq(ptr aptr, i64 alen, ptr bptr, i64 blen, i64 esz, i32 kind, i1 want_eq,
///                    ptr msg, i64 msglen, i1 has_msg, i1 do_print) -> i1`
/// - 返回 `pass`：`want_eq` 时 = 全等；否则 = 不全等。不 move/不写操作数。
/// - host（`!freestanding`）：失败时打印
///   - assert_eq 长度不同：`assert_eq 失败: [msg; ]left.len() = A, right.len() = B\n`
///   - assert_eq 首差：`assert_eq 失败: [msg; ]left[i] = A, right[i] = B\n`
///   - assert_ne 全等：`assert_ne 失败: [msg; ]left.len() = N, all elements equal\n`
///   - `kind`：0=signed int / 1=unsigned int / 2=bool / 3=char（char 按码位十进制，同标量断言）；
///     `esz` 元素字节宽 1/2/4/8。
/// - freestanding：只比较不打印（不引 print/fmt helper）。
fn emit_assert_seq_helper(freestanding: bool, out: &mut String) {
    let eq_hdr = "assert_eq 失败: ";
    let ne_hdr = "assert_ne 失败: ";
    let ll = "left.len() = ";
    let lr = ", right.len() = ";
    let ae = ", all elements equal\n";
    let il = "left[";
    let im = "] = ";
    let ir = ", right[";
    let semi = "; ";
    let nl = "\n";
    if !freestanding {
        for (name, text) in [
            ("eqh", eq_hdr),
            ("neh", ne_hdr),
            ("ll", ll),
            ("lr", lr),
            ("ae", ae),
            ("il", il),
            ("im", im),
            ("ir", ir),
            ("semi", semi),
            ("nl", nl),
        ] {
            out.push_str(&format!(
                "@.man.as.{name} = private unnamed_addr constant [{} x i8] c\"{}\"\n",
                text.len(),
                llvm_c_string(text)
            ));
        }
        out.push('\n');
        let tmpl = r#"define internal void @__man_as_pval(i64 %v, i32 %kind) {
entry:
  %isb = icmp eq i32 %kind, 2
  br i1 %isb, label %bool, label %num
bool:
  %b = icmp ne i64 %v, 0
  %bp = select i1 %b, ptr @.man.true.i, ptr @.man.false.i
  %bl = select i1 %b, i64 4, i64 5
  call void @__man_print_str(ptr %bp, i64 %bl)
  ret void
num:
  %buf = alloca [32 x i8], align 4
  %iss = icmp eq i32 %kind, 0
  br i1 %iss, label %sgn, label %usg
sgn:
  %ns = call i64 @__man_fmt_i64(ptr %buf, i64 32, i64 0, i64 %v)
  call void @__man_print_str(ptr %buf, i64 %ns)
  ret void
usg:
  %nu = call i64 @__man_fmt_u64(ptr %buf, i64 32, i64 0, i64 %v)
  call void @__man_print_str(ptr %buf, i64 %nu)
  ret void
}

define internal i64 @__man_as_ext(i64 %raw, i64 %esz, i32 %kind) {
entry:
  %iss = icmp eq i32 %kind, 0
  br i1 %iss, label %sgn, label %z
sgn:
  switch i64 %esz, label %s8 [ i64 1, label %s1 i64 2, label %s2 i64 4, label %s4 ]
s1:
  %t1 = trunc i64 %raw to i8
  %e1 = sext i8 %t1 to i64
  ret i64 %e1
s2:
  %t2 = trunc i64 %raw to i16
  %e2 = sext i16 %t2 to i64
  ret i64 %e2
s4:
  %t4 = trunc i64 %raw to i32
  %e4 = sext i32 %t4 to i64
  ret i64 %e4
s8:
  ret i64 %raw
z:
  ret i64 %raw
}

define internal void @__man_as_pmsg(ptr %msg, i64 %msglen, i1 %has_msg, i1 %is_ne) {
entry:
  %hp = select i1 %is_ne, ptr @.man.as.neh, ptr @.man.as.eqh
  %hl = select i1 %is_ne, i64 @L_NEH@, i64 @L_EQH@
  call void @__man_print_str(ptr %hp, i64 %hl)
  br i1 %has_msg, label %m, label %done
m:
  call void @__man_print_str(ptr %msg, i64 %msglen)
  call void @__man_print_str(ptr @.man.as.semi, i64 2)
  br label %done
done:
  ret void
}

define i1 @__man_assert_seq(ptr %aptr, i64 %alen, ptr %bptr, i64 %blen, i64 %esz, i32 %kind, i1 %want_eq, ptr %msg, i64 %msglen, i1 %has_msg, i1 %do_print) {
entry:
  %same_len = icmp eq i64 %alen, %blen
  br i1 %same_len, label %loop_init, label %neq
loop_init:
  br label %loop
loop:
  %i = phi i64 [ 0, %loop_init ], [ %i1, %next ]
  %done = icmp uge i64 %i, %alen
  br i1 %done, label %alleq, label %body
body:
  %off = mul i64 %i, %esz
  %ap = getelementptr i8, ptr %aptr, i64 %off
  %bp = getelementptr i8, ptr %bptr, i64 %off
  switch i64 %esz, label %ld8 [ i64 1, label %ld1 i64 2, label %ld2 i64 4, label %ld4 ]
ld1:
  %a1 = load i8, ptr %ap, align 1
  %a1x = zext i8 %a1 to i64
  %b1 = load i8, ptr %bp, align 1
  %b1x = zext i8 %b1 to i64
  br label %cmp
ld2:
  %a2 = load i16, ptr %ap, align 1
  %a2x = zext i16 %a2 to i64
  %b2 = load i16, ptr %bp, align 1
  %b2x = zext i16 %b2 to i64
  br label %cmp
ld4:
  %a4 = load i32, ptr %ap, align 1
  %a4x = zext i32 %a4 to i64
  %b4 = load i32, ptr %bp, align 1
  %b4x = zext i32 %b4 to i64
  br label %cmp
ld8:
  %a8 = load i64, ptr %ap, align 1
  %b8 = load i64, ptr %bp, align 1
  br label %cmp
cmp:
  %av = phi i64 [ %a1x, %ld1 ], [ %a2x, %ld2 ], [ %a4x, %ld4 ], [ %a8, %ld8 ]
  %bv = phi i64 [ %b1x, %ld1 ], [ %b2x, %ld2 ], [ %b4x, %ld4 ], [ %b8, %ld8 ]
  %eqb = icmp eq i64 %av, %bv
  br i1 %eqb, label %next, label %diff
next:
  %i1 = add i64 %i, 1
  br label %loop
diff:
  br i1 %want_eq, label %diff_fail, label %ret_true
diff_fail:
  br i1 %do_print, label %diff_pr, label %ret_false
diff_pr:
  call void @__man_as_pmsg(ptr %msg, i64 %msglen, i1 %has_msg, i1 false)
  call void @__man_print_str(ptr @.man.as.il, i64 @L_IL@)
  call void @__man_as_pval(i64 %i, i32 1)
  call void @__man_print_str(ptr @.man.as.im, i64 @L_IM@)
  %avs = call i64 @__man_as_ext(i64 %av, i64 %esz, i32 %kind)
  call void @__man_as_pval(i64 %avs, i32 %kind)
  call void @__man_print_str(ptr @.man.as.ir, i64 @L_IR@)
  call void @__man_as_pval(i64 %i, i32 1)
  call void @__man_print_str(ptr @.man.as.im, i64 @L_IM@)
  %bvs = call i64 @__man_as_ext(i64 %bv, i64 %esz, i32 %kind)
  call void @__man_as_pval(i64 %bvs, i32 %kind)
  call void @__man_print_str(ptr @.man.as.nl, i64 1)
  br label %ret_false
ret_false:
  ret i1 false
alleq:
  br i1 %want_eq, label %ret_true, label %ne_fail
ne_fail:
  br i1 %do_print, label %ne_pr, label %ret_false2
ne_pr:
  call void @__man_as_pmsg(ptr %msg, i64 %msglen, i1 %has_msg, i1 true)
  call void @__man_print_str(ptr @.man.as.ll, i64 @L_LL@)
  call void @__man_as_pval(i64 %alen, i32 1)
  call void @__man_print_str(ptr @.man.as.ae, i64 @L_AE@)
  br label %ret_false2
ret_false2:
  ret i1 false
neq:
  br i1 %want_eq, label %len_fail, label %ret_true
len_fail:
  br i1 %do_print, label %len_pr, label %ret_false3
len_pr:
  call void @__man_as_pmsg(ptr %msg, i64 %msglen, i1 %has_msg, i1 false)
  call void @__man_print_str(ptr @.man.as.ll, i64 @L_LL@)
  call void @__man_as_pval(i64 %alen, i32 1)
  call void @__man_print_str(ptr @.man.as.lr, i64 @L_LR@)
  call void @__man_as_pval(i64 %blen, i32 1)
  call void @__man_print_str(ptr @.man.as.nl, i64 1)
  br label %ret_false3
ret_false3:
  ret i1 false
ret_true:
  ret i1 true
}

"#;
        let text = tmpl
            .replace("@L_EQH@", &eq_hdr.len().to_string())
            .replace("@L_NEH@", &ne_hdr.len().to_string())
            .replace("@L_LL@", &ll.len().to_string())
            .replace("@L_LR@", &lr.len().to_string())
            .replace("@L_AE@", &ae.len().to_string())
            .replace("@L_IL@", &il.len().to_string())
            .replace("@L_IM@", &im.len().to_string())
            .replace("@L_IR@", &ir.len().to_string());
        out.push_str(&text);
    } else {
        let tmpl = r#"define i1 @__man_assert_seq(ptr %aptr, i64 %alen, ptr %bptr, i64 %blen, i64 %esz, i32 %kind, i1 %want_eq, ptr %msg, i64 %msglen, i1 %has_msg, i1 %do_print) {
entry:
  %same_len = icmp eq i64 %alen, %blen
  br i1 %same_len, label %loop_init, label %neq
loop_init:
  br label %loop
loop:
  %i = phi i64 [ 0, %loop_init ], [ %i1, %next ]
  %done = icmp uge i64 %i, %alen
  br i1 %done, label %alleq, label %body
body:
  %off = mul i64 %i, %esz
  %ap = getelementptr i8, ptr %aptr, i64 %off
  %bp = getelementptr i8, ptr %bptr, i64 %off
  switch i64 %esz, label %ld8 [ i64 1, label %ld1 i64 2, label %ld2 i64 4, label %ld4 ]
ld1:
  %a1 = load i8, ptr %ap, align 1
  %a1x = zext i8 %a1 to i64
  %b1 = load i8, ptr %bp, align 1
  %b1x = zext i8 %b1 to i64
  br label %cmp
ld2:
  %a2 = load i16, ptr %ap, align 1
  %a2x = zext i16 %a2 to i64
  %b2 = load i16, ptr %bp, align 1
  %b2x = zext i16 %b2 to i64
  br label %cmp
ld4:
  %a4 = load i32, ptr %ap, align 1
  %a4x = zext i32 %a4 to i64
  %b4 = load i32, ptr %bp, align 1
  %b4x = zext i32 %b4 to i64
  br label %cmp
ld8:
  %a8 = load i64, ptr %ap, align 1
  %b8 = load i64, ptr %bp, align 1
  br label %cmp
cmp:
  %av = phi i64 [ %a1x, %ld1 ], [ %a2x, %ld2 ], [ %a4x, %ld4 ], [ %a8, %ld8 ]
  %bv = phi i64 [ %b1x, %ld1 ], [ %b2x, %ld2 ], [ %b4x, %ld4 ], [ %b8, %ld8 ]
  %eqb = icmp eq i64 %av, %bv
  br i1 %eqb, label %next, label %diff
next:
  %i1 = add i64 %i, 1
  br label %loop
diff:
  %p = xor i1 %want_eq, true
  ret i1 %p
alleq:
  ret i1 %want_eq
neq:
  %p2 = xor i1 %want_eq, true
  ret i1 %p2
}

"#;
        out.push_str(tmpl);
    }
}

// ----------------------------------------------------------------------
// GL-04a：Drop glue
// ----------------------------------------------------------------------

/// 某个类型析构 glue 的符号名（按 `TyId` 去重；模块内 `internal`）。
fn drop_symbol(ty: TyId) -> String {
    format!("__man_drop_{}", ty.0)
}

/// 2027-01-02 OQ-U-09：元素类型是否需要墓碑有效性位图（= 非「可复制」元素：不是 Copy，
/// 也不是全字段可复制的数组/元组/结构体/枚举；CriticalSection 例外）。与 checker 的
/// `element_copyable` 互逆：只有这类元素能被 `v[i]` 移出并留下墓碑。
#[allow(dead_code)]
fn elem_tombstone(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 16 {
        return true;
    }
    if types.data(ty).is_copy(types) {
        return false;
    }
    match types.data(ty) {
        TyData::Array { elem, .. } => elem_tombstone(types, *elem, depth + 1),
        TyData::Tuple(items) => items.iter().any(|t| elem_tombstone(types, *t, depth + 1)),
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|def| {
                def.name != l_types::CRITICAL_SECTION_TYPE
                    && def
                        .fields
                        .iter()
                        .any(|f| elem_tombstone(types, f.ty, depth + 1))
            })
            .unwrap_or(true),
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|def| {
                def.variants.iter().any(|v| {
                    v.fields
                        .iter()
                        .any(|t| elem_tombstone(types, *t, depth + 1))
                })
            })
            .unwrap_or(true),
        _ => true,
    }
}

/// 从 place 的基址类型沿投影算出目标类型（MIR 投影自带类型，不需 layout 反推）。
fn drop_place_ty(f: &l_mir::MirFn, place: &l_mir::Place) -> Option<TyId> {
    let mut ty = f.locals.get(place.local.0 as usize)?.ty;
    for p in &place.projections {
        ty = match p {
            l_mir::Projection::Field { ty, .. } => *ty,
            l_mir::Projection::Index { elem, .. } => *elem,
            l_mir::Projection::Deref { ty } => *ty,
        };
    }
    Some(ty)
}

/// 收集所有 `Statement::Drop` 需要的 glue 类型（递归到 Vec/Array/Tuple/Struct 的元素）。
/// GL-04c M1（B14-R17）：类型是否（递归）含内部可变的 SpinLock/Once —— 这样的 static 必须发 `global`（可写数据段）。
fn type_has_interior_mut(types: &TypeTable, ty: TyId) -> bool {
    match types.data(ty) {
        TyData::SpinLock(_) | TyData::Once(_) => true,
        TyData::Array { elem, .. } => type_has_interior_mut(types, *elem),
        TyData::Tuple(items) => items.iter().any(|t| type_has_interior_mut(types, *t)),
        TyData::Struct(id) => types.struct_def(*id).is_some_and(|def| {
            def.fields
                .iter()
                .any(|f| type_has_interior_mut(types, f.ty))
        }),
        TyData::Enum(id) => types.enum_def(*id).is_some_and(|def| {
            def.variants
                .iter()
                .any(|v| v.fields.iter().any(|t| type_has_interior_mut(types, *t)))
        }),
        TyData::Box(inner) => type_has_interior_mut(types, *inner),
        _ => false,
    }
}

fn collect_drop_types(mir: &l_mir::Mir, types: &TypeTable) -> std::collections::BTreeSet<u32> {
    use std::collections::BTreeSet;
    let mut need: BTreeSet<u32> = BTreeSet::new();
    let mut stack: Vec<TyId> = Vec::new();
    for f in &mir.fns {
        for b in &f.blocks {
            for st in &b.stmts {
                if let l_mir::Statement::Drop { place } = st {
                    if let Some(t) = drop_place_ty(f, place) {
                        stack.push(t);
                    }
                }
                // 第 225 轮：`vec_set` 对非 Copy 元素要先析构旧值再存入新值，
                // 因此即使没有显式 Drop（例如元素最后被 vec_pop 取走），也要生成元素 drop helper。
                // 第 226 轮：`vec_clear`/`vec_free` 也会逐个析构 owned 元素。
                if let l_mir::Statement::Assign {
                    value:
                        l_mir::Rvalue::VecSet { elem, .. }
                        | l_mir::Rvalue::VecClear { elem, .. }
                        | l_mir::Rvalue::VecFree { elem, .. }
                        | l_mir::Rvalue::VecDrain { elem, .. }
                        | l_mir::Rvalue::VecTruncate { elem, .. },
                    ..
                } = st
                {
                    stack.push(*elem);
                }
            }
        }
    }
    while let Some(t) = stack.pop() {
        if !types.data(t).needs_drop(types) {
            continue;
        }
        if !need.insert(t.0) {
            continue;
        }
        match types.data(t) {
            TyData::Vec(elem) => stack.push(*elem),
            // GL-11c R26：Box<T> 元素若需要析构（String/Vec/Box/含堆聚合），要先析构元素再 free 外壳
            TyData::Box(elem) => {
                if types.data(*elem).needs_drop(types) {
                    stack.push(*elem);
                }
            }
            TyData::Array { elem, .. } => stack.push(*elem),
            TyData::Tuple(items) => stack.extend(items.iter().copied()),
            TyData::Struct(id) => {
                if let Some(def) = types.struct_def(*id) {
                    stack.extend(def.fields.iter().map(|f| f.ty));
                }
            }
            // GAP-03 R31：含堆载荷的 enum —— 各变体 payload 字段需要各自 drop helper
            TyData::Enum(eid) => {
                if let Some(def) = types.enum_def(*eid) {
                    for v in &def.variants {
                        stack.extend(v.fields.iter().copied());
                    }
                }
            }
            // GAP-03 新批 R5：捕获闭包 env 里的 owned 值需要各自 drop glue（闭包 glue 只析构 env）
            TyData::Closure { env, .. } => stack.push(*env),
            _ => {}
        }
    }
    need
}

/// 生成所有需要析构类型的 `@__man_drop_<tyid>(ptr)`。
///
/// 顺序：先元素后容器不重要（LLVM 允许前向引用定义）。字段/元素按**逆声明序**析构（D68-R7）。
fn emit_drop_helpers(mir: &l_mir::Mir, types: &TypeTable, out: &mut String) {
    let need = collect_drop_types(mir, types);
    let psz = types.target().pointer_bytes();
    // 2027-01-02 GL-04a（D68-R8）：用户 `impl Drop` 的方法符号（先调用户析构、再析构字段）。
    let fn_names: std::collections::HashSet<&str> =
        mir.fns.iter().map(|f| f.name.as_str()).collect();
    for id in need {
        let ty = TyId(id);
        let sym = drop_symbol(ty);
        out.push_str(&format!("define void @{sym}(ptr %p) {{\nentry:\n"));
        match types.data(ty) {
            TyData::String => {
                out.push_str("  %d = load ptr, ptr %p\n  call void @free(ptr %d)\n  ret void\n");
            }
            // GL-11c R25/R26：Box<T> 析构 = 取出堆指针 →（元素需要则先析构元素）→ free 外壳
            TyData::Box(elem) => {
                out.push_str("  %d = load ptr, ptr %p\n");
                if types.data(*elem).needs_drop(types) {
                    out.push_str(&format!("  call void @{}(ptr %d)\n", drop_symbol(*elem)));
                }
                out.push_str("  call void @free(ptr %d)\n  ret void\n");
            }
            TyData::Vec(elem) => {
                let elem_layout = types.layout_of(*elem);
                let elem_needs = types.data(*elem).needs_drop(types);
                out.push_str("  %pp = load ptr, ptr %p\n");
                out.push_str(&format!(
                    "  %lp = getelementptr i8, ptr %p, i64 {psz}\n  %len = load i64, ptr %lp\n"
                ));
                if elem_needs {
                    let elem_sym = drop_symbol(*elem);
                    out.push_str(&format!(
                        "  %cp = getelementptr i8, ptr %p, i64 16\n  %cap = load i64, ptr %cp\n  %boff = mul i64 %cap, {stride}\n  %bp0 = getelementptr i8, ptr %pp, i64 %boff\n  br label %loop\nloop:\n  %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n  %cond = icmp ult i64 %i, %len\n  br i1 %cond, label %body, label %done\nbody:\n  %byte = lshr i64 %i, 3\n  %bp = getelementptr i8, ptr %bp0, i64 %byte\n  %b = load i8, ptr %bp\n  %bit = and i64 %i, 7\n  %bit8 = trunc i64 %bit to i8\n  %sh = lshr i8 %b, %bit8\n  %one = and i8 %sh, 1\n  %alive = icmp ne i8 %one, 0\n  br i1 %alive, label %drop, label %next\ndrop:\n  %off = mul i64 %i, {stride}\n  %ep = getelementptr i8, ptr %pp, i64 %off\n  call void @{elem_sym}(ptr %ep)\n  br label %next\nnext:\n  %inext = add i64 %i, 1\n  br label %loop\ndone:\n",
                        stride = elem_layout.size.max(1)
                    ));
                }
                // 元素不需要析构：直接落到 free（**不能** `br label %done`——
                // 上面没有生成 `done:`，那是无定义标签）。
                out.push_str("  call void @free(ptr %pp)\n  ret void\n");
            }
            // GL-11c R36：HashMap 析构 = free 表缓冲（第一刀 V 仅 i64，无元素析构）。
            TyData::HashMap { .. } => {
                out.push_str("  %pp = load ptr, ptr %p\n  call void @free(ptr %pp)\n  ret void\n");
            }
            TyData::Array { elem, len } => {
                let elem_layout = types.layout_of(*elem);
                if types.data(*elem).needs_drop(types) {
                    let elem_sym = drop_symbol(*elem);
                    for i in 0..*len {
                        out.push_str(&format!(
                            "  %ep{i} = getelementptr i8, ptr %p, i64 {off}\n  call void @{elem_sym}(ptr %ep{i})\n",
                            off = elem_layout.size * i
                        ));
                    }
                }
                out.push_str("  ret void\n");
            }
            // GAP-03 新批 R5：闭包值 = { code: ptr, env: tuple }；析构只处理 env 字段（code 是函数指针，
            // 无可析构资源）。env 里 owned 捕获按 tuple 字段析构（逆序；String/Vec/Box/聚合递归）。
            TyData::Closure { env, .. } => {
                if types.data(*env).needs_drop(types) {
                    let off = types.field_offset(ty, 1).unwrap_or(psz);
                    out.push_str(&format!(
                        "  %ep = getelementptr i8, ptr %p, i64 {off}\n  call void @{}(ptr %ep)\n",
                        drop_symbol(*env)
                    ));
                }
                out.push_str("  ret void\n");
            }
            TyData::Tuple(items) => {
                for (i, item) in items.iter().enumerate().rev() {
                    if types.data(*item).needs_drop(types) {
                        if let Some(off) = types.field_offset(ty, i) {
                            out.push_str(&format!(
                                "  %fp{i} = getelementptr i8, ptr %p, i64 {off}\n  call void @{}(ptr %fp{i})\n",
                                drop_symbol(*item)
                            ));
                        }
                    }
                }
                out.push_str("  ret void\n");
            }
            TyData::Struct(sid) => {
                if let Some(def) = types.struct_def(*sid) {
                    if def.name == "std::fs::File" {
                        // GL-08/GL-11i（2027-01-02）：File RAII 自动关闭；handle==0（显式关闭后）
                        // 是空操作，避免二次 fclose。
                        out.push_str(
                            "  %h = load i64, ptr %p\n  %z = icmp eq i64 %h, 0\n  br i1 %z, label %done, label %close\nclose:\n  %r = call i1 @__man_std_fs_close_file(i64 %h)\n  br label %done\ndone:\n",
                        );
                    } else if def.name == "std::sync::MutexGuard" {
                        // GL-11c R13：MutexGuard RAII——离开作用域释放互斥量；句柄 0 时解锁助手安全失败。
                        out.push_str(
                            "  %h = load i64, ptr %p\n  %r = call i1 @__man_std_mutex_unlock(i64 %h)\n",
                        );
                    } else {
                        let user_drop = format!("impl_Drop_{}_drop", def.name);
                        if fn_names.contains(user_drop.as_str()) {
                            out.push_str(&format!("  call void @l.{user_drop}(ptr %p)\n"));
                        }
                        // 23 章 SYN-2（第 150 轮）：`CriticalSection` 令牌析构 = 恢复先前 IF
                        // （`push flags; popfq`，不是无条件 `sti`；嵌套安全）。
                        if def.name == l_types::CRITICAL_SECTION_TYPE {
                            out.push_str(
                                "  %f = load i64, ptr %p\n  call void asm sideeffect \"pushq $0; popfq\", \"r,~{memory}\"(i64 %f)\n",
                            );
                        } else {
                            for (i, field) in def.fields.iter().enumerate().rev() {
                                if types.data(field.ty).needs_drop(types) {
                                    if let Some(off) = types.field_offset(ty, i) {
                                        out.push_str(&format!(
                                            "  %fp{i} = getelementptr i8, ptr %p, i64 {off}\n  call void @{}(ptr %fp{i})\n",
                                            drop_symbol(field.ty)
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                out.push_str("  ret void\n");
            }
            // GAP-03 R31：含堆载荷 enum 的析构 = 读 tag → 只析构**当前变体**的 owned payload 字段
            // （逆声明序），其余变体跳到 done。纯数据变体无 drop；tag 固定偏移 0 / i32。
            TyData::Enum(eid) => {
                let mut wrote_switch = false;
                if let Some(def) = types.enum_def(*eid) {
                    let user_drop = format!("impl_Drop_{}_drop", def.name);
                    if fn_names.contains(user_drop.as_str()) {
                        out.push_str(&format!("  call void @l.{user_drop}(ptr %p)\n"));
                    }
                    let mut targets = Vec::new();
                    for (vi, v) in def.variants.iter().enumerate() {
                        if v.fields.iter().any(|t| types.data(*t).needs_drop(types)) {
                            targets.push(format!("i32 {vi}, label %v{vi}"));
                        }
                    }
                    if !targets.is_empty() {
                        wrote_switch = true;
                        out.push_str("  %tag = load i32, ptr %p, align 4\n");
                        out.push_str(&format!(
                            "  switch i32 %tag, label %done [ {} ]\n",
                            targets.join(" ")
                        ));
                        for (vi, v) in def.variants.iter().enumerate() {
                            if !v.fields.iter().any(|t| types.data(*t).needs_drop(types)) {
                                continue;
                            }
                            out.push_str(&format!("v{vi}:\n"));
                            for (fi, field_ty) in v.fields.iter().enumerate().rev() {
                                if types.data(*field_ty).needs_drop(types) {
                                    if let Some(off) = types.enum_payload_field_offset(ty, vi, fi) {
                                        out.push_str(&format!(
                                            "  %ef{vi}_{fi} = getelementptr i8, ptr %p, i64 {off}\n  call void @{}(ptr %ef{vi}_{fi})\n",
                                            drop_symbol(*field_ty)
                                        ));
                                    }
                                }
                            }
                            out.push_str("  br label %done\n");
                        }
                        out.push_str("done:\n");
                    }
                }
                let _ = wrote_switch;
                out.push_str("  ret void\n");
            }
            // OQ-U-10（R34）：Cap 作用域退出（Drop glue）自动撤销——读句柄 → revoke（已失效 no-op）。
            // 这是"任务/作用域退出自动撤销其持有 Cap"的当前载体（无任务原语前）。
            TyData::Cap(_) => {
                out.push_str(
                    "  %ch = load i64, ptr %p\n  call void @__man_cap_revoke(i64 %ch)\n  ret void\n",
                );
            }
            // GL-04c M1：SpinGuard<T> drop = release store 到锁字（guard 值 = 锁地址 ptr）
            TyData::SpinGuard(_) => {
                out.push_str(
                    "  %g = load ptr, ptr %p\n  store atomic i32 0, ptr %g release, align 4\n  ret void\n",
                );
            }
            _ => {
                out.push_str("  ret void\n");
            }
        }
        out.push_str("}\n\n");
    }
}

/// GL-11c 主线 R36（2026-12-19）：`HashMap<i64, i64>` 第一刀运行时（开放寻址线性探测）。
///
/// 布局：`HashMap` 值 = `{ ptr, len, cap }`（24B）；表项 24B：`key@0`、`value@8`、`state@16`
/// （0=空、1=使用、2=墓碑）。`cap` 是 2 的幂（0 或 ≥8）；负载因子 ≤ 3/4 时扩容（倍增）。
/// 键/值仅 `i64`（哈希 = `h ^ (h>>33)` 混合；相等 = `i64` 相等）——其他键值/迭代/Entry 后续轮。
/// `hashmap_get` 缺键 → `call @l.panic` = **有定义失败**（不静默返回 0）；`contains`/`remove` 不 panic。
/// 仅在使用 HashMap 时发射（`uses_hashmap`）；`insert` 可能 malloc（`#[no_alloc]`/ISR/CS 拦截）。
fn uses_hashmap(mir: &Mir) -> bool {
    mir.fns.iter().any(|f| {
        f.blocks.iter().any(|b| {
            b.stmts.iter().any(|st| {
                matches!(
                    st,
                    l_mir::Statement::Assign {
                        value: l_mir::Rvalue::HashMapNew { .. }
                            | l_mir::Rvalue::HashMapInsert { .. }
                            | l_mir::Rvalue::HashMapTryInsert { .. }
                            | l_mir::Rvalue::HashMapGet { .. }
                            | l_mir::Rvalue::HashMapContains { .. }
                            | l_mir::Rvalue::HashMapRemove { .. }
                            | l_mir::Rvalue::HashMapLen { .. }
                            | l_mir::Rvalue::HashMapClear { .. }
                            | l_mir::Rvalue::HashMapWithCapacity { .. }
                            | l_mir::Rvalue::HashMapTryWithCapacity { .. }
                            | l_mir::Rvalue::HashMapCapacity { .. }
                            | l_mir::Rvalue::HashMapReserve { .. }
                            | l_mir::Rvalue::HashMapKeys { .. }
                            | l_mir::Rvalue::HashMapValues { .. }
                            | l_mir::Rvalue::HashMapEntries { .. }
                            | l_mir::Rvalue::HashMapGetOrInsert { .. }
                            | l_mir::Rvalue::HashMapShrinkToFit { .. }
                            | l_mir::Rvalue::HashMapTryReserve { .. },
                        ..
                    }
                )
            })
        })
    })
}

fn emit_hashmap_helpers(out: &mut String) {
    // 2027-01-02 GL-11c/GL-08：`hashmap_try_insert(map, key, val) -> i8`——先 try_reserve(1)
    // （失败返回 0 且表不变）；成功后 insert 保证不再扩容（cap*3 >= (len+1)*4）；返回 1。
    out.push_str(
        r#"define internal i8 @__man_hashmap_try_insert(ptr %map, i64 %key, i64 %val) {
entry:
  %ok = call i8 @__man_hashmap_try_reserve(ptr %map, i64 1)
  %isok = icmp ne i8 %ok, 0
  br i1 %isok, label %do, label %fail
do:
  call void @__man_hashmap_insert(ptr %map, i64 %key, i64 %val)
  ret i8 1
fail:
  ret i8 0
}

"#,
    );
    // B5-R15：`hashmap_entries(map) -> Vec<(i64,i64)>`（`{ptr,len,cap=len}`；len==0 不分配；顺序未定义；
    // 只收 state==1 活项（空槽 0/墓碑 2 跳过）；元素 16B：key@0、val@8——与 `Vec<(i64,i64)>` 布局一致）。
    out.push_str(
        r#"
; entries(map) -> Vec<(i64,i64)> {ptr, len, cap=len}；len==0 不分配；顺序未定义（探查序）
define internal { ptr, i64, i64 } @__man_hashmap_entries(ptr %map) {
entry:
  %lenp = getelementptr i8, ptr %map, i64 8
  %len = load i64, ptr %lenp
  %zero = icmp eq i64 %len, 0
  br i1 %zero, label %empty, label %alloc
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
alloc:
  %bytes = mul i64 %len, 16
  %bt = add i64 %len, 7
  %bb = lshr i64 %bt, 3
  %bytes2 = add i64 %bytes, %bb
  %buf = call ptr @malloc(i64 %bytes2)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %fail, label %initbits
initbits:
  %bmp = getelementptr i8, ptr %buf, i64 %bytes
  call void @llvm.memset.p0.i64(ptr %bmp, i8 -1, i64 %bb, i1 false)
  br label %scan
scan:
  %tab = load ptr, ptr %map
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  br label %loop
loop:
  %i = phi i64 [ 0, %scan ], [ %i1, %next ]
  %j = phi i64 [ 0, %scan ], [ %j1, %next ]
  %ic = icmp ult i64 %i, %cap
  br i1 %ic, label %body, label %done
body:
  %off = mul i64 %i, 24
  %p = getelementptr i8, ptr %tab, i64 %off
  %stp = getelementptr i8, ptr %p, i64 16
  %st = load i64, ptr %stp
  %used = icmp eq i64 %st, 1
  br i1 %used, label %store, label %next
store:
  %k = load i64, ptr %p
  %vp = getelementptr i8, ptr %p, i64 8
  %v = load i64, ptr %vp
  %joff = mul i64 %j, 16
  %dst = getelementptr i8, ptr %buf, i64 %joff
  store i64 %k, ptr %dst
  %dstv = getelementptr i8, ptr %dst, i64 8
  store i64 %v, ptr %dstv
  %jnext = add i64 %j, 1
  br label %next
next:
  %j1 = phi i64 [ %j, %body ], [ %jnext, %store ]
  %i1 = add i64 %i, 1
  br label %loop
done:
  %r0 = insertvalue { ptr, i64, i64 } { ptr null, i64 0, i64 0 }, ptr %buf, 0
  %r1 = insertvalue { ptr, i64, i64 } %r0, i64 %len, 1
  %r2 = insertvalue { ptr, i64, i64 } %r1, i64 %len, 2
  ret { ptr, i64, i64 } %r2
fail:
  call void @l.panic() noreturn
  unreachable
}
"#,
    );
    out.push_str(
        r#"
; ---- GL-11c R36：HashMap<i64, i64> 第一刀（开放寻址；表项 24B：key@0 value@8 state@16）----
define internal i64 @__man_hashmap_hash(i64 %key) {
entry:
  %h = mul i64 %key, -7046029254386353131
  %s = lshr i64 %h, 33
  %r = xor i64 %h, %s
  ret i64 %r
}

; find(tab, cap, key) -> 槽下标（找到）或 -1（未找到）；cap > 0
define internal i64 @__man_hashmap_find(ptr %tab, i64 %cap, i64 %key) {
entry:
  %mask = sub i64 %cap, 1
  %h = call i64 @__man_hashmap_hash(i64 %key)
  %i0 = and i64 %h, %mask
  br label %loop
loop:
  %i = phi i64 [ %i0, %entry ], [ %inext, %next ]
  %off = mul i64 %i, 24
  %p = getelementptr i8, ptr %tab, i64 %off
  %stp = getelementptr i8, ptr %p, i64 16
  %st = load i64, ptr %stp
  %empty = icmp eq i64 %st, 0
  br i1 %empty, label %none, label %chk
chk:
  %isused = icmp eq i64 %st, 1
  br i1 %isused, label %cmp, label %next
cmp:
  %k = load i64, ptr %p
  %eq = icmp eq i64 %k, %key
  br i1 %eq, label %found, label %next
found:
  ret i64 %i
none:
  ret i64 -1
next:
  %i1 = add i64 %i, 1
  %inext = and i64 %i1, %mask
  br label %loop
}

; grow(map)：倍增（0→8），malloc 新表、清零 state、重插旧 used 项、free 旧表
define internal void @__man_hashmap_grow(ptr %map) {
entry:
  %oldp = load ptr, ptr %map
  %capp = getelementptr i8, ptr %map, i64 16
  %oldcap = load i64, ptr %capp
  %dbl = mul i64 %oldcap, 2
  %iszero = icmp eq i64 %oldcap, 0
  %newcap0 = select i1 %iszero, i64 8, i64 %dbl
  %maxok = icmp ule i64 %newcap0, 1152921504606846976
  br i1 %maxok, label %alloc, label %fail
alloc:
  %bytes = mul i64 %newcap0, 24
  %newp = call ptr @malloc(i64 %bytes)
  %isnull = icmp eq ptr %newp, null
  br i1 %isnull, label %fail, label %zero
zero:
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %zero ], [ %zi1, %zbody ]
  %zcond = icmp ult i64 %zi, %newcap0
  br i1 %zcond, label %zbody, label %rehash
zbody:
  %zoff = mul i64 %zi, 24
  %zp = getelementptr i8, ptr %newp, i64 %zoff
  %zst = getelementptr i8, ptr %zp, i64 16
  store i64 0, ptr %zst
  %zi1 = add i64 %zi, 1
  br label %zloop
rehash:
  br label %oloop
oloop:
  %oi = phi i64 [ 0, %rehash ], [ %oi1, %onext ]
  %ocond = icmp ult i64 %oi, %oldcap
  br i1 %ocond, label %obody, label %finish
obody:
  %ooff = mul i64 %oi, 24
  %op = getelementptr i8, ptr %oldp, i64 %ooff
  %ostp = getelementptr i8, ptr %op, i64 16
  %ost = load i64, ptr %ostp
  %used = icmp eq i64 %ost, 1
  br i1 %used, label %reinsert, label %onext
reinsert:
  %okey = load i64, ptr %op
  %ovalp = getelementptr i8, ptr %op, i64 8
  %oval = load i64, ptr %ovalp
  %nmask = sub i64 %newcap0, 1
  %nh = call i64 @__man_hashmap_hash(i64 %okey)
  %ni0 = and i64 %nh, %nmask
  br label %ploop
ploop:
  %ni = phi i64 [ %ni0, %reinsert ], [ %ninext, %pnext ]
  %noff = mul i64 %ni, 24
  %np = getelementptr i8, ptr %newp, i64 %noff
  %nstp = getelementptr i8, ptr %np, i64 16
  %nst = load i64, ptr %nstp
  %nempty = icmp eq i64 %nst, 0
  br i1 %nempty, label %place, label %pnext
pnext:
  %ni1 = add i64 %ni, 1
  %ninext = and i64 %ni1, %nmask
  br label %ploop
place:
  store i64 %okey, ptr %np
  %nvalp = getelementptr i8, ptr %np, i64 8
  store i64 %oval, ptr %nvalp
  store i64 1, ptr %nstp
  br label %onext
onext:
  %oi1 = add i64 %oi, 1
  br label %oloop
finish:
  call void @free(ptr %oldp)
  store ptr %newp, ptr %map
  store i64 %newcap0, ptr %capp
  ret void
fail:
  call void @l.panic() noreturn
  unreachable
}

; insert(map, key, val)：已存在则覆盖 value；否则插入空/首个墓碑槽；必要时先 grow
define internal void @__man_hashmap_insert(ptr %map, i64 %key, i64 %val) {
entry:
  %lenp = getelementptr i8, ptr %map, i64 8
  %len = load i64, ptr %lenp
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  %len1 = add i64 %len, 1
  %need4 = mul i64 %len1, 4
  %cap3 = mul i64 %cap, 3
  %need = icmp ugt i64 %need4, %cap3
  %zero = icmp eq i64 %cap, 0
  %grow = or i1 %need, %zero
  br i1 %grow, label %dogrow, label %probe
dogrow:
  call void @__man_hashmap_grow(ptr %map)
  br label %probe
probe:
  %cap2 = load i64, ptr %capp
  %tab = load ptr, ptr %map
  %mask = sub i64 %cap2, 1
  %h = call i64 @__man_hashmap_hash(i64 %key)
  %i0 = and i64 %h, %mask
  br label %loop
loop:
  %i = phi i64 [ %i0, %probe ], [ %inext, %next ]
  %ft = phi i64 [ -1, %probe ], [ %ft2, %next ]
  %off = mul i64 %i, 24
  %p = getelementptr i8, ptr %tab, i64 %off
  %stp = getelementptr i8, ptr %p, i64 16
  %st = load i64, ptr %stp
  %empty = icmp eq i64 %st, 0
  br i1 %empty, label %place, label %notempty
notempty:
  %tomb = icmp eq i64 %st, 2
  br i1 %tomb, label %tombcase, label %cmp
tombcase:
  %ft0 = icmp eq i64 %ft, -1
  %ftn = select i1 %ft0, i64 %i, i64 %ft
  br label %next_ft
cmp:
  %k = load i64, ptr %p
  %eq = icmp eq i64 %k, %key
  br i1 %eq, label %overwrite, label %next_ft
next_ft:
  %ft2 = phi i64 [ %ftn, %tombcase ], [ %ft, %cmp ]
  br label %next
next:
  %i1 = add i64 %i, 1
  %inext = and i64 %i1, %mask
  br label %loop
overwrite:
  %vp = getelementptr i8, ptr %p, i64 8
  store i64 %val, ptr %vp
  ret void
place:
  %hasft = icmp ne i64 %ft, -1
  %slot = select i1 %hasft, i64 %ft, i64 %i
  %off2 = mul i64 %slot, 24
  %p2 = getelementptr i8, ptr %tab, i64 %off2
  store i64 %key, ptr %p2
  %vp2 = getelementptr i8, ptr %p2, i64 8
  store i64 %val, ptr %vp2
  %stp2 = getelementptr i8, ptr %p2, i64 16
  store i64 1, ptr %stp2
  %len2 = add i64 %len, 1
  store i64 %len2, ptr %lenp
  ret void
}

; get(map, key) -> i64（缺键 panic = 有定义失败）
define internal i64 @__man_hashmap_get(ptr %map, i64 %key) {
entry:
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  %empty = icmp eq i64 %cap, 0
  br i1 %empty, label %fail, label %find
find:
  %tab = load ptr, ptr %map
  %slot = call i64 @__man_hashmap_find(ptr %tab, i64 %cap, i64 %key)
  %miss = icmp slt i64 %slot, 0
  br i1 %miss, label %fail, label %ok
ok:
  %off = mul i64 %slot, 24
  %p = getelementptr i8, ptr %tab, i64 %off
  %vp = getelementptr i8, ptr %p, i64 8
  %v = load i64, ptr %vp
  ret i64 %v
fail:
  call void @l.panic() noreturn
  unreachable
}

; contains(map, key) -> i8（不 panic）
define internal i8 @__man_hashmap_contains(ptr %map, i64 %key) {
entry:
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  %empty = icmp eq i64 %cap, 0
  br i1 %empty, label %no, label %find
find:
  %tab = load ptr, ptr %map
  %slot = call i64 @__man_hashmap_find(ptr %tab, i64 %cap, i64 %key)
  %hit = icmp sge i64 %slot, 0
  %r = zext i1 %hit to i8
  ret i8 %r
no:
  ret i8 0
}

; remove(map, key) -> i8（存在才删；墓碑 state=2；len-1；不 panic）
define internal i8 @__man_hashmap_remove(ptr %map, i64 %key) {
entry:
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  %empty = icmp eq i64 %cap, 0
  br i1 %empty, label %no, label %find
find:
  %tab = load ptr, ptr %map
  %slot = call i64 @__man_hashmap_find(ptr %tab, i64 %cap, i64 %key)
  %miss = icmp slt i64 %slot, 0
  br i1 %miss, label %no, label %hit
hit:
  %off = mul i64 %slot, 24
  %p = getelementptr i8, ptr %tab, i64 %off
  %stp = getelementptr i8, ptr %p, i64 16
  store i64 2, ptr %stp
  %lenp = getelementptr i8, ptr %map, i64 8
  %len = load i64, ptr %lenp
  %len2 = sub i64 %len, 1
  store i64 %len2, ptr %lenp
  ret i8 1
no:
  ret i8 0
}

; len(map) -> i64
define internal i64 @__man_hashmap_len(ptr %map) {
entry:
  %lenp = getelementptr i8, ptr %map, i64 8
  %len = load i64, ptr %lenp
  ret i64 %len
}

; clear(map)：state 全归 0、len=0；保留表缓冲（不 free）
define internal void @__man_hashmap_clear(ptr %map) {
entry:
  %tab = load ptr, ptr %map
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  %empty = icmp eq i64 %cap, 0
  br i1 %empty, label %done, label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %i1, %body ]
  %cond = icmp ult i64 %i, %cap
  br i1 %cond, label %body, label %done
body:
  %off = mul i64 %i, 24
  %p = getelementptr i8, ptr %tab, i64 %off
  %stp = getelementptr i8, ptr %p, i64 16
  store i64 0, ptr %stp
  %i1 = add i64 %i, 1
  br label %loop
done:
  %lenp = getelementptr i8, ptr %map, i64 8
  store i64 0, ptr %lenp
  ret void
}

; with_capacity(n) -> {ptr, len, cap}（n=0 不分配；cap = 最小 2 的幂使 cap*3 >= n*4；≥8）
define internal { ptr, i64, i64 } @__man_hashmap_with_capacity(i64 %n) {
entry:
  %big = icmp ugt i64 %n, 1152921504606846976
  br i1 %big, label %fail, label %start
start:
  %zero = icmp eq i64 %n, 0
  br i1 %zero, label %empty, label %calc
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
calc:
  %n4 = shl i64 %n, 2
  br label %loop
loop:
  %cap = phi i64 [ 8, %calc ], [ %cap2, %next ]
  %c3 = mul i64 %cap, 3
  %ok = icmp sge i64 %c3, %n4
  br i1 %ok, label %alloc, label %next
next:
  %cap2 = mul i64 %cap, 2
  %capok = icmp ule i64 %cap2, 1152921504606846976
  br i1 %capok, label %loop, label %fail
alloc:
  %bytes = mul i64 %cap, 24
  %p = call ptr @malloc(i64 %bytes)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %fail, label %zero2
zero2:
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %zero2 ], [ %zi1, %zbody ]
  %zc = icmp ult i64 %zi, %cap
  br i1 %zc, label %zbody, label %done
zbody:
  %zoff = mul i64 %zi, 24
  %zp = getelementptr i8, ptr %p, i64 %zoff
  %zst = getelementptr i8, ptr %zp, i64 16
  store i64 0, ptr %zst
  %zi1 = add i64 %zi, 1
  br label %zloop
done:
  %res0 = insertvalue { ptr, i64, i64 } { ptr null, i64 0, i64 0 }, ptr %p, 0
  %res1 = insertvalue { ptr, i64, i64 } %res0, i64 %cap, 2
  ret { ptr, i64, i64 } %res1
fail:
  call void @l.panic() noreturn
  unreachable
}

; try_with_capacity(n) -> {ok, ptr, len, cap}（可失败预分配，不 panic；n=0 不分配）
define internal { i1, ptr, i64, i64 } @__man_hashmap_try_with_capacity(i64 %n) {
entry:
  %big = icmp ugt i64 %n, 1152921504606846976
  br i1 %big, label %fail, label %start
start:
  %zero = icmp eq i64 %n, 0
  br i1 %zero, label %empty, label %calc
empty:
  %e0 = insertvalue { i1, ptr, i64, i64 } zeroinitializer, i1 true, 0
  ret { i1, ptr, i64, i64 } %e0
calc:
  %n4 = shl i64 %n, 2
  br label %loop
loop:
  %cap = phi i64 [ 8, %calc ], [ %cap2, %next ]
  %c3 = mul i64 %cap, 3
  %ok = icmp sge i64 %c3, %n4
  br i1 %ok, label %alloc, label %next
next:
  %cap2 = mul i64 %cap, 2
  %capok = icmp ule i64 %cap2, 1152921504606846976
  br i1 %capok, label %loop, label %fail
alloc:
  %bytes = mul i64 %cap, 24
  %p = call ptr @malloc(i64 %bytes)
  %isnull = icmp eq ptr %p, null
  br i1 %isnull, label %fail, label %zero2
zero2:
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %zero2 ], [ %zi1, %zbody ]
  %zc = icmp ult i64 %zi, %cap
  br i1 %zc, label %zbody, label %done
zbody:
  %zoff = mul i64 %zi, 24
  %zp = getelementptr i8, ptr %p, i64 %zoff
  %zst = getelementptr i8, ptr %zp, i64 16
  store i64 0, ptr %zst
  %zi1 = add i64 %zi, 1
  br label %zloop
done:
  %r0 = insertvalue { i1, ptr, i64, i64 } zeroinitializer, i1 true, 0
  %r1 = insertvalue { i1, ptr, i64, i64 } %r0, ptr %p, 1
  %r2 = insertvalue { i1, ptr, i64, i64 } %r1, i64 %cap, 3
  ret { i1, ptr, i64, i64 } %r2
fail:
  ret { i1, ptr, i64, i64 } zeroinitializer
}

; reserve(map, additional)：确保 cap*3 >= (len+additional)*4；不足反复 grow；溢出/过大 panic
define internal void @__man_hashmap_reserve(ptr %map, i64 %additional) {
entry:
  %bigadd = icmp ugt i64 %additional, 1152921504606846976
  br i1 %bigadd, label %fail, label %loop
loop:
  %lenp = getelementptr i8, ptr %map, i64 8
  %len = load i64, ptr %lenp
  %target = add i64 %len, %additional
  %tbig = icmp ugt i64 %target, 1152921504606846976
  br i1 %tbig, label %fail, label %chk
chk:
  %t4 = shl i64 %target, 2
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  %c3 = mul i64 %cap, 3
  %ok = icmp sge i64 %c3, %t4
  br i1 %ok, label %done, label %grow
grow:
  call void @__man_hashmap_grow(ptr %map)
  br label %loop
done:
  ret void
fail:
  call void @l.panic() noreturn
  unreachable
}

; B2-R2（GL-11c 第三刀）：get_or_insert(map, key, default)：键存在→返回旧值（不覆盖）；缺键→插入 default 并返回 default。
define internal i64 @__man_hashmap_get_or_insert(ptr %map, i64 %key, i64 %val) {
entry:
  %has = call i8 @__man_hashmap_contains(ptr %map, i64 %key)
  %b = icmp ne i8 %has, 0
  br i1 %b, label %found, label %insert
found:
  %old = call i64 @__man_hashmap_get(ptr %map, i64 %key)
  ret i64 %old
insert:
  call void @__man_hashmap_insert(ptr %map, i64 %key, i64 %val)
  ret i64 %val
}

; B2-R2：try_reserve(map, additional) -> i8：像 reserve 但**不 panic**——溢出/过大/分配失败 → 0（表不变），成功 → 1。
; 思路：若 cap*3 < (len+additional)*4，则尝试倍增（0→8）新表、清零、重插旧 used 项、free 旧表、更新头；
; malloc 返回 null / newcap 超上限 / 目标过大 → 直接返回 0（旧表保持有效）。
define internal i8 @__man_hashmap_try_reserve(ptr %map, i64 %additional) {
entry:
  %bigadd = icmp ugt i64 %additional, 1152921504606846976
  br i1 %bigadd, label %fail, label %loop
loop:
  %lenp = getelementptr i8, ptr %map, i64 8
  %len = load i64, ptr %lenp
  %target = add i64 %len, %additional
  %tbig = icmp ugt i64 %target, 1152921504606846976
  br i1 %tbig, label %fail, label %chk
chk:
  %t4 = shl i64 %target, 2
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  %c3 = mul i64 %cap, 3
  %ok = icmp sge i64 %c3, %t4
  br i1 %ok, label %okret, label %grow
grow:
  %oldp = load ptr, ptr %map
  %dbl = mul i64 %cap, 2
  %iszero = icmp eq i64 %cap, 0
  %newcap = select i1 %iszero, i64 8, i64 %dbl
  %maxok = icmp ule i64 %newcap, 1152921504606846976
  br i1 %maxok, label %alloc, label %fail
alloc:
  %bytes = mul i64 %newcap, 24
  %newp = call ptr @malloc(i64 %bytes)
  %isnull = icmp eq ptr %newp, null
  br i1 %isnull, label %fail, label %zero
zero:
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %zero ], [ %zi1, %zbody ]
  %zcond = icmp ult i64 %zi, %newcap
  br i1 %zcond, label %zbody, label %rehash
zbody:
  %zoff = mul i64 %zi, 24
  %zp = getelementptr i8, ptr %newp, i64 %zoff
  %zst = getelementptr i8, ptr %zp, i64 16
  store i64 0, ptr %zst
  %zi1 = add i64 %zi, 1
  br label %zloop
rehash:
  br label %oloop
oloop:
  %oi = phi i64 [ 0, %rehash ], [ %oi1, %onext ]
  %ocond = icmp ult i64 %oi, %cap
  br i1 %ocond, label %obody, label %finish
obody:
  %ooff = mul i64 %oi, 24
  %op = getelementptr i8, ptr %oldp, i64 %ooff
  %ostp = getelementptr i8, ptr %op, i64 16
  %ost = load i64, ptr %ostp
  %used = icmp eq i64 %ost, 1
  br i1 %used, label %reinsert, label %onext
reinsert:
  %okey = load i64, ptr %op
  %ovalp = getelementptr i8, ptr %op, i64 8
  %oval = load i64, ptr %ovalp
  %nmask = sub i64 %newcap, 1
  %nh = call i64 @__man_hashmap_hash(i64 %okey)
  %ni0 = and i64 %nh, %nmask
  br label %ploop
ploop:
  %ni = phi i64 [ %ni0, %reinsert ], [ %ninext, %pnext ]
  %noff = mul i64 %ni, 24
  %np = getelementptr i8, ptr %newp, i64 %noff
  %nstp = getelementptr i8, ptr %np, i64 16
  %nst = load i64, ptr %nstp
  %nempty = icmp eq i64 %nst, 0
  br i1 %nempty, label %place, label %pnext
pnext:
  %ni1 = add i64 %ni, 1
  %ninext = and i64 %ni1, %nmask
  br label %ploop
place:
  store i64 %okey, ptr %np
  %nvalp = getelementptr i8, ptr %np, i64 8
  store i64 %oval, ptr %nvalp
  store i64 1, ptr %nstp
  br label %onext
onext:
  %oi1 = add i64 %oi, 1
  br label %oloop
finish:
  call void @free(ptr %oldp)
  store ptr %newp, ptr %map
  store i64 %newcap, ptr %capp
  br label %loop
okret:
  ret i8 1
fail:
  ret i8 0
}

; B2-R2：shrink_to_fit(map)：len==0 → free 旧表并 cap=0；否则缩到满足 cap*3 >= len*4 的最小 2 的幂（≥8）；
; 已够小则 no-op；分配失败 panic（与 Vec/String shrink_to_fit 一致）。
define internal void @__man_hashmap_shrink_to_fit(ptr %map) {
entry:
  %lenp = getelementptr i8, ptr %map, i64 8
  %len = load i64, ptr %lenp
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  %isempty = icmp eq i64 %len, 0
  br i1 %isempty, label %empty, label %calc
empty:
  %capzero = icmp eq i64 %cap, 0
  br i1 %capzero, label %done, label %freeempty
freeempty:
  %oldp0 = load ptr, ptr %map
  call void @free(ptr %oldp0)
  store ptr null, ptr %map
  store i64 0, ptr %capp
  br label %done
calc:
  %n4 = shl i64 %len, 2
  br label %cloop
cloop:
  %nc = phi i64 [ 8, %calc ], [ %nc2, %cnext ]
  %nc3 = mul i64 %nc, 3
  %cok = icmp sge i64 %nc3, %n4
  br i1 %cok, label %comp, label %cnext
cnext:
  %nc2 = mul i64 %nc, 2
  br label %cloop
comp:
  %noneed = icmp uge i64 %nc, %cap
  br i1 %noneed, label %done, label %alloc
alloc:
  %oldp = load ptr, ptr %map
  %bytes = mul i64 %nc, 24
  %newp = call ptr @malloc(i64 %bytes)
  %isnull = icmp eq ptr %newp, null
  br i1 %isnull, label %fail, label %zero
zero:
  br label %zloop
zloop:
  %zi = phi i64 [ 0, %zero ], [ %zi1, %zbody ]
  %zcond = icmp ult i64 %zi, %nc
  br i1 %zcond, label %zbody, label %rehash
zbody:
  %zoff = mul i64 %zi, 24
  %zp = getelementptr i8, ptr %newp, i64 %zoff
  %zst = getelementptr i8, ptr %zp, i64 16
  store i64 0, ptr %zst
  %zi1 = add i64 %zi, 1
  br label %zloop
rehash:
  br label %oloop
oloop:
  %oi = phi i64 [ 0, %rehash ], [ %oi1, %onext ]
  %ocond = icmp ult i64 %oi, %cap
  br i1 %ocond, label %obody, label %finish
obody:
  %ooff = mul i64 %oi, 24
  %op = getelementptr i8, ptr %oldp, i64 %ooff
  %ostp = getelementptr i8, ptr %op, i64 16
  %ost = load i64, ptr %ostp
  %used = icmp eq i64 %ost, 1
  br i1 %used, label %reinsert, label %onext
reinsert:
  %okey = load i64, ptr %op
  %ovalp = getelementptr i8, ptr %op, i64 8
  %oval = load i64, ptr %ovalp
  %nmask = sub i64 %nc, 1
  %nh = call i64 @__man_hashmap_hash(i64 %okey)
  %ni0 = and i64 %nh, %nmask
  br label %ploop
ploop:
  %ni = phi i64 [ %ni0, %reinsert ], [ %ninext, %pnext ]
  %noff = mul i64 %ni, 24
  %np = getelementptr i8, ptr %newp, i64 %noff
  %nstp = getelementptr i8, ptr %np, i64 16
  %nst = load i64, ptr %nstp
  %nempty = icmp eq i64 %nst, 0
  br i1 %nempty, label %place, label %pnext
pnext:
  %ni1 = add i64 %ni, 1
  %ninext = and i64 %ni1, %nmask
  br label %ploop
place:
  store i64 %okey, ptr %np
  %nvalp = getelementptr i8, ptr %np, i64 8
  store i64 %oval, ptr %nvalp
  store i64 1, ptr %nstp
  br label %onext
onext:
  %oi1 = add i64 %oi, 1
  br label %oloop
finish:
  call void @free(ptr %oldp)
  store ptr %newp, ptr %map
  store i64 %nc, ptr %capp
  br label %done
done:
  ret void
fail:
  call void @l.panic() noreturn
  unreachable
}

; capacity(map) -> 当前表槽数（只读）
define internal i64 @__man_hashmap_capacity(ptr %map) {
entry:
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  ret i64 %cap
}

; snapshot(map, want_values) -> Vec<i64> {ptr, len, cap=len}；len==0 不分配；顺序未定义（探查序）
define internal { ptr, i64, i64 } @__man_hashmap_snapshot(ptr %map, i1 %want_values) {
entry:
  %lenp = getelementptr i8, ptr %map, i64 8
  %len = load i64, ptr %lenp
  %zero = icmp eq i64 %len, 0
  br i1 %zero, label %empty, label %alloc
empty:
  ret { ptr, i64, i64 } { ptr null, i64 0, i64 0 }
alloc:
  %bytes = mul i64 %len, 8
  %bt = add i64 %len, 7
  %bb = lshr i64 %bt, 3
  %bytes2 = add i64 %bytes, %bb
  %buf = call ptr @malloc(i64 %bytes2)
  %isnull = icmp eq ptr %buf, null
  br i1 %isnull, label %fail, label %initbits
initbits:
  %bmp = getelementptr i8, ptr %buf, i64 %bytes
  call void @llvm.memset.p0.i64(ptr %bmp, i8 -1, i64 %bb, i1 false)
  br label %scan
scan:
  %tab = load ptr, ptr %map
  %capp = getelementptr i8, ptr %map, i64 16
  %cap = load i64, ptr %capp
  br label %loop
loop:
  %i = phi i64 [ 0, %scan ], [ %i1, %next ]
  %j = phi i64 [ 0, %scan ], [ %j1, %next ]
  %ic = icmp ult i64 %i, %cap
  br i1 %ic, label %body, label %done
body:
  %off = mul i64 %i, 24
  %p = getelementptr i8, ptr %tab, i64 %off
  %stp = getelementptr i8, ptr %p, i64 16
  %st = load i64, ptr %stp
  %used = icmp eq i64 %st, 1
  br i1 %used, label %store, label %next
store:
  %vp = getelementptr i8, ptr %p, i64 8
  %srcp = select i1 %want_values, ptr %vp, ptr %p
  %val = load i64, ptr %srcp
  %joff = mul i64 %j, 8
  %dst = getelementptr i8, ptr %buf, i64 %joff
  store i64 %val, ptr %dst
  %jnext = add i64 %j, 1
  br label %next
next:
  %j1 = phi i64 [ %j, %body ], [ %jnext, %store ]
  %i1 = add i64 %i, 1
  br label %loop
done:
  %r0 = insertvalue { ptr, i64, i64 } { ptr null, i64 0, i64 0 }, ptr %buf, 0
  %r1 = insertvalue { ptr, i64, i64 } %r0, i64 %len, 1
  %r2 = insertvalue { ptr, i64, i64 } %r1, i64 %len, 2
  ret { ptr, i64, i64 } %r2
fail:
  call void @l.panic() noreturn
  unreachable
}
"#,
    );
}

/// 2027-01-01 GL-11a：枚举 `==`/`!=` helper——按枚举类型生成 `@__man_enum_eq_<ty>(a, b) -> i1`：
/// 先比 tag（i32 @0）；相同再按该变体字段偏移逐个比较（整数/`bool`/`char` 的 `icmp eq`）。
fn emit_enum_eq_helpers(mir: &Mir, types: &TypeTable, out: &mut String) {
    use std::collections::BTreeSet;
    let mut ids: BTreeSet<u32> = BTreeSet::new();
    for f in &mir.fns {
        for b in &f.blocks {
            for st in &b.stmts {
                if let Statement::Assign {
                    value: Rvalue::EnumEq { enum_ty, .. },
                    ..
                } = st
                {
                    ids.insert(enum_ty.0);
                }
            }
        }
    }
    for id in ids {
        let ty = l_types::TyId(id);
        let l_types::TyData::Enum(eid) = types.data(ty) else {
            continue;
        };
        let Some(def) = types.enum_def(*eid) else {
            continue;
        };
        let llty = llvm_ty(types, ty);
        let mut f = String::new();
        f.push_str(&format!(
            "define internal i1 @__man_enum_eq_{id}({llty} %a, {llty} %b) {{\nentry:\n  %ap = alloca {llty}\n  %bp = alloca {llty}\n  store {llty} %a, ptr %ap\n  store {llty} %b, ptr %bp\n  %ta = load i32, ptr %ap, align 4\n  %tb = load i32, ptr %bp, align 4\n  %same = icmp eq i32 %ta, %tb\n  br i1 %same, label %tagok, label %neq\nneq:\n  ret i1 false\ntagok:\n"
        ));
        if def.variants.is_empty() {
            f.push_str("  ret i1 false\n");
        } else {
            f.push_str("  switch i32 %ta, label %neq [\n");
            for vi in 0..def.variants.len() {
                f.push_str(&format!("    i32 {vi}, label %v{vi}\n"));
            }
            f.push_str("  ]\n");
            for (vi, variant) in def.variants.iter().enumerate() {
                f.push_str(&format!("v{vi}:\n"));
                let mut cmps: Vec<String> = Vec::new();
                for (fi, fty) in variant.fields.iter().enumerate() {
                    let off = types.enum_payload_field_offset(ty, vi, fi).unwrap_or(8);
                    let flt = llvm_ty(types, *fty);
                    let pa = format!("%p{vi}_{fi}a");
                    let pb = format!("%p{vi}_{fi}b");
                    f.push_str(&format!(
                        "  {pa} = getelementptr i8, ptr %ap, i64 {off}\n  {pb} = getelementptr i8, ptr %bp, i64 {off}\n"
                    ));
                    let va = format!("%f{vi}_{fi}a");
                    let vb = format!("%f{vi}_{fi}b");
                    f.push_str(&format!(
                        "  {va} = load {flt}, ptr {pa}\n  {vb} = load {flt}, ptr {pb}\n"
                    ));
                    let c = format!("%c{vi}_{fi}");
                    // checker 仅放行 Int/Bool/Char 载荷；这里统一按整数/标量 `icmp eq`。
                    f.push_str(&format!("  {c} = icmp eq {flt} {va}, {vb}\n"));
                    cmps.push(c);
                }
                if cmps.is_empty() {
                    f.push_str("  ret i1 true\n");
                } else {
                    let mut acc = cmps[0].clone();
                    for c in &cmps[1..] {
                        let n = format!("%and{}", c.trim_start_matches("%c"));
                        f.push_str(&format!("  {n} = and i1 {acc}, {c}\n"));
                        acc = n;
                    }
                    f.push_str(&format!("  ret i1 {acc}\n"));
                }
            }
        }
        f.push_str("}\n\n");
        out.push_str(&f);
    }
}

fn emit_vec_helpers(mir: &Mir, types: &TypeTable, out: &mut String) {
    use std::collections::BTreeSet;
    let mut pushes: BTreeSet<u32> = BTreeSet::new();
    let mut gets: BTreeSet<u32> = BTreeSet::new();
    let mut pops: BTreeSet<u32> = BTreeSet::new();
    let mut sets: BTreeSet<u32> = BTreeSet::new();
    // 第 226 轮：`vec_clear`/`vec_free` 需要按元素类型生成“逐个析构”helper。
    let mut clears: BTreeSet<u32> = BTreeSet::new();
    // 第 227 轮：`vec_insert` / `vec_remove` 的按元素类型 helper（memmove 移位）。
    let mut inserts: BTreeSet<u32> = BTreeSet::new();
    let mut removes: BTreeSet<u32> = BTreeSet::new();
    // 第 234 轮：`vec_reserve` / `vec_shrink_to_fit` 的按元素类型 helper（增长/缩容）。
    let mut reserves: BTreeSet<u32> = BTreeSet::new();
    let mut shrinks: BTreeSet<u32> = BTreeSet::new();
    // 第 245 轮：`vec_try_reserve` 的按元素类型 helper（尝试增长；失败返回 false 不 panic）。
    let mut try_reserves: BTreeSet<u32> = BTreeSet::new();
    // 2027-01-02 GL-11c/GL-08：`vec_try_push` 的按元素类型 helper（try_reserve + 追加）。
    let mut try_pushes: BTreeSet<u32> = BTreeSet::new();
    // 第 236 轮：`vec_with_capacity` 的按元素类型 helper（预分配）。
    let mut with_caps: BTreeSet<u32> = BTreeSet::new();
    // 2027-01-01 GL-11c：`vec_try_with_capacity` 的按元素类型 helper（可失败预分配）。
    let mut try_with_caps: BTreeSet<u32> = BTreeSet::new();
    // B5-R16：`vec_extend` 的按元素类型 helper（循环调用 push helper）。
    let mut extends: BTreeSet<u32> = BTreeSet::new();
    // B5-R18：`vec_binary_search` 的按元素类型 helper（升序二分；整数按符号性/char 码位/&str 字节序）。
    let mut bsearches: BTreeSet<u32> = BTreeSet::new();
    // 第 237 轮：`v[a..b]` 切片的按元素类型 helper（边界检查 + 胖指针视图）。
    let mut slices: BTreeSet<u32> = BTreeSet::new();
    // 第 243 轮：数组 `[T; N]` 切片 / `&[T]` 再切片的按元素类型 helper。
    let mut arr_slices: BTreeSet<u32> = BTreeSet::new();
    let mut slice_slices: BTreeSet<u32> = BTreeSet::new();
    // 第 244 轮：`&str` 切片 helper（额外查 UTF-8 字符边界）。
    let mut str_slices: BTreeSet<u32> = BTreeSet::new();
    // 第 258 轮：`vec_reverse`/`vec_drain`/`vec_truncate` 的按元素类型 helper。
    let mut reverses: BTreeSet<u32> = BTreeSet::new();
    let mut drains: BTreeSet<u32> = BTreeSet::new();
    let mut truncates: BTreeSet<u32> = BTreeSet::new();
    // 第 260 轮：`vec_retain`（fn 指针回调）与 `vec_swap_remove` 的按元素类型 helper。
    let mut retains: BTreeSet<u32> = BTreeSet::new();
    let mut swap_removes: BTreeSet<u32> = BTreeSet::new();
    // 第 261 轮：`vec_sort` 的按元素类型 helper。
    let mut sorts: BTreeSet<u32> = BTreeSet::new();
    // 第 263 轮：`vec_contains`/`vec_position` 的按元素类型 helper。
    let mut contains: BTreeSet<u32> = BTreeSet::new();
    let mut positions: BTreeSet<u32> = BTreeSet::new();
    // 2027-01-02 OQ-U-09：`v[i]` owned move-out（墓碑）/存活查询/墓碑压缩。
    let mut takes: BTreeSet<u32> = BTreeSet::new();
    let mut alives: BTreeSet<u32> = BTreeSet::new();
    let mut compacts: BTreeSet<u32> = BTreeSet::new();
    for f in &mir.fns {
        for b in &f.blocks {
            for st in &b.stmts {
                if let l_mir::Statement::Assign { value, .. } = st {
                    match value {
                        l_mir::Rvalue::VecPush { elem, .. } => {
                            pushes.insert(elem.0);
                        }
                        l_mir::Rvalue::VecTryPush { elem, .. } => {
                            try_pushes.insert(elem.0);
                        }
                        l_mir::Rvalue::VecExtend { elem, .. } => {
                            extends.insert(elem.0);
                        }
                        l_mir::Rvalue::VecGet { elem, .. } => {
                            gets.insert(elem.0);
                        }
                        l_mir::Rvalue::VecPop { elem, .. } => {
                            pops.insert(elem.0);
                        }
                        l_mir::Rvalue::VecSet { elem, .. } => {
                            sets.insert(elem.0);
                        }
                        l_mir::Rvalue::VecClear { elem, .. }
                        | l_mir::Rvalue::VecFree { elem, .. } => {
                            clears.insert(elem.0);
                        }
                        l_mir::Rvalue::VecInsert { elem, .. } => {
                            inserts.insert(elem.0);
                        }
                        l_mir::Rvalue::VecRemove { elem, .. } => {
                            removes.insert(elem.0);
                        }
                        l_mir::Rvalue::VecReverse { elem, .. } => {
                            reverses.insert(elem.0);
                        }
                        l_mir::Rvalue::VecDrain { elem, .. } => {
                            drains.insert(elem.0);
                        }
                        l_mir::Rvalue::VecTruncate { elem, .. } => {
                            truncates.insert(elem.0);
                        }
                        l_mir::Rvalue::VecRetain { elem, .. } => {
                            retains.insert(elem.0);
                        }
                        l_mir::Rvalue::VecSwapRemove { elem, .. } => {
                            swap_removes.insert(elem.0);
                        }
                        l_mir::Rvalue::VecSort { elem, .. } => {
                            sorts.insert(elem.0);
                        }
                        l_mir::Rvalue::VecContains { elem, .. } => {
                            contains.insert(elem.0);
                        }
                        l_mir::Rvalue::VecPosition { elem, .. } => {
                            positions.insert(elem.0);
                        }
                        l_mir::Rvalue::VecBinarySearch { elem, .. } => {
                            bsearches.insert(elem.0);
                        }
                        l_mir::Rvalue::VecReserve { elem, .. } => {
                            reserves.insert(elem.0);
                        }
                        l_mir::Rvalue::VecTryReserve { elem, .. } => {
                            try_reserves.insert(elem.0);
                        }
                        l_mir::Rvalue::VecShrinkToFit { elem, .. } => {
                            shrinks.insert(elem.0);
                        }
                        l_mir::Rvalue::VecWithCapacity { elem, .. } => {
                            with_caps.insert(elem.0);
                        }
                        l_mir::Rvalue::VecTryWithCapacity { elem, .. } => {
                            try_with_caps.insert(elem.0);
                        }
                        l_mir::Rvalue::VecSlice { base, elem, .. } => match base {
                            l_mir::SliceBase::Vec => {
                                slices.insert(elem.0);
                            }
                            l_mir::SliceBase::Array(_) => {
                                arr_slices.insert(elem.0);
                            }
                            l_mir::SliceBase::Slice => {
                                slice_slices.insert(elem.0);
                            }
                            l_mir::SliceBase::Str => {
                                str_slices.insert(elem.0);
                            }
                        },
                        l_mir::Rvalue::VecTake { elem, .. } => {
                            takes.insert(elem.0);
                        }
                        l_mir::Rvalue::VecAlive { elem, .. } => {
                            alives.insert(elem.0);
                        }
                        l_mir::Rvalue::VecCompact { elem, .. } => {
                            compacts.insert(elem.0);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    // B5-R16：`vec_extend` 复用 push helper（逐元素 push；增长/析构/panic 语义与 `vec_push` 完全一致）。
    for id in &extends {
        pushes.insert(*id);
    }
    for id in &try_pushes {
        try_reserves.insert(*id);
    }
    // ===== 2027-01-02 OQ-U-09：owned 元素墓碑（tombstone）有效性位图 =====
    // 仅对非可复制元素类型生成位图助手：分配 `cap*size + ceil(cap/8)` 字节，位图紧跟在
    // 数据区之后（buf + cap*size）；Vec 值布局仍为 `{ptr, len, cap}`（ABI/布局不变）。
    // 活位=1；已移出=0（墓碑）。`v[i]` move-out 后 len 不变，drop glue/迭代跳过死槽。
    let mut bit_ids: BTreeSet<u32> = BTreeSet::new();
    for set in [
        &pushes,
        &try_pushes,
        &extends,
        &gets,
        &pops,
        &sets,
        &clears,
        &reverses,
        &drains,
        &truncates,
        &swap_removes,
        &inserts,
        &removes,
        &reserves,
        &try_reserves,
        &shrinks,
        &with_caps,
        &try_with_caps,
        &slices,
        &takes,
        &alives,
        &compacts,
    ] {
        for id in set {
            bit_ids.insert(*id);
        }
    }
    for id in &bit_ids {
        let id = *id;
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define i1 @__man_vec_bit_get_{id}(ptr %v, i64 %idx) {{\n\
             entry:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %cap = load i64, ptr %capp\n\
             \x20 %boff = mul i64 %cap, {size}\n\
             \x20 %baddr = getelementptr i8, ptr %datap, i64 %boff\n\
             \x20 %byte = lshr i64 %idx, 3\n\
             \x20 %bp = getelementptr i8, ptr %baddr, i64 %byte\n\
             \x20 %b = load i8, ptr %bp\n\
             \x20 %bit = and i64 %idx, 7\n\
             \x20 %bit8 = trunc i64 %bit to i8\n\
             \x20 %sh = lshr i8 %b, %bit8\n\
             \x20 %one = and i8 %sh, 1\n\
             \x20 %res = icmp ne i8 %one, 0\n\
             \x20 ret i1 %res\n\
             }}\n\n\
             define void @__man_vec_bit_set_{id}(ptr %v, i64 %idx, i1 %val) {{\n\
             entry:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %cap = load i64, ptr %capp\n\
             \x20 %boff = mul i64 %cap, {size}\n\
             \x20 %baddr = getelementptr i8, ptr %datap, i64 %boff\n\
             \x20 %byte = lshr i64 %idx, 3\n\
             \x20 %bp = getelementptr i8, ptr %baddr, i64 %byte\n\
             \x20 %b = load i8, ptr %bp\n\
             \x20 %bit = and i64 %idx, 7\n\
             \x20 %bit8 = trunc i64 %bit to i8\n\
             \x20 %mask1 = shl i8 1, %bit8\n\
             \x20 %mask0 = xor i8 %mask1, -1\n\
             \x20 %clr = and i8 %b, %mask0\n\
             \x20 %set = or i8 %b, %mask1\n\
             \x20 %nb = select i1 %val, i8 %set, i8 %clr\n\
             \x20 store i8 %nb, ptr %bp\n\
             \x20 ret void\n\
             }}\n\n\
             define void @__man_vec_bits_zero_{id}(ptr %buf, i64 %cap) {{\n\
             entry:\n\
             \x20 %off = mul i64 %cap, {size}\n\
             \x20 %bp = getelementptr i8, ptr %buf, i64 %off\n\
             \x20 %t = add i64 %cap, 7\n\
             \x20 %bytes = lshr i64 %t, 3\n\
             \x20 call void @llvm.memset.p0.i64(ptr %bp, i8 0, i64 %bytes, i1 false)\n\
             \x20 ret void\n\
             }}\n\n\
             define void @__man_vec_bits_migrate_{id}(ptr %v, ptr %oldp, i64 %oldcap, i64 %len) {{\n\
             entry:\n\
             \x20 %newp = load ptr, ptr %v\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %newcap = load i64, ptr %capp\n\
             \x20 %noff = mul i64 %newcap, {size}\n\
             \x20 %nbp = getelementptr i8, ptr %newp, i64 %noff\n\
             \x20 %t = add i64 %newcap, 7\n\
             \x20 %nbytes = lshr i64 %t, 3\n\
             \x20 call void @llvm.memset.p0.i64(ptr %nbp, i8 0, i64 %nbytes, i1 false)\n\
             \x20 %ooff = mul i64 %oldcap, {size}\n\
             \x20 %obp = getelementptr i8, ptr %oldp, i64 %ooff\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n\
             \x20 %done = icmp uge i64 %i, %len\n\
             \x20 br i1 %done, label %ret, label %body\n\
             body:\n\
             \x20 %obyte = lshr i64 %i, 3\n\
             \x20 %op = getelementptr i8, ptr %obp, i64 %obyte\n\
             \x20 %ob = load i8, ptr %op\n\
             \x20 %bit = and i64 %i, 7\n\
             \x20 %bit8 = trunc i64 %bit to i8\n\
             \x20 %sh = lshr i8 %ob, %bit8\n\
             \x20 %one = and i8 %sh, 1\n\
             \x20 %alive = icmp ne i8 %one, 0\n\
             \x20 br i1 %alive, label %setbit, label %next\n\
             setbit:\n\
             \x20 %nbyte = lshr i64 %i, 3\n\
             \x20 %np = getelementptr i8, ptr %nbp, i64 %nbyte\n\
             \x20 %nb = load i8, ptr %np\n\
             \x20 %mask1 = shl i8 1, %bit8\n\
             \x20 %nb2 = or i8 %nb, %mask1\n\
             \x20 store i8 %nb2, ptr %np\n\
             \x20 br label %next\n\
             next:\n\
             \x20 %inext = add i64 %i, 1\n\
             \x20 br label %loop\n\
             ret:\n\
             \x20 ret void\n\
             }}\n\n\
             define void @__man_vec_bits_move_left_{id}(ptr %v, i64 %dst, i64 %src, i64 %cnt) {{\n\
             entry:\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %k = phi i64 [ 0, %entry ], [ %k1, %next ]\n\
             \x20 %done = icmp uge i64 %k, %cnt\n\
             \x20 br i1 %done, label %ret, label %body\n\
             body:\n\
             \x20 %si = add i64 %src, %k\n\
             \x20 %di = add i64 %dst, %k\n\
             \x20 %sv = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %si)\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %di, i1 %sv)\n\
             \x20 br label %next\n\
             next:\n\
             \x20 %k1 = add i64 %k, 1\n\
             \x20 br label %loop\n\
             ret:\n\
             \x20 ret void\n\
             }}\n\n\
             define void @__man_vec_bits_shift_right_{id}(ptr %v, i64 %idx, i64 %len) {{\n\
             entry:\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %k = phi i64 [ %len, %entry ], [ %k1, %next ]\n\
             \x20 %done = icmp ule i64 %k, %idx\n\
             \x20 br i1 %done, label %ret, label %body\n\
             body:\n\
             \x20 %km1 = sub i64 %k, 1\n\
             \x20 %sv = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %km1)\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %k, i1 %sv)\n\
             \x20 br label %next\n\
             next:\n\
             \x20 %k1 = sub i64 %k, 1\n\
             \x20 br label %loop\n\
             ret:\n\
             \x20 ret void\n\
             }}\n\n\
             define void @__man_vec_compact_{id}(ptr %v) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n\
             \x20 %j = phi i64 [ 0, %entry ], [ %jnext, %next ]\n\
             \x20 %done = icmp uge i64 %i, %len\n\
             \x20 br i1 %done, label %fin, label %body\n\
             body:\n\
             \x20 %alive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %i)\n\
             \x20 br i1 %alive, label %copy, label %next\n\
             copy:\n\
             \x20 %isj = icmp eq i64 %i, %j\n\
             \x20 br i1 %isj, label %mark, label %docc\n\
             docc:\n\
             \x20 %offi = mul i64 %i, {size}\n\
             \x20 %pi = getelementptr i8, ptr %datap, i64 %offi\n\
             \x20 %offj = mul i64 %j, {size}\n\
             \x20 %pj = getelementptr i8, ptr %datap, i64 %offj\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %pj, ptr %pi, i64 {size}, i1 false)\n\
             \x20 br label %mark\n\
             mark:\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %j, i1 true)\n\
             \x20 %j1 = add i64 %j, 1\n\
             \x20 br label %next\n\
             next:\n\
             \x20 %jnext = phi i64 [ %j1, %mark ], [ %j, %body ]\n\
             \x20 %inext = add i64 %i, 1\n\
             \x20 br label %loop\n\
             fin:\n\
             \x20 store i64 %j, ptr %lenp\n\
             \x20 ret void\n\
             }}\n\n\
             define i1 @__man_vec_bits_range_alive_{id}(ptr %v, i64 %s, i64 %e) {{\n\
             entry:\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %k = phi i64 [ %s, %entry ], [ %k1, %next ]\n\
             \x20 %done = icmp uge i64 %k, %e\n\
             \x20 br i1 %done, label %ret1, label %body\n\
             body:\n\
             \x20 %a = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %k)\n\
             \x20 br i1 %a, label %next, label %ret0\n\
             next:\n\
             \x20 %k1 = add i64 %k, 1\n\
             \x20 br label %loop\n\
             ret1:\n\
             \x20 ret i1 true\n\
             ret0:\n\
             \x20 ret i1 false\n\
             }}\n\n"
        ));
    }
    for id in pushes {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define void @__man_vec_push_{id}(ptr %v, {ty} %val) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %cap = load i64, ptr %capp\n\
             \x20 %need = icmp uge i64 %len, %cap\n\
             \x20 br i1 %need, label %grow, label %store\n\
             grow:\n\
             \x20 %cap2 = mul i64 %cap, 2\n\
             \x20 %small = icmp ult i64 %cap2, 4\n\
             \x20 %newcap = select i1 %small, i64 4, i64 %cap2\n\
             \x20 %bytes = mul i64 %newcap, {size}\n\
             \x20 %bt = add i64 %newcap, 7\n\
             \x20 %bb = lshr i64 %bt, 3\n\
             \x20 %bytes2 = add i64 %bytes, %bb\n\
             \x20 %buf = call ptr @malloc(i64 %bytes2)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %bail, label %copy\n\
             copy:\n\
             \x20 %oldp = load ptr, ptr %v\n\
             \x20 %nbytes = mul i64 %len, {size}\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %nbytes, i1 false)\n\
             \x20 store ptr %buf, ptr %v\n\
             \x20 store i64 %newcap, ptr %capp\n\
             \x20 call void @__man_vec_bits_migrate_{id}(ptr %v, ptr %oldp, i64 %cap, i64 %len)\n\
             \x20 call void @free(ptr %oldp)\n\
             \x20 br label %store\n\
             store:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %off = mul i64 %len, {size}\n\
             \x20 %dst = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 store {ty} %val, ptr %dst\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %len, i1 true)\n\
             \x20 %newlen = add i64 %len, 1\n\
             \x20 store i64 %newlen, ptr %lenp\n\
             \x20 ret void\n\
             bail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n\n"
        ));
    }
    // B5-R16：`vec_extend(v, data, n)`——先确保容量（增长 + 整体迁移旧元素），再循环 n 次 load → push helper。
    // 自扩展安全：若 `data` 落在旧缓冲内（`vec_extend(v, &v)` / 经临时切片视图的别名），增长时把源指针重定位到
    // 新缓冲同偏移（旧元素已先复制到新缓冲；追加位置 len.. ≥ 源区间终点（源 ≤ len），读写不重叠）。
    // 不增长时旧缓冲原地有效（无 realloc）→ 源指针不变。push helper 已由上面 union 生成，且已预扩容到
    // gcap ≥ len+n → 循环内 push 不会再增长。
    for id in extends {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define void @__man_vec_extend_{id}(ptr %v, ptr %data, i64 %n) {{\n\
             entry:\n\
             \x20 %oldp = load ptr, ptr %v\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %cap = load i64, ptr %capp\n\
             \x20 %newlen = add i64 %len, %n\n\
             \x20 %need = icmp ugt i64 %newlen, %cap\n\
             \x20 br i1 %need, label %grow, label %copy\n\
             grow:\n\
             \x20 %cap2 = mul i64 %cap, 2\n\
             \x20 %small = icmp ult i64 %cap2, 4\n\
             \x20 %cap3 = select i1 %small, i64 4, i64 %cap2\n\
             \x20 br label %gloop\n\
             gloop:\n\
             \x20 %gcap = phi i64 [ %cap3, %grow ], [ %gcap2, %gmore ]\n\
             \x20 %gok = icmp uge i64 %gcap, %newlen\n\
             \x20 br i1 %gok, label %alloc, label %gmore\n\
             gmore:\n\
             \x20 %gcap2 = mul i64 %gcap, 2\n\
             \x20 br label %gloop\n\
             alloc:\n\
             \x20 %bytes = mul i64 %gcap, {size}\n\
             \x20 %bt = add i64 %gcap, 7\n\
             \x20 %bb = lshr i64 %bt, 3\n\
             \x20 %bytes2 = add i64 %bytes, %bb\n\
             \x20 %buf = call ptr @malloc(i64 %bytes2)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %fail, label %copyold\n\
             copyold:\n\
             \x20 %oldbytes = mul i64 %len, {size}\n\
             \x20 %nonzero = icmp ne i64 %len, 0\n\
             \x20 br i1 %nonzero, label %docopy, label %relocate\n\
             docopy:\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %oldbytes, i1 false)\n\
             \x20 br label %relocate\n\
             relocate:\n\
             \x20 %dge = icmp uge ptr %data, %oldp\n\
             \x20 %oldend = getelementptr i8, ptr %oldp, i64 %oldbytes\n\
             \x20 %dlt = icmp ult ptr %data, %oldend\n\
             \x20 %selfsrc = and i1 %dge, %dlt\n\
             \x20 %dint = ptrtoint ptr %data to i64\n\
             \x20 %oint = ptrtoint ptr %oldp to i64\n\
             \x20 %diff = sub i64 %dint, %oint\n\
             \x20 %newaddr = getelementptr i8, ptr %buf, i64 %diff\n\
             \x20 %data2 = select i1 %selfsrc, ptr %newaddr, ptr %data\n\
             \x20 store ptr %buf, ptr %v\n\
             \x20 store i64 %gcap, ptr %capp\n\
             \x20 call void @__man_vec_bits_migrate_{id}(ptr %v, ptr %oldp, i64 %cap, i64 %len)\n\
             \x20 call void @free(ptr %oldp)\n\
             \x20 br label %copy\n\
             copy:\n\
             \x20 %datax = phi ptr [ %data, %entry ], [ %data2, %relocate ]\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %copy ], [ %i1, %body ]\n\
             \x20 %done = icmp uge i64 %i, %n\n\
             \x20 br i1 %done, label %exit, label %body\n\
             body:\n\
             \x20 %off = mul i64 %i, {size}\n\
             \x20 %src = getelementptr i8, ptr %datax, i64 %off\n\
             \x20 %val = load {ty}, ptr %src\n\
             \x20 call void @__man_vec_push_{id}(ptr %v, {ty} %val)\n\
             \x20 %i1 = add i64 %i, 1\n\
             \x20 br label %loop\n\
             exit:\n\
             \x20 ret void\n\
             fail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n"
        ));
    }
    for id in gets {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define {ty} @__man_vec_get_{id}(ptr %v, i64 %idx) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %oob = icmp uge i64 %idx, %len\n\
             \x20 br i1 %oob, label %trap, label %ok\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 %alive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %idx)\n\
             \x20 br i1 %alive, label %ld, label %trap\n\
             ld:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %off = mul i64 %idx, {size}\n\
             \x20 %addr = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %val = load {ty}, ptr %addr\n\
             \x20 ret {ty} %val\n\
             }}\n\n"
        ));
    }
    for id in pops {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define {ty} @__man_vec_pop_{id}(ptr %v) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len0 = load i64, ptr %lenp\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %len = phi i64 [ %len0, %entry ], [ %len1, %next ]\n\
             \x20 %empty = icmp eq i64 %len, 0\n\
             \x20 br i1 %empty, label %trap, label %chk\n\
             chk:\n\
             \x20 %last = sub i64 %len, 1\n\
             \x20 %alive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %last)\n\
             \x20 br i1 %alive, label %ok, label %next\n\
             next:\n\
             \x20 %len1 = sub i64 %len, 1\n\
             \x20 store i64 %len1, ptr %lenp\n\
             \x20 br label %loop\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 store i64 %last, ptr %lenp\n\
             \x20 %off = mul i64 %last, {size}\n\
             \x20 %addr = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %val = load {ty}, ptr %addr, align 1\n\
             \x20 ret {ty} %val\n\
             }}\n\n"
        ));
    }
    for id in sets {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        // 第 225 轮：非 Copy 元素先在旧值位置跑 drop glue，再存入新值（避免旧元素泄漏）。
        let drop_old = if types.data(elem).needs_drop(types) {
            format!("  call void @{}(ptr %addr)\n", drop_symbol(elem))
        } else {
            String::new()
        };
        out.push_str(&format!(
            "define void @__man_vec_set_{id}(ptr %v, i64 %idx, {ty} %val) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %oob = icmp uge i64 %idx, %len\n\
             \x20 br i1 %oob, label %trap, label %ok\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %off = mul i64 %idx, {size}\n\
             \x20 %addr = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %alive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %idx)\n\
             \x20 br i1 %alive, label %live, label %st\n\
             live:\n\
             {drop_old}\x20 br label %st\n\
             st:\n\
             \x20 store {ty} %val, ptr %addr, align 1\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %idx, i1 true)\n\
             \x20 ret void\n\
             }}\n\n"
        ));
    }
    // 第 226 轮：`vec_clear`/`vec_free` 的“逐个析构元素”helper（仅需要析构的元素生成）。
    for id in clears {
        let elem = l_types::TyId(id);
        if !types.data(elem).needs_drop(types) {
            continue;
        }
        let size = types.layout_of(elem).size.max(1);
        let drop_sym = drop_symbol(elem);
        out.push_str(&format!(
            "define void @__man_vec_drop_elems_{id}(ptr %data, i64 %len, i64 %cap) {{\n\
             entry:\n\
             \x20 %boff = mul i64 %cap, {size}\n\
             \x20 %bp0 = getelementptr i8, ptr %data, i64 %boff\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n\
             \x20 %cond = icmp ult i64 %i, %len\n\
             \x20 br i1 %cond, label %body, label %done\n\
             body:\n\
             \x20 %byte = lshr i64 %i, 3\n\
             \x20 %bp = getelementptr i8, ptr %bp0, i64 %byte\n\
             \x20 %b = load i8, ptr %bp\n\
             \x20 %bit = and i64 %i, 7\n\
             \x20 %bit8 = trunc i64 %bit to i8\n\
             \x20 %sh = lshr i8 %b, %bit8\n\
             \x20 %one = and i8 %sh, 1\n\
             \x20 %alive = icmp ne i8 %one, 0\n\
             \x20 br i1 %alive, label %drop, label %next\n\
             drop:\n\
             \x20 %off = mul i64 %i, {size}\n\
             \x20 %addr = getelementptr i8, ptr %data, i64 %off\n\
             \x20 call void @{drop_sym}(ptr %addr)\n\
             \x20 br label %next\n\
             next:\n\
             \x20 %inext = add i64 %i, 1\n\
             \x20 br label %loop\n\
             done:\n\
             \x20 ret void\n\
             }}\n\n"
        ));
    }
    // 第 258 轮：`vec_reverse` helper——原地反转：i 从 0、j 从 len-1-i，i<j 时用栈缓冲交换
    // 元素字节（{size} 为元素步长；任意 T 通用；不分配、不析构）。
    for id in reverses {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define void @__man_vec_reverse_{id}(ptr %v) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %tmp = alloca [{size} x i8], align 1\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n\
             \x20 %last = sub i64 %len, 1\n\
             \x20 %j = sub i64 %last, %i\n\
             \x20 %rem = sub i64 %len, %i\n\
             \x20 %gt1 = icmp ugt i64 %rem, 1\n\
             \x20 %ltj = icmp ult i64 %i, %j\n\
             \x20 %more = and i1 %gt1, %ltj\n\
             \x20 br i1 %more, label %body, label %done\n\
             body:\n\
             \x20 %offi = mul i64 %i, {size}\n\
             \x20 %pi = getelementptr i8, ptr %datap, i64 %offi\n\
             \x20 %offj = mul i64 %j, {size}\n\
             \x20 %pj = getelementptr i8, ptr %datap, i64 %offj\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %tmp, ptr %pi, i64 {size}, i1 false)\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %pi, ptr %pj, i64 {size}, i1 false)\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %pj, ptr %tmp, i64 {size}, i1 false)\n\
             \x20 %bi = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %i)\n\
             \x20 %bj = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %j)\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %i, i1 %bj)\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %j, i1 %bi)\n\
             \x20 br label %next\n\
             next:\n\
             \x20 %inext = add i64 %i, 1\n\
             \x20 br label %loop\n\
             done:\n\
             \x20 ret void\n\
             }}\n\n"
        ));
    }
    // 第 258 轮：`vec_drain` helper——`0 <= start <= end <= len` 否则 panic；owned 元素在
    // `[start, end)` 内逐个析构（`__man_drop_<id>`，仅 needs_drop 类型）；memmove 尾部左移；改 len。
    for id in drains {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        let owned = types.data(elem).needs_drop(types);
        let drop_sym = drop_symbol(elem);
        let drop_part = if owned {
            format!(
                "  br label %dloop\n\
                 dloop:\n\
                 \x20 %di = phi i64 [ %start, %ok ], [ %dinext, %dnext ]\n\
                 \x20 %dcond = icmp ult i64 %di, %end\n\
                 \x20 br i1 %dcond, label %dbody, label %ddone\n\
                 dbody:\n\
                 \x20 %doff = mul i64 %di, {size}\n\
                 \x20 %daddr = getelementptr i8, ptr %datap, i64 %doff\n\
                 \x20 %dalive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %di)\n\
                 \x20 br i1 %dalive, label %ddrop, label %dnext\n\
                 ddrop:\n\
                 \x20 call void @{drop_sym}(ptr %daddr)\n\
                 \x20 br label %dnext\n\
                 dnext:\n\
                 \x20 %dinext = add i64 %di, 1\n\
                 \x20 br label %dloop\n\
                 ddone:\n"
            )
        } else {
            String::new()
        };
        out.push_str(&format!(
            "define void @__man_vec_drain_{id}(ptr %v, i64 %start, i64 %end) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %bad1 = icmp ugt i64 %start, %end\n\
             \x20 %bad2 = icmp ugt i64 %end, %len\n\
             \x20 %bad = or i1 %bad1, %bad2\n\
             \x20 br i1 %bad, label %trap, label %ok\n\
             ok:\n\
             \x20 %datap = load ptr, ptr %v\n\
             {drop_part}\
             \x20 %off_s = mul i64 %start, {size}\n\
             \x20 %dst = getelementptr i8, ptr %datap, i64 %off_s\n\
             \x20 %off_e = mul i64 %end, {size}\n\
             \x20 %src = getelementptr i8, ptr %datap, i64 %off_e\n\
             \x20 %tail = sub i64 %len, %end\n\
             \x20 %cnt = mul i64 %tail, {size}\n\
             \x20 %empty = icmp eq i64 %cnt, 0\n\
             \x20 br i1 %empty, label %noshift, label %shift\n\
             shift:\n\
             \x20 call void @llvm.memmove.p0.p0.i64(ptr %dst, ptr %src, i64 %cnt, i1 false)\n\
             \x20 br label %noshift\n\
             noshift:\n\
             \x20 call void @__man_vec_bits_move_left_{id}(ptr %v, i64 %start, i64 %end, i64 %tail)\n\
             \x20 %removed = sub i64 %end, %start\n\
             \x20 %newlen = sub i64 %len, %removed\n\
             \x20 store i64 %newlen, ptr %lenp\n\
             \x20 ret void\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n\n"
        ));
    }
    // 第 258 轮：`vec_truncate` helper——`new_len >= len` no-op；否则析构 `[new_len, len)` 并 len=new_len。
    for id in truncates {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        let owned = types.data(elem).needs_drop(types);
        let drop_sym = drop_symbol(elem);
        let drop_tail = if owned {
            format!(
                "  br label %dloop\n\
                 dloop:\n\
                 \x20 %di = phi i64 [ %new_len, %doit ], [ %dinext, %dnext ]\n\
                 \x20 %dcond = icmp ult i64 %di, %len\n\
                 \x20 br i1 %dcond, label %dbody, label %ddone\n\
                 dbody:\n\
                 \x20 %doff = mul i64 %di, {size}\n\
                 \x20 %daddr = getelementptr i8, ptr %datap, i64 %doff\n\
                 \x20 %dalive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %di)\n\
                 \x20 br i1 %dalive, label %ddrop, label %dnext\n\
                 ddrop:\n\
                 \x20 call void @{drop_sym}(ptr %daddr)\n\
                 \x20 br label %dnext\n\
                 dnext:\n\
                 \x20 %dinext = add i64 %di, 1\n\
                 \x20 br label %dloop\n\
                 ddone:\n"
            )
        } else {
            String::new()
        };
        out.push_str(&format!(
            "define void @__man_vec_truncate_{id}(ptr %v, i64 %new_len) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %noop = icmp uge i64 %new_len, %len\n\
             \x20 br i1 %noop, label %ret, label %doit\n\
             doit:\n\
             \x20 %datap = load ptr, ptr %v\n\
             {drop_tail}\
             \x20 store i64 %new_len, ptr %lenp\n\
             \x20 br label %ret\n\
             ret:\n\
             \x20 ret void\n\
             }}\n\n"
        ));
    }
    // 第 260 轮：`vec_retain` helper——`pred: ptr` 是 `fn(T) -> bool` 的 fn 指针（返回 i8 0/1）；
    // 双指针原地稳定筛选（i 读、w 写；w <= i）：pred 为真则保留到 w 并 w++；最后 len = w。
    // 仅 Copy 元素（checker 保证），不分配、不析构。
    for id in retains {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define void @__man_vec_retain_{id}(ptr %v, ptr %pred) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n\
             \x20 %w = phi i64 [ 0, %entry ], [ %wnext, %next ]\n\
             \x20 %done = icmp uge i64 %i, %len\n\
             \x20 br i1 %done, label %fin, label %body\n\
             body:\n\
             \x20 %offi = mul i64 %i, {size}\n\
             \x20 %pi = getelementptr i8, ptr %datap, i64 %offi\n\
             \x20 %val = load {ty}, ptr %pi, align 1\n\
             \x20 %keep8 = call i8 %pred({ty} %val)\n\
             \x20 %keep = icmp ne i8 %keep8, 0\n\
             \x20 br i1 %keep, label %store, label %next\n\
             store:\n\
             \x20 %offw = mul i64 %w, {size}\n\
             \x20 %pw = getelementptr i8, ptr %datap, i64 %offw\n\
             \x20 store {ty} %val, ptr %pw, align 1\n\
             \x20 %w1 = add i64 %w, 1\n\
             \x20 br label %next\n\
             next:\n\
             \x20 %wnext = phi i64 [ %w1, %store ], [ %w, %body ]\n\
             \x20 %inext = add i64 %i, 1\n\
             \x20 br label %loop\n\
             fin:\n\
             \x20 store i64 %w, ptr %lenp\n\
             \x20 ret void\n\
             }}\n\n"
        ));
    }
    // 第 260 轮：`vec_swap_remove(v, index) -> T` helper——`index < len` 否则 panic；取出 index 处
    // 元素返回；若 index != len-1 把最后一个元素搬到 index；len-1；不分配、不析构（owned move 语义）。
    for id in swap_removes {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define {ty} @__man_vec_swap_remove_{id}(ptr %v, i64 %idx) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %oob = icmp uge i64 %idx, %len\n\
             \x20 br i1 %oob, label %trap, label %ok\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 %alive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %idx)\n\
             \x20 br i1 %alive, label %go, label %trap\n\
             go:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %offi = mul i64 %idx, {size}\n\
             \x20 %pi = getelementptr i8, ptr %datap, i64 %offi\n\
             \x20 %val = load {ty}, ptr %pi, align 1\n\
             \x20 br label %find\n\
             find:\n\
             \x20 %j = phi i64 [ %len, %go ], [ %jm1, %fnext ]\n\
             \x20 %jz = icmp eq i64 %j, 0\n\
             \x20 br i1 %jz, label %finempty, label %fchk\n\
             fnext:\n\
             \x20 %jm1 = sub i64 %j, 1\n\
             \x20 br label %find\n\
             fchk:\n\
             \x20 %jm1b = sub i64 %j, 1\n\
             \x20 %ja = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %jm1b)\n\
             \x20 br i1 %ja, label %found, label %fnext\n\
             found:\n\
             \x20 %jlast = sub i64 %j, 1\n\
             \x20 %isidx = icmp eq i64 %jlast, %idx\n\
             \x20 br i1 %isidx, label %fin, label %move\n\
             move:\n\
             \x20 %offl = mul i64 %jlast, {size}\n\
             \x20 %pl = getelementptr i8, ptr %datap, i64 %offl\n\
             \x20 %lastv = load {ty}, ptr %pl, align 1\n\
             \x20 store {ty} %lastv, ptr %pi, align 1\n\
             \x20 br label %fin\n\
             fin:\n\
             \x20 store i64 %jlast, ptr %lenp\n\
             \x20 ret {ty} %val\n\
             finempty:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n\n"
        ));
    }
    // 第 261 轮：`vec_sort` helper——原地插入排序（稳定：相等不换位）；仅整数/`char`/`&str`
    //（checker 保证）；整数按符号性 sgt/ugt，`char` 按码位 ugt，`&str` 调 `@__man_str_cmp` 按内容
    // 字节序；不分配、不析构。`i` 从 1 扫到 len；`key` 取出后把更大元素右移一位，再落位。
    for id in sorts {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        let cmp = match types.data(elem) {
            l_types::TyData::Int { signed: true, .. } => {
                format!("  %gt = icmp sgt {ty} %prev, %key\n")
            }
            l_types::TyData::Int { .. } | l_types::TyData::Char => {
                format!("  %gt = icmp ugt {ty} %prev, %key\n")
            }
            // B6-R9（GL-11c）：`bool` 占 1 字节（i8，值 0/1）→ 无符号比较实现 false < true。
            l_types::TyData::Bool => format!("  %gt = icmp ugt {ty} %prev, %key\n"),
            // B6-R12（GL-11c）：浮点排序总序——**NaN 最大（排最后）**；-0.0 与 +0.0 比较相等（不换位，稳定）；
            // 其余按数值升序（`fcmp ogt`）。`gt = (prev 是 NaN 且 key 非 NaN) 或 (两者都非 NaN 且 prev > key)`。
            l_types::TyData::Float { .. } => format!(
                "  %pn = fcmp uno {ty} %prev, %prev\n\
                 \x20 %kn = fcmp uno {ty} %key, %key\n\
                 \x20 %pgt = fcmp ogt {ty} %prev, %key\n\
                 \x20 %nk = xor i1 %kn, true\n\
                 \x20 %np = xor i1 %pn, true\n\
                 \x20 %both = and i1 %np, %nk\n\
                 \x20 %a = and i1 %pn, %nk\n\
                 \x20 %b = and i1 %both, %pgt\n\
                 \x20 %gt = or i1 %a, %b\n"
            ),
            // B6-R10（GL-11c）：`String` = { ptr, len, cap }（24B）→ 取 ptr/len 调 `__man_str_cmp` 按内容字节序
            //（与 `&str` 元素同序；相等不换位保持稳定；只搬移 24B 元素，不分配/不析构）。
            l_types::TyData::String => "  %pd = extractvalue { i8*, i64, i64 } %prev, 0\n\
                 \x20 %pl = extractvalue { i8*, i64, i64 } %prev, 1\n\
                 \x20 %kd = extractvalue { i8*, i64, i64 } %key, 0\n\
                 \x20 %kl = extractvalue { i8*, i64, i64 } %key, 1\n\
                 \x20 %c = call i32 @__man_str_cmp(ptr %pd, i64 %pl, ptr %kd, i64 %kl)\n\
                 \x20 %gt = icmp sgt i32 %c, 0\n"
                .to_string(),
            l_types::TyData::Ref { inner, .. }
                if matches!(types.data(*inner), l_types::TyData::Str) =>
            {
                "  %pd = extractvalue { i8*, i64 } %prev, 0\n\
                 \x20 %pl = extractvalue { i8*, i64 } %prev, 1\n\
                 \x20 %kd = extractvalue { i8*, i64 } %key, 0\n\
                 \x20 %kl = extractvalue { i8*, i64 } %key, 1\n\
                 \x20 %c = call i32 @__man_str_cmp(ptr %pd, i64 %pl, ptr %kd, i64 %kl)\n\
                 \x20 %gt = icmp sgt i32 %c, 0\n"
                    .to_string()
            }
            _ => format!("  %gt = icmp sgt {ty} %prev, %key\n"),
        };
        out.push_str(&format!(
            "define void @__man_vec_sort_{id}(ptr %v) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %small = icmp ult i64 %len, 2\n\
             \x20 br i1 %small, label %ret, label %outer_init\n\
             outer_init:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 br label %outer\n\
             outer:\n\
             \x20 %i = phi i64 [ 1, %outer_init ], [ %inext, %outer_next ]\n\
             \x20 %odone = icmp uge i64 %i, %len\n\
             \x20 br i1 %odone, label %ret, label %loadkey\n\
             loadkey:\n\
             \x20 %offi = mul i64 %i, {size}\n\
             \x20 %pi = getelementptr i8, ptr %datap, i64 %offi\n\
             \x20 %key = load {ty}, ptr %pi, align 1\n\
             \x20 br label %inner\n\
             inner:\n\
             \x20 %j = phi i64 [ %i, %loadkey ], [ %jprev, %shift ]\n\
             \x20 %jzero = icmp eq i64 %j, 0\n\
             \x20 br i1 %jzero, label %place, label %cmp\n\
             cmp:\n\
             \x20 %jm1 = sub i64 %j, 1\n\
             \x20 %offp = mul i64 %jm1, {size}\n\
             \x20 %pp = getelementptr i8, ptr %datap, i64 %offp\n\
             \x20 %prev = load {ty}, ptr %pp, align 1\n\
             {cmp}\
             \x20 br i1 %gt, label %shift, label %place\n\
             shift:\n\
             \x20 %offj = mul i64 %j, {size}\n\
             \x20 %pj = getelementptr i8, ptr %datap, i64 %offj\n\
             \x20 store {ty} %prev, ptr %pj, align 1\n\
             \x20 %jprev = sub i64 %j, 1\n\
             \x20 br label %inner\n\
             place:\n\
             \x20 %offf = mul i64 %j, {size}\n\
             \x20 %pf = getelementptr i8, ptr %datap, i64 %offf\n\
             \x20 store {ty} %key, ptr %pf, align 1\n\
             \x20 br label %outer_next\n\
             outer_next:\n\
             \x20 %inext = add i64 %i, 1\n\
             \x20 br label %outer\n\
             ret:\n\
             \x20 ret void\n\
             }}\n\n"
        ));
    }
    // 第 263 轮：`vec_contains`/`vec_position` helper——线性扫描；元素仅整数/`bool`/`char`/`&str`
    //（checker 保证）。标量 `icmp eq {ty} %val, %x`；`&str` 用 `@__man_str_eq` 按内容；只读、无分配。
    // contains 返回 i1；position 返回首个匹配下标（i64）或 -1。
    // B5-R18：`vec_binary_search(v, x)`——升序二分（lo/hi；mid=(lo+hi)/2；val<x → lo=mid+1；val>x → hi=mid；
    // 相等 → 返回 mid；lo>=hi → -1）。只读、不分配；比较规则与 `vec_sort`/`vec_position` 一致
    //（整数按符号性 slt/sgt；无符号/char/bool 按 ult/ugt；`&str` 用 `@__man_str_cmp` 按字节序）。
    for id in bsearches {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        let is_str = matches!(
            types.data(elem),
            l_types::TyData::Ref { inner, .. }
                if matches!(types.data(*inner), l_types::TyData::Str)
        );
        let is_string = matches!(types.data(elem), l_types::TyData::String);
        let is_float = matches!(types.data(elem), l_types::TyData::Float { .. });
        let x_ty = if is_string {
            "{ i8*, i64 }".to_string()
        } else {
            ty.clone()
        };
        let xprep = if is_str || is_string {
            "  %xd = extractvalue { i8*, i64 } %x, 0\n\
             \x20 %xl = extractvalue { i8*, i64 } %x, 1\n"
                .to_string()
        } else {
            String::new()
        };
        let cmp = if is_str {
            "  %ed = extractvalue { i8*, i64 } %val, 0\n\
             \x20 %el = extractvalue { i8*, i64 } %val, 1\n\
             \x20 %c = call i32 @__man_str_cmp(ptr %ed, i64 %el, ptr %xd, i64 %xl)\n\
             \x20 %lt = icmp slt i32 %c, 0\n\
             \x20 %gt = icmp sgt i32 %c, 0\n"
                .to_string()
        } else if is_string {
            // B6-R11：String 元素 {ptr,len,cap} 按内容比较（同 &str）；x 为 &str。
            "  %ed = extractvalue { i8*, i64, i64 } %val, 0\n\
             \x20 %el = extractvalue { i8*, i64, i64 } %val, 1\n\
             \x20 %c = call i32 @__man_str_cmp(ptr %ed, i64 %el, ptr %xd, i64 %xl)\n\
             \x20 %lt = icmp slt i32 %c, 0\n\
             \x20 %gt = icmp sgt i32 %c, 0\n"
                .to_string()
        } else if is_float {
            // B6-R13（GL-11c）：浮点二分按 R12 排序总序（NaN 最大；-0/+0 相等）：
            // lt = (val 非 NaN ∧ key NaN) ∨ (都非 NaN ∧ val < key)；gt = (val NaN ∧ key 非 NaN) ∨ (都非 NaN ∧ val > key)。
            format!(
                "  %vn = fcmp uno {ty} %val, %val\n\
                 \x20 %xn = fcmp uno {ty} %x, %x\n\
                 \x20 %nv = xor i1 %vn, true\n\
                 \x20 %nx = xor i1 %xn, true\n\
                 \x20 %both = and i1 %nv, %nx\n\
                 \x20 %vlt = fcmp olt {ty} %val, %x\n\
                 \x20 %vgt = fcmp ogt {ty} %val, %x\n\
                 \x20 %b = and i1 %nv, %xn\n\
                 \x20 %a = and i1 %vn, %nx\n\
                 \x20 %blt = and i1 %both, %vlt\n\
                 \x20 %bgt = and i1 %both, %vgt\n\
                 \x20 %lt = or i1 %blt, %b\n\
                 \x20 %gt = or i1 %bgt, %a\n"
            )
        } else if matches!(types.data(elem), l_types::TyData::Int { signed: true, .. }) {
            format!("  %lt = icmp slt {ty} %val, %x\n  %gt = icmp sgt {ty} %val, %x\n")
        } else {
            format!("  %lt = icmp ult {ty} %val, %x\n  %gt = icmp ugt {ty} %val, %x\n")
        };
        out.push_str(&format!(
            "define i64 @__man_vec_bsearch_{id}(ptr %v, {x_ty} %x) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %datap = load ptr, ptr %v\n\
             {xprep}\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %lo = phi i64 [ 0, %entry ], [ %lo_next, %left ], [ %lo, %right ]\n\
             \x20 %hi = phi i64 [ %len, %entry ], [ %hi, %left ], [ %mid, %right ]\n\
             \x20 %done = icmp uge i64 %lo, %hi\n\
             \x20 br i1 %done, label %miss, label %body\n\
             body:\n\
             \x20 %sum = add i64 %lo, %hi\n\
             \x20 %mid = lshr i64 %sum, 1\n\
             \x20 %off = mul i64 %mid, {size}\n\
             \x20 %p = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %val = load {ty}, ptr %p, align 1\n\
             {cmp}\
             \x20 br i1 %lt, label %left, label %chk_gt\n\
             chk_gt:\n\
             \x20 br i1 %gt, label %right, label %found\n\
             left:\n\
             \x20 %lo_next = add i64 %mid, 1\n\
             \x20 br label %loop\n\
             right:\n\
             \x20 br label %loop\n\
             found:\n\
             \x20 ret i64 %mid\n\
             miss:\n\
             \x20 ret i64 -1\n\
             }}\n\n"
        ));
    }
    for id in contains {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        let is_str = matches!(
            types.data(elem),
            l_types::TyData::Ref { inner, .. }
                if matches!(types.data(*inner), l_types::TyData::Str)
        );
        let is_string = matches!(types.data(elem), l_types::TyData::String);
        let is_float = matches!(types.data(elem), l_types::TyData::Float { .. });
        let x_ty = if is_string {
            "{ i8*, i64 }".to_string()
        } else {
            ty.clone()
        };
        let xprep = if is_str || is_string {
            "  %xd = extractvalue { i8*, i64 } %x, 0\n\
             \x20 %xl = extractvalue { i8*, i64 } %x, 1\n"
                .to_string()
        } else {
            String::new()
        };
        let cmp = if is_str {
            "  %ed = extractvalue { i8*, i64 } %val, 0\n\
             \x20 %el = extractvalue { i8*, i64 } %val, 1\n\
             \x20 %eq = call i1 @__man_str_eq(ptr %ed, i64 %el, ptr %xd, i64 %xl)\n"
                .to_string()
        } else if is_string {
            "  %ed = extractvalue { i8*, i64, i64 } %val, 0\n\
             \x20 %el = extractvalue { i8*, i64, i64 } %val, 1\n\
             \x20 %eq = call i1 @__man_str_eq(ptr %ed, i64 %el, ptr %xd, i64 %xl)\n"
                .to_string()
        } else if is_float {
            // B6-R13（GL-11c）：浮点相等用 IEEE `fcmp oeq`（-0/+0 相等；NaN 不等于 NaN）。
            format!("  %eq = fcmp oeq {ty} %val, %x\n")
        } else {
            format!("  %eq = icmp eq {ty} %val, %x\n")
        };
        out.push_str(&format!(
            "define i1 @__man_vec_contains_{id}(ptr %v, {x_ty} %x) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %datap = load ptr, ptr %v\n\
             {xprep}\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n\
             \x20 %done = icmp uge i64 %i, %len\n\
             \x20 br i1 %done, label %miss, label %body\n\
             body:\n\
             \x20 %off = mul i64 %i, {size}\n\
             \x20 %p = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %val = load {ty}, ptr %p, align 1\n\
             {cmp}\
             \x20 br i1 %eq, label %found, label %next\n\
             next:\n\
             \x20 %inext = add i64 %i, 1\n\
             \x20 br label %loop\n\
             found:\n\
             \x20 ret i1 true\n\
             miss:\n\
             \x20 ret i1 false\n\
             }}\n\n"
        ));
    }
    for id in positions {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        let is_str = matches!(
            types.data(elem),
            l_types::TyData::Ref { inner, .. }
                if matches!(types.data(*inner), l_types::TyData::Str)
        );
        let is_string = matches!(types.data(elem), l_types::TyData::String);
        let is_float = matches!(types.data(elem), l_types::TyData::Float { .. });
        let x_ty = if is_string {
            "{ i8*, i64 }".to_string()
        } else {
            ty.clone()
        };
        let xprep = if is_str || is_string {
            "  %xd = extractvalue { i8*, i64 } %x, 0\n\
             \x20 %xl = extractvalue { i8*, i64 } %x, 1\n"
                .to_string()
        } else {
            String::new()
        };
        let cmp = if is_str {
            "  %ed = extractvalue { i8*, i64 } %val, 0\n\
             \x20 %el = extractvalue { i8*, i64 } %val, 1\n\
             \x20 %eq = call i1 @__man_str_eq(ptr %ed, i64 %el, ptr %xd, i64 %xl)\n"
                .to_string()
        } else if is_string {
            "  %ed = extractvalue { i8*, i64, i64 } %val, 0\n\
             \x20 %el = extractvalue { i8*, i64, i64 } %val, 1\n\
             \x20 %eq = call i1 @__man_str_eq(ptr %ed, i64 %el, ptr %xd, i64 %xl)\n"
                .to_string()
        } else if is_float {
            // B6-R13（GL-11c）：浮点相等用 IEEE `fcmp oeq`（-0/+0 相等；NaN 不等于 NaN）。
            format!("  %eq = fcmp oeq {ty} %val, %x\n")
        } else {
            format!("  %eq = icmp eq {ty} %val, %x\n")
        };
        out.push_str(&format!(
            "define i64 @__man_vec_position_{id}(ptr %v, {x_ty} %x) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %datap = load ptr, ptr %v\n\
             {xprep}\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %i = phi i64 [ 0, %entry ], [ %inext, %next ]\n\
             \x20 %done = icmp uge i64 %i, %len\n\
             \x20 br i1 %done, label %miss, label %body\n\
             body:\n\
             \x20 %off = mul i64 %i, {size}\n\
             \x20 %p = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %val = load {ty}, ptr %p, align 1\n\
             {cmp}\
             \x20 br i1 %eq, label %found, label %next\n\
             next:\n\
             \x20 %inext = add i64 %i, 1\n\
             \x20 br label %loop\n\
             found:\n\
             \x20 ret i64 %i\n\
             miss:\n\
             \x20 ret i64 -1\n\
             }}\n\n"
        ));
    }
    // 第 227 轮：`vec_insert` helper——`0 <= idx <= len`；必要时倍增增长（malloc 失败 panic）；
    // 把 `[idx..len)` 右移一位（memmove，move 语义对 owned 元素安全），在 idx 存入 val，len+1。
    for id in inserts {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define void @__man_vec_insert_{id}(ptr %v, i64 %idx, {ty} %val) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %oob = icmp ugt i64 %idx, %len\n\
             \x20 br i1 %oob, label %trap, label %ok\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %cap = load i64, ptr %capp\n\
             \x20 %need = icmp uge i64 %len, %cap\n\
             \x20 br i1 %need, label %grow, label %shift\n\
             grow:\n\
             \x20 %cap2 = mul i64 %cap, 2\n\
             \x20 %small = icmp ult i64 %cap2, 4\n\
             \x20 %newcap = select i1 %small, i64 4, i64 %cap2\n\
             \x20 %bytes = mul i64 %newcap, {size}\n\
             \x20 %bt = add i64 %newcap, 7\n\
             \x20 %bb = lshr i64 %bt, 3\n\
             \x20 %bytes2 = add i64 %bytes, %bb\n\
             \x20 %buf = call ptr @malloc(i64 %bytes2)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %bail, label %copy\n\
             copy:\n\
             \x20 %oldp = load ptr, ptr %v\n\
             \x20 %nbytes = mul i64 %len, {size}\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %nbytes, i1 false)\n\
             \x20 store ptr %buf, ptr %v\n\
             \x20 store i64 %newcap, ptr %capp\n\
             \x20 call void @__man_vec_bits_migrate_{id}(ptr %v, ptr %oldp, i64 %cap, i64 %len)\n\
             \x20 call void @free(ptr %oldp)\n\
             \x20 br label %shift\n\
             shift:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %off = mul i64 %idx, {size}\n\
             \x20 %src = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %idxp1 = add i64 %idx, 1\n\
             \x20 %off2 = mul i64 %idxp1, {size}\n\
             \x20 %dst = getelementptr i8, ptr %datap, i64 %off2\n\
             \x20 %cnt = sub i64 %len, %idx\n\
             \x20 %shbytes = mul i64 %cnt, {size}\n\
             \x20 call void @llvm.memmove.p0.p0.i64(ptr %dst, ptr %src, i64 %shbytes, i1 false)\n\
             \x20 call void @__man_vec_bits_shift_right_{id}(ptr %v, i64 %idx, i64 %len)\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %idx, i1 true)\n\
             \x20 store {ty} %val, ptr %src, align 1\n\
             \x20 %newlen = add i64 %len, 1\n\
             \x20 store i64 %newlen, ptr %lenp\n\
             \x20 ret void\n\
             bail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n\n"
        ));
    }
    // 第 227 轮：`vec_remove` helper——`idx < len`；取出 idx 处值（返回给调用方 = move 出），
    // 把 `[idx+1..len)` 左移一位（memmove），len-1。
    for id in removes {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define {ty} @__man_vec_remove_{id}(ptr %v, i64 %idx) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %oob = icmp uge i64 %idx, %len\n\
             \x20 br i1 %oob, label %trap, label %ok\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 %alive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %idx)\n\
             \x20 br i1 %alive, label %go, label %trap\n\
             go:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %off = mul i64 %idx, {size}\n\
             \x20 %addr = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %val = load {ty}, ptr %addr, align 1\n\
             \x20 %idxp1 = add i64 %idx, 1\n\
             \x20 %off2 = mul i64 %idxp1, {size}\n\
             \x20 %src = getelementptr i8, ptr %datap, i64 %off2\n\
             \x20 %cnt = sub i64 %len, %idxp1\n\
             \x20 %shbytes = mul i64 %cnt, {size}\n\
             \x20 call void @llvm.memmove.p0.p0.i64(ptr %addr, ptr %src, i64 %shbytes, i1 false)\n\
             \x20 call void @__man_vec_bits_move_left_{id}(ptr %v, i64 %idx, i64 %idxp1, i64 %cnt)\n\
             \x20 %newlen = sub i64 %len, 1\n\
             \x20 store i64 %newlen, ptr %lenp\n\
             \x20 ret {ty} %val\n\
             }}\n\n"
        ));
    }
    // 第 234 轮：`vec_reserve` helper——确保 `cap >= len + additional`；`len + additional` 溢出 panic；
    // 容量不足时循环倍增（`cap*2`，最小 4）再 malloc+memcpy+free，失败 panic；容量够则不分配。
    for id in reserves {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define void @__man_vec_reserve_{id}(ptr %v, i64 %add) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %max = xor i64 %len, -1\n\
             \x20 %ovf = icmp ugt i64 %add, %max\n\
             \x20 br i1 %ovf, label %trap, label %ok\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 %need = add i64 %len, %add\n\
             \x20 %cap = load i64, ptr %capp\n\
             \x20 br label %loop\n\
             loop:\n\
             \x20 %cur = phi i64 [ %cap, %ok ], [ %nc, %grow ]\n\
             \x20 %enough = icmp uge i64 %cur, %need\n\
             \x20 br i1 %enough, label %done, label %grow\n\
             grow:\n\
             \x20 %c2 = mul i64 %cur, 2\n\
             \x20 %small = icmp ult i64 %c2, 4\n\
             \x20 %nc = select i1 %small, i64 4, i64 %c2\n\
             \x20 br label %loop\n\
             done:\n\
             \x20 %same = icmp eq i64 %cur, %cap\n\
             \x20 br i1 %same, label %ret, label %realloc\n\
             realloc:\n\
             \x20 %bytes = mul i64 %cur, {size}\n\
             \x20 %bt = add i64 %cur, 7\n\
             \x20 %bb = lshr i64 %bt, 3\n\
             \x20 %bytes2 = add i64 %bytes, %bb\n\
             \x20 %buf = call ptr @malloc(i64 %bytes2)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %bail, label %copy\n\
             copy:\n\
             \x20 %oldp = load ptr, ptr %v\n\
             \x20 %nbytes = mul i64 %len, {size}\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %nbytes, i1 false)\n\
             \x20 store ptr %buf, ptr %v\n\
             \x20 store i64 %cur, ptr %capp\n\
             \x20 call void @__man_vec_bits_migrate_{id}(ptr %v, ptr %oldp, i64 %cap, i64 %len)\n\
             \x20 call void @free(ptr %oldp)\n\
             \x20 br label %ret\n\
             ret:\n\
             \x20 ret void\n\
             bail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n\n"
        ));
    }
    // 第 245 轮：`vec_try_reserve` helper——像 reserve 但**不 panic**：`len + add` 溢出 /
    // 容量倍增溢出 / 字节数溢出 / malloc 失败 → 返回 i1 false（Vec 不变）；成功 true。
    for id in try_reserves {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        let size1 = size + 1;
        out.push_str(&format!(
            "define i1 @__man_vec_try_reserve_{id}(ptr %v, i64 %add) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %max = xor i64 %len, -1\n\
             \x20 %ovf = icmp ugt i64 %add, %max\n\
             \x20 br i1 %ovf, label %fail, label %ok\n\
             ok:\n\
             \x20 %need = add i64 %len, %add\n\
             \x20 %cap = load i64, ptr %capp\n\
             \x20 %enough = icmp uge i64 %cap, %need\n\
             \x20 br i1 %enough, label %succ, label %grow\n\
             grow:\n\
             \x20 %half = icmp ugt i64 %cap, 9223372036854775807\n\
             \x20 %c2 = mul i64 %cap, 2\n\
             \x20 %c2s = select i1 %half, i64 %need, i64 %c2\n\
             \x20 %use_c2 = icmp ugt i64 %c2s, %need\n\
             \x20 %tgt = select i1 %use_c2, i64 %c2s, i64 %need\n\
             \x20 %small = icmp ult i64 %tgt, 4\n\
             \x20 %newcap = select i1 %small, i64 4, i64 %tgt\n\
             \x20 %maxb = udiv i64 -1, {size1}\n\
             \x20 %bovf = icmp ugt i64 %newcap, %maxb\n\
             \x20 br i1 %bovf, label %fail, label %alloc\n\
             alloc:\n\
             \x20 %bytes = mul i64 %newcap, {size}\n\
             \x20 %bt = add i64 %newcap, 7\n\
             \x20 %bb = lshr i64 %bt, 3\n\
             \x20 %bytes2 = add i64 %bytes, %bb\n\
             \x20 %buf = call ptr @malloc(i64 %bytes2)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %fail, label %copy\n\
             copy:\n\
             \x20 %oldp = load ptr, ptr %v\n\
             \x20 %nbytes = mul i64 %len, {size}\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp, i64 %nbytes, i1 false)\n\
             \x20 store ptr %buf, ptr %v\n\
             \x20 store i64 %newcap, ptr %capp\n\
             \x20 call void @__man_vec_bits_migrate_{id}(ptr %v, ptr %oldp, i64 %cap, i64 %len)\n\
             \x20 call void @free(ptr %oldp)\n\
             \x20 br label %succ\n\
             succ:\n\
             \x20 ret i1 true\n\
             fail:\n\
             \x20 ret i1 false\n\
             }}\n\n"
        ));
    }
    // 2027-01-02 GL-11c/GL-08：`vec_try_push(v, x) -> bool` helper——先 `vec_try_reserve(v, 1)`
    // （失败 false 且 Vec 不变）；成功把元素写到 len 处并 len+1，返回 true（仅 Copy/纯数据元素）。
    for id in try_pushes {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define i1 @__man_vec_try_push_{id}(ptr %v, {ty} %val) {{\n\
             entry:\n\
             \x20 %ok = call i1 @__man_vec_try_reserve_{id}(ptr %v, i64 1)\n\
             \x20 br i1 %ok, label %push, label %fail\n\
             push:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %off = mul i64 %len, {size}\n\
             \x20 %dst = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 store {ty} %val, ptr %dst\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %len, i1 true)\n\
             \x20 %newlen = add i64 %len, 1\n\
             \x20 store i64 %newlen, ptr %lenp\n\
             \x20 ret i1 true\n\
             fail:\n\
             \x20 ret i1 false\n\
             }}\n\n"
        ));
    }
    // 第 234 轮：`vec_shrink_to_fit` helper——`cap > len` 时：`len == 0` 释放缓冲（ptr=null, cap=0）；
    // 否则 malloc(len*size)+memcpy+free 并 cap=len（失败 panic）；`cap <= len` 不动。
    for id in shrinks {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define void @__man_vec_shrink_{id}(ptr %v) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %capp = getelementptr i8, ptr %v, i64 16\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %cap = load i64, ptr %capp\n\
             \x20 %need = icmp ugt i64 %cap, %len\n\
             \x20 br i1 %need, label %shrink, label %ret\n\
             shrink:\n\
             \x20 %zero = icmp eq i64 %len, 0\n\
             \x20 br i1 %zero, label %empty, label %alloc\n\
             empty:\n\
             \x20 %oldp = load ptr, ptr %v\n\
             \x20 call void @free(ptr %oldp)\n\
             \x20 store ptr null, ptr %v\n\
             \x20 store i64 0, ptr %capp\n\
             \x20 br label %ret\n\
             alloc:\n\
             \x20 %bytes = mul i64 %len, {size}\n\
             \x20 %bt = add i64 %len, 7\n\
             \x20 %bb = lshr i64 %bt, 3\n\
             \x20 %bytes2 = add i64 %bytes, %bb\n\
             \x20 %buf = call ptr @malloc(i64 %bytes2)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %bail, label %copy\n\
             copy:\n\
             \x20 %oldp2 = load ptr, ptr %v\n\
             \x20 call void @llvm.memcpy.p0.p0.i64(ptr %buf, ptr %oldp2, i64 %bytes, i1 false)\n\
             \x20 store ptr %buf, ptr %v\n\
             \x20 store i64 %len, ptr %capp\n\
             \x20 call void @__man_vec_bits_migrate_{id}(ptr %v, ptr %oldp2, i64 %cap, i64 %len)\n\
             \x20 call void @free(ptr %oldp2)\n\
             \x20 br label %ret\n\
             ret:\n\
             \x20 ret void\n\
             bail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n\n"
        ));
    }
    // 第 236 轮：`vec_with_capacity` helper——`n == 0` → `{null,0,0}`（不分配）；否则
    // `n > usize::MAX / size` 或 malloc 失败 → panic；成功 → `{buf, 0, n}`（len=0、cap=n）。
    for id in with_caps {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        let max_elems = u64::MAX / (size + 1);
        out.push_str(&format!(
            "define {{ ptr, i64, i64 }} @__man_vec_with_capacity_{id}(i64 %n) {{\n\
             entry:\n\
             \x20 %zero = icmp eq i64 %n, 0\n\
             \x20 br i1 %zero, label %empty, label %check\n\
             check:\n\
             \x20 %ovf = icmp ugt i64 %n, {max_elems}\n\
             \x20 br i1 %ovf, label %bail, label %alloc\n\
             empty:\n\
             \x20 ret {{ ptr, i64, i64 }} zeroinitializer\n\
             alloc:\n\
             \x20 %bytes = mul i64 %n, {size}\n\
             \x20 %bt = add i64 %n, 7\n\
             \x20 %bb = lshr i64 %bt, 3\n\
             \x20 %bytes2 = add i64 %bytes, %bb\n\
             \x20 %buf = call ptr @malloc(i64 %bytes2)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %bail, label %ok\n\
             ok:\n\
             \x20 call void @__man_vec_bits_zero_{id}(ptr %buf, i64 %n)\n\
             \x20 %v1 = insertvalue {{ ptr, i64, i64 }} zeroinitializer, ptr %buf, 0\n\
             \x20 %v2 = insertvalue {{ ptr, i64, i64 }} %v1, i64 %n, 2\n\
             \x20 ret {{ ptr, i64, i64 }} %v2\n\
             bail:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n\n"
        ));
    }
    // 2027-01-01 GL-11c：`vec_try_with_capacity` helper——可失败预分配，返回 `{ i1 ok, ptr, i64 len, i64 cap }`；
    // n==0 → ok=true、零 Vec（不分配）；n 超 usize::MAX/size 或 malloc 失败 → ok=false（**不 panic**）。
    for id in try_with_caps {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        let max_elems = u64::MAX / (size + 1);
        out.push_str(&format!(
            "define {{ i1, ptr, i64, i64 }} @__man_vec_try_with_capacity_{id}(i64 %n) {{\n\
             entry:\n\
             \x20 %zero = icmp eq i64 %n, 0\n\
             \x20 br i1 %zero, label %empty, label %check\n\
             check:\n\
             \x20 %ovf = icmp ugt i64 %n, {max_elems}\n\
             \x20 br i1 %ovf, label %fail, label %alloc\n\
             alloc:\n\
             \x20 %bytes = mul i64 %n, {size}\n\
             \x20 %bt = add i64 %n, 7\n\
             \x20 %bb = lshr i64 %bt, 3\n\
             \x20 %bytes2 = add i64 %bytes, %bb\n\
             \x20 %buf = call ptr @malloc(i64 %bytes2)\n\
             \x20 %isnull = icmp eq ptr %buf, null\n\
             \x20 br i1 %isnull, label %fail, label %ok\n\
             empty:\n\
             \x20 %e0 = insertvalue {{ i1, ptr, i64, i64 }} zeroinitializer, i1 true, 0\n\
             \x20 ret {{ i1, ptr, i64, i64 }} %e0\n\
             ok:\n\
             \x20 call void @__man_vec_bits_zero_{id}(ptr %buf, i64 %n)\n\
             \x20 %v0 = insertvalue {{ i1, ptr, i64, i64 }} zeroinitializer, i1 true, 0\n\
             \x20 %v1 = insertvalue {{ i1, ptr, i64, i64 }} %v0, ptr %buf, 1\n\
             \x20 %v2 = insertvalue {{ i1, ptr, i64, i64 }} %v1, i64 %n, 3\n\
             \x20 ret {{ i1, ptr, i64, i64 }} %v2\n\
             fail:\n\
             \x20 ret {{ i1, ptr, i64, i64 }} zeroinitializer\n\
             }}\n\n"
        ));
    }
    // 第 237 轮：`v[a..b]` 切片 helper——`a <= b && b <= len` 否则 trap；返回 `{i8*, i64}` 视图
    // （ptr = data + a*size, len = b - a）；空切片允许（a == b）。
    for id in slices {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define {{ i8*, i64 }} @__man_vec_slice_{id}(ptr %v, i64 %s, i64 %e) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %ok1 = icmp ule i64 %s, %e\n\
             \x20 %ok2 = icmp ule i64 %e, %len\n\
             \x20 %ok = and i1 %ok1, %ok2\n\
             \x20 br i1 %ok, label %chk, label %trap\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             chk:\n\
             \x20 %allok = call i1 @__man_vec_bits_range_alive_{id}(ptr %v, i64 %s, i64 %e)\n\
             \x20 br i1 %allok, label %do, label %trap\n\
             do:\n\
             \x20 %data = load ptr, ptr %v\n\
             \x20 %off = mul i64 %s, {size}\n\
             \x20 %p = getelementptr i8, ptr %data, i64 %off\n\
             \x20 %n = sub i64 %e, %s\n\
             \x20 %v1 = insertvalue {{ i8*, i64 }} zeroinitializer, ptr %p, 0\n\
             \x20 %v2 = insertvalue {{ i8*, i64 }} %v1, i64 %n, 1\n\
             \x20 ret {{ i8*, i64 }} %v2\n\
             }}\n\n"
        ));
    }
    // 2027-01-02 OQ-U-09：`v[i]` owned 移出（take）与存活查询（alive）。
    for id in takes {
        let elem = l_types::TyId(id);
        let ty = llvm_ty(types, elem);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define {ty} @__man_vec_take_{id}(ptr %v, i64 %idx) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %oob = icmp uge i64 %idx, %len\n\
             \x20 br i1 %oob, label %trap, label %ok\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 %alive = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %idx)\n\
             \x20 br i1 %alive, label %go, label %trap\n\
             go:\n\
             \x20 %datap = load ptr, ptr %v\n\
             \x20 %off = mul i64 %idx, {size}\n\
             \x20 %addr = getelementptr i8, ptr %datap, i64 %off\n\
             \x20 %val = load {ty}, ptr %addr, align 1\n\
             \x20 call void @__man_vec_bit_set_{id}(ptr %v, i64 %idx, i1 false)\n\
             \x20 ret {ty} %val\n\
             }}\n\n"
        ));
    }
    for id in alives {
        out.push_str(&format!(
            "define i1 @__man_vec_alive_{id}(ptr %v, i64 %idx) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %v, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %oob = icmp uge i64 %idx, %len\n\
             \x20 br i1 %oob, label %trap, label %ok\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             ok:\n\
             \x20 %a = call i1 @__man_vec_bit_get_{id}(ptr %v, i64 %idx)\n\
             \x20 ret i1 %a\n\
             }}\n\n"
        ));
    }
    // 第 243 轮：数组 `[T; N]` 切片 helper——`a <= b && b <= n` 否则 trap；ptr = a + s*size。
    for id in arr_slices {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define {{ i8*, i64 }} @__man_arr_slice_{id}(ptr %a, i64 %n, i64 %s, i64 %e) {{\n\
             entry:\n\
             \x20 %ok1 = icmp ule i64 %s, %e\n\
             \x20 %ok2 = icmp ule i64 %e, %n\n\
             \x20 %ok = and i1 %ok1, %ok2\n\
             \x20 br i1 %ok, label %do, label %trap\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             do:\n\
             \x20 %off = mul i64 %s, {size}\n\
             \x20 %p = getelementptr i8, ptr %a, i64 %off\n\
             \x20 %len = sub i64 %e, %s\n\
             \x20 %v1 = insertvalue {{ i8*, i64 }} zeroinitializer, ptr %p, 0\n\
             \x20 %v2 = insertvalue {{ i8*, i64 }} %v1, i64 %len, 1\n\
             \x20 ret {{ i8*, i64 }} %v2\n\
             }}\n\n"
        ));
    }
    // 第 243 轮：`&[T]`/`&mut [T]` 再切片 helper——从 `{ptr, len}` 读长度与数据指针；
    // `a <= b && b <= len` 否则 trap；ptr = data + s*size。
    for id in slice_slices {
        let elem = l_types::TyId(id);
        let size = types.layout_of(elem).size.max(1);
        out.push_str(&format!(
            "define {{ i8*, i64 }} @__man_slice_slice_{id}(ptr %sl, i64 %s, i64 %e) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %sl, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %ok1 = icmp ule i64 %s, %e\n\
             \x20 %ok2 = icmp ule i64 %e, %len\n\
             \x20 %ok = and i1 %ok1, %ok2\n\
             \x20 br i1 %ok, label %do, label %trap\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             do:\n\
             \x20 %data = load ptr, ptr %sl\n\
             \x20 %off = mul i64 %s, {size}\n\
             \x20 %p = getelementptr i8, ptr %data, i64 %off\n\
             \x20 %n = sub i64 %e, %s\n\
             \x20 %v1 = insertvalue {{ i8*, i64 }} zeroinitializer, ptr %p, 0\n\
             \x20 %v2 = insertvalue {{ i8*, i64 }} %v1, i64 %n, 1\n\
             \x20 ret {{ i8*, i64 }} %v2\n\
             }}\n\n"
        ));
    }
    // 第 244 轮：`&str`/`&mut str` 切片 helper——`a <= b <= len` 且 a/b 必须是 UTF-8 字符边界
    // （不能落在续字节 0b10xxxxxx 上），否则 panic；返回 `{ptr, len}` 子串。
    for id in str_slices {
        let elem = l_types::TyId(id);
        let _ = elem;
        out.push_str(&format!(
            "define {{ i8*, i64 }} @__man_str_slice_{id}(ptr %sl, i64 %s, i64 %e) {{\n\
             entry:\n\
             \x20 %lenp = getelementptr i8, ptr %sl, i64 8\n\
             \x20 %len = load i64, ptr %lenp\n\
             \x20 %ok1 = icmp ule i64 %s, %e\n\
             \x20 %ok2 = icmp ule i64 %e, %len\n\
             \x20 %ok = and i1 %ok1, %ok2\n\
             \x20 br i1 %ok, label %chk0, label %trap\n\
             chk0:\n\
             \x20 %data = load ptr, ptr %sl\n\
             \x20 %send = icmp eq i64 %s, %len\n\
             \x20 br i1 %send, label %pre2, label %schk\n\
             schk:\n\
             \x20 %sp = getelementptr i8, ptr %data, i64 %s\n\
             \x20 %sb = load i8, ptr %sp\n\
             \x20 %scont = and i8 %sb, -64\n\
             \x20 %sbad = icmp eq i8 %scont, -128\n\
             \x20 br i1 %sbad, label %trap, label %pre2\n\
             pre2:\n\
             \x20 %eend = icmp eq i64 %e, %len\n\
             \x20 br i1 %eend, label %do, label %echk\n\
             echk:\n\
             \x20 %ep = getelementptr i8, ptr %data, i64 %e\n\
             \x20 %eb = load i8, ptr %ep\n\
             \x20 %econt = and i8 %eb, -64\n\
             \x20 %ebad = icmp eq i8 %econt, -128\n\
             \x20 br i1 %ebad, label %trap, label %do\n\
             do:\n\
             \x20 %p = getelementptr i8, ptr %data, i64 %s\n\
             \x20 %n = sub i64 %e, %s\n\
             \x20 %v1 = insertvalue {{ i8*, i64 }} zeroinitializer, ptr %p, 0\n\
             \x20 %v2 = insertvalue {{ i8*, i64 }} %v1, i64 %n, 1\n\
             \x20 ret {{ i8*, i64 }} %v2\n\
             trap:\n\
             \x20 call void @l.panic() noreturn\n\
             \x20 unreachable\n\
             }}\n\n"
        ));
    }
}

fn escape_meta(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn is_aggregate(types: &TypeTable, ty: TyId) -> bool {
    match types.data(ty) {
        TyData::Struct(_)
        | TyData::Enum(_)
        | TyData::Array { .. }
        | TyData::Tuple(_)
        | TyData::Slice(_)
        | TyData::Str
        // GAP-07 R27：UserSlice = { ptr, len } 按聚合传；UserPtr 是标量 ptr（见下方 false 列表）
        | TyData::UserSlice(_)
        | TyData::String
        | TyData::Vec(_)
        // GL-11c R36：HashMap = { ptr, len, cap }，按聚合传
        | TyData::HashMap { .. }
        // D67：trait object = { ptr, ptr }，按聚合传
        | TyData::TraitObject { .. }
        // D67 S3：闭包值 = { code, env }，按聚合传
        | TyData::Closure { .. }
        // D67 S3c：`dyn Fn` 胖指针 = { data, vtable }，按聚合传
        | TyData::DynFnObject { .. } => true,
        // D57：包装类型按内层判聚合
        TyData::Volatile(inner) | TyData::Mmio(inner) | TyData::Shared(inner) => {
            is_aggregate(types, *inner)
        }
        // GL-04c M1：SpinLock<T>/Once<T> 隐藏布局为 16B 聚合（{ i64, T }）
        TyData::SpinLock(_) | TyData::Once(_) => true,
        // `&[T]` 是胖指针（两字段），ABI 上按聚合传；D67 的 `&dyn Trait` 同理
        TyData::Ref { inner, .. } => matches!(
            types.data(*inner),
            TyData::Slice(_) | TyData::Str | TyData::TraitObject { .. }
        ),
        TyData::Int { .. }
        | TyData::Float { .. }
        | TyData::Bool
        | TyData::Char
        | TyData::Never
        | TyData::Unit
        | TyData::Format
        | TyData::Ptr { .. }
        | TyData::Cap(_)
        | TyData::Atomic { .. }
        // GL-11c R25：Box<T> = 单个 ptr（标量 ABI）
        | TyData::Box(_)
        // GAP-07 R27：UserPtr<T> = 单个 ptr
        | TyData::UserPtr(_)
        | TyData::Fn { .. } => false,
        // GL-04c M1：SpinGuard<T> = 单个 ptr（标量 ABI）
        | TyData::SpinGuard(_) => false,
    }
}

fn mangle(name: &str) -> String {
    // 入口名不加前缀：`_start` 是裸机入口，`main` 是宿主入口
    if name == "_start" || name == "main" {
        name.to_string()
    } else {
        format!("l.{name}")
    }
}

/// 函数的 LLVM 符号。`#[no_mangle]` 优先于默认前缀；panic handler 固定 `l.panic`。
fn fn_symbol(f: &l_mir::MirFn) -> String {
    if f.is_panic_handler {
        "l.panic".to_string()
    } else if f.no_mangle || f.is_extern_c {
        f.name.clone()
    } else if f.is_entry {
        format!("l.{}", f.name)
    } else {
        mangle(&f.name)
    }
}

fn fn_ret(types: &TypeTable, ret: TyId) -> String {
    if returns_void(types, ret) {
        "void".to_string()
    } else {
        llvm_ty(types, ret)
    }
}

/// 参数属性：把语言层已经保证的事实告诉 LLVM（规划 §17.2）。
///
/// 这是**陈述事实**，不是给 LLVM 下命令：
/// - `&T` / `&mut T` 非空 → `nonnull`；可解引用 `sizeof(T)` 字节 → `dereferenceable(N)`
/// - `&mut T` 独占 → `noalias`（借用检查已经保证唯一可变借用）
/// - 标量参数总有定义值 → `noundef`
///
/// 裸指针 `*T` **不发** `nonnull`（允许为空），也不发 `noalias`。
/// 用空格连接（保证属性串没有前导/尾随空格，方便 `ty attrs %p` 拼接）。
fn push_str_if(out: &mut String, s: &str) {
    if !out.is_empty() {
        out.push(' ');
    }
    out.push_str(s);
}

fn param_attrs(types: &TypeTable, ty: TyId, emit: bool) -> String {
    use l_types::TyData;
    let mut out = String::new();
    match types.data(ty) {
        // `&[T]` / `&str` 是胖指针结构体（按值传），不能加 nonnull/dereferenceable/noalias。
        // D67：`&dyn Trait` 同样是胖指针结构体。
        TyData::Ref { inner, .. }
            if matches!(
                types.data(*inner),
                TyData::Slice(_)
                    | TyData::Str
                    | TyData::TraitObject { .. }
                    | TyData::DynFnObject { .. }
            ) =>
        {
            push_str_if(&mut out, "noundef");
        }
        TyData::Ref { mutable, inner } => {
            // GAP-02：借用健全性未达成前，noalias/nonnull/dereferenceable 默认不发
            // （属性会把借用错误升级成 LLVM 层 UB）；`noundef` 与借用无关，照发。
            if emit {
                push_str_if(&mut out, "nonnull");
                let size = types.layout_of(*inner).size;
                if size > 0 {
                    push_str_if(&mut out, &format!("dereferenceable({size})"));
                }
                if *mutable {
                    push_str_if(&mut out, "noalias");
                }
            }
            push_str_if(&mut out, "noundef");
        }
        TyData::Int { .. } | TyData::Bool | TyData::Char => push_str_if(&mut out, "noundef"),
        _ => {}
    }
    out
}

fn fn_params(types: &TypeTable, f: &MirFn, emit_attrs: bool) -> String {
    f.params
        .iter()
        .map(|p| {
            let ty = f.locals[p.0 as usize].ty;
            let attrs = param_attrs(types, ty, emit_attrs);
            // LLVM 的参数属性写在**类型之后、名字之前**：`i64 noundef %p0`
            if attrs.is_empty() {
                format!("{} %p{}", llvm_ty(types, ty), p.0)
            } else {
                format!("{} {} %p{}", llvm_ty(types, ty), attrs, p.0)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// R21：入口块提升的槽大小上限（4KB）——超过它的内联 alloca（大数组/大聚合）保持执行点分配，
/// 避免冷分支大字面量把栈常驻（见 `entry_alloca`）。
const ENTRY_ALLOCA_MAX: u64 = 4096;

struct FnCtx<'a> {
    types: &'a TypeTable,
    fn_names: &'a [String],
    f: &'a MirFn,
    /// 字符串字面量表（`Rvalue::StrLit.index` 索引进它）
    strings: &'a [String],
    out: String,
    next_tmp: u32,
    /// 局部 → 它的 `alloca` 指针名（`%a0`）
    slots: Vec<String>,
    /// 循环向量宽度提示（0 = 不发）
    loop_vec_width: u32,
    /// `auto`：按 target 原生位宽 + 循环元素宽度推导 VF
    loop_vec_width_auto: bool,
    /// target 的原生向量位宽（0 = 不知道 → 不推导）
    native_vec_bits: u32,
    /// 本函数生成的 `!llvm.loop` 元数据定义
    meta_defs: Vec<String>,
    /// GL-11c R12：模块使用 `tls_alloc_dtor`（所有 TLS 键用 v2 cell 表示）。
    tls_dtor_used: bool,
    /// 下一个可用的元数据编号
    next_meta: u32,
    /// R20：**入口块一次性 alloca**（每函数调用只执行一次）——`format`/`print`/`kprint` 缓冲、数组/聚合/切片
    /// 字面量、`StrToOwned` 结果槽等在**循环体内**每轮执行都会 `alloca` 新栈槽（LLVM 非入口块 alloca 直到函数
    /// 返回才回收）→ 循环多轮后栈溢出（`0xC00000FD`；R20 真实负载基准：`format` 40k 行 ~1MB 栈溢出）。
    /// 这些 alloca 大小在编译期固定、只在当前语句内使用 → 统一移到入口块复用（与局部槽 `%a{i}` 一致）。
    entry_allocas: Vec<String>,
}

impl FnCtx<'_> {
    fn tmp(&mut self) -> String {
        let name = format!("%t{}", self.next_tmp);
        self.next_tmp += 1;
        name
    }

    /// R20/R21：小槽（≤ `ENTRY_ALLOCA_MAX` 字节）在**函数入口块**分配（每调用一次、循环复用）；
    /// 大槽（> 4KB，如大数组/大聚合字面量）保持**执行点内联 alloca**（R21 独立评审 P2：全部提升会让
    /// 冷分支里的大字面量 `[0i64; 2_000_000]` 在函数入口就占掉 16MB 栈 → 没走到的分支也栈溢出）。
    /// 语义：小槽固定大小、当前语句内「先写后读」、值在下次执行前已加载/拷出 → 入口槽复用安全；
    /// 入口槽指针**不得逃逸**到语句外（当前 MIR 的 Aggregate/Repeat/format/StrToOwned/&str 结果都被立即
    /// load/store 到目标）；大槽沿用旧行为（循环内大槽仍可能累积栈，属已知限制，见 P-77/R21 证据）。
    fn entry_alloca(&mut self, decl: String, size: u64) -> String {
        let name = self.tmp();
        if size <= ENTRY_ALLOCA_MAX {
            self.entry_allocas.push(format!("  {name} = {decl}\n"));
        } else {
            self.out.push_str(&format!("  {name} = {decl}\n"));
        }
        name
    }

    /// 某个 place 的地址（`ptr` 值）。
    fn place_addr(&mut self, place: &Place) -> String {
        let slot = self.slots[place.local.0 as usize].clone();
        if place.projections.is_empty() {
            return slot;
        }

        let mut addr = slot;
        let mut cur_ty = self.f.locals[place.local.0 as usize].ty;
        for proj in &place.projections {
            match proj {
                // 字节 GEP：偏移是 layout_of 算好的，不重算
                Projection::Field { offset, ty, .. } => {
                    let t = self.tmp();
                    self.out.push_str(&format!(
                        "  {t} = getelementptr i8, ptr {addr}, i64 {offset}\n"
                    ));
                    addr = t;
                    cur_ty = *ty;
                }
                Projection::Index {
                    stride,
                    index,
                    elem,
                    ..
                } => {
                    let idx_slot = self.slots[index.0 as usize].clone();
                    let idx_ty = self.f.locals[index.0 as usize].ty;
                    let iv = self.tmp();
                    self.out.push_str(&format!(
                        "  {iv} = load {}, ptr {idx_slot}\n",
                        llvm_ty(self.types, idx_ty)
                    ));
                    let off = self.tmp();
                    // 下标可能是 i32/u32，先扩到 i64 再乘步长
                    let idx_llty = llvm_ty(self.types, idx_ty);
                    let iv64 = if idx_llty == "i64" {
                        iv
                    } else {
                        let ext = if self.types.signedness(idx_ty).unwrap_or(false) {
                            "sext"
                        } else {
                            "zext"
                        };
                        let w = self.tmp();
                        self.out
                            .push_str(&format!("  {w} = {ext} {idx_llty} {iv} to i64\n"));
                        w
                    };
                    self.out
                        .push_str(&format!("  {off} = mul i64 {iv64}, {stride}\n"));
                    let t = self.tmp();
                    self.out.push_str(&format!(
                        "  {t} = getelementptr i8, ptr {addr}, i64 {off}\n"
                    ));
                    addr = t;
                    cur_ty = *elem;
                }
                Projection::Deref { ty } => {
                    let base_ty = cur_ty;
                    let v = self.tmp();
                    // 指针目标可能是 packed 字段：按 1 对齐（承诺越弱越安全）
                    self.out
                        .push_str(&format!("  {v} = load ptr, ptr {addr}, align 1\n"));
                    // GL-04c M1：SpinGuard<T> 的 `*g` → payload 在锁地址偏移 8（隐藏布局 `{i64 头, payload}`）
                    if matches!(self.types.data(base_ty), TyData::SpinGuard(_)) {
                        let p2 = self.tmp();
                        self.out
                            .push_str(&format!("  {p2} = getelementptr i8, ptr {v}, i64 8\n"));
                        addr = p2;
                    } else {
                        addr = v;
                    }
                    cur_ty = *ty;
                }
            }
        }
        addr
    }

    /// place 的**保证对齐**：`repr(packed)` 字段、指针解引用之后一律按 1。
    /// LLVM 里 load/store 的 align 是**承诺**，给 1 永远合法；给大了才是 UB。
    fn place_align(&self, place: &Place) -> u64 {
        let mut ty = self.f.locals[place.local.0 as usize].ty;
        let mut align = self.types.layout_of(ty).align.max(1);
        for proj in &place.projections {
            match proj {
                Projection::Field { ty: ft, .. } => {
                    let packed = match self.types.data(ty) {
                        TyData::Struct(id) => self
                            .types
                            .struct_def(*id)
                            .map(|d| d.packed)
                            .unwrap_or(false),
                        _ => false,
                    };
                    align = if packed {
                        1
                    } else {
                        align.min(self.types.layout_of(*ft).align.max(1))
                    };
                    ty = *ft;
                }
                Projection::Index { elem, .. } => {
                    align = align.min(self.types.layout_of(*elem).align.max(1));
                    ty = *elem;
                }
                Projection::Deref { ty: dt } => {
                    // 指针指向的东西可能是 packed 结构体字段，没法从类型看出来
                    align = 1;
                    ty = *dt;
                }
            }
        }
        align.max(1)
    }

    fn place_ty(&self, place: &Place) -> TyId {
        let mut ty = self.f.locals[place.local.0 as usize].ty;
        for proj in &place.projections {
            ty = match proj {
                Projection::Field { ty, .. } => *ty,
                Projection::Index { elem, .. } => *elem,
                Projection::Deref { ty } => *ty,
            };
        }
        ty
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_fn(
    f: &MirFn,
    types: &TypeTable,
    fn_names: &[String],
    strings: &[String],
    loop_vec_width: u32,
    loop_vec_width_auto: bool,
    param_attrs: bool,
    triple: &str,
    tls_dtor_used: bool,
    meta_base: u32,
    dbg: Option<DebugFn<'_>>,
) -> (String, Vec<String>, u32) {
    if f.is_decl {
        return (
            format!(
                "declare {} @{}({})\n",
                fn_ret(types, f.ret),
                fn_symbol(f),
                fn_params(types, f, param_attrs)
            ),
            Vec::new(),
            meta_base,
        );
    }
    let mut ctx = FnCtx {
        types,
        f,
        strings,
        out: String::new(),
        next_tmp: 0,
        slots: Vec::new(),
        fn_names,
        loop_vec_width,
        loop_vec_width_auto,
        native_vec_bits: native_vec_bits(triple),
        meta_defs: Vec::new(),
        tls_dtor_used,
        next_meta: meta_base,
        entry_allocas: Vec::new(),
    };

    // 语句行号 → DILocation id。入口行复用模块级已定义的那个，
    // 其余每行分配一个新 id（`!DILocation` 是廉价的，按行去重即可）。
    let mut loc_by_line: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    if let Some(d) = &dbg {
        loc_by_line.insert(d.entry_line.max(1), d.entry_loc);
        for lines in d.lines {
            for &line in lines {
                let line = line.max(1);
                if loc_by_line.contains_key(&line) {
                    continue;
                }
                let id = ctx.next_meta;
                ctx.next_meta += 1;
                ctx.meta_defs.push(format!(
                    "!{id} = !DILocation(line: {line}, scope: !{})",
                    d.sp
                ));
                loc_by_line.insert(line, id);
            }
        }
    }

    // 头部
    let mut head = String::new();
    // 定义名与调用名必须一致：panic handler 固定 `l.panic`，no_mangle 保持原名
    let def_name = fn_symbol(f);
    // `#[naked]`：LLVM 的 naked 属性，编译器不生成序言/尾声
    // 注意：LLVM 的属性写在参数表**之后**（`define void @f() naked {`）
    let naked = if f.is_naked { " naked" } else { "" };
    let inline = if f.inline { " inlinehint" } else { "" };
    let cold = if f.cold { " cold" } else { "" };
    let fn_attrs = format!("{naked}{inline}{cold}");
    let section_attr = match &f.section {
        Some(s) => format!(" section \"{s}\""),
        None => String::new(),
    };
    // `-g`：把函数的 `!dbg` 挂到 `define` 上。行表本身来自**指令**上的
    // `!DILocation`，所以下面还要给第一条指令补一个（见函数末尾）。
    // `define` 上的 `!dbg` 必须直接指向 **DISubprogram**（挂 Location 会被 LLVM 拒绝：
    // "function !dbg attachment must be a subprogram"）。
    let dbg_attr = match dbg {
        Some(d) => format!(" !dbg !{}", d.sp),
        None => String::new(),
    };
    head.push_str(&format!(
        "define {} @{}({}){fn_attrs}{section_attr}{dbg_attr} {{\n",
        fn_ret(types, f.ret),
        def_name,
        fn_params(types, f, param_attrs)
    ));

    // 所有 local 的 alloca（含参数副本）都在入口块
    for (i, local) in f.locals.iter().enumerate() {
        let name = format!("%a{i}");
        ctx.slots.push(name.clone());
        // `()` 与 `!` 没有值，不能 alloca（LLVM 会拒绝 alloca void）
        if returns_void(types, local.ty) {
            continue;
        }
        head.push_str(&format!(
            "  {name} = alloca {}, align {}\n",
            llvm_ty(types, local.ty),
            types.layout_of(local.ty).align.max(1)
        ));
    }
    // `-g`：局部变量/参数位置（`llvm.dbg.declare` 绑到入口 alloca；
    // LLVM 在 -O0 下生成 `DW_AT_location (DW_OP_fbreg +N)`，DAP 用 RSP+N 读值）。
    if let Some(d) = &dbg {
        for (li, vid) in d.vars {
            head.push_str(&format!(
                "  call void @llvm.dbg.declare(metadata ptr %a{li}, metadata !{vid}, \
                 metadata !DIExpression()), !dbg !{}\n",
                d.entry_loc
            ));
        }
    }
    // 参数写进各自的 alloca
    for p in &f.params {
        let ty = f.locals[p.0 as usize].ty;
        head.push_str(&format!(
            "  store {} %p{}, ptr {}\n",
            llvm_ty(types, ty),
            p.0,
            ctx.slots[p.0 as usize]
        ));
    }
    // 入口块里如果什么都没分配，就别发这条 `br`：
    // 它会在 .text 最前面留下 2 个字节，把 `#[naked]` 函数的数据头挤歪。
    // 前面已经发了指令（栈设置）或局部时，必须用 `br` 收尾再进 bb0；
    // 否则 `bb0:` 会紧跟在一条指令后面，llvm-as 报 "expected instruction opcode"。
    // R20：`br` 延后到 body 生成完（entry_allocas 在 body 里按需登记，要在 `br` 之前发出）。
    let need_entry_br = f.is_entry || !f.locals.is_empty();

    // 各块
    let mut body = String::new();
    for (bi, block) in f.blocks.iter().enumerate() {
        // ISS-20270101-03：`-g` 下纯 panic 块的每条入边都已由各前驱的局部冷桩接管；
        // 原共享 trap 块不可达，跳过它，避免行表/反汇编里残留一条“声明行 → call @l.panic”。
        if dbg.is_some()
            && bi != 0
            && is_pure_panic_block(f, BlockId(bi as u32))
            && has_incoming_edge(f, BlockId(bi as u32))
        {
            continue;
        }
        ctx.out.clear();
        body.push_str(&format!("bb{bi}:\n"));
        for (si, stmt) in block.stmts.iter().enumerate() {
            // 语句级行表：先写一个注释标记，收尾时按标记给指令挂 `!DILocation`。
            // 这样不必改 `emit_stmt` 里每一条 `format!` 的指令输出。
            if let Some(d) = &dbg {
                let line = d
                    .lines
                    .get(bi)
                    .and_then(|lines| lines.get(si))
                    .copied()
                    .unwrap_or(d.entry_line)
                    .max(1);
                let loc = loc_by_line.get(&line).copied().unwrap_or(d.entry_loc);
                ctx.out.push_str(&format!("  ; @dbg {loc}\n"));
            }
            emit_stmt(&mut ctx, stmt);
        }
        if let Some(d) = &dbg {
            let line = d
                .lines
                .get(bi)
                .and_then(|lines| lines.last())
                .copied()
                .unwrap_or(d.entry_line)
                .max(1);
            let loc = loc_by_line.get(&line).copied().unwrap_or(d.entry_loc);
            ctx.out.push_str(&format!("  ; @dbg {loc}\n"));
        }
        // ISS-20270101-03：`lower.rs` 把溢出/越界/除零等检查都分支到**同一个**函数级
        // trap 块（`[Panic] + unreachable`），其唯一 `call @l.panic` 的 span 落回函数声明行
        // → DWARF 行表把冷路径归到声明行，DAP 的 panic 调用者帧行号/局部可见性受限。
        // `-g` 时给每个指向纯 panic 块的前驱分支发一个局部冷桩（同样的 call + unreachable），
        // 指令沿用该前驱块末条语句的 `; @dbg`（即触发检查的表达式行），call 地址的行号
        // 就指向 panic 发生行。非 `-g` 构建 IR 不变；语义不变（仍是 call @l.panic → 不可达）。
        let mut panic_stubs: Vec<(BlockId, String)> = Vec::new();
        if dbg.is_some() {
            let mut targets: Vec<BlockId> = Vec::new();
            match &block.terminator {
                Terminator::Goto { target } => targets.push(*target),
                Terminator::SwitchInt {
                    targets: arms,
                    otherwise,
                    ..
                } => {
                    targets.push(*otherwise);
                    targets.extend(arms.iter().map(|(_, b)| *b));
                }
                Terminator::Return { .. } | Terminator::Unreachable => {}
            }
            for t in targets {
                if panic_stubs.iter().any(|(b, _)| *b == t) {
                    continue;
                }
                if is_pure_panic_block(f, t) {
                    let label = format!("bb{bi}p{}", panic_stubs.len());
                    panic_stubs.push((t, label));
                }
            }
        }
        emit_term(&mut ctx, bi, &block.terminator, &panic_stubs);
        // 冷桩紧跟在分支块之后；`; @dbg` 仍是该块末条语句的行号，故桩内指令行号即 panic 表达式行。
        for (_, label) in &panic_stubs {
            ctx.out.push_str(&format!(
                "{label}:\n  call void @l.panic()\n  unreachable\n"
            ));
        }
        body.push_str(&ctx.out);
        body.push('\n');
    }

    // `-g`：行表靠**指令**上的 `!DILocation`，而 `define` 上的只是 SP 引用。
    //
    // 为什么不只挂第一条：LLVM 硬性要求「带调试信息的函数里，**每个 call**
    // 必须有 `!dbg`」（"inlinable function call in a function with debug info
    // must have a !dbg location"）。既然每条都要挂，就整块挂——行表也更密。
    //
    // 粒度：`emit_stmt` 前写过 `; @dbg <id>` 标记，这里按标记切换当前 loc，
    // 于是每条 MIR 语句的指令（含它展开的多条）落到**该语句**所在行。
    // `switch` 是**多行**指令：`switch ... [` / 若干 `i8 N, label %bb` / `]`，
    // 元数据要挂在收尾的 `]` 后面，挂在第一行会把语法打断。
    if let Some(d) = &dbg {
        let mut current = d.entry_loc;
        let mut patched = String::new();
        let mut in_switch = false;
        for line in body.split_inclusive('\n') {
            let trimmed = line.trim_end();
            if let Some(rest) = trimmed.strip_prefix("  ; @dbg ") {
                current = rest.trim().parse().unwrap_or(current);
                continue;
            }
            let is_label = trimmed.ends_with(':') && !trimmed.starts_with("  ");
            let is_comment = trimmed.trim_start().starts_with(';');
            if is_label || trimmed.is_empty() || is_comment {
                patched.push_str(line);
                continue;
            }
            if in_switch {
                if trimmed.trim() == "]" {
                    patched.push_str(trimmed);
                    patched.push_str(&format!(", !dbg !{current}\n"));
                    in_switch = false;
                } else {
                    patched.push_str(line);
                }
                continue;
            }
            if trimmed.ends_with('[') {
                // `switch ... [`：等收尾的 `]` 再挂
                patched.push_str(line);
                in_switch = true;
                continue;
            }
            patched.push_str(trimmed);
            patched.push_str(&format!(", !dbg !{current}\n"));
        }
        body = patched;
    }

    // R20：入口块 alloca（见 `entry_allocas`）在 `br` 之前发出；`need_entry_br` 或无局部时也补 `br`。
    head.push_str(&ctx.entry_allocas.concat());
    if need_entry_br || !ctx.entry_allocas.is_empty() {
        head.push_str("  br label %bb0\n\n");
    }
    (format!("{head}{body}}}\n"), ctx.meta_defs, ctx.next_meta)
}

/// ISS-20270101-03：纯 panic 块 = `[Panic] + unreachable`（lowering 的函数级共享 trap 块）。
fn is_pure_panic_block(f: &MirFn, id: BlockId) -> bool {
    matches!(
        f.blocks.get(id.0 as usize),
        Some(bb)
            if matches!(bb.stmts.as_slice(), [Statement::Panic])
                && matches!(&bb.terminator, Terminator::Unreachable)
    )
}

/// 是否有任何终结符指向 `target`（`Goto` / `SwitchInt` 的 otherwise 与分支臂）。
fn has_incoming_edge(f: &MirFn, target: BlockId) -> bool {
    f.blocks.iter().any(|bb| match &bb.terminator {
        Terminator::Goto { target: t } => *t == target,
        Terminator::SwitchInt {
            targets, otherwise, ..
        } => *otherwise == target || targets.iter().any(|(_, b)| *b == target),
        Terminator::Return { .. } | Terminator::Unreachable => false,
    })
}

/// 这些向量 CPU 会额外压一个错误码（Intel SDM Vol.3）：
/// #DF(8)/#TS(10)/#NP(11)/#SS(12)/#GP(13)/#PF(14)/#AC(17)/#CP(21)/#VC(29)/#SX(30)。
fn has_error_code(vector: u32) -> bool {
    matches!(vector, 8 | 10 | 11 | 12 | 13 | 14 | 17 | 21 | 29 | 30)
}

/// 浮点常量字面量（LLVM 文本格式）。`llty` 是 `float`/`double`，值按该宽度舍入后输出。
fn float_const(value: f64, llty: &str) -> String {
    let is_f32 = llty == "float";
    let rounded = if is_f32 { value as f32 as f64 } else { value };
    if rounded.is_nan() {
        // LLVM 文本 IR 的十六进制浮点常量是**双精度位模式**（16 位十六进制）；`float` 也接受 64 位模式
        // 并转成 float。旧写法对 f32 发 `0x7FC00000`（8 位）会被 clang 判为非法（主线 R2 暴露）。
        return "0x7FF8000000000000".to_string();
    }
    if rounded.is_infinite() {
        // 不能带前导 `-`（`-0x7FF...` 是非法 IR）；负无穷把符号位写进位模式。
        // 主线 R2 暴露：常量 `-1.0 / 0.0`（负无穷）被折叠成常量后，旧写法生成非法 IR。
        return if rounded < 0.0 {
            "0xFFF0000000000000".to_string()
        } else {
            "0x7FF0000000000000".to_string()
        };
    }
    // LLVM 的浮点字面量**必须带小数点**（`2e0` 会被当成整数常量）：
    // `{:e}` 对 2.0 给的是 `2e0`，要补成 `2.0e0`。
    let s = format!("{rounded:e}");
    let (mantissa, exp) = s.split_once('e').unwrap_or((s.as_str(), "0"));
    let mantissa = if mantissa.contains('.') {
        mantissa.to_string()
    } else {
        format!("{mantissa}.0")
    };
    format!("{mantissa}e{exp}")
}

fn emit_stmt(ctx: &mut FnCtx, stmt: &Statement) {
    match stmt {
        // 生命周期标记在 IR 里没有对应物（将来接 Drop 时才会用到）
        Statement::StorageLive(_) | Statement::StorageDead(_) => {}
        Statement::Asm {
            template,
            args,
            outputs,
            options,
        } => {
            let escaped = template.replace('\\', "\\\\").replace('"', "\\22");
            // `pure` / `nomem` 表示没有副作用 → 去掉 sideeffect，允许优化
            let effect = if options.iter().any(|o| o == "pure" || o == "nomem") {
                ""
            } else {
                "sideeffect "
            };
            // 23 章 BAR-3（第 146 轮）：普通 `asm!` 默认带 `~{memory}`——asm 可能是
            // 编译器看不见的内存访问（MMIO/指针写），没有它 LLVM 可以把周围读写跨过 asm。
            // `pure`/`nomem` 承诺不读写内存 → 不加；要内存屏障用 `fence` 或默认 asm。
            let mem_clobber = !options.iter().any(|o| o == "pure" || o == "nomem");
            let mut parts = Vec::new();
            let mut constraints: Vec<String> = Vec::new();
            for (reg, a) in args {
                let (v, t) = emit_operand(ctx, a);
                parts.push(format!("{t} {v}"));
                constraints.push(match reg {
                    l_mir::AsmReg::Any => "r".to_string(),
                    l_mir::AsmReg::Fixed(r) => format!("{{{r}}}"),
                });
            }
            if outputs.len() == 1 {
                // 单输出：asm 有返回值，存回 place
                let (oreg, place) = &outputs[0];
                let pty = ctx.place_ty(place);
                let pity = llvm_ty(ctx.types, pty);
                let c = match oreg {
                    l_mir::AsmReg::Any => "=r".to_string(),
                    l_mir::AsmReg::Fixed(r) => format!("={{}}{r}"),
                };
                let mut all: Vec<String> = vec![c];
                all.extend(constraints);
                if mem_clobber {
                    all.push("~{memory}".to_string());
                }
                let all = all.join(",");
                let t = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {t} = call {pity} asm {effect}\"{escaped}\", \"{all}\"({})\n",
                    parts.join(", ")
                ));
                let addr = ctx.place_addr(place);
                ctx.out
                    .push_str(&format!("  store {pity} {t}, ptr {addr}\n"));
            } else {
                if mem_clobber {
                    constraints.push("~{memory}".to_string());
                }
                let constraints = constraints.join(",");
                ctx.out.push_str(&format!(
                    "  call void asm {effect}\"{escaped}\", \"{constraints}\"({})\n",
                    parts.join(", ")
                ));
            }
        }
        Statement::Panic => {
            ctx.out.push_str("  call void @l.panic()\n");
        }
        // GL-04a：析构是副作用，直接调 glue（类型/验证由 MIR 验证器保证）
        Statement::Drop { place } => {
            let pty = ctx.place_ty(place);
            if ctx.types.data(pty).needs_drop(ctx.types) {
                let addr = ctx.place_addr(place);
                let sym = drop_symbol(pty);
                ctx.out
                    .push_str(&format!("  call void @{sym}(ptr {addr})\n"));
            }
        }
        Statement::Assign { place, value } => {
            // 无返回值（Unit）的赋值：不能再 store。
            // 其中 asm 要按**语句**形式发（带操作数），不能走 rvalue 路径。
            // B10-R25（R65；GAP-25/GL-11j 新发现修复）：Never（`!`）同样是无值类型（llvm_ty → "void"）——
            // 闭包体内调用 `!` 返回函数（`wr_sa(&mut sa); ...`）的临时赋值此前按普通值 emit `store void`，
            // 导致 clang 报 `void type only allowed for function results`、产物构建失败。Never 与 Unit 同处理：
            // 只发 rvalue（调用/副作用），不 store。
            if matches!(
                ctx.types.data(ctx.place_ty(place)),
                TyData::Unit | TyData::Never
            ) {
                if let Rvalue::Asm {
                    template,
                    args,
                    outputs,
                    options,
                } = value
                {
                    emit_stmt(
                        ctx,
                        &Statement::Asm {
                            template: template.clone(),
                            args: args.clone(),
                            outputs: outputs.clone(),
                            options: options.clone(),
                        },
                    );
                } else {
                    let _ = emit_rvalue(ctx, value);
                }
                return;
            }
            // 无输出的内联汇编必须返回 void（LLVM 硬规则），
            // 所以它不能当值参与赋值——直接当语句发出去（走同一套 emit_stmt，
            // 否则这里的 `options(pure/nomem)` 与 `~{memory}` 规则会被绕过）。
            if let Rvalue::Asm {
                template,
                args,
                outputs,
                options,
            } = value
            {
                emit_stmt(
                    ctx,
                    &Statement::Asm {
                        template: template.clone(),
                        args: args.clone(),
                        outputs: outputs.clone(),
                        options: options.clone(),
                    },
                );
                return;
            }

            let addr = ctx.place_addr(place);

            // 聚合值整体搬运（看**源**是不是聚合）
            //
            // `Repeat`（`[v; N]` 形式）必须和 `Aggregate` 一样整体搬：
            // 漏掉它的话会掉进下面的 `store ptr` 兜底，把**指针**写进数组槽
            // （只写 8 字节），字面量数据留在临时里 → 静默错值（P0，2026-12-11 修）。
            //
            // 用**整体 load + store** 而不是 `llvm.memcpy`：
            // memcpy 在 freestanding（无 libc）下会变成未定义符号 `memcpy`，
            // 裸机链接直接失败。整体 load/store 由后端展开，不引外部符号。
            match value {
                Rvalue::Aggregate { .. }
                | Rvalue::Repeat { .. }
                | Rvalue::OnceGet { .. }
                | Rvalue::VecTryWithCapacity { .. }
                | Rvalue::StrTryToOwned { .. }
                | Rvalue::StringFromUtf8 { .. }
                | Rvalue::StringTryWithCapacity { .. }
                | Rvalue::StrGet { .. }
                | Rvalue::StrFromUtf8 { .. }
                | Rvalue::BoxTryNew { .. }
                | Rvalue::HashMapTryWithCapacity { .. } => {
                    let (src, _) = emit_rvalue(ctx, value);
                    let ty = ctx.place_ty(place);
                    let llty = llvm_ty(ctx.types, ty);
                    let a = ctx.types.layout_of(ty).align.max(1);
                    let t = ctx.tmp();
                    ctx.out
                        .push_str(&format!("  {t} = load {llty}, ptr {src}, align {a}\n"));
                    ctx.out
                        .push_str(&format!("  store {llty} {t}, ptr {addr}, align {a}\n"));
                    return;
                }
                Rvalue::Use(p) if is_aggregate(ctx.types, ctx.place_ty(p)) => {
                    let src = ctx.place_addr(p);
                    let ty = ctx.place_ty(place);
                    let llty = llvm_ty(ctx.types, ty);
                    let a = ctx.types.layout_of(ty).align.max(1);
                    let t = ctx.tmp();
                    ctx.out
                        .push_str(&format!("  {t} = load {llty}, ptr {src}, align {a}\n"));
                    ctx.out
                        .push_str(&format!("  store {llty} {t}, ptr {addr}, align {a}\n"));
                    return;
                }
                _ => {}
            }

            let (val, llty) = emit_rvalue(ctx, value);
            // B10-R27（R67；GAP-03 A60）：Never 强制转换（`let x: i64 = diverge()` / `return diverge()` /
            // `match` never 分支）经 verifier 放行后，RHS 的 llty 为 `void`（emit_rvalue 只发调用）；
            // 与 Unit 同理不能再 `store void`：跳过 store，返回路径不可达（调用 noreturn）。
            if llty == "void" {
                return;
            }
            let a = ctx.place_align(place);
            ctx.out
                .push_str(&format!("  store {llty} {val}, ptr {addr}, align {a}\n"));
        }
    }
}

/// L5-format D：把格式片段写进一个临时 `String` 槽，返回该槽的指针。
///
/// `format` 与 `print` 共用这段展开（区别只在最后是 load 出来还是直接写 stdout）。
fn emit_format_buffer(ctx: &mut FnCtx, parts: &[l_mir::FormatPart]) -> String {
    // R20：格式缓冲槽移到入口块（循环内 `format`/`print` 不再每轮 alloca 24B 栈槽 → 不再栈溢出）。
    let sp = ctx.entry_alloca("alloca { i8*, i64, i64 }, align 8".to_string(), 24);
    ctx.out.push_str(&format!(
        "  store {{ i8*, i64, i64 }} zeroinitializer, ptr {sp}, align 8\n"
    ));
    for p in parts {
        match p {
            l_mir::FormatPart::Lit { index } => {
                let len = ctx
                    .strings
                    .get(*index as usize)
                    .map(|s| s.len())
                    .unwrap_or(0);
                let gp = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {gp} = getelementptr [{len} x i8], ptr @.str.{index}, i64 0, i64 0\n"
                ));
                ctx.out.push_str(&format!(
                    "  call void @__man_string_push_str(ptr {sp}, ptr {gp}, i64 {len})\n"
                ));
            }
            l_mir::FormatPart::Int { value, ty, spec } => {
                let (v, vt) = emit_operand(ctx, value);
                let unsigned = matches!(ctx.types.data(*ty), TyData::Int { signed: false, .. });
                let v64 = if vt == "i64" {
                    v
                } else {
                    let t = ctx.tmp();
                    let ext = if unsigned { "zext" } else { "sext" };
                    ctx.out
                        .push_str(&format!("  {t} = {ext} {vt} {v} to i64\n"));
                    t
                };
                let bits = match ctx.types.data(*ty) {
                    TyData::Int { bits, .. } => *bits as u64,
                    _ => 64,
                };
                let (base, upper): (u64, u64) = match spec.radix {
                    l_frontend::ast::FormatRadix::Dec => (10, 0),
                    l_frontend::ast::FormatRadix::HexLower => (16, 0),
                    l_frontend::ast::FormatRadix::HexUpper => (16, 1),
                    l_frontend::ast::FormatRadix::Bin => (2, 0),
                };
                if let Some(w) = spec.width {
                    let align_code: u64 = match spec.align {
                        l_frontend::ast::FormatAlign::Right => 0,
                        l_frontend::ast::FormatAlign::Left => 1,
                        l_frontend::ast::FormatAlign::Center => 2,
                    };
                    let zero: u64 = if spec.zero { 1 } else { 0 };
                    let fill: u64 = if spec.zero { 48 } else { spec.fill as u64 };
                    let dec_signed: u64 = if base == 10 && !unsigned { 1 } else { 0 };
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_int_pad(ptr {sp}, i64 {v64}, i64 {bits}, i64 {base}, i64 {upper}, i64 {w}, i64 {align_code}, i64 {zero}, i64 {dec_signed}, i64 {fill})\n"
                    ));
                } else if base == 10 {
                    let helper = if unsigned {
                        "__man_string_push_u64"
                    } else {
                        "__man_string_push_i64"
                    };
                    ctx.out
                        .push_str(&format!("  call void @{helper}(ptr {sp}, i64 {v64})\n"));
                } else {
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_radix(ptr {sp}, i64 {v64}, i64 {bits}, i64 {base}, i64 {upper})\n"
                    ));
                }
            }
            l_mir::FormatPart::Float { value, spec, .. } => {
                let (v, vt) = emit_operand(ctx, value);
                // f32 统一提升到 f64（helper 只有一份 double 版本）
                let d = if vt == "float" {
                    let t = ctx.tmp();
                    ctx.out
                        .push_str(&format!("  {t} = fpext float {v} to double\n"));
                    t
                } else {
                    v
                };
                if let Some(w) = spec.width {
                    let align_code: u64 = match spec.align {
                        l_frontend::ast::FormatAlign::Right => 0,
                        l_frontend::ast::FormatAlign::Left => 1,
                        l_frontend::ast::FormatAlign::Center => 2,
                    };
                    let zero: u64 = if spec.zero { 1 } else { 0 };
                    let fill: u64 = if spec.zero { 48 } else { spec.fill as u64 };
                    let hasprec: u64 = if spec.precision.is_some() { 1 } else { 0 };
                    let prec: u64 = spec.precision.unwrap_or(0) as u64;
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_f64_pad(ptr {sp}, double {d}, i64 {hasprec}, i64 {prec}, i64 {w}, i64 {align_code}, i64 {zero}, i64 {fill})\n"
                    ));
                } else if let Some(prec) = spec.precision {
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_f64_prec(ptr {sp}, double {d}, i64 {prec})\n"
                    ));
                } else {
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_f64(ptr {sp}, double {d})\n"
                    ));
                }
            }
            l_mir::FormatPart::Bool { value, spec } => {
                let (v, vt) = emit_operand(ctx, value);
                // 第 163 轮（P0 修复）：bool 变量在 MIR/栈槽里是 i8（`load i8`），
                // 字面量 `true` 才是 i1；helper 参数是 i1。旧代码直接
                // `call ... i1 %v` 把 i8 值标成 i1 → LLVM 报
                // "defined with type 'i8' but expected 'i1'"（编译失败）。
                let v = bool_to_i1(ctx, &v, &vt);
                if let Some(w) = spec.width {
                    let align_code: u64 = match spec.align {
                        l_frontend::ast::FormatAlign::Right => 0,
                        l_frontend::ast::FormatAlign::Left => 1,
                        l_frontend::ast::FormatAlign::Center => 2,
                    };
                    let fill: u64 = spec.fill as u64;
                    let p = ctx.tmp();
                    ctx.out.push_str(&format!(
                        "  {p} = select i1 {v}, ptr @.man.true, ptr @.man.false\n"
                    ));
                    let l = ctx.tmp();
                    ctx.out
                        .push_str(&format!("  {l} = select i1 {v}, i64 4, i64 5\n"));
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_str_pad(ptr {sp}, ptr {p}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                    ));
                } else {
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_bool(ptr {sp}, i1 {v})\n"
                    ));
                }
            }
            l_mir::FormatPart::Str { value, spec } => {
                let (v, _) = emit_operand(ctx, value);
                let d = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {v}, 0\n"));
                let l = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {v}, 1\n"));
                if let Some(w) = spec.width {
                    let align_code: u64 = match spec.align {
                        l_frontend::ast::FormatAlign::Right => 0,
                        l_frontend::ast::FormatAlign::Left => 1,
                        l_frontend::ast::FormatAlign::Center => 2,
                    };
                    let fill: u64 = spec.fill as u64;
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_str_pad(ptr {sp}, ptr {d}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                    ));
                } else {
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_str(ptr {sp}, ptr {d}, i64 {l})\n"
                    ));
                }
            }
            l_mir::FormatPart::String { value, spec } => {
                let (v, _) = emit_operand(ctx, value);
                let d = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {d} = extractvalue {{ i8*, i64, i64 }} {v}, 0\n"
                ));
                let l = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {l} = extractvalue {{ i8*, i64, i64 }} {v}, 1\n"
                ));
                if let Some(w) = spec.width {
                    let align_code: u64 = match spec.align {
                        l_frontend::ast::FormatAlign::Right => 0,
                        l_frontend::ast::FormatAlign::Left => 1,
                        l_frontend::ast::FormatAlign::Center => 2,
                    };
                    let fill: u64 = spec.fill as u64;
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_str_pad(ptr {sp}, ptr {d}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                    ));
                } else {
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_str(ptr {sp}, ptr {d}, i64 {l})\n"
                    ));
                }
            }
            l_mir::FormatPart::Char { value, spec } => {
                let (v, vt) = emit_operand(ctx, value);
                let cv = if vt == "i32" {
                    v
                } else {
                    let t = ctx.tmp();
                    ctx.out.push_str(&format!("  {t} = zext {vt} {v} to i32\n"));
                    t
                };
                let cb = ctx.entry_alloca("alloca [4 x i8], align 1".to_string(), 4);
                let clen = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {clen} = call i64 @__man_char_utf8(ptr {cb}, i32 {cv})\n"
                ));
                if let Some(w) = spec.width {
                    let align_code: u64 = match spec.align {
                        l_frontend::ast::FormatAlign::Right => 0,
                        l_frontend::ast::FormatAlign::Left => 1,
                        l_frontend::ast::FormatAlign::Center => 2,
                    };
                    let fill: u64 = spec.fill as u64;
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_str_pad(ptr {sp}, ptr {cb}, i64 {clen}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                    ));
                } else {
                    ctx.out.push_str(&format!(
                        "  call void @__man_string_push_str(ptr {sp}, ptr {cb}, i64 {clen})\n"
                    ));
                }
            }
        }
    }
    sp
}

/// 生成一个值：返回 `(值文本, LLVM 类型文本)`。
///
/// 类型用**文本**而不是回查 `TyId`：`find_i32` 那种"按特征找个 id"的做法
/// 在类型表没有该类型时会返回错的东西，属于静默错值。
fn emit_rvalue(ctx: &mut FnCtx, rv: &Rvalue) -> (String, String) {
    let types = ctx.types;
    match rv {
        // GL-04c M1（B14-R24）：`call_once(&once, init)` —— state acquire → Done? 读 payload : call init→store payload→release Done；phi 汇合
        Rvalue::CallOnce { once, init, ty } => {
            let lt = llvm_ty(types, *ty);
            let align = types.layout_of(*ty).align;
            let (p, _) = emit_operand(ctx, once);
            let st = ctx.tmp();
            let done = ctx.tmp();
            let il = ctx.tmp();
            let iln = il.trim_start_matches('%').to_string();
            let ll = ctx.tmp();
            let lln = ll.trim_start_matches('%').to_string();
            let dl = ctx.tmp();
            let dln = dl.trim_start_matches('%').to_string();
            let ck = ctx.tmp();
            let ckn = ck.trim_start_matches('%').to_string();
            let tr = ctx.tmp();
            let trn = tr.trim_start_matches('%').to_string();
            let cb = ctx.tmp();
            let cbn = cb.trim_start_matches('%').to_string();
            let iszero = ctx.tmp();
            let cas = ctx.tmp();
            let ok = ctx.tmp();
            let rv = ctx.tmp();
            let lv = ctx.tmp();
            let pp = ctx.tmp();
            let pp2 = ctx.tmp();
            let res = ctx.tmp();
            let fname = ctx.fn_names[init.0 as usize].clone();
            // 标量 T（Int/Bool/Char）：payload 读发 `load atomic T acquire`；聚合 T：`fence acquire` + 普通 load（等价 acquire 语义；LLVM 原子 load 不支持聚合）
            let scalar = matches!(
                types.data(*ty),
                TyData::Int { .. } | TyData::Bool | TyData::Char
            );
            let load_block = if scalar {
                format!(
                    "{lln}:\n  {pp2} = getelementptr i8, ptr {p}, i64 8\n  {lv} = load atomic {lt}, ptr {pp2} acquire, align {align}\n  br label %{dln}\n"
                )
            } else {
                format!(
                    "{lln}:\n  {pp2} = getelementptr i8, ptr {p}, i64 8\n  fence acquire\n  {lv} = load {lt}, ptr {pp2}, align {align}\n  br label %{dln}\n"
                )
            };
            // GL-04c M1（B14-R29；OC-2 状态机）：0=Uninit / 1=InProgress / 2=Done——
            // chk: load state acquire；Done → load；否则 try: state==0 → CAS(0→1, acq_rel) 唯一赢家 → init；
            // 输家 / st==1 → 回 chk 自旋等 Done；init 完成后 store payload + release store Done(2)。
            ctx.out.push_str(&format!(
                "  br label %{ckn}\n{ckn}:\n  {st} = load atomic i32, ptr {p} acquire, align 4\n  {done} = icmp eq i32 {st}, 2\n  br i1 {done}, label %{lln}, label %{trn}\n{trn}:\n  {iszero} = icmp eq i32 {st}, 0\n  br i1 {iszero}, label %{cbn}, label %{ckn}\n{cbn}:\n  {cas} = cmpxchg ptr {p}, i32 0, i32 1 acq_rel acquire, align 4\n  {ok} = extractvalue {{ i32, i1 }} {cas}, 1\n  br i1 {ok}, label %{iln}, label %{ckn}\n{iln}:\n  {rv} = call {lt} @{fname}()\n  {pp} = getelementptr i8, ptr {p}, i64 8\n  store {lt} {rv}, ptr {pp}, align {align}\n  store atomic i32 2, ptr {p} release, align 4\n  br label %{dln}\n{load_block}{dln}:\n  {res} = phi {lt} [ {rv}, %{iln} ], [ {lv}, %{lln} ]\n"
            ));
            (res, lt)
        }
        // GL-04c M1（task-147）：`spin_lock(&lock)` —— CAS acquire 自旋（success=acq_rel, failure=acquire）；guard=锁地址
        Rvalue::SpinAcquire { ptr, .. } => {
            let (p, _) = emit_operand(ctx, ptr);
            let l = ctx.tmp();
            let ln = l.trim_start_matches('%').to_string();
            let d = ctx.tmp();
            let dn = d.trim_start_matches('%').to_string();
            let rr = ctx.tmp();
            let ok = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br label %{ln}\n{ln}:\n  {rr} = cmpxchg ptr {p}, i32 0, i32 1 acq_rel acquire, align 4\n  {ok} = extractvalue {{ i32, i1 }} {rr}, 1\n  br i1 {ok}, label %{dn}, label %{ln}\n{dn}:\n"
            ));
            (p, "ptr".to_string())
        }
        // GL-04c M1（task-147）：隐藏布局构造 `{ i64 0, payload }`（SpinLock<T>）；payload=None → zeroinitializer（Once<T>）
        Rvalue::MakeHidden { payload, ty } => {
            let lt = llvm_ty(types, *ty);
            match payload {
                Some(v) => {
                    let (vtext, vt) = emit_operand(ctx, v);
                    let r = ctx.tmp();
                    ctx.out.push_str(&format!(
                        "  {r} = insertvalue {lt} zeroinitializer, {vt} {vtext}, 1\n"
                    ));
                    (r, lt)
                }
                None => ("zeroinitializer".to_string(), lt),
            }
        }
        // 指针偏移：按元素类型的 GEP（不加 inbounds——不承诺不越界）
        Rvalue::PtrOffset {
            base,
            index,
            elem,
            negate,
        } => {
            let (bv, _) = emit_operand(ctx, base);
            let (iv, ity) = emit_operand(ctx, index);
            let i64v = if ity == "i64" {
                iv
            } else {
                let w = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {w} = sext {ity} {iv} to i64\n"));
                w
            };
            let n = if *negate {
                let neg = ctx.tmp();
                ctx.out.push_str(&format!("  {neg} = sub i64 0, {i64v}\n"));
                neg
            } else {
                i64v
            };
            let et = llvm_ty(types, *elem);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = getelementptr {et}, ptr {bv}, i64 {n}\n"));
            (t, "ptr".to_string())
        }
        // B2-R28：零指针常量读 → `null`（ptr 类型）。
        Rvalue::NullPtr => ("null".to_string(), "ptr".to_string()),
        // 取全局地址：偏移 0 直接是 `@name`；B2-R27 偏移 >0（const 指针 `&(*B)[i]`/`&(*X).a` 读）
        // 发 `getelementptr inbounds (i8, ptr @name, i64 off)`（按字节偏移，常量在运行期也成立）。
        Rvalue::GlobalAddr { name, offset } => {
            if *offset == 0 {
                (format!("@{name}"), "ptr".to_string())
            } else {
                let t = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {t} = getelementptr inbounds i8, ptr @{name}, i64 {offset}\n"
                ));
                (t, "ptr".to_string())
            }
        }
        Rvalue::Repeat { value, count, ty } => {
            // 常量重复：零值直接 zeroinitializer，否则展开成常量数组
            let elem_ty = match types.data(*ty) {
                TyData::Array { elem, .. } => *elem,
                _ => *ty,
            };
            let et = llvm_ty(types, elem_ty);
            let at = llvm_ty(types, *ty);
            let is_zero = matches!(value, l_mir::ConstValue::Int { value: 0, .. })
                || matches!(value, l_mir::ConstValue::Bool(false));
            if is_zero {
                let t = ctx.entry_alloca(format!("alloca {at}"), types.layout_of(*ty).size);
                ctx.out
                    .push_str(&format!("  store {at} zeroinitializer, ptr {t}\n"));
                return (t, "ptr".to_string());
            }
            if *count > 1024 {
                panic!("`[v; N]` 的非零初值最多展开 1024 个（N = {count}）");
            }
            let one = match value {
                l_mir::ConstValue::Int { value, ty } => int_const(*value, *ty, types),
                l_mir::ConstValue::Bool(b) => {
                    if *b {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    }
                }
                _ => panic!("`[v; N]` 的初值只能是整数或 bool"),
            };
            let items = vec![format!("{et} {one}"); *count as usize].join(", ");
            let t = ctx.entry_alloca(format!("alloca {at}"), types.layout_of(*ty).size);
            ctx.out
                .push_str(&format!("  store {at} [{items}], ptr {t}\n"));
            (t, "ptr".to_string())
        }
        Rvalue::OverflowFlag { op, lhs, rhs, ty } => {
            let (lv, _) = emit_operand(ctx, lhs);
            let (rv2, _) = emit_operand(ctx, rhs);
            let it = llvm_ty(types, *ty);
            let name = match op {
                BinOp::Add | BinOp::CheckedAdd => "add",
                BinOp::Sub | BinOp::CheckedSub => "sub",
                _ => "mul",
            };
            let s = if types.signedness(*ty).unwrap_or(false) {
                "s"
            } else {
                "u"
            };
            let pair = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {pair} = call {{ {it}, i1 }} @llvm.{s}{name}.with.overflow.{it}({it} {lv}, {it} {rv2})\n"
            ));
            let o = ctx.tmp();
            ctx.out
                .push_str(&format!("  {o} = extractvalue {{ {it}, i1 }} {pair}, 1\n"));
            let b = ctx.tmp();
            ctx.out.push_str(&format!("  {b} = zext i1 {o} to i8\n"));
            (b, "i8".to_string())
        }
        Rvalue::Use(p) => {
            let ty = ctx.place_ty(p);
            let addr = ctx.place_addr(p);
            let t = ctx.tmp();
            let llty = llvm_ty(types, ty);
            // B10-R28（R68；GAP-03 A61）：Never 局部（`!`）无值可 load——`load void` 是非法 LLVM IR
            // （`c && diverge()` 的短路 RHS 赋值曾发 `load void` → clang 失败）。Never 与 Unit 同理：
            // 不发 load，返回占位值 + llty="void"；后续 Assign 的 `llty=="void"` 跳过 store（R25/R27）。
            if llty == "void" {
                return ("0".to_string(), "void".to_string());
            }
            ctx.out
                .push_str(&format!("  {t} = load {llty}, ptr {addr}\n"));
            (t, llty)
        }

        Rvalue::StringNew { .. } => (
            "{ i8* null, i64 0, i64 0 }".to_string(),
            "{ i8*, i64, i64 }".to_string(),
        ),

        // OQ-U-10（R34）：Cap<Mmio<T>> 运行时值 = i64 句柄（低 16 位 slot、高位 epoch）；
        // 状态表/有效性/权限/范围/epoch 校验在 `@__man_cap_*` helper（`emit_cap_helpers`）。
        // 铸能力 = 分配状态槽（根权限 read+write、范围 [addr, LIMIT)）。
        Rvalue::CapFromRaw { addr, .. } => {
            let (a, _) = emit_operand(ctx, addr);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = call i64 @__man_cap_new(i64 {a})\n"));
            (t, "i64".to_string())
        }
        // 访问前校验（有效/epoch/权限/范围）→ 返回地址；volatile load 仍在调用方（IR 可见）
        Rvalue::CapMmioRead {
            cap, index, elem, ..
        } => {
            let (cv, _) = emit_operand(ctx, cap);
            let (iv, _) = emit_operand(ctx, index);
            let stride = types.layout_of(*elem).size.max(1);
            let size = types.layout_of(*elem).size;
            // R15：`maxi = LIMIT/stride` 在编译期算好（避免 32 位目标运行期 64 位除法 → __udivdi3）。
            let maxi = user_addr_limit(types) / stride;
            let ap = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ap} = call ptr @__man_cap_access(i64 {cv}, i64 {iv}, i64 {stride}, i64 {size}, i64 0, i64 {maxi})\n"
            ));
            let llty = llvm_ty(types, *elem);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = load volatile {llty}, ptr {ap}, align 1\n"
            ));
            (t, llty)
        }
        Rvalue::CapMmioWrite {
            cap,
            index,
            value,
            elem,
            ..
        } => {
            let (cv, _) = emit_operand(ctx, cap);
            let (iv, _) = emit_operand(ctx, index);
            let (val, vt) = emit_operand(ctx, value);
            let stride = types.layout_of(*elem).size.max(1);
            let size = types.layout_of(*elem).size;
            // R15：同读路径——编译期 maxi，避免 32 位运行期 64 位除法。
            let maxi = user_addr_limit(types) / stride;
            let ap = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ap} = call ptr @__man_cap_access(i64 {cv}, i64 {iv}, i64 {stride}, i64 {size}, i64 1, i64 {maxi})\n"
            ));
            ctx.out
                .push_str(&format!("  store volatile {vt} {val}, ptr {ap}, align 1\n"));
            (String::new(), "void".to_string())
        }
        // OQ-U-10（R34）：派生（读父句柄 → 父有效/权限/范围校验 → 新槽+epoch → 新句柄）
        Rvalue::CapDerive {
            parent,
            read,
            write,
            off,
            len,
            ..
        } => {
            let (pp, _) = emit_operand(ctx, parent);
            let (r, _) = emit_operand(ctx, read);
            let (w, _) = emit_operand(ctx, write);
            let (o, _) = emit_operand(ctx, off);
            let (l, _) = emit_operand(ctx, len);
            let ph = ctx.tmp();
            ctx.out.push_str(&format!("  {ph} = load i64, ptr {pp}\n"));
            let r64 = ctx.tmp();
            ctx.out.push_str(&format!("  {r64} = zext i8 {r} to i64\n"));
            let w64 = ctx.tmp();
            ctx.out.push_str(&format!("  {w64} = zext i8 {w} to i64\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i64 @__man_cap_derive(i64 {ph}, i64 {r64}, i64 {w64}, i64 {o}, i64 {l})\n"
            ));
            (t, "i64".to_string())
        }
        // OQ-U-10（R34）：显式撤销（消费句柄：自身+派生子树失效；已失效则 no-op）
        Rvalue::CapRevoke { cap, .. } => {
            let (h, _) = emit_operand(ctx, cap);
            ctx.out
                .push_str(&format!("  call void @__man_cap_revoke(i64 {h})\n"));
            (String::new(), "void".to_string())
        }
        // OQ-U-10（R34）：安全查询（读能力状态表 → i8 bool；不 panic）
        Rvalue::CapValid { cap, .. } => {
            let (pp, _) = emit_operand(ctx, cap);
            let h = ctx.tmp();
            ctx.out.push_str(&format!("  {h} = load i64, ptr {pp}\n"));
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = call i8 @__man_cap_valid(i64 {h})\n"));
            (t, "i8".to_string())
        }

        // D57：Volatile<T>/Mmio<T> —— 构造是纯值变换；读写发 volatile load/store
        Rvalue::Transparent { value, .. } => emit_operand(ctx, value),
        Rvalue::VolatileRead { place, ty, .. } => {
            let addr = ctx.place_addr(place);
            let llty = llvm_ty(types, *ty);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = load volatile {llty}, ptr {addr}\n"));
            (t, llty)
        }
        Rvalue::VolatileWrite { place, value, .. } => {
            let addr = ctx.place_addr(place);
            let (v, vt) = emit_operand(ctx, value);
            ctx.out
                .push_str(&format!("  store volatile {vt} {v}, ptr {addr}\n"));
            (String::new(), "void".to_string())
        }

        // D57：内存屏障（order 0..=4 → LLVM 名字）
        Rvalue::Fence { order, .. } => {
            // LLVM 没有 monotonic fence（"fence cannot be monotonic"）；
            // Relaxed fence 在 C++11 语义下本来就是 no-op，所以 0 不发指令。
            if *order != 0 {
                ctx.out
                    .push_str(&format!("  fence {}\n", atomic_order(*order)));
            }
            (String::new(), "void".to_string())
        }

        // L9a：取函数地址（符号规则与直接调用一致）
        Rvalue::FnAddr { fn_id } => {
            let name = ctx
                .fn_names
                .get(fn_id.0 as usize)
                .cloned()
                .unwrap_or_else(|| format!("l.fn{}", fn_id.0));
            (format!("@{name}"), "ptr".to_string())
        }

        Rvalue::VecNew { .. } => (
            "{ ptr null, i64 0, i64 0 }".to_string(),
            "{ ptr, i64, i64 }".to_string(),
        ),

        // GL-11c R36：`HashMap<i64, i64>` 第一刀（开放寻址线性探测；表项 24B：key@0/value@8/state@16）
        Rvalue::HashMapNew { .. } => (
            "{ ptr null, i64 0, i64 0 }".to_string(),
            "{ ptr, i64, i64 }".to_string(),
        ),
        Rvalue::HashMapInsert {
            map, key, value, ..
        } => {
            let m = ctx.place_addr(map);
            let (k, _) = emit_operand(ctx, key);
            let (v, _) = emit_operand(ctx, value);
            ctx.out.push_str(&format!(
                "  call void @__man_hashmap_insert(ptr {m}, i64 {k}, i64 {v})\n"
            ));
            (String::new(), "void".to_string())
        }
        Rvalue::HashMapGet { map, key, .. } => {
            let m = ctx.place_addr(map);
            let (k, _) = emit_operand(ctx, key);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i64 @__man_hashmap_get(ptr {m}, i64 {k})\n"
            ));
            (t, "i64".to_string())
        }
        Rvalue::HashMapContains { map, key, .. } => {
            let m = ctx.place_addr(map);
            let (k, _) = emit_operand(ctx, key);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i8 @__man_hashmap_contains(ptr {m}, i64 {k})\n"
            ));
            (t, "i8".to_string())
        }
        Rvalue::HashMapRemove { map, key, .. } => {
            let m = ctx.place_addr(map);
            let (k, _) = emit_operand(ctx, key);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i8 @__man_hashmap_remove(ptr {m}, i64 {k})\n"
            ));
            (t, "i8".to_string())
        }
        Rvalue::HashMapLen { map, .. } => {
            let m = ctx.place_addr(map);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = call i64 @__man_hashmap_len(ptr {m})\n"));
            (t, "i64".to_string())
        }
        Rvalue::HashMapClear { map, .. } => {
            let m = ctx.place_addr(map);
            ctx.out
                .push_str(&format!("  call void @__man_hashmap_clear(ptr {m})\n"));
            (String::new(), "void".to_string())
        }
        // GL-11c R38：容量 API + keys/values 快照
        Rvalue::HashMapWithCapacity { n, .. } => {
            let (n, _) = emit_operand(ctx, n);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ ptr, i64, i64 }} @__man_hashmap_with_capacity(i64 {n})\n"
            ));
            (t, "{ ptr, i64, i64 }".to_string())
        }
        // 2027-01-01 GL-11c：`hashmap_try_with_capacity(n) -> Option<HashMap<i64,i64>>`——helper 返回
        // {ok, ptr, len, cap}；Some → 写 tag + `{ptr, 0, cap}` payload；None → 只写 tag（不 panic）。
        Rvalue::HashMapTryWithCapacity { n, ty } => {
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let (nv, _) = emit_operand(ctx, n);
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call {{ i1, ptr, i64, i64 }} @__man_hashmap_try_with_capacity(i64 {nv})\n"
            ));
            let ok = ctx.tmp();
            let buf = ctx.tmp();
            let cap = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 0\n  {buf} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 1\n  {cap} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 3\n"
            ));
            let some = ctx.tmp();
            let none = ctx.tmp();
            let done = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let nn = none.trim_start_matches('%').to_string();
            let dn = done.trim_start_matches('%').to_string();
            let fp = ctx.tmp();
            let fl = ctx.tmp();
            let fc = ctx.tmp();
            let ts = ctx.tmp();
            let tn = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br i1 {ok}, label %{sn}, label %{nn}\n{sn}:\n  {fp} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store ptr {buf}, ptr {fp}, align 8\n  {fl} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 0, ptr {fl}, align 8\n  {fc} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {cap}, ptr {fc}, align 8\n  {ts} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ts}, align 4\n  br label %{dn}\n{nn}:\n  {tn} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tn}, align 4\n  br label %{dn}\n{dn}:\n",
                payload_off + 8,
                payload_off + 16
            ));
            (slot, "ptr".to_string())
        }
        Rvalue::HashMapCapacity { map, .. } => {
            let m = ctx.place_addr(map);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i64 @__man_hashmap_capacity(ptr {m})\n"
            ));
            (t, "i64".to_string())
        }
        Rvalue::HashMapReserve {
            map, additional, ..
        } => {
            let m = ctx.place_addr(map);
            let (a, _) = emit_operand(ctx, additional);
            ctx.out.push_str(&format!(
                "  call void @__man_hashmap_reserve(ptr {m}, i64 {a})\n"
            ));
            (String::new(), "void".to_string())
        }
        Rvalue::HashMapKeys { map, .. } => {
            let m = ctx.place_addr(map);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ ptr, i64, i64 }} @__man_hashmap_snapshot(ptr {m}, i1 false)\n"
            ));
            (t, "{ ptr, i64, i64 }".to_string())
        }
        Rvalue::HashMapValues { map, .. } => {
            let m = ctx.place_addr(map);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ ptr, i64, i64 }} @__man_hashmap_snapshot(ptr {m}, i1 true)\n"
            ));
            (t, "{ ptr, i64, i64 }".to_string())
        }
        Rvalue::HashMapEntries { map, .. } => {
            let m = ctx.place_addr(map);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ ptr, i64, i64 }} @__man_hashmap_entries(ptr {m})\n"
            ));
            (t, "{ ptr, i64, i64 }".to_string())
        }
        // B2-R2（GL-11c 第三刀）：Entry-lite + shrink_to_fit + try_reserve
        Rvalue::HashMapGetOrInsert {
            map, key, default, ..
        } => {
            let m = ctx.place_addr(map);
            let (k, _) = emit_operand(ctx, key);
            let (d, _) = emit_operand(ctx, default);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i64 @__man_hashmap_get_or_insert(ptr {m}, i64 {k}, i64 {d})\n"
            ));
            (t, "i64".to_string())
        }
        Rvalue::HashMapShrinkToFit { map, .. } => {
            let m = ctx.place_addr(map);
            ctx.out.push_str(&format!(
                "  call void @__man_hashmap_shrink_to_fit(ptr {m})\n"
            ));
            (String::new(), "void".to_string())
        }
        Rvalue::HashMapTryReserve {
            map, additional, ..
        } => {
            let m = ctx.place_addr(map);
            let (a, _) = emit_operand(ctx, additional);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i8 @__man_hashmap_try_reserve(ptr {m}, i64 {a})\n"
            ));
            (t, "i8".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`hashmap_try_insert(m, key, value) -> bool`（i8 0/1）——
        // 失败表不变；成功后插入（预留已保证不扩容）。
        Rvalue::HashMapTryInsert {
            map, key, value, ..
        } => {
            let m = ctx.place_addr(map);
            let (k, _) = emit_operand(ctx, key);
            let (v, _) = emit_operand(ctx, value);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i8 @__man_hashmap_try_insert(ptr {m}, i64 {k}, i64 {v})\n"
            ));
            (t, "i8".to_string())
        }

        // GL-11c R25/R26：`box_new(x)` → malloc(size) + store x；结果是 Box<T>（ptr）。
        Rvalue::BoxNew { value, elem, .. } => {
            let (v, vty) = emit_operand(ctx, value);
            let layout = types.layout_of(*elem);
            let size = layout.size.max(1);
            let align = layout.align.max(1);
            let p = ctx.tmp();
            ctx.out
                .push_str(&format!("  {p} = call ptr @malloc(i64 {size})\n"));
            ctx.out
                .push_str(&format!("  store {vty} {v}, ptr {p}, align {align}\n"));
            (p, "ptr".to_string())
        }

        // 2027-01-02 GL-08/GL-11c：`box_try_new(x) -> Option<Box<T>>`——malloc(size)；
        // 失败返回 None（不 panic），并把已移入的非 Copy 有析构值析构；成功写 Some(ptr)。
        Rvalue::BoxTryNew { value, elem, ty } => {
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let (v, vty) = emit_operand(ctx, value);
            let layout = types.layout_of(*elem);
            let size = layout.size.max(1);
            let align = layout.align.max(1);
            let llty = llvm_ty(types, *elem);
            let p = ctx.tmp();
            ctx.out
                .push_str(&format!("  {p} = call ptr @malloc(i64 {size})\n"));
            let isnull = ctx.tmp();
            ctx.out
                .push_str(&format!("  {isnull} = icmp eq ptr {p}, null\n"));
            let some = ctx.tmp();
            let none = ctx.tmp();
            let done = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let nn = none.trim_start_matches('%').to_string();
            let dn = done.trim_start_matches('%').to_string();
            let needs_drop = types.data(*elem).needs_drop(types);
            let drop_temp = if needs_drop {
                let tmp =
                    ctx.entry_alloca(format!("alloca {llty}, align {align}"), layout.size.max(1));
                ctx.out
                    .push_str(&format!("  store {vty} {v}, ptr {tmp}, align {align}\n"));
                Some(tmp)
            } else {
                None
            };
            let pp = ctx.tmp();
            let ts = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br i1 {isnull}, label %{nn}, label %{sn}\n{sn}:\n  store {vty} {v}, ptr {p}, align {align}\n  {pp} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store ptr {p}, ptr {pp}, align 8\n  {ts} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ts}, align 4\n  br label %{dn}\n{nn}:\n"
            ));
            if let Some(tmp) = drop_temp {
                ctx.out
                    .push_str(&format!("  call void @{}(ptr {tmp})\n", drop_symbol(*elem)));
            }
            let tn = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {tn} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tn}, align 4\n  br label %{dn}\n{dn}:\n"
            ));
            (slot, "ptr".to_string())
        }

        // GL-11c R26：`box_take(b)` → 从堆指针 load T（按值移出）→ free(ptr)；返回 T。
        Rvalue::BoxTake { value, elem, .. } => {
            let (p, _) = emit_operand(ctx, value);
            let layout = types.layout_of(*elem);
            let llty = llvm_ty(types, *elem);
            let align = layout.align.max(1);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = load {llty}, ptr {p}, align {align}\n"));
            ctx.out.push_str(&format!("  call void @free(ptr {p})\n"));
            (t, llty)
        }

        // GAP-07 R27：用户地址句柄（64 位目标；UserPtr = ptr、UserSlice = { i8*, i64 }）。
        // 纯地址转换：不校验、不解引用（copy_in/out 与页表隔离后续轮）。
        Rvalue::UserPtrFrom { addr, .. } => {
            let (a, aty) = emit_operand(ctx, addr);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = inttoptr {aty} {a} to ptr\n"));
            (t, "ptr".to_string())
        }
        Rvalue::UserPtrAddr { ptr, ret } => {
            let (p, _) = emit_operand(ctx, ptr);
            let rty = llvm_ty(types, *ret);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = ptrtoint ptr {p} to {rty}\n"));
            (t, rty)
        }
        // GAP-07 新一批 R13：`user_slice_addr(s)`——切片 ptr 字段（fat 指针字段 0）→ usize（ptrtoint）
        Rvalue::UserSliceAddr { slice, ret } => {
            let (sv, _) = emit_operand(ctx, slice);
            let sp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let rty = llvm_ty(types, *ret);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = ptrtoint ptr {sp} to {rty}\n"));
            (t, rty)
        }
        Rvalue::UserSliceFrom { addr, len, .. } => {
            let (a, aty) = emit_operand(ctx, addr);
            let (l, _) = emit_operand(ctx, len);
            let ap = ctx.tmp();
            ctx.out
                .push_str(&format!("  {ap} = inttoptr {aty} {a} to ptr\n"));
            let s0 = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {s0} = insertvalue {{ i8*, i64 }} zeroinitializer, ptr {ap}, 0\n"
            ));
            let s1 = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {s1} = insertvalue {{ i8*, i64 }} {s0}, i64 {l}, 1\n"
            ));
            (s1, "{ i8*, i64 }".to_string())
        }

        // GAP-07 R28/R37：显式用户内存拷贝——两端都是 `{ i8*, i64 }` 切片；`@__man_user_copy` 按
        // `min(用户长度, 内核长度)` 夹取并逐字节拷贝；成功返回元素数、算术非法返回 -1。
        // checked（R37）直接返回 -1 与空拷贝 0 区分；非 checked（R28）把 -1 映射回 0（fail-closed 契约）。
        Rvalue::UserCopyIn {
            dst,
            src,
            elem,
            checked,
            ..
        } => {
            let (dv, _) = emit_operand(ctx, dst);
            let (sv, _) = emit_operand(ctx, src);
            let dptr = ctx.tmp();
            ctx.out
                .push_str(&format!("  {dptr} = extractvalue {{ i8*, i64 }} {dv}, 0\n"));
            let dlen = ctx.tmp();
            ctx.out
                .push_str(&format!("  {dlen} = extractvalue {{ i8*, i64 }} {dv}, 1\n"));
            let sptr = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sptr} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let slen = ctx.tmp();
            ctx.out
                .push_str(&format!("  {slen} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let esz = types.layout_of(*elem).size;
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call i64 @__man_user_copy(ptr {dptr}, ptr {sptr}, i64 {slen}, i64 {dlen}, i64 {esz}, i1 false)\n"
            ));
            if *checked {
                (r, "i64".to_string())
            } else {
                let neg = ctx.tmp();
                let sel = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {neg} = icmp slt i64 {r}, 0\n  {sel} = select i1 {neg}, i64 0, i64 {r}\n"
                ));
                (sel, "i64".to_string())
            }
        }
        Rvalue::UserCopyOut {
            dst,
            src,
            elem,
            checked,
            ..
        } => {
            let (dv, _) = emit_operand(ctx, dst);
            let (sv, _) = emit_operand(ctx, src);
            let dptr = ctx.tmp();
            ctx.out
                .push_str(&format!("  {dptr} = extractvalue {{ i8*, i64 }} {dv}, 0\n"));
            let dlen = ctx.tmp();
            ctx.out
                .push_str(&format!("  {dlen} = extractvalue {{ i8*, i64 }} {dv}, 1\n"));
            let sptr = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sptr} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let slen = ctx.tmp();
            ctx.out
                .push_str(&format!("  {slen} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let esz = types.layout_of(*elem).size;
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call i64 @__man_user_copy(ptr {dptr}, ptr {sptr}, i64 {dlen}, i64 {slen}, i64 {esz}, i1 true)\n"
            ));
            if *checked {
                (r, "i64".to_string())
            } else {
                let neg = ctx.tmp();
                let sel = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {neg} = icmp slt i64 {r}, 0\n  {sel} = select i1 {neg}, i64 0, i64 {r}\n"
                ));
                (sel, "i64".to_string())
            }
        }

        // GAP-07 新一批 R2：checked 单元素用户内存读/写（0=成功、-1=算术非法/空指针/越界；失败不触碰内存）。
        Rvalue::UserReadChecked {
            slice,
            index,
            out: out_op,
            elem,
            ..
        } => {
            let (sv, _) = emit_operand(ctx, slice);
            let sp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let sl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let (iv, _) = emit_operand(ctx, index);
            let (ov, _) = emit_operand(ctx, out_op);
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call i64 @__man_user_read_chk_{}(ptr {sp}, i64 {sl}, i64 {iv}, ptr {ov})\n",
                elem.0
            ));
            (r, "i64".to_string())
        }
        Rvalue::UserWriteChecked {
            slice,
            index,
            value,
            elem,
            ..
        } => {
            let (sv, _) = emit_operand(ctx, slice);
            let sp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let sl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let (iv, _) = emit_operand(ctx, index);
            let (vv, _) = emit_operand(ctx, value);
            let vty = llvm_ty(types, *elem);
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call i64 @__man_user_write_chk_{}(ptr {sp}, i64 {sl}, i64 {iv}, {vty} {vv})\n",
                elem.0
            ));
            (r, "i64".to_string())
        }
        // GAP-07 新一批 R14：字节级严格批量 checked 读/写——`UserSlice<u8>` + offset/len + 内核缓冲
        // （`&mut [u8]`/`&[u8]`）；严格 `offset+len <= slen` 且 `len <= klen`；重叠/非法 → -1 且不触碰。
        Rvalue::UserReadBytesChecked {
            slice,
            offset,
            len,
            buf,
            ..
        } => {
            let (sv, _) = emit_operand(ctx, slice);
            let sp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let sl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let (ov, _) = emit_operand(ctx, offset);
            let (lv, _) = emit_operand(ctx, len);
            let (bv, _) = emit_operand(ctx, buf);
            let bp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bp} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let bl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call i64 @__man_user_read_bytes_chk(ptr {sp}, i64 {sl}, i64 {ov}, i64 {lv}, ptr {bp}, i64 {bl})\n"
            ));
            (r, "i64".to_string())
        }
        Rvalue::UserWriteBytesChecked {
            slice,
            offset,
            len,
            buf,
            ..
        } => {
            let (sv, _) = emit_operand(ctx, slice);
            let sp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let sl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let (ov, _) = emit_operand(ctx, offset);
            let (lv, _) = emit_operand(ctx, len);
            let (bv, _) = emit_operand(ctx, buf);
            let bp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bp} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let bl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call i64 @__man_user_write_bytes_chk(ptr {sp}, i64 {sl}, i64 {ov}, i64 {lv}, ptr {bp}, i64 {bl})\n"
            ));
            (r, "i64".to_string())
        }
        // GAP-07 R29：用户地址范围**算术**校验（纯计算、不访问内存；不验证映射/权限）。
        // `user_ptr_in_range(p)`：`p != 0 && p <= USER_ADDR_LIMIT`。
        Rvalue::UserPtrInRange { ptr, .. } => {
            let limit = user_addr_limit(types);
            let (p, _) = emit_operand(ctx, ptr);
            let pi = ctx.tmp();
            ctx.out
                .push_str(&format!("  {pi} = ptrtoint ptr {p} to i64\n"));
            let nz = ctx.tmp();
            ctx.out.push_str(&format!("  {nz} = icmp ne i64 {pi}, 0\n"));
            let le = ctx.tmp();
            ctx.out
                .push_str(&format!("  {le} = icmp ule i64 {pi}, {limit}\n"));
            let b = ctx.tmp();
            ctx.out.push_str(&format!("  {b} = and i1 {nz}, {le}\n"));
            let r = ctx.tmp();
            ctx.out.push_str(&format!("  {r} = zext i1 {b} to i8\n"));
            (r, "i8".to_string())
        }
        // `user_slice_in_range(s)`：`len=0` 恒真；否则 `len*esz` 不溢出、`ptr != 0`、
        // `end = ptr + len*esz` 不回绕且 `end <= USER_ADDR_LIMIT`。
        Rvalue::UserSliceInRange { slice, elem, .. } => {
            let limit = user_addr_limit(types);
            let (sv, _) = emit_operand(ctx, slice);
            let sp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let sl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let esz = types.layout_of(*elem).size;
            if esz == 0 {
                // 零大小元素：没有内存访问，恒在范围内（与 copy helper 的 empty 分支一致）。
                let b = ctx.tmp();
                ctx.out.push_str(&format!("  {b} = icmp eq i64 0, 0\n"));
                let r = ctx.tmp();
                ctx.out.push_str(&format!("  {r} = zext i1 {b} to i8\n"));
                (r, "i8".to_string())
            } else {
                let spi = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {spi} = ptrtoint ptr {sp} to i64\n"));
                let slz = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {slz} = icmp eq i64 {sl}, 0\n"));
                // esz != 0（上面的 `if esz == 0` 分支已处理）；用 checked_div 避免 clippy manual-checked-ops。
                let maxn = u64::MAX.checked_div(esz).unwrap_or(u64::MAX);
                let mulovf = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {mulovf} = icmp ugt i64 {sl}, {maxn}\n"));
                let notovf = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {notovf} = xor i1 {mulovf}, true\n"));
                let bytes = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {bytes} = mul i64 {sl}, {esz}\n"));
                let end = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {end} = add i64 {spi}, {bytes}\n"));
                let nowrap = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {nowrap} = icmp ugt i64 {end}, {spi}\n"));
                let nz = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {nz} = icmp ne i64 {spi}, 0\n"));
                let le = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {le} = icmp ule i64 {end}, {limit}\n"));
                let ok1 = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {ok1} = and i1 {nz}, {nowrap}\n"));
                let ok2 = ctx.tmp();
                ctx.out.push_str(&format!("  {ok2} = and i1 {ok1}, {le}\n"));
                let ok3 = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {ok3} = and i1 {ok2}, {notovf}\n"));
                let ok = ctx.tmp();
                ctx.out.push_str(&format!("  {ok} = or i1 {slz}, {ok3}\n"));
                let r = ctx.tmp();
                ctx.out.push_str(&format!("  {r} = zext i1 {ok} to i8\n"));
                (r, "i8".to_string())
            }
        }

        Rvalue::VecLen { value, .. } => {
            let (v, _) = emit_operand(ctx, value);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = extractvalue {{ ptr, i64, i64 }} {v}, 1\n"
            ));
            (t, "i64".to_string())
        }

        Rvalue::VecFree { value, elem, .. } => {
            let (v, _) = emit_operand(ctx, value);
            let p = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {p} = extractvalue {{ ptr, i64, i64 }} {v}, 0\n"
            ));
            // 第 226 轮：非 Copy 元素先逐个析构（用 len 遍历），再 free 缓冲区。
            if types.data(*elem).needs_drop(types) {
                let l = ctx.tmp();
                let c = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {l} = extractvalue {{ ptr, i64, i64 }} {v}, 1\n"
                ));
                ctx.out.push_str(&format!(
                    "  {c} = extractvalue {{ ptr, i64, i64 }} {v}, 2\n"
                ));
                ctx.out.push_str(&format!(
                    "  call void @__man_vec_drop_elems_{}(ptr {p}, i64 {l}, i64 {c})\n",
                    elem.0
                ));
            }
            ctx.out.push_str(&format!("  call void @free(ptr {p})\n"));
            (String::new(), "void".to_string())
        }

        Rvalue::MemReplace { place, value, ty } => {
            // R10：`mem_replace`——旧值 load 到结果，新值 store 进 `*place`（不析构旧值、不复制新值）。
            let p = ctx.place_addr(place);
            let (val, vt) = emit_operand(ctx, value);
            let out_ty = llvm_ty(types, *ty);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = load {out_ty}, ptr {p}\n"));
            ctx.out.push_str(&format!("  store {vt} {val}, ptr {p}\n"));
            (t, out_ty)
        }
        Rvalue::MemSwap { a, b, ty, .. } => {
            // R10：`mem_swap`——两处各 load 一次再交叉 store（不析构、不复制）。
            let pa = ctx.place_addr(a);
            let pb = ctx.place_addr(b);
            let t = llvm_ty(types, *ty);
            let tmp = ctx.tmp();
            let tmp2 = ctx.tmp();
            ctx.out.push_str(&format!("  {tmp} = load {t}, ptr {pa}\n"));
            ctx.out
                .push_str(&format!("  {tmp2} = load {t}, ptr {pb}\n"));
            ctx.out.push_str(&format!("  store {t} {tmp2}, ptr {pa}\n"));
            ctx.out.push_str(&format!("  store {t} {tmp}, ptr {pb}\n"));
            (String::new(), "void".to_string())
        }
        Rvalue::VecPush {
            vec, value, elem, ..
        } => {
            // L8c：调到按元素类型生成的 helper（倍增增长 + memcpy + free）
            let v = ctx.place_addr(vec);
            let (val, vt) = emit_operand(ctx, value);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_push_{}(ptr {v}, {vt} {val})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`vec_try_push(v, x) -> bool`——可失败追加（仅 Copy/纯数据元素）。
        Rvalue::VecTryPush {
            vec, value, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let (val, vt) = emit_operand(ctx, value);
            let ok = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = call i1 @__man_vec_try_push_{}(ptr {v}, {vt} {val})\n",
                elem.0
            ));
            (ok, "i1".to_string())
        }

        Rvalue::VecPop { vec, elem, .. } => {
            let v = ctx.place_addr(vec);
            let ty = llvm_ty(types, *elem);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {ty} @__man_vec_pop_{}(ptr {v})\n",
                elem.0
            ));
            (t, ty)
        }
        Rvalue::VecExtend { vec, src, elem, .. } => {
            let v = ctx.place_addr(vec);
            let (sv, _) = emit_operand(ctx, src);
            let data = ctx.tmp();
            ctx.out
                .push_str(&format!("  {data} = extractvalue {{ ptr, i64 }} {sv}, 0\n"));
            let n = ctx.tmp();
            ctx.out
                .push_str(&format!("  {n} = extractvalue {{ ptr, i64 }} {sv}, 1\n"));
            ctx.out.push_str(&format!(
                "  call void @__man_vec_extend_{}(ptr {v}, ptr {data}, i64 {n})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }
        Rvalue::VecSet {
            vec,
            index,
            value,
            elem,
            ..
        } => {
            let v = ctx.place_addr(vec);
            let (idx, _) = emit_operand(ctx, index);
            let (val, vt) = emit_operand(ctx, value);
            let fy = llvm_ty(types, *elem);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_set_{}(ptr {v}, i64 {idx}, {fy} {val})\n",
                elem.0
            ));
            let _ = vt;
            (String::new(), "void".to_string())
        }
        Rvalue::VecClear { vec, elem, .. } => {
            let v = ctx.place_addr(vec);
            let lenp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {lenp} = getelementptr i8, ptr {v}, i64 8\n"));
            // 第 226 轮：非 Copy 元素先逐个析构，再把 len 归零（cap/缓冲保留可复用）。
            if types.data(*elem).needs_drop(types) {
                let pp = ctx.tmp();
                let lc = ctx.tmp();
                let capp = ctx.tmp();
                let cv = ctx.tmp();
                ctx.out.push_str(&format!("  {pp} = load ptr, ptr {v}\n"));
                ctx.out
                    .push_str(&format!("  {lc} = load i64, ptr {lenp}\n"));
                ctx.out
                    .push_str(&format!("  {capp} = getelementptr i8, ptr {v}, i64 16\n"));
                ctx.out
                    .push_str(&format!("  {cv} = load i64, ptr {capp}\n"));
                ctx.out.push_str(&format!(
                    "  call void @__man_vec_drop_elems_{}(ptr {pp}, i64 {lc}, i64 {cv})\n",
                    elem.0
                ));
            }
            ctx.out
                .push_str(&format!("  store i64 0, ptr {lenp}, align 8\n"));
            (String::new(), "void".to_string())
        }

        // 第 258 轮：`vec_reverse(v)`——原地反转（按元素类型 helper 用栈缓冲交换字节）。
        Rvalue::VecReverse { vec, elem, .. } => {
            let v = ctx.place_addr(vec);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_reverse_{}(ptr {v})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }
        // 第 258 轮：`vec_drain(v, start, end)`——校验/析构 owned 元素/尾部左移/改 len。
        Rvalue::VecDrain {
            vec,
            start,
            end,
            elem,
            ..
        } => {
            let v = ctx.place_addr(vec);
            let (sv, _) = emit_operand(ctx, start);
            let (ev, _) = emit_operand(ctx, end);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_drain_{}(ptr {v}, i64 {sv}, i64 {ev})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }
        // 第 258 轮：`vec_truncate(v, new_len)`——`new_len < len` 时析构尾部并截断；`>= len` no-op。
        Rvalue::VecTruncate {
            vec, new_len, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let (nv, _) = emit_operand(ctx, new_len);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_truncate_{}(ptr {v}, i64 {nv})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }
        // 第 260 轮：`vec_retain(v, pred)`——fn 指针回调稳定筛选（仅 Copy 元素）。
        Rvalue::VecRetain {
            vec, pred, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let (pv, _) = emit_operand(ctx, pred);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_retain_{}(ptr {v}, ptr {pv})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }
        // 第 260 轮：`vec_swap_remove(v, index) -> T`——搬末尾补位并返回被移除元素。
        Rvalue::VecSwapRemove {
            vec, index, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let (iv, _) = emit_operand(ctx, index);
            let ty = llvm_ty(types, *elem);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {ty} @__man_vec_swap_remove_{}(ptr {v}, i64 {iv})\n",
                elem.0
            ));
            (t, ty)
        }
        // 第 261 轮：`vec_sort(v)`——原地升序（稳定插入排序；整数/`char`/`&str`）。
        Rvalue::VecSort { vec, elem, .. } => {
            let v = ctx.place_addr(vec);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_sort_{}(ptr {v})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }
        // 第 263 轮：`vec_contains(v, x) -> bool`——线性查找（只读；整数/bool/char/&str）。
        Rvalue::VecContains {
            vec, value, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let x_ty = if matches!(types.data(*elem), l_types::TyData::String) {
                "{ i8*, i64 }".to_string()
            } else {
                llvm_ty(types, *elem)
            };
            let (xv, _) = emit_operand(ctx, value);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_vec_contains_{}(ptr {v}, {x_ty} {xv})\n",
                elem.0
            ));
            (t, "i1".to_string())
        }
        // 第 263 轮：`vec_position(v, x) -> i64`——首个匹配下标；未找到 -1。
        Rvalue::VecPosition {
            vec, value, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let x_ty = if matches!(types.data(*elem), l_types::TyData::String) {
                "{ i8*, i64 }".to_string()
            } else {
                llvm_ty(types, *elem)
            };
            let (xv, _) = emit_operand(ctx, value);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i64 @__man_vec_position_{}(ptr {v}, {x_ty} {xv})\n",
                elem.0
            ));
            (t, "i64".to_string())
        }
        // B5-R18：`vec_binary_search(v, x) -> i64`——升序二分查找；返回下标或 -1（只读；整数/bool/char/&str）。
        Rvalue::VecBinarySearch {
            vec, value, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let x_ty = if matches!(types.data(*elem), l_types::TyData::String) {
                "{ i8*, i64 }".to_string()
            } else {
                llvm_ty(types, *elem)
            };
            let (xv, _) = emit_operand(ctx, value);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i64 @__man_vec_bsearch_{}(ptr {v}, {x_ty} {xv})\n",
                elem.0
            ));
            (t, "i64".to_string())
        }
        Rvalue::VecGet {
            vec, index, elem, ..
        } => {
            // L8c：越界由 helper 里 `idx >= len` → @l.panic 处理
            let v = ctx.place_addr(vec);
            let (idx, _) = emit_operand(ctx, index);
            let ty = llvm_ty(types, *elem);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {ty} @__man_vec_get_{}(ptr {v}, i64 {idx})\n",
                elem.0
            ));
            (t, ty)
        }

        // 第 227 轮：`vec_insert(v, index, value)`——helper 做边界/增长/memmove。
        Rvalue::VecInsert {
            vec,
            index,
            value,
            elem,
            ..
        } => {
            let v = ctx.place_addr(vec);
            let (idx, _) = emit_operand(ctx, index);
            let (val, vt) = emit_operand(ctx, value);
            let ty = llvm_ty(types, *elem);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_insert_{}(ptr {v}, i64 {idx}, {ty} {val})\n",
                elem.0
            ));
            let _ = vt;
            (String::new(), "void".to_string())
        }

        // 第 227 轮：`vec_remove(v, index) -> T`——helper 取出并左移；owned 元素 move 给调用方。
        Rvalue::VecRemove {
            vec, index, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let (idx, _) = emit_operand(ctx, index);
            let ty = llvm_ty(types, *elem);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {ty} @__man_vec_remove_{}(ptr {v}, i64 {idx})\n",
                elem.0
            ));
            (t, ty)
        }
        Rvalue::VecTake {
            vec, index, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let (idx, _) = emit_operand(ctx, index);
            let ty = llvm_ty(types, *elem);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {ty} @__man_vec_take_{}(ptr {v}, i64 {idx})\n",
                elem.0
            ));
            (t, ty)
        }
        Rvalue::VecAlive {
            vec, index, elem, ..
        } => {
            let v = ctx.place_addr(vec);
            let (idx, _) = emit_operand(ctx, index);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_vec_alive_{}(ptr {v}, i64 {idx})\n",
                elem.0
            ));
            (t, "i1".to_string())
        }
        Rvalue::VecCompact { vec, elem, .. } => {
            let v = ctx.place_addr(vec);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_compact_{}(ptr {v})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }

        // 第 234 轮：`vec_capacity(v)`——读 cap（第 3 字段）。
        Rvalue::VecCapacity { value, .. } => {
            let (v, _) = emit_operand(ctx, value);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = extractvalue {{ ptr, i64, i64 }} {v}, 2\n"
            ));
            (t, "i64".to_string())
        }

        // 第 234 轮：`vec_reserve(v, additional)`——helper 保证容量；溢出/分配失败 panic。
        Rvalue::VecReserve {
            vec,
            additional,
            elem,
            ..
        } => {
            let v = ctx.place_addr(vec);
            let (add, _) = emit_operand(ctx, additional);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_reserve_{}(ptr {v}, i64 {add})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }

        // 第 245 轮：`vec_try_reserve(v, additional) -> bool`——不 panic；溢出/分配失败 false。
        Rvalue::VecTryReserve {
            vec,
            additional,
            elem,
            ..
        } => {
            let v = ctx.place_addr(vec);
            let (add, _) = emit_operand(ctx, additional);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_vec_try_reserve_{}(ptr {v}, i64 {add})\n",
                elem.0
            ));
            (t, "i1".to_string())
        }

        // 234 轮：`vec_shrink_to_fit(v)`——helper 缩到 cap==len（len==0 释放）。
        Rvalue::VecShrinkToFit { vec, elem, .. } => {
            let v = ctx.place_addr(vec);
            ctx.out.push_str(&format!(
                "  call void @__man_vec_shrink_{}(ptr {v})\n",
                elem.0
            ));
            (String::new(), "void".to_string())
        }

        // 第 236 轮：`vec_with_capacity(n)`——helper 返回 `{ptr, len=0, cap=n}`；n==0 不分配。
        Rvalue::VecWithCapacity { n, elem, .. } => {
            let (nv, _) = emit_operand(ctx, n);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ ptr, i64, i64 }} @__man_vec_with_capacity_{}(i64 {nv})\n",
                elem.0
            ));
            (t, "{ ptr, i64, i64 }".to_string())
        }

        // 2027-01-01 GL-11c：`vec_try_with_capacity(n) -> Option<Vec<T>>`——helper 返回 {ok, ptr, len, cap}；
        // Some → 写 tag + `{ptr, 0, cap}` payload；None → 只写 tag（不 panic）。结果按聚合槽整体搬运。
        Rvalue::VecTryWithCapacity { n, elem, ty } => {
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let (nv, _) = emit_operand(ctx, n);
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call {{ i1, ptr, i64, i64 }} @__man_vec_try_with_capacity_{}(i64 {nv})\n",
                elem.0
            ));
            let ok = ctx.tmp();
            let buf = ctx.tmp();
            let cap = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 0\n  {buf} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 1\n  {cap} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 3\n"
            ));
            let some = ctx.tmp();
            let none = ctx.tmp();
            let done = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let nn = none.trim_start_matches('%').to_string();
            let dn = done.trim_start_matches('%').to_string();
            let fp = ctx.tmp();
            let fl = ctx.tmp();
            let fc = ctx.tmp();
            let ts = ctx.tmp();
            let tn = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br i1 {ok}, label %{sn}, label %{nn}\n{sn}:\n  {fp} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store ptr {buf}, ptr {fp}, align 8\n  {fl} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 0, ptr {fl}, align 8\n  {fc} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {cap}, ptr {fc}, align 8\n  {ts} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ts}, align 4\n  br label %{dn}\n{nn}:\n  {tn} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tn}, align 4\n  br label %{dn}\n{dn}:\n",
                payload_off + 8,
                payload_off + 16
            ));
            (slot, "ptr".to_string())
        }

        // 第 237/243 轮：`v[a..b]` / `a[b..c]` / `xs[b..c]`——helper 做边界检查并返回 `{i8*, i64}` 视图。
        Rvalue::VecSlice {
            vec,
            base,
            start,
            end,
            end_open,
            elem,
            ..
        } => {
            let v = ctx.place_addr(vec);
            let (s, _) = emit_operand(ctx, start);
            // 2027-01-01 GL-04f（GAP-33 F8）：`v[a..]`/`v[..]`——end 省略时从基取 len：
            // 数组用常量 N；Vec/String/`&[T]`/`&str` 的 len 都在 `{_, len}` 的偏移 8（与切片 helper 同口径）。
            let e = if *end_open {
                match base {
                    l_mir::SliceBase::Array(n) => format!("{n}"),
                    _ => {
                        let lp = ctx.tmp();
                        ctx.out
                            .push_str(&format!("  {lp} = getelementptr i8, ptr {v}, i64 8\n"));
                        let lv = ctx.tmp();
                        ctx.out.push_str(&format!("  {lv} = load i64, ptr {lp}\n"));
                        lv
                    }
                }
            } else {
                emit_operand(ctx, end).0
            };
            let t = ctx.tmp();
            match base {
                l_mir::SliceBase::Vec => {
                    ctx.out.push_str(&format!(
                        "  {t} = call {{ i8*, i64 }} @__man_vec_slice_{}(ptr {v}, i64 {s}, i64 {e})\n",
                        elem.0
                    ));
                }
                l_mir::SliceBase::Array(n) => {
                    ctx.out.push_str(&format!(
                        "  {t} = call {{ i8*, i64 }} @__man_arr_slice_{}(ptr {v}, i64 {n}, i64 {s}, i64 {e})\n",
                        elem.0
                    ));
                }
                l_mir::SliceBase::Slice => {
                    ctx.out.push_str(&format!(
                        "  {t} = call {{ i8*, i64 }} @__man_slice_slice_{}(ptr {v}, i64 {s}, i64 {e})\n",
                        elem.0
                    ));
                }
                l_mir::SliceBase::Str => {
                    ctx.out.push_str(&format!(
                        "  {t} = call {{ i8*, i64 }} @__man_str_slice_{}(ptr {v}, i64 {s}, i64 {e})\n",
                        elem.0
                    ));
                }
            }
            (t, "{ i8*, i64 }".to_string())
        }

        Rvalue::StrToOwned { s, .. } => {
            let (sv, _) = emit_operand(ctx, s);
            let p = ctx.tmp();
            ctx.out
                .push_str(&format!("  {p} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let n = ctx.tmp();
            ctx.out
                .push_str(&format!("  {n} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call {{ i8*, i64, i64 }} @__man_string_from(ptr {p}, i64 {n})\n"
            ));
            (r, "{ i8*, i64, i64 }".to_string())
        }

        // 2027-01-02 GL-08/GL-11c：`string_try_from(&str) -> Option<String>`——helper 返回
        // {ok, ptr, len, cap}；Some → 写 tag + String payload；None → 只写 tag（不 panic）。
        Rvalue::StrTryToOwned { s, ty } => {
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let (sv, _) = emit_operand(ctx, s);
            let p = ctx.tmp();
            ctx.out
                .push_str(&format!("  {p} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let n = ctx.tmp();
            ctx.out
                .push_str(&format!("  {n} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call {{ i1, ptr, i64, i64 }} @__man_string_try_from(ptr {p}, i64 {n})\n"
            ));
            let ok = ctx.tmp();
            let buf = ctx.tmp();
            let len = ctx.tmp();
            let cap = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 0\n  {buf} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 1\n  {len} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 2\n  {cap} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 3\n"
            ));
            let some = ctx.tmp();
            let none = ctx.tmp();
            let done = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let nn = none.trim_start_matches('%').to_string();
            let dn = done.trim_start_matches('%').to_string();
            let fp = ctx.tmp();
            let fl = ctx.tmp();
            let fc = ctx.tmp();
            let ts = ctx.tmp();
            let tn = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br i1 {ok}, label %{sn}, label %{nn}\n{sn}:\n  {fp} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store ptr {buf}, ptr {fp}, align 8\n  {fl} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {len}, ptr {fl}, align 8\n  {fc} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {cap}, ptr {fc}, align 8\n  {ts} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ts}, align 4\n  br label %{dn}\n{nn}:\n  {tn} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tn}, align 4\n  br label %{dn}\n{dn}:\n",
                payload_off + 8,
                payload_off + 16
            ));
            (slot, "ptr".to_string())
        }

        // 2027-01-02 GL-11c/GL-08：`String::from_utf8(Vec<u8>)`——helper 校验 UTF-8、复制并
        // 释放 Vec 缓冲；返回 {ok, ptr, len, cap}；Some 写 tag+String payload，None 只写 tag。
        Rvalue::StringFromUtf8 { bytes, ty } => {
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let (bv, _) = emit_operand(ctx, bytes);
            let p = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {p} = extractvalue {{ ptr, i64, i64 }} {bv}, 0\n"
            ));
            let n = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {n} = extractvalue {{ ptr, i64, i64 }} {bv}, 1\n"
            ));
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call {{ i1, ptr, i64, i64 }} @__man_string_from_utf8(ptr {p}, i64 {n})\n"
            ));
            let ok = ctx.tmp();
            let buf = ctx.tmp();
            let len = ctx.tmp();
            let cap = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 0\n  {buf} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 1\n  {len} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 2\n  {cap} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 3\n"
            ));
            let some = ctx.tmp();
            let none = ctx.tmp();
            let done = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let nn = none.trim_start_matches('%').to_string();
            let dn = done.trim_start_matches('%').to_string();
            let fp = ctx.tmp();
            let fl = ctx.tmp();
            let fc = ctx.tmp();
            let ts = ctx.tmp();
            let tn = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br i1 {ok}, label %{sn}, label %{nn}\n{sn}:\n  {fp} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store ptr {buf}, ptr {fp}, align 8\n  {fl} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {len}, ptr {fl}, align 8\n  {fc} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {cap}, ptr {fc}, align 8\n  {ts} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ts}, align 4\n  br label %{dn}\n{nn}:\n  {tn} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tn}, align 4\n  br label %{dn}\n{dn}:\n",
                payload_off + 8,
                payload_off + 16
            ));
            (slot, "ptr".to_string())
        }

        Rvalue::StringPushStr { string, s, .. } => {
            let sp = ctx.place_addr(string);
            let (sv, _) = emit_operand(ctx, s);
            let data = ctx.tmp();
            ctx.out
                .push_str(&format!("  {data} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let len = ctx.tmp();
            ctx.out
                .push_str(&format!("  {len} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            ctx.out.push_str(&format!(
                "  call void @__man_string_push_str(ptr {sp}, ptr {data}, i64 {len})\n"
            ));
            (String::new(), "void".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`string_try_push_str(s, &str) -> bool`——可失败追加字节串；
        // 溢出/malloc 失败返回 false 且 String 不变（不 panic）。
        Rvalue::StringTryPushStr { string, s, .. } => {
            let sp = ctx.place_addr(string);
            let (sv, _) = emit_operand(ctx, s);
            let data = ctx.tmp();
            ctx.out
                .push_str(&format!("  {data} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let len = ctx.tmp();
            ctx.out
                .push_str(&format!("  {len} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let ok = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = call i1 @__man_string_try_push_str(ptr {sp}, ptr {data}, i64 {len})\n"
            ));
            (ok, "i1".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`string_try_with_capacity(n) -> Option<String>`——helper 返回
        // {ok, ptr, len, cap}；Some → tag + 空串 {ptr, 0, cap}；None → 只写 tag（不 panic）。
        Rvalue::StringTryWithCapacity { n, ty } => {
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let (nv, _) = emit_operand(ctx, n);
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call {{ i1, ptr, i64, i64 }} @__man_string_try_with_capacity(i64 {nv})\n"
            ));
            let ok = ctx.tmp();
            let buf = ctx.tmp();
            let cap = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 0\n  {buf} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 1\n  {cap} = extractvalue {{ i1, ptr, i64, i64 }} {r}, 3\n"
            ));
            let some = ctx.tmp();
            let none = ctx.tmp();
            let done = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let nnb = none.trim_start_matches('%').to_string();
            let dn = done.trim_start_matches('%').to_string();
            let fp = ctx.tmp();
            let fl = ctx.tmp();
            let fc = ctx.tmp();
            let ts = ctx.tmp();
            let tn = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br i1 {ok}, label %{sn}, label %{nnb}\n{sn}:\n  {fp} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store ptr {buf}, ptr {fp}, align 8\n  {fl} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 0, ptr {fl}, align 8\n  {fc} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {cap}, ptr {fc}, align 8\n  {ts} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ts}, align 4\n  br label %{dn}\n{nnb}:\n  {tn} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tn}, align 4\n  br label %{dn}\n{dn}:\n",
                payload_off + 8,
                payload_off + 16
            ));
            (slot, "ptr".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`string_with_capacity(n) -> String`——预分配容量（n==0 不分配；
        // malloc 失败由 helper panic）。
        Rvalue::StringWithCapacity { n, .. } => {
            let (nv, _) = emit_operand(ctx, n);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ i8*, i64, i64 }} @__man_string_with_capacity(i64 {nv})\n"
            ));
            (t, "{ i8*, i64, i64 }".to_string())
        }
        // 第 252 轮：`string_reserve(s, additional)`——helper 保证容量；溢出/分配失败 panic。
        Rvalue::StringReserve {
            string, additional, ..
        } => {
            let sp = ctx.place_addr(string);
            let (add, _) = emit_operand(ctx, additional);
            ctx.out.push_str(&format!(
                "  call void @__man_string_reserve(ptr {sp}, i64 {add})\n"
            ));
            (String::new(), "void".to_string())
        }
        // 第 252 轮：`string_try_reserve(s, additional) -> bool`——不 panic；失败返回 false（s 不变）。
        Rvalue::StringTryReserve {
            string, additional, ..
        } => {
            let sp = ctx.place_addr(string);
            let (add, _) = emit_operand(ctx, additional);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_string_try_reserve(ptr {sp}, i64 {add})\n"
            ));
            (t, "i1".to_string())
        }
        // 第 252 轮：`string_clear(s)`——len = 0（保留容量、不分配）。
        Rvalue::StringClear { string, .. } => {
            let sp = ctx.place_addr(string);
            let lp = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {lp} = getelementptr i8, ptr {sp}, i64 8\n  store i64 0, ptr {lp}\n"
            ));
            (String::new(), "void".to_string())
        }
        // 第 253 轮：`string_push_char(s, ch)`——UTF-8 编码后经 push_str 追加（可能分配）。
        Rvalue::StringPushChar { string, ch, .. } => {
            let sp = ctx.place_addr(string);
            let (cv, _) = emit_operand(ctx, ch);
            ctx.out.push_str(&format!(
                "  call void @__man_string_push_char(ptr {sp}, i32 {cv})\n"
            ));
            (String::new(), "void".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`string_try_push_char(s, ch) -> bool`——可失败追加一个字符；
        // 溢出/malloc 失败返回 false 且 String 不变（不 panic）。
        Rvalue::StringTryPushChar { string, ch, .. } => {
            let sp = ctx.place_addr(string);
            let (cv, _) = emit_operand(ctx, ch);
            let ok = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = call i1 @__man_string_try_push_char(ptr {sp}, i32 {cv})\n"
            ));
            (ok, "i1".to_string())
        }
        // 第 253 轮：`string_truncate(s, new_len)`——越界/非 UTF-8 边界 panic。
        Rvalue::StringTruncate {
            string, new_len, ..
        } => {
            let sp = ctx.place_addr(string);
            let (nv, _) = emit_operand(ctx, new_len);
            ctx.out.push_str(&format!(
                "  call void @__man_string_truncate(ptr {sp}, i64 {nv})\n"
            ));
            (String::new(), "void".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`string_try_truncate(s, new_len) -> bool`——越界/非字符边界 false。
        Rvalue::StringTryTruncate {
            string, new_len, ..
        } => {
            let sp = ctx.place_addr(string);
            let (nv, _) = emit_operand(ctx, new_len);
            let ok = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = call i1 @__man_string_try_truncate(ptr {sp}, i64 {nv})\n"
            ));
            (ok, "i1".to_string())
        }
        // 第 253 轮：`string_shrink_to_fit(s)`——cap>len 时缩到 len（len==0 释放缓冲）。
        Rvalue::StringShrinkToFit { string, .. } => {
            let sp = ctx.place_addr(string);
            ctx.out
                .push_str(&format!("  call void @__man_string_shrink(ptr {sp})\n"));
            (String::new(), "void".to_string())
        }
        // 第 257 轮：`string_pop(s) -> char`（移除末字符；空串 panic）。
        Rvalue::StringPop { string, .. } => {
            let sp = ctx.place_addr(string);
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = call i32 @__man_string_pop(ptr {sp})\n"));
            (t, "i32".to_string())
        }
        // 第 257 轮：`string_remove(s, byte_idx) -> char`（越界/非字符边界 panic）。
        Rvalue::StringRemove { string, index, .. } => {
            let sp = ctx.place_addr(string);
            let (iv, _) = emit_operand(ctx, index);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i32 @__man_string_remove(ptr {sp}, i64 {iv})\n"
            ));
            (t, "i32".to_string())
        }
        // 第 257 轮：`string_insert(s, byte_idx, ch)`（可能分配；越界/非字符边界 panic）。
        Rvalue::StringInsert {
            string, index, ch, ..
        } => {
            let sp = ctx.place_addr(string);
            let (iv, _) = emit_operand(ctx, index);
            let (cv, _) = emit_operand(ctx, ch);
            ctx.out.push_str(&format!(
                "  call void @__man_string_insert(ptr {sp}, i64 {iv}, i32 {cv})\n"
            ));
            (String::new(), "void".to_string())
        }
        // 第 297 轮（A2）：数组/切片/Vec 断言——调 `@__man_assert_seq`（比较 + host 失败消息）；
        // 返回 i1（通过）。数组值先落 alloca 再取首元素指针；Vec 取 {ptr,len,cap} 前两字段。
        Rvalue::AssertSeq {
            a,
            b,
            elem,
            len,
            is_vec,
            want_eq,
            msg,
            ..
        } => {
            let (av, _) = emit_operand(ctx, a);
            let (bv, _) = emit_operand(ctx, b);
            let (aptr, alen) = if let Some(n) = len {
                let et = llvm_ty(types, *elem);
                let at = format!("[{n} x {et}]");
                let sa = ctx.entry_alloca(
                    format!("alloca {at}, align 8"),
                    types.layout_of(*elem).size * *n,
                );
                ctx.out
                    .push_str(&format!("  store {at} {av}, ptr {sa}, align 8\n"));
                let ap = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {ap} = getelementptr {at}, ptr {sa}, i64 0, i64 0\n"
                ));
                (ap, n.to_string())
            } else if *is_vec {
                let ap = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {ap} = extractvalue {{ ptr, i64, i64 }} {av}, 0\n"
                ));
                let al = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {al} = extractvalue {{ ptr, i64, i64 }} {av}, 1\n"
                ));
                (ap, al)
            } else {
                let ap = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {ap} = extractvalue {{ i8*, i64 }} {av}, 0\n"));
                let al = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {al} = extractvalue {{ i8*, i64 }} {av}, 1\n"));
                (ap, al)
            };
            let (bptr, blen) = if let Some(n) = len {
                let et = llvm_ty(types, *elem);
                let at = format!("[{n} x {et}]");
                let sb = ctx.entry_alloca(
                    format!("alloca {at}, align 8"),
                    types.layout_of(*elem).size * *n,
                );
                ctx.out
                    .push_str(&format!("  store {at} {bv}, ptr {sb}, align 8\n"));
                let bp = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {bp} = getelementptr {at}, ptr {sb}, i64 0, i64 0\n"
                ));
                (bp, n.to_string())
            } else if *is_vec {
                let bp = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {bp} = extractvalue {{ ptr, i64, i64 }} {bv}, 0\n"
                ));
                let bl = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {bl} = extractvalue {{ ptr, i64, i64 }} {bv}, 1\n"
                ));
                (bp, bl)
            } else {
                let bp = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {bp} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
                let bl = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
                (bp, bl)
            };
            let (mptr, mlen, has_msg) = if let Some(m) = msg {
                let (mv, _) = emit_operand(ctx, m);
                let mp = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {mp} = extractvalue {{ i8*, i64 }} {mv}, 0\n"));
                let ml = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {ml} = extractvalue {{ i8*, i64 }} {mv}, 1\n"));
                (mp, ml, "true".to_string())
            } else {
                ("null".to_string(), "0".to_string(), "false".to_string())
            };
            // 元素字节宽 + 打印种类：0=signed int / 1=unsigned int / 2=bool / 3=char。
            let (esz, kind) = match types.data(*elem) {
                TyData::Int { signed, bits } => {
                    ((*bits / 8) as u64, if *signed { 0i32 } else { 1i32 })
                }
                TyData::Bool => (1u64, 2i32),
                TyData::Char => (4u64, 3i32),
                _ => (8u64, 0i32),
            };
            let want = if *want_eq { "true" } else { "false" };
            let do_print = if types.target().freestanding {
                "false"
            } else {
                "true"
            };
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_assert_seq(ptr {aptr}, i64 {alen}, ptr {bptr}, i64 {blen}, i64 {esz}, i32 {kind}, i1 {want}, ptr {mptr}, i64 {mlen}, i1 {has_msg}, i1 {do_print})\n"
            ));
            (t, "i1".to_string())
        }
        Rvalue::StrEq { a, b, .. } => {
            let (av, _) = emit_operand(ctx, a);
            let (bv, _) = emit_operand(ctx, b);
            let ad = ctx.tmp();
            ctx.out
                .push_str(&format!("  {ad} = extractvalue {{ i8*, i64 }} {av}, 0\n"));
            let al = ctx.tmp();
            ctx.out
                .push_str(&format!("  {al} = extractvalue {{ i8*, i64 }} {av}, 1\n"));
            let bd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bd} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let bl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_str_eq(ptr {ad}, i64 {al}, ptr {bd}, i64 {bl})\n"
            ));
            (t, "i1".to_string())
        }
        // 第 255 轮：`str_contains`/`str_starts_with`/`str_ends_with`——按字节子串/前缀/后缀判定
        // （kind: 0=contains、1=starts_with、2=ends_with；空 needle 对三者都恒真）。
        Rvalue::StrPred { a, b, op, .. } => {
            let (av, _) = emit_operand(ctx, a);
            let (bv, _) = emit_operand(ctx, b);
            let ad = ctx.tmp();
            ctx.out
                .push_str(&format!("  {ad} = extractvalue {{ i8*, i64 }} {av}, 0\n"));
            let al = ctx.tmp();
            ctx.out
                .push_str(&format!("  {al} = extractvalue {{ i8*, i64 }} {av}, 1\n"));
            let bd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bd} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let bl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let kind = match op {
                l_mir::StrPredOp::Contains => 0,
                l_mir::StrPredOp::StartsWith => 1,
                l_mir::StrPredOp::EndsWith => 2,
            };
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_str_pred(ptr {ad}, i64 {al}, ptr {bd}, i64 {bl}, i32 {kind})\n"
            ));
            (t, "i1".to_string())
        }
        // 第 255 轮：`str_find(a, b) -> i64`（首个字节下标；未找到 -1；空 needle 0）。
        Rvalue::StrFind { a, b, .. } => {
            let (av, _) = emit_operand(ctx, a);
            let (bv, _) = emit_operand(ctx, b);
            let ad = ctx.tmp();
            ctx.out
                .push_str(&format!("  {ad} = extractvalue {{ i8*, i64 }} {av}, 0\n"));
            let al = ctx.tmp();
            ctx.out
                .push_str(&format!("  {al} = extractvalue {{ i8*, i64 }} {av}, 1\n"));
            let bd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bd} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let bl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i64 @__man_str_find(ptr {ad}, i64 {al}, ptr {bd}, i64 {bl})\n"
            ));
            (t, "i64".to_string())
        }
        // 第 259 轮：`str_rfind(a, b) -> i64`（最后字节下标；未找到 -1；空 needle = a 长度）。
        Rvalue::StrRfind { a, b, .. } => {
            let (av, _) = emit_operand(ctx, a);
            let (bv, _) = emit_operand(ctx, b);
            let ad = ctx.tmp();
            ctx.out
                .push_str(&format!("  {ad} = extractvalue {{ i8*, i64 }} {av}, 0\n"));
            let al = ctx.tmp();
            ctx.out
                .push_str(&format!("  {al} = extractvalue {{ i8*, i64 }} {av}, 1\n"));
            let bd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bd} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let bl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i64 @__man_str_rfind(ptr {ad}, i64 {al}, ptr {bd}, i64 {bl})\n"
            ));
            (t, "i64".to_string())
        }
        // 第 259 轮：`str_trim(s) -> &str`（去两端 ASCII 空白；返回原串子视图）。
        Rvalue::StrTrim { s, .. } => {
            let (sv, _) = emit_operand(ctx, s);
            let d = ctx.tmp();
            ctx.out
                .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let l = ctx.tmp();
            ctx.out
                .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ i8*, i64 }} @__man_str_trim(ptr {d}, i64 {l})\n"
            ));
            (t, "{ i8*, i64 }".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`str_trim_start(s) -> &str`（只去开头 ASCII 空白；原串子视图）。
        Rvalue::StrTrimStart { s, .. } => {
            let (sv, _) = emit_operand(ctx, s);
            let d = ctx.tmp();
            ctx.out
                .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let l = ctx.tmp();
            ctx.out
                .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ i8*, i64 }} @__man_str_trim_start(ptr {d}, i64 {l})\n"
            ));
            (t, "{ i8*, i64 }".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`str_trim_end(s) -> &str`（只去结尾 ASCII 空白；原串子视图）。
        Rvalue::StrTrimEnd { s, .. } => {
            let (sv, _) = emit_operand(ctx, s);
            let d = ctx.tmp();
            ctx.out
                .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let l = ctx.tmp();
            ctx.out
                .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ i8*, i64 }} @__man_str_trim_end(ptr {d}, i64 {l})\n"
            ));
            (t, "{ i8*, i64 }".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`str_is_char_boundary(s, i) -> bool`（helper：不分配）。
        Rvalue::StrIsCharBoundary { s, index, .. } => {
            let (sv, _) = emit_operand(ctx, s);
            let d = ctx.tmp();
            ctx.out
                .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let l = ctx.tmp();
            ctx.out
                .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let (iv, _) = emit_operand(ctx, index);
            let idx64 = if types.target().pointer_bits == 32 {
                let z = ctx.tmp();
                ctx.out.push_str(&format!("  {z} = zext i32 {iv} to i64\n"));
                z
            } else {
                iv
            };
            let res = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {res} = call i1 @__man_str_is_char_boundary(ptr {d}, i64 {l}, i64 {idx64})\n"
            ));
            (res, "i1".to_string())
        }
        // 2027-01-02 GL-11c R12：`str_from_utf8(bytes) -> Option<&str>`（不分配，借视图）。
        Rvalue::StrFromUtf8 { bytes, ty } => {
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let (sv, _) = emit_operand(ctx, bytes);
            let d = ctx.tmp();
            ctx.out
                .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let l = ctx.tmp();
            ctx.out
                .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call {{ i1, i8*, i64 }} @__man_str_from_utf8(ptr {d}, i64 {l})\n"
            ));
            let ok = ctx.tmp();
            let p = ctx.tmp();
            let n = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = extractvalue {{ i1, i8*, i64 }} {r}, 0\n  {p} = extractvalue {{ i1, i8*, i64 }} {r}, 1\n  {n} = extractvalue {{ i1, i8*, i64 }} {r}, 2\n"
            ));
            let some = ctx.tmp();
            let none = ctx.tmp();
            let done = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let nn = none.trim_start_matches('%').to_string();
            let dn = done.trim_start_matches('%').to_string();
            let fp = ctx.tmp();
            let fl = ctx.tmp();
            let ts = ctx.tmp();
            let tn = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br i1 {ok}, label %{sn}, label %{nn}\n{sn}:\n  {fp} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store ptr {p}, ptr {fp}, align 8\n  {fl} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {n}, ptr {fl}, align 8\n  {ts} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ts}, align 4\n  br label %{dn}\n{nn}:\n  {tn} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tn}, align 4\n  br label %{dn}\n{dn}:\n",
                payload_off + 8
            ));
            (slot, "ptr".to_string())
        }
        // 2027-01-02 GL-11c/GL-08：`str_get(s, start, end) -> Option<&str>`——helper 返回
        // {ok, ptr, len}；Some 写 tag + slice 视图，None 只写 tag（不分配、不 panic）。
        Rvalue::StrGet { s, start, end, ty } => {
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let (sv, _) = emit_operand(ctx, s);
            let d = ctx.tmp();
            ctx.out
                .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let l = ctx.tmp();
            ctx.out
                .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let (st, _) = emit_operand(ctx, start);
            let (en, _) = emit_operand(ctx, end);
            let (st64, en64) = if types.target().pointer_bits == 32 {
                let st64 = ctx.tmp();
                let en64 = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {st64} = zext i32 {st} to i64\n  {en64} = zext i32 {en} to i64\n"
                ));
                (st64, en64)
            } else {
                (st, en)
            };
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = call {{ i1, i8*, i64 }} @__man_str_get(ptr {d}, i64 {l}, i64 {st64}, i64 {en64})\n"
            ));
            let ok = ctx.tmp();
            let p = ctx.tmp();
            let n = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ok} = extractvalue {{ i1, i8*, i64 }} {r}, 0\n  {p} = extractvalue {{ i1, i8*, i64 }} {r}, 1\n  {n} = extractvalue {{ i1, i8*, i64 }} {r}, 2\n"
            ));
            let some = ctx.tmp();
            let none = ctx.tmp();
            let done = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let nn = none.trim_start_matches('%').to_string();
            let dn = done.trim_start_matches('%').to_string();
            let fp = ctx.tmp();
            let fl = ctx.tmp();
            let ts = ctx.tmp();
            let tn = ctx.tmp();
            ctx.out.push_str(&format!(
                "  br i1 {ok}, label %{sn}, label %{nn}\n{sn}:\n  {fp} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store ptr {p}, ptr {fp}, align 8\n  {fl} = getelementptr i8, ptr {slot}, i64 {}\n  store i64 {n}, ptr {fl}, align 8\n  {ts} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ts}, align 4\n  br label %{dn}\n{nn}:\n  {tn} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tn}, align 4\n  br label %{dn}\n{dn}:\n",
                payload_off + 8
            ));
            (slot, "ptr".to_string())
        }
        // B5-R22：`string_reverse(s) -> String`（按 UTF-8 码位反转；不修改 s；分配新 String）。
        Rvalue::StrReverse { s, .. } => {
            let (sv, _) = emit_operand(ctx, s);
            let sd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sd} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let sl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ ptr, i64, i64 }} @__man_str_reverse(ptr {sd}, i64 {sl})\n"
            ));
            (t, "{ ptr, i64, i64 }".to_string())
        }
        // B5-R19：`string_replace(s, from, to) -> String`（按字节全量替换；空 from → 拷贝；分配新 String）。
        Rvalue::StrReplace { s, from, to, .. } => {
            let (sv, _) = emit_operand(ctx, s);
            let (fv, _) = emit_operand(ctx, from);
            let (tv, _) = emit_operand(ctx, to);
            let sd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sd} = extractvalue {{ i8*, i64 }} {sv}, 0\n"));
            let sl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"));
            let fd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {fd} = extractvalue {{ i8*, i64 }} {fv}, 0\n"));
            let fl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {fl} = extractvalue {{ i8*, i64 }} {fv}, 1\n"));
            let td = ctx.tmp();
            ctx.out
                .push_str(&format!("  {td} = extractvalue {{ i8*, i64 }} {tv}, 0\n"));
            let tl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {tl} = extractvalue {{ i8*, i64 }} {tv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call {{ ptr, i64, i64 }} @__man_str_replace(ptr {sd}, i64 {sl}, ptr {fd}, i64 {fl}, ptr {td}, i64 {tl})\n"
            ));
            (t, "{ ptr, i64, i64 }".to_string())
        }
        // 第 246 轮：`&str`/`&mut str` 的 `<`/`<=`/`>`/`>=`——`@__man_str_cmp` → -1/0/1，
        // 与 0 做有符号整数比较并 zext 成 i8（bool）。
        Rvalue::StrCmp { a, b, op, .. } => {
            let (av, _) = emit_operand(ctx, a);
            let (bv, _) = emit_operand(ctx, b);
            let ad = ctx.tmp();
            ctx.out
                .push_str(&format!("  {ad} = extractvalue {{ i8*, i64 }} {av}, 0\n"));
            let al = ctx.tmp();
            ctx.out
                .push_str(&format!("  {al} = extractvalue {{ i8*, i64 }} {av}, 1\n"));
            let bd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bd} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let bl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let c = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {c} = call i32 @__man_str_cmp(ptr {ad}, i64 {al}, ptr {bd}, i64 {bl})\n"
            ));
            let pred = match op {
                BinOp::Lt => "slt",
                BinOp::Le => "sle",
                BinOp::Gt => "sgt",
                BinOp::Ge => "sge",
                _ => "slt",
            };
            let t = ctx.tmp();
            ctx.out
                .push_str(&format!("  {t} = icmp {pred} i32 {c}, 0\n"));
            let z = ctx.tmp();
            ctx.out.push_str(&format!("  {z} = zext i1 {t} to i8\n"));
            (z, "i8".to_string())
        }
        Rvalue::StringEq { a, b, .. } => {
            let (av, _) = emit_operand(ctx, a);
            let (bv, _) = emit_operand(ctx, b);
            let ad = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ad} = extractvalue {{ ptr, i64, i64 }} {av}, 0\n"
            ));
            let al = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {al} = extractvalue {{ ptr, i64, i64 }} {av}, 1\n"
            ));
            let bd = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {bd} = extractvalue {{ ptr, i64, i64 }} {bv}, 0\n"
            ));
            let bl = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {bl} = extractvalue {{ ptr, i64, i64 }} {bv}, 1\n"
            ));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_str_eq(ptr {ad}, i64 {al}, ptr {bd}, i64 {bl})\n"
            ));
            (t, "i1".to_string())
        }
        Rvalue::StringEqStr { string, s, .. } => {
            let (av, _) = emit_operand(ctx, string);
            let (bv, _) = emit_operand(ctx, s);
            let ad = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ad} = extractvalue {{ ptr, i64, i64 }} {av}, 0\n"
            ));
            let al = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {al} = extractvalue {{ ptr, i64, i64 }} {av}, 1\n"
            ));
            let bd = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bd} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let bl = ctx.tmp();
            ctx.out
                .push_str(&format!("  {bl} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_str_eq(ptr {ad}, i64 {al}, ptr {bd}, i64 {bl})\n"
            ));
            (t, "i1".to_string())
        }

        Rvalue::StringLen { value, .. } => {
            let (v, _) = emit_operand(ctx, value);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = extractvalue {{ i8*, i64, i64 }} {v}, 1\n"
            ));
            (t, "i64".to_string())
        }
        // 第 252 轮：`string_capacity(s)`——读 cap（第 3 字段）。
        Rvalue::StringCapacity { value, .. } => {
            let (v, _) = emit_operand(ctx, value);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = extractvalue {{ i8*, i64, i64 }} {v}, 2\n"
            ));
            (t, "i64".to_string())
        }
        // 第 207 轮：`&String`/`&mut String` → `&str`：从指向 String 的指针读 ptr/len 并构造 `{ptr,len}`。
        Rvalue::StrFromString { string, .. } => {
            let (s, _) = emit_operand(ctx, string);
            let sv = ctx.tmp();
            ctx.out
                .push_str(&format!("  {sv} = load {{ i8*, i64, i64 }}, ptr {s}\n"));
            let p = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {p} = extractvalue {{ i8*, i64, i64 }} {sv}, 0\n"
            ));
            let ln = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {ln} = extractvalue {{ i8*, i64, i64 }} {sv}, 1\n"
            ));
            let a = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {a} = insertvalue {{ i8*, i64 }} undef, ptr {p}, 0\n"
            ));
            let b = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {b} = insertvalue {{ i8*, i64 }} {a}, i64 {ln}, 1\n"
            ));
            (b, "{ i8*, i64 }".to_string())
        }

        Rvalue::StringFree { value, .. } => {
            let (v, _) = emit_operand(ctx, value);
            let p = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {p} = extractvalue {{ i8*, i64, i64 }} {v}, 0\n"
            ));
            ctx.out.push_str(&format!("  call void @free(ptr {p})\n"));
            (String::new(), "void".to_string())
        }
        // L5-format D：format —— 先把片段写进临时 String，再整体 load 出来
        Rvalue::Format { parts, .. } => {
            let sp = emit_format_buffer(ctx, parts);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = load {{ i8*, i64, i64 }}, ptr {sp}, align 8\n"
            ));
            (t, "{ i8*, i64, i64 }".to_string())
        }
        // L5-format D：print —— 直接写 stdout，不建中间 String
        Rvalue::Print { parts, .. } => {
            let sp = emit_format_buffer(ctx, parts);
            let sv = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {sv} = load {{ i8*, i64, i64 }}, ptr {sp}, align 8\n"
            ));
            let d = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {d} = extractvalue {{ i8*, i64, i64 }} {sv}, 0\n"
            ));
            let l = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {l} = extractvalue {{ i8*, i64, i64 }} {sv}, 1\n"
            ));
            ctx.out
                .push_str(&format!("  call void @__man_print_str(ptr {d}, i64 {l})\n"));
            (String::new(), "void".to_string())
        }
        // L5-format D 阶段 C：kprint(fmt) —— UART sink（x86 freestanding；checker 已限目标）
        Rvalue::Kprint { parts, .. } => {
            let buf = ctx.entry_alloca("alloca [64 x i8], align 1".to_string(), 64);
            for p in parts {
                match p {
                    l_mir::FormatPart::Lit { index } => {
                        let len = ctx
                            .strings
                            .get(*index as usize)
                            .map(|s| s.len())
                            .unwrap_or(0);
                        let gp = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {gp} = getelementptr [{len} x i8], ptr @.str.{index}, i64 0, i64 0\n"
                        ));
                        ctx.out.push_str(&format!(
                            "  call void @__man_kprint_bytes(ptr {gp}, i64 {len})\n"
                        ));
                    }
                    l_mir::FormatPart::Str { value, spec } => {
                        let (v, _) = emit_operand(ctx, value);
                        let d = ctx.tmp();
                        ctx.out
                            .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {v}, 0\n"));
                        let l = ctx.tmp();
                        ctx.out
                            .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {v}, 1\n"));
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let fill: u64 = spec.fill as u64;
                            let end = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_str_pad(ptr {buf}, i64 64, i64 0, ptr {d}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                            ));
                            ctx.out.push_str(&format!(
                                "  call void @__man_kprint_bytes(ptr {buf}, i64 {end})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  call void @__man_kprint_bytes(ptr {d}, i64 {l})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::String { value, spec } => {
                        let (v, _) = emit_operand(ctx, value);
                        let d = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {d} = extractvalue {{ i8*, i64, i64 }} {v}, 0\n"
                        ));
                        let l = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {l} = extractvalue {{ i8*, i64, i64 }} {v}, 1\n"
                        ));
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let fill: u64 = spec.fill as u64;
                            let end = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_str_pad(ptr {buf}, i64 64, i64 0, ptr {d}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                            ));
                            ctx.out.push_str(&format!(
                                "  call void @__man_kprint_bytes(ptr {buf}, i64 {end})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  call void @__man_kprint_bytes(ptr {d}, i64 {l})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::Char { value, spec } => {
                        let (v, vt) = emit_operand(ctx, value);
                        let cv = if vt == "i32" {
                            v
                        } else {
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!("  {t} = zext {vt} {v} to i32\n"));
                            t
                        };
                        let cb = ctx.entry_alloca("alloca [4 x i8], align 1".to_string(), 4);
                        let clen = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {clen} = call i64 @__man_char_utf8(ptr {cb}, i32 {cv})\n"
                        ));
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let fill: u64 = spec.fill as u64;
                            let end = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_str_pad(ptr {buf}, i64 64, i64 0, ptr {cb}, i64 {clen}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                            ));
                            ctx.out.push_str(&format!(
                                "  call void @__man_kprint_bytes(ptr {buf}, i64 {end})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  call void @__man_kprint_bytes(ptr {cb}, i64 {clen})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::Bool { value, spec } => {
                        let (v, _) = emit_operand(ctx, value);
                        let p = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {p} = select i1 {v}, ptr @.man.true.i, ptr @.man.false.i\n"
                        ));
                        let l = ctx.tmp();
                        ctx.out
                            .push_str(&format!("  {l} = select i1 {v}, i64 4, i64 5\n"));
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let fill: u64 = spec.fill as u64;
                            let end = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_str_pad(ptr {buf}, i64 64, i64 0, ptr {p}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                            ));
                            ctx.out.push_str(&format!(
                                "  call void @__man_kprint_bytes(ptr {buf}, i64 {end})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  call void @__man_kprint_bytes(ptr {p}, i64 {l})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::Int { value, ty, spec } => {
                        let (v, vt) = emit_operand(ctx, value);
                        let unsigned =
                            matches!(ctx.types.data(*ty), TyData::Int { signed: false, .. });
                        let v64 = if vt == "i64" {
                            v
                        } else {
                            let w = ctx.tmp();
                            let ext = if unsigned { "zext" } else { "sext" };
                            ctx.out
                                .push_str(&format!("  {w} = {ext} {vt} {v} to i64\n"));
                            w
                        };
                        let end = ctx.tmp();
                        let bits = match ctx.types.data(*ty) {
                            TyData::Int { bits, .. } => *bits as u64,
                            _ => 64,
                        };
                        let (base, upper): (u64, u64) = match spec.radix {
                            l_frontend::ast::FormatRadix::Dec => (10, 0),
                            l_frontend::ast::FormatRadix::HexLower => (16, 0),
                            l_frontend::ast::FormatRadix::HexUpper => (16, 1),
                            l_frontend::ast::FormatRadix::Bin => (2, 0),
                        };
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let zero: u64 = if spec.zero { 1 } else { 0 };
                            let fill: u64 = if spec.zero { 48 } else { spec.fill as u64 };
                            let dec_signed: u64 = if base == 10 && !unsigned { 1 } else { 0 };
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_int_pad(ptr {buf}, i64 64, i64 0, i64 {v64}, i64 {bits}, i64 {base}, i64 {upper}, i64 {w}, i64 {align_code}, i64 {zero}, i64 {dec_signed}, i64 {fill})\n"
                            ));
                        } else if base == 10 {
                            let helper = if unsigned {
                                "__man_fmt_u64"
                            } else {
                                "__man_fmt_i64"
                            };
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @{helper}(ptr {buf}, i64 64, i64 0, i64 {v64})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_radix(ptr {buf}, i64 64, i64 0, i64 {v64}, i64 {bits}, i64 {base}, i64 {upper})\n"
                            ));
                        }
                        ctx.out.push_str(&format!(
                            "  call void @__man_kprint_bytes(ptr {buf}, i64 {end})\n"
                        ));
                    }
                    l_mir::FormatPart::Float { value, spec, .. } => {
                        let (v, vt) = emit_operand(ctx, value);
                        let d = if vt == "float" {
                            let w = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {w} = fpext float {v} to double\n"));
                            w
                        } else {
                            v
                        };
                        let end = ctx.tmp();
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let zero: u64 = if spec.zero { 1 } else { 0 };
                            let fill: u64 = if spec.zero { 48 } else { spec.fill as u64 };
                            let hasprec: u64 = if spec.precision.is_some() { 1 } else { 0 };
                            let prec: u64 = spec.precision.unwrap_or(0) as u64;
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_f64_pad(ptr {buf}, i64 64, i64 0, double {d}, i64 {hasprec}, i64 {prec}, i64 {w}, i64 {align_code}, i64 {zero}, i64 {fill})\n"
                            ));
                        } else if let Some(prec) = spec.precision {
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_f64_prec(ptr {buf}, i64 64, i64 0, double {d}, i64 {prec})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  {end} = call i64 @__man_fmt_f64(ptr {buf}, i64 64, i64 0, double {d})\n"
                            ));
                        }
                        ctx.out.push_str(&format!(
                            "  call void @__man_kprint_bytes(ptr {buf}, i64 {end})\n"
                        ));
                    }
                }
            }
            (String::new(), "void".to_string())
        }
        // L5-format D 阶段 B：format_into(buf, fmt) —— 无堆 sink；返回 `Result<usize, usize>`
        Rvalue::FormatInto { buf, parts, ret } => {
            let (bv, _) = emit_operand(ctx, buf);
            let dp = ctx.tmp();
            ctx.out
                .push_str(&format!("  {dp} = extractvalue {{ i8*, i64 }} {bv}, 0\n"));
            let cap = ctx.tmp();
            ctx.out
                .push_str(&format!("  {cap} = extractvalue {{ i8*, i64 }} {bv}, 1\n"));
            let mut pos = "0".to_string();
            for p in parts {
                let t = ctx.tmp();
                match p {
                    l_mir::FormatPart::Lit { index } => {
                        let len = ctx
                            .strings
                            .get(*index as usize)
                            .map(|s| s.len())
                            .unwrap_or(0);
                        let gp = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {gp} = getelementptr [{len} x i8], ptr @.str.{index}, i64 0, i64 0\n"
                        ));
                        ctx.out.push_str(&format!(
                            "  {t} = call i64 @__man_fmt_copy(ptr {dp}, i64 {cap}, i64 {pos}, ptr {gp}, i64 {len})\n"
                        ));
                    }
                    l_mir::FormatPart::Int { value, ty, spec } => {
                        let (v, vt) = emit_operand(ctx, value);
                        let unsigned =
                            matches!(ctx.types.data(*ty), TyData::Int { signed: false, .. });
                        let v64 = if vt == "i64" {
                            v
                        } else {
                            let w = ctx.tmp();
                            let ext = if unsigned { "zext" } else { "sext" };
                            ctx.out
                                .push_str(&format!("  {w} = {ext} {vt} {v} to i64\n"));
                            w
                        };
                        let bits = match ctx.types.data(*ty) {
                            TyData::Int { bits, .. } => *bits as u64,
                            _ => 64,
                        };
                        let (base, upper): (u64, u64) = match spec.radix {
                            l_frontend::ast::FormatRadix::Dec => (10, 0),
                            l_frontend::ast::FormatRadix::HexLower => (16, 0),
                            l_frontend::ast::FormatRadix::HexUpper => (16, 1),
                            l_frontend::ast::FormatRadix::Bin => (2, 0),
                        };
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let zero: u64 = if spec.zero { 1 } else { 0 };
                            let fill: u64 = if spec.zero { 48 } else { spec.fill as u64 };
                            let dec_signed: u64 = if base == 10 && !unsigned { 1 } else { 0 };
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_int_pad(ptr {dp}, i64 {cap}, i64 {pos}, i64 {v64}, i64 {bits}, i64 {base}, i64 {upper}, i64 {w}, i64 {align_code}, i64 {zero}, i64 {dec_signed}, i64 {fill})\n"
                            ));
                        } else if base == 10 {
                            let helper = if unsigned {
                                "__man_fmt_u64"
                            } else {
                                "__man_fmt_i64"
                            };
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @{helper}(ptr {dp}, i64 {cap}, i64 {pos}, i64 {v64})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_radix(ptr {dp}, i64 {cap}, i64 {pos}, i64 {v64}, i64 {bits}, i64 {base}, i64 {upper})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::Bool { value, spec } => {
                        let (v, vt) = emit_operand(ctx, value);
                        let v = bool_to_i1(ctx, &v, &vt);
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let fill: u64 = spec.fill as u64;
                            let p = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p} = select i1 {v}, ptr @.man.true.i, ptr @.man.false.i\n"
                            ));
                            let l = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {l} = select i1 {v}, i64 4, i64 5\n"));
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_str_pad(ptr {dp}, i64 {cap}, i64 {pos}, ptr {p}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_bool(ptr {dp}, i64 {cap}, i64 {pos}, i1 {v})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::Str { value, spec } => {
                        let (v, _) = emit_operand(ctx, value);
                        let d = ctx.tmp();
                        ctx.out
                            .push_str(&format!("  {d} = extractvalue {{ i8*, i64 }} {v}, 0\n"));
                        let l = ctx.tmp();
                        ctx.out
                            .push_str(&format!("  {l} = extractvalue {{ i8*, i64 }} {v}, 1\n"));
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let fill: u64 = spec.fill as u64;
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_str_pad(ptr {dp}, i64 {cap}, i64 {pos}, ptr {d}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_copy(ptr {dp}, i64 {cap}, i64 {pos}, ptr {d}, i64 {l})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::String { value, spec } => {
                        let (v, _) = emit_operand(ctx, value);
                        let d = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {d} = extractvalue {{ i8*, i64, i64 }} {v}, 0\n"
                        ));
                        let l = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {l} = extractvalue {{ i8*, i64, i64 }} {v}, 1\n"
                        ));
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let fill: u64 = spec.fill as u64;
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_str_pad(ptr {dp}, i64 {cap}, i64 {pos}, ptr {d}, i64 {l}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_copy(ptr {dp}, i64 {cap}, i64 {pos}, ptr {d}, i64 {l})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::Char { value, spec } => {
                        let (v, vt) = emit_operand(ctx, value);
                        let cv = if vt == "i32" {
                            v
                        } else {
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!("  {t} = zext {vt} {v} to i32\n"));
                            t
                        };
                        let cb = ctx.entry_alloca("alloca [4 x i8], align 1".to_string(), 4);
                        let clen = ctx.tmp();
                        ctx.out.push_str(&format!(
                            "  {clen} = call i64 @__man_char_utf8(ptr {cb}, i32 {cv})\n"
                        ));
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let fill: u64 = spec.fill as u64;
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_str_pad(ptr {dp}, i64 {cap}, i64 {pos}, ptr {cb}, i64 {clen}, i64 {w}, i64 {align_code}, i64 0, i64 {fill})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_copy(ptr {dp}, i64 {cap}, i64 {pos}, ptr {cb}, i64 {clen})\n"
                            ));
                        }
                    }
                    l_mir::FormatPart::Float { value, spec, .. } => {
                        let (v, vt) = emit_operand(ctx, value);
                        let d = if vt == "float" {
                            let w = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {w} = fpext float {v} to double\n"));
                            w
                        } else {
                            v
                        };
                        if let Some(w) = spec.width {
                            let align_code: u64 = match spec.align {
                                l_frontend::ast::FormatAlign::Right => 0,
                                l_frontend::ast::FormatAlign::Left => 1,
                                l_frontend::ast::FormatAlign::Center => 2,
                            };
                            let zero: u64 = if spec.zero { 1 } else { 0 };
                            let fill: u64 = if spec.zero { 48 } else { spec.fill as u64 };
                            let hasprec: u64 = if spec.precision.is_some() { 1 } else { 0 };
                            let prec: u64 = spec.precision.unwrap_or(0) as u64;
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_f64_pad(ptr {dp}, i64 {cap}, i64 {pos}, double {d}, i64 {hasprec}, i64 {prec}, i64 {w}, i64 {align_code}, i64 {zero}, i64 {fill})\n"
                            ));
                        } else if let Some(prec) = spec.precision {
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_f64_prec(ptr {dp}, i64 {cap}, i64 {pos}, double {d}, i64 {prec})\n"
                            ));
                        } else {
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_fmt_f64(ptr {dp}, i64 {cap}, i64 {pos}, double {d})\n"
                            ));
                        }
                    }
                }
                pos = t;
            }
            // 造 `Result<usize, usize>`：`Ok(pos)` / `Err(所需字节数)`
            let layout = ctx.types.layout_of(*ret);
            let fits = ctx.tmp();
            ctx.out
                .push_str(&format!("  {fits} = icmp ule i64 {pos}, {cap}\n"));
            let tag = ctx.tmp();
            ctx.out
                .push_str(&format!("  {tag} = select i1 {fits}, i32 0, i32 1\n"));
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    layout.size.max(1),
                    layout.align.max(1)
                ),
                layout.size,
            );
            ctx.out
                .push_str(&format!("  store i32 {tag}, ptr {slot}, align 4\n"));
            let payload_off = ctx.types.enum_payload_field_offset(*ret, 0, 0).unwrap_or(4);
            let pay = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {pay} = getelementptr i8, ptr {slot}, i64 {payload_off}\n"
            ));
            ctx.out
                .push_str(&format!("  store i64 {pos}, ptr {pay}, align 8\n"));
            let llty = llvm_ty(ctx.types, *ret);
            let val = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {val} = load {llty}, ptr {slot}, align {}\n",
                layout.align.max(1)
            ));
            (val, llty)
        }

        Rvalue::StrLit { index, ty } => {
            // L8b-5：构造 &str 胖指针 {ptr, len}（指向只读的 @.str.N）
            let n = ctx
                .strings
                .get(*index as usize)
                .map(|s| s.len())
                .unwrap_or(0);
            let p = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {p} = getelementptr [{n} x i8], ptr @.str.{index}, i64 0, i64 0\n"
            ));
            let align = types.layout_of(*ty).align.max(1);
            let slot = ctx.entry_alloca(
                format!("alloca {{ i8*, i64 }}, align {align}"),
                types.layout_of(*ty).size,
            );
            let f0 = ctx.tmp();
            ctx.out
                .push_str(&format!("  {f0} = getelementptr i8, ptr {slot}, i64 0\n"));
            ctx.out.push_str(&format!("  store ptr {p}, ptr {f0}\n"));
            let ptr_size = types.layout_of(*ty).size / 2;
            let f1 = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {f1} = getelementptr i8, ptr {slot}, i64 {ptr_size}\n"
            ));
            ctx.out.push_str(&format!("  store i64 {n}, ptr {f1}\n"));
            let v = ctx.tmp();
            ctx.out
                .push_str(&format!("  {v} = load {{ i8*, i64 }}, ptr {slot}\n"));
            (v, "{ i8*, i64 }".to_string())
        }
        Rvalue::Alloc { size, ret } => {
            // L8b-4：`alloc(size, align)` → G8-0 起走 checked helper：
            // malloc 失败（null）→ panic，不再把 null 交给安全代码（GAP-17）。
            let (sz, szty) = emit_operand(ctx, size);
            let u = ctx.tmp();
            let lt = llvm_ty(types, *ret);
            let n64 = if szty == "i32" {
                let z = ctx.tmp();
                ctx.out.push_str(&format!("  {z} = zext i32 {sz} to i64\n"));
                z
            } else {
                sz.to_string()
            };
            ctx.out.push_str(&format!(
                "  {u} = call ptr @__man_alloc_checked(i64 {n64})\n"
            ));
            (u, lt)
        }

        Rvalue::AllocZeroed { size, ret } => {
            // 2027-01-02 GL-08/GL-11c：`alloc_zeroed(size, align)` → checked helper（OOM panic + 清零）。
            let (sz, szty) = emit_operand(ctx, size);
            let u = ctx.tmp();
            let lt = llvm_ty(types, *ret);
            let n64 = if szty == "i32" {
                let z = ctx.tmp();
                ctx.out.push_str(&format!("  {z} = zext i32 {sz} to i64\n"));
                z
            } else {
                sz.to_string()
            };
            ctx.out.push_str(&format!(
                "  {u} = call ptr @__man_alloc_zeroed_checked(i64 {n64})\n"
            ));
            (u, lt)
        }

        Rvalue::Free { ptr, .. } => {
            // L8b-4：`free(ptr)` → CRT `free(ptr)`
            let (p, pt) = emit_operand(ctx, ptr);
            ctx.out.push_str(&format!("  call void @free({pt} {p})\n"));
            (String::new(), "void".to_string())
        }

        Rvalue::AtomicLoad { ptr, ty, order } => {
            // L8b-3：`load atomic`。checker 已按 load 允许集校验过内存序。
            // LLVM 要求原子指令**显式非零对齐**（否则 verifier 报错）。
            let (p, _) = emit_operand(ctx, ptr);
            let u = ctx.tmp();
            let lt = llvm_ty(types, *ty);
            let align = types.layout_of(*ty).align.max(1);
            ctx.out.push_str(&format!(
                "  {u} = load atomic {lt}, ptr {p} {}, align {align}\n",
                atomic_order(*order)
            ));
            (u, lt)
        }

        Rvalue::AtomicStore {
            ptr,
            value,
            ty,
            order,
            ..
        } => {
            // L8b-3：`store atomic`（无返回值 → ("", "void")，与 void 调用同一约定）。
            let (p, _) = emit_operand(ctx, ptr);
            let (v, vt) = emit_operand(ctx, value);
            let align = types.layout_of(*ty).align.max(1);
            ctx.out.push_str(&format!(
                "  store atomic {vt} {v}, ptr {p} {}, align {align}\n",
                atomic_order(*order)
            ));
            (String::new(), "void".to_string())
        }

        Rvalue::AtomicRmw {
            op,
            ptr,
            value,
            ty,
            order,
        } => {
            // L8b-3：`atomicrmw add|xchg`，返回旧值。
            let (p, _) = emit_operand(ctx, ptr);
            let (v, vt) = emit_operand(ctx, value);
            let u = ctx.tmp();
            let lt = llvm_ty(types, *ty);
            let align = types.layout_of(*ty).align.max(1);
            let opname = match op {
                l_mir::AtomicRmwOp::Add => "add",
                l_mir::AtomicRmwOp::Exchange => "xchg",
            };
            ctx.out.push_str(&format!(
                "  {u} = atomicrmw {opname} ptr {p}, {vt} {v} {}, align {align}\n",
                atomic_order(*order)
            ));
            (u, lt)
        }

        Rvalue::AtomicCmpxchg {
            ptr,
            expected,
            new,
            ty,
            order,
        } => {
            // L8b-3：`cmpxchg` 返回 {ty, i1}；取旧值（成功与否 = old == expected）。
            let (p, _) = emit_operand(ctx, ptr);
            let (e, et) = emit_operand(ctx, expected);
            let (n, nt) = emit_operand(ctx, new);
            let lt = llvm_ty(types, *ty);
            let align = types.layout_of(*ty).align.max(1);
            let r = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {r} = cmpxchg ptr {p}, {et} {e}, {nt} {n} {}, align {align}\n",
                atomic_cmpxchg_orders(*order)
            ));
            let u = ctx.tmp();
            ctx.out
                .push_str(&format!("  {u} = extractvalue {{ {lt}, i1 }} {r}, 0\n"));
            (u, lt)
        }

        Rvalue::Const(c) => match c {
            l_mir::ConstValue::Int { value, ty } => {
                (int_const(*value, *ty, types), llvm_ty(types, *ty))
            }
            l_mir::ConstValue::Bool(b) => (
                if *b { "1".to_string() } else { "0".to_string() },
                "i8".to_string(),
            ),
            l_mir::ConstValue::Char(c) => (format!("{}", *c as u32), "i32".to_string()),
            l_mir::ConstValue::Unit => ("0".to_string(), "i8".to_string()),
            // D67：vtable 常量地址（符号在模块级发成 `@l.vtable.<trait>.<ty>`）
            l_mir::ConstValue::Vtable { trait_id, ty } => (
                format!("@l.vtable.{}.{}", trait_id, ty.0),
                "ptr".to_string(),
            ),
            // D67 S3：闭包 code 指针（函数符号）
            l_mir::ConstValue::FnPtr(id) => (
                format!(
                    "@{}",
                    ctx.fn_names
                        .get(id.0 as usize)
                        .cloned()
                        .unwrap_or_else(|| format!("l.fn{}", id.0))
                ),
                "ptr".to_string(),
            ),
            // D67 S3c：`dyn Fn` 签名的 vtable（模块级发成 `@l.vtable.fn.<ty>`）
            l_mir::ConstValue::FnVtable { ty } => {
                (format!("@l.vtable.fn.{}", ty.0), "ptr".to_string())
            }
            l_mir::ConstValue::Float { value, ty } => {
                let lt = llvm_ty(types, *ty);
                (float_const(*value, &lt), lt)
            }
        },

        Rvalue::BinaryUnchecked { op, lhs, rhs, ty } => {
            // `unchecked { a + b }`：显式告诉 LLVM 溢出是 UB。
            // 有符号用 `nsw`，无符号用 `nuw`；只允许 +/-/*（lower 已收窄）。
            let lhs_ty = operand_ty(ctx, lhs);
            let (l, _) = emit_operand(ctx, lhs);
            let (r, _) = emit_operand(ctx, rhs);
            let t = ctx.tmp();
            let it = llvm_ty(types, *ty);
            let signed = ctx.types.signedness(lhs_ty).unwrap_or(false);
            let instr = match op {
                BinOp::Add => "add",
                BinOp::Sub => "sub",
                BinOp::Mul => "mul",
                _ => unreachable!("BinaryUnchecked 只用于 +/-/*"),
            };
            let flag = if signed { "nsw" } else { "nuw" };
            ctx.out
                .push_str(&format!("  {t} = {instr} {flag} {it} {l}, {r}\n"));
            (t, it)
        }
        Rvalue::Binary { op, lhs, rhs, ty } => {
            // 符号性看**操作数**的类型，不是结果类型：
            // `a < b` 的结果是 bool，从它查符号性会永远得到"无符号"
            let lhs_ty = operand_ty(ctx, lhs);
            // 浮点走 fadd/fsub/fmul/fdiv/frem 与 fcmp（整数路径完全不动）
            if ctx.types.is_float(lhs_ty) {
                let (l, lt) = emit_operand(ctx, lhs);
                let (r, _) = emit_operand(ctx, rhs);
                let t = ctx.tmp();
                let cmp = matches!(
                    op,
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
                );
                if cmp {
                    // 有序比较：Ne 用 `une`（NaN 时也算不等），其余用 o*
                    let pred = match op {
                        BinOp::Eq => "oeq",
                        BinOp::Ne => "une",
                        BinOp::Lt => "olt",
                        BinOp::Le => "ole",
                        BinOp::Gt => "ogt",
                        _ => "oge",
                    };
                    ctx.out
                        .push_str(&format!("  {t} = fcmp {pred} {lt} {l}, {r}\n"));
                    let z = ctx.tmp();
                    ctx.out.push_str(&format!("  {z} = zext i1 {t} to i8\n"));
                    return (z, "i8".to_string());
                }
                let instr = match op {
                    BinOp::Add => "fadd",
                    BinOp::Sub => "fsub",
                    BinOp::Mul => "fmul",
                    BinOp::Div => "fdiv",
                    BinOp::Rem => "frem",
                    // 位运算/移位在类型检查阶段就被拒了（要求整数），到不了这里
                    _ => panic!("浮点数不支持位运算/移位（checker 应该已经拦下）"),
                };
                let it = llvm_ty(types, *ty);
                ctx.out
                    .push_str(&format!("  {t} = {instr} {it} {l}, {r}\n"));
                return (t, it);
            }
            let (l, lt) = emit_operand(ctx, lhs);
            let (r, _) = emit_operand(ctx, rhs);
            let t = ctx.tmp();
            let it = llvm_ty(types, *ty);
            let signed = ctx.types.signedness(lhs_ty).unwrap_or(false);

            let instr = match op {
                BinOp::Add => "add",
                BinOp::Sub => "sub",
                BinOp::Mul => "mul",
                BinOp::Div => {
                    if signed {
                        "sdiv"
                    } else {
                        "udiv"
                    }
                }
                BinOp::Rem => {
                    if signed {
                        "srem"
                    } else {
                        "urem"
                    }
                }
                BinOp::BitAnd => "and",
                BinOp::BitOr => "or",
                BinOp::BitXor => "xor",
                BinOp::Shl => "shl",
                BinOp::Shr => {
                    if signed {
                        "ashr"
                    } else {
                        "lshr"
                    }
                }
                BinOp::CheckedAdd | BinOp::WrappingAdd => "add",
                BinOp::CheckedSub | BinOp::WrappingSub => "sub",
                BinOp::CheckedMul | BinOp::WrappingMul => "mul",
                BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => "",
            };

            if instr.is_empty() {
                let pred = match (op, signed) {
                    (BinOp::Eq, _) => "eq",
                    (BinOp::Ne, _) => "ne",
                    (BinOp::Lt, true) => "slt",
                    (BinOp::Lt, false) => "ult",
                    (BinOp::Le, true) => "sle",
                    (BinOp::Le, false) => "ule",
                    (BinOp::Gt, true) => "sgt",
                    (BinOp::Gt, false) => "ugt",
                    (BinOp::Ge, true) => "sge",
                    _ => "uge",
                };
                ctx.out
                    .push_str(&format!("  {t} = icmp {pred} {lt} {l}, {r}\n"));
                // `icmp` 产出 i1；L 的 `bool` 是 1 字节，所以显式扩宽
                let z = ctx.tmp();
                ctx.out.push_str(&format!("  {z} = zext i1 {t} to i8\n"));
                return (z, "i8".to_string());
            }

            ctx.out
                .push_str(&format!("  {t} = {instr} {it} {l}, {r}\n"));
            (t, it)
        }

        Rvalue::Unary { op, operand, ty } => {
            let op_ty = operand_ty(ctx, operand);
            let (v, vt) = emit_operand(ctx, operand);
            let t = ctx.tmp();
            let it = llvm_ty(types, *ty);
            match op {
                // 浮点取负必须用 `fneg`：`sub double 0, x` 是**非法 IR**
                // （"integer/byte constant must have integer/byte type"），
                // 而且 `0 - x` 对 `-0.0`/NaN 的语义也不对（P0-13）。
                UnOp::Neg => {
                    if types.is_float(op_ty) {
                        ctx.out.push_str(&format!("  {t} = fneg {it} {v}\n"));
                    } else {
                        ctx.out.push_str(&format!("  {t} = sub {it} 0, {v}\n"));
                    }
                }
                // `!` 只用于 bool（i8 的 0/1），所以异或 1 就够；
                // 用 -1 会得到 0xFF，让后续 `switch 1` 判成"假"
                UnOp::Not => {
                    let is_bool = matches!(types.data(*ty), TyData::Bool);
                    let mask = if is_bool { "1" } else { "-1" };
                    ctx.out.push_str(&format!("  {t} = xor {vt} {v}, {mask}\n"));
                }
            }
            (t, it)
        }

        Rvalue::Cast { operand, ty, from } => {
            let (v, _) = emit_operand(ctx, operand);
            let t = ctx.tmp();
            let to_ty = *ty;

            // 指针与整数之间不能 trunc/zext——必须用 ptrtoint / inttoptr
            let from_is_ptr = matches!(types.data(*from), TyData::Ptr { .. } | TyData::Ref { .. });
            let to_is_ptr = matches!(types.data(to_ty), TyData::Ptr { .. } | TyData::Ref { .. });
            let fl = llvm_ty(types, *from);
            let tl = llvm_ty(types, to_ty);
            if from_is_ptr && to_is_ptr {
                // 第 202 轮：LLVM 类型相同（如 `&[T;N] as &[T]` 经 `SliceFromArray` 后外层 Cast 的
                // `&[T] → &[T]`，或细指针同宽）直接透传；对 `{ ptr, i64 }` 结构体发 `bitcast` 是非法 IR。
                if fl == tl {
                    return (v, tl);
                }
                ctx.out
                    .push_str(&format!("  {t} = bitcast {fl} {v} to {tl}\n"));
                return (t, tl);
            }
            if from_is_ptr {
                ctx.out
                    .push_str(&format!("  {t} = ptrtoint {fl} {v} to {tl}\n"));
                return (t, tl);
            }
            if to_is_ptr {
                ctx.out
                    .push_str(&format!("  {t} = inttoptr {fl} {v} to {tl}\n"));
                return (t, tl);
            }

            let from_bits = int_bits(types, *from);
            let to_bits = int_bits(types, to_ty);
            let signed = types.signedness(*from).unwrap_or(false);

            // 浮点转换：int→float 用 sitofp/uitofp；float→int 用 fptosi/fptoui
            // （fptosi 对 NaN/越界是**未定义**——Man 的 `as` 不做检查，文档里写清楚）
            let from_float = types.is_float(*from);
            let to_float = types.is_float(to_ty);
            if from_float && to_float {
                let op = if to_bits < from_bits {
                    "fptrunc"
                } else if to_bits > from_bits {
                    "fpext"
                } else {
                    ""
                };
                if op.is_empty() {
                    ctx.out
                        .push_str(&format!("  {t} = bitcast {fl} {v} to {tl}\n"));
                } else {
                    ctx.out
                        .push_str(&format!("  {t} = {op} {fl} {v} to {tl}\n"));
                }
                return (t, tl);
            }
            if from_float && !to_float {
                // **按目标类型**选 fptosi/fptoui，不是按源类型（P0-19）：
                // 源是浮点时 `signedness(from)` 恒为 None → false → 永远 fptoui，
                // 而 MIR 的区间守卫放行的是**有符号区间**（含负数）→ `(-1.5) as i32`
                // 会生成 `fptoui -1.5` = poison（UB）。
                let to_signed = types.signedness(to_ty).unwrap_or(false);
                let op = if to_signed { "fptosi" } else { "fptoui" };
                ctx.out
                    .push_str(&format!("  {t} = {op} {fl} {v} to {tl}\n"));
                return (t, tl);
            }
            if !from_float && to_float {
                let op = if signed { "sitofp" } else { "uitofp" };
                ctx.out
                    .push_str(&format!("  {t} = {op} {fl} {v} to {tl}\n"));
                return (t, tl);
            }

            if from_bits == to_bits {
                ctx.out.push_str(&format!(
                    "  {t} = bitcast {} {v} to {}\n",
                    llvm_ty(types, *from),
                    llvm_ty(types, to_ty)
                ));
            } else if to_bits < from_bits {
                ctx.out.push_str(&format!(
                    "  {t} = trunc {} {v} to {}\n",
                    llvm_ty(types, *from),
                    llvm_ty(types, to_ty)
                ));
            } else {
                let ext = if signed { "sext" } else { "zext" };
                ctx.out.push_str(&format!(
                    "  {t} = {ext} {} {v} to {}\n",
                    llvm_ty(types, *from),
                    llvm_ty(types, to_ty)
                ));
            }
            (t, llvm_ty(types, to_ty))
        }

        Rvalue::Ref { place, .. } => {
            let addr = ctx.place_addr(place);
            (addr, "ptr".to_string())
        }

        Rvalue::Call { callee, args, ret } => {
            let mut arg_text = Vec::new();
            let ret_ty = *ret;
            let llret = llvm_ty(types, ret_ty);
            // GL-08（2027-01-02）：host std 运行时首切片——`Callee::Lib{lib:"std"}` → libc helper。
            // 读取类返回 `%enum.N`（Option<String>）：helper 直接把 tag + String 三元组写入 out 内存再 load；
            // `fs.write_string` 返回 i1；`time.unix_seconds` 返回 i64；`process.exit` 调 exit(i32) 不再返回。
            if let l_mir::Callee::Lib { lib, name } = callee {
                if lib.as_str() == "std" {
                    match name.as_str() {
                        "str.chars" | "str.char_indices" | "str.bytes" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let helper = match name.as_str() {
                                "str.chars" => "__man_std_str_chars",
                                "str.char_indices" => "__man_std_str_char_indices",
                                _ => "__man_std_str_bytes",
                            };
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call {llret} @{helper}(ptr {sp}, i64 {sl})\n"
                            ));
                            return (t, llret);
                        }
                        "env.var" | "fs.read_to_string" | "fs.read" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let helper = match name.as_str() {
                                "env.var" => "__man_std_env_var",
                                "fs.read_to_string" => "__man_std_fs_read_to_string",
                                _ => "__man_std_fs_read_bytes",
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @{helper}(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.read_result" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_read_result(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.read_to_string_result" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_read_to_string_result(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.read_dir" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_read_dir(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.read_dir_result" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_read_dir_result(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.write_string" | "fs.write" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_fs_write_string(ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            // bool 槽在 Man 里是 i8，但布尔判定/字符串谓词沿用 i1 返回；赋值处
                            // `store i1` 写入 1 字节（与 StrEq/StrPred 同口径）。
                            return (t, "i1".to_string());
                        }
                        "fs.write_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_write_result(ptr {arr}, ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.write_string_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_write_result(ptr {arr}, ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.open" | "fs.create" | "fs.open_mode" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let mode = if name == "fs.open_mode" {
                                // OpenMode 是仅含 tag 的枚举聚合；值操作数即 `%enum.N`。
                                let (mv, mt) = emit_operand(ctx, &args[1]);
                                let tag = ctx.tmp();
                                ctx.out
                                    .push_str(&format!("  {tag} = extractvalue {mt} {mv}, 0\n"));
                                tag
                            } else if name == "fs.create" {
                                "1".to_string()
                            } else {
                                "0".to_string()
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_open(ptr {arr}, ptr {sp}, i64 {sl}, i32 {mode})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.open_result" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let (mv, mt) = emit_operand(ctx, &args[1]);
                            let mode = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {mode} = extractvalue {mt} {mv}, 0\n"));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_open_result(ptr {arr}, ptr {sp}, i64 {sl}, i32 {mode})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.read_some"
                        | "fs.write_some"
                        | "fs.read_some_result"
                        | "fs.write_some_result" => {
                            let (hv, _file_ref) = file_arg_handle(ctx, types, &args[0]);
                            let (sv, _st) = emit_operand(ctx, &args[1]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let helper = match name.as_str() {
                                "fs.read_some" => "__man_std_fs_read_some",
                                "fs.write_some" => "__man_std_fs_write_some",
                                "fs.read_some_result" => "__man_std_fs_read_some_result",
                                _ => "__man_std_fs_write_some_result",
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @{helper}(ptr {arr}, i64 {hv}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.flush_file"
                        | "fs.close_file"
                        | "fs.flush_file_result"
                        | "fs.close_file_result" => {
                            let (hv, file_ref) = file_arg_handle(ctx, types, &args[0]);
                            let helper = if name.starts_with("fs.flush_file") {
                                "__man_std_fs_flush_file"
                            } else {
                                "__man_std_fs_close_file"
                            };
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = call i1 @{helper}(i64 {hv})\n"));
                            if name.starts_with("fs.close_file") {
                                if let Some(p) = file_ref {
                                    ctx.out.push_str(&format!("  store i64 0, ptr {p}\n"));
                                }
                            }
                            if name.ends_with("_result") {
                                return emit_std_unit_result_value(ctx, types, ret_ty, &t);
                            }
                            return (t, "i1".to_string());
                        }
                        "fs.file_size" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_file_size(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.file_size_result" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_file_size_result(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.metadata" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_metadata(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.metadata_result" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_metadata_result(ptr {arr}, ptr {sp}, i64 {sl})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.is_dir" | "fs.is_file" | "fs.is_symlink" => {
                            let (sv, _st) = emit_operand(ctx, &args[0]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let helper = if name == "fs.is_dir" {
                                "__man_std_fs_is_dir"
                            } else if name == "fs.is_file" {
                                "__man_std_fs_is_file"
                            } else {
                                "__man_std_fs_is_symlink"
                            };
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @{helper}(ptr {sp}, i64 {sl})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "time.unix_seconds" => {
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call {llret} @__man_std_time_unix_seconds()\n"
                            ));
                            return (t, llret);
                        }
                        "process.exit" => {
                            let (v, _vt) = emit_operand(ctx, &args[0]);
                            let c = ctx.tmp();
                            ctx.out.push_str(&format!("  {c} = trunc i64 {v} to i32\n"));
                            ctx.out.push_str(&format!("  call void @exit(i32 {c})\n"));
                            return (String::new(), "void".to_string());
                        }
                        "fs.remove" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_fs_remove(ptr {p1}, i64 {l1})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "fs.remove_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_remove_result(ptr {arr}, ptr {p1}, i64 {l1})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.rename" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_fs_rename(ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "fs.rename_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_rename_result(ptr {arr}, ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.copy" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_fs_copy(ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "fs.copy_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_copy_result(ptr {arr}, ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "env.set_var" | "env.set_var_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_env_set_var(ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            if name.ends_with("_result") {
                                return emit_std_unit_result_value(ctx, types, ret_ty, &t);
                            }
                            return (t, "i1".to_string());
                        }
                        "io.print" | "io.eprint" | "io.print_result" | "io.eprint_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let which = if name.starts_with("io.print") {
                                "1"
                            } else {
                                "2"
                            };
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_io_write(ptr {p1}, i64 {l1}, i32 {which})\n"
                            ));
                            if name.ends_with("_result") {
                                return emit_std_unit_result_value(ctx, types, ret_ty, &t);
                            }
                            return (t, "i1".to_string());
                        }
                        "fs.append_string" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_fs_append_string(ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "fs.append_string_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let (s2, _t2) = emit_operand(ctx, &args[1]);
                            let p2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p2} = extractvalue {{ i8*, i64 }} {s2}, 0\n"
                            ));
                            let l2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l2} = extractvalue {{ i8*, i64 }} {s2}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_append_string_result(ptr {arr}, ptr {p1}, i64 {l1}, ptr {p2}, i64 {l2})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.exists" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_fs_exists(ptr {p1}, i64 {l1})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "env.remove_var" | "env.remove_var_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_env_remove_var(ptr {p1}, i64 {l1})\n"
                            ));
                            if name.ends_with("_result") {
                                return emit_std_unit_result_value(ctx, types, ret_ty, &t);
                            }
                            return (t, "i1".to_string());
                        }
                        "time.sleep_ms" => {
                            let (v, _vt) = emit_operand(ctx, &args[0]);
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_time_sleep_ms(i64 {v})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "fs.create_dir" | "fs.remove_dir" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let helper = if name == "fs.create_dir" {
                                "__man_std_fs_create_dir"
                            } else {
                                "__man_std_fs_remove_dir"
                            };
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @{helper}(ptr {p1}, i64 {l1})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "fs.create_dir_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_create_dir_result(ptr {arr}, ptr {p1}, i64 {l1})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "fs.remove_dir_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_fs_remove_dir_result(ptr {arr}, ptr {p1}, i64 {l1})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "env.set_current_dir" | "env.set_current_dir_result" => {
                            let (s1, _t1) = emit_operand(ctx, &args[0]);
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p1} = extractvalue {{ i8*, i64 }} {s1}, 0\n"
                            ));
                            let l1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {l1} = extractvalue {{ i8*, i64 }} {s1}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_env_set_current_dir(ptr {p1}, i64 {l1})\n"
                            ));
                            if name.ends_with("_result") {
                                return emit_std_unit_result_value(ctx, types, ret_ty, &t);
                            }
                            return (t, "i1".to_string());
                        }
                        "env.current_dir" | "env.current_dir_result" => {
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            let helper = if name == "env.current_dir" {
                                "__man_std_env_current_dir"
                            } else {
                                "__man_std_env_current_dir_result"
                            };
                            ctx.out
                                .push_str(&format!("  call void @{helper}(ptr {arr})\n"));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "time.unix_millis" => {
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call {llret} @__man_std_time_unix_millis()\n"
                            ));
                            return (t, llret);
                        }
                        "ffi.errno" => {
                            let t64 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t64} = call i64 @__man_std_io_last_error()\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = trunc i64 {t64} to i32\n"));
                            return (t, "i32".to_string());
                        }
                        "ffi.set_errno" => {
                            let (cv, _ct) = emit_operand(ctx, &args[0]);
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_ffi_set_errno(i32 {cv})\n"
                            ));
                            return ("0".to_string(), "void".to_string());
                        }
                        "ffi.abi_check" => {
                            let (vv, _vt) = emit_operand(ctx, &args[0]);
                            let (sv, _st) = emit_operand(ctx, &args[1]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_ffi_abi_check(ptr {arr}, i32 {vv}, i32 {sv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "ffi.cstr_len" => {
                            let (pv, _pt) = emit_operand(ctx, &args[0]);
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_std_ffi_cstr_len(ptr {pv})\n"
                            ));
                            return (t, "i64".to_string());
                        }
                        "ffi.cstr_to_string" => {
                            let (pv, _pt) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_ffi_cstr_to_string(ptr {arr}, ptr {pv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "event.loop_new" => {
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_event_loop_new(ptr {arr})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "event.loop_post" => {
                            let (hv, _ht) = emit_operand(ctx, &args[0]);
                            let (vv, _vt) = emit_operand(ctx, &args[1]);
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_event_loop_post(i64 {hv}, i64 {vv})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "event.loop_poll" | "event.loop_try_poll" => {
                            let (hv, _ht) = emit_operand(ctx, &args[0]);
                            let helper = if name == "event.loop_poll" {
                                "__man_std_event_loop_poll"
                            } else {
                                "__man_std_event_loop_try_poll"
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out
                                .push_str(&format!("  call void @{helper}(ptr {arr}, i64 {hv})\n"));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "event.loop_close" | "event.loop_free" => {
                            let (hv, _ht) = emit_operand(ctx, &args[0]);
                            let helper = if name == "event.loop_close" {
                                "__man_std_event_loop_close"
                            } else {
                                "__man_std_event_loop_free"
                            };
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = call i1 @{helper}(i64 {hv})\n"));
                            return (t, "i1".to_string());
                        }
                        "sync.condvar_new" => {
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_condvar_new(ptr {arr})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "sync.condvar_wait" => {
                            let (cv, _ct) = emit_operand(ctx, &args[0]);
                            let (mv, _mt) = emit_operand(ctx, &args[1]);
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_condvar_wait(i64 {cv}, i64 {mv})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "sync.condvar_signal" | "sync.condvar_broadcast" | "sync.condvar_free" => {
                            let (cv, _ct) = emit_operand(ctx, &args[0]);
                            let helper = match name.as_str() {
                                "sync.condvar_signal" => "__man_std_condvar_signal",
                                "sync.condvar_broadcast" => "__man_std_condvar_broadcast",
                                _ => "__man_std_condvar_free",
                            };
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = call i1 @{helper}(i64 {cv})\n"));
                            return (t, "i1".to_string());
                        }
                        "sync.mutex_new" => {
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_mutex_new(ptr {arr})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "sync.mutex_lock_guard" => {
                            let (hv, _ht) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_mutex_lock_guard(ptr {arr}, i64 {hv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "sync.mutex_lock" | "sync.mutex_unlock" | "sync.mutex_free" => {
                            let (hv, _ht) = emit_operand(ctx, &args[0]);
                            let helper = match name.as_str() {
                                "sync.mutex_lock" => "__man_std_mutex_lock",
                                "sync.mutex_unlock" => "__man_std_mutex_unlock",
                                _ => "__man_std_mutex_free",
                            };
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = call i1 @{helper}(i64 {hv})\n"));
                            return (t, "i1".to_string());
                        }
                        "thread.tls_alloc" => {
                            let helper = if ctx.tls_dtor_used {
                                "__man_std_tls_alloc2"
                            } else {
                                "__man_std_tls_alloc"
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out
                                .push_str(&format!("  call void @{helper}(ptr {arr})\n"));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "thread.tls_set" => {
                            let helper = if ctx.tls_dtor_used {
                                "__man_std_tls_set2"
                            } else {
                                "__man_std_tls_set"
                            };
                            let (kv, _kt) = emit_operand(ctx, &args[0]);
                            let (vv, _vt) = emit_operand(ctx, &args[1]);
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @{helper}(i64 {kv}, i64 {vv})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "thread.tls_get" => {
                            let helper = if ctx.tls_dtor_used {
                                "__man_std_tls_get2"
                            } else {
                                "__man_std_tls_get"
                            };
                            let (kv, _kt) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out
                                .push_str(&format!("  call void @{helper}(ptr {arr}, i64 {kv})\n"));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "thread.tls_free" => {
                            let helper = if ctx.tls_dtor_used {
                                "__man_std_tls_free2"
                            } else {
                                "__man_std_tls_free"
                            };
                            let (kv, _kt) = emit_operand(ctx, &args[0]);
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = call i1 @{helper}(i64 {kv})\n"));
                            return (t, "i1".to_string());
                        }
                        "thread.tls_alloc_dtor" => {
                            let (fv, _ft) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_tls_alloc_dtor(ptr {arr}, ptr {fv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "thread.spawn_value" => {
                            let (fv, _ft) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_thread_spawn_value(ptr {arr}, ptr {fv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "thread.join_value" => {
                            let (hv, _ht) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_thread_join_value(ptr {arr}, i64 {hv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "thread.detach" => {
                            let (hv, _ht) = emit_operand(ctx, &args[0]);
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_thread_detach(i64 {hv})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "thread.spawn" => {
                            let (fv, _ft) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_thread_spawn(ptr {arr}, ptr {fv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "thread.join" => {
                            let (hv, _ht) = emit_operand(ctx, &args[0]);
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_thread_join(i64 {hv})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "process.args" => {
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call {llret} @__man_std_process_args()\n"
                            ));
                            return (t, llret);
                        }
                        "env.vars" => {
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = call {llret} @__man_std_env_vars()\n"));
                            return (t, llret);
                        }
                        "io.ok_result" => {
                            let (_, rok, _) = result_unit_error_layout(types)
                                .expect("Result<(), std::io::Error> 布局应已登记");
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!("  store i32 {rok}, ptr {arr}\n"));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "io.flush" | "io.flush_result" => {
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = call i1 @__man_std_io_flush()\n"));
                            if name.ends_with("_result") {
                                return emit_std_unit_result_value(ctx, types, ret_ty, &t);
                            }
                            return (t, "i1".to_string());
                        }
                        "io.stdout" | "io.stderr" | "io.stdin" => {
                            let helper = if name == "io.stdout" {
                                "__man_std_io_stdout"
                            } else if name == "io.stderr" {
                                "__man_std_io_stderr"
                            } else {
                                "__man_std_io_stdin"
                            };
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!("  {t} = call i64 @{helper}()\n"));
                            return (t, "i64".to_string());
                        }
                        "io.write_all" | "io.write_all_result" => {
                            let (hv, _file_ref) = file_arg_handle(ctx, types, &args[0]);
                            let (sv, _st) = emit_operand(ctx, &args[1]);
                            let sp = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sp} = extractvalue {{ i8*, i64 }} {sv}, 0\n"
                            ));
                            let sl = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {sl} = extractvalue {{ i8*, i64 }} {sv}, 1\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_io_write_all(i64 {hv}, ptr {sp}, i64 {sl})\n"
                            ));
                            if name.ends_with("_result") {
                                return emit_std_unit_result_value(ctx, types, ret_ty, &t);
                            }
                            return (t, "i1".to_string());
                        }
                        "io.last_error" => {
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i64 @__man_std_io_last_error()\n"
                            ));
                            return (t, "i64".to_string());
                        }
                        "io.error_from_last" => {
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            let ec = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {ec} = call i64 @__man_std_io_last_error()\n"
                            ));
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_io_error_build(ptr {arr}, i64 {ec})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "io.read_line" => {
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_io_read_line(ptr {arr})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "io.error_message" => {
                            let (cv, _ct) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_io_error_message(ptr {arr}, i64 {cv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "io.error_from_code" => {
                            let (cv, ct) = emit_operand(ctx, &args[0]);
                            let c32 = if ct == "i64" {
                                let t = ctx.tmp();
                                ctx.out
                                    .push_str(&format!("  {t} = trunc i64 {cv} to i32\n"));
                                t
                            } else {
                                cv
                            };
                            let tag = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {tag} = call i32 @__man_std_io_error_kind(i32 {c32})\n"
                            ));
                            let kind_ty = match types.data(ret_ty) {
                                TyData::Struct(id) => types
                                    .struct_def(*id)
                                    .and_then(|def| def.fields.first())
                                    .map(|f| f.ty)
                                    .expect("std::io::Error 应有 kind 字段"),
                                _ => unreachable!("std::io::Error 应为结构体"),
                            };
                            let kind_ll = llvm_ty(types, kind_ty);
                            let k0 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {k0} = insertvalue {kind_ll} undef, i32 {tag}, 0\n"
                            ));
                            let e0 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {e0} = insertvalue {llret} undef, {kind_ll} {k0}, 0\n"
                            ));
                            let e1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {e1} = insertvalue {llret} {e0}, i32 {c32}, 1\n"
                            ));
                            return (e1, llret);
                        }
                        "alloc.layout_new" => {
                            let (sv, st) = emit_operand(ctx, &args[0]);
                            let (av, at) = emit_operand(ctx, &args[1]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            let off0 = types.field_offset(ret_ty, 0).unwrap_or(0);
                            let off1 = types.field_offset(ret_ty, 1).unwrap_or(8);
                            let p0 = ctx.tmp();
                            let p1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {p0} = getelementptr i8, ptr {arr}, i64 {off0}\n  store {st} {sv}, ptr {p0}\n"
                            ));
                            ctx.out.push_str(&format!(
                                "  {p1} = getelementptr i8, ptr {arr}, i64 {off1}\n  store {at} {av}, ptr {p1}\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "alloc.layout_try_new" => {
                            let (sz, szty) = emit_operand(ctx, &args[0]);
                            let (al, alty) = emit_operand(ctx, &args[1]);
                            let n64 = if szty == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {sz} to i64\n"));
                                z
                            } else {
                                sz.to_string()
                            };
                            let a64 = if alty == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {al} to i64\n"));
                                z
                            } else {
                                al.to_string()
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_alloc_layout_try(ptr {arr}, i64 {n64}, i64 {a64})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "alloc.try_alloc"
                        | "alloc.try_alloc_zeroed"
                        | "alloc.alloc"
                        | "alloc.alloc_zeroed" => {
                            let (sz, szty) = emit_operand(ctx, &args[0]);
                            let n64 = if szty == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {sz} to i64\n"));
                                z
                            } else {
                                sz.to_string()
                            };
                            let helper = match name.as_str() {
                                "alloc.try_alloc" => "__man_std_alloc_try",
                                "alloc.try_alloc_zeroed" => "__man_std_alloc_try_zeroed",
                                "alloc.alloc" => "__man_std_alloc_result",
                                _ => "__man_std_alloc_zeroed_result",
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @{helper}(ptr {arr}, i64 {n64})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "alloc.realloc" => {
                            let (pv, _pt) = emit_operand(ctx, &args[0]);
                            let (ov, ot) = emit_operand(ctx, &args[1]);
                            let old64 = if ot == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {ov} to i64\n"));
                                z
                            } else {
                                ov
                            };
                            let (_av, _at) = emit_operand(ctx, &args[2]);
                            let (nv, nt) = emit_operand(ctx, &args[3]);
                            let new64 = if nt == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {nv} to i64\n"));
                                z
                            } else {
                                nv
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_alloc_realloc_result(ptr {arr}, ptr {pv}, i64 {old64}, i64 {new64})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "alloc.dealloc" => {
                            let (pv, _pt) = emit_operand(ctx, &args[0]);
                            let (_sv, _st) = emit_operand(ctx, &args[1]);
                            let (_av, _at) = emit_operand(ctx, &args[2]);
                            ctx.out.push_str(&format!("  call void @free(ptr {pv})\n"));
                            return ("0".to_string(), "void".to_string());
                        }
                        "alloc.pool_new" => {
                            let (bv, _bt) = emit_operand(ctx, &args[0]);
                            let (lv, lt) = emit_operand(ctx, &args[1]);
                            let l64 = if lt == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {lv} to i64\n"));
                                z
                            } else {
                                lv
                            };
                            let (sv, st) = emit_operand(ctx, &args[2]);
                            let s64 = if st == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {sv} to i64\n"));
                                z
                            } else {
                                sv
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_alloc_pool_new(ptr {arr}, ptr {bv}, i64 {l64}, i64 {s64})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "alloc.pool_alloc" => {
                            let (pv, _pt) = emit_operand(ctx, &args[0]);
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_alloc_pool_alloc(ptr {arr}, ptr {pv})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "alloc.pool_free" => {
                            let (pv, _pt) = emit_operand(ctx, &args[0]);
                            let (qp, _qt) = emit_operand(ctx, &args[1]);
                            let t = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {t} = call i1 @__man_std_alloc_pool_free(ptr {pv}, ptr {qp})\n"
                            ));
                            return (t, "i1".to_string());
                        }
                        "alloc.region_new" => {
                            let (bv, _) = emit_operand(ctx, &args[0]);
                            let (lv, lt) = emit_operand(ctx, &args[1]);
                            let r0 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {r0} = insertvalue {llret} undef, ptr {bv}, 0\n"
                            ));
                            let (lval, lty, zero) = if types.target().pointer_bits == 32 {
                                let v = if lt == "i64" {
                                    let t = ctx.tmp();
                                    ctx.out
                                        .push_str(&format!("  {t} = trunc i64 {lv} to i32\n"));
                                    t
                                } else {
                                    lv
                                };
                                (v, "i32", "i32 0")
                            } else {
                                let v = if lt == "i32" {
                                    let z = ctx.tmp();
                                    ctx.out.push_str(&format!("  {z} = zext i32 {lv} to i64\n"));
                                    z
                                } else {
                                    lv
                                };
                                (v, "i64", "i64 0")
                            };
                            let r1 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {r1} = insertvalue {llret} {r0}, {lty} {lval}, 1\n"
                            ));
                            let r2 = ctx.tmp();
                            ctx.out.push_str(&format!(
                                "  {r2} = insertvalue {llret} {r1}, {zero}, 2\n"
                            ));
                            return (r2, llret);
                        }
                        "alloc.region_alloc" => {
                            let (rv, _) = emit_operand(ctx, &args[0]);
                            let (sv, st) = emit_operand(ctx, &args[1]);
                            let sz = if st == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {sv} to i64\n"));
                                z
                            } else {
                                sv
                            };
                            let (av, at) = emit_operand(ctx, &args[2]);
                            let al = if at == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {av} to i64\n"));
                                z
                            } else {
                                av
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_alloc_region_alloc(ptr {arr}, ptr {rv}, i64 {sz}, i64 {al})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "alloc.region_try_alloc" => {
                            let (rv, _) = emit_operand(ctx, &args[0]);
                            let (sv, st) = emit_operand(ctx, &args[1]);
                            let sz = if st == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {sv} to i64\n"));
                                z
                            } else {
                                sv
                            };
                            let (av, at) = emit_operand(ctx, &args[2]);
                            let al = if at == "i32" {
                                let z = ctx.tmp();
                                ctx.out.push_str(&format!("  {z} = zext i32 {av} to i64\n"));
                                z
                            } else {
                                av
                            };
                            let arr = ctx.entry_alloca(
                                format!("alloca {llret}, align 8"),
                                types.layout_of(ret_ty).size,
                            );
                            ctx.out.push_str(&format!(
                                "  call void @__man_std_alloc_region_try_alloc(ptr {arr}, ptr {rv}, i64 {sz}, i64 {al})\n"
                            ));
                            let t = ctx.tmp();
                            ctx.out
                                .push_str(&format!("  {t} = load {llret}, ptr {arr}\n"));
                            return (t, llret);
                        }
                        "alloc.region_reset" => {
                            let (rv, _) = emit_operand(ctx, &args[0]);
                            let pcur = ctx.tmp();
                            if types.target().pointer_bits == 32 {
                                ctx.out.push_str(&format!(
                                    "  {pcur} = getelementptr i8, ptr {rv}, i64 8\n"
                                ));
                                ctx.out
                                    .push_str(&format!("  store i32 0, ptr {pcur}, align 4\n"));
                            } else {
                                ctx.out.push_str(&format!(
                                    "  {pcur} = getelementptr i8, ptr {rv}, i64 16\n"
                                ));
                                ctx.out
                                    .push_str(&format!("  store i64 0, ptr {pcur}, align 8\n"));
                            }
                            return ("0".to_string(), "void".to_string());
                        }
                        _ => {}
                    }
                }
            }
            // L9a：间接调用必须先求 callee 指针，再发参数
            if let l_mir::Callee::Indirect { ptr } = callee {
                let (pv, _) = emit_operand(ctx, ptr);
                for a in args {
                    let (v, t) = emit_operand(ctx, a);
                    arg_text.push(format!("{t} {v}"));
                }
                // opaque pointer 的间接调用语法：`call i64 %fp(i64 %x)`
                // （`call i64 (ptr %fp)(...)` 会被 llvm-as 判 "argument name invalid in function type"）
                if returns_void(types, ret_ty) {
                    ctx.out
                        .push_str(&format!("  call void {pv}({})\n", arg_text.join(", ")));
                    return (String::new(), "void".to_string());
                }
                let t = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {t} = call {llret} {pv}({})\n",
                    arg_text.join(", ")
                ));
                return (t, llret);
            }
            // D67：trait object 方法调用——先取 vtable 槽位，再间接调用（args[0] = data）
            if let l_mir::Callee::Dyn { vtable, slot } = callee {
                let (vt, _) = emit_operand(ctx, vtable);
                let off = (*slot as u64) * 8;
                let slotp = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {slotp} = getelementptr i8, ptr {vt}, i64 {off}\n"
                ));
                let fp = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {fp} = load ptr, ptr {slotp}, align 8\n"));
                for a in args {
                    let (v, t) = emit_operand(ctx, a);
                    arg_text.push(format!("{t} {v}"));
                }
                if returns_void(types, ret_ty) {
                    ctx.out
                        .push_str(&format!("  call void {fp}({})\n", arg_text.join(", ")));
                    return (String::new(), "void".to_string());
                }
                let t = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {t} = call {llret} {fp}({})\n",
                    arg_text.join(", ")
                ));
                return (t, llret);
            }
            // D67 S3：捕获闭包直接调用——直接调用 code 指针（args[0] 是 env 指针）
            if let l_mir::Callee::Closure { code } = callee {
                let (cv, _) = emit_operand(ctx, code);
                for a in args {
                    let (v, t) = emit_operand(ctx, a);
                    arg_text.push(format!("{t} {v}"));
                }
                if returns_void(types, ret_ty) {
                    ctx.out
                        .push_str(&format!("  call void {cv}({})\n", arg_text.join(", ")));
                    return (String::new(), "void".to_string());
                }
                let t = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {t} = call {llret} {cv}({})\n",
                    arg_text.join(", ")
                ));
                return (t, llret);
            }
            let name = match callee {
                l_mir::Callee::Fn(id) => ctx
                    .fn_names
                    .get(id.0 as usize)
                    .cloned()
                    .unwrap_or_else(|| format!("l.fn{}", id.0)),
                l_mir::Callee::Lib { lib, name } => format!("{lib}.{name}"),
                l_mir::Callee::Indirect { .. } => unreachable!("上面已处理"),
                l_mir::Callee::Dyn { .. } => unreachable!("上面已处理"),
                l_mir::Callee::Closure { .. } => unreachable!("上面已处理"),
            };
            for a in args {
                let (v, t) = emit_operand(ctx, a);
                arg_text.push(format!("{t} {v}"));
            }
            if returns_void(types, ret_ty) {
                ctx.out
                    .push_str(&format!("  call void @{name}({})\n", arg_text.join(", ")));
                (String::new(), "void".to_string())
            } else {
                let t = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {t} = call {llret} @{name}({})\n",
                    arg_text.join(", ")
                ));
                (t, llret)
            }
        }

        // 值位置的 asm：操作数/输出照样要发。
        // 曾经这里只发了一条 `call void asm "...", ""()`——模板里的 `$0` 悬空，
        // 到 llvm-as 才报 "invalid operand in inline asm"。
        Rvalue::Asm {
            template,
            args,
            outputs,
            options,
        } => {
            emit_stmt(
                ctx,
                &Statement::Asm {
                    template: template.clone(),
                    args: args.clone(),
                    outputs: outputs.clone(),
                    options: options.clone(),
                },
            );
            ("0".to_string(), "i32".to_string())
        }

        Rvalue::Aggregate { ty, fields } => {
            let agg_ty = *ty;
            // GAP-07 新一批 R16：**胖指针聚合（切片/&[T]/&str/Str/UserSlice）按 LLVM 类型 `{ i8*, i64 }` 分配 16B 槽**。
            // 32 位上布局是 8B（ptr4+usize4）而 LLVM 类型 12B：旧代码 alloca layout 8B、len 写 i32@4，随后
            // 赋值/操作数按 `{ i8*, i64 }` load（12B）→ 越界读 alloca → LLVM -O1+ 判 UB（R15 P-72）。
            // 这里按 LLVM 字段偏移写 ptr@0、i64 len@8（32 位 usize 先 zext），64 位输出与旧逻辑等价。
            let fat_ptr_agg = matches!(
                types.data(agg_ty),
                TyData::Slice(_) | TyData::Str | TyData::UserSlice(_)
            ) || matches!(
                types.data(agg_ty),
                TyData::Ref { inner, .. }
                    if matches!(types.data(*inner), TyData::Slice(_) | TyData::Str)
            );
            if fat_ptr_agg && fields.len() == 2 {
                let slot = ctx.entry_alloca("alloca { i8*, i64 }, align 8".to_string(), 16);
                let (pv, _) = emit_operand(ctx, &fields[0]);
                let paddr = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {paddr} = getelementptr i8, ptr {slot}, i64 0\n"
                ));
                ctx.out
                    .push_str(&format!("  store ptr {pv}, ptr {paddr}, align 8\n"));
                let (lv, lt) = emit_operand(ctx, &fields[1]);
                let l64 = if lt == "i32" {
                    let z = ctx.tmp();
                    ctx.out.push_str(&format!("  {z} = zext i32 {lv} to i64\n"));
                    z
                } else {
                    lv
                };
                let laddr = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {laddr} = getelementptr i8, ptr {slot}, i64 8\n"
                ));
                ctx.out
                    .push_str(&format!("  store i64 {l64}, ptr {laddr}, align 8\n"));
                return (slot, "ptr".to_string());
            }
            let extent = types.layout_of(agg_ty);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            // 枚举的约定（与 lower 一致）：**field 0 = tag**，其后是 payload 字段。
            // tag 的变体号直接从 field 0 的整型常量取——聚合本身不带变体号。
            let enum_variant = match types.data(agg_ty) {
                TyData::Enum(_) => match fields.first() {
                    Some(Operand::Constant(l_mir::ConstValue::Int { value, .. })) => {
                        Some(*value as usize)
                    }
                    _ => None,
                },
                _ => None,
            };
            for (i, field) in fields.iter().enumerate() {
                let (v, ft) = emit_operand(ctx, field);
                let off = match enum_variant {
                    // field 0 是 tag：布局规定在偏移 0（`EnumTag` 也从 0 读）
                    Some(_) if i == 0 => 0,
                    // 其余是 payload 字段：偏移问布局层，不能都用 payload_offset
                    Some(variant) => types
                        .enum_payload_field_offset(agg_ty, variant, i - 1)
                        .unwrap_or(0),
                    None => match types.struct_physical_members(agg_ty) {
                        Some(members) => members.get(i).map(|(_, off)| *off).unwrap_or(0),
                        None => types.field_offset(agg_ty, i).unwrap_or(0),
                    },
                };
                let addr = ctx.tmp();
                ctx.out.push_str(&format!(
                    "  {addr} = getelementptr i8, ptr {slot}, i64 {off}\n"
                ));
                // packed 结构体的字段没有对齐保证 → store 必须用 align 1
                let packed_agg = match types.data(agg_ty) {
                    TyData::Struct(id) => types.struct_def(*id).map(|d| d.packed).unwrap_or(false),
                    _ => false,
                };
                let fa = if packed_agg {
                    1
                } else {
                    types.layout_of(operand_ty(ctx, field)).align.max(1)
                };
                ctx.out
                    .push_str(&format!("  store {ft} {v}, ptr {addr}, align {fa}\n"));
            }
            // 返回地址：整个聚合靠 memcpy 落位
            (slot, "ptr".to_string())
        }

        Rvalue::OnceGet { once, ty } => {
            // GL-04c M1（B14-R33）：`once_get(&once) -> Option<T>`——state acquire load；Done → Some(payload)（标量 atomic load / 聚合 fence+load）；否则 None。
            // 结果 Option<T> 是聚合：按 Aggregate 约定在 entry 开槽，分支里写 tag/payload，返回 (slot, "ptr")；赋值处按聚合整体搬运。
            let opt = *ty;
            let extent = types.layout_of(opt);
            let slot = ctx.entry_alloca(
                format!(
                    "alloca i8, i64 {}, align {}",
                    extent.size.max(1),
                    extent.align.max(1)
                ),
                extent.size,
            );
            let some_idx = types.variant_index(opt, "Some").unwrap_or(0);
            let none_idx = types.variant_index(opt, "None").unwrap_or(1);
            let inner = match types.data(opt) {
                TyData::Enum(id) => types
                    .enum_def(*id)
                    .and_then(|d| d.variants.get(some_idx))
                    .and_then(|v| v.fields.first().copied()),
                _ => None,
            };
            let Some(inner) = inner else {
                return (slot, "ptr".to_string());
            };
            let payload_off = types
                .enum_payload_field_offset(opt, some_idx, 0)
                .unwrap_or(8);
            let lt = llvm_ty(types, inner);
            let align = types.layout_of(inner).align.max(1);
            let scalar = matches!(
                types.data(inner),
                TyData::Int { .. } | TyData::Bool | TyData::Char
            );
            let (p, _) = emit_operand(ctx, once);
            let st = ctx.tmp();
            let done = ctx.tmp();
            let some = ctx.tmp();
            let sn = some.trim_start_matches('%').to_string();
            let none = ctx.tmp();
            let nn = none.trim_start_matches('%').to_string();
            let dn = ctx.tmp();
            let dnn = dn.trim_start_matches('%').to_string();
            let pp = ctx.tmp();
            let lv = ctx.tmp();
            let pa = ctx.tmp();
            let ta = ctx.tmp();
            let tb = ctx.tmp();
            let payload_block = if scalar {
                format!(
                    "  {pp} = getelementptr i8, ptr {p}, i64 8\n  {lv} = load atomic {lt}, ptr {pp} acquire, align {align}\n"
                )
            } else {
                format!(
                    "  {pp} = getelementptr i8, ptr {p}, i64 8\n  fence acquire\n  {lv} = load {lt}, ptr {pp}, align {align}\n"
                )
            };
            ctx.out.push_str(&format!(
                "  {st} = load atomic i32, ptr {p} acquire, align 4\n  {done} = icmp eq i32 {st}, 2\n  br i1 {done}, label %{sn}, label %{nn}\n{sn}:\n{payload_block}  {pa} = getelementptr i8, ptr {slot}, i64 {payload_off}\n  store {lt} {lv}, ptr {pa}, align {align}\n  {ta} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {some_idx}, ptr {ta}, align 4\n  br label %{dnn}\n{nn}:\n  {tb} = getelementptr i8, ptr {slot}, i64 0\n  store i32 {none_idx}, ptr {tb}, align 4\n  br label %{dnn}\n{dnn}:\n"
            ));
            (slot, "ptr".to_string())
        }

        // 2027-01-01 GL-11a：枚举 `==`/`!=`——helper 返回 i1；bool 结果在 Man 里是 i8（zext）。
        Rvalue::EnumEq { a, b, enum_ty, .. } => {
            let (av, _) = emit_operand(ctx, a);
            let (bv, _) = emit_operand(ctx, b);
            let lt = llvm_ty(types, *enum_ty);
            let t = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {t} = call i1 @__man_enum_eq_{}({lt} {av}, {lt} {bv})\n",
                enum_ty.0
            ));
            let z = ctx.tmp();
            ctx.out.push_str(&format!("  {z} = zext i1 {t} to i8\n"));
            (z, "i8".to_string())
        }

        Rvalue::EnumTag { place, .. } => {
            let base = ctx.place_addr(place);
            let t = ctx.tmp();
            // tag 固定在偏移 0，宽度 i32（与 define_enum 的布局一致）
            ctx.out
                .push_str(&format!("  {t} = load i32, ptr {base}, align 4\n"));
            (t, "i32".to_string())
        }

        Rvalue::EnumPayload {
            place, ty, offset, ..
        } => {
            let base = ctx.place_addr(place);
            let field_ty = *ty;
            let addr = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {addr} = getelementptr i8, ptr {base}, i64 {offset}\n"
            ));
            let t = ctx.tmp();
            let llty = llvm_ty(types, field_ty);
            ctx.out
                .push_str(&format!("  {t} = load {llty}, ptr {addr}\n"));
            (t, llty)
        }
        // 2027-01-03 GL-11c R12：取 payload 字段共享引用（引用 scrutinee 的 owned 载荷绑定）——
        // 只算字段地址，不 load 载荷；`ret` 是 `&T`（LLVM ptr）。
        Rvalue::EnumPayloadRef {
            place, offset, ret, ..
        } => {
            let base = ctx.place_addr(place);
            let addr = ctx.tmp();
            ctx.out.push_str(&format!(
                "  {addr} = getelementptr i8, ptr {base}, i64 {offset}\n"
            ));
            (addr, llvm_ty(types, *ret))
        }
    }
}

/// 操作数的 `TyId`（用于查符号性等属性）。
fn operand_ty(ctx: &FnCtx, op: &Operand) -> TyId {
    match op {
        Operand::Copy(p) | Operand::Move(p) => ctx.place_ty(p),
        Operand::Constant(l_mir::ConstValue::Int { ty, .. }) => *ty,
        Operand::Constant(l_mir::ConstValue::Float { ty, .. }) => *ty,
        Operand::Constant(l_mir::ConstValue::Bool(_)) => {
            find_ty(ctx.types, |d| matches!(d, TyData::Bool))
        }
        Operand::Constant(l_mir::ConstValue::Char(_)) => {
            find_ty(ctx.types, |d| matches!(d, TyData::Char))
        }
        Operand::Constant(l_mir::ConstValue::Unit) => {
            find_ty(ctx.types, |d| matches!(d, TyData::Unit))
        }
        // D67：vtable 地址常量按指针算（lower 已把 `*mut ()` 登记进类型表）
        Operand::Constant(l_mir::ConstValue::Vtable { .. }) => {
            find_ty(ctx.types, |d| matches!(d, TyData::Ptr { .. }))
        }
        // D67 S3：闭包 code 指针常量
        Operand::Constant(l_mir::ConstValue::FnPtr(_)) => {
            find_ty(ctx.types, |d| matches!(d, TyData::Ptr { .. }))
        }
        // D67 S3c：`dyn Fn` vtable 地址常量也按指针算
        Operand::Constant(l_mir::ConstValue::FnVtable { .. }) => {
            find_ty(ctx.types, |d| matches!(d, TyData::Ptr { .. }))
        }
    }
}

/// GL-08/GL-11i（2027-01-02）：文件 API 的句柄实参——`&mut File` 时从字段读 i64 handle，
/// 返回 `(handle, 可选 File 引用指针)`（close 成功后用该指针把 handle 置 0）；裸 i64 句柄原样返回。
fn file_arg_handle(
    ctx: &mut FnCtx<'_>,
    types: &TypeTable,
    op: &Operand,
) -> (String, Option<String>) {
    let (v, _) = emit_operand(ctx, op);
    let is_file_ref = match types.data(operand_ty(ctx, op)) {
        TyData::Ref { inner, .. } => is_file_struct(types, *inner),
        _ => false,
    };
    if is_file_ref {
        let h = ctx.tmp();
        ctx.out.push_str(&format!("  {h} = load i64, ptr {v}\n"));
        (h, Some(v))
    } else {
        (v, None)
    }
}

/// L8b-3：`cmpxchg` 需要**成功/失败两个**内存序；失败序不能是 release/acq_rel。
/// checker 已把范围限在 0..=4。
fn atomic_cmpxchg_orders(order: u64) -> &'static str {
    match order {
        0 => "monotonic monotonic",
        1 => "acquire acquire",
        2 => "release monotonic",
        3 => "acq_rel acquire",
        _ => "seq_cst seq_cst",
    }
}

/// L8b-3：内存序常量 → LLVM 指令后缀（checker 已把范围限在 0..=4）。
fn atomic_order(order: u64) -> &'static str {
    const NAMES: [&str; 5] = ["monotonic", "acquire", "release", "acq_rel", "seq_cst"];
    NAMES.get(order as usize).copied().unwrap_or("seq_cst")
}

/// 把 bool 操作数规整到 LLVM `i1`（MIR 栈槽里的 bool 是 i8；`true`/`false` 字面量已是 i1）。
/// 第 163 轮：`format`/`print` 插值 bool 变量曾把 i8 值标成 i1，LLVM 拒绝（编译失败）。
fn bool_to_i1(ctx: &mut FnCtx, v: &str, vt: &str) -> String {
    if vt == "i1" {
        return v.to_string();
    }
    let t = ctx.tmp();
    ctx.out.push_str(&format!("  {t} = icmp ne {vt} {v}, 0\n"));
    t
}

fn emit_operand(ctx: &mut FnCtx, op: &Operand) -> (String, String) {
    match op {
        Operand::Copy(p) | Operand::Move(p) => {
            let ty = ctx.place_ty(p);
            let addr = ctx.place_addr(p);
            let a = ctx.place_align(p);
            let t = ctx.tmp();
            let llty = llvm_ty(ctx.types, ty);
            ctx.out
                .push_str(&format!("  {t} = load {llty}, ptr {addr}, align {a}\n"));
            (t, llty)
        }
        Operand::Constant(c) => match c {
            l_mir::ConstValue::Int { value, ty } => (format!("{value}"), llvm_ty(ctx.types, *ty)),
            l_mir::ConstValue::Float { value, ty } => {
                let lt = llvm_ty(ctx.types, *ty);
                (float_const(*value, &lt), lt)
            }
            l_mir::ConstValue::Bool(b) => (
                if *b { "1".to_string() } else { "0".to_string() },
                "i8".to_string(),
            ),
            l_mir::ConstValue::Char(c) => (format!("{}", *c as u32), "i32".to_string()),
            l_mir::ConstValue::Unit => ("0".to_string(), "i8".to_string()),
            l_mir::ConstValue::Vtable { trait_id, ty } => (
                format!("@l.vtable.{}.{}", trait_id, ty.0),
                "ptr".to_string(),
            ),
            l_mir::ConstValue::FnPtr(id) => (
                format!(
                    "@{}",
                    ctx.fn_names
                        .get(id.0 as usize)
                        .cloned()
                        .unwrap_or_else(|| format!("l.fn{}", id.0))
                ),
                "ptr".to_string(),
            ),
            // D67 S3c：`dyn Fn` vtable 地址
            l_mir::ConstValue::FnVtable { ty } => {
                (format!("@l.vtable.fn.{}", ty.0), "ptr".to_string())
            }
        },
    }
}
fn emit_term(ctx: &mut FnCtx, bi: usize, term: &Terminator, panic_stubs: &[(BlockId, String)]) {
    // ISS-20270101-03：`-g` 下指向纯 panic 块的边改走本块专属冷桩（标签见 emit_fn）。
    let label = |b: BlockId| -> String {
        panic_stubs
            .iter()
            .find(|(t, _)| *t == b)
            .map(|(_, l)| l.clone())
            .unwrap_or_else(|| format!("bb{}", b.0))
    };
    match term {
        Terminator::Goto { target } => {
            // 回边 = 跳到**已经出现过**的块。给「简单循环」挂
            // `llvm.loop.vectorize.width`，让代价模型别把宽度选得比硬件原生更窄。
            //
            // 「简单循环」= 循环体里除了**头部条件**之外不含分支。
            // 依据（docs/l7 §2.13l）：被强制宽度后崩掉的都是分支密集的循环
            // （`nested_if` 1.28→0.39、`branches` 1.05→0.80），那类循环 LLVM 的
            // 代价模型本来是对的；而 `call_heavy`/`matvec` 这种「体里只有算术」的
            // 循环才是宽度被选窄了。用块数判断很脆（改个 `while` 体就多两块），
            // 用「有没有内部分支」判断才稳定。
            let bu = target.0 as usize;
            // `auto`：按 target 原生位宽 / 循环元素宽度算 VF；显式数字优先。
            let width = if ctx.loop_vec_width > 0 {
                ctx.loop_vec_width
            } else if ctx.loop_vec_width_auto {
                auto_vec_width(ctx, ctx.native_vec_bits, bu)
            } else {
                0
            };
            let is_simple_loop = width > 0
                && bu <= bi
                && bi < ctx.f.blocks.len()
                && (bu + 1..=bi)
                    .all(|k| !matches!(ctx.f.blocks[k].terminator, Terminator::SwitchInt { .. }));
            if is_simple_loop {
                let id = ctx.next_meta;
                ctx.next_meta += 2;
                ctx.meta_defs
                    .push(format!("!{id} = distinct !{{!{id}, !{}}}", id + 1));
                ctx.meta_defs.push(format!(
                    "!{} = !{{!\"llvm.loop.vectorize.width\", i32 {}}}",
                    id + 1,
                    width
                ));
                ctx.out.push_str(&format!(
                    "  br label %{}, !llvm.loop !{id}\n",
                    label(*target)
                ));
            } else {
                ctx.out
                    .push_str(&format!("  br label %{}\n", label(*target)));
            }
        }
        Terminator::SwitchInt {
            discriminant,
            targets,
            otherwise,
        } => {
            // `bool` 的二分必须生成 `br i1`，不能生成 `zext + switch i8`。
            //
            // `icmp → zext i1 to i8 → switch i8` 会挡住链路上一串优化：
            // SimplifyCFG 折不掉、循环规范化（indvars/rotate）进不去，
            // 于是 i64 的除法窄化、向量化统统不发生。
            // 实测 `loop_mix` 0.82、`bytescan` 0.81 都是这个形状造成的
            // （见 docs/l7/release-design.md §2.6）。
            let discr_ty = operand_ty(ctx, discriminant);
            let is_bool = matches!(ctx.types.data(discr_ty), l_types::TyData::Bool);
            if is_bool && targets.len() == 1 && targets[0].0 == 0 {
                // `switch b { 0 -> false_bb, otherwise -> true_bb }`
                // ⇒ `br i1 b, label true_bb, label false_bb`
                //
                // 注意：Man 的 `bool` 在内存里是 **i8**（1 字节布局），
                // 所以先 `icmp ne i8 %v, 0` 得到 i1 再 `br`。
                // 这条 `icmp ne (zext i1 x), 0` 会被 InstCombine 折回 `x`，
                // 于是循环规范化能看到原始的 `icmp` 条件——这正是窄化/向量化的前提。
                let (v, vt) = emit_operand(ctx, discriminant);
                let cond = ctx.tmp();
                ctx.out
                    .push_str(&format!("  {cond} = icmp ne {vt} {v}, 0\n"));
                ctx.out.push_str(&format!(
                    "  br i1 {cond}, label %{}, label %{}\n",
                    label(*otherwise),
                    label(targets[0].1)
                ));
                return;
            }
            let (v, vt) = emit_operand(ctx, discriminant);
            // 判别式的类型跟着操作数走（tag 是 i32，别的 switch 也许不是）
            let arms: Vec<String> = targets
                .iter()
                .map(|(val, b)| format!("{vt} {val}, label %{}", label(*b)))
                .collect();
            ctx.out.push_str(&format!(
                "  switch {vt} {v}, label %{} [ {} ]\n",
                label(*otherwise),
                arms.join(" ")
            ));
        }
        Terminator::Return { value } => {
            let ret = ctx.f.ret;
            if returns_void(ctx.types, ret) {
                ctx.out.push_str("  ret void\n");
            } else if let Some(op) = value {
                let (v, _) = emit_operand(ctx, op);
                ctx.out
                    .push_str(&format!("  ret {} {v}\n", llvm_ty(ctx.types, ret)));
            } else {
                ctx.out.push_str("  ret void\n");
            }
        }
        Terminator::Unreachable => {
            ctx.out.push_str("  unreachable\n");
        }
    }
    let _ = bi;
}

// ----------------------------------------------------------------------
// 找个内建类型（避免让调用方传表）
// ----------------------------------------------------------------------

fn find_ty(types: &TypeTable, pred: impl Fn(&TyData) -> bool) -> TyId {
    (0..types.len())
        .map(|i| TyId(i as u32))
        .find(|id| pred(types.data(*id)))
        .unwrap_or(TyId(0))
}
/// 整数常量渲染：按宽度掩码；有符号数按补码打印成负数。
///
/// LLVM 要求常量落在类型范围内（`i32 -1` 合法，`i32 4294967295` 不合法）。
/// GL-11a：把 MIR 的全局初始化器展开成 LLVM IR 常量。
///
/// 数组 → `[T v, ...]`；结构体 → `{ T v, ... }`（packed → `<{ ... }>`）；标量按类型格式化。
/// `Aggregate` 的元素/字段顺序与类型定义一致（lower 保证）。
/// B2-R22：`strings` = `Mir.strings`（全局初值里的 `&str` 引用 `@.str.<index>`；lower 保证已登记）。
fn global_init_text(
    types: &TypeTable,
    ty: TyId,
    init: &l_mir::GlobalInit,
    strings: &[String],
    fns: &[l_mir::MirFn],
) -> String {
    match init {
        l_mir::GlobalInit::Zero => "zeroinitializer".to_string(),
        // B2-R25（GL-11a/GAP-28）：非零指针静态初值 → 指向另一不可变 static（可带字节偏移）。
        // 偏移 0：`@N`；偏移 >0：常量 GEP `getelementptr inbounds (i8, ptr @N, i64 off)`（调用方前缀 `ptr` 类型）。
        l_mir::GlobalInit::PtrToGlobal { name, offset } => {
            if *offset == 0 {
                format!("@{name}")
            } else {
                format!("getelementptr inbounds (i8, ptr @{name}, i64 {offset})")
            }
        }
        // B2-R26（GL-11a/GAP-28）：函数指针静态初值 → 函数符号（与普通调用同一 `fn_symbol`/修饰）。
        l_mir::GlobalInit::FnPtr { fn_id } => match fns.get(*fn_id as usize) {
            Some(f) => format!("@{}", fn_symbol(f)),
            None => "null".to_string(),
        },
        // B2-R22（GL-11a/GAP-28）：字符串初值 → `&str` 胖指针 `{ ptr @.str.N, i64 len }`。
        l_mir::GlobalInit::Str(s) => match strings.iter().position(|x| x == s) {
            Some(idx) => format!("{{ ptr @.str.{idx}, i64 {} }}", s.len()),
            None => "zeroinitializer".to_string(),
        },
        l_mir::GlobalInit::Int(v) => int_const(*v, ty, types),
        l_mir::GlobalInit::Bool(b) => (if *b { "1" } else { "0" }).to_string(),
        l_mir::GlobalInit::Char(c) => format!("{}", *c as u32),
        l_mir::GlobalInit::Float(v) => {
            let lt = llvm_ty(types, ty);
            float_const(*v, &lt)
        }
        l_mir::GlobalInit::Aggregate(items) => match types.data(ty) {
            TyData::Array { elem, .. } => {
                let elem_ty = *elem;
                let elem_lt = llvm_ty(types, elem_ty);
                let parts: Vec<String> = items
                    .iter()
                    .map(|item| {
                        format!(
                            "{elem_lt} {}",
                            global_init_text(types, elem_ty, item, strings, fns)
                        )
                    })
                    .collect();
                format!("[{}]", parts.join(", "))
            }
            TyData::Struct(id) => {
                let Some(def) = types.struct_def(*id) else {
                    return "zeroinitializer".to_string();
                };
                // OQ-U-05（GL-11a 2027-01-01）：位域结构体按物理成员（普通字段 + 存储单元整型）发射；
                // 常量项已由 `const_bitfield_pack` 打包为物理顺序。非位域结构体仍按逻辑字段。
                let parts: Vec<String> = if let Some(members) = types.struct_physical_members(ty) {
                    members
                        .iter()
                        .zip(items.iter())
                        .map(|((mt, _), item)| {
                            format!(
                                "{} {}",
                                llvm_ty(types, *mt),
                                global_init_text(types, *mt, item, strings, fns)
                            )
                        })
                        .collect()
                } else {
                    def.fields
                        .iter()
                        .zip(items.iter())
                        .map(|(f, item)| {
                            format!(
                                "{} {}",
                                llvm_ty(types, f.ty),
                                global_init_text(types, f.ty, item, strings, fns)
                            )
                        })
                        .collect()
                };
                if def.packed {
                    format!("<{{ {} }}>", parts.join(", "))
                } else {
                    format!("{{ {} }}", parts.join(", "))
                }
            }
            // 2027-01-01 GL-11a：元组静态/全局初值 `{ T0 v0, T1 v1, ... }`（含嵌套/`&str`/函数指针）。
            TyData::Tuple(item_tys) => {
                let parts: Vec<String> = item_tys
                    .iter()
                    .zip(items.iter())
                    .map(|(ft, item)| {
                        format!(
                            "{} {}",
                            llvm_ty(types, *ft),
                            global_init_text(types, *ft, item, strings, fns)
                        )
                    })
                    .collect();
                format!("{{ {} }}", parts.join(", "))
            }
            // GL-04c M1（task-147）：SpinLock<T>/Once<T> 隐藏布局 `{ i64 0, payload }`
            TyData::SpinLock(inner) | TyData::Once(inner) => {
                let inner_lt = llvm_ty(types, *inner);
                let payload = match items.get(1) {
                    Some(it) => format!(
                        "{inner_lt} {}",
                        global_init_text(types, *inner, it, strings, fns)
                    ),
                    None => format!("{inner_lt} zeroinitializer"),
                };
                format!("{{ i64 0, {payload} }}")
            }
            // GL-11a 主线 R6（2026-12-19）：枚举常量初值。
            // 枚举 LLVM 类型 = `{ i32, [payload x i8] }`（见 `ty.rs::llvm_typedefs`）：
            // tag 在偏移 0；payload 区从偏移 4 起，字段按 `enum_payload_field_offset` 落位。
            TyData::Enum(id) => {
                let Some(def) = types.enum_def(*id) else {
                    return "zeroinitializer".to_string();
                };
                // 与 `ty.rs::llvm_typedefs` 一致：payload 区 = `size-4` 字节（不再向上取整对齐；
                // 对齐由类型末尾的零长数组表达，见 R6 注释）。
                let payload = def.layout.size.saturating_sub(4);
                let mut bytes = vec![0u8; def.layout.size.max(4) as usize];
                let tag = match items.first() {
                    Some(l_mir::GlobalInit::Int(v)) => *v as u32,
                    _ => 0,
                };
                bytes[..4].copy_from_slice(&tag.to_le_bytes());
                if let Some(v) = def.variants.get(tag as usize) {
                    for (i, (item, fty)) in items.iter().skip(1).zip(v.fields.iter()).enumerate() {
                        if let Some(fo) = types.enum_payload_field_offset(ty, tag as usize, i) {
                            init_const_bytes(types, *fty, item, fo as usize, &mut bytes);
                        }
                    }
                }
                let mut payload_bytes = bytes[4..].to_vec();
                payload_bytes.resize(payload as usize, 0);
                // 与 `ty.rs::llvm_typedefs` 的零长对齐标记保持字段数一致。
                let align = def.layout.align.max(4);
                let align_marker = if align <= 4 {
                    ""
                } else if align <= 8 {
                    ", [0 x i64] zeroinitializer"
                } else {
                    ", [0 x i128] zeroinitializer"
                };
                if payload_bytes.iter().all(|b| *b == 0) {
                    format!("{{ i32 {tag}, [{payload} x i8] zeroinitializer{align_marker} }}")
                } else {
                    let parts: Vec<String> =
                        payload_bytes.iter().map(|b| format!("i8 {b}")).collect();
                    format!(
                        "{{ i32 {tag}, [{payload} x i8] [{}]{align_marker} }}",
                        parts.join(", ")
                    )
                }
            }
            _ => "zeroinitializer".to_string(),
        },
    }
}

/// GL-11a 主线 R6（2026-12-19）：把常量初值写成**小端字节**（写进 `buf[off..]`；只写非零字节）。
///
/// 用于枚举全局初值的 `[payload x i8]` 区（payload 字段可能标量/数组/结构体/嵌套枚举）。
/// 目标均为小端（x86_64/aarch64/riscv）；调用方保证 `buf` 先清零，越界写忽略。
fn init_const_bytes(
    types: &TypeTable,
    ty: TyId,
    init: &l_mir::GlobalInit,
    off: usize,
    buf: &mut [u8],
) {
    fn put(buf: &mut [u8], at: usize, bytes: &[u8]) {
        for (i, b) in bytes.iter().enumerate() {
            if at + i < buf.len() {
                buf[at + i] = *b;
            }
        }
    }
    let lay = types.layout_of(ty);
    match init {
        l_mir::GlobalInit::Zero => {}
        // B2-R22：枚举载荷字符串由 lower 显式拒绝（`eval_const_enum_variant`）；不会走到这里。
        l_mir::GlobalInit::Str(_) => {}
        // B2-R25：指针静态初值仅支持顶层 `static`（lower 的 `eval_static_ptr_init` 只在顶层用）；
        // 枚举/聚合载荷里的指针初值目前被 eval 拒绝（「不能引用其它 static」），不可达。
        l_mir::GlobalInit::PtrToGlobal { .. } => {}
        // B2-R26：函数指针静态初值（`FnPtr`）只出现在聚合外层（数组/结构体），由 Aggregate 文本路径处理；
        // 该函数用于 byte 数组快速路径，FnPtr 元素不在 byte 数组里（不可达）。
        l_mir::GlobalInit::FnPtr { .. } => {}
        l_mir::GlobalInit::Int(v) => {
            let bytes = v.to_le_bytes();
            put(buf, off, &bytes[..(lay.size as usize).min(8)]);
        }
        l_mir::GlobalInit::Bool(b) => put(buf, off, &[*b as u8]),
        l_mir::GlobalInit::Char(c) => {
            let bytes = (*c as u32).to_le_bytes();
            put(buf, off, &bytes[..(lay.size as usize).min(4)]);
        }
        l_mir::GlobalInit::Float(v) => match types.data(ty) {
            TyData::Float { bits } if *bits <= 32 => {
                put(buf, off, &(*v as f32).to_bits().to_le_bytes());
            }
            _ => put(buf, off, &v.to_bits().to_le_bytes()),
        },
        l_mir::GlobalInit::Aggregate(items) => match types.data(ty) {
            TyData::Array { elem, .. } => {
                let stride = types.layout_of(*elem).size as usize;
                for (i, item) in items.iter().enumerate() {
                    init_const_bytes(types, *elem, item, off + i * stride, buf);
                }
            }
            TyData::Struct(id) => {
                if let Some(members) = types.struct_physical_members(ty) {
                    // OQ-U-05（GL-11a 2027-01-01）：位域结构体按物理成员字节偏移落盘。
                    for (item, (mt, moff)) in items.iter().zip(members.iter()) {
                        init_const_bytes(types, *mt, item, off + *moff as usize, buf);
                    }
                } else if let Some(def) = types.struct_def(*id) {
                    for (i, (item, f)) in items.iter().zip(def.fields.iter()).enumerate() {
                        if let Some(fo) = types.field_offset(ty, i) {
                            init_const_bytes(types, f.ty, item, off + fo as usize, buf);
                        }
                    }
                }
            }
            TyData::Tuple(item_tys) => {
                for (i, (item, ft)) in items.iter().zip(item_tys.iter()).enumerate() {
                    if let Some(fo) = types.field_offset(ty, i) {
                        init_const_bytes(types, *ft, item, off + fo as usize, buf);
                    }
                }
            }
            TyData::Enum(id) => {
                if let Some(def) = types.enum_def(*id) {
                    if let Some(l_mir::GlobalInit::Int(tag)) = items.first() {
                        let tag = *tag as u32;
                        put(buf, off, &tag.to_le_bytes());
                        if let Some(v) = def.variants.get(tag as usize) {
                            for (i, (item, fty)) in
                                items[1..].iter().zip(v.fields.iter()).enumerate()
                            {
                                if let Some(fo) =
                                    types.enum_payload_field_offset(ty, tag as usize, i)
                                {
                                    init_const_bytes(types, *fty, item, off + fo as usize, buf);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        },
    }
}

fn int_const(value: u64, ty: TyId, types: &TypeTable) -> String {
    let (bits, signed) = match types.data(ty) {
        TyData::Int { bits, signed } => (*bits as u32, *signed),
        _ => return format!("{value}"),
    };
    if bits >= 64 {
        if signed {
            return format!("{}", value as i64);
        }
        return format!("{value}");
    }
    let mask: u64 = (1u64 << bits) - 1;
    let v = value & mask;
    if signed && (v >> (bits - 1)) & 1 == 1 {
        // 补码 → 负数
        format!("{}", (v as i64) - (1i64 << bits))
    } else {
        format!("{v}")
    }
}

fn int_bits(types: &TypeTable, ty: TyId) -> u16 {
    match types.data(ty) {
        TyData::Int { bits, .. } => *bits,
        // P0：浮点转换靠**位宽**选 fptrunc/fpext/bitcast。曾经漏了 Float 分支，
        // f32 与 f64 都被当成 64 位 → `as` 发出非法 `bitcast float to double`。
        TyData::Float { bits } => *bits,
        TyData::Bool => 8,
        TyData::Char => 32,
        TyData::Ptr { .. } | TyData::Ref { .. } | TyData::Cap(_) => 64,
        _ => 64,
    }
}
