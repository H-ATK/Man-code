# B25-R22（B25 第二十二轮；GAP-25 / GL-11j 批 426）——**图灵机（3 状态 2 符号 Busy Beaver 冠军机；tape[61] 中央起；转移表 ws/mvs/nsts；步数/1 个数/头偏移/最大偏移）4 O 级**（9 形状）；`miscompile_probes` 443/443；tests 2369；**B25 22/40**——2026-12-30

> **状态（B25-R22，2026-12-30）**：**B25 第二十二轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/22（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 426：图灵机 BB(3)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r22/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r22_turing_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_steps | 14 | **14** |
  | T2_ones_final | 6 | **6** |
  | T3_ones_t1 | 1 | **1** |
  | T4_ones_t3 | 2 | **2** |
  | T5_ones_t4 | 3 | **3** |
  | T6_ones_t6 | 4 | **4** |
  | T7_ones_t10 | 4 | **4** |
  | T8_final_head_offset | 2 | **2** |
  | T9_max_head_offset | 4 | **4** |
- **可用**：3 状态 2 符号 BB(3) 冠军机：A(0→1,R,B；1→1,R,H)、B(0→0,R,C；1→1,R,B)、C(0→1,L,C；1→1,L,A)；表 ws=[1,1,0,1,1,1]、mvs=[1,1,1,1,−1,−1]、nsts=[1,3,2,1,2,0]（idx=st·2+sym）；tape[61] 中心 30；while st≠3 且 steps<1000；记录 steps、ones、头偏移、最大偏移；结果 steps=14、ones=6、终头偏移=2、maxoff=4；ones 1→1、3→2、4→3、6→4、10→4。
- **注意**：仅单一 BB(3) 冠军机、61 格磁带、1000 步上限；未测 BB(4)/多带/停机判定；不证明 BB 性质；输入写死；exit code 低 8 位（≤14）。
- **矩阵**：JSON `summary.r497` + MD `批 426`；行数 129 不变；`miscompile_probes` 442→**443/443**；tests 2368→**2369**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R22 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/22（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R23（批 427）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
