# B19-R30（B19 第三十轮；GAP-25 / GL-11j 批 196）——**错误处理进阶（? 链/超类型 Option→Result/重试循环/错误码映射/校验链/Result Vec 收集/Result<Option> 两层/Option 值 ? 传播/Ok-Err 统计） 4 O 级**（9 形状：F1、F2、F3、F4、F5、F6、F7、F8、F9）；`miscompile_probes` 213/213；tests 2139；B19 30/40——2026-12-29

> **状态（B19-R30，2026-12-29）**：**B19 第三十轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 19 轮（R1–R19）；in_progress/queued R20–R30；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 196：错误处理进阶（? 链/超类型 Option→Result/重试循环/错误码映射/校验链/Result Vec 收集/Result<Option> 两层/Option 值 ? 传播/Ok-Err 统计））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r30/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r30_error_handling_advanced_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | F1_question_chain | ? 链 run(8)=Ok(4)=4、run(0)=Err(1)→10、run(5)=Err(2)→20 → 34 | **34** |
  | F2_option_to_result | Option→Result：Some(5)→Ok 5、None→Err(7) → 57 | **57** |
  | F3_retry_loop | 重试循环：第 3 次成功 → 尝试 3、成功 1 → 31 | **31** |
  | F4_error_code_map | 错误码映射 [1,2,3,9] → [10,20,30,0] 和 60 | **60** |
  | F5_validate_chain | 校验链 [-5,50,150,7,4] → Ok 2 个（和 54）、Err 3 个 → 234 | **234** |
  | F6_result_vec_collect | Vec<Result> [Ok(1),Err(9),Ok(4),Ok(2)] → Ok 和 7、Err 1 → 71 | **71** |
  | F7_result_option | Result<Option<i64>,i64>：f(3)→3、f(−2)→None→1、f(0)→Err(5)→50 → 54 | **54** |
  | F8_question_in_for | for-in 内 ?：正例和 6、负例 Err(2)→20 → 80 | **80** |
  | F9_ok_err_stats | Ok-Err 统计 [Ok(1),Err(2),Ok(3),Err(4)] → Ok 2 个、Ok 和 4 → 24 | **24** |
- **可用**：`?` 链跨两个返回 `Result<i64,i64>` 的 helper（Err 提前返回）；Option→Result 转换 match；重试 while + 计数；错误码 if 链映射；校验链按顺序 Err(1/2/3)；`Vec<Result<i64,i64>>`（纯数据 Copy）for-in + match 表达式收集；`Result<Option<i64>, i64>` 两层 match（`Option::None` 需显式类型）；for-in 内 `let v = check(x)?`；`is_ok` 手写谓词（臂内 `v-v` 防 W-UNUSED-VARIABLE）
- **注意**：错误码用 i64 小整数（无错误消息字符串）；未测自定义 enum 错误（R26 已测）；未测 `?` 跨不同错误类型 From 转换；未测 unwrap/expect 方法；嵌套 `Result<Result>` 需显式类型（B18 R38）；未测错误链追踪
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r30` → 1 passed（212 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2143/6/2137/2139。
- **矩阵**：JSON `summary.r267` + MD `批 196`；**行数 129 不变**；**`miscompile_probes` **213/213**（212→213）**（新测试 1 passed；`--list` 计数 213）；tests 2138→**2139**；evidence OK（**131/2143/6/2137/2139**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

- **R30 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **213 passed / 0 failed（672.00s）**（含 B17 144 基线 + B18 39 + B19 R1–R30 30 个新测试）。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:46–04:46`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 19 轮（R1–R19）；in_progress/queued R20–R30。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/30；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 19 轮（R1–R19）；in_progress/queued R20–R30；R1 起 push 前 `cargo fmt --check` 0；**B19 0/30 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 196 边界：错误码用 i64 小整数（无错误消息字符串）；未测自定义 enum 错误（R26 已测）；未测 `?` 跨不同错误类型 From 转换；未测 unwrap/expect 方法；嵌套 `Result<Result>` 需显式类型（B18 R38）；未测错误链追踪
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r30_error_handling_advanced_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r30/`（9 `.man` + README）、矩阵（r267/批 196）、B19 台账、报告、P-562、21 §797、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R31+）**：GL-11j/GAP-25 批 197+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
