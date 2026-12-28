# B18-R3（B18 第三轮；GAP-25 / GL-11j 批 130）——**HashMap values/容量/with_capacity/clear/reserve/shrink 4 O 级**（9 形状：M1、M2、M3、M4、M5、M6、M7、M8、M9）；`miscompile_probes` 147/147；tests 2073；B18 3/40——2026-12-29

> **状态（B18-R3，2026-12-29）**：**B18 第三轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI（读数 00:50–00:53）：全绿 37/37 runs（R37 `69d99147`、R38 `26bbf7df` 本轮新 success 4/4）；att1 failure 保留 R11/R12/R22（att2 success）；B17 clean 仍 0/40（全量门未跑）→ 不称 clean**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**B18-R1/R2 in_progress**；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 130：HashMap values/容量/with_capacity/clear/reserve/shrink）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r3/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r3_hashmap_capacity_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_values_sum | 3 键 values 求和 10+20+30 | **60** |
  | M2_values_after_remove | `hashmap_remove(m,2)`→bool true；values 求和 10+30 | **40** |
  | M3_with_capacity_len | `hashmap_with_capacity(8)`；len0；capacity>=8；插 3 → len*10+5 | **35** |
  | M4_reserve_growth | `hashmap_reserve(m,64)` 后 capacity>=64；插 3 → len+40 | **43** |
  | M5_clear_reinsert | clear 保容量且 len0；重插 (5,50) → get(5) | **50** |
  | M6_shrink_to_fit | `hashmap_shrink_to_fit(m)` 后 capacity>=2；len*10+1 | **21** |
  | M7_overwrite_value | 同键 insert(1,99) 覆盖：values 和=99、len=1 | **99** |
  | M8_keys_values_sum | keys 和 3 *10 + values 和 30 | **60** |
  | M9_try_reserve | `hashmap_try_reserve(m,32)`→true；capacity>=32；get 5+7 | **12** |
- **可用**：`hashmap_values(m)` / `hashmap_keys(m)` for-in 可用；`hashmap_with_capacity(usize)`；`hashmap_capacity(m)` → usize；`hashmap_reserve(m, usize)`；`hashmap_try_reserve(m, usize)` → bool；`hashmap_clear(m)` 保留容量（clear 后 capacity 不变、len=0）；`hashmap_shrink_to_fit(m)`；同键 insert 覆盖、len 不变
- **注意**：`hashmap_get` 缺键 = panic（旧已知）；`hashmap_len` / `hashmap_capacity` 返回 usize；`hashmap_remove` 仍返回 bool（非被删值）
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r3` → 1 passed（146 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2077/6/2071/2073。
- **B17 CI 里程碑（本轮读数）**：R37、R38 → 4/4 success → **B17 CI 37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）**；但 **B17 clean 仍 0/40**（全量门未跑；不追溯）→ 不称 clean。
- **矩阵**：JSON `summary.r201` + MD `批 130`；**行数 129 不变**；**`miscompile_probes` **147/147**（146→147）（新测试 1 passed；`--list` 计数 147）；tests 2072→**2073**；evidence OK（**131/2077/6/2071/2073**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 00:50–00:53`（Asia/Shanghai）。
- **B17 CI 回填**：**R37 `69d99147`、R38 `26bbf7df` → 4/4 success**（逐 job 核对）→ **B17 CI 37/37 runs success（全绿）**：R1、R3、R5–R39（共 37 run；R11-att2、R12-att2、R22-att2 含）；**att1 failure 保留** R11（manc audit P-18 同族）、R12（QEMU choco）、R22（ETXTBSY 测试竞态）；R2/R4 无独立 run；R40 docs-only skip。
- **B17 clean 仍 0/40**（全量门未跑：锁 busy；D430 不追溯；**CI 全绿 ≠ clean**）→ **不称 clean**。
- **B18 CI**：**B18-R1 `2ca02c61`**（run 52340172970）、**B18-R2 `8f55245b`**（run 52340950975）均 in_progress；B18-R3 提交后 queued（下一轮回填）。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；另有 Lead docs 提交 `8093565b` 触发 run 52339743922（非 B18、非我）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/3；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7（B18-R1 已复跑 1 passed）。
- **B17 CI 37/37 success 不再等于 clean**：B17 clean 0/40（全量门未跑）；不追溯；B17 终稿历史不改。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；§9-6 Lead 文档同步待；不关闭 GL-04c。
- 批 130 边界：HashMap values/keys、with_capacity/capacity、reserve/try_reserve、clear 保容量、shrink_to_fit、同键覆盖；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r3_hashmap_capacity_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r3/`（9 `.man` + README）、矩阵（r201/批 130）、B18 台账、报告、P-495、21 §730、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R4+）**：GL-11j 批 131+（String 比较/替换/所有权）；回填 B18-R1–R3 CI（预期 in_progress→success）；锁窗口全量门；P-462 已 FIXED 限定（D434；不关 IR）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
