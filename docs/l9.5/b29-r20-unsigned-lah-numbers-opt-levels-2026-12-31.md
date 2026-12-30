# B29-R20（B29 第二十轮；GAP-25 / GL-11j 批 584）——**无符号拉赫数（L(n,k)=C(n−1,k−1)·n!/k!：(3,1)/(4,1)/(4,2)/(5,1)/(5,2)/(6,2)/(6,3)/(7,3)/(8,3)；mod256）4 O 级**（9 形状）；`miscompile_probes` 601/601；tests 2527；**B29 20/40**——2026-12-31

> **状态（B29-R20，2026-12-31）**：**B29 第二十轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/20（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 584：无符号拉赫数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r20/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r20_unsigned_lah_numbers_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n3_k1 | L(3,1)=6 | **6** |
  | T2_n4_k1 | L(4,1)=24 | **24** |
  | T3_n4_k2 | L(4,2)=36 | **36** |
  | T4_n5_k1 | L(5,1)=120 | **120** |
  | T5_n5_k2 | L(5,2)=240 | **240** |
  | T6_n6_k2 | L(6,2)=1800→8 | **8** |
  | T7_n6_k3 | L(6,3)=1200→176 | **176** |
  | T8_n7_k3 | L(7,3)=12600→56 | **56** |
  | T9_n8_k3 | L(8,3)=141120→64 | **64** |
- **可用**：无符号拉赫数（OEIS A105278）：L(3,1)=6、L(4,1)=24、L(4,2)=36、L(5,1)=120、L(5,2)=240、L(6,2)=1800→8、L(6,3)=1200→176、L(7,3)=12600→56、L(8,3)=141120→64。
- **注意**：仅 n≤8（8!=40320 于 i64 内）；公式 comb·fact；未测更大 n；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r655` + MD `批 584`；行数 129 不变；`miscompile_probes` 600→**601/601**；tests 2526→**2527**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/20（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R21（批 585）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R20）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **601 passed / 0 failed**（1394.34s）；R20 树（含 b29r1–b29r20 新测）；逐次 stderr 空。
- **clean 仍 0/20**（全量门未跑）→ 不称 clean。
