# B23-R32（B23 第三十二轮；GAP-25 / GL-11j 批 356）——**中点圆光栅化（八分对称/8 向镜像去重/决策参数/点集计数）4 O 级**（9 形状）；`miscompile_probes` 373/373；tests 2299；**B23 32/40**——2026-12-29

> **状态（B23-R32，2026-12-29）**：**B23 第三十二轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:40，runs 2655–2694）：B23 R1–R13、R15、R17 success（15）；R16、R18–R21、R23–R29 in_progress（12）；R22 failure（run 2687，windows-latest 的 LLVM/QEMU 设置步失败；另 3 job success；tests skipped；failure 保留不 rerun）；R14 无独立 run（Lead D461 [skip ci]）；R30 待跑；B22 窗口 R29–R40 success（12）；B21 success 40（前次）**；clean 0/32（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 356：中点圆光栅化）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r32/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r32_midpoint_circle_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_r5 | 28 | **28** |
  | T2_oct_len_r5 | 4 | **4** |
  | T3_maxx_r5 | 5 | **5** |
  | T4_n_r3 | 16 | **16** |
  | T5_oct_len_r3 | 3 | **3** |
  | T6_oct_last_x_r5 | 3 | **3** |
  | T7_oct_last_y_r5 | 4 | **4** |
  | T8_xgt0_r5 | 13 | **13** |
  | T9_xge0_r3 | 9 | **9** |
- **可用**：`vis[121]` 11×11 网格（偏移 +5）去重；`x=0,y=r,d=1−r`；`while x<=y`：对 (x,y) 做 2 次 swap × 4 符号组合（`sw<2`、`s1/s2` 从 −1 到 1 步 2）共 8 向标记去重计数；`d<0` → `d+=2x+3`；否则 `d+=2(x−y)+5; y−=1`；x+=1；octlen++、记 last (x,y)；统计 x>0、x≥0、max|x|。
- **注意**：仅 r=5/r=3 两圆；仅整数像素点集/8 对称；未测椭圆/填充/反走样；输入写死；exit code 低 8 位。
- **教训**：未读的局部变量会产生 `W-UNUSED-VARIABLE` → 计入 guard 后 stderr 空。
- **矩阵**：JSON `summary.r427` + MD `批 356`；行数 129 不变；`miscompile_probes` 372→**373/373**；tests 2298→**2299**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~22:40 里程碑查询）/ 门 / 锁
- **CI 查询（~22:40，runs 2655–2694）**：B23 **R1–R13、R15、R17 success（15）**；**R16、R18–R21、R23–R29 in_progress（12）**；**R22 failure（run 2687，commit 8d61459f）**——windows-latest job 在 **“LLVM 23.1.7 + QEMU (Windows test oracle)”设置步失败**，该 job Format/Clippy/Tests 被 skipped；其余 3 job success → **非测试断言失败（工具链/环境设置步）**；**failure 保留、不 rerun（按规则）**；R14 无独立 run（Lead D461 [skip ci]）；B22 窗口 R29–R40 success（12；B22 全 40 success）；B21 R1–R40 success（40，前次）。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/32（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R33（批 357）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
