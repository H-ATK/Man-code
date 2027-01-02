//! MIR 验证器。
//!
//! **不信任 builder**：降级器会错，所以要有独立的检查。
//! 检查项见 `docs/l2/mir-design.md` §7。
//!
//! 每条检查都有对应的负例测试（`tests/verify.rs`）。

use l_frontend::{codes, Diagnostic, Span};
use l_types::{Arch, TyData, TyId, TypeTable};
use std::rc::Rc;

use crate::mir::*;

pub fn verify(mir: &Mir, types: &TypeTable) -> Vec<Diagnostic> {
    verify_after_dce(mir, types, None)
}

/// B3-R6（GAP-25）：DCE 后的**局部复验**。
///
/// - `changed = None`：与 [`verify`] 相同——每个非声明函数都跑 `verify_fn`（verify1 / 独立调用）。
/// - `changed = Some(&[fn 下标])`：跨函数检查（调用图事实、ISR、`CriticalSection` 效果）**全量重算**
///   （DCE 可能删掉可达块里的调用/分配/CS 使用，会改变调用图事实），但 `verify_fn` **只对 changed 里的
///   函数重跑**——其余函数的 MIR 与 verify1 验证过的那份逐字节相同，类型/活跃性/验证结论不变。
///   调用方保证「未列出的函数已用同一份 MIR 跑过 `verify`」。
///
/// 这样「DCE 只动 panic handler 的不可达块」这类程序（readall 40k：`on_panic` 清 2 个不可达块）
/// 的第二遍验证不必再逐块跑 40k 块的 `verify_fn`。
pub fn verify_after_dce(
    mir: &Mir,
    types: &TypeTable,
    changed: Option<&[usize]>,
) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    // B3-R11（GAP-25）：**按需算跨函数事实**——7 项调用图事实各扫全模块一遍（readall 40k ≈13ms/项、
    // 合计 92ms；`critical_section_effects` 再 ≈115ms）：
    // - ISR 事实（ISR-3/4/7/8/9 + `check_isr_context`）只在程序里**有 `#[interrupt]` 函数**时需要；
    // - `CriticalSection` 效果（SYN-2）只在程序里**有含 `CriticalSection` 类型的局部/参数**时才可能报
    //   （`held` 只从 owned CS 参数/`is_token` 局部进入；没有这类局部 → `held` 恒空 → 无诊断）。
    // 两者都没有时（大量普通程序/库/readall）7 项事实与 CS 效果整段跳过；verify2 只剩改动函数的 verify_fn。
    let need_isr = mir.fns.iter().any(|f| f.is_interrupt.is_some());
    let need_cs = mir.fns.iter().any(|f| {
        f.locals
            .iter()
            .any(|l| types.contains_critical_section(l.ty))
    });
    // 23 章 ISR-3：分配检查要跨调用图（不动点），先整体算一次。（CS 效果也要它；无 ISR/CS 时不需要。）
    let alloc_uses = if need_cs || need_isr {
        alloc_usage(mir, types)
    } else {
        Vec::new()
    };
    // 23 章 ISR-4（第 151 轮）：ISR 调用图不得调到 `#[blocking]` 函数（可能阻塞/睡眠）。
    let blocking = if need_cs || need_isr {
        blocking_usage(mir)
    } else {
        Vec::new()
    };
    // 23 章 ISR-4/ISR-8（第 154 轮）：ISR 调用图内含间接调用（fn 指针/`dyn`/闭包）→ 拒绝。
    let indirect = if need_cs || need_isr {
        indirect_usage(mir, types)
    } else {
        Vec::new()
    };
    // 只在有 ISR 函数时需要：ISR-7（非原子 static mut）、ISR-9（任何可变静态状态）、ISR-8（CS 令牌）、
    // ISR-6（库函数/无函数体 extern 调用）。
    let (unsafe_statics, any_statics, cs_uses, unknown_external) = if need_isr {
        (
            isr_static_usage(mir, types, true, true),
            isr_static_usage(mir, types, false, false),
            critical_section_usage(mir),
            unknown_external_usage(mir),
        )
    } else {
        (Vec::new(), Vec::new(), Vec::new(), Vec::new())
    };
    // GL-04c M1（B14-R28；SL-5/OC-4）：ISR 调用图禁 `spin_lock`/`call_once`（blocking-effect）。
    let lock_once = if need_isr {
        lock_once_usage(mir)
    } else {
        Vec::new()
    };
    // 23 章 SYN-2（第 156 轮）：CriticalSection 临界区内禁止分配/阻塞/未知外部调用。
    if need_cs {
        critical_section_effects(mir, types, &alloc_uses, &blocking, &indirect, &mut diags);
    }
    // GL-04c M1（B14-R27；OC-2/OC-3）：`call_once` init 调用图效果（仅存在 CallOnce 站点时才算）。
    check_call_once_init_effects(mir, types, &mut diags);

    for (i, f) in mir.fns.iter().enumerate() {
        if f.is_decl {
            continue;
        }
        // B3-R6：`changed = Some(..)` 时只对改动函数重跑逐函数检查；跨函数/ISR 检查仍全量（见上）。
        if changed.is_none_or(|c| c.contains(&i)) {
            verify_fn(f, types, &mut diags);
        }
        if need_isr {
            check_isr_context(
                f,
                types,
                IsrFacts {
                    alloc_uses: alloc_uses.get(i).copied().unwrap_or(false),
                    unsafe_static: unsafe_statics.get(i).and_then(|x| x.as_deref()),
                    any_static: any_statics.get(i).and_then(|x| x.as_deref()),
                    blocking: blocking.get(i).and_then(|x| x.as_deref()),
                    critical_section: cs_uses.get(i).copied().unwrap_or(false),
                    indirect: indirect.get(i).and_then(|x| x.as_deref()),
                    unknown_external: unknown_external.get(i).and_then(|x| x.as_deref()),
                    lock_once: lock_once.get(i).and_then(|x| x.as_deref()),
                },
                &mut diags,
            );
        }
    }

    diags
}

/// 23 章（GL-04c）ISR 上下文规则里**能静态判定**的：
/// - ISR-6：返回类型只能是 `()` 或 `!`；
/// - ISR-1/ISR-2：签名不得含引用/切片（非 `'static` 引用不得进入 ISR）；
/// - ISR-3：调用图内不得分配（alloc/free/Drop）；
/// - ISR-4（第 151 轮）：调用图内不得调到 `#[blocking]` 函数（可能阻塞/睡眠）；
/// - ISR-7：调用图内不得访问**非原子** `static mut`（原子类型可以；只读 `static` 可以）；
/// - ISR-8（第 151 轮）：调用图内不得创建 `CriticalSection` 令牌（不嵌套同 CS；中断门入口已清 IF）；
/// - ISR-9：调用图若访问/修改**任何**可变静态状态（含 `AtomicU32/U64`），handler 必须带
///   `#[unsafe(reason = "...")]` 写明"谁保证不并发访问"（单核关中断/优先级/原子）；理由可审计。
///
/// 暂不检查：ISR-4 的可睡 `Mutex`/I/O 等待（需锁类型；`#[blocking]` 是当前可标注的前置）、
/// ISR-8 的优先级/锁序死锁图（需优先级模型与锁类型）。
/// 第 154 轮起：经函数指针/`dyn`/闭包的**间接调用**在 ISR 调用图内一律拒绝
/// （`E-ISR-INDIRECT`）——ISR-3/4/7/8/9 只追直接调用，间接调用会让它们全部失效。
/// 登记为 GAP-03 后续。
/// ISR 上下文静态事实（调用图分析结果；第 151 轮把参数收成结构体，避免 8 个散参）。
struct IsrFacts<'a> {
    alloc_uses: bool,
    unsafe_static: Option<&'a str>,
    any_static: Option<&'a str>,
    blocking: Option<&'a str>,
    critical_section: bool,
    /// 第 154 轮：调用图内第一个间接调用的形态（函数指针/`dyn`/闭包）。
    indirect: Option<&'a str>,
    /// 第 158 轮：调用图内第一个静态不可分析的外部调用（库函数/无函数体 extern 声明）。
    unknown_external: Option<&'a str>,
    /// GL-04c M1（B14-R28；SL-5/OC-4）：调用图内第一个 `spin_lock`/`call_once`（blocking-effect；ISR 禁）。
    lock_once: Option<&'a str>,
}

fn check_isr_context(
    f: &MirFn,
    types: &TypeTable,
    facts: IsrFacts<'_>,
    diags: &mut Vec<Diagnostic>,
) {
    if f.is_interrupt.is_none() {
        return;
    }
    // 23 章 ISR-5 / 12 §12.3.5-c（第 149 轮）：`#[interrupt]` 桩与保存集是 **x86 ABI**
    // （`pushq/iretq/fxsave`）；非 x86 目标（aarch64/riscv/thumb/wasm）以前会静默发出
    // x86 asm —— 语义接受、代码生成错。这里直接拒绝，等未来实现各目标自己的 ISR 保存集。
    if types.target().arch != Arch::X86 {
        diags.push(
            Diagnostic::error(
                codes::ISR_TARGET,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}` 目前只支持 x86 目标（x86_64/i386）；当前目标 {:?} 的 ISR 桩/保存集不是 x86 ABI（ISR-5，23 章）",
                    f.name,
                    types.target().arch
                ),
            )
            .with_help(
                "非 x86 目标（aarch64/riscv/thumb/wasm）的 ISR 保存集与 ABI 尚未实现；先在 x86_64（QEMU 实测）或 i386 上写 ISR",
            ),
        );
        return;
    }
    if !matches!(types.data(f.ret), TyData::Unit | TyData::Never) {
        diags.push(Diagnostic::error(
            codes::ISR_RET,
            f.span,
            format!(
                "`#[interrupt]` handler `{}` 只能返回 `()` 或 `!`：桩用 `iretq` 返回，返回值没有接收者（ISR-6，23 章）",
                f.name
            ),
        ));
    }

    let mut bad = Vec::new();
    for p in &f.params {
        let idx = p.0 as usize;
        if idx < f.locals.len() && type_contains_ref(types, f.locals[idx].ty, 0) {
            bad.push(format!("参数 `_{}`", p.0));
        }
    }
    if type_contains_ref(types, f.ret, 0) {
        bad.push("返回类型".to_string());
    }
    if !bad.is_empty() {
        diags.push(
            Diagnostic::error(
                codes::ISR_REF_SIGNATURE,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}` 的{}含引用/切片（ISR-1/ISR-2，23 章）",
                    f.name,
                    bad.join("、")
                ),
            )
            .with_help(
                "ISR 与主上下文共享的只能是 `'static` 状态；stub 只传异常帧指针，参数请写成 `*const/*mut`",
            ),
        );
    }

    if let Some(what) = facts.lock_once {
        diags.push(
            Diagnostic::error(
                codes::ISR_BLOCKING,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}`（或它调用的函数）调用 `{what}`（blocking-effect：spin_lock/call_once 可能自旋；SL-5/OC-4，23 章）",
                    f.name
                ),
            )
            .with_help(
                "ISR 不得拿 SpinLock / 调 call_once；共享用原子/Shared+CS；once_get 允许（M1 待 Option 实现）",
            ),
        );
    }
    if facts.alloc_uses {
        diags.push(
            Diagnostic::error(
                codes::ISR_ALLOC,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}`（或它调用的函数）会分配/释放内存（alloc/free/Drop）；ISR 里不能分配（ISR-3，23 章）",
                    f.name
                ),
            )
            .with_help("把分配移出 ISR：ISR 只做原子标志/队列投递，缓冲区由主上下文预分配"),
        );
    }

    if let Some(global) = facts.unsafe_static {
        diags.push(
            Diagnostic::error(
                codes::ISR_STATIC_MUT,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}`（或它调用的函数）访问了非原子 `static mut` `{global}`；ISR 与主上下文共享状态只能用原子类型（AtomicU32/U64）或 irqsave 临界区（ISR-7，23 章）",
                    f.name
                ),
            )
            .with_help(format!(
                "把 `{global}` 改成 `AtomicU32`/`AtomicU64` 并用 `atomic_load/store/fetch_add/cmpxchg`；只读数据用非 mut 的 `static`"
            )),
        );
    }

    // ISR-9：只要 ISR 调用图碰到任何可变静态状态（含 Atomic），handler 必须声明并发理由。
    // 注意 `#[unsafe(reason)]` 同时是 ISR-7 的显式豁免（理由里写清"单核关中断/优先级/原子"）。
    if let Some(global) = facts.any_static {
        if !f.unsafe_reason {
            diags.push(
                Diagnostic::error(
                    codes::ISR_REASON,
                    f.span,
                    format!(
                        "`#[interrupt]` handler `{}`（或它调用的函数）访问/修改了静态状态 `{global}`，但 handler 没有声明并发理由（ISR-9，23 章）",
                        f.name
                    ),
                )
                .with_help(
                    "在 handler 上写 `#[unsafe(reason = \"单核关中断 / 优先级屏蔽 / 原子操作（写明谁保证不并发）\")]`；理由可被 `lanc audit unsafe` 审计",
                ),
            );
        }
    }

    // 23 章 ISR-4（第 151 轮）：ISR 调用图不得调到 `#[blocking]` 函数（可能阻塞/睡眠）。
    if let Some(name) = facts.blocking {
        diags.push(
            Diagnostic::error(
                codes::ISR_BLOCKING,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}`（或它调用的函数）会调到 `#[blocking]` 函数 `{name}`；ISR 里不得阻塞/睡眠（ISR-4，23 章）",
                    f.name
                ),
            )
            .with_help(
                "把阻塞操作移到主上下文；ISR 里只做原子标志/队列投递；`#[blocking]` 标在可能等 I/O/等锁/睡眠的函数上",
            ),
        );
    }

    // 23 章 ISR-8（第 151 轮）：ISR 内不得嵌套 `CriticalSection`（中断门入口已清 IF，无需再关）。
    if facts.critical_section {
        diags.push(
            Diagnostic::error(
                codes::ISR_CS,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}`（或它调用的函数）在 ISR 上下文创建了 `CriticalSection` 令牌；ISR-8 禁止在 ISR 内嵌套 CS（中断门入口已清 IF，不需要再关）",
                    f.name
                ),
            )
            .with_help(
                "ISR 里不要用 `critical_section_enter()`；主上下文用令牌保护共享状态，ISR 侧用原子/`#[unsafe(reason)]` 写明约定",
            ),
        );
    }

    // 23 章 ISR-4/ISR-8（第 154 轮）：ISR 调用图内不得有间接调用（fn 指针/`dyn`/闭包）。
    // ISR-3/4/7/8/9 都是"只追 `Callee::Fn`"的静态检查；间接调用会让它们全部失效
    // （实测：ISR 经 fn 指针调分配函数/`#[blocking]` 函数曾 exit 0）。
    if let Some(kind) = facts.indirect {
        diags.push(
            Diagnostic::error(
                codes::ISR_INDIRECT,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}`（或它调用的函数）含经{kind}的间接调用；ISR-3/4/7/8/9 的静态检查只追直接调用，无法证明它不分配/不阻塞/不建令牌/不碰非原子 static（ISR-4/ISR-8，23 章）",
                    f.name
                ),
            )
            .with_help(
                "ISR 里改成直接调用（静态可解析）；需要回调/插件就把它放到主上下文，ISR 只做原子标志/队列投递",
            ),
        );
    }

    // 23 章 ISR-3/4/7/8/9（第 158 轮）：调用图内不得调到**静态不可分析的外部调用**
    // （库函数 `Callee::Lib` / 无函数体 `extern "C"` 声明）。
    // ISR-3/4/7/9 的调用图只追有函数体的 Man 函数；外部调用的实现不在可见范围，
    // 无法证明它不分配/不阻塞/不碰非原子 static（实测：ISR 直接/经 helper 调
    // `extern "C" fn ext_io()` 在第 158 轮前均 exit 0）。
    if let Some(target) = facts.unknown_external {
        diags.push(
            Diagnostic::error(
                codes::ISR_EXTERN,
                f.span,
                format!(
                    "`#[interrupt]` handler `{}`（或它调用的函数）调用了{target}；ISR-3/4/7/9 的静态检查只分析有函数体的 Man 函数，无法证明外部调用不分配/不阻塞/不碰非原子 static（ISR-4，23 章）",
                    f.name
                ),
            )
            .with_help(
                "把外部调用移到主上下文；ISR 里只调同文件有函数体的函数（静态可查）；确需硬件访问就写成内联 `asm!` 或直接操作原子变量",
            ),
        );
    }
}

