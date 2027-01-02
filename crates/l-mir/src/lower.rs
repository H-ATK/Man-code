//! HIR → MIR 降级（含控制流）。
//!
//! 形状见 `docs/l2/mir-design.md` §5。
//!
//! 三条规矩：
//! 1. **每个块必须有终结符**——内部用 `Option`，收尾时断言并补 `Unreachable`。
//! 2. **不静默丢语句**：不支持的结构报 `E-UNSUPPORTED`。
//! 3. **中间值落临时局部**，保证 MIR 里每个值都有类型。

use l_frontend::{codes, Diagnostic};
use l_hir::{
    Callee as HirCallee, FnId, Hir, HirArm, HirArmPat, HirBlock, HirConst, HirExpr, HirExprKind,
    HirFn, HirStmt, LocalId, UnOp,
};
use l_types::{TyData, TyId, TypeTable};
use std::collections::{HashMap, HashSet};

use crate::mir::*;

pub struct LowerResult {
    pub mir: Mir,
    pub diags: Vec<Diagnostic>,
}

/// 降级选项（L7c：性能相关的语义旋钮，全部**显式**、默认保持安全检查）。
#[derive(Clone, Copy, Debug)]
pub struct LowerOptions {
    /// 调试模式：`StorageDead` 更细，便于借用检查定位（性能无关）。
    pub debug: bool,
    /// 溢出检查。默认**跟随优化级别**（规格 F-4：`-O0/-O1` 检查、`-O2` 起回绕）：
    /// `false` 时 `+`/`-`/`*` 是**回绕**语义（有定义的模运算，像 C 的 `-fwrapv`）。
    /// `--overflow-checks=on` 可以让 release 也检查（安全优先），
    /// `--overflow-checks=off` 可以让 debug 也回绕（基准/热路径）。
    pub overflow_checks: bool,
}

impl Default for LowerOptions {
    fn default() -> Self {
        Self {
            debug: true,
            overflow_checks: true,
        }
    }
}

pub fn lower(hir: &Hir, types: &mut TypeTable) -> LowerResult {
    lower_with_opts(hir, types, LowerOptions::default())
}

/// 规格 F-4：`-O0/-O1` 检查溢出、`-O2` 起回绕（**有定义**的模运算）。
///
/// `lower_with` 的 `debug` 参数是优化级别的代理，所以这里让 `overflow_checks`
/// **跟随**它；`--overflow-checks=on|off` 才显式覆盖（见 `lanc`）。
pub fn lower_with(hir: &Hir, types: &mut TypeTable, debug: bool) -> LowerResult {
    lower_with_opts(
        hir,
        types,
        LowerOptions {
            debug,
            overflow_checks: debug,
        },
    )
}

pub fn lower_with_opts(hir: &Hir, types: &mut TypeTable, opts: LowerOptions) -> LowerResult {
    // 枚举 tag 固定是 u32；这里先登记进类型表，
    // 免得降级时"按特征找一个 i32"（找不到就会返回错类型 → 静默错值）
    let tag_ty = types.u32();
    let bool_ty = types.bool();
    // 2027-01-01 GL-11c：HashMap for-each 快照 `(i64, i64)` 类型查找需要 i64 TyId（降级期 TypeTable 只读）。
    let i64_ty = types.i64();
    // `usize` 的 TyId 也先登记；遍历循环（D63）要拿它当索引类型。
    let usize_ty = types.usize();
    let u8_ty = types.u8();
    // D67：trait object 的 data/vtable 字段类型（都是不透明指针）
    let unit_ty = types.unit();
    let data_ptr_ty = types.ptr(true, unit_ty);
    let types: &TypeTable = types;

    let global_names: Vec<String> = hir.statics.iter().map(|s| s.name.clone()).collect();
    // 23 章 R-09：全局的对齐（决定原子指针是否"静态已知对齐"，从而免运行时检查）。
    let global_aligns: Vec<u64> = hir
        .statics
        .iter()
        .map(|s| {
            let natural = types.layout_of(s.ty).align;
            s.align.map_or(natural, |a| a.max(natural))
        })
        .collect();

    let mut out = LowerResult {
        mir: Mir::default(),
        diags: Vec::new(),
    };
    let mut strings: Vec<String> = Vec::new();
    let mut dyn_thunks: Vec<TyId> = Vec::new();

    let consts: &[HirConst] = &hir.consts;
    // 第 266 轮（待修 GL-11a 遗留）：在声明处校验**所有** `const` 初值（含未读）。
    // 之前只在读取/用于 static 时才走 eval_const_expr，`const N: i64 = foo()`、
    // `const N: i64 = 2i64 + 3i64` 未读时 `--check` 静默通过；现在与读取路径给一致诊断
    // （E-UNSUPPORTED“`const N` 的初值必须是常量（…）”），并记录坏常量避免读取时重复报。
    let mut bad_consts: HashSet<u32> = HashSet::new();
    for (index, c) in hir.consts.iter().enumerate() {
        let mut ctx = ConstEvalCtx::new();
        // B2-R27（GL-11a/GAP-28）：`const P: *const T = N` / `= &(*B)[i]` / `= &(*X).a`（指针常量）
        // 走指针/函数指针感知求值（与 static 同源）；其余 const 仍走通用常量求值。
        let const_result = if matches!(
            types.data(c.ty),
            l_types::TyData::Ptr { mutable: false, .. }
                | l_types::TyData::Fn { .. }
                | l_types::TyData::Tuple(_)
        ) {
            eval_static_init(
                &c.value,
                c.ty,
                types,
                consts,
                &hir.fns,
                &hir.statics,
                &mut ctx,
            )
        } else {
            eval_const_expr(&c.value, c.ty, types, consts, &hir.fns, &mut ctx)
        };
        if let Err((span, reason)) = const_result {
            // GL-11a 主线 R7（2026-12-19）：`const _: () = assert(cond)` 的断言失败是
            // 用户断言不成立 → `E-ASSERT-FAILED`；其余求值失败仍是“初值不是常量” → `E-UNSUPPORTED`。
            if const_err_is_assert_failure(&reason) {
                out.diags.push(
                    Diagnostic::error(
                        codes::ASSERT_FAILED,
                        span,
                        const_assert_message(&format!("`const {}`", c.name), &reason),
                    )
                    .with_help(
                        "编译期断言条件必须为真；写法 `const _: () = assert(cond)`（不生成运行期代码）",
                    ),
                );
            } else {
                out.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    span,
                    format!("`const {}` 的初值必须是常量（{}）", c.name, reason),
                ));
            }
            bad_consts.insert(index as u32);
        }
    }
    for f in &hir.fns {
        let mut b = FnBuilder::new(types, f, consts, &hir.fns, &mut strings, &mut dyn_thunks);
        b.statics = &hir.statics;
        b.tag_ty = tag_ty;
        b.overflow_checks = opts.overflow_checks;
        b.bool_ty = bool_ty;
        b.i64_ty = i64_ty;
        b.usize_ty = usize_ty;
        b.unit_ty = unit_ty;
        b.u8_ty = u8_ty;
        b.data_ptr_ty = data_ptr_ty;
        b.debug = opts.debug;
        b.global_names = &global_names;
        b.global_aligns = &global_aligns;
        b.bad_consts = bad_consts.clone();
        b.lower_body(f);
        let diags = std::mem::take(&mut b.diags);
        match b.finish() {
            Some(m) => out.mir.fns.push(m),
            None => out.diags.push(Diagnostic::error(
                codes::UNSUPPORTED,
                f.span,
                format!("函数 `{}` 无法降级为 MIR", f.name),
            )),
        }
        out.diags.extend(diags);
    }

    out.mir.strings = strings;

    // D67：生成 vtable 表（每个 (trait, 具体类型) 一对；槽位按 trait 方法声明顺序）。
    for (tid, t) in hir.traits.iter().enumerate() {
        for imp in &hir.impls {
            if imp.trait_name != t.name {
                continue;
            }
            let mut slots = Vec::new();
            let mut ok = true;
            for tm in &t.methods {
                match imp.methods.iter().find(|m| m.name == tm.name) {
                    Some(m) => slots.push(m.fn_id),
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok && !slots.is_empty() {
                out.mir.vtables.push(MirVtable {
                    trait_id: tid as u32,
                    self_ty: imp.self_ty,
                    slots,
                });
            }
        }
    }

    // D67 S3c：为每个用到的 `dyn Fn` 签名合成通用 thunk（解引用闭包值 → 转发 code/env）
    dyn_thunks.sort();
    dyn_thunks.dedup();
    for dyn_ty in dyn_thunks {
        let (dyn_params, dyn_ret) = match types.data(dyn_ty) {
            l_types::TyData::DynFnObject { params, ret } => (params.clone(), *ret),
            _ => continue,
        };
        let thunk_id = FnId(out.mir.fns.len() as u32);
        let ptr_ty = data_ptr_ty;
        let mut locals: Vec<Local> = Vec::new();
        locals.push(Local {
            ty: ptr_ty,
            name: "closure".to_string(),
            mutable: false,
        });
        let mut fparams = vec![LocalId(0)];
        for (i, p) in dyn_params.iter().enumerate() {
            fparams.push(LocalId(locals.len() as u32));
            locals.push(Local {
                ty: *p,
                name: format!("a{i}"),
                mutable: false,
            });
        }
        let code_id = LocalId(locals.len() as u32);
        locals.push(Local {
            ty: ptr_ty,
            name: "code".to_string(),
            mutable: false,
        });
        let env_id = LocalId(locals.len() as u32);
        locals.push(Local {
            ty: ptr_ty,
            name: "envp".to_string(),
            mutable: false,
        });
        let ret_id = LocalId(locals.len() as u32);
        locals.push(Local {
            ty: dyn_ret,
            name: "ret".to_string(),
            mutable: false,
        });
        // code = closure[0]
        let mut code_place = Place::local(LocalId(0));
        code_place
            .projections
            .push(Projection::Deref { ty: dyn_ty });
        code_place.projections.push(Projection::Field {
            name: "code".to_string(),
            ty: ptr_ty,
            offset: 0,
        });
        let mut stmts: Vec<Statement> = (0..locals.len())
            .map(|i| Statement::StorageLive(LocalId(i as u32)))
            .collect();
        stmts.push(Statement::Assign {
            place: Place::local(code_id),
            value: Rvalue::Use(code_place),
        });
        // envp = closure + sizeof(ptr)
        stmts.push(Statement::Assign {
            place: Place::local(env_id),
            value: Rvalue::PtrOffset {
                base: Operand::Copy(Place::local(LocalId(0))),
                index: Operand::Constant(ConstValue::Int {
                    value: types.target().pointer_bytes(),
                    ty: usize_ty,
                }),
                elem: u8_ty,
                negate: false,
            },
        });
        let mut call_args = vec![Operand::Copy(Place::local(env_id))];
        for i in 0..dyn_params.len() {
            call_args.push(Operand::Copy(Place::local(LocalId((i + 1) as u32))));
        }
        stmts.push(Statement::Assign {
            place: Place::local(ret_id),
            value: Rvalue::Call {
                callee: Callee::Closure {
                    code: Operand::Copy(Place::local(code_id)),
                },
                args: call_args,
                ret: dyn_ret,
            },
        });
        let ret_value = if matches!(
            types.data(dyn_ret),
            l_types::TyData::Unit | l_types::TyData::Never
        ) {
            None
        } else {
            Some(Operand::Copy(Place::local(ret_id)))
        };
        out.mir.fns.push(MirFn {
            name: format!("__dynfn_thunk_{}", thunk_id.0),
            is_panic_handler: false,
            is_entry: false,
            is_naked: false,
            no_mangle: false,
            no_alloc: false,
            blocking: false,
            unsafe_reason: false,
            inline: true,
            cold: false,
            section: None,
            is_extern_c: false,
            is_decl: false,
            is_interrupt: None,
            params: fparams,
            ret: dyn_ret,
            locals,
            blocks: vec![BasicBlock {
                stmts,
                terminator: Terminator::Return { value: ret_value },
            }],
            span: l_frontend::Span::empty(0),
            stmt_spans: Vec::new(),
        });
        out.mir.dyn_fn_vtables.push(MirDynFnVtable {
            ty: dyn_ty,
            thunk: thunk_id,
        });
    }

    // 全局初始化（GL-11a）：标量、数组、结构体常量初值（字面量/常量引用/嵌套）。
    for s in &hir.statics {
        let mut ctx = ConstEvalCtx::new();
        // B2-R25/R26（GL-11a/GAP-28）：顶层 `static` 初值——指针重定位（`= N`/`= &(*B)[i]`/`= &(*X).a`）、
        // 函数指针（`= f`）与**含指针/函数指针的聚合**（数组/结构体/重复/嵌套）由 `eval_static_init` 递归处理；
        // 标量/`const` 读/字符串/枚举等走通用 `eval_const_expr`（`const` 读取路径仍不放行 static 引用）。
        let init = match eval_static_init(
            &s.init,
            s.ty,
            types,
            &hir.consts,
            &hir.fns,
            &hir.statics,
            &mut ctx,
        ) {
            Ok(v) => v,
            Err((span, reason)) => {
                if const_err_is_assert_failure(&reason) {
                    out.diags.push(
                        Diagnostic::error(
                            codes::ASSERT_FAILED,
                            span,
                            const_assert_message(&format!("`static {}`", s.name), &reason),
                        )
                        .with_help(
                            "编译期断言条件必须为真；写法 `const _: () = assert(cond)`（不生成运行期代码）",
                        ),
                    );
                } else {
                    out.diags.push(Diagnostic::error(
                        codes::UNSUPPORTED,
                        span,
                        format!("`static {}` 的初值必须是常量（{}）", s.name, reason),
                    ));
                }
                GlobalInit::Zero
            }
        };
        // B2-R22：把全局初值里的字符串字节登记进 `Mir.strings`（codegen 全局初值引用 `@.str.N`）。
        let mut init = init;
        intern_global_strings(&mut init, &mut out.mir.strings);
        out.mir.globals.push(MirGlobal {
            name: s.name.clone(),
            ty: s.ty,
            init,
            mutable: s.mutable,
            used: s.used,
            align: s.align,
            section: s.section.clone(),
            span: s.span,
        });
    }

    out
}

/// GL-11a：全局/常量的常量求值（`const` 初值、`static` 初值、`const` 读）。
///
/// 支持：整数/浮点/布尔/字符字面量、`const` 引用、数组字面量、`[v; N]`、
/// 结构体构造 `S(..)`（字段须为常量），可任意嵌套。
/// **GL-11a 主线 R1（2026-12-19）**：整数算术/位运算/移位/比较、`bool` 的
/// `&&`/`||`（短路）与 `==`/`!=`、`char` 比较、整数/布尔一元 `-`/`!`；
/// 整数算术按 Man 默认语义检查（溢出/除零/移位越界在编译期报错）；一元 `-`
/// 对整数按位宽回绕（与运行期 `sub 0, x` 一致）。
/// **GL-11a 主线 R2（2026-12-19）**：浮点常量运算/比较/一元负号（f32 按 f32 运算再存 f64；
/// IEEE 语义，`==`→oeq、`!=`→une、`<`→olt 等与运行期 `fcmp` 谓词一致；`frem` 语义用 Rust `%`）；
/// 常量 `as` 转换（int↔int 截断/符号扩展/零扩展、int→float `sitofp/uitofp`、float→float `fpext/fptrunc`、
/// float→int 截断向零（NaN/无穷/越界在运行期是 UB，编译期报错）、bool/char→int 零扩展、整数 0→指针零初始化）。
/// 仍不支持（在 `const`/`const fn` 读取路径）：函数调用（除 `const fn`）、字符串（顶层 `const` 字符串由
/// `StrLit` 分支处理）、`static` 地址、非零指针常量；这些报 `E-UNSUPPORTED`，不会留到 codegen。
/// B2-R25：`static` 顶层指针初值（`= N`/`= &(*B)[i]`/`= &(*X).a`）在 `eval_static_ptr_init` 里单独处理
/// （产出 `GlobalInit::PtrToGlobal`）；`const` 读取路径仍不放行 static 引用。
///
/// B2-R25（GL-11a/GAP-28）：静态地点偏移——`&(*B)[i]` / `&(*X).a` / `&(*N)` 的根 static 与字节偏移。
/// 仅接受根为不可变 static（经 `*` 解引用）、字段与**常量**下标链；其他 → None（边界）。
fn static_place_offset(expr: &HirExpr, types: &TypeTable) -> Option<(u32, u64, TyId)> {
    match &expr.kind {
        HirExprKind::Unary {
            op: UnOp::Deref,
            expr: inner,
        } => {
            let (index, ty) = match &inner.kind {
                HirExprKind::GlobalAddr { index, ty } => (*index, *ty),
                _ => return None,
            };
            let l_types::TyData::Ptr { inner: base_ty, .. } = *types.data(ty) else {
                return None;
            };
            Some((index, 0, base_ty))
        }
        HirExprKind::Field { base, name } => {
            let (index, off, ty) = static_place_offset(base, types)?;
            let fields = match *types.data(ty) {
                l_types::TyData::Struct(sid) => types.struct_def(sid)?.fields.clone(),
                _ => return None,
            };
            let (fi, f) = fields.iter().enumerate().find(|(_, f)| &f.name == name)?;
            let fo = types.field_offset(ty, fi)?;
            Some((index, off + fo, f.ty))
        }
        HirExprKind::Index { base, index } => {
            let value = match &index.kind {
                HirExprKind::Int { value, .. } => *value,
                _ => return None,
            };
            let (root, off, ty) = static_place_offset(base, types)?;
            let l_types::TyData::Array { elem, len } = *types.data(ty) else {
                return None;
            };
            if value >= len {
                return None;
            }
            let stride = types.layout_of(elem).size;
            Some((root, off + value * stride, elem))
        }
        _ => None,
    }
}

/// B3-R12（GL-11a/GAP-28）：沿 `const` 别名链走到**非 `Const` 的初值表达式**——任意深度（带环/深度保护）。
/// `const H = G; const G = F; const F = inc` → `inc`（`FnRef`）；`const R = Q; const Q = P; const P = N`
/// → `N`（指针重定位/静态地址）。环 → 「`const` 之间存在循环引用」（沿用 E-UNSUPPORTED 包装）。
fn resolve_const_alias<'a>(
    expr: &'a HirExpr,
    consts: &'a [HirConst],
    err_span: l_frontend::Span,
) -> Result<&'a HirExpr, (l_frontend::Span, String)> {
    let mut cur = expr;
    let mut seen: Vec<u32> = Vec::new();
    while let HirExprKind::Const(id) = &cur.kind {
        if seen.contains(&id.0) {
            return Err((err_span, "`const` 之间存在循环引用".to_string()));
        }
        if seen.len() >= 64 {
            return Err((err_span, "`const` 引用链过深".to_string()));
        }
        seen.push(id.0);
        let Some(c) = consts.get(id.0 as usize) else {
            return Err((err_span, "未知的 `const`".to_string()));
        };
        cur = &c.value;
    }
    Ok(cur)
}

/// B2-R26（GL-11a/GAP-28）：顶层 `static` 初值的**指针/函数指针感知**递归求值：
/// - `*const T`：`= N`/`= &(*B)[i]`/`= &(*X).a` → `eval_static_ptr_init`（`GlobalInit::PtrToGlobal`）；
/// - `fn(..) -> R`：`= f` → `GlobalInit::FnPtr { fn_id }`；
/// - `[T; N]` 字面量 / `[v; N]` 重复：逐元素递归（`Aggregate`；N=0 → `Zero`）；
/// - 结构体构造 `S(..)`：逐字段递归（`Aggregate`）；
/// - 其余（标量、`const` 读、字符串、枚举、`const fn` 调用等）→ `eval_const_expr`（与 R25 前一致）。
///
/// 聚合里的指针/函数指针元素/字段由此获得重定位；枚举载荷里的指针/函数指针仍按 `eval_const_expr` 报错（边界）。
fn eval_static_init(
    expr: &HirExpr,
    expected: TyId,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    statics: &[l_hir::hir::HirStatic],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    use l_types::TyData as T;
    // 1) 函数指针：`= f`（函数名当值 → FnRef；签名匹配由 checker 保证）。
    // B3-R12：沿任意深度 `const` 别名链（`const K = H; const H = G; const G = F; const F = inc`）走到
    // `FnRef` —— `p = K` / `apply(K, x)` / `static SF = K` / `[K, dec]` 都可用；环/过深报错。
    if matches!(types.data(expected), T::Fn { .. }) {
        let target = resolve_const_alias(expr, consts, expr.span)?;
        if let HirExprKind::FnRef(id) = &target.kind {
            return Ok(GlobalInit::FnPtr { fn_id: id.0 });
        }
        // 其余（如 `const fn` 调用返回函数指针）→ 落到下面通用求值（`eval_const_expr` 的 `Call`/`FnRef` 分支）。
    }
    // 2) `*const T`：指针重定位（`= N` / `= &(*B)[i]` / `= &(*X).a`），未命中回退通用求值（如 `0i64 as *const T`）。
    // B3-R12：沿任意深度 `const` 别名链（`const R = Q; const Q = P; const P = N`）`static SP = R` /
    // `[R, P]` / 读 `R` 都取到根初值再重定位；环/过深报错。
    if matches!(types.data(expected), T::Ptr { .. }) {
        let target = resolve_const_alias(expr, consts, expr.span)?;
        if let Some(v) = eval_static_ptr_init(target, expected, types, statics) {
            return Ok(v);
        }
    }
    // 3) 聚合：数组字面量 / 重复 / 结构体构造 → 逐元素（字段）递归。
    match (types.data(expected), &expr.kind) {
        (T::Array { elem, len }, HirExprKind::ArrayLit { elems, .. })
            if elems.len() as u64 == *len =>
        {
            let mut values = Vec::with_capacity(elems.len());
            for e in elems {
                values.push(eval_static_init(
                    e, *elem, types, consts, fns, statics, ctx,
                )?);
            }
            Ok(GlobalInit::Aggregate(values))
        }
        (T::Array { elem, len }, HirExprKind::Repeat { value, count, .. }) => {
            if *count != *len {
                return Err((expr.span, "重复次数与数组长度不一致".to_string()));
            }
            let v = eval_static_init(value, *elem, types, consts, fns, statics, ctx)?;
            // 与 `eval_const_expr` 的 Repeat 分支一致：零值/`count==0` → `Zero`（`zeroinitializer`，
            // 既避免 2048 个 `i8 0` 的巨串，也是既有 IR 断言 `static mut IDT: [u8; 2048] = [0u8; 2048]` 的形状）。
            if *count == 0 || const_init_is_zero(&v) {
                return Ok(GlobalInit::Zero);
            }
            Ok(GlobalInit::Aggregate(vec![v; *count as usize]))
        }
        (
            T::Struct(_),
            HirExprKind::Call {
                callee: l_hir::Callee::Struct(ty),
                args,
            },
        ) if *ty == expected => {
            let fields: Vec<TyId> = match types.data(*ty) {
                T::Struct(id) => types
                    .struct_def(*id)
                    .map(|d| d.fields.iter().map(|f| f.ty).collect())
                    .unwrap_or_default(),
                _ => return Err((expr.span, "结构体构造需要结构体类型".to_string())),
            };
            if fields.len() != args.len() {
                return Err((expr.span, "结构体构造的字段数不一致".to_string()));
            }
            let mut values = Vec::with_capacity(args.len());
            for (a, f) in args.iter().zip(fields.iter()) {
                values.push(eval_static_init(a, *f, types, consts, fns, statics, ctx)?);
            }
            // OQ-U-05（GL-11a 2027-01-01）：位域结构体按物理存储单元打包（与运行期构造/LLVM 布局一致）。
            if types.struct_has_bitfields(*ty) {
                return const_bitfield_pack(types, *ty, &values)
                    .ok_or_else(|| (expr.span, "位域结构体常量打包失败".to_string()));
            }
            Ok(GlobalInit::Aggregate(values))
        }
        // 2027-01-01 GL-11a：元组 static 初值——逐元素递归（允许指针/函数指针/字符串/嵌套聚合重定位）。
        (T::Tuple(item_tys), HirExprKind::Tuple { elems }) => {
            if item_tys.len() != elems.len() {
                return Err((expr.span, "元组初值的元素个数与元组类型不一致".to_string()));
            }
            let mut values = Vec::with_capacity(elems.len());
            for (e, ty) in elems.iter().zip(item_tys.iter()) {
                values.push(eval_static_init(e, *ty, types, consts, fns, statics, ctx)?);
            }
            Ok(GlobalInit::Aggregate(values))
        }
        // GL-04c M1（task-147）：`static LOCK: SpinLock<T> = spin_new(v)` —— 隐藏布局 `{ i64 0, v }`（常量初值）
        (
            T::SpinLock(inner),
            HirExprKind::Call {
                callee: l_hir::Callee::SpinNew,
                args,
            },
        ) if args.len() == 1 => {
            let payload = eval_static_init(&args[0], *inner, types, consts, fns, statics, ctx)?;
            Ok(GlobalInit::Aggregate(vec![GlobalInit::Int(0), payload]))
        }
        // GL-04c M1：`static ONCE: Once<T> = once_new()` —— 隐藏布局全零（状态字 0=Uninit + payload 零占位）
        (
            T::Once(_),
            HirExprKind::Call {
                callee: l_hir::Callee::OnceNew,
                args,
            },
        ) if args.is_empty() => Ok(GlobalInit::Zero),
        _ => eval_const_expr(expr, expected, types, consts, fns, ctx),
    }
}

/// B2-R25（GL-11a/GAP-28）：顶层 `static` 的非零指针初值 →
/// `GlobalInit::PtrToGlobal { name, offset }`：`= N`（整取 static 地址）或
/// `= &(*B)[i]` / `= &(*X).a` / `= &(*N)`（静态内常量字节偏移）。
/// 要求期望类型是 `*const T`、目标 static 为**不可变**且类型为 `T`（`*mut` 非零/`static mut` 目标/数组指针
/// 等边界交回通用求值报错）；`&T → *const T` 由 checker 在 static 初值处放行。
fn eval_static_ptr_init(
    init: &HirExpr,
    expected: TyId,
    types: &TypeTable,
    statics: &[l_hir::hir::HirStatic],
) -> Option<GlobalInit> {
    let l_types::TyData::Ptr {
        mutable: want_mut,
        inner,
    } = *types.data(expected)
    else {
        return None;
    };
    match &init.kind {
        HirExprKind::GlobalAddr { index, .. } => {
            let st = statics.get(*index as usize)?;
            // B2-R29：`*mut T = X` 要求目标 `static mut`；`*const T = N` 目标不可变（`= X` 类型也不符）。
            if st.mutable != want_mut || st.ty != inner {
                return None;
            }
            Some(GlobalInit::PtrToGlobal {
                name: st.name.clone(),
                offset: 0,
            })
        }
        HirExprKind::Unary {
            op: UnOp::Ref | UnOp::RefMut,
            expr: inner_expr,
        } => {
            let (index, off, ty) = static_place_offset(inner_expr, types)?;
            let st = statics.get(index as usize)?;
            // `&mut (*X)` → `*mut T`：目标必须是 `static mut`；`&(*X)` → `*const T` 允许目标为
            // 不可变或 `static mut`（只读指针指向可变全局；写入只经 `*mut`）。
            if (want_mut && !st.mutable) || ty != inner {
                return None;
            }
            Some(GlobalInit::PtrToGlobal {
                name: st.name.clone(),
                offset: off,
            })
        }
        _ => None,
    }
}

fn eval_const_expr(
    expr: &HirExpr,
    expected: TyId,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    match &expr.kind {
        HirExprKind::Int { value, .. } => match types.data(expected) {
            TyData::Int { .. } => Ok(GlobalInit::Int(*value)),
            // 兼容 `static mut P: *mut u8 = 0` / `static mut A: AtomicU64 = 0`：
            // 零值对指针/原子/浮点是合法的零初始化（现有测试/内核用例依赖它）。
            TyData::Ptr { .. } | TyData::Atomic { .. } | TyData::Float { .. } if *value == 0 => {
                Ok(GlobalInit::Zero)
            }
            _ => Err((expr.span, "整数初值的类型与环境不一致".to_string())),
        },
        HirExprKind::Bool(b) => match types.data(expected) {
            TyData::Bool => Ok(GlobalInit::Bool(*b)),
            _ => Err((expr.span, "布尔初值的类型与环境不一致".to_string())),
        },
        HirExprKind::Char(c) => match types.data(expected) {
            TyData::Char => Ok(GlobalInit::Char(*c)),
            _ => Err((expr.span, "字符初值的类型与环境不一致".to_string())),
        },
        HirExprKind::Float { value, .. } => match types.data(expected) {
            TyData::Float { .. } => Ok(GlobalInit::Float(*value)),
            _ => Err((expr.span, "浮点初值的类型与环境不一致".to_string())),
        },
        HirExprKind::Const(id) => {
            let Some(c) = consts.get(id.0 as usize) else {
                return Err((expr.span, "未知的 `const`".to_string()));
            };
            if ctx.visiting.contains(&id.0) {
                return Err((expr.span, "`const` 之间存在循环引用".to_string()));
            }
            if ctx.visiting.len() >= 64 {
                return Err((expr.span, "`const` 引用链过深".to_string()));
            }
            ctx.visiting.push(id.0);
            let r = eval_const_expr(&c.value, c.ty, types, consts, fns, ctx);
            ctx.visiting.pop();
            r
        }
        HirExprKind::Repeat { value, count, .. } => {
            let (elem, len) = match types.data(expected) {
                TyData::Array { elem, len } => (*elem, *len),
                _ => return Err((expr.span, "重复数组初值需要数组类型".to_string())),
            };
            if *count != len {
                return Err((expr.span, "重复次数与数组长度不一致".to_string()));
            }
            let v = eval_const_expr(value, elem, types, consts, fns, ctx)?;
            if *count == 0 || const_init_is_zero(&v) {
                Ok(GlobalInit::Zero)
            } else {
                Ok(GlobalInit::Aggregate(vec![v; *count as usize]))
            }
        }
        // 2027-01-01 GL-11a：元组值作 `const`/`static` 初值（及 `const fn` 返回值）——
        // 按元组类型逐元素求值，统一为 `Aggregate`（与数组/结构体/枚举读取同路径）。
        HirExprKind::Tuple { elems } => {
            let item_tys = match types.data(expected) {
                TyData::Tuple(items) => items.clone(),
                _ => return Err((expr.span, "元组初值需要元组类型".to_string())),
            };
            if item_tys.len() != elems.len() {
                return Err((expr.span, "元组初值的元素个数与元组类型不一致".to_string()));
            }
            let mut values = Vec::with_capacity(elems.len());
            for (e, ty) in elems.iter().zip(item_tys.iter()) {
                values.push(eval_const_expr(e, *ty, types, consts, fns, ctx)?);
            }
            Ok(GlobalInit::Aggregate(values))
        }
        HirExprKind::ArrayLit { elems, .. } => {
            let elem = match types.data(expected) {
                TyData::Array { elem, len } => {
                    if elems.len() as u64 != *len {
                        return Err((expr.span, "数组字面量长度与数组类型不一致".to_string()));
                    }
                    *elem
                }
                _ => return Err((expr.span, "数组字面量需要数组类型".to_string())),
            };
            if elems.is_empty() {
                return Ok(GlobalInit::Zero);
            }
            let mut values = Vec::with_capacity(elems.len());
            for e in elems {
                values.push(eval_const_expr(e, elem, types, consts, fns, ctx)?);
            }
            Ok(GlobalInit::Aggregate(values))
        }
        HirExprKind::Call {
            callee: HirCallee::Struct(ty),
            args,
        } => {
            let fields: Vec<TyId> = match types.data(*ty) {
                TyData::Struct(id) => types
                    .struct_def(*id)
                    .map(|d| d.fields.iter().map(|f| f.ty).collect())
                    .unwrap_or_default(),
                _ => return Err((expr.span, "结构体构造需要结构体类型".to_string())),
            };
            if fields.len() != args.len() {
                return Err((expr.span, "结构体构造的字段数不一致".to_string()));
            }
            let mut values = Vec::with_capacity(args.len());
            for (a, f) in args.iter().zip(fields.iter()) {
                values.push(eval_const_expr(a, *f, types, consts, fns, ctx)?);
            }
            // OQ-U-05（GL-11a 2027-01-01）：位域结构体按物理存储单元打包（逻辑字段 → 存储单元整型）。
            if types.struct_has_bitfields(*ty) {
                return const_bitfield_pack(types, *ty, &values)
                    .ok_or_else(|| (expr.span, "位域结构体常量打包失败".to_string()));
            }
            Ok(GlobalInit::Aggregate(values))
        }
        // GL-11a 主线 R7（2026-12-19）：编译期断言 —— `const _: () = assert(cond)`。
        // `assert` 在常量求值里**不求运行期代码**：条件为真返回占位 `Zero`（该 const 是 unit、不落盘），
        // 为假返回带「编译期断言失败」前缀的错误（由调用点映射成 `E-ASSERT-FAILED`）。
        HirExprKind::Call {
            callee: HirCallee::Assert,
            args,
        } => eval_const_assert(args, expr.span, expected, types, consts, fns, ctx),
        // 2027-01-02 GL-11a：`assert_eq`/`assert_ne` 的编译期求值（标量/`&str`；可选消息）。
        HirExprKind::Call {
            callee: HirCallee::AssertEq,
            args,
        } => eval_const_assert_cmp(args, expr.span, expected, types, consts, fns, ctx, false),
        HirExprKind::Call {
            callee: HirCallee::AssertNe,
            args,
        } => eval_const_assert_cmp(args, expr.span, expected, types, consts, fns, ctx, true),
        // GL-11a 主线 R6（2026-12-19）：枚举值作 `const`/`static` 初值。
        // 统一表示：`GlobalInit::Aggregate([Int(tag), payload 字段…])`（tag 在前，与读/代码生成约定一致）。
        HirExprKind::Call {
            callee:
                HirCallee::PreludeVariant { enum_ty, index, .. } | HirCallee::Variant { enum_ty, index },
            args,
        } => eval_const_enum_variant(
            *enum_ty,
            *index,
            Some(args),
            expr.span,
            expected,
            types,
            consts,
            fns,
            ctx,
        ),
        // GL-11a 主线 R8（2026-12-19）：布局内建（BI-12/13/14）——编译期常量，走 `layout_of`/`field_by_name`。
        HirExprKind::Layout { kind, ty, field } => const_layout_value(*kind, *ty, field, types)
            .map(GlobalInit::Int)
            .map_err(|reason| (expr.span, reason)),
        HirExprKind::Block(_) => Err((expr.span, "块表达式不是常量".to_string())),
        // GL-04f（2027-01-02）：解构 `match` 的内部值块——常量求值：逐条语句（绑定）求值，
        // 再求 `tail` 的值（元组/结构体字段绑定/核对常量值按 Aggregate 处理）。
        HirExprKind::LetBlock { stmts, tail, .. } => {
            eval_const_letblock(stmts, tail, expected, expr.span, types, consts, fns, ctx)
        }
        HirExprKind::Error => Err((expr.span, "表达式无效".to_string())),
        // B3-R12（GL-11a/GAP-28）：函数名作常量值——`const fn` 内函数指针局部/实参/返回值
        // （`const fn pick(f: fn(..) -> .., ..) fn(..) -> .. { return f }`、`pick(inc, dec, 1i64)`）；
        // 运行期读映射成 `Rvalue::FnAddr`。`const fn` 内**经函数指针调用**仍不支持（边界）。
        HirExprKind::FnRef(id) => {
            if matches!(types.data(expected), TyData::Fn { .. }) {
                Ok(GlobalInit::FnPtr { fn_id: id.0 })
            } else {
                Err((expr.span, "函数名只能用作函数指针常量值".to_string()))
            }
        }
        // B2-R22（GL-11a/GAP-28）：字符串字面量作 `const`/`static` 初值（`const S: &str = "…"`、
        // `static S: &str`、含 `&str` 的数组/结构体/重复聚合）；字节由 lower 登记进 `Mir.strings`，
        // 运行期读 `const` → `Rvalue::StrLit`，`static` → 全局 `{ ptr @.str.N, i64 len }`。
        // 插值/格式化串（`HirExprKind::Str`）仍不是常量；枚举载荷里的 `&str` 由 `eval_const_enum_variant` 拒绝。
        HirExprKind::StrLit { value } => {
            let ok = matches!(types.data(expected), TyData::Str)
                || matches!(types.data(expected), TyData::Ref { inner, .. } if matches!(types.data(*inner), TyData::Str));
            if !ok {
                return Err((
                    expr.span,
                    "字符串初值只能用于 `&str`/`str` 常量或静态".to_string(),
                ));
            }
            Ok(GlobalInit::Str(value.clone()))
        }
        HirExprKind::Str(_) => Err((
            expr.span,
            "字符串初值暂不支持（插值/格式化串不是常量）".to_string(),
        )),
        // GL-11a 主线 R22（2026-12-19）：`match` 表达式——枚举变体（含 `Option`/`Result` 预置变体）/
        // 字面量（整数/bool/char）/通配 + 载荷绑定；`const`/`static` 初值与 `const fn` 里都可求值。
        HirExprKind::Match { scrutinee, arms } => {
            eval_const_match(scrutinee, arms, expected, types, consts, fns, ctx)
        }
        // GL-11a 主线 R21（2026-12-19）：结构体字段读（`p.a`/`l.p.b`/`PS[1].a`）——从 `Aggregate` 按声明序
        // 取字段（`Zero` 结构体按字段类型还原零值）；引用基（`&T` 自动解引用）在常量求值里没有值表示，显式拒绝。
        HirExprKind::Field { base, name } => eval_const_field(base, name, types, consts, fns, ctx),
        // GL-11a 主线 R20（2026-12-19）：数组下标读（`a[i]`/`A[i]`/`[..][i]`）——支持 `const fn` 局部数组、
        // `const` 数组与数组字面量；运行期越界是 panic，编译期越界明确报「下标越界」（不给错值）。
        HirExprKind::Index { base, index } => {
            eval_const_index(base, index, types, consts, fns, ctx)
        }
        // 2027-01-02 GL-11a：数组/切片常量范围切片（`A[a..b]` / `s[..]`）——结果为子数组聚合。
        HirExprKind::Slice { base, start, end } => eval_const_slice_expr(
            base,
            start,
            end.as_deref(),
            expr.span,
            types,
            consts,
            fns,
            ctx,
        ),
        // 2027-01-02 GL-11a：`&[T;N] -> &[T]` 强转（局部数组/常量数组绑定到切片局部）——
        // 剥掉强转与取引用，值即数组常量聚合。
        HirExprKind::SliceFromArray { array, .. } => {
            let mut e = array.as_ref();
            loop {
                match &e.kind {
                    HirExprKind::Unary {
                        op: UnOp::Ref | UnOp::RefMut,
                        expr: inner,
                    } => e = inner,
                    HirExprKind::SliceFromArray { array: inner, .. } => e = inner,
                    _ => break,
                }
            }
            let Some(t) = e.ty else {
                return Err((expr.span, "切片强转的数组缺少类型".to_string()));
            };
            eval_const_expr(e, t, types, consts, fns, ctx)
        }
        HirExprKind::Unary { op, expr: inner } => {
            eval_const_unary(*op, inner, expr, expected, types, consts, fns, ctx)
        }
        HirExprKind::Binary { op, lhs, rhs } => {
            eval_const_binary(*op, lhs, rhs, expr, types, consts, fns, ctx)
        }
        HirExprKind::Cast {
            expr: inner,
            ty: target,
        } => eval_const_cast(inner, *target, expr, types, consts, fns, ctx),
        HirExprKind::GlobalAddr { .. } => Err((expr.span, "不能引用其它 static".to_string())),
        // GL-11a 主线 R11（2026-12-19）：`const fn` 局部（参数/let）——从当前局部帧取常量值。
        HirExprKind::Local(id) => ctx
            .frames
            .last()
            .and_then(|frame| {
                frame
                    .iter()
                    .rev()
                    .find(|(local, _)| local == id)
                    .map(|(_, value)| value.clone())
            })
            .ok_or_else(|| (expr.span, "常量求值里没有这个局部变量".to_string())),
        // GL-11a 主线 R11：函数调用——仅 `const fn`（展开求值）；其余仍是「函数调用不是常量」。
        HirExprKind::Call { callee, args } => {
            eval_const_call(callee, args, expr, expected, types, consts, fns, ctx)
        }
        HirExprKind::PreludeVariant { enum_ty, index, .. }
        | HirExprKind::Variant { enum_ty, index } => eval_const_enum_variant(
            *enum_ty, *index, None, expr.span, expected, types, consts, fns, ctx,
        ),
        _ => Err((expr.span, "必须是常量".to_string())),
    }
}

/// GL-11a 主线 R11（2026-12-19）：常量求值器上下文。
///
/// - `visiting`：正在求值的 `const` 名（防 const 互相引用环；沿用 R1 的 64 层上限）；
/// - `fn_stack`：正在展开的 `const fn`（R19 起允许递归，但仍限调用嵌套 ≤32 层 + 调用预算 1024 次）；
/// - `frames`：`const fn` 局部帧（参数 + `let`；每层调用一帧；`LocalId` 在函数内唯一）；
/// - `fuel`：`const fn` 调用预算（单次 const/static 初值求值最多 1024 次调用；用尽报错，防失控）。
#[derive(Default)]
struct ConstEvalCtx {
    visiting: Vec<u32>,
    fn_stack: Vec<u32>,
    frames: Vec<Vec<(LocalId, GlobalInit)>>,
    /// const fn 调用预算（每次调用扣 1；上限 1024）
    fuel: u32,
    /// 常量求值里的循环迭代预算（R12：while/for/loop 每轮扣 1；上限 4096）
    loop_fuel: u32,
    /// GL-11a：`unchecked { }` 块嵌套深度（>0 时整数 `+ - *` 按回绕常量求值；进入被调 `const fn` 时清零）。
    unchecked: u32,
}

const CONST_FN_BUDGET: u32 = 1024;
const CONST_LOOP_BUDGET: u32 = 4096;
const CONST_FN_MAX_DEPTH: usize = 32;

impl ConstEvalCtx {
    fn new() -> Self {
        Self {
            fuel: CONST_FN_BUDGET,
            loop_fuel: CONST_LOOP_BUDGET,
            ..Self::default()
        }
    }
}

/// GL-11a 主线 R12（2026-12-19）：`const fn` 语句控制流。
#[derive(Debug)]
enum ConstFlow {
    Normal,
    /// 值位置块/`match` 的块尾值；与 `Return` 区分（`return` 才是函数返回）。
    Value(GlobalInit),
    Return(GlobalInit),
    Break,
    Continue,
}

/// 2027-01-02 GL-11a：块尾表达式的求值模式。
#[derive(Clone, Copy)]
enum ConstTailMode {
    /// 语句/`if let` 块：尾值丢弃，只传播 return/break/continue。
    Discard,
    /// 函数体/普通块尾：尾值作为函数返回值。
    Return,
    /// 值位置块/`match` 分支块：尾值作为该表达式的值。
    Value,
}

/// R12：给当前局部帧里的局部变量赋值（取最近声明；`let mut` 合并语义与运行期一致）。
fn const_set_local(
    frames: &mut [Vec<(LocalId, GlobalInit)>],
    local: LocalId,
    value: GlobalInit,
) -> bool {
    let Some(frame) = frames.last_mut() else {
        return false;
    };
    if let Some(slot) = frame.iter_mut().rev().find(|(l, _)| *l == local) {
        slot.1 = value;
        true
    } else {
        false
    }
}

/// `for` 循环变量：首次迭代加入帧，之后每轮更新（不重复 push，避免帧无限增长）。
fn const_bind_loop_local(
    frames: &mut [Vec<(LocalId, GlobalInit)>],
    local: LocalId,
    value: GlobalInit,
) {
    if let Some(frame) = frames.last_mut() {
        if let Some(slot) = frame.iter_mut().rev().find(|(l, _)| *l == local) {
            slot.1 = value;
        } else {
            frame.push((local, value));
        }
    }
}

/// 读取当前帧里的局部常量值（最近绑定优先）。
fn const_get_local(frames: &[Vec<(LocalId, GlobalInit)>], local: LocalId) -> Option<&GlobalInit> {
    frames
        .last()
        .and_then(|f| f.iter().rev().find(|(l, _)| *l == local))
        .map(|(_, v)| v)
}

/// GL-11a（2027-01-01）：`const fn` 赋值路径段——字段（普通/位域/嵌套）与数组下标（可嵌套）。
#[derive(Clone)]
enum ConstPathSeg {
    Field(String),
    Index(usize),
}

/// `const fn` 赋值目标：`Local` 根 + 字段/数组下标路径（`a[i] = v`、`p.xs[i].f = v` 等）。
/// 返回 `(根局部, 根类型, 路径段)`；解引用等其余形态返回 `Ok(None)`（仍显式不支持）。
/// 下标表达式在这里按常量求值并做数组边界检查（与读路径同口径）。
#[allow(clippy::type_complexity)]
fn const_assign_place(
    place: &HirExpr,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<Option<(LocalId, TyId, Vec<ConstPathSeg>)>, (l_frontend::Span, String)> {
    fn go(
        e: &HirExpr,
        path: &mut Vec<ConstPathSeg>,
        types: &TypeTable,
        consts: &[HirConst],
        fns: &[HirFn],
        ctx: &mut ConstEvalCtx,
    ) -> Result<Option<TyId>, (l_frontend::Span, String)> {
        match &e.kind {
            HirExprKind::Local(_) => Ok(e.ty),
            HirExprKind::Field { base, name } => {
                let Some(ty) = go(base, path, types, consts, fns, ctx)? else {
                    return Ok(None);
                };
                path.push(ConstPathSeg::Field(name.clone()));
                Ok(Some(ty))
            }
            HirExprKind::Index { base, index } => {
                let Some(ty) = go(base, path, types, consts, fns, ctx)? else {
                    return Ok(None);
                };
                let idx = const_eval_index_value(types, consts, fns, ctx, base, index)?;
                path.push(ConstPathSeg::Index(idx as usize));
                Ok(Some(ty))
            }
            _ => Ok(None),
        }
    }
    let mut path = Vec::new();
    let Some(root_ty) = go(place, &mut path, types, consts, fns, ctx)? else {
        return Ok(None);
    };
    let mut cur = place;
    while let HirExprKind::Field { base, .. } | HirExprKind::Index { base, .. } = &cur.kind {
        cur = base;
    }
    let HirExprKind::Local(local) = &cur.kind else {
        return Ok(None);
    };
    Ok(Some((*local, root_ty, path)))
}

/// OQ-U-05/GL-11a：位域结构体的逻辑字段下标 → 物理成员下标（普通字段/存储单元各算一个）；
/// 非位域结构体恒等。
fn const_phys_field_index(def: &l_types::StructDef, idx: usize) -> Option<usize> {
    if !def.bit_fields.iter().any(|b| b.is_some()) {
        return Some(idx);
    }
    let mut phys = 0usize;
    let mut i = 0usize;
    while i < def.fields.len() {
        if let Some(pos) = def.bit_fields.get(i).copied().flatten() {
            let mut j = i;
            while j < def.fields.len() {
                let Some(p) = def.bit_fields.get(j).copied().flatten() else {
                    break;
                };
                if p.unit_offset != pos.unit_offset {
                    break;
                }
                if j == idx {
                    return Some(phys);
                }
                j += 1;
            }
            phys += 1;
            i = j;
        } else {
            if i == idx {
                return Some(phys);
            }
            phys += 1;
            i += 1;
        }
    }
    None
}

/// OQ-U-05/GL-11a：在 `GlobalInit` 常量值上按字段/数组下标路径写入并返回更新后的值。
/// 普通字段替换；位域按 `(unit & !(mask<<off)) | ((v&mask)<<off)` RMW 保兄弟位域并截断（同运行期语义）；
/// 嵌套字段链递归进入子结构体（全零值按物理成员展开）；数组下标（2027-01-01 起）按元素写入，全零数组按
/// 元素类型展开后再替换；字段/下标可任意交替（`p.xs[i].f`、`m[i][j]`）。
fn const_path_update(
    types: &TypeTable,
    root_ty: TyId,
    cur: &GlobalInit,
    path: &[ConstPathSeg],
    value: GlobalInit,
) -> Option<GlobalInit> {
    let (first, rest) = path.split_first()?;
    match first {
        ConstPathSeg::Field(name) => {
            // 2027-01-01 GL-11a：`const fn` 元组字段赋值 `t.0 = v` / `t.0 += v` / 嵌套 `t.0.1 = v`。
            if let TyData::Tuple(item_tys) = types.data(root_ty) {
                let idx: usize = name.parse().ok()?;
                let field_ty = *item_tys.get(idx)?;
                let len = item_tys.len();
                let mut items: Vec<GlobalInit> = match cur {
                    GlobalInit::Zero => item_tys
                        .iter()
                        .map(|t| const_zero_value(types, *t))
                        .collect(),
                    GlobalInit::Aggregate(items) if items.len() == len => items.clone(),
                    _ => return None,
                };
                if rest.is_empty() {
                    items[idx] = value;
                } else {
                    let child = items[idx].clone();
                    items[idx] = const_path_update(types, field_ty, &child, rest, value)?;
                }
                return Some(GlobalInit::Aggregate(items));
            }
            let TyData::Struct(id) = *types.data(root_ty) else {
                return None;
            };
            let def = types.struct_def(id)?;
            let idx = def.fields.iter().position(|f| &f.name == name)?;
            let field_ty = def.fields[idx].ty;
            let members = types.struct_physical_members(root_ty);
            let member_tys: Vec<TyId> = match &members {
                Some(ms) => ms.iter().map(|(t, _)| *t).collect(),
                None => def.fields.iter().map(|f| f.ty).collect(),
            };
            let mut items: Vec<GlobalInit> = match cur {
                GlobalInit::Zero => member_tys
                    .iter()
                    .map(|t| const_zero_value(types, *t))
                    .collect(),
                GlobalInit::Aggregate(items) => {
                    if items.len() != member_tys.len() {
                        return None;
                    }
                    items.clone()
                }
                _ => return None,
            };
            let phys = const_phys_field_index(def, idx)?;
            let bitfield = def.bit_fields.get(idx).copied().flatten();
            if rest.is_empty() {
                if let Some(pos) = bitfield {
                    let raw = const_int_value(&items[phys]).unwrap_or(0);
                    let vraw = const_int_value(&value).unwrap_or(0);
                    let fmask = if pos.width >= 64 {
                        u64::MAX
                    } else {
                        (1u64 << pos.width) - 1
                    };
                    let umask = if pos.unit_bits >= 64 {
                        u64::MAX
                    } else {
                        (1u64 << pos.unit_bits) - 1
                    };
                    let cleared = raw & !(fmask << pos.bit_offset);
                    let newu = (cleared | ((vraw & fmask) << pos.bit_offset)) & umask;
                    items[phys] = GlobalInit::Int(newu);
                } else {
                    items[phys] = value;
                }
            } else {
                // 嵌套字段：位域字段是整数，不可能再有后续字段；其余进入子结构体/数组递归更新。
                if bitfield.is_some() {
                    return None;
                }
                let child = items[phys].clone();
                let new_child = const_path_update(types, field_ty, &child, rest, value)?;
                items[phys] = new_child;
            }
            Some(GlobalInit::Aggregate(items))
        }
        ConstPathSeg::Index(idx) => {
            let TyData::Array { elem, len } = *types.data(root_ty) else {
                return None;
            };
            let len = len as usize;
            if *idx >= len {
                return None;
            }
            let mut items: Vec<GlobalInit> = match cur {
                GlobalInit::Zero => (0..len).map(|_| const_zero_value(types, elem)).collect(),
                GlobalInit::Aggregate(items) if items.len() == len => items.clone(),
                _ => return None,
            };
            if rest.is_empty() {
                items[*idx] = value;
            } else {
                let child = items[*idx].clone();
                items[*idx] = const_path_update(types, elem, &child, rest, value)?;
            }
            Some(GlobalInit::Aggregate(items))
        }
    }
}

/// GL-11a：常量求值里的模式匹配（`const fn` 的 `let ... else` 用；语义与运行期/`match` 同口径）：
/// `_` 通配、字面量（整数/bool/char，按位宽）、枚举变体（`Aggregate` 首项 tag + 载荷；`Zero` 视为
/// tag 0 + 零载荷）。匹配成功返回要绑定的载荷 `(LocalId, 值)`；失败返回 `None`。
fn const_pat_match(
    pat: &HirArmPat,
    sv: &GlobalInit,
    types: &TypeTable,
) -> Option<Vec<(LocalId, GlobalInit)>> {
    match pat {
        HirArmPat::Wild => Some(Vec::new()),
        HirArmPat::Lit { ty, value, .. } => {
            let ok = match (sv, types.data(*ty)) {
                (GlobalInit::Bool(b), _) => *b == ((*value & 1) != 0),
                (GlobalInit::Char(c), _) => *c as u32 == *value as u32,
                (GlobalInit::Int(raw), TyData::Int { bits, .. }) => {
                    (raw & const_int_mask(*bits)) == (*value & const_int_mask(*bits))
                }
                (GlobalInit::Zero, _) => *value == 0,
                _ => false,
            };
            if ok {
                Some(Vec::new())
            } else {
                None
            }
        }
        HirArmPat::Variant {
            enum_ty,
            index,
            bindings,
        }
        | HirArmPat::PreludeVariant {
            enum_ty,
            index,
            bindings,
            ..
        } => {
            let fields: Vec<TyId> = match types.data(*enum_ty) {
                TyData::Enum(eid) => types
                    .enum_def(*eid)
                    .and_then(|d| d.variants.get(*index as usize))
                    .map(|v| v.fields.clone())
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
            let (tag, payload): (u64, Vec<GlobalInit>) = match sv {
                GlobalInit::Aggregate(items) if !items.is_empty() => {
                    let tag = const_int_value(&items[0]).unwrap_or(u64::MAX);
                    (tag, items[1..].to_vec())
                }
                GlobalInit::Zero => {
                    let zeros = fields.iter().map(|t| const_zero_value(types, *t)).collect();
                    (0u64, zeros)
                }
                _ => (u64::MAX, Vec::new()),
            };
            if tag != *index as u64 {
                return None;
            }
            let mut binds = Vec::new();
            for (i, b) in bindings.iter().enumerate() {
                if let Some(local) = b {
                    let v = payload
                        .get(i)
                        .cloned()
                        .or_else(|| fields.get(i).map(|t| const_zero_value(types, *t)))
                        .unwrap_or(GlobalInit::Zero);
                    binds.push((*local, v));
                }
            }
            Some(binds)
        }
    }
}

/// GL-11a 主线 R22（2026-12-19）：常量求值里的 `match` 表达式。
///
/// 语义与运行期一致：按 arm 顺序找第一个匹配的模式——`_` 通配、字面量模式（整数/bool/char，按位宽
/// 比较）、枚举变体模式（`Variant`/`PreludeVariant`：`Aggregate` 首项是 tag，其后是载荷字段；`Zero`
/// 视为 tag 0 + 零载荷；`Option`/`Result` 同样）；载荷绑定写进当前局部帧（**不新建帧**，这样 arm 体
/// 仍能读到外层 `let`/参数；求值后截断恢复）；arm 体按 arm 自身类型（缺省 match 结果类型）求值。
/// 穷尽性由 checker 保证；常量求值里没有匹配模式时显式报错而不是给默认值。
fn eval_const_match(
    scrutinee: &HirExpr,
    arms: &[HirArm],
    expected: TyId,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let Some(sty) = scrutinee.ty else {
        return Err((scrutinee.span, "常量 match 的被匹配值缺少类型".to_string()));
    };
    let sv = eval_const_expr(scrutinee, sty, types, consts, fns, ctx)?;
    for arm in arms {
        let mut binds: Vec<(LocalId, GlobalInit)> = Vec::new();
        let matched = match &arm.pat {
            HirArmPat::Wild => true,
            HirArmPat::Lit { ty, value, .. } => match (&sv, types.data(*ty)) {
                (GlobalInit::Bool(b), TyData::Bool) => *b == ((*value & 1) != 0),
                (GlobalInit::Bool(b), _) => *b == ((*value & 1) != 0),
                (GlobalInit::Char(c), _) => *c as u32 == *value as u32,
                (GlobalInit::Int(raw), TyData::Int { bits, .. }) => {
                    (raw & const_int_mask(*bits)) == (*value & const_int_mask(*bits))
                }
                (GlobalInit::Zero, _) => *value == 0,
                _ => false,
            },
            HirArmPat::Variant {
                enum_ty,
                index,
                bindings,
            }
            | HirArmPat::PreludeVariant {
                enum_ty,
                index,
                bindings,
                ..
            } => {
                let fields: Vec<TyId> = match types.data(*enum_ty) {
                    TyData::Enum(eid) => types
                        .enum_def(*eid)
                        .and_then(|d| d.variants.get(*index as usize))
                        .map(|v| v.fields.clone())
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                let (tag, payload): (u64, Vec<GlobalInit>) = match &sv {
                    GlobalInit::Aggregate(items) if !items.is_empty() => {
                        let tag = const_int_value(&items[0]).unwrap_or(u64::MAX);
                        (tag, items[1..].to_vec())
                    }
                    GlobalInit::Zero => {
                        // 全零枚举：tag 0 + 该变体各载荷字段的零值（按字段类型还原）。
                        let zeros = fields.iter().map(|t| const_zero_value(types, *t)).collect();
                        (0u64, zeros)
                    }
                    _ => (u64::MAX, Vec::new()),
                };
                if tag == *index as u64 {
                    for (i, b) in bindings.iter().enumerate() {
                        if let Some(local) = b {
                            let v = payload
                                .get(i)
                                .cloned()
                                .or_else(|| fields.get(i).map(|t| const_zero_value(types, *t)))
                                .unwrap_or(GlobalInit::Zero);
                            binds.push((*local, v));
                        }
                    }
                    true
                } else {
                    false
                }
            }
        };
        if matched {
            // 不新建帧：arm 绑定追加到当前帧（外层局部仍可见），求值后截断恢复；
            // 顶层 `const X: i64 = match ...` 没有帧时临时建一个（绑定才会被 Local 查找到）。
            let pushed_frame = if ctx.frames.is_empty() {
                ctx.frames.push(Vec::new());
                true
            } else {
                false
            };
            let saved = ctx.frames.last().map(|f| f.len()).unwrap_or(0);
            if let Some(frame) = ctx.frames.last_mut() {
                frame.extend(binds);
            }
            // 2027-01-02 GL-04f：常量 match 的守卫与运行期同语义——模式命中后守卫为 false 继续
            // 尝试后续分支（v1 守卫仅字面量/`_`，无载荷绑定；仍先建帧以保持与后续扩展一致）。
            if let Some(guard) = &arm.guard {
                let Some(gty) = guard.ty else {
                    if let Some(frame) = ctx.frames.last_mut() {
                        frame.truncate(saved);
                    }
                    if pushed_frame {
                        ctx.frames.pop();
                    }
                    return Err((guard.span, "常量 match 守卫缺少类型".to_string()));
                };
                let gv = eval_const_expr(guard, gty, types, consts, fns, ctx)?;
                if !matches!(gv, GlobalInit::Bool(true)) {
                    if let Some(frame) = ctx.frames.last_mut() {
                        frame.truncate(saved);
                    }
                    if pushed_frame {
                        ctx.frames.pop();
                    }
                    continue;
                }
            }
            let arm_ty = arm.body.ty.unwrap_or(expected);
            let result = eval_const_expr(&arm.body, arm_ty, types, consts, fns, ctx);
            if let Some(frame) = ctx.frames.last_mut() {
                frame.truncate(saved);
            }
            if pushed_frame {
                ctx.frames.pop();
            }
            return result;
        }
    }
    Err((
        scrutinee.span,
        "常量 match 没有匹配的模式（checker 应已保证穷尽）".to_string(),
    ))
}

/// 2027-01-02 GL-11a/GL-04f：常量求值——带块体分支的 `match` 在语句位/函数尾位置按流求值
/// （块内 `return`/`break`/`continue` 照常传播；普通表达式分支在 `tail=true` 时作为返回值）。
#[allow(clippy::too_many_arguments)]
fn eval_const_match_flow(
    scrutinee: &HirExpr,
    arms: &[HirArm],
    ret_ty: TyId,
    fallback: l_frontend::Span,
    mode: ConstTailMode,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    let Some(sty) = scrutinee.ty else {
        return Err((scrutinee.span, "常量 match 的被匹配值缺少类型".to_string()));
    };
    let sv = eval_const_expr(scrutinee, sty, types, consts, fns, ctx)?;
    for arm in arms {
        let Some(binds) = const_pat_match(&arm.pat, &sv, types) else {
            continue;
        };
        let pushed_frame = if ctx.frames.is_empty() {
            ctx.frames.push(Vec::new());
            true
        } else {
            false
        };
        let saved = ctx.frames.last().map(|f| f.len()).unwrap_or(0);
        if let Some(frame) = ctx.frames.last_mut() {
            frame.extend(binds);
        }
        if let Some(guard) = &arm.guard {
            let Some(gty) = guard.ty else {
                if let Some(frame) = ctx.frames.last_mut() {
                    frame.truncate(saved);
                }
                if pushed_frame {
                    ctx.frames.pop();
                }
                return Err((guard.span, "常量 match 守卫缺少类型".to_string()));
            };
            let gv = eval_const_expr(guard, gty, types, consts, fns, ctx);
            let go = match gv {
                Ok(GlobalInit::Bool(b)) => b,
                Ok(_) => {
                    if let Some(frame) = ctx.frames.last_mut() {
                        frame.truncate(saved);
                    }
                    if pushed_frame {
                        ctx.frames.pop();
                    }
                    return Err((guard.span, "常量 match 守卫必须是 bool".to_string()));
                }
                Err(e) => {
                    if let Some(frame) = ctx.frames.last_mut() {
                        frame.truncate(saved);
                    }
                    if pushed_frame {
                        ctx.frames.pop();
                    }
                    return Err(e);
                }
            };
            if !go {
                if let Some(frame) = ctx.frames.last_mut() {
                    frame.truncate(saved);
                }
                if pushed_frame {
                    ctx.frames.pop();
                }
                continue;
            }
        }
        let result = match (&arm.body.kind, mode) {
            (HirExprKind::Block(block), ConstTailMode::Discard) => {
                eval_const_stmt_block(block, ret_ty, fallback, types, consts, fns, ctx)
            }
            (HirExprKind::Block(block), ConstTailMode::Return) => {
                eval_const_block(block, ret_ty, fallback, types, consts, fns, ctx)
            }
            (HirExprKind::Block(block), ConstTailMode::Value) => {
                eval_const_value_block(block, ret_ty, fallback, types, consts, fns, ctx)
            }
            (_, ConstTailMode::Discard) => {
                eval_const_semi_expr(&arm.body, ret_ty, fallback, types, consts, fns, ctx)
            }
            (_, ConstTailMode::Return) => {
                let expected = arm.body.ty.unwrap_or(ret_ty);
                match eval_const_value_expr_flow(
                    &arm.body, expected, ret_ty, fallback, types, consts, fns, ctx,
                )? {
                    ConstFlow::Value(v) => Ok(ConstFlow::Return(v)),
                    flow => Ok(flow),
                }
            }
            (_, ConstTailMode::Value) => {
                let expected = arm.body.ty.unwrap_or(ret_ty);
                eval_const_value_expr_flow(
                    &arm.body, expected, ret_ty, fallback, types, consts, fns, ctx,
                )
            }
        };
        if let Some(frame) = ctx.frames.last_mut() {
            frame.truncate(saved);
        }
        if pushed_frame {
            ctx.frames.pop();
        }
        return result;
    }
    Err((
        scrutinee.span,
        "常量 match 没有匹配的模式（checker 应已保证穷尽）".to_string(),
    ))
}

/// GL-11a 主线 R21（2026-12-19）：常量求值里的结构体字段读。
///
/// 支持 `const` 结构体、`const fn` 参数/局部结构体、`const fn` 返回的结构体、数组元素结构体
/// （`PS[1].a`）与嵌套字段（`l.p.b`）：从 `GlobalInit::Aggregate` 按**声明序**取字段；全零结构体
/// （`GlobalInit::Zero`）按字段类型还原零值（`Int(0)` 等，保证 `ZP.a + 1` 可算）。引用/指针基
/// 在常量求值里没有值表示（`&T` 自动解引用字段读不参与常量求值），显式报错而不是猜。
fn eval_const_field(
    base: &HirExpr,
    name: &str,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let Some(base_ty) = base.ty else {
        return Err((base.span, "const fn 字段基缺少类型".to_string()));
    };
    let (field_ty, idx) = match types.data(base_ty) {
        TyData::Struct(id) => {
            let Some(def) = types.struct_def(*id) else {
                return Err((base.span, "const fn 字段基缺少结构体定义".to_string()));
            };
            let Some(idx) = def.fields.iter().position(|f| f.name == name) else {
                return Err((base.span, format!("const fn 结构体没有字段 `{name}`")));
            };
            (def.fields[idx].ty, idx)
        }
        // 2027-01-01 GL-11a：常量元组字段读 `T.0`/`T.1`（嵌套/const fn 返回元组同样可读）。
        TyData::Tuple(items) => {
            let Ok(idx) = name.parse::<usize>() else {
                return Err((
                    base.span,
                    format!("const fn 元组字段必须是数字下标（`{name}`）"),
                ));
            };
            let Some(ty) = items.get(idx).copied() else {
                return Err((
                    base.span,
                    format!(
                        "const fn 元组字段 `{name}` 越界（元组元数 {}）",
                        items.len()
                    ),
                ));
            };
            (ty, idx)
        }
        TyData::Ref { .. } => {
            return Err((
                base.span,
                "const fn 的字段读取不支持引用/指针基（常量求值无引用值；用值传参）".to_string(),
            ));
        }
        _ => {
            return Err((
                base.span,
                format!("const fn 的字段读取只支持结构体/元组（字段 `{name}`）"),
            ));
        }
    };
    // OQ-U-05（GL-11a 2027-01-01）：位域结构体常量为**物理成员**（普通字段 + 存储单元整型）；
    // 这里把逻辑字段下标映射到物理成员下标，位域字段从存储单元取 `(unit >> bit_offset) & mask`。
    let bitfield = types.bit_field(base_ty, idx);
    let phys = match types.data(base_ty) {
        TyData::Struct(id) => types
            .struct_def(*id)
            .and_then(|def| const_phys_field_index(def, idx)),
        // 元组无位域物理打包：逻辑下标即成员下标。
        TyData::Tuple(_) => Some(idx),
        _ => None,
    };
    let Some(phys) = phys else {
        return Err((
            base.span,
            format!("const fn 结构体字段 `{name}` 无法定位（位域物理成员映射失败）"),
        ));
    };
    let v = eval_const_expr(base, base_ty, types, consts, fns, ctx)?;
    match v {
        GlobalInit::Zero => Ok(const_zero_value(types, field_ty)),
        GlobalInit::Aggregate(items) => {
            if let Some(pos) = bitfield {
                let raw = items
                    .get(phys)
                    .and_then(const_int_value)
                    .ok_or_else(|| (base.span, format!("const fn 位域 `{name}` 的存储单元缺失")))?;
                let mask = if pos.width >= 64 {
                    u64::MAX
                } else {
                    (1u64 << pos.width) - 1
                };
                let value = (raw >> pos.bit_offset) & mask;
                return Ok(GlobalInit::Int(value));
            }
            items.get(phys).cloned().ok_or_else(|| {
                (
                    base.span,
                    format!(
                        "const fn 结构体字段 `{name}` 缺失（聚合只有 {} 项）",
                        items.len()
                    ),
                )
            })
        }
        _ => Err((
            base.span,
            format!("const fn 字段基不是结构体常量（字段 `{name}`）"),
        )),
    }
}

/// GL-11a（2027-01-01）：常量求值里的数组下标值——下标必须是整数常量，负下标/越界报
/// 「const fn 的下标越界」；`const fn` 的读路径与赋值路径共用。
fn const_eval_index_value(
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
    base: &HirExpr,
    index: &HirExpr,
) -> Result<u64, (l_frontend::Span, String)> {
    let Some(base_ty) = base.ty else {
        return Err((base.span, "const fn 下标基缺少类型".to_string()));
    };
    let len = match types.data(base_ty) {
        TyData::Array { len, .. } => *len,
        _ => {
            return Err((
                base.span,
                "const fn 的下标只支持数组（切片/Vec 不支持）".to_string(),
            ));
        }
    };
    let Some(idx_ty) = index.ty else {
        return Err((index.span, "const fn 的下标缺少类型".to_string()));
    };
    let (bits, signed) = match types.data(idx_ty) {
        TyData::Int { bits, signed } => (*bits, *signed),
        _ => {
            return Err((index.span, "const fn 的下标必须是整数常量".to_string()));
        }
    };
    let iv = eval_const_expr(index, idx_ty, types, consts, fns, ctx)?;
    let Some(raw) = const_int_value(&iv) else {
        return Err((index.span, "const fn 的下标必须是整数常量".to_string()));
    };
    let idx = if signed {
        let s = const_int_sext(raw, bits);
        if s < 0 {
            return Err((
                index.span,
                format!("const fn 的下标越界（下标 {s}，长度 {len}）"),
            ));
        }
        s as u64
    } else {
        raw & const_int_mask(bits)
    };
    if idx >= len {
        return Err((
            index.span,
            format!("const fn 的下标越界（下标 {idx}，长度 {len}）"),
        ));
    }
    Ok(idx)
}

/// GL-11a 主线 R20（2026-12-19）：常量求值里的数组下标读。
///
/// 支持 `const fn` 局部数组、`const` 数组与数组字面量（`a[i]`/`A[i]`/`[..][i]`）；基类型必须是数组
/// （切片/Vec 的 `&[T]` 在常量求值里没有值表示，显式报错）；下标必须是整数常量，负下标/越界报
/// 「const fn 的下标越界」而不是留到运行期或给错值。全零数组（`GlobalInit::Zero`）取任意元素仍是零值。
fn eval_const_slice_expr(
    base: &HirExpr,
    start: &HirExpr,
    end: Option<&HirExpr>,
    span: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let Some(base_ty) = base.ty else {
        return Err((base.span, "常量切片基缺少类型".to_string()));
    };
    let mut core = base_ty;
    while let TyData::Ref { inner, .. } = types.data(core) {
        core = *inner;
    }
    let eval_base = |ctx: &mut ConstEvalCtx| -> Result<GlobalInit, (l_frontend::Span, String)> {
        match &base.kind {
            HirExprKind::Unary {
                op: UnOp::Ref | UnOp::RefMut,
                expr: inner,
            } => {
                let Some(t) = inner.ty else {
                    return Err((base.span, "常量切片基缺少内部类型".to_string()));
                };
                eval_const_expr(inner, t, types, consts, fns, ctx)
            }
            _ => eval_const_expr(base, base_ty, types, consts, fns, ctx),
        }
    };
    let items: Vec<GlobalInit> = match types.data(core).clone() {
        TyData::Array { elem, len } => {
            let v = eval_base(ctx)?;
            match v {
                GlobalInit::Zero => vec![const_zero_value(types, elem); len as usize],
                GlobalInit::Aggregate(xs) if xs.len() == len as usize => xs,
                _ => return Err((base.span, "const fn 的切片基不是数组常量".to_string())),
            }
        }
        TyData::Slice(_) => match eval_base(ctx)? {
            GlobalInit::Aggregate(xs) => xs,
            _ => return Err((base.span, "const fn 的切片基不是常量切片".to_string())),
        },
        _ => {
            return Err((
                base.span,
                "const fn 的切片基只支持数组或 `&[T]` 切片".to_string(),
            ))
        }
    };
    let len = items.len() as u64;
    let Some(idx_ty) = start.ty.or_else(|| end.and_then(|e| e.ty)) else {
        return Err((span, "const fn 的切片边界缺少类型".to_string()));
    };
    let (bits, signed) = match types.data(idx_ty) {
        TyData::Int { bits, signed } => (*bits, *signed),
        _ => {
            return Err((span, "const fn 的切片边界必须是整数常量".to_string()));
        }
    };
    let eval_bound =
        |e: &HirExpr, ctx: &mut ConstEvalCtx| -> Result<u64, (l_frontend::Span, String)> {
            let v = eval_const_expr(e, idx_ty, types, consts, fns, ctx)?;
            let Some(raw) = const_int_value(&v) else {
                return Err((e.span, "const fn 的切片边界必须是整数常量".to_string()));
            };
            if signed {
                let s = const_int_sext(raw, bits);
                if s < 0 {
                    return Err((
                        e.span,
                        format!("const fn 的切片边界越界（{s}，长度 {len}）"),
                    ));
                }
                Ok(s as u64)
            } else {
                Ok(raw & const_int_mask(bits))
            }
        };
    let s = eval_bound(start, ctx)?;
    let t = match end {
        Some(e) => eval_bound(e, ctx)?,
        None => len,
    };
    if s > t || t > len {
        return Err((
            span,
            format!("const fn 的切片范围 {s}..{t} 越界（长度 {len}）"),
        ));
    }
    Ok(GlobalInit::Aggregate(
        items[s as usize..t as usize].to_vec(),
    ))
}

fn eval_const_index(
    base: &HirExpr,
    index: &HirExpr,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let Some(base_ty) = base.ty else {
        return Err((base.span, "const fn 下标基缺少类型".to_string()));
    };
    // 2027-01-02 GL-11a：切片形参 `&[T]` 的常量索引读取——值以数组聚合保存，越界按实际长度拒绝。
    let slice_ty = match types.data(base_ty) {
        TyData::Slice(_) => Some(base_ty),
        TyData::Ref { inner, .. } if matches!(types.data(*inner), TyData::Slice(_)) => Some(*inner),
        _ => None,
    };
    if let Some(sty) = slice_ty {
        let _elem = match types.data(sty) {
            TyData::Slice(elem) => *elem,
            _ => return Err((base.span, "const fn 切片类型错误".to_string())),
        };
        let arr = eval_const_expr(base, base_ty, types, consts, fns, ctx)?;
        let GlobalInit::Aggregate(items) = arr else {
            return Err((base.span, "const fn 切片参数不是常量数组".to_string()));
        };
        let Some(idx_ty) = index.ty else {
            return Err((index.span, "const fn 的下标缺少类型".to_string()));
        };
        let (bits, signed) = match types.data(idx_ty) {
            TyData::Int { bits, signed } => (*bits, *signed),
            _ => {
                return Err((index.span, "const fn 的下标必须是整数常量".to_string()));
            }
        };
        let iv = eval_const_expr(index, idx_ty, types, consts, fns, ctx)?;
        let Some(raw) = const_int_value(&iv) else {
            return Err((index.span, "const fn 的下标必须是整数常量".to_string()));
        };
        let idx = if signed {
            let s = const_int_sext(raw, bits);
            if s < 0 {
                return Err((
                    index.span,
                    format!("const fn 的下标越界（下标 {s}，长度 {}）", items.len()),
                ));
            }
            s as u64
        } else {
            raw & const_int_mask(bits)
        };
        let Some(v) = items.get(idx as usize).cloned() else {
            return Err((
                index.span,
                format!("const fn 的下标越界（下标 {idx}，长度 {}）", items.len()),
            ));
        };
        return Ok(v);
    }
    let (elem, len) = match types.data(base_ty) {
        TyData::Array { elem, len } => (*elem, *len),
        _ => {
            return Err((
                base.span,
                "const fn 的下标只支持数组（切片/Vec 不支持）".to_string(),
            ));
        }
    };
    let idx = const_eval_index_value(types, consts, fns, ctx, base, index)?;
    let arr = eval_const_expr(base, base_ty, types, consts, fns, ctx)?;
    match arr {
        GlobalInit::Zero => Ok(const_zero_value(types, elem)),
        GlobalInit::Aggregate(items) => items.get(idx as usize).cloned().ok_or_else(|| {
            (
                base.span,
                format!("const fn 的下标越界（下标 {idx}，长度 {len}）"),
            )
        }),
        _ => Err((base.span, "const fn 的下标基不是数组常量".to_string())),
    }
}

/// GL-11a 主线 R11：`const fn` 调用求值（仅在常量求值器里展开；运行期调用仍走普通函数）。
#[allow(clippy::too_many_arguments)]
fn eval_const_call(
    callee: &HirCallee,
    args: &[HirExpr],
    expr: &HirExpr,
    expected: TyId,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let id = match callee {
        HirCallee::Fn(id) => *id,
        // 2027-01-01 GL-11a：`const fn` 内**经函数指针调用**——callee 为 `fn(..) -> R` 表达式（参数/局部/常量/
        // 调用返回的函数指针）；常量求值其值（`GlobalInit::FnPtr`）后复用直接调用路径（目标仍须是 `const fn`）。
        HirCallee::Indirect { callee: ce } => {
            let cty = ce
                .ty
                .ok_or_else(|| (expr.span, "函数调用不是常量（函数指针缺类型）".to_string()))?;
            let cv = eval_const_expr(ce, cty, types, consts, fns, ctx)?;
            match cv {
                GlobalInit::FnPtr { fn_id } => l_hir::FnId(fn_id),
                _ => {
                    return Err((
                        expr.span,
                        "函数调用不是常量（函数指针值未知，无法解析目标）".to_string(),
                    ))
                }
            }
        }
        _ => return Err((expr.span, "函数调用不是常量".to_string())),
    };
    let Some(f) = fns.get(id.0 as usize) else {
        return Err((expr.span, "函数调用不是常量（未知函数）".to_string()));
    };
    if !f.is_const || f.is_decl {
        // 保留旧诊断子串「函数调用不是常量」，R7/R2 的既有负例不受影响。
        return Err((
            expr.span,
            format!("函数调用不是常量（`{}` 不是 `const fn`）", f.name),
        ));
    }
    // GL-11a 主线 R19（2026-12-19）：允许 `const fn` 递归——不再用 `fn_stack.contains` 一律拒绝；
    // 递归由**调用嵌套上限 CONST_FN_MAX_DEPTH（32 层）**与**调用预算 fuel（1024 次）**共同封顶
    // （任一项耗尽即报错；循环另有 4096 次迭代预算）。这样 `fact`/`fib`/互递归等有界递归可在
    // 编译期求值，死递归/失控递归仍显式失败而不是让编译器栈溢出。
    if ctx.fn_stack.len() >= CONST_FN_MAX_DEPTH {
        return Err((
            expr.span,
            format!("const fn 调用嵌套过深（上限 {CONST_FN_MAX_DEPTH} 层）"),
        ));
    }
    if ctx.fuel == 0 {
        return Err((
            expr.span,
            format!(
                "常量求值超出 fuel 上限（const fn 调用预算 {CONST_FN_BUDGET} 次；递归也计入该预算）"
            ),
        ));
    }
    ctx.fuel -= 1;
    if args.len() != f.params.len() {
        return Err((
            expr.span,
            format!(
                "`{}` 调用实参个数不匹配（{} 个实参，{} 个形参）",
                f.name,
                args.len(),
                f.params.len()
            ),
        ));
    }
    let mut frame: Vec<(LocalId, GlobalInit)> = Vec::with_capacity(f.params.len());
    for (param, arg) in f.params.iter().zip(args.iter()) {
        // 2027-01-02 GL-11a：`const fn` 的切片形参 `&[T]`——实参 `&数组` 解引用到数组常量作为切片值。
        let slice_param = matches!(
            types.data(param.ty),
            TyData::Ref { inner, .. } if matches!(types.data(*inner), TyData::Slice(_))
        );
        let v = if slice_param {
            // 剥掉 checker 插入的 `&[T;N] -> &[T]` 强转与 `&数组` 取引用，得到数组常量值。
            let mut e = arg;
            loop {
                match &e.kind {
                    HirExprKind::Unary {
                        op: UnOp::Ref | UnOp::RefMut,
                        expr: inner,
                    } => e = inner,
                    HirExprKind::SliceFromArray { array, .. } => e = array,
                    _ => break,
                }
            }
            let Some(t) = e.ty else {
                return Err((arg.span, "切片实参缺少类型".to_string()));
            };
            eval_const_expr(e, t, types, consts, fns, ctx)?
        } else {
            eval_const_expr(arg, param.ty, types, consts, fns, ctx)?
        };
        frame.push((param.local, v));
    }
    ctx.fn_stack.push(id.0);
    ctx.frames.push(frame);
    // `unchecked` 是词法作用域：被调 `const fn` 内按自己的块重新计（调用方 unchecked 不泄漏进被调函数）。
    let saved_unchecked = ctx.unchecked;
    ctx.unchecked = 0;
    let result = eval_const_fn_body(f, types, consts, fns, ctx);
    ctx.unchecked = saved_unchecked;
    ctx.frames.pop();
    ctx.fn_stack.pop();
    let _ = expected;
    result
}

/// 求值一个 `const fn` 的函数体（R12：`let`/赋值/`return`/`if`/`while`/`for`/`loop`/`break`/`continue`/`assert` + 尾表达式）。
fn eval_const_fn_body(
    f: &HirFn,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    match eval_const_block(&f.body, f.ret, f.span, types, consts, fns, ctx)? {
        ConstFlow::Return(v) => Ok(v),
        ConstFlow::Value(v) => Ok(v),
        ConstFlow::Normal => {
            if matches!(types.data(f.ret), TyData::Unit) {
                Ok(GlobalInit::Zero)
            } else {
                Err((
                    f.span,
                    format!(
                        "`const fn {}` 没有返回值（需要 `return` 或尾表达式）",
                        f.name
                    ),
                ))
            }
        }
        ConstFlow::Break | ConstFlow::Continue => Err((
            f.span,
            "`const fn` 的 break/continue 只能出现在循环里".to_string(),
        )),
    }
}

#[allow(clippy::too_many_arguments)]
/// 2027-01-02 GL-11a：const fn 求值的 for-each 数组迭代项（数组常量或零值 → 长度项）。
fn eval_const_array_items(
    src: &HirExpr,
    src_ty: TyId,
    elem: TyId,
    len: u64,
    span: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<Vec<GlobalInit>, (l_frontend::Span, String)> {
    match eval_const_expr(src, src_ty, types, consts, fns, ctx)? {
        GlobalInit::Zero => Ok(vec![const_zero_value(types, elem); len as usize]),
        GlobalInit::Aggregate(v) if v.len() == len as usize => Ok(v),
        _ => Err((
            span,
            format!("const fn 的 for-each 迭代源不是数组常量（期望长度 {len}）"),
        )),
    }
}

fn eval_const_block_impl(
    block: &HirBlock,
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
    mode: ConstTailMode,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    for stmt in &block.stmts {
        match stmt {
            HirStmt::Let {
                local, ty, init, ..
            } => {
                // 2027-01-02 GL-11a：未初始化 `let`（`let mut x; x = ...`）——先占位，
                // 读取未初始化由 checker（E-UNINIT-USE）拒绝；常量求值随后续赋值写入。
                let v = match init {
                    Some(init) => {
                        let expected = (*ty).or(init.ty).unwrap_or(ret_ty);
                        // 2027-01-02 GL-11a：初始化表达式可为值位置块/块体 match；
                        // 显式 return/break/continue 从 `let` 语句传播（不绑定局部）。
                        match eval_const_value_expr_flow(
                            init, expected, ret_ty, fallback, types, consts, fns, ctx,
                        )? {
                            ConstFlow::Value(v) => v,
                            flow => return Ok(flow),
                        }
                    }
                    None => GlobalInit::Zero,
                };
                if let Some(frame) = ctx.frames.last_mut() {
                    frame.push((*local, v));
                } else {
                    return Err((fallback, "常量求值缺少局部帧".to_string()));
                }
            }
            HirStmt::Return(expr) => {
                let v = match expr {
                    Some(e) => {
                        let expected = e.ty.unwrap_or(ret_ty);
                        match eval_const_value_expr_flow(
                            e, expected, ret_ty, fallback, types, consts, fns, ctx,
                        )? {
                            ConstFlow::Value(v) | ConstFlow::Return(v) => v,
                            ConstFlow::Break => return Ok(ConstFlow::Break),
                            ConstFlow::Continue => return Ok(ConstFlow::Continue),
                            ConstFlow::Normal => GlobalInit::Zero,
                        }
                    }
                    None => GlobalInit::Zero,
                };
                return Ok(ConstFlow::Return(v));
            }
            HirStmt::If {
                cond,
                then,
                otherwise,
            } => {
                let Some(cond_ty) = cond.ty else {
                    return Err((cond.span, "if 条件缺少类型".to_string()));
                };
                let c = eval_const_expr(cond, cond_ty, types, consts, fns, ctx)?;
                let GlobalInit::Bool(b) = c else {
                    return Err((cond.span, "if 条件必须是 bool 常量".to_string()));
                };
                if b {
                    match eval_const_block(then, ret_ty, fallback, types, consts, fns, ctx)? {
                        ConstFlow::Normal => {}
                        flow => return Ok(flow),
                    }
                } else if let Some(else_stmt) = otherwise {
                    match eval_const_stmt(else_stmt, ret_ty, fallback, types, consts, fns, ctx)? {
                        ConstFlow::Normal => {}
                        flow => return Ok(flow),
                    }
                }
            }
            HirStmt::Semi(e) => {
                // `assert(cond)` 语句：求值并丢弃 Unit 结果；假条件会带「编译期断言失败」前缀返回。
                // 2027-01-01：`if let`/`while let` 去糖产物（Match/Block 语句）按控制流求值。
                match eval_const_semi_expr(e, ret_ty, fallback, types, consts, fns, ctx)? {
                    ConstFlow::Normal => {}
                    flow => return Ok(flow),
                }
            }
            // GL-11a R12：局部变量赋值（`let mut`）；2027-01-01 起字段赋值支持普通字段替换 / 位域 RMW /
            // 嵌套字段链，且支持数组下标赋值（`a[i] = v`、`p.xs[i].f = v`、`m[i][j] = v`）；解引用赋值仍显式拒绝。
            HirStmt::Assign { place, value } => {
                let expected = place.ty.or(value.ty).unwrap_or(ret_ty);
                let v = match eval_const_value_expr_flow(
                    value, expected, ret_ty, fallback, types, consts, fns, ctx,
                )? {
                    ConstFlow::Value(v) => v,
                    flow => return Ok(flow),
                };
                if let HirExprKind::Local(local) = &place.kind {
                    if !const_set_local(&mut ctx.frames, *local, v) {
                        return Err((place.span, "const fn 赋值目标不是当前局部变量".to_string()));
                    }
                } else {
                    let Some((local, root_ty, path)) =
                        const_assign_place(place, types, consts, fns, ctx)?
                    else {
                        return Err((
                            place.span,
                            "const fn 暂不支持给解引用赋值（支持局部变量、字段与数组下标赋值）"
                                .to_string(),
                        ));
                    };
                    let cur = const_get_local(&ctx.frames, local)
                        .cloned()
                        .ok_or_else(|| {
                            (place.span, "const fn 赋值目标不是当前局部变量".to_string())
                        })?;
                    let newv =
                        const_path_update(types, root_ty, &cur, &path, v).ok_or_else(|| {
                            (place.span, "const fn 赋值失败（目标不可写）".to_string())
                        })?;
                    if !const_set_local(&mut ctx.frames, local, newv) {
                        return Err((place.span, "const fn 赋值目标不是当前局部变量".to_string()));
                    }
                }
            }
            // GL-11a R12：复合赋值（`+=` 等）——复用常量二元运算（place 作 lhs/结果类型）。
            // 2027-01-01：字段复合赋值支持（位域先读旧值 → 基类型运算 → 掩码写回）；数组下标复合赋值同口径。
            HirStmt::AssignOp { place, op, value } => {
                let newv = eval_const_binary(*op, place, value, place, types, consts, fns, ctx)?;
                if let HirExprKind::Local(local) = &place.kind {
                    if !const_set_local(&mut ctx.frames, *local, newv) {
                        return Err((place.span, "const fn 赋值目标不是当前局部变量".to_string()));
                    }
                } else {
                    let Some((local, root_ty, path)) =
                        const_assign_place(place, types, consts, fns, ctx)?
                    else {
                        return Err((
                            place.span,
                            "const fn 暂不支持给解引用赋值（支持局部变量、字段与数组下标赋值）"
                                .to_string(),
                        ));
                    };
                    let cur = const_get_local(&ctx.frames, local)
                        .cloned()
                        .ok_or_else(|| {
                            (place.span, "const fn 赋值目标不是当前局部变量".to_string())
                        })?;
                    let upd =
                        const_path_update(types, root_ty, &cur, &path, newv).ok_or_else(|| {
                            (place.span, "const fn 赋值失败（目标不可写）".to_string())
                        })?;
                    if !const_set_local(&mut ctx.frames, local, upd) {
                        return Err((place.span, "const fn 赋值目标不是当前局部变量".to_string()));
                    }
                }
            }
            // GL-11a R12：`while` 循环（每轮扣 loop_fuel；`break`/`continue`/`return` 按语句语义）。
            HirStmt::While { cond, body } => loop {
                let Some(cond_ty) = cond.ty else {
                    return Err((cond.span, "while 条件缺少类型".to_string()));
                };
                let c = eval_const_expr(cond, cond_ty, types, consts, fns, ctx)?;
                let GlobalInit::Bool(b) = c else {
                    return Err((cond.span, "while 条件必须是 bool 常量".to_string()));
                };
                if !b {
                    break;
                }
                if ctx.loop_fuel == 0 {
                    return Err((
                        cond.span,
                        format!(
                            "常量求值超出 fuel 上限（循环迭代预算 {CONST_LOOP_BUDGET} 次；while 条件一直为真）"
                        ),
                    ));
                }
                ctx.loop_fuel -= 1;
                match eval_const_block(body, ret_ty, fallback, types, consts, fns, ctx)? {
                    ConstFlow::Normal | ConstFlow::Continue => {}
                    ConstFlow::Break => break,
                    ConstFlow::Return(v) => return Ok(ConstFlow::Return(v)),
                    ConstFlow::Value(v) => return Ok(ConstFlow::Value(v)),
                }
            },
            // GL-11a R12：`for i in a..b`（整数范围；每轮扣 loop_fuel；越界/非整数显式报错）。
            HirStmt::For {
                local,
                start,
                end,
                body,
            } => {
                let (Some(st), Some(en)) = (start.ty, end.ty) else {
                    return Err((fallback, "const fn 的 for 范围缺少类型".to_string()));
                };
                let (bits, signed) = match types.data(st) {
                    TyData::Int { bits, signed } => (*bits, *signed),
                    _ => {
                        return Err((
                            start.span,
                            "const fn 的 for 只支持整数范围（`0..n` 等）".to_string(),
                        ));
                    }
                };
                let sv = eval_const_expr(start, st, types, consts, fns, ctx)?;
                let ev = eval_const_expr(end, en, types, consts, fns, ctx)?;
                let (Some(mut cur), Some(hi)) = (const_int_value(&sv), const_int_value(&ev)) else {
                    return Err((start.span, "const fn 的 for 范围必须是整数常量".to_string()));
                };
                cur &= const_int_mask(bits);
                let hi = hi & const_int_mask(bits);
                loop {
                    let less = if signed {
                        l_types::const_eval::int_sext(cur, bits)
                            < l_types::const_eval::int_sext(hi, bits)
                    } else {
                        cur < hi
                    };
                    if !less {
                        break;
                    }
                    if ctx.loop_fuel == 0 {
                        return Err((
                            fallback,
                            format!(
                                "常量求值超出 fuel 上限（循环迭代预算 {CONST_LOOP_BUDGET} 次；for 范围过长）"
                            ),
                        ));
                    }
                    ctx.loop_fuel -= 1;
                    const_bind_loop_local(&mut ctx.frames, *local, GlobalInit::Int(cur));
                    match eval_const_block(body, ret_ty, fallback, types, consts, fns, ctx)? {
                        ConstFlow::Normal | ConstFlow::Continue => {}
                        ConstFlow::Break => break,
                        ConstFlow::Return(v) => return Ok(ConstFlow::Return(v)),
                        ConstFlow::Value(v) => return Ok(ConstFlow::Value(v)),
                    }
                    cur = cur.wrapping_add(1) & const_int_mask(bits);
                }
            }
            // GL-11a R12：`loop { ... }`（只靠 break/return 退出；每轮扣 loop_fuel）。
            HirStmt::Loop { body } => loop {
                if ctx.loop_fuel == 0 {
                    return Err((
                        fallback,
                        format!(
                            "常量求值超出 fuel 上限（循环迭代预算 {CONST_LOOP_BUDGET} 次；loop 无 break/return）"
                        ),
                    ));
                }
                ctx.loop_fuel -= 1;
                match eval_const_block(body, ret_ty, fallback, types, consts, fns, ctx)? {
                    ConstFlow::Normal | ConstFlow::Continue => {}
                    ConstFlow::Break => break,
                    ConstFlow::Return(v) => return Ok(ConstFlow::Return(v)),
                    ConstFlow::Value(v) => return Ok(ConstFlow::Value(v)),
                }
            },
            HirStmt::Break => return Ok(ConstFlow::Break),
            HirStmt::Continue => return Ok(ConstFlow::Continue),
            // GL-11a 主线 R20（2026-12-19）：`for x in xs`（数组常量）——支持局部数组、`const` 数组与数组字面量；
            // 2027-01-02：另支持数组切片 `arr[a..b]`/`arr[..]`（基为数组或 `&数组`，切片基须是数组常量）。
            // 每轮扣 loop_fuel（4096）；`break`/`continue`/`return` 语义同整数范围 for。Vec/切片引用仍显式拒绝。
            HirStmt::ForEach { local, iter, body } => {
                let Some(it_ty) = iter.ty else {
                    return Err((iter.span, "const fn 的 for-each 迭代源缺少类型".to_string()));
                };
                let items: Vec<GlobalInit> = match &iter.kind {
                    HirExprKind::Unary {
                        op: UnOp::Ref | UnOp::RefMut,
                        expr: inner_e,
                    } => match inner_e.ty {
                        Some(t) => match types.data(t).clone() {
                            TyData::Array { elem, len } => {
                                let items = eval_const_array_items(
                                    inner_e, t, elem, len, iter.span, types, consts, fns, ctx,
                                )?;
                                items
                            }
                            TyData::Ref { inner, .. }
                                if matches!(types.data(inner), TyData::Slice(_)) =>
                            {
                                // 2027-01-02 GL-11a：`for x in s`（`s: &[T]` 切片形参）——值来自数组常量聚合。
                                let v = eval_const_expr(inner_e, t, types, consts, fns, ctx)?;
                                match v {
                                    GlobalInit::Aggregate(items) => items,
                                    _ => {
                                        return Err((
                                            iter.span,
                                            "const fn 的切片参数不是常量数组".to_string(),
                                        ))
                                    }
                                }
                            }
                            _ => {
                                return Err((
                                    iter.span,
                                    "const fn 的 for-each 只支持数组/`&数组`/数组切片（切片引用/Vec 迭代暂不支持）"
                                        .to_string(),
                                ))
                            }
                        },
                        None => {
                            return Err((
                                iter.span,
                                "const fn 的 for-each 只支持数组/`&数组`/数组切片（切片引用/Vec 迭代暂不支持）"
                                    .to_string(),
                            ))
                        }
                    },
                    HirExprKind::Slice { base, start, end } => {
                        // 基可为数组值，或 `&数组` 表达式（解引用到数组）。
                        let (base_expr, base_ty) = match &base.kind {
                            HirExprKind::Unary {
                                op: UnOp::Ref | UnOp::RefMut,
                                expr: inner,
                            } => {
                                let Some(t) = inner.ty else {
                                    return Err((
                                        iter.span,
                                        "const fn 的 for-each 切片基缺少类型".to_string(),
                                    ));
                                };
                                (&**inner, t)
                            }
                            _ => match base.ty {
                                Some(t) => (&**base, t),
                                None => {
                                    return Err((
                                        iter.span,
                                        "const fn 的 for-each 切片基缺少类型".to_string(),
                                    ))
                                }
                            },
                        };
                        let mut core = base_ty;
                        while let TyData::Ref { inner, .. } = types.data(core) {
                            core = *inner;
                        }
                        let (all, len) = match types.data(core).clone() {
                            TyData::Array { elem, len } => {
                                let all = eval_const_array_items(
                                    base_expr, base_ty, elem, len, iter.span, types, consts, fns,
                                    ctx,
                                )?;
                                (all, len)
                            }
                            // 2027-01-02 GL-11a：切片形参/切片表达式的再切片（`for x in s[1..3]`）。
                            TyData::Slice(_) => {
                                let v = eval_const_expr(
                                    base_expr, base_ty, types, consts, fns, ctx,
                                )?;
                                let all = match v {
                                    GlobalInit::Aggregate(xs) => xs,
                                    _ => {
                                        return Err((
                                            iter.span,
                                            "const fn 的 for-each 切片基不是常量切片".to_string(),
                                        ))
                                    }
                                };
                                let len = all.len() as u64;
                                (all, len)
                            }
                            _ => {
                                return Err((
                                    iter.span,
                                    "const fn 的 for-each 切片基只支持数组/切片（Vec 基暂不支持）"
                                        .to_string(),
                                ))
                            }
                        };
                        let Some(usize_ty) = start.ty.or_else(|| end.as_ref().and_then(|e| e.ty))
                        else {
                            return Err((
                                iter.span,
                                "const fn 的 for-each 切片边界缺少类型".to_string(),
                            ));
                        };
                        let s = match eval_const_expr(start, usize_ty, types, consts, fns, ctx)? {
                            GlobalInit::Int(v) => v,
                            _ => {
                                return Err((
                                    start.span,
                                    "const fn 的 for-each 切片起点必须是整数常量".to_string(),
                                ))
                            }
                        };
                        let t = match end {
                            Some(e) => {
                                match eval_const_expr(e, usize_ty, types, consts, fns, ctx)? {
                                    GlobalInit::Int(v) => v,
                                    _ => {
                                        return Err((
                                            e.span,
                                            "const fn 的 for-each 切片终点必须是整数常量"
                                                .to_string(),
                                        ))
                                    }
                                }
                            }
                            None => len,
                        };
                        if s > t || t > len {
                            return Err((
                                iter.span,
                                format!(
                                    "const fn 的 for-each 切片范围 {s}..{t} 越界（数组长度 {len}）"
                                ),
                            ));
                        }
                        all[s as usize..t as usize].to_vec()
                    }
                    _ => match types.data(it_ty).clone() {
                        TyData::Array { elem, len } => {
                            let items = eval_const_array_items(
                                iter, it_ty, elem, len, iter.span, types, consts, fns, ctx,
                            )?;
                            items
                        }
                        TyData::Ref { inner, .. }
                            if matches!(types.data(inner), TyData::Slice(_)) =>
                        {
                            // 2027-01-02 GL-11a：`for x in s`（`s: &[T]` 切片形参）。
                            let v = eval_const_expr(iter, it_ty, types, consts, fns, ctx)?;
                            match v {
                                GlobalInit::Aggregate(items) => items,
                                _ => {
                                    return Err((
                                        iter.span,
                                        "const fn 的切片参数不是常量数组".to_string(),
                                    ))
                                }
                            }
                        }
                        _ => {
                            return Err((
                                iter.span,
                                "const fn 的 for-each 只支持数组/`&数组`/数组切片（切片引用/Vec 迭代暂不支持）"
                                    .to_string(),
                            ))
                        }
                    },
                };
                for item in items {
                    if ctx.loop_fuel == 0 {
                        return Err((
                            fallback,
                            format!(
                                "常量求值超出 fuel 上限（循环迭代预算 {CONST_LOOP_BUDGET} 次；for-each 过长）"
                            ),
                        ));
                    }
                    ctx.loop_fuel -= 1;
                    const_bind_loop_local(&mut ctx.frames, *local, item);
                    match eval_const_block(body, ret_ty, fallback, types, consts, fns, ctx)? {
                        ConstFlow::Normal | ConstFlow::Continue => {}
                        ConstFlow::Break => break,
                        ConstFlow::Return(v) => return Ok(ConstFlow::Return(v)),
                        ConstFlow::Value(v) => return Ok(ConstFlow::Value(v)),
                    }
                }
            }
            // GL-11a：`unsafe { }`（域/unsafe 检查由前端完成；常量求值按普通块求值）与
            // `unchecked { }`（块内整数 `+ - *` 按回绕；进入被调 `const fn` 时清零）。
            HirStmt::Unsafe { body } => {
                match eval_const_block(body, ret_ty, fallback, types, consts, fns, ctx)? {
                    ConstFlow::Normal => {}
                    flow => return Ok(flow),
                }
            }
            HirStmt::Unchecked { body } => {
                ctx.unchecked += 1;
                let r = eval_const_block(body, ret_ty, fallback, types, consts, fns, ctx);
                ctx.unchecked -= 1;
                match r? {
                    ConstFlow::Normal => {}
                    flow => return Ok(flow),
                }
            }
            // GL-11a：`let P = e else { ... }`——scrutinee 求值后按常量模式匹配（同 match 口径）；
            // 命中：载荷绑定进当前局部帧；未命中：执行 else 块（checker 保证发散 → 返回其控制流）。
            HirStmt::LetElse {
                pat,
                scrutinee,
                guard,
                else_block,
            } => {
                let Some(sty) = scrutinee.ty else {
                    return Err((
                        scrutinee.span,
                        "常量 let ... else 的被匹配值缺少类型".to_string(),
                    ));
                };
                let sv = eval_const_expr(scrutinee, sty, types, consts, fns, ctx)?;
                match const_pat_match(pat, &sv, types) {
                    Some(binds) => {
                        let pushed_frame = if ctx.frames.is_empty() {
                            ctx.frames.push(Vec::new());
                            true
                        } else {
                            false
                        };
                        let saved = ctx.frames.last().map(|f| f.len()).unwrap_or(0);
                        if let Some(frame) = ctx.frames.last_mut() {
                            frame.extend(binds);
                        }
                        // GL-04f（2027-01-02）：常量里的 `let ... else` 守卫——模式命中后守卫为
                        // false 走 else 块；守卫可读本语句绑定，失败路径不回落到后续语句。
                        if let Some(guard) = guard {
                            let Some(gty) = guard.ty else {
                                if let Some(frame) = ctx.frames.last_mut() {
                                    frame.truncate(saved);
                                }
                                if pushed_frame {
                                    ctx.frames.pop();
                                }
                                return Err((
                                    guard.span,
                                    "常量 let ... else 守卫缺少类型".to_string(),
                                ));
                            };
                            let gv = eval_const_expr(guard, gty, types, consts, fns, ctx)?;
                            if !matches!(gv, GlobalInit::Bool(true)) {
                                if let Some(frame) = ctx.frames.last_mut() {
                                    frame.truncate(saved);
                                }
                                if pushed_frame {
                                    ctx.frames.pop();
                                }
                                return eval_const_block(
                                    else_block, ret_ty, fallback, types, consts, fns, ctx,
                                );
                            }
                        }
                    }
                    None => {
                        return eval_const_block(
                            else_block, ret_ty, fallback, types, consts, fns, ctx,
                        );
                    }
                }
            }
            HirStmt::Error => {
                return Err((fallback, "常量求值遇到无效语句".to_string()));
            }
        }
    }
    if let Some(tail) = &block.tail {
        // 2027-01-02 GL-11a/GL-04f：函数尾/块尾是带块体分支的 `match` 或块表达式时按流求值。
        if let HirExprKind::Match { scrutinee, arms } = &tail.kind {
            if arms
                .iter()
                .any(|a| matches!(a.body.kind, HirExprKind::Block(_)))
            {
                return eval_const_match_flow(
                    scrutinee, arms, ret_ty, fallback, mode, types, consts, fns, ctx,
                );
            }
        }
        if let HirExprKind::Block(b) = &tail.kind {
            return match mode {
                ConstTailMode::Discard => {
                    eval_const_stmt_block(b, ret_ty, fallback, types, consts, fns, ctx)
                }
                ConstTailMode::Return => {
                    eval_const_block(b, ret_ty, fallback, types, consts, fns, ctx)
                }
                ConstTailMode::Value => {
                    eval_const_value_block(b, ret_ty, fallback, types, consts, fns, ctx)
                }
            };
        }
        let expected = tail.ty.unwrap_or(ret_ty);
        let v = eval_const_expr(tail, expected, types, consts, fns, ctx)?;
        // 2027-01-01 GL-11a：`if let`/`while let` 分支块是语句块（值为 `()`/`!`，丢弃），
        // 其尾表达式不能当作函数 `return` 传播。2027-01-02 GL-11a：值位置块返回 `Value`，
        // 与显式 `return` 的函数返回传播区分。
        return Ok(match mode {
            ConstTailMode::Discard => ConstFlow::Normal,
            ConstTailMode::Return => ConstFlow::Return(v),
            ConstTailMode::Value => ConstFlow::Value(v),
        });
    }
    Ok(ConstFlow::Normal)
}

/// GL-11a（2027-01-01）：`if let`/`while let` 去糖后的分支块——按语句块求值（尾值丢弃，控制流照常传播）。
fn eval_const_stmt_block(
    block: &HirBlock,
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    eval_const_block_impl(
        block,
        ret_ty,
        fallback,
        types,
        consts,
        fns,
        ctx,
        ConstTailMode::Discard,
    )
}

/// 2027-01-02 GL-11a：值位置块表达式——块尾值作为该表达式的值（`Value`），
/// 显式 `return`/`break`/`continue` 仍向外传播。
fn eval_const_value_block(
    block: &HirBlock,
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    let flow = eval_const_block_impl(
        block,
        ret_ty,
        fallback,
        types,
        consts,
        fns,
        ctx,
        ConstTailMode::Value,
    )?;
    // 无尾表达式的块值即 `()`；作为值位置时用零值表示（与普通块尾求值口径一致）。
    if matches!(flow, ConstFlow::Normal) {
        Ok(ConstFlow::Value(GlobalInit::Zero))
    } else {
        Ok(flow)
    }
}

/// 2027-01-02 GL-11a：值位置表达式——直接块/带块体分支的 `match` 走值流求值
/// （块尾值 → `Value`，显式 `return`/`break`/`continue` 传播）；其余表达式复用普通常量求值。
#[allow(clippy::too_many_arguments)]
fn eval_const_value_expr_flow(
    e: &HirExpr,
    expected: TyId,
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    match &e.kind {
        HirExprKind::Block(block) => {
            eval_const_value_block(block, ret_ty, fallback, types, consts, fns, ctx)
        }
        HirExprKind::Match { scrutinee, arms }
            if arms
                .iter()
                .any(|a| matches!(a.body.kind, HirExprKind::Block(_))) =>
        {
            eval_const_match_flow(
                scrutinee,
                arms,
                ret_ty,
                fallback,
                ConstTailMode::Value,
                types,
                consts,
                fns,
                ctx,
            )
        }
        _ => Ok(ConstFlow::Value(eval_const_expr(
            e, expected, types, consts, fns, ctx,
        )?)),
    }
}

/// GL-04f（2027-01-02）：常量求值一个解构 `match` 的内部值块——绑定语句（`let`）求值进当前
/// 局部帧（与 `eval_const_block_impl` 的 `Let` 同口径），再求 `tail` 的值；`tail` 是值位置。
#[allow(clippy::too_many_arguments)]
fn eval_const_letblock(
    stmts: &[HirStmt],
    tail: &HirExpr,
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    for stmt in stmts {
        match stmt {
            HirStmt::Let {
                local, ty, init, ..
            } => {
                let v = match init {
                    Some(init) => {
                        let expected = (*ty).or(init.ty).unwrap_or(ret_ty);
                        eval_const_expr(init, expected, types, consts, fns, ctx)?
                    }
                    None => GlobalInit::Zero,
                };
                if let Some(frame) = ctx.frames.last_mut() {
                    frame.push((*local, v));
                } else {
                    return Err((fallback, "常量求值缺少局部帧".to_string()));
                }
            }
            other => match eval_const_stmt(other, ret_ty, fallback, types, consts, fns, ctx)? {
                ConstFlow::Normal => {}
                _ => {
                    return Err((
                        fallback,
                        "解构 match 的内部值块在常量求值里不能含控制流语句".to_string(),
                    ))
                }
            },
        }
    }
    let expected = tail.ty.unwrap_or(ret_ty);
    eval_const_expr(tail, expected, types, consts, fns, ctx)
}

/// `if let` 去糖：`match scrutinee { pat => { then }, _ => { else } }`（两臂均为语句块）。
fn const_arms_are_iflet(arms: &[HirArm]) -> bool {
    arms.len() == 2
        && matches!(arms[1].pat, HirArmPat::Wild)
        && arms
            .iter()
            .all(|a| matches!(a.body.kind, HirExprKind::Block(_)))
}

/// GL-11a（2027-01-01）：常量求值里的 `if let` 语句（`HirStmt::Semi(Match)` / `if let _` 的 Block）——
/// 命中臂绑定进当前帧并求值其块，未命中走 `_` else 块；`return`/`break`/`continue` 流正常传给外层。
#[allow(clippy::too_many_arguments)]
fn eval_const_iflet_stmt(
    scrutinee: &HirExpr,
    arms: &[HirArm],
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    let Some(sty) = scrutinee.ty else {
        return Err((scrutinee.span, "常量 if let 的被匹配值缺少类型".to_string()));
    };
    let sv = eval_const_expr(scrutinee, sty, types, consts, fns, ctx)?;
    for arm in arms {
        let Some(binds) = const_pat_match(&arm.pat, &sv, types) else {
            continue;
        };
        let HirExprKind::Block(block) = &arm.body.kind else {
            return Err((arm.body.span, "常量 if let 分支体必须是块".to_string()));
        };
        // 绑定/块内局部进当前帧（外层局部仍可见），块结束截断恢复。
        let pushed_frame = if ctx.frames.is_empty() {
            ctx.frames.push(Vec::new());
            true
        } else {
            false
        };
        let saved = ctx.frames.last().map(|f| f.len()).unwrap_or(0);
        if let Some(frame) = ctx.frames.last_mut() {
            frame.extend(binds);
        }
        // 2027-01-02 GL-04f：`if let`/`while let` 守卫——模式命中后守卫为 false 时走后续
        // `_`/break 臂（与运行期同一语义）；守卫仍可读本 arm 绑定。
        if let Some(guard) = &arm.guard {
            let Some(gty) = guard.ty else {
                if let Some(frame) = ctx.frames.last_mut() {
                    frame.truncate(saved);
                }
                if pushed_frame {
                    ctx.frames.pop();
                }
                return Err((guard.span, "常量 if let 守卫缺少类型".to_string()));
            };
            let gv = match eval_const_expr(guard, gty, types, consts, fns, ctx) {
                Ok(v) => v,
                Err(e) => {
                    if let Some(frame) = ctx.frames.last_mut() {
                        frame.truncate(saved);
                    }
                    if pushed_frame {
                        ctx.frames.pop();
                    }
                    return Err(e);
                }
            };
            if !matches!(gv, GlobalInit::Bool(true)) {
                if let Some(frame) = ctx.frames.last_mut() {
                    frame.truncate(saved);
                }
                if pushed_frame {
                    ctx.frames.pop();
                }
                continue;
            }
        }
        let result = eval_const_stmt_block(block, ret_ty, fallback, types, consts, fns, ctx);
        if let Some(frame) = ctx.frames.last_mut() {
            frame.truncate(saved);
        }
        if pushed_frame {
            ctx.frames.pop();
        }
        return result;
    }
    Err((
        scrutinee.span,
        "常量 if let 没有匹配的模式（checker 应已保证）".to_string(),
    ))
}

/// GL-11a（2027-01-01）：常量语句表达式——`if let` 去糖产物（`Match` 两臂 Block）与 `if let _`（`Block`）
/// 以流敏感方式求值；其余表达式仍按普通常量表达式求值并丢弃结果。
#[allow(clippy::too_many_arguments)]
fn eval_const_semi_expr(
    e: &HirExpr,
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    if let HirExprKind::Block(block) = &e.kind {
        return eval_const_stmt_block(block, ret_ty, fallback, types, consts, fns, ctx);
    }
    // GL-04f（2027-01-02）：语句位的解构 `match`（内部值块）——先求值绑定语句（控制流照常传播），
    // 再求 `tail` 的值并丢弃（守卫/分支内的断言等照常求值）。
    if let HirExprKind::LetBlock { stmts, tail, .. } = &e.kind {
        eval_const_letblock(stmts, tail, ret_ty, fallback, types, consts, fns, ctx)?;
        return Ok(ConstFlow::Normal);
    }
    if let HirExprKind::Match { scrutinee, arms } = &e.kind {
        if const_arms_are_iflet(arms) {
            return eval_const_iflet_stmt(
                scrutinee, arms, ret_ty, fallback, types, consts, fns, ctx,
            );
        }
        // 2027-01-02 GL-11a/GL-04f：块体分支的 `match` 在语句位按流求值（块内 return/break/continue 传播）。
        if arms
            .iter()
            .any(|a| matches!(a.body.kind, HirExprKind::Block(_)))
        {
            return eval_const_match_flow(
                scrutinee,
                arms,
                ret_ty,
                fallback,
                ConstTailMode::Discard,
                types,
                consts,
                fns,
                ctx,
            );
        }
    }
    let Some(t) = e.ty else {
        return Err((e.span, "常量语句缺少类型".to_string()));
    };
    eval_const_expr(e, t, types, consts, fns, ctx)?;
    Ok(ConstFlow::Normal)
}

/// 普通块求值（尾表达式作为函数返回值，`return` 语义）。
fn eval_const_block(
    block: &HirBlock,
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    eval_const_block_impl(
        block,
        ret_ty,
        fallback,
        types,
        consts,
        fns,
        ctx,
        ConstTailMode::Return,
    )
}

fn eval_const_stmt(
    stmt: &HirStmt,
    ret_ty: TyId,
    fallback: l_frontend::Span,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<ConstFlow, (l_frontend::Span, String)> {
    match stmt {
        HirStmt::If {
            cond,
            then,
            otherwise,
        } => {
            let Some(cond_ty) = cond.ty else {
                return Err((cond.span, "if 条件缺少类型".to_string()));
            };
            let c = eval_const_expr(cond, cond_ty, types, consts, fns, ctx)?;
            let GlobalInit::Bool(b) = c else {
                return Err((cond.span, "if 条件必须是 bool 常量".to_string()));
            };
            if b {
                eval_const_block(then, ret_ty, fallback, types, consts, fns, ctx)
            } else if let Some(else_stmt) = otherwise {
                eval_const_stmt(else_stmt, ret_ty, fallback, types, consts, fns, ctx)
            } else {
                Ok(ConstFlow::Normal)
            }
        }
        // GL-11a：`unsafe { }`（域/unsafe 检查由前端完成；常量求值按普通块求值）与
        // `unchecked { }`（块内整数 `+ - *` 按回绕，与运行期 unchecked 语义一致；进入被调
        // `const fn` 时清零 → 被调函数照常检查）。`else { ... }` 在 AST 里是 `if true { ... }`。
        HirStmt::Unsafe { body } => eval_const_block(body, ret_ty, fallback, types, consts, fns, ctx),
        HirStmt::Unchecked { body } => {
            ctx.unchecked += 1;
            let r = eval_const_block(body, ret_ty, fallback, types, consts, fns, ctx);
            ctx.unchecked -= 1;
            r
        }
        HirStmt::Return(expr) => {
            let v = match expr {
                Some(e) => {
                    let expected = e.ty.unwrap_or(ret_ty);
                    eval_const_expr(e, expected, types, consts, fns, ctx)?
                }
                None => GlobalInit::Zero,
            };
            Ok(ConstFlow::Return(v))
        }
        HirStmt::Semi(e) => {
            eval_const_semi_expr(e, ret_ty, fallback, types, consts, fns, ctx)
        }
        HirStmt::Break => Ok(ConstFlow::Break),
        HirStmt::Continue => Ok(ConstFlow::Continue),
        _ => Err((
            fallback,
            "const fn 暂不支持该语句（R12 支持 let/赋值/return/if/while/for/loop/break/continue/assert）"
                .to_string(),
        )),
    }
}

/// GL-11a 主线 R7（2026-12-19）：编译期断言 `assert(cond)`（在 `const`/`static` 初值里求值）。
///
/// 约定：`assert` 在常量上下文接受 1 个 `bool` 条件，或 2 个参数 `assert(cond, "msg")`（消息须为常量
/// `&str`；仅条件为 false 时求值消息，与运行期懒惰求值一致）；条件为真返回占位 `GlobalInit::Zero`
/// （该常量类型是 `()`，不会被读取/发射）；为假返回以「编译期断言失败」开头的错误，
/// 由 `const`/`static` 校验点转成 `E-ASSERT-FAILED`（`const_err_is_assert_failure`）。
fn eval_const_assert(
    args: &[HirExpr],
    span: l_frontend::Span,
    expected: TyId,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    if !matches!(types.data(expected), TyData::Unit) {
        return Err((
            span,
            "编译期 `assert` 只能用作 `const _: () = assert(cond)`（期望类型必须是 `()`）"
                .to_string(),
        ));
    }
    if args.len() != 1 && args.len() != 2 {
        return Err((
            span,
            "编译期 `assert` 只支持 `assert(cond)` 或 `assert(cond, msg)`".to_string(),
        ));
    }
    let bool_ty = args[0].ty.or_else(|| {
        (0..types.len())
            .map(|i| TyId(i as u32))
            .find(|id| matches!(types.data(*id), TyData::Bool))
    });
    let Some(bool_ty) = bool_ty else {
        return Err((args[0].span, "找不到 `bool` 类型".to_string()));
    };
    let cond = eval_const_expr(&args[0], bool_ty, types, consts, fns, ctx)?;
    match cond {
        GlobalInit::Bool(true) => Ok(GlobalInit::Zero),
        GlobalInit::Bool(false) => {
            let detail = if args.len() == 2 {
                let Some(msg_ty) = args[1].ty else {
                    return Err((
                        args[1].span,
                        "编译期断言失败：`assert(条件)` 的条件求值为 false，但消息缺少类型"
                            .to_string(),
                    ));
                };
                match eval_const_expr(&args[1], msg_ty, types, consts, fns, ctx) {
                    Ok(GlobalInit::Str(msg)) => {
                        format!("`assert(条件)` 的条件求值为 false；消息：{msg}")
                    }
                    Ok(_) => "`assert(条件)` 的条件求值为 false，但消息不是常量 `&str`".to_string(),
                    Err((_, why)) => {
                        format!("`assert(条件)` 的条件求值为 false，但消息不是常量 `&str`（{why}）")
                    }
                }
            } else {
                "`assert(条件)` 的条件求值为 false".to_string()
            };
            Err((args[0].span, format!("编译期断言失败：{detail}")))
        }
        _ => Err((args[0].span, "编译期断言的条件必须是 `bool`".to_string())),
    }
}

/// 2027-01-02 GL-11a：常量值相等比较——标量（整数/bool/char/浮点）、`&str`、固定数组、元组与普通 struct（无位域）；
/// 零初始化按类型还原后比较；不支持的形状返回 `None`（调用方显式报不支持的常量类型）。
fn const_assert_values_equal(
    types: &TypeTable,
    ty: TyId,
    a: &GlobalInit,
    b: &GlobalInit,
) -> Option<bool> {
    let a_zero = matches!(a, GlobalInit::Zero);
    let b_zero = matches!(b, GlobalInit::Zero);
    let za = if a_zero {
        Some(const_zero_value(types, ty))
    } else {
        None
    };
    let zb = if b_zero {
        Some(const_zero_value(types, ty))
    } else {
        None
    };
    let a = za.as_ref().unwrap_or(a);
    let b = zb.as_ref().unwrap_or(b);
    match (types.data(ty), a, b) {
        (TyData::Int { bits, .. }, GlobalInit::Int(x), GlobalInit::Int(y)) => {
            let mask = const_int_mask(*bits);
            Some((x & mask) == (y & mask))
        }
        (TyData::Bool, GlobalInit::Bool(x), GlobalInit::Bool(y)) => Some(x == y),
        (TyData::Char, GlobalInit::Char(x), GlobalInit::Char(y)) => Some(x == y),
        (TyData::Float { .. }, GlobalInit::Float(x), GlobalInit::Float(y)) => Some(x == y),
        (TyData::Str, GlobalInit::Str(x), GlobalInit::Str(y)) => Some(x == y),
        (TyData::Ref { inner, .. }, GlobalInit::Str(x), GlobalInit::Str(y))
            if matches!(types.data(*inner), TyData::Str) =>
        {
            Some(x == y)
        }
        (TyData::Array { elem, len }, _, _) => {
            let expand = |v: &GlobalInit| -> Option<Vec<GlobalInit>> {
                match v {
                    GlobalInit::Aggregate(xs) => Some(xs.clone()),
                    GlobalInit::Zero => Some(vec![const_zero_value(types, *elem); *len as usize]),
                    _ => None,
                }
            };
            let xs = expand(a)?;
            let ys = expand(b)?;
            if xs.len() != *len as usize || ys.len() != xs.len() {
                return None;
            }
            let mut equal = true;
            for (x, y) in xs.iter().zip(ys.iter()) {
                if !const_assert_values_equal(types, *elem, x, y)? {
                    equal = false;
                    break;
                }
            }
            Some(equal)
        }
        // 2027-01-02 GL-11a：元组/普通 struct（无位域）递归按字段比较；Zero 按字段展开。
        (TyData::Tuple(items), _, _) => {
            let n = items.len();
            let expand = |v: &GlobalInit| -> Option<Vec<GlobalInit>> {
                match v {
                    GlobalInit::Aggregate(xs) if xs.len() == n => Some(xs.clone()),
                    GlobalInit::Zero => Some(vec![GlobalInit::Zero; n]),
                    _ => None,
                }
            };
            let xs = expand(a)?;
            let ys = expand(b)?;
            for ((item, x), y) in items.iter().zip(xs.iter()).zip(ys.iter()) {
                if !const_assert_values_equal(types, *item, x, y)? {
                    return Some(false);
                }
            }
            Some(true)
        }
        (TyData::Struct(id), _, _) => {
            let def = types.struct_def(*id)?;
            if def.bit_fields.iter().any(|b| b.is_some()) {
                // 2027-01-02 GL-11a R4：位域 struct 常量值已按物理成员打包（const_bitfield_pack），
                // 按物理成员类型递归比较（宽度/掩码/零初始化语义与构造一致）。
                let members = types.struct_physical_members(ty)?;
                let n = members.len();
                let expand = |v: &GlobalInit| -> Option<Vec<GlobalInit>> {
                    match v {
                        GlobalInit::Aggregate(xs) if xs.len() == n => Some(xs.clone()),
                        GlobalInit::Zero => Some(
                            members
                                .iter()
                                .map(|(mty, _)| const_zero_value(types, *mty))
                                .collect(),
                        ),
                        _ => None,
                    }
                };
                let xs = expand(a)?;
                let ys = expand(b)?;
                // 逐物理成员比较（下标一一对应，避免按类型查找造成同类型错位）。
                for i in 0..n {
                    if !const_assert_values_equal(types, members[i].0, &xs[i], &ys[i])? {
                        return Some(false);
                    }
                }
                return Some(true);
            }
            let fields: Vec<TyId> = def.fields.iter().map(|f| f.ty).collect();
            let n = fields.len();
            let expand = |v: &GlobalInit| -> Option<Vec<GlobalInit>> {
                match v {
                    GlobalInit::Aggregate(xs) if xs.len() == n => Some(xs.clone()),
                    GlobalInit::Zero => Some(vec![GlobalInit::Zero; n]),
                    _ => None,
                }
            };
            let xs = expand(a)?;
            let ys = expand(b)?;
            for ((field, x), y) in fields.iter().zip(xs.iter()).zip(ys.iter()) {
                if !const_assert_values_equal(types, *field, x, y)? {
                    return Some(false);
                }
            }
            Some(true)
        }
        // 2027-01-02 GL-11a R4：枚举常量等于——先比标签，再按该变体载荷字段递归比较。
        (TyData::Enum(id), _, _) => {
            let def = types.enum_def(*id)?;
            let expand = |v: &GlobalInit| -> Option<Vec<GlobalInit>> {
                match v {
                    GlobalInit::Aggregate(xs) => Some(xs.clone()),
                    GlobalInit::Zero => {
                        let mut out = vec![GlobalInit::Int(0)];
                        if let Some(v0) = def.variants.first() {
                            for fty in &v0.fields {
                                out.push(const_zero_value(types, *fty));
                            }
                        }
                        Some(out)
                    }
                    _ => None,
                }
            };
            let xs = expand(a)?;
            let ys = expand(b)?;
            let tagx = match xs.first() {
                Some(GlobalInit::Int(x)) => *x,
                _ => return None,
            };
            let tagy = match ys.first() {
                Some(GlobalInit::Int(y)) => *y,
                _ => return None,
            };
            if tagx != tagy {
                return Some(false);
            }
            let variant = def.variants.get(tagx as usize)?;
            if xs.len() != 1 + variant.fields.len() || ys.len() != xs.len() {
                return None;
            }
            for (i, fty) in variant.fields.iter().enumerate() {
                if !const_assert_values_equal(types, *fty, &xs[i + 1], &ys[i + 1])? {
                    return Some(false);
                }
            }
            Some(true)
        }
        _ => None,
    }
}

/// 2027-01-02 GL-11a：常量 `assert_eq`/`assert_ne` 可比较类型——标量/`&str`/固定数组/
/// 元组/普通 struct（无位域）递归；String/切片/Vec/枚举/引用非 str 拒绝。
fn const_assert_type_comparable(types: &TypeTable, ty: TyId, depth: u8) -> bool {
    if depth > 32 {
        return false;
    }
    match types.data(ty) {
        TyData::Int { .. } | TyData::Float { .. } | TyData::Bool | TyData::Char | TyData::Str => {
            true
        }
        TyData::Ref { inner, .. } if matches!(types.data(*inner), TyData::Str) => true,
        TyData::Array { elem, .. } => const_assert_type_comparable(types, *elem, depth + 1),
        TyData::Tuple(items) => items
            .iter()
            .all(|item| const_assert_type_comparable(types, *item, depth + 1)),
        TyData::Struct(id) => {
            let Some(def) = types.struct_def(*id) else {
                return false;
            };
            if def.bit_fields.iter().any(|b| b.is_some()) {
                let Some(members) = types.struct_physical_members(ty) else {
                    return false;
                };
                return members
                    .iter()
                    .all(|(mty, _)| const_assert_type_comparable(types, *mty, depth + 1));
            }
            def.fields
                .iter()
                .all(|f| const_assert_type_comparable(types, f.ty, depth + 1))
        }
        // 2027-01-02 GL-11a R4：枚举可按标签+载荷字段比较（载荷字段递归须可比较）。
        TyData::Enum(id) => {
            let Some(def) = types.enum_def(*id) else {
                return false;
            };
            def.variants.iter().all(|v| {
                v.fields
                    .iter()
                    .all(|fty| const_assert_type_comparable(types, *fty, depth + 1))
            })
        }
        _ => false,
    }
}

/// 2027-01-02 GL-11a：编译期 `assert_eq`/`assert_ne`（`ne=false` 为 eq）——支持标量
/// （整数/bool/char/浮点）、`&str`、固定数组、元组与普通 struct（无位域）的常量比较；仅失败时求值可选消息
/// （与运行期同语义）；切片/Vec/String 值的常量比较未做（显式报错，不静默）。
fn eval_const_assert_cmp(
    args: &[HirExpr],
    span: l_frontend::Span,
    expected: TyId,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
    ne: bool,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let op = if ne { "assert_ne" } else { "assert_eq" };
    if !matches!(types.data(expected), TyData::Unit) {
        return Err((
            span,
            format!("编译期 `{op}` 只能用作 `const _: () = {op}(a, b)`（期望类型必须是 `()`）"),
        ));
    }
    if args.len() != 2 && args.len() != 3 {
        return Err((
            span,
            format!("编译期 `{op}` 只支持 `{op}(a, b)` 或 `{op}(a, b, msg)`"),
        ));
    }
    let Some(ty) = args[0].ty else {
        return Err((args[0].span, "编译期比较参数缺少类型".to_string()));
    };
    let supported = const_assert_type_comparable(types, ty, 0);
    if !supported {
        return Err((
            args[0].span,
            format!(
                "编译期 `{op}` 暂不支持该类型（仅标量/`&str`/固定数组/元组/普通 struct（无位域）及其嵌套）；切片/Vec/String/枚举常量比较未做"
            ),
        ));
    }
    let a = eval_const_expr(&args[0], ty, types, consts, fns, ctx)?;
    let b = eval_const_expr(&args[1], ty, types, consts, fns, ctx)?;
    let Some(eq) = const_assert_values_equal(types, ty, &a, &b) else {
        return Err((
            args[0].span,
            format!(
                "编译期 `{op}` 的参数不是可比较的常量（支持标量/&str/固定数组/元组/普通 struct（无位域））"
            ),
        ));
    };
    let pass = if ne { !eq } else { eq };
    if pass {
        return Ok(GlobalInit::Zero);
    }
    let mut suffix = String::new();
    if args.len() == 3 {
        match args[2].ty {
            Some(msg_ty) => match eval_const_expr(&args[2], msg_ty, types, consts, fns, ctx) {
                Ok(GlobalInit::Str(msg)) => suffix = format!("；消息：{msg}"),
                Ok(_) => suffix = "；消息不是常量 `&str`".to_string(),
                Err((_, why)) => {
                    suffix = format!("；消息不是常量 `&str`（{why}）");
                }
            },
            None => suffix = "；消息缺少类型".to_string(),
        }
    }
    let detail = if ne {
        "`assert_ne` 失败：两值相等"
    } else {
        "`assert_eq` 失败：两值不相等"
    };
    Err((span, format!("编译期断言失败：{detail}{suffix}")))
}

/// GL-11a 主线 R8（2026-12-19）：布局内建的值（BI-12/13/14；06 §3.3.6）。
///
/// 唯一来源：`l_types::TypeTable::layout_of`（size/align）与 `field_by_name`（offset）。
/// `Format` 没有布局（`layout_of` 会 panic）→ 这里显式拒绝；`offset_of` 支持结构体字段路径（`outer.inner.x`）。
fn const_layout_value(
    kind: l_frontend::ast::LayoutKind,
    target: TyId,
    field: &Option<String>,
    types: &TypeTable,
) -> Result<u64, String> {
    use l_frontend::ast::LayoutKind as K;
    match kind {
        K::SizeOf | K::AlignOf => {
            if matches!(types.data(target), TyData::Format) {
                return Err("`Format` 没有布局，不能用于 `size_of`/`align_of`".to_string());
            }
            let lay = types.layout_of(target);
            Ok(if matches!(kind, K::SizeOf) {
                lay.size
            } else {
                lay.align
            })
        }
        K::OffsetOf => {
            let Some(fname) = field.as_deref() else {
                return Err("`offset_of` 缺少字段名".to_string());
            };
            if !matches!(
                types.data(target),
                TyData::Struct(_) | TyData::Tuple(_) | TyData::Array { .. }
            ) {
                return Err("`offset_of` 的第一个参数必须是结构体、元组或固定数组类型".to_string());
            }
            // 2027-01-01 GL-11a：嵌套字段路径 `outer.inner.x` 逐段累加；首参扩到元组（直接元组用数字下标；
            // 结构体内元组字段 `W.t.1` 同源）；2027-01-02 再扩到固定数组。
            let direct = !fname.contains('.');
            let mut cur = target;
            let mut total = 0u64;
            for seg in fname.split('.') {
                let cur_is_tuple = matches!(types.data(cur), TyData::Tuple(_));
                let cur_is_array = matches!(types.data(cur), TyData::Array { .. });
                if !matches!(
                    types.data(cur),
                    TyData::Struct(_) | TyData::Tuple(_) | TyData::Array { .. }
                ) {
                    return Err(format!(
                        "`offset_of` 字段路径 `{fname}` 的 `.{}` 基类型不是结构体/元组/固定数组（字段链才可求偏移）",
                        seg
                    ));
                }
                // OQ-U-05：位域没有独立字节偏移 → 显式拒绝（`size_of`/`align_of` 仍可反映布局）。
                if types.bit_field_named(cur, seg).is_some() {
                    return Err(format!(
                        "位域 `{seg}` 没有独立字节偏移，不能用于 `offset_of`"
                    ));
                }
                match types.offset_field_by_name(cur, seg) {
                    Some((_, off, next)) => {
                        total += off;
                        cur = next;
                    }
                    None => {
                        if cur_is_tuple {
                            let n = match types.data(cur) {
                                TyData::Tuple(items) => items.len(),
                                _ => 0,
                            };
                            return Err(format!(
                                "元组没有字段 `{seg}`（`offset_of`；数字下标须小于 {n}）"
                            ));
                        }
                        if cur_is_array {
                            let n = match types.data(cur) {
                                TyData::Array { len, .. } => *len,
                                _ => 0,
                            };
                            return Err(format!(
                                "数组没有下标 `{seg}`（`offset_of`；下标须小于 {n}）"
                            ));
                        }
                        return Err(if direct {
                            format!("结构体没有字段 `{seg}`（`offset_of`）")
                        } else {
                            format!("结构体没有字段 `{seg}`（`offset_of` 路径 `{fname}`）")
                        });
                    }
                }
            }
            Ok(total)
        }
    }
}

/// R7：求值失败是否来自编译期断言（而不是“初值不是常量”）。
fn const_err_is_assert_failure(reason: &str) -> bool {
    reason.starts_with("编译期断言失败")
}

/// R7：把 `eval_const_assert` 的原因拼成用户消息（去掉内部前缀，统一加“`const X` 的编译期断言失败：…”）。
fn const_assert_message(owner: &str, reason: &str) -> String {
    format!(
        "{owner} 的编译期断言失败：{}",
        reason.strip_prefix("编译期断言失败：").unwrap_or(reason)
    )
}

/// GL-11a 主线 R6（2026-12-19）：枚举值初值。
///
/// `args = None` 用于 unit 变体（`HirExprKind::PreludeVariant`/`Variant`）；
/// `Some(args)` 用于带载荷变体（`Call` + `HirCallee::*Variant`）。
/// 统一表示：`GlobalInit::Aggregate([Int(tag), payload 字段…])`（tag 固定 u32；
/// 与读取/代码生成约定一致：field 0 = tag，其后是 payload 字段）。
// 与 `eval_const_expr` 同参（types/consts/stack 求值环境）+ 变体位置/期望类型/源位置；
// 拆结构体只会让调用点更啰嗦（项目内 emit/verify/dap 有同类 allow）。
#[allow(clippy::too_many_arguments)]
fn eval_const_enum_variant(
    enum_ty: TyId,
    index: u32,
    args: Option<&[HirExpr]>,
    span: l_frontend::Span,
    expected: TyId,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let Some(enum_id) = (match types.data(enum_ty) {
        TyData::Enum(id) => Some(*id),
        _ => None,
    }) else {
        return Err((span, "枚举初值需要枚举类型".to_string()));
    };
    // 期望类型必须就是该枚举（checker 已保证；这里显式拒绝不一致，防静默错值）。
    let expected_enum = match types.data(expected) {
        TyData::Enum(id) => Some(*id),
        _ => None,
    };
    if expected_enum != Some(enum_id) {
        return Err((span, "枚举初值的类型与环境不一致".to_string()));
    }
    let Some(def) = types.enum_def(enum_id) else {
        return Err((span, "未知的枚举类型".to_string()));
    };
    let Some(variant) = def.variants.get(index as usize) else {
        return Err((span, "未知的枚举变体".to_string()));
    };
    let field_tys: Vec<TyId> = variant.fields.clone();
    let args: &[HirExpr] = args.unwrap_or(&[]);
    if args.len() != field_tys.len() {
        return Err((span, "枚举变体的字段数不一致".to_string()));
    }
    let mut items = Vec::with_capacity(1 + field_tys.len());
    items.push(GlobalInit::Int(index as u64));
    for (arg, field_ty) in args.iter().zip(field_tys.iter()) {
        items.push(eval_const_expr(arg, *field_ty, types, consts, fns, ctx)?);
    }
    // B2-R22：枚举载荷区的全局初值按字节数组落盘（`init_const_bytes`），无法编码 `&str` 胖指针 →
    // 显式拒绝（不给静默错值）；`&str` 可放结构体/数组/`static`（直接 `{ ptr, len }`）。
    if items.iter().any(const_init_has_str) {
        return Err((
            span,
            "枚举载荷里的字符串初值暂不支持（可放进结构体/数组/`static`）".to_string(),
        ));
    }
    // B3-R12：函数指针常量值现在可求值（`FnRef`/别名链/`const fn` 返回），但枚举载荷按字节数组落盘
    // （`init_const_bytes`）编码不了函数指针重定位 → 显式拒绝（与字符串/指针载荷同一边界；放结构体/数组/`static`）。
    if items.iter().any(const_init_has_fn_ptr) {
        return Err((
            span,
            "枚举载荷里的函数指针初值暂不支持（可放进结构体/数组/`static`）".to_string(),
        ));
    }
    Ok(GlobalInit::Aggregate(items))
}

/// GL-11a 主线 R1/R3：整数位宽掩码（共享实现在 `l_types::const_eval`）。
fn const_int_mask(bits: u16) -> u64 {
    l_types::const_eval::int_mask(bits)
}

/// GL-11a 主线 R1/R3：把位宽内的补码按有符号解释（符号扩展；共享实现）。
fn const_int_sext(v: u64, bits: u16) -> i64 {
    l_types::const_eval::int_sext(v, bits)
}

fn const_int_value(v: &GlobalInit) -> Option<u64> {
    match v {
        GlobalInit::Int(x) => Some(*x),
        _ => None,
    }
}

/// GL-11a 主线 R20（2026-12-19）：某类型的「零值」常量表示（用于从全零数组/零聚合里取元素）。
///
/// `GlobalInit::Zero` 只在整值初始化（`zeroinitializer`）里有上下文；一旦取出元素参与常量算术/
/// 比较（`z[3] + 1`、`for x in [0; N]`），标量元素必须还原成对应种类的零值（`Int(0)`/`Bool(false)`/
/// `Char('\\0')`/`Float(0.0)`），否则 `const_int_value` 认不出来会报「操作数不是整数常量」。
fn const_zero_value(types: &TypeTable, ty: TyId) -> GlobalInit {
    match types.data(ty) {
        TyData::Int { .. } => GlobalInit::Int(0),
        TyData::Bool => GlobalInit::Bool(false),
        TyData::Char => GlobalInit::Char('\0'),
        TyData::Float { .. } => GlobalInit::Float(0.0),
        // 聚合/指针/原子/枚举/结构体：零值仍用 `Zero`（整值零初始化），需要元素时再递归展开。
        _ => GlobalInit::Zero,
    }
}

/// OQ-U-05（GL-11a 2027-01-01）：把位域结构体的**逻辑字段常量值**打包为物理成员聚合
/// （普通字段原样 + 每个位域存储单元一个整型：同单元连续位域按 LSB 位序 OR 合并，宽度掩码截断）。
/// 与运行期 `lower_bitfield_ctor`/`bitfield_contribution` 语义一致；非位域结构体/坏定义返回 `None`。
fn const_bitfield_pack(types: &TypeTable, ty: TyId, values: &[GlobalInit]) -> Option<GlobalInit> {
    let TyData::Struct(id) = types.data(ty) else {
        return None;
    };
    let def = types.struct_def(*id)?;
    if def.fields.len() != values.len() || !def.bit_fields.iter().any(|b| b.is_some()) {
        return None;
    }
    let mut items: Vec<GlobalInit> = Vec::new();
    let mut i = 0usize;
    while i < def.fields.len() {
        if let Some(pos) = def.bit_fields.get(i).copied().flatten() {
            let unit_mask = if pos.unit_bits >= 64 {
                u64::MAX
            } else {
                (1u64 << pos.unit_bits) - 1
            };
            let mut acc = 0u64;
            let mut j = i;
            while j < def.fields.len() {
                let Some(p) = def.bit_fields.get(j).copied().flatten() else {
                    break;
                };
                if p.unit_offset != pos.unit_offset {
                    break;
                }
                let raw = const_int_value(&values[j]).unwrap_or(0);
                let fmask = if p.width >= 64 {
                    u64::MAX
                } else {
                    (1u64 << p.width) - 1
                };
                acc |= ((raw & fmask) << p.bit_offset) & unit_mask;
                j += 1;
            }
            items.push(GlobalInit::Int(acc & unit_mask));
            i = j;
        } else {
            items.push(values[i].clone());
            i += 1;
        }
    }
    Some(GlobalInit::Aggregate(items))
}

/// GL-11a 主线 R1：整数比较（`==`/`!=` 按位宽截断；`<` 等按有符号/无符号）。
fn const_int_compare(op: l_frontend::ast::BinOp, a: u64, b: u64, bits: u16, signed: bool) -> bool {
    use l_frontend::ast::BinOp as B;
    let mask = const_int_mask(bits);
    let (ua, ub) = (a & mask, b & mask);
    match op {
        B::Eq => ua == ub,
        B::Ne => ua != ub,
        B::Lt | B::Le | B::Gt | B::Ge => {
            let ord = if signed {
                const_int_sext(ua, bits).cmp(&const_int_sext(ub, bits))
            } else {
                ua.cmp(&ub)
            };
            match op {
                B::Lt => ord.is_lt(),
                B::Le => ord.is_le(),
                B::Gt => ord.is_gt(),
                _ => ord.is_ge(),
            }
        }
        _ => false,
    }
}

/// GL-11a 主线 R1/R3：整数二元运算的编译期求值（共享实现在 `l_types::const_eval`；
/// l-mir 常量求值器与 l-hir 数组长度解析共用同一语义，避免两套实现漂移）。
fn const_int_binop(
    op: l_frontend::ast::BinOp,
    a: u64,
    b: u64,
    bits: u16,
    signed: bool,
) -> Result<u64, String> {
    use l_frontend::ast::BinOp as B;
    use l_types::const_eval::IntOp as I;
    let iop = match op {
        B::Add => I::Add,
        B::Sub => I::Sub,
        B::Mul => I::Mul,
        B::Div => I::Div,
        B::Rem => I::Rem,
        B::BitAnd => I::BitAnd,
        B::BitOr => I::BitOr,
        B::BitXor => I::BitXor,
        B::Shl => I::Shl,
        B::Shr => I::Shr,
        _ => return Err("暂不支持的常量二元运算".to_string()),
    };
    l_types::const_eval::int_binop(iop, a, b, bits, signed)
}

/// GL-11a 主线 R1/R2：常量一元运算。`!` 仅 bool；`-` 对整数按位宽回绕（匹配运行期 `sub 0, x`）、
/// 对浮点用 `fneg` 语义（R2；f32 先规整到 f32）。
#[allow(clippy::too_many_arguments)]
fn eval_const_unary(
    op: UnOp,
    inner: &HirExpr,
    expr: &HirExpr,
    expected: TyId,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let inner_ty = inner.ty.unwrap_or(expected);
    match op {
        UnOp::Not => {
            let v = eval_const_expr(inner, inner_ty, types, consts, fns, ctx)?;
            match v {
                GlobalInit::Bool(b) => Ok(GlobalInit::Bool(!b)),
                _ => Err((expr.span, "`!` 只能作用于布尔常量".to_string())),
            }
        }
        UnOp::Neg => match types.data(inner_ty) {
            TyData::Int { bits, .. } => {
                let v = eval_const_expr(inner, inner_ty, types, consts, fns, ctx)?;
                let Some(a) = const_int_value(&v) else {
                    return Err((expr.span, "`-` 的操作数不是整数常量".to_string()));
                };
                Ok(GlobalInit::Int(
                    0u64.wrapping_sub(a) & const_int_mask(*bits),
                ))
            }
            TyData::Float { bits } => {
                let v = eval_const_expr(inner, inner_ty, types, consts, fns, ctx)?;
                let Some(x) = const_float_value(&v) else {
                    return Err((expr.span, "`-` 的操作数不是浮点常量".to_string()));
                };
                Ok(GlobalInit::Float(-const_float_round(x, *bits)))
            }
            _ => Err((expr.span, "`-` 只能作用于数值常量".to_string())),
        },
        _ => Err((expr.span, "暂不支持该一元运算常量表达式".to_string())),
    }
}

/// GL-11a 主线 R1/R2：常量二元运算分派（整数算术/位/移位/比较、bool 短路逻辑与相等、char 比较、浮点算术/比较）。
#[allow(clippy::too_many_arguments)]
fn eval_const_binary(
    op: l_frontend::ast::BinOp,
    lhs: &HirExpr,
    rhs: &HirExpr,
    expr: &HirExpr,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    use l_frontend::ast::BinOp as B;
    let Some(result_ty) = expr.ty else {
        return Err((expr.span, "常量表达式缺少结果类型".to_string()));
    };

    // 逻辑运算：短路（右侧除法/溢出不应被求值，和运行期一致）。
    if matches!(op, B::And | B::Or) {
        let lhs_ty = lhs.ty.unwrap_or(result_ty);
        let rhs_ty = rhs.ty.unwrap_or(result_ty);
        let l = eval_const_expr(lhs, lhs_ty, types, consts, fns, ctx)?;
        let GlobalInit::Bool(lb) = l else {
            return Err((expr.span, "`&&`/`||` 只能作用于布尔常量".to_string()));
        };
        if matches!(op, B::And) && !lb {
            return Ok(GlobalInit::Bool(false));
        }
        if matches!(op, B::Or) && lb {
            return Ok(GlobalInit::Bool(true));
        }
        let r = eval_const_expr(rhs, rhs_ty, types, consts, fns, ctx)?;
        return match r {
            GlobalInit::Bool(rb) => Ok(GlobalInit::Bool(rb)),
            _ => Err((expr.span, "`&&`/`||` 只能作用于布尔常量".to_string())),
        };
    }

    let lty = lhs
        .ty
        .ok_or_else(|| (expr.span, "常量表达式缺少左侧类型".to_string()))?;
    let rty = rhs
        .ty
        .ok_or_else(|| (expr.span, "常量表达式缺少右侧类型".to_string()))?;

    // 比较：结果 bool；按操作数类型分派（整数/bool/char/浮点）。
    if matches!(op, B::Eq | B::Ne | B::Lt | B::Le | B::Gt | B::Ge) {
        let l = eval_const_expr(lhs, lty, types, consts, fns, ctx)?;
        let r = eval_const_expr(rhs, rty, types, consts, fns, ctx)?;
        return eval_const_compare(op, lty, rty, &l, &r, expr.span, types);
    }

    match types.data(lty) {
        TyData::Int { bits, signed } => {
            if !matches!(types.data(rty), TyData::Int { bits: b2, .. } if b2 == bits) {
                return Err((expr.span, "常量算术/位运算两侧整数类型不一致".to_string()));
            }
            let l = eval_const_expr(lhs, lty, types, consts, fns, ctx)?;
            let r = eval_const_expr(rhs, rty, types, consts, fns, ctx)?;
            let (Some(a), Some(b)) = (const_int_value(&l), const_int_value(&r)) else {
                return Err((expr.span, "常量算术/位运算的操作数不是整数常量".to_string()));
            };
            // GL-11a：`unchecked { }` 内整数 `+ - *` 按回绕（与运行期 `unchecked` 同语义；
            // 其余运算/块外仍走检查语义，溢出是编译错误）。
            let v = if ctx.unchecked > 0 && matches!(op, B::Add | B::Sub | B::Mul) {
                let mask = const_int_mask(*bits);
                let r = match op {
                    B::Add => a.wrapping_add(b),
                    B::Sub => a.wrapping_sub(b),
                    _ => a.wrapping_mul(b),
                };
                r & mask
            } else {
                const_int_binop(op, a, b, *bits, *signed).map_err(|e| (expr.span, e))?
            };
            Ok(GlobalInit::Int(v))
        }
        TyData::Float { bits } => {
            if !matches!(types.data(rty), TyData::Float { bits: b2 } if b2 == bits) {
                return Err((expr.span, "常量算术两侧浮点类型不一致".to_string()));
            }
            let l = eval_const_expr(lhs, lty, types, consts, fns, ctx)?;
            let r = eval_const_expr(rhs, rty, types, consts, fns, ctx)?;
            let (Some(a), Some(b)) = (const_float_value(&l), const_float_value(&r)) else {
                return Err((expr.span, "浮点常量运算的操作数不是浮点常量".to_string()));
            };
            let v = const_float_binop(op, a, b, *bits).map_err(|e| (expr.span, e))?;
            Ok(GlobalInit::Float(v))
        }
        _ => Err((
            expr.span,
            "暂不支持的常量二元运算（R1/R2 仅整数/bool/char/浮点）".to_string(),
        )),
    }
}

/// GL-11a 主线 R1/R2：常量比较求值（整数/bool/char/浮点）。
fn eval_const_compare(
    op: l_frontend::ast::BinOp,
    lty: TyId,
    rty: TyId,
    l: &GlobalInit,
    r: &GlobalInit,
    span: l_frontend::Span,
    types: &TypeTable,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    use l_frontend::ast::BinOp as B;
    match (types.data(lty), types.data(rty)) {
        (TyData::Int { bits, signed }, TyData::Int { bits: rb, .. }) if bits == rb => {
            let (Some(a), Some(b)) = (const_int_value(l), const_int_value(r)) else {
                return Err((span, "整数比较的操作数不是整数常量".to_string()));
            };
            Ok(GlobalInit::Bool(const_int_compare(
                op, a, b, *bits, *signed,
            )))
        }
        (TyData::Bool, TyData::Bool) if matches!(op, B::Eq | B::Ne) => {
            let (GlobalInit::Bool(a), GlobalInit::Bool(b)) = (l, r) else {
                return Err((span, "布尔比较的操作数不是布尔常量".to_string()));
            };
            let eq = a == b;
            Ok(GlobalInit::Bool(if matches!(op, B::Eq) { eq } else { !eq }))
        }
        (TyData::Char, TyData::Char) => {
            let (GlobalInit::Char(a), GlobalInit::Char(b)) = (l, r) else {
                return Err((span, "字符比较的操作数不是字符常量".to_string()));
            };
            let (a, b) = (*a as u32, *b as u32);
            let res = match op {
                B::Eq => a == b,
                B::Ne => a != b,
                B::Lt => a < b,
                B::Le => a <= b,
                B::Gt => a > b,
                B::Ge => a >= b,
                _ => false,
            };
            Ok(GlobalInit::Bool(res))
        }
        (TyData::Float { bits }, TyData::Float { bits: rb }) if bits == rb => {
            let (Some(a), Some(b)) = (const_float_value(l), const_float_value(r)) else {
                return Err((span, "浮点比较的操作数不是浮点常量".to_string()));
            };
            Ok(GlobalInit::Bool(const_float_compare(op, a, b, *bits)))
        }
        // 2027-01-01 GL-11a：枚举常量 `==`/`!=`（无载荷/标量载荷；tag + 该变体字段逐项比较）。
        (TyData::Enum(_), TyData::Enum(_)) if lty == rty => {
            if !matches!(op, B::Eq | B::Ne) {
                return Err((span, "枚举只支持 `==`/`!=` 常量比较".to_string()));
            }
            let eq = const_enum_eq(types, lty, l, r);
            Ok(GlobalInit::Bool(if matches!(op, B::Eq) { eq } else { !eq }))
        }
        _ => Err((
            span,
            "暂不支持的常量比较（R1/R2 仅整数/bool/char/浮点）".to_string(),
        )),
    }
}

/// 2027-01-01 GL-11a：枚举常量相等（无载荷/标量载荷；tag + 该变体字段逐项比较）。
/// `GlobalInit::Zero` 视为 tag 0 + 零载荷；缺省字段按字段类型零值补齐。
fn const_enum_eq(types: &TypeTable, ty: TyId, l: &GlobalInit, r: &GlobalInit) -> bool {
    let TyData::Enum(id) = types.data(ty) else {
        return false;
    };
    let Some(def) = types.enum_def(*id) else {
        return false;
    };
    let parts = |v: &GlobalInit| -> (usize, Vec<GlobalInit>) {
        match v {
            GlobalInit::Aggregate(items) if !items.is_empty() => {
                let tag = const_int_value(&items[0]).unwrap_or(0) as usize;
                (tag, items[1..].to_vec())
            }
            _ => (0, Vec::new()),
        }
    };
    let (lt, lf) = parts(l);
    let (rt, rf) = parts(r);
    if lt != rt {
        return false;
    }
    let Some(variant) = def.variants.get(lt) else {
        return false;
    };
    for (fi, fty) in variant.fields.iter().enumerate() {
        let lv = lf.get(fi).cloned().unwrap_or(GlobalInit::Zero);
        let rv = rf.get(fi).cloned().unwrap_or(GlobalInit::Zero);
        let lv = if matches!(lv, GlobalInit::Zero) {
            const_zero_value(types, *fty)
        } else {
            lv
        };
        let rv = if matches!(rv, GlobalInit::Zero) {
            const_zero_value(types, *fty)
        } else {
            rv
        };
        let eq = match types.data(*fty) {
            TyData::Int { bits, .. } => {
                let mask = const_int_mask(*bits);
                const_int_value(&lv).map(|x| x & mask) == const_int_value(&rv).map(|x| x & mask)
            }
            TyData::Bool => {
                matches!((&lv, &rv), (GlobalInit::Bool(a), GlobalInit::Bool(b)) if a == b)
            }
            TyData::Char => {
                matches!((&lv, &rv), (GlobalInit::Char(a), GlobalInit::Char(b)) if a == b)
            }
            _ => false,
        };
        if !eq {
            return false;
        }
    }
    true
}

/// GL-11a 主线 R2：取浮点常量值（`Zero` 视作 0.0，兼容 `0` 落位到浮点期望类型的路径）。
fn const_float_value(v: &GlobalInit) -> Option<f64> {
    match v {
        GlobalInit::Float(f) => Some(*f),
        GlobalInit::Zero => Some(0.0),
        _ => None,
    }
}

/// GL-11a 主线 R2：按类型位宽把 f64 规整到 f32（32 位）或保留 f64（64 位）。
fn const_float_round(v: f64, bits: u16) -> f64 {
    // 2027-01-01 GL-11a：浮点常量语义集中在 l_types::const_eval，长度/const 泛型实参与 l-mir 共用。
    l_types::const_eval::float_round(v, bits)
}

/// GL-11a 主线 R2：浮点二元运算（`+ - * / %`），按 f32/f64 精度与运行期 `fadd/fsub/fmul/fdiv/frem` 一致。
/// IEEE 语义：除零/NaN/inf 不报错（与整数不同）；结果仍是常量。
fn const_float_binop(op: l_frontend::ast::BinOp, a: f64, b: f64, bits: u16) -> Result<f64, String> {
    use l_frontend::ast::BinOp as B;
    use l_types::const_eval::FloatOp as F;
    let fop = match op {
        B::Add => F::Add,
        B::Sub => F::Sub,
        B::Mul => F::Mul,
        B::Div => F::Div,
        B::Rem => F::Rem,
        _ => return Err("暂不支持的浮点常量二元运算".to_string()),
    };
    l_types::const_eval::float_binop(fop, a, b, bits)
}

/// GL-11a 主线 R2：浮点比较（与运行期 `fcmp` 谓词一致：`==`→oeq、`!=`→une、`<`→olt 等；NaN 语义同 IEEE）。
fn const_float_compare(op: l_frontend::ast::BinOp, a: f64, b: f64, bits: u16) -> bool {
    use l_frontend::ast::BinOp as B;
    use l_types::const_eval::CompareOp as C;
    let cop = match op {
        B::Eq => C::Eq,
        B::Ne => C::Ne,
        B::Lt => C::Lt,
        B::Le => C::Le,
        B::Gt => C::Gt,
        B::Ge => C::Ge,
        _ => return false,
    };
    l_types::const_eval::float_compare(cop, a, b, bits)
}

/// GL-11a 主线 R2：浮点→整数常量转换（截断向零）。
/// NaN/无穷/越界在运行期 `fptosi/fptoui` 是 UB——**不在编译期给确定值**，直接报错（不静默错值）。
fn const_float_to_int(x: f64, bits: u16, signed: bool) -> Result<u64, String> {
    l_types::const_eval::float_to_int(x, bits, signed)
}

/// GL-11a 主线 R2：常量 `as` 转换（与运行期 `Rvalue::Cast` 白名单/语义一致）。
/// 支持：int↔int、int→float、float↔float、float→int、bool/char→int、整数 0→指针（零初始化）；
/// 非零指针常量与指针/引用常量本身未支持，报 `E-UNSUPPORTED`。
fn eval_const_cast(
    inner: &HirExpr,
    target: TyId,
    expr: &HirExpr,
    types: &TypeTable,
    consts: &[HirConst],
    fns: &[HirFn],
    ctx: &mut ConstEvalCtx,
) -> Result<GlobalInit, (l_frontend::Span, String)> {
    let from_ty = inner
        .ty
        .ok_or_else(|| (expr.span, "常量转换缺少源类型".to_string()))?;
    let v = eval_const_expr(inner, from_ty, types, consts, fns, ctx)?;
    match (types.data(from_ty), types.data(target)) {
        (TyData::Int { bits, signed }, TyData::Int { bits: to_bits, .. }) => {
            let Some(raw) = const_int_value(&v) else {
                return Err((
                    expr.span,
                    "整数→整数常量转换的操作数不是整数常量".to_string(),
                ));
            };
            let ext: u64 = if *signed {
                const_int_sext(raw, *bits) as u64
            } else {
                raw & const_int_mask(*bits)
            };
            Ok(GlobalInit::Int(ext & const_int_mask(*to_bits)))
        }
        (TyData::Int { bits, signed }, TyData::Float { bits: to_bits }) => {
            let Some(raw) = const_int_value(&v) else {
                return Err((
                    expr.span,
                    "整数→浮点常量转换的操作数不是整数常量".to_string(),
                ));
            };
            // 2027-01-01 GL-11a：与长度/const 泛型实参共用 int→float 常量语义（f32 直接一次舍入）。
            Ok(GlobalInit::Float(l_types::const_eval::int_to_float(
                raw, *bits, *signed, *to_bits,
            )))
        }
        (TyData::Float { bits: from_bits }, TyData::Float { bits: to_bits }) => {
            let Some(raw) = const_float_value(&v) else {
                return Err((
                    expr.span,
                    "浮点→浮点常量转换的操作数不是浮点常量".to_string(),
                ));
            };
            let x = const_float_round(raw, *from_bits);
            Ok(GlobalInit::Float(const_float_round(x, *to_bits)))
        }
        (TyData::Float { bits: from_bits }, TyData::Int { bits: to_bits, signed }) => {
            let Some(raw) = const_float_value(&v) else {
                return Err((
                    expr.span,
                    "浮点→整数常量转换的操作数不是浮点常量".to_string(),
                ));
            };
            let x = const_float_round(raw, *from_bits);
            let out = const_float_to_int(x, *to_bits, *signed).map_err(|e| (expr.span, e))?;
            Ok(GlobalInit::Int(out))
        }
        (TyData::Bool, TyData::Int { bits: to_bits, .. }) => {
            let GlobalInit::Bool(b) = v else {
                return Err((
                    expr.span,
                    "布尔→整数常量转换的操作数不是布尔常量".to_string(),
                ));
            };
            let one = if b { 1u64 } else { 0u64 };
            Ok(GlobalInit::Int(one & const_int_mask(*to_bits)))
        }
        (TyData::Char, TyData::Int { bits: to_bits, .. }) => {
            let GlobalInit::Char(c) = v else {
                return Err((
                    expr.span,
                    "字符→整数常量转换的操作数不是字符常量".to_string(),
                ));
            };
            Ok(GlobalInit::Int((c as u32 as u64) & const_int_mask(*to_bits)))
        }
        // 2027-01-01 GL-04f：`整数 as char` 常量转换——与运行期一致，非法标量值编译期报错。
        (TyData::Int { bits, signed }, TyData::Char) => {
            let Some(raw) = const_int_value(&v) else {
                return Err((
                    expr.span,
                    "整数→char 常量转换的操作数不是整数常量".to_string(),
                ));
            };
            let ext: i128 = if *signed {
                const_int_sext(raw, *bits) as i128
            } else {
                (raw & const_int_mask(*bits)) as i128
            };
            let ch = u32::try_from(ext)
                .ok()
                .and_then(char::from_u32)
                .ok_or_else(|| {
                    (
                        expr.span,
                        format!(
                            "整数→char 常量转换：{ext} 不是合法 Unicode 标量值（需在 0..=0x10FFFF 且不含代理区 0xD800..=0xDFFF）"
                        ),
                    )
                })?;
            Ok(GlobalInit::Char(ch))
        }
        (TyData::Int { .. }, TyData::Ptr { .. }) => {
            let Some(raw) = const_int_value(&v) else {
                return Err((
                    expr.span,
                    "整数→指针常量转换的操作数不是整数常量".to_string(),
                ));
            };
            if raw == 0 {
                Ok(GlobalInit::Zero)
            } else {
                Err((
                    expr.span,
                    "常量转换：非零整数→指针暂不支持（指针常量未支持）".to_string(),
                ))
            }
        }
        (TyData::Ptr { .. } | TyData::Ref { .. }, _)
        | (_, TyData::Ptr { .. } | TyData::Ref { .. }) => Err((
            expr.span,
            "常量转换：指针/引用常量暂不支持".to_string(),
        )),
        _ => Err((
            expr.span,
            "暂不支持的常量类型转换（R2 支持 int↔int/int→float/float↔float/float→int/int→char/bool|char→int/0→指针）"
                .to_string(),
        )),
    }
}

/// 是否“全零值”（用于把 `[0; N]`、`[false; N]`、`[0.0; N]`、全零嵌套数组压成 `zeroinitializer`）。
/// B2-R22：全局初值里是否含字符串（递归；用于枚举载荷拒绝与 `Mir.strings` 登记）。
fn const_init_has_str(v: &GlobalInit) -> bool {
    match v {
        GlobalInit::Str(_) => true,
        GlobalInit::Aggregate(items) => items.iter().any(const_init_has_str),
        _ => false,
    }
}

/// B3-R12：初值里是否含函数指针重定位（枚举载荷编码不了 → 拒绝；与 `const_init_has_str` 同一边界）。
fn const_init_has_fn_ptr(v: &GlobalInit) -> bool {
    match v {
        GlobalInit::FnPtr { .. } => true,
        GlobalInit::Aggregate(items) => items.iter().any(const_init_has_fn_ptr),
        _ => false,
    }
}

/// B2-R22：把静态全局初值里的字符串字节按首次出现登记进 `Mir.strings`（去重；`Rvalue::StrLit` 共用同一字节表）。
fn intern_global_strings(init: &mut GlobalInit, strings: &mut Vec<String>) {
    match init {
        GlobalInit::Str(s) => {
            if !strings.iter().any(|x| x == s) {
                strings.push(s.clone());
            }
        }
        GlobalInit::Aggregate(items) => {
            for it in items {
                intern_global_strings(it, strings);
            }
        }
        _ => {}
    }
}

fn const_init_is_zero(v: &GlobalInit) -> bool {
    match v {
        GlobalInit::Zero => true,
        GlobalInit::Int(0) => true,
        GlobalInit::Bool(false) => true,
        GlobalInit::Char('\0') => true,
        GlobalInit::Float(f) => *f == 0.0,
        GlobalInit::Aggregate(items) => items.iter().all(const_init_is_zero),
        _ => false,
    }
}

/// 块在构造期间的形态：终结符是可选的，收尾时补全。
struct BlockDraft {
    stmts: Vec<Statement>,
    /// 与 `stmts` 一一对应的源码位置（语句级行表用）
    spans: Vec<l_frontend::Span>,
    term: Option<Terminator>,
}

/// GAP-03 新批 R9：字段级初始化集合（已初始化字段路径的规范化极大集合）。
type InitFieldSet = std::collections::HashSet<Vec<String>>;
/// R9：分支/循环前的字段级初始化快照。
type InitFieldsSnap = Vec<InitFieldSet>;
/// R9：`if` 落空分支的（整根, 字段集合）引用对。
type InitBranchSnap<'a> = (&'a Vec<bool>, &'a Vec<InitFieldSet>);

struct FnBuilder<'a> {
    types: &'a TypeTable,
    name: String,
    ret: TyId,
    span: l_frontend::Span,

    locals: Vec<Local>,
    local_map: Vec<Option<LocalId>>,
    /// 2027-01-01 GL-11c：lower 内部合成的 HIR 局部（`for ... in hashmap` 的快照 temp；id=`u32::MAX-1`）。
    /// `lookup` 优先查本表，避免与真实 HIR 局部（连续编号）冲突或为保留 id 扩容 `local_map`。
    synthetic_locals: std::collections::HashMap<u32, LocalId>,
    params: Vec<LocalId>,

    blocks: Vec<BlockDraft>,
    current: Option<usize>,
    /// 2027-01-02 GL-11a：`current` 是“无前驱的 join”（全分支发散）→ 后续语句不可达；
    /// 保留 join 做既有作用域清理，但后续语句不得再创建局部/发射 StorageLive。
    current_dead: bool,

    /// (continue 目标, break 目标, 进入循环体前的 scope 栈深度)
    loops: Vec<(BlockId, BlockId, usize)>,
    /// 词法块栈：每项是块开始时的 `locals.len()`。
    scopes: Vec<usize>,

    /// B9-R11：持久借用记录（借用根, 持有者局部）与 NLL 近似活跃性（最后文本使用位置/循环内使用）；
    /// 用于「无关根实参」放行判定——持有者死亡（文本最后使用早于调用且不在循环内）→ 其借用不计。
    borrow_persistent: Vec<(u32, u32, bool)>,
    borrow_last_use: std::collections::HashMap<u32, usize>,
    borrow_loop_used: HashSet<u32>,
    /// 扫描遇到未支持表达式（match/closure/asm 等）→ 禁用无关根放行（保守回退 R9/R10 规则）。
    borrow_scan_disabled: bool,
    /// B9-R11：Vec 接收者仍用 R10 上界（全部借用根计数，不做持有者活跃性；避免 &mut Vec 别名/嵌套容器
    /// 下漏计 → VX1/VX2/VX5/Z11 等保持拒）；`borrow_all_scan_disabled` 对应其未支持表达式回退。
    /// B9-R16：逃逸持有者集合（Vec/数组统一：逃逸/被借/移动/传参/赋值的持有者借用恒视为活跃）。
    borrow_escaped: HashSet<u32>,
    borrow_all_scan_disabled: bool,

    /// 专用返回槽：返回值先落进来，再 `StorageDead` 其它局部，最后 `Return`。
    /// 这样 `return x` 不会因为 `x` 被提前释放而违反"用之前必须 live"。
    ret_slot: Option<LocalId>,

    /// GL-04a：已经被显式 drop/free 或 move 出去的局部（作用域结束不再自动 Drop）。
    /// GL-11a 主线 R14（2026-12-19，GAP-03/GL-04a 字段级 move）：已 move/drop 的位置。
    /// 键 = (局部根, 字段路径)；空路径表示整个局部被移走。非 Field 投影（下标/解引用）
    /// 退化为根（保守）。此前只跟踪局部根 → `let a = p.s` 把整个 `p` 标 moved（剩余字段泄漏）。
    moved: HashSet<(u32, Vec<String>)>,
    /// GAP-03 新批 R8：进入循环时的 `locals.len()`（根局部 < 该值 = 循环外声明 → 循环携带初始化/析构状态）。
    loop_local_marks: Vec<usize>,
    /// GAP-03 新批 R9：分支/循环入口的 `locals.len()` 栈——`return` 恢复 `live` 时只恢复**分支外**局部
    /// （< 栈顶）；分支/循环体内新建的局部在落空路径上从未 StorageLive，不能恢复为活跃（否则落空末
    /// Drop/StorageDead 未 live 局部 → `E-MIR-DEAD-NOT-LIVE`）。
    branch_bases: Vec<usize>,
    /// R7：局部是否已经**初始化**（有值可析构）。`let mut x: T`（无初值）→ false，首次
    /// `x = ...` 不析构旧值；`let x = ...`、参数、捕获、整体赋值 → true。用于「赋值/替换前先析构旧值」。
    initialized: Vec<bool>,
    /// GAP-03 新批 R9：字段级部分初始化——根局部**未整体初始化**时，已初始化字段路径的规范化集合
    /// （maximal 覆盖：`["i","a"]` 与 `["i","b"]` 齐 → 合并为 `["i"]`；全部字段齐 → 升级 `initialized[root]=true`）。
    init_fields: InitFieldsSnap,
    /// GAP-03 新批 R19：**运行时 drop 标志**——`let mut s: T`（无初值、owned）声明的局部 → bool 标志局部
    /// （初值 false；整体初始化（含字段齐升级）后置 true；作用域末/覆盖旧值时按 flag 析构；显式 `drop(s)` 后清 false）。
    /// 标志局部在根局部**之前**分配（下标更小）→ 作用域释放逆序时先析构根、后 StorageDead 标志。
    init_flags: Vec<Option<LocalId>>,
    /// R19：根局部是否**可能**被整体初始化过（`if`/循环合并取**并集**）——只用于决定是否发射 flag 守卫；
    /// 读仍按 `initialized`（必须初始化）判定（may-init 读仍 `E-UNINIT-USE`）。
    may_init: Vec<bool>,
    /// B2-R4（混合路径）：flag 的语义种类（按**标志局部**下标索引）——
    /// `false` = R19 未初始化声明标志（guard 的 false 分支 = 静态已初始化字段析构）；
    /// `true` = 候选「值存在」标志（`<drop-flag:#根:名>`；false 分支 = 不析构；true 分支 = 整根 Drop）。
    flag_value_present: Vec<bool>,
    /// B2-R4：本函数需装「值存在」drop 标志的 **HIR 根局部**（条件分支/循环内被整根消费的已初始化 owned 局部；由
    /// `drop_flag_candidates` 预扫描；无字段/下标/解引用使用，保证整根语义）。
    flag_candidates: HashSet<u32>,
    /// B2-R7（GAP-25 H3 回归修复）：**哪些局部是 drop 标志**（按局部下标；O(1) 查询）。
    /// 旧 `is_drop_flag_local` 用 `init_flags.contains(&Some(id))` 每次线性扫描 → release_all_locals/release_scope
    /// 每个局部扫一遍 → O(n²)：H3 100k 行单函数 42.5s（R19 引入；H3 基线 3.3s）。改并行位图后 O(1)。
    drop_flag_locals: Vec<bool>,
    /// B2-R9（GAP-03 字段级混合路径）：候选**字段路径**（相对根；`"0"`/`"1"`… 为元组/元组结构体位置字段）→ 运行期 bool 标志局部。
    /// 初值 true（值存在）；字段 move 清 false；字段/整根赋值置 true；作用域末/覆盖旧值按 flag 守卫析构该字段子树
    /// （`<fflag:#根:名.路径>`；与整根 `<drop-flag>`/`<init-flag>` 互斥——整根候选根不做字段候选）。
    field_flags: std::collections::HashMap<(u32, Vec<String>), LocalId>,
    /// B2-R9：每个根的有序候选字段路径（释放/覆盖旧值时递归守卫用）。
    field_flag_roots: std::collections::HashMap<u32, Vec<Vec<String>>>,
    /// B2-R9：本函数字段级候选（HIR 根局部 → 候选路径；`lower_body` 预扫描）。
    field_flag_candidates: std::collections::HashMap<u32, Vec<Vec<String>>>,
    /// B2-R12：**未初始化声明根**（`let mut p: T`）的**全叶** drop 标志候选（HIR 根局部 → 所有 owned 叶子路径；
    /// 含数组元素 `#i`）。叶子 flag 初值 false；字段/整根初始化置 true；move 清 false；释放/覆盖按叶守卫。
    leaf_flag_candidates: std::collections::HashMap<u32, Vec<Vec<String>>>,
    /// B2-R12：哪些 MIR 根是「全叶标志」模式（释放时按叶守卫、绕过 R19 根 flag 分支；根整移不早退）。
    all_leaf_roots: HashSet<u32>,
    /// B2-R12：哪些叶**可能已初始化过**（流不敏感 may；`if` 分支按落空分支并集）——永不初始化的叶不发守卫/旧值 drop
    /// （避免死守卫膨胀 MIR；对照 R4 `flag_def_false`/R19 `may_init`）。
    leaf_may: HashSet<(u32, Vec<String>)>,
    /// B2-R16..R21（GAP-03 动态下标元素级）：动态下标「形状」→ 叶子 `<fflag>`（R11 机制）。
    /// `dynamic_elem_candidates` 是 HIR 根 id → 形状列表（安装前）；`dynamic_shapes` 是 MIR 根 id → 形状列表
    /// （动态 move/动态赋值/覆盖特判用）。形状（`DynShape`）：静态前缀 `prefix` + 动态维 +（1D：尾静态 `mid`；
    /// 2D：两动态维之间静态 `mid` + 第二个动态维）；`suffixes`=被移动值/单元类型下的 owned 叶路径；
    /// 叶子 = `prefix` + `#o` + `mid` +（2D：`#k`）+ 叶后缀。动态 move 运行时清实际元素/单元/行叶子 flag、
    /// 动态赋值按 flag 守卫旧叶子并只置实际叶子 flag；释放走 R9 叶子守卫。
    dynamic_elem_candidates: HashMap<u32, Vec<DynShape>>,
    dynamic_shapes: HashMap<u32, Vec<DynShape>>,
    /// B2-R4：某根的 drop 标志是否**静态确定 false**（在顶层线性代码里被整根 move/drop 清掉，且之后未再置 true）
    /// → 作用域末/覆盖旧值无需再发守卫（避免死守卫膨胀 MIR/IR 计数；混合路径上清 flag 发生在分支/循环内时
    /// 不置位，仍发守卫）。
    flag_def_false: Vec<bool>,
    /// 当前活着的局部（`StorageLive` 之后为 true）。
    /// 用来在返回前配平 `StorageDead`——借用检查靠它划作用域边界。
    live: Vec<bool>,
    /// B3-R18（GAP-25 P0）：`needs_drop` 的局部（`new_local` 时记录）。
    /// 供 `release_all_locals`/`release_scope` 做**无 owned 局部快速路径**（readall main 的 320k 局部全是 i64：
    /// 旧释放循环每局部查 `needs_drop`/flag/`should_auto_drop` × 2 轮 → `emit_return` 65ms）。
    owned_locals: Vec<u32>,

    /// 枚举 tag 的 `TyId`（固定 u32），由 `lower` 一次算好
    tag_ty: TyId,

    /// 函数级的失败块（懒建，所有检查共用）
    trap: Option<BlockId>,

    /// `bool` 的 `TyId`
    bool_ty: TyId,

    /// `i64` 的 `TyId`（2027-01-01 GL-11c：HashMap for-each 快照 `(i64, i64)` 查找）
    i64_ty: TyId,

    /// `usize` 的 `TyId`（D63：切片遍历的索引/长度类型）
    usize_ty: TyId,
    /// `()` 的 `TyId`（第 219 轮 `assert_eq` 失败消息的 Print 临时值）
    unit_ty: TyId,
    /// `u8` 的 `TyId`（第 244 轮 `&str` 切片：按字节步长 1 复用 slice helper）
    u8_ty: TyId,
    /// D67：trait object 的 data 指针类型（`*mut ()`，只用于取字段/造 fat 指针）
    data_ptr_ty: TyId,

    /// D65：当前语句里为 `&self`/`&mut self` 建的临时引用（语句末尾 `StorageDead`，
    /// 让借用按语句释放，而不是拖到函数末）
    stmt_dead: Vec<LocalId>,

    /// 这个函数是不是 `#[panic_handler]`
    is_panic_handler: bool,

    /// 这个函数是不是 `#[entry]`
    is_entry: bool,

    /// 这个函数是不是 `#[naked]`
    is_naked: bool,

    /// 这个函数是不是 `#[no_mangle]`（符号名不加 `l.` 前缀）
    no_mangle: bool,
    /// `#[no_alloc]`：不许用分配器
    no_alloc: bool,
    /// 23 章 ISR-4（第 151 轮）：`#[blocking]`
    blocking: bool,
    /// `#[unsafe(reason = "...")]`：函数级 unsafe 理由（ISR-7 的显式豁免）
    unsafe_reason: bool,

    /// `#[inline]` / `#[cold]`
    inline: bool,
    cold: bool,
    section: Option<String>,
    is_extern_c: bool,
    is_decl: bool,

    /// `unchecked { }` 嵌套深度：整数 +/-/* 假设不溢出
    unchecked_depth: u32,

    /// `#[interrupt(N)]` 的向量号（codegen 据此生成 `<name>_isr` 裸桩）
    is_interrupt: Option<u32>,

    /// 溢出检查开关（L7c：关掉后 +/-/* 是回绕语义）
    overflow_checks: bool,

    /// 全局名字表（下标 = `HirExprKind::GlobalAddr` 的 index）
    global_names: &'a [String],
    /// B2-R27：`hir.statics`（`const P: *const T = &(*B)[i]` 读作运行期指针时按 `&`/`*` 求静态重定位）。
    statics: &'a [l_hir::hir::HirStatic],
    /// 全局的有效对齐（字节；与 `global_names` 同序）——原子对齐检查用
    global_aligns: &'a [u64],
    /// GL-11a：`const` 声明表（下标 = `ConstId`）——常量读时求值
    consts: &'a [HirConst],
    /// GL-11a 主线 R11：函数表（`const fn` 调用在常量求值器里展开）
    fns: &'a [HirFn],
    /// 第 266 轮（待修 GL-11a 遗留）：声明处校验失败的 `const`（下标 = `ConstId`）——
    /// 读取时不再重复报同一诊断（声明处已报 E-UNSUPPORTED）。
    bad_consts: HashSet<u32>,
    /// 字符串字面量字节表（跨函数共享，最后写进 `Mir.strings`）
    strings: &'a mut Vec<String>,
    /// D67 S3c：用到的 `dyn Fn` 签名（去重后合成 thunk + vtable）
    dyn_thunks: &'a mut Vec<TyId>,

    debug: bool,

    /// 当前正在降级的**源码位置**。`emit` 把它写进 `BlockDraft.spans`，
    /// 于是每条 MIR 语句都带着「它从哪条源语句来」——DWARF 行表从函数级细到语句级。
    current_span: l_frontend::Span,

    diags: Vec<Diagnostic>,
}

// ---------------------------------------------------------------- B9-R10：函数级借用根扫描（无关根实参放行）
/// HIR 地点根局部（Local/Field/Index/Deref 链）；其它 → None。
fn hir_place_root(e: &HirExpr) -> Option<u32> {
    match &e.kind {
        HirExprKind::Local(id) => Some(id.0),
        HirExprKind::Field { base, .. } => hir_place_root(base),
        HirExprKind::Index { base, .. } => hir_place_root(base),
        HirExprKind::Unary {
            op: UnOp::Deref,
            expr,
        } => hir_place_root(expr),
        _ => None,
    }
}
/// HIR 地点根局部的类型（Local.ty 沿 Field/Index/Deref 回溯）。
fn hir_place_root_ty(e: &HirExpr) -> Option<l_types::TyId> {
    match &e.kind {
        HirExprKind::Local(_) => e.ty,
        HirExprKind::Field { base, .. } => hir_place_root_ty(base),
        HirExprKind::Index { base, .. } => hir_place_root_ty(base),
        HirExprKind::Unary {
            op: UnOp::Deref,
            expr,
        } => hir_place_root_ty(expr),
        _ => None,
    }
}
/// Vec 接收者无关根实参（B9-R10）：标量字面量/局部；或只读标量/`&mut` 目标，其根满足 plain_ok
///（未被函数内借用、非引用/指针、非接收者根 v；含 v 的 `v[0].r.b`/`&mut *v[0].s` 仍拒）。
fn vec_plain_arg(
    e: &HirExpr,
    types: &l_types::TypeTable,
    plain_ok: &dyn Fn(&HirExpr, bool) -> bool,
) -> bool {
    match &e.kind {
        HirExprKind::Int { .. }
        | HirExprKind::Float { .. }
        | HirExprKind::Char(_)
        | HirExprKind::Bool(_)
        | HirExprKind::Const(_) => true,
        HirExprKind::Local(_) => e.ty.is_some_and(|t| {
            matches!(
                types.data(t),
                l_types::TyData::Int { .. }
                    | l_types::TyData::Float { .. }
                    | l_types::TyData::Bool
                    | l_types::TyData::Char
            )
        }),
        HirExprKind::Field { .. } | HirExprKind::Index { .. } => {
            e.ty.is_some_and(|t| {
                matches!(
                    types.data(t),
                    l_types::TyData::Int { .. }
                        | l_types::TyData::Float { .. }
                        | l_types::TyData::Bool
                        | l_types::TyData::Char
                )
            }) && plain_ok(e, false)
        }
        HirExprKind::Unary {
            op: UnOp::RefMut,
            expr: target,
        } => plain_ok(target, true),
        HirExprKind::Unary { expr: inner, .. } => vec_plain_arg(inner, types, plain_ok),
        HirExprKind::Binary { lhs, rhs, .. } => {
            vec_plain_arg(lhs, types, plain_ok) && vec_plain_arg(rhs, types, plain_ok)
        }
        HirExprKind::Cast { expr: inner, .. } => vec_plain_arg(inner, types, plain_ok),
        _ => false,
    }
}
fn scan_arg_borrows_expr(
    e: &HirExpr,
    roots: &mut std::collections::HashMap<u32, usize>,
    muts: &mut std::collections::HashMap<u32, usize>,
) -> bool {
    match &e.kind {
        HirExprKind::Int { .. }
        | HirExprKind::Float { .. }
        | HirExprKind::Char(_)
        | HirExprKind::Str(_)
        | HirExprKind::Bool(_)
        | HirExprKind::Local(_)
        | HirExprKind::Const(_)
        | HirExprKind::LibConst { .. }
        | HirExprKind::FnRef { .. }
        | HirExprKind::GlobalAddr { .. }
        | HirExprKind::Layout { .. }
        | HirExprKind::PreludeVariant { .. } => true,
        HirExprKind::Field { base, .. } => scan_arg_borrows_expr(base, roots, muts),
        HirExprKind::Index { base, index } => {
            scan_arg_borrows_expr(base, roots, muts) && scan_arg_borrows_expr(index, roots, muts)
        }
        HirExprKind::Slice { base, start, end } => {
            scan_arg_borrows_expr(base, roots, muts)
                && scan_arg_borrows_expr(start, roots, muts)
                && end
                    .as_ref()
                    .is_none_or(|e| scan_arg_borrows_expr(e, roots, muts))
        }
        HirExprKind::Unary { op, expr } => {
            if matches!(op, UnOp::Ref | UnOp::RefMut) {
                let Some(r) = hir_place_root(expr) else {
                    return false;
                };
                *roots.entry(r).or_insert(0) += 1;
                if matches!(op, UnOp::RefMut) {
                    *muts.entry(r).or_insert(0) += 1;
                }
            }
            scan_arg_borrows_expr(expr, roots, muts)
        }
        HirExprKind::Binary { lhs, rhs, .. } => {
            scan_arg_borrows_expr(lhs, roots, muts) && scan_arg_borrows_expr(rhs, roots, muts)
        }
        HirExprKind::Cast { expr, .. } => scan_arg_borrows_expr(expr, roots, muts),
        HirExprKind::Call { args, .. } => {
            args.iter().all(|a| scan_arg_borrows_expr(a, roots, muts))
        }
        HirExprKind::MethodCall { recv, args, .. } => {
            let Some(r) = hir_place_root(recv) else {
                return false;
            };
            *roots.entry(r).or_insert(0) += 1;
            *muts.entry(r).or_insert(0) += 1;
            scan_arg_borrows_expr(recv, roots, muts)
                && args.iter().all(|a| scan_arg_borrows_expr(a, roots, muts))
        }
        HirExprKind::ArrayLit { elems, .. } | HirExprKind::Tuple { elems } => {
            elems.iter().all(|a| scan_arg_borrows_expr(a, roots, muts))
        }
        // B9-R10 保守：以下表达式可能隐藏借用/未完整遍历 → 禁用无关根放行（回退 R9 规则）。
        _ => false,
    }
}
fn scan_arg_borrows_block(
    b: &HirBlock,
    roots: &mut std::collections::HashMap<u32, usize>,
    muts: &mut std::collections::HashMap<u32, usize>,
) -> bool {
    b.stmts
        .iter()
        .all(|s| scan_arg_borrows_stmt(s, roots, muts))
        && b.tail
            .as_ref()
            .is_none_or(|e| scan_arg_borrows_expr(e, roots, muts))
}
fn scan_arg_borrows_stmt(
    s: &HirStmt,
    roots: &mut std::collections::HashMap<u32, usize>,
    muts: &mut std::collections::HashMap<u32, usize>,
) -> bool {
    match s {
        HirStmt::Let { init, .. } => init
            .as_ref()
            .is_none_or(|e| scan_arg_borrows_expr(e, roots, muts)),
        HirStmt::Assign { place, value } => {
            scan_arg_borrows_expr(place, roots, muts) && scan_arg_borrows_expr(value, roots, muts)
        }
        HirStmt::AssignOp { place, value, .. } => {
            scan_arg_borrows_expr(place, roots, muts) && scan_arg_borrows_expr(value, roots, muts)
        }
        HirStmt::Semi(e) => scan_arg_borrows_expr(e, roots, muts),
        HirStmt::While { cond, body } => {
            scan_arg_borrows_expr(cond, roots, muts) && scan_arg_borrows_block(body, roots, muts)
        }
        HirStmt::For {
            start, end, body, ..
        } => {
            scan_arg_borrows_expr(start, roots, muts)
                && scan_arg_borrows_expr(end, roots, muts)
                && scan_arg_borrows_block(body, roots, muts)
        }
        HirStmt::ForEach { iter, body, .. } => {
            scan_arg_borrows_expr(iter, roots, muts) && scan_arg_borrows_block(body, roots, muts)
        }
        HirStmt::Unsafe { body } | HirStmt::Unchecked { body } | HirStmt::Loop { body } => {
            scan_arg_borrows_block(body, roots, muts)
        }
        HirStmt::If {
            cond,
            then,
            otherwise,
        } => {
            scan_arg_borrows_expr(cond, roots, muts)
                && scan_arg_borrows_block(then, roots, muts)
                && otherwise
                    .as_ref()
                    .is_none_or(|s| scan_arg_borrows_stmt(s, roots, muts))
        }
        HirStmt::Return(e) => e
            .as_ref()
            .is_none_or(|e| scan_arg_borrows_expr(e, roots, muts)),
        HirStmt::Break | HirStmt::Continue => true,
        HirStmt::LetElse {
            scrutinee,
            guard,
            else_block,
            ..
        } => {
            scan_arg_borrows_expr(scrutinee, roots, muts)
                && guard
                    .as_ref()
                    .is_none_or(|g| scan_arg_borrows_expr(g, roots, muts))
                && scan_arg_borrows_block(else_block, roots, muts)
        }
        HirStmt::Error => false,
    }
}
/// 扫描函数体：返回（曾被借用的根局部集合，是否因未支持表达式禁用无关根放行）。
// B9-R11：持久借用扫描（持有者 + NLL 近似活跃性）——let/赋值初始化的借用归持有者；方法实参借用归
// 接收者根（或裸局部接收者）；自由函数实参借用归当前 let/赋值持有者（否则首参裸局部容器）；
// 其它临时借用忽略；循环体内使用/声明 → loop_used（保守视为跨回边活跃）；未支持表达式 → disabled。
struct PersistScan {
    persistent: Vec<(u32, u32, bool)>,
    last_use: std::collections::HashMap<u32, usize>,
    loop_used: HashSet<u32>,
    /// B9-R16：持有者逃逸集合（作为实参/被 `&` 借用/裸读写/赋值目标/返回等出现；字段只读链不逃逸）。
    escaped: HashSet<u32>,
    disabled: bool,
}
impl PersistScan {
    fn note_use(&mut self, id: u32, end: usize, in_loop: bool) {
        let e = self.last_use.entry(id).or_insert(0);
        if end > *e {
            *e = end;
        }
        if in_loop {
            self.loop_used.insert(id);
        }
    }
}
fn ps_expr(
    e: &HirExpr,
    holder: Option<u32>,
    in_loop: bool,
    in_place: bool,
    s: &mut PersistScan,
) -> bool {
    match &e.kind {
        HirExprKind::Int { .. }
        | HirExprKind::Float { .. }
        | HirExprKind::Char(_)
        | HirExprKind::Str(_)
        | HirExprKind::Bool(_)
        | HirExprKind::Const(_)
        | HirExprKind::LibConst { .. }
        | HirExprKind::FnRef { .. }
        | HirExprKind::GlobalAddr { .. }
        | HirExprKind::Layout { .. }
        | HirExprKind::PreludeVariant { .. } => true,
        HirExprKind::Local(id) => {
            // B9-R16：裸局部（非字段/下标只读链基）出现 → 视作逃逸（可能移动/传参/借出/赋值）。
            if !in_place {
                s.escaped.insert(id.0);
            }
            s.note_use(id.0, e.span.end, in_loop);
            true
        }
        HirExprKind::Field { base, .. } => ps_expr(base, holder, in_loop, true, s),
        HirExprKind::Index { base, index } => {
            ps_expr(base, holder, in_loop, true, s) && ps_expr(index, holder, in_loop, false, s)
        }
        HirExprKind::Slice { base, start, end } => {
            ps_expr(base, holder, in_loop, true, s)
                && ps_expr(start, holder, in_loop, false, s)
                && end
                    .as_ref()
                    .is_none_or(|e| ps_expr(e, holder, in_loop, false, s))
        }
        HirExprKind::Unary { op, expr } => {
            if matches!(op, UnOp::Ref | UnOp::RefMut) {
                if let (Some(h), Some(r)) = (holder, hir_place_root(expr)) {
                    // B9-R12：记录借用种类（shared/mut）——只读访问只与活跃**可变**借用冲突；
                    // `&mut` 访问与任何活跃借用冲突。
                    s.persistent.push((r, h, matches!(op, UnOp::RefMut)));
                }
            }
            // `&o`/`&mut o` 的基操作数按非地点读（逃逸）；`*p` 读按地点链。
            ps_expr(expr, holder, in_loop, matches!(op, UnOp::Deref), s)
        }
        HirExprKind::Binary { lhs, rhs, .. } => {
            ps_expr(lhs, holder, in_loop, false, s) && ps_expr(rhs, holder, in_loop, false, s)
        }
        HirExprKind::Cast { expr, .. } => ps_expr(expr, holder, in_loop, false, s),
        HirExprKind::Call { args, .. } => {
            let arg_holder = match holder {
                Some(h) => Some(h),
                None => args.first().and_then(|a| match &a.kind {
                    HirExprKind::Local(id) => Some(id.0),
                    _ => None,
                }),
            };
            args.iter()
                .all(|a| ps_expr(a, arg_holder, in_loop, false, s))
        }
        HirExprKind::MethodCall { recv, args, .. } => {
            let recv_role = match &recv.kind {
                HirExprKind::Local(id) => Some(id.0),
                _ => hir_place_root(recv),
            };
            let arg_holder = recv_role.or(holder);
            ps_expr(recv, holder, in_loop, false, s)
                && args
                    .iter()
                    .all(|a| ps_expr(a, arg_holder, in_loop, false, s))
        }
        HirExprKind::ArrayLit { elems, .. } | HirExprKind::Tuple { elems } => {
            elems.iter().all(|a| ps_expr(a, holder, in_loop, false, s))
        }
        _ => {
            s.disabled = true;
            false
        }
    }
}
fn ps_block(b: &HirBlock, holder: Option<u32>, in_loop: bool, s: &mut PersistScan) -> bool {
    b.stmts.iter().all(|st| ps_stmt(st, in_loop, s))
        && b.tail
            .as_ref()
            .is_none_or(|e| ps_expr(e, holder, in_loop, false, s))
}
fn ps_stmt(st: &HirStmt, in_loop: bool, s: &mut PersistScan) -> bool {
    match st {
        HirStmt::Let { local, init, .. } => {
            if in_loop {
                s.loop_used.insert(local.0);
            }
            init.as_ref()
                .is_none_or(|e| ps_expr(e, Some(local.0), in_loop, false, s))
        }
        HirStmt::Assign { place, value } => {
            let h = hir_place_root(place);
            if let Some(hh) = h {
                if in_loop {
                    s.loop_used.insert(hh);
                }
                // B9-R16：赋值目标根视为逃逸（保守；防借用经写入别名泄漏）。
                s.escaped.insert(hh);
            }
            ps_expr(place, h, in_loop, false, s) && ps_expr(value, h, in_loop, false, s)
        }
        HirStmt::AssignOp { place, value, .. } => {
            let h = hir_place_root(place);
            if let Some(hh) = h {
                if in_loop {
                    s.loop_used.insert(hh);
                }
                s.escaped.insert(hh);
            }
            ps_expr(place, h, in_loop, false, s) && ps_expr(value, h, in_loop, false, s)
        }
        HirStmt::Semi(e) => ps_expr(e, None, in_loop, false, s),
        HirStmt::While { cond, body } => {
            ps_expr(cond, None, true, false, s) && ps_block(body, None, true, s)
        }
        HirStmt::For {
            start, end, body, ..
        } => {
            ps_expr(start, None, true, false, s)
                && ps_expr(end, None, true, false, s)
                && ps_block(body, None, true, s)
        }
        HirStmt::ForEach { iter, body, .. } => {
            ps_expr(iter, None, true, false, s) && ps_block(body, None, true, s)
        }
        HirStmt::Unsafe { body } | HirStmt::Unchecked { body } | HirStmt::Loop { body } => {
            ps_block(body, None, true, s)
        }
        HirStmt::If {
            cond,
            then,
            otherwise,
        } => {
            ps_expr(cond, None, in_loop, false, s)
                && ps_block(then, None, in_loop, s)
                && otherwise.as_ref().is_none_or(|st| ps_stmt(st, in_loop, s))
        }
        HirStmt::Return(e) => e
            .as_ref()
            .is_none_or(|e| ps_expr(e, None, in_loop, false, s)),
        HirStmt::Break | HirStmt::Continue => true,
        HirStmt::LetElse {
            scrutinee,
            guard,
            else_block,
            ..
        } => {
            ps_expr(scrutinee, None, in_loop, false, s)
                && guard
                    .as_ref()
                    .is_none_or(|g| ps_expr(g, None, in_loop, false, s))
                && ps_block(else_block, None, in_loop, s)
        }
        HirStmt::Error => false,
    }
}
type PersistScanResult = (
    Vec<(u32, u32, bool)>,
    std::collections::HashMap<u32, usize>,
    HashSet<u32>,
    HashSet<u32>,
    bool,
);
fn scan_fn_borrows(f: &HirFn) -> PersistScanResult {
    let mut s = PersistScan {
        persistent: Vec::new(),
        last_use: std::collections::HashMap::new(),
        loop_used: HashSet::new(),
        escaped: HashSet::new(),
        disabled: false,
    };
    let ok = ps_block(&f.body, None, false, &mut s);
    (
        s.persistent,
        s.last_use,
        s.loop_used,
        s.escaped,
        s.disabled || !ok,
    )
}

impl<'a> FnBuilder<'a> {
    fn new(
        types: &'a TypeTable,
        f: &HirFn,
        consts: &'a [HirConst],
        fns: &'a [HirFn],
        strings: &'a mut Vec<String>,
        dyn_thunks: &'a mut Vec<TyId>,
    ) -> Self {
        let (
            borrow_persistent,
            borrow_last_use,
            borrow_loop_used,
            borrow_escaped,
            borrow_scan_disabled,
        ) = scan_fn_borrows(f);
        let mut all_counts_unused = std::collections::HashMap::new();
        let mut muts_unused = std::collections::HashMap::new();
        let borrow_all_scan_disabled =
            !scan_arg_borrows_block(&f.body, &mut all_counts_unused, &mut muts_unused);
        Self {
            overflow_checks: true,
            types,
            name: f.name.clone(),
            ret: f.ret,
            span: f.span,
            strings,
            dyn_thunks,
            locals: Vec::new(),
            local_map: Vec::new(),
            synthetic_locals: std::collections::HashMap::new(),
            params: Vec::new(),
            blocks: Vec::new(),
            current: None,
            current_dead: false,
            loops: Vec::new(),
            scopes: Vec::new(),
            borrow_persistent,
            borrow_last_use,
            borrow_loop_used,
            borrow_escaped,
            borrow_scan_disabled,
            borrow_all_scan_disabled,
            ret_slot: None,
            tag_ty: TyId(0),
            trap: None,
            bool_ty: TyId(0),
            i64_ty: TyId(0),
            usize_ty: TyId(0),
            unit_ty: TyId(0),
            u8_ty: TyId(0),
            data_ptr_ty: TyId(0),
            stmt_dead: Vec::new(),
            moved: HashSet::new(),
            loop_local_marks: Vec::new(),
            branch_bases: Vec::new(),
            initialized: Vec::new(),
            init_fields: Vec::new(),
            init_flags: Vec::new(),
            may_init: Vec::new(),
            flag_value_present: Vec::new(),
            flag_candidates: HashSet::new(),
            flag_def_false: Vec::new(),
            drop_flag_locals: Vec::new(),
            field_flags: std::collections::HashMap::new(),
            field_flag_roots: std::collections::HashMap::new(),
            field_flag_candidates: std::collections::HashMap::new(),
            leaf_flag_candidates: std::collections::HashMap::new(),
            all_leaf_roots: HashSet::new(),
            leaf_may: HashSet::new(),
            dynamic_elem_candidates: HashMap::new(),
            dynamic_shapes: HashMap::new(),
            is_entry: f.attrs.iter().any(|a| a == "entry"),
            is_naked: f.attrs.iter().any(|a| a == "naked"),
            no_mangle: f.no_mangle,
            no_alloc: f.no_alloc,
            blocking: f.blocking,
            unsafe_reason: f.attrs.iter().any(|a| a == "unsafe"),
            inline: f.inline,
            cold: f.cold,
            section: f.section.clone(),
            is_extern_c: f.abi.as_deref() == Some("C"),
            is_decl: f.is_decl,
            unchecked_depth: 0,
            is_interrupt: f.interrupt,
            global_names: &[],
            statics: &[],
            global_aligns: &[],
            consts,
            fns,
            bad_consts: HashSet::new(),
            debug: true,
            current_span: f.span,
            is_panic_handler: f.attrs.iter().any(|a| a == "panic_handler"),
            live: Vec::new(),
            owned_locals: Vec::new(),
            diags: Vec::new(),
        }
    }

    // ---------------- 块管理 ----------------

    fn new_block(&mut self) -> BlockId {
        let id = BlockId(self.blocks.len() as u32);
        self.blocks.push(BlockDraft {
            stmts: Vec::new(),
            spans: Vec::new(),
            term: None,
        });
        id
    }

    fn switch_to(&mut self, block: BlockId) {
        self.current = Some(block.0 as usize);
        self.current_dead = false;
    }

    /// 把某个局部标记为活跃（同时发 `StorageLive`）。
    fn mark_live(&mut self, id: LocalId) {
        if let Some(slot) = self.live.get_mut(id.0 as usize) {
            *slot = true;
        }
        self.emit(Statement::StorageLive(id));
    }

    /// 统一的返回出口：**先开一个全新的退出块**，再配平 `StorageDead`、发 `Return`。
    ///
    /// 为什么必须新开块：验证器按**块序线性扫描**活跃性，而函数末尾的
    /// `StorageDead` 若留在中途的块（如 `match` 的 join）里，就会排到
    /// 分支体内部新建块的 `StorageLive` 之前 → `E-MIR-NOT-LIVE`。
    /// 新块的编号一定最大，线性顺序天然正确（见测试 I-13 / e4）。
    fn emit_return(&mut self, value: Option<Operand>) {
        if self.current.is_none() {
            return;
        }
        let exit = self.new_block();
        self.terminate(Terminator::Goto { target: exit });
        self.switch_to(exit);
        self.release_all_locals();
        self.terminate(Terminator::Return { value });
    }

    /// 返回前把所有活着的非参数局部配平 `StorageDead`，并按声明逆序插入 Drop。
    fn release_all_locals(&mut self) {
        let skip = self.ret_slot.map(|id| id.0 as usize);
        // 逆序：后声明的先析构。普通 Man 函数的 owned 参数由被调方 Drop；
        // extern "C"/naked 的 ABI 所有权不明确，仍由调用方管理（跳过参数）。
        let start = if self.is_extern_c || self.is_naked {
            self.params.len()
        } else {
            0
        };
        // B3-R18（GAP-25 P0）：**无 owned 局部快速路径**——没有 Drop/flag 要处理，只配平 StorageDead。
        // readall 40k main：320k 局部全 i64 → 旧循环每局部查 `needs_drop`/`is_drop_flag_local`/`should_auto_drop`
        // ×2 轮 + `needs_drop` 类型查询 → `emit_return` 65ms；快速路径只 `live` 检查 + `emit(StorageDead)`。
        if self.owned_locals.is_empty() {
            for i in (start..self.locals.len()).rev() {
                if Some(i) == skip || i < self.params.len() {
                    continue;
                }
                if self.live.get(i).copied() != Some(true) {
                    continue;
                }
                self.live[i] = false;
                self.emit(Statement::StorageDead(LocalId(i as u32)));
            }
            return;
        }
        for i in (start..self.locals.len()).rev() {
            if Some(i) == skip {
                continue;
            }
            if self.live.get(i).copied() != Some(true) {
                continue;
            }
            if self.is_drop_flag_local(i) {
                continue; // R19：flag 延后到根析构（守卫读它）之后释放
            }
            let needs_drop = self.types.data(self.locals[i].ty).needs_drop(self.types);
            // 无资源的参数仍由调用者管理；不要给 i64 参数发 StorageDead。
            if i < self.params.len() && !needs_drop {
                continue;
            }
            if needs_drop && self.should_auto_drop(i) {
                self.emit_remaining_drops(i);
            }
            self.live[i] = false;
            self.emit(Statement::StorageDead(LocalId(i as u32)));
        }
        // R19：释放 drop 标志（在根析构守卫之后）。
        for i in (start..self.locals.len()).rev() {
            if self.live.get(i).copied() == Some(true) && self.is_drop_flag_local(i) {
                self.live[i] = false;
                self.emit(Statement::StorageDead(LocalId(i as u32)));
            }
        }
    }

    /// 进入一个词法块，返回 mark。
    fn begin_scope(&mut self) -> usize {
        let mark = self.locals.len();
        self.scopes.push(mark);
        mark
    }

    /// 正常结束一个词法块；若 break/continue 已经提前释放，则不重复。
    fn end_scope(&mut self, mark: usize) {
        if self.scopes.last().copied() == Some(mark) {
            self.scopes.pop();
            self.release_scope(mark);
        }
    }

    /// 进入循环体：记录 body scope 与循环出口，供 break/continue 释放。
    fn enter_loop_body(&mut self, continue_to: BlockId, break_to: BlockId) -> usize {
        let base = self.scopes.len();
        let mark = self.begin_scope();
        self.loops.push((continue_to, break_to, base));
        mark
    }

    /// break/continue 离开循环：释放到循环体之前的 scope 深度。
    fn release_to_loop(&mut self, base: usize) {
        while self.scopes.len() > base {
            let mark = self.scopes.pop().expect("scope 栈非空");
            self.release_scope(mark);
        }
    }

    /// R19：这个局部是否是某根的 drop 标志（bool）——作用域释放时延后到根析构之后再 StorageDead。
    fn is_drop_flag_local(&self, i: usize) -> bool {
        // B2-R7：并行位图 O(1)（旧实现 `init_flags.contains(&Some(id))` 在 release_* 每局部扫描 → O(n²)）。
        self.drop_flag_locals.get(i).copied().unwrap_or(false)
    }

    /// 结束一个词法块：把 `mark` 之后声明的局部逆序 Drop + StorageDead。
    /// 只处理词法块（unsafe/unchecked/if；循环块的 continue/break 仍会跳过，
    /// 下一层再补作用域栈）。
    fn release_scope(&mut self, mark: usize) {
        if self.current.is_none() {
            return;
        }
        // B3-R18（GAP-25 P0）：无 owned 局部 → 无 Drop/flag；只配平 StorageDead（同 release_all_locals）。
        if self.owned_locals.is_empty() {
            for i in (mark..self.locals.len()).rev() {
                if i < self.params.len() {
                    continue;
                }
                if self.live.get(i).copied() != Some(true) {
                    continue;
                }
                self.live[i] = false;
                self.emit(Statement::StorageDead(LocalId(i as u32)));
            }
            return;
        }
        for i in (mark..self.locals.len()).rev() {
            if self.live.get(i).copied() != Some(true) {
                continue;
            }
            if self.is_drop_flag_local(i) {
                continue; // R19：flag 延后到根析构（守卫读它）之后释放
            }
            let needs_drop = self.types.data(self.locals[i].ty).needs_drop(self.types);
            // 无资源的参数仍由调用者管理；不要给 i64 参数发 StorageDead。
            if i < self.params.len() && !needs_drop {
                continue;
            }
            if needs_drop && self.should_auto_drop(i) {
                self.emit_remaining_drops(i);
            }
            self.live[i] = false;
            self.emit(Statement::StorageDead(LocalId(i as u32)));
        }
        // R19：释放本作用域内的 drop 标志（在根析构守卫之后）。
        for i in (mark..self.locals.len()).rev() {
            if self.live.get(i).copied() == Some(true) && self.is_drop_flag_local(i) {
                self.live[i] = false;
                self.emit(Statement::StorageDead(LocalId(i as u32)));
            }
        }
    }

    /// 用户函数按值传参：owned 实参是 move，调用方不再自动 Drop。
    fn mark_user_call_args_moved(&mut self, args: &[HirExpr], lowered: &[Operand]) {
        for (arg, op) in args.iter().zip(lowered.iter()) {
            if !arg
                .ty
                .map(|t| self.types.data(t).needs_drop(self.types))
                .unwrap_or(false)
            {
                continue;
            }
            if let Operand::Copy(p) | Operand::Move(p) = op {
                self.mark_place_moved(p);
            }
        }
    }

    /// GL-04a 补齐（第 153 轮）：owned 操作数被搬进聚合/容器 = move；源局部不再自动 Drop。
    ///
    /// 与 `move_check.rs` 的 `Aggregate`/`VecPush`/`VecSet` 规则配对：否则 `[s, s]`、`H(cs)`、
    /// `vec_push(v, s)` 会把同一个值搬两次或让源局部再 Drop 一次（双 free / 令牌复制）。
    /// GL-11a 主线 R14：按地点路径标记（`H(p.s)` 只移走 `p.s`，不再把整个 `p` 标 moved）。
    fn mark_operand_moved(&mut self, op: &Operand) {
        if let Operand::Copy(p) | Operand::Move(p) = op {
            self.mark_place_moved(p);
        }
    }

    /// GL-11a：读 `const` —— 在 MIR 里内联成常量（标量/数组/结构体，**可任意嵌套**）。
    ///
    /// R5（2026-12-19）：嵌套聚合（数组里数组/结构体、结构体里数组/结构体…）也可在函数体里读取。
    /// 内层聚合先降成临时局部（`new_live_temp` + `Assign`），外层用 `Operand::Copy` 引用——
    /// 与嵌套数组/结构体字面量的降级模式相同（`ConstValue` 只有标量，无法直接表达嵌套聚合）。
    fn lower_const(&mut self, id: l_hir::ConstId, span: l_frontend::Span) -> Option<Rvalue> {
        let Some(c) = self.consts.get(id.0 as usize) else {
            self.diags.push(Diagnostic::error(
                codes::UNSUPPORTED,
                span,
                "未知的 `const`",
            ));
            return None;
        };
        let name = c.name.clone();
        let ty = c.ty;
        let mut ctx = ConstEvalCtx::new();
        // B2-R27：指针常量（`const P: *const T = N` / `&(*B)[i]` / `&(*X).a`）按指针重定位求值。
        let const_result = if matches!(
            self.types.data(ty),
            l_types::TyData::Ptr { mutable: false, .. }
                | l_types::TyData::Fn { .. }
                | l_types::TyData::Tuple(_)
        ) {
            eval_static_init(
                &c.value,
                ty,
                self.types,
                self.consts,
                self.fns,
                self.statics,
                &mut ctx,
            )
        } else {
            eval_const_expr(&c.value, ty, self.types, self.consts, self.fns, &mut ctx)
        };
        match const_result {
            Ok(value) => match self.const_value_rvalue(ty, &value) {
                Some(rv) => Some(rv),
                None => {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            span,
                            format!(
                                "`const {name}` 的类型目前不能在函数体里读取（R6 支持标量/数组/结构体/枚举，可任意嵌套；指针/元组等留后续）"
                            ),
                        )
                        .with_help("可先把该常量用于 `static` 初值，或等待对应轮次"),
                    );
                    None
                }
            },
            Err((err_span, reason)) => {
                // 第 266 轮：声明处已校验并报过错的常量，读取时不再重复报同一诊断。
                if self.bad_consts.contains(&id.0) {
                    return None;
                }
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    err_span,
                    format!("`const {name}` 的初值必须是常量（{reason}）"),
                ));
                None
            }
        }
    }

    /// 把求值后的常量变成 Rvalue：标量 → `Const`；数组/结构体/**枚举** → `Aggregate`（**递归**支持嵌套）。
    ///
    /// R6（2026-12-19）：枚举初值表示为 `Aggregate([Int(tag), payload…])`；读出来是
    /// `Rvalue::Aggregate{ty: enum}`（tag 在 field 0，payload 在后续字段），与直接构造
    /// `Msg::Move(9)` 的 MIR 完全相同（match/EnumTag/EnumPayload 无需改动）。
    fn const_value_rvalue(&mut self, ty: TyId, init: &GlobalInit) -> Option<Rvalue> {
        let d = self.types.data(ty).clone();
        match d {
            TyData::Int { .. } | TyData::Bool | TyData::Char | TyData::Float { .. } => {
                self.const_scalar(ty, init).map(Rvalue::Const)
            }
            TyData::Array { elem, len } => {
                let mut fields = Vec::new();
                if matches!(init, GlobalInit::Zero) {
                    for _ in 0..len {
                        fields.push(self.const_field_operand(elem, &GlobalInit::Zero)?);
                    }
                } else if let GlobalInit::Aggregate(items) = init {
                    if items.len() as u64 != len {
                        return None;
                    }
                    for item in items {
                        fields.push(self.const_field_operand(elem, item)?);
                    }
                } else {
                    return None;
                }
                Some(self.aggregate(ty, fields))
            }
            TyData::Struct(id) => {
                // OQ-U-05（GL-11a 2027-01-01）：位域结构体常量物化为**物理成员**聚合（普通字段 + 存储单元整型），
                // 与运行期构造 / LLVM 物理布局一致；非位域结构体仍按逻辑字段。
                let field_tys: Vec<TyId> = match self.types.struct_physical_members(ty) {
                    Some(members) => members.into_iter().map(|(t, _)| t).collect(),
                    None => self
                        .types
                        .struct_def(id)?
                        .fields
                        .iter()
                        .map(|f| f.ty)
                        .collect(),
                };
                let mut fields = Vec::new();
                if matches!(init, GlobalInit::Zero) {
                    for f in &field_tys {
                        fields.push(self.const_field_operand(*f, &GlobalInit::Zero)?);
                    }
                } else if let GlobalInit::Aggregate(items) = init {
                    if items.len() != field_tys.len() {
                        return None;
                    }
                    for (item, f) in items.iter().zip(field_tys.iter()) {
                        fields.push(self.const_field_operand(*f, item)?);
                    }
                } else {
                    return None;
                }
                Some(self.aggregate(ty, fields))
            }
            // 2027-01-01 GL-11a：常量元组读取 → `Aggregate`（逐元素物化；`Zero` 按元素类型还原零值）。
            TyData::Tuple(item_tys) => {
                let mut fields = Vec::new();
                if matches!(init, GlobalInit::Zero) {
                    for f in &item_tys {
                        fields.push(self.const_field_operand(*f, &GlobalInit::Zero)?);
                    }
                } else if let GlobalInit::Aggregate(items) = init {
                    if items.len() != item_tys.len() {
                        return None;
                    }
                    for (item, f) in items.iter().zip(item_tys.iter()) {
                        fields.push(self.const_field_operand(*f, item)?);
                    }
                } else {
                    return None;
                }
                Some(self.aggregate(ty, fields))
            }
            TyData::Enum(id) => {
                // 枚举初值：`Aggregate([Int(tag), payload…])`；`Zero` 表示 tag=0 且 payload 全零。
                let (tag, payload, zero) = match init {
                    GlobalInit::Aggregate(items) => {
                        let GlobalInit::Int(tag) = items.first()? else {
                            return None;
                        };
                        (*tag as u32, &items[1..], false)
                    }
                    GlobalInit::Zero => (0u32, &[][..], true),
                    _ => return None,
                };
                let variant_fields: Vec<TyId> = self
                    .types
                    .enum_def(id)?
                    .variants
                    .get(tag as usize)?
                    .fields
                    .clone();
                let tag_ty = self.u32_ty();
                let mut fields = Vec::with_capacity(1 + variant_fields.len());
                fields.push(Operand::Constant(ConstValue::Int {
                    value: tag as u64,
                    ty: tag_ty,
                }));
                if zero {
                    for f in &variant_fields {
                        fields.push(self.const_field_operand(*f, &GlobalInit::Zero)?);
                    }
                } else {
                    if payload.len() != variant_fields.len() {
                        return None;
                    }
                    for (item, f) in payload.iter().zip(variant_fields.iter()) {
                        fields.push(self.const_field_operand(*f, item)?);
                    }
                }
                Some(self.aggregate(ty, fields))
            }
            // B2-R27：`const P: *const T = N` / `&(*B)[i]` / `&(*X).a` 读 → `Rvalue::GlobalAddr`
            // （`@N` 或 GEP 字节偏移；`&T → *const T` 在 const 初值已放行）。零指针常量仍不可读（边界）。
            TyData::Ptr { mutable: false, .. } => match init {
                GlobalInit::PtrToGlobal { name, offset } => Some(Rvalue::GlobalAddr {
                    name: name.clone(),
                    offset: *offset,
                }),
                // B2-R28：零指针常量读 → `null`（`Rvalue::NullPtr`）。
                GlobalInit::Zero => Some(Rvalue::NullPtr),
                _ => None,
            },
            // B2-R28：`const F: fn(..) -> R = inc` 读 → `Rvalue::FnAddr`（运行期函数指针；`fn_symbol` 符号）。
            TyData::Fn { .. } => match init {
                GlobalInit::FnPtr { fn_id } => Some(Rvalue::FnAddr {
                    fn_id: l_hir::FnId(*fn_id),
                }),
                _ => None,
            },
            // B2-R22：`const S: &str` 读 → 字面量字节登记进 `Mir.strings` + `Rvalue::StrLit`（`&str` 胖指针）。
            TyData::Ref { inner, .. } if matches!(self.types.data(inner), TyData::Str) => {
                let GlobalInit::Str(text) = init else {
                    return None;
                };
                let idx = match self.strings.iter().position(|s| s == text) {
                    Some(i) => i as u32,
                    None => {
                        self.strings.push(text.clone());
                        (self.strings.len() - 1) as u32
                    }
                };
                Some(Rvalue::StrLit { index: idx, ty })
            }
            _ => None,
        }
    }

    /// 常量聚合的一个字段/元素：标量 → `Operand::Constant`；**嵌套聚合/枚举** → 先降成临时局部再 `Operand::Copy`
    /// （与嵌套数组/结构体字面量同模式；临时局部用 `new_live_temp`，保证 MIR 验证器看到 StorageLive）。
    fn const_field_operand(&mut self, ty: TyId, init: &GlobalInit) -> Option<Operand> {
        let d = self.types.data(ty).clone();
        match d {
            TyData::Int { .. } | TyData::Bool | TyData::Char | TyData::Float { .. } => {
                Some(Operand::Constant(self.const_scalar(ty, init)?))
            }
            TyData::Array { .. } | TyData::Struct(_) | TyData::Tuple(_) | TyData::Enum(_) => {
                let rv = self.const_value_rvalue(ty, init)?;
                let tmp = self.new_live_temp(ty);
                self.emit(Statement::Assign {
                    place: Place::local(tmp),
                    value: rv,
                });
                Some(Operand::Copy(Place::local(tmp)))
            }
            // B2-R22：聚合里的 `&str` 字段/元素（`const T: [&str;2]`、`const M: M = M("hi",1)`）。
            TyData::Ref { inner, .. } if matches!(self.types.data(inner), TyData::Str) => {
                let rv = self.const_value_rvalue(ty, init)?;
                let tmp = self.new_live_temp(ty);
                self.emit(Statement::Assign {
                    place: Place::local(tmp),
                    value: rv,
                });
                Some(Operand::Copy(Place::local(tmp)))
            }
            // 2027-01-01 GL-11a：常量聚合里的指针元素/字段（`const T: (*const i64, i64) = (X, 9)`）——
            // `PtrToGlobal`/`Zero` → `Rvalue::GlobalAddr`/`NullPtr` 临时。
            TyData::Ptr { .. } => {
                let rv = self.const_value_rvalue(ty, init)?;
                let tmp = self.new_live_temp(ty);
                self.emit(Statement::Assign {
                    place: Place::local(tmp),
                    value: rv,
                });
                Some(Operand::Copy(Place::local(tmp)))
            }
            // 2027-01-01 GL-11a：常量聚合里的函数指针元素/字段（`const FNS: [fn(..);2] = [inc, dec]`、
            // `const H: Holder = Holder(dec, 3i64)`）——`FnPtr` → `Rvalue::FnAddr` 临时，供运行期读取/间接调用。
            TyData::Fn { .. } => {
                let rv = self.const_value_rvalue(ty, init)?;
                let tmp = self.new_live_temp(ty);
                self.emit(Statement::Assign {
                    place: Place::local(tmp),
                    value: rv,
                });
                Some(Operand::Copy(Place::local(tmp)))
            }
            _ => None,
        }
    }

    /// 标量常量 → `ConstValue`；聚合/指针/能力等返回 `None`（由调用方报不支持）。
    fn const_scalar(&self, ty: TyId, init: &GlobalInit) -> Option<ConstValue> {
        match (self.types.data(ty), init) {
            (TyData::Int { .. }, GlobalInit::Int(v)) => Some(ConstValue::Int { value: *v, ty }),
            (TyData::Int { .. }, GlobalInit::Zero) => Some(ConstValue::Int { value: 0, ty }),
            (TyData::Bool, GlobalInit::Bool(b)) => Some(ConstValue::Bool(*b)),
            (TyData::Bool, GlobalInit::Zero) => Some(ConstValue::Bool(false)),
            (TyData::Char, GlobalInit::Char(c)) => Some(ConstValue::Char(*c)),
            (TyData::Char, GlobalInit::Zero) => Some(ConstValue::Char('\0')),
            (TyData::Float { .. }, GlobalInit::Float(v)) => {
                Some(ConstValue::Float { value: *v, ty })
            }
            (TyData::Float { .. }, GlobalInit::Int(0))
            | (TyData::Float { .. }, GlobalInit::Zero) => {
                Some(ConstValue::Float { value: 0.0, ty })
            }
            _ => None,
        }
    }

    /// 构造聚合（数组/元组/结构体/枚举变体/闭包 env）：先标记 owned 操作数 move，再返回 `Aggregate`。
    fn aggregate(&mut self, ty: TyId, fields: Vec<Operand>) -> Rvalue {
        for f in &fields {
            self.mark_operand_moved(f);
        }
        Rvalue::Aggregate { ty, fields }
    }

    /// 自动 Drop 只处理用户声明的局部；`tmp`/`<...>` 是 lowering 的中间值，
    /// 其所有权可能已经交给调用方/返回值（v1 还没有完整的临时 move 分析）。
    fn should_auto_drop(&self, i: usize) -> bool {
        let name = self.locals.get(i).map(|l| l.name.as_str()).unwrap_or("");
        !(name == "tmp" || name.starts_with('<') || name == "_ret")
    }

    /// 这个 place 的根类型是否拥有资源（用于隐式 Drop / move 标记）。
    fn place_needs_drop(&self, p: &Place) -> bool {
        self.place_ty(p)
            .map(|t| self.types.data(t).needs_drop(self.types))
            .unwrap_or(false)
    }

    /// GL-11a R14：地点 → 路径键；**R12 起**常量数组下标也精确跟踪（`#i` 段）；
    /// 动态下标 / `*r` / 切片等仍退化为根（保守，与旧行为一致）。
    fn move_key(&self, p: &Place) -> (u32, Vec<String>) {
        let mut fields = Vec::new();
        // R18：跟踪当前类型——**Box 自有堆解引用**用 `*` 段精确跟踪（`b.s` → `["*", "s"]`）；
        // `&`/`&mut`/裸指针解引用仍退化根（R4 拒绝从引用移出 owned）。
        let mut cur = self.locals.get(p.local.0 as usize).map(|l| l.ty);
        for proj in &p.projections {
            match proj {
                Projection::Field { name, ty, .. } => {
                    fields.push(name.clone());
                    cur = Some(*ty);
                }
                Projection::Index {
                    const_index: Some(i),
                    elem,
                    ..
                } => {
                    fields.push(format!("#{i}"));
                    cur = Some(*elem);
                }
                Projection::Deref { ty } => {
                    let box_owned = cur
                        .map(|t| matches!(self.types.data(t), l_types::TyData::Box(_)))
                        .unwrap_or(false);
                    if box_owned {
                        fields.push("*".to_string());
                        cur = Some(*ty);
                    } else {
                        return (p.local.0, Vec::new());
                    }
                }
                _ => return (p.local.0, Vec::new()),
            }
        }
        (p.local.0, fields)
    }

    /// 标记某个地点被 move/移走（`p.s` 只标 `p.s`；整根移走时清掉其子路径）。
    /// B2-R4：**整根** move 时，若该根带 drop 标志 → 清 flag（`flag=false`）——之后作用域末/覆盖旧值的
    /// flag 守卫就知道值已不在（否则混合路径上 flag 仍 true 会二次析构）。字段级 move 不动根 flag。
    fn mark_place_moved(&mut self, p: &Place) {
        if !self.place_needs_drop(p) {
            return;
        }
        // B2-R16..R21：动态下标形状（1D 单元/行/子数组、2D 动态单元）move → 运行时清实际叶子 flag；
        // 静态记通配（`#*` 代替各行/各列/单元维；保守：之后读数组/整根 move/再次动态 move 由 move_check
        // 按通配 overlap 拒绝；释放按叶子守卫）。
        if let Some(m) = self.dyn_match(p) {
            self.emit_dyn_set(m.root, &m.shape, &m.idxs, false);
            for w in m.shape.wildcards() {
                self.moved.insert((m.root as u32, w));
            }
            return;
        }
        let key = self.move_key(p);
        // B2-R9：字段级候选 flag——move 该字段/祖先 → 清对应 flag（与整根 R4 标志互斥，互不影响）。
        self.note_place_moved_field_flags(&key.0, &key.1);
        if key.1.is_empty() {
            self.moved.retain(|(r, _)| *r != key.0);
            self.clear_drop_flag(key.0 as usize);
        }
        self.moved.insert(key);
    }

    /// B2-R4：清某根的 drop 标志（若存在；整根 move/显式 drop 用）。
    fn clear_drop_flag(&mut self, root: usize) {
        if let Some(flag) = self.init_flags.get(root).copied().flatten() {
            if self.current.is_some() {
                self.emit(Statement::Assign {
                    place: Place::local(flag),
                    value: Rvalue::Const(ConstValue::Bool(false)),
                });
                // 顶层线性（不在 if/循环/match 分支内）清 flag → 之后必然为 false，除非重新初始化置 true。
                if self.branch_bases.is_empty() {
                    if let Some(slot) = self.flag_def_false.get_mut(root) {
                        *slot = true;
                    }
                }
            }
        }
    }

    /// 整根局部被 move（返回值、临时接管、vec_free/string_free 等）。
    fn mark_local_moved(&mut self, local: u32) {
        self.moved.retain(|(r, _)| *r != local);
        self.clear_drop_flag(local as usize);
        self.note_place_moved_field_flags(&local, &[]);
        self.moved.insert((local, Vec::new()));
    }

    /// B2-R4：装「值存在」drop 标志（候选根；在根之后分配，初值 true，释放由 release_* 延后到根析构之后）。
    fn install_value_flag(&mut self, root: usize, name: &str) {
        let fname = format!("<drop-flag:#{root}:{name}>");
        let f = self.new_local(self.bool_ty, &fname, true);
        self.mark_live(f);
        self.emit(Statement::Assign {
            place: Place::local(f),
            value: Rvalue::Const(ConstValue::Bool(true)),
        });
        self.init_flags[root] = Some(f);
        if let Some(slot) = self.drop_flag_locals.get_mut(f.0 as usize) {
            *slot = true;
        }
        self.flag_value_present[f.0 as usize] = true;
        self.may_init[root] = true;
        if let Some(slot) = self.flag_def_false.get_mut(root) {
            *slot = false;
        }
    }

    /// 赋值到某地点：清掉该地点（含子路径）的 moved 状态，使重新初始化后的字段恢复可用。
    fn unmark_place(&mut self, p: &Place) {
        // B4-R1（GAP-25 P0）：`moved` 为空时本函数无任何效果（`retain` 空转、`dyn_match` 无副作用）——
        // 纯标量函数的 40k 次赋值不必每次 `dyn_match`+`move_key`+`retain`。
        if self.moved.is_empty() {
            return;
        }
        // B2-R16：动态下标目标无法静态确定被覆盖的是哪个元素 → 保留通配 `["#*"]`/既有 moved（保守、
        // 不误放行可能已移走元素的使用；重新初始化由运行时 flag 守卫/置位负责）。
        if self.dyn_match(p).is_some() {
            return;
        }
        let (root, fields) = self.move_key(p);
        self.moved
            .retain(|(r, f)| !(*r == root && f.starts_with(&fields)));
    }

    /// 局部离开作用域：整根移走则跳过；部分字段移走则只 Drop 剩余字段（逆声明序）；
    /// 未移走则整根 Drop。修复 R14 前「`let a = p.s` 后整个 `p` 不再 Drop → 剩余字段泄漏」。
    /// B2-R12：全叶根何时可退回**整根**旧路径——静态所有路径都已整体初始化（`initialized` 且 `may_init`）且**没有任何字段
    /// 被移动**（`moved` 无该根字段项）；此时整根 Drop 与叶守卫运行期等价（如两分支都写齐全字段 → 保持 `drop(h)` 旧 MIR 形状）。
    /// 有字段 move（含条件 move/元素 move）或仅部分/条件初始化 → 必须走叶守卫。
    fn leaf_whole_safe(&self, root: usize) -> bool {
        self.initialized.get(root).copied().unwrap_or(false)
            && self.may_init.get(root).copied().unwrap_or(false)
            && !self
                .moved
                .iter()
                .any(|(r, f)| *r == root as u32 && !f.is_empty())
    }

    fn emit_remaining_drops(&mut self, i: usize) {
        // B2-R12：未初始化声明根（全叶标志）→ 按叶 flag 守卫析构（初值 false；未初始化叶不析构；move 清 / 初始化置 true；
        // 根整移时 move 已清全部叶 flag → 守卫自然跳过；不早退）。绕过 R19 根 flag 分支（根 flag 对长存缺省无意义）。
        if self.all_leaf_roots.contains(&(i as u32)) {
            // 全叶根：整根被直线 move（无字段条件消费 → 整根 move 必为非条件）→ 无旧值；否则只对可能初始化过的叶发守卫。
            if self
                .moved
                .iter()
                .any(|(r, f)| *r == i as u32 && f.is_empty())
            {
                return;
            }
            // 静态全字段初始化且无字段 move → 整根 Drop 与叶守卫等价（保持旧 MIR 形状）→ 落到 R19 整根路径。
            if self.leaf_whole_safe(i) {
                // 跳过 R9 分支（全叶根本身也在 field_flag_roots 里）。
                if let Some(flag) = self.init_flags.get(i).copied().flatten() {
                    let is_value_flag = self
                        .flag_value_present
                        .get(flag.0 as usize)
                        .copied()
                        .unwrap_or(false);
                    if !is_value_flag {
                        self.emit_flag_guarded_drop(i, flag);
                        return;
                    }
                }
            } else {
                if let Some(leaves) = self.field_flag_roots.get(&(i as u32)).cloned() {
                    let cands: Vec<Vec<String>> = leaves
                        .into_iter()
                        .filter(|p| self.leaf_may.contains(&(i as u32, p.clone())))
                        .collect();
                    if !cands.is_empty() {
                        let ty = self.locals[i].ty;
                        self.emit_leaf_guarded_drops(
                            Place::local(LocalId(i as u32)),
                            ty,
                            i as u32,
                            &[],
                            &cands,
                        );
                    }
                }
                return;
            }
        }
        // B2-R9（字段级混合路径）：候选字段根 → 按候选 flag 递归守卫析构（字段 move 清 flag；作用域末/覆盖旧值按 flag）。
        if !self.all_leaf_roots.contains(&(i as u32)) {
            if let Some(cands) = self.field_flag_roots.get(&(i as u32)).cloned() {
                let root_moved = self
                    .moved
                    .iter()
                    .any(|(r, f)| *r == i as u32 && f.is_empty());
                if root_moved {
                    return;
                }
                let moved: Vec<Vec<String>> = self
                    .moved
                    .iter()
                    .filter(|(r, _)| *r == i as u32)
                    .map(|(_, f)| f.clone())
                    .collect();
                let ty = self.locals[i].ty;
                self.emit_guarded_field_drops(
                    Place::local(LocalId(i as u32)),
                    ty,
                    i as u32,
                    &[],
                    &moved,
                    &cands,
                );
                return;
            }
        }
        // R7/R9：根未整体初始化 → 只析构**已初始化字段**（R9 字段级跟踪；R7 是保守泄漏）；
        // 未初始化字段绝不调 drop glue（不 garbage free，也不静默错值）。
        // R19：带 drop 标志的局部（未初始化声明）→ 运行时守卫析构：
        //   flag=true → 整体值存在（可能部分字段已移出）→ 析构剩余字段；
        //   flag=false → 从未整体初始化 → 只析构静态确定的字段级初始化字段（R9）。整根已移走 → 保守跳过。
        if let Some(flag) = self.init_flags.get(i).copied().flatten() {
            if self.flag_def_false.get(i).copied().unwrap_or(false) {
                return; // B2-R4：flag 静态确定 false（顶层已整根移走/显式 drop）→ 无需守卫/析构
            }
            let is_value_flag = self
                .flag_value_present
                .get(flag.0 as usize)
                .copied()
                .unwrap_or(false);
            if is_value_flag {
                // B2-R4 候选根：flag=true → 整根存在 → Drop（无视静态 moved 并集：flag 才是运行期真值）；
                // flag=false → 值已被 move/drop → 不析构。
                self.emit_flag_guarded_drop_whole(i, flag, false);
                return;
            }
            let root_moved = self
                .moved
                .iter()
                .any(|(r, f)| *r == i as u32 && f.is_empty());
            let field_moved = self
                .moved
                .iter()
                .any(|(r, f)| *r == i as u32 && !f.is_empty());
            if root_moved {
                if field_moved || !self.may_init.get(i).copied().unwrap_or(false) {
                    return; // 旧保守路径（字段级混合仍未做）
                }
                // 混合路径（R19 未初始化根）：某路径整根 move/drop（flag=false），另一路径有值（flag=true）
                // → 守卫整根（true → Drop；false → 静态已初始化字段析构）。
                self.emit_flag_guarded_drop_whole(i, flag, true);
                return;
            }
            if !self.may_init.get(i).copied().unwrap_or(false) {
                self.emit_init_field_drops(i);
                return;
            }
            self.emit_flag_guarded_drop(i, flag);
            return;
        }
        if !self.initialized.get(i).copied().unwrap_or(true) {
            self.emit_init_field_drops(i);
            return;
        }
        let root = LocalId(i as u32);
        let mut moved: Vec<Vec<String>> = self
            .moved
            .iter()
            .filter(|(r, _)| *r == i as u32)
            .map(|(_, f)| f.clone())
            .collect();
        if moved.is_empty() {
            self.emit(Statement::Drop {
                place: Place::local(root),
            });
            return;
        }
        if moved.iter().any(|f| f.is_empty()) {
            return;
        }
        moved.sort();
        let ty = self.locals[i].ty;
        self.emit_field_drops(Place::local(root), ty, &moved);
    }

    // ======================= B2-R9：字段级运行时 drop 标志 =======================
    /// 装字段级候选标志（根已存好初值/参数入口；在根之后分配；`<fflag:#根:名.路径>`，`init_true`；释放延后）。
    fn install_field_flags(
        &mut self,
        root: usize,
        name: &str,
        paths: &[Vec<String>],
        init_true: bool,
    ) {
        for path in paths {
            let key = path.join(".");
            let fname = format!("<fflag:#{root}:{name}.{key}>");
            let f = self.new_local(self.bool_ty, &fname, true);
            self.mark_live(f);
            self.emit(Statement::Assign {
                place: Place::local(f),
                value: Rvalue::Const(ConstValue::Bool(init_true)),
            });
            if let Some(slot) = self.drop_flag_locals.get_mut(f.0 as usize) {
                *slot = true;
            }
            self.field_flags.insert((root as u32, path.clone()), f);
        }
        self.field_flag_roots.insert(root as u32, paths.to_vec());
    }

    /// B2-R16..R21：为动态下标形状（1D 单元/行/子数组、2D 动态单元）下的全部 owned 叶子装
    /// `<fflag:#mir根:名.叶子路径>`（初值 true）；并入 `field_flag_roots`；记录 `dynamic_shapes`。
    fn install_dynamic_shapes(&mut self, root: usize, name: &str, _ty: TyId, shapes: &[DynShape]) {
        let mut leaves: Vec<Vec<String>> = Vec::new();
        for sh in shapes {
            for lp in sh.leaves() {
                if !leaves.contains(&lp) {
                    leaves.push(lp);
                }
            }
        }
        if leaves.is_empty() {
            return;
        }
        let mut existing = self
            .field_flag_roots
            .get(&(root as u32))
            .cloned()
            .unwrap_or_default();
        let missing: Vec<Vec<String>> = leaves
            .iter()
            .filter(|p| !self.field_flags.contains_key(&(root as u32, (*p).clone())))
            .cloned()
            .collect();
        if !missing.is_empty() {
            self.install_field_flags(root, name, &missing, true);
        }
        for p in &leaves {
            if !existing.contains(p) {
                existing.push(p.clone());
            }
        }
        self.field_flag_roots.insert(root as u32, existing);
        self.dynamic_shapes.insert(root as u32, shapes.to_vec());
    }

    /// B2-R16..R21：地点投影 → 动态下标形状匹配：`[静态段*] + Dyn [+ 静态段*] [+ Dyn]`；
    /// 与已登记形状（按 `prefix`/`mid`/`second` 完全匹配）→ (MIR 根, 形状, 动态索引局部按出现顺序)。
    fn dyn_match(&self, p: &Place) -> Option<DynMatch> {
        let root = p.local.0 as usize;
        let shapes = self.dynamic_shapes.get(&(root as u32))?;
        let mut toks: Vec<(bool, String)> = Vec::new();
        let mut idxs: Vec<LocalId> = Vec::new();
        for pr in &p.projections {
            match pr {
                Projection::Field { name, .. } => toks.push((false, name.clone())),
                Projection::Deref { .. } => toks.push((false, "*".to_string())),
                Projection::Index {
                    const_index: Some(i),
                    ..
                } => toks.push((false, format!("#{i}"))),
                Projection::Index {
                    const_index: None,
                    index,
                    ..
                } => {
                    toks.push((true, String::new()));
                    idxs.push(*index);
                }
            }
        }
        for sh in shapes {
            let mut want: Vec<(bool, String)> = Vec::new();
            for i in 0..sh.dims() {
                if i == 0 {
                    for s in &sh.prefix {
                        want.push((false, s.clone()));
                    }
                }
                want.push((true, String::new()));
                for s in &sh.mids[i] {
                    want.push((false, s.clone()));
                }
            }
            if want.len() == toks.len()
                && want
                    .iter()
                    .zip(toks.iter())
                    .all(|(a, b)| a.0 == b.0 && (a.0 || a.1 == b.1))
            {
                return Some(DynMatch {
                    root,
                    shape: sh.clone(),
                    idxs,
                });
            }
        }
        None
    }

    /// B2-R16..R21：发射 `idx == k`（usize 比较，结果存 bool 临时）→ 返回该临时。
    fn emit_idx_eq(&mut self, idx: LocalId, value: u64, idx_ty: TyId) -> LocalId {
        let cmp = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(cmp),
            value: Rvalue::Binary {
                op: BinOp::Eq,
                lhs: Operand::Copy(Place::local(idx)),
                rhs: Operand::Constant(ConstValue::Int { value, ty: idx_ty }),
                ty: self.bool_ty,
            },
        });
        cmp
    }

    /// B2-R16..R23：运行时按实际索引置/清叶子 flag（任意动态维数）：
    /// 递归 `for o in 0..lens[dim]: if idxs[dim]==o { … }`；最内层对每个 owned 叶后缀置/清 flag。
    fn emit_dyn_set(&mut self, root: usize, sh: &DynShape, idxs: &[LocalId], value: bool) {
        if idxs.len() < sh.dims() {
            return;
        }
        let mut fixed: Vec<u64> = Vec::new();
        self.emit_dyn_set_rec(root, sh, idxs, 0, &mut fixed, value);
    }

    fn emit_dyn_set_rec(
        &mut self,
        root: usize,
        sh: &DynShape,
        idxs: &[LocalId],
        dim: usize,
        fixed: &mut Vec<u64>,
        value: bool,
    ) {
        let idx_ty = self
            .locals
            .get(idxs.first().map(|i| i.0 as usize).unwrap_or(0))
            .map(|l| l.ty)
            .unwrap_or(self.ret);
        if dim == sh.dims() {
            for lp in &sh.suffixes {
                let leaf = sh.leaf(fixed, lp);
                if let Some(&flag) = self.field_flags.get(&(root as u32, leaf)) {
                    self.emit(Statement::Assign {
                        place: Place::local(flag),
                        value: Rvalue::Const(ConstValue::Bool(value)),
                    });
                }
            }
            return;
        }
        for o in 0..sh.lens[dim] {
            let cmp = self.emit_idx_eq(idxs[dim], o, idx_ty);
            let then_b = self.new_block();
            let else_b = self.new_block();
            let after = self.new_block();
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(cmp)),
                targets: vec![(0, else_b)],
                otherwise: then_b,
            });
            self.switch_to(then_b);
            fixed.push(o);
            self.emit_dyn_set_rec(root, sh, idxs, dim + 1, fixed, value);
            fixed.pop();
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: after });
            }
            self.switch_to(else_b);
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: after });
            }
            self.switch_to(after);
        }
    }

    /// B2-R16..R23：动态下标赋值的旧值守卫（任意动态维数）——递归 `for o: if idx==o { … }`；
    /// 最内层对实际索引命中的每个 owned 叶子：`switch flag → true: drop(叶子动态地点)`。
    fn emit_dyn_guard_old(&mut self, root: usize, sh: &DynShape, idxs: &[LocalId]) {
        if idxs.len() < sh.dims() {
            return;
        }
        let mut fixed: Vec<u64> = Vec::new();
        self.emit_dyn_guard_old_rec(root, sh, idxs, 0, &mut fixed);
    }

    fn emit_dyn_guard_old_rec(
        &mut self,
        root: usize,
        sh: &DynShape,
        idxs: &[LocalId],
        dim: usize,
        fixed: &mut Vec<u64>,
    ) {
        let idx_ty = self
            .locals
            .get(idxs.first().map(|i| i.0 as usize).unwrap_or(0))
            .map(|l| l.ty)
            .unwrap_or(self.ret);
        if dim == sh.dims() {
            for lp in &sh.suffixes {
                let leaf = sh.leaf(fixed, lp);
                let Some(&flag) = self.field_flags.get(&(root as u32, leaf)) else {
                    continue;
                };
                let drop_b = self.new_block();
                let skip_b = self.new_block();
                let after = self.new_block();
                self.terminate(Terminator::SwitchInt {
                    discriminant: Operand::Copy(Place::local(flag)),
                    targets: vec![(0, skip_b)],
                    otherwise: drop_b,
                });
                self.switch_to(drop_b);
                if let Some(place) = self.build_dyn_leaf_place(root, sh, idxs, lp) {
                    self.emit(Statement::Drop { place });
                }
                if self.current.is_some() {
                    self.terminate(Terminator::Goto { target: after });
                }
                self.switch_to(skip_b);
                if self.current.is_some() {
                    self.terminate(Terminator::Goto { target: after });
                }
                self.switch_to(after);
            }
            return;
        }
        for o in 0..sh.lens[dim] {
            let cmp = self.emit_idx_eq(idxs[dim], o, idx_ty);
            let then_b = self.new_block();
            let else_b = self.new_block();
            let after = self.new_block();
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(cmp)),
                targets: vec![(0, else_b)],
                otherwise: then_b,
            });
            self.switch_to(then_b);
            fixed.push(o);
            self.emit_dyn_guard_old_rec(root, sh, idxs, dim + 1, fixed);
            fixed.pop();
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: after });
            }
            self.switch_to(else_b);
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: after });
            }
            self.switch_to(after);
        }
    }

    /// B2-R16..R23：动态叶子的 Drop 地点——`prefix + (Dyn(idxs[i]) + mids[i])* + lp`
    /// （动态维用实际索引局部；`lp` 内的 `#k`/字段为常量）。`place_key` 含 `#*` → `is_dyn_drop`
    /// 只验不标 moved（旧值析构后紧随赋值重新初始化，不污染后续读）；运行时守卫保证只析构实际命中的叶子。
    fn build_dyn_leaf_place(
        &mut self,
        root: usize,
        sh: &DynShape,
        idxs: &[LocalId],
        lp: &[String],
    ) -> Option<Place> {
        let mut ty = self.locals.get(root)?.ty;
        let mut projections: Vec<Projection> = Vec::new();
        #[derive(Clone)]
        enum PSeg {
            Static(String),
            DynIdx(LocalId),
        }
        let mut segs: Vec<PSeg> = Vec::new();
        for s in &sh.prefix {
            segs.push(PSeg::Static(s.clone()));
        }
        for (m, idx) in sh.mids.iter().zip(idxs.iter()) {
            segs.push(PSeg::DynIdx(*idx));
            for s in m {
                segs.push(PSeg::Static(s.clone()));
            }
        }
        for s in lp {
            segs.push(PSeg::Static(s.clone()));
        }
        for seg in segs {
            match seg {
                PSeg::Static(s) => {
                    if s == "*" {
                        let l_types::TyData::Box(inner) = *self.types.data(ty) else {
                            return None;
                        };
                        projections.push(Projection::Deref { ty: inner });
                        ty = inner;
                        continue;
                    }
                    if let Some(rest) = s.strip_prefix('#') {
                        let idx: u64 = rest.parse().ok()?;
                        let l_types::TyData::Array { elem, len } = *self.types.data(ty) else {
                            return None;
                        };
                        if idx >= len {
                            return None;
                        }
                        let stride = self.types.layout_of(elem).size;
                        let it = self.new_live_temp(self.usize_ty);
                        self.emit(Statement::Assign {
                            place: Place::local(it),
                            value: Rvalue::Const(ConstValue::Int {
                                value: idx,
                                ty: self.usize_ty,
                            }),
                        });
                        projections.push(Projection::Index {
                            elem,
                            stride,
                            index: it,
                            const_index: Some(idx),
                        });
                        ty = elem;
                        continue;
                    }
                    match *self.types.data(ty) {
                        l_types::TyData::Struct(sid) => {
                            let fields = self.types.struct_def(sid)?.fields.clone();
                            let (fi, f) = fields.iter().enumerate().find(|(_, f)| f.name == s)?;
                            let off = self.types.field_offset(ty, fi).unwrap_or(0);
                            projections.push(Projection::Field {
                                name: s.clone(),
                                ty: f.ty,
                                offset: off,
                            });
                            ty = f.ty;
                        }
                        l_types::TyData::Tuple(ref items) => {
                            let i: usize = s.parse().ok()?;
                            let fty = *items.get(i)?;
                            let off = self.types.field_offset(ty, i).unwrap_or(0);
                            projections.push(Projection::Field {
                                name: s.clone(),
                                ty: fty,
                                offset: off,
                            });
                            ty = fty;
                        }
                        _ => return None,
                    }
                }
                PSeg::DynIdx(idx) => {
                    let (bs, t) = strip_box_mir(self.types, ty)?;
                    if !bs.is_empty() {
                        return None; // Box 链已在 prefix/mids 的 `*` 中处理
                    }
                    ty = t;
                    let l_types::TyData::Array { elem, .. } = *self.types.data(ty) else {
                        return None;
                    };
                    let stride = self.types.layout_of(elem).size;
                    projections.push(Projection::Index {
                        elem,
                        stride,
                        index: idx,
                        const_index: None,
                    });
                    ty = elem;
                }
            }
        }
        Some(Place {
            local: LocalId(root as u32),
            projections,
        })
    }

    /// B2-R9：地点被 move → 清「该地点或其祖先被移走」的候选字段 flag。
    fn note_place_moved_field_flags(&mut self, root: &u32, fields: &[String]) {
        let Some(paths) = self.field_flag_roots.get(root).cloned() else {
            return;
        };
        if self.current.is_none() {
            return;
        }
        for path in &paths {
            // 移动 Q：F == Q 或 Q 是 F 的前缀（整棵子树被移走）→ flag=false；
            // 移动后代 Q（F 是 Q 前缀）→ 普通祖先字段仍在，flag 保持 true；但若 F 是
            // 用户 `Drop` 结构体的整体自叶子，后代被移出后整体不再完整 → 自标志也必须清 false，
            // 否则作用域末会整体 Drop 已移出的字段（双析构）。
            let candidate_ty = self.ty_at_field_path(*root, path);
            let user_drop_self = candidate_ty.is_some_and(|t| self.types.has_user_drop(t));
            let descendant_move = fields.len() > path.len() && fields.starts_with(path.as_slice());
            if fields.is_empty()
                || path.as_slice() == fields
                || path.starts_with(fields)
                || (descendant_move && user_drop_self)
            {
                if let Some(&f) = self.field_flags.get(&(*root, path.clone())) {
                    self.emit(Statement::Assign {
                        place: Place::local(f),
                        value: Rvalue::Const(ConstValue::Bool(false)),
                    });
                }
            }
        }
    }

    /// B2-R9：地点被赋值/初始化 → 置「该地点覆盖的候选字段」flag=true。
    fn note_place_initialized_field_flags(&mut self, p: &Place) {
        let (root, path) = self.move_key(p);
        let Some(paths) = self.field_flag_roots.get(&root).cloned() else {
            return;
        };
        if self.current.is_none() {
            return;
        }
        for cand in &paths {
            // 2027-01-02 GL-11i：用户 `Drop` 结构体的整体自标志只由整体赋值/整体初始化置 true；
            // 仅初始化某个字段时不能把它当作整体已存在（否则 `Drop::drop` 会读到未初始化字段）。
            let candidate_user_drop = self
                .ty_at_field_path(root, cand)
                .is_some_and(|t| self.types.has_user_drop(t));
            let descendant_init = path.len() > cand.len() && path.starts_with(cand);
            if descendant_init && candidate_user_drop {
                continue;
            }
            // 赋值 Q：F == Q；F 是 Q 前缀（祖先仍在）；Q 是 F 前缀（子树整体重赋值 → 后代有值）。
            if cand.as_slice() == path.as_slice()
                || path.starts_with(cand)
                || cand.starts_with(&path)
            {
                self.leaf_may.insert((root, cand.clone()));
                if let Some(&f) = self.field_flags.get(&(root, cand.clone())) {
                    self.emit(Statement::Assign {
                        place: Place::local(f),
                        value: Rvalue::Const(ConstValue::Bool(true)),
                    });
                }
            }
        }
    }

    /// B2-R12：未初始化根（全叶模式）的叶守卫析构——只对 `cands`（可能已初始化的叶）发守卫：
    /// 内部聚合（Struct/Tuple/Array）递归；叶（owned 非聚合）在 cands 中 → `switch flag → drop(leaf)`；
    /// 不在 cands 的叶（从未初始化）→ 跳过；**不做任何静态 Drop**（叶 flag 是唯一真值）。
    fn emit_leaf_guarded_drops(
        &mut self,
        place: Place,
        ty: TyId,
        root: u32,
        rel: &[String],
        cands: &[Vec<String>],
    ) {
        if !cands.iter().any(|c| c.starts_with(rel)) {
            return;
        }
        // 2027-01-02 GL-11i：叶子候选本身是用户 `Drop` 结构体时，整体自标志为 true
        // 才整体 Drop（运行用户析构与字段 glue）；为 false（部分初始化/字段已移出）则
        // 去掉自候选后只按剩余 owned 字段的叶标志递归析构。
        if cands.iter().any(|c| c.as_slice() == rel) && self.types.has_user_drop(ty) {
            let Some(&flag) = self.field_flags.get(&(root, rel.to_vec())) else {
                return;
            };
            let child_cands: Vec<Vec<String>> = cands
                .iter()
                .filter(|c| c.as_slice() != rel)
                .cloned()
                .collect();
            let then_b = self.new_block();
            let else_b = self.new_block();
            let after = self.new_block();
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(flag)),
                targets: vec![(0, else_b)],
                otherwise: then_b,
            });
            self.switch_to(then_b);
            if self.types.data(ty).needs_drop(self.types) {
                self.emit(Statement::Drop {
                    place: place.clone(),
                });
            }
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: after });
            }
            self.switch_to(else_b);
            if self.current.is_some() {
                self.emit_leaf_guarded_drops(place, ty, root, rel, &child_cands);
            }
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: after });
            }
            self.switch_to(after);
            return;
        }
        match *self.types.data(ty) {
            l_types::TyData::Struct(sid) => {
                let Some(fields) = self.types.struct_def(sid).map(|d| d.fields.clone()) else {
                    return;
                };
                for idx in (0..fields.len()).rev() {
                    let f = &fields[idx];
                    let mut child_rel = rel.to_vec();
                    child_rel.push(f.name.clone());
                    if !cands.iter().any(|c| c.starts_with(&child_rel)) {
                        continue;
                    }
                    let off = self.types.field_offset(ty, idx).unwrap_or(0);
                    let mut fplace = place.clone();
                    fplace.projections.push(Projection::Field {
                        name: f.name.clone(),
                        ty: f.ty,
                        offset: off,
                    });
                    self.emit_leaf_guarded_drops(fplace, f.ty, root, &child_rel, cands);
                }
            }
            l_types::TyData::Tuple(ref items) => {
                let items = items.clone();
                for idx in (0..items.len()).rev() {
                    let seg = idx.to_string();
                    let mut child_rel = rel.to_vec();
                    child_rel.push(seg.clone());
                    if !cands.iter().any(|c| c.starts_with(&child_rel)) {
                        continue;
                    }
                    let fty = items[idx];
                    let off = self.types.field_offset(ty, idx).unwrap_or(0);
                    let mut fplace = place.clone();
                    fplace.projections.push(Projection::Field {
                        name: seg,
                        ty: fty,
                        offset: off,
                    });
                    self.emit_leaf_guarded_drops(fplace, fty, root, &child_rel, cands);
                }
            }
            l_types::TyData::Array { elem, len } => {
                let stride = self.types.layout_of(elem).size;
                for idx in (0..len).rev() {
                    let seg = format!("#{idx}");
                    let mut child_rel = rel.to_vec();
                    child_rel.push(seg);
                    if !cands.iter().any(|c| c.starts_with(&child_rel)) {
                        continue;
                    }
                    let eplace = self.array_elem_place(&place, elem, stride, idx);
                    self.emit_leaf_guarded_drops(eplace, elem, root, &child_rel, cands);
                }
            }
            _ => {
                if !cands.iter().any(|c| c.as_slice() == rel) {
                    return;
                }
                let Some(&flag) = self.field_flags.get(&(root, rel.to_vec())) else {
                    return;
                };
                let then_b = self.new_block();
                let else_b = self.new_block();
                let after = self.new_block();
                self.terminate(Terminator::SwitchInt {
                    discriminant: Operand::Copy(Place::local(flag)),
                    targets: vec![(0, else_b)],
                    otherwise: then_b,
                });
                self.switch_to(then_b);
                if self.types.data(ty).needs_drop(self.types) {
                    self.emit(Statement::Drop { place });
                }
                if self.current.is_some() {
                    self.terminate(Terminator::Goto { target: after });
                }
                self.switch_to(else_b);
                if self.current.is_some() {
                    self.terminate(Terminator::Goto { target: after });
                }
                self.switch_to(after);
            }
        }
    }

    /// B2-R9：递归守卫析构——`rel` 是当前地点相对根的路径；候选路径 F 处按 F 的 flag 守卫：
    /// true → 析构该子树（候选后代各自再守卫、静态已 move 后代跳过）；false → 跳过。
    /// 非候选部分按静态 `moved` 逆序析构（祖先整根已 move 的子树跳过）。
    fn emit_guarded_field_drops(
        &mut self,
        place: Place,
        ty: TyId,
        root: u32,
        rel: &[String],
        moved: &[Vec<String>],
        cands: &[Vec<String>],
    ) {
        // 祖先整根已 move → 整棵消失（移动祖先时已清后代 flag）。
        if moved
            .iter()
            .any(|m| m.len() < rel.len() && rel.starts_with(m.as_slice()))
        {
            return;
        }
        if cands.iter().any(|c| c.as_slice() == rel) {
            let Some(&flag) = self.field_flags.get(&(root, rel.to_vec())) else {
                return;
            };
            let then_b = self.new_block();
            let else_b = self.new_block();
            let after = self.new_block();
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(flag)),
                targets: vec![(0, else_b)],
                otherwise: then_b,
            });
            self.switch_to(then_b);
            // 该节点自身（及祖先）的静态 moved 是条件 move 的并集，不代表本路径；guard=true 时忽略。
            let sub_moved: Vec<Vec<String>> = moved
                .iter()
                .filter(|m| !rel.starts_with(m.as_slice()))
                .cloned()
                .collect();
            // 2027-01-02 GL-11i：候选节点本身带用户 `Drop`、且无更深候选/已移走子路径时，
            // guard=true 表示该节点整体仍然存在 → 必须 Drop 节点本身（运行用户析构与字段 glue）。
            // 旧路径只递归子字段，像 `impl Drop for Inner { .. }` 且字段全标量的 `p.a` 不会析构（泄漏）。
            let deeper_cand = cands
                .iter()
                .any(|c| c.len() > rel.len() && c.starts_with(rel));
            let moved_below = sub_moved
                .iter()
                .any(|m| m.len() > rel.len() && m.starts_with(rel));
            if self.types.has_user_drop(ty) && !deeper_cand && !moved_below {
                if self.types.data(ty).needs_drop(self.types) {
                    self.emit(Statement::Drop { place });
                }
            } else {
                self.emit_guarded_children(place, ty, root, rel, &sub_moved, cands);
            }
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: after });
            }
            self.switch_to(else_b);
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: after });
            }
            self.switch_to(after);
            return;
        }
        // 非候选：自身整根已 move → 跳过（调用方一般已判；这里兜底）。
        if !rel.is_empty() && moved.iter().any(|m| m.as_slice() == rel) {
            return;
        }
        self.emit_guarded_children(place, ty, root, rel, moved, cands);
    }

    /// B2-R9：逐子节点（Struct/Tuple/Array 逆序）决定：跳过 / 静态 Drop / 递归守卫。
    fn emit_guarded_children(
        &mut self,
        place: Place,
        ty: TyId,
        root: u32,
        rel: &[String],
        moved: &[Vec<String>],
        cands: &[Vec<String>],
    ) {
        match *self.types.data(ty) {
            l_types::TyData::Struct(sid) => {
                let Some(fields) = self.types.struct_def(sid).map(|d| d.fields.clone()) else {
                    return;
                };
                for idx in (0..fields.len()).rev() {
                    let f = &fields[idx];
                    let mut child_rel = rel.to_vec();
                    child_rel.push(f.name.clone());
                    let off = self.types.field_offset(ty, idx).unwrap_or(0);
                    let mut fplace = place.clone();
                    fplace.projections.push(Projection::Field {
                        name: f.name.clone(),
                        ty: f.ty,
                        offset: off,
                    });
                    self.emit_guarded_child(fplace, f.ty, root, &child_rel, moved, cands);
                }
            }
            l_types::TyData::Tuple(ref items) => {
                let items = items.clone();
                for idx in (0..items.len()).rev() {
                    let seg = idx.to_string();
                    let mut child_rel = rel.to_vec();
                    child_rel.push(seg.clone());
                    let fty = items[idx];
                    let off = self.types.field_offset(ty, idx).unwrap_or(0);
                    let mut fplace = place.clone();
                    fplace.projections.push(Projection::Field {
                        name: seg,
                        ty: fty,
                        offset: off,
                    });
                    self.emit_guarded_child(fplace, fty, root, &child_rel, moved, cands);
                }
            }
            l_types::TyData::Array { elem, len } => {
                let stride = self.types.layout_of(elem).size;
                for idx in (0..len).rev() {
                    let seg = format!("#{idx}");
                    let mut child_rel = rel.to_vec();
                    child_rel.push(seg);
                    let eplace = self.array_elem_place(&place, elem, stride, idx);
                    self.emit_guarded_child(eplace, elem, root, &child_rel, moved, cands);
                }
            }
            // B2-R10：Box 自有堆解引用——`*` 子节点（place+Deref）守卫/静态析构；之后释放外壳（`free(ptr)`）。
            // 无候选/无 moved 涉及 `*` 子树 → 整棵 Drop（drop glue 释放堆 + 内层）。
            l_types::TyData::Box(inner) => {
                let mut star_rel = rel.to_vec();
                star_rel.push("*".to_string());
                let cand_below = cands
                    .iter()
                    .any(|c| c.len() >= star_rel.len() && c.starts_with(&star_rel));
                let moved_below = moved
                    .iter()
                    .any(|m| m.starts_with(&star_rel) || m.starts_with(rel));
                if !cand_below && !moved_below {
                    if self.types.data(ty).needs_drop(self.types) {
                        self.emit(Statement::Drop { place });
                    }
                    return;
                }
                let mut inner_place = place.clone();
                inner_place
                    .projections
                    .push(Projection::Deref { ty: inner });
                self.emit_guarded_child(inner_place, inner, root, &star_rel, moved, cands);
                // 释放外壳：`free(ptr)`（Box 本体重仍在：调用方已判 moved 整棵/祖先 moved）。
                let unit = self.new_live_temp(self.unit_ty);
                self.emit(Statement::Assign {
                    place: Place::local(unit),
                    value: Rvalue::Free {
                        ptr: Operand::Copy(place),
                        ret: self.unit_ty,
                    },
                });
            }
            _ => {
                if self.types.data(ty).needs_drop(self.types) {
                    self.emit(Statement::Drop { place });
                }
            }
        }
    }

    /// B2-R9：单个子节点——祖先/自身整根 moved 跳过；无候选/无 moved 后代 → 静态 Drop；否则递归守卫。
    #[allow(clippy::too_many_arguments)]
    fn emit_guarded_child(
        &mut self,
        child_place: Place,
        child_ty: TyId,
        _root: u32,
        child_rel: &[String],
        moved: &[Vec<String>],
        cands: &[Vec<String>],
    ) {
        // 祖先（严格前缀）已 move → 整棵跳过
        if moved
            .iter()
            .any(|m| m.len() < child_rel.len() && child_rel.starts_with(m.as_slice()))
        {
            return;
        }
        let child_is_cand = cands.iter().any(|c| c.as_slice() == child_rel);
        if !child_is_cand && moved.iter().any(|m| m.as_slice() == child_rel) {
            return; // 整棵移走（候选后代也随祖先消失；移动祖先时 flag 已清）
        }
        let cand_below = cands.iter().any(|c| c.starts_with(child_rel));
        let moved_below = moved.iter().any(|m| m.starts_with(child_rel));
        if !cand_below && !moved_below {
            if self.types.data(child_ty).needs_drop(self.types) {
                self.emit(Statement::Drop { place: child_place });
            }
        } else {
            self.emit_guarded_field_drops(child_place, child_ty, _root, child_rel, moved, cands);
        }
    }

    /// R19：运行时 drop 标志守卫析构（`switch flag { 0 → else(静态字段) ; 1 → then(剩余整体字段) }`）。
    /// 不改变静态 `initialized`/`moved`/`may_init` 状态（后续语句继续在 `after` 块降级）。
    fn emit_flag_guarded_drop(&mut self, i: usize, flag: LocalId) {
        let then_b = self.new_block();
        let else_b = self.new_block();
        let after = self.new_block();
        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(flag)),
            targets: vec![(0, else_b)],
            otherwise: then_b,
        });
        self.switch_to(then_b);
        self.emit_remaining_drops_forced(i);
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: after });
        }
        self.switch_to(else_b);
        self.emit_init_field_drops(i);
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: after });
        }
        self.switch_to(after);
    }

    /// B2-R4：整根守卫析构——`flag=true → Drop 整根`；`flag=false → （else_init_fields ? 静态已初始化字段析构 : 无）`。
    /// 用于候选根（无字段 move，整根语义）与 R19 未初始化根的混合路径。
    fn emit_flag_guarded_drop_whole(&mut self, i: usize, flag: LocalId, else_init_fields: bool) {
        let then_b = self.new_block();
        let else_b = self.new_block();
        let after = self.new_block();
        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(flag)),
            targets: vec![(0, else_b)],
            otherwise: then_b,
        });
        self.switch_to(then_b);
        if self.types.data(self.locals[i].ty).needs_drop(self.types) {
            self.emit(Statement::Drop {
                place: Place::local(LocalId(i as u32)),
            });
        }
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: after });
        }
        self.switch_to(else_b);
        if else_init_fields {
            self.emit_init_field_drops(i);
        }
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: after });
        }
        self.switch_to(after);
    }

    /// R19：按 `moved` 状态析构「整体已初始化」的根局部剩余字段（不做 initialized 检查；用于 drop 标志 true 路径）。
    fn emit_remaining_drops_forced(&mut self, i: usize) {
        let root = LocalId(i as u32);
        let mut moved: Vec<Vec<String>> = self
            .moved
            .iter()
            .filter(|(r, _)| *r == i as u32)
            .map(|(_, f)| f.clone())
            .collect();
        if moved.iter().any(|f| f.is_empty()) {
            return;
        }
        let ty = self.locals[i].ty;
        if moved.is_empty() {
            if self.types.data(ty).needs_drop(self.types) {
                self.emit(Statement::Drop {
                    place: Place::local(root),
                });
            }
            return;
        }
        moved.sort();
        self.emit_field_drops(Place::local(root), ty, &moved);
    }

    /// R19：整体初始化完成（含字段齐升级）→ `may_init=true`；若带 drop 标志则发 `flag = true`。
    fn mark_root_init_flag(&mut self, root: usize) {
        if root >= self.may_init.len() {
            return;
        }
        self.may_init[root] = true;
        if let Some(slot) = self.flag_def_false.get_mut(root) {
            *slot = false;
        }
        if let Some(flag) = self.init_flags.get(root).copied().flatten() {
            self.emit(Statement::Assign {
                place: Place::local(flag),
                value: Rvalue::Const(ConstValue::Bool(true)),
            });
        }
    }

    /// R7/R9：地点是否已初始化——整根已初始化，或（**仅 Field 投影**时）字段路径被已初始化祖先键覆盖。
    /// 非 Field 投影（`*r`/下标/切片）保守按根判断；`*r` 的根是引用局部（已初始化）。
    fn is_initialized(&self, p: &Place) -> bool {
        let root = p.local.0 as usize;
        if self.initialized.get(root).copied().unwrap_or(true) {
            return true;
        }
        let (r, path) = self.move_key(p);
        if r != p.local.0 || path.is_empty() {
            return false;
        }
        let Some(set) = self.init_fields.get(root) else {
            return true;
        };
        set.iter().any(|k| path.starts_with(k))
    }

    /// R9/R12：未初始化诊断的字段/元素后缀（根局部无路径时为空串）。
    /// 纯字段：`（字段 `x` 未初始化）`；含数组元素：`（元素 `arr[0]` 未初始化）`（根名+路径渲染）。
    fn uninit_field_note(&self, p: &Place) -> String {
        let (r, path) = self.move_key(p);
        if r != p.local.0 || path.is_empty() {
            return String::new();
        }
        let has_idx = path.iter().any(|s| s.starts_with('#'));
        let mut out = String::new();
        if has_idx && path[0].starts_with('#') {
            out.push_str(&self.uninit_name(p));
        }
        for seg in &path {
            if let Some(rest) = seg.strip_prefix('#') {
                out.push('[');
                out.push_str(rest);
                out.push(']');
            } else {
                if !out.is_empty() {
                    out.push('.');
                }
                out.push_str(seg);
            }
        }
        if has_idx {
            format!("（元素 `{out}` 未初始化）")
        } else {
            format!("（字段 `{out}` 未初始化）")
        }
    }

    /// R9：字段路径 → 类型（结构体字段；R12 起数组元素 `#i` 也支持；用于升级/字段级析构）。
    fn ty_at_field_path(&self, root: u32, path: &[String]) -> Option<TyId> {
        let mut ty = self.locals.get(root as usize)?.ty;
        for name in path {
            // R18：Box 自有堆解引用段 `*` → 指向值类型。
            if name == "*" {
                let l_types::TyData::Box(inner) = *self.types.data(ty) else {
                    return None;
                };
                ty = inner;
                continue;
            }
            if let Some(rest) = name.strip_prefix('#') {
                let idx: u64 = rest.parse().ok()?;
                let l_types::TyData::Array { elem, len } = *self.types.data(ty) else {
                    return None;
                };
                if idx >= len {
                    return None;
                }
                ty = elem;
                continue;
            }
            let l_types::TyData::Struct(sid) = *self.types.data(ty) else {
                return None;
            };
            let def = self.types.struct_def(sid)?;
            let f = def.fields.iter().find(|f| &f.name == name)?;
            ty = f.ty;
        }
        Some(ty)
    }

    /// R12：一个聚合类型的直接子路径段（结构体字段名 / 数组 `#0..#len-1`）；其它类型 None。
    fn child_segments(&self, ty: TyId) -> Option<Vec<String>> {
        match self.types.data(ty) {
            l_types::TyData::Struct(sid) => self
                .types
                .struct_def(*sid)
                .map(|d| d.fields.iter().map(|f| f.name.clone()).collect()),
            l_types::TyData::Array { len, .. } => {
                Some((0..*len).map(|i| format!("#{i}")).collect())
            }
            // R18：Box 的子路径只有 `*`（指向值整体）；`*` 之后按内层类型继续合并。
            l_types::TyData::Box(_) => Some(vec!["*".to_string()]),
            _ => None,
        }
    }

    /// R9：赋值到字段/整体后记录「已初始化」——字段加入规范化集合；所有字段齐则升级为整根已初始化。
    fn mark_place_initialized(&mut self, p: &Place) {
        // B4-R1（GAP-25 P0）：简单整根局部已初始化且无动态形状/字段 flag 候选时的快速路径——
        // 旧路径先 `dyn_match` + `note_place_initialized_field_flags`（`move_key`+HashMap）再回落
        // `mark_root_init_flag`；纯标量函数 40k 次赋值（readall）每次多 2 次 HashMap + move_key。
        {
            let root = p.local.0 as usize;
            if p.projections.is_empty()
                && self.initialized.get(root).copied().unwrap_or(true)
                && !self.dynamic_shapes.contains_key(&(root as u32))
                && !self.field_flag_roots.contains_key(&(root as u32))
            {
                self.mark_root_init_flag(root);
                return;
            }
        }
        // B2-R16..R21：动态下标赋值只置**实际叶子/行/单元** flag=true（不置全部；静态 moved 通配保留）。
        if let Some(m) = self.dyn_match(p) {
            self.emit_dyn_set(m.root, &m.shape, &m.idxs, true);
            return;
        }
        // B2-R9：写入/初始化字段（或整根）→ 覆盖到的候选字段 flag=true。
        self.note_place_initialized_field_flags(p);
        let root = p.local.0 as usize;
        if self.initialized.get(root).copied().unwrap_or(true) {
            // R19：已整体初始化（可能刚被显式 drop 后重新赋值）→ 整体赋值要重新置 flag=true。
            if p.projections.is_empty() {
                self.mark_root_init_flag(root);
            }
            return;
        }
        let (r, path) = self.move_key(p);
        if r != p.local.0 || path.is_empty() {
            // 整个根赋值（无投影）→ 整根已初始化；带非字段投影（`*r`、`arr[i]`、Box 字段）且根未整体初始化
            // 时保守不动（`h.arr[i] = v` 不能让未初始化的 h 整根变已初始化）。
            if p.projections.is_empty() {
                self.initialized[root] = true;
                if let Some(s) = self.init_fields.get_mut(root) {
                    s.clear();
                }
                self.mark_root_init_flag(root);
            }
            return;
        }
        if self.init_fields.len() < self.locals.len() {
            self.init_fields
                .resize(self.locals.len(), std::collections::HashSet::new());
        }
        {
            let set = &mut self.init_fields[root];
            // 已被祖先键覆盖（子树全初始化）→ 仍全初始化，保持。
            if set.iter().any(|k| path.starts_with(k)) {
                return;
            }
            // 新路径覆盖其子孙键（子树重新整体赋值/首次赋值）。
            set.retain(|k| !k.starts_with(&path));
            let assigned_path = path.clone();
            set.insert(path);
            self.upgrade_init(LocalId(root as u32));
            // R19：字段齐 → 升级为整根已初始化：置 may_init/flag=true（后续按整体值析构）。
            if self.initialized.get(root).copied().unwrap_or(false) {
                self.mark_root_init_flag(root);
            }
            // 2027-01-02 GL-11i：用户 Drop 结构体逐字段初始化齐备后，补置整体自标志。
            self.mark_user_drop_self_flags(root, &assigned_path);
            return;
        }
    }

    /// 2027-01-02 GL-11i：某字段赋值后，若“用户 `Drop` 结构体的整体自叶子”已被
    /// `upgrade_init` 判定为完整初始化（`init_fields` 中有覆盖它的键/祖先键），补发 flag=true。
    /// 只处理严格后代赋值（整体赋值路径已在 `note_place_initialized_field_flags` 内置 true）；
    /// 有该子树/祖先 moved 时跳过（防止部分移出后误运行用户 Drop）。
    fn mark_user_drop_self_flags(&mut self, root: usize, assigned: &[String]) {
        let Some(paths) = self.field_flag_roots.get(&(root as u32)).cloned() else {
            return;
        };
        if self.current.is_none() {
            return;
        }
        let whole = self.initialized.get(root).copied().unwrap_or(true);
        for path in paths {
            if !(assigned.len() > path.len() && assigned.starts_with(&path)) {
                continue;
            }
            let Some(ty) = self.ty_at_field_path(root as u32, &path) else {
                continue;
            };
            if !self.types.has_user_drop(ty) {
                continue;
            }
            let Some(&flag) = self.field_flags.get(&(root as u32, path.clone())) else {
                continue;
            };
            let ready = whole
                || self
                    .init_fields
                    .get(root)
                    .is_some_and(|set| set.iter().any(|k| path.starts_with(k)));
            if !ready {
                continue;
            }
            let moved = self
                .moved
                .iter()
                .any(|(r, f)| *r == root as u32 && (f.starts_with(&path) || path.starts_with(f)));
            if moved {
                continue;
            }
            // 作用域末 all-leaf 根按 `leaf_may` 过滤要发守卫的候选；自叶子标记为可能初始化，
            // 否则即使运行期 flag=true 也不会生成整体 Drop 守卫。
            self.leaf_may.insert((root as u32, path.clone()));
            self.emit(Statement::Assign {
                place: Place::local(flag),
                value: Rvalue::Const(ConstValue::Bool(true)),
            });
        }
    }

    /// R9：自底向上把「所有字段都已初始化」的子树合并为父路径；根全齐 → `initialized[root]=true`。
    fn upgrade_init(&mut self, root: LocalId) {
        let ridx = root.0 as usize;
        loop {
            if self.initialized.get(ridx).copied().unwrap_or(true) {
                return;
            }
            let keys: Vec<Vec<String>> = self
                .init_fields
                .get(ridx)
                .map(|s| s.iter().cloned().collect())
                .unwrap_or_default();
            if keys.is_empty() {
                return;
            }
            let mut parents: Vec<Vec<String>> = vec![Vec::new()];
            for k in &keys {
                for i in 1..k.len() {
                    parents.push(k[..i].to_vec());
                }
            }
            parents.sort_by_key(|p| std::cmp::Reverse(p.len()));
            parents.dedup();
            let mut progressed = false;
            for parent in parents {
                let Some(ty) = self.ty_at_field_path(root.0, &parent) else {
                    continue;
                };
                // R12：结构体按字段、数组按元素 `#0..#len-1` 合并（都齐 → 父路径/整根）。
                let Some(children) = self.child_segments(ty) else {
                    continue;
                };
                if children.is_empty() {
                    continue;
                }
                let all = children.iter().all(|f| {
                    let mut p = parent.clone();
                    p.push(f.clone());
                    self.init_fields[ridx].contains(&p)
                });
                if all {
                    for f in &children {
                        let mut p = parent.clone();
                        p.push(f.clone());
                        self.init_fields[ridx].remove(&p);
                    }
                    if parent.is_empty() {
                        self.initialized[ridx] = true;
                        self.init_fields[ridx].clear();
                    } else {
                        self.init_fields[ridx].insert(parent);
                    }
                    progressed = true;
                    break;
                }
            }
            if !progressed {
                return;
            }
        }
    }

    /// R8/R9：恢复循环/分支前的初始化状态（整根 + 字段集合），并把之后新建的局部补 false/空集
    /// （保持两个向量与 `locals` 等长——否则 `new_local` push 会错位 / 直接下标越界）。
    fn reset_init(&mut self, snap: &[bool], snap_fields: &InitFieldsSnap) {
        self.initialized = snap.to_vec();
        self.initialized.resize(self.locals.len(), false);
        self.init_fields = snap_fields.to_vec();
        self.init_fields
            .resize(self.locals.len(), std::collections::HashSet::new());
    }

    /// R8：未初始化诊断的局部名。
    fn uninit_name(&self, p: &Place) -> String {
        self.locals
            .get(p.local.0 as usize)
            .map(|l| l.name.clone())
            .unwrap_or_default()
    }

    /// R8：未初始化使用诊断（E-UNINIT-USE）。
    fn uninit_diag(&mut self, p: &Place, span: l_frontend::Span, msg: String) {
        let _ = p;
        self.diags.push(
            Diagnostic::error(codes::UNINIT_USE, span, msg).with_help(
                "`let mut x: T` 后先 `x = ...`（或 `let x = ...`）；may-init（条件/循环内首次初始化）的读仍须静态确定已初始化\
                 （作用域末会按 drop 标志自动析构，不泄漏）；字段级循环携带初始化需先在循环外整体初始化",
            ),
        );
    }

    /// R8：读地点前检查已初始化（根局部未初始化 → 拒绝；部分初始化聚合保守拒绝）。
    fn uninit_read_ok(&mut self, p: &Place, span: l_frontend::Span) -> bool {
        if self.is_initialized(p) {
            return true;
        }
        let n = self.uninit_name(p);
        let note = self.uninit_field_note(p);
        self.uninit_diag(
            p,
            span,
            format!("读取未初始化的局部 `{n}`{note}：先初始化该字段或整体赋值后再用"),
        );
        false
    }

    /// R7：目标路径（或祖先）已被 move 走 → 旧值不存在，不能析构。
    fn place_path_moved(&self, p: &Place) -> bool {
        let key = self.move_key(p);
        self.moved
            .iter()
            .any(|(r, f)| *r == key.0 && key.1.starts_with(f))
    }

    /// R7（GL-04a/GL-11c）：赋值/替换前析构旧值。
    ///
    /// - 目标类型不需要析构（Copy）→ 无操作；
    /// - 目标未初始化（`let mut s: T` 后首次赋值）→ 无操作；
    /// - 整体局部 → 复用 `emit_remaining_drops`（部分 move 时只析构未移走字段；整根/祖先已 move → 跳过）；
    /// - 字段/下标/解引用目标 → 未移走则 `Drop { place: target }`（`*r` 经 `place_addr` 从指针加载地址后调 glue）。
    fn drop_old_for_assign(&mut self, target: &Place) {
        if !self.place_needs_drop(target) {
            return;
        }
        // B2-R16..R21：动态下标赋值（1D 单元/行/子数组、2D 动态单元）→ 旧叶子按 flag 运行时守卫析构
        // （`for o: if i==o { for k: if j==k { flag[o,k] → drop 叶子 } }`；行/子数组覆盖清该行全部叶子）。
        if let Some(m) = self.dyn_match(target) {
            self.emit_dyn_guard_old(m.root, &m.shape, &m.idxs);
            return;
        }
        if target.projections.is_empty() {
            let root = target.local.0 as usize;
            // B2-R12：未初始化声明根（全叶标志）→ 旧值按叶 flag 守卫（未初始化叶 skip；已初始化/move 由 flag 决定）。
            if self.all_leaf_roots.contains(&(root as u32)) {
                if self
                    .moved
                    .iter()
                    .any(|(r, f)| *r == root as u32 && f.is_empty())
                {
                    return;
                }
                // 静态全字段初始化且无字段 move → 旧值整根 Drop 等价（保持旧 MIR 形状）→ 落到 R19 路径。
                if !self.leaf_whole_safe(root) {
                    let maybe_prev_iter = self
                        .loop_local_marks
                        .last()
                        .is_some_and(|&mark| root < mark);
                    if let Some(leaves) = self.field_flag_roots.get(&(root as u32)).cloned() {
                        let cands: Vec<Vec<String>> = leaves
                            .into_iter()
                            .filter(|p| {
                                maybe_prev_iter || self.leaf_may.contains(&(root as u32, p.clone()))
                            })
                            .collect();
                        if !cands.is_empty() {
                            let ty = self.locals[root].ty;
                            self.emit_leaf_guarded_drops(
                                Place::local(LocalId(root as u32)),
                                ty,
                                root as u32,
                                &[],
                                &cands,
                            );
                        }
                    }
                    return;
                }
            }
            // R19/R21：带 drop 标志 → 旧值按运行时 flag 守卫析构。
            // R21（独立评审 P1 修复）：旧代码只在 `may_init[root]` 已为真时才发守卫；循环体内**首次**赋值的
            // 降级点上 `may_init` 仍是 false（循环后并集才知道可能初始化），于是 `for i in 0..3 { s = ... }`
            // 每轮覆盖都不析构旧值（只 drop 最后一轮 → 泄漏 n-1 个值）。
            // 守卫条件：`may_init` 为真 **或** 目标声明在当前循环之外（循环前几轮可能已把 flag 置 true）。
            // 非循环的首次赋值（`if c { s = ... }`、数组整根覆盖等）此时 flag 必为 false，仍走静态字段析构——
            // 避免在 MIR 里留下永远走不到的“旧值 drop”分支（R21 首版无条件守卫会破坏 array_init 等 MIR 计数断言）。
            if let Some(flag) = self.init_flags.get(root).copied().flatten() {
                if self.flag_def_false.get(root).copied().unwrap_or(false) {
                    return; // B2-R4：旧值已被顶层整根移走/显式 drop → 无旧值可析构（不必发守卫）
                }
                let is_value_flag = self
                    .flag_value_present
                    .get(flag.0 as usize)
                    .copied()
                    .unwrap_or(false);
                if is_value_flag {
                    // B2-R4 候选根：旧值存在与否只看运行期 flag（整根语义）→ 守卫（true → Drop 旧值）。
                    self.emit_flag_guarded_drop_whole(root, flag, false);
                    return;
                }
                let root_moved = self
                    .moved
                    .iter()
                    .any(|(r, f)| *r == root as u32 && f.is_empty());
                let field_moved = self
                    .moved
                    .iter()
                    .any(|(r, f)| *r == root as u32 && !f.is_empty());
                let maybe_prev_iter = self
                    .loop_local_marks
                    .last()
                    .is_some_and(|&mark| root < mark);
                if root_moved {
                    if field_moved {
                        return; // 旧保守路径（字段级混合仍未做）
                    }
                    // 混合路径：某路径整根移走（flag=false）→ 旧值按 flag 守卫整根析构。
                    if self.may_init.get(root).copied().unwrap_or(false) || maybe_prev_iter {
                        self.emit_flag_guarded_drop_whole(root, flag, true);
                    } else {
                        self.emit_init_field_drops(root);
                    }
                    return;
                }
                if self.may_init.get(root).copied().unwrap_or(false) || maybe_prev_iter {
                    self.emit_flag_guarded_drop(root, flag);
                } else {
                    self.emit_init_field_drops(root);
                }
                return;
            }
            // R9：根未整体初始化但已有字段初始化 → 只析构已初始化字段（旧值），不清未初始化字段。
            if !self.is_initialized(target) {
                self.emit_init_field_drops(target.local.0 as usize);
                return;
            }
            self.emit_remaining_drops(target.local.0 as usize);
            return;
        }
        // B2-R9：目标在字段级候选树内（条件 move/读/写）→ 旧值按运行期 flag 守卫析构（跳过后再赋值；否则双 free）。
        let fkey = self.move_key(target);
        if let Some(cands) = self.field_flag_roots.get(&fkey.0).cloned() {
            if !fkey.1.is_empty() && cands.iter().any(|c| c.starts_with(&fkey.1)) {
                let ty = self.place_ty(target).unwrap_or(self.ret);
                if self.all_leaf_roots.contains(&fkey.0) {
                    // 全叶根：只为「可能初始化过」的目标叶发旧值守卫；从未初始化 → 无旧值。
                    let maybe_prev_iter = self
                        .loop_local_marks
                        .last()
                        .is_some_and(|&mark| (fkey.0 as usize) < mark);
                    let cands: Vec<Vec<String>> = cands
                        .into_iter()
                        .filter(|c| {
                            c.starts_with(&fkey.1)
                                && (maybe_prev_iter || self.leaf_may.contains(&(fkey.0, c.clone())))
                        })
                        .collect();
                    if !cands.is_empty() {
                        self.emit_leaf_guarded_drops(target.clone(), ty, fkey.0, &fkey.1, &cands);
                    }
                    return;
                }
                let moved: Vec<Vec<String>> = self
                    .moved
                    .iter()
                    .filter(|(r, _)| *r == fkey.0)
                    .map(|(_, f)| f.clone())
                    .collect();
                self.emit_guarded_field_drops(target.clone(), ty, fkey.0, &fkey.1, &moved, &cands);
                return;
            }
        }
        if !self.is_initialized(target) {
            return;
        }
        if self.place_path_moved(target) {
            return;
        }
        // R18：目标子树**部分**已移出（`let s = b.s; *b = H(..)`、`let t = h.s.x; h.s = new`）→
        // 只析构剩余字段（整根 Drop 会重复析构已移走字段 → 双 free）。剩余字段析构后由后续赋值重新初始化。
        let key = self.move_key(target);
        let desc: Vec<Vec<String>> = self
            .moved
            .iter()
            .filter(|(r, f)| *r == key.0 && f.len() > key.1.len() && f.starts_with(&key.1))
            .map(|(_, f)| f[key.1.len()..].to_vec())
            .collect();
        if !desc.is_empty() {
            let ty = self.place_ty(target).unwrap_or(self.ret);
            self.emit_field_drops(target.clone(), ty, &desc);
            return;
        }
        self.emit(Statement::Drop {
            place: target.clone(),
        });
    }

    /// R9：根局部未整体初始化时，按字段级跟踪只析构**已初始化**字段（逆声明序；跳过已移走字段）。
    fn emit_init_field_drops(&mut self, i: usize) {
        let Some(keys) = self.init_fields.get(i).cloned() else {
            return;
        };
        if keys.is_empty() {
            return;
        }
        // R12：整根已被移走（动态下标移出/整根 move）→ 不再析构任何元素（保守防双 free）。
        if self
            .moved
            .iter()
            .any(|(r, f)| *r == i as u32 && f.is_empty())
        {
            return;
        }
        let mut keys: Vec<Vec<String>> = keys.into_iter().collect();
        keys.sort();
        let root = LocalId(i as u32);
        let ty = self.locals[i].ty;
        self.emit_init_drops_at(Place::local(root), ty, &keys);
    }

    /// R9：沿字段级初始化路径递归发射 Drop（与整根 drop glue 一致：逆声明序；跳过 moved/祖先 moved）。
    /// R12：支持数组元素 `#i`（只析构已初始化元素；元素 place 用常量下标临时）。
    fn emit_init_drops_at(&mut self, place: Place, ty: TyId, keys: &[Vec<String>]) {
        if keys.iter().any(|k| k.is_empty()) {
            if self.types.data(ty).needs_drop(self.types) {
                self.emit(Statement::Drop { place });
            }
            return;
        }
        match *self.types.data(ty) {
            l_types::TyData::Struct(sid) => {
                let Some(fields) = self.types.struct_def(sid).map(|d| d.fields.clone()) else {
                    return;
                };
                for idx in (0..fields.len()).rev() {
                    let f = &fields[idx];
                    let sub: Vec<Vec<String>> = keys
                        .iter()
                        .filter(|k| k.first().map(|x| x == &f.name).unwrap_or(false))
                        .map(|k| k[1..].to_vec())
                        .collect();
                    if sub.is_empty() {
                        continue;
                    }
                    let off = self.types.field_offset(ty, idx).unwrap_or(0);
                    let mut fplace = place.clone();
                    fplace.projections.push(Projection::Field {
                        name: f.name.clone(),
                        ty: f.ty,
                        offset: off,
                    });
                    if self.place_path_moved(&fplace) {
                        continue;
                    }
                    if sub.iter().any(|s| s.is_empty()) {
                        if self.types.data(f.ty).needs_drop(self.types) {
                            self.emit(Statement::Drop { place: fplace });
                        }
                    } else {
                        self.emit_init_drops_at(fplace, f.ty, &sub);
                    }
                }
            }
            l_types::TyData::Array { elem, len } => {
                let stride = self.types.layout_of(elem).size;
                for idx in (0..len).rev() {
                    let seg = format!("#{idx}");
                    let sub: Vec<Vec<String>> = keys
                        .iter()
                        .filter(|k| k.first().map(|x| x == &seg).unwrap_or(false))
                        .map(|k| k[1..].to_vec())
                        .collect();
                    if sub.is_empty() {
                        continue;
                    }
                    let eplace = self.array_elem_place(&place, elem, stride, idx);
                    if self.place_path_moved(&eplace) {
                        continue;
                    }
                    if sub.iter().any(|s| s.is_empty()) {
                        if self.types.data(elem).needs_drop(self.types) {
                            self.emit(Statement::Drop { place: eplace });
                        }
                    } else {
                        self.emit_init_drops_at(eplace, elem, &sub);
                    }
                }
            }
            _ => {
                if self.types.data(ty).needs_drop(self.types) {
                    self.emit(Statement::Drop { place });
                }
            }
        }
    }

    /// R12：为 `arr[i]`（常量下标）构造元素地点——新建 `usize` 常量局部作 Index 下标（codegen/Drop 需要）。
    fn array_elem_place(&mut self, base: &Place, elem: TyId, stride: u64, idx: u64) -> Place {
        let it = self.new_live_temp(self.usize_ty);
        self.emit(Statement::Assign {
            place: Place::local(it),
            value: Rvalue::Const(ConstValue::Int {
                value: idx,
                ty: self.usize_ty,
            }),
        });
        let mut p = base.clone();
        p.projections.push(Projection::Index {
            elem,
            stride,
            index: it,
            const_index: Some(idx),
        });
        p
    }

    /// 递归为「被部分 move 的聚合」发射剩余字段/元素的 Drop（逆序；跳过已移走路径）。
    /// R12：结构体字段 + 数组元素 `#i`（元素级 move 后只 drop 剩余元素；修 R12 旧 `arr[0]` move 后
    /// `arr[1] = new` 清根 moved → 整根 Drop 双 free 的老 bug（旧 `--run` 116））。
    fn emit_field_drops(&mut self, place: Place, ty: TyId, suffixes: &[Vec<String>]) {
        if suffixes.is_empty() {
            if self.types.data(ty).needs_drop(self.types) {
                self.emit(Statement::Drop { place });
            }
            return;
        }
        if suffixes.iter().any(|s| s.is_empty()) {
            return;
        }
        match *self.types.data(ty) {
            l_types::TyData::Struct(sid) => {
                let Some(fields) = self.types.struct_def(sid).map(|d| d.fields.clone()) else {
                    return;
                };
                for idx in (0..fields.len()).rev() {
                    let f = &fields[idx];
                    let sub: Vec<Vec<String>> = suffixes
                        .iter()
                        .filter(|s| s.first().map(|x| x == &f.name).unwrap_or(false))
                        .map(|s| s[1..].to_vec())
                        .collect();
                    let off = self.types.field_offset(ty, idx).unwrap_or(0);
                    let mut fplace = place.clone();
                    fplace.projections.push(Projection::Field {
                        name: f.name.clone(),
                        ty: f.ty,
                        offset: off,
                    });
                    if sub.is_empty() {
                        if self.types.data(f.ty).needs_drop(self.types) {
                            self.emit(Statement::Drop { place: fplace });
                        }
                    } else {
                        self.emit_field_drops(fplace, f.ty, &sub);
                    }
                }
            }
            l_types::TyData::Array { elem, len } => {
                let stride = self.types.layout_of(elem).size;
                for idx in (0..len).rev() {
                    let seg = format!("#{idx}");
                    let sub: Vec<Vec<String>> = suffixes
                        .iter()
                        .filter(|s| s.first().map(|x| x == &seg).unwrap_or(false))
                        .map(|s| s[1..].to_vec())
                        .collect();
                    let eplace = self.array_elem_place(&place, elem, stride, idx);
                    if sub.is_empty() {
                        if self.types.data(elem).needs_drop(self.types) {
                            self.emit(Statement::Drop { place: eplace });
                        }
                    } else if sub.iter().any(|s| s.is_empty()) {
                        // 该元素整体已移走 → 跳过。
                    } else {
                        self.emit_field_drops(eplace, elem, &sub);
                    }
                }
            }
            // B2-R5：元组字段级 move——剩余字段逆序析构（段名 = 下标字符串 `"0"`/`"1"`…）。
            l_types::TyData::Tuple(ref items) => {
                let items = items.clone();
                for idx in (0..items.len()).rev() {
                    let seg = idx.to_string();
                    let sub: Vec<Vec<String>> = suffixes
                        .iter()
                        .filter(|s| s.first().map(|x| x == &seg).unwrap_or(false))
                        .map(|s| s[1..].to_vec())
                        .collect();
                    let fty = items[idx];
                    let off = self.types.field_offset(ty, idx).unwrap_or(0);
                    let mut fplace = place.clone();
                    fplace.projections.push(Projection::Field {
                        name: seg,
                        ty: fty,
                        offset: off,
                    });
                    if sub.is_empty() {
                        if self.types.data(fty).needs_drop(self.types) {
                            self.emit(Statement::Drop { place: fplace });
                        }
                    } else if sub.iter().any(|s| s.is_empty()) {
                        // 该元素整体已移走 → 跳过。
                    } else {
                        self.emit_field_drops(fplace, fty, &sub);
                    }
                }
            }
            // R18：Box 自有堆解引用——`*` 段剥掉后递归到指向值（place + Deref），再**释放外壳**。
            // 不能整根 Drop（会重复析构已移走字段）；`Rvalue::Free{ptr: copy b}` 释放堆指针，
            // move_check 对 Box 根的编译器生成 Free 只查整根/整 `*` 已移走（见 move_check Free 分支）。
            l_types::TyData::Box(inner) => {
                let all_star = suffixes
                    .iter()
                    .all(|s| s.first().map(|x| x == "*").unwrap_or(false));
                if !all_star {
                    if self.types.data(ty).needs_drop(self.types) {
                        self.emit(Statement::Drop { place });
                    }
                    return;
                }
                let sub: Vec<Vec<String>> = suffixes.iter().map(|s| s[1..].to_vec()).collect();
                let mut inner_place = place.clone();
                inner_place
                    .projections
                    .push(Projection::Deref { ty: inner });
                self.emit_field_drops(inner_place, inner, &sub);
                // 释放外壳：`free(b)`（b 的值为堆指针；Free 操作数按读）。
                let unit = self.new_live_temp(self.unit_ty);
                self.emit(Statement::Assign {
                    place: Place::local(unit),
                    value: Rvalue::Free {
                        ptr: Operand::Copy(place),
                        ret: self.unit_ty,
                    },
                });
            }
            _ => {
                // 非结构体/数组出现字段级 move 属不应发生的情况：保守整根 Drop。
                if self.types.data(ty).needs_drop(self.types) {
                    self.emit(Statement::Drop { place });
                }
            }
        }
    }

    fn emit(&mut self, stmt: Statement) {
        // 已经终结的块里不能再写语句：忽略（后续由验证器发现死代码）
        if let Some(i) = self.current {
            if self.blocks[i].term.is_none() {
                self.blocks[i].stmts.push(stmt);
                self.blocks[i].spans.push(self.current_span);
            }
        }
    }

    /// 新建（或复用）函数的失败块：调用 panic handler 后不可达。
    ///
    /// **函数级复用**：每条检查都跳到同一个块，避免块爆炸。
    fn trap_block(&mut self) -> BlockId {
        if let Some(id) = self.trap {
            return id;
        }
        let id = self.new_block();
        self.trap = Some(id);
        id
    }

    /// 在当前流位置插入条件分支：
    /// 条件为真 → 新块；为假 → `fail` 块。返回新块号。
    ///
    /// 这是「中途切块」的唯一入口——`Assert` 不能作为块中间的语句。
    fn branch_on(&mut self, cond: Operand, fail: BlockId) -> BlockId {
        let next = self.new_block();
        self.terminate(Terminator::SwitchInt {
            discriminant: cond,
            targets: vec![(1, next)],
            otherwise: fail,
        });
        self.switch_to(next);
        next
    }

    fn terminate(&mut self, term: Terminator) {
        if let Some(i) = self.current {
            if self.blocks[i].term.is_none() {
                self.blocks[i].term = Some(term);
            }
        }
        self.current = None;
        self.current_dead = false;
    }

    /// 第 297 轮（294 设计门 A2，用户/Lead 批准）：`assert_eq`/`assert_ne` 的标量元素数组/切片/`Vec`
    /// 判定——与 checker 的 `assert_seq_info` 同口径：`[T;N]` 值、`Vec<T>`、`&[T]`/`&mut [T]`，
    /// 元素限整数/bool/char。返回 `(elem, array_len, is_vec)`。
    fn assert_seq_info(&self, t: TyId) -> Option<(TyId, Option<u64>, bool)> {
        let scalar_elem = |e: TyId| -> bool {
            self.types.is_integer(e)
                || matches!(
                    self.types.data(e),
                    l_types::TyData::Bool | l_types::TyData::Char
                )
        };
        match self.types.data(t) {
            l_types::TyData::Array { elem, len } if scalar_elem(*elem) => {
                Some((*elem, Some(*len), false))
            }
            l_types::TyData::Vec(elem) if scalar_elem(*elem) => Some((*elem, None, true)),
            l_types::TyData::Ref { inner, .. } => match self.types.data(*inner) {
                l_types::TyData::Slice(e) if scalar_elem(*e) => Some((*e, None, false)),
                _ => None,
            },
            _ => None,
        }
    }

    /// 第 219 轮：`assert_eq` 失败消息里的一个字面量片段。
    fn push_assert_lit(&mut self, parts: &mut Vec<crate::mir::FormatPart>, text: &str) {
        let index = self.strings.len() as u32;
        self.strings.push(text.to_string());
        parts.push(crate::mir::FormatPart::Lit { index });
    }

    /// 第 219 轮：把一个标量操作数变成格式片段（整数/浮点/bool/char；char 按码位十进制显示）。
    fn assert_eq_value_part(&self, value: Operand, ty: TyId) -> Option<crate::mir::FormatPart> {
        if self.types.is_integer(ty) || matches!(self.types.data(ty), TyData::Char) {
            Some(crate::mir::FormatPart::Int {
                value,
                ty,
                spec: l_frontend::ast::FormatSpec::plain(),
            })
        } else if self.types.is_float(ty) {
            Some(crate::mir::FormatPart::Float {
                value,
                ty,
                spec: l_frontend::ast::FormatSpec::plain(),
            })
        } else if matches!(self.types.data(ty), TyData::Bool) {
            Some(crate::mir::FormatPart::Bool {
                value,
                spec: l_frontend::ast::FormatSpec::plain(),
            })
        } else {
            None
        }
    }

    /// 第 219 轮：构造比较断言失败消息的格式片段：`<label> 失败: left = <a>, right = <b>\n`。
    /// 第 230 轮：可选自定义消息 → `<label> 失败: <msg>; left = <a>, right = <b>\n`。
    /// 第 233 轮：`label` 参数化（`assert_eq`/`assert_ne` 共用）。
    fn assert_cmp_failure_parts(
        &mut self,
        label: &str,
        a: &Operand,
        b: &Operand,
        ty: TyId,
        msg: Option<Operand>,
    ) -> Option<Vec<crate::mir::FormatPart>> {
        // 第 240 轮：`&str`/`&mut str` 两侧按内容格式化（`left = "hi", right = "yo"`）。
        let is_str = matches!(
            self.types.data(ty),
            TyData::Ref { inner, .. } if matches!(self.types.data(*inner), TyData::Str)
        );
        let (pa, pb) = if is_str {
            (None, None)
        } else {
            (
                Some(self.assert_eq_value_part(a.clone(), ty)?),
                Some(self.assert_eq_value_part(b.clone(), ty)?),
            )
        };
        let mut parts = Vec::new();
        if let Some(m) = msg {
            self.push_assert_lit(&mut parts, &format!("{label} 失败: "));
            parts.push(crate::mir::FormatPart::Str {
                value: m,
                spec: l_frontend::ast::FormatSpec::plain(),
            });
            self.push_assert_lit(&mut parts, "; left = ");
        } else {
            self.push_assert_lit(&mut parts, &format!("{label} 失败: left = "));
        }
        if is_str {
            self.push_assert_lit(&mut parts, "\"");
            parts.push(crate::mir::FormatPart::Str {
                value: a.clone(),
                spec: l_frontend::ast::FormatSpec::plain(),
            });
            self.push_assert_lit(&mut parts, "\"");
        } else if let Some(pa) = pa {
            parts.push(pa);
        }
        self.push_assert_lit(&mut parts, ", right = ");
        if is_str {
            self.push_assert_lit(&mut parts, "\"");
            parts.push(crate::mir::FormatPart::Str {
                value: b.clone(),
                spec: l_frontend::ast::FormatSpec::plain(),
            });
            self.push_assert_lit(&mut parts, "\"");
        } else if let Some(pb) = pb {
            parts.push(pb);
        }
        self.push_assert_lit(&mut parts, "\n");
        Some(parts)
    }

    /// 第 230 轮：构造 `assert` 失败消息的格式片段：`assert 失败: <msg>\n`。
    fn assert_failure_parts(&mut self, msg: Operand) -> Vec<crate::mir::FormatPart> {
        let mut parts = Vec::new();
        self.push_assert_lit(&mut parts, "assert 失败: ");
        parts.push(crate::mir::FormatPart::Str {
            value: msg,
            spec: l_frontend::ast::FormatSpec::plain(),
        });
        self.push_assert_lit(&mut parts, "\n");
        parts
    }

    // ---------------- 局部变量 ----------------

    /// 返回类型是不是"没有值"（`()` 或 `!`）。
    fn returns_void(&self) -> bool {
        matches!(self.types.data(self.ret), TyData::Unit | TyData::Never)
    }

    fn new_local(&mut self, ty: TyId, name: &str, mutable: bool) -> LocalId {
        let id = LocalId(self.locals.len() as u32);
        if self.types.data(ty).needs_drop(self.types) {
            self.owned_locals.push(id.0);
        }
        self.live.push(false);
        // R7：默认视为「已初始化」——参数/捕获/for·match 绑定/临时都由 lowering 自己赋值；
        // 只有用户写的 `let mut x: T`（无初值）由 Let 分支显式置 false（`let x = ..` 有初值仍 true）。
        self.initialized.push(true);
        self.init_fields.push(std::collections::HashSet::new());
        self.init_flags.push(None);
        self.may_init.push(false);
        self.flag_value_present.push(false);
        self.flag_def_false.push(false);
        self.drop_flag_locals.push(false);
        self.locals.push(Local {
            ty,
            name: name.to_string(),
            mutable,
        });
        id
    }

    fn new_temp(&mut self, ty: TyId) -> LocalId {
        self.new_local(ty, "tmp", false)
    }

    /// 新建临时并立刻 `StorageLive`（验证器要求"用之前必须 live"）。
    fn new_live_temp(&mut self, ty: TyId) -> LocalId {
        let id = self.new_temp(ty);
        self.mark_live(id);
        id
    }

    fn map_local(&mut self, hir: LocalId, mir: LocalId) {
        // `_` 通配符在 HIR 里用 u32::MAX 占位，不能拿去当下标
        if hir.0 == u32::MAX {
            return;
        }
        let index = hir.0 as usize;
        if self.local_map.len() <= index {
            self.local_map.resize(index + 1, None);
        }
        self.local_map[index] = Some(mir);
    }

    fn lookup(&self, hir: LocalId) -> Option<LocalId> {
        if let Some(m) = self.synthetic_locals.get(&hir.0) {
            return Some(*m);
        }
        self.local_map.get(hir.0 as usize).copied().flatten()
    }

    // ---------------- 函数体 ----------------

    fn lower_body(&mut self, f: &HirFn) {
        let entry = self.new_block();
        self.switch_to(entry);
        // B2-R4（混合路径）：预扫描——找出「已初始化、整根消费发生在条件/循环内」的 owned 根局部（无字段/下标/解引用
        // 使用）→ 装「值存在」drop 标志；条件/循环内的整根 drop / move 清 flag；作用域末按 flag 守卫整根析构。
        // B3-R17（GAP-25 P0）：**一次 `FlagScan` 扫描**派生三张候选表——旧 `drop_flag_candidates` /
        // `field_flag_candidates` / `leaf_flag_candidates` 各自把整棵函数体走一遍（readall 40k 的 main =
        // 3× 全量 HIR 遍历 ≈116ms；三者的遍历与中间表完全同构，只是出口过滤不同 → 合并为一次扫描 ≈39ms）。
        let flag_scan = flag_scan(f, self.types);
        self.flag_candidates = drop_flag_candidates(&flag_scan);
        // B2-R9（字段级混合路径）：已初始化 owned 根的**字段**在条件/循环内被消费（move/读/写）→ 按字段路径
        // 装运行期标志；字段 move 清 flag、字段/整根赋值置 true、作用域末/覆盖旧值按 flag 守卫析构该字段子树。
        self.field_flag_candidates = field_flag_candidates(&flag_scan);
        // B2-R12：未初始化声明根（`let mut p: T`）若有条件字段/元素使用 → 装**全叶**标志（初值 false）。
        self.leaf_flag_candidates = leaf_flag_candidates(&flag_scan);
        // B2-R16..R21：已初始化 owned 根含动态下标使用（1D 单元/行/子数组、2D 动态单元）→ 叶子 flags 候选；
        // 与整根条件消费（R4 flag_candidates）/未初始化根全叶（R12）互斥（跳过，交旧路径/边界）。
        self.dynamic_elem_candidates = dynamic_shapes(f, self.types)
            .into_iter()
            .filter(|(r, _)| {
                !self.flag_candidates.contains(r) && !self.leaf_flag_candidates.contains_key(r)
            })
            .collect();

        for p in &f.params {
            let id = self.new_local(p.ty, &p.name, false);
            self.map_local(p.local, id);
            self.params.push(id);
            self.mark_live(id);
            self.initialized[id.0 as usize] = true;
            self.init_fields[id.0 as usize].clear();
        }
        // 参数根（已初始化）若被条件消费 → 入口装 flag（初值 true）；释放次序由 release_* 的「flag 延后」保证。
        for i in 0..self.params.len() {
            let id = self.params[i];
            let hir_id = f.params.get(i).map(|p| p.local.0).unwrap_or(u32::MAX);
            if self.flag_candidates.contains(&hir_id) && self.init_flags[id.0 as usize].is_none() {
                let name = f.params[i].name.clone();
                self.install_value_flag(id.0 as usize, &name);
            }
        }
        // B2-R9：参数根（已初始化 owned）的**字段级**条件消费 → 入口装字段标志（初值 true；释放延后）。
        for i in 0..self.params.len() {
            let id = self.params[i];
            let hir_id = f.params.get(i).map(|p| p.local.0).unwrap_or(u32::MAX);
            if let Some(paths) = self.field_flag_candidates.get(&hir_id).cloned() {
                let name = f.params[i].name.clone();
                self.install_field_flags(id.0 as usize, &name, &paths, true);
                // B2-R16..R21：已初始化 owned 根参数含动态下标使用 → 按形状装叶子 `<fflag>`（初值 true）。
                if let Some(shapes) = self
                    .dynamic_elem_candidates
                    .get(&f.params[i].local.0)
                    .cloned()
                {
                    self.install_dynamic_shapes(id.0 as usize, &name, f.params[i].ty, &shapes);
                }
            }
        }

        // D67 S3：捕获闭包 prologue —— 捕获局部 ← env 参数指向的 tuple 字段
        if let (Some(env_param), Some(env_ty)) = (f.env_param, f.env_ty) {
            let env_mir = f
                .params
                .iter()
                .position(|p| p.local == env_param)
                .and_then(|i| self.params.get(i).copied());
            if let Some(env_mir) = env_mir {
                for (index, cap) in f.captures.iter().enumerate() {
                    let cap_mir = self.new_local(cap.ty, "cap", false);
                    self.map_local(cap.local, cap_mir);
                    self.mark_live(cap_mir);
                    self.initialized[cap_mir.0 as usize] = true;
                    self.init_fields[cap_mir.0 as usize].clear();
                    let offset = self.types.field_offset(env_ty, index).unwrap_or(0);
                    // GAP-03 新批 R5：env 字段类型 = 捕获值类型（owned 捕获是 T）；闭包体局部类型对 owned
                    // 捕获是 `&T`（只读借用 env 字段，不搬走）；Copy 捕获两者都是 T（快照拷贝）。
                    let field_ty = match self.types.data(env_ty) {
                        l_types::TyData::Tuple(items) => {
                            items.get(index).copied().unwrap_or(cap.ty)
                        }
                        _ => cap.ty,
                    };
                    let mut src = Place::local(env_mir);
                    src.projections.push(Projection::Deref { ty: env_ty });
                    src.projections.push(Projection::Field {
                        name: format!("cap{index}"),
                        ty: field_ty,
                        offset,
                    });
                    let is_owned_capture = field_ty != cap.ty
                        && matches!(
                            self.types.data(cap.ty),
                            l_types::TyData::Ref { inner, mutable: false } if *inner == field_ty
                        );
                    let value = if is_owned_capture {
                        // `&env.cap_i`（闭包体里的 `&T` 只读借用；env 仍是唯一所有者）
                        Rvalue::Ref {
                            place: src,
                            mutable: false,
                            ty: cap.ty,
                        }
                    } else {
                        Rvalue::Use(src)
                    };
                    self.emit(Statement::Assign {
                        place: Place::local(cap_mir),
                        value,
                    });
                }
            }
        }

        // 专用返回槽：只 Live 一次，永不 Dead。
        // 返回 `()` / `!` 的函数不需要它——不要造一个 void 局部。
        if !self.returns_void() {
            let ret_slot = self.new_local(f.ret, "_ret", false);
            self.mark_live(ret_slot);
            self.ret_slot = Some(ret_slot);
        }

        // B4-R1（GAP-25 P0）：按语句数预估并预留每局部表/块/入口块容量——readall 40k：120k 局部、40k 块、
        // 440k 入口块语句；旧逐次增长反复 realloc+搬移（new_local 42ms、emit 440k 条语句 push 中一部分）。
        {
            let est = f.body.stmts.len();
            let est_locals = est * 2 + f.params.len() + 8;
            self.locals.reserve(est_locals);
            self.live.reserve(est_locals);
            self.initialized.reserve(est_locals);
            self.init_fields.reserve(est_locals);
            self.init_flags.reserve(est_locals);
            self.may_init.reserve(est_locals);
            self.flag_value_present.reserve(est_locals);
            self.flag_def_false.reserve(est_locals);
            self.drop_flag_locals.reserve(est_locals);
            self.owned_locals.reserve(est_locals);
            self.blocks.reserve(est / 2 + 8);
            if let Some(b0) = self.blocks.get_mut(0) {
                b0.stmts.reserve(est * 6);
                b0.spans.reserve(est * 6);
            }
        }
        for stmt in &f.body.stmts {
            self.lower_stmt(stmt);
        }

        // 块尾是无输出的 asm：当成语句发出去，不产生临时局部
        // （否则会给 `#[naked]` 函数凭空加一个 alloca 和入口跳转）
        if let Some(tail) = &f.body.tail {
            self.current_span = tail.span;
            if let HirExprKind::Asm {
                template,
                inputs,
                outputs,
                options,
            } = &tail.kind
            {
                let mut args: Vec<(AsmReg, Operand)> = Vec::new();
                for (reg, e) in inputs {
                    match self.asm_arg(e) {
                        Some(op) => args.push((asm_reg(reg), op)),
                        None => self.diags.push(
                            Diagnostic::error(
                                codes::UNSUPPORTED,
                                e.span,
                                "内联汇编的操作数无法降级",
                            )
                            .with_help("把值先存进一个局部变量，再传进 asm!"),
                        ),
                    }
                }
                let mut outs: Vec<(AsmReg, Place)> = Vec::new();
                for (reg, e) in outputs {
                    if let Some(p) = self.lower_place(e) {
                        outs.push((asm_reg(reg), p));
                    }
                }
                self.emit(Statement::Asm {
                    template: template.clone(),
                    args,
                    outputs: outs,
                    options: options.clone(),
                });
                self.emit_return(None);
                return;
            }
        }

        // 块尾表达式：先求值，再按返回类型返回
        let tail_place = f.body.tail.as_ref().and_then(|t| {
            self.current_span = t.span;
            let rv = self.lower_expr(t)?;
            // 块尾 `s` 对 owned 值是 move：s 不再自动 Drop，tmp/返回值接管。
            if let Rvalue::Use(p) = &rv {
                self.mark_place_moved(p);
            }
            let ty = t.ty?;
            let tmp = self.new_live_temp(ty);
            self.emit(Statement::Assign {
                place: Place::local(tmp),
                value: rv,
            });
            Some(tmp)
        });

        if self.current.is_some() {
            if let (Some(tmp), Some(slot)) = (tail_place, self.ret_slot) {
                self.emit(Statement::Assign {
                    place: Place::local(slot),
                    value: Rvalue::Use(Place::local(tmp)),
                });
                self.mark_local_moved(tmp.0);
            }
            let value = if self.returns_void() {
                None
            } else {
                self.ret_slot.map(|id| Operand::Copy(Place::local(id)))
            };
            self.emit_return(value);
        }
    }

    fn lower_stmt(&mut self, stmt: &HirStmt) {
        // 2027-01-02 GL-11a：当前路径已发散（return/break/continue/全分支发散 match/if）→
        // 后续语句不可达，不再创建局部/发射 StorageLive（否则其唯一 StorageLive 在不可达块，
        // DCE 删除后作用域末 StorageDead 仍落在可达退出路径 → E-MIR-DEAD-NOT-LIVE）。
        if self.current.is_none() || self.current_dead {
            return;
        }
        // 语句级源码位置：让 `emit` 出来的每条 MIR 语句都带上这一条的行号。
        // HIR 语句没有自己的 span（v1 的 HIR 不存它），所以从语句内部取最贴近的
        // 一个表达式位置；控制流语句取条件位置。
        let saved = self.current_span;
        if let Some(span) = hir_stmt_span(stmt) {
            self.current_span = span;
        }
        // D65：方法调用会为 `&self`/`&mut self` 建一个**临时引用**；它的借用应在
        // 这条语句结束时释放（否则 `c.bump(); c.bump()` 会被词法借用误判冲突）。
        self.stmt_dead.clear();
        self.lower_stmt_inner(stmt);
        if self.current.is_some() {
            let dead = std::mem::take(&mut self.stmt_dead);
            for local in &dead {
                if self.live.get(local.0 as usize).copied() == Some(true) {
                    self.live[local.0 as usize] = false;
                    self.emit(Statement::StorageDead(*local));
                }
            }
        }
        self.current_span = saved;
    }

    fn lower_stmt_inner(&mut self, stmt: &HirStmt) {
        match stmt {
            HirStmt::Let {
                local,
                name,
                mutable,
                ty,
                init,
            } => {
                let local_ty = init.as_ref().and_then(|e| e.ty).or(*ty).unwrap_or(self.ret);
                let id = self.new_local(local_ty, name, *mutable);
                self.map_local(*local, id);
                self.mark_live(id);
                // B2-R4：候选根（有初值、条件消费）→ 声明时装「值存在」标志（初值 true；在根之后分配；释放延后）。
                if init.is_some()
                    && self.flag_candidates.contains(&local.0)
                    && self.init_flags[id.0 as usize].is_none()
                {
                    self.install_value_flag(id.0 as usize, name);
                }
                // R7：`let mut s: T`（无初值）→ 未初始化；首次赋值不析构旧值，借用前须先赋值（E-BORROW-UNINIT）。
                if init.is_none() {
                    self.initialized[id.0 as usize] = false;
                    self.init_fields[id.0 as usize].clear();
                    self.may_init[id.0 as usize] = false;
                    // R19：未初始化声明且 owned 的可变局部 → 分配 **drop 标志** 局部（初值 false；在根之后分配，
                    // 不改变既有局部编号；释放顺序由 release_scope/release_all_locals 延后到根析构之后）。
                    if *mutable && self.types.data(local_ty).needs_drop(self.types) {
                        // B2-R4：名字带根局部编号（`<init-flag:#根:名>`）——move_check 靠它把 flag→根 对上
                        // （同名局部在不同作用域会重名，光靠名字会歧义）。
                        let fname = format!("<init-flag:#{}:{name}>", id.0);
                        let f = self.new_local(self.bool_ty, &fname, true);
                        self.mark_live(f);
                        self.emit(Statement::Assign {
                            place: Place::local(f),
                            value: Rvalue::Const(ConstValue::Bool(false)),
                        });
                        self.init_flags[id.0 as usize] = Some(f);
                        if let Some(slot) = self.drop_flag_locals.get_mut(f.0 as usize) {
                            *slot = true;
                        }
                    }
                }

                if let Some(expr) = init {
                    match self.lower_expr(expr) {
                        Some(rv) => {
                            // GL-04a/R14：`let y = x` / `let a = p.s` 对 owned 值按 move 处理：
                            // 源地点不再自动 Drop（y 接管），move 后使用由 move 检查拒绝。
                            if let Rvalue::Use(p) = &rv {
                                if p.local != id {
                                    self.mark_place_moved(p);
                                }
                            }
                            self.emit(Statement::Assign {
                                place: Place::local(id),
                                value: rv,
                            });
                            self.initialized[id.0 as usize] = true;
                            self.init_fields[id.0 as usize].clear();
                        }
                        // 静默跳过会留下未初始化的局部 → 读出来是垃圾（错值）。
                        // 宁可报错，也不许留空（测试 I-16）。
                        None => self.diags.push(Diagnostic::error(
                            codes::UNSUPPORTED,
                            expr.span,
                            format!("`{name}` 的初值无法降级到 MIR"),
                        )),
                    }
                }
                // B2-R9：已初始化 owned 根若字段被条件消费 → 初值存好后装字段级标志（初值 true；在根之后分配；释放延后）。
                if init.is_some() && self.current.is_some() && !self.current_dead {
                    if let Some(paths) = self.field_flag_candidates.get(&local.0).cloned() {
                        self.install_field_flags(id.0 as usize, name, &paths, true);
                    }
                }
                // B2-R16..R21：已初始化 owned 根含动态下标使用 → 按形状装叶子 `<fflag>`（初值 true；并入 field_flag_roots）。
                if init.is_some() && self.current.is_some() && !self.current_dead {
                    if let Some(shapes) = self.dynamic_elem_candidates.get(&local.0).cloned() {
                        self.install_dynamic_shapes(id.0 as usize, name, local_ty, &shapes);
                    }
                }
                // B2-R12：未初始化声明根（`let mut p: T`）→ 全叶标志（初值 false）；字段/整根初始化置 true、move 清 false。
                if init.is_none() {
                    if let Some(leaves) = self.leaf_flag_candidates.get(&local.0).cloned() {
                        self.install_field_flags(id.0 as usize, name, &leaves, false);
                        self.all_leaf_roots.insert(id.0);
                    }
                }
            }

            HirStmt::Assign { place, value } => {
                // OQ-U-05：位域字段写 → RMW 展开（不走普通地点赋值：那会覆写整个存储单元）。
                if bitfield_target(self.types, place).is_some() {
                    self.lower_bitfield_assign(place, value);
                    return;
                }
                // 赋值目标必须真的是一个地点。
                // **不能**走 `lower_place` 的"算成临时变量"兜底——那会让写入
                // 落到一个栈临时上，静默丢失（`*((p as usize) as *mut T) = v` 踩过）。
                let Some(target) = self.try_place(place) else {
                    self.diags.push(Diagnostic::error(
                        codes::NOT_A_PLACE,
                        place.span,
                        "左边不是可赋值的地点",
                    ));
                    return;
                };
                let Some(rv) = self.lower_expr(value) else {
                    return;
                };
                // GAP-03 新批 R8：循环内首次初始化「循环外声明的 owned 局部」需要运行时 drop 标志
                // （第 1 轮未初始化、后续轮有旧值可析构；静态无法同时满足不 drop 垃圾与不泄漏）→ 明确拒绝。
                // B4-R1（GAP-25 P0）：`place_needs_drop(&target)` 两处条件共用一次（旧调 2 次）。
                let target_needs_drop = self.place_needs_drop(&target);
                if target_needs_drop && !self.is_initialized(&target) {
                    if let Some(&mark) = self.loop_local_marks.last() {
                        if (target.local.0 as usize) < mark {
                            // R19：整根赋值 + 带 drop 标志（未初始化声明的 owned 局部）→ 允许循环携带首次初始化
                            // （运行时 drop 标志：每轮覆盖先按 flag 析构旧值；作用域末按 flag 析构）。
                            let flag_ok = target.projections.is_empty()
                                && self
                                    .init_flags
                                    .get(target.local.0 as usize)
                                    .copied()
                                    .flatten()
                                    .is_some();
                            if !flag_ok {
                                let n = self.uninit_name(&target);
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        place.span,
                                        format!(
                                            "不能在循环内首次初始化 owned 局部 `{n}` 的字段/元素：循环携带**字段级**初始化未实现"
                                        ),
                                    )
                                    .with_help(
                                        "整体赋值 `n = ...` 已支持（运行时 drop 标志）；字段级首次初始化请在循环外用 `let mut x = ...` 先整体初始化，或对字段在循环外先赋值",
                                    ),
                                );
                                return;
                            }
                        }
                    }
                }
                // GAP-03 新批 R7（GL-04a/GL-11c）：对 owned 目标，赋值/替换先**析构旧值**（`s = new`、
                // `h = H(..)`、`h.s = new`、`*r = new`、`*b = new`）。RHS 先落到临时（RHS 可能借用/移走旧目标），
                // 再析构旧值（若未被 RHS 移走），最后把临时移进目标；`x = x` 同地点自赋值保持 no-op。
                // B2-R16..R21：含动态下标的地点（`a[i]`/`m[i][j]`/`p.qs[i].a`）无法由 move_key（退化根）判定同地点 →
                // 不做自赋值捷径（否则 `a[j] = a[i]` 会被误当 `a[i] = a[i]` 跳过旧值守卫/源 move）。
                // B4-R1（GAP-25 P0）：`dyn_match(&target)` 只在 `Rvalue::Use` 分支需要（非 Use 的 RHS 不可能
                // 与目标同地点）→ 纯标量 40k 赋值（readall `sum = sum + v_i` 的 RHS 是 Binary）省 1 次
                // HashMap 查询；`target_needs_drop` 复用上面已算的一次。
                let same_place = match &rv {
                    Rvalue::Use(p) => {
                        self.dyn_match(&target).is_none()
                            && self.dyn_match(p).is_none()
                            && p.local == target.local
                            && self.move_key(p) == self.move_key(&target)
                    }
                    _ => false,
                };
                if target_needs_drop && !same_place {
                    let ty = self
                        .place_ty(&target)
                        .unwrap_or_else(|| value.ty.unwrap_or(self.ret));
                    let tmp = self.new_live_temp(ty);
                    if let Rvalue::Use(p) = &rv {
                        self.mark_place_moved(p);
                    }
                    self.emit(Statement::Assign {
                        place: Place::local(tmp),
                        value: rv,
                    });
                    self.drop_old_for_assign(&target);
                    self.unmark_place(&target);
                    // 临时 move 进目标：tmp 标记已移走；目标重新初始化。
                    self.mark_place_moved(&Place::local(tmp));
                    self.emit(Statement::Assign {
                        place: target.clone(),
                        value: Rvalue::Use(Place::local(tmp)),
                    });
                    self.mark_place_initialized(&target);
                    return;
                }
                // Copy 目标 / 自赋值（`x = x`、`h.s = h.s`）：保持旧路径（R14 移动标记）。
                self.unmark_place(&target);
                let target_key = self.move_key(&target);
                if let Rvalue::Use(p) = &rv {
                    if self.move_key(p) != target_key {
                        self.mark_place_moved(p);
                    }
                }
                self.emit(Statement::Assign {
                    place: target.clone(),
                    value: rv,
                });
                self.mark_place_initialized(&target);
            }

            HirStmt::AssignOp { place, op, value } => {
                // OQ-U-05：位域复合赋值 → 读位域旧值、基类型运算、RMW 写回。
                if bitfield_target(self.types, place).is_some() {
                    self.lower_bitfield_assignop(place, *op, value);
                    return;
                }
                // place 只求值一次：下标表达式在这里落成 Place 的临时索引，
                // 后面读旧值/写新值都用同一个 Place。
                let Some(target) = self.try_place(place) else {
                    self.diags.push(Diagnostic::error(
                        codes::NOT_A_PLACE,
                        place.span,
                        "复合赋值左边不是可赋值的地点",
                    ));
                    return;
                };
                let Some(ty) = self.place_ty(&target) else {
                    return;
                };
                // R8/R12：复合赋值会**读旧值**——目标未初始化（含数组元素 `arr[0]`/结构体字段）必须拒绝，
                // 否则 `arr[0] += 1` 会读出未初始化垃圾（R12 实测旧行为 exit 0 静默错值）。
                if !self.is_initialized(&target) {
                    let _ = self.uninit_read_ok(&target, place.span);
                    return;
                }
                let Some(rhs_raw) = self.lower_operand(value) else {
                    return;
                };
                // B8-R20：复合赋值按 Rust 语义**先求值 RHS、再读旧值**（`let q=&mut z1; z1 += *q`；
                // rustc 允：RHS 读 *q 后 q 借用结束，随后读 z1 不再冲突）。若 RHS 是带投影的地点读
                //（`*q`/`p.a`/`a[i]`），先物化成临时（读发生在旧值读之前）；简单局部/常量不物化。
                let rhs = match rhs_raw {
                    Operand::Copy(p) | Operand::Move(p) if !p.projections.is_empty() => {
                        let ty2 = self.place_ty(&p).unwrap_or(ty);
                        let tmp = self.new_live_temp(ty2);
                        self.emit(Statement::Assign {
                            place: Place::local(tmp),
                            value: Rvalue::Use(p),
                        });
                        Operand::Copy(Place::local(tmp))
                    }
                    other => other,
                };
                let old = Operand::Copy(target.clone());
                use l_frontend::ast::BinOp as B;
                let rv = match op {
                    B::Add | B::Sub | B::Mul => self.lower_checked_arith(*op, old, rhs, ty),
                    B::Div | B::Rem => {
                        // 与 `a / b` 同一套失败语义：除零 / MIN÷-1 都走 panic
                        self.check_nonzero(&rhs, ty);
                        self.check_min_div(&old, &rhs, ty);
                        Some(Rvalue::Binary {
                            op: lower_binop(*op),
                            lhs: old,
                            rhs,
                            ty,
                        })
                    }
                    _ => None,
                };
                if let Some(rv) = rv {
                    self.emit(Statement::Assign {
                        place: target,
                        value: rv,
                    });
                }
            }

            // `lower_expr` 只"算"不"发射"，所以这里必须经 `lower_operand`
            // 落到一个临时局部——否则这段计算会从 MIR 里消失（静默丢代码）
            HirStmt::Semi(expr) => {
                // GL-04f：`if let`/`while let` 去糖为语句位 `Match`/`Block`——值本就丢弃，
                // 直接 `lower_expr`（不物化结果临时）。否则分支全发散时结果临时只在不可达 join
                // 里 StorageLive，函数末的 StorageDead 会触发 E-MIR-DEAD-NOT-LIVE。
                match &expr.kind {
                    HirExprKind::Match { .. } | HirExprKind::Block(_) => {
                        let _ = self.lower_expr(expr);
                    }
                    _ => self.lower_tail_or_stmt(expr),
                }
            }

            HirStmt::Return(value) => {
                // GAP-03 新批 R9：条件分支里的 `return` 只终结该路径——`release_all_locals` 发出的 Drop/StorageDead
                // 与返回值的 move 只属于返回路径；落空路径的 `live`/`moved` 必须在返回后恢复。
                // （否则 `if c { return 1 }` 会把外层 owned 局部全局标 dead → 落空路径漏 Drop（泄漏），
                //  返回值 move 也会误伤落空路径；R7 起存在的 GL-04a 漏析构，R9 发现并修。）
                let live_before = self.live.clone();
                let moved_before = self.moved.clone();
                if let Some(op) = value.as_ref().and_then(|expr| self.lower_operand(expr)) {
                    // GL-04a/R14：返回值是 move 出去；调用方接管，函数末尾不再自动 Drop。
                    if let Operand::Copy(p) | Operand::Move(p) = &op {
                        self.mark_place_moved(p);
                    }
                    if let Some(slot) = self.ret_slot {
                        let rv = match &op {
                            Operand::Copy(p) | Operand::Move(p) => Rvalue::Use(p.clone()),
                            Operand::Constant(c) => Rvalue::Const(c.clone()),
                        };
                        self.emit(Statement::Assign {
                            place: Place::local(slot),
                            value: rv,
                        });
                    }
                }
                // `()` / `!` 的返回没有值，别塞一个 void 局部进去
                let returned = if self.returns_void() {
                    None
                } else {
                    self.ret_slot.map(|id| Operand::Copy(Place::local(id)))
                };
                self.emit_return(returned);
                // 恢复落空路径状态：只恢复分支/循环**外**的局部（`< branch_bases` 栈顶）；
                // 分支/循环体内新建的局部（含返回表达式临时）在落空路径上从未 StorageLive → false。
                let base = self
                    .branch_bases
                    .last()
                    .copied()
                    .unwrap_or(self.locals.len());
                let mut lv = live_before;
                lv.resize(self.locals.len(), false);
                for slot in lv.iter_mut().skip(base) {
                    *slot = false;
                }
                self.live = lv;
                self.moved = moved_before;
            }

            HirStmt::Unsafe { body } => {
                // `unsafe` 只影响检查阶段；降级时按普通块展开
                let mark = self.begin_scope();
                for stmt in &body.stmts {
                    self.lower_stmt(stmt);
                }
                if let Some(tail) = &body.tail {
                    self.lower_tail_or_stmt(tail);
                }
                self.end_scope(mark);
            }

            HirStmt::Unchecked { body } => {
                let mark = self.begin_scope();
                self.unchecked_depth += 1;
                for stmt in &body.stmts {
                    self.lower_stmt(stmt);
                }
                if let Some(tail) = &body.tail {
                    self.lower_tail_or_stmt(tail);
                }
                self.unchecked_depth -= 1;
                self.end_scope(mark);
            }

            HirStmt::LetElse {
                pat,
                scrutinee,
                guard,
                else_block,
            } => self.lower_let_else(pat, scrutinee, guard.as_ref(), else_block),

            HirStmt::If {
                cond,
                then,
                otherwise,
            } => self.lower_if(cond, then, otherwise.as_deref()),

            HirStmt::While { cond, body } => self.lower_while(cond, body),

            HirStmt::For {
                local,
                start,
                end,
                body,
            } => self.lower_for(local, start, end, body),

            HirStmt::ForEach { local, iter, body } => self.lower_for_each(local, iter, body),

            HirStmt::Loop { body } => self.lower_loop(body),

            HirStmt::Break => match self.loops.last() {
                Some((_, target, base)) => {
                    let (target, base) = (*target, *base);
                    self.release_to_loop(base);
                    self.terminate(Terminator::Goto { target });
                }
                None => self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    self.span,
                    "`break` 不在循环里",
                )),
            },

            HirStmt::Continue => match self.loops.last() {
                Some((target, _, base)) => {
                    let (target, base) = (*target, *base);
                    self.release_to_loop(base);
                    self.terminate(Terminator::Goto { target });
                }
                None => self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    self.span,
                    "`continue` 不在循环里",
                )),
            },

            HirStmt::Error => {}
        }
    }

    /// `if c { } else { }` → 条件跳转 + 三个块。
    fn lower_if(&mut self, cond: &HirExpr, then: &l_hir::HirBlock, otherwise: Option<&HirStmt>) {
        // B13-R5（R80；GAP-03 A65；FP 收窄；非新 IR/P0 族）：`if` 条件为 Never（`!`，如 `if dive() { ... }`）——
        // Rust 同（`!` 强制为 bool）；此前 HIR 放过、MIR `SwitchInt` 判别式为 `!` → E-MIR-SWITCH-NOT-INT。
        // 语义：条件求值即发散（call 后永不返回），分支不可达 → 发 `Unreachable` 终结符，不降级分支。
        if cond
            .ty
            .is_some_and(|t| matches!(self.types.data(t), TyData::Never))
        {
            let _ = self.lower_operand(cond);
            self.terminate(Terminator::Unreachable);
            return;
        }
        let then_block = self.new_block();
        let else_block = self.new_block();
        let join = self.new_block();

        let c = self.lower_operand(cond);
        match c {
            Some(op) => self.terminate(Terminator::SwitchInt {
                discriminant: op,
                targets: vec![(0, else_block)],
                otherwise: then_block,
            }),
            None => self.terminate(Terminator::Goto { target: then_block }),
        }

        // GAP-03 新批 R8：may-init 合并——分支内赋值只在**所有会落到 join 的路径**都赋值后才算已初始化。
        self.branch_bases.push(self.locals.len());
        let init_before = self.initialized.clone();
        let fields_before = self.init_fields.clone();
        let may_before = self.may_init.clone();
        let leaf_may_before = self.leaf_may.clone();
        // then 分支
        self.switch_to(then_block);
        let then_mark = self.begin_scope();
        for stmt in &then.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &then.tail {
            self.lower_tail_or_stmt(tail);
        }
        self.end_scope(then_mark);
        let then_falls = self
            .current
            .map(|bi| self.blocks[bi].term.is_none())
            .unwrap_or(false);
        let then_end = self.initialized.clone();
        let then_fields = self.init_fields.clone();
        let then_may = self.may_init.clone();
        let then_leaf = self.leaf_may.clone();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: join });
        }

        // else 分支（从 if 前状态重新开始；补长到当前 locals 以保持对齐）
        self.reset_init(&init_before, &fields_before);
        self.may_init = may_before.clone();
        self.may_init.resize(self.locals.len(), false);
        self.leaf_may = leaf_may_before.clone();
        self.switch_to(else_block);
        let else_mark = self.begin_scope();
        if let Some(other) = otherwise {
            // 语法层 `else { ... }` 被 parser 包成 `If { cond: true, then: block, otherwise: None }`
            // （AST 无 Block 语句）——按**块**线性降级：永远执行、无 else 分支，初始化状态直接流下去。
            let plain_block = match other {
                l_hir::HirStmt::If {
                    cond,
                    then,
                    otherwise: None,
                } if matches!(cond.kind, HirExprKind::Bool(true)) => Some(then),
                _ => None,
            };
            if let Some(block) = plain_block {
                for stmt in &block.stmts {
                    self.lower_stmt(stmt);
                }
                if let Some(tail) = &block.tail {
                    self.lower_tail_or_stmt(tail);
                }
            } else {
                self.lower_stmt(other);
            }
        }
        self.end_scope(else_mark);
        let else_falls = self
            .current
            .map(|bi| self.blocks[bi].term.is_none())
            .unwrap_or(false);
        let else_end = self.initialized.clone();
        let else_fields = self.init_fields.clone();
        let else_may = self.may_init.clone();
        let else_leaf = self.leaf_may.clone();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: join });
        }

        // 合并：无分支落到 join（两侧 return/break）→ 保持 before；否则取所有落空分支的**交集**。
        let mut falling: Vec<InitBranchSnap<'_>> = Vec::new();
        if then_falls {
            falling.push((&then_end, &then_fields));
        }
        if else_falls {
            falling.push((&else_end, &else_fields));
        }
        let max_len = falling
            .iter()
            .map(|(w, _)| w.len())
            .max()
            .unwrap_or(0)
            .max(self.locals.len());
        let mut merged_whole: Vec<bool> = if falling.is_empty() {
            let mut v = init_before.clone();
            v.resize(self.locals.len(), false);
            v
        } else {
            (0..max_len)
                .map(|i| {
                    falling
                        .iter()
                        .all(|(c, _)| c.get(i).copied().unwrap_or(false))
                })
                .collect()
        };
        merged_whole.resize(self.locals.len(), false);
        // R9：字段级初始化同样求交——整根已初始化的分支覆盖一切；其余分支按「每个分支都有某个祖先键覆盖」
        // 的候选路径求交，再取极大（父覆盖子）。
        let mut merged_fields: Vec<InitFieldSet> =
            vec![std::collections::HashSet::new(); self.locals.len()];
        if falling.is_empty() {
            merged_fields = fields_before.clone();
            merged_fields.resize(self.locals.len(), std::collections::HashSet::new());
        } else {
            for i in 0..self.locals.len() {
                if merged_whole[i] {
                    continue;
                }
                let branches: Vec<&InitFieldSet> = falling
                    .iter()
                    .filter(|(w, _)| !w.get(i).copied().unwrap_or(false))
                    .filter_map(|(_, f)| f.get(i))
                    .collect();
                if branches.is_empty() {
                    continue;
                }
                let mut candidates: InitFieldSet = std::collections::HashSet::new();
                for b in &branches {
                    for k in b.iter() {
                        for len in 1..=k.len() {
                            candidates.insert(k[..len].to_vec());
                        }
                    }
                }
                let mut valid: Vec<Vec<String>> = candidates
                    .into_iter()
                    .filter(|p| branches.iter().all(|b| b.iter().any(|k| p.starts_with(k))))
                    .collect();
                valid.sort_by_key(|p| std::cmp::Reverse(p.len()));
                let mut chosen: Vec<Vec<String>> = Vec::new();
                for p in valid {
                    if !chosen.iter().any(|s| p.starts_with(s)) {
                        chosen.push(p);
                    }
                }
                merged_fields[i] = chosen.into_iter().collect();
            }
        }
        self.initialized = merged_whole;
        self.init_fields = merged_fields;
        self.init_fields
            .resize(self.locals.len(), std::collections::HashSet::new());
        // R19：may-init 取**并集**（任一落空分支可能整体初始化 → 可能有值，作用域末按 flag 守卫析构）。
        let mut merged_may: Vec<bool> = if falling.is_empty() {
            may_before.clone()
        } else {
            (0..max_len)
                .map(|i| {
                    (then_falls && then_may.get(i).copied().unwrap_or(false))
                        || (else_falls && else_may.get(i).copied().unwrap_or(false))
                })
                .collect()
        };
        merged_may.resize(self.locals.len(), false);
        self.may_init = merged_may;
        // B2-R12：叶 may-init 取落空分支并集（无分支落空 → 保持 before）；决定发不发旧值/释放守卫。
        let mut merged_leaf = leaf_may_before;
        if then_falls {
            merged_leaf.extend(then_leaf);
        }
        if else_falls {
            merged_leaf.extend(else_leaf);
        }
        self.leaf_may = merged_leaf;
        self.branch_bases.pop();
        self.switch_to(join);
        // 2027-01-02 GL-11a：两分支都 return/break/continue → join 无前驱，后续语句不可达。
        if falling.is_empty() {
            self.current_dead = true;
        }
    }

    /// 值被丢弃的位置（语句、块尾）：`asm!` 必须按**语句**降级。
    ///
    /// `asm!("...", out(reg) p)` 是**写 `p`**，不是"产出一个值"。
    /// 当成右值会把输出静默丢掉：`$0` 悬空、`p` 永远拿不到地址，
    /// 到 llvm-as 才炸成 "invalid operand in inline asm"（L5c 进 ring3 时踩到）。
    fn lower_tail_or_stmt(&mut self, expr: &HirExpr) {
        if self.lower_asm_stmt(expr) {
            return;
        }
        let _ = self.lower_operand(expr);
    }

    /// `asm!` → `Statement::Asm`。不是 asm 就返回 `false`，让调用方按值处理。
    fn lower_asm_stmt(&mut self, expr: &HirExpr) -> bool {
        let HirExprKind::Asm {
            template,
            inputs,
            outputs,
            options,
        } = &expr.kind
        else {
            return false;
        };
        let mut args: Vec<(AsmReg, Operand)> = Vec::new();
        for (reg, e) in inputs {
            match self.asm_arg(e) {
                Some(op) => args.push((asm_reg(reg), op)),
                None => self.diags.push(
                    Diagnostic::error(codes::UNSUPPORTED, e.span, "内联汇编的操作数无法降级")
                        .with_help("把值先存进一个局部变量，再传进 asm!"),
                ),
            }
        }
        let mut outs: Vec<(AsmReg, Place)> = Vec::new();
        for (reg, e) in outputs {
            if let Some(p) = self.lower_place(e) {
                outs.push((asm_reg(reg), p));
            }
        }
        self.emit(Statement::Asm {
            template: template.clone(),
            args,
            outputs: outs,
            options: options.clone(),
        });
        true
    }

    fn lower_while(&mut self, cond: &HirExpr, body: &l_hir::HirBlock) {
        // B13-R5（R80；GAP-03 A65）：`while` 条件为 Never（`!`，如 `while dive() { ... }`）→ Rust 同；
        // 条件求值即发散 → 发 `Unreachable`（此前 E-MIR-SWITCH-NOT-INT）。
        if cond
            .ty
            .is_some_and(|t| matches!(self.types.data(t), TyData::Never))
        {
            let _ = self.lower_operand(cond);
            self.terminate(Terminator::Unreachable);
            return;
        }
        // R8：循环体可能 0 次执行 → 循环后初始化状态 = 进入前（保守 may-init）。
        self.branch_bases.push(self.locals.len());
        let init_before = self.initialized.clone();
        let fields_before = self.init_fields.clone();
        let may_before = self.may_init.clone();
        let head = self.new_block();
        let body_block = self.new_block();
        let end = self.new_block();

        self.terminate(Terminator::Goto { target: head });

        // 头块：算条件，0 跳出口
        self.switch_to(head);
        let cond_op = self.lower_operand(cond);
        match cond_op {
            Some(op) => self.terminate(Terminator::SwitchInt {
                discriminant: op,
                targets: vec![(0, end)],
                otherwise: body_block,
            }),
            None => self.terminate(Terminator::Goto { target: end }),
        }

        // 体块
        self.switch_to(body_block);
        let base = self.scopes.len();
        let mark = self.begin_scope();
        self.loop_local_marks.push(self.locals.len());
        self.loops.push((head, end, base));
        for stmt in &body.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &body.tail {
            // 尾表达式的值被丢弃，但**副作用必须留下**。
            // `lower_expr` 只"算"不"发射"（Call 的 assign 由调用方做），
            // 直接丢弃它会让 `while ... { uart_putc(b) }` 这种循环体整条消失（P0）。
            self.lower_tail_or_stmt(tail);
        }
        self.end_scope(mark);
        self.end_scope(mark);
        self.loops.pop();
        self.loop_local_marks.pop();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: head });
        }

        let may_after = self.may_init.clone();
        self.branch_bases.pop();
        self.reset_init(&init_before, &fields_before);
        // R19：循环后 may-init = 进入前 ∪ 循环体内可能整体初始化（并集；读仍按 initialized 的 must-init）。
        for i in 0..self.locals.len() {
            let a = may_before.get(i).copied().unwrap_or(false);
            let b = may_after.get(i).copied().unwrap_or(false);
            self.may_init[i] = a || b;
        }
        self.may_init.resize(self.locals.len(), false);
        self.switch_to(end);
    }

    /// `for i in start..end { body }` → `i = start; head: if i < end { body; i = i + 1; goto head }`。
    ///
    /// `continue` 跳到自增块（不是条件块）——和 Rust 一致：`continue` 之后仍会自增，
    /// 否则 `for ... { continue }` 会死循环。范围两端在循环外只求值一次。
    fn lower_for(
        &mut self,
        local: &LocalId,
        start: &HirExpr,
        end: &HirExpr,
        body: &l_hir::HirBlock,
    ) {
        let ty = start.ty.or(end.ty).unwrap_or(self.ret);
        let id = self.new_local(ty, "<for>", true);
        self.map_local(*local, id);
        self.mark_live(id);

        // i = start
        let Some(start_rv) = self.lower_expr(start) else {
            return;
        };
        self.emit(Statement::Assign {
            place: Place::local(id),
            value: start_rv,
        });

        // 终点只求值一次（`for i in 0..n()` 不会每轮调一次 n()）
        let Some(end_op) = self.lower_operand(end) else {
            return;
        };
        let end_tmp = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(end_tmp),
            value: rvalue_of_operand(end_op),
        });

        // R8：循环后初始化状态 = 进入前（保守）。
        self.branch_bases.push(self.locals.len());
        let init_before = self.initialized.clone();
        let fields_before = self.init_fields.clone();
        let may_before = self.may_init.clone();
        let head = self.new_block();
        let body_block = self.new_block();
        let inc = self.new_block();
        let after = self.new_block();

        self.terminate(Terminator::Goto { target: head });

        // head: i < end
        self.switch_to(head);
        let cond_tmp = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(cond_tmp),
            value: Rvalue::Binary {
                op: BinOp::Lt,
                lhs: Operand::Copy(Place::local(id)),
                rhs: Operand::Copy(Place::local(end_tmp)),
                ty: self.bool_ty,
            },
        });
        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(cond_tmp)),
            targets: vec![(0, after)],
            otherwise: body_block,
        });

        // body（continue → inc）
        self.switch_to(body_block);
        let mark = self.enter_loop_body(inc, after);
        self.loop_local_marks.push(self.locals.len());
        for stmt in &body.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &body.tail {
            self.lower_tail_or_stmt(tail);
        }
        self.end_scope(mark);
        self.loops.pop();
        self.loop_local_marks.pop();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: inc });
        }

        // inc: i = i + 1（checked 算术，和用户写 `i = i + 1` 同一套溢出语义）
        self.switch_to(inc);
        let one = Operand::Constant(ConstValue::Int { value: 1, ty });
        if let Some(rv) = self.lower_checked_arith(
            l_frontend::ast::BinOp::Add,
            Operand::Copy(Place::local(id)),
            one,
            ty,
        ) {
            self.emit(Statement::Assign {
                place: Place::local(id),
                value: rv,
            });
        }
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: head });
        }

        let may_after = self.may_init.clone();
        self.branch_bases.pop();
        self.reset_init(&init_before, &fields_before);
        // R19：循环后 may-init = 进入前 ∪ 循环体内可能整体初始化（并集；读仍按 initialized 的 must-init）。
        for i in 0..self.locals.len() {
            let a = may_before.get(i).copied().unwrap_or(false);
            let b = may_after.get(i).copied().unwrap_or(false);
            self.may_init[i] = a || b;
        }
        self.may_init.resize(self.locals.len(), false);
        self.switch_to(after);
    }

    /// `for x in xs { body }`（D63）：v1 只接 `&[T]` 切片。
    ///
    /// 降成 `i = 0; head: if i >= xs.len { break }; x = xs[i]; body; i += 1`，
    /// `continue` 跳到自增块（和范围 for 一致，不会死循环）；`xs` 只求值一次。
    /// R17：for-each 元素是否「可复制」（与 check.rs `element_copyable` 同规则：
    /// Copy 标量/引用，或纯数据 struct/enum/数组/元组；`CriticalSection` 除外）。
    fn for_each_elem_copyable(&self, ty: TyId, depth: u32) -> bool {
        if depth > 16 {
            return false;
        }
        if self.types.data(ty).is_copy(self.types) {
            return true;
        }
        match self.types.data(ty) {
            l_types::TyData::Array { elem, .. } => self.for_each_elem_copyable(*elem, depth + 1),
            l_types::TyData::Tuple(items) => items
                .iter()
                .all(|t| self.for_each_elem_copyable(*t, depth + 1)),
            l_types::TyData::Struct(id) => self
                .types
                .struct_def(*id)
                .map(|def| {
                    def.name != l_types::CRITICAL_SECTION_TYPE
                        && def
                            .fields
                            .iter()
                            .all(|f| self.for_each_elem_copyable(f.ty, depth + 1))
                })
                .unwrap_or(false),
            l_types::TyData::Enum(id) => self
                .types
                .enum_def(*id)
                .map(|def| {
                    def.variants.iter().all(|v| {
                        v.fields
                            .iter()
                            .all(|t| self.for_each_elem_copyable(*t, depth + 1))
                    })
                })
                .unwrap_or(false),
            _ => false,
        }
    }

    /// R17：for-each 元素绑定模式（与 check.rs `ForEach` 规则一致）：
    /// 0 = 复制（x: T）；1 = 共享引用（x: &T）；2 = 可变引用（x: &mut T）。
    /// `&Vec<T>` → 1；`&mut Vec<T>` → 2；`&[T]`/`&[T;N]`：Copy → 0（兼容）否则 1；
    /// `&mut [T]`/`&mut [T;N]`：Copy → 0（兼容）否则 2；值遍历 → 0。
    /// B2-R24（GL-11c）：Box 链自动解引用——先剥 Box 链再套用同一规则（`&Box<Vec<T>>` → 1/2；
    /// `&Box<[T;N]>`：Copy → 0 否则 1/2；值 `Box<...>` → 0）。
    fn for_each_mode(&self, iter_ty: TyId, elem_ty: TyId) -> u8 {
        use l_types::TyData as T;
        let (is_ref, mutable, base) = Self::for_each_unwrap_box(self.types, iter_ty);
        if !is_ref {
            // 2027-01-02 GL-11a：值 Vec 的 owned 元素 → 消费式遍历（mode 3）。
            if matches!(self.types.data(base), T::Vec(_))
                && !self.for_each_elem_copyable(elem_ty, 0)
            {
                return 3;
            }
            return 0;
        }
        match self.types.data(base) {
            T::Vec(_) => {
                if mutable {
                    2
                } else {
                    1
                }
            }
            T::Array { .. } | T::Slice(_) => {
                // Copy 元素：`&`/`&mut` 数组/切片保持旧「元素复制」（x: T，兼容）；
                // 非 Copy：`&` → 1（&T），`&mut` → 2（&mut T）。
                if self.for_each_elem_copyable(elem_ty, 0) {
                    0
                } else if mutable {
                    2
                } else {
                    1
                }
            }
            _ => 0,
        }
    }

    /// B2-R24（GL-11c）：for-each 迭代类型剥 Box 链（值 / 引用内）→ (是否引用, 引用可变, 基础类型)。
    fn for_each_unwrap_box(types: &TypeTable, iter_ty: TyId) -> (bool, bool, TyId) {
        let mut base = iter_ty;
        while let l_types::TyData::Box(inner) = types.data(base) {
            base = *inner;
        }
        if let l_types::TyData::Ref { mutable, inner } = types.data(base) {
            let (mutable, mut b2) = (*mutable, *inner);
            while let l_types::TyData::Box(i) = types.data(b2) {
                b2 = *i;
            }
            return (true, mutable, b2);
        }
        (false, false, base)
    }

    fn lower_for_each(&mut self, local: &LocalId, iter: &HirExpr, body: &l_hir::HirBlock) {
        let Some(iter_ty) = iter.ty else {
            return;
        };
        // R8：循环后初始化状态 = 进入前（保守 may-init）。
        self.branch_bases.push(self.locals.len());
        let init_before = self.initialized.clone();
        let fields_before = self.init_fields.clone();
        let may_before = self.may_init.clone();
        // D63 扩展：数组 / `&[T;N]` / `Vec<T>` 走索引式遍历；切片仍走胖指针路径。
        // B2-R24：Box 链（值或引用内）剥壳后按基础容器判定（`Box<Vec<T>>`/`Box<[T;N]>`/`&Box<...>` 也走索引式）。
        let (_, _, base_ty) = Self::for_each_unwrap_box(self.types, iter_ty);
        let needs_indexed = matches!(
            self.types.data(base_ty),
            l_types::TyData::Array { .. } | l_types::TyData::Vec(_)
        );
        if needs_indexed {
            return self.lower_for_each_indexed(local, iter, iter_ty, body);
        }
        // 2027-01-01 GL-11c：`HashMap<i64, i64>` 直接 for-each（值/`&m`/`&mut m`/Box 链）——快照式。
        if matches!(self.types.data(base_ty), l_types::TyData::HashMap { .. }) {
            return self.lower_for_each_hashmap(local, iter, iter_ty, body);
        }
        let elem_ty = match self.types.data(iter_ty) {
            l_types::TyData::Slice(e) => *e,
            l_types::TyData::Ref { inner, .. } => match self.types.data(*inner) {
                l_types::TyData::Slice(e) => *e,
                _ => return,
            },
            _ => return,
        };
        // R17：借用遍历模式（切片引用非 Copy → x: &T/&mut T；Copy 保持旧复制）。
        let mode = self.for_each_mode(iter_ty, elem_ty);
        // 降级期 TypeTable 只读：checker 已为借用模式登记 x 的类型 `&T`/`&mut T`，这里只查。
        let ref_ty = if mode == 1 || mode == 2 {
            self.types.existing_reference(mode == 2, elem_ty)
        } else {
            None
        };
        let Some(iter_rv) = self.lower_expr(iter) else {
            return;
        };
        // 第 237 轮：迭代器临时用非 `tmp` 名字（`<for-iter>`）——这样 `for x in v[a..b]` /
        // `for x in &v` 的借用事实不会在语句结束被当作临时引用释放，循环体内改 `v` 会被借用检查拒绝。
        let it = self.new_local(iter_ty, "<for-iter>", false);
        self.mark_live(it);
        self.emit(Statement::Assign {
            place: Place::local(it),
            value: iter_rv,
        });

        let usize_ty = self.usize_ty;
        let idx = self.new_local(usize_ty, "<for-idx>", true);
        self.mark_live(idx);
        self.emit(Statement::Assign {
            place: Place::local(idx),
            value: Rvalue::Const(ConstValue::Int {
                value: 0,
                ty: usize_ty,
            }),
        });

        // 胖指针：前半 ptr、后半 len（offset = 总大小 / 2，与 Index 降级一致）
        let len_off = self.types.layout_of(iter_ty).size / 2;
        let mut len_place = Place::local(it);
        len_place.projections.push(Projection::Field {
            name: "len".to_string(),
            ty: usize_ty,
            offset: len_off,
        });
        let len_tmp = self.new_live_temp(usize_ty);
        self.emit(Statement::Assign {
            place: Place::local(len_tmp),
            value: Rvalue::Use(len_place),
        });

        let stride = self.types.layout_of(elem_ty).size;
        // R17：copy 模式预建 `<for-elem>`（旧语义）；借用模式在循环体作用域内每轮建 x: &T/&mut T。
        let elem_local = if mode == 0 {
            let e = self.new_local(elem_ty, "<for-elem>", false);
            self.map_local(*local, e);
            self.mark_live(e);
            Some(e)
        } else {
            None
        };

        let head = self.new_block();
        let body_block = self.new_block();
        let inc = self.new_block();
        let after = self.new_block();

        self.terminate(Terminator::Goto { target: head });
        self.switch_to(head);
        let cond = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(cond),
            value: Rvalue::Binary {
                op: BinOp::Lt,
                lhs: Operand::Copy(Place::local(idx)),
                rhs: Operand::Copy(Place::local(len_tmp)),
                ty: self.bool_ty,
            },
        });
        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(cond)),
            targets: vec![(0, after)],
            otherwise: body_block,
        });

        self.switch_to(body_block);
        let mut elem_place = Place::local(it);
        elem_place.projections.push(Projection::Field {
            name: "ptr".to_string(),
            ty: elem_ty,
            offset: 0,
        });
        elem_place
            .projections
            .push(Projection::Deref { ty: elem_ty });
        elem_place.projections.push(Projection::Index {
            elem: elem_ty,
            stride,
            index: idx,
            const_index: None,
        });
        if mode == 0 {
            self.emit(Statement::Assign {
                place: Place::local(elem_local.expect("copy 模式应有 <for-elem>")),
                value: Rvalue::Use(elem_place.clone()),
            });
        }

        let mark = self.enter_loop_body(inc, after);
        self.loop_local_marks.push(self.locals.len());
        if mode != 0 {
            // R17：借用遍历——每轮把 x 绑定到元素地点（`&elem` / `&mut elem`）；x 在循环体作用域末 StorageDead。
            let ref_ty = ref_ty.expect("checker 已登记借用遍历元素引用类型");
            let x_local = self.new_local(ref_ty, "<for-elem-ref>", false);
            self.map_local(*local, x_local);
            self.mark_live(x_local);
            self.emit(Statement::Assign {
                place: Place::local(x_local),
                value: Rvalue::Ref {
                    place: elem_place,
                    mutable: mode == 2,
                    ty: ref_ty,
                },
            });
        }
        for stmt in &body.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &body.tail {
            self.lower_tail_or_stmt(tail);
        }
        self.end_scope(mark);
        self.loops.pop();
        self.loop_local_marks.pop();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: inc });
        }

        self.switch_to(inc);
        let one = Operand::Constant(ConstValue::Int {
            value: 1,
            ty: usize_ty,
        });
        if let Some(rv) = self.lower_checked_arith(
            l_frontend::ast::BinOp::Add,
            Operand::Copy(Place::local(idx)),
            one,
            usize_ty,
        ) {
            self.emit(Statement::Assign {
                place: Place::local(idx),
                value: rv,
            });
        }
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: head });
        }

        let may_after = self.may_init.clone();
        self.branch_bases.pop();
        self.reset_init(&init_before, &fields_before);
        // R19：循环后 may-init = 进入前 ∪ 循环体内可能整体初始化（并集；读仍按 initialized 的 must-init）。
        for i in 0..self.locals.len() {
            let a = may_before.get(i).copied().unwrap_or(false);
            let b = may_after.get(i).copied().unwrap_or(false);
            self.may_init[i] = a || b;
        }
        self.may_init.resize(self.locals.len(), false);
        self.switch_to(after);
        // R17：借用遍历的迭代器临时（`&[T]`/`&[T;N]` 引用）在循环出口释放 → 循环后容器可再用；
        // copy 路径保持旧行为（迭代器临时仍活到外层作用域末，兼容既有借用保守性）。
        if mode != 0 {
            let i = it.0 as usize;
            if self.live.get(i).copied() == Some(true) {
                self.live[i] = false;
                self.emit(Statement::StorageDead(it));
            }
        }
    }

    /// D63 扩展：索引式遍历——`[T;N]`、`&[T;N]`、`Vec<T>`。
    ///
    /// 形状同切片遍历：`i = 0; head: i < len; x = <元素>; body; i += 1`。
    /// `continue` 跳到自增块；被遍历值只求值一次；数组长度来自类型常量，Vec 长度来自 `vec_len`。
    /// 2027-01-01 GL-11c：HashMap 直接 for-each——快照式键值对迭代。
    ///
    /// `for (k, v) in m` / `&m` / `&mut m` / Box 链：先 `hashmap_entries(m)` 生成 `Vec<(i64, i64)>` 快照
    /// （owned；循环体内可改/移 `m`，与 `hashmap_entries(m)` 后再遍历同语义），再复用索引式 Vec 遍历
    /// （元素 `(i64, i64)` 按值复制；`for (k, v)` 的元组解构由 parser 去糖为隐藏局部 + `let (k, v) = …`）。
    fn lower_for_each_hashmap(
        &mut self,
        local: &LocalId,
        iter: &HirExpr,
        iter_ty: TyId,
        body: &l_hir::HirBlock,
    ) {
        let mut map_ty = iter_ty;
        loop {
            match self.types.data(map_ty).clone() {
                l_types::TyData::Box(inner) => map_ty = inner,
                l_types::TyData::Ref { inner, .. } => map_ty = inner,
                _ => break,
            }
        }
        if !matches!(self.types.data(map_ty), l_types::TyData::HashMap { .. }) {
            return;
        }
        let mut map_place = match self.try_place(iter) {
            Some(p) => p,
            None => {
                let Some(rv) = self.lower_expr(iter) else {
                    return;
                };
                let id = self.new_live_temp(iter_ty);
                self.emit(Statement::Assign {
                    place: Place::local(id),
                    value: rv,
                });
                Place::local(id)
            }
        };
        // 值 Box 链/引用 → Deref 到 HashMap 本身（`&m` 表达式经上面的临时引用同样落到 Deref）。
        let mut cur = iter_ty;
        loop {
            match self.types.data(cur).clone() {
                l_types::TyData::Box(inner) => {
                    map_place.projections.push(Projection::Deref { ty: inner });
                    cur = inner;
                }
                l_types::TyData::Ref { inner, .. } => {
                    map_place.projections.push(Projection::Deref { ty: inner });
                    cur = inner;
                }
                _ => break,
            }
        }
        let i64_ty = self.i64_ty;
        let Some(pair_ty) = self.types.existing_tuple(&[i64_ty, i64_ty]) else {
            return;
        };
        let Some(vec_ty) = self.types.existing_vec(pair_ty) else {
            return;
        };
        // 用普通具名局部（非 `tmp`/`<...>`）→ 参与作用域末自动 Drop（`tmp` 名会被 should_auto_drop 排除）。
        let snap = self.new_local(vec_ty, "for_hashmap_entries", false);
        self.mark_live(snap);
        self.emit(Statement::Assign {
            place: Place::local(snap),
            value: Rvalue::HashMapEntries {
                map: map_place,
                ret: vec_ty,
            },
        });
        // 合成 HIR 局部：通过 `synthetic_locals` 覆盖表指向快照 MIR 局部（不占真实 HIR 局部槽位）。
        let synthetic_id = l_hir::LocalId(u32::MAX - 1);
        self.synthetic_locals.insert(synthetic_id.0, snap);
        let synthetic = l_hir::HirExpr {
            kind: l_hir::HirExprKind::Local(synthetic_id),
            ty: Some(vec_ty),
            span: iter.span,
        };
        self.lower_for_each_indexed(local, &synthetic, vec_ty, body);
    }

    fn lower_for_each_indexed(
        &mut self,
        local: &LocalId,
        iter: &HirExpr,
        iter_ty: TyId,
        body: &l_hir::HirBlock,
    ) {
        let usize_ty = self.usize_ty;
        // B2-R24（GL-11c）：Box 链自动解引用——收集从 iter 到基础容器（Vec/Array）的 Deref 目标类型序列：
        // 外层 Box 链（值）→ 可选 Ref → 引用内 Box 链；基础为 Vec/Array（Slice 走胖指针路径）。
        // 例：`Box<Vec<T>>` → [Vec]；`&Box<Vec<T>>` → [Box<Vec<T>>, Vec]；`Box<[T;N]>` → [[T;N]]；
        // `&Box<[T;N]>` → [Box<[T;N]>, [T;N]]；`&Vec<T>` → [Vec]；`&[T;N]` → [[T;N]]；值 → []。
        let mut derefs: Vec<TyId> = Vec::new();
        let mut cur = iter_ty;
        while let l_types::TyData::Box(inner) = self.types.data(cur).clone() {
            derefs.push(inner);
            cur = inner;
        }
        let mut is_ref = false;
        if let l_types::TyData::Ref { inner, .. } = self.types.data(cur).clone() {
            is_ref = true;
            derefs.push(inner);
            cur = inner;
            while let l_types::TyData::Box(inner) = self.types.data(cur).clone() {
                derefs.push(inner);
                cur = inner;
            }
        }
        let (elem_ty, len_const, is_vec) = match self.types.data(cur).clone() {
            l_types::TyData::Array { elem, len } => (elem, Some(len), false),
            l_types::TyData::Vec(e) => (e, None, true),
            _ => return,
        };
        let mode = self.for_each_mode(iter_ty, elem_ty);
        // 降级期 TypeTable 只读：checker 已为借用模式登记 x 的类型 `&T`/`&mut T`，这里只查。
        let ref_ty = if mode == 1 || mode == 2 {
            self.types.existing_reference(mode == 2, elem_ty)
        } else {
            None
        };

        // R8：循环后初始化状态 = 进入前（保守 may-init）。
        self.branch_bases.push(self.locals.len());
        let init_before = self.initialized.clone();
        let fields_before = self.init_fields.clone();
        let may_before = self.may_init.clone();
        // D63：`Vec` 的 `for x in v` **不消费 v**——直接用 v 的 place 读 len/get，
        // 不复制到临时；否则复制会被 move 语义当成 move（后续 use-after-move/
        // double-drop 误报），隐式 Drop 语义也会被改变。
        let it: Place = if !is_ref {
            match self.try_place(iter) {
                Some(p) => {
                    // R8：读未初始化的被遍历 Vec → 拒绝。
                    if !self.uninit_read_ok(&p, iter.span) {
                        return;
                    }
                    p
                }
                None => {
                    let Some(iter_rv) = self.lower_expr(iter) else {
                        return;
                    };
                    let id = self.new_live_temp(iter_ty);
                    self.emit(Statement::Assign {
                        place: Place::local(id),
                        value: iter_rv,
                    });
                    Place::local(id)
                }
            }
        } else {
            let Some(iter_rv) = self.lower_expr(iter) else {
                return;
            };
            // R17：借用遍历（`&v`/`&mut v`/`&arr`/`&mut arr`）的迭代器临时**不能叫 `tmp`**——
            // 借用检查对 `tmp` 持有者按语句作用域释放（l-borrow L575），否则循环内改/移容器不被拒绝；
            // 用 `<for-iter>` 命名，借用活到循环出口的 StorageDead（见下方释放）。
            let id = if mode != 0 {
                let id = self.new_local(iter_ty, "<for-iter>", false);
                self.mark_live(id);
                id
            } else {
                self.new_live_temp(iter_ty)
            };
            self.emit(Statement::Assign {
                place: Place::local(id),
                value: iter_rv,
            });
            Place::local(id)
        };

        let idx = self.new_local(usize_ty, "<for-idx>", true);
        self.mark_live(idx);
        self.emit(Statement::Assign {
            place: Place::local(idx),
            value: Rvalue::Const(ConstValue::Int {
                value: 0,
                ty: usize_ty,
            }),
        });

        let len_tmp = self.new_live_temp(usize_ty);
        // Vec 地点：`it` 沿 derefs（Box 链/引用）剥到 Vec 本身；值 Vec 为 it 自身。
        let mut vec_place = it.clone();
        for t in &derefs {
            vec_place.projections.push(Projection::Deref { ty: *t });
        }
        if mode == 3 {
            // 2027-01-02 OQ-U-09：消费式遍历前压缩墓碑（存活元素稳定前移、len=存活数），
            // 之后每轮 VecRemove(0) 只会移出存活元素。
            let tmp = self.new_live_temp(self.unit_ty);
            self.emit(Statement::Assign {
                place: Place::local(tmp),
                value: Rvalue::VecCompact {
                    vec: vec_place.clone(),
                    elem: elem_ty,
                    ret: self.unit_ty,
                },
            });
        }
        if is_vec {
            self.emit(Statement::Assign {
                place: Place::local(len_tmp),
                value: Rvalue::VecLen {
                    value: Operand::Copy(vec_place.clone()),
                    ret: usize_ty,
                },
            });
        } else {
            self.emit(Statement::Assign {
                place: Place::local(len_tmp),
                value: Rvalue::Const(ConstValue::Int {
                    value: len_const.unwrap_or(0),
                    ty: usize_ty,
                }),
            });
        }

        let stride = self.types.layout_of(elem_ty).size;
        // R17：copy 模式预建 `<for-elem>`（旧语义）；借用模式每轮在循环体作用域内建 x: &T/&mut T。
        let elem_local = if mode == 0 {
            let e = self.new_local(elem_ty, "<for-elem>", false);
            self.map_local(*local, e);
            self.mark_live(e);
            Some(e)
        } else {
            None
        };

        let head = self.new_block();
        let body_block = self.new_block();
        let inc = self.new_block();
        let after = self.new_block();

        self.terminate(Terminator::Goto { target: head });
        self.switch_to(head);
        let cond = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(cond),
            value: Rvalue::Binary {
                op: BinOp::Lt,
                lhs: Operand::Copy(Place::local(idx)),
                rhs: Operand::Copy(Place::local(len_tmp)),
                ty: self.bool_ty,
            },
        });
        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(cond)),
            targets: vec![(0, after)],
            otherwise: body_block,
        });

        self.switch_to(body_block);
        // 元素地点：`it` 沿 derefs（Box 链/引用）→（Vec：Field(ptr)→Deref）→ Index。
        // 值数组：derefs 空 → 直接 Index；`&[T;N]`/`&Box<[T;N]>`：Deref 链 → Index；
        // `&Vec`/`&Box<Vec>`：Deref 链 → Field(ptr)→Deref → Index。
        let mut elem_place = it.clone();
        for t in &derefs {
            elem_place.projections.push(Projection::Deref { ty: *t });
        }
        if is_vec {
            elem_place.projections.push(Projection::Field {
                name: "ptr".to_string(),
                ty: elem_ty,
                offset: 0,
            });
            elem_place
                .projections
                .push(Projection::Deref { ty: elem_ty });
        }
        elem_place.projections.push(Projection::Index {
            elem: elem_ty,
            stride,
            index: idx,
            const_index: None,
        });
        if is_vec && (mode == 1 || mode == 2) {
            // 2027-01-02 OQ-U-09：借用遍历跳过墓碑（Vec 含已移出槽位）；死槽直接到 inc。
            let alive = self.new_live_temp(self.bool_ty);
            self.emit(Statement::Assign {
                place: Place::local(alive),
                value: Rvalue::VecAlive {
                    vec: vec_place.clone(),
                    index: Operand::Copy(Place::local(idx)),
                    elem: elem_ty,
                    ret: self.bool_ty,
                },
            });
            let keep = self.new_block();
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(alive)),
                targets: vec![(0, inc)],
                otherwise: keep,
            });
            self.switch_to(keep);
        }
        if mode == 0 {
            if is_vec {
                self.emit(Statement::Assign {
                    place: Place::local(elem_local.expect("copy 模式应有 <for-elem>")),
                    value: Rvalue::VecGet {
                        vec: vec_place.clone(),
                        index: Operand::Copy(Place::local(idx)),
                        elem: elem_ty,
                        ret: elem_ty,
                    },
                });
            } else {
                self.emit(Statement::Assign {
                    place: Place::local(elem_local.expect("copy 模式应有 <for-elem>")),
                    value: Rvalue::Use(elem_place.clone()),
                });
            }
        }

        let mark = self.enter_loop_body(inc, after);
        self.loop_local_marks.push(self.locals.len());
        if mode == 3 {
            // 2027-01-02 GL-11a：消费式遍历——每轮从 Vec 头部移出（VecRemove 索引 0，元素所有权交给 x），
            // x 在循环体作用域末自动 Drop/按 body 移动；break 时剩余元素由 Vec 自身作用域 Drop。
            let x_local = self.new_local(elem_ty, "<for-elem-own>", false);
            self.map_local(*local, x_local);
            self.mark_live(x_local);
            self.emit(Statement::Assign {
                place: Place::local(x_local),
                value: Rvalue::VecRemove {
                    vec: vec_place.clone(),
                    index: Operand::Constant(ConstValue::Int {
                        value: 0,
                        ty: usize_ty,
                    }),
                    elem: elem_ty,
                    ret: elem_ty,
                },
            });
        } else if mode != 0 {
            // R17：借用遍历——每轮把 x 绑定到元素地点（`&elem` / `&mut elem`）。
            let ref_ty = ref_ty.expect("checker 已登记借用遍历元素引用类型");
            let x_local = self.new_local(ref_ty, "<for-elem-ref>", false);
            self.map_local(*local, x_local);
            self.mark_live(x_local);
            self.emit(Statement::Assign {
                place: Place::local(x_local),
                value: Rvalue::Ref {
                    place: elem_place,
                    mutable: mode == 2,
                    ty: ref_ty,
                },
            });
        }
        for stmt in &body.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &body.tail {
            self.lower_tail_or_stmt(tail);
        }
        self.end_scope(mark);
        self.loops.pop();
        self.loop_local_marks.pop();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: inc });
        }

        self.switch_to(inc);
        let one = Operand::Constant(ConstValue::Int {
            value: 1,
            ty: usize_ty,
        });
        if let Some(rv) = self.lower_checked_arith(
            l_frontend::ast::BinOp::Add,
            Operand::Copy(Place::local(idx)),
            one,
            usize_ty,
        ) {
            self.emit(Statement::Assign {
                place: Place::local(idx),
                value: rv,
            });
        }
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: head });
        }

        let may_after = self.may_init.clone();
        self.branch_bases.pop();
        self.reset_init(&init_before, &fields_before);
        // R19：循环后 may-init = 进入前 ∪ 循环体内可能整体初始化（并集；读仍按 initialized 的 must-init）。
        for i in 0..self.locals.len() {
            let a = may_before.get(i).copied().unwrap_or(false);
            let b = may_after.get(i).copied().unwrap_or(false);
            self.may_init[i] = a || b;
        }
        self.may_init.resize(self.locals.len(), false);
        self.switch_to(after);
        // R17：借用遍历的迭代器临时（`&v`/`&mut v`/`&arr`/`&mut arr`）在循环出口释放 → 循环后容器可再用。
        if (mode == 1 || mode == 2) && it.projections.is_empty() {
            let id = it.local;
            if self.live.get(id.0 as usize).copied() == Some(true) {
                self.live[id.0 as usize] = false;
                self.emit(Statement::StorageDead(id));
            }
        }
    }

    fn lower_loop(&mut self, body: &l_hir::HirBlock) {
        // R8：循环后初始化状态 = 进入前（保守 may-init；break 路径赋值也不计入）。
        self.branch_bases.push(self.locals.len());
        let init_before = self.initialized.clone();
        let fields_before = self.init_fields.clone();
        let may_before = self.may_init.clone();
        let head = self.new_block();
        let end = self.new_block();

        self.terminate(Terminator::Goto { target: head });

        self.switch_to(head);
        let mark = self.enter_loop_body(head, end);
        self.loop_local_marks.push(self.locals.len());
        for stmt in &body.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &body.tail {
            // 同 `lower_while`：丢弃值，但保留副作用（别让循环体里的调用消失）
            self.lower_tail_or_stmt(tail);
        }
        self.end_scope(mark);
        self.loops.pop();
        self.loop_local_marks.pop();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: head });
        }

        let may_after = self.may_init.clone();
        self.branch_bases.pop();
        self.reset_init(&init_before, &fields_before);
        // R19：循环后 may-init = 进入前 ∪ 循环体内可能整体初始化（并集；读仍按 initialized 的 must-init）。
        for i in 0..self.locals.len() {
            let a = may_before.get(i).copied().unwrap_or(false);
            let b = may_after.get(i).copied().unwrap_or(false);
            self.may_init[i] = a || b;
        }
        self.may_init.resize(self.locals.len(), false);
        self.switch_to(end);
    }

    // ---------------- 表达式 ----------------

    /// 2027-01-02 GL-04f：`&String`/`&&str` 等引用链在格式化前自动解引用到 `String`/`&str`。
    /// 引用操作数是地点（`Operand::Copy(place)`）时，直接叠加 `Deref` 投影即可（只读，不消费）。
    fn deref_format_operand(&self, op: Operand, mut ty: TyId, n: u32) -> Option<Operand> {
        let Operand::Copy(mut place) = op else {
            return None;
        };
        for _ in 0..n {
            let inner = match self.types.data(ty) {
                TyData::Ref { inner, .. } => *inner,
                _ => return None,
            };
            place.projections.push(Projection::Deref { ty: inner });
            ty = inner;
        }
        Some(Operand::Copy(place))
    }

    /// L5-format D：把 HIR 的 `Format` 字面量降成 MIR 片段表
    /// （`format` / `print` / `format_into` 三个 sink 共用这一份）。
    fn lower_format_parts(&mut self, fmt: &l_hir::HirExpr) -> Option<Vec<crate::mir::FormatPart>> {
        let l_hir::HirExprKind::Format { parts } = &fmt.kind else {
            return None;
        };
        let mut mir_parts = Vec::new();
        for p in parts {
            match p {
                l_hir::HirFormatPart::Lit(text) => {
                    let index = self.strings.len() as u32;
                    self.strings.push(text.clone());
                    mir_parts.push(crate::mir::FormatPart::Lit { index });
                }
                l_hir::HirFormatPart::Named(_) => return None,
                l_hir::HirFormatPart::Interp { expr: e, spec } => {
                    let ety = e.ty?;
                    let value = self.lower_operand(e)?;
                    let mut base = ety;
                    let mut refs = 0u32;
                    while let TyData::Ref { inner, .. } = self.types.data(base) {
                        base = *inner;
                        refs += 1;
                    }
                    if refs >= 1 && matches!(self.types.data(base), TyData::String) {
                        let value = self.deref_format_operand(value, ety, refs)?;
                        mir_parts.push(crate::mir::FormatPart::String { value, spec: *spec });
                    } else if refs >= 2 && matches!(self.types.data(base), TyData::Str) {
                        let value = self.deref_format_operand(value, ety, refs - 1)?;
                        mir_parts.push(crate::mir::FormatPart::Str { value, spec: *spec });
                    } else if refs >= 1
                        && (self.types.is_integer(base)
                            || self.types.is_float(base)
                            || matches!(self.types.data(base), TyData::Bool | TyData::Char))
                    {
                        // 2027-01-02 GL-04f：标量引用链自动解引用后按基础标量类型格式化。
                        let value = self.deref_format_operand(value, ety, refs)?;
                        if self.types.is_integer(base) {
                            mir_parts.push(crate::mir::FormatPart::Int {
                                value,
                                ty: base,
                                spec: *spec,
                            });
                        } else if self.types.is_float(base) {
                            mir_parts.push(crate::mir::FormatPart::Float {
                                value,
                                ty: base,
                                spec: *spec,
                            });
                        } else if matches!(self.types.data(base), TyData::Bool) {
                            mir_parts.push(crate::mir::FormatPart::Bool { value, spec: *spec });
                        } else {
                            mir_parts.push(crate::mir::FormatPart::Char { value, spec: *spec });
                        }
                    } else if self.types.is_integer(ety) {
                        mir_parts.push(crate::mir::FormatPart::Int {
                            value,
                            ty: ety,
                            spec: *spec,
                        });
                    } else if self.types.is_float(ety) {
                        // 浮点：`f32` 在 codegen 里先 fpext 成 f64（统一按 double 格式化）
                        mir_parts.push(crate::mir::FormatPart::Float {
                            value,
                            ty: ety,
                            spec: *spec,
                        });
                    } else if matches!(self.types.data(ety), l_types::TyData::Bool) {
                        mir_parts.push(crate::mir::FormatPart::Bool { value, spec: *spec });
                    } else if matches!(self.types.data(ety), l_types::TyData::String) {
                        // 2027-01-01 GL-04f：`String` 值直接插值（不消费；codegen 读 ptr/len，同 &str 填充）。
                        mir_parts.push(crate::mir::FormatPart::String { value, spec: *spec });
                    } else if matches!(self.types.data(ety), l_types::TyData::Char) {
                        // 2027-01-01 GL-04f：`char` UTF-8 编码输出（宽度按 UTF-8 字节；同 &str 填充）。
                        mir_parts.push(crate::mir::FormatPart::Char { value, spec: *spec });
                    } else if matches!(self.types.data(ety), l_types::TyData::Ptr { .. }) {
                        // 2027-01-01 GL-04f（GAP-19 条件 1）：裸指针 → `0x` + 小写十六进制。
                        // 复用整数格式化：先 ptrtoint 成 u64，再 `Lit("0x")` + `Int{radix: Hex}`；
                        // HIR 已拒绝任何格式说明符，这里用 plain + Hex（宽度/对齐/零填充均无）。
                        let u64_ty = self.u64_ty();
                        let ptr_tmp = self.new_live_temp(u64_ty);
                        self.emit(Statement::Assign {
                            place: Place::local(ptr_tmp),
                            value: Rvalue::Cast {
                                operand: value,
                                ty: u64_ty,
                                from: ety,
                            },
                        });
                        let index = match self.strings.iter().position(|s| s == "0x") {
                            Some(i) => i as u32,
                            None => {
                                self.strings.push("0x".to_string());
                                (self.strings.len() - 1) as u32
                            }
                        };
                        mir_parts.push(crate::mir::FormatPart::Lit { index });
                        let mut hex = l_frontend::ast::FormatSpec::plain();
                        hex.radix = l_frontend::ast::FormatRadix::HexLower;
                        mir_parts.push(crate::mir::FormatPart::Int {
                            value: Operand::Copy(Place::local(ptr_tmp)),
                            ty: u64_ty,
                            spec: hex,
                        });
                    } else {
                        mir_parts.push(crate::mir::FormatPart::Str { value, spec: *spec });
                    }
                }
            }
        }
        Some(mir_parts)
    }

    fn lower_expr(&mut self, expr: &HirExpr) -> Option<Rvalue> {
        let ty = expr.ty?;

        match &expr.kind {
            // `str` / `Format` 没有布局，绝不能到降级这一步。
            // check 会先拦下；走到这里说明语义层漏了——显式报错，不静默。
            HirExprKind::StrLit { value } => {
                // L8b-5：字面量字节进 `Mir.strings`（去重），值是 &str 胖指针
                let idx = match self.strings.iter().position(|s| s == value) {
                    Some(i) => i as u32,
                    None => {
                        self.strings.push(value.clone());
                        (self.strings.len() - 1) as u32
                    }
                };
                Some(Rvalue::StrLit {
                    index: idx,
                    ty: expr.ty?,
                })
            }
            HirExprKind::Format { .. } => {
                self.diags.push(Diagnostic::error(
                    codes::FORMAT_MISUSE,
                    expr.span,
                    "`Format` 只能传给 print/log/format，不能当普通值",
                ));
                None
            }
            HirExprKind::Int { value, .. } => {
                Some(Rvalue::Const(ConstValue::Int { value: *value, ty }))
            }
            HirExprKind::Float { value, .. } => {
                Some(Rvalue::Const(ConstValue::Float { value: *value, ty }))
            }
            HirExprKind::Bool(b) => Some(Rvalue::Const(ConstValue::Bool(*b))),
            HirExprKind::Char(c) => Some(Rvalue::Const(ConstValue::Char(*c))),
            HirExprKind::Str(_) => None,

            HirExprKind::Local(id) => {
                let local = self.lookup(*id)?;
                let place = Place::local(local);
                // R8：`let g = s` / 闭包捕获 / 直接值读未初始化局部 → E-UNINIT-USE。
                if !self.uninit_read_ok(&place, expr.span) {
                    return None;
                }
                Some(Rvalue::Use(place))
            }

            HirExprKind::Binary { op, lhs, rhs } => {
                // 指针算术：`p + n` / `p - n` 按元素大小偏移。
                //
                // **先降左值、再从操作数取类型**：check 期会把类型写回 `lhs.ty`，
                // 但嵌套写法（`(p + i) + j`）里内层节点的注解可能缺失，
                // 只看 `lhs.ty` 会静默降级失败（见测试 I-16）。
                let lhs_op = self.lower_operand(lhs);
                let lhs_ty = lhs_op.as_ref().and_then(|o| self.operand_ty(o)).or(lhs.ty);
                if matches!(
                    op,
                    l_frontend::ast::BinOp::Add | l_frontend::ast::BinOp::Sub
                ) {
                    let elem = lhs_ty.and_then(|lt| match self.types.data(lt) {
                        l_types::TyData::Ptr { inner, .. } | l_types::TyData::Ref { inner, .. } => {
                            Some(*inner)
                        }
                        _ => None,
                    });
                    if let Some(elem) = elem {
                        let base = lhs_op?;
                        let index = self.lower_operand(rhs)?;
                        return Some(Rvalue::PtrOffset {
                            base,
                            index,
                            elem,
                            negate: matches!(op, l_frontend::ast::BinOp::Sub),
                        });
                    }
                }
                use l_frontend::ast::BinOp as B;
                // 第 239 轮：`&str`/`&mut str` 的 `==`/`!=` 按**内容**比较（复用 `str_eq` 的字节比较）；
                // 不能落到通用 `icmp`（那会对 16 字节胖指针生成非法 IR）。
                let is_str_ref = |ty: TyId| -> bool {
                    matches!(
                        self.types.data(ty),
                        l_types::TyData::Ref { inner, .. }
                            if matches!(self.types.data(*inner), l_types::TyData::Str)
                    )
                };
                if matches!(op, B::Eq | B::Ne)
                    && lhs_ty.map(is_str_ref).unwrap_or(false)
                    && rhs.ty.map(is_str_ref).unwrap_or(false)
                {
                    let a = lhs_op?;
                    let b = self.lower_operand(rhs)?;
                    let bool_ty = self.bool_ty;
                    let eq = self.new_live_temp(bool_ty);
                    self.emit(Statement::Assign {
                        place: Place::local(eq),
                        value: Rvalue::StrEq { a, b, ret: bool_ty },
                    });
                    if matches!(op, B::Ne) {
                        let ne = self.new_live_temp(bool_ty);
                        self.emit(Statement::Assign {
                            place: Place::local(ne),
                            value: Rvalue::Binary {
                                op: BinOp::Ne,
                                lhs: Operand::Copy(Place::local(eq)),
                                rhs: Operand::Constant(ConstValue::Bool(true)),
                                ty: bool_ty,
                            },
                        });
                        return Some(Rvalue::Use(Place::local(ne)));
                    }
                    return Some(Rvalue::Use(Place::local(eq)));
                }
                // 2027-01-01 GL-11a：枚举 `==`/`!=`（仅无载荷/标量载荷枚举；checker 已保证）。
                // 走 `Rvalue::EnumEq` + 按枚举类型生成的 `@__man_enum_eq_<ty>` helper（tag + 字段比较）。
                let is_enum =
                    |ty: TyId| -> bool { matches!(self.types.data(ty), l_types::TyData::Enum(_)) };
                if matches!(op, B::Eq | B::Ne)
                    && lhs_ty.map(is_enum).unwrap_or(false)
                    && rhs.ty.map(is_enum).unwrap_or(false)
                {
                    let enum_ty = lhs_ty?;
                    let a = lhs_op?;
                    let b = self.lower_operand(rhs)?;
                    let bool_ty = self.bool_ty;
                    let eq = self.new_live_temp(bool_ty);
                    self.emit(Statement::Assign {
                        place: Place::local(eq),
                        value: Rvalue::EnumEq {
                            a,
                            b,
                            enum_ty,
                            ret: bool_ty,
                        },
                    });
                    if matches!(op, B::Ne) {
                        let ne = self.new_live_temp(bool_ty);
                        self.emit(Statement::Assign {
                            place: Place::local(ne),
                            value: Rvalue::Binary {
                                op: BinOp::Ne,
                                lhs: Operand::Copy(Place::local(eq)),
                                rhs: Operand::Constant(ConstValue::Bool(true)),
                                ty: bool_ty,
                            },
                        });
                        return Some(Rvalue::Use(Place::local(ne)));
                    }
                    return Some(Rvalue::Use(Place::local(eq)));
                }
                // 第 246 轮：`&str`/`&mut str` 的 `<`/`<=`/`>`/`>=` 按**内容字典序**比较；
                // 不能落到通用 `icmp`（16 字节胖指针）；codegen 调 `@__man_str_cmp`。
                if matches!(op, B::Lt | B::Le | B::Gt | B::Ge)
                    && lhs_ty.map(is_str_ref).unwrap_or(false)
                    && rhs.ty.map(is_str_ref).unwrap_or(false)
                {
                    let a = lhs_op?;
                    let b = self.lower_operand(rhs)?;
                    let bool_ty = self.bool_ty;
                    let mop = match op {
                        B::Lt => BinOp::Lt,
                        B::Le => BinOp::Le,
                        B::Gt => BinOp::Gt,
                        _ => BinOp::Ge,
                    };
                    return Some(Rvalue::StrCmp {
                        a,
                        b,
                        op: mop,
                        ret: bool_ty,
                    });
                }
                // P0-11：`&&` / `||` 必须**短路**（右侧可能不求值）。
                // 以前它被当成普通二元 op，两边都求值 —— 那是静默错值。
                if matches!(op, B::And | B::Or)
                    && matches!(self.types.data(ty), l_types::TyData::Bool)
                {
                    return self.lower_short_circuit(*op, lhs_op?, rhs);
                }
                let l = lhs_op?;
                let r = self.lower_operand(rhs)?;

                // 除零 / 取余零：默认永远检查（LLVM 侧是 UB）。
                //
                // **但除数是编译期常量时可以在编译期判掉**：`x % 3` 里 3 不可能是 0，
                // 运行时再比一次纯属浪费——实测 `loop_mix` 每轮少两个比较后回到 C 的水平
                // （见 docs/l7/release-design.md §2.4）。
                //
                // 注意：`lower_operand` 会把字面量物化成临时变量，所以这里要看
                // **HIR 节点**，不能看降级出来的 Operand。
                let const_divisor = match &rhs.kind {
                    HirExprKind::Int { value, .. } => Some(*value),
                    _ => None,
                };
                // 浮点除法**不做检查**：IEEE 语义下 `x / 0.0` 是 inf/NaN，不是 panic。
                // （整数除零才是失败语义，见 §5.9）
                let is_float = self.types.is_float(ty);
                if matches!(op, B::Div | B::Rem) && !is_float {
                    // 只有「除数是常量且非 0」才省检查；常量 0 仍然要检查（会 panic）
                    if !matches!(const_divisor, Some(v) if v != 0) {
                        self.check_nonzero(&r, ty);
                    }
                    // 有符号除法：`MIN / -1` 在 LLVM 是 UB，必须检查。
                    // 除数是常量时只有 -1 需要，其它常量一律安全。
                    let need_min = match const_divisor {
                        Some(v) => v == u64::MAX, // -1 的补码
                        None => true,
                    };
                    if need_min {
                        self.check_min_div(&l, &r, ty);
                    }
                }
                // 移位越界：默认永远检查（LLVM 侧是 UB）。
                //
                // 但**移位量是编译期常量且在范围内**时可以省掉：
                // `x << 1` 里 1 不可能越界，运行时再比一次纯属浪费。
                // 实测这就是 `shifts` 基准 0.83 的来源（见 docs/l7/release-design.md §2.11）。
                if matches!(op, B::Shl | B::Shr) {
                    let bits = match self.types.data(ty) {
                        l_types::TyData::Int { bits, .. } => Some(*bits),
                        _ => None,
                    };
                    let const_amount = match &rhs.kind {
                        HirExprKind::Int { value, .. } => Some(*value),
                        _ => None,
                    };
                    let in_range = match (const_amount, bits) {
                        (Some(v), Some(b)) => v < u64::from(b),
                        _ => false,
                    };
                    if !in_range {
                        self.check_shift_range(&r, ty);
                    }
                }

                // **溢出检查与优化级别无关**（`--overflow-checks` 是唯一开关）。
                // 以前这里还 `&& self.debug`，于是 `-O2` 下检查凭空消失 → 溢出静默回绕，
                // 而 `-O0` 会 panic：同一份源码语义随 -O 变，违反"O0/O2 行为一致"与"溢出必须 panic"。
                //
                // `unchecked` 必须**无论检查开不开**都走这条：否则 `-O2`（检查默认关）下
                // `unchecked { a + b }` 完全不生效，白白丢掉 nsw（bytescan 0.57 的根因）。
                if (self.overflow_checks || self.unchecked_depth > 0)
                    && self.types.is_integer(ty)
                    && matches!(op, B::Add | B::Sub | B::Mul)
                {
                    return self.lower_checked_arith(*op, l, r, ty);
                }

                Some(Rvalue::Binary {
                    op: lower_binop(*op),
                    lhs: l,
                    rhs: r,
                    ty,
                })
            }

            HirExprKind::Unary { op, expr: inner } => match op {
                UnOp::Deref => {
                    // GL-11c（2027-01-01）：`*b` 在**值上下文**把 `Box<T>` 里的非 Copy 有析构值移出来 =
                    // 消费 `b`（load 堆上 T + free 外壳），复用 `box_take` 的 MIR 形状：move_check 标 b 已移走
                    // （再用 → `E-USE-AFTER-MOVE`）；borrow 检查按写 b（与 `&b`/`&*b`/`&mut *b` 冲突 →
                    // `E-BORROW-CONFLICT`）。`&*b`/`&mut *b` 走 `lower_place` 不受此限；Copy/纯数据元素仍按读。
                    let box_elem = match inner.ty {
                        Some(it) => match self.types.data(it) {
                            l_types::TyData::Box(e) => Some(*e),
                            _ => None,
                        },
                        None => None,
                    };
                    if let Some(elem) = box_elem {
                        if self.types.data(elem).needs_drop(self.types) {
                            let value = self.lower_operand(inner)?;
                            self.mark_operand_moved(&value);
                            return Some(Rvalue::BoxTake { value, elem, ty });
                        }
                    }
                    let mut place = self.lower_place(inner)?;
                    // R7：解引用未初始化的 Box/引用/指针局部 → 拒绝（否则读出垃圾/写穿未初始化 Box 指针）。
                    if !self.is_initialized(&place) {
                        let name = self
                            .locals
                            .get(place.local.0 as usize)
                            .map(|l| l.name.clone())
                            .unwrap_or_default();
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNINIT_USE,
                                expr.span,
                                format!("不能解引用未初始化的局部 `{name}`：先初始化或整体赋值后再解引用"),
                            )
                            .with_help("`let mut p: Box<T>`/`let r: &T` 后先赋值再 `*p`/`*r`"),
                        );
                        return None;
                    }
                    place.projections.push(Projection::Deref { ty });
                    Some(Rvalue::Use(place))
                }
                UnOp::Ref | UnOp::RefMut => {
                    // 第 251 轮：`&a[a..b]` 与 `a[a..b]` 同义（已是 `&[T]`/`&str`，不套 `&&`）；
                    // `&mut a[a..b]` → 可变切片（`&mut [T]`）——都不走 `ref tmp`。
                    if let HirExprKind::Slice { base, start, end } = &inner.kind {
                        if let Some(rv) = self.lower_slice_rvalue(
                            base,
                            start,
                            end.as_deref(),
                            ty,
                            *op == UnOp::RefMut,
                        ) {
                            return Some(rv);
                        }
                    }
                    let place = self.lower_place(inner)?;
                    // GAP-03 新批 R7：借用未初始化的局部 → 拒绝（否则 `&mut s` + `*r = new` 会析构未初始化旧值；
                    // `&s` 读未初始化 → 静默垃圾）。`let mut s: T` 后先 `s = ...` 再借用；参数/捕获/有初值 let 均算已初始化。
                    if !self.is_initialized(&place) {
                        let name = self
                            .locals
                            .get(place.local.0 as usize)
                            .map(|l| l.name.clone())
                            .unwrap_or_default();
                        let note = self.uninit_field_note(&place);
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNINIT_USE,
                                expr.span,
                                format!("不能借用未初始化的局部 `{name}`{note}：先初始化该字段或整体赋值后再借用"),
                            )
                            .with_help(
                                "`let mut x: T` 后先 `x = ...`（或 `let x = ...` 初始化）再 `&x`/`&mut x`；\
                                 未初始化读取/方法接收者仍属 GAP-04 边界",
                            ),
                        );
                        return None;
                    }
                    Some(Rvalue::Ref {
                        place,
                        mutable: *op == UnOp::RefMut,
                        ty,
                    })
                }
                UnOp::Not | UnOp::Neg => {
                    let operand = self.lower_operand(inner)?;
                    Some(Rvalue::Unary {
                        op: if *op == UnOp::Not {
                            crate::mir::UnOp::Not
                        } else {
                            crate::mir::UnOp::Neg
                        },
                        operand,
                        ty,
                    })
                }
            },

            HirExprKind::Cast {
                expr: inner,
                ty: target,
            } => {
                // D67 S3c：`&closure as &dyn Fn(A) -> R` —— 胖指针 { 闭包值地址, 签名 vtable }
                if let l_types::TyData::Ref {
                    inner: to_inner, ..
                } = self.types.data(*target).clone()
                {
                    if let l_types::TyData::DynFnObject { .. } = self.types.data(to_inner).clone() {
                        let data = self.lower_operand(inner)?;
                        if !self.dyn_thunks.contains(&to_inner) {
                            self.dyn_thunks.push(to_inner);
                        }
                        return Some(self.aggregate(
                            *target,
                            vec![
                                data,
                                Operand::Constant(ConstValue::FnVtable { ty: to_inner }),
                            ],
                        ));
                    }
                }
                // D67 S2b：`&T as &dyn Trait` → 胖指针 { data, vtable }
                if let l_types::TyData::Ref {
                    inner: to_inner, ..
                } = self.types.data(*target).clone()
                {
                    if let l_types::TyData::TraitObject { trait_id } =
                        self.types.data(to_inner).clone()
                    {
                        let from_ty = inner.ty?;
                        let l_types::TyData::Ref {
                            inner: concrete, ..
                        } = self.types.data(from_ty).clone()
                        else {
                            self.diags.push(Diagnostic::error(
                                codes::UNSUPPORTED,
                                expr.span,
                                "只有 `&T as &dyn Trait` 这种转换已实现（checker 应先拦下）",
                            ));
                            return None;
                        };
                        let data = self.lower_operand(inner)?;
                        return Some(self.aggregate(
                            *target,
                            vec![
                                data,
                                Operand::Constant(ConstValue::Vtable {
                                    trait_id,
                                    ty: concrete,
                                }),
                            ],
                        ));
                    }
                }
                // 先降操作数：check 期不一定给 asm 操作数里的子表达式写回类型，
                // 这时从降级结果反推 `from`（否则 asm 里的 `in(reg) (p as u32)` 会失败）。
                let operand = self.lower_operand(inner)?;
                let from = inner.ty.or_else(|| self.operand_ty(&operand))?;
                // 失败语义（docs/l0/01-failure-model.md）：`f as iN` 在 NaN / 越界时
                // **panic**。裸 `fptosi` 对这些输入是 UB，不能就这么发出去。
                if self.types.is_float(from) && self.types.is_integer(*target) {
                    self.check_float_to_int(&operand, *target);
                }
                // 2027-01-01 GL-04f（GAP-33 F4 / OQ-13-07）：`整数 as char`——char 必须是
                // 合法 Unicode 标量值；裸 `trunc` 会造出代理区/越界值，这里显式校验，非法即 panic。
                if self.types.is_integer(from)
                    && matches!(self.types.data(*target), l_types::TyData::Char)
                {
                    self.check_int_to_char(&operand, from);
                }
                Some(Rvalue::Cast {
                    operand,
                    ty: *target,
                    from,
                })
            }

            HirExprKind::Call { callee, args } => {
                // L5-format D：format 的参数是 `Format` 表达式（不是普通值），
                // 必须在通用实参降级**之前**特判——否则 Format 会被当普通值报错。
                if matches!(callee, HirCallee::Format | HirCallee::Print) {
                    let fmt = args.first()?;
                    let mir_parts = self.lower_format_parts(fmt)?;
                    if matches!(callee, HirCallee::Print) {
                        return Some(Rvalue::Print {
                            parts: mir_parts,
                            ret: ty,
                        });
                    }
                    return Some(Rvalue::Format {
                        parts: mir_parts,
                        ret: ty,
                    });
                }
                // L5-format D 阶段 B：`format_into(buf, fmt)` —— 无堆 sink
                if let HirCallee::FormatInto { result_ty } = callee {
                    let fmt = args.get(1)?;
                    let mir_parts = self.lower_format_parts(fmt)?;
                    let buf = self.lower_operand(args.first()?)?;
                    return Some(Rvalue::FormatInto {
                        buf,
                        parts: mir_parts,
                        ret: *result_ty,
                    });
                }
                // L5-format D 阶段 C：`kprint(fmt)` —— UART sink（x86 freestanding）
                if matches!(callee, HirCallee::Kprint) {
                    let fmt = args.first()?;
                    let mir_parts = self.lower_format_parts(fmt)?;
                    return Some(Rvalue::Kprint {
                        parts: mir_parts,
                        ret: ty,
                    });
                }
                let lowered: Vec<Operand> = args
                    .iter()
                    .map(|a| {
                        self.lower_operand(a)
                            .unwrap_or(Operand::Constant(ConstValue::Unit))
                    })
                    .collect();

                match callee {
                    HirCallee::Format
                    | HirCallee::Print
                    | HirCallee::FormatInto { .. }
                    | HirCallee::Kprint => None,
                    // D57：Cap<Mmio<T>>
                    HirCallee::CapMmio { op } => match op {
                        l_hir::CapMmioOp::FromRaw => Some(Rvalue::CapFromRaw {
                            addr: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::CapMmioOp::Read => {
                            let cap_ty = args.first()?.ty?;
                            let elem = match self.types.data(cap_ty) {
                                l_types::TyData::Cap(inner) => match self.types.data(*inner) {
                                    l_types::TyData::Mmio(e) => *e,
                                    _ => return None,
                                },
                                _ => return None,
                            };
                            Some(Rvalue::CapMmioRead {
                                cap: lowered.first()?.clone(),
                                index: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::CapMmioOp::Write => {
                            let cap_ty = args.first()?.ty?;
                            let elem = match self.types.data(cap_ty) {
                                l_types::TyData::Cap(inner) => match self.types.data(*inner) {
                                    l_types::TyData::Mmio(e) => *e,
                                    _ => return None,
                                },
                                _ => return None,
                            };
                            Some(Rvalue::CapMmioWrite {
                                cap: lowered.first()?.clone(),
                                index: lowered.get(1)?.clone(),
                                value: lowered.get(2)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        // OQ-U-10（R34）：Cap 生命周期——派生 / 撤销 / 有效性查询
                        l_hir::CapMmioOp::Derive => {
                            let cap_ty = args.first()?.ty?;
                            let elem = match self.types.data(cap_ty) {
                                l_types::TyData::Ref { inner, .. } => match self.types.data(*inner)
                                {
                                    l_types::TyData::Cap(inner2) => {
                                        match self.types.data(*inner2) {
                                            l_types::TyData::Mmio(e) => *e,
                                            _ => return None,
                                        }
                                    }
                                    _ => return None,
                                },
                                _ => return None,
                            };
                            Some(Rvalue::CapDerive {
                                parent: lowered.first()?.clone(),
                                read: lowered.get(1)?.clone(),
                                write: lowered.get(2)?.clone(),
                                off: lowered.get(3)?.clone(),
                                len: lowered.get(4)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::CapMmioOp::Revoke => {
                            let cap_ty = args.first()?.ty?;
                            let elem = match self.types.data(cap_ty) {
                                l_types::TyData::Cap(inner) => match self.types.data(*inner) {
                                    l_types::TyData::Mmio(e) => *e,
                                    _ => return None,
                                },
                                _ => return None,
                            };
                            let cap_op = lowered.first()?.clone();
                            // OQ-U-10（R34）：`cap_revoke(cap)` 消费句柄（move）——标记移走，
                            // 否则作用域末自动 Drop 会再 revoke 一次并报 E-DOUBLE-DROP；
                            // 与 move_check 的 CapRevoke 规则配对。
                            self.mark_operand_moved(&cap_op);
                            Some(Rvalue::CapRevoke {
                                cap: cap_op,
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::CapMmioOp::Valid => {
                            let cap_ty = args.first()?.ty?;
                            let elem = match self.types.data(cap_ty) {
                                l_types::TyData::Ref { inner, .. } => match self.types.data(*inner)
                                {
                                    l_types::TyData::Cap(inner2) => {
                                        match self.types.data(*inner2) {
                                            l_types::TyData::Mmio(e) => *e,
                                            _ => return None,
                                        }
                                    }
                                    _ => return None,
                                },
                                _ => return None,
                            };
                            Some(Rvalue::CapValid {
                                cap: lowered.first()?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                    },
                    // 23 章 SYN-3（第 152 轮）：`Shared<T>` —— 布局与 T 相同；构造是透明包装；
                    // 读写复用 volatile load/store（互斥由 `&CriticalSection` 令牌保证，
                    // 令牌构造/析构的 asm 带 `~{memory}`；这里不依赖 volatile 做同步）。
                    HirCallee::SharedNew => Some(Rvalue::Transparent {
                        value: lowered.first()?.clone(),
                        ret: ty,
                    }),
                    // GL-04c M1（task-147）：SpinLock<T>/Once<T> 构造（隐藏布局 `{ i64 0, payload }`；Once 全零）
                    HirCallee::SpinNew => Some(Rvalue::MakeHidden {
                        payload: Some(lowered.first()?.clone()),
                        ty,
                    }),
                    HirCallee::OnceNew => Some(Rvalue::MakeHidden { payload: None, ty }),
                    // 2027-01-03 GL-11c R13：`zeroed() -> T` 零化（复用隐藏布局的全零构造）。
                    HirCallee::Zeroed => Some(Rvalue::MakeHidden { payload: None, ty }),
                    // GL-04c M1（task-147）：`spin_lock(&lock)` —— CAS acquire（success=acq_rel, failure=acquire）；guard=锁地址
                    HirCallee::SpinLock => Some(Rvalue::SpinAcquire {
                        ptr: lowered.first()?.clone(),
                        ty,
                    }),
                    // GL-04c M1（B14-R24）：`call_once(&once, init)` —— init 须直接函数项（S1）
                    HirCallee::CallOnce => {
                        let init = match args.get(1).map(|a| &a.kind) {
                            Some(HirExprKind::FnRef(id)) => *id,
                            _ => return None,
                        };
                        Some(Rvalue::CallOnce {
                            once: lowered.first()?.clone(),
                            init,
                            ty,
                        })
                    }
                    // GL-04c M1（B14-R33）：`once_get(&once) -> Option<T>`（非阻塞；ty 即 Option<T>）
                    HirCallee::OnceGet => Some(Rvalue::OnceGet {
                        once: lowered.first()?.clone(),
                        ty,
                    }),
                    HirCallee::SharedRead => {
                        let wrapper = args.first()?.ty?;
                        let inner = match self.types.data(wrapper) {
                            l_types::TyData::Shared(i) => *i,
                            _ => return None,
                        };
                        Some(Rvalue::VolatileRead {
                            place: self.lower_place(&args[0])?,
                            ty: inner,
                            ret: ty,
                        })
                    }
                    HirCallee::SharedWrite => Some(Rvalue::VolatileWrite {
                        place: self.lower_place(&args[0])?,
                        value: lowered.get(2)?.clone(),
                        ret: ty,
                    }),
                    // D57：Volatile<T>/Mmio<T>                    // D57：Volatile<T>/Mmio<T>
                    HirCallee::Volatile { op, .. } => match op {
                        l_hir::VolatileOp::New => Some(Rvalue::Transparent {
                            value: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::VolatileOp::Read => {
                            let wrapper = args.first()?.ty?;
                            let inner = match self.types.data(wrapper) {
                                l_types::TyData::Volatile(i) | l_types::TyData::Mmio(i) => *i,
                                _ => return None,
                            };
                            Some(Rvalue::VolatileRead {
                                place: self.lower_place(&args[0])?,
                                ty: inner,
                                ret: ty,
                            })
                        }
                        l_hir::VolatileOp::Write => {
                            // 类型一致性由 checker 保证；这里只需要 place + 值
                            Some(Rvalue::VolatileWrite {
                                place: self.lower_place(&args[0])?,
                                value: lowered.get(1)?.clone(),
                                ret: ty,
                            })
                        }
                    },
                    // 23 章 SYN-2（第 150 轮）：`critical_section_enter()` → 关本核中断并返回令牌。
                    // 令牌 = 隐藏 struct `{ flags: u64 }`：先 `pushfq; popq $0; cli` 把先前 RFLAGS
                    // 存进 flags（`$0` 是 asm 输出），再聚合成令牌；析构时 drop glue 做 `push flags; popfq`。
                    HirCallee::CriticalSectionEnter => {
                        let flags_ty = self.u64_ty();
                        let tmp = self.new_live_temp(flags_ty);
                        self.emit(Statement::Asm {
                            template: CRITICAL_SECTION_ENTER_ASM.to_string(),
                            args: Vec::new(),
                            outputs: vec![(AsmReg::Any, Place::local(tmp))],
                            options: Vec::new(),
                        });
                        Some(self.aggregate(ty, vec![Operand::Copy(Place::local(tmp))]))
                    }
                    // D57：内存屏障                    // D57：内存屏障
                    HirCallee::Fence => {
                        let order = match &args[0].kind {
                            l_hir::HirExprKind::Int { value, .. } => *value,
                            l_hir::HirExprKind::Variant { index, .. } => *index as u64,
                            _ => 4,
                        };
                        Some(Rvalue::Fence { order, ret: ty })
                    }
                    // L9a：间接调用 —— callee 表达式求值成 fn 指针                    // L9a：间接调用 —— callee 求值成 fn 指针；D67 S3：也可能是捕获闭包值
                    HirCallee::Indirect { callee } => {
                        self.mark_user_call_args_moved(args, &lowered);
                        let callee_ty = callee.ty?;
                        // D67 S3c：`&dyn Fn` 调用 —— 读胖指针 data/vtable，经 slot 0 间接调用
                        if let l_types::TyData::Ref { inner, .. } =
                            self.types.data(callee_ty).clone()
                        {
                            if matches!(self.types.data(inner), l_types::TyData::DynFnObject { .. })
                            {
                                let tmp = self.new_live_temp(callee_ty);
                                let value = self.lower_expr(callee)?;
                                self.emit(Statement::Assign {
                                    place: Place::local(tmp),
                                    value,
                                });
                                let ptr_ty = self.data_ptr_ty;
                                let ptr_size = self.types.target().pointer_bytes();
                                let mut data_place = Place::local(tmp);
                                data_place.projections.push(Projection::Field {
                                    name: "data".to_string(),
                                    ty: ptr_ty,
                                    offset: 0,
                                });
                                let mut vt_place = Place::local(tmp);
                                vt_place.projections.push(Projection::Field {
                                    name: "vtable".to_string(),
                                    ty: ptr_ty,
                                    offset: ptr_size,
                                });
                                let mut call_args = vec![Operand::Copy(data_place)];
                                call_args.extend(lowered);
                                return Some(Rvalue::Call {
                                    callee: Callee::Dyn {
                                        vtable: Operand::Copy(vt_place),
                                        slot: 0,
                                    },
                                    args: call_args,
                                    ret: ty,
                                });
                            }
                        }
                        if let l_types::TyData::Closure { env: env_ty, .. } =
                            self.types.data(callee_ty).clone()
                        {
                            // GAP-03 新批 R5：非 Copy 闭包（env 含 owned 值，如捕获 String/Vec/Box）：
                            // - callee 是地点（`f`/`h.f`）→ 直接借用其 code/env（**Fn 语义**：可重复调用；
                            //   闭包仍由所有者持有，作用域末 Drop env；不移动闭包）；
                            // - callee 是表达式临时 → 落到 `closure_tmp`（作用域末 Drop env）。
                            let noncopy = !self.types.data(callee_ty).is_copy(self.types);
                            let ptr_ty = self.data_ptr_ty;
                            let env_off = self
                                .types
                                .field_offset(callee_ty, 1)
                                .unwrap_or_else(|| self.types.target().pointer_bytes());
                            if noncopy {
                                if let Some(base) = self.try_place(callee) {
                                    if self.place_ty(&base) == Some(callee_ty) {
                                        let mut code_place = base.clone();
                                        code_place.projections.push(Projection::Field {
                                            name: "code".to_string(),
                                            ty: ptr_ty,
                                            offset: 0,
                                        });
                                        let mut env_place = base;
                                        env_place.projections.push(Projection::Field {
                                            name: "env".to_string(),
                                            ty: env_ty,
                                            offset: env_off,
                                        });
                                        let env_ref = self.new_live_temp(ptr_ty);
                                        self.stmt_dead.push(env_ref);
                                        self.emit(Statement::Assign {
                                            place: Place::local(env_ref),
                                            value: Rvalue::Ref {
                                                place: env_place,
                                                mutable: false,
                                                ty: ptr_ty,
                                            },
                                        });
                                        let mut call_args =
                                            vec![Operand::Copy(Place::local(env_ref))];
                                        call_args.extend(lowered);
                                        return Some(Rvalue::Call {
                                            callee: Callee::Closure {
                                                code: Operand::Copy(code_place),
                                            },
                                            args: call_args,
                                            ret: ty,
                                        });
                                    }
                                }
                            }
                            // 闭包值先落到临时，再取 code 字段 + env 字段地址
                            let tmp = if noncopy {
                                let l = self.new_local(callee_ty, "closure_tmp", false);
                                self.mark_live(l);
                                l
                            } else {
                                self.new_live_temp(callee_ty)
                            };
                            let value = self.lower_expr(callee)?;
                            self.emit(Statement::Assign {
                                place: Place::local(tmp),
                                value,
                            });
                            let ptr_ty = self.data_ptr_ty;
                            let mut code_place = Place::local(tmp);
                            code_place.projections.push(Projection::Field {
                                name: "code".to_string(),
                                ty: ptr_ty,
                                offset: 0,
                            });
                            let mut env_place = Place::local(tmp);
                            env_place.projections.push(Projection::Field {
                                name: "env".to_string(),
                                ty: env_ty,
                                offset: self
                                    .types
                                    .field_offset(callee_ty, 1)
                                    .unwrap_or_else(|| self.types.target().pointer_bytes()),
                            });
                            let env_ref = self.new_live_temp(ptr_ty);
                            self.stmt_dead.push(env_ref);
                            self.emit(Statement::Assign {
                                place: Place::local(env_ref),
                                value: Rvalue::Ref {
                                    place: env_place,
                                    mutable: false,
                                    ty: ptr_ty,
                                },
                            });
                            let mut call_args = vec![Operand::Copy(Place::local(env_ref))];
                            call_args.extend(lowered);
                            return Some(Rvalue::Call {
                                callee: Callee::Closure {
                                    code: Operand::Copy(code_place),
                                },
                                args: call_args,
                                ret: ty,
                            });
                        }
                        let ptr = self.lower_operand(callee)?;
                        Some(Rvalue::Call {
                            callee: Callee::Indirect { ptr },
                            args: lowered,
                            ret: ty,
                        })
                    }
                    HirCallee::Fn(id) => {
                        self.mark_user_call_args_moved(args, &lowered);
                        Some(Rvalue::Call {
                            callee: Callee::Fn(*id),
                            args: lowered,
                            ret: ty,
                        })
                    }
                    HirCallee::Lib { lib, name } => {
                        // GL-08（2027-01-02）：双参数 `std::fs::open(path, OpenMode)` 使用独立
                        // codegen helper 名；单参数 `open(path)` 保持只读旧行为。
                        let runtime_name = if lib == "std" && name == "fs.open" && args.len() == 2 {
                            "fs.open_mode".to_string()
                        } else {
                            name.clone()
                        };
                        Some(Rvalue::Call {
                            callee: Callee::Lib {
                                lib: lib.clone(),
                                name: runtime_name,
                            },
                            args: lowered,
                            ret: ty,
                        })
                    }
                    // L8b-3：原子内建 → 原子指令（内存序是编译期常量，checker 已校验）
                    HirCallee::Atomic(kind) => {
                        let raw_bits = kind.bits();
                        let target_bits = self.types.target().pointer_bits;
                        let atomic_bits = if raw_bits == 0 { target_bits } else { raw_bits };
                        let order_of = |idx: usize| match &args.get(idx)?.kind {
                            HirExprKind::Int { value, .. } => Some(*value),
                            HirExprKind::Variant { index, .. } => Some(*index as u64),
                            _ => None,
                        };
                        let ptr0 = lowered.first()?.clone();
                        // 23 章 R-09：原子指针必须按宽度对齐（否则 = UB）。直接取已对齐的
                        // 全局（static/AtomicUxx）时免查；其它指针在运行期查，不对齐 → panic。
                        let statically_aligned = match &args[0].kind {
                            HirExprKind::GlobalAddr { index, .. } => {
                                let need = (atomic_bits / 8) as u64;
                                self.global_aligns
                                    .get(*index as usize)
                                    .is_some_and(|a| *a >= need)
                            }
                            _ => false,
                        };
                        if !statically_aligned {
                            self.check_atomic_alignment(&ptr0, atomic_bits);
                        }
                        match kind.op() {
                            l_hir::AtomicOp::Load => Some(Rvalue::AtomicLoad {
                                ptr: ptr0.clone(),
                                ty,
                                order: order_of(1)?,
                            }),
                            l_hir::AtomicOp::FetchAdd => Some(Rvalue::AtomicRmw {
                                op: AtomicRmwOp::Add,
                                ptr: ptr0.clone(),
                                value: lowered.get(1)?.clone(),
                                ty,
                                order: order_of(2)?,
                            }),
                            l_hir::AtomicOp::Xchg => Some(Rvalue::AtomicRmw {
                                op: AtomicRmwOp::Exchange,
                                ptr: ptr0.clone(),
                                value: lowered.get(1)?.clone(),
                                ty,
                                order: order_of(2)?,
                            }),
                            l_hir::AtomicOp::Cmpxchg => Some(Rvalue::AtomicCmpxchg {
                                ptr: ptr0.clone(),
                                expected: lowered.get(1)?.clone(),
                                new: lowered.get(2)?.clone(),
                                ty,
                                order: order_of(3)?,
                            }),
                            l_hir::AtomicOp::Store => Some(Rvalue::AtomicStore {
                                ptr: ptr0.clone(),
                                value: lowered.get(1)?.clone(),
                                ty: args.get(1)?.ty?,
                                order: order_of(2)?,
                                ret: ty,
                            }),
                        }
                    }
                    // GAP-07 R27：`UserPtr<T>`/`UserSlice<T>` 构造与取地址（纯地址转换，无运行时校验；
                    // copy_in/out 与页表隔离后续轮）
                    HirCallee::UserPtrFrom => Some(Rvalue::UserPtrFrom {
                        addr: lowered.first()?.clone(),
                        ty,
                    }),
                    HirCallee::UserPtrAddr => Some(Rvalue::UserPtrAddr {
                        ptr: lowered.first()?.clone(),
                        ret: ty,
                    }),
                    HirCallee::UserSliceFrom => Some(Rvalue::UserSliceFrom {
                        addr: lowered.first()?.clone(),
                        len: lowered.get(1)?.clone(),
                        ty,
                    }),
                    // GAP-07 R28：显式用户内存拷贝（内核缓冲 ↔ 用户内存；长度夹取在 `@__man_user_copy`）
                    HirCallee::UserCopyIn => {
                        let dst = lowered.first()?.clone();
                        let src = lowered.get(1)?.clone();
                        let elem = match args.get(1).and_then(|a| a.ty).map(|t| self.types.data(t))
                        {
                            Some(l_types::TyData::UserSlice(e)) => *e,
                            _ => return None,
                        };
                        Some(Rvalue::UserCopyIn {
                            dst,
                            src,
                            elem,
                            ret: ty,
                            checked: false,
                        })
                    }
                    HirCallee::UserCopyOut => {
                        let dst = lowered.first()?.clone();
                        let src = lowered.get(1)?.clone();
                        let elem = match args.first().and_then(|a| a.ty).map(|t| self.types.data(t))
                        {
                            Some(l_types::TyData::UserSlice(e)) => *e,
                            _ => return None,
                        };
                        Some(Rvalue::UserCopyOut {
                            dst,
                            src,
                            elem,
                            ret: ty,
                            checked: false,
                        })
                    }
                    // GAP-07 R37：检查版（i64 状态；-1=算术 EFAULT、0=空拷贝、>0=元素数）
                    HirCallee::UserCopyInChecked => {
                        let dst = lowered.first()?.clone();
                        let src = lowered.get(1)?.clone();
                        let elem = match args.get(1).and_then(|a| a.ty).map(|t| self.types.data(t))
                        {
                            Some(l_types::TyData::UserSlice(e)) => *e,
                            _ => return None,
                        };
                        Some(Rvalue::UserCopyIn {
                            dst,
                            src,
                            elem,
                            ret: ty,
                            checked: true,
                        })
                    }
                    HirCallee::UserCopyOutChecked => {
                        let dst = lowered.first()?.clone();
                        let src = lowered.get(1)?.clone();
                        let elem = match args.first().and_then(|a| a.ty).map(|t| self.types.data(t))
                        {
                            Some(l_types::TyData::UserSlice(e)) => *e,
                            _ => return None,
                        };
                        Some(Rvalue::UserCopyOut {
                            dst,
                            src,
                            elem,
                            ret: ty,
                            checked: true,
                        })
                    }
                    // GAP-07 新一批 R13：`user_slice_addr(s)`——切片基址（fat 指针字段 0 → usize）
                    HirCallee::UserSliceAddr => Some(Rvalue::UserSliceAddr {
                        slice: lowered.first()?.clone(),
                        ret: ty,
                    }),
                    // GAP-07 新一批 R14：字节级严格批量 checked 读/写（`UserSlice<u8>` + offset/len + 内核缓冲）
                    HirCallee::UserReadBytesChecked => Some(Rvalue::UserReadBytesChecked {
                        slice: lowered.first()?.clone(),
                        offset: lowered.get(1)?.clone(),
                        len: lowered.get(2)?.clone(),
                        buf: lowered.get(3)?.clone(),
                        ret: ty,
                    }),
                    HirCallee::UserWriteBytesChecked => Some(Rvalue::UserWriteBytesChecked {
                        slice: lowered.first()?.clone(),
                        offset: lowered.get(1)?.clone(),
                        len: lowered.get(2)?.clone(),
                        buf: lowered.get(3)?.clone(),
                        ret: ty,
                    }),
                    // GAP-07 新一批 R2：checked 单元素用户内存读/写（0=成功、-1=算术非法/越界）
                    HirCallee::UserReadChecked => {
                        let slice = lowered.first()?.clone();
                        let index = lowered.get(1)?.clone();
                        let out = lowered.get(2)?.clone();
                        let elem = match args.first().and_then(|a| a.ty).map(|t| self.types.data(t))
                        {
                            Some(l_types::TyData::UserSlice(e)) => *e,
                            _ => return None,
                        };
                        Some(Rvalue::UserReadChecked {
                            slice,
                            index,
                            out,
                            elem,
                            ret: ty,
                        })
                    }
                    HirCallee::UserWriteChecked => {
                        let slice = lowered.first()?.clone();
                        let index = lowered.get(1)?.clone();
                        let value = lowered.get(2)?.clone();
                        let elem = match args.first().and_then(|a| a.ty).map(|t| self.types.data(t))
                        {
                            Some(l_types::TyData::UserSlice(e)) => *e,
                            _ => return None,
                        };
                        Some(Rvalue::UserWriteChecked {
                            slice,
                            index,
                            value,
                            elem,
                            ret: ty,
                        })
                    }
                    // GAP-07 R29：用户地址范围算术校验（纯计算；不验证映射/权限）
                    HirCallee::UserPtrInRange => Some(Rvalue::UserPtrInRange {
                        ptr: lowered.first()?.clone(),
                        ret: ty,
                    }),
                    HirCallee::UserSliceInRange => {
                        let slice = lowered.first()?.clone();
                        let elem = match args.first().and_then(|a| a.ty).map(|t| self.types.data(t))
                        {
                            Some(l_types::TyData::UserSlice(e)) => *e,
                            _ => return None,
                        };
                        Some(Rvalue::UserSliceInRange {
                            slice,
                            elem,
                            ret: ty,
                        })
                    }
                    // GL-11c R25/R26：`box_new(x)` → malloc + store（元素判据由 checker 保证）。
                    // 非 Copy 有析构元素（String/Vec/Box/含堆聚合）是 **move 进堆**：标记源已移走，
                    // 避免作用域末再析构源 → 双 free；纯数据元素按复制（无资源，安全）。
                    HirCallee::BoxNew => {
                        let value = lowered.first()?.clone();
                        let elem = args.first()?.ty?;
                        if self.types.data(elem).needs_drop(self.types) {
                            self.mark_operand_moved(&value);
                        }
                        Some(Rvalue::BoxNew { value, elem, ty })
                    }
                    // 2027-01-02 GL-08/GL-11c：`box_try_new(x) -> Option<Box<T>>`；同样把
                    // 非 Copy 有析构值 move 进操作（失败路径由 codegen 负责析构，源不再 drop）。
                    HirCallee::BoxTryNew => {
                        let value = lowered.first()?.clone();
                        let elem = args.first()?.ty?;
                        if self.types.data(elem).needs_drop(self.types) {
                            self.mark_operand_moved(&value);
                        }
                        Some(Rvalue::BoxTryNew { value, elem, ty })
                    }
                    // GL-11c R26：`box_take(b)` → load T + free Box；`b` 被消费（标记移走，避免隐式 Drop 双 free）
                    HirCallee::BoxTake => {
                        let value = lowered.first()?.clone();
                        self.mark_operand_moved(&value);
                        let elem = match args.first().and_then(|a| a.ty).map(|t| self.types.data(t))
                        {
                            Some(l_types::TyData::Box(e)) => *e,
                            _ => ty,
                        };
                        Some(Rvalue::BoxTake { value, elem, ty })
                    }
                    // GL-11c R36：`HashMap<i64, i64>` 第一刀
                    HirCallee::HashMap(kind) => match kind {
                        l_hir::HashMapBuiltin::New => Some(Rvalue::HashMapNew { ty }),
                        l_hir::HashMapBuiltin::Insert => Some(Rvalue::HashMapInsert {
                            map: self.lower_place(&args[0])?,
                            key: lowered.get(1)?.clone(),
                            value: lowered.get(2)?.clone(),
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::TryInsert => Some(Rvalue::HashMapTryInsert {
                            map: self.lower_place(&args[0])?,
                            key: lowered.get(1)?.clone(),
                            value: lowered.get(2)?.clone(),
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Get => Some(Rvalue::HashMapGet {
                            map: self.lower_place(&args[0])?,
                            key: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Contains => Some(Rvalue::HashMapContains {
                            map: self.lower_place(&args[0])?,
                            key: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Remove => Some(Rvalue::HashMapRemove {
                            map: self.lower_place(&args[0])?,
                            key: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Len => Some(Rvalue::HashMapLen {
                            map: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Clear => Some(Rvalue::HashMapClear {
                            map: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        // GL-11c R38：容量 API + keys/values 快照
                        l_hir::HashMapBuiltin::WithCapacity => Some(Rvalue::HashMapWithCapacity {
                            n: lowered.first()?.clone(),
                            ty,
                        }),
                        // 2027-01-01 GL-11c：`hashmap_try_with_capacity(n) -> Option<HashMap<i64,i64>>`。
                        l_hir::HashMapBuiltin::TryWithCapacity => {
                            Some(Rvalue::HashMapTryWithCapacity {
                                n: lowered.first()?.clone(),
                                ty,
                            })
                        }
                        l_hir::HashMapBuiltin::Capacity => Some(Rvalue::HashMapCapacity {
                            map: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Reserve => Some(Rvalue::HashMapReserve {
                            map: self.lower_place(&args[0])?,
                            additional: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Keys => Some(Rvalue::HashMapKeys {
                            map: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Values => Some(Rvalue::HashMapValues {
                            map: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::Entries => Some(Rvalue::HashMapEntries {
                            map: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        // B2-R2（GL-11c 第三刀）：Entry-lite + shrink_to_fit + try_reserve
                        l_hir::HashMapBuiltin::GetOrInsert => Some(Rvalue::HashMapGetOrInsert {
                            map: self.lower_place(&args[0])?,
                            key: lowered.get(1)?.clone(),
                            default: lowered.get(2)?.clone(),
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::ShrinkToFit => Some(Rvalue::HashMapShrinkToFit {
                            map: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        l_hir::HashMapBuiltin::TryReserve => Some(Rvalue::HashMapTryReserve {
                            map: self.lower_place(&args[0])?,
                            additional: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                    },
                    // L8c：Vec 内建
                    HirCallee::Vec(kind) => match kind {
                        l_hir::VecBuiltin::New => Some(Rvalue::VecNew { ty }),
                        l_hir::VecBuiltin::Len => Some(Rvalue::VecLen {
                            value: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::VecBuiltin::Free => {
                            if let Some(Operand::Copy(p) | Operand::Move(p)) = lowered.first() {
                                self.mark_local_moved(p.local.0);
                            }
                            // 第 226 轮：`vec_free` 携带元素类型，先逐个析构 owned 元素再 free 缓冲。
                            let elem = match args.first().and_then(|a| a.ty) {
                                Some(t) => match self.types.data(t) {
                                    l_types::TyData::Vec(e) => *e,
                                    _ => ty,
                                },
                                None => ty,
                            };
                            Some(Rvalue::VecFree {
                                value: lowered.first()?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Push => {
                            // 第 153 轮：把 owned 值 push 进 Vec 是 move（否则源局部还会 Drop → 双 free）
                            if let Some(op) = lowered.get(1).cloned() {
                                self.mark_operand_moved(&op);
                            }
                            Some(Rvalue::VecPush {
                                vec: self.lower_place(&args[0])?,
                                value: lowered.get(1)?.clone(),
                                elem: args.get(1)?.ty?,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::TryPush => Some(Rvalue::VecTryPush {
                            vec: self.lower_place(&args[0])?,
                            value: lowered.get(1)?.clone(),
                            elem: args.get(1)?.ty?,
                            ret: ty,
                        }),
                        l_hir::VecBuiltin::Extend => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                l_types::TyData::Ref { inner, .. } => match self.types.data(*inner)
                                {
                                    l_types::TyData::Vec(e) => *e,
                                    _ => return None,
                                },
                                _ => return None,
                            };
                            Some(Rvalue::VecExtend {
                                vec: self.lower_place(&args[0])?,
                                src: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Pop => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecPop {
                                vec: self.lower_place(&args[0])?,
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Set => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            // 第 153 轮：写入的新值也是 move
                            if let Some(op) = lowered.get(2).cloned() {
                                self.mark_operand_moved(&op);
                            }
                            Some(Rvalue::VecSet {
                                vec: self.lower_place(&args[0])?,
                                index: lowered.get(1)?.clone(),
                                value: lowered.get(2)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Clear => {
                            // 第 226 轮：`vec_clear` 携带元素类型，逐个析构 owned 元素后 len 归零。
                            let elem = match args.first().and_then(|a| a.ty) {
                                Some(t) => match self.types.data(t) {
                                    l_types::TyData::Vec(e) => *e,
                                    _ => ty,
                                },
                                None => ty,
                            };
                            Some(Rvalue::VecClear {
                                vec: self.lower_place(&args[0])?,
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Get => Some(Rvalue::VecGet {
                            vec: self.lower_place(&args[0])?,
                            index: lowered.get(1)?.clone(),
                            elem: ty,
                            ret: ty,
                        }),
                        l_hir::VecBuiltin::Insert => {
                            // 第 227 轮：`vec_insert(v, index, value)`——value 是 move 进 Vec。
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            if let Some(op) = lowered.get(2).cloned() {
                                self.mark_operand_moved(&op);
                            }
                            Some(Rvalue::VecInsert {
                                vec: self.lower_place(&args[0])?,
                                index: lowered.get(1)?.clone(),
                                value: lowered.get(2)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Remove => {
                            // 第 227 轮：`vec_remove(v, index) -> T`——返回被移除元素（owned 元素 move 给调用方）。
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecRemove {
                                vec: self.lower_place(&args[0])?,
                                index: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        // 第 258 轮：`vec_reverse(v)` / `vec_drain(v, start, end)` /
                        // `vec_truncate(v, new_len)`——原地改 Vec（不分配；owned 析构在 helper 里）。
                        l_hir::VecBuiltin::Reverse => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecReverse {
                                vec: self.lower_place(&args[0])?,
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Drain => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecDrain {
                                vec: self.lower_place(&args[0])?,
                                start: lowered.get(1)?.clone(),
                                end: lowered.get(2)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Truncate => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecTruncate {
                                vec: self.lower_place(&args[0])?,
                                new_len: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        // 第 260 轮：`vec_retain(v, pred)`（fn 指针回调；仅 Copy 元素由 checker 保证）
                        // 与 `vec_swap_remove(v, index) -> T`（搬末尾补位，返回被移除元素）。
                        l_hir::VecBuiltin::Retain => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecRetain {
                                vec: self.lower_place(&args[0])?,
                                pred: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::SwapRemove => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecSwapRemove {
                                vec: self.lower_place(&args[0])?,
                                index: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        // 第 261 轮：`vec_sort(v)`——仅整数/`char`/`&str`（checker 保证）。
                        l_hir::VecBuiltin::Sort => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecSort {
                                vec: self.lower_place(&args[0])?,
                                elem,
                                ret: ty,
                            })
                        }
                        // 第 263 轮：`vec_contains(v, x)` / `vec_position(v, x)`——只读查找。
                        l_hir::VecBuiltin::Contains => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecContains {
                                vec: self.lower_place(&args[0])?,
                                value: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::Position => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecPosition {
                                vec: self.lower_place(&args[0])?,
                                value: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        l_hir::VecBuiltin::BinarySearch => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecBinarySearch {
                                vec: self.lower_place(&args[0])?,
                                value: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        // 第 234 轮：`vec_capacity(v) -> usize`（读 cap 字段）。
                        l_hir::VecBuiltin::Capacity => Some(Rvalue::VecCapacity {
                            value: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        // 第 234 轮：`vec_reserve(v, additional)`（可能增长；elem 取自 Vec<T>）。
                        l_hir::VecBuiltin::Reserve => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecReserve {
                                vec: self.lower_place(&args[0])?,
                                additional: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        // 第 245 轮：`vec_try_reserve(v, additional) -> bool`（尝试增长，不 panic）。
                        l_hir::VecBuiltin::TryReserve => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecTryReserve {
                                vec: self.lower_place(&args[0])?,
                                additional: lowered.get(1)?.clone(),
                                elem,
                                ret: ty,
                            })
                        }
                        // 第 234 轮：`vec_shrink_to_fit(v)`（可能重新分配/释放；elem 取自 Vec<T>）。
                        l_hir::VecBuiltin::ShrinkToFit => {
                            let vec_ty2 = args.first()?.ty?;
                            let elem = match self.types.data(vec_ty2) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecShrinkToFit {
                                vec: self.lower_place(&args[0])?,
                                elem,
                                ret: ty,
                            })
                        }
                        // 第 236 轮：`vec_with_capacity(n) -> Vec<T>`（elem 取结果类型 `Vec<T>`）。
                        l_hir::VecBuiltin::WithCapacity => {
                            let elem = match self.types.data(ty) {
                                l_types::TyData::Vec(e) => *e,
                                _ => return None,
                            };
                            Some(Rvalue::VecWithCapacity {
                                n: lowered.first()?.clone(),
                                elem,
                                ty,
                            })
                        }
                        // 2027-01-01 GL-11c：`vec_try_with_capacity(n) -> Option<Vec<T>>`（返回类型 ty
                        // = Option<Vec<T>>；取 canonical Option 的 Some 载荷 Vec 元素类型）。
                        l_hir::VecBuiltin::TryWithCapacity => {
                            let opt = ty;
                            let elem = match self.types.data(opt) {
                                l_types::TyData::Enum(id) => {
                                    let vi = self.types.variant_index(opt, "Some")?;
                                    let def = self.types.enum_def(*id)?;
                                    let inner = def.variants.get(vi)?.fields.first().copied()?;
                                    match self.types.data(inner) {
                                        l_types::TyData::Vec(e) => *e,
                                        _ => return None,
                                    }
                                }
                                _ => return None,
                            };
                            Some(Rvalue::VecTryWithCapacity {
                                n: lowered.first()?.clone(),
                                elem,
                                ty: opt,
                            })
                        }
                    },
                    // GAP-03 新批 R10：`mem_replace(&mut place, value) -> T`——旧值移出到结果、新值搬入，不析构。
                    HirCallee::MemReplace => {
                        let rty = args.first().and_then(|a| a.ty)?;
                        let inner = match self.types.data(rty) {
                            l_types::TyData::Ref { inner, .. } => *inner,
                            _ => return None,
                        };
                        let place = match lowered.first()?.clone() {
                            Operand::Copy(p) | Operand::Move(p) => {
                                let mut p = p.clone();
                                p.projections.push(Projection::Deref { ty: inner });
                                p
                            }
                            Operand::Constant(_) => return None,
                        };
                        let v_op = lowered.get(1)?.clone();
                        // 新值 move 进 `place`：源局部不再自动 Drop。
                        self.mark_operand_moved(&v_op);
                        let ret = self.new_live_temp(inner);
                        self.emit(Statement::Assign {
                            place: Place::local(ret),
                            value: Rvalue::MemReplace {
                                place,
                                value: v_op,
                                ty: inner,
                            },
                        });
                        Some(Rvalue::Use(Place::local(ret)))
                    }
                    // GAP-03 新批 R10：`mem_swap(&mut a, &mut b)`——交换两处值，不析构/不复制；返回 unit。
                    HirCallee::MemSwap => {
                        let rty = args.first().and_then(|a| a.ty)?;
                        let inner = match self.types.data(rty) {
                            l_types::TyData::Ref { inner, .. } => *inner,
                            _ => return None,
                        };
                        let pointee = |op: Operand| -> Option<Place> {
                            match op {
                                Operand::Copy(p) | Operand::Move(p) => {
                                    let mut p = p;
                                    p.projections.push(Projection::Deref { ty: inner });
                                    Some(p)
                                }
                                Operand::Constant(_) => None,
                            }
                        };
                        let a_place = pointee(lowered.first()?.clone())?;
                        let b_place = pointee(lowered.get(1)?.clone())?;
                        let tmp = self.new_live_temp(ty);
                        self.emit(Statement::Assign {
                            place: Place::local(tmp),
                            value: Rvalue::MemSwap {
                                a: a_place,
                                b: b_place,
                                ty: inner,
                                ret: ty,
                            },
                        });
                        Some(Rvalue::Const(ConstValue::Unit))
                    }
                    // GL-04a：显式 drop(v) —— 发 MIR Drop 语句，结果 unit
                    HirCallee::Drop => {
                        // B11-R4（R72；GL-04a）：`drop(*b)`（Box 解引用移动；Rust DerefMove）→ 等价于 **drop(b)**
                        // （释放 Box 分配 + 析构内部值 + 标记 Box 已移动）；lower_place(*b) 只会得到 `b.*`，
                        // 仅析构内部值而不释放 Box → 泄漏/与作用域末重复析构。故此处把 `*Box` 归约到 Box 本身。
                        // B13-R9（R84；GAP-03 A68；FP 收窄；非新 IR/P0 族）：`drop(dive())`（实参 Never `!`）——
                        // 只求值实参（发 call/副作用），不产生 `Statement::Drop`（Never 无值；verify 的 Drop 目标必须
                        // needs_drop 规则不适用）；结果 unit。`drop(dive())` 求值即发散。
                        if args[0]
                            .ty
                            .is_some_and(|t| matches!(self.types.data(t), l_types::TyData::Never))
                        {
                            let _ = self.lower_operand(&args[0]);
                            return Some(Rvalue::Const(ConstValue::Unit));
                        }
                        let drop_arg: &HirExpr = match &args[0].kind {
                            HirExprKind::Unary {
                                op: UnOp::Deref,
                                expr,
                            } if expr.ty.is_some_and(|t| {
                                matches!(self.types.data(t), l_types::TyData::Box(_))
                            }) =>
                            {
                                expr
                            }
                            _ => &args[0],
                        };
                        let place = self.lower_place(drop_arg)?;
                        let root = place.local.0 as usize;
                        let root_flag = if place.projections.is_empty() {
                            self.init_flags.get(root).copied().flatten()
                        } else {
                            None
                        };
                        // R8：`drop(s)` 的 s 未初始化 → 拒绝（否则对未初始化旧值调 drop glue）。
                        if !self.is_initialized(&place) {
                            // R19：条件/循环首次初始化的局部（flag 可能 true）**仍不允许显式 drop**：
                            // 显式 drop 需静态确定已初始化（否则会与作用域末守卫析构在 move_check 上打架）；
                            // 作用域末会按 flag 自动析构。
                            let n = self.uninit_name(&place);
                            let maybe = root_flag.is_some()
                                && self.may_init.get(root).copied().unwrap_or(false);
                            if maybe {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNINIT_USE,
                                        args[0].span,
                                        format!(
                                            "不能显式 `drop` 可能未初始化的局部 `{n}`：它在条件/循环内首次初始化，只有部分路径有值"
                                        ),
                                    )
                                    .with_help(
                                        "作用域末会自动按 drop 标志析构（无需显式 drop）；要显式 drop 请在所有路径都先初始化（或在初始化分支内 drop）",
                                    ),
                                );
                            } else {
                                self.uninit_diag(
                                    &place,
                                    args[0].span,
                                    format!(
                                        "不能析构未初始化的局部 `{n}`：先初始化或整体赋值后再 drop"
                                    ),
                                );
                            }
                            return None;
                        }
                        // B2-R4：`mark_place_moved` 对整根已负责清 drop 标志（`flag=false`）；Drop 之后无需再清。
                        self.mark_place_moved(&place);
                        self.emit(Statement::Drop { place });
                        Some(Rvalue::Const(ConstValue::Unit))
                    }
                    // 第 193 轮：`assert(cond)` —— cond 为真继续；为假跳到 panic 块（有定义失败）
                    // 第 230 轮：`assert(cond, msg)` —— 失败时（host）先打印 `assert 失败: <msg>` 再 panic。
                    HirCallee::Assert => {
                        let cond = lowered.first()?.clone();
                        if let Some(msg) = lowered.get(1).cloned() {
                            let parts = self.assert_failure_parts(msg);
                            let fail = self.new_block();
                            let next = self.new_block();
                            self.terminate(Terminator::SwitchInt {
                                discriminant: cond,
                                targets: vec![(1, next)],
                                otherwise: fail,
                            });
                            self.switch_to(fail);
                            if !self.types.target().freestanding {
                                let unit = self.unit_ty;
                                let tmp = self.new_temp(unit);
                                self.emit(Statement::StorageLive(tmp));
                                self.emit(Statement::Assign {
                                    place: Place::local(tmp),
                                    value: Rvalue::Print { parts, ret: unit },
                                });
                            }
                            self.emit(Statement::Panic);
                            self.terminate(Terminator::Unreachable);
                            self.switch_to(next);
                        } else {
                            let trap = self.trap_block();
                            self.branch_on(cond, trap);
                        }
                        Some(Rvalue::Const(ConstValue::Unit))
                    }
                    // 第 203 轮：`assert_eq(a, b)` —— 先算 `a != b`；不等（Ne==1）跳 panic 块；相等继续。
                    // 第 219 轮：host 目标失败时在 panic 前打印两侧值（`assert_eq 失败: left = …, right = …`）；
                    // freestanding 目标维持原行为（不引 libc stdout / `__man_print_str`）。
                    HirCallee::AssertEq => {
                        let a = lowered.first()?.clone();
                        let b = lowered.get(1)?.clone();
                        let msg = lowered.get(2).cloned();
                        let arg_ty = args.first().and_then(|e| e.ty);
                        // 第 297 轮（A2）：标量元素数组/切片/Vec 断言——走 `AssertSeq`（比较 + 失败消息）。
                        if let Some((elem, len, is_vec)) =
                            arg_ty.and_then(|t| self.assert_seq_info(t))
                        {
                            let pass = self.new_live_temp(self.bool_ty);
                            self.emit(Statement::Assign {
                                place: Place::local(pass),
                                value: Rvalue::AssertSeq {
                                    a: a.clone(),
                                    b: b.clone(),
                                    elem,
                                    len,
                                    is_vec,
                                    want_eq: true,
                                    msg: msg.clone(),
                                    ret: self.bool_ty,
                                },
                            });
                            let fail = self.new_block();
                            let next = self.new_block();
                            self.terminate(Terminator::SwitchInt {
                                discriminant: Operand::Copy(Place::local(pass)),
                                targets: vec![(1, next)],
                                otherwise: fail,
                            });
                            self.switch_to(fail);
                            self.emit(Statement::Panic);
                            self.terminate(Terminator::Unreachable);
                            self.switch_to(next);
                            return Some(Rvalue::Const(ConstValue::Unit));
                        }
                        // 第 240 轮：`&str`/`&mut str` 两侧用 StrEq（内容比较）再取反；标量走 Binary。
                        let is_str_ref = arg_ty
                            .map(|t| {
                                matches!(
                                    self.types.data(t),
                                    TyData::Ref { inner, .. }
                                        if matches!(self.types.data(*inner), TyData::Str)
                                )
                            })
                            .unwrap_or(false);
                        let ne = self.new_live_temp(self.bool_ty);
                        if is_str_ref {
                            let eq = self.new_live_temp(self.bool_ty);
                            self.emit(Statement::Assign {
                                place: Place::local(eq),
                                value: Rvalue::StrEq {
                                    a: a.clone(),
                                    b: b.clone(),
                                    ret: self.bool_ty,
                                },
                            });
                            self.emit(Statement::Assign {
                                place: Place::local(ne),
                                value: Rvalue::Binary {
                                    op: BinOp::Ne,
                                    lhs: Operand::Copy(Place::local(eq)),
                                    rhs: Operand::Constant(ConstValue::Bool(true)),
                                    ty: self.bool_ty,
                                },
                            });
                        } else {
                            self.emit(Statement::Assign {
                                place: Place::local(ne),
                                value: Rvalue::Binary {
                                    op: BinOp::Ne,
                                    lhs: a.clone(),
                                    rhs: b.clone(),
                                    ty: self.bool_ty,
                                },
                            });
                        }
                        let fail = self.new_block();
                        let next = self.new_block();
                        self.terminate(Terminator::SwitchInt {
                            discriminant: Operand::Copy(Place::local(ne)),
                            targets: vec![(0, next)],
                            otherwise: fail,
                        });
                        self.switch_to(fail);
                        if !self.types.target().freestanding {
                            if let Some(ty) = arg_ty {
                                if let Some(parts) =
                                    self.assert_cmp_failure_parts("assert_eq", &a, &b, ty, msg)
                                {
                                    let unit = self.unit_ty;
                                    // 失败块自身 `Unreachable` 收尾；不把该临时标成 live，
                                    // 避免 `release_all_locals` 在别的块里补 StorageDead（CFG 不支配）。
                                    let tmp = self.new_temp(unit);
                                    self.emit(Statement::StorageLive(tmp));
                                    self.emit(Statement::Assign {
                                        place: Place::local(tmp),
                                        value: Rvalue::Print { parts, ret: unit },
                                    });
                                }
                            }
                        }
                        self.emit(Statement::Panic);
                        self.terminate(Terminator::Unreachable);
                        self.switch_to(next);
                        Some(Rvalue::Const(ConstValue::Unit))
                    }
                    // 第 233 轮：`assert_ne(a, b[, msg])` —— 先算 `a == b`；相等（Eq==1）跳 panic 块；
                    // 不等继续。host 失败先打印 `assert_ne 失败: [<msg>; ]left = <a>, right = <b>`。
                    HirCallee::AssertNe => {
                        let a = lowered.first()?.clone();
                        let b = lowered.get(1)?.clone();
                        let msg = lowered.get(2).cloned();
                        let arg_ty = args.first().and_then(|e| e.ty);
                        // 第 297 轮（A2）：标量元素数组/切片/Vec 断言——走 `AssertSeq`（比较 + 失败消息）。
                        if let Some((elem, len, is_vec)) =
                            arg_ty.and_then(|t| self.assert_seq_info(t))
                        {
                            let pass = self.new_live_temp(self.bool_ty);
                            self.emit(Statement::Assign {
                                place: Place::local(pass),
                                value: Rvalue::AssertSeq {
                                    a: a.clone(),
                                    b: b.clone(),
                                    elem,
                                    len,
                                    is_vec,
                                    want_eq: false,
                                    msg: msg.clone(),
                                    ret: self.bool_ty,
                                },
                            });
                            let fail = self.new_block();
                            let next = self.new_block();
                            self.terminate(Terminator::SwitchInt {
                                discriminant: Operand::Copy(Place::local(pass)),
                                targets: vec![(1, next)],
                                otherwise: fail,
                            });
                            self.switch_to(fail);
                            self.emit(Statement::Panic);
                            self.terminate(Terminator::Unreachable);
                            self.switch_to(next);
                            return Some(Rvalue::Const(ConstValue::Unit));
                        }
                        // 第 240 轮：`&str`/`&mut str` 两侧用 StrEq（内容比较）；标量走 Binary。
                        let is_str_ref = arg_ty
                            .map(|t| {
                                matches!(
                                    self.types.data(t),
                                    TyData::Ref { inner, .. }
                                        if matches!(self.types.data(*inner), TyData::Str)
                                )
                            })
                            .unwrap_or(false);
                        let eq = self.new_live_temp(self.bool_ty);
                        self.emit(Statement::Assign {
                            place: Place::local(eq),
                            value: if is_str_ref {
                                Rvalue::StrEq {
                                    a: a.clone(),
                                    b: b.clone(),
                                    ret: self.bool_ty,
                                }
                            } else {
                                Rvalue::Binary {
                                    op: BinOp::Eq,
                                    lhs: a.clone(),
                                    rhs: b.clone(),
                                    ty: self.bool_ty,
                                }
                            },
                        });
                        let fail = self.new_block();
                        let next = self.new_block();
                        self.terminate(Terminator::SwitchInt {
                            discriminant: Operand::Copy(Place::local(eq)),
                            targets: vec![(0, next)],
                            otherwise: fail,
                        });
                        self.switch_to(fail);
                        if !self.types.target().freestanding {
                            if let Some(ty) = arg_ty {
                                if let Some(parts) =
                                    self.assert_cmp_failure_parts("assert_ne", &a, &b, ty, msg)
                                {
                                    let unit = self.unit_ty;
                                    let tmp = self.new_temp(unit);
                                    self.emit(Statement::StorageLive(tmp));
                                    self.emit(Statement::Assign {
                                        place: Place::local(tmp),
                                        value: Rvalue::Print { parts, ret: unit },
                                    });
                                }
                            }
                        }
                        self.emit(Statement::Panic);
                        self.terminate(Terminator::Unreachable);
                        self.switch_to(next);
                        Some(Rvalue::Const(ConstValue::Unit))
                    }
                    // L8b-6：堆上字符串内建
                    HirCallee::String(kind) => match kind {
                        l_hir::StringBuiltin::PushStr => Some(Rvalue::StringPushStr {
                            string: self.lower_place(&args[0])?,
                            s: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::TryPushStr => Some(Rvalue::StringTryPushStr {
                            string: self.lower_place(&args[0])?,
                            s: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::TryWithCapacity => {
                            Some(Rvalue::StringTryWithCapacity {
                                n: lowered.first()?.clone(),
                                ty,
                            })
                        }
                        l_hir::StringBuiltin::WithCapacity => Some(Rvalue::StringWithCapacity {
                            n: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Reserve => Some(Rvalue::StringReserve {
                            string: self.lower_place(&args[0])?,
                            additional: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::TryReserve => Some(Rvalue::StringTryReserve {
                            string: self.lower_place(&args[0])?,
                            additional: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Clear => Some(Rvalue::StringClear {
                            string: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Capacity => Some(Rvalue::StringCapacity {
                            value: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::PushChar => Some(Rvalue::StringPushChar {
                            string: self.lower_place(&args[0])?,
                            ch: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::TryPushChar => Some(Rvalue::StringTryPushChar {
                            string: self.lower_place(&args[0])?,
                            ch: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Truncate => Some(Rvalue::StringTruncate {
                            string: self.lower_place(&args[0])?,
                            new_len: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::TryTruncate => Some(Rvalue::StringTryTruncate {
                            string: self.lower_place(&args[0])?,
                            new_len: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::ShrinkToFit => Some(Rvalue::StringShrinkToFit {
                            string: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Pop => Some(Rvalue::StringPop {
                            string: self.lower_place(&args[0])?,
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Remove => Some(Rvalue::StringRemove {
                            string: self.lower_place(&args[0])?,
                            index: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Insert => Some(Rvalue::StringInsert {
                            string: self.lower_place(&args[0])?,
                            index: lowered.get(1)?.clone(),
                            ch: lowered.get(2)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Eq => Some(Rvalue::StringEq {
                            a: lowered.first()?.clone(),
                            b: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::EqStr => Some(Rvalue::StringEqStr {
                            string: lowered.first()?.clone(),
                            s: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrEq => Some(Rvalue::StrEq {
                            a: lowered.first()?.clone(),
                            b: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrContains => Some(Rvalue::StrPred {
                            a: lowered.first()?.clone(),
                            b: lowered.get(1)?.clone(),
                            op: crate::mir::StrPredOp::Contains,
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrStartsWith => Some(Rvalue::StrPred {
                            a: lowered.first()?.clone(),
                            b: lowered.get(1)?.clone(),
                            op: crate::mir::StrPredOp::StartsWith,
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrEndsWith => Some(Rvalue::StrPred {
                            a: lowered.first()?.clone(),
                            b: lowered.get(1)?.clone(),
                            op: crate::mir::StrPredOp::EndsWith,
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrFind => Some(Rvalue::StrFind {
                            a: lowered.first()?.clone(),
                            b: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrRfind => Some(Rvalue::StrRfind {
                            a: lowered.first()?.clone(),
                            b: lowered.get(1)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrTrim => Some(Rvalue::StrTrim {
                            s: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrTrimStart => Some(Rvalue::StrTrimStart {
                            s: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrTrimEnd => Some(Rvalue::StrTrimEnd {
                            s: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::StrIsCharBoundary => {
                            Some(Rvalue::StrIsCharBoundary {
                                s: lowered.first()?.clone(),
                                index: lowered.get(1)?.clone(),
                                ret: ty,
                            })
                        }
                        l_hir::StringBuiltin::StrGet => Some(Rvalue::StrGet {
                            s: lowered.first()?.clone(),
                            start: lowered.get(1)?.clone(),
                            end: lowered.get(2)?.clone(),
                            ty,
                        }),
                        l_hir::StringBuiltin::StrFromUtf8 => Some(Rvalue::StrFromUtf8 {
                            bytes: lowered.first()?.clone(),
                            ty,
                        }),
                        l_hir::StringBuiltin::Replace => Some(Rvalue::StrReplace {
                            s: lowered.first()?.clone(),
                            from: lowered.get(1)?.clone(),
                            to: lowered.get(2)?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Reverse => Some(Rvalue::StrReverse {
                            s: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::New => Some(Rvalue::StringNew { ty }),
                        l_hir::StringBuiltin::From => Some(Rvalue::StrToOwned {
                            s: lowered.first()?.clone(),
                            ty,
                        }),
                        l_hir::StringBuiltin::TryFrom => Some(Rvalue::StrTryToOwned {
                            s: lowered.first()?.clone(),
                            ty,
                        }),
                        l_hir::StringBuiltin::FromUtf8 => {
                            let bytes = lowered.first()?.clone();
                            // Vec<u8> 已移入本操作；helper 内部释放其缓冲（成功/失败都释放）。
                            self.mark_operand_moved(&bytes);
                            Some(Rvalue::StringFromUtf8 { bytes, ty })
                        }
                        l_hir::StringBuiltin::Len => Some(Rvalue::StringLen {
                            value: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::StringBuiltin::Free => {
                            if let Some(Operand::Copy(p) | Operand::Move(p)) = lowered.first() {
                                self.mark_local_moved(p.local.0);
                            }
                            Some(Rvalue::StringFree {
                                value: lowered.first()?.clone(),
                                ret: ty,
                            })
                        }
                    },
                    // L8b-4：分配器内建（host = CRT malloc/free）
                    HirCallee::Alloc(kind) => match kind {
                        l_hir::AllocBuiltin::Alloc => Some(Rvalue::Alloc {
                            size: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::AllocBuiltin::AllocZeroed => Some(Rvalue::AllocZeroed {
                            size: lowered.first()?.clone(),
                            ret: ty,
                        }),
                        l_hir::AllocBuiltin::Free => Some(Rvalue::Free {
                            ptr: lowered.first()?.clone(),
                            ret: ty,
                        }),
                    },
                    HirCallee::Struct(st_ty) => {
                        // OQ-U-05：含位域的结构体 → 按存储单元打包构造（不能按逻辑字段逐字节写，那样偏移/大小都错）。
                        if self.types.struct_has_bitfields(*st_ty) {
                            self.lower_bitfield_ctor(*st_ty, lowered)
                        } else {
                            Some(self.aggregate(ty, lowered))
                        }
                    }
                    // 变体构造统一约定：**field 0 = tag**，其后是 payload 字段。
                    // 这样 codegen 只需看字段下标就能定位 tag / payload（见测试 I-13）。
                    // L8c G3：prelude 变体构造（checker 已把 enum_ty/index 填好）
                    HirCallee::PreludeVariant { enum_ty, index, .. } => {
                        let tag_ty = self.u32_ty();
                        let mut fields = Vec::with_capacity(lowered.len() + 1);
                        fields.push(Operand::Constant(ConstValue::Int {
                            value: *index as u64,
                            ty: tag_ty,
                        }));
                        fields.extend(lowered);
                        Some(self.aggregate(*enum_ty, fields))
                    }
                    HirCallee::Variant { enum_ty, index } => {
                        let tag_ty = self.u32_ty();
                        let mut fields = Vec::with_capacity(lowered.len() + 1);
                        fields.push(Operand::Constant(ConstValue::Int {
                            value: *index as u64,
                            ty: tag_ty,
                        }));
                        fields.extend(lowered);
                        Some(self.aggregate(*enum_ty, fields))
                    }
                    // D65 S5：关联函数调用——checker 一定已改写成 `Callee::Fn`；
                    // 走到这里说明上游漏了（显式报内部错误，不静默）。
                    l_hir::Callee::AssocName { ty_name, method } => {
                        self.diags.push(Diagnostic::error(
                            codes::UNSUPPORTED,
                            expr.span,
                            format!(
                                "关联函数 `{ty_name}::{method}` 没有解析成直接调用（checker 应先报错）"
                            ),
                        ));
                        None
                    }
                }
            }

            // D65 S2b：方法调用 = 静态分派**直接调用**（第一个实参是接收者）。
            HirExprKind::MethodCall {
                recv,
                method,
                args,
                target,
            } => {
                let Some(t) = target.clone() else {
                    self.diags.push(Diagnostic::error(
                        codes::UNSUPPORTED,
                        expr.span,
                        format!("方法调用 `.{method}(...)` 没有解析到实现（checker 应先报错）"),
                    ));
                    return None;
                };
                // D67：trait object 动态分派——从接收者胖指针里取 data + vtable，走间接调用
                if let l_hir::MethodTarget::Dyn { slot, ret, .. } = t {
                    let fat_ty = recv.ty?;
                    let place = match self.try_place(recv) {
                        Some(p) => {
                            if !self.is_initialized(&p) {
                                let n = self.uninit_name(&p);
                                self.uninit_diag(
                                    &p,
                                    recv.span,
                                    format!("不能调用未初始化的局部 `{n}` 的方法：先初始化或整体赋值后再调用"),
                                );
                                return None;
                            }
                            p
                        }
                        None => {
                            let rv = self.lower_expr(recv)?;
                            let tmp = self.new_live_temp(fat_ty);
                            self.emit(Statement::Assign {
                                place: Place::local(tmp),
                                value: rv,
                            });
                            Place::local(tmp)
                        }
                    };
                    let ptr_ty = self.data_ptr_ty;
                    let ptr_size = self.types.target().pointer_bytes();
                    let mut data_place = place.clone();
                    data_place.projections.push(Projection::Field {
                        name: "data".to_string(),
                        ty: ptr_ty,
                        offset: 0,
                    });
                    let mut vt_place = place;
                    vt_place.projections.push(Projection::Field {
                        name: "vtable".to_string(),
                        ty: ptr_ty,
                        offset: ptr_size,
                    });
                    let mut operands = vec![Operand::Copy(data_place)];
                    for a in args {
                        operands.push(self.lower_operand(a)?);
                    }
                    return Some(Rvalue::Call {
                        callee: Callee::Dyn {
                            vtable: Operand::Copy(vt_place),
                            slot,
                        },
                        args: operands,
                        ret,
                    });
                }
                let l_hir::MethodTarget::Static {
                    fn_id,
                    receiver,
                    recv_ty,
                } = t
                else {
                    unreachable!("上面已处理 Dyn");
                };
                // D65 S3：接收者如果已经是目标参数类型（比如 `self` 在 `&mut self`
                // 方法里再调 `&mut self` 方法），直接传值；否则按形态取地址。
                let already = recv.ty == Some(recv_ty);
                // B3-R13（GAP-03 P0 修复）：接收者本身是 `&T`/`&mut T` 而目标接收者类型不同时——
                // ① `r.get()`（`r: &mut C` 调 `&self` 方法）：必须**重借用被指对象** `&*r`；
                // ② `r.byval()`（`r: &mut C` 调按值 `self` 方法）：必须取 `*r`（Copy 类型按值拷贝；owned
                //    由 move_check 报 `E-MOVE-OUT-OF-REF`）。
                // 旧代码对引用变量本身取地址/传引用值：`&r`（`&(&mut C)`）被当成 `&C` 传给 `&self` 方法、
                // 或把 `&mut C` 的指针字节当 `C` 传给按值方法 → **静默错值**（d4/e1/e2/e3/e4/f4 实测垃圾值）。
                //
                // B3-R21（GAP-03/GL-11c）：**`Box` 自动解引用方法调用**——`b.len2()`/`b.bump()`/`b.take()`
                // （`b: Box<T>`/`Box<Box<T>>`）、`(&b).m()`、`(&mut b).m()`：接收者地点先按「**一层 `Ref` +
                // 任意层 `Box`**」剥到 `self` 值类型（`recv_ty` 解掉一层 `&`/`&mut` = `self_ty`），再取 `&`/`&mut`
                // 或按 `*b` 取值——与显式 `(*b).m()`/`(**b).m()` 同形（MIR `ref _1.*` / `copy _1.*`）。
                // B5-R2：`Ref`/`Box` 任意层（嵌套 `&mut &mut T` 等由 check 同样逐层剥层找到 impl；见下 deref_chain）。
                let self_ty = match *self.types.data(recv_ty) {
                    l_types::TyData::Ref { inner, .. } => inner,
                    _ => recv_ty,
                };
                let mut deref_chain: Vec<TyId> = Vec::new();
                let mut chain_has_ref = false;
                let mut chain_has_box = false;
                if !already {
                    if let Some(rt) = recv.ty {
                        let mut t = rt;
                        // B5-R2（GAP-03）：剥**任意层** `Ref`/`Box` 链直到 `self_ty`（旧：`Ref` 一层 + `Box` 链；
                        // 嵌套 `&mut &mut C`/`&&C`/`&mut &mut Box<C>` 现与显式 `(**r).m()` 同形：
                        // MIR 投影为连续 `Deref`，再按 receiver 取 `&*…`/`&mut *…` 或按值 `*…`）。
                        loop {
                            if t == self_ty {
                                break;
                            }
                            match *self.types.data(t) {
                                l_types::TyData::Ref { inner, .. } => {
                                    deref_chain.push(inner);
                                    chain_has_ref = true;
                                    t = inner;
                                }
                                l_types::TyData::Box(inner) => {
                                    deref_chain.push(inner);
                                    chain_has_box = true;
                                    t = inner;
                                }
                                _ => break,
                            }
                        }
                    }
                }
                let recv_operand = if already {
                    // B8-R21：方法接收者是**字段/地点里的 `&mut` 引用**（`w.r.bump(..)`；w.r: &mut Pair）——
                    // Rust 对方法接收者自动重借用（`&mut *w.r`），不是把 `&mut` 按值复制出来；旧 lowering
                    // 直接 `copy w.r` → check_mut_ref_copy_out 报「不能把 &mut 引用（w.r）按值复制出来」（FP）。
                    // 这里显式重借用 `&mut *place` 到临时（与 `let r=&mut *w.r; r.bump(..)` 同形）。
                    let recv_is_mut_ref = matches!(
                        self.types.data(recv_ty),
                        l_types::TyData::Ref { mutable: true, .. }
                    );
                    if recv_is_mut_ref {
                        if let Some(mut place) = self.try_place(recv) {
                            // B8-R25/IR-78（P0 保守收口）：接收者经 **Vec 元素里的 `&mut` 引用字段**
                            //（`v[0].r.bump(p.b)`；投影含 Vec 内部 `Field "ptr"`）且方法**有实参**时——R21
                            // 自动重借用只把重借用事实挂在容器 v（root=v 路径 [ptr,Deref,Index,r,Deref]），
                            // 未解析到元素引用根 p/q，实参读/借原根（X1–X7）会漏检（rustc E0503/E0502/E0499）；
                            // 这里保守**不自动重借用** → 回落 `copy v[0].r` → check_mut_ref_copy_out 拒绝
                            // （消 FN；代价：`v[0].r.bump(1)` 等有实参的合法调用暂 FP，记入报告/P-248；零实参
                            // `v[0].r.bump0()` 仍自动重借用允许——无实参无根冲突）。结构体字段 `w.r.bump(..)`
                            // 不受影响（R21 保持）；真正修复（自动重借用解析到根 p/q 并按 v 被借/根读判冲突）待后续。
                            // B8-R26：**数组元素**接收者（`a[0].r.bump(p.b)`；投影含 Index，无 Vec 的 `ptr`
                            // 字段）与 Vec 元素同类：R21 自动重借用事实挂容器 a/v 而非元素根 p/q → 有实参同样
                            // 漏检（数组 X1/X2/X5/X6/X7：Man 允 vs rustc E0503/E0499）；故把 R25 的 Vec 条件
                            // 扩展为「接收者路径含 Index（Vec 或数组元素）」+ 有实参 → 保守不自动重借用 → 拒；
                            // 数组 X3/X4（rustc 允）与 Z3/Z4 同属保守 FP；零实参仍允许；结构体字段接收者
                            //（`w.r.bump`，无 Index）保持 R21；嵌套 `vv[0][0]`/`o.arr[0]` 亦覆盖。
                            let crosses_elem = place
                                .projections
                                .iter()
                                .any(|p| matches!(p, Projection::Index { .. }));
                            // B8-R28：元素接收者 + 实参时，若**全部实参都是纯标量字面量/常量/标量局部**
                            //（Int/Float/Bool/Char 类型；不含字段读/二元/借用/引用局部）→ 实参不涉任何根
                            // 借用 → 自动重借用安全，允许（R25/R26 保守 FP：`v[0].r.bump(1)`、`v[0].r.bump(z1)`、
                            // `a[0].r.bump(1)`、`a[0].r.bump(k2)` → 允；rustc 允）；否则（Field/Binary/Unary/
                            // 引用局部等，如 `bump(p.b)`/`bump(v[0].r.b+1)`/`add_mut(&mut p)`）仍保守不自动重借用
                            // → 拒（消 FN）。X3/X4（自读/借同元素）仍保守 FP（R29+：真正根解析/实参分析）。
                            let scalar_ty = |ty: Option<l_types::TyId>| -> bool {
                                ty.is_some_and(|t| {
                                    matches!(
                                        self.types.data(t),
                                        l_types::TyData::Int { .. }
                                            | l_types::TyData::Float { .. }
                                            | l_types::TyData::Bool
                                            | l_types::TyData::Char
                                    )
                                })
                            };
                            let elem_args_safe = args.iter().all(|a| {
                                matches!(
                                    a.kind,
                                    HirExprKind::Int { .. }
                                        | HirExprKind::Float { .. }
                                        | HirExprKind::Char(_)
                                        | HirExprKind::Bool(_)
                                        | HirExprKind::Local(_)
                                        | HirExprKind::Const(_)
                                ) && scalar_ty(a.ty)
                            });
                            // B9-R7：**数组**元素接收者 + 实参全为「同元素自读/借不同字段」时允许自动重借用
                            //（X3 `a[0].r.bump(a[0].r.b + 1)`、X4 `a[0].r.add_mut(&mut *a[0].s)`；rustc 允；
                            // R25–R28 保守 FP）。保守条件：① 接收者首 Index 的基类型是数组（Vec 仍拒：Vec 下标
                            // 借容器；Vec X3/X4 非 FP）；② 每个实参要么纯标量（R28），要么只访问**同一容器、同一
                            // 索引前缀**：字段/下标/一元/二元/强转递归，根局部==接收者根、索引常量前缀==接收者
                            // 索引前缀；③ 实参中的 `&mut` 目标（如 `&mut *a[0].s`）只能是同元素**不同字段**（首字段
                            // != 接收者首字段；同字段 `&mut *a[0].r` → 拒，rustc E0499；整元素 → 拒）；其它根
                            //（`p.b`/`q.b`/`&mut p`/`&mut q`/`p.a`）→ 拒（X1/X2/X5/X6/X7 保持拒）；不同索引/动态
                            // 下标/调用/块 → 拒（保守 FP）。
                            // B9-R8/R9：下标安全——常量/标量局部/标量二元·一元·强转/标量字段读
                            //（`a[i]`、`a[i+1]`、`a[o.i]`；字段读被容器借用的根（`a[p.a]`/`a[q.a]`）由
                            // 借用检查拒绝，与 rustc E0503 对齐；调用/块/非标量 → 保守拒）。
                            fn ty_is_scalar(
                                ty: Option<l_types::TyId>,
                                types: &l_types::TypeTable,
                            ) -> bool {
                                ty.is_some_and(|t| {
                                    matches!(
                                        types.data(t),
                                        l_types::TyData::Int { .. }
                                            | l_types::TyData::Float { .. }
                                            | l_types::TyData::Bool
                                            | l_types::TyData::Char
                                    )
                                })
                            }
                            fn index_place_ok(e: &HirExpr, types: &l_types::TypeTable) -> bool {
                                match &e.kind {
                                    HirExprKind::Local(_) => true,
                                    HirExprKind::Field { base, .. } => index_place_ok(base, types),
                                    HirExprKind::Index { base, index } => {
                                        index_place_ok(base, types) && idx_expr_ok(index, types)
                                    }
                                    HirExprKind::Unary {
                                        op: UnOp::Deref,
                                        expr: inner,
                                    } => index_place_ok(inner, types),
                                    _ => false,
                                }
                            }
                            fn idx_expr_ok(e: &HirExpr, types: &l_types::TypeTable) -> bool {
                                match &e.kind {
                                    HirExprKind::Int { .. } | HirExprKind::Const(_) => true,
                                    HirExprKind::Local(_) => ty_is_scalar(e.ty, types),
                                    HirExprKind::Field { base, .. } => {
                                        ty_is_scalar(e.ty, types) && index_place_ok(base, types)
                                    }
                                    HirExprKind::Binary { lhs, rhs, .. } => {
                                        idx_expr_ok(lhs, types) && idx_expr_ok(rhs, types)
                                    }
                                    HirExprKind::Unary { expr: inner, .. } => {
                                        idx_expr_ok(inner, types)
                                    }
                                    HirExprKind::Cast { expr: inner, .. } => {
                                        idx_expr_ok(inner, types)
                                    }
                                    _ => false,
                                }
                            }
                            fn place_parts(
                                e: &HirExpr,
                                idx: &mut Vec<u64>,
                                fields: &mut Vec<String>,
                                types: &l_types::TypeTable,
                            ) -> Option<u32> {
                                match &e.kind {
                                    HirExprKind::Local(id) => Some(id.0),
                                    HirExprKind::Field { base, name } => {
                                        let r = place_parts(base, idx, fields, types)?;
                                        fields.push(name.clone());
                                        Some(r)
                                    }
                                    HirExprKind::Index { base, index } => {
                                        let v = match &index.kind {
                                            HirExprKind::Int { value, .. } => *value,
                                            _ if idx_expr_ok(index, types) => 0,
                                            _ => return None,
                                        };
                                        let r = place_parts(base, idx, fields, types)?;
                                        idx.push(v);
                                        Some(r)
                                    }
                                    HirExprKind::Unary {
                                        op: UnOp::Deref,
                                        expr: inner,
                                    } => place_parts(inner, idx, fields, types),
                                    _ => None,
                                }
                            }
                            fn post_index_fields(e: &HirExpr) -> Vec<String> {
                                match &e.kind {
                                    HirExprKind::Field { base, name } => {
                                        let mut v = post_index_fields(base);
                                        v.push(name.clone());
                                        v
                                    }
                                    HirExprKind::Index { .. } => Vec::new(),
                                    HirExprKind::Unary {
                                        op: UnOp::Deref,
                                        expr: inner,
                                    } => post_index_fields(inner),
                                    _ => Vec::new(),
                                }
                            }
                            fn first_index_base_is_array(
                                e: &HirExpr,
                                types: &l_types::TypeTable,
                            ) -> bool {
                                match &e.kind {
                                    HirExprKind::Field { base, .. } => {
                                        first_index_base_is_array(base, types)
                                    }
                                    HirExprKind::Index { base, .. } => matches!(
                                        base.ty.map(|t| types.data(t)),
                                        Some(l_types::TyData::Array { .. })
                                    ),
                                    HirExprKind::Unary {
                                        op: UnOp::Deref,
                                        expr,
                                    } => first_index_base_is_array(expr, types),
                                    _ => false,
                                }
                            }
                            // 数组接收者实参（R7–R10 保守）：只读/借用构造仅允许根==接收者根或纯标量；
                            // 剩余 FP（rustc 允、Man 仍拒→R11+）：无关根标量实参 G1 `a[0].r.bump(o.i)`、
                            // G5 `a[0].r.bump(a[0].r.b + o.i)`、无关根 `&mut` 实参 G8b `a[0].r.add_mut(&mut o2)`；
                            // 以及 Vec 的 G4/G9b；需真正根解析（R9 曾放宽→X1/X2/X5/X6/X7 变允，已回退）。
                            // `&mut` 同容器按 rustc `a[_]` 字段模型（同字段/整元素拒；不同字段允）；
                            // 其它根（`p.b`/`q.b`/`&mut p`/`&mut q`/`p.a`/`o.i`）→ 拒（X1/X2/X5/X6/X7
                            // 保持拒；无关根 `o.i`/`&mut o` 为剩余保守 FP→R10+）。
                            // B9-R14：地点路径（根 + 首段起完整段序列；`f:` 字段 / `i:` 下标 / `d` 解引用）。
                            // 用于结构字段兄弟区判定：同一根、根后首段不同（如 `sa.arr[0].r` vs `sa.w.r`）
                            // → 不重叠，读/`&mut` 与接收者互斥借用不冲突（Rust 字段模型）。
                            fn place_segments(e: &HirExpr, out: &mut Vec<String>) -> Option<u32> {
                                match &e.kind {
                                    HirExprKind::Local(id) => {
                                        out.push(format!("l{}", id.0));
                                        Some(id.0)
                                    }
                                    HirExprKind::Field { base, name, .. } => {
                                        let r = place_segments(base, out)?;
                                        out.push(format!("f:{name}"));
                                        Some(r)
                                    }
                                    HirExprKind::Index { base, index } => {
                                        let r = place_segments(base, out)?;
                                        match &index.kind {
                                            HirExprKind::Int { value, .. } => {
                                                out.push(format!("i:{value}"));
                                            }
                                            _ => out.push("i:?".to_string()),
                                        }
                                        Some(r)
                                    }
                                    HirExprKind::Unary {
                                        op: UnOp::Deref,
                                        expr,
                                    } => {
                                        let r = place_segments(expr, out)?;
                                        out.push("d".to_string());
                                        Some(r)
                                    }
                                    _ => None,
                                }
                            }
                            #[allow(clippy::too_many_arguments)]
                            fn arg_same_element(
                                e: &HirExpr,
                                root: u32,
                                ridx: &[u64],
                                recv_post: &[String],
                                recv_segs: &[String],
                                recv_prefix: &[String],
                                types: &l_types::TypeTable,
                                plain_ok: &dyn Fn(&HirExpr, bool) -> bool,
                            ) -> bool {
                                let same_place = |x: &HirExpr| -> Option<Vec<String>> {
                                    let mut i = Vec::new();
                                    let mut f = Vec::new();
                                    let r = place_parts(x, &mut i, &mut f, types)?;
                                    if r != root || i.len() != ridx.len() {
                                        return None;
                                    }
                                    // B9-R15：下标前字段前缀必须相同（`sa.arr[0].r` vs `sa.arr2[0].r`
                                    // 属不同字段兄弟区，不视为同元素；Rust 字段模型允许其互斥借用）。
                                    let mut segs = Vec::new();
                                    place_segments(x, &mut segs)?;
                                    let prefix: Vec<&String> =
                                        segs.iter().take_while(|s| !s.starts_with("i:")).collect();
                                    if prefix.len() != recv_prefix.len()
                                        || !prefix
                                            .iter()
                                            .zip(recv_prefix.iter())
                                            .all(|(a, b)| *a == b)
                                    {
                                        return None;
                                    }
                                    Some(f)
                                };
                                // B9-R14/R18：同根兄弟字段（`sa.w.r` vs `sa.arr[0].r`；嵌套
                                // `sa.inner.arr[0].r` vs `sa.inner.w.r`）→ 互斥借用不冲突：
                                // 从根后第 1 段起找**首个不同段**；两侧均为字段且字段名不同 → 兄弟区；
                                // 一方为另一方前缀或首异段非字段对 → 非兄弟（保守）。
                                let sibling = |x: &HirExpr| -> bool {
                                    let mut segs = Vec::new();
                                    let Some(r) = place_segments(x, &mut segs) else {
                                        return false;
                                    };
                                    if r != root || segs.len() < 2 || recv_segs.len() < 2 {
                                        return false;
                                    }
                                    let mut i = 1;
                                    while i < recv_segs.len() && i < segs.len() {
                                        if recv_segs[i] != segs[i] {
                                            return recv_segs[i].starts_with("f:")
                                                && segs[i].starts_with("f:");
                                        }
                                        i += 1;
                                    }
                                    false
                                };
                                match &e.kind {
                                    HirExprKind::Int { .. }
                                    | HirExprKind::Float { .. }
                                    | HirExprKind::Char(_)
                                    | HirExprKind::Bool(_)
                                    | HirExprKind::Const(_) => true,
                                    HirExprKind::Local(_) => ty_is_scalar(e.ty, types),
                                    HirExprKind::Field { .. } | HirExprKind::Index { .. } => {
                                        same_place(e).is_some()
                                            || sibling(e)
                                            || (ty_is_scalar(e.ty, types) && plain_ok(e, false))
                                    }
                                    HirExprKind::Unary {
                                        op: UnOp::RefMut,
                                        expr: target,
                                    } => {
                                        if same_place(target).is_none() {
                                            // B9-R10：无关根 `&mut`（如 `&mut o2`）——根未被借用且
                                            // 非引用/指针类型 → 与接收者容器无别名，放行；X5/X6 根 p/q
                                            // 曾被借用 → plain_ok=false 仍拒；`&mut` 访问需无活跃借用。
                                            // B9-R14：同根兄弟字段（`sa.w.r` vs `sa.arr[0].r`）→ 互斥借用不冲突。
                                            return plain_ok(target, true) || sibling(target);
                                        }
                                        // B9-R19：同一元素（同前缀/下标数）内**完整下标后字段序列**比较：
                                        // 首个不同字段 → 不同兄弟字段放行（`arr[0].inner.r` vs
                                        // `arr[0].inner.s`；跨下标不同叶字段亦放行，Rust 允许）；
                                        // 相等（同字段）或一方为前缀（整体 vs 子字段）→ 拒。
                                        let post = post_index_fields(target);
                                        let mut i = 0;
                                        while i < recv_post.len() && i < post.len() {
                                            if recv_post[i] != post[i] {
                                                return true;
                                            }
                                            i += 1;
                                        }
                                        false
                                    }
                                    HirExprKind::Unary { expr: inner, .. } => arg_same_element(
                                        inner,
                                        root,
                                        ridx,
                                        recv_post,
                                        recv_segs,
                                        recv_prefix,
                                        types,
                                        plain_ok,
                                    ),
                                    HirExprKind::Binary { lhs, rhs, .. } => {
                                        arg_same_element(
                                            lhs,
                                            root,
                                            ridx,
                                            recv_post,
                                            recv_segs,
                                            recv_prefix,
                                            types,
                                            plain_ok,
                                        ) && arg_same_element(
                                            rhs,
                                            root,
                                            ridx,
                                            recv_post,
                                            recv_segs,
                                            recv_prefix,
                                            types,
                                            plain_ok,
                                        )
                                    }
                                    HirExprKind::Cast { expr: inner, .. } => arg_same_element(
                                        inner,
                                        root,
                                        ridx,
                                        recv_post,
                                        recv_segs,
                                        recv_prefix,
                                        types,
                                        plain_ok,
                                    ),
                                    _ => false,
                                }
                            }
                            let mut recv_idx: Vec<u64> = Vec::new();
                            let mut recv_fields: Vec<String> = Vec::new();
                            let recv_root =
                                place_parts(recv, &mut recv_idx, &mut recv_fields, self.types);
                            let rfield = post_index_fields(recv);
                            let array_recv = first_index_base_is_array(recv, self.types);
                            // B9-R14：接收者首段（字段/下标）供兄弟区判定。
                            let recv_segs_owned = {
                                let mut segs = Vec::new();
                                let _ = place_segments(recv, &mut segs);
                                segs
                            };
                            let recv_segs = recv_segs_owned.as_slice();
                            let recv_prefix: Vec<String> = recv_segs_owned
                                .iter()
                                .take_while(|s| !s.starts_with("i:"))
                                .cloned()
                                .collect();
                            // B9-R10：无关根实参放行——根局部不在函数借用根集合、类型非引用/指针、
                            // 且不是接收者根（与容器无别名）；`&`/`&mut`/方法/调用/循环均扫描；
                            // 未支持表达式（match/closure/asm 等）→ 关闭（回退 R9 保守）。
                            let mut arg_bcounts: std::collections::HashMap<u32, usize> =
                                std::collections::HashMap::new();
                            let mut arg_mut_bcounts: std::collections::HashMap<u32, usize> =
                                std::collections::HashMap::new();
                            let mut arg_scan_ok = true;
                            for a in args.iter() {
                                if !scan_arg_borrows_expr(a, &mut arg_bcounts, &mut arg_mut_bcounts)
                                {
                                    arg_scan_ok = false;
                                }
                            }
                            let plain_ok = |x: &HirExpr, need_mut: bool| -> bool {
                                let Some(rr) = recv_root else {
                                    return false;
                                };
                                if self.borrow_scan_disabled
                                    || self.borrow_all_scan_disabled
                                    || !arg_scan_ok
                                {
                                    return false;
                                }
                                let Some(r) = hir_place_root(x) else {
                                    return false;
                                };
                                if r == rr {
                                    return false;
                                }
                                // B9-R11：根的**持久且活跃**借用——持有者仍活跃（=接收者根/循环内使用/
                                // 文本最后使用晚于本调用）的借用计数；减去当前调用实参内的借用
                                //（G8b/G9b/G12 的 `&mut o2` 归接收者根、被 arg_bcounts 抵消；容器初始化
                                // 里的 `&mut p` 持有者 a 活跃 → X1/X2/X5/X6/X7 仍拒；持有者 o/x 已死亡
                                // → F_FN2/F_FN3/dead shared 放行）。
                                let call_pos = recv.span.start;
                                // B9-R16：数组/Vec 统一——持久借用持有者活跃性（NLL 近似）：
                                // 持有者 = 接收者根 / 逃逸（传参/借出/移动/赋值）/ 循环内使用 / 文本最后使用晚于本调用。
                                // 只读访问（need_mut=false）只与活跃**可变**借用冲突；`&mut` 访问与任何活跃借用冲突。
                                // 当前调用实参内借用由 arg_bcounts 抵消。
                                let live = |h: &u32| {
                                    *h == rr
                                        || self.borrow_escaped.contains(h)
                                        || self.borrow_loop_used.contains(h)
                                        || self.borrow_last_use.get(h).copied().unwrap_or(0)
                                            > call_pos
                                };
                                let total = self
                                    .borrow_persistent
                                    .iter()
                                    .filter(|(br, h, is_mut)| {
                                        *br == r && (need_mut || *is_mut) && live(h)
                                    })
                                    .count();
                                let in_args = arg_bcounts.get(&r).copied().unwrap_or(0);
                                if total > in_args {
                                    return false;
                                }
                                let Some(ty) = hir_place_root_ty(x) else {
                                    return false;
                                };
                                !matches!(
                                    self.types.data(ty),
                                    l_types::TyData::Ref { .. } | l_types::TyData::Ptr { .. }
                                )
                            };
                            let elem_args_same = array_recv
                                && recv_root.is_some()
                                && !args.is_empty()
                                && args.iter().all(|a| {
                                    arg_same_element(
                                        a,
                                        recv_root.unwrap(),
                                        &recv_idx,
                                        &rfield,
                                        recv_segs,
                                        &recv_prefix,
                                        self.types,
                                        &plain_ok,
                                    )
                                });
                            // Vec 接收者：纯标量（R28）或无关根实参（R10：G4/G9b）；含 v 的实参
                            //（X3/X4）与曾被借用根（X1/X2/X5/X6/X7）仍拒。
                            let elem_args_unrelated_vec = !array_recv
                                && recv_root.is_some()
                                && !args.is_empty()
                                && args.iter().all(|a| vec_plain_arg(a, self.types, &plain_ok));
                            let elem_args_conflict = crosses_elem
                                && !args.is_empty()
                                && !(elem_args_safe || elem_args_same || elem_args_unrelated_vec);
                            if !place.projections.is_empty() && !elem_args_conflict {
                                place.projections.push(Projection::Deref { ty: self_ty });
                                let tmp = self.new_live_temp(recv_ty);
                                self.stmt_dead.push(tmp);
                                self.emit(Statement::Assign {
                                    place: Place::local(tmp),
                                    value: Rvalue::Ref {
                                        place,
                                        mutable: true,
                                        ty: recv_ty,
                                    },
                                });
                                Operand::Copy(Place::local(tmp))
                            } else {
                                self.lower_operand(recv)?
                            }
                        } else {
                            self.lower_operand(recv)?
                        }
                    } else {
                        self.lower_operand(recv)?
                    }
                } else {
                    let needs_place = !deref_chain.is_empty()
                        || matches!(
                            receiver,
                            l_hir::HirReceiver::Ref | l_hir::HirReceiver::RefMut
                        );
                    if !needs_place {
                        self.lower_operand(recv)?
                    } else {
                        // 接收者可能不是地点（`f().m()`）：先落成临时，再取引用/解引用
                        let mut place = match self.try_place(recv) {
                            Some(p) => {
                                if !self.is_initialized(&p) {
                                    let n = self.uninit_name(&p);
                                    self.uninit_diag(
                                        &p,
                                        recv.span,
                                        format!(
                                            "不能调用未初始化的局部 `{n}` 的方法：先初始化或整体赋值后再调用"
                                        ),
                                    );
                                    return None;
                                }
                                p
                            }
                            None => {
                                let rv = self.lower_expr(recv)?;
                                let ty_ = recv.ty?;
                                let tmp = self.new_live_temp(ty_);
                                self.emit(Statement::Assign {
                                    place: Place::local(tmp),
                                    value: rv,
                                });
                                Place::local(tmp)
                            }
                        };
                        // 统一按解引用链剥到 `self` 值（空链 = 接收者本身就是 `self` 值；Ref 仅一层 + Box 任意层）
                        for ty_ in &deref_chain {
                            place.projections.push(Projection::Deref { ty: *ty_ });
                        }
                        if matches!(receiver, l_hir::HirReceiver::Value) {
                            // `r.byval()`/`b.take()`：取解引用后的值（Copy 按值拷贝；owned 见下）
                            let op = Operand::Copy(place);
                            // B3-R21：`b.take()`（owned `Box` 链、无 `Ref`）等价 `(*b).take()`——内容整体搬进
                            // callee（callee 的 owned `self` 函数末 drop 一次）；这里按地点路径标 moved →
                            // Box 释放走 B2-R10 守卫（`*` 子树 moved → 只 `free` 外壳、不 drop 内容）。
                            // 链含 `Ref`（`r.take()`，`r: &mut Box<S>`/`&Box<S>`）或纯 Ref（`r.byval()`）→
                            // **不标** → move_check 报 `E-MOVE-OUT-OF-REF`（R13 边界）。
                            if chain_has_box
                                && !chain_has_ref
                                && self.types.data(self_ty).needs_drop(self.types)
                            {
                                self.mark_operand_moved(&op);
                            }
                            op
                        } else {
                            // Ref/RefMut：解引用链后取 `&`/`&mut` 重借用（`&*r`/`&*b`/`&mut **b`）
                            let tmp = self.new_live_temp(recv_ty);
                            self.stmt_dead.push(tmp);
                            self.emit(Statement::Assign {
                                place: Place::local(tmp),
                                value: Rvalue::Ref {
                                    place,
                                    mutable: matches!(receiver, l_hir::HirReceiver::RefMut),
                                    ty: recv_ty,
                                },
                            });
                            Operand::Copy(Place::local(tmp))
                        }
                    }
                };
                // B3-R20（GAP-03 P0 修复）：**按值 `self` 方法**（`s.take()` / `(*b).take()`：接收者类型 ==
                // 目标 `self` 参数类型、且 owned/needs_drop）→ 调用把接收者**整体搬进**被调函数：callee 的
                // `self` 是 owned 参数，函数末会 `drop(_0)` 一次。旧 lowering 只 `Copy` 地点、**没标 moved** →
                // 调用方作用域末又 drop 一次 → `E-DOUBLE-DROP`。这里与 `mark_user_call_args_moved` 对齐：
                // 按地点路径标 moved（字段/动态下标由 `mark_place_moved` 清 flag/通配；Copy 类型不标也不需要）。
                // move_check 早已把 owned 接收者当按值实参（`Callee::Fn` args[0]）标 moved/查 use-after-move；
                // borrow 早已按「移动即写」查冲突——缺的只是 lowering 自己的 moved 集。
                // 注：`r.byval()`（`r: &S/&mut S` → `*r`）与 `b.take()`（`Box` 链，见上）走 `deref_chain` 分支：
                // 前者 owned 由 move_check 报 `E-MOVE-OUT-OF-REF`（**不**在 `already` 这里标 moved）；
                // 后者已在上面标 moved。
                if already
                    && matches!(receiver, l_hir::HirReceiver::Value)
                    && self.types.data(recv_ty).needs_drop(self.types)
                {
                    self.mark_operand_moved(&recv_operand);
                }
                let mut operands = vec![recv_operand];
                for a in args {
                    operands.push(self.lower_operand(a)?);
                }
                Some(Rvalue::Call {
                    callee: Callee::Fn(fn_id),
                    args: operands,
                    ret: ty,
                })
            }

            // B2-R5：元组字面量 `(a, b, ...)` → `Aggregate`（元素按声明序；`aggregate` 统一标记 owned 操作数 move）。
            HirExprKind::Tuple { elems } => {
                let ty = expr.ty?;
                let mut operands = Vec::with_capacity(elems.len());
                for e in elems {
                    operands.push(self.lower_operand(e)?);
                }
                Some(self.aggregate(ty, operands))
            }
            HirExprKind::Field { base, name } => {
                let base_ty = base.ty?;
                // L8 C3b3：切片 `len` = 胖指针第 2 字段（offset = 总大小 - usize 大小）。
                let slice_ty = match self.types.data(base_ty) {
                    // GAP-07 R27：`UserSlice<T>` 与切片同形（{ptr,len}），`.len` 读第 2 字段
                    l_types::TyData::Slice(_)
                    | l_types::TyData::Str
                    | l_types::TyData::UserSlice(_) => Some(base_ty),
                    l_types::TyData::Ref { inner, .. } => match self.types.data(*inner) {
                        l_types::TyData::Slice(_)
                        | l_types::TyData::Str
                        | l_types::TyData::UserSlice(_) => Some(*inner),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(slice_ty) = slice_ty {
                    if name != "len" {
                        return None;
                    }
                    let mut place = self.lower_place(base)?;
                    if !self.uninit_read_ok(&place, base.span) {
                        return None;
                    }
                    let usize_ty = expr.ty?;
                    let total = self.types.layout_of(slice_ty).size;
                    let usize_size = self.types.layout_of(usize_ty).size;
                    place.projections.push(Projection::Field {
                        name: name.clone(),
                        ty: usize_ty,
                        offset: total - usize_size,
                    });
                    return Some(Rvalue::Use(place));
                }
                // B2-R5 / B2-R14：字段访问自动解引用链（任意层 Ref/Box）——`t.0` 元组字段、`Box<Box<Q>>.s`、
                // `Box<(T, U)>.0`；引用/Box 逐层 `Deref`（Box 为自有堆解引用，move_key/guard 记 `*`）。
                let mut deref_tys: Vec<TyId> = Vec::new();
                let mut cur_ty = base_ty;
                while let l_types::TyData::Ref { inner, .. } | l_types::TyData::Box(inner) =
                    *self.types.data(cur_ty)
                {
                    deref_tys.push(inner);
                    cur_ty = inner;
                }
                if let l_types::TyData::Tuple(items) = self.types.data(cur_ty).clone() {
                    let idx: usize = name.parse().ok()?;
                    let mut place = self.lower_place(base)?;
                    for dt in &deref_tys {
                        place.projections.push(Projection::Deref { ty: *dt });
                    }
                    let field_ty = *items.get(idx)?;
                    let offset = self.types.field_offset(cur_ty, idx)?;
                    place.projections.push(Projection::Field {
                        name: name.clone(),
                        ty: field_ty,
                        offset,
                    });
                    if !self.uninit_read_ok(&place, expr.span) {
                        return None;
                    }
                    return Some(Rvalue::Use(place));
                }
                let mut place = self.lower_place(base)?;
                for dt in &deref_tys {
                    place.projections.push(Projection::Deref { ty: *dt });
                }
                // OQ-U-05：位域读——读存储单元（字节投影）→ `>> bit_offset` → `& mask`（LSB 位序；无符号扩展）。
                if let Some(pos) = self.types.bit_field_named(cur_ty, name) {
                    let (_, _, field_ty) = self.types.field_by_name(cur_ty, name)?;
                    place.projections.push(Projection::Field {
                        name: name.clone(),
                        ty: field_ty,
                        offset: pos.unit_offset,
                    });
                    if !self.uninit_read_ok(&place, expr.span) {
                        return None;
                    }
                    let local = self.bitfield_read_local(place, field_ty, pos);
                    return Some(Rvalue::Use(Place::local(local)));
                }
                // R9：字段读的初始化检查放到**加完字段投影之后**（`h.s` 在 h.s 已初始化而根 h 未整体初始化时
                // 合法；`h.k` 未初始化 → 带字段名拒绝）。`p.x`/`b.x`（Deref 投影）自动退回根检查。
                let (_, offset, field_ty) = self.types.field_by_name(cur_ty, name)?;
                place.projections.push(Projection::Field {
                    name: name.clone(),
                    ty: field_ty,
                    offset,
                });
                if !self.uninit_read_ok(&place, expr.span) {
                    return None;
                }
                Some(Rvalue::Use(place))
            }
            HirExprKind::Index { base, index } => {
                let base_ty = base.ty?;
                // L8：切片索引 —— 读胖指针的 ptr 字段再按 stride 偏移，并做运行期边界检查。
                // 第 223 轮：`Vec<T>` 下标 `v[i]` 同规则；**B2-R3（GAP-07 第十二刀）**：Vec 布局是 R22 固定表示
                // `{ ptr, i64 len@8, i64 cap@16 }`（24B），len 偏移 = **8**（不是 pointer_bytes——32 位 ptr=4 时
                // 旧代码读 offset 4 的填充/垃圾 → `v[i]` 越界误 panic；`v[299]`/`v[0]` 首次暴露）。
                // 越界走同一 trap 块（panic），元素地点 = base.ptr -> Deref -> Index(i)。
                // B2-R14：`Box<[T;N]>`/`Box<Vec<T>>` 下标——先剥 Box 链（`box_derefs` 逐层 Deref）；引用链沿用既有规则。
                let mut box_derefs: Vec<TyId> = Vec::new();
                let mut idx_base = base_ty;
                while let l_types::TyData::Box(inner) = self.types.data(idx_base) {
                    box_derefs.push(*inner);
                    idx_base = *inner;
                }
                let base_size = self.types.layout_of(idx_base).size;
                // 第 224/241 轮：引用链指向 `Vec<T>`（`&Vec`/`&mut Vec`/`&&Vec`…）下标 =
                // 逐层 Deref 到 Vec 结构体再取 ptr/len；`&[T]` 仍是切片（胖指针）路径。
                let mut seq = None;
                let mut vec_derefs: Vec<TyId> = box_derefs.clone();
                match self.types.data(idx_base) {
                    l_types::TyData::Ref { .. } => {
                        // 统一走引用链：终点 Slice（胖指针，多层引用需先 Deref 到胖指针）、
                        // Array（逐层 Deref 到数组值）或 Vec（逐层 Deref 到 Vec 结构体）。
                        let mut t = idx_base;
                        let mut refs = Vec::new();
                        while let l_types::TyData::Ref { inner, .. } = self.types.data(t) {
                            refs.push(*inner);
                            t = *inner;
                        }
                        match self.types.data(t) {
                            l_types::TyData::Slice(e) => {
                                let fat_ty = if refs.len() >= 2 {
                                    refs[refs.len() - 2]
                                } else {
                                    idx_base
                                };
                                let len_off = self.types.layout_of(fat_ty).size / 2;
                                seq = Some((*e, 0u64, len_off));
                                vec_derefs.extend_from_slice(&refs[..refs.len().saturating_sub(1)]);
                            }
                            l_types::TyData::Vec(e) => {
                                seq = Some((*e, 0u64, 8u64));
                                vec_derefs.extend(refs);
                            }
                            // 2027-01-02 GL-11a：引用链指向固定数组——逐层 Deref 到数组值后
                            // 走数组下标路径（运行期边界检查同数组）。
                            l_types::TyData::Array { .. } => {
                                idx_base = t;
                                vec_derefs.extend(refs);
                            }
                            _ => {}
                        }
                    }
                    l_types::TyData::Slice(e) => seq = Some((*e, 0u64, base_size / 2)),
                    l_types::TyData::Vec(e) => seq = Some((*e, 0u64, 8u64)),
                    _ => {}
                }
                if let Some((elem_ty, ptr_off, len_off)) = seq {
                    let stride = self.types.layout_of(elem_ty).size;
                    // P-462（B17-R35；GAP-25/GL-11j P1 codegen bug）：下标表达式若是带投影的
                    // 地点（`v[s.n]`/`v[tt.0]`/`v[a[0]]`…），必须先读进临时局部再参与边界检查
                    // 与 Index 投影；旧代码用 `idx_place.local`（根局部），会把整个 struct/tuple
                    // 值当 usize（clang: `icmp ult %struct.0 %t5, %t6` invalid IR）。
                    let (idx_local, idx_ty) = self.lower_array_index(index)?;
                    // len = 胖指针后半 / Vec 的 len 字段
                    let mut len_place = self.lower_place(base)?;
                    if !self.uninit_read_ok(&len_place, base.span) {
                        return None;
                    }
                    for vt in &vec_derefs {
                        len_place.projections.push(Projection::Deref { ty: *vt });
                    }
                    len_place.projections.push(Projection::Field {
                        name: "len".to_string(),
                        ty: idx_ty,
                        offset: len_off,
                    });
                    let len_tmp = self.new_live_temp(idx_ty);
                    self.emit(Statement::Assign {
                        place: Place::local(len_tmp),
                        value: Rvalue::Use(len_place),
                    });
                    let ok = self.new_live_temp(self.bool_ty);
                    self.emit(Statement::Assign {
                        place: Place::local(ok),
                        value: Rvalue::Binary {
                            op: BinOp::Lt,
                            lhs: Operand::Copy(Place::local(idx_local)),
                            rhs: Operand::Copy(Place::local(len_tmp)),
                            ty: self.bool_ty,
                        },
                    });
                    let trap = self.trap_block();
                    self.branch_on(Operand::Copy(Place::local(ok)), trap);
                    // 2027-01-02 OQ-U-09：值位置 `v[i]` 的 owned 元素 move-out → VecTake（墓碑）。
                    // 仅当基础是（Box 链内）值 Vec 或全 `&mut` 引用链到 Vec、元素非可复制、且地点可写。
                    let term_vec = {
                        let mut term = matches!(self.types.data(idx_base), l_types::TyData::Vec(_));
                        if !term {
                            let mut t = idx_base;
                            let mut all_mut = true;
                            while let l_types::TyData::Ref { inner, mutable } =
                                self.types.data(t).clone()
                            {
                                if !mutable {
                                    all_mut = false;
                                }
                                t = inner;
                            }
                            term = all_mut && matches!(self.types.data(t), l_types::TyData::Vec(_));
                        }
                        term
                    };
                    if term_vec && !self.for_each_elem_copyable(elem_ty, 0) {
                        let mut vp = self.lower_place(base)?;
                        if !self.uninit_read_ok(&vp, base.span) {
                            return None;
                        }
                        for vt in &vec_derefs {
                            vp.projections.push(Projection::Deref { ty: *vt });
                        }
                        return Some(Rvalue::VecTake {
                            vec: vp,
                            index: Operand::Copy(Place::local(idx_local)),
                            elem: elem_ty,
                            ret: elem_ty,
                        });
                    }
                    // 元素 place：base.ptr -> Deref -> Index(i)
                    let mut place = self.lower_place(base)?;
                    if !self.uninit_read_ok(&place, base.span) {
                        return None;
                    }
                    for vt in &vec_derefs {
                        place.projections.push(Projection::Deref { ty: *vt });
                    }
                    place.projections.push(Projection::Field {
                        name: "ptr".to_string(),
                        ty: elem_ty,
                        offset: ptr_off,
                    });
                    place.projections.push(Projection::Deref { ty: elem_ty });
                    place.projections.push(Projection::Index {
                        elem: elem_ty,
                        stride,
                        index: idx_local,
                        const_index: None,
                    });
                    return Some(Rvalue::Use(place));
                }
                let (elem_ty, array_len) = match self.types.data(idx_base) {
                    l_types::TyData::Array { elem, len } => (*elem, *len),
                    _ => return None,
                };
                let stride = self.types.layout_of(elem_ty).size;

                // P0-14：非恒定下标在**运行期**查边界，越界跳到 panic 块。
                // 常量下标已经在 check 期报过 `E-INDEX-OOB`，这里不重复生成检查
                // （生成也会被前面的诊断挡住）。
                // 第 161 轮：下标只求值一次（检查与取地址共用同一个局部）。
                let (idx_local, idx_ty) = self.lower_array_index(index)?;
                if !matches!(index.kind, HirExprKind::Int { .. }) {
                    self.check_array_bounds_local(idx_local, idx_ty, array_len);
                }

                let mut place = self.lower_place(base)?;
                for dt in &vec_derefs {
                    place.projections.push(Projection::Deref { ty: *dt });
                }
                // GAP-03 新批 R12：数组元素级部分初始化——常量下标 `arr[0]` 的读守卫放在**加完 Index 投影之后**
                // （`is_initialized` 按 `#i` 路径判断元素是否已初始化；含 `let x = arr[0]`/`return arr[0]` 路径）；
                // 动态下标退化为根（保守：根未整体初始化 → 拒绝）。
                place.projections.push(Projection::Index {
                    elem: elem_ty,
                    stride,
                    index: idx_local,
                    const_index: match &index.kind {
                        HirExprKind::Int { value, .. } => Some(*value),
                        _ => None,
                    },
                });
                if !self.uninit_read_ok(&place, base.span) {
                    return None;
                }
                Some(Rvalue::Use(place))
            }

            // 第 237 轮：`v[a..b]` —— `Vec<T>` 切片（`&[T]` 胖指针视图；越界/逆序 trap）。
            HirExprKind::Slice { base, start, end } => {
                self.lower_slice_rvalue(base, start, end.as_deref(), ty, false)
            }

            // L8c G3：prelude 无载荷变体值（checker 已把 enum_ty/index 填好）
            HirExprKind::PreludeVariant { enum_ty, index, .. } => {
                let tag_ty = self.u32_ty();
                Some(self.aggregate(
                    *enum_ty,
                    vec![Operand::Constant(ConstValue::Int {
                        value: *index as u64,
                        ty: tag_ty,
                    })],
                ))
            }
            HirExprKind::Variant { enum_ty, index } => {
                let tag_ty = self.u32_ty();
                Some(self.aggregate(
                    *enum_ty,
                    vec![Operand::Constant(ConstValue::Int {
                        value: *index as u64,
                        // tag 的宽度由布局固定为 u32；不能用枚举类型本身
                        ty: tag_ty,
                    })],
                ))
            }

            // L9a：函数名当值 → 取函数地址
            HirExprKind::FnRef(id) => Some(Rvalue::FnAddr { fn_id: *id }),

            // D67 S3：捕获闭包值构造 —— env 快照（tuple）+ code 指针
            HirExprKind::Closure { fn_id, env, .. } => {
                let closure_ty = ty;
                let env_ty = match self.types.data(closure_ty) {
                    l_types::TyData::Closure { env, .. } => *env,
                    _ => return None,
                };
                let env_tmp = self.new_live_temp(env_ty);
                let mut env_fields = Vec::new();
                for e in env {
                    env_fields.push(self.lower_operand(e)?);
                }
                let env_agg = self.aggregate(env_ty, env_fields);
                self.emit(Statement::Assign {
                    place: Place::local(env_tmp),
                    value: env_agg,
                });
                let closure_fields = vec![
                    Operand::Constant(ConstValue::FnPtr(*fn_id)),
                    Operand::Copy(Place::local(env_tmp)),
                ];
                Some(self.aggregate(closure_ty, closure_fields))
            }

            // L8c G3：`expr?`
            HirExprKind::Try { expr: inner } => self.lower_try(inner),

            HirExprKind::Match { scrutinee, arms } => {
                self.lower_match(scrutinee, arms, ty, expr.span)
            }

            HirExprKind::GlobalAddr { index, ty } => {
                let _ = ty;
                // 索引 → 全局名字（mir.globals 与 hir.statics 同序）
                let name = self.global_names.get(*index as usize)?.clone();
                Some(Rvalue::GlobalAddr { name, offset: 0 })
            }
            HirExprKind::Repeat { value, count, ty } => {
                // v1：重复的初值必须是常量（数组静态初始化/清零）
                let const_value = match &value.kind {
                    HirExprKind::Int { value, .. } => {
                        let elem = match self.types.data(*ty) {
                            l_types::TyData::Array { elem, .. } => *elem,
                            _ => *ty,
                        };
                        Some(ConstValue::Int {
                            value: *value,
                            ty: elem,
                        })
                    }
                    HirExprKind::Bool(b) => Some(ConstValue::Bool(*b)),
                    _ => None,
                };
                match const_value {
                    Some(cv) => Some(Rvalue::Repeat {
                        value: cv,
                        count: *count,
                        ty: *ty,
                    }),
                    None => {
                        self.diags.push(Diagnostic::error(
                            codes::UNSUPPORTED,
                            expr.span,
                            "`[v; N]` 的 v1 只支持常量初值",
                        ));
                        None
                    }
                }
            }
            // L8：`&[T; N]` → `&[T]` 强转 = 胖指针 `{ptr, len}`。
            HirExprKind::SliceFromArray {
                array,
                len,
                ty,
                len_ty,
            } => {
                // 不在这里 intern 类型：checker 已经把 `ty`（&[T]）和 `len_ty` 填好。
                let ptr = self.lower_operand(array)?;
                Some(self.aggregate(
                    *ty,
                    vec![
                        ptr,
                        Operand::Constant(ConstValue::Int {
                            value: *len,
                            ty: *len_ty,
                        }),
                    ],
                ))
            }
            // B5-R13：`&Vec<T>` → `&[T]`（`&mut Vec<T>` → `&mut [T]`）= `{ptr, len}`：`VecLen` 取 len +
            // `VecSlice` 基 `Vec` 全区间（start=0、end=len；不发生越界/逆序）。`vec` 是 `&Vec`/`&mut Vec`（或
            // 指向它的引用局部），lower_place 后 push `Deref{Vec}` 得到 Vec 地点。
            HirExprKind::SliceFromVec { vec, ty, len_ty } => {
                let raw = vec.ty?;
                let (vty, elem) = match self.types.data(raw).clone() {
                    l_types::TyData::Ref { inner, .. } => match self.types.data(inner) {
                        l_types::TyData::Vec(e) => (inner, *e),
                        _ => return None,
                    },
                    _ => return None,
                };
                let want_mut = matches!(
                    self.types.data(*ty),
                    l_types::TyData::Ref { mutable: true, .. }
                );
                // B5-R16（GAP-03 修 R13 漏洞）：`&v`/`&mut v`（`vec` 是 Unary Ref/RefMut）**直接以 `v` 为基**，
                // 不先降成临时 `&Vec`——`VecSlice` 的借用事实根 = `v`、持有者 = 切片目标（s），于是
                // `let s: &[i64] = &v; vec_push(v, ..)` / `vec_extend(v, &v)` 按活跃借用拒绝（R13 旧路径事实挂
                // 临时引用 → 漏报 → 扩容后 `s` 悬垂）。`r: &Vec`/`&mut Vec` 局部（非 Unary）仍走旧路径
                // （基 = `r.*`，事实根 = `r`，与显式 `&r[a..b]` 一致）。
                let place = match &vec.kind {
                    HirExprKind::Unary {
                        op: l_hir::UnOp::Ref | l_hir::UnOp::RefMut,
                        expr: inner,
                    } => {
                        let inner_ty = inner.ty?;
                        if !matches!(self.types.data(inner_ty), l_types::TyData::Vec(_)) {
                            return None;
                        }
                        self.lower_place(inner)?
                    }
                    _ => {
                        let mut p = self.lower_place(vec)?;
                        p.projections.push(Projection::Deref { ty: vty });
                        p
                    }
                };
                if !self.uninit_read_ok(&place, vec.span) {
                    return None;
                }
                let len_tmp = self.new_live_temp(*len_ty);
                self.emit(Statement::Assign {
                    place: Place::local(len_tmp),
                    value: Rvalue::VecLen {
                        value: Operand::Copy(place.clone()),
                        ret: *len_ty,
                    },
                });
                let start = Operand::Constant(ConstValue::Int {
                    value: 0,
                    ty: *len_ty,
                });
                let end = Operand::Copy(Place::local(len_tmp));
                Some(Rvalue::VecSlice {
                    vec: place,
                    base: SliceBase::Vec,
                    start,
                    end,
                    end_open: false,
                    elem,
                    mutable: want_mut,
                    ret: *ty,
                })
            }
            // 第 207 轮：`&String`/`&mut String` → `&str`：读 String 的 ptr/len 构造 `{ptr,len}`。
            HirExprKind::StrFromString { string, ty } => {
                let s = self.lower_operand(string)?;
                Some(Rvalue::StrFromString {
                    string: s,
                    ret: *ty,
                })
            }
            HirExprKind::ArrayLit { elems, ty } => {
                let fields: Vec<Operand> = elems
                    .iter()
                    .map(|e| {
                        self.lower_operand(e)
                            .unwrap_or(Operand::Constant(ConstValue::Unit))
                    })
                    .collect();
                Some(self.aggregate(*ty, fields))
            }

            HirExprKind::Asm {
                template,
                inputs,
                options,
                ..
            } => {
                let mut args: Vec<(AsmReg, Operand)> = Vec::new();
                for (reg, e) in inputs {
                    match self.asm_arg(e) {
                        Some(op) => args.push((asm_reg(reg), op)),
                        None => self.diags.push(
                            Diagnostic::error(
                                codes::UNSUPPORTED,
                                e.span,
                                "内联汇编的操作数无法降级",
                            )
                            .with_help("把值先存进一个局部变量，再传进 asm!"),
                        ),
                    }
                }
                Some(Rvalue::Asm {
                    template: template.clone(),
                    args,
                    outputs: Vec::new(),
                    options: options.clone(),
                })
            }

            HirExprKind::Const(id) => self.lower_const(*id, expr.span),
            // GL-11a 主线 R8（2026-12-19）：布局内建——内联成编译期整数常量（usize）。
            HirExprKind::Layout { kind, ty, field } => {
                let value = match const_layout_value(*kind, *ty, field, self.types) {
                    Ok(v) => v,
                    Err(reason) => {
                        self.diags
                            .push(Diagnostic::error(codes::UNSUPPORTED, expr.span, reason));
                        return None;
                    }
                };
                let rty = expr.ty.unwrap_or(self.usize_ty);
                Some(Rvalue::Const(ConstValue::Int { value, ty: rty }))
            }
            HirExprKind::LibConst { .. } => None,
            // GL-04f：块表达式（`if let` 去糖的分支体）——按语句块降级；其值不参与返回
            // （块尾值规则保证 `()`/`!`，match 结果随后被丢弃）。块内语句与尾部照常降级。
            HirExprKind::Block(block) => {
                let mark = self.begin_scope();
                for stmt in &block.stmts {
                    self.lower_stmt(stmt);
                }
                if let Some(tail) = &block.tail {
                    self.lower_tail_or_stmt(tail);
                }
                self.end_scope(mark);
                // 2027-01-02 GL-11a：块内 return/break/continue 发散时也返回占位 unit
                // （类型系统保证块尾/块值只能是 `()`/`!`；当前路径已不可达，调用方的后续
                // emit 会自动 no-op）。旧代码返回 None → `let x = { return 7 }` 被误报
                // “初值无法降级到 MIR”。
                Some(Rvalue::Const(ConstValue::Unit))
            }
            // GL-04f（2027-01-02）：解构 `match` 的内部值块——独立作用域执行绑定语句，再求 `tail`
            // 的值作为表达式结果。结果临时建在块作用域**外**（`end_scope` 不能把它析构掉）；
            // `tail` 的值若是内层局部则按 move 处理（移出后内层作用域不再 Drop）。
            HirExprKind::LetBlock { stmts, tail, .. } => {
                let result_ty = expr.ty.or(tail.ty)?;
                let result = self.new_live_temp(result_ty);
                let mark = self.begin_scope();
                for stmt in stmts {
                    self.lower_stmt(stmt);
                }
                if let Some(rv) = self.lower_expr(tail) {
                    if let Rvalue::Use(p) = &rv {
                        self.mark_place_moved(p);
                    }
                    self.emit(Statement::Assign {
                        place: Place::local(result),
                        value: rv,
                    });
                }
                self.end_scope(mark);
                Some(Rvalue::Use(Place::local(result)))
            }
            HirExprKind::Error => None,
        }
    }

    /// `match` → 读 tag、SwitchInt、各分支一块、汇合到 join。
    /// u32 的 `TyId`：枚举 tag 的固定宽度。
    ///
    /// 查表而不新建——类型表在降级期是只读的。
    fn u32_ty(&self) -> TyId {
        (0..self.types.len())
            .map(|i| TyId(i as u32))
            .find(|id| {
                matches!(
                    self.types.data(*id),
                    TyData::Int {
                        signed: false,
                        bits: 32
                    }
                )
            })
            .unwrap_or(TyId(0))
    }

    /// u64 的 `TyId`：`CriticalSection` 令牌的 `flags` 字段用它（checker 建令牌类型时已登记）。
    fn u64_ty(&self) -> TyId {
        (0..self.types.len())
            .map(|i| TyId(i as u32))
            .find(|id| {
                matches!(
                    self.types.data(*id),
                    TyData::Int {
                        signed: false,
                        bits: 64
                    }
                )
            })
            .unwrap_or(TyId(0))
    }

    /// L8c G3：`expr?` —— Ok 取 payload 继续；Err 整个值提前返回。
    ///
    /// checker 已保证：所在函数返回 `Result<_, E>`、操作数是同构 `Result<T, E>`，
    /// 所以 Err 分支可以直接把 inner 值当返回值（布局完全一致）。
    fn lower_try(&mut self, inner: &HirExpr) -> Option<Rvalue> {
        let inner_ty = inner.ty?;
        let ok_idx = self.types.variant_index(inner_ty, "Ok")? as u32;
        let ok_ty = match self.types.data(inner_ty) {
            l_types::TyData::Enum(id) => {
                let def = self.types.enum_def(*id)?;
                def.variants.get(ok_idx as usize)?.fields.first().copied()?
            }
            _ => return None,
        };
        let ok_offset = self
            .types
            .enum_payload_field_offset(inner_ty, ok_idx as usize, 0)
            .unwrap_or(4);

        let op = self.lower_operand(inner)?;
        let slot = self.new_live_temp(inner_ty);
        self.emit(Statement::Assign {
            place: Place::local(slot),
            value: rvalue_of_operand(op),
        });

        let tag = self.new_live_temp(self.u32_ty());
        self.emit(Statement::Assign {
            place: Place::local(tag),
            value: Rvalue::EnumTag {
                place: Place::local(slot),
                enum_ty: inner_ty,
            },
        });

        let ok_block = self.new_block();
        let err_block = self.new_block();
        let join = self.new_block();
        // `out` 必须在**分支之前**就 StorageLive：Err 分支会走 `emit_return`，
        // 那里统一 `release_all_locals()`；若 out 只在 ok 块里 live，验证器会报
        // E-MIR-DEAD-NOT-LIVE（err 路径没 live 就 dead）。
        let out = self.new_live_temp(ok_ty);
        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(tag)),
            targets: vec![(ok_idx as u64, ok_block)],
            otherwise: err_block,
        });

        // Ok：取出 payload 继续
        self.switch_to(ok_block);
        self.emit(Statement::Assign {
            place: Place::local(out),
            value: Rvalue::EnumPayload {
                place: Place::local(slot),
                enum_ty: inner_ty,
                variant: ok_idx,
                index: 0,
                ty: ok_ty,
                offset: ok_offset,
            },
        });
        self.terminate(Terminator::Goto { target: join });

        // Err：整个 Result 值作为函数返回值提前返回
        self.switch_to(err_block);
        if let Some(ret_slot) = self.ret_slot {
            self.emit(Statement::Assign {
                place: Place::local(ret_slot),
                value: Rvalue::Use(Place::local(slot)),
            });
            self.mark_local_moved(slot.0);
        }
        let returned = self.ret_slot.map(|id| Operand::Copy(Place::local(id)));
        self.emit_return(returned);

        self.switch_to(join);
        Some(Rvalue::Use(Place::local(out)))
    }

    /// GL-04f（GAP-19 条件 3）：`let P = e else { ... }` 降级。
    ///
    /// 成功路径：绑定局部建在**当前（外层）作用域**（不 begin_scope），枚举读 tag / 标量比值，
    /// 命中后复制读载荷（checker 拒绝 owned 载荷绑定，故不搬走 scrutinee）；失败路径执行 `else`
    /// 块（checker 保证发散，不回落到 join）。**先降级 else 再建绑定**：else 内 `return` 的
    /// live 释放/恢复不会误伤未在该路径 StorageLive 的绑定局部。
    fn lower_let_else(
        &mut self,
        pat: &HirArmPat,
        scrutinee: &HirExpr,
        guard: Option<&HirExpr>,
        else_block: &l_hir::HirBlock,
    ) {
        // `_` 模式（正常不会由 let-else parser 路径产生；兜底：求值丢弃后继续）。
        if matches!(pat, HirArmPat::Wild) {
            self.lower_tail_or_stmt(scrutinee);
            return;
        }
        let Some(raw_ty) = scrutinee.ty else {
            return;
        };
        if matches!(self.types.data(raw_ty), TyData::Never) {
            let _ = self.lower_operand(scrutinee);
            self.terminate(Terminator::Unreachable);
            return;
        }
        let match_bb = self.new_block();
        let else_bb = self.new_block();
        let join = self.new_block();
        // 绑定创建前的基：else 块的发散/返回路径据此清 live。
        self.branch_bases.push(self.locals.len());
        let enum_eid = match self.types.data(raw_ty).clone() {
            TyData::Enum(eid) => Some(eid),
            _ => None,
        };
        let mut scrutinee_place: Option<Place> = None;
        if let Some(eid) = enum_eid {
            let _ = eid;
            let Some(place) = self.lower_place(scrutinee) else {
                self.branch_bases.pop();
                return;
            };
            if !self.uninit_read_ok(&place, scrutinee.span) {
                self.branch_bases.pop();
                return;
            }
            let tag_ty = self.u32_ty();
            let tag = self.new_live_temp(tag_ty);
            self.emit(Statement::Assign {
                place: Place::local(tag),
                value: Rvalue::EnumTag {
                    place: place.clone(),
                    enum_ty: raw_ty,
                },
            });
            let index = match pat {
                HirArmPat::Variant { index, .. } => *index,
                HirArmPat::PreludeVariant { index, .. } => *index,
                _ => u32::MAX,
            };
            let mut targets = Vec::new();
            if index != u32::MAX {
                targets.push((index as u64, match_bb));
            }
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(tag)),
                targets,
                otherwise: else_bb,
            });
            scrutinee_place = Some(place);
        } else {
            // 标量（整数/bool/char）字面量模式：一次求值 + 比较二选一。
            let Some(op) = self.lower_operand(scrutinee) else {
                self.branch_bases.pop();
                return;
            };
            let discr = self.new_live_temp(raw_ty);
            self.emit(Statement::Assign {
                place: Place::local(discr),
                value: rvalue_of_operand(op),
            });
            let value = match pat {
                HirArmPat::Lit { value, .. } => *value,
                _ => 0,
            };
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(discr)),
                targets: vec![(value, match_bb)],
                otherwise: else_bb,
            });
        }
        // 失败路径先降级：绑定尚未创建 → 其 live 状态不被 else 内 return 波及。
        self.switch_to(else_bb);
        let mark = self.begin_scope();
        for stmt in &else_block.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &else_block.tail {
            self.lower_tail_or_stmt(tail);
        }
        self.end_scope(mark);
        if self.current.is_some() {
            // checker 拒绝非发散 else；保守兜底：不得落回后续语句。
            self.terminate(Terminator::Unreachable);
        }
        // 命中路径：外层作用域建立绑定并复制读载荷（Copy/纯数据；不搬走 scrutinee）。
        self.switch_to(match_bb);
        if let (
            Some(place),
            Some(eid),
            HirArmPat::Variant {
                index, bindings, ..
            },
        ) = (scrutinee_place, enum_eid, pat)
        {
            let payload = self
                .types
                .enum_def(eid)
                .and_then(|d| d.variants.get(*index as usize).map(|v| v.fields.clone()))
                .unwrap_or_default();
            for (i, local) in bindings.iter().enumerate() {
                let Some(hir_local) = local else { continue };
                let Some(ty) = payload.get(i).copied() else {
                    continue;
                };
                let mir_local = self.new_local(ty, "binding", false);
                self.mark_live(mir_local);
                self.map_local(*hir_local, mir_local);
                let offset = self
                    .types
                    .enum_payload_field_offset(raw_ty, *index as usize, i)
                    .unwrap_or(4);
                self.emit(Statement::Assign {
                    place: Place::local(mir_local),
                    value: Rvalue::EnumPayload {
                        place: place.clone(),
                        enum_ty: raw_ty,
                        variant: *index,
                        index: i as u32,
                        ty,
                        offset,
                    },
                });
            }
        }
        // GL-04f（2027-01-02）：模式命中且绑定已建立后求值守卫；false 走 else（发散）。
        if let Some(guard) = guard {
            if let Some(g) = self.lower_operand(guard) {
                self.terminate(Terminator::SwitchInt {
                    discriminant: g,
                    targets: vec![(1, join)],
                    otherwise: else_bb,
                });
            } else {
                self.terminate(Terminator::Goto { target: join });
            }
        } else {
            self.terminate(Terminator::Goto { target: join });
        }
        self.branch_bases.pop();
        self.switch_to(join);
    }

    fn lower_match(
        &mut self,
        scrutinee: &HirExpr,
        arms: &[l_hir::HirArm],
        result_ty: TyId,
        span: l_frontend::Span,
    ) -> Option<Rvalue> {
        let raw_ty = scrutinee.ty?;
        // B13-R8（R83；GAP-03 A67；FP 收窄；非新 IR/P0 族）：`match` 对象为 Never（`!`，如 `match dive() { _ => 1i64 }`）——
        // Rust 同；此前 HIR 拒 E-TYPE-MISMATCH。语义：被匹配值求值即发散 → `lower_operand` 发 call 后 `Unreachable`，
        // 不降级臂（臂不可达；返回死临时以满足表达式调用方，后续 emit 因 current=None 忽略）。
        if matches!(self.types.data(raw_ty), TyData::Never) {
            let _ = self.lower_operand(scrutinee);
            let tmp = self.new_live_temp(result_ty);
            self.terminate(Terminator::Unreachable);
            return Some(Rvalue::Use(Place::local(tmp)));
        }
        // B5-R10/R11（GAP-03）：引用 scrutinee（`match &e`/`&mut e`/`&&e`…任意层，≤8）→ 逐层 `Deref` 读 tag；
        // 不消费原 enum（`consuming=false`）；Copy 载荷绑定走既有 `EnumPayload` 拷贝（`scrutinee_place.*`）。
        let (enum_ty, ref_scrutinee, ref_layers, ref_all_shared) = {
            let mut t = raw_ty;
            let mut layers: Vec<TyId> = Vec::new();
            let mut all_shared = true;
            while let TyData::Ref { inner, mutable } = self.types.data(t).clone() {
                if mutable {
                    all_shared = false;
                }
                layers.push(inner);
                t = inner;
                if layers.len() >= 8 {
                    break;
                }
            }
            if !layers.is_empty() && matches!(self.types.data(t), TyData::Enum(_)) {
                (t, true, layers, all_shared)
            } else {
                (raw_ty, false, Vec::new(), false)
            }
        };
        // 第 256 轮：非枚举的标量（整数/bool/char）走字面量模式降级。
        if !matches!(self.types.data(enum_ty), TyData::Enum(_)) {
            return self.lower_match_literals(scrutinee, arms, result_ty, span);
        }
        let TyData::Enum(eid) = self.types.data(enum_ty).clone() else {
            return None;
        };
        let variant_count = self.types.enum_def(eid).map(|d| d.variants.len())?;

        let mut scrutinee_place = self.lower_place(scrutinee)?;
        if ref_scrutinee {
            for layer in &ref_layers {
                scrutinee_place
                    .projections
                    .push(Projection::Deref { ty: *layer });
            }
        }
        // R8：读未初始化的 match 被匹配值 → 拒绝。
        if !self.uninit_read_ok(&scrutinee_place, scrutinee.span) {
            return None;
        }

        // tag 的宽度由布局固定为 u32
        let tag_ty = self.u32_ty();
        let tag = self.new_live_temp(tag_ty);
        self.emit(Statement::Assign {
            place: Place::local(tag),
            value: Rvalue::EnumTag {
                place: scrutinee_place.clone(),
                enum_ty,
            },
        });

        // GAP-03 2026-12-20（新一批 R1）：match 的"消费"判定与未绑定 owned 载荷析构。
        // - 任一 arm 绑定 owned 载荷 → 整个 scrutinee 视为被移走（既有语义；现改为全局前置标记）；
        // - scrutinee 是临时值（`tmp`）→ 无作用域末自动 Drop，也必须按消费处理（否则泄漏）；
        // - 消费时：variant arm 里**未绑定**的 owned payload 字段 → 隐藏绑定 `unbound`（作用域末自动 Drop）；
        //   wildcard/兜底 arm（可能落在任意含 owned 变体）→ 整个 scrutinee 移进隐藏局部 `unbound_enum`
        //   （作用域末按 tag 自动 Drop）；这样部分绑定/未命中 arm 不再泄漏，且不双 free。
        // - 非消费（用户局部 scrutinee 且无 owned 绑定）：保持原语义（scrutinee 作用域末照常 Drop）。
        let enum_needs_drop = self.types.data(enum_ty).needs_drop(self.types);
        let arms_bind_owned = arms.iter().any(|arm| {
            let HirArmPat::Variant {
                index, bindings, ..
            } = &arm.pat
            else {
                return false;
            };
            let payload = self
                .types
                .enum_def(eid)
                .and_then(|d| d.variants.get(*index as usize).map(|v| v.fields.clone()))
                .unwrap_or_default();
            bindings.iter().enumerate().any(|(i, b)| {
                b.is_some()
                    && payload
                        .get(i)
                        .map(|t| self.types.data(*t).needs_drop(self.types))
                        .unwrap_or(false)
            })
        });
        let scrutinee_is_temp = self
            .locals
            .get(scrutinee_place.local.0 as usize)
            .map(|l| l.name == "tmp")
            .unwrap_or(false);
        // 引用 scrutinee：只读（不搬载荷/不析构原 enum）；绑定已由 checker 拒 → 一律不消费。
        // 2027-01-02 GL-04f：含守卫且无 owned 绑定时，局部 scrutinee 由 checker 确保不消费；
        // 不再按 `tmp` 名称把同名用户局部误判成临时值。
        let any_guard = arms.iter().any(|a| a.guard.is_some());
        let consuming = !ref_scrutinee
            && enum_needs_drop
            && (arms_bind_owned || (scrutinee_is_temp && !any_guard));
        if consuming {
            self.mark_place_moved(&scrutinee_place);
        }

        let result_local = self.new_live_temp(result_ty);

        // 先给每个分支开块
        let mut arm_blocks = Vec::with_capacity(arms.len());
        for _ in arms {
            arm_blocks.push(self.new_block());
        }
        // 2027-01-02 GL-04f：枚举守卫 v1（checker 限定：被匹配值无需析构、载荷绑定均 Copy/no-drop）。
        // 守卫分支额外分配 body/fallback 块；fallback 在同一 tag 上重派发后续分支。
        let mut body_blocks = Vec::with_capacity(arms.len());
        let mut fallback_blocks: Vec<Option<BlockId>> = Vec::with_capacity(arms.len());
        for (i, arm) in arms.iter().enumerate() {
            if arm.guard.is_some() {
                body_blocks.push(self.new_block());
                fallback_blocks.push(Some(self.new_block()));
            } else {
                body_blocks.push(arm_blocks[i]);
                fallback_blocks.push(None);
            }
        }
        let wildcard_block = self.new_block();
        // 汇合块**必须最后分配**：验证器按块序线性扫描活跃性，
        // 函数末尾的 StorageDead 落在 join 里；若 join 先于 arm 块，
        // 就会排到 arm 里的 StorageLive 之前（E-MIR-DEAD-NOT-LIVE）。
        let join = self.new_block();

        // 分派：按变体下标
        let mut targets = Vec::new();
        let mut otherwise = wildcard_block;
        let mut seen_variants = vec![false; variant_count];
        for (arm, block) in arms.iter().zip(arm_blocks.iter()) {
            match &arm.pat {
                HirArmPat::Variant { index, .. } => {
                    let idx = *index as usize;
                    if let Some(slot) = seen_variants.get_mut(idx) {
                        if *slot {
                            continue;
                        }
                        *slot = true;
                    }
                    targets.push((*index as u64, *block));
                }
                // checker 会把 prelude 模式改写成普通变体模式；这里兜底保证穷尽
                HirArmPat::PreludeVariant { index, .. } => {
                    if *index != u32::MAX {
                        let idx = *index as usize;
                        if let Some(slot) = seen_variants.get_mut(idx) {
                            if *slot {
                                continue;
                            }
                            *slot = true;
                        }
                        targets.push((*index as u64, *block));
                    }
                }
                HirArmPat::Wild => {
                    otherwise = *block;
                    break;
                }
                // 第 256 轮：checker 已拒绝“枚举 match 里的字面量模式”；这里兜底跳过。
                HirArmPat::Lit { .. } => {}
            }
        }

        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(tag)),
            targets,
            otherwise,
        });

        // 守卫失败后的回退分派：只考虑当前分支之后的剩余分支。
        for i in 0..arms.len() {
            let Some(fb) = fallback_blocks[i] else {
                continue;
            };
            self.switch_to(fb);
            let mut t = Vec::new();
            let mut oth = wildcard_block;
            let mut seen = vec![false; variant_count];
            for (arm, block) in arms.iter().zip(arm_blocks.iter()).skip(i + 1) {
                match &arm.pat {
                    HirArmPat::Variant { index, .. } => {
                        let idx = *index as usize;
                        if let Some(slot) = seen.get_mut(idx) {
                            if *slot {
                                continue;
                            }
                            *slot = true;
                        }
                        t.push((*index as u64, *block));
                    }
                    HirArmPat::PreludeVariant { index, .. } => {
                        if *index != u32::MAX {
                            let idx = *index as usize;
                            if let Some(slot) = seen.get_mut(idx) {
                                if *slot {
                                    continue;
                                }
                                *slot = true;
                            }
                            t.push((*index as u64, *block));
                        }
                    }
                    HirArmPat::Wild => {
                        oth = *block;
                        break;
                    }
                    HirArmPat::Lit { .. } => {}
                }
            }
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(tag)),
                targets: t,
                otherwise: oth,
            });
        }

        // 每个分支体
        let mut wildcard_used = false;
        let mut any_falls = false;
        for (i, arm) in arms.iter().enumerate() {
            self.switch_to(arm_blocks[i]);
            // GL-04f：分支体可能是 Block（`if let` 去糖），其中可含 `return`/`break`。与 `lower_if`
            // 一致：把该分支新建的局部（绑定/临时）划到 branch_base 之后，`Return` 的 live 恢复
            // 才不会把它们在全函数范围重新标活（否则落空路径会 StorageDead 未 StorageLive 的局部）。
            self.branch_bases.push(self.locals.len());
            // GAP-03 新批 R9：arm 的 bindings / 隐藏 `unbound` / `unbound_enum` 归 **arm 作用域**——
            // arm 结束（含 join 前）就 Drop + StorageDead，不再拖到函数末（R1 的「pattern binding 留到
            // 函数末」边界）。否则：未执行 arm 的隐藏局部在函数末被当活跃而 Drop（未初始化 garbage/双 free），
            // 且早期 return 的落空路径会漏掉它们；R9 修早期 return 状态后暴露了 R1 的这处潜在 UB。
            // 直接 `=> binding` 的 binding 会在下面 mark_local_moved（move 进 result）→ arm 结束不 Drop。
            // 守卫分支的绑定/守卫临时放外层作用域（checker 保证 Copy/no-drop），守卫失败走 fallback；
            // 守卫成功后只为 body 开 arm 作用域。无守卫分支保持原 arm 作用域语义。
            let mut arm_mark = if arm.guard.is_some() {
                None
            } else {
                Some(self.begin_scope())
            };

            if let HirArmPat::Variant {
                index, bindings, ..
            } = &arm.pat
            {
                let payload = self
                    .types
                    .enum_def(eid)
                    .and_then(|d| d.variants.get(*index as usize).map(|v| v.fields.clone()))
                    .unwrap_or_default();

                for (i, local) in bindings.iter().enumerate() {
                    let Some(hir_local) = local else { continue };
                    let Some(ty) = payload.get(i).copied() else {
                        continue;
                    };
                    // 2027-01-03 GL-11c R12：全共享引用 scrutinee 的 owned 载荷绑定为 `&T`
                    // （checker 同判据登记局部类型；lower 只查询已登记引用类型）。
                    let by_ref = ref_scrutinee
                        && ref_all_shared
                        && !l_hir::check::element_copyable(self.types, ty, 0);
                    let ref_ty = if by_ref {
                        self.types.existing_reference(false, ty)
                    } else {
                        None
                    };
                    let (bind_ty, by_ref) = if by_ref {
                        match ref_ty {
                            Some(rt) => (rt, true),
                            None => {
                                self.diags.push(Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    span,
                                    "引用 `match` 的载荷绑定引用类型未登记（内部错误）",
                                ));
                                continue;
                            }
                        }
                    } else {
                        (ty, false)
                    };
                    let mir_local = self.new_local(bind_ty, "binding", false);
                    // 绑定马上要被赋值 → 必须先 StorageLive，
                    // 否则验证器报 E-MIR-NOT-LIVE（见测试 I-13）。
                    self.mark_live(mir_local);
                    self.map_local(*hir_local, mir_local);

                    if by_ref {
                        // 只取 payload 字段的共享引用：不搬载荷、不标 scrutinee 已移走。
                        let offset = self
                            .types
                            .enum_payload_field_offset(enum_ty, *index as usize, i)
                            .unwrap_or(4);
                        self.emit(Statement::Assign {
                            place: Place::local(mir_local),
                            value: Rvalue::EnumPayloadRef {
                                place: scrutinee_place.clone(),
                                enum_ty,
                                variant: *index,
                                index: i as u32,
                                ty,
                                offset,
                                ret: bind_ty,
                            },
                        });
                        continue;
                    }

                    // GAP-03 主线 R31：绑定 owned 载荷（String/Vec/Box/含堆聚合/令牌）→ 所有权随
                    // binding 移出，scrutinee 不再整体析构（否则 payload 双 free）。保守：整个
                    // scrutinee 标为已移走；同一变体里没绑定的 owned 字段会泄漏（多 owned 字段
                    // 变体边界，后续轮细化）；`_` 不绑定 → 不移动，scrutinee 照常 drop。
                    if self.types.data(ty).needs_drop(self.types) {
                        self.mark_place_moved(&scrutinee_place);
                    }

                    // payload 字段偏移统一问布局层（多字段变体不能都读同一个 offset）
                    let offset = self
                        .types
                        .enum_payload_field_offset(enum_ty, *index as usize, i)
                        .unwrap_or(4);

                    self.emit(Statement::Assign {
                        place: Place::local(mir_local),
                        value: Rvalue::EnumPayload {
                            place: scrutinee_place.clone(),
                            enum_ty,
                            variant: *index,
                            index: i as u32,
                            ty,
                            offset,
                        },
                    });
                }
                // GAP-03 2026-12-20：消费时，本变体未绑定的 owned payload 字段移进隐藏局部
                // （`unbound`；R9 起随 **arm 作用域**结束 Drop）→ 修部分绑定泄漏。
                if consuming {
                    for (i, ty) in payload.iter().enumerate() {
                        let bound = bindings.get(i).map(|b| b.is_some()).unwrap_or(false);
                        if bound || !self.types.data(*ty).needs_drop(self.types) {
                            continue;
                        }
                        let hidden = self.new_local(*ty, "unbound", false);
                        self.mark_live(hidden);
                        let offset = self
                            .types
                            .enum_payload_field_offset(enum_ty, *index as usize, i)
                            .unwrap_or(4);
                        self.emit(Statement::Assign {
                            place: Place::local(hidden),
                            value: Rvalue::EnumPayload {
                                place: scrutinee_place.clone(),
                                enum_ty,
                                variant: *index,
                                index: i as u32,
                                ty: *ty,
                                offset,
                            },
                        });
                    }
                }
            } else {
                if arm.guard.is_none() {
                    wildcard_used = true;
                }
                // GAP-03 2026-12-20：消费时 wildcard/兜底 arm 可能落在任意含 owned 载荷的变体；
                // 把整个 scrutinee 移进隐藏局部（`unbound_enum`；R9 起随 **arm 作用域**结束按 tag Drop）。
                if consuming {
                    let hidden = self.new_local(enum_ty, "unbound_enum", false);
                    self.mark_live(hidden);
                    self.emit(Statement::Assign {
                        place: Place::local(hidden),
                        value: Rvalue::Use(scrutinee_place.clone()),
                    });
                }
            }

            if let Some(guard) = &arm.guard {
                if let Some(g) = self.lower_operand(guard) {
                    self.terminate(Terminator::SwitchInt {
                        discriminant: g,
                        targets: vec![(1, body_blocks[i])],
                        otherwise: fallback_blocks[i].unwrap_or(wildcard_block),
                    });
                    self.switch_to(body_blocks[i]);
                }
                arm_mark = Some(self.begin_scope());
            }

            // v1：arm body 直接是 binding 时，binding 被 move 进 result，
            // 不能在 arm 结束时 Drop（否则 result 悬垂/双重释放）。
            if let HirExprKind::Local(hl) = &arm.body.kind {
                if let Some(Some(m)) = self.local_map.get(hl.0 as usize) {
                    self.mark_local_moved(m.0);
                }
            }
            if let Some(rv) = self.lower_expr(&arm.body) {
                self.emit(Statement::Assign {
                    place: Place::local(result_local),
                    value: rv,
                });
            }
            self.end_scope(arm_mark.unwrap());
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: join });
                any_falls = true;
            }
            self.branch_bases.pop();
        }

        // 没有 `_` 分支时，otherwise 指向一个 unreachable 块
        if !wildcard_used {
            self.switch_to(wildcard_block);
            self.terminate(Terminator::Unreachable);
        }

        self.switch_to(join);
        if !any_falls {
            self.current_dead = true;
        }
        let _ = span;
        Some(Rvalue::Use(Place::local(result_local)))
    }

    /// 第 256 轮：标量（整数/`bool`/`char`）字面量模式 `match` 降级——
    /// 先把 scrutinee 求值一次进临时，再用 `SwitchInt` 按字面量位模式分派，`_` 进 otherwise。
    /// 穷尽性/类型/范围由 checker 保证（字面量模式必须带 `_`）。
    fn lower_match_literals(
        &mut self,
        scrutinee: &HirExpr,
        arms: &[l_hir::HirArm],
        result_ty: TyId,
        span: l_frontend::Span,
    ) -> Option<Rvalue> {
        let raw_ty = scrutinee.ty?;
        // B5-R10/R11（GAP-03）：`match &x`/`&mut x`/`&&x`（标量引用，任意层 ≤8）→ 逐层 `Deref` 读值（Copy）。
        let (scrutinee_ty, ref_scrutinee, ref_layers) = {
            let mut t = raw_ty;
            let mut layers: Vec<TyId> = Vec::new();
            while let TyData::Ref { inner, .. } = self.types.data(t).clone() {
                layers.push(inner);
                t = inner;
                if layers.len() >= 8 {
                    break;
                }
            }
            let ok = !layers.is_empty()
                && (self.types.is_integer(t)
                    || matches!(self.types.data(t), TyData::Bool | TyData::Char));
            if ok {
                (t, true, layers)
            } else {
                (raw_ty, false, Vec::new())
            }
        };
        let operand = if ref_scrutinee {
            let mut place = self.lower_place(scrutinee)?;
            for layer in &ref_layers {
                place.projections.push(Projection::Deref { ty: *layer });
            }
            Operand::Copy(place)
        } else {
            self.lower_operand(scrutinee)?
        };
        let discr = self.new_live_temp(scrutinee_ty);
        self.emit(Statement::Assign {
            place: Place::local(discr),
            value: rvalue_of_operand(operand),
        });

        let result_local = self.new_live_temp(result_ty);

        let mut arm_blocks = Vec::with_capacity(arms.len());
        for _ in arms {
            arm_blocks.push(self.new_block());
        }
        // 2027-01-02 GL-04f：标量 `match` 守卫 v1——守卫分支额外分配 body/fallback 块。
        // 守卫只允许字面量/`_`（checker 已保证无绑定/无 owned 载荷），fallback 在同一个
        // 判别值临时上重派发后续分支（首个匹配优先；首个 `_` 作兜底）。
        let mut body_blocks = Vec::with_capacity(arms.len());
        let mut fallback_blocks: Vec<Option<BlockId>> = Vec::with_capacity(arms.len());
        for (i, arm) in arms.iter().enumerate() {
            if arm.guard.is_some() {
                body_blocks.push(self.new_block());
                fallback_blocks.push(Some(self.new_block()));
            } else {
                body_blocks.push(arm_blocks[i]);
                fallback_blocks.push(None);
            }
        }
        let wildcard_block = self.new_block();
        // 汇合块最后分配（同枚举 match：保证活跃性扫描顺序）。
        let join = self.new_block();

        let mut targets = Vec::new();
        let mut otherwise = wildcard_block;
        let mut seen_values: Vec<u64> = Vec::new();
        for (arm, block) in arms.iter().zip(arm_blocks.iter()) {
            match &arm.pat {
                HirArmPat::Lit { value, .. } => {
                    if !seen_values.contains(value) {
                        seen_values.push(*value);
                        targets.push((*value, *block));
                    }
                }
                HirArmPat::Wild => {
                    otherwise = *block;
                    break;
                }
                _ => {}
            }
        }
        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(discr)),
            targets,
            otherwise,
        });

        // 守卫失败后的回退分派：只考虑当前分支之后的剩余分支。
        for i in 0..arms.len() {
            let Some(fb) = fallback_blocks[i] else {
                continue;
            };
            self.switch_to(fb);
            let mut t = Vec::new();
            let mut oth = wildcard_block;
            let mut seen: Vec<u64> = Vec::new();
            for (arm, block) in arms.iter().zip(arm_blocks.iter()).skip(i + 1) {
                match &arm.pat {
                    HirArmPat::Lit { value, .. } => {
                        if !seen.contains(value) {
                            seen.push(*value);
                            t.push((*value, *block));
                        }
                    }
                    HirArmPat::Wild => {
                        oth = *block;
                        break;
                    }
                    _ => {}
                }
            }
            self.terminate(Terminator::SwitchInt {
                discriminant: Operand::Copy(Place::local(discr)),
                targets: t,
                otherwise: oth,
            });
        }

        let mut wildcard_used = false;
        let mut any_falls = false;
        for (i, arm) in arms.iter().enumerate() {
            self.switch_to(arm_blocks[i]);
            // GL-04f：同上——分支体可为 Block（`if let` 去糖），含 `return` 时按分支恢复 live。
            self.branch_bases.push(self.locals.len());
            if matches!(arm.pat, HirArmPat::Wild) && arm.guard.is_none() {
                wildcard_used = true;
            }
            if let Some(guard) = &arm.guard {
                if let Some(g) = self.lower_operand(guard) {
                    self.terminate(Terminator::SwitchInt {
                        discriminant: g,
                        targets: vec![(1, body_blocks[i])],
                        otherwise: fallback_blocks[i].unwrap_or(wildcard_block),
                    });
                    self.switch_to(body_blocks[i]);
                }
            }
            let arm_mark = self.begin_scope();
            let _ = &arm.pat;
            if let Some(rv) = self.lower_expr(&arm.body) {
                self.emit(Statement::Assign {
                    place: Place::local(result_local),
                    value: rv,
                });
            }
            self.end_scope(arm_mark);
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: join });
                any_falls = true;
            }
            self.branch_bases.pop();
        }

        if !wildcard_used {
            self.switch_to(wildcard_block);
            self.terminate(Terminator::Unreachable);
        }

        // 所有分支都发散（return/break/continue）→ join 无前驱，当前路径也不可达；
        // 仍切到 join 保留既有作用域清理形状，但标 current_dead 让后续语句不再创建局部
        // （否则其 StorageLive 只在不可达块，被 DCE 删除后仍会在可达退出路径 StorageDead）。
        self.switch_to(join);
        if !any_falls {
            self.current_dead = true;
        }
        let _ = span;
        Some(Rvalue::Use(Place::local(result_local)))
    }

    /// `&&` / `||` 的短路降级（P0-11）。
    ///
    /// ```text
    /// r = lhs
    /// if r      (And)  → 求 rhs 写回 r；否则跳过
    /// if !r     (Or)   → 求 rhs 写回 r；否则跳过
    /// merge:
    /// ```
    ///
    /// 关键：**rhs 只在需要时求值**——这正是短路与位运算的区别，也是 P0。
    fn lower_short_circuit(
        &mut self,
        op: l_frontend::ast::BinOp,
        lhs: Operand,
        rhs: &HirExpr,
    ) -> Option<Rvalue> {
        use l_frontend::ast::BinOp as B;
        let result = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(result),
            value: rvalue_of_operand(lhs.clone()),
        });

        let skip = self.new_block();
        let merge = self.new_block();

        // 短路条件：`&&` 看"左为真"，`||` 看"左为假"
        let cond = if matches!(op, B::And) {
            Operand::Copy(Place::local(result))
        } else {
            let neg = self.new_live_temp(self.bool_ty);
            self.emit(Statement::Assign {
                place: Place::local(neg),
                value: Rvalue::Unary {
                    op: crate::mir::UnOp::Not,
                    operand: Operand::Copy(Place::local(result)),
                    ty: self.bool_ty,
                },
            });
            Operand::Copy(Place::local(neg))
        };
        self.branch_on(cond, skip);

        // 需要求值的一侧
        let rhs_op = self.lower_operand(rhs)?;
        self.emit(Statement::Assign {
            place: Place::local(result),
            value: rvalue_of_operand(rhs_op),
        });
        self.terminate(Terminator::Goto { target: merge });

        self.switch_to(skip);
        self.terminate(Terminator::Goto { target: merge });

        self.switch_to(merge);
        Some(Rvalue::Use(Place::local(result)))
    }
    /// 生成 `index < len` 的检查（越界 → trap 块 → `#[panic_handler]`）。
    ///
    /// 顺序要紧：先降下标、再比较、再走 trap，所以在 `lower_place(base)` **之前**
    /// 调它——下标的求值本来就在取地址之前（语义上 `a[f()]` 先算 `f()`）。
    /// 把数组下标表达式**只求值一次**（`a[next()]` 的 `next()` 只能调一次），
    /// 返回 `(局部, 类型)` 供边界检查与 `Projection::Index` 共用。
    ///
    /// 第 161 轮：以前边界检查（`check_array_bounds` 里 `lower_operand(index)`）与
    /// `lower_place(index)` 各降级一次下标，带副作用的 `a[next()] += 1` 会调两次
    /// （`compound_assignment_evaluates_the_place_once` 抓到）。现在先求值一次到局部，
    /// 检查与取地址都用这个局部。
    fn lower_array_index(&mut self, index: &HirExpr) -> Option<(l_hir::LocalId, TyId)> {
        let op = self.lower_operand(index)?;
        let ty = self.operand_ty(&op)?;
        let local = match op {
            Operand::Copy(Place { local, projections })
            | Operand::Move(Place { local, projections })
                if projections.is_empty() =>
            {
                local
            }
            other => {
                let rv = match other {
                    Operand::Copy(p) | Operand::Move(p) => Rvalue::Use(p),
                    Operand::Constant(c) => Rvalue::Const(c),
                };
                let tmp = self.new_live_temp(ty);
                self.emit(Statement::Assign {
                    place: Place::local(tmp),
                    value: rv,
                });
                tmp
            }
        };
        Some((local, ty))
    }

    /// 对**已求值一次**的下标局部插运行期边界检查：`index < len`，否则 panic。
    fn check_array_bounds_local(&mut self, idx: l_hir::LocalId, idx_ty: TyId, len: u64) {
        let len_ty = self.new_live_temp(idx_ty);
        self.emit(Statement::Assign {
            place: Place::local(len_ty),
            value: Rvalue::Const(ConstValue::Int {
                value: len,
                ty: idx_ty,
            }),
        });
        // 好条件：`index < len`
        let ok = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(ok),
            value: Rvalue::Binary {
                op: BinOp::Lt,
                lhs: Operand::Copy(Place::local(idx)),
                rhs: Operand::Copy(Place::local(len_ty)),
                ty: self.bool_ty,
            },
        });
        let trap = self.trap_block();
        self.branch_on(Operand::Copy(Place::local(ok)), trap);
    }
    /// 生成 `value != 0` 的检查。
    fn check_nonzero(&mut self, value: &Operand, ty: TyId) {
        let zero = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(zero),
            value: Rvalue::Const(ConstValue::Int { value: 0, ty }),
        });
        let ne = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(ne),
            value: Rvalue::Binary {
                op: BinOp::Ne,
                lhs: value.clone(),
                rhs: Operand::Copy(Place::local(zero)),
                ty: self.bool_ty,
            },
        });
        let trap = self.trap_block();
        self.branch_on(Operand::Copy(Place::local(ne)), trap);
    }

    /// 23 章 R-09：原子指针必须按原子宽度对齐（`align = bits/8`；`*mut AtomicU64` → 8）。
    ///
    /// 未对齐的原子访问在 LLVM/硬件层是 UB（或静默错值）——这里在运行期检查，
    /// 不对齐 → `trap` 块（panic handler），把 UB 换成**有定义失败**。
    /// 直接传静态全局（`static mut A: AtomicU64`）的地址时由编译器保证对齐，可跳过（调用方判定）。
    fn check_atomic_alignment(&mut self, ptr: &Operand, bits: u16) {
        let Some(ptr_ty) = self.operand_ty(ptr) else {
            return;
        };
        let mask_val = (bits as u64 / 8) - 1;
        let addr = self.new_live_temp(self.usize_ty);
        self.emit(Statement::Assign {
            place: Place::local(addr),
            value: Rvalue::Cast {
                operand: ptr.clone(),
                ty: self.usize_ty,
                from: ptr_ty,
            },
        });
        let mask = self.new_live_temp(self.usize_ty);
        self.emit(Statement::Assign {
            place: Place::local(mask),
            value: Rvalue::Const(ConstValue::Int {
                value: mask_val,
                ty: self.usize_ty,
            }),
        });
        let rem = self.new_live_temp(self.usize_ty);
        self.emit(Statement::Assign {
            place: Place::local(rem),
            value: Rvalue::Binary {
                op: BinOp::BitAnd,
                lhs: Operand::Copy(Place::local(addr)),
                rhs: Operand::Copy(Place::local(mask)),
                ty: self.usize_ty,
            },
        });
        let zero = self.new_live_temp(self.usize_ty);
        self.emit(Statement::Assign {
            place: Place::local(zero),
            value: Rvalue::Const(ConstValue::Int {
                value: 0,
                ty: self.usize_ty,
            }),
        });
        let ok = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(ok),
            value: Rvalue::Binary {
                op: BinOp::Eq,
                lhs: Operand::Copy(Place::local(rem)),
                rhs: Operand::Copy(Place::local(zero)),
                ty: self.bool_ty,
            },
        });
        let trap = self.trap_block();
        self.branch_on(Operand::Copy(Place::local(ok)), trap);
    }

    /// `f as iN` 的失败语义（docs/l0/01-failure-model.md）：NaN / 越界 → **panic**。
    ///
    /// 裸 `fptosi` 对这两种输入是 **UB**，所以这里显式检查，把 UB 换成可预期的失败。
    /// 区间用 `[lo, hi)`：`2^31`/`2^32`/`2^63`/`2^64` 在 f64 里都能精确表示。
    fn check_float_to_int(&mut self, value: &Operand, to: TyId) {
        let (signed, bits) = match self.types.data(to) {
            l_types::TyData::Int { signed, bits } => (*signed, *bits),
            _ => return,
        };
        let float_ty = match self.operand_ty(value) {
            Some(t) if self.types.is_float(t) => t,
            _ => return,
        };
        let half = 2f64.powi(bits as i32 - 1);
        let (lo, hi) = if signed {
            (-half, half)
        } else {
            (0.0, half * 2.0)
        };

        let trap = self.trap_block();

        // 1) 不能是 NaN：`x == x` 必须为真
        let not_nan = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(not_nan),
            value: Rvalue::Binary {
                op: BinOp::Eq,
                lhs: value.clone(),
                rhs: value.clone(),
                ty: self.bool_ty,
            },
        });
        self.branch_on(Operand::Copy(Place::local(not_nan)), trap);

        // 2) `x >= lo`
        let c_lo = self.new_live_temp(float_ty);
        self.emit(Statement::Assign {
            place: Place::local(c_lo),
            value: Rvalue::Const(ConstValue::Float {
                value: lo,
                ty: float_ty,
            }),
        });
        let ge_lo = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(ge_lo),
            value: Rvalue::Binary {
                op: BinOp::Ge,
                lhs: value.clone(),
                rhs: Operand::Copy(Place::local(c_lo)),
                ty: self.bool_ty,
            },
        });
        self.branch_on(Operand::Copy(Place::local(ge_lo)), trap);

        // 3) `x < hi`
        let c_hi = self.new_live_temp(float_ty);
        self.emit(Statement::Assign {
            place: Place::local(c_hi),
            value: Rvalue::Const(ConstValue::Float {
                value: hi,
                ty: float_ty,
            }),
        });
        let lt_hi = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(lt_hi),
            value: Rvalue::Binary {
                op: BinOp::Lt,
                lhs: value.clone(),
                rhs: Operand::Copy(Place::local(c_hi)),
                ty: self.bool_ty,
            },
        });
        self.branch_on(Operand::Copy(Place::local(lt_hi)), trap);
    }

    /// 2027-01-01 GL-04f（GAP-33 F4 / OQ-13-07）：`整数 as char` 的合法标量值守卫。
    ///
    /// `char` 必须是 Unicode 标量值：`0..=0x10FFFF` 且不在代理区 `0xD800..=0xDFFF`。
    /// 负值/越界/代理区在运行期 **panic**（与 `f as iN` 的失败语义一致）；常量路径由
    /// `eval_const_cast` 编译期拒绝。窄类型按取值范围省去不可能触发的检查：
    /// `u8`/`u16` 恒合法，`i8`/`i16` 只需非负（上界均小于 `0xD800`）。
    fn check_int_to_char(&mut self, value: &Operand, from: TyId) {
        let (signed, bits) = match self.types.data(from) {
            l_types::TyData::Int { signed, bits } => (*signed, *bits),
            _ => return,
        };
        let trap = self.trap_block();
        if signed {
            self.guard_int_char_cmp(value, from, BinOp::Ge, 0, trap);
        }
        if bits >= 32 {
            self.guard_int_char_cmp(value, from, BinOp::Le, 0x10FFFF, trap);
            // `value < 0xD800 || value > 0xDFFF`（前面已保证在 0..=0x10FFFF 内）。
            let lt_d800 = self.int_char_cmp(value, from, BinOp::Lt, 0xD800);
            let gt_dfff = self.int_char_cmp(value, from, BinOp::Gt, 0xDFFF);
            let ok = self.new_live_temp(self.bool_ty);
            self.emit(Statement::Assign {
                place: Place::local(ok),
                value: Rvalue::Binary {
                    op: BinOp::BitOr,
                    lhs: Operand::Copy(Place::local(lt_d800)),
                    rhs: Operand::Copy(Place::local(gt_dfff)),
                    ty: self.bool_ty,
                },
            });
            self.branch_on(Operand::Copy(Place::local(ok)), trap);
        }
    }

    /// `value <op> rhs`（`from` 位宽的整数常量）→ bool 临时；供 `check_int_to_char` 使用。
    fn int_char_cmp(&mut self, value: &Operand, from: TyId, op: BinOp, rhs: u64) -> LocalId {
        let c = self.new_live_temp(from);
        self.emit(Statement::Assign {
            place: Place::local(c),
            value: Rvalue::Const(ConstValue::Int {
                value: rhs,
                ty: from,
            }),
        });
        let r = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(r),
            value: Rvalue::Binary {
                op,
                lhs: value.clone(),
                rhs: Operand::Copy(Place::local(c)),
                ty: self.bool_ty,
            },
        });
        r
    }

    fn guard_int_char_cmp(
        &mut self,
        value: &Operand,
        from: TyId,
        op: BinOp,
        rhs: u64,
        trap: BlockId,
    ) {
        let ok = self.int_char_cmp(value, from, op, rhs);
        self.branch_on(Operand::Copy(Place::local(ok)), trap);
    }

    fn lower_checked_arith(
        &mut self,
        op: l_frontend::ast::BinOp,
        l: Operand,
        r: Operand,
        ty: TyId,
    ) -> Option<Rvalue> {
        use l_frontend::ast::BinOp as B;
        let t = self.new_live_temp(ty);
        let unchecked = self.unchecked_depth > 0 && matches!(op, B::Add | B::Sub | B::Mul);
        self.emit(Statement::Assign {
            place: Place::local(t),
            value: if unchecked {
                Rvalue::BinaryUnchecked {
                    op: lower_binop(op),
                    lhs: l.clone(),
                    rhs: r.clone(),
                    ty,
                }
            } else {
                Rvalue::Binary {
                    op: lower_binop(op),
                    lhs: l.clone(),
                    rhs: r.clone(),
                    ty,
                }
            },
        });
        // `unchecked`：不生成任何溢出检查，并让 LLVM 假设不溢出（nsw/nuw）。
        if unchecked {
            return Some(Rvalue::Use(Place::local(t)));
        }
        // `--overflow-checks=off`：回绕语义（像 C），不再生成 panic 分支。
        // **注意**：这是显式放弃失败模型，默认关着。
        if !self.overflow_checks {
            return Some(Rvalue::Use(Place::local(t)));
        }
        // B3-R18（GAP-25 P0）：`+`/`-`/`*` 统一用 LLVM `*.with.overflow` 溢出位（`Rvalue::OverflowFlag`；
        // emit.rs 按 `op` 选 `llvm.{s,u}{add,sub,mul}.with.overflow`，有符号/无符号由 `ty` 的 signedness 决定）。
        // 旧 `+`/`-` 位技巧要 6 个临时 + 7 条 MIR 语句（xor×2/and/const/lt/not/switch），readall 40k 的
        // `sum += v_i` RHS 186ms 里约 170ms 在这；R18 后 = 结果 `Binary` + `OverflowFlag` + `Not` + `switch`。
        //
        // B4-R1（GAP-25 P0）：**复用同一个 bool 临时放 `Not` 结果**（旧：`flag` + `ok` 两个临时、`ok = not flag`
        // 再 `switch ok`；现在：`flag = OverflowFlag` → `flag = not flag` → `switch flag`）——每处加减乘省
        // 1 个局部（`new_local` + `StorageLive` + `StorageDead`）；readall 40k 省 40k 局部 / 80k 语句。
        // 语义不变：flag 先为溢出位、再取反 = 旧 `ok`；`switch flag` 真→继续、假→共享 trap 块。
        // 溢出仍走同一个共享 trap 块（`branch_on`），`--overflow-checks=off`/`unchecked` 早在前面返回。
        let flag = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(flag),
            value: Rvalue::OverflowFlag {
                op: lower_binop(op),
                lhs: l,
                rhs: r,
                ty,
            },
        });
        self.emit(Statement::Assign {
            place: Place::local(flag),
            value: Rvalue::Unary {
                op: crate::mir::UnOp::Not,
                operand: Operand::Copy(Place::local(flag)),
                ty: self.bool_ty,
            },
        });
        let trap = self.trap_block();
        self.branch_on(Operand::Copy(Place::local(flag)), trap);
        Some(Rvalue::Use(Place::local(t)))
    }

    /// 生成 `!(b == -1 && a == MIN)` 的检查（仅对有符号类型）。
    ///
    /// `MIN / -1` 与 `MIN % -1` 在 LLVM 里都是 UB——商溢出，余数无定义。
    fn check_min_div(&mut self, lhs: &Operand, rhs: &Operand, ty: TyId) {
        let Some(true) = self.types.signedness(ty) else {
            return;
        };
        let bits = match self.types.data(ty) {
            l_types::TyData::Int { bits, .. } => *bits,
            _ => return,
        };

        // 常量 -1 与 MIN（补码）
        let neg1 = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(neg1),
            value: Rvalue::Const(ConstValue::Int {
                value: u64::MAX,
                ty,
            }),
        });
        let min = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(min),
            value: Rvalue::Const(ConstValue::Int {
                value: 1u64 << (bits - 1),
                ty,
            }),
        });

        let rhs_is_m1 = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(rhs_is_m1),
            value: Rvalue::Binary {
                op: BinOp::Eq,
                lhs: rhs.clone(),
                rhs: Operand::Copy(Place::local(neg1)),
                ty: self.bool_ty,
            },
        });
        let lhs_is_min = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(lhs_is_min),
            value: Rvalue::Binary {
                op: BinOp::Eq,
                lhs: lhs.clone(),
                rhs: Operand::Copy(Place::local(min)),
                ty: self.bool_ty,
            },
        });
        let both = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(both),
            value: Rvalue::Binary {
                op: BinOp::BitAnd,
                lhs: Operand::Copy(Place::local(rhs_is_m1)),
                rhs: Operand::Copy(Place::local(lhs_is_min)),
                ty: self.bool_ty,
            },
        });
        let ok = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(ok),
            value: Rvalue::Unary {
                op: crate::mir::UnOp::Not,
                operand: Operand::Copy(Place::local(both)),
                ty: self.bool_ty,
            },
        });
        let trap = self.trap_block();
        self.branch_on(Operand::Copy(Place::local(ok)), trap);
    }

    /// 生成 `amount < 位宽` 的检查。
    fn check_shift_range(&mut self, amount: &Operand, ty: TyId) {
        if !self.overflow_checks {
            return;
        }
        let bits = match self.types.data(ty) {
            l_types::TyData::Int { bits, .. } => *bits as u64,
            _ => return,
        };
        // GAP-01：负移位量在 LLVM 是 poison（`shl` 只定义 0 <= amount < bits）。
        // 原检查只有有符号 `amount < bits`，`-1 < 64` 为真 → 直接 UB。
        // 先查 `amount >= 0`：有符号负值 trap；无符号类型该比较恒真。
        let zero = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(zero),
            value: Rvalue::Const(ConstValue::Int { value: 0, ty }),
        });
        let nonneg = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(nonneg),
            value: Rvalue::Binary {
                op: BinOp::Ge,
                lhs: amount.clone(),
                rhs: Operand::Copy(Place::local(zero)),
                ty: self.bool_ty,
            },
        });
        let trap = self.trap_block();
        self.branch_on(Operand::Copy(Place::local(nonneg)), trap);

        let width = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(width),
            value: Rvalue::Const(ConstValue::Int { value: bits, ty }),
        });
        let ok = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(ok),
            value: Rvalue::Binary {
                op: BinOp::Lt,
                lhs: amount.clone(),
                rhs: Operand::Copy(Place::local(width)),
                ty: self.bool_ty,
            },
        });
        let trap = self.trap_block();
        self.branch_on(Operand::Copy(Place::local(ok)), trap);
    }

    fn lower_operand(&mut self, expr: &HirExpr) -> Option<Operand> {
        // **字面量直接做常量操作数，不物化成局部**（L7c，见 docs/l7/release-design.md §2.13d）。
        //
        // 以前每个 `120000000` 都会分配一个局部、写一遍、再读回来——
        // 循环头里就变成 `store 常量 / load / icmp`，让 LLVM 的代价模型
        // 把向量化宽度从 4 降到 2（实测 `call_heavy` 慢 70%）。
        if matches!(
            expr.kind,
            HirExprKind::Int { .. } | HirExprKind::Char(_) | HirExprKind::Bool(_)
        ) {
            if let Some(ty) = expr.ty {
                if let HirExprKind::Int { value, .. } = &expr.kind {
                    return Some(Operand::Constant(ConstValue::Int { value: *value, ty }));
                }
                if let HirExprKind::Bool(b) = &expr.kind {
                    return Some(Operand::Constant(ConstValue::Bool(*b)));
                }
                if let HirExprKind::Char(c) = &expr.kind {
                    return Some(Operand::Constant(ConstValue::Char(*c)));
                }
            }
        }
        if let Some(place) = self.try_place(expr) {
            // R8：读未初始化局部（操作数/实参/条件/返回等）→ E-UNINIT-USE。
            if !self.uninit_read_ok(&place, expr.span) {
                return None;
            }
            return Some(Operand::Copy(place));
        }
        let rv = self.lower_expr(expr)?;
        // check 期用 `?` 提前返回时不会写回 `expr.ty`（嵌套表达式常见），
        // 这里退一步从降级结果推类型，避免整条 `let` 被静默丢弃（见测试 I-16）。
        let ty = expr.ty.or_else(|| self.rvalue_ty(&rv))?;
        let tmp = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(tmp),
            value: rv,
        });
        Some(Operand::Copy(Place::local(tmp)))
    }

    /// asm 操作数：必须能落到一个**地点/临时**上。
    ///
    /// 字面量（`in(reg) 0u8`）故意拒绝：`$0` 若被丢掉，汇编会引用不存在的操作数
    /// 而默默错位。要传常量请先 `let` 到局部变量（契约见测试
    /// `asm_operand_that_cannot_lower_is_reported`）。
    fn asm_arg(&mut self, e: &HirExpr) -> Option<Operand> {
        // 字面量直接当寄存器操作数一律拒绝：`lower_operand` 会把它物化成临时变量，
        // 看起来"能用"，但模板里的 `$0` 立刻变成间接引用，容易写错。
        // 保持既有契约：先 `let` 到局部变量（测试 asm_operand_that_cannot_lower_is_reported）。
        if matches!(
            e.kind,
            HirExprKind::Int { .. } | HirExprKind::Char(_) | HirExprKind::Bool(_)
        ) {
            return None;
        }
        let op = self.lower_operand(e)?;
        if matches!(op, Operand::Constant(_)) {
            return None;
        }
        Some(op)
    }

    /// 从降级结果推类型（`expr.ty` 缺失时的兜底）。
    fn rvalue_ty(&self, rv: &Rvalue) -> Option<TyId> {
        match rv {
            Rvalue::Use(p) => self.place_ty(p),
            Rvalue::Const(c) => self.const_ty(c),
            Rvalue::Binary { ty, .. }
            | Rvalue::BinaryUnchecked { ty, .. }
            | Rvalue::Unary { ty, .. }
            | Rvalue::Cast { ty, .. } => Some(*ty),
            Rvalue::PtrOffset { base, .. } => self.operand_ty(base),
            Rvalue::Aggregate { ty, .. } => Some(*ty),
            Rvalue::AtomicLoad { ty, .. } => Some(*ty),
            Rvalue::AtomicStore { ret, .. } => Some(*ret),
            Rvalue::AtomicRmw { ty, .. } => Some(*ty),
            Rvalue::AtomicCmpxchg { ty, .. } => Some(*ty),
            Rvalue::Alloc { ret, .. } => Some(*ret),
            Rvalue::AllocZeroed { ret, .. } => Some(*ret),
            Rvalue::StringWithCapacity { ret, .. } => Some(*ret),
            Rvalue::Free { ret, .. } => Some(*ret),
            Rvalue::Call { ret, .. } => Some(*ret),
            Rvalue::EnumPayload { ty, .. } => Some(*ty),
            _ => None,
        }
    }

    /// 操作数的类型：常量看自身，地点看 base 局部/最后一个投影。
    fn operand_ty(&self, op: &Operand) -> Option<TyId> {
        match op {
            Operand::Constant(c) => self.const_ty(c),
            Operand::Copy(p) | Operand::Move(p) => self.place_ty(p),
        }
    }

    fn const_ty(&self, c: &ConstValue) -> Option<TyId> {
        match c {
            ConstValue::Int { ty, .. } => Some(*ty),
            ConstValue::Bool(_) => Some(self.bool_ty),
            _ => None,
        }
    }

    fn place_ty(&self, p: &Place) -> Option<TyId> {
        match p.projections.last() {
            Some(Projection::Field { ty, .. }) => Some(*ty),
            Some(Projection::Index { elem, .. }) => Some(*elem),
            Some(Projection::Deref { ty }) => Some(*ty),
            None => self.locals.get(p.local.0 as usize).map(|l| l.ty),
        }
    }

    // ---------------- OQ-U-05：位域（读写掩码/RMW/构造打包；复用既有 MIR 字节投影 + 位运算） ----------------

    /// 位域访问的**存储单元地点**：基表达式只求值一次（`try_place` 完成下标/边界检查），
    /// 自动解引用 `&`/`&mut`/`Box` 链，最后加存储单元字节投影（offset = `pos.unit_offset`，ty = 基类型）。
    fn bitfield_unit_place(
        &mut self,
        base: &HirExpr,
        struct_ty: TyId,
        name: &str,
        unit_ty: TyId,
        pos: l_types::BitFieldPos,
    ) -> Option<Place> {
        let base_ty = base.ty?;
        let mut place = self.try_place(base)?;
        let mut t = base_ty;
        let mut depth = 0;
        while let l_types::TyData::Ref { inner, .. } | l_types::TyData::Box(inner) =
            *self.types.data(t)
        {
            place.projections.push(Projection::Deref { ty: inner });
            t = inner;
            depth += 1;
            if depth > 8 {
                return None;
            }
        }
        if t != struct_ty {
            return None;
        }
        place.projections.push(Projection::Field {
            name: name.to_string(),
            ty: unit_ty,
            offset: pos.unit_offset,
        });
        Some(place)
    }

    /// 读位域（LSB 位序）：`(U >> off) & mask`（无符号扩展；基类型宽度内运算）。返回结果局部。
    fn bitfield_read_local(
        &mut self,
        unit_place: Place,
        unit_ty: TyId,
        pos: l_types::BitFieldPos,
    ) -> LocalId {
        let raw = self.new_live_temp(unit_ty);
        self.emit(Statement::Assign {
            place: Place::local(raw),
            value: Rvalue::Use(unit_place),
        });
        let mut cur = raw;
        // 先右移（把字段移到 LSB），再掩码——顺序反了会把低位兄弟字段混进来。
        if pos.bit_offset > 0 {
            let shifted = self.new_live_temp(unit_ty);
            self.emit(Statement::Assign {
                place: Place::local(shifted),
                value: Rvalue::Binary {
                    op: BinOp::Shr,
                    lhs: Operand::Copy(Place::local(cur)),
                    rhs: Operand::Constant(ConstValue::Int {
                        value: u64::from(pos.bit_offset),
                        ty: unit_ty,
                    }),
                    ty: unit_ty,
                },
            });
            cur = shifted;
        }
        if pos.width < pos.unit_bits {
            let masked = self.new_live_temp(unit_ty);
            self.emit(Statement::Assign {
                place: Place::local(masked),
                value: Rvalue::Binary {
                    op: BinOp::BitAnd,
                    lhs: Operand::Copy(Place::local(cur)),
                    rhs: Operand::Constant(ConstValue::Int {
                        value: bitfield_mask(pos.width),
                        ty: unit_ty,
                    }),
                    ty: unit_ty,
                },
            });
            cur = masked;
        }
        cur
    }

    /// 写位域（RMW）：`U = (U & !(mask << off)) | ((v & mask) << off)`；保留同单元其他位域。
    /// `value` 为已求好的基类型操作数；`unit_place` 的基/下标只求值一次。
    fn bitfield_store(
        &mut self,
        unit_place: Place,
        unit_ty: TyId,
        pos: l_types::BitFieldPos,
        value: Operand,
    ) {
        let unit_mask = bitfield_mask(pos.unit_bits);
        let field_mask = bitfield_mask(pos.width);
        let shifted_mask = (field_mask << pos.bit_offset) & unit_mask;
        let clear_mask = unit_mask & !shifted_mask;
        let old = self.new_live_temp(unit_ty);
        self.emit(Statement::Assign {
            place: Place::local(old),
            value: Rvalue::Use(unit_place.clone()),
        });
        let cleared = self.new_live_temp(unit_ty);
        self.emit(Statement::Assign {
            place: Place::local(cleared),
            value: Rvalue::Binary {
                op: BinOp::BitAnd,
                lhs: Operand::Copy(Place::local(old)),
                rhs: Operand::Constant(ConstValue::Int {
                    value: clear_mask,
                    ty: unit_ty,
                }),
                ty: unit_ty,
            },
        });
        let mut val = value;
        if pos.width < pos.unit_bits {
            let masked = self.new_live_temp(unit_ty);
            self.emit(Statement::Assign {
                place: Place::local(masked),
                value: Rvalue::Binary {
                    op: BinOp::BitAnd,
                    lhs: val,
                    rhs: Operand::Constant(ConstValue::Int {
                        value: field_mask,
                        ty: unit_ty,
                    }),
                    ty: unit_ty,
                },
            });
            val = Operand::Copy(Place::local(masked));
        }
        if pos.bit_offset > 0 {
            let shifted = self.new_live_temp(unit_ty);
            self.emit(Statement::Assign {
                place: Place::local(shifted),
                value: Rvalue::Binary {
                    op: BinOp::Shl,
                    lhs: val,
                    rhs: Operand::Constant(ConstValue::Int {
                        value: u64::from(pos.bit_offset),
                        ty: unit_ty,
                    }),
                    ty: unit_ty,
                },
            });
            val = Operand::Copy(Place::local(shifted));
        }
        let new = self.new_live_temp(unit_ty);
        self.emit(Statement::Assign {
            place: Place::local(new),
            value: Rvalue::Binary {
                op: BinOp::BitOr,
                lhs: Operand::Copy(Place::local(cleared)),
                rhs: val,
                ty: unit_ty,
            },
        });
        self.emit(Statement::Assign {
            place: unit_place.clone(),
            value: Rvalue::Use(Place::local(new)),
        });
        self.mark_place_initialized(&unit_place);
    }

    /// `s.f = v`（位域写）：RMW 展开；基只求值一次；RHS 在目标地点之后求值（与普通赋值同序）。
    fn lower_bitfield_assign(&mut self, place: &HirExpr, value: &HirExpr) {
        let Some((base, name, struct_ty, unit_ty, pos)) = bitfield_target(self.types, place) else {
            return;
        };
        let Some(unit_place) = self.bitfield_unit_place(base, struct_ty, name, unit_ty, pos) else {
            self.diags.push(Diagnostic::error(
                codes::NOT_A_PLACE,
                place.span,
                format!("位域 `{name}` 写目标的基表达式不是可写地点"),
            ));
            return;
        };
        // RMW 必须先读存储单元：未初始化的根/单元不能读垃圾（与普通复合赋值同一底线）。
        if !self.is_initialized(&unit_place) {
            let _ = self.uninit_read_ok(&unit_place, place.span);
            return;
        }
        let Some(rhs) = self.lower_operand(value) else {
            return;
        };
        self.bitfield_store(unit_place, unit_ty, pos, rhs);
    }

    /// `s.f += v` 等（位域复合赋值）：先求 RHS → 读位域旧值 → 基类型运算（溢出/除零规则同基类型）→ 掩码写回。
    fn lower_bitfield_assignop(
        &mut self,
        place: &HirExpr,
        op: l_frontend::ast::BinOp,
        value: &HirExpr,
    ) {
        let Some((base, name, struct_ty, unit_ty, pos)) = bitfield_target(self.types, place) else {
            return;
        };
        let Some(unit_place) = self.bitfield_unit_place(base, struct_ty, name, unit_ty, pos) else {
            self.diags.push(Diagnostic::error(
                codes::NOT_A_PLACE,
                place.span,
                format!("位域 `{name}` 复合赋值目标的基表达式不是可写地点"),
            ));
            return;
        };
        // 复合赋值先求 RHS（B8-R20；带投影的地点物化成临时，读发生在旧值读之前）。
        let Some(rhs_raw) = self.lower_operand(value) else {
            return;
        };
        let rhs = match rhs_raw {
            Operand::Copy(p) | Operand::Move(p) if !p.projections.is_empty() => {
                let ty2 = self.place_ty(&p).unwrap_or(unit_ty);
                let tmp = self.new_live_temp(ty2);
                self.emit(Statement::Assign {
                    place: Place::local(tmp),
                    value: Rvalue::Use(p),
                });
                Operand::Copy(Place::local(tmp))
            }
            other => other,
        };
        if !self.is_initialized(&unit_place) {
            let _ = self.uninit_read_ok(&unit_place, place.span);
            return;
        }
        // 读位域旧值：`(U >> off) & mask`。
        let old_local = self.bitfield_read_local(unit_place.clone(), unit_ty, pos);
        let old = Operand::Copy(Place::local(old_local));
        use l_frontend::ast::BinOp as B;
        let rv = match op {
            B::Add | B::Sub | B::Mul => self.lower_checked_arith(op, old, rhs, unit_ty),
            B::Div | B::Rem => {
                self.check_nonzero(&rhs, unit_ty);
                self.check_min_div(&old, &rhs, unit_ty);
                Some(Rvalue::Binary {
                    op: lower_binop(op),
                    lhs: old,
                    rhs,
                    ty: unit_ty,
                })
            }
            B::BitAnd | B::BitOr | B::BitXor | B::Shl | B::Shr => Some(Rvalue::Binary {
                op: lower_binop(op),
                lhs: old,
                rhs,
                ty: unit_ty,
            }),
            _ => None,
        };
        let Some(rv) = rv else {
            self.diags.push(Diagnostic::error(
                codes::UNSUPPORTED,
                place.span,
                "位域复合赋值只支持算术/位运算/移位（比较/逻辑请写成 `s.f = s.f op v` 或条件）",
            ));
            return;
        };
        let res = self.new_live_temp(unit_ty);
        self.emit(Statement::Assign {
            place: Place::local(res),
            value: rv,
        });
        self.bitfield_store(unit_place, unit_ty, pos, Operand::Copy(Place::local(res)));
    }

    /// 位域构造贡献值：`(v & mask) << off`（整位宽/零偏移时省略多余运算）。
    fn bitfield_contribution(
        &mut self,
        value: Operand,
        unit_ty: TyId,
        pos: l_types::BitFieldPos,
    ) -> Operand {
        let mut cur = value;
        if pos.width < pos.unit_bits {
            let t = self.new_live_temp(unit_ty);
            self.emit(Statement::Assign {
                place: Place::local(t),
                value: Rvalue::Binary {
                    op: BinOp::BitAnd,
                    lhs: cur,
                    rhs: Operand::Constant(ConstValue::Int {
                        value: bitfield_mask(pos.width),
                        ty: unit_ty,
                    }),
                    ty: unit_ty,
                },
            });
            cur = Operand::Copy(Place::local(t));
        }
        if pos.bit_offset > 0 {
            let t = self.new_live_temp(unit_ty);
            self.emit(Statement::Assign {
                place: Place::local(t),
                value: Rvalue::Binary {
                    op: BinOp::Shl,
                    lhs: cur,
                    rhs: Operand::Constant(ConstValue::Int {
                        value: u64::from(pos.bit_offset),
                        ty: unit_ty,
                    }),
                    ty: unit_ty,
                },
            });
            cur = Operand::Copy(Place::local(t));
        }
        cur
    }

    /// OQ-U-05：位域结构体构造打包。按物理顺序：普通字段按字段偏移写；每个存储单元把组内位域值
    /// `(v & mask) << off` 按位或成整单元后一次写入（未声明的位 = 0）。返回临时局部值。
    fn lower_bitfield_ctor(&mut self, ty: TyId, lowered: Vec<Operand>) -> Option<Rvalue> {
        let l_types::TyData::Struct(sid) = *self.types.data(ty) else {
            return None;
        };
        let def = self.types.struct_def(sid)?.clone();
        if def.fields.len() != lowered.len() {
            return None;
        }
        let tmp = self.new_live_temp(ty);
        let mut i = 0usize;
        while i < def.fields.len() {
            if let Some(pos) = def.bit_fields.get(i).copied().flatten() {
                let unit_ty = def.fields[i].ty;
                let mut acc: Option<Operand> = None;
                let mut j = i;
                while j < def.fields.len() {
                    let Some(p) = def.bit_fields.get(j).copied().flatten() else {
                        break;
                    };
                    if p.unit_offset != pos.unit_offset {
                        break;
                    }
                    let op = lowered[j].clone();
                    self.mark_operand_moved(&op);
                    let contrib = self.bitfield_contribution(op, unit_ty, p);
                    acc = Some(match acc {
                        None => contrib,
                        Some(prev) => {
                            let t = self.new_live_temp(unit_ty);
                            self.emit(Statement::Assign {
                                place: Place::local(t),
                                value: Rvalue::Binary {
                                    op: BinOp::BitOr,
                                    lhs: prev,
                                    rhs: contrib,
                                    ty: unit_ty,
                                },
                            });
                            Operand::Copy(Place::local(t))
                        }
                    });
                    j += 1;
                }
                let acc = acc?;
                self.emit(Statement::Assign {
                    place: Place {
                        local: tmp,
                        projections: vec![Projection::Field {
                            name: format!("{}#unit", def.fields[i].name),
                            ty: unit_ty,
                            offset: pos.unit_offset,
                        }],
                    },
                    value: rvalue_of_operand(acc),
                });
                i = j;
            } else {
                let off = self.types.field_offset(ty, i)?;
                let op = lowered[i].clone();
                self.mark_operand_moved(&op);
                self.emit(Statement::Assign {
                    place: Place {
                        local: tmp,
                        projections: vec![Projection::Field {
                            name: def.fields[i].name.clone(),
                            ty: def.fields[i].ty,
                            offset: off,
                        }],
                    },
                    value: rvalue_of_operand(op),
                });
                i += 1;
            }
        }
        Some(Rvalue::Use(Place::local(tmp)))
    }

    fn try_place(&mut self, expr: &HirExpr) -> Option<Place> {
        match &expr.kind {
            // `str` / `Format` 没有布局，绝不能到降级这一步。
            // check 会先拦下；走到这里说明语义层漏了——显式报错，不静默。
            // 值位置的字符串字面量走 `lower_expr`（这里不是地点）
            HirExprKind::StrLit { .. } => None,
            HirExprKind::Format { .. } => {
                self.diags.push(Diagnostic::error(
                    codes::FORMAT_MISUSE,
                    expr.span,
                    "`Format` 只能传给 print/log/format，不能当普通值",
                ));
                None
            }
            HirExprKind::Local(id) => {
                let local = self.lookup(*id)?;
                Some(Place::local(local))
            }
            // D65：方法调用不是地点（语义未接通；checker 应先报错）
            HirExprKind::MethodCall { .. } => None,
            HirExprKind::Field { base, name } => {
                let base_ty = base.ty?;
                // B2-R5 / B2-R14：元组字段/结构体字段写路径自动解引用链（任意层 Ref/Box）。
                let mut deref_tys: Vec<TyId> = Vec::new();
                let mut cur_ty = base_ty;
                while let l_types::TyData::Ref { inner, .. } | l_types::TyData::Box(inner) =
                    *self.types.data(cur_ty)
                {
                    deref_tys.push(inner);
                    cur_ty = inner;
                }
                if let l_types::TyData::Tuple(items) = self.types.data(cur_ty).clone() {
                    let idx: usize = name.parse().ok()?;
                    let mut place = self.try_place(base)?;
                    for dt in &deref_tys {
                        place.projections.push(Projection::Deref { ty: *dt });
                    }
                    let field_ty = *items.get(idx)?;
                    let offset = self.types.field_offset(cur_ty, idx)?;
                    place.projections.push(Projection::Field {
                        name: name.clone(),
                        ty: field_ty,
                        offset,
                    });
                    return Some(place);
                }
                let mut place = self.try_place(base)?;
                for dt in &deref_tys {
                    place.projections.push(Projection::Deref { ty: *dt });
                }
                // OQ-U-05：位域不是可独立寻址的地点（读写由专门的掩码/RMW 路径处理；`&s.f` 已在 check 拒绝）。
                if self.types.bit_field_named(cur_ty, name).is_some() {
                    return None;
                }
                let (_, offset, field_ty) = self.types.field_by_name(cur_ty, name)?;
                place.projections.push(Projection::Field {
                    name: name.clone(),
                    ty: field_ty,
                    offset,
                });
                Some(place)
            }
            // 下标是**可赋值的地点**：漏了这一支，`a[i] = v` 会退化成
            // "把值算进临时变量"，写入静默丢失（见测试 I-12）。
            HirExprKind::Index { base, index } => {
                let base_ty = base.ty?;
                // L8：切片下标也是**可赋值地点**：读 ptr 字段 -> Deref -> Index，
                // 与表达式路径同一套运行期边界检查（越界 trap）。
                // 第 223 轮：`Vec<T>` 下标 `v[i] = x` 同样作为可赋值地点；B2-R3：Vec len 偏移固定 8（见读路径）。
                // B2-R14：`Box<[T;N]>`/`Box<Vec<T>>` 下标——先剥 Box 链（`box_derefs` 逐层 Deref）。
                let mut box_derefs: Vec<TyId> = Vec::new();
                let mut idx_base = base_ty;
                while let l_types::TyData::Box(inner) = self.types.data(idx_base) {
                    box_derefs.push(*inner);
                    idx_base = *inner;
                }
                let base_size = self.types.layout_of(idx_base).size;
                // 第 224/241 轮：引用链指向 `Vec<T>`（`&Vec`/`&mut Vec`/`&&Vec`…）下标 =
                // 逐层 Deref 到 Vec 结构体再取 ptr/len；`&[T]` 仍是切片（胖指针）路径。
                let mut seq = None;
                let mut vec_derefs: Vec<TyId> = box_derefs.clone();
                match self.types.data(idx_base) {
                    l_types::TyData::Ref { .. } => {
                        let mut t = idx_base;
                        let mut refs = Vec::new();
                        while let l_types::TyData::Ref { inner, .. } = self.types.data(t) {
                            refs.push(*inner);
                            t = *inner;
                        }
                        match self.types.data(t) {
                            l_types::TyData::Slice(e) => {
                                let fat_ty = if refs.len() >= 2 {
                                    refs[refs.len() - 2]
                                } else {
                                    idx_base
                                };
                                let len_off = self.types.layout_of(fat_ty).size / 2;
                                seq = Some((*e, 0u64, len_off));
                                vec_derefs.extend_from_slice(&refs[..refs.len().saturating_sub(1)]);
                            }
                            l_types::TyData::Vec(e) => {
                                seq = Some((*e, 0u64, 8u64));
                                vec_derefs.extend(refs);
                            }
                            l_types::TyData::Array { .. } => {
                                idx_base = t;
                                vec_derefs.extend(refs);
                            }
                            _ => {}
                        }
                    }
                    l_types::TyData::Slice(e) => seq = Some((*e, 0u64, base_size / 2)),
                    l_types::TyData::Vec(e) => seq = Some((*e, 0u64, 8u64)),
                    _ => {}
                }
                if let Some((elem_ty, ptr_off, len_off)) = seq {
                    let stride = self.types.layout_of(elem_ty).size;
                    // P-462（B17-R35；GAP-25/GL-11j P1 codegen bug）：下标表达式若是带投影的
                    // 地点（`v[s.n]`/`v[tt.0]`/`v[a[0]]`…），必须先读进临时局部再参与边界检查
                    // 与 Index 投影；旧代码用 `idx_place.local`（根局部），会把整个 struct/tuple
                    // 值当 usize（clang: `icmp ult %struct.0 %t5, %t6` invalid IR）。
                    let (idx_local, idx_ty) = self.lower_array_index(index)?;
                    let mut len_place = self.lower_place(base)?;
                    for vt in &vec_derefs {
                        len_place.projections.push(Projection::Deref { ty: *vt });
                    }
                    len_place.projections.push(Projection::Field {
                        name: "len".to_string(),
                        ty: idx_ty,
                        offset: len_off,
                    });
                    let len_tmp = self.new_live_temp(idx_ty);
                    self.emit(Statement::Assign {
                        place: Place::local(len_tmp),
                        value: Rvalue::Use(len_place),
                    });
                    let ok = self.new_live_temp(self.bool_ty);
                    self.emit(Statement::Assign {
                        place: Place::local(ok),
                        value: Rvalue::Binary {
                            op: BinOp::Lt,
                            lhs: Operand::Copy(Place::local(idx_local)),
                            rhs: Operand::Copy(Place::local(len_tmp)),
                            ty: self.bool_ty,
                        },
                    });
                    let trap = self.trap_block();
                    self.branch_on(Operand::Copy(Place::local(ok)), trap);
                    let mut place = self.try_place(base)?;
                    for vt in &vec_derefs {
                        place.projections.push(Projection::Deref { ty: *vt });
                    }
                    // 2027-01-02 OQ-U-09：Vec owned 元素的 place 访问（读/借/字段/方法/赋值）
                    // 先运行期查存活位；死槽（已 move-out）→ panic（定义失败）。
                    let term_vec = {
                        let mut term = matches!(self.types.data(idx_base), l_types::TyData::Vec(_));
                        if !term {
                            let mut t = idx_base;
                            while let l_types::TyData::Ref { inner, .. } =
                                self.types.data(t).clone()
                            {
                                t = inner;
                            }
                            term = matches!(self.types.data(t), l_types::TyData::Vec(_));
                        }
                        term
                    };
                    if term_vec && !self.for_each_elem_copyable(elem_ty, 0) {
                        let alive = self.new_live_temp(self.bool_ty);
                        self.emit(Statement::Assign {
                            place: Place::local(alive),
                            value: Rvalue::VecAlive {
                                vec: place.clone(),
                                index: Operand::Copy(Place::local(idx_local)),
                                elem: elem_ty,
                                ret: self.bool_ty,
                            },
                        });
                        let trap2 = self.trap_block();
                        self.branch_on(Operand::Copy(Place::local(alive)), trap2);
                    }
                    place.projections.push(Projection::Field {
                        name: "ptr".to_string(),
                        ty: elem_ty,
                        offset: ptr_off,
                    });
                    place.projections.push(Projection::Deref { ty: elem_ty });
                    place.projections.push(Projection::Index {
                        elem: elem_ty,
                        stride,
                        index: idx_local,
                        const_index: None,
                    });
                    return Some(place);
                }
                let (elem_ty, array_len) = match self.types.data(idx_base) {
                    l_types::TyData::Array { elem, len } => (*elem, *len),
                    _ => return None,
                };
                let stride = self.types.layout_of(elem_ty).size;
                // 第 161 轮（P0 修复）：数组下标走**地点/操作数**路径时也必须查边界。
                // 旧行为：`return a[i]`、`a[i] = v`、`g(a[i])` 经 `try_place` 直接取地址，
                // 只有 `lower_expr` 的 Index 分支插了检查 → 这三类**静默越界**
                // （读越界拿错值、写越界踩内存）。与 `lower_expr` 数组分支同一套
                // 检查（常量下标已在 check 期报 E-INDEX-OOB，不重复生成）；
                // 下标只求值一次（`a[next()] += 1` 的 `next()` 只能调一次）。
                let (idx_local, idx_ty) = self.lower_array_index(index)?;
                if !matches!(index.kind, HirExprKind::Int { .. }) {
                    self.check_array_bounds_local(idx_local, idx_ty, array_len);
                }
                let mut place = self.try_place(base)?;
                for dt in &vec_derefs {
                    place.projections.push(Projection::Deref { ty: *dt });
                }
                place.projections.push(Projection::Index {
                    elem: elem_ty,
                    stride,
                    index: idx_local,
                    const_index: match &index.kind {
                        HirExprKind::Int { value, .. } => Some(*value),
                        _ => None,
                    },
                });
                Some(place)
            }
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr: inner,
            } => {
                let ty = expr.ty?;
                // `*expr` 是地点，**不管 expr 长什么样**：expr 只负责算出一个指针值。
                // 之前这里要求 inner 本身也是 place，于是
                //     *((p as usize) as *mut u8) = v
                // 掉进 `lower_place` 的兜底——"把值算进一个临时变量"，
                // 写入静默丢失（L5b-3 踩到；语义层接受、代码生成错值 = P0）。
                let base = match self.try_place(inner) {
                    Some(place) => place,
                    None => {
                        let rv = self.lower_expr(inner)?;
                        let ptr_ty = inner.ty.or_else(|| self.rvalue_ty(&rv))?;
                        let tmp = self.new_live_temp(ptr_ty);
                        self.emit(Statement::Assign {
                            place: Place::local(tmp),
                            value: rv,
                        });
                        Place::local(tmp)
                    }
                };
                let mut place = base;
                // R7：解引用未初始化局部（`*b = new` / `&*b` / `(*b).s`）→ 拒绝；原始指针/临时指针不算
                // （`*((p as usize) as *mut T)` 的 base 是临时，默认已初始化）。
                if !self.is_initialized(&place) {
                    let name = self
                        .locals
                        .get(place.local.0 as usize)
                        .map(|l| l.name.clone())
                        .unwrap_or_default();
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNINIT_USE,
                            expr.span,
                            format!(
                                "不能解引用未初始化的局部 `{name}`：先初始化或整体赋值后再解引用"
                            ),
                        )
                        .with_help("`let mut p: Box<T>`/`let r: &T` 后先赋值再 `*p`/`*r`"),
                    );
                    return None;
                }
                place.projections.push(Projection::Deref { ty });
                Some(place)
            }
            _ => None,
        }
    }

    /// 第 241/243/244/250/251 轮：切片 `base[a..b]` 的共用降级（`mutable=false` → `&[T]`/`&str`，
    /// `mutable=true` → `&mut [T]`）。
    /// - 基为 `Vec<T>`、`[T; N]`、`&[T]`/`&mut [T]`、`&str`/`&mut str`、`String` 或它们的引用链；
    /// - Vec/数组/`String`：逐层 Deref 到结构体/数组/`String` 值首地址；切片/`&str` 胖指针本身即基值
    ///   （`&[T]` 0 层、`&&[T]` 1 层 Deref）；
    /// - `String` 的 `ptr@0/len@8` 与 `&str` 胖指针前两字段同布局，共用 `SliceBase::Str` 的
    ///   `@__man_str_slice_<u8>`（只读 ptr/len；不碰 cap）。
    fn lower_slice_rvalue(
        &mut self,
        base: &HirExpr,
        start: &HirExpr,
        end: Option<&HirExpr>,
        ty: l_types::TyId,
        mutable: bool,
    ) -> Option<Rvalue> {
        let mut base_ty = base.ty?;
        let mut refs: Vec<l_types::TyId> = Vec::new();
        while let l_types::TyData::Ref { inner, .. } = self.types.data(base_ty) {
            refs.push(*inner);
            base_ty = *inner;
        }
        let (base_kind, deref_count) = match self.types.data(base_ty) {
            l_types::TyData::Vec(_) => (SliceBase::Vec, refs.len()),
            l_types::TyData::Array { len, .. } => (SliceBase::Array(*len), refs.len()),
            l_types::TyData::Slice(_) => (SliceBase::Slice, refs.len().saturating_sub(1)),
            l_types::TyData::Str => (SliceBase::Str, refs.len().saturating_sub(1)),
            l_types::TyData::String => (SliceBase::Str, refs.len()),
            _ => return None,
        };
        let elem = match self.types.data(base_ty) {
            l_types::TyData::Vec(e)
            | l_types::TyData::Array { elem: e, .. }
            | l_types::TyData::Slice(e) => *e,
            l_types::TyData::Str | l_types::TyData::String => self.u8_ty,
            _ => return None,
        };
        let mut base_place = self.lower_place(base)?;
        if !self.uninit_read_ok(&base_place, base.span) {
            return None;
        }
        for t in refs.iter().take(deref_count) {
            base_place.projections.push(Projection::Deref { ty: *t });
        }
        let s = self.lower_operand(start)?;
        // 2027-01-01 GL-04f（GAP-33 F8）：end 省略 → 占位 0 + end_open；codegen 从基的 len 取终点。
        let (e, end_open) = match end {
            Some(end) => (self.lower_operand(end)?, false),
            None => (
                Operand::Constant(ConstValue::Int {
                    value: 0,
                    ty: self.usize_ty,
                }),
                true,
            ),
        };
        Some(Rvalue::VecSlice {
            vec: base_place,
            base: base_kind,
            start: s,
            end: e,
            end_open,
            elem,
            mutable,
            ret: ty,
        })
    }

    fn lower_place(&mut self, expr: &HirExpr) -> Option<Place> {
        if let Some(place) = self.try_place(expr) {
            return Some(place);
        }
        let rv = self.lower_expr(expr)?;
        // 同 `lower_operand`：注解缺失时从降级结果推类型（测试 I-16）
        let ty = expr.ty.or_else(|| self.rvalue_ty(&rv))?;
        let tmp = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(tmp),
            value: rv,
        });
        Some(Place::local(tmp))
    }

    // ---------------- 收尾 ----------------

    fn finish(mut self) -> Option<MirFn> {
        // 失败块：调 panic handler，然后不可达
        if let Some(trap) = self.trap {
            let i = trap.0 as usize;
            self.blocks[i].stmts.push(Statement::Panic);
            // 失败块的 `Panic` 也带位置（行表里它指向触发检查的那条语句）
            self.blocks[i].spans.push(self.current_span);
            self.blocks[i].term = Some(Terminator::Unreachable);
        }

        // 没终结的块补 `Unreachable`（真正的死代码由验证器发现）
        for block in &mut self.blocks {
            if block.term.is_none() {
                block.term = Some(Terminator::Unreachable);
            }
        }

        let mut blocks: Vec<BasicBlock> = Vec::with_capacity(self.blocks.len());
        let mut stmt_spans: Vec<Vec<l_frontend::Span>> = Vec::with_capacity(self.blocks.len());
        for d in self.blocks {
            debug_assert_eq!(
                d.stmts.len(),
                d.spans.len(),
                "MIR 语句与语句位置必须一一对应"
            );
            blocks.push(BasicBlock {
                stmts: d.stmts,
                terminator: d.term.unwrap_or(Terminator::Unreachable),
            });
            stmt_spans.push(d.spans);
        }

        if blocks.is_empty() && !self.is_decl {
            return None;
        }

        Some(MirFn {
            is_decl: self.is_decl,
            is_panic_handler: self.is_panic_handler,
            is_entry: self.is_entry,
            is_naked: self.is_naked,
            no_mangle: self.no_mangle,
            no_alloc: self.no_alloc,
            blocking: self.blocking,
            unsafe_reason: self.unsafe_reason,
            inline: self.inline,
            cold: self.cold,
            section: self.section.clone(),
            is_extern_c: self.is_extern_c,
            is_interrupt: self.is_interrupt,
            name: self.name,
            params: self.params,
            ret: self.ret,
            locals: self.locals,
            blocks,
            span: self.span,
            stmt_spans,
        })
    }
}

/// HIR 语句没有自己的 `span` 字段（v1 的 HIR 只给表达式存位置）。
/// 这里从语句内部的表达式取**最贴近**的一个位置，供语句级 DWARF 行表使用。
///
/// 这是最佳努力：`let` 无初值 / `break` / `continue` 没有独立位置，
/// 但它们要么只发合成语句（`StorageLive/Dead`），要么只有终结符，不影响行表。
fn hir_stmt_span(stmt: &HirStmt) -> Option<l_frontend::Span> {
    match stmt {
        HirStmt::Let { init, .. } => init.as_ref().map(|e| e.span),
        HirStmt::Assign { value, .. } => Some(value.span),
        HirStmt::AssignOp { value, .. } => Some(value.span),
        HirStmt::Semi(e) => Some(e.span),
        HirStmt::While { cond, .. } | HirStmt::If { cond, .. } => Some(cond.span),
        HirStmt::For { start, .. } => Some(start.span),
        HirStmt::ForEach { iter, .. } => Some(iter.span),
        HirStmt::Loop { body } | HirStmt::Unsafe { body } | HirStmt::Unchecked { body } => {
            block_first_span(body)
        }
        HirStmt::LetElse { scrutinee, .. } => Some(scrutinee.span),
        HirStmt::Return(Some(e)) => Some(e.span),
        HirStmt::Return(None) | HirStmt::Break | HirStmt::Continue | HirStmt::Error => None,
    }
}

fn block_first_span(body: &l_hir::HirBlock) -> Option<l_frontend::Span> {
    body.stmts
        .iter()
        .find_map(hir_stmt_span)
        .or_else(|| body.tail.as_ref().map(|e| e.span))
}

/// `reg` 为空 → `in(reg)`；`"dx"` → `in("dx")`
fn asm_reg(reg: &str) -> AsmReg {
    if reg.is_empty() || reg == "reg" {
        AsmReg::Any
    } else {
        AsmReg::Fixed(reg.to_string())
    }
}

/// OQ-U-05：位宽掩码（低 `bits` 位全 1；`bits >= 64` 为全 1）。
fn bitfield_mask(bits: u32) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

/// OQ-U-05：识别 `base.field` 是否位域访问（自动剥 `&`/`&mut`/`Box` 链）。
///
/// 返回 `(基表达式, 字段名, 结构体 TyId, 基类型/存储单元 TyId, 位域落位)`；
/// 普通字段/非结构体/未知字段返回 `None`。`base.ty` 由 checker 填好。
fn bitfield_target<'e>(
    types: &TypeTable,
    expr: &'e HirExpr,
) -> Option<(&'e HirExpr, &'e str, TyId, TyId, l_types::BitFieldPos)> {
    let HirExprKind::Field { base, name } = &expr.kind else {
        return None;
    };
    let mut cur = base.ty?;
    let mut depth = 0;
    while let l_types::TyData::Ref { inner, .. } | l_types::TyData::Box(inner) = *types.data(cur) {
        cur = inner;
        depth += 1;
        if depth > 8 {
            return None;
        }
    }
    let l_types::TyData::Struct(sid) = *types.data(cur) else {
        return None;
    };
    let def = types.struct_def(sid)?;
    let index = def
        .fields
        .iter()
        .position(|f| f.name.as_str() == name.as_str())?;
    let pos = def.bit_fields.get(index).copied().flatten()?;
    Some((base, name.as_str(), cur, def.fields[index].ty, pos))
}

/// 把操作数变回右值（写进临时变量用）：place → `Use`，常量 → `Const`。
fn rvalue_of_operand(op: Operand) -> Rvalue {
    match op {
        Operand::Copy(place) | Operand::Move(place) => Rvalue::Use(place),
        Operand::Constant(c) => Rvalue::Const(c),
    }
}
fn lower_binop(op: l_frontend::ast::BinOp) -> BinOp {
    use l_frontend::ast::BinOp as B;
    match op {
        B::Add => BinOp::Add,
        B::Sub => BinOp::Sub,
        B::Mul => BinOp::Mul,
        B::Div => BinOp::Div,
        B::Rem => BinOp::Rem,
        B::And => BinOp::BitAnd,
        B::Or => BinOp::BitOr,
        B::BitAnd => BinOp::BitAnd,
        B::BitOr => BinOp::BitOr,
        B::BitXor => BinOp::BitXor,
        B::Shl => BinOp::Shl,
        B::Shr => BinOp::Shr,
        B::Eq => BinOp::Eq,
        B::Ne => BinOp::Ne,
        B::Lt => BinOp::Lt,
        B::Le => BinOp::Le,
        B::Gt => BinOp::Gt,
        B::Ge => BinOp::Ge,
    }
}

// ======================= B2-R4（混合路径）：drop 标志候选预扫描 =======================
//
// 「值存在」drop 标志候选 = 已初始化（`let x = ...` 或参数）的 owned 根局部，满足：
//   1) 整根消费发生在**条件/循环**内：整根显式 `drop(x)`，或整根值使用 `x`（move/借用/传给 helper 等）；且
//   2) 全函数**没有**对根的字段/下标/切片/解引用使用（`x.f`/`x[i]`/`x[a..b]`/`*x`）→ 保证整根语义
//      （否则字段级 moved 与根 flag 混用会出错；字段级混合路径仍留后续）。
// 候选根在声明时装 `<drop-flag:#根:名>`（初值 true；整根 move/drop 清 false；作用域末/覆盖旧值按 flag 守卫整根）。
// 误判为候选只会多一个运行时守卫（语义等价）；漏判保持旧行为（保守/泄漏），不会引入新 UB。
struct FlagScan<'a> {
    types: &'a TypeTable,
    roots: std::collections::HashMap<u32, (bool, bool)>,
    proj: HashSet<u32>,
    cf_use: HashSet<u32>,
    cf_drop: HashSet<u32>,
    /// B2-R9：条件/循环内的**纯字段链**使用（`root.a.b`，字段类型 owned、路径不穿 Box/Ref）——字段级候选。
    cf_fields: HashSet<(u32, Vec<String>)>,
    /// B2-R9：根局部 → 类型（字段链 → MIR 路径归一化用）。
    tys: std::collections::HashMap<u32, TyId>,
}

/// B3-R17（GAP-25 P0）：**一次** `FlagScan`（roots/proj/cf_use/cf_drop/cf_fields/tys + `scan_block(&f.body, false)`）。
/// 旧三个候选函数各自建一份 `FlagScan` 并各跑一遍全量 HIR 遍历（readall 40k 的 main = 3 次 ≈116ms）；
/// 三张候选表由同一扫描结果**纯派生**（无副作用、不改扫描表）→ 一次扫描 ≈39ms。
fn flag_scan<'a>(f: &HirFn, types: &'a TypeTable) -> FlagScan<'a> {
    let mut s = FlagScan {
        types,
        roots: std::collections::HashMap::new(),
        proj: HashSet::new(),
        cf_use: HashSet::new(),
        cf_drop: HashSet::new(),
        cf_fields: HashSet::new(),
        tys: std::collections::HashMap::new(),
    };
    for p in &f.params {
        s.roots
            .insert(p.local.0, (types.data(p.ty).needs_drop(types), true));
        s.tys.insert(p.local.0, p.ty);
    }
    s.scan_block(&f.body, false);
    s
}

/// B2-R4：整根条件消费候选（已初始化 owned 根、无条件字段/下标/解引用使用、有整根条件 use/drop）。
fn drop_flag_candidates(s: &FlagScan) -> HashSet<u32> {
    let mut out = HashSet::new();
    for (id, (owned, init)) in &s.roots {
        if *owned
            && *init
            && !s.proj.contains(id)
            && (s.cf_use.contains(id) || s.cf_drop.contains(id))
        {
            out.insert(*id);
        }
    }
    out
}

/// B2-R9：字段级候选——已初始化 owned 根的**字段**在条件/循环内被使用（move/读/写），且整根没有条件消费
/// （整根条件消费交给 R4 整根标志；整根候选根不做字段候选）。返回 根 HIR local → 有序候选路径。
/// 只收纯字段链（Struct/Tuple 字段；路径不穿 Box/Ref——Box 解引用 MIR 路径带 `*`，避免与 `moved` 键错位）。
fn field_flag_candidates(s: &FlagScan) -> std::collections::HashMap<u32, Vec<Vec<String>>> {
    let mut out: std::collections::HashMap<u32, Vec<Vec<String>>> =
        std::collections::HashMap::new();
    for (id, (owned, init)) in &s.roots {
        if !*owned || !*init {
            continue;
        }
        // 整根条件消费（整根 move/读/显式 drop）→ 交给 R4 整根标志；字段候选不参与（边界：整根+字段混合条件消费）。
        if s.cf_use.contains(id) || s.cf_drop.contains(id) {
            continue;
        }
        let mut paths: Vec<Vec<String>> = s
            .cf_fields
            .iter()
            .filter(|(r, _)| r == id)
            .map(|(_, p)| p.clone())
            .collect();
        if paths.is_empty() {
            continue;
        }
        paths.sort();
        paths.dedup();
        out.insert(*id, paths);
    }
    out
}

/// B2-R12：owned 类型的**全叶**路径（Struct 字段 / Tuple 下标 / Array `#i` 递归；String/Vec/Enum/Closure 等为叶）。
/// 遇 Box/Ref 或未知 owned 组合 → None（不做全叶标志；保持旧行为/边界）。
fn owned_leaf_paths(types: &TypeTable, ty: TyId) -> Option<Vec<Vec<String>>> {
    match types.data(ty) {
        l_types::TyData::Box(_) | l_types::TyData::Ref { .. } => None,
        l_types::TyData::Struct(sid) => {
            let def = types.struct_def(*sid)?;
            let fields = def.fields.clone();
            let mut out: Vec<Vec<String>> = Vec::new();
            for f in &fields {
                for sub in owned_leaf_paths(types, f.ty)? {
                    let mut p = vec![f.name.clone()];
                    p.extend(sub);
                    out.push(p);
                }
            }
            // 2027-01-02 GL-11i：本身带用户 `Drop` 的结构体必须保留**整体自叶子** `[]`（用户析构
            // 只能在整体存在时运行）；owned 字段仍按字段拆叶以保证部分 move 后剩余字段继续析构。
            // 自叶子由整体赋值置 true、部分字段赋值不置、后代字段移出清 false（见标志设置/清除辅助）。
            if types.has_user_drop(ty) {
                out.insert(0, Vec::new());
            }
            Some(out)
        }
        l_types::TyData::Tuple(items) => {
            let items = items.clone();
            let mut out: Vec<Vec<String>> = Vec::new();
            for (i, t) in items.iter().enumerate() {
                for sub in owned_leaf_paths(types, *t)? {
                    let mut p = vec![i.to_string()];
                    p.extend(sub);
                    out.push(p);
                }
            }
            Some(out)
        }
        l_types::TyData::Array { elem, len } => {
            let elem = *elem;
            let len = *len;
            if !types.data(elem).needs_drop(types) {
                return Some(Vec::new());
            }
            let mut out: Vec<Vec<String>> = Vec::new();
            for i in 0..len {
                for sub in owned_leaf_paths(types, elem)? {
                    let mut p = vec![format!("#{i}")];
                    p.extend(sub);
                    out.push(p);
                }
            }
            Some(out)
        }
        _ => {
            if types.data(ty).needs_drop(types) {
                Some(vec![Vec::new()])
            } else {
                Some(Vec::new())
            }
        }
    }
}

/// B2-R16..R21：动态下标形状（GAP-03 元素级）。
/// 形状 = 静态前缀 `prefix` + 动态维 +（1D：尾静态 `mid`；2D：两动态维之间的静态 `mid` + 第二个动态维）。
/// `suffixes` = 被移动值/单元类型下的 owned 叶路径（`owned_leaf_paths`）；叶子 = `prefix + #o + mid [+ #k] + lp`。
/// 例：`a[i]` → prefix []、mid []、suffixes [[]]（叶子 `#o`）；`m[i]` → prefix []、suffixes [`#0`,`#1`]（叶子 `#o #k`）；
/// `p.qs[i].a` → prefix [`qs`]、mid [`a`]、suffixes [`#0`,`#1`]；`p.qs[i]` → prefix [`qs`]、mid []、suffixes [`a #0`,`a #1`]；
/// `m[i][j]` → prefix []、mid []、second、suffixes [[]]（叶子 `#o #k`）；`p.qs[i].a[j]` → prefix [`qs`]、mid [`a`]、second；
/// `p.arr[i]` → prefix [`arr`,`*`]、suffixes [`#0`,`#1`]；`p.qs[0].a[i]` → prefix [`qs`,`#0`,`a`]、suffixes [[]]。
#[derive(Clone, Debug)]
struct DynShape {
    /// 静态前缀 MIR 段（字段/`*`/`#i`）；动态维数 `dims = lens.len()`，后续每个动态维后接 `mids[i]`。
    prefix: Vec<String>,
    /// 每个动态维之后的静态段：`mids[i]`（i<dims-1 = 两动态维之间静态；最后一段 = 尾静态，可为空）。
    /// `mids` 与 `lens` 等长 = 动态维数；叶子 = `prefix + #o0 + mids[0] + #o1 + mids[1] + … + lp`。
    mids: Vec<Vec<String>>,
    /// 每个动态维对应数组长度。
    lens: Vec<u64>,
    /// 最终值/单元类型下的 owned 叶路径（`owned_leaf_paths`）。
    suffixes: Vec<Vec<String>>,
}

impl DynShape {
    fn dims(&self) -> usize {
        self.lens.len()
    }

    /// 具体叶子：`prefix + (#o_i + mids[i])* + lp`。
    fn leaf(&self, idxs: &[u64], lp: &[String]) -> Vec<String> {
        let mut p = self.prefix.clone();
        for (m, &o) in self.mids.iter().zip(idxs.iter()) {
            p.push(format!("#{o}"));
            p.extend(m.iter().cloned());
        }
        p.extend(lp.iter().cloned());
        p
    }

    fn leaves(&self) -> Vec<Vec<String>> {
        let mut out: Vec<Vec<String>> = Vec::new();
        let mut idxs: Vec<u64> = vec![0; self.dims()];
        self.collect_leaves(0, &mut idxs, &mut out);
        out
    }

    fn collect_leaves(&self, dim: usize, idxs: &mut Vec<u64>, out: &mut Vec<Vec<String>>) {
        if dim == self.dims() {
            for lp in &self.suffixes {
                out.push(self.leaf(idxs, lp));
            }
            return;
        }
        for o in 0..self.lens[dim] {
            idxs[dim] = o;
            self.collect_leaves(dim + 1, idxs, out);
        }
    }

    /// 静态 moved 通配：`prefix + (#* + mids[i])*`——把每个动态维换成 `#*`、保留间静态/尾静态；
    /// 覆盖被移走的整行/子数组/单元/单元字段维（保守：读任一可能被移走的行/列/单元/字段都拒绝；
    /// 兄弟字段如 `p.k`/`p.qs[r].k`/`m[0][0].n` 不与通配相交 → 允许）。
    fn wildcards(&self) -> Vec<Vec<String>> {
        let mut w = self.prefix.clone();
        for m in &self.mids {
            w.push("#*".to_string());
            w.extend(m.iter().cloned());
        }
        vec![w]
    }
}

#[derive(Clone, Debug)]
struct DynMatch {
    root: usize,
    shape: DynShape,
    idxs: Vec<LocalId>,
}

/// HIR 地点链段：静态段（字段/`*` 由类型走查补/`#i`）/ 动态下标。
#[derive(Clone, Debug)]
enum ChainTok {
    Static(String),
    Dyn,
}

/// HIR 表达式 → 从根局部到该表达式的链（仅地点形态：Local/Field/Index；显式 `*r` 与其他表达式 → None）。
fn place_chain(e: &HirExpr) -> Option<(u32, Vec<ChainTok>)> {
    match &e.kind {
        HirExprKind::Local(id) => Some((id.0, Vec::new())),
        HirExprKind::Field { base, name } => {
            let (root, mut toks) = place_chain(base)?;
            toks.push(ChainTok::Static(name.clone()));
            Some((root, toks))
        }
        HirExprKind::Index { base, index } => {
            let (root, mut toks) = place_chain(base)?;
            // B2-R20：静态常量下标段 `#i`；动态下标 → Dyn。
            if let HirExprKind::Int { value, .. } = &index.kind {
                toks.push(ChainTok::Static(format!("#{value}")));
            } else {
                toks.push(ChainTok::Dyn);
            }
            Some((root, toks))
        }
        _ => None,
    }
}

/// 剥离 Box 链 → (`*` 段列表, 内层类型)；Ref → None。
fn strip_box_mir(types: &TypeTable, mut ty: TyId) -> Option<(Vec<String>, TyId)> {
    let mut out: Vec<String> = Vec::new();
    while let l_types::TyData::Box(inner) = *types.data(ty) {
        out.push("*".to_string());
        ty = inner;
    }
    if matches!(types.data(ty), l_types::TyData::Ref { .. }) {
        return None;
    }
    Some((out, ty))
}

/// 沿静态段（字段/`#i`/元组数字段）走类型 → (MIR 路径段, 末类型)；每段前剥离 Box 链（插 `*`）。
fn walk_static_tokens(
    types: &TypeTable,
    mut ty: TyId,
    segs: &[String],
) -> Option<(Vec<String>, TyId)> {
    let mut mir: Vec<String> = Vec::new();
    for seg in segs {
        let (bs, t) = strip_box_mir(types, ty)?;
        mir.extend(bs);
        ty = t;
        if let Some(rest) = seg.strip_prefix('#') {
            let idx: usize = rest.parse().ok()?;
            let l_types::TyData::Array { elem, len } = *types.data(ty) else {
                return None;
            };
            if idx as u64 >= len {
                return None;
            }
            mir.push(seg.clone());
            ty = elem;
        } else {
            match *types.data(ty) {
                l_types::TyData::Struct(sid) => {
                    let f = types
                        .struct_def(sid)
                        .and_then(|d| d.fields.iter().find(|f| &f.name == seg).map(|f| f.ty))?;
                    mir.push(seg.clone());
                    ty = f;
                }
                l_types::TyData::Tuple(ref items) => {
                    let i: usize = seg.parse().ok()?;
                    let fty = *items.get(i)?;
                    mir.push(seg.clone());
                    ty = fty;
                }
                _ => return None,
            }
        }
    }
    Some((mir, ty))
}

/// 链 → 形状（1D 单元/行/子数组、2D 动态单元）；其他（0/≥3 动态维、动态后接动态再静态等）→ None（边界）。
fn classify_chain(types: &TypeTable, root_ty: TyId, toks: &[ChainTok]) -> Option<DynShape> {
    let dyn_pos: Vec<usize> = toks
        .iter()
        .enumerate()
        .filter(|(_, t)| matches!(t, ChainTok::Dyn))
        .map(|(i, _)| i)
        .collect();
    if dyn_pos.is_empty() {
        return None;
    }
    // 链形态：静态前缀 +（Dyn + 静态段）*；任意 ≥1 个动态维（1D 单元/行/子数组、2D、3D…），
    // 每个动态维后可有静态段（间静态；最后一段=尾静态，如 `m[i][j].f`/`p.qs[i].a[j].s`）。
    let statics = |lo: usize, hi: usize| -> Option<Vec<String>> {
        let mut out: Vec<String> = Vec::new();
        for t in &toks[lo..hi] {
            match t {
                ChainTok::Static(s) => out.push(s.clone()),
                ChainTok::Dyn => return None,
            }
        }
        Some(out)
    };
    let prefix = statics(0, dyn_pos[0])?;
    let mut mid_toks: Vec<Vec<String>> = Vec::with_capacity(dyn_pos.len());
    for i in 0..dyn_pos.len() {
        let hi = if i + 1 < dyn_pos.len() {
            dyn_pos[i + 1]
        } else {
            toks.len()
        };
        mid_toks.push(statics(dyn_pos[i] + 1, hi)?);
    }
    let (mut pm, mut ty) = walk_static_tokens(types, root_ty, &prefix)?;
    let mut mids_mir: Vec<Vec<String>> = Vec::with_capacity(dyn_pos.len());
    let mut lens: Vec<u64> = Vec::with_capacity(dyn_pos.len());
    for (i, mid) in mid_toks.iter().enumerate() {
        let (bs, t) = strip_box_mir(types, ty)?;
        // 动态维前的 Box 链 → 归入前一段（首维归 prefix；否则并入上一维的间静态）。
        if i == 0 {
            pm.extend(bs);
        } else {
            mids_mir[i - 1].extend(bs);
        }
        ty = t;
        let l_types::TyData::Array { elem, len } = *types.data(ty) else {
            return None;
        };
        if len == 0 {
            return None;
        }
        lens.push(len);
        ty = elem;
        let (mm, t2) = walk_static_tokens(types, ty, mid)?;
        mids_mir.push(mm);
        ty = t2;
    }
    let suffixes = owned_leaf_paths(types, ty)?;
    if suffixes.is_empty() {
        return None;
    }
    Some(DynShape {
        prefix: pm,
        mids: mids_mir,
        lens,
        suffixes,
    })
}

/// B2-R16..R21：动态下标形状检测——对每个地点形态表达式求链 → 分类为形状（1D 单元/行/子数组、2D 动态单元）；
/// 候选根=已初始化 owned 根（参数/`let x = ...`）；任意位置出现（move/赋值/读/实参/聚合）都装叶子 flag。
/// 未初始化根、整根条件消费根（R4）在 `lower_body` 过滤跳过；≥3 动态维/动态后接动态再静态等仍边界。
fn dynamic_shapes(f: &HirFn, types: &TypeTable) -> HashMap<u32, Vec<DynShape>> {
    fn consider(
        e: &HirExpr,
        cand: &HashMap<u32, TyId>,
        types: &TypeTable,
        out: &mut HashMap<u32, Vec<DynShape>>,
    ) {
        let Some((root, toks)) = place_chain(e) else {
            return;
        };
        let Some(&rty) = cand.get(&root) else {
            return;
        };
        let Some(sh) = classify_chain(types, rty, &toks) else {
            return;
        };
        let entry = out.entry(root).or_default();
        if !entry
            .iter()
            .any(|x| x.prefix == sh.prefix && x.mids == sh.mids && x.lens == sh.lens)
        {
            entry.push(sh);
        }
    }
    fn walk_expr(
        e: &HirExpr,
        cand: &HashMap<u32, TyId>,
        types: &TypeTable,
        out: &mut HashMap<u32, Vec<DynShape>>,
    ) {
        consider(e, cand, types, out);
        match &e.kind {
            HirExprKind::Index { base, index } => {
                walk_expr(base, cand, types, out);
                walk_expr(index, cand, types, out);
            }
            HirExprKind::Field { base, .. } => walk_expr(base, cand, types, out),
            HirExprKind::Slice { base, start, end } => {
                walk_expr(base, cand, types, out);
                walk_expr(start, cand, types, out);
                if let Some(end) = end {
                    walk_expr(end, cand, types, out);
                }
            }
            HirExprKind::Unary { expr, .. } => walk_expr(expr, cand, types, out),
            HirExprKind::Cast { expr, .. } => walk_expr(expr, cand, types, out),
            HirExprKind::Call { args, .. } => {
                for a in args {
                    walk_expr(a, cand, types, out);
                }
            }
            HirExprKind::MethodCall { recv, args, .. } => {
                walk_expr(recv, cand, types, out);
                for a in args {
                    walk_expr(a, cand, types, out);
                }
            }
            HirExprKind::Binary { lhs, rhs, .. } => {
                walk_expr(lhs, cand, types, out);
                walk_expr(rhs, cand, types, out);
            }
            HirExprKind::Asm {
                inputs, outputs, ..
            } => {
                for (_, x) in inputs {
                    walk_expr(x, cand, types, out);
                }
                for (_, x) in outputs {
                    walk_expr(x, cand, types, out);
                }
            }
            HirExprKind::Closure { env, .. } => {
                for x in env {
                    walk_expr(x, cand, types, out);
                }
            }
            HirExprKind::Try { expr } => walk_expr(expr, cand, types, out),
            HirExprKind::Format { parts } => {
                for p in parts {
                    if let l_hir::HirFormatPart::Interp { expr: x, .. } = p {
                        walk_expr(x, cand, types, out);
                    }
                }
            }
            HirExprKind::Repeat { value, .. } => walk_expr(value, cand, types, out),
            HirExprKind::SliceFromArray { array, .. } => walk_expr(array, cand, types, out),
            HirExprKind::SliceFromVec { vec, .. } => walk_expr(vec, cand, types, out),
            HirExprKind::StrFromString { string, .. } => walk_expr(string, cand, types, out),
            HirExprKind::ArrayLit { elems, .. } | HirExprKind::Tuple { elems } => {
                for x in elems {
                    walk_expr(x, cand, types, out);
                }
            }
            HirExprKind::Match { scrutinee, arms } => {
                walk_expr(scrutinee, cand, types, out);
                for arm in arms {
                    if let Some(guard) = &arm.guard {
                        walk_expr(guard, cand, types, out);
                    }
                    walk_expr(&arm.body, cand, types, out);
                }
            }
            HirExprKind::LetBlock { stmts, tail, .. } => {
                // 绑定局部可能是动态下标形状的候选根：用局部候选副本走语句（登记候选），
                // 再用同一副本遍历 tail（本块内可见的用点）。
                let mut local_cand = cand.clone();
                for stmt in stmts {
                    walk_stmt(stmt, &mut local_cand, types, out);
                }
                walk_expr(tail, &local_cand, types, out);
            }
            _ => {}
        }
    }
    fn walk_block(
        b: &HirBlock,
        cand: &mut HashMap<u32, TyId>,
        types: &TypeTable,
        out: &mut HashMap<u32, Vec<DynShape>>,
    ) {
        for st in &b.stmts {
            walk_stmt(st, cand, types, out);
        }
        if let Some(t) = &b.tail {
            walk_expr(t, cand, types, out);
        }
    }
    fn walk_stmt(
        st: &HirStmt,
        cand: &mut HashMap<u32, TyId>,
        types: &TypeTable,
        out: &mut HashMap<u32, Vec<DynShape>>,
    ) {
        match st {
            HirStmt::Let {
                local, ty, init, ..
            } => {
                if let Some(e) = init {
                    let rty = e.ty.or(*ty);
                    if let Some(t) = rty {
                        if types.data(t).needs_drop(types) {
                            cand.insert(local.0, t);
                        }
                    }
                    walk_expr(e, cand, types, out);
                }
            }
            HirStmt::Assign { place, value } => {
                walk_expr(place, cand, types, out);
                walk_expr(value, cand, types, out);
            }
            HirStmt::AssignOp { place, value, .. } => {
                walk_expr(place, cand, types, out);
                walk_expr(value, cand, types, out);
            }
            HirStmt::Semi(e) => walk_expr(e, cand, types, out),
            HirStmt::While { cond, body } => {
                walk_expr(cond, cand, types, out);
                walk_block(body, cand, types, out);
            }
            HirStmt::For {
                start, end, body, ..
            } => {
                walk_expr(start, cand, types, out);
                walk_expr(end, cand, types, out);
                walk_block(body, cand, types, out);
            }
            HirStmt::ForEach { iter, body, .. } => {
                walk_expr(iter, cand, types, out);
                walk_block(body, cand, types, out);
            }
            HirStmt::Unsafe { body } | HirStmt::Unchecked { body } => {
                walk_block(body, cand, types, out)
            }
            HirStmt::If {
                cond,
                then,
                otherwise,
            } => {
                walk_expr(cond, cand, types, out);
                walk_block(then, cand, types, out);
                if let Some(o) = otherwise {
                    walk_stmt(o, cand, types, out);
                }
            }
            HirStmt::Loop { body } => walk_block(body, cand, types, out),
            HirStmt::LetElse {
                scrutinee,
                guard,
                else_block,
                ..
            } => {
                walk_expr(scrutinee, cand, types, out);
                if let Some(guard) = guard {
                    walk_expr(guard, cand, types, out);
                }
                walk_block(else_block, cand, types, out);
            }
            HirStmt::Return(e) => {
                if let Some(e) = e {
                    walk_expr(e, cand, types, out);
                }
            }
            HirStmt::Break | HirStmt::Continue | HirStmt::Error => {}
        }
    }
    let mut cand: HashMap<u32, TyId> = HashMap::new();
    for p in &f.params {
        if types.data(p.ty).needs_drop(types) {
            cand.insert(p.local.0, p.ty);
        }
    }
    let mut out: HashMap<u32, Vec<DynShape>> = HashMap::new();
    walk_block(&f.body, &mut cand, types, &mut out);
    out
}

/// B2-R12：未初始化声明根（`let mut p: T`，owned、无初值）且存在**条件字段/元素使用**（cf_fields；无整根条件消费）→
/// 全叶路径候选；叶子 flag 初值 false（未初始化不析构）；字段/整根初始化置 true；move 清 false。
fn leaf_flag_candidates(s: &FlagScan) -> std::collections::HashMap<u32, Vec<Vec<String>>> {
    let mut out: std::collections::HashMap<u32, Vec<Vec<String>>> =
        std::collections::HashMap::new();
    for (id, (owned, init)) in &s.roots {
        if !*owned || *init {
            continue;
        }
        // 整根条件消费交给 R19 根 flag（边界）；只收有字段/元素条件使用（含条件字段初始化/移动）的根。
        if s.cf_use.contains(id) || s.cf_drop.contains(id) {
            continue;
        }
        if !s.cf_fields.iter().any(|(r, _)| r == id) {
            continue;
        }
        let Some(root_ty) = s.tys.get(id).copied() else {
            continue;
        };
        let Some(leaves) = owned_leaf_paths(s.types, root_ty) else {
            continue;
        };
        if leaves.is_empty() {
            continue;
        }
        out.insert(*id, leaves);
    }
    out
}

/// `x.a.b` / `x.a[0].b` 形式的地点链 → (根局部, 段列表)；**常量下标**记 `#i` 段；动态下标/切片/解引用等 → None
/// （B2-R11：常量下标数组元素纳入字段级候选；动态下标仍走旧保守路径/边界）。
fn field_chain_path(e: &HirExpr) -> Option<(u32, Vec<String>)> {
    match &e.kind {
        HirExprKind::Local(id) => Some((id.0, Vec::new())),
        HirExprKind::Field { base, name } => {
            let (root, mut path) = field_chain_path(base)?;
            path.push(name.clone());
            Some((root, path))
        }
        HirExprKind::Index { base, index } => {
            let HirExprKind::Int { value, .. } = &index.kind else {
                return None;
            };
            let (root, mut path) = field_chain_path(base)?;
            path.push(format!("#{value}"));
            Some((root, path))
        }
        _ => None,
    }
}

/// B2-R10/R11：HIR 地点链 → **MIR 路径**（与 `move_key`/`moved`/move_check 的 `place_key` 同形）：
/// Box 自有解引用插入 `*` 段（`p.b.s` → `["b","*","s"]`；Box 根 `b.s` → `["*","s"]`；`p.b` → `["b"]`）；
/// 常量下标数组元素 `#i` 段（`p.arr[0]` → `["arr","#0"]`；根数组 `a[1]` → `["#1"]`；`p.qs[0].s` → `["qs","#0","s"]`）。
/// 遇 `&`/`&mut` 借用解引用（不拥有；move 本就被拒绝）或非 Struct/Tuple/Array 字段 → None（该路径不做字段级候选）。
fn field_chain_mir_path(types: &TypeTable, root_ty: TyId, path: &[String]) -> Option<Vec<String>> {
    let mut ty = root_ty;
    let mut out: Vec<String> = Vec::new();
    for seg in path {
        while let l_types::TyData::Box(inner) = *types.data(ty) {
            out.push("*".to_string());
            ty = inner;
        }
        if matches!(types.data(ty), l_types::TyData::Ref { .. }) {
            return None;
        }
        // B2-R11：常量下标数组元素段 `#i`。
        if let Some(rest) = seg.strip_prefix('#') {
            let idx: usize = rest.parse().ok()?;
            let l_types::TyData::Array { elem, len } = *types.data(ty) else {
                return None;
            };
            if idx as u64 >= len {
                return None;
            }
            out.push(seg.clone());
            ty = elem;
            continue;
        }
        let next = match types.data(ty) {
            l_types::TyData::Struct(sid) => types
                .struct_def(*sid)
                .and_then(|d| d.fields.iter().find(|f| &f.name == seg).map(|f| f.ty)),
            l_types::TyData::Tuple(items) => seg
                .parse::<usize>()
                .ok()
                .and_then(|i| items.get(i).copied()),
            _ => None,
        };
        let t = next?;
        out.push(seg.clone());
        ty = t;
    }
    Some(out)
}

fn place_root_local(e: &HirExpr) -> Option<u32> {
    match &e.kind {
        HirExprKind::Local(id) => Some(id.0),
        HirExprKind::Field { base, .. } => place_root_local(base),
        HirExprKind::Index { base, .. } => place_root_local(base),
        HirExprKind::Slice { base, .. } => place_root_local(base),
        HirExprKind::Unary {
            op: UnOp::Deref,
            expr,
        } => place_root_local(expr),
        _ => None,
    }
}

impl<'a> FlagScan<'a> {
    fn note_use(&mut self, id: LocalId, cf: bool) {
        if cf {
            self.cf_use.insert(id.0);
        }
    }

    /// B2-R10：条件/循环内的字段链使用 → 记录候选 **MIR 路径**（字段类型需析构；Box 解引用归一化为 `*` 段）。
    fn note_field_cf(&mut self, e: &HirExpr, cf: bool) {
        if !cf {
            return;
        }
        let Some((root, hpath)) = field_chain_path(e) else {
            return;
        };
        if hpath.is_empty() {
            return;
        }
        let Some(ty) = e.ty else {
            return;
        };
        if !self.types.data(ty).needs_drop(self.types) {
            return;
        }
        let Some(root_ty) = self.tys.get(&root).copied() else {
            return;
        };
        let Some(path) = field_chain_mir_path(self.types, root_ty, &hpath) else {
            return;
        };
        if path.is_empty() {
            return;
        }
        self.cf_fields.insert((root, path));
    }

    fn mark_proj(&mut self, e: &HirExpr) {
        if let Some(r) = place_root_local(e) {
            self.proj.insert(r);
        }
    }

    fn scan_block(&mut self, b: &HirBlock, cf: bool) {
        for st in &b.stmts {
            self.scan_stmt(st, cf);
        }
        if let Some(t) = &b.tail {
            self.scan_value(t, cf);
        }
    }

    fn scan_stmt(&mut self, st: &HirStmt, cf: bool) {
        match st {
            HirStmt::Let {
                local, ty, init, ..
            } => {
                let rty = init.as_ref().and_then(|e| e.ty).or(*ty);
                let owned = rty
                    .map(|t| self.types.data(t).needs_drop(self.types))
                    .unwrap_or(false);
                self.roots.insert(local.0, (owned, init.is_some()));
                if let Some(t) = rty {
                    self.tys.insert(local.0, t);
                }
                if let Some(e) = init {
                    self.scan_value(e, cf);
                }
            }
            HirStmt::Assign { place, value } => {
                self.scan_place(place, cf, true);
                self.scan_value(value, cf);
            }
            HirStmt::AssignOp { place, value, .. } => {
                self.scan_place(place, cf, false);
                self.scan_value(value, cf);
            }
            HirStmt::Semi(e) => self.scan_value(e, cf),
            HirStmt::While { cond, body } => {
                self.scan_value(cond, true);
                self.scan_block(body, true);
            }
            HirStmt::For {
                start, end, body, ..
            } => {
                self.scan_value(start, cf);
                self.scan_value(end, cf);
                self.scan_block(body, true);
            }
            HirStmt::ForEach { iter, body, .. } => {
                self.scan_value(iter, cf);
                self.scan_block(body, true);
            }
            HirStmt::Unsafe { body } | HirStmt::Unchecked { body } => self.scan_block(body, cf),
            HirStmt::If {
                cond,
                then,
                otherwise,
            } => {
                self.scan_value(cond, cf);
                self.scan_block(then, true);
                if let Some(o) = otherwise {
                    self.scan_stmt(o, true);
                }
            }
            HirStmt::Loop { body } => self.scan_block(body, true),
            HirStmt::LetElse {
                scrutinee,
                guard,
                else_block,
                ..
            } => {
                self.scan_value(scrutinee, cf);
                if let Some(guard) = guard {
                    self.scan_value(guard, cf);
                }
                self.scan_block(else_block, true);
            }
            HirStmt::Return(e) => {
                if let Some(e) = e {
                    self.scan_value(e, cf);
                }
            }
            HirStmt::Break | HirStmt::Continue | HirStmt::Error => {}
        }
    }

    /// `direct_target=true`：这是赋值目标（裸 `x = ..` 不算「值使用」；投影目标仍标 proj）。
    fn scan_place(&mut self, e: &HirExpr, cf: bool, direct_target: bool) {
        self.scan_place_p(e, cf, direct_target, false);
    }

    /// B2-R9：`in_proj=true` 表示当前表达式挂在 `x.f`/`x[i]`/`x[a..b]`/`*x` 的投影基址下——
    /// 此时根局部的使用**不算整根使用**（R4 整根候选要求无投影；字段候选由 `note_field_cf` 单独记录）。
    fn scan_place_p(&mut self, e: &HirExpr, cf: bool, direct_target: bool, in_proj: bool) {
        match &e.kind {
            HirExprKind::Local(id) => {
                if !direct_target && !in_proj {
                    self.note_use(*id, cf);
                }
            }
            HirExprKind::Field { base, .. } => {
                self.mark_proj(base);
                self.note_field_cf(e, cf);
                self.scan_place_p(base, cf, direct_target, true);
            }
            HirExprKind::Index { base, index } => {
                self.mark_proj(base);
                self.note_field_cf(e, cf);
                self.scan_place_p(base, cf, direct_target, true);
                self.scan_value(index, cf);
            }
            HirExprKind::Slice { base, start, end } => {
                self.mark_proj(base);
                self.scan_place_p(base, cf, direct_target, true);
                self.scan_value(start, cf);
                if let Some(end) = end {
                    self.scan_value(end, cf);
                }
            }
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr,
            } => {
                self.mark_proj(expr);
                self.scan_place_p(expr, cf, false, true);
            }
            _ => self.scan_value(e, cf),
        }
    }

    fn scan_value(&mut self, e: &HirExpr, cf: bool) {
        match &e.kind {
            HirExprKind::Local(id) => self.note_use(*id, cf),
            HirExprKind::Field { base, .. } => {
                self.mark_proj(base);
                self.note_field_cf(e, cf);
                self.scan_place_p(base, cf, false, true);
            }
            HirExprKind::Index { base, index } => {
                self.mark_proj(base);
                self.note_field_cf(e, cf);
                self.scan_place_p(base, cf, false, true);
                self.scan_value(index, cf);
            }
            HirExprKind::Slice { base, start, end } => {
                self.mark_proj(base);
                self.scan_place_p(base, cf, false, true);
                self.scan_value(start, cf);
                if let Some(end) = end {
                    self.scan_value(end, cf);
                }
            }
            HirExprKind::Unary { op, expr } => match op {
                UnOp::Deref => {
                    self.mark_proj(expr);
                    self.scan_place_p(expr, cf, false, true);
                }
                _ => self.scan_value(expr, cf),
            },
            HirExprKind::Call { callee, args } => {
                if matches!(callee, HirCallee::Drop) {
                    if let Some(a) = args.first() {
                        if let Some(r) = place_root_local(a) {
                            if cf && matches!(a.kind, HirExprKind::Local(_)) {
                                self.cf_drop.insert(r);
                            }
                        }
                        self.scan_place(a, cf, false);
                    }
                    for a in args.iter().skip(1) {
                        self.scan_value(a, cf);
                    }
                } else {
                    for a in args {
                        self.scan_value(a, cf);
                    }
                }
            }
            HirExprKind::MethodCall { recv, args, .. } => {
                self.scan_value(recv, cf);
                for a in args {
                    self.scan_value(a, cf);
                }
            }
            HirExprKind::Binary { lhs, rhs, .. } => {
                self.scan_value(lhs, cf);
                self.scan_value(rhs, cf);
            }
            HirExprKind::Cast { expr, .. } => self.scan_value(expr, cf),
            HirExprKind::Asm {
                inputs, outputs, ..
            } => {
                for (_, x) in inputs {
                    self.scan_value(x, cf);
                }
                for (_, x) in outputs {
                    self.scan_place(x, cf, false);
                }
            }
            HirExprKind::Closure { env, .. } => {
                for x in env {
                    self.scan_value(x, cf);
                }
            }
            HirExprKind::Try { expr } => self.scan_value(expr, cf),
            HirExprKind::Format { parts } => {
                for p in parts {
                    match p {
                        l_hir::HirFormatPart::Interp { expr: x, .. } => self.scan_value(x, cf),
                        l_hir::HirFormatPart::Named(id) => self.note_use(*id, cf),
                        l_hir::HirFormatPart::Lit(_) => {}
                    }
                }
            }
            HirExprKind::Repeat { value, .. } => self.scan_value(value, cf),
            HirExprKind::SliceFromArray { array, .. } => self.scan_value(array, cf),
            HirExprKind::SliceFromVec { vec, .. } => self.scan_value(vec, cf),
            HirExprKind::StrFromString { string, .. } => self.scan_value(string, cf),
            HirExprKind::ArrayLit { elems, .. } => {
                for x in elems {
                    self.scan_value(x, cf);
                }
            }
            HirExprKind::Tuple { elems } => {
                for x in elems {
                    self.scan_value(x, cf);
                }
            }
            HirExprKind::Match { scrutinee, arms } => {
                self.scan_value(scrutinee, cf);
                for arm in arms {
                    if let Some(guard) = &arm.guard {
                        self.scan_value(guard, true);
                    }
                    self.scan_value(&arm.body, true);
                }
            }
            HirExprKind::LetBlock { stmts, tail, .. } => {
                for stmt in stmts {
                    self.scan_stmt(stmt, cf);
                }
                self.scan_value(tail, cf);
            }
            HirExprKind::Block(block) => self.scan_block(block, cf),
            HirExprKind::Int { .. }
            | HirExprKind::Float { .. }
            | HirExprKind::Char(_)
            | HirExprKind::Str(_)
            | HirExprKind::Bool(_)
            | HirExprKind::Const(_)
            | HirExprKind::LibConst { .. }
            | HirExprKind::Layout { .. }
            | HirExprKind::Variant { .. }
            | HirExprKind::FnRef(_)
            | HirExprKind::PreludeVariant { .. }
            | HirExprKind::StrLit { .. }
            | HirExprKind::GlobalAddr { .. }
            | HirExprKind::Error => {}
        }
    }
}
