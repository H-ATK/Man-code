# B21-R38（B21 第三十八轮；GAP-25 / GL-11j 批 282）——**LZW 解码（字典表/前缀链/KwKwK 特殊情形）4 O 级**（9 形状）；`miscompile_probes` 299/299；tests 2225；B21 38/40——2026-12-29

> **状态（B21-R38，2026-12-29）**：**B21 第三十八轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/38（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 282：LZW 解码）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r38/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r38_lzw_decode_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_abababa_len | [65,66,256,258] → "ABABABA" | **7** |
  | T2_abababa_sum | 码和 458%256 | **202** |
  | T3_single_a | [65] | **1** |
  | T4_two_ab | [65,66] | **2** |
  | T5_a_run_len | [65,256,256] → "AAAAA" | **5** |
  | T6_ababab_len | [65,66,256,256] → "ABABAB" | **6** |
  | T7_hello_len | "HELLO" | **5** |
  | T8_hello_sum | 372%256 | **116** |
  | T9_abcabc_len | [97,98,99,256,259]（KwKwK） | **8** |
- **可用**：`plen[512]`/`psum[512]`/`pfirst[512]` 字典（0..255 字面量）；`nc=256`；`prev`；`k<nc` 常规项；`k==nc` 的 **KwKwK** 情形；长度/码和增量维护。
- **注意**：仅解码（未做编码器）；码流写死小串；字典上限 512 未满；未测 >511/位宽打包；exit code 低 8 位。
- **矩阵**：JSON `summary.r353` + MD `批 282`；行数 129 不变；`miscompile_probes` 298→**299/299**；tests 2224→**2225**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:22`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R37 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/38；不称 clean**。
- **下一步**：B21-R39（批 283）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
