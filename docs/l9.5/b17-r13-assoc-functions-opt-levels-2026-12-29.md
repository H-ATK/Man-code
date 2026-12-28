# B17-R13（B17 第十三轮；GAP-25 / GL-11j 批 102）——**关联函数（无 `self` 的 `P::fn`）+ 方法链 4 O 级**（9 形状：`P::zero()+5`、`P::new(3).sum()`、`P::new(4).sum()+10`、`P::plus(5)` 内部调 `P::base()`、`P::from_sum(3,4)` 字段、`P::is_even(4)`、`P::total(v)` Vec 参数、loop 内 `P::new(i).sum()`、`P::from_sum(1,2).sum()`）；`miscompile_probes` 118/118；tests 2044；B17 13/40——2026-12-29

> **状态（B17-R13，2026-12-29）**：**B17 第十三轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 102：关联函数 `P::fn` + 方法链 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r13/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r13_assoc_functions_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | A1_zero | `P::zero() + 5` | **5** |
  | A2_new_sum | `P::new(3)` → `p.sum()` | **9** |
  | A3_make_chain | `P::new(4).sum() + 10` | **22** |
  | A5_plus_base | `P::plus(5)` 内部调 `P::base()` | **15** |
  | A6_from_sum | `P::from_sum(3,4)` → `q.x*10+q.y` | **82** |
  | A7_is_even | `P::is_even(4)` → 1 | **1** |
  | A8_total_vec | `P::total(v)`（Vec 参数求和） | **6** |
  | A9_loop_new | while 内 `P::new(i).sum()`（i=1..3） | **18** |
  | A10_nested_chain | `P::from_sum(1,2).sum()` | **5** |
- **可用**：`impl P { fn zero() i64 {…} }` 以 **`P::zero()`** 调用（无 `self` 关联函数）；`P::new(x) -> P` 返回结构体后接方法链（`P::new(4).sum()`）；关联函数内部调另一关联函数（`P::base()`）；关联函数带 `Vec<i64>` 参数；关联函数返回 `bool` 用于 if；循环内调用关联函数。
- **签名记录**：关联函数无 `self` 形参；`fn new(x: i64) P { return P(x, x * 2i64) }`；调用形如 `P::new(3i64)`（`Struct::fn` 路径）。
- **矩阵**：JSON `summary.r173` + MD `批 102`；**行数 129 不变**；**`miscompile_probes` 117→118/118**（新测试通过）；tests 2043→**2044**；evidence OK（**131/2048/6/2042/2044**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 22:47:35–22:49:32`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B17 success 2 轮（R1 `b6ad95f6`、R3 `b5e744fa`）**；**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R5 `1997e1fa`**（52314405268；22:23 起 ~26min）、**B17-R6 `e4b3b2bb`**（52315010638）、**B17-R7 `2e5f5107`**（52315570561）、**B17-R8 `337d461b`**（52316184075）、**B17-R9 `ea1967db`**（52317008534）、**B17-R10 `403aecc5`**（52317532798）、**B17-R11 `6b83718e`**（52318160968）、**B17-R12 `801d6494`**（52318707964）；**B17-R13 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/13；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 102 边界：struct 关联函数 + 方法链；enum 关联函数、泛型关联函数未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r13_assoc_functions_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r13/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r173/批102）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R14+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（B17-R5–R13）；**锁窗口全量门**；GL-11j 批 103+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
