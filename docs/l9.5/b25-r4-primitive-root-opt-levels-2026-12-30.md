# B25-R4（B25 第四轮；GAP-25 / GL-11j 批 408）——**乘法阶与最小原根（a^k≡1 mod p 的最小 k；原根 g 使 ord(g)=p−1；逐 g 试）4 O 级**（9 形状）；`miscompile_probes` 425/425；tests 2351；**B25 4/40**——2026-12-30

> **状态（B25-R4，2026-12-30）**：**B25 第四轮**（外部主线 AI 唯一 core writer，D459/D460；B24 40/40 收口 `17a52a76`/终稿 `b24-final-2026-12-30.md` 后不停自动开 B25）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 里程碑查询（~01:40）：B24 success 18；failure 2（R6/R7 windows 设置步，保留不 rerun）；in_progress 15；queued 5；B24 clean 0/40；B25 clean 0/4（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 408：乘法阶与最小原根）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b25r4/`（9 `.man` + README）；新测试 `miscompile_probes::b25_r4_primitive_root_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_ord_2_7 | 3 | **3** |
  | T2_ord_3_7 | 6 | **6** |
  | T3_ord_2_13 | 12 | **12** |
  | T4_ord_3_13 | 3 | **3** |
  | T5_ord_2_17 | 8 | **8** |
  | T6_ord_3_17 | 16 | **16** |
  | T7_ord_2_23 | 11 | **11** |
  | T8_primroot_23 | 5 | **5** |
  | T9_primroot_41 | 6 | **6** |
- **可用**：`order(a,p)`：x=a%p、k=1；while x!=1：x=x*a%p、k++；`primroot(p)`：g=2 起 while order(g,p)!=p−1：g++；ord_7(2)=3、ord_7(3)=6、ord_13(2)=12、ord_13(3)=3、ord_17(2)=8、ord_17(3)=16、ord_23(2)=11；最小原根 mod 23=5、mod 41=6。
- **注意**：仅所列素数 p∈{7,13,17,23,41} 与小 a；不证明原根存在定理/群阶；输入写死；exit code 低 8 位（值 ≤16）。
- **矩阵**：JSON `summary.r479` + MD `批 408`；行数 129 不变；`miscompile_probes` 424→**425/425**；tests 2350→**2351**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~01:40 里程碑查询）/ 门 / 锁
- **CI 查询（~01:40）**：B24 success 18；**failure 2**（R6 run2711、R7 run2712；windows-latest LLVM/QEMU 设置步；非测试断言；**保留、不 rerun**）；in_progress 15；queued 5；B25 R1–R4 run 待生成/排队。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B25 clean 0/4（B24 clean 0/40）；不称 clean**。
- **下一步**：B25-R5（批 409）起直至 40/40；B25 40/40 后不停、自动开 B26 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
