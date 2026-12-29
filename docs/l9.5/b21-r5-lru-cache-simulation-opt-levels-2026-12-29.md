# B21-R5（B21 第五轮；GAP-25 / GL-11j 批 249）——**LRU 缓存模拟 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 266/266；tests 2192；B21 5/40——2026-12-29

> **状态（B21-R5，2026-12-29）**：**B21 第五轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 in_progress/queued R1–R4；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 249：LRU 缓存模拟）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r5/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r5_lru_cache_simulation_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_basic_evict | 容量 2：put(1,10)、put(2,20)、get(1)→10、put(3,30) 淘汰 2、get(2)→−1、get(3)→30 → 命中 2、缺失 1、淘汰 1 → 211 | **211** |
  | T2_update_existing | 更新已有键不新增：put(1,10)、put(2,20)、put(1,11)、get(1)→11、get(2)→20 → 命中 2、和 31 → (31*10+2)%256=56 | **56** |
  | T3_lru_order | LRU 顺序：cap 3，put 1/2/3、get(1) 后 put(4) 淘汰 2；get(3)→3、get(4)→4 → 命中 3、缺失 1、淘汰 1 → 311%256=55 | **55** |
  | T4_hit_rate_stats | 命中/缺失统计：cap 2，get(1)、get(2) 命中；get(3) 缺失后 put(3) 淘汰 1；get(1) 缺失 → 命中 2、缺失 2 → 22 | **22** |
  | T5_capacity_one | 容量 1：put(1,5)、get(1)→5、put(2,6) 淘汰 1、get(1)→−1、get(2)→6 → 和 10、淘汰 1 → 10*10+1=101 | **101** |
  | T6_leetcode_example | LeetCode 146 示例：cap 2，get 序列 [1,−1,−1,3,4] → 命中 3、缺失 2 → 3*10+2=32 | **32** |
  | T7_fill_evictions | 连续填满淘汰：cap 2 连续 put 5 个不同键 → 淘汰 3；get(5) 命中、get(1) 缺失 → 淘汰 3、命中 1 → 3*10+1=31 | **31** |
  | T8_eviction_and_hits | cap 3 混合：命中 3、缺失 2、淘汰 2 → 3*100+2*10+2=322 → 322%256=66 | **66** |
  | T9_repeated_get_recency | 重复 get 刷新近期度：cap 2，get(1)、get(1)、get(2) 后 put(3) 淘汰 1；get(1)→−1、get(2)→2 → 命中 4、缺失 1 → 4*10+1=41 | **41** |
- **可用**：固定容量数组缓存（keys/vals/used/stamp）；get 命中更新 stamp、缺失计 −1；put 已有键更新值+stamp；未满找空槽；满则扫最小 stamp 淘汰；命中/缺失/命中值和/淘汰数统计；容量 1 边界；LeetCode 146 访问序列
- **注意**：容量 ≤3、操作 ≤10、键为小整数；未测 HashMap+双向链表 O(1) 实现、未测并发、未测大容量/长序列、未测随机访问、未测 TTL；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r5` → 1 passed（265 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2196/6/2190/2192。
- **矩阵**：JSON `summary.r320` + MD `批 249`；**行数 129 不变**；**`miscompile_probes` **266/266**（265→266）**（新测试 1 passed；`--list` 计数 266）；tests 2191→**2192**；evidence OK（**131/2196/6/2190/2192**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:11`（Asia/Shanghai）。
- **CI**：B21 in_progress/queued R1–R4。
- **B20 CI**：B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 in_progress/queued R1–R4；R1 起 push 前 `cargo fmt --check` 0；**B21 0/5 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 249 边界：容量 ≤3、操作 ≤10、键为小整数；未测 HashMap+双向链表 O(1) 实现、未测并发、未测大容量/长序列、未测随机访问、未测 TTL；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r5_lru_cache_simulation_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r5/`（9 `.man` + README）、矩阵（r320/批 249）、B21 台账、报告、P-617、21 §852、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R6+）**：GL-11j/GAP-25 批 250+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
