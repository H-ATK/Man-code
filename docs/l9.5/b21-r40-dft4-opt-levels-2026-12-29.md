# B21-R40（B21 第四十轮 / **40/40 收口**；GAP-25 / GL-11j 批 284）——**4 点 DFT（整数/功率谱/Parseval 能量）4 O 级**（9 形状）；`miscompile_probes` 301/301；tests 2227；**B21 40/40**——2026-12-29

> **状态（B21-R40，2026-12-29）**：**B21 第四十轮 / 40/40 收口**（外部主线 AI 接回唯一 core writer，D459/D460；B21 R1–R40 / 批 245–284 全部完成）；终稿 `docs/l9.5/b21-final-2026-12-29.md`；**CI 一次性查询（13:21）：B21 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 推送后新 run 待跑**；clean 0/40（锁 busy、全量门未跑）；B20 40/40 收口 `c933bed3`；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。**B21 收口后不停：B22 R1（批 285）自动接续，之后每 40 轮自动续下一批。**

## 1. 本轮增量（GAP-25/GL-11j 批 284：4 点 DFT）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r40/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r40_dft4_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_dft0_abcd | [1,2,3,4] X0 | **10** |
  | T2_power1_abcd | \|X1\|² = 4+4 | **8** |
  | T3_power2_abcd | X2² = (−2)² | **4** |
  | T4_dft0_impulse | [1,0,0,0] X0 | **1** |
  | T5_power1_impulse | \|X1\|² | **1** |
  | T6_dft0_ones | [1,1,1,1] X0 | **4** |
  | T7_power2_ones | X2² | **0** |
  | T8_dft0_alt | [0,1,0,1] X0 | **2** |
  | T9_energy_abcd | Σ\|Xk\|² = 120（Parseval 4·30） | **120** |
- **可用**：4 点 DFT 闭式（X0、X1r=x0−x2、X1i=x3−x1、X2=x0−x1+x2−x3、X3r=x0−x2、X3i=x1−x3）；功率 `Re²+Im²`；Parseval 校验；`guard` 读取所有中间变量防 W-UNUSED-VARIABLE。
- **注意**：仅 N=4 整数旋转因子（±1/0，无三角函数）；未测 N=8/浮点/FFT 分治；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r355` + MD `批 284`；行数 129 不变；`miscompile_probes` 300→**301/301**；tests 2226→**2227**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁 / 收口
- **读数**：`local 13:28`（Asia/Shanghai）。**本轮做了一次轻量 CI 查询**（runs 2587–2625，per_page=40）：B21 R1–R28、R30 **success（29）**；R29、R31–R39 **in_progress（10）**；**未见 failure**；不 rerun；R40 推送后新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/40；不称 clean**；全量 checkpoint 未跑（轻量；最近 R10 271/0/899.52s）。
- **B21 收口**：40 轮 / 批 245–284 / 探针 40 目录 360 `.man` / 矩阵 r316–r355 / P-613–P-652 / 21 §848–§888；tests 2187→**2227**（+40）；miscompile 261→**301**（+40）；**B21 40/40 收口**；终稿 `b21-final-2026-12-29.md`。
- **下一步**：**B22 R1（批 285）自动接续**（不停）；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
