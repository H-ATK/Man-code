# B21-R26（B21 第二十六轮；GAP-25 / GL-11j 批 270）——**cron 字段匹配（*/区间/列表/步长/区间步长/计数）4 O 级**（9 形状）；`miscompile_probes` 287/287；tests 2213；B21 26/40——2026-12-29

> **状态（B21-R26，2026-12-29）**：**B21 第二十六轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/26（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 270：cron 字段匹配）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r26/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r26_cron_field_match_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_wildcard | `field_match("*", 7)` | **1** |
  | T2_single | `5` 对 5→1（×10）、对 6→0 | **10** |
  | T3_range | `1-5` 对 3→1、对 6→0 | **10** |
  | T4_list | `1,3,5` 对 3→1、对 4→0 | **10** |
  | T5_step_wild | `*/15` 对 0→1、对 7→0 | **10** |
  | T6_range_step | `1-10/3` 对 4→1、对 2→0 | **10** |
  | T7_count_wild_step | 0..59 中 `*/15` 命中 4 个 | **4** |
  | T8_count_range_step | 0..59 中 `1-10/3` 命中 4 个 | **4** |
  | T9_count_mixed | 0..59 中 `5,10-12,*/20` 命中 7 个 | **7** |
- **可用**：`num(&str)`（`ch as i64 - 48` 累加）；`has_ch`；`part_before`/`part_after`（`/`、`-` 分割，字符串累积+`string_push_char`）；`token_match`（`*`/范围/单值/步长）；`field_match` 逗号切分列表；`string_eq(left, string_from("*"))`。
- **注意**：仅分钟字段 0–59；未测小时/日/月/周字段、L/step 组合、非法表达式；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r341` + MD `批 270`；行数 129 不变；`miscompile_probes` 286→**287/287**；tests 2212→**2213**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:47`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R25 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/26；不称 clean**。
- **下一步**：B21-R27（批 271）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
