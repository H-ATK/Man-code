# B18-R22（B18 第二十二轮；GAP-25 / GL-11j 批 149）——**字符串算法（反转/回文/KMP/变位词/旋转）4 O 级**（9 形状：V1、V2、V3、V4、V5、V6、V7、V8、V9）；`miscompile_probes` 166/166；tests 2092；B18 22/40——2026-12-29

> **状态（B18-R22，2026-12-29）**：**B18 第二十二轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R5–R12 → success 4/4（8 轮 success）；R1–R4 failure @ Format 保留；R13–R20 in_progress；R21 queued；R22 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 149：字符串算法（反转/回文/KMP/变位词/旋转））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r22/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r22_string_algorithms_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | V1_reverse | pop→push_char 反转 "hello" → "olleh"；len | **5** |
  | V2_palindrome | 回文 racecar +10；abc 假；空串 +1 → 11 | **11** |
  | V3_count_char | 数 'l'（2 次）*10+5 | **25** |
  | V4_kmp_prefix | KMP 前缀函数 "ababab" 末值 → 4 | **4** |
  | V5_vowels | 元音计数 "education" → 5 | **5** |
  | V6_anagram | `Vec<char>` + `vec_sort` 比较 listen/silent → 11 | **11** |
  | V7_count_words | 空格 3 个 → 词数 4 | **4** |
  | V8_unique | 去重 "abacbc"（Vec<char>）→ 3*10+1 | **31** |
  | V9_rotate | 切片左旋 `s[2..6]+s[0..2]` → "cdefab"；len*10+1 | **61** |
- **可用**：`string_pop(s)` 循环（**须 `let mut s`**）+ `string_push_char` 构建；`string_eq(String,String)` / `str_eq(&String, &str)` 比较；**`&s[i..i+1usize]` 单字符切片**（KMP 前缀函数用）；`Vec<char>` + `vec_sort` + 下标比较（anagram/字符集）；`string_from(&str)` + `string_push_str` 拼接；`s[2..6]` 切片；char `==` 比较、`||` 元音判定
- **注意**：**`string_pop` 第一参须 `let mut s`**（非 mut → E-TYPE-MISMATCH）；`string_push_char`/`string_push_str` 同理须 mut；KMP 用 `&s[i..i+1usize]` 切片比较（非 char_at 内建）；字符串按字节/ASCII 处理（未测多字节 UTF-8）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r22` → 1 passed（165 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2096/6/2090/2092。
- **矩阵**：JSON `summary.r220` + MD `批 149`；**行数 129 不变**；**`miscompile_probes` **166/166**（165→166）（新测试 1 passed；`--list` 计数 166）；tests 2091→**2092**；evidence OK（**131/2096/6/2090/2092**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:08–02:11`（Asia/Shanghai）。
- **B18 CI**：**R5–R12 → success 4/4（8 轮：R5/R6/R7/R8/R9/R10/R11/R12）**；R1–R4 failure @ Format 保留；**R13–R20 in_progress**；R21 queued；R22 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/22；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R5–R12 success（8 轮）；R1–R4 failure @ Format 保留；R13–R20 in_progress；R21/R22 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/22 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 149 边界：字符串算法（反转/回文/计数/KMP 前缀/元音/anagram/词数/去重/切片左旋）；记录 string_pop 须 mut 限制；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r22_string_algorithms_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r22/`（9 `.man` + README）、矩阵（r220/批 149）、B18 台账、报告、P-514、21 §749、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R23+）**：GL-11j 批 150+（栈/队列 Vec 实现）；跟踪 B18-R13–R22 CI；R30 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
