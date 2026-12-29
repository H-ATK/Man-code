# B25-R16（B25 第十六轮；GAP-25 / GL-11j 批 420）——**埃及分数贪心分解（Fibonacci–Sylvester：q=⌈d/n⌉；n/d−1/q=(nq−d)/(dq)；约分；项数/末分母）4 O 级**（9 形状）；`miscompile_probes` 437/437；tests 2363；**B25 16/40**——2026-12-30

> **状态（B25-R16，2026-12-30）**：**B25 第十六轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/16（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 420：埃及分数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r16/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r16_egyptian_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位；468 mod 256=212、4070 mod 256=230）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_terms_2_3 | 2 | **2** |
  | T2_terms_3_4 | 2 | **2** |
  | T3_terms_4_5 | 3 | **3** |
  | T4_terms_5_6 | 2 | **2** |
  | T5_terms_5_7 | 3 | **3** |
  | T6_terms_8_11 | 4 | **4** |
  | T7_last_5_7 | 70 | **70** |
  | T8_last_4_13_mod256 | 468→212 | **212** |
  | T9_last_8_11_mod256 | 4070→230 | **230** |
- **可用**：gcd 欧几里得；`egypt_terms(n,d)`/`egypt_last(n,d)`：while n>0：q=(d+n−1)/n；记录 q；n=n·q−d；d=d·q；g=gcd(n,d)；n/=g；d/=g；序列：2/3=[2,6]、3/4=[2,4]、4/5=[2,4,20]、5/6=[2,3]、5/7=[2,5,70]、6/7=[2,3,42]、7/8=[2,3,24]、7/15=[3,8,120]、4/13=[4,18,468]、5/13=[3,20,780]、8/11=[2,5,37,4070]。
- **注意**：仅所列 (n,d)（小分数）；贪心解（未必最少项）；末分母 468/4070 >255 故 mod 256（212/230）；输入写死；exit code 低 8 位；未测溢出边界/大分数。
- **矩阵**：JSON `summary.r491` + MD `批 420`；行数 129 不变；`miscompile_probes` 436→**437/437**；tests 2362→**2363**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R16 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/16（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R17（批 421）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
