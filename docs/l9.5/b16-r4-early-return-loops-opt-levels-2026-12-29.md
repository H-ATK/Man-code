# B16-R4（B16 第四轮；GAP-25 / GL-11j 批 87）——**早返回 / 嵌套循环 break/continue 4 O 级**（9 形状：while 早返回、for 早返回、嵌套 while 早返回、内层 break、嵌套 continue、gcd 循环、多早返回、for continue 奇数和、嵌套 break+continue；**首次运行瞬态 lld-link permission denied（lanc-30152；同 R18/R34）重跑全过**）；`miscompile_probes` 103/103；tests 2029；**CI 回填：B15-R27 `6799493c` att2 → success（R25/R26/R27 att2 均 success；B15 success 30 轮）**；B16 4/40——2026-12-29

> **状态（B16-R4，2026-12-29）**：**B16 第四轮**（B15 40/40 收口后 D413 连续制；goal active）；**B15 40/40 收口（clean 0/40；CI 未 4/4 → M1 未达退出标准）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 87：早返回 / 嵌套循环 break/continue 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b16r4/`**（9 `.man` + README）；新测试 `miscompile_probes::b16_r4_early_return_loops_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | E1_early_while | find(10)：i*i>10 首见 i=4 | **4** |
  | E2_early_for | for i 0..10；i==5 → return 50 | **50** |
  | E3_return_nested | 嵌套 while；i*j==2 → i=1,j=2 → 12 | **12** |
  | E4_break_inner | 每外轮内层 j 0,1 → +2 ×4 | **8** |
  | E5b_continue_nested | 内层 j=2 continue；每外轮 +2 ×4 | **8** |
  | E7_gcd | gcd(48,18)=6（while + % + 交换） | **6** |
  | E8_two_returns | sign(-5)+10=9 | **9** |
  | E10_continue_for | for 0..6 奇数和 1+3+5 | **9** |
  | E11_nested_break_continue | i==3 continue；内层 j 1,2,3 → +3 ×4 | **12** |
- **可用**：while/for 内 `return` 早返回（含函数内、嵌套循环内）；嵌套 while 内层 `break`/`continue`；`for _i in 0..4`（`_` 前缀避免 W-UNUSED-VARIABLE）；`continue` 跳过；**外层 break 用标志变量**（E9 另验 4，未入 9 形）；`gcd` 的 while+`%` 交换。
- **⚠ 瞬态构建失败（第 2 次同路径；非错编译；不登记 FN/P0）**：首次运行 `b16_r4` 测试遇 `lld-link: error: failed to write output '…\Temp\lanc-30152\a.out': permission denied`（**同一 `lanc-30152`**，同 R18、R34）→ 重跑 24.06s 全过。→ **同一临时目录 `lanc-30152` 反复出现**：疑似该 temp 目录内 `a.out` 被残留进程/句柄锁住；重跑（锁释放后）成功。记录为环境瞬态；累计：R2、R18、R19-C9、R34、R4。
- **矩阵**：JSON `summary.r158` + MD `批 87`；**行数 129 不变**；**`miscompile_probes` 102→103/103**（新测试通过）；tests 2028→**2029**；evidence OK（**131/2033/6/2027/2029**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:36:33`（Asia/Shanghai）。
- **🎉 新确认 success：B15-R27 `6799493c` att2 → success**（run 52296740147 att=2；updated 13:35:31Z）。→ **R25/R26/R27 三次 att1 Windows QEMU choco failure 的免费 rerun att2 全部 success**（att1 failure 保留、不追溯；att2 成功记 att2；同 B13 R35 先例）。
- **B15 success 30 轮**：R2–R5、R7–R9、R11–R21、**R23–R27**、**R28–R34**；**failure 保留**：B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`；
- **仍 in_progress（正常等待）**：**B15-R35 `69cf325b`**、**B15-R37 `2ff46224`**、**B15-R38 `5206020b`**、**B16-R1 `663a30df`**、**B16-R2 `33dfffb0`**、**B16-R3 `64f34d1e`**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；**B16-R4 提交后 queued**；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/4；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 87 边界：无带标签 break（语言无标签）；外层 break 用标志变量；未新增语言特性。
- 全量门未跑 → **B16 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b16_r4_early_return_loops_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b16r4/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r158/批87）、B16 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B16-R5+）**：回填 CI（**R35、R37–R38、B16-R1–R3**）；**锁窗口全量门**；GL-11j 批 88+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
