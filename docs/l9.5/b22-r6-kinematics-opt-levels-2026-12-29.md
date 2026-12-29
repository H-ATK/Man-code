# B22-R6（B22 第六轮；GAP-25 / GL-11j 批 290）——**运动学与抛体运动（定点整数 g=10）4 O 级**（9 形状）；`miscompile_probes` 307/307；tests 2233；**B22 6/40**——2026-12-29

> **状态（B22-R6，2026-12-29）**：**B22 第六轮**（外部主线 AI 唯一 core writer，D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑**；clean 0/6（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 290：运动学与抛体运动）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r6/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r6_kinematics_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_freefall_distance | ½·10·3² | **45** |
  | T2_velocity | 5+10·3 | **35** |
  | T3_projectile_range | vx=3, vy=10 | **6** |
  | T4_max_height | vy²/(2g) | **5** |
  | T5_trajectory_y_t1 | 10·1−10·1/2 | **5** |
  | T6_trajectory_y_t2 | 10·2−10·4/2 | **0** |
  | T7_land_time | 2·vy/g | **2** |
  | T8_bounce1 | 10·6/10 | **6** |
  | T9_bounce2 | 6·6/10 | **3** |
- **可用**：整数定点 g=10；`g*t*t/2`；`v0+g*t`；`2*vy/g`；`vy*t − g*t*t/2`；弹跳衰减 `x*6/10` 连续两次；`let mut x` 重赋值。
- **注意**：整数截断（弹跳 6→3 而非 3.6）；未测浮点/空气阻力/角度三角；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r361` + MD `批 290`；行数 129 不变；`miscompile_probes` 306→**307/307**；tests 2232→**2233**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:47`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 CI 查询（13:21，runs 2587–2625）**：R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/6（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R7（批 291）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
