# B20-R37（B20 第三十七轮；GAP-25 / GL-11j 批 242）——**综合大程序 III：库存与订单（库存扣减/订单金额税/低库存/销量排行/退货回补/加权平均成本/订单状态机/阶梯折扣/日销汇总） 4 O 级**（9 形状：S1、S2、S3、S4、S5、S6、S7、S8、S9）；`miscompile_probes` 259/259；tests 2185；B20 37/40——2026-12-29

> **状态（B20-R37，2026-12-29）**：**B20 第三十七轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 25 轮（R1–R22、R24–R25、R27）；in_progress/queued R23、R26、R28–R37；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 242：综合大程序 III：库存与订单（库存扣减/订单金额税/低库存/销量排行/退货回补/加权平均成本/订单状态机/阶梯折扣/日销汇总））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r37/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r37_inventory_order_system_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S1_stock_deduct | 库存扣减 [10,5,3]−[4,5,2]→[6,0,1]：余量和 7、缺货 1 种 → 71 | **71** |
  | S2_order_total | 订单金额 [12,30,8]×[2,1,5]=94、税 8% 取整 7 → 101 | **101** |
  | S3_low_stock | 低库存（阈值 5）[10,5,3,8,0] → 2 种、5 种 → 25 | **25** |
  | S4_top_seller | 销量排行 [30,45,20,45] → 最大 45、首个下标 1 → 451%256=195 | **195** |
  | S5_return_restock | 退货回补：库存 [8,2,5]−售[3,2,1]=[5,0,4]，退首项 1 → [6,0,4] 和 10、3 种 → 103 | **103** |
  | S6_weighted_avg_cost | 加权平均成本 (10×5+20×8)/30=7、30 件 → 100 | **100** |
  | S7_order_state_machine | 订单状态机 4 状态：6 转换中合法 3（0→1,1→2,2→3）、非法 3 → 33 | **33** |
  | S8_tiered_discount | 阶梯折扣 [80,150,300,600] → 80+142+270+510=1002 → %256=234 | **234** |
  | S9_daily_sales | 日销 [120,80,200,150] → 最大 200（下标 2）→ 200*10+2=2002%256=210 | **210** |
- **可用**：多数组业务状态（库存 `stock[i]-=qty`、销量排行取 max+首个下标）；金额小计/税 `sub*8/100`；低库存计数 `< threshold`；退货回补 `+=`；加权平均 `Σ(qty*cost)/Σqty`；状态机转换表 `[[8, ...]]` 或判断（合法计数/非法计数）；阶梯折扣分段 `if amt>=500 {15%} else if...`；日销最大与下标
- **注意**：记录 ≤5；整数金额；未测负数库存回滚/部分发货/多仓；未测真实浮点定价/货币精度；状态机仅 4 状态 6 转换；未测数据库/并发；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r37` → 1 passed（258 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2189/6/2183/2185。
- **矩阵**：JSON `summary.r313` + MD `批 242`；**行数 129 不变**；**`miscompile_probes` **259/259**（258→259）**（新测试 1 passed；`--list` 计数 259）；tests 2184→**2185**；evidence OK（**131/2189/6/2183/2185**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:31–07:31`（Asia/Shanghai）。
- **B20 CI**：success 25 轮（R1–R22、R24–R25、R27）；in_progress/queued R23、R26、R28–R37。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/37；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 25 轮（R1–R22、R24–R25、R27）；in_progress/queued R23、R26、R28–R37；R1 起 push 前 `cargo fmt --check` 0；**B20 0/37 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 242 边界：记录 ≤5；整数金额；未测负数库存回滚/部分发货/多仓；未测真实浮点定价/货币精度；状态机仅 4 状态 6 转换；未测数据库/并发；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r37_inventory_order_system_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r37/`（9 `.man` + README）、矩阵（r313/批 242）、B20 台账、报告、P-609、21 §844、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R38+）**：GL-11j/GAP-25 批 243+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
