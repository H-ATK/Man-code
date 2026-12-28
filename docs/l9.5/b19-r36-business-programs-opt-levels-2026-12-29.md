# B19-R36（B19 第三十六轮；GAP-25 / GL-11j 批 202）——**业务程序（多 struct：库存/银行账户/图书馆/订单折扣/工资加班/停车场/选课容量/投票计票/会议室分配） 4 O 级**（9 形状：B1、B2、B3、B4、B5、B6、B7、B8、B9）；`miscompile_probes` 219/219；tests 2145；B19 36/40——2026-12-29

> **状态（B19-R36，2026-12-29）**：**B19 第三十六轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 27 轮（R1–R27）；in_progress/queued R28–R36；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 202：业务程序（多 struct：库存/银行账户/图书馆/订单折扣/工资加班/停车场/选课容量/投票计票/会议室分配））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r36/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r36_business_programs_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_inventory | 库存 [(1,2,5),(2,0,4),(3,3,2)] → 总值 16、低库存 1 → 161 | **161** |
  | B2_bank_accounts | 银行：存 1（3→4）、取 1（2→1）、转账 1（4→3,1→2）→ 32 | **32** |
  | B3_library | 图书馆：借 1 本、还 1 本 → 可借总数 3、3 种 → 33 | **33** |
  | B4_order_discount | 订单 [(30,2),(25,1),(10,3)] → 小计 115>100 → 115-11=104 | **104** |
  | B5_payroll | 工资（45h×10 → 40×10+5×15=475；38h×20=760）→ 1235 % 256 = 211 | **211** |
  | B6_parking | 停车场：3 次进场、1 次离场 → 占用 2、票据 3 → 23 | **23** |
  | B7_enrollment | 选课容量 [2,1]，请求 [0,0,0,1,1] → 录取 3、拒绝 2 → 32 | **32** |
  | B8_voting | 投票 [1,2,1,3,1,2] → 1 得 3 票、2 得 2 票、3 得 1 票 → 冠军 1、3 票 → 13 | **13** |
  | B9_meeting_rooms | 会议室分配 [(0,30),(5,10),(15,20),(25,35)] 贪心 → 2 间、4 会 → 24 | **24** |
- **可用**：struct + Vec<T> + 索引字段读写（`v[i].bal = ...`）；`&mut self` 业务方法（deposit/withdraw/borrow/return/enroll）；条件折扣；加班 1.5 倍分段计薪；计数容量表；`HashMap` 计票；按开始时间排序 + 房间结束时间贪心；`if/else` 分支；`for` 聚合
- **注意**：每程序规模 3–6 条记录；整数金额/工时；未测多文件/模块化拆分（单文件）；未测持久化/输入解析/I/O；业务规则简化为固定序列；未测错误路径（余额不足等部分分支未触发）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r36` → 1 passed（218 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2149/6/2143/2145。
- **矩阵**：JSON `summary.r273` + MD `批 202`；**行数 129 不变**；**`miscompile_probes` **219/219**（218→219）**（新测试 1 passed；`--list` 计数 219）；tests 2144→**2145**；evidence OK（**131/2149/6/2143/2145**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:11–05:11`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 27 轮（R1–R27）；in_progress/queued R28–R36。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/36；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 27 轮（R1–R27）；in_progress/queued R28–R36；R1 起 push 前 `cargo fmt --check` 0；**B19 0/36 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 202 边界：每程序规模 3–6 条记录；整数金额/工时；未测多文件/模块化拆分（单文件）；未测持久化/输入解析/I/O；业务规则简化为固定序列；未测错误路径（余额不足等部分分支未触发）
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r36_business_programs_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r36/`（9 `.man` + README）、矩阵（r273/批 202）、B19 台账、报告、P-568、21 §803、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R37+）**：GL-11j/GAP-25 批 203+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
