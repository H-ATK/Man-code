# B28-R34（B28 第三十四轮；GAP-25 / GL-11j 批 558）——**三次剩余计数（cr(p)=#{x³ mod p：x∈[0,p)}：p=5/7/11/13/19/31/37/97/1009）4 O 级**（9 形状）；`miscompile_probes` 575/575；tests 2501；**B28 34/40**——2026-12-30

> **状态（B28-R34，2026-12-30）**：**B28 第三十四轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/34（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 558：三次剩余计数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r34/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r34_cubic_residues_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_cr_5 | cr(5)=5 | **5** |
  | T2_cr_7 | cr(7)=3 | **3** |
  | T3_cr_11 | cr(11)=11 | **11** |
  | T4_cr_13 | cr(13)=5 | **5** |
  | T5_cr_19 | cr(19)=7 | **7** |
  | T6_cr_31 | cr(31)=11 | **11** |
  | T7_cr_37 | cr(37)=13 | **13** |
  | T8_cr_97 | cr(97)=33 | **33** |
  | T9_cr_1009_mod256 | cr(1009)=337→81 | **81** |
- **可用**：三次剩余计数（含 0）：cr(5)=5、cr(7)=3、cr(11)=11、cr(13)=5、cr(19)=7、cr(31)=11、cr(37)=13、cr(97)=33、cr(1009)=337→81；公式 (p−1)/gcd(3,p−1)+1。
- **注意**：仅所列素数 p≤1009 的枚举；不证明三次剩余公式；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r629` + MD `批 558`；行数 129 不变；`miscompile_probes` 574→**575/575**；tests 2500→**2501**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/34（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R35（批 559）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
