# B15-R12（B15 第十二轮；GAP-25 / GL-11j 批 59）——**方法组合 4 O 级**（9 形状：`&mut self` 方法调另一方法、方法返回新 struct、`&self` 调 `&self`、struct 含 `Vec` 字段 push/sum、`with` 链、方法参数为另一 struct、元组 struct `prod`/`swap`；**记录：递归 `Box<List>`/`Box<Tree>` 不支持**）；`miscompile_probes` 75/75；tests 2001；B15 12/40——2026-12-29

> **状态（B15-R12，2026-12-29 19:4x 起）**：**B15 第十二轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；asm R8；审计 R6；中期盘点 R10）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 59：方法组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r12/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r12_method_composition_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_add2 | Counter(0) add 3 + add2(2) → n=7 | **7** |
  | M2_with | Counter(10).with(5) → 15 | **15** |
  | M3_twice | Counter(21).twice = get+get | **42** |
  | M4_buf | Buf(Vec) push 2,5,7 → sum | **14** |
  | M5_add_returns_struct | (1+2+4)=7 + with(10)=17 → 24 | **24** |
  | M6_nested_method_self | 100 → with(1) → 101 → with(2) → 103 | **103** |
  | M7_plus_other | Counter(10).plus(Counter(7)) | **17** |
  | M8_pair_prod | Pair(2,3).prod | **6** |
  | M11_pair_swap | Pair(2,9).swap → 9*10+2 | **92** |
- **记录（不支持；未入 4 O 套件）**：**递归 `Box<List>`/`Box<Tree>`**（`enum List { Cons(i64, Box<List>), Nil }`）→ E-UNSUPPORTED「`Box<T>` 暂不支持元素 `List`：元素不能含引用/裸指针/函数指针/切片/闭包/令牌/原子/共享单元（生命周期与别名追踪后续轮）」——**Box 递归数据类型暂不可用**。
- **矩阵**：JSON `summary.r130` + MD `批 59`；**行数 129 不变**；**`miscompile_probes` 74→75/75**（新测试通过）；tests 2000→**2001**；evidence OK（**131/2005/6/1999/2001**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 59 边界：递归 Box 数据类型不支持；trait 默认方法/关联函数不支持（R9 记录）；`move` 闭包不支持（R11 记录）；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/12）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **新确认 success：B15-R2 `a80b29cb`**（B15 首个成功轮；上轮确认）；**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R3 `19b0e8d7`、B15-R4 `a5f44d70`、B15-R5 `2c1159d0`、B15-R7 `460a9739`、B15-R8 `da1f1e91`、B15-R9 `a0869353`、**B15-R11 `efd3546e`**；R37/R40/B15-R1/R6/R10 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r12_method_composition_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r12/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r130/批59）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R13+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 60+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
