# B22-R14（B22 第十四轮；GAP-25 / GL-11j 批 298）——**数值方法（二分法/牛顿迭代/梯形/辛普森/中点积分）4 O 级**（9 形状）；`miscompile_probes` 315/315；tests 2241；**B22 14/40**——2026-12-29

> **状态（B22-R14，2026-12-29）**：**B22 第十四轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑（~18:47 查询）**；clean 0/14（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 298：数值方法）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r14/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r14_numeric_methods_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_bisect_sqrt2 | 12 轮二分 √2（1414/10） | **141** |
  | T2_newton_sqrt2 | x0=1500 三轮牛顿（1414/10） | **141** |
  | T3_newton_iters | 至 \|Δ\|≤1 的迭代数 | **3** |
  | T4_trapezoid_x2 | ∫₀³ x² = 19/2 | **9** |
  | T5_trapezoid_x3 | ∫₀² x³ = 10/2 | **5** |
  | T6_simpson_x2 | ∫₀⁶ x² = 0+4·9+36 | **72** |
  | T7_simpson_linear | ∫₀² 2x = 12/3 | **4** |
  | T8_midpoint_x2 | 中点 (1+9)/4 | **2** |
  | T9_newton_cube | x0=3 两轮 ∛8 | **2** |
- **可用**：整数定点二分（`mid*mid <= 2000000`）；牛顿 `x=(x+N/x)/2` 与 `(2x+N/x²)/3`；`done` 标志循环（|Δ|≤1）；梯形 `(f0+2(f1+…)+fn)/2`；辛普森 `(h/3)(f0+4f1+f2)`（h 不能漏乘）；中点缩放。
- **注意**：整数截断/定点缩放（√2 →/10）；小 n；未测浮点/自适应步长/高次积分；输入写死；exit code 低 8 位（>255 取低 8 位）。
- **矩阵**：JSON `summary.r369` + MD `批 298`；行数 129 不变；`miscompile_probes` 314→**315/315**；tests 2240→**2241**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 18:55`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~18:47）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；R11 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/14（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R15（批 299）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
