# B21-R39（B21 第三十九轮；GAP-25 / GL-11j 批 283）——**算术编码（整数区间/固定频表 a3:b2:c1/编码-解码）4 O 级**（9 形状）；`miscompile_probes` 300/300；tests 2226；B21 39/40——2026-12-29

> **状态（B21-R39，2026-12-29）**：**B21 第三十九轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/39（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 283：算术编码）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r39/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r39_arithmetic_coding_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_encode_abc_low | "abc" 末 low | **84** |
  | T2_encode_abc_range | "abc" 末 range | **6** |
  | T3_decode_abc_count | 解码 84 → 3 符号 | **3** |
  | T4_encode_aaa_range | 216·(3/6)³ | **27** |
  | T5_encode_bbb_low | "bbb" 末 low | **156** |
  | T6_encode_ca_low | "ca" 末 low | **180** |
  | T7_decode_bbb_sum | 解码 156 → "bbb" 294%256 | **38** |
  | T8_encode_ab_low | "ab" 末 low | **54** |
  | T9_decode_ca_count | 解码 180 → 2 符号 | **2** |
- **可用**：`enc_low`/`enc_range`（`range=216`，a→`range*3/6`，b→`low+=range*3/6; range=range*2/6`，c→`low+=range*5/6; range=range*1/6`）；`dec_sum(v,n)`（`r3=range*3/6; r2=range*2/6`；按 `v<low+r3`/`<low+r3+r2` 分支）；解码需已知长度 n。
- **注意**：固定频表 a3:b2:c1、3 符号、整数除法截断；未测自适应/位流/溢出；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r354` + MD `批 283`；行数 129 不变；`miscompile_probes` 299→**300/300**；tests 2225→**2226**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:25`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R38 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/39；不称 clean**。
- **下一步**：B21-R40（批 284）收尾；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
