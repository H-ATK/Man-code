//! MIR → 文本（`--emit=mir`）。
//!
//! 目标：**人能读**，且格式稳定（测试可以直接断言）。

use std::fmt::Write as _;

use l_types::{TyId, TypeTable};

use crate::mir::*;

/// 把一个函数渲染成文本。
pub fn print_fn(f: &MirFn, types: &TypeTable) -> String {
    let mut out = String::new();

    let params: Vec<String> = f
        .params
        .iter()
        .map(|p| format!("_{}: {}", p.0, ty_name(types, f.locals[p.0 as usize].ty)))
        .collect();
    let _ = writeln!(
        out,
        "fn {}({}) -> {} {{",
        f.name,
        params.join(", "),
        ty_name(types, f.ret)
    );

    for (i, local) in f.locals.iter().enumerate() {
        // 参数已经写在签名里，不重复
        if f.params.iter().any(|p| p.0 as usize == i) {
            continue;
        }
        let _ = writeln!(
            out,
            "    let _{}: {};{}",
            i,
            ty_name(types, local.ty),
            if local.mutable { "  // mut" } else { "" }
        );
    }

    if !f.locals.is_empty() {
        out.push('\n');
    }

    for (i, block) in f.blocks.iter().enumerate() {
        let _ = writeln!(out, "    bb{}: {{", i);
        for stmt in &block.stmts {
            let _ = writeln!(out, "        {}", print_stmt(stmt, f, types));
        }
        let _ = writeln!(out, "        {}", print_term(&block.terminator, f, types));
        let _ = writeln!(out, "    }}");
        if i + 1 != f.blocks.len() {
            out.push('\n');
        }
    }

    out.push_str("}\n");
    out
}

pub fn print_program(m: &Mir, types: &TypeTable) -> String {
    let mut out = String::new();
    for (i, f) in m.fns.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&print_fn(f, types));
    }
    out
}

