# B18-R35（B18 第三十五轮；GAP-25 / GL-11j 批 162）——**边界/数值边界（负除模/MAX-MIN/u64max/i32边界/算术右移/u8边界/负模归一/abs）4 O 级**（9 形状：K1、K2、K3、K4、K5、K6、K7、K8、K9）；`miscompile_probes` 179/179；tests 2105；B18 35/40——2026-12-29

> **状态（B18-R35，2026-12-29）**：**B18 第三十五轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 20 轮（R5–R23、R25）；R1–R4 failure @ Format 保留；R24 基础设施、R27 windows audit flake att2 rerun in_progress（D438/task-177 授权）；R26、R28–R34 in_progress；R35 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 162：边界/数值边界（负除模/MAX-MIN/u64max/i32边界/算术右移/u8边界/负模归一/abs））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r35/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r35_numeric_boundaries_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | K1_neg_div_mod | `-7/3=-2`、`-7%3=-1`（截断向零）→(q+10)*10+(r+10) | **89** |
  | K2_i64_max | i64::MAX 与 MAX-1 比较→1 | **1** |
  | K3_i64_min | i64::MIN（`-MAX-1`）比较 + `m+1` → 1 | **1** |
  | K4_i32_bounds | i32 MIN < MAX → 1 | **1** |
  | K5_u64_max | u64::MAX > u64::MAX-1 → 1 | **1** |
  | K6_shift_neg | `-8 >> 1 == -4`（算术右移）→ 1 | **1** |
  | K7_u8_bounds | u8 0 < 255 → 1 | **1** |
  | K8_mod_normalize | `((n%m)+m)%m`（n=-7,m=3）→ 2 | **2** |
  | K9_abs | 手写 `abs(-42)+abs(7)-40` → 9 | **9** |
- **可用**：负被除数 `%`/`/` **截断向零**：`-7/3=-2`、`-7%3=-1`；i64::MAX `9223372036854775807i64` / i64::MIN `-...5807 - 1` 字面量与比较；i32::MIN/MAX（`-2147483647i32 - 1i32`）；u64::MAX `18446744073709551615u64`；u8 0/255；算术右移负数保号 `-8 >> 1 == -4`；负模归一 `((n%m)+m)%m`；手写 `abs`（`0i64 - x`）
- **注意**：**不触发溢出**：i64::MIN+1、MAX-1、i32 边界等均界内；溢出 trap 已在 R20 观测（checked overflow defined failure）；未测 `i64::MIN / -1`、`MIN % -1`（溢出 trap）；未测浮点边界/NaN
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r35` → 1 passed（178 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2109/6/2103/2105。
- **矩阵**：JSON `summary.r233` + MD `批 162`；**行数 129 不变**；**`miscompile_probes` **179/179**（178→179）（新测试 1 passed；`--list` 计数 179）；tests 2104→**2105**；evidence OK（**131/2109/6/2103/2105**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:56–02:58`（Asia/Shanghai）。
- **B18 CI**：success 20 轮（R5–R23、R25）；R1–R4 failure @ Format 保留；**R24、R27 → att2 rerun in_progress**（D438 授权；task-177；att1 failure 保留）；R26、R28–R34 in_progress；R35 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/35；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 20 轮（R5–R23、R25）；R1–R4 failure @ Format 保留；R24/R27 att2 rerun in_progress（D438/task-177；att1 failure 保留）；R26、R28–R34 in_progress；R35 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/35 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 162 边界：边界/数值边界（负除模/MAX-MIN/u64max/i32 边界/算术右移/u8 边界/负模归一/abs）；不触发溢出；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r35_numeric_boundaries_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r35/`（9 `.man` + README）、矩阵（r233/批 162）、B18 台账、报告、P-527、21 §762、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R36+）**：GL-11j 批 163+（字符串/字符边界：空串、长串、insert/remove/replace/push/pop 复合）；跟踪 B18-R24/R27 att2 rerun 与 R26–R35 CI；R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
