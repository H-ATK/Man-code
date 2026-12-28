# B18-R31（B18 第三十一轮；GAP-25 / GL-11j 批 158）——**结构体值语义：嵌套 struct/Option/Result 字段/Vec<Pt>/嵌套 &mut self/按值传参 4 O 级**（9 形状：G1、G2、G3、G4、G5、G6、G7、G8、G9）；`miscompile_probes` 175/175；tests 2101；B18 31/40——2026-12-29

> **状态（B18-R31，2026-12-29）**：**B18 第三十一轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 18 轮（R5–R22）；R1–R4 failure @ Format 保留；R23–R29 in_progress；R31 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 158：结构体值语义：嵌套 struct/Option/Result 字段/Vec<Pt>/嵌套 &mut self/按值传参）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r31/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r31_struct_semantics_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | G1_struct_copy | `let mut b = a; b.x=9` 不改 a → 1*10+9 | **19** |
  | G2_nested_struct | Outer{i:Inner(2,3),n:4} → 2+3+4 | **9** |
  | G3_option_field | `Option<i64>` 字段 match：5 + None→7 | **12** |
  | G4_result_field | `Result<i64,i64>` 字段 match：10+3 | **13** |
  | G5_option_struct | `Option<Pt>` Some(Pt(3,4)) → 34 | **34** |
  | G6_result_struct | `Result<Pt,i64>`：Ok 12 + Err 5 | **17** |
  | G7_struct_in_vec | `Vec<Pt>` for-in 求和 1+2+3+4 | **10** |
  | G8_nested_mut_method | `o.i.shift(3,4)` → (4,6) → 46 | **46** |
  | G9_struct_pass_value | 按值传 `swap(a)` 原值不变 → 1*10+2 | **12** |
- **可用**：**struct 值语义（拷贝）**：`let mut b = a; b.x = 9` 不影响 a；按值传 struct 返回新 struct；嵌套 struct 字段读写 `o.i.x`；`&mut self` 经嵌套字段 `o.i.shift(...)`；`Option<i64>`/`Result<i64,i64>` 作 struct 字段并 match（字段移动）；`Option<Pt>` / `Result<Pt,i64>` 泛型载荷 struct + match；`Vec<Pt>` 元素 for-in；struct 方法 `fn shift(&mut self, dx, dy)`
- **注意**：struct 字段 match 为 move 语义（未在 match 后再用该字段）；未测 Copy 派生/显式 derive；值语义按语言默认；未测 struct 数组字段之外的自引用
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r31` → 1 passed（174 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2105/6/2099/2101。
- **矩阵**：JSON `summary.r229` + MD `批 158`；**行数 129 不变**；**`miscompile_probes` **175/175**（174→175）（新测试 1 passed；`--list` 计数 175）；tests 2100→**2101**；evidence OK（**131/2105/6/2099/2101**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:46–02:48`（Asia/Shanghai）。
- **B18 CI**：success 18 轮（R5–R22）；R1–R4 failure @ Format 保留；**R23–R29 in_progress**；R30/R31 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/31；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 18 轮（R5–R22）；R1–R4 failure @ Format 保留；R23–R29 in_progress；R30/R31 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/31 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 158 边界：结构体值语义（嵌套/Option/Result 字段/Vec<Pt>/嵌套 &mut self/按值传参）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r31_struct_semantics_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r31/`（9 `.man` + README）、矩阵（r229/批 158）、B18 台账、报告、P-523、21 §758、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R32+）**：GL-11j 批 159+（递归数据结构：Vec 表示树/BST 插入/遍历）；跟踪 B18-R23–R31 CI；R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
