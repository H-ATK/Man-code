# B20-R20（B20 第二十轮；GAP-25 / GL-11j 批 225）——**文本排版与统计（贪心折行/右对齐/词频 Top/词长统计/大小写统计/缩进/中位数均值/居中/字符直方图） 4 O 级**（9 形状：W1、W2、W3、W4、W5、W6、W7、W8、W9）；`miscompile_probes` 242/242；tests 2168；B20 20/40——2026-12-29

> **状态（B20-R20，2026-12-29）**：**B20 第二十轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 8 轮（R1–R3、R5–R9）；in_progress/queued R4、R10–R20；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 225：文本排版与统计（贪心折行/右对齐/词频 Top/词长统计/大小写统计/缩进/中位数均值/居中/字符直方图））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r20/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r20_text_layout_statistics_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | W1_word_wrap | 贪心折行（宽 16）"the quick brown fox jumps over the lazy dog" → 3 行、9 词 → 39 | **39** |
  | W2_right_align | 右对齐宽 8：abc→5、hello→3、hi→6 个空格 → 和 14 | **14** |
  | W3_word_freq | 词频 [a,b,a,c,b,a] → 最高频 3（a）、不同词 3 → 33 | **33** |
  | W4_word_lengths | 词长 "the quick brown fox jumps" → 均值 4、最长 5、最短 3 → (4*100+5*10+3)%256=197 | **197** |
  | W5_case_count | 大小写统计 "Hello World Man" → 大写 3、小写 10 → 40 | **40** |
  | W6_indentation | 缩进统计 "  a\n    b\nc" → 缩进和 6、最大 4 → 64 | **64** |
  | W7_median_mean | 有序分数 [15,20,35,40,50] → 中位数 35、均值 32 → 382%256=126 | **126** |
  | W8_center_text | 居中宽 10：abc/hi/hello → 左 pad 总 9、右 pad 总 11 → 101 | **101** |
  | W9_char_histogram | 字符直方图 "mississippi"：i 4、s 4、p 2、m 1 → 最多 4、不同 4 → 44 | **44** |
- **可用**：`[&str; N]` 词数组 + `string_from`/`string_len` 取词长；贪心折行（`cur+1+len<=W` 否则换行）；右对齐补空格计数；`HashMap<i64,i64>` + `hashmap_keys` 词频（首字符 `char as i64` 作键）；词长 min/max/均值；大小写区间计数（65–90 / 97–122）；逐行缩进统计（行首空格、`\n` 换行）；有序分数中位数/均值；居中 `(W-len)/2` 左右 pad；`[i64;128]` 字符频次直方图
- **注意**：文本短（≤32 字符）、ASCII；未测多字节 UTF-8/中文宽度；未测两端对齐/连字符断词；词频键用首字符（重复词才同键）；直方图仅小写；未测制表符；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r20` → 1 passed（241 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2172/6/2166/2168。
- **矩阵**：JSON `summary.r296` + MD `批 225`；**行数 129 不变**；**`miscompile_probes` **242/242**（241→242）**（新测试 1 passed；`--list` 计数 242）；tests 2167→**2168**；evidence OK（**131/2172/6/2166/2168**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **R20 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **242 passed / 0 failed（817.08s）**（B19 222 → B20 242；R1–R20 全量）。
- **读数**：`local 06:40–06:40`（Asia/Shanghai）。
- **B20 CI**：success 8 轮（R1–R3、R5–R9）；in_progress/queued R4、R10–R20。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/20；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 8 轮（R1–R3、R5–R9）；in_progress/queued R4、R10–R20；R1 起 push 前 `cargo fmt --check` 0；**B20 0/20 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 225 边界：文本短（≤32 字符）、ASCII；未测多字节 UTF-8/中文宽度；未测两端对齐/连字符断词；词频键用首字符（重复词才同键）；直方图仅小写；未测制表符；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r20_text_layout_statistics_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r20/`（9 `.man` + README）、矩阵（r296/批 225）、B20 台账、报告、P-592、21 §827、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R21+）**：GL-11j/GAP-25 批 226+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
