# B21-R24（B21 第二十四轮；GAP-25 / GL-11j 批 268）——**分形与迭代（Mandelbrot/Julia 定点）4 O 级**（9 形状：c=0、c=1、c=2、c=0.5、Julia z0=1、Julia c=0.5、逃逸和、c=i、max 20）；`miscompile_probes` 285/285；tests 2211；B21 24/40——2026-12-29

> **状态（B21-R24，2026-12-29）**：**B21 第二十四轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/24（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 268：分形与迭代）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r24/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r24_mandelbrot_julia_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_mandel_origin | c=(0,0) max 10 → 不逃逸 | **10** |
  | T2_mandel_c1 | c=(1,0)：0→1→2→5 逃逸 | **3** |
  | T3_mandel_c2 | c=(2,0)：0→2→6 逃逸 | **2** |
  | T4_mandel_c_half | c=(0.5,0)：0→.5→.75→1.06→1.62→3.12 逃逸 | **5** |
  | T5_julia_origin | z0=(1,0), c=(0,0) → 常驻 1 | **10** |
  | T6_julia_c_half | z0=(1,0), c=(0.5,0) → 1→1.5→2.75 逃逸 | **2** |
  | T7_escape_sum | c∈{0,1,2,.5} 逃逸和 10+3+2+5 | **20** |
  | T8_mandel_imag | c=(0,1)=i → 周期 −i↔−1+i 有界 | **10** |
  | T9_max_iter_bound | c=(0,0) max 20 → 20 | **20** |
- **可用**：定点（×100）复数迭代 `zr*zr/100`、`2*zr*zi/100`；逃逸判定 `zr*zr+zi*zi > 40000`；提前 `break`；`mandel(cx,cy,max)`/`julia(zr0,zi0,cx,cy,max)`；迭代计数。
- **注意**：整数定点截断（每步 `/100` 向零截断）；仅 9 个固定 c；未测高精度/性能/长迭代；输入写死。
- **矩阵**：JSON `summary.r339` + MD `批 268`；行数 129 不变；`miscompile_probes` 284→**285/285**；tests 2210→**2211**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:40`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R23 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/24；不称 clean**。
- **下一步**：B21-R25（批 269）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