fn print_stmt(stmt: &Statement, f: &MirFn, types: &TypeTable) -> String {
    match stmt {
        Statement::Assign { place, value } => {
            format!(
                "{} = {}",
                print_place(place, f, types),
                print_rvalue(value, f, types)
            )
        }
        Statement::StorageLive(id) => format!("storage_live(_{})", id.0),
        Statement::StorageDead(id) => format!("storage_dead(_{})", id.0),
        Statement::Asm {
            options: _options,
            template,
            args,
            outputs,
        } => format!(
            "asm!(\"{template}\", [{}], outs [{}])",
            args.iter()
                .map(|(_, o)| match o {
                    Operand::Copy(p) | Operand::Move(p) => print_place(p, f, types),
                    Operand::Constant(c) => format!("{c:?}"),
                })
                .collect::<Vec<_>>()
                .join(", "),
            outputs
                .iter()
                .map(|(_, p)| print_place(p, f, types))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Statement::Panic => "panic()  // 调用 #[panic_handler]".to_string(),
        // GL-04a：显式析构
        Statement::Drop { place } => format!("drop({})", print_place(place, f, types)),
    }
}

fn print_term(term: &Terminator, f: &MirFn, types: &TypeTable) -> String {
    match term {
        Terminator::Goto { target } => format!("goto bb{}", target.0),
        Terminator::SwitchInt {
            discriminant,
            targets,
            otherwise,
        } => {
            let arms: Vec<String> = targets
                .iter()
                .map(|(v, b)| format!("{} -> bb{}", v, b.0))
                .collect();
            format!(
                "switch {} {{ {}, otherwise -> bb{} }}",
                print_operand(discriminant, f, types),
                arms.join(", "),
                otherwise.0
            )
        }
        Terminator::Return { value: None } => "return".to_string(),
        Terminator::Return { value: Some(v) } => {
            format!("return {}", print_operand(v, f, types))
        }
        Terminator::Unreachable => "unreachable".to_string(),
    }
}

fn print_place(place: &Place, f: &MirFn, types: &TypeTable) -> String {
    let mut out = format!("_{}", place.local.0);
    for proj in &place.projections {
        match proj {
            Projection::Field { name, offset, .. } => {
                let _ = write!(out, ".{name}");
                let _ = offset;
            }
            Projection::Index { index, stride, .. } => {
                let _ = write!(out, "[_{} x {}]", index.0, stride);
            }
            Projection::Deref { .. } => out.push_str(".*"),
        }
    }
    let _ = (f, types);
    out
}

fn print_operand(op: &Operand, f: &MirFn, types: &TypeTable) -> String {
    match op {
        Operand::Copy(p) => format!("copy {}", print_place(p, f, types)),
        Operand::Move(p) => format!("move {}", print_place(p, f, types)),
        Operand::Constant(c) => print_const(c, types),
    }
}

fn print_const(c: &ConstValue, types: &TypeTable) -> String {
    match c {
        ConstValue::Int { value, ty } => format!("const {}{}", value, ty_name(types, *ty)),
        ConstValue::Float { value, ty } => format!("const {}{}", value, ty_name(types, *ty)),
        ConstValue::Bool(b) => format!("const {b}"),
        ConstValue::Char(ch) => format!("const '{ch}'"),
        ConstValue::Unit => "const ()".to_string(),
        ConstValue::Vtable { trait_id, ty } => {
            format!("vtable({}, {})", trait_id, ty_name(types, *ty))
        }
        ConstValue::FnPtr(id) => format!("fn#{}", id.0),
        ConstValue::FnVtable { ty } => format!("vtable.fn({})", ty_name(types, *ty)),
    }
}

fn print_rvalue(rv: &Rvalue, f: &MirFn, types: &TypeTable) -> String {
    match rv {
        Rvalue::Use(p) => print_place(p, f, types),
        Rvalue::Const(c) => print_const(c, types),
        Rvalue::CallOnce { once, init, ty } => format!(
            "call_once({}, fn#{}) : {}",
            print_operand(once, f, types),
            init.0,
            ty_name(types, *ty)
        ),
        Rvalue::OnceGet { once, ty } => format!(
            "once_get({}) -> {}",
            print_operand(once, f, types),
            ty_name(types, *ty)
        ),
        Rvalue::SpinAcquire { ptr, ty } => format!(
            "spin_lock({}) : {}",
            print_operand(ptr, f, types),
            ty_name(types, *ty)
        ),
        Rvalue::MakeHidden { payload, ty } => match payload {
            Some(v) => format!(
                "hidden({}) : {}",
                print_operand(v, f, types),
                ty_name(types, *ty)
            ),
            None => format!("hidden_zero : {}", ty_name(types, *ty)),
        },
        Rvalue::BoxNew { value, elem, .. } => format!(
            "box_new({}) : Box<{}>",
            print_operand(value, f, types),
            ty_name(types, *elem)
        ),
        Rvalue::BoxTryNew { value, elem, .. } => format!(
            "box_try_new({}) : Option<Box<{}>>",
            print_operand(value, f, types),
            ty_name(types, *elem)
        ),
        Rvalue::BoxTake { value, elem, .. } => format!(
            "box_take({}) : {}",
            print_operand(value, f, types),
            ty_name(types, *elem)
        ),
        Rvalue::UserPtrFrom { addr, .. } => {
            format!("user_ptr_from({})", print_operand(addr, f, types))
        }
        Rvalue::UserSliceAddr { slice, .. } => {
            format!("user_slice_addr({})", print_operand(slice, f, types))
        }
        Rvalue::UserPtrAddr { ptr, .. } => {
            format!("user_ptr_addr({})", print_operand(ptr, f, types))
        }
        Rvalue::UserSliceFrom { addr, len, .. } => format!(
            "user_slice_from({}, {})",
            print_operand(addr, f, types),
            print_operand(len, f, types)
        ),
        Rvalue::UserCopyIn {
            dst,
            src,
            elem,
            checked,
            ..
        } => format!(
            "{}({}, {}) : {} [elem {}]",
            if *checked {
                "user_copy_in_checked"
            } else {
                "user_copy_in"
            },
            print_operand(dst, f, types),
            print_operand(src, f, types),
            if *checked { "i64" } else { "usize" },
            ty_name(types, *elem)
        ),
        Rvalue::UserCopyOut {
            dst,
            src,
            elem,
            checked,
            ..
        } => format!(
            "{}({}, {}) : {} [elem {}]",
            if *checked {
                "user_copy_out_checked"
            } else {
                "user_copy_out"
            },
            print_operand(dst, f, types),
            print_operand(src, f, types),
            if *checked { "i64" } else { "usize" },
            ty_name(types, *elem)
        ),
        // GAP-07 新一批 R14：字节级严格批量 checked 读/写
        Rvalue::UserReadBytesChecked {
            slice,
            offset,
            len,
            buf,
            ..
        } => format!(
            "user_read_bytes_checked({}, {}, {}, {}) : i64",
            print_operand(slice, f, types),
            print_operand(offset, f, types),
            print_operand(len, f, types),
            print_operand(buf, f, types)
        ),
        Rvalue::UserWriteBytesChecked {
            slice,
            offset,
            len,
            buf,
            ..
        } => format!(
            "user_write_bytes_checked({}, {}, {}, {}) : i64",
            print_operand(slice, f, types),
            print_operand(offset, f, types),
            print_operand(len, f, types),
            print_operand(buf, f, types)
        ),
        // GAP-07 新一批 R2：checked 单元素用户内存读/写
        Rvalue::UserReadChecked {
            slice,
            index,
            out,
            elem,
            ..
        } => format!(
            "user_read_checked({}, {}, {}) : i64 [elem {}]",
            print_operand(slice, f, types),
            print_operand(index, f, types),
            print_operand(out, f, types),
            ty_name(types, *elem)
        ),
        Rvalue::UserWriteChecked {
            slice,
            index,
            value,
            elem,
            ..
        } => format!(
            "user_write_checked({}, {}, {}) : i64 [elem {}]",
            print_operand(slice, f, types),
            print_operand(index, f, types),
            print_operand(value, f, types),
            ty_name(types, *elem)
        ),
        Rvalue::UserPtrInRange { ptr, .. } => {
            format!("user_ptr_in_range({}) : bool", print_operand(ptr, f, types))
        }
        Rvalue::UserSliceInRange { slice, elem, .. } => format!(
            "user_slice_in_range({}) : bool [elem {}]",
            print_operand(slice, f, types),
            ty_name(types, *elem)
        ),
        Rvalue::StrLit { index, .. } => format!("str[{}]", index),
        Rvalue::Format { parts, .. } | Rvalue::Print { parts, .. } => {
            let p: Vec<String> = parts
                .iter()
                .map(|p| match p {
                    crate::mir::FormatPart::Lit { index } => format!("lit[{index}]"),
                    crate::mir::FormatPart::Int { value, .. }
                    | crate::mir::FormatPart::Float { value, .. }
                    | crate::mir::FormatPart::Bool { value, .. }
                    | crate::mir::FormatPart::Str { value, .. }
                    | crate::mir::FormatPart::String { value, .. }
                    | crate::mir::FormatPart::Char { value, .. } => {
                        format!("@{{{}}}", print_operand(value, f, types))
                    }
                })
                .collect();
            format!("format({})", p.join(" + "))
        }
        Rvalue::Kprint { parts, .. } => {
            let p: Vec<String> = parts
                .iter()
                .map(|p| match p {
                    crate::mir::FormatPart::Lit { index } => format!("lit[{index}]"),
                    crate::mir::FormatPart::Int { value, .. }
                    | crate::mir::FormatPart::Float { value, .. }
                    | crate::mir::FormatPart::Bool { value, .. }
                    | crate::mir::FormatPart::Str { value, .. }
                    | crate::mir::FormatPart::String { value, .. }
                    | crate::mir::FormatPart::Char { value, .. } => {
                        format!("@{{{}}}", print_operand(value, f, types))
                    }
                })
                .collect();
            format!("kprint({})", p.join(" + "))
        }
        Rvalue::FormatInto { buf, parts, .. } => {
            let p: Vec<String> = parts
                .iter()
                .map(|p| match p {
                    crate::mir::FormatPart::Lit { index } => format!("lit[{index}]"),
                    crate::mir::FormatPart::Int { value, .. }
                    | crate::mir::FormatPart::Float { value, .. }
                    | crate::mir::FormatPart::Bool { value, .. }
                    | crate::mir::FormatPart::Str { value, .. }
                    | crate::mir::FormatPart::String { value, .. }
                    | crate::mir::FormatPart::Char { value, .. } => {
                        format!("@{{{}}}", print_operand(value, f, types))
                    }
                })
                .collect();
            format!(
                "format_into({}, {})",
                print_operand(buf, f, types),
                p.join(" + ")
            )
        }
        Rvalue::StringNew { .. } => "string_new()".to_string(),
        Rvalue::VecNew { .. } => "vec_new()".to_string(),
        Rvalue::HashMapNew { .. } => "hashmap_new()".to_string(),
        Rvalue::HashMapInsert {
            map, key, value, ..
        } => format!(
            "hashmap_insert({}, {}, {})",
            print_place(map, f, types),
            print_operand(key, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::HashMapTryInsert {
            map, key, value, ..
        } => format!(
            "hashmap_try_insert({}, {}, {})",
            print_place(map, f, types),
            print_operand(key, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::HashMapGet { map, key, .. } => format!(
            "hashmap_get({}, {})",
            print_place(map, f, types),
            print_operand(key, f, types)
        ),
        Rvalue::HashMapContains { map, key, .. } => format!(
            "hashmap_contains({}, {})",
            print_place(map, f, types),
            print_operand(key, f, types)
        ),
        Rvalue::HashMapRemove { map, key, .. } => format!(
            "hashmap_remove({}, {})",
            print_place(map, f, types),
            print_operand(key, f, types)
        ),
        Rvalue::HashMapLen { map, .. } => format!("hashmap_len({})", print_place(map, f, types)),
        Rvalue::HashMapClear { map, .. } => {
            format!("hashmap_clear({})", print_place(map, f, types))
        }
        Rvalue::HashMapWithCapacity { n, .. } => {
            format!("hashmap_with_capacity({})", print_operand(n, f, types))
        }
        Rvalue::HashMapTryWithCapacity { n, .. } => {
            format!("hashmap_try_with_capacity({})", print_operand(n, f, types))
        }
        Rvalue::HashMapCapacity { map, .. } => {
            format!("hashmap_capacity({})", print_place(map, f, types))
        }
        Rvalue::HashMapReserve {
            map, additional, ..
        } => format!(
            "hashmap_reserve({}, {})",
            print_place(map, f, types),
            print_operand(additional, f, types)
        ),
        Rvalue::HashMapKeys { map, .. } => format!("hashmap_keys({})", print_place(map, f, types)),
        Rvalue::HashMapValues { map, .. } => {
            format!("hashmap_values({})", print_place(map, f, types))
        }
        Rvalue::HashMapEntries { map, .. } => {
            format!("hashmap_entries({})", print_place(map, f, types))
        }
        Rvalue::HashMapGetOrInsert {
            map, key, default, ..
        } => format!(
            "hashmap_get_or_insert({}, {}, {})",
            print_place(map, f, types),
            print_operand(key, f, types),
            print_operand(default, f, types)
        ),
        Rvalue::HashMapShrinkToFit { map, .. } => {
            format!("hashmap_shrink_to_fit({})", print_place(map, f, types))
        }
        Rvalue::HashMapTryReserve {
            map, additional, ..
        } => format!(
            "hashmap_try_reserve({}, {})",
            print_place(map, f, types),
            print_operand(additional, f, types)
        ),
        Rvalue::FnAddr { fn_id } => format!("fn_addr({})", fn_id.0),
        Rvalue::Fence { order, .. } => format!("fence({order})"),
        Rvalue::Transparent { value, .. } => {
            format!("transparent({})", print_operand(value, f, types))
        }
        Rvalue::CapFromRaw { addr, .. } => {
            format!("cap_from_mmio({})", print_operand(addr, f, types))
        }
        Rvalue::CapMmioRead { cap, index, .. } => format!(
            "cap_mmio_read({}, {})",
            print_operand(cap, f, types),
            print_operand(index, f, types)
        ),
        Rvalue::CapMmioWrite {
            cap, index, value, ..
        } => format!(
            "cap_mmio_write({}, {}, {})",
            print_operand(cap, f, types),
            print_operand(index, f, types),
            print_operand(value, f, types)
        ),
        // OQ-U-10（R34）：Cap 生命周期
        Rvalue::CapDerive {
            parent,
            read,
            write,
            off,
            len,
            ..
        } => format!(
            "cap_derive(&{}, {}, {}, {}, {})",
            print_operand(parent, f, types),
            print_operand(read, f, types),
            print_operand(write, f, types),
            print_operand(off, f, types),
            print_operand(len, f, types)
        ),
        Rvalue::CapRevoke { cap, .. } => {
            format!("cap_revoke({})", print_operand(cap, f, types))
        }
        Rvalue::CapValid { cap, .. } => {
            format!("cap_valid(&{})", print_operand(cap, f, types))
        }
        Rvalue::VolatileRead { place, .. } => {
            format!("volatile_read({})", print_place(place, f, types))
        }
        Rvalue::VolatileWrite { place, value, .. } => format!(
            "volatile_write({}, {})",
            print_place(place, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::VecLen { value, .. } => format!("vec_len({})", print_operand(value, f, types)),
        Rvalue::VecFree { value, .. } => format!("vec_free({})", print_operand(value, f, types)),
        Rvalue::MemReplace { place, value, .. } => format!(
            "mem_replace({}, {})",
            print_place(place, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::MemSwap { a, b, .. } => format!(
            "mem_swap({}, {})",
            print_place(a, f, types),
            print_place(b, f, types)
        ),
        Rvalue::VecPush { vec, value, .. } => format!(
            "vec_push({}, {})",
            print_place(vec, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::VecTryPush { vec, value, .. } => format!(
            "vec_try_push({}, {})",
            print_place(vec, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::VecExtend { vec, src, .. } => format!(
            "vec_extend({}, {})",
            print_place(vec, f, types),
            print_operand(src, f, types)
        ),
        Rvalue::VecGet { vec, index, .. } => format!(
            "vec_get({}, {})",
            print_place(vec, f, types),
            print_operand(index, f, types)
        ),
        Rvalue::VecPop { vec, .. } => format!("vec_pop({})", print_place(vec, f, types)),
        Rvalue::VecTake { vec, index, .. } => format!(
            "vec_take({}, {})",
            print_place(vec, f, types),
            print_operand(index, f, types)
        ),
        Rvalue::VecAlive { vec, index, .. } => format!(
            "vec_alive({}, {})",
            print_place(vec, f, types),
            print_operand(index, f, types)
        ),
        Rvalue::VecCompact { vec, .. } => format!("vec_compact({})", print_place(vec, f, types)),
        Rvalue::VecSet {
            vec, index, value, ..
        } => format!(
            "vec_set({}, {}, {})",
            print_place(vec, f, types),
            print_operand(index, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::VecClear { vec, .. } => format!("vec_clear({})", print_place(vec, f, types)),
        Rvalue::VecInsert {
            vec, index, value, ..
        } => format!(
            "vec_insert({}, {}, {})",
            print_place(vec, f, types),
            print_operand(index, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::VecRemove { vec, index, .. } => format!(
            "vec_remove({}, {})",
            print_place(vec, f, types),
            print_operand(index, f, types)
        ),
        Rvalue::VecReverse { vec, .. } => {
            format!("vec_reverse({})", print_place(vec, f, types))
        }
        Rvalue::VecDrain {
            vec, start, end, ..
        } => format!(
            "vec_drain({}, {}, {})",
            print_place(vec, f, types),
            print_operand(start, f, types),
            print_operand(end, f, types)
        ),
        Rvalue::VecTruncate { vec, new_len, .. } => format!(
            "vec_truncate({}, {})",
            print_place(vec, f, types),
            print_operand(new_len, f, types)
        ),
        Rvalue::VecRetain { vec, pred, .. } => format!(
            "vec_retain({}, {})",
            print_place(vec, f, types),
            print_operand(pred, f, types)
        ),
        Rvalue::VecSwapRemove { vec, index, .. } => format!(
            "vec_swap_remove({}, {})",
            print_place(vec, f, types),
            print_operand(index, f, types)
        ),
        Rvalue::VecSort { vec, .. } => format!("vec_sort({})", print_place(vec, f, types)),
        Rvalue::VecContains { vec, value, .. } => format!(
            "vec_contains({}, {})",
            print_place(vec, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::VecPosition { vec, value, .. } => format!(
            "vec_position({}, {})",
            print_place(vec, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::VecBinarySearch { vec, value, .. } => format!(
            "vec_binary_search({}, {})",
            print_place(vec, f, types),
            print_operand(value, f, types)
        ),
        Rvalue::VecCapacity { value, .. } => {
            format!("vec_capacity({})", print_operand(value, f, types))
        }
        Rvalue::VecReserve {
            vec, additional, ..
        } => format!(
            "vec_reserve({}, {})",
            print_place(vec, f, types),
            print_operand(additional, f, types)
        ),
        Rvalue::VecTryReserve {
            vec, additional, ..
        } => format!(
            "vec_try_reserve({}, {})",
            print_place(vec, f, types),
            print_operand(additional, f, types)
        ),
        Rvalue::VecShrinkToFit { vec, .. } => {
            format!("vec_shrink_to_fit({})", print_place(vec, f, types))
        }
        Rvalue::VecWithCapacity { n, .. } => {
            format!("vec_with_capacity({})", print_operand(n, f, types))
        }
        Rvalue::VecTryWithCapacity { n, .. } => {
            format!("vec_try_with_capacity({})", print_operand(n, f, types))
        }
        Rvalue::VecSlice {
            vec,
            start,
            end,
            end_open,
            ..
        } => {
            if *end_open {
                format!(
                    "{}[{}..]",
                    print_place(vec, f, types),
                    print_operand(start, f, types)
                )
            } else {
                format!(
                    "{}[{}..{}]",
                    print_place(vec, f, types),
                    print_operand(start, f, types),
                    print_operand(end, f, types)
                )
            }
        }
        Rvalue::StrToOwned { s, .. } => format!("string_from({})", print_operand(s, f, types)),
        Rvalue::StrTryToOwned { s, .. } => {
            format!("string_try_from({})", print_operand(s, f, types))
        }
        Rvalue::StringFromUtf8 { bytes, .. } => {
            format!("string_from_utf8({})", print_operand(bytes, f, types))
        }
        Rvalue::StringLen { value, .. } => {
            format!("string_len({})", print_operand(value, f, types))
        }
        Rvalue::StringCapacity { value, .. } => {
            format!("string_capacity({})", print_operand(value, f, types))
        }
        Rvalue::StrFromString { string, .. } => {
            format!("string_as_str({})", print_operand(string, f, types))
        }
        Rvalue::StringFree { value, .. } => {
            format!("string_free({})", print_operand(value, f, types))
        }
        Rvalue::StringPushStr { string, s, .. } => format!(
            "string_push_str({}, {})",
            print_place(string, f, types),
            print_operand(s, f, types)
        ),
        Rvalue::StringTryPushStr { string, s, .. } => format!(
            "string_try_push_str({}, {})",
            print_place(string, f, types),
            print_operand(s, f, types)
        ),
        Rvalue::StringTryWithCapacity { n, ty } => format!(
            "string_try_with_capacity({}) -> {}",
            print_operand(n, f, types),
            ty_name(types, *ty)
        ),
        Rvalue::StringWithCapacity { n, ret } => format!(
            "string_with_capacity({}) -> {}",
            print_operand(n, f, types),
            ty_name(types, *ret)
        ),
        Rvalue::StringReserve {
            string, additional, ..
        } => format!(
            "string_reserve({}, {})",
            print_place(string, f, types),
            print_operand(additional, f, types)
        ),
        Rvalue::StringTryReserve {
            string, additional, ..
        } => format!(
            "string_try_reserve({}, {})",
            print_place(string, f, types),
            print_operand(additional, f, types)
        ),
        Rvalue::StringClear { string, .. } => {
            format!("string_clear({})", print_place(string, f, types))
        }
        Rvalue::StringPushChar { string, ch, .. } => format!(
            "string_push_char({}, {})",
            print_place(string, f, types),
            print_operand(ch, f, types)
        ),
        Rvalue::StringTryPushChar { string, ch, .. } => format!(
            "string_try_push_char({}, {})",
            print_place(string, f, types),
            print_operand(ch, f, types)
        ),
        Rvalue::StringTruncate {
            string, new_len, ..
        } => format!(
            "string_truncate({}, {})",
            print_place(string, f, types),
            print_operand(new_len, f, types)
        ),
        Rvalue::StringTryTruncate {
            string, new_len, ..
        } => format!(
            "string_try_truncate({}, {})",
            print_place(string, f, types),
            print_operand(new_len, f, types)
        ),
        Rvalue::StringShrinkToFit { string, .. } => {
            format!("string_shrink_to_fit({})", print_place(string, f, types))
        }
        Rvalue::StringPop { string, .. } => {
            format!("string_pop({})", print_place(string, f, types))
        }
        Rvalue::StringRemove { string, index, .. } => format!(
            "string_remove({}, {})",
            print_place(string, f, types),
            print_operand(index, f, types)
        ),
        Rvalue::StringInsert {
            string, index, ch, ..
        } => format!(
            "string_insert({}, {}, {})",
            print_place(string, f, types),
            print_operand(index, f, types),
            print_operand(ch, f, types)
        ),
        Rvalue::StrEq { a, b, .. } => format!(
            "str_eq({}, {})",
            print_operand(a, f, types),
            print_operand(b, f, types)
        ),
        Rvalue::AssertSeq {
            a, b, len, want_eq, ..
        } => format!(
            "assert_seq_{}({}, {}, len={:?})",
            if *want_eq { "eq" } else { "ne" },
            print_operand(a, f, types),
            print_operand(b, f, types),
            len
        ),
        Rvalue::StrCmp { a, b, .. } => format!(
            "str_cmp({}, {})",
            print_operand(a, f, types),
            print_operand(b, f, types)
        ),
        Rvalue::StrPred { a, b, op, .. } => {
            let name = match op {
                crate::mir::StrPredOp::Contains => "str_contains",
                crate::mir::StrPredOp::StartsWith => "str_starts_with",
                crate::mir::StrPredOp::EndsWith => "str_ends_with",
            };
            format!(
                "{name}({}, {})",
                print_operand(a, f, types),
                print_operand(b, f, types)
            )
        }
        Rvalue::StrFind { a, b, .. } => format!(
            "str_find({}, {})",
            print_operand(a, f, types),
            print_operand(b, f, types)
        ),
        Rvalue::StrRfind { a, b, .. } => format!(
            "str_rfind({}, {})",
            print_operand(a, f, types),
            print_operand(b, f, types)
        ),
        Rvalue::StrTrim { s, .. } => format!("str_trim({})", print_operand(s, f, types)),
        Rvalue::StrTrimStart { s, .. } => {
            format!("str_trim_start({})", print_operand(s, f, types))
        }
        Rvalue::StrTrimEnd { s, .. } => {
            format!("str_trim_end({})", print_operand(s, f, types))
        }
        Rvalue::StrIsCharBoundary { s, index, .. } => format!(
            "str_is_char_boundary({}, {})",
            print_operand(s, f, types),
            print_operand(index, f, types)
        ),
        Rvalue::StrGet { s, start, end, .. } => format!(
            "str_get({}, {}, {})",
            print_operand(s, f, types),
            print_operand(start, f, types),
            print_operand(end, f, types)
        ),
        Rvalue::StrFromUtf8 { bytes, .. } => {
            format!("str_from_utf8({})", print_operand(bytes, f, types))
        }
        Rvalue::StrReverse { s, .. } => {
            format!("string_reverse({})", print_operand(s, f, types))
        }
        Rvalue::StrReplace { s, from, to, .. } => format!(
            "string_replace({}, {}, {})",
            print_operand(s, f, types),
            print_operand(from, f, types),
            print_operand(to, f, types)
        ),
        Rvalue::StringEq { a, b, .. } => format!(
            "string_eq({}, {})",
            print_operand(a, f, types),
            print_operand(b, f, types)
        ),
        Rvalue::StringEqStr { string, s, .. } => format!(
            "string_eq_str({}, {})",
            print_operand(string, f, types),
            print_operand(s, f, types)
        ),
        Rvalue::Alloc { size, ret } => format!(
            "alloc({}) -> {}",
            print_operand(size, f, types),
            ty_name(types, *ret)
        ),
        Rvalue::AllocZeroed { size, ret } => format!(
            "alloc_zeroed({}) -> {}",
            print_operand(size, f, types),
            ty_name(types, *ret)
        ),
        Rvalue::Free { ptr, ret } => format!(
            "free({}) -> {}",
            print_operand(ptr, f, types),
            ty_name(types, *ret)
        ),
        Rvalue::AtomicLoad { ptr, ty, order } => format!(
            "atomic.load({}, order={}) -> {}",
            print_operand(ptr, f, types),
            order,
            ty_name(types, *ty)
        ),
        Rvalue::AtomicRmw {
            op,
            ptr,
            value,
            order,
            ..
        } => format!(
            "atomic.{:?}({}, {}, order={}) -> {}",
            op,
            print_operand(ptr, f, types),
            print_operand(value, f, types),
            order,
            "u64"
        ),
        Rvalue::AtomicCmpxchg {
            ptr,
            expected,
            new,
            order,
            ..
        } => format!(
            "atomic.cmpxchg({}, expected={}, new={}, order={}) -> u64(old)",
            print_operand(ptr, f, types),
            print_operand(expected, f, types),
            print_operand(new, f, types),
            order
        ),
        Rvalue::AtomicStore {
            ptr, value, order, ..
        } => format!(
            "atomic.store({}, {}, order={}) -> ()",
            print_operand(ptr, f, types),
            print_operand(value, f, types),
            order
        ),
        Rvalue::Binary { op, lhs, rhs, ty } => format!(
            "{}({}, {}) -> {}",
            bin_name(*op),
            print_operand(lhs, f, types),
            print_operand(rhs, f, types),
            ty_name(types, *ty)
        ),
        Rvalue::BinaryUnchecked { op, lhs, rhs, ty } => format!(
            "unchecked.{}({}, {}) -> {}",
            bin_name(*op),
            print_operand(lhs, f, types),
            print_operand(rhs, f, types),
            ty_name(types, *ty)
        ),
        Rvalue::EnumEq { a, b, enum_ty, .. } => format!(
            "enum_eq({}, {}) -> {}",
            print_operand(a, f, types),
            print_operand(b, f, types),
            ty_name(types, *enum_ty)
        ),
        Rvalue::Unary { op, operand, ty } => format!(
            "{}({}) -> {}",
            match op {
                UnOp::Not => "not",
                UnOp::Neg => "neg",
            },
            print_operand(operand, f, types),
            ty_name(types, *ty)
        ),
        Rvalue::Cast { operand, ty, from } => format!(
            "cast({} as {}) -> {}",
            print_operand(operand, f, types),
            ty_name(types, *ty),
            ty_name(types, *from)
        ),
        Rvalue::NullPtr => "null".to_string(),
        Rvalue::GlobalAddr { name, offset } => {
            if *offset == 0 {
                format!("&{name}")
            } else {
                format!("&{name}+{offset}")
            }
        }
        Rvalue::PtrOffset { negate, .. } => {
            format!("ptr_offset({})", if *negate { "-" } else { "+" })
        }
        Rvalue::Repeat { count, .. } => format!("[_; {count}]"),
        Rvalue::Aggregate { ty, fields } => {
            let parts: Vec<String> = fields.iter().map(|o| print_operand(o, f, types)).collect();
            format!(
                "aggregate {} {{ {} }}",
                ty_name(types, *ty),
                parts.join(", ")
            )
        }
        Rvalue::Ref { place, mutable, .. } => format!(
            "ref {}{}",
            if *mutable { "mut " } else { "" },
            print_place(place, f, types)
        ),
        Rvalue::OverflowFlag { op, lhs, rhs, .. } => format!(
            "overflow_flag({} {:?} {})",
            print_operand(lhs, f, types),
            op,
            print_operand(rhs, f, types)
        ),
        Rvalue::Call { callee, args, ret } => {
            let name = match callee {
                Callee::Fn(id) => format!("fn#{}", id.0),
                Callee::Lib { lib, name } => format!("{lib}::{name}"),
                Callee::Indirect { ptr } => format!("({})", print_operand(ptr, f, types)),
                Callee::Dyn { vtable, slot } => {
                    format!("vtable[{}]({})", slot, print_operand(vtable, f, types))
                }
                Callee::Closure { code } => {
                    format!("closure({})", print_operand(code, f, types))
                }
            };
            let parts: Vec<String> = args.iter().map(|o| print_operand(o, f, types)).collect();
            format!(
                "call {}({}) -> {}",
                name,
                parts.join(", "),
                ty_name(types, *ret)
            )
        }
        Rvalue::Asm {
            options: _options,
            template,
            args,
            outputs: _,
        } => format!("asm!(\"{}\", {} args)", template, args.len()),
        Rvalue::EnumTag { place, .. } => format!("tag({})", print_place(place, f, types)),
        Rvalue::EnumPayload {
            place,
            variant,
            index,
            ty,
            offset,
            ..
        } => format!(
            "payload({}, v{}, f{}) +{} -> {}",
            print_place(place, f, types),
            variant,
            index,
            offset,
            ty_name(types, *ty)
        ),
        // 2027-01-03 GL-11c R12：取 payload 字段共享引用
        Rvalue::EnumPayloadRef {
            place,
            variant,
            index,
            ty,
            offset,
            ret,
            ..
        } => format!(
            "payload_ref({}, v{}, f{}) +{} : {} -> {}",
            print_place(place, f, types),
            variant,
            index,
            offset,
            ty_name(types, *ty),
            ty_name(types, *ret)
        ),
    }
}

fn bin_name(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "add",
        BinOp::Sub => "sub",
        BinOp::Mul => "mul",
        BinOp::Div => "div",
        BinOp::Rem => "rem",
        BinOp::BitAnd => "bitand",
        BinOp::BitOr => "bitor",
        BinOp::BitXor => "bitxor",
        BinOp::Shl => "shl",
        BinOp::Shr => "shr",
        BinOp::Eq => "eq",
        BinOp::Ne => "ne",
        BinOp::Lt => "lt",
        BinOp::Le => "le",
        BinOp::Gt => "gt",
        BinOp::Ge => "ge",
        BinOp::CheckedAdd => "checked_add",
        BinOp::CheckedSub => "checked_sub",
        BinOp::CheckedMul => "checked_mul",
        BinOp::WrappingAdd => "wrapping_add",
        BinOp::WrappingSub => "wrapping_sub",
        BinOp::WrappingMul => "wrapping_mul",
    }
}

/// 类型名：**从类型表查**，不猜。
pub fn ty_name(types: &TypeTable, id: TyId) -> String {
    use l_types::TyData;
    match types.data(id) {
        TyData::Int { signed, bits } => {
            format!("{}{}", if *signed { 'i' } else { 'u' }, bits)
        }
        TyData::Float { bits } => format!("f{bits}"),
        TyData::Bool => "bool".to_string(),
        TyData::Char => "char".to_string(),
        TyData::Never => "!".to_string(),
        TyData::Str => "str".to_string(),
        TyData::Format => "Format".to_string(),
        TyData::Unit => "()".to_string(),
        TyData::Ptr { mutable, inner } => format!(
            "*{}{}",
            if *mutable { "mut " } else { "const " },
            ty_name(types, *inner)
        ),
        TyData::Slice(elem) => format!("[{}]", ty_name(types, *elem)),
        TyData::Atomic { bits } => format!("Atomic{bits}"),
        TyData::String => "String".to_string(),
        TyData::Vec(elem) => format!("Vec<{}>", ty_name(types, *elem)),
        TyData::Box(elem) => format!("Box<{}>", ty_name(types, *elem)),
        TyData::HashMap { key, value } => format!(
            "HashMap<{}, {}>",
            ty_name(types, *key),
            ty_name(types, *value)
        ),
        TyData::UserPtr(elem) => format!("UserPtr<{}>", ty_name(types, *elem)),
        TyData::SpinLock(inner) => format!("SpinLock<{}>", ty_name(types, *inner)),
        TyData::Once(inner) => format!("Once<{}>", ty_name(types, *inner)),
        TyData::SpinGuard(inner) => format!("SpinGuard<{}>", ty_name(types, *inner)),
        TyData::UserSlice(elem) => format!("UserSlice<{}>", ty_name(types, *elem)),
        TyData::Volatile(inner) => format!("Volatile<{}>", ty_name(types, *inner)),
        TyData::Mmio(inner) => format!("Mmio<{}>", ty_name(types, *inner)),
        TyData::Shared(inner) => format!("Shared<{}>", ty_name(types, *inner)),
        TyData::Fn {
            params,
            ret,
            is_unsafe,
        } => format!(
            "{}fn({}) -> {}",
            if *is_unsafe { "unsafe " } else { "" },
            params
                .iter()
                .map(|t| ty_name(types, *t))
                .collect::<Vec<_>>()
                .join(", "),
            ty_name(types, *ret)
        ),
        TyData::Ref { mutable, inner } => format!(
            "&{}{}",
            if *mutable { "mut " } else { "" },
            ty_name(types, *inner)
        ),
        TyData::Array { elem, len } => format!("[{}; {len}]", ty_name(types, *elem)),
        TyData::Tuple(items) => {
            let parts: Vec<String> = items.iter().map(|t| ty_name(types, *t)).collect();
            // B2-R15：单元素元组类型 `(T,)`。
            if parts.len() == 1 {
                format!("({},)", parts[0])
            } else {
                format!("({})", parts.join(", "))
            }
        }
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| "<struct>".to_string()),
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| "<enum>".to_string()),
        TyData::Cap(inner) => format!("Cap<{}>", ty_name(types, *inner)),
        TyData::TraitObject { trait_id } => match types.trait_name(*trait_id) {
            Some(name) => format!("dyn {name}"),
            None => "dyn Trait".to_string(),
        },
        TyData::Closure { .. } => "closure".to_string(),
        TyData::DynFnObject { params, ret } => format!(
            "dyn Fn({}) -> {}",
            params
                .iter()
                .map(|p| ty_name(types, *p))
                .collect::<Vec<_>>()
                .join(", "),
            ty_name(types, *ret)
        ),
    }
}
