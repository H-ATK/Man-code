# B21-R20（B21 第二十轮；GAP-25 / GL-11j 批 264）——**摩尔斯电码编码/解码 4 O 级**（9 形状：编码长度/点数/划数/解码计数/解码码和/A 编码/HELLO 编码长度/HELLO 解码计数/往返相等）；`miscompile_probes` 281/281；tests 2207；**B21 20/40（里程碑）**——2026-12-29

> **状态（B21-R20，2026-12-29）**：**B21 第二十轮 / 20/40 里程碑**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/20（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 264：摩尔斯电码）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r20/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r20_morse_code_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_encode_len | `encode("SOS")` = "... --- ..." 长度 | **11** |
  | T2_dot_count | 编码 '.' 数（3+0+3） | **6** |
  | T3_dash_count | 编码 '-' 数（0+3+0） | **3** |
  | T4_decode_count | `decode_count("... --- ...")` → 3 | **3** |
  | T5_decode_sum | 解码码和 S83+O79+S83=245 | **245** |
  | T6_encode_A | `encode("A")` = ".-"：2 长度 + 1 点 → 21 | **21** |
  | T7_encode_hello_len | `encode("HELLO")` 长度 20 | **20** |
  | T8_decode_hello_count | ".... . .-.. .-.. ---" 解码字母数 5 | **5** |
  | T9_roundtrip_eq | `encode("SOS")` 与 "... --- ..." 相等 → 1 | **1** |
- **可用**：`fn ml(c: char) String`（if 链表）；`fn encode(s: &str) String`（`string_push_str(out, &code)` 需 `&str`；第二参传 String → E-TYPE-MISMATCH）；`fn dl(p: &str) i64` + `str_eq(p, "...")` 查表；`decode_count`/`decode_sum` 空格分隔累积；`string_eq(String, String)` 比较。
- **注意**：字母表子集 {H,E,L,O,S,A}；码表 if 链；空格分隔；exit code 低 8 位（245 未截断）；输入写死。
- **矩阵**：JSON `summary.r335` + MD `批 264`；行数 129 不变；`miscompile_probes` 280→**281/281**；tests 2206→**2207**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁 / 里程碑
- **读数**：`local 12:28`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun；**未跑全量 checkpoint**（轻量；最近 R10 271/0/899.52s；R30/R40 视时间）。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R19 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/20；不称 clean**。
- **下一步**：B21-R21（批 265）起，直至 40/40；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
