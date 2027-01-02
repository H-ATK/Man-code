//! MIR 死代码消除（规划 §8.2b）。
//!
//! **语义保持**是硬约束：只删"没有可观察行为"的计算。
//!
//! 做什么：
//!
//! 1. **不可达块**：从入口按终结符走一遍，走不到的块清空语句、终结符换成 `Unreachable`。
//! 2. **死赋值**：写入一个"从没被读过"的裸局部，且右值是纯计算 → 删掉这条 `Assign`。
//!    迭代到不动点（删掉一条可能让另一条也没人读）。
//!
//! 不做什么：
//!
//! - **不删局部本身**（`locals` 表与 `StorageLive/Dead` 不动）：重编号会牵动所有 place，
//!   codegen 里那点 `alloca` 交给 LLVM 清掉。这里只保证"不产生可观察行为"。
//! - **不删 `Drop`/`StorageDead`**：v1 还没有析构，但配对关系照样保留（验证器会查）。
//! - **不删调用、`asm!`、经指针的读**：调用可能有副作用；经 `*p` 的读可能是 MMIO/volatile。
//!   宁可少删，也不许把副作用删掉（§8.2b「不允许为了少几条 IR 删掉副作用」）。
//!
//! 注意：这是 **Man MIR 的清理**，不等于 LLVM 的 DCE；LLVM 之后还会做更深的优化。

use crate::mir::{Mir, MirFn, Operand, Place, Projection, Rvalue, Statement, Terminator};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DceStats {
    pub removed_assigns: usize,
    pub removed_blocks: usize,
}

/// 对整个程序做 DCE（每个函数独立）。
pub fn dce(mir: &mut Mir) -> DceStats {
    dce_track(mir).0
}

/// B3-R6（GAP-25）：同 [`dce`]，另返回**真正被改动的函数下标**（`mir.fns` 下标；含未改动/声明项的下标
/// 不出现）。DCE 后复验（`l_mir::verify_after_dce`）据此只重跑改动函数的逐函数检查；跨函数检查仍全量。
pub fn dce_track(mir: &mut Mir) -> (DceStats, Vec<usize>) {
    let mut total = DceStats::default();
    let mut changed = Vec::new();
    for (i, f) in mir.fns.iter_mut().enumerate() {
        if f.is_decl {
            continue;
        }
        let stats = dce_fn(f);
        if stats.removed_assigns > 0 || stats.removed_blocks > 0 {
            changed.push(i);
        }
        total.removed_assigns += stats.removed_assigns;
        total.removed_blocks += stats.removed_blocks;
    }
    (total, changed)
}

fn dce_fn(f: &mut MirFn) -> DceStats {
    let mut stats = DceStats::default();

    // ---- 1. 不可达块 ----
    let reachable = reachable_blocks(f);
    for (i, block) in f.blocks.iter_mut().enumerate() {
        if reachable.get(i).copied().unwrap_or(0) != 0 {
            continue;
        }
        if !block.stmts.is_empty() || !matches!(block.terminator, Terminator::Unreachable) {
            stats.removed_blocks += 1;
        }
        block.stmts.clear();
        if let Some(spans) = f.stmt_spans.get_mut(i) {
            spans.clear();
        }
        block.terminator = Terminator::Unreachable;
    }

    // ---- 2. 死赋值（迭代到不动点）----
    loop {
        let read = read_locals(f, &reachable);
        let mut removed = 0;
        for bi in 0..f.blocks.len() {
            let block = &mut f.blocks[bi];
            if !block.stmts.iter().any(|s| is_dead_assign(s, &read)) {
                continue;
            }
            let old = std::mem::take(&mut block.stmts);
            // 语句位置与语句一一对应：删语句必须同步删位置，
            // 否则行表会把下一条语句指到上一行（静默错调试信息）。
            let old_spans = f
                .stmt_spans
                .get_mut(bi)
                .map(std::mem::take)
                .unwrap_or_default();
            let mut new_spans = Vec::with_capacity(old.len());
            for (idx, stmt) in old.into_iter().enumerate() {
                if is_dead_assign(&stmt, &read) {
                    removed += 1;
                } else {
                    block.stmts.push(stmt);
                    if let Some(span) = old_spans.get(idx) {
                        new_spans.push(*span);
                    }
                }
            }
            if let Some(spans) = f.stmt_spans.get_mut(bi) {
                *spans = new_spans;
            }
        }
        stats.removed_assigns += removed;
        if removed == 0 {
            break;
        }
    }

    stats
}

/// B3-R15（GAP-25）：`HashSet<u32>` → 按 id 下标的 `Vec<u8>` 标记数组（0/1）。
/// readall 40k 的 main 有 ~100 万条赋值、每条约 5–8 次「读标记」：旧 `HashSet`（SipHash）插入 ≈ 700 万次
/// → DCE 322ms；数组写 O(1)（`mark` 内联；越界 id 忽略——verify 早已报畸形 MIR）。`reachable` 同理。
type Flags = Vec<u8>;

