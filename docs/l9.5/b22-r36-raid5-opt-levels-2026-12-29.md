# B22-R36（B22 第三十六轮；GAP-25 / GL-11j 批 320）——**RAID5 奇偶校验与单盘重建（XOR 条带/校验/恢复/校验盘轮转/容量）4 O 级**（9 形状）；`miscompile_probes` 337/337；tests 2263；**B22 36/40**——2026-12-29

> **状态（B22-R36，2026-12-29）**：**B22 第三十六轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/36（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 320：RAID5 奇偶校验）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r36/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r36_raid5_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；d0=12,d1=25,d2=33：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_parity | 12^25^33 | **52** |
  | T2_rec0 | P^d1^d2 | **12** |
  | T3_rec1 | P^d0^d2 | **25** |
  | T4_rec2 | P^d0^d1 | **33** |
  | T5_verify_ok | 重算==P → 1 | **1** |
  | T6_detect_flip | d1 翻 1 位 → 1 | **1** |
  | T7_double_fail | failed=2 → 0 | **0** |
  | T8_parity_disk_stripe2 | 2%4 | **2** |
  | T9_capacity | (4−1)·3 | **9** |
- **可用**：`^` 异或多值链（`d0 ^ d1 ^ d2`）；单盘恢复 `P ^ 其他数据盘`；校验一致性比较；`!=` 检出翻位；`if … { v = 1 }` 赋标志（`return if` 不可）；`stripe % n` 轮转校验盘；容量 `(n−1)·block`。
- **注意**：4 盘 3 数据 + 1 校验（XOR，单盘容错）；仅单条带示例；双盘失败只返回不可恢复标志；无热备/BBU/位衰减；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r391` + MD `批 320`；行数 129 不变；`miscompile_probes` 336→**337/337**；tests 2262→**2263**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:16`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/36（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R37（批 321）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
