# B22-R8（B22 第八轮；GAP-25 / GL-11j 批 292）——**化学式摩尔质量（元素符号/下标计数/两位符号）4 O 级**（9 形状）；`miscompile_probes` 309/309；tests 2235；**B22 8/40**——2026-12-29

> **状态（B22-R8，2026-12-29）**：**B22 第八轮**（外部主线 AI 唯一 core writer，D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑**；clean 0/8（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 292：化学式摩尔质量）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r8/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r8_molar_mass_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_h2o | H2O | **18** |
  | T2_co2 | CO2 | **44** |
  | T3_c6h12o6 | 葡萄糖 | **180** |
  | T4_nacl | NaCl（Cl=35） | **58** |
  | T5_caco3 | CaCO3 | **100** |
  | T6_h2so4 | H2SO4 | **98** |
  | T7_ch4 | CH4 | **16** |
  | T8_o2 | O2 | **32** |
  | T9_fe2o3 | Fe2O3 | **160** |
- **可用**：先 `string_remove` 把公式转 `[i64; 16]` 字符码数组；大写+小写双字符符号（Na=78,97；Cl=67,108；Ca=67,97；Fe=70,101）；下标多位 `cnt=cnt*10+(sym[i]-48)`；无下标默认 1。
- **注意**：元素质量取整（Cl=35 非 35.5）；仅 9 种元素（H/C/N/O/Na/S/Cl/Ca/Fe）；无括号/水合物/电荷；未知元素=0；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r363` + MD `批 292`；行数 129 不变；`miscompile_probes` 308→**309/309**；tests 2234→**2235**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:53`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 CI 查询（13:21，runs 2587–2625）**：R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/8（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R9（批 293）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
