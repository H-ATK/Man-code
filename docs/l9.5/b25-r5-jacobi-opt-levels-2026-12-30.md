# B25-R5（B25 第五轮；GAP-25 / GL-11j 批 409）——**Jacobi 符号（二次互反/2 的幂剥离算法；输出编码 0→0、1→1、−1→2）4 O 级**（9 形状）；`miscompile_probes` 426/426；tests 2352；**B25 5/40**——2026-12-30

> **状态（B25-R5，2026-12-30）**：**B25 第五轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/5（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 409：Jacobi 符号）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r5/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r5_jacobi_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位；−1 编码为 2）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_J2_15 | 1 | **1** |
  | T2_J5_15 | 0 | **0** |
  | T3_J7_15 | −1→2 | **2** |
  | T4_J2_21 | −1→2 | **2** |
  | T5_J3_35 | 1 | **1** |
  | T6_J5_21 | 1 | **1** |
  | T7_J11_91 | −1→2 | **2** |
  | T8_J3_9 | 0 | **0** |
  | T9_J2_25 | 1 | **1** |
- **可用**：`jacobi_enc(a,n)`：a%=n；r=1；while a!=0：a 偶则 a/=2 且 n%8∈{3,5} 时 r=−r；交换 a,n；a%4==3 && n%4==3 时 r=−r；a%=n；结束后 n!=1→0；r==−1→2（否则 r）；data：J(2,15)=1、J(5,15)=0、J(7,15)=−1、J(2,21)=−1、J(3,35)=1、J(5,21)=1、J(11,91)=−1、J(3,9)=0、J(2,25)=1。
- **注意**：仅所列 (a,n)（合数 n）；−1 以 2 编码（exit code 255 会与失败混淆，故编码）；不证明互反律；输入写死；exit code 低 8 位（0/1/2）。
- **矩阵**：JSON `summary.r480` + MD `批 409`；行数 129 不变；`miscompile_probes` 425→**426/426**；tests 2351→**2352**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R5 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/5（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R6（批 410）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
