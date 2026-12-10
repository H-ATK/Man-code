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
    Callee as HirCallee, Hir, HirArmPat, HirExpr, HirExprKind, HirFn, HirStmt, LocalId, UnOp,
};
use l_types::{TyData, TyId, TypeTable};

use crate::mir::*;

pub struct LowerResult {
    pub mir: Mir,
    pub diags: Vec<Diagnostic>,
}

pub fn lower(hir: &Hir, types: &mut TypeTable) -> LowerResult {
    lower_with(hir, types, true)
}

pub fn lower_with(hir: &Hir, types: &mut TypeTable, debug: bool) -> LowerResult {
    // 枚举 tag 固定是 u32；这里先登记进类型表，
    // 免得降级时"按特征找一个 i32"（找不到就会返回错类型 → 静默错值）
    let tag_ty = types.u32();
    let bool_ty = types.bool();
    let types: &TypeTable = types;

    let global_names: Vec<String> = hir.statics.iter().map(|s| s.name.clone()).collect();

    let mut out = LowerResult {
        mir: Mir::default(),
        diags: Vec::new(),
    };

    for f in &hir.fns {
        let mut b = FnBuilder::new(types, f);
        b.tag_ty = tag_ty;
        b.bool_ty = bool_ty;
        b.debug = debug;
        b.global_names = &global_names;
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

    // 全局：v1 只支持"全零"和标量常量初始化器
    for s in &hir.statics {
        let init = match &s.init.kind {
            HirExprKind::Repeat { value, .. } => match &value.kind {
                HirExprKind::Int { value: 0, .. } => GlobalInit::Zero,
                _ => {
                    out.diags.push(Diagnostic::error(
                        codes::UNSUPPORTED,
                        s.init.span,
                        "`static` 的 `[v; N]` 初值 v1 只支持 0",
                    ));
                    GlobalInit::Zero
                }
            },
            HirExprKind::Int { value: 0, .. } => GlobalInit::Zero,
            HirExprKind::Int { value, .. } => GlobalInit::Int(*value),
            HirExprKind::Bool(b) => GlobalInit::Bool(*b),
            _ => {
                out.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    s.init.span,
                    "`static` 的初值必须是常量",
                ));
                GlobalInit::Zero
            }
        };
        out.mir.globals.push(MirGlobal {
            name: s.name.clone(),
            ty: s.ty,
            init,
            mutable: s.mutable,
        });
    }

    out
}

/// 块在构造期间的形态：终结符是可选的，收尾时补全。
struct BlockDraft {
    stmts: Vec<Statement>,
    term: Option<Terminator>,
}

struct FnBuilder<'a> {
    types: &'a TypeTable,
    name: String,
    ret: TyId,
    span: l_frontend::Span,

    locals: Vec<Local>,
    local_map: Vec<Option<LocalId>>,
    params: Vec<LocalId>,

    blocks: Vec<BlockDraft>,
    current: Option<usize>,

    /// (continue 目标, break 目标)
    loops: Vec<(BlockId, BlockId)>,

    /// 专用返回槽：返回值先落进来，再 `StorageDead` 其它局部，最后 `Return`。
    /// 这样 `return x` 不会因为 `x` 被提前释放而违反"用之前必须 live"。
    ret_slot: Option<LocalId>,

    /// 当前活着的局部（`StorageLive` 之后为 true）。
    /// 用来在返回前配平 `StorageDead`——借用检查靠它划作用域边界。
    live: Vec<bool>,

    /// 枚举 tag 的 `TyId`（固定 u32），由 `lower` 一次算好
    tag_ty: TyId,

    /// 函数级的失败块（懒建，所有检查共用）
    trap: Option<BlockId>,

    /// `bool` 的 `TyId`
    bool_ty: TyId,

    /// 这个函数是不是 `#[panic_handler]`
    is_panic_handler: bool,

    /// 这个函数是不是 `#[entry]`
    is_entry: bool,

    /// 这个函数是不是 `#[naked]`
    is_naked: bool,

    /// 全局名字表（下标 = `HirExprKind::GlobalAddr` 的 index）
    global_names: &'a [String],

    debug: bool,

    diags: Vec<Diagnostic>,
}