/// 返回每个函数（含调用图）访问到的**第一个可变静态全局**名字。
///
/// `only_non_atomic=true`：只算非原子 `static mut`（ISR-7；`Volatile`/`Mmio` 不算同步原语，
/// 只读 `static` 放行）；`only_non_atomic=false`：任何可变全局，含 `AtomicU32/U64`（ISR-9）。
/// `honor_waiver=true`：带 `#[unsafe(reason = "...")]` 的函数跳过（ISR-7 的显式豁免）；
/// ISR-9 要看"全部实际访问"，所以传 `false`（由 handler 自己是否带理由来判定）。
fn isr_static_usage(
    mir: &Mir,
    types: &TypeTable,
    only_non_atomic: bool,
    honor_waiver: bool,
) -> Vec<Option<String>> {
    use crate::mir::{Callee, Rvalue, Statement};
    let n = mir.fns.len();
    let mut direct: Vec<Option<String>> = vec![None; n];
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    let is_global = |name: &str| -> bool {
        mir.globals.iter().any(|g| {
            g.name == name
                && g.mutable
                && (!only_non_atomic || !matches!(types.data(g.ty), TyData::Atomic { .. }))
        })
    };
    for (i, f) in mir.fns.iter().enumerate() {
        for block in &f.blocks {
            for stmt in &block.stmts {
                if let Statement::Assign { value, .. } = stmt {
                    match value {
                        Rvalue::GlobalAddr { name, .. } => {
                            // `#[unsafe(reason = "...")]` 的函数在 ISR-7 里视为**显式豁免**
                            // （理由可审计，`lanc audit unsafe` 会列出）；ISR-9 仍照常统计。
                            if direct[i].is_none()
                                && !(honor_waiver && f.unsafe_reason)
                                && is_global(name)
                            {
                                direct[i] = Some(name.clone());
                            }
                        }
                        Rvalue::Call {
                            callee: Callee::Fn(id),
                            ..
                        } => {
                            let c = id.0 as usize;
                            if c < n {
                                calls[i].push(c);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    // 不动点：谁（间接）调到访问静态状态的函数，谁就算访问了。
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if direct[i].is_some() {
                continue;
            }
            if let Some(c) = calls[i].iter().find(|c| direct[**c].is_some()) {
                direct[i] = direct[*c].clone();
                changed = true;
            }
        }
    }
    direct
}

/// 23 章 ISR-4（第 151 轮）：每个函数的调用图是否（间接）调到 `#[blocking]` 函数。
///
/// 返回"可达的第一个 `#[blocking]` 函数名"；`None` = 不会阻塞。`#[blocking]` 标在
/// 可能阻塞/睡眠的函数上（等 I/O、等锁、轮询睡眠），未来 `Mutex::lock` 会自带它。
/// 只追 `Callee::Fn`（静态调用）；间接调用由 `indirect_usage` 在 ISR 调用图内拒绝（第 154 轮）。
/// GL-04c M1（B14-R28；SL-5/OC-4）：每个函数的调用图内是否（直接/间接）含 `spin_lock`（`SpinAcquire`）或 `call_once`（`CallOnce`）——blocking-effect，ISR 禁。
fn lock_once_usage(mir: &Mir) -> Vec<Option<String>> {
    use crate::mir::{Callee, Rvalue, Statement};
    let n = mir.fns.len();
    let mut direct: Vec<Option<String>> = vec![None; n];
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, f) in mir.fns.iter().enumerate() {
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign { value, .. } = stmt else {
                    continue;
                };
                match value {
                    Rvalue::SpinAcquire { .. } => {
                        if direct[i].is_none() {
                            direct[i] = Some("spin_lock".to_string());
                        }
                    }
                    Rvalue::CallOnce { .. } => {
                        if direct[i].is_none() {
                            direct[i] = Some("call_once".to_string());
                        }
                    }
                    Rvalue::Call {
                        callee: Callee::Fn(id),
                        ..
                    } => {
                        let c = id.0 as usize;
                        if c < n {
                            calls[i].push(c);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if direct[i].is_some() {
                continue;
            }
            if let Some(c) = calls[i].iter().find(|c| direct[**c].is_some()) {
                direct[i] = direct[*c].clone();
                changed = true;
            }
        }
    }
    direct
}

/// GL-04c M1（B14-R27；OC-2/OC-3）：`call_once` init 调用图内**禁用内置**——`spin_lock`（`SpinAcquire`）/`call_once`/`print`/`format`/分配内建（直接使用，沿直接调用图传播）。
fn call_once_forbidden_usage(mir: &Mir) -> Vec<Option<String>> {
    use crate::mir::{Callee, Rvalue, Statement};
    let n = mir.fns.len();
    let mut direct: Vec<Option<String>> = vec![None; n];
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, f) in mir.fns.iter().enumerate() {
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign { value, .. } = stmt else {
                    continue;
                };
                // 允许表：纯计算/读/原子/聚合/调用（调用再分类）；其余一律视为副作用/分配/未分类操作。
                let allowed = matches!(
                    value,
                    Rvalue::Use(_)
                        | Rvalue::Const(_)
                        | Rvalue::Binary { .. }
                        | Rvalue::BinaryUnchecked { .. }
                        | Rvalue::EnumEq { .. }
                        | Rvalue::Unary { .. }
                        | Rvalue::Cast { .. }
                        | Rvalue::PtrOffset { .. }
                        | Rvalue::GlobalAddr { .. }
                        | Rvalue::NullPtr
                        | Rvalue::Repeat { .. }
                        | Rvalue::AtomicLoad { .. }
                        | Rvalue::AtomicRmw { .. }
                        | Rvalue::AtomicCmpxchg { .. }
                        | Rvalue::AtomicStore { .. }
                        | Rvalue::MemReplace { .. }
                        | Rvalue::MemSwap { .. }
                        | Rvalue::Fence { .. }
                        | Rvalue::Transparent { .. }
                        | Rvalue::MakeHidden { .. }
                        | Rvalue::Aggregate { .. }
                        | Rvalue::Ref { .. }
                        | Rvalue::OverflowFlag { .. }
                        | Rvalue::EnumTag { .. }
                        | Rvalue::EnumPayload { .. }
                        | Rvalue::EnumPayloadRef { .. }
                        | Rvalue::StrLit { .. }
                        | Rvalue::AssertSeq { .. }
                        | Rvalue::VecGet { .. }
                        | Rvalue::VecLen { .. }
                        | Rvalue::VecCapacity { .. }
                        | Rvalue::VecContains { .. }
                        | Rvalue::VecPosition { .. }
                        | Rvalue::VecBinarySearch { .. }
                        | Rvalue::StrEq { .. }
                        | Rvalue::StrCmp { .. }
                        | Rvalue::StrPred { .. }
                        | Rvalue::StrFind { .. }
                        | Rvalue::StrRfind { .. }
                        | Rvalue::StrTrim { .. }
                        | Rvalue::StrTrimStart { .. }
                        | Rvalue::StrTrimEnd { .. }
                        | Rvalue::StrIsCharBoundary { .. }
                        | Rvalue::StrGet { .. }
                        | Rvalue::StrFromUtf8 { .. }
                        | Rvalue::StrReverse { .. }
                        | Rvalue::StringEq { .. }
                        | Rvalue::StringEqStr { .. }
                        | Rvalue::Call { .. }
                );
                let label: Option<&str> = if allowed {
                    match value {
                        Rvalue::Call { callee, .. } => match callee {
                            Callee::Fn(id) => {
                                let c = id.0 as usize;
                                if c < n {
                                    calls[i].push(c);
                                }
                                None
                            }
                            _ => Some("间接调用/外部/库函数"),
                        },
                        _ => None,
                    }
                } else {
                    Some("副作用/分配/未分类操作")
                };
                if let Some(l) = label {
                    if direct[i].is_none() {
                        direct[i] = Some(l.to_string());
                    }
                }
            }
        }
    }
    // 不动点：谁（直接/间接）调到含禁用效果的函数，谁就算违反。
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if direct[i].is_some() {
                continue;
            }
            if let Some(c) = calls[i].iter().find(|c| direct[**c].is_some()) {
                direct[i] = direct[*c].clone();
                changed = true;
            }
        }
    }
    direct
}

/// GL-04c M1（B14-R27；OC-2/OC-3）：对每个 `Rvalue::CallOnce { init, .. }` 站点，检查 init 的**调用图效果**（复用 ISR 效果事实）：
/// 不得含 spin_lock/call_once/print/format/分配内建、分配/释放、`#[blocking]`/阻塞、临界区、间接调用/闭包/fn 指针/dyn、
/// 未知外部/库函数/extern、`static mut`/非原子可变静态。纯直接 helper / 原子 / 只读 immutable static 允许。
fn check_call_once_init_effects(mir: &Mir, types: &TypeTable, diags: &mut Vec<Diagnostic>) {
    use crate::mir::{Rvalue, Statement};
    let mut sites: Vec<(Span, u32)> = Vec::new();
    for f in &mir.fns {
        for b in &f.blocks {
            for st in &b.stmts {
                if let Statement::Assign {
                    value: Rvalue::CallOnce { init, .. },
                    ..
                } = st
                {
                    sites.push((f.span, init.0));
                }
            }
        }
    }
    if sites.is_empty() {
        return;
    }
    let n = mir.fns.len();
    let forbidden = call_once_forbidden_usage(mir);
    let alloc_uses = alloc_usage(mir, types);
    let blocking = blocking_usage(mir);
    let indirect = indirect_usage(mir, types);
    let cs_uses = critical_section_usage(mir);
    let unknown = unknown_external_usage(mir);
    let unsafe_statics = isr_static_usage(mir, types, true, false);
    for (span, init) in sites {
        let i = init as usize;
        if i >= n {
            continue;
        }
        let mut parts: Vec<String> = Vec::new();
        if let Some(v) = forbidden.get(i).and_then(|x| x.as_deref()) {
            parts.push(format!("禁用内置 `{v}`"));
        }
        if alloc_uses.get(i).copied().unwrap_or(false) {
            parts.push("分配/释放（alloc/free 或 Drop 堆类型）".to_string());
        }
        if let Some(v) = blocking.get(i).and_then(|x| x.as_deref()) {
            parts.push(format!("阻塞 `#[blocking]`/`{v}`"));
        }
        if cs_uses.get(i).copied().unwrap_or(false) {
            parts.push("临界区 `critical_section_enter`".to_string());
        }
        if let Some(v) = indirect.get(i).and_then(|x| x.as_deref()) {
            parts.push(format!("间接调用（{v}）"));
        }
        if let Some(v) = unknown.get(i).and_then(|x| x.as_deref()) {
            parts.push(format!("未知外部/库函数（{v}）"));
        }
        if let Some(v) = unsafe_statics.get(i).and_then(|x| x.as_deref()) {
            parts.push(format!("可变静态/`static mut`（{v}）"));
        }
        if parts.is_empty() {
            continue;
        }
        let iname = &mir.fns[i].name;
        diags.push(
            Diagnostic::error(
                codes::UNSUPPORTED,
                span,
                format!(
                    "`call_once` 的 init `{iname}` 违反 OC-2/OC-3 效果约束：{}",
                    parts.join("；")
                ),
            )
            .with_help(
                "init 调用图只能：纯计算 / 直接纯 helper / 原子 / 只读 immutable static；不得 spin_lock/call_once/alloc/print/blocking/CS/间接/未知外部/static mut",
            ),
        );
    }
}

fn blocking_usage(mir: &Mir) -> Vec<Option<String>> {
    use crate::mir::{Callee, Rvalue, Statement};
    let n = mir.fns.len();
    let mut direct: Vec<Option<String>> = vec![None; n];
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, f) in mir.fns.iter().enumerate() {
        if f.blocking {
            direct[i] = Some(f.name.clone());
        }
        for block in &f.blocks {
            for stmt in &block.stmts {
                if let Statement::Assign {
                    value:
                        Rvalue::Call {
                            callee: Callee::Fn(id),
                            ..
                        },
                    ..
                } = stmt
                {
                    let c = id.0 as usize;
                    if c < n {
                        calls[i].push(c);
                    }
                }
            }
        }
    }
    // 不动点：谁（间接）调到 `#[blocking]` 函数，谁就算"会阻塞"。
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if direct[i].is_some() {
                continue;
            }
            if let Some(c) = calls[i].iter().find(|c| direct[**c].is_some()) {
                direct[i] = direct[*c].clone();
                changed = true;
            }
        }
    }
    direct
}

/// 23 章 ISR-8（第 151 轮）：每个函数的调用图内是否创建了 `CriticalSection` 令牌。
///
/// 识别 `critical_section_enter()` 降级出的 `pushfq; pop; cli` 序列
/// （`CRITICAL_SECTION_ENTER_ASM`）；用户手写等价裸 asm 同样算"进了临界区"。
/// 只追 `Callee::Fn`（静态调用）；间接调用由 `indirect_usage` 在 ISR 调用图内拒绝（第 154 轮）。
fn critical_section_usage(mir: &Mir) -> Vec<bool> {
    use crate::mir::{Callee, Rvalue, Statement};
    let n = mir.fns.len();
    let mut uses = vec![false; n];
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, f) in mir.fns.iter().enumerate() {
        for block in &f.blocks {
            for stmt in &block.stmts {
                match stmt {
                    Statement::Asm { template, .. } if template == CRITICAL_SECTION_ENTER_ASM => {
                        uses[i] = true;
                    }
                    Statement::Assign {
                        value:
                            Rvalue::Call {
                                callee: Callee::Fn(id),
                                ..
                            },
                        ..
                    } => {
                        let c = id.0 as usize;
                        if c < n {
                            calls[i].push(c);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    // 不动点：谁（间接）调到创建令牌的函数，谁就算在 ISR 内嵌套了 CS。
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if uses[i] {
                continue;
            }
            if calls[i].iter().any(|c| uses[*c]) {
                uses[i] = true;
                changed = true;
            }
        }
    }
    uses
}

/// 23 章 ISR-4/ISR-8（第 154 轮）：每个函数的调用图内是否含**间接调用**
/// （函数指针 `Callee::Indirect` / `dyn` 方法 `Callee::Dyn` / 闭包 `Callee::Closure`）。
///
/// ISR-3/4/7/8/9 的调用图分析只追静态调用 `Callee::Fn`；间接调用让这些检查全部失效
/// （实测：ISR 经 fn 指针调分配函数 / `#[blocking]` 函数曾 exit 0）。所以 ISR 调用图内
/// 一律拒绝间接调用（保守但可判定）；返回"可达的第一个间接调用形态"。
/// 只追 `Callee::Fn` 做传播；间接调用的实参/目标不展开。
fn indirect_usage(mir: &Mir, types: &TypeTable) -> Vec<Option<String>> {
    use crate::mir::{Callee, Rvalue, Statement};
    let n = mir.fns.len();
    let mut direct: Vec<Option<String>> = vec![None; n];
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, f) in mir.fns.iter().enumerate() {
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign {
                    value: Rvalue::Call { callee, .. },
                    ..
                } = stmt
                else {
                    continue;
                };
                let label = match callee {
                    Callee::Fn(id) => {
                        let c = id.0 as usize;
                        if c < n {
                            calls[i].push(c);
                        }
                        continue;
                    }
                    Callee::Indirect { ptr } => indirect_kind(f, types, ptr),
                    Callee::Dyn { .. } => "`dyn`",
                    Callee::Closure { .. } => "闭包",
                    _ => continue,
                };
                if direct[i].is_none() {
                    direct[i] = Some(label.to_string());
                }
            }
        }
    }
    // 不动点：谁（间接）调到含间接调用的函数，谁就算含间接调用。
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if direct[i].is_some() {
                continue;
            }
            if let Some(c) = calls[i].iter().find(|c| direct[**c].is_some()) {
                direct[i] = direct[*c].clone();
                changed = true;
            }
        }
    }
    direct
}

