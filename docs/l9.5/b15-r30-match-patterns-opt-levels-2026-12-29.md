# B15-R30（B15 第三十轮；GAP-25 / GL-11j 批 76）——**match 进阶 4 O 级**（9 形状：负整数字面量、返回 tuple/struct、arm 调用函数、嵌套 match、enum、负值、bool 需 `_`、char 字面量；**记录：bool match 不写 `_` → E-MATCH-NON-EXHAUSTIVE；String 不能作 match 对象 → E-TYPE-MISMATCH**）；`miscompile_probes` 92/92；tests 2018；B15 30/40——2026-12-29

> **状态（B15-R30，2026-12-29 20:xx 起）**：**B15 第三十轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 76：match 进阶 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r30/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r30_match_patterns_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | Q1_match_neg | f(0)=22；-1→11；_→33；22-1 | **21** |
  | Q3_match_tuple_ret | match 返回 (3,4) → 3*10+4 | **34** |
  | Q4_match_arm_call | arm 调 `twice(x)`=12 | **12** |
  | Q5_match_nested | 嵌套 match → 300 (mod 256 = 44) | **44** |
  | Q6_match_enum_arm_expr | enum match Green→2 → 2*10+1 | **21** |
  | Q7_match_neg_val | x=-5 → -5 字面量 → 7 | **7** |
  | Q2b_match_bool | bool match `true => 10, _ => 20` | **10** |
  | Q9_match_char | char `'a'` → 1 → 1*10+1 | **11** |
  | Q11_match_struct_ret | match 返回 `P(1,2)` → 1*10+2 | **12** |
- **可用**：负整数字面量模式；match 返回 tuple/struct；arm 调用函数；嵌套 match 表达式；enum 穷尽/带 `_`；char 字面量模式；bool 带 `_`；`match` 作赋值 RHS（M15=20 另验）；enum 带 `_` 通配（Q10=19 另验）。
- **不支持/限制（记录；未入套件）**：**bool match 不写 `_` → E-MATCH-NON-EXHAUSTIVE**（「字面量模式必须带 `_ => ...` 兜底（整数/char 无法静态穷尽；bool 也先要求 `_`）」——`match b { true => 10, false => 20 }` 报错，需 `_`）；**String 不能作 match 对象** → E-TYPE-MISMATCH（「match 的对象必须是枚举，或整数/bool/char（字面量模式）」）；match 分支体不能是块/return（R27）。
- **矩阵**：JSON `summary.r147` + MD `批 76`；**行数 129 不变**；**`miscompile_probes` 91→92/92**（新测试通过）；tests 2017→**2018**；evidence OK（**131/2022/6/2016/2018**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 76 边界：bool/char 需 `_`；String 不可 match；match arm 仅单表达式（R27）；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/30）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R21**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25 `1b384509` att1** 与 **B15-R26 `31711dcc` att1**（均 Windows job step「LLVM 23.1.7 + QEMU (Windows test oracle)」failure：`QEMU not found at C:\Program Files\qemu after choco install`；各三 Linux job success；**非代码**；**均 rerun → att2 in_progress**）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R23 `4dbf1bf2`、R24 `fa0605b9`、**R25 att2（run 52295739609 att=2）**、**R26 att2（run 52296255617 att=2）**、R27 `6799493c`、**B15-R28 `83a5691f`**、**B15-R29 `753e608a`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r30_match_patterns_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r30/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r147/批76）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R31+）**：回填 CI（**R25/R26 att2、R28、R27、R24、R23、R29**）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 77+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
