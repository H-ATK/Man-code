# B19-R31（B19 第三十一轮；GAP-25 / GL-11j 批 197）——**struct 与方法进阶（builder 链/多 impl 块/字符串方法链/嵌套 struct &mut/结构体排序/数组字段栈/方法返回 struct/相等计数/任务过滤） 4 O 级**（9 形状：O1、O2、O3、O4、O5、O6、O7、O8、O9）；`miscompile_probes` 214/214；tests 2140；B19 31/40——2026-12-29

> **状态（B19-R31，2026-12-29）**：**B19 第三十一轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 22 轮（R1–R22）；in_progress/queued R23–R31；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 197：struct 与方法进阶（builder 链/多 impl 块/字符串方法链/嵌套 struct &mut/结构体排序/数组字段栈/方法返回 struct/相等计数/任务过滤））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r31/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r31_struct_methods_advanced_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | O1_builder_chain | builder 链 Config::new().with_a(1).with_b(2).with_c(3) → 1*100+2*10+3=123 | **123** |
  | O2_multiple_impls | 多 impl 块：Pt(3,4) manhattan=7、norm2=25、scaled(2) manhattan=14 → 46 | **46** |
  | O3_string_method_chain | String 字段方法链 push('a','b','c') → 长度 3、链长 1 → 31 | **31** |
  | O4_nested_mut | 嵌套 struct &mut：Outer{Inner{0},k=3} 循环 4 次 inner.bump(k) → 12、4 次 → 124 | **124** |
  | O5_sort_structs | Vec<Item> 按 score 降序冒泡 → id 序 [2,4,1,3] 加权和 25、4 个 → 254 | **254** |
  | O6_array_stack_struct | 数组字段栈 push 4,7,2 → pop 2、pop 7（和 9）、余 1 → 91 | **91** |
  | O7_point_offset | 方法返回 struct：Point(1,1) 三次 offset → (7,6) → 76 | **76** |
  | O8_point_eq_count | struct 相等计数 [(1,2),(1,2),(3,4),(1,2)] → 3 对、4 个 → 34 | **34** |
  | O9_task_filter | 任务过滤：完成项 prio 5+3=8、完成 2 个 → 82 | **82** |
- **可用**：builder 模式（`fn with_a(self, v: i64) Config` 按值 self 返回新 struct 链式）；同类型多个 `impl` 块（方法互调）；String 字段 struct 方法链（`self.s` 移出 + `string_push_char`）；嵌套 struct 字段 `self.inner.bump(self.k)` 的 `&mut self`；`Vec<Item>` 元素字段交换冒泡排序（`v[j].score`）；数组字段 `[i64; 8]` + `n` 的栈 push/pop；方法返回 struct `fn offset(&self, dx,dy) Point`；相等/过滤谓词方法；`bool` 字段
- **注意**：struct 字段 ≤3、元素 ≤8；未测 Copy 派生/默认字段/泛型 struct；未测 trait 对象字段（R27 已测）；排序为 O(n²) 冒泡；未测 struct 嵌套 Vec 深拷贝；未测模式解构构造
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r31` → 1 passed（213 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2144/6/2138/2140。
- **矩阵**：JSON `summary.r268` + MD `批 197`；**行数 129 不变**；**`miscompile_probes` **214/214**（213→214）**（新测试 1 passed；`--list` 计数 214）；tests 2139→**2140**；evidence OK（**131/2144/6/2138/2140**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:59–04:59`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 22 轮（R1–R22）；in_progress/queued R23–R31。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/31；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 22 轮（R1–R22）；in_progress/queued R23–R31；R1 起 push 前 `cargo fmt --check` 0；**B19 0/31 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 197 边界：struct 字段 ≤3、元素 ≤8；未测 Copy 派生/默认字段/泛型 struct；未测 trait 对象字段（R27 已测）；排序为 O(n²) 冒泡；未测 struct 嵌套 Vec 深拷贝；未测模式解构构造
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r31_struct_methods_advanced_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r31/`（9 `.man` + README）、矩阵（r268/批 197）、B19 台账、报告、P-563、21 §798、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R32+）**：GL-11j/GAP-25 批 198+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
