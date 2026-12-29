# B21-R28（B21 第二十八轮；GAP-25 / GL-11j 批 272）——**2048 滑动合并 4 O 级**（9 形状：左滑/单次合并/不二次合并/右滑/上滑/下滑/得分/终局判定/连锁）；`miscompile_probes` 289/289；tests 2215；B21 28/40——2026-12-29

> **状态（B21-R28，2026-12-29）**：**B21 第二十八轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/28（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 272：2048 滑动合并）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r28/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r28_2048_slide_merge_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_slide_left | [2,2,0,0] → [4,0,0,0] | **40** |
  | T2_merge_once | [2,2,2,2] → [4,4,0,0]（非 8） | **44** |
  | T3_no_double | [4,4,8,0] → [8,8,0,0] | **88** |
  | T4_slide_right | [2,2,4,0] → 右滑 [0,0,4,4] | **44** |
  | T5_slide_up | 列 [2,2,4,0] 上滑 → [4,4,0,0] | **44** |
  | T6_slide_down | 列 [2,2,4,0] 下滑 → [0,0,4,4] | **44** |
  | T7_score | [2,2,2,2] 左滑得分 4+4 | **8** |
  | T8_game_over | 满盘无相邻同值→1（×10）；有相邻同值→0 | **10** |
  | T9_slide_left_cascade | [2,2,4,4] → [4,8,0,0] | **48** |
- **可用**：`slide_left4`（压实非零→单次合并→再压实，返回 out[0]*10+out[1]）；`slide_right4`（反转后左滑）；`score_left4`；`game_over`（满盘+无相邻同值）；`[i64; 16]` 棋盘 + `r*4+c` 索引；`vals[n as usize] = ...` 动态下标写。
- **注意**：单行/列函数 + 满盘终局判定（未写完整 4×4 移动/新块生成循环）；[2,2,4,4]→[4,8]（单次合并，不回滚）；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r343` + MD `批 272`；行数 129 不变；`miscompile_probes` 288→**289/289**；tests 2214→**2215**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:52`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R27 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/28；不称 clean**。
- **下一步**：B21-R29（批 273）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