impl<'a> FnBuilder<'a> {
    fn new(types: &'a TypeTable, f: &HirFn) -> Self {
        Self {
            types,
            name: f.name.clone(),
            ret: f.ret,
            span: f.span,
            locals: Vec::new(),
            local_map: Vec::new(),
            params: Vec::new(),
            blocks: Vec::new(),
            current: None,
            loops: Vec::new(),
            ret_slot: None,
            tag_ty: TyId(0),
            trap: None,
            bool_ty: TyId(0),
            is_entry: f.attrs.iter().any(|a| a == "entry"),
            is_naked: f.attrs.iter().any(|a| a == "naked"),
            global_names: &[],
            debug: true,
            is_panic_handler: f.attrs.iter().any(|a| a == "panic_handler"),
            live: Vec::new(),
            diags: Vec::new(),
        }
    }

    // ---------------- 块管理 ----------------

    fn new_block(&mut self) -> BlockId {
        let id = BlockId(self.blocks.len() as u32);
        self.blocks.push(BlockDraft {
            stmts: Vec::new(),
            term: None,
        });
        id
    }

    fn switch_to(&mut self, block: BlockId) {
        self.current = Some(block.0 as usize);
    }

    /// 把某个局部标记为活跃（同时发 `StorageLive`）。
    fn mark_live(&mut self, id: LocalId) {
        if let Some(slot) = self.live.get_mut(id.0 as usize) {
            *slot = true;
        }
        self.emit(Statement::StorageLive(id));
    }

    /// 返回前把所有活着的非参数局部配平 `StorageDead`。
    fn release_all_locals(&mut self) {
        let skip = self.ret_slot.map(|id| id.0 as usize);
        // 参数由调用者管理，不在函数末尾 StorageDead
        for i in self.params.len()..self.locals.len() {
            if Some(i) == skip {
                continue;
            }
            if self.live.get(i).copied() == Some(true) {
                self.live[i] = false;
                self.emit(Statement::StorageDead(LocalId(i as u32)));
            }
        }
    }

