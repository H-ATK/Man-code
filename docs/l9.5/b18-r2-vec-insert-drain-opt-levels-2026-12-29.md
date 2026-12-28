# B18-R2（B18 第二轮；GAP-25 / GL-11j 批 129）——**Vec 插入/删除/扩展/drain/clear/pop 4 O 级**（9 形状：E1、E2、E3、E4、E5、E6、E7、E8、E9）；`miscompile_probes` 146/146；tests 2072；B18 2/40——2026-12-29

> **状态（B18-R2，2026-12-29）**：**B18 第二轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI（读数 00:46–00:48）：success 35 轮（R1、R3、R5–R36、R39；R36/R39 本轮新 success 4/4）；att1 failure 保留 R11/R12/R22；in_progress R37、R38（2 轮）→ B17 未全绿、不称 clean**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 129：Vec 插入/删除/扩展/drain/clear/pop）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r2/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r2_vec_insert_drain_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | E1_insert_middle | `[1,2,3]` 中间 `vec_insert(v,1,9)` → v[1]*10+v[3] | **93** |
  | E2_insert_ends | `vec_insert(v,0,9)` + 尾 `vec_push(v,7)` → v[0]*10+v[4] | **97** |
  | E3_remove_middle | `vec_remove(v,2)` 返回被删 30；30+len(3) | **33** |
  | E4_pop_loop | `while vec_len(v)>0 { sum += vec_pop(v) }` [5,6,7] 求和 | **18** |
  | E5_clear_len | clear 前 len=5；`vec_clear` 后 len=0 → 5*10+0 | **50** |
  | E6_extend_array | `vec_extend(v, &[3i64,4i64])` → v[2]*10+v[3] | **34** |
  | E7_extend_vec | `vec_extend(v, &w)`（w: Vec<i64>）→ len(5)*10+尾 5 | **55** |
  | E8_drain_range | `vec_drain(v,1,4)` 后 [1,5] → v[0]*10+v[1] | **15** |
  | E9_insert_remove_combo | 插 5 后删首（dropped=2）→ v[0]*10+v[3]+dropped | **50** |
- **可用**：`vec_insert(v, usize, x)`；`vec_remove(v, usize)` 返回被删元素（须 `let` 接住）；`vec_extend(v, &[..])` / `vec_extend(v, &w)`（源须 `&[T]`）；`vec_drain(v, usize, usize)`（区间 [start,end)）；`vec_clear(v)`；`vec_pop(v)` 循环求和；`usize` 下标字面量
- **注意**：`vec_remove` 结果丢弃 → **E-UNUSED-RESULT**（须 `let` 接住）；`vec_extend(v, w)` 直接传 `Vec<i64>` → **E-TYPE-MISMATCH**（需 `&w`/`&[..]`）；`vec_drain` 结束下标开区间
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r2` → 1 passed（145 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2076/6/2070/2072。
- **矩阵**：JSON `summary.r200` + MD `批 129`；**行数 129 不变**；**`miscompile_probes` **146/146**（145→146）（新测试 1 passed；`--list` 计数 146）；tests 2071→**2072**；evidence OK（**131/2076/6/2070/2072**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 00:46–00:48`（Asia/Shanghai）。
- **B17 CI 回填**：**R36 `edcb1681`、R39 `dce7c77c` → 4/4 success**（逐 job 核对）；**B17 success 33→35 轮**（R1、R3、R5–R36、R39）；**att1 failure 保留** R11（manc audit P-18 同族）、R12（QEMU choco）、R22（ETXTBSY 测试竞态；att2 success）；**in_progress 2 轮**：R37 `69d99147`、R38 `26bbf7df`；**B17 仍非全绿 → 不称 clean**。
- **B18 CI**：**B18-R1 `2ca02c61` → in_progress**（run 52340172970；00:46 起）；B18-R2 提交后 queued（下一轮回填）。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；B17 R2/R4 无独立 run；R40 docs-only skip。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/2；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7（B18-R1 已复跑 1 passed）。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；§9-6 Lead 文档同步待；不关闭 GL-04c。
- 批 129 边界：Vec<i64> 插入/删除/extend/drain/clear/pop；记录 2 条限制（vec_remove 弃结果 E-UNUSED-RESULT；vec_extend 直传 Vec E-TYPE-MISMATCH）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r2_vec_insert_drain_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r2/`（9 `.man` + README）、矩阵（r200/批 129）、B18 台账、报告、P-494、21 §729、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R3+）**：GL-11j 批 130+（HashMap values/capacity/with_capacity/clear/reserve）；回填 B17 CI（R37/R38）与 B18-R1/R2；锁窗口全量门；P-462 已 FIXED 限定（D434；不关 IR）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
