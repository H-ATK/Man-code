# B14-R18（B14 第十八轮；task-147 GL-04c M1）——SL-2 边界探查（**test-only**）：**已知缺口——guard 存活期移动 `lock` 当前不被拒**（v1 借用检查不拦「借用后移动整个本地」，String/Vec 同形；非 SpinLock 专属）；允许形态（先释放再 move / move 后加锁 / 两次经函数获取）已验证；B14 18/40——2026-12-28

> **状态（B14-R18，2026-12-29 07:4x）**：**B14 第十八轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16、R17；SL-2 未强制）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（test-only：SL-2 边界探查 + 关键发现）
- **新测试** `crates/lanc/tests/const_static.rs::gl04c_m1_sl2_borrow_move_boundaries`。
- **⚠ 已知缺口（未修；如实记录；交 Lead/task-147）**：
  - `let l = spin_new(1u64); let g = spin_lock(&l); let l2 = l; let v = *g` 当前 **`--check` 通过**（`--run` 得 1）——**guard 存活期间移动 lock 不被拒**；
  - 一般形态同样通过：`let r: &SpinLock<u64> = &l; let l2 = l` ✓；以及 **String/Vec 同形**（`let r: &String = &x; let y: String = x` ✓）→ **v1 借用检查不拦「借用后移动整个本地」**（不是 SpinLock 专属；与 KNOWN_PITFALLS 中「`&b.s` 借用期间移出 `b.s` 会报」不同——整本地 move 不被拦）。
  - 结论：**SL-2「lock 在 guard 存活期间不可 move/重新初始化」当前未强制**；M1 不可宣称 SL-2 完整/安全。本轮**不改**一般借用规则（影响面大，可能误伤既有 NLL 风格代码/大量测试；须 Lead 决策是否作为 borrow 专项修复）。
  - 测试以「已知缺口」钉住现状：`assert!(ok)` + 注释「修复后应改为 `!ok`」；另有一般 String 形态断言（钉一般性）。
- **允许且已验证**（同测试 `--run` exit 0，经断言）：
  - 经函数借用后 move：`let r = hold(&l); let l2 = l; let r2 = hold(&l2)` → 1+1=2；
  - move 后加锁：`let l3 = spin_new(7); let l4 = l3; hold(&l4)` → 7；
  - 同函数两次经函数获取（先 drop→release）：`hold(&l5); hold(&l5)` → 7+7=14（不死锁）。
- **验证**：`const_static` **13 passed**（7 个 M1 测试）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info）；tests 1976→**1977**；evidence OK（**129/1981/6/1975/1977**）；无核心 `src` 改动（test-only）。

## 2. 本轮**未做**（M1 仍进行中；不关闭 GL-04c）
- **SL-2 强制**（guard 存活期锁不可 move）：未实现（见上；一般 borrow 规则缺口）。
- **SL-3 guard 内禁调用/分配/嵌套/CS**：未实现。
- **SL-6 静态同上下文重入禁令**：未实现（同上下文两次 spin_lock 会真自旋死锁）。
- **`call_once`/`once_get`**（OC-1..7；S1 `FnRef`+`!is_decl`；S3 序；payload acquire 读）：未实现。
- **ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截**：未实现。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9 → **4/4 success att1**；**R10 `32f2d220`、R11 `c462c129`、R12 `f2b9f61d`、R13 `b2c29972` → Windows job step 13 failure（BI 单源漂移；其余 3 job success；保留不追溯；R15 修复）**；**R14 `503439bd`、R15 `e60d6bb9`（BI 修复验证）、R16 `9367a54b`、R17 `e3221cf6` 仍 in_progress/queued（Windows runner 慢；仍未确认 R15 是否转绿——下轮继续确认）**；R18 本轮 push 触发；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R18 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为 **test-only** 轮；改动：`crates/lanc/tests/const_static.rs`（新测试）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 63/63 未变（未跑重）；BI 未变（contract-bi 已验 PASS）。
- **需 Lead 决策**：SL-2 强制是否作为 borrow 检查器专项（「借用后移动整个本地」缺口，String/Vec/SpinLock 通用；修复需评估既有测试/NLL 行为）；**或**在 M1 文档把 SL-2 降低为已知未强制（不关闭 GL-04c、不称安全）。
- **下一步（B14-R19+）**：确认 R14–R18 CI（重点 R15 Windows step 13）；讨论/尝试 SL-2 强制或转 SL-3 效果禁令 / `call_once`/`once_get`；锁窗口全量门；CI 回填。
