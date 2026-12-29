# B24-R7（B24 第七轮；GAP-25 / GL-11j 批 371）——**栅栏密码 3 轨（锯齿分配/逐轨读取/计数/解密重构/往返）4 O 级**（9 形状）；`miscompile_probes` 388/388；tests 2314；**B24 7/40**——2026-12-29

> **状态（B24-R7，2026-12-29）**：**B24 第七轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/7（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 371：栅栏密码 3 轨）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r7/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r7_rail_fence_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；"WEAREDISCOVEREDFLEEATONCE"(25) → "WECRLTEERDSOEEFEAOCAIVDEN"：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_len | 25 | **25** |
  | T2_ct0 | 87 | **87** |
  | T3_ct1 | 69 | **69** |
  | T4_ct5 | 84 | **84** |
  | T5_ct_last | 78 | **78** |
  | T6_sum_mod256 | 50 | **50** |
  | T7_rail0_cnt | 7 | **7** |
  | T8_rail1_cnt | 12 | **12** |
  | T9_roundtrip | 1 | **1** |
- **可用**：pt 码数组 25；r0/r1/r2 三轨数组+n0/n1/n2；r=0,dr=1：先按 r 存轨，`r==0→dr=1`、`r==2→dr=−1`，r+=dr；读轨拼 ct；解密：重算 pat[25] 与 cnt[3]，按 cnt 切 ct 成 b0/b1/b2，再按 pat 顺序取回比 pt → ok；sm=Σct[ ]；往返 ok=1。
- **注意**：仅 3 轨/1 组 25 字明文；未测其他轨数/空格/小写/长文本；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r442` + MD `批 371`；行数 129 不变；`miscompile_probes` 387→**388/388**；tests 2313→**2314**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/7（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R8（批 372）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
