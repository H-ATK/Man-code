# B21-R7（B21 第七轮；GAP-25 / GL-11j 批 251）——**多模式匹配与前缀函数 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 268/268；tests 2194；B21 7/40——2026-12-29

> **状态（B21-R7，2026-12-29）**：**B21 第七轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 251：多模式匹配与前缀函数）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r7/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r7_multi_pattern_matching_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_prefix_function | KMP 前缀函数：ababaca → pi=[0,0,1,2,3,0,1] → pi[4]*10+pi[6]=31 | **31** |
  | T2_kmp_count | KMP 搜索：abababacaba 中 aba 重叠出现 4 次 → 4*10+4=44 | **44** |
  | T3_multi_pattern_count | 多模式计数 he/she/his/hers × ushers → he@2、she@1、hers@2 → 3 命中 → 3*10+4=34 | **34** |
  | T4_first_last_position | 首末位置：bc/cd/de 在 abcde → first 1、last 3、count 3 → 1*100+3*10+3=133 | **133** |
  | T5_overlap_count | 重叠计数：aaaaa 中 aa 重叠出现 4 次 → 4*10+4=44 | **44** |
  | T6_longest_match | 最长匹配：a/abc/bcde 对 abcde → 最长 4、命中模式 3 → 4*10+3=43 | **43** |
  | T7_dedupe_patterns | 去重模式：ab、ab、abc、b 对 abc → distinct 3、raw 4 → 3*10+4=34 | **34** |
  | T8_no_match | 无匹配：xy/zz/qq 对 abcabc → 命中 0 → 0*10+6=6 | **6** |
  | T9_weighted_positions | 命中×位置：ab/ba/aba 对 ababa → 总 6 次、起点和 8 → 6*10+8=68 | **68** |
- **可用**：KMP 前缀函数 pi（含回溯）；KMP 搜索计数（重叠、失配回退）；朴素多模式 `at`/`occ`（ASCII 整数码）；多模式首末命中位置；重叠出现计数；最长命中模式；重复模式去重（eqp 比较）；无匹配路径；命中次数×起点和加权
- **注意**：字符为 ASCII 整数码、文本 ≤11、模式 ≤4 个；未测 Aho-Corasick 失配自动机/Trie 多模式；未测 Unicode/大小写无关；未测大文本/多模式性能；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r7` → 1 passed（267 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2198/6/2192/2194。
- **矩阵**：JSON `summary.r322` + MD `批 251`；**行数 129 不变**；**`miscompile_probes` **268/268**（267→268）**（新测试 1 passed；`--list` 计数 268）；tests 2193→**2194**；evidence OK（**131/2198/6/2192/2194**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:15`（Asia/Shanghai）。
- **CI**：B21 in_progress/queued R1–R5。
- **B20 CI**：B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 in_progress/queued R1–R5；R1 起 push 前 `cargo fmt --check` 0；**B21 0/7 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 251 边界：字符为 ASCII 整数码、文本 ≤11、模式 ≤4 个；未测 Aho-Corasick 失配自动机/Trie 多模式；未测 Unicode/大小写无关；未测大文本/多模式性能；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r7_multi_pattern_matching_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r7/`（9 `.man` + README）、矩阵（r322/批 251）、B21 台账、报告、P-619、21 §854、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R8+）**：GL-11j/GAP-25 批 252+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
