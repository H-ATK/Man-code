# B18-R10（B18 第十轮；GAP-25 / GL-11j 批 137）——**递归/记忆化（互递归/嵌套递归/&mut Vec memo）4 O 级**（9 形状：M1、M2、M3、M4、M5、M6、M7、M8、M9）；`miscompile_probes` 154/154；tests 2080；B18 10/40——2026-12-29

> **状态（B18-R10，2026-12-29）**：**B18 第十轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1–R4 → failure @ Format 步（保留；R5 起 fmt 修复）；R5 `f1df03ff`、R6 `4653229c`、R7 `f4f26920`、R8 `1ad39c1c`、R9 `694d8893` in_progress；R10 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**R10 检查点：全量 `miscompile_probes` 154 passed/0 failed（334.28s）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 137：递归/记忆化（互递归/嵌套递归/&mut Vec memo））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r10/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r10_recursion_memo_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_fact_rec | 递归 fact(5)=120 | **120** |
  | M2_fib_rec | 朴素递归 fib(10)=55 | **55** |
  | M3_ackermann | Ackermann(2,3)=9（嵌套递归） | **9** |
  | M4_digit_sum_rec | 递归数位和 dsum(12345)=15 | **15** |
  | M5_pow_rec | 递归幂 3^5=243 | **243** |
  | M6_memo_fib | `&mut Vec<i64>` memo 记忆化 fib(10)=55 | **55** |
  | M7_mutual_rec | 互递归 is_even/is_odd：even(10)+10、odd(7)+1 | **11** |
  | M8_memo_stairs | memo 化 stairs(6)=13 | **13** |
  | M9_slice_sum_rec | `&[i64]` 递归求和 1+2+3+4=10 | **10** |
- **可用**：直接递归 `fn f(n) i64 { ... f(n-1) ... }`；嵌套递归 Ackermann（`ack(m-1, ack(m,n-1))`）；互递归 `is_even↔is_odd`（前向引用可用）；`&mut Vec<i64>` 记忆化：`memo[n as usize]` 读写、`&mut memo` 传参；`&[i64]` 切片递归：`v[i as usize] + sum_rec(v, i-1)`；递归 `i64` 乘/模/除
- **注意**：递归深度/栈溢出边界未测（不声称任意深度安全）；记忆化以 0 为未计算哨兵（值不能为 0）；互递归依赖前向声明顺序可用（is_even 调 is_odd 后定义）
- **R10 检查点（全量）**：`cargo test -p lanc --test miscompile_probes` → **154 passed, 0 failed**（334.28s；含 B18 R1–R10 全部 90 新形 + B17 144 基线）。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r10` → 1 passed（153 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2084/6/2078/2080。
- **矩阵**：JSON `summary.r208` + MD `批 137`；**行数 129 不变**；**`miscompile_probes` **154/154**（153→154）（新测试 1 passed；`--list` 计数 154）；tests 2079→**2080**；evidence OK（**131/2084/6/2078/2080**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:15–01:23`（Asia/Shanghai）。
- **B18 CI**：R1–R4 failure @ Format 步（保留；R5 起 fmt 修复）；**R5 `f1df03ff`、R6 `4653229c`、R7 `f4f26920`、R8 `1ad39c1c`、R9 `694d8893` in_progress**（R5 17:04:57Z 起 ~18min；慢 runner）；R10 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/10；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **R10 检查点**：全量 `cargo test -p lanc --test miscompile_probes` → **154 passed / 0 failed（334.28s）**；含 B18 R1–R10 全部 90 新形。
- **B18 CI 记录**：R1–R4 failure @ Format（保留；已 fmt 于 R5）；R5–R9 in_progress；R10 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/10 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 137 边界：递归/记忆化（嵌套/互递归/&mut Vec memo/切片递归）；未新增语言特性；递归深度边界未测。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r10_recursion_memo_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r10/`（9 `.man` + README）、矩阵（r208/批 137）、B18 台账、报告、P-502、21 §737、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R11+）**：GL-11j 批 138+（位运算/哈希算法）；确认 B18-R5–R10 CI（fmt 修复后应为 success）；R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