    fn emit(&mut self, stmt: Statement) {
        // 已经终结的块里不能再写语句：忽略（后续由验证器发现死代码）
        if let Some(i) = self.current {
            if self.blocks[i].term.is_none() {
                self.blocks[i].stmts.push(stmt);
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
    }

    // ---------------- 局部变量 ----------------

    /// 返回类型是不是"没有值"（`()` 或 `!`）。
    fn returns_void(&self) -> bool {
        matches!(self.types.data(self.ret), TyData::Unit | TyData::Never)
    }

    fn new_local(&mut self, ty: TyId, name: &str, mutable: bool) -> LocalId {
        let id = LocalId(self.locals.len() as u32);
        self.live.push(false);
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
        self.local_map.get(hir.0 as usize).copied().flatten()
    }

    // ---------------- 函数体 ----------------

    fn lower_body(&mut self, f: &HirFn) {
        let entry = self.new_block();
        self.switch_to(entry);

        for p in &f.params {
            let id = self.new_local(p.ty, &p.name, false);
            self.map_local(p.local, id);
            self.params.push(id);
            self.mark_live(id);
        }

        // 专用返回槽：只 Live 一次，永不 Dead。
        // 返回 `()` / `!` 的函数不需要它——不要造一个 void 局部。
        if !self.returns_void() {
            let ret_slot = self.new_local(f.ret, "_ret", false);
            self.mark_live(ret_slot);
            self.ret_slot = Some(ret_slot);
        }

        for stmt in &f.body.stmts {
            self.lower_stmt(stmt);
        }

        // 块尾是无输出的 asm：当成语句发出去，不产生临时局部
        // （否则会给 `#[naked]` 函数凭空加一个 alloca 和入口跳转）
        if let Some(tail) = &f.body.tail {
            if let HirExprKind::Asm {
                template,
                inputs,
                outputs,
                options,
            } = &tail.kind
            {
                let mut args: Vec<(AsmReg, Operand)> = Vec::new();
                for (reg, e) in inputs {
                    match self.lower_operand(e) {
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
                self.release_all_locals();
                self.terminate(Terminator::Return { value: None });
                return;
            }
        }

        // 块尾表达式：先求值，再按返回类型返回
        let tail_place = f.body.tail.as_ref().and_then(|t| {
            let rv = self.lower_expr(t)?;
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
            }
            self.release_all_locals();
            let value = if self.returns_void() {
                None
            } else {
                self.ret_slot.map(|id| Operand::Copy(Place::local(id)))
            };
            self.terminate(Terminator::Return { value });
        }
    }

    fn lower_stmt(&mut self, stmt: &HirStmt) {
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

                if let Some(expr) = init {
                    if let Some(rv) = self.lower_expr(expr) {
                        self.emit(Statement::Assign {
                            place: Place::local(id),
                            value: rv,
                        });
                    }
                }
            }

            HirStmt::Assign { place, value } => {
                let Some(target) = self.lower_place(place) else {
                    return;
                };
                let Some(rv) = self.lower_expr(value) else {
                    return;
                };
                self.emit(Statement::Assign {
                    place: target,
                    value: rv,
                });
            }

            // `lower_expr` 只"算"不"发射"，所以这里必须经 `lower_operand`
            // 落到一个临时局部——否则这段计算会从 MIR 里消失（静默丢代码）
            HirStmt::Semi(expr) => {
                // 无输出的 asm 是语句，不产生临时局部
                if let HirExprKind::Asm {
                    template,
                    inputs,
                    outputs,
                    options,
                } = &expr.kind
                {
                    let mut args: Vec<(AsmReg, Operand)> = Vec::new();
                    for (reg, e) in inputs {
                        match self.lower_operand(e) {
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
                    return;
                }
                let _ = self.lower_operand(expr);
            }

            HirStmt::Return(value) => {
                if let Some(op) = value.as_ref().and_then(|expr| self.lower_operand(expr)) {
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
                self.release_all_locals();
                // `()` / `!` 的返回没有值，别塞一个 void 局部进去
                let returned = if self.returns_void() {
                    None
                } else {
                    self.ret_slot.map(|id| Operand::Copy(Place::local(id)))
                };
                self.terminate(Terminator::Return { value: returned });
            }

            HirStmt::Unsafe { body } => {
                // `unsafe` 只影响检查阶段；降级时按普通块展开
                for stmt in &body.stmts {
                    self.lower_stmt(stmt);
                }
                if let Some(tail) = &body.tail {
                    let _ = self.lower_operand(tail);
                }
            }

            HirStmt::If {
                cond,
                then,
                otherwise,
            } => self.lower_if(cond, then, otherwise.as_deref()),

            HirStmt::While { cond, body } => self.lower_while(cond, body),

            HirStmt::Loop { body } => self.lower_loop(body),

            HirStmt::Break => match self.loops.last() {
                Some((_, target)) => {
                    let target = *target;
                    self.terminate(Terminator::Goto { target });
                }
                None => self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    self.span,
                    "`break` 不在循环里",
                )),
            },

            HirStmt::Continue => match self.loops.last() {
                Some((target, _)) => {
                    let target = *target;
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

        // then 分支
        self.switch_to(then_block);
        for stmt in &then.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &then.tail {
            let _ = self.lower_operand(tail);
        }
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: join });
        }

        // else 分支
        self.switch_to(else_block);
        if let Some(other) = otherwise {
            self.lower_stmt(other);
        }
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: join });
        }

        self.switch_to(join);
    }

