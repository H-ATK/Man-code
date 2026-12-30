# B28-R32（B28 第三十二轮；GAP-25 / GL-11j 批 556）——**素数倒数和（Σ1/p mod 1e9+7→%256：T=100/1000/10000；1/2、1/3、1/5、1/7、1/11、1/13）4 O 级**（9 形状）；`miscompile_probes` 573/573；tests 2499；**B28 32/40**——2026-12-30

> **状态（B28-R32，2026-12-30）**：**B28 第三十二轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/32（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 556：素数倒数之和 mod 1e9+7）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r32/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r32_prime_reciprocal_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_inv_2 | 1/2 mod p → 4 | **4** |
  | T2_inv_3 | 1/3 → 88 | **88** |
  | T3_inv_5 | 1/5 → 3 | **3** |
  | T4_inv_7 | 1/7 → 184 | **184** |
  | T5_inv_11 | 1/11 → 192 | **192** |
  | T6_inv_13 | 1/13 → 139 | **139** |
  | T7_sum_100 | Σp≤100 → 41 | **41** |
  | T8_sum_1000 | Σp≤1000 → 151 | **151** |
  | T9_sum_10000 | Σp≤10000 → 77 | **77** |
- **可用**：素数倒数和 mod 1e9+7（再 %256）：1/2→4、1/3→88、1/5→3、1/7→184、1/11→192、1/13→139；Σ_{p≤100}→41、Σ≤1000→151、Σ≤10000→77。
- **注意**：仅 T≤10000（1229 个素数求逆）；p=1e9+7；不证明倒数和性质；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r627` + MD `批 556`；行数 129 不变；`miscompile_probes` 572→**573/573**；tests 2498→**2499**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/32（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R33（批 557）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
