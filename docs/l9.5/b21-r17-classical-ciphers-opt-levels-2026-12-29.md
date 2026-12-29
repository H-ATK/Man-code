# B21-R17（B21 第十七轮；GAP-25 / GL-11j 批 261）——**古典密码与简单加密 4 O 级**（9 形状：凯撒加密/解密、ROT13、维吉尼亚、Atbash、XOR 往返、字符频次、反序码和、加权校验和）；`miscompile_probes` 278/278；tests 2204；B21 17/40——2026-12-29

> **状态（B21-R17，2026-12-29）**：**B21 第十七轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/17（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 261：古典密码与简单加密）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r17/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r17_classical_ciphers_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_caesar_encode | "abc" +3 → d/e/f 码和 303 %256 | **47** |
  | T2_caesar_decode | "def" -3 → a/b/c 码和 294 %256 | **38** |
  | T3_rot13 | "hello" +13 → 571 %256 | **59** |
  | T4_vigenere | "abc" 密钥 "key" 循环 → 306 %256 | **50** |
  | T5_atbash | "ab" → 219-x → 243 | **243** |
  | T6_xor_roundtrip | "Man" ^90 再 ^90 逐字符相等 → 3 | **3** |
  | T7_char_freq | "abracadabra" 中 'a' 个数 | **5** |
  | T8_reverse_sum | `string_reverse(&s)` "abc" 码和 294 %256 | **38** |
  | T9_weighted_checksum | "abcd" Σ(i·code) 990 %256 | **222** |
- **可用**：`string_remove(s, 0usize)` 取首字符；`char as i64` 算术；`((x-97+sh)%26)+97` 回绕；`219-x` Atbash；`^` XOR；`string_reverse(&s)`；`string_len(s)==0usize` 重置 key；加权 Σ。
- **注意**：仅小写 ASCII；exit code 低 8 位（303→47、294→38、571→59、306→50、990→222）；输入写死。
- **矩阵**：JSON `summary.r332` + MD `批 261`；行数 129 不变；`miscompile_probes` 277→**278/278**；tests 2203→**2204**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:17`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15/R16 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/17；不称 clean**。
- **下一步**：B21-R18（批 262）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
