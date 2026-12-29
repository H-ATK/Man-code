# B21-R22（B21 第二十二轮；GAP-25 / GL-11j 批 266）——**LZ77 令牌流解码 4 O 级**（9 形状：ABABABAB、run a、解码长度、abc×3、aaaaab、xyxy、ABCABCBC、8 连 a、空令牌）；`miscompile_probes` 283/283；tests 2209；B21 22/40——2026-12-29

> **状态（B21-R22，2026-12-29）**：**B21 第二十二轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/22（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 266：LZ77 令牌流解码）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r22/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r22_lz77_decode_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_decode_abababab | (0,0,'A'),(0,0,'B'),(2,6,0) → "ABABABAB" 码和 524%256 | **12** |
  | T2_decode_run_a | (0,0,'a'),(1,4,0) → "aaaaa" 485%256 | **229** |
  | T3_decode_len | 同 T1 → 长度 8 | **8** |
  | T4_decode_abc | "abc"×3（(3,6,0)）882%256 | **114** |
  | T5_decode_aaaaab | "aaaaa"+(0,0,'b') → 583%256 | **71** |
  | T6_decode_xyxy | (0,0,'x'),(0,0,'y'),(2,2,0) → 482%256 | **226** |
  | T7_decode_mixed | ABC+(3,3,0)+(2,2,0) → "ABCABCBC" 529%256 | **17** |
  | T8_decode_overlap | (0,0,'a'),(1,7,0) → 8 个 a 776%256 | **8** |
  | T9_decode_empty | m=0 → sum 0 + len 0 | **0** |
- **可用**：`&[i64]` 令牌数组 + `[i64; 32]` 输出缓冲；**切片下标须 `usize`**（`tok[(i*3i64) as usize]`，否则 **E-UNSUPPORTED**）；重叠复制先定 `base0 = n - off` 再 `src = base0 + k`（不能每步用变动的 n，否则重叠段拷错）。
- **注意**：仅解码（未实现 greedy 编码器）；令牌/输入写死；输出 ≤32；exit code 低 8 位。
- **矩阵**：JSON `summary.r337` + MD `批 266`；行数 129 不变；`miscompile_probes` 282→**283/283**；tests 2208→**2209**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:35`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R21 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/22；不称 clean**。
- **下一步**：B21-R23（批 267）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
