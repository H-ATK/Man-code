# B21-R21（B21 第二十一轮；GAP-25 / GL-11j 批 265）——**字符串哈希与 Rabin-Karp 子串计数 4 O 级**（9 形状：hash("abc")、hash 相等、子串计数、重叠计数、空串、hash 和、单字符计数、缺席、hello）；`miscompile_probes` 282/282；tests 2208；B21 21/40——2026-12-29

> **状态（B21-R21，2026-12-29）**：**B21 第二十一轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/21（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 265：字符串哈希与子串计数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r21/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r21_rabin_karp_hash_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_hash_abc | `phash("abc")` %256 | **98** |
  | T2_hash_eq | hash 相等→+10；!=hash("abd") | **10** |
  | T3_count_ab | `cnt_hash("ababab","ab")` | **3** |
  | T4_count_overlap | 重叠 `cnt_hash("aaaa","aa")` | **3** |
  | T5_hash_empty | `phash("")` | **0** |
  | T6_hash_sum | (phash("abc")+phash("xyz"))%256 | **251** |
  | T7_count_single | `cnt_hash("banana","a")` | **3** |
  | T8_count_absent | `cnt_hash("abc","xy")` | **0** |
  | T9_count_hello | `cnt_hash("hello","ll")` | **1** |
- **可用**：`phash` 多项式哈希（`h=(h*31+code)%1000003`）；`cnt_hash` 逐窗建串 + hash 比较 + `string_eq` 二次确认；`string_len(string_from(s)) as i64`；`string_remove(t,0usize)` 取首字符；`skip` 累加避免 ch0 未用警告。
- **注意**：非真正 O(n) 滚动（每窗重建）；模 1000003、基数 31；未测碰撞对/长文本/UTF-8；输入写死；`string_remove` 返回值须使用（否则 E-UNUSED-RESULT）。
- **矩阵**：JSON `summary.r336` + MD `批 265`；行数 129 不变；`miscompile_probes` 281→**282/282**；tests 2207→**2208**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:32`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R20 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/21；不称 clean**。
- **下一步**：B21-R22（批 266）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