    fn lower_while(&mut self, cond: &HirExpr, body: &l_hir::HirBlock) {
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
        self.loops.push((head, end));
        for stmt in &body.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &body.tail {
            let _ = self.lower_expr(tail);
        }
        self.loops.pop();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: head });
        }

        self.switch_to(end);
    }

    fn lower_loop(&mut self, body: &l_hir::HirBlock) {
        let head = self.new_block();
        let end = self.new_block();

        self.terminate(Terminator::Goto { target: head });

        self.switch_to(head);
        self.loops.push((head, end));
        for stmt in &body.stmts {
            self.lower_stmt(stmt);
        }
        if let Some(tail) = &body.tail {
            let _ = self.lower_expr(tail);
        }
        self.loops.pop();
        if self.current.is_some() {
            self.terminate(Terminator::Goto { target: head });
        }

        self.switch_to(end);
    }

    // ---------------- 表达式 ----------------

    fn lower_expr(&mut self, expr: &HirExpr) -> Option<Rvalue> {
        let ty = expr.ty?;

        match &expr.kind {
            // `str` / `Format` 没有布局，绝不能到降级这一步。
            // check 会先拦下；走到这里说明语义层漏了——显式报错，不静默。
            HirExprKind::StrLit { .. } => {
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    expr.span,
                    "`str` 在 v1 还没有布局（等 L8 的 String）",
                ));
                None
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
            HirExprKind::Bool(b) => Some(Rvalue::Const(ConstValue::Bool(*b))),
            HirExprKind::Char(c) => Some(Rvalue::Const(ConstValue::Char(*c))),
            HirExprKind::Str(_) => None,

            HirExprKind::Local(id) => {
                let local = self.lookup(*id)?;
                Some(Rvalue::Use(Place::local(local)))
            }

            HirExprKind::Binary { op, lhs, rhs } => {
                // 指针算术：`p + n` / `p - n` 按元素大小偏移
                if matches!(
                    op,
                    l_frontend::ast::BinOp::Add | l_frontend::ast::BinOp::Sub
                ) {
                    if let Some(lt) = lhs.ty {
                        let elem = match self.types.data(lt) {
                            l_types::TyData::Ptr { inner, .. }
                            | l_types::TyData::Ref { inner, .. } => Some(*inner),
                            _ => None,
                        };
                        if let Some(elem) = elem {
                            let b = self.lower_operand(lhs)?;
                            let i = self.lower_operand(rhs)?;
                            return Some(Rvalue::PtrOffset {
                                base: b,
                                index: i,
                                elem,
                                negate: matches!(op, l_frontend::ast::BinOp::Sub),
                            });
                        }
                    }
                }
                use l_frontend::ast::BinOp as B;
                let l = self.lower_operand(lhs)?;
                let r = self.lower_operand(rhs)?;

                // 除零 / 取余零：永远检查（LLVM 侧是 UB）
                if matches!(op, B::Div | B::Rem) {
                    self.check_nonzero(&r, ty);
                    // 有符号除法：`MIN / -1` 在 LLVM 是 UB，必须检查
                    self.check_min_div(&l, &r, ty);
                }
                // 移位越界：永远检查
                if matches!(op, B::Shl | B::Shr) {
                    self.check_shift_range(&r, ty);
                }

                if self.debug && self.types.is_integer(ty) && matches!(op, B::Add | B::Sub | B::Mul)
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
                    let mut place = self.lower_place(inner)?;
                    place.projections.push(Projection::Deref { ty });
                    Some(Rvalue::Use(place))
                }
                UnOp::Ref | UnOp::RefMut => {
                    let place = self.lower_place(inner)?;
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
                let from = inner.ty?;
                let operand = self.lower_operand(inner)?;
                Some(Rvalue::Cast {
                    operand,
                    ty: *target,
                    from,
                })
            }

            HirExprKind::Call { callee, args } => {
                let lowered: Vec<Operand> = args
                    .iter()
                    .map(|a| {
                        self.lower_operand(a)
                            .unwrap_or(Operand::Constant(ConstValue::Unit))
                    })
                    .collect();

                match callee {
                    HirCallee::Fn(id) => Some(Rvalue::Call {
                        callee: Callee::Fn(*id),
                        args: lowered,
                        ret: ty,
                    }),
                    HirCallee::Lib { lib, name } => Some(Rvalue::Call {
                        callee: Callee::Lib {
                            lib: lib.clone(),
                            name: name.clone(),
                        },
                        args: lowered,
                        ret: ty,
                    }),
                    HirCallee::Struct(_) | HirCallee::Variant { .. } => Some(Rvalue::Aggregate {
                        ty,
                        fields: lowered,
                    }),
                }
            }

            HirExprKind::Field { base, name } => {
                let base_ty = base.ty?;
                let mut place = self.lower_place(base)?;
                let (_, offset, field_ty) = self.types.field_by_name(base_ty, name)?;
                place.projections.push(Projection::Field {
                    name: name.clone(),
                    ty: field_ty,
                    offset,
                });
                Some(Rvalue::Use(place))
            }

            HirExprKind::Index { base, index } => {
                let base_ty = base.ty?;
                let elem_ty = match self.types.data(base_ty) {
                    l_types::TyData::Array { elem, .. } => *elem,
                    _ => return None,
                };
                let stride = self.types.layout_of(elem_ty).size;

                let mut place = self.lower_place(base)?;
                let idx = self.lower_place(index)?;
                place.projections.push(Projection::Index {
                    elem: elem_ty,
                    stride,
                    index: idx.local,
                });
                Some(Rvalue::Use(place))
            }

            HirExprKind::Variant { enum_ty, index } => Some(Rvalue::Aggregate {
                ty: *enum_ty,
                fields: vec![Operand::Constant(ConstValue::Int {
                    value: *index as u64,
                    ty,
                })],
            }),

            HirExprKind::Match { scrutinee, arms } => {
                self.lower_match(scrutinee, arms, ty, expr.span)
            }

            HirExprKind::GlobalAddr { index, ty } => {
                let _ = ty;
                // 索引 → 全局名字（mir.globals 与 hir.statics 同序）
                let name = self.global_names.get(*index as usize)?.clone();
                Some(Rvalue::GlobalAddr { name })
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
            HirExprKind::ArrayLit { elems, ty } => {
                let fields: Vec<Operand> = elems
                    .iter()
                    .map(|e| {
                        self.lower_operand(e)
                            .unwrap_or(Operand::Constant(ConstValue::Unit))
                    })
                    .collect();
                Some(Rvalue::Aggregate { ty: *ty, fields })
            }

            HirExprKind::Asm {
                template,
                inputs,
                options,
                ..
            } => {
                let mut args: Vec<(AsmReg, Operand)> = Vec::new();
                for (reg, e) in inputs {
                    match self.lower_operand(e) {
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

            HirExprKind::Const(_) | HirExprKind::LibConst { .. } => None,
            HirExprKind::Error => None,
        }
    }

    /// `match` → 读 tag、SwitchInt、各分支一块、汇合到 join。
    fn lower_match(
        &mut self,
        scrutinee: &HirExpr,
        arms: &[l_hir::HirArm],
        result_ty: TyId,
        span: l_frontend::Span,
    ) -> Option<Rvalue> {
        let enum_ty = scrutinee.ty?;
        let TyData::Enum(eid) = self.types.data(enum_ty).clone() else {
            return None;
        };
        let _variant_count = self.types.enum_def(eid).map(|d| d.variants.len())?;

        let scrutinee_place = self.lower_place(scrutinee)?;

        // tag 的宽度由布局固定为 u32；这里查表拿它的 TyId（类型表只读，不改）
        let tag_ty = (0..self.types.len())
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
            .unwrap_or(enum_ty);
        let tag = self.new_live_temp(tag_ty);
        self.emit(Statement::Assign {
            place: Place::local(tag),
            value: Rvalue::EnumTag {
                place: scrutinee_place.clone(),
                enum_ty,
            },
        });

        let join = self.new_block();
        let result_local = self.new_live_temp(result_ty);

        // 先给每个分支开块
        let mut arm_blocks = Vec::with_capacity(arms.len());
        for _ in arms {
            arm_blocks.push(self.new_block());
        }
        let wildcard_block = self.new_block();

        // 分派：按变体下标
        let mut targets = Vec::new();
        let mut otherwise = wildcard_block;
        for (arm, block) in arms.iter().zip(arm_blocks.iter()) {
            match &arm.pat {
                HirArmPat::Variant { index, .. } => targets.push((*index as u64, *block)),
                HirArmPat::Wild => otherwise = *block,
            }
        }

        self.terminate(Terminator::SwitchInt {
            discriminant: Operand::Copy(Place::local(tag)),
            targets,
            otherwise,
        });

        // 每个分支体
        let mut wildcard_used = false;
        for (arm, block) in arms.iter().zip(arm_blocks.iter()) {
            self.switch_to(*block);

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
                    let mir_local = self.new_local(ty, "binding", false);
                    self.map_local(*hir_local, mir_local);

                    let payload_ty = ty;
                    let offset = self
                        .types
                        .enum_def(eid)
                        .map(|d| d.payload_offset)
                        .unwrap_or(4);
                    let _ = payload_ty;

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
            } else {
                wildcard_used = true;
            }

            if let Some(rv) = self.lower_expr(&arm.body) {
                self.emit(Statement::Assign {
                    place: Place::local(result_local),
                    value: rv,
                });
            }
            if self.current.is_some() {
                self.terminate(Terminator::Goto { target: join });
            }
        }

        // 没有 `_` 分支时，otherwise 指向一个 unreachable 块
        if !wildcard_used {
            self.switch_to(wildcard_block);
            self.terminate(Terminator::Unreachable);
        }

        self.switch_to(join);
        let _ = span;
        Some(Rvalue::Use(Place::local(result_local)))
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

    fn lower_checked_arith(
        &mut self,
        op: l_frontend::ast::BinOp,
        l: Operand,
        r: Operand,
        ty: TyId,
    ) -> Option<Rvalue> {
        use l_frontend::ast::BinOp as B;
        let t = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(t),
            value: Rvalue::Binary {
                op: lower_binop(op),
                lhs: l.clone(),
                rhs: r.clone(),
                ty,
            },
        });
        // 乘法：位技巧对乘法不成立，用 llvm.*.with.overflow 的溢出位来判定。
        // 检查仍然是 CFG 分支（switch 到 trap 块），不是块内断言。
        if matches!(op, B::Mul) {
            let flag = self.new_live_temp(self.bool_ty);
            self.emit(Statement::Assign {
                place: Place::local(flag),
                value: Rvalue::OverflowFlag {
                    op: BinOp::Mul,
                    lhs: l,
                    rhs: r,
                    ty,
                },
            });
            let ok = self.new_live_temp(self.bool_ty);
            self.emit(Statement::Assign {
                place: Place::local(ok),
                value: Rvalue::Unary {
                    op: crate::mir::UnOp::Not,
                    operand: Operand::Copy(Place::local(flag)),
                    ty: self.bool_ty,
                },
            });
            let trap = self.trap_block();
            self.branch_on(Operand::Copy(Place::local(ok)), trap);
            return Some(Rvalue::Use(Place::local(t)));
        }
        let signed = self.types.signedness(ty).unwrap_or(false);
        let cond = if signed {
            let x1 = self.new_live_temp(ty);
            self.emit(Statement::Assign {
                place: Place::local(x1),
                value: Rvalue::Binary {
                    op: BinOp::BitXor,
                    lhs: l.clone(),
                    rhs: Operand::Copy(Place::local(t)),
                    ty,
                },
            });
            let other = if matches!(op, B::Add) { r } else { l };
            let x2 = self.new_live_temp(ty);
            self.emit(Statement::Assign {
                place: Place::local(x2),
                value: Rvalue::Binary {
                    op: BinOp::BitXor,
                    lhs: other,
                    rhs: Operand::Copy(Place::local(t)),
                    ty,
                },
            });
            let x3 = self.new_live_temp(ty);
            self.emit(Statement::Assign {
                place: Place::local(x3),
                value: Rvalue::Binary {
                    op: BinOp::BitAnd,
                    lhs: Operand::Copy(Place::local(x1)),
                    rhs: Operand::Copy(Place::local(x2)),
                    ty,
                },
            });
            let zero = self.new_live_temp(ty);
            self.emit(Statement::Assign {
                place: Place::local(zero),
                value: Rvalue::Const(ConstValue::Int { value: 0, ty }),
            });
            let c = self.new_live_temp(self.bool_ty);
            self.emit(Statement::Assign {
                place: Place::local(c),
                value: Rvalue::Binary {
                    op: BinOp::Lt,
                    lhs: Operand::Copy(Place::local(x3)),
                    rhs: Operand::Copy(Place::local(zero)),
                    ty: self.bool_ty,
                },
            });
            c
        } else {
            let c = self.new_live_temp(self.bool_ty);
            let (lh, rh) = if matches!(op, B::Add) {
                (Operand::Copy(Place::local(t)), l)
            } else {
                (l, r)
            };
            self.emit(Statement::Assign {
                place: Place::local(c),
                value: Rvalue::Binary {
                    op: BinOp::Lt,
                    lhs: lh,
                    rhs: rh,
                    ty: self.bool_ty,
                },
            });
            c
        };
        let ok = self.new_live_temp(self.bool_ty);
        self.emit(Statement::Assign {
            place: Place::local(ok),
            value: Rvalue::Unary {
                op: crate::mir::UnOp::Not,
                operand: Operand::Copy(Place::local(cond)),
                ty: self.bool_ty,
            },
        });
        let trap = self.trap_block();
        self.branch_on(Operand::Copy(Place::local(ok)), trap);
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
        let bits = match self.types.data(ty) {
            l_types::TyData::Int { bits, .. } => *bits as u64,
            _ => return,
        };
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
        if let Some(place) = self.try_place(expr) {
            return Some(Operand::Copy(place));
        }
        let rv = self.lower_expr(expr)?;
        let ty = expr.ty?;
        let tmp = self.new_live_temp(ty);
        self.emit(Statement::Assign {
            place: Place::local(tmp),
            value: rv,
        });
        Some(Operand::Copy(Place::local(tmp)))
    }

    fn try_place(&mut self, expr: &HirExpr) -> Option<Place> {
        match &expr.kind {
            // `str` / `Format` 没有布局，绝不能到降级这一步。
            // check 会先拦下；走到这里说明语义层漏了——显式报错，不静默。
            HirExprKind::StrLit { .. } => {
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    expr.span,
                    "`str` 在 v1 还没有布局（等 L8 的 String）",
                ));
                None
            }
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
            HirExprKind::Field { base, name } => {
                let base_ty = base.ty?;
                let mut place = self.try_place(base)?;
                let (_, offset, field_ty) = self.types.field_by_name(base_ty, name)?;
                place.projections.push(Projection::Field {
                    name: name.clone(),
                    ty: field_ty,
                    offset,
                });
                Some(place)
            }
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr: inner,
            } => {
                let ty = expr.ty?;
                let mut place = self.try_place(inner)?;
                place.projections.push(Projection::Deref { ty });
                Some(place)
            }
            _ => None,
        }
    }

    fn lower_place(&mut self, expr: &HirExpr) -> Option<Place> {
        if let Some(place) = self.try_place(expr) {
            return Some(place);
        }
        let rv = self.lower_expr(expr)?;
        let ty = expr.ty?;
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
            self.blocks[i].term = Some(Terminator::Unreachable);
        }

        // 没终结的块补 `Unreachable`（真正的死代码由验证器发现）
        for block in &mut self.blocks {
            if block.term.is_none() {
                block.term = Some(Terminator::Unreachable);
            }
        }

        let blocks: Vec<BasicBlock> = self
            .blocks
            .into_iter()
            .map(|d| BasicBlock {
                stmts: d.stmts,
                terminator: d.term.unwrap_or(Terminator::Unreachable),
            })
            .collect();

        if blocks.is_empty() {
            return None;
        }

        Some(MirFn {
            is_panic_handler: self.is_panic_handler,
            is_entry: self.is_entry,
            is_naked: self.is_naked,
            name: self.name,
            params: self.params,
            ret: self.ret,
            locals: self.locals,
            blocks,
            span: self.span,
        })
    }
}

/// `reg` 为空 → `in(reg)`；`"dx"` → `in("dx")`
fn asm_reg(reg: &str) -> AsmReg {
    if reg.is_empty() || reg == "reg" {
        AsmReg::Any
    } else {
        AsmReg::Fixed(reg.to_string())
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
