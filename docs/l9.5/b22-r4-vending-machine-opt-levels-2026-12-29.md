# B22-R4（B22 第四轮；GAP-25 / GL-11j 批 288）——**自动售货机状态机（投币/选货/出货/找零/退款/缺货/库存扣减/营收）4 O 级**（9 形状）；`miscompile_probes` 305/305；tests 2231；**B22 4/40**——2026-12-29

> **状态（B22-R4，2026-12-29）**：**B22 第四轮**（外部主线 AI 唯一 core writer，D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑**；clean 0/4（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 288：自动售货机状态机）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r4/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r4_vending_machine_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；商品价 15/25/10、库存 2/1/0：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_insert_coin | [10] → credit | **10** |
  | T2_select_ok | [20, 买1] → revenue | **15** |
  | T3_insufficient | [10, 买1] → credit | **10** |
  | T4_sold_out | [30, 买3] → dispensed | **0** |
  | T5_refund | [25, 退款] → change | **25** |
  | T6_change_multi | [50, 买2] → change | **25** |
  | T7_stock_decrement | 三次买1（库存 2）→ dispensed | **2** |
  | T8_total_revenue | [20,买1,30,买2] → revenue | **40** |
  | T9_change_85 | [100, 买1, 买2] → change | **85** |
- **可用**：`run(ops: &[i64], n: i64)` 循环处理 op（>0 投币、-1/-2/-3 买、-4 退款）；`stock[6]`、`prices[3]`；结果编码 `change*1000000 + revenue*10000 + dispensed*100 + credit`（各段 ≤99，避免位段重叠）；解码 `%100`、`/100%100`、`/10000%100`、`/1000000`；guard 防 unused。
- **注意**：固定 3 商品/库存 2,1,0；无找零硬币分解/并发/货币单位；缺货与余额不足均静默保留余额；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r359` + MD `批 288`；行数 129 不变；`miscompile_probes` 304→**305/305**；tests 2230→**2231**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:42`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 CI 查询（13:21，runs 2587–2625）**：R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/4（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R5（批 289）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
