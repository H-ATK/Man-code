# B23-R3（B23 第三轮；GAP-25 / GL-11j 批 327）——**推箱子 Sokoban 推演（网格/墙/推箱/阻挡/目标/胜利）4 O 级**（9 形状）；`miscompile_probes` 344/344；tests 2270；**B23 3/40**——2026-12-29

> **状态（B23-R3，2026-12-29）**：**B23 第三轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/3（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 327：推箱子 Sokoban）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r3/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r3_sokoban_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；5×5 房、玩家 (1,2)、箱 (2,2)、目标 7 格；9 步 D,L,U,L,R,D,R,U,R：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_pushes | 推 1 次 | **1** |
  | T2_blocked | 撞墙 2 次 | **2** |
  | T3_player_r | 玩家行 1 | **1** |
  | T4_player_c | 玩家列 3 | **3** |
  | T5_box_r | 箱行 3 | **3** |
  | T6_box_c | 箱列 2 | **2** |
  | T7_on_target | 在目标箱 1 | **1** |
  | T8_win | 胜利 1 | **1** |
  | T9_moves | 步数 9 | **9** |
- **可用**：`wall[25]`/`tgt[25]`/`box[25]` 平铺（idx=r*5+c）；方向码 D=1/U=2/L=3/R=4；撞墙 → blocked++；前方有箱 → 推格为墙/箱则 blocked++ 否则搬箱+pushes++；结束统计 box&&tgt、cnt、win=(cnt>0 && ont==cnt)；`k/5`、`k%5` 取行列；负方向用 `0i64 - 1i64`。
- **注意**：固定 5×5 单箱房间 + 固定 9 步；无多箱/死角/死锁判定/BFS 求解；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r398` + MD `批 327`；行数 129 不变；`miscompile_probes` 343→**344/344**；tests 2269→**2270**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:48`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/3（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R4（批 328）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
