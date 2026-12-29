# B25-R10（B25 第十轮；GAP-25 / GL-11j 批 414）——**Stern 二原子序列（s(0)=0、s(1)=1；s(2n)=s(n)；s(2n+1)=s(n)+s(n+1)；递归）4 O 级**（9 形状）；`miscompile_probes` 431/431；tests 2357；**B25 10/40**——2026-12-30

> **状态（B25-R10，2026-12-30）**：**B25 第十轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/10（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 414：Stern 二原子序列）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r10/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r10_stern_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_s3 | 2 | **2** |
  | T2_s5 | 3 | **3** |
  | T3_s9 | 4 | **4** |
  | T4_s11 | 5 | **5** |
  | T5_s15 | 4 | **4** |
  | T6_s63 | 6 | **6** |
  | T7_s100 | 7 | **7** |
  | T8_sum_1_64_mod256 | 109 | **109** |
  | T9_max_1_256 | 34 | **34** |
- **可用**：递归 `stern(n)`：n==0→0；n==1→1；n 偶→stern(n/2)；n 奇→stern(n/2)+stern(n/2+1)；数据：s(3)=2、s(5)=3、s(9)=4、s(11)=5、s(15)=4、s(63)=6、s(100)=7；Σ1..64=365→109；max 1..256=34。
- **注意**：仅 n≤256 的取样/求和/最大值；未测 Stern–Brocot 树/连分数性质；不证明公式；输入写死；exit code 低 8 位（≤109）。
- **矩阵**：JSON `summary.r485` + MD `批 414`；行数 129 不变；`miscompile_probes` 430→**431/431**；tests 2356→**2357**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R10 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/10（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R11（批 415）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
