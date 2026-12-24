# IR-42（R-12）修复：同函数跨轮组合——直线块 vec_push 映射（B6-R21 hotfix，2026-12-24 下午）

> **状态**：实现/测试完成；全量门/CI 见 §5；**IR-42 → CLOSED_BY_REVIEW（P0；P21b `0693c4c3`/D165：R21 修复 + R22 归因闭证 + CI/回填 + docs；本线提供修复/证据、不自行关闭）**；GAP-03 仍 OPEN；GL-11c 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（scan 期直线块判定 + `vec_push` 映射门控）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `same_fn_vec_borrow_then_field_vec_move`）；无诊断码/语法/其它 crates；测试 **1794→1795**；`borrow_soundness` 62→**63**；`checks` 406 不变。

## 1. 缺陷（IR-42 / R-12；FP + FN）
同函数内**先** Vec 元素借用（`q=&mut *v[0]; *q=6` 或 R16 `v=w`+q）**再**做 R18 字段到字段 Vec 移动 `sa.v=sb.v; q3=&mut *sa.v[0]; a3=5`：
- 写旧 `a3` **误报** `E-BORROW-CONFLICT`（FP）；
- 写新 `b3` 被**接受**（exit 0，unsound FN，R18 保证失效）；
- 拆函数 / R18 单独 / R16 单独不触发。

## 2. 根因分诊（R-12）
1. `q=&mut *v[0]` 的越界检查把函数体切成基本块：`bb0`（switch 越界）→ `bb1`（panic）/ `bb2`（**直线延续**，承载后续全部语句含 R18 的 `vec_push`）；
2. scan 的 `vec_push` 映射自 B6-R5 起只在**入口块**（`bi == 0`）登记，非入口块一律 `vec_ambig` → `bb2` 里 `vec_push(sa.v,&mut a3)`/`vec_push(sb.v,&mut b3)` 丢映射；
3. R18 字段到字段 `_11=_7.v; _3.v=_11` 的映射传播依赖上述 `field_base`/`field_list` → 缺失 → `q3` 重借用无映射；
4. 创建期 R1 回退用**静态** `holder_base[sa]`（来自旧 a3 事实）→ `q3` 事实 root=旧 `a3` → 写 `a3` 与 q3 冲突（FP）；新 `b3` 无事实持有 → 写 `b3` 放行（FN）。
**是否 R20 回归**：**否**。R20 改动（ref_bases/R26/map 链式解析、创建期直接重借用、祖先别名规则）不触碰 `vec_push` 映射/`bi != 0`/R1 静态回退；`bi != 0` 门控自 B6-R5 起，R18（`681d8c10`）引入依赖该映射的字段到字段传播 → 同函数组合在 R18/R19 构建应同样复现（独立 P20 的 “R20 回归” 待以 R19 构建复现确认；本线以根因链路与 R19→R20 diff 判定 R20 非引入者；R20 的 CI/回填仍按 D159/D160 HOLD、不 clean 收口）。

## 3. 修（`crates/l-borrow/src/check.rs`，scan 期）
1. **直线块判定**（scan 前一次计算）：对每个非入口块 `b`，若「从入口出发**避开 b** 无法到达任何 `Return`」（panic/unreachable 分支不算正常出口）且前驱数 ≤1 → 视为直线块（`straight_blocks`）；条件分支/循环中可能不执行或重复执行的块仍有正常 `Return` 路径可绕开（或多前驱）→ 不纳入（保持 `vec_ambig` 保守）；
2. `vec_push` 映射门控：`if bi != 0 && !straight_blocks.contains(&bi) { vec_ambig } else { 按推入序号登记 }`。

## 4. 行为（实测；4 例新测试 + verify 11 用例矩阵先验）
- **同函数 R16→R18**：旧 `a3=5` **允许**（FP 消除）；新 `b3=5`（q3 活跃）**拒绝**（FN 修复）；`*q3=6`、`vec_len(sa.v)`、最后写 `b3=7` 允许。
- **仅 Vec 元素借用 → R18**：同上（旧 a3 允、新 b3 拒）。
- 对照：R18 单独 / R16 单独 / 拆函数 保持通过；R16/R17/R18/R19/R20 既有测试与探针保持。
- 回归：`borrow_soundness` **63/63**；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过。

## 5. 测试与证据
- `borrow_soundness` 62→**63**（+1 测试 `same_fn_vec_borrow_then_field_vec_move`：2 允 + 2 拒）；总测试 1794→**1795**（1799 tests / 6 ignored / cargo-passed 1793 / +2 rerun=1795）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1799/6/1793/1795；`-CheckOnly` OK（B2 `borrow_soundness` 63、`checks` 406 同步）；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- 独立复核（P21 `60cdf009`，D163）：归因确认为**非 R20**（R5 `c318feaa` 非入口块 vec_push 映射 + R1 `4eec1911` 静态回退既有；R18 引入依赖；R18/R19/R20 均受影响；P20 “R20 回归”撤回）；R21 构建 verify 11/11（`c6048f18`）+ P21 24/24；R18/R19 复现确认由 R22 矩阵完成、docs R-12 更正 `d83dba06`、P21b `0693c4c3` → **IR-42 CLOSED_BY_REVIEW（P0）**。
- 全量门：**通过：`12:35:12–12:48:38`（805.9s ≈13.4min；exit 0；1795 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed（docs 示例 34/34，docs task-40 后）；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `5c691d53`（含 Lead D161 + docs task-40 等；未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R21 只跑 CI。
- CI：**`4c6c80c2` CI run 51512273795 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**。R20 仍按 D159/D160 HOLD（`ff6bc1b3` CI run 51507322840 success 但不 backfill/不 clean 收口）；IR-39/IR-40 CLOSED（v20；dev-latest 已删；releases=[]/tags=[]；C+3 未上传）；C+3 仅内部冻结；无发布。
- **R20 状态**：`ff6bc1b3` 的 CI（run 51507322840）实测 `ci = completed/success`；但 IR-42 显示 R20 门/CI 未覆盖该组合 → 按 D159/D160 **R20 CI/回填 HOLD、不 clean 收口、不 backfill R20**；修复随本 R21 hotfix 提交。

## 6. 边界（诚实）
- 覆盖：`q=&mut *v[0]` 越界分支后的直线块 `vec_push`（R16→R18、纯借用→R18）；旧值允/新值拒。
- 保守保留：循环内/条件分支内 `vec_push` 仍标歧义；**R23 审计实测**（`mainline-audit-2026-12-24.md` §2.4）：**条件分支多候选基（两个 &mut 候选）→ FN**（C1–C3：写 a3/b3 被接受）；**循环单候选基 → 保守拒绝**（L1：写 a3 拒）；`straight_blocks` 依赖“块遍历顺序=执行顺序”的 lowering 约定（前驱 ≤1 的直线链上成立；若 lowering 产生乱序块需复核）；R1 静态 `holder_base` 回退在映射缺失时仍可能误挂旧基（本修复消除该组合的映射缺失；其它非直线块场景仍可能 FP——后续可做“active base 校验”）；**IR-42 仍 OPEN** 待 P20b/Lead；GAP-03 仍 OPEN；GL-11c/GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