/// 23 章 ISR-3/4/7/8/9（第 158 轮）：每个函数（直接或经 `Callee::Fn` 调用链）是否调到
/// **静态不可分析的外部调用**：
/// - 库函数 `Callee::Lib`（`use` 导入但未合并进 MIR 的库函数；例如 host std）；
/// - 无函数体 `extern "C"` 声明（`MirFn.is_decl`）。
///
/// ISR-3/4/7/9 的调用图只追**有函数体的 Man 函数**；外部调用既可能分配/阻塞，也可能碰
/// 非原子 static（C 侧实现不在编译器可见范围）。所以 ISR 调用图内一律拒绝
/// （`E-ISR-EXTERN`）；`#[no_alloc]` 里同样拒绝（`E-UNSUPPORTED`）。
/// 实测（第 158 轮前）：ISR 直接或经 helper 调 `extern "C" fn ext_io()` 均 exit 0。
/// 只追 `Callee::Fn` 做传播；间接调用由 `indirect_usage` 单独拒绝。
fn unknown_external_usage(mir: &Mir) -> Vec<Option<String>> {
    use crate::mir::{Callee, Rvalue, Statement};
    let n = mir.fns.len();
    let mut direct: Vec<Option<String>> = vec![None; n];
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, f) in mir.fns.iter().enumerate() {
        if f.is_decl {
            continue;
        }
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign {
                    value: Rvalue::Call { callee, .. },
                    ..
                } = stmt
                else {
                    continue;
                };
                match callee {
                    // GL-08/GL-11c（2027-01-02）：`Region` 的构造/bump/reset 是纯计算，
                    // 不调用 malloc/free，也不阻塞；`#[no_alloc]`/ISR 允许使用固定预算 Region。
                    Callee::Lib { lib, name }
                        if lib == "std"
                            && matches!(
                                name.as_str(),
                                "alloc.region_new" | "alloc.region_alloc" | "alloc.region_reset"
                            ) => {}
                    Callee::Lib { lib, name } => {
                        if direct[i].is_none() {
                            direct[i] = Some(format!("库函数 `{lib}::{name}`"));
                        }
                    }
                    Callee::Fn(id) => {
                        let c = id.0 as usize;
                        if c < n {
                            if mir.fns[c].is_decl {
                                if direct[i].is_none() {
                                    direct[i] = Some(format!(
                                        "无函数体的 extern 声明 `{}`",
                                        mir.fns[c].name
                                    ));
                                }
                            } else {
                                calls[i].push(c);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    // 不动点：谁（间接）调到含外部调用的函数，谁就算含静态不可分析的外部调用。
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if direct[i].is_some() {
                continue;
            }
            if let Some(c) = calls[i].iter().find(|c| direct[**c].is_some()) {
                direct[i] = direct[*c].clone();
                changed = true;
            }
        }
    }
    direct
}

/// 间接调用的形态标签（用于诊断文案）：闭包 / 函数指针 / `dyn`。
fn indirect_kind(f: &MirFn, types: &TypeTable, ptr: &Operand) -> &'static str {
    let ty = match ptr {
        Operand::Copy(p) | Operand::Move(p) => f.locals.get(p.local.0 as usize).map(|l| l.ty),
        Operand::Constant(_) => None,
    };
    match ty.map(|t| types.data(t)) {
        Some(TyData::Closure { .. }) => "闭包",
        Some(TyData::Ref { inner, .. })
            if matches!(types.data(*inner), TyData::DynFnObject { .. }) =>
        {
            "`dyn`"
        }
        _ => "函数指针",
    }
}

/// 23 章 SYN-2（第 156 轮）：`CriticalSection` 临界区内的效果检查。
///
/// 令牌持有期间（`critical_section_enter()` 的返回值活着，或函数收到 owned 令牌参数）禁止：
/// ① 分配/释放（`alloc`/`free`、`String::from`、`vec_push`/`string_push_str`、`format`、
///    释放堆内存，以及 Drop 会 free 的对象——含 `String`/`Vec` 的析构）；
/// ② 可能阻塞的 I/O（`print`/`kprint`）；
/// ③ 调到 `#[blocking]` 函数（含经调用链）；
/// ④ 未知外部调用（库函数 `Callee::Lib`、无函数体的 extern 声明、间接调用/含间接调用的函数）。
///
/// 令牌生命周期用 CFG 数据流追踪：`held` = 当前持有（已赋值且未 Drop/未移走）的 owned 令牌局部
/// 集合；块入口取前驱并集（may 分析，保守）。`let cs = critical_section_enter()` 之后才算进入；
/// 显式 `drop(cs)` / 作用域结束的 Drop 立即结束（之后的分配不报）；令牌移进结构体/帮手时从集合
/// 移除；帮手自己的 owned 令牌参数在入口集合里（所以帮手里分配/阻塞也会被拦）。
fn critical_section_effects(
    mir: &Mir,
    types: &TypeTable,
    alloc_uses: &[bool],
    blocking: &[Option<String>],
    indirect: &[Option<String>],
    diags: &mut Vec<Diagnostic>,
) {
    use std::collections::{BTreeSet, VecDeque};
    for f in &mir.fns {
        if f.is_decl || f.blocks.is_empty() {
            continue;
        }
        // B3-R11（GAP-25）：**没有可持令牌的局部/参数**（含 `&CriticalSection` 的保守判定）→ `held` 恒空，
        // 整函数跳过（`held` 只从 owned CS 参数/`is_token` 局部进入；报告只在 `!held.is_empty()` 时发生）。
        // 程序里只有少数函数用 CS 时，其余函数不再跑两轮块遍历（含 readall 这类完全无 CS 的函数）。
        if !f
            .locals
            .iter()
            .any(|l| types.contains_critical_section(l.ty))
        {
            continue;
        }
        let is_token_local = |id: u32| -> bool {
            f.locals
                .get(id as usize)
                .map(|l| {
                    types.contains_critical_section(l.ty)
                        && !matches!(types.data(l.ty), TyData::Ref { .. })
                })
                .unwrap_or(false)
        };
        // owned 令牌参数：函数入口就持有令牌（`&CriticalSection` 参数不算持有，靠调用点传播）。
        let init: BTreeSet<u32> = f
            .params
            .iter()
            .map(|p| p.0)
            .filter(|p| is_token_local(*p))
            .collect();
        // 不动点：块入口的 held 集合（前驱并集；may 分析）。
        let mut entry: Vec<Option<BTreeSet<u32>>> = vec![None; f.blocks.len()];
        entry[0] = Some(init);
        let mut queue = VecDeque::from([0usize]);
        while let Some(bi) = queue.pop_front() {
            let Some(st) = entry[bi].clone() else {
                continue;
            };
            let out = cs_transfer(mir, f, bi, &st, types, alloc_uses, blocking, indirect);
            for succ in successors(&f.blocks[bi].terminator) {
                let si = succ.0 as usize;
                if si >= entry.len() {
                    continue;
                }
                let changed = match &mut entry[si] {
                    None => {
                        entry[si] = Some(out.clone());
                        true
                    }
                    Some(old) => {
                        let before = old.len();
                        old.extend(out.iter().copied());
                        old.len() != before
                    }
                };
                if changed {
                    queue.push_back(si);
                }
            }
        }
        // 第二轮：带报告重放（与不动点相同的转移，拿稳定入口状态）。
        for (bi, st) in entry.iter().enumerate() {
            let Some(st) = st.clone() else {
                continue;
            };
            cs_transfer_report(
                mir, f, bi, &st, types, alloc_uses, blocking, indirect, diags,
            );
        }
    }
}

/// 计算一个块出口的 held 集合；`report` 为真时顺带报 `E-CS-EFFECT`。
#[allow(clippy::too_many_arguments)]
fn cs_transfer(
    mir: &Mir,
    f: &MirFn,
    bi: usize,
    entry: &std::collections::BTreeSet<u32>,
    types: &TypeTable,
    alloc_uses: &[bool],
    blocking: &[Option<String>],
    indirect: &[Option<String>],
) -> std::collections::BTreeSet<u32> {
    cs_transfer_impl(
        mir, f, bi, entry, types, alloc_uses, blocking, indirect, None,
    )
}

#[allow(clippy::too_many_arguments)]
fn cs_transfer_report(
    mir: &Mir,
    f: &MirFn,
    bi: usize,
    entry: &std::collections::BTreeSet<u32>,
    types: &TypeTable,
    alloc_uses: &[bool],
    blocking: &[Option<String>],
    indirect: &[Option<String>],
    diags: &mut Vec<Diagnostic>,
) {
    let _ = cs_transfer_impl(
        mir,
        f,
        bi,
        entry,
        types,
        alloc_uses,
        blocking,
        indirect,
        Some(diags),
    );
}

#[allow(clippy::too_many_arguments)]
fn cs_transfer_impl(
    mir: &Mir,
    f: &MirFn,
    bi: usize,
    entry: &std::collections::BTreeSet<u32>,
    types: &TypeTable,
    alloc_uses: &[bool],
    blocking: &[Option<String>],
    indirect: &[Option<String>],
    mut diags: Option<&mut Vec<Diagnostic>>,
) -> std::collections::BTreeSet<u32> {
    use crate::mir::{Callee, Rvalue, Statement};
    let mut held = entry.clone();
    let is_token = |id: u32| -> bool {
        f.locals
            .get(id as usize)
            .map(|l| {
                types.contains_critical_section(l.ty)
                    && !matches!(types.data(l.ty), TyData::Ref { .. })
            })
            .unwrap_or(false)
    };
    for (si, stmt) in f.blocks[bi].stmts.iter().enumerate() {
        let span = f.span_at(bi, si).unwrap_or(f.span);
        // ① 报告：语句执行时令牌仍被持有 → 检查副作用。
        if let Some(diags) = diags.as_deref_mut() {
            if !held.is_empty() {
                let mut msgs: Vec<String> = Vec::new();
                match stmt {
                    Statement::Drop { place } => {
                        let allocs = place_ty(f, place, types)
                            .map(|t| drop_glue_allocs(types, t))
                            .unwrap_or(true);
                        if allocs {
                            msgs.push("析构会释放堆内存（String/Vec 等）".to_string());
                        }
                    }
                    Statement::Assign { value, .. } => match value {
                        Rvalue::Alloc { .. } | Rvalue::AllocZeroed { .. } | Rvalue::Free { .. } => {
                            msgs.push("分配/释放内存".to_string());
                        }
                        Rvalue::StringFree { .. } | Rvalue::VecFree { .. } => {
                            msgs.push("释放堆内存".to_string());
                        }
                        Rvalue::StrToOwned { .. } => {
                            msgs.push("`String::from` 会分配".to_string());
                        }
                        Rvalue::StrTryToOwned { .. } => {
                            msgs.push("`string_try_from`/`String::try_from` 可能分配".to_string());
                        }
                        Rvalue::StringFromUtf8 { .. } => {
                            msgs.push(
                                "`string_from_utf8`/`String::from_utf8` 可能分配".to_string(),
                            );
                        }
                        Rvalue::StringPushStr { .. } => {
                            msgs.push("`string_push_str` 可能分配".to_string());
                        }
                        Rvalue::StringTryPushStr { .. } => {
                            msgs.push("`string_try_push_str` 可能分配".to_string());
                        }
                        Rvalue::StringTryWithCapacity { .. } => {
                            msgs.push("`string_try_with_capacity` 可能分配".to_string());
                        }
                        Rvalue::StringWithCapacity { .. } => {
                            msgs.push("`string_with_capacity` 可能分配".to_string());
                        }
                        // 第 252 轮：`string_reserve` / `string_try_reserve` 可能 malloc（try 失败只是
                        // 返回 false，但 CS 内仍不允许分配）；`string_clear` 只置 len=0、不分配。
                        Rvalue::StringReserve { .. } => {
                            msgs.push("`string_reserve` 可能分配".to_string());
                        }
                        Rvalue::StringTryReserve { .. } => {
                            msgs.push("`string_try_reserve` 可能分配".to_string());
                        }
                        // 第 253 轮：`string_push_char` 可能分配；`string_shrink_to_fit` 可能分配/释放；
                        // `string_truncate` 只改 len、不分配（CS 内允许）。
                        Rvalue::StringPushChar { .. } => {
                            msgs.push("`string_push_char` 可能分配".to_string());
                        }
                        Rvalue::StringTryPushChar { .. } => {
                            msgs.push("`string_try_push_char` 可能分配".to_string());
                        }
                        Rvalue::StringShrinkToFit { .. } => {
                            msgs.push("`string_shrink_to_fit` 可能分配/释放".to_string());
                        }
                        // 第 257 轮：`string_insert` 可能分配；`string_pop`/`string_remove` 只改 len。
                        Rvalue::StringInsert { .. } => {
                            msgs.push("`string_insert` 可能分配".to_string());
                        }
                        Rvalue::VecPush { .. } => {
                            msgs.push("`vec_push` 可能分配".to_string());
                        }
                        Rvalue::VecTryPush { .. } => {
                            msgs.push("`vec_try_push` 可能分配".to_string());
                        }
                        Rvalue::VecExtend { .. } => {
                            msgs.push("`vec_extend` 可能分配".to_string());
                        }
                        // B5-R24：新增内建补齐（`string_replace`/`string_reverse` 分配新 String；旧清单遗漏 →
                        // CS/ISR 内允许分配）。
                        Rvalue::StrReplace { .. } => {
                            msgs.push("`string_replace` 可能分配".to_string());
                        }
                        Rvalue::StrReverse { .. } => {
                            msgs.push("`string_reverse` 可能分配".to_string());
                        }
                        // `vec_clear`：owned 元素析构（释放堆内存；`vec_truncate`/`vec_drain` 的析构判定在下方既有臂）。
                        Rvalue::VecClear { elem, .. } => {
                            if drop_glue_allocs(types, *elem) {
                                msgs.push("`vec_clear` 析构元素（释放堆内存）".to_string());
                            }
                        }
                        // GL-11c R36：`hashmap_insert` 可能增长（malloc）；CS 临界区内禁止。
                        Rvalue::HashMapInsert { .. } => {
                            msgs.push("`hashmap_insert` 可能分配".to_string());
                        }
                        Rvalue::HashMapTryInsert { .. } => {
                            msgs.push("`hashmap_try_insert` 可能分配".to_string());
                        }
                        // GL-11c R38：容量预分配/预留与 keys/values 快照都可能 malloc；CS 内禁止。
                        Rvalue::HashMapWithCapacity { .. } => {
                            msgs.push("`hashmap_with_capacity` 可能分配".to_string());
                        }
                        // 2027-01-01 GL-11c：`hashmap_try_with_capacity` 也可能 malloc（失败返回 None，但 CS 内仍不允许分配）。
                        Rvalue::HashMapTryWithCapacity { .. } => {
                            msgs.push("`hashmap_try_with_capacity` 可能分配".to_string());
                        }
                        Rvalue::HashMapReserve { .. } => {
                            msgs.push("`hashmap_reserve` 可能分配".to_string());
                        }
                        Rvalue::HashMapKeys { .. } => {
                            msgs.push("`hashmap_keys` 可能分配".to_string());
                        }
                        Rvalue::HashMapValues { .. } => {
                            msgs.push("`hashmap_values` 可能分配".to_string());
                        }
                        Rvalue::HashMapEntries { .. } => {
                            msgs.push("`hashmap_entries` 可能分配".to_string());
                        }
                        // B2-R2：Entry-lite/shrink/try_reserve 都可能 malloc；CS 内禁止。
                        Rvalue::HashMapGetOrInsert { .. } => {
                            msgs.push("`hashmap_get_or_insert` 可能分配".to_string());
                        }
                        Rvalue::HashMapShrinkToFit { .. } => {
                            msgs.push("`hashmap_shrink_to_fit` 可能分配".to_string());
                        }
                        Rvalue::HashMapTryReserve { .. } => {
                            msgs.push("`hashmap_try_reserve` 可能分配".to_string());
                        }
                        // 第 227 轮：`vec_insert` 可能触发增长（malloc）——与 vec_push 同类；
                        // `vec_remove` 只做 memmove，不分配，CS 内允许（与 vec_pop 同类）。
                        Rvalue::VecInsert { .. } => {
                            msgs.push("`vec_insert` 可能分配".to_string());
                        }
                        // 第 234 轮：`vec_reserve` 可能增长（malloc）；`vec_shrink_to_fit` 可能
                        // malloc/free；`vec_capacity` 只读 cap、不分配（CS 内允许）。
                        Rvalue::VecReserve { .. } => {
                            msgs.push("`vec_reserve` 可能分配".to_string());
                        }
                        // 第 245 轮：`vec_try_reserve` 也可能 malloc（失败只是返回 false，但 CS 内
                        // 仍不允许分配；与 vec_reserve 同类）。
                        Rvalue::VecTryReserve { .. } => {
                            msgs.push("`vec_try_reserve` 可能分配".to_string());
                        }
                        Rvalue::VecShrinkToFit { .. } => {
                            msgs.push("`vec_shrink_to_fit` 可能分配/释放".to_string());
                        }
                        Rvalue::VecWithCapacity { .. } => {
                            msgs.push("`vec_with_capacity` 可能分配".to_string());
                        }
                        // 2027-01-01 GL-11c：`vec_try_with_capacity` 也可能 malloc（失败返回 None，但 CS 内仍不允许分配）。
                        Rvalue::VecTryWithCapacity { .. } => {
                            msgs.push("`vec_try_with_capacity` 可能分配".to_string());
                        }
                        // 第 258 轮：`vec_reverse` 只交换元素（不分配、不析构，CS 内允许）；
                        // `vec_truncate`/`vec_drain` 不分配，但 owned 元素的析构可能释放堆内存
                        // ——按元素 drop glue 判定（与 `Statement::Drop` 同口径）。
                        Rvalue::VecTruncate { elem, .. } | Rvalue::VecDrain { elem, .. } => {
                            if drop_glue_allocs(types, *elem) {
                                msgs.push(
                                    "`vec_truncate`/`vec_drain` 会析构元素（可能释放堆内存）"
                                        .to_string(),
                                );
                            }
                        }
                        // 第 260 轮：`vec_retain` 调用用户回调（fn 指针）：可能分配/未知效果；
                        // `vec_swap_remove` 只搬移元素（不分配、不析构），CS 内允许。
                        Rvalue::VecRetain { .. } => {
                            msgs.push("`vec_retain` 会调用回调（可能分配/未知效果）".to_string());
                        }
                        Rvalue::Format { .. } => {
                            msgs.push("`format` 会分配 String".to_string());
                        }
                        Rvalue::Print { .. } | Rvalue::Kprint { .. } => {
                            msgs.push("`print`/`kprint` 是可能阻塞的 I/O".to_string());
                        }
                        Rvalue::Call { callee, .. } => match callee {
                            Callee::Fn(id) => {
                                let c = id.0 as usize;
                                if c < mir.fns.len() {
                                    let callee = &mir.fns[c];
                                    if alloc_uses.get(c).copied().unwrap_or(false) {
                                        msgs.push(format!(
                                            "调到会分配/释放内存的函数 `{}`",
                                            callee.name
                                        ));
                                    }
                                    if let Some(b) = blocking.get(c).and_then(|b| b.as_deref()) {
                                        msgs.push(format!(
                                            "调到 `#[blocking]` 函数 `{b}`（可能阻塞/睡眠）"
                                        ));
                                    }
                                    if callee.is_decl {
                                        msgs.push(format!(
                                            "调用无函数体的外部函数 `{}`（未知外部调用）",
                                            callee.name
                                        ));
                                    }
                                    if let Some(k) = indirect.get(c).and_then(|k| k.as_deref()) {
                                        msgs.push(format!(
                                            "调到含{k}间接调用的函数 `{}`（无法证明不阻塞/不分配）",
                                            callee.name
                                        ));
                                    }
                                }
                            }
                            Callee::Indirect { .. }
                            | Callee::Dyn { .. }
                            | Callee::Closure { .. } => {
                                msgs.push(
                                    "间接调用（函数指针/`dyn`/闭包；无法证明不阻塞/不分配）"
                                        .to_string(),
                                );
                            }
                            Callee::Lib { lib, name } => {
                                msgs.push(format!("调用库函数 `{lib}::{name}`（未知外部调用）"));
                            }
                        },
                        _ => {}
                    },
                    _ => {}
                }
                if !msgs.is_empty() {
                    diags.push(
                        Diagnostic::error(
                            codes::CS_EFFECT,
                            span,
                            format!(
                                "`CriticalSection` 临界区内（函数 `{}`）{}；SYN-2 禁止在关中断临界区内分配/阻塞/未知外部调用（23 章）",
                                f.name,
                                msgs.join("；")
                            ),
                        )
                        .with_help(
                            "把分配/阻塞/外部调用移到令牌作用域外（或先 `drop(cs)` 早释放）；临界区内只做原子/volatile/普通计算/`Shared` 访问；`#[blocking]` 标在可能睡眠的函数上",
                        ),
                    );
                }
            }
        }
        // ② 更新 held：进入临界区（赋值给 owned 令牌局部）/ 移走令牌 / Drop 结束。
        match stmt {
            Statement::Assign { place, value } => {
                if place.projections.is_empty() {
                    let root = place.local.0;
                    if is_token(root) {
                        held.insert(root);
                    }
                    match value {
                        Rvalue::Use(p) => {
                            if p.local != place.local {
                                held.remove(&p.local.0);
                            }
                        }
                        Rvalue::Aggregate { fields, .. } => {
                            for op in fields {
                                if let Operand::Copy(p) | Operand::Move(p) = op {
                                    if p.local != place.local {
                                        held.remove(&p.local.0);
                                    }
                                }
                            }
                        }
                        Rvalue::Call { args, .. } => {
                            for op in args {
                                if let Operand::Copy(p) | Operand::Move(p) = op {
                                    held.remove(&p.local.0);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            Statement::Drop { place } => {
                held.remove(&place.local.0);
            }
            _ => {}
        }
    }
    held
}

/// 签名里是否含引用/切片（递归到数组/tuple；结构体不展开，v1 结构体字段本身不能再嵌引用）。
fn type_contains_ref(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    match types.data(ty) {
        TyData::Ref { .. } | TyData::Slice(_) => true,
        TyData::Array { elem, .. } | TyData::Shared(elem) => {
            type_contains_ref(types, *elem, depth + 1)
        }
        TyData::Tuple(items) => items
            .iter()
            .any(|t| type_contains_ref(types, *t, depth + 1)),
        _ => false,
    }
}

fn verify_fn(f: &MirFn, types: &TypeTable, diags: &mut Vec<Diagnostic>) {
    let block_count = f.blocks.len() as u32;

    // 1. 局部变量的类型必须可查
    for (i, local) in f.locals.iter().enumerate() {
        if (local.ty.0 as usize) >= types.len() {
            diags.push(Diagnostic::error(
                codes::MIR_BAD_TYPE,
                f.span,
                format!("局部 `_{i}` 的类型 id 不在类型表里"),
            ));
        }
    }

    // 2. 参数必须是合法下标
    for p in &f.params {
        if (p.0 as usize) >= f.locals.len() {
            diags.push(Diagnostic::error(
                codes::MIR_BAD_LOCAL,
                f.span,
                format!("参数 `_{}` 超出局部变量表", p.0),
            ));
        }
    }

    // 活跃性用 **CFG 数据流**算，不是块序线性扫描（P0-24）。
    //
    // 语义是「**必须**活跃」（must-live）：某点只有在**所有**到达路径上都 StorageLive 过
    // 才算活跃。所以
    //     live_in[b] = ∩ over p ∈ pred(b)  live_out[p]
    //     live_out[p] = transfer(p, live_in[p])
    // 入口固定为 ⊥（函数一开始没有局部活跃），其余块从 ⊤ 开始迭代下降，必然收敛。
    //
    // 为什么不能线性扫：`if` 只有一边 StorageLive 时，线性扫描会把"另一边也活跃"
    // 当成事实（顺序靠前的块先被扫到），于是漏报"某条路径上用了没 live 的局部"。
    let live_in = liveness(f);

    // 12.5 GAP-01：`#[panic_handler]` 必须不可返回（可达 `Return` 就是 UB）。
    // 溢出/除零路径发射 `call @l.panic; unreachable`；handler 若返回，
    // 就执行 `unreachable` —— 这是 UB，不是"有定义失败"。
    // 判据看 CFG：handler 的入口必须到不了任何 `Return` 终结符。
    if f.is_panic_handler {
        let mut reachable = vec![false; f.blocks.len()];
        let mut stack = vec![0usize];
        while let Some(b) = stack.pop() {
            if b >= reachable.len() || reachable[b] {
                continue;
            }
            reachable[b] = true;
            for target in successors(&f.blocks[b].terminator) {
                stack.push(target.0 as usize);
            }
        }
        for (bi, block) in f.blocks.iter().enumerate() {
            if reachable[bi] && matches!(block.terminator, Terminator::Return { .. }) {
                diags.push(
                    Diagnostic::error(
                        codes::PANIC_HANDLER_RET,
                        f.span,
                        "`#[panic_handler]` 不能返回：panic 路径会在 handler 返回后执行 `unreachable`（UB）",
                    )
                    .with_help(
                        "handler 必须发散：`loop { }`、`asm!` 停机，或把返回类型声明为 `!`",
                    ),
                );
                break;
            }
        }
    }

    // 逐块：每个块从自己的 live_in 出发
    // B2-R7（GAP-25 H3/readall 回归修复）：活跃集改**位集**（Vec<u64>，每块 nlocals/64 字），
    // 块内「已 live 过」改 HashSet——旧实现每块 `vec![false; nlocals]` + `live_in: Vec<Vec<bool>>` 是
    // O(blocks × locals) 内存/时间：readall 4k 块×4k 局部 → verify 2.9s×2；40k 块×40k 局部 → 数十 GB 级。
    // B3-R5（GAP-25）：`over`/`block_live` 跨块**复用**（每块 clear）——readall 40k 块时少 8 万次 HashMap/HashSet 分配。
    // B3-R9（GAP-25）：`over`/`block_live` 从 HashMap/HashSet 换成**代数覆盖表**（每块 `gen+1`；
    // O(1) 数组访问、零分配、无 clear）。readall 40k 块 × ~8 StorageLive/Dead + ~4 读 → 旧实现每块
    // 十几次 SipHash；越界局部（畸形 MIR）回退到小 HashMap/HashSet，保持旧语义（不 panic、仍报重复）。
    let nlocals = f.locals.len();
    let mut over_gen: Vec<u32> = vec![0; nlocals];
    let mut over_val: Vec<bool> = vec![false; nlocals];
    let mut bl_gen: Vec<u32> = vec![0; nlocals];
    let mut gen: u32 = 0;
    let mut oor_over: std::collections::HashMap<u32, bool> = std::collections::HashMap::new();
    let mut oor_bl: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut used_scratch: Vec<l_hir::LocalId> = Vec::new();
    for (bi, block) in f.blocks.iter().enumerate() {
        let _ = bi;
        gen = gen.wrapping_add(1);
        if gen == 0 {
            over_gen.fill(0);
            bl_gen.fill(0);
            gen = 1;
        }
        oor_over.clear();
        oor_bl.clear();
        // B3-R1（GAP-25）：不再每块 clone 整份位集。
        // B3-R5：`base = live_in[bi]` 改为**分块持久位集**（`LiveSet`，见 liveness 注释）；只读共享 +
        // 块内 StorageLive/StorageDead 的改动记在**稀疏覆盖表** `over` 里（HashMap：末次操作生效；
        // 入口块可能有 4 万个 StorageLive，不能用线性 find 的 Vec——那是 O(n²)）。
        let base: &LiveSet = &live_in[bi];

        for stmt in &block.stmts {
            match stmt {
                // 内联汇编不涉及局部变量，验证器无需检查
                Statement::Asm { .. } => {}

                Statement::StorageLive(id) => {
                    // 重复 live 只在**同一个块内**才算 bug：循环体每轮都会
                    // `StorageLive` 一次，回边把"已活跃"带回来是正常形状。
                    // 数据流不再按块序扫（P0-24），所以这里也不能拿它判重复。
                    let twice_in_block = mark_block_live(&mut bl_gen, gen, &mut oor_bl, id.0);
                    if twice_in_block {
                        diags.push(Diagnostic::error(
                            codes::MIR_DOUBLE_LIVE,
                            f.span,
                            format!("局部 `_{}` 被 StorageLive 了两次", id.0),
                        ));
                    }
                    set_over_gen(&mut over_gen, &mut over_val, gen, &mut oor_over, id.0, true);
                }
                Statement::StorageDead(id) => {
                    if !cur_live_gen(base, &over_gen, &over_val, gen, &oor_over, id.0) {
                        diags.push(Diagnostic::error(
                            codes::MIR_DEAD_NOT_LIVE,
                            f.span,
                            format!(
                                "`{}` 里局部 `_{}` 还没 StorageLive 就 StorageDead",
                                f.name, id.0
                            ),
                        ));
                    }
                    set_over_gen(
                        &mut over_gen,
                        &mut over_val,
                        gen,
                        &mut oor_over,
                        id.0,
                        false,
                    );
                }
                Statement::Assign { place, value } => {
                    // 3. place 的类型必须可查
                    let Some(place_ty) = place_ty(f, place, types) else {
                        diags.push(Diagnostic::error(
                            codes::MIR_BAD_TYPE,
                            f.span,
                            "赋值的左边类型未知".to_string(),
                        ));
                        continue;
                    };

                    // 4. 类型一致
                    // B10-R27（R67；GAP-03 A60）：Never（`!`）→ 任意期望类型是合法强制转换（Rust 同：
                    // `let x: i64 = diverge()` / `return diverge()` / `match` 的 never 分支）。此前
                    // lowering 已按期望类型建局部、但 RHS 仍为 Never → 严格相等检查报内部 E-MIR-MISMATCH；
                    // 这里放行 Never（codegen 对 llty="void" 的赋值不 store，见 l-codegen-llvm emit.rs R25/R27）。
                    if let Some(value_ty) = rvalue_ty(f, value, types) {
                        if value_ty != place_ty && !matches!(types.data(value_ty), TyData::Never) {
                            diags.push(Diagnostic::error(
                                codes::MIR_TYPE_MISMATCH,
                                f.span,
                                format!(
                                    "赋值两边类型不一致：左边 {:?}，右边 {:?}",
                                    place_ty, value_ty
                                ),
                            ));
                        }
                    }

                    // 5. 读之前必须 StorageLive
                    used_scratch.clear();
                    collect_used_locals(value, &mut used_scratch);
                    for &local in &used_scratch {
                        if !cur_live_gen(base, &over_gen, &over_val, gen, &oor_over, local.0) {
                            diags.push(Diagnostic::error(
                                codes::MIR_NOT_LIVE,
                                f.span,
                                format!(
                                    "`{}` 里局部 `_{}` 在 StorageLive 之前被使用",
                                    f.name, local.0
                                ),
                            ));
                        }
                    }
                }
                Statement::Panic => {}
                // GL-04a：Drop 的目标必须是需要析构的类型（String/Vec/含它们的聚合），
                // 且基址与下标局部在 drop 前必须 live。Copy/无资源类型禁止 Drop（D68-R4）。
                Statement::Drop { place } => {
                    let Some(place_ty) = place_ty(f, place, types) else {
                        diags.push(Diagnostic::error(
                            codes::MIR_BAD_TYPE,
                            f.span,
                            "Drop 的目标类型未知".to_string(),
                        ));
                        continue;
                    };
                    if !types.data(place_ty).needs_drop(types) {
                        diags.push(Diagnostic::error(
                            codes::MIR_BAD_DROP,
                            f.span,
                            format!(
                                "`{}` 的 Drop 目标类型 {:?} 不需要析构（Copy 或没有堆资源）",
                                f.name, place_ty
                            ),
                        ));
                    }
                    let mut used = vec![place.local];
                    for proj in &place.projections {
                        if let Projection::Index { index, .. } = proj {
                            used.push(*index);
                        }
                    }
                    for local in used {
                        if !cur_live_gen(base, &over_gen, &over_val, gen, &oor_over, local.0) {
                            diags.push(Diagnostic::error(
                                codes::MIR_NOT_LIVE,
                                f.span,
                                format!(
                                    "`{}` 里局部 `_{}` 在 StorageLive 之前被 Drop 使用",
                                    f.name, local.0
                                ),
                            ));
                        }
                    }
                }
            }
        }

        // 6. 跳转目标必须在范围内
        fn check_target(
            target: BlockId,
            block_count: u32,
            span: Span,
            diags: &mut Vec<Diagnostic>,
        ) {
            if target.0 >= block_count {
                diags.push(Diagnostic::error(
                    codes::MIR_BAD_BLOCK,
                    span,
                    format!("跳转到不存在的 bb{}", target.0),
                ));
            }
        }

        match &block.terminator {
            Terminator::Goto { target } => check_target(*target, block_count, f.span, diags),
            Terminator::SwitchInt {
                discriminant,
                targets,
                otherwise,
            } => {
                // 7. 判别式必须是整数
                if let Some(Operand::Copy(place)) = Some(discriminant) {
                    if let Some(ty) = place_ty(f, place, types) {
                        // `bool` 在 IR 里是 i8，可以直接当 switch 判别式
                        // 第 256 轮：`char` 字面量模式也用 SwitchInt（char 在 IR 里是 i32）。
                        if !matches!(
                            types.data(ty),
                            TyData::Int { .. } | TyData::Bool | TyData::Char
                        ) {
                            diags.push(Diagnostic::error(
                                codes::MIR_SWITCH_NOT_INT,
                                f.span,
                                "`switch` 的判别式不是整数".to_string(),
                            ));
                        }
                    }
                }

                // 8. targets 不能重复
                let mut seen = Vec::new();
                for (value, target) in targets {
                    if seen.contains(value) {
                        diags.push(Diagnostic::error(
                            codes::MIR_DUP_TARGET,
                            f.span,
                            format!("`switch` 的 {value} 出现了两次"),
                        ));
                    }
                    seen.push(*value);
                    check_target(*target, block_count, f.span, diags);
                }
                check_target(*otherwise, block_count, f.span, diags);
            }
            Terminator::Return { value } => {
                // B3-R9：`Return` 至多一个局部操作数 → 直接判，不再每块分配一个 Vec。
                if let Some(Operand::Copy(p) | Operand::Move(p)) = value {
                    if !cur_live_gen(base, &over_gen, &over_val, gen, &oor_over, p.local.0) {
                        diags.push(Diagnostic::error(
                            codes::MIR_NOT_LIVE,
                            f.span,
                            format!(
                                "`{}` 里局部 `_{}` 在 StorageLive 之前被使用",
                                f.name, p.local.0
                            ),
                        ));
                    }
                }
            }
            Terminator::Unreachable => {}
        }
    }

    // 9. 至少一个块（空函数体也要有入口）
    if f.blocks.is_empty() {
        diags.push(Diagnostic::error(
            codes::MIR_BAD_BLOCK,
            f.span,
            format!("函数 `{}` 没有任何基本块", f.name),
        ));
    }
}

/// CFG 上的活跃性数据流（P0-24）。
///
/// B3-R1：`live_in` 以 `Rc` 共享、worklist（只在 `live_in[b]`/`out[b]` 变化时传播）。
/// B3-R5：位集改**分块持久位集**（`LiveSet`，每 chunk 4096 位、只分配被改动的 chunk）；并跳过
/// 「无读/无 dead/无 drop 的 `unreachable` 汇合块」（panic/trap 块）——它们不参与活跃性传播。
/// `live_in[b][i]` = 进入 bb`b` 时局部 `_i` 是否**可能**已经 `StorageLive` 过
/// （在**某条**到达路径上）。用并集（may-live）而不是交集，原因：
///
/// - 循环体里 `StorageLive`、循环**出口块**里 `StorageDead` 是正常形状。
///   出口块的直接前驱是条件块，条件块的 `_x` 活跃来自回边 → 只有并集能把
///   "回边上活跃"传到出口块；交集会把这条合法路径判成"没 live 就 dead"。
/// - 代价是：某局部只在**部分**路径上 live 时，另一条路径上的读不会报错。
///   这是保守方向（漏报而不误报），比原来"按块序号线性扫"强：
///   **结果不再依赖块编号**，也就没有"块顺序变了验证结论就变"的隐患。
///
/// 想做到"必须活跃"需要先让降级把 `StorageDead` 放进它所在的作用域块，
/// 那是 MIR 形状的改进（记在 09 章 §8 的 TODO 里）。
fn liveness(f: &MirFn) -> Vec<LiveSet> {
    let n = f.blocks.len();
    let nlocals = f.locals.len();
    if n == 0 {
        return Vec::new();
    }
    let nc = live_chunk_count(nlocals);
    let empty = live_empty(nc);

    // B3-R5（GAP-25）：**无读 / 无 StorageDead / 无 Drop 的 `unreachable` 汇合块**（panic/trap 块）不参与活跃性。
    // 它们没有后继、也不校验任何 live 点；readall 40k 的 panic 块有 4 万个前驱——旧实现会把每个前驱的 7 个
    // 溢出检查临时槽并进它（集合并集越并越大、每个前驱都触发一次合并，≈2s）。跳过 sink 后，活跃性只沿真实
    // 数据流传播；sink 块自身的语句仍逐条验证（重复 StorageLive / 类型 / 读局部等），只是不依赖 live_in。
    let sink: Vec<bool> = f
        .blocks
        .iter()
        .map(|b| matches!(b.terminator, Terminator::Unreachable) && !block_uses_liveness(b))
        .collect();

    // B3-R10（GAP-25）：**扁平边表**（CSR）替代 `preds: Vec<Vec<usize>>` / `succs: Vec<Vec<usize>>` +
    // 每块 `successors()` 的 Vec 分配（readall 40k 块原来 ≈12 万次小分配）：
    // - `has_pred[ti]`：任意入边（含指向 sink 的边）→ 只用于判「不可达块」（无前驱）打 `global` 底；
    // - `succ_off/succ_flat`：**有效后继**（排除 sink 目标；与旧 `succs` 一致）。
    let mut has_pred = vec![false; n];
    let mut succ_count: Vec<usize> = vec![0; n];
    let mut tmp: Vec<BlockId> = Vec::new();
    for (bi, b) in f.blocks.iter().enumerate() {
        tmp.clear();
        push_successors(&b.terminator, &mut tmp);
        for t in &tmp {
            let ti = t.0 as usize;
            if ti < n {
                has_pred[ti] = true;
                if !sink[ti] {
                    succ_count[bi] += 1;
                }
            }
        }
    }
    let mut succ_off = vec![0usize; n + 1];
    for bi in 0..n {
        succ_off[bi + 1] = succ_off[bi] + succ_count[bi];
    }
    let mut succ_flat: Vec<usize> = vec![0; succ_off[n]];
    let mut cursor = succ_off.clone();
    for (bi, b) in f.blocks.iter().enumerate() {
        tmp.clear();
        push_successors(&b.terminator, &mut tmp);
        for t in &tmp {
            let ti = t.0 as usize;
            if ti < n && !sink[ti] {
                succ_flat[cursor[bi]] = ti;
                cursor[bi] += 1;
            }
        }
    }
    drop(tmp);
    drop(cursor);

    // 「全函数可能活跃」：只要函数里**任何地方** StorageLive 过就算。用它给**不可达块**打底——
    // 死代码里的配平 `StorageDead`（`emit_return` 在不可达路径上生成的）没有定义良好的活跃性；
    // 现在显式声明"不可达块按全局活跃处理"，结论仍与块顺序无关。
    // B3-R10：**没有不可达块时不必扫全函数建 `global`**（readall 40k 的 main 全是可达块 → 省 ~18ms）。
    let need_global = (1..n).any(|bi| !has_pred[bi]);
    let global: LiveSet = if need_global {
        let mut gmasks: std::collections::HashMap<usize, LiveChunk> =
            std::collections::HashMap::new();
        for block in &f.blocks {
            for stmt in &block.stmts {
                if let Statement::StorageLive(id) = stmt {
                    let i = id.0 as usize;
                    let ci = i / LIVE_CHUNK_BITS;
                    if ci < nc {
                        let m = gmasks.entry(ci).or_insert([0u64; LIVE_CHUNK_WORDS]);
                        m[(i % LIVE_CHUNK_BITS) / 64] |= 1u64 << (i % 64);
                    }
                }
            }
        }
        Rc::new(
            (0..nc)
                .map(|ci| Rc::new(gmasks.get(&ci).copied().unwrap_or([0u64; LIVE_CHUNK_WORDS])))
                .collect(),
        )
    } else {
        Rc::clone(&empty)
    };

    // 全部从 ⊥ 开始；不可达块（无前驱）用 `global` 打底；入口固定 ⊥。
    let mut live_in: Vec<LiveSet> = vec![Rc::clone(&empty); n];
    if need_global {
        for bi in 1..n {
            if !has_pred[bi] {
                live_in[bi] = Rc::clone(&global);
            }
        }
    }

    // B3-R10（GAP-25 P0）：**单遍单队列 worklist**（取代「先全量算初始 out + 再传播」的两遍）：
    // - 旧实现：先对每个块 `out[bi] = transfer(live_in[bi])`（readall 40k 次 transfer），再从初始 out 出发
    //   传播（又 40k 次 transfer）→ 80k 次 transfer；且要维护 `out: Vec<LiveSet>`。
    // - 现在：队列按块序（0,1,…,n-1）弹出；弹出时用**当前** `live_in[bi]` 算 `out = transfer(live_in[bi])`，
    //   非空则并入后继的 `live_in`；后继若有有效后继且不在队列 → 入队（稍后用更新后的 live_in 重算 out）。
    //   链式 CFG（readall）每块只弹一次/算一次 transfer → 40k 次（省一半）；循环/回边仍按需重算到不动点。
    //   语义不变：may-live 并集（`live_in[s] = ∪ out[p]`）、入口 ⊥、不可达块 `global` 打底、sink 不作传播目标。
    let mut in_queue = vec![false; n];
    let mut queue: Vec<usize> = Vec::with_capacity(n);
    // B3-R11（GAP-25）：transfer 的净操作列表 scratch（跨块复用；readall 40k 块省 4 万次 Vec 分配）。
    let mut ops_scratch: Vec<(u32, bool)> = Vec::new();
    for bi in (0..n).rev() {
        if succ_count[bi] > 0 {
            queue.push(bi);
            in_queue[bi] = true;
        }
    }
    while let Some(bi) = queue.pop() {
        in_queue[bi] = false;
        let out = transfer_shared(f, bi, &live_in[bi], &mut ops_scratch);
        // B3-R14（GAP-25 P0）：空 `out` 快速跳过改成 **O(1) 的 `Rc::ptr_eq(&out, &empty)`**。
        // 旧 `live_is_empty(&out)` 对稠密位集**从末尾 chunk 扫到最后一个非零**——readall 40k 的活跃 v_i 在低位
        // chunk（0..9），临时槽在高位；大量块末尾是空 chunk → 每次 79×64 字 ≈ 5k 字读取 × 4 万块 ≈ **2 亿次读**
        // （临时插桩实测 loop 347ms 中 228ms 在这；改 O(1) 后 loop 125ms、liveness 329→131ms）。
        // 语义不变：`out` 若为空但非 `empty` 同一份（新建的空稀疏/空稠密），也照常走下面传播——
        // `live_compare` 给 `b_extra=false` → 不并入、不入队；`out` 与 `empty` 同一份才短路。
        if Rc::ptr_eq(&out, &empty) {
            continue;
        }
        let (lo, hi) = (succ_off[bi], succ_off[bi + 1]);
        for &si in &succ_flat[lo..hi] {
            // 入口（块 0）固定 ⊥，不接受回边并入。
            if si == 0 {
                continue;
            }
            // 已是同一份集合 → 无变化。
            if Rc::ptr_eq(&out, &live_in[si]) {
                continue;
            }
            // 若 `live_in[si]` 为空（与 empty 同一份）→ 直接共享 `out`（O(1)）。
            if Rc::ptr_eq(&live_in[si], &empty) {
                live_in[si] = Rc::clone(&out);
            } else {
                // 子集/超集快速判断（只比较 Rc 不同的 chunk；内容相同的 chunk 直接跳过）。
                let (cur_has_extra, ob_has_extra) = live_compare(&live_in[si], &out);
                if !ob_has_extra {
                    continue; // out[b] ⊆ live_in[s]：无变化
                }
                if !cur_has_extra {
                    // live_in[s] ⊆ out[b]：直接替换为共享的 out[b]。
                    live_in[si] = Rc::clone(&out);
                } else {
                    live_in[si] = live_union(&live_in[si], &out);
                }
            }
            // `live_in[si]` 变了 → 有有效后继才重算 `out[si]`（入队；稍后用新 live_in 计算）。
            if succ_count[si] > 0 && !in_queue[si] {
                in_queue[si] = true;
                queue.push(si);
            }
        }
    }
    live_in
}

/// 块 `bi` 的 transfer：`out = (live_in 应用块内 StorageLive/StorageDead)`。
/// **净效果为 0**（如临时槽 live+dead 配平）→ 直接共享 `base`（零拷贝）；否则只分配被改动的 chunk。
/// B3-R11（GAP-25）：净操作列表写进调用方复用的 `scratch`（liveness 跨块复用同一份 Vec；零分配）。
fn transfer_shared(
    f: &MirFn,
    bi: usize,
    base: &LiveSet,
    scratch: &mut Vec<(u32, bool)>,
) -> LiveSet {
    let stmts = &f.blocks[bi].stmts;
    // 净操作（末次操作生效）：local → 最终是否 live。
    // B3-R9（GAP-25）：小块（≤128 条语句，绝大多数块）用**线性 Vec** 去重（每块 ~≤10 个 StorageLive/
    // Dead → 不建 HashMap、零哈希）；大块（入口/数万 StorageLive）才用 HashMap，避免 O(n²)。
    let nstmts = stmts.len();
    scratch.clear();
    if nstmts <= 128 {
        for stmt in stmts {
            let (id, val) = match stmt {
                Statement::StorageLive(id) => (id.0, true),
                Statement::StorageDead(id) => (id.0, false),
                _ => continue,
            };
            if let Some(e) = scratch.iter_mut().find(|(i, _)| *i == id) {
                e.1 = val;
            } else {
                scratch.push((id, val));
            }
        }
    } else {
        let mut m: std::collections::HashMap<u32, bool> = std::collections::HashMap::new();
        for stmt in stmts {
            let (id, val) = match stmt {
                Statement::StorageLive(id) => (id.0, true),
                Statement::StorageDead(id) => (id.0, false),
                _ => continue,
            };
            m.insert(id, val);
        }
        scratch.extend(m);
    }
    let mut changed = false;
    for &(id, val) in scratch.iter() {
        if live_has(base, id) != val {
            changed = true;
            break;
        }
    }
    if !changed {
        return Rc::clone(base);
    }
    live_apply(base, scratch)
}

/// B3-R9（GAP-25）：代数覆盖表里的当前活跃性——本块内写过（`over_gen[i] == gen`）→ 取 `over_val[i]`；
/// 否则查 `base` 位集。越界局部（畸形 MIR）走 `oor` 回退（语义同旧 HashMap）。
fn cur_live_gen(
    base: &LiveSet,
    over_gen: &[u32],
    over_val: &[bool],
    gen: u32,
    oor: &std::collections::HashMap<u32, bool>,
    local: u32,
) -> bool {
    let i = local as usize;
    if i < over_gen.len() {
        if over_gen[i] == gen {
            over_val[i]
        } else {
            live_has(base, local)
        }
    } else if let Some(v) = oor.get(&local) {
        *v
    } else {
        live_has(base, local)
    }
}

/// 代数覆盖表置位（同一局部多次操作 → 末次生效）。
fn set_over_gen(
    over_gen: &mut [u32],
    over_val: &mut [bool],
    gen: u32,
    oor: &mut std::collections::HashMap<u32, bool>,
    local: u32,
    value: bool,
) {
    let i = local as usize;
    if i < over_gen.len() {
        over_gen[i] = gen;
        over_val[i] = value;
    } else {
        oor.insert(local, value);
    }
}

/// 块内 `StorageLive` 记账（B3-R9 代数表）：返回 `true` = 本块已 live 过（重复 StorageLive）；
/// 越界局部回退 `oor` HashSet（语义同旧实现）。
fn mark_block_live(
    bl_gen: &mut [u32],
    gen: u32,
    oor: &mut std::collections::HashSet<u32>,
    local: u32,
) -> bool {
    let i = local as usize;
    if i < bl_gen.len() {
        if bl_gen[i] == gen {
            true
        } else {
            bl_gen[i] = gen;
            false
        }
    } else {
        !oor.insert(local)
    }
}

// ---------------------------------------------------------------------------------------------
// B3-R5（GAP-25）：分块持久位集（chunked persistent bitset）
//
// `LiveSet = Rc<Vec<Rc<[u64; 256]>>>`：每 chunk 16384 位（256 字；B3-R14 起由 64 字加宽）。chunk 用 `Rc`
// 共享：transfer/union 只分配被改动的 chunk，其余 chunk 直接复用 Rc（与 B3-R1 的整份 `Rc<Vec<u64>>` 相比，
// 链式 CFG 上每块只克隆 chunk 指针数组 + 1–2 个 chunk，而不是整份位集）。
// ---------------------------------------------------------------------------------------------

/// B3-R14（GAP-25）：chunk 宽 64→**256 字**（16384 位；readall 40k 的 79 chunk → 20 chunk）：
/// - 每 transfer 克隆 chunk 指针数组的 Rc 数 79→20（chain 链上 transfer 是 liveness 主体：实测 120→94ms）；
/// - 代价是改动的 chunk 拷贝 512B→2KB/个（2 个 → +3KB/transfer ≈ 120MB）；实测 256 字最优：
///   512 字（10 chunk）时拷贝成本反超 → transfer 131ms、总耗时 2.44s（比 64 字的 2.42 还差）。
///
/// 小函数（≤16384 局部）仍是 1 个 chunk。
const LIVE_CHUNK_WORDS: usize = 256;
const LIVE_CHUNK_BITS: usize = LIVE_CHUNK_WORDS * 64;

type LiveChunk = [u64; LIVE_CHUNK_WORDS];
type LiveSet = Rc<Vec<Rc<LiveChunk>>>;

fn live_chunk_count(nlocals: usize) -> usize {
    nlocals.div_ceil(LIVE_CHUNK_BITS)
}

fn live_empty(nc: usize) -> LiveSet {
    // 空集的所有 chunk 都共享同一份全零 chunk（刻意 `Rc::clone`，不是每元素新建）。
    let zero: Rc<LiveChunk> = Rc::new([0u64; LIVE_CHUNK_WORDS]);
    Rc::new(vec![Rc::clone(&zero); nc])
}

fn live_has(set: &LiveSet, local: u32) -> bool {
    let i = local as usize;
    let ci = i / LIVE_CHUNK_BITS;
    let Some(chunk) = set.get(ci) else {
        return false;
    };
    (chunk[(i % LIVE_CHUNK_BITS) / 64] & (1u64 << (i % 64))) != 0
}

/// 把净操作（末次生效）应用到 `base`：只 clone 被改动的 chunk；净变化为 0 → 共享 `base`。
/// B3-R9（GAP-25）：`ops` 是**去重后的 (local, live) 列表**；小块（≤256 个净操作，绝大多数块）线性
/// 分组（不建 HashMap）；大块（入口/数万 StorageLive）才用 HashMap 分组，避免线性 find 的 O(n²)。
fn live_apply(base: &LiveSet, ops: &[(u32, bool)]) -> LiveSet {
    let nc = base.len();
    let mut changed = false;
    let mut chunks: Vec<Rc<LiveChunk>> = (**base).clone();
    if ops.len() <= 32 {
        // B3-R11（GAP-25）：小 ops（绝大多数块：≤32 个净操作）**直接按 chunk 就地处理**——不建
        // `chunk_lists` 外层 Vec、也不给每个 chunk 建内层 Vec（旧实现每 transfer ≈2-3 次小分配）。
        // `done` 标记（[bool;32] 栈上）跳过已并入当前 chunk 的 op；越界 chunk 的 op 直接标记跳过。
        let mut done = [false; 32];
        for i in 0..ops.len() {
            if done[i] {
                continue;
            }
            let (id, _) = ops[i];
            let ci = id as usize / LIVE_CHUNK_BITS;
            if ci >= nc {
                done[i] = true;
                continue;
            }
            let cur: &LiveChunk = &base[ci];
            let mut next = *cur;
            for j in i..ops.len() {
                if done[j] {
                    continue;
                }
                let (id2, val) = ops[j];
                if (id2 as usize) / LIVE_CHUNK_BITS != ci {
                    continue;
                }
                done[j] = true;
                let pos = id2 as usize % LIVE_CHUNK_BITS;
                let w = pos / 64;
                let bit = 1u64 << (pos % 64);
                if val {
                    next[w] |= bit;
                } else {
                    next[w] &= !bit;
                }
            }
            if next != *cur {
                changed = true;
                chunks[ci] = Rc::new(next);
            }
        }
    } else {
        let mut chunk_lists: Vec<(usize, Vec<(u32, bool)>)> = Vec::new();
        if ops.len() <= 256 {
            for &(id, val) in ops {
                let ci = id as usize / LIVE_CHUNK_BITS;
                if ci >= nc {
                    continue;
                }
                if let Some(e) = chunk_lists.iter_mut().find(|(c, _)| *c == ci) {
                    e.1.push((id, val));
                } else {
                    chunk_lists.push((ci, vec![(id, val)]));
                }
            }
        } else {
            let mut by_chunk: std::collections::HashMap<usize, Vec<(u32, bool)>> =
                std::collections::HashMap::new();
            for &(id, val) in ops {
                let ci = id as usize / LIVE_CHUNK_BITS;
                if ci < nc {
                    by_chunk.entry(ci).or_default().push((id, val));
                }
            }
            chunk_lists = by_chunk.into_iter().collect();
        }
        for (ci, list) in chunk_lists {
            let cur: &LiveChunk = &base[ci];
            let mut next = *cur;
            for (id, val) in list {
                let i = id as usize % LIVE_CHUNK_BITS;
                let w = i / 64;
                let bit = 1u64 << (i % 64);
                if val {
                    next[w] |= bit;
                } else {
                    next[w] &= !bit;
                }
            }
            if next != *cur {
                changed = true;
                chunks[ci] = Rc::new(next);
            }
        }
    }
    if !changed {
        return Rc::clone(base);
    }
    Rc::new(chunks)
}

/// 并集：Rc 相同或单边包含的 chunk 直接共享；只有真交叉才分配新 chunk。
fn live_union(a: &LiveSet, b: &LiveSet) -> LiveSet {
    let mut chunks: Vec<Rc<LiveChunk>> = (**a).clone();
    let mut changed = false;
    for i in 0..a.len() {
        if Rc::ptr_eq(&a[i], &b[i]) {
            continue;
        }
        let x: &LiveChunk = &a[i];
        let y: &LiveChunk = &b[i];
        let mut merged = *x;
        for w in 0..LIVE_CHUNK_WORDS {
            merged[w] |= y[w];
        }
        if merged == *x {
            continue;
        }
        if merged == *y {
            chunks[i] = Rc::clone(&b[i]);
        } else {
            chunks[i] = Rc::new(merged);
        }
        changed = true;
    }
    if !changed {
        return Rc::clone(a);
    }
    Rc::new(chunks)
}

/// 一次扫描判子集/超集：返回 `(a_has_extra, b_has_extra)`（a 有而 b 没有；b 有而 a 没有）。
/// Rc 相同的 chunk 直接跳过（链上绝大多数 chunk 共享）。
fn live_compare(a: &LiveSet, b: &LiveSet) -> (bool, bool) {
    let mut a_extra = false;
    let mut b_extra = false;
    for i in 0..a.len() {
        if Rc::ptr_eq(&a[i], &b[i]) {
            continue;
        }
        let x: &LiveChunk = &a[i];
        let y: &LiveChunk = &b[i];
        for w in 0..LIVE_CHUNK_WORDS {
            if (x[w] & !y[w]) != 0 {
                a_extra = true;
            }
            if (y[w] & !x[w]) != 0 {
                b_extra = true;
            }
            if a_extra && b_extra {
                return (true, true);
            }
        }
    }
    (a_extra, b_extra)
}

/// B3-R5：块内是否存在**依赖 `live_in`** 的验证点（读局部 / StorageDead / Drop）。
/// `StorageLive`、`Panic`、`Asm`、无实参终结符（`Unreachable`）都不依赖；`Assign` 只看右值读的局部
/// （与验证循环一致：它只用 `used_locals(value)` 判读）。
fn block_uses_liveness(block: &BasicBlock) -> bool {
    let mut scratch: Vec<l_hir::LocalId> = Vec::new();
    for stmt in &block.stmts {
        match stmt {
            Statement::StorageDead(_) | Statement::Drop { .. } => return true,
            Statement::Assign { value, .. } => {
                scratch.clear();
                collect_used_locals(value, &mut scratch);
                if !scratch.is_empty() {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// 终结符的出边（追加进调用方复用的 `out`；B3-R10：liveness 构建边表/别的热路径不再每块分配 Vec）。
fn push_successors(term: &Terminator, out: &mut Vec<BlockId>) {
    match term {
        Terminator::Goto { target } => out.push(*target),
        Terminator::SwitchInt {
            targets, otherwise, ..
        } => {
            for (_, t) in targets {
                out.push(*t);
            }
            out.push(*otherwise);
        }
        Terminator::Return { .. } | Terminator::Unreachable => {}
    }
}

/// 终结符的出边（便捷包装；保留给非热路径调用方）。
fn successors(term: &Terminator) -> Vec<BlockId> {
    let mut out = Vec::new();
    push_successors(term, &mut out);
    out
}
/// place 的最内层类型。
fn place_ty(f: &MirFn, place: &Place, _types: &TypeTable) -> Option<TyId> {
    let mut ty = f.locals.get(place.local.0 as usize)?.ty;
    for proj in &place.projections {
        ty = match proj {
            Projection::Field { ty, .. } => *ty,
            Projection::Index { elem, .. } => *elem,
            Projection::Deref { ty } => *ty,
        };
    }
    Some(ty)
}

fn rvalue_ty(f: &MirFn, rv: &Rvalue, types: &TypeTable) -> Option<TyId> {
    match rv {
        // 溢出标志是 bool
        Rvalue::OverflowFlag { .. } => bool_ty(types),
        Rvalue::Repeat { ty, .. } => Some(*ty),
        // GL-04c M1：隐藏布局构造的结果类型
        Rvalue::MakeHidden { ty, .. } => Some(*ty),
        // GL-04c M1：spin_lock 结果类型 = SpinGuard<T>
        Rvalue::SpinAcquire { ty, .. } => Some(*ty),
        Rvalue::CallOnce { ty, .. } => Some(*ty),
        Rvalue::OnceGet { ty, .. } => Some(*ty),
        Rvalue::GlobalAddr { .. } => None,
        Rvalue::PtrOffset { .. } => None,
        Rvalue::Use(place) => place_ty(f, place, types),
        Rvalue::Const(ConstValue::Int { ty, .. }) => Some(*ty),
        Rvalue::Const(ConstValue::Float { ty, .. }) => Some(*ty),
        Rvalue::Const(ConstValue::Bool(_)) => bool_ty(types),
        Rvalue::Const(ConstValue::Char(_)) => char_ty(types),
        Rvalue::Const(ConstValue::Unit) => unit_ty(types),
        // D67：vtable 地址是不透明指针常量（类型不需要在验证器里表达）
        Rvalue::Const(ConstValue::Vtable { .. }) => None,
        // D67 S3：闭包 code 指针同理（不透明函数指针常量）
        Rvalue::Const(ConstValue::FnPtr(_)) => None,
        // D67 S3c：dyn Fn 的 vtable 地址（不透明指针常量）
        Rvalue::Const(ConstValue::FnVtable { .. }) => None,
        Rvalue::Binary { ty, .. }
        | Rvalue::BinaryUnchecked { ty, .. }
        | Rvalue::Unary { ty, .. }
        | Rvalue::Cast { ty, .. }
        | Rvalue::Aggregate { ty, .. }
        | Rvalue::Ref { ty, .. }
        | Rvalue::EnumPayload { ty, .. } => Some(*ty),
        Rvalue::EnumPayloadRef { ret, .. } => Some(*ret),
        Rvalue::Call { ret, .. } => Some(*ret),
        Rvalue::AtomicLoad { ty, .. } => Some(*ty),
        Rvalue::AtomicStore { ret, .. } => Some(*ret),
        Rvalue::AtomicRmw { ty, .. } => Some(*ty),
        Rvalue::AtomicCmpxchg { ty, .. } => Some(*ty),
        Rvalue::Alloc { ret, .. } => Some(*ret),
        Rvalue::AllocZeroed { ret, .. } => Some(*ret),
        Rvalue::StrLit { ty, .. } => Some(*ty),
        Rvalue::Format { ret, .. } | Rvalue::Print { ret, .. } | Rvalue::Kprint { ret, .. } => {
            Some(*ret)
        }
        Rvalue::FormatInto { ret, .. } => Some(*ret),
        Rvalue::StringNew { ty, .. } => Some(*ty),
        Rvalue::VecNew { ty, .. } => Some(*ty),
        Rvalue::HashMapNew { ty, .. }
        | Rvalue::HashMapWithCapacity { ty, .. }
        | Rvalue::HashMapTryWithCapacity { ty, .. } => Some(*ty),
        Rvalue::HashMapInsert { ret, .. }
        | Rvalue::HashMapTryInsert { ret, .. }
        | Rvalue::HashMapGet { ret, .. }
        | Rvalue::HashMapContains { ret, .. }
        | Rvalue::HashMapRemove { ret, .. }
        | Rvalue::HashMapLen { ret, .. }
        | Rvalue::HashMapClear { ret, .. }
        | Rvalue::HashMapCapacity { ret, .. }
        | Rvalue::HashMapReserve { ret, .. }
        | Rvalue::HashMapKeys { ret, .. }
        | Rvalue::HashMapValues { ret, .. }
        | Rvalue::HashMapEntries { ret, .. }
        | Rvalue::HashMapGetOrInsert { ret, .. }
        | Rvalue::HashMapShrinkToFit { ret, .. }
        | Rvalue::HashMapTryReserve { ret, .. } => Some(*ret),
        Rvalue::BoxNew { ty, .. } | Rvalue::BoxTryNew { ty, .. } => Some(*ty),
        Rvalue::BoxTake { ty, .. } => Some(*ty),
        Rvalue::UserPtrFrom { ty, .. } => Some(*ty),
        Rvalue::UserPtrAddr { ret, .. } => Some(*ret),
        Rvalue::UserSliceAddr { ret, .. } => Some(*ret),
        Rvalue::UserSliceFrom { ty, .. } => Some(*ty),
        Rvalue::UserCopyIn { ret, .. } | Rvalue::UserCopyOut { ret, .. } => Some(*ret),
        Rvalue::UserReadChecked { ret, .. } | Rvalue::UserWriteChecked { ret, .. } => Some(*ret),
        Rvalue::UserReadBytesChecked { ret, .. } | Rvalue::UserWriteBytesChecked { ret, .. } => {
            Some(*ret)
        }
        Rvalue::UserPtrInRange { ret, .. } | Rvalue::UserSliceInRange { ret, .. } => Some(*ret),
        Rvalue::FnAddr { .. } => None,
        Rvalue::NullPtr => None,
        Rvalue::Fence { ret, .. } => Some(*ret),
        Rvalue::Transparent { ret, .. } => Some(*ret),
        Rvalue::CapFromRaw { ret, .. } => Some(*ret),
        Rvalue::CapMmioRead { ret, .. } => Some(*ret),
        Rvalue::CapMmioWrite { ret, .. } => Some(*ret),
        Rvalue::CapDerive { ret, .. } => Some(*ret),
        Rvalue::CapRevoke { ret, .. } => Some(*ret),
        Rvalue::CapValid { ret, .. } => Some(*ret),
        Rvalue::VolatileRead { ret, .. } => Some(*ret),
        Rvalue::VolatileWrite { ret, .. } => Some(*ret),
        Rvalue::VecLen { ret, .. } => Some(*ret),
        Rvalue::VecFree { ret, .. } => Some(*ret),
        Rvalue::MemReplace { ty, .. } => Some(*ty),
        Rvalue::MemSwap { ret, .. } => Some(*ret),
        Rvalue::VecPush { ret, .. } => Some(*ret),
        Rvalue::VecTryPush { ret, .. } => Some(*ret),
        Rvalue::VecExtend { ret, .. } => Some(*ret),
        Rvalue::VecGet { ret, .. } => Some(*ret),
        Rvalue::VecPop { ret, .. } => Some(*ret),
        Rvalue::VecTake { ret, .. } => Some(*ret),
        Rvalue::VecAlive { ret, .. } => Some(*ret),
        Rvalue::VecCompact { ret, .. } => Some(*ret),
        Rvalue::VecSet { ret, .. } => Some(*ret),
        Rvalue::VecClear { ret, .. } => Some(*ret),
        Rvalue::VecInsert { ret, .. } => Some(*ret),
        Rvalue::VecRemove { ret, .. } => Some(*ret),
        Rvalue::VecReverse { ret, .. } => Some(*ret),
        Rvalue::VecDrain { ret, .. } => Some(*ret),
        Rvalue::VecTruncate { ret, .. } => Some(*ret),
        Rvalue::VecRetain { ret, .. } => Some(*ret),
        Rvalue::VecSwapRemove { ret, .. } => Some(*ret),
        Rvalue::VecSort { ret, .. } => Some(*ret),
        Rvalue::VecContains { ret, .. } => Some(*ret),
        Rvalue::VecPosition { ret, .. } => Some(*ret),
        Rvalue::VecBinarySearch { ret, .. } => Some(*ret),
        Rvalue::VecCapacity { ret, .. } => Some(*ret),
        Rvalue::VecReserve { ret, .. } => Some(*ret),
        Rvalue::VecTryReserve { ret, .. } => Some(*ret),
        Rvalue::VecShrinkToFit { ret, .. } => Some(*ret),
        Rvalue::VecWithCapacity { ty, .. } => Some(*ty),
        Rvalue::VecTryWithCapacity { ty, .. } => Some(*ty),
        Rvalue::VecSlice { ret, .. } => Some(*ret),
        Rvalue::StrToOwned { ty, .. }
        | Rvalue::StrTryToOwned { ty, .. }
        | Rvalue::StringFromUtf8 { ty, .. } => Some(*ty),
        Rvalue::StringLen { ret, .. } | Rvalue::StringCapacity { ret, .. } => Some(*ret),
        Rvalue::StrFromString { ret, .. } => Some(*ret),
        Rvalue::AssertSeq { ret, .. } => Some(*ret),
        Rvalue::StringFree { ret, .. } => Some(*ret),
        Rvalue::StringPushStr { ret, .. } => Some(*ret),
        Rvalue::StringTryPushStr { ret, .. } => Some(*ret),
        Rvalue::StringTryWithCapacity { ty, .. } => Some(*ty),
        Rvalue::StringWithCapacity { ret, .. } => Some(*ret),
        Rvalue::StringReserve { ret, .. }
        | Rvalue::StringTryReserve { ret, .. }
        | Rvalue::StringClear { ret, .. }
        | Rvalue::StringPushChar { ret, .. }
        | Rvalue::StringTryPushChar { ret, .. }
        | Rvalue::StringTruncate { ret, .. }
        | Rvalue::StringTryTruncate { ret, .. }
        | Rvalue::StringShrinkToFit { ret, .. }
        | Rvalue::StringPop { ret, .. }
        | Rvalue::StringRemove { ret, .. }
        | Rvalue::StringInsert { ret, .. } => Some(*ret),
        Rvalue::StrEq { ret, .. } => Some(*ret),
        Rvalue::StrGet { ty, .. } => Some(*ty),
        Rvalue::StrFromUtf8 { ty, .. } => Some(*ty),
        Rvalue::StrCmp { ret, .. } => Some(*ret),
        Rvalue::EnumEq { ret, .. } => Some(*ret),
        Rvalue::StrPred { ret, .. }
        | Rvalue::StrFind { ret, .. }
        | Rvalue::StrRfind { ret, .. }
        | Rvalue::StrTrim { ret, .. }
        | Rvalue::StrTrimStart { ret, .. }
        | Rvalue::StrTrimEnd { ret, .. }
        | Rvalue::StrIsCharBoundary { ret, .. }
        | Rvalue::StrReplace { ret, .. }
        | Rvalue::StrReverse { ret, .. } => Some(*ret),
        Rvalue::StringEq { ret, .. } => Some(*ret),
        Rvalue::StringEqStr { ret, .. } => Some(*ret),
        Rvalue::Free { ret, .. } => Some(*ret),
        Rvalue::EnumTag { .. } => None,
        Rvalue::Asm { .. } => unit_ty(types),
    }
}

fn bool_ty(types: &TypeTable) -> Option<TyId> {
    find_ty(types, |d| matches!(d, TyData::Bool))
}
fn char_ty(types: &TypeTable) -> Option<TyId> {
    find_ty(types, |d| matches!(d, TyData::Char))
}
fn unit_ty(types: &TypeTable) -> Option<TyId> {
    find_ty(types, |d| matches!(d, TyData::Unit))
}

fn find_ty(types: &TypeTable, pred: impl Fn(&TyData) -> bool) -> Option<TyId> {
    (0..types.len())
        .map(|i| TyId(i as u32))
        .find(|id| pred(types.data(*id)))
}

/// GL-11b 主线 R23（2026-12-19）：Rvalue 里**被读/用到的局部**（NLL 活跃性分析复用）。
///
/// 覆盖所有 Rvalue 变体（与 MIR 验证器同一份遍历，避免 NLL 与验证器漂移）；只收根局部
/// （`place.local` / 操作数局部），不收 Projection::Index 的下标局部——NLL 只关心**引用持有者**
/// 局部是否还活着，下标局部是整数、不会是引用持有者。保守方向：宁可多算 use，不误释放借用。
pub fn rvalue_used_locals(rv: &Rvalue) -> Vec<l_hir::LocalId> {
    used_locals(rv)
}

pub fn used_locals(rv: &Rvalue) -> Vec<l_hir::LocalId> {
    let mut out = Vec::new();
    collect_used_locals(rv, &mut out);
    out
}

/// B3-R9（GAP-25）：`used_locals` 的**无分配**版本——把读到的局部追加进调用方复用的 `out`（验证循环/
/// liveness 逐块复用同一份 `Vec`，避免每语句一次 `Vec` 分配）。
fn collect_used_locals(rv: &Rvalue, out: &mut Vec<l_hir::LocalId>) {
    let mut take_place = |p: &Place| out.push(p.local);
    match rv {
        Rvalue::Repeat { .. } => {}
        Rvalue::GlobalAddr { .. } => {}
        Rvalue::BoxNew { value, .. }
        | Rvalue::BoxTryNew { value, .. }
        | Rvalue::BoxTake { value, .. } => collect_operand(value, out),
        // GL-04c M1：隐藏布局构造读 payload（若有）
        Rvalue::MakeHidden { payload, .. } => {
            if let Some(v) = payload {
                collect_operand(v, out);
            }
        }
        // GL-04c M1：spin_lock 读 ptr 操作数
        Rvalue::SpinAcquire { ptr, .. } => collect_operand(ptr, out),
        Rvalue::CallOnce { once, .. } => collect_operand(once, out),
        Rvalue::OnceGet { once, .. } => collect_operand(once, out),
        Rvalue::UserPtrFrom { addr, .. } => collect_operand(addr, out),
        Rvalue::UserPtrAddr { ptr, .. } => collect_operand(ptr, out),
        Rvalue::UserSliceAddr { slice, .. } => collect_operand(slice, out),
        Rvalue::UserSliceFrom { addr, len, .. } => {
            collect_operand(addr, out);
            collect_operand(len, out);
        }
        Rvalue::UserCopyIn { dst, src, .. } | Rvalue::UserCopyOut { dst, src, .. } => {
            collect_operand(dst, out);
            collect_operand(src, out);
        }
        // GAP-07 新一批 R2：checked 单元素用户内存读/写操作数
        Rvalue::UserReadChecked {
            slice,
            index,
            out: out_op,
            ..
        } => {
            collect_operand(slice, out);
            collect_operand(index, out);
            collect_operand(out_op, out);
        }
        Rvalue::UserWriteChecked {
            slice,
            index,
            value,
            ..
        } => {
            collect_operand(slice, out);
            collect_operand(index, out);
            collect_operand(value, out);
        }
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
            collect_operand(slice, out);
            collect_operand(offset, out);
            collect_operand(len, out);
            collect_operand(buf, out);
        }
        Rvalue::UserPtrInRange { ptr, .. } => collect_operand(ptr, out),
        Rvalue::UserSliceInRange { slice, .. } => collect_operand(slice, out),
        Rvalue::PtrOffset { base, index, .. } => {
            collect_operand(base, out);
            collect_operand(index, out);
        }
        Rvalue::OverflowFlag { lhs, rhs, .. } => {
            collect_operand(lhs, out);
            collect_operand(rhs, out);
        }
        Rvalue::Use(p) => take_place(p),
        Rvalue::Binary { lhs, rhs, .. } | Rvalue::BinaryUnchecked { lhs, rhs, .. } => {
            collect_operand(lhs, out);
            collect_operand(rhs, out);
        }
        Rvalue::EnumEq { a, b, .. } => {
            collect_operand(a, out);
            collect_operand(b, out);
        }
        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => {
            collect_operand(operand, out);
        }
        Rvalue::Aggregate { fields, .. } => {
            for f in fields {
                collect_operand(f, out);
            }
        }
        Rvalue::Ref { place, .. } => take_place(place),
        Rvalue::EnumTag { place, .. }
        | Rvalue::EnumPayload { place, .. }
        | Rvalue::EnumPayloadRef { place, .. } => take_place(place),
        Rvalue::Call { callee, args, .. } => {
            if let crate::mir::Callee::Indirect { ptr } = callee {
                collect_operand(ptr, out);
            }
            for a in args {
                collect_operand(a, out);
            }
        }
        Rvalue::Const(_) | Rvalue::Asm { .. } => {}
        Rvalue::AtomicLoad { ptr, .. } => collect_operand(ptr, out),
        Rvalue::AtomicStore { ptr, value, .. } => {
            collect_operand(ptr, out);
            collect_operand(value, out);
        }
        Rvalue::AtomicRmw { ptr, value, .. } => {
            collect_operand(ptr, out);
            collect_operand(value, out);
        }
        Rvalue::AtomicCmpxchg {
            ptr, expected, new, ..
        } => {
            collect_operand(ptr, out);
            collect_operand(expected, out);
            collect_operand(new, out);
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
                    | crate::mir::FormatPart::Char { value, .. } => collect_operand(value, out),
                }
            }
        }
        Rvalue::FormatInto { buf, parts, .. } => {
            collect_operand(buf, out);
            for p in parts {
                match p {
                    crate::mir::FormatPart::Lit { .. } => {}
                    crate::mir::FormatPart::Int { value, .. }
                    | crate::mir::FormatPart::Float { value, .. }
                    | crate::mir::FormatPart::Bool { value, .. }
                    | crate::mir::FormatPart::Str { value, .. }
                    | crate::mir::FormatPart::String { value, .. }
                    | crate::mir::FormatPart::Char { value, .. } => collect_operand(value, out),
                }
            }
        }
        Rvalue::FnAddr { .. } => {}
        Rvalue::NullPtr => {}
        Rvalue::Fence { .. } => {}
        Rvalue::Transparent { value, .. } => collect_operand(value, out),
        Rvalue::CapFromRaw { addr, .. } => collect_operand(addr, out),
        Rvalue::CapMmioRead { cap, index, .. } => {
            collect_operand(cap, out);
            collect_operand(index, out);
        }
        Rvalue::CapMmioWrite {
            cap, index, value, ..
        } => {
            collect_operand(cap, out);
            collect_operand(index, out);
            collect_operand(value, out);
        }
        Rvalue::CapDerive {
            parent,
            read,
            write,
            off,
            len,
            ..
        } => {
            collect_operand(parent, out);
            collect_operand(read, out);
            collect_operand(write, out);
            collect_operand(off, out);
            collect_operand(len, out);
        }
        Rvalue::CapRevoke { cap, .. } | Rvalue::CapValid { cap, .. } => collect_operand(cap, out),
        Rvalue::VolatileRead { place, .. } => out.push(place.local),
        Rvalue::VolatileWrite { place, value, .. } => {
            out.push(place.local);
            collect_operand(value, out);
        }
        Rvalue::StrToOwned { s, .. } | Rvalue::StrTryToOwned { s, .. } => collect_operand(s, out),
        Rvalue::StringFromUtf8 { bytes, .. } => collect_operand(bytes, out),
        Rvalue::StringLen { value, .. }
        | Rvalue::StringCapacity { value, .. }
        | Rvalue::StringFree { value, .. } => collect_operand(value, out),
        Rvalue::StrFromString { string, .. } => collect_operand(string, out),
        Rvalue::AssertSeq { a, b, msg, .. } => {
            collect_operand(a, out);
            collect_operand(b, out);
            if let Some(m) = msg {
                collect_operand(m, out);
            }
        }
        Rvalue::StringPushStr { string, s, .. } => {
            out.push(string.local);
            collect_operand(s, out);
        }
        Rvalue::StringTryPushStr { string, s, .. } => {
            out.push(string.local);
            collect_operand(s, out);
        }
        Rvalue::StringTryWithCapacity { n, .. } => collect_operand(n, out),
        Rvalue::StringWithCapacity { n, .. } => collect_operand(n, out),
        Rvalue::StringReserve {
            string, additional, ..
        }
        | Rvalue::StringTryReserve {
            string, additional, ..
        } => {
            out.push(string.local);
            collect_operand(additional, out);
        }
        Rvalue::StringClear { string, .. } | Rvalue::StringShrinkToFit { string, .. } => {
            out.push(string.local)
        }
        Rvalue::StringPushChar { string, ch, .. } => {
            out.push(string.local);
            collect_operand(ch, out);
        }
        Rvalue::StringTryPushChar { string, ch, .. } => {
            out.push(string.local);
            collect_operand(ch, out);
        }
        Rvalue::StringTruncate {
            string, new_len, ..
        } => {
            out.push(string.local);
            collect_operand(new_len, out);
        }
        Rvalue::StringTryTruncate {
            string, new_len, ..
        } => {
            out.push(string.local);
            collect_operand(new_len, out);
        }
        Rvalue::StringPop { string, .. } => out.push(string.local),
        Rvalue::StringRemove { string, index, .. } => {
            out.push(string.local);
            collect_operand(index, out);
        }
        Rvalue::StringInsert {
            string, index, ch, ..
        } => {
            out.push(string.local);
            collect_operand(index, out);
            collect_operand(ch, out);
        }
        Rvalue::StrEq { a, b, .. }
        | Rvalue::StrCmp { a, b, .. }
        | Rvalue::StrPred { a, b, .. }
        | Rvalue::StrFind { a, b, .. }
        | Rvalue::StrRfind { a, b, .. } => {
            collect_operand(a, out);
            collect_operand(b, out);
        }
        Rvalue::StrTrim { s, .. } => collect_operand(s, out),
        Rvalue::StrTrimStart { s, .. } | Rvalue::StrTrimEnd { s, .. } => collect_operand(s, out),
        Rvalue::StrIsCharBoundary { s, index, .. } => {
            collect_operand(s, out);
            collect_operand(index, out);
        }
        Rvalue::StrGet { s, start, end, .. } => {
            collect_operand(s, out);
            collect_operand(start, out);
            collect_operand(end, out);
        }
        Rvalue::StrFromUtf8 { bytes, .. } => collect_operand(bytes, out),
        Rvalue::StrReplace { s, from, to, .. } => {
            collect_operand(s, out);
            collect_operand(from, out);
            collect_operand(to, out);
        }
        Rvalue::StrReverse { s, .. } => collect_operand(s, out),
        Rvalue::StringEq { a, b, .. } => {
            collect_operand(a, out);
            collect_operand(b, out);
        }
        Rvalue::StringEqStr { string, s, .. } => {
            collect_operand(string, out);
            collect_operand(s, out);
        }
        Rvalue::VecLen { value, .. } | Rvalue::VecFree { value, .. } => collect_operand(value, out),
        Rvalue::MemReplace { place, value, .. } => {
            out.push(place.local);
            collect_operand(value, out);
        }
        Rvalue::MemSwap { a, b, .. } => {
            out.push(a.local);
            out.push(b.local);
        }
        Rvalue::VecPush { vec, value, .. } => {
            out.push(vec.local);
            collect_operand(value, out);
        }
        Rvalue::VecTryPush { vec, value, .. } => {
            out.push(vec.local);
            collect_operand(value, out);
        }
        Rvalue::VecExtend { vec, src, .. } => {
            out.push(vec.local);
            collect_operand(src, out);
        }
        Rvalue::VecGet { vec, index, .. } => {
            out.push(vec.local);
            collect_operand(index, out);
        }
        // GL-11c R36：HashMap 内建的操作数（接收者地点 + key/value）
        Rvalue::HashMapInsert {
            map, key, value, ..
        } => {
            out.push(map.local);
            collect_operand(key, out);
            collect_operand(value, out);
        }
        Rvalue::HashMapTryInsert {
            map, key, value, ..
        } => {
            out.push(map.local);
            collect_operand(key, out);
            collect_operand(value, out);
        }
        Rvalue::HashMapGet { map, key, .. }
        | Rvalue::HashMapContains { map, key, .. }
        | Rvalue::HashMapRemove { map, key, .. } => {
            out.push(map.local);
            collect_operand(key, out);
        }
        Rvalue::HashMapLen { map, .. } | Rvalue::HashMapClear { map, .. } => {
            out.push(map.local);
        }
        // GL-11c R38：容量 API + keys/values 快照操作数
        Rvalue::HashMapWithCapacity { n, .. } => collect_operand(n, out),
        Rvalue::HashMapTryWithCapacity { n, .. } => collect_operand(n, out),
        Rvalue::HashMapCapacity { map, .. }
        | Rvalue::HashMapKeys { map, .. }
        | Rvalue::HashMapValues { map, .. }
        | Rvalue::HashMapEntries { map, .. } => {
            out.push(map.local);
        }
        Rvalue::HashMapReserve {
            map, additional, ..
        } => {
            out.push(map.local);
            collect_operand(additional, out);
        }
        Rvalue::HashMapGetOrInsert {
            map, key, default, ..
        } => {
            out.push(map.local);
            collect_operand(key, out);
            collect_operand(default, out);
        }
        Rvalue::HashMapShrinkToFit { map, .. } => out.push(map.local),
        Rvalue::HashMapTryReserve {
            map, additional, ..
        } => {
            out.push(map.local);
            collect_operand(additional, out);
        }
        Rvalue::VecPop { vec, .. } => out.push(vec.local),
        Rvalue::VecTake { vec, index, .. } | Rvalue::VecAlive { vec, index, .. } => {
            out.push(vec.local);
            collect_operand(index, out);
        }
        Rvalue::VecCompact { vec, .. } => out.push(vec.local),
        Rvalue::VecSet {
            vec, index, value, ..
        } => {
            out.push(vec.local);
            collect_operand(index, out);
            collect_operand(value, out);
        }
        Rvalue::VecClear { vec, .. } => out.push(vec.local),
        Rvalue::VecInsert {
            vec, index, value, ..
        } => {
            out.push(vec.local);
            collect_operand(index, out);
            collect_operand(value, out);
        }
        Rvalue::VecRemove { vec, index, .. } => {
            out.push(vec.local);
            collect_operand(index, out);
        }
        Rvalue::VecReverse { vec, .. } => out.push(vec.local),
        Rvalue::VecDrain {
            vec, start, end, ..
        } => {
            out.push(vec.local);
            collect_operand(start, out);
            collect_operand(end, out);
        }
        Rvalue::VecTruncate { vec, new_len, .. } => {
            out.push(vec.local);
            collect_operand(new_len, out);
        }
        Rvalue::VecRetain { vec, pred, .. } => {
            out.push(vec.local);
            collect_operand(pred, out);
        }
        Rvalue::VecSwapRemove { vec, index, .. } => {
            out.push(vec.local);
            collect_operand(index, out);
        }
        Rvalue::VecSort { vec, .. } => out.push(vec.local),
        Rvalue::VecContains { vec, value, .. }
        | Rvalue::VecPosition { vec, value, .. }
        | Rvalue::VecBinarySearch { vec, value, .. } => {
            out.push(vec.local);
            collect_operand(value, out);
        }
        Rvalue::VecCapacity { value, .. } => collect_operand(value, out),
        Rvalue::VecReserve {
            vec, additional, ..
        }
        | Rvalue::VecTryReserve {
            vec, additional, ..
        } => {
            out.push(vec.local);
            collect_operand(additional, out);
        }
        Rvalue::VecShrinkToFit { vec, .. } => out.push(vec.local),
        Rvalue::VecWithCapacity { n, .. } => collect_operand(n, out),
        Rvalue::VecTryWithCapacity { n, .. } => collect_operand(n, out),
        Rvalue::VecSlice {
            vec, start, end, ..
        } => {
            out.push(vec.local);
            collect_operand(start, out);
            collect_operand(end, out);
        }
        Rvalue::Alloc { size, .. } => collect_operand(size, out),
        Rvalue::AllocZeroed { size, .. } => collect_operand(size, out),
        Rvalue::Free { ptr, .. } => collect_operand(ptr, out),
    }
}

/// GL-11b 主线 R23（2026-12-19）：操作数里被读/用到的局部（NLL 活跃性分析用）。
pub fn used_locals_operand(op: &Operand) -> Vec<l_hir::LocalId> {
    let mut out = Vec::new();
    collect_operand(op, &mut out);
    out
}

fn collect_operand(op: &Operand, out: &mut Vec<l_hir::LocalId>) {
    match op {
        Operand::Copy(p) | Operand::Move(p) => out.push(p.local),
        Operand::Constant(_) => {}
    }
}

/// 便捷入口：验证并断言没有诊断（测试用）。
pub fn verify_ok(mir: &Mir, types: &TypeTable, span: Span) -> bool {
    let _ = span;
    verify(mir, types).is_empty()
}

/// L8b-4：`#[no_alloc]` 检查 —— 函数里（直接或经调用链间接）不许用 `alloc`/`free`。
/// 返回违规函数名（按定义顺序）。
pub fn no_alloc_violations(mir: &Mir, types: &TypeTable) -> Vec<String> {
    let uses = alloc_usage(mir, types);
    mir.fns
        .iter()
        .enumerate()
        .filter(|(i, f)| f.no_alloc && uses[*i])
        .map(|(_, f)| f.name.clone())
        .collect()
}

/// 第 154 轮（L8b-4 补齐）：`#[no_alloc]` 函数（直接或经调用链）含**间接调用**
/// （函数指针/`dyn`/闭包）→ 无法证明不分配；返回违规函数名（按定义顺序）。
///
/// 与 `no_alloc_violations` 共用"只追 `Callee::Fn`"的调用图；间接调用本身直接算违规
/// （实测：`#[no_alloc]` 函数经 fn 指针调分配函数曾 exit 0）。
pub fn no_alloc_indirect_violations(mir: &Mir, types: &TypeTable) -> Vec<String> {
    let indirect = indirect_usage(mir, types);
    mir.fns
        .iter()
        .enumerate()
        .filter(|(i, f)| f.no_alloc && indirect[*i].is_some())
        .map(|(_, f)| f.name.clone())
        .collect()
}

/// 第 158 轮（L8b-4 补齐）：`#[no_alloc]` 函数（直接或经调用链）调到**静态不可分析的外部
/// 调用**（库函数 `Callee::Lib` / 无函数体 `extern "C"` 声明）→ 无法证明不分配；
/// 返回违规函数名（按定义顺序）。
pub fn no_alloc_unknown_external_violations(mir: &Mir) -> Vec<String> {
    let unknown = unknown_external_usage(mir);
    mir.fns
        .iter()
        .enumerate()
        .filter(|(i, f)| f.no_alloc && unknown[*i].is_some())
        .map(|(_, f)| f.name.clone())
        .collect()
}

/// 析构 glue 会不会分配/释放。
///
/// `String`/`Vec`/含它们的聚合会（`free`）；**`CriticalSection` 令牌不会**——它的析构
/// 只是 `push flags; popfq` 恢复 IF（第 151 轮修正：以前把任何 `Drop` 都当分配，
/// 导致 ISR/`#[no_alloc]` 里用 `critical_section_enter()` 被误报 `E-ISR-ALLOC`）。
/// **`Shared<T>` 也不会**（析构 glue 是空操作；第 152 轮）。
fn drop_glue_allocs(types: &TypeTable, ty: TyId) -> bool {
    match types.data(ty) {
        TyData::String | TyData::Vec(_) | TyData::Box(_) | TyData::HashMap { .. } => true,
        // 第 157 轮：`Cap<T>` 的析构是空操作（needs_drop=true 只用于 move 追踪），不算分配。
        TyData::Shared(_) | TyData::Cap(_) => false,
        // GL-04c M1（B14-R27）：SpinLock/Once 析构为空操作、SpinGuard 析构为 release store——都不分配，不算 alloc 效果。
        TyData::SpinLock(_) | TyData::Once(_) | TyData::SpinGuard(_) => false,
        TyData::Array { elem, .. } => drop_glue_allocs(types, *elem),
        TyData::Tuple(items) => items.iter().any(|t| drop_glue_allocs(types, *t)),
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|def| {
                def.name != l_types::CRITICAL_SECTION_TYPE
                    && def.fields.iter().any(|f| drop_glue_allocs(types, f.ty))
            })
            .unwrap_or(false),
        // 其余需要析构的类型（枚举等）保守按"可能分配"处理。
        _ => types.data(ty).needs_drop(types),
    }
}

/// 每个函数是否（直接或经调用链）用了分配器：`alloc`/`free`/`Drop`（Drop glue 可能 free）。
/// `#[no_alloc]`（L8b-4）与 `#[interrupt]`（23 章 ISR-3）共用这份不动点结果。
fn alloc_usage(mir: &Mir, types: &TypeTable) -> Vec<bool> {
    use crate::mir::{Callee, Rvalue, Statement};
    let n = mir.fns.len();
    let mut uses = vec![false; n];
    let mut calls: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, f) in mir.fns.iter().enumerate() {
        for block in &f.blocks {
            for stmt in &block.stmts {
                // GL-04a / D68-R9：Drop 会跑析构 glue（堆类型要 `free`）——
                // 对 `#[no_alloc]` 函数而言是 alloc 效果，按"用了分配器"处理。
                // 例外：`CriticalSection` 令牌的析构只恢复 IF，不算分配（第 151 轮）。
                if let Statement::Drop { place } = stmt {
                    let allocs = place_ty(f, place, types)
                        .map(|t| drop_glue_allocs(types, t))
                        .unwrap_or(true);
                    if allocs {
                        uses[i] = true;
                    }
                }
                if let Statement::Assign { value, .. } = stmt {
                    match value {
                        Rvalue::Alloc { .. } | Rvalue::AllocZeroed { .. } | Rvalue::Free { .. } => {
                            uses[i] = true
                        }
                        // GL-11c R25：`box_new` = malloc + store → `#[no_alloc]`/ISR 视为分配。
                        Rvalue::BoxNew { .. } | Rvalue::BoxTryNew { .. } => uses[i] = true,
                        // GL-11c R26：`box_take` = load + free（堆资源析构）→ 同样视为分配效果。
                        Rvalue::BoxTake { .. } => uses[i] = true,
                        // 第 245 轮：`vec_try_reserve` 可能 malloc——`#[no_alloc]`/ISR 同样视为分配。
                        Rvalue::VecTryReserve { .. } => uses[i] = true,
                        // 2027-01-01 GL-11c：`vec_try_with_capacity` 可能 malloc → 同样视为分配。
                        Rvalue::VecTryWithCapacity { .. } => uses[i] = true,
                        // GL-11c R36：`hashmap_insert` 可能增长（malloc）→ 视为分配。
                        Rvalue::HashMapInsert { .. } => uses[i] = true,
                        Rvalue::HashMapTryInsert { .. } => uses[i] = true,
                        // GL-11c R38：预分配/预留/keys/values 快照可能 malloc → 视为分配。
                        Rvalue::HashMapWithCapacity { .. }
                        | Rvalue::HashMapTryWithCapacity { .. }
                        | Rvalue::HashMapReserve { .. }
                        | Rvalue::HashMapKeys { .. }
                        | Rvalue::HashMapValues { .. }
                        | Rvalue::HashMapEntries { .. }
                        | Rvalue::HashMapGetOrInsert { .. }
                        | Rvalue::HashMapShrinkToFit { .. }
                        | Rvalue::HashMapTryReserve { .. } => uses[i] = true,
                        // B5-R24（GL-04a/GAP-03 缺陷修复）：**分配/释放效果清单补全**——旧 `alloc_usage` 只列
                        // Alloc/Free/BoxNew/BoxTake/VecTryReserve/HashMap*；`#[no_alloc]` 函数里若堆值被
                        // 显式 `unsafe { vec_free/string_free }` 接管（无 Drop glue）→ `vec_push`/`vec_with_capacity`/
                        // `vec_reserve`/`vec_extend`/`string_from`/`string_push_str`/`string_replace`/`string_reverse`/
                        // `format`/`vec_retain` 等全部漏网（实测旧行为 exit 0）。现与 ISR/CS 清单对齐并补齐新内建：
                        Rvalue::StrToOwned { .. }
                        | Rvalue::StrTryToOwned { .. }
                        | Rvalue::StringFromUtf8 { .. }
                        | Rvalue::StringPushStr { .. }
                        | Rvalue::StringTryPushStr { .. }
                        | Rvalue::StringTryWithCapacity { .. }
                        | Rvalue::StringWithCapacity { .. }
                        | Rvalue::StringPushChar { .. }
                        | Rvalue::StringTryPushChar { .. }
                        | Rvalue::StringReserve { .. }
                        | Rvalue::StringTryReserve { .. }
                        | Rvalue::StringInsert { .. }
                        | Rvalue::StringShrinkToFit { .. }
                        | Rvalue::StringFree { .. }
                        | Rvalue::StrReplace { .. }
                        | Rvalue::StrReverse { .. }
                        | Rvalue::Format { .. }
                        | Rvalue::VecPush { .. }
                        | Rvalue::VecTryPush { .. }
                        | Rvalue::VecInsert { .. }
                        | Rvalue::VecReserve { .. }
                        | Rvalue::VecShrinkToFit { .. }
                        | Rvalue::VecWithCapacity { .. }
                        | Rvalue::VecExtend { .. }
                        | Rvalue::VecFree { .. }
                        | Rvalue::VecRetain { .. } => uses[i] = true,
                        // `vec_clear`/`vec_drain`/`vec_truncate`：元素 owned（String/Vec/Box/HashMap/含它们）时析构 → free。
                        Rvalue::VecClear { elem, .. }
                        | Rvalue::VecDrain { elem, .. }
                        | Rvalue::VecTruncate { elem, .. } => {
                            if drop_glue_allocs(types, *elem) {
                                uses[i] = true;
                            }
                        }
                        // GL-11c（2027-01-02）：`std::alloc::try_alloc*` 是分配入口（malloc/calloc）→
                        // `#[no_alloc]`/ISR 同样视为分配效果（否则它们会绕过 no_alloc 检查）。
                        Rvalue::Call {
                            callee: Callee::Lib { lib, name },
                            ..
                        } if lib == "std"
                            && matches!(
                                name.as_str(),
                                "alloc.try_alloc" | "alloc.try_alloc_zeroed"
                            ) =>
                        {
                            uses[i] = true;
                        }
                        Rvalue::Call {
                            callee: Callee::Fn(id),
                            ..
                        } => {
                            let c = id.0 as usize;
                            if c < n {
                                calls[i].push(c);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    // 不动点：谁（间接）调到用分配器的函数，谁就算用了分配器。
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            if uses[i] {
                continue;
            }
            if calls[i].iter().any(|c| uses[*c]) {
                uses[i] = true;
                changed = true;
            }
        }
    }
    uses
}
