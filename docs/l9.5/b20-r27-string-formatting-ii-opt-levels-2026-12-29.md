# B20-R27（B20 第二十七轮；GAP-25 / GL-11j 批 232）——**字符串格式化 II（表格对齐 pad/千分位/模板替换/分隔连接/压缩空白/回文排列/行程解码/相邻去重/旋转查找） 4 O 级**（9 形状：S1、S2、S3、S4、S5、S6、S7、S8、S9）；`miscompile_probes` 249/249；tests 2175；B20 27/40——2026-12-29

> **状态（B20-R27，2026-12-29）**：**B20 第二十七轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 15 轮（R1–R14、R16）；in_progress/queued R15、R17–R27；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 232：字符串格式化 II（表格对齐 pad/千分位/模板替换/分隔连接/压缩空白/回文排列/行程解码/相邻去重/旋转查找））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r27/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r27_string_formatting_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S1_table_padding | 表格对齐（列宽 4/8/4；3 行 9 格）pad 总和 26 → 26 | **26** |
  | S2_thousands | 千分位 12345678 → 12,345,678：2 逗号、8 位 → 28 | **28** |
  | S3_template_replace | 模板替换 "hello NAME, you are AGE" → "hello Man, you are 20" 相等 → 31 | **31** |
  | S4_split_join | 分隔连接 "a,b,c,d" → "a|b|c|d" 长 7、4 段 → 74 | **74** |
  | S5_collapse_spaces | 压缩空白 "  hello   world  " → "hello world" 长 11、2 词 → 112 | **112** |
  | S6_palindrome_permutation | 回文排列：aab 可、abc 否、aabb 可 → 101 | **101** |
  | S7_rle_decode | 行程解码 a2b3 → aabbb 长 5、2 段 → 52 | **52** |
  | S8_adjacent_dedupe | 相邻去重 abbaca → ca（2 字符）、6 输入 → 26 | **26** |
  | S9_rotation_find | 旋转串：cdeab 在 abcdeabcde 位置 2；abced 找不到(−1) → 2*10+0=20 | **20** |
- **可用**：列宽 pad 计数 `width-len`；千分位 `commas=(digits-1)/3`；`string_replace(&src, from, to)` 链式模板替换 + `string_eq_str` 断言；`string_from("")` + `string_push_char` 构造输出；逐字符替换 `,`→`|` 并计段；压缩空白（前导/尾随/多空格折叠）；`[i64;128]` 频次 + 奇频 ≤1 判回文排列；`a2b3` 行程解码（`char as i64 - 48` 计数）；栈去相邻重复；`str_find` 旋转串查找
- **注意**：短 ASCII 文本；未测 Unicode 宽度/多字节；未测格式说明符宽度/精度；未测 CSV 转义；千分位仅正数；模板仅字面替换；未测大字符串性能；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r27` → 1 passed（248 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2179/6/2173/2175。
- **矩阵**：JSON `summary.r303` + MD `批 232`；**行数 129 不变**；**`miscompile_probes` **249/249**（248→249）**（新测试 1 passed；`--list` 计数 249）；tests 2174→**2175**；evidence OK（**131/2179/6/2173/2175**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:03–07:03`（Asia/Shanghai）。
- **B20 CI**：success 15 轮（R1–R14、R16）；in_progress/queued R15、R17–R27。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/27；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 15 轮（R1–R14、R16）；in_progress/queued R15、R17–R27；R1 起 push 前 `cargo fmt --check` 0；**B20 0/27 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 232 边界：短 ASCII 文本；未测 Unicode 宽度/多字节；未测格式说明符宽度/精度；未测 CSV 转义；千分位仅正数；模板仅字面替换；未测大字符串性能；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r27_string_formatting_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r27/`（9 `.man` + README）、矩阵（r303/批 232）、B20 台账、报告、P-599、21 §834、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R28+）**：GL-11j/GAP-25 批 233+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