#[inline]
fn mark(flags: &mut [u8], id: u32) {
    if let Some(slot) = flags.get_mut(id as usize) {
        *slot = 1;
    }
}

#[inline]
fn marked(flags: &[u8], id: u32) -> bool {
    flags.get(id as usize).is_some_and(|v| *v != 0)
}

/// 从入口块出发能走到的块集合（`seen[bi] != 0`）。
fn reachable_blocks(f: &MirFn) -> Flags {
    let n = f.blocks.len();
    let mut seen = vec![0u8; n];
    let mut stack = vec![0u32];
    while let Some(b) = stack.pop() {
        let bi = b as usize;
        if bi >= n || seen[bi] != 0 {
            continue;
        }
        seen[bi] = 1;
        match &f.blocks[bi].terminator {
            Terminator::Goto { target } => stack.push(target.0),
            Terminator::SwitchInt {
                targets, otherwise, ..
            } => {
                stack.push(otherwise.0);
                for (_, t) in targets {
                    stack.push(t.0);
                }
            }
            Terminator::Return { .. } | Terminator::Unreachable => {}
        }
    }
    seen
}

/// 被**读过**的局部（写不算读；但带投影的 place 要读基址与下标）。`read[local] != 0` 表示读过。
fn read_locals(f: &MirFn, reachable: &[u8]) -> Flags {
    let mut read = vec![0u8; f.locals.len()];
    for (i, block) in f.blocks.iter().enumerate() {
        if reachable.get(i).copied().unwrap_or(0) == 0 {
            continue;
        }
        for stmt in &block.stmts {
            match stmt {
                Statement::Assign { place, value } => {
                    mark_place_write(place, &mut read);
                    mark_rvalue(value, &mut read);
                }
                Statement::Asm { args, outputs, .. } => {
                    for (_, op) in args {
                        mark_operand(op, &mut read);
                    }
                    for (_, p) in outputs {
                        mark_place_write(p, &mut read);
                    }
                }
                // `StorageLive/Dead` 不是读：只写不读的局部照样要能删
                Statement::Panic | Statement::StorageLive(_) | Statement::StorageDead(_) => {}
                // GL-04a：Drop 是副作用，且要读 place（基址/字段）；绝不能被 DCE 当死代码删
                Statement::Drop { place } => mark_place_read(place, &mut read),
            }
        }
        match &block.terminator {
            Terminator::SwitchInt { discriminant, .. } => mark_operand(discriminant, &mut read),
            Terminator::Return { value } => {
                if let Some(op) = value {
                    mark_operand(op, &mut read);
                }
            }
            Terminator::Goto { .. } | Terminator::Unreachable => {}
        }
    }
    read
}

fn mark_place_read(place: &Place, read: &mut [u8]) {
    // 作为**操作数/右值**出现的 place：基址一定被读（`copy p` 就是读 p）
    mark(read, place.local.0);
    mark_index_locals(place, read);
}

fn mark_place_write(place: &Place, read: &mut [u8]) {
    // 作为**赋值目标**：裸局部只是写；带投影的写要读基址（`p.x = v` 得先有 p 的地址）
    if !place.projections.is_empty() {
        mark(read, place.local.0);
    }
    mark_index_locals(place, read);
}

/// `p[i]` 里的下标 `i` 是读。
fn mark_index_locals(place: &Place, read: &mut [u8]) {
    for proj in &place.projections {
        if let Projection::Index { index, .. } = proj {
            mark(read, index.0);
        }
    }
}

fn mark_operand(op: &Operand, read: &mut [u8]) {
    match op {
        Operand::Copy(place) | Operand::Move(place) => mark_place_read(place, read),
        Operand::Constant(_) => {}
    }
}

