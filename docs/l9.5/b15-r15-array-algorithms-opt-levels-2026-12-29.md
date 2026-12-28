# B15-R15（B15 第十五轮；GAP-25 / GL-11j 批 62）——**数组算法 4 O 级**（9 形状：冒泡排序、插入排序、二分查找含未命中、原地反转、max/min、计数 >5、前缀和、两有序数组合并到 Vec、回文双指针）；`miscompile_probes` 78/78；tests 2004；B15 15/40——2026-12-29

> **状态（B15-R15，2026-12-29 19:5x 起）**：**B15 第十五轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；asm R8；审计 R6；中期盘点 R10）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 62：数组算法 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r15/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r15_array_algorithms_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S1_bubble_sort | [5,2,9,1,5] 冒泡 → sum 22 + a[0]=1 | **23** |
  | S2_insertion_sort | [3,1,4,1,5,9] 插入 → sum 23 + a[0]*100 | **123** |
  | S3_binary_search | [1,3,5,7,9,11] 找 7→3，找 4→-1 → 3+10-1 | **12** |
  | S4_reverse | [1,2,3,4] 原地反转 → 4*10+1 | **41** |
  | S5_max_min | [4,9,2,7] → 9*10+2 | **92** |
  | S6_count_gt | [1,6,8,3,9,2] 中 >5 的 3 个 → 3*10+2 | **32** |
  | S7_prefix | [1,2,3,4] 前缀和 p[0]+p[3]=1+10 | **11** |
  | S8_merge | [1,3,5]+[2,4,6] 合并到 Vec → sum | **21** |
  | S10_palindrome | [1,2,3,2,1] 双指针回文 → 7（非回文 3） | **7** |
- **记录**：数组下标为 `usize`；`i as usize`/`j as i64` 显式转换；`while i < j` 双指针；`break` 在 `while` 内可用；`&&` 条件可用（S8）；`a[j+1usize]` 复合下标表达式可用。
- **矩阵**：JSON `summary.r133` + MD `批 62`；**行数 129 不变**；**`miscompile_probes` 77→78/78**（新测试通过）；tests 2003→**2004**；evidence OK（**131/2008/6/2002/2004**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 62 边界：数组长度固定（`[i64; N]`）；排序/搜索均为手写循环；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/15）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`**、**B15-R3 `19b0e8d7`**、**B15-R4 `a5f44d70`**、**B15-R5 `2c1159d0`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R7 `460a9739`、B15-R8 `da1f1e91`、B15-R9 `a0869353`、B15-R11 `efd3546e`、B15-R12 `f903e633`、B15-R13 `abfec8cb`、**B15-R14 `431efae0`**；R37/R40/B15-R1/R6/R10 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r15_array_algorithms_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r15/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r133/批62）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R16+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 63+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
