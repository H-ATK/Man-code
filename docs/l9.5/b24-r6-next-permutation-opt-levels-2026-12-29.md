# B24-R6（B24 第六轮；GAP-25 / GL-11j 批 370）——**下一个排列（字典序枚举/后缀反转/回绕复位）4 O 级**（9 形状）；`miscompile_probes` 387/387；tests 2313；**B24 6/40**——2026-12-29

> **状态（B24-R6，2026-12-29）**：**B24 第六轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/6（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 370：下一个排列）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r6/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r6_next_permutation_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；[1,2,3] 字典序：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_count | 6 | **6** |
  | T2_step2 | 213 | **213** |
  | T3_step4_first | 3 | **3** |
  | T4_step5_last | 1 | **1** |
  | T5_wrap_first | 123 | **123** |
  | T6_step1 | 132 | **132** |
  | T7_step3 | 231 | **231** |
  | T8_wrap_flag | 1 | **1** |
  | T9_rank_312 | 4 | **4** |
- **可用**：`nxt(a: &mut [i64], n) -> 0/1`：i=n−2 向前找 `a[i]<a[i+1]`；无 → 0（回绕）；j=n−1 找 `a[j]>a[i]`；swap(a[i],a[j])；反转 i+1..n−1；`code(a)=a0*100+a1*10+a2`；主循环记录 seq[0..6]（回绕时把 a 复位 [1,2,3]，seq[6]=123），wf 标志，cnt=6；**exit code 低 8 位**→故 T3/T4 取 `seq[4]/100`（312→3）与 `seq[5]%10`（321→1）避免 312/321 被截断。
- **注意**：仅 3 元 [1,2,3]/全枚举；未测含重复元素/自定义比较器/大 n；输入写死；exit code 低 8 位。
- **教训**：exit code 仅低 8 位——3 位数 312→56、321→65；改用首/末位或在 0..255 内设计。
- **矩阵**：JSON `summary.r441` + MD `批 370`；行数 129 不变；`miscompile_probes` 386→**387/387**；tests 2312→**2313**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/6（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R7（批 371）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
