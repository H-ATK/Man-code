# B27-R40（B27 第四十轮；GAP-25 / GL-11j 批 524）——**整数平方根之和（isqrt 二分＋Σ⌊√n⌋ mod256：100/1000/10000/100000；边界 99/100/9999/10000/999999）4 O 级**（9 形状）；`miscompile_probes` 541/541；tests 2467；**B27 40/40**——2026-12-30

> **状态（B27-R40，2026-12-30）**：**B27 第四十轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~14:50）：B25 success 40；B26 success 40；B27 success 19；in_progress 9；queued 1；failure 1（R3）；clean 0/40（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 524：整数平方根之和 Σ⌊√n⌋）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b27r40/`（9 `.man` + README）；新测试 `miscompile_probes::b27_r40_isqrt_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_isum_100 | Σ floor√n (1..100) mod256（113） | **113** |
  | T2_isum_1000 | →135 | **135** |
  | T3_isum_10000 | →246 | **246** |
  | T4_isum_100000 | →234 | **234** |
  | T5_isq_99 | isqrt(99)=9 | **9** |
  | T6_isq_100 | isqrt(100)=10 | **10** |
  | T7_isq_9999 | isqrt(9999)=99 | **99** |
  | T8_isq_10000 | isqrt(10000)=100 | **100** |
  | T9_isq_999999_mod256 | isqrt(999999)=999→231 | **231** |
- **可用**：整数平方根：Σ_{n≤100}⌊√n⌋→113、≤1000→135、≤10000→246、≤100000→234（mod256）；isqrt(99)=9、isqrt(100)=10、isqrt(9999)=99、isqrt(10000)=100、isqrt(999999)=999→231；isqrt(0)=0。
- **注意**：仅 T≤100000 与所列边界；用 mid<=x/mid 避免 mid² 溢出；不证明求和公式；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r595` + MD `批 524`；行数 129 不变；`miscompile_probes` 540→**541/541**；tests 2466→**2467**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~14:50 查询）/ 门 / 锁
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B27 clean 0/40（B24 clean 0/40）；不称 clean**。
- **下一步**：B27-R41（批 525）起直至 40/40；B27 40/40 后不停、自动开 B28 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R40）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **541 passed / 0 failed**（1722.94s）；R40 树（含 b27r1–b27r40 新测）；逐次 stderr 空。
- **clean 仍 0/40**（全量门未跑）→ 不称 clean。

## 4. CI 回填（~19:00 查询）
- success 29（R1–R2、R4–R30）；in_progress 10（R31–R40）；failure 1；queued 0。
- 判读：未全绿 → 不称 clean；B27 clean 0/40。
