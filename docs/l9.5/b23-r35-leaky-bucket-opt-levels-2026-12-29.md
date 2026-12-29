# B23-R35（B23 第三十五轮；GAP-25 / GL-11j 批 359）——**漏桶限流（容量 5/恒定漏水率 1/先漏后入/溢出拒绝/水位峰值）4 O 级**（9 形状）；`miscompile_probes` 376/376；tests 2302；**B23 35/40**——2026-12-29

> **状态（B23-R35，2026-12-29）**：**B23 第三十五轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:40，runs 2655–2694）：B23 R1–R13、R15、R17 success（15）；R16、R18–R21、R23–R29 in_progress（12）；R22 failure（run 2687，windows-latest 的 LLVM/QEMU 设置步失败；另 3 job success；tests skipped；failure 保留不 rerun）；R14 无独立 run（Lead D461 [skip ci]）；R30 待跑；B22 窗口 R29–R40 success（12）；B21 success 40（前次）**；clean 0/35（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 359：漏桶限流）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r35/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r35_leaky_bucket_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；6 时刻入水 [3,4,1,2,3,2]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_accepted | 4 | **4** |
  | T2_rejected | 2 | **2** |
  | T3_final_water | 4 | **4** |
  | T4_accepted_vol | 9 | **9** |
  | T5_rejected_vol | 6 | **6** |
  | T6_max_water | 5 | **5** |
  | T7_first_reject_t | 1 | **1** |
  | T8_water_t3 | 3 | **3** |
  | T9_max_water_t | 4 | **4** |
- **可用**：`amts[6]`；每 tick：先漏 `w=max(0,w−rate)`；`a=amts[t]`；`w+a<=cap` → `w+=a`、acc++、accv+=a、更新峰值 mx/mt；否则 rej++、rejv+=a、记 first（首个拒绝时刻）；记录 t==3 的水位；末水位 w。
- **注意**：容量 5/速率 1/6 时刻/先漏后入；固定整数水量；无突发缓冲/并发/分布式；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r430` + MD `批 359`；行数 129 不变；`miscompile_probes` 375→**376/376**；tests 2301→**2302**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~22:40 里程碑查询）/ 门 / 锁
- **CI 查询（~22:40，runs 2655–2694）**：B23 **R1–R13、R15、R17 success（15）**；**R16、R18–R21、R23–R29 in_progress（12）**；**R22 failure（run 2687，commit 8d61459f）**——windows-latest job 在 **“LLVM 23.1.7 + QEMU (Windows test oracle)”设置步失败**，该 job Format/Clippy/Tests 被 skipped；其余 3 job success → **非测试断言失败（工具链/环境设置步）**；**failure 保留、不 rerun（按规则）**；R14 无独立 run（Lead D461 [skip ci]）；B22 窗口 R29–R40 success（12；B22 全 40 success）；B21 R1–R40 success（40，前次）。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/35（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R36（批 360）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
