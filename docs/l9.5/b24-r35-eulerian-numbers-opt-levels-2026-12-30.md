# B24-R35（B24 第三十五轮；GAP-25 / GL-11j 批 399）——**欧拉数 A(n,k)（n 排列恰 k 个降位；递推 A(n,k)=(k+1)A(n−1,k)+(n−k)A(n−1,k−1)；1..20 一维 [i64; 441] stride 21）4 O 级**（9 形状）；`miscompile_probes` 416/416；tests 2342；**B24 35/40**——2026-12-30

> **状态（B24-R35，2026-12-30）**：**B24 第三十五轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/35（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 399：欧拉数 A(n,k)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r35/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r35_eulerian_numbers_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_A3_1 | 4 | **4** |
  | T2_A4_1 | 11 | **11** |
  | T3_A5_1 | 26 | **26** |
  | T4_A5_2 | 66 | **66** |
  | T5_A6_2_mod256 | 46 | **46** |
  | T6_A7_3_mod256 | 112 | **112** |
  | T7_A10_4_mod256 | 146 | **146** |
  | T8_A15_7_mod256 | 192 | **192** |
  | T9_A20_10_mod256 | 138 | **138** |
- **可用**：一维 `[i64; 441]` 展平 21×21（stride 21）；e[21]=A(1,0)=1；n=2..20：k=0..n−1：v=(k+1)*e[(n−1)*21+k]；k>0 时 v+=(n−k)*e[(n−1)*21+k−1]；e[n*21+k]=v；A(3,1)=4、A(4,1)=11、A(5,1)=26、A(5,2)=66、A(6,2)=302→46、A(7,3)=2416→112、A(10,4)=1310354→146、A(15,7)=447538817472→192、A(20,10)=679562217794156938→138。
- **注意**：仅 n≤20（最大项 679562217794156938 在 i64 内）；>255 显式 %256；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r470` + MD `批 399`；行数 129 不变；`miscompile_probes` 415→**416/416**；tests 2341→**2342**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/35（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R36（批 400）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
