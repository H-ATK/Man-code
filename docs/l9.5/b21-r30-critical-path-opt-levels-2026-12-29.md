# B21-R30（B21 第三十轮 / **30/40 里程碑**；GAP-25 / GL-11j 批 274）——**关键路径 CPM 4 O 级**（9 形状：ES/EF/工期/关键任务数/松弛/LS/LF/关键路径时长）；`miscompile_probes` 291/291；tests 2217；B21 30/40——2026-12-29

> **状态（B21-R30，2026-12-29）**：**B21 第三十轮 / 30/40 里程碑**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/30（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 274：关键路径 CPM）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r30/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r30_critical_path_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；6 任务 A3·B2·C4·D2·E3·F2（A→B、A→C、B→D、C→E、D→F、E→F）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_es_d | ES[D] | **5** |
  | T2_ef_e | EF[E] | **10** |
  | T3_duration | 项目工期 max EF | **12** |
  | T4_critical_count | slack=0 的任务数（A,C,E,F） | **4** |
  | T5_slack_b | B：LS−ES = 6−3 | **3** |
  | T6_slack_d | D：LS−ES = 8−5 | **3** |
  | T7_late_start_c | C 的 LS | **3** |
  | T8_late_finish_a | A 的 LF | **3** |
  | T9_critical_sum | 关键任务时长和 3+4+3+2 | **12** |
- **可用**：`dur`/`eu`/`ev` 边表；前向 ES 循环（拓扑序边表）；**后向 LF 须以项目工期 `pd` 初始化**（不是 dur[i]，否则 LS 为负）；`ls[i]=lf[i]-dur[i]`；slack=`ls-es`；`while i >= 0i64 { ... i = i - 1i64 }` 倒序循环可用。
- **注意**：6 任务固定 DAG（边序即拓扑序）；未测环/多起点/通用拓扑排序；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r345` + MD `批 274`；行数 129 不变；`miscompile_probes` 290→**291/291**；tests 2216→**2217**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁 / 里程碑
- **读数**：`local 12:57`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun；**未跑全量 checkpoint**（轻量；最近 R10 271/0/899.52s；R40 视时间）。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R29 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/30；不称 clean**。
- **里程碑 R1–R30**：30 批（批 245–274）、探针 30 目录/270 `.man`；tests 2187→**2217**（+30）；miscompile 261→**291**（+30）；B21 **30/40**。
- **下一步**：B21-R31（批 275）起直至 40/40；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
