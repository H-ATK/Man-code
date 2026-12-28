# B19-R25（B19 第二十五轮；GAP-25 / GL-11j 批 191）——**字符分类与统计（类别计数/数字和/ASCII 校验/忽略大小写回文/元音辅音/空白裁剪/词数/相邻重复/最大频次） 4 O 级**（9 形状：C1、C2、C3、C4、C5、C6、C7、C8、C9）；`miscompile_probes` 208/208；tests 2134；B19 25/40——2026-12-29

> **状态（B19-R25，2026-12-29）**：**B19 第二十五轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 14 轮（R1–R14）；in_progress/queued R15–R25；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 191：字符分类与统计（类别计数/数字和/ASCII 校验/忽略大小写回文/元音辅音/空白裁剪/词数/相邻重复/最大频次））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r25/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r25_char_classification_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | C1_class_counts | 类别计数 "aB3 !z9"：大1、小2、数2、空1、其他1 → 大*100+小*10+数=122 | **122** |
  | C2_digit_sum | 数字和 "a12b34" → 1+2+3+4=10、4 个数字 → 104 | **104** |
  | C3_ascii_sum | ASCII 校验和 "abc" → 97+98+99=294，%256 → 38 | **38** |
  | C4_ci_palindrome | 忽略大小写回文："RaceCar" 是、"hello" 否 → 11 | **11** |
  | C5_vowels_consonants | 元音/辅音 "AEIOUxyz" → 元音 5、辅音 3 → 53 | **53** |
  | C6_trim_space_counts | 空白统计 "  ab c  "：前导 2、尾随 2、内部 1 → 221 | **221** |
  | C7_word_count | 词数 "a bc def  ghi" → 4 词、非空字符 9 → 49 | **49** |
  | C8_adjacent_repeats | 相邻重复 "aabbccd" → 3 对、长度 7 → 37 | **37** |
  | C9_max_char_frequency | 最大字符频次 "abracadabra" → 众数次数 5、不同字符 5 → 55 | **55** |
- **可用**：`string_pop` 扫描 `char`；`c as i64`（char→i64 允许；**i64 as char 不允许 E-CAST-INVALID**）；大小写折叠用整数比较（`c as i64 + 32`）；`c >= 'A' && c <= 'Z'`；空白/标点分类；`[i64; 26]` 字符频次（`c as i64 - 97`）；左右扫描首尾空白；相邻字符比较（run 计数）；`continue`/`break`
- **注意**：ASCII 仅；字符串小样例（≤11 字符）；未测多字节 UTF-8/Unicode 大小写；不做字符构造（`i64 as char` 不支持）；未测正则/分词标点边界
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r25` → 1 passed（207 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2138/6/2132/2134。
- **矩阵**：JSON `summary.r262` + MD `批 191`；**行数 129 不变**；**`miscompile_probes` **208/208**（207→208）**（新测试 1 passed；`--list` 计数 208）；tests 2133→**2134**；evidence OK（**131/2138/6/2132/2134**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:37–04:37`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 14 轮（R1–R14）；in_progress/queued R15–R25。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/25；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 14 轮（R1–R14）；in_progress/queued R15–R25；R1 起 push 前 `cargo fmt --check` 0；**B19 0/25 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 191 边界：ASCII 仅；字符串小样例（≤11 字符）；未测多字节 UTF-8/Unicode 大小写；不做字符构造（`i64 as char` 不支持）；未测正则/分词标点边界
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r25_char_classification_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r25/`（9 `.man` + README）、矩阵（r262/批 191）、B19 台账、报告、P-557、21 §792、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R26+）**：GL-11j/GAP-25 批 192+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
