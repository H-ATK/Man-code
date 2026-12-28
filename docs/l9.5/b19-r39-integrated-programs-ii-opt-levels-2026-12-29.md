# B19-R39（B19 第三十九轮；GAP-25 / GL-11j 批 205）——**综合大程序 II（学生排名/计算器/文本统计/迷宫 BFS/区间调度/购物车库存/图书馆滞纳金/阶梯税/井字棋判定） 4 O 级**（9 形状：P1、P2、P3、P4、P5、P6、P7、P8、P9）；`miscompile_probes` 222/222；tests 2148；B19 39/40——2026-12-29

> **状态（B19-R39，2026-12-29）**：**B19 第三十九轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 29 轮（R1–R29）；in_progress/queued R30–R39；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 205：综合大程序 II（学生排名/计算器/文本统计/迷宫 BFS/区间调度/购物车库存/图书馆滞纳金/阶梯税/井字棋判定））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r39/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r39_integrated_programs_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_student_rank | 学生排名（score 降序、id 升序）→ [2,4,1,3] 加权和 25、4 人 → 254 | **254** |
  | P2_calculator | Token 计算器 "3+4-2+5" → 10、7 token → 107 | **107** |
  | P3_text_stats | 文本统计 "the quick brown fox" → 最长词 5、词数 4 → 54 | **54** |
  | P4_maze_bfs | 4×4 迷宫 BFS：(0,0)→(3,3) 最短路 6、16 格 → 76 | **76** |
  | P5_interval_schedule | 区间调度（11 个区间按 end 贪心）→ 选 4 个、11 个 → 51 | **51** |
  | P6_cart_stock | 购物车库存 [(5,2,3),(6,1,0),(4,2,2)] → 小计 18、满足 2 项 → 182 | **182** |
  | P7_library_fines | 滞纳金（days×rate，封顶 15）：(3,2)→6、(10,2)→15 和 21、2 笔 → 212 | **212** |
  | P8_tax_brackets | 阶梯税收入 4000：1000×0 + 2000×10% + 1000×20% = 400；%256 → 144 | **144** |
  | P9_tic_tac_toe | 井字棋：局面1 胜 1、局面3 平 0、局面2 胜 2 → 102 | **102** |
- **可用**：struct + Vec 排序（多关键字：score 降序、id 升序）；Token enum + 递归求值（复用 R23 双栈思路）；String 扫描 + 最长词/词数；`[i64; 16]` 4×4 迷宫 BFS（`dist` 数组 + `Vec<i64>` 队列 + 4 邻接）；区间按 end 排序贪心；库存校验 + 小计；滞纳金 `min(days*rate, cap)`；阶梯税分段累加；3×3 棋盘 8 线判胜 + 平局（`Vec<i64>` 8 种线或逐行/列/对角）
- **注意**：所有输入写死（学生 4、迷宫 4×4、9 格棋盘）；整数金额/分数；未测 I/O/解析真实输入；未测多文件/模块；未测动态内存压力；井字棋仅 3 局面
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r39` → 1 passed（221 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2152/6/2146/2148。
- **矩阵**：JSON `summary.r276` + MD `批 205`；**行数 129 不变**；**`miscompile_probes` **222/222**（221→222）**（新测试 1 passed；`--list` 计数 222）；tests 2147→**2148**；evidence OK（**131/2152/6/2146/2148**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:15–05:15`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 29 轮（R1–R29）；in_progress/queued R30–R39。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/39；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 29 轮（R1–R29）；in_progress/queued R30–R39；R1 起 push 前 `cargo fmt --check` 0；**B19 0/39 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 205 边界：所有输入写死（学生 4、迷宫 4×4、9 格棋盘）；整数金额/分数；未测 I/O/解析真实输入；未测多文件/模块；未测动态内存压力；井字棋仅 3 局面
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r39_integrated_programs_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r39/`（9 `.man` + README）、矩阵（r276/批 205）、B19 台账、报告、P-571、21 §806、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R40+）**：GL-11j/GAP-25 批 206+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
