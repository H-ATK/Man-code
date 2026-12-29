# B25-R18（B25 第十八轮；GAP-25 / GL-11j 批 422）——**最大质因数 LPF(n)（试除 d=2..√m，除尽时记 best=d；余 m>1 则 best=m；2..100 求和 mod 256）4 O 级**（9 形状）；`miscompile_probes` 439/439；tests 2365；**B25 18/40**——2026-12-30

> **状态（B25-R18，2026-12-30）**：**B25 第十八轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/18（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 422：最大质因数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r18/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r18_lpf_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_lpf_2 | 2 | **2** |
  | T2_lpf_12 | 3 | **3** |
  | T3_lpf_35 | 7 | **7** |
  | T4_lpf_46 | 23 | **23** |
  | T5_lpf_97 | 97 | **97** |
  | T6_lpf_100 | 5 | **5** |
  | T7_lpf_999 | 37 | **37** |
  | T8_lpf_2024 | 23 | **23** |
  | T9_sum_lpf_2_100_mod256 | 123 | **123** |
- **可用**：`lpf(n)`：m=n、best=0、d=2 起 while d²≤m：while m%d==0：best=d、m/=d；d++；循环后 m>1 → best=m；数据：2→2、12→3、35→7、46→23、97→97、100→5、999→37、1000→5、2024→23、2310→11、1024→2；ΣLPF(2..100) mod 256=123。
- **注意**：仅所列 n≤2024 与 2..100 求和；未测大 n/整个数表；不证明性质；输入写死；exit code 低 8 位（≤123）。
- **矩阵**：JSON `summary.r493` + MD `批 422`；行数 129 不变；`miscompile_probes` 438→**439/439**；tests 2364→**2365**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R18 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/18（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R19（批 423）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
