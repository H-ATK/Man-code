# B22-R15（B22 第十五轮；GAP-25 / GL-11j 批 299）——**LEB128 变长整数与 zigzag（编码/解码/多字节/负数）4 O 级**（9 形状）；`miscompile_probes` 316/316；tests 2242；**B22 15/40**——2026-12-29

> **状态（B22-R15，2026-12-29）**：**B22 第十五轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑（~18:47 查询）**；clean 0/15（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 299：LEB128 与 zigzag）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r15/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r15_varint_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_enc_300_len | enc(300) 长 2 | **2** |
  | T2_enc_300_b0 | 首字节 172 | **172** |
  | T3_enc_300_b1 | 次字节 2 | **2** |
  | T4_enc_0_len | enc(0) 长 1 | **1** |
  | T5_enc_128_len | enc(128) 长 2 | **2** |
  | T6_dec_129 | [129,1] → 129 | **129** |
  | T7_dec_300_low | [172,2]=300 → %256 | **44** |
  | T8_zigzag_enc_neg3 | zz(−3)=5 | **5** |
  | T9_zigzag_decode | zz_dec(5)=−3 → +10 | **7** |
- **可用**：`enc_len(n)`（除 128 计数）；`enc_byte(n, idx)`（低位组 + 续位 `+128`，末字节不置位）；`dec(bs,n)`（`v += (b%128)*mult`；`mult*=128`；`b<128` 终止）；`zz(x)`/`zz_dec(n)` zigzag（偶/奇）。
- **注意**：int64 正数范围；未测超 64 位/非法续字节/溢出；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r370` + MD `批 299`；行数 129 不变；`miscompile_probes` 315→**316/316**；tests 2241→**2242**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 18:58`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~18:47）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；R11 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/15（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R16（批 300）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
