# B15-R33（B15 第三十三轮；GAP-25 / GL-11j 批 79）——**定宽整数类型 4 O 级**（9 形状：i32 加、u64 乘、u8→i64、i32→i64、u32 混合、u64 移位、i16、i8、u16）；`miscompile_probes` 95/95；tests 2021；B15 33/40——2026-12-29

> **状态（B15-R33，2026-12-29 20:xx 起）**：**B15 第三十三轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 79：定宽整数类型 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r33/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r33_int_widths_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | I1_i32_add | 5i32 + 3i32 → as i64 | **8** |
  | I2_u64_mul | 6u64 * 7u64 | **42** |
  | I3_u8_cast | 200u8 as i64 | **200** |
  | I4_i32_to_i64 | (100i32+23i32) as i64 | **123** |
  | I5_u32_ops | 10u32*3u32+1u32 | **31** |
  | I6_u64_shift | 1u64 << 5u64 | **32** |
  | I7_i16 | 20i16+22i16 | **42** |
  | I8_i8 | 10i8+20i8 | **30** |
  | I9_u16 | 30u16+12u16 | **42** |
- **可用**：`i8`/`i16`/`i32`/`i64` 与 `u8`/`u16`/`u32`/`u64` 定宽整数；对应后缀字面量（`5i32`、`200u8`、`6u64`、`20i16`、`10i8`、`30u16`）；算术 `+ *`、移位 `<<`、除 `/`；显式 `as i64` 转换。u64 除另验（I10 `100u64/7u64`→14，未入 9 形）。
- **未测**：溢出/回绕边界、有符号/无符号混合、无 cast 隐式混算（预计 E-TYPE-MISMATCH，未验证）、`usize/isize` 边界。
- **矩阵**：JSON `summary.r150` + MD `批 79`；**行数 129 不变**；**`miscompile_probes` 94→95/95**（新测试通过）；tests 2020→**2021**；evidence OK（**131/2025/6/2019/2021**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 79 边界：溢出/回绕/混算未测；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/33）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R21/R23/R24**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25 `1b384509` att1** 与 **B15-R26 `31711dcc` att1**（均 Windows job step「LLVM 23.1.7 + QEMU (Windows test oracle)」failure：`QEMU not found at C:\Program Files\qemu after choco install`；各三 Linux job success；**非代码**；**均 rerun → att2 in_progress**）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、**R25 att2（run 52295739609 att=2）**、**R26 att2（run 52296255617 att=2）**、R27 `6799493c`、**B15-R28 `83a5691f`**、**B15-R29 `753e608a`**、**B15-R30 `1ac59bde`**、**B15-R31 `4269cec7`**、**B15-R32 `67a57a7b`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r33_int_widths_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r33/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r150/批79）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R34+）**：回填 CI（**R25/R26 att2、R28、R27、R29、R30、R31、R32、R33**）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 80+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
