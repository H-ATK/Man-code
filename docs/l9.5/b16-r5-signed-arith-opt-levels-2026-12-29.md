# B16-R5（B16 第五轮；GAP-25 / GL-11j 批 88）——**有符号除法/取余/负数运算 4 O 级**（9 形状：`-7/2`、`-7%2`、`7/-2`、`-7/-2`、`-9%3`、`-10/3`、`(-5)*(-3)`、`-2<1`、`(-1)+(-1)`）；`miscompile_probes` 104/104；tests 2030；B16 5/40——2026-12-29

> **状态（B16-R5，2026-12-29）**：**B16 第五轮**（B15 40/40 收口后 D413 连续制；goal active）；**B15 40/40 收口（clean 0/40；CI 未 4/4 → M1 未达退出标准）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 88：有符号除法/取余/负数运算 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b16r5/`**（9 `.man` + README）；新测试 `miscompile_probes::b16_r5_signed_arith_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | D1_neg_div | -7/2 = -3（向零截断）；+10 | **7** |
  | D2_neg_mod | -7%2 = -1（随被除数）；+10 | **9** |
  | D3_pos_negdiv | 7/-2 = -3；+10 | **7** |
  | D4_neg_negdiv | -7/-2 = 3 | **3** |
  | D5_neg_mod3 | -9%3 = 0；+5 | **5** |
  | D6_neg_div3 | -10/3 = -3；+10 | **7** |
  | D7_neg_mul | (-5)*(-3)=15 | **15** |
  | D8_neg_cmp | -2<1 → 1 | **1** |
  | D9_neg_add | -1+-1=-2；+10 | **8** |
- **语义实测**：**除法向零截断**（-7/2=-3、7/-2=-3、-10/3=-3、-7/-2=3）；**`%` 符号随被除数**（-7%2=-1、-7%-2=-1、-9%3=0）；负数一元/括号/比较/乘法/加法正常；`-7%-2` 另验 9（未入 9 形）。
- **未测**：`i64::MIN / -1` 溢出、除零陷阱、`%` 除零；不宣称全边界语义。
- **矩阵**：JSON `summary.r159` + MD `批 88`；**行数 129 不变**；**`miscompile_probes` 103→104/104**（新测试通过）；tests 2029→**2030**；evidence OK（**131/2034/6/2028/2030**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:41:52`（Asia/Shanghai）。**本轮无新 CI 变化**：B15 success 30 轮（R2–R5、R7–R9、R11–R21、R23–R27、R28–R34；R25/R26/R27 att2）；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco failure；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress（正常等待）**：**B15-R35 `69cf325b`**（21:12 本地起 ~30min）、**B15-R37 `2ff46224`**、**B15-R38 `5206020b`**、**B16-R1 `663a30df`**、**B16-R2 `33dfffb0`**、**B16-R3 `64f34d1e`**、**B16-R4 `20785ea8`**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；**B16-R5 提交后 queued**；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/5；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 88 边界：i64 有符号除法/取余/负数运算；未测 MIN/-1 溢出与除零陷阱。
- 全量门未跑 → **B16 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b16_r5_signed_arith_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b16r5/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r159/批88）、B16 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B16-R6+）**：回填 CI（**R35、R37–R38、B16-R1–R4**）；**锁窗口全量门**；GL-11j 批 89+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
