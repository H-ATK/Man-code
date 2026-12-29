# B23-R14（B23 第十四轮；GAP-25 / GL-11j 批 338）——**2-SAT（蕴含图/可达闭包/SCC 互达/矛盾/赋值暴力）4 O 级**（9 形状）；`miscompile_probes` 355/355；tests 2281；**B23 14/40**——2026-12-29

> **状态（B23-R14，2026-12-29）**：**B23 第十四轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 暂停（B23 13/40）后从 B23-R14 恢复并自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/14（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 338：2-SAT）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r14/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r14_two_sat_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；3 变量 6 文字 8 边：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_nodes | 6 文字 | **6** |
  | T2_edges | 8 蕴含边 | **8** |
  | T3_scc_count | SCC 2 | **2** |
  | T4_satisfiable | 可满足 1 | **1** |
  | T5_first_satisfying | 首个赋值 2 | **2** |
  | T6_unsat_flag | 不可满足 1 | **1** |
  | T7_unsat_scc_count | 1 | **1** |
  | T8_contradiction_sat | 0 | **0** |
  | T9_scc_size0 | SCC0 大小 3 | **3** |
- **可用**：文字 = 2*var + (0 正/1 负)，否定 `lit^1`；子句 (a∨b) → 边 ¬a→b、¬b→a；`r[N*N]` 对角 1 + 边；Floyd 闭包三重循环；`rep[i]=min j (r[i][j]&&r[j][i])`；SCC 数=`rep[i]==i` 计数；矛盾=`r[2i][2i+1]&&r[2i+1][2i]`；赋值暴力 0..7 逐子句 `val(lit)` 检查取首个。
- **注意**：仅 3 变量 4 子句 + 不可满足 2 变量 4 子句；用可达闭包代替 Kosaraju（O(N³) 只适合小 N）；赋值用暴力（非 SCC 拓扑）；输入写死；exit code 低 8 位。
- **事故**：一次定向测试 `-O2` 因旧被杀进程 stale temp 目录 `Temp\lanc-11684\a.out`（R10 调试时 kill 的 lanc PID 11684；PID 复用）permission denied 失败；重跑通过（29.0s）；如实记录，非产品失败。
- **矩阵**：JSON `summary.r409` + MD `批 338`；行数 129 不变；`miscompile_probes` 354→**355/355**；tests 2280→**2281**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:42`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/14（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R15（批 339）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
