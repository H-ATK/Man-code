# B38-R20（B38 二十轮；GAP-25 / GL-11j 批 944）——**Σ (n^3 mod 9)（n≤N）（Σ_{n≤N} (n^3 mod 9) mod256（N=10/20/50/100/200/500/1000/2000/5000））4 O 级**（9 形状）；`miscompile_probes` 961/961；tests 2887；**B38 20/40**——2026-12-31

> **状态（B38-R20，2026-12-31）**：**B38 二十轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/20（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 944：Σ (n^3 mod 9)（n≤N））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b38r20/`（9 `.man` + README）；新测试 `miscompile_probes::b38_r20_mod_9_power_3_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | N=10 | **28** |
  | T2_n_20 | N=20 | **63** |
  | T3_n_50 | N=50 | **153** |
  | T4_n_100 | N=100 | **42** |
  | T5_n_200 | N=200 | **91** |
  | T6_n_500 | N=500 | **223** |
  | T7_n_1000 | N=1000 | **182** |
  | T8_n_2000 | N=2000 | **115** |
  | T9_n_5000 | N=5000 | **155** |
- **可用**：Σ (n^3 mod 9)（n≤N）：N=10→28、N=20→63、N=50→153、N=100→42、N=200→91、N=500→223、N=1000→182、N=2000→115、N=5000→155 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r1015` + MD `批 944`；行数 129 不变；`miscompile_probes` 960→**961/961**；tests 2886→**2887**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B38 clean 0/20（B28 clean 0/40）；不称 clean**。
- **下一步**：B38-R21（批 945）起直至 40/40；B38 40/40 后不停、自动开 B39 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R20）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **961 passed / 0 failed**（1635.11s）；R20 树（含 b38r1–b38r20 新测）；逐次 stderr 空。
- **clean 仍 0/20**（全量门未跑）→ 不称 clean。
