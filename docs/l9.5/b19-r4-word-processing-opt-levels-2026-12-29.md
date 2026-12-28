# B19-R4（B19 第四轮；GAP-25 / GL-11j 批 170）——**字符串分词与词处理（词数/元音计数/首字母前缀/反序词/词长统计/回文词/公共前缀/字符计数/词频/字符分类） 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 187/187；tests 2113；B19 4/40——2026-12-29

> **状态（B19-R4，2026-12-29）**：**B19 第四轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R4；**B18**：success 34 轮（R5–R38；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 170：字符串分词与词处理（词数/元音计数/首字母前缀/反序词/词长统计/回文词/公共前缀/字符计数/词频/字符分类））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r4/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r4_word_processing_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_word_count_vowels | 词数/元音数（"the quick brown fox jumps"）→ 5*10+6=56 | **56** |
  | T2_word_starts_with | 首字母查询（"alpha beta gamma delta apple"）：a 开头 2、b 开头 1 → 21 | **21** |
  | T3_reverse_word_order | 反序词（"one two three" → "three two one"）比较相等 → 31 | **31** |
  | T4_word_length_stats | 词长统计（"red green blue"）：和 12、最长 5 → 12*10+5=125 | **125** |
  | T5_palindrome_words | 回文词计数（level/civic/hello/noon/world）→ 3 个回文、5 词 → 35 | **35** |
  | T6_longest_common_prefix | 最长公共前缀（flower/flow/flight）→ 前缀长 2、3 词 → 23 | **23** |
  | T7_count_letters | 字符计数（"banana"：a=3、n=2）→ 32 | **32** |
  | T8_word_frequency | 词频（go/stop/go/go/stop/up）：众数 3、不同词 3 → 33 | **33** |
  | T9_char_classes | 字符分类（"Ab3xY9!"）：大写 2、小写 2、数字 2 → 222 | **222** |
- **可用**：`string_pop(s)` 逐字符扫描（`let mut s`）；`string_len(s)`；`string_from(&str)`；`string_push_char`；`string_reverse(&s)` 返回新 String；`string_eq(String,String)`；`str_eq(&String,&str)` / `str_eq(&str,&str)`；`&str` 数组 + `for w in words`；`str_find(word, prefix) == 0` 判前缀；`first[0..l]` 字节切片；`char` 比较（`'A'..'Z'`/`'a'..'z'`/`'0'..'9'`）
- **注意**：ASCII 仅（未测多字节 UTF-8）；单词以单个空格分隔（未测多空格/标点）；词频用 `&str` 数组 O(n²)（未用 HashMap）；字符串切片按字节；未测空串分词
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r4` → 1 passed（186 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2117/6/2111/2113。
- **矩阵**：JSON `summary.r241` + MD `批 170`；**行数 129 不变**；**`miscompile_probes` **187/187**（186→187）**（新测试 1 passed；`--list` 计数 187）；tests 2112→**2113**；evidence OK（**131/2117/6/2111/2113**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:31–03:31`（Asia/Shanghai）。
- **B18 CI**：success 34 轮（R5–R38；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R39；R40 skip。
- **B19 CI**：in_progress/queued R1–R4。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/4；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R4；R1 起 push 前 `cargo fmt --check` 0；**B19 0/4 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 170 边界：ASCII 仅（未测多字节 UTF-8）；单词以单个空格分隔（未测多空格/标点）；词频用 `&str` 数组 O(n²)（未用 HashMap）；字符串切片按字节；未测空串分词
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r4_word_processing_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r4/`（9 `.man` + README）、矩阵（r241/批 170）、B19 台账、报告、P-536、21 §771、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R5+）**：GL-11j/GAP-25 批 171+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
