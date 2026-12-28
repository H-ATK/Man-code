# B15-R29（B15 第二十九轮；GAP-25 / GL-11j 批 75）——**普通函数递归 4 O 级**（9 形状：fact、fib 双递归、gcd、sum_to、pow、ack 嵌套递归、hanoi、互递归 is_even↔is_odd、递归数组求和；对照 R12：递归 `Box<List>`/`Box<Tree>` 枚举不支持、普通函数递归可用）；`miscompile_probes` 91/91；tests 2017；B15 29/40——2026-12-29

> **状态（B15-R29，2026-12-29 20:xx 起）**：**B15 第二十九轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 75：普通函数递归 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r29/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r29_recursion_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | R1_fact | fact(5) | **120** |
  | R2_fib | fib(10)（双递归） | **55** |
  | R3_gcd | gcd(48,18) | **6** |
  | R4_sum_to | sum_to(10) | **55** |
  | R5_pow | pow(3,5) | **243** |
  | R6_ack | ack(2,3)（嵌套递归） | **9** |
  | R7_hanoi | hanoi(4)=2^4-1 | **15** |
  | R8_mutual | is_even(10) && is_odd(7) → 10 | **10** |
  | R9_rec_array_sum | 递归 sum_arr([1,2,3,4],4) | **10** |
- **可用**：普通函数自递归（单/双/嵌套调用）、互递归（is_even↔is_odd）、按值传数组递归、递归返回 bool/i64。
- **对照 R12 记录**：**递归 `Box<List>`/`Box<Tree>` 枚举（堆递归数据结构）不支持**；此处为普通函数递归，可用。
- **矩阵**：JSON `summary.r146` + MD `批 75`；**行数 129 不变**；**`miscompile_probes` 90→91/91**（新测试通过）；tests 2016→**2017**；evidence OK（**131/2021/6/2015/2017**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 75 边界：递归深度小（fact 5/fib 10/ack(2,3)）；堆递归数据结构仍不支持（R12）；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/29）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R20**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25 `1b384509` att1** 与 **B15-R26 `31711dcc` att1**（均 Windows job step「LLVM 23.1.7 + QEMU (Windows test oracle)」failure：`QEMU not found at C:\Program Files\qemu after choco install`；各三 Linux job success；**非代码**；**均已 rerun → att2 进行中/queued**）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R21 `db5084da`、R23 `4dbf1bf2`、R24 `fa0605b9`、R26 `31711dcc`、R27 `6799493c`、**B15-R28 `83a5691f`**、**B15-R25 att2（run 52295739609 att=2）**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **⚠ 新增 CI 失败调查（B15-R26 `31711dcc` att1 → failure；非代码）**：run `52296255617`——linux-full / ubuntu-latest / ubuntu-24.04-arm 三 job **success**；**test(windows-latest) failure 于 step「LLVM 23.1.7 + QEMU (Windows test oracle)」**，annotations：`Process completed with exit code 1.` + **`QEMU not found at C:\Program Files\qemu after choco install`**（与 B15-R25 att1 同因；choco/QEMU 安装失败）。→ **同因 infra failure，非代码/非错编译**；已 `rerun-failed-jobs`（201）→ **att2 queued**；att1 failure 保留、不追溯、不称成功。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r29_recursion_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r29/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r146/批75）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R30+）**：回填 CI（**R25 att2 / R28 / R27 / R26 / R24 / R23 / R21 / R29**）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 76+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
