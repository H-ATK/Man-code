# B22-R13（B22 第十三轮；GAP-25 / GL-11j 批 297）——**BWT 与逆 BWT（旋转排序/L 列/LF 映射/复原）4 O 级**（9 形状）；`miscompile_probes` 314/314；tests 2240；**B22 13/40**——2026-12-29

> **状态（B22-R13，2026-12-29）**：**B22 第十三轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑（~18:47 查询）**；clean 0/13（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 297：BWT 与逆 BWT）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r13/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r13_bwt_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；"banana" → L="nnbaaa"：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_bwt_len | 长度 6 | **6** |
  | T2_bwt_start | 原串排序行 3 | **3** |
  | T3_bwt_L0 | L[0]='n' | **110** |
  | T4_bwt_L2 | L[2]='b' | **98** |
  | T5_bwt_L5 | L[5]='a' | **97** |
  | T6_inv_first | 逆变换 'b' | **98** |
  | T7_inv_last | 逆变换 'a' | **97** |
  | T8_inv_mid | 逆变换 'n' | **110** |
  | T9_bwt_sum | 和 609%256 | **97** |
- **可用**：`cmp_rot(c,n,a,b)` 比较旋转（`(a+k)%n`）；`bwt(s) [i64; 16]` 返回 `[n, 原串行, L[0..n]]`（选择排序 order）；`inverse_at(res,pos)`：F=排序 L、`LF[i]=less+occ`、`row=start; ans=F[row]; row=LF[row]`；`break`。
- **注意**：无哨兵 `$`（原串行由排序确定，仅供测试）；选择排序 O(n²)；不处理相同旋转歧义；输入 "banana" 写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r368` + MD `批 297`；行数 129 不变；`miscompile_probes` 313→**314/314**；tests 2239→**2240**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 18:51`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~18:47）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；R11 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/13（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R14（批 298）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
