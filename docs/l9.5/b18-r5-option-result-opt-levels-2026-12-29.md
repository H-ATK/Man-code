# B18-R5（B18 第五轮；GAP-25 / GL-11j 批 132）——**Option/Result 组合 + `?` 链 4 O 级**（9 形状：R1、R2、R3、R4、R5、R6、R7、R8、R9）；`miscompile_probes` 149/149；tests 2075；B18 5/40——2026-12-29

> **状态（B18-R5，2026-12-29）**：**B18 第五轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI 发现：R1 `2ca02c61`、R2 `8f55245b` → failure @ Format 步（`cargo fmt --check`，Tests/Clippy 未跑；非代码/非 P0）；根因 = B18 新测试尾部 `println!` 未 rustfmt；已 `cargo fmt` 修复（`cargo fmt --check` 0，R5 提交带入）；failure 保留**；R3/R4 in_progress；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**R5 检查点：全量 `miscompile_probes` 149 passed/0 failed（316.62s）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 132：Option/Result 组合 + `?` 链）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r5/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r5_option_result_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | R1_some_match | `Option::Some(7)` match → 7*10+1 | **71** |
  | R2_none_match | `Option::None` match → 5 | **5** |
  | R3_result_try_chain | `?` 两步：add(3)=5→add(5)=7→*2 | **14** |
  | R4_err_propagate | run(0)→Err(42)；run(2)→Ok(4)；42+4 | **46** |
  | R5_nested_option_result | 先 `let o: Option<i64>` 再 `Result::Ok(o)`；Ok(Some(5))→50，Err(3)→3 | **53** |
  | R6_option_in_struct | `Holder { o: Option<i64> }` Some(9) → 9*10+2 | **92** |
  | R7_try_in_loop | while 内 `?`：i=4 时 val(4)=Err(4) 提前返回 | **4** |
  | R8_vec_option | `Vec<Option<i64>>` [Some(1),None,Some(3)]：sum*10+nones | **41** |
  | R9_nested_try | f(2)=6→f(6)=18→+1 | **19** |
- **可用**：`Option::Some`/`Option::None` + match；`Result::Ok`/`Result::Err` + `?`（链式/循环内/Err 提前返回）；`Result<Option<i64>, i64>` 两层 match；struct 字段 `Option<i64>`；`Vec<Option<i64>>` for-in + `sum = sum + match o {…}`；`?` 在 `while` 循环内提前返回
- **注意**：直接 `Result::Ok(Option::Some(5i64))` 嵌套构造 → **E-INFER-AMBIGUOUS**（「无法推断 `Option` 的实例：需要类型上下文」）；先 `let o: Option<i64> = Option::Some(5i64)` 再 `Result::Ok(o)` 可用；`?` 仅可用于返回 Result 的函数（旧已知）；match 臂为表达式；带 `{}` 块语句的臂不支持（旧已知）
- **R5 检查点（全量）**：`cargo test -p lanc --test miscompile_probes` → **149 passed, 0 failed**（316.62s；在 `cargo fmt` 前跑；fmt 只改 `println!` 排版）。
- **本轮 CI 发现（重要）**：B18-R1/R2 CI 在 **Format 步（`cargo fmt --check`）失败**——B18 新增测试尾部单行 `println!` 未按 rustfmt 展开；Tests/Clippy 未跑（非代码/非 P0/P1）；**已 `cargo fmt` 修复（`cargo fmt --check` 0；随 B18-R5 提交）**；R1/R2 failure 保留、不 rerun 旧 SHA、不称 clean。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r5` → 1 passed（148 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`cargo fmt --check` 0（fmt 后）；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2079/6/2073/2075。
- **矩阵**：JSON `summary.r203` + MD `批 132`；**行数 129 不变**；**`miscompile_probes` **149/149**（148→149）（新测试 1 passed；`--list` 计数 149）；tests 2074→**2075**；evidence OK（**131/2079/6/2073/2075**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:03–01:07`（Asia/Shanghai）。
- **⚠ B18 CI Format 失败（本轮发现）**：**B18-R1 `2ca02c61`（run 52340172970）、B18-R2 `8f55245b`（run 52340950975）→ failure**；逐 job：windows/ubuntu/ubuntu-arm 均 **Format 步 `cargo fmt --check`** 失败，linux-full success；Tests/Clippy 未跑 → 非代码/非 P0/P1；**根因**：B18 新增测试尾部 `println!` 单行未按 rustfmt 展开；**已 `cargo fmt` 修复（`cargo fmt --check` 0；随 B18-R5 提交）**；**R1/R2 failure 保留、不 rerun 旧 SHA、不称 clean**。
- **B18 其余**：R3 `ed81dbd9`（52341433256）、R4 `df58ffb7`（52341905998）in_progress（未带 fmt 修复，预期同 Format 失败）；R5 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 in_progress（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/5；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1/R2（及预期 R3/R4）failure @ Format 步（`cargo fmt --check`）；**修复 = `cargo fmt`（R5 提交起）**；`cargo fmt --check` 0；非测试失败/非代码；failure 保留、不追溯；**B18 未 clean**。
- **R5 检查点**：全量 `cargo test -p lanc --test miscompile_probes` → **149 passed / 0 failed（316.62s）**；含 B18 R1–R5 全部 45 新形。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 132 边界：Option/Result 组合 + `?` 链；记录 E-INFER-AMBIGUOUS 限制；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r5_option_result_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r5/`（9 `.man` + README）、矩阵（r203/批 132）、B18 台账、报告、P-497、21 §732、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R6+）**：GL-11j 批 133+（闭包捕获/组合）；确认 B18-R3/R4/R5 CI（fmt 修复后应绿）；回填 B18 CI；锁窗口全量门；P-462 已 FIXED 限定（D434；不关 IR）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
