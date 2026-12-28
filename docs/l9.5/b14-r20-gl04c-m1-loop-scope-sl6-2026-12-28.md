# B14-R20（B14 第二十轮；task-147 GL-04c M1）——guard 循环体作用域（while/for 每轮 acquire→release 不死锁）+ SL-6 重入由 SL-3 覆盖（递归/跨块调用被拒）；**test-only**；B14 20/40——2026-12-28

> **状态（B14-R20，2026-12-29 13:1x）**：**B14 第二十轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20；SL-2 仍未强制）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（test-only：guard 循环体作用域 + SL-6 覆盖说明）
- **新测试** `crates/lanc/tests/const_static.rs::gl04c_m1_guard_loop_scope_and_sl6`。
- **guard 作用域 = 所在块（循环体）**：
  - `while i < 3 { let g = spin_lock(&*L); let v = *g; ...; i += 1 }` → 每轮块结束 guard drop→release，下一轮重新 acquire **不死锁**，`--run` exit 0；
  - `for k in 0..3 { let g = spin_lock(&*L); let v = *g; acc += v+1 }` → acc=3（断言），不发散；
  - 说明 R19 的 `guard_depth` 按块保存/恢复对循环体正确（每轮深度 0→1→0）。
- **SL-6（静态重入）/递归**：guard 存活期内调用被 SL-3 拒绝 → **递归 `rec(n-1)`、guard 后跨 `if` 块调用 `hold()`** 均 `E-UNSUPPORTED`「SpinGuard 存活期间禁止调用（SL-3…）」；结合 R19 嵌套 `spin_lock` 负例 → **guard 存活期内无法再次 spin_lock（直接嵌套/跨函数/递归全部编译期拒绝）** → **SL-6 在当前模型下由 SL-3 覆盖**（不再单独实现；记录于报告/台账；`hold(); hold()` 顺序释放后再获取合法，见 R18）。
- **验证**：`const_static` **15 passed**（9 个 M1 测试）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info）；tests 1978→**1979**；evidence OK（**129/1983/6/1977/1979**）；无核心 `src` 改动（test-only）。

## 2. 本轮**未做** / 近似边界（M1 仍进行中；不关闭 GL-04c）
- **SL-2 强制**（guard 存活期锁不可 move）：仍未实现——**已知缺口 P-384**（v1 借用检查不拦「借用后移动整个本地」；String/Vec 同形；交 Lead/task-147 决策）。
- **`call_once`/`once_get`**（OC-1..7；S1 `FnRef`+`!is_decl`；S3 序；payload acquire 读）：未实现。**前置发现**：`once_get(&ONCE) -> Option<T>` 需 `Option<T>` 语言类型——当前 Man **无 Option 内建类型**（v2 设计签名含 Option）；实现 call_once/once_get 需先定 Option/或调整返回形态（交 Lead/task-147）。
- **ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截**：未实现（当前无 CS/ISR 内建可供检查；`#[no_alloc]` 未接入）。
- SL-3 近似：guard 仅按 `let` 绑定追踪（未绑定到 let 的 guard 表达式不追踪）；作用域=所在块（非 NLL）；`Struct(...)` 放行；`assert*`/`drop` 按调用拒。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9 → **4/4 success att1**；**R10–R14 → Windows job step 13 failure（BI 单源漂移；其余 3 job success；R15 修复前；保留不追溯）**；**R15 `e60d6bb9`（BI 修复验证）、R16 `9367a54b`、R17 `e3221cf6`、R18 `177a3da8`、R19 `4a9184ed` 仍 in_progress/queued（GitHub Windows runner 队列持续慢；R15 是否转绿仍未确认——下轮继续）**；R20 本轮 push 触发；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R20 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为 **test-only** 轮；改动：`crates/lanc/tests/const_static.rs`（新测试）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 63/63 未变（未跑重）。
- **下一步（B14-R21+）**：确认 R15–R20 CI（重点 R15 Windows step 13）；`call_once`/`once_get` 前置（Option 类型决策，交 Lead）或先做 OC 状态机/call_once 的 HIR 检查；SL-2 按 Lead 决策；ISR/CS/`#[no_alloc]`；QEMU/4 O 探针；锁窗口全量门。
