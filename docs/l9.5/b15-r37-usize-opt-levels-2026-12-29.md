# B15-R37（B15 第三十七轮；GAP-25 / GL-11j 批 82）——**`usize` 算术/索引/转换 4 O 级**（9 形状：变量下标、usize 算术、usize→i64、i64→usize 下标、`Vec` 变量下标、usize 循环求和、usize 比较、usize 除、usize 移位）；`miscompile_probes` 98/98；tests 2024；**CI 回填：B15-R28 `83a5691f` → success（21:14:49 本地；启动 20:42 → 33min，正常；印证 R36 更正：非挂起）**；B15 37/40——2026-12-29

> **状态（B15-R37，2026-12-29）**：**B15 第三十七轮**（B14 40/40 收口后 D413 连续制；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**GL-04c M1：§9-2 ✅ R7；§9-4 ✅ R8；仅剩 §9-7 verify+independent+全量门+CI 4/4**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 82：`usize` 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r37/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r37_usize_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | U1_usize_index | i=3usize；a[i]=40 | **40** |
  | U2_usize_arith | 2*3+1=7 → as i64 | **7** |
  | U3_usize_to_i64 | (5usize as i64)+10 | **15** |
  | U4_i64_to_usize | x=3 as usize；a[k]=4 | **4** |
  | U5_vec_index | Vec [10,20]；v[1]=20 | **20** |
  | U6_usize_loop | while i<len 求和 1+2+3+4 | **10** |
  | U7_usize_cmp | 7usize == 7usize → 1 | **1** |
  | U8_usize_div | 100usize/7usize=14 | **14** |
  | U9_usize_shift | 1usize << 4usize=16 | **16** |
- **可用**：`usize` 变量/算术 `+ * /`、移位 `<<`、比较 `==`/`<`；**数组 `a[i]` 与 `Vec` `v[i]` 变量下标（usize）**；`i64 as usize` / `usize as i64` 显式转换；`while i < len_usize`。
- **未测**：usize 溢出/回绕、负 i64→usize 转换（可能 panic/E）、`isize`、`usize` 边界（2^64-1）。
- **矩阵**：JSON `summary.r153` + MD `批 82`；**行数 129 不变**；**`miscompile_probes` 97→98/98**（新测试通过）；tests 2023→**2024**；evidence OK（**131/2028/6/2022/2024**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:14:46`（Asia/Shanghai）= `13:14:46Z`。
- **新确认 success：B15-R28 `83a5691f` → success**（run 52297209875；updated **13:14:49Z = 21:14:49 本地**；启动 ~12:42Z/20:42 本地 → **约 33 分钟**；基线 20–27min）。→ **印证 R36 更正：此前 in_progress 是正常等待，非挂起**。
- **success 合计**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R21/R23/R24/R28**；**failure 保留**：**R10–R14**（BI 漂移）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25 `1b384509` att1**、**B15-R26 `31711dcc` att1**、**B15-R27 `6799493c` att1**（均 Windows QEMU choco failure：`QEMU not found at C:\Program Files\qemu after choco install`；非代码；均 rerun att2）；
- **仍 in_progress（正常等待）**：R27 `cd032b6d`、R29 `207cfcb8`、**R25 att2（52295739609 att=2）**、**R26 att2（52296255617 att=2）**、**R27 att2（52296740147 att=2）**、**B15-R29 `753e608a`**、**B15-R30 `1ac59bde`**、**B15-R31 `4269cec7`**、**B15-R32 `67a57a7b`**、**B15-R33 `f01cec7e`**、**B15-R34 `ec65837a`**、**B15-R35 `69cf325b`**；**B15-R37 `local` 提交后 queued**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 3. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 82 边界：usize 溢出/负 cast/`isize` 未测；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/37）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r37_usize_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r37/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r153/批82）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R38+）**：回填 CI（**R25/R26/R27 att2；R29–R35；R27/R29**）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 83+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
