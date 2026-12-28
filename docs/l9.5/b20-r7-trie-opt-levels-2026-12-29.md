# B20-R7（B20 第七轮；GAP-25 / GL-11j 批 212）——**字典树 Trie（插入查询/前缀计数/最长公共前缀/节点数/单词拆分/二进制异或/删除/字典序/最小前缀替换） 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 229/229；tests 2155；B20 7/40——2026-12-29

> **状态（B20-R7，2026-12-29）**：**B20 第七轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：in_progress/queued R1–R7；**B19**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 212：字典树 Trie（插入查询/前缀计数/最长公共前缀/节点数/单词拆分/二进制异或/删除/字典序/最小前缀替换））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r7/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r7_trie_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_insert_query | Trie 插入 cat/car/dog/do，查询 cat/can/do/dog → 命中 3/4 → 34 | **34** |
  | T2_prefix_count | Trie 前缀计数 apple/app/apricot/banana/band/bandit：app=2 ban=3 band=2 x=0 → 和 7、命中 3 → 73 | **73** |
  | T3_longest_common_prefix | 最长公共前缀 [flower,flow,flight] → "fl" 长 2、3 词 → 23 | **23** |
  | T4_node_count | Trie 插入 cat/car/dog → 非根节点 7（含根 8）、单词 3 → 73 | **73** |
  | T5_word_break | Trie/DP 单词拆分 "applepenapple" + [apple,pen] → 可拆（dp[13]=1）、长 13 → 23 | **23** |
  | T6_binary_trie_xor | 5 位二进制 Trie 最大异或 [3,10,5,25,2,8] → 5^25=28 | **28** |
  | T7_delete | Trie 插入 cat/car/dog 后删除 car：命中 2/3、删除成功 1 → 21 | **21** |
  | T8_lexicographic | Trie 字典序 DFS [abc,ab,ac,b] → ab,abc,ac,b；加权和 18、4 词 → 184 | **184** |
  | T9_min_prefix_replace | Trie 最小前缀替换 roots cat/bat/rat：7 词中替换 3 个（cattle→cat、rattled→rat、battery→bat），前缀长和 9 → 39 | **39** |
- **可用**：手写 Trie：`first/nxt/cd/term` 兄弟链表（`nodes=0` 为根、0 为无子）；`string_from` + `string_remove(s,0)` + `char as i64` 正向取字符；逐字符查子节点；前缀计数 DFS `count_sub`；`str_eq(&s[i..i+1],...)` 求 LCP；Trie+DP 单词拆分；5 位二进制 Trie 求最大异或（`c0/c1`）；删除=清 `term`；字典序 DFS（a/b/c 三字母 `ch[node*3+c]`）；最小前缀替换（沿 Trie 找首个 terminal）
- **注意**：单词短（≤7 字符）、节点 ≤32；字母表小写；未测 Unicode/UTF-8 多字节；未测压缩 Trie/大量词；二进制 Trie 仅 5 位（数值 <32）；删除未剪枝；T9 仅 3 个 root；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r7` → 1 passed（228 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2159/6/2153/2155。
- **矩阵**：JSON `summary.r283` + MD `批 212`；**行数 129 不变**；**`miscompile_probes` **229/229**（228→229）**（新测试 1 passed；`--list` 计数 229）；tests 2154→**2155**；evidence OK（**131/2159/6/2153/2155**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:03–06:03`（Asia/Shanghai）。
- **B20 CI**：in_progress/queued R1–R7。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/7；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：in_progress/queued R1–R7；R1 起 push 前 `cargo fmt --check` 0；**B20 0/7 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 212 边界：单词短（≤7 字符）、节点 ≤32；字母表小写；未测 Unicode/UTF-8 多字节；未测压缩 Trie/大量词；二进制 Trie 仅 5 位（数值 <32）；删除未剪枝；T9 仅 3 个 root；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r7_trie_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r7/`（9 `.man` + README）、矩阵（r283/批 212）、B20 台账、报告、P-579、21 §814、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R8+）**：GL-11j/GAP-25 批 213+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
