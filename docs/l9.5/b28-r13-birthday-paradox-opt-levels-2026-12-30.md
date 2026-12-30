# B28-R13（B28 第十三轮；GAP-25 / GL-11j 批 537）——**生日悖论（k 人无碰撞概率 mod 1e9+7：k=10/20/23/30/40/50/60/70/80）4 O 级**（9 形状）；`miscompile_probes` 554/554；tests 2480；**B28 13/40**——2026-12-30

> **状态（B28-R13，2026-12-30）**：**B28 第十三轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/13（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 537：生日悖论（无碰撞概率 mod p））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r13/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r13_birthday_paradox_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_k_10 | k=10 → 9 | **9** |
  | T2_k_20 | k=20 → 123 | **123** |
  | T3_k_23 | k=23 → 74（首次 <1/2） | **74** |
  | T4_k_30 | k=30 → 154 | **154** |
  | T5_k_40 | k=40 → 220 | **220** |
  | T6_k_50 | k=50 → 255 | **255** |
  | T7_k_60 | k=60 → 137 | **137** |
  | T8_k_70 | k=70 → 235 | **235** |
  | T9_k_80 | k=80 → 41 | **41** |
- **可用**：生日悖论（无碰撞概率 mod 1000000007→%256）：k=10→9、20→123、23→74（258020682 < p/2 → 首次过半）、30→154、40→220、50→255、60→137、70→235、80→41。
- **注意**：仅 k=10..80；p=1e9+7；概率 mod p 再 mod 256；不证明概率模型；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r608` + MD `批 537`；行数 129 不变；`miscompile_probes` 553→**554/554**；tests 2479→**2480**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/13（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R14（批 538）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
