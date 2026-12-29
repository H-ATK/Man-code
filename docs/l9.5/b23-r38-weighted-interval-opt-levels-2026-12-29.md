# B23-R38（B23 第三十八轮；GAP-25 / GL-11j 批 362）——**带权区间调度（按结束排序/p 前缀/DP/回溯选区间）4 O 级**（9 形状）；`miscompile_probes` 379/379；tests 2305；**B23 38/40**——2026-12-29

> **状态（B23-R38，2026-12-29）**：**B23 第三十八轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:40，runs 2655–2694）：B23 R1–R13、R15、R17 success（15）；R16、R18–R21、R23–R29 in_progress（12）；R22 failure（run 2687，windows-latest 的 LLVM/QEMU 设置步失败；另 3 job success；tests skipped；failure 保留不 rerun）；R14 无独立 run（Lead D461 [skip ci]）；R30 待跑；B22 窗口 R29–R40 success（12）；B21 success 40（前次）**；clean 0/38（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 362：带权区间调度）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r38/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r38_weighted_interval_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；6 区间 [(1,3,5),(3,4,4),(2,5,6),(5,7,8),(6,8,3),(8,10,6)]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_max_weight | 23 | **23** |
  | T2_count_selected | 4 | **4** |
  | T3_sum_starts_sel | 17 | **17** |
  | T4_sum_ends_sel | 24 | **24** |
  | T5_dp1 | 9 | **9** |
  | T6_dp3 | 17 | **17** |
  | T7_p3 | 2 | **2** |
  | T8_first_sel_end | 3 | **3** |
  | T9_last_sel_end | 10 | **10** |
- **可用**：`st/en/wt[6]`（已按 end 升序）；`p[6]`：对每 i 从 i−1 向下找 `en[j] <= st[i]` 的首个 j（否则 −1）；DP：`take=wt[i]+dp[p[i]]`（p≥0 时）、`skip=dp[i−1]`（i>0 时）、`dp[i]=max`；回溯：k=5 向下：`take>skip` → 选（`se[cnt]=en[k]`、cnt++、sums+=st[k]、sume+=en[k]、`k=p[k]`）否则 `k−=1`；选中首/末终点 = `se[cnt−1]`/`se[0]`。
- **注意**：仅 6 区间 1 组数据；未测排序实现（输入已排序）/未测「同 end」次序/区间开闭边界变体；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r433` + MD `批 362`；行数 129 不变；`miscompile_probes` 378→**379/379**；tests 2304→**2305**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~22:40 里程碑查询）/ 门 / 锁
- **CI 查询（~22:40，runs 2655–2694）**：B23 **R1–R13、R15、R17 success（15）**；**R16、R18–R21、R23–R29 in_progress（12）**；**R22 failure（run 2687，commit 8d61459f）**——windows-latest job 在 **“LLVM 23.1.7 + QEMU (Windows test oracle)”设置步失败**，该 job Format/Clippy/Tests 被 skipped；其余 3 job success → **非测试断言失败（工具链/环境设置步）**；**failure 保留、不 rerun（按规则）**；R14 无独立 run（Lead D461 [skip ci]）；B22 窗口 R29–R40 success（12；B22 全 40 success）；B21 R1–R40 success（40，前次）。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/38（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R39（批 363）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
