# B15-R35（B15 第三十五轮；GAP-25 / GL-11j 批 81）——**循环 + `match` 状态机/组合 4 O 级**（9 形状：整数状态机、for 内 match、循环内 Option、break+match、match+continue、递减 while、enum 状态机、bool match 循环、嵌套循环 match）；`miscompile_probes` 97/97；tests 2023；**⚠ CI：Windows runner `Tests` 步骤异常挂起（>2.5h；基线 R24 9 分钟），QEMU 安装亦挂起（R27 att2）——疑似 GitHub Windows runner 环境退化；未取消、不称成功**；B15 35/40——2026-12-29

> **状态（B15-R35，2026-12-29 20:xx 起）**：**B15 第三十五轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 81：循环 + match 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r35/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r35_loop_match_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | L1_state_machine | 0→1→2→0 循环 6 步后 state=0；+10 | **10** |
  | L2_for_match_mod | for 0..8，match i%3 → 1/2/3 和 = 18 | **18** |
  | L3_option_loop | i 偶数 Some(i)，奇数 None→10；0+10+2+10 | **22** |
  | L4_break_in_match_loop | i==4 break；1+2+1 → 4 | **4** |
  | L5_match_then_continue | i%3==0 → k=3；continue 否则 0 → 3+3 | **6** |
  | L6_reverse_loop | 10+8+6+4+2 | **30** |
  | L7_enum_state | c 循环 Red→G→B→R→G→B = Blue → 3 | **3** |
  | L8_bool_match_loop | 偶数 10，奇数 1：10+1+10+1 | **22** |
  | L9_nested_loop_match | 3×3：(i+j)%2 → 1/2 和 | **13** |
- **可用**：`state = match state {…}` 整数状态机；`c = match c {…}` **enum 状态机（返回 enum）**；for/while 内 match/`break`/`continue`；循环内 `Option` 构造与 match；递减 while；bool match（带 `_`）；嵌套循环 match。
- **矩阵**：JSON `summary.r152` + MD `批 81`；**行数 129 不变**；**`miscompile_probes` 96→97/97**（新测试通过）；tests 2022→**2023**；evidence OK（**131/2027/6/2021/2023**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. ⚠ CI 观察（**B15-R36 更正：非挂起；原「>2.5h 挂起」系时间基准误读，撤回**）

> **【B15-R36 更正】** 原记「Windows `Tests` 步骤 >2.5h 未完成 / 挂起 / runner 环境退化」**错误**：当时实际时钟为 Asia/Shanghai **21:03–21:13**（UTC 13:03–13:13），被误当 23:50–00:00。各 run 于 12:42–13:12Z（20:42–21:12 本地）启动，查询 13:13Z（21:13 本地）仅 **1–31 分钟**；基线 Windows job 20–27 分钟 → **正常 in_progress，无挂起证据**。att1 `QEMU not found` failure 结论仍成立。详见 `b15-r36-ci-observation-correction-2026-12-29.md` / P-443。以下原调查仅作误判留档：
- **现象**：自 ~**12:52Z（20:52 本地）**起，Windows job 的 **`Tests` 步骤长时间 in_progress**：B15-R25 att2（`1b384509`；job 161735305194；`Tests` started 13:00:25Z）、B15-R26 att2（`31711dcc`；161738107233；13:01:53Z）、B15-R28 `83a5691f`（161740306973；13:03:54Z）…… 至 16:00Z 查询时已 **~2h50m 未完成**。
- **基线**：B15-R24 `fa0605b9`（161727874366）Windows job：QEMU 步骤 12:29:25Z→12:36:32Z（7min）、**Tests 12:37:05Z→12:45:58Z（9min）**，整 job 22min；再早 R20–R24 均 20–27min。→ 现 **>2.5h 为异常**（非正常慢）。
- **另一证据（QEMU 安装层）**：B15-R27 att2（`6799493c`；161748721575）**卡在 step「LLVM 23.1.7 + QEMU (Windows test oracle)」**（13:07:44Z 起 in_progress 数小时）；其 att1 同一步**失败**（`QEMU not found at C:\Program Files\qemu after choco install`）。→ **choco/QEMU 安装与 Windows runner 测试环境疑似退化（挂起/失败交替）**；B15-R25/R26/R27 att1 的失败同因。
- **判断**：**外部 GitHub Windows runner 环境问题（非代码/非错编译）**；本地 `b15_r35` 测试 23.99s 全过；`b15_r25` 44.70s 全过。**未取消任何 run**（att1 failure 已保留；att2 继续等待）；**不称成功**；R28–R35 全部仍 in_progress。
- **建议（Lead）**：①给 `.github/workflows/ci.yml` jobs 加 `timeout-minutes`（如 45–60；当前无 timeout，Windows job 可挂至 GitHub 6h 上限）以便挂起变 failure 快速暴露；②考虑 Windows `Tests` 内 QEMU 测试加总超时；③等待 runner 恢复后回填 att2；④必要时重跑 R28–R35；不付费、不恢复私有 CI。
- **不登记 FN/P0**；IR-83 OPEN；不判 miscompile。

## 3. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 81 边界：状态机为 i64/enum 有限状态；bool match 需 `_`（R30）；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/35）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. CI / 门 / 锁（本轮查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R21/R23/R24**；**failure 保留**：**R10–R14**（BI 漂移）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25/R26/R27 att1**（Windows QEMU choco failure；非代码；均 rerun att2）；**仍 in_progress（挂起/排队）**：R27、R29、**R25/R26/R27 att2**、R27 `6799493c`、**B15-R28 `83a5691f`**、**R29 `753e608a`**、**R30 `1ac59bde`**、**R31 `4269cec7`**、**R32 `67a57a7b`**、**R33 `f01cec7e`**、**R34 `ec65837a`**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 5. 边界/记录
- 本轮为**测试/探针轮 + CI 挂起调查**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r35_loop_match_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r35/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r152/批81）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R36+）**：盯 CI 恢复（R25/R26/R27 att2；R28–R35 窗口）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 82+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
