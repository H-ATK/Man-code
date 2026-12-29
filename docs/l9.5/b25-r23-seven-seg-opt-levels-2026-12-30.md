# B25-R23（B25 第二十三轮；GAP-25 / GL-11j 批 427）——**七段数码管（7-segment masks：0..9 的 a..g 位掩码；popcount；n 的段数和；6 段数字个数；段切换 XOR popcount）4 O 级**（9 形状）；`miscompile_probes` 444/444；tests 2370；**B25 23/40**——2026-12-30

> **状态（B25-R23，2026-12-30）**：**B25 第二十三轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/23（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 427：七段数码管）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r23/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r23_seven_seg_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_seg_sum_0_9 | 49 | **49** |
  | T2_seg_2024 | 20 | **20**（见瞬态） |
  | T3_seg_8888 | 28 | **28** |
  | T4_seg_1977 | 14 | **14** |
  | T5_count_6seg | 3 | **3** |
  | T6_max_seg | 7 | **7** |
  | T7_min_seg | 2 | **2** |
  | T8_trans_1_2 | 5 | **5** |
  | T9_trans_total_0_8 | 28 | **28** |
- **可用**：7 段掩码 ms=[63,6,91,79,102,109,125,7,127,111]（a=1,b=2,c=4,d=8,e=16,f=32,g=64）；pc(x) 数 1 位；dseg(d)=pc(ms[d])；segsum(n) 逐位 n%10；trans(a,b)=pc(ms[a]^ms[b])；seg(0..9) 位数 [6,2,5,5,4,5,6,3,7,6]；seg(2024)=20、8888=28、1977=14；6 段数字 {0,6,9} 共 3；max 7（8）、min 2（1）；trans(1,2)=5；Σtrans(0..8)=28。
- **注意**：仅十进制数字/上述 n 值；未测十六进制/负号/小数点/驱动电路；不证明编码；输入写死；exit code 低 8 位（≤49）。
- **瞬态（如实记，第 2 次「单 O 级偶发 1」）**：首次批量跑 **T2_seg_2024 的 -O2 一次返回 1**（其余 20；stderr 空）；随后该探针 `-O0/-O2/-O3/-Os` 各重跑 12 次 = **48/48 = 20**；定向 cargo 测试 4 O 级通过。**第 1 次为 B25-R12 T8_pell_x_12 -O0 一次 1（12/12 复查未复现）**；未定位原因（疑环境/临时目录瞬态，非确定性差异）；不新开 IR/P0；**不称 clean**；记 P-795；若再复现报 Lead。
- **矩阵**：JSON `summary.r498` + MD `批 427`；行数 129 不变；`miscompile_probes` 443→**444/444**；tests 2369→**2370**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R23 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/23（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R24（批 428）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