fn mark_rvalue(value: &Rvalue, read: &mut [u8]) {
    match value {
        Rvalue::Use(p) => mark_place_read(p, read),
        Rvalue::EnumTag { place, .. } => mark_place_read(place, read),
        Rvalue::EnumPayload { place, .. } => mark_place_read(place, read),
        Rvalue::EnumPayloadRef { place, .. } => mark_place_read(place, read),
        Rvalue::Ref { place, .. } => mark_place_read(place, read),
        Rvalue::BoxNew { value, .. } | Rvalue::BoxTryNew { value, .. } => mark_operand(value, read),
        Rvalue::BoxTake { value, .. } => mark_operand(value, read),
        // GL-04c M1：隐藏布局构造（读 payload 若有）
        Rvalue::MakeHidden { payload, .. } => {
            if let Some(v) = payload {
                mark_operand(v, read);
            }
        }
        // GL-04c M1：spin_lock 读 ptr 操作数（有副作用，不纯）
        Rvalue::SpinAcquire { ptr, .. } => mark_operand(ptr, read),
        Rvalue::CallOnce { once, .. } => mark_operand(once, read),
        Rvalue::OnceGet { once, .. } => mark_operand(once, read),
        // GAP-07 R27：用户地址句柄构造/取地址/切片构造（纯地址转换）
        Rvalue::UserPtrFrom { addr, .. } => mark_operand(addr, read),
        Rvalue::UserPtrAddr { ptr, .. } => mark_operand(ptr, read),
        Rvalue::UserSliceAddr { slice, .. } => mark_operand(slice, read),
        Rvalue::UserSliceFrom { addr, len, .. } => {
            mark_operand(addr, read);
            mark_operand(len, read);
        }
        // GAP-07 R28：显式用户内存拷贝（读两个切片操作数）
        Rvalue::UserCopyIn { dst, src, .. } | Rvalue::UserCopyOut { dst, src, .. } => {
            mark_operand(dst, read);
            mark_operand(src, read);
        }
        // GAP-07 新一批 R2：checked 单元素用户内存读/写（读三个操作数）
        Rvalue::UserReadChecked {
            slice,
            index,
            out: out_op,
            ..
        } => {
            mark_operand(slice, read);
            mark_operand(index, read);
            mark_operand(out_op, read);
        }
        Rvalue::UserWriteChecked {
            slice,
            index,
            value,
            ..
        } => {
            mark_operand(slice, read);
            mark_operand(index, read);
            mark_operand(value, read);
        }
        // GAP-07 新一批 R14：字节级批量 checked 读/写（读四个操作数）
        Rvalue::UserReadBytesChecked {
            slice,
            offset,
            len,
            buf,
            ..
        }
        | Rvalue::UserWriteBytesChecked {
            slice,
            offset,
            len,
            buf,
            ..
        } => {
            mark_operand(slice, read);
            mark_operand(offset, read);
            mark_operand(len, read);
            mark_operand(buf, read);
        }
        // GAP-07 R29：范围算术校验（只读地址句柄操作数）
        Rvalue::UserPtrInRange { ptr, .. } => mark_operand(ptr, read),
        Rvalue::UserSliceInRange { slice, .. } => mark_operand(slice, read),
        Rvalue::Const(_) | Rvalue::GlobalAddr { .. } | Rvalue::Repeat { .. } | Rvalue::NullPtr => {}
        Rvalue::Binary { lhs, rhs, .. }
        | Rvalue::BinaryUnchecked { lhs, rhs, .. }
        | Rvalue::OverflowFlag { lhs, rhs, .. } => {
            mark_operand(lhs, read);
            mark_operand(rhs, read);
        }
        Rvalue::EnumEq { a, b, .. } => {
            mark_operand(a, read);
            mark_operand(b, read);
        }
        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => mark_operand(operand, read),
        Rvalue::PtrOffset { base, index, .. } => {
            mark_operand(base, read);
            mark_operand(index, read);
        }
        Rvalue::Aggregate { fields, .. } => {
            for f in fields {
                mark_operand(f, read);
            }
        }
        Rvalue::Call { callee, args, .. } => {
            // L9a：间接调用的 callee 指针也算"读"——否则存函数指针的 let 会被当死赋值删掉
            if let crate::mir::Callee::Indirect { ptr } = callee {
                mark_operand(ptr, read);
            }
            for a in args {
                mark_operand(a, read);
            }
        }
        Rvalue::AtomicLoad { ptr, .. } => mark_operand(ptr, read),
        Rvalue::AtomicStore { ptr, value, .. } => {
            mark_operand(ptr, read);
            mark_operand(value, read);
        }
        Rvalue::AtomicRmw { ptr, value, .. } => {
            mark_operand(ptr, read);
            mark_operand(value, read);
        }
        Rvalue::AtomicCmpxchg {
            ptr, expected, new, ..
        } => {
            mark_operand(ptr, read);
            mark_operand(expected, read);
            mark_operand(new, read);
        }
        Rvalue::StrLit { .. }
        | Rvalue::StringNew { .. }
        | Rvalue::VecNew { .. }
        | Rvalue::HashMapNew { .. } => {}
        Rvalue::Format { parts, .. }
        | Rvalue::Print { parts, .. }
        | Rvalue::Kprint { parts, .. } => {
            for p in parts {
                match p {
                    crate::mir::FormatPart::Lit { .. } => {}
                    crate::mir::FormatPart::Int { value, .. }
                    | crate::mir::FormatPart::Float { value, .. }
                    | crate::mir::FormatPart::Bool { value, .. }
                    | crate::mir::FormatPart::Str { value, .. }
                    | crate::mir::FormatPart::String { value, .. }
                    | crate::mir::FormatPart::Char { value, .. } => mark_operand(value, read),
                }
            }
        }
        Rvalue::FormatInto { buf, parts, .. } => {
            mark_operand(buf, read);
            for p in parts {
                match p {
                    crate::mir::FormatPart::Lit { .. } => {}
                    crate::mir::FormatPart::Int { value, .. }
                    | crate::mir::FormatPart::Float { value, .. }
                    | crate::mir::FormatPart::Bool { value, .. }
                    | crate::mir::FormatPart::Str { value, .. }
                    | crate::mir::FormatPart::String { value, .. }
                    | crate::mir::FormatPart::Char { value, .. } => mark_operand(value, read),
                }
            }
        }
        Rvalue::FnAddr { .. } => {}
        Rvalue::Fence { .. } => {}
        // B5-R21（GAP-07 缺陷修复）：`volatile_read` 是**读** place——旧实现误用 `mark_place_write`，
        // 对**裸局部**（`let vv: Volatile<u32> = volatile_new(7u32); volatile_read(vv)`）不标读 →
        // DCE 把 `vv = volatile_new(7)` 的初值赋值删掉 → 读到未初始化/0。带投影（`*p`/`p.x`）因
        // `mark_place_write` 对非空投影会标基址读而幸免；这里必须按读标记（基址 + 下标局部）。
        Rvalue::VolatileRead { place, .. } => mark_place_read(place, read),
        Rvalue::VolatileWrite { place, value, .. } => {
            mark_place_write(place, read);
            mark_operand(value, read);
        }
        Rvalue::Transparent { value, .. } => mark_operand(value, read),
        Rvalue::CapFromRaw { addr, .. } => mark_operand(addr, read),
        Rvalue::CapMmioRead { cap, index, .. } => {
            mark_operand(cap, read);
            mark_operand(index, read);
        }
        Rvalue::CapMmioWrite {
            cap, index, value, ..
        } => {
            mark_operand(cap, read);
            mark_operand(index, read);
            mark_operand(value, read);
        }
        Rvalue::CapDerive {
            parent,
            read: r,
            write: w,
            off,
            len,
            ..
        } => {
            mark_operand(parent, read);
            mark_operand(r, read);
            mark_operand(w, read);
            mark_operand(off, read);
            mark_operand(len, read);
        }
        Rvalue::CapRevoke { cap, .. } | Rvalue::CapValid { cap, .. } => mark_operand(cap, read),
        Rvalue::StrToOwned { s, .. } | Rvalue::StrTryToOwned { s, .. } => mark_operand(s, read),
        Rvalue::StringFromUtf8 { bytes, .. } => mark_operand(bytes, read),
        Rvalue::StringLen { value, .. }
        | Rvalue::StringCapacity { value, .. }
        | Rvalue::StringFree { value, .. } => mark_operand(value, read),
        Rvalue::StrFromString { string, .. } => mark_operand(string, read),
        Rvalue::StringPushStr { string, s, .. } => {
            mark_place_write(string, read);
            mark_operand(s, read);
        }
        Rvalue::StringTryPushStr { string, s, .. } => {
            mark_place_write(string, read);
            mark_operand(s, read);
        }
        Rvalue::StringTryWithCapacity { n, .. } => mark_operand(n, read),
        Rvalue::StringWithCapacity { n, .. } => mark_operand(n, read),
        Rvalue::StringReserve {
            string, additional, ..
        }
        | Rvalue::StringTryReserve {
            string, additional, ..
        } => {
            mark_place_write(string, read);
            mark_operand(additional, read);
        }
        Rvalue::StringClear { string, .. } | Rvalue::StringShrinkToFit { string, .. } => {
            mark_place_write(string, read)
        }
        Rvalue::StringPushChar { string, ch, .. } => {
            mark_place_write(string, read);
            mark_operand(ch, read);
        }
        Rvalue::StringTryPushChar { string, ch, .. } => {
            mark_place_write(string, read);
            mark_operand(ch, read);
        }
        Rvalue::StringTruncate {
            string, new_len, ..
        } => {
            mark_place_write(string, read);
            mark_operand(new_len, read);
        }
        Rvalue::StringTryTruncate {
            string, new_len, ..
        } => {
            mark_place_write(string, read);
            mark_operand(new_len, read);
        }
        Rvalue::StringPop { string, .. } => mark_place_write(string, read),
        Rvalue::StringRemove { string, index, .. } => {
            mark_place_write(string, read);
            mark_operand(index, read);
        }
        Rvalue::StringInsert {
            string, index, ch, ..
        } => {
            mark_place_write(string, read);
            mark_operand(index, read);
            mark_operand(ch, read);
        }
        Rvalue::AssertSeq { a, b, msg, .. } => {
            mark_operand(a, read);
            mark_operand(b, read);
            if let Some(m) = msg {
                mark_operand(m, read);
            }
        }
        Rvalue::StrEq { a, b, .. }
        | Rvalue::StrCmp { a, b, .. }
        | Rvalue::StrPred { a, b, .. }
        | Rvalue::StrFind { a, b, .. }
        | Rvalue::StrRfind { a, b, .. } => {
            mark_operand(a, read);
            mark_operand(b, read);
        }
        Rvalue::StrTrim { s, .. } => mark_operand(s, read),
        Rvalue::StrTrimStart { s, .. } | Rvalue::StrTrimEnd { s, .. } => mark_operand(s, read),
        Rvalue::StrIsCharBoundary { s, index, .. } => {
            mark_operand(s, read);
            mark_operand(index, read);
        }
        Rvalue::StrGet { s, start, end, .. } => {
            mark_operand(s, read);
            mark_operand(start, read);
            mark_operand(end, read);
        }
        Rvalue::StrFromUtf8 { bytes, .. } => mark_operand(bytes, read),
        Rvalue::StrReplace { s, from, to, .. } => {
            mark_operand(s, read);
            mark_operand(from, read);
            mark_operand(to, read);
        }
        Rvalue::StrReverse { s, .. } => mark_operand(s, read),
        Rvalue::StringEq { a, b, .. } => {
            mark_operand(a, read);
            mark_operand(b, read);
        }
        Rvalue::StringEqStr { string, s, .. } => {
            mark_operand(string, read);
            mark_operand(s, read);
        }
        Rvalue::VecLen { value, .. } | Rvalue::VecFree { value, .. } => mark_operand(value, read),
        Rvalue::MemReplace { place, value, .. } => {
            mark_place_write(place, read);
            mark_operand(value, read);
        }
        Rvalue::MemSwap { a, b, .. } => {
            mark_place_write(a, read);
            mark_place_write(b, read);
        }
        Rvalue::VecPush { vec, value, .. } => {
            mark_place_write(vec, read);
            mark_operand(value, read);
        }
        Rvalue::VecTryPush { vec, value, .. } => {
            mark_place_write(vec, read);
            mark_operand(value, read);
        }
        Rvalue::VecExtend { vec, src, .. } => {
            mark_place_write(vec, read);
            mark_operand(src, read);
        }
        Rvalue::VecGet { vec, index, .. } => {
            mark_place_write(vec, read);
            mark_operand(index, read);
        }
        Rvalue::HashMapInsert {
            map, key, value, ..
        } => {
            mark_place_write(map, read);
            mark_operand(key, read);
            mark_operand(value, read);
        }
        Rvalue::HashMapTryInsert {
            map, key, value, ..
        } => {
            mark_place_write(map, read);
            mark_operand(key, read);
            mark_operand(value, read);
        }
        Rvalue::HashMapGet { map, key, .. }
        | Rvalue::HashMapContains { map, key, .. }
        | Rvalue::HashMapRemove { map, key, .. } => {
            mark_place_write(map, read);
            mark_operand(key, read);
        }
        Rvalue::HashMapLen { map, .. } | Rvalue::HashMapClear { map, .. } => {
            mark_place_write(map, read)
        }
        Rvalue::HashMapWithCapacity { n, .. } => mark_operand(n, read),
        Rvalue::HashMapTryWithCapacity { n, .. } => mark_operand(n, read),
        Rvalue::HashMapCapacity { map, .. }
        | Rvalue::HashMapKeys { map, .. }
        | Rvalue::HashMapValues { map, .. }
        | Rvalue::HashMapEntries { map, .. } => mark_place_write(map, read),
        Rvalue::HashMapReserve {
            map, additional, ..
        } => {
            mark_place_write(map, read);
            mark_operand(additional, read);
        }
        Rvalue::HashMapGetOrInsert {
            map, key, default, ..
        } => {
            mark_place_write(map, read);
            mark_operand(key, read);
            mark_operand(default, read);
        }
        Rvalue::HashMapShrinkToFit { map, .. } => mark_place_write(map, read),
        Rvalue::HashMapTryReserve {
            map, additional, ..
        } => {
            mark_place_write(map, read);
            mark_operand(additional, read);
        }
        Rvalue::VecPop { vec, .. } => mark_place_write(vec, read),
        Rvalue::VecTake { vec, index, .. } => {
            mark_place_write(vec, read);
            mark_operand(index, read);
        }
        Rvalue::VecAlive { vec, index, .. } => {
            mark_place_read(vec, read);
            mark_operand(index, read);
        }
        Rvalue::VecCompact { vec, .. } => mark_place_write(vec, read),
        Rvalue::VecSet {
            vec, index, value, ..
        } => {
            mark_place_write(vec, read);
            mark_operand(index, read);
            mark_operand(value, read);
        }
        Rvalue::VecClear { vec, .. } => mark_place_write(vec, read),
        Rvalue::VecInsert {
            vec, index, value, ..
        } => {
            mark_place_write(vec, read);
            mark_operand(index, read);
            mark_operand(value, read);
        }
        Rvalue::VecRemove { vec, index, .. } => {
            mark_place_write(vec, read);
            mark_operand(index, read);
        }
        Rvalue::VecReverse { vec, .. } => mark_place_write(vec, read),
        Rvalue::VecTruncate { vec, new_len, .. } => {
            mark_place_write(vec, read);
            mark_operand(new_len, read);
        }
        Rvalue::VecDrain {
            vec, start, end, ..
        } => {
            mark_place_write(vec, read);
            mark_operand(start, read);
            mark_operand(end, read);
        }
        Rvalue::VecSwapRemove { vec, index, .. } => {
            mark_place_write(vec, read);
            mark_operand(index, read);
        }
        Rvalue::VecRetain { vec, pred, .. } => {
            mark_place_write(vec, read);
            mark_operand(pred, read);
        }
        Rvalue::VecSort { vec, .. } => mark_place_write(vec, read),
        Rvalue::VecContains { vec, value, .. }
        | Rvalue::VecPosition { vec, value, .. }
        | Rvalue::VecBinarySearch { vec, value, .. } => {
            mark_place_read(vec, read);
            mark_operand(value, read);
        }
        Rvalue::VecCapacity { value, .. } => mark_operand(value, read),
        Rvalue::VecReserve {
            vec, additional, ..
        }
        | Rvalue::VecTryReserve {
            vec, additional, ..
        } => {
            mark_place_write(vec, read);
            mark_operand(additional, read);
        }
        Rvalue::VecShrinkToFit { vec, .. } => mark_place_write(vec, read),
        Rvalue::VecWithCapacity { n, .. } => mark_operand(n, read),
        Rvalue::VecTryWithCapacity { n, .. } => mark_operand(n, read),
        // 第 243 轮：切片是**读**基（`Vec`/数组/切片）；此前误标成写→裸局部数组字面量
        // 会被 DCE 当成死赋值删掉（`a[1..3]` 读到未初始化栈）。
        Rvalue::VecSlice {
            vec, start, end, ..
        } => {
            mark_place_read(vec, read);
            mark_operand(start, read);
            mark_operand(end, read);
        }
        Rvalue::Alloc { size, .. } => mark_operand(size, read),
        Rvalue::AllocZeroed { size, .. } => mark_operand(size, read),
        Rvalue::Free { ptr, .. } => mark_operand(ptr, read),
        Rvalue::Asm { args, outputs, .. } => {
            for (_, a) in args {
                mark_operand(a, read);
            }
            for (_, p) in outputs {
                mark_place_write(p, read);
            }
        }
    }
}

