# B25-R2（B25 第二轮；GAP-25 / GL-11j 批 406）——**Lucas 定理（C(n,k) mod p；n、k 的 p 进制逐位 C(ni,ki) 乘模 p；小组合数 comb_small）4 O 级**（9 形状）；`miscompile_probes` 423/423；tests 2349；**B25 2/40**——2026-12-30

> **状态（B25-R2，2026-12-30）**：**B25 第二轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/2（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 406：Lucas 定理 C(n,k) mod p）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r2/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r2_lucas_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_C10_3_p7 | 1 | **1** |
  | T2_C10_3_p13 | 3 | **3** |
  | T3_C20_10_p7 | 5 | **5** |
  | T4_C100_50_p7 | 4 | **4** |
  | T5_C50_25_p11 | 10 | **10** |
  | T6_C100_30_p13 | 7 | **7** |
  | T7_C123_45_p13 | 6 | **6** |
  | T8_C1000_500_p11 | 3 | **3** |
  | T9_C100_50_p13 | 0 | **0** |
- **可用**：`lucas(n,k,p)`：r=1；while n>0||k>0：ni=n%p、ki=k%p；ki>ni→0；r=r*comb_small(ni,ki)%p；n/=p、k/=p；`comb_small(n,k)`（k=min(k,n−k)；c=c*(n−k+i)/i，i=1..k）；data 如上表（模 7/11/13；含 0 例 C(100,50)%13=0）。
- **注意**：仅素数 p∈{7,11,13} 与所列 (n,k)（n≤1000）；不证明 Lucas 定理；输入写死；exit code 低 8 位（结果 <p≤13）。
- **矩阵**：JSON `summary.r477` + MD `批 406`；行数 129 不变；`miscompile_probes` 422→**423/423**；tests 2348→**2349**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18（R1–R5、R8–R20）；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15（R21–R35）；queued 5（R36–R40）；B25 R1/R2 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/2（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R3（批 407）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
