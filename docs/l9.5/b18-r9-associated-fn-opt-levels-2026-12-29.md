# B18-R9（B18 第九轮；GAP-25 / GL-11j 批 136）——**关联函数/构造器/方法链/多个 impl 4 O 级**（9 形状：N1、N2、N3、N4、N5、N6、N7、N8、N9）；`miscompile_probes` 153/153；tests 2079；B18 9/40——2026-12-29

> **状态（B18-R9，2026-12-29）**：**B18 第九轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1/R2/R3/R4 → failure @ Format 步（保留；已 fmt 于 R5）；R5 `f1df03ff`（fmt 修复）、R6 `4653229c`、R7 `f4f26920` in_progress；R8 `1ad39c1c` queued；R9 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 136：关联函数/构造器/方法链/多个 impl）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r9/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r9_associated_fn_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | N1_ctor_basic | `P::new(5)` → P(5,10)；p.sum() | **15** |
  | N2_ctor_chain | `new(3)`→(3,6)；`from_sum(3,6)`→(9,18)；sum | **27** |
  | N3_method_chain_value | 值 self 链 `P::new(1).bump().bump().sum()` | **9** |
  | N4_checked_ctor | `checked(4)`→Ok sum 9；`checked(-1)`→Err 7 → 9*10+7 | **97** |
  | N5_static_call_other | `P::plus(5)` 内调 `P::base()=10` | **15** |
  | N6_associated_with_vec | `P::total(v)`（Vec 1+2+3）+ `P::zero()` | **6** |
  | N7_multiple_impl | 同类型两个 `impl P` 块：new / sum | **12** |
  | N8_ctor_from_tuple | `P::from_pair((3,4))`；sum | **7** |
  | N9_associated_recursion | 关联函数递归 `P::gcd(48,18)` | **6** |
- **可用**：关联函数 `impl P { fn new(x: i64) P { return P(x, x*2) } }` → `P::new(...)`；构造器返回 `Result<P,i64>`（`Result::Ok(P(...))` / `Result::Err(e)`）；值 `self` 方法返回 P 可链式 `P::new(1).bump().bump().sum()`；关联函数互调 `P::base()`；递归 `P::gcd(b,a%b)`；关联函数收 `Vec<i64>`；**同类型多个 `impl P` 块可用**；`(i64,i64)` 元组参数 + `t.0/t.1` 构造
- **注意**：`fn bump(self) P` 消费值并返回新 P（值语义链）；关联函数用完整类型名 `P::` 调用（未测 `Self` 别名，不声称）；构造器返回 Result 时须两层 match（`Result::Ok(p)=>p.sum()`）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r9` → 1 passed（152 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2083/6/2077/2079。
- **矩阵**：JSON `summary.r207` + MD `批 136`；**行数 129 不变**；**`miscompile_probes` **153/153**（152→153）（新测试 1 passed；`--list` 计数 153）；tests 2078→**2079**；evidence OK（**131/2083/6/2077/2079**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:12–01:15`（Asia/Shanghai）。
- **B18 CI**：R1–R3 及 **R4 `df58ffb7` → failure @ Format 步**（先 R3 核 Format；R4 同 fmt 前提交，预期同；failure 保留）；**R5 `f1df03ff`（含 fmt 修复）、R6 `4653229c`、R7 `f4f26920` in_progress**；R8 `1ad39c1c` queued；R9 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 in_progress（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/9；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1–R4 failure @ Format（保留；已 fmt 于 R5）；R5–R7 in_progress；R8/R9 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/9 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 136 边界：关联函数/构造器/Result 构造器/值 self 链/多个 impl 块/关联递归；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r9_associated_fn_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r9/`（9 `.man` + README）、矩阵（r207/批 136）、B18 台账、报告、P-501、21 §736、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R10+）**：GL-11j 批 137+（递归/记忆化）；**R10 全量 checkpoint（`miscompile_probes` 全量）**；确认 B18-R5–R9 CI；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
