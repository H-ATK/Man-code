# B14-R19（B14 第十九轮；task-147 GL-04c M1 第六刀）——**SL-3 效果禁令（第一版）**：`SpinGuard` 存活期间禁调用/分配/嵌套锁/CS（`let` 绑定 → 块结束；禁 `Call`/`MethodCall`，构造器 `Struct` 除外）→ `E-UNSUPPORTED`；B14 19/40——2026-12-28

> **状态（B14-R19，2026-12-29 11:0x）**：**B14 第十九轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R19；SL-2 仍未强制）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第六刀：SL-3 效果禁令）
- **checker（`crates/l-hir/src/check.rs`）**：
  - 新字段 `Checker.guard_depth: usize`；`check_block` 进入块保存、离开块恢复（**guard 作用域 = 所在块**：函数体 / if / while / for 体等；嵌套块继承）；`HirStmt::Let` 处理完后，若 `final_ty` 是 `SpinGuard<T>` → `guard_depth += 1`（`let [mut] g = ...` 绑定即记 guard 存活到本块结束）。
  - **`HirExprKind::Call`**：`guard_depth > 0` 且 callee 非 `Callee::Struct(_)`（构造器不算调用）→ `E-UNSUPPORTED`「**SpinGuard 存活期间禁止调用（SL-3：guard 内禁调用/分配/嵌套锁/CS）**」+ help（guard 内只做 `*g` 读/写与局部运算；调用/分配/加锁放到 guard 作用域之外）；**`HirExprKind::MethodCall`** 同拒。
  - 覆盖：`hold()` 等函数调用；内建（`spin_lock` 嵌套、`spin_new`/`once_new`、`box_new`/`vec_*`/`string_*` 分配、`format` 等）；方法调用；CS（当前无 CS 内建，未来纳入同一禁令）。**放行**：`*g` 读/写、局部算术/比较/if、`Struct(...)` 构造。
- **实测**（负例，均 `--check` 拒并报 E-UNSUPPORTED + SL-3）：guard 内 `let r = hold()`；guard 内 `let g2 = spin_lock(&*L)`（嵌套）；guard 内 `let b: Box<i64> = box_new(1i64)`；guard 内 `let x: SpinLock<u64> = spin_new(0u64)`。
- **正例**：guard 限制在独立函数内（`read_l2`/`write_static`/`write_local`/`hold`），函数外调用 → `--run` exit 0；**if 块内 guard**（块结束→guard 死）后调用 `hold()` → 放行、`--run` exit 0。
- **测试**：新 `const_static::gl04c_m1_sl3_guard_no_call`（4 负例 + 2 正例）；**重构既有 M1 正例以符合 SL-3**：`gl04c_m1_spin_lock_acquire` ok_src 改为 `hold`/`read_l2`/`read_local` 助手（函数内 guard，main 只调用）；`gl04c_m1_spin_guard_write` ok_src 改为 `write_static`/`write_local`；断言（IR CAS/release、值 7/5/9/42、exit 0）不变。`const_static` **14 passed**（8 个 M1 测试）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info）；tests 1977→**1978**；evidence OK（**129/1982/6/1976/1978**）。

## 2. 本轮**未做** / 近似边界（M1 仍进行中；不关闭 GL-04c）
- **SL-2 强制**（guard 存活期锁不可 move）：仍未实现——**已知缺口 P-384**（v1 借用检查不拦「借用后移动整个本地」；String/Vec 同形；交 Lead/task-147 决策）。本轮未改一般 borrow 规则。
- **SL-6 静态同上下文重入禁令**：未实现（同上下文两次 `spin_lock` 会真自旋死锁；SL-3 只拦「guard 存活期内」的嵌套，不拦「先释放再获取」的重复）。
- **SL-3 近似边界（诚实）**：guard 仅按 `let` 绑定（init 类型 `SpinGuard<T>`）计；未绑定到 `let` 的 guard 表达式（如直接 `(*spin_lock(&*L))` 或调用返回的 guard 用于字段）不被追踪——当前 API 均以 `let g = spin_lock(...)` 使用；guard 作用域 = 所在块（非 NLL 的末次使用）；`Struct(...)` 构造器/地方运算放行；`assert*`/`drop` 等按调用拒（合理，属调用）。
- **`call_once`/`once_get`**（OC-1..7；S1 `FnRef`+`!is_decl`；S3 序；payload acquire 读）：未实现。
- **ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截**：未实现（当前无 CS/ISR 内建可供检查；`#[no_alloc]` 未接入）。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9 → **4/4 success att1**；**R10–R13 → Windows job step 13 failure（BI 单源漂移；其余 3 job success；R15 修复前；保留不追溯）**；**R14 `503439bd`、R15 `e60d6bb9`、R16 `9367a54b`、R17 `e3221cf6`、R18 `177a3da8` 仍 in_progress/queued（GitHub Windows runner 队列慢；R15 修复是否转绿仍未确认——下轮继续）**；R19 本轮 push 触发；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R19 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-hir/src/check.rs`（guard_depth + Call/MethodCall 禁令 + Let 记录 + check_block 作用域）、`crates/lanc/tests/const_static.rs`（新 SL-3 测试 + 既有正例重构）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 63/63 未变（未跑重）。
- **下一步（B14-R20+）**：确认 R14–R19 CI（重点 R15 Windows step 13）；按 Lead 决策处理 SL-2；SL-6 静态重入；`call_once`/`once_get`（S1/S3）；ISR/CS/`#[no_alloc]`；QEMU/4 O 探针；锁窗口全量门。
