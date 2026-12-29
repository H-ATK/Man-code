# B21-R36（B21 第三十六轮；GAP-25 / GL-11j 批 280）——**一致性哈希（哈希环/顺时针后继/字符串哈希/分布）4 O 级**（9 形状）；`miscompile_probes` 297/297；tests 2223；B21 36/40——2026-12-29

> **状态（B21-R36，2026-12-29）**：**B21 第三十六轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/36（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 280：一致性哈希）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r36/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r36_consistent_hash_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；环：30(A),60(C),90(B),150(A),210(B),240(C),270(A),330(B)：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_key_10 | p=10 → 30（A） | **1** |
  | T2_key_30 | p=30 精确命中 A | **1** |
  | T3_key_45 | p=45 → 60（C） | **3** |
  | T4_key_100 | p=100 → 150（A） | **1** |
  | T5_key_220 | p=220 → 240（C） | **3** |
  | T6_key_300 | p=300 → 330（B） | **2** |
  | T7_key_350 | p=350 回绕 → 30（A） | **1** |
  | T8_hash_abc | hash("abc")=234 → 240（C） | **3** |
  | T9_balance_a | 10 词分布 A2/B3/C5 → 235 | **235** |
- **可用**：`hash_pos(s)`（`h=(h*31+code)%360`）；`ring_lookup(p)` 在 `pos[8]` 线性找第一个 `>= p`，否则回绕 `node[0]`；闭环位置+节点 id 数组；`[&str; 10]` 字符串数组字面量可遍历。
- **注意**：固定 8 虚拟节点/3 节点/环长 360；未测真实 MD5/节点动态增减/重映射率；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r351` + MD `批 280`；行数 129 不变；`miscompile_probes` 296→**297/297**；tests 2222→**2223**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:16`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R35 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/36；不称 clean**。
- **下一步**：B21-R37（批 281）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
