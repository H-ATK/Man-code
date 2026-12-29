# B22-R4 探针（GAP-25/GL-11j 批 288）：**自动售货机状态机（投币/选货/出货/找零/退款/缺货/库存扣减/营收）4 O 级**——商品价 15/25/10、库存 2/1/0；投币 credit 10；买 1 营收 15；余额不足 credit 10；缺货出货 0；退款 25；找零 25；三次买 1 只成 2（库存耗尽）；营收 40；找零 85

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_insert_coin | ops [10] → credit | 10 |
| T2_select_ok | [20, 买1] → revenue 15 | 15 |
| T3_insufficient | [10, 买1] → 余额 10 保留 | 10 |
| T4_sold_out | [30, 买3]（库存 0）→ dispensed 0 | 0 |
| T5_refund | [25, 退款] → change 25 | 25 |
| T6_change_multi | [50, 买2 价25] → change 25 | 25 |
| T7_stock_decrement | 三次买1（库存 2）→ dispensed 2 | 2 |
| T8_total_revenue | [20,买1, 30,买2] → revenue 40 | 40 |
| T9_change_85 | [100, 买1, 买2] → change 85 | 85 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`run(ops: &[i64], n: i64)` 循环处理 op（>0 投币、-1/-2/-3 买对应商品、-4 退款）；`stock[6]`、`prices[3]`、`credit/revenue/dispensed/change`；结果编码 `change*1000000 + revenue*10000 + dispensed*100 + credit`（各段 ≤99，避免位段重叠）；解码 `%100`、`/100%100`、`/10000%100`、`/1000000`；guard 防 unused。
- **注意**：固定 3 商品/库存 2,1,0；无找零硬币分解/并发/货币单位；缺货与余额不足均静默保留余额；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
