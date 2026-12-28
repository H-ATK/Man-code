# B18-R6（B18 第六轮；GAP-25 / GL-11j 批 133）——**闭包捕获/组合 4 O 级**（9 形状：L1、L2、L3、L4、L5、L6、L7、L8、L9）；`miscompile_probes` 150/150；tests 2076；B18 6/40——2026-12-29

> **状态（B18-R6，2026-12-29）**：**B18 第六轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer；Lead D435 已收 R1–R5 中期）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1 `2ca02c61`、R2 `8f55245b`、R3 `ed81dbd9` → failure @ Format 步（`cargo fmt --check`；Tests/Clippy 未跑；非代码）；已 `cargo fmt`（R5 提交）；failure 保留、不 rerun 旧 SHA**；R4 `df58ffb7` in_progress；R5 `f1df03ff`（fmt 修复）in_progress；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 133：闭包捕获/组合）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r6/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r6_closures_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | L1_two_params | 两参闭包 `|x: i64, y: i64| -> i64`；f(3,4)=3*4+1 | **13** |
  | L2_capture_struct | 捕获 struct 字段 `p.x=5`；f(2)=2+5*2 | **12** |
  | L3_mut_accum | FnMut 闭包 `inc()` 3 次（1,2,3）在 while 内累加 | **6** |
  | L4_compose | g(x)=x+1；f=g*2；h=g(f(x))+3；h(3) | **12** |
  | L5_nested | 嵌套闭包捕获外层参数 a=3：inner(a)=6 | **6** |
  | L6_tuple_return | 闭包返回 `(i64,i64)`：f(4)=(4,8) → 12 | **12** |
  | L7_capture_vec | 闭包只读捕获 Vec 读 len=3；f()*10+f() | **33** |
  | L8_closure_with_fn | 闭包调顶层 fn dbl(5)=10 + 捕获 k=7 | **17** |
  | L9_state_step | FnMut 状态 `state=state*3+1` 两次：4、13 → 17 | **17** |
- **可用**：`|x: i64, y: i64| -> i64 { return ... }` 两参闭包；捕获局部/struct 字段/顶层 fn；`let mut inc = || -> i64 { ... }` FnMut 修改捕获并调用；闭包互调/三层 compose；嵌套闭包捕获外层参数；闭包返回 `(i64,i64)`；`r.0`/`r.1`；闭包只读捕获 Vec 并多次调用
- **注意**：闭包须显式 `->` 返回类型（旧已知；省略 → E-PARSE-TYPE）；闭包只在局部绑定后调用；未测/未声称闭包作 struct 字段或 Vec 元素；FnMut 捕获变量须 `let mut`
- **fmt 纪律（本轮起）**：push 前 `cargo fmt` + `cargo fmt --check` 0；本轮 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r6` → 1 passed（149 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2080/6/2074/2076。
- **矩阵**：JSON `summary.r204` + MD `批 133`；**行数 129 不变**；**`miscompile_probes` **150/150**（149→150）（新测试 1 passed；`--list` 计数 150）；tests 2075→**2076**；evidence OK（**131/2080/6/2074/2076**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:04–01:08`（Asia/Shanghai）。
- **B18 CI（Format 失败保留）**：**R1 `2ca02c61`、R2 `8f55245b`、R3 `ed81dbd9` → failure @ Format 步**（`cargo fmt --check`；R3 已核 Windows job 失败步 = Format；Tests/Clippy 未跑；非代码/非测试失败）；**R4 `df58ffb7` in_progress**（预期同 Format）；**R5 `f1df03ff`（含 `cargo fmt` 修复）in_progress**（17:04:57Z 起）；R6 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 in_progress（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/6；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1/R2/R3 failure @ Format 步（`cargo fmt --check`）；**修复 = `cargo fmt`（R5 提交起）**；R5 起每轮 push 前 `cargo fmt --check` 0；failure 保留、不 rerun 旧 SHA；**B18 0/6 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 133 边界：闭包捕获/组合（两参/FnMut/嵌套/compose/tuple/Vec 只读捕获）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r6_closures_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r6/`（9 `.man` + README）、矩阵（r204/批 133）、B18 台账、报告、P-498、21 §733、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R7+）**：GL-11j 批 134+（trait 对象/动态分派）；确认 B18-R4/R5/R6 CI（fmt 修复后）；R10 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434；不关 IR）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
