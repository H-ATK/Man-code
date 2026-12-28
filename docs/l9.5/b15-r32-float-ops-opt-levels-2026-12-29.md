# B15-R32（B15 第三十二轮；GAP-25 / GL-11j 批 78）——**`f64` 浮点运算 4 O 级**（9 形状：加、乘、除、比较、int→f64 转换、struct 字段、括号混合、减、负；`as i64` 截断向零）；`miscompile_probes` 94/94；tests 2020；B15 32/40——2026-12-29

> **状态（B15-R32，2026-12-29 20:xx 起）**：**B15 第三十二轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 78：`f64` 浮点 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r32/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r32_float_ops_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | F1_f64_add | 1.5+2.5=4.0 → as i64 | **4** |
  | F2_f64_mul | 3.0*2.0=6.0 | **6** |
  | F3_f64_div | 7.0/2.0=3.5 → as i64（截断） | **3** |
  | F4_f64_cmp | 1.5 < 2.5 → 1 | **1** |
  | F5_f64_from_int | 4 as f64 * 1.5 = 6.0 | **6** |
  | F6_f64_struct | P{1.5,2.5} → 4.0 | **4** |
  | F7_f64_rec | (0.25+0.5)*4.0 = 3.0 | **3** |
  | F8_f64_sub | 10.0-3.5=6.5 → as i64 | **6** |
  | F9_f64_neg | 0.0-2.5+10.0=7.5 → as i64 | **7** |
- **可用**：`f64` 字面量（`1.5f64`）；`+ - * /`；比较 `<`；`as i64`（**截断向零**：3.5→3、6.5→6、7.5→7）；`i64 as f64`；f64 作 struct 字段；括号混合表达式。
- **未测**：NaN/Inf、f32、浮点除法异常、负数 `as i64` 反向截断、精度边界；不宣称 IEEE 全语义。
- **矩阵**：JSON `summary.r149` + MD `批 78`；**行数 129 不变**；**`miscompile_probes` 93→94/94**（新测试通过）；tests 2019→**2020**；evidence OK（**131/2024/6/2018/2020**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 78 边界：仅普通 f64 值域/有限值；NaN/Inf/f32 未测；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/32）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R21/R23/R24**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25 `1b384509` att1** 与 **B15-R26 `31711dcc` att1**（均 Windows job step「LLVM 23.1.7 + QEMU (Windows test oracle)」failure：`QEMU not found at C:\Program Files\qemu after choco install`；各三 Linux job success；**非代码**；**均 rerun → att2 in_progress**）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、**R25 att2（run 52295739609 att=2）**、**R26 att2（run 52296255617 att=2）**、R27 `6799493c`、**B15-R28 `83a5691f`**、**B15-R29 `753e608a`**、**B15-R30 `1ac59bde`**、**B15-R31 `4269cec7`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r32_float_ops_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r32/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r149/批78）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R33+）**：回填 CI（**R25/R26 att2、R28、R27、R29、R30、R31**）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 79+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
