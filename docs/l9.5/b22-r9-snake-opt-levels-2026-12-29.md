# B22-R9（B22 第九轮；GAP-25 / GL-11j 批 293）——**贪吃蛇（6×6 网格/移动/吃食增长/撞墙/撞身/计分）4 O 级**（9 形状）；`miscompile_probes` 310/310；tests 2236；**B22 9/40**——2026-12-29

> **状态（B22-R9，2026-12-29）**：**B22 第九轮**（外部主线 AI 唯一 core writer，D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑**；clean 0/9（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 293：贪吃蛇）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r9/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r9_snake_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_len_start | 初始长度 | **3** |
  | T2_steps3 | [右,右,右] | **3** |
  | T3_eat_score | 吃食 → 分 10 | **10** |
  | T4_eat_len | 吃食 → 长 4 | **4** |
  | T5_alive_wall | 撞墙 alive 0 | **0** |
  | T6_steps_wall | 撞墙前 4 步 | **4** |
  | T7_alive_turn | [下,下] alive 1 | **1** |
  | T8_steps_turn_right | [下,下,右] 3 步 | **3** |
  | T9_alive_self_collision | [下,下,上] 撞身 alive 0 | **0** |
- **可用**：`body[36]`（cell=r*6+c，头 body[0]）；`alive/score/len/steps/food`；方向 0 上/1 右/2 下/3 左；结果编码 `alive*100000+score*1000+len*10+steps` + 分段解码；`while k > 0usize { body[k]=body[k-1]; k=k-1 }` 右移；自撞检查排除尾格（`j < len-1`）；吃食先扩身再改头。
- **注意**：固定 6×6、初始 [(0,2),(0,1),(0,0)]、食物 (0,4)→吃后 (1,4)=10；无穿墙/加速/多食；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r364` + MD `批 293`；行数 129 不变；`miscompile_probes` 309→**310/310**；tests 2235→**2236**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:56`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 CI 查询（13:21，runs 2587–2625）**：R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/9（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R10（批 294）里程碑轮起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
