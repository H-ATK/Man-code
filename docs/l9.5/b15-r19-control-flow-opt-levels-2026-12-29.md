# B15-R19（B15 第十九轮；GAP-25 / GL-11j 批 66）——**控制流组合 4 O 级**（9 形状：`while`+`continue`、`loop`+`break`、嵌套 `for` 搜索+break、`for`+break、嵌套 `while`+break、循环内 early return、`for`+`continue`、嵌套 `while`+continue+break、`while &&`；**记录：`if` 表达式不支持；C9 首次 -O2 rc=1 系瞬态（复跑全 8）**）；`miscompile_probes` 82/82；tests 2008；B15 19/40——2026-12-29

> **状态（B15-R19，2026-12-29 19:5x 起）**：**B15 第十九轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；QEMU 单核 4 O R7；asm R8；审计 R6；中期盘点 R10）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 66：控制流组合 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r19/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r19_control_flow_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | C1_while_continue | 1..10 奇数和（continue 跳偶数） | **25** |
  | C2_loop_break | loop 累计 1..4 到 i==5 break | **10** |
  | C3_nested_for_search | i*4+j==7 → i=1,j=3 → 13（内层 break） | **13** |
  | C4_for_break | for 0..10，i==6 break | **15** |
  | C5_nested_while_break | 3×每轮 2 次（j==2 break） | **6** |
  | C6_early_return | f(10): 首个 i*i>20 → i=5 | **5** |
  | C8_for_continue | 0..10 中 3 的倍数 0+3+6+9 | **18** |
  | C9_nested_while_continue | 4×每轮 2 次（j==2 continue; j==4 break） | **8** |
  | C10_while_and | while i<10 && s<20：1..6 和 | **21** |
- **记录（不支持）**：**`if` 作为表达式**（`let x = if b { 10 } else { 20 }`）→ E-PARSE-EXPR（`if` 仅语句/块；需 `let mut x = …; if b { x = 10 } else { x = 20 }`）。
- **⚠ 瞬态 rc=1 复现（非错编译；不登记 FN）**：C9 首次探测在 `-O2` 返回 1；**复跑 `-O0/-O1/-O2/-O3/-Os` 各 4 次全部 8、stderr 空** → 判定瞬态（同 R2 `-Os` 一次 rc=1、R18 `lld-link permission denied`；均系 `--run` 临时构建/链接失败）。**累计 3 次瞬态类同观测**；后续 probe 已捕获 stderr 以区分。
- **矩阵**：JSON `summary.r137` + MD `批 66`；**行数 129 不变**；**`miscompile_probes` 81→82/82**（新测试通过）；tests 2007→**2008**；evidence OK（**131/2012/6/2006/2008**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 66 边界：`if` 表达式不支持；`continue`/`break` 仅当前层循环（无标签）；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/19）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`**、**B15-R3 `19b0e8d7`**、**B15-R4 `a5f44d70`**、**B15-R5 `2c1159d0`**、**B15-R7 `460a9739`**、**B15-R8 `da1f1e91`**、**B15-R9 `a0869353`**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R11 `efd3546e`、B15-R12 `f903e633`、B15-R13 `abfec8cb`、B15-R14 `431efae0`、B15-R15 `d400ef64`、B15-R16 `3895aa95`、B15-R17 `9132215c`、**B15-R18 `5cd23bef`**；R37/R40/B15-R1/R6/R10 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r19_control_flow_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r19/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r137/批66）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R20+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 67+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
