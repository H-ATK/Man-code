# B22-R12（B22 第十二轮；GAP-25 / GL-11j 批 296）——**单位换算（温度 C/F、英寸→毫米、英尺→厘米、公里→英里、磅→kg×100、温差）4 O 级**（9 形状）；`miscompile_probes` 313/313；tests 2239；**B22 12/40**——2026-12-29

> **状态（B22-R12，2026-12-29）**：**B22 第十二轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑（~18:47 查询）**；clean 0/12（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 296：单位换算）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r12/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r12_unit_conversion_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_c2f_100 | 100°C → °F | **212** |
  | T2_c2f_0 | 0°C → °F | **32** |
  | T3_f2c_212 | 212°F → °C | **100** |
  | T4_f2c_32 | 32°F → °C | **0** |
  | T5_inch_to_mm_10 | 10in → mm | **254** |
  | T6_ft_to_cm_5 | 5ft → cm | **152** |
  | T7_km_to_mile_16 | 16km → mi | **9** |
  | T8_lb_to_kg100_5 | 5lb → kg×100 | **227** |
  | T9_temp_diff_10 | 10°C 温差 → °F | **18** |
- **可用**：整数定点换算（`c*9/5+32`；`(f-32)*5/9`；`in*254/10`；`ft*3048/100`；`km*1000/1609`；`lb*454*100/1000`）；温差只乘 9/5 不加 32。
- **注意**：整数截断（16km→9mi 截断；227=2.27kg 用 ×100 单位）；未测浮点小数/精度舍入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r367` + MD `批 296`；行数 129 不变；`miscompile_probes` 312→**313/313**；tests 2238→**2239**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 18:49`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~18:47）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；R11 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/12（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R13（批 297）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
