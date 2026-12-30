# B28-R40（B28 第四十轮；GAP-25 / GL-11j 批 564）——**2 的幂的数字和（s(2^k)：k=0/10/20/30/40/50/60/62；Σk=0..62 mod256；最大）4 O 级**（9 形状）；`miscompile_probes` 581/581；tests 2507；**B28 40/40**——2026-12-30

> **状态（B28-R40，2026-12-30）**：**B28 第四十轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/40（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 564：2 的幂的数字和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r40/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r40_digit_sums_powers_of_2_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_k_0 | s(2^0)=1 | **1** |
  | T2_k_10 | s(1024)=7 | **7** |
  | T3_k_20 | s(2^20)=31 | **31** |
  | T4_k_30 | s(2^30)=37 | **37** |
  | T5_k_40 | s(2^40)=61 | **61** |
  | T6_k_50 | s(2^50)=76 | **76** |
  | T7_k_60 | s(2^60)=82 | **82** |
  | T8_k_62 | s(2^62)=85 | **85** |
  | T9_sum_0_62 | Σ_{k=0..62}→26 | **26** |
- **可用**：2 的幂的数字和：s(2^0)=1、2^10=1024→7、2^20→31、2^30→37、2^40→61、2^50→76、2^60→82、2^62→85；Σ_{k=0..62}→26；最大 92。
- **注意**：仅 k≤62（2^62<2^63 于 i64 内）；未测更大 k/大数位和；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r635` + MD `批 564`；行数 129 不变；`miscompile_probes` 580→**581/581**；tests 2506→**2507**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/40（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R41（批 565）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R40）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **581 passed / 0 failed**（1511.86s）；R40 树（含 b28r1–b28r40 新测）；逐次 stderr 空。
- **clean 仍 0/40**（全量门未跑）→ 不称 clean。

## 4. CI 回填（~22:20 查询）
- success 29（R1–R21、R23–R30）；in_progress 10（R31–R40）；failure 1。
- 判读：未全绿 → 不称 clean；B28 clean 0/40。
