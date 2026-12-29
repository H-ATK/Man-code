# B22-R34（B22 第三十四轮；GAP-25 / GL-11j 批 318）——**Feistel 网络（4 轮/L·R 半块/XOR 轮函数/解密回环）4 O 级**（9 形状）；`miscompile_probes` 335/335；tests 2261；**B22 34/40**——2026-12-29

> **状态（B22-R34，2026-12-29）**：**B22 第三十四轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/34（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 318：Feistel 网络）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r34/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r34_feistel_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；块 (18,52)=0x1234；F(r,k)=(3r+k)%256；keys [1,2,3,4]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_L0 | 18 | **18** |
  | T2_R0 | 52 | **52** |
  | T3_L1 | 第 1 轮新 L | **52** |
  | T4_R1 | 18^157 | **143** |
  | T5_R2 | 52^175 | **155** |
  | T6_R3 | 143^212 | **91** |
  | T7_cipher_R | 第 4 轮 R | **142** |
  | T8_cipher_L | 第 4 轮 L | **91** |
  | T9_roundtrip | 解密回 (18,52) → 1 | **1** |
- **可用**：`^` 位异或可用于 i64；`l ^ ((r*3+k)%256)` 轮函数；轮 `nl=r; nr=l^F(r,k)`；逆轮 `pl=dr^F(dl,k); pr=dl`（逆序 keys）；`h[10]` 记录中间 L/R；`if a && b` 条件可用。
- **注意**：4 轮、16-bit 块（8-bit 半块）、玩具轮函数/固定 keys；非标准/非安全密码；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r389` + MD `批 318`；行数 129 不变；`miscompile_probes` 334→**335/335**；tests 2260→**2261**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:08`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/34（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R35（批 319）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