/// 这条语句是不是"写进没人读的局部"的死赋值。
fn is_dead_assign(stmt: &Statement, read: &[u8]) -> bool {
    let Statement::Assign { place, value } = stmt else {
        return false;
    };
    // 只有"裸局部"才可能是死的：带投影的写会碰内存，不能删
    if !place.projections.is_empty() {
        return false;
    }
    if marked(read, place.local.0) {
        return false;
    }
    is_pure(value)
}

/// 纯计算？**保守**：拿不准就返回 false（宁可留着）。
fn is_pure(value: &Rvalue) -> bool {
    match value {
        // 调用一律当有副作用：不能只看签名猜 pure
        Rvalue::Call { .. } => false,
        Rvalue::Asm { .. } => false,
        // GL-11c R25：`box_new` 分配堆内存（副作用）——不可当纯计算删掉
        Rvalue::BoxNew { .. } | Rvalue::BoxTryNew { .. } => false,
        // GL-11c R26：`box_take` 读堆并 free（副作用 + 可能 MMIO）——不可当纯计算
        Rvalue::BoxTake { .. } => false,
        // GL-04c M1：隐藏布局构造（payload 纯则纯；Once 全零纯）
        Rvalue::MakeHidden { payload, .. } => match payload {
            Some(v) => operand_is_pure(v),
            None => true,
        },
        // GL-04c M1：spin_lock 是原子读改写（自旋），不可当纯计算删掉
        Rvalue::SpinAcquire { .. } => false,
        Rvalue::CallOnce { .. } => false,
        Rvalue::OnceGet { .. } => false,
        // GAP-07 R27：地址转换/切片句柄构造无副作用
        Rvalue::UserPtrFrom { addr, .. } => operand_is_pure(addr),
        Rvalue::UserPtrAddr { ptr, .. } => operand_is_pure(ptr),
        Rvalue::UserSliceAddr { slice, .. } => operand_is_pure(slice),
        Rvalue::UserSliceFrom { addr, len, .. } => operand_is_pure(addr) && operand_is_pure(len),
        // GAP-07 R28：用户内存拷贝写内存且可能触发用户地址故障——不可当纯计算
        Rvalue::UserCopyIn { .. } | Rvalue::UserCopyOut { .. } => false,
        // GAP-07 新一批 R2：checked 单元素读/写访问用户内存（可能触发故障）——不可当纯计算
        Rvalue::UserReadChecked { .. } | Rvalue::UserWriteChecked { .. } => false,
        // GAP-07 新一批 R14：字节级批量读写访问用户内存（可能触发故障）——不可当纯计算
        Rvalue::UserReadBytesChecked { .. } | Rvalue::UserWriteBytesChecked { .. } => false,
        // GAP-07 R29：范围算术校验不访问内存、无副作用
        Rvalue::UserPtrInRange { ptr, .. } => operand_is_pure(ptr),
        Rvalue::UserSliceInRange { slice, .. } => operand_is_pure(slice),
        // 经指针的读可能是 MMIO/volatile
        Rvalue::Use(p) => place_is_pure(p),
        Rvalue::EnumTag { place, .. } | Rvalue::EnumPayload { place, .. } => place_is_pure(place),
        // 2027-01-03 GL-11c R12：取 payload 字段共享引用——只读地址，不搬载荷；纯性同读 place
        Rvalue::EnumPayloadRef { place, .. } => place_is_pure(place),
        // 取地址不读内存
        Rvalue::Ref { .. } => true,
        Rvalue::Const(_) | Rvalue::GlobalAddr { .. } | Rvalue::Repeat { .. } | Rvalue::NullPtr => {
            true
        }
        Rvalue::Binary { lhs, rhs, .. }
        | Rvalue::BinaryUnchecked { lhs, rhs, .. }
        | Rvalue::OverflowFlag { lhs, rhs, .. } => operand_is_pure(lhs) && operand_is_pure(rhs),
        Rvalue::EnumEq { a, b, .. } => operand_is_pure(a) && operand_is_pure(b),
        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => operand_is_pure(operand),
        Rvalue::PtrOffset { base, index, .. } => operand_is_pure(base) && operand_is_pure(index),
        Rvalue::Aggregate { fields, .. } => fields.iter().all(operand_is_pure),
        // 原子操作有副作用/可见性语义：永不当作纯计算删掉
        Rvalue::AtomicLoad { .. }
        | Rvalue::AtomicStore { .. }
        | Rvalue::AtomicRmw { .. }
        | Rvalue::AtomicCmpxchg { .. }
        | Rvalue::Alloc { .. }
        | Rvalue::AllocZeroed { .. }
        | Rvalue::Free { .. } => false,
        Rvalue::StrLit { .. } | Rvalue::StringNew { .. } | Rvalue::VecNew { .. } => true,
        Rvalue::HashMapNew { .. } => true,
        Rvalue::Format { .. } => true,
        Rvalue::Print { .. } => false,
        // 写调用方的缓冲区：有副作用，永不删
        Rvalue::FormatInto { .. } => false,
        // 写 UART：有副作用，永不删
        Rvalue::Kprint { .. } => false,
        Rvalue::FnAddr { .. } => true,
        Rvalue::Fence { .. } => false,
        // volatile 访问是硬件 I/O，永远不纯
        Rvalue::VolatileRead { .. } | Rvalue::VolatileWrite { .. } => false,
        Rvalue::Transparent { value, .. } => operand_is_pure(value),
        Rvalue::CapFromRaw { .. } => false,
        Rvalue::CapMmioRead { .. } | Rvalue::CapMmioWrite { .. } => false,
        // OQ-U-10（R34）：Cap 生命周期有副作用（改状态表/可能 panic）——永不当纯值删
        Rvalue::CapDerive { .. } | Rvalue::CapRevoke { .. } | Rvalue::CapValid { .. } => false,
        Rvalue::StrToOwned { .. }
        | Rvalue::StrTryToOwned { .. }
        | Rvalue::StringFromUtf8 { .. } => false,
        Rvalue::StringLen { value, .. } | Rvalue::StringCapacity { value, .. } => {
            operand_is_pure(value)
        }
        Rvalue::StrFromString { string, .. } => operand_is_pure(string),
        Rvalue::StringFree { .. } => false,
        Rvalue::StringPushStr { .. }
        | Rvalue::StringTryPushStr { .. }
        | Rvalue::StringTryWithCapacity { .. }
        | Rvalue::StringWithCapacity { .. }
        | Rvalue::StringReserve { .. }
        | Rvalue::StringTryReserve { .. }
        | Rvalue::StringClear { .. }
        | Rvalue::StringShrinkToFit { .. }
        | Rvalue::StringPushChar { .. }
        | Rvalue::StringTryPushChar { .. }
        | Rvalue::StringTruncate { .. }
        | Rvalue::StringTryTruncate { .. }
        | Rvalue::StringPop { .. }
        | Rvalue::StringRemove { .. }
        | Rvalue::StringInsert { .. } => false,
        Rvalue::StrEq { a, b, .. }
        | Rvalue::StrCmp { a, b, .. }
        | Rvalue::StrPred { a, b, .. }
        | Rvalue::StrFind { a, b, .. }
        | Rvalue::StrRfind { a, b, .. } => operand_is_pure(a) && operand_is_pure(b),
        Rvalue::StrTrim { s, .. } => operand_is_pure(s),
        Rvalue::StrTrimStart { s, .. } | Rvalue::StrTrimEnd { s, .. } => operand_is_pure(s),
        Rvalue::StrIsCharBoundary { s, index, .. } => operand_is_pure(s) && operand_is_pure(index),
        Rvalue::StrGet { s, start, end, .. } => {
            operand_is_pure(s) && operand_is_pure(start) && operand_is_pure(end)
        }
        Rvalue::StrFromUtf8 { bytes, .. } => operand_is_pure(bytes),
        Rvalue::StrReplace { s, from, to, .. } => {
            operand_is_pure(s) && operand_is_pure(from) && operand_is_pure(to)
        }
        Rvalue::StrReverse { s, .. } => operand_is_pure(s),
        Rvalue::StringEq { a, b, .. } => operand_is_pure(a) && operand_is_pure(b),
        Rvalue::StringEqStr { string, s, .. } => operand_is_pure(string) && operand_is_pure(s),
        Rvalue::VecLen { value, .. } => operand_is_pure(value),
        Rvalue::VecFree { .. } => false,
        Rvalue::MemReplace { .. } | Rvalue::MemSwap { .. } => false,
        Rvalue::VecPush { .. } | Rvalue::VecGet { .. } | Rvalue::VecExtend { .. } => false,
        Rvalue::VecTryPush { .. } => false,
        // GL-11c R36：HashMap 内建都有副作用/可能 panic/读写堆表——永不当作纯计算删掉
        Rvalue::HashMapInsert { .. }
        | Rvalue::HashMapTryInsert { .. }
        | Rvalue::HashMapGet { .. }
        | Rvalue::HashMapContains { .. }
        | Rvalue::HashMapRemove { .. }
        | Rvalue::HashMapLen { .. }
        | Rvalue::HashMapClear { .. }
        | Rvalue::HashMapWithCapacity { .. }
        | Rvalue::HashMapCapacity { .. }
        | Rvalue::HashMapReserve { .. }
        | Rvalue::HashMapKeys { .. }
        | Rvalue::HashMapValues { .. }
        | Rvalue::HashMapEntries { .. }
        | Rvalue::HashMapGetOrInsert { .. }
        | Rvalue::HashMapShrinkToFit { .. }
        | Rvalue::HashMapTryReserve { .. }
        | Rvalue::HashMapTryWithCapacity { .. } => false,
        Rvalue::VecPop { .. } | Rvalue::VecSet { .. } | Rvalue::VecClear { .. } => false,
        Rvalue::VecInsert { .. } | Rvalue::VecRemove { .. } => false,
        Rvalue::VecTake { .. } | Rvalue::VecAlive { .. } | Rvalue::VecCompact { .. } => false,
        Rvalue::VecReverse { .. } | Rvalue::VecDrain { .. } | Rvalue::VecTruncate { .. } => false,
        Rvalue::VecRetain { .. } | Rvalue::VecSwapRemove { .. } => false,
        Rvalue::VecSort { .. } => false,
        Rvalue::VecContains { value, .. }
        | Rvalue::VecPosition { value, .. }
        | Rvalue::VecBinarySearch { value, .. } => operand_is_pure(value),
        Rvalue::VecCapacity { value, .. } => operand_is_pure(value),
        Rvalue::VecReserve { .. }
        | Rvalue::VecTryReserve { .. }
        | Rvalue::VecShrinkToFit { .. } => false,
        Rvalue::VecWithCapacity { .. } => false,
        Rvalue::VecTryWithCapacity { .. } => false,
        Rvalue::VecSlice { .. } => false,
        Rvalue::AssertSeq { .. } => false,
    }
}

fn operand_is_pure(op: &Operand) -> bool {
    match op {
        Operand::Copy(p) | Operand::Move(p) => place_is_pure(p),
        Operand::Constant(_) => true,
    }
}

fn place_is_pure(place: &Place) -> bool {
    // 解引用读内存：可能是 MMIO/volatile，当不纯
    !place
        .projections
        .iter()
        .any(|p| matches!(p, Projection::Deref { .. }))
}
