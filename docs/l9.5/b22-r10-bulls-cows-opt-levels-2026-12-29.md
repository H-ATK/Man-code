# B22-R10（B22 第十轮 / **10/40 里程碑**；GAP-25 / GL-11j 批 294）——**Bulls and Cows（猜数字：公牛/母牛 + 重复数字处理）4 O 级**（9 形状）；`miscompile_probes` 311/311；tests 2237；**B22 10/40**——2026-12-29

> **状态（B22-R10，2026-12-29）**：**B22 第十轮 / 10/40 里程碑**（外部主线 AI 唯一 core writer，D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；**用户本轮指令：本轮结束后先暂停 → B22 10/40 停；不自动开 B22-R11；待用户恢复**；B20 40/40 收口 `c933bed3`；**CI 查询（本次约 14:00，runs 2615–2635）：B21 R1–R37 success（37）；B21 R38–R40、B22 R1–R9 in_progress（12）；未见 failure；不 rerun**；clean 0/10（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 294：Bulls and Cows）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r10/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r10_bulls_cows_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；secret "1234"，返回值 = 公牛×10+母牛：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_exact | 1234 → 4 公 0 母 | **40** |
  | T2_none | 5678 → 0 | **0** |
  | T3_all_cows | 2143 → 0 公 4 母 | **4** |
  | T4_2b2c | 1324 → 2 公 2 母 | **22** |
  | T5_1b3c | 1342 → 1 公 3 母 | **13** |
  | T6_dup_1b0c | 1111 → 1 公 0 母（重复） | **10** |
  | T7_3b0c | 5234 → 3 公 0 母 | **30** |
  | T8_2b1c | 5134 → 2 公 1 母 | **21** |
  | T9_1b2c | 5213 → 1 公 2 母 | **12** |
- **可用**：`fb2(secret,guess)`；字符码数组 `s[4]/g[4]`（`(ch as i64)-48`）；`usedS[4]/usedG[4]` 先标公牛再用母牛匹配（重复数字只匹配一次）；`while j<4 && found==0`；返回 `bulls*10+cows`。
- **注意**：固定 4 位/secret "1234"；未测非法输入/长度变化/重复 secret；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r365` + MD `批 294`；行数 129 不变；`miscompile_probes` 310→**311/311**；tests 2236→**2237**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. 里程碑（B22 10/40）与暂停
- **B22 10/40**：批 285–294；探针 10 目录/90 `.man`；矩阵 r356–r365；P-653–P-662；21 §889–§898；tests 2227→**2237**（+10）；miscompile 301→**311**（+10）；干净 0/10（锁 busy 全量门未跑）。
- **CI 查询（约 14:00；runs 2615–2635 中可见）**：B21 **R1–R37 success（37）**；B21 R38–R40 + B22 R1–R9 **in_progress（12）**；**未见 failure**；不 rerun；未全绿 → 不称 clean。
- **暂停（用户指令）**：本轮（B22-R10）收口后**先暂停**：不自动开 B22-R11；goal pause；恢复后从 **B22-R11（批 295）** 起继续（原计划 B22 40/40 后不停自动开 B23、每 40 轮续批）；暂停不改 B21 40/40 收口事实，不关 IR/Gate，不新开 IR/P0。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ 全量门未跑；B22 clean 0/10；不称 clean。
