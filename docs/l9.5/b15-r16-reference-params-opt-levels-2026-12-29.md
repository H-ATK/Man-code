# B15-R16（B15 第十六轮；GAP-25 / GL-11j 批 63）——**引用参数与可变借用 4 O 级**（9 形状：`&mut i64` 递增/带增量、`&mut S` 字段修改、`&i64` 读取、`&mut` 重借用、双 `&mut` 交换、`&S` 读、`&mut s.n` 字段借用、嵌套 `&mut` 传递；**记录：`&mut [i64;4]` 内下标访问不支持**）；`miscompile_probes` 79/79；tests 2005；B15 16/40——2026-12-29

> **状态（B15-R16，2026-12-29 19:5x 起）**：**B15 第十六轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；asm R8；审计 R6；中期盘点 R10）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 63：引用参数与可变借用 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r16/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r16_reference_params_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | R1_inc | x=5; inc(&mut x) ×2 → 7 | **7** |
  | R2_addv | x=10; addv(&mut x,7) → 17 | **17** |
  | R3_bump | S(3); bump 4,5 → 12 | **12** |
  | R4_sumref | x=9; sumref(&x)+sumref(&x) → 18 | **18** |
  | R5_reborrow | r=&mut x; addv(r,4); addv(r,5) → 10 | **10** |
  | R7_two_mut | swap2(&mut a,&mut b): a=1,b=2 → 21 | **21** |
  | R9_ref_struct | S(13) 经 &S 读 → 13 | **13** |
  | R10_field_mut | &mut s.n: 1+5 → 6 | **6** |
  | R11_outer | outer(&mut s,2)→ bump×2 → 4 | **4** |
- **记录**：`&mut T` 参数 + `*p = *p + d` 解引用赋值可用；`&mut s.n` 字段可变借用可用；`&mut` 重借用（r 传两次）可用；嵌套函数传 `&mut` 可用；**`&mut [i64;4]` 内下标访问不支持**（E-TYPE-MISMATCH「只有数组、切片和 Vec 能下标访问」；R6 未入套件）。
- **矩阵**：JSON `summary.r134` + MD `批 63`；**行数 129 不变**；**`miscompile_probes` 78→79/79**（新测试通过）；tests 2004→**2005**；evidence OK（**131/2009/6/2003/2005**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 63 边界：`&mut [i64;4]` 下标不支持（需解引用或改用局部数组）；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/16）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`**、**B15-R3 `19b0e8d7`**、**B15-R4 `a5f44d70`**、**B15-R5 `2c1159d0`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R7 `460a9739`、B15-R8 `da1f1e91`、B15-R9 `a0869353`、B15-R11 `efd3546e`、B15-R12 `f903e633`、B15-R13 `abfec8cb`、B15-R14 `431efae0`、**B15-R15 `d400ef64`**；R37/R40/B15-R1/R6/R10 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r16_reference_params_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r16/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r134/批63）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R17+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 64+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
