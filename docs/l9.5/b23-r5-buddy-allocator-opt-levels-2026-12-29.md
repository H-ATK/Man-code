# B23-R5（B23 第五轮；GAP-25 / GL-11j 批 329）——**伙伴系统 allocator（free list/分裂/合并/伙伴地址）4 O 级**（9 形状）；`miscompile_probes` 346/346；tests 2272；**B23 5/40**——2026-12-29

> **状态（B23-R5，2026-12-29）**：**B23 第五轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/5（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 329：伙伴系统 allocator）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r5/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r5_buddy_allocator_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；16 块（order 4）；12 步：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_success | 成功 5 | **5** |
  | T2_fail | 失败 3 | **3** |
  | T3_merges | 合并 2 | **2** |
  | T4_first_addr | 首次 0 | **0** |
  | T5_second_addr | 4 | **4** |
  | T6_third_addr | 8 | **8** |
  | T7_after_merge_addr | 0 | **0** |
  | T8_alloc16_addr | 0 | **0** |
  | T9_final_freecnt | 末空闲 0 | **0** |
- **可用**：`p2=[1,2,4,8,16]`；free list 平铺 `fl[5×8]`+`fc[5]`（初始 order4 addr0）；alloc(k)：向上取 order → 找最小 oo 有空 → pop → `while oo>o: oo−=1; buddy=a+p2[oo]; push`；free(a,size)：`b=a^p2[o]` 在 free[o] 中则移除、`a=min(a,b)`、o++、merges++，否则停止（go=0），最后 push 到当前 order；`^` 异或。
- **注意**：仅 16 块/order 4、12 步、单线程；free 列表 FIFO 取首，未测多种 order/free 顺序；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r400` + MD `批 329`；行数 129 不变；`miscompile_probes` 345→**346/346**；tests 2271→**2272**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:56`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/5（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R6（批 330）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
