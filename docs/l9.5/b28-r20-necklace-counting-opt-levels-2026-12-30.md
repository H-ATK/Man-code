# B28-R20（B28 第二十轮；GAP-25 / GL-11j 批 544）——**项链计数（Burnside：N(n,k)=(1/n)Σφ(d)k^{n/d}：(6,3)/(10,2)/(12,3)/(8,2)/(9,3)/(5,4)/(7,2)/(10,3)/(12,2)）4 O 级**（9 形状）；`miscompile_probes` 561/561；tests 2487；**B28 20/40**——2026-12-30

> **状态（B28-R20，2026-12-30）**：**B28 第二十轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/20（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 544：项链计数（Burnside 引理））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r20/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r20_necklaces_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n6_k3 | N(6,3)=130 | **130** |
  | T2_n10_k2 | N(10,2)=108 | **108** |
  | T3_n12_k3_mod256 | N(12,3)=44368→80 | **80** |
  | T4_n8_k2 | N(8,2)=36 | **36** |
  | T5_n9_k3_mod256 | N(9,3)=2195→147 | **147** |
  | T6_n5_k4 | N(5,4)=208 | **208** |
  | T7_n7_k2 | N(7,2)=20 | **20** |
  | T8_n10_k3_mod256 | N(10,3)=5934→46 | **46** |
  | T9_n12_k2_mod256 | N(12,2)=352→96 | **96** |
- **可用**：项链计数（Burnside/A000031 等）：N(6,3)=130、N(10,2)=108、N(12,3)=44368→80、N(8,2)=36、N(9,3)=2195→147、N(5,4)=208、N(7,2)=20、N(10,3)=5934→46、N(12,2)=352→96。
- **注意**：仅所列 (n,k) 对（k^n 在 i64 内）；不证明 Burnside；未测更大 n,k；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r615` + MD `批 544`；行数 129 不变；`miscompile_probes` 560→**561/561**；tests 2486→**2487**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/20（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R21（批 545）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R20）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **561 passed / 0 failed**（1767.57s）；R20 树（含 b28r1–b28r20 新测）；逐次 stderr 空。
- **clean 仍 0/20**（全量门未跑）→ 不称 clean。
