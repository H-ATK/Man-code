# B20-R31（B20 第三十一轮；GAP-25 / GL-11j 批 236）——**字符串匹配与编辑距离 II（编辑距离/通配符匹配/最长公共前缀/最长公共子串/重复子串/atoi/回文子串计数/最长回文/字符串相乘） 4 O 级**（9 形状：P1、P2、P3、P4、P5、P6、P7、P8、P9）；`miscompile_probes` 253/253；tests 2179；B20 31/40——2026-12-29

> **状态（B20-R31，2026-12-29）**：**B20 第三十一轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R31；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 236：字符串匹配与编辑距离 II（编辑距离/通配符匹配/最长公共前缀/最长公共子串/重复子串/atoi/回文子串计数/最长回文/字符串相乘））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r31/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r31_string_matching_edit_distance_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_edit_distance | 编辑距离：horse→ros 为 3、intention→execution 为 5 → 35 | **35** |
  | P2_wildcard_match | 通配符匹配：aa/a 否、aa/* 是、cb/?a 否、adceb/*a*b 是 → 101 | **101** |
  | P3_longest_common_prefix | 最长公共前缀 [flower,flow,flight] → "fl" 长 2、3 词 → 23 | **23** |
  | P4_longest_common_substring | 最长公共子串 abcde / abfde → 长度 2、5 字符 → 25 | **25** |
  | P5_repeated_substring | 重复子串：abab 是、aba 否、abcabcabc 是 → 101 | **101** |
  | P6_atoi_sum | atoi："42"→42、"-13"→−13、"  -2 "→−2 → 和 27 | **27** |
  | P7_palindrome_substrings | 回文子串计数：aaa→6、abc→3 → 63 | **63** |
  | P8_longest_palindrome | 最长回文子串：babad→3、cbbd→2 → 32 | **32** |
  | P9_multiply_strings | 字符串相乘 "123"×"456"=56088 → %256=24 | **24** |
- **可用**：Levenshtein DP 1D `prev/cur` 滚动；通配符 `*`/`?` DP（`dp[i][j]=dp[i-1][j]||dp[i][j-1]` / `dp[i-1][j-1]&&(p=='?'||s==p)`）；`[&str; N]` 逐列比较最长公共前缀；公共子串双起点延展；重复子串 `n%len==0 && s[i]==s[i%len]`；atoi 跳过空格/符号/数字累加；回文子串计数与最长回文（双起点判回文）；数字字符串解析后相乘 `%256`
- **注意**：字符串 ≤11；ASCII；未测 KMP/Z/后缀数组（B19 已覆盖）；未测超大串/性能；回文判为 O(n^3) 小规模；atoi 未测溢出/非法字符；通配符仅 `*`/`?`；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r31` → 1 passed（252 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2183/6/2177/2179。
- **矩阵**：JSON `summary.r307` + MD `批 236`；**行数 129 不变**；**`miscompile_probes` **253/253**（252→253）**（新测试 1 passed；`--list` 计数 253）；tests 2178→**2179**；evidence OK（**131/2183/6/2177/2179**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:23–07:23`（Asia/Shanghai）。
- **B20 CI**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R31。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/31；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R31；R1 起 push 前 `cargo fmt --check` 0；**B20 0/31 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 236 边界：字符串 ≤11；ASCII；未测 KMP/Z/后缀数组（B19 已覆盖）；未测超大串/性能；回文判为 O(n^3) 小规模；atoi 未测溢出/非法字符；通配符仅 `*`/`?`；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r31_string_matching_edit_distance_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r31/`（9 `.man` + README）、矩阵（r307/批 236）、B20 台账、报告、P-603、21 §838、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R32+）**：GL-11j/GAP-25 批 237+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
