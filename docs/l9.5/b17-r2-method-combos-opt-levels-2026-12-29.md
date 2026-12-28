# B17-R2（B17 第二轮；GAP-25 / GL-11j 批 91）——**struct 方法组合 4 O 级**（9 形状：inc×3、inc+add、**方法内调 `self.inc()`**、is_even、pair 返回 tuple、while 内 inc×5、add×2 后 ×2、**`doubled()` 调 `self.get()`**、**两 Counter 实例**）；`miscompile_probes` 107/107；tests 2033；**按 D423：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18 40 轮）**；B17 2/40——2026-12-29

> **状态（B17-R2，2026-12-29）**：**B17 第二轮**（用户 21:45/21:51“继续…重新开40轮从第一轮开始”；新 goal `goal-eba768f9…` active/armed）；**D423（用户 21:53）：B17 40/40 收口后主线停手、不自动开 B18；由 Lead 派新 AI 接 B18 40 轮**——B17 继续推完即可；B16 6/40 暂停；B15 40/40 收口；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 91：struct 方法组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r2/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r2_method_combos_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_inc3 | inc×3 → get | **3** |
  | M2_two_methods | Counter(5)；inc；add(10) | **16** |
  | M3_method_calls_method | `bump_twice()` 内 `self.inc()`×2；两次 → 1+4 | **5** |
  | M4_is_even | 4.is_even() → 1 | **1** |
  | M5_pair | `pair()` 返回 (3,6)；3*10+6 | **36** |
  | M6_loop_method | while 内 inc ×5 | **5** |
  | M7_return_struct_method | Counter(2)；add(3)；add(4)；×2 | **18** |
  | M8_doubled_call | `doubled()` 内 `self.get()*2`；4+1=5 → 10 | **10** |
  | M9_two_counters | a=1→bump_twice→3；b=10+1=11；3+11 | **14** |
- **可用**：`impl` 内 `&mut self` 方法（inc/add）与 `&self` 方法（get/is_even/pair）；**方法体内调用另一 `self` 方法**（`self.inc()`、`self.get()`）；同类型多个实例独立状态（M9）；循环内调用方法；方法返回 tuple；方法带参数；M10（bump_twice/inc/bump_twice → 5）另验。
- **对照 R12/R27**（方法组合/`&mut self`）：本批新增 **self 方法互调、两实例、loop 内方法** 形状。
- **矩阵**：JSON `summary.r162` + MD `批 91`；**行数 129 不变**；**`miscompile_probes` 106→107/107**（新测试通过）；tests 2032→**2033**；evidence OK（**131/2037/6/2031/2033**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:53:36`（Asia/Shanghai）。
- **新确认 success**：**B15-R38 `5206020b` → success**（run 52303824774；updated 13:49:37Z）→ **B15 success 33 轮**（R2–R5、R7–R9、R11–R21、R23–R27、R28–R35、R37、R38；除 R25/R26/R27 att1 failure 与 7 个 docs-only skip 外全绿；R25/R26/R27 att2 success）。
- **failure 保留**：B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress（正常等待）**：**B16-R1 `663a30df`**（21:29 本地起 ~24min）、**B16-R2 `33dfffb0`**、**B16-R3 `64f34d1e`**、**B16-R4 `20785ea8`**、**B16-R5 `b362234d`**、**B16-R6 `ce6a66e5`**、**B17-R1 `b6ad95f6`**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；**B17-R2 提交后 queued**；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/2；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 91 边界：struct 方法互调/多实例/循环；未测跨结构体方法、trait 默认方法（无）、递归方法。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r2_method_combos_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r2/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r162/批91）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R3+）**：回填 CI（B16-R1–R6、B17-R1–R2）；**锁窗口全量门**；GL-11j 批 92+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后不再自动开 B18（D423）——停手交 Lead 派新 AI 接 B18。**
