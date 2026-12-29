# B22-R1（B22 第一轮；GAP-25 / GL-11j 批 285）——**Wordle 猜词反馈（绿/黄/灰 + 重复字母计数）4 O 级**（9 形状）；`miscompile_probes` 302/302；tests 2228；**B22 1/40**——2026-12-29

> **状态（B22-R1，2026-12-29）**：**B22 第一轮**（外部主线 AI 唯一 core writer，D459/D460；**B21 40/40 收口 `a4bbe524` 后不停，自动开 B22**）；B20 40/40 收口 `c933bed3`；**CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑**；clean 0/1（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 285：Wordle 猜词反馈）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r1/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r1_wordle_feedback_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；答案 "crane"：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_greens_exact | "crane" → 5 绿 | **5** |
  | T2_grays_unrelated | "bumpy" → 5 灰 | **5** |
  | T3_greens_nacre | "nacre" → 1 绿 | **1** |
  | T4_yellows_nacre | "nacre" → 4 黄 | **4** |
  | T5_greens_trace | "trace" → 3 绿 | **3** |
  | T6_grays_trace | "trace" → 1 灰 | **1** |
  | T7_score_nacre | 3G+Y = 7 | **7** |
  | T8_score_exact | 3·5 | **15** |
  | T9_score_eerie | "eerie" 1 绿 1 黄 3 灰 → 4 | **4** |
- **可用**：`fb(ans,guess)` 返回 `g*100+y*10+gray` 编码；`[i64; 5]` 字符码数组 + `used[5]`；先标绿（精确位）再对非绿位在剩余 answer 中查黄（重复字母只匹配一次）；`string_remove` 逐字符取码；`guard` 读取 g/y/gr 防 W-UNUSED-VARIABLE。
- **注意**：仅 5 字母小写 ASCII；硬编码答案 "crane"；`fb` 内部先绿后黄；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r356` + MD `批 285`；行数 129 不变；`miscompile_probes` 301→**302/302**；tests 2227→**2228**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:32`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 CI 查询（13:21，runs 2587–2625）**：R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/1（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R2（批 286）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
